use std::io::{self, Read};

fn main() {
    let mut buf = String::new();
    let _ = io::stdin().read_to_string(&mut buf);
    let mut keys: Vec<String> = buf.lines()
        .filter_map(|l| l.split_once('=').map(|(k, _)| k.trim().to_string()))
        .collect();
    keys.dedup();
    println!("{{\"keys\":{:?}}}", keys);
}
#[allow(dead_code)]
fn is_flag(s: &str) -> bool { s.starts_with('-') }
