// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/globals.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::include::v8_internal::{
    GB, Internals, KB, MB, kApiTaggedSize, kGarbageCollectionReasonMaxValue, kHeapObjectTag,
    kPtrComprCageBaseAlignment, kSmiShiftSize, kSmiTagSize, kSmiValueSize, kWasmCodePointerTableReservationSize,
};
use crate::opaque::{AdaptArgumentsTag, GCEpochTag, JSDispatchHandleAliasTag, SharedFlagTag};
use crate::src::base::flags::{Flags, base_op_or_T_T_62dcf};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::numbers::double::uint64_to_double;
#[cfg(feature = "v8")]
use crate::src::base::bit_field::{
    BitField_u32_0_32_usize, BitField_u32_32_20_usize, BitField_u32_52_11_usize, base_kShift_07636, base_kShift_185f4,
    base_kShift_615b6,
};
#[cfg(feature = "v8")]
use crate::src::base::build_config::kPageSizeBits;
#[cfg(feature = "v8")]
use crate::src::base::enum_set::EnumSet;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::StrongAlias;

/// Minimum stack size in KB required by compilers.
pub const kStackSpaceRequiredForCompilation: i32 = 40;

/// In order to emit more efficient stack checks in optimized code,
/// deoptimization may implicitly exceed the V8 stack limit by this many bytes.
/// Stack checks in functions with `difference between optimized and unoptimized
/// stack frame sizes <= slack` can simply emit the simple stack check.
pub const kStackLimitSlackForDeoptimizationInBytes: i32 = 256;

// Sanity-check, assuming that we aim for a real OS stack size of at least 1MB.
const _: () = assert!(984 * KB + kStackLimitSlackForDeoptimizationInBytes <= MB);

/// This constant is used for detecting whether the machine has >= 4GB of
/// physical memory by checking the max old space size.
pub const kShortBuiltinCallsOldSpaceSizeThreshold: usize = 2 * GB as usize;

// -----------------------------------------------------------------------------
// Constants

pub const kMaxInt: i32 = 0x7FFFFFFF;

pub const kMinInt: i32 = i32::MIN;

pub const kMaxInt8: i32 = (1 << 7) - 1;

pub const kMinInt8: i32 = -(1 << 7);

pub const kMaxUInt8: i32 = (1 << 8) - 1;

pub const kMaxInt16: i32 = (1 << 15) - 1;

pub const kMinInt16: i32 = -(1 << 15);

pub const kMaxUInt16: i32 = (1 << 16) - 1;

pub static kMaxUInt16_: rt::Const<i32> = rt::Const::new(kMaxUInt16);

pub const kMaxInt31: i32 = kMaxInt / 2;

pub const kMinInt31: i32 = kMinInt / 2;

pub const kMaxUInt32: u32 = 0xFFFF_FFFF;

pub static kMaxUInt32_: rt::Const<u32> = rt::Const::new(kMaxUInt32);

pub const kMaxUInt64: usize = 0xFFFF_FFFF_FFFF_FFFF;

pub static kMaxUInt64_: rt::Const<usize> = rt::Const::new(kMaxUInt64);

pub const kUInt8Size: i32 = size_of::<u8>() as i32;

pub const kByteSize: i32 = 1;

pub const kCharSize: i32 = size_of::<i8>() as i32;

/// NOLINT
pub const kShortSize: i32 = size_of::<i16>() as i32;

pub const kInt16Size: i32 = size_of::<i16>() as i32;

pub const kUInt16Size: i32 = size_of::<u16>() as i32;

pub const kIntSize: i32 = size_of::<i32>() as i32;

pub const kInt32Size: i32 = size_of::<i32>() as i32;

pub const kUInt32Size: i32 = size_of::<u32>() as i32;

pub const kInt64Size: i32 = size_of::<isize>() as i32;

pub const kUInt64Size: i32 = size_of::<usize>() as i32;

pub const kSizetSize: i32 = size_of::<usize>() as i32;

pub const kFloat16Size: i32 = size_of::<u16>() as i32;

pub const kFloatSize: i32 = size_of::<f32>() as i32;

pub const kDoubleSize: i32 = size_of::<f64>() as i32;

pub const kIntptrSize: i32 = size_of::<isize>() as i32;

pub const kUIntptrSize: i32 = size_of::<usize>() as i32;

pub const kSystemPointerSize: i32 = size_of::<*mut rt::c_void>() as i32;

pub static kSystemPointerSize_: rt::Const<i32> = rt::Const::new(kSystemPointerSize);

pub const kSystemPointerHexDigits: i32 = if kSystemPointerSize == 4 { 8 } else { 12 };

pub const kPCOnStackSize: i32 = kSystemPointerSize;

pub const kFPOnStackSize: i32 = kSystemPointerSize;

pub const kElidedFrameSlots: i32 = kPCOnStackSize / kSystemPointerSize;

pub const kDoubleSizeLog2: i32 = 3;

/// The maximal length of the string representation for a double value.
/// 1) The max length for values in the scientific notation (e.g.
/// "-2.2250738585072020E-308"). is 24:
/// - 17 decimal digits, see base::kBase10MaximalLength (dtoa.h)
/// - 1 sign
/// - 1 decimal point
/// - 1 E or e
/// - 1 exponent sign
/// - 3 exponent
/// 2) The max length for values in the decimal notation (e.g.,
/// "-0.0000012345678901234567") is 25:
/// - 1 sign
/// - 1 digit
/// - 1 decimal point
/// - 5 zeros
/// - 17 decimal digits
pub const kMaxDoubleStringLength: i32 = 25;

/// Total wasm code space per engine (i.e. per process) is limited to make
/// certain attacks that rely on heap spraying harder.
/// Do not access directly, but via the {--wasm-max-committed-code-mb} flag.
/// Just below 4GB, such that {kMaxWasmCodeMemory} fits in a 32-bit size_t.
pub const kMaxCommittedWasmCodeMB: u32 = 4095;

/// Use 1024 MB limit for code spaces on other platforms. This is smaller than
/// the total allowed code space (kMaxWasmCodeMemory) to avoid unnecessarily
/// big reservations, and to ensure that distances within a code space fit
/// within a 32-bit signed integer.
pub const kDefaultMaxWasmCodeSpaceSizeMb: u32 = 1024;

/// Align IsolateData to a most common CPU cache line size.
pub const kIsolateDataAlignment: usize = 64;

pub const kSystemPointerSizeLog2: i32 = 3;

pub const kPlatformRequiresCodeRange: bool = true;

pub const kMaximalCodeRangeSize: usize = (512 * MB) as usize;

/// OS page.
pub const kMinExpectedOSPageSize: usize = (4 * KB) as usize;

pub const kMinimumCodeRangeSize: usize = (64 * MB) as usize;

pub const kReservedCodeRangePages: usize = 0;

/// These constants define the total trusted space memory per process.
pub const kMaximalTrustedRangeSize: usize = (1 * GB) as usize;

const _: () = assert!(kSystemPointerSize == 1 << kSystemPointerSizeLog2);

const _: () =
    assert!(kSystemPointerSize == kInt64Size, "Pointer compression can be enabled only for 64-bit architectures");

pub const kTaggedSize: i32 = kInt32Size;

pub static kTaggedSize_: rt::Const<i32> = rt::Const::new(kTaggedSize);

pub const kTaggedSizeLog2: i32 = 2;

/// The name used for virtual address space reservations backing the pointer
/// tables. This name is mostly useful for debugging/inspecting and should be
/// visible in e.g. /proc/$pid/maps if the system supports setting names on
/// virtual memory ranges (PR_SET_VMA_ANON_NAME on Linux).
/// TODO(saelo): It might be nicer to have one name per table type, e.g.
/// v8-external-pointer-table, v8-trusted-pointer-table, etc.
pub static kPointerTableAddressSpaceName: rt::Global<*const i8> = rt::Global::new(c"v8-pointer-table".as_ptr());

#[cfg(feature = "v8")]
pub const kNullJSDispatchHandle: StrongAlias<JSDispatchHandleAliasTag, u32> =
    StrongAlias::<JSDispatchHandleAliasTag, u32> { value_: 0, _of: std::marker::PhantomData };

#[cfg(feature = "v8")]
pub static kNullJSDispatchHandle_: rt::Const<StrongAlias<JSDispatchHandleAliasTag, u32>> =
    rt::Const::new(kNullJSDispatchHandle);

pub const kJSDispatchTableEntrySize: i32 = 32;

pub const kJSDispatchTableEntrySizeLog2: i32 = 5;

pub const kJSDispatchTableReservationSize: usize = (16 * kJSDispatchTableEntrySize * MB) as usize;

/// The maximum number of entries in a JSDispatchTable.
pub const kMaxJSDispatchEntries: usize = kJSDispatchTableReservationSize / kJSDispatchTableEntrySize as usize;

pub const kJSDispatchHandleShift: u32 = 8;

const _: () = assert!(
    (1i32 << (32 - kJSDispatchHandleShift)) as usize == kMaxJSDispatchEntries,
    "kJSDispatchTableReservationSize and kJSDispatchEntryHandleShift don't match"
);

const _: () = assert!(kTaggedSize == 1 << kTaggedSizeLog2);

const _: () = assert!((kTaggedSize == 8) as i32 == false as i32);

const _: () = assert!(size_of::<u32>() == kTaggedSize as usize);

const _: () = assert!(size_of::<i32>() == kTaggedSize as usize);

const _: () = assert!(kTaggedSize == kApiTaggedSize);

// To support 8GB heaps, all allocations are aligned to at least 8 bytes.

/// This type defines the raw storage type for external (or off-V8 heap) pointers
/// stored on V8 heap.
pub const kExternalPointerSlotSize: i32 = size_of::<u32>() as i32;

const _: () = assert!(kExternalPointerSlotSize == kTaggedSize);

/// The storage type for pointers referring to CppHeap objects stored on the V8
/// heap.
pub const kCppHeapPointerSlotSize: i32 = size_of::<u32>() as i32;

const _: () = assert!(kCppHeapPointerSlotSize as usize == size_of::<u32>());

// When the sandbox is enabled, trusted pointers are indices into the trusted
// pointer table. Otherwise they are regular tagged pointers.

pub const kTrustedPointerSize: i32 = size_of::<u32>() as i32;

/// Pointers between trusted objects use compressed pointers with the trusted
/// space base when the sandbox is enabled. Otherwise, they are regular tagged
/// pointers. Either way, they are always kTaggedSize fields.
pub const kProtectedPointerSize: i32 = kTaggedSize;

#[cfg(feature = "v8")]
pub const kJSDispatchHandleSize: i32 = size_of::<StrongAlias<JSDispatchHandleAliasTag, u32>>() as i32;

/// Dispatch handle constant used as a placeholder. This is currently used by
/// compilers when generating JS calls. In that case, the actual dispatch handle
/// value is only loaded by the low-level MacroAssembler operations, but a
/// placeholder value is necessary prior to that to satisfy linkage constraints.
/// TODO(saelo): instead, we could let the compiler load the dispatch handle
/// from the JSFunction and then use a MacroAssembler operation that uses the
/// dispatch handle directly. We just need to be sure that no GC can happen
/// between the load of the dispatch handle and the use.
#[cfg(feature = "v8")]
pub const kPlaceholderDispatchHandle: StrongAlias<JSDispatchHandleAliasTag, u32> =
    StrongAlias::<JSDispatchHandleAliasTag, u32> { value_: 0, _of: std::marker::PhantomData };

#[cfg(feature = "v8")]
pub static kPlaceholderDispatchHandle_: rt::Const<StrongAlias<JSDispatchHandleAliasTag, u32>> =
    rt::Const::new(kPlaceholderDispatchHandle);

/// Dispatch handle constant that can be used for direct calls when it is known
/// that the callee doesn't use the dispatch handle. This is for example the
/// case when performing direct calls to JS builtins.
#[cfg(feature = "v8")]
pub const kInvalidDispatchHandle: StrongAlias<JSDispatchHandleAliasTag, u32> =
    StrongAlias::<JSDispatchHandleAliasTag, u32> {
        value_: 0xffffffff << kJSDispatchHandleShift,
        _of: std::marker::PhantomData,
    };

#[cfg(feature = "v8")]
pub static kInvalidDispatchHandle_: rt::Const<StrongAlias<JSDispatchHandleAliasTag, u32>> =
    rt::Const::new(kInvalidDispatchHandle);

pub const kEmbedderDataSlotSize: i32 = 2 * kTaggedSize;

pub const kEmbedderDataSlotSizeInTaggedSlots: i32 = kEmbedderDataSlotSize / kTaggedSize;

const _: () = assert!(kEmbedderDataSlotSize >= kSystemPointerSize);

pub const kExternalAllocationSoftLimit: usize = Internals::kExternalAllocationSoftLimit;

pub static kExternalAllocationSoftLimit_: rt::Const<usize> = rt::Const::new(kExternalAllocationSoftLimit);

/// Maximum object size that gets allocated into regular pages. Objects larger
/// than that size are allocated in large object space and are never moved in
/// memory. This also applies to new space allocation, since objects are never
/// migrated from new space to large object space. Takes double alignment into
/// account.
///
/// Current value: half of the page size.
#[cfg(feature = "v8")]
pub const kMaxRegularHeapObjectSize: i32 = 1 << (kPageSizeBits - 1);

