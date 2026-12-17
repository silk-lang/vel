fn main() {
    let e: [u8; 0] = [];
    println!("{}", e.as_ptr().is_null());
    let r = &e; println!("{}", (r as *const [u8; 0]).is_null());
    let u = (); println!("{}", (&u as *const ()).is_null());
    let o: Option<&[u8]> = Some(&e); println!("{}", o.is_some());
    let o2 = Some(&e[..]); println!("{}", o2.is_some());
    struct Z; let z = Z; let oz = Some(&z); println!("{}", oz.is_some());
    println!("{}", e.iter().next().is_none());
}
