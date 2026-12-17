struct V; impl std::ops::Mul<V> for f64 { type Output = f64; fn mul(self, _: V) -> f64 { self } } fn main() { let x: f32 = 2.0 * V; }
