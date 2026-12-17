#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
struct P { age: u32, name: &'static str }
fn main() {
    let mut v = vec![5, 3, 8, 1, 9, 2, 8, 3];
    v.sort(); println!("{:?}", v);
    v.dedup(); println!("{:?}", v);
    v.sort_by(|a, b| b.cmp(a)); println!("{:?}", v);
    v.sort_unstable(); println!("{:?}", v);
    println!("{:?} {:?}", v.binary_search(&5), v.binary_search(&4));
    println!("{:?}", v.binary_search_by_key(&16, |x| x * 2));
    println!("{}", v.partition_point(|&x| x < 6));
    let mut ps = vec![P { age: 30, name: "b" }, P { age: 20, name: "z" }, P { age: 30, name: "a" }, P { age: 20, name: "a" }];
    ps.sort_by_key(|p| p.age); println!("{:?}", ps);
    ps.sort(); println!("{:?}", ps);
    ps.sort_by(|a, b| b.name.cmp(a.name).then(a.age.cmp(&b.age))); println!("{:?}", ps);
    let mut w = vec!["bb", "a", "ccc", "dd"];
    w.sort_by_key(|s| std::cmp::Reverse(s.len())); println!("{:?}", w);
    w.reverse(); println!("{:?}", w);
    let mut x = vec![1, 1, 2, 3, 3, 3, 4];
    x.dedup_by_key(|v| *v / 2); println!("{:?}", x);
    let mut y = vec![1, 2, 3, 4, 5, 6];
    y.retain(|v| v % 2 == 0); println!("{:?}", y);
    let mut z = vec![1, 2, 3, 4, 5];
    z.retain_mut(|v| { *v *= 10; *v != 30 }); println!("{:?}", z);
    println!("{:?} {:?}", z.iter().max(), z.iter().min());
    println!("{}", z.contains(&40));
    z.rotate_left(1); println!("{:?}", z);
    z.swap(0, 3); println!("{:?}", z);
    let mut fl = vec![2.5, -1.0, 7.0];
    fl.sort_by(|a, b| b.partial_cmp(a).unwrap()); println!("{:?}", fl);
    println!("{}", v.is_sorted());
    let mut u = vec![3, 1, 2]; u.select_nth_unstable(1); println!("{}", u[1]);
}
