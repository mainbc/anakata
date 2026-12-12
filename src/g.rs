pub struct G {
    d: [usize; 4],
    c: Vec<u8>,
}

impl G {
    pub fn new(s: &str) -> G {
        let mut b: Vec<Vec<Vec<&str>>> = vec![vec![vec![]]];
        for l in s.lines() {
            let l = l.trim_end();
            if l == "---" {
                b.last_mut().unwrap().push(vec![])
            } else if l == "===" {
                b.push(vec![vec![]])
            } else {
                b.last_mut().unwrap().last_mut().unwrap().push(l)
            }
        }
        let w = b.len();
        let z = b.iter().map(Vec::len).max().unwrap();
        let y = b.iter().flatten().map(Vec::len).max().unwrap().max(1);
        let x = b.iter().flatten().flatten().map(|r| r.len()).max().unwrap().max(1);
        let mut g = G { d: [x, y, z, w], c: vec![32; x * y * z * w] };
        for (i, p) in b.iter().enumerate() {
            for (j, q) in p.iter().enumerate() {
                for (k, r) in q.iter().enumerate() {
                    for (n, v) in r.bytes().enumerate() {
                        g.put([n as i64, k as i64, j as i64, i as i64], v)
                    }
                }
            }
        }
        g
    }

    fn i(&self, p: [i64; 4]) -> usize {
        let mut r = 0;
        for k in (0..4).rev() {
            r = r * self.d[k] + p[k].rem_euclid(self.d[k] as i64) as usize
        }
        r
    }

    pub fn get(&self, p: [i64; 4]) -> u8 {
        self.c[self.i(p)]
    }

    pub fn put(&mut self, p: [i64; 4], v: u8) {
        let i = self.i(p);
        self.c[i] = v
    }
}
