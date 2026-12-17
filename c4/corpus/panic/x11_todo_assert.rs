fn main() { let a = 1; let b = std::hint::black_box(2); assert!(a < b, "ok"); assert_eq!(a + 1, b); assert_ne!(a, b); assert_eq!(a * 3, b, "values differ: {} vs {}", a, b); }
