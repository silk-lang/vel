trait T { const C: u8; }
fn h(_: Box<dyn T>) {}
fn main() {}
