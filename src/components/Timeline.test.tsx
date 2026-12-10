import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { Timeline } from "./Timeline";
import type { SystemEvent } from "../types/events";

const MOCK_EVENTS: SystemEvent[] = [
  {
    id: 1,
    timestamp: "2026-12-19T09:00:00Z",
    type: "boot",
    severity: "info",
    payload_json: JSON.stringify({ summary: "Arranque del sistema en laptop-dev" }),
    source: "sysinfo",
  },
  {
    id: 2,
    timestamp: "2026-12-19T10:30:00Z",
    type: "install",
    severity: "info",
    payload_json: JSON.stringify({ summary: "Instalado Rust 1.100" }),
    source: "windows_event_log",
  },
  {
    id: 3,
    timestamp: "2026-12-19T12:15:00Z",
    type: "crash",
    severity: "error",
    payload_json: JSON.stringify({ summary: "Fallo en proceso worker.exe" }),
    source: "windows_event_log",
  },
];

describe("Timeline", () => {
  it("renderiza los eventos mock con sus etiquetas, severidades y resúmenes", () => {
    render(<Timeline events={MOCK_EVENTS} />);

    expect(screen.getByText("Arranque del sistema en laptop-dev")).toBeInTheDocument();
    expect(screen.getByText("Instalado Rust 1.100")).toBeInTheDocument();
    expect(screen.getByText("Fallo en proceso worker.exe")).toBeInTheDocument();

    expect(screen.getByText("Arranque")).toBeInTheDocument();
    expect(screen.getByText("Instalación")).toBeInTheDocument();
    expect(screen.getByText("Crash")).toBeInTheDocument();
    expect(screen.getByText("error")).toBeInTheDocument();
    expect(screen.getByText("Origen: sysinfo")).toBeInTheDocument();
  });

  it("muestra estado vacío cuando no hay eventos", () => {
    render(<Timeline events={[]} />);

    expect(screen.getByText("No hay eventos para mostrar")).toBeInTheDocument();
  });
});
