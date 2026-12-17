fn main() { let v = (0..5).zip(5..).map(|(a, b)| a * b).collect::<Vec<String>>(); }
