import { useEffect, useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button, Badge } from "@avaflow/ui";
import { useSettings } from "../stores/settings";
import {
  catalogList, modelDownload, modelDelete, modelImport, pickModelFile,
  isTauri, type PackInfo, type DownloadProgress,
} from "../lib/tauri";
import { formatBytes } from "@avaflow/ui";

const TONE: Record<string, "neutral" | "accent" | "success" | "warn" | "danger"> = {
  essential: "accent",
  standard: "neutral",
  companion: "neutral",
  community: "warn",
};

export default function ModelsView({ needPack }: { needPack?: boolean }) {
  const { t, i18n } = useTranslation();
  const settings = useSettings();
  const [packs, setPacks] = useState<PackInfo[]>([]);
  const [progress, setProgress] = useState<Record<string, DownloadProgress>>({});
  const [gplConfirm, setGplConfirm] = useState<PackInfo | null>(null);
  const cancelRef = useRef<Record<string, () => void>>({});

  const load = async () => {
    if (!isTauri()) return;
    try {
      const c = await catalogList();
      setPacks(c.packs);
    } catch { /* backend unavailable */ }
  };

  useEffect(() => { void load(); }, []);

  const fa = i18n.language.startsWith("fa");
  const note = (p: PackInfo) => (fa ? p.notes.fa : p.notes.en) || "";

  const startDownload = (p: PackInfo) => {
    if (!isTauri()) return;
    cancelRef.current[p.id]?.();
    cancelRef.current[p.id] = modelDownload(p.id, (pr) => {
      setProgress((prev) => ({ ...prev, [p.id]: pr }));
      if (pr.done) void load();
    });
  };

  const remove = async (p: PackInfo) => {
    await modelDelete(p.id);
    void load();
  };

  const activate = (p: PackInfo) => {
    settings.set("activePackId", p.id);
    void load();
  };

  const importOffline = async (p: PackInfo) => {
    const file = await pickModelFile();
    if (!file) return;
    await modelImport(p.id); // backend matches by catalog entry (hash-verified)
    void load();
  };

  const languagePacks = packs.filter((p) => p.kind === "language-pack");
  const companions = packs.filter((p) => p.kind !== "language-pack" && !p.optional);
  const community = packs.filter((p) => p.optional);

  const renderPack = (p: PackInfo) => {
    const pr = progress[p.id];
    const installed = p.installed;
    const active = settings.activePackId === p.id;
    const pct = pr && pr.totalBytes > 0 ? Math.round((pr.downloadedBytes / pr.totalBytes) * 100) : 0;
    return (
      <article key={p.id}
        className="rounded-[var(--radius-lg)] border border-[var(--border)] bg-[var(--surface)] p-4 shadow-[var(--shadow-card)]">
        <header className="flex flex-wrap items-center gap-2">
          <h3 className="font-semibold">{p.displayName}</h3>
          <Badge tone={TONE[p.tier] ?? "neutral"}>{p.tier}</Badge>
          <Badge tone="neutral" dir="ltr">{p.license}</Badge>
          {p.recommended && <Badge tone="accent">★</Badge>}
          {installed && <Badge tone="success">{active ? t("models.active") : t("models.installed")}</Badge>}
        </header>
        {note(p) && <p className="mt-1.5 text-xs" style={{ color: "var(--text-secondary)" }}>{note(p)}</p>}
        <footer className="mt-2 flex flex-wrap items-center gap-2 text-[11px]" style={{ color: "var(--text-faint)" }}>
          <span className="ltr-inline">{p.architecture}</span>
          <span>·</span>
          <span className="ltr-inline">{formatBytes(p.sizeBytes)}</span>
          {p.languages.length > 0 && (<><span>·</span><span dir="ltr">{p.languages.join(" + ").toUpperCase()}</span></>)}
        </footer>
        <div className="mt-3 flex flex-wrap gap-2">
          {!installed && (
            <Button size="sm" onClick={() => p.optional ? setGplConfirm(p) : startDownload(p)}>
              {t("models.downloadPack", { size: formatBytes(p.sizeBytes) })}
            </Button>
          )}
          {installed && !active && (
            <Button size="sm" onClick={() => activate(p)}>{t("models.activate")}</Button>
          )}
          {installed && (
            <Button size="sm" variant="ghost" onClick={() => void remove(p)}>{t("models.deletePack")}</Button>
          )}
          {!installed && (
            <Button size="sm" variant="ghost" onClick={() => void importOffline(p)}>{t("models.importOffline")}</Button>
          )}
        </div>
        {pr && !pr.done && pr.totalBytes > 0 && (
          <div className="mt-3">
            <div className="h-1.5 w-full overflow-hidden rounded-full" style={{ background: "var(--surface-3)" }}>
              <div className="h-full rounded-full transition-all"
                style={{ width: `${pct}%`, background: "var(--accent)" }} />
            </div>
            <p className="mt-1 text-[11px] ltr-inline" style={{ color: "var(--text-faint)" }}>
              {formatBytes(pr.downloadedBytes)} / {formatBytes(pr.totalBytes)} · {pct}%
            </p>
          </div>
        )}
        {pr?.error && <p className="mt-2 text-xs" style={{ color: "var(--danger)" }}>{pr.error}</p>}
      </article>
    );
  };

  return (
    <div className="flex h-full flex-col gap-5 overflow-auto px-6 py-6">
      {needPack && (
        <p className="rounded-[var(--radius-md)] border p-3 text-sm"
          style={{ borderColor: "var(--accent)", background: "var(--accent-soft)" }}>
          {t("onboarding.stepModelSub", { size: "…" })}
        </p>
      )}
      <h1 className="text-xl font-semibold">{t("models.title")}</h1>

      <section className="flex flex-col gap-3">
        <h2 className="text-sm font-semibold uppercase tracking-wide" style={{ color: "var(--text-secondary)" }}>
          {t("models.available")}
        </h2>
        {languagePacks.map(renderPack)}
      </section>

      <section className="flex flex-col gap-3">
        <h2 className="text-sm font-semibold uppercase tracking-wide" style={{ color: "var(--text-secondary)" }}>
          {t("models.companionModules")}
        </h2>
        {companions.map(renderPack)}
      </section>

      <section className="flex flex-col gap-3">
        <h2 className="text-sm font-semibold uppercase tracking-wide" style={{ color: "var(--text-secondary)" }}>
          {t("models.communityPacks")}
        </h2>
        {community.map(renderPack)}
      </section>

      {gplConfirm && (
        <div className="fixed inset-0 z-30 flex items-center justify-center bg-black/50 px-4"
          onClick={() => setGplConfirm(null)}>
          <div className="w-full max-w-sm rounded-[var(--radius-lg)] border border-[var(--border)] bg-[var(--surface)] p-6 shadow-[var(--shadow-float)]"
            onClick={(e) => e.stopPropagation()}>
            <Badge tone="warn" dir="ltr">GPL-3.0</Badge>
            <p className="mb-4 mt-3 text-sm" dir="auto">{t("models.gplWarning")}</p>
            <div className="flex justify-end gap-2">
              <Button variant="ghost" onClick={() => setGplConfirm(null)}>{t("common.notNow")}</Button>
              <Button onClick={() => { startDownload(gplConfirm); setGplConfirm(null); }}>
                {t("common.download")}
              </Button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
