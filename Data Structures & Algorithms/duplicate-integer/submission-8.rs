use std::collections::HashSet;
use std::hash::{BuildHasherDefault, Hasher};

#[derive(Default)]
struct IntHasher(u64);

impl Hasher for IntHasher {
    fn finish(&self) -> u64 { self.0 }

    // fallback for non-integer input (not used for i32)
    fn write(&mut self, bytes: &[u8]) {
        for &b in bytes {
            self.0 = (self.0 ^ b as u64).wrapping_mul(0x100000001b3);
        }
    }

    // the fast path: i32's Hash impl calls this directly
    fn write_i32(&mut self, n: i32) {
        let h = (n as u32 as u64).wrapping_mul(0x9E37_79B9_7F4A_7C15);
        self.0 = h ^ (h >> 32); // mix high bits into low bits for bucket selection
    }
}

type FastSet = HashSet<i32, BuildHasherDefault<IntHasher>>;

impl Solution {
    pub fn has_duplicate(nums: Vec<i32>) -> bool {
        let mut seen = FastSet::with_capacity_and_hasher(nums.len(), Default::default());
        for v in nums {
            if !seen.insert(v) {
                return true;
            }
        }
        false
    }
}
