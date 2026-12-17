fn main() { println!("{:?}", vec![Ok::<i32, ()>(1), Ok(3)].into_iter().sum::<Result<i32, ()>>()); }
