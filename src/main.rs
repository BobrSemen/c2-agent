mod commands;
mod system_telemetry;
mod protocol;
use crate::commands::CommandOutput;
use crate::system_telemetry::SystemTelemetry;
use crate::protocol::{Command, Response};

pub fn handle_command(cmd: Command) -> Response {
    match cmd {
        Command::Ping => Response::Pong,
        Command::GetSystemInfo => {
            let telemetry = system_telemetry::SystemTelemetry::collect();
            Response::SystemInfo(telemetry)
        },
        Command::ExecuteTask { id, cmd, args } => {
            let full_cmd = if args.is_empty() {
                cmd
            } else {
                format!("{} {}", cmd, args.join(" "))
            };
            let output = CommandOutput::output(&full_cmd);
            Response::TaskResult { id, result: output, }
        },
    }
}
fn main() {
    let systeminfo = SystemTelemetry::collect().to_json();
    println!("Данные о системе: {systeminfo}");

    let some_command = CommandOutput::output("ipconfig").to_json();
    println!("Результат выполнения: {some_command}")
}
