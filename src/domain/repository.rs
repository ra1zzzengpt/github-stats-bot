use serde::Deserialize;
#[derive(Deserialize, Debug)]
pub struct Repository {
    //#[serde(rename = "html_url")]
    html_url: String,
    //#[serde(rename = "full_name")]
    full_name: String,
    private: bool,
    description: Option<String>,
    language: Option<String>,
}

impl Repository {
    pub fn name(&self) -> &str {
        &self.full_name
    }

    pub fn private(&self) -> bool {
        self.private
    }
}
