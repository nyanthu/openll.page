use serde::{Deserialize, Serialize};

#[derive(Serialize, Deserialize, Clone)]
pub struct Status {
    pub status: String,
    pub lang: String,
}

#[derive(Deserialize)]
pub struct FilePath {
    pub file: String,
}

#[derive(Deserialize)]
pub struct PagePath {
    pub lang: String,
    pub page: String,
}

#[derive(Deserialize)]
pub struct LangPath {
    pub lang: String,
}
