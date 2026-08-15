use serde::{Deserialize, Serialize};
use sysinfo::System;
use serde_json;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct SystemTelemetry {
    pub hostname: String,
    pub os_name: String,
    pub cpu_count: usize,
    pub total_memory_mb: u64,
    pub used_memory_mb: u64,
}

impl SystemTelemetry {
    pub fn collect() -> Self {
        let sys = System::new_all();

        Self {
            hostname: System::host_name()
                .unwrap_or_else(|| "Undefined".to_string()),
            os_name: System::name()
                .unwrap_or_else(|| "Undefined".to_string()),
            cpu_count: sys.cpus().len(),
            total_memory_mb: sys.total_memory() / 1024 / 1024,
            used_memory_mb: sys.used_memory() / 1024 / 1024,
        }
    }

    pub fn to_json(&self) -> String {
        serde_json::to_string_pretty(self)
            .expect("SystemTelemetry содержит только базовые типы и всегда сериализуется")
    }
}
