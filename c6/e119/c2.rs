trait L {} struct Mine; impl<T: std::fmt::Display> L for T {} impl L for Mine {}
fn main() {}
