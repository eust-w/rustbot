//! CPython's `random.Random`: MT19937 with the same seeding and the same draws.

#[derive(Clone)]
pub struct Random {
    state: [u32; 624],
    index: usize,
}

impl Random {
    /// `Random(n)` for an integer seed; the sign is ignored, as in CPython.
    pub fn from_int(seed: i64) -> Random {
        let n = seed.unsigned_abs();
        let key = [n as u32, (n >> 32) as u32];
        Random::from_key(if key[1] == 0 { &key[..1] } else { &key })
    }

    pub fn from_key(key: &[u32]) -> Random {
        let mut mt = [0u32; 624];
        mt[0] = 19650218;
        for i in 1..624 {
            mt[i] = 1812433253u32.wrapping_mul(mt[i - 1] ^ (mt[i - 1] >> 30)).wrapping_add(i as u32);
        }
        let (mut i, mut j) = (1, 0);
        for _ in 0..key.len().max(624) {
            mt[i] = (mt[i] ^ (mt[i - 1] ^ (mt[i - 1] >> 30)).wrapping_mul(1664525)).wrapping_add(key[j]).wrapping_add(j as u32);
            i += 1;
            j = (j + 1) % key.len();
            if i >= 624 {
                mt[0] = mt[623];
                i = 1;
            }
        }
        for _ in 0..623 {
            mt[i] = (mt[i] ^ (mt[i - 1] ^ (mt[i - 1] >> 30)).wrapping_mul(1566083941)).wrapping_sub(i as u32);
            i += 1;
            if i >= 624 {
                mt[0] = mt[623];
                i = 1;
            }
        }
        mt[0] = 0x8000_0000;
        Random { state: mt, index: 624 }
    }

    fn next(&mut self) -> u32 {
        if self.index >= 624 {
            for k in 0..624 {
                let y = (self.state[k] & 0x8000_0000) | (self.state[(k + 1) % 624] & 0x7fff_ffff);
                self.state[k] = self.state[(k + 397) % 624] ^ (y >> 1) ^ if y & 1 == 1 { 0x9908_b0df } else { 0 };
            }
            self.index = 0;
        }
        let mut y = self.state[self.index];
        self.index += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^ (y >> 18)
    }

    pub fn random(&mut self) -> f64 {
        let a = (self.next() >> 5) as f64;
        let b = (self.next() >> 6) as f64;
        (a * 67108864.0 + b) / 9007199254740992.0
    }

    pub fn getrandbits(&mut self, k: u32) -> u64 {
        if k == 0 {
            return 0;
        }
        if k <= 32 {
            return (self.next() >> (32 - k)) as u64;
        }
        let low = self.next() as u64;
        low | ((self.next() >> (64 - k.min(64))) as u64) << 32
    }

    /// A number below `n`, drawn by rejection.
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        let k = usize::BITS - n.leading_zeros();
        loop {
            let r = self.getrandbits(k) as usize;
            if r < n {
                return r;
            }
        }
    }

    /// The positions `sample(population, k)` takes from a population of `n`.
    pub fn sample(&mut self, n: usize, k: usize) -> Vec<usize> {
        let mut size = 21;
        if k > 5 {
            let mut p = 1;
            while p < k * 3 {
                p *= 4;
            }
            size += p;
        }
        if n <= size {
            let mut pool: Vec<usize> = (0..n).collect();
            (0..k)
                .map(|i| {
                    let j = self.below(n - i);
                    let taken = pool[j];
                    pool[j] = pool[n - i - 1];
                    taken
                })
                .collect()
        } else {
            let mut out: Vec<usize> = Vec::with_capacity(k);
            for _ in 0..k {
                let mut j = self.below(n);
                while out.contains(&j) {
                    j = self.below(n);
                }
                out.push(j);
            }
            out
        }
    }
}
