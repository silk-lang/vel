fn main() { let mut v = vec![1]; v.remove(std::hint::black_box(3)); }
