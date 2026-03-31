use rocket::http::Status;

use bambangshop_receiver::{Result, compose_error_response, APP_CONFIG};
use crate::model::notification::Notification;
use crate::model::subscriber::SubscriberRequest;

pub struct NotificationService;

impl NotificationService {
    pub fn subscribe(_product_type: String) -> Result<bool> {
        Err(compose_error_response(
            Status::NotImplemented,
            String::from("Subscribe is not implemented yet."),
        ))
    }

    pub fn unsubscribe(_product_type: String) -> Result<bool> {
        Err(compose_error_response(
            Status::NotImplemented,
            String::from("Unsubscribe is not implemented yet."),
        ))
    }

    pub fn receive_notification(_notification: Notification) -> Result<Notification> {
        Err(compose_error_response(
            Status::NotImplemented,
            String::from("Receive notification is not implemented yet."),
        ))
    }

    pub fn list_messages() -> Result<String> {
        let _ = APP_CONFIG.get_instance_name();
        Err(compose_error_response(
            Status::NotImplemented,
            String::from("List messages is not implemented yet."),
        ))
    }

    async fn subscribe_request(_product_type: String, _subscriber: SubscriberRequest) -> bool {
        false
    }

    async fn unsubscribe_request(_product_type: String, _url: String) -> bool {
        false
    }
}
