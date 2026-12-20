use std::env;

/// Holds application settings loaded from environment variables.
#[derive(Debug, Clone)]
pub struct Config {
    /// API key used to authenticate with the Gemini service.
    pub api_key: String,
    /// Name of the AI model to use.
    pub model: String,
    /// Maximum number of tokens requested from the model.
    pub max_tockens: u32,
    /// Instruction text that guides the assistant's responses.
    pub system_prompt: String,
    /// Port on which the application server listens.
    pub port: u16,
    /// Path to the file used to store conversation data.
    pub data_file: String,
}

/// Provides methods for creating application configuration.
impl Config {
    /// Loads configuration from environment variables.
    ///
    /// Uses defaults for optional variables and returns an error if
    /// `GEMINI_API_KEY` is not set.
    pub fn from_env() -> Result<Self, String> {
        let api_key = env::var("GEMINI_API_KEY")
            .map_err(|_| "GEMINI_API_KEY environment variable not set".to_string())?;

        let model = env::var("MODEL").unwrap_or_else(|_| "gemini-3.5-flash-lit".to_string());

        let max_tockens = env::var("MAX_TOKENS")
            .ok()
            .and_then(|v| v.parse::<u32>().ok())
            .unwrap_or(1024);

        let system_prompt = env::var("SYSTEM_PROMPT").unwrap_or_else(|_| {
            "You are a concise, helpful assistant. Answer exactly what the user asks.".to_string()
        });

        let port = env::var("PORT")
            .ok()
            .and_then(|v| v.parse::<u16>().ok())
            .unwrap_or(3000);

        let data_file =
            env::var("DATA_FILE").unwrap_or_else(|_| "data/conversations.json".to_string());

        Ok(Self {
            api_key,
            model,
            max_tockens,
            system_prompt,
            port,
            data_file,
        })
    }
}
