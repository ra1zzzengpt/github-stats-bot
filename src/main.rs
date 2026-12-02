use teloxide::prelude::*;

#[tokio::main]
async fn main() {
    let bot = Bot::new("");

    let handler = Update::filter_message().endpoint(on_message);

    Dispatcher::builder(bot,handler).enable_ctrlc_handler().build().dispatch().await;
}

async fn on_message(bot: Bot, message: Message) -> ResponseResult<()> {
    if let Some(text) = message.text() {
        if text == "/start" {
            bot.send_message(message.chat.id, "Hello!").await?;
        } else {
            bot.send_message(message.chat.id, text).await?;
        }
    }
    respond(())
}
