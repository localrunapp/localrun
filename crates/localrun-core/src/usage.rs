use std::sync::Mutex;

use serde::Serialize;
use sysinfo::{Pid, ProcessRefreshKind, ProcessesToUpdate, System};

#[derive(Clone, Copy, Debug, Serialize)]
pub struct Usage {
    /// Percentage of one core. The first reading is zero.
    pub cpu: f32,
    /// Bytes.
    pub memory: u64,
}

/// Keeps the previous reading, which the use of the processor is measured against.
#[derive(Default)]
pub struct Meter {
    system: Mutex<Option<System>>,
}

impl Meter {
    pub fn read(&self, pid: u32) -> Option<Usage> {
        let mut guard = self
            .system
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        if guard.is_none() {
            *guard = System::new().ok();
        }
        let system = guard.as_mut()?;
        let pid = Pid::from_u32(pid);
        system.refresh_processes_specifics(
            ProcessesToUpdate::Some(&[pid]),
            true,
            ProcessRefreshKind::nothing().with_cpu().with_memory(),
        );
        let process = system.process(pid)?;
        Some(Usage {
            cpu: process.cpu_usage(),
            memory: process.memory(),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_the_memory_of_a_process() {
        let meter = Meter::default();
        assert!(meter.read(std::process::id()).unwrap().memory > 0);
        assert!(meter.read(u32::MAX - 1).is_none());
    }
}
