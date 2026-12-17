fn main() { let _: Result<i32, ()> = vec![Ok::<String, ()>(String::new())].into_iter().sum(); }
