use crate::config::{Anchor, Shape, UiPrefs};

pub const REFERENCE_WIDTH: f64 = 348.0;

#[derive(Debug, Clone, PartialEq)]
pub struct MonitorBox {
    pub name: String,
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
    pub scale: f64,
    pub primary: bool,
    pub top_inset: f64,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Placement {
    pub monitor: String,
    pub center: f64,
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

fn center_of(m: &MonitorBox, prefs: &UiPrefs) -> f64 {
    let half_reference = REFERENCE_WIDTH * m.scale / 2.0;
    match (prefs.center, prefs.anchor, prefs.right, prefs.left) {
        (Some(c), ..) => c * m.scale,
        (None, Anchor::Right, Some(r), _) => m.w - r * m.scale - half_reference,
        (None, _, _, Some(l)) => l * m.scale + half_reference,
        _ => m.w / 2.0,
    }
}

pub fn island_rect(m: &MonitorBox, win_w: f64, win_h: f64, prefs: &UiPrefs) -> (i32, i32, u32, u32) {
    let w = (win_w * m.scale).round();
    let h = (win_h * m.scale).round();
    let (_, top) = island_origin(m, w / m.scale, h / m.scale, prefs);
    let left = clamp((m.x + center_of(m, prefs) - w / 2.0).round(), m.x, m.x + m.w - w);
    (left as i32, top.round() as i32, w as u32, h as u32)
}

pub fn island_origin(m: &MonitorBox, win_w: f64, win_h: f64, prefs: &UiPrefs) -> (f64, f64) {
    let w = win_w * m.scale;
    let h = win_h * m.scale;
    let left = clamp(m.x + center_of(m, prefs) - w / 2.0, m.x, m.x + m.w - w);
    let top = match prefs.shape {
        Shape::Notch => m.y + m.top_inset,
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
    Some(Placement {
        monitor: m.name.clone(),
        center: (cx - m.x) / m.scale,
        y: (y - m.y) / m.scale,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn mon(name: &str, x: f64, w: f64, h: f64, scale: f64, primary: bool) -> MonitorBox {
        MonitorBox { name: name.into(), x, y: 0.0, w, h, scale, primary, top_inset: 0.0 }
    }

    fn two() -> Vec<MonitorBox> {
        vec![mon("A", 0.0, 1920.0, 1080.0, 1.0, true), mon("B", 1920.0, 2560.0, 1440.0, 1.5, false)]
    }

    #[test]
    fn notch_shape_sits_below_physical_notch() {
        let m = MonitorBox { top_inset: 64.0, ..mon("M", 0.0, 3024.0, 1964.0, 2.0, true) };
        let prefs = UiPrefs { shape: Shape::Notch, ..UiPrefs::default() };
        assert_eq!(island_origin(&m, 348.0, 68.0, &prefs).1, 64.0);
    }

    #[test]
    fn notch_shape_without_inset_stays_at_top() {
        let m = mon("D", 0.0, 2560.0, 1440.0, 1.0, false);
        let prefs = UiPrefs { shape: Shape::Notch, ..UiPrefs::default() };
        assert_eq!(island_origin(&m, 348.0, 68.0, &prefs).1, m.y);
    }

    #[test]
    fn floating_ignores_inset() {
        let m = MonitorBox { top_inset: 64.0, ..mon("M", 0.0, 3024.0, 1964.0, 2.0, true) };
        let prefs = UiPrefs { shape: Shape::Floating, y: Some(0.0), ..UiPrefs::default() };
        assert_eq!(island_origin(&m, 348.0, 68.0, &prefs).1, m.y);
    }

    #[test]
    fn centers_on_top_by_default() {
        let m = mon("A", 0.0, 1920.0, 1080.0, 1.0, true);
        assert_eq!(island_origin(&m, 348.0, 68.0, &UiPrefs::default()), (786.0, 0.0));
        assert_eq!(island_origin(&m, 488.0, 182.0, &UiPrefs::default()).0, 716.0);
    }

    #[test]
    fn grows_to_both_sides_around_saved_center() {
        let m = mon("A", 0.0, 1920.0, 1080.0, 1.0, true);
        let prefs = UiPrefs { center: Some(500.0), ..UiPrefs::default() };
        assert_eq!(island_origin(&m, 100.0, 62.0, &prefs).0, 450.0);
        assert_eq!(island_origin(&m, 300.0, 62.0, &prefs).0, 350.0);
    }

    #[test]
    fn converts_logical_size_with_monitor_scale() {
        let m = &two()[1];
        assert_eq!(island_origin(m, 348.0, 68.0, &UiPrefs::default()), (2939.0, 0.0));
        let prefs = UiPrefs { center: Some(300.0), ..UiPrefs::default() };
        assert_eq!(island_origin(m, 200.0, 68.0, &prefs).0, 1920.0 + 450.0 - 150.0);
    }

    #[test]
    fn migrates_left_anchor_to_center() {
        let m = &two()[1];
        let prefs = UiPrefs { left: Some(400.0), y: Some(20.0), ..UiPrefs::default() };
        assert_eq!(island_origin(m, 348.0, 68.0, &prefs), (1920.0 + 600.0, 30.0));
        assert_eq!(island_origin(m, 488.0, 182.0, &prefs).0, 1920.0 + 861.0 - 366.0);
    }

    #[test]
    fn migrates_right_anchor_to_center() {
        let m = mon("A", 0.0, 1920.0, 1080.0, 1.0, true);
        let prefs = UiPrefs { anchor: Anchor::Right, right: Some(40.0), ..UiPrefs::default() };
        assert_eq!(island_origin(&m, 348.0, 68.0, &prefs).0 + 174.0, 1706.0);
        assert_eq!(island_origin(&m, 100.0, 62.0, &prefs).0 + 50.0, 1706.0);
    }

    #[test]
    fn physical_rect_keeps_the_same_center_at_fractional_scale() {
        let m = MonitorBox { name: "C".into(), x: 0.0, y: 0.0, w: 2400.0, h: 1350.0, scale: 1.25, primary: true, top_inset: 0.0 };
        let prefs = UiPrefs { center: Some(400.0), ..UiPrefs::default() };
        let small = island_rect(&m, 106.0, 62.0, &prefs);
        let wide = island_rect(&m, 348.0, 62.0, &prefs);
        assert_eq!((small.2, small.3), (133, 78));
        assert_eq!(2 * small.0 + small.2 as i32, 2 * wide.0 + wide.2 as i32);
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
        let left = UiPrefs { center: Some(5.0), y: Some(-50.0), ..UiPrefs::default() };
        assert_eq!(island_origin(&m, 348.0, 68.0, &left), (0.0, 0.0));
        let right = UiPrefs { center: Some(5000.0), y: Some(5000.0), ..UiPrefs::default() };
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
    fn placement_saves_logical_center() {
        let ms = two();
        let p = placement_of(&ms, 2220.0, 30.0, 300.0, 102.0).unwrap();
        assert_eq!((p.monitor.as_str(), p.center, p.y), ("B", 300.0, 20.0));
    }

    #[test]
    fn placement_off_screen_falls_back_to_nearest_monitor() {
        let ms = two();
        let p = placement_of(&ms, 9000.0, 10.0, 522.0, 102.0).unwrap();
        assert_eq!(p.monitor, "B");
    }
}
