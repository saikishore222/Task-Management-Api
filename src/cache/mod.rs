use std::collections::HashMap;
use std::sync::RwLock;
use uuid::Uuid;

use crate::models::ViewMyTasksResponse;

/// In-memory per-user cache for `GET /tasks/view-my-tasks`.
/// Documented limitation: not shared across processes; use Redis in production.
#[derive(Default)]
pub struct TaskViewCache {
    entries: RwLock<HashMap<Uuid, ViewMyTasksResponse>>,
}

impl TaskViewCache {
    pub fn get(&self, user_id: Uuid) -> Option<ViewMyTasksResponse> {
        self.entries.read().ok()?.get(&user_id).cloned()
    }

    pub fn set(&self, user_id: Uuid, response: ViewMyTasksResponse) {
        if let Ok(mut entries) = self.entries.write() {
            entries.insert(user_id, response);
        }
    }

    pub fn invalidate(&self, user_id: Uuid) {
        if let Ok(mut entries) = self.entries.write() {
            entries.remove(&user_id);
        }
    }
}
