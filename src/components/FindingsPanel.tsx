import { Fragment, type ReactNode } from "react";
import { RefreshCw, Sparkles } from "lucide-react";
import type { Finding, FindingSeverity } from "../types/events";

export interface FindingsPanelProps {
  findings: Finding[];
  selectedFindingId: number | null;
  loading?: boolean;
  recalculating?: boolean;
  onSelectFinding: (finding: Finding) => void;
  onRecalculate: () => void;
}

const SEVERITY_RANK: Record<FindingSeverity, number> = {
  high: 0,
  warn: 1,
  info: 2,
};

const SEVERITY_BADGE: Record<FindingSeverity, string> = {
  high: "bg-rose-500/20 text-rose-300 border-rose-500/40",
  warn: "bg-amber-500/20 text-amber-300 border-amber-500/40",
  info: "bg-slate-700/60 text-slate-300 border-slate-600/60",
};

const SEVERITY_LABEL: Record<FindingSeverity, string> = {
  high: "High",
  warn: "Warn",
  info: "Info",
};

/** Renderiza markdown básico seguro (**negritas** y `código`) sin HTML crudo. */
function renderBasicMarkdown(text: string): ReactNode[] {
  const parts = text.split(/(\*\*[^*]+\*\*|`[^`]+`)/g);
  return parts.map((part, index) => {
    if (part.startsWith("**") && part.endsWith("**") && part.length > 4) {
      return (
        <strong key={index} className="font-semibold text-slate-100">
          {part.slice(2, -2)}
        </strong>
      );
    }
    if (part.startsWith("`") && part.endsWith("`") && part.length > 2) {
      return (
        <code
          key={index}
          className="rounded bg-slate-800 px-1 py-0.5 font-mono text-[11px] text-sky-300"
        >
          {part.slice(1, -1)}
        </code>
      );
    }
    return <Fragment key={index}>{part}</Fragment>;
  });
}

function formatDate(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) {
    return iso;
  }
  return new Intl.DateTimeFormat("es", { dateStyle: "medium" }).format(date);
}

function sortFindings(items: Finding[]): Finding[] {
  return [...items].sort((a, b) => {
    const rankDiff = (SEVERITY_RANK[a.severity] ?? 3) - (SEVERITY_RANK[b.severity] ?? 3);
    if (rankDiff !== 0) {
      return rankDiff;
    }
    return b.window_end.localeCompare(a.window_end);
  });
}

export function FindingsPanel({
  findings,
  selectedFindingId,
  loading = false,
  recalculating = false,
  onSelectFinding,
  onRecalculate,
}: FindingsPanelProps) {
  const sorted = sortFindings(findings);

  return (
    <aside aria-label="Hallazgos" className="space-y-3">
      <div className="flex items-center justify-between gap-2">
        <h2 className="flex items-center gap-1.5 text-sm font-semibold uppercase tracking-wide text-slate-300">
          <Sparkles className="h-4 w-4 text-amber-400" aria-hidden="true" />
          Hallazgos ({sorted.length})
        </h2>
        <button
          type="button"
          onClick={onRecalculate}
          disabled={recalculating}
          className="inline-flex items-center gap-1.5 rounded-lg border border-slate-700 bg-slate-900 px-2.5 py-1.5 text-xs font-medium text-slate-200 transition hover:bg-slate-800 disabled:opacity-50"
        >
          <RefreshCw className={`h-3.5 w-3.5 ${recalculating ? "animate-spin" : ""}`} />
          {recalculating ? "Recalculando…" : "Recalcular"}
        </button>
      </div>

      {loading ? (
        <div className="rounded-xl border border-slate-800 bg-slate-900/50 p-6 text-center text-xs text-slate-400">
          Cargando hallazgos…
        </div>
      ) : sorted.length === 0 ? (
        <div className="rounded-xl border border-dashed border-slate-700 bg-slate-900/40 p-6 text-center text-sm text-slate-400">
          Sin hallazgos todavía. Recalcula o usa la app un rato.
        </div>
      ) : (
        <ul className="space-y-3" aria-label="Lista de hallazgos">
          {sorted.map((finding, index) => {
            const id = finding.id ?? -(index + 1);
            const isSelected = finding.id !== null && selectedFindingId === finding.id;
            const evidenceCount = finding.evidence_event_ids.length;

            return (
              <li key={`${finding.rule_id}-${id}`}>
                <button
                  type="button"
                  aria-pressed={isSelected}
                  onClick={() => onSelectFinding(finding)}
                  className={`w-full rounded-xl border p-4 text-left transition focus:outline-none focus:ring-2 focus:ring-indigo-400 ${
                    isSelected
                      ? "border-amber-400 bg-amber-500/10 ring-1 ring-amber-400/50"
                      : "border-slate-800 bg-slate-900/70 hover:border-slate-700 hover:bg-slate-900"
                  }`}
                >
                  <div className="flex items-center justify-between gap-2">
                    <span
                      className={`inline-flex rounded-full border px-2 py-0.5 text-[11px] font-semibold uppercase tracking-wide ${SEVERITY_BADGE[finding.severity] ?? SEVERITY_BADGE.info}`}
                    >
                      {SEVERITY_LABEL[finding.severity] ?? finding.severity}
                    </span>
                    <span className="text-[11px] text-slate-500">
                      {formatDate(finding.window_end)}
                    </span>
                  </div>

                  <h3 className="mt-2 text-sm font-semibold text-slate-100">{finding.title}</h3>
                  <p className="mt-1 text-xs leading-relaxed text-slate-300">
                    {renderBasicMarkdown(finding.explanation)}
                  </p>

                  <p className="mt-3 text-[11px] font-medium text-slate-400">
                    {evidenceCount} {evidenceCount === 1 ? "evidencia" : "evidencias"}
                  </p>
                </button>
              </li>
            );
          })}
        </ul>
      )}
    </aside>
  );
}
