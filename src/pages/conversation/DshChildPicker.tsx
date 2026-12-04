import { useEffect, useRef, useState } from "react";
import { AppIcon, Button, Popover, PopoverContent, PopoverTrigger } from "rain-ui";
import { dshChildName, dshChildStatus, type DshChild } from "./DshActivity";

export function DshChildPicker({ children, connected, selectedId, onSelect }: {
  children: DshChild[];
  connected: boolean;
  selectedId?: string;
  onSelect: (child: DshChild) => void;
}) {
  const [open, setOpen] = useState(false);
  const closeTimer = useRef<number>();
  const openedWithPointer = useRef(false);

  function clearClose() {
    window.clearTimeout(closeTimer.current);
  }

  useEffect(() => () => window.clearTimeout(closeTimer.current), []);

  function scheduleClose() {
    clearClose();
    if (openedWithPointer.current) closeTimer.current = window.setTimeout(() => setOpen(false), 180);
  }

  return (
    <Popover open={open} onOpenChange={(next) => {
      clearClose();
      if (next) openedWithPointer.current = false;
      setOpen(next);
    }}>
      <PopoverTrigger asChild>
        <Button type="button" variant="ghost" size="sm" className="conversation-subagents-trigger"
          aria-label={`${children.length} 个子智能体`}
          icon={<AppIcon name="bot" size={15} />}
          onPointerEnter={(event) => {
            if (event.pointerType !== "mouse") return;
            clearClose();
            if (!open) {
              openedWithPointer.current = true;
              setOpen(true);
            }
          }}
          onPointerLeave={scheduleClose}>
          {children.length} 个子智能体
        </Button>
      </PopoverTrigger>
      <PopoverContent className="conversation-subagents-popover" align="center"
        aria-label="子智能体列表"
        onOpenAutoFocus={(event) => { if (openedWithPointer.current) event.preventDefault(); }}
        onCloseAutoFocus={(event) => { if (openedWithPointer.current) event.preventDefault(); }}
        onPointerEnter={clearClose} onPointerLeave={scheduleClose}
        onFocusCapture={() => { openedWithPointer.current = false; clearClose(); }}>
        {children.map((child) => (
          <button type="button" key={child.id} className="conversation-subagent-choice"
            aria-current={child.id === selectedId ? "true" : undefined}
            onClick={() => {
              clearClose();
              setOpen(false);
              onSelect(child);
            }}>
            <span className="conversation-subagent-dot" data-running={(connected && child.status === "running") || undefined} aria-hidden />
            <span className="conversation-subagent-name">{dshChildName(child)}</span>
            <span className="conversation-subagent-status">{dshChildStatus(child, connected)}</span>
            <AppIcon name="chevron-right" size={13} aria-hidden />
          </button>
        ))}
      </PopoverContent>
    </Popover>
  );
}
