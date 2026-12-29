use super::*;
pub(super) fn available() -> bool {
    false
}
pub(super) fn formats() -> R<Formats> {
    Ok(Formats::default())
}
pub(super) fn stamp() -> u64 {
    0
}
pub(super) fn read(_: isize, _: Formats) -> R<Native> {
    Err(INVALID.into())
}
pub(super) fn write(_: isize, _: Export, _: Option<u64>) -> R<()> {
    Err(INVALID.into())
}
#[cfg(test)]
pub(super) fn test_owner() -> isize {
    0
}
