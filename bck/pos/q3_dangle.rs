struct N<'a>(&'a u8, String);
fn main() {
    let mut x = 1u8; let v: Vec<&u8> = vec![&x]; x = 2; println!("{}", x);
    let mut y = 1u8; let mut w: Vec<&u8> = vec![&y]; y = 2; w = Vec::new(); println!("{} {}", y, w.len());
    let mut z = 1u8; let mut n = N(&z, String::new()); z = 3; n = N(&7, String::from("a")); println!("{} {}", z, n.1);
    let mut b = 1u8; let mut bx: Box<&u8> = Box::new(&b); b = 4; bx = Box::new(&9); println!("{} {}", b, bx);
}
