//! Toggling a Logitech keyboard's top row between media keys and F1-F12.
//!
//! Logitech keyboards keep this mode in firmware: pressing Fn+Esc flips it, and
//! the same switch is exposed over HID++ 2.0 as the "Fn inversion" feature. This
//! module talks to the keyboard directly through the IOHID device API, so no
//! Logitech software has to be installed.
//!
//! Feature 0x40A3 answers with a four-byte struct whose second byte is the
//! current mode; writing the struct back with that byte flipped is what Fn+Esc
//! does. Older keyboards expose 0x40A2 or 0x40A0, which use a single byte.

use core_foundation::base::{CFRelease, CFTypeRef, TCFType};
use core_foundation::number::{CFNumber, CFNumberRef};
use core_foundation::string::{CFString, CFStringRef};
use std::ffi::{c_char, c_void};
use std::time::Duration;
use winlane::{tr, trf};

// HID++ report framing for Bluetooth Low Energy keyboards.
const REPORT_ID: u8 = 0x11;
const REPORT_LENGTH: usize = 20;
const DEVICE_INDEX: u8 = 0xFF;
const SOFTWARE_ID: u8 = 0x0F;

const REPORT_TYPE_INPUT: i32 = 0;
const REPORT_TYPE_OUTPUT: i32 = 1;

const FEATURE_FN_INVERSION_V2: u16 = 0x40A3;
const FEATURE_FN_INVERSION_NEW: u16 = 0x40A2;
const FEATURE_FN_INVERSION: u16 = 0x40A0;

const LOGITECH_VENDOR_ID: i32 = 0x046D;

type IOHIDDeviceRef = *mut c_void;

#[link(name = "IOKit", kind = "framework")]
unsafe extern "C" {
    fn IOServiceMatching(name: *const c_char) -> CFTypeRef;
    fn IOServiceGetMatchingServices(main_port: u32, matching: CFTypeRef, existing: *mut u32)
    -> i32;
    fn IOIteratorNext(iterator: u32) -> u32;
    fn IOObjectRelease(object: u32) -> i32;
    fn IOHIDDeviceCreate(allocator: CFTypeRef, service: u32) -> IOHIDDeviceRef;
    fn IOHIDDeviceGetProperty(device: IOHIDDeviceRef, key: CFStringRef) -> CFTypeRef;
    fn IOHIDDeviceOpen(device: IOHIDDeviceRef, options: u32) -> i32;
    fn IOHIDDeviceClose(device: IOHIDDeviceRef, options: u32) -> i32;
    fn IOHIDDeviceSetReport(
        device: IOHIDDeviceRef,
        report_type: i32,
        report_id: isize,
        report: *const u8,
        length: isize,
    ) -> i32;
    fn IOHIDDeviceGetReport(
        device: IOHIDDeviceRef,
        report_type: i32,
        report_id: isize,
        report: *mut u8,
        length: *mut isize,
    ) -> i32;
}

/// What the top row of the keyboard sends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    MediaKeys,
    FunctionKeys,
}

impl Row {
    fn from_state(state: u8) -> Self {
        // Logitech reports the row as inverted when the media functions are
        // primary, which is the default on these keyboards.
        if state == 0 {
            Self::FunctionKeys
        } else {
            Self::MediaKeys
        }
    }

    fn state(self) -> u8 {
        match self {
            Self::MediaKeys => 1,
            Self::FunctionKeys => 0,
        }
    }

    fn toggled(self) -> Self {
        match self {
            Self::MediaKeys => Self::FunctionKeys,
            Self::FunctionKeys => Self::MediaKeys,
        }
    }
}

pub fn notice(row: Row) -> String {
    match row {
        Row::MediaKeys => tr!("键盘顶部功能键行：多媒体键", "Keyboard top row: media keys"),
        Row::FunctionKeys => tr!("键盘顶部功能键行：F1–F12", "Keyboard top row: F1–F12"),
    }
    .to_string()
}

