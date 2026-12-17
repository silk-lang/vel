use std::collections::*;
fn main() {
    let v = vec![3, 1, 4, 1, 5, 9, 2, 6];
    let s: BTreeSet<_> = v.iter().cloned().collect();
    let m: BTreeMap<_, _> = v.iter().enumerate().map(|(i, &x)| (x, i)).collect();
    let st: String = vec!['a', 'b'].into_iter().collect();
    let st2: String = vec!["ab", "cd"].into_iter().collect();
    let dq: VecDeque<_> = v.iter().rev().collect();
    let bx: Box<[i32]> = v.iter().copied().collect();
    let hp: BinaryHeap<_> = v.iter().collect();
    let ll: LinkedList<_> = v.iter().take(3).collect();
    println!("{:?}\n{:?}\n{}\n{}\n{:?}\n{:?}\n{:?}\n{:?}", s, m, st, st2, dq, bx, hp.into_sorted_vec(), ll);
    let mut ext = vec![0]; ext.extend(v.iter().filter(|&&x| x > 4)); println!("{:?}", ext);
    let n: u64 = (1..=20u64).product(); println!("{}", n);
    let f: f64 = [0.1, 0.2, 0.3].iter().sum(); println!("{}", f);
    let e: i32 = Vec::<i32>::new().into_iter().sum(); println!("{}", e);
    let p: i32 = Vec::<i32>::new().into_iter().product(); println!("{}", p);
    let mx = Vec::<i32>::new().into_iter().max(); println!("{:?}", mx);
    let cnt = v.iter().filter(|&&x| x == 1).count(); println!("{}", cnt);
    let strings: Vec<String> = v.iter().map(ToString::to_string).collect(); println!("{:?}", strings);
    let total_len: usize = strings.iter().map(String::len).sum(); println!("{}", total_len);
    let nested: Vec<Vec<i32>> = (1..4).map(|i| (0..i).collect()).collect(); println!("{:?}", nested);
    let o: Option<Vec<i32>> = ["1", "2"].iter().map(|s| s.parse().ok()).collect(); println!("{:?}", o);
    let r: Result<i32, String> = ["1", "2"].iter().map(|s| s.parse::<i32>().map_err(|e| e.to_string())).sum(); println!("{:?}", r);
    let mut a2 = [0; 5]; for (d, s) in a2.iter_mut().zip(v.iter()) { *d = *s * 2; } println!("{:?}", a2);
    let arr: [i32; 3] = core::array::from_fn(|i| (i * i) as i32); println!("{:?}", arr);
    let mapped = [1, 2, 3].map(|x| x as f32 / 2.0); println!("{:?}", mapped);
    println!("{:?}", v.iter().max().into_iter().chain(v.iter().min()).collect::<Vec<_>>());
}
