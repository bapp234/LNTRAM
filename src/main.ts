import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import type {
  ApplyResult,
  BackupInfo,
  CleanRunResult,
  CleanSummary,
  LiveRamStats,
  StartupAndServices,
  SystemSnapshot,
  TrimResult,
  UpdateCheckResult,
} from "./types";
import { bindFreezeAndNetControls, loadFreezeConfig, loadNetworkStatus } from "./freeze_net_ui";
import { bindGuardControls, loadGuardConfig, updateGuardStatLine } from "./guard_ui";
import { bindHardwareControls } from "./hw_ui";
import { applyStaticI18n, getLang, isEn, setLang, t } from "./i18n";
import { bindPresetBar, bindProcQuickActions } from "./preset_ui";
import { bindSchedulerControls, loadSchedulerConfig } from "./scheduler_ui";
import { initTweakControls, loadTweaks } from "./tweak_ui";
import { bindV05Controls, loadAutostart, populateDiskMapDrives } from "./v05_ui";
import {
  escapeHtml,
  renderBackup,
  renderCleanSummary,
  renderOverview,
  renderStartupAndServices,
  updateLiveRamBar,
} from "./views";

interface ProgressEvent {
  step: number;
  total: number;
  label: string;
}

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

let activeTab = "overview";
let cleanCache: CleanSummary | null = null;
let activeDriveFilter = "ALL";
let lastSnapshot: SystemSnapshot | null = null;
let lastRamMb = 0;
let busy = false;
let overviewLoaded = false;
let tweaksLoaded = false;
let netLoaded = false;
let servicesLoaded = false;
let liveTicking = false;

function showNotice(msg: string, kind: "info" | "ok" | "err" = "info"): void {
  const el = $("notice");
  el.textContent = msg;
  el.className = `notice ${kind === "info" ? "" : kind}`.trim();
}

function setProgress(active: boolean, label = "", pct?: number): void {
  const wrap = $("progress-wrap");
  const fill = $("progress-fill");
  const text = $("progress-text");
  wrap.classList.toggle("hidden", !active);
  if (!active) return;
  text.textContent = label;
  if (pct === undefined) {
    fill.classList.add("indeterminate");
    fill.style.width = "";
  } else {
    fill.classList.remove("indeterminate");
    fill.style.width = `${Math.max(4, Math.min(100, pct))}%`;
  }
}

function setButtonBusy(btn: HTMLButtonElement, isBusy: boolean, label: string): void {
  btn.disabled = isBusy;
  btn.innerHTML = isBusy ? `<span class="spinner"></span>${label}` : label;
}

function setupTabs(): void {
  const tabs = document.querySelectorAll<HTMLButtonElement>(".tab");
  tabs.forEach((tab) => {
    tab.addEventListener("click", () => {
      activeTab = tab.dataset.tab ?? "overview";
      tabs.forEach((t) => t.classList.toggle("active", t === tab));
      document.querySelectorAll<HTMLElement>(".view").forEach((v) => {
        v.classList.toggle("active", v.id === `tab-${activeTab}`);
      });
      void loadActiveTab();
    });
  });
}

function bindStartupDeletes(): void {
  document.querySelectorAll<HTMLButtonElement>(".btn-del-startup").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const loc = btn.dataset.loc ?? "";
      const name = btn.dataset.name ?? "";
      if (!confirm(isEn() ? `Disable startup item "${name}" (${loc})?` : `Tắt tự khởi động "${name}" (${loc})?`)) return;
      setProgress(true, isEn() ? `Disabling ${name}...` : `Đang tắt ${name}...`);
      try {
        await invoke("remove_startup_item", { location: loc, name });
        showNotice(isEn() ? `Disabled ${name}.` : `Đã tắt ${name}.`, "ok");
        await loadServices();
      } catch (err) {
        showNotice(String(err), "err");
      } finally {
        setProgress(false);
      }
    });
  });
}

