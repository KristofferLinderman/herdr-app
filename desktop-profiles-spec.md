# Herdr Desktop: Work and Personal

One Herdr Desktop app, one set of preferences, two sets of spaces. Switch to Personal for the weekend without keeping Work agents or development servers running. Switch back to find the same spaces and panes, ready to reopen conversations.

## What Kristoffer sees

- A visible **Work / Personal** switch and a matching command in the palette. The app opens the last successfully activated profile; there is no calendar rule or separate launcher.
- On first enable, existing spaces become Work in place. Personal starts empty. Both share the app's settings, mods, themes, layout template and shortcuts. Space arrangement and selection belong to each profile.
- When switching, Herdr lists the identifiable busy agents and commands it will interrupt, warns that unclassified commands may also stop, and asks for confirmation if any are busy or their state is unknown. Cancelling leaves the current profile alone.
- After switching back, Herdr restores spaces, tabs, splits, working directories and the last selection. Plain terminals open fresh shells. OpenCode panes that have reported a session reopen the exact conversation and wait for input. OpenCode builds without resume reporting fall back to a shell. No automatic continuation prompt or command replay.
- An unavailable working directory gets a visible error instead of silently starting in a different project. When automatic agent resume is added, a failure should offer **Retry**, **Open shell**, or **Start new conversation**, preserving the saved reference unless Kristoffer explicitly replaces it.

## How to switch safely

Use the existing separation between the desktop app and herdr-core: one desktop home, with workspace records and a separate Desktop-owned local core session for each profile. The process boundary is the main reason to prefer this design over filtering a single shared list of spaces: hiding tabs does not stop jobs, and stopping a shared core can interrupt unrelated clients. Work can reuse the existing `default` core and keep its spaces in place, provided preflight confirms no independent client or workload relies on it. Personal gets a separate core. The legacy Herdr TUI was a different executable; it was uninstalled without stopping Desktop or changing herdr-core. Its old settings and sessions remain on disk.

1. Preflight the destination and current profile. V1 supports local spaces only; if switching would strand a remote space or require stopping a core that Desktop does not own, explain the blocker before stopping anything.
2. Collect the layout and working directories. Preserve any existing agent resume references. Confirm interruption when needed, then save the source checkpoint durably. If saving fails, keep the current profile active.
3. Stop the outgoing profile's managed agents, PTYs and jobs. Send a graceful stop first, allow bounded time for cleanup, then terminate unresponsive managed jobs under the confirmed switch. Verify shutdown before starting the destination. If shutdown cannot be verified, leave the destination stopped, report what failed, and offer Retry or Reopen current profile. Do not promise to stop detached processes outside Herdr's control.
4. Start and restore the destination. Record the last active profile only after successful activation. If activation fails, show the error and offer to retry or reopen the saved source. Serialize switch requests across windows so only one profile can run at a time; make interrupted switches recoverable from the saved checkpoint.

## Move a space

The switch dialog lists whole spaces to move along with the switch. No space is selected by default. Move the whole space, including its tabs, pane layout, working directories and exact conversation references. Project files and worktrees stay where they are. If the space has busy processes, use the same confirmation and stop checks before moving it. Do not start it in the inactive profile or change the current profile as a side effect.

Save the ownership change so a failed move or app crash leaves the space recoverable in exactly one profile. Use stable IDs so same-name spaces don't overwrite one another. Moving a single conversation independently can come later.

## First implementation checks

- Prove on an isolated local setup that stopping a Desktop-owned core stops its agent and dev server while leaving an independent TUI session running. Check nested child processes and document any detached-process limit.
- Verify panes reopen without replaying commands and that existing OpenCode conversations remain available to reopen manually. Automatic resume and adopting native OpenCode are deferred. When automatic resume is added, capture the exact conversation ID while the agent is running; never fall back to “latest conversation” in a shared working directory.
- Verify that cancelling a busy switch, a checkpoint write failure, a stop failure and a crash during a move do not lose a space or start both profiles.
- Verify Work → Personal → Work from the normal switch, and again after relaunch. Check that panes come back in the correct directories and commands aren't replayed. When space moves land, verify a moved space appears only in its destination.
- Keep process ownership, switching and space moves in the app/core. Mods may render controls, but the operation must work without a mod watching. Expose status and errors without logging conversation content or terminal output.

