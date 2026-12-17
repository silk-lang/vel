use std::collections::LinkedList;
use std::collections::linked_list;
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
struct D(String);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
fn main() {
    let v = vec![3, 1, 4, 1, 5];
    let ll: LinkedList<_> = v.iter().take(3).collect();
    println!("{:?} {}", ll, ll.len());
    let mut l = LinkedList::new();
    l.push_back(2); l.push_back(3); l.push_front(1);
    println!("{:?} {:?} {:?}", l.front(), l.back(), l);
    for x in l.iter_mut() { *x *= 10; }
    println!("{:?}", l.iter().rev().collect::<Vec<_>>());
    let mut m: LinkedList<i32> = LinkedList::from([7, 8]);
    l.append(&mut m);
    println!("{:?} {} {}", l, m.is_empty(), l.contains(&8));
    let tail = l.split_off(2);
    println!("{:?} {:?}", l, tail);
    println!("{:?} {:?}", l.pop_front(), l.pop_back());
    let it: linked_list::IntoIter<i32> = tail.clone().into_iter();
    println!("{:?}", it.rev().collect::<Vec<_>>());
    println!("{}", tail == LinkedList::from([30, 7, 8]));
    println!("{:?}", tail.cmp(&LinkedList::from([30, 7])));
    let mut ds = LinkedList::new();
    ds.push_back(D("a".into())); ds.push_front(D("b".into())); ds.push_back(D("c".into()));
    let first = ds.pop_front();
    println!("{:?}", first);
    drop(first);
    let mut e: LinkedList<u8> = LinkedList::default();
    e.extend(&[1u8, 2]);
    e.extend(vec![3u8]);
    println!("{:?} {}", e, e.iter().len());
    if let Some(f) = e.front_mut() { *f = 9; }
    let mut total = 0;
    for x in &e { total += *x as u32; }
    println!("{} {:?}", total, e.iter().map(|x| x * 2).collect::<LinkedList<_>>());
    println!("end");
}
