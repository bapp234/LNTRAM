import { isEn, localizeAlert, localizeCleanTarget, localizeTweak, t } from "./i18n";
import type {
  BackupInfo,
  CleanSummary,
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

export function renderOverview(data: SystemSnapshot): void {
  const usedGb = data.ram_used_mb / 1024;
  const totalGb = data.ram_total_mb / 1024;
  const hw = data.hardware;

  $("kpi-ram").textContent = `${usedGb.toFixed(2)} / ${totalGb.toFixed(2)} GB`;
  $("kpi-ram-pct").textContent = `${data.ram_used_pct.toFixed(0)}%`;
  $("kpi-ram-free").textContent = `${t("ram_free_prefix")} ${(totalGb - usedGb).toFixed(2)} GB`;

  const fill = $("ram-bar-fill");
  fill.style.width = `${Math.min(100, data.ram_used_pct).toFixed(1)}%`;
  fill.classList.toggle("high", data.ram_used_pct >= 80);

  const targetPct = totalGb > 0 ? Math.min(95, (3.0 / totalGb) * 100) : 38;
  $("ram-bar-target").style.left = `${targetPct.toFixed(1)}%`;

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

  $("proc-count").textContent = `${data.total_processes} ${t("procs_unit")}`;
  $("proc-tbody").innerHTML = data.top_processes
    .map(
      (p) => `
      <tr>
        <td>${escapeHtml(p.name)}</td>
        <td class="num tabular">${p.count}</td>
        <td class="num tabular">${p.memory_mb.toFixed(0)} MB</td>
      </tr>`
    )
    .join("");
}

export function renderTweaks(tweaks: TweakStatus[], selected: Set<string>): void {
  const est = tweaks
    .filter((t) => selected.has(t.id) && !t.applied)
    .reduce((sum, t) => sum + t.est_ram_mb, 0);
  $("est-saving").textContent = est > 0 ? `${t("est_prefix")} -${est} MB` : t("est_done");

  $("tweaks-list").innerHTML = tweaks
    .map((raw) => {
      const tw = localizeTweak(raw);
      const checked = selected.has(tw.id) ? "checked" : "";
      const stateChip = tw.applied
        ? `<span class="chip ok">${t("chip_applied")}</span>`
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

      return `
        <label class="tweak-row" title="${escapeHtml(tw.limitation)}">
          <div class="tweak-left">
            <input type="checkbox" class="tweak-chk" data-id="${tw.id}" ${checked} />
            <div>
              <div class="tweak-title">${escapeHtml(tw.name)}</div>
              <div class="tweak-sub">${escapeHtml(tw.description)}</div>
            </div>
          </div>
          <div class="tweak-right">
            ${riskChip}${timingChip}${stateChip}
          </div>
        </label>`;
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
