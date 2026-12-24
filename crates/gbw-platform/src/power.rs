//! Power schemes.

use gbw_domain::PowerScheme;
use windows::{
    Win32::{
        Foundation::{HLOCAL, LocalFree},
        System::Power::{PowerGetActiveScheme, PowerReadFriendlyName},
    },
    core::GUID,
};

use crate::{Result, error::Context, text::from_wide_nul};

/// Reads the active power scheme.
pub fn active_scheme() -> Result<PowerScheme> {
    let mut scheme: *mut GUID = std::ptr::null_mut();
    // SAFETY: `scheme` is a valid out pointer; Windows allocates the GUID.
    unsafe { PowerGetActiveScheme(None, &mut scheme) }
        .ok()
        .context("PowerGetActiveScheme")?;
    // SAFETY: the call succeeded, so `scheme` points to an initialized GUID.
    let guid = unsafe { *scheme };
    // SAFETY: the documentation requires freeing it with `LocalFree`, and the
    // pointer is not used again.
    unsafe { LocalFree(Some(HLOCAL(scheme.cast()))) };

    Ok(PowerScheme {
        id: format!("{guid:?}").to_lowercase(),
        name: friendly_name(&guid)?,
    })
}

fn friendly_name(scheme: &GUID) -> Result<String> {
    let mut bytes = 0_u32;
    // SAFETY: a null buffer asks only for the required size.
    unsafe { PowerReadFriendlyName(None, Some(scheme), None, None, None, &mut bytes) }
        .ok()
        .context("PowerReadFriendlyName")?;

    let mut buffer = vec![0_u16; (bytes as usize).div_ceil(2)];
    // SAFETY: `buffer` is writable for at least `bytes` bytes.
    unsafe {
        PowerReadFriendlyName(
            None,
            Some(scheme),
            None,
            None,
            Some(buffer.as_mut_ptr().cast()),
            &mut bytes,
        )
    }
    .ok()
    .context("PowerReadFriendlyName")?;
    Ok(from_wide_nul(&buffer))
}

#[cfg(test)]
mod tests {
    #[test]
    fn active_scheme_has_a_hyphenated_guid() {
        let scheme = super::active_scheme().unwrap();
        assert_eq!(scheme.id.len(), 36);
        assert_eq!(scheme.id.matches('-').count(), 4);
    }
}
