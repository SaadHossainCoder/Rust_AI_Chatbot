// use std::clone;

use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

/// Identifies who sent a message in a conversation.
#[derive(Debug, Serialize, Deserialize, Clone, Copy, PartialEq, Eq)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    /// A message written by the user.
    User,
    /// A message written by the assistant.
    Assistant,
}

/// Stores a message's sender, text, and creation time.
#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct Message {
    /// The sender of the message.
    pub role: Role,
    /// The message text.
    pub content: String,
    /// When the message was created.
    pub created_at: DateTime<Utc>,
}

/// Provides methods for creating messages.
impl Message {
    /// Creates a message with the given role and text, timestamped with the current time.
    pub fn new(role: Role, content: impl Into<String>) -> Self {
        Self {
            role,
            content: content.into(),
            created_at: Utc::now(),
        }
    }
}

/// Stores a conversation and its messages.
#[derive(Deserialize, Serialize, Clone)]
pub struct Conversation {
    /// Unique identifier for the conversation.
    pub id: Uuid,
    /// Conversation title, usually based on its first user message.
    pub title: String,
    /// When the conversation was created.
    pub created_at: DateTime<Utc>,
    /// When the conversation was most recently updated.
    pub updated_at: DateTime<Utc>,
    /// Messages in the conversation, in order.
    pub messages: Vec<Message>,
}

/// Provides methods for creating and updating conversations.
impl Conversation {
    /// Creates an empty conversation with a new ID and the default title.
    pub fn new() -> Self {
        let now = Utc::now();

        Self {
            id: Uuid::new_v4(),
            title: "New chat".to_string(),
            created_at: now,
            updated_at: now,
            messages: Vec::new(),
        }
    }

    /// Adds a message and updates the conversation's modification time.
    ///
    /// The first user message is used to create the conversation title.
    pub fn push(&mut self, message: Message) {
        if self.messages.is_empty() && message.role == Role::User {
            self.title = make_title(&message.content);
        }

        self.updated_at = Utc::now();
        self.messages.push(message);
    }
}

/// Creates a single-line title from text, shortening it when it exceeds 40 characters.
fn make_title(text: &str) -> String {
    const MAX_CHARS: usize = 40;
    let one_line = text.split_whitespace().collect::<Vec<_>>().join(" ");

    if one_line.chars().count() <= MAX_CHARS {
        one_line
    } else {
        let short: String = one_line.chars().take(MAX_CHARS).collect();
        format!("{}...", short.trim_end())
    }
}

/// Provides a compact view of a conversation for listing conversations.
#[derive(Debug, Serialize)]
pub struct ConversationSummary {
    /// Unique identifier for the conversation.
    pub id: Uuid,
    /// Conversation title.
    pub title: String,
    /// When the conversation was last updated.
    pub updated_at: DateTime<Utc>,
    /// Number of messages in the conversation.
    pub message_count: usize,
}

/// Converts a conversation into a summary containing its identifying and display information.
impl From<&Conversation> for ConversationSummary {
    /// Creates a summary from a conversation reference.
    fn from(conversation: &Conversation) -> Self {
        Self {
            id: conversation.id,
            title: conversation.title.clone(),
            updated_at: conversation.updated_at,
            message_count: conversation.messages.len(),
        }
    }
}

/// Contains the assistant's reply returned after sending a message.
#[derive(Debug, Serialize)]
pub struct SendMessageResponse {
    /// The assistant's reply text.
   pub reply: Message,
}

#[derive(Debug, Deserialize)]
pub struct SendMessageRequest {
    #[allow(dead_code)]
    pub conversation_id: Option<Uuid>,
    pub content: String,
}


/// Represents an update received while streaming an assistant response.
pub enum StreamUpdate {
    /// A partial piece of the response.
    Delta(String),
    /// Indicates that the response stream has completed.
    Done,
    /// Indicates that an error occurred while streaming.
    Error(String),
}

/// Tests message, title, and conversation behavior.
#[cfg(test)]
mod test {
    use super::*;

    /// Checks that short text is returned unchanged as a title.
    #[test]
    fn short_titles_is_working() {
        assert_eq!(make_title("Hello world"), "Hello world");
    }

    /// Checks that long titles are shortened and end with an ellipsis.
    #[test]
    fn long_title_is_working() {
        let title = make_title(&"a".repeat(100));

        assert_eq!(title.chars().count(), 43);
        assert!(title.ends_with("..."));
    }

    /// Checks that whitespace in a title is collapsed to single spaces.
    #[test]
    fn whitespace_is_collapsed() {
        assert_eq!(make_title("hi\n\n\t there"), "hi there");
    }

    /// Checks that the first user message sets the title and later messages do not replace it.
    #[test]
    fn first_user_message_sets_title() {
        let mut convo = Conversation::new();
        convo.push(Message::new(Role::User, "What is Axum?"));
        convo.push(Message::new(Role::User, "What is Rust?"));

        assert_eq!(convo.title, "What is Axum?");
        assert_eq!(convo.messages.len(), 2);
    }
}
