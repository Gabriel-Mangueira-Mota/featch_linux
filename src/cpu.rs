use crate::read::read;

pub struct Cpu {
    pub name: String,
    pub cores: u64,
    pub threads: u64,
    pub ghz: f64,
}

#[derive(Clone, Copy)] // Permite copiar os valores de previous e current facilmente
pub struct CpuStatus {
    pub user: u64,
    pub nice: u64,
    pub system: u64,
    pub idle: u64,
    pub iowait: u64,
    pub irq: u64,
    pub softirq: u64,
}

impl CpuStatus {
    pub fn total_time(&self) -> u64 {
        self.user + self.nice + self.system + self.idle + self.iowait + self.irq + self.softirq
    }

    // Corrigido também aqui de &Cpu para &CpuStatus
    pub fn usage(anterior: &CpuStatus, atual: &CpuStatus) -> f64 {
        let total = atual.total_time() - anterior.total_time();
        let total_idle = atual.idle - anterior.idle;

        if total == 0 {
            return 0.0;
        }

        (1.0 - (total_idle as f64 / total as f64)) * 100.0
    }
}

pub fn read_cpu_stat(cpu: &mut CpuStatus) {
    let stats = std::fs::read_to_string("/proc/stat").unwrap();

    cpu.user = read(&stats, "cpu", 1).unwrap_or(0);
    cpu.nice = read(&stats, "cpu", 2).unwrap_or(0);
    cpu.system = read(&stats, "cpu", 3).unwrap_or(0);
    cpu.idle = read(&stats, "cpu", 4).unwrap_or(0);
    cpu.iowait = read(&stats, "cpu", 5).unwrap_or(0);
    cpu.irq = read(&stats, "cpu", 6).unwrap_or(0);
    cpu.softirq = read(&stats, "cpu", 7).unwrap_or(0);
}

// Entendo
pub const CPU_KEY: [&str; 5] = ["model name", "cpu cores", "siblings", "cpu MHz", "cpu"];
