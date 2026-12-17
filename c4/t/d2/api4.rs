fn main() {
    let e: [u8; 0] = [];
    let s: &[u8] = &e; println!("{:?} {}", s.split(|x| *x == 0).collect::<Vec<_>>(), s.len());
    println!("{:?}", e.split(|x| *x == 0).collect::<Vec<_>>());
    let f: [u8; 1] = [4];
    println!("{:?}", f.split(|x| *x == 0).collect::<Vec<_>>());
    println!("{:?}", e.iter().count());
    println!("{:?}", e.windows(1).count());
    println!("{:?}", e.first());
}
