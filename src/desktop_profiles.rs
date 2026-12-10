//! One local core and workspace per desktop profile; the rest of the app home is shared.

use anyhow::{Context as _, Result, bail};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::fs::{File, OpenOptions};
use std::path::PathBuf;
use std::process::Command;
use std::sync::OnceLock;
use std::time::{Duration, Instant};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Profile {
    #[default]
    Work,
    Personal,
}

impl Profile {
    pub fn other(self) -> Self {
        match self {
            Self::Work => Self::Personal,
            Self::Personal => Self::Work,
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Work => "Work",
            Self::Personal => "Personal",
        }
    }
}

#[derive(Default, Deserialize, Serialize)]
struct Selection {
    active: Profile,
    // Set only after the outgoing core exits. If launch fails or crashes, retry this target.
    pending: Option<Profile>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    transfer: Option<crate::mirror::ProfileTransfer>,
}

static PROFILE: OnceLock<Profile> = OnceLock::new();
static LOCK: OnceLock<File> = OnceLock::new();
static SUSPENDING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

pub fn set_suspending(suspending: bool) {
    SUSPENDING.store(suspending, std::sync::atomic::Ordering::SeqCst);
}

pub fn suspending() -> bool {
    SUSPENDING.load(std::sync::atomic::Ordering::SeqCst)
}

pub fn current() -> Option<Profile> {
    PROFILE.get().copied()
}

fn state_path() -> PathBuf {
    crate::mods::app_dir().join("desktop-profiles.json")
}

fn write_selection(selection: Selection) -> Result<()> {
    crate::persist::write_atomic(&state_path(), serde_json::to_string(&selection)?)
        .context("cannot save the desktop profile selection")
}

pub fn init(opted_in: bool) -> Result<()> {
    if !cfg!(target_os = "macos") {
        if opted_in {
            bail!("desktop profiles are currently supported on macOS only");
        }
        return Ok(());
    }
    let path = state_path();
    if !opted_in && !path.try_exists()? {
        return Ok(());
    }
    let home = crate::mods::app_dir();
    std::fs::create_dir_all(&home)?;
    let lock = OpenOptions::new().write(true).create(true).truncate(false).open(home.join("desktop-profiles.lock"))?;
    lock.try_lock().context("another Herdr already owns this desktop home")?;
    let selection = read_selection()?;
    if !opted_in && selection.active == Profile::Work && selection.pending.is_none() && selection.transfer.is_none() {
        return Ok(());
    }
    let _ = LOCK.set(lock);
    let _ = PROFILE.set(selection.pending.unwrap_or(selection.active));
    Ok(())
}

pub fn view_path() -> PathBuf {
    crate::mods::app_dir().join(match current() {
        Some(Profile::Personal) => "view-personal.json",
        _ => "view.json",
    })
}

fn personal_socket() -> PathBuf {
    crate::mods::app_dir().join("p.sock")
}

pub fn configure(command: &mut Command) {
    if current() == Some(Profile::Personal) {
        use sha2::{Digest, Sha256};
        let home = crate::mods::app_dir();
        let digest = format!("{:x}", Sha256::digest(home.as_os_str().as_encoded_bytes()));
        command.env("HC_SESSION", format!("herdr-desktop-{}", &digest[..16]))
            .env("HC_SOCKET", personal_socket());
    }
}

fn read_selection() -> Result<Selection> {
    match std::fs::read(state_path()) {
        Ok(bytes) => serde_json::from_slice(&bytes).context("cannot read the saved desktop profile selection"),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Selection::default()),
        Err(e) => Err(e.into()),
    }
}

fn read_workspace(core: &crate::hc::Core) -> Result<(crate::mirror::Document, u64)> {
    use crate::mirror_sync::{Outcome, Work};
    match crate::mirror_sync::round(core, Work { machine: String::new(), version: 0, write: None }).1 {
        Outcome::Read(document, version) => Ok((document, version)),
        _ => bail!("cannot read this profile's workspace"),
    }
}

fn write_workspace(core: &crate::hc::Core, document: crate::mirror::Document, version: u64) -> Result<()> {
    use crate::mirror_sync::{Outcome, Work};
    match crate::mirror_sync::round(core, Work { machine: String::new(), version, write: Some(document) }).1 {
        Outcome::Written(_, _) => Ok(()),
        _ => bail!("could not save the workspace during the space move"),
    }
}

pub fn activated(core: &crate::hc::Core) -> Result<()> {
    let Some(active) = current() else { return Ok(()) };
    let selection = read_selection()?;
    let (mut document, version) = read_workspace(core)?;
    if let Some(transfer) = selection.transfer {
        let path = view_path();
        let mut view = match std::fs::read(&path) {
            Ok(bytes) => serde_json::from_slice(&bytes).context("cannot read the workspace selection")?,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => crate::mirror::View::default(),
            Err(e) => return Err(e.into()),
        };
        // A move interrupted before the source core stopped is rolled back here.
        // Once the source stopped, only the destination takes ownership.
        transfer.restore(core, &mut document, &mut view, selection.pending.is_none())?;
        write_workspace(core, document, version)?;
        crate::persist::write_atomic(&path, serde_json::to_string(&view)?)?;
    }
    write_selection(Selection { active, pending: None, transfer: None })
}

