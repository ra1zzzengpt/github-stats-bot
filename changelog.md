# Changelog

## [v0.1.0] - 2026-12-04

Initial release of the Telegram bot for tracking new commits across GitHub repositories (`Only commit fetching`).

### Features

- **Periodic GitHub API polling (`poll_github`)**:
  - Fetches repositories owned by the token holder (`affiliation=owner`, up to 100 repositories).
  - Checks up to 30 latest commits per repository every **5 minutes** (300 seconds).
  - Captures an initial snapshot on startup so notifications are only sent for new commits pushed afterwards.
- **Telegram channel notifications**:
  - Automatically posts a notification to the configured channel (`telegram_channel_id`) when a new commit is detected.
  - Displays the short SHA (7 characters), commit author, and commit date.
  - Handles public and private repositories differently: public commits include the commit message and API URL, while private commit details are hidden and marked as `🔒 [Private commit]`.
- **Telegram bot commands & handlers**:
  - `/start` — greets the user and shows the configured GitHub username (`github_nickname`).
  - `/help` — lists currently available commands (`/start`, `/help`).
  - Replies to unknown commands and unsupported message types with a hint to use `/help`.
  - Logs `chat.id` to stdout on channel posts to help identify the target channel ID during setup.
- **Configuration**:
  - Configured via `config.json` (`telegram_token`, `telegram_channel_id`, `github_nickname`, `github_token`).
- **Build & deployment**:
  - Multi-stage `Dockerfile` (`rust:latest` builder, `debian:trixie-slim` runtime).
  - `compose.yml` setup mounting `./config.json:/bot/config.json`.
  - GitHub Actions CI workflow (`.github/workflows/build.yml`) running `cargo fmt --check`, `cargo clippy -- -D warnings`, and `cargo build` on push.

### Known Limitations

- Commit history is kept in memory only and is not persisted across restarts.
- The `/stats` command is not implemented yet.
