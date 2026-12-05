//! Content ids: the stable names of blocks, items and other content, and the small numbers a table gives them.
//!
//! A canonical id is `namespace:name`, for example `shop:oak_log`. Both parts follow `registry::valid_name`. A bare
//! name with no colon means the table's own namespace, so a key written before namespaces existed still resolves.
//!
//! A table's id is the index of its name. Saves and caches keep those numbers, so a table that is saved must only
//! grow at the end: `append_only` checks that against the list of names the saves were written with.
//!
//! Nothing here names a game or a block. The game supplies the names (the game's block list is one example).
use crate::registry::valid_name;

/// A parsed id: a namespace and a name, both valid keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ContentId<'a> {
    pub namespace: &'a str,
    pub name: &'a str,
}

impl<'a> ContentId<'a> {
    /// Reads `text` as `namespace:name`, or as a bare name in `default_ns`. None when a part is not a valid key.
    pub fn parse(text: &'a str, default_ns: &'a str) -> Option<Self> {
        let (namespace, name) = match text.split_once(':') {
            Some((namespace, name)) => (namespace, name),
            None => (default_ns, text),
        };
        (valid_name(namespace) && valid_name(name)).then_some(Self { namespace, name })
    }

    /// The canonical form, `namespace:name`, as saves and logs write it.
    pub fn canonical(&self) -> String {
        format!("{}:{}", self.namespace, self.name)
    }
}

/// A table of names, indexed by id, in one namespace. A bare name in a save resolves in this namespace.
#[derive(Clone, Copy, Debug)]
pub struct Names {
    pub namespace: &'static str,
    pub names: &'static [&'static str],
}

impl Names {
    pub const fn new(namespace: &'static str, names: &'static [&'static str]) -> Self {
        Self { namespace, names }
    }

    /// The id of a bare or canonical name in this table's namespace. A linear search: fine for loading, not for a
    /// hot loop (keep the id instead).
    pub fn id_of(&self, text: &str) -> Option<usize> {
        let id = ContentId::parse(text, self.namespace)?;
        if id.namespace != self.namespace {
            return None;
        }
        self.names.iter().position(|n| *n == id.name)
    }

    /// The bare name at an id.
    pub fn name_of(&self, id: usize) -> Option<&'static str> {
        self.names.get(id).copied()
    }

    /// The canonical id at an id, as a save writes it.
    pub fn canonical_of(&self, id: usize) -> Option<String> {
        self.name_of(id)
            .map(|name| format!("{}:{name}", self.namespace))
    }

    /// Checks the table: the namespace and every name are valid keys, no name is used twice, and there are at most
    /// `max` entries (256 for a one-byte id). Returns the first problem, naming its id.
    pub fn validate(&self, max: usize) -> Result<(), String> {
        if !valid_name(self.namespace) {
            return Err(format!("namespace {:?} is not a key", self.namespace));
        }
        if self.names.len() > max {
            return Err(format!(
                "{} names, but ids hold at most {max}",
                self.names.len()
            ));
        }
        for (i, name) in self.names.iter().enumerate() {
            if !valid_name(name) {
                return Err(format!("id {i}: name {name:?} is not a key"));
            }
            if self.names[..i].contains(name) {
                return Err(format!("id {i}: name {name:?} is used twice"));
            }
        }
        Ok(())
    }
}

/// Checks that `current` only grows from `legacy`: every name in `legacy` is still at the same index. `legacy` is the
/// list a save or cache was written with. Returns the first index that moved or went missing.
pub fn append_only(legacy: &[&str], current: &[&str]) -> Result<(), String> {
    for (i, name) in legacy.iter().enumerate() {
        match current.get(i) {
            Some(now) if now == name => {}
            Some(now) => return Err(format!("id {i}: {name:?} became {now:?}")),
            None => return Err(format!("id {i}: {name:?} was removed")),
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    const NAMES: [&str; 3] = ["grass", "dirt", "oak_log"];

    #[test]
    fn bare_names_take_the_table_namespace() {
        let c = ContentId::parse("oak_log", "demo").unwrap();
        assert_eq!(c.canonical(), "demo:oak_log");
        let c = ContentId::parse("other:rock", "demo").unwrap();
        assert_eq!(c.namespace, "other");
        assert_eq!(c.canonical(), "other:rock");
    }

    #[test]
    fn malformed_ids_are_refused() {
        for bad in [
            "", "Oak", "oak:", ":oak", "a:b:c", "1st", "oak log", "oak-log",
        ] {
            assert!(
                ContentId::parse(bad, "demo").is_none(),
                "{bad:?} should be refused"
            );
        }
    }

    #[test]
    fn a_table_resolves_bare_and_canonical_names_to_its_index() {
        let t = Names::new("demo", &NAMES);
        assert_eq!(t.id_of("dirt"), Some(1));
        assert_eq!(t.id_of("demo:oak_log"), Some(2));
        assert_eq!(
            t.id_of("other:dirt"),
            None,
            "another namespace does not match"
        );
        assert_eq!(t.id_of("stone"), None);
        assert_eq!(t.name_of(0), Some("grass"));
        assert_eq!(t.name_of(3), None);
        assert_eq!(t.canonical_of(2).as_deref(), Some("demo:oak_log"));
    }

    #[test]
    fn validate_refuses_bad_or_repeated_names_and_too_many() {
        assert!(Names::new("demo", &NAMES).validate(256).is_ok());
        assert!(Names::new("Demo", &NAMES).validate(256).is_err());
        assert!(Names::new("demo", &["ok", "Bad"]).validate(256).is_err());
        assert!(Names::new("demo", &["ok", "ok"]).validate(256).is_err());
        assert!(Names::new("demo", &NAMES).validate(2).is_err());
    }

    #[test]
    fn append_only_allows_growth_and_refuses_moves() {
        assert!(append_only(&NAMES[..2], &NAMES).is_ok());
        assert!(append_only(&NAMES, &NAMES).is_ok());
        let swapped = ["dirt", "grass", "oak_log"];
        assert!(append_only(&NAMES, &swapped)
            .unwrap_err()
            .contains("became"));
        assert!(append_only(&NAMES, &NAMES[..2])
            .unwrap_err()
            .contains("removed"));
    }
}
