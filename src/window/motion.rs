//! Paint over the final layout. Focus, PTY sizes and hit testing never animate.
use super::*;
use settings::{Motion as Preferences, Slide};

type Rect = Bounds<Pixels>;
const BURST: Duration = Duration::from_millis(150);

#[derive(Default)]
pub(super) struct Motion {
    last: Option<Layout>,
    cut: usize,
    running: Option<Flight>,
    last_change: Option<Instant>,
    hint: Option<&'static str>,
    highlights: [Highlight; 2],
    frame: u64,
}

#[derive(Default)]
struct Highlight {
    key: String,
    target: Rect,
    frame: u64,
    glide: Option<(Rect, Instant, u64)>,
}

struct Layout {
    space: String,
    tab: String,
    space_index: usize,
    tab_index: usize,
    zoomed: bool,
    focus: Option<String>,
    viewport: Size<Pixels>,
    scale: f32,
    area: Rect,
    panes: Vec<(String, Rect)>,
}

impl Layout {
    fn rect(&self, id: &str) -> Option<Rect> {
        self.panes.iter().find(|p| p.0 == id).map(|p| p.1)
    }
}

#[derive(Debug, PartialEq)]
enum Effect {
    Navigate {
        vertical: bool,
        style: Slide,
        forward: bool,
    },
    Panes,
}

struct Flight {
    start: Instant,
    input: u64,
    from: Layout,
    old: FrozenFrame,
    new: FrozenFrame,
    effect: Effect,
    prefs: Preferences,
}

fn progress(start: Instant, prefs: Preferences) -> f32 {
    let ms = prefs.duration_ms.clamp(100, 220) as f32;
    ease((start.elapsed().as_secs_f32() * 1000. / ms).min(1.))
}

// Rest at both ends, peak speed one third of the way in, no overshoot.
fn ease(t: f32) -> f32 {
    1. - (1. - t).powi(3) * (1. + 3. * t)
}

fn interpolate(a: Rect, b: Rect, t: f32) -> Rect {
    let mix = |x: Pixels, y: Pixels| x + (y - x) * t;
    Rect::from_corners(
        point(mix(a.left(), b.left()), mix(a.top(), b.top())),
        point(mix(a.right(), b.right()), mix(a.bottom(), b.bottom())),
    )
}

fn effect(a: &Layout, b: &Layout, hint: Option<&str>, prefs: Preferences) -> Option<Effect> {
    let vertical = a.space != b.space;
    if vertical || a.tab != b.tab {
        let (mut style, from, to) = if vertical {
            (prefs.spaces, a.space_index, b.space_index)
        } else {
            (prefs.tabs, a.tab_index, b.tab_index)
        };
        if style == Slide::Off {
            return None;
        }
        let forward = match (vertical, hint) {
            (true, Some("space.next")) | (false, Some("tab.next")) => true,
            (true, Some("space.prev")) | (false, Some("tab.prev")) => false,
            _ => {
                if from == to {
                    style = Slide::Fade;
                }
                to > from
            }
        };
        return Some(Effect::Navigate {
            vertical,
            style,
            forward,
        });
    }
    if a.area != b.area || a.panes == b.panes {
        return None;
    }
    let enabled = if a.zoomed != b.zoomed {
        prefs.zoom
    } else if a.panes.len() < b.panes.len() {
        prefs.split
    } else if a.panes.len() > b.panes.len() {
        prefs.close
    } else {
        match hint {
            Some("pane.swap") => prefs.swap,
            Some("pane.flip_split") => prefs.flip,
            Some("pane.resize") => prefs.resize,
            _ => false, // Pointer dragging and unrelated relayouts stay direct.
        }
    };
    enabled.then_some(Effect::Panes)
}

impl Motion {
    pub(super) fn command(&mut self, name: &str) {
        self.hint = Some(match name {
            "space.next" => "space.next",
            "space.prev" => "space.prev",
            "tab.next" => "tab.next",
            "tab.prev" => "tab.prev",
            "pane.swap" => "pane.swap",
            "pane.flip_split" => "pane.flip_split",
            "pane.resize" => "pane.resize",
            _ => return,
        });
    }

