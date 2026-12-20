// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-internal.h

#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::copies::include::v8_internal::ExternalPointerTagRange;
#[cfg(feature = "v8")]
use crate::src::heap::heap::Heap;

pub const kNullAddress: usize = 0;

pub static kNullAddress_: rt::Const<usize> = rt::Const::new(kNullAddress);

pub const KB: i32 = 1024;

pub const MB: i32 = KB * 1024;

pub const GB: i32 = MB * 1024;

// *
// Configuration of tagging scheme.
pub const kApiSystemPointerSize: i32 = size_of::<*mut rt::c_void>() as i32;

pub const kApiInt32Size: i32 = size_of::<i32>() as i32;

pub const kApiSizetSize: i32 = size_of::<usize>() as i32;

// Tag information for HeapObject.
pub const kHeapObjectTag: i32 = 1;

pub const kWeakHeapObjectTag: i32 = 3;

pub const kHeapObjectTagSize: i32 = 2;

pub const kHeapObjectTagMask: isize = ((1i32 << kHeapObjectTagSize) - 1) as isize;

pub const kHeapObjectReferenceTagMask: isize = (1i32 << (kHeapObjectTagSize - 1)) as isize;

// Tag information for Smi.
pub const kSmiTag: i32 = 0;

pub const kSmiTagSize: i32 = 1;

pub const kSmiTagMask: isize = ((1i32 << kSmiTagSize) - 1) as isize;

pub const kIntptrAllBitsSet: isize = -1;

pub const kUintptrAllBitsSet: usize = kIntptrAllBitsSet as usize;

// Smi constants for systems where tagged pointer is a 32-bit value.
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
        let shift_bits: i32 = kSmiTagSize + Self::kSmiShiftSize as i32;
        // Truncate and shift down (requires >> to be sign extending).
        (value as i32).wrapping_shr(shift_bits as u32)
    }

    #[inline(always)]
    pub unsafe fn IsValidSmi(value: isize) -> bool {
        (value as usize).wrapping_sub(Self::kSmiMinValue as usize)
            <= (Self::kSmiMaxValue as usize).wrapping_sub(Self::kSmiMinValue as usize)
    }
}

// See v8:7703 or src/common/ptr-compr-inl.h for details about pointer
// compression.
pub const kPtrComprCageReservationSize: usize = 1 << 32;

pub const kPtrComprCageBaseAlignment: usize = 1 << 32;

pub const kApiTaggedSize: i32 = kApiInt32Size;

#[inline]
pub unsafe fn PointerCompressionIsEnabled() -> bool { kApiTaggedSize != kApiSystemPointerSize }

// TODO(ishell): Consinder adding kSmiShiftBits = kSmiShiftSize + kSmiTagSize
// since it's used much more often than the inividual constants.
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
pub unsafe fn IntToSmi(value: i32) -> usize {
    (value as usize).wrapping_shl((kSmiTagSize + kSmiShiftSize) as u32) | kSmiTag as usize
}

// Everywhere else use a 1TB sandbox.
pub const kSandboxSizeLog2: usize = 40;

pub const kSandboxSize: usize = (1u64 << kSandboxSizeLog2) as usize;

// Required alignment of the sandbox. For simplicity, we require the
// size of the guard regions to be a multiple of this, so that this specifies
// the alignment of the sandbox including and excluding surrounding guard
// regions. The alignment requirement is due to the pointer compression cage
// being located at the start of the sandbox.
pub const kSandboxAlignment: usize = kPtrComprCageBaseAlignment;

// Sandboxed pointers are stored inside the heap as offset from the sandbox
// base shifted to the left. This way, it is guaranteed that the offset is
// smaller than the sandbox size after shifting it to the right again. This
// constant specifies the shift amount.
pub const kSandboxedPointerShift: usize = 64 - kSandboxSizeLog2;

