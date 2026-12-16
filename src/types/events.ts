export type EventType =
  | "install"
  | "crash"
  | "boot"
  | "shutdown"
  | "crash_boot"
  | "battery"
  | "resource_spike";

export type EventSeverity = "info" | "warning" | "error" | "critical";

export type FindingSeverity = "info" | "warn" | "high";

export interface SystemEvent {
  id: number | null;
  timestamp: string;
  type: EventType;
  severity: EventSeverity;
  payload_json: string;
  source: string;
}

export interface EventFilter {
  type?: EventType | "all";
  from_date?: string;
  to_date?: string;
  limit?: number;
}

export interface CollectionSummary {
  inserted: number;
  errors: string[];
  ran_at: string;
}

export interface Finding {
  id: number | null;
  rule_id: string;
  severity: FindingSeverity;
  title: string;
  explanation: string;
  evidence_event_ids: number[];
  window_start: string;
  window_end: string;
}
