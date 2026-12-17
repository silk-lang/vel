union U { a: u32, b: (u8, u8, u16) }
union W { n: u8, m: i8 }
fn main() {
    let u = U { a: 5 };
    let U { a: _ } = u;
    match u { U { b: _ } => println!("wild") }
    unsafe {
        let U { b: (x, _, ref z) } = u;
        println!("{x} {z}");
        match u { U { a: 0..=4 } => println!("lo"), U { a: 5 | 6 } => println!("mid"), _ => println!("hi") }
    }
    let w = W { n: 1 };
    unsafe { let W { n } = w; println!("{n}"); let W { m } = w; println!("{m}"); }
}
