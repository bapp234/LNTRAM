import { isEn, localizeAlert, localizeCleanTarget, localizeTweak, t } from "./i18n";
import type {
  BackupInfo,
  CleanSummary,
  LiveRamStats,
  StartupAndServices,
  SystemSnapshot,
  TweakStatus,
} from "./types";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

export function escapeHtml(text: string): string {
  return text.replace(/[&<>"']/g, (ch) => {
    const map: Record<string, string> = {
      "&": "&amp;",
      "<": "&lt;",
      ">": "&gt;",
      '"': "&quot;",
      "'": "&#39;",
    };
    return map[ch] ?? ch;
  });
}

export function updateLiveRamBar(data: Pick<LiveRamStats, "ram_used_mb" | "ram_total_mb" | "ram_used_pct">): void {
  const usedGb = data.ram_used_mb / 1024;
  const totalGb = data.ram_total_mb / 1024;
  $("kpi-ram").textContent = `${usedGb.toFixed(2)} / ${totalGb.toFixed(2)} GB`;
  $("kpi-ram-pct").textContent = `${data.ram_used_pct.toFixed(0)}%`;
  $("kpi-ram-free").textContent = `${t("ram_free_prefix")} ${(totalGb - usedGb).toFixed(2)} GB`;
  const fill = $("ram-bar-fill");
  fill.style.width = `${Math.min(100, data.ram_used_pct).toFixed(1)}%`;
  fill.classList.toggle("high", data.ram_used_pct >= 80);
}

export function renderOverview(data: SystemSnapshot): void {
  const hw = data.hardware;
  updateLiveRamBar(data);

  const adminEl = $("admin-state");
  adminEl.className = data.is_admin ? "status-tag ok" : "status-tag warn";
  adminEl.textContent = data.is_admin ? t("admin_ok") : t("admin_missing");
  $("btn-admin").classList.toggle("hidden", data.is_admin);
  $("app-ver").textContent = `v${data.app_version}`;
  $("update-ver-tag").textContent = `v${data.app_version}`;

  $("hw-os").textContent = hw.os_name.replace("Windows ", "Win ");
  const gpuEl = $("hw-gpu");
  gpuEl.textContent = hw.gpu_name;
  gpuEl.title = `${hw.gpu_name} | CPU: ${hw.cpu_name}${hw.is_hybrid_cpu ? " (Hybrid P+E)" : ""}`;
  $("hw-disk").textContent = `${hw.c_free_gb.toFixed(0)}/${hw.c_total_gb.toFixed(0)} GB (${hw.disk_type})`;
  $<HTMLSelectElement>("hw-power-mode").value = hw.power_mode || "default";
  const hvciTxt = hw.vbs_running ? t("state_on") : t("state_off");
  const smTxt = hw.sysmain_running ? t("state_running") : t("state_off");
  $("hw-flags").textContent = `${hvciTxt} / ${smTxt}`;

  const alertSec = $("alerts-section");
  if (data.alerts.length === 0) {
    alertSec.classList.add("hidden");
  } else {
    alertSec.classList.remove("hidden");
    $("alerts-list").innerHTML = data.alerts.map((a) => `<li>${escapeHtml(localizeAlert(a))}</li>`).join("");
  }

  const SYS_LOCKED = new Set([
    "system",
    "registry",
    "memory compression",
    "dwm",
    "explorer",
    "svchost",
    "audiodg",
    "msmpeng",
    "lntram",
    "win-lean",
  ]);
  $("proc-count").textContent = `${data.total_processes} ${t("procs_unit")}`;
  $("proc-tbody").innerHTML = data.top_processes
    .map((p) => {
      const lower = p.name.toLowerCase();
      const locked = SYS_LOCKED.has(lower) || lower.startsWith("lntram") || lower.startsWith("win-lean");
      const acts = locked
        ? `<span class="muted-label">—</span>`
        : `<div class="proc-acts">
            <button type="button" class="btn subtle xs btn-proc-act" data-act="trim" data-name="${escapeHtml(p.name)}" title="${isEn() ? "Trim RAM" : "Xả RAM ứng dụng này"}">${isEn() ? "Trim" : "Xả"}</button>
            <button type="button" class="btn subtle xs btn-proc-act" data-act="eco" data-name="${escapeHtml(p.name)}" title="EcoQoS + Low I/O">EcoQoS</button>
            <button type="button" class="btn subtle xs btn-proc-act" data-act="freeze" data-name="${escapeHtml(p.name)}" title="${isEn() ? "Suspend & lock RAM" : "Đóng băng khóa RAM"}">Freeze</button>
          </div>`;
      return `
      <tr>
        <td>${escapeHtml(p.name)}</td>
        <td class="num tabular">${p.count}</td>
        <td class="num tabular">${p.memory_mb.toFixed(0)} MB</td>
        <td class="num">${acts}</td>
      </tr>`;
    })
    .join("");
}

