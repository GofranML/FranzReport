use tauri::State;

use crate::db::AppState;
use crate::models::{
    BudgetAlert, CategoryBudgetAnalysis, MasterSummaryMetrics, RecentActivityResponse,
};
use crate::services::financial;

#[tauri::command]
pub fn get_dashboard_summary(
    state: State<'_, AppState>,
    project_id: Option<String>,
) -> Result<MasterSummaryMetrics, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    financial::get_summary_metrics(&conn, project_id.as_deref())
}

#[tauri::command]
pub fn get_budget_analysis(
    state: State<'_, AppState>,
    project_id: Option<String>,
) -> Result<Vec<CategoryBudgetAnalysis>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    financial::get_category_budget_analysis(&conn, project_id.as_deref())
}

#[tauri::command]
pub fn get_dashboard_alerts(
    state: State<'_, AppState>,
    project_id: Option<String>,
) -> Result<Vec<BudgetAlert>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    financial::get_alerts(&conn, project_id.as_deref())
}

#[tauri::command]
pub fn get_recent_activity(
    state: State<'_, AppState>,
    project_id: Option<String>,
) -> Result<RecentActivityResponse, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    financial::get_recent_activity(&conn, project_id.as_deref())
}
