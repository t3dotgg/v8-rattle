// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-internal.h

use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__tree::__Cr___tree_node_c55ed;
#[cfg(feature = "v8")]
use crate::include::v8_container::Array;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::{Local, LocalUnchecked};
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::PersistentBase;
#[cfg(feature = "v8")]
use crate::src::handles::handles::{DirectHandle, DirectHandleUnchecked};
#[cfg(feature = "v8")]
use crate::src::heap::heap::{Heap, StrongRootAllocator_usize};
#[cfg(feature = "v8")]
use crate::src::objects::feedback_vector::FeedbackVector;
#[cfg(feature = "v8")]
use crate::src::objects::heap_number::HeapNumber;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::HeapObject;
#[cfg(feature = "v8")]
use crate::src::objects::js_generator::JSGeneratorObject;
#[cfg(feature = "v8")]
use crate::src::objects::js_objects::{JSMessageObject, JSReceiver};
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
use crate::src::objects::source_text_module::SourceTextModule;
#[cfg(feature = "v8")]
use crate::src::objects::string::String_;
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::objects::union::JSAny;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::WasmModuleObject;

pub const kNullAddress: usize = 0;

pub static kNullAddress_: rt::Const<usize> = rt::Const::new(kNullAddress);

pub const KB: i32 = 1024;

pub const MB: i32 = KB * 1024;

pub const GB: i32 = MB * 1024;

/// *
/// Configuration of tagging scheme.
pub const kApiSystemPointerSize: i32 = size_of::<*mut rt::c_void>() as i32;

pub const kApiInt32Size: i32 = size_of::<i32>() as i32;

pub const kApiSizetSize: i32 = size_of::<usize>() as i32;

/// Tag information for HeapObject.
pub const kHeapObjectTag: i32 = 1;

pub const kWeakHeapObjectTag: i32 = 3;

pub const kHeapObjectTagSize: i32 = 2;

pub const kHeapObjectTagMask: isize = ((1i32 << kHeapObjectTagSize) - 1) as isize;

pub const kHeapObjectReferenceTagMask: isize = (1i32 << (kHeapObjectTagSize - 1)) as isize;

/// Tag information for Smi.
pub const kSmiTag: i32 = 0;

pub const kSmiTagSize: i32 = 1;

pub const kSmiTagMask: isize = ((1i32 << kSmiTagSize) - 1) as isize;

pub const kIntptrAllBitsSet: isize = -1;

pub const kUintptrAllBitsSet: usize = kIntptrAllBitsSet as usize;

/// Smi constants for systems where tagged pointer is a 32-bit value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PlatformSmiTagging {
    pub _empty: u8,
}

pub type PlatformSmiTagging_Enum = u32;
impl PlatformSmiTagging {
    pub const kSmiShiftSize: PlatformSmiTagging_Enum = 0;
    pub const kSmiValueSize: PlatformSmiTagging_Enum = 31;

    pub const kSmiMinValue: isize = (kUintptrAllBitsSet << (Self::kSmiValueSize as i32 - 1)) as isize;

    pub const kSmiMaxValue: isize = -(Self::kSmiMinValue + 1);

    #[inline(always)]
    pub unsafe fn SmiToInt(value: usize) -> i32 {
        let shift_bits = kSmiTagSize + Self::kSmiShiftSize as i32;
        // Truncate and shift down (requires >> to be sign extending).
        value as i32 >> shift_bits
    }

    /// Same as the `intptr_t` version but works with int64_t on 32-bit builds
    /// without slowing down anything else.
    #[inline(always)]
    pub unsafe fn IsValidSmi(value: isize) -> bool {
        (value as usize).wrapping_sub(Self::kSmiMinValue as usize)
            <= (Self::kSmiMaxValue as usize).wrapping_sub(Self::kSmiMinValue as usize)
    }
}

/// See v8:7703 or src/common/ptr-compr-inl.h for details about pointer
/// compression.
pub const kPtrComprCageReservationSize: usize = 1 << 32;

pub const kPtrComprCageBaseAlignment: usize = 1 << 32;

pub const kApiTaggedSize: i32 = kApiInt32Size;

#[inline]
pub unsafe fn PointerCompressionIsEnabled() -> bool { kApiTaggedSize != kApiSystemPointerSize }

/// TODO(ishell): Consinder adding kSmiShiftBits = kSmiShiftSize + kSmiTagSize
/// since it's used much more often than the inividual constants.
pub const kSmiShiftSize: i32 = PlatformSmiTagging::kSmiShiftSize as i32;

pub const kSmiValueSize: i32 = PlatformSmiTagging::kSmiValueSize as i32;

pub const kSmiMinValue: i32 = PlatformSmiTagging::kSmiMinValue as i32;

pub const kSmiMaxValue: i32 = PlatformSmiTagging::kSmiMaxValue as i32;

#[inline]
pub unsafe fn SmiValuesAre31Bits() -> bool { kSmiValueSize == 31 }

#[inline]
pub unsafe fn SmiValuesAre32Bits() -> bool { kSmiValueSize == 32 }

#[inline]
pub unsafe fn Is64() -> bool { kApiSystemPointerSize as usize == size_of::<isize>() }

#[inline(always)]
pub unsafe fn IntToSmi(value: i32) -> usize { ((value as usize) << (kSmiTagSize + kSmiShiftSize)) | kSmiTag as usize }

/// Everywhere else use a 1TB sandbox.
/// 1 TB
pub const kSandboxSizeLog2: usize = 40;

pub const kSandboxSize: usize = (1u64 << kSandboxSizeLog2) as usize;

/// Required alignment of the sandbox. For simplicity, we require the
/// size of the guard regions to be a multiple of this, so that this specifies
/// the alignment of the sandbox including and excluding surrounding guard
/// regions. The alignment requirement is due to the pointer compression cage
/// being located at the start of the sandbox.
pub const kSandboxAlignment: usize = kPtrComprCageBaseAlignment;

/// Sandboxed pointers are stored inside the heap as offset from the sandbox
/// base shifted to the left. This way, it is guaranteed that the offset is
/// smaller than the sandbox size after shifting it to the right again. This
/// constant specifies the shift amount.
pub const kSandboxedPointerShift: usize = 64 - kSandboxSizeLog2;

/// On OSes where reserving virtual memory is too expensive to reserve the
/// entire address space backing the sandbox, notably Windows pre 8.1, we create
/// a partially reserved sandbox that doesn't actually reserve most of the
/// memory, and so doesn't have the desired security properties as unrelated
/// memory allocations could end up inside of it, but which still ensures that
/// objects that should be located inside the sandbox are allocated within
/// kSandboxSize bytes from the start of the sandbox. The minimum size of the
/// region that is actually reserved for such a sandbox is specified by this
/// constant and should be big enough to contain the pointer compression cage as
/// well as the ArrayBuffer partition.
pub const kSandboxMinimumReservationSize: usize = (8 * GB as u64) as usize;

const _: () = assert!(
    kSandboxMinimumReservationSize > kPtrComprCageReservationSize,
    "The minimum reservation size for a sandbox must be larger than the pointer compression cage contained within it."
);

/// The maximum buffer size allowed inside the sandbox. This is mostly dependent
/// on the size of the guard regions around the sandbox: an attacker must not be
/// able to construct a buffer that appears larger than the guard regions and
/// thereby "reach out of" the sandbox.
pub const kMaxSafeBufferSizeForSandbox: usize = (32 * GB as u64 - 1) as usize;

pub const kBoundedSizeShift: usize = 29;

const _: () = assert!(
    1 << (64 - kBoundedSizeShift) == (kMaxSafeBufferSizeForSandbox + 1) as u64,
    "The maximum size of a BoundedSize must be synchronized with the kMaxSafeBufferSizeForSandbox"
);

pub const kBoundedSizeMask: usize = ((1u64 << (64 - kBoundedSizeShift)) - 1) as usize;

