use crate::config::{Anchor, Shape, UiPrefs};

pub const REFERENCE_WIDTH: f64 = 348.0;
pub const EXPANDED_WIDTH: f64 = 488.0;

#[derive(Debug, Clone, PartialEq)]
pub struct MonitorBox {
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub scale: f64,
    pub primary: bool,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Placement {
    pub monitor: String,
    pub anchor: Anchor,
    pub left: f64,
    pub right: f64,
    pub y: f64,
}

pub fn pick_monitor<'a>(monitors: &'a [MonitorBox], name: Option<&str>) -> Option<&'a MonitorBox> {
    name.and_then(|n| monitors.iter().find(|m| m.name == n))
        .or_else(|| monitors.iter().find(|m| m.primary))
        .or_else(|| monitors.first())
}

fn clamp(value: f64, min: f64, max: f64) -> f64 {
    value.min(max).max(min)
}

pub fn island_origin(m: &MonitorBox, win_w: f64, win_h: f64, prefs: &UiPrefs) -> (f64, f64) {
    let w = win_w * m.scale;
    let h = win_h * m.scale;
    let centered = (m.w - REFERENCE_WIDTH * m.scale) / 2.0;
    let wanted = match (prefs.anchor, prefs.right) {
        (Anchor::Right, Some(r)) => m.w - r * m.scale - w,
        _ => prefs.left.map(|l| l * m.scale).unwrap_or(centered),
    };
    let left = clamp(m.x + wanted, m.x, m.x + m.w - w);
    let top = match prefs.shape {
        Shape::Notch => m.y,
        Shape::Floating => clamp(m.y + prefs.y.unwrap_or(0.0) * m.scale, m.y, m.y + m.h - h),
    };
    (left, top)
}

fn distance(m: &MonitorBox, x: f64, y: f64) -> f64 {
    let dx = (m.x - x).max(x - (m.x + m.w)).max(0.0);
    let dy = (m.y - y).max(y - (m.y + m.h)).max(0.0);
    dx * dx + dy * dy
}

