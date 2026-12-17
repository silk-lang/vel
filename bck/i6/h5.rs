use std::cell::Cell;
const C: Cell<i32> = Cell::new(3);
fn f() -> &'static Cell<i32> { &C }
fn main() { println!("{}", f().get()); }
