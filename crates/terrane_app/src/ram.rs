//! The app's own memory use, read from the OS: the resident memory of this process, and the machine's total RAM.
//! sysinfo reads both on Windows, macOS and Linux. The worker thread calls `RamMeter::read` about four times a second,
//! so the frame loop never waits on the OS. Only one process is refreshed per read, which keeps it cheap.

use sysinfo::{MemoryRefreshKind, Pid, ProcessRefreshKind, ProcessesToUpdate, System};

/// What the app uses right now and what the machine has. Both in bytes. A zero means the OS did not report it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct RamUse {
    /// Resident memory (the RAM the process holds now) of this process.
    pub process: u64,
    /// Total physical memory of the machine.
    pub total: u64,
}

/// Holds one sysinfo `System` for the life of the thread, so each read only refreshes this process.
pub struct RamMeter {
    sys: Option<System>,
    pid: Pid,
    total: u64,
}

impl Default for RamMeter {
    fn default() -> Self {
        Self::new()
    }
}

impl RamMeter {
    /// Opens the OS reader and reads the machine's total RAM once, since it does not change while the game runs.
    pub fn new() -> Self {
        let mut sys = System::new().ok();
        let total = match sys.as_mut() {
            Some(s) => {
                s.refresh_memory_specifics(MemoryRefreshKind::nothing().with_ram());
                s.total_memory()
            }
            None => 0,
        };
        Self {
            sys,
            pid: Pid::from_u32(std::process::id()),
            total,
        }
    }

    /// The process's resident memory now, and the machine's total RAM.
    pub fn read(&mut self) -> RamUse {
        let mut process = 0;
        if let Some(sys) = self.sys.as_mut() {
            sys.refresh_processes_specifics(
                ProcessesToUpdate::Some(&[self.pid]),
                false,
                ProcessRefreshKind::nothing().with_memory(),
            );
            if let Some(p) = sys.process(self.pid) {
                process = p.memory();
            }
        }
        RamUse {
            process,
            total: self.total,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn this_process_and_the_machine_report_some_memory() {
        let mut meter = RamMeter::new();
        let ram = meter.read();
        assert!(ram.total > 0, "the OS gave no total RAM");
        assert!(
            ram.process > 0,
            "the OS gave no resident memory for this process"
        );
        assert!(ram.process < ram.total);
    }
}
