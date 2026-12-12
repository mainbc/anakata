use crate::g::G;
use std::io::{stdin, stdout, Write};

pub struct M {
    g: G,
    p: [i64; 4],
    v: [i64; 4],
    s: Vec<i64>,
    q: bool,
}

impl M {
    pub fn new(g: G) -> M {
        M { g, p: [0; 4], v: [1, 0, 0, 0], s: vec![], q: false }
    }

    fn o(&mut self) -> i64 {
        self.s.pop().unwrap_or(0)
    }

    fn t(&mut self, a: usize, n: i64) {
        self.v = [0; 4];
        self.v[a] = n
    }

    fn f(&mut self, a: usize) {
        let n = if self.o() == 0 { 1 } else { -1 };
        self.t(a, n)
    }

    pub fn go(&mut self) {
        let mut w = stdout().lock();
        loop {
            let c = self.g.get(self.p);
            if self.q {
                if c == b'"' { self.q = false } else { self.s.push(c as i64) }
            } else {
                match c {
                    b'>' => self.t(0, 1),
                    b'<' => self.t(0, -1),
                    b'v' => self.t(1, 1),
                    b'^' => self.t(1, -1),
                    b'u' => self.t(2, 1),
                    b'd' => self.t(2, -1),
                    b'a' => self.t(3, 1),
                    b'k' => self.t(3, -1),
                    b'0'..=b'9' => self.s.push((c - 48) as i64),
                    b'+' | b'-' | b'*' | b'/' | b'%' => {
                        let y = self.o();
                        let x = self.o();
                        self.s.push(match c {
                            b'+' => x.wrapping_add(y),
                            b'-' => x.wrapping_sub(y),
                            b'*' => x.wrapping_mul(y),
                            b'/' => x.checked_div(y).unwrap_or(0),
                            _ => x.checked_rem(y).unwrap_or(0),
                        })
                    }
                    b':' => {
                        let x = self.o();
                        self.s.push(x);
                        self.s.push(x)
                    }
                    b'\\' => {
                        let y = self.o();
                        let x = self.o();
                        self.s.push(y);
                        self.s.push(x)
                    }
                    b'$' => {
                        self.o();
                    }
                    b'!' => {
                        let x = self.o();
                        self.s.push((x == 0) as i64)
                    }
                    b'_' => self.f(0),
                    b'|' => self.f(1),
                    b'~' => self.f(2),
                    b'#' => self.f(3),
                    b'.' => {
                        let x = self.o();
                        write!(w, "{} ", x).ok();
                    }
                    b',' => {
                        let x = self.o();
                        write!(w, "{}", x as u8 as char).ok();
                    }
                    b'&' => {
                        w.flush().ok();
                        let mut l = String::new();
                        stdin().read_line(&mut l).ok();
                        self.s.push(l.trim().parse().unwrap_or(0))
                    }
                    b'"' => self.q = true,
                    b'g' => {
                        let h = self.o();
                        let z = self.o();
                        let y = self.o();
                        let x = self.o();
                        let r = self.g.get([x, y, z, h]) as i64;
                        self.s.push(r)
                    }
                    b'p' => {
                        let v = self.o();
                        let h = self.o();
                        let z = self.o();
                        let y = self.o();
                        let x = self.o();
                        self.g.put([x, y, z, h], v as u8)
                    }
                    b'@' => {
                        w.flush().ok();
                        return;
                    }
                    _ => {}
                }
            }
            for i in 0..4 {
                self.p[i] += self.v[i]
            }
        }
    }
}
