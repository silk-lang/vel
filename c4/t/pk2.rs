#![allow(dead_code)]
use std::ptr::addr_of;
#[repr(packed)] struct P { a: u8, b: bool, c: u32 }
#[repr(packed(2))] struct Q { a: u8, b: u32, c: bool }
#[repr(C, packed)] struct R { a: u8, b: bool, c: u32 }
fn main() {
    let p = P { a: 1, b: true, c: 3 }; let q = Q { a: 1, b: 2, c: false }; let r = R { a: 1, b: true, c: 7 };
    let bp = &p as *const P as usize; let bq = &q as *const Q as usize; let br = &r as *const R as usize;
    println!("{} {} {}", addr_of!(p.a) as usize - bp, addr_of!(p.b) as usize - bp, addr_of!(p.c) as usize - bp);
    println!("{} {} {}", addr_of!(q.a) as usize - bq, addr_of!(q.b) as usize - bq, addr_of!(q.c) as usize - bq);
    println!("{} {} {} {}", addr_of!(r.a) as usize - br, addr_of!(r.b) as usize - br, addr_of!(r.c) as usize - br, { let c = r.c; c });
    println!("{} {} {}", std::mem::size_of::<P>(), std::mem::size_of::<Option<P>>(), std::mem::size_of::<Q>());
}
