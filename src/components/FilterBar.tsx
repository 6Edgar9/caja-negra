import type { EventFilter, EventType } from "../types/events";

interface FilterBarProps {
  filter: EventFilter;
  onChange: (next: EventFilter) => void;
  onReset: () => void;
}

const EVENT_TYPES: { value: EventType | "all"; label: string }[] = [
  { value: "all", label: "Todos" },
  { value: "boot", label: "Arranque" },
  { value: "shutdown", label: "Apagado" },
  { value: "crash_boot", label: "Reinicio inesperado" },
  { value: "battery", label: "Batería" },
  { value: "install", label: "Instalaciones" },
  { value: "crash", label: "Crashes" },
  { value: "resource_spike", label: "Picos de recursos" },
];

export function FilterBar({ filter, onChange, onReset }: FilterBarProps) {
  return (
    <section
      aria-label="Filtros de la línea de tiempo"
      className="flex flex-wrap items-end gap-4 rounded-xl border border-slate-800 bg-slate-900/70 p-4"
    >
      <label className="flex flex-col gap-1 text-xs font-medium text-slate-400">
        Tipo de evento
        <select
          aria-label="Tipo de evento"
          value={filter.type ?? "all"}
          onChange={(e) =>
            onChange({ ...filter, type: e.target.value as EventType | "all" })
          }
          className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-slate-100 focus:border-indigo-500 focus:outline-none"
        >
          {EVENT_TYPES.map((opt) => (
            <option key={opt.value} value={opt.value}>
              {opt.label}
            </option>
          ))}
        </select>
      </label>

      <label className="flex flex-col gap-1 text-xs font-medium text-slate-400">
        Desde
        <input
          type="date"
          aria-label="Desde"
          value={filter.from_date ?? ""}
          onChange={(e) => onChange({ ...filter, from_date: e.target.value || undefined })}
          className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-slate-100 focus:border-indigo-500 focus:outline-none"
        />
      </label>

      <label className="flex flex-col gap-1 text-xs font-medium text-slate-400">
        Hasta
        <input
          type="date"
          aria-label="Hasta"
          value={filter.to_date ?? ""}
          onChange={(e) => onChange({ ...filter, to_date: e.target.value || undefined })}
          className="rounded-lg border border-slate-700 bg-slate-950 px-3 py-2 text-sm text-slate-100 focus:border-indigo-500 focus:outline-none"
        />
      </label>

      <button
        type="button"
        onClick={onReset}
        className="rounded-lg border border-slate-700 px-3 py-2 text-sm font-medium text-slate-300 transition hover:bg-slate-800 hover:text-white"
      >
        Limpiar filtros
      </button>
    </section>
  );
}
