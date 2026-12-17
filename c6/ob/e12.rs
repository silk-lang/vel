struct W<'a> { r: &'a str }
impl<'a> W<'a> { fn get(&self) -> &'a str { self.r } fn bad<'b>(&'b self, x: &'b str) -> &'a str { let _ = self; x } }
fn main() {}
