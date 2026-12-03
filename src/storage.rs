use std::io::{Read, Write};
use crate::domain::config::Config;
use crate::domain::error::Error;
use crate::domain::error::ErrorType::{CantLoadConfig, CantOpenFile, CantReadFromFile, DeserializeError, WriteError};

pub fn load_config(path: std::path::PathBuf) -> Result<Config, Error> {
    let mut file = std::fs::File::open(&path).map_err(|_| Error::new(CantOpenFile, format!("Can't open file at: {:?}", path)))?;
    let mut buffer = String::new();
    file.read_to_string(&mut buffer).map_err(|_| Error::new(CantReadFromFile, format!("Can't read from file: {:?}", path)))?;
    let config : Config = serde_json::from_str(buffer.as_str()).map_err(|_| Error::new(CantLoadConfig, format!("Can't parse json: {:?}", buffer)))?;
    Ok(config)
}

pub fn save_config(config: &Config, path: std::path::PathBuf) -> Result<(), Error> {
    let mut file = std::fs::File::open(&path).map_err(|_| Error::new(CantOpenFile, format!("Can't open file at: {:?}", path)))?;
    file.write_all(
        serde_json::to_string_pretty(config)
            .map_err(|_| Error::new(DeserializeError, "can't deserialize config".to_string())
            )?.as_bytes()
    )
        .map_err(|_| Error::new(WriteError, "write file error".to_string()))?;
    Ok(())
}