import { useEffect, useRef, useState, type ReactNode } from "react";
import { AppIcon, Button, Popover, PopoverContent, PopoverTrigger } from "rain-ui";
import { dshChildName, dshChildStatus, type DshChild } from "./DshActivity";

export function DshChildPicker({ children, connected, selectedId, onSelect, noun = "子智能体", icon = "bot", statusLabel = dshChildStatus, renderDetails }: {
  children: DshChild[];
  connected: boolean;
  selectedId?: string;
  onSelect: (child: DshChild) => void;
  noun?: string;
  icon?: "bot" | "terminal";
  statusLabel?: (child: DshChild, connected: boolean) => string;
  renderDetails?: (child: DshChild) => ReactNode;
}) {
  const [open, setOpen] = useState(false);
  const [detailId, setDetailId] = useState<string>();
  const detail = children.find((child) => child.id === detailId);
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
      else setDetailId(undefined);
      setOpen(next);
    }}>
      <PopoverTrigger asChild>
        <Button type="button" variant="ghost" size="sm" className="conversation-subagents-trigger"
          aria-label={`${children.length} 个${noun}`}
          icon={<AppIcon name={icon} size={15} />}
          onPointerEnter={(event) => {
            if (event.pointerType !== "mouse") return;
            clearClose();
            if (!open) {
              openedWithPointer.current = true;
              setOpen(true);
            }
          }}
          onPointerLeave={scheduleClose}>
          {children.length} 个{noun}
        </Button>
      </PopoverTrigger>
      <PopoverContent className={detail ? "conversation-subagents-popover conversation-task-detail-popover" : "conversation-subagents-popover"} align="center"
        aria-label={detail ? `${noun}详情` : `${noun}列表`}
        onOpenAutoFocus={(event) => { if (openedWithPointer.current) event.preventDefault(); }}
        onCloseAutoFocus={(event) => { if (openedWithPointer.current) event.preventDefault(); }}
        onPointerEnter={clearClose} onPointerLeave={scheduleClose}
        onFocusCapture={() => { openedWithPointer.current = false; clearClose(); }}>
        {detail && renderDetails ? (
          <>
            <Button type="button" variant="ghost" size="sm" onClick={() => setDetailId(undefined)}
              icon={<AppIcon name="chevron-left" size={14} />}>返回{noun}列表</Button>
            {renderDetails(detail)}
          </>
        ) : children.map((child) => (
          <button type="button" key={child.id} className="conversation-subagent-choice"
            aria-current={child.id === selectedId ? "true" : undefined}
            onClick={() => {
              clearClose();
              if (renderDetails) {
                openedWithPointer.current = false;
                setDetailId(child.id);
                return;
              }
              setOpen(false);
              onSelect(child);
            }}>
            <span className="conversation-subagent-dot" data-running={(connected && child.status === "running") || undefined} aria-hidden />
            <span className="conversation-subagent-name">{dshChildName(child)}</span>
            <span className="conversation-subagent-status">{statusLabel(child, connected)}</span>
            <AppIcon name="chevron-right" size={13} aria-hidden />
          </button>
        ))}
      </PopoverContent>
    </Popover>
  );
}
