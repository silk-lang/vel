use std::collections::{HashMap, HashSet};
fn main() {
    let mut h: HashMap<String, i32> = HashMap::new();
    for w in "a b c a b a".split(' ') { *h.entry(w.to_string()).or_insert(0) += 1; }
    let mut items: Vec<_> = h.iter().collect(); items.sort();
    println!("{:?}", items);
    println!("{:?} {:?} {}", h.get("a"), h.get("z"), h.len());
    println!("{:?}", h.remove("b"));
    let hs: HashSet<i32> = [1, 2, 3, 2].into_iter().collect();
    let mut hv: Vec<_> = hs.into_iter().collect(); hv.sort();
    println!("{:?}", hv);
    let mut m2: HashMap<(i32, char), Vec<u8>> = HashMap::new();
    m2.insert((1, 'a'), vec![1]);
    m2.entry((1, 'a')).and_modify(|v| v.push(2)).or_default();
    m2.entry((2, 'b')).and_modify(|v| v.push(2)).or_default();
    let mut k: Vec<_> = m2.into_iter().collect(); k.sort();
    println!("{:?}", k);
    let a: HashSet<char> = "hello".chars().collect();
    let b: HashSet<char> = "world".chars().collect();
    let mut i: Vec<_> = a.intersection(&b).collect(); i.sort();
    println!("{:?}", i);
    let mut hm: HashMap<i32, i32> = (0..100).map(|i| (i, i * i)).collect();
    hm.retain(|k, _| k % 10 == 0);
    let mut ks: Vec<_> = hm.keys().copied().collect(); ks.sort_unstable();
    println!("{:?} {}", ks, hm[&90]);
    println!("{}", hm.values().sum::<i32>());
    println!("{}", hm.contains_key(&3));
}
