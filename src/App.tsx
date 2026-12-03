import { useState } from "react";
import { Toaster } from "sonner";
import { ArtifactsPage } from "./pages/artifacts/ArtifactsPage";
import { ConversationPage } from "./pages/conversation/ConversationPage";
import { LearnPage } from "./pages/learn/LearnPage";
import { SettingsPage } from "./pages/settings/SettingsPage";
import { DesktopMenu, DesktopNavigation, type Surface } from "./shell/DesktopChrome";
import "./shell/desktop.css";

export function App() {
  const [surface, setSurface] = useState<Surface>("home");
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [previewSidebar, setPreviewSidebar] = useState(false);
  const [permissionPreview, setPermissionPreview] = useState(false);

  return (
    <div className="desktop-shell">
      <Toaster position="bottom-right" containerAriaLabel="操作通知"
        toastOptions={{ className: "firstlight-toast", style: {
          background: "hsl(var(--popover))",
          color: "hsl(var(--popover-foreground))",
          borderColor: "hsl(var(--border))",
        } }} />
      <DesktopMenu
        surface={surface}
        onNavigate={setSurface}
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
          permissionPreview,
          onPermissionPreviewChange: (enabled) => {
            setPermissionPreview(enabled);
            if (enabled) setSurface("home");
          },
        }}
      />
      <div className="desktop-body">
        <DesktopNavigation surface={surface} onNavigate={setSurface} />
        <div className="desktop-content-card" data-surface={surface}>
          <main className="desktop-workspace">
            <ConversationPage
              active={surface === "home"}
              preview={previewSidebar}
              permissionPreview={permissionPreview}
              onDismissPermissionPreview={() => setPermissionPreview(false)}
              selectedId={selectedId}
              onSelect={setSelectedId}
            />
            {surface === "artifacts" ? <ArtifactsPage /> : null}
            {surface === "learn" ? <LearnPage /> : null}
            <SettingsPage active={surface === "settings"} />
          </main>
        </div>
      </div>
    </div>
  );
}
