use crate::l::T;
use std::collections::HashMap;

#[derive(Debug)]
pub enum E {
    N(i64),
    S(String),
    V(String),
    M(Vec<E>),
    C(String, Vec<E>),
    U(&'static str, Box<E>),
    B(&'static str, Box<E>, Box<E>),
}

#[derive(Debug)]
pub enum L {
    V(String),
    M(Vec<E>),
}

#[derive(Debug)]
pub enum S {
    D(String, Option<E>),
    A(L, &'static str, E),
    X(E),
    I(E, Box<S>, Option<Box<S>>),
    W(E, Box<S>),
    F(Option<Box<S>>, Option<E>, Option<Box<S>>, Box<S>),
    R(Option<E>),
    Br,
    Co,
    Bl(Vec<S>),
}

pub struct Fu {
    pub a: Vec<String>,
    pub b: Vec<S>,
}

pub struct Pr {
    pub f: HashMap<String, Fu>,
    pub g: Vec<S>,
}

static Z: T = T::Z;

struct Q {
    t: Vec<(T, usize)>,
    i: usize,
}

fn prec(o: &str) -> Option<u8> {
    Some(match o {
        "||" => 1,
        "&&" => 2,
        "|" => 3,
        "^" => 4,
        "&" => 5,
        "==" | "!=" => 6,
        "<" | ">" | "<=" | ">=" => 7,
        "<<" | ">>" => 8,
        "+" | "-" => 9,
        "*" | "/" | "%" => 10,
        _ => return None,
    })
}

pub fn parse(t: Vec<(T, usize)>) -> Result<Pr, String> {
    let mut q = Q { t, i: 0 };
    let mut f = HashMap::new();
    let mut g = vec![];
    while *q.pk() != T::Z {
        q.ty()?;
        let n = q.id()?;
        if q.ac("(") {
            let mut a = vec![];
            if !q.ac(")") {
                loop {
                    q.ty()?;
                    a.push(q.id()?);
                    if q.ac(")") {
                        break;
                    }
                    q.ex(",")?;
                }
            }
            q.ex("{")?;
            let b = q.bl()?;
            f.insert(n, Fu { a, b });
        } else {
            let e = if q.ac("=") { Some(q.e()?) } else { None };
            q.ex(";")?;
            g.push(S::D(n, e));
        }
    }
    Ok(Pr { f, g })
}

impl Q {
    fn pk(&self) -> &T {
        self.t.get(self.i).map(|x| &x.0).unwrap_or(&Z)
    }

    fn er(&self, m: &str) -> String {
        let n = self
            .t
            .get(self.i)
            .or(self.t.last())
            .map(|x| x.1)
            .unwrap_or(1);
        format!("line {n}: {m}")
    }

    fn ac(&mut self, p: &str) -> bool {
        if let T::P(x) = self.pk() {
            if *x == p {
                self.i += 1;
                return true;
            }
        }
        false
    }

    fn kw(&mut self, k: &str) -> bool {
        if let T::I(x) = self.pk() {
            if x == k {
                self.i += 1;
                return true;
            }
        }
        false
    }

    fn ex(&mut self, p: &str) -> Result<(), String> {
        if self.ac(p) {
            Ok(())
        } else {
            Err(self.er(&format!("expected '{p}'")))
        }
    }

    fn id(&mut self) -> Result<String, String> {
        if let T::I(x) = self.pk().clone() {
            self.i += 1;
            return Ok(x);
        }
        Err(self.er("expected a name"))
    }

    fn ty(&mut self) -> Result<(), String> {
        if self.kw("int") || self.kw("void") {
            Ok(())
        } else {
            Err(self.er("expected a type"))
        }
    }

    fn bl(&mut self) -> Result<Vec<S>, String> {
        let mut v = vec![];
        while !self.ac("}") {
            if *self.pk() == T::Z {
                return Err(self.er("missing '}'"));
            }
            v.push(self.st()?);
        }
        Ok(v)
    }

    fn st(&mut self) -> Result<S, String> {
        if self.ac("{") {
            return Ok(S::Bl(self.bl()?));
        }
        if self.kw("int") {
            let n = self.id()?;
            let e = if self.ac("=") { Some(self.e()?) } else { None };
            self.ex(";")?;
            return Ok(S::D(n, e));
        }
        if self.kw("if") {
            self.ex("(")?;
            let c = self.e()?;
            self.ex(")")?;
            let a = self.st()?;
            let b = if self.kw("else") { Some(Box::new(self.st()?)) } else { None };
            return Ok(S::I(c, Box::new(a), b));
        }
        if self.kw("while") {
            self.ex("(")?;
            let c = self.e()?;
            self.ex(")")?;
            let b = self.st()?;
            return Ok(S::W(c, Box::new(b)));
        }
        if self.kw("for") {
            self.ex("(")?;
            let a = if self.ac(";") {
                None
            } else if self.kw("int") {
                let n = self.id()?;
                let e = if self.ac("=") { Some(self.e()?) } else { None };
                self.ex(";")?;
                Some(Box::new(S::D(n, e)))
            } else {
                let s = self.si()?;
                self.ex(";")?;
                Some(Box::new(s))
            };
            let c = if self.ac(";") {
                None
            } else {
                let e = self.e()?;
                self.ex(";")?;
                Some(e)
            };
            let d = if self.ac(")") {
                None
            } else {
                let s = self.si()?;
                self.ex(")")?;
                Some(Box::new(s))
            };
            let b = self.st()?;
            return Ok(S::F(a, c, d, Box::new(b)));
        }
        if self.kw("return") {
            if self.ac(";") {
                return Ok(S::R(None));
            }
            let e = self.e()?;
            self.ex(";")?;
            return Ok(S::R(Some(e)));
        }
        if self.kw("break") {
            self.ex(";")?;
            return Ok(S::Br);
        }
        if self.kw("continue") {
            self.ex(";")?;
            return Ok(S::Co);
        }
        let s = self.si()?;
        self.ex(";")?;
        Ok(s)
    }

    fn ix(&mut self) -> Result<Vec<E>, String> {
        let mut v = vec![];
        loop {
            v.push(self.e()?);
            if self.ac("]") {
                break;
            }
            self.ex(",")?;
        }
        if v.len() > 4 {
            return Err(self.er("at most 4 indices"));
        }
        Ok(v)
    }

    fn si(&mut self) -> Result<S, String> {
        let k = self.i;
        let nx = self.t.get(self.i + 1).map(|x| x.0.clone());
        let l = match (self.pk().clone(), nx) {
            (T::I(n), Some(T::P("["))) if n == "m" => {
                self.i += 2;
                Some(L::M(self.ix()?))
            }
            (T::I(n), _) if n != "m" => {
                self.i += 1;
                Some(L::V(n))
            }
            _ => None,
        };
        if let Some(l) = l {
            if let T::P(o) = self.pk().clone() {
                let r = match o {
                    "=" => Some(""),
                    "+=" => Some("+"),
                    "-=" => Some("-"),
                    "*=" => Some("*"),
                    "/=" => Some("/"),
                    "%=" => Some("%"),
                    _ => None,
                };
                if let Some(r) = r {
                    self.i += 1;
                    let e = self.e()?;
                    return Ok(S::A(l, r, e));
                }
                if o == "++" || o == "--" {
                    self.i += 1;
                    return Ok(S::A(l, if o == "++" { "+" } else { "-" }, E::N(1)));
                }
            }
        }
        self.i = k;
        Ok(S::X(self.e()?))
    }

    fn e(&mut self) -> Result<E, String> {
        self.bi(1)
    }

    fn bi(&mut self, mp: u8) -> Result<E, String> {
        let mut l = self.un()?;
        loop {
            let (o, p) = match self.pk() {
                T::P(o) => match prec(o) {
                    Some(p) if p >= mp => (*o, p),
                    _ => break,
                },
                _ => break,
            };
            self.i += 1;
            let r = self.bi(p + 1)?;
            l = E::B(o, Box::new(l), Box::new(r));
        }
        Ok(l)
    }

    fn un(&mut self) -> Result<E, String> {
        if let T::P(o) = self.pk().clone() {
            if o == "-" || o == "!" || o == "~" {
                self.i += 1;
                let e = self.un()?;
                return Ok(E::U(o, Box::new(e)));
            }
        }
        self.pm()
    }

    fn pm(&mut self) -> Result<E, String> {
        match self.pk().clone() {
            T::N(n) => {
                self.i += 1;
                Ok(E::N(n))
            }
            T::S(s) => {
                self.i += 1;
                Ok(E::S(s))
            }
            T::P("(") => {
                self.i += 1;
                let e = self.e()?;
                self.ex(")")?;
                Ok(e)
            }
            T::I(n) => {
                self.i += 1;
                if n == "m" && self.ac("[") {
                    return Ok(E::M(self.ix()?));
                }
                if self.ac("(") {
                    let mut a = vec![];
                    if !self.ac(")") {
                        loop {
                            a.push(self.e()?);
                            if self.ac(")") {
                                break;
                            }
                            self.ex(",")?;
                        }
                    }
                    return Ok(E::C(n, a));
                }
                Ok(E::V(n))
            }
            _ => Err(self.er("unexpected token")),
        }
    }
}