// On OSes where reserving virtual memory is too expensive to reserve the
// entire address space backing the sandbox, notably Windows pre 8.1, we create
// a partially reserved sandbox that doesn't actually reserve most of the
// memory, and so doesn't have the desired security properties as unrelated
// memory allocations could end up inside of it, but which still ensures that
// objects that should be located inside the sandbox are allocated within
// kSandboxSize bytes from the start of the sandbox. The minimum size of the
// region that is actually reserved for such a sandbox is specified by this
// constant and should be big enough to contain the pointer compression cage as
// well as the ArrayBuffer partition.
pub const kSandboxMinimumReservationSize: usize = (8 * GB as u64) as usize;

// The maximum buffer size allowed inside the sandbox. This is mostly dependent
// on the size of the guard regions around the sandbox: an attacker must not be
// able to construct a buffer that appears larger than the guard regions and
// thereby "reach out of" the sandbox.
pub const kMaxSafeBufferSizeForSandbox: usize = (32 * GB as u64 - 1) as usize;

pub const kBoundedSizeShift: usize = 29;

pub const kBoundedSizeMask: usize = ((1u64 << (64 - kBoundedSizeShift)) - 1) as usize;

// Size of the guard regions surrounding the sandbox. This assumes a worst-case
// scenario of a 32-bit unsigned index used to access an array of 64-bit values
// with an additional 32GB (bounded size) offset. In particular, accesses to
// TypedArrays are effectively computed as
// `entry_pointer = array->base + array->offset + index * array->element_size`.
// See also https://crbug.com/40070746 for more details.
pub const kSandboxGuardRegionSize: usize = (32 * GB as u64 + (kMaxSafeBufferSizeForSandbox + 1) as u64) as usize;

// Worst-case, we need 8 (max element size) * 32GB (max ArrayBuffer size) +
// 32GB (additional bounded size offset for TypedArray access).
pub const kAdditionalTrailingGuardRegionSize: usize = (288 * GB as u64 - kSandboxGuardRegionSize as u64) as usize;

pub const kRequiresTypedArrayAccessMasks: bool = kAdditionalTrailingGuardRegionSize == 0;

pub const kExternalPointerTableReservationSize: usize = (512 * MB) as usize;

pub const kExternalPointerIndexShift: u32 = 6;

// The byte size of an entry in an external pointer table.
pub const kExternalPointerTableEntrySize: i32 = 8;

pub const kExternalPointerTableEntrySizeLog2: i32 = 3;

// The maximum number of entries in an external pointer table.
pub const kMaxExternalPointers: usize = kExternalPointerTableReservationSize / kExternalPointerTableEntrySize as usize;

pub const kExternalPointerMarkBit: usize = 1 << 56;

pub const kExternalPointerTagShift: usize = 57;

pub const kExternalPointerTagMask: usize = 0xfe00000000000000;

pub const kExternalPointerPayloadMask: usize = 0x00ffffffffffffff;

pub const kExternalPointerShiftedTagMask: usize = kExternalPointerTagMask >> kExternalPointerTagShift;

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

// CppHeapPointers use a dedicated pointer table. These constants control the
// size and layout of the table. See the corresponding constants for the
// external pointer table for further details.
pub const kCppHeapPointerTableReservationSize: usize = kExternalPointerTableReservationSize;

pub const kCppHeapPointerIndexShift: u32 = kExternalPointerIndexShift;

pub const kCppHeapPointerTableEntrySize: i32 = 8;

pub const kMaxCppHeapPointers: usize = kCppHeapPointerTableReservationSize / kCppHeapPointerTableEntrySize as usize;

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

