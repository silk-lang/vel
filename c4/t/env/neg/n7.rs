fn main() { let y = 1; let _c = || { fn g() -> i32 { y } g() }; }
