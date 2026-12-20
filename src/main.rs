#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod clock_widget;
mod state;
mod timezones;

use app::ClocksApp;
use egui::{ViewportBuilder, ViewportCommand, WindowLevel};
use global_hotkey::hotkey::{Code, HotKey, Modifiers};
use global_hotkey::{GlobalHotKeyEvent, GlobalHotKeyManager, HotKeyState};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tray_icon::menu::{Menu, MenuEvent, MenuItem};
use tray_icon::{Icon, TrayIconBuilder, TrayIconEvent};

fn create_icon_rgba() -> (Vec<u8>, u32, u32) {
    let size = 32usize;
    let mut rgba = vec![0u8; size * size * 4];
    let center = (size as f32) / 2.0;
    let radius = 14.0;

    for y in 0..size {
        for x in 0..size {
            let dx = (x as f32) + 0.5 - center;
            let dy = (y as f32) + 0.5 - center;
            let dist = (dx * dx + dy * dy).sqrt();
            let idx = (y * size + x) * 4;
            if dist <= radius {
                if dist >= radius - 2.0 {
                    // White clock border
                    rgba[idx] = 255;
                    rgba[idx + 1] = 255;
                    rgba[idx + 2] = 255;
                    rgba[idx + 3] = 255;
                } else {
                    // Dark dial background
                    rgba[idx] = 28;
                    rgba[idx + 1] = 32;
                    rgba[idx + 2] = 44;
                    rgba[idx + 3] = 255;
                }
            }
        }
    }

    // Simple clock hands (12 o'clock and 3 o'clock)
    for dy in 0..9 {
        let x = 16;
        let y = 16 - dy;
        let idx = (y * size + x) * 4;
        rgba[idx] = 255;
        rgba[idx + 1] = 149;
        rgba[idx + 2] = 0;
        rgba[idx + 3] = 255;
    }
    for dx in 0..7 {
        let x = 16 + dx;
        let y = 16;
        let idx = (y * size + x) * 4;
        rgba[idx] = 255;
        rgba[idx + 1] = 255;
        rgba[idx + 2] = 255;
        rgba[idx + 3] = 255;
    }

    (rgba, size as u32, size as u32)
}

fn create_tray_icon_image() -> Icon {
    let (rgba, w, h) = create_icon_rgba();
    Icon::from_rgba(rgba, w, h).expect("valid tray icon rgba")
}

fn create_window_icon() -> Arc<egui::IconData> {
    let (rgba, width, height) = create_icon_rgba();
    Arc::new(egui::IconData {
        rgba,
        width,
        height,
    })
}

#[cfg(target_os = "windows")]
mod win_focus {
    use std::ffi::CString;

    extern "system" {
        fn FindWindowA(lp_class_name: *const u8, lp_window_name: *const u8) -> isize;
        fn ShowWindow(h_wnd: isize, n_cmd_show: i32) -> i32;
        fn SetForegroundWindow(h_wnd: isize) -> i32;
        fn IsWindowVisible(h_wnd: isize) -> i32;
        fn EnumWindows(
            lp_enum_func: extern "system" fn(isize, isize) -> i32,
            l_param: isize,
        ) -> i32;
        fn GetWindowThreadProcessId(h_wnd: isize, lpdw_process_id: *mut u32) -> u32;
        fn GetCurrentProcessId() -> u32;
        fn GetWindowTextLengthA(h_wnd: isize) -> i32;
    }

    const SW_HIDE: i32 = 0;
    const SW_RESTORE: i32 = 9;

    struct EnumData {
        pid: u32,
        hwnds: Vec<isize>,
    }

    extern "system" fn enum_proc(hwnd: isize, lparam: isize) -> i32 {
        unsafe {
            let data = &mut *(lparam as *mut EnumData);
            let mut win_pid = 0u32;
            GetWindowThreadProcessId(hwnd, &mut win_pid);
            if win_pid == data.pid && GetWindowTextLengthA(hwnd) > 0 {
                data.hwnds.push(hwnd);
            }
        }
        1
    }

    pub fn toggle_clocks_window() -> Option<bool> {
        let title = CString::new("Clocks").ok()?;
        let root_hwnd = unsafe { FindWindowA(std::ptr::null(), title.as_ptr() as *const u8) };
        if root_hwnd == 0 {
            return None;
        }

        let mut data = EnumData {
            pid: unsafe { GetCurrentProcessId() },
            hwnds: Vec::new(),
        };
        unsafe {
            EnumWindows(enum_proc, (&mut data as *mut EnumData) as isize);
        }

        let visible = unsafe { IsWindowVisible(root_hwnd) } != 0;
        let cmd = if visible { SW_HIDE } else { SW_RESTORE };
        for hwnd in data.hwnds {
            unsafe {
                ShowWindow(hwnd, cmd);
            }
        }
        if !visible {
            unsafe {
                SetForegroundWindow(root_hwnd);
            }
        }
        Some(!visible)
    }
}

