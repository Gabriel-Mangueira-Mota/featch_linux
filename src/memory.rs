pub struct Memory {
    pub total: u64,
    pub free: u64,
    pub available: u64,
    pub swap: u64,
    pub swap_free: u64,
}

impl Memory {
    pub fn convert(total: u64, free: u64, available: u64, swap: u64, swap_free: u64) -> Self {
        let mb = 1024;

        Self {
            total: total / mb,
            free: free / mb,
            available: available / mb,
            swap: swap / mb,
            swap_free: swap_free / mb,
        }
    }
}

pub const MEMORY_KEY: [&str; 5] = [
    "MemTotal",
    "MemFree",
    "MemAvailable",
    "SwapTotal",
    "SwapFree",
];
