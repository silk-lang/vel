use std::collections::BinaryHeap;
use std::cmp::Reverse;
fn main() {
    let mut h = BinaryHeap::from(vec![3, 1, 4, 1, 5, 9, 2, 6]);
    println!("{:?} {}", h.peek(), h.len());
    let mut out = vec![];
    while let Some(x) = h.pop() { out.push(x); }
    println!("{:?}", out);
    let mut m = BinaryHeap::new();
    for x in [5, 2, 8] { m.push(Reverse(x)); }
    println!("{:?}", m.pop());
    println!("{:?}", m.into_sorted_vec());
    let mut t = BinaryHeap::new();
    t.push((2, "b")); t.push((2, "a")); t.push((3, "z"));
    println!("{:?}", t.into_sorted_vec());
    let v: Vec<_> = BinaryHeap::from(vec![1, 5, 3]).into_vec(); println!("{}", v.len());
}
