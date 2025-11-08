use std::sync::Arc;

use sysinfo::System;
use tokio::sync::Mutex;

#[derive(Debug, Clone, Default)]
pub struct TelemetrySnapshot {
    pub cpu_usage: f32,
    pub memory_used_kib: u64,
    pub memory_total_kib: u64,
}

#[derive(Clone)]
pub struct TelemetryCollector {
    system: Arc<Mutex<System>>,
}

impl Default for TelemetryCollector {
    fn default() -> Self {
        let mut system = System::new_all();
        system.refresh_all();
        Self {
            system: Arc::new(Mutex::new(system)),
        }
    }
}

impl TelemetryCollector {
    pub async fn snapshot(&self) -> TelemetrySnapshot {
        let mut system = self.system.lock().await;
        system.refresh_cpu();
        system.refresh_memory();

        TelemetrySnapshot {
            cpu_usage: system.global_cpu_info().cpu_usage(),
            memory_used_kib: system.used_memory(),
            memory_total_kib: system.total_memory(),
        }
    }
}
