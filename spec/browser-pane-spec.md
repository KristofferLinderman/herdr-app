# Browser pane

A Herdr pane that shows a real Google Chrome window, with Chrome's own tabs, address bar, extensions, DevTools, find and downloads. It sits in the layout like a terminal pane (split, zoom, swap, saved with its tab). Agents can drive the same Chrome over CDP.

## Uses

- Dev preview: localhost dev servers next to the agent/terminal building them.
- Agent-driven browsing: agent-browser, Cypress, PanDiff drive the Herdr Chrome; Kristoffer watches or takes over.
- General browsing: GitHub, ClickUp, docs, logged-in sites, with extensions.
- Link handler: Cmd-click a URL in a terminal opens it in a browser pane.

## Decision: glue a real Chrome window over the pane

Extensions are required, which rules out embedding:

- CEF "Alloy" style can be embedded in a host window (child view or offscreen rendering) but has no Chrome extensions.
- CEF "Chrome" style has extensions and Chrome UI but can't be parented to a host-created window (chromiumembedded/cef#3294, open).
- WebKit has no CDP, so agents couldn't drive it.

Considered and rejected: CEF Chrome style in a borderless in-process window attached to Herdr's window (would keep Herdr shortcuts working and glue cleanly, but needs a spike and still isn't Kristoffer's real Chrome). Chosen: **Kristoffer's installed Chrome.app, running as a dedicated instance, its windows positioned over browser panes** by native code in the herdr-app fork.

## Chrome instance

