use serde::{Serialize, Deserialize};
use reqwest;


mod config_helpers {
    use std::env::{self, VarError};
    use dotenv::dotenv;


    pub fn grab_env(name: &str) -> Result<String, String> {
        env::var(name).map_err(|e| format!("{name}: {e}"))
    }

}
fn main () {
    dotenv::dotenv().ok();  //runs once before any lookups
    
    let groqapi = config_helpers::grab_env("GROQ_API_KEY").unwrap();



}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LLMCall {
    pub messages: Vec<Chat>,
    pub model: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Chat {
    pub role: String,
    pub content: String,
}

impl Chat {
    /// Builds a chat message with the role "user".
    pub fn new(content: impl Into<String>) -> Self {
        Self {
            role: "user".to_string(),
            content: content.into(),
        }
    }

    /// Overrides the default role.
    pub fn role(mut self, role: impl Into<String>) -> Self {
        self.role = role.into();
        self
    }
}