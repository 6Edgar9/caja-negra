import { useCallback, useEffect, useMemo, useState } from "react";
import { listen } from "@tauri-apps/api/event";
import { FileText, RefreshCw, ShieldCheck } from "lucide-react";
import { FilterBar } from "./components/FilterBar";
import { FindingsPanel } from "./components/FindingsPanel";
import { ReportPreview } from "./components/ReportPreview";
import { Timeline } from "./components/Timeline";
import {
  exportMarkdownReport,
  getEvents,
  getFindings,
  runCollectionNow,
  runCorrelationNow,
} from "./services/tauri";
import type { EventFilter, Finding, SystemEvent } from "./types/events";

const EMPTY_FILTER: EventFilter = { type: "all" };

export default function App() {
  const [filter, setFilter] = useState<EventFilter>(EMPTY_FILTER);
  const [events, setEvents] = useState<SystemEvent[]>([]);
  const [findings, setFindings] = useState<Finding[]>([]);
  const [selectedFindingId, setSelectedFindingId] = useState<number | null>(null);
  const [loading, setLoading] = useState(true);
  const [findingsLoading, setFindingsLoading] = useState(true);
  const [collecting, setCollecting] = useState(false);
  const [recalculating, setRecalculating] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [statusMessage, setStatusMessage] = useState<string | null>(null);
  const [reportMarkdown, setReportMarkdown] = useState<string | null>(null);

  const loadEvents = useCallback(async (activeFilter: EventFilter) => {
    setLoading(true);
    setError(null);
    try {
      const data = await getEvents(activeFilter);
      setEvents(data);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setLoading(false);
    }
  }, []);

  const loadFindings = useCallback(async () => {
    setFindingsLoading(true);
    try {
      const data = await getFindings();
      setFindings(data);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setFindingsLoading(false);
    }
  }, []);

  useEffect(() => {
    void loadEvents(filter);
  }, [filter, loadEvents]);

  useEffect(() => {
    void loadFindings();
  }, [loadFindings]);

  useEffect(() => {
    let cancelled = false;
    let unlisten: (() => void) | undefined;

    listen("correlation-finished", () => {
      void loadFindings();
    })
      .then((fn) => {
        if (cancelled) {
          fn();
        } else {
          unlisten = fn;
        }
      })
      .catch(() => {
        // Fuera del runtime de Tauri (p. ej. previews web) no hay listener disponible.
      });

    return () => {
      cancelled = true;
      unlisten?.();
    };
  }, [loadFindings]);

  useEffect(() => {
    function handleKeyDown(event: KeyboardEvent) {
      if (event.key === "Escape") {
        setSelectedFindingId(null);
      }
    }
    window.addEventListener("keydown", handleKeyDown);
    return () => window.removeEventListener("keydown", handleKeyDown);
  }, []);

  const highlightedEventIds = useMemo(() => {
    if (selectedFindingId === null) {
      return undefined;
    }
    const selected = findings.find((f) => f.id === selectedFindingId);
    if (!selected || selected.evidence_event_ids.length === 0) {
      return undefined;
    }
    return new Set(selected.evidence_event_ids);
  }, [findings, selectedFindingId]);

  async function handleCollectNow() {
    setCollecting(true);
    setError(null);
    setStatusMessage(null);
    try {
      const summary = await runCollectionNow();
      setStatusMessage(`Captura completada: ${summary.inserted} evento(s) nuevo(s).`);
      await loadEvents(filter);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setCollecting(false);
    }
  }

  async function handleRecalculateFindings() {
    setRecalculating(true);
    setError(null);
    setStatusMessage(null);
    try {
      const updated = await runCorrelationNow(filter);
      setFindings(updated);
      setStatusMessage(`Correlación completada: ${updated.length} hallazgo(s).`);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    } finally {
      setRecalculating(false);
    }
  }

  async function handleExportMarkdown() {
    setError(null);
    try {
      const markdown = await exportMarkdownReport(filter);
      setReportMarkdown(markdown);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }

  function handleSelectFinding(finding: Finding) {
    setSelectedFindingId((prev) => (prev === finding.id ? null : finding.id));
  }

  return (
    <div className="min-h-screen bg-slate-950 text-slate-100">
      <main className="mx-auto max-w-6xl space-y-6 px-6 py-8">
        <header className="flex flex-wrap items-start justify-between gap-4">
          <div>
            <h1 className="text-2xl font-bold tracking-tight text-white">Caja Negra</h1>
            <p className="mt-1 flex items-center gap-1.5 text-sm text-slate-400">
              <ShieldCheck className="h-4 w-4 text-emerald-400" aria-hidden="true" />
              Línea de tiempo local-first · 100% offline ({events.length} evento(s))
            </p>
          </div>

          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={handleCollectNow}
              disabled={collecting}
              className="inline-flex items-center gap-2 rounded-lg border border-slate-700 bg-slate-900 px-3.5 py-2 text-sm font-medium text-slate-200 transition hover:bg-slate-800 disabled:opacity-50"
            >
              <RefreshCw className={`h-4 w-4 ${collecting ? "animate-spin" : ""}`} />
              {collecting ? "Capturando…" : "Capturar ahora"}
            </button>
            <button
              type="button"
              onClick={handleExportMarkdown}
              className="inline-flex items-center gap-2 rounded-lg bg-indigo-600 px-3.5 py-2 text-sm font-medium text-white transition hover:bg-indigo-500"
            >
              <FileText className="h-4 w-4" />
              Exportar Markdown
            </button>
          </div>
        </header>

        <FilterBar
          filter={filter}
          onChange={setFilter}
          onReset={() => setFilter(EMPTY_FILTER)}
        />

        {statusMessage && (
          <div className="rounded-lg border border-emerald-500/30 bg-emerald-500/10 px-4 py-2 text-sm text-emerald-300">
            {statusMessage}
          </div>
        )}

        {error && (
          <div className="rounded-lg border border-rose-500/30 bg-rose-500/10 px-4 py-2 text-sm text-rose-300">
            {error}
          </div>
        )}

        <div className="grid grid-cols-1 gap-6 lg:grid-cols-[360px_1fr]">
          <FindingsPanel
            findings={findings}
            selectedFindingId={selectedFindingId}
            loading={findingsLoading}
            recalculating={recalculating}
            onSelectFinding={handleSelectFinding}
            onRecalculate={handleRecalculateFindings}
          />

          <Timeline
            events={events}
            loading={loading}
            highlightedEventIds={highlightedEventIds}
            onClearHighlight={() => setSelectedFindingId(null)}
          />
        </div>
      </main>

      {reportMarkdown !== null && (
        <ReportPreview markdown={reportMarkdown} onClose={() => setReportMarkdown(null)} />
      )}
    </div>
  );
}
