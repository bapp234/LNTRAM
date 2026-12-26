export type DiagnosticSeverity = "critical" | "warning" | "ok";

export interface DiagnosticIssue {
  id: string;
  category: string;
  severity: DiagnosticSeverity;
  title: string;
  detail: string;
  recommendation: string;
}

export interface ProcessBottleneck {
  name: string;
  count: number;
  memory_mb: number;
  cpu_pct: number;
}

export interface DiagnosticReport {
  scanned_at_ms: number;
  health_score: number;
  ram_used_mb: number;
  ram_total_mb: number;
  ram_used_pct: number;
  cpu_avg_pct: number;
  disk_type: string;
  c_free_gb: number;
  total_processes: number;
  startup_count: number;
  is_admin: boolean;
  issues: DiagnosticIssue[];
  top_processes: ProcessBottleneck[];
}
