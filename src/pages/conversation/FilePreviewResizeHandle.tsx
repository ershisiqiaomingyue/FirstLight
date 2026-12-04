import { useRef, useState, type PointerEvent } from "react";

export function FilePreviewResizeHandle({ onWidth }: { onWidth: (width: number) => void }) {
  const drag = useRef<{ x: number; width: number; max: number } | null>(null);
  const [resizing, setResizing] = useState(false);

  function start(event: PointerEvent<HTMLButtonElement>) {
    const pane = event.currentTarget.closest(".file-preview-pane");
    const workspace = pane?.parentElement;
    if (!pane || !workspace || event.button !== 0 || !event.isPrimary) return;
    event.preventDefault();
    const workspaceWidth = workspace.getBoundingClientRect().width;
    drag.current = {
      x: event.clientX,
      width: pane.getBoundingClientRect().width,
      max: Math.max(280, Math.min(workspaceWidth * 0.72, workspaceWidth - 280)),
    };
    event.currentTarget.setPointerCapture(event.pointerId);
    setResizing(true);
  }

  function move(event: PointerEvent<HTMLButtonElement>) {
    if (!drag.current || !event.currentTarget.hasPointerCapture(event.pointerId)) return;
    const { width, x, max } = drag.current;
    onWidth(Math.round(Math.min(max, Math.max(280, width + x - event.clientX))));
  }

  function stop() {
    drag.current = null;
    setResizing(false);
  }

  return (
    <button type="button" className="file-preview-resize" aria-label="调整预览宽度"
      data-resizing={resizing || undefined} onPointerDown={start} onPointerMove={move}
      onLostPointerCapture={stop} />
  );
}