function bindRestoreButton(): void {
  const btn = document.getElementById("btn-restore") as HTMLButtonElement | null;
  if (!btn) return;
  btn.addEventListener("click", async () => {
    if (busy || !confirm(isEn() ? "Restore all Registry & Service settings to defaults?" : "Khôi phục toàn bộ Registry & dịch vụ về ban đầu?")) return;
    busy = true;
    setButtonBusy(btn, true, t("btn_restore_busy"));
    setProgress(true, `${t("btn_restore_busy")}...`, 5);
    try {
      const res = await invoke<ApplyResult>("restore_backup");
      showNotice(
        res.failed.length > 0
          ? isEn()
            ? `Restored with error: ${res.failed[0]}`
            : `Khôi phục xong nhưng lỗi: ${res.failed[0]}`
          : isEn()
            ? "Restored to original state. Restart Windows to complete."
            : "Đã khôi phục nguyên bản. Khởi động lại máy để hoàn tất.",
        res.failed.length > 0 ? "err" : "ok"
      );
      await loadOverview();
      await loadBackup();
    } catch (err) {
      showNotice(String(err), "err");
    } finally {
      busy = false;
      setProgress(false);
    }
  });
}

async function loadOverview(): Promise<void> {
  const snap = await invoke<SystemSnapshot>("get_system_snapshot");
  lastSnapshot = snap;
  lastRamMb = snap.ram_used_mb;
  overviewLoaded = true;
  renderOverview(snap);
  bindProcQuickActions({
    onNotify: showNotice,
    onProgress: (active, label = "") => setProgress(active, label),
    onRefreshOverview: loadOverview,
  });
  await Promise.all([loadGuardConfig(), loadAutostart()]);
}

async function tickLiveRam(): Promise<void> {
  if (liveTicking || busy || activeTab !== "overview" || document.hidden || !overviewLoaded) return;
  liveTicking = true;
  try {
    const st = await invoke<LiveRamStats>("get_live_ram_stats");
    lastRamMb = st.ram_used_mb;
    updateLiveRamBar(st);
    updateGuardStatLine(st);
  } catch {
    // Ignore transient polling errors
  } finally {
    liveTicking = false;
  }
}

function bindServiceToggles(): void {
  document.querySelectorAll<HTMLButtonElement>(".btn-toggle-svc").forEach((btn) => {
    btn.addEventListener("click", async () => {
      if (busy) return;
      const name = btn.dataset.name ?? "";
      const mode = btn.dataset.mode ?? "manual";
      busy = true;
      setProgress(true, isEn() ? `Switching ${name} to ${mode}...` : `Đang chuyển ${name} sang ${mode}...`);
      try {
        await invoke("toggle_single_service", { name, mode });
        showNotice(
          isEn()
            ? `Switched ${name} to ${mode} (backup saved).`
            : `Đã chuyển ${name} sang ${mode} (đã lưu Backup).`,
          "ok"
        );
        await loadServices();
      } catch (err) {
        showNotice(String(err), "err");
      } finally {
        busy = false;
        setProgress(false);
      }
    });
  });
}

async function loadServices(): Promise<void> {
  const data = await invoke<StartupAndServices>("list_startup_and_services");
  servicesLoaded = true;
  renderStartupAndServices(data);
  bindStartupDeletes();
  bindServiceToggles();
}

async function loadBackup(): Promise<void> {
  const info = await invoke<BackupInfo>("get_backup_info");
  renderBackup(info, lastRamMb);
  bindRestoreButton();
}

async function loadActiveTab(force = false): Promise<void> {
  if (activeTab === "scheduler") {
    try {
      await Promise.all([loadSchedulerConfig(), loadFreezeConfig()]);
    } catch (err) {
      showNotice(String(err), "err");
    }
    return;
  }
  const needsSpinner =
    force ||
    (activeTab === "overview" && !overviewLoaded) ||
    (activeTab === "optimizer" && (!tweaksLoaded || !netLoaded)) ||
    (activeTab === "services" && !servicesLoaded);
  if (needsSpinner) setProgress(true, t("loading"));
  try {
    if (activeTab === "overview") {
      await loadOverview();
    } else if (activeTab === "optimizer") {
      const jobs: Promise<void>[] = [];
      if (force || !tweaksLoaded) {
        jobs.push(loadTweaks().then(() => { tweaksLoaded = true; }));
      }
      if (force || !netLoaded) {
        jobs.push(loadNetworkStatus().then(() => { netLoaded = true; }));
      }
      if (jobs.length > 0) await Promise.all(jobs);
    } else if (activeTab === "services") {
      if (force || !servicesLoaded) await loadServices();
    } else if (activeTab === "cleaner" && cleanCache) {
      renderCleanSummary(cleanCache, activeDriveFilter);
      bindDriveFilter();
    } else if (activeTab === "backup") {
      await loadBackup();
    }
  } catch (err) {
    showNotice(String(err), "err");
  } finally {
    if (needsSpinner) setProgress(false);
  }
}

