use std::marker::PhantomData;
#[derive(Clone, Copy)] struct S<'a> { r: &'a i32, a: [u8; 4], t: (u8, char), f: fn(i32) -> i32, p: *const String, m: PhantomData<String>, n: Option<u8>, s: &'a str }
fn id(x: i32) -> i32 { x }
fn main() { let x = 5; let s = S { r: &x, a: [1; 4], t: (2, 'c'), f: id, p: std::ptr::null(), m: PhantomData, n: Some(1), s: "hi" }; let t = s; println!("{} {:?} {:?} {} {:?} {}", s.r, t.a, s.t, (t.f)(4), s.n, t.s); }
