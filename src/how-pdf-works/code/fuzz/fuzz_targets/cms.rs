//! Parse the input as CMS SignedData (a signature's /Contents) and as an
//! X.509 certificate, and check whatever chain it carries.
#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    if let Ok(sd) = pdf_core::cms::parse_signed_data(data) {
        for s in &sd.signers {
            let _ = sd.signer_certificate(s);
            let _ = sd.chain(s);
        }
    }
    let _ = pdf_core::cms::parse_certificate(data);
});
