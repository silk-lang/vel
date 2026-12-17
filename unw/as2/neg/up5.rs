fn need_unpin<F: Unpin>(_f: &F) {}
fn main() { let f = async { 1 }; need_unpin(&f); }
