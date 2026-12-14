//! Error and exit codes. `verify` owns `60`; everything else is a stage name so a scripted caller
//! can tell "the bundle never loaded" from "the frame was rejected".

#[derive(Debug, thiserror::Error)]
pub enum StrikeError {
    #[error("discover: {0}")]
    Discover(String),
    #[error("proto: {0}")]
    Proto(String),
    #[error("sign: {0}")]
    Sign(String),
    #[error("auth: {0}")]
    Auth(String),
    #[error("forge: {0}")]
    Forge(String),
    #[error("verify: failed with exit code {0}")]
    Verify(i32),
    #[error("cancelled: {0}")]
    Cancelled(&'static str),
}

impl StrikeError {
    pub fn exit_code(&self) -> i32 {
        match self {
            Self::Verify(code) => *code,
            Self::Discover(_) => 2,
            Self::Proto(_) => 3,
            Self::Sign(_) => 4,
            Self::Auth(_) => 5,
            Self::Forge(_) => 6,
            Self::Cancelled(_) => 7,
        }
    }
}
