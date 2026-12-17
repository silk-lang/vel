trait Foo<R> { fn foo(self, r: R) -> u8; }
impl Foo<u8> for i32 { fn foo(self, _r: u8) -> u8 { 1 } }
impl Foo<i32> for i32 { fn foo(self, _r: i32) -> u8 { 2 } }
fn main() {
    let y: i32 = 3;
    println!("{} {}", y.foo(1), y.foo(1u8));
}