/// Size of the guard regions surrounding the sandbox. This assumes a worst-case
/// scenario of a 32-bit unsigned index used to access an array of 64-bit values
/// with an additional 32GB (bounded size) offset. In particular, accesses to
/// TypedArrays are effectively computed as
/// `entry_pointer = array->base + array->offset + index * array->element_size`.
/// See also https://crbug.com/40070746 for more details.
pub const kSandboxGuardRegionSize: usize = (32 * GB as u64 + (kMaxSafeBufferSizeForSandbox + 1) as u64) as usize;

const _: () = assert!(
    kSandboxGuardRegionSize % kSandboxAlignment == 0,
    "The size of the guard regions around the sandbox must be a multiple of its required alignment."
);

const _: () = assert!(
    kMaxSafeBufferSizeForSandbox <= kSandboxGuardRegionSize,
    "The maximum allowed buffer size must not be larger than the sandbox's guard regions"
);

/// Worst-case, we need 8 (max element size) * 32GB (max ArrayBuffer size) +
/// 32GB (additional bounded size offset for TypedArray access).
pub const kAdditionalTrailingGuardRegionSize: usize = (288 * GB as u64 - kSandboxGuardRegionSize as u64) as usize;

pub const kRequiresTypedArrayAccessMasks: bool = kAdditionalTrailingGuardRegionSize == 0;

pub const kExternalPointerTableReservationSize: usize = (512 * MB) as usize;

pub const kExternalPointerIndexShift: u32 = 6;

/// The byte size of an entry in an external pointer table.
pub const kExternalPointerTableEntrySize: i32 = 8;

pub const kExternalPointerTableEntrySizeLog2: i32 = 3;

/// The maximum number of entries in an external pointer table.
pub const kMaxExternalPointers: usize = kExternalPointerTableReservationSize / kExternalPointerTableEntrySize as usize;

const _: () = assert!(
    (1i32 << (32 - kExternalPointerIndexShift)) as usize == kMaxExternalPointers,
    "kExternalPointerTableReservationSize and kExternalPointerIndexShift don't match"
);

pub const kExternalPointerMarkBit: usize = 1 << 56;

pub const kExternalPointerTagShift: usize = 57;

pub const kExternalPointerTagMask: usize = 0xfe00000000000000;

pub const kExternalPointerPayloadMask: usize = 0x00ffffffffffffff;

pub const kExternalPointerShiftedTagMask: usize = kExternalPointerTagMask >> kExternalPointerTagShift;

const _: () = assert!(kExternalPointerShiftedTagMask << kExternalPointerTagShift == kExternalPointerTagMask);

pub const kNullExternalPointer: u32 = 0;

pub static kNullExternalPointer_: rt::Const<u32> = rt::Const::new(kNullExternalPointer);

pub const kNullExternalPointerHandle: u32 = 0;

pub const kNullCppHeapPointer: u32 = 0;

pub static kNullCppHeapPointer_: rt::Const<u32> = rt::Const::new(kNullCppHeapPointer);

pub const kNullCppHeapPointerHandle: u32 = 0;

pub const kCppHeapPointerMarkBit: usize = 1;

pub const kCppHeapPointerTagShift: usize = 1;

pub const kCppHeapPointerPayloadShift: usize = 16;

pub const kCppHeapPointerTagMask: usize =
    (((1u64 << (kCppHeapPointerPayloadShift - kCppHeapPointerTagShift)) - 1) << kCppHeapPointerTagShift) as usize;

/// CppHeapPointers use a dedicated pointer table. These constants control the
/// size and layout of the table. See the corresponding constants for the
/// external pointer table for further details.
pub const kCppHeapPointerTableReservationSize: usize = kExternalPointerTableReservationSize;

pub const kCppHeapPointerIndexShift: u32 = kExternalPointerIndexShift;

pub const kCppHeapPointerTableEntrySize: i32 = 8;

pub const kMaxCppHeapPointers: usize = kCppHeapPointerTableReservationSize / kCppHeapPointerTableEntrySize as usize;

const _: () = assert!(
    (1i32 << (32 - kCppHeapPointerIndexShift)) as usize == kMaxCppHeapPointers,
    "kCppHeapPointerTableReservationSize and kCppHeapPointerIndexShift don't match"
);

// The number of tags reserved for embedder data stored in internal fields. The
// value is picked arbitrarily, and is slightly larger than the number of tags
// currently used in Chrome.

// The number of tags reserved for pointers stored in v8::External. The value is
// picked arbitrarily, and is slightly larger than the number of tags currently
// used in Chrome.

/// Generic tag range struct to represent ranges of type tags.
///
/// When referencing external objects via pointer tables, type tags are
/// frequently necessary to guarantee type safety for the external objects. When
/// support for subtyping is necessary, range-based type checks are used in
/// which all subtypes of a given supertype use contiguous tags. This struct can
/// then be used to represent such a type range.
///
/// As an example, consider the following type hierarchy:
///
///   A
///   +-- B
///   |   +-- C
///   |   +-- D
/// .  |
///   +-- E
///
///   F
///
/// A potential type id assignment for range-based type checks is
/// {A: 0, B: 1, C: 2, D: 3, E: 4, F: 5}. With that, the type check for type A
/// would check for the range [A, E], while the check for B would check range
/// [B, D], and for F it would simply check [F, F].
///
/// In addition, there is an option for performance tweaks: if the size of the
/// type range corresponding to a supertype is a power of two and starts at a
/// power of two (e.g. [0x100, 0x13f]), then the compiler can often optimize
/// the type check to use even fewer instructions (essentially replace a AND +
/// SUB with a single AND).
///
/// Tag ranges can also to a limited degree be used for union types. For
/// example, with the type graph as above, it would be possible to specify a
/// Union(D, E, F) as the tag range [D, F]. However, this only works as long as
/// the (otherwise independent) types that form the union have adjacent tags.
///
///
/// There are broadly speaking two options for performing the type check when
/// given the expected type range and the actual tag of the entry.
///
/// The first option is to simply have the equivalent of
///
///     CHECK(expected_tag_range.Contains(actual_tag))
///
/// This is nice and simple, and friendly to both the branch-predictor and the
/// user/developer as it produces clear error messages. However, this approach
/// may result in quite a bit of code being generated, for example for calling
/// RuntimeAbort from generated code or similar.
///
/// The second option is to generate code such as
///
///     if (!expected_tag_range.Contains(actual_tag)) return nullptr;
///
/// With this, we are also guaranteed to crash safely when the returned pointer
/// is used, but this may result in significantly less code being generated, for
/// example because the compiler can implement this with a single conditional
/// select in combination with the zero register (e.g. on Arm).
///
/// The choice of which approach to use therefore depends on the use case, the
/// performance and code size constraints, and the importance of debuggability.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TagRange {
    /// Internally we represent tag ranges as closed ranges [first, last].
    pub first: u16,
    pub last: u16,
}

impl TagRange {
    /// Construct the inclusive tag range [first, last].
    #[inline]
    pub unsafe fn new_T(first: u16, last: u16) -> Self { Self { first, last } }

    /// Construct a tag range consisting of a single tag.
    ///
    /// A single tag is always implicitly convertible to a tag range. This greatly
    /// increases readability as most of the time, the exact tag of a field is
    /// known and so no tag range needs to explicitly be created for it.
    #[inline]
    pub unsafe fn new(tag: u16) -> Self { Self { first: tag, last: tag } }

    /// A tag range is considered empty if it only contains the null tag.
    #[inline]
    pub unsafe fn IsEmpty(self) -> bool { self.first == 0 && self.last == 0 }

    #[inline]
    pub unsafe fn Size(self) -> usize {
        if self.IsEmpty() { 0 } else { (self.last as i32 - self.first as i32 + 1) as usize }
    }

    #[inline]
    pub unsafe fn internal_Contains_T_const_a3e8b(self, tag: u16) -> bool {
        // Need to perform the math with uint32_t. Otherwise, the uint16_ts would
        // be promoted to (signed) int, allowing the compiler to (wrongly) assume
        // that an underflow cannot happen as that would be undefined behavior.
        (tag as u32).wrapping_sub(self.first as u32) <= (self.last as u32).wrapping_sub(self.first as u32)
    }

