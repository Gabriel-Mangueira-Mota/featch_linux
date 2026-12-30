struct Memory {
    total: u64,
    free: u64,
    available: u64,
    swap: u64,
    swap_free: u64,
}

impl Memory {
    fn convert(total: u64, free: u64, available: u64, swap: u64, swap_free: u64) -> Self {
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

struct Content {
    memory_content: String,
}

fn read(content: &str, key: &str, grab: usize) -> Option<u64> {
    for line in content.lines() {
        if line.starts_with(key) {
            return line.split_whitespace().nth(grab)?.parse().ok();
        }
    }
    None
}

fn main() {
    let cotent = Content {
        memory_content: std::fs::read_to_string("/proc/meminfo").unwrap(),
    };

    let memory_key = [
        String::from("MemTotal"),
        String::from("MemFree"),
        String::from("MemAvailable"),
        String::from("SwapTotal"),
        String::from("SwapFree"),
    ];

    let grab = [0, 1, 2, 3, 4, 5, 6, 7];

    let memory = Memory::convert(
        read(&cotent.memory_content, &memory_key[0], grab[1]).expect("ERROR: MEMORY TOTAL"),
        read(&cotent.memory_content, &memory_key[1], grab[1]).expect("ERROR: MEMORY FREE"),
        read(&cotent.memory_content, &memory_key[2], grab[1]).expect("ERROR: MEMORY AVAILABLE"),
        read(&cotent.memory_content, &memory_key[3], grab[1]).expect("ERROR: MEMORY SWAP"),
        read(&cotent.memory_content, &memory_key[4], grab[1]).expect("ERROR: MEMORY SWAP_FREE"),
    );

    println!(
        "
        Memory
        Total: {}mb
        Free: {}mb
        Available: {}mb
        Swap: {}mb
        Swap free: {}mb ",
        memory.total, memory.free, memory.available, memory.swap, memory.swap_free
    );
}
