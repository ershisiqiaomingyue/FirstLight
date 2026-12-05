import { useState } from "react";
import { Toaster } from "sonner";
import { ArtifactsPage } from "./pages/artifacts/ArtifactsPage";
import { ConversationPage } from "./pages/conversation/ConversationPage";
import { RemoveWorkspaceItemDialog, type RemovalPrompt } from "./pages/conversation/RemoveWorkspaceItemDialog";
import type { PromptPreview } from "./pages/conversation/types";
import { LearnPage } from "./pages/learn/LearnPage";
import { SettingsPage } from "./pages/settings/SettingsPage";
import { DesktopMenu, DesktopNavigation, type Surface } from "./shell/DesktopChrome";
import { StartupUpdates, type UpdatePreview } from "./shell/StartupUpdates";
import { loadUsageEndpoints, loadUsageProviders, normalizeUsageProviders, saveUsageEndpoints, saveUsageProviders, type UsageEndpoint, type UsageProviderId } from "./shell/usagePreferences";
import "./shell/desktop.css";

export function App() {
  const [surface, setSurface] = useState<Surface>("home");
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [previewSidebar, setPreviewSidebar] = useState(false);
  const [promptPreview, setPromptPreview] = useState<PromptPreview>(null);
  const [usageProviders, setUsageProviders] = useState(loadUsageProviders);
  const [usageEndpoints, setUsageEndpoints] = useState(loadUsageEndpoints);
  const [usageSettingsPreview, setUsageSettingsPreview] = useState(false);
  const [usagePreview, setUsagePreview] = useState(false);
  const [updatePreview, setUpdatePreview] = useState<UpdatePreview>(null);
  const [removalPreview, setRemovalPreview] = useState<RemovalPrompt | null>(null);

  function updateUsageProviders(id: UsageProviderId, enabled: boolean) {
    const next = normalizeUsageProviders(enabled ? [...usageProviders, id] : usageProviders.filter((current) => current !== id));
    saveUsageProviders(next);
    setUsageProviders(next);
    setUsagePreview(false);
  }

  function updateUsageEndpoint(id: UsageProviderId, endpoint: UsageEndpoint | undefined) {
    const next = { ...usageEndpoints, [id]: endpoint };
    saveUsageEndpoints(next);
    setUsageEndpoints(next);
  }

  function navigate(next: Surface) {
    setUsageSettingsPreview(false);
    setSurface(next);
  }

  return (
    <div className="desktop-shell">
      <Toaster position="top-center" offset={54} containerAriaLabel="操作通知"
        toastOptions={{ className: "firstlight-toast", style: {
          color: "hsl(var(--popover-foreground))",
          borderColor: "hsl(var(--border))",
        } }} />
      <StartupUpdates preview={updatePreview} onDismissPreview={() => setUpdatePreview(null)} />
      <RemoveWorkspaceItemDialog prompt={removalPreview} onCancel={() => setRemovalPreview(null)}
        onConfirm={() => setRemovalPreview(null)} />
      <DesktopMenu
        surface={surface}
        onNavigate={navigate}
        onNew={() => {
          setSelectedId(null);
          setSurface("home");
        }}
        debug={{
          preview: previewSidebar,
          onPreviewChange: (enabled) => {
            setPreviewSidebar(enabled);
            if (enabled) setSurface("home");
          },
          promptPreview,
          onPromptPreviewChange: (kind) => {
            setPromptPreview(kind);
            if (kind) setSurface("home");
          },
          onPreviewUsage: () => setUsagePreview(true),
          onPreviewUsageSettings: () => { setUsageSettingsPreview(true); setSurface("settings"); },
          onPreviewUpdates: (kind) => {
            setPromptPreview(null);
            setUpdatePreview(kind);
          },
          onPreviewRemoval: (kind) => setRemovalPreview({ kind, name: kind === "project" ? "示例项目" : "示例对话" }),
        }}
      />
      <div className="desktop-body">
        <DesktopNavigation surface={surface} onNavigate={navigate}
          usageProviders={usageProviders} usageEndpoints={usageEndpoints} usagePreview={usagePreview} onDismissUsagePreview={() => setUsagePreview(false)} />
        <div className="desktop-content-card" data-surface={surface}>
          <main className="desktop-workspace">
            <ConversationPage
              active={surface === "home"}
              preview={previewSidebar}
              promptPreview={promptPreview}
              onDismissPromptPreview={() => setPromptPreview(null)}
              selectedId={selectedId}
              onSelect={setSelectedId}
            />
            {surface === "artifacts" ? <ArtifactsPage /> : null}
            {surface === "learn" ? <LearnPage /> : null}
            <SettingsPage active={surface === "settings"} usage={{
              enabled: usageProviders, endpoints: usageEndpoints, onEnabled: updateUsageProviders,
              onEndpoint: updateUsageEndpoint, preview: usageSettingsPreview,
            }} onDismissUsagePreview={() => setUsageSettingsPreview(false)} />
          </main>
        </div>
      </div>
    </div>
  );
}
