//! VXE / ATK wireless mice over the 16-byte "WE/ATK" vendor protocol.
//!
//! These receivers expose two vendor-defined HID collections: a small feature-report
//! collection used only for identification (`Usage Page 0xFF04`, 8 bytes) and the actual
//! command channel (`Usage Page 0xFF02`, 17-byte interrupt in **and** out). There are no
//! feature reports on the command channel, so a probe built around `send_feature_report`
//! never reaches the mouse.
//!
//! Frame layout: a report ID followed by a 16-byte payload.
//! ```text
//! request:  [0]=0x08 (report id) [1]=cmd [2..14]=args [15]=0x4D - sum([1..15])
//! reply:    [0]=0x08 (report id) [1]=cmd [5]=len [6]=percent [7]=charging [8..9]=millivolts
//! ```
//! The checksum covers the 15 payload bytes only and deliberately excludes the report ID.
//!
//! Protocol details follow the OpenMouse `mouse-protocol` ATK driver
//! (`src/drivers/atk/hid.ts`, `BATTERY_COMMAND = 0x04`), which documents
//! `0x373b:0x1085` as the "Wireless mouse -1k dongle" of the VXE R1 SE/SE+. The framing was
//! verified against a live 373b:1085 receiver.

use super::{BatteryCollector, BatterySource, DeviceBattery, DeviceType};
use hidapi::HidDevice;
use std::time::{Duration, Instant};

pub const VXE_VID: u16 = 0x373b;

/// Receivers known to speak the ATK/WE framing.
pub const ATK_PIDS: [u16; 4] = [
    0x1085, // VXE R1 SE / SE+ "Wireless mouse -1k dongle"
    0xf58a, // VXE R1 Pro Max receiver
    0xf58e, // VXE R1 Compx receiver
    0x10c9, // ATK Nearlink / "NK mouse NANO dongle"
];

/// The command channel is published under this usage page; identification uses 0xFF04.
const ATK_USAGE_PAGE: u16 = 0xFF02;

const REPORT_ID: u8 = 0x08;
const PAYLOAD_LEN: usize = 16;
const FRAME_LEN: usize = PAYLOAD_LEN + 1;

/// Payload offset of the echoed command byte (report ID occupies index 0).
const REPLY_CMD_OFF: usize = 1;
/// Payload offset of the data length byte.
const REPLY_LEN_OFF: usize = 5;
/// Payload offset of the first data byte (percentage).
const REPLY_DATA_OFF: usize = 6;
const MAX_DATA_LEN: usize = 10;

const CMD_BATTERY: u8 = 0x04;
const CHECKSUM_BASE: u8 = 0x4D;

const ATTEMPTS: u8 = 3;
const REPLY_TIMEOUT_MS: i32 = 250;

pub struct VxeAtkCollector;

impl VxeAtkCollector {
    pub fn new() -> Self {
        Self
    }
}

/// Builds a 17-byte ATK frame (report ID + payload) for `cmd_id`.
pub fn frame_query(cmd_id: u8) -> [u8; FRAME_LEN] {
    let mut b = [0u8; FRAME_LEN];
    b[0] = REPORT_ID;
    b[1] = cmd_id;
    let sum: u16 = b[1..PAYLOAD_LEN].iter().map(|&x| x as u16).sum();
    b[PAYLOAD_LEN] = (CHECKSUM_BASE as u16).wrapping_sub(sum) as u8;
    b
}

/// True when `frame[15]` is the checksum of `frame[1..15]`.
pub fn has_valid_checksum(frame: &[u8]) -> bool {
    if frame.len() < FRAME_LEN {
        return false;
    }
    let sum: u16 = frame[1..PAYLOAD_LEN].iter().map(|&x| x as u16).sum();
    (CHECKSUM_BASE as u16).wrapping_sub(sum) as u8 == frame[PAYLOAD_LEN]
}

