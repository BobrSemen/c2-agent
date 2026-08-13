mod system_telemetry;
use system_telemetry::SystemTelemetry;

fn main() {
    let systeminfo = SystemTelemetry::collect().to_json();
    println!("{systeminfo}");
}