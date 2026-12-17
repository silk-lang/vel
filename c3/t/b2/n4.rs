use std::collections::HashMap;
fn main() { let mut k = String::from("a"); let mut m: HashMap<&str, u32> = HashMap::new(); m.insert(&k, 1); k.push('b'); println!("{:?} {}", m, k); }