    #[inline]
    pub unsafe fn internal_Contains_T_const_78c23(self, tag_range: Self) -> bool {
        tag_range.first >= self.first && tag_range.last <= self.last
    }

    #[inline]
    pub unsafe fn op_eq(self, other: Self) -> bool { self.first == other.first && self.last == other.last }

    #[inline]
    pub unsafe fn hash_value(self) -> usize { ((self.first as usize) << 16) | self.last as usize }
}

pub type ManagedTypeId = u32;
pub mod managed_type_id {
    pub const kBackingStore: u32 = 0;
    pub const kTestDeleteCounter: u32 = 1;
    pub const kTestDeleteNative: u32 = 2;
    pub const kWasmStreaming: u32 = 3;
    pub const kWasmFuncData: u32 = 4;
    pub const kWasmManagedData: u32 = 5;
    pub const kWasmNativeModule: u32 = 6;
    pub const kIcuBreakIteratorWithText: u32 = 7;
    pub const kTemporalDuration: u32 = 8;
    pub const kTemporalInstant: u32 = 9;
    pub const kTemporalPlainDate: u32 = 10;
    pub const kTemporalPlainTime: u32 = 11;
    pub const kTemporalPlainDateTime: u32 = 12;
    pub const kTemporalPlainYearMonth: u32 = 13;
    pub const kTemporalPlainMonthDay: u32 = 14;
    pub const kTemporalZonedDateTime: u32 = 15;
    pub const kDisplayNamesInternal: u32 = 16;
    pub const kPluralRulesInternal: u32 = 17;
    pub const kD8Worker: u32 = 18;
    pub const kD8ModuleEmbedderData: u32 = 19;
    pub const kD8AsyncHooksWrap: u32 = 20;
    pub const kCodeCacheForTesting: u32 = 21;
}

///
/// External Pointers.
///
/// When pointer compression is enabled, external pointers are stored in an
/// external pointer table and are referenced from HeapObjects through an index
/// (a "handle"). When stored in the table, the pointers are tagged with per-type
/// tags to prevent type confusion attacks between different external objects.
///
/// When loading an external pointer, a range of allowed tags can be specified.
/// This way, type hierarchies can be supported. The main requirement for that
/// is that all (transitive) child classes of a given parent class have type ids
/// in the same range, and that there are no unrelated types in that range. For
/// more details about how to assign type tags to types, see the TagRange class.
///
/// The external pointer sandboxing mechanism ensures that every access to an
/// external pointer field will result in a valid pointer of the expected type
/// even in the presence of an attacker able to corrupt memory inside the
/// sandbox. However, if any data related to the external object is stored
/// inside the sandbox it may still be corrupted and so must be validated before
/// use or moved into the external object. Further, an attacker will always be
/// able to substitute different external pointers of the same type for each
/// other. Therefore, code using external pointers must be written in a
/// "substitution-safe" way, i.e. it must always be possible to substitute
/// external pointers of the same type without causing memory corruption outside
/// of the sandbox. Generally this is achieved by referencing any group of
/// related external objects through a single external pointer.
///
/// Currently we use bit 62 for the marking bit which should always be unused as
/// it's part of the non-canonical address range. When Arm's top-byte ignore
/// (TBI) is enabled, this bit will be part of the ignored byte, and we assume
/// that the Embedder is not using this byte (really only this one bit) for any
/// other purpose. This bit also does not collide with the memory tagging
/// extension (MTE) which would use bits [56, 60).
///
/// The tag is limited to 7 bits since it needs to fit together with a marking
/// bit into the unused parts of a 57-bit pointer to support LA57 on x64.
pub type ExternalPointerTag = u16;
pub const kFirstExternalPointerTag: ExternalPointerTag = 0;
pub const kExternalPointerNullTag: ExternalPointerTag = 0;
// When adding new tags, please ensure that the code using these tags is
// "substitution-safe", i.e. still operate safely if external pointers of the
// same type are swapped by an attacker. See comment above for more details.

/// Shared external pointers are owned by the shared Isolate and stored in the
/// shared external pointer table associated with that Isolate, where they can
/// be accessed from multiple threads at the same time. The objects referenced
/// in this way must therefore always be thread-safe.
pub const kFirstSharedExternalPointerTag: ExternalPointerTag = 1;
pub const kExternalStringResourceDataTag: ExternalPointerTag = kFirstSharedExternalPointerTag;
pub const kLastSharedExternalPointerTag: ExternalPointerTag = kExternalStringResourceDataTag;
/// External pointers using these tags are kept in a per-Isolate external
/// pointer table and can only be accessed when this Isolate is active.
pub const kNativeContextMicrotaskQueueTag: ExternalPointerTag = kLastSharedExternalPointerTag + 1;
/// Placeholders for embedder data.
pub const kFirstEmbedderDataTag: ExternalPointerTag = kNativeContextMicrotaskQueueTag + 1;
pub const kLastEmbedderDataTag: ExternalPointerTag = kFirstEmbedderDataTag.wrapping_add(15).wrapping_sub(1);
/// Placeholders for pointers store in v8::External.
pub const kFirstExternalTypeTag: ExternalPointerTag = kLastEmbedderDataTag + 1;
pub const kLastExternalTypeTag: ExternalPointerTag = kFirstExternalTypeTag.wrapping_add(40).wrapping_sub(1);
/// This tag is used when a fast-api callback as a parameter of type
/// `kPointer`. The V8 fast API is only able to use this generic tag, and is
/// therefore not supposed to be used in Chrome.
pub const kFastApiExternalTypeTag: ExternalPointerTag = kLastExternalTypeTag;
pub const kFirstMaybeReadOnlyExternalPointerTag: ExternalPointerTag = kFastApiExternalTypeTag + 1;
pub const kFunctionTemplateInfoCallbackTag: ExternalPointerTag = kFirstMaybeReadOnlyExternalPointerTag;
pub const kAccessorInfoGetterTag: ExternalPointerTag = kFunctionTemplateInfoCallbackTag + 1;
pub const kAccessorInfoSetterTag: ExternalPointerTag = kAccessorInfoGetterTag + 1;
/// InterceptorInfo external pointers.
pub const kFirstInterceptorInfoExternalPointerTag: ExternalPointerTag = kAccessorInfoSetterTag + 1;
pub const kApiNamedPropertyQueryCallbackTag: ExternalPointerTag = kFirstInterceptorInfoExternalPointerTag;
pub const kApiNamedPropertyGetterCallbackTag: ExternalPointerTag = kApiNamedPropertyQueryCallbackTag + 1;
pub const kApiNamedPropertySetterCallbackTag: ExternalPointerTag = kApiNamedPropertyGetterCallbackTag + 1;
pub const kApiNamedPropertyDescriptorCallbackTag: ExternalPointerTag = kApiNamedPropertySetterCallbackTag + 1;
pub const kApiNamedPropertyDefinerCallbackTag: ExternalPointerTag = kApiNamedPropertyDescriptorCallbackTag + 1;
pub const kApiNamedPropertyDeleterCallbackTag: ExternalPointerTag = kApiNamedPropertyDefinerCallbackTag + 1;
pub const kApiNamedPropertyEnumeratorCallbackTag: ExternalPointerTag = kApiNamedPropertyDeleterCallbackTag + 1;
pub const kApiIndexedPropertyQueryCallbackTag: ExternalPointerTag = kApiNamedPropertyEnumeratorCallbackTag + 1;
pub const kApiIndexedPropertyGetterCallbackTag: ExternalPointerTag = kApiIndexedPropertyQueryCallbackTag + 1;
pub const kApiIndexedPropertySetterCallbackTag: ExternalPointerTag = kApiIndexedPropertyGetterCallbackTag + 1;
pub const kApiIndexedPropertyDescriptorCallbackTag: ExternalPointerTag = kApiIndexedPropertySetterCallbackTag + 1;
pub const kApiIndexedPropertyDefinerCallbackTag: ExternalPointerTag = kApiIndexedPropertyDescriptorCallbackTag + 1;
pub const kApiIndexedPropertyDeleterCallbackTag: ExternalPointerTag = kApiIndexedPropertyDefinerCallbackTag + 1;
pub const kApiIndexedPropertyEnumeratorCallbackTag: ExternalPointerTag = kApiIndexedPropertyDeleterCallbackTag + 1;
pub const kApiIndexedPropertyIndexOfCallbackTag: ExternalPointerTag = kApiIndexedPropertyEnumeratorCallbackTag + 1;
pub const kApiIndexedPropertyIterableToListCallbackTag: ExternalPointerTag = kApiIndexedPropertyIndexOfCallbackTag + 1;
pub const kLastInterceptorInfoExternalPointerTag: ExternalPointerTag = kApiIndexedPropertyIterableToListCallbackTag;
pub const kLastMaybeReadOnlyExternalPointerTag: ExternalPointerTag = kLastInterceptorInfoExternalPointerTag;
pub const kGenericForeignTag: ExternalPointerTag = kLastMaybeReadOnlyExternalPointerTag + 1;
pub const kApiAccessCheckCallbackTag: ExternalPointerTag = kGenericForeignTag + 1;
pub const kApiAbortScriptExecutionCallbackTag: ExternalPointerTag = kApiAccessCheckCallbackTag + 1;
pub const kApiTemporalHostSystemUTCEpochNanosecondsCallbackTag: ExternalPointerTag =
    kApiAbortScriptExecutionCallbackTag + 1;