//
// External Pointers.
//
// When pointer compression is enabled, external pointers are stored in an
// external pointer table and are referenced from HeapObjects through an index
// (a "handle"). When stored in the table, the pointers are tagged with per-type
// tags to prevent type confusion attacks between different external objects.
//
// When loading an external pointer, a range of allowed tags can be specified.
// This way, type hierarchies can be supported. The main requirement for that
// is that all (transitive) child classes of a given parent class have type ids
// in the same range, and that there are no unrelated types in that range. For
// more details about how to assign type tags to types, see the TagRange class.
//
// The external pointer sandboxing mechanism ensures that every access to an
// external pointer field will result in a valid pointer of the expected type
// even in the presence of an attacker able to corrupt memory inside the
// sandbox. However, if any data related to the external object is stored
// inside the sandbox it may still be corrupted and so must be validated before
// use or moved into the external object. Further, an attacker will always be
// able to substitute different external pointers of the same type for each
// other. Therefore, code using external pointers must be written in a
// "substitution-safe" way, i.e. it must always be possible to substitute
// external pointers of the same type without causing memory corruption outside
// of the sandbox. Generally this is achieved by referencing any group of
// related external objects through a single external pointer.
//
// Currently we use bit 62 for the marking bit which should always be unused as
// it's part of the non-canonical address range. When Arm's top-byte ignore
// (TBI) is enabled, this bit will be part of the ignored byte, and we assume
// that the Embedder is not using this byte (really only this one bit) for any
// other purpose. This bit also does not collide with the memory tagging
// extension (MTE) which would use bits [56, 60).
//
// The tag is limited to 7 bits since it needs to fit together with a marking
// bit into the unused parts of a 57-bit pointer to support LA57 on x64.
pub type ExternalPointerTag = u16;
pub const kFirstExternalPointerTag: ExternalPointerTag = 0;
pub const kExternalPointerNullTag: ExternalPointerTag = 0;
pub const kFirstSharedExternalPointerTag: ExternalPointerTag = 1;
pub const kExternalStringResourceDataTag: ExternalPointerTag = kFirstSharedExternalPointerTag;
pub const kLastSharedExternalPointerTag: ExternalPointerTag = kExternalStringResourceDataTag;
pub const kNativeContextMicrotaskQueueTag: ExternalPointerTag = 2;
pub const kFirstEmbedderDataTag: ExternalPointerTag = 3;
pub const kLastEmbedderDataTag: ExternalPointerTag = (kFirstEmbedderDataTag as i32 + 15 - 1) as u16;
pub const kFirstExternalTypeTag: ExternalPointerTag = 18;
pub const kLastExternalTypeTag: ExternalPointerTag = (kFirstExternalTypeTag as i32 + 40 - 1) as u16;
pub const kFastApiExternalTypeTag: ExternalPointerTag = kLastExternalTypeTag;
pub const kFirstMaybeReadOnlyExternalPointerTag: ExternalPointerTag = 58;
pub const kFunctionTemplateInfoCallbackTag: ExternalPointerTag = kFirstMaybeReadOnlyExternalPointerTag;
pub const kAccessorInfoGetterTag: ExternalPointerTag = 59;
pub const kAccessorInfoSetterTag: ExternalPointerTag = 60;
pub const kFirstInterceptorInfoExternalPointerTag: ExternalPointerTag = 61;
pub const kApiNamedPropertyQueryCallbackTag: ExternalPointerTag = kFirstInterceptorInfoExternalPointerTag;
pub const kApiNamedPropertyGetterCallbackTag: ExternalPointerTag = 62;
pub const kApiNamedPropertySetterCallbackTag: ExternalPointerTag = 63;
pub const kApiNamedPropertyDescriptorCallbackTag: ExternalPointerTag = 64;
pub const kApiNamedPropertyDefinerCallbackTag: ExternalPointerTag = 65;
pub const kApiNamedPropertyDeleterCallbackTag: ExternalPointerTag = 66;
pub const kApiNamedPropertyEnumeratorCallbackTag: ExternalPointerTag = 67;
pub const kApiIndexedPropertyQueryCallbackTag: ExternalPointerTag = 68;
pub const kApiIndexedPropertyGetterCallbackTag: ExternalPointerTag = 69;
pub const kApiIndexedPropertySetterCallbackTag: ExternalPointerTag = 70;
pub const kApiIndexedPropertyDescriptorCallbackTag: ExternalPointerTag = 71;
pub const kApiIndexedPropertyDefinerCallbackTag: ExternalPointerTag = 72;
pub const kApiIndexedPropertyDeleterCallbackTag: ExternalPointerTag = 73;
pub const kApiIndexedPropertyEnumeratorCallbackTag: ExternalPointerTag = 74;
pub const kApiIndexedPropertyIndexOfCallbackTag: ExternalPointerTag = 75;
pub const kApiIndexedPropertyIterableToListCallbackTag: ExternalPointerTag = 76;
pub const kLastInterceptorInfoExternalPointerTag: ExternalPointerTag = kApiIndexedPropertyIterableToListCallbackTag;
pub const kLastMaybeReadOnlyExternalPointerTag: ExternalPointerTag = kLastInterceptorInfoExternalPointerTag;
pub const kGenericForeignTag: ExternalPointerTag = 77;
pub const kApiAccessCheckCallbackTag: ExternalPointerTag = 78;
pub const kApiAbortScriptExecutionCallbackTag: ExternalPointerTag = 79;
pub const kApiTemporalHostSystemUTCEpochNanosecondsCallbackTag: ExternalPointerTag = 80;
pub const kCFunctionTag: ExternalPointerTag = 81;
pub const kSyntheticModuleTag: ExternalPointerTag = 82;
pub const kMicrotaskCallbackTag: ExternalPointerTag = 83;
pub const kMicrotaskCallbackDataTag: ExternalPointerTag = 84;
pub const kMessageListenerTag: ExternalPointerTag = 85;
pub const kWaiterQueueForeignTag: ExternalPointerTag = 86;
pub const kWasmFutexManagedObjectWaitListTag: ExternalPointerTag = 87;
pub const kIcuBreakIteratorTag: ExternalPointerTag = 88;
pub const kIcuListFormatterTag: ExternalPointerTag = 89;
pub const kIcuLocaleTag: ExternalPointerTag = 90;
pub const kIcuSimpleDateFormatTag: ExternalPointerTag = 91;
pub const kIcuDateIntervalFormatTag: ExternalPointerTag = 92;
pub const kIcuRelativeDateTimeFormatterTag: ExternalPointerTag = 93;
pub const kIcuLocalizedNumberFormatterTag: ExternalPointerTag = 94;
pub const kIcuCollatorTag: ExternalPointerTag = 95;
pub const kWasmStackMemoryTag: ExternalPointerTag = 96;
pub const kArrayBufferExtensionTag: ExternalPointerTag = 97;
pub const kLastManagedResourceTag: ExternalPointerTag = kArrayBufferExtensionTag;
pub const kExternalPointerZappedEntryTag: ExternalPointerTag = 0x7d;
pub const kExternalPointerEvacuationEntryTag: ExternalPointerTag = 0x7e;
pub const kExternalPointerFreeEntryTag: ExternalPointerTag = 0x7f;
pub const kLastExternalPointerTag: ExternalPointerTag = 0x7f;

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
pub const kAnyExternalPointerTagRange: ExternalPointerTagRange =
    ExternalPointerTagRange { first: kFirstExternalPointerTag, last: kLastExternalPointerTag };