fn toggle_window(ctx: &egui::Context, is_visible: &AtomicBool) {
    #[cfg(target_os = "windows")]
    if let Some(now_visible) = win_focus::toggle_clocks_window() {
        is_visible.store(now_visible, Ordering::SeqCst);
        ctx.request_repaint();
        return;
    }

    let currently_visible = is_visible.load(Ordering::SeqCst);
    if currently_visible {
        is_visible.store(false, Ordering::SeqCst);
        ctx.send_viewport_cmd(ViewportCommand::Visible(false));
    } else {
        is_visible.store(true, Ordering::SeqCst);
        ctx.send_viewport_cmd(ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(ViewportCommand::Focus);
    }
    ctx.request_repaint();
}

fn main() -> eframe::Result<()> {
    let initial_state = state::AppState::load();

    // Register global hotkey: Ctrl + Shift + Space
    let hotkey_manager = GlobalHotKeyManager::new().ok();
    let toggle_hotkey = HotKey::new(Some(Modifiers::CONTROL | Modifiers::SHIFT), Code::Space);
    if let Some(ref mgr) = hotkey_manager {
        let _ = mgr.register(toggle_hotkey);
    }

    // Build system tray icon & menu
    let tray_menu = Menu::new();
    let item_toggle = MenuItem::new("Show / Hide Clocks (Ctrl+Shift+Space)", true, None);
    let item_quit = MenuItem::new("Quit Clocks", true, None);
    let _ = tray_menu.append(&item_toggle);
    let _ = tray_menu.append(&item_quit);

    let toggle_menu_id = item_toggle.id().clone();
    let quit_menu_id = item_quit.id().clone();

    let _tray_icon = TrayIconBuilder::new()
        .with_menu(Box::new(tray_menu))
        .with_tooltip("Clocks Widget (Ctrl+Shift+Space)")
        .with_icon(create_tray_icon_image())
        .build()
        .ok();

    let is_visible = Arc::new(AtomicBool::new(true));
    let should_quit = Arc::new(AtomicBool::new(false));

    let window_level = if initial_state.always_on_top {
        WindowLevel::AlwaysOnTop
    } else {
        WindowLevel::Normal
    };

    let mut viewport = ViewportBuilder::default()
        .with_title("Clocks")
        .with_icon(create_window_icon())
        .with_decorations(false)
        .with_transparent(true)
        .with_inner_size([164.0, 108.0])
        .with_min_inner_size([164.0, 108.0])
        .with_window_level(window_level);

    if let Some(pos) = initial_state.active_clocks.first().and_then(|c| c.pos) {
        viewport = viewport.with_position(pos);
    }

    let options = eframe::NativeOptions {
        viewport,
        multisampling: 0,
        ..Default::default()
    };

    let hotkey_id = toggle_hotkey.id();
    let vis_bg = Arc::clone(&is_visible);
    let quit_bg = Arc::clone(&should_quit);

    eframe::run_native(
        "Clocks",
        options,
        Box::new(move |cc| {
            // Spawn background listener for global hotkey + tray events
            let ctx = cc.egui_ctx.clone();
            std::thread::spawn(move || {
                let hk_rx = GlobalHotKeyEvent::receiver();
                let tray_rx = TrayIconEvent::receiver();
                let menu_rx = MenuEvent::receiver();

                loop {
                    if let Ok(event) = hk_rx.try_recv() {
                        if event.id == hotkey_id && event.state == HotKeyState::Pressed {
                            toggle_window(&ctx, &vis_bg);
                        }
                    }

                    if let Ok(TrayIconEvent::Click { .. }) = tray_rx.try_recv() {
                        toggle_window(&ctx, &vis_bg);
                    }

                    if let Ok(event) = menu_rx.try_recv() {
                        if event.id == toggle_menu_id {
                            toggle_window(&ctx, &vis_bg);
                        } else if event.id == quit_menu_id {
                            quit_bg.store(true, Ordering::SeqCst);
                            ctx.send_viewport_cmd(ViewportCommand::Close);
                            ctx.request_repaint();
                            break;
                        }
                    }

                    std::thread::sleep(Duration::from_millis(40));
                }
            });

            Ok(Box::new(ClocksApp::new(cc, is_visible, should_quit)))
        }),
    )
}
