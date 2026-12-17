fn main() { let w: Option<String> = None; let f = move || match w { Some(s) if s.len() > 2 => s.len(), Some(_) => 1, None => 0 }; f(); }