- **Dedicated Herdr Chrome**: same `Google Chrome.app`, launched with its own `--user-data-dir` (e.g. `~/Library/Application Support/Herdr/chrome`) and `--remote-debugging-port` (localhost only). Chrome 136+ refuses remote debugging on the default profile, so a separate profile dir is required for CDP.
- Extensions installed and site logins done once in that profile; they persist. The everyday Chrome (and `chrome-launcher.sh`'s per-Wi-Fi profile choice) stays separate.
- **Lifetime**: started on demand when the first browser pane opens (or an agent asks for it); quit when Herdr quits, including via "Quit and stop herdr-core".
- Chrome's own session restore is off (`--restore-last-session` not used, "continue where you left off" disabled in the profile): Herdr restores windows itself (see Persistence).

## Pane model

- New pane kind `browser`: `pane.split {direction, browser: {url?}}`, `tab.new {browser: {...}}`, `terminal.open`-style palette entry "New browser pane".
- One browser pane = one Chrome window, with Chrome's own tab strip inside it ("pane + browser tabs").
- Herdr draws no browser UI: Chrome's toolbar, tabs, omnibox, DevTools, find (Cmd-F) and downloads are Chrome's.
- `panes()` exposes browser panes (`browser: {window, url, title}`) so mods and pane headers can show them.

## Gluing

Implemented in Rust in the fork (`KristofferLinderman/herdr-app`), with the pane rects Herdr already lays out every frame.

- **Positioning**: CDP `Browser.getWindowForTarget` gives each window's id; `Browser.setWindowBounds` places it exactly over the pane's content rect (screen coordinates, accounting for zoom and the pane frame/header). Chrome's title bar and tab strip sit inside the pane.
- **Z-order**: when Herdr's window is activated or raised, glued Chrome windows go behind it; Herdr re-raises the visible ones with the Accessibility API (`AXRaise`, without activating Chrome) right after. Requires the Accessibility permission (approved).
- **Hidden panes** (another Herdr tab/space, zoomed sibling, Herdr minimized/hidden, another app in front of Herdr): the window is moved off-screen. Pages keep running.
- **Window motion**: while Herdr's window is dragged/resized or a divider/pane drag is in progress, the Chrome window parks off-screen and the pane shows its last snapshot; it snaps back ~150 ms after motion stops.
- **Herdr overlays** (dialogs, popups, menus, palette, toasts, peeks, floating blocks, Herdr windows) would sit under Chrome: while any overlay intersects a browser pane, its Chrome window parks off-screen and the pane shows a snapshot.
  - Snapshot = CDP `Page.captureScreenshot` of the active tab, drawn under a plain strip the height of Chrome's toolbar (Screen Recording permission was declined, so Chrome's own UI isn't captured).
- **Manual drag/resize** of a glued Chrome window: snaps back over its pane (detected via Accessibility move/resize notifications or CDP bounds polling).
- **Fullscreen and displays**: follows Herdr. When Herdr enters macOS fullscreen or moves to another display/Space, the glued windows move with it (Accessibility; needs a spike: placing another app's window into Herdr's fullscreen Space).

## Keyboard

While a Chrome window has focus, keys go to Chrome (another process). Herdr only gets:

- **Escape chord** (default `cmd-escape`, configurable in `keys.json`): returns focus to Herdr's last focused pane. Registered as a global hotkey only while Herdr's Chrome is frontmost.
- **A short allowlist of global hotkeys** while Herdr's Chrome is frontmost, chosen not to collide with Chrome (e.g. agent next/prev). New `keys.json` section `browser` lists them.
- Clicking any Herdr area also returns focus.
- Focus into a browser pane: clicking it, `pane.go` into it, or selecting it activates its Chrome window.

## Links and agents

- **Cmd-click a URL** in a terminal: opens as a new Chrome tab in the current Herdr tab's browser pane; if none, a browser pane split right. Implemented as a link handler (`link_handlers`).
- **Agents**: terminals get `HERDR_CHROME_CDP=http://127.0.0.1:<port>` (and the port in a file under the Herdr home) so agent-browser (`connect`), Cypress and PanDiff can attach. A command starts the dedicated Chrome if it isn't running.
- **Agent-created windows stay off-screen** ("only on request"). A palette command / sidebar entry lists them; choosing one adopts it into a browser pane (split beside the focused pane) or a peek.

## Persistence

- Each browser pane saves its Chrome window's tab URLs and active tab with its Herdr tab (in the layout document).
- On Herdr start (also after quit-and-stop or reboot), when a tab with browser panes is shown, Herdr starts the dedicated Chrome if needed and opens one window per pane with those URLs, then glues it.
- Agent-created (unadopted) windows are not restored.

## Out of scope (v1)

- Kristoffer's everyday Chrome profile in panes.
- Screen-recording-based snapshots of Chrome's UI.
- Remote machines (browser panes are local only).
- Herdr-drawn browser UI.

## Risks / spikes first

1. Raising Chrome above Herdr without activating it, reliably and without flicker, on every Herdr activation path (click, Cmd-Tab, Dock, Mission Control).
2. Moving another app's window into Herdr's fullscreen Space and onto another display.
3. Exact pixel alignment (Retina scale, Herdr zoom, Chrome window min size: Chrome refuses tiny windows; the pane shows a "too small" placeholder below that).
4. Global hotkey registration only while Chrome is frontmost (Carbon `RegisterEventHotKey` or a CGEvent tap).
5. CDP window lifecycle: Chrome windows closed by Kristoffer (Cmd-Shift-W) close the pane; the last tab closing closes the window and the pane.

## Done when

- "New browser pane" opens a Chrome window that sits exactly in the pane and follows splits, zoom, swap, Herdr window moves and resizes without visible lag.
- Extensions (e.g. a password manager) work in it; logins persist across restarts.
- Herdr dialogs, palette, toasts and peeks over a browser pane are fully visible.
- Switching Herdr tabs/spaces hides and restores the Chrome window instantly.
- `cmd-escape` returns focus to Herdr from Chrome.
- Cmd-click on a URL opens a tab in the tab's browser pane.
- `agent-browser connect` via `HERDR_CHROME_CDP` drives the Herdr Chrome; its windows stay hidden until adopted.
- After quit-and-stop and reopening Herdr, browser panes come back with their tabs.
