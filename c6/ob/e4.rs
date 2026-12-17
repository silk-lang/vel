struct W<'a> { r: &'a str }
impl<'a> W<'a> { fn get(&self, s: &str) -> &'a str { let _ = self; s } }
fn main() {}
