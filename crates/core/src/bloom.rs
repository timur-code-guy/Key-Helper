use std::collections::hash_map::DefaultHasher;
use std::hash::{Hash, Hasher};

pub struct BloomFilter {
    bits: Vec<u64>,
    num_hashes: usize,
    num_bits: usize,
}

impl BloomFilter {
    pub fn new(expected_items: usize, false_positive_rate: f64) -> Self {
        let num_bits = Self::optimal_bits(expected_items, false_positive_rate);
        let num_hashes = Self::optimal_hashes(num_bits, expected_items);
        let bits = vec![0u64; (num_bits + 63) / 64];

        Self {
            bits,
            num_hashes,
            num_bits,
        }
    }

    pub fn insert(&mut self, item: &str) {
        for i in 0..self.num_hashes {
            let hash = self.hash(item, i);
            let bit_idx = hash % self.num_bits;
            let bucket = bit_idx / 64;
            let bit = bit_idx % 64;
            self.bits[bucket] |= 1u64 << bit;
        }
    }

    pub fn contains(&self, item: &str) -> bool {
        for i in 0..self.num_hashes {
            let hash = self.hash(item, i);
            let bit_idx = hash % self.num_bits;
            let bucket = bit_idx / 64;
            let bit = bit_idx % 64;
            if (self.bits[bucket] & (1u64 << bit)) == 0 {
                return false;
            }
        }
        true
    }

    fn optimal_bits(n: usize, p: f64) -> usize {
        let m = -(n as f64) * p.ln() / (2.0_f64.ln().powi(2));
        m as usize
    }

    fn optimal_hashes(m: usize, n: usize) -> usize {
        let k = (m as f64 / n as f64) * 2.0_f64.ln();
        k.max(1.0) as usize
    }

    fn hash(&self, item: &str, seed: usize) -> usize {
        let mut hasher = DefaultHasher::new();
        seed.hash(&mut hasher);
        item.hash(&mut hasher);
        hasher.finish() as usize
    }
}
