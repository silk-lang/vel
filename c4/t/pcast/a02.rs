fn main() { let x = 5u32; let p = &x as *const u32; let _q = p as *const dyn std::fmt::Debug; }