pub fn placement_of(monitors: &[MonitorBox], x: f64, y: f64, w: f64, h: f64) -> Option<Placement> {
    let cx = x + w / 2.0;
    let cy = y + h / 2.0;
    let m = monitors.iter().min_by(|a, b| distance(a, cx, cy).total_cmp(&distance(b, cx, cy)))?;
    let left = x - m.x;
    let right = m.x + m.w - (x + w);
    let anchor = if left + EXPANDED_WIDTH * m.scale > m.w { Anchor::Right } else { Anchor::Left };
    Some(Placement {
        monitor: m.name.clone(),
        anchor,
        left: left / m.scale,
        right: right / m.scale,
        y: (y - m.y) / m.scale,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mon(name: &str, x: f64, w: f64, h: f64, scale: f64, primary: bool) -> MonitorBox {
        MonitorBox { name: name.into(), x, y: 0.0, w, h, scale, primary }
    }

    fn two() -> Vec<MonitorBox> {
        vec![mon("A", 0.0, 1920.0, 1080.0, 1.0, true), mon("B", 1920.0, 2560.0, 1440.0, 1.5, false)]
    }

    #[test]
    fn centers_on_top_by_default() {
        let m = mon("A", 0.0, 1920.0, 1080.0, 1.0, true);
        assert_eq!(island_origin(&m, 348.0, 68.0, &UiPrefs::default()), (786.0, 0.0));
    }

    #[test]
    fn default_left_edge_does_not_depend_on_window_width() {
        let m = mon("A", 0.0, 1920.0, 1080.0, 1.0, true);
        assert_eq!(island_origin(&m, 488.0, 182.0, &UiPrefs::default()).0, 786.0);
        assert_eq!(island_origin(&m, 122.0, 62.0, &UiPrefs::default()).0, 786.0);
    }

    #[test]
    fn converts_logical_size_with_monitor_scale() {
        let m = &two()[1];
        assert_eq!(island_origin(m, 348.0, 68.0, &UiPrefs::default()), (2939.0, 0.0));
    }

    #[test]
    fn uses_saved_left_and_top_when_floating() {
        let m = &two()[1];
        let prefs = UiPrefs { left: Some(400.0), y: Some(20.0), ..UiPrefs::default() };
        assert_eq!(island_origin(m, 348.0, 68.0, &prefs), (1920.0 + 600.0, 30.0));
        assert_eq!(island_origin(m, 488.0, 182.0, &prefs).0, 1920.0 + 600.0);
    }

    #[test]
    fn notch_ignores_saved_top() {
        let m = mon("A", 0.0, 1920.0, 1080.0, 1.0, true);
        let prefs = UiPrefs { shape: Shape::Notch, y: Some(300.0), ..UiPrefs::default() };
        assert_eq!(island_origin(&m, 348.0, 68.0, &prefs).1, 0.0);
    }

    #[test]
    fn keeps_island_inside_the_monitor() {
        let m = mon("A", 0.0, 1920.0, 1080.0, 1.0, true);
        let left = UiPrefs { left: Some(-10.0), y: Some(-50.0), ..UiPrefs::default() };
        assert_eq!(island_origin(&m, 348.0, 68.0, &left), (0.0, 0.0));
        let right = UiPrefs { left: Some(5000.0), y: Some(5000.0), ..UiPrefs::default() };
        assert_eq!(island_origin(&m, 348.0, 68.0, &right), (1572.0, 1012.0));
    }

    #[test]
    fn picks_named_monitor_then_primary_then_first() {
        let ms = two();
        assert_eq!(pick_monitor(&ms, Some("B")).unwrap().name, "B");
        assert_eq!(pick_monitor(&ms, Some("gone")).unwrap().name, "A");
        assert_eq!(pick_monitor(&ms, None).unwrap().name, "A");
        let no_primary = vec![mon("C", 0.0, 800.0, 600.0, 1.0, false)];
        assert_eq!(pick_monitor(&no_primary, None).unwrap().name, "C");
        assert!(pick_monitor(&[], None).is_none());
    }

    #[test]
    fn placement_uses_monitor_under_the_island_center() {
        let ms = two();
        let p = placement_of(&ms, 1920.0 + 600.0, 30.0, 522.0, 102.0).unwrap();
        assert_eq!((p.monitor.as_str(), p.left, p.y, p.anchor), ("B", 400.0, 20.0, Anchor::Left));
    }

    #[test]
    fn right_anchor_keeps_the_right_edge_fixed() {
        let m = mon("A", 0.0, 1920.0, 1080.0, 1.0, true);
        let prefs = UiPrefs { anchor: Anchor::Right, right: Some(40.0), ..UiPrefs::default() };
        assert_eq!(island_origin(&m, 106.0, 62.0, &prefs).0 + 106.0, 1880.0);
        assert_eq!(island_origin(&m, 488.0, 182.0, &prefs).0 + 488.0, 1880.0);
    }

    #[test]
    fn placement_anchors_left_when_the_expanded_island_fits() {
        let ms = two();
        let p = placement_of(&ms, 1000.0, 0.0, 348.0, 68.0).unwrap();
        assert_eq!(p.anchor, Anchor::Left);
        assert_eq!(p.left, 1000.0);
    }

    #[test]
    fn placement_anchors_right_near_the_right_edge() {
        let ms = two();
        let p = placement_of(&ms, 1500.0, 0.0, 348.0, 68.0).unwrap();
        assert_eq!(p.anchor, Anchor::Right);
        assert_eq!(p.right, 1920.0 - 1848.0);
    }

    #[test]
    fn placement_off_screen_falls_back_to_nearest_monitor() {
        let ms = two();
        let p = placement_of(&ms, 9000.0, 10.0, 522.0, 102.0).unwrap();
        assert_eq!(p.monitor, "B");
    }
}
