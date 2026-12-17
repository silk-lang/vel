fn main() {
    let mut v: Vec<i32> = (1..=10).collect();
    let d: Vec<i32> = v.drain(2..5).collect();
    println!("{:?} {:?}", v, d);
    let s: Vec<i32> = v.splice(1..3, [100, 200, 300]).collect();
    println!("{:?} {:?}", v, s);
    v.insert(0, -1); let rm = v.remove(1); println!("{:?} {}", v, rm);
    println!("{}", v.swap_remove(0)); println!("{:?}", v);
    v.truncate(4); println!("{:?}", v);
    v.extend_from_slice(&[7, 7]); println!("{:?}", v);
    v.extend(vec![8].iter()); println!("{:?}", v);
    let t = v.split_off(3); println!("{:?} {:?}", v, t);
    let mut a = vec![1, 2]; let mut b = vec![3]; a.append(&mut b); println!("{:?} {:?}", a, b);
    println!("{:?}", [1, 2, 3, 4, 5].windows(2).map(|w| w[0] + w[1]).collect::<Vec<_>>());
    println!("{:?}", [1, 2, 3, 4, 5].chunks(2).collect::<Vec<_>>());
    println!("{:?}", [1, 2, 3, 4, 5].chunks_exact(2).collect::<Vec<_>>());
    println!("{:?}", [1, 2, 3, 4, 5].rchunks(2).collect::<Vec<_>>());
    println!("{:?}", [1, 2, 3, 4, 5].split(|x| x % 2 == 0).collect::<Vec<_>>());
    println!("{:?}", [1, 2, 3].iter().rev().collect::<Vec<_>>());
    println!("{:?} {:?}", [1, 2, 3].first(), [0u8; 0].last());
    println!("{:?}", [1, 2, 3].split_first());
    println!("{:?}", [1, 2, 3].split_last());
    println!("{:?}", [3, 1, 2].concat_check());
    let mut m = [[0; 3]; 2]; m[1][2] = 5; println!("{:?}", m);
    println!("{:?}", m.concat());
    println!("{:?}", vec![vec![1], vec![2, 3]].into_iter().flatten().collect::<Vec<_>>());
    let mut arr = [5, 4, 3, 2, 1];
    arr[1..4].sort(); println!("{:?}", arr);
    arr.fill(9); println!("{:?}", arr);
    let mut c = vec![0; 3]; c.copy_from_slice(&[1, 2, 3]); println!("{:?}", c);
    c.resize(5, -1); println!("{:?}", c);
    c.resize_with(6, Default::default); println!("{:?}", c);
    println!("{:?}", c.iter().position(|&x| x == -1));
    println!("{:?}", c.iter().rposition(|&x| x == -1));
    println!("{}", c.starts_with(&[1, 2]));
    println!("{:?}", vec![1; 3] == [1, 1, 1]);
    println!("{:?}", c.repeat(2).len());
    let (l, r) = c.split_at_mut(2); l[0] = r[0]; println!("{:?}", c);
    println!("{:?}", c.iter().copied().reduce(|a, b| a.max(b)));
    let mut it = c.chunks_mut(4); it.next().unwrap()[0] = 42; println!("{:?}", c);
    let boxed: Box<[i32]> = c.into_boxed_slice(); println!("{}", boxed.len());
    let vv = Vec::from([1u8, 2]); println!("{:?}", vv);
    println!("{:?}", vec![1, 2, 3].iter().sum::<i32>());
    let mut dd = vec![3, 3, 1]; dd.dedup(); println!("{:?}", dd);
}
trait CC { fn concat_check(&self) -> usize; }
impl CC for [i32; 3] { fn concat_check(&self) -> usize { self.len() } }
