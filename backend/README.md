# Rust AI Chatbot

A fast, lightweight AI chat application built with Rust and Axum. It supports persistent conversations, complete and streaming responses, configurable Gemini models, and a simple REST API.

## Features

- Persistent conversations with JSON file storage
- Standard and server-sent event (SSE) streaming responses
- Google Gemini integration
- Configurable system prompt, model, token limit, port, and storage path
- Conversation CRUD endpoints
- Built-in health check
- CORS and request tracing

## Tech Stack

- [Rust](https://www.rust-lang.org/)
- [Axum](https://github.com/tokio-rs/axum)
- [Tokio](https://tokio.rs/)
- [Reqwest](https://docs.rs/reqwest)
- [Google Gemini API](https://ai.google.dev/)

## Project Structure

```text
ai_chatbot/
└── backend/
    ├── src/
    │   ├── config.rs
    │   ├── error.rs
    │   ├── llm.rs
    │   ├── main.rs
    │   ├── models.rs
    │   ├── routes.rs
    │   └── store.rs
    ├── Cargo.toml
    └── Cargo.lock
```

## Getting Started

### Prerequisites

- Rust and Cargo
- A Google Gemini API key

### Installation

1. Clone the repository:

   ```bash
   git clone <your-repository-url>
   cd ai_chatbot/backend
   ```

2. Create a local environment file:

   ```bash
   cp .env.example .env
   ```

   On Windows PowerShell:

   ```powershell
   Copy-Item .env.example .env
   ```

3. Add your Gemini API key to `.env`:

   ```env
   GEMINI_API_KEY=your_gemini_api_key
   ```

4. Build and run the server:

   ```bash
   cargo run
   ```

The server listens on `http://127.0.0.1:3000` by default.

## Configuration

| Variable | Description | Default |
|---|---|---|
| `GEMINI_API_KEY` | Google Gemini API key | Required |
| `MODEL` | Gemini model name | `gemini-3.5-flash-lite` |
| `MAX_TOKENS` | Maximum generated response tokens | `1024` |
| `SYSTEM_PROMPT` | Instructions for the assistant | Concise, helpful assistant prompt |
| `PORT` | HTTP server port | `3000` |
| `DATA_FILE` | Conversation JSON file path | `data/conversations.json` |

## API

| Method | Endpoint | Description |
|---|---|---|
| `GET` | `/api/v1/health` | Check server health |
| `GET` | `/api/v1/conversations` | List conversations |
| `POST` | `/api/v1/conversations` | Create a conversation |
| `GET` | `/api/v1/conversations/{id}` | Get a conversation |
| `DELETE` | `/api/v1/conversations/{id}` | Delete a conversation |
| `POST` | `/api/v1/conversations/{id}/messages` | Send a message and receive a complete reply |
| `POST` | `/api/v1/conversations/{id}/messages/stream` | Send a message and receive an SSE stream |

Example:

```bash
curl -X POST http://127.0.0.1:3000/api/v1/conversations
curl -X POST http://127.0.0.1:3000/api/v1/conversations/<conversation-id>/messages \
  -H "Content-Type: application/json" \
  -d '{"content":"Explain Rust ownership in simple terms"}'
```

## Security

- Never commit `.env` or real API keys.
- Use a new API key if one has already been shared or committed.
- Restrict API keys and set usage limits in your provider account.

## License

Add a license that matches how you want others to use this project.