#[cfg(feature = "unittests")]
pub static kMaxRegularHeapObjectSize_: rt::Const<i32> = rt::Const::new(kMaxRegularHeapObjectSize);

pub const kBitsPerByte: i32 = 8;

pub const kBitsPerByteLog2: i32 = 3;

pub const kBitsPerSystemPointer: i32 = kSystemPointerSize * kBitsPerByte;

pub const kBitsPerSystemPointerLog2: i32 = kSystemPointerSizeLog2 + kBitsPerByteLog2;

pub const kBitsPerInt: i32 = kIntSize * kBitsPerByte;

/// Quiet NaNs have bits 51 to 62 set, possibly the sign bit, and no
/// other bits set.
pub const kQuietNaNMask: usize = 0xfff << 51;

pub static kQuietNaNMask_: rt::Const<usize> = rt::Const::new(kQuietNaNMask);

pub const kOneByteSize: i32 = kCharSize;

/// 128 bit SIMD value size.
pub const kSimd128Size: i32 = 16;

/// Half of 128 bit SIMD value size.
pub const kSimd128HalfSize: i32 = kSimd128Size / 2;

/// 256 bit SIMD value size.
pub const kSimd256Size: i32 = 32;

pub const kContiguousReadOnlyReservationSize: usize = (16 * MB) as usize;

const _: () = assert!(!kPlatformRequiresCodeRange || kMinimumCodeRangeSize >= (64 * MB) as usize);

/// The mask here can be used to check whether any Tagged<T> (cage doesn't matter
/// here) is contained in RO space as follows:
///   ((address & kContiguousReadOnlySpaceMask) == 0) => "object in RO space"
/// See `HeapLayout::InReadOnlySpace()` for usage.
///
/// E.g., for a 8MiB contiguous region:
/// ```
///   0x00000000ffffffff  // (kPtrComprCageBaseAlignment-1)
/// ^ 0x00000000007fffff  // (kContiguousReadOnlyReservationSize - 1)
/// = 0x00000000ff800000  // kContiguousReadOnlySpaceMask
/// ```
pub const kContiguousReadOnlySpaceMask: usize =
    (kPtrComprCageBaseAlignment - 1) ^ (kContiguousReadOnlyReservationSize - 1);

// -----------------------------------------------------------------------------
// Declarations for use in both the preparser and the rest of V8.

// The Strict Mode (ECMA-262 5th edition, 4.2.2).

pub type LanguageMode = bool;
pub mod language_mode {
    pub const kSloppy: bool = false;
    pub const kStrict: bool = true;
}

pub const LanguageModeSize: usize = 2;

#[inline]
pub unsafe fn hash_value(mode: LanguageMode) -> usize { mode as usize }

#[inline]
pub unsafe fn LanguageMode2String(mode: LanguageMode) -> *const i8 {
    match mode as i32 {
        0 /* kSloppy */ => return c"sloppy".as_ptr(),
        1 /* kStrict */ => return c"strict".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[inline]
pub unsafe fn op_shl_LanguageMode(os: *mut ostream, mode: LanguageMode) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, LanguageMode2String(mode))
}

#[inline]
pub unsafe fn is_sloppy(language_mode: LanguageMode) -> bool { language_mode == language_mode::kSloppy }

#[inline]
pub unsafe fn is_strict(language_mode: LanguageMode) -> bool { language_mode != language_mode::kSloppy }

#[inline]
pub unsafe fn construct_language_mode(strict_bit: bool) -> LanguageMode { strict_bit }

/// Return kStrict if either of the language modes is kStrict, or kSloppy
/// otherwise.
#[inline]
pub unsafe fn stricter_language_mode(mode1: LanguageMode, mode2: LanguageMode) -> LanguageMode {
    const { assert!(LanguageModeSize == 2) };
    mode1 | mode2
}

/// A non-keyed store is of the form a.x = foo or a["x"] = foo whereas
/// a keyed store is of the form a[expression] = foo.
pub type StoreOrigin = i32;
pub mod store_origin {
    pub const kMaybeKeyed: i32 = 0;
    pub const kNamed: i32 = 1;
}

pub type TypeofMode = i32;
pub mod typeof_mode {
    pub const kInside: i32 = 0;
    pub const kNotInside: i32 = 1;
}

pub type ContextMode = i32;
pub mod context_mode {
    pub const kNoContextCells: i32 = 0;
    pub const kHasContextCells: i32 = 1;
}

/// Whether floating point registers should be saved (and restored).
pub type SaveFPRegsMode = i32;
pub mod save_fp_regs_mode {
    pub const kIgnore: i32 = 0;
    pub const kSave: i32 = 1;
}

/// This enum describes the ownership semantics of a trusted pointer.
pub type TrustedPointerMode = i32;
pub mod trusted_pointer_mode {
    /// A regular reference from one HeapObject to another one through a trusted
    /// pointer, where the referenced object should be kept alive as long as the
    /// referencing object is alive.
    pub const kStrong: i32 = 0;
    /// A reference from one HeapObject to another one through a trusted pointer
    /// with custom ownership semantics. Used for example for references from
    /// JSFunctions to Code objects which follow custom weak ownership semantics.
    pub const kCustom: i32 = 1;
}

/// Whether arguments are passed on a known stack location or through a
/// register.
pub type ArgvMode = i32;
pub mod argv_mode {
    pub const kStack: i32 = 0;
    pub const kRegister: i32 = 1;
}

pub type CallApiCallbackMode = i32;
pub mod call_api_callback_mode {
    /// This version of CallApiCallback used by IC system, it gets additional
    /// target function argument which is used both for stack trace reconstruction
    /// in case exception is thrown inside the callback and for callback
    /// side-effects checking by debugger.
    pub const kGeneric: i32 = 0;
    // The following two versions are used for generating calls from optimized
    // code. They don't need to support side effects checking because function
    // will be deoptimized when side effects checking is enabled, and they don't
    // get the target function because it can be reconstructed from the lazy
    // deopt info in case exception is thrown.

    /// This version is used for compiling code when Isolate profiling or runtime
    /// call stats is disabled. The code that uses this version must be created
    /// with a dependency on NoProfilingProtector.
    pub const kOptimizedNoProfiling: i32 = 1;
    /// This version contains a dynamic check for enabled profiler and it supports
    /// runtime call stats.
    pub const kOptimized: i32 = 2;
}

/// This constant is used to indicate that feedback is embedded in the bytecode
/// itself.
pub const kFeedbackIsEmbedded: i32 = -1;

/// This constant is used as an sentinel value for embedded feedback in
/// byteocode, indicating an uninitialized state.
pub const kUninitializedEmbeddedFeedback: i32 = 0;

/// The bytecode operand indices for embedded feedback. Unary bytecodes only
/// have a single operand (the embedded feedback itself), while binary and
/// compare bytecodes carry the embedded feedback as their second operand.
pub const kUnaryEmbeddedFeedbackOperandIndex: i32 = 0;

pub const kEmbeddedFeedbackOperandIndex: i32 = 1;

/// Invalid pointer value used for passing the "not intercepted" result from
/// CallNamedInterceptorXXXX/CallIndexedInterceptorXXX builtins to caller.
pub const kNotInterceptedSentinel: u32 = kHeapObjectTag as u32;

/// ExtendedMap kinds.
pub type ExtendedMapKind = u8;
pub mod extended_map_kind {
    pub const kJSInterceptorMap: u8 = 0;
}

#[inline]
pub unsafe fn ExtendedMapKindToString(kind: ExtendedMapKind) -> *const i8 {
    match kind {
        extended_map_kind::kJSInterceptorMap => return c"JSInterceptorMap".as_ptr(),
        _ => {}
    }
    c"<corrupt>".as_ptr()
}

#[inline]
pub unsafe fn op_shl_ExtendedMapKind(os: *mut ostream, kind: ExtendedMapKind) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, ExtendedMapKindToString(kind))
}

/// This constant is used as an undefined value when passing source positions.
pub const kNoSourcePosition: i32 = -1;

/// This constant is used to signal the function entry implicit stack check
/// bytecode offset.
pub const kFunctionEntryBytecodeOffset: i32 = -1;

/// This constant is used to signal the function exit interrupt budget handling
/// bytecode offset.
pub const kFunctionExitBytecodeOffset: i32 = -1;

/// This constant is used to indicate missing deoptimization information.
pub const kNoDeoptimizationId: i32 = -1;

/// Deoptimize bailout kind:
/// - Eager: a check failed in the optimized code and deoptimization happens
///   immediately.
/// - Lazy: the code has been marked as dependent on some assumption which
///   is checked elsewhere and can trigger deoptimization the next time the
///   code is executed.
pub type DeoptimizeKind = u8;
pub mod deoptimize_kind {
    pub const kEager: u8 = 0;
    pub const kLazyAfterFastCall: u8 = 1;
    pub const kLazy: u8 = 2;
}

pub const kLastDeoptimizeKind: DeoptimizeKind = deoptimize_kind::kLazy;

pub const kDeoptimizeKindCount: i32 = kLastDeoptimizeKind as i32 + 1;

/// Indicates whether the lookup is related to sloppy-mode block-scoped
/// function hoisting, and is a synthetic assignment for that.
pub type LookupHoistingMode = i32;
pub mod lookup_hoisting_mode {
    pub const kNormal: i32 = 0;
    pub const kLegacySloppy: i32 = 1;
}

const _: () = assert!(kSmiValueSize <= 32, "Unsupported Smi tagging scheme");

// Smi sign bit position must be 32-bit aligned so we can use sign extension
// instructions on 64-bit architectures without additional shifts.
const _: () = assert!((kSmiValueSize + kSmiShiftSize + kSmiTagSize) % 32 == 0, "Unsupported Smi tagging scheme");

/// Mask for the sign bit in a smi.
pub const kSmiSignMask: isize = (1usize << (kSmiValueSize + kSmiShiftSize + kSmiTagSize - 1)) as isize;

/// Mask applied to an integer hash so the result fits in a non-negative Smi
/// payload (safe to pass to Smi::FromInt). One bit narrower than the Smi value
/// field so the sign bit stays clear. Route Smi-stored integer hashes through
/// SmiHash32 / SmiHash64 (utils.h) so they all share this mask.
pub const kSmiHashMask: u32 = ((1usize << (kSmiValueSize - 1)) - 1) as u32;

/// Desired alignment for tagged pointers.
pub const kObjectAlignmentBits: i32 = kTaggedSizeLog2;

pub const kObjectAlignment: isize = (1i32 << kObjectAlignmentBits) as isize;

pub const kObjectAlignmentMask: isize = kObjectAlignment - 1;

/// Desired alignment for system pointers.
pub const kPointerAlignment: isize = (1i32 << kSystemPointerSizeLog2) as isize;

pub const kPointerAlignmentMask: isize = kPointerAlignment - 1;

/// Desired alignment for double values.
pub const kDoubleAlignment: isize = 8;

pub const kDoubleAlignmentMask: isize = kDoubleAlignment - 1;

// Desired alignment for generated code is 64 bytes on x64 (to allow 64-bytes
// loop header alignment) and 32 bytes (to improve cache line utilization) on
// other architectures.

pub const kCodeAlignmentBits: i32 = 6;

pub const kCodeAlignment: isize = (1i32 << kCodeAlignmentBits) as isize;

pub const kWeakHeapObjectMask: usize = 1 << 1;

/// The lower 32 bits of the cleared weak reference value is always equal to
/// the |kClearedWeakHeapObjectLower32| constant but on 64-bit architectures
/// the value of the upper 32 bits part may be
/// 1) zero when pointer compression is disabled or for a kClearedWeakValue
///    constant,
/// 2) upper 32 bits of the respective cage base when pointer compression is
///    enabled (this is useful for detecting cases when a cleared value loaded
///    from once cage is written to another cage).
/// Note, that real heap objects can't have lower 32 bits equal to 3 because
/// this offset belongs to page header. So, in either case it's enough to
/// compare only the lower 32 bits of a Tagged<MaybeObject> value in order to
/// figure out if it's a cleared reference or not.
pub const kClearedWeakHeapObjectLower32: u32 = 3;

// Zap-value: The value used for zapping dead objects.
// Should be a recognizable hex value tagged as a failure.

pub const kClearedFreeMemoryValue: usize = 0;

pub const kZapValue: usize = 0xdeadbeedbeadbeef;

pub const kGlobalHandleZapValue: usize = 0x1baffed00baffedf;

pub const kTracedHandleEagerResetZapValue: usize = 0x1beffedaabaffedf;

pub const kTracedHandleMinorGCResetZapValue: usize = 0x1beffedeebaffedf;

pub const kTracedHandleMinorGCWeakResetZapValue: usize = 0x1beffed11baffedf;

pub const kTracedHandleFullGCResetZapValue: usize = 0x1beffed77baffedf;

pub type HeapObjectReferenceType = i32;
pub mod heap_object_reference_type {
    pub const WEAK: i32 = 0;
    pub const STRONG: i32 = 1;
}

pub type ArgumentsType = i32;
pub mod arguments_type {
    pub const kRuntime: i32 = 0;
    pub const kJS: i32 = 1;
}

// -----------------------------------------------------------------------------
// Miscellaneous

