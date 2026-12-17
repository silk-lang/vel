fn pick<'a>(x: &'a u8) -> &'a u8 { x }
fn make<'a>() -> Vec<&'a u8> { Vec::new() }
fn main() {
    let mut a = 1u8; let b = 2u8;
    let mut x = &a; x = pick(&b); a = 3; println!("{} {}", x, a);
    let mut v = vec![&a]; v = make(); a = 4; println!("{:?} {}", v, a);
    let mut s = Some(&a); println!("{:?}", s); s = Some(&b); a = 5; println!("{:?} {}", s, a);
    let mut cur: &[u8] = &[1, 2, 3]; let mut buf = vec![9u8]; let mut w = &buf[..]; while !cur.is_empty() { cur = &cur[1..]; println!("{:?}", w); w = &cur[..]; } buf.push(1);
}