export type TweakGroupKey = "ram_sys" | "gpu_vram" | "cpu_disk" | "advanced";

interface GroupMeta {
  key: TweakGroupKey;
  viTitle: string;
  enTitle: string;
  viSub: string;
  enSub: string;
}

const TWEAK_GROUPS: GroupMeta[] = [
  {
    key: "ram_sys",
    viTitle: "RAM, Trình duyệt & Dịch vụ nền",
    enTitle: "RAM, Browsers & Background Services",
    viSub: "Giảm chiếm RAM lúc mở máy và khi lướt nhiều tab",
    enSub: "Cuts post-boot RAM and background browser/service bloat",
  },
  {
    key: "gpu_vram",
    viTitle: "Đồ họa, iGPU & VRAM",
    enTitle: "Graphics, iGPU & VRAM",
    viSub: "Giảm tải dwm.exe, băng thông RAM chung & giật video",
    enSub: "Cuts dwm.exe load, shared RAM bandwidth & video stutter",
  },
  {
    key: "cpu_disk",
    viTitle: "CPU, Nhiệt độ & Ổ đĩa SSD",
    enTitle: "CPU, Thermals & SSD",
    viSub: "Tăng độ nhạy cửa sổ, chừa điện iGPU & giảm ghi rác SSD",
    enSub: "Improves responsiveness, reserves iGPU TDP & cuts SSD writes",
  },
  {
    key: "advanced",
    viTitle: "Nâng cao (Tối ưu sâu)",
    enTitle: "Advanced (Deep Tuning)",
    viSub: "Chỉ bật nếu không dùng giả lập Hyper-V / WSL2 / Docker",
    enSub: "Enable only if you don't use Hyper-V emulators / WSL2 / Docker",
  },
];

export function classifyTweakGroup(tw: TweakStatus): TweakGroupKey {
  if (tw.category === "Nâng cao") return "advanced";
  if (
    tw.id === "disable_transparency" ||
    tw.category === "Đồ họa / iGPU" ||
    tw.category === "Đồ họa / VRAM"
  ) {
    return "gpu_vram";
  }
  if (tw.category === "CPU & Nhiệt" || tw.category === "Ổ đĩa") return "cpu_disk";
  return "ram_sys";
}

function renderTweakRow(raw: TweakStatus, selected: Set<string>): string {
  const tw = localizeTweak(raw);
  const checked = selected.has(tw.id) ? "checked" : "";
  const leftMark = tw.applied
    ? `<span class="tweak-done-mark" title="${t("chip_applied")}">✓</span>`
    : `<input type="checkbox" class="tweak-chk" data-id="${tw.id}" ${checked} />`;
  const stateChip = tw.applied
    ? `<span class="chip ok">${t("chip_applied")}</span><button type="button" class="btn subtle sm btn-revert-tweak" data-id="${tw.id}" data-name="${escapeHtml(tw.name)}">${t("btn_revert")}</button>`
    : tw.est_ram_mb > 0
      ? `<span class="chip tabular">-${tw.est_ram_mb} MB</span>`
      : `<span class="chip">${escapeHtml(tw.category)}</span>`;
  const riskChip =
    tw.risk === "Cảnh báo" ? `<span class="chip err">${t("chip_warn")}</span>` : "";
  const timingChip = tw.applied
    ? ""
    : tw.requires_reboot
      ? `<span class="chip">${t("chip_reboot")}</span>`
      : `<span class="chip ok">${t("chip_instant")}</span>`;
  const rowCls = tw.applied ? "tweak-row applied" : "tweak-row";

  return `
    <label class="${rowCls}" title="${escapeHtml(tw.limitation)}">
      <div class="tweak-left">
        ${leftMark}
        <div>
          <div class="tweak-title">${escapeHtml(tw.name)}</div>
          <div class="tweak-sub">${escapeHtml(tw.description)}</div>
        </div>
      </div>
      <div class="tweak-right">
        ${riskChip}${timingChip}${stateChip}
      </div>
    </label>`;
}

