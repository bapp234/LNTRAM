mod bloat_uwp;
mod cleaner;
mod diagnostics;
mod disk_map;
mod freezer;
mod guard;
mod models;
mod net_ops;
mod proc_actions;
mod ram_trim;
mod scheduler;
mod scheduler_win;
mod snapshot;
mod telemetry;
mod tray_icon;
mod tweaks;
mod updater;

use std::sync::atomic::Ordering;
use std::sync::Arc;

use freezer::FreezerState;
use guard::GuardState;
use models::{
    ApplyResult, BackupInfo, CleanRunResult, CleanSummary, DiagnosticReport, DiskMapResult,
    FreezeConfig, GuardConfig, LiveRamStats, NetworkStatus, SchedulerConfig, StartupAndServices,
    SystemSnapshot, TrimResult, TweakStatus, UpdateCheckResult, UwpAppItem, UwpRemoveResult,
};
use scheduler::SchedulerState;
use tauri::{Manager, RunEvent, State};

#[tauri::command]
async fn run_system_diagnostics() -> Result<DiagnosticReport, String> {
    tauri::async_runtime::spawn_blocking(diagnostics::run_system_diagnostics)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_system_snapshot() -> Result<SystemSnapshot, String> {
    tauri::async_runtime::spawn_blocking(telemetry::build_system_snapshot)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_live_ram_stats(state: State<'_, Arc<GuardState>>) -> Result<LiveRamStats, String> {
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || telemetry::read_live_ram_stats(&st))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_tweaks() -> Result<Vec<TweakStatus>, String> {
    tauri::async_runtime::spawn_blocking(tweaks::list_tweaks)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn apply_tweaks(app: tauri::AppHandle, ids: Vec<String>) -> Result<ApplyResult, String> {
    tauri::async_runtime::spawn_blocking(move || tweaks::apply_tweaks(&app, ids))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn revert_single_tweak(id: String) -> Result<ApplyResult, String> {
    tauri::async_runtime::spawn_blocking(move || tweaks::revert::revert_single_tweak(&id))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn restore_backup(app: tauri::AppHandle) -> Result<ApplyResult, String> {
    tauri::async_runtime::spawn_blocking(move || tweaks::restore_backup(&app))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn get_backup_info() -> Result<BackupInfo, String> {
    tauri::async_runtime::spawn_blocking(snapshot::get_backup_info)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn list_startup_and_services() -> Result<StartupAndServices, String> {
    tauri::async_runtime::spawn_blocking(|| StartupAndServices {
        startups: tweaks::svc_ops::list_startup_items(),
        services: tweaks::svc_ops::list_tracked_services(),
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn remove_startup_item(location: String, name: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || tweaks::svc_ops::remove_startup_item(&location, &name))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn toggle_single_service(name: String, mode: String) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || tweaks::toggle_single_service(&name, &mode))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn trim_ram(mode: String) -> Result<TrimResult, String> {
    tauri::async_runtime::spawn_blocking(move || {
        if mode == "deep" {
            ram_trim::trim_deep_rammap()
        } else {
            ram_trim::trim_light()
        }
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_guard_config(state: State<'_, Arc<GuardState>>) -> Result<GuardConfig, String> {
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || st.get_config())
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_guard_config(
    state: State<'_, Arc<GuardState>>,
    config: GuardConfig,
) -> Result<GuardConfig, String> {
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || st.update_config(config))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn get_scheduler_config(state: State<'_, Arc<SchedulerState>>) -> Result<SchedulerConfig, String> {
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || st.get_config())
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_scheduler_config(
    state: State<'_, Arc<SchedulerState>>,
    config: SchedulerConfig,
) -> Result<SchedulerConfig, String> {
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || st.update_config(config))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn reset_scheduler_defaults(
    state: State<'_, Arc<SchedulerState>>,
) -> Result<SchedulerConfig, String> {
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        let mut cfg = st.get_config();
        cfg.whitelist = SchedulerConfig::default_whitelist();
        cfg.boost_apps = SchedulerConfig::default_boost_apps();
        st.update_config(cfg)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn get_freeze_config(state: State<'_, Arc<FreezerState>>) -> Result<FreezeConfig, String> {
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || st.get_config())
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_freeze_config(
    state: State<'_, Arc<FreezerState>>,
    config: FreezeConfig,
) -> Result<FreezeConfig, String> {
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || st.update_config(config))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn freeze_app(state: State<'_, Arc<FreezerState>>, name: String) -> Result<FreezeConfig, String> {
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || st.freeze_app_by_name(&name))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn resume_app(state: State<'_, Arc<FreezerState>>, name: String) -> Result<FreezeConfig, String> {
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || st.resume_app_by_name(&name))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn resume_all_apps(state: State<'_, Arc<FreezerState>>) -> Result<FreezeConfig, String> {
    let st = state.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        st.resume_all_now();
        st.get_config()
    })
    .await
    .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_network_status() -> Result<NetworkStatus, String> {
    tauri::async_runtime::spawn_blocking(net_ops::get_network_status)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_dns_preset(preset: String) -> Result<NetworkStatus, String> {
    tauri::async_runtime::spawn_blocking(move || net_ops::set_dns_preset(&preset))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn set_tcp_nodelay(enable: bool) -> Result<NetworkStatus, String> {
    tauri::async_runtime::spawn_blocking(move || net_ops::set_tcp_nodelay(enable))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn flush_dns() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(net_ops::flush_dns)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn scan_disk_map(path: String) -> Result<DiskMapResult, String> {
    tauri::async_runtime::spawn_blocking(move || disk_map::scan_disk_map(&path))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn open_in_explorer(path: String) -> Result<(), String> {
    disk_map::open_in_explorer(&path)
}

#[tauri::command]
async fn scan_uwp_bloat() -> Result<Vec<UwpAppItem>, String> {
    tauri::async_runtime::spawn_blocking(bloat_uwp::scan_uwp_bloat)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn remove_uwp_packages(packages: Vec<String>) -> Result<UwpRemoveResult, String> {
    tauri::async_runtime::spawn_blocking(move || bloat_uwp::remove_uwp_packages(packages))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn get_autostart() -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(tweaks::autostart::is_autostart_enabled)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn set_autostart(enable: bool) -> Result<bool, String> {
    tauri::async_runtime::spawn_blocking(move || tweaks::autostart::set_autostart(enable))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn trim_single_app(name: String) -> Result<f64, String> {
    tauri::async_runtime::spawn_blocking(move || proc_actions::trim_app_by_name(&name))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn eco_qos_single_app(name: String) -> Result<u32, String> {
    tauri::async_runtime::spawn_blocking(move || proc_actions::eco_qos_app_by_name(&name))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn apply_scenario_preset(
    preset: String,
    guard: State<'_, Arc<GuardState>>,
    sched: State<'_, Arc<SchedulerState>>,
    freezer: State<'_, Arc<FreezerState>>,
) -> Result<String, String> {
    let g = guard.inner().clone();
    let s = sched.inner().clone();
    let f = freezer.inner().clone();
    tauri::async_runtime::spawn_blocking(move || {
        proc_actions::apply_scenario_preset(&preset, &g, &s, &f)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn scan_junk() -> Result<CleanSummary, String> {
    tauri::async_runtime::spawn_blocking(cleaner::scan_junk)
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn run_clean(ids: Vec<String>) -> Result<CleanRunResult, String> {
    tauri::async_runtime::spawn_blocking(move || cleaner::run_clean(ids))
        .await
        .map_err(|e| e.to_string())
}

#[tauri::command]
async fn check_github_update() -> Result<UpdateCheckResult, String> {
    tauri::async_runtime::spawn_blocking(updater::check_github_update)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn install_github_update(
    app: tauri::AppHandle,
    state: State<'_, Arc<GuardState>>,
    sched: State<'_, Arc<SchedulerState>>,
    freezer: State<'_, Arc<FreezerState>>,
    download_url: String,
) -> Result<(), String> {
    tauri::async_runtime::spawn_blocking(move || updater::download_and_apply_update(&download_url))
        .await
        .map_err(|e| e.to_string())??;
    state.force_exit.store(true, Ordering::SeqCst);
    sched.stop_flag.store(true, Ordering::SeqCst);
    sched.restore_all_now();
    freezer.stop_flag.store(true, Ordering::SeqCst);
    freezer.resume_all_now();
    guard::remove_tray(&app);
    app.exit(0);
    Ok(())
}

#[tauri::command]
fn set_tray_language(app: tauri::AppHandle, lang: String) {
    guard::update_tray_language(&app, &lang);
}

#[tauri::command]
async fn set_power_profile(mode: String) -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(move || tweaks::hw_ops::apply_power_mode(&mode))
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn run_ssd_trim() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(tweaks::hw_ops::run_ssd_trim)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
async fn run_winsxs_cleanup() -> Result<String, String> {
    tauri::async_runtime::spawn_blocking(tweaks::hw_ops::run_winsxs_cleanup)
        .await
        .map_err(|e| e.to_string())?
}

#[tauri::command]
fn open_taskbar_settings() -> Result<(), String> {
    std::process::Command::new("cmd")
        .args(["/C", "start", "", "ms-settings:taskbar"])
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("Không mở được Settings: {e}"))
}

#[tauri::command]
fn relaunch_as_admin(app: tauri::AppHandle, state: State<'_, Arc<GuardState>>) -> Result<(), String> {
    tweaks::reg_ops::relaunch_as_admin()?;
    if cfg!(debug_assertions) {
        if let Some(win) = app.get_webview_window("main") {
            let _ = win.hide();
        }
    } else {
        state.force_exit.store(true, Ordering::SeqCst);
        guard::remove_tray(&app);
        app.exit(0);
    }
    Ok(())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let guard_state = GuardState::new();
    let sched_state = SchedulerState::new();
    let freeze_state = FreezerState::new();

    // Safety net: ensure all frozen apps & throttled processes resume if LNTRAM panics
    let panic_freeze = freeze_state.clone();
    let panic_sched = sched_state.clone();
    let prev_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        panic_freeze.resume_all_now();
        panic_sched.restore_all_now();
        prev_hook(info);
    }));

    let tray_state = guard_state.clone();
    let tray_sched = sched_state.clone();
    let tray_freeze = freeze_state.clone();
    let bg_state = guard_state.clone();
    let bg_sched = sched_state.clone();
    let bg_freeze = freeze_state.clone();
    let exit_state = guard_state.clone();
    let exit_sched = sched_state.clone();
    let exit_freeze = freeze_state.clone();

    let start_minimized = std::env::args().any(|a| a == "--minimized");

    let app = tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| {
            guard::show_or_recreate_main_window(app);
        }))
        .manage(guard_state)
        .manage(sched_state)
        .manage(freeze_state)
        .setup(move |app| {
            guard::setup_tray(app.handle(), tray_state, tray_sched, tray_freeze)?;
            guard::spawn_guard_thread(app.handle().clone(), bg_state);
            scheduler::spawn_scheduler_thread(bg_sched);
            freezer::spawn_freezer_thread(bg_freeze);
            if start_minimized {
                if let Some(win) = app.get_webview_window("main") {
                    let _ = win.close();
                }
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            run_system_diagnostics,
            get_system_snapshot,
            get_live_ram_stats,
            list_tweaks,
            apply_tweaks,
            revert_single_tweak,
            restore_backup,
            get_backup_info,
            list_startup_and_services,
            remove_startup_item,
            toggle_single_service,
            trim_ram,
            get_guard_config,
            set_guard_config,
            get_scheduler_config,
            set_scheduler_config,
            reset_scheduler_defaults,
            get_freeze_config,
            set_freeze_config,
            freeze_app,
            resume_app,
            resume_all_apps,
            get_network_status,
            set_dns_preset,
            set_tcp_nodelay,
            flush_dns,
            scan_disk_map,
            open_in_explorer,
            scan_uwp_bloat,
            remove_uwp_packages,
            get_autostart,
            set_autostart,
            trim_single_app,
            eco_qos_single_app,
            apply_scenario_preset,
            scan_junk,
            run_clean,
            check_github_update,
            install_github_update,
            open_taskbar_settings,
            relaunch_as_admin,
            set_tray_language,
            set_power_profile,
            run_ssd_trim,
            run_winsxs_cleanup
        ])
        .build(tauri::generate_context!())
        .expect("failed to build LNTRAM application");

    app.run(move |app_handle, event| {
        if let RunEvent::ExitRequested { api, .. } = event {
            // Hybrid Tray: keep pure-Rust core (~6 MB) when any background engine or minimized boot is active
            let keep_bg = start_minimized
                || exit_state.is_enabled()
                || exit_sched.is_enabled()
                || exit_freeze.is_enabled()
                || exit_freeze.has_frozen();
            if keep_bg && !exit_state.force_exit.load(Ordering::SeqCst) {
                api.prevent_exit();
            } else {
                exit_sched.stop_flag.store(true, Ordering::SeqCst);
                exit_sched.restore_all_now();
                exit_freeze.stop_flag.store(true, Ordering::SeqCst);
                exit_freeze.resume_all_now();
                guard::remove_tray(app_handle);
            }
        }
    });
}
