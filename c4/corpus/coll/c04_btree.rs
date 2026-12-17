use std::collections::{BTreeMap, BTreeSet};
fn main() {
    let mut m = BTreeMap::new();
    for (i, w) in "the quick brown fox jumps over the lazy dog the end".split(' ').enumerate() {
        m.entry(w).or_insert_with(Vec::new).push(i);
    }
    println!("{:?}", m);
    println!("{:?}", m.range("f".."p").collect::<Vec<_>>());
    println!("{:?}", m.range(.."c").next());
    println!("{:?} {:?}", m.first_key_value(), m.last_key_value());
    println!("{:?}", m.get("the"));
    println!("{:?}", m.remove("fox"));
    println!("{}", m.contains_key("fox"));
    *m.entry("dog").or_default() = vec![99];
    println!("{:?}", m.iter().rev().take(2).collect::<Vec<_>>());
    println!("{:?}", m.keys().cloned().collect::<Vec<_>>());
    println!("{:?}", m.values().map(|v| v.len()).sum::<usize>());
    let mut counts: BTreeMap<char, usize> = BTreeMap::new();
    for c in "mississippi".chars() { *counts.entry(c).or_insert(0) += 1; }
    println!("{:?}", counts);
    let split = counts.split_off(&'p'); println!("{:?} {:?}", counts, split);
    counts.retain(|_, v| *v > 1); println!("{:?}", counts);
    let mut s: BTreeSet<i32> = [5, 1, 9, 3, 7, 1].into_iter().collect();
    println!("{:?} {}", s, s.len());
    let t: BTreeSet<i32> = (3..8).collect();
    println!("{:?}", s.intersection(&t).collect::<Vec<_>>());
    println!("{:?}", s.union(&t).collect::<Vec<_>>());
    println!("{:?}", s.difference(&t).collect::<Vec<_>>());
    println!("{:?}", s.symmetric_difference(&t).collect::<Vec<_>>());
    println!("{:?}", s.range(2..=7).collect::<Vec<_>>());
    println!("{} {}", s.insert(4), s.insert(4));
    println!("{:?} {:?}", s.pop_first(), s.pop_last());
    println!("{:?} {}", s, s.is_subset(&(0..10).collect()));
    let mut ms: BTreeMap<(i32, i32), &str> = BTreeMap::new();
    ms.insert((1, 2), "a"); ms.insert((0, 5), "b"); ms.insert((1, -1), "c");
    println!("{:?}", ms);
    if let Some(v) = ms.get_mut(&(0, 5)) { *v = "B"; }
    println!("{:?}", ms.into_iter().map(|(k, v)| format!("{}{}{}", k.0, k.1, v)).collect::<String>());
}
