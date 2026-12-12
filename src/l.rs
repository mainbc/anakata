#[derive(Clone, Debug, PartialEq)]
pub enum T {
    N(i64),
    S(String),
    I(String),
    P(&'static str),
    Z,
}

const P: &[&str] = &[
    "<=", ">=", "==", "!=", "&&", "||", "<<", ">>", "+=", "-=", "*=", "/=", "%=", "++", "--",
    "+", "-", "*", "/", "%", "<", ">", "=", "!", "~", "&", "|", "^", "(", ")", "{", "}", "[",
    "]", ",", ";",
];

fn x(c: u8) -> u8 {
    match c {
        b'n' => 10,
        b't' => 9,
        b'r' => 13,
        b'0' => 0,
        c => c,
    }
}

pub fn lex(s: &str) -> Result<Vec<(T, usize)>, String> {
    let b = s.as_bytes();
    let mut i = 0;
    let mut n = 1;
    let mut o = vec![];
    while i < b.len() {
        let c = b[i];
        if c == b'\n' {
            n += 1;
            i += 1;
        } else if c.is_ascii_whitespace() {
            i += 1;
        } else if c.is_ascii_digit() {
            let mut j = i;
            while j < b.len() && b[j].is_ascii_alphanumeric() {
                j += 1;
            }
            let t = &s[i..j];
            let v = match t.strip_prefix("0x") {
                Some(h) => i64::from_str_radix(h, 16),
                None => t.parse(),
            }
            .map_err(|_| format!("line {n}: bad number {t}"))?;
            o.push((T::N(v), n));
            i = j;
        } else if c.is_ascii_alphabetic() || c == b'_' {
            let mut j = i;
            while j < b.len() && (b[j].is_ascii_alphanumeric() || b[j] == b'_') {
                j += 1;
            }
            o.push((T::I(s[i..j].to_string()), n));
            i = j;
        } else if c == b'\'' {
            let (v, k) = match (b.get(i + 1), b.get(i + 2)) {
                (Some(b'\\'), Some(&e)) => (x(e), 3),
                (Some(&e), _) => (e, 2),
                _ => return Err(format!("line {n}: bad character literal")),
            };
            if b.get(i + k) != Some(&b'\'') {
                return Err(format!("line {n}: bad character literal"));
            }
            o.push((T::N(v as i64), n));
            i += k + 1;
        } else if c == b'"' {
            let mut v = vec![];
            i += 1;
            loop {
                match b.get(i) {
                    None | Some(b'\n') => return Err(format!("line {n}: unterminated string")),
                    Some(b'"') => break,
                    Some(b'\\') => {
                        v.push(x(*b.get(i + 1).unwrap_or(&b'\\')));
                        i += 2;
                    }
                    Some(&e) => {
                        v.push(e);
                        i += 1;
                    }
                }
            }
            i += 1;
            o.push((T::S(String::from_utf8_lossy(&v).into_owned()), n));
        } else {
            match P.iter().find(|p| b[i..].starts_with(p.as_bytes())) {
                Some(p) => {
                    o.push((T::P(p), n));
                    i += p.len();
                }
                None => return Err(format!("line {n}: unexpected character '{}'", c as char)),
            }
        }
    }
    Ok(o)
}