pub const kCFunctionTag: ExternalPointerTag = kApiTemporalHostSystemUTCEpochNanosecondsCallbackTag + 1;
pub const kSyntheticModuleTag: ExternalPointerTag = kCFunctionTag + 1;
pub const kMicrotaskCallbackTag: ExternalPointerTag = kSyntheticModuleTag + 1;
pub const kMicrotaskCallbackDataTag: ExternalPointerTag = kMicrotaskCallbackTag + 1;
pub const kMessageListenerTag: ExternalPointerTag = kMicrotaskCallbackDataTag + 1;
pub const kWaiterQueueForeignTag: ExternalPointerTag = kMessageListenerTag + 1;
pub const kWasmFutexManagedObjectWaitListTag: ExternalPointerTag = kWaiterQueueForeignTag + 1;
pub const kIcuBreakIteratorTag: ExternalPointerTag = kWasmFutexManagedObjectWaitListTag + 1;
pub const kIcuListFormatterTag: ExternalPointerTag = kIcuBreakIteratorTag + 1;
pub const kIcuLocaleTag: ExternalPointerTag = kIcuListFormatterTag + 1;
pub const kIcuSimpleDateFormatTag: ExternalPointerTag = kIcuLocaleTag + 1;
pub const kIcuDateIntervalFormatTag: ExternalPointerTag = kIcuSimpleDateFormatTag + 1;
pub const kIcuRelativeDateTimeFormatterTag: ExternalPointerTag = kIcuDateIntervalFormatTag + 1;
pub const kIcuLocalizedNumberFormatterTag: ExternalPointerTag = kIcuRelativeDateTimeFormatterTag + 1;
pub const kIcuCollatorTag: ExternalPointerTag = kIcuLocalizedNumberFormatterTag + 1;
/// External resources whose lifetime is tied to their entry in the
/// external pointer table but which are not referenced via a Managed
pub const kWasmStackMemoryTag: ExternalPointerTag = kIcuCollatorTag + 1;
pub const kArrayBufferExtensionTag: ExternalPointerTag = kWasmStackMemoryTag + 1;
pub const kLastManagedResourceTag: ExternalPointerTag = kArrayBufferExtensionTag;
pub const kExternalPointerZappedEntryTag: ExternalPointerTag = 0x7d;
pub const kExternalPointerEvacuationEntryTag: ExternalPointerTag = 0x7e;
pub const kExternalPointerFreeEntryTag: ExternalPointerTag = 0x7f;
/// The tags are limited to 7 bits, so the last tag is 0x7f.
pub const kLastExternalPointerTag: ExternalPointerTag = 0x7f;

// All tags must fit into the 7 tag bits of an external pointer table entry.
const _: () = assert!(kLastExternalPointerTag as i32 <= 0x7f);

#[inline]
pub unsafe fn ToString(tag: ExternalPointerTag) -> *const i8 {
    match tag {
        kGenericForeignTag => c"GenericForeignTag".as_ptr(),
        kApiAccessCheckCallbackTag => c"ApiAccessCheckCallbackTag".as_ptr(),
        kApiAbortScriptExecutionCallbackTag => c"ApiAbortScriptExecutionCallbackTag".as_ptr(),
        kApiTemporalHostSystemUTCEpochNanosecondsCallbackTag => {
            c"ApiTemporalHostSystemUTCEpochNanosecondsCallbackTag".as_ptr()
        }
        kCFunctionTag => c"CFunctionTag".as_ptr(),
        kSyntheticModuleTag => c"SyntheticModuleTag".as_ptr(),
        kMicrotaskCallbackTag => c"MicrotaskCallbackTag".as_ptr(),
        kMicrotaskCallbackDataTag => c"MicrotaskCallbackDataTag".as_ptr(),
        kMessageListenerTag => c"MessageListenerTag".as_ptr(),
        kWaiterQueueForeignTag => c"WaiterQueueForeignTag".as_ptr(),
        kWasmFutexManagedObjectWaitListTag => c"WasmFutexManagedObjectWaitListTag".as_ptr(),
        kIcuBreakIteratorTag => c"IcuBreakIteratorTag".as_ptr(),
        kIcuListFormatterTag => c"IcuListFormatterTag".as_ptr(),
        kIcuLocaleTag => c"IcuLocaleTag".as_ptr(),
        kIcuSimpleDateFormatTag => c"IcuSimpleDateFormatTag".as_ptr(),
        kIcuDateIntervalFormatTag => c"IcuDateIntervalFormatTag".as_ptr(),
        kIcuRelativeDateTimeFormatterTag => c"IcuRelativeDateTimeFormatterTag".as_ptr(),
        kIcuLocalizedNumberFormatterTag => c"IcuLocalizedNumberFormatterTag".as_ptr(),
        kIcuCollatorTag => c"IcuCollatorTag".as_ptr(),
        _ => c"Unknown tag".as_ptr(),
    }
}

#[cfg(feature = "v8")]
pub const kAnyExternalPointerTagRange: TagRange =
    TagRange { first: kFirstExternalPointerTag, last: kLastExternalPointerTag };

pub const kFirstForeignExternalPointerTag: ExternalPointerTag = kGenericForeignTag;

pub const kLastForeignExternalPointerTag: ExternalPointerTag = kIcuCollatorTag;

#[cfg(feature = "v8")]
pub const kAnyForeignExternalPointerTagRange: TagRange =
    TagRange { first: kFirstForeignExternalPointerTag, last: kLastForeignExternalPointerTag };

#[cfg(feature = "v8")]
pub const kAnyInterceptorInfoExternalPointerTagRange: TagRange =
    TagRange { first: kFirstInterceptorInfoExternalPointerTag, last: kLastInterceptorInfoExternalPointerTag };

pub const kFirstManagedExternalPointerTag: ExternalPointerTag = kWasmFutexManagedObjectWaitListTag;

pub const kLastManagedExternalPointerTag: ExternalPointerTag = kIcuCollatorTag;

#[cfg(feature = "v8")]
pub const kAnyManagedExternalPointerTagRange: TagRange =
    TagRange { first: kFirstManagedExternalPointerTag, last: kLastManagedExternalPointerTag };

#[cfg(feature = "v8")]
pub const kAnyMaybeReadOnlyExternalPointerTagRange: TagRange =
    TagRange { first: kFirstMaybeReadOnlyExternalPointerTag, last: kLastMaybeReadOnlyExternalPointerTag };

pub const kFirstManagedResourceTag: ExternalPointerTag = kWasmFutexManagedObjectWaitListTag;

