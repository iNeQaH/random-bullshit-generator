#[cfg(target_os = "windows")]
use windows_sys::Win32::Security::Cryptography::{
    BCRYPT_USE_SYSTEM_PREFERRED_RNG, BCryptGenRandom,
};

/// Fast 64-bit WyRand PRNG seeded from Windows `BCryptGenRandom`.
pub struct Rng {
    state: u64,
}

impl Rng {
    /// Creates a new RNG seeded from OS cryptographic entropy.
    pub fn new() -> Self {
        let mut seed = Self::os_entropy_seed();
        if seed == 0 {
            seed = 0x9E37_79B9_7F4A_7C15;
        }
        Self { state: seed }
    }

    #[cfg(target_os = "windows")]
    fn os_entropy_seed() -> u64 {
        let mut buf = [0u8; 8];
        let status = unsafe {
            BCryptGenRandom(
                std::ptr::null_mut(),
                buf.as_mut_ptr(),
                buf.len() as u32,
                BCRYPT_USE_SYSTEM_PREFERRED_RNG,
            )
        };
        if status == 0 {
            u64::from_le_bytes(buf)
        } else {
            Self::fallback_seed()
        }
    }

    #[cfg(not(target_os = "windows"))]
    fn os_entropy_seed() -> u64 {
        use std::io::Read;
        let mut buf = [0u8; 8];
        if let Ok(mut f) = std::fs::File::open("/dev/urandom")
            && f.read_exact(&mut buf).is_ok()
        {
            return u64::from_le_bytes(buf);
        }
        Self::fallback_seed()
    }

    fn fallback_seed() -> u64 {
        let t = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos() as u64)
            .unwrap_or(0x9E37_79B9_7F4A_7C15);
        t ^ (std::process::id() as u64).rotate_left(17)
    }

    /// Creates a deterministic RNG for unit tests.
    #[cfg(test)]
    pub fn from_seed(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 1 } else { seed },
        }
    }

    #[inline]
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0xA076_1D64_78BD_642F);
        let t = u128::from(self.state).wrapping_mul(u128::from(self.state ^ 0xE703_7ED1_A0B4_28DB));
        ((t >> 64) ^ t) as u64
    }

    #[inline]
    pub fn next_usize(&mut self, bound: usize) -> usize {
        if bound <= 1 {
            return 0;
        }
        (self.next_u64() % (bound as u64)) as usize
    }

    /// Inclusive range `[min, max]`.
    #[inline]
    pub fn range(&mut self, min: usize, max: usize) -> usize {
        if min >= max {
            return min;
        }
        min + self.next_usize(max - min + 1)
    }

    #[inline]
    pub fn chance(&mut self, numerator: usize, denominator: usize) -> bool {
        if denominator == 0 || numerator == 0 {
            return false;
        }
        if numerator >= denominator {
            return true;
        }
        self.next_usize(denominator) < numerator
    }

    #[inline]
    pub fn choose<'a, T>(&mut self, items: &'a [T]) -> &'a T {
        let idx = self.next_usize(items.len());
        &items[idx]
    }
}

impl Default for Rng {
    fn default() -> Self {
        Self::new()
    }
}
