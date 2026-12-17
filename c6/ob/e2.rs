struct W<'a> { r: &'a str }
impl<'a> W<'a> { fn set(&mut self, s: &str) { self.r = s; } }
fn main() {}
