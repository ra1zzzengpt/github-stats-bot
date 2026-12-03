use crate::domain::commit::Commit;
use crate::domain::error::Error;
use crate::domain::error::ErrorType::NetworkError;
use crate::domain::repository::Repository;

fn build_client() -> Result<reqwest::Client, Error> {
    reqwest::Client::builder().timeout(std::time::Duration::from_secs(60)).user_agent("statistic-telegram-bot").build().map_err(|_| Error::new(NetworkError, "can't load client for http request".to_string()))
}

async fn get_json_response(client : &reqwest::Client, url : String, bearer_token : String) -> Result<serde_json::Value, Error> {
    let response = client.get(url).bearer_auth(&bearer_token).timeout(std::time::Duration::from_secs(60)).send().await.map_err(|e| Error::new(NetworkError, format!("Request failed: {e:?}",)))?;
    let status = response.status();
    let body = response.text().await.map_err(|e| Error::new(NetworkError, format!("can't read response body: {e:?}")))?;
    if !status.is_success() {
        return Err(Error::new(NetworkError, format!("Bad response code: {status:?} Body: {body:?}",)))
    }
    Ok(serde_json::from_str(&body).map_err(|e| Error::new(NetworkError, format!("can't parse response body: {e}")))?)
}
pub async fn fetch_repositories(github_token: String) -> Result<Vec<Repository>, Error> {
    let client = build_client()?;
    let json_body = get_json_response(&client,"https://api.github.com/user/repos?per_page=100&affiliation=owner".to_string(),github_token).await?;
    let repositories = json_body.as_array().ok_or_else(|| Error::new(NetworkError, "can't parse repositories".to_string()))?;
    let mut result : Vec<Repository> = Vec::new();
    for repository in repositories.iter().cloned() {
        let repos: Repository = serde_json::from_value(repository).map_err(|e| Error::new(NetworkError, format!("can't deserialize repository: {e}")))?;
        result.push(repos);
    }
    Ok(result)
}

pub async fn fetch_commits(repositories: &Vec<Repository>, github_token: String) -> Result<Vec<Commit>, Error> {
    let client = build_client()?;
    let mut result = Vec::<Commit>::new();
    for repository in repositories.iter() {
        let response = get_json_response(&client,format!("https://api.github.com/repos/{}/commits?per_page=30", repository.name()),github_token.clone()).await?;
        let commits = response.as_array().ok_or_else(|| Error::new(NetworkError, "can't parse repositories".to_string()))?;
        for commit in commits.iter().cloned() {
            let mut c : Commit = Commit::default();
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
    Ok(result)
}