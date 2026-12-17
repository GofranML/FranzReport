use tauri::State;

use crate::db::{get_req_datetime, AppState};
use crate::models::ActivityLog;

#[tauri::command]
pub fn list_activity_logs(
    state: State<'_, AppState>,
    limit: Option<i64>,
) -> Result<Vec<ActivityLog>, String> {
    let conn = state.conn.lock().map_err(|e| e.to_string())?;
    let lim = limit.unwrap_or(100).clamp(1, 500);
    let mut stmt = conn
        .prepare(&format!(
            "SELECT id, actionType, description, entityType, entityId, metadata, actorId, actorName, actorRole, timestamp
             FROM ActivityLog ORDER BY timestamp DESC LIMIT {lim}"
        ))
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |r| {
            Ok(ActivityLog {
                id: r.get(0)?,
                action_type: r.get(1)?,
                description: r.get(2)?,
                entity_type: r.get(3)?,
                entity_id: r.get(4)?,
                metadata: r.get(5)?,
                actor_id: r.get(6)?,
                actor_name: r.get(7)?,
                actor_role: r.get(8)?,
                timestamp: get_req_datetime(r, 9)?,
            })
        })
        .map_err(|e| e.to_string())?;

    Ok(rows.flatten().collect())
}
