fn f(r: *const i32) { unsafe { *r = 1; } } fn main() { let a = 1; f(&a); }
