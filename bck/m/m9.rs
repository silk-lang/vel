fn f(r: &mut &i32) { **r = 1; } fn main() { let a = 1; let mut b = &a; f(&mut b); }
