import { useRef, useState } from "react";
import { useTranslation } from "react-i18next";
import { Button, Badge, LiveWaveform, type UiLanguage, LANGUAGES } from "@avaflow/ui";
import { useSettings, type SpeechPreset } from "../stores/settings";
import { catalogList, modelDownload, isTauri, type PackInfo } from "../lib/tauri";
import { formatBytes } from "@avaflow/ui";

const STEPS = ["language", "preset", "model", "mic"] as const;
type Step = (typeof STEPS)[number];

export default function Onboarding({ onDone }: { onDone: () => void }) {
  const { t, i18n } = useTranslation();
  const s = useSettings();
  const [step, setStep] = useState<Step>("language");
  const [pack, setPack] = useState<PackInfo | null>(null);
  const [dlProgress, setDlProgress] = useState(0);
  const [micLevel, setMicLevel] = useState(0);
  const [micOk, setMicOk] = useState(false);
  const stopMicRef = useRef<(() => void) | null>(null);

  const fa = i18n.language.startsWith("fa");

  const chooseLang = async (code: UiLanguage) => {
    s.set("uiLanguage", code);
    await i18n.changeLanguage(code);
    setStep("preset");
  };

  const choosePreset = async (preset: SpeechPreset) => {
    s.set("preset", preset);
    // pick the recommended pack for the preset
    try {
      const c = await catalogList();
      const id = preset === "en" ? "en-es-it-pt" : preset === "auto" ? "en-fa" : "en-fa";
      const want = preset === "fa-en" ? "en-fa" : id;
      const found = c.packs.find((p) => p.id === want && p.kind === "language-pack") ?? null;
      setPack(found);
    } catch {
      setPack(null);
    }
    setStep("model");
  };

  const downloadPack = () => {
    if (!pack) return setStep("mic");
    modelDownload(pack.id, (p) => {
      const pct = p.totalBytes > 0 ? p.downloadedBytes / p.totalBytes : 0;
      setDlProgress(pct);
      if (p.done && !p.error) {
        // remember the active pack — dictation uses exactly this one
        s.set("activePackId", pack.id);
        setTimeout(() => setStep("mic"), 350);
      }
    });
  };

  const startMicTest = () => {
    if (stopMicRef.current) { stopMicRef.current(); stopMicRef.current = null; }
    void navigator.mediaDevices
      ?.getUserMedia({ audio: true })
      .then((stream) => {
        const ctx = new AudioContext();
        const analyser = ctx.createAnalyser();
        analyser.fftSize = 512;
        ctx.createMediaStreamSource(stream).connect(analyser);
        const buf = new Float32Array(analyser.fftSize);
        const raf = setInterval(() => {
          analyser.getFloatTimeDomainData(buf);
          const rms = Math.sqrt(buf.reduce((a, b) => a + b * b, 0) / buf.length);
          setMicLevel(Math.min(1, rms * 6));
        }, 50);
        setMicOk(true);
        stopMicRef.current = () => {
          clearInterval(raf);
          stream.getTracks().forEach((tr) => tr.stop());
          void ctx.close();
          setMicOk(false);
        };
      })
      .catch(() => setMicOk(false));
  };

  const finish = () => {
    stopMicRef.current?.();
    s.setOnboarded(true);
    onDone();
  };

  const stepIndex = STEPS.indexOf(step);

  return (
    <div className="flex h-full flex-col items-center justify-center px-6 py-10">
      <div className="w-full max-w-lg">
        {/* progress dots */}
        <div className="mb-8 flex justify-center gap-2">
          {STEPS.map((_, i) => (
            <span key={i} className="h-1.5 rounded-full transition-all"
              style={{ width: i === stepIndex ? 24 : 8, background: i <= stepIndex ? "var(--accent)" : "var(--surface-3)" }} />
          ))}
        </div>

        {step === "language" && (
          <div className="text-center">
            <h1 className="mb-1 text-2xl font-bold">{t("onboarding.welcome")}</h1>
            <p className="mb-8 text-sm" style={{ color: "var(--text-secondary)" }}>{t("onboarding.welcomeSub")}</p>
            <h2 className="mb-3 text-lg font-semibold">{t("onboarding.stepLanguage")}</h2>
            <div className="grid grid-cols-2 gap-3">
              {LANGUAGES.map((l) => (
                <button key={l.code}
                  onClick={() => void chooseLang(l.code)}
                  className="rounded-[var(--radius-lg)] border border-[var(--border)] bg-[var(--surface)] px-4 py-3 text-start transition-colors hover:border-[var(--accent)]">
                  <div className="font-semibold" dir={l.rtl ? "rtl" : "ltr"}>{l.native}</div>
                  <div className="text-xs" style={{ color: "var(--text-faint)" }}>{l.name}</div>
                </button>
              ))}
            </div>
          </div>
        )}

        {step === "preset" && (
          <div className="text-center">
            <h2 className="mb-1 text-xl font-bold">{t("onboarding.stepPreset")}</h2>
            <p className="mb-6 text-sm" style={{ color: "var(--text-secondary)" }}>{t("onboarding.stepPresetSub")}</p>
            <div className="flex flex-col gap-3 text-start">
              {([
                { key: "fa-en", label: t("settings.presetFaEn"), hint: "en-fa · Zipformer v9a" },
                { key: "en", label: t("settings.presetEn"), hint: "en-es-it-pt" },
                { key: "auto", label: t("settings.presetAuto"), hint: "tinylid · 78 languages" },
              ] as { key: SpeechPreset; label: string; hint: string }[]).map((o) => (
                <button key={o.key} onClick={() => void choosePreset(o.key)}
                  className="rounded-[var(--radius-lg)] border border-[var(--border)] bg-[var(--surface)] px-4 py-3 text-start transition-colors hover:border-[var(--accent)]">
                  <div className="font-semibold" dir="auto">{o.label}</div>
                  <div className="text-xs ltr-inline" style={{ color: "var(--text-faint)" }}>{o.hint}</div>
                </button>
              ))}
            </div>
          </div>
        )}

        {step === "model" && (
          <div className="text-center">
            <h2 className="mb-1 text-xl font-bold">{t("onboarding.stepModel")}</h2>
            <p className="mb-6 text-sm" style={{ color: "var(--text-secondary)" }}>
              {pack ? t("onboarding.stepModelSub", { size: formatBytes(pack.sizeBytes) }) : "—"}
            </p>
            <div className="mb-4 flex items-center justify-center gap-2">
              <Badge tone="accent" dir="ltr">{pack?.displayName ?? "—"}</Badge>
              <Badge tone="neutral" dir="ltr">Apache-2.0</Badge>
            </div>
            <div className="mx-auto mb-6 h-2 w-full max-w-xs overflow-hidden rounded-full" style={{ background: "var(--surface-3)" }}>
              <div className="h-full rounded-full transition-all" style={{ width: `${Math.round(dlProgress * 100)}%`, background: "var(--accent)" }} />
            </div>
            {dlProgress === 0 && (
              <Button size="lg" onClick={downloadPack} disabled={!isTauri()}>
                {t("common.download")} {pack ? formatBytes(pack.sizeBytes) : ""}
              </Button>
            )}
            {!isTauri() && <p className="mt-3 text-xs" style={{ color: "var(--text-faint)" }}>{t("common.offline")}</p>}
          </div>
        )}

        {step === "mic" && (
          <div className="text-center">
            <h2 className="mb-1 text-xl font-bold">{t("onboarding.stepMic")}</h2>
            <p className="mb-6 text-sm" style={{ color: "var(--text-secondary)" }}>{t("onboarding.stepMicSub")}</p>
            <div className="mb-4">
              <LiveWaveform level={micLevel} active={micOk} height={80} />
            </div>
            {!micOk ? (
              <Button size="lg" onClick={startMicTest}>{t("dictate.micTest")}</Button>
            ) : (
              <p className="text-sm" style={{ color: "var(--success)" }}>{t("onboarding.micReady")}</p>
            )}
            <div className="mt-8">
              <Button size="lg" onClick={finish}>{fa ? "شروع رونویسی" : t("onboarding.start")}</Button>
            </div>
          </div>
        )}
      </div>
    </div>
  );
}
