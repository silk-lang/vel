fn call<F: FnMut()>(mut f: F) { f(); f(); } fn main() { let mut c = 0; call(|| c += 2); println!("{c}"); }
