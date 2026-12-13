use core::fmt::Display;

#[derive(PartialEq, Eq)]
pub enum EntryCategory {
    Debug,
    Fatal,
    Ram,
    Aout,
}

impl Display for EntryCategory {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            EntryCategory::Debug => write!(f, "DBG"),
            EntryCategory::Fatal => write!(f, "FTL"),
            EntryCategory::Ram => write!(f, "RAM"),
            EntryCategory::Aout => write!(f, "AOUT"),
        }
    }
}

#[derive(Debug)]
pub struct HardwareState {
    pub clk_on: bool,
    pub bus: Option<u8>,
    pub addr: Option<u16>,
    pub halt: bool,
}

impl HardwareState {
    pub fn new(clk_on: bool, bus: Option<u8>, addr: Option<u16>, halt: bool) -> Self {
        Self { clk_on, bus, addr, halt }
    }
}

pub struct Logger {
    hardware_entries: Vec<HardwareState>,
    entries: Vec<EntryCategory>,
    kept_categories: Vec<EntryCategory>,
}

impl Logger {
    pub fn new(kept_categories: Vec<EntryCategory>) -> Self {
        Self {
            hardware_entries: Vec::new(),
            entries: Vec::new(),
            kept_categories,
        }
    }

    pub fn add_entry(&mut self, category: EntryCategory, message: String) {
        if self
            .kept_categories
            .iter()
            .find(|e| **e == category)
            .is_some()
        {
            println!("{category}: {message}");
            self.entries.push(category);
        }
    }

    pub fn add_hardware_entry(&mut self, entry: HardwareState) {
        self.hardware_entries.push(entry);
    }

    pub fn get_hardware_entries(&self) -> &Vec<HardwareState> {
        &self.hardware_entries
    }
}
