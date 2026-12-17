struct W; impl W { const ON: bool = true; }
fn main() { let b = true; match b { W::ON => {} } }
