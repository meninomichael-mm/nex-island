use std::sync::atomic::{AtomicBool, AtomicIsize, Ordering};

use island_core::config::UiPrefs;
use island_core::layout::{self, MonitorBox};
use tauri::WebviewWindow;
#[cfg(not(target_os = "macos"))]
use tauri::{PhysicalPosition, PhysicalSize};

static ALLOW_ACTIVATE: AtomicBool = AtomicBool::new(false);
static PREVIOUS_FOREGROUND: AtomicIsize = AtomicIsize::new(0);

#[tauri::command]
pub fn set_keyboard_focus(enabled: bool, window: WebviewWindow) {
    #[cfg(windows)]
    if let Ok(hwnd) = window.hwnd() {
        use windows::Win32::Foundation::HWND;
        use windows::Win32::UI::WindowsAndMessaging::{
            GWL_EXSTYLE, GetForegroundWindow, GetWindowLongPtrW, IsWindow, SetWindowLongPtrW, WS_EX_NOACTIVATE,
        };
        let flag = WS_EX_NOACTIVATE.0 as isize;
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            if enabled {
                if ALLOW_ACTIVATE.swap(true, Ordering::SeqCst) {
                    return;
                }
                let foreground = GetForegroundWindow();
                if foreground != hwnd {
                    PREVIOUS_FOREGROUND.store(foreground.0 as isize, Ordering::SeqCst);
                }
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style & !flag);
                crate::focus::win::bring_to_front(hwnd);
                let _ = window.set_focus();
            } else {
                if !ALLOW_ACTIVATE.swap(false, Ordering::SeqCst) {
                    return;
                }
                SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | flag);
                let previous = HWND(PREVIOUS_FOREGROUND.swap(0, Ordering::SeqCst) as *mut _);
                if !previous.0.is_null() && IsWindow(Some(previous)).as_bool() {
                    crate::focus::win::bring_to_front(previous);
                }
            }
        }
    }
    #[cfg(target_os = "macos")]
    if enabled {
        crate::mac_window::take_keyboard(&window);
    } else {
        crate::mac_window::release_keyboard(&window);
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = (enabled, window);
}

#[cfg(target_os = "macos")]
pub fn set_topmost(window: &WebviewWindow, enabled: bool) -> tauri::Result<()> {
    if enabled {
        crate::mac_window::apply_level(window);
    } else {
        crate::mac_window::normal_level(window);
    }
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn set_topmost(window: &WebviewWindow, enabled: bool) -> tauri::Result<()> {
    window.set_always_on_top(enabled)
}

pub fn make_non_activating(window: &WebviewWindow) {
    #[cfg(windows)]
    if let Ok(hwnd) = window.hwnd() {
        use windows::Win32::UI::WindowsAndMessaging::{
            GWL_EXSTYLE, GetWindowLongPtrW, SetWindowLongPtrW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
        };
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
            let extra = (WS_EX_NOACTIVATE.0 | WS_EX_TOOLWINDOW.0) as isize;
            SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | extra);
            let _ = windows::Win32::UI::Shell::SetWindowSubclass(hwnd, Some(no_activate_proc), 1, 0);
        }
    }
    #[cfg(target_os = "macos")]
    {
        crate::mac_window::make_panel(window);
        crate::mac_window::apply_level(window);
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = window;
}