/// kLastManagedResourceTag defined in the enum.
#[cfg(feature = "v8")]
pub const kAnyManagedResourceExternalPointerTag: TagRange =
    TagRange { first: kFirstManagedResourceTag, last: kLastManagedResourceTag };

pub const kFirstSharedManagedExternalPointerTag: ExternalPointerTag = kWasmFutexManagedObjectWaitListTag;

pub const kLastSharedManagedExternalPointerTag: ExternalPointerTag = kWasmFutexManagedObjectWaitListTag;

#[cfg(feature = "v8")]
pub const kAnySharedManagedExternalPointerTagRange: TagRange =
    TagRange { first: kFirstSharedManagedExternalPointerTag, last: kLastSharedManagedExternalPointerTag };

/// True if the external pointer must be accessed from the shared isolate's
/// external pointer table.
#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn IsSharedExternalPointerType(tag_range: TagRange) -> bool {
    // This range should only be used together with
    // kAnySharedManagedExternalPointerTagRange in this predicate. Therefore
    // it is defined in this scope.
    let kAnySharedExternalPointerTagRange =
        TagRange { first: kFirstSharedExternalPointerTag, last: kLastSharedExternalPointerTag };
    kAnySharedExternalPointerTagRange.internal_Contains_T_const_78c23(tag_range)
        || kAnySharedManagedExternalPointerTagRange.internal_Contains_T_const_78c23(tag_range)
}

/// True if the external pointer may live in a read-only object, in which case
/// the table entry will be in the shared read-only segment of the external
/// pointer table.
#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn IsMaybeReadOnlyExternalPointerType(tag_range: TagRange) -> bool {
    kAnyMaybeReadOnlyExternalPointerTagRange.internal_Contains_T_const_78c23(tag_range)
}

/// True if the external pointer references an external object whose lifetime is
/// tied to the entry in the external pointer table.
/// In this case, the entry in the ExternalPointerTable always points to an
/// object derived from ExternalPointerTable::ManagedResource.
#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn IsManagedExternalPointerType(tag_range: TagRange) -> bool {
    kAnyManagedResourceExternalPointerTag.internal_Contains_T_const_78c23(tag_range)
}

/// When an external poiner field can contain the null external pointer handle,
/// the type checking mechanism needs to also check for null.
/// TODO(saelo): this is mostly a temporary workaround to introduce range-based
/// type checks. In the future, we should either (a) change the type tagging
/// scheme so that null always passes or (b) (more likely) introduce dedicated
/// null entries for those tags that need them (similar to other well-known
/// empty value constants such as the empty fixed array).
#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn ExternalPointerCanBeEmpty(tag_range: TagRange) -> bool {
    tag_range.internal_Contains_T_const_a3e8b(kArrayBufferExtensionTag)
        || (tag_range.first <= kLastEmbedderDataTag && kFirstEmbedderDataTag <= tag_range.last)
        || kAnyInterceptorInfoExternalPointerTagRange.internal_Contains_T_const_78c23(tag_range)
}

/// The size of the virtual memory reservation for the trusted pointer table.
/// As with the external pointer table, a maximum table size in combination with
/// shifted indices allows omitting bounds checks.
pub const kTrustedPointerTableReservationSize: usize = (64 * MB) as usize;

/// The trusted pointer handles are stored shifted to the left by this amount
/// to guarantee that they are smaller than the maximum table size.
pub const kTrustedPointerHandleShift: u32 = 9;

/// A null handle always references an entry that contains nullptr.
pub const kNullTrustedPointerHandle: u32 = 0;

/// The byte size of an entry in the trusted pointer table.
pub const kTrustedPointerTableEntrySize: i32 = 8;

pub const kTrustedPointerTableEntrySizeLog2: i32 = 3;

/// The maximum number of entries in the trusted pointer table.
pub const kMaxTrustedPointers: usize = kTrustedPointerTableReservationSize / kTrustedPointerTableEntrySize as usize;

const _: () = assert!(
    (1i32 << (32 - kTrustedPointerHandleShift)) as usize == kMaxTrustedPointers,
    "kTrustedPointerTableReservationSize and kTrustedPointerHandleShift don't match"
);

/// The size of the virtual memory reservation for the Wasm code pointer table.
/// As with the other tables, a maximum table size in combination with shifted
/// indices allows omitting bounds checks.
pub const kWasmCodePointerTableReservationSize: usize = (128 * MB) as usize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleScopeData {
    pub next: *mut usize,
    pub limit: *mut usize,
    pub level_: i32,
    pub sealed_level: i32,
}

impl HandleScopeData {
    pub const kSizeInBytes: u32 = (2 * kApiSystemPointerSize + 2 * kApiInt32Size) as u32;

    #[inline]
    pub unsafe fn Initialize(this: *mut Self) {
        (*this).limit = std::ptr::null_mut::<usize>();
        (*this).next = std::ptr::null_mut::<usize>();
        (*this).level_ = 0;
        (*this).sealed_level = 0;
    }
}

const _: () = assert!(HandleScopeData::kSizeInBytes as usize == size_of::<HandleScopeData>());

/// *
/// This class exports constants and functionality from within v8 that
/// is necessary to implement inline functions in the v8 api.  Don't
/// depend on functions and constants defined here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Internals {
    pub _empty: u8,
}

impl Internals {
    /// These values match non-compiler-dependent values defined within
    /// the implementation of v8.
    pub const kHeapObjectMapOffset: i32 = 0;

    pub const kMapInstanceTypeOffset: i32 = 1 * kApiTaggedSize + kApiInt32Size;

    pub const kStringResourceOffset: i32 = 1 * kApiTaggedSize + 2 * kApiInt32Size;

    /// The resource field of an external string references a cppgc object
    /// (ExternalStringResourceWrapper) which stores the resource pointer at this
    /// offset.
    pub const kExternalStringResourceWrapperResourceOffset: i32 = 0;

    pub const kJSObjectHeaderSize: i32 = 3 * kApiTaggedSize;

    pub const kJSAPIObjectWithEmbedderSlotsHeaderSize: i32 = Self::kJSObjectHeaderSize + kApiInt32Size;

    pub const kEmbedderDataArrayHeaderSize: i32 = 2 * kApiTaggedSize;

    pub const kEmbedderDataSlotSize: i32 = 2 * kApiTaggedSize;

    pub const kEmbedderDataSlotCppHeapPointerOffset: i32 = kApiTaggedSize;

    pub const kNativeContextEmbedderDataOffset: i32 = 6 * kApiTaggedSize;

    pub const kStringRepresentationAndEncodingMask: i32 = 0x0f;

    pub const kStringEncodingMask: i32 = 8;

    pub const kExternalTwoByteRepresentationTag: i32 = 2;

    pub const kExternalOneByteRepresentationTag: i32 = 0x0a;

    /// AccessorInfo::data and InterceptorInfo::data field.
    pub const kCallbackInfoDataOffset: i32 = 1 * kApiTaggedSize;

    pub const kNumIsolateDataSlots: u32 = 4;

    pub const kStackGuardSize: i32 = 8 * kApiSystemPointerSize;

    pub const kNumberOfBooleanFlags: i32 = 6;

    pub const kErrorMessageParamSize: i32 = 1;

    pub const kTablesAlignmentPaddingSize: i32 = 1;

    pub const kRegExpStaticResultOffsetsVectorSize: i32 = kApiSystemPointerSize;

    pub const kBuiltinTier0EntryTableSize: i32 = 7 * kApiSystemPointerSize;

    pub const kBuiltinTier0TableSize: i32 = 7 * kApiSystemPointerSize;

    pub const kLinearAllocationAreaSize: i32 = 3 * kApiSystemPointerSize;

    pub const kThreadLocalTopSize: i32 = 28 * kApiSystemPointerSize;

    pub const kHandleScopeDataSize: i32 = 2 * kApiSystemPointerSize + 2 * kApiInt32Size;

    pub const kHandleScopeImplementerSize: i32 = 11 * kApiSystemPointerSize + Self::kHandleScopeDataSize;

