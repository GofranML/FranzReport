use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Project {
    pub id: String,
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub client_name: Option<String>,
    pub target_budget: i64,
    pub status: String,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectMetrics {
    pub total_budget: i64,
    pub realized_expenses: i64,
    pub cash_outflow: i64,
    pub remaining_budget: i64,
    pub utilization_rate: f64,
    pub available_cash_balance: i64,
    pub po_count: i64,
    pub expense_count: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectWithMetrics {
    #[serde(flatten)]
    pub project: Project,
    pub metrics: ProjectMetrics,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ProjectInput {
    pub code: String,
    pub name: String,
    pub description: Option<String>,
    pub client_name: Option<String>,
    pub target_budget: i64,
    pub status: Option<String>,
    pub start_date: Option<String>,
    pub end_date: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Budget {
    pub id: String,
    pub category: String,
    pub allocated_amount: i64,
    pub notes: Option<String>,
    pub project_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BudgetInput {
    pub category: String,
    pub allocated_amount: i64,
    pub notes: Option<String>,
    pub project_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseItem {
    pub id: String,
    pub order_id: String,
    pub product_name: String,
    pub category: String,
    pub quantity: i64,
    pub unit_price: i64,
    pub subtotal: i64,
    pub allocated_total: i64,
    pub order_transaction_id: Option<String>,
    pub order_date: Option<String>,
    pub purchaser_name: Option<String>,
    pub marketplace: Option<String>,
    pub seller_store_name: Option<String>,
    pub product_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseOrder {
    pub id: String,
    pub transaction_id: String,
    pub order_date: Option<String>,
    pub purchaser_name: Option<String>,
    pub marketplace: Option<String>,
    pub seller_store_name: Option<String>,
    pub product_subtotal: i64,
    pub shipping_cost: i64,
    pub shipping_discount: i64,
    pub voucher_discount: i64,
    pub store_voucher: i64,
    pub service_fee: i64,
    pub order_total: i64,
    pub paid_amount: i64,
    pub remaining_payment: i64,
    pub payment_status: String,
    pub purchase_status: String,
    pub is_deleted: bool,
    pub product_url: Option<String>,
    pub notes: Option<String>,
    pub project_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub items: Vec<PurchaseItem>,
    pub payments: Vec<Payment>,
    pub documents: Vec<Document>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseItemInput {
    pub product_name: String,
    pub category: String,
    pub quantity: i64,
    pub unit_price: i64,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct PurchaseInput {
    pub transaction_id: String,
    pub order_date: Option<String>,
    pub purchaser_name: Option<String>,
    pub marketplace: Option<String>,
    pub seller_store_name: Option<String>,
    pub shipping_cost: i64,
    pub shipping_discount: i64,
    pub voucher_discount: i64,
    pub store_voucher: i64,
    pub service_fee: i64,
    pub purchase_status: Option<String>,
    pub product_url: Option<String>,
    pub notes: Option<String>,
    pub project_id: Option<String>,
    pub items: Vec<PurchaseItemInput>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DirectExpense {
    pub id: String,
    pub expense_number: String,
    pub expense_date: String,
    pub title: String,
    pub category: String,
    pub amount: i64,
    pub paid_amount: i64,
    pub remaining_payment: i64,
    pub payment_status: String,
    pub payee: Option<String>,
    pub purchaser_name: Option<String>,
    pub is_deleted: bool,
    pub notes: Option<String>,
    pub project_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
    pub payments: Vec<Payment>,
    pub documents: Vec<Document>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExpenseInput {
    pub expense_number: String,
    pub expense_date: Option<String>,
    pub title: String,
    pub category: String,
    pub amount: i64,
    pub payee: Option<String>,
    pub purchaser_name: Option<String>,
    pub notes: Option<String>,
    pub project_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Payment {
    pub id: String,
    pub payment_number: String,
    pub payment_date: Option<String>,
    pub amount: i64,
    pub payment_method: Option<String>,
    pub reference_number: Option<String>,
    pub paid_by: Option<String>,
    pub status: String,
    pub cancellation_date: Option<String>,
    pub cancellation_reason: Option<String>,
    pub notes: Option<String>,
    pub created_at: String,
    pub purchase_order_id: Option<String>,
    pub direct_expense_id: Option<String>,
    pub target_label: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecordPaymentInput {
    pub payment_number: String,
    pub amount: i64,
    pub payment_date: Option<String>,
    pub payment_method: Option<String>,
    pub reference_number: Option<String>,
    pub paid_by: Option<String>,
    pub notes: Option<String>,
    pub purchase_order_id: Option<String>,
    pub direct_expense_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Income {
    pub id: String,
    pub income_id: String,
    pub date: String,
    pub contributor: String,
    pub source_type: String,
    pub amount: i64,
    pub payment_method: String,
    pub recipient: String,
    pub is_deleted: bool,
    pub notes: Option<String>,
    pub project_id: Option<String>,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct IncomeInput {
    pub income_id: String,
    pub date: Option<String>,
    pub contributor: String,
    pub source_type: String,
    pub amount: i64,
    pub payment_method: String,
    pub recipient: String,
    pub notes: Option<String>,
    pub project_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Document {
    pub id: String,
    pub original_name: String,
    pub stored_filename: String,
    pub file_path: String,
    pub file_size: i64,
    pub mime_type: String,
    pub created_at: String,
    pub order_id: Option<String>,
    pub direct_expense_id: Option<String>,
    pub income_id: Option<String>,
    pub payment_id: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SessionUser {
    pub id: String,
    pub name: String,
    pub role: String,
    pub avatar_seed: String,
    pub created_at: String,
    pub updated_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AuthStatus {
    pub has_accounts: bool,
    pub current_user: Option<SessionUser>,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateAccountInput {
    pub name: String,
    pub pin: String,
}

#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ChangePinInput {
    pub current_pin: String,
    pub new_pin: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ActivityLog {
    pub id: String,
    pub action_type: String,
    pub description: String,
    pub entity_type: Option<String>,
    pub entity_id: Option<String>,
    pub metadata: Option<String>,
    pub actor_id: Option<String>,
    pub actor_name: Option<String>,
    pub actor_role: Option<String>,
    pub timestamp: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MasterSummaryMetrics {
    pub total_budget: i64,
    pub total_realized_expenses: i64,
    pub total_cash_outflow: i64,
    pub outstanding_liabilities: i64,
    pub remaining_budget: i64,
    pub budget_utilization_rate: f64,
    pub total_income: i64,
    pub available_cash_balance: i64,
    pub total_purchase_orders: i64,
    pub total_direct_expenses: i64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CategoryBudgetAnalysis {
    pub id: String,
    pub category: String,
    pub allocated_amount: i64,
    pub realized_amount: i64,
    pub remaining_amount: i64,
    pub utilization_rate: f64,
    pub status: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BudgetAlert {
    pub level: String,
    pub title: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct RecentActivityResponse {
    pub recent_purchase_orders: Vec<PurchaseOrder>,
    pub recent_direct_expenses: Vec<DirectExpense>,
    pub recent_payments: Vec<Payment>,
    pub activity_logs: Vec<ActivityLog>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportSummary {
    pub projects: usize,
    pub budgets: usize,
    pub purchase_orders: usize,
    pub purchase_items: usize,
    pub direct_expenses: usize,
    pub payments: usize,
    pub incomes: usize,
    pub documents: usize,
    pub activity_logs: usize,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DbInfo {
    pub db_path: String,
    pub uploads_dir: String,
    pub db_size_bytes: u64,
    pub project_count: i64,
    pub po_count: i64,
    pub expense_count: i64,
    pub payment_count: i64,
    pub income_count: i64,
    pub integrity_valid: bool,
    pub last_sealed_at: Option<String>,
    pub seal_hash_short: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateCheckResult {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub release_name: String,
    pub release_notes: String,
    pub release_url: String,
    pub asset_name: String,
    pub asset_size: u64,
    pub download_url: String,
    pub published_at: String,
}
