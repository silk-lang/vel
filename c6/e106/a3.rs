struct S(Box<dyn Fn(&u8, &u8) -> &u8>); fn main() {}