/// Decodes a battery reply into `(percentage, charging, millivolts)`.
pub fn parse_battery_reply(frame: &[u8]) -> Option<(u8, bool, Option<u16>)> {
    if frame.len() < REPLY_DATA_OFF || !has_valid_checksum(frame) {
        return None;
    }
    if frame[REPLY_CMD_OFF] != CMD_BATTERY {
        return None;
    }

    let len = (frame[REPLY_LEN_OFF] as usize).min(MAX_DATA_LEN);
    if len < 1 || frame.len() < REPLY_DATA_OFF + len {
        return None;
    }

    let percentage = frame[REPLY_DATA_OFF].min(100);
    let charging = len >= 2 && frame[REPLY_DATA_OFF + 1] != 0;
    let millivolts = if len >= 4 {
        let mv = ((frame[REPLY_DATA_OFF + 2] as u16) << 8) | frame[REPLY_DATA_OFF + 3] as u16;
        (mv > 0).then_some(mv)
    } else {
        None
    };

    Some((percentage, charging, millivolts))
}

/// Resolves a friendly name, preferring the model table over the generic USB string.
pub fn resolve_atk_name(pid: u16, product_string: Option<&str>) -> String {
    let model = match pid {
        0x1085 => Some("VXE R1 SE / SE+"),
        0xf58a => Some("VXE R1 Pro Max"),
        0xf58e => Some("VXE R1"),
        0x10c9 => Some("VXE / ATK Nearlink"),
        _ => None,
    };
    if let Some(m) = model {
        return m.to_string();
    }

    if let Some(s) = product_string {
        let trimmed = s.trim();
        if !trimmed.is_empty() {
            return trimmed
                .replace("Wireless mouse -1k dongle", "VXE Wireless Mouse")
                .replace(" dongle", "")
                .replace(" Dongle", "")
                .replace("Receiver", "Receiver")
                .trim()
                .to_string();
        }
    }

    format!("ATK Wireless Mouse ({:04x})", pid)
}

fn drain(device: &HidDevice) {
    let mut buf = [0u8; FRAME_LEN];
    for _ in 0..32 {
        match device.read_timeout(&mut buf, 5) {
            Ok(n) if n > 0 => continue,
            // Ok(0) is a timeout, Err is a dead handle: both mean "nothing left to drain".
            _ => break,
        }
    }
}

/// Sends the battery query and returns the decoded `(percentage, charging)`.
///
/// The mouse sleeps when idle, so the first frame after a pause is frequently dropped and the
/// query is retried a few times before giving up.
pub fn read_atk_battery(device: &HidDevice) -> Option<(u8, bool)> {
    drain(device);

    for _ in 0..ATTEMPTS {
        if device.write(&frame_query(CMD_BATTERY)).is_err() {
            break;
        }

        let deadline = Instant::now() + Duration::from_millis(REPLY_TIMEOUT_MS as u64);
        let mut buf = [0u8; FRAME_LEN];
        let mut saw_report = false;
        while Instant::now() < deadline {
            let Ok(n) = device.read_timeout(&mut buf, 50) else {
                break;
            };
            if n == 0 {
                continue;
            }
            saw_report = true;
            if let Some((percentage, charging, _mv)) = parse_battery_reply(&buf[..n]) {
                return Some((percentage, charging));
            }
        }

        // Total silence means the receiver has nothing to relay: the mouse is switched off or
        // asleep. Measured on a 373b:1085 receiver, not one of the retries ever produced a
        // reply in that state, so retrying only burns the shared poll thread. A device that
        // answers with unrelated or malformed frames is a different case and is still retried.
        if !saw_report {
            break;
        }

        std::thread::sleep(Duration::from_millis(20));
    }

    None
}

