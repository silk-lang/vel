trait T: Sized { fn f(&self); }
fn h(_: &dyn T) {}
fn main() {}
