// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/baseline/liftoff-bailout-reasons.h

/// Note: If this list changes, also the histogram "V8.LiftoffBailoutReasons"
/// on the chromium side needs to be updated.
/// Deprecating entries is always fine. Repurposing works if you don't care about
/// temporary mix-ups. Increasing the number of reasons {kNumBailoutReasons} is
/// more tricky, and might require introducing a new (updated) histogram.
pub type LiftoffBailoutReason = i8;
/// Nothing actually failed.
pub const kNoReason: LiftoffBailoutReason = 0;
/// Compilation failed, but not because of Liftoff.
pub const kDecodeError: LiftoffBailoutReason = 1;
/// Liftoff is not implemented on that architecture.
pub const kUnsupportedArchitecture: LiftoffBailoutReason = 2;
/// More complex code would be needed because a CPU feature is not present.
pub const kMissingCPUFeature: LiftoffBailoutReason = 3;
/// Liftoff does not implement a complex (and rare) instruction.
pub const kComplexOperation: LiftoffBailoutReason = 4;
/// Unimplemented proposals:
pub const kSimd: LiftoffBailoutReason = 5;
pub const kRefTypes: LiftoffBailoutReason = 6;
pub const kExceptionHandling: LiftoffBailoutReason = 7;
pub const kMultiValue: LiftoffBailoutReason = 8;
pub const kTailCall: LiftoffBailoutReason = 9;
pub const kAtomics: LiftoffBailoutReason = 10;
pub const kBulkMemory: LiftoffBailoutReason = 11;
pub const kNonTrappingFloatToInt: LiftoffBailoutReason = 12;
pub const kGC: LiftoffBailoutReason = 13;
pub const kRelaxedSimd: LiftoffBailoutReason = 14;
pub const kWasmfx: LiftoffBailoutReason = 15;
/// A little gap, for forward compatibility.
/// Any other reason (use rarely; introduce new reasons if this spikes).
pub const kOtherReason: LiftoffBailoutReason = 20;
/// Marker:
pub const kNumBailoutReasons: LiftoffBailoutReason = 21;

#[inline]
pub unsafe fn LiftoffBailoutReasonToString(reason: LiftoffBailoutReason) -> *const i8 {
    match reason {
        kNoReason => return c"no bailout".as_ptr(),
        kDecodeError => return c"decode error".as_ptr(),
        kUnsupportedArchitecture => return c"unsupported architecture".as_ptr(),
        kMissingCPUFeature => return c"missing CPU feature".as_ptr(),
        kComplexOperation => return c"complex operation".as_ptr(),
        kSimd => return c"simd unsupported".as_ptr(),
        kRefTypes => return c"reftypes unsupported".as_ptr(),
        kExceptionHandling => return c"exception handling unsupported".as_ptr(),
        kMultiValue => return c"multi-value unsupported".as_ptr(),
        kTailCall => return c"tail call unsupported".as_ptr(),
        kAtomics => return c"atomics unsupported".as_ptr(),
        kBulkMemory => return c"bulk memory unsupported".as_ptr(),
        kNonTrappingFloatToInt => return c"non-trapping float-to-int unsupported".as_ptr(),
        kGC => return c"gc unsupported".as_ptr(),
        kRelaxedSimd => return c"relaxed simd unsupported".as_ptr(),
        kWasmfx => return c"wasmfx unsupported".as_ptr(),
        kOtherReason => return c"other reason".as_ptr(),
        kNumBailoutReasons => return c"num bailout reasons".as_ptr(),
        _ => {}
    }
    rt::unreachable()
}
