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

use crate::domain::commit::Commit;
use crate::domain::config::Config;
use crate::domain::error::Error;
use crate::domain::error::ErrorType::NetworkError;
use crate::domain::repository::Repository;
use teloxide::Bot;
use teloxide::prelude::Requester;

fn build_client() -> Result<reqwest::Client, Error> {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(60))
        .user_agent("statistic-telegram-bot")
        .build()
        .map_err(|_| {
            Error::new(
                NetworkError,
                "can't load client for http request".to_string(),
            )
        })
}

async fn get_json_response(
    client: &reqwest::Client,
    url: String,
    bearer_token: String,
) -> Result<serde_json::Value, Error> {
    let response = client
        .get(url)
        .bearer_auth(&bearer_token)
        .timeout(std::time::Duration::from_secs(60))
        .send()
        .await
        .map_err(|e| Error::new(NetworkError, format!("Request failed: {e:?}",)))?;
    let status = response.status();
    let body = response
        .text()
        .await
        .map_err(|e| Error::new(NetworkError, format!("can't read response body: {e:?}")))?;
    if !status.is_success() {
        return Err(Error::new(
            NetworkError,
            format!("Bad response code: {status:?} Body: {body:?}",),
        ));
    }
    serde_json::from_str(&body)
        .map_err(|e| Error::new(NetworkError, format!("can't parse response body: {e}")))
}
async fn fetch_repositories(github_token: String) -> Result<Vec<Repository>, Error> {
    let client = build_client()?;
    let json_body = get_json_response(
        &client,
        "https://api.github.com/user/repos?per_page=100&affiliation=owner".to_string(),
        github_token,
    )
    .await?;
    let repositories = json_body
        .as_array()
        .ok_or_else(|| Error::new(NetworkError, "can't parse repositories".to_string()))?;
    let mut result: Vec<Repository> = Vec::new();
    for repository in repositories.iter().cloned() {
        let repos: Repository = serde_json::from_value(repository)
            .map_err(|e| Error::new(NetworkError, format!("can't deserialize repository: {e}")))?;
        result.push(repos);
    }
    Ok(result)
}

async fn fetch_commits(github_token: String) -> Result<Vec<Commit>, Error> {
    let client = build_client()?;
    let mut result = Vec::<Commit>::new();
    match fetch_repositories(github_token.clone()).await {
        Ok(repositories) => {
            for repository in repositories.iter() {
                let response = get_json_response(
                    &client,
                    format!(
                        "https://api.github.com/repos/{}/commits?per_page=30",
                        repository.name()
                    ),
                    github_token.clone(),
                )
                .await?;
                let commits = response.as_array().ok_or_else(|| {
                    Error::new(NetworkError, "can't parse repositories".to_string())
                })?;
                for commit in commits.iter().cloned() {
                    let mut c: Commit = Commit::default();
                    c.set_sha(commit["sha"].to_string());
                    c.set_author(commit["commit"]["author"]["name"].to_string());
                    c.set_date(commit["commit"]["author"]["date"].to_string());
                    c.set_private(repository.private());
                    if !repository.private() {
                        c.set_message(commit["commit"]["message"].as_str().unwrap().to_string());
                        c.set_url(commit["commit"]["url"].as_str().unwrap().to_string());
                    }
                    result.push(c);
                }
            }
        }
        Err(e) => return Err(e),
    }
    Ok(result)
}

fn pretty_commit_message(commit: &Commit) -> String {
    format!("🔔 Fetched new commit: \n{}", commit)
}

pub async fn poll_github(bot: Bot, config: Config) -> () {
    let mut commits = Vec::<Commit>::new();
    match fetch_commits(config.github_token()).await {
        Ok(c) => {
            commits = c;
        }
        Err(e) => {
            println!("{}", e);
        }
    }
    loop {
        tokio::time::sleep(std::time::Duration::from_secs(300)).await;
        match fetch_commits(config.github_token()).await {
            Ok(new_commits) => {
                let mut need_to_inform = Vec::<&Commit>::new();
                for new_commit in new_commits.iter() {
                    if !commits.contains(new_commit) {
                        need_to_inform.push(new_commit);
                    }
                }
                for inform in need_to_inform {
                    if let Err(e) = bot
                        .send_message(config.telegram_channel_id(), pretty_commit_message(inform))
                        .await
                    {
                        println!("{}", e);
                    }
                }
                commits = new_commits;
            }
            Err(e) => {
                println!("{}", e)
            }
        }
    }
}
