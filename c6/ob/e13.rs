struct W<'a> { r: &'a str }
impl<'a> W<'a> { fn bad(&self, x: &str) -> &'a str { let _ = x; &self.r[..] } }
fn main() {}
