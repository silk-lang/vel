struct A { a: u8, b: u32, c: u16 }
struct B { a: bool, b: u64, c: Option<u8> }
fn main() {
    let x = A { a: 1, b: 2, c: 3 };
    let y = B { a: true, b: 7, c: Some(4) };
    let p = &x as *const A as usize;
    let q = &y as *const B as usize;
    let code = (&x.a as *const u8 as usize - p) * 100 + (&x.b as *const u32 as usize - p) * 10 + (&x.c as *const u16 as usize - p);
    let code2 = (&y.a as *const bool as usize - q) * 100 + (&y.b as *const u64 as usize - q) * 10 + (&y.c as *const Option<u8> as usize - q);
    std::process::exit(((code + code2 + x.b as usize + y.b as usize) % 256) as i32);
}
