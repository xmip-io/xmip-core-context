# xmip-core-context

The context properties of a Xmip Stream and of a Xmip Message: what is known of
each beside its content (`Context`). A Xmip Stream has those of the incoming
stream it was made of. The Xmip Message made of it keeps them and has more: the
identity it arrived with — both layers of it, per ADR-0019 clause 6 — and what
is promoted (ADR-0003, amendment 2026-12-29).

Context is not content. Both are immutable: what a step adds goes into the
next Message's Context (`Context::following`), and the one it came
from stays as it was. A value promoted into context drives Subscription
evaluation without the content being parsed again. Context does not hold the Stream and does not decide anything
itself: promotion writes it, routing reads it. A value in it is
`xcore::ScalarValue`, the same type a structured content field is.

Its values lie side by side in the order of their names, and a name and a text
are each an `xcore::Word`: the program's own text referred to where Xmip wrote
it, and any other text copied once and shared by every Message after. So the
next Message's Context is one allocation, whatever it holds, and a Message
read back from its record allocates only the text that arrived with it.

## The identity facts

`IdentityFacts` holds both identities and how they align; `held()` walks
them, the transport's first and the message's where there is one, for a
policy that reads either layer. An `AuthenticatedIdentity` answers what its
gate recorded under a name with `evidence(name)` — the first value — and
`evidence_values(name)`: a name with several values is recorded one entry
per value and read one entry per value, never split, so an issuer's
distinguished name with its commas stays one value. Every authorize
technology reads evidence through these two, and nowhere else.

What a gate concluded is `Verified` — proven, vouched, claimed or refused
— and `Verified::names_a_party` is the one answer to whether an identity
may name a Party: proven, or vouched for by a party Xmip proved, never a
claim nothing proved. The authentication gate resolves a Party only where it
says so, and `IdentityFacts::subject`, who a Message is for, is the message
identity only where it says so and the transport identity otherwise: the
one rule, which `identity_contract::authorize` asks (the owner, 2026-11-10; ADR-0019,
amendment 2026-11-11). `Minimum` is the weakest verdict a Location takes on
each layer, `Required` on one, `proven` unless the Location writes a weaker
one, checked before any policy is asked. A claim an arrival presented that
no authenticator checked — a second one on the same layer — is an
`UncheckedClaim`: kept on the record as what was claimed, its proof left
behind, and never handed to authorization (ADR-0019, amendment 2026-10-30).

The facts' one binary form, what the Ledger keeps beside a Message a paused
Subscription holds, is here with the type (`facts_record`):
`IdentityFacts::record` writes it and `IdentityFacts::from_record` reads it
back, each mechanism the one the reader carries under the name recorded,
never built from the record. What the bytes hold is a `codec::form::Form`,
`xmip-core-library-codec`'s one binary form, and a test holds the bytes
written to the ones the form has always written.

`doc/architecture/runtime-model.md` section 9 (promotion, demotion and the
content selectors) and `module-model.md` section 2 govern it;
`architecture.toml` carries the maturity.

## The names that cross a boundary

`context::property` holds every name a property travels under when one layer
writes it and another reads it: what a transport says about an arrival — the
peer's address and hardware address, HTTP's headers, query, form, method and
target, the Transport Layer Security (TLS) peer certificate and the word a
transport writes for a handshake that verified it (`TLS_HANDSHAKE_VERIFIED`,
`verified`), the Secure Shell (SSH) public-key exchange, the first two legs
of NT LAN Manager (NTLM) authentication, a local
endpoint's peer, a broker's sender and a fieldbus's address — which the
identity gates read, and the Party the runtime writes into the Message
Context, which a route reads (`PARTY`, `xmip.party`). One declaration each,
below both sides (the owner, 2026-09-24; ADR-0019, amendment 2026-09-24). A
name the identity gates hand one another and nobody else writes stays
`identity::identify::evidence`.

Everything a transport says of an arrival is propagated to the Xmip Stream
under the same name: a file's folder and name, the second of which a file Send
Location writes the Message's file under (ADR-0024, amendment 2026-10-20), a
database and its row, a request's method and parameters. What is not is a
secret, what only a gate reads, or a name Xmip alone writes:
`property::withheld` says which, once, for every transport.

What Xmip itself writes into a Message Context, and the fixed words it writes
there, are in `property/own.rs`: each layer's identity (`property::claim`), how
the Stream arrived, the Party, the payload's type and encoding and a debatch's position.
`property::word` gives a text read from a record or off the wire back as the
program's own where it is one of these. No other Rust file writes one of these
names out, tests included (`test/PropertyName.Test.ps1`).

A header, whichever protocol carried it, travels under
`<protocol>.header.<name>` — `http.header.content-type`,
`amqp.header.x-priority`, `kafka.header.Trace-Id` — on the arrival and in the
Message Context alike. The name is in lower case only where the protocol's
specification folds it: `property::HEADER_CASE_FOLDING` is the one table of
those protocols (HTTP and what rides on it, the Simple Service Discovery
Protocol, the mail protocols and MIME, the Session Initiation Protocol),
each cited to its clause; every other protocol keeps the name as written, so
Kafka's `Trace-Id` and `trace-id` stay two headers. `property::header`
builds that name and is the only place it is spelled; the well-known HTTP
header names are built from the same
spelling, a transport that writes a header calls it, and the identity gates
and `route/header` read through it (the owner, 2026-09-24; ADR-0019,
amendment 2026-09-24).
