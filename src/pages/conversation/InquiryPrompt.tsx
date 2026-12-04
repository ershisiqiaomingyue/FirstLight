import { useId, useLayoutEffect, useRef, useState } from "react";
import { AppIcon, Button, Checkbox } from "rain-ui";
import type { Inquiry } from "./types";

export function InquiryPrompt({ inquiry, onAnswer }: {
  inquiry: Inquiry;
  onAnswer: (content: Record<string, string | string[]> | null) => Promise<void>;
}) {
  const heading = useId();
  const [values, setValues] = useState<Record<string, string | string[]>>(() => Object.fromEntries(
    inquiry.fields.map((field) => [field.id, field.mode === "multiple" ? [] : ""]),
  ));
  const [busy, setBusy] = useState(false);
  const [error, setError] = useState("");
  const [step, setStep] = useState(0);
  const stepHeading = useRef<HTMLLegendElement>(null);
  const field = inquiry.fields[step];
  const last = step === inquiry.fields.length - 1;
  const current = values[field?.id];
  const chosen = Array.isArray(current) ? current : [];
  const multiple = field?.mode === "multiple";
  const max = field?.max ?? Infinity;
  const ready = chosen.length >= (field?.min ?? 0) && chosen.length <= max;

  useLayoutEffect(() => {
    if (step > 0) stepHeading.current?.focus();
  }, [step]);

  async function submit(content: Record<string, string | string[]> | null) {
    if (busy) return;
    setBusy(true);
    setError("");
    try {
      await onAnswer(content);
    } catch (reason) {
      setBusy(false);
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  }

  function advance(answers: typeof values) {
    setValues(answers);
    setError("");
    if (last) void submit(answers);
    else setStep(step + 1);
  }

  return (
    <section className="permission-prompt inquiry-prompt grid min-w-0 gap-2 py-1" aria-labelledby={heading} aria-busy={busy}>
      <header className="flex min-w-0 items-center gap-2 text-sm">
        <span className="flex size-7 shrink-0 items-center justify-center rounded-md bg-secondary text-muted-foreground">
          <AppIcon name="message" size={15} />
        </span>
        <h2 id={heading} className="font-medium">需要你选择</h2>
      </header>
      <p className="break-words text-sm">{inquiry.message}</p>
      {field && <fieldset key={field.id} className="inquiry-field" disabled={busy}>
        <legend ref={stepHeading} tabIndex={-1}>
          {field.label}
          {inquiry.fields.length > 1 && <span className="ml-2 font-normal text-muted-foreground">{step + 1} / {inquiry.fields.length}</span>}
        </legend>
        {field.detail ? <p>{field.detail}</p> : null}
        <div className="inquiry-options">
          {field.options.map((option) => {
          const checked = chosen.includes(option.value);
          const label = <span>
            <b>{option.label}</b>
            {option.detail ? <small>{option.detail}</small> : null}
          </span>;
          return multiple ? (
            <label key={option.value} className="inquiry-option">
              <Checkbox checked={checked} disabled={busy || (!checked && chosen.length >= max)}
                onChange={(next) => setValues((previous) => {
                  const selected = previous[field.id];
                  const existing = Array.isArray(selected) ? selected : [];
                  const changed = next ? [...new Set([...existing, option.value])].slice(0, max)
                    : existing.filter((value) => value !== option.value);
                  return { ...previous, [field.id]: changed };
                })} />
              {label}
            </label>
          ) : (
            <Button key={option.value} type="button" variant="secondary" size="sm" disabled={busy}
              className="inquiry-option justify-start whitespace-normal text-left"
              onClick={() => advance({ ...values, [field.id]: option.value })}>{label}</Button>
          );
          })}
        </div>
      </fieldset>}
      <div className="flex flex-wrap items-center justify-end gap-2">
        {step > 0 && <Button type="button" size="sm" variant="ghost" disabled={busy} onClick={() => {
          setError("");
          setStep(step - 1);
        }}>上一步</Button>}
        <Button type="button" size="sm" variant="danger" disabled={busy} onClick={() => void submit(null)}>拒绝</Button>
        {multiple && <Button type="button" size="sm" variant="primary" disabled={busy || !ready}
          onClick={() => advance(values)}>{last ? "提交" : "下一步"}</Button>}
      </div>
      {error ? <p className="permission-danger break-words text-xs" role="alert">{error}</p> : null}
    </section>
  );
}
