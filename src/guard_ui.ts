import { invoke } from "@tauri-apps/api/core";
import { isEn, t } from "./i18n";
import type { GuardConfig, LiveRamStats } from "./types";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

const SEC_PRESETS = [30, 45, 60, 90, 120, 180, 300];
const MIN_PRESETS = [1, 2, 3, 5, 10, 15, 30, 60];

function clampInt(raw: string, min: number, max: number, fallback: number): number {
  const digits = raw.replace(/[^\d]/g, "");
  if (!digits) return fallback;
  const parsed = Number.parseInt(digits, 10);
  if (!Number.isFinite(parsed)) return fallback;
  return Math.min(max, Math.max(min, parsed));
}

function formatInterval(secs: number): string {
  if (secs < 60 || secs % 60 !== 0) return isEn() ? `${secs}s` : `${secs} giây`;
  const mins = Math.round(secs / 60);
  return isEn() ? `${mins} min` : `${mins} phút`;
}

function syncTimePresets(unit: "s" | "m"): void {
  const inp = $<HTMLInputElement>("guard-time-val");
  inp.min = unit === "s" ? "30" : "1";
  inp.max = unit === "s" ? "3600" : "60";
  const dl = $("time-presets");
  const list = unit === "s" ? SEC_PRESETS : MIN_PRESETS;
  dl.innerHTML = list.map((v) => `<option value="${v}"></option>`).join("");
}

function syncTriggerState(trigger: "threshold" | "timer"): void {
  const isTimer = trigger === "timer";
  $("guard-threshold-wrap").classList.toggle("hidden", isTimer);
  $("guard-time-wrap").classList.toggle("hidden", !isTimer);
  $<HTMLInputElement>("guard-threshold").disabled = isTimer;
}

function syncRamTargetMarker(cfg: GuardConfig): void {
  const mark = document.getElementById("ram-bar-target");
  if (!mark) return;
  const isTimer = cfg.trigger_mode === "timer";
  if (isTimer) {
    mark.classList.add("hidden");
    return;
  }
  const pct = Math.min(99, Math.max(1, Math.round(cfg.threshold_pct)));
  mark.classList.remove("hidden");
  mark.style.left = `${pct}%`;
  mark.style.opacity = cfg.enabled ? "1" : "0.35";
  mark.title = isEn()
    ? `Auto-Guard threshold: ${pct}%`
    : `Ngưỡng tự xả Auto-Guard: ${pct}%`;
}

export function updateGuardStatLine(
  st: Pick<LiveRamStats, "guard_enabled" | "trigger_mode" | "threshold_pct" | "cooldown_secs" | "auto_runs" | "last_auto_freed_mb">
): void {
  const stat = $("guard-stat");
  if (!st.guard_enabled) {
    stat.textContent = t("guard_off");
  } else if (st.auto_runs > 0) {
    stat.textContent = isEn()
      ? `Active (${st.auto_runs} runs, last -${st.last_auto_freed_mb.toFixed(0)} MB)`
      : `Đang bật (đã tự xả ${st.auto_runs} lần, gần nhất -${st.last_auto_freed_mb.toFixed(0)} MB)`;
  } else if (st.trigger_mode === "timer") {
    stat.textContent = isEn()
      ? `Active (every ${formatInterval(st.cooldown_secs)})`
      : `Đang bật (mỗi ${formatInterval(st.cooldown_secs)})`;
  } else {
    stat.textContent = isEn()
      ? `Active (instant at ≥ ${st.threshold_pct}%)`
      : `Đang bật (chạm ≥ ${st.threshold_pct}% xả ngay)`;
  }
}

function renderGuard(cfg: GuardConfig): void {
  const trigger: "threshold" | "timer" = cfg.trigger_mode === "timer" ? "timer" : "threshold";
  $<HTMLInputElement>("guard-enabled").checked = cfg.enabled;
  $<HTMLSelectElement>("guard-trigger").value = trigger;
  $<HTMLInputElement>("guard-threshold").value = String(Math.min(100, Math.max(0, Math.round(cfg.threshold_pct))));
  syncTriggerState(trigger);
  syncRamTargetMarker(cfg);

  const secs = Math.min(3600, Math.max(30, cfg.cooldown_secs > 0 ? cfg.cooldown_secs : cfg.cooldown_mins * 60));
  const useMins = secs >= 60 && secs % 60 === 0;
  const unit: "s" | "m" = useMins ? "m" : "s";
  $<HTMLSelectElement>("guard-time-unit").value = unit;
  syncTimePresets(unit);
  $<HTMLInputElement>("guard-time-val").value = String(useMins ? Math.round(secs / 60) : secs);
  $<HTMLSelectElement>("guard-mode").value = cfg.mode;

  updateGuardStatLine({
    guard_enabled: cfg.enabled,
    trigger_mode: trigger,
    threshold_pct: cfg.threshold_pct,
    cooldown_secs: secs,
    auto_runs: cfg.auto_runs,
    last_auto_freed_mb: cfg.last_auto_freed_mb,
  });
}

