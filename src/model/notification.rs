use std::fmt::{Display, Formatter, Result as FmtResult};

use rocket::serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Deserialize, Serialize)]
#[serde(crate = "rocket::serde")]
pub struct Notification {
    pub product_title: String,
    pub product_url: String,
    pub product_type: String,
    pub subscriber_name: String,
    pub status: String,
}

impl Display for Notification {
    fn fmt(&self, f: &mut Formatter<'_>) -> FmtResult {
        write!(
            f,
            "[{}] {} ({}) - {} [{}]",
            self.status, self.product_title, self.product_type, self.product_url, self.subscriber_name
        )
    }
}
