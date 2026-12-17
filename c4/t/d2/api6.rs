fn main() {
    let e: [u8; 0] = [];
    let mut it = e.split(|x| *x == 0);
    println!("{:?}", it.next());
    let mut it2 = (&e[..]).split(|x| *x == 0);
    println!("{:?}", it2.next());
    let r: &[u8; 0] = &e;
    let mut it3 = r.split(|x| *x == 0);
    println!("{:?}", it3.next());
    let mut it4 = <[u8]>::split(&e, |x| *x == 0);
    println!("{:?}", it4.next());
}
