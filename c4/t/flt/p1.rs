fn main() {
    let xs = [0.3f64, -1.7, 2.0, 1e-8, 100.0, -0.0];
    for x in xs {
        println!("{} {} {} {} {} {}", x.exp(), x.exp2(), x.abs().ln(), x.abs().log2(), x.abs().log10(), x.abs().sqrt());
        println!("{} {} {} {} {} {}", x.sin(), x.cos(), x.tan(), (x / 200.0).asin(), (x / 200.0).acos(), x.atan());
        println!("{} {} {} {} {} {}", x.sinh(), x.cosh(), x.tanh(), x.exp_m1(), x.abs().ln_1p(), x.powf(1.5));
        println!("{} {} {} {:?}", x.hypot(3.0), x.atan2(-2.0), x.mul_add(3.0, 0.25), x.sin_cos());
        println!("{} {} {} {}", x.asinh(), (x.abs() + 1.0).acosh(), (x / 200.0).atanh(), x.abs().log(3.0));
        println!("{} {} {}", x.rem_euclid(0.7), x.div_euclid(0.7), x.recip());
    }
    let ys = [0.3f32, -1.7, 2.0, 100.0];
    for y in ys {
        println!("{} {} {} {} {} {}", y.exp(), y.abs().ln(), y.sin(), y.powf(0.5), y.hypot(1.5), y.atan2(1.0));
        println!("{} {} {} {} {}", y.mul_add(2.0, 1.0), y.asinh(), y.rem_euclid(-0.7), y.div_euclid(-0.7), y.recip());
    }
    println!("{} {}", (-1.0f64).acosh().is_nan(), 0.5f32.acosh().is_nan());
    println!("{}", f64::powf(2.0, 0.5));
    let f: fn(f64) -> f64 = f64::sqrt;
    let g: fn(f64) -> f64 = f64::exp;
    println!("{} {}", f(2.0), g(1.0));
    let v: Vec<f64> = vec![1.0, 2.0].into_iter().map(f64::ln).collect();
    println!("{:?}", v);
}
