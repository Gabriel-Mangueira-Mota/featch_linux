fn main() {
    let mut mem_total: u64 = 0;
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
