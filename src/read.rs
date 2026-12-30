pub fn read(content: &str, key: &str, grab: usize) -> Option<u64> {
    for line in content.lines() {
        if line.starts_with(key) {
            return line.split_whitespace().nth(grab)?.parse().ok();
        }
    }
    None
}

// Nao compreendi muito
pub fn _camp<'a>(content: &'a str, key: &str) -> Option<Vec<&'a str>> {
    for line in content.lines() {
        if line.starts_with(key) {
            let block: Vec<&str> = line.split_whitespace().collect();
            return Some(block);
        }
    }
    None
}
