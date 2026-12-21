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

pub mod domain;
pub mod github;
pub mod storage;

use crate::domain::config::Config;
use crate::github::poll_github;
use crate::storage::load_config;
use teloxide::prelude::*;

#[tokio::main]
async fn main() {
    let config = match load_config(std::path::PathBuf::from("config.json")) {
        Ok(config) => config,
        Err(e) => {
            println!("{}", e);
            std::process::exit(1);
        }
    };
    let bot = Bot::new(config.telegram_token());
    let poll_bot = bot.clone();
    let poll_config = config.clone();
    let worker = tokio::spawn(async move {
        poll_github(poll_bot, poll_config).await;
    });

    let handler = dptree::entry()
        .branch(
            Update::filter_message().endpoint(on_message)
        );

    Dispatcher::builder(bot, handler)
        .dependencies(dptree::deps![config])
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;

    let _ = worker.await;
}

async fn on_message(bot: Bot, message: Message, config: Config) -> ResponseResult<()> {
    bot.send_message(message.chat.id, format!(
        "Hi, I'm a bot for spamming commits {}.\n\n \
        I'm used by the developer {}, and all setup is done by directly editing the project configuration.\n\n \
        The bot can't run commands.",
        bot.get_my_name().await?.name,
        config.github_nickname())).await?;
    respond(())
}