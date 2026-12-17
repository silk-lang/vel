fn main() {
    let es: &[u8] = &[];
    println!("{:?}", es.split(|x| *x == 0).collect::<Vec<_>>());
    let mut q = es.split(|x| *x == 0); println!("{:?}", q.next());
    let one: &[u8] = &[5];
    println!("{:?}", one.split(|x| *x == 0).collect::<Vec<_>>());
    let mut p = one.split(|x| *x == 0); println!("{:?} {:?}", p.next(), p.next());
}