function bindDriveFilter(): void {
  document.querySelectorAll<HTMLButtonElement>("#drive-filter .seg-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      activeDriveFilter = btn.dataset.drive ?? "ALL";
      if (cleanCache) {
        renderCleanSummary(cleanCache, activeDriveFilter);
        bindDriveFilter();
      }
    });
  });
}

async function scanJunk(): Promise<void> {
  if (busy) return;
  busy = true;
  const btn = $<HTMLButtonElement>("btn-scan-junk");
  setButtonBusy(btn, true, t("btn_scan_busy"));
  setProgress(true, isEn() ? "Scanning all drives in parallel..." : "Đang quét song song rác trên tất cả các ổ đĩa...");
  try {
    cleanCache = await invoke<CleanSummary>("scan_junk");
    populateDiskMapDrives(cleanCache.drives.map((d) => d.letter));
    renderCleanSummary(cleanCache, activeDriveFilter);
    bindDriveFilter();
  } catch (err) {
    showNotice(String(err), "err");
  } finally {
    busy = false;
    setButtonBusy(btn, false, t("btn_scan"));
    setProgress(false);
  }
}

async function runClean(): Promise<void> {
  if (busy) return;
  const ids = Array.from(document.querySelectorAll<HTMLInputElement>(".clean-chk"))
    .filter((c) => c.checked)
    .map((c) => c.dataset.id ?? "")
    .filter(Boolean);
  if (ids.length === 0) {
    showNotice(isEn() ? "Select at least 1 junk category to clean." : "Chọn ít nhất 1 hạng mục rác để dọn.", "err");
    return;
  }
  if (!confirm(isEn() ? `Clean ${ids.length} selected junk categories?` : `Xác nhận dọn ${ids.length} hạng mục rác đã chọn?`)) return;
  busy = true;
  const btn = $<HTMLButtonElement>("btn-run-clean");
  setButtonBusy(btn, true, t("btn_clean_busy"));
  setProgress(true, isEn() ? "Cleaning selected files (skipping locked files)..." : "Đang xóa file rác đã chọn (bỏ qua file đang mở)...");
  try {
    const res = await invoke<CleanRunResult>("run_clean", { ids });
    showNotice(
      isEn()
        ? `Cleaned ${res.freed_mb.toFixed(1)} MB (${res.deleted_files} files).`
        : `Đã dọn ${res.freed_mb.toFixed(1)} MB (${res.deleted_files} file).`,
      "ok"
    );
    cleanCache = await invoke<CleanSummary>("scan_junk");
    populateDiskMapDrives(cleanCache.drives.map((d) => d.letter));
    renderCleanSummary(cleanCache, activeDriveFilter);
    bindDriveFilter();
    await loadOverview();
  } catch (err) {
    showNotice(String(err), "err");
  } finally {
    busy = false;
    setButtonBusy(btn, false, t("btn_clean"));
    setProgress(false);
  }
}

void listen<ProgressEvent>("work-progress", (ev) => {
  const { step, total, label } = ev.payload;
  const pct = total > 0 ? Math.round((step / total) * 100) : 0;
  setProgress(true, `${step}/${total} — ${label}`, pct);
});

async function runTrim(mode: "light" | "deep"): Promise<void> {
  if (busy) return;
  busy = true;
  const btn = $<HTMLButtonElement>(mode === "deep" ? "btn-trim-deep" : "btn-trim-light");
  const baseLabel = mode === "deep" ? t("btn_trim_deep") : t("btn_trim_light");
  setButtonBusy(btn, true, mode === "deep" ? t("btn_trim_deep_busy") : t("btn_trim_light_busy"));
  setProgress(
    true,
    mode === "deep"
      ? isEn()
        ? "Purging Working Sets, File Cache, Modified & Standby (RAMMap)..."
        : "Đang xả Working Sets, File Cache, Modified & Standby (chuẩn RAMMap)..."
      : isEn()
        ? "Trimming idle background processes..."
        : "Đang thu hồi RAM tiến trình nền rảnh..."
  );
  try {
    const res = await invoke<TrimResult>("trim_ram", { mode });
    const afterGb = (res.ram_after_mb / 1024).toFixed(2);
    showNotice(
      isEn()
        ? `Freed ~${res.freed_mb.toFixed(0)} MB (RAM now ${afterGb} GB).`
        : `Đã giải phóng ~${res.freed_mb.toFixed(0)} MB (RAM hiện còn ${afterGb} GB).`,
      "ok"
    );
    await loadOverview();
  } catch (err) {
    showNotice(String(err), "err");
  } finally {
    busy = false;
    setButtonBusy(btn, false, baseLabel);
    setProgress(false);
  }
}

