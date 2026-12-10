import { invoke } from "@tauri-apps/api/core";
import { isEn, t } from "./i18n";
import type { ApplyResult, SystemSnapshot, TweakStatus } from "./types";
import { classifyTweakGroup, renderTweaks } from "./views";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

export interface TweakUiHooks {
  getSnapshot: () => SystemSnapshot | null;
  isBusy: () => boolean;
  setBusy: (v: boolean) => void;
  setButtonBusy: (btn: HTMLButtonElement, busy: boolean, label: string) => void;
  onNotify: (msg: string, kind?: "info" | "ok" | "err") => void;
  onProgress: (active: boolean, label?: string, pct?: number) => void;
  onOverviewRefresh: () => Promise<void>;
}

let tweaksCache: TweakStatus[] = [];
let selectedTweaks = new Set<string>();
let activeCat = "ALL";
let activeProfile = "safe";
let hooksRef: TweakUiHooks | null = null;

function shouldAutoPickForHardware(tw: TweakStatus, profile: string): boolean {
  if (tw.applied) return false;
  const inProfile =
    profile === "safe"
      ? tw.profile === "safe"
      : profile === "multitask_8gb"
        ? tw.profile === "safe" || tw.profile === "multitask_8gb"
        : true;
  if (!inProfile) return false;

  const snap = hooksRef?.getSnapshot();
  if (!snap) return true;
  const totalGb = snap.ram_total_mb / 1024;
  const hw = snap.hardware;

  // On 16GB+ SSD machines, skip SysMain & HAGS auto-selection (still selectable manually)
  if (tw.id === "disable_sysmain" && totalGb >= 14 && !hw.disk_type.includes("HDD")) {
    return false;
  }
  if (tw.id === "disable_hags_lowram" && (totalGb >= 14 || hw.gpu_kind === "dgpu" || hw.has_dual_gpu)) {
    return false;
  }
  if (tw.id === "gpu_pref_background_igpu" && !hw.has_dual_gpu) {
    return false;
  }
  return true;
}

function redraw(): void {
  renderTweaks(tweaksCache, selectedTweaks, activeCat);
  bindRowEvents();
}

export function selectByProfile(profile: string): void {
  activeProfile = profile;
  document.querySelectorAll<HTMLButtonElement>(".seg-btn[data-profile]").forEach((b) => {
    b.classList.toggle("active", b.dataset.profile === profile);
  });
  selectedTweaks.clear();
  for (const tw of tweaksCache) {
    if (shouldAutoPickForHardware(tw, profile)) {
      selectedTweaks.add(tw.id);
    }
  }
  redraw();
}

export async function loadTweaks(): Promise<void> {
  tweaksCache = await invoke<TweakStatus[]>("list_tweaks");
  for (const tw of tweaksCache) {
    if (tw.applied) selectedTweaks.delete(tw.id);
  }
  if (selectedTweaks.size === 0) {
    selectByProfile(activeProfile);
  } else {
    redraw();
  }
}

async function revertTweak(id: string, name: string): Promise<void> {
  if (!hooksRef || hooksRef.isBusy()) return;
  const ok = confirm(
    isEn() ? `Revert "${name}" back to Windows default?` : `Hoàn tác "${name}" về mặc định Windows?`
  );
  if (!ok) return;
  hooksRef.setBusy(true);
  hooksRef.onProgress(true, isEn() ? `Reverting ${name}...` : `Đang hoàn tác ${name}...`);
  try {
    const res = await invoke<ApplyResult>("revert_single_tweak", { id });
    if (res.failed.length > 0) {
      hooksRef.onNotify(
        isEn() ? `Revert failed: ${res.failed[0]}` : `Hoàn tác lỗi: ${res.failed[0]}`,
        "err"
      );
    } else {
      const msg = res.reboot_required
        ? isEn()
          ? `Reverted "${name}". Restart Windows to take full effect.`
          : `Đã hoàn tác "${name}". Khởi động lại máy để có hiệu lực hoàn toàn.`
        : isEn()
          ? `Reverted "${name}".`
          : `Đã hoàn tác "${name}".`;
      hooksRef.onNotify(msg, "ok");
    }
    await loadTweaks();
    await hooksRef.onOverviewRefresh();
  } catch (err) {
    hooksRef.onNotify(String(err), "err");
  } finally {
    hooksRef.setBusy(false);
    hooksRef.onProgress(false);
  }
}

