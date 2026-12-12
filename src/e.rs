use crate::p::*;
use std::collections::HashMap;
use std::io::{stdin, stdout, BufWriter, Read, Stdout, Write};

enum Fl {
    N,
    B,
    C,
    R(i64),
}

struct V<'a> {
    p: &'a Pr,
    g: HashMap<String, i64>,
    m: HashMap<[i64; 4], i64>,
    s: Vec<Vec<HashMap<String, i64>>>,
    o: BufWriter<Stdout>,
    d: usize,
}

fn bo(o: &str, x: i64, y: i64) -> Result<i64, String> {
    Ok(match o {
        "+" => x.wrapping_add(y),
        "-" => x.wrapping_sub(y),
        "*" => x.wrapping_mul(y),
        "/" | "%" => {
            if y == 0 {
                return Err("division by zero".into());
            }
            if o == "/" {
                x.wrapping_div(y)
            } else {
                x.wrapping_rem(y)
            }
        }
        "&" => x & y,
        "|" => x | y,
        "^" => x ^ y,
        "<<" => x.wrapping_shl(y as u32),
        ">>" => x.wrapping_shr(y as u32),
        "==" => (x == y) as i64,
        "!=" => (x != y) as i64,
        "<" => (x < y) as i64,
        ">" => (x > y) as i64,
        "<=" => (x <= y) as i64,
        ">=" => (x >= y) as i64,
        _ => return Err(format!("bad operator {o}")),
    })
}

pub fn run(p: &Pr) -> Result<i64, String> {
    let mut v = V {
        p,
        g: HashMap::new(),
        m: HashMap::new(),
        s: vec![],
        o: BufWriter::new(stdout()),
        d: 0,
    };
    let mut r = Ok(0);
    for s in &p.g {
        if let S::D(n, e) = s {
            match e.as_ref().map_or(Ok(0), |e| v.ev(e)) {
                Ok(x) => {
                    v.g.insert(n.clone(), x);
                }
                Err(e) => {
                    r = Err(e);
                    break;
                }
            }
        }
    }
    if r.is_ok() {
        r = v.ca("main", &[]);
    }
    v.o.flush().ok();
    r
}

impl<'a> V<'a> {
    fn gv(&self, n: &str) -> Result<i64, String> {
        if let Some(f) = self.s.last() {
            for c in f.iter().rev() {
                if let Some(x) = c.get(n) {
                    return Ok(*x);
                }
            }
        }
        self.g
            .get(n)
            .copied()
            .ok_or_else(|| format!("undefined variable {n}"))
    }

    fn sv(&mut self, n: &str, x: i64) -> Result<(), String> {
        if let Some(f) = self.s.last_mut() {
            for c in f.iter_mut().rev() {
                if let Some(y) = c.get_mut(n) {
                    *y = x;
                    return Ok(());
                }
            }
        }
        if let Some(y) = self.g.get_mut(n) {
            *y = x;
            return Ok(());
        }
        Err(format!("undefined variable {n}"))
    }

    fn ad(&mut self, i: &[E]) -> Result<[i64; 4], String> {
        let mut k = [0; 4];
        for (j, e) in i.iter().enumerate() {
            k[j] = self.ev(e)?;
        }
        Ok(k)
    }

    fn ev(&mut self, e: &E) -> Result<i64, String> {
        Ok(match e {
            E::N(n) => *n,
            E::S(_) => return Err("string literals are only allowed in puts".into()),
            E::V(n) => self.gv(n)?,
            E::M(i) => {
                let k = self.ad(i)?;
                *self.m.get(&k).unwrap_or(&0)
            }
            E::U(o, a) => {
                let x = self.ev(a)?;
                match *o {
                    "-" => x.wrapping_neg(),
                    "!" => (x == 0) as i64,
                    _ => !x,
                }
            }
            E::B(o, a, b) => {
                let x = self.ev(a)?;
                match *o {
                    "&&" => {
                        if x == 0 {
                            0
                        } else {
                            (self.ev(b)? != 0) as i64
                        }
                    }
                    "||" => {
                        if x != 0 {
                            1
                        } else {
                            (self.ev(b)? != 0) as i64
                        }
                    }
                    _ => {
                        let y = self.ev(b)?;
                        bo(o, x, y)?
                    }
                }
            }
            E::C(n, a) => self.ca(n, a)?,
        })
    }