pub const kFirstForeignExternalPointerTag: ExternalPointerTag = kGenericForeignTag;

pub const kLastForeignExternalPointerTag: ExternalPointerTag = kIcuCollatorTag;

#[cfg(feature = "v8")]
pub const kAnyForeignExternalPointerTagRange: ExternalPointerTagRange =
    ExternalPointerTagRange { first: kFirstForeignExternalPointerTag, last: kLastForeignExternalPointerTag };

#[cfg(feature = "v8")]
pub const kAnyInterceptorInfoExternalPointerTagRange: ExternalPointerTagRange = ExternalPointerTagRange {
    first: kFirstInterceptorInfoExternalPointerTag,
    last: kLastInterceptorInfoExternalPointerTag,
};

pub const kFirstManagedExternalPointerTag: ExternalPointerTag = kWasmFutexManagedObjectWaitListTag;

pub const kLastManagedExternalPointerTag: ExternalPointerTag = kIcuCollatorTag;

#[cfg(feature = "v8")]
pub const kAnyManagedExternalPointerTagRange: ExternalPointerTagRange =
    ExternalPointerTagRange { first: kFirstManagedExternalPointerTag, last: kLastManagedExternalPointerTag };

#[cfg(feature = "v8")]
pub const kAnyMaybeReadOnlyExternalPointerTagRange: ExternalPointerTagRange = ExternalPointerTagRange {
    first: kFirstMaybeReadOnlyExternalPointerTag,
    last: kLastMaybeReadOnlyExternalPointerTag,
};

