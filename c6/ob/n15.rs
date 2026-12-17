struct W<'a> { r: &'a str }
impl<'a> W<'a> { fn set(&mut self, s: &'a str) { self.r = s; } }
fn main() {}
