import { invoke } from "@tauri-apps/api/core";
import { open, save } from "@tauri-apps/plugin-dialog";
import { openPath, openUrl } from "@tauri-apps/plugin-opener";
import type {
  ActivityLog,
  AuthStatus,
  Budget,
  BudgetAlert,
  CategoryBudgetAnalysis,
  DbInfo,
  DirectExpense,
  DocumentRecord,
  ImportSummary,
  IncomeRecord,
  MasterSummaryMetrics,
  Payment,
  Project,
  PurchaseItem,
  PurchaseOrder,
  RecentActivityResponse,
  SessionUser,
  UpdateCheckResult,
} from "../types";

export const api = {
  // Dashboard
  getDashboardSummary: (projectId?: string | null) =>
    invoke<MasterSummaryMetrics>("get_dashboard_summary", { projectId: projectId ?? null }),
  getBudgetAnalysis: (projectId?: string | null) =>
    invoke<CategoryBudgetAnalysis[]>("get_budget_analysis", { projectId: projectId ?? null }),
  getDashboardAlerts: (projectId?: string | null) =>
    invoke<BudgetAlert[]>("get_dashboard_alerts", { projectId: projectId ?? null }),
  getRecentActivity: (projectId?: string | null) =>
    invoke<RecentActivityResponse>("get_recent_activity", { projectId: projectId ?? null }),

  // Projects
  listProjects: () => invoke<Project[]>("list_projects"),
  createProject: (input: {
    code: string;
    name: string;
    description?: string | null;
    clientName?: string | null;
    targetBudget: number;
    status?: string;
    startDate?: string | null;
    endDate?: string | null;
  }) => invoke<Project>("create_project", { input }),
  updateProject: (
    id: string,
    input: {
      code: string;
      name: string;
      description?: string | null;
      clientName?: string | null;
      targetBudget: number;
      status?: string;
      startDate?: string | null;
      endDate?: string | null;
    }
  ) => invoke<Project>("update_project", { id, input }),
  deleteProject: (id: string) => invoke<void>("delete_project", { id }),

  // Budgets
  listBudgets: (projectId?: string | null) =>
    invoke<Budget[]>("list_budgets", { projectId: projectId ?? null }),
  createBudget: (input: {
    category: string;
    allocatedAmount: number;
    notes?: string | null;
    projectId?: string | null;
  }) => invoke<Budget>("create_budget", { input }),
  updateBudget: (
    id: string,
    input: {
      category: string;
      allocatedAmount: number;
      notes?: string | null;
      projectId?: string | null;
    }
  ) => invoke<Budget>("update_budget", { id, input }),
  deleteBudget: (id: string) => invoke<void>("delete_budget", { id }),

  // Purchases
  listPurchases: (params?: {
    projectId?: string | null;
    search?: string;
    paymentStatus?: string;
    purchaseStatus?: string;
  }) =>
    invoke<PurchaseOrder[]>("list_purchases", {
      projectId: params?.projectId ?? null,
      search: params?.search ?? null,
      paymentStatus: params?.paymentStatus ?? null,
      purchaseStatus: params?.purchaseStatus ?? null,
    }),
  previewAllocation: (params: {
    items: { productName: string; category: string; quantity: number; unitPrice: number }[];
    shippingCost: number;
    shippingDiscount: number;
    voucherDiscount: number;
    storeVoucher: number;
    serviceFee: number;
  }) => invoke<[number, number, number[]]>("preview_allocation", params),
  createPurchase: (input: {
    transactionId: string;
    orderDate?: string | null;
    purchaserName?: string | null;
    marketplace?: string | null;
    sellerStoreName?: string | null;
    shippingCost: number;
    shippingDiscount: number;
    voucherDiscount: number;
    storeVoucher: number;
    serviceFee: number;
    purchaseStatus?: string;
    productUrl?: string | null;
    notes?: string | null;
    projectId?: string | null;
    items: { productName: string; category: string; quantity: number; unitPrice: number }[];
  }) => invoke<PurchaseOrder>("create_purchase", { input }),
  deletePurchase: (id: string) => invoke<void>("delete_purchase", { id }),
  listPurchaseItems: (projectId?: string | null) =>
    invoke<PurchaseItem[]>("list_purchase_items", { projectId: projectId ?? null }),

  // Direct Expenses
  listExpenses: (projectId?: string | null) =>
    invoke<DirectExpense[]>("list_expenses", { projectId: projectId ?? null }),
  createExpense: (input: {
    expenseNumber: string;
    expenseDate?: string | null;
    title: string;
    category: string;
    amount: number;
    payee?: string | null;
    purchaserName?: string | null;
    notes?: string | null;
    projectId?: string | null;
  }) => invoke<DirectExpense>("create_expense", { input }),
  deleteExpense: (id: string) => invoke<void>("delete_expense", { id }),

  // Payments
  listPayments: (projectId?: string | null, status?: string | null) =>
    invoke<Payment[]>("list_payments", {
      projectId: projectId ?? null,
      status: status ?? null,
    }),
  recordPayment: (input: {
    paymentNumber: string;
    amount: number;
    paymentDate?: string | null;
    paymentMethod?: string | null;
    referenceNumber?: string | null;
    paidBy?: string | null;
    notes?: string | null;
    purchaseOrderId?: string | null;
    directExpenseId?: string | null;
  }) => invoke<Payment>("record_payment", { input }),
  cancelPayment: (id: string, reason: string) =>
    invoke<void>("cancel_payment", { id, reason }),

  // Incomes
  listIncomes: (projectId?: string | null) =>
    invoke<IncomeRecord[]>("list_incomes", { projectId: projectId ?? null }),
  createIncome: (input: {
    incomeId: string;
    date?: string | null;
    contributor: string;
    sourceType: string;
    amount: number;
    paymentMethod: string;
    recipient: string;
    notes?: string | null;
    projectId?: string | null;
  }) => invoke<IncomeRecord>("create_income", { input }),
  deleteIncome: (id: string) => invoke<void>("delete_income", { id }),

  // Documents
  listDocuments: () => invoke<DocumentRecord[]>("list_documents"),
  attachDocument: (params: {
    sourcePath: string;
    orderId?: string | null;
    directExpenseId?: string | null;
    incomeId?: string | null;
    paymentId?: string | null;
  }) => invoke<DocumentRecord>("attach_document", params),
  readDocumentBase64: (filePath: string) =>
    invoke<string>("read_document_base64", { filePath }),
  deleteDocument: (id: string) => invoke<void>("delete_document", { id }),

  // Auth & Accounts
  getAuthStatus: () => invoke<AuthStatus>("get_auth_status"),
  registerFirstDeveloper: (input: { name: string; pin: string }) =>
    invoke<SessionUser>("register_first_developer", { input }),
  loginWithPin: (pin: string) => invoke<SessionUser>("login_with_pin", { pin }),
  logout: () => invoke<void>("logout"),
  changeMyPin: (input: { currentPin: string; newPin: string }) =>
    invoke<void>("change_my_pin", { input }),
  listAccounts: () => invoke<SessionUser[]>("list_accounts"),
  createFinanceAccount: (input: { name: string; pin: string }) =>
    invoke<SessionUser>("create_finance_account", { input }),
  deleteAccount: (id: string) => invoke<void>("delete_account", { id }),

  // Reports & DB
  exportExcelReport: (projectId: string | null, outputPath: string) =>
    invoke<string>("export_excel_report", { projectId, outputPath }),
  exportPdfReport: (projectId: string | null, outputPath: string) =>
    invoke<string>("export_pdf_report", { projectId, outputPath }),
  exportCsvReport: (entity: string, projectId: string | null, outputPath: string) =>
    invoke<number>("export_csv_report", { entity, projectId, outputPath }),
  importLegacyDatabase: (sourcePath: string) =>
    invoke<ImportSummary>("import_legacy_database", { sourcePath }),
  restoreSignedDatabase: (sourcePath: string) =>
    invoke<ImportSummary>("restore_signed_database", { sourcePath }),
  backupDatabase: (outputPath: string) =>
    invoke<string>("backup_database", { outputPath }),
  getDbInfo: () => invoke<DbInfo>("get_db_info"),
  listActivityLogs: (limit?: number) =>
    invoke<ActivityLog[]>("list_activity_logs", { limit: limit ?? 100 }),

  // Auto-Updater
  checkForUpdate: () => invoke<UpdateCheckResult>("check_for_update"),
  installUpdate: (params: {
    downloadUrl: string;
    assetName: string;
    latestVersion: string;
  }) => invoke<string>("install_update", params),

  // Native Dialogs & Opener
  pickFile: (filters?: { name: string; extensions: string[] }[]) =>
    open({ multiple: false, filters }),
  saveFile: (defaultPath: string, filters?: { name: string; extensions: string[] }[]) =>
    save({ defaultPath, filters }),
  openExternalPath: (path: string) => openPath(path),
  openExternalUrl: (url: string) => openUrl(url),
};
