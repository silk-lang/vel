trait R {} impl<F: Fn()> R for F {} impl R for u8 {}
fn main() {}
