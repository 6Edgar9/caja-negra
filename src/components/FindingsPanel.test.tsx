import { fireEvent, render, screen } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { FindingsPanel } from "./FindingsPanel";
import type { Finding } from "../types/events";

const MOCK_FINDINGS: Finding[] = [
  {
    id: 1,
    rule_id: "info_rule",
    severity: "info",
    title: "Nota informativa",
    explanation: "Detalle en **negrita** sobre `app.exe`.",
    evidence_event_ids: [10],
    window_start: "2026-12-10T00:00:00Z",
    window_end: "2026-12-11T00:00:00Z",
  },
  {
    id: 2,
    rule_id: "high_rule",
    severity: "high",
    title: "Crashes repetidos",
    explanation: "Se detectaron crashes tras instalar `BadDriver`.",
    evidence_event_ids: [1, 2, 3],
    window_start: "2026-12-15T00:00:00Z",
    window_end: "2026-12-17T00:00:00Z",
  },
  {
    id: 3,
    rule_id: "warn_rule",
    severity: "warn",
    title: "Arranque más lento",
    explanation: "El arranque subió un **50%**.",
    evidence_event_ids: [4, 5],
    window_start: "2026-12-12T00:00:00Z",
    window_end: "2026-12-14T00:00:00Z",
  },
];

describe("FindingsPanel", () => {
  it("ordena por severidad (high → warn → info), muestra badges y llama al callback", () => {
    const onSelectFinding = vi.fn();
    const onRecalculate = vi.fn();

    render(
      <FindingsPanel
        findings={MOCK_FINDINGS}
        selectedFindingId={null}
        onSelectFinding={onSelectFinding}
        onRecalculate={onRecalculate}
      />,
    );

    const buttons = screen.getAllByRole("button", { name: /High|Warn|Info/i });
    expect(buttons).toHaveLength(3);
    expect(buttons[0]).toHaveTextContent("Crashes repetidos");
    expect(buttons[1]).toHaveTextContent("Arranque más lento");
    expect(buttons[2]).toHaveTextContent("Nota informativa");

    expect(screen.getByText("3 evidencias")).toBeInTheDocument();
    expect(screen.getByText("BadDriver").tagName).toBe("CODE");
    expect(screen.getByText("50%").tagName).toBe("STRONG");

    fireEvent.click(buttons[0]);
    expect(onSelectFinding).toHaveBeenCalledWith(MOCK_FINDINGS[1]);

    fireEvent.click(screen.getByRole("button", { name: "Recalcular" }));
    expect(onRecalculate).toHaveBeenCalledTimes(1);
  });

  it("muestra estado vacío cuando no hay hallazgos", () => {
    render(
      <FindingsPanel
        findings={[]}
        selectedFindingId={null}
        onSelectFinding={vi.fn()}
        onRecalculate={vi.fn()}
      />,
    );

    expect(
      screen.getByText("Sin hallazgos todavía. Recalcula o usa la app un rato."),
    ).toBeInTheDocument();
  });
});