/// NOTE: SpaceIterator depends on AllocationSpace enumeration values being
/// consecutive.
pub type AllocationSpace = u32;
/// Immortal, immovable and immutable objects,
pub const RO_SPACE: AllocationSpace = 0;
/// Young generation space for regular objects collected
/// with Scavenger/MinorMS.
pub const NEW_SPACE: AllocationSpace = 1;
/// Old generation regular object space.
pub const OLD_SPACE: AllocationSpace = 2;
/// Old generation code object space, marked executable.
pub const CODE_SPACE: AllocationSpace = 3;
/// Space shared between multiple isolates. Optional.
pub const SHARED_SPACE: AllocationSpace = 4;
/// Space for trusted objects. When the sandbox is enabled,
/// this space will be located outside of it so that objects in
/// it cannot directly be corrupted by an attacker.
pub const TRUSTED_SPACE: AllocationSpace = 5;
/// Trusted space but for shared objects. Optional.
pub const SHARED_TRUSTED_SPACE: AllocationSpace = 6;
/// Young generation large object space.
pub const NEW_LO_SPACE: AllocationSpace = 7;
/// Old generation large object space.
pub const LO_SPACE: AllocationSpace = 8;
/// Old generation large code object space.
pub const CODE_LO_SPACE: AllocationSpace = 9;
/// Space shared between multiple isolates. Optional.
pub const SHARED_LO_SPACE: AllocationSpace = 10;
/// Like TRUSTED_SPACE but for shared large objects.
pub const SHARED_TRUSTED_LO_SPACE: AllocationSpace = 11;
/// Like TRUSTED_SPACE but for large objects.
pub const TRUSTED_LO_SPACE: AllocationSpace = 12;
pub const FIRST_SPACE: AllocationSpace = RO_SPACE;
pub const LAST_SPACE: AllocationSpace = TRUSTED_LO_SPACE;
pub const FIRST_MUTABLE_SPACE: AllocationSpace = NEW_SPACE;
pub const LAST_MUTABLE_SPACE: AllocationSpace = TRUSTED_LO_SPACE;
pub const FIRST_GROWABLE_PAGED_SPACE: AllocationSpace = OLD_SPACE;
pub const LAST_GROWABLE_PAGED_SPACE: AllocationSpace = SHARED_TRUSTED_SPACE;
pub const FIRST_SWEEPABLE_SPACE: AllocationSpace = NEW_SPACE;
pub const LAST_SWEEPABLE_SPACE: AllocationSpace = SHARED_TRUSTED_SPACE;

const _: () = assert!(FIRST_SPACE as i32 == 0);

#[inline]
pub unsafe fn IsAnyCodeSpace(space: AllocationSpace) -> bool { space == CODE_SPACE || space == CODE_LO_SPACE }

#[inline]
pub unsafe fn IsAnyTrustedSpace(space: AllocationSpace) -> bool {
    space == TRUSTED_SPACE
        || space == TRUSTED_LO_SPACE
        || space == SHARED_TRUSTED_SPACE
        || space == SHARED_TRUSTED_LO_SPACE
}

#[inline]
pub unsafe fn IsAnyWritableSharedSpace(space: AllocationSpace) -> bool {
    space == SHARED_SPACE
        || space == SHARED_LO_SPACE
        || space == SHARED_TRUSTED_SPACE
        || space == SHARED_TRUSTED_LO_SPACE
}

#[inline]
pub unsafe fn IsAnyNewSpace(space: AllocationSpace) -> bool { space == NEW_SPACE || space == NEW_LO_SPACE }

#[inline]
pub unsafe fn IsAnyLargeSpace(space: AllocationSpace) -> bool {
    space == NEW_LO_SPACE
        || space == LO_SPACE
        || space == CODE_LO_SPACE
        || space == SHARED_LO_SPACE
        || space == TRUSTED_LO_SPACE
}

#[inline]
pub unsafe fn ToString_AllocationSpace(space: AllocationSpace) -> *const i8 {
    match space {
        RO_SPACE => return c"read_only_space".as_ptr(),
        NEW_SPACE => return c"new_space".as_ptr(),
        OLD_SPACE => return c"old_space".as_ptr(),
        CODE_SPACE => return c"code_space".as_ptr(),
        SHARED_SPACE => return c"shared_space".as_ptr(),
        TRUSTED_SPACE => return c"trusted_space".as_ptr(),
        SHARED_TRUSTED_SPACE => return c"shared_trusted_space".as_ptr(),
        NEW_LO_SPACE => return c"new_large_object_space".as_ptr(),
        LO_SPACE => return c"large_object_space".as_ptr(),
        CODE_LO_SPACE => return c"code_large_object_space".as_ptr(),
        SHARED_LO_SPACE => return c"shared_large_object_space".as_ptr(),
        SHARED_TRUSTED_LO_SPACE => return c"shared_trusted_large_object_space".as_ptr(),
        TRUSTED_LO_SPACE => return c"trusted_large_object_space".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[inline]
pub unsafe fn op_shl_AllocationSpace(os: *mut ostream, space: AllocationSpace) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, ToString_AllocationSpace(space))
}

pub type AllocationType = u8;
pub mod allocation_type {
    /// Regular object allocated in NEW_SPACE or NEW_LO_SPACE.
    pub const kYoung: u8 = 0;
    /// Regular object allocated in OLD_SPACE or LO_SPACE.
    pub const kOld: u8 = 1;
    /// InstructionStream object allocated in CODE_SPACE or CODE_LO_SPACE.
    pub const kCode: u8 = 2;
    /// Map object allocated in OLD_SPACE.
    pub const kMap: u8 = 3;
    /// Object allocated in RO_SPACE.
    pub const kReadOnly: u8 = 4;
    /// Regular object allocated in OLD_SPACE in the shared heap.
    pub const kSharedOld: u8 = 5;
    /// Map object in OLD_SPACE in the shared heap.
    pub const kSharedMap: u8 = 6;
    /// Trusted objects in TRUSTED_SPACE in the shared heap.
    pub const kSharedTrusted: u8 = 7;
    /// Object allocated in TRUSTED_SPACE or TRUSTED_LO_SPACE.
    pub const kTrusted: u8 = 8;
}

