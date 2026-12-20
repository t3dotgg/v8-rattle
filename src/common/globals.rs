// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/common/globals.h

use std::marker::PhantomData;
use crate::include::v8_internal::{
    API_TAGGED_SIZE, GARBAGE_COLLECTION_REASON_MAX_VALUE, GB, HEAP_OBJECT_TAG, Internals, KB, MB,
    PTR_COMPR_CAGE_BASE_ALIGNMENT, SMI_SHIFT_SIZE, SMI_TAG_SIZE, SMI_VALUE_SIZE,
    WASM_CODE_POINTER_TABLE_RESERVATION_SIZE,
};
use crate::include::v8_maybe::New;
use crate::lib::ostream::{ostream, print_str};
use crate::src::base::flags;
use crate::src::base::flags::{Eq, IsolateMarkingFlags};
use crate::src::base::hashing::HashValueWithId;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::bit_cast;
use crate::src::base::numbers::double::uint64_to_double;
use crate::src::compiler::operator::OpShl;
use crate::third_party::abseil_cpp::absl::hash::internal::hash::{AbslHashValue, MixingHashState};
#[cfg(feature = "v8")]
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_32, BIT_FIELD_SHIFT_52, BitField};
#[cfg(feature = "v8")]
use crate::src::base::build_config::PAGE_SIZE_BITS;
#[cfg(feature = "v8")]
use crate::src::base::enum_set::EnumSet;
#[cfg(feature = "v8")]
use crate::src::base::strong_alias::{AdaptArguments, GCEpoch, JSDispatchHandle, SharedFlag};
#[cfg(feature = "v8")]
use crate::src::copies::common::globals::absl_hash_value;

/// Minimum stack size in KB required by compilers.
pub const STACK_SPACE_REQUIRED_FOR_COMPILATION: i32 = 40;

/// In order to emit more efficient stack checks in optimized code,
/// deoptimization may implicitly exceed the V8 stack limit by this many bytes.
/// Stack checks in functions with `difference between optimized and unoptimized
/// stack frame sizes <= slack` can simply emit the simple stack check.
pub const STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES: i32 = 256;

// Sanity-check, assuming that we aim for a real OS stack size of at least 1MB.
const _: () = assert!(984 * KB + STACK_LIMIT_SLACK_FOR_DEOPTIMIZATION_IN_BYTES <= MB);

/// This constant is used for detecting whether the machine has >= 4GB of
/// physical memory by checking the max old space size.
pub const SHORT_BUILTIN_CALLS_OLD_SPACE_SIZE_THRESHOLD: usize = 2 * GB as usize;

// -----------------------------------------------------------------------------
// Constants

pub const MAX_INT: i32 = 0x7FFFFFFF;

pub const MIN_INT: i32 = i32::MIN;

pub const MAX_INT8: i32 = (1 << 7) - 1;

pub const MIN_INT8: i32 = -(1 << 7);

pub const MAX_UINT8: i32 = (1 << 8) - 1;

pub const MAX_INT16: i32 = (1 << 15) - 1;

pub const MIN_INT16: i32 = -(1 << 15);

pub const MAX_UINT16: i32 = (1 << 16) - 1;

pub static MAX_UINT16_STATIC: rt::Const<i32> = rt::Const::new(MAX_UINT16);

pub const MAX_INT31: i32 = MAX_INT / 2;

pub const MIN_INT31: i32 = MIN_INT / 2;

pub const MAX_UINT32: u32 = 0xFFFF_FFFF;

pub static MAX_UINT32_STATIC: rt::Const<u32> = rt::Const::new(MAX_UINT32);

pub const MAX_UINT64: usize = 0xFFFF_FFFF_FFFF_FFFF;

pub static MAX_UINT64_STATIC: rt::Const<usize> = rt::Const::new(MAX_UINT64);

pub const UINT8_SIZE: i32 = size_of::<u8>() as i32;

pub const BYTE_SIZE: i32 = 1;

pub const CHAR_SIZE: i32 = size_of::<i8>() as i32;

/// NOLINT
pub const SHORT_SIZE: i32 = size_of::<i16>() as i32;

pub const INT16_SIZE: i32 = size_of::<i16>() as i32;

pub const UINT16_SIZE: i32 = size_of::<u16>() as i32;

pub const INT_SIZE: i32 = size_of::<i32>() as i32;

pub const INT32_SIZE: i32 = size_of::<i32>() as i32;

pub const UINT32_SIZE: i32 = size_of::<u32>() as i32;

pub const INT64_SIZE: i32 = size_of::<isize>() as i32;

pub const UINT64_SIZE: i32 = size_of::<usize>() as i32;

pub const SIZET_SIZE: i32 = size_of::<usize>() as i32;

pub const FLOAT16_SIZE: i32 = size_of::<u16>() as i32;

pub const FLOAT_SIZE: i32 = size_of::<f32>() as i32;

pub const DOUBLE_SIZE: i32 = size_of::<f64>() as i32;

pub const INTPTR_SIZE: i32 = size_of::<isize>() as i32;

pub const U_INTPTR_SIZE: i32 = size_of::<usize>() as i32;

pub const SYSTEM_POINTER_SIZE: i32 = size_of::<*mut rt::c_void>() as i32;

pub static SYSTEM_POINTER_SIZE_STATIC: rt::Const<i32> = rt::Const::new(SYSTEM_POINTER_SIZE);

pub const SYSTEM_POINTER_HEX_DIGITS: i32 = if SYSTEM_POINTER_SIZE == 4 { 8 } else { 12 };

pub const PC_ON_STACK_SIZE: i32 = SYSTEM_POINTER_SIZE;

pub const FP_ON_STACK_SIZE: i32 = SYSTEM_POINTER_SIZE;

pub const ELIDED_FRAME_SLOTS: i32 = PC_ON_STACK_SIZE / SYSTEM_POINTER_SIZE;

pub const DOUBLE_SIZE_LOG2: i32 = 3;

/// The maximal length of the string representation for a double value.
/// 1) The max length for values in the scientific notation (e.g.
/// "-2.2250738585072020E-308"). is 24:
/// - 17 decimal digits, see base::BASE10_MAXIMAL_LENGTH (dtoa.h)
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
pub const MAX_DOUBLE_STRING_LENGTH: i32 = 25;

/// Total wasm code space per engine (i.e. per process) is limited to make
/// certain attacks that rely on heap spraying harder.
/// Do not access directly, but via the {--wasm-max-committed-code-mb} flag.
/// Just below 4GB, such that {kMaxWasmCodeMemory} fits in a 32-bit size_t.
pub const MAX_COMMITTED_WASM_CODE_MB: u32 = 4095;

/// Use 1024 MB limit for code spaces on other platforms. This is smaller than
/// the total allowed code space (kMaxWasmCodeMemory) to avoid unnecessarily
/// big reservations, and to ensure that distances within a code space fit
/// within a 32-bit signed integer.
pub const DEFAULT_MAX_WASM_CODE_SPACE_SIZE_MB: u32 = 1024;

/// Align IsolateData to a most common CPU cache line size.
pub const ISOLATE_DATA_ALIGNMENT: usize = 64;

pub const SYSTEM_POINTER_SIZE_LOG2: i32 = 3;

pub const PLATFORM_REQUIRES_CODE_RANGE: bool = true;

pub const MAXIMAL_CODE_RANGE_SIZE: usize = (512 * MB) as usize;

/// OS page.
pub const MIN_EXPECTED_OS_PAGE_SIZE: usize = (4 * KB) as usize;

pub const MINIMUM_CODE_RANGE_SIZE: usize = (64 * MB) as usize;

pub const RESERVED_CODE_RANGE_PAGES: usize = 0;

/// These constants define the total trusted space memory per process.
pub const MAXIMAL_TRUSTED_RANGE_SIZE: usize = (1 * GB) as usize;

const _: () = assert!(SYSTEM_POINTER_SIZE == 1 << SYSTEM_POINTER_SIZE_LOG2);

const _: () =
    assert!(SYSTEM_POINTER_SIZE == INT64_SIZE, "Pointer compression can be enabled only for 64-bit architectures");

pub const TAGGED_SIZE: i32 = INT32_SIZE;

pub static TAGGED_SIZE_STATIC: rt::Const<i32> = rt::Const::new(TAGGED_SIZE);

pub const TAGGED_SIZE_LOG2: i32 = 2;

/// The name used for virtual address space reservations backing the pointer
/// tables. This name is mostly useful for debugging/inspecting and should be
/// visible in e.g. /proc/$pid/maps if the system supports setting names on
/// virtual memory ranges (PR_SET_VMA_ANON_NAME on Linux).
/// TODO(saelo): It might be nicer to have one name per table type, e.g.
/// v8-external-pointer-table, v8-trusted-pointer-table, etc.
pub static POINTER_TABLE_ADDRESS_SPACE_NAME: rt::Global<*const i8> = rt::Global::new(c"v8-pointer-table".as_ptr());

#[cfg(feature = "v8")]
pub const NULL_JS_DISPATCH_HANDLE: JSDispatchHandle = JSDispatchHandle { value: 0, _of: PhantomData };

#[cfg(feature = "v8")]
pub static NULL_JS_DISPATCH_HANDLE_STATIC: rt::Const<JSDispatchHandle> = rt::Const::new(NULL_JS_DISPATCH_HANDLE);

pub const JS_DISPATCH_TABLE_ENTRY_SIZE: i32 = 32;

pub const JS_DISPATCH_TABLE_ENTRY_SIZE_LOG2: i32 = 5;

pub const JS_DISPATCH_TABLE_RESERVATION_SIZE: usize = (16 * JS_DISPATCH_TABLE_ENTRY_SIZE * MB) as usize;

/// The maximum number of entries in a JSDispatchTable.
pub const MAX_JS_DISPATCH_ENTRIES: usize = JS_DISPATCH_TABLE_RESERVATION_SIZE / JS_DISPATCH_TABLE_ENTRY_SIZE as usize;

pub const JS_DISPATCH_HANDLE_SHIFT: u32 = 8;

const _: () = assert!(
    (1i32 << (32 - JS_DISPATCH_HANDLE_SHIFT)) as usize == MAX_JS_DISPATCH_ENTRIES,
    "kJSDispatchTableReservationSize and kJSDispatchEntryHandleShift don't match"
);

const _: () = assert!(TAGGED_SIZE == 1 << TAGGED_SIZE_LOG2);

const _: () = assert!((TAGGED_SIZE == 8) as i32 == false as i32);

const _: () = assert!(size_of::<u32>() == TAGGED_SIZE as usize);

const _: () = assert!(size_of::<i32>() == TAGGED_SIZE as usize);

const _: () = assert!(TAGGED_SIZE == API_TAGGED_SIZE);

// To support 8GB heaps, all allocations are aligned to at least 8 bytes.

/// This type defines the raw storage type for external (or off-V8 heap) pointers
/// stored on V8 heap.
pub const EXTERNAL_POINTER_SLOT_SIZE: i32 = size_of::<u32>() as i32;

const _: () = assert!(EXTERNAL_POINTER_SLOT_SIZE == TAGGED_SIZE);

/// The storage type for pointers referring to CppHeap objects stored on the V8
/// heap.
pub const CPP_HEAP_POINTER_SLOT_SIZE: i32 = size_of::<u32>() as i32;

const _: () = assert!(CPP_HEAP_POINTER_SLOT_SIZE as usize == size_of::<u32>());

// When the sandbox is enabled, trusted pointers are indices into the trusted
// pointer table. Otherwise they are regular tagged pointers.

pub const TRUSTED_POINTER_SIZE: i32 = size_of::<u32>() as i32;

/// Pointers between trusted objects use compressed pointers with the trusted
/// space base when the sandbox is enabled. Otherwise, they are regular tagged
/// pointers. Either way, they are always TAGGED_SIZE fields.
pub const PROTECTED_POINTER_SIZE: i32 = TAGGED_SIZE;

#[cfg(feature = "v8")]
pub const JS_DISPATCH_HANDLE_SIZE: i32 = size_of::<JSDispatchHandle>() as i32;

/// Dispatch handle constant used as a placeholder. This is currently used by
/// compilers when generating JS calls. In that case, the actual dispatch handle
/// value is only loaded by the low-level MacroAssembler operations, but a
/// placeholder value is necessary prior to that to satisfy linkage constraints.
/// TODO(saelo): instead, we could let the compiler load the dispatch handle
/// from the JSFunction and then use a MacroAssembler operation that uses the
/// dispatch handle directly. We just need to be sure that no GC can happen
/// between the load of the dispatch handle and the use.
#[cfg(feature = "v8")]
pub const PLACEHOLDER_DISPATCH_HANDLE: JSDispatchHandle = JSDispatchHandle { value: 0, _of: PhantomData };

#[cfg(feature = "v8")]
pub static PLACEHOLDER_DISPATCH_HANDLE_STATIC: rt::Const<JSDispatchHandle> =
    rt::Const::new(PLACEHOLDER_DISPATCH_HANDLE);

