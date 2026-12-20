// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-internal.h

use crate::lib::iterator::{__wrap_iter, eq_wrap_iter};
use crate::lib::tree::__tree_node;
use crate::src::handles::handles::{DirectHandle, DirectHandleUnchecked};
#[cfg(feature = "v8")]
use crate::include::v8_object;
#[cfg(feature = "v8")]
use crate::include::v8_container::Array;
#[cfg(feature = "v8")]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
use crate::include::v8_local_handle::{Local, LocalUnchecked};
#[cfg(feature = "v8")]
use crate::include::v8_persistent_handle::PersistentBase;
#[cfg(feature = "v8")]
use crate::src::heap::heap::{Heap, StrongRootAllocatorUsize};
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
use crate::src::objects::string::String;
#[cfg(feature = "v8")]
use crate::src::objects::struct_::AccessorPair;
#[cfg(feature = "v8")]
use crate::src::objects::union::UnionHeapNumberBigInt;
#[cfg(feature = "v8")]
use crate::src::wasm::wasm_objects::WasmModuleObject;

pub const NULL_ADDRESS: usize = 0;

pub static NULL_ADDRESS_STATIC: rt::Const<usize> = rt::Const::new(NULL_ADDRESS);

pub const KB: i32 = 1024;

pub const MB: i32 = KB * 1024;

pub const GB: i32 = MB * 1024;

/// *
/// Configuration of tagging scheme.
pub const API_SYSTEM_POINTER_SIZE: i32 = size_of::<*mut rt::c_void>() as i32;

pub const API_INT32_SIZE: i32 = size_of::<i32>() as i32;

pub const API_SIZET_SIZE: i32 = size_of::<usize>() as i32;

/// Tag information for HeapObject.
pub const HEAP_OBJECT_TAG: i32 = 1;

pub const WEAK_HEAP_OBJECT_TAG: i32 = 3;

pub const HEAP_OBJECT_TAG_SIZE: i32 = 2;

pub const HEAP_OBJECT_TAG_MASK: isize = ((1i32 << HEAP_OBJECT_TAG_SIZE) - 1) as isize;

pub const HEAP_OBJECT_REFERENCE_TAG_MASK: isize = (1i32 << (HEAP_OBJECT_TAG_SIZE - 1)) as isize;

/// Tag information for Smi.
pub const SMI_TAG: i32 = 0;

pub const SMI_TAG_SIZE: i32 = 1;

pub const SMI_TAG_MASK: isize = ((1i32 << SMI_TAG_SIZE) - 1) as isize;

pub const INTPTR_ALL_BITS_SET: isize = -1;

pub const UINTPTR_ALL_BITS_SET: usize = INTPTR_ALL_BITS_SET as usize;

/// Smi constants for systems where tagged pointer is a 32-bit value.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmiTagging {
    pub _empty: u8,
}

pub type SmiTaggingEnum = u32;
impl SmiTagging {
    pub const SMI_SHIFT_SIZE: SmiTaggingEnum = 0;
    pub const SMI_VALUE_SIZE: SmiTaggingEnum = 31;

    pub const SMI_MIN_VALUE: isize = (UINTPTR_ALL_BITS_SET << (Self::SMI_VALUE_SIZE as i32 - 1)) as isize;

    pub const SMI_MAX_VALUE: isize = -(Self::SMI_MIN_VALUE + 1);

    #[inline(always)]
    pub unsafe fn smi_to_int(value: usize) -> i32 {
        let shift_bits = SMI_TAG_SIZE + Self::SMI_SHIFT_SIZE as i32;
        // Truncate and shift down (requires >> to be sign extending).
        value as i32 >> shift_bits
    }

    /// Same as the `intptr_t` version but works with int64_t on 32-bit builds
    /// without slowing down anything else.
    #[inline(always)]
    pub unsafe fn is_valid_smi_isize(value: isize) -> bool {
        (value as usize).wrapping_sub(Self::SMI_MIN_VALUE as usize)
            <= (Self::SMI_MAX_VALUE as usize).wrapping_sub(Self::SMI_MIN_VALUE as usize)
    }
}

pub trait IsValidSmi<T>: Sized {
    unsafe fn is_valid_smi(value: T) -> bool;
}

#[cfg(feature = "v8")]
impl IsValidSmi<i32> for SmiTagging {
    #[inline(always)]
    unsafe fn is_valid_smi(value: i32) -> bool { SmiTagging::is_valid_smi(value) }
}

#[cfg(feature = "v8")]
impl IsValidSmi<u32> for SmiTagging {
    #[inline(always)]
    unsafe fn is_valid_smi(value: u32) -> bool { SmiTagging::is_valid_smi_u32(value) }
}

impl IsValidSmi<isize> for SmiTagging {
    #[inline(always)]
    unsafe fn is_valid_smi(value: isize) -> bool { SmiTagging::is_valid_smi_isize(value) }
}

/// See v8:7703 or src/common/ptr-compr-inl.h for details about pointer
/// compression.
pub const PTR_COMPR_CAGE_RESERVATION_SIZE: usize = 1 << 32;

pub const PTR_COMPR_CAGE_BASE_ALIGNMENT: usize = 1 << 32;

pub const API_TAGGED_SIZE: i32 = API_INT32_SIZE;

#[inline]
pub unsafe fn pointer_compression_is_enabled() -> bool { API_TAGGED_SIZE != API_SYSTEM_POINTER_SIZE }

/// TODO(ishell): Consinder adding kSmiShiftBits = SMI_SHIFT_SIZE + SMI_TAG_SIZE
/// since it's used much more often than the inividual constants.
pub const SMI_SHIFT_SIZE: i32 = SmiTagging::SMI_SHIFT_SIZE as i32;

pub const SMI_VALUE_SIZE: i32 = SmiTagging::SMI_VALUE_SIZE as i32;

pub const SMI_MIN_VALUE: i32 = SmiTagging::SMI_MIN_VALUE as i32;

pub const SMI_MAX_VALUE: i32 = SmiTagging::SMI_MAX_VALUE as i32;

#[inline]
pub unsafe fn smi_values_are31_bits() -> bool { SMI_VALUE_SIZE == 31 }

#[inline]
pub unsafe fn smi_values_are32_bits() -> bool { SMI_VALUE_SIZE == 32 }

#[inline]
pub unsafe fn is64() -> bool { API_SYSTEM_POINTER_SIZE as usize == size_of::<isize>() }

#[inline(always)]
pub unsafe fn int_to_smi(value: i32) -> usize {
    ((value as usize) << (SMI_TAG_SIZE + SMI_SHIFT_SIZE)) | SMI_TAG as usize
}

/// Everywhere else use a 1TB sandbox.
/// 1 TB
pub const SANDBOX_SIZE_LOG2: usize = 40;

pub const SANDBOX_SIZE: usize = (1u64 << SANDBOX_SIZE_LOG2) as usize;

/// Required alignment of the sandbox. For simplicity, we require the
/// size of the guard regions to be a multiple of this, so that this specifies
/// the alignment of the sandbox including and excluding surrounding guard
/// regions. The alignment requirement is due to the pointer compression cage
/// being located at the start of the sandbox.
pub const SANDBOX_ALIGNMENT: usize = PTR_COMPR_CAGE_BASE_ALIGNMENT;

/// Sandboxed pointers are stored inside the heap as offset from the sandbox
/// base shifted to the left. This way, it is guaranteed that the offset is
/// smaller than the sandbox size after shifting it to the right again. This
/// constant specifies the shift amount.
pub const SANDBOXED_POINTER_SHIFT: usize = 64 - SANDBOX_SIZE_LOG2;

/// On OSes where reserving virtual memory is too expensive to reserve the
/// entire address space backing the sandbox, notably Windows pre 8.1, we create
/// a partially reserved sandbox that doesn't actually reserve most of the
/// memory, and so doesn't have the desired security properties as unrelated
/// memory allocations could end up inside of it, but which still ensures that
/// objects that should be located inside the sandbox are allocated within
/// SANDBOX_SIZE bytes from the start of the sandbox. The minimum size of the
/// region that is actually reserved for such a sandbox is specified by this
/// constant and should be big enough to contain the pointer compression cage as
/// well as the ArrayBuffer partition.
pub const SANDBOX_MINIMUM_RESERVATION_SIZE: usize = (8 * GB as u64) as usize;

const _: () = assert!(
    SANDBOX_MINIMUM_RESERVATION_SIZE > PTR_COMPR_CAGE_RESERVATION_SIZE,
    "The minimum reservation size for a sandbox must be larger than the pointer compression cage contained within it."
);

