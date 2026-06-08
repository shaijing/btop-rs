use thiserror::Error;

#[derive(Error, Debug)]
pub enum BtopError {
    #[error("Failed to read {file}: {source}")]
    FileRead {
        file: String,
        #[source]
        source: std::io::Error,
    },
    #[error("Failed to parse {field} from {file}: raw='{raw}'")]
    ParseError {
        file: String,
        field: String,
        raw: String,
    },
    #[error("GPU library not found: {0}")]
    GpuLibNotFound(String),
    #[error("Sensor not available: {0}")]
    SensorNotAvailable(String),
    #[error("Process not found: PID {0}")]
    ProcessNotFound(u32),
    #[error("Platform not supported: {0}")]
    UnsupportedPlatform(String),
    #[error("Config file not found: {path}")]
    ConfigNotFound { path: String },
    #[error("Config parse error: {0}")]
    ConfigParse(#[from] toml::de::Error),
    #[error("Config serialize error: {0}")]
    ConfigSerialize(#[from] toml::ser::Error),
    #[error("Terminal error: {0}")]
    Terminal(#[from] std::io::Error),
    #[error("Terminal size too small: {w}x{h} (min: 80x24)")]
    TerminalTooSmall { w: u16, h: u16 },
    #[error("{0}")]
    Other(String),
}

#[derive(Error, Debug)]
pub enum CollectorError {
    #[error("{0}")]
    Btop(#[from] BtopError),
}

pub type CollectorResult<T> = Result<T, CollectorError>;
