use std::mem;
#[derive(Debug, Default)] struct S { a: Vec<i32>, b: String }
fn main() {
    let mut a = 1; let mut b = 2; mem::swap(&mut a, &mut b); println!("{a} {b}");
    let mut v = vec![1, 2]; let old = mem::take(&mut v); println!("{:?} {:?}", old, v);
    let mut s = S { a: vec![9], b: "x".into() }; let prev = mem::replace(&mut s.b, "y".into()); println!("{prev} {:?}", s);
    let t = mem::take(&mut s); println!("{:?} {:?}", t, s);
    println!("{} {} {}", mem::size_of::<u64>(), mem::size_of::<Option<Box<u8>>>(), mem::size_of::<(u8, u32)>());
    println!("{} {}", mem::size_of::<Option<u32>>(), mem::align_of::<u64>());
    println!("{} {}", mem::size_of::<[u16; 5]>(), mem::size_of::<()>());
    println!("{}", mem::size_of::<Option<std::num::NonZeroU32>>());
    let x = mem::ManuallyDrop::new(String::from("md")); println!("{}", *x);
    let mut opt = Some(3); let taken = opt.take(); println!("{:?} {:?}", taken, opt);
    let mut o2 = Some(4); let r = o2.replace(5); println!("{:?} {:?}", r, o2);
    let mut o3: Option<i32> = None; *o3.get_or_insert(1) += 10; println!("{:?}", o3);
    let mut o4: Option<Vec<i32>> = None; o4.get_or_insert_with(Vec::new).push(1); println!("{:?}", o4);
    println!("{:?}", Some(2).filter(|x| x % 2 == 1).or(Some(9)).xor(None::<i32>));
    println!("{:?}", Some(1).zip(Some("a")).map(|(a, b)| format!("{a}{b}")));
    println!("{:?}", Some(5).and_then(|x| if x > 3 { Some(x * 2) } else { None }));
    println!("{:?}", None::<i32>.map_or_else(|| -1, |x| x));
    println!("{:?}", Ok::<i32, String>(3).and_then(|x| Err::<i32, String>(format!("e{x}"))));
    println!("{:?}", Err::<i32, &str>("bad").or_else(|e| Ok::<i32, &str>(e.len() as i32)));
    println!("{:?}", Ok::<i32, &str>(1).map_err(|e| e.len()).map(|x| x + 1));
    println!("{:?} {:?}", Ok::<i32, &str>(1).ok(), Err::<i32, &str>("x").err());
    println!("{:?}", Some(Ok::<i32, &str>(1)).transpose());
    println!("{:?}", Some(Some(1)).flatten());
    println!("{}", Some(3).is_some_and(|x| x > 2));
    println!("{:?}", Some(4).as_ref().map(|x| *x + 1));
    println!("{:?}", Ok::<u8, u8>(2).unwrap_or_else(|e| e * 10));
    println!("{:?}", "5".parse::<i32>().iter().next());
    println!("{:?}", Some(vec![1]).unwrap_or_default());
    println!("{:?}", None::<String>.unwrap_or_default());
    let words: Vec<&str> = vec![]; println!("{:?}", words.first().copied().unwrap_or("none"));
}
