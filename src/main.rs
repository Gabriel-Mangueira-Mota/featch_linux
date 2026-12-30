mod read;

mod content;
use content::Content;
mod memory;
use memory::MEMORY_KEY;
use memory::Memory;

fn main() {
    let content = Content {
        memory_content: std::fs::read_to_string("/proc/meminfo").unwrap(),
    };

    let memory = Memory::convert(
        read::read(&content.memory_content, MEMORY_KEY[0], 1).expect("ERROR: MEMORY TOTAL"),
        read::read(&content.memory_content, MEMORY_KEY[1], 1).expect("ERROR: MEMORY FREE"),
        read::read(&content.memory_content, MEMORY_KEY[2], 1).expect("ERROR: MEMORY AVAILABLE"),
        read::read(&content.memory_content, MEMORY_KEY[3], 1).expect("ERROR: MEMORY SWAP"),
        read::read(&content.memory_content, MEMORY_KEY[4], 1).expect("ERROR: MEMORY SWAP_FREE"),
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
