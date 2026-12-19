import { act, fireEvent, render, screen, waitFor } from "@testing-library/react";
import { beforeEach, describe, expect, it, vi } from "vitest";
import App from "./App";
import { getFindings } from "./services/tauri";
import type { Finding, SystemEvent } from "./types/events";

const MOCK_EVENTS: SystemEvent[] = [
  {
    id: 1,
    timestamp: "2026-12-15T09:00:00Z",
    type: "install",
    severity: "info",
    payload_json: JSON.stringify({ summary: "Instalado BadDriver" }),
    source: "windows_registry",
  },
  {
    id: 2,
    timestamp: "2026-12-15T12:00:00Z",
    type: "crash",
    severity: "error",
    payload_json: JSON.stringify({ summary: "Fallo en editor.exe" }),
    source: "windows_event_log",
  },
  {
    id: 3,
    timestamp: "2026-12-16T08:00:00Z",
    type: "boot",
    severity: "info",
    payload_json: JSON.stringify({ summary: "Arranque limpio" }),
    source: "sysinfo",
  },
];

const MOCK_FINDINGS: Finding[] = [
  {
    id: 10,
    rule_id: "crashes_after_install",
    severity: "high",
    title: "Crashes tras instalación",
    explanation: "Se detectaron crashes tras instalar `BadDriver`.",
    evidence_event_ids: [1, 2],
    window_start: "2026-12-15T09:00:00Z",
    window_end: "2026-12-17T09:00:00Z",
  },
];

let correlationListener: (() => void) | null = null;

vi.mock("@tauri-apps/api/event", () => ({
  listen: vi.fn(async (eventName: string, cb: () => void) => {
    if (eventName === "correlation-finished") {
      correlationListener = cb;
    }
    return () => {
      if (correlationListener === cb) {
        correlationListener = null;
      }
    };
  }),
}));

vi.mock("./services/tauri", () => ({
  getEvents: vi.fn(async () => MOCK_EVENTS),
  getFindings: vi.fn(async () => MOCK_FINDINGS),
  runCorrelationNow: vi.fn(async () => MOCK_FINDINGS),
  runCollectionNow: vi.fn(async () => ({ inserted: 0, errors: [], ran_at: "2026-12-19T12:00:00Z" })),
  exportMarkdownReport: vi.fn(async () => "# Informe"),
}));

describe("App integration (Hallazgos → Timeline)", () => {
  beforeEach(() => {
    correlationListener = null;
    vi.clearAllMocks();
  });

  it("al hacer clic en una tarjeta resalta sus eventos de evidencia y Escape limpia la selección", async () => {
    const { container } = render(<App />);

    await waitFor(() => {
      expect(screen.getByText("Crashes tras instalación")).toBeInTheDocument();
      expect(screen.getByText("Instalado BadDriver")).toBeInTheDocument();
    });

    const card = screen.getByRole("button", { name: /Crashes tras instalación/i });
    fireEvent.click(card);

    expect(container.querySelectorAll('li[data-highlighted="true"]')).toHaveLength(2);
    expect(container.querySelector('li[data-event-id="1"]')).toHaveAttribute(
      "data-highlighted",
      "true",
    );
    expect(container.querySelector('li[data-event-id="2"]')).toHaveAttribute(
      "data-highlighted",
      "true",
    );
    expect(container.querySelector('li[data-event-id="3"]')).toHaveAttribute(
      "data-highlighted",
      "false",
    );

    fireEvent.keyDown(window, { key: "Escape" });
    expect(container.querySelectorAll('li[data-highlighted="true"]')).toHaveLength(0);
  });

  it("llama a getFindings al montar y recarga al recibir correlation-finished", async () => {
    render(<App />);

    await waitFor(() => {
      expect(getFindings).toHaveBeenCalledTimes(1);
      expect(correlationListener).not.toBeNull();
    });

    await act(async () => {
      correlationListener?.();
    });

    await waitFor(() => {
      expect(getFindings).toHaveBeenCalledTimes(2);
    });
  });
});
