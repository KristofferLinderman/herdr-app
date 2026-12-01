import { View, div, svg } from "gpui-kit";
import { h_flex, v_flex, Input, InputState, Popup, Scrollbar } from "gpui-base";
import { checking, exec, focused, home, props, spaces, theme } from "herdr";

const display = (value) => value === undefined ? "Default" : typeof value === "string" ? value : JSON.stringify(value);
const idOf = (row) => JSON.stringify(row.path);

function page(category) {
  switch (category) {
    case "Cursor":
    case "Project appearance": return "Appearance";
    case "Attention": return "Alerts";
    case "Tabs": return "Session";
    case "Experiments": return "Debug";
    case "Shared · Global":
    case "Shared · Project": return "Shared";
    default: return category;
  }
}

function optionLabel(row, index) {
  const value = row.labels?.[index] ?? row.values[index];
  if (typeof value !== "string" || !/^[a-zA-Z0-9]+(?:[ _-]+[a-zA-Z0-9]+)*$/.test(value)) return display(value);
  return value.split(/[ _-]+/).map((word) => word[0].toUpperCase() + word.slice(1)).join("");
}

const pageIcons = new Map([
  ["Appearance", "frame/settings/palette.svg"],
  ["Shortcuts", "frame/palette/command.svg"],
  ["Input", "frame/settings/keyboard.svg"],
  ["Session", "mods/workspace-chrome/layers.svg"],
  ["Terminal", "mods/workspace-chrome/terminal.svg"],
  ["Mini", "mods/workspace-chrome/panel-bottom.svg"],
  ["Diffs", "mods/workspace-chrome/git-compare.svg"],
  ["Plugins", "mods/terminals-bar/stack.svg"],
  ["Debug", "mods/workspace-chrome/search.svg"],
  ["Alerts", "frame/settings/bell.svg"],
  ["Shared", "frame/settings/server.svg"],
]);

export default class OpenCodeSettings extends View {
  init(_props, cx) {
    this.rows = [];
    this.category = "Appearance";
    this.query = "";
    this.search = InputState.new({ placeholder: "Search all settings…" });
    this.search.on("change", (_event, cx) => {
      this.query = this.search.value().trim().toLowerCase();
      this.editing = null;
      cx.notify();
    });
    this.input = InputState.new();
    this.input.on("submit", (_event, cx) => this.submit(cx));
    this.handle = cx.focus_handle();
    this.search.focus();
    const space = spaces().find((item) => item.active);
    this.directory = (!space?.machine && (focused()?.cwd || space?.folder)) || home();
    this.binary = props()?.binary || "opencode";
    if (!checking()) this.request(["list"], cx);
  }

  request(args, cx) {
    if (this.busy) return;
    this.busy = true;
    this.error = "";
    cx.notify();
    cx.spawn(async (cx) => {
      const call = async (args) => {
        const result = await exec(this.binary, ["tui-settings", ...args], { cwd: this.directory });
        if (result.code !== 0) throw new Error(result.stderr.trim() || "OpenCode command failed.");
        return result.stdout;
      };
      try {
        if (args[0] !== "list") {
          await call(args);
          this.editing = null;
        }
        const data = JSON.parse(await call(["list"]));
        if (data.version !== 1 || !Array.isArray(data.rows)) throw new Error("Incompatible OpenCode settings command.");
        this.rows = data.rows;
        this.pluginCatalog = data.pluginCatalog;
        this.warning = data.warning;
      } catch (error) {
        this.error = String(error?.message ?? error);
      } finally {
        this.busy = false;
        cx.notify();
      }
    });
  }

  save(row, value, cx) {
    const args = value === undefined ? ["reset", idOf(row)] : ["set", idOf(row), JSON.stringify(value)];
    this.request([...args, "--expected", row.revision], cx);
  }

  edit(row, cx) {
    if (this.busy) return;
    this.recording = false;
    this.editing = row;
    this.input.set_value(row.value === undefined ? "" : display(row.value));
    if (!row.values) this.input.focus();
    cx.notify();
  }

