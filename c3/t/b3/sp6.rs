fn run<F: Fn() + 'static>(f: F) { f() }
fn main() { let s = String::from("a"); run(|| println!("{}", s)); }