export function renderTweaks(
  tweaks: TweakStatus[],
  selected: Set<string>,
  catFilter = "ALL"
): void {
  const pendingSel = tweaks.filter((tw) => selected.has(tw.id) && !tw.applied);
  const est = pendingSel.reduce((sum, tw) => sum + tw.est_ram_mb, 0);
  $("est-saving").textContent =
    pendingSel.length === 0
      ? t("est_done")
      : est > 0
        ? `${pendingSel.length} ${t("items_unit")} · ${t("est_prefix")} -${est} MB`
        : `${pendingSel.length} ${t("items_unit")}`;

  const groupsToShow =
    catFilter === "ALL" ? TWEAK_GROUPS : TWEAK_GROUPS.filter((g) => g.key === catFilter);

  $("tweaks-list").innerHTML = groupsToShow
    .map((grp) => {
      const items = tweaks.filter((tw) => classifyTweakGroup(tw) === grp.key);
      if (items.length === 0) return "";
      const unapplied = items.filter((tw) => !tw.applied);
      const selCount = unapplied.filter((tw) => selected.has(tw.id)).length;
      const appliedCount = items.length - unapplied.length;
      const allUnappliedSel = unapplied.length > 0 && selCount === unapplied.length;
      const openAttr =
        catFilter !== "ALL" || grp.key !== "advanced" || selCount > 0 ? "open" : "";
      const title = isEn() ? grp.enTitle : grp.viTitle;
      const sub = isEn() ? grp.enSub : grp.viSub;
      const toggleBtn =
        unapplied.length > 0
          ? `<button type="button" class="btn subtle sm btn-grp-toggle" data-group="${grp.key}" data-select="${allUnappliedSel ? "0" : "1"}">${allUnappliedSel ? t("grp_clear_all") : t("grp_toggle_all")}</button>`
          : "";

      return `
        <details class="tweak-group" data-group="${grp.key}" ${openAttr}>
          <summary class="tweak-group-head">
            <div>
              <div class="tweak-group-title">${escapeHtml(title)} <span class="chip tabular">${appliedCount}/${items.length} ${t("chip_applied")}</span></div>
              <div class="tweak-sub">${escapeHtml(sub)}</div>
            </div>
            <div class="tweak-group-meta">
              ${selCount > 0 ? `<span class="chip warn tabular">+${selCount}</span>` : ""}
              ${toggleBtn}
            </div>
          </summary>
          <div>${items.map((tw) => renderTweakRow(tw, selected)).join("")}</div>
        </details>`;
    })
    .join("");
}

export function renderStartupAndServices(data: StartupAndServices): void {
  $("startup-count").textContent = `${data.startups.length} ${t("items_unit")}`;
  $("startup-tbody").innerHTML =
    data.startups.length === 0
      ? `<tr><td colspan="4" class="empty-row">${t("startup_empty")}</td></tr>`
      : data.startups
          .map(
            (s) => `
          <tr>
            <td>${escapeHtml(s.name)}</td>
            <td><span class="chip">${escapeHtml(s.location)}</span></td>
            <td class="cmd-cell" title="${escapeHtml(s.command)}">${escapeHtml(s.command)}</td>
            <td class="num"><button class="btn danger sm btn-del-startup" data-loc="${escapeHtml(s.location)}" data-name="${escapeHtml(s.name)}">${t("btn_disable")}</button></td>
          </tr>`
          )
          .join("");

  $("services-tbody").innerHTML = data.services
    .map((svc) => {
      const cls = svc.status === "Running" ? "warn" : "ok";
      const isAuto = svc.start_type.toLowerCase() === "auto";
      const nextMode = isAuto ? "manual" : "auto";
      const btnLabel = isAuto ? t("btn_to_manual") : t("btn_to_auto");
      return `
        <tr>
          <td>${escapeHtml(svc.name)}</td>
          <td><span class="chip ${cls}">${escapeHtml(svc.status)}</span></td>
          <td>${escapeHtml(svc.start_type)}</td>
          <td class="muted-label">${escapeHtml(svc.note)}</td>
          <td class="num"><button class="btn sm btn-toggle-svc" data-name="${escapeHtml(svc.name)}" data-mode="${nextMode}">${btnLabel}</button></td>
        </tr>`;
    })
    .join("");
}

