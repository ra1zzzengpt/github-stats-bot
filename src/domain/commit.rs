#[derive(PartialEq, Default, Debug)]
pub struct Commit {
    repository_name: String,
    sha: String,
    author: String,
    date: String,
    private: bool,
    url: String,
    message: String,
}

impl Commit {
    pub fn new(repository_name: String, sha: String, author: String, date: String, private: bool, url: String, message: String) -> Commit {
        Commit{repository_name, sha, author, date, private, url, message}
    }

    pub fn set_repository_name(&mut self, repository_name: String) {
        self.repository_name = repository_name;
    }

    pub fn set_sha(&mut self, sha: String) {
        self.sha = sha;
    }

    pub fn set_author(&mut self, author: String) {
        self.author = author;
    }

    pub fn set_date(&mut self, date: String) {
        self.date = date;
    }

    pub fn set_private(&mut self, private: bool) {
        self.private = private;
    }

    pub fn set_url(&mut self, url: String) {
        self.url = url;
    }

    pub fn set_message(&mut self, message: String) {
        self.message = message;
    }
}