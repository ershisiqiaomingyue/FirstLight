import { useState } from "react";
import { ArtifactsPage } from "./pages/artifacts/ArtifactsPage";
import { ConversationPage } from "./pages/conversation/ConversationPage";
import { LearnPage } from "./pages/learn/LearnPage";
import { DesktopMenu, DesktopNavigation, type Surface } from "./shell/DesktopChrome";
import "./shell/desktop.css";

const beamPreferenceKey = "firstlight.border-beam";

export function App() {
  const [surface, setSurface] = useState<Surface>("home");
  const [selectedId, setSelectedId] = useState<string | null>(null);
  const [previewSidebar, setPreviewSidebar] = useState(false);
  const [beamEnabled, setBeamEnabled] = useState(() => localStorage.getItem(beamPreferenceKey) !== "off");

  return (
    <div className="desktop-shell">
      <DesktopMenu
        surface={surface}
        onNavigate={setSurface}
        onNew={() => {
          setSelectedId(null);
          setSurface("home");
        }}
        preview={previewSidebar}
        onPreviewChange={(enabled) => {
          setPreviewSidebar(enabled);
          if (enabled) setSurface("home");
        }}
      />
      <div className="desktop-body">
        <DesktopNavigation
          surface={surface}
          onNavigate={setSurface}
          beamEnabled={beamEnabled}
          onBeamChange={(enabled) => {
            localStorage.setItem(beamPreferenceKey, enabled ? "on" : "off");
            setBeamEnabled(enabled);
          }}
        />
        <div className="desktop-content-card" data-surface={surface}>
          <main className="desktop-workspace">
            <ConversationPage
              active={surface === "home"}
              preview={previewSidebar}
              beamEnabled={beamEnabled}
              selectedId={selectedId}
              onSelect={setSelectedId}
            />
            {surface === "artifacts" ? <ArtifactsPage /> : null}
            {surface === "learn" ? <LearnPage /> : null}
          </main>
        </div>
      </div>
    </div>
  );
}
