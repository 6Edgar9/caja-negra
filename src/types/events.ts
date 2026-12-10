export type EventType = "install" | "crash" | "boot" | "battery";

export type EventSeverity = "info" | "warning" | "error" | "critical";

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
