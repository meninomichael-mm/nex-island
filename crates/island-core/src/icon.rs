use crate::state::FaceState;

const CYAN: [f64; 3] = [126.0, 249.0, 255.0];
const AMBER: [f64; 3] = [255.0, 210.0, 122.0];
const RED: [f64; 3] = [255.0, 107.0, 107.0];
const EYES_X: [f64; 2] = [0.34, 0.66];
const IDLE_FRAMES: usize = 8;
const THINKING_SHIFT: [f64; 4] = [-0.05, 0.0, 0.05, 0.0];

enum Eye {
    Rect { dx: f64, cy: f64, w: f64, h: f64, r: f64 },
    Arc { cy: f64, radius: f64, thickness: f64 },
    Circle { cy: f64, radius: f64 },
}

pub fn frame_count(face: FaceState) -> usize {
    match face {
        FaceState::Idle => IDLE_FRAMES,
        FaceState::Thinking => THINKING_SHIFT.len(),
        FaceState::Surprised => 2,
        _ => 1,
    }
}

fn eye_of(face: FaceState, frame: usize) -> (Eye, [f64; 3], f64) {
    match face {
        FaceState::Idle if frame == IDLE_FRAMES - 1 => (Eye::Rect { dx: 0.0, cy: 0.5, w: 0.18, h: 0.05, r: 0.025 }, CYAN, 1.0),
        FaceState::Idle => (Eye::Rect { dx: 0.0, cy: 0.5, w: 0.16, h: 0.36, r: 0.08 }, CYAN, 1.0),
        FaceState::Thinking => {
            (Eye::Rect { dx: THINKING_SHIFT[frame], cy: 0.45, w: 0.16, h: 0.26, r: 0.08 }, CYAN, 1.0)
        }
        FaceState::Happy => (Eye::Arc { cy: 0.56, radius: 0.1, thickness: 0.07 }, CYAN, 1.0),
        FaceState::Surprised => (Eye::Circle { cy: 0.5, radius: if frame == 0 { 0.13 } else { 0.11 } }, AMBER, 1.0),
        FaceState::Error => (Eye::Rect { dx: 0.0, cy: 0.56, w: 0.18, h: 0.22, r: 0.05 }, RED, 1.0),
        FaceState::Sleeping => (Eye::Rect { dx: 0.0, cy: 0.6, w: 0.2, h: 0.05, r: 0.025 }, CYAN, 0.6),
    }
}

fn rounded_rect(px: f64, py: f64, cx: f64, cy: f64, hw: f64, hh: f64, r: f64) -> f64 {
    let qx = (px - cx).abs() - hw + r;
    let qy = (py - cy).abs() - hh + r;
    let outside = (qx.max(0.0).powi(2) + qy.max(0.0).powi(2)).sqrt();
    outside + qx.max(qy).min(0.0) - r
}

fn eye_distance(eye: &Eye, cx: f64, px: f64, py: f64) -> f64 {
    match *eye {
        Eye::Rect { dx, cy, w, h, r } => rounded_rect(px, py, cx + dx, cy, w / 2.0, h / 2.0, r),
        Eye::Circle { cy, radius } => ((px - cx).powi(2) + (py - cy).powi(2)).sqrt() - radius,
        Eye::Arc { cy, radius, thickness } => {
            if py <= cy {
                (((px - cx).powi(2) + (py - cy).powi(2)).sqrt() - radius).abs() - thickness / 2.0
            } else {
                let end = if px < cx { cx - radius } else { cx + radius };
                ((px - end).powi(2) + (py - cy).powi(2)).sqrt() - thickness / 2.0
            }
        }
    }
}

fn coverage(distance: f64, size: f64) -> f64 {
    (0.5 - distance * size).clamp(0.0, 1.0)
}

pub fn render(face: FaceState, frame: usize, size: u32) -> Vec<u8> {
    let frame = frame % frame_count(face);
    let (eye, color, intensity) = eye_of(face, frame);
    let n = size as f64;
    let mut buf = Vec::with_capacity((size * size * 4) as usize);
    for y in 0..size {
        for x in 0..size {
            let px = (x as f64 + 0.5) / n;
            let py = (y as f64 + 0.5) / n;
            let body = coverage(rounded_rect(px, py, 0.5, 0.5, 0.5, 0.5, 0.24), n);
            let d = EYES_X.iter().map(|&cx| eye_distance(&eye, cx, px, py)).fold(f64::MAX, f64::min);
            let e = coverage(d, n) * intensity;
            let alpha = body.max(e);
            buf.extend(color.iter().map(|c| (c * e).round() as u8));
            buf.push((alpha * 255.0).round() as u8);
        }
    }
    buf
}

#[cfg(test)]
mod tests {
    use super::*;

    const S: u32 = 64;

    fn px(buf: &[u8], x: f64, y: f64) -> [u8; 4] {
        let i = (((y * S as f64) as u32) * S + (x * S as f64) as u32) as usize * 4;
        [buf[i], buf[i + 1], buf[i + 2], buf[i + 3]]
    }

    fn is_cyan(p: [u8; 4]) -> bool {
        p[0] < 160 && p[1] > 200 && p[2] > 200 && p[3] > 200
    }

    #[test]
    fn renders_square_rgba_buffer() {
        assert_eq!(render(FaceState::Idle, 0, S).len(), (S * S * 4) as usize);
    }

    #[test]
    fn transparent_corners_and_black_body() {
        let buf = render(FaceState::Idle, 0, S);
        assert_eq!(px(&buf, 0.0, 0.0)[3], 0);
        assert_eq!(px(&buf, 0.5, 0.5), [0, 0, 0, 255]);
        assert_eq!(px(&buf, 0.5, 0.12), [0, 0, 0, 255]);
    }

    #[test]
    fn idle_eyes_are_cyan() {
        let buf = render(FaceState::Idle, 0, S);
        assert!(is_cyan(px(&buf, 0.34, 0.5)));
        assert!(is_cyan(px(&buf, 0.66, 0.5)));
    }

    #[test]
    fn idle_cycle_ends_with_a_blink() {
        let last = frame_count(FaceState::Idle) - 1;
        assert!(last > 0);
        let buf = render(FaceState::Idle, last, S);
        assert!(!is_cyan(px(&buf, 0.34, 0.38)));
    }

    #[test]
    fn error_eyes_are_red() {
        let p = px(&render(FaceState::Error, 0, S), 0.34, 0.56);
        assert!(p[0] > 200 && p[1] < 150 && p[3] > 200);
    }

    #[test]
    fn thinking_animates_and_frames_wrap() {
        let n = frame_count(FaceState::Thinking);
        assert!(n > 1);
        assert_ne!(render(FaceState::Thinking, 0, S), render(FaceState::Thinking, n / 2, S));
        assert_eq!(render(FaceState::Thinking, n, S), render(FaceState::Thinking, 0, S));
    }

    #[test]
    fn every_face_differs_from_idle() {
        let idle = render(FaceState::Idle, 0, S);
        for face in [FaceState::Sleeping, FaceState::Thinking, FaceState::Happy, FaceState::Error, FaceState::Surprised] {
            assert_ne!(render(face, 0, S), idle, "{face:?}");
        }
    }
}
