import React, { createContext, useCallback, useContext, useEffect, useMemo, useState } from "react";
import { api } from "../lib/tauri";
import type { PageId, Project, SessionUser } from "../types";

export interface ToastMessage {
  id: string;
  type: "success" | "error" | "info";
  title: string;
  description?: string;
}

interface AppContextValue {
  authLoading: boolean;
  hasAccounts: boolean;
  currentUser: SessionUser | null;
  setCurrentUser: (user: SessionUser | null) => void;
  refreshAuth: () => Promise<void>;
  logoutUser: () => Promise<void>;
  activePage: PageId;
  setActivePage: (page: PageId) => void;
  projects: Project[];
  activeProjectId: string | null;
  setActiveProjectId: (id: string | null) => void;
  activeProject: Project | null;
  refreshTick: number;
  triggerRefresh: () => Promise<void>;
  toasts: ToastMessage[];
  toast: {
    success: (title: string, description?: string) => void;
    error: (title: string, description?: string) => void;
    info: (title: string, description?: string) => void;
  };
  dismissToast: (id: string) => void;
  commandOpen: boolean;
  setCommandOpen: (open: boolean) => void;
}

const AppContext = createContext<AppContextValue | null>(null);

export const AppProvider: React.FC<{ children: React.ReactNode }> = ({ children }) => {
  const [authLoading, setAuthLoading] = useState(true);
  const [hasAccounts, setHasAccounts] = useState(false);
  const [currentUser, setCurrentUser] = useState<SessionUser | null>(null);
  const [activePage, setActivePage] = useState<PageId>("dashboard");
  const [projects, setProjects] = useState<Project[]>([]);
  const [activeProjectId, setActiveProjectId] = useState<string | null>(null);
  const [refreshTick, setRefreshTick] = useState(0);
  const [toasts, setToasts] = useState<ToastMessage[]>([]);
  const [commandOpen, setCommandOpen] = useState(false);

  const refreshAuth = useCallback(async () => {
    try {
      const status = await api.getAuthStatus();
      setHasAccounts(status.hasAccounts);
      setCurrentUser(status.currentUser);
    } catch (err) {
      console.error("Failed to load auth status:", err);
    } finally {
      setAuthLoading(false);
    }
  }, []);

  const loadProjects = useCallback(async () => {
    if (!currentUser) return;
    try {
      const list = await api.listProjects();
      setProjects(list);
    } catch (err) {
      console.error("Failed to load projects:", err);
    }
  }, [currentUser]);

  useEffect(() => {
    refreshAuth();
  }, [refreshAuth]);

  useEffect(() => {
    loadProjects();
  }, [loadProjects]);

  const logoutUser = useCallback(async () => {
    try {
      await api.logout();
    } catch {
      // ignore
    }
    setCurrentUser(null);
    setActivePage("dashboard");
  }, []);

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === "k") {
        e.preventDefault();
        setCommandOpen((prev) => !prev);
      }
    };
    window.addEventListener("keydown", onKeyDown);
    return () => window.removeEventListener("keydown", onKeyDown);
  }, []);

  const triggerRefresh = useCallback(async () => {
    await loadProjects();
    setRefreshTick((t) => t + 1);
  }, [loadProjects]);

  const dismissToast = useCallback((id: string) => {
    setToasts((prev) => prev.filter((t) => t.id !== id));
  }, []);

  const pushToast = useCallback(
    (type: ToastMessage["type"], title: string, description?: string) => {
      const id = `${Date.now()}-${Math.random().toString(36).slice(2, 7)}`;
      setToasts((prev) => [...prev, { id, type, title, description }]);
      setTimeout(() => {
        dismissToast(id);
      }, 4200);
    },
    [dismissToast]
  );

  const toast = {
    success: (title: string, description?: string) => pushToast("success", title, description),
    error: (title: string, description?: string) => pushToast("error", title, description),
    info: (title: string, description?: string) => pushToast("info", title, description),
  };

  const activeProject = projects.find((p) => p.id === activeProjectId) ?? null;

  const value = useMemo(
    () => ({
      authLoading,
      hasAccounts,
      currentUser,
      setCurrentUser,
      refreshAuth,
      logoutUser,
      activePage,
      setActivePage,
      projects,
      activeProjectId,
      setActiveProjectId,
      activeProject,
      refreshTick,
      triggerRefresh,
      toasts,
      toast,
      dismissToast,
      commandOpen,
      setCommandOpen,
    }),
    [
      authLoading,
      hasAccounts,
      currentUser,
      refreshAuth,
      logoutUser,
      activePage,
      projects,
      activeProjectId,
      activeProject,
      refreshTick,
      triggerRefresh,
      toasts,
      toast,
      dismissToast,
      commandOpen,
    ]
  );

  return <AppContext.Provider value={value}>{children}</AppContext.Provider>;
};

export function useApp() {
  const ctx = useContext(AppContext);
  if (!ctx) throw new Error("useApp must be used inside AppProvider");
  return ctx;
}
