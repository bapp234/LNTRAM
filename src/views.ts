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
  $("kpi-ram-free").textContent = `Trống ${(totalGb - usedGb).toFixed(2)} GB`;

  const fill = $("ram-bar-fill");
  fill.style.width = `${Math.min(100, data.ram_used_pct).toFixed(1)}%`;
  fill.classList.toggle("high", data.ram_used_pct >= 80);

  const targetPct = totalGb > 0 ? Math.min(95, (3.0 / totalGb) * 100) : 38;
  $("ram-bar-target").style.left = `${targetPct.toFixed(1)}%`;

  const adminEl = $("admin-state");
  adminEl.className = data.is_admin ? "status-tag ok" : "status-tag warn";
  adminEl.textContent = data.is_admin ? "Admin" : "Chưa có Admin";
  $("btn-admin").classList.toggle("hidden", data.is_admin);
  $("app-ver").textContent = `v${data.app_version}`;
  $("update-ver-tag").textContent = `v${data.app_version}`;

  $("hw-os").textContent = hw.os_name.replace("Windows ", "Win ");
  $("hw-disk").textContent = `${hw.c_free_gb.toFixed(0)}/${hw.c_total_gb.toFixed(0)} GB (${hw.disk_type})`;
  $("hw-vbs").textContent = hw.vbs_running ? "Đang bật" : "Đã tắt";
  $("hw-sysmain").textContent = hw.sysmain_running ? "Đang chạy" : "Đã tắt";

  const alertSec = $("alerts-section");
  if (data.alerts.length === 0) {
    alertSec.classList.add("hidden");
  } else {
    alertSec.classList.remove("hidden");
    $("alerts-list").innerHTML = data.alerts.map((a) => `<li>${escapeHtml(a)}</li>`).join("");
  }

  $("proc-count").textContent = `${data.total_processes} tiến trình`;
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
  $("est-saving").textContent = est > 0 ? `Ước tính -${est} MB` : "Đã tối ưu hết mục chọn";

  $("tweaks-list").innerHTML = tweaks
    .map((t) => {
      const checked = selected.has(t.id) ? "checked" : "";
      const stateChip = t.applied
        ? `<span class="chip ok">Đã bật</span>`
        : `<span class="chip tabular">-${t.est_ram_mb} MB</span>`;
      const riskChip =
        t.risk === "Cảnh báo" ? `<span class="chip err">Cảnh báo</span>` : "";
      const timingChip = t.applied
        ? ""
        : t.requires_reboot
          ? `<span class="chip">Cần Restart</span>`
          : `<span class="chip ok">Ăn ngay</span>`;

      return `
        <label class="tweak-row" title="${escapeHtml(t.limitation)}">
          <div class="tweak-left">
            <input type="checkbox" class="tweak-chk" data-id="${t.id}" ${checked} />
            <div>
              <div class="tweak-title">${escapeHtml(t.name)}</div>
              <div class="tweak-sub">${escapeHtml(t.description)}</div>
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
  $("startup-count").textContent = `${data.startups.length} mục`;
  $("startup-tbody").innerHTML =
    data.startups.length === 0
      ? `<tr><td colspan="4" class="empty-row">Không có ứng dụng tự khởi động nào.</td></tr>`
      : data.startups
          .map(
            (s) => `
          <tr>
            <td>${escapeHtml(s.name)}</td>
            <td><span class="chip">${escapeHtml(s.location)}</span></td>
            <td class="cmd-cell" title="${escapeHtml(s.command)}">${escapeHtml(s.command)}</td>
            <td class="num"><button class="btn danger sm btn-del-startup" data-loc="${escapeHtml(s.location)}" data-name="${escapeHtml(s.name)}">Tắt</button></td>
          </tr>`
          )
          .join("");

  $("services-tbody").innerHTML = data.services
    .map((svc) => {
      const cls = svc.status === "Running" ? "warn" : "ok";
      const isAuto = svc.start_type.toLowerCase() === "auto";
      const nextMode = isAuto ? "manual" : "auto";
      const btnLabel = isAuto ? "Chuyển Manual" : "Bật Auto";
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
    `<button class="seg-btn ${driveFilter === "ALL" ? "active" : ""}" data-drive="ALL">Tất cả ổ</button>`,
    ...summary.drives.map(
      (d) =>
        `<button class="seg-btn ${driveFilter === d.letter ? "active" : ""}" data-drive="${escapeHtml(d.letter)}">Ổ ${escapeHtml(d.letter)}</button>`
    ),
  ];
  filterEl.innerHTML = filterBtns.join("");

  const strip = $("drives-strip");
  strip.classList.remove("hidden");
  strip.innerHTML = summary.drives
    .map(
      (d) =>
        `<div class="drive-pill tabular"><strong>${escapeHtml(d.letter)}</strong>Trống ${d.free_gb.toFixed(1)} / ${d.total_gb.toFixed(0)} GB</div>`
    )
    .join("");

  const filtered =
    driveFilter === "ALL"
      ? summary.targets
      : summary.targets.filter((t) => t.drive === driveFilter);
  const shownMb = filtered.reduce((s, t) => s + t.size_mb, 0);
  $("clean-total").textContent =
    shownMb >= 1024 ? `Phát hiện ${(shownMb / 1024).toFixed(2)} GB` : `Phát hiện ${shownMb.toFixed(1)} MB`;

  $("clean-tbody").innerHTML =
    filtered.length === 0
      ? `<tr><td colspan="5" class="empty-row">Không có hạng mục rác nào trên ổ ${escapeHtml(driveFilter)}.</td></tr>`
      : filtered
          .map(
            (t) => `
      <tr title="${escapeHtml(t.path)}">
        <td><input type="checkbox" class="clean-chk" data-id="${escapeHtml(t.id)}" ${t.default_checked ? "checked" : ""} /></td>
        <td><div>${escapeHtml(t.label)}</div><div class="muted-label">${escapeHtml(t.note)}</div></td>
        <td><span class="chip">${escapeHtml(t.drive)}</span></td>
        <td class="num tabular">${t.files}</td>
        <td class="num tabular">${t.size_mb >= 1024 ? `${(t.size_mb / 1024).toFixed(2)} GB` : `${t.size_mb.toFixed(1)} MB`}</td>
      </tr>`
          )
          .join("");
}

export function renderBackup(info: BackupInfo, currentRamMb: number): void {
  const el = $("backup-card");
  if (!info.exists) {
    el.innerHTML = `
      <div class="block-head">Bản sao lưu gốc</div>
      <div class="backup-body">
        <div class="muted-label">Chưa có bản sao lưu. Bản sao lưu tự tạo khi bạn áp dụng tối ưu lần đầu.</div>
      </div>`;
    return;
  }

  const beforeGb = (info.ram_used_mb_before / 1024).toFixed(2);
  const nowGb = (currentRamMb / 1024).toFixed(2);
  const dateStr = new Date(info.created_at_unix * 1000).toLocaleString("vi-VN");

  el.innerHTML = `
    <div class="block-head">
      <span>Bản sao lưu gốc</span>
      <span class="muted-label">${escapeHtml(dateStr)}</span>
    </div>
    <div class="backup-body">
      <div class="backup-grid">
        <div class="backup-box"><div class="muted-label">RAM trước tối ưu</div><div class="backup-val tabular">${beforeGb} GB</div></div>
        <div class="backup-box"><div class="muted-label">RAM hiện tại</div><div class="backup-val tabular">${nowGb} GB</div></div>
        <div class="backup-box"><div class="muted-label">Đã sao lưu</div><div class="backup-val tabular">${info.reg_count} Reg / ${info.service_count} Svc</div></div>
      </div>
      <div><button id="btn-restore" class="btn danger">Khôi phục nguyên bản</button></div>
    </div>`;
}
