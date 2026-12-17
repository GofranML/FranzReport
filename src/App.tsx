import React from "react";
import { AppProvider, useApp } from "./context/AppContext";
import { Sidebar } from "./components/layout/Sidebar";
import { Header } from "./components/layout/Header";
import { ToastContainer } from "./components/ui/ToastContainer";
import { CommandPalette } from "./components/ui/CommandPalette";
import { UpdateModal } from "./components/ui/UpdateModal";
import { ChangelogModal } from "./components/ui/ChangelogModal";
import { DashboardPage } from "./pages/DashboardPage";
import { ProjectsPage } from "./pages/ProjectsPage";
import { PurchasesPage } from "./pages/PurchasesPage";
import { CatalogPage } from "./pages/CatalogPage";
import { ExpensesPage } from "./pages/ExpensesPage";
import { PaymentsPage } from "./pages/PaymentsPage";
import { IncomePage } from "./pages/IncomePage";
import { BudgetPage } from "./pages/BudgetPage";
import { DocumentsPage } from "./pages/DocumentsPage";
import { ReportsPage } from "./pages/ReportsPage";
import { ActivityLogsPage } from "./pages/ActivityLogsPage";
import { LoginPage } from "./pages/LoginPage";
import { ProfilePage } from "./pages/ProfilePage";
import { AccountsPage } from "./pages/AccountsPage";

const PageContent: React.FC = () => {
  const { activePage } = useApp();
  switch (activePage) {
    case "dashboard":
      return <DashboardPage />;
    case "projects":
      return <ProjectsPage />;
    case "purchases":
      return <PurchasesPage />;
    case "catalog":
      return <CatalogPage />;
    case "expenses":
      return <ExpensesPage />;
    case "payments":
      return <PaymentsPage />;
    case "income":
      return <IncomePage />;
    case "budget":
      return <BudgetPage />;
    case "documents":
      return <DocumentsPage />;
    case "reports":
      return <ReportsPage />;
    case "activity":
      return <ActivityLogsPage />;
    case "profile":
      return <ProfilePage />;
    case "accounts":
      return <AccountsPage />;
  }
};

const AppShell: React.FC = () => {
  const { authLoading, currentUser } = useApp();

  if (authLoading) {
    return (
      <div className="h-screen w-screen bg-slate-100 flex items-center justify-center text-xs text-slate-500">
        Memuat FranzReport...
      </div>
    );
  }

  if (!currentUser) {
    return <LoginPage />;
  }

  return (
    <>
      <div className="fixed inset-0 flex h-screen w-screen overflow-hidden overscroll-none bg-slate-50">
        <Sidebar />
        <div className="flex-1 flex flex-col min-w-0 overflow-hidden">
          <Header />
          <main className="flex-1 overflow-y-auto overscroll-none p-6">
            <PageContent />
          </main>
        </div>
      </div>
      <CommandPalette />
    </>
  );
};

export function App() {
  return (
    <AppProvider>
      <AppShell />
      <ToastContainer />
      <UpdateModal />
      <ChangelogModal />
    </AppProvider>
  );
}

export default App;
