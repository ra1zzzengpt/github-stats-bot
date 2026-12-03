use serde::{Serialize, Deserialize};
use teloxide::types::ChatId;

#[derive(Serialize, Deserialize)]
pub struct Config {
    telegram_token: String,
    telegram_channel_id: ChatId,
    github_nickname: String,
    github_token: String,
}

impl Config {

    pub fn new(telegram_token: String, telegram_channel_id: ChatId, github_nickname : String, github_token : String) -> Self {
        Config{telegram_token, telegram_channel_id, github_nickname, github_token}
    }
    pub fn telegram_token(&self) -> String {
        self.telegram_token.clone()
    }

    pub fn telegram_channel_id(&self) -> ChatId {
        self.telegram_channel_id
    }
    
    pub fn github_nickname(&self) -> String {
        self.github_nickname.clone()
    }
    
    pub fn github_token(&self) -> String {
        self.github_token.clone()
    }
}