import { useId, useRef, useState } from "react";
import { AppIcon, Button, Tooltip } from "rain-ui";
import type { Permission } from "./types";

/*
 * ApprovalCard and ToolInput from KokonutUI Ai Tool Approval 1.0.0.
 * Source: https://layro.dev/@kokonut-labs/ai-tool-approval
 * Copyright (c) 2025 kokonutUI
 *
 * Permission is hereby granted, free of charge, to any person obtaining a copy
 * of this software and associated documentation files (the "Software"), to deal
 * in the Software without restriction, including without limitation the rights
 * to use, copy, modify, merge, publish, distribute, sublicense, and/or sell
 * copies of the Software, and to permit persons to whom the Software is
 * furnished to do so, subject to the following conditions:
 *
 * The above copyright notice and this permission notice shall be included in all
 * copies or substantial portions of the Software.
 *
 * THE SOFTWARE IS PROVIDED "AS IS", WITHOUT WARRANTY OF ANY KIND, EXPRESS OR
 * IMPLIED, INCLUDING BUT NOT LIMITED TO THE WARRANTIES OF MERCHANTABILITY,
 * FITNESS FOR A PARTICULAR PURPOSE AND NONINFRINGEMENT. IN NO EVENT SHALL THE
 * AUTHORS OR COPYRIGHT HOLDERS BE LIABLE FOR ANY CLAIM, DAMAGES OR OTHER
 * LIABILITY, WHETHER IN AN ACTION OF CONTRACT, TORT OR OTHERWISE, ARISING FROM,
 * OUT OF OR IN CONNECTION WITH THE SOFTWARE OR THE USE OR OTHER DEALINGS IN THE
 * SOFTWARE.
 */

function ToolInput({ input, terminal }: { input: string; terminal: boolean }) {
  return (
    <pre className="permission-target" tabIndex={0} aria-label="授权目标">
      {terminal && <span aria-hidden="true" className="select-none text-muted-foreground">{"$ "}</span>}
      <code>{input}</code>
    </pre>
  );
}

export function PermissionPrompt({ permission, onAnswer }: {
  permission: Permission;
  onAnswer: (choice: "allow" | "deny") => Promise<void>;
}) {
  const heading = useId();
  const pending = useRef(false);
  const [choice, setChoice] = useState<"allow" | "deny" | null>(null);
  const [error, setError] = useState("");
  const detail = permission.detail.trim();
  const target = permission.path.trim();
  const tool = permission.tool.trim();
  const toolName = tool.split("(")[0].trim();
  const terminal = /bash|shell|terminal|exec|command/i.test(toolName);
  const input = target || detail;
  const showReason = target && detail && !target.startsWith(detail.replace(/(?:…|\.\.\.)$/, ""));

  async function respond(value: "allow" | "deny") {
    if (pending.current) return;
    pending.current = true;
    setChoice(value);
    setError("");
    try {
      await onAnswer(value);
    } catch (reason) {
      pending.current = false;
      setChoice(null);
      setError(reason instanceof Error ? reason.message : String(reason));
    }
  }

  return (
    <section className="permission-prompt grid min-w-0 gap-2 py-1" aria-labelledby={heading} aria-busy={choice !== null}>
      <header className="flex min-w-0 items-center gap-2 text-sm">
        <span className="flex size-7 shrink-0 items-center justify-center rounded-md bg-secondary text-muted-foreground">
          <AppIcon name={terminal ? "terminal" : "lock"} size={15} />
        </span>
        <h2 id={heading} className="shrink-0 font-medium">需要授权</h2>
        {toolName && toolName !== detail && toolName !== target && <Tooltip asChild content={toolName}>
          <span className="truncate font-mono text-xs text-muted-foreground">{toolName}</span>
        </Tooltip>}
      </header>
      {input && <ToolInput input={input} terminal={terminal} />}
      {showReason && <p className="break-words text-xs text-muted-foreground">{detail}</p>}
      <div className="flex flex-wrap items-center justify-end gap-2">
        <span role="status" className="mr-auto text-xs text-muted-foreground">{choice ? "正在提交决定…" : ""}</span>
        <Button type="button" size="sm" variant="danger" className="permission-danger" disabled={choice !== null}
          onClick={() => void respond("deny")}>拒绝</Button>
        <Button type="button" size="sm" variant="primary" disabled={choice !== null} onClick={() => void respond("allow")}>允许本次</Button>
      </div>
      {error && <p className="permission-danger break-words text-xs" role="alert">{error}</p>}
    </section>
  );
}
