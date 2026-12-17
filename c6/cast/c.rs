fn main() { let f = Box::new(|x: u32| x + 1) as Box<dyn Fn(u32) -> u32>; let g = &|| 3 as &dyn Fn() -> i32; println!("{}", f(1)); }