pub const kFirstManagedResourceTag: ExternalPointerTag = kWasmFutexManagedObjectWaitListTag;

// kLastManagedResourceTag defined in the enum.
#[cfg(feature = "v8")]
pub const kAnyManagedResourceExternalPointerTag: ExternalPointerTagRange =
    ExternalPointerTagRange { first: kFirstManagedResourceTag, last: kLastManagedResourceTag };

pub const kFirstSharedManagedExternalPointerTag: ExternalPointerTag = kWasmFutexManagedObjectWaitListTag;

pub const kLastSharedManagedExternalPointerTag: ExternalPointerTag = kWasmFutexManagedObjectWaitListTag;

#[cfg(feature = "v8")]
pub const kAnySharedManagedExternalPointerTagRange: ExternalPointerTagRange = ExternalPointerTagRange {
    first: kFirstSharedManagedExternalPointerTag,
    last: kLastSharedManagedExternalPointerTag,
};

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn IsSharedExternalPointerType(tag_range: ExternalPointerTagRange) -> bool {
    // This range should only be used together with
    // kAnySharedManagedExternalPointerTagRange in this predicate. Therefore
    // it is defined in this scope.
    let kAnySharedExternalPointerTagRange =
        ExternalPointerTagRange { first: kFirstSharedExternalPointerTag, last: kLastSharedExternalPointerTag };
    kAnySharedExternalPointerTagRange.Contains_ExternalPointerTagRange(tag_range)
        || kAnySharedManagedExternalPointerTagRange.Contains_ExternalPointerTagRange(tag_range)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn IsMaybeReadOnlyExternalPointerType(tag_range: ExternalPointerTagRange) -> bool {
    kAnyMaybeReadOnlyExternalPointerTagRange.Contains_ExternalPointerTagRange(tag_range)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn IsManagedExternalPointerType(tag_range: ExternalPointerTagRange) -> bool {
    kAnyManagedResourceExternalPointerTag.Contains_ExternalPointerTagRange(tag_range)
}

#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn ExternalPointerCanBeEmpty(tag_range: ExternalPointerTagRange) -> bool {
    tag_range.Contains(kArrayBufferExtensionTag)
        || (tag_range.first <= kLastEmbedderDataTag && kFirstEmbedderDataTag <= tag_range.last)
        || kAnyInterceptorInfoExternalPointerTagRange.Contains_ExternalPointerTagRange(tag_range)
}

// The size of the virtual memory reservation for the trusted pointer table.
// As with the external pointer table, a maximum table size in combination with
// shifted indices allows omitting bounds checks.
pub const kTrustedPointerTableReservationSize: usize = (64 * MB) as usize;

// The trusted pointer handles are stored shifted to the left by this amount
// to guarantee that they are smaller than the maximum table size.
pub const kTrustedPointerHandleShift: u32 = 9;

// A null handle always references an entry that contains nullptr.
pub const kNullTrustedPointerHandle: u32 = 0;

// The byte size of an entry in the trusted pointer table.
pub const kTrustedPointerTableEntrySize: i32 = 8;

pub const kTrustedPointerTableEntrySizeLog2: i32 = 3;

// The maximum number of entries in the trusted pointer table.
pub const kMaxTrustedPointers: usize = kTrustedPointerTableReservationSize / kTrustedPointerTableEntrySize as usize;

// The size of the virtual memory reservation for the Wasm code pointer table.
// As with the other tables, a maximum table size in combination with shifted
// indices allows omitting bounds checks.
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

// *
// This class exports constants and functionality from within v8 that
// is necessary to implement inline functions in the v8 api.  Don't
// depend on functions and constants defined here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Internals {
    pub _empty: u8,
}