/// Dispatch handle constant that can be used for direct calls when it is known
/// that the callee doesn't use the dispatch handle. This is for example the
/// case when performing direct calls to JS builtins.
#[cfg(feature = "v8")]
pub const INVALID_DISPATCH_HANDLE: JSDispatchHandle =
    JSDispatchHandle { value: 0xffffffff << JS_DISPATCH_HANDLE_SHIFT, _of: PhantomData };

#[cfg(feature = "v8")]
pub static INVALID_DISPATCH_HANDLE_STATIC: rt::Const<JSDispatchHandle> = rt::Const::new(INVALID_DISPATCH_HANDLE);

pub const EMBEDDER_DATA_SLOT_SIZE: i32 = 2 * TAGGED_SIZE;

pub const EMBEDDER_DATA_SLOT_SIZE_IN_TAGGED_SLOTS: i32 = EMBEDDER_DATA_SLOT_SIZE / TAGGED_SIZE;

const _: () = assert!(EMBEDDER_DATA_SLOT_SIZE >= SYSTEM_POINTER_SIZE);

pub const EXTERNAL_ALLOCATION_SOFT_LIMIT: usize = Internals::EXTERNAL_ALLOCATION_SOFT_LIMIT;

pub static EXTERNAL_ALLOCATION_SOFT_LIMIT_STATIC: rt::Const<usize> = rt::Const::new(EXTERNAL_ALLOCATION_SOFT_LIMIT);

/// Maximum object size that gets allocated into regular pages. Objects larger
/// than that size are allocated in large object space and are never moved in
/// memory. This also applies to new space allocation, since objects are never
/// migrated from new space to large object space. Takes double alignment into
/// account.
///
/// Current value: half of the page size.
#[cfg(feature = "v8")]
pub const MAX_REGULAR_HEAP_OBJECT_SIZE: i32 = 1 << (PAGE_SIZE_BITS - 1);

#[cfg(feature = "unittests")]
pub static MAX_REGULAR_HEAP_OBJECT_SIZE_STATIC: rt::Const<i32> = rt::Const::new(MAX_REGULAR_HEAP_OBJECT_SIZE);

pub const BITS_PER_BYTE: i32 = 8;

pub const BITS_PER_BYTE_LOG2: i32 = 3;

pub const BITS_PER_SYSTEM_POINTER: i32 = SYSTEM_POINTER_SIZE * BITS_PER_BYTE;

pub const BITS_PER_SYSTEM_POINTER_LOG2: i32 = SYSTEM_POINTER_SIZE_LOG2 + BITS_PER_BYTE_LOG2;

pub const BITS_PER_INT: i32 = INT_SIZE * BITS_PER_BYTE;

/// Quiet NaNs have bits 51 to 62 set, possibly the sign bit, and no
/// other bits set.
pub const QUIET_NAN_MASK: usize = 0xfff << 51;

pub static QUIET_NAN_MASK_STATIC: rt::Const<usize> = rt::Const::new(QUIET_NAN_MASK);

pub const ONE_BYTE_SIZE: i32 = CHAR_SIZE;

/// 128 bit SIMD value size.
pub const SIMD128_SIZE: i32 = 16;

/// Half of 128 bit SIMD value size.
pub const SIMD128_HALF_SIZE: i32 = SIMD128_SIZE / 2;

/// 256 bit SIMD value size.
pub const SIMD256_SIZE: i32 = 32;

pub const CONTIGUOUS_READ_ONLY_RESERVATION_SIZE: usize = (16 * MB) as usize;

const _: () = assert!(!PLATFORM_REQUIRES_CODE_RANGE || MINIMUM_CODE_RANGE_SIZE >= (64 * MB) as usize);

// In this configuration we only allocate RO objects in the first
// `CONTIGUOUS_READ_ONLY_RESERVATION_SIZE` of the shared data cage. We also create
// red zones in all cages and reservations that can be used to allocate
// `HeapObject`s. within this range, i.e., trusted cage and code range.
//
// We want the reservation size to be a power-of-2 to allow cheap containment
// checks.
const _: () = assert!(
    CONTIGUOUS_READ_ONLY_RESERVATION_SIZE > 0
        && (CONTIGUOUS_READ_ONLY_RESERVATION_SIZE & (CONTIGUOUS_READ_ONLY_RESERVATION_SIZE - 1)) == 0
);

/// The mask here can be used to check whether any Tagged<T> (cage doesn't matter
/// here) is contained in RO space as follows:
///   ((address & CONTIGUOUS_READ_ONLY_SPACE_MASK) == 0) => "object in RO space"
/// See `HeapLayout::in_read_only_space()` for usage.
///
/// E.g., for a 8MiB contiguous region:
/// ```
///   0x00000000ffffffff  // (PTR_COMPR_CAGE_BASE_ALIGNMENT-1)
/// ^ 0x00000000007fffff  // (CONTIGUOUS_READ_ONLY_RESERVATION_SIZE - 1)
/// = 0x00000000ff800000  // CONTIGUOUS_READ_ONLY_SPACE_MASK
/// ```
pub const CONTIGUOUS_READ_ONLY_SPACE_MASK: usize =
    (PTR_COMPR_CAGE_BASE_ALIGNMENT - 1) ^ (CONTIGUOUS_READ_ONLY_RESERVATION_SIZE - 1);

impl LanguageMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Strict as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LanguageMode {
    Sloppy,
    Strict,
}

pub const LANGUAGE_MODE_SIZE: usize = 2;

#[inline]
pub unsafe fn hash_value(mode: LanguageMode) -> usize { mode as usize }

rt::forward!(LanguageMode as HashValueWithId: hash_value(mode: Self) -> usize = hash_value);

#[inline]
pub unsafe fn language_mode2_string(mode: LanguageMode) -> *const i8 {
    match mode {
        LanguageMode::Sloppy => c"sloppy".as_ptr(),
        LanguageMode::Strict => c"strict".as_ptr(),
    }
}

#[inline]
pub unsafe fn print_language_mode(os: *mut ostream, mode: LanguageMode) -> *mut ostream {
    print_str(os, language_mode2_string(mode))
}

rt::forward!(*mut ostream as OpShl<LanguageMode>: op_shl(os: Self, mode: LanguageMode) -> Self = print_language_mode);

#[inline]
pub unsafe fn is_sloppy(language_mode: LanguageMode) -> bool { matches!(language_mode, LanguageMode::Sloppy) }

#[inline]
pub unsafe fn is_strict(language_mode: LanguageMode) -> bool { !matches!(language_mode, LanguageMode::Sloppy) }

#[inline]
pub unsafe fn construct_language_mode(strict_bit: bool) -> LanguageMode { LanguageMode::from_raw(strict_bit as u8) }

/// Return Strict if either of the language modes is Strict, or Sloppy
/// otherwise.
#[inline]
pub unsafe fn stricter_language_mode(mode1: LanguageMode, mode2: LanguageMode) -> LanguageMode {
    const { assert!(LANGUAGE_MODE_SIZE == 2) };
    LanguageMode::from_raw(((mode1 as i32 | mode2 as i32) != 0) as u8)
}

/// A non-keyed store is of the form a.x = foo or a["x"] = foo whereas
/// a keyed store is of the form a[expression] = foo.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StoreOrigin {
    MaybeKeyed,
    Named,
}

impl TypeofMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Inside as i32 || number > Self::NotInside as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TypeofMode {
    Inside,
    NotInside,
}

impl ContextMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::NoContextCells as i32 || number > Self::HasContextCells as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ContextMode {
    NoContextCells,
    HasContextCells,
}

impl SaveFPRegsMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Ignore as i32 || number > Self::Save as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SaveFPRegsMode {
    Ignore,
    Save,
}

/// This enum describes the ownership semantics of a trusted pointer.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TrustedPointerMode {
    /// A regular reference from one HeapObject to another one through a trusted
    /// pointer, where the referenced object should be kept alive as long as the
    /// referencing object is alive.
    Strong,
    /// A reference from one HeapObject to another one through a trusted pointer
    /// with custom ownership semantics. Used for example for references from
    /// JSFunctions to Code objects which follow custom weak ownership semantics.
    Custom,
}

impl TrustedPointerMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Strong as i32 || number > Self::Custom as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// Whether arguments are passed on a known stack location or through a
/// register.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArgvMode {
    Stack,
    Register,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CallApiCallbackMode {
    /// This version of CallApiCallback used by IC system, it gets additional
    /// target function argument which is used both for stack trace reconstruction
    /// in case exception is thrown inside the callback and for callback
    /// side-effects checking by debugger.
    Generic,
    // The following two versions are used for generating calls from optimized
    // code. They don't need to support side effects checking because function
    // will be deoptimized when side effects checking is enabled, and they don't
    // get the target function because it can be reconstructed from the lazy
    // deopt info in case exception is thrown.
    /// This version is used for compiling code when Isolate profiling or runtime
    /// call stats is disabled. The code that uses this version must be created
    /// with a dependency on NoProfilingProtector.
    OptimizedNoProfiling,
    /// This version contains a dynamic check for enabled profiler and it supports
    /// runtime call stats.
    Optimized,
}

/// This constant is used to indicate that feedback is embedded in the bytecode
/// itself.
pub const FEEDBACK_IS_EMBEDDED: i32 = -1;

/// This constant is used as an sentinel value for embedded feedback in
/// byteocode, indicating an uninitialized state.
pub const UNINITIALIZED_EMBEDDED_FEEDBACK: i32 = 0;

/// The bytecode operand indices for embedded feedback. Unary bytecodes only
/// have a single operand (the embedded feedback itself), while binary and
/// compare bytecodes carry the embedded feedback as their second operand.
pub const UNARY_EMBEDDED_FEEDBACK_OPERAND_INDEX: i32 = 0;

pub const EMBEDDED_FEEDBACK_OPERAND_INDEX: i32 = 1;

/// Invalid pointer value used for passing the "not intercepted" result from
/// CallNamedInterceptorXXXX/CallIndexedInterceptorXXX builtins to caller.
pub const NOT_INTERCEPTED_SENTINEL: u32 = HEAP_OBJECT_TAG as u32;

/// ExtendedMap kinds.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExtendedMapKind {
    JSInterceptorMap,
}

impl ExtendedMapKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::JSInterceptorMap as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[inline]
pub unsafe fn extended_map_kind_to_string(kind: ExtendedMapKind) -> *const i8 {
    match kind {
        ExtendedMapKind::JSInterceptorMap => c"JSInterceptorMap".as_ptr(),
    }
}

#[inline]
pub unsafe fn print_extended_map_kind(os: *mut ostream, kind: ExtendedMapKind) -> *mut ostream {
    print_str(os, extended_map_kind_to_string(kind))
}

rt::forward!(*mut ostream as OpShl<ExtendedMapKind>: op_shl(os: Self, kind: ExtendedMapKind) -> Self = print_extended_map_kind);

/// This constant is used as an undefined value when passing source positions.
pub const NO_SOURCE_POSITION: i32 = -1;

/// This constant is used to signal the function entry implicit stack check
/// bytecode offset.
pub const FUNCTION_ENTRY_BYTECODE_OFFSET: i32 = -1;

/// This constant is used to signal the function exit interrupt budget handling
/// bytecode offset.
pub const FUNCTION_EXIT_BYTECODE_OFFSET: i32 = -1;

/// This constant is used to indicate missing deoptimization information.
pub const NO_DEOPTIMIZATION_ID: i32 = -1;

/// Deoptimize bailout kind:
/// - Eager: a check failed in the optimized code and deoptimization happens
///   immediately.
/// - Lazy: the code has been marked as dependent on some assumption which
///   is checked elsewhere and can trigger deoptimization the next time the
///   code is executed.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DeoptimizeKind {
    Eager,
    LazyAfterFastCall,
    Lazy,
}

impl DeoptimizeKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Lazy as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub const LAST_DEOPTIMIZE_KIND: DeoptimizeKind = DeoptimizeKind::Lazy;

pub const DEOPTIMIZE_KIND_COUNT: i32 = LAST_DEOPTIMIZE_KIND as i32 + 1;

impl LookupHoistingMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Normal as i32 || number > Self::LegacySloppy as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LookupHoistingMode {
    Normal,
    LegacySloppy,
}

const _: () = assert!(SMI_VALUE_SIZE <= 32, "Unsupported Smi tagging scheme");

// Smi sign bit position must be 32-bit aligned so we can use sign extension
// instructions on 64-bit architectures without additional shifts.
const _: () = assert!((SMI_VALUE_SIZE + SMI_SHIFT_SIZE + SMI_TAG_SIZE) % 32 == 0, "Unsupported Smi tagging scheme");

const _: () = assert!((SMI_VALUE_SIZE != 32) as i32 == (SMI_VALUE_SIZE == 31) as i32, "Unsupported Smi tagging scheme");

/// Mask for the sign bit in a smi.
pub const SMI_SIGN_MASK: isize = (1usize << (SMI_VALUE_SIZE + SMI_SHIFT_SIZE + SMI_TAG_SIZE - 1)) as isize;

/// Mask applied to an integer hash so the result fits in a non-negative Smi
/// payload (safe to pass to Smi::from_int). One bit narrower than the Smi value
/// field so the sign bit stays clear. Route Smi-stored integer hashes through
/// smi_hash32 / smi_hash64 (utils.h) so they all share this mask.
pub const SMI_HASH_MASK: u32 = ((1usize << (SMI_VALUE_SIZE - 1)) - 1) as u32;

