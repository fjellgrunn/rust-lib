fn rows() -> Vec<fjell_types::Item> {
    fjell_types::loads(include_str!("../fixtures/items.json")).unwrap()
}
use fjell_core::{Collection, Reader, Store, copy_verified};
use fjell_lib::{Library, MemoryStore};
use fjell_types::{Error, Key, Result};
use serde_json::json;
fn crud(store: &mut dyn Store) -> Result<()> {
    let items = rows();
    let mut from = MemoryStore::from_items(&items)?;
    for item in &items {
        let key = item.key();
        assert_eq!(store.get(key)?, None);
        assert!(copy_verified(&mut from, store, key)?);
        assert!(!copy_verified(&mut from, store, key)?);
        let changed = item.with_field("revision", json!(2))?;
        assert!(matches!(store.create(&changed), Err(Error::Duplicate)));
        assert_eq!(store.get(key)?.as_ref(), Some(item));
        store.replace(item, &changed)?;
        assert!(matches!(store.replace(item, item), Err(Error::Conflict)));
        assert!(matches!(store.remove(item), Err(Error::Conflict)));
        assert!(matches!(
            copy_verified(&mut from, store, key),
            Err(Error::Conflict)
        ));
        assert_eq!(store.get(key)?.as_ref(), Some(&changed));
        store.remove(&changed)?;
        assert_eq!(store.get(key)?, None);
        assert_eq!(from.get(key)?.as_ref(), Some(item));
    }
    assert!(matches!(
        store.replace(&items[2], &items[3]),
        Err(Error::Invalid(_))
    ));
    Ok(())
}

fn lists(store: &mut dyn Collection) -> Result<()> {
    let items = rows();
    for item in &items {
        store.create(item)?;
    }
    assert_eq!(store.children("account", None, 1, 0)?, items[..1]);
    assert_eq!(
        store.children("entry", Some(items[1].key()), 1, 1)?,
        items[3..4]
    );
    assert!(store.children("entry", None, 10, 0)?.is_empty());
    assert!(store.children("entry", None, 0, 0).is_err());
    let foreign = Key::new("account", "acct-8")?.child("statement", "2026-11")?;
    assert!(store.children("entry", Some(&foreign), 10, 0)?.is_empty());
    Ok(())
}

#[test]
fn lifecycle_and_listing() -> Result<()> {
    let mut lib = Library::new(MemoryStore::default(), |_, _| true);
    crud(&mut lib)?;
    lists(&mut lib.into_inner())
}
#[test]
fn policy_rejections_and_permitted_change() -> Result<()> {
    let entry = &rows()[2];
    let mut lib = Library::new(
        MemoryStore::from_items(&rows())?,
        |before, after| matches!((before,after),(Some(old),Some(new)) if old.data()["amountMinor"]==new.data()["amountMinor"]),
    );
    assert!(lib.create(entry).is_err());
    assert!(lib.remove(entry).is_err());
    assert!(
        lib.replace(entry, &entry.with_field("amountMinor", 0.into())?)
            .is_err()
    );
    assert_eq!(lib.get(entry.key())?.as_ref(), Some(entry));
    let edit = entry.with_field("category", "reference".into())?;
    lib.replace(entry, &edit)?;
    assert!(matches!(lib.replace(entry, &edit), Err(Error::Conflict)));
    assert_eq!(lib.get(entry.key())?, Some(edit));
    Ok(())
}