fn enforce_borderless(window: &WebviewWindow) {
    #[cfg(windows)]
    if let Ok(hwnd) = window.hwnd() {
        use windows::Win32::UI::WindowsAndMessaging::{
            GWL_STYLE, GetWindowLongPtrW, SWP_FRAMECHANGED, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE,
            SWP_NOZORDER, SetWindowLongPtrW, SetWindowPos, WS_BORDER, WS_CAPTION, WS_DLGFRAME,
            WS_MAXIMIZEBOX, WS_MINIMIZEBOX, WS_SYSMENU, WS_THICKFRAME,
        };
        let frame = (WS_BORDER
            | WS_CAPTION
            | WS_DLGFRAME
            | WS_MAXIMIZEBOX
            | WS_MINIMIZEBOX
            | WS_SYSMENU
            | WS_THICKFRAME)
            .0 as isize;
        unsafe {
            let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
            let borderless = style & !frame;
            if style != borderless {
                SetWindowLongPtrW(hwnd, GWL_STYLE, borderless);
                if GetWindowLongPtrW(hwnd, GWL_STYLE) & frame != 0 {
                    eprintln!("Não foi possível remover a moldura nativa da janela da ilha");
                    return;
                }
                if let Err(error) = SetWindowPos(
                    hwnd,
                    None,
                    0,
                    0,
                    0,
                    0,
                    SWP_FRAMECHANGED | SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER,
                ) {
                    eprintln!("Não foi possível atualizar a moldura nativa da janela da ilha: {error}");
                }
            }
        }
    }
    #[cfg(not(windows))]
    let _ = window;
}

#[cfg(windows)]
unsafe extern "system" fn no_activate_proc(
    hwnd: windows::Win32::Foundation::HWND,
    msg: u32,
    wparam: windows::Win32::Foundation::WPARAM,
    lparam: windows::Win32::Foundation::LPARAM,
    _id: usize,
    _data: usize,
) -> windows::Win32::Foundation::LRESULT {
    use windows::Win32::Foundation::LRESULT;
    use windows::Win32::UI::WindowsAndMessaging::{MA_NOACTIVATE, WM_MOUSEACTIVATE};
    if msg == WM_MOUSEACTIVATE && !ALLOW_ACTIVATE.load(Ordering::SeqCst) {
        return LRESULT(MA_NOACTIVATE as isize);
    }
    unsafe { windows::Win32::UI::Shell::DefSubclassProc(hwnd, msg, wparam, lparam) }
}

#[cfg(target_os = "macos")]
fn safe_top_inset(x: f64, width: f64, scale: f64) -> f64 {
    crate::mac_window::safe_top_inset(x, width) * scale
}

#[cfg(not(target_os = "macos"))]
fn safe_top_inset(_x: f64, _width: f64, _scale: f64) -> f64 {
    0.0
}

pub fn monitor_boxes(window: &WebviewWindow) -> Vec<MonitorBox> {
    let primary = window.primary_monitor().ok().flatten().and_then(|m| m.name().cloned());
    window
        .available_monitors()
        .unwrap_or_default()
        .iter()
        .enumerate()
        .map(|(i, m)| {
            let name = m.name().cloned().unwrap_or_else(|| format!("monitor-{i}"));
            MonitorBox {
                primary: primary.as_ref() == Some(&name),
                name,
                x: m.position().x as f64,
                y: m.position().y as f64,
                w: m.size().width as f64,
                h: m.size().height as f64,
                scale: m.scale_factor(),
                top_inset: safe_top_inset(m.position().x as f64, m.size().width as f64, m.scale_factor()),
            }
        })
        .collect()
}

pub fn place(window: &WebviewWindow, width: f64, height: f64, prefs: &UiPrefs) -> tauri::Result<()> {
    enforce_borderless(window);
    let monitors = monitor_boxes(window);
    let Some(m) = layout::pick_monitor(&monitors, prefs.monitor.as_deref()) else {
        return Ok(());
    };
    let (x, y, w, h) = layout::island_rect(m, width, height, prefs);
    #[cfg(windows)]
    if let Ok(hwnd) = window.hwnd() {
        use windows::Win32::UI::WindowsAndMessaging::{SWP_NOACTIVATE, SWP_NOZORDER, SetWindowPos};
        if unsafe { SetWindowPos(hwnd, None, x, y, w as i32, h as i32, SWP_NOZORDER | SWP_NOACTIVATE) }.is_ok() {
            enforce_borderless(window);
            return Ok(());
        }
    }
    // macOS converts physical units with the window's current screen scale, not the target monitor's.
    #[cfg(target_os = "macos")]
    {
        window.set_position(tauri::LogicalPosition::new(x as f64 / m.scale, y as f64 / m.scale))?;
        window.set_size(tauri::LogicalSize::new(w as f64 / m.scale, h as f64 / m.scale))?;
    }
    #[cfg(not(target_os = "macos"))]
    {
        window.set_position(PhysicalPosition::new(x, y))?;
        window.set_size(PhysicalSize::new(w, h))?;
    }
    enforce_borderless(window);
    Ok(())
}

