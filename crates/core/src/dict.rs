use crate::bloom::BloomFilter;
use std::collections::{HashMap, VecDeque};
use std::sync::RwLock;
use std::sync::OnceLock;

const RU_WORDS: &str = include_str!("../data/ru.txt");
const EN_WORDS: &str = include_str!("../data/en.txt");
const UK_WORDS: &str = include_str!("../data/uk.txt");

const BLOOM_FALSE_POSITIVE_RATE: f64 = 0.01;
const LRU_CACHE_SIZE: usize = 1000;

pub struct Dictionary {
    words: Vec<&'static str>,
    bloom: BloomFilter,
    cache: RwLock<HashMap<String, bool>>,
    access_order: RwLock<VecDeque<String>>,
}

impl Dictionary {
    fn from_source(source: &'static str) -> Self {
        let mut words: Vec<&'static str> = source.lines().collect();
        words.sort_unstable();
        words.dedup();

        let mut bloom = BloomFilter::new(words.len(), BLOOM_FALSE_POSITIVE_RATE);
        for &word in &words {
            bloom.insert(&normalize(word));
        }

        Self {
            words,
            bloom,
            cache: RwLock::new(HashMap::new()),
            access_order: RwLock::new(VecDeque::new()),
        }
    }

    pub fn contains(&self, word: &str) -> bool {
        let normalized = normalize(word);

        {
            let cache = self.cache.read().unwrap();
            if let Some(&cached) = cache.get(&normalized) {
                drop(cache);
                let mut order = self.access_order.write().unwrap();
                if let Some(pos) = order.iter().position(|k| k == &normalized) {
                    order.remove(pos);
                }
                order.push_back(normalized.clone());
                return cached;
            }
        }

        if !self.bloom.contains(&normalized) {
            let mut cache = self.cache.write().unwrap();
            let mut order = self.access_order.write().unwrap();
            if cache.len() >= LRU_CACHE_SIZE {
                if let Some(key) = order.pop_front() {
                    cache.remove(&key);
                }
            }
            cache.insert(normalized.clone(), false);
            order.push_back(normalized);
            return false;
        }

        let found = self.words.binary_search(&normalized.as_str()).is_ok();

        let mut cache = self.cache.write().unwrap();
        let mut order = self.access_order.write().unwrap();
        if cache.len() >= LRU_CACHE_SIZE {
            if let Some(key) = order.pop_front() {
                cache.remove(&key);
            }
        }
        cache.insert(normalized.clone(), found);
        order.push_back(normalized);
        found
    }
}

pub(crate) fn normalize(word: &str) -> String {
    word.chars()
        .flat_map(|c| match c {
            'ё' | 'Ё' => "е".chars().collect::<Vec<_>>(),
            _ => c.to_lowercase().collect(),
        })
        .collect()
}

static RU: OnceLock<Dictionary> = OnceLock::new();
static EN: OnceLock<Dictionary> = OnceLock::new();
static UK: OnceLock<Dictionary> = OnceLock::new();

pub fn russian() -> &'static Dictionary {
    RU.get_or_init(|| Dictionary::from_source(RU_WORDS))
}

pub fn english() -> &'static Dictionary {
    EN.get_or_init(|| Dictionary::from_source(EN_WORDS))
}

pub fn ukrainian() -> &'static Dictionary {
    UK.get_or_init(|| Dictionary::from_source(UK_WORDS))
}
