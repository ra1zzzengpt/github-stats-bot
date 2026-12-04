/*
 * Copyright (C) 2026 ra1zzzengpt
 *
 * This program is free software; you can redistribute it and/or modify
 * it under the terms of the GNU General Public License as published by
 * the Free Software Foundation; either version 2 of the License, or
 * (at your option) any later version.
 *
 * This program is distributed in the hope that it will be useful,
 * but WITHOUT ANY WARRANTY; without even the implied warranty of
 * MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
 * GNU General Public License for more details.
 *
 * You should have received a copy of the GNU General Public License along
 * with this program; if not, write to the Free Software Foundation, Inc.,
 * 51 Franklin Street, Fifth Floor, Boston, MA 02110-1301 USA.
 */

use serde::{Deserialize, Serialize};
use teloxide::types::ChatId;

#[derive(Serialize, Deserialize, Clone)]
pub struct Config {
    telegram_token: String,
    telegram_channel_id: ChatId,
    github_nickname: String,
    github_token: String,
}

impl Config {
    pub fn new(
        telegram_token: String,
        telegram_channel_id: ChatId,
        github_nickname: String,
        github_token: String,
    ) -> Self {
        Config {
            telegram_token,
            telegram_channel_id,
            github_nickname,
            github_token,
        }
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
