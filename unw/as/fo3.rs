struct D(&'static str);
impl Drop for D { fn drop(&mut self) { println!("drop {}", self.0); } }
struct P { x: D, y: D, z: D }
fn call<F: FnOnce()>(f: F) { f(); println!("after call"); }
fn main() {
    let p = P { x: D("px"), y: D("py"), z: D("pz") };
    let q = D("q");
    call(move || { let _a = &p.z; let _b = &q; let _c = &p.x; });
    println!("--");
    let p2 = P { x: D("px2"), y: D("py2"), z: D("pz2") };
    let q2 = D("q2");
    let f = move || { let _b = &q2; let _a = &p2.y; let _c = &p2.x; };
    drop(f);
    println!("end");
}
