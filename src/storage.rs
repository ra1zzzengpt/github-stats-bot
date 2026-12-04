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

use crate::domain::config::Config;
use crate::domain::error::Error;
use crate::domain::error::ErrorType::{
    CantLoadConfig, CantOpenFile, CantReadFromFile, DeserializeError, WriteError,
};
use std::io::{Read, Write};

pub fn load_config(path: std::path::PathBuf) -> Result<Config, Error> {
    let mut file = std::fs::File::open(&path)
        .map_err(|_| Error::new(CantOpenFile, format!("Can't open file at: {:?}", path)))?;
    let mut buffer = String::new();
    file.read_to_string(&mut buffer).map_err(|_| {
        Error::new(
            CantReadFromFile,
            format!("Can't read from file: {:?}", path),
        )
    })?;
    let config: Config = serde_json::from_str(buffer.as_str())
        .map_err(|_| Error::new(CantLoadConfig, format!("Can't parse json: {:?}", buffer)))?;
    Ok(config)
}

pub fn save_config(config: &Config, path: std::path::PathBuf) -> Result<(), Error> {
    let mut file = std::fs::File::open(&path)
        .map_err(|_| Error::new(CantOpenFile, format!("Can't open file at: {:?}", path)))?;
    file.write_all(
        serde_json::to_string_pretty(config)
            .map_err(|_| Error::new(DeserializeError, "can't deserialize config".to_string()))?
            .as_bytes(),
    )
    .map_err(|_| Error::new(WriteError, "write file error".to_string()))?;
    Ok(())
}