#[derive(Clone, Copy, serde::Deserialize)]
pub struct HitRect {
    x: f64,
    y: f64,
    w: f64,
    h: f64,
}

#[tauri::command]
pub fn set_hit_region(rect: Option<HitRect>, window: WebviewWindow) {
    #[cfg(windows)]
    if let (Ok(hwnd), Ok(scale)) = (window.hwnd(), window.scale_factor()) {
        use windows::Win32::Graphics::Gdi::{CreateRectRgn, SetWindowRgn};
        unsafe {
            match rect {
                Some(r) => {
                    let rgn = CreateRectRgn(
                        (r.x * scale).floor() as i32,
                        (r.y * scale).floor() as i32,
                        ((r.x + r.w) * scale).ceil() as i32,
                        ((r.y + r.h) * scale).ceil() as i32,
                    );
                    SetWindowRgn(hwnd, Some(rgn), true);
                }
                None => {
                    SetWindowRgn(hwnd, None, true);
                }
            }
        }
    }
    #[cfg(target_os = "macos")]
    {
        let _ = window;
        *HIT_RECT.lock().unwrap() = rect;
    }
    #[cfg(not(any(windows, target_os = "macos")))]
    let _ = (rect, window);
}

#[cfg_attr(not(target_os = "macos"), allow(dead_code))]
pub fn contains(rect: &HitRect, x: f64, y: f64) -> bool {
    x >= rect.x && x < rect.x + rect.w && y >= rect.y && y < rect.y + rect.h
}

#[cfg(target_os = "macos")]
static HIT_RECT: std::sync::Mutex<Option<HitRect>> = std::sync::Mutex::new(None);

/// macOS has no window regions: let clicks through the transparent part by toggling cursor events.
#[cfg(target_os = "macos")]
pub fn start_cursor_watch(app: &tauri::AppHandle) {
    use tauri::Manager;
    let handle = app.clone();
    tauri::async_runtime::spawn(async move {
        let mut interval = tokio::time::interval(std::time::Duration::from_millis(50));
        let mut ignoring = false;
        loop {
            interval.tick().await;
            let Some(w) = handle.get_webview_window("main") else { continue };
            if !w.is_visible().unwrap_or(false) {
                continue;
            }
            let (Ok(cursor), Ok(origin), Ok(scale)) = (w.cursor_position(), w.outer_position(), w.scale_factor())
            else {
                continue;
            };
            let x = (cursor.x - origin.x as f64) / scale;
            let y = (cursor.y - origin.y as f64) / scale;
            let ignore = HIT_RECT.lock().unwrap().is_some_and(|r| !contains(&r, x, y));
            if ignore != ignoring && w.set_ignore_cursor_events(ignore).is_ok() {
                ignoring = ignore;
            }
        }
    });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect() -> HitRect {
        HitRect { x: 10.0, y: 0.0, w: 100.0, h: 40.0 }
    }

    #[test]
    fn point_inside_is_contained() {
        assert!(contains(&rect(), 50.0, 20.0));
    }

    #[test]
    fn left_and_top_edges_are_inside() {
        assert!(contains(&rect(), 10.0, 0.0));
    }

    #[test]
    fn right_and_bottom_edges_are_outside() {
        assert!(!contains(&rect(), 110.0, 20.0));
        assert!(!contains(&rect(), 50.0, 40.0));
    }

    #[test]
    fn point_outside_is_not_contained() {
        assert!(!contains(&rect(), 5.0, 20.0));
        assert!(!contains(&rect(), 50.0, 60.0));
    }
}
