// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/baseline/liftoff-bailout-reasons.h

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
pub unsafe fn liftoff_bailout_reason_to_string(reason: LiftoffBailoutReason) -> *const i8 {
    match reason {
        LiftoffBailoutReason::NoReason => c"no bailout".as_ptr(),
        LiftoffBailoutReason::DecodeError => c"decode error".as_ptr(),
        LiftoffBailoutReason::UnsupportedArchitecture => c"unsupported architecture".as_ptr(),
        LiftoffBailoutReason::MissingCPUFeature => c"missing CPU feature".as_ptr(),
        LiftoffBailoutReason::ComplexOperation => c"complex operation".as_ptr(),
        LiftoffBailoutReason::Simd => c"simd unsupported".as_ptr(),
        LiftoffBailoutReason::RefTypes => c"reftypes unsupported".as_ptr(),
        LiftoffBailoutReason::ExceptionHandling => c"exception handling unsupported".as_ptr(),
        LiftoffBailoutReason::MultiValue => c"multi-value unsupported".as_ptr(),
        LiftoffBailoutReason::TailCall => c"tail call unsupported".as_ptr(),
        LiftoffBailoutReason::Atomics => c"atomics unsupported".as_ptr(),
        LiftoffBailoutReason::BulkMemory => c"bulk memory unsupported".as_ptr(),
        LiftoffBailoutReason::NonTrappingFloatToInt => c"non-trapping float-to-int unsupported".as_ptr(),
        LiftoffBailoutReason::GC => c"gc unsupported".as_ptr(),
        LiftoffBailoutReason::RelaxedSimd => c"relaxed simd unsupported".as_ptr(),
        LiftoffBailoutReason::Wasmfx => c"wasmfx unsupported".as_ptr(),
        LiftoffBailoutReason::OtherReason => c"other reason".as_ptr(),
        LiftoffBailoutReason::NumBailoutReasons => c"num bailout reasons".as_ptr(),
    }
}
