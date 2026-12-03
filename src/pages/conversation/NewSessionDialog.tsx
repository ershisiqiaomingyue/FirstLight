import { useEffect, useRef, useState } from "react";
import {
  Button,
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
  Select,
  AppIcon,
} from "rain-ui";
import { engineOptions } from "./api";
import { rememberedChoices } from "./enginePrefs";
import { AgentPicker, optionChoices } from "./pickers";
import { workspaceName } from "./sidebar/WorkspaceSidebar";
import type { Engine, Option } from "./types";

/** 三类档位的中文名。顺序沿用后端给的顺序（模型 → 思考强度 → 交互模式）。 */
const kindLabel: Record<string, string> = {
  model: "模型",
  effort: "思考强度",
  mode: "交互模式",
};

/**
 * 项目行的 `+`：在某个已打开的目录里起会话，先挑智能体，再挑模型。
 *
 * 档位是引擎在 `session/new` 里才报的，所以后端为此开一个临时会话（`engine_options`），
 * 读完立刻关掉——不会出现在会话列表里，也不花 token。同一引擎只探一次，结果缓存在本组件。
 */
export function NewSessionDialog({ project, projectLabel, preferredEngine, engines, onClose, onStart }: {
  /** 要在哪个目录里起会话；`null` 表示关着。 */
  project: string | null;
  projectLabel?: string;
  preferredEngine?: string;
  engines: Engine[];
  onClose: () => void;
  onStart: (choice: { engineId: string; optionPrefs: Record<string, string> }) => void;
}) {
  const [engineId, setEngineId] = useState("");
  const [options, setOptions] = useState<Option[] | null>(null);
  const [loading, setLoading] = useState(false);
  const [error, setError] = useState<string | null>(null);
  const [picks, setPicks] = useState<Record<string, string>>({});
  const cache = useRef(new Map<string, Option[]>());

  const open = project !== null;
  const ready = engines.filter((engine) => engine.status === "ready");
  const engine = ready.find((item) => item.id === engineId) ?? null;

  // 每次打开都回到一个能用的智能体：上次选的那家还在就留着，卸载了就换第一个。
  useEffect(() => {
    if (!open) return;
    setError(null);
    setEngineId((current) => ready.find((item) => item.id === preferredEngine)?.id ??
      ready.find((item) => item.id === current)?.id ?? ready[0]?.id ?? "");
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [open, engines, preferredEngine]);

  useEffect(() => {
    if (!open || !engineId) {
      setOptions(null);
      return;
    }
    const cached = cache.current.get(engineId);
    if (cached) {
      setOptions(cached);
      setLoading(false);
      setError(null);
      return;
    }
    let cancelled = false;
    setOptions(null);
    setLoading(true);
    setError(null);
    engineOptions(engineId)
      .then((list) => {
        if (cancelled) return;
        cache.current.set(engineId, list);
        setOptions(list);
      })
      .catch((reason: unknown) => {
        if (!cancelled) setError(reason instanceof Error ? reason.message : String(reason));
      })
      .finally(() => {
        if (!cancelled) setLoading(false);
      });
    return () => {
      cancelled = true;
    };
  }, [open, engineId]);

  // 默认值取这台引擎上次用的档位（可能不存在了，那就退回引擎自己报的当前值）。
  useEffect(() => {
    if (!options) return;
    const remembered = rememberedChoices(engineId);
    const next: Record<string, string> = {};
    for (const option of options) {
      const wanted = remembered[option.id];
      const usable = wanted !== undefined && option.choices.some((choice) => choice.value === wanted);
      next[option.id] = usable ? wanted : option.current;
    }
    setPicks(next);
  }, [options, engineId]);

  function start() {
    if (!engine) return;
    onStart({ engineId: engine.id, optionPrefs: picks });
  }

  return (
    <Dialog open={open} onOpenChange={(next) => { if (!next) onClose(); }}>
      <DialogContent className="new-session-dialog gap-0 rounded-2xl bg-popover p-5 sm:max-w-[440px]">
        <header className="pr-14">
          <DialogTitle className="text-base font-semibold">新建对话</DialogTitle>
          <DialogDescription className="mt-2 flex items-center gap-2 truncate text-xs text-muted-foreground">
            <AppIcon name="folder" size={14} aria-hidden />
            {projectLabel ?? (project ? workspaceName(project) : null)}
          </DialogDescription>
        </header>

        <div className="mt-5 grid grid-cols-[64px_minmax(0,1fr)] items-center gap-x-3 gap-y-2.5">
          <p className="text-xs text-muted-foreground">智能体</p>
          <AgentPicker
            engines={engines}
            value={engineId}
            onChange={(id) => {
              if (id === engineId) return;
              setOptions(null);
              setPicks({});
              setLoading(true);
              setEngineId(id);
            }}
            inDialog
          />

          {options?.filter((option) => kindLabel[option.kind] && option.choices.length).map((option) => (
            <div key={option.id} className="contents">
              <p className="text-xs text-muted-foreground">{kindLabel[option.kind] ?? option.name}</p>
              <Select
                options={optionChoices(option, engineId)}
                value={picks[option.id] ?? option.current}
                onChange={(value) => setPicks((current) => ({ ...current, [option.id]: value }))}
                aria-label={`选择${kindLabel[option.kind] ?? option.name}`}
                className="w-full"
              />
            </div>
          ))}
        </div>

        {/* 探测要起一个临时会话，慢的时候说明白在干嘛；读不到就退回「连上后再选」。 */}
        {loading ? <p className="mt-3 text-xs text-muted-foreground">正在读取这个智能体能选的档位…</p> : null}
        {error ? <p role="alert" className="mt-3 text-xs text-destructive">读不到可选档位：{error}</p> : null}
        {!engine && !loading ? <p className="mt-3 text-xs text-muted-foreground">还没有能对话的智能体，先到设置里装一个（或切到「对话」）。</p> : null}

        <div className="mt-6 flex items-center justify-end gap-2">
          <Button variant="danger" size="sm" onClick={onClose}>取消</Button>
          <Button size="sm" disabled={!engine || loading} onClick={start}>开始对话</Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
