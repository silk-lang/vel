trait T<'a> { fn set<'b: 'a>(&mut self, s: &'b str); }
struct W<'a> { r: &'a str }
impl<'a> T<'a> for W<'a> { fn set<'b: 'a>(&mut self, s: &'b str) { self.r = s; } }
fn main() {}