/// The maximum buffer size allowed inside the sandbox. This is mostly dependent
/// on the size of the guard regions around the sandbox: an attacker must not be
/// able to construct a buffer that appears larger than the guard regions and
/// thereby "reach out of" the sandbox.
pub const MAX_SAFE_BUFFER_SIZE_FOR_SANDBOX: usize = (32 * GB as u64 - 1) as usize;

pub const BOUNDED_SIZE_SHIFT: usize = 29;

const _: () = assert!(
    1 << (64 - BOUNDED_SIZE_SHIFT) == (MAX_SAFE_BUFFER_SIZE_FOR_SANDBOX + 1) as u64,
    "The maximum size of a BoundedSize must be synchronized with the kMaxSafeBufferSizeForSandbox"
);

pub const BOUNDED_SIZE_MASK: usize = ((1u64 << (64 - BOUNDED_SIZE_SHIFT)) - 1) as usize;

/// Size of the guard regions surrounding the sandbox. This assumes a worst-case
/// scenario of a 32-bit unsigned index used to access an array of 64-bit values
/// with an additional 32GB (bounded size) offset. In particular, accesses to
/// TypedArrays are effectively computed as
/// `entry_pointer = array->base + array->offset + index * array->element_size`.
/// See also https://crbug.com/40070746 for more details.
pub const SANDBOX_GUARD_REGION_SIZE: usize = (32 * GB as u64 + (MAX_SAFE_BUFFER_SIZE_FOR_SANDBOX + 1) as u64) as usize;

const _: () = assert!(
    SANDBOX_GUARD_REGION_SIZE % SANDBOX_ALIGNMENT == 0,
    "The size of the guard regions around the sandbox must be a multiple of its required alignment."
);

const _: () = assert!(
    MAX_SAFE_BUFFER_SIZE_FOR_SANDBOX <= SANDBOX_GUARD_REGION_SIZE,
    "The maximum allowed buffer size must not be larger than the sandbox's guard regions"
);

/// Worst-case, we need 8 (max element size) * 32GB (max ArrayBuffer size) +
/// 32GB (additional bounded size offset for TypedArray access).
pub const ADDITIONAL_TRAILING_GUARD_REGION_SIZE: usize = (288 * GB as u64 - SANDBOX_GUARD_REGION_SIZE as u64) as usize;

pub const REQUIRES_TYPED_ARRAY_ACCESS_MASKS: bool = ADDITIONAL_TRAILING_GUARD_REGION_SIZE == 0;

pub const EXTERNAL_POINTER_TABLE_RESERVATION_SIZE: usize = (512 * MB) as usize;

pub const EXTERNAL_POINTER_INDEX_SHIFT: u32 = 6;

/// The byte size of an entry in an external pointer table.
pub const EXTERNAL_POINTER_TABLE_ENTRY_SIZE: i32 = 8;

pub const EXTERNAL_POINTER_TABLE_ENTRY_SIZE_LOG2: i32 = 3;

/// The maximum number of entries in an external pointer table.
pub const MAX_EXTERNAL_POINTERS: usize =
    EXTERNAL_POINTER_TABLE_RESERVATION_SIZE / EXTERNAL_POINTER_TABLE_ENTRY_SIZE as usize;

const _: () = assert!(
    (1i32 << (32 - EXTERNAL_POINTER_INDEX_SHIFT)) as usize == MAX_EXTERNAL_POINTERS,
    "kExternalPointerTableReservationSize and kExternalPointerIndexShift don't match"
);

pub const EXTERNAL_POINTER_MARK_BIT: usize = 1 << 56;

pub const EXTERNAL_POINTER_TAG_SHIFT: usize = 57;

pub const EXTERNAL_POINTER_TAG_MASK: usize = 0xfe00000000000000;

pub const EXTERNAL_POINTER_PAYLOAD_MASK: usize = 0x00ffffffffffffff;

pub const EXTERNAL_POINTER_SHIFTED_TAG_MASK: usize = EXTERNAL_POINTER_TAG_MASK >> EXTERNAL_POINTER_TAG_SHIFT;

const _: () = assert!(EXTERNAL_POINTER_SHIFTED_TAG_MASK << EXTERNAL_POINTER_TAG_SHIFT == EXTERNAL_POINTER_TAG_MASK);

pub const NULL_EXTERNAL_POINTER: u32 = 0;

pub static NULL_EXTERNAL_POINTER_STATIC: rt::Const<u32> = rt::Const::new(NULL_EXTERNAL_POINTER);

pub const NULL_EXTERNAL_POINTER_HANDLE: u32 = 0;

pub const NULL_CPP_HEAP_POINTER: u32 = 0;

pub static NULL_CPP_HEAP_POINTER_STATIC: rt::Const<u32> = rt::Const::new(NULL_CPP_HEAP_POINTER);

pub const NULL_CPP_HEAP_POINTER_HANDLE: u32 = 0;

pub const CPP_HEAP_POINTER_MARK_BIT: usize = 1;

pub const CPP_HEAP_POINTER_TAG_SHIFT: usize = 1;

pub const CPP_HEAP_POINTER_PAYLOAD_SHIFT: usize = 16;

pub const CPP_HEAP_POINTER_TAG_MASK: usize = (((1u64 << (CPP_HEAP_POINTER_PAYLOAD_SHIFT - CPP_HEAP_POINTER_TAG_SHIFT))
    - 1)
    << CPP_HEAP_POINTER_TAG_SHIFT) as usize;

/// CppHeapPointers use a dedicated pointer table. These constants control the
/// size and layout of the table. See the corresponding constants for the
/// external pointer table for further details.
pub const CPP_HEAP_POINTER_TABLE_RESERVATION_SIZE: usize = EXTERNAL_POINTER_TABLE_RESERVATION_SIZE;

pub const CPP_HEAP_POINTER_INDEX_SHIFT: u32 = EXTERNAL_POINTER_INDEX_SHIFT;

pub const CPP_HEAP_POINTER_TABLE_ENTRY_SIZE: i32 = 8;

pub const MAX_CPP_HEAP_POINTERS: usize =
    CPP_HEAP_POINTER_TABLE_RESERVATION_SIZE / CPP_HEAP_POINTER_TABLE_ENTRY_SIZE as usize;

