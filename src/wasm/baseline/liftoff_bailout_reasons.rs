// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/baseline/liftoff-bailout-reasons.h

use rt::{Place as _, Ptr, Text as _};

/// Note: If this list changes, also the histogram "V8.LiftoffBailoutReasons"
/// on the chromium side needs to be updated.
/// Deprecating entries is always fine. Repurposing works if you don't care about
/// temporary mix-ups. Increasing the number of reasons {NumBailoutReasons} is
/// more tricky, and might require introducing a new (updated) histogram.
#[repr(i8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LiftoffBailoutReason {
    /// Nothing actually failed.
    NoReason = 0,
    /// Compilation failed, but not because of Liftoff.
    DecodeError = 1,
    /// Liftoff is not implemented on that architecture.
    UnsupportedArchitecture = 2,
    /// More complex code would be needed because a CPU feature is not present.
    MissingCPUFeature = 3,
    /// Liftoff does not implement a complex (and rare) instruction.
    ComplexOperation = 4,
    /// Unimplemented proposals:
    Simd = 5,
    RefTypes = 6,
    ExceptionHandling = 7,
    MultiValue = 8,
    TailCall = 9,
    Atomics = 10,
    BulkMemory = 11,
    NonTrappingFloatToInt = 12,
    GC = 13,
    RelaxedSimd = 14,
    Wasmfx = 15,
    /// A little gap, for forward compatibility.
    /// Any other reason (use rarely; introduce new reasons if this spikes).
    OtherReason = 20,
    /// Marker:
    NumBailoutReasons,
}

#[inline]
pub unsafe fn liftoff_bailout_reason_to_string(reason: LiftoffBailoutReason) -> Ptr<i8> {
    match reason {
        LiftoffBailoutReason::NoReason => c"no bailout".p(),
        LiftoffBailoutReason::DecodeError => c"decode error".p(),
        LiftoffBailoutReason::UnsupportedArchitecture => c"unsupported architecture".p(),
        LiftoffBailoutReason::MissingCPUFeature => c"missing CPU feature".p(),
        LiftoffBailoutReason::ComplexOperation => c"complex operation".p(),
        LiftoffBailoutReason::Simd => c"simd unsupported".p(),
        LiftoffBailoutReason::RefTypes => c"reftypes unsupported".p(),
        LiftoffBailoutReason::ExceptionHandling => c"exception handling unsupported".p(),
        LiftoffBailoutReason::MultiValue => c"multi-value unsupported".p(),
        LiftoffBailoutReason::TailCall => c"tail call unsupported".p(),
        LiftoffBailoutReason::Atomics => c"atomics unsupported".p(),
        LiftoffBailoutReason::BulkMemory => c"bulk memory unsupported".p(),
        LiftoffBailoutReason::NonTrappingFloatToInt => c"non-trapping float-to-int unsupported".p(),
        LiftoffBailoutReason::GC => c"gc unsupported".p(),
        LiftoffBailoutReason::RelaxedSimd => c"relaxed simd unsupported".p(),
        LiftoffBailoutReason::Wasmfx => c"wasmfx unsupported".p(),
        LiftoffBailoutReason::OtherReason => c"other reason".p(),
        LiftoffBailoutReason::NumBailoutReasons => c"num bailout reasons".p(),
    }
}
