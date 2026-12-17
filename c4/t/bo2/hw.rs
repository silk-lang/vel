fn main(){ let v: Vec<i32> = (1..5).collect(); println!("{}", v.iter().map(|x| x * 2).sum::<i32>()); }
