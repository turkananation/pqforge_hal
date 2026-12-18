#![no_main]

use libfuzzer_sys::fuzz_target;
use pqforge_hal_transport::frame::Frame;

fuzz_target!(|data: &[u8]| {
    if let Ok(frame) = Frame::decode(data) {
        let _ = frame.kind();
        let _ = frame.sequence();
        let _ = frame.payload();
        let _ = frame.encode();
    }
});