enum Protocol {
    /// Four-byte mode struct, with the current mode in the second byte.
    Struct,
    /// Single inverted flag.
    Flag,
}

/// An open connection to a Logitech keyboard that exposes the Fn row switch.
pub struct Target {
    device: IOHIDDeviceRef,
    feature: u8,
    protocol: Protocol,
    name: String,
}

impl Drop for Target {
    fn drop(&mut self) {
        // SAFETY: The handle was opened in Target::find and is owned here.
        unsafe {
            IOHIDDeviceClose(self.device, 0);
            CFRelease(self.device as CFTypeRef);
        }
    }
}

impl Target {
    /// Find and open the first Logitech keyboard supporting the Fn row switch.
    /// Opening a device and reading properties does not change any setting.
    pub fn find() -> Result<Self, String> {
        // SAFETY: IOServiceMatching returns a dictionary owned by the caller, and
        // IOServiceGetMatchingServices consumes that reference.
        let matching = unsafe { IOServiceMatching(c"IOHIDDevice".as_ptr()) };
        if matching.is_null() {
            return Err(unavailable());
        }
        let mut iterator = 0u32;
        // SAFETY: The matching dictionary is valid and the out-parameter is sized.
        if unsafe { IOServiceGetMatchingServices(0, matching, &mut iterator) } != 0 {
            return Err(unavailable());
        }
        loop {
            // SAFETY: The iterator stays valid until it is released below.
            let service = unsafe { IOIteratorNext(iterator) };
            if service == 0 {
                break;
            }
            // SAFETY: IOHIDDeviceCreate retains the service, so it can be released.
            let device = unsafe { IOHIDDeviceCreate(std::ptr::null(), service) };
            unsafe { IOObjectRelease(service) };
            if device.is_null() {
                continue;
            }
            if property_i32(device, "VendorID") != Some(LOGITECH_VENDOR_ID) {
                unsafe { CFRelease(device as CFTypeRef) };
                continue;
            }
            let name = property_string(device, "Product").unwrap_or_else(|| "Logitech".into());
            // Only keyboards that answer for the Fn inversion feature are used; any
            // other Logitech device is closed again straight away.
            if unsafe { IOHIDDeviceOpen(device, 0) } == 0 {
                let mut target = Target {
                    device,
                    feature: 0,
                    protocol: Protocol::Flag,
                    name,
                };
                if target.locate() {
                    unsafe { IOObjectRelease(iterator) };
                    return Ok(target);
                }
                // SAFETY: locate opened the device; dropping the target closes and releases it.
                drop(target);
            } else {
                unsafe { CFRelease(device as CFTypeRef) };
            }
        }
        unsafe { IOObjectRelease(iterator) };
        Err(unavailable())
    }

    fn locate(&mut self) -> bool {
        for (feature, protocol) in [
            (FEATURE_FN_INVERSION_V2, Protocol::Struct),
            (FEATURE_FN_INVERSION_NEW, Protocol::Flag),
            (FEATURE_FN_INVERSION, Protocol::Flag),
        ] {
            let query = [(feature >> 8) as u8, (feature & 0xFF) as u8];
            if let Ok(reply) = self.request(0x00, 0x00, &query)
                && let Some(&index) = reply.first()
                && index != 0
            {
                self.feature = index;
                self.protocol = protocol;
                return true;
            }
        }
        false
    }

    /// Read the current row, flip it, and return what the keyboard reports next.
    pub fn toggle(&mut self) -> Result<Row, String> {
        let next = self.row()?.toggled();
        self.write(next)?;
        self.row()
    }

    /// Current mode, read without changing it.
    pub fn row(&mut self) -> Result<Row, String> {
        let reply = self.request(self.feature, 0x00, &[])?;
        let offset = match self.protocol {
            Protocol::Struct => 1,
            Protocol::Flag => 0,
        };
        let state = *reply.get(offset).ok_or_else(|| unreadable(&self.name))?;
        Ok(Row::from_state(state))
    }

