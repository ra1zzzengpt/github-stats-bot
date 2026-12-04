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
use teloxide::utils::command::BotCommands;

#[derive(Clone, BotCommands)]
#[command(rename_rule = "lowercase")]
enum Command {
    Start,
    Help,
    //Stats
}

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
            Update::filter_message()
                .branch(
                    dptree::entry()
                        .filter_command::<Command>()
                        .endpoint(on_command),
                )
                .branch(dptree::endpoint(on_message)),
        )
        .branch(Update::filter_channel_post().endpoint(on_channel_post));

    Dispatcher::builder(bot, handler)
        .dependencies(dptree::deps![config])
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;

    let _ = worker.await;
}

async fn on_message(bot: Bot, message: Message) -> ResponseResult<()> {
    match message.text() {
        Some(text) => {
            bot.send_message(
                message.chat.id,
                format!("Unknown command: {text}. Use /help for check available commands.")
                    .as_str(),
            )
            .await?;
        }
        None => {
            bot.send_message(
                message.chat.id,
                "Unknown message type. Use /help for check available commands.",
            )
            .await?;
        }
    }
    respond(())
}

// async fn on_callback_query(bot: Bot, query: CallbackQuery) -> ResponseResult<()> {
//     if let Some(text) = query.data {
//         bot.answer_callback_query(query.id).await?;
//         bot.send_message(query.from.id, text).await?;
//     }
//     respond(())
// }

async fn on_command(
    bot: Bot,
    message: Message,
    command: Command,
    config: Config,
) -> ResponseResult<()> {
    match command {
        Command::Start => {
            bot.send_message(
                message.chat.id,
                format!(
                    "Hello, i'm commit fetcher for user {}. Now i can't do something more",
                    config.github_nickname()
                ),
            )
            .await?;
        }
        Command::Help => {
            bot.send_message(message.chat.id, "Now you can use only /start and /help.")
                .await?;
        }
    }
    respond(())
}

async fn on_channel_post(message: Message) -> ResponseResult<()> {
    println!("{}", message.chat.id);
    respond(())
}
