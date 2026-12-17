use std::any::Any;
fn f<'a>(v: &'a u8) -> impl Any { v }
fn main() {}
