/// Decodes a fixed-size UTF-16 buffer up to its first NUL.
pub(crate) fn from_wide_nul(buffer: &[u16]) -> String {
    let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
}

#[cfg(test)]
mod tests {
    use super::from_wide_nul;

    #[test]
    fn stops_at_nul_and_tolerates_its_absence() {
        assert_eq!(from_wide_nul(&[0x61, 0x62, 0, 0x63]), "ab");
        assert_eq!(from_wide_nul(&[0x61, 0x62]), "ab");
        assert_eq!(from_wide_nul(&[]), "");
    }
}
