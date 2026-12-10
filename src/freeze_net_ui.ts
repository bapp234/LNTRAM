import { invoke } from "@tauri-apps/api/core";
import { isEn } from "./i18n";
import type { FreezeConfig, NetworkStatus } from "./types";
import { escapeHtml } from "./views";

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

export interface FreezeNetHooks {
  onNotify: (msg: string, kind?: "info" | "ok" | "err") => void;
  onProgress: (active: boolean, label?: string) => void;
}

function parseCsvNames(raw: string): string[] {
  return raw
    .split(/[,\n;]+/)
    .map((s) => s.trim().toLowerCase().replace(/\.exe$/i, ""))
    .filter((s) => s.length > 0);
}

function renderFreeze(cfg: FreezeConfig): void {
  $<HTMLInputElement>("freeze-enabled").checked = cfg.enabled;
  $<HTMLInputElement>("freeze-idle-mins").value = String(Math.min(60, Math.max(1, cfg.idle_mins)));
  $<HTMLTextAreaElement>("freeze-exempt").value = cfg.exempt.join(", ");

  const count = cfg.frozen_apps.length;
  const stat = $("freeze-stat");
  stat.textContent =
    count > 0
      ? isEn()
        ? `${count} frozen · locked -${cfg.total_saved_mb.toFixed(0)} MB`
        : `Đang đóng băng ${count} app · khóa -${cfg.total_saved_mb.toFixed(0)} MB`
      : cfg.enabled
        ? isEn()
          ? `Active (auto-freeze after ${cfg.idle_mins} min idle)`
          : `Đang bật (tự đóng băng sau ${cfg.idle_mins} phút không dùng)`
        : isEn()
          ? "Disabled"
          : "Đang tắt";

  const resumeAllBtn = $<HTMLButtonElement>("btn-resume-all");
  resumeAllBtn.disabled = count === 0;

  const listEl = $("frozen-apps-list");
  if (count === 0) {
    listEl.innerHTML = `<span class="muted-label">${
      isEn()
        ? "No apps currently frozen. Click any frozen window to resume in < 1ms."
        : "Chưa có ứng dụng nào đang đóng băng. Khi đóng băng, bấm lại cửa sổ sẽ rã đông trong < 1ms."
    }</span>`;
    return;
  }

  listEl.innerHTML = cfg.frozen_apps
    .map(
      (app) => `
      <span class="frozen-pill">
        <strong>${escapeHtml(app.name)}</strong>
        <span class="muted-label tabular">-${app.saved_mb.toFixed(0)} MB (${app.pid_count})</span>
        <button type="button" class="btn subtle sm btn-resume-one" data-name="${escapeHtml(app.name)}">${
          isEn() ? "Resume" : "Rã đông"
        }</button>
      </span>`
    )
    .join("");

  document.querySelectorAll<HTMLButtonElement>(".btn-resume-one").forEach((btn) => {
    btn.addEventListener("click", async () => {
      const name = btn.dataset.name ?? "";
      const updated = await invoke<FreezeConfig>("resume_app", { name });
      renderFreeze(updated);
    });
  });
}

function renderNetwork(st: NetworkStatus): void {
  $("net-adapter").textContent = st.adapter_name;
  $("net-dns-cur").textContent = st.current_dns;
  $<HTMLSelectElement>("net-dns-preset").value = st.dns_preset;
  $<HTMLInputElement>("net-tcp-nodelay").checked = st.tcp_nodelay;
}

export async function loadFreezeConfig(): Promise<void> {
  const cfg = await invoke<FreezeConfig>("get_freeze_config");
  renderFreeze(cfg);
}

export async function loadNetworkStatus(): Promise<void> {
  const st = await invoke<NetworkStatus>("get_network_status");
  renderNetwork(st);
}

