// Overwrite through &mut, nested fields of &mut struct, Box, raw pointers.
struct E(u8);
impl Drop for E { fn drop(&mut self) { println!("drop E{}", self.0); } }
struct Inner { a: E, b: E }
struct Outer { i: Inner, c: E, n: u32 }
fn set(s: &mut E) { *s = E(9); println!("after set"); }
fn set_field(o: &mut Outer) {
    o.c = E(30);
    println!("after o.c");
    o.i.a = E(31);
    println!("after o.i.a");
    o.i = Inner { a: E(32), b: E(33) };
    println!("after o.i");
    o.n = 5;
}
fn set_nested_ref(r: &mut &mut E) { **r = E(40); println!("after **r"); }
fn main() {
    let mut e = E(1);
    set(&mut e);
    println!("end set");
    let mut o = Outer { i: Inner { a: E(20), b: E(21) }, c: E(22), n: 0 };
    set_field(&mut o);
    println!("end set_field {}", o.n);
    {
        let mut x = E(2);
        let mut rx = &mut x;
        set_nested_ref(&mut rx);
    }
    println!("-- box");
    let mut b = Box::new(E(3));
    *b = E(4);
    println!("after *b");
    let mut bo = Box::new(Outer { i: Inner { a: E(50), b: E(51) }, c: E(52), n: 0 });
    bo.c = E(53);
    bo.i.b = E(54);
    println!("after bo fields");
    let mut bb = Box::new(Box::new(E(60)));
    **bb = E(61);
    *bb = Box::new(E(62));
    println!("after bb");
    println!("-- raw");
    let mut r = E(5);
    let p: *mut E = &mut r;
    unsafe { *p = E(6); }
    println!("after *p");
    unsafe { (*p).0 = 7; }
    println!("end main");
}