    fn highlight(&mut self, key: &str, bounds: Rect, window: &mut Window, prefs: Preferences) -> Rect {
        let tab = key.starts_with("selection:tab:");
        if !(if tab {
            prefs.tab_highlight
        } else {
            prefs.space_highlight
        }) {
            return bounds;
        }
        let h = &mut self.highlights[usize::from(tab)];
        let input = window.direct_input();
        let mask = window.content_mask().bounds;
        let visible = |r: Rect| !r.is_empty() && r.intersect(&mask) == r;
        if h.key != key {
            let same_list = h.key.rsplit_once(':').map(|p| p.0) == key.rsplit_once(':').map(|p| p.0);
            let animate = same_list
                && h.frame + 1 == self.frame
                && visible(h.target)
                && visible(bounds)
                && self.running.is_none()
                && self.last_change.is_none_or(|last| last.elapsed() >= BURST);
            h.glide = animate.then(|| (h.target, Instant::now(), input));
            h.key = key.to_owned();
        } else if h.target != bounds {
            h.glide = None;
        }
        h.frame = self.frame;
        h.target = bounds;
        if let Some((from, start, epoch)) = h.glide {
            let t = progress(start, prefs);
            if t < 1. && epoch == input && visible(bounds) {
                window.request_animation_frame();
                return interpolate(from, bounds, t);
            }
            h.glide = None;
        }
        bounds
    }

    fn paint(&mut self, next: Layout, prefs: Preferences, w: &mut Window) {
        let cut = w.scene_cut();
        let old_cut = std::mem::replace(&mut self.cut, cut);
        let hint = self.hint.take();
        let Some(prev) = self.last.replace(next) else { return };
        let next = self.last.as_ref().unwrap();
        let changed = prev.space != next.space || prev.tab != next.tab || prev.panes != next.panes;
        if prev.viewport != next.viewport || prev.scale != next.scale || (!changed && prev.area != next.area) {
            self.running = None;
            return;
        }
        if changed {
            let busy = self.running.take().is_some();
            let Some(effect) = effect(&prev, next, hint, prefs) else {
                if prev.space != next.space || prev.tab != next.tab {
                    self.last_change = Some(Instant::now());
                }
                return;
            };
            let now = Instant::now();
            let rapid = self
                .last_change
                .replace(now)
                .is_some_and(|last| now.duration_since(last) < BURST);
            if rapid || busy {
                return;
            }
            let Some(old) = w.freeze_content(true, old_cut) else {
                return;
            };
            // A second texture is only needed for a new tab, space or pane.
            let new = if effect == Effect::Panes && next.panes.iter().all(|(id, _)| prev.rect(id).is_some()) {
                old.clone()
            } else {
                let Some(frame) = w.freeze_content(false, cut) else {
                    return;
                };
                frame
            };
            self.running = Some(Flight {
                start: Instant::now(),
                input: w.direct_input(),
                from: prev,
                old,
                new,
                effect,
                prefs,
            });
        }
        let Some(f) = &self.running else { return };
        let t = progress(f.start, prefs);
        if t >= 1. || f.input != w.direct_input() || prefs != f.prefs {
            self.running = None;
            return;
        }
        f.paint(next, t, w);
        w.request_animation_frame();
    }
}

