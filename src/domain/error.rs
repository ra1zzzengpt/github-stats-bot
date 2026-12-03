
#[derive(Debug)]
pub enum ErrorType {
    CantLoadConfig,
    CantReadFromFile,
    CantOpenFile,
    DeserializeError,
    WriteError,
    NetworkError,
}

pub struct Error {
    pub error_type: ErrorType,
    pub message: String,
}

impl std::fmt::Display for Error {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(f, "{:?}: {}", self.error_type, self.message)
    }
}

impl Error {
    pub fn new(error_type: ErrorType, message: String) -> Self {
        Self { error_type, message }
    }
}