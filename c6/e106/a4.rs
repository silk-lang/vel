struct S(Box<dyn for<'a> Fn(&'a u8, &u8) -> &'a u8>, fn(&u8) -> &u8, Box<dyn Fn(&u8) -> Option<&u8>>, fn(&mut Vec<u8>) -> std::slice::Iter<u8>); fn main() {}
