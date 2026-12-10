import { invoke } from "@tauri-apps/api/core";
import { isEn, t } from "./i18n";
import type { GuardConfig } from "./types";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

function formatInterval(secs: number): string {
  if (secs < 60) return isEn() ? `${secs}s` : `${secs} giây`;
  const mins = Math.round(secs / 60);
  return isEn() ? `${mins} min` : `${mins} phút`;
}

function renderGuard(cfg: GuardConfig): void {
  $<HTMLInputElement>("guard-enabled").checked = cfg.enabled;
  $<HTMLSelectElement>("guard-threshold").value = String(cfg.threshold_pct);
  const secs = cfg.cooldown_secs > 0 ? cfg.cooldown_secs : cfg.cooldown_mins * 60;
  const cdSel = $<HTMLSelectElement>("guard-cooldown");
  const validOpts = Array.from(cdSel.options).map((o) => Number(o.value));
  const closest = validOpts.reduce((best, v) =>
    Math.abs(v - secs) < Math.abs(best - secs) ? v : best
  );
  cdSel.value = String(closest);
  $<HTMLSelectElement>("guard-mode").value = cfg.mode;

  const stat = $("guard-stat");
  if (!cfg.enabled) {
    stat.textContent = t("guard_off");
  } else if (cfg.auto_runs > 0) {
    stat.textContent = isEn()
      ? `Active (${cfg.auto_runs} runs, last -${cfg.last_auto_freed_mb.toFixed(0)} MB)`
      : `Đang bật (đã tự xả ${cfg.auto_runs} lần, gần nhất -${cfg.last_auto_freed_mb.toFixed(0)} MB)`;
  } else {
    stat.textContent = isEn()
      ? `Active (auto-trim at ≥ ${cfg.threshold_pct}%)`
      : `Đang bật (tự xả khi ≥ ${cfg.threshold_pct}%)`;
  }
}

export async function loadGuardConfig(): Promise<void> {
  const cfg = await invoke<GuardConfig>("get_guard_config");
  renderGuard(cfg);
}

export function bindGuardControls(
  onNotify: (msg: string, kind?: "info" | "ok" | "err") => void
): void {
  const save = async () => {
    const secs = Number($<HTMLSelectElement>("guard-cooldown").value) || 60;
    const cfg: GuardConfig = {
      enabled: $<HTMLInputElement>("guard-enabled").checked,
      threshold_pct: Number($<HTMLSelectElement>("guard-threshold").value),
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
      onNotify(
        saved.enabled
          ? isEn()
            ? `Auto-Guard enabled (≥ ${saved.threshold_pct}%, every ${formatInterval(effSecs)}, fast panic trim ≥88%).`
            : `Đã bật Auto-Guard (≥ ${saved.threshold_pct}%, lặp ${formatInterval(effSecs)}, tự xả khẩn cấp khi ≥88%).`
          : isEn()
            ? "Auto-Guard disabled (closing exits completely — 0 MB idle)."
            : "Đã tắt Auto-Guard (đóng cửa sổ sẽ thoát hẳn 0 MB nền).",
        "ok"
      );
    } catch (err) {
      onNotify(String(err), "err");
    }
  };

  for (const id of ["guard-enabled", "guard-threshold", "guard-cooldown", "guard-mode"]) {
    $(id).addEventListener("change", () => void save());
  }
}
