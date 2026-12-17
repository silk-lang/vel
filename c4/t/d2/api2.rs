fn main() {
    let e: [u8; 0] = [];
    println!("{:?}", e.split(|x| *x == 0).collect::<Vec<_>>());
    println!("{:?}", e.rsplit(|x| *x == 0).collect::<Vec<_>>());
    println!("{:?}", e.split(|x| *x == 0).rev().collect::<Vec<_>>());
    let mut r = e.rsplit(|x| *x == 0); println!("{:?}", r.next());
    let es: &[u8] = &[]; let mut q = es.split(|x| *x == 0); println!("{:?}", q.next_back());
}
