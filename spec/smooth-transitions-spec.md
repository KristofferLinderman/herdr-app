# Smooth transitions

Help Kristoffer track moving panes and workspace changes. Input always wins over animation.

## Settings → Motion

Add a searchable Motion section to Kristoffer’s active `my-settings` dialog. Persist preferences independently of the layout. Apply changes immediately. Existing configurations get crisp defaults.

| Control | Default | Behavior |
| --- | --- | --- |
| Shared speed | Normal (200 ms) | Fast (100 ms), Brisk (150 ms), Normal (200 ms), Slow (220 ms). Start at rest, reach peak speed one third of the way through and settle without bouncing. Start timing after snapshot setup. |
| Swap, split, close, flip, keyboard resize, zoom/restore | Each on | Six independent switches. Off means immediate. |
| Tab content | Short slide | Off, crossfade, short slide with fade, full slide. Horizontal. |
| Space content | Short slide | Same options, independent. Vertical. |
| Tab highlight, space highlight | Each off | Independent switches. Combine with any content effect or turn content off for selection-only motion. |

Alternative speed values and highlight defaults are proposed starting points. Respect macOS Reduce Motion live: finish any active transition, suppress all effects and retain preferences. Explain the override in Settings.

## Pane changes

Commit the actual layout, terminal geometry and keyboard focus immediately. Capture the old visual state before the change, then present frozen pane images moving to their destination rectangles. Include the header and frame. Keep text at natural scale, clipping or revealing from the moving edge rather than stretching glyphs. Fill uncovered areas with the pane background. Replace snapshots with current live output at completion. Never resize a terminal on every animation frame.

- Swap: both panes glide to their exchanged positions; the focused pane travels above the other.
- Split: the new pane opens from the divider as the existing pane contracts. Close reverses this, expanding survivors into the vacant area. Closing the last pane uses navigation if another tab or space becomes active.
- Flip: follow pane identities from row to column or back, including a pair within a wider split. Keep unaffected siblings still.
- Keyboard resize: ease to the new divider position. Pointer resizing, dragging and dropping stay direct.
- Zoom/restore: the selected pane expands above its neighbors and returns to its actual slot on restore.

## Tabs and spaces

Animate every visible switch, including keyboard, mouse, wheel, agent, PR and notification jumps. When multiple actions coincide, choose one content effect: space switch before tab switch before pane change. Background operations, startup, restoration, profile changes and no-ops are instant. Never carry imagery across desktop profiles.

Animate the active pane area as one surface. Keep sidebar, tab strip, Files/Changes and status bar anchored. Forward brings the next tab from the right or space from below; reverse mirrors it. Use command direction for wrapping next/previous, display order for direct jumps. Crossfade in place if direction cannot be established. Short slide travels about 20 logical pixels with fading; full slide pushes the old surface out by one viewport without a fade.

For enabled highlights, move the selection background between visible items in `sheet-tabs` and `my-spaces`, matching the destination size. Move the space highlight for space switches and the tab highlight within a space. Never glide between unrelated tab lists. If either item is hidden, offscreen, or lacks reliable bounds, select instantly. Maintain the seamless tab-to-pane join. Selection, accessibility state and hit targets always reflect the real destination.

## Responsiveness and integration

- Repeated navigation or layout shortcuts finish the current effect immediately and suppress new motion until the burst pauses (proposed: 150 ms quiet). Never queue animations. A click, typing or other direct interaction ends the animation before normal input dispatch; deliver the event exactly once.
- Use native compositor motion, not mod redraw timers. Prefer reusing available in-memory GPU surfaces. Do not block on capture, save snapshots to disk or hold terminal processes open for animation. Release snapshots on completion, cancellation or loss of visibility. Skip motion when frames are unavailable, geometry changes unexpectedly, the window resizes, or rendering resources are lost.
- Keep terminal composition in the fork. Use existing native mod transitions where possible for highlights; expose only missing motion preferences or transition context to mods. Make shipped mod changes in fork sources. Keep personal settings and space styling in their existing custom mods.

## Acceptance checks

1. Swap unequal panes, flip a pair in a three-pane tab, split, close, keyboard-resize and zoom/restore. Verify final focus, geometry and output match instant behavior. Drag a divider with no lag.
2. Try each navigation style independently, including highlight-only and all off. Check forward/backward wrapping, direct jumps, offscreen destinations, collapsed sidebar and a cross-space agent jump.
3. Hold navigation keys, then immediately type or click. Only the final destination receives input, once. No animation backlog, stuck images or stale focus.
4. Switch while a terminal streams output. Confirm output catches up, no per-frame terminal reflow occurs, and idle rendering stops after motion.
5. Verify settings survive restart. Toggle Reduce Motion mid-transition. Exercise missing snapshots, window resize, startup and profile switching; each settles immediately without stale content.
