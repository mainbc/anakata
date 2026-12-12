mod e;
mod g;
mod l;
mod m;
mod p;

fn main() {
    let a = std::env::args().nth(1).unwrap_or_else(|| {
        eprintln!("usage: anakata <file.ak | file.akg>");
        std::process::exit(2)
    });
    let s = std::fs::read_to_string(&a).unwrap_or_else(|e| {
        eprintln!("{a}: {e}");
        std::process::exit(1)
    });
    if a.ends_with(".akg") {
        m::M::new(g::G::new(&s)).go();
        return;
    }
    let r = std::thread::Builder::new()
        .stack_size(1 << 30)
        .spawn(move || {
            let t = l::lex(&s)?;
            let q = p::parse(t)?;
            e::run(&q)
        })
        .unwrap()
        .join()
        .unwrap();
    match r {
        Ok(c) => std::process::exit(c as i32),
        Err(m) => {
            eprintln!("{a}: {m}");
            std::process::exit(1)
        }
    }
}