V1 excludes remote profile switching, individual-conversation moves, separate app preferences, native OpenCode adoption, and automatic task continuation.

## Isolated test results

- herdr-core 0.1.23: stopping a scratch Desktop core ended two managed PTY jobs and their nested children. An independent scratch core and its terminal stayed live. Restart preserved the stopped terminal records without replaying their commands.
- OpenCode 2.5.0: the real TUI reopened the exact seeded conversation by ID after scratch core shutdown. Its original process exited, its transcript was unchanged, and an unsent inbox item stayed pending. Preflight the ID before launch: OpenCode treats an unknown `--session` ID as a candidate for a new conversation.
- Installed Herdr Desktop 0.1.21.fork, with a scratch home and core: the same space, tab and split panes came back after quitting Desktop and stopping the core. The regular shell got a new PID and kept its working directory. The OpenCode pane also came back as a shell, but did not reopen the conversation on its own.
- Repeating the same round trip with a scratch-only OSC 7577 resume report restored the exact OpenCode transcript without sending queued input. The core already has a working resume path when the agent reports a command. The tested Bun OpenCode CLI clears the terminal's resume token before TUI plugin setup; the Rust TUI has native reporting.
- The native OpenCode build from the local fork passed the same Desktop round trip without a wrapper. The first OpenCode process exited; a new PID reopened the exact conversation on the visible terminal screen, with the transcript and pending inbox unchanged. The installed Bun CLI was not replaced. In-flight model requests were not tested.
- The live Desktop uses herdr-core's `default` core. No migration to a new Work core is planned if the ownership check passes. It was not switched during testing.

## First implementation: local switch

- On macOS, set `"desktop_profiles": true` in the desktop app’s settings and reopen Herdr. The Herdr menu shows the current and destination profiles, the palette offers **Switch Work / Personal profile**, and `herdr-app status` reports the active profile. Switch back to Work before turning off the preference.
- Work keeps the existing core and its workspace. Personal has a separate local core and saved view. The first implementation reopens the desktop app after the outgoing core exits; both profiles use the same app home and configuration. Remote machines and independent terminals on the outgoing core block the switch.
- Scratch macOS round trip passed: Personal first opened empty; Work’s managed job and its child stopped; an independent core kept running. Returning to Work restored the same space, tab, and split panes in the original directory without replaying the job. A regular quit/reopen returned to the last active profile. The test also verified that an unconfirmed busy switch or a workspace save failure left Work running.
- Build 40 was installed and the running Desktop later reported Work with no errors. Build 40 did not include space moves or OpenCode resume.

## Follow-up: moves and Bun OpenCode resume

- The switch dialog can move selected whole spaces with their tab and pane IDs, working directories, and any reported OpenCode conversation. The destination creates new terminal processes; scrollback and arbitrary in-flight commands are not transferred. Unselected spaces stay in the source.
- The Bun OpenCode fork sends a signed resume report for the visible conversation and labels the terminal with its exact session ID for moves. Resume never sends the original prompt, and a missing conversation cannot silently create a new one. The native OpenCode client is not required.
- The Desktop writes a move record before modifying the source and disables recovery of moved source terminals. If interrupted before source shutdown is committed, reopening restores the move to the source. After shutdown is committed, the destination retries the import and reuses already-created terminals by their transfer labels.
- Scratch tests passed both a normal Work → Personal → Work OpenCode resume and a move of a split space with a conversation into Personal. Work kept its unmoved space and did not restart the transferred terminals. The transcript and queued input were unchanged. A simulated interruption before source shutdown recovered one copy in Work without opening Personal. The follow-up builds have not been installed. Active requests on a separate shared OpenCode server were not tested.