    fn write(&mut self, row: Row) -> Result<(), String> {
        match self.protocol {
            Protocol::Struct => {
                // Write the whole struct back so the remaining fields keep their values.
                let mut params = self.request(self.feature, 0x00, &[])?;
                params.truncate(4);
                match params.get_mut(1) {
                    Some(state) => *state = row.state(),
                    None => return Err(unreadable(&self.name)),
                }
                self.request(self.feature, 0x01, &params).map(|_| ())
            }
            Protocol::Flag => self.request(self.feature, 0x01, &[row.state()]).map(|_| ()),
        }
    }

    fn request(&mut self, feature: u8, function: u8, params: &[u8]) -> Result<Vec<u8>, String> {
        let mut packet = [0u8; REPORT_LENGTH];
        packet[0] = REPORT_ID;
        packet[1] = DEVICE_INDEX;
        packet[2] = feature;
        packet[3] = (function << 4) | SOFTWARE_ID;
        let end = 4 + params.len();
        if end > packet.len() {
            return Err(unreadable(&self.name));
        }
        packet[4..end].copy_from_slice(params);
        // SAFETY: packet is a fully initialised output report for this device.
        let status = unsafe {
            IOHIDDeviceSetReport(
                self.device,
                REPORT_TYPE_OUTPUT,
                REPORT_ID as isize,
                packet.as_ptr(),
                packet.len() as isize,
            )
        };
        if status != 0 {
            return Err(unreadable(&self.name));
        }
        for _ in 0..8 {
            let mut buffer = [0u8; 64];
            let mut length = buffer.len() as isize;
            // SAFETY: buffer offers `length` writable bytes for the input report.
            let status = unsafe {
                IOHIDDeviceGetReport(
                    self.device,
                    REPORT_TYPE_INPUT,
                    REPORT_ID as isize,
                    buffer.as_mut_ptr(),
                    &mut length,
                )
            };
            if status != 0 {
                return Err(unreadable(&self.name));
            }
            let reply = &buffer[..(length as usize).min(buffer.len())];
            if reply.len() > 4
                && reply[1] == DEVICE_INDEX
                && reply[2] == feature
                && (reply[3] >> 4) == function
            {
                return Ok(reply[4..].to_vec());
            }
            std::thread::sleep(Duration::from_millis(2));
        }
        Err(unreadable(&self.name))
    }
}

fn property_i32(device: IOHIDDeviceRef, key: &str) -> Option<i32> {
    let key = CFString::new(key);
    // SAFETY: device is an IOHIDDevice and the key outlives the call.
    let value = unsafe { IOHIDDeviceGetProperty(device, key.as_concrete_TypeRef()) };
    if value.is_null() {
        return None;
    }
    // SAFETY: A HID property value is a Core Foundation object borrowed from the device.
    let number = unsafe { CFNumber::wrap_under_get_rule(value as CFNumberRef) };
    number.to_i32()
}

fn property_string(device: IOHIDDeviceRef, key: &str) -> Option<String> {
    let key = CFString::new(key);
    // SAFETY: device is an IOHIDDevice and the key outlives the call.
    let value = unsafe { IOHIDDeviceGetProperty(device, key.as_concrete_TypeRef()) };
    if value.is_null() {
        return None;
    }
    // SAFETY: A HID string property is a Core Foundation object borrowed from the device.
    let text = unsafe { CFString::wrap_under_get_rule(value as CFStringRef) };
    Some(text.to_string())
}

fn unavailable() -> String {
    tr!(
        "没有找到可切换的 Logitech 键盘；键盘睡眠时请先按一下再试。",
        "No switchable Logitech keyboard found. Press a key to wake the keyboard and try again."
    )
    .to_string()
}

fn unreadable(name: &str) -> String {
    trf!(
        "无法读写键盘“{}”的当前模式。",
        "Could not read or write the current mode of keyboard “{}”.",
        name
    )
}
