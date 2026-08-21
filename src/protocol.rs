use serde::{Deserialize, Serialize};
use crate::commands::CommandOutput;
use crate::system_telemetry::SystemTelemetry;

#[derive(Deserialize, Serialize, Debug, Clone)]
#[serde(tag = "type", content = "payload")]
pub enum Command {
    Ping,
    GetSystemInfo,
    ExecuteTask {
        id: u64,
        cmd: String,
        #[serde(default)]
        args: Vec<String>,
    },
}

#[derive(Deserialize, Serialize, Debug)]
#[serde(tag = "type", content = "payload")]
pub enum Response {
    Pong,
    SystemInfo(SystemTelemetry),
    TaskResult {
        id: u64,
        result: CommandOutput,
    },
    Error {
        message: String,
    },
}