impl Internals {
    // These values match non-compiler-dependent values defined within
    // the implementation of v8.
    pub const kHeapObjectMapOffset: i32 = 0;

    pub const kMapInstanceTypeOffset: i32 = 1 * kApiTaggedSize + kApiInt32Size;

    pub const kStringResourceOffset: i32 = 1 * kApiTaggedSize + 2 * kApiInt32Size;

    // The resource field of an external string references a cppgc object
    // (ExternalStringResourceWrapper) which stores the resource pointer at this
    // offset.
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

    // AccessorInfo::data and InterceptorInfo::data field.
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

    // ExternalPointerTable, CppHeapPointerTable and TrustedPointerTable layout
    // guarantees.
    pub const kExternalEntityTableBasePointerOffset: i32 = 0;

    pub const kExternalEntityTableSize: i32 = 4 * kApiSystemPointerSize;

    // IsolateData layout guarantees.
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

    pub const kIsolateExternalPointerTableOffset: i32 =
        (Self::kIsolateEmbedderDataOffset as u32 + Self::kNumIsolateDataSlots * kApiSystemPointerSize as u32) as i32;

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
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Internals_StaticReadOnlyRoot {
    pub _empty: u8,
}

impl Internals_StaticReadOnlyRoot {
    // Use 0 for kStringMapLowerBound since string maps are the first maps.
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

    // Defines a range [kFirstEmbedderJSApiObjectType, kJSApiObjectTypesCount]
    // of JSApiObject instance type values that an embedder can use.
    pub const kFirstEmbedderJSApiObjectType: i32 = 0;

    #[cfg(feature = "v8")]
    pub const kLastEmbedderJSApiObjectType: i32 =
        crate::instance_types::api::kLastJSApiObjectType - crate::instance_types::api::kFirstJSApiObjectType;

    // Constants used by PropertyCallbackInfo to check if we should throw when an
    // error occurs.
    pub const kDontThrow: i32 = 0;

    pub const kThrowOnError: i32 = 1;

    pub const kInferShouldThrowMode: i32 = 2;

    // Soft limit for AdjustAmountofExternalAllocatedMemory. Trigger an
    // incremental GC once the external memory reaches this limit.
    pub const kExternalAllocationSoftLimit: usize = 64 * 1024 * 1024;

    #[inline(always)]
    pub unsafe fn HasHeapObjectTag(value: usize) -> bool {
        (value & kHeapObjectTagMask as usize) == kHeapObjectTag as usize
    }

    #[inline(always)]
    pub unsafe fn SmiValue(value: usize) -> i32 { PlatformSmiTagging::SmiToInt(value) }

    #[inline(always)]
    pub unsafe fn AddressToSmi(value: usize) -> usize {
        value.wrapping_shl((kSmiTagSize + PlatformSmiTagging::kSmiShiftSize as i32) as u32) | kSmiTag as usize
    }

