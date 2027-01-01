//! The names Xmip writes into a Message Context itself, and the words it
//! writes under them.
//!
//! Each is the program's own text, so a Message carries a reference to it
//! and allocates nothing (closed problem 739): written once, here, and used by
//! the runtime that writes it, the audit that says it and the test that
//! reads it. [`word`] gives a text read from a record or off the wire back
//! as the program's own where it is one of these.

use xcore::{Arriving, Established, IdentityClass, Layer, Word};

use super::{
    FILE_FOLDER, FILE_GROUP, FILE_MODE, FILE_MODIFIED, FILE_NAME, FILE_OWNER, HTTP_METHOD,
    HTTP_URI, PEER_ADDRESS, SOURCE_URI, SQL_DATABASE, SQL_ROW, SQL_SERVER,
};
use crate::Verified;

/// What every name here opens with, except a debatch's: a unit or a step an
/// organization writes may write no name that does.
pub const OWN: &str = "xmip.";

/// The Party the message identity resolved to: the sender.
pub const PARTY: &str = "xmip.party";
/// The Party a Message is for, where one is named.
pub const PARTY_RECEIVER: &str = "xmip.party.receiver";
/// How the Stream arrived: `Arriving`'s word.
pub const ARRIVING: &str = "xmip.arriving";
/// When it arrived, by the node's clock: in UTC as RFC 3339 writes it, to nine
/// decimals, so the order of two as text is their order in time.
pub const ARRIVAL_TIME: &str = "xmip.arrival-time";
/// Whether the two identity layers disagree, a boolean.
pub const MISALIGNED: &str = "xmip.identity.misaligned";
/// The type of the extracted payload when the wire headers describe an
/// envelope. Only the transport sets this observation.
pub const PAYLOAD_TYPE: &str = "xmip.payload.content-type";

/// The encoding the payload's text arrived in, by its name: written once, by
/// Xmip alone, as the Message is created, and carried by every Message made
/// of it, whatever its own Stream is in since. A send that says no encoding
/// writes text in this one, so what answers a Party comes as it wrote
/// (ADR-0038, amendment 2026-12-29).
pub const PAYLOAD_ENCODING: &str = "xmip.payload.encoding";

/// The Message a record was split from.
pub const DEBATCH_MESSAGE: &str = "debatch.message";
/// A record's position in the Message it was split from, from one.
pub const DEBATCH_POSITION: &str = "debatch.position";
/// How many records the Message was split into.
pub const DEBATCH_COUNT: &str = "debatch.count";

/// The names one layer's identity is written under.
#[derive(Clone, Copy, Debug)]
pub struct Claim {
    /// The mechanism the claim was made by.
    pub mechanism: &'static str,
    /// Who it claims to be, as presented.
    pub identity: &'static str,
    /// The mechanism's class: `IdentityClass`'s word.
    pub class: &'static str,
    /// Whether the gate's verdict is proven, a boolean.
    pub proven: &'static str,
    /// The gate's verdict: [`Verified`]'s word.
    pub verified: &'static str,
    /// How the claim was established: `Established`'s word.
    pub established: &'static str,
}

/// The names the identity on `layer` is written under, in the Message
/// Context and in the audit alike.
#[must_use]
pub const fn claim(layer: Layer) -> &'static Claim {
    match layer {
        Layer::Transport => &TRANSPORT,
        Layer::Message => &MESSAGE,
    }
}

const TRANSPORT: Claim = Claim {
    mechanism: "xmip.transport.mechanism",
    identity: "xmip.transport.identity",
    class: "xmip.transport.class",
    proven: "xmip.transport.proven",
    verified: "xmip.transport.verified",
    established: "xmip.transport.established",
};

const MESSAGE: Claim = Claim {
    mechanism: "xmip.message.mechanism",
    identity: "xmip.message.identity",
    class: "xmip.message.class",
    proven: "xmip.message.proven",
    verified: "xmip.message.verified",
    established: "xmip.message.established",
};

