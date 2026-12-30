pub fn read(content: &str, key: &str, grab: usize) -> Option<u64> {
    for line in content.lines() {
        if line.starts_with(key) {
            return line.split_whitespace().nth(grab)?.parse().ok();
        }
    }
    None
}

pub fn read_text(content: &str, key: &str) -> Option<String> {
    for line in content.lines() {
        if line.starts_with(key) {
            let (_, valor) = line.split_once(':')?;
            return Some(valor.trim().to_string());
        }
    }
    None
}
