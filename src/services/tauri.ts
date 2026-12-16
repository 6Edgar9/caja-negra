import { invoke } from "@tauri-apps/api/core";
import type { CollectionSummary, EventFilter, Finding, SystemEvent } from "../types/events";

export async function getEvents(filter: EventFilter): Promise<SystemEvent[]> {
  return invoke<SystemEvent[]>("get_events", { filter });
}

export async function exportMarkdownReport(filter: EventFilter): Promise<string> {
  return invoke<string>("export_markdown_report", { filter });
}

export async function runCollectionNow(): Promise<CollectionSummary> {
  return invoke<CollectionSummary>("run_collection_now");
}

export async function getFindings(limit?: number): Promise<Finding[]> {
  return invoke<Finding[]>("get_findings", { limit });
}

export async function runCorrelationNow(filter?: EventFilter): Promise<Finding[]> {
  return invoke<Finding[]>("run_correlation", { filter });
}
