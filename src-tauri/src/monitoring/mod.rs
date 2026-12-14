//! System monitoring (CPU, RAM) via `sysinfo`.

use std::sync::{Mutex, OnceLock};

use serde::Serialize;
use sysinfo::System;

static SYS: OnceLock<Mutex<System>> = OnceLock::new();

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemStats {
    pub cpu_percent: f32,
    pub mem_used: u64,
    pub mem_total: u64,
    pub cpus: usize,
    pub processes: usize,
}

/// Snapshot CPU + memory usage.
pub fn system_stats() -> SystemStats {
    let sys_mutex = SYS.get_or_init(|| Mutex::new(System::new_all()));
    let mut sys = sys_mutex.lock().unwrap();
    sys.refresh_cpu_usage();
    sys.refresh_memory();
    SystemStats {
        cpu_percent: sys.global_cpu_usage(),
        mem_used: sys.used_memory(),
        mem_total: sys.total_memory(),
        cpus: sys.cpus().len(),
        processes: sys.processes().len(),
    }
}