import { useState } from "react";
import {
  AlertDialog,
  AlertDialogAction,
  AlertDialogCancel,
  AlertDialogContent,
  AlertDialogDescription,
  AlertDialogFooter,
  AlertDialogHeader,
  AlertDialogTitle,
  Button,
  buttonVariants,
} from "rain-ui";
import { isFullAccessMode } from "./fullAccess";

export function FullAccessDialog({ open, onCancel, onConfirm }: {
  open: boolean;
  onCancel: () => void;
  onConfirm: () => void;
}) {
  return (
    <AlertDialog open={open} onOpenChange={(next) => { if (!next) onCancel(); }}>
      {open && (
        <AlertDialogContent className="bg-popover sm:max-w-[400px]">
          <AlertDialogHeader>
            <AlertDialogTitle>允许完全访问？</AlertDialogTitle>
            <AlertDialogDescription>
              完全访问会放开工作区限制。智能体可以修改工作区以外的文件，并在不再询问的情况下执行命令。
            </AlertDialogDescription>
          </AlertDialogHeader>
          <AlertDialogFooter>
            <AlertDialogCancel asChild>
              <Button variant="ghost" size="sm">取消</Button>
            </AlertDialogCancel>
            <AlertDialogAction
              className={buttonVariants({ variant: "destructive", size: "sm" })}
              onClick={onConfirm}
            >
              允许完全访问
            </AlertDialogAction>
          </AlertDialogFooter>
        </AlertDialogContent>
      )}
    </AlertDialog>
  );
}

/** 只有切到完全访问才拦住；取消不调用 commit，选择器保持原值。 */
export function useFullAccessConfirm() {
  const [pending, setPending] = useState<(() => void) | null>(null);
  function request(kind: string, value: string, label: string | undefined, commit: () => void) {
    if (kind === "mode" && isFullAccessMode(value, label)) setPending(() => commit);
    else commit();
  }
  const dialog = (
    <FullAccessDialog
      open={pending !== null}
      onCancel={() => setPending(null)}
      onConfirm={() => {
        const commit = pending;
        setPending(null);
        commit?.();
      }}
    />
  );
  return { request, dialog };
}
