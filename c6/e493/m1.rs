const fn f<T>(x: T, c: bool) -> u8 { if c { return 1; } 2 }
const fn g<T>(x: T, y: T, c: bool) { if c { let _z = y; } }
const fn h<T>(mut x: T, y: T, z: T) { x = y; x = z; }
fn main() {}
