use rocket::response::status::Created;
use rocket::serde::json::Json;

use bambangshop_receiver::Result;
use crate::model::notification::Notification;
use crate::service::notification::NotificationService;

#[get("/subscribe/<product_type>")]
pub fn subscribe(product_type: String) -> Result<Created<Json<bool>>> {
    NotificationService::subscribe(product_type)
        .map(|result| Created::new("/").body(Json::from(result)))
}

#[get("/unsubscribe/<product_type>")]
pub fn unsubscribe(product_type: String) -> Result<Json<bool>> {
    NotificationService::unsubscribe(product_type).map(Json::from)
}

#[post("/receive", data = "<notification>")]
pub fn receive(notification: Json<Notification>) -> Result<Created<Json<Notification>>> {
    NotificationService::receive_notification(notification.into_inner())
        .map(|saved| Created::new("/").body(Json::from(saved)))
}

#[get("/")]
pub fn list() -> Result<String> {
    NotificationService::list_messages()
}
