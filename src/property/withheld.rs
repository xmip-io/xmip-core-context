//! What an incoming stream has that a Xmip Stream is not given.
//!
//! Every context property of the incoming stream is propagated to the Xmip
//! Stream, and is kept with it in the Ledger. What proves a sender is no
//! property of the content: a password, a token, a key or a signature is for
//! the gate that checks it, and goes no further (`Presented::proof`). Until
//! 2026-12-29 an `Authorization` header, whole, was written into the Message
//! Context and kept in the Ledger with it.

use super::{
    HTTP_FORM_SAML_RESPONSE, HTTP_QUERY_PREFIX, NTLM_CHALLENGE, NTLM_NEGOTIATE, OWN, PAYLOAD_TYPE,
    SSH_SESSION, SSH_SIGNATURE, TLS_PEER_CHAIN,
};

/// What a transport observed for a gate alone: a proof, or what a proof is
/// checked against. A certificate's chain is some thousands of bytes, and
/// its subject, its issuer and its fingerprint, which name it, are kept.
const OBSERVED: [&str; 6] = [
    HTTP_FORM_SAML_RESPONSE,
    TLS_PEER_CHAIN,
    SSH_SIGNATURE,
    SSH_SESSION,
    NTLM_NEGOTIATE,
    NTLM_CHALLENGE,
];

/// The headers that carry a secret, whichever protocol they came by:
/// credentials (RFC 9110 sections 11.6.2 and 11.7.2), a session (RFC 6265),
/// and an API key, which no standard describes and everybody names so.
const HEADERS: [&str; 5] = [
    codec::header::AUTHORIZATION,
    "Proxy-Authorization",
    "Cookie",
    "Set-Cookie",
    "X-API-Key",
];

/// The query parameter that carries a secret by its standard: a bearer token
/// (RFC 6750 section 2.3).
const ACCESS_TOKEN: &str = "access_token";

/// Whether the property `name` of an incoming stream stays with the gates and
/// is not propagated: it is a secret or a proof, or it is a name only Xmip
/// writes, which no transport and no sender may write for it. What the
/// transport says of the payload's type is the one such name it may.
#[must_use]
pub fn withheld(name: &str) -> bool {
    if name.starts_with(OWN) {
        return name != PAYLOAD_TYPE;
    }
    if let Some((_, header)) = super::header_of(name) {
        return HEADERS
            .iter()
            .any(|secret| secret.eq_ignore_ascii_case(header));
    }
    OBSERVED.contains(&name) || name.strip_prefix(HTTP_QUERY_PREFIX) == Some(ACCESS_TOKEN)
}

#[cfg(test)]
mod tests {
    use super::super::{ALL, header};
    use super::*;

    #[test]
    fn what_carries_a_secret_is_withheld_whichever_protocol_it_came_by() {
        for protocol in ["http", "as4", "amqp", "kafka"] {
            for secret in HEADERS {
                assert!(withheld(&header(protocol, secret)), "{protocol} {secret}");
                assert!(withheld(&header(protocol, &secret.to_ascii_uppercase())));
            }
            assert!(!withheld(&header(protocol, codec::header::CONTENT_TYPE)));
        }
        assert!(withheld("http.query.access_token"));
        assert!(!withheld("http.query.tenant"));
    }

    #[test]
    fn a_name_only_xmip_writes_is_never_taken_from_a_sender() {
        assert!(withheld(super::super::PARTY));
        assert!(withheld("xmip.anything"));
        assert!(!withheld(PAYLOAD_TYPE));
    }

    /// Each name a transport writes is propagated, but the ones named here:
    /// one added is propagated unless it is added here as well.
    #[test]
    fn every_name_is_propagated_but_the_ones_that_are_a_secret_or_xmips_own() {
        let kept_back: Vec<&str> = ALL.iter().copied().filter(|name| withheld(name)).collect();
        assert_eq!(
            kept_back,
            [
                super::super::HTTP_AUTHORIZATION,
                super::super::HTTP_COOKIE,
                HTTP_FORM_SAML_RESPONSE,
                TLS_PEER_CHAIN,
                SSH_SIGNATURE,
                SSH_SESSION,
                NTLM_NEGOTIATE,
                NTLM_CHALLENGE,
                super::super::PARTY,
                super::super::PARTY_RECEIVER,
                super::super::ARRIVING,
                super::super::ARRIVAL_TIME,
                super::super::MISALIGNED,
                super::super::PAYLOAD_ENCODING,
            ]
        );
    }
}
