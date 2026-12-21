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
    pub fn new(
        repository_name: String,
        sha: String,
        author: String,
        date: String,
        private: bool,
        url: String,
        message: String,
    ) -> Commit {
        Commit {
            repository_name,
            sha,
            author,
            date,
            private,
            url,
            message,
        }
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

impl std::fmt::Display for Commit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let short_sha = self.sha.get(1..7).unwrap_or(&self.sha);
        let badge = if self.private { "🔒" } else { "🌐" };

        writeln!(f, "{badge} {} ({short_sha})", self.repository_name)?;
        writeln!(f, "────────────────────────")?;
        writeln!(f, "👤 {}", self.author)?;
        writeln!(f, "🕓 {}", self.date)?;

        if self.private {
            write!(f, "\nPrivate commit")
        } else {
            write!(f, "\n💬 {}\n🔗 {}", self.message, self.url)
        }
    }
}