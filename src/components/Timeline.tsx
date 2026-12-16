import { useEffect, useRef } from "react";
import {
  Activity,
  AlertTriangle,
  BatteryCharging,
  PackagePlus,
  Power,
  PowerOff,
  Zap,
} from "lucide-react";
import type { EventSeverity, EventType, SystemEvent } from "../types/events";

export interface TimelineProps {
  events: SystemEvent[];
  loading?: boolean;
  highlightedEventIds?: Set<number>;
  onClearHighlight?: () => void;
}

const TYPE_META: Record<EventType, { label: string; icon: typeof Power; color: string }> = {
  boot: { label: "Arranque", icon: Power, color: "text-sky-400 bg-sky-500/10 border-sky-500/30" },
  shutdown: {
    label: "Apagado",
    icon: PowerOff,
    color: "text-slate-300 bg-slate-500/10 border-slate-500/30",
  },
  crash_boot: {
    label: "Reinicio inesperado",
    icon: Zap,
    color: "text-orange-400 bg-orange-500/10 border-orange-500/30",
  },
  battery: {
    label: "Batería",
    icon: BatteryCharging,
    color: "text-emerald-400 bg-emerald-500/10 border-emerald-500/30",
  },
  install: {
    label: "Instalación",
    icon: PackagePlus,
    color: "text-indigo-400 bg-indigo-500/10 border-indigo-500/30",
  },
  crash: {
    label: "Crash",
    icon: AlertTriangle,
    color: "text-rose-400 bg-rose-500/10 border-rose-500/30",
  },
  resource_spike: {
    label: "Pico de recursos",
    icon: Activity,
    color: "text-amber-400 bg-amber-500/10 border-amber-500/30",
  },
};

const SEVERITY_BADGE: Record<EventSeverity, string> = {
  info: "bg-slate-800 text-slate-300",
  warning: "bg-amber-500/15 text-amber-300",
  error: "bg-rose-500/15 text-rose-300",
  critical: "bg-red-600/25 text-red-200",
};

function extractSummary(payloadJson: string): string {
  try {
    const parsed = JSON.parse(payloadJson) as Record<string, unknown>;
    if (typeof parsed.summary === "string" && parsed.summary.trim().length > 0) {
      return parsed.summary;
    }
    if (typeof parsed.name === "string" && parsed.name.trim().length > 0) {
      return parsed.name;
    }
    return payloadJson;
  } catch {
    return payloadJson;
  }
}

function formatTimestamp(iso: string): string {
  const date = new Date(iso);
  if (Number.isNaN(date.getTime())) {
    return iso;
  }
  return new Intl.DateTimeFormat("es", {
    dateStyle: "medium",
    timeStyle: "medium",
  }).format(date);
}

export function Timeline({
  events,
  loading = false,
  highlightedEventIds,
  onClearHighlight,
}: TimelineProps) {
  const firstHighlightedRef = useRef<HTMLLIElement | null>(null);
  const firstHighlightedId =
    highlightedEventIds && highlightedEventIds.size > 0
      ? events.find((e) => e.id !== null && highlightedEventIds.has(e.id))?.id ?? null
      : null;

  useEffect(() => {
    if (firstHighlightedId !== null && firstHighlightedRef.current) {
      firstHighlightedRef.current.scrollIntoView?.({
        behavior: "smooth",
        block: "center",
      });
    }
  }, [firstHighlightedId]);

  if (loading) {
    return (
      <div className="rounded-xl border border-slate-800 bg-slate-900/50 p-8 text-center text-sm text-slate-400">
        Cargando eventos locales…
      </div>
    );
  }

  if (events.length === 0) {
    return (
      <div className="rounded-xl border border-dashed border-slate-700 bg-slate-900/40 p-10 text-center">
        <p className="text-sm font-medium text-slate-300">No hay eventos para mostrar</p>
        <p className="mt-1 text-xs text-slate-500">
          Ajusta los filtros o pulsa «Capturar ahora» para ejecutar los colectores locales.
        </p>
      </div>
    );
  }

  return (
    <div
      data-testid="timeline-container"
      onClick={(e) => {
        if (e.target === e.currentTarget && onClearHighlight) {
          onClearHighlight();
        }
      }}
      className="space-y-3"
    >
      <h2 className="text-sm font-semibold uppercase tracking-wide text-slate-300">
        Línea de tiempo ({events.length})
      </h2>

      <ol
        className="relative space-y-4 border-l border-slate-800 pl-6"
        aria-label="Línea de tiempo"
        onClick={(e) => {
          if (e.target === e.currentTarget && onClearHighlight) {
            onClearHighlight();
          }
        }}
      >
        {events.map((event, index) => {
          const meta = TYPE_META[event.type] ?? TYPE_META.boot;
          const Icon = meta.icon;
          const key = event.id ?? `${event.timestamp}-${event.type}-${index}`;
          const summary = extractSummary(event.payload_json);
          const isHighlighted =
            event.id !== null && Boolean(highlightedEventIds?.has(event.id));
          const isFirstHighlighted =
            isHighlighted && event.id === firstHighlightedId;

          return (
            <li
              key={key}
              ref={isFirstHighlighted ? firstHighlightedRef : undefined}
              data-event-id={event.id ?? undefined}
              data-highlighted={isHighlighted ? "true" : "false"}
              className="relative"
            >
              <span
                className={`absolute -left-[37px] flex h-7 w-7 items-center justify-center rounded-full border ${meta.color}`}
              >
                <Icon className="h-3.5 w-3.5" aria-hidden="true" />
              </span>

              <article
                className={`rounded-xl border p-4 transition ${
                  isHighlighted
                    ? "border-amber-400 bg-amber-500/10 ring-1 ring-amber-400/50"
                    : "border-slate-800 bg-slate-900/70 hover:border-slate-700"
                }`}
              >
                <div className="flex flex-wrap items-center justify-between gap-2">
                  <div className="flex items-center gap-2">
                    <span className="text-xs font-semibold uppercase tracking-wide text-slate-200">
                      {meta.label}
                    </span>
                    <span
                      className={`rounded-full px-2 py-0.5 text-[11px] font-medium ${SEVERITY_BADGE[event.severity] ?? SEVERITY_BADGE.info}`}
                    >
                      {event.severity}
                    </span>
                    {isHighlighted && (
                      <span className="rounded-full bg-amber-500/20 px-2 py-0.5 text-[10px] font-semibold uppercase text-amber-300">
                        Evidencia
                      </span>
                    )}
                  </div>
                  <time dateTime={event.timestamp} className="text-xs text-slate-400">
                    {formatTimestamp(event.timestamp)}
                  </time>
                </div>

                <p className="mt-2 text-sm text-slate-100">{summary}</p>
                <p className="mt-2 text-xs text-slate-500">Origen: {event.source}</p>
              </article>
            </li>
          );
        })}
      </ol>
    </div>
  );
}