impl Flight {
    fn paint(&self, next: &Layout, t: f32, w: &mut Window) {
        let old = &self.from;
        let area = next.area;
        if let Effect::Navigate {
            vertical,
            style,
            forward,
        } = self.effect
        {
            let span = if vertical { area.size.height } else { area.size.width };
            let travel = match style {
                Slide::Short => px(20.).min(span),
                Slide::Full => span,
                _ => px(0.),
            } * if forward { 1. } else { -1. };
            let offset = |k| {
                if vertical {
                    point(px(0.), travel * k)
                } else {
                    point(travel * k, px(0.))
                }
            };
            let incoming = offset(1. - t);
            let outgoing = offset(-t);
            let start = area.origin - old.area.origin + outgoing;
            let source = Rect::new(area.origin + outgoing, old.area.size);
            w.paint_quad(fill(area, c("background")));
            w.paint_frozen(&self.old, start, area.intersect(&source), 1.);
            w.paint_frozen(
                &self.new,
                incoming,
                area.intersect(&Rect::new(area.origin + incoming, area.size)),
                if style == Slide::Full { 1. } else { t },
            );
            return;
        }

        // Cover only moving rectangles. Leave untouched siblings live.
        for (id, rect) in &next.panes {
            if old.rect(id) != Some(*rect) {
                w.paint_quad(fill(*rect, c("background")));
            }
        }
        for (id, rect) in &old.panes {
            if next.rect(id).is_none() {
                let clip = if next.zoomed {
                    *rect
                } else {
                    reveal(*rect, next, 1. - t)
                };
                w.paint_frozen(&self.old, clip.origin - rect.origin, clip, 1.);
            }
        }
        for (id, rect) in &next.panes {
            if old.rect(id).is_none() {
                // Growing out of a split, or revealed behind the restoring zoom pane.
                let clip = if old.zoomed { *rect } else { reveal(*rect, old, t) };
                w.paint_frozen(&self.new, clip.origin - rect.origin, clip, 1.);
            }
        }
        for top in [false, true] {
            for (id, target) in &next.panes {
                if (next.focus.as_ref() == Some(id)) != top {
                    continue;
                }
                let Some(src) = old.rect(id) else { continue };
                if src == *target {
                    continue;
                }
                let dest = interpolate(src, *target, t);
                let delta = dest.origin - src.origin;
                w.paint_quad(fill(dest, c("background")));
                w.paint_frozen(&self.old, delta, dest.intersect(&Rect::new(dest.origin, src.size)), 1.);
            }
        }
    }
}

fn reveal(rect: Rect, old: &Layout, t: f32) -> Rect {
    let mut start = rect;
    if let Some((_, parent)) = old.panes.iter().find(|(_, r)| r.contains(&rect.center())) {
        if rect.size.width < parent.size.width && rect.size.height == parent.size.height {
            start.origin.x = rect.right();
            start.size.width = px(0.);
        } else {
            start.origin.y = rect.bottom();
            start.size.height = px(0.);
        }
    }
    interpolate(start, rect, t)
}

impl AppWindow {
    pub(super) fn motion_layer(&self, window: &mut Window, cx: &App) -> impl IntoElement + use<> {
        let state = self.motion.clone();
        let prefs = settings::get().motion;
        let enabled = cfg!(target_os = "macos")
            && !self.draining
            && self.drag.is_none()
            && self.pane_drag.is_none()
            && window.is_visible()
            && !cx.reduce_motion()
            && !window.reduce_motion();
        let highlights = state.clone();
        state.borrow_mut().frame += 1;
        window.on_selection_paint(move |key, b, w| {
            if enabled {
                highlights.borrow_mut().highlight(key, b, w, prefs)
            } else {
                b
            }
        });
        let info = enabled
            .then(|| {
                let space = self.model.active_space()?;
                let tab = space.active_tab()?;
                let main = self
                    .shown_chrome()
                    .visible_blocks()
                    .into_iter()
                    .find(|n| matches!(n.content(), Some(Content::Context { .. })))?;
                let panes = tab
                    .shown()
                    .visible_blocks()
                    .into_iter()
                    .filter(|n| n.is_pane())
                    .map(|n| (n.id.clone(), Rect::default()))
                    .collect();
                Some((
                    main.id.clone(),
                    Layout {
                        space: space.id.clone(),
                        tab: tab.id.clone(),
                        space_index: self.model.spaces.iter().position(|s| s.id == space.id)?,
                        tab_index: space.tabs.iter().position(|s| s.id == tab.id)?,
                        zoomed: tab.zoomed.is_some(),
                        focus: tab.focused_pane(),
                        viewport: window.viewport_size(),
                        scale: window.scale_factor(),
                        area: Rect::default(),
                        panes,
                    },
                ))
            })
            .flatten();
        let map = self.bounds.clone();
        canvas(
            |_, _, _| (),
            move |_, _, w, _| {
                let Some((main, mut next)) = info else {
                    state.replace(Motion::default());
                    return;
                };
                let bounds = map.borrow();
                next.area = bounds.get(&main).copied().unwrap_or_default();
                for (id, rect) in &mut next.panes {
                    *rect = bounds.get(id).copied().unwrap_or_default();
                }
                if next.area.is_empty() || next.panes.is_empty() || next.panes.iter().any(|(_, b)| b.is_empty()) {
                    state.replace(Motion::default());
                    return;
                }
                state.borrow_mut().paint(next, prefs, w);
            },
        )
        .absolute()
        .size_full()
    }
}

