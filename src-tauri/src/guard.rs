use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sysinfo::System;
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::models::GuardConfig;
use crate::{ram_trim, tray_icon};

const TRAY_ID: &str = "lntram-tray";

pub struct GuardState {
    pub config: Mutex<GuardConfig>,
    pub force_exit: AtomicBool,
}

impl GuardState {
    pub fn new() -> Arc<Self> {
        Arc::new(Self {
            config: Mutex::new(load_config()),
            force_exit: AtomicBool::new(false),
        })
    }

    pub fn is_enabled(&self) -> bool {
        self.config.lock().map(|c| c.enabled).unwrap_or(false)
    }

    pub fn get_config(&self) -> GuardConfig {
        self.config.lock().map(|c| c.clone()).unwrap_or_default()
    }

    pub fn update_config(&self, mut cfg: GuardConfig) -> Result<GuardConfig, String> {
        cfg.threshold_pct = cfg.threshold_pct.clamp(65, 95);
        cfg.cooldown_mins = cfg.cooldown_mins.clamp(1, 60);
        if cfg.mode != "light" && cfg.mode != "deep" {
            cfg.mode = "light".to_string();
        }
        if let Ok(mut guard) = self.config.lock() {
            cfg.auto_runs = guard.auto_runs;
            cfg.last_auto_freed_mb = guard.last_auto_freed_mb;
            *guard = cfg.clone();
        }
        save_config(&cfg)?;
        Ok(cfg)
    }
}

fn config_path() -> PathBuf {
    let base = std::env::var("LOCALAPPDATA").unwrap_or_else(|_| ".".to_string());
    PathBuf::from(base).join("LNTRAM").join("guard_config.json")
}

fn load_config() -> GuardConfig {
    let Ok(text) = fs::read_to_string(config_path()) else {
        return GuardConfig::default();
    };
    serde_json::from_str::<GuardConfig>(&text).unwrap_or_default()
}

fn save_config(cfg: &GuardConfig) -> Result<(), String> {
    let path = config_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(cfg).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

pub fn show_or_recreate_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
        return;
    }
    let _ = WebviewWindowBuilder::new(app, "main", WebviewUrl::App("index.html".into()))
        .title("LNTRAM")
        .inner_size(1060.0, 700.0)
        .min_inner_size(900.0, 600.0)
        .resizable(true)
        .build();
}

fn update_tray_ram(app: &AppHandle, pct: u32, used_gb: f64, total_gb: f64) {
    if let Some(tray) = app.tray_by_id(TRAY_ID) {
        let _ = tray.set_icon(Some(tray_icon::render_ram_percent_icon(pct)));
        let _ = tray.set_tooltip(Some(format!(
            "RAM: {}% ({:.2} / {:.2} GB)",
            pct, used_gb, total_gb
        )));
    }
}

pub fn remove_tray(app: &AppHandle) {
    let _ = app.remove_tray_by_id(TRAY_ID);
}

fn build_tray_menu(app: &AppHandle, is_en: bool) -> tauri::Result<tauri::menu::Menu<tauri::Wry>> {
    let (open_lbl, light_lbl, deep_lbl, quit_lbl) = if is_en {
        ("Open LNTRAM", "Light Trim", "Deep Purge (RAMMap)", "Quit (0 MB idle)")
    } else {
        ("Mở LNTRAM", "Giải phóng nhẹ", "Xả sâu (RAMMap)", "Thoát hẳn (0 MB nền)")
    };
    let open_i = MenuItemBuilder::with_id("open", open_lbl).build(app)?;
    let light_i = MenuItemBuilder::with_id("trim_light", light_lbl).build(app)?;
    let deep_i = MenuItemBuilder::with_id("trim_deep", deep_lbl).build(app)?;
    let quit_i = MenuItemBuilder::with_id("quit", quit_lbl).build(app)?;
    MenuBuilder::new(app)
        .items(&[&open_i, &light_i, &deep_i, &quit_i])
        .build()
}

pub fn update_tray_language(app: &AppHandle, lang: &str) {
    let is_en = lang.eq_ignore_ascii_case("en");
    if let (Some(tray), Ok(menu)) = (app.tray_by_id(TRAY_ID), build_tray_menu(app, is_en)) {
        let _ = tray.set_menu(Some(menu));
    }
}

