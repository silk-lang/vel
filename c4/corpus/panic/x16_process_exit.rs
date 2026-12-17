struct G;
impl Drop for G { fn drop(&mut self) { println!("never"); } }
fn main() { let _g = G; println!("exiting"); std::process::exit(3); }
