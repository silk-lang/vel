struct T(i32, i32); fn main() { let T { 0: a } = T(1, 2); println!("{a}"); }
