use thiserror::Error;

#[derive(Error, Debug)]
pub enum CliError {
    #[error("Invalid unlock method. Must be one of: Timed, Vote")]
    InvalidUnlockMethod,
    #[error("No Trezoa CLI config file found.")]
    MissingTrezoaConfig,
}
