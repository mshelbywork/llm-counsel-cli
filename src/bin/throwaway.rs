use reqwest::blocking::Client;
use serde::{Deserialize, Serialize};
use std::error::Error;

const GROQ_URL: &str = "https://api.groq.com/openai/v1/chat/completions";

mod config_helpers {
    use std::env;

    // ?Result should return an Error not a string
    pub fn grab_env(name: &str) -> Result<String, String> {
        env::var(name).map_err(|e| format!("{name}: {e}"))
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    dotenv::dotenv().ok(); // runs once before any lookups

    let api_key = config_helpers::grab_env("GROQ_API_KEY")?;
    let client = Client::new();

    let call = LLMCall {
        messages: vec![Chat::new("Explain the importance of fast language models")],
        model: "openai/gpt-oss-120b".to_string(),
    };

    let response = call.send(&client, &api_key)?;
    let choice = response.choices.first().ok_or("Groq returned no choices")?;
    println!("{}", choice.message.content);

    Ok(())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LLMCall {
    pub messages: Vec<Chat>,
    pub model: String,
}

impl LLMCall {
    /// Sends the request to Groq and parses the reply.
    pub fn send(&self, client: &Client, api_key: &str) -> Result<LLMResponse, Box<dyn Error>> {
        let response = client
            .post(GROQ_URL)
            .bearer_auth(api_key)
            .json(self)
            .send()?;

        let status = response.status();
        if !status.is_success() {
            // Groq explains what went wrong in the body, so keep it.
            return Err(format!("Groq returned {status}: {}", response.text()?).into());
        }

        Ok(response.json()?)
    }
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

#[derive(Debug, Clone, Deserialize)]
pub struct LLMResponse {
    pub id: String,
    pub model: String,
    pub choices: Vec<Choice>,
    pub usage: Option<Usage>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Choice {
    pub index: u32,
    pub message: Chat,
    pub finish_reason: Option<String>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Usage {
    pub prompt_tokens: u32,
    pub completion_tokens: u32,
    pub total_tokens: u32,
}