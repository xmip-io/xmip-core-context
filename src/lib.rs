#![forbid(unsafe_code)]

//! The context properties of a Xmip Stream, of a Xmip Message and of a Xmip
//! Journey: what is known of each beside its content.
//!
//! **What is known of what arrived is never dropped on the way** (the owner,
//! 2026-12-29: *any type of incoming stream becomes a Xmip Stream, the context
//! properties of the incoming Stream get propagated to the Xmip Stream*). The
//! Xmip Message made of it keeps them and has more: the identity it arrived
//! with — both layers of it, per ADR-0019 clause 6 — and what is promoted.
//!
//! **A Context is immutable, as what it belongs to is.** What a step adds
//! goes into the next Message's Context ([`Context::following`]). A Xmip
//! Journey is created with what the Xmip Subscription that matched declares.
//!
//! [`property`] holds every name a property travels under when one layer
//! writes it and another reads it — a transport and the identity gates,
//! the runtime and a route (ADR-0019, amendment 2026-09-24).
//! [`record`] is the properties' one binary form, and [`facts_record`] is the identity facts' one binary form, what the Ledger
//! keeps beside a held Message.

pub mod facts;
pub mod facts_record;
pub mod property;
pub mod record;
pub mod unchecked_claim;
pub mod verdict;

pub use facts::{Alignment, AlignmentResult, AuthenticatedIdentity, IdentityFacts, OnMisalignment};
pub use unchecked_claim::UncheckedClaim;
pub use verdict::{Minimum, Required, Verified};

use xcore::{ScalarValue, Word};

/// The context properties of one Xmip Stream, one Xmip Message or one Xmip
/// Journey. A promoted property's value is one
/// scalar, `xcore::ScalarValue`, so a promoted property and a structured
/// content field are the same type, not two identical ones.
///
/// Its values lie side by side in the order of their names: a Message has
/// some tens of them, so finding one is a few comparisons, and the next
/// Message's Context is one allocation, since a name and a text are shared
/// ([`Word`]).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Context {
    values: Vec<(Word, ScalarValue)>,
}

impl Context {
    #[must_use]
    pub const fn new() -> Self {
        Self { values: Vec::new() }
    }

    /// An empty Context with room for `values` of them.
    #[must_use]
    pub fn with_room(values: usize) -> Self {
        Self {
            values: Vec::with_capacity(values),
        }
    }

    /// These values, with room for `more` beside them: what the Context of a
    /// Message made of a Stream begins as.
    #[must_use]
    pub fn with_more_room(&self, more: usize) -> Self {
        let mut next = Self::with_room(self.values.len() + more);
        next.values.extend_from_slice(&self.values);
        next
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
    pub const fn is_empty(&self) -> bool {
        self.values.is_empty()
    }

    /// Where the value under `key` stands in the order of the names, from
    /// nought: how a record says a value it has written already.
    #[must_use]
    pub fn position(&self, key: &str) -> Option<usize> {
        self.place(key).ok()
    }

    /// The value that stands at `position` ([`Context::position`]) and its
    /// name, shared and not copied.
    #[must_use]
    pub fn at(&self, position: usize) -> Option<(Word, ScalarValue)> {
        self.values.get(position).cloned()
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
        let next = self.with_more_room(more.len());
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
        let context =
            Context::new().with_value("source.uri", ScalarValue::Text("file:///in/a.xml".into()));
        assert!(context.contains_key("source.uri"));
    }

    #[test]
    fn values_are_in_the_order_of_their_names_and_a_name_has_one() {
        let context = Context::new()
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
    fn a_value_is_found_again_where_it_stands() {
        let context = Context::new()
            .with_value("b", ScalarValue::Integer(1))
            .with_value("a", ScalarValue::Integer(2));
        assert_eq!(context.position("b"), Some(1));
        assert_eq!(context.at(1), Some(("b".into(), ScalarValue::Integer(1))));
        assert_eq!((context.position("c"), context.at(2)), (None, None));
        assert!(Context::new().is_empty() && !context.is_empty());
    }

    #[test]
    fn the_next_context_leaves_this_one_as_it_was() {
        let first = Context::new().with_value("a", ScalarValue::Integer(1));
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
