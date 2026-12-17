struct D(&'static str);
fn main() { let arr = [D("a"), D("b")]; let [x, _] = arr; let [y, _] = arr; }