pub fn setup_tray(app: &AppHandle, state: Arc<GuardState>) -> tauri::Result<()> {
    let menu = build_tray_menu(app, false)?;

    let mut sys = System::new();
    sys.refresh_memory();
    let total = sys.total_memory().max(1);
    let used = sys.used_memory();
    let init_pct = ((used as f64 / total as f64) * 100.0).round() as u32;
    let init_icon = tray_icon::render_ram_percent_icon(init_pct);
    let init_tip = format!(
        "RAM: {}% ({:.2} / {:.2} GB)",
        init_pct,
        used as f64 / (1024.0 * 1024.0 * 1024.0),
        total as f64 / (1024.0 * 1024.0 * 1024.0)
    );

    let st_menu = state.clone();
    TrayIconBuilder::with_id(TRAY_ID)
        .icon(init_icon)
        .tooltip(init_tip)
        .menu(&menu)
        .on_menu_event(move |app_handle, event| match event.id().as_ref() {
            "open" => show_or_recreate_main_window(app_handle),
            "trim_light" => {
                let ah = app_handle.clone();
                std::thread::spawn(move || {
                    let _ = ram_trim::trim_light();
                    refresh_tray_once(&ah);
                });
            }
            "trim_deep" => {
                let ah = app_handle.clone();
                std::thread::spawn(move || {
                    let _ = ram_trim::trim_deep_rammap();
                    refresh_tray_once(&ah);
                });
            }
            "quit" => {
                st_menu.force_exit.store(true, Ordering::SeqCst);
                remove_tray(app_handle);
                app_handle.exit(0);
            }
            _ => {}
        })
        .on_tray_icon_event(|tray, event| {
            if let TrayIconEvent::Click {
                button: MouseButton::Left,
                button_state: MouseButtonState::Up,
                ..
            } = event
            {
                show_or_recreate_main_window(tray.app_handle());
            }
        })
        .build(app)?;

    Ok(())
}

fn refresh_tray_once(app: &AppHandle) {
    let mut sys = System::new();
    sys.refresh_memory();
    let total = sys.total_memory().max(1);
    let used = sys.used_memory();
    let pct = ((used as f64 / total as f64) * 100.0).round() as u32;
    update_tray_ram(
        app,
        pct,
        used as f64 / (1024.0 * 1024.0 * 1024.0),
        total as f64 / (1024.0 * 1024.0 * 1024.0),
    );
}

/// Pure-Rust monitor thread: updates live %RAM tray icon every 3s & triggers Auto-Guard when enabled.
pub fn spawn_guard_thread(app: AppHandle, state: Arc<GuardState>) {
    std::thread::spawn(move || {
        let mut sys = System::new();
        let mut last_run: Option<Instant> = None;
        let mut last_pct: u32 = 999;

        loop {
            std::thread::sleep(Duration::from_secs(3));
            if state.force_exit.load(Ordering::SeqCst) {
                break;
            }
            sys.refresh_memory();
            let total = sys.total_memory();
            if total == 0 {
                continue;
            }
            let used = sys.used_memory();
            let pct = ((used as f64 / total as f64) * 100.0).round() as u32;
            if pct != last_pct {
                last_pct = pct;
                update_tray_ram(
                    &app,
                    pct,
                    used as f64 / (1024.0 * 1024.0 * 1024.0),
                    total as f64 / (1024.0 * 1024.0 * 1024.0),
                );
            }

            let cfg = state.get_config();
            if !cfg.enabled || pct < cfg.threshold_pct {
                continue;
            }
            let cooldown = Duration::from_secs((cfg.cooldown_mins as u64) * 60);
            if let Some(prev) = last_run {
                if prev.elapsed() < cooldown {
                    continue;
                }
            }

            let res = if cfg.mode == "deep" {
                ram_trim::trim_deep_rammap()
            } else {
                ram_trim::trim_light()
            };
            last_run = Some(Instant::now());
            if let Ok(mut guard) = state.config.lock() {
                guard.auto_runs += 1;
                guard.last_auto_freed_mb = res.freed_mb;
            }
            refresh_tray_once(&app);
        }
    });
}
