use std::cell::Cell;
fn f() -> &'static Option<Cell<i32>> { &Some(Cell::new(1)) }
fn main() { println!("{:?}", f()); }
