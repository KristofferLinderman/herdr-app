# Flip the selected pane pair

## Shortcut

With three or more visible panes, keep the directional chord: focus B and press `prefix+r`, then `l` to select C on its right. With exactly two visible panes, `prefix+r` still flips immediately. Keep geometric neighbor selection and existing errors when no neighbor exists. Focus stays on the same pane; terminals and their contents stay intact.

## Layout rules

The flip acts on the smallest split containing both panes. Call the split's children that hold each pane their *branches*: the pane itself, or the group (stack) it sits in.

- **Split of three or more, adjacent branches:** Group the two branches in place and flip only the group's orientation. Preserve tree order regardless of which pane had focus: left-to-right becomes top-to-bottom, and top-to-bottom becomes left-to-right. Other children keep their order and internal layouts. This covers both bare panes (A/B/C/D columns) and a pane next to a stack (A | B | C-over-D: flipping B toward C stacks B onto C/D and leaves A alone).
- **Three children:** The group and the remaining child get half of the split each, even if they had been resized. For columns A/B/C, flipping B toward C leaves A in the left half, B in the upper right, and C in the lower right. Same rule with the axes reversed. (In the Binary model the group keeps its combined share instead.)
- **Four or more children:** The group keeps the branches' combined share. In four equal columns A/B/C/D, A and D stay at 25% each, with B/C stacked in the middle 50%.
- **Two children:** Flip the split in place, preserving order and size ratios. For A on the left half and B/C stacked on the right half, flipping A toward B puts A on the top half with B and C below.

## Split models (`pane_layout_model` in settings.json)

A group running the same direction as the split holding it (a row inside a row) is invisible on screen but changes what a flip acts on: four columns stored as A | [B C] | D made flipping C toward D flip all four into rows. The setting chooses how that is prevented. Switch it in settings.json or in Settings → Terminal → Panes → Split model (my-settings); it applies live, to the next split, close, move or flip.

- **`normalize` (default, "Tidy"):** Splits hold any number of panes. After every split, close, drag move and flip, a group running the same direction as its parent merges into it, each pane keeping its on-screen share. What you see is what flips. Existing nested tabs are tidied on their next change.
- **`normalize-on-flip` ("Tidy on flip"):** Same merging, but only flips do it (right before choosing the pair, and after). Other changes may leave nested groups behind.
- **`binary` ("Halves"), as in kitty's splits layout:** Every split has two sides: splitting a pane always groups it with the new pane, so four columns are nested halves and a divider moves only its pair's boundary. Nothing is merged. A flip flips the split the pair shares; flat splits left from another model still group the pair, keeping its share.

Merging keeps groups with their own look (border, background, padding, gap, divider), hidden groups, and groups with fixed-px sizes as they are.

## Flip back

If the same pair is flipped again in the same window session and nothing in the tab has changed since (no resize, split, close, move or other flip), restore the tab exactly as it was before the flip, including size ratios. This applies to every kind of flip and in every model. For example, after flipping B right toward C, flip B down toward C to restore A/B/C as columns. Any change to the tab invalidates the restore; the next flip then flips the pair's group, which in the Tidy models merges back into the outer split with the group's current share (B and C side by side again). A restart also clears restore history. The current layout still persists normally.

## Acceptance checks

- Start with A/B/C as columns, with unequal widths. Flip B right: A occupies the left half and B/C stack equally on the right. Flip B down: all original widths return.
- Resize the outer divider or the divider inside B/C before flipping back: B/C become side by side within the group, retaining the group's current share. Repeat after a restart and check the same fallback.
- Flip C left toward B in three columns: B still ends up above C, and C retains focus.
- Flip B/C in four columns: A and D retain their widths. Verify the axis-reversed case with rows as well.
- Flip A toward B across branches in the 50/50 example: A gets the top half, and B/C keep their stack in the bottom half.
- With two visible panes, confirm the directionless shortcut still flips immediately and preserves size ratios.
- Four columns stored with a hidden B/C group (A 50%, B 12.5%, C 12.5%, D 25%): flipping C toward D stacks C over D in their 37.5% and leaves A and B as they are (Tidy models).
- A | B | (C over D): flipping B toward C stacks B onto C/D in the right half; A keeps the left half.
- Binary: split A right three times; each split nests. Flipping the last pair flips only that pair; closing a pane doesn't flatten the rest.
- Switching the split model in Settings writes `pane_layout_model` to settings.json (omitted for the default) and takes effect on the next change without restarting.
