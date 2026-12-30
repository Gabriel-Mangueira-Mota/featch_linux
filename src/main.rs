use std::thread;
use std::time::Duration;
mod content;
mod read;
use content::Content;
mod memory;
use memory::MEMORY_KEY;
use memory::Memory;
mod cpu;
use crate::cpu::Cpu;
use cpu::CPU_KEY;
use cpu::CpuStatus;

fn main() {
    let mut content = Content {
        memory_content: std::fs::read_to_string("/proc/meminfo").unwrap(),
        cpu_content: std::fs::read_to_string("/proc/cpuinfo").unwrap(),
    };

    let cpu = Cpu {
        name: read::read_text(&content.cpu_content, CPU_KEY[0]).expect("ERROR: CPU NAME"),
        cores: read::read(&content.cpu_content, CPU_KEY[1], 3).expect("ERROR: CPU CORES"),
        threads: read::read(&content.cpu_content, CPU_KEY[2], 2).expect("ERROR: CPU THREAD"),
        ghz: read::read_text(&content.cpu_content, CPU_KEY[3])
            .expect("ERROR: CPU GHZ")
            .parse::<f64>()
            .expect("ERROR: CPU GHZ PARSE")
            / 1000.0,
    };

    let mut cpu_status = CpuStatus {
        user: 0,
        nice: 0,
        system: 0,
        idle: 0,
        iowait: 0,
        irq: 0,
        softirq: 0,
    };

    cpu::read_cpu_stat(&mut cpu_status);
    let mut previous = cpu_status;

    loop {
        thread::sleep(Duration::from_secs(1));

        content.memory_content = std::fs::read_to_string("/proc/meminfo").unwrap();
        let memory = Memory::convert(
            read::read(&content.memory_content, MEMORY_KEY[0], 1).expect("ERROR: MEMORY TOTAL"),
            read::read(&content.memory_content, MEMORY_KEY[1], 1).expect("ERROR: MEMORY FREE"),
            read::read(&content.memory_content, MEMORY_KEY[2], 1).expect("ERROR: MEMORY AVAILABLE"),
            read::read(&content.memory_content, MEMORY_KEY[3], 1).expect("ERROR: MEMORY SWAP"),
            read::read(&content.memory_content, MEMORY_KEY[4], 1).expect("ERROR: MEMORY SWAP_FREE"),
        );

        cpu::read_cpu_stat(&mut cpu_status);
        let current = cpu_status;
        let uso = CpuStatus::usage(&previous, &current);

        print!("\x1B[2J\x1B[1;1H");

        println!(
            "Memory\nTotal: {}mb\nFree: {}mb\nAvailable: {}mb\nSwap: {}mb\nSwap free: {}mb\n",
            memory.total, memory.free, memory.available, memory.swap, memory.swap_free
        );
        println!(
            "CPU\nName: {}\nCores: {}\nThreads: {}\nGhz: {:.2}ghz\nCPU_usage: {:.2}%",
            cpu.name, cpu.cores, cpu.threads, cpu.ghz, uso
        );

        previous = current;
    }
}