export async function applySelectedTweaks(): Promise<void> {
  if (!hooksRef || hooksRef.isBusy()) return;
  const ids = Array.from(selectedTweaks).filter((id) => {
    const item = tweaksCache.find((x) => x.id === id);
    return item && !item.applied;
  });
  if (ids.length === 0) {
    hooksRef.onNotify(
      isEn() ? "Select at least 1 unapplied tweak." : "Chọn ít nhất 1 mục chưa áp dụng.",
      "err"
    );
    return;
  }
  if (ids.includes("disable_vbs_hvci") || ids.includes("disable_hypervisor")) {
    const ok = confirm(
      isEn()
        ? "Advanced tweaks (HVCI / Hypervisor) require a restart. Disabling Hypervisor pauses Hyper-V emulators, Docker, and WSL2 until reverted. Continue?"
        : "Mục nâng cao (HVCI / Hypervisor) cần khởi động lại máy. Tắt Hypervisor sẽ tạm dừng MuMu (Hyper-V), Docker và WSL2 cho tới khi bạn Hoàn tác. Tiếp tục?"
    );
    if (!ok) return;
  }
  hooksRef.setBusy(true);
  const btn = $<HTMLButtonElement>("btn-apply");
  hooksRef.setButtonBusy(btn, true, t("btn_apply_busy"));
  hooksRef.onProgress(
    true,
    isEn() ? "Backing up original configuration..." : "Đang sao lưu cấu hình gốc...",
    5
  );
  try {
    const res = await invoke<ApplyResult>("apply_tweaks", { ids });
    if (res.failed.length > 0) {
      hooksRef.onNotify(
        isEn()
          ? `Applied ${res.applied_ids.length}, failed ${res.failed.length}: ${res.failed[0]}`
          : `Áp dụng ${res.applied_ids.length} mục, lỗi ${res.failed.length}: ${res.failed[0]}`,
        "err"
      );
    } else {
      const msg = res.reboot_required
        ? isEn()
          ? `Applied ${res.applied_ids.length} tweaks. Restart Windows to take effect.`
          : `Đã áp dụng ${res.applied_ids.length} mục. Khởi động lại máy để có hiệu lực.`
        : isEn()
          ? `Applied ${res.applied_ids.length} tweaks.`
          : `Đã áp dụng ${res.applied_ids.length} mục.`;
      hooksRef.onNotify(msg, "ok");
    }
    await loadTweaks();
    await hooksRef.onOverviewRefresh();
  } catch (err) {
    hooksRef.onNotify(String(err), "err");
  } finally {
    hooksRef.setBusy(false);
    hooksRef.setButtonBusy(btn, false, t("btn_apply"));
    hooksRef.onProgress(false);
  }
}

function bindRowEvents(): void {
  document.querySelectorAll<HTMLInputElement>(".tweak-chk").forEach((chk) => {
    chk.addEventListener("change", () => {
      const id = chk.dataset.id ?? "";
      if (chk.checked) selectedTweaks.add(id);
      else selectedTweaks.delete(id);
      redraw();
    });
  });
  document.querySelectorAll<HTMLButtonElement>(".btn-grp-toggle").forEach((btn) => {
    btn.addEventListener("click", (e) => {
      e.preventDefault();
      e.stopPropagation();
      const grp = btn.dataset.group ?? "";
      const select = btn.dataset.select === "1";
      for (const tw of tweaksCache) {
        if (!tw.applied && classifyTweakGroup(tw) === grp) {
          if (select) selectedTweaks.add(tw.id);
          else selectedTweaks.delete(tw.id);
        }
      }
      redraw();
    });
  });
  document.querySelectorAll<HTMLButtonElement>(".btn-revert-tweak").forEach((btn) => {
    btn.addEventListener("click", (e) => {
      e.preventDefault();
      e.stopPropagation();
      void revertTweak(btn.dataset.id ?? "", btn.dataset.name ?? "");
    });
  });
}

export function initTweakControls(hooks: TweakUiHooks): void {
  hooksRef = hooks;
  document.querySelectorAll<HTMLButtonElement>(".seg-btn[data-profile]").forEach((b) => {
    b.addEventListener("click", () => selectByProfile(b.dataset.profile ?? "safe"));
  });
  document.querySelectorAll<HTMLButtonElement>("#tweak-cat-bar .cat-pill").forEach((btn) => {
    btn.addEventListener("click", () => {
      activeCat = btn.dataset.cat ?? "ALL";
      document.querySelectorAll<HTMLButtonElement>("#tweak-cat-bar .cat-pill").forEach((p) => {
        p.classList.toggle("active", p === btn);
      });
      redraw();
    });
  });
  $("btn-apply").addEventListener("click", () => void applySelectedTweaks());
}
