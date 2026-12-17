mod a { pub trait Tr { fn m() -> i32 { 1 } const C: i32 = 4; } impl Tr for i32 { } pub trait Mk { fn mk() -> Self; } impl Mk for u8 { fn mk() -> u8 { 9 } } }
use a::Tr;
fn g<T: a::Mk>() -> T { T::mk() }
fn main() { println!("{} {} {} {}", i32::m(), i32::C, g::<u8>(), u32::from(3u8) + u32::try_from(4i64).unwrap() + <i32 as a::Tr>::m() as u32); let v: Vec<i32> = Vec::from_iter(0..3); println!("{:?} {}", v, String::from_utf8(vec![104]).unwrap()); }
