use std :: time :: Duration;

use futures_util :: StreamExt;
use serde::{Deserialize, Serialize};
use tokio::sync::mpsc;

use crate::{
config::Config,
error::AppError,
models::{Message, Role, StreamUpdate},
};

const API_BASE: &str = "https://generativelanguage.googleapis.com/v1beta/models";

const MAX_HISTORY_MESSAGES: usize = 40;

#[derive(Clone)]
pub struct LlmClient {
    http: reqwest::Client,
    config: Config,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct ApiRequest<'a> {
  system_instruction: ApiContent<'a>,
  content: Vec<ApiContent<'a>>,
  generation_config: GnerationConfig,
}

#[derive(Serialize)]
struct ApiContent<'a> {
    #[serde(skip_serializing_if = "Option::is_none")]
    role: Option<&'static str>,
    parts: Vec<ApiPart<'a>>,
}

#[derive(Serialize)]
struct ApiPart<'a> {
    text: &'a str,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct GnerationConfig {
    max_output_tokens: u32,
}

// start on = 54:51 on youtude