#![forbid(unsafe_code)]
//! Cancellation of running tool calls (Chapter 33).
//!
//! Rust can't stop a thread from the outside, so a call is canceled by setting a flag that
//! the tool checks.

use crate::jsonrpc::RequestId;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};

/// Tells one tool call to stop. Clones share the same flag.
#[derive(Debug, Clone, Default)]
pub struct CancelFlag(Arc<AtomicBool>);

impl CancelFlag {
    pub fn cancel(&self) {
        self.0.store(true, Ordering::Release);
    }

    pub fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }

    /// The flag itself, for code that doesn't know this type, such as Project C's scanner.
    pub fn shared(&self) -> Arc<AtomicBool> {
        Arc::clone(&self.0)
    }
}

/// The tool calls that still wait for their reply, by request id.
#[derive(Debug, Clone, Default)]
pub struct ActiveCalls(Arc<Mutex<HashMap<RequestId, CancelFlag>>>);

impl ActiveCalls {
    pub fn start(&self, id: RequestId) -> CancelFlag {
        let flag = CancelFlag::default();
        self.0.lock().expect("calls lock").insert(id, flag.clone());
        flag
    }

    pub fn finish(&self, id: &RequestId) {
        self.0.lock().expect("calls lock").remove(id);
    }

    /// Returns `false` if the call is unknown or already finished, which MCP says to ignore.
    pub fn cancel(&self, id: &RequestId) -> bool {
        let calls = self.0.lock().expect("calls lock");
        calls.get(id).inspect(|flag| flag.cancel()).is_some()
    }

    pub fn cancel_all(&self) {
        let calls = self.0.lock().expect("calls lock");
        calls.values().for_each(CancelFlag::cancel);
    }
}

/// Cancels every call when dropped, so tools stop however the server ends.
pub struct CancelOnDrop(pub ActiveCalls);

impl Drop for CancelOnDrop {
    fn drop(&mut self) {
        self.0.cancel_all();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_named_call_is_cancelled_and_only_while_it_runs() {
        let calls = ActiveCalls::default();
        let first = calls.start(RequestId::Number(1));
        let second = calls.start(RequestId::Text("1".into()));
        assert!(calls.cancel(&RequestId::Number(1)));
        assert!(first.is_cancelled() && !second.is_cancelled());

        calls.finish(&RequestId::Number(1));
        assert!(!calls.cancel(&RequestId::Number(1)));
        calls.cancel_all();
        assert!(second.is_cancelled());
    }
}
