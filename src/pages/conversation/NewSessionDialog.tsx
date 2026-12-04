import { useEffect, useState } from "react";
import {
  Button,
  Dialog,
  DialogContent,
  DialogDescription,
  DialogTitle,
  Select,
  AppIcon,
} from "rain-ui";
import { cachedEngineOptions, engineOptions } from "./api";
import { rememberedChoices } from "./enginePrefs";
import { useFullAccessConfirm } from "./FullAccessDialog";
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
 * 读完立刻关掉，会话列表不会新增记录。弹窗复用主页预热和设置刷新拿到的选项。
 */
export function NewSessionDialog({ project, projectLabel, preferredEngine, engines, onClose, onStart }: {
  /** 要在哪个目录里起会话；`null` 表示关着。 */
  project: string | null;
  projectLabel?: string;
  preferredEngine?: string;
  engines: Engine[];
  onClose: () => void;
  onStart: (choice: { engineId: string; optionPrefs: Record<string, string>; options: Option[] }) => void;
}) {
  const [selectedEngine, setSelectedEngine] = useState("");
  const [result, setResult] = useState<{ engineId: string; options?: Option[]; error?: string }>();
  const [picks, setPicks] = useState<Record<string, string>>({});
  const { request, dialog } = useFullAccessConfirm();
  const open = project !== null;
  const ready = engines.filter((engine) => engine.status === "ready");
  const engine = ready.find((item) => item.id === selectedEngine) ??
    ready.find((item) => item.id === preferredEngine) ?? ready[0];
  const engineId = engine?.id ?? "";
  const latest = result?.engineId === engineId ? result : undefined;
  const options = cachedEngineOptions(engineId) ?? latest?.options;
  const error = options ? undefined : latest?.error;
  const loading = open && !!engineId && !options && !error;

  useEffect(() => {
    if (!open || !engineId) {
      setResult(undefined);
      setSelectedEngine("");
      setPicks({});
      return;
    }
    let cancelled = false;
    void engineOptions(engineId)
      .then((list) => {
        if (!cancelled) setResult({ engineId, options: list });
      })
      .catch((reason: unknown) => {
        if (!cancelled) setResult({ engineId, error: reason instanceof Error ? reason.message : String(reason) });
      });
    return () => {
      cancelled = true;
    };
  }, [open, engineId]);

  // 默认值取这台引擎上次用的档位（可能不存在了，那就退回引擎自己报的当前值）。
  const remembered = options ? rememberedChoices(engineId) : {};
  const optionPrefs: Record<string, string> = {};
  for (const option of options ?? []) {
      const wanted = remembered[option.id];
      const picked = picks[option.id];
      const selected = [picked, wanted].find((value) => option.choices.some((choice) => choice.value === value));
      optionPrefs[option.id] = selected ?? option.current;
  }

  function start() {
    if (!engine) return;
    onStart({ engineId: engine.id, optionPrefs, options: options ?? [] });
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
              setResult(undefined);
              setPicks({});
              setSelectedEngine(id);
            }}
            inDialog
          />

          {options?.filter((option) => kindLabel[option.kind] && option.choices.length).map((option) => (
            <div key={option.id} className="contents">
              <p className="text-xs text-muted-foreground">{option.id === "permission" ? "权限" : kindLabel[option.kind] ?? option.name}</p>
              <Select
                options={optionChoices(option, engineId)}
                value={optionPrefs[option.id]}
                onChange={(value) => {
                  const label = optionChoices(option, engineId).find((choice) => choice.value === value)?.label;
                  request(option.kind, value, typeof label === "string" ? label : undefined, () => {
                    setPicks((current) => ({ ...current, [option.id]: value }));
                  });
                }}
                aria-label={`选择${option.id === "permission" ? "权限" : kindLabel[option.kind] ?? option.name}`}
                className="new-session-dialog-select w-full"
              />
            </div>
          ))}
        </div>

        {/* 探测要起一个临时会话，慢的时候说明白在干嘛；读不到就退回「连上后再选」。 */}
        {loading ? <p role="status" className="mt-3 text-xs text-muted-foreground">正在读取档位，可先用默认档位开始对话。</p> : null}
        {error ? <p role="alert" className="mt-3 text-xs text-destructive">读不到可选档位：{error}</p> : null}
        {!engine && !loading ? <p className="mt-3 text-xs text-muted-foreground">还没有能对话的智能体，先到设置里装一个（或切到「对话」）。</p> : null}

        {dialog}
        <div className="mt-6 flex items-center justify-end gap-2">
          <Button variant="danger" size="sm" onClick={onClose}>取消</Button>
          <Button variant="secondary" size="sm" disabled={!engine} onClick={start}>开始对话</Button>
        </div>
      </DialogContent>
    </Dialog>
  );
}
