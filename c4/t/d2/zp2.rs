fn p(s: &[u8]) -> bool { s.as_ptr().is_null() }
fn main() {
    let e: [u8; 0] = [];
    let s: &[u8] = &e; println!("{}", s.as_ptr().is_null());
    println!("{}", p(&e));
    let r = &e; println!("{}", p(r));
    println!("{}", (&e).as_ptr().is_null());
    println!("{}", <[u8]>::as_ptr(&e).is_null());
    println!("{}", (&e as *const [u8; 0] as *const u8).is_null());
}
