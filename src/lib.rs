//! An in-memory Fjell collection and a domain policy around conditional writes.
#![forbid(unsafe_code)]

use fjell_core::{Collection, Reader, Store};
use fjell_types::{Error, Item, Key, Result, check};
use fjell_validation::{same_identity, validate_page, validate_result};
use std::collections::HashMap;
#[derive(Default)]
pub struct MemoryStore(HashMap<Key, Item>);
impl MemoryStore {
    pub fn from_items(items: &[Item]) -> Result<Self> {
        let mut store = Self::default();
        for item in items {
            store.create(item)?;
        }
        Ok(store)
    }
}
impl Reader for MemoryStore {
    fn get(&mut self, key: &Key) -> Result<Option<Item>> {
        Ok(self.0.get(key).cloned())
    }
}
impl Collection for MemoryStore {
    fn children(
        &mut self,
        kt: &str,
        parent: Option<&Key>,
        limit: usize,
        offset: usize,
    ) -> Result<Vec<Item>> {
        validate_page(kt, limit, offset)?;
        let mut keys: Vec<_> = self
            .0
            .keys()
            .filter(|key| key.kt() == kt && key.parent().as_ref() == parent)
            .collect();
        keys.sort_by_cached_key(|key| key.token());
        Ok(keys
            .into_iter()
            .skip(offset)
            .take(limit)
            .map(|k| self.0[k].clone())
            .collect())
    }
}

impl Store for MemoryStore {
    fn create(&mut self, item: &Item) -> Result<()> {
        if self.0.contains_key(item.key()) {
            return Err(Error::Duplicate);
        }
        self.0.insert(item.key().clone(), item.clone());
        Ok(())
    }
    fn replace(&mut self, expected: &Item, replacement: &Item) -> Result<()> {
        same_identity(expected, replacement)?;
        if self.0.get(expected.key()) != Some(expected) {
            return Err(Error::Conflict);
        }
        self.0.insert(expected.key().clone(), replacement.clone());
        Ok(())
    }
    fn remove(&mut self, expected: &Item) -> Result<()> {
        if self.0.get(expected.key()) != Some(expected) {
            return Err(Error::Conflict);
        }
        self.0.remove(expected.key());
        Ok(())
    }
}

/// A write policy wrapping an authoritative Store. Scope reads separately.
pub struct Library<S, P> {
    store: S,
    policy: P,
}
impl<S: Store, P: Fn(Option<&Item>, Option<&Item>) -> bool> Library<S, P> {
    pub fn new(store: S, policy: P) -> Self {
        Self { store, policy }
    }
    pub fn into_inner(self) -> S {
        self.store
    }
    fn guard(&self, before: Option<&Item>, after: Option<&Item>) -> Result<()> {
        check((self.policy)(before, after), "write rejected by policy")
    }
}
impl<S: Store, P: Fn(Option<&Item>, Option<&Item>) -> bool> Reader for Library<S, P> {
    fn get(&mut self, key: &Key) -> Result<Option<Item>> {
        let item = self.store.get(key)?;
        validate_result(key, item.as_ref())?;
        Ok(item)
    }
}
impl<S: Store, P: Fn(Option<&Item>, Option<&Item>) -> bool> Store for Library<S, P> {
    fn create(&mut self, item: &Item) -> Result<()> {
        self.guard(None, Some(item))?;
        self.store.create(item)
    }
    fn replace(&mut self, expected: &Item, replacement: &Item) -> Result<()> {
        same_identity(expected, replacement)?;
        self.guard(Some(expected), Some(replacement))?;
        self.store.replace(expected, replacement)
    }
    fn remove(&mut self, expected: &Item) -> Result<()> {
        self.guard(Some(expected), None)?;
        self.store.remove(expected)
    }
}
