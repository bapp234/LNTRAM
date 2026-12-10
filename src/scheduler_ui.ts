import { invoke } from "@tauri-apps/api/core";
import { isEn, t } from "./i18n";
import type { SchedulerConfig } from "./types";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

function parseCsvNames(raw: string): string[] {
  return raw
    .split(/[,\n;]+/)
    .map((s) => s.trim().toLowerCase().replace(/\.exe$/i, ""))
    .filter((s) => s.length > 0);
}

function renderScheduler(cfg: SchedulerConfig): void {
  $<HTMLInputElement>("sched-enabled").checked = cfg.enabled;
  $<HTMLInputElement>("sched-eco-qos").checked = cfg.eco_qos_bg;
  $<HTMLInputElement>("sched-spike").checked = cfg.spike_guard;
  $<HTMLInputElement>("sched-ecore").checked = cfg.ecore_pin_bg;
  $<HTMLInputElement>("sched-ecore").disabled = !cfg.hybrid_cpu_detected;
  $<HTMLInputElement>("sched-boost-on").checked = cfg.auto_boost_heavy;

  const ecoreRow = $("sched-ecore-row");
  ecoreRow.classList.toggle("disabled", !cfg.hybrid_cpu_detected);

  const badge = $("sched-state-badge");
  badge.className = cfg.enabled ? "chip ok" : "chip";
  badge.textContent = cfg.enabled ? t("state_on") : t("state_off");

  $("sched-throttled").textContent = `${cfg.throttled_count} ${t("procs_unit")}`;
  $("sched-spikes").textContent = isEn()
    ? `${cfg.spikes_caught} caught`
    : `${cfg.spikes_caught} lần`;
  $("sched-hybrid").textContent = cfg.hybrid_cpu_detected
    ? isEn()
      ? `${cfg.e_core_count} E-Core threads`
      : `${cfg.e_core_count} luồng E-Core`
    : isEn()
      ? "Standard CPU"
      : "CPU thường";
  $("sched-boost-stat").textContent = cfg.active_boost_app
    ? isEn()
      ? `Boosting: ${cfg.active_boost_app}`
      : `Đang tăng tốc: ${cfg.active_boost_app}`
    : isEn()
      ? "Standby"
      : "Đang chờ";

  $<HTMLTextAreaElement>("sched-whitelist").value = cfg.whitelist.join(", ");
  $<HTMLTextAreaElement>("sched-boost-apps").value = cfg.boost_apps.join(", ");
}

export async function loadSchedulerConfig(): Promise<void> {
  const cfg = await invoke<SchedulerConfig>("get_scheduler_config");
  renderScheduler(cfg);
}

export function bindSchedulerControls(
  onNotify: (msg: string, kind?: "info" | "ok" | "err") => void
): void {
  const save = async (showToast = true) => {
    const cfg: SchedulerConfig = {
      enabled: $<HTMLInputElement>("sched-enabled").checked,
      eco_qos_bg: $<HTMLInputElement>("sched-eco-qos").checked,
      spike_guard: $<HTMLInputElement>("sched-spike").checked,
      ecore_pin_bg: $<HTMLInputElement>("sched-ecore").checked,
      auto_boost_heavy: $<HTMLInputElement>("sched-boost-on").checked,
      whitelist: parseCsvNames($<HTMLTextAreaElement>("sched-whitelist").value),
      boost_apps: parseCsvNames($<HTMLTextAreaElement>("sched-boost-apps").value),
      throttled_count: 0,
      spikes_caught: 0,
      active_boost_app: null,
      hybrid_cpu_detected: false,
      e_core_count: 0,
    };
    try {
      const saved = await invoke<SchedulerConfig>("set_scheduler_config", { config: cfg });
      renderScheduler(saved);
      if (showToast) {
        onNotify(
          saved.enabled
            ? isEn()
              ? "Smart CPU Scheduler active (closing window keeps pure-Rust tray ~6 MB)."
              : "Đã bật Smart CPU Scheduler (đóng cửa sổ sẽ ẩn xuống khay ~6 MB)."
            : isEn()
              ? "Smart CPU Scheduler disabled — all managed processes restored to normal."
              : "Đã tắt Smart CPU Scheduler — toàn bộ tiến trình đã trở về bình thường.",
          "ok"
        );
      }
    } catch (err) {
      onNotify(String(err), "err");
    }
  };

  for (const id of ["sched-enabled", "sched-eco-qos", "sched-spike", "sched-ecore", "sched-boost-on"]) {
    $(id).addEventListener("change", () => void save(true));
  }
  $("btn-sched-save").addEventListener("click", () => void save(true));
  $("btn-sched-reset").addEventListener("click", async () => {
    try {
      const saved = await invoke<SchedulerConfig>("reset_scheduler_defaults");
      renderScheduler(saved);
      onNotify(
        isEn() ? "Restored default whitelist & boost app lists." : "Đã khôi phục danh sách Whitelist & App nặng mặc định.",
        "ok"
      );
    } catch (err) {
      onNotify(String(err), "err");
    }
  });
}
