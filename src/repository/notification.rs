use std::sync::RwLock;

use lazy_static::lazy_static;

use crate::model::notification::Notification;

lazy_static! {
    static ref NOTIFICATIONS: RwLock<Vec<Notification>> = RwLock::new(vec![]);
}

pub struct NotificationRepository;

impl NotificationRepository {
    pub fn add(notification: Notification) -> Notification {
        if let Ok(mut notifications) = NOTIFICATIONS.write() {
            notifications.push(notification.clone());
        }
        notification
    }

    pub fn list_all_as_string() -> String {
        String::new()
    }
}
