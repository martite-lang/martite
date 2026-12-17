//! Byte spans into a source file.

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) struct Span {
    pub(crate) start: u32,
    pub(crate) end: u32,
}

impl PartialEq<std::ops::Range<u32>> for Span {
    fn eq(&self, r: &std::ops::Range<u32>) -> bool {
        self.start == r.start && self.end == r.end
    }
}
