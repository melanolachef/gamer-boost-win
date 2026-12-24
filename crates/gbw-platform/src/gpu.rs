//! Display adapters, through the vendor-neutral graphics kernel interface.
//!
//! `D3DKMTQueryAdapterInfo` works for any vendor without an SDK or elevation,
//! but whether a sensor is filled in is up to the display driver.

use gbw_domain::{GpuAdapter, Reading};
use windows::Wdk::Graphics::Direct3D::{
    D3DKMT_ADAPTER_PERFDATA, D3DKMT_ADAPTERINFO, D3DKMT_ADAPTERREGISTRYINFO, D3DKMT_CLOSEADAPTER,
    D3DKMT_ENUMADAPTERS2, D3DKMT_QUERYADAPTERINFO, D3DKMTCloseAdapter, D3DKMTEnumAdapters2,
    D3DKMTQueryAdapterInfo, KMTQAITYPE_ADAPTERPERFDATA, KMTQAITYPE_ADAPTERREGISTRYINFO,
    KMTQAITYPE_ADAPTERTYPE, KMTQUERYADAPTERINFOTYPE,
};

use crate::{Result, error::Context, text::from_wide_nul};

/// `SoftwareDevice` bit of `D3DKMT_ADAPTERTYPE`.
const SOFTWARE_DEVICE: u32 = 1 << 2;

struct Adapter(u32);

impl Drop for Adapter {
    fn drop(&mut self) {
        let request = D3DKMT_CLOSEADAPTER { hAdapter: self.0 };
        // SAFETY: the handle is owned by this value and closed exactly once.
        let _ = unsafe { D3DKMTCloseAdapter(&request) };
    }
}

impl Adapter {
    /// # Safety
    ///
    /// `T` must be the plain-data structure documented for `kind`.
    unsafe fn query<T: Default>(&self, kind: KMTQUERYADAPTERINFOTYPE) -> Result<T> {
        let mut data = T::default();
        let mut request = D3DKMT_QUERYADAPTERINFO {
            hAdapter: self.0,
            Type: kind,
            pPrivateDriverData: (&raw mut data).cast(),
            PrivateDriverDataSize: size_of::<T>() as u32,
        };
        // SAFETY: the handle is open, and the buffer is writable for its size
        // and has the layout the caller guarantees.
        unsafe { D3DKMTQueryAdapterInfo(&mut request) }
            .ok()
            .context("D3DKMTQueryAdapterInfo")?;
        Ok(data)
    }

    fn name(&self) -> Result<String> {
        // SAFETY: this is the structure documented for this query.
        let info: D3DKMT_ADAPTERREGISTRYINFO =
            unsafe { self.query(KMTQAITYPE_ADAPTERREGISTRYINFO) }?;
        Ok(from_wide_nul(&info.AdapterString))
    }

    /// Whether this is a software renderer rather than a graphics card.
    fn is_software(&self) -> Result<bool> {
        // SAFETY: `D3DKMT_ADAPTERTYPE` is a single 32-bit set of flags.
        let flags: u32 = unsafe { self.query(KMTQAITYPE_ADAPTERTYPE) }?;
        Ok(flags & SOFTWARE_DEVICE != 0)
    }

    fn temperature(&self) -> Reading<f32> {
        // SAFETY: this is the structure documented for this query.
        match unsafe { self.query::<D3DKMT_ADAPTER_PERFDATA>(KMTQAITYPE_ADAPTERPERFDATA) } {
            Ok(data) => decode_temperature(data.Temperature),
            Err(error) => Reading::unavailable(error.to_string()),
        }
    }
}

/// Converts the driver's tenths of a degree. Drivers without a sensor leave
/// the field at zero, which must not be shown as a real temperature.
fn decode_temperature(deci_celsius: u32) -> Reading<f32> {
    match deci_celsius {
        0 => Reading::unavailable("the display driver does not report a temperature"),
        value => Reading::available(value as f32 / 10.0),
    }
}

/// Lists hardware display adapters.
///
/// An adapter whose type cannot be read is kept rather than silently hidden.
pub fn adapters() -> Result<Vec<GpuAdapter>> {
    let mut request = D3DKMT_ENUMADAPTERS2::default();
    // SAFETY: a null array asks only for the maximum adapter count.
    unsafe { D3DKMTEnumAdapters2(&mut request) }
        .ok()
        .context("D3DKMTEnumAdapters2")?;

    let mut infos = vec![D3DKMT_ADAPTERINFO::default(); request.NumAdapters as usize];
    request.pAdapters = infos.as_mut_ptr();
    // SAFETY: `pAdapters` is writable for `NumAdapters` elements.
    unsafe { D3DKMTEnumAdapters2(&mut request) }
        .ok()
        .context("D3DKMTEnumAdapters2")?;
    infos.truncate(request.NumAdapters as usize);

    // Take ownership of every handle before querying, so all are closed.
    let adapters: Vec<_> = infos.iter().map(|info| Adapter(info.hAdapter)).collect();
    Ok(adapters
        .iter()
        .filter(|adapter| !adapter.is_software().unwrap_or(false))
        .map(|adapter| GpuAdapter {
            name: adapter.name().into(),
            temperature_celsius: adapter.temperature(),
        })
        .collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn zero_temperature_is_unavailable() {
        assert_eq!(decode_temperature(0).value(), None);
        assert_eq!(decode_temperature(485).value(), Some(&48.5));
    }

    #[test]
    fn enumeration_succeeds() {
        // The machine may have no usable GPU (CI), so only success is checked.
        adapters().unwrap();
    }
}