/// Desired alignment for tagged pointers.
pub const OBJECT_ALIGNMENT_BITS: i32 = TAGGED_SIZE_LOG2;

pub const OBJECT_ALIGNMENT: isize = (1i32 << OBJECT_ALIGNMENT_BITS) as isize;

pub const OBJECT_ALIGNMENT_MASK: isize = OBJECT_ALIGNMENT - 1;

/// Object alignment for 8GB pointer compressed heap.
pub const OBJECT_ALIGNMENT8_GB_HEAP: isize = 8;

pub const OBJECT_ALIGNMENT8_GB_HEAP_MASK: isize = OBJECT_ALIGNMENT8_GB_HEAP - 1;

/// Desired alignment for system pointers.
pub const POINTER_ALIGNMENT: isize = (1i32 << SYSTEM_POINTER_SIZE_LOG2) as isize;

pub const POINTER_ALIGNMENT_MASK: isize = POINTER_ALIGNMENT - 1;

/// Desired alignment for double values.
pub const DOUBLE_ALIGNMENT: isize = 8;

pub const DOUBLE_ALIGNMENT_MASK: isize = DOUBLE_ALIGNMENT - 1;

// Desired alignment for generated code is 64 bytes on x64 (to allow 64-bytes
// loop header alignment) and 32 bytes (to improve cache line utilization) on
// other architectures.

pub const CODE_ALIGNMENT_BITS: i32 = 6;

pub const CODE_ALIGNMENT: isize = (1i32 << CODE_ALIGNMENT_BITS) as isize;

pub const WEAK_HEAP_OBJECT_MASK: usize = 1 << 1;

/// The lower 32 bits of the cleared weak reference value is always equal to
/// the |CLEARED_WEAK_HEAP_OBJECT_LOWER32| constant but on 64-bit architectures
/// the value of the upper 32 bits part may be
/// 1) zero when pointer compression is disabled or for a CLEARED_WEAK_VALUE
///    constant,
/// 2) upper 32 bits of the respective cage base when pointer compression is
///    enabled (this is useful for detecting cases when a cleared value loaded
///    from once cage is written to another cage).
/// Note, that real heap objects can't have lower 32 bits equal to 3 because
/// this offset belongs to page header. So, in either case it's enough to
/// compare only the lower 32 bits of a Tagged<MaybeObject> value in order to
/// figure out if it's a cleared reference or not.
pub const CLEARED_WEAK_HEAP_OBJECT_LOWER32: u32 = 3;

// Zap-value: The value used for zapping dead objects.
// Should be a recognizable hex value tagged as a failure.

pub const CLEARED_FREE_MEMORY_VALUE: usize = 0;

pub const ZAP_VALUE: usize = 0xdeadbeedbeadbeef;

pub const GLOBAL_HANDLE_ZAP_VALUE: usize = 0x1baffed00baffedf;

pub const TRACED_HANDLE_EAGER_RESET_ZAP_VALUE: usize = 0x1beffedaabaffedf;

pub const TRACED_HANDLE_MINOR_GC_RESET_ZAP_VALUE: usize = 0x1beffedeebaffedf;

pub const TRACED_HANDLE_MINOR_GC_WEAK_RESET_ZAP_VALUE: usize = 0x1beffed11baffedf;

pub const TRACED_HANDLE_FULL_GC_RESET_ZAP_VALUE: usize = 0x1beffed77baffedf;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HeapObjectReferenceType {
    WEAK,
    STRONG,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArgumentsType {
    Runtime,
    JS,
}

impl ArgumentsType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Runtime as i32 || number > Self::JS as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

// -----------------------------------------------------------------------------
// Miscellaneous

/// NOTE: SpaceIterator depends on AllocationSpace enumeration values being
/// consecutive.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AllocationSpace {
    /// Immortal, immovable and immutable objects,
    RO_SPACE,
    /// Young generation space for regular objects collected
    /// with Scavenger/MinorMS.
    NEW_SPACE,
    /// Old generation regular object space.
    OLD_SPACE,
    /// Old generation code object space, marked executable.
    CODE_SPACE,
    /// Space shared between multiple isolates. Optional.
    SHARED_SPACE,
    /// Space for trusted objects. When the sandbox is enabled,
    /// this space will be located outside of it so that objects in
    /// it cannot directly be corrupted by an attacker.
    TRUSTED_SPACE,
    /// Trusted space but for shared objects. Optional.
    SHARED_TRUSTED_SPACE,
    /// Young generation large object space.
    NEW_LO_SPACE,
    /// Old generation large object space.
    LO_SPACE,
    /// Old generation large code object space.
    CODE_LO_SPACE,
    /// Space shared between multiple isolates. Optional.
    SHARED_LO_SPACE,
    /// Like TRUSTED_SPACE but for shared large objects.
    SHARED_TRUSTED_LO_SPACE,
    /// Like TRUSTED_SPACE but for large objects.
    TRUSTED_LO_SPACE,
}

impl AllocationSpace {
    pub const FIRST_SPACE: Self = Self::RO_SPACE;

    pub const LAST_SPACE: Self = Self::TRUSTED_LO_SPACE;

    pub const FIRST_MUTABLE_SPACE: Self = Self::NEW_SPACE;

    pub const LAST_MUTABLE_SPACE: Self = Self::TRUSTED_LO_SPACE;

    pub const FIRST_GROWABLE_PAGED_SPACE: Self = Self::OLD_SPACE;

    pub const LAST_GROWABLE_PAGED_SPACE: Self = Self::SHARED_TRUSTED_SPACE;

    pub const FIRST_SWEEPABLE_SPACE: Self = Self::NEW_SPACE;

    pub const LAST_SWEEPABLE_SPACE: Self = Self::SHARED_TRUSTED_SPACE;
}

impl AllocationSpace {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::LAST_MUTABLE_SPACE as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

const _: () = assert!(AllocationSpace::FIRST_SPACE as i32 == 0);

#[inline]
pub unsafe fn is_any_code_space(space: AllocationSpace) -> bool {
    matches!(space, AllocationSpace::CODE_SPACE | AllocationSpace::CODE_LO_SPACE)
}

#[inline]
pub unsafe fn is_any_trusted_space(space: AllocationSpace) -> bool {
    matches!(
        space,
        AllocationSpace::TRUSTED_SPACE
            | AllocationSpace::TRUSTED_LO_SPACE
            | AllocationSpace::SHARED_TRUSTED_SPACE
            | AllocationSpace::SHARED_TRUSTED_LO_SPACE
    )
}

#[inline]
pub unsafe fn is_any_writable_shared_space(space: AllocationSpace) -> bool {
    matches!(
        space,
        AllocationSpace::SHARED_SPACE
            | AllocationSpace::SHARED_LO_SPACE
            | AllocationSpace::SHARED_TRUSTED_SPACE
            | AllocationSpace::SHARED_TRUSTED_LO_SPACE
    )
}

#[inline]
pub unsafe fn is_any_new_space(space: AllocationSpace) -> bool {
    matches!(space, AllocationSpace::NEW_SPACE | AllocationSpace::NEW_LO_SPACE)
}

#[inline]
pub unsafe fn is_any_large_space(space: AllocationSpace) -> bool {
    matches!(
        space,
        AllocationSpace::NEW_LO_SPACE
            | AllocationSpace::LO_SPACE
            | AllocationSpace::CODE_LO_SPACE
            | AllocationSpace::SHARED_LO_SPACE
            | AllocationSpace::TRUSTED_LO_SPACE
    )
}

#[inline]
pub unsafe fn to_string(space: AllocationSpace) -> *const i8 {
    match space {
        AllocationSpace::RO_SPACE => c"read_only_space".as_ptr(),
        AllocationSpace::NEW_SPACE => c"new_space".as_ptr(),
        AllocationSpace::OLD_SPACE => c"old_space".as_ptr(),
        AllocationSpace::CODE_SPACE => c"code_space".as_ptr(),
        AllocationSpace::SHARED_SPACE => c"shared_space".as_ptr(),
        AllocationSpace::TRUSTED_SPACE => c"trusted_space".as_ptr(),
        AllocationSpace::SHARED_TRUSTED_SPACE => c"shared_trusted_space".as_ptr(),
        AllocationSpace::NEW_LO_SPACE => c"new_large_object_space".as_ptr(),
        AllocationSpace::LO_SPACE => c"large_object_space".as_ptr(),
        AllocationSpace::CODE_LO_SPACE => c"code_large_object_space".as_ptr(),
        AllocationSpace::SHARED_LO_SPACE => c"shared_large_object_space".as_ptr(),
        AllocationSpace::SHARED_TRUSTED_LO_SPACE => c"shared_trusted_large_object_space".as_ptr(),
        AllocationSpace::TRUSTED_LO_SPACE => c"trusted_large_object_space".as_ptr(),
    }
}

#[inline]
pub unsafe fn print_allocation_space(os: *mut ostream, space: AllocationSpace) -> *mut ostream {
    print_str(os, to_string(space))
}

rt::forward!(*mut ostream as OpShl<AllocationSpace>: op_shl(os: Self, space: AllocationSpace) -> Self = print_allocation_space);

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AllocationType {
    /// Regular object allocated in NEW_SPACE or NEW_LO_SPACE.
    Young,
    /// Regular object allocated in OLD_SPACE or LO_SPACE.
    Old,
    /// InstructionStream object allocated in CODE_SPACE or CODE_LO_SPACE.
    Code,
    /// Map object allocated in OLD_SPACE.
    Map,
    /// Object allocated in RO_SPACE.
    ReadOnly,
    /// Regular object allocated in OLD_SPACE in the shared heap.
    SharedOld,
    /// Map object in OLD_SPACE in the shared heap.
    SharedMap,
    /// Trusted objects in TRUSTED_SPACE in the shared heap.
    SharedTrusted,
    /// Object allocated in TRUSTED_SPACE or TRUSTED_LO_SPACE.
    Trusted,
}

impl AllocationType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Trusted as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[inline]
pub unsafe fn to_string_allocation_type(kind: AllocationType) -> *const i8 {
    match kind {
        AllocationType::Young => c"Young".as_ptr(),
        AllocationType::Old => c"Old".as_ptr(),
        AllocationType::Code => c"Code".as_ptr(),
        AllocationType::Map => c"Map".as_ptr(),
        AllocationType::ReadOnly => c"ReadOnly".as_ptr(),
        AllocationType::SharedOld => c"SharedOld".as_ptr(),
        AllocationType::SharedMap => c"SharedMap".as_ptr(),
        AllocationType::Trusted => c"Trusted".as_ptr(),
        AllocationType::SharedTrusted => c"SharedTrusted".as_ptr(),
    }
}

#[inline]
pub unsafe fn print_allocation_type(os: *mut ostream, type_: AllocationType) -> *mut ostream {
    print_str(os, to_string_allocation_type(type_))
}

rt::forward!(*mut ostream as OpShl<AllocationType>: op_shl(os: Self, type_: AllocationType) -> Self = print_allocation_type);

pub type RequestedGCKind = u8;
pub mod requested_gc_kind {
    pub const MAJOR: u8 = 1;
    pub const LAST_RESORT: u8 = 1 << 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllocationHint {
    pub may_grow: bool,
}

impl AllocationHint {
    #[inline]
    pub unsafe fn new() -> Self { Self { may_grow: false } }

    #[inline]
    pub unsafe fn with_may_grow(self) -> Self { Self::with_may_grow_(true) }

    #[inline]
    pub unsafe fn may_grow(self) -> bool { self.may_grow }

