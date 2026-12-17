fn main() { let mut fs: Vec<Box<dyn FnMut() -> i32>> = vec![]; let mut n = 0; fs.push(Box::new(move || { n += 1; n })); for f in fs.iter_mut() { println!("{}", f()); } }