    /// ExternalPointerTable, CppHeapPointerTable and TrustedPointerTable layout
    /// guarantees.
    pub const kExternalEntityTableBasePointerOffset: i32 = 0;

    pub const kExternalEntityTableSize: i32 = 4 * kApiSystemPointerSize;

    /// IsolateData layout guarantees.
    pub const kIsolateCageBaseOffset: i32 = 0;

    pub const kIsolateStackGuardOffset: i32 = Self::kIsolateCageBaseOffset + kApiSystemPointerSize;

    pub const kVariousBooleanFlagsOffset: i32 = Self::kIsolateStackGuardOffset + Self::kStackGuardSize;

    pub const kErrorMessageParamOffset: i32 = Self::kVariousBooleanFlagsOffset + Self::kNumberOfBooleanFlags;

    pub const kBuiltinTier0EntryTableOffset: i32 = Self::kErrorMessageParamOffset
        + Self::kErrorMessageParamSize
        + Self::kTablesAlignmentPaddingSize
        + Self::kRegExpStaticResultOffsetsVectorSize;

    pub const kBuiltinTier0TableOffset: i32 = Self::kBuiltinTier0EntryTableOffset + Self::kBuiltinTier0EntryTableSize;

    pub const kNewAllocationInfoOffset: i32 = Self::kBuiltinTier0TableOffset + Self::kBuiltinTier0TableSize;

    pub const kOldAllocationInfoOffset: i32 = Self::kNewAllocationInfoOffset + Self::kLinearAllocationAreaSize;

    pub const kLastYoungAllocationOffset: i32 = Self::kOldAllocationInfoOffset + kApiSystemPointerSize;

    pub const kFastCCallAlignmentPaddingSize: i32 =
        if kApiSystemPointerSize == 8 { 5 * kApiSystemPointerSize } else { 1 * kApiSystemPointerSize };

    pub const kIsolateFastCCallCallerPcOffset: i32 =
        Self::kLastYoungAllocationOffset + Self::kLinearAllocationAreaSize + Self::kFastCCallAlignmentPaddingSize;

    pub const kIsolateFastCCallCallerFpOffset: i32 = Self::kIsolateFastCCallCallerPcOffset + kApiSystemPointerSize;

    pub const kIsolateFastApiCallTargetOffset: i32 = Self::kIsolateFastCCallCallerFpOffset + kApiSystemPointerSize;

    pub const kIsolateLongTaskStatsCounterOffset: i32 = Self::kIsolateFastApiCallTargetOffset + kApiSystemPointerSize;

    pub const kIsolateThreadLocalTopOffset: i32 = Self::kIsolateLongTaskStatsCounterOffset + kApiSizetSize;

    pub const kIsolateHandleScopeDataOffset: i32 = Self::kIsolateThreadLocalTopOffset + Self::kThreadLocalTopSize;

    pub const kIsolateHandleScopeImplementerOffset: i32 =
        Self::kIsolateHandleScopeDataOffset + Self::kHandleScopeDataSize;

    pub const kIsolateEmbedderDataOffset: i32 =
        Self::kIsolateHandleScopeImplementerOffset + Self::kHandleScopeImplementerSize;

    pub const kIsolateExternalPointerTableOffset: i32 = Self::kIsolateEmbedderDataOffset
        .wrapping_add((Self::kNumIsolateDataSlots as i32).wrapping_mul(kApiSystemPointerSize));

    pub const kIsolateSharedExternalPointerTableAddressOffset: i32 =
        Self::kIsolateExternalPointerTableOffset + Self::kExternalEntityTableSize;

    pub const kIsolateCppHeapPointerTableOffset: i32 =
        Self::kIsolateSharedExternalPointerTableAddressOffset + kApiSystemPointerSize;

    pub const kIsolateTrustedCageBaseOffset: i32 =
        Self::kIsolateCppHeapPointerTableOffset + Self::kExternalEntityTableSize;

    pub const kIsolateTrustedPointerTableOffset: i32 = Self::kIsolateTrustedCageBaseOffset + kApiSystemPointerSize;

    pub const kIsolateSharedTrustedPointerTableAddressOffset: i32 =
        Self::kIsolateTrustedPointerTableOffset + Self::kExternalEntityTableSize;

    pub const kIsolateTrustedPointerPublishingScopeOffset: i32 =
        Self::kIsolateSharedTrustedPointerTableAddressOffset + kApiSystemPointerSize;

    pub const kIsolateJSDispatchTableOffset: i32 =
        Self::kIsolateTrustedPointerPublishingScopeOffset + kApiSystemPointerSize;

    pub const kIsolateApiCallbackThunkArgumentOffset: i32 =
        Self::kIsolateJSDispatchTableOffset + Self::kExternalEntityTableSize;

    pub const kIsolateRegexpExecVectorArgumentOffset: i32 =
        Self::kIsolateApiCallbackThunkArgumentOffset + kApiSystemPointerSize;

    pub const kContinuationPreservedEmbedderDataOffset: i32 =
        Self::kIsolateRegexpExecVectorArgumentOffset + kApiSystemPointerSize;

    pub const kCurrentMicrotaskQueueOffset: i32 =
        Self::kContinuationPreservedEmbedderDataOffset + kApiSystemPointerSize;

    pub const kCurrentMicrotaskNativeContextOffset: i32 = Self::kCurrentMicrotaskQueueOffset + kApiSystemPointerSize;

    pub const kAllocationSiteCacheOffset: i32 = Self::kCurrentMicrotaskNativeContextOffset + kApiSystemPointerSize;

    pub const kIsolateRootsOffset: i32 = Self::kAllocationSiteCacheOffset + kApiSystemPointerSize;

    pub const kFrameCPSlotCount: i32 = 0;

    pub const kFrameTypeApiConstructExit: i32 = 19;

    pub const kFrameTypeApiNamedAccessorExit: i32 = 20;

    pub const kDisallowGarbageCollectionSize: i32 = size_of::<u32>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Internals_StaticReadOnlyRoot {
    pub _empty: u8,
}

impl Internals_StaticReadOnlyRoot {
    /// Use 0 for kStringMapLowerBound since string maps are the first maps.
    pub const kStringMapLowerBound: u32 = 0;
}

impl Internals {
    pub const kUndefinedValueRootIndex: i32 = 0;

    pub const kTheHoleValueRootIndex: i32 = 1;

    pub const kNullValueRootIndex: i32 = 2;

    pub const kTrueValueRootIndex: i32 = 3;

    pub const kFalseValueRootIndex: i32 = 4;

    pub const kEmptyStringRootIndex: i32 = 5;

    pub const kNodeClassIdOffset: i32 = 1 * kApiSystemPointerSize;

    pub const kNodeFlagsOffset: i32 = 1 * kApiSystemPointerSize + 3;

    pub const kNodeStateMask: i32 = 3;

    pub const kNodeStateIsWeakValue: i32 = 2;

    /// Defines a range [kFirstEmbedderJSApiObjectType, kJSApiObjectTypesCount]
    /// of JSApiObject instance type values that an embedder can use.
    pub const kFirstEmbedderJSApiObjectType: i32 = 0;

    #[cfg(feature = "v8")]
    pub const kLastEmbedderJSApiObjectType: i32 =
        crate::instance_types::api::kLastJSApiObjectType - crate::instance_types::api::kFirstJSApiObjectType;

    /// Constants used by PropertyCallbackInfo to check if we should throw when an
    /// error occurs.
    pub const kDontThrow: i32 = 0;

    pub const kThrowOnError: i32 = 1;

    pub const kInferShouldThrowMode: i32 = 2;

    /// Soft limit for AdjustAmountofExternalAllocatedMemory. Trigger an
    /// incremental GC once the external memory reaches this limit.
    pub const kExternalAllocationSoftLimit: usize = 64 * 1024 * 1024;

    #[inline(always)]
    pub unsafe fn HasHeapObjectTag(value: usize) -> bool {
        (value & kHeapObjectTagMask as usize) == kHeapObjectTag as usize
    }

