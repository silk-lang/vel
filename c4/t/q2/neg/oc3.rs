trait T { fn new() -> Self; }
fn h(_: &dyn T) {}
fn main() {}
