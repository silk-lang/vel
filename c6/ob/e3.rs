trait T<'a> { fn set(&mut self, s: &str); }
struct W<'a> { r: &'a str }
impl<'a> T<'a> for W<'a> { fn set(&mut self, s: &str) { self.r = s; } }
fn main() {}
