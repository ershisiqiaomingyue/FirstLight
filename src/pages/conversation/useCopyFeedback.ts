import { useEffect, useRef, useState } from "react";

export function useCopyFeedback() {
  const [copied, setCopied] = useState(false);
  const [failure, setFailure] = useState("");
  const timeout = useRef<number | undefined>(undefined);
  useEffect(() => () => window.clearTimeout(timeout.current), []);

  async function copy(text: string) {
    window.clearTimeout(timeout.current);
    try {
      await navigator.clipboard.writeText(text);
      setFailure("");
      setCopied(true);
      timeout.current = window.setTimeout(() => setCopied(false), 1400);
    } catch {
      setCopied(false);
      setFailure("无法访问剪贴板");
    }
  }

  return { copied, failure, copy };
}
