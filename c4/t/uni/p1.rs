#[derive(Clone, Copy)]
union U { a: u32, b: f32 }
fn f(u: U) -> u32 { unsafe { match u { U { a: 1 } => 10, U { b } => b as u32 } } }
fn g(u: U) -> u32 { unsafe { match u { U { a: 7 } => 1, U { a } => a + 100 } } }
fn main() {
    let u = U { a: 1 };
    unsafe { let U { a } = u; println!("{a}"); }
    println!("{} {}", f(u), f(U { b: 2.5 }));
    println!("{} {}", g(U { a: 7 }), g(U { a: 3 }));
    unsafe { if let U { a: 1 } = u { println!("one"); } }
}