/// Every name and word here, the shortest first.
static KNOWN: [&str; 49] = shortest_first([
    Verified::Proven.word(),
    Established::Passed.word(),
    Arriving::Pushed.word(),
    Verified::Vouched.word(),
    Verified::Claimed.word(),
    Verified::Refused.word(),
    Arriving::Detected.word(),
    Established::Inferred.word(),
    IdentityClass::Anonymous.word(),
    IdentityClass::Federated.word(),
    Arriving::Scheduled.word(),
    FILE_NAME,
    FILE_MODIFIED,
    ARRIVAL_TIME,
    PARTY,
    IdentityClass::SharedSecret.word(),
    IdentityClass::HighAssurance.word(),
    ARRIVING,
    DEBATCH_COUNT,
    DEBATCH_MESSAGE,
    DEBATCH_POSITION,
    MESSAGE.class,
    MESSAGE.proven,
    PARTY_RECEIVER,
    TRANSPORT.class,
    MESSAGE.identity,
    MESSAGE.verified,
    TRANSPORT.proven,
    MESSAGE.mechanism,
    TRANSPORT.identity,
    TRANSPORT.verified,
    MISALIGNED,
    MESSAGE.established,
    TRANSPORT.mechanism,
    PAYLOAD_TYPE,
    PAYLOAD_ENCODING,
    "UTF-8",
    TRANSPORT.established,
    PEER_ADDRESS,
    SOURCE_URI,
    HTTP_METHOD,
    HTTP_URI,
    FILE_FOLDER,
    FILE_OWNER,
    FILE_GROUP,
    FILE_MODE,
    SQL_SERVER,
    SQL_DATABASE,
    SQL_ROW,
]);

/// `texts` in the order of their lengths, as the compiler puts them.
const fn shortest_first<const N: usize>(mut texts: [&'static str; N]) -> [&'static str; N] {
    let mut sorted = 1;
    while sorted < N {
        let mut at = sorted;
        while at > 0 && texts[at - 1].len() > texts[at].len() {
            texts.swap(at - 1, at);
            at -= 1;
        }
        sorted += 1;
    }
    texts
}

/// The longest of them.
const LONGEST: usize = KNOWN[KNOWN.len() - 1].len();

/// Where in [`KNOWN`] the texts of each length begin, and past the last
/// length its end: so a text is compared only with the few of its own
/// length, and most texts with none.
static BEGINS: [usize; LONGEST + 2] = begins();

const fn begins() -> [usize; LONGEST + 2] {
    let mut begins = [0; LONGEST + 2];
    let mut at = 0;
    let mut length = 0;
    while length < begins.len() {
        while at < KNOWN.len() && KNOWN[at].len() < length {
            at += 1;
        }
        begins[length] = at;
        length += 1;
    }
    begins
}

/// `text` as a [`Word`]: the program's own where it is one of these, which
/// allocates nothing, and copied once where it is not. A word has no meaning
/// but its characters, so a value that happens to read as one is that text.
#[must_use]
pub fn word(text: &str) -> Word {
    let length = text.len();
    if length > LONGEST {
        return Word::given(text);
    }
    KNOWN[BEGINS[length]..BEGINS[length + 1]]
        .iter()
        .find(|known| **known == text)
        .map_or_else(|| Word::given(text), |known| Word::known(known))
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_known_words_are_the_shortest_first_and_each_is_found() {
        assert!(KNOWN.is_sorted_by_key(|known| known.len()), "{KNOWN:?}");
        for known in KNOWN {
            assert_eq!(word(known).as_str().as_ptr(), known.as_ptr(), "{known}");
        }
        for given in [
            "",
            "PARTYX",
            "xmip.transport.established.by-nobody",
            "peer.addresses",
        ] {
            assert_eq!(word(given), given);
        }
    }

    #[test]
    fn every_word_of_the_gates_is_known() {
        let words = Established::ALL
            .map(Established::word)
            .into_iter()
            .chain(Verified::ALL.map(Verified::word));
        for written in words {
            assert!(KNOWN.contains(&written), "{written}");
        }
    }

    #[test]
    fn a_layers_names_are_its_own() {
        for (layer, prefix) in [
            (Layer::Transport, "xmip.transport."),
            (Layer::Message, "xmip.message."),
        ] {
            let names = claim(layer);
            for name in [
                names.mechanism,
                names.identity,
                names.class,
                names.proven,
                names.verified,
                names.established,
            ] {
                assert!(name.starts_with(prefix), "{name}");
            }
        }
    }
}
