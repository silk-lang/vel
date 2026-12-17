struct W<'a> { r: &'a str }
impl<'a> W<'a> { fn set<'b>(self: &mut Self, s: &'b str) -> &str { self.r = s; self.r } }
fn main() {}