export async function loadGuardConfig(): Promise<void> {
  const cfg = await invoke<GuardConfig>("get_guard_config");
  renderGuard(cfg);
}

export function bindGuardControls(
  onNotify: (msg: string, kind?: "info" | "ok" | "err") => void
): void {
  const blockNonInt = (e: KeyboardEvent) => {
    if ([".", ",", "-", "+", "e", "E"].includes(e.key)) e.preventDefault();
  };
  $<HTMLInputElement>("guard-threshold").addEventListener("keydown", blockNonInt);
  $<HTMLInputElement>("guard-time-val").addEventListener("keydown", blockNonInt);

  const save = async () => {
    const trigger: "threshold" | "timer" =
      $<HTMLSelectElement>("guard-trigger").value === "timer" ? "timer" : "threshold";
    syncTriggerState(trigger);

    const thrInp = $<HTMLInputElement>("guard-threshold");
    const thresholdPct = clampInt(thrInp.value, 0, 100, 80);
    thrInp.value = String(thresholdPct);

    const unit: "s" | "m" = $<HTMLSelectElement>("guard-time-unit").value === "s" ? "s" : "m";
    const timeInp = $<HTMLInputElement>("guard-time-val");
    const rawVal = clampInt(timeInp.value, unit === "s" ? 30 : 1, unit === "s" ? 3600 : 60, unit === "s" ? 60 : 1);
    timeInp.value = String(rawVal);
    const secs = Math.min(3600, Math.max(30, unit === "s" ? rawVal : rawVal * 60));

    const cfg: GuardConfig = {
      enabled: $<HTMLInputElement>("guard-enabled").checked,
      trigger_mode: trigger,
      threshold_pct: thresholdPct,
      cooldown_mins: Math.max(1, Math.round(secs / 60)),
      cooldown_secs: secs,
      mode: $<HTMLSelectElement>("guard-mode").value,
      auto_runs: 0,
      last_auto_freed_mb: 0,
    };
    try {
      const saved = await invoke<GuardConfig>("set_guard_config", { config: cfg });
      renderGuard(saved);
      const effSecs = saved.cooldown_secs > 0 ? saved.cooldown_secs : saved.cooldown_mins * 60;
      const msg = !saved.enabled
        ? isEn()
          ? "Auto-Guard disabled (closing exits completely — 0 MB idle)."
          : "Đã tắt Auto-Guard (đóng cửa sổ sẽ thoát hẳn 0 MB nền)."
        : saved.trigger_mode === "timer"
          ? isEn()
            ? `Auto-Guard Timer enabled (every ${formatInterval(effSecs)}, ignores RAM %).`
            : `Đã bật Auto-Guard theo thời gian (xả mỗi ${formatInterval(effSecs)}, bỏ qua mức RAM).`
          : isEn()
            ? `Auto-Guard active: trims immediately when RAM reaches ${saved.threshold_pct}%.`
            : `Đã bật Auto-Guard: chạm ${saved.threshold_pct}% RAM là tự xả ngay lập tức.`;
      onNotify(msg, "ok");
    } catch (err) {
      onNotify(String(err), "err");
    }
  };

  $<HTMLSelectElement>("guard-time-unit").addEventListener("change", () => {
    const unit: "s" | "m" = $<HTMLSelectElement>("guard-time-unit").value === "s" ? "s" : "m";
    const inp = $<HTMLInputElement>("guard-time-val");
    const cur = clampInt(inp.value, 1, 3600, 60);
    syncTimePresets(unit);
    inp.value = String(
      unit === "m"
        ? Math.min(60, Math.max(1, Math.round(cur / 60)))
        : Math.min(3600, Math.max(30, cur * 60))
    );
    void save();
  });

  for (const id of ["guard-enabled", "guard-trigger", "guard-threshold", "guard-time-val", "guard-mode"]) {
    $(id).addEventListener("change", () => void save());
  }
}