pub fn prepare_move(core: &crate::hc::Core, active: Profile, transfer: crate::mirror::ProfileTransfer) -> Result<()> {
    let (mut document, version) = read_workspace(core)?;
    transfer.remove(&mut document);
    let addresses: Vec<_> = transfer.addresses().map(str::to_owned).collect();
    write_selection(Selection { active, pending: None, transfer: Some(transfer) })?;
    for addr in addresses {
        core.call("terminal.keep", json!({"terminal":addr,"keep":false}))?;
    }
    write_workspace(core, document, version)
}

pub fn preflight(destination: Profile) -> Result<()> {
    #[cfg(unix)]
    if destination == Profile::Personal {
        let socket = personal_socket();
        // The core also needs space for ".holder.<id>.sock" in sockaddr_un.
        if socket.with_extension("holder.00000000.sock").as_os_str().len() > 103 {
            bail!("the Herdr app home path is too long for a separate Personal core socket");
        }
        if std::os::unix::net::UnixStream::connect(socket).is_ok() {
            bail!("the Personal core socket is already in use");
        }
    }
    let _ = destination;
    Ok(())
}

pub fn terminal_list(core: &crate::hc::Core) -> Result<Vec<Value>> {
    let reply = core.call_timeout("terminal.list", json!({}), Duration::from_secs(2))?;
    if !reply["machines"].as_array().is_some_and(Vec::is_empty) {
        bail!("desktop profiles require a local core with no remote machines");
    }
    reply["terminals"].as_array().cloned().context("cannot identify the running terminals")
}

/// Only pane terminals and their dependent helpers are known to belong to Desktop.
pub fn owns_terminals(core: &crate::hc::Core, terminals: &[Value], pane: impl Fn(&str) -> bool) -> bool {
    let mut owned: std::collections::HashSet<&str> = terminals.iter()
        .filter_map(|r| r["address"].as_str().filter(|a| pane(a)))
        .collect();
    loop {
        let before = owned.len();
        for r in terminals {
            let Some(addr) = r["address"].as_str() else { return false };
            let Some(parent) = r["parent"].as_str() else { continue };
            let parent = match parent.split_once('/') {
                Some((host, id)) if ["id", "name"].iter().any(|k| core.hello["core"][*k] == host) => id,
                _ => parent,
            };
            if r["die_with_parent"] != false && owned.contains(parent) {
                owned.insert(addr);
            }
        }
        if before == owned.len() {
            return owned.len() == terminals.len();
        }
    }
}

pub fn stop(core: &crate::hc::Core) -> Result<()> {
    let status = core.call("server.status", json!({}))?;
    let pid = status["pid"].as_u64().and_then(|p| i32::try_from(p).ok()).filter(|p| *p > 0)
        .context("cannot identify the outgoing core process")?;
    if core.call_timeout("server.stop", json!({}), Duration::from_secs(30))?["stopped"] != true {
        bail!("the outgoing core did not confirm shutdown");
    }
    let deadline = Instant::now() + Duration::from_secs(5);
    while !exited(pid) {
        if Instant::now() >= deadline {
            bail!("the outgoing core is still running");
        }
        std::thread::sleep(Duration::from_millis(50));
    }
    Ok(())
}

#[cfg(unix)]
fn exited(pid: i32) -> bool {
    (unsafe { libc::kill(pid, 0) }) == -1 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
}

#[cfg(not(unix))]
fn exited(_: i32) -> bool { false }

pub fn select_next(active: Profile) -> Result<()> {
    let mut selection = read_selection()?;
    if selection.active != active || selection.pending.is_some() {
        bail!("the saved profile selection changed while switching");
    }
    selection.pending = Some(active.other());
    write_selection(selection)
}

#[cfg(unix)]
pub fn relaunch() -> Result<()> {
    use std::os::unix::process::CommandExt;
    use std::process::Stdio;
    Command::new("/bin/sh")
        .arg("-c")
        // A launcher can leave an exited child as a zombie until it waits for it.
        .arg(r#"while :; do
            case "$(/bin/ps -p "$0" -o stat=)" in
                ""|Z*) break ;;
            esac
            sleep 0.1
        done
        exec "$1""#)
        .arg(std::process::id().to_string())
        .arg(std::env::current_exe()?)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .process_group(0)
        .spawn()
        .context("cannot reopen Herdr; quit and reopen it to finish switching")?;
    Ok(())
}

#[cfg(not(unix))]
pub fn relaunch() -> Result<()> { bail!("desktop profiles are not supported") }
