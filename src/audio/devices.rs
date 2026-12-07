//! Active render (output) endpoints and their friendly names.

use windows::core::Result;
use windows::Win32::Devices::FunctionDiscovery::PKEY_Device_FriendlyName;
use windows::Win32::Media::Audio::{eRender, IMMDevice, IMMDeviceEnumerator, MMDeviceEnumerator, DEVICE_STATE_ACTIVE};
use windows::Win32::System::Com::StructuredStorage::PropVariantToStringAlloc;
use windows::Win32::System::Com::{CoCreateInstance, CoTaskMemFree, CLSCTX_ALL, STGM_READ};

pub struct Device {
    /// Stable endpoint id (survives renames and reboots).
    pub id: String,
    pub name: String,
    pub raw: IMMDevice,
}

pub fn list_render() -> Result<Vec<Device>> {
    unsafe {
        let enumerator: IMMDeviceEnumerator = CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL)?;
        let collection = enumerator.EnumAudioEndpoints(eRender, DEVICE_STATE_ACTIVE)?;
        let mut out = Vec::new();
        for i in 0..collection.GetCount()? {
            let raw = collection.Item(i)?;
            let name = friendly_name(&raw).unwrap_or_default();
            let id = endpoint_id(&raw).unwrap_or_default();
            out.push(Device { id, name, raw });
        }
        Ok(out)
    }
}

unsafe fn friendly_name(dev: &IMMDevice) -> Result<String> {
    let store = dev.OpenPropertyStore(STGM_READ)?;
    let value = store.GetValue(&PKEY_Device_FriendlyName)?;
    let wide = PropVariantToStringAlloc(&value)?;
    let name = wide.to_string().unwrap_or_default();
    CoTaskMemFree(Some(wide.0 as *const _));
    Ok(name)
}

unsafe fn endpoint_id(dev: &IMMDevice) -> Result<String> {
    let wide = dev.GetId()?;
    let id = wide.to_string().unwrap_or_default();
    CoTaskMemFree(Some(wide.0 as *const _));
    Ok(id)
}
