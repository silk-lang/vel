struct W<'a> { r: &'a str }
impl<'a> W<'a> { fn set<'b>(&mut self, s: &'b str) { self.r = s; } }
fn main() {}
