use std::collections::VecDeque;
fn main() {
    let mut d = VecDeque::new();
    d.push_back(1); d.push_back(2); d.push_front(0); d.push_front(-1);
    println!("{:?} {} {:?} {:?}", d, d.len(), d.front(), d.back());
    println!("{:?} {:?}", d.pop_front(), d.pop_back());
    d.extend([5, 6, 7]);
    println!("{:?}", d);
    d.rotate_left(2); println!("{:?}", d);
    println!("{:?}", d.iter().rev().collect::<Vec<_>>());
    println!("{:?}", d.get(1));
    d.make_contiguous().sort(); println!("{:?}", d);
    let (a, b) = d.as_slices(); println!("{} {}", a.len() + b.len(), a.len() > 0);
    d.retain(|x| x % 2 == 1); println!("{:?}", d);
    let v: Vec<i32> = d.into_iter().collect(); println!("{:?}", v);
    let mut q: VecDeque<i32> = (0..10).collect();
    for _ in 0..7 { let x = q.pop_front().unwrap(); q.push_back(x * 10); }
    println!("{:?}", q);
    q.truncate(3); println!("{:?} {}", q, q.contains(&8));
    let dr: Vec<_> = q.drain(..2).collect(); println!("{:?} {:?}", dr, q);
    let mut r = VecDeque::from(vec![1, 2, 3]); r.swap(0, 2); r.insert(1, 9); let rm = r.remove(0); println!("{:?} {:?}", r, rm);
    println!("{}", r == VecDeque::from(vec![9, 2, 1]));
}
