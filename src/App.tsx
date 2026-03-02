import { useState, useEffect } from "react";
import { invoke } from "@tauri-apps/api/core";
import { Sidebar } from "./components/Sidebar";
import { ChatView } from "./components/ChatView";
import { SettingsPanel } from "./components/SettingsPanel";
import { DocManager } from "./components/DocManager";
import { useSettingsStore } from "./stores/settingsStore";

function App() {
  const [showSettings, setShowSettings] = useState(false);
  const [showDocs, setShowDocs] = useState(false);
  const { settings, setSettings } = useSettingsStore();

  // Load settings and apply theme on mount
  useEffect(() => {
    invoke<typeof settings>("get_settings")
      .then((s) => {
        setSettings(s);
        applyTheme(s.theme);
      })
      .catch(() => {
        applyTheme("dark");
      });
  }, []);

  useEffect(() => {
    applyTheme(settings.theme);
  }, [settings.theme]);

  const applyTheme = (theme: string) => {
    const root = document.documentElement;
    if (theme === "dark") {
      root.classList.add("dark");
    } else if (theme === "light") {
      root.classList.remove("dark");
    } else {
      // system
      if (window.matchMedia("(prefers-color-scheme: dark)").matches) {
        root.classList.add("dark");
      } else {
        root.classList.remove("dark");
      }
    }
  };

  return (
    <div className="flex h-screen bg-white dark:bg-zinc-900 text-zinc-900 dark:text-zinc-100">
      <Sidebar
        onOpenSettings={() => setShowSettings(true)}
        onOpenDocs={() => setShowDocs(true)}
      />
      <main className="flex-1 flex flex-col min-w-0">
        <ChatView />
      </main>

      {showSettings && (
        <SettingsPanel onClose={() => setShowSettings(false)} />
      )}
      {showDocs && <DocManager onClose={() => setShowDocs(false)} />}
    </div>
  );
}

export default App;
