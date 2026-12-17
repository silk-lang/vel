trait R {} impl<F, T> R for F where F: FnMut(&u8) -> T, T: AsRef<str> {} impl<'a> R for &'a str {} impl R for String {}
fn main() {}
