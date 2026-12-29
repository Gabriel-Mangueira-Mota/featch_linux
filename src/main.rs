struct Memory {
    memory_info: String,
    total: u64,
    free: u64,
    available: u64,
    swap: u64,
    swap_free: u64,
}

impl Memory {
    fn convert(total: u64, free: u64, available: u64, swap: u64, swap_free: u64) -> MemoryMIB {
        let mib = 1024;

        MemoryMIB {
            total: (total / mib) as u32,
            free: (free / mib) as u32,
            available: (available / mib) as u32,
            swap: (swap / mib) as u32,
            swap_free: (swap_free / mib) as u32,
        }
    }
}

fn read(memory_info: u64) -> u64 {}
fn main() {
    //let mut mem_avaliabe: u64 = 0;
    let memoria_info = std::fs::read_to_string("/proc/meminfo").unwrap();

    for line in memoria_info.lines() {
        let block: Vec<&str> = line.split_whitespace().collect();
        if line.starts_with("MemTotal") {
            mem_total = block[1].parse().unwrap();
        }
    }

    println!("{:?}", mem_total);
}
