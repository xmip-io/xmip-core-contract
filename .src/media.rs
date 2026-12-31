//! What a Stream's media type says of its representation, read one way for
//! every technology that asks (ADR-0044): the essence before any parameter,
//! and whether it names XML or JSON, a structured suffix (`+xml`, `+json`)
//! included. The XML Schema, Schematron and JSON Schema technologies each
//! read it on their own until 2026-12-09. The reading itself is `codec::mime`'s.

use stream::XmipStream;

use crate::ContractError;

pub use codec::mime::{essence, is_json, is_xml};

/// Whether `stream` holds XML: by its media type, else by what it opens with.
///
/// # Errors
/// Where the Stream cannot be read.
pub fn holds_xml(stream: &XmipStream) -> Result<bool, ContractError> {
    if stream.media_type().is_some_and(is_xml) {
        return Ok(true);
    }
    Ok(stream.load()?.trim_ascii_start().starts_with(b"<"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_essence_is_read_before_any_parameter() {
        assert_eq!(essence(" text/xml ; charset=utf-8"), codec::mime::TEXT_XML);
        assert_eq!(essence(codec::mime::JSON), codec::mime::JSON);
        assert_eq!(essence(""), "");
    }

    #[test]
    fn xml_and_json_are_named_by_their_types_and_suffixes() {
        assert!(is_xml("TEXT/XML"));
        assert!(is_xml("application/soap+xml; charset=utf-8"));
        assert!(!is_xml(codec::mime::CSV));
        assert!(is_json("application/ld+json; charset=utf-8"));
        assert!(is_json("Application/JSON") && is_json("application/LD+JSON"));
        assert!(!is_json(codec::mime::XML));
    }
}