#[cfg(test)]
mod tests {
    use super::{Effect, Layout, Preferences, Rect, Slide, effect, settings};
    use gpui::{Point, point, px, size};

    #[test]
    fn easing_starts_gently_and_settles_without_overshoot() {
        assert_eq!(super::ease(0.), 0.);
        assert_eq!(super::ease(1.), 1.);
        assert!(super::ease(1. / 12.) < 0.05); // First 60 Hz frame at normal speed.
        assert!((0.6..0.75).contains(&super::ease(0.5)));
        let steps = (0..=120).map(|i| super::ease(i as f32 / 120.));
        assert!(steps.is_sorted());
    }

    fn layout() -> Layout {
        let area = Rect::new(Point::default(), size(px(600.), px(400.)));
        Layout {
            space: "s".into(),
            tab: "t".into(),
            space_index: 2,
            tab_index: 3,
            zoomed: false,
            focus: None,
            viewport: area.size,
            scale: 2.,
            area,
            panes: vec![("p".into(), area)],
        }
    }

    #[test]
    fn navigation_overrides_pane_changes_and_wraps_in_command_direction() {
        let a = layout();
        let mut b = layout();
        b.tab = "next".into();
        b.tab_index = 0;
        b.panes.push(("new".into(), b.area));
        let prefs = Preferences::default();
        assert_eq!(
            effect(&a, &b, Some("tab.next"), prefs),
            Some(Effect::Navigate {
                vertical: false,
                style: Slide::Short,
                forward: true,
            })
        );
        b.space = "another".into();
        b.space_index = 1;
        assert_eq!(
            effect(&a, &b, None, prefs),
            Some(Effect::Navigate {
                vertical: true,
                style: Slide::Short,
                forward: false,
            })
        );
        assert_eq!(
            effect(
                &a,
                &b,
                None,
                Preferences {
                    spaces: Slide::Off,
                    ..prefs
                }
            ),
            None
        );
    }

    #[test]
    fn zoom_has_its_own_toggle_and_pointer_resize_is_immediate() {
        let a = layout();
        let mut b = layout();
        let prefs = Preferences::default();
        assert_eq!(effect(&a, &b, Some("pane.swap"), prefs), None);
        b.panes[0].1.size.width = px(320.);
        assert_eq!(effect(&a, &b, None, prefs), None);
        assert_eq!(effect(&a, &b, Some("pane.resize"), prefs), Some(Effect::Panes));
        b.panes.push((
            "new".into(),
            Rect::new(point(px(320.), px(0.)), size(px(280.), px(400.))),
        ));
        assert_eq!(effect(&a, &b, None, Preferences { split: false, ..prefs }), None);
        assert_eq!(effect(&b, &a, None, Preferences { close: false, ..prefs }), None);
        let mut zoom = a;
        zoom.zoomed = true;
        assert_eq!(effect(&b, &zoom, None, Preferences { zoom: false, ..prefs }), None);
        assert_eq!(
            effect(&zoom, &b, None, Preferences { split: false, ..prefs }),
            Some(Effect::Panes)
        );
    }

    #[test]
    fn partial_preferences_keep_defaults_and_survive_serialization() {
        let p: settings::Person = serde_json::from_str(r#"{"motion":{"tabs":"full","flip":false}}"#).unwrap();
        assert_eq!(
            p.motion,
            Preferences {
                tabs: Slide::Full,
                flip: false,
                ..Default::default()
            }
        );
        let saved = serde_json::to_string(&p).unwrap();
        assert_eq!(
            serde_json::from_str::<settings::Person>(&saved).unwrap().motion,
            p.motion
        );
    }
}