    #[inline]
    pub unsafe fn with_may_grow_(may_grow: bool) -> Self { Self { may_grow } }
}

/// Reason for a garbage collection.
///
/// These values are persisted to logs. Entries should not be renumbered and
/// numeric values should never be reused. If you add new items here, update
/// src/tools/metrics/histograms/enums.xml in chromium.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GarbageCollectionReason {
    Unknown = 0,
    AllocationFailure = 1,
    AllocationLimit = 2,
    ContextDisposal = 3,
    CountersExtension = 4,
    Debugger = 5,
    Deserializer = 6,
    ExternalMemoryPressure = 7,
    FinalizeMarkingViaStackGuard = 8,
    FinalizeMarkingViaTask = 9,
    FullHashtable = 10,
    HeapProfiler = 11,
    Task = 12,
    LastResort = 13,
    LowMemoryNotification = 14,
    MakeHeapIterable = 15,
    MemoryPressure = 16,
    MemoryReducer = 17,
    Runtime = 18,
    SamplingProfiler = 19,
    SnapshotCreator = 20,
    Testing = 21,
    ExternalFinalize = 22,
    GlobalAllocationLimit = 23,
    MeasureMemory = 24,
    BackgroundAllocationFailure = 25,
    FinalizeConcurrentMinorMS = 26,
    CppHeapAllocationFailure = 27,
    Frozen = 28,
    IdleContextDisposal = 29,
    FinalizeMinorMSForMajorGC = 30,
    NUM_REASONS,
}

const _: () = assert!(
    GARBAGE_COLLECTION_REASON_MAX_VALUE == GarbageCollectionReason::NUM_REASONS as i32 - 1,
    "The value of kGarbageCollectionReasonMaxValue is inconsistent."
);

#[inline]
pub unsafe fn to_string_garbage_collection_reason(reason: GarbageCollectionReason) -> *const i8 {
    match reason {
        GarbageCollectionReason::AllocationFailure => c"allocation failure".as_ptr(),
        GarbageCollectionReason::AllocationLimit => c"allocation limit".as_ptr(),
        GarbageCollectionReason::ContextDisposal => c"context disposal".as_ptr(),
        GarbageCollectionReason::CountersExtension => c"counters extension".as_ptr(),
        GarbageCollectionReason::Debugger => c"debugger".as_ptr(),
        GarbageCollectionReason::Deserializer => c"deserialize".as_ptr(),
        GarbageCollectionReason::ExternalMemoryPressure => c"external memory pressure".as_ptr(),
        GarbageCollectionReason::FinalizeMarkingViaStackGuard => {
            c"finalize incremental marking via stack guard".as_ptr()
        }
        GarbageCollectionReason::FinalizeMarkingViaTask => c"finalize incremental marking via task".as_ptr(),
        GarbageCollectionReason::FullHashtable => c"full hash-table".as_ptr(),
        GarbageCollectionReason::HeapProfiler => c"heap profiler".as_ptr(),
        GarbageCollectionReason::Task => c"task".as_ptr(),
        GarbageCollectionReason::LastResort => c"last resort".as_ptr(),
        GarbageCollectionReason::LowMemoryNotification => c"low memory notification".as_ptr(),
        GarbageCollectionReason::MakeHeapIterable => c"make heap iterable".as_ptr(),
        GarbageCollectionReason::MemoryPressure => c"memory pressure".as_ptr(),
        GarbageCollectionReason::MemoryReducer => c"memory reducer".as_ptr(),
        GarbageCollectionReason::Runtime => c"runtime".as_ptr(),
        GarbageCollectionReason::SamplingProfiler => c"sampling profiler".as_ptr(),
        GarbageCollectionReason::SnapshotCreator => c"snapshot creator".as_ptr(),
        GarbageCollectionReason::Testing => c"testing".as_ptr(),
        GarbageCollectionReason::ExternalFinalize => c"external finalize".as_ptr(),
        GarbageCollectionReason::GlobalAllocationLimit => c"global allocation limit".as_ptr(),
        GarbageCollectionReason::MeasureMemory => c"measure memory".as_ptr(),
        GarbageCollectionReason::Unknown => c"unknown".as_ptr(),
        GarbageCollectionReason::BackgroundAllocationFailure => c"background allocation failure".as_ptr(),
        GarbageCollectionReason::FinalizeConcurrentMinorMS => c"finalize concurrent MinorMS".as_ptr(),
        GarbageCollectionReason::FinalizeMinorMSForMajorGC => c"finalize MinorMS for major GC".as_ptr(),
        GarbageCollectionReason::CppHeapAllocationFailure => c"CppHeap allocation failure".as_ptr(),
        GarbageCollectionReason::Frozen => c"frozen".as_ptr(),
        GarbageCollectionReason::IdleContextDisposal => c"idle context disposal".as_ptr(),
        GarbageCollectionReason::NUM_REASONS => unreachable!(),
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum HeapGrowingMode {
    Slow,
    Conservative,
    Minimal,
    Default,
}

#[inline]
pub unsafe fn is_shared_allocation_type(kind: AllocationType) -> bool {
    matches!(kind, AllocationType::SharedOld | AllocationType::SharedMap | AllocationType::SharedTrusted)
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RecordYoungSlot {
    No,
    Yes,
}

impl RecordYoungSlot {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Yes as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AllocationAlignment {
    /// The allocated address is TAGGED_SIZE aligned (this is default for most of
    /// the allocations).
    TaggedAligned,
    /// The allocated address is DOUBLE_SIZE aligned.
    DoubleAligned,
    /// The (allocated address + TAGGED_SIZE) is DOUBLE_SIZE aligned.
    DoubleUnaligned,
}

impl AllocationAlignment {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::DoubleUnaligned as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[cfg(feature = "v8")]
pub const INITIAL_GC_EPOCH: GCEpoch = GCEpoch { value: 0, _of: PhantomData };

impl AccessMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::ATOMIC as i32 || number > Self::NON_ATOMIC as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AccessMode {
    ATOMIC,
    NON_ATOMIC,
}

impl TypedArrayAccessMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Read as i32 || number > Self::Write as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TypedArrayAccessMode {
    Read,
    Write,
}

#[inline]
pub unsafe fn print_typed_array_access_mode(os: *mut ostream, mode: TypedArrayAccessMode) -> *mut ostream {
    match mode {
        TypedArrayAccessMode::Read => print_str(os, c"kRead".as_ptr()),
        TypedArrayAccessMode::Write => print_str(os, c"kWrite".as_ptr()),
    }
}

rt::forward!(*mut ostream as OpShl<TypedArrayAccessMode>: op_shl(os: Self, mode: TypedArrayAccessMode) -> Self = print_typed_array_access_mode);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MinimumCapacity {
    USE_DEFAULT_MINIMUM_CAPACITY,
    USE_CUSTOM_MINIMUM_CAPACITY,
}

impl GarbageCollector {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::SCAVENGER as i32 || number > Self::MINOR_MARK_SWEEPER as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GarbageCollector {
    SCAVENGER,
    MARK_COMPACTOR,
    MINOR_MARK_SWEEPER,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompactionSpaceKind {
    None,
    CompactionSpaceForScavenge,
    CompactionSpaceForMarkCompact,
    CompactionSpaceForMinorMarkSweep,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Executability {
    NOT_EXECUTABLE,
    EXECUTABLE,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PageSize {
    Regular,
    Large,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CodeFlushMode {
    FlushBytecode,
    FlushBaselineCode,
    ForceFlush,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NewJSObjectType {
    /// JS objects that may require embedder fields depending on their instance
    /// type. They are not API wrappers.
    MaybeEmbedderFieldsAndNoApiWrapper,
    /// JS objects that don't require any embedder fields and are not API wrappers.
    NoEmbedderFieldsAndNoApiWrapper,
    /// JS objects that may require embedder fields depending on their instance
    /// type and also are API wrappers.
    MaybeEmbedderFieldsAndApiWrapper,
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn is_baseline_code_flushing_enabled(mode: EnumSet<CodeFlushMode>) -> bool {
    mode.contains(CodeFlushMode::FlushBaselineCode)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn is_byte_code_flushing_enabled(mode: EnumSet<CodeFlushMode>) -> bool {
    mode.contains(CodeFlushMode::FlushBytecode)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn is_force_flushing_enabled(mode: EnumSet<CodeFlushMode>) -> bool {
    mode.contains(CodeFlushMode::ForceFlush)
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn is_flushing_disabled(mode: EnumSet<CodeFlushMode>) -> bool { mode.empty() }

/// Indicates whether a script should be parsed and compiled in REPL mode.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum REPLMode {
    Yes,
    No,
}

#[inline]
pub unsafe fn construct_repl_mode(is_repl_mode: bool) -> REPLMode {
    if is_repl_mode { REPLMode::Yes } else { REPLMode::No }
}

/// Indicates whether a script is parsed during debugging.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParsingWhileDebugging {
    Yes,
    No,
}

/// Flag indicating whether code is built into the VM (one of the natives files).
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NativesFlag {
    NOT_NATIVES_CODE,
    EXTENSION_CODE,
    INSPECTOR_CODE,
}

/// ParseRestriction is used to restrict the set of valid statements in a
/// unit of compilation.  Restriction violations cause a syntax error.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParseRestriction {
    /// All expressions are allowed.
    NO_PARSE_RESTRICTION,
    /// Only a single FunctionLiteral expression.
    ONLY_SINGLE_FUNCTION_LITERAL,
}

impl ParseRestriction {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::ONLY_SINGLE_FUNCTION_LITERAL as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScriptEventType {
    ReserveId,
    Create,
    Deserialize,
    BackgroundCompile,
    StreamingCompileBackground,
    StreamingCompileForeground,
}

/// State for inline cache call sites. Aliased as IC::State.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InlineCacheState {
    /// No feedback will be collected.
    NO_FEEDBACK,
    /// Has never been executed.
    UNINITIALIZED,
    /// Has been executed and only one receiver type has been seen.
    MONOMORPHIC,
    /// Check failed due to prototype (or map deprecation).
    RECOMPUTE_HANDLER,
    /// Multiple receiver types have been seen.
    POLYMORPHIC,
    /// Many DOM receiver types have been seen for the same accessor.
    MEGADOM,
    /// Many receiver types have been seen with the same handler.
    HOMOMORPHIC,
    /// Many receiver types have been seen.
    MEGAMORPHIC,
    /// A generic handler is installed and no extra typefeedback is recorded.
    GENERIC,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WhereToStart {
    StartAtReceiver,
    StartAtPrototype,
}

pub type ResultSentinel = i32;
pub const NOT_FOUND: ResultSentinel = -1;
pub const UNSUPPORTED: ResultSentinel = -2;

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ShouldThrow {
    DontThrow,
    ThrowOnError,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InterceptorKind {
    Named,
    Indexed,
}

/// The result that might be returned by Setter/Definer/Deleter interceptor
/// callback when it doesn't throw an exception.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InterceptorResult {
    False = 0,
    True = 1,
    NotIntercepted = 2,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ThreadKind {
    Main,
    Background,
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
        BitField::<u32, 0, 32, usize>::decode::<{ BitField::<u32, 0, 32, usize>::MASK_U32 }, { BIT_FIELD_SHIFT_0 }>(
            *self.bits(),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn man_high(mut self) -> u32 {
        BitField::<u32, 32, 20, usize>::decode::<{ BitField::<u32, 32, 20, usize>::MASK_U32 }, { BIT_FIELD_SHIFT_32 }>(
            *self.bits(),
        )
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn exp(mut self) -> u32 {
        BitField::<u32, 52, 11, usize>::decode::<{ BitField::<u32, 52, 11, usize>::MASK_U32 }, { BIT_FIELD_SHIFT_52 }>(
            *self.bits(),
        )
    }
}

pub const IEEE_DOUBLE_MANTISSA_WORD_OFFSET: i32 = 0;

pub const IEEE_DOUBLE_EXPONENT_WORD_OFFSET: i32 = 4;

macro_rules! has_smi_tag {
    ($value:expr) => {
        ($value as isize & crate::include::v8_internal::SMI_TAG_MASK) == crate::include::v8_internal::SMI_TAG as isize
    };
}
pub(crate) use has_smi_tag;

// OBJECT_POINTER_ALIGN returns the value aligned as a HeapObject pointer
macro_rules! object_pointer_align {
    ($value:expr) => {
        (($value as isize + crate::src::common::globals::OBJECT_ALIGNMENT_MASK)
            & !crate::src::common::globals::OBJECT_ALIGNMENT_MASK) as i32
    };
}
pub(crate) use object_pointer_align;

/// Prediction hint for branches.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BranchHint {
    None,
    True,
    False,
}

/// Like BranchHint but for GotoIf/GotoIfNot.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum GotoHint {
    None,
    /// Jump to the given label.
    Label,
    /// Don't jump, fall through.
    Fallthrough,
}

/// Defines hints about receiver values based on structural knowledge.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConvertReceiverMode {
    /// Guaranteed to be null or undefined.
    NullOrUndefined,
    /// Guaranteed to never be null or undefined.
    NotNullOrUndefined,
    /// No specific knowledge about receiver.
    Any,
}

impl ConvertReceiverMode {
    pub const LAST: Self = Self::Any;
}

impl ConvertReceiverMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::LAST as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn hash_value_convert_receiver_mode(mode: ConvertReceiverMode) -> usize {
    bit_cast::<u32, _>(&raw const mode) as usize
}

#[cfg(feature = "v8")]
rt::forward!(ConvertReceiverMode as HashValueWithId: hash_value(mode: Self) -> usize = hash_value_convert_receiver_mode);

#[inline]
pub unsafe fn print_convert_receiver_mode(os: *mut ostream, mode: ConvertReceiverMode) -> *mut ostream {
    match mode {
        ConvertReceiverMode::NullOrUndefined => print_str(os, c"NULL_OR_UNDEFINED".as_ptr()),
        ConvertReceiverMode::NotNullOrUndefined => print_str(os, c"NOT_NULL_OR_UNDEFINED".as_ptr()),
        ConvertReceiverMode::Any => print_str(os, c"ANY".as_ptr()),
    }
}

rt::forward!(*mut ostream as OpShl<ConvertReceiverMode>: op_shl(os: Self, mode: ConvertReceiverMode) -> Self = print_convert_receiver_mode);

/// Valid hints for the abstract operation ordinary_to_primitive,
/// implemented according to ES6, section 7.1.1.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum OrdinaryToPrimitiveHint {
    Number,
    String,
}

/// Valid hints for the abstract operation ToPrimitive,
/// implemented according to ES6, section 7.1.1.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ToPrimitiveHint {
    Default,
    Number,
    String,
}

/// Defines specifics about arguments object or rest parameter creation.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CreateArgumentsType {
    MappedArguments,
    UnmappedArguments,
    RestParameter,
}

impl CreateArgumentsType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::RestParameter as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn hash_value_create_arguments_type(type_: CreateArgumentsType) -> usize {
    bit_cast::<u8, _>(&raw const type_) as usize
}

#[cfg(feature = "v8")]
rt::forward!(CreateArgumentsType as HashValueWithId: hash_value(type_: Self) -> usize = hash_value_create_arguments_type);

#[inline]
pub unsafe fn print_create_arguments_type(os: *mut ostream, type_: CreateArgumentsType) -> *mut ostream {
    match type_ {
        CreateArgumentsType::MappedArguments => print_str(os, c"MAPPED_ARGUMENTS".as_ptr()),
        CreateArgumentsType::UnmappedArguments => print_str(os, c"UNMAPPED_ARGUMENTS".as_ptr()),
        CreateArgumentsType::RestParameter => print_str(os, c"REST_PARAMETER".as_ptr()),
    }
}

rt::forward!(*mut ostream as OpShl<CreateArgumentsType>: op_shl(os: Self, type_: CreateArgumentsType) -> Self = print_create_arguments_type);

/// Threshold calculated using a microbenckmark.
/// https://chromium-review.googlesource.com/c/v8/v8/+/3429210
pub const SCOPE_INFO_MAX_INLINED_LOCAL_NAMES_SIZE: i32 = 75;

/// The first 4 scopes are top-level scopes. The order is used for range checks.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ScopeType {
    /// Start of top-level scopes.
    /// The top-level scope for a script or a top-level eval.
    SCRIPT_SCOPE,
    /// The top-level scope for a repl-mode script.
    REPL_MODE_SCOPE,
    /// The top-level scope for an eval source.
    EVAL_SCOPE,
    /// The scope introduced by a module literal
    MODULE_SCOPE,
    /// End of top-level scopes.
    /// The scope introduced by a class.
    CLASS_SCOPE,
    /// The top-level scope for a function.
    FUNCTION_SCOPE,
    /// The scope introduced by catch.
    CATCH_SCOPE,
    /// The scope introduced by a new block.
    BLOCK_SCOPE,
    /// The scope introduced by with.
    WITH_SCOPE,
    /// Synthetic scope for ShadowRealm NativeContexts.
    SHADOW_REALM_SCOPE,
}

impl ScopeType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::SHADOW_REALM_SCOPE as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// AllocationSiteMode controls whether allocations are tracked by an allocation
/// site.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AllocationSiteMode {
    DONT_TRACK_ALLOCATION_SITE,
    TRACK_ALLOCATION_SITE,
}

impl AllocationSiteMode {
    pub const LAST_ALLOCATION_SITE_MODE: Self = Self::TRACK_ALLOCATION_SITE;
}

impl AllocationSiteMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::LAST_ALLOCATION_SITE_MODE as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl AllocationSiteUpdateMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Update as i32 || number > Self::CheckOnly as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AllocationSiteUpdateMode {
    Update,
    CheckOnly,
}

pub const HOLE_NAN_UPPER32: u32 = 0xFFF7FFFF;

pub const HOLE_NAN_LOWER32: u32 = 0xFFF7FFFF;

pub const UNDEFINED_NAN_UPPER32: u32 = 0xFFF6FFFF;

pub const UNDEFINED_NAN_LOWER32: u32 = 0xFFF6FFFF;

pub const HOLE_NAN_INT64: usize = ((HOLE_NAN_UPPER32 as usize) << 32) | HOLE_NAN_LOWER32 as usize;

pub static HOLE_NAN_INT64_STATIC: rt::Const<usize> = rt::Const::new(HOLE_NAN_INT64);

pub const UNDEFINED_NAN_INT64: usize = ((UNDEFINED_NAN_UPPER32 as usize) << 32) | UNDEFINED_NAN_LOWER32 as usize;

#[inline]
pub unsafe fn undefined_nan() -> f64 { uint64_to_double(UNDEFINED_NAN_INT64) }

/// ES6 section 20.1.2.6 Number.MAX_SAFE_INTEGER
/// 2^53-1
pub const MAX_SAFE_INTEGER_UINT64: usize = (1 << 53) - 1;

pub const MAX_SAFE_INTEGER: f64 = 9007199254740991.0;

/// ES6 section 21.1.2.8 Number.MIN_SAFE_INTEGER
pub const MIN_SAFE_INTEGER: f64 = -9007199254740991.0;

pub const MAX_UINT32_DOUBLE: f64 = 4294967295.0;

/// 2^52 - 1
pub const MAX_ADDITIVE_SAFE_INTEGER: isize = (1 << 52) - 1;

/// - (2^52 - 1)
pub const MIN_ADDITIVE_SAFE_INTEGER: isize = -(1 << 52) + 1;

/// 2^50 - 1
pub const MAX_ADDITIVE_SAFE_INTEGER_FEEDBACK: isize = (1 << 50) - 1;

/// - 2^50
pub const MIN_ADDITIVE_SAFE_INTEGER_FEEDBACK: isize = -(1 << 50);

pub const ADDITIVE_SAFE_INTEGER_FEEDBACK_BIT_LENGTH: i32 = 51;

/// Number of bits to shift left before addition to detect potential overflow.
pub const ADDITIVE_SAFE_INTEGER_FEEDBACK_SHIFT: i32 = 64 - ADDITIVE_SAFE_INTEGER_FEEDBACK_BIT_LENGTH;

/// The order of this enum has to be kept in sync with the predicates below.
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VariableMode {
    /// User declared variables:
    /// declared via 'let' declarations (first lexical)
    Let,
    /// declared via 'const' declarations
    Const,
    /// declared via 'using' declaration for explicit resource management
    Using,
    /// declared via 'await using' declaration for explicit resource
    /// management
    /// (last lexical)
    AwaitUsing,
    /// declared via 'var', and 'function' declarations
    Var,
    /// Variables introduced by the compiler:
    /// temporary variables (not user-visible), stack-allocated
    /// unless the scope as a whole has forced context allocation
    Temporary,
    /// always require dynamic lookup (we don't know
    /// the declaration)
    Dynamic,
    /// requires dynamic lookup, but we know that the
    /// variable is global unless it has been shadowed
    /// by an eval-introduced variable
    DynamicGlobal,
    /// requires dynamic lookup, but we know that the
    /// variable is local and where it is unless it
    /// has been shadowed by an eval-introduced
    /// variable
    DynamicLocal,
    /// Variables for private methods or accessors whose access require
    /// brand check. Declared only in class scopes by the compiler
    /// and allocated only in class contexts:
    /// Does not coexist with any other variable with the same
    /// name in the same scope.
    PrivateMethod,
    /// Incompatible with variables with the same name but
    /// any mode other than PrivateGetterOnly. Transition to
    /// PrivateGetterAndSetter if a later declaration for the
    /// same name with PrivateGetterOnly is made.
    PrivateSetterOnly,
    /// Incompatible with variables with the same name but
    /// any mode other than PrivateSetterOnly. Transition to
    /// PrivateGetterAndSetter if a later declaration for the
    /// same name with PrivateSetterOnly is made.
    PrivateGetterOnly,
    /// Does not coexist with any other variable with the
    /// same name in the same scope.
    PrivateGetterAndSetter,
}

impl VariableMode {
    pub const FIRST_IMMUTABLE_LEXICAL_VARIABLE_MODE: Self = Self::Const;

    pub const LAST_LEXICAL_VARIABLE_MODE: Self = Self::AwaitUsing;
}

impl VariableMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::PrivateGetterAndSetter as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[inline]
pub unsafe fn immutable_lexical_variable_mode_to_string(mode: VariableMode) -> *const i8 {
    match mode {
        VariableMode::Const => c"const".as_ptr(),
        VariableMode::Using => c"using".as_ptr(),
        VariableMode::AwaitUsing => c"await using".as_ptr(),
        _ => unreachable!(),
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VariableKind {
    NORMAL_VARIABLE,
    PARAMETER_VARIABLE,
    THIS_VARIABLE,
    SLOPPY_BLOCK_FUNCTION_VARIABLE,
    SLOPPY_FUNCTION_NAME_VARIABLE,
}

impl VariableKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::SLOPPY_FUNCTION_NAME_VARIABLE as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[inline]
pub unsafe fn is_dynamic_variable_mode(mode: VariableMode) -> bool {
    mode as u8 >= VariableMode::Dynamic as u8 && mode as u8 <= VariableMode::DynamicLocal as u8
}

#[inline]
pub unsafe fn is_declared_variable_mode(mode: VariableMode) -> bool {
    // Implies that mode >= VariableMode::Let.
    const { assert!(VariableMode::Let as i32 == 0) };
    mode as u8 <= VariableMode::Var as u8
}

#[inline]
pub unsafe fn is_private_accessor_variable_mode(mode: VariableMode) -> bool {
    mode as u8 >= VariableMode::PrivateSetterOnly as u8 && mode as u8 <= VariableMode::PrivateGetterAndSetter as u8
}

pub unsafe fn is_private_accessor_variable_mode_plain(p0: u8) -> bool {
    is_private_accessor_variable_mode(VariableMode::from_raw(p0))
}

#[inline]
pub unsafe fn is_private_method_variable_mode(mode: VariableMode) -> bool {
    matches!(mode, VariableMode::PrivateMethod)
}

pub unsafe fn is_private_method_variable_mode_plain(p0: u8) -> bool {
    is_private_method_variable_mode(VariableMode::from_raw(p0))
}

#[inline]
pub unsafe fn is_private_method_or_accessor_variable_mode(mode: VariableMode) -> bool {
    is_private_method_variable_mode(mode) || is_private_accessor_variable_mode(mode)
}

pub unsafe fn is_private_method_or_accessor_variable_mode_plain(p0: u8) -> bool {
    is_private_method_or_accessor_variable_mode(VariableMode::from_raw(p0))
}

#[inline]
pub unsafe fn is_serializable_variable_mode(mode: VariableMode) -> bool {
    is_declared_variable_mode(mode) || is_private_method_or_accessor_variable_mode(mode)
}

#[inline]
pub unsafe fn is_immutable_lexical_variable_mode(mode: VariableMode) -> bool {
    mode as u8 >= VariableMode::FIRST_IMMUTABLE_LEXICAL_VARIABLE_MODE as u8
        && mode as u8 <= VariableMode::LAST_LEXICAL_VARIABLE_MODE as u8
}

#[inline]
pub unsafe fn is_immutable_lexical_or_private_variable_mode(mode: VariableMode) -> bool {
    is_immutable_lexical_variable_mode(mode) || is_private_method_or_accessor_variable_mode(mode)
}

#[inline]
pub unsafe fn is_lexical_variable_mode(mode: VariableMode) -> bool {
    // Implies that mode >= VariableMode::Let.
    const { assert!(VariableMode::Let as i32 == 0) };
    mode as u8 <= VariableMode::LAST_LEXICAL_VARIABLE_MODE as u8
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VariableLocation {
    /// Before and during variable allocation, a variable whose location is
    /// not yet determined.  After allocation, a variable looked up as a
    /// property on the global object (and possibly absent).  name() is the
    /// variable name, index() is invalid.
    UNALLOCATED,
    /// A slot in the parameter section on the stack.  index() is the
    /// parameter index, counting left-to-right.  The receiver is index -1;
    /// the first parameter is index 0.
    PARAMETER,
    /// A slot in the local section on the stack.  index() is the variable
    /// index in the stack frame, starting at 0.
    LOCAL,
    /// An indexed slot in a heap context.  index() is the variable index in
    /// the context object on the heap, starting at 0.  scope() is the
    /// corresponding scope.
    CONTEXT,
    /// A named slot in a heap context.  name() is the variable name in the
    /// context object on the heap, with lookup starting at the current
    /// context.  index() is invalid.
    LOOKUP,
    /// A named slot in a module's export table.
    MODULE,
    /// An indexed slot in a script context. index() is the variable
    /// index in the context object on the heap, starting at 0.
    /// Important: REPL_GLOBAL variables from different scripts with the
    ///            same name share a single script context slot. Every
    ///            script context will reserve a slot, but only one will be used.
    /// REPL_GLOBAL variables are stored in script contexts, but accessed like
    /// globals, i.e. they always require a lookup at runtime to find the right
    /// script context.
    REPL_GLOBAL,
}

impl VariableLocation {
    pub const LAST_VARIABLE_LOCATION: Self = Self::REPL_GLOBAL;
}

impl VariableLocation {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::LAST_VARIABLE_LOCATION as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl InitializationFlag {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::CreatedInitialized as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InitializationFlag {
    NeedsInitialization,
    CreatedInitialized,
}

impl IsStaticFlag {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Static as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IsStaticFlag {
    NotStatic,
    Static,
}

impl MaybeAssignedFlag {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::MaybeAssigned as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MaybeAssignedFlag {
    NotAssigned,
    MaybeAssigned,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InterpreterPushArgsMode {
    ArrayFunction,
    WithFinalSpread,
    Other,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOperationFeedback {
    pub _empty: u8,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BinaryOperationFeedbackType {
    None = 0,
    SignedSmall = 1,
    SignedSmallInputs = 3,
    AdditiveSafeInteger = 7,
    Number = 0xF,
    NumberOrOddball = 0x1F,
    BigInt64 = 0x20,
    BigInt = 0x60,
    String = 0x80,
    StringWrapper = 0x100,
    StringOrStringWrapper = 0x180,
    Any = 0x1FF,
}

/// clang-format off
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BinaryOperationFeedbackTypeIndex {
    None,
    SignedSmall,
    SignedSmallInputs,
    AdditiveSafeInteger,
    Number,
    NumberOrOddball,
    BigInt64,
    BigInt,
    String,
    StringWrapper,
    StringOrStringWrapper,
    Any,
}

impl BinaryOperationFeedbackTypeIndex {
    pub const FIRST_TYPE_INDEX: Self = Self::None;

    pub const LAST_TYPE_INDEX: Self = Self::Any;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOperationFeedbackTransitionMap {
    pub map: [[u8; BinaryOperationFeedback::TRANSITION_MAP_STRIDE as usize];
        BinaryOperationFeedback::NUM_TYPE_INDICES as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryOperationFeedbackFeedbackEncodeTable {
    pub lut: [u8; (BinaryOperationFeedbackType::Any as u32 + 1) as usize],
}

impl BinaryOperationFeedbackType {
    // The one with this number, if there is one.
    #[inline(always)]
    pub const fn try_from_raw(number: u32) -> Option<Self> {
        if !matches!(number, 0..=1 | 3 | 7 | 15 | 31..=32 | 96 | 128 | 256 | 384 | 511) {
            return None;
        }
        Some(unsafe { std::mem::transmute(number) })
    }
}

impl BinaryOperationFeedbackTypeIndex {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::LAST_TYPE_INDEX as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl BinaryOperationFeedback {
    pub const NUM_TYPE_INDICES: u32 = BinaryOperationFeedbackTypeIndex::LAST_TYPE_INDEX as u32 + 1;

    /// round up to 2^x for better memory access
    pub const TRANSITION_MAP_STRIDE: u32 = 16;

    #[inline]
    pub unsafe fn decode_type_index(index: BinaryOperationFeedbackTypeIndex) -> BinaryOperationFeedbackType {
        match index {
            BinaryOperationFeedbackTypeIndex::None => BinaryOperationFeedbackType::None,
            BinaryOperationFeedbackTypeIndex::SignedSmall => BinaryOperationFeedbackType::SignedSmall,
            BinaryOperationFeedbackTypeIndex::SignedSmallInputs => BinaryOperationFeedbackType::SignedSmallInputs,
            BinaryOperationFeedbackTypeIndex::AdditiveSafeInteger => BinaryOperationFeedbackType::AdditiveSafeInteger,
            BinaryOperationFeedbackTypeIndex::Number => BinaryOperationFeedbackType::Number,
            BinaryOperationFeedbackTypeIndex::NumberOrOddball => BinaryOperationFeedbackType::NumberOrOddball,
            BinaryOperationFeedbackTypeIndex::BigInt64 => BinaryOperationFeedbackType::BigInt64,
            BinaryOperationFeedbackTypeIndex::BigInt => BinaryOperationFeedbackType::BigInt,
            BinaryOperationFeedbackTypeIndex::String => BinaryOperationFeedbackType::String,
            BinaryOperationFeedbackTypeIndex::StringWrapper => BinaryOperationFeedbackType::StringWrapper,
            BinaryOperationFeedbackTypeIndex::StringOrStringWrapper => {
                BinaryOperationFeedbackType::StringOrStringWrapper
            }
            BinaryOperationFeedbackTypeIndex::Any => BinaryOperationFeedbackType::Any,
        }
    }

    #[inline]
    pub unsafe fn type_index_to_string(index: BinaryOperationFeedbackTypeIndex) -> *const i8 {
        match index {
            BinaryOperationFeedbackTypeIndex::None => c"None".as_ptr(),
            BinaryOperationFeedbackTypeIndex::SignedSmall => c"SignedSmall".as_ptr(),
            BinaryOperationFeedbackTypeIndex::SignedSmallInputs => c"SignedSmallInputs".as_ptr(),
            BinaryOperationFeedbackTypeIndex::AdditiveSafeInteger => c"AdditiveSafeInteger".as_ptr(),
            BinaryOperationFeedbackTypeIndex::Number => c"Number".as_ptr(),
            BinaryOperationFeedbackTypeIndex::NumberOrOddball => c"NumberOrOddball".as_ptr(),
            BinaryOperationFeedbackTypeIndex::BigInt64 => c"BigInt64".as_ptr(),
            BinaryOperationFeedbackTypeIndex::BigInt => c"BigInt".as_ptr(),
            BinaryOperationFeedbackTypeIndex::String => c"String".as_ptr(),
            BinaryOperationFeedbackTypeIndex::StringWrapper => c"StringWrapper".as_ptr(),
            BinaryOperationFeedbackTypeIndex::StringOrStringWrapper => c"StringOrStringWrapper".as_ptr(),
            BinaryOperationFeedbackTypeIndex::Any => c"Any".as_ptr(),
        }
    }

    #[inline]
    pub unsafe fn combine_type_index(
        a: BinaryOperationFeedbackTypeIndex,
        b: BinaryOperationFeedbackTypeIndex,
    ) -> BinaryOperationFeedbackTypeIndex {
        let type_a = Self::decode_type_index(a);
        let type_b = Self::decode_type_index(b);
        let combined_feedback_value = type_a as u32 | type_b as u32;
        Self::calculate_type_index(combined_feedback_value)
    }

    #[inline]
    pub unsafe fn calculate_type_index(feedback_value: u32) -> BinaryOperationFeedbackTypeIndex {
        if (BinaryOperationFeedbackType::None as u32 & feedback_value) == feedback_value {
            return BinaryOperationFeedbackTypeIndex::None;
        }
        if (BinaryOperationFeedbackType::SignedSmall as u32 & feedback_value) == feedback_value {
            return BinaryOperationFeedbackTypeIndex::SignedSmall;
        }
        if (BinaryOperationFeedbackType::SignedSmallInputs as u32 & feedback_value) == feedback_value {
            return BinaryOperationFeedbackTypeIndex::SignedSmallInputs;
        }
        if (BinaryOperationFeedbackType::AdditiveSafeInteger as u32 & feedback_value) == feedback_value {
            return BinaryOperationFeedbackTypeIndex::AdditiveSafeInteger;
        }
        if (BinaryOperationFeedbackType::Number as u32 & feedback_value) == feedback_value {
            return BinaryOperationFeedbackTypeIndex::Number;
        }
        if (BinaryOperationFeedbackType::NumberOrOddball as u32 & feedback_value) == feedback_value {
            return BinaryOperationFeedbackTypeIndex::NumberOrOddball;
        }
        if (BinaryOperationFeedbackType::BigInt64 as u32 & feedback_value) == feedback_value {
            return BinaryOperationFeedbackTypeIndex::BigInt64;
        }
        if (BinaryOperationFeedbackType::BigInt as u32 & feedback_value) == feedback_value {
            return BinaryOperationFeedbackTypeIndex::BigInt;
        }
        if (BinaryOperationFeedbackType::String as u32 & feedback_value) == feedback_value {
            return BinaryOperationFeedbackTypeIndex::String;
        }
        if (BinaryOperationFeedbackType::StringWrapper as u32 & feedback_value) == feedback_value {
            return BinaryOperationFeedbackTypeIndex::StringWrapper;
        }
        if (BinaryOperationFeedbackType::StringOrStringWrapper as u32 & feedback_value) == feedback_value {
            return BinaryOperationFeedbackTypeIndex::StringOrStringWrapper;
        }
        if (BinaryOperationFeedbackType::Any as u32 & feedback_value) == feedback_value {
            return BinaryOperationFeedbackTypeIndex::Any;
        }
        BinaryOperationFeedbackTypeIndex::Any
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareOperationFeedback {
    pub _empty: u8,
}

pub type CompareOperationFeedbackEnum = u32;
impl CompareOperationFeedback {
    pub const SIGNED_SMALL_FLAG: CompareOperationFeedbackEnum = 1 << 0;
    pub const OTHER_NUMBER_FLAG: CompareOperationFeedbackEnum = 1 << 1;
    pub const BOOLEAN_FLAG: CompareOperationFeedbackEnum = 1 << 2;
    pub const NULL_OR_UNDEFINED_FLAG: CompareOperationFeedbackEnum = 1 << 3;
    pub const INTERNALIZED_STRING_FLAG: CompareOperationFeedbackEnum = 1 << 4;
    pub const OTHER_STRING_FLAG: CompareOperationFeedbackEnum = 1 << 5;
    pub const SYMBOL_FLAG: CompareOperationFeedbackEnum = 1 << 6;
    pub const BIGINT64_FLAG: CompareOperationFeedbackEnum = 1 << 7;
    pub const OTHER_BIGINT_FLAG: CompareOperationFeedbackEnum = 1 << 8;
    pub const RECEIVER_FLAG: CompareOperationFeedbackEnum = 1 << 9;
    pub const ANY_MASK: CompareOperationFeedbackEnum = 0x3FF;
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompareOperationFeedbackType {
    None = 0,
    Boolean = 4,
    NullOrUndefined = 8,
    Oddball = 12,
    SignedSmall = 1,
    Number = 3,
    NumberOrBoolean = 7,
    NumberOrOddball = 15,
    InternalizedString,
    String = 48,
    StringOrOddball = 60,
    Receiver = 512,
    ReceiverOrNullOrUndefined = 520,
    BigInt64 = 128,
    BigInt = 384,
    Symbol = 64,
    Any = 1023,
}

/// clang-format off
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CompareOperationFeedbackTypeIndex {
    None,
    Boolean,
    NullOrUndefined,
    Oddball,
    SignedSmall,
    Number,
    NumberOrBoolean,
    NumberOrOddball,
    InternalizedString,
    String,
    StringOrOddball,
    Receiver,
    ReceiverOrNullOrUndefined,
    BigInt64,
    BigInt,
    Symbol,
    Any,
}

impl CompareOperationFeedbackTypeIndex {
    pub const FIRST_TYPE_INDEX: Self = Self::None;

    pub const LAST_TYPE_INDEX: Self = Self::Any;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareOperationFeedbackTransitionMap {
    pub map: [[u8; CompareOperationFeedback::TRANSITION_MAP_STRIDE as usize];
        CompareOperationFeedback::NUM_TYPE_INDICES as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CompareOperationFeedbackFeedbackEncodeTable {
    pub lut: [u8; (CompareOperationFeedbackType::Any as u32 + 1) as usize],
}

impl CompareOperationFeedbackTypeIndex {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::LAST_TYPE_INDEX as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl CompareOperationFeedback {
    #[inline]
    pub unsafe fn decode_type_index(index: CompareOperationFeedbackTypeIndex) -> CompareOperationFeedbackType {
        match index {
            CompareOperationFeedbackTypeIndex::None => CompareOperationFeedbackType::None,
            CompareOperationFeedbackTypeIndex::Boolean => CompareOperationFeedbackType::Boolean,
            CompareOperationFeedbackTypeIndex::NullOrUndefined => CompareOperationFeedbackType::NullOrUndefined,
            CompareOperationFeedbackTypeIndex::Oddball => CompareOperationFeedbackType::Oddball,
            CompareOperationFeedbackTypeIndex::SignedSmall => CompareOperationFeedbackType::SignedSmall,
            CompareOperationFeedbackTypeIndex::Number => CompareOperationFeedbackType::Number,
            CompareOperationFeedbackTypeIndex::NumberOrBoolean => CompareOperationFeedbackType::NumberOrBoolean,
            CompareOperationFeedbackTypeIndex::NumberOrOddball => CompareOperationFeedbackType::NumberOrOddball,
            CompareOperationFeedbackTypeIndex::InternalizedString => CompareOperationFeedbackType::InternalizedString,
            CompareOperationFeedbackTypeIndex::String => CompareOperationFeedbackType::String,
            CompareOperationFeedbackTypeIndex::StringOrOddball => CompareOperationFeedbackType::StringOrOddball,
            CompareOperationFeedbackTypeIndex::Receiver => CompareOperationFeedbackType::Receiver,
            CompareOperationFeedbackTypeIndex::ReceiverOrNullOrUndefined => {
                CompareOperationFeedbackType::ReceiverOrNullOrUndefined
            }
            CompareOperationFeedbackTypeIndex::BigInt64 => CompareOperationFeedbackType::BigInt64,
            CompareOperationFeedbackTypeIndex::BigInt => CompareOperationFeedbackType::BigInt,
            CompareOperationFeedbackTypeIndex::Symbol => CompareOperationFeedbackType::Symbol,
            CompareOperationFeedbackTypeIndex::Any => CompareOperationFeedbackType::Any,
        }
    }

    #[inline]
    pub unsafe fn type_index_to_string(index: CompareOperationFeedbackTypeIndex) -> *const i8 {
        match index {
            CompareOperationFeedbackTypeIndex::None => c"None".as_ptr(),
            CompareOperationFeedbackTypeIndex::Boolean => c"Boolean".as_ptr(),
            CompareOperationFeedbackTypeIndex::NullOrUndefined => c"NullOrUndefined".as_ptr(),
            CompareOperationFeedbackTypeIndex::Oddball => c"Oddball".as_ptr(),
            CompareOperationFeedbackTypeIndex::SignedSmall => c"SignedSmall".as_ptr(),
            CompareOperationFeedbackTypeIndex::Number => c"Number".as_ptr(),
            CompareOperationFeedbackTypeIndex::NumberOrBoolean => c"NumberOrBoolean".as_ptr(),
            CompareOperationFeedbackTypeIndex::NumberOrOddball => c"NumberOrOddball".as_ptr(),
            CompareOperationFeedbackTypeIndex::InternalizedString => c"InternalizedString".as_ptr(),
            CompareOperationFeedbackTypeIndex::String => c"String".as_ptr(),
            CompareOperationFeedbackTypeIndex::StringOrOddball => c"StringOrOddball".as_ptr(),
            CompareOperationFeedbackTypeIndex::Receiver => c"Receiver".as_ptr(),
            CompareOperationFeedbackTypeIndex::ReceiverOrNullOrUndefined => c"ReceiverOrNullOrUndefined".as_ptr(),
            CompareOperationFeedbackTypeIndex::BigInt64 => c"BigInt64".as_ptr(),
            CompareOperationFeedbackTypeIndex::BigInt => c"BigInt".as_ptr(),
            CompareOperationFeedbackTypeIndex::Symbol => c"Symbol".as_ptr(),
            CompareOperationFeedbackTypeIndex::Any => c"Any".as_ptr(),
        }
    }

    pub const NUM_TYPE_INDICES: u32 = CompareOperationFeedbackTypeIndex::LAST_TYPE_INDEX as u32 + 1;

    /// round up to 2^x for better memory access
    pub const TRANSITION_MAP_STRIDE: u32 = 32;

    #[inline]
    pub unsafe fn combine_type_index(
        a: CompareOperationFeedbackTypeIndex,
        b: CompareOperationFeedbackTypeIndex,
    ) -> CompareOperationFeedbackTypeIndex {
        let type_a = Self::decode_type_index(a);
        let type_b = Self::decode_type_index(b);
        let combined_feedback_value = type_a as u32 | type_b as u32;
        Self::calculate_type_index(combined_feedback_value)
    }

    #[inline]
    pub unsafe fn calculate_type_index(feedback_value: u32) -> CompareOperationFeedbackTypeIndex {
        if (CompareOperationFeedbackType::None as u32 & feedback_value) == feedback_value {
            return CompareOperationFeedbackTypeIndex::None;
        }
        if (CompareOperationFeedbackType::Boolean as u32 & feedback_value) == feedback_value {
            return CompareOperationFeedbackTypeIndex::Boolean;
        }
        if (CompareOperationFeedbackType::NullOrUndefined as u32 & feedback_value) == feedback_value {
            return CompareOperationFeedbackTypeIndex::NullOrUndefined;
        }
        if (CompareOperationFeedbackType::Oddball as u32 & feedback_value) == feedback_value {
            return CompareOperationFeedbackTypeIndex::Oddball;
        }
        if (CompareOperationFeedbackType::SignedSmall as u32 & feedback_value) == feedback_value {
            return CompareOperationFeedbackTypeIndex::SignedSmall;
        }
        if (CompareOperationFeedbackType::Number as u32 & feedback_value) == feedback_value {
            return CompareOperationFeedbackTypeIndex::Number;
        }
        if (CompareOperationFeedbackType::NumberOrBoolean as u32 & feedback_value) == feedback_value {
            return CompareOperationFeedbackTypeIndex::NumberOrBoolean;
        }
        if (CompareOperationFeedbackType::NumberOrOddball as u32 & feedback_value) == feedback_value {
            return CompareOperationFeedbackTypeIndex::NumberOrOddball;
        }
        if (CompareOperationFeedbackType::InternalizedString as u32 & feedback_value) == feedback_value {
            return CompareOperationFeedbackTypeIndex::InternalizedString;
        }
        if (CompareOperationFeedbackType::String as u32 & feedback_value) == feedback_value {
            return CompareOperationFeedbackTypeIndex::String;
        }
        if (CompareOperationFeedbackType::StringOrOddball as u32 & feedback_value) == feedback_value {
            return CompareOperationFeedbackTypeIndex::StringOrOddball;
        }
        if (CompareOperationFeedbackType::Receiver as u32 & feedback_value) == feedback_value {
            return CompareOperationFeedbackTypeIndex::Receiver;
        }
        if (CompareOperationFeedbackType::ReceiverOrNullOrUndefined as u32 & feedback_value) == feedback_value {
            return CompareOperationFeedbackTypeIndex::ReceiverOrNullOrUndefined;
        }
        if (CompareOperationFeedbackType::BigInt64 as u32 & feedback_value) == feedback_value {
            return CompareOperationFeedbackTypeIndex::BigInt64;
        }
        if (CompareOperationFeedbackType::BigInt as u32 & feedback_value) == feedback_value {
            return CompareOperationFeedbackTypeIndex::BigInt;
        }
        if (CompareOperationFeedbackType::Symbol as u32 & feedback_value) == feedback_value {
            return CompareOperationFeedbackTypeIndex::Symbol;
        }
        if (CompareOperationFeedbackType::Any as u32 & feedback_value) == feedback_value {
            return CompareOperationFeedbackTypeIndex::Any;
        }
        CompareOperationFeedbackTypeIndex::Any
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TypeOfFeedback {
    pub _empty: u8,
}

pub type TypeOfFeedbackResult = u32;
impl TypeOfFeedback {
    pub const NONE: TypeOfFeedbackResult = 0;
    pub const SMI: TypeOfFeedbackResult = 1;
    pub const HEAP_NUMBER: TypeOfFeedbackResult = 1 << 1;
    pub const FUNCTION: TypeOfFeedbackResult = 1 << 2;
    pub const STRING: TypeOfFeedbackResult = 1 << 3;
    pub const NUMBER: TypeOfFeedbackResult = Self::HEAP_NUMBER | Self::SMI;
    pub const ANY: TypeOfFeedbackResult = Self::SMI | Self::HEAP_NUMBER | Self::FUNCTION | Self::STRING;
}

/// Type feedback is encoded in such a way that, we can combine the feedback
/// at different points by performing an 'OR' operation. Type feedback moves
/// to a more generic type when we combine feedback.
/// kNone -> EnumCacheKeysAndIndices -> EnumCacheKeys -> kAny
/// kNone -> EnumeratorHolder -> kAny
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ForInFeedback {
    None = 0,
    EnumCacheKeysAndIndices = 1,
    EnumCacheKeys = 3,
    EnumeratorHolder = 6,
    Any = 7,
}

impl ForInFeedback {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if !matches!(number, 0..=1 | 3 | 6..=7) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

const _: () = assert!(
    (ForInFeedback::None as i32 | ForInFeedback::EnumCacheKeysAndIndices as i32)
        == ForInFeedback::EnumCacheKeysAndIndices as i32
);

const _: () = assert!(
    (ForInFeedback::EnumCacheKeysAndIndices as i32 | ForInFeedback::EnumCacheKeys as i32)
        == ForInFeedback::EnumCacheKeys as i32
);

const _: () = assert!((ForInFeedback::EnumCacheKeys as i32 | ForInFeedback::Any as i32) == ForInFeedback::Any as i32);

const _: () = assert!(
    (ForInFeedback::None as i32 | ForInFeedback::EnumeratorHolder as i32) == ForInFeedback::EnumeratorHolder as i32
);

const _: () = assert!(
    (ForInFeedback::EnumCacheKeysAndIndices as i32 | ForInFeedback::EnumeratorHolder as i32)
        == ForInFeedback::Any as i32
);

const _: () = assert!(
    (ForInFeedback::EnumCacheKeys as i32 | ForInFeedback::EnumeratorHolder as i32) == ForInFeedback::Any as i32
);

const _: () =
    assert!((ForInFeedback::EnumeratorHolder as i32 | ForInFeedback::Any as i32) == ForInFeedback::Any as i32);

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UnicodeEncoding {
    /// Different unicode encodings in a |word32|:
    /// hi 16bits -> trailing surrogate or 0, low 16bits -> lead surrogate
    UTF16,
    /// full UTF32 code unit / Unicode codepoint
    UTF32,
}

impl UnicodeEncoding {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::UTF32 as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl IterationKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Keys as i32 || number > Self::Entries as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IterationKind {
    Keys,
    Values,
    Entries,
}

#[inline]
pub unsafe fn print_iteration_kind(os: *mut ostream, kind: IterationKind) -> *mut ostream {
    match kind {
        IterationKind::Keys => print_str(os, c"IterationKind::kKeys".as_ptr()),
        IterationKind::Values => print_str(os, c"IterationKind::kValues".as_ptr()),
        IterationKind::Entries => print_str(os, c"IterationKind::kEntries".as_ptr()),
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CollectionKind {
    Map,
    Set,
}

#[inline]
pub unsafe fn print_collection_kind(os: *mut ostream, kind: CollectionKind) -> *mut ostream {
    match kind {
        CollectionKind::Map => print_str(os, c"CollectionKind::kMap".as_ptr()),
        CollectionKind::Set => print_str(os, c"CollectionKind::kSet".as_ptr()),
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IsolateExecutionModeFlag {
    /// Default execution mode.
    NoFlags = 0,
    /// Set if the Isolate is being profiled. Causes collection of extra compile
    /// info.
    IsProfiling = 1 << 0,
    /// Set if side effect checking is enabled for the Isolate.
    /// See Debug::start_side_effect_check_mode().
    CheckSideEffects = 1 << 1,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IsolateMarkingFlag {
    NoMarking = 0,
    LocalMajorMarking = 1 << 0,
    LocalMinorMarking = 1 << 1,
    SharedMarking = 1 << 2,
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn bitor(lhs: IsolateMarkingFlag, rhs: IsolateMarkingFlag) -> IsolateMarkingFlags {
    flags::bitor(IsolateMarkingFlags::from_flag_isolate_marking_flag(lhs), rhs)
}

/// Flags for the runtime function DefineKeyedOwnPropertyInLiteral.
/// - Whether the function name should be set or not.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DefineKeyedOwnPropertyInLiteralFlag {
    NoFlags = 0,
    SetFunctionName = 1 << 0,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DefineKeyedOwnPropertyFlag {
    NoFlags = 0,
    SetFunctionName = 1 << 0,
}

pub type ExternalArrayType = u32;
pub const EXTERNAL_INT8_ARRAY: ExternalArrayType = 1;
pub const EXTERNAL_UINT8_ARRAY: ExternalArrayType = 2;
pub const EXTERNAL_INT16_ARRAY: ExternalArrayType = 3;
pub const EXTERNAL_UINT16_ARRAY: ExternalArrayType = 4;
pub const EXTERNAL_INT32_ARRAY: ExternalArrayType = 5;
pub const EXTERNAL_UINT32_ARRAY: ExternalArrayType = 6;
pub const EXTERNAL_FLOAT16_ARRAY: ExternalArrayType = 7;
pub const EXTERNAL_FLOAT32_ARRAY: ExternalArrayType = 8;
pub const EXTERNAL_FLOAT64_ARRAY: ExternalArrayType = 9;
pub const EXTERNAL_UINT8_CLAMPED_ARRAY: ExternalArrayType = 10;
pub const EXTERNAL_BIGINT64_ARRAY: ExternalArrayType = 11;
pub const EXTERNAL_BIG_UINT64_ARRAY: ExternalArrayType = 12;

/// State machine:
/// S(tate)0: Pending
/// S1: EarlySparkplug
/// S2: DelayMaglev
/// S3: EarlyMaglev
/// S4: EarlyTurbofan
/// S5: Normal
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
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CachedTieringDecision {
    Pending,
    EarlySparkplug,
    DelayMaglev,
    EarlyMaglev,
    EarlyTurbofan,
    Normal,
}

impl CachedTieringDecision {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Pending as i32 || number > Self::Normal as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SpeculationMode {
    AllowSpeculation = 0,
    DisallowBoundsCheckSpeculation = 1,
    DisallowSpeculation = 3,
}

impl SpeculationMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if !matches!(number, 0..=1 | 3) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl CallFeedbackContent {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Target as i32 || number > Self::Receiver as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CallFeedbackContent {
    Target,
    Receiver,
}

#[inline]
pub unsafe fn print_speculation_mode(os: *mut ostream, speculation_mode: SpeculationMode) -> *mut ostream {
    match speculation_mode {
        SpeculationMode::AllowSpeculation => print_str(os, c"SpeculationMode::kAllowSpeculation".as_ptr()),
        SpeculationMode::DisallowBoundsCheckSpeculation => {
            print_str(os, c"SpeculationMode::kDisallowBoundsCheckSpeculation".as_ptr())
        }
        SpeculationMode::DisallowSpeculation => print_str(os, c"SpeculationMode::kDisallowSpeculation".as_ptr()),
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BlockingBehavior {
    Block,
    DontBlock,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ConcurrencyMode {
    Synchronous,
    Concurrent,
}

#[inline]
pub unsafe fn is_synchronous(mode: ConcurrencyMode) -> bool { matches!(mode, ConcurrencyMode::Synchronous) }

#[inline]
pub unsafe fn is_concurrent(mode: ConcurrencyMode) -> bool { matches!(mode, ConcurrencyMode::Concurrent) }

#[inline]
pub unsafe fn to_string_concurrency_mode(mode: ConcurrencyMode) -> *const i8 {
    match mode {
        ConcurrencyMode::Synchronous => c"ConcurrencyMode::kSynchronous".as_ptr(),
        ConcurrencyMode::Concurrent => c"ConcurrencyMode::kConcurrent".as_ptr(),
    }
}

#[cfg(feature = "v8")]
#[inline]
pub unsafe fn print_shared_flag(os: *mut ostream, shared: SharedFlag) -> *mut ostream {
    print_str(os, if *SharedFlag::to_ref(&raw const shared) { c"shared".as_ptr() } else { c"non-shared".as_ptr() })
}

#[cfg(feature = "v8")]
rt::forward!(*mut ostream as OpShl<SharedFlag>: op_shl(os: Self, shared: SharedFlag) -> Self = print_shared_flag);

/// An architecture independent representation of the sets of registers available
/// for instruction creation.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AliasingKind {
    /// Registers alias a single register of every other size (e.g. Intel).
    Overlap,
    /// Registers alias two registers of the next smaller size (e.g. ARM).
    Combine,
    /// SIMD128 Registers are independent of every other size (e.g Riscv)
    Independent,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeyedAccessLoadMode {
    InBounds = 0,
    HandleOOB = 1,
    HandleHoles = 2,
    HandleOOBAndHoles = 3,
}

impl KeyedAccessLoadMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::HandleOOBAndHoles as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[inline]
pub unsafe fn create_keyed_access_load_mode(handle_oob: bool, handle_holes: bool) -> KeyedAccessLoadMode {
    KeyedAccessLoadMode::from_raw((handle_oob as i32 | ((handle_holes as i32) << 1)) as u8)
}

#[inline]
pub unsafe fn generalize_keyed_access_load_mode(
    mode1: KeyedAccessLoadMode,
    mode2: KeyedAccessLoadMode,
) -> KeyedAccessLoadMode {
    KeyedAccessLoadMode::from_raw((mode1 as i32 | mode2 as i32) as u8)
}

#[inline]
pub unsafe fn load_mode_handles_oob(load_mode: KeyedAccessLoadMode) -> bool {
    (load_mode as i32 & KeyedAccessLoadMode::HandleOOB as i32) != 0
}

#[inline]
pub unsafe fn load_mode_handles_holes(load_mode: KeyedAccessLoadMode) -> bool {
    (load_mode as i32 & KeyedAccessLoadMode::HandleHoles as i32) != 0
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum KeyedAccessStoreMode {
    InBounds,
    GrowAndHandleCOW,
    IgnoreTypedArrayOOB,
    HandleCOW,
}

impl KeyedAccessStoreMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::HandleCOW as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[inline]
pub unsafe fn print_keyed_access_store_mode(os: *mut ostream, mode: KeyedAccessStoreMode) -> *mut ostream {
    match mode {
        KeyedAccessStoreMode::InBounds => print_str(os, c"kInBounds".as_ptr()),
        KeyedAccessStoreMode::GrowAndHandleCOW => print_str(os, c"kGrowAndHandleCOW".as_ptr()),
        KeyedAccessStoreMode::IgnoreTypedArrayOOB => print_str(os, c"kIgnoreTypedArrayOOB".as_ptr()),
        KeyedAccessStoreMode::HandleCOW => print_str(os, c"kHandleCOW".as_ptr()),
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MutableMode {
    MUTABLE,
    IMMUTABLE,
}

#[inline]
pub unsafe fn store_mode_is_in_bounds(store_mode: KeyedAccessStoreMode) -> bool {
    matches!(store_mode, KeyedAccessStoreMode::InBounds)
}

#[inline]
pub unsafe fn store_mode_handles_cow(store_mode: KeyedAccessStoreMode) -> bool {
    matches!(store_mode, KeyedAccessStoreMode::HandleCOW | KeyedAccessStoreMode::GrowAndHandleCOW)
}

#[inline]
pub unsafe fn store_mode_supports_type_array(store_mode: KeyedAccessStoreMode) -> bool {
    matches!(store_mode, KeyedAccessStoreMode::InBounds | KeyedAccessStoreMode::IgnoreTypedArrayOOB)
}

#[inline]
pub unsafe fn store_mode_ignores_type_array_oob(store_mode: KeyedAccessStoreMode) -> bool {
    matches!(store_mode, KeyedAccessStoreMode::IgnoreTypedArrayOOB)
}

#[inline]
pub unsafe fn store_mode_can_grow(store_mode: KeyedAccessStoreMode) -> bool {
    matches!(store_mode, KeyedAccessStoreMode::GrowAndHandleCOW)
}

impl IcCheckType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Element as i32 || number > Self::Property as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IcCheckType {
    Element,
    Property,
}

/// Helper stubs can be called in different ways depending on where the target
/// code is located and how the call sequence is expected to look like:
///  - code_object: Call on-heap {Code} object via {RelocInfo::CODE_TARGET}.
///  - WasmRuntimeStub: Call native {WasmCode} stub via
///    {RelocInfo::WASM_STUB_CALL}.
///  - BuiltinPointer: Call a builtin based on a builtin pointer with dynamic
///    contents. If builtins are embedded, we call directly into off-heap code
///    without going through the on-heap Code trampoline.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StubCallMode {
    CallCodeObject,
    CallWasmRuntimeStub,
    CallBuiltinPointer,
}

pub const INVALID_INFO_ID: i32 = -1;

pub const FUNCTION_LITERAL_ID_TOP_LEVEL: i32 = 0;

pub const SWISS_NAME_DICTIONARY_INITIAL_CAPACITY: u32 = 4;

pub const SMALL_ORDERED_HASH_SET_MIN_CAPACITY: i32 = 4;

pub const SMALL_ORDERED_HASH_MAP_MIN_CAPACITY: i32 = 4;

#[cfg(feature = "v8")]
pub const ADAPT: AdaptArguments = AdaptArguments { value: true, _of: PhantomData };

#[cfg(feature = "v8")]
pub const DONT_ADAPT: AdaptArguments = AdaptArguments { value: false, _of: PhantomData };

pub const kJSArgcReceiverSlots: i32 = 1;

pub const kDontAdaptArgumentsSentinel: u16 = 0;

/// Helper to get the parameter count for functions with JS linkage.
#[inline]
pub unsafe fn js_parameter_count(param_count_without_receiver: i32) -> i32 {
    param_count_without_receiver.wrapping_add(kJSArgcReceiverSlots)
}

/// A special {Parameter} index for JSCalls that represents the closure.
/// The constant is defined here for accessibility (without having to include TF
/// internals), even though it is mostly relevant to Turbofan.
pub const JS_CALL_CLOSURE_PARAMETER_INDEX: i32 = -1;

pub const MIN_PARAMETER_INDEX: i32 = JS_CALL_CLOSURE_PARAMETER_INDEX;

/// Opaque data type for identifying stack frames. Used extensively
/// by the debugger.
/// ID_MIN_VALUE and ID_MAX_VALUE are specified to ensure that enumeration type
/// has correct value range (see Issue 830 for more details).
pub type StackFrameId = i32;
pub const ID_MIN_VALUE: StackFrameId = MIN_INT;
pub const ID_MAX_VALUE: StackFrameId = MAX_INT;
pub const NO_ID: StackFrameId = 0;

impl ExceptionStatus {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Success as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExceptionStatus {
    Exception = 0,
    Success = 1,
}

#[inline(always)]
pub unsafe fn not(status: ExceptionStatus) -> bool { matches!(status, ExceptionStatus::Exception) }

impl VariableAllocationInfo {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::NONE as i32 || number > Self::UNUSED as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VariableAllocationInfo {
    NONE,
    STACK,
    CONTEXT,
    UNUSED,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PtrComprCageBase {
    pub address: usize,
}

impl PtrComprCageBase {
    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { address } }

    #[inline]
    pub unsafe fn address(self) -> usize { self.address }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.address == other.address }
}

rt::forward!(PtrComprCageBase as Eq<PtrComprCageBase>: eq(this: Self, other: Self) -> bool = Self::eq);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct int31_t {
    pub value: i32,
}

impl int31_t {
    #[inline]
    pub unsafe fn new(value: i32) -> Self {
        // NOLINT(runtime/explicit)
        rt::dcheck!(((value & i32::MIN) != 0) == ((value & 0x40000000) != 0));
        Self { value }
    }

    #[inline]
    pub unsafe fn to_i32(self) -> i32 { self.value }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PropertiesEnumerationMode {
    /// String and then Symbol properties according to the spec
    /// https://tc39.es/ecma262/#sec-object.assign
    EnumerationOrder,
    /// Order of property addition
    PropertyAdditionOrder,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StringTransitionStrategy {
    /// The string must be transitioned to a new representation by first copying.
    Copy,
    /// The string can be transitioned in-place by changing its map.
    InPlace,
    /// The string is already transitioned to the desired representation.
    AlreadyTransitioned,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmCodePointer {
    pub value: u32,
}

impl WasmCodePointer {
    pub const WASM_CODE_POINTER_TABLE_ENTRY_SIZE: u32 = (SYSTEM_POINTER_SIZE + UINT64_SIZE) as u32;

    pub const INDEX_SPACE_SIZE: u32 =
        (WASM_CODE_POINTER_TABLE_RESERVATION_SIZE / Self::WASM_CODE_POINTER_TABLE_ENTRY_SIZE as usize) as u32;

    #[inline]
    pub unsafe fn new() -> Self { Self { value: u32::MAX } }

    #[inline]
    pub unsafe fn with_value(value: u32) -> Self {
        // Most `WasmCodePointer`s are stored in trusted space (in
        // `WasmInternalFunction` and `WasmDispatchTable`). A few rare pointers are
        // stored in untrusted space, like feedback data. We need to be careful
        // there to either validate the pointer before use or otherwise making sure
        // that a manipulated code pointer does not cause a sandbox escape.
        // This DCHECK does not protect against anything but catches such cases
        // earlier.
        // Calls via WasmCodePointer to already mask the value to avoid OOB reads.
        rt::dcheck!(value == u32::MAX || value < Self::INDEX_SPACE_SIZE);
        Self { value }
    }

    #[inline]
    pub unsafe fn value(self) -> u32 { self.value }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.value == other.value }

    #[inline]
    pub unsafe fn ne(self, other: Self) -> bool { self.value != other.value }
}

rt::forward!(WasmCodePointer as New: new() -> Self = Self::new);
rt::forward!(WasmCodePointer as Eq<WasmCodePointer>: eq(this: Self, other: Self) -> bool = Self::eq);
#[cfg(feature = "v8")]
rt::forward!(MixingHashState as AbslHashValue<WasmCodePointer>: absl_hash_value(h: Self, code_pointer: WasmCodePointer) -> Self = absl_hash_value);

pub const INVALID_WASM_SIGNATURE_HASH: usize = !0;

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CallJumpMode {
    Call,
    TailCall,
}

pub const PREALLOCATED_NUMBER_STRING_TABLE_SIZE: u32 = 100;

impl PrimitiveType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Boolean as i32 || number > Self::Symbol as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PrimitiveType {
    Boolean,
    Number,
    String,
    Symbol,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SilenceNanMode {
    SilenceUndefined,
    PreserveUndefined,
}

#[inline]
pub unsafe fn print_silence_nan_mode(os: *mut ostream, mode: SilenceNanMode) -> *mut ostream {
    match mode {
        SilenceNanMode::SilenceUndefined => print_str(os, c"SilenceUndefined".as_ptr()),
        SilenceNanMode::PreserveUndefined => print_str(os, c"PreserveUndefined".as_ptr()),
    }
}

rt::forward!(*mut ostream as OpShl<SilenceNanMode>: op_shl(os: Self, mode: SilenceNanMode) -> Self = print_silence_nan_mode);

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

pub const ACQUIRE_LOAD: AcquireLoadTag = AcquireLoadTag { _empty: 0 };

pub const RELAXED_LOAD: RelaxedLoadTag = RelaxedLoadTag { _empty: 0 };

pub const RELEASE_STORE: ReleaseStoreTag = ReleaseStoreTag { _empty: 0 };

pub const RELAXED_STORE: RelaxedStoreTag = RelaxedStoreTag { _empty: 0 };

pub const ADD_STRING_CONSTANT_INTERNALIZE_CACHE_SLOT_OFFSET: i32 = 1;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AddStringConstantAndInternalizeVariant {
    LhsIsStringConstant = 0,
    RhsIsStringConstant = 1,
}

impl AddStringConstantAndInternalizeVariant {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::RhsIsStringConstant as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}
