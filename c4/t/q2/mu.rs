use std::ops::Mul;
#[derive(Debug, Clone, Copy)] struct V(f64, f64);
impl Mul<V> for f64 { type Output = V; fn mul(self, v: V) -> V { V(self * v.0, self * v.1) } }
impl Mul<f64> for V { type Output = V; fn mul(self, k: f64) -> V { V(self.0 * k, self.1 * k) } }
impl Mul<V> for V { type Output = f64; fn mul(self, o: V) -> f64 { self.0 * o.0 + self.1 * o.1 } }
fn main() { let v = V(1.0, 2.0); println!("{:?} {:?} {} {}", 0.5 * v, v * 2.0, v * v, 2.0 * 3.0); let w = 0.5 * v * 4.0; println!("{:?}", w); }
