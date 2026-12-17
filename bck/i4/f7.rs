fn h(a: i32) -> &'static (i32, i32) { &(a, 2) }
fn main() { println!("{}", h(1).0); }