async function checkUpdate(): Promise<void> {
  if (busy) return;
  busy = true;
  const btn = $<HTMLButtonElement>("btn-check-update");
  setButtonBusy(btn, true, t("btn_upd_busy"));
  setProgress(true, isEn() ? "Checking GitHub Releases..." : "Đang kiểm tra bản mới trên GitHub Releases...");
  try {
    const res = await invoke<UpdateCheckResult>("check_github_update");
    const out = $("update-result");
    if (res.has_update && res.download_url) {
      const msg = isEn()
        ? `New version <strong>${escapeHtml(res.latest_version)}</strong> available (current v${escapeHtml(res.current_version)}).`
        : `Có bản mới <strong>${escapeHtml(res.latest_version)}</strong> (hiện tại v${escapeHtml(res.current_version)}).`;
      out.innerHTML = `${msg} <button id="btn-install-upd" class="btn primary sm" style="margin-left:8px">${t("btn_install_now")}</button>`;
      $("btn-install-upd").addEventListener("click", async () => {
        setProgress(true, isEn() ? `Downloading ${res.latest_version}...` : `Đang tải ${res.latest_version}...`);
        try {
          await invoke("install_github_update", { downloadUrl: res.download_url });
        } catch (err) {
          showNotice(String(err), "err");
          setProgress(false);
        }
      });
    } else {
      out.textContent = isEn()
        ? `You are on the latest version (${res.latest_version}).`
        : `Bạn đang dùng bản mới nhất (${res.latest_version}).`;
    }
  } catch (err) {
    $("update-result").textContent = String(err);
  } finally {
    busy = false;
    setButtonBusy(btn, false, "Update");
    setProgress(false);
  }
}

applyStaticI18n();
void invoke("set_tray_language", { lang: getLang() }).catch(() => {});
setupTabs();
initTweakControls({
  getSnapshot: () => lastSnapshot,
  isBusy: () => busy,
  setBusy: (v) => {
    busy = v;
  },
  setButtonBusy,
  onNotify: showNotice,
  onProgress: setProgress,
  onOverviewRefresh: loadOverview,
});
$("btn-lang").addEventListener("click", () => {
  setLang(getLang() === "vi" ? "en" : "vi");
  void loadActiveTab(true);
});
$("btn-refresh").addEventListener("click", () => void loadActiveTab(true));
$("btn-trim-light").addEventListener("click", () => void runTrim("light"));
$("btn-trim-deep").addEventListener("click", () => void runTrim("deep"));
bindGuardControls(showNotice);
bindSchedulerControls(showNotice);
bindFreezeAndNetControls({
  onNotify: showNotice,
  onProgress: (active, label = "") => setProgress(active, label),
});
bindV05Controls({
  onNotify: showNotice,
  onProgress: (active, label = "") => setProgress(active, label),
});
bindPresetBar({
  onNotify: showNotice,
  onProgress: (active, label = "") => setProgress(active, label),
  onRefreshOverview: loadOverview,
});
bindHardwareControls({
  onNotify: showNotice,
  onProgress: (active, label = "") => setProgress(active, label),
  onRefresh: () => loadActiveTab(true),
});
$("btn-check-update").addEventListener("click", () => void checkUpdate());
$("btn-scan-junk").addEventListener("click", () => void scanJunk());
$("btn-run-clean").addEventListener("click", () => void runClean());
$("btn-widgets").addEventListener("click", () => void invoke("open_taskbar_settings"));
$("btn-admin").addEventListener("click", () => void invoke("relaunch_as_admin"));
$("btn-jump-opt").addEventListener("click", () => {
  document.querySelector<HTMLButtonElement>('.tab[data-tab="optimizer"]')?.click();
});
void loadOverview();
window.setInterval(() => void tickLiveRam(), 2500);
