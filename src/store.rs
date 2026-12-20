use std::{
    collections::HashMap,
    fmt::Display,
    path::PathBuf,
    sync::Arc,
};

use tokio::sync::{Mutex, RwLock};
use uuid::Uuid;

use crate::{
    error::AppError,
    models::{Conversation, ConversationSummary, Message},
};

#[derive(Clone)]
pub struct Store {
    inner: Arc<RwLock<HashMap<Uuid, Conversation>>>,
    path: PathBuf,
    save_lock: Arc<Mutex<()>>,
}

fn stroge_err(e: impl Display) -> AppError {
    AppError::Stroage(format!("Storage error: {}", e.to_string()))
}

impl Store {
    // read form disk
    pub async fn load(path: impl Into<PathBuf>) -> Self {
        let path = path.into();

        let conversations: Vec<Conversation> = match tokio::fs::read_to_string(&path).await {
            Ok(text) => match serde_json::from_str(&text) {
                Ok(conversations) => conversations,
                Err(err) => {
                    tracing::warn!("Could not parse {}: {err}", path.display());
                    Vec::new()
                }
            },
            Err(err) if err.kind() == std::io::ErrorKind::NotFound => Vec::new(),
            Err(err) => {
                tracing::warn!("Could not read {}: {err}", path.display());
                Vec::new()
            }
        };

        tracing::info!("Loaded {} conversation(s)", conversations.len());

        let map = conversations
            .into_iter()
            .map(|conversation| (conversation.id, conversation))
            .collect();

        Self {
            inner: Arc::new(RwLock::new(map)),
            path,
            save_lock: Arc::new(Mutex::new(())),
        }
    }

    //  wright on disk
    async fn persist(&self) -> Result<(), AppError> {
        let _guard = self.save_lock.lock().await;

        let json = {
            let map = self.inner.read().await;
            let all: Vec<&Conversation> = map.values().collect();
            serde_json::to_string_pretty(&all).map_err(stroge_err)?
        };
        if let Some(parent) = self.path.parent() {
            if !parent.as_os_str().is_empty() {
                tokio::fs::create_dir_all(parent)
                    .await
                    .map_err(stroge_err)?;
            }
        }

        let tmp = self.path.with_extension("json.tmp");
        tokio::fs::write(&tmp, json).await.map_err(stroge_err)?;
        tokio::fs::rename(&tmp, &self.path)
            .await
            .map_err(stroge_err)?;
        Ok(())
    }

    //return the chat list
    pub async fn list(&self) -> Vec<ConversationSummary> {
        let map = self.inner.read().await;

        let mut list: Vec<ConversationSummary> =
            map.values().map(ConversationSummary::from).collect();

        list.sort_by(|a, b| b.updated_at.cmp(&a.updated_at));

        list
    }

    // creat a chat
    pub async fn create(&self) -> Result<Conversation, AppError> {
        let conv = Conversation::new();
        self.inner.write().await.insert(conv.id, conv.clone());
        self.persist().await?;
        Ok(conv)
    }

    // get chat
    pub async fn get(&self, id: Uuid) -> Result<Conversation, AppError> {
        self.inner
            .read()
            .await
            .get(&id)
            .cloned()
            .ok_or(stroge_err("Conversation not found"))
    }

    // delete the chat
    pub async fn delete(&self, id: Uuid) -> Result<(), AppError> {
        let removed = self.inner.write().await.remove(&id);
        if removed.is_none() {
            return Err(AppError::NotFound);
        }

        self.persist().await
    }


    // update the chat
    pub async fn add_message(&self, id: Uuid,  message: Message,) -> Result<Conversation, AppError> {
        let updated = {
          let mut map = self.inner.write().await;
          let convo = map.get_mut(&id).ok_or(AppError::NotFound)?;
          convo.push(message);
          convo.clone()
        };
        self.persist().await?;
        Ok(updated)
    }

    pub async fn pop_last_message(&self, id: Uuid) -> Result<(), AppError> {
        {
            let mut map = self.inner.write().await;
            let convo = map.get_mut(&id).ok_or(AppError::NotFound)?;
            convo.messages.pop();
        }
    
        self.persist().await
    }


}
