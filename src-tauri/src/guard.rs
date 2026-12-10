use std::fs;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use sysinfo::System;
use tauri::image::Image;
use tauri::menu::{MenuBuilder, MenuItemBuilder};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindowBuilder};

use crate::models::GuardConfig;
use crate::ram_trim;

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

pub fn setup_tray(app: &AppHandle, state: Arc<GuardState>) -> tauri::Result<()> {
    let open_i = MenuItemBuilder::with_id("open", "Mở LNTRAM").build(app)?;
    let light_i = MenuItemBuilder::with_id("trim_light", "Giải phóng nhẹ").build(app)?;
    let deep_i = MenuItemBuilder::with_id("trim_deep", "Xả sâu (RAMMap)").build(app)?;
    let quit_i = MenuItemBuilder::with_id("quit", "Thoát hẳn (0 MB nền)").build(app)?;

    let menu = MenuBuilder::new(app)
        .items(&[&open_i, &light_i, &deep_i, &quit_i])
        .build()?;

    let icon = Image::from_bytes(include_bytes!("../icons/icon.png"))?;
    let st_menu = state.clone();

    TrayIconBuilder::with_id("lntram-tray")
        .icon(icon)
        .tooltip("LNTRAM — Auto-Guard")
        .menu(&menu)
        .on_menu_event(move |app_handle, event| match event.id().as_ref() {
            "open" => show_or_recreate_main_window(app_handle),
            "trim_light" => {
                std::thread::spawn(|| {
                    let _ = ram_trim::trim_light();
                });
            }
            "trim_deep" => {
                std::thread::spawn(|| {
                    let _ = ram_trim::trim_deep_rammap();
                });
            }
            "quit" => {
                st_menu.force_exit.store(true, Ordering::SeqCst);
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

/// Lightweight pure-Rust watchdog thread (zero WebView2 overhead when window is closed).
pub fn spawn_guard_thread(state: Arc<GuardState>) {
    std::thread::spawn(move || {
        let mut sys = System::new();
        let mut last_run: Option<Instant> = None;

        loop {
            std::thread::sleep(Duration::from_secs(10));
            if state.force_exit.load(Ordering::SeqCst) {
                break;
            }
            let cfg = state.get_config();
            if !cfg.enabled {
                continue;
            }
            let cooldown = Duration::from_secs((cfg.cooldown_mins as u64) * 60);
            if let Some(prev) = last_run {
                if prev.elapsed() < cooldown {
                    continue;
                }
            }
            sys.refresh_memory();
            let total = sys.total_memory();
            if total == 0 {
                continue;
            }
            let pct = ((sys.used_memory() as f64 / total as f64) * 100.0) as u32;
            if pct < cfg.threshold_pct {
                continue;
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
        }
    });
}
