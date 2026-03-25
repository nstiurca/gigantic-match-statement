fn main() {
    let seed: u64 = 12345;
    let mut rng = LcgRng::new(seed);
    
    for _ in 0..300 {
        let val = (rng.next_u32() % 100) as i64;
        println!("{}", val);
    }
}

struct LcgRng {
    state: u64,
}

impl LcgRng {
    fn new(seed: u64) -> Self {
        Self { state: seed }
    }

    fn next_u32(&mut self) -> u32 {
        self.state = self.state.wrapping_mul(6364136223846793005).wrapping_add(1);
        ((self.state >> 32) & 0xFFFFFFFF) as u32
    }
}
