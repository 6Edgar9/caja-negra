import { useCallback, useEffect, useState } from "react";
import { FileText, RefreshCw, ShieldCheck } from "lucide-react";
import { FilterBar } from "./components/FilterBar";
import { ReportPreview } from "./components/ReportPreview";
import { Timeline } from "./components/Timeline";
import { exportMarkdownReport, getEvents, runCollectionNow } from "./services/tauri";
import type { EventFilter, SystemEvent } from "./types/events";

const EMPTY_FILTER: EventFilter = { type: "all" };

export default function App() {
  const [filter, setFilter] = useState<EventFilter>(EMPTY_FILTER);
  const [events, setEvents] = useState<SystemEvent[]>([]);
  const [loading, setLoading] = useState(true);
  const [collecting, setCollecting] = useState(false);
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

  useEffect(() => {
    void loadEvents(filter);
  }, [filter, loadEvents]);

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

  async function handleExportMarkdown() {
    setError(null);
    try {
      const markdown = await exportMarkdownReport(filter);
      setReportMarkdown(markdown);
    } catch (err) {
      setError(err instanceof Error ? err.message : String(err));
    }
  }

  return (
    <div className="min-h-screen bg-slate-950 text-slate-100">
      <main className="mx-auto max-w-4xl space-y-6 px-6 py-8">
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

        <Timeline events={events} loading={loading} />
      </main>

      {reportMarkdown !== null && (
        <ReportPreview markdown={reportMarkdown} onClose={() => setReportMarkdown(null)} />
      )}
    </div>
  );
}
