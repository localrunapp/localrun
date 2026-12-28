use localrun_core::{data_file, write_private};
use serde::{Deserialize, Serialize};

const FILE: &str = "mcp.json";
const TOKEN_BYTES: usize = 24;

/// Whether agents can connect, and the token that they need.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Access {
    pub enabled: bool,
    pub token: String,
}

impl Access {
    /// What was saved, or a new token with the access closed.
    pub fn load() -> Result<Self, String> {
        let saved = data_file(FILE)
            .and_then(|path| std::fs::read(path).ok())
            .and_then(|text| serde_json::from_slice(&text).ok());
        match saved {
            Some(access) => Ok(access),
            None => Ok(Self {
                enabled: false,
                token: new_token()?,
            }),
        }
    }

    pub fn save(&self) -> Result<(), String> {
        let path = data_file(FILE).ok_or("There is no folder for the data of LocalRun")?;
        let text = serde_json::to_vec_pretty(self).map_err(|error| error.to_string())?;
        write_private(&path, &text).map_err(|error| error.to_string())
    }

    /// The agents that were connected need the new token.
    pub fn renew(&mut self) -> Result<(), String> {
        self.token = new_token()?;
        Ok(())
    }
}

fn new_token() -> Result<String, String> {
    let mut bytes = [0; TOKEN_BYTES];
    getrandom::fill(&mut bytes).map_err(|error| error.to_string())?;
    Ok(bytes.iter().map(|byte| format!("{byte:02x}")).collect())
}
