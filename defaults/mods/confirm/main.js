// Asks before something destructive, e.g. "Close space?". Opened as a
// dialog with props { title, detail, command: { name, args } }.
// Enter confirms (runs the command), Esc cancels.

import { View, div } from "gpui-kit";
import { v_flex, h_flex } from "gpui-base";
import { run, props, closeOverlay, theme } from "herdr";

export default class Confirm extends View {
  init(_props, cx) {
    this.selected = new Set();
    this.handle = cx.focus_handle();
    this.handle.focus();
  }

  yes() {
    const p = props();
    closeOverlay(p.overlay);
    const args = p.spaces ? { ...p.command.args, spaces: [...this.selected] } : p.command.args;
    run(p.command.name, args ?? {});
  }

  render(cx) {
    const t = theme();
    const p = props() ?? {};
    const button = (id, label, bg, fg, onClick) =>
      h_flex().id(id).h(32).px(14).items_center().rounded(8).border_1().border_color(id === "no" ? t.input : bg).bg(bg).text_color(fg).cursor_pointer().hover((s) => s.opacity(0.88)).on_click(onClick).child(label);
    return v_flex()
      .id("confirm")
      .track_focus(this.handle)
      .on_key_down((e, cx) => {
        if (e.key === "enter") this.yes();
        else if (e.key === "escape") closeOverlay(props().overlay);
        else return;
        cx.stop_propagation();
      })
      .size_full()
      .min_h(0)
      .p(18)
      .gap(12)
      .rounded(8)
      .bg(t.popover)
      .text_size(13)
      .child(h_flex().items_center().child(div().flex_1().text_size(15).font_semibold().text_color(t.foreground).child(p.title ?? "Are you sure?")).child(div().text_size(11).text_color(t.dim).child("Esc")))
      .child(v_flex().flex_1().min_h(0).overflow_y_scrollbar().gap(8).text_color(t.muted)
        .child(p.detail ?? "")
        .when(Boolean(p.spaces?.length), el => el
          .child(div().font_semibold().text_color(t.foreground).child("Move spaces (optional)"))
          .children(p.spaces.map(space => {
            const selected = this.selected.has(space.id);
            const toggle = (_e, cx) => {
              if (selected) this.selected.delete(space.id);
              else this.selected.add(space.id);
              cx.notify();
            };
            return h_flex().id(space.id).role("button").accessibility_label(`${selected ? "Keep" : "Move"} ${space.name}`)
              .tab_index(0).gap(8).px(8).py(6).rounded(6).cursor_pointer().hover(s => s.bg(t.raised))
              .on_click(toggle)
              .on_key_down((e, cx) => {
                if (e.key !== "space" && e.key !== "enter") return;
                cx.stop_propagation();
                toggle(e, cx);
              })
              .child(div().w(18).text_color(t.accent).child(selected ? "✓" : "□"))
              .child(space.name);
          }))))
      .child(
        h_flex()
          .justify_end()
          .gap(8)
          .text_size(12)
          .child(button("no", "Cancel", t.raised, t.foreground, () => closeOverlay(props().overlay)))
          .child(button("yes", p.spaces ? "Switch" : "Confirm", t.solid, t.solid_foreground, () => this.yes())),
      );
  }
}
