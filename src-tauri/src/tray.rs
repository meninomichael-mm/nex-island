use std::path::PathBuf;

use island_core::icon;
use island_core::state::FaceState;
use tauri::image::Image;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::AppHandle;

use crate::settings;

const TRAY_ID: &str = "island";
const TOOLTIP: &str = "NEX Island";
const ICON_PX: u32 = 32;
const APP_ICON_PX: u32 = 256;

pub fn settings_path() -> PathBuf {
    let home = std::env::var_os("USERPROFILE").map(PathBuf::from).unwrap_or_default();
    home.join(".claude").join("settings.json")
}

pub fn set_tooltip(app: &AppHandle, text: &str) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_tooltip(Some(text));
    }
}

fn face_image(face: FaceState, frame: usize) -> Image<'static> {
    Image::new_owned(icon::render(face, frame, ICON_PX), ICON_PX, ICON_PX)
}

pub fn app_icon() -> Image<'static> {
    Image::new_owned(icon::render(FaceState::Idle, 0, APP_ICON_PX), APP_ICON_PX, APP_ICON_PX)
}

pub fn set_face(app: &AppHandle, face: FaceState, frame: usize) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_icon(Some(face_image(face, frame)));
    }
}

fn open_settings(app: &AppHandle) {
    if let Err(error) = settings::open(app) {
        eprintln!("Não foi possível abrir as configurações: {error}");
    }
}

pub fn build(app: &AppHandle) -> tauri::Result<()> {
    let open = MenuItem::with_id(app, "settings", "Configurações", true, None::<&str>)?;
    let quit = MenuItem::with_id(app, "quit", "Sair", true, None::<&str>)?;
    let separator = PredefinedMenuItem::separator(app)?;
    let menu = Menu::with_items(app, &[&open, &separator, &quit])?;

    TrayIconBuilder::with_id(TRAY_ID)
        .tooltip(TOOLTIP)
        .icon(face_image(FaceState::Idle, 0))
        .menu(&menu)
        .show_menu_on_left_click(false)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "settings" => open_settings(app),
            "quit" => app.exit(0),
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                open_settings(tray.app_handle());
            }
        })
        .build(app)?;
    Ok(())
}
