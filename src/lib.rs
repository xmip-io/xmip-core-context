#![forbid(unsafe_code)]

//! Message Context: what is known of a Message beside its content.
//!
//! **A Message's Context is immutable, as the Message is.** What a step adds
//! goes into the next Message's Context ([`MessageContext::following`]).
//! Promoted properties are here as text, and so is the identity a Message
//! arrived with — both layers of it, per ADR-0019 clause 6.
//!
//! [`property`] holds every name a property travels under when one layer
//! writes it and another reads it — a transport and the identity gates,
//! the runtime and a route (ADR-0019, amendment 2026-09-24).
//! [`facts_record`] is the identity facts' one binary form, what the Ledger
//! keeps beside a held Message.

pub mod facts;
pub mod facts_record;
pub mod property;
pub mod unchecked_claim;
pub mod verdict;

pub use facts::{Alignment, AlignmentResult, AuthenticatedIdentity, IdentityFacts, OnMisalignment};
pub use unchecked_claim::UncheckedClaim;
pub use verdict::{Minimum, Required, Verified};

use xcore::{ScalarValue, Word};

/// What is known of one Message. A promoted property's value is one
/// scalar, `xcore::ScalarValue`, so a promoted property and a structured
/// content field are the same type, not two identical ones.
///
/// Its values lie side by side in the order of their names: a Message has
/// some tens of them, so finding one is a few comparisons, and the next
/// Message's Context is one allocation, since a name and a text are shared
/// ([`Word`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct MessageContext {
    values: Vec<(Word, ScalarValue)>,
}

impl MessageContext {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// An empty Context with room for `values` of them.
    #[must_use]
    pub fn with_room(values: usize) -> Self {
        Self {
            values: Vec::with_capacity(values),
        }
    }

    /// Where `key` is, or where it would be.
    fn place(&self, key: &str) -> Result<usize, usize> {
        self.values.binary_search_by(|(name, _)| (**name).cmp(key))
    }

    #[must_use]
    pub fn get(&self, key: &str) -> Option<&ScalarValue> {
        self.place(key).ok().map(|at| &self.values[at].1)
    }

    #[must_use]
    pub fn contains_key(&self, key: &str) -> bool {
        self.place(key).is_ok()
    }

    /// This Context, as it is being made, with `value` under `key`, in the
    /// place of any value already there.
    #[must_use]
    pub fn with_value(mut self, key: impl Into<Word>, value: ScalarValue) -> Self {
        let key = key.into();
        // A record has its values in order, so each goes last.
        if self.values.last().is_none_or(|(last, _)| *last < key) {
            self.values.push((key, value));
            return self;
        }
        match self.place(&key) {
            Ok(at) => self.values[at].1 = value,
            Err(at) => self.values.insert(at, (key, value)),
        }
        self
    }

    /// The next Message's Context: this one's values and `more`, each in the
    /// place of any value under its name. This one stays as it is.
    #[must_use]
    pub fn following<K: Into<Word>>(
        &self,
        more: impl IntoIterator<Item = (K, ScalarValue), IntoIter: ExactSizeIterator>,
    ) -> Self {
        let more = more.into_iter();
        let mut next = Self::with_room(self.values.len() + more.len());
        next.values.extend_from_slice(&self.values);
        more.fold(next, |next, (key, value)| next.with_value(key, value))
    }

    /// Every value under its name, in the order of the names.
    pub fn iter(&self) -> impl ExactSizeIterator<Item = (&str, &ScalarValue)> {
        self.values.iter().map(|(key, value)| (key.as_str(), value))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn context_is_built_immutably() {
        let context = MessageContext::new()
            .with_value("source.uri", ScalarValue::Text("file:///in/a.xml".into()));
        assert!(context.contains_key("source.uri"));
    }

    #[test]
    fn values_are_in_the_order_of_their_names_and_a_name_has_one() {
        let context = MessageContext::new()
            .with_value("b", ScalarValue::Integer(1))
            .with_value("c", ScalarValue::Integer(2))
            .with_value("a", ScalarValue::Integer(3))
            .with_value("b", ScalarValue::Integer(4));
        let held: Vec<_> = context.iter().collect();
        assert_eq!(
            held,
            [
                ("a", &ScalarValue::Integer(3)),
                ("b", &ScalarValue::Integer(4)),
                ("c", &ScalarValue::Integer(2)),
            ]
        );
        assert_eq!(context.get("d"), None);
    }

    #[test]
    fn the_next_context_leaves_this_one_as_it_was() {
        let first = MessageContext::new().with_value("a", ScalarValue::Integer(1));
        let next = first.following([
            ("a", ScalarValue::Integer(2)),
            ("b", ScalarValue::Integer(3)),
        ]);
        assert_eq!(first.get("a"), Some(&ScalarValue::Integer(1)));
        assert!(!first.contains_key("b"));
        assert_eq!(next.get("a"), Some(&ScalarValue::Integer(2)));
        assert_eq!(next.get("b"), Some(&ScalarValue::Integer(3)));
    }
}
