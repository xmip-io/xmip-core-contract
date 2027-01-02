// deny, not forbid: `export` stands on the far side of the C boundary and
// allows it there alone, each block with a SAFETY comment.
#![deny(unsafe_code)]

// What every technology of this capability shares, held here rather than
// copied into each (ADR-0044): the `$ref` reading, the place an issue names
// (JSON Pointer, dotted, XPath), the media type's reading, the layout types, the EDI
// segment and the test fixture that builds a Stream. The byte cursor and the
// varint are codec's (xmip-core-library-codec) since 2026-09-24. The trait
// a contract implements, and the export that makes a Rust contract a module a
// node loads through the C ABI, are this capability's own: a provider's
// contract implements the same trait core's do.
pub mod document;
pub mod export;
mod finding;
#[cfg(feature = "test-support")]
pub mod fixture;
pub mod layout;
pub mod media;
pub mod place;
pub mod reference;
pub mod segment;
pub mod validate;

use std::borrow::Cow;
use stream::BaseStream;
use xcore::Severity;
use xcore::settings::{Applies, Given, Read, Settings};

/// A contract's name, as a Location's configuration refers to it: `csv`,
/// `json-schema`, a provider's own.
#[derive(Clone, Debug, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct ContractId(pub String);

/// What a contract is: its name, the version of its rules, and the media type
/// of the content it holds a Stream to (`text/csv`, `application/protobuf`).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ContractDescriptor {
    pub id: ContractId,
    pub version: String,
    pub representation: String,
}

/// One way a Stream departs from a contract: a short `code` a surface can
/// count by, a `message` a person reads, and where in the content, when the
/// contract can say. A code is nearly always a word the technology names in
/// its source, so it is borrowed, not allocated, per issue.
///
/// Its `severity` says whether it refuses: an error does, and what the
/// contract's author marked as less is said and lets the Stream through. Every
/// issue is an error unless the contract says otherwise
/// ([`ValidationIssue::marked`]).
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidationIssue {
    pub severity: Severity,
    pub code: Cow<'static, str>,
    pub message: String,
    pub path: Option<String>,
}

impl ValidationIssue {
    /// An issue with `code` and `message`, at `path` when there is one.
    #[must_use]
    pub fn new(
        code: impl Into<Cow<'static, str>>,
        message: impl Into<String>,
        path: Option<String>,
    ) -> Self {
        Self {
            severity: Severity::Error,
            code: code.into(),
            message: message.into(),
            path,
        }
    }

    /// The issue, as severe as its contract's author marked it.
    #[must_use]
    pub fn marked(mut self, severity: Severity) -> Self {
        self.severity = severity;
        self
    }

    /// Whether it refuses the Stream.
    #[must_use]
    pub fn refuses(&self) -> bool {
        self.severity == Severity::Error
    }

    /// An issue at a place the technology can name.
    #[must_use]
    pub fn at(
        code: impl Into<Cow<'static, str>>,
        message: impl Into<String>,
        path: impl Into<String>,
    ) -> Self {
        Self::new(code, message, Some(path.into()))
    }

    /// The one issue every technology raises alike: the Stream cannot be read
    /// as the representation at all, so no path can be named.
    #[must_use]
    pub fn malformed(message: impl Into<String>) -> Self {
        Self::new("malformed", message, None)
    }
}

/// What validating a Stream concluded: valid exactly when no issue refuses
/// it. One that is valid may still have issues, each less than an error.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ValidationResult {
    pub valid: bool,
    pub issues: Vec<ValidationIssue>,
}

impl ValidationResult {
    /// Valid exactly when no issue refuses.
    #[must_use]
    pub fn of(issues: Vec<ValidationIssue>) -> Self {
        Self {
            valid: !issues.iter().any(ValidationIssue::refuses),
            issues,
        }
    }
}

// A contract that could not judge at all — the bytes are not the kind of
// thing it reads — as against one that judged and found issues.
xcore::declare_error!(ContractError);

/// Content that could not be read is a contract that could not judge: the
/// error says what the read met, so `stream.load()?` is how a contract reads
/// the whole content.
impl From<stream::Unread> for ContractError {
    fn from(unread: stream::Unread) -> Self {
        Self::new(unread.to_string())
    }
}

/// A Stream read a piece at a time whose read `failed`: what every
/// technology reading one says, in one sentence (`csv`, `json-schema` and
/// `xml-schema`, each until 2026-12-03 saying it on its own).
#[must_use]
#[expect(
    clippy::needless_pass_by_value,
    reason = "a map_err adapter: the error is handed over by value"
)]
pub fn unread(failed: std::io::Error) -> ContractError {
    ContractError::new(format!("the Stream cannot be read: {failed}"))
}

