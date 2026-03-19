use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Debug)]
pub struct Output {
    pub ordered: Vec<String>,
}