const _: () = assert!(
    (1i32 << (32 - CPP_HEAP_POINTER_INDEX_SHIFT)) as usize == MAX_CPP_HEAP_POINTERS,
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
/// runtime_abort from generated code or similar.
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
    pub unsafe fn with_last(first: u16, last: u16) -> Self { Self { first, last } }

    /// Construct a tag range consisting of a single tag.
    ///
    /// A single tag is always implicitly convertible to a tag range. This greatly
    /// increases readability as most of the time, the exact tag of a field is
    /// known and so no tag range needs to explicitly be created for it.
    #[inline]
    pub unsafe fn new(tag: u16) -> Self { Self { first: tag, last: tag } }

    /// A tag range is considered empty if it only contains the null tag.
    #[inline]
    pub unsafe fn is_empty(self) -> bool { self.first == 0 && self.last == 0 }

    #[inline]
    pub unsafe fn size(self) -> usize {
        if self.is_empty() { 0 } else { (self.last as i32 - self.first as i32 + 1) as usize }
    }

    #[inline]
    pub unsafe fn contains(self, tag: u16) -> bool {
        // Need to perform the math with uint32_t. Otherwise, the uint16_ts would
        // be promoted to (signed) int, allowing the compiler to (wrongly) assume
        // that an underflow cannot happen as that would be undefined behavior.
        (tag as u32).wrapping_sub(self.first as u32) <= (self.last as u32).wrapping_sub(self.first as u32)
    }

    #[inline]
    pub unsafe fn contains_2(self, tag_range: Self) -> bool {
        tag_range.first >= self.first && tag_range.last <= self.last
    }

    #[inline]
    pub unsafe fn eq(self, other: Self) -> bool { self.first == other.first && self.last == other.last }

    #[inline]
    pub unsafe fn hash_value(self) -> usize { ((self.first as usize) << 16) | self.last as usize }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ManagedTypeId {
    BackingStore,
    TestDeleteCounter,
    TestDeleteNative,
    WasmStreaming,
    WasmFuncData,
    WasmManagedData,
    WasmNativeModule,
    IcuBreakIteratorWithText,
    TemporalDuration,
    TemporalInstant,
    TemporalPlainDate,
    TemporalPlainTime,
    TemporalPlainDateTime,
    TemporalPlainYearMonth,
    TemporalPlainMonthDay,
    TemporalZonedDateTime,
    DisplayNamesInternal,
    PluralRulesInternal,
    D8Worker,
    D8ModuleEmbedderData,
    D8AsyncHooksWrap,
    CodeCacheForTesting,
}

impl ManagedTypeId {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn managed_type_id(number: u32) -> Self {
        if !matches!(number, 0..=21) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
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
pub const FIRST_EXTERNAL_POINTER_TAG: ExternalPointerTag = 0;
pub const EXTERNAL_POINTER_NULL_TAG: ExternalPointerTag = 0;
// When adding new tags, please ensure that the code using these tags is
// "substitution-safe", i.e. still operate safely if external pointers of the
// same type are swapped by an attacker. See comment above for more details.

/// Shared external pointers are owned by the shared Isolate and stored in the
/// shared external pointer table associated with that Isolate, where they can
/// be accessed from multiple threads at the same time. The objects referenced
/// in this way must therefore always be thread-safe.
pub const FIRST_SHARED_EXTERNAL_POINTER_TAG: ExternalPointerTag = 1;
pub const EXTERNAL_STRING_RESOURCE_DATA_TAG: ExternalPointerTag = FIRST_SHARED_EXTERNAL_POINTER_TAG;
pub const LAST_SHARED_EXTERNAL_POINTER_TAG: ExternalPointerTag = EXTERNAL_STRING_RESOURCE_DATA_TAG;
/// External pointers using these tags are kept in a per-Isolate external
/// pointer table and can only be accessed when this Isolate is active.
pub const NATIVE_CONTEXT_MICROTASK_QUEUE_TAG: ExternalPointerTag = LAST_SHARED_EXTERNAL_POINTER_TAG + 1;
/// Placeholders for embedder data.
pub const FIRST_EMBEDDER_DATA_TAG: ExternalPointerTag = NATIVE_CONTEXT_MICROTASK_QUEUE_TAG + 1;
pub const LAST_EMBEDDER_DATA_TAG: ExternalPointerTag = FIRST_EMBEDDER_DATA_TAG.wrapping_add(15).wrapping_sub(1);
/// Placeholders for pointers store in v8::External.
pub const FIRST_EXTERNAL_TYPE_TAG: ExternalPointerTag = LAST_EMBEDDER_DATA_TAG + 1;
pub const LAST_EXTERNAL_TYPE_TAG: ExternalPointerTag = FIRST_EXTERNAL_TYPE_TAG.wrapping_add(40).wrapping_sub(1);
/// This tag is used when a fast-api callback as a parameter of type
/// `POINTER`. The V8 fast API is only able to use this generic tag, and is
/// therefore not supposed to be used in Chrome.
pub const FAST_API_EXTERNAL_TYPE_TAG: ExternalPointerTag = LAST_EXTERNAL_TYPE_TAG;
pub const FIRST_MAYBE_READ_ONLY_EXTERNAL_POINTER_TAG: ExternalPointerTag = FAST_API_EXTERNAL_TYPE_TAG + 1;
pub const FUNCTION_TEMPLATE_INFO_CALLBACK_TAG: ExternalPointerTag = FIRST_MAYBE_READ_ONLY_EXTERNAL_POINTER_TAG;
pub const ACCESSOR_INFO_GETTER_TAG: ExternalPointerTag = FUNCTION_TEMPLATE_INFO_CALLBACK_TAG + 1;
pub const ACCESSOR_INFO_SETTER_TAG: ExternalPointerTag = ACCESSOR_INFO_GETTER_TAG + 1;
/// InterceptorInfo external pointers.
pub const FIRST_INTERCEPTOR_INFO_EXTERNAL_POINTER_TAG: ExternalPointerTag = ACCESSOR_INFO_SETTER_TAG + 1;
pub const API_NAMED_PROPERTY_QUERY_CALLBACK_TAG: ExternalPointerTag = FIRST_INTERCEPTOR_INFO_EXTERNAL_POINTER_TAG;
pub const API_NAMED_PROPERTY_GETTER_CALLBACK_TAG: ExternalPointerTag = API_NAMED_PROPERTY_QUERY_CALLBACK_TAG + 1;
pub const API_NAMED_PROPERTY_SETTER_CALLBACK_TAG: ExternalPointerTag = API_NAMED_PROPERTY_GETTER_CALLBACK_TAG + 1;
pub const API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG: ExternalPointerTag = API_NAMED_PROPERTY_SETTER_CALLBACK_TAG + 1;
pub const API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG: ExternalPointerTag = API_NAMED_PROPERTY_DESCRIPTOR_CALLBACK_TAG + 1;
pub const API_NAMED_PROPERTY_DELETER_CALLBACK_TAG: ExternalPointerTag = API_NAMED_PROPERTY_DEFINER_CALLBACK_TAG + 1;
pub const API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG: ExternalPointerTag = API_NAMED_PROPERTY_DELETER_CALLBACK_TAG + 1;
pub const API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG: ExternalPointerTag = API_NAMED_PROPERTY_ENUMERATOR_CALLBACK_TAG + 1;
pub const API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG: ExternalPointerTag = API_INDEXED_PROPERTY_QUERY_CALLBACK_TAG + 1;
pub const API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG: ExternalPointerTag = API_INDEXED_PROPERTY_GETTER_CALLBACK_TAG + 1;
pub const API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG: ExternalPointerTag =
    API_INDEXED_PROPERTY_SETTER_CALLBACK_TAG + 1;
pub const API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG: ExternalPointerTag =
    API_INDEXED_PROPERTY_DESCRIPTOR_CALLBACK_TAG + 1;
pub const API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG: ExternalPointerTag = API_INDEXED_PROPERTY_DEFINER_CALLBACK_TAG + 1;
pub const API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG: ExternalPointerTag =
    API_INDEXED_PROPERTY_DELETER_CALLBACK_TAG + 1;
pub const API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG: ExternalPointerTag =
    API_INDEXED_PROPERTY_ENUMERATOR_CALLBACK_TAG + 1;
pub const API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG: ExternalPointerTag =
    API_INDEXED_PROPERTY_INDEX_OF_CALLBACK_TAG + 1;
pub const LAST_INTERCEPTOR_INFO_EXTERNAL_POINTER_TAG: ExternalPointerTag =
    API_INDEXED_PROPERTY_ITERABLE_TO_LIST_CALLBACK_TAG;
pub const LAST_MAYBE_READ_ONLY_EXTERNAL_POINTER_TAG: ExternalPointerTag = LAST_INTERCEPTOR_INFO_EXTERNAL_POINTER_TAG;
pub const GENERIC_FOREIGN_TAG: ExternalPointerTag = LAST_MAYBE_READ_ONLY_EXTERNAL_POINTER_TAG + 1;
pub const API_ACCESS_CHECK_CALLBACK_TAG: ExternalPointerTag = GENERIC_FOREIGN_TAG + 1;
pub const API_ABORT_SCRIPT_EXECUTION_CALLBACK_TAG: ExternalPointerTag = API_ACCESS_CHECK_CALLBACK_TAG + 1;
pub const API_TEMPORAL_HOST_SYSTEM_UTC_EPOCH_NANOSECONDS_CALLBACK_TAG: ExternalPointerTag =
    API_ABORT_SCRIPT_EXECUTION_CALLBACK_TAG + 1;
pub const C_FUNCTION_TAG: ExternalPointerTag = API_TEMPORAL_HOST_SYSTEM_UTC_EPOCH_NANOSECONDS_CALLBACK_TAG + 1;
pub const SYNTHETIC_MODULE_TAG: ExternalPointerTag = C_FUNCTION_TAG + 1;
pub const MICROTASK_CALLBACK_TAG: ExternalPointerTag = SYNTHETIC_MODULE_TAG + 1;
pub const MICROTASK_CALLBACK_DATA_TAG: ExternalPointerTag = MICROTASK_CALLBACK_TAG + 1;
pub const MESSAGE_LISTENER_TAG: ExternalPointerTag = MICROTASK_CALLBACK_DATA_TAG + 1;
pub const WAITER_QUEUE_FOREIGN_TAG: ExternalPointerTag = MESSAGE_LISTENER_TAG + 1;
pub const WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG: ExternalPointerTag = WAITER_QUEUE_FOREIGN_TAG + 1;
pub const ICU_BREAK_ITERATOR_TAG: ExternalPointerTag = WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG + 1;
pub const ICU_LIST_FORMATTER_TAG: ExternalPointerTag = ICU_BREAK_ITERATOR_TAG + 1;
pub const ICU_LOCALE_TAG: ExternalPointerTag = ICU_LIST_FORMATTER_TAG + 1;
pub const ICU_SIMPLE_DATE_FORMAT_TAG: ExternalPointerTag = ICU_LOCALE_TAG + 1;
pub const ICU_DATE_INTERVAL_FORMAT_TAG: ExternalPointerTag = ICU_SIMPLE_DATE_FORMAT_TAG + 1;
pub const ICU_RELATIVE_DATE_TIME_FORMATTER_TAG: ExternalPointerTag = ICU_DATE_INTERVAL_FORMAT_TAG + 1;
pub const ICU_LOCALIZED_NUMBER_FORMATTER_TAG: ExternalPointerTag = ICU_RELATIVE_DATE_TIME_FORMATTER_TAG + 1;
pub const ICU_COLLATOR_TAG: ExternalPointerTag = ICU_LOCALIZED_NUMBER_FORMATTER_TAG + 1;
/// External resources whose lifetime is tied to their entry in the
/// external pointer table but which are not referenced via a Managed
pub const WASM_STACK_MEMORY_TAG: ExternalPointerTag = ICU_COLLATOR_TAG + 1;
pub const ARRAY_BUFFER_EXTENSION_TAG: ExternalPointerTag = WASM_STACK_MEMORY_TAG + 1;
pub const LAST_MANAGED_RESOURCE_TAG: ExternalPointerTag = ARRAY_BUFFER_EXTENSION_TAG;
pub const EXTERNAL_POINTER_ZAPPED_ENTRY_TAG: ExternalPointerTag = 0x7d;
pub const EXTERNAL_POINTER_EVACUATION_ENTRY_TAG: ExternalPointerTag = 0x7e;
pub const EXTERNAL_POINTER_FREE_ENTRY_TAG: ExternalPointerTag = 0x7f;
/// The tags are limited to 7 bits, so the last tag is 0x7f.
pub const LAST_EXTERNAL_POINTER_TAG: ExternalPointerTag = 0x7f;

// All tags must fit into the 7 tag bits of an external pointer table entry.
const _: () = assert!(LAST_EXTERNAL_POINTER_TAG as i32 <= 0x7f);

#[inline]
pub unsafe fn to_string(tag: ExternalPointerTag) -> *const i8 {
    match tag {
        GENERIC_FOREIGN_TAG => c"GenericForeignTag".as_ptr(),
        API_ACCESS_CHECK_CALLBACK_TAG => c"ApiAccessCheckCallbackTag".as_ptr(),
        API_ABORT_SCRIPT_EXECUTION_CALLBACK_TAG => c"ApiAbortScriptExecutionCallbackTag".as_ptr(),
        API_TEMPORAL_HOST_SYSTEM_UTC_EPOCH_NANOSECONDS_CALLBACK_TAG => {
            c"ApiTemporalHostSystemUTCEpochNanosecondsCallbackTag".as_ptr()
        }
        C_FUNCTION_TAG => c"CFunctionTag".as_ptr(),
        SYNTHETIC_MODULE_TAG => c"SyntheticModuleTag".as_ptr(),
        MICROTASK_CALLBACK_TAG => c"MicrotaskCallbackTag".as_ptr(),
        MICROTASK_CALLBACK_DATA_TAG => c"MicrotaskCallbackDataTag".as_ptr(),
        MESSAGE_LISTENER_TAG => c"MessageListenerTag".as_ptr(),
        WAITER_QUEUE_FOREIGN_TAG => c"WaiterQueueForeignTag".as_ptr(),
        WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG => c"WasmFutexManagedObjectWaitListTag".as_ptr(),
        ICU_BREAK_ITERATOR_TAG => c"IcuBreakIteratorTag".as_ptr(),
        ICU_LIST_FORMATTER_TAG => c"IcuListFormatterTag".as_ptr(),
        ICU_LOCALE_TAG => c"IcuLocaleTag".as_ptr(),
        ICU_SIMPLE_DATE_FORMAT_TAG => c"IcuSimpleDateFormatTag".as_ptr(),
        ICU_DATE_INTERVAL_FORMAT_TAG => c"IcuDateIntervalFormatTag".as_ptr(),
        ICU_RELATIVE_DATE_TIME_FORMATTER_TAG => c"IcuRelativeDateTimeFormatterTag".as_ptr(),
        ICU_LOCALIZED_NUMBER_FORMATTER_TAG => c"IcuLocalizedNumberFormatterTag".as_ptr(),
        ICU_COLLATOR_TAG => c"IcuCollatorTag".as_ptr(),
        _ => c"Unknown tag".as_ptr(),
    }
}

#[cfg(feature = "v8")]
pub const ANY_EXTERNAL_POINTER_TAG_RANGE: TagRange =
    TagRange { first: FIRST_EXTERNAL_POINTER_TAG, last: LAST_EXTERNAL_POINTER_TAG };

pub const FIRST_FOREIGN_EXTERNAL_POINTER_TAG: ExternalPointerTag = GENERIC_FOREIGN_TAG;

pub const LAST_FOREIGN_EXTERNAL_POINTER_TAG: ExternalPointerTag = ICU_COLLATOR_TAG;

#[cfg(feature = "v8")]
pub const ANY_FOREIGN_EXTERNAL_POINTER_TAG_RANGE: TagRange =
    TagRange { first: FIRST_FOREIGN_EXTERNAL_POINTER_TAG, last: LAST_FOREIGN_EXTERNAL_POINTER_TAG };

#[cfg(feature = "v8")]
pub const ANY_INTERCEPTOR_INFO_EXTERNAL_POINTER_TAG_RANGE: TagRange =
    TagRange { first: FIRST_INTERCEPTOR_INFO_EXTERNAL_POINTER_TAG, last: LAST_INTERCEPTOR_INFO_EXTERNAL_POINTER_TAG };

pub const FIRST_MANAGED_EXTERNAL_POINTER_TAG: ExternalPointerTag = WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG;

pub const LAST_MANAGED_EXTERNAL_POINTER_TAG: ExternalPointerTag = ICU_COLLATOR_TAG;

#[cfg(feature = "v8")]
pub const ANY_MANAGED_EXTERNAL_POINTER_TAG_RANGE: TagRange =
    TagRange { first: FIRST_MANAGED_EXTERNAL_POINTER_TAG, last: LAST_MANAGED_EXTERNAL_POINTER_TAG };

#[cfg(feature = "v8")]
pub const ANY_MAYBE_READ_ONLY_EXTERNAL_POINTER_TAG_RANGE: TagRange =
    TagRange { first: FIRST_MAYBE_READ_ONLY_EXTERNAL_POINTER_TAG, last: LAST_MAYBE_READ_ONLY_EXTERNAL_POINTER_TAG };

pub const FIRST_MANAGED_RESOURCE_TAG: ExternalPointerTag = WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG;

/// LAST_MANAGED_RESOURCE_TAG defined in the enum.
#[cfg(feature = "v8")]
pub const ANY_MANAGED_RESOURCE_EXTERNAL_POINTER_TAG: TagRange =
    TagRange { first: FIRST_MANAGED_RESOURCE_TAG, last: LAST_MANAGED_RESOURCE_TAG };

pub const FIRST_SHARED_MANAGED_EXTERNAL_POINTER_TAG: ExternalPointerTag = WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG;

pub const LAST_SHARED_MANAGED_EXTERNAL_POINTER_TAG: ExternalPointerTag = WASM_FUTEX_MANAGED_OBJECT_WAIT_LIST_TAG;

#[cfg(feature = "v8")]
pub const ANY_SHARED_MANAGED_EXTERNAL_POINTER_TAG_RANGE: TagRange =
    TagRange { first: FIRST_SHARED_MANAGED_EXTERNAL_POINTER_TAG, last: LAST_SHARED_MANAGED_EXTERNAL_POINTER_TAG };

/// True if the external pointer must be accessed from the shared isolate's
/// external pointer table.
#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_shared_external_pointer_type(tag_range: TagRange) -> bool {
    // This range should only be used together with
    // ANY_SHARED_MANAGED_EXTERNAL_POINTER_TAG_RANGE in this predicate. Therefore
    // it is defined in this scope.
    let any_shared_external_pointer_tag_range =
        TagRange { first: FIRST_SHARED_EXTERNAL_POINTER_TAG, last: LAST_SHARED_EXTERNAL_POINTER_TAG };
    any_shared_external_pointer_tag_range.contains_2(tag_range)
        || ANY_SHARED_MANAGED_EXTERNAL_POINTER_TAG_RANGE.contains_2(tag_range)
}

/// True if the external pointer may live in a read-only object, in which case
/// the table entry will be in the shared read-only segment of the external
/// pointer table.
#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_maybe_read_only_external_pointer_type(tag_range: TagRange) -> bool {
    ANY_MAYBE_READ_ONLY_EXTERNAL_POINTER_TAG_RANGE.contains_2(tag_range)
}

/// True if the external pointer references an external object whose lifetime is
/// tied to the entry in the external pointer table.
/// In this case, the entry in the ExternalPointerTable always points to an
/// object derived from ExternalPointerTable::ManagedResource.
#[cfg(feature = "v8")]
#[inline(always)]
pub unsafe fn is_managed_external_pointer_type(tag_range: TagRange) -> bool {
    ANY_MANAGED_RESOURCE_EXTERNAL_POINTER_TAG.contains_2(tag_range)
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
pub unsafe fn external_pointer_can_be_empty(tag_range: TagRange) -> bool {
    tag_range.contains(ARRAY_BUFFER_EXTENSION_TAG)
        || (tag_range.first <= LAST_EMBEDDER_DATA_TAG && FIRST_EMBEDDER_DATA_TAG <= tag_range.last)
        || ANY_INTERCEPTOR_INFO_EXTERNAL_POINTER_TAG_RANGE.contains_2(tag_range)
}

/// The size of the virtual memory reservation for the trusted pointer table.
/// As with the external pointer table, a maximum table size in combination with
/// shifted indices allows omitting bounds checks.
pub const TRUSTED_POINTER_TABLE_RESERVATION_SIZE: usize = (64 * MB) as usize;

/// The trusted pointer handles are stored shifted to the left by this amount
/// to guarantee that they are smaller than the maximum table size.
pub const TRUSTED_POINTER_HANDLE_SHIFT: u32 = 9;

/// A null handle always references an entry that contains nullptr.
pub const NULL_TRUSTED_POINTER_HANDLE: u32 = 0;

/// The byte size of an entry in the trusted pointer table.
pub const TRUSTED_POINTER_TABLE_ENTRY_SIZE: i32 = 8;

pub const TRUSTED_POINTER_TABLE_ENTRY_SIZE_LOG2: i32 = 3;

/// The maximum number of entries in the trusted pointer table.
pub const MAX_TRUSTED_POINTERS: usize =
    TRUSTED_POINTER_TABLE_RESERVATION_SIZE / TRUSTED_POINTER_TABLE_ENTRY_SIZE as usize;

const _: () = assert!(
    (1i32 << (32 - TRUSTED_POINTER_HANDLE_SHIFT)) as usize == MAX_TRUSTED_POINTERS,
    "kTrustedPointerTableReservationSize and kTrustedPointerHandleShift don't match"
);

/// The size of the virtual memory reservation for the Wasm code pointer table.
/// As with the other tables, a maximum table size in combination with shifted
/// indices allows omitting bounds checks.
pub const WASM_CODE_POINTER_TABLE_RESERVATION_SIZE: usize = (128 * MB) as usize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HandleScopeData {
    pub next: *mut usize,
    pub limit: *mut usize,
    pub level_: i32,
    pub sealed_level: i32,
}

impl HandleScopeData {
    pub const SIZE_IN_BYTES: u32 = (2 * API_SYSTEM_POINTER_SIZE + 2 * API_INT32_SIZE) as u32;

    #[inline]
    pub unsafe fn initialize(this: *mut Self) {
        (*this).limit = std::ptr::null_mut::<usize>();
        (*this).next = std::ptr::null_mut::<usize>();
        (*this).level_ = 0;
        (*this).sealed_level = 0;
    }
}

const _: () = assert!(HandleScopeData::SIZE_IN_BYTES as usize == size_of::<HandleScopeData>());

/// *
/// This class exports constants and functionality from within v8 that
/// is necessary to implement inline functions in the v8 api.  Don't
/// depend on functions and constants defined here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Internals {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticReadOnlyRoot {
    pub _empty: u8,
}

impl StaticReadOnlyRoot {
    /// Use 0 for STRING_MAP_LOWER_BOUND since string maps are the first maps.
    pub const STRING_MAP_LOWER_BOUND: u32 = 0;
}

impl Internals {
    /// These values match non-compiler-dependent values defined within
    /// the implementation of v8.
    pub const HEAP_OBJECT_MAP_OFFSET: i32 = 0;

    pub const MAP_INSTANCE_TYPE_OFFSET: i32 = 1 * API_TAGGED_SIZE + API_INT32_SIZE;

    pub const STRING_RESOURCE_OFFSET: i32 = 1 * API_TAGGED_SIZE + 2 * API_INT32_SIZE;

    /// The resource field of an external string references a cppgc object
    /// (ExternalStringResourceWrapper) which stores the resource pointer at this
    /// offset.
    pub const EXTERNAL_STRING_RESOURCE_WRAPPER_RESOURCE_OFFSET: i32 = 0;

    pub const JS_OBJECT_HEADER_SIZE: i32 = 3 * API_TAGGED_SIZE;

    pub const JSAPI_OBJECT_WITH_EMBEDDER_SLOTS_HEADER_SIZE: i32 = Self::JS_OBJECT_HEADER_SIZE + API_INT32_SIZE;

    pub const EMBEDDER_DATA_ARRAY_HEADER_SIZE: i32 = 2 * API_TAGGED_SIZE;

    pub const EMBEDDER_DATA_SLOT_SIZE: i32 = 2 * API_TAGGED_SIZE;

    pub const EMBEDDER_DATA_SLOT_CPP_HEAP_POINTER_OFFSET: i32 = API_TAGGED_SIZE;

    pub const NATIVE_CONTEXT_EMBEDDER_DATA_OFFSET: i32 = 6 * API_TAGGED_SIZE;

    pub const STRING_REPRESENTATION_AND_ENCODING_MASK: i32 = 0x0f;

    pub const STRING_ENCODING_MASK: i32 = 8;

    pub const EXTERNAL_TWO_BYTE_REPRESENTATION_TAG: i32 = 2;

    pub const EXTERNAL_ONE_BYTE_REPRESENTATION_TAG: i32 = 0x0a;

    /// AccessorInfo::data and InterceptorInfo::data field.
    pub const CALLBACK_INFO_DATA_OFFSET: i32 = 1 * API_TAGGED_SIZE;

    pub const NUM_ISOLATE_DATA_SLOTS: u32 = 4;

    pub const STACK_GUARD_SIZE: i32 = 8 * API_SYSTEM_POINTER_SIZE;

    pub const NUMBER_OF_BOOLEAN_FLAGS: i32 = 6;

    pub const ERROR_MESSAGE_PARAM_SIZE: i32 = 1;

    pub const TABLES_ALIGNMENT_PADDING_SIZE: i32 = 1;

    pub const REGEXP_STATIC_RESULT_OFFSETS_VECTOR_SIZE: i32 = API_SYSTEM_POINTER_SIZE;

    pub const BUILTIN_TIER0_ENTRY_TABLE_SIZE: i32 = 7 * API_SYSTEM_POINTER_SIZE;

    pub const BUILTIN_TIER0_TABLE_SIZE: i32 = 7 * API_SYSTEM_POINTER_SIZE;

    pub const LINEAR_ALLOCATION_AREA_SIZE: i32 = 3 * API_SYSTEM_POINTER_SIZE;

    pub const THREAD_LOCAL_TOP_SIZE: i32 = 28 * API_SYSTEM_POINTER_SIZE;

    pub const HANDLE_SCOPE_DATA_SIZE: i32 = 2 * API_SYSTEM_POINTER_SIZE + 2 * API_INT32_SIZE;

    pub const HANDLE_SCOPE_IMPLEMENTER_SIZE: i32 = 11 * API_SYSTEM_POINTER_SIZE + Self::HANDLE_SCOPE_DATA_SIZE;

    /// ExternalPointerTable, CppHeapPointerTable and TrustedPointerTable layout
    /// guarantees.
    pub const EXTERNAL_ENTITY_TABLE_BASE_POINTER_OFFSET: i32 = 0;

    pub const EXTERNAL_ENTITY_TABLE_SIZE: i32 = 4 * API_SYSTEM_POINTER_SIZE;

    /// IsolateData layout guarantees.
    pub const ISOLATE_CAGE_BASE_OFFSET: i32 = 0;

    pub const ISOLATE_STACK_GUARD_OFFSET: i32 = Self::ISOLATE_CAGE_BASE_OFFSET + API_SYSTEM_POINTER_SIZE;

    pub const VARIOUS_BOOLEAN_FLAGS_OFFSET: i32 = Self::ISOLATE_STACK_GUARD_OFFSET + Self::STACK_GUARD_SIZE;

    pub const ERROR_MESSAGE_PARAM_OFFSET: i32 = Self::VARIOUS_BOOLEAN_FLAGS_OFFSET + Self::NUMBER_OF_BOOLEAN_FLAGS;

    pub const BUILTIN_TIER0_ENTRY_TABLE_OFFSET: i32 = Self::ERROR_MESSAGE_PARAM_OFFSET
        + Self::ERROR_MESSAGE_PARAM_SIZE
        + Self::TABLES_ALIGNMENT_PADDING_SIZE
        + Self::REGEXP_STATIC_RESULT_OFFSETS_VECTOR_SIZE;

    pub const BUILTIN_TIER0_TABLE_OFFSET: i32 =
        Self::BUILTIN_TIER0_ENTRY_TABLE_OFFSET + Self::BUILTIN_TIER0_ENTRY_TABLE_SIZE;

    pub const NEW_ALLOCATION_INFO_OFFSET: i32 = Self::BUILTIN_TIER0_TABLE_OFFSET + Self::BUILTIN_TIER0_TABLE_SIZE;

    pub const OLD_ALLOCATION_INFO_OFFSET: i32 = Self::NEW_ALLOCATION_INFO_OFFSET + Self::LINEAR_ALLOCATION_AREA_SIZE;

    pub const LAST_YOUNG_ALLOCATION_OFFSET: i32 = Self::OLD_ALLOCATION_INFO_OFFSET + API_SYSTEM_POINTER_SIZE;

    pub const FAST_C_CALL_ALIGNMENT_PADDING_SIZE: i32 =
        if API_SYSTEM_POINTER_SIZE == 8 { 5 * API_SYSTEM_POINTER_SIZE } else { 1 * API_SYSTEM_POINTER_SIZE };

    pub const ISOLATE_FAST_C_CALL_CALLER_PC_OFFSET: i32 = Self::LAST_YOUNG_ALLOCATION_OFFSET
        + Self::LINEAR_ALLOCATION_AREA_SIZE
        + Self::FAST_C_CALL_ALIGNMENT_PADDING_SIZE;

    pub const ISOLATE_FAST_C_CALL_CALLER_FP_OFFSET: i32 =
        Self::ISOLATE_FAST_C_CALL_CALLER_PC_OFFSET + API_SYSTEM_POINTER_SIZE;

    pub const ISOLATE_FAST_API_CALL_TARGET_OFFSET: i32 =
        Self::ISOLATE_FAST_C_CALL_CALLER_FP_OFFSET + API_SYSTEM_POINTER_SIZE;

    pub const ISOLATE_LONG_TASK_STATS_COUNTER_OFFSET: i32 =
        Self::ISOLATE_FAST_API_CALL_TARGET_OFFSET + API_SYSTEM_POINTER_SIZE;

    pub const ISOLATE_THREAD_LOCAL_TOP_OFFSET: i32 = Self::ISOLATE_LONG_TASK_STATS_COUNTER_OFFSET + API_SIZET_SIZE;

    pub const ISOLATE_HANDLE_SCOPE_DATA_OFFSET: i32 =
        Self::ISOLATE_THREAD_LOCAL_TOP_OFFSET + Self::THREAD_LOCAL_TOP_SIZE;

    pub const ISOLATE_HANDLE_SCOPE_IMPLEMENTER_OFFSET: i32 =
        Self::ISOLATE_HANDLE_SCOPE_DATA_OFFSET + Self::HANDLE_SCOPE_DATA_SIZE;

    pub const ISOLATE_EMBEDDER_DATA_OFFSET: i32 =
        Self::ISOLATE_HANDLE_SCOPE_IMPLEMENTER_OFFSET + Self::HANDLE_SCOPE_IMPLEMENTER_SIZE;

    pub const ISOLATE_EXTERNAL_POINTER_TABLE_OFFSET: i32 = Self::ISOLATE_EMBEDDER_DATA_OFFSET
        .wrapping_add((Self::NUM_ISOLATE_DATA_SLOTS as i32).wrapping_mul(API_SYSTEM_POINTER_SIZE));

    pub const ISOLATE_SHARED_EXTERNAL_POINTER_TABLE_ADDRESS_OFFSET: i32 =
        Self::ISOLATE_EXTERNAL_POINTER_TABLE_OFFSET + Self::EXTERNAL_ENTITY_TABLE_SIZE;

    pub const ISOLATE_CPP_HEAP_POINTER_TABLE_OFFSET: i32 =
        Self::ISOLATE_SHARED_EXTERNAL_POINTER_TABLE_ADDRESS_OFFSET + API_SYSTEM_POINTER_SIZE;

    pub const ISOLATE_TRUSTED_CAGE_BASE_OFFSET: i32 =
        Self::ISOLATE_CPP_HEAP_POINTER_TABLE_OFFSET + Self::EXTERNAL_ENTITY_TABLE_SIZE;

    pub const ISOLATE_TRUSTED_POINTER_TABLE_OFFSET: i32 =
        Self::ISOLATE_TRUSTED_CAGE_BASE_OFFSET + API_SYSTEM_POINTER_SIZE;

    pub const ISOLATE_SHARED_TRUSTED_POINTER_TABLE_ADDRESS_OFFSET: i32 =
        Self::ISOLATE_TRUSTED_POINTER_TABLE_OFFSET + Self::EXTERNAL_ENTITY_TABLE_SIZE;

    pub const ISOLATE_TRUSTED_POINTER_PUBLISHING_SCOPE_OFFSET: i32 =
        Self::ISOLATE_SHARED_TRUSTED_POINTER_TABLE_ADDRESS_OFFSET + API_SYSTEM_POINTER_SIZE;

    pub const ISOLATE_JS_DISPATCH_TABLE_OFFSET: i32 =
        Self::ISOLATE_TRUSTED_POINTER_PUBLISHING_SCOPE_OFFSET + API_SYSTEM_POINTER_SIZE;

    pub const ISOLATE_API_CALLBACK_THUNK_ARGUMENT_OFFSET: i32 =
        Self::ISOLATE_JS_DISPATCH_TABLE_OFFSET + Self::EXTERNAL_ENTITY_TABLE_SIZE;

    pub const ISOLATE_REGEXP_EXEC_VECTOR_ARGUMENT_OFFSET: i32 =
        Self::ISOLATE_API_CALLBACK_THUNK_ARGUMENT_OFFSET + API_SYSTEM_POINTER_SIZE;

    pub const CONTINUATION_PRESERVED_EMBEDDER_DATA_OFFSET: i32 =
        Self::ISOLATE_REGEXP_EXEC_VECTOR_ARGUMENT_OFFSET + API_SYSTEM_POINTER_SIZE;

    pub const CURRENT_MICROTASK_QUEUE_OFFSET: i32 =
        Self::CONTINUATION_PRESERVED_EMBEDDER_DATA_OFFSET + API_SYSTEM_POINTER_SIZE;

    pub const CURRENT_MICROTASK_NATIVE_CONTEXT_OFFSET: i32 =
        Self::CURRENT_MICROTASK_QUEUE_OFFSET + API_SYSTEM_POINTER_SIZE;

    pub const ALLOCATION_SITE_CACHE_OFFSET: i32 =
        Self::CURRENT_MICROTASK_NATIVE_CONTEXT_OFFSET + API_SYSTEM_POINTER_SIZE;

    pub const ISOLATE_ROOTS_OFFSET: i32 = Self::ALLOCATION_SITE_CACHE_OFFSET + API_SYSTEM_POINTER_SIZE;

    pub const FRAME_CP_SLOT_COUNT: i32 = 0;

    pub const FRAME_TYPE_API_CONSTRUCT_EXIT: i32 = 19;

    pub const FRAME_TYPE_API_NAMED_ACCESSOR_EXIT: i32 = 20;

    pub const DISALLOW_GARBAGE_COLLECTION_SIZE: i32 = size_of::<u32>() as i32;

    pub const UNDEFINED_VALUE_ROOT_INDEX: i32 = 0;

    pub const THE_HOLE_VALUE_ROOT_INDEX: i32 = 1;

    pub const NULL_VALUE_ROOT_INDEX: i32 = 2;

    pub const TRUE_VALUE_ROOT_INDEX: i32 = 3;

    pub const FALSE_VALUE_ROOT_INDEX: i32 = 4;

    pub const EMPTY_STRING_ROOT_INDEX: i32 = 5;

    pub const NODE_CLASS_ID_OFFSET: i32 = 1 * API_SYSTEM_POINTER_SIZE;

    pub const NODE_FLAGS_OFFSET: i32 = 1 * API_SYSTEM_POINTER_SIZE + 3;

    pub const NODE_STATE_MASK: i32 = 3;

    pub const NODE_STATE_IS_WEAK_VALUE: i32 = 2;

    /// Defines a range [FIRST_EMBEDDER_JS_API_OBJECT_TYPE, kJSApiObjectTypesCount]
    /// of JSApiObject instance type values that an embedder can use.
    pub const FIRST_EMBEDDER_JS_API_OBJECT_TYPE: i32 = 0;

    #[cfg(feature = "v8")]
    pub const LAST_EMBEDDER_JS_API_OBJECT_TYPE: i32 =
        crate::instance_types::api::kLastJSApiObjectType - crate::instance_types::api::kFirstJSApiObjectType;

    /// Constants used by PropertyCallbackInfo to check if we should throw when an
    /// error occurs.
    pub const DONT_THROW: i32 = 0;

    pub const THROW_ON_ERROR: i32 = 1;

    pub const INFER_SHOULD_THROW_MODE: i32 = 2;

    /// Soft limit for AdjustAmountofExternalAllocatedMemory. Trigger an
    /// incremental GC once the external memory reaches this limit.
    pub const EXTERNAL_ALLOCATION_SOFT_LIMIT: usize = 64 * 1024 * 1024;

    #[inline(always)]
    pub unsafe fn has_heap_object_tag(value: usize) -> bool {
        (value & HEAP_OBJECT_TAG_MASK as usize) == HEAP_OBJECT_TAG as usize
    }

    #[inline(always)]
    pub unsafe fn smi_value(value: usize) -> i32 { SmiTagging::smi_to_int(value) }

    #[inline(always)]
    pub unsafe fn address_to_smi(value: usize) -> usize {
        (value << (SMI_TAG_SIZE + SmiTagging::SMI_SHIFT_SIZE as i32)) | SMI_TAG as usize
    }

    #[inline(always)]
    pub unsafe fn is_valid_smi<T: Copy>(value: T) -> bool
    where
        SmiTagging: IsValidSmi<T>,
    {
        <SmiTagging as IsValidSmi<T>>::is_valid_smi(value)
    }

    #[inline(always)]
    pub unsafe fn read_raw_field<T: Copy>(heap_object_ptr: usize, offset: i32) -> T {
        let addr = heap_object_ptr.wrapping_add(offset as usize).wrapping_sub(HEAP_OBJECT_TAG as usize);
        *(addr as *const T)
    }

    #[inline(always)]
    pub unsafe fn is_identical(obj: usize, constant: u32) -> bool { obj as u32 == constant }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn check_instance_map_range(obj: usize, first_map: u32, last_map: u32) -> bool {
        let map = Self::read_raw_field::<u32>(obj, Self::HEAP_OBJECT_MAP_OFFSET);
        map >= first_map && map <= last_map
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn get_instance_type(obj: usize) -> i32 {
        let map = Self::read_tagged_pointer_field(obj, Self::HEAP_OBJECT_MAP_OFFSET);
        Self::read_raw_field::<u16>(map, Self::MAP_INSTANCE_TYPE_OFFSET) as i32
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn load_map(obj: usize) -> usize {
        if !Self::has_heap_object_tag(obj) {
            return NULL_ADDRESS;
        }
        let map = Self::read_tagged_pointer_field(obj, Self::HEAP_OBJECT_MAP_OFFSET);
        map
    }

    #[inline(always)]
    pub unsafe fn is_external_two_byte_string(instance_type: i32) -> bool {
        let representation = instance_type & Self::STRING_REPRESENTATION_AND_ENCODING_MASK;
        representation == Self::EXTERNAL_TWO_BYTE_REPRESENTATION_TAG
    }

    #[inline(always)]
    pub unsafe fn is_external_one_byte_string(instance_type: i32) -> bool {
        let representation = instance_type & Self::STRING_REPRESENTATION_AND_ENCODING_MASK;
        representation == Self::EXTERNAL_ONE_BYTE_REPRESENTATION_TAG
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn can_have_internal_field(instance_type: i32) -> bool {
        const { assert!(crate::instance_types::api::kJSObjectType + 1 == crate::instance_types::api::kFirstJSApiObjectType) };
        const { assert!(crate::instance_types::api::kJSObjectType < crate::instance_types::api::kLastJSApiObjectType) };
        const {
            assert!(
                crate::instance_types::api::kFirstJSApiObjectType < crate::instance_types::api::kLastJSApiObjectType
            )
        };
        // Check for is_js_object() || is_js_special_api_object() || is_js_api_object()
        // inlined version of base::IsInRange
        instance_type == crate::instance_types::api::kJSSpecialApiObjectType
            || (instance_type as u32).wrapping_sub(crate::instance_types::api::kJSObjectType as u32)
                <= (crate::instance_types::api::kLastJSApiObjectType - crate::instance_types::api::kJSObjectType) as u32
    }

    #[inline(always)]
    pub unsafe fn get_node_state(obj: *mut usize) -> u8 {
        let addr = (obj as *mut u8).offset(Self::NODE_FLAGS_OFFSET as isize);
        *addr & Self::NODE_STATE_MASK as u8
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn set_embedder_data(isolate: *mut Isolate, slot: u32, data: *mut rt::c_void) {
        let addr = (isolate as usize)
            .wrapping_add(Self::ISOLATE_EMBEDDER_DATA_OFFSET as usize)
            .wrapping_add(slot.wrapping_mul(API_SYSTEM_POINTER_SIZE as u32) as usize);
        *(addr as *mut *mut rt::c_void) = data;
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn get_embedder_data(isolate: *const Isolate, slot: u32) -> *mut rt::c_void {
        let addr = (isolate as usize)
            .wrapping_add(Self::ISOLATE_EMBEDDER_DATA_OFFSET as usize)
            .wrapping_add(slot.wrapping_mul(API_SYSTEM_POINTER_SIZE as u32) as usize);
        *(addr as *const *mut rt::c_void)
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn get_handle_scope_data(isolate: *mut Isolate) -> *mut HandleScopeData {
        let addr = (isolate as usize).wrapping_add(Self::ISOLATE_HANDLE_SCOPE_DATA_OFFSET as usize);
        addr as *mut HandleScopeData
    }

    #[cfg(feature = "unittests")]
    #[inline(always)]
    pub unsafe fn increment_long_tasks_stats_counter(isolate: *mut Isolate) {
        let addr = (isolate as usize).wrapping_add(Self::ISOLATE_LONG_TASK_STATS_COUNTER_OFFSET as usize);
        *(addr as *mut usize) = (*(addr as *mut usize)).wrapping_add(1);
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn get_root_slot(isolate: *mut Isolate, index: i32) -> *mut usize {
        let addr = (isolate as usize)
            .wrapping_add(Self::ISOLATE_ROOTS_OFFSET as usize)
            .wrapping_add(index.wrapping_mul(API_SYSTEM_POINTER_SIZE) as usize);
        addr as *mut usize
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn get_root(isolate: *mut Isolate, index: i32) -> usize {
        let base = *((isolate as usize + Self::ISOLATE_CAGE_BASE_OFFSET as usize) as *mut usize);
        match index {
            Self::UNDEFINED_VALUE_ROOT_INDEX => return base.wrapping_add(crate::static_roots::UndefinedValue as usize),
            Self::NULL_VALUE_ROOT_INDEX => return base.wrapping_add(crate::static_roots::NullValue as usize),
            Self::TRUE_VALUE_ROOT_INDEX => return base.wrapping_add(crate::static_roots::TrueValue as usize),
            Self::FALSE_VALUE_ROOT_INDEX => return base.wrapping_add(crate::static_roots::FalseValue as usize),
            Self::EMPTY_STRING_ROOT_INDEX => return base.wrapping_add(crate::static_roots::empty_string as usize),
            Self::THE_HOLE_VALUE_ROOT_INDEX => return base.wrapping_add(crate::static_roots::TheHoleValue as usize),
            _ => {}
        }
        *Self::get_root_slot(isolate, index)
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn read_tagged_pointer_field(heap_object_ptr: usize, offset: i32) -> usize {
        let value = Self::read_raw_field::<u32>(heap_object_ptr, offset);
        let base = Self::get_ptr_compr_cage_base_from_on_heap_address(heap_object_ptr);
        base.wrapping_add(value as usize)
    }

    #[inline(always)]
    pub unsafe fn get_ptr_compr_cage_base_from_on_heap_address(addr: usize) -> usize {
        addr & -(PTR_COMPR_CAGE_BASE_ALIGNMENT as isize) as usize
    }

    #[inline(always)]
    pub unsafe fn compress_tagged(value: usize) -> u32 { value as u32 }

    #[inline(always)]
    pub unsafe fn decompress_tagged_field(heap_object_ptr: usize, value: u32) -> usize {
        let base = Self::get_ptr_compr_cage_base_from_on_heap_address(heap_object_ptr);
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
pub const GARBAGE_COLLECTION_REASON_MAX_VALUE: i32 = 30;

/// Base class for the address block allocator compatible with standard
/// containers, which registers its allocated range as strong roots.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocatorBase {
    pub heap: *mut Heap,
}

#[cfg(feature = "v8")]
impl StrongRootAllocatorBase {
    #[inline]
    pub unsafe fn heap(self) -> *mut Heap { self.heap }

    #[inline]
    pub unsafe fn new(heap: *mut Heap) -> Self { Self { heap } }
}

/// The general version of this template behaves just as std::allocator, with
/// the exception that the constructor takes the isolate as parameter. Only
/// specialized versions, e.g., internal::StrongRootAllocator<internal::address>
/// and internal::StrongRootAllocator<v8::Local<T>> register the allocated range
/// as strong roots.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongRootAllocator<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

pub type StrongRootAllocatorUsizeTreeNode = StrongRootAllocator<__tree_node<usize, usize>>;

impl<T: Copy> StrongRootAllocator<T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(p1: *mut Heap) -> Self { Self { _empty: 0, _of: std::marker::PhantomData } }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn from_usize(other: *const StrongRootAllocatorUsize) -> Self {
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
    pub it: Iterator_,
    pub _of: std::marker::PhantomData<ElementType>,
}

#[cfg(feature = "v8")]
pub type WrappedIteratorAccessorPair =
    WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<AccessorPair>>, DirectHandle<AccessorPair>>;

#[cfg(feature = "v8")]
pub type WrappedIteratorFeedbackVector =
    WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<FeedbackVector>>, DirectHandle<FeedbackVector>>;

#[cfg(feature = "unittests")]
pub type WrappedIteratorHeapNumberDirectHandleUncheckedPtrWrapIter =
    WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<HeapNumber>>, DirectHandle<HeapNumber>>;

#[cfg(feature = "v8")]
pub type WrappedIteratorHeapObject =
    WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<HeapObject>>, DirectHandle<HeapObject>>;

#[cfg(feature = "v8")]
pub type WrappedIteratorJSMessageObject =
    WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<JSMessageObject>>, DirectHandle<JSMessageObject>>;

#[cfg(feature = "v8")]
pub type WrappedIteratorJSReceiver =
    WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<JSReceiver>>, DirectHandle<JSReceiver>>;

#[cfg(feature = "v8")]
pub type WrappedIteratorMapDirectHandleUncheckedPtrWrapIter =
    WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<Map>>, DirectHandle<Map>>;

#[cfg(feature = "unittests")]
pub type WrappedIteratorObjectDirectHandleUncheckedPtrWrapIter =
    WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<Object>>, DirectHandle<Object>>;

#[cfg(feature = "v8")]
pub type WrappedIteratorSourceTextModule =
    WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<SourceTextModule>>, DirectHandle<SourceTextModule>>;

#[cfg(feature = "unittests")]
pub type WrappedIteratorStringDirectHandleUncheckedPtrWrapIter =
    WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<String>>, DirectHandle<String>>;

#[cfg(feature = "v8")]
pub type WrappedIteratorWasmModuleObject =
    WrappedIterator<__wrap_iter<*mut DirectHandleUnchecked<WasmModuleObject>>, DirectHandle<WasmModuleObject>>;

#[cfg(feature = "v8")]
pub type WrappedIteratorArray = WrappedIterator<__wrap_iter<*mut LocalUnchecked<Array>>, Local<Array>>;

#[cfg(feature = "v8")]
pub type WrappedIteratorObjectLocalUncheckedPtrWrapIter =
    WrappedIterator<__wrap_iter<*mut LocalUnchecked<v8_object::Object>>, Local<v8_object::Object>>;

#[cfg(feature = "unittests")]
pub type WrappedIteratorHeapNumberDirectHandleUncheckedPtr =
    WrappedIterator<*mut DirectHandleUnchecked<HeapNumber>, DirectHandle<HeapNumber>>;

#[cfg(feature = "v8")]
pub type WrappedIteratorJSGeneratorObject =
    WrappedIterator<*mut DirectHandleUnchecked<JSGeneratorObject>, DirectHandle<JSGeneratorObject>>;

#[cfg(feature = "unittests")]
pub type WrappedIteratorMapDirectHandleUncheckedPtr =
    WrappedIterator<*mut DirectHandleUnchecked<Map>, DirectHandle<Map>>;

#[cfg(feature = "unittests")]
pub type WrappedIteratorStringDirectHandleUncheckedPtr =
    WrappedIterator<*mut DirectHandleUnchecked<String>, DirectHandle<String>>;

#[cfg(feature = "v8")]
pub type WrappedIteratorJSAny =
    WrappedIterator<*mut DirectHandleUnchecked<UnionHeapNumberBigInt>, DirectHandle<UnionHeapNumberBigInt>>;

impl<Iterator_: Copy, ElementType: Copy> WrappedIterator<Iterator_, ElementType> {
    #[inline]
    pub unsafe fn new(it: Iterator_) -> Self { Self { it, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn base(this: *const Self) -> *const Iterator_ { &raw const (*this).it }
}

impl<T: Copy, ElementType: Copy> WrappedIterator<__wrap_iter<*mut T>, ElementType> {
    #[inline]
    pub unsafe fn deref(self) -> *mut ElementType { self.it.deref() as *mut ElementType }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        eq_wrap_iter::<T>((*this).it, *Self::base(other))
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        __wrap_iter::<*mut T>::inc_2(&raw mut (*this).it);
        this
    }
}

impl<T: Copy> WrappedIterator<*mut DirectHandleUnchecked<T>, DirectHandle<T>> {
    #[inline]
    pub unsafe fn deref_2(self) -> *mut DirectHandle<T> { self.it as *mut DirectHandle<T> }

    #[inline]
    pub unsafe fn eq_direct_handle_unchecked_ptr(self, other: *const Self) -> bool { self.it == *Self::base(other) }

    #[inline]
    pub unsafe fn inc_2(this: *mut Self) -> *mut Self {
        (*this).it = (*this).it.add(1);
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

pub static VALUE_HELPER_EMPTY: rt::Const<*mut usize> = rt::Const::new(std::ptr::null_mut::<usize>());

impl ValueHelper {
    #[inline(always)]
    pub unsafe fn is_empty<T: Copy>(value: *mut T) -> bool {
        Self::value_as_repr::<T>(value) == *VALUE_HELPER_EMPTY.p()
    }

    #[inline(always)]
    pub unsafe fn value_as_address<T: Copy>(value: *const T) -> usize { *(value as *const usize) }

    #[inline(always)]
    pub unsafe fn slot_as_value<T: Copy>(slot: *mut usize) -> *mut T { slot as *mut T }

    #[inline(always)]
    pub unsafe fn value_as_repr<T: Copy>(value: *const T) -> *mut usize { value as *mut usize }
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
    /// Use `Value::strict_equals()` to check primitives for equality.
    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn equal_handles<T: Copy, U: Copy>(lhs: Local<T>, rhs: *const Local<U>) -> bool {
        if lhs.base.base.is_empty() {
            return (*rhs).base.base.is_empty();
        }
        if (*rhs).base.base.is_empty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.base.ptr()
    }

    #[cfg(feature = "cctest")]
    #[inline(always)]
    pub unsafe fn equal_handles_persistent_base_local<T: Copy>(lhs: Local<T>, rhs: *const PersistentBase<T>) -> bool {
        if lhs.base.base.is_empty() {
            return (*rhs).base.is_empty();
        }
        if (*rhs).base.is_empty() {
            return false;
        }
        lhs.base.base.ptr() == (*rhs).base.ptr()
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn equal_handles_local<T: Copy>(lhs: *const PersistentBase<T>, rhs: *const Local<T>) -> bool {
        if (*lhs).base.is_empty() {
            return (*rhs).base.base.is_empty();
        }
        if (*rhs).base.base.is_empty() {
            return false;
        }
        (*lhs).base.ptr() == (*rhs).base.base.ptr()
    }

    #[cfg(feature = "v8")]
    #[inline(always)]
    pub unsafe fn equal_handles_persistent_base_persistent_base<T: Copy>(
        lhs: *const PersistentBase<T>,
        rhs: *const PersistentBase<T>,
    ) -> bool {
        if (*lhs).base.is_empty() {
            return (*rhs).base.is_empty();
        }
        if (*rhs).base.is_empty() {
            return false;
        }
        (*lhs).base.ptr() == (*rhs).base.ptr()
    }
}