    fn ca(&mut self, n: &str, a: &[E]) -> Result<i64, String> {
        let bi = match n {
            "putc" | "printi" | "exit" => Some(1),
            "puts" => Some(1),
            "getc" => Some(0),
            _ => None,
        };
        if let Some(k) = bi {
            if a.len() != k {
                return Err(format!("{n} expects {k} argument(s)"));
            }
            return match n {
                "puts" => match &a[0] {
                    E::S(s) => {
                        self.o.write_all(s.as_bytes()).ok();
                        Ok(0)
                    }
                    _ => Err("puts expects a string literal".into()),
                },
                "putc" => {
                    let x = self.ev(&a[0])?;
                    self.o.write_all(&[x as u8]).ok();
                    Ok(0)
                }
                "printi" => {
                    let x = self.ev(&a[0])?;
                    write!(self.o, "{x}").ok();
                    Ok(0)
                }
                "getc" => {
                    self.o.flush().ok();
                    let mut b = [0u8; 1];
                    Ok(match stdin().lock().read(&mut b) {
                        Ok(1) => b[0] as i64,
                        _ => -1,
                    })
                }
                _ => {
                    let x = self.ev(&a[0])?;
                    self.o.flush().ok();
                    std::process::exit(x as i32)
                }
            };
        }
        let p = self.p;
        let f = p
            .f
            .get(n)
            .ok_or_else(|| format!("undefined function {n}"))?;
        if f.a.len() != a.len() {
            return Err(format!("{n} expects {} argument(s)", f.a.len()));
        }
        let mut vs = vec![];
        for e in a {
            vs.push(self.ev(e)?);
        }
        if self.d >= 100000 {
            return Err("stack overflow".into());
        }
        self.d += 1;
        let mut h = HashMap::new();
        for (k, x) in f.a.iter().zip(vs) {
            h.insert(k.clone(), x);
        }
        self.s.push(vec![h]);
        let r = self.bk(&f.b);
        self.s.pop();
        self.d -= 1;
        Ok(match r? {
            Fl::R(x) => x,
            _ => 0,
        })
    }

    fn bk(&mut self, b: &[S]) -> Result<Fl, String> {
        self.s.last_mut().unwrap().push(HashMap::new());
        let mut r = Fl::N;
        for s in b {
            r = self.ex(s)?;
            if !matches!(r, Fl::N) {
                break;
            }
        }
        self.s.last_mut().unwrap().pop();
        Ok(r)
    }

    fn ex(&mut self, s: &S) -> Result<Fl, String> {
        match s {
            S::D(n, e) => {
                let x = match e {
                    Some(e) => self.ev(e)?,
                    None => 0,
                };
                self.s.last_mut().unwrap().last_mut().unwrap().insert(n.clone(), x);
                Ok(Fl::N)
            }
            S::A(l, o, e) => {
                let x = self.ev(e)?;
                match l {
                    L::V(n) => {
                        let y = if o.is_empty() { x } else { bo(o, self.gv(n)?, x)? };
                        self.sv(n, y)?;
                    }
                    L::M(i) => {
                        let k = self.ad(i)?;
                        let y = if o.is_empty() {
                            x
                        } else {
                            bo(o, *self.m.get(&k).unwrap_or(&0), x)?
                        };
                        self.m.insert(k, y);
                    }
                }
                Ok(Fl::N)
            }
            S::X(e) => {
                self.ev(e)?;
                Ok(Fl::N)
            }
            S::I(c, a, b) => {
                if self.ev(c)? != 0 {
                    self.ex(a)
                } else if let Some(b) = b {
                    self.ex(b)
                } else {
                    Ok(Fl::N)
                }
            }
            S::W(c, b) => {
                while self.ev(c)? != 0 {
                    match self.ex(b)? {
                        Fl::B => break,
                        Fl::R(x) => return Ok(Fl::R(x)),
                        _ => {}
                    }
                }
                Ok(Fl::N)
            }
            S::F(a, c, d, b) => {
                self.s.last_mut().unwrap().push(HashMap::new());
                if let Some(a) = a {
                    self.ex(a)?;
                }
                loop {
                    if let Some(c) = c {
                        if self.ev(c)? == 0 {
                            break;
                        }
                    }
                    match self.ex(b)? {
                        Fl::B => break,
                        Fl::R(x) => {
                            self.s.last_mut().unwrap().pop();
                            return Ok(Fl::R(x));
                        }
                        _ => {}
                    }
                    if let Some(d) = d {
                        self.ex(d)?;
                    }
                }
                self.s.last_mut().unwrap().pop();
                Ok(Fl::N)
            }
            S::R(e) => Ok(Fl::R(match e {
                Some(e) => self.ev(e)?,
                None => 0,
            })),
            S::Br => Ok(Fl::B),
            S::Co => Ok(Fl::C),
            S::Bl(b) => self.bk(b),
        }
    }
}
