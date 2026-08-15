use serde::{Deserialize, Serialize};
use serde_json;
use std::process::Command;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct CommandOutput {
    pub execute_command: String,
    pub success: bool,
    pub status_code: Option<i32>,
    pub stdout: Vec<String>,
    pub stderr: Vec<String>,
}

impl CommandOutput {
    pub fn output(cmd: &str) -> Self {
        let (shell, arg) = if cfg!(target_os = "windows") {
            ("cmd", "/C")
        } else {
            ("sh", "-c")
        };

        let output = match Command::new(shell).args([arg, cmd]).output() {
            Ok(out) => Self {
                execute_command: cmd.to_string(),
                success: out.status.success(),
                status_code: out.status.code(),
                stdout: String::from_utf8_lossy(&out.stdout)
                            .lines()
                            .map(|line| line.to_string())
                            .collect(),
                stderr: String::from_utf8_lossy(&out.stderr)
                            .lines()
                            .map(|line| line.to_string())
                            .collect(),
            },

            Err(err) => Self {
                execute_command: cmd.to_string(),
                success: false,
                status_code: None,
                stdout: vec![],
                stderr: vec![err.to_string()],
            },
        };

        output
    }

    pub fn to_json(&self) -> String {
        match serde_json::to_string_pretty(self) {
            Ok(json) => json,
            Err(err) => format!("Ошибка при сериализации: {err}"),
        }
    }
}
