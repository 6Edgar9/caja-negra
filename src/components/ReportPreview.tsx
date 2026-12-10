import { Download, X } from "lucide-react";

interface ReportPreviewProps {
  markdown: string;
  onClose: () => void;
}

export function ReportPreview({ markdown, onClose }: ReportPreviewProps) {
  function handleDownload() {
    const blob = new Blob([markdown], { type: "text/markdown;charset=utf-8" });
    const url = URL.createObjectURL(blob);
    const link = document.createElement("a");
    const stamp = new Date().toISOString().slice(0, 10);
    link.href = url;
    link.download = `caja-negra-informe-${stamp}.md`;
    link.click();
    URL.revokeObjectURL(url);
  }

  return (
    <div
      role="dialog"
      aria-modal="true"
      aria-label="Informe Markdown"
      className="fixed inset-0 z-50 flex items-center justify-center bg-slate-950/80 p-4 backdrop-blur-sm"
    >
      <div className="flex max-h-[85vh] w-full max-w-3xl flex-col rounded-2xl border border-slate-700 bg-slate-900 shadow-2xl">
        <header className="flex items-center justify-between border-b border-slate-800 px-5 py-3">
          <h2 className="text-sm font-semibold text-slate-100">Informe exportable (Markdown)</h2>
          <div className="flex items-center gap-2">
            <button
              type="button"
              onClick={handleDownload}
              className="inline-flex items-center gap-1.5 rounded-lg bg-indigo-600 px-3 py-1.5 text-xs font-medium text-white transition hover:bg-indigo-500"
            >
              <Download className="h-3.5 w-3.5" />
              Descargar .md
            </button>
            <button
              type="button"
              onClick={onClose}
              aria-label="Cerrar informe"
              className="rounded-lg p-1.5 text-slate-400 transition hover:bg-slate-800 hover:text-white"
            >
              <X className="h-4 w-4" />
            </button>
          </div>
        </header>

        <pre className="overflow-auto p-5 font-mono text-xs leading-relaxed text-slate-200 whitespace-pre-wrap">
          {markdown}
        </pre>
      </div>
    </div>
  );
}
