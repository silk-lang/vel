fn main() { let _ = vec![1, 2].into_iter().unzip::<i32, i32, Vec<i32>, Vec<i32>>(); }
