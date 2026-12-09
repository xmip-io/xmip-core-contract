//! What a Stream's media type says of its representation, read one way for
//! every technology that asks (ADR-0044): the essence before any parameter,
//! and whether it names XML or JSON, a structured suffix (`+xml`, `+json`)
//! included. The XML Schema, Schematron and JSON Schema technologies each
//! read it on their own until 2026-12-09.

/// The media type's essence, `type/subtype`: what comes before its first
/// parameter, without the space around it.
#[must_use]
pub fn essence(media_type: &str) -> &str {
    media_type
        .split_once(';')
        .map_or(media_type, |(essence, _)| essence)
        .trim()
}

/// Whether `media_type` names XML: `application/xml`, `text/xml`, or a type
/// with the `+xml` suffix.
#[must_use]
pub fn is_xml(media_type: &str) -> bool {
    let essence = essence(media_type);
    essence.eq_ignore_ascii_case("application/xml")
        || essence.eq_ignore_ascii_case("text/xml")
        || essence.ends_with("+xml")
}

/// Whether `media_type` names JSON: `application/json`, or a type with the
/// `+json` suffix.
#[must_use]
pub fn is_json(media_type: &str) -> bool {
    let essence = essence(media_type);
    essence.eq_ignore_ascii_case("application/json") || essence.ends_with("+json")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_essence_is_read_before_any_parameter() {
        assert_eq!(essence(" text/xml ; charset=utf-8"), "text/xml");
        assert_eq!(essence("application/json"), "application/json");
        assert_eq!(essence(""), "");
    }

    #[test]
    fn xml_and_json_are_named_by_their_types_and_suffixes() {
        assert!(is_xml("TEXT/XML"));
        assert!(is_xml("application/soap+xml; charset=utf-8"));
        assert!(!is_xml("text/csv"));
        assert!(is_json("application/ld+json; charset=utf-8"));
        assert!(is_json("Application/JSON"));
        assert!(!is_json("application/xml"));
    }
}