export function renderCleanSummary(summary: CleanSummary, driveFilter: string): void {
  const filterEl = $("drive-filter");
  const filterBtns = [
    `<button class="seg-btn ${driveFilter === "ALL" ? "active" : ""}" data-drive="ALL">${t("all_drives")}</button>`,
    ...summary.drives.map(
      (d) =>
        `<button class="seg-btn ${driveFilter === d.letter ? "active" : ""}" data-drive="${escapeHtml(d.letter)}">${t("drive_prefix")} ${escapeHtml(d.letter)}</button>`
    ),
  ];
  filterEl.innerHTML = filterBtns.join("");

  const strip = $("drives-strip");
  strip.classList.remove("hidden");
  strip.innerHTML = summary.drives
    .map(
      (d) =>
        `<div class="drive-pill tabular"><strong>${escapeHtml(d.letter)}</strong>${t("ram_free_prefix")} ${d.free_gb.toFixed(1)} / ${d.total_gb.toFixed(0)} GB</div>`
    )
    .join("");

  const filtered =
    driveFilter === "ALL"
      ? summary.targets
      : summary.targets.filter((x) => x.drive === driveFilter);
  const shownMb = filtered.reduce((s, x) => s + x.size_mb, 0);
  $("clean-total").textContent =
    shownMb >= 1024
      ? `${t("clean_found")} ${(shownMb / 1024).toFixed(2)} GB`
      : `${t("clean_found")} ${shownMb.toFixed(1)} MB`;

  $("clean-tbody").innerHTML =
    filtered.length === 0
      ? `<tr><td colspan="5" class="empty-row">${t("clean_empty")} ${escapeHtml(driveFilter)}.</td></tr>`
      : filtered
          .map((raw) => {
            const item = localizeCleanTarget(raw);
            return `
      <tr title="${escapeHtml(item.path)}">
        <td><input type="checkbox" class="clean-chk" data-id="${escapeHtml(item.id)}" ${item.default_checked ? "checked" : ""} /></td>
        <td><div>${escapeHtml(item.label)}</div><div class="muted-label">${escapeHtml(item.note)}</div></td>
        <td><span class="chip">${escapeHtml(item.drive)}</span></td>
        <td class="num tabular">${item.files}</td>
        <td class="num tabular">${item.size_mb >= 1024 ? `${(item.size_mb / 1024).toFixed(2)} GB` : `${item.size_mb.toFixed(1)} MB`}</td>
      </tr>`;
          })
          .join("");
}

export function renderBackup(info: BackupInfo, currentRamMb: number): void {
  const el = $("backup-card");
  if (!info.exists) {
    el.innerHTML = `
      <div class="block-head">${t("backup_head")}</div>
      <div class="backup-body">
        <div class="muted-label">${t("backup_empty")}</div>
      </div>`;
    return;
  }

  const beforeGb = (info.ram_used_mb_before / 1024).toFixed(2);
  const nowGb = (currentRamMb / 1024).toFixed(2);
  const dateStr = new Date(info.created_at_unix * 1000).toLocaleString(isEn() ? "en-US" : "vi-VN");

  el.innerHTML = `
    <div class="block-head">
      <span>${t("backup_head")}</span>
      <span class="muted-label">${escapeHtml(dateStr)}</span>
    </div>
    <div class="backup-body">
      <div class="backup-grid">
        <div class="backup-box"><div class="muted-label">${t("ram_before")}</div><div class="backup-val tabular">${beforeGb} GB</div></div>
        <div class="backup-box"><div class="muted-label">${t("ram_now")}</div><div class="backup-val tabular">${nowGb} GB</div></div>
        <div class="backup-box"><div class="muted-label">${t("backed_up")}</div><div class="backup-val tabular">${info.reg_count} Reg / ${info.service_count} Svc</div></div>
      </div>
      <div><button id="btn-restore" class="btn danger">${t("btn_restore")}</button></div>
    </div>`;
}
