// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/sandbox/code-sandboxing-mode.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Sandboxing mode of a unit of code.
///
/// Hardware support allows code to run in a sandboxed execution mode. This enum
/// is used to specify the sandboxing mode that a given unit of code executes in.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CodeSandboxingMode {
    /// When code runs in sandboxed execution mode, it does not write to
    /// out-of-sandbox memory but only to memory inside the sandbox.
    ///
    /// Without hardware sandboxing support, this is only an annotation, but with
    /// hardware sandboxing support enabled, this property is actually enforced at
    /// runtime, for example through the use of memory protection keys.
    ///
    /// Note: hardware sandboxing support is currently experimental and still
    /// allows a number of other memory regions to be accessed by sandboxed code.
    Sandboxed,
    /// In this mode, code can read and write all process' memory.
    Unsandboxed,
}

impl CodeSandboxingMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Unsandboxed as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}
