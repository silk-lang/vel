type A<'a> = &'a u8; type B = &'static u8; type C = fn(&u8) -> &u8; type D = Box<dyn Fn(&u8) -> &u8>; fn main() {}