/// The Stream as text, for a contract to judge: content that could not be
/// read is the contract's error, and content read that is not UTF-8 is the
/// inner `Err`, for the contract to report as an issue or as not its own.
/// The one place a contract tells the two apart (ADR-0044).
///
/// # Errors
/// The content could not be read, or is not the encoding its Stream says.
pub fn text(stream: &BaseStream) -> Result<Result<&str, std::str::Utf8Error>, ContractError> {
    match stream.text() {
        Ok(text) => Ok(Ok(text)),
        Err(stream::TextError::NotUtf8(refused)) => Ok(Err(refused)),
        Err(stream::TextError::NotEncoded(refused)) => Err(ContractError::new(refused.to_string())),
        Err(stream::TextError::Unread(unread)) => Err(unread.into()),
    }
}

/// The rules a Stream is held to before Xmip accepts it (ADR-0010).
///
/// A departure the contract can describe is a [`ValidationIssue`] in an
/// `Ok` result; an `Err` says the contract could not judge the Stream at all.
pub trait Contract: Send + Sync {
    /// What this contract is.
    fn descriptor(&self) -> &ContractDescriptor;

    /// Whether `stream` looks like this contract's representation — a media
    /// type, a magic number, a first line — cheaply, without validating it.
    ///
    /// # Errors
    /// The Stream cannot be looked at as this representation at all.
    fn identify(&self, stream: &BaseStream) -> Result<bool, ContractError>;

    /// Hold `stream` to the rules, and say every way it departs from them.
    ///
    /// # Errors
    /// The contract cannot judge the Stream at all; a departure it can
    /// describe is an issue in the result, not an error.
    fn validate(&self, stream: &BaseStream) -> Result<ValidationResult, ContractError>;
}

/// A technology that makes a contract from a reference — a schema file, a
/// `.proto`, an XSD — named in a Location's configuration.
pub trait ContractFactory: Send + Sync {
    /// The technology's name, as the configuration names it.
    fn technology(&self) -> &'static str;

    /// Every setting a Location gives this technology, declared once in its
    /// own crate (ADR-0064, amendment 2026-09-26): `reference` where it takes
    /// one, anything else it reads, and an empty list when it takes nothing.
    /// `technology` is its module name, `env!("CARGO_PKG_NAME")`. The shape
    /// is `xcore::settings`, the one a transport's settings take too.
    fn settings(&self) -> &'static Settings;

    /// The contract `reference` describes.
    ///
    /// # Errors
    /// The reference cannot be read, or does not describe a contract.
    fn load(&self, reference: &str) -> Result<Box<dyn Contract>, ContractError>;

    /// The contract a Location's settings describe, as the declaration read
    /// them. Unless the technology reads more, that is its `reference`, or
    /// none, handed to [`ContractFactory::load`] — the one string the C
    /// ABI's `load` carries.
    ///
    /// # Errors
    /// As [`ContractFactory::load`].
    fn configured(&self, settings: &Read) -> Result<Box<dyn Contract>, ContractError> {
        self.load(settings.optional_text("reference").unwrap_or(""))
    }

    /// Read what a Location on `side` gave through
    /// [`ContractFactory::settings`], and build the contract from it: the one
    /// way from a Location's table to a contract.
    ///
    /// # Errors
    /// Every setting the declaration refuses, each naming the technology and
    /// the setting; then whatever [`ContractFactory::configured`] refuses.
    fn open(
        &self,
        side: Applies,
        given: &[(String, Given)],
    ) -> Result<Box<dyn Contract>, ContractError> {
        let read = self
            .settings()
            .read(side, given)
            .map_err(|refused| ContractError::new(refused.to_string()))?;
        self.configured(&read)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use stream::XmipStream;
    use xcore::XmipStreamId;

    /// The smallest contract there is: text, held when it is UTF-8.
    struct Text(ContractDescriptor);

    impl Contract for Text {
        fn descriptor(&self) -> &ContractDescriptor {
            &self.0
        }

        fn identify(&self, stream: &BaseStream) -> Result<bool, ContractError> {
            Ok(stream.media_type() == Some(codec::mime::PLAIN_TEXT))
        }

        fn validate(&self, stream: &BaseStream) -> Result<ValidationResult, ContractError> {
            let issues = match text(stream)? {
                Ok(_) => Vec::new(),
                Err(error) => vec![ValidationIssue::at(
                    "not-text",
                    error.to_string(),
                    format!("byte {}", error.valid_up_to()),
                )],
            };
            Ok(ValidationResult::of(issues))
        }
    }

    struct Factory;

    impl ContractFactory for Factory {
        fn technology(&self) -> &'static str {
            "text"
        }

        fn settings(&self) -> &'static Settings {
            const NONE: &Settings = &Settings::none("xmip-core-contract-text");
            NONE
        }