export function bindFreezeAndNetControls(hooks: FreezeNetHooks): void {
  const saveFreeze = async (toast = true) => {
    const rawMins = Number.parseInt($<HTMLInputElement>("freeze-idle-mins").value, 10);
    const idleMins = Number.isFinite(rawMins) ? Math.min(60, Math.max(1, rawMins)) : 5;
    $<HTMLInputElement>("freeze-idle-mins").value = String(idleMins);
    const cfg: FreezeConfig = {
      enabled: $<HTMLInputElement>("freeze-enabled").checked,
      idle_mins: idleMins,
      exempt: parseCsvNames($<HTMLTextAreaElement>("freeze-exempt").value),
      frozen_apps: [],
      total_saved_mb: 0,
    };
    try {
      const saved = await invoke<FreezeConfig>("set_freeze_config", { config: cfg });
      renderFreeze(saved);
      if (toast) {
        hooks.onNotify(
          saved.enabled
            ? isEn()
              ? `Smart Freeze active (auto-freeze after ${saved.idle_mins} min idle, instant resume on click).`
              : `Đã bật Smart Freeze (tự đóng băng sau ${saved.idle_mins} phút không dùng, bấm vào rã đông < 1ms).`
            : isEn()
              ? "Smart Freeze disabled — all frozen apps resumed."
              : "Đã tắt Smart Freeze — toàn bộ ứng dụng đã được rã đông.",
          "ok"
        );
      }
    } catch (err) {
      hooks.onNotify(String(err), "err");
    }
  };

  $("freeze-enabled").addEventListener("change", () => void saveFreeze(true));
  $("freeze-idle-mins").addEventListener("change", () => void saveFreeze(true));
  $("btn-freeze-save").addEventListener("click", () => void saveFreeze(true));

  $("btn-freeze-now").addEventListener("click", async () => {
    const inp = $<HTMLInputElement>("freeze-manual-inp");
    const name = inp.value.trim();
    if (!name) return;
    hooks.onProgress(true, isEn() ? `Freezing ${name}...` : `Đang đóng băng ${name}...`);
    try {
      const updated = await invoke<FreezeConfig>("freeze_app", { name });
      inp.value = "";
      renderFreeze(updated);
      hooks.onNotify(
        isEn() ? `Froze "${name}" and locked its RAM.` : `Đã đóng băng "${name}" và khóa mức RAM thấp.`,
        "ok"
      );
    } catch (err) {
      hooks.onNotify(String(err), "err");
    } finally {
      hooks.onProgress(false);
    }
  });

  $("btn-resume-all").addEventListener("click", async () => {
    const updated = await invoke<FreezeConfig>("resume_all_apps");
    renderFreeze(updated);
    hooks.onNotify(
      isEn() ? "Resumed all frozen applications." : "Đã rã đông toàn bộ ứng dụng đang đóng băng.",
      "ok"
    );
  });

  // Network 1-Click DNS + TCPNoDelay + Flush DNS
  $<HTMLSelectElement>("net-dns-preset").addEventListener("change", async (e) => {
    const preset = (e.target as HTMLSelectElement).value;
    hooks.onProgress(true, isEn() ? "Updating DNS & flushing cache..." : "Đang đổi DNS & xóa cache DNS...");
    try {
      const st = await invoke<NetworkStatus>("set_dns_preset", { preset });
      renderNetwork(st);
      hooks.onNotify(
        isEn() ? `DNS updated on ${st.adapter_name}: ${st.current_dns}` : `Đã đổi DNS trên ${st.adapter_name}: ${st.current_dns}`,
        "ok"
      );
    } catch (err) {
      hooks.onNotify(String(err), "err");
    } finally {
      hooks.onProgress(false);
    }
  });

  $<HTMLInputElement>("net-tcp-nodelay").addEventListener("change", async (e) => {
    const enable = (e.target as HTMLInputElement).checked;
    hooks.onProgress(true, isEn() ? "Updating TCPNoDelay..." : "Đang cập nhật TCPNoDelay...");
    try {
      const st = await invoke<NetworkStatus>("set_tcp_nodelay", { enable });
      renderNetwork(st);
      hooks.onNotify(
        enable
          ? isEn()
            ? "TCPNoDelay enabled (Nagle off — restart app/PC for full effect)."
            : "Đã bật TCPNoDelay (tắt Nagle giảm ping giật — khởi động lại để ăn toàn hệ thống)."
          : isEn()
            ? "TCPNoDelay restored to Windows default."
            : "Đã tắt TCPNoDelay về mặc định Windows.",
        "ok"
      );
    } catch (err) {
      hooks.onNotify(String(err), "err");
    } finally {
      hooks.onProgress(false);
    }
  });

  $("btn-flush-dns").addEventListener("click", async () => {
    hooks.onProgress(true, "Flush DNS...");
    try {
      const msg = await invoke<string>("flush_dns");
      hooks.onNotify(isEn() ? "DNS resolver cache flushed." : msg, "ok");
    } catch (err) {
      hooks.onNotify(String(err), "err");
    } finally {
      hooks.onProgress(false);
    }
  });
}