    #[inline(always)]
    pub unsafe fn SmiValue(value: usize) -> i32 { PlatformSmiTagging::SmiToInt(value) }

    #[inline(always)]
    pub unsafe fn AddressToSmi(value: usize) -> usize {
        (value << (kSmiTagSize + PlatformSmiTagging::kSmiShiftSize as i32)) | kSmiTag as usize
    }

    #[inline(always)]
    pub unsafe fn is_identical(obj: usize, constant: u32) -> bool { obj as u32 == constant }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn CheckInstanceMapRange(obj: usize, first_map: u32, last_map: u32) -> bool {
        let map = Self::ReadRawField::<u32>(obj, Self::kHeapObjectMapOffset);
        map >= first_map && map <= last_map
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn GetInstanceType(obj: usize) -> i32 {
        let map = Self::ReadTaggedPointerField(obj, Self::kHeapObjectMapOffset);
        Self::ReadRawField::<u16>(map, Self::kMapInstanceTypeOffset) as i32
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn LoadMap(obj: usize) -> usize {
        if !Self::HasHeapObjectTag(obj) {
            return kNullAddress;
        }
        let map = Self::ReadTaggedPointerField(obj, Self::kHeapObjectMapOffset);
        map
    }

    #[inline(always)]
    pub unsafe fn IsExternalTwoByteString(instance_type: i32) -> bool {
        let representation = instance_type & Self::kStringRepresentationAndEncodingMask;
        representation == Self::kExternalTwoByteRepresentationTag
    }

    #[inline(always)]
    pub unsafe fn IsExternalOneByteString(instance_type: i32) -> bool {
        let representation = instance_type & Self::kStringRepresentationAndEncodingMask;
        representation == Self::kExternalOneByteRepresentationTag
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn CanHaveInternalField(instance_type: i32) -> bool {
        const { assert!(crate::instance_types::api::kJSObjectType + 1 == crate::instance_types::api::kFirstJSApiObjectType) };
        const { assert!(crate::instance_types::api::kJSObjectType < crate::instance_types::api::kLastJSApiObjectType) };
        const {
            assert!(
                crate::instance_types::api::kFirstJSApiObjectType < crate::instance_types::api::kLastJSApiObjectType
            )
        };
        // Check for IsJSObject() || IsJSSpecialApiObject() || IsJSApiObject()
        // inlined version of base::IsInRange
        instance_type == crate::instance_types::api::kJSSpecialApiObjectType
            || (instance_type as u32).wrapping_sub(crate::instance_types::api::kJSObjectType as u32)
                <= (crate::instance_types::api::kLastJSApiObjectType - crate::instance_types::api::kJSObjectType) as u32
    }

    #[inline(always)]
    pub unsafe fn GetNodeState(obj: *mut usize) -> u8 {
        let addr = (obj as *mut u8).offset(Self::kNodeFlagsOffset as isize);
        *addr & Self::kNodeStateMask as u8
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn SetEmbedderData(isolate: *mut Isolate, slot: u32, data: *mut rt::c_void) {
        let addr = (isolate as usize)
            .wrapping_add(Self::kIsolateEmbedderDataOffset as usize)
            .wrapping_add(slot.wrapping_mul(kApiSystemPointerSize as u32) as usize);
        *(addr as *mut *mut rt::c_void) = data;
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn GetEmbedderData(isolate: *const Isolate, slot: u32) -> *mut rt::c_void {
        let addr = (isolate as usize)
            .wrapping_add(Self::kIsolateEmbedderDataOffset as usize)
            .wrapping_add(slot.wrapping_mul(kApiSystemPointerSize as u32) as usize);
        *(addr as *const *mut rt::c_void)
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn GetHandleScopeData(isolate: *mut Isolate) -> *mut HandleScopeData {
        let addr = (isolate as usize).wrapping_add(Self::kIsolateHandleScopeDataOffset as usize);
        addr as *mut HandleScopeData
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn IncrementLongTasksStatsCounter(isolate: *mut Isolate) {
        let addr = (isolate as usize).wrapping_add(Self::kIsolateLongTaskStatsCounterOffset as usize);
        *(addr as *mut usize) = (*(addr as *mut usize)).wrapping_add(1);
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn GetRootSlot(isolate: *mut Isolate, index: i32) -> *mut usize {
        let addr = (isolate as usize)
            .wrapping_add(Self::kIsolateRootsOffset as usize)
            .wrapping_add(index.wrapping_mul(kApiSystemPointerSize) as usize);
        addr as *mut usize
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn GetRoot(isolate: *mut Isolate, index: i32) -> usize {
        let base = *((isolate as usize + Self::kIsolateCageBaseOffset as usize) as *mut usize);
        match index {
            Self::kUndefinedValueRootIndex => return base.wrapping_add(crate::static_roots::UndefinedValue as usize),
            Self::kNullValueRootIndex => return base.wrapping_add(crate::static_roots::NullValue as usize),
            Self::kTrueValueRootIndex => return base.wrapping_add(crate::static_roots::TrueValue as usize),
            Self::kFalseValueRootIndex => return base.wrapping_add(crate::static_roots::FalseValue as usize),
            Self::kEmptyStringRootIndex => return base.wrapping_add(crate::static_roots::empty_string as usize),
            Self::kTheHoleValueRootIndex => return base.wrapping_add(crate::static_roots::TheHoleValue as usize),
            _ => {}
        }
        *Self::GetRootSlot(isolate, index)
    }

    #[inline(always)]
    pub unsafe fn ReadRawField<T: Copy>(heap_object_ptr: usize, offset: i32) -> T {
        let addr = heap_object_ptr.wrapping_add(offset as usize).wrapping_sub(kHeapObjectTag as usize);
        *(addr as *const T)
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn ReadTaggedPointerField(heap_object_ptr: usize, offset: i32) -> usize {
        let value = Self::ReadRawField::<u32>(heap_object_ptr, offset);
        let base = Self::GetPtrComprCageBaseFromOnHeapAddress(heap_object_ptr);
        base.wrapping_add(value as usize)
    }

    #[inline(always)]
    pub unsafe fn GetPtrComprCageBaseFromOnHeapAddress(addr: usize) -> usize {
        addr & -(kPtrComprCageBaseAlignment as isize) as usize
    }

    #[inline(always)]
    pub unsafe fn CompressTagged(value: usize) -> u32 { value as u32 }

    #[inline(always)]
    pub unsafe fn DecompressTaggedField(heap_object_ptr: usize, value: u32) -> usize {
        let base = Self::GetPtrComprCageBaseFromOnHeapAddress(heap_object_ptr);
        base.wrapping_add(value as usize)
    }
}

/// A base class for backing stores, which is needed due to vagaries of
/// how static casts work with std::shared_ptr.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreBase {
    pub _empty: u8,
}

/// The maximum value in enum GarbageCollectionReason, defined in heap.h.
/// This is needed for histograms sampling garbage collection reasons.
pub const kGarbageCollectionReasonMaxValue: i32 = 30;

/// Base class for the address block allocator compatible with standard
/// containers, which registers its allocated range as strong roots.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorBase {
    pub heap_: *mut Heap,
}

#[cfg(feature = "v8")]
impl StrongRootAllocatorBase {
    #[inline]
    pub unsafe fn heap(self) -> *mut Heap { self.heap_ }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self { Self { heap_: heap } }
}

/// The general version of this template behaves just as std::allocator, with
/// the exception that the constructor takes the isolate as parameter. Only
/// specialized versions, e.g., internal::StrongRootAllocator<internal::Address>
/// and internal::StrongRootAllocator<v8::Local<T>> register the allocated range
/// as strong roots.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocator<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub type StrongRootAllocator___tree_node_usize_void_ptr = StrongRootAllocator<__Cr___tree_node_c55ed<usize, usize>>;

impl<T: Copy> StrongRootAllocator<T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(p1: *mut Heap) -> Self { Self { _empty: 0, _of: std::marker::PhantomData } }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_StrongRootAllocator_usize_ref(other: *const StrongRootAllocator_usize) -> Self {
        Self { _empty: 0, _of: std::marker::PhantomData }
    }
}

/// A class of iterators that wrap some different iterator type.
/// If specified, ElementType is the type of element accessed by the wrapper
/// iterator; in this case, the actual reference and pointer types of Iterator
/// must be convertible to ElementType& and ElementType*, respectively.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WrappedIterator<Iterator_, ElementType> {
    pub it_: Iterator_,
    pub _of: std::marker::PhantomData<ElementType>,
}

#[cfg(feature = "v8")]
pub type WrappedIterator_9d12 =
    WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<AccessorPair>>, DirectHandle<AccessorPair>>;

#[cfg(feature = "v8")]
pub type WrappedIterator_a9e6 =
    WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<FeedbackVector>>, DirectHandle<FeedbackVector>>;

#[cfg(feature = "unittests")]
pub type WrappedIterator_7896 =
    WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<HeapNumber>>, DirectHandle<HeapNumber>>;

#[cfg(feature = "v8")]
pub type WrappedIterator_8a29 =
    WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<HeapObject>>, DirectHandle<HeapObject>>;

#[cfg(feature = "v8")]
pub type WrappedIterator_d0b4 =
    WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<JSMessageObject>>, DirectHandle<JSMessageObject>>;

#[cfg(feature = "v8")]
pub type WrappedIterator_5871 =
    WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<JSReceiver>>, DirectHandle<JSReceiver>>;

#[cfg(feature = "v8")]
pub type WrappedIterator_c5c2 = WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<Map>>, DirectHandle<Map>>;

#[cfg(feature = "unittests")]
pub type WrappedIterator_f9fe = WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<Object>>, DirectHandle<Object>>;

#[cfg(feature = "v8")]
pub type WrappedIterator_0165 =
    WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<SourceTextModule>>, DirectHandle<SourceTextModule>>;

#[cfg(feature = "unittests")]
pub type WrappedIterator_8bc9 =
    WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<String_>>, DirectHandle<String_>>;

#[cfg(feature = "v8")]
pub type WrappedIterator_cab9 =
    WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<WasmModuleObject>>, DirectHandle<WasmModuleObject>>;

#[cfg(feature = "v8")]
pub type WrappedIterator_6f49 = WrappedIterator<__wrap_iter<*mut LocalUnchecked<Array>>, Local<Array>>;

#[cfg(feature = "v8")]
pub type WrappedIterator_6d8a = WrappedIterator<
    __wrap_iter<*mut LocalUnchecked<crate::include::v8_object::Object>>,
    Local<crate::include::v8_object::Object>,
>;

#[cfg(feature = "unittests")]
pub type WrappedIterator_4d69 = WrappedIterator<*mut DirectHandleUnchecked<HeapNumber>, DirectHandle<HeapNumber>>;

#[cfg(feature = "v8")]
pub type WrappedIterator_ec79 =
    WrappedIterator<*mut DirectHandleUnchecked<JSGeneratorObject>, DirectHandle<JSGeneratorObject>>;

#[cfg(feature = "unittests")]
pub type WrappedIterator_c67b = WrappedIterator<*mut DirectHandleUnchecked<Map>, DirectHandle<Map>>;

#[cfg(feature = "unittests")]
pub type WrappedIterator_1dcb = WrappedIterator<*mut DirectHandleUnchecked<String_>, DirectHandle<String_>>;

#[cfg(feature = "v8")]
pub type WrappedIterator_79cf = WrappedIterator<*mut DirectHandleUnchecked<JSAny>, DirectHandle<JSAny>>;

impl<Iterator_: Copy, ElementType: Copy> WrappedIterator<Iterator_, ElementType> {
    #[inline]
    pub unsafe fn new(it: Iterator_) -> Self { Self { it_: it, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn base(this: *const Self) -> *const Iterator_ { &raw const (*this).it_ }
}

impl<T: Copy, ElementType: Copy> WrappedIterator<__wrap_iter<*mut T>, ElementType> {
    #[inline]
    pub unsafe fn internal_op_deref_const_f1dff(self) -> *mut ElementType { self.it_.op_deref() as *mut ElementType }

    #[inline]
    pub unsafe fn internal_op_eq_T_const_1692_250b7(this: *const Self, other: *const Self) -> bool {
        __Cr_op_eq_T_T_bc68b::<T>((*this).it_, *Self::base(other))
    }

    #[inline]
    pub unsafe fn internal_op_inc_44c09(this: *mut Self) -> *mut Self {
        __wrap_iter::<*mut T>::__Cr_op_inc_0be8d(&raw mut (*this).it_);
        this
    }
}

#[cfg(feature = "v8")]
impl<T: Copy> WrappedIterator<*mut DirectHandleUnchecked<T>, DirectHandle<T>> {
    #[inline]
    pub unsafe fn internal_op_deref_const_421d1(self) -> *mut DirectHandle<T> { self.it_ as *mut DirectHandle<T> }

    #[inline]
    pub unsafe fn internal_op_eq_T_const_1692_47631(self, other: *const Self) -> bool { self.it_ == *Self::base(other) }

    #[inline]
    pub unsafe fn internal_op_inc_2ec0d(this: *mut Self) -> *mut Self {
        (*this).it_ = (*this).it_.add(1);
        this
    }
}

/// Helper functions about values contained in handles.
/// A value is either an indirect pointer or a direct pointer, depending on
/// whether direct local support is enabled.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueHelper {
    pub _empty: u8,
}

pub static ValueHelper_kEmpty: rt::Const<*mut usize> = rt::Const::new(std::ptr::null_mut::<usize>());

impl ValueHelper {
    #[inline(always)]
    pub unsafe fn IsEmpty<T: Copy>(value: *mut T) -> bool { Self::ValueAsRepr::<T>(value) == *ValueHelper_kEmpty.p() }

    #[inline(always)]
    pub unsafe fn ValueAsAddress<T: Copy>(value: *const T) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn SlotAsValue<T: Copy>(slot: *mut usize) -> *mut T { slot as *mut T }

    #[inline(always)]
    pub unsafe fn ValueAsRepr<T: Copy>(value: *const T) -> *mut usize { value as *mut usize }
}

/// *
/// Helper functions about handles.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleHelper {
    pub _empty: u8,
}

impl HandleHelper {
    /// *
    /// Checks whether two handles are equal.
    /// They are equal iff they are both empty or they are both non-empty and the
    /// objects to which they refer are physically equal.
    ///
    /// If both handles refer to JS objects, this is the same as strict equality.
    /// For primitives, such as numbers or strings, a `false` return value does not
    /// indicate that the values aren't equal in the JavaScript sense.
    /// Use `Value::StrictEquals()` to check primitives for equality.
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn internal_EqualHandles_T_T_1881_9e371<T: Copy, U: Copy>(lhs: Local<T>, rhs: *const Local<U>) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[cfg(feature = "cctest")]
    #[inline(always)]
    pub unsafe fn internal_EqualHandles_T_T_1881_adc2b<T: Copy>(lhs: Local<T>, rhs: *const PersistentBase<T>) -> bool {
        if lhs.base.base.IsEmpty() {
            return (*rhs).base.IsEmpty();
        }
        if (*rhs).base.IsEmpty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.ptr()
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn internal_EqualHandles_T_T_1881_aa173<T: Copy>(
        lhs: *const PersistentBase<T>,
        rhs: *const Local<T>,
    ) -> bool {
        if (*lhs).base.IsEmpty() {
            return (*rhs).base.base.IsEmpty();
        }
        if (*rhs).base.base.IsEmpty() {
            return false;
        }
        (*lhs).base.ptr() == (*rhs).base.base.ptr()
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn internal_EqualHandles_T_T_1881_5db53<T: Copy>(
        lhs: *const PersistentBase<T>,
        rhs: *const PersistentBase<T>,
    ) -> bool {
        if (*lhs).base.IsEmpty() {
            return (*rhs).base.IsEmpty();
        }
        if (*rhs).base.IsEmpty() {
            return false;
        }
        (*lhs).base.ptr() == (*rhs).base.ptr()
    }
}
