pub mod storage;
pub mod domain;
pub mod github;

use std::fmt::format;
use teloxide::prelude::*;
use teloxide::types::{InlineKeyboardButton, InlineKeyboardMarkup, InlineQueryResultArticle, InputMessageContent, InputMessageContentText};
use teloxide::utils::command::BotCommands;
use crate::github::{fetch_commits, fetch_repositories};
use crate::storage::load_config;

#[derive(Clone, BotCommands)]
#[command(rename_rule = "lowercase")]
enum Command {
    Start,
    Help,
    Stats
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

    let handler = dptree::entry().branch(
        Update::filter_message().branch(
            dptree::entry().filter_command::<Command>().endpoint(on_command)
        ).branch(
            dptree::endpoint(on_message)
        )
    ).branch(
        Update::filter_callback_query().endpoint(on_callback_query)
    ).branch(
        Update::filter_channel_post().endpoint(on_channel_post)
    );

    Dispatcher::builder(bot,handler)
        .dependencies(dptree::deps![config.telegram_channel_id()])
        .enable_ctrlc_handler()
        .build()
        .dispatch()
        .await;

}

async fn on_message(bot: Bot, message: Message) -> ResponseResult<()> {
    match message.text() {
        Some(text) => {bot.send_message(message.chat.id, format!("Unknown command: {text}. Use /help for check available commands.").as_str()).await?;},
        None => {
            match fetch_repositories("".to_string()).await {
                Ok(repositories) => {
                    for repository in repositories.iter().clone() {
                        println!("{:?}", repository);
                    }
                    match fetch_commits(&repositories,"".to_string()).await {
                        Ok(commits) => {
                            for commit in commits {
                                println!("{:?}", commit);
                            }
                        },
                        Err(e) => {
                            println!("{}", e);
                        }
                    }
                },
                Err(e) => {
                    println!("{}",e)
                }
            }
            bot.send_message(message.chat.id, "Unknown message type. Use /help for check available commands.").await?;
        }
    }
    respond(())
}

async fn on_callback_query(bot: Bot, query: CallbackQuery) -> ResponseResult<()> {
    if let Some(text) = query.data {
        bot.answer_callback_query(query.id).await?;
        bot.send_message(query.from.id, text).await?;
    }
    respond(())
}


async fn on_command(bot: Bot, message: Message, command: Command) -> ResponseResult<()> {
    match command {
        Command::Start => {
            bot.send_message(message.chat.id, "Start!").await?;
        }
        Command::Help => {
            bot.send_message(message.chat.id, "Help!").await?;
        }
        Command::Stats => {
            bot.send_message(message.chat.id, "Stats!").await?;
        }
    }
    respond(())
}

async fn on_channel_post(message: Message) -> ResponseResult<()> {
    println!("{}",message.chat.id);
    respond(())
}