fn main() {
    let a = [1, 2, 3];
    let (l, r): (Vec<_>, Vec<_>) = a.iter().map(|&x| (x, x * x)).unzip();
    println!("{:?} {:?}", l, r);
    let (s, t): (String, Vec<u8>) = vec![('a', 1u8), ('b', 2)].into_iter().unzip();
    println!("{} {:?}", s, t);
    println!("{:?}", vec![Ok::<i32, ()>(1), Ok(3)].into_iter().sum::<Result<i32, ()>>());
    println!("{:?}", vec![Ok(1), Err("bad"), Ok(3)].into_iter().sum::<Result<i64, &str>>());
    println!("{:?}", vec![Some(2u8), Some(5)].into_iter().product::<Option<u8>>());
    println!("{:?}", vec![Some(2.5f32), None].into_iter().sum::<Option<f32>>());
    let mut seen = 0;
    let r: Result<i32, i32> = [Ok(1), Err(2), Ok(3)].iter().map(|x| { seen += 1; *x }).product();
    println!("{:?} {}", r, seen);
    let e: Vec<f32> = vec![];
    println!("{:?} {:?}", e.iter().sum::<f32>(), e.into_iter().sum::<f32>());
    println!("{:?}", [3, 1, 3, 1].iter().enumerate().max_by_key(|(_, &v)| v));
}
