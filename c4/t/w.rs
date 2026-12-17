enum V {} fn main(){ let r: Option<V> = None; match r { None => {}, Some(_) => {} } match r { None => {}, Some(v) => match v {} } }
