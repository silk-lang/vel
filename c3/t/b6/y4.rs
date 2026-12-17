trait Tr { const V: u8; }
struct S; impl Tr for S { const V: u8 = 255; }
fn f(x: u8) -> u8 { match x { 0..=254 => 1, <S as Tr>::V => 2 } }
fn g(x: u8) -> u8 { match x { 0..=254 => 1, <W as Tr>::V => 2 } }
struct W; impl Tr for W { const V: u8 = 255; }
fn main() { println!("{} {}", f(255), g(255)); }
