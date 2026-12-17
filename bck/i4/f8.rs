use std::cell::Cell;
struct C { c: Cell<i32> }
fn f() -> &'static C { &C { c: Cell::new(1) } }
fn main() { println!("{}", f().c.get()); }
