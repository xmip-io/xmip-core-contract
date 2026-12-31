//! The Stream a technology's tests read: text as bytes, with or without a
//! media type, under one `XmipStreamId`. Every technology's tests built this
//! themselves until ADR-0044 moved it here; it sits behind the `test-support`
//! feature so a technology enables it from its dev-dependencies and ships
//! nothing of it.

use stream::XmipStream;
use xcore::XmipStreamId;

/// `text` as a Stream with no media type.
#[must_use]
pub fn stream(text: &str) -> XmipStream {
    stream_as(text, None)
}

/// `text` as a Stream with `media_type`, when one is given.
#[must_use]
pub fn stream_as(text: &str, media_type: Option<&str>) -> XmipStream {
    XmipStream::new(
        XmipStreamId::new(1),
        text.as_bytes().to_vec(),
        media_type.map(xcore::Word::given),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_fixture_carries_the_text_and_the_media_type_it_was_given() {
        let bare = stream("x");
        assert_eq!(bare.load(), Ok(&b"x"[..]));
        assert_eq!(bare.media_type(), None);
        let typed = stream_as("{}", Some(codec::mime::JSON));
        assert_eq!(typed.load(), Ok(&b"{}"[..]));
        assert_eq!(typed.media_type(), Some(codec::mime::JSON));
    }
}
