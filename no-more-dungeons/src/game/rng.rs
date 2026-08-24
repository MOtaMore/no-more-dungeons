use serde::{Serialize, Deserialize};

/// Simple xorshift64 RNG — no external dependency needed.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Rng {
    state: u64,
}

impl Rng {
    pub fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 1 } else { seed },
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_time() -> Self {
        let seed = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos() as u64;
        Self::new(seed)
    }

    #[cfg(target_arch = "wasm32")]
    pub fn from_time() -> Self {
        let seed = (js_sys::Math::random() * u64::MAX as f64) as u64;
        Self::new(seed)
    }

    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    pub fn state(&self) -> u64 {
        self.state
    }

    /// Inclusive range [min, max].
    pub fn range(&mut self, min: i32, max: i32) -> i32 {
        if min >= max {
            return min;
        }
        let range = (max - min + 1) as u64;
        (self.next_u64() % range) as i32 + min
    }

    /// Choose a random element from a slice. Panics if the slice is empty.
    pub fn choose<'a, T>(&mut self, slice: &'a [T]) -> &'a T {
        assert!(!slice.is_empty(), "Rng::choose called on empty slice");
        let idx = (self.next_u64() % slice.len() as u64) as usize;
        &slice[idx]
    }

    /// Shuffle a mutable slice in-place (Fisher–Yates).
    pub fn shuffle<T>(&mut self, slice: &mut [T]) {
        for i in (1..slice.len()).rev() {
            let j = (self.next_u64() % (i as u64 + 1)) as usize;
            slice.swap(i, j);
        }
    }
}
