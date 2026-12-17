struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
fn take(e: E) { println!("take E{}", e.0); }
struct Q(u8);
impl Drop for Q { fn drop(&mut self) { println!("drop Q{}", self.0); if self.0 == 1 { panic!("boom"); } } }
struct R { a: E, q: Q, b: E }
fn main() {
    let r = std::panic::catch_unwind(|| { let s = R { a: E(1), q: Q(1), b: E(2) }; take(s.a); println!("end1"); });
    println!("caught {}", r.is_err());
    let r = std::panic::catch_unwind(|| { let _s = R { a: E(3), q: Q(1), b: E(4) }; println!("end2"); });
    println!("caught {}", r.is_err());
    let r = std::panic::catch_unwind(|| { let _s = Box::new(R { a: E(5), q: Q(1), b: E(6) }); println!("end3"); });
    println!("caught {}", r.is_err());
    let r = std::panic::catch_unwind(|| { let _a = E(7); let _q = Q(1); let _b = E(8); println!("end4"); });
    println!("caught {}", r.is_err());
}