        fn load(&self, reference: &str) -> Result<Box<dyn Contract>, ContractError> {
            if reference.is_empty() {
                Ok(Box::new(Text(descriptor())))
            } else {
                Err(ContractError {
                    message: format!("text takes no reference, got {reference:?}"),
                })
            }
        }
    }

    fn descriptor() -> ContractDescriptor {
        ContractDescriptor {
            id: ContractId("text".to_string()),
            version: "1".to_string(),
            representation: codec::mime::PLAIN_TEXT.to_string(),
        }
    }

    fn stream(bytes: &[u8], media: Option<&str>) -> XmipStream {
        XmipStream::new(
            XmipStreamId::new(1),
            bytes.to_vec(),
            media.map(xcore::Word::given),
        )
    }

    #[test]
    fn a_contract_identifies_by_representation_and_validates_the_bytes() {
        let contract = Factory.load("").expect("an empty reference should load");
        assert_eq!(contract.descriptor(), &descriptor());
        assert!(
            contract
                .identify(&stream(b"x", Some(codec::mime::PLAIN_TEXT)))
                .expect("bytes in memory should be looked at")
        );
        assert!(
            !contract
                .identify(&stream(b"x", Some(codec::mime::JSON)))
                .expect("bytes in memory should be looked at")
        );
        assert!(
            contract
                .validate(&stream(b"plain", None))
                .expect("bytes in memory should be judged")
                .valid
        );
        let held = contract
            .validate(&stream(&[0xff, 0xfe], None))
            .expect("bytes in memory should be judged");
        assert!(!held.valid);
        assert_eq!(held.issues[0].code, "not-text");
        assert_eq!(held.issues[0].path.as_deref(), Some("byte 0"));
    }

    /// Kept content that cannot be reached.
    struct Gone;

    impl stream::Content for Gone {
        fn reader(&self) -> std::io::Result<Box<dyn std::io::Read + Send + '_>> {
            Err(std::io::Error::other("no chunk"))
        }
    }

    #[test]
    fn content_that_cannot_be_read_is_an_error_never_an_issue() {
        let gone = XmipStream::kept(XmipStreamId::new(2), 5, None, std::sync::Arc::new(Gone));
        let contract = Factory.load("").expect("an empty reference should load");
        let failed = contract
            .validate(&gone)
            .expect_err("content that cannot be read should not be judged");
        assert!(failed.message.contains("no chunk"), "{failed}");
        assert!(
            text(&stream(&[0xff], None))
                .expect("bytes in memory should be read")
                .is_err(),
            "not UTF-8"
        );
    }

    #[test]
    fn a_factory_names_its_technology_and_refuses_what_it_cannot_load() {
        assert_eq!(Factory.technology(), "text");
        let refused = Factory
            .load("schema.xsd")
            .err()
            .expect("a reference text cannot read should be refused");
        assert!(refused.to_string().contains("schema.xsd"));
        assert_eq!(ContractError::new("why").to_string(), "why");
    }

    #[test]
    fn an_issue_is_built_three_ways_and_a_result_is_valid_without_one() {
        let placed = ValidationIssue::at("structure", "paths is missing", "paths");
        assert_eq!(
            placed,
            ValidationIssue::new("structure", "paths is missing", Some("paths".into()))
        );
        let malformed = ValidationIssue::malformed("not JSON");
        assert_eq!(malformed.code, "malformed");
        assert_eq!(malformed.path, None);
        assert!(ValidationResult::of(Vec::new()).valid);
        let held = ValidationResult::of(vec![malformed.clone()]);
        assert!(!held.valid);
        assert_eq!(held.issues.len(), 1);

        let warned = placed.marked(Severity::Warning);
        let passed = ValidationResult::of(vec![warned.clone()]);
        assert!(passed.valid, "a warning lets the Stream through");
        assert_eq!(passed.issues, std::slice::from_ref(&warned), "and is said");
        assert!(!ValidationResult::of(vec![warned, malformed]).valid);
    }
}
