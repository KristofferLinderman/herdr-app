### 0.1.21.fork (Build 48) · 2026-12-16

- The first terminal row stays the same distance from the pane title when splitting or resizing panes.

### 0.1.21.fork (Build 47) · 2026-12-15

- Transitions accelerate gently and settle smoothly. Normal now takes 200 ms. Choose Brisk for 150 ms. Snapshot preparation no longer eats into the start of the animation.

### 0.1.21.fork (Build 46) · 2026-12-15

- Follow panes as they split, close, swap, flip, resize or zoom. Tab and space switches can slide or fade, with optional moving highlights. Typing interrupts motion, and macOS Reduce Motion turns it off.

### 0.1.21.fork (Build 41) · 2026-12-10

- Choose which spaces to move when switching Work and Personal. Moved panes keep their layout and can reopen conversations reported by the updated OpenCode fork.

### 0.1.21.fork (Build 40) · 2026-12-10

- Try Work and Personal from the Herdr menu. Switching saves the current workspace and stops its jobs; switching back restores panes without rerunning commands.

### 0.1.21.fork (Build 37) · 2026-12-09

- Updated to stable v0.1.21. See What’s New for the upstream release notes. The new update modes also control when the fork checks for stable releases; Prepare update still opens the fork update agent.

### 0.1.20.fork (Build 36) · 2026-12-04

- Updated to stable v0.1.20. See What’s New for the upstream release notes.

### 0.1.18.fork (Build 33) · 2026-12-01

- Search Herdr and OpenCode TUI settings from the sidebar. OpenCode opens on Appearance, with distinct page icons and the same Command icon for Shortcuts. Cmd+Shift+Comma opens it directly.

### 0.1.18.fork (Build 32) · 2026-12-01

- OpenCode TUI Settings opens inside Herdr at the personal Settings size. Related settings share pages, short choice lists use segmented buttons, and sidebar selection no longer shifts rows.

### 0.1.18.fork (Build 31) · 2026-12-01

- OpenCode TUI Settings uses the same sidebar, typography, rows and controls as Herdr Settings. Press Escape to cancel an edit or close the settings window.

### 0.1.18.fork (Build 30) · 2026-12-01

- Open the graphical OpenCode TUI settings from Herdr Settings or with Cmd+Shift+Comma. Reusing the shortcut focuses the same window.

### 0.1.18.fork (Build 29) · 2026-11-27

- Splits are always tidied (a row inside a row merges into it after every change); the `pane_layout_model` setting and its Tidy on flip and Halves options are gone.

### 0.1.18.fork (Build 27) · 2026-11-27

- New `pane_layout_model` setting for how splits nest: Tidy (default) merges a row inside a row after every change, so flips act on what you see; Tidy on flip only does that when flipping; Halves makes every split two-sided, as in kitty.
- Flipping a pane toward one in a stack next to it now flips only those two parts instead of the whole split, and flipping the same pair again restores the tab for every kind of flip.

### 0.1.18.fork (Build 25) · 2026-11-27

- Flipping two of three or more side-by-side panes now flips only that pair: three columns become one column plus the pair stacked in the other half. Flip the same pair again to get the original layout and sizes back.

### 0.1.18.fork (Build 22) · 2026-11-26 · local rebuild

- Custom Settings → Updates now shows the fork’s build history under **Fork changelog**. Built-in Settings uses the upstream view.

### 0.1.18.fork (Build 22) · 2026-11-26

- Flip a pane split from side by side to stacked, or back, without closing terminals or moving focus. With two visible panes, a shortcut can flip without a direction.
- Release a divider before flipping so the drag can't change pane sizes on the new axis.
- Fork updates now run in the foreground of their agent tab, and the agent can detect when Herdr has restarted.
