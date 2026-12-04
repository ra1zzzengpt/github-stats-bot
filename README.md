# github-stats-bot

A lightweight Telegram bot written in Rust that monitors your GitHub repositories and posts notifications about new commits to a Telegram channel.

## Features

- **Automatic GitHub Polling**: Periodically checks your owned repositories (`affiliation=owner`, up to 100 repositories) and fetches up to 30 recent commits per repository every **5 minutes** (300 seconds).
- **Channel Notifications**: Sends a formatted message to a configured Telegram channel whenever new commits appear after startup.
- **Private Repository Protection**: Hides commit messages and URLs for private repositories (`🔒 [Private commit]`), while showing full commit details (message and URL) for public ones.
- **Channel ID Discovery**: Prints `chat.id` to stdout whenever a post is sent in a channel where the bot is present, making initial setup easier.
- **Docker Ready**: Includes a multi-stage `Dockerfile` and `compose.yml` for quick deployment.

## Notification Format

Public repository commit:

```text
🔔 Fetched new commit: 
 (<short_sha>)
👤 Author: <author>
🕓 Date: <date>
✉️ Message: <commit_message>
🔗 URL: <commit_api_url>
```

Private repository commit:

```text
🔔 Fetched new commit: 
 (<short_sha>)
👤 Author: <author>
🕓 Date: <date>
🔒 [Private commit]
```

## Bot Commands

| Command | Description |
| --- | --- |
| `/start` | Displays a greeting with the configured `github_nickname`. |
| `/help` | Shows the list of available commands. |

Any unknown command or unsupported message type receives a reply suggesting `/help`.

## Configuration

Create a `config.json` file in the working directory (next to the binary, or mounted into `/bot/config.json` in Docker):

```json
{
  "telegram_token": "YOUR_TELEGRAM_BOT_TOKEN",
  "telegram_channel_id": -1001234567890,
  "github_nickname": "your-github-username",
  "github_token": "ghp_your_github_personal_access_token"
}
```

> **Note:** `config.json` is included in `.gitignore` so secrets are not accidentally committed.

### Configuration Fields

| Field | Type | Description |
| --- | --- | --- |
| `telegram_token` | `string` | Bot token obtained from [@BotFather](https://t.me/BotFather). |
| `telegram_channel_id` | `integer` | Target Telegram channel ID (e.g. `-100...`). Make sure the bot is added to the channel as an administrator with permission to post messages. |
| `github_nickname` | `string` | GitHub username displayed in `/start`. |
| `github_token` | `string` | GitHub Personal Access Token used as a Bearer token for the GitHub REST API (grant `repo` scope if you want to track private repositories). |

### Finding Your `telegram_channel_id`

1. Add the bot as an administrator to your Telegram channel.
2. Start the bot with a placeholder `telegram_channel_id`.
3. Post any message in the channel — the bot prints `chat.id` to stdout (`on_channel_post`).
4. Update `telegram_channel_id` in `config.json` and restart the bot.

## Installation & Running

### Option 1: Docker Compose (Recommended)

1. Create `config.json` in the project directory.
2. Start the container using the prebuilt image from GHCR:

```bash
docker compose up -d
```

The provided `compose.yml` uses `ghcr.io/ra1zzzengpt/github-stats-bot:latest` and mounts `./config.json:/bot/config.json`.

### Option 2: Build Docker Image Locally

```bash
docker build -t github-stats-bot .
docker run -d \
  --name github-stats-bot \
  -v "$(pwd)/config.json:/bot/config.json" \
  github-stats-bot
```

### Option 3: Build from Source

Requires a recent Rust toolchain (uses Rust edition `2024`).

```bash
git clone https://github.com/ra1zzzengpt/github-stats-bot.git
cd github-stats-bot
# Create config.json in the project root
cargo build --release
./target/release/github-stats-bot
```

## Project Structure

```text
src/
├── main.rs               # Entry point, Tokio task spawning, Telegram command/update dispatcher
├── github.rs             # GitHub REST API client and 5-minute polling loop
├── storage.rs            # JSON configuration loading and saving
└── domain/
    ├── commit.rs         # Commit model and Telegram message Display formatting
    ├── config.rs         # Config struct
    ├── error.rs          # Custom error types and formatting
    └── repository.rs     # GitHub repository response model
```

## Development & CI

The GitHub Actions workflow (`.github/workflows/build.yml`) runs the following checks on every `push`:

```bash
cargo fmt --check
cargo clippy -- -D warnings
cargo build
```

## Current Limitations (`v0.1.0`)

- Commit history is stored in memory only; restarting the bot resets the baseline snapshot (existing commits will not be re-sent, and commits made while the bot is offline won't be backfilled).
- The `/stats` command is not implemented yet.

## License

This project is licensed under the **GNU General Public License v2.0** — see the [LICENSE](LICENSE) file for details.