    #[inline(always)]
    pub unsafe fn is_identical(obj: usize, constant: u32) -> bool { obj as u32 == constant }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn CheckInstanceMapRange(obj: usize, first_map: u32, last_map: u32) -> bool {
        let map = Self::ReadRawField_u32(obj, Self::kHeapObjectMapOffset);
        map >= first_map && map <= last_map
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn GetInstanceType(obj: usize) -> i32 {
        let map = Self::ReadTaggedPointerField(obj, Self::kHeapObjectMapOffset);
        Self::ReadRawField_u16(map, Self::kMapInstanceTypeOffset) as i32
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
        let representation: i32 = instance_type & Self::kStringRepresentationAndEncodingMask;
        representation == Self::kExternalTwoByteRepresentationTag
    }

    #[inline(always)]
    pub unsafe fn IsExternalOneByteString(instance_type: i32) -> bool {
        let representation: i32 = instance_type & Self::kStringRepresentationAndEncodingMask;
        representation == Self::kExternalOneByteRepresentationTag
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn CanHaveInternalField(instance_type: i32) -> bool {
        // Check for IsJSObject() || IsJSSpecialApiObject() || IsJSApiObject()
        instance_type == crate::instance_types::api::kJSSpecialApiObjectType
            || (instance_type as u32).wrapping_sub(crate::instance_types::api::kJSObjectType as u32)
                <= (crate::instance_types::api::kLastJSApiObjectType - crate::instance_types::api::kJSObjectType) as u32
    }

    #[inline(always)]
    pub unsafe fn GetNodeState(obj: *mut usize) -> u8 {
        let addr: *mut u8 = (obj as *mut u8).offset(Self::kNodeFlagsOffset as isize);
        *addr & Self::kNodeStateMask as u8
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn SetEmbedderData(isolate: *mut Isolate, slot: u32, data: *mut rt::c_void) {
        let addr: usize = (isolate as usize)
            .wrapping_add(Self::kIsolateEmbedderDataOffset as usize)
            .wrapping_add(slot.wrapping_mul(kApiSystemPointerSize as u32) as usize);
        *(addr as *mut *mut rt::c_void) = data;
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn GetEmbedderData(isolate: *const Isolate, slot: u32) -> *mut rt::c_void {
        let addr: usize = (isolate as usize)
            .wrapping_add(Self::kIsolateEmbedderDataOffset as usize)
            .wrapping_add(slot.wrapping_mul(kApiSystemPointerSize as u32) as usize);
        *(addr as *const *mut rt::c_void)
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn GetHandleScopeData(isolate: *mut Isolate) -> *mut HandleScopeData {
        let addr: usize = (isolate as usize).wrapping_add(Self::kIsolateHandleScopeDataOffset as usize);
        addr as *mut HandleScopeData
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn IncrementLongTasksStatsCounter(isolate: *mut Isolate) {
        let addr: usize = (isolate as usize).wrapping_add(Self::kIsolateLongTaskStatsCounterOffset as usize);
        *(addr as *mut usize) = (*(addr as *mut usize)).wrapping_add(1);
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn GetRootSlot(isolate: *mut Isolate, index: i32) -> *mut usize {
        let addr: usize = (isolate as usize)
            .wrapping_add(Self::kIsolateRootsOffset as usize)
            .wrapping_add(index.wrapping_mul(kApiSystemPointerSize) as usize);
        addr as *mut usize
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn GetRoot(isolate: *mut Isolate, index: i32) -> usize {
        let base = *((isolate as usize).wrapping_add(Self::kIsolateCageBaseOffset as usize) as *mut usize);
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

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn ReadTaggedPointerField(heap_object_ptr: usize, offset: i32) -> usize {
        let value = Self::ReadRawField_u32(heap_object_ptr, offset);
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

// A base class for backing stores, which is needed due to vagaries of
// how static casts work with std::shared_ptr.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BackingStoreBase {
    pub _empty: u8,
}

// The maximum value in enum GarbageCollectionReason, defined in heap.h.
// This is needed for histograms sampling garbage collection reasons.
pub const kGarbageCollectionReasonMaxValue: i32 = 30;

// Base class for the address block allocator compatible with standard
// containers, which registers its allocated range as strong roots.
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

// Helper functions about values contained in handles.
// A value is either an indirect pointer or a direct pointer, depending on
// whether direct local support is enabled.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueHelper {
    pub _empty: u8,
}

pub static ValueHelper_kEmpty: rt::Const<*mut usize> = rt::Const::new(std::ptr::null_mut::<usize>());

// *
// Helper functions about handles.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleHelper {
    pub _empty: u8,
}
