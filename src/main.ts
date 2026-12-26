import { invoke } from "@tauri-apps/api/core";
import type { DiagnosticIssue, DiagnosticReport } from "./types";

let lastReport: DiagnosticReport | null = null;
let activeSeverityFilter: "all" | "critical" | "warning" = "all";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T | null;

function esc(raw: string): string {
  return raw
    .replace(/&/g, "&amp;")
    .replace(/</g, "&lt;")
    .replace(/>/g, "&gt;")
    .replace(/"/g, "&quot;");
}

function setBanner(msg: string, isError = false) {
  const el = $("scan-status");
  if (!el) return;
  if (!msg) {
    el.classList.add("hidden");
    el.classList.remove("error");
    el.textContent = "";
    return;
  }
  el.textContent = msg;
  el.classList.toggle("error", isError);
  el.classList.remove("hidden");
}

function renderIssues(issues: DiagnosticIssue[]) {
  const container = $("issues-list");
  if (!container) return;

  const filtered =
    activeSeverityFilter === "all"
      ? issues
      : issues.filter((item) => item.severity === activeSeverityFilter);

  if (filtered.length === 0) {
    container.innerHTML = `<div class="empty-state">Không có vấn đề nào ở mức lọc này.</div>`;
    return;
  }

  container.innerHTML = filtered
    .map((item) => {
      const label =
        item.severity === "critical"
          ? "Nghiêm trọng"
          : item.severity === "warning"
            ? "Cảnh báo"
            : "Ổn định";
      return `
        <div class="issue-card ${esc(item.severity)}">
          <div class="issue-top">
            <span class="badge ${esc(item.severity)}">${label}</span>
            <span class="badge">${esc(item.category)}</span>
            <span class="issue-title">${esc(item.title)}</span>
          </div>
          <div class="issue-detail">${esc(item.detail)}</div>
          <div class="issue-rec">→ Đề xuất: ${esc(item.recommendation)}</div>
        </div>
      `;
    })
    .join("");
}

function renderReport(report: DiagnosticReport) {
  lastReport = report;

  const scoreEl = $("health-score");
  if (scoreEl) {
    scoreEl.textContent = `${report.health_score}`;
    scoreEl.classList.remove("ok", "warn", "crit");
    scoreEl.classList.add(
      report.health_score >= 80 ? "ok" : report.health_score >= 55 ? "warn" : "crit",
    );
  }

  const usedGb = report.ram_used_mb / 1024;
  const totalGb = report.ram_total_mb / 1024;
  const kpiRam = $("kpi-ram");
  const kpiRamSub = $("kpi-ram-sub");
  if (kpiRam) kpiRam.textContent = `${report.ram_used_pct.toFixed(0)}%`;
  if (kpiRamSub) kpiRamSub.textContent = `${usedGb.toFixed(1)} / ${totalGb.toFixed(1)} GB`;

  const kpiCpu = $("kpi-cpu");
  if (kpiCpu) kpiCpu.textContent = `${report.cpu_avg_pct.toFixed(1)}%`;

  const kpiDisk = $("kpi-disk");
  const kpiDiskSub = $("kpi-disk-sub");
  if (kpiDisk) kpiDisk.textContent = `${report.c_free_gb.toFixed(1)} GB trống`;
  if (kpiDiskSub) kpiDiskSub.textContent = `Ổ C: ${report.disk_type}`;

  const kpiProcs = $("kpi-procs");
  const kpiProcsSub = $("kpi-procs-sub");
  if (kpiProcs) kpiProcs.textContent = `${report.total_processes}`;
  if (kpiProcsSub) kpiProcsSub.textContent = `${report.startup_count} app khởi động`;

  const adminBadge = $("admin-badge");
  const btnAdmin = $("btn-admin");
  if (adminBadge) {
    adminBadge.textContent = report.is_admin ? "Quyền Admin: Đã bật" : "Chưa có quyền Admin";
    adminBadge.classList.toggle("ok", report.is_admin);
    adminBadge.classList.toggle("warn", !report.is_admin);
  }
  if (btnAdmin) btnAdmin.classList.toggle("hidden", report.is_admin);

  const scanTime = $("scan-time");
  if (scanTime) {
    scanTime.textContent = `Cập nhật lúc ${new Date(report.scanned_at_ms).toLocaleTimeString("vi-VN")}`;
  }

  renderIssues(report.issues);

  const tbody = $("top-procs-tbody");
  if (tbody) {
    tbody.innerHTML = report.top_processes
      .map(
        (p) => `
          <tr>
            <td>${esc(p.name)}</td>
            <td class="num tabular">${p.count}</td>
            <td class="num tabular">${p.memory_mb.toFixed(0)} MB</td>
            <td class="num tabular">${p.cpu_pct.toFixed(1)}%</td>
          </tr>
        `,
      )
      .join("");
  }
}

async function runDiagnosticsScan() {
  const btn = $<HTMLButtonElement>("btn-scan");
  if (btn) {
    btn.disabled = true;
    btn.textContent = "Đang quét...";
  }
  setBanner("Đang đo mẫu RAM, CPU, ổ đĩa C: và ứng dụng chạy nền...");
  try {
    const report = await invoke<DiagnosticReport>("run_system_diagnostics");
    renderReport(report);
    setBanner("");
  } catch (err) {
    setBanner(`Quét thất bại: ${String(err)}`, true);
  } finally {
    if (btn) {
      btn.disabled = false;
      btn.textContent = "Quét lại";
    }
  }
}

function bindNavigation() {
  document.querySelectorAll<HTMLButtonElement>(".nav-item").forEach((btn) => {
    btn.addEventListener("click", () => {
      const target = btn.dataset.view;
      if (!target) return;
      document.querySelectorAll(".nav-item").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      document.querySelectorAll(".view").forEach((v) => v.classList.remove("active"));
      $(`view-${target}`)?.classList.add("active");
    });
  });
}

function bindFilters() {
  document.querySelectorAll<HTMLButtonElement>(".filter-btn").forEach((btn) => {
    btn.addEventListener("click", () => {
      const sev = btn.dataset.sev as "all" | "critical" | "warning" | undefined;
      if (!sev) return;
      activeSeverityFilter = sev;
      document.querySelectorAll(".filter-btn").forEach((b) => b.classList.remove("active"));
      btn.classList.add("active");
      if (lastReport) renderIssues(lastReport.issues);
    });
  });
}

window.addEventListener("DOMContentLoaded", () => {
  bindNavigation();
  bindFilters();
  $("btn-scan")?.addEventListener("click", () => {
    void runDiagnosticsScan();
  });
  $("btn-admin")?.addEventListener("click", () => {
    void invoke("relaunch_as_admin").catch((e) => setBanner(String(e), true));
  });

  // Tự động quét 1 lần ngay khi mở ứng dụng
  void runDiagnosticsScan();
});
