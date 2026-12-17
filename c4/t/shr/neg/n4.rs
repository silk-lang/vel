trait Foo<R> { fn foo(self, r: R) -> u8; }
impl Foo<u8> for i32 { fn foo(self, _r: u8) -> u8 { 1 } }
impl Foo<u16> for i32 { fn foo(self, _r: u16) -> u8 { 2 } }
fn main() { let y: i32 = 3; let f = Default::default(); println!("{}", y.foo(f)); }