  submit(cx) {
    const row = this.editing;
    if (!row || row.values || this.recording) return;
    const text = this.input.value();
    try {
      const json = row.kind === "json" || (row.kind === "shortcut" && /^(?:\[|\{|false$)/.test(text));
      const number = row.step !== undefined || row.kind === "number";
      if (number && (!text.trim() || !Number.isFinite(Number(text)))) throw new Error("Enter a number.");
      this.save(row, json ? JSON.parse(text) : number ? Number(text) : text, cx);
    } catch (error) {
      this.error = String(error?.message ?? error);
      cx.notify();
    }
  }

  clickable(el, t, id, label, action) {
    return el.id(id).role("button").accessibility_label(label).tab_index(0).cursor_pointer()
      .focus((el) => el.bg(t.hover))
      .on_key_down((e, cx) => {
        if (e.key !== "enter" && e.key !== "return" && e.key !== "space") return;
        action(cx); cx.stop_propagation();
      })
      .on_click((_e, cx) => action(cx));
  }

  button(t, id, label, action, accessible = label) {
    return this.clickable(div(), t, id, accessible, action)
      .px(12).py(5).rounded(7).border_1().border_color(t.border).bg(t.raised)
      .text_size(13).text_color(t.foreground).hover((el) => el.bg(t.hover))
      .child(div().max_w(240).truncate().child(label));
  }

  control(t, row) {
    const id = idOf(row);
    const open = this.editing && idOf(this.editing) === id;
    const index = row.values?.findIndex((value) => JSON.stringify(value) === JSON.stringify(row.value));
    const label = index >= 0 ? optionLabel(row, index) : display(row.value);
    if (row.readonly) return div().text_color(t.dim).child(label);
    if (row.values?.length === 2 && row.values.every((v) => typeof v === "boolean")) {
      const on = row.value === true;
      return this.clickable(div(), t, id, row.title + ": " + label, (cx) => this.save(row, !on, cx))
        .role("switch").w(36).h(20).rounded(10).p(2).flex().bg(on ? t.accent : t.hover)
        .when(on, (el) => el.justify_end())
        .child(div().w(16).h(16).rounded(8).bg(on ? t.accent_foreground : t.muted));
    }
    if (row.values?.length && row.values.length <= 3) {
      return h_flex().p(2).gap(2).rounded(8).border_1().border_color(t.border).bg(t.background)
        .children(row.values.map((value, i) => {
          const text = optionLabel(row, i);
          return this.clickable(div(), t, id + "-" + i, row.title + ": " + text, (cx) => this.save(row, value, cx))
            .px(12).py(4).rounded(6).text_size(13).border_1()
            .border_color(i === index ? t.border : "#00000000")
            .text_color(i === index ? t.foreground : t.muted)
            .when(i === index, (el) => el.bg(t.raised))
            .hover((el) => el.text_color(t.foreground)).child(text);
        }));
    }
    const trigger = this.button(t, id, row.values ? label + " ▾" : label || "Edit…", (cx) => this.edit(row, cx), row.title + ": " + label);
    if (row.values) return Popup.new("choices-" + id, trigger).when(open, (popup) => popup.content(
      v_flex().id("options-" + id).max_h(280).overflow_y_scrollbar().min_w(160).p(4)
        .rounded(8).border_1().border_color(t.border).bg(t.background)
        .on_mouse_down_out((_e, cx) => { this.editing = null; cx.notify(); })
        .children(row.values.map((value, i) => {
          const text = optionLabel(row, i);
          return this.clickable(h_flex(), t, id + "-" + i, text, (cx) => this.save(row, value, cx))
            .items_center().gap(8).px(10).py(5).rounded(6).hover((el) => el.bg(t.hover))
            .child(div().flex_1().text_size(13).text_color(t.foreground).child(text))
            .when(i === index, (el) => el.child(svg("frame/settings/check.svg").size(12).text_color(t.accent)));
        })),
    ));
    if (!open && row.step && typeof row.value === "number") {
      const step = (direction, cx) => this.save(row, Math.max(row.min, Math.min(row.max, Number((row.value + direction * row.step).toFixed(8)))), cx);
      const part = (key, width, text, accessible, action) => this.clickable(div(), t, id + key, accessible, action)
        .w(width).h(28).flex().items_center().justify_center().text_color(t.muted).hover((el) => el.bg(t.hover)).child(text);
      return h_flex().items_center().rounded(7).border_1().border_color(t.border).bg(t.raised).overflow_hidden()
        .child(part("-less", 28, "−", "Decrease " + row.title, (cx) => step(-1, cx)))
        .child(part("-value", 54, label, "Edit " + row.title, (cx) => this.edit(row, cx)))
        .child(part("-more", 28, "+", "Increase " + row.title, (cx) => step(1, cx)));
    }
    if (!open) return trigger;
    return v_flex().gap(4).w(240)
      .child(Input.new(this.input).h(32).text_color(t.foreground))
      .child(h_flex().gap(4)
        .when(row.kind === "shortcut", (bar) => bar.child(this.button(t, "record", this.recording ? "Press keys…" : "Record", (cx) => {
          this.recording = true; this.handle.focus(); cx.notify();
        })))
        .child(this.button(t, "save", "Save", (cx) => this.submit(cx)))
        .child(this.button(t, "cancel", "Cancel", (cx) => { this.editing = null; this.recording = false; cx.notify(); })));
  }

  cancelEdit(cx) {
    if (this.recording) {
      this.recording = false;
      this.input.focus();
    } else {
      this.editing = null;
      this.search.focus();
    }
    cx.stop_propagation(); cx.notify();
  }

  render(cx) {
    const t = theme();
    const categories = [...new Set(["Appearance", ...this.rows.map((row) => page(row.category))])];
    const sections = new Map();
    for (const row of this.rows) {
      const match = this.query
        ? [row.title, page(row.category), row.category, row.description, ...row.path, ...(row.keywords ?? [])].join(" ").toLowerCase().includes(this.query)
        : page(row.category) === this.category;
      if (!match) continue;
      if (!sections.has(row.category)) sections.set(row.category, []);
      sections.get(row.category).push(row);
    }
    return h_flex().id("oc-tui-settings").size_full().track_focus(this.handle).bg(t.popover).text_color(t.foreground).text_size(13)
      .when(Boolean(this.editing), (el) => el.on_action("overlay.close", (_e, cx) => {
        this.cancelEdit(cx);
      }))
      .on_key_down((e, cx) => {
        if (!this.editing) return;
        if (!this.recording) {
          if (e.key !== "escape") return;
          this.cancelEdit(cx);
          return;
        }
        this.recording = false;
        if (e.key !== "escape") {
          const m = e.modifiers;
          this.input.set_value([m.control && "ctrl", m.alt && "alt", m.shift && "shift", m.platform && "super", e.key === "enter" ? "return" : e.key].filter(Boolean).join("+"));
        }
        this.input.focus(); cx.stop_propagation(); cx.notify();
      })
      .child(v_flex().w(190).h_full().flex_none().p(10).gap(2).border_r(1).border_color(t.border)
        .child(div().px(10).pt(6).pb(12).text_size(16).font_semibold().child("OpenCode TUI"))
        .child(div().px(4).pb(8).child(Input.new(this.search).w_full().h(28).text_color(t.foreground)))
        .child(div().id("oc-categories").flex_1().min_h(0).overflow_y_scrollbar().child(v_flex().gap(2)
          .children(categories.map((category) => {
            const on = !this.query && category === this.category;
            return this.clickable(h_flex(), t, "nav-" + category, category, (cx) => {
              this.category = category; this.editing = null; this.recording = false;
              this.search.set_value(""); this.handle.focus(); cx.notify();
            }).gap(10).px(10).py(7).items_center().rounded(7)
              .when(on, (el) => el.bg(t.raised)).hover((el) => el.bg(t.raised))
              .child(svg(pageIcons.get(category) ?? "mods/workspace-chrome/settings.svg").size(15).text_color(on ? t.accent : t.dim))
              .child(div().flex_1().text_size(13.5).text_color(on ? t.foreground : t.muted).child(category));
          }))))
        .child(this.button(t, "refresh", this.busy ? "Working…" : "Refresh", (cx) => this.request(["list"], cx))))
      .child(div().relative().flex_1().min_w(0).h_full()
        .child(div().id("oc-setting-rows").size_full().overflow_y_scroll().child(v_flex().px(28).py(22)
          .child(div().text_size(12.5).line_height("18px").text_color(t.dim).child("Local machine · " + this.directory))
          .when(Boolean(this.error), (el) => el.child(div().text_color(t.foreground).child("Could not read or save settings. " + this.error)))
          .when(!this.rows.length && !this.busy, (el) => el.child(div().text_color(t.dim).child("Requires an OpenCode build with the tui-settings command.")))
          .when(Boolean(this.warning), (el) => el.child(div().text_size(12).text_color(t.dim).child(this.warning)))
          .when(this.pluginCatalog === false, (el) => el.child(div().text_size(12).text_color(t.dim).child("Plugin controls appear after the updated TUI has loaded plugins in this directory.")))
          .when(!sections.size && this.rows.length > 0, (el) => el.child("No matching settings."))
          .children([...sections].map(([section, rows]) => v_flex().w_full()
            .child(div().pt(10).pb(8).text_size(12).font_semibold().text_color(t.dim).child(section.toUpperCase()))
            .children(rows.map((row) => h_flex().w_full().gap(16).py(12).items_center().border_b(1).border_color(t.border)
            .child(v_flex().flex_1().min_w(0).gap(3)
              .child(div().text_size(14).text_color(t.foreground).child(row.title))
              .child(div().text_size(12.5).line_height("18px").text_color(t.dim).child(row.description))
              .when(Boolean(row.source || row.readonly), (el) => el.child(div().text_size(12).text_color(t.dim).child(row.readonly || row.source))))
            .child(h_flex().flex_none().gap(8).items_center().child(this.control(t, row))
              .when(row.overridden && !row.readonly, (el) => el.child(this.button(t, "reset-" + idOf(row), "Reset", (cx) => this.save(row, undefined, cx)))))))))))
        .child(Scrollbar.vertical("oc-setting-rows").mode("always").absolute().inset_0()));
  }
}
