import { useEffect, useMemo, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button, Badge } from "@avaflow/ui";
import { useSettings } from "../stores/settings";
import { historyList, historyDelete, historyClear, copyText, saveTextFile, isTauri, type HistoryItem } from "../lib/tauri";

export default function HistoryView() {
  const { t } = useTranslation();
  const settings = useSettings();
  const [items, setItems] = useState<HistoryItem[]>([]);
  const [query, setQuery] = useState("");
  const [confirmClear, setConfirmClear] = useState(false);

  const load = useMemo(
    () => async (q?: string) => {
      if (!isTauri()) return;
      try {
        setItems(await historyList(q || undefined));
      } catch { /* backend unavailable */ }
    },
    [],
  );

  useEffect(() => {
    const id = setTimeout(() => void load(query), 220); // debounce
    return () => clearTimeout(id);
  }, [query, load]);

  const del = async (id: number) => {
    await historyDelete(id);
    void load(query);
  };

  const clearAll = async () => {
    await historyClear();
    setConfirmClear(false);
    void load(query);
  };

  const incognito = settings.privacy === "incognito";

  return (
    <div className="flex h-full flex-col gap-4 px-6 py-6">
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h1 className="text-xl font-semibold">{t("history.title")}</h1>
        <div className="flex items-center gap-2">
          <Badge tone={incognito ? "accent" : "neutral"}>
            {incognito ? `🥽 ${t("history.incognito")}` : t("entriesCount", { count: items.length })}
          </Badge>
          {items.length > 0 && (
            <Button size="sm" variant="danger" onClick={() => setConfirmClear(true)}>
              {t("history.clearAll")}
            </Button>
          )}
        </div>
      </div>

      <input
        type="search"
        value={query}
        onChange={(e) => setQuery(e.target.value)}
        placeholder={t("history.searchPlaceholder")}
        className="w-full rounded-[var(--radius-md)] border border-[var(--border)] bg-[var(--surface)] px-4 py-2.5 text-sm outline-none placeholder:text-[var(--text-faint)]"
      />

      {incognito && (
        <p className="text-xs" style={{ color: "var(--text-secondary)" }}>{t("history.incognitoHint")}</p>
      )}

      <div className="flex flex-1 flex-col gap-3 overflow-auto pb-6">
        {items.length === 0 && (
          <p className="pt-16 text-center text-sm" style={{ color: "var(--text-faint)" }}>{t("history.empty")}</p>
        )}
        {items.map((item) => (
          <article
            key={item.id}
            className="rounded-[var(--radius-lg)] border border-[var(--border)] bg-[var(--surface)] p-4 shadow-[var(--shadow-card)]"
          >
            <p dir="auto" className="whitespace-pre-wrap break-words text-[14.5px] leading-7">{item.text}</p>
            <footer className="mt-3 flex flex-wrap items-center gap-2 text-[11px]" style={{ color: "var(--text-faint)" }}>
              <span className="ltr-inline">{new Date(item.createdAt * 1000).toLocaleString()}</span>
              {item.language && <Badge tone="neutral">{item.language}</Badge>}
              {item.packId && <Badge tone="neutral">{item.packId}</Badge>}
              <span style={{ flex: 1 }} />
              <button className="underline-offset-2 hover:underline" onClick={() => void copyText(item.text)}>
                {t("common.copy")}
              </button>
              <button className="underline-offset-2 hover:underline"
                onClick={() => void saveTextFile(`transcript-${item.id}.txt`, item.text)}>
                {t("common.export")}
              </button>
              <button style={{ color: "var(--danger)" }} onClick={() => void del(item.id)}>
                {t("common.delete")}
              </button>
            </footer>
          </article>
        ))}
      </div>

      {confirmClear && (
        <div className="fixed inset-0 z-30 flex items-center justify-center bg-black/50 px-4" onClick={() => setConfirmClear(false)}>
          <div
            className="w-full max-w-sm rounded-[var(--radius-lg)] border border-[var(--border)] bg-[var(--surface)] p-6 shadow-[var(--shadow-float)]"
            onClick={(e) => e.stopPropagation()}
          >
            <p className="mb-4 text-sm">{t("history.confirmClear")}</p>
            <div className="flex justify-end gap-2">
              <Button variant="ghost" onClick={() => setConfirmClear(false)}>{t("common.cancel")}</Button>
              <Button variant="danger" onClick={clearAll}>{t("common.delete")}</Button>
            </div>
          </div>
        </div>
      )}
    </div>
  );
}
