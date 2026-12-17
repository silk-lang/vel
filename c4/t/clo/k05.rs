fn main() { let mut c = 0; let mut inc = move || { c += 1; c }; println!("{} {}", inc(), inc()); }
