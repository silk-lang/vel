trait T { fn eq2(&self, o: &Self) -> bool; }
fn h(_: &dyn T) {}
fn main() {}
