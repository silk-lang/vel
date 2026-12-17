trait R {} impl<F: Iterator> R for F {} impl R for String {}
fn main() {}
