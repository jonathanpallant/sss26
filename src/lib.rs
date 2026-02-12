//! The Fuel Monitor Library
//!
//! TBD

/// Holds a fuel level, as millitres
#[derive(PartialOrd, Ord, PartialEq, Eq, Clone)]
pub struct FuelLevel(u64);

impl FuelLevel {
    pub fn new_from_millilitres(ml: u64) -> FuelLevel {
        FuelLevel(ml)
    }

    pub fn new_from_litres(litres: u32) -> FuelLevel {
        FuelLevel((litres as u64) * 1000)
    }
}

pub struct FuelMonitor {
    entries: heapless::HistoryBuf<FuelLevel, 16>,
}

impl FuelMonitor {
    pub fn new() -> FuelMonitor {
        FuelMonitor {
            entries: heapless::HistoryBuf::new(),
        }
    }

    pub fn min(&self) -> Option<FuelLevel> {
        self.entries.iter().min().cloned()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn create_empty() {
        let fm = FuelMonitor::new();
    }
}
