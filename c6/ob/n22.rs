struct W<'a, 'b: 'a> { r: &'a str, q: &'b str }
impl<'a, 'b: 'a> W<'a, 'b> { fn get(&self) -> &'a str { self.q } }
fn main() {}
