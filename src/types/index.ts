export interface Project {
  id: string;
  code: string;
  name: string;
  description?: string | null;
  clientName?: string | null;
  targetBudget: number;
  status: "ACTIVE" | "PLANNED" | "COMPLETED" | "ON_HOLD";
  startDate?: string | null;
  endDate?: string | null;
  createdAt: string;
  updatedAt: string;
  metrics: {
    totalBudget: number;
    realizedExpenses: number;
    cashOutflow: number;
    remainingBudget: number;
    utilizationRate: number;
    availableCashBalance: number;
    poCount: number;
    expenseCount: number;
  };
}

export interface Budget {
  id: string;
  category: string;
  allocatedAmount: number;
  notes?: string | null;
  projectId?: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface PurchaseItem {
  id: string;
  orderId: string;
  productName: string;
  category: string;
  quantity: number;
  unitPrice: number;
  subtotal: number;
  allocatedTotal: number;
  orderTransactionId?: string | null;
  orderDate?: string | null;
  purchaserName?: string | null;
  marketplace?: string | null;
  sellerStoreName?: string | null;
  productUrl?: string | null;
}

export interface Payment {
  id: string;
  paymentNumber: string;
  paymentDate?: string | null;
  amount: number;
  paymentMethod?: string | null;
  referenceNumber?: string | null;
  paidBy?: string | null;
  status: "ACTIVE" | "CANCELLED";
  cancellationDate?: string | null;
  cancellationReason?: string | null;
  notes?: string | null;
  createdAt: string;
  purchaseOrderId?: string | null;
  directExpenseId?: string | null;
  targetLabel?: string | null;
}

export interface DocumentRecord {
  id: string;
  originalName: string;
  storedFilename: string;
  filePath: string;
  fileSize: number;
  mimeType: string;
  createdAt: string;
  orderId?: string | null;
  directExpenseId?: string | null;
  incomeId?: string | null;
  paymentId?: string | null;
}

export interface PurchaseOrder {
  id: string;
  transactionId: string;
  orderDate?: string | null;
  purchaserName?: string | null;
  marketplace?: string | null;
  sellerStoreName?: string | null;
  productSubtotal: number;
  shippingCost: number;
  shippingDiscount: number;
  voucherDiscount: number;
  storeVoucher: number;
  serviceFee: number;
  orderTotal: number;
  paidAmount: number;
  remainingPayment: number;
  paymentStatus: "UNPAID" | "PARTIAL" | "PAID";
  purchaseStatus: "COMPLETED" | "PENDING" | "CANCELLED";
  isDeleted: boolean;
  productUrl?: string | null;
  notes?: string | null;
  projectId?: string | null;
  createdAt: string;
  updatedAt: string;
  items: PurchaseItem[];
  payments: Payment[];
  documents: DocumentRecord[];
}

export interface DirectExpense {
  id: string;
  expenseNumber: string;
  expenseDate: string;
  title: string;
  category: string;
  amount: number;
  paidAmount: number;
  remainingPayment: number;
  paymentStatus: "UNPAID" | "PARTIAL" | "PAID";
  payee?: string | null;
  purchaserName?: string | null;
  isDeleted: boolean;
  notes?: string | null;
  projectId?: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface IncomeRecord {
  id: string;
  incomeId: string;
  date: string;
  contributor: string;
  sourceType: string;
  amount: number;
  paymentMethod: string;
  recipient: string;
  isDeleted: boolean;
  notes?: string | null;
  projectId?: string | null;
  createdAt: string;
  updatedAt: string;
}

export interface SessionUser {
  id: string;
  name: string;
  role: "DEVELOPER" | "FINANCE";
  avatarSeed: string;
  createdAt: string;
  updatedAt: string;
}

export interface AuthStatus {
  hasAccounts: boolean;
  currentUser: SessionUser | null;
}

export interface ActivityLog {
  id: string;
  actionType: string;
  description: string;
  entityType?: string | null;
  entityId?: string | null;
  metadata?: string | null;
  actorId?: string | null;
  actorName?: string | null;
  actorRole?: string | null;
  timestamp: string;
}

export interface MasterSummaryMetrics {
  totalBudget: number;
  totalRealizedExpenses: number;
  totalCashOutflow: number;
  outstandingLiabilities: number;
  remainingBudget: number;
  budgetUtilizationRate: number;
  totalIncome: number;
  availableCashBalance: number;
  totalPurchaseOrders: number;
  totalDirectExpenses: number;
}

export interface CategoryBudgetAnalysis {
  id: string;
  category: string;
  allocatedAmount: number;
  realizedAmount: number;
  remainingAmount: number;
  utilizationRate: number;
  status: "NORMAL" | "ATTENTION" | "CRITICAL" | "OVER_BUDGET";
}

export interface BudgetAlert {
  level: "INFO" | "WARNING" | "CRITICAL" | "DANGER";
  title: string;
  message: string;
}

export interface RecentActivityResponse {
  recentPurchaseOrders: PurchaseOrder[];
  recentDirectExpenses: DirectExpense[];
  recentPayments: Payment[];
  activityLogs: ActivityLog[];
}

export interface ImportSummary {
  projects: number;
  budgets: number;
  purchaseOrders: number;
  purchaseItems: number;
  directExpenses: number;
  payments: number;
  incomes: number;
  documents: number;
  activityLogs: number;
}

export interface DbInfo {
  dbPath: string;
  uploadsDir: string;
  dbSizeBytes: number;
  projectCount: number;
  poCount: number;
  expenseCount: number;
  paymentCount: number;
  incomeCount: number;
  integrityValid: boolean;
  lastSealedAt?: string | null;
  sealHashShort?: string | null;
}

export interface UpdateCheckResult {
  currentVersion: string;
  latestVersion: string;
  hasUpdate: boolean;
  releaseName: string;
  releaseNotes: string;
  releaseUrl: string;
  assetName: string;
  assetSize: number;
  downloadUrl: string;
  publishedAt: string;
}

export type PageId =
  | "dashboard"
  | "projects"
  | "purchases"
  | "catalog"
  | "expenses"
  | "payments"
  | "income"
  | "budget"
  | "documents"
  | "reports"
  | "activity"
  | "profile"
  | "accounts";