impl BatteryCollector for VxeAtkCollector {
    fn poll_devices(&self) -> Vec<DeviceBattery> {
        super::with_hid_api(move |api| {
            let mut devices = Vec::new();
            let mut seen_ids = std::collections::HashSet::new();

            // The command channel is the 0xFF02 collection; several other collections share the
            // same VID/PID (keyboard, consumer control, the 0xFF04 identify channel), and writing
            // the frame to any of them fails harmlessly, so the usage page is only a preference.
            let mut candidates: Vec<_> = api
                .device_list()
                .filter(|d| d.vendor_id() == VXE_VID && ATK_PIDS.contains(&d.product_id()))
                .collect();
            candidates.sort_by_key(|d| u8::from(d.usage_page() != ATK_USAGE_PAGE));

            for dev_info in candidates {
                let pid = dev_info.product_id();
                let serial = dev_info
                    .serial_number()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .unwrap_or_else(|| dev_info.path().to_string_lossy().to_string());

                let id = format!("vxe_atk_{:04x}_{}", pid, serial);

                // Skip only a device that was already read successfully. Recording the id
                // before the read would let a non-command collection under the same VID/PID
                // claim the id and hide the real one behind it.
                if seen_ids.contains(&id) {
                    continue;
                }

                let Ok(device) = dev_info.open_device(&api) else {
                    continue;
                };

                let Some((percentage, is_charging)) = read_atk_battery(&device) else {
                    continue;
                };

                seen_ids.insert(id.clone());

                let name = resolve_atk_name(pid, dev_info.product_string());

                devices.push(DeviceBattery::new(
                    id,
                    name,
                    DeviceType::Mouse,
                    percentage,
                    is_charging,
                    true,
                    BatterySource::VxeAtkHid,
                ));
            }

            devices
        })
        .unwrap_or_default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_frame_query_layout() {
        let f = frame_query(CMD_BATTERY);
        assert_eq!(f.len(), FRAME_LEN);
        assert_eq!(f[0], REPORT_ID);
        assert_eq!(f[1], CMD_BATTERY);
        // Only the command byte is non-zero, so the checksum is 0x4D - 0x04.
        assert_eq!(f[PAYLOAD_LEN], 0x49);
        assert!(has_valid_checksum(&f));
    }

    #[test]
    fn test_checksum_rejects_corruption() {
        let mut f = frame_query(CMD_BATTERY);
        f[5] = 0x01;
        assert!(!has_valid_checksum(&f));
        f[PAYLOAD_LEN] = frame_query(CMD_BATTERY)[PAYLOAD_LEN];
        f[5] = 0x00;
        assert!(has_valid_checksum(&f));
    }

    #[test]
    fn test_parse_live_reply() {
        // Captured from a 373b:1085 receiver: 45 %, not charging. The receiver only declares
        // two data bytes (`len=0x02`) even though the frame physically carries a voltage pair,
        // so millivolts must stay None until the firmware reports a four-byte payload.
        let frame = [
            0x08, 0x04, 0x00, 0x00, 0x00, 0x02, 0x2D, 0x00, 0x0E, 0xF2, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x1A,
        ];
        assert!(has_valid_checksum(&frame));
        assert_eq!(parse_battery_reply(&frame), Some((45, false, None)));
    }

    #[test]
    fn test_parse_live_reply_full_charge() {
        // Captured from the same receiver once the mouse had charged: 100 %, not charging.
        let frame = [
            0x08, 0x04, 0x00, 0x00, 0x00, 0x02, 0x64, 0x00, 0x10, 0x1D, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0xB6,
        ];
        assert!(has_valid_checksum(&frame));
        assert_eq!(parse_battery_reply(&frame), Some((100, false, None)));
    }

    #[test]
    fn test_parse_accepts_zero_percent() {
        // A genuinely empty battery reports 0 with a valid payload. That is a real reading and
        // has to survive parsing; it is the "no reply at all" case that means the mouse is off.
        let mut frame = [0u8; FRAME_LEN];
        frame[0] = REPORT_ID;
        frame[1] = CMD_BATTERY;
        frame[REPLY_LEN_OFF] = 0x02;
        frame[REPLY_DATA_OFF] = 0x00;
        let sum: u16 = frame[1..PAYLOAD_LEN].iter().map(|&x| x as u16).sum();
        frame[PAYLOAD_LEN] = (CHECKSUM_BASE as u16).wrapping_sub(sum) as u8;
        assert_eq!(parse_battery_reply(&frame), Some((0, false, None)));
    }

    #[test]
    fn test_parse_rejects_ack_without_data() {
        // The receiver ACKs unknown commands with a zero-length payload; that is not a reading.
        let mut frame = [0u8; FRAME_LEN];
        frame[0] = REPORT_ID;
        frame[1] = CMD_BATTERY;
        frame[REPLY_LEN_OFF] = 0x00;
        let sum: u16 = frame[1..PAYLOAD_LEN].iter().map(|&x| x as u16).sum();
        frame[PAYLOAD_LEN] = (CHECKSUM_BASE as u16).wrapping_sub(sum) as u8;
        assert_eq!(parse_battery_reply(&frame), None);
    }

    #[test]
    fn test_parse_rejects_foreign_command() {
        let mut frame = [
            0x08, 0x04, 0x00, 0x00, 0x00, 0x02, 0x2D, 0x00, 0x0E, 0xF2, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x1A,
        ];
        frame[1] = 0x12;
        assert_eq!(parse_battery_reply(&frame), None);
    }

    #[test]
    fn test_parse_rejects_bad_checksum() {
        let frame = [
            0x08, 0x04, 0x00, 0x00, 0x00, 0x02, 0x2D, 0x00, 0x0E, 0xF2, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00,
        ];
        assert_eq!(parse_battery_reply(&frame), None);
    }

    #[test]
    fn test_percentage_is_clamped() {
        let mut frame = [
            0x08, 0x04, 0x00, 0x00, 0x00, 0x02, 0x2D, 0x00, 0x0E, 0xF2, 0x00, 0x00, 0x00, 0x00,
            0x00, 0x00, 0x00,
        ];
        frame[REPLY_DATA_OFF] = 0xFF;
        let sum: u16 = frame[1..PAYLOAD_LEN].iter().map(|&x| x as u16).sum();
        frame[PAYLOAD_LEN] = (CHECKSUM_BASE as u16).wrapping_sub(sum) as u8;
        assert_eq!(parse_battery_reply(&frame).map(|r| r.0), Some(100));
    }

    #[test]
    fn test_name_resolution() {
        assert_eq!(
            resolve_atk_name(0x1085, Some("Wireless mouse -1k dongle")),
            "VXE R1 SE / SE+"
        );
        assert_eq!(
            resolve_atk_name(0x9999, Some("Wireless mouse -1k dongle")),
            "VXE Wireless Mouse"
        );
        assert_eq!(resolve_atk_name(0x9999, None), "ATK Wireless Mouse (9999)");
    }

    /// Reads the real receiver attached to this machine. Run with `--ignored`.
    #[test]
    #[ignore]
    fn live_reads_real_receiver() {
        // Diagnostic: dump every 373b collection so a silent no-detect can be traced.
        if let Some(rows) = crate::battery::with_hid_api(|api| {
            let mut out = Vec::new();
            for d in api.device_list() {
                if d.vendor_id() == VXE_VID {
                    out.push(format!(
                        "pid={:04x} usage_page=0x{:04x} usage=0x{:04x} iface={} path={}",
                        d.product_id(),
                        d.usage_page(),
                        d.usage(),
                        d.interface_number(),
                        d.path().to_string_lossy()
                    ));
                }
            }
            out
        }) {
            println!("--- 373b collections ({}) ---", rows.len());
            for r in rows {
                println!("{r}");
            }
        }

        let devices = VxeAtkCollector::new().poll_devices();
        println!("detected {} ATK device(s)", devices.len());
        for d in &devices {
            println!(
                "  {} -> {}% charging={} type={:?} source={}",
                d.name,
                d.percentage,
                d.is_charging,
                d.device_type,
                d.source.display_name()
            );
        }
        assert!(!devices.is_empty(), "ATK collector found nothing");
    }
}