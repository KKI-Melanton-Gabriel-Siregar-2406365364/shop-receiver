use rocket::http::Status;
use std::thread;

use bambangshop_receiver::{Result, compose_error_response, APP_CONFIG};
use crate::model::notification::Notification;
use crate::model::subscriber::SubscriberRequest;

pub struct NotificationService;

impl NotificationService {
    pub fn subscribe(product_type: String) -> Result<bool> {
        let subscriber = SubscriberRequest {
            name: APP_CONFIG.get_instance_name().to_string(),
            url: format!("{}/receive", APP_CONFIG.get_instance_root_url()),
        };

        let worker = thread::spawn(move || {
            let runtime = rocket::tokio::runtime::Runtime::new();
            if runtime.is_err() {
                return false;
            }

            runtime
                .unwrap()
                .block_on(Self::subscribe_request(product_type, subscriber))
        });

        match worker.join() {
            Ok(result) => {
                if result {
                    Ok(true)
                } else {
                    Err(compose_error_response(
                        Status::BadGateway,
                        String::from("Failed to subscribe to publisher."),
                    ))
                }
            }
            Err(_) => Err(compose_error_response(
                Status::InternalServerError,
                String::from("Subscription worker thread failed."),
            )),
        }
    }

    pub fn unsubscribe(_product_type: String) -> Result<bool> {
        let subscriber_url = format!("{}/receive", APP_CONFIG.get_instance_root_url());
        let product_type = _product_type;

        let worker = thread::spawn(move || {
            let runtime = rocket::tokio::runtime::Runtime::new();
            if runtime.is_err() {
                return false;
            }

            runtime
                .unwrap()
                .block_on(Self::unsubscribe_request(product_type, subscriber_url))
        });

        match worker.join() {
            Ok(result) => {
                if result {
                    Ok(true)
                } else {
                    Err(compose_error_response(
                        Status::BadGateway,
                        String::from("Failed to unsubscribe from publisher."),
                    ))
                }
            }
            Err(_) => Err(compose_error_response(
                Status::InternalServerError,
                String::from("Unsubscription worker thread failed."),
            )),
        }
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

    async fn subscribe_request(product_type: String, subscriber: SubscriberRequest) -> bool {
        let endpoint = format!(
            "{}/notification/subscribe/{}",
            APP_CONFIG.get_publisher_root_url(),
            product_type.to_uppercase()
        );

        bambangshop_receiver::REQWEST_CLIENT
            .post(endpoint)
            .json(&subscriber)
            .send()
            .await
            .map(|response| response.status().is_success())
            .unwrap_or(false)
    }

    async fn unsubscribe_request(product_type: String, url: String) -> bool {
        let endpoint = format!(
            "{}/notification/unsubscribe/{}",
            APP_CONFIG.get_publisher_root_url(),
            product_type.to_uppercase()
        );

        bambangshop_receiver::REQWEST_CLIENT
            .post(endpoint)
            .query(&[("url", url)])
            .send()
            .await
            .map(|response| response.status().is_success())
            .unwrap_or(false)
    }
}
