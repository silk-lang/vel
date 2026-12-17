fn main() {
    let b = Box::new((String::from("a"), 5u8));
    let n = b.1; let r = &b.0; println!("{} {}", n, r);
    let mut c = Box::new((1i32, 2i32)); c.0 += 5; c.1 = c.0 * 2; println!("{:?}", c);
    let bb = Box::new(Box::new((String::from("x"), String::from("y"))));
    let s = bb.1; println!("{} {}", s, bb.0);
    let mut m = Box::new((String::from("a"), String::from("b"))); let t = m.0; m.0 = String::from("c"); println!("{} {} {}", t, m.0, m.1);
}
