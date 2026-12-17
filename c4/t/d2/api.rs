fn main() {
    let s = "  Héllo  Wörld!\t你好 \n x ";
    println!("{:?}", s.split_whitespace().rev().collect::<Vec<_>>());
    let mut it = s.split_whitespace(); println!("{:?} {:?} {:?}", it.next(), it.next_back(), it.collect::<Vec<_>>());
    println!("{:?}", "".split_whitespace().next_back());
    println!("{:?}", "a".split_whitespace().rev().collect::<Vec<_>>());
    let v = [1, 2, 3, 0, 4, 5, 0, 6, 0];
    println!("{:?}", v.rsplit(|x| *x == 0).collect::<Vec<_>>());
    println!("{:?}", v.rsplit(|x| *x == 0).rev().collect::<Vec<_>>());
    println!("{:?}", v.rsplitn(2, |x| *x == 0).collect::<Vec<_>>());
    println!("{:?}", v.rsplitn(3, |x| *x == 0).collect::<Vec<_>>());
    println!("{:?}", v.rsplitn(0, |x| *x == 0).collect::<Vec<_>>());
    println!("{:?}", [0u8; 0].rsplit(|x| *x == 0).collect::<Vec<_>>());
    let mut a = [1, 2, 3]; let mut b = [7, 8, 9]; a.swap_with_slice(&mut b); println!("{:?} {:?}", a, b);
    let mut c = vec![String::from("x"), String::from("y")]; let mut d = vec![String::from("p"), String::from("q")]; c[..1].swap_with_slice(&mut d[1..]); println!("{:?} {:?}", c, d);
    let mut e = [1, 2]; e.swap_with_slice(&mut [3]);
}
