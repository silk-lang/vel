trait L {} impl<T: Iterator> L for T {} impl L for u8 {}
fn main() {}
