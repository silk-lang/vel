union U { a: u32, b: (u8, u8, u16) }
struct S { x: u8, y: u8, z: u16 }
fn main() {
    let u = U { a: 5 };
    unsafe { let t = u.b; println!("{} {}", t.0, t.2); }
    let s = S { x: 1, y: 2, z: 3 };
    let p = &s as *const S as *const u8;
    unsafe { println!("{} {} {} {}", *p, *p.add(1), *p.add(2), *p.add(3)); }
    let t: (u8, u8, u16) = (1, 2, 3);
    let p = &t as *const (u8, u8, u16) as *const u8;
    unsafe { println!("{} {} {} {}", *p, *p.add(1), *p.add(2), *p.add(3)); }
}