#[inline]
pub unsafe fn ToString(kind: AllocationType) -> *const i8 {
    match kind {
        allocation_type::kYoung => return c"Young".as_ptr(),
        allocation_type::kOld => return c"Old".as_ptr(),
        allocation_type::kCode => return c"Code".as_ptr(),
        allocation_type::kMap => return c"Map".as_ptr(),
        allocation_type::kReadOnly => return c"ReadOnly".as_ptr(),
        allocation_type::kSharedOld => return c"SharedOld".as_ptr(),
        allocation_type::kSharedMap => return c"SharedMap".as_ptr(),
        allocation_type::kTrusted => return c"Trusted".as_ptr(),
        allocation_type::kSharedTrusted => return c"SharedTrusted".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[inline]
pub unsafe fn op_shl_AllocationType(os: *mut ostream, type_: AllocationType) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(os, ToString(type_))
}

pub type RequestedGCKind = u8;
pub mod requested_gc_kind {
    pub const kMajor: u8 = 1;
    pub const kLastResort: u8 = 1 << 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationHint {
    pub may_grow_: bool,
}

impl AllocationHint {
    #[inline]
    pub unsafe fn new() -> Self { Self { may_grow_: false } }

    #[inline]
    pub unsafe fn WithMayGrow(self) -> Self { Self::new_bool(true) }

    #[inline]
    pub unsafe fn MayGrow(self) -> bool { self.may_grow_ }

    #[inline]
    pub unsafe fn new_bool(may_grow: bool) -> Self { Self { may_grow_: may_grow } }
}

/// Reason for a garbage collection.
///
/// These values are persisted to logs. Entries should not be renumbered and
/// numeric values should never be reused. If you add new items here, update
/// src/tools/metrics/histograms/enums.xml in chromium.
pub type GarbageCollectionReason = i32;
pub mod garbage_collection_reason {
    pub const kUnknown: i32 = 0;
    pub const kAllocationFailure: i32 = 1;
    pub const kAllocationLimit: i32 = 2;
    pub const kContextDisposal: i32 = 3;
    pub const kCountersExtension: i32 = 4;
    pub const kDebugger: i32 = 5;
    pub const kDeserializer: i32 = 6;
    pub const kExternalMemoryPressure: i32 = 7;
    pub const kFinalizeMarkingViaStackGuard: i32 = 8;
    pub const kFinalizeMarkingViaTask: i32 = 9;
    pub const kFullHashtable: i32 = 10;
    pub const kHeapProfiler: i32 = 11;
    pub const kTask: i32 = 12;
    pub const kLastResort: i32 = 13;
    pub const kLowMemoryNotification: i32 = 14;
    pub const kMakeHeapIterable: i32 = 15;
    pub const kMemoryPressure: i32 = 16;
    pub const kMemoryReducer: i32 = 17;
    pub const kRuntime: i32 = 18;
    pub const kSamplingProfiler: i32 = 19;
    pub const kSnapshotCreator: i32 = 20;
    pub const kTesting: i32 = 21;
    pub const kExternalFinalize: i32 = 22;
    pub const kGlobalAllocationLimit: i32 = 23;
    pub const kMeasureMemory: i32 = 24;
    pub const kBackgroundAllocationFailure: i32 = 25;
    pub const kFinalizeConcurrentMinorMS: i32 = 26;
    pub const kCppHeapAllocationFailure: i32 = 27;
    pub const kFrozen: i32 = 28;
    pub const kIdleContextDisposal: i32 = 29;
    pub const kFinalizeMinorMSForMajorGC: i32 = 30;
    pub const NUM_REASONS: i32 = 31;
}

const _: () = assert!(
    kGarbageCollectionReasonMaxValue == garbage_collection_reason::NUM_REASONS - 1,
    "The value of kGarbageCollectionReasonMaxValue is inconsistent."
);

#[inline]
pub unsafe fn ToString_GarbageCollectionReason(reason: GarbageCollectionReason) -> *const i8 {
    match reason {
        garbage_collection_reason::kAllocationFailure => return c"allocation failure".as_ptr(),
        garbage_collection_reason::kAllocationLimit => return c"allocation limit".as_ptr(),
        garbage_collection_reason::kContextDisposal => return c"context disposal".as_ptr(),
        garbage_collection_reason::kCountersExtension => return c"counters extension".as_ptr(),
        garbage_collection_reason::kDebugger => return c"debugger".as_ptr(),
        garbage_collection_reason::kDeserializer => return c"deserialize".as_ptr(),
        garbage_collection_reason::kExternalMemoryPressure => return c"external memory pressure".as_ptr(),
        garbage_collection_reason::kFinalizeMarkingViaStackGuard => {
            return c"finalize incremental marking via stack guard".as_ptr();
        }
        garbage_collection_reason::kFinalizeMarkingViaTask => return c"finalize incremental marking via task".as_ptr(),
        garbage_collection_reason::kFullHashtable => return c"full hash-table".as_ptr(),
        garbage_collection_reason::kHeapProfiler => return c"heap profiler".as_ptr(),
        garbage_collection_reason::kTask => return c"task".as_ptr(),
        garbage_collection_reason::kLastResort => return c"last resort".as_ptr(),
        garbage_collection_reason::kLowMemoryNotification => return c"low memory notification".as_ptr(),
        garbage_collection_reason::kMakeHeapIterable => return c"make heap iterable".as_ptr(),
        garbage_collection_reason::kMemoryPressure => return c"memory pressure".as_ptr(),
        garbage_collection_reason::kMemoryReducer => return c"memory reducer".as_ptr(),
        garbage_collection_reason::kRuntime => return c"runtime".as_ptr(),
        garbage_collection_reason::kSamplingProfiler => return c"sampling profiler".as_ptr(),
        garbage_collection_reason::kSnapshotCreator => return c"snapshot creator".as_ptr(),
        garbage_collection_reason::kTesting => return c"testing".as_ptr(),
        garbage_collection_reason::kExternalFinalize => return c"external finalize".as_ptr(),
        garbage_collection_reason::kGlobalAllocationLimit => return c"global allocation limit".as_ptr(),
        garbage_collection_reason::kMeasureMemory => return c"measure memory".as_ptr(),
        garbage_collection_reason::kUnknown => return c"unknown".as_ptr(),
        garbage_collection_reason::kBackgroundAllocationFailure => return c"background allocation failure".as_ptr(),
        garbage_collection_reason::kFinalizeConcurrentMinorMS => return c"finalize concurrent MinorMS".as_ptr(),
        garbage_collection_reason::kFinalizeMinorMSForMajorGC => return c"finalize MinorMS for major GC".as_ptr(),
        garbage_collection_reason::kCppHeapAllocationFailure => return c"CppHeap allocation failure".as_ptr(),
        garbage_collection_reason::kFrozen => return c"frozen".as_ptr(),
        garbage_collection_reason::kIdleContextDisposal => return c"idle context disposal".as_ptr(),
        garbage_collection_reason::NUM_REASONS => {
            rt::fatal!(V8_Fatal, c"unreachable code");
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub type HeapGrowingMode = i32;
pub mod heap_growing_mode {
    pub const kSlow: i32 = 0;
    pub const kConservative: i32 = 1;
    pub const kMinimal: i32 = 2;
    pub const kDefault: i32 = 3;
}

#[inline]
pub unsafe fn IsSharedAllocationType(kind: AllocationType) -> bool {
    kind == allocation_type::kSharedOld
        || kind == allocation_type::kSharedMap
        || kind == allocation_type::kSharedTrusted
}

pub type AllocationAlignment = u8;
/// The allocated address is kTaggedSize aligned (this is default for most of
/// the allocations).
pub const kTaggedAligned: AllocationAlignment = 0;
/// The allocated address is kDoubleSize aligned.
pub const kDoubleAligned: AllocationAlignment = 1;
/// The (allocated address + kTaggedSize) is kDoubleSize aligned.
pub const kDoubleUnaligned: AllocationAlignment = 2;

#[cfg(feature = "v8")]
pub const kInitialGCEpoch: StrongAlias<GCEpochTag, u32> =
    StrongAlias::<GCEpochTag, u32> { value_: 0, _of: std::marker::PhantomData };

// TODO(ishell, v8:8875): Consider using aligned allocations once the
// allocation alignment inconsistency is fixed. For now we keep using
// tagged aligned (not double aligned) access since all our supported platforms
// allow tagged-aligned access to doubles and full words.

pub type AccessMode = i32;
pub mod access_mode {
    pub const ATOMIC: i32 = 0;
    pub const NON_ATOMIC: i32 = 1;
}

pub type TypedArrayAccessMode = i32;
pub mod typed_array_access_mode {
    pub const kRead: i32 = 0;
    pub const kWrite: i32 = 1;
}

#[inline]
pub unsafe fn op_shl_TypedArrayAccessMode(os: *mut ostream, mode: TypedArrayAccessMode) -> *mut ostream {
    match mode {
        typed_array_access_mode::kRead => return op_shl_char_traits_i8_i8_ptr(os, c"kRead".as_ptr()),
        typed_array_access_mode::kWrite => return op_shl_char_traits_i8_i8_ptr(os, c"kWrite".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub type MinimumCapacity = u32;
pub const USE_DEFAULT_MINIMUM_CAPACITY: MinimumCapacity = 0;
pub const USE_CUSTOM_MINIMUM_CAPACITY: MinimumCapacity = 1;

pub type GarbageCollector = i32;
pub mod garbage_collector {
    pub const SCAVENGER: i32 = 0;
    pub const MARK_COMPACTOR: i32 = 1;
    pub const MINOR_MARK_SWEEPER: i32 = 2;
}

pub type CompactionSpaceKind = i32;
pub mod compaction_space_kind {
    pub const kNone: i32 = 0;
    pub const kCompactionSpaceForScavenge: i32 = 1;
    pub const kCompactionSpaceForMarkCompact: i32 = 2;
    pub const kCompactionSpaceForMinorMarkSweep: i32 = 3;
}

pub type Executability = u32;
pub const NOT_EXECUTABLE: Executability = 0;
pub const EXECUTABLE: Executability = 1;

pub type PageSize = i32;
pub mod page_size {
    pub const kRegular: i32 = 0;
    pub const kLarge: i32 = 1;
}

pub type CodeFlushMode = i32;
pub mod code_flush_mode {
    pub const kFlushBytecode: i32 = 0;
    pub const kFlushBaselineCode: i32 = 1;
    pub const kForceFlush: i32 = 2;
}

pub type NewJSObjectType = u8;
pub mod new_js_object_type {
    /// JS objects that may require embedder fields depending on their instance
    /// type. They are not API wrappers.
    pub const kMaybeEmbedderFieldsAndNoApiWrapper: u8 = 0;
    /// JS objects that don't require any embedder fields and are not API wrappers.
    pub const kNoEmbedderFieldsAndNoApiWrapper: u8 = 1;
    /// JS objects that may require embedder fields depending on their instance
    /// type and also are API wrappers.
    pub const kMaybeEmbedderFieldsAndApiWrapper: u8 = 2;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn IsBaselineCodeFlushingEnabled(mode: EnumSet<i32>) -> bool {
    mode.base_contains_T_const_d2321(code_flush_mode::kFlushBaselineCode)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn IsByteCodeFlushingEnabled(mode: EnumSet<i32>) -> bool {
    mode.base_contains_T_const_d2321(code_flush_mode::kFlushBytecode)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn IsForceFlushingEnabled(mode: EnumSet<i32>) -> bool {
    mode.base_contains_T_const_d2321(code_flush_mode::kForceFlush)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn IsFlushingDisabled(mode: EnumSet<i32>) -> bool { mode.base_empty_const_4c3c9() }

/// Indicates whether a script should be parsed and compiled in REPL mode.
pub type REPLMode = i32;
pub mod repl_mode {
    pub const kYes: i32 = 0;
    pub const kNo: i32 = 1;
}

#[inline]
pub unsafe fn construct_repl_mode(is_repl_mode: bool) -> REPLMode {
    if is_repl_mode { repl_mode::kYes } else { repl_mode::kNo }
}

/// Indicates whether a script is parsed during debugging.
pub type ParsingWhileDebugging = i32;
pub mod parsing_while_debugging {
    pub const kYes: i32 = 0;
    pub const kNo: i32 = 1;
}

/// Flag indicating whether code is built into the VM (one of the natives files).
pub type NativesFlag = u32;
pub const NOT_NATIVES_CODE: NativesFlag = 0;
pub const EXTENSION_CODE: NativesFlag = 1;
pub const INSPECTOR_CODE: NativesFlag = 2;

/// ParseRestriction is used to restrict the set of valid statements in a
/// unit of compilation.  Restriction violations cause a syntax error.
pub type ParseRestriction = bool;
/// All expressions are allowed.
pub const NO_PARSE_RESTRICTION: ParseRestriction = false;
/// Only a single FunctionLiteral expression.
pub const ONLY_SINGLE_FUNCTION_LITERAL: ParseRestriction = true;

pub type ScriptEventType = i32;
pub mod script_event_type {
    pub const kReserveId: i32 = 0;
    pub const kCreate: i32 = 1;
    pub const kDeserialize: i32 = 2;
    pub const kBackgroundCompile: i32 = 3;
    pub const kStreamingCompileBackground: i32 = 4;
    pub const kStreamingCompileForeground: i32 = 5;
}

/// State for inline cache call sites. Aliased as IC::State.
pub type InlineCacheState = i32;
pub mod inline_cache_state {
    /// No feedback will be collected.
    pub const NO_FEEDBACK: i32 = 0;
    /// Has never been executed.
    pub const UNINITIALIZED: i32 = 1;
    /// Has been executed and only one receiver type has been seen.
    pub const MONOMORPHIC: i32 = 2;
    /// Check failed due to prototype (or map deprecation).
    pub const RECOMPUTE_HANDLER: i32 = 3;
    /// Multiple receiver types have been seen.
    pub const POLYMORPHIC: i32 = 4;
    /// Many DOM receiver types have been seen for the same accessor.
    pub const MEGADOM: i32 = 5;
    /// Many receiver types have been seen with the same handler.
    pub const HOMOMORPHIC: i32 = 6;
    /// Many receiver types have been seen.
    pub const MEGAMORPHIC: i32 = 7;
    /// A generic handler is installed and no extra typefeedback is recorded.
    pub const GENERIC: i32 = 8;
}

pub type WhereToStart = u32;
pub const kStartAtReceiver: WhereToStart = 0;
pub const kStartAtPrototype: WhereToStart = 1;

pub type ResultSentinel = i32;
pub const kNotFound: ResultSentinel = -1;
pub const kUnsupported: ResultSentinel = -2;

pub type ShouldThrow = u32;
pub const kDontThrow: ShouldThrow = Internals::kDontThrow as u32;
pub const kThrowOnError: ShouldThrow = Internals::kThrowOnError as u32;

pub type InterceptorKind = i32;
pub mod interceptor_kind {
    pub const kNamed: i32 = 0;
    pub const kIndexed: i32 = 1;
}

/// The result that might be returned by Setter/Definer/Deleter interceptor
/// callback when it doesn't throw an exception.
pub type InterceptorResult = i32;
pub mod interceptor_result {
    pub const kFalse: i32 = 0;
    pub const kTrue: i32 = 1;
    pub const kNotIntercepted: i32 = 2;
}

pub type ThreadKind = i32;
pub mod thread_kind {
    pub const kMain: i32 = 0;
    pub const kBackground: i32 = 1;
}

/// Union used for customized checking of the IEEE double types
/// inlined within v8 runtime, rather than going to the underlying
/// platform headers and libraries
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IeeeDoubleLittleEndianArchType {
    pub d: f64,
}

impl IeeeDoubleLittleEndianArchType {
    #[inline(always)]
    pub unsafe fn bits(&self) -> *mut usize { &raw const self.d as *mut usize }
}

impl IeeeDoubleLittleEndianArchType {
    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn man_low(mut self) -> u32 {
        BitField_u32_0_32_usize::base_decode_usize_aee8f::<
            { BitField_u32_0_32_usize::base_kMask_e29d0 },
            { base_kShift_185f4 },
        >(*self.bits())
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn man_high(mut self) -> u32 {
        BitField_u32_32_20_usize::base_decode_usize_aee8f::<
            { BitField_u32_32_20_usize::base_kMask_ff71a },
            { base_kShift_07636 },
        >(*self.bits())
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn exp(mut self) -> u32 {
        BitField_u32_52_11_usize::base_decode_usize_aee8f::<
            { BitField_u32_52_11_usize::base_kMask_b2b37 },
            { base_kShift_615b6 },
        >(*self.bits())
    }
}

pub const kIeeeDoubleMantissaWordOffset: i32 = 0;

pub const kIeeeDoubleExponentWordOffset: i32 = 4;

/// Prediction hint for branches.
pub type BranchHint = u8;
pub mod branch_hint {
    pub const kNone: u8 = 0;
    pub const kTrue: u8 = 1;
    pub const kFalse: u8 = 2;
}

/// Like BranchHint but for GotoIf/GotoIfNot.
pub type GotoHint = u8;
pub mod goto_hint {
    pub const kNone: u8 = 0;
    /// Jump to the given label.
    pub const kLabel: u8 = 1;
    /// Don't jump, fall through.
    pub const kFallthrough: u8 = 2;
}

/// Defines hints about receiver values based on structural knowledge.
pub type ConvertReceiverMode = u32;
pub mod convert_receiver_mode {
    /// Guaranteed to be null or undefined.
    pub const kNullOrUndefined: u32 = 0;
    /// Guaranteed to never be null or undefined.
    pub const kNotNullOrUndefined: u32 = 1;
    /// No specific knowledge about receiver.
    pub const kAny: u32 = 2;
    pub const kLast: u32 = kAny;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn hash_value_ConvertReceiverMode(mode: ConvertReceiverMode) -> usize {
    base_bit_cast_T_144_2b5b3::<ConvertReceiverMode, u32>(&raw const mode) as usize
}

#[inline]
pub unsafe fn op_shl_ConvertReceiverMode(os: *mut ostream, mode: ConvertReceiverMode) -> *mut ostream {
    match mode {
        convert_receiver_mode::kNullOrUndefined => {
            return op_shl_char_traits_i8_i8_ptr(os, c"NULL_OR_UNDEFINED".as_ptr());
        }
        convert_receiver_mode::kNotNullOrUndefined => {
            return op_shl_char_traits_i8_i8_ptr(os, c"NOT_NULL_OR_UNDEFINED".as_ptr());
        }
        convert_receiver_mode::kAny => return op_shl_char_traits_i8_i8_ptr(os, c"ANY".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// Valid hints for the abstract operation OrdinaryToPrimitive,
/// implemented according to ES6, section 7.1.1.
pub type OrdinaryToPrimitiveHint = i32;
pub mod ordinary_to_primitive_hint {
    pub const kNumber: i32 = 0;
    pub const kString: i32 = 1;
}

/// Valid hints for the abstract operation ToPrimitive,
/// implemented according to ES6, section 7.1.1.
pub type ToPrimitiveHint = i32;
pub mod to_primitive_hint {
    pub const kDefault: i32 = 0;
    pub const kNumber: i32 = 1;
    pub const kString: i32 = 2;
}

/// Defines specifics about arguments object or rest parameter creation.
pub type CreateArgumentsType = u8;
pub mod create_arguments_type {
    pub const kMappedArguments: u8 = 0;
    pub const kUnmappedArguments: u8 = 1;
    pub const kRestParameter: u8 = 2;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn hash_value_CreateArgumentsType(type_: CreateArgumentsType) -> usize {
    base_bit_cast_T_144_2b5b3::<CreateArgumentsType, u8>(&raw const type_) as usize
}

#[inline]
pub unsafe fn op_shl_CreateArgumentsType(os: *mut ostream, type_: CreateArgumentsType) -> *mut ostream {
    match type_ {
        create_arguments_type::kMappedArguments => {
            return op_shl_char_traits_i8_i8_ptr(os, c"MAPPED_ARGUMENTS".as_ptr());
        }
        create_arguments_type::kUnmappedArguments => {
            return op_shl_char_traits_i8_i8_ptr(os, c"UNMAPPED_ARGUMENTS".as_ptr());
        }
        create_arguments_type::kRestParameter => return op_shl_char_traits_i8_i8_ptr(os, c"REST_PARAMETER".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// Threshold calculated using a microbenckmark.
/// https://chromium-review.googlesource.com/c/v8/v8/+/3429210
pub const kScopeInfoMaxInlinedLocalNamesSize: i32 = 75;

/// The first 4 scopes are top-level scopes. The order is used for range checks.
pub type ScopeType = u8;
/// Start of top-level scopes.
/// The top-level scope for a script or a top-level eval.
pub const SCRIPT_SCOPE: ScopeType = 0;
/// The top-level scope for a repl-mode script.
pub const REPL_MODE_SCOPE: ScopeType = 1;
/// The top-level scope for an eval source.
pub const EVAL_SCOPE: ScopeType = 2;
/// The scope introduced by a module literal
pub const MODULE_SCOPE: ScopeType = 3;
/// End of top-level scopes.
/// The scope introduced by a class.
pub const CLASS_SCOPE: ScopeType = 4;
/// The top-level scope for a function.
pub const FUNCTION_SCOPE: ScopeType = 5;
/// The scope introduced by catch.
pub const CATCH_SCOPE: ScopeType = 6;
/// The scope introduced by a new block.
pub const BLOCK_SCOPE: ScopeType = 7;
/// The scope introduced by with.
pub const WITH_SCOPE: ScopeType = 8;
/// Synthetic scope for ShadowRealm NativeContexts.
pub const SHADOW_REALM_SCOPE: ScopeType = 9;

/// AllocationSiteMode controls whether allocations are tracked by an allocation
/// site.
pub type AllocationSiteMode = u32;
pub const DONT_TRACK_ALLOCATION_SITE: AllocationSiteMode = 0;
pub const TRACK_ALLOCATION_SITE: AllocationSiteMode = 1;
pub const LAST_ALLOCATION_SITE_MODE: AllocationSiteMode = TRACK_ALLOCATION_SITE;

pub type AllocationSiteUpdateMode = i32;
pub mod allocation_site_update_mode {
    pub const kUpdate: i32 = 0;
    pub const kCheckOnly: i32 = 1;
}

pub const kHoleNanUpper32: u32 = 0xFFF7FFFF;

pub const kHoleNanLower32: u32 = 0xFFF7FFFF;

pub const kUndefinedNanUpper32: u32 = 0xFFF6FFFF;

pub const kUndefinedNanLower32: u32 = 0xFFF6FFFF;

pub const kHoleNanInt64: usize = ((kHoleNanUpper32 as usize) << 32) | kHoleNanLower32 as usize;

pub static kHoleNanInt64_: rt::Const<usize> = rt::Const::new(kHoleNanInt64);

pub const kUndefinedNanInt64: usize = ((kUndefinedNanUpper32 as usize) << 32) | kUndefinedNanLower32 as usize;

#[inline]
pub unsafe fn UndefinedNan() -> f64 { uint64_to_double(kUndefinedNanInt64) }

/// ES6 section 20.1.2.6 Number.MAX_SAFE_INTEGER
/// 2^53-1
pub const kMaxSafeIntegerUint64: usize = (1 << 53) - 1;

pub const kMaxSafeInteger: f64 = 9007199254740991.0;

/// ES6 section 21.1.2.8 Number.MIN_SAFE_INTEGER
pub const kMinSafeInteger: f64 = -9007199254740991.0;

pub const kMaxUInt32Double: f64 = 4294967295.0;

/// 2^52 - 1
pub const kMaxAdditiveSafeInteger: isize = (1 << 52) - 1;

/// - (2^52 - 1)
pub const kMinAdditiveSafeInteger: isize = -(1 << 52) + 1;

/// 2^50 - 1
pub const kMaxAdditiveSafeIntegerFeedback: isize = (1 << 50) - 1;

/// - 2^50
pub const kMinAdditiveSafeIntegerFeedback: isize = -(1 << 50);

pub const kAdditiveSafeIntegerFeedbackBitLength: i32 = 51;

/// Number of bits to shift left before addition to detect potential overflow.
pub const kAdditiveSafeIntegerFeedbackShift: i32 = 64 - kAdditiveSafeIntegerFeedbackBitLength;

/// The order of this enum has to be kept in sync with the predicates below.
pub type VariableMode = u8;
pub mod variable_mode {
    /// User declared variables:
    /// declared via 'let' declarations (first lexical)
    pub const kLet: u8 = 0;
    /// declared via 'const' declarations
    pub const kConst: u8 = 1;
    /// declared via 'using' declaration for explicit resource management
    pub const kUsing: u8 = 2;
    /// declared via 'await using' declaration for explicit resource
    /// management
    /// (last lexical)
    pub const kAwaitUsing: u8 = 3;
    /// declared via 'var', and 'function' declarations
    pub const kVar: u8 = 4;
    /// Variables introduced by the compiler:
    /// temporary variables (not user-visible), stack-allocated
    /// unless the scope as a whole has forced context allocation
    pub const kTemporary: u8 = 5;
    /// always require dynamic lookup (we don't know
    /// the declaration)
    pub const kDynamic: u8 = 6;
    /// requires dynamic lookup, but we know that the
    /// variable is global unless it has been shadowed
    /// by an eval-introduced variable
    pub const kDynamicGlobal: u8 = 7;
    /// requires dynamic lookup, but we know that the
    /// variable is local and where it is unless it
    /// has been shadowed by an eval-introduced
    /// variable
    pub const kDynamicLocal: u8 = 8;
    /// Variables for private methods or accessors whose access require
    /// brand check. Declared only in class scopes by the compiler
    /// and allocated only in class contexts:
    /// Does not coexist with any other variable with the same
    /// name in the same scope.
    pub const kPrivateMethod: u8 = 9;
    /// Incompatible with variables with the same name but
    /// any mode other than kPrivateGetterOnly. Transition to
    /// kPrivateGetterAndSetter if a later declaration for the
    /// same name with kPrivateGetterOnly is made.
    pub const kPrivateSetterOnly: u8 = 10;
    /// Incompatible with variables with the same name but
    /// any mode other than kPrivateSetterOnly. Transition to
    /// kPrivateGetterAndSetter if a later declaration for the
    /// same name with kPrivateSetterOnly is made.
    pub const kPrivateGetterOnly: u8 = 11;
    /// Does not coexist with any other variable with the
    /// same name in the same scope.
    pub const kPrivateGetterAndSetter: u8 = 12;
    pub const kFirstImmutableLexicalVariableMode: u8 = kConst;
    pub const kLastLexicalVariableMode: u8 = kAwaitUsing;
}

#[inline]
pub unsafe fn ImmutableLexicalVariableModeToString(mode: VariableMode) -> *const i8 {
    match mode {
        variable_mode::kConst => c"const".as_ptr(),
        variable_mode::kUsing => c"using".as_ptr(),
        variable_mode::kAwaitUsing => c"await using".as_ptr(),
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub type VariableKind = u8;
pub const NORMAL_VARIABLE: VariableKind = 0;
pub const PARAMETER_VARIABLE: VariableKind = 1;
pub const THIS_VARIABLE: VariableKind = 2;
pub const SLOPPY_BLOCK_FUNCTION_VARIABLE: VariableKind = 3;
pub const SLOPPY_FUNCTION_NAME_VARIABLE: VariableKind = 4;

#[inline]
pub unsafe fn IsDynamicVariableMode(mode: VariableMode) -> bool {
    mode >= variable_mode::kDynamic && mode <= variable_mode::kDynamicLocal
}

#[inline]
pub unsafe fn IsDeclaredVariableMode(mode: VariableMode) -> bool {
    // Implies that mode >= VariableMode::kLet.
    const { assert!(variable_mode::kLet as i32 == 0) };
    mode <= variable_mode::kVar
}

#[inline]
pub unsafe fn IsPrivateAccessorVariableMode(mode: VariableMode) -> bool {
    mode >= variable_mode::kPrivateSetterOnly && mode <= variable_mode::kPrivateGetterAndSetter
}

#[inline]
pub unsafe fn IsPrivateMethodVariableMode(mode: VariableMode) -> bool { mode == variable_mode::kPrivateMethod }

#[inline]
pub unsafe fn IsPrivateMethodOrAccessorVariableMode(mode: VariableMode) -> bool {
    IsPrivateMethodVariableMode(mode) || IsPrivateAccessorVariableMode(mode)
}

#[inline]
pub unsafe fn IsSerializableVariableMode(mode: VariableMode) -> bool {
    IsDeclaredVariableMode(mode) || IsPrivateMethodOrAccessorVariableMode(mode)
}

#[inline]
pub unsafe fn IsImmutableLexicalVariableMode(mode: VariableMode) -> bool {
    mode >= variable_mode::kFirstImmutableLexicalVariableMode && mode <= variable_mode::kLastLexicalVariableMode
}

#[inline]
pub unsafe fn IsImmutableLexicalOrPrivateVariableMode(mode: VariableMode) -> bool {
    IsImmutableLexicalVariableMode(mode) || IsPrivateMethodOrAccessorVariableMode(mode)
}

#[inline]
pub unsafe fn IsLexicalVariableMode(mode: VariableMode) -> bool {
    // Implies that mode >= VariableMode::kLet.
    const { assert!(variable_mode::kLet as i32 == 0) };
    mode <= variable_mode::kLastLexicalVariableMode
}

pub type VariableLocation = u8;
/// Before and during variable allocation, a variable whose location is
/// not yet determined.  After allocation, a variable looked up as a
/// property on the global object (and possibly absent).  name() is the
/// variable name, index() is invalid.
pub const UNALLOCATED: VariableLocation = 0;
/// A slot in the parameter section on the stack.  index() is the
/// parameter index, counting left-to-right.  The receiver is index -1;
/// the first parameter is index 0.
pub const PARAMETER: VariableLocation = 1;
/// A slot in the local section on the stack.  index() is the variable
/// index in the stack frame, starting at 0.
pub const LOCAL: VariableLocation = 2;
/// An indexed slot in a heap context.  index() is the variable index in
/// the context object on the heap, starting at 0.  scope() is the
/// corresponding scope.
pub const CONTEXT: VariableLocation = 3;
/// A named slot in a heap context.  name() is the variable name in the
/// context object on the heap, with lookup starting at the current
/// context.  index() is invalid.
pub const LOOKUP: VariableLocation = 4;
/// A named slot in a module's export table.
pub const MODULE: VariableLocation = 5;
/// An indexed slot in a script context. index() is the variable
/// index in the context object on the heap, starting at 0.
/// Important: REPL_GLOBAL variables from different scripts with the
///            same name share a single script context slot. Every
///            script context will reserve a slot, but only one will be used.
/// REPL_GLOBAL variables are stored in script contexts, but accessed like
/// globals, i.e. they always require a lookup at runtime to find the right
/// script context.
pub const REPL_GLOBAL: VariableLocation = 6;
pub const kLastVariableLocation: VariableLocation = REPL_GLOBAL;

/// ES6 specifies declarative environment records with mutable and immutable
/// bindings that can be in two states: initialized and uninitialized.
/// When accessing a binding, it needs to be checked for initialization.
/// However in the following cases the binding is initialized immediately
/// after creation so the initialization check can always be skipped:
///
/// 1. Var declared local variables.
///      var foo;
/// 2. A local variable introduced by a function declaration.
///      function foo() {}
/// 3. Parameters
///      function x(foo) {}
/// 4. Catch bound variables.
///      try {} catch (foo) {}
/// 6. Function name variables of named function expressions.
///      var x = function foo() {}
/// 7. Implicit binding of 'this'.
/// 8. Implicit binding of 'arguments' in functions.
///
/// The following enum specifies a flag that indicates if the binding needs a
/// distinct initialization step (kNeedsInitialization) or if the binding is
/// immediately initialized upon creation (kCreatedInitialized).
pub type InitializationFlag = u8;
pub const kNeedsInitialization: InitializationFlag = 0;
pub const kCreatedInitialized: InitializationFlag = 1;

/// Static variables can only be used with the class in the closest
/// class scope as receivers.
pub type IsStaticFlag = u8;
pub mod is_static_flag {
    pub const kNotStatic: u8 = 0;
    pub const kStatic: u8 = 1;
}

pub type MaybeAssignedFlag = u8;
pub const kNotAssigned: MaybeAssignedFlag = 0;
pub const kMaybeAssigned: MaybeAssignedFlag = 1;

pub type InterpreterPushArgsMode = u32;
pub mod interpreter_push_args_mode {
    pub const kArrayFunction: u32 = 0;
    pub const kWithFinalSpread: u32 = 1;
    pub const kOther: u32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOperationFeedback {
    pub _empty: u8,
}

pub type BinaryOperationFeedback_Type = u32;
impl BinaryOperationFeedback {
    pub const kNone: BinaryOperationFeedback_Type = 0;
    pub const kSignedSmall: BinaryOperationFeedback_Type = 1;
    pub const kSignedSmallInputs: BinaryOperationFeedback_Type = 3;
    pub const kAdditiveSafeInteger: BinaryOperationFeedback_Type = 7;
    pub const kNumber: BinaryOperationFeedback_Type = 0xF;
    pub const kNumberOrOddball: BinaryOperationFeedback_Type = 0x1F;
    pub const kBigInt64: BinaryOperationFeedback_Type = 0x20;
    pub const kBigInt: BinaryOperationFeedback_Type = 0x60;
    pub const kString: BinaryOperationFeedback_Type = 0x80;
    pub const kStringWrapper: BinaryOperationFeedback_Type = 0x100;
    pub const kStringOrStringWrapper: BinaryOperationFeedback_Type = 0x180;
    pub const kAny: BinaryOperationFeedback_Type = 0x1FF;
}

/// clang-format off
pub type BinaryOperationFeedback_TypeIndex = u8;
pub mod binary_operation_feedback_type_index {
    pub const kNone: u8 = 0;
    pub const kSignedSmall: u8 = 1;
    pub const kSignedSmallInputs: u8 = 2;
    pub const kAdditiveSafeInteger: u8 = 3;
    pub const kNumber: u8 = 4;
    pub const kNumberOrOddball: u8 = 5;
    pub const kBigInt64: u8 = 6;
    pub const kBigInt: u8 = 7;
    pub const kString: u8 = 8;
    pub const kStringWrapper: u8 = 9;
    pub const kStringOrStringWrapper: u8 = 10;
    pub const kAny: u8 = 11;
    pub const kFirstTypeIndex: u8 = kNone;
    pub const kLastTypeIndex: u8 = kAny;
}

impl BinaryOperationFeedback {
    pub const kNumTypeIndices: u32 = binary_operation_feedback_type_index::kLastTypeIndex as u32 + 1;

    /// round up to 2^x for better memory access
    pub const kTransitionMapStride: u32 = 16;

    #[inline]
    pub unsafe fn DecodeTypeIndex(index: BinaryOperationFeedback_TypeIndex) -> BinaryOperationFeedback_Type {
        match index {
            binary_operation_feedback_type_index::kNone => return Self::kNone,
            binary_operation_feedback_type_index::kSignedSmall => return Self::kSignedSmall,
            binary_operation_feedback_type_index::kSignedSmallInputs => return Self::kSignedSmallInputs,
            binary_operation_feedback_type_index::kAdditiveSafeInteger => return Self::kAdditiveSafeInteger,
            binary_operation_feedback_type_index::kNumber => return Self::kNumber,
            binary_operation_feedback_type_index::kNumberOrOddball => return Self::kNumberOrOddball,
            binary_operation_feedback_type_index::kBigInt64 => return Self::kBigInt64,
            binary_operation_feedback_type_index::kBigInt => return Self::kBigInt,
            binary_operation_feedback_type_index::kString => return Self::kString,
            binary_operation_feedback_type_index::kStringWrapper => return Self::kStringWrapper,
            binary_operation_feedback_type_index::kStringOrStringWrapper => return Self::kStringOrStringWrapper,
            binary_operation_feedback_type_index::kAny => return Self::kAny,
            _ => {}
        }
        Self::kAny
    }

    #[inline]
    pub unsafe fn TypeIndexToString(index: BinaryOperationFeedback_TypeIndex) -> *const i8 {
        match index {
            binary_operation_feedback_type_index::kNone => return c"None".as_ptr(),
            binary_operation_feedback_type_index::kSignedSmall => return c"SignedSmall".as_ptr(),
            binary_operation_feedback_type_index::kSignedSmallInputs => return c"SignedSmallInputs".as_ptr(),
            binary_operation_feedback_type_index::kAdditiveSafeInteger => return c"AdditiveSafeInteger".as_ptr(),
            binary_operation_feedback_type_index::kNumber => return c"Number".as_ptr(),
            binary_operation_feedback_type_index::kNumberOrOddball => return c"NumberOrOddball".as_ptr(),
            binary_operation_feedback_type_index::kBigInt64 => return c"BigInt64".as_ptr(),
            binary_operation_feedback_type_index::kBigInt => return c"BigInt".as_ptr(),
            binary_operation_feedback_type_index::kString => return c"String".as_ptr(),
            binary_operation_feedback_type_index::kStringWrapper => return c"StringWrapper".as_ptr(),
            binary_operation_feedback_type_index::kStringOrStringWrapper => return c"StringOrStringWrapper".as_ptr(),
            binary_operation_feedback_type_index::kAny => return c"Any".as_ptr(),
            _ => {}
        }
        c"Unknown".as_ptr()
    }

    #[inline]
    pub unsafe fn CombineTypeIndex(
        a: BinaryOperationFeedback_TypeIndex,
        b: BinaryOperationFeedback_TypeIndex,
    ) -> BinaryOperationFeedback_TypeIndex {
        let type_a = Self::DecodeTypeIndex(a);
        let type_b = Self::DecodeTypeIndex(b);
        let combined_feedback_value = type_a | type_b;
        Self::CalculateTypeIndex(combined_feedback_value)
    }

    #[inline]
    pub unsafe fn CalculateTypeIndex(feedback_value: u32) -> BinaryOperationFeedback_TypeIndex {
        if (Self::kNone & feedback_value) == feedback_value {
            return binary_operation_feedback_type_index::kNone;
        }
        if (Self::kSignedSmall & feedback_value) == feedback_value {
            return binary_operation_feedback_type_index::kSignedSmall;
        }
        if (Self::kSignedSmallInputs & feedback_value) == feedback_value {
            return binary_operation_feedback_type_index::kSignedSmallInputs;
        }
        if (Self::kAdditiveSafeInteger & feedback_value) == feedback_value {
            return binary_operation_feedback_type_index::kAdditiveSafeInteger;
        }
        if (Self::kNumber & feedback_value) == feedback_value {
            return binary_operation_feedback_type_index::kNumber;
        }
        if (Self::kNumberOrOddball & feedback_value) == feedback_value {
            return binary_operation_feedback_type_index::kNumberOrOddball;
        }
        if (Self::kBigInt64 & feedback_value) == feedback_value {
            return binary_operation_feedback_type_index::kBigInt64;
        }
        if (Self::kBigInt & feedback_value) == feedback_value {
            return binary_operation_feedback_type_index::kBigInt;
        }
        if (Self::kString & feedback_value) == feedback_value {
            return binary_operation_feedback_type_index::kString;
        }
        if (Self::kStringWrapper & feedback_value) == feedback_value {
            return binary_operation_feedback_type_index::kStringWrapper;
        }
        if (Self::kStringOrStringWrapper & feedback_value) == feedback_value {
            return binary_operation_feedback_type_index::kStringOrStringWrapper;
        }
        if (Self::kAny & feedback_value) == feedback_value {
            return binary_operation_feedback_type_index::kAny;
        }
        binary_operation_feedback_type_index::kAny
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOperationFeedback_TransitionMap {
    pub map: [[u8; BinaryOperationFeedback::kTransitionMapStride as usize];
        BinaryOperationFeedback::kNumTypeIndices as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOperationFeedback_FeedbackEncodeTable {
    pub lut: [u8; (BinaryOperationFeedback::kAny + 1) as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareOperationFeedback {
    pub _empty: u8,
}

pub type CompareOperationFeedback_Enum = u32;
impl CompareOperationFeedback {
    pub const kSignedSmallFlag: CompareOperationFeedback_Enum = 1 << 0;
    pub const kOtherNumberFlag: CompareOperationFeedback_Enum = 1 << 1;
    pub const kBooleanFlag: CompareOperationFeedback_Enum = 1 << 2;
    pub const kNullOrUndefinedFlag: CompareOperationFeedback_Enum = 1 << 3;
    pub const kInternalizedStringFlag: CompareOperationFeedback_Enum = 1 << 4;
    pub const kOtherStringFlag: CompareOperationFeedback_Enum = 1 << 5;
    pub const kSymbolFlag: CompareOperationFeedback_Enum = 1 << 6;
    pub const kBigInt64Flag: CompareOperationFeedback_Enum = 1 << 7;
    pub const kOtherBigIntFlag: CompareOperationFeedback_Enum = 1 << 8;
    pub const kReceiverFlag: CompareOperationFeedback_Enum = 1 << 9;
    pub const kAnyMask: CompareOperationFeedback_Enum = 0x3FF;
}

pub type CompareOperationFeedback_Type = u32;
impl CompareOperationFeedback {
    pub const kNone: CompareOperationFeedback_Type = 0;
    pub const kBoolean: CompareOperationFeedback_Type = Self::kBooleanFlag;
    pub const kNullOrUndefined: CompareOperationFeedback_Type = Self::kNullOrUndefinedFlag;
    pub const kOddball: CompareOperationFeedback_Type = Self::kBoolean | Self::kNullOrUndefined;
    pub const kSignedSmall: CompareOperationFeedback_Type = Self::kSignedSmallFlag;
    pub const kNumber: CompareOperationFeedback_Type = Self::kSignedSmall | Self::kOtherNumberFlag;
    pub const kNumberOrBoolean: CompareOperationFeedback_Type = Self::kNumber | Self::kBoolean;
    pub const kNumberOrOddball: CompareOperationFeedback_Type = Self::kNumber | Self::kOddball;
    pub const kInternalizedString: CompareOperationFeedback_Type = Self::kInternalizedStringFlag;
    pub const kString: CompareOperationFeedback_Type = Self::kInternalizedString | Self::kOtherStringFlag;
    pub const kStringOrOddball: CompareOperationFeedback_Type = Self::kString | Self::kOddball;
    pub const kReceiver: CompareOperationFeedback_Type = Self::kReceiverFlag;
    pub const kReceiverOrNullOrUndefined: CompareOperationFeedback_Type = Self::kReceiver | Self::kNullOrUndefined;
    pub const kBigInt64: CompareOperationFeedback_Type = Self::kBigInt64Flag;
    pub const kBigInt: CompareOperationFeedback_Type = Self::kBigInt64Flag | Self::kOtherBigIntFlag;
    pub const kSymbol: CompareOperationFeedback_Type = Self::kSymbolFlag;
    pub const kAny: CompareOperationFeedback_Type = Self::kAnyMask;
}

/// clang-format off
pub type CompareOperationFeedback_TypeIndex = u8;
pub mod compare_operation_feedback_type_index {
    pub const kNone: u8 = 0;
    pub const kBoolean: u8 = 1;
    pub const kNullOrUndefined: u8 = 2;
    pub const kOddball: u8 = 3;
    pub const kSignedSmall: u8 = 4;
    pub const kNumber: u8 = 5;
    pub const kNumberOrBoolean: u8 = 6;
    pub const kNumberOrOddball: u8 = 7;
    pub const kInternalizedString: u8 = 8;
    pub const kString: u8 = 9;
    pub const kStringOrOddball: u8 = 10;
    pub const kReceiver: u8 = 11;
    pub const kReceiverOrNullOrUndefined: u8 = 12;
    pub const kBigInt64: u8 = 13;
    pub const kBigInt: u8 = 14;
    pub const kSymbol: u8 = 15;
    pub const kAny: u8 = 16;
    pub const kFirstTypeIndex: u8 = kNone;
    pub const kLastTypeIndex: u8 = kAny;
}

impl CompareOperationFeedback {
    #[inline]
    pub unsafe fn DecodeTypeIndex(index: CompareOperationFeedback_TypeIndex) -> CompareOperationFeedback_Type {
        match index {
            compare_operation_feedback_type_index::kNone => return Self::kNone,
            compare_operation_feedback_type_index::kBoolean => return Self::kBoolean,
            compare_operation_feedback_type_index::kNullOrUndefined => return Self::kNullOrUndefined,
            compare_operation_feedback_type_index::kOddball => return Self::kOddball,
            compare_operation_feedback_type_index::kSignedSmall => return Self::kSignedSmall,
            compare_operation_feedback_type_index::kNumber => return Self::kNumber,
            compare_operation_feedback_type_index::kNumberOrBoolean => return Self::kNumberOrBoolean,
            compare_operation_feedback_type_index::kNumberOrOddball => return Self::kNumberOrOddball,
            compare_operation_feedback_type_index::kInternalizedString => return Self::kInternalizedString,
            compare_operation_feedback_type_index::kString => return Self::kString,
            compare_operation_feedback_type_index::kStringOrOddball => return Self::kStringOrOddball,
            compare_operation_feedback_type_index::kReceiver => return Self::kReceiver,
            compare_operation_feedback_type_index::kReceiverOrNullOrUndefined => {
                return Self::kReceiverOrNullOrUndefined;
            }
            compare_operation_feedback_type_index::kBigInt64 => return Self::kBigInt64,
            compare_operation_feedback_type_index::kBigInt => return Self::kBigInt,
            compare_operation_feedback_type_index::kSymbol => return Self::kSymbol,
            compare_operation_feedback_type_index::kAny => return Self::kAny,
            _ => {}
        }
        Self::kAny
    }

    #[inline]
    pub unsafe fn TypeIndexToString(index: CompareOperationFeedback_TypeIndex) -> *const i8 {
        match index {
            compare_operation_feedback_type_index::kNone => return c"None".as_ptr(),
            compare_operation_feedback_type_index::kBoolean => return c"Boolean".as_ptr(),
            compare_operation_feedback_type_index::kNullOrUndefined => return c"NullOrUndefined".as_ptr(),
            compare_operation_feedback_type_index::kOddball => return c"Oddball".as_ptr(),
            compare_operation_feedback_type_index::kSignedSmall => return c"SignedSmall".as_ptr(),
            compare_operation_feedback_type_index::kNumber => return c"Number".as_ptr(),
            compare_operation_feedback_type_index::kNumberOrBoolean => return c"NumberOrBoolean".as_ptr(),
            compare_operation_feedback_type_index::kNumberOrOddball => return c"NumberOrOddball".as_ptr(),
            compare_operation_feedback_type_index::kInternalizedString => return c"InternalizedString".as_ptr(),
            compare_operation_feedback_type_index::kString => return c"String".as_ptr(),
            compare_operation_feedback_type_index::kStringOrOddball => return c"StringOrOddball".as_ptr(),
            compare_operation_feedback_type_index::kReceiver => return c"Receiver".as_ptr(),
            compare_operation_feedback_type_index::kReceiverOrNullOrUndefined => {
                return c"ReceiverOrNullOrUndefined".as_ptr();
            }
            compare_operation_feedback_type_index::kBigInt64 => return c"BigInt64".as_ptr(),
            compare_operation_feedback_type_index::kBigInt => return c"BigInt".as_ptr(),
            compare_operation_feedback_type_index::kSymbol => return c"Symbol".as_ptr(),
            compare_operation_feedback_type_index::kAny => return c"Any".as_ptr(),
            _ => {}
        }
        c"Unknown".as_ptr()
    }

    pub const kNumTypeIndices: u32 = compare_operation_feedback_type_index::kLastTypeIndex as u32 + 1;

    /// round up to 2^x for better memory access
    pub const kTransitionMapStride: u32 = 32;

    #[inline]
    pub unsafe fn CombineTypeIndex(
        a: CompareOperationFeedback_TypeIndex,
        b: CompareOperationFeedback_TypeIndex,
    ) -> CompareOperationFeedback_TypeIndex {
        let type_a = Self::DecodeTypeIndex(a);
        let type_b = Self::DecodeTypeIndex(b);
        let combined_feedback_value = type_a | type_b;
        Self::CalculateTypeIndex(combined_feedback_value)
    }

    #[inline]
    pub unsafe fn CalculateTypeIndex(feedback_value: u32) -> CompareOperationFeedback_TypeIndex {
        if (Self::kNone & feedback_value) == feedback_value {
            return compare_operation_feedback_type_index::kNone;
        }
        if (Self::kBoolean & feedback_value) == feedback_value {
            return compare_operation_feedback_type_index::kBoolean;
        }
        if (Self::kNullOrUndefined & feedback_value) == feedback_value {
            return compare_operation_feedback_type_index::kNullOrUndefined;
        }
        if (Self::kOddball & feedback_value) == feedback_value {
            return compare_operation_feedback_type_index::kOddball;
        }
        if (Self::kSignedSmall & feedback_value) == feedback_value {
            return compare_operation_feedback_type_index::kSignedSmall;
        }
        if (Self::kNumber & feedback_value) == feedback_value {
            return compare_operation_feedback_type_index::kNumber;
        }
        if (Self::kNumberOrBoolean & feedback_value) == feedback_value {
            return compare_operation_feedback_type_index::kNumberOrBoolean;
        }
        if (Self::kNumberOrOddball & feedback_value) == feedback_value {
            return compare_operation_feedback_type_index::kNumberOrOddball;
        }
        if (Self::kInternalizedString & feedback_value) == feedback_value {
            return compare_operation_feedback_type_index::kInternalizedString;
        }
        if (Self::kString & feedback_value) == feedback_value {
            return compare_operation_feedback_type_index::kString;
        }
        if (Self::kStringOrOddball & feedback_value) == feedback_value {
            return compare_operation_feedback_type_index::kStringOrOddball;
        }
        if (Self::kReceiver & feedback_value) == feedback_value {
            return compare_operation_feedback_type_index::kReceiver;
        }
        if (Self::kReceiverOrNullOrUndefined & feedback_value) == feedback_value {
            return compare_operation_feedback_type_index::kReceiverOrNullOrUndefined;
        }
        if (Self::kBigInt64 & feedback_value) == feedback_value {
            return compare_operation_feedback_type_index::kBigInt64;
        }
        if (Self::kBigInt & feedback_value) == feedback_value {
            return compare_operation_feedback_type_index::kBigInt;
        }
        if (Self::kSymbol & feedback_value) == feedback_value {
            return compare_operation_feedback_type_index::kSymbol;
        }
        if (Self::kAny & feedback_value) == feedback_value {
            return compare_operation_feedback_type_index::kAny;
        }
        compare_operation_feedback_type_index::kAny
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareOperationFeedback_TransitionMap {
    pub map: [[u8; CompareOperationFeedback::kTransitionMapStride as usize];
        CompareOperationFeedback::kNumTypeIndices as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareOperationFeedback_FeedbackEncodeTable {
    pub lut: [u8; (CompareOperationFeedback::kAny + 1) as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeOfFeedback {
    pub _empty: u8,
}

pub type TypeOfFeedback_Result_ = u32;
impl TypeOfFeedback {
    pub const kNone: TypeOfFeedback_Result_ = 0;
    pub const kSmi: TypeOfFeedback_Result_ = 1;
    pub const kHeapNumber: TypeOfFeedback_Result_ = 1 << 1;
    pub const kFunction: TypeOfFeedback_Result_ = 1 << 2;
    pub const kString: TypeOfFeedback_Result_ = 1 << 3;
    pub const kNumber: TypeOfFeedback_Result_ = Self::kHeapNumber | Self::kSmi;
    pub const kAny: TypeOfFeedback_Result_ = Self::kSmi | Self::kHeapNumber | Self::kFunction | Self::kString;
}

/// Type feedback is encoded in such a way that, we can combine the feedback
/// at different points by performing an 'OR' operation. Type feedback moves
/// to a more generic type when we combine feedback.
/// kNone -> kEnumCacheKeysAndIndices -> kEnumCacheKeys -> kAny
/// kNone -> kEnumeratorHolder -> kAny
pub type ForInFeedback = u8;
pub mod for_in_feedback {
    pub const kNone: u8 = 0;
    pub const kEnumCacheKeysAndIndices: u8 = 1;
    pub const kEnumCacheKeys: u8 = 3;
    pub const kEnumeratorHolder: u8 = 6;
    pub const kAny: u8 = 7;
}

const _: () = assert!(
    (for_in_feedback::kNone as i32 | for_in_feedback::kEnumCacheKeysAndIndices as i32)
        == for_in_feedback::kEnumCacheKeysAndIndices as i32
);

const _: () = assert!(
    (for_in_feedback::kEnumCacheKeysAndIndices as i32 | for_in_feedback::kEnumCacheKeys as i32)
        == for_in_feedback::kEnumCacheKeys as i32
);

const _: () =
    assert!((for_in_feedback::kEnumCacheKeys as i32 | for_in_feedback::kAny as i32) == for_in_feedback::kAny as i32);

const _: () = assert!(
    (for_in_feedback::kNone as i32 | for_in_feedback::kEnumeratorHolder as i32)
        == for_in_feedback::kEnumeratorHolder as i32
);

const _: () = assert!(
    (for_in_feedback::kEnumCacheKeysAndIndices as i32 | for_in_feedback::kEnumeratorHolder as i32)
        == for_in_feedback::kAny as i32
);

const _: () = assert!(
    (for_in_feedback::kEnumCacheKeys as i32 | for_in_feedback::kEnumeratorHolder as i32)
        == for_in_feedback::kAny as i32
);

const _: () =
    assert!((for_in_feedback::kEnumeratorHolder as i32 | for_in_feedback::kAny as i32) == for_in_feedback::kAny as i32);

pub type UnicodeEncoding = u8;
pub mod unicode_encoding {
    /// Different unicode encodings in a |word32|:
    /// hi 16bits -> trailing surrogate or 0, low 16bits -> lead surrogate
    pub const UTF16: u8 = 0;
    /// full UTF32 code unit / Unicode codepoint
    pub const UTF32: u8 = 1;
}

pub type IterationKind = i32;
pub mod iteration_kind {
    pub const kKeys: i32 = 0;
    pub const kValues: i32 = 1;
    pub const kEntries: i32 = 2;
}

#[inline]
pub unsafe fn op_shl_IterationKind(os: *mut ostream, kind: IterationKind) -> *mut ostream {
    match kind {
        iteration_kind::kKeys => return op_shl_char_traits_i8_i8_ptr(os, c"IterationKind::kKeys".as_ptr()),
        iteration_kind::kValues => return op_shl_char_traits_i8_i8_ptr(os, c"IterationKind::kValues".as_ptr()),
        iteration_kind::kEntries => return op_shl_char_traits_i8_i8_ptr(os, c"IterationKind::kEntries".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub type CollectionKind = i32;
pub mod collection_kind {
    pub const kMap: i32 = 0;
    pub const kSet: i32 = 1;
}

#[inline]
pub unsafe fn op_shl_CollectionKind(os: *mut ostream, kind: CollectionKind) -> *mut ostream {
    match kind {
        collection_kind::kMap => return op_shl_char_traits_i8_i8_ptr(os, c"CollectionKind::kMap".as_ptr()),
        collection_kind::kSet => return op_shl_char_traits_i8_i8_ptr(os, c"CollectionKind::kSet".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub type IsolateExecutionModeFlag = u8;
pub mod isolate_execution_mode_flag {
    /// Default execution mode.
    pub const kNoFlags: u8 = 0;
    /// Set if the Isolate is being profiled. Causes collection of extra compile
    /// info.
    pub const kIsProfiling: u8 = 1 << 0;
    /// Set if side effect checking is enabled for the Isolate.
    /// See Debug::StartSideEffectCheckMode().
    pub const kCheckSideEffects: u8 = 1 << 1;
}

pub type IsolateMarkingFlag = u8;
pub mod isolate_marking_flag {
    pub const kNoMarking: u8 = 0;
    pub const kLocalMajorMarking: u8 = 1 << 0;
    pub const kLocalMinorMarking: u8 = 1 << 1;
    pub const kSharedMarking: u8 = 1 << 2;
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn op_or(lhs: IsolateMarkingFlag, rhs: IsolateMarkingFlag) -> Flags<u8> {
    base_op_or_T_T_62dcf(<Flags<u8>>::base_new_T_a7beb(lhs), rhs)
}

/// Flags for the runtime function kDefineKeyedOwnPropertyInLiteral.
/// - Whether the function name should be set or not.
pub type DefineKeyedOwnPropertyInLiteralFlag = i32;
pub mod define_keyed_own_property_in_literal_flag {
    pub const kNoFlags: i32 = 0;
    pub const kSetFunctionName: i32 = 1 << 0;
}

pub type DefineKeyedOwnPropertyFlag = i32;
pub mod define_keyed_own_property_flag {
    pub const kNoFlags: i32 = 0;
    pub const kSetFunctionName: i32 = 1 << 0;
}

pub type ExternalArrayType = u32;
pub const kExternalInt8Array: ExternalArrayType = 1;
pub const kExternalUint8Array: ExternalArrayType = 2;
pub const kExternalInt16Array: ExternalArrayType = 3;
pub const kExternalUint16Array: ExternalArrayType = 4;
pub const kExternalInt32Array: ExternalArrayType = 5;
pub const kExternalUint32Array: ExternalArrayType = 6;
pub const kExternalFloat16Array: ExternalArrayType = 7;
pub const kExternalFloat32Array: ExternalArrayType = 8;
pub const kExternalFloat64Array: ExternalArrayType = 9;
pub const kExternalUint8ClampedArray: ExternalArrayType = 10;
pub const kExternalBigInt64Array: ExternalArrayType = 11;
pub const kExternalBigUint64Array: ExternalArrayType = 12;

/// State machine:
/// S(tate)0: kPending
/// S1: kEarlySparkplug
/// S2: kDelayMaglev
/// S3: kEarlyMaglev
/// S4: kEarlyTurbofan
/// S5: kNormal
///
/// C(ondition)0: sparkplug compile
/// C1: maglev compile
/// C2: deopt early
/// C3: ic was stable early
/// C4: turbofan compile
/// C5: ic change or deopt
///
/// S0 - C0 -> S1 - C1 - C3 -> S3 - C4 -> S4 -|
///                 |    |                    |
///                 |    |--------------------|
///                 |             |
///                 C2            C5
///                 |             |
///                 --> S2        --> S5
pub type CachedTieringDecision = i32;
pub mod cached_tiering_decision {
    pub const kPending: i32 = 0;
    pub const kEarlySparkplug: i32 = 1;
    pub const kDelayMaglev: i32 = 2;
    pub const kEarlyMaglev: i32 = 3;
    pub const kEarlyTurbofan: i32 = 4;
    pub const kNormal: i32 = 5;
}

pub type SpeculationMode = i32;
pub mod speculation_mode {
    pub const kAllowSpeculation: i32 = 0;
    pub const kDisallowBoundsCheckSpeculation: i32 = 1;
    pub const kDisallowSpeculation: i32 = 3;
}

pub type CallFeedbackContent = i32;
pub mod call_feedback_content {
    pub const kTarget: i32 = 0;
    pub const kReceiver: i32 = 1;
}

#[inline]
pub unsafe fn op_shl_SpeculationMode(os: *mut ostream, speculation_mode: SpeculationMode) -> *mut ostream {
    match speculation_mode {
        speculation_mode::kAllowSpeculation => {
            return op_shl_char_traits_i8_i8_ptr(os, c"SpeculationMode::kAllowSpeculation".as_ptr());
        }
        speculation_mode::kDisallowBoundsCheckSpeculation => {
            return op_shl_char_traits_i8_i8_ptr(os, c"SpeculationMode::kDisallowBoundsCheckSpeculation".as_ptr());
        }
        speculation_mode::kDisallowSpeculation => {
            return op_shl_char_traits_i8_i8_ptr(os, c"SpeculationMode::kDisallowSpeculation".as_ptr());
        }
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub type BlockingBehavior = i32;
pub mod blocking_behavior {
    pub const kBlock: i32 = 0;
    pub const kDontBlock: i32 = 1;
}

pub type ConcurrencyMode = u8;
pub mod concurrency_mode {
    pub const kSynchronous: u8 = 0;
    pub const kConcurrent: u8 = 1;
}

#[inline]
pub unsafe fn IsSynchronous(mode: ConcurrencyMode) -> bool { mode == concurrency_mode::kSynchronous }

#[inline]
pub unsafe fn IsConcurrent(mode: ConcurrencyMode) -> bool { mode == concurrency_mode::kConcurrent }

#[inline]
pub unsafe fn ToString_ConcurrencyMode(mode: ConcurrencyMode) -> *const i8 {
    match mode {
        concurrency_mode::kSynchronous => return c"ConcurrencyMode::kSynchronous".as_ptr(),
        concurrency_mode::kConcurrent => return c"ConcurrencyMode::kConcurrent".as_ptr(),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn op_shl(os: *mut ostream, shared: StrongAlias<SharedFlagTag, bool>) -> *mut ostream {
    op_shl_char_traits_i8_i8_ptr(
        os,
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const shared) {
            c"shared".as_ptr()
        } else {
            c"non-shared".as_ptr()
        },
    )
}

/// An architecture independent representation of the sets of registers available
/// for instruction creation.
pub type AliasingKind = i32;
pub mod aliasing_kind {
    /// Registers alias a single register of every other size (e.g. Intel).
    pub const kOverlap: i32 = 0;
    /// Registers alias two registers of the next smaller size (e.g. ARM).
    pub const kCombine: i32 = 1;
    /// SIMD128 Registers are independent of every other size (e.g Riscv)
    pub const kIndependent: i32 = 2;
}

pub type KeyedAccessLoadMode = u8;
pub mod keyed_access_load_mode {
    pub const kInBounds: u8 = 0;
    pub const kHandleOOB: u8 = 1;
    pub const kHandleHoles: u8 = 2;
    pub const kHandleOOBAndHoles: u8 = 3;
}

#[inline]
pub unsafe fn CreateKeyedAccessLoadMode(handle_oob: bool, handle_holes: bool) -> KeyedAccessLoadMode {
    handle_oob as KeyedAccessLoadMode | ((handle_holes as KeyedAccessLoadMode) << 1)
}

#[inline]
pub unsafe fn GeneralizeKeyedAccessLoadMode(
    mode1: KeyedAccessLoadMode,
    mode2: KeyedAccessLoadMode,
) -> KeyedAccessLoadMode {
    mode1 | mode2
}

#[inline]
pub unsafe fn LoadModeHandlesOOB(load_mode: KeyedAccessLoadMode) -> bool {
    (load_mode & keyed_access_load_mode::kHandleOOB) != 0
}

#[inline]
pub unsafe fn LoadModeHandlesHoles(load_mode: KeyedAccessLoadMode) -> bool {
    (load_mode & keyed_access_load_mode::kHandleHoles) != 0
}

pub type KeyedAccessStoreMode = u8;
pub mod keyed_access_store_mode {
    pub const kInBounds: u8 = 0;
    pub const kGrowAndHandleCOW: u8 = 1;
    pub const kIgnoreTypedArrayOOB: u8 = 2;
    pub const kHandleCOW: u8 = 3;
}

#[inline]
pub unsafe fn op_shl_KeyedAccessStoreMode(os: *mut ostream, mode: KeyedAccessStoreMode) -> *mut ostream {
    match mode {
        keyed_access_store_mode::kInBounds => return op_shl_char_traits_i8_i8_ptr(os, c"kInBounds".as_ptr()),
        keyed_access_store_mode::kGrowAndHandleCOW => {
            return op_shl_char_traits_i8_i8_ptr(os, c"kGrowAndHandleCOW".as_ptr());
        }
        keyed_access_store_mode::kIgnoreTypedArrayOOB => {
            return op_shl_char_traits_i8_i8_ptr(os, c"kIgnoreTypedArrayOOB".as_ptr());
        }
        keyed_access_store_mode::kHandleCOW => return op_shl_char_traits_i8_i8_ptr(os, c"kHandleCOW".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub type MutableMode = u32;
pub const MUTABLE: MutableMode = 0;
pub const IMMUTABLE: MutableMode = 1;

#[inline]
pub unsafe fn StoreModeIsInBounds(store_mode: KeyedAccessStoreMode) -> bool {
    store_mode == keyed_access_store_mode::kInBounds
}

#[inline]
pub unsafe fn StoreModeHandlesCOW(store_mode: KeyedAccessStoreMode) -> bool {
    store_mode == keyed_access_store_mode::kHandleCOW || store_mode == keyed_access_store_mode::kGrowAndHandleCOW
}

#[inline]
pub unsafe fn StoreModeSupportsTypeArray(store_mode: KeyedAccessStoreMode) -> bool {
    store_mode == keyed_access_store_mode::kInBounds || store_mode == keyed_access_store_mode::kIgnoreTypedArrayOOB
}

#[inline]
pub unsafe fn StoreModeIgnoresTypeArrayOOB(store_mode: KeyedAccessStoreMode) -> bool {
    store_mode == keyed_access_store_mode::kIgnoreTypedArrayOOB
}

#[inline]
pub unsafe fn StoreModeCanGrow(store_mode: KeyedAccessStoreMode) -> bool {
    store_mode == keyed_access_store_mode::kGrowAndHandleCOW
}

pub type IcCheckType = i32;
pub mod ic_check_type {
    pub const kElement: i32 = 0;
    pub const kProperty: i32 = 1;
}

/// Helper stubs can be called in different ways depending on where the target
/// code is located and how the call sequence is expected to look like:
///  - CodeObject: Call on-heap {Code} object via {RelocInfo::CODE_TARGET}.
///  - WasmRuntimeStub: Call native {WasmCode} stub via
///    {RelocInfo::WASM_STUB_CALL}.
///  - BuiltinPointer: Call a builtin based on a builtin pointer with dynamic
///    contents. If builtins are embedded, we call directly into off-heap code
///    without going through the on-heap Code trampoline.
pub type StubCallMode = i32;
pub mod stub_call_mode {
    pub const kCallCodeObject: i32 = 0;
    pub const kCallWasmRuntimeStub: i32 = 1;
    pub const kCallBuiltinPointer: i32 = 2;
}

pub const kInvalidInfoId: i32 = -1;

pub const kFunctionLiteralIdTopLevel: i32 = 0;

pub const kSwissNameDictionaryInitialCapacity: u32 = 4;

pub const kSmallOrderedHashSetMinCapacity: i32 = 4;

pub const kSmallOrderedHashMapMinCapacity: i32 = 4;

#[cfg(feature = "v8")]
pub const kAdapt: StrongAlias<AdaptArgumentsTag, bool> =
    StrongAlias::<AdaptArgumentsTag, bool> { value_: true, _of: std::marker::PhantomData };

#[cfg(feature = "v8")]
pub const kDontAdapt: StrongAlias<AdaptArgumentsTag, bool> =
    StrongAlias::<AdaptArgumentsTag, bool> { value_: false, _of: std::marker::PhantomData };

pub const kJSArgcReceiverSlots: i32 = 1;

pub const kDontAdaptArgumentsSentinel: u16 = 0;

/// Helper to get the parameter count for functions with JS linkage.
#[inline]
pub unsafe fn JSParameterCount(param_count_without_receiver: i32) -> i32 {
    param_count_without_receiver.wrapping_add(kJSArgcReceiverSlots)
}

/// A special {Parameter} index for JSCalls that represents the closure.
/// The constant is defined here for accessibility (without having to include TF
/// internals), even though it is mostly relevant to Turbofan.
pub const kJSCallClosureParameterIndex: i32 = -1;

pub const kMinParameterIndex: i32 = kJSCallClosureParameterIndex;

/// Opaque data type for identifying stack frames. Used extensively
/// by the debugger.
/// ID_MIN_VALUE and ID_MAX_VALUE are specified to ensure that enumeration type
/// has correct value range (see Issue 830 for more details).
pub type StackFrameId = i32;
pub const ID_MIN_VALUE: StackFrameId = kMinInt;
pub const ID_MAX_VALUE: StackFrameId = kMaxInt;
pub const NO_ID: StackFrameId = 0;

pub type ExceptionStatus = bool;
pub mod exception_status {
    pub const kException: bool = false;
    pub const kSuccess: bool = true;
}

#[inline(always)]
pub unsafe fn op_lnot(status: ExceptionStatus) -> bool { !status }

/// Used in the ScopeInfo flags fields for the function name variable for named
/// function expressions, and for the receiver. Must be declared here so that it
/// can be used in Torque.
pub type VariableAllocationInfo = i32;
pub mod variable_allocation_info {
    pub const NONE: i32 = 0;
    pub const STACK: i32 = 1;
    pub const CONTEXT: i32 = 2;
    pub const UNUSED: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageBase {
    pub address_: usize,
}

impl PtrComprCageBase {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { address_: address } }

    #[inline]
    pub unsafe fn address(self) -> usize { self.address_ }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.address_ == other.address_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct int31_t {
    pub value_: i32,
}

impl int31_t {
    #[inline]
    pub unsafe fn new(value: i32) -> Self {
        // NOLINT(runtime/explicit)
        Self { value_: value }
    }

    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.value_ }
}

pub type PropertiesEnumerationMode = u32;
/// String and then Symbol properties according to the spec
/// https://tc39.es/ecma262/#sec-object.assign
pub const kEnumerationOrder: PropertiesEnumerationMode = 0;
/// Order of property addition
pub const kPropertyAdditionOrder: PropertiesEnumerationMode = 1;

pub type StringTransitionStrategy = i32;
pub mod string_transition_strategy {
    /// The string must be transitioned to a new representation by first copying.
    pub const kCopy: i32 = 0;
    /// The string can be transitioned in-place by changing its map.
    pub const kInPlace: i32 = 1;
    /// The string is already transitioned to the desired representation.
    pub const kAlreadyTransitioned: i32 = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointer {
    pub value_: u32,
}

impl WasmCodePointer {
    pub const kWasmCodePointerTableEntrySize: u32 = (kSystemPointerSize + kUInt64Size) as u32;

    pub const kIndexSpaceSize: u32 =
        (kWasmCodePointerTableReservationSize / Self::kWasmCodePointerTableEntrySize as usize) as u32;

    #[inline]
    pub unsafe fn new() -> Self { Self { value_: u32::MAX } }

    #[inline]
    pub unsafe fn new_u32(value: u32) -> Self {
        // Most `WasmCodePointer`s are stored in trusted space (in
        // `WasmInternalFunction` and `WasmDispatchTable`). A few rare pointers are
        // stored in untrusted space, like feedback data. We need to be careful
        // there to either validate the pointer before use or otherwise making sure
        // that a manipulated code pointer does not cause a sandbox escape.
        // This DCHECK does not protect against anything but catches such cases
        // earlier.
        // Calls via WasmCodePointer to already mask the value to avoid OOB reads.
        Self { value_: value }
    }

    #[inline]
    pub unsafe fn value(self) -> u32 { self.value_ }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.value_ == other.value_ }

    #[inline]
    pub unsafe fn op_ne(self, other: Self) -> bool { self.value_ != other.value_ }
}

pub const kInvalidWasmSignatureHash: usize = !0;

pub type CallJumpMode = i32;
pub mod call_jump_mode {
    pub const kCall: i32 = 0;
    pub const kTailCall: i32 = 1;
}

pub const kPreallocatedNumberStringTableSize: u32 = 100;

pub type PrimitiveType = i32;
pub mod primitive_type {
    pub const kBoolean: i32 = 0;
    pub const kNumber: i32 = 1;
    pub const kString: i32 = 2;
    pub const kSymbol: i32 = 3;
}

pub type SilenceNanMode = i32;
pub mod silence_nan_mode {
    pub const kSilenceUndefined: i32 = 0;
    pub const kPreserveUndefined: i32 = 1;
}

#[inline]
pub unsafe fn op_shl_SilenceNanMode(os: *mut ostream, mode: SilenceNanMode) -> *mut ostream {
    match mode {
        silence_nan_mode::kSilenceUndefined => return op_shl_char_traits_i8_i8_ptr(os, c"SilenceUndefined".as_ptr()),
        silence_nan_mode::kPreserveUndefined => return op_shl_char_traits_i8_i8_ptr(os, c"PreserveUndefined".as_ptr()),
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

/// Tag dispatching support for atomic loads and stores.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AcquireLoadTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelaxedLoadTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReleaseStoreTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RelaxedStoreTag {
    pub _empty: u8,
}

pub const kAcquireLoad: AcquireLoadTag = AcquireLoadTag { _empty: 0 };

pub const kRelaxedLoad: RelaxedLoadTag = RelaxedLoadTag { _empty: 0 };

pub const kReleaseStore: ReleaseStoreTag = ReleaseStoreTag { _empty: 0 };

pub const kRelaxedStore: RelaxedStoreTag = RelaxedStoreTag { _empty: 0 };

pub const kAdd_StringConstant_Internalize_CacheSlotOffset: i32 = 1;

pub type AddStringConstantAndInternalizeVariant = u8;
pub mod add_string_constant_and_internalize_variant {
    pub const kLhsIsStringConstant: u8 = 0;
    pub const kRhsIsStringConstant: u8 = 1;
}
