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

use serde::Deserialize;
#[derive(Deserialize, Debug)]
#[allow(dead_code, unused)]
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
