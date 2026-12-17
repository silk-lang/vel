fn main() { fn call<F: FnMut()>(mut f: F) { f() } let mut c = 0; let inc = || c += 1; call(inc); }
