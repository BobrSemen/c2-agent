mod commands;
mod system_telemetry;
use commands::CommandOutput;
use system_telemetry::SystemTelemetry;

fn main() {
    let systeminfo = SystemTelemetry::collect().to_json();
    println!("Данные о системе: {systeminfo}");

    let some_command = CommandOutput::output("ipconfig").to_json();
    println!("Результат выполнения: {some_command}")
}
