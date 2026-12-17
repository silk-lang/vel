fn main() { let s = String::new(); let b = s < *"a"; println!("{}", b); let c = s.partial_cmp("x"); }
