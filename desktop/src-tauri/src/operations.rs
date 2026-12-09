// SPDX-License-Identifier: GPL-3.0-only
//! Process-wide exclusion between firmware work and application installation.
use std::sync::Mutex;

#[derive(Default)]
struct State { active: usize, installing: bool }
#[derive(Default)]
pub struct Gate(Mutex<State>);
pub static GATE: Gate = Gate(Mutex::new(State { active: 0, installing: false }));

pub struct Work<'a>(&'a Gate);
pub struct Install<'a>(&'a Gate);

impl Gate {
    pub fn work(&self) -> Result<Work<'_>, String> {
        let mut state = self.0.lock().map_err(|_| "Operation gate unavailable")?;
        if state.installing { return Err("Application installation is starting".into()); }
        state.active = state.active.checked_add(1).ok_or("Too many operations")?;
        Ok(Work(self))
    }
    pub fn install(&self) -> Result<Install<'_>, String> {
        let mut state = self.0.lock().map_err(|_| "Operation gate unavailable")?;
        if state.installing || state.active != 0 {
            return Err("Wait for active firmware operations to finish".into());
        }
        state.installing = true;
        Ok(Install(self))
    }
    pub fn busy(&self) -> bool {
        self.0.lock().map(|s| s.active != 0 || s.installing).unwrap_or(true)
    }
}
impl Drop for Work<'_> {
    fn drop(&mut self) {
        if let Ok(mut state) = self.0.0.lock() { state.active -= 1; }
    }
}
impl Drop for Install<'_> {
    fn drop(&mut self) {
        if let Ok(mut state) = self.0.0.lock() { state.installing = false; }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn install_waits_for_all_work() {
        let gate = Gate::default();
        let a = gate.work().unwrap();
        let b = gate.work().unwrap();
        assert!(gate.install().is_err());
        drop(a);
        assert!(gate.install().is_err());
        drop(b);
        let install = gate.install().unwrap();
        assert!(gate.work().is_err());
        assert!(gate.install().is_err());
        drop(install);
        assert!(!gate.busy());
        assert!(gate.work().is_ok());
    }
    #[test]
    fn competing_install_and_work_never_overlap() {
        let gate = Gate::default();
        std::thread::scope(|scope| {
            let start = std::sync::Barrier::new(2);
            let finish = std::sync::Barrier::new(2);
            let other = scope.spawn(|| {
                start.wait();
                let result = gate.work();
                finish.wait();
                result.is_ok()
            });
            start.wait();
            let result = gate.install();
            finish.wait();
            let installed = result.is_ok();
            drop(result);
            assert_ne!(installed, other.join().unwrap());
        });
    }
}
