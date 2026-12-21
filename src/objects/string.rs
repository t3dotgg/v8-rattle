// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-inl.h, src/objects/string.cc, src/objects/string.h

use std::marker::PhantomData;
use std::ptr;
use crate::instance_types;
use crate::imports::{utf8_length_from_latin1, utf8_length_from_utf16, validate_ascii, validate_utf16};
use crate::include::v8_primitive;
use crate::include::cppgc::allocation::{New, make_garbage_collected};
use crate::include::v8_internal::{CppHeapPointerTagRange, Internals, NULL_ADDRESS, UINTPTR_ALL_BITS_SET};
use crate::include::v8_primitive::{ExternalOneByteStringResource, ExternalStringResource, ExternalStringResourceBase};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::absl::functional::overload::{
    Overload, Overload255, OverloadAddressOfCharacterAtClosure, OverloadGetFlatContentFromDirectStringClosure,
    OverloadSerializeJSPrimitiveWrapperClosure, OverloadVisitFlatClosure, Overload_2,
};
use crate::lib::atomic::{AtomicBaseFalse, MEMORY_ORDER_SEQ_CST, __cxx_atomic_base_impl};
use crate::lib::ctype::isprint;
use crate::lib::deque::deque;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{CallI8, DefaultDeleteArray, UniquePtrArray};
use crate::lib::optional::{NULLOPT, OptionalMutexGuard, nullopt_t, optional_2, optional_3};
use crate::lib::ostream::ostream;
use crate::lib::stack::StackString;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::src::api::api::ContainsOnlyOneByteHelper;
use crate::src::base::atomic_utils::{AsAtomic32, AsAtomicImplCastHelper};
use crate::src::base::bit_field::{BIT_FIELD_MASK_4, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BitField};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::logging::{check_le, check_le_3, unreachable, v8_fatal};
use crate::src::base::platform::mutex::{Mutex, MutexGuardIf};
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{ClearRecordedSlots, InvalidateExternalPointerSlots, InvalidateRecordedSlots};
use crate::src::base::synchronization_point_support::{synchronization_point, synchronization_point_test_only};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::Vector;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationHint, AllocationType, CHAR_SIZE, MAX_INT, OBJECT_ALIGNMENT,
    OBJECT_ALIGNMENT_MASK, RELEASE_STORE, ReleaseStoreTag, SHORT_SIZE, ShouldThrow, StringTransitionStrategy,
    TAGGED_SIZE, U_INTPTR_SIZE, object_pointer_align,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::copies::base::bits::count_trailing_zeros_non_zero_usize;
use crate::src::copies::base::macros::is_aligned_usize_i32;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_3, assign_return_on_exception,
    throw_new_error_return_failure,
};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{Construct, CopyChars};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::SizeOf;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::json::json_stringifier::{
    FastJsonStringifier, FastJsonStringifierResult, FastJsonStringifierSerializeJSPrimitiveWrapperClosure,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2, FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4, FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6, FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7,
    GetCharVector, IsFastKeyClosure, IsFastKeyClosure_2, IsFastKeyClosure_3, WriteQuotedString,
};
use crate::src::numbers::conversions::{ConversionFlag, positive_number_to_uint32, string_to_double_isolate};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::string_table;
use crate::src::objects::casting::{
    cast, cast_ptr, is_2, is_heap_object, try_cast_tagged, unchecked_cast_2, unchecked_cast_heap_object,
    unchecked_cast_read_only,
};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::{
    CastTraitsExternalOneByteString, CastTraitsExternalString, CastTraitsInternalizedString,
    CastTraitsSeqOneByteString, CastTraitsString, CastTraitsThinString, HeapObject, eq_tagged_impl, is_cons_string,
    is_internalized_string_heap_object, is_seq_one_byte_string_heap_object, is_thin_string_heap_object,
};
use crate::src::objects::instance_type::{
    IS_INDIRECT_STRING_MASK, InstanceType, ONE_BYTE_STRING_MAP_BIT, STRING_ENCODING_MASK, STRING_MAP_ENCODING_MASK,
    STRING_REPRESENTATION_AND_ENCODING_MASK, STRING_REPRESENTATION_MASK, UNCACHED_EXTERNAL_STRING_MASK,
    UniqueMapRangeOfStringType, is_cons_string_map, is_direct_string, is_external_string, is_external_string_map,
    is_indirect_string, is_internalized_string_map, is_one_byte_string_map, is_seq_string_map, is_shared_string_map,
    is_sliced_string_map, is_thin_string_map, is_two_byte_string_map, is_uncached_external_string_map, kConsStringTag,
    kOneByteStringTag, kTwoByteStringTag, kUncachedExternalStringTag,
};
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, NameHash};
use crate::src::objects::objects::{ComparisonResult, Object, Relocatable, WriteBarrierMode, is_nan};
use crate::src::objects::oddball_predicates::is_null_or_undefined;
use crate::src::objects::script::CalculateLineEnds;
use crate::src::objects::slots::{CppHeapPointerSlot, ExternalPointerSlot};
use crate::src::objects::smi::Smi;
use crate::src::objects::string_comparator::{StringComparator, StringComparatorState};
use crate::src::objects::string_table::{IsMatch, PrepareForInsertion, PrepareForInsertion_2, StringTableKey};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::Number;
use crate::src::objects::visitors::{ObjectVisitor, RootVisitor};
use crate::src::regexp::regexp;
use crate::src::roots::roots::{ReadOnlyRoots, get_read_only_roots};
use crate::src::sandbox::cppheap_pointer::CppHeapPointerMember;
use crate::src::sandbox::cppheap_pointer_tag::EXTERNAL_STRING_RESOURCE_TAG;
use crate::src::sandbox::external_pointer::ExternalPointerMember;
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::sandbox::sandbox::inside_sandbox;
use crate::src::strings::string_search;
use crate::src::strings::char_predicates::{
    is_identifier_part, is_identifier_start, is_line_terminator_sequence_u16, is_line_terminator_sequence_u8,
};
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::strings::string_hasher::{
    GetRapidHash, StringHasher, TryParseArrayIndex, TryParseIntegerIndex, is_only8_bit,
};
use crate::src::strings::string_search::StringSearch;
use crate::src::strings::string_stream::StringStream;
use crate::src::strings::unicode::{EncodingResult, Latin1, Utf16, Utf8};
use crate::src::utils::allocation::new_array;
use crate::src::utils::memcopy::{copy_chars_u16_u16, copy_chars_u16_u8, copy_chars_u8_u16_2, copy_chars_u8_u8};
use crate::src::utils::ostreams::{AsUC16, print_as_uc16};
use crate::src::utils::utils::{
    compare_chars, compare_chars_equal, printf_io_file, string_to_index_string_character_stream_u32,
    string_to_index_string_character_stream_usize,
};
use crate::third_party::highway::src::hwy::ops::generic_ops::eq;
use crate::third_party::highway::src::hwy::ops::shared::Simd;
use crate::third_party::highway::src::hwy::ops::x86_128::{
    bits_from_mask_u16, bits_from_mask_u8, load_u, or, or_mask128, set_u16, set_u8,
};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::base::macros::is_aligned, src::heap::heap::HeapState,
    src::objects::heap_object::is_external_string_heap_object, src::objects::heap_object::is_seq_string_heap_object,
};

/// The characteristics of a string are stored in its map.  Retrieving these
/// few bits of information is moderately expensive, involving two memory
/// loads where the second is dependent on the first.  To improve efficiency
/// the shape of the string is given its own class so that it can be retrieved
/// once and used for several string operations.  A StringShape is small enough
/// to be passed by value and is immutable, but be aware that flattening a
/// string can potentially alter its shape.  Also be aware that a GC caused by
/// something else can alter the shape of a string due to ConsString
/// shortcutting.  Keeping these restrictions in mind has proven to be error-
/// prone and so we no longer put StringShapes in variables unless there is a
/// concrete performance benefit at that particular point in the code.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringShape {
    pub map: Tagged<Map>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct String {
    pub base: Name,
    pub length: u32,
}

rt::derives!(String, base: Name);
const _: () = assert!(String::MAX_LENGTH <= MAX_INT as u32);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StringEncoding {
    ONE_BYTE_ENCODING,
    TWO_BYTE_ENCODING,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatContent {
    pub onebyte_start: Ptr<u8>,
    pub length: u32,
    pub state: FlatContentState,
    pub no_gc: Ptr<DisallowGarbageCollection>,
}

impl FlatContent {
    #[inline(always)]
    pub unsafe fn twobyte_start(&self) -> Ptr<Ptr<u16>> { Ptr::new(&raw const self.onebyte_start as *mut Ptr<u16>) }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FlatContentState {
    NON_FLAT,
    ONE_BYTE,
    TWO_BYTE,
}

impl FlatContent {
    /// Returns true if the string is flat and this structure contains content.
    #[inline]
    pub unsafe fn is_flat(&self) -> bool { !matches!(self.state, FlatContentState::NON_FLAT) }

    /// Returns true if the structure contains one-byte content.
    #[inline]
    pub unsafe fn is_one_byte(&self) -> bool { matches!(self.state, FlatContentState::ONE_BYTE) }

    /// Returns true if the structure contains two-byte content.
    #[inline]
    pub unsafe fn is_two_byte(&self) -> bool { matches!(self.state, FlatContentState::TWO_BYTE) }

    /// Return the one byte content of the string. Only use if is_one_byte()
    /// returns true.
    #[inline]
    // DCHECK_EQ(ONE_BYTE, state);
    pub unsafe fn to_one_byte_vector(&self) -> Vector<u8> {
        Vector::with_data(self.onebyte_start, self.length as usize)
    }

    /// Return the two-byte content of the string. Only use if is_two_byte()
    /// returns true.
    #[inline]
    // DCHECK_EQ(TWO_BYTE, state);
    pub unsafe fn to_uc16_vector(&self) -> Vector<u16> {
        Vector::with_data(*self.twobyte_start(), self.length as usize)
    }

    #[inline]
    pub unsafe fn get(&self, i: u32) -> u16 {
        rt::dcheck!(i < self.length);
        rt::dcheck!(!matches!(self.state, FlatContentState::NON_FLAT));
        if matches!(self.state, FlatContentState::ONE_BYTE) {
            return *self.onebyte_start.offset(i as isize) as u16;
        }
        *(*self.twobyte_start()).offset(i as isize)
    }

    #[inline]
    pub unsafe fn uses_same_string(&self, other: Ptr<Self>) -> bool { self.onebyte_start == other.onebyte_start }

    #[inline]
    pub unsafe fn length(&self) -> u32 { self.length }

    #[inline]
    pub unsafe fn new(no_gc: Ptr<DisallowGarbageCollection>) -> Self {
        Self { onebyte_start: Ptr::null(), length: 0, state: FlatContentState::NON_FLAT, no_gc }
    }
}

/// Encapsulates logic related to a match and its capture groups as required
/// by GetSubstitution.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringMatch {
    pub vptr: [u32; 2],
}

/// A named capture can be unmatched (either not specified in the pattern,
/// or specified but unmatched in the current string), or matched.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum CaptureState {
    UNMATCHED,
    MATCHED,
}

impl StringMatch {
    #[inline(always)]
    pub unsafe fn get_match(&self) -> DirectHandle<String> {
        ((*self.p().cast::<Ptr<StringMatchVtable>>()).get_match)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn get_prefix(&self) -> DirectHandle<String> {
        ((*self.p().cast::<Ptr<StringMatchVtable>>()).get_prefix)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn get_suffix(&self) -> DirectHandle<String> {
        ((*self.p().cast::<Ptr<StringMatchVtable>>()).get_suffix)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn capture_count(&self) -> i32 {
        ((*self.p().cast::<Ptr<StringMatchVtable>>()).capture_count)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn has_named_captures(&self) -> bool {
        ((*self.p().cast::<Ptr<StringMatchVtable>>()).has_named_captures)(self.p().raw())
    }

    #[inline(always)]
    pub unsafe fn get_capture(&self, i: i32, capture_exists: Ptr<bool>) -> MaybeDirectHandle<String> {
        ((*self.p().cast::<Ptr<StringMatchVtable>>()).get_capture)(self.p().raw(), i, capture_exists.raw())
    }

    #[inline(always)]
    pub unsafe fn get_named_capture(
        &self,
        name: DirectHandle<String>,
        state: Ptr<CaptureState>,
    ) -> MaybeDirectHandle<String> {
        ((*self.p().cast::<Ptr<StringMatchVtable>>()).get_named_capture)(
            self.p().raw(),
            rt::same_bytes(name),
            state.raw(),
        )
    }

    #[inline]
    pub unsafe fn destroy(&self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringMatchVtable {
    pub get_match: unsafe fn(*mut StringMatch) -> DirectHandle<String>,
    pub get_prefix: unsafe fn(*mut StringMatch) -> DirectHandle<String>,
    pub get_suffix: unsafe fn(*mut StringMatch) -> DirectHandle<String>,
    pub capture_count: unsafe fn(*mut StringMatch) -> i32,
    pub has_named_captures: unsafe fn(*mut StringMatch) -> bool,
    pub get_capture: unsafe fn(*mut StringMatch, i32, *mut bool) -> MaybeDirectHandle<String>,
    pub get_named_capture: unsafe fn(*mut StringMatch, usize, *mut CaptureState) -> MaybeDirectHandle<String>,
    pub destroy: unsafe fn(*mut StringMatch),
    pub delete: unsafe fn(*mut StringMatch),
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EqualityType {
    WholeString,
    Prefix,
    NoLengthCheck,
}

/// Trimming.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TrimMode {
    Trim,
    TrimStart,
    TrimEnd,
}

/// Encodes the given string as Utf8 into the provided buffer.
///
/// This operation will write at most {capacity} bytes into the output buffer
/// but may write fewer bytes. The number of bytes written is returned. If the
/// result should be null terminated, a null terminator will always be
/// written, even if not the entire string could be encoded. As such, when
/// null termination is requested, the capacity must be larger than zero.
///
/// Note: if the given string is not already flat, it will be flattened by
/// this operation to improve the performance of utf8 encoding.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Utf8EncodingFlag {
    NoFlags = 0,
    NullTerminate = 1 << 0,
    ReplaceInvalid = 1 << 1,
}

impl StringMatch {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { vptr: [0; 2] };
        *this.p().cast::<Ptr<rt::Table>>().m() = Ptr::new(rt::table!(STRING_MATCH_VTABLE));
        this
    }
}

pub static STRING_MATCH_VTABLE: rt::Const<(rt::VTable<StringMatchVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringMatchVtable {
        get_match: |p0| rt::pure_virtual(),
        get_prefix: |p0| rt::pure_virtual(),
        get_suffix: |p0| rt::pure_virtual(),
        capture_count: |p0| rt::pure_virtual(),
        has_named_captures: |p0| rt::pure_virtual(),
        get_capture: |p0, p1, p2| rt::pure_virtual(),
        get_named_capture: |p0, p1, p2| rt::pure_virtual(),
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

impl EqualityType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::WholeString as i32 || number > Self::NoLengthCheck as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl String {
    /// Max char codes.
    pub const MAX_ONE_BYTE_CHAR_CODE: i32 = Latin1::MAX_CHAR as i32;

    pub const MAX_ONE_BYTE_CHAR_CODE_U: u32 = Latin1::MAX_CHAR as u32;

    pub const MAX_UTF16_CODE_UNIT: i32 = 0xffff;

    pub const MAX_UTF16_CODE_UNIT_U: u32 = Self::MAX_UTF16_CODE_UNIT as u32;

    pub const MAX_CODE_POINT: u32 = 0x10ffff;

    /// Maximal string length.
    /// The max length is different on 32 and 64 bit platforms. Max length for
    /// 32-bit platforms is ~268.4M chars. On 64-bit platforms, max length is
    /// ~536.8M chars.
    /// See include/v8.h for the definition.
    pub const MAX_LENGTH: u32 = v8_primitive::String::MAX_LENGTH as u32;

    /// Max length for computing hash. For strings longer than this limit the
    /// string length is used as the hash value.
    pub const MAX_HASH_CALC_LENGTH: u32 = 16383;

    /// Limit for truncation in short printing.
    pub const MAX_SHORT_PRINT_LENGTH: u32 = 1024;

    pub unsafe fn write_to_flat_raw(p0: Tagged<Self>, p1: *mut u8, p2: u32, p3: u32) {
        Self::write_to_flat::<u8>(p0, Ptr::new(p1), p2, p3)
    }

    #[inline]
    pub unsafe fn is_ascii(chars: Ptr<i8>, length: u32) -> bool { validate_ascii(chars.raw(), length as usize) }

    #[inline]
    pub unsafe fn is_ascii_2(chars: Ptr<u8>, length: u32) -> bool {
        validate_ascii(chars.raw() as *const i8, length as usize)
    }

    #[inline]
    pub unsafe fn non_one_byte_start(mut chars: Ptr<u16>, length: u32) -> u32 {
        rt::dcheck!(is_aligned(chars.raw() as usize, size_of::<u16>()));
        let start = chars;
        let limit = chars.offset(length as isize);
        if length as usize >= U_INTPTR_SIZE as usize {
            // Check unaligned chars.
            while !is_aligned_usize_i32(chars.raw() as usize, U_INTPTR_SIZE) {
                if *chars > Latin1::MAX_CHAR {
                    return rt::ptr_diff(chars, start) as u32;
                }
                chars = chars.add(1);
            }
            // Check aligned words.
            const { assert!(Latin1::MAX_CHAR as i32 == 0xFF) };
            let non_one_byte_mask = UINTPTR_ALL_BITS_SET / 0xFFFF * 0xFF00;
            while chars.add(size_of::<usize>()) <= limit {
                if (*chars.cast::<usize>() & non_one_byte_mask) != 0 {
                    break;
                }
                chars = chars.add(size_of::<usize>() / size_of::<u16>());
            }
        }
        // Check remaining unaligned chars, or find non-one-byte char in word.
        while chars < limit {
            if *chars > Latin1::MAX_CHAR {
                return rt::ptr_diff(chars, start) as u32;
            }
            chars = chars.add(1);
        }
        rt::ptr_diff(chars, start) as u32
    }

    #[inline]
    pub unsafe fn is_one_byte(chars: Ptr<u16>, length: u32) -> bool {
        Self::non_one_byte_start(chars, length) >= length
    }
}

// clang-format on

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubStringRange {
    pub string: Tagged<String>,
    pub first: i32,
    pub length: i32,
    pub no_gc: Ptr<DisallowGarbageCollection>,
}

/// The SeqString abstract class captures sequential string values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqString {
    pub base: String,
}

rt::derives!(SeqString, base: String);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DataAndPaddingSizes {
    pub data_size: i32,
    pub padding_size: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalizedString {
    pub base: String,
}

rt::derives!(InternalizedString, base: String);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqOneByteString {
    pub base: SeqString,
    pub flexible_array_member_data: [u8; 0],
}

rt::derives!(SeqOneByteString, base: SeqString);

impl SeqOneByteString {
    pub const HAS_ONE_BYTE_ENCODING: bool = true;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn chars(&self) -> Ptr<[u8; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn chars_mut(&self) -> Ptr<[u8; 0]> { self.flexible_array_member_data.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTraitsSeqOneByteString {
    pub _empty: u8,
}

impl ObjectTraitsSeqOneByteString {
    pub const HEADER_SIZE: i32 = size_of::<SeqOneByteString>() as i32;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqTwoByteString {
    pub base: SeqString,
    pub flexible_array_member_data: [u16; 0],
}

rt::derives!(SeqTwoByteString, base: SeqString);

impl SeqTwoByteString {
    pub const HAS_ONE_BYTE_ENCODING: bool = false;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn chars(&self) -> Ptr<[u16; 0]> { self.flexible_array_member_data.p() }

    #[inline]
    pub unsafe fn chars_mut(&self) -> Ptr<[u16; 0]> { self.flexible_array_member_data.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsString {
    pub base: String,
    pub first: TaggedMember<String>,
    pub second: TaggedMember<String>,
}

rt::derives!(ConsString, base: String);

impl ConsString {
    /// Minimum length for a cons string.
    pub const MIN_LENGTH: u32 = 13;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThinString {
    pub base: String,
    pub actual: TaggedMember<InternalizedString>,
}

rt::derives!(ThinString, base: String);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlicedString {
    pub base: String,
    pub parent: TaggedMember<String>,
    pub offset: TaggedMember<Smi>,
}

rt::derives!(SlicedString, base: String);

impl SlicedString {
    /// Minimum length for a sliced string.
    pub const MIN_LENGTH: u32 = 13;
}

/// Owns the resource of an ExternalString. Being a cppgc object referenced from
/// the string, it disposes the resource when the string dies.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalStringResourceWrapper {
    /// The owned resource; null until attached and once detached or disposed.
    pub resource: Ptr<ExternalStringResourceBase>,
}

impl ExternalStringResourceWrapper {
    #[inline]
    pub unsafe fn new() -> Self { Self { resource: Ptr::null() } }
}

rt::forward!(ExternalStringResourceWrapper as New: new() -> Self = Self::new);

impl ExternalStringResourceWrapper {
    #[inline]
    pub unsafe fn resource(&self) -> Ptr<ExternalStringResourceBase> { self.resource }

    /// Takes over the ownership of `resource`.
    #[inline]
    pub unsafe fn set_resource(&self, resource: Ptr<ExternalStringResourceBase>) {
        rt::dcheck!(!resource.is_null());
        rt::dcheck!(self.resource.is_null());
        self.m().resource = resource;
    }

    /// Gives up the ownership of the resource without disposing it.
    #[inline]
    pub unsafe fn release_resource(&self) -> Ptr<ExternalStringResourceBase> {
        let resource = self.resource;
        self.m().resource = Ptr::null();
        resource
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncachedExternalString {
    pub base: String,
    pub resource: CppHeapPointerMember,
}

rt::derives!(UncachedExternalString, base: String);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalString {
    pub base: UncachedExternalString,
    pub resource_data: ExternalPointerMember,
}

rt::derives!(ExternalString, base: UncachedExternalString);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalOneByteString {
    pub base: ExternalString,
}

rt::derives!(ExternalOneByteString, base: ExternalString);

const _: () = assert!(size_of::<ExternalOneByteString>() == size_of::<ExternalString>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalTwoByteString {
    pub base: ExternalString,
}

rt::derives!(ExternalTwoByteString, base: ExternalString);

const _: () = assert!(size_of::<ExternalTwoByteString>() == size_of::<ExternalString>());

/// A flat string reader provides random access to the contents of a
/// string independent of the character width of the string. The handle
/// must be valid as long as the reader is being used.
/// Not safe to use from concurrent background threads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatStringReader {
    pub base: Relocatable,
    pub str_: DirectHandle<String>,
    pub is_one_byte: bool,
    pub length: u32,
    pub start: Ptr<rt::c_void>,
}

rt::derives!(FlatStringReader, base: Relocatable);

impl FlatStringReader {
    #[inline]
    pub unsafe fn destroy(&self) { Relocatable::destroy(self); }

    #[inline]
    pub unsafe fn length(&self) -> u32 { self.length }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FlatStringReaderVtable {
    pub destroy: unsafe fn(*mut FlatStringReader),
    pub delete: unsafe fn(*mut FlatStringReader),
    pub iterate_instance: unsafe fn(*mut FlatStringReader, *mut RootVisitor),
    pub post_garbage_collection: unsafe fn(*mut FlatStringReader),
}

impl rt::Destroy for FlatStringReader {
    #[inline(always)]
    unsafe fn destroy(this: *mut FlatStringReader) { FlatStringReader::destroy(&*this) }
}

pub static FLAT_STRING_READER_VTABLE: rt::Const<(rt::VTable<FlatStringReaderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FlatStringReaderVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        iterate_instance: |p0, p1| unsafe { Ptr::new(p0 as *mut Relocatable).iterate_instance(Ptr::new(p1)) },
        post_garbage_collection: |p0| unsafe { (*p0).post_garbage_collection() },
    },
},));

/// This maintains an off-stack representation of the stack frames required
/// to traverse a ConsString, allowing an entirely iterative and restartable
/// traversal of the entire string
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsStringIterator {
    /// Stack must always contain only frames for which right traversal
    /// has not yet been performed.
    pub frames: [Tagged<ConsString>; ConsStringIterator::STACK_SIZE as usize],
    pub root: Tagged<ConsString>,
    pub depth: i32,
    pub maximum_depth: i32,
    pub consumed: u32,
}
const _: () = assert!(
    ConsStringIterator::STACK_SIZE > 0 && (ConsStringIterator::STACK_SIZE & (ConsStringIterator::STACK_SIZE - 1)) == 0,
    "kStackSize must be power of two"
);

impl ConsStringIterator {
    #[inline]
    pub unsafe fn construct(&self) {
        rt::construct_array(self.frames.p().cast::<Tagged<ConsString>>(), rt::len(self.frames.p()), |e_1| {
            *e_1.m() = <Tagged<ConsString>>::new()
        });
        self.m().root = <Tagged<ConsString>>::new();
    }

    #[inline]
    pub unsafe fn construct_with_cons_string(&self, cons_string: Tagged<ConsString>, offset: u32) {
        rt::construct_array(self.frames.p().cast::<Tagged<ConsString>>(), rt::len(self.frames.p()), |e_1| {
            *e_1.m() = <Tagged<ConsString>>::new()
        });
        self.m().root = <Tagged<ConsString>>::new();
        self.reset(cons_string, offset);
    }

    #[inline]
    pub unsafe fn reset(&self, cons_string: Tagged<ConsString>, offset: u32) {
        self.m().depth = 0;
        // Next will always return nullptr.
        if cons_string.base.is_null() {
            return;
        }
        self.initialize(cons_string, offset);
    }

    /// Returns nullptr when complete. The offset_out parameter will be set to the
    /// offset within the returned segment that the user should start looking at,
    /// to match the offset passed into the constructor or Reset -- this will only
    /// be non-zero immediately after construction or Reset, and only if those had
    /// a non-zero offset.
    #[inline]
    pub unsafe fn next(&self, offset_out: Ptr<u32>) -> Tagged<String> {
        *offset_out.m() = 0;
        if self.depth == 0 {
            return Tagged::new();
        }
        self.continue_(offset_out)
    }

    pub const STACK_SIZE: i32 = 32;

    /// Use a mask instead of doing modulo operations for stack wrapping.
    pub const DEPTH_MASK: i32 = Self::STACK_SIZE - 1;

    #[inline]
    pub unsafe fn stack_blown(&self) -> bool { self.maximum_depth.wrapping_sub(self.depth) == Self::STACK_SIZE }
}

// Include the non-inl header before the rest of the headers.

// Has to be the last include (doesn't have include guards):

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SharedStringAccessGuardIfNeeded {
    pub mutex_guard: OptionalMutexGuard,
}

impl SharedStringAccessGuardIfNeeded {
    #[inline]
    pub unsafe fn destroy(&self) { self.mutex_guard.destroy(); }

    /// Creates no MutexGuard for the string access since it was
    /// called from the main thread.
    #[inline]
    pub unsafe fn with_isolate(isolate: Ptr<Isolate>) -> Self { Self { mutex_guard: OptionalMutexGuard::new() } }

    /// Creates a MutexGuard for the string access if it was called
    /// from a background thread.
    #[inline]
    pub unsafe fn construct(&self, local_isolate: Ptr<LocalIsolate>) {
        self.m().mutex_guard = OptionalMutexGuard::new();
        if Self::is_needed(local_isolate) {
            self.mutex_guard
                .emplace_with_arg_2::<Ptr<Mutex>, Ptr<Mutex>>(Ptr::to(&mut local_isolate.internalized_string_access()));
        }
    }

    /// Slow version which gets the isolate from the String.
    #[inline]
    pub unsafe fn construct_from_string(&self, str_: Tagged<String>) {
        self.m().mutex_guard = OptionalMutexGuard::new();
        let isolate = Self::get_isolate_if_needed(str_);
        if !isolate.is_null() {
            self.mutex_guard
                .emplace_with_arg_2::<Ptr<Mutex>, Ptr<Mutex>>(Ptr::to(&mut isolate.internalized_string_access()));
        }
    }

    #[inline]
    pub unsafe fn construct_with_str(&self, str_: Tagged<String>, local_isolate: Ptr<LocalIsolate>) {
        self.m().mutex_guard = OptionalMutexGuard::new();
        if Self::is_needed_string(str_, local_isolate) {
            self.mutex_guard
                .emplace_with_arg_2::<Ptr<Mutex>, Ptr<Mutex>>(Ptr::to(&mut local_isolate.internalized_string_access()));
        }
    }

    #[inline]
    pub unsafe fn not_needed(ret: Ptr<Self>) { *ret.m() = Self::new(); }

    #[inline]
    pub unsafe fn is_needed_string(str_: Tagged<String>, local_isolate: Ptr<LocalIsolate>) -> bool {
        Self::is_needed(local_isolate) && Self::is_needed_string_bool(str_, false)
    }

    #[inline]
    pub unsafe fn is_needed_string_bool(str_: Tagged<String>, check_local_heap: bool) -> bool {
        if check_local_heap {
            let current = LocalHeap::try_get_current();
            if current.is_null() {
                // GC worker threads may access the string content but do not have a
                // LocalHeap.
                rt::dcheck!(matches!(Isolate::Current().heap_mut().gc_state(), HeapState::MARK_COMPACT));
                return false;
            } else if current.is_main_thread() {
                // Don't acquire the lock for the main thread.
                return false;
            }
        }
        if ReadOnlyHeap::contains_heap_object(str_.base) {
            // Don't acquire lock for strings in ReadOnlySpace.
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn is_needed(local_isolate: Ptr<LocalIsolate>) -> bool {
        // TODO(leszeks): Remove the nullptr check for local_isolate.
        !local_isolate.is_null() && !local_isolate.heap_mut().is_main_thread()
    }

    /// Default constructor and move constructor required for the not_needed()
    /// static constructor.
    #[inline]
    pub unsafe fn new() -> Self { Self { mutex_guard: OptionalMutexGuard::new() } }

    /// Returns the Isolate from the String if we need it for the lock.
    #[inline]
    pub unsafe fn get_isolate_if_needed(str_: Tagged<String>) -> Ptr<Isolate> {
        if !Self::is_needed_string_bool(str_, true) {
            return Ptr::null();
        }
        rt::dcheck!(!ReadOnlyHeap::contains_heap_object(str_.base));
        let mut isolate = Isolate::Current();
        // For strings in the shared space we need the shared space isolate instead
        // of the current isolate.
        if HeapLayout::in_writable_shared_space(str_.base) {
            isolate = isolate.shared_space_isolate();
        }
        rt::dcheck!(isolate.heap_mut() == Heap::from_writable_heap_object(str_.base));
        isolate
    }
}

impl rt::Destroy for SharedStringAccessGuardIfNeeded {
    #[inline(always)]
    unsafe fn destroy(this: *mut SharedStringAccessGuardIfNeeded) { SharedStringAccessGuardIfNeeded::destroy(&*this) }
}

impl String {
    #[inline]
    pub unsafe fn length(&self) -> u32 { self.length }

    #[inline]
    pub unsafe fn length_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> u32 {
        AsAtomic32::acquire_load_const(self.length.p())
    }

    #[inline]
    pub unsafe fn set_length(&self, value: u32) {
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(self.length.p(), value);
    }

    #[inline]
    pub unsafe fn set_length_with_release_store_tag(&self, value: u32, p2: ReleaseStoreTag) {
        AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(self.length.p(), value);
    }
}

impl StringShape {
    #[inline(always)]
    pub unsafe fn new(str_: Tagged<String>) -> Self { Self::from_map(str_.map_with_tag(ACQUIRE_LOAD)) }

    #[inline(always)]
    // DCHECK(Is<Map>(map));
    // DCHECK(HeapLayout::in_read_only_space(map));
    // DCHECK(InstanceTypeChecker::IsString(map));
    // DCHECK(InstanceTypeChecker::IsString(map_or_type()));
    pub unsafe fn from_map(map: Tagged<Map>) -> Self { Self { map } }

    #[inline]
    pub unsafe fn map_or_type(self) -> Tagged<Map> { self.map }

    #[inline(always)]
    pub unsafe fn is_one_byte(self) -> bool { is_one_byte_string_map(self.map_or_type()) }

    #[inline(always)]
    pub unsafe fn is_two_byte(self) -> bool { is_two_byte_string_map(self.map_or_type()) }

    #[inline(always)]
    // DCHECK(valid());
    pub unsafe fn is_internalized(self) -> bool { is_internalized_string_map(self.map_or_type()) }

    #[inline(always)]
    pub unsafe fn is_cons(self) -> bool { is_cons_string_map(self.map_or_type()) }

    #[inline(always)]
    pub unsafe fn is_thin(self) -> bool { is_thin_string_map(self.map_or_type()) }

    #[inline(always)]
    pub unsafe fn is_sliced(self) -> bool { is_sliced_string_map(self.map_or_type()) }

    #[inline(always)]
    pub unsafe fn is_indirect(self) -> bool { is_indirect_string(self.map_or_type()) }

    #[inline(always)]
    pub unsafe fn is_direct(self) -> bool { is_direct_string(self.map_or_type()) }

    #[inline(always)]
    pub unsafe fn is_external(self) -> bool { is_external_string_map(self.map_or_type()) }

    #[inline(always)]
    pub unsafe fn is_sequential(self) -> bool { is_seq_string_map(self.map_or_type()) }

    #[inline(always)]
    pub unsafe fn is_uncached_external(self) -> bool { is_uncached_external_string_map(self.map_or_type()) }

    #[inline(always)]
    pub unsafe fn is_shared(self) -> bool { is_shared_string_map(self.map_or_type()) }
}

/// V8_NOINLINE to disable inlining, inline to allow multiple definitions.
#[inline(never)]
pub unsafe fn try_report_unreachable(string: Tagged<String>, map: Tagged<Map>) -> bool {
    if *TRY_REPORT_UNREACHABLE_RECURSION.p() > 0 {
        // On a recursive failure, dispatch onto the empty string. This will
        // likely cause out-of-bounds reads or potentially some other failure, but
        // this is ok since we're already dying and it prevents stack overflow.
        return false;
    }
    *TRY_REPORT_UNREACHABLE_RECURSION.p().m() = (*TRY_REPORT_UNREACHABLE_RECURSION.p()).wrapping_add(1);
    Isolate::Current().push_stack_trace_and_die(
        c"invalid string dispatch".p(),
        Ptr::new(string.ptr() as *mut rt::c_void),
        Ptr::new(map.ptr() as *mut rt::c_void),
        Ptr::null(),
        Ptr::null(),
        Ptr::null(),
        Ptr::null(),
    )
}

rt::thread_local! { pub static TRY_REPORT_UNREACHABLE_RECURSION: i32; }

pub trait CallWithStr: Sized {
    unsafe fn call(&self, str_: Tagged<SeqTwoByteString>) -> FastJsonStringifierResult;
}

pub trait CallWithStrExternalTwoByteString: Sized {
    unsafe fn call(&self, str_: Tagged<ExternalTwoByteString>) -> FastJsonStringifierResult;
}

impl StringShape {
    #[inline(always)]
    pub unsafe fn dispatch_to_specific_type_get_impl_closure(
        &self,
        string: Tagged<String>,
        dispatcher: Ptr<GetImplClosure>,
    ) -> i32 {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // DCHECK(IsValidFor(string));
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::compress_object(self.map.base.base.ptr());
        if map <= UniqueMapRangeOfStringType::SEQ_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return dispatcher.call_seq_one_byte_string(unchecked_cast_2(string)) as i32;
            } else {
                return dispatcher.call_seq_two_byte_string(unchecked_cast_2(string)) as i32;
            }
        }
        if map <= UniqueMapRangeOfStringType::EXTERNAL_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return dispatcher.call_external_one_byte_string(unchecked_cast_2(string)) as i32;
            } else {
                return dispatcher.call_external_two_byte_string(unchecked_cast_2(string)) as i32;
            }
        }
        if map <= UniqueMapRangeOfStringType::CONS_STRING.second {
            return dispatcher.call_cons_string(unchecked_cast_2(string)) as i32;
        }
        if map <= UniqueMapRangeOfStringType::SLICED_STRING.second {
            return dispatcher.call_sliced_string(unchecked_cast_2(string)) as i32;
        }
        if map <= UniqueMapRangeOfStringType::THIN_STRING.second {
            return dispatcher.call_thin_string(unchecked_cast_2(string)) as i32;
        }
        if !try_report_unreachable(string, self.map) {
            return dispatcher.call_seq_one_byte_string(unchecked_cast_read_only(get_read_only_roots().empty_string()))
                as i32;
        }
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dispatch_to_specific_type_serialize_js_primitive_wrapper_closure<T: Copy>(
        &self,
        string: Tagged<String>,
        dispatcher: Ptr<
            OverloadSerializeJSPrimitiveWrapperClosure<
                FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5<T>,
                FastJsonStringifierSerializeJSPrimitiveWrapperClosure<T>,
                FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6<T>,
                FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<T>,
                FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7<T>,
                FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3<T>,
                FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4<T>,
            >,
        >,
    ) -> FastJsonStringifierResult
    where
        FastJsonStringifier<T>: WriteQuotedString<T, u8, false>,
        FastJsonStringifierSerializeJSPrimitiveWrapperClosure<T>: CallWithStr,
        FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<T>: CallWithStrExternalTwoByteString,
    {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // DCHECK(IsValidFor(string));
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::compress_object(self.map.base.base.ptr());
        if map <= UniqueMapRangeOfStringType::SEQ_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return dispatcher.call(unchecked_cast_2(string));
            } else {
                return <FastJsonStringifierSerializeJSPrimitiveWrapperClosure<T> as CallWithStr>::call(
                    &dispatcher.base_closure_,
                    unchecked_cast_2::<_, Tagged<SeqTwoByteString>>(string),
                );
            }
        }
        if map <= UniqueMapRangeOfStringType::EXTERNAL_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return dispatcher.base_closure__.call(unchecked_cast_2(string));
            } else {
                return <FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<T> as CallWithStrExternalTwoByteString>::call(&dispatcher.base_closure___, unchecked_cast_2::<_, Tagged<ExternalTwoByteString>>(string));
            }
        }
        if map <= UniqueMapRangeOfStringType::CONS_STRING.second {
            return dispatcher
                .cast::<FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3<T>>()
                .call(unchecked_cast_2(string));
        }
        if map <= UniqueMapRangeOfStringType::SLICED_STRING.second {
            return dispatcher
                .cast::<FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4<T>>()
                .call(unchecked_cast_2(string));
        }
        if map <= UniqueMapRangeOfStringType::THIN_STRING.second {
            return dispatcher.base_closure____.call(unchecked_cast_2(string));
        }
        if !try_report_unreachable(string, self.map) {
            return dispatcher.call(unchecked_cast_read_only(get_read_only_roots().empty_string()));
        }
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dispatch_to_specific_type_visit_flat_closure<T: Copy>(
        &self,
        string: Tagged<String>,
        dispatcher: Ptr<
            Overload<
                StringVisitFlatClosure<T>,
                StringVisitFlatClosure_2<T>,
                StringVisitFlatClosure_3<T>,
                StringVisitFlatClosure_4<T>,
                StringVisitFlatClosure_6<T>,
                StringVisitFlatClosure_7<T>,
                StringVisitFlatClosure_5<T>,
            >,
        >,
    ) -> optional_3<Tagged<ConsString>>
    where
        StringVisitFlatClosure<T>: CallWithValue,
        StringVisitFlatClosure_2<T>: CallWithValueSeqTwoByteString,
        StringVisitFlatClosure_3<T>: CallWithValueExternalOneByteString,
        StringVisitFlatClosure_4<T>: CallWithValueExternalTwoByteString,
    {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // DCHECK(IsValidFor(string));
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::compress_object(self.map.base.base.ptr());
        if map <= UniqueMapRangeOfStringType::SEQ_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return optional_3::from_value(<StringVisitFlatClosure<T> as CallWithValue>::call(
                    &dispatcher,
                    unchecked_cast_2::<_, Tagged<SeqOneByteString>>(string),
                ));
            } else {
                return optional_3::from_value(<StringVisitFlatClosure_2<T> as CallWithValueSeqTwoByteString>::call(
                    &dispatcher.base_closure_,
                    unchecked_cast_2::<_, Tagged<SeqTwoByteString>>(string),
                ));
            }
        }
        if map <= UniqueMapRangeOfStringType::EXTERNAL_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return optional_3::from_value(
                    <StringVisitFlatClosure_3<T> as CallWithValueExternalOneByteString>::call(
                        &dispatcher.base_closure__,
                        unchecked_cast_2::<_, Tagged<ExternalOneByteString>>(string),
                    ),
                );
            } else {
                return optional_3::from_value(
                    <StringVisitFlatClosure_4<T> as CallWithValueExternalTwoByteString>::call(
                        &dispatcher.base_closure___,
                        unchecked_cast_2::<_, Tagged<ExternalTwoByteString>>(string),
                    ),
                );
            }
        }
        if map <= UniqueMapRangeOfStringType::CONS_STRING.second {
            return optional_3::from_value(
                dispatcher.cast::<StringVisitFlatClosure_5<T>>().call(unchecked_cast_2(string)),
            );
        }
        if map <= UniqueMapRangeOfStringType::SLICED_STRING.second {
            return optional_3::from_nullopt_t(dispatcher.base_closure____.call(unchecked_cast_2(string)));
        }
        if map <= UniqueMapRangeOfStringType::THIN_STRING.second {
            return optional_3::from_nullopt_t(dispatcher.base_closure_____.call(unchecked_cast_2(string)));
        }
        if !try_report_unreachable(string, self.map) {
            return optional_3::from_value(<StringVisitFlatClosure<T> as CallWithValue>::call(
                &dispatcher,
                unchecked_cast_read_only::<_, Tagged<SeqOneByteString>>(get_read_only_roots().empty_string()),
            ));
        }
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dispatch_to_specific_type<const N: i32, T: Copy>(
        &self,
        string: Tagged<String>,
        dispatcher: Ptr<
            Overload_2<
                StringIsEqualToImplClosure<N, T>,
                StringIsEqualToImplClosure_2<N, T>,
                StringIsEqualToImplClosure_3<N, T>,
                StringIsEqualToImplClosure_4<N, T>,
                StringIsEqualToImplClosure_5<N, T>,
                StringIsEqualToImplClosure_6<N, T>,
                StringIsEqualToImplClosure_7<N, T>,
            >,
        >,
    ) -> optional_2<bool>
    where
        Ptr<u8>: CompareCharsEqual<T>,
        Ptr<u16>: CompareCharsEqual<T>,
    {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // DCHECK(IsValidFor(string));
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::compress_object(self.map.base.base.ptr());
        if map <= UniqueMapRangeOfStringType::SEQ_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return optional_2::from_value(dispatcher.call(unchecked_cast_2(string)));
            } else {
                return optional_2::from_value(dispatcher.base_closure_.call(unchecked_cast_2(string)));
            }
        }
        if map <= UniqueMapRangeOfStringType::EXTERNAL_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return optional_2::from_value(dispatcher.base_closure__.call(unchecked_cast_2(string)));
            } else {
                return optional_2::from_value(dispatcher.base_closure___.call(unchecked_cast_2(string)));
            }
        }
        if map <= UniqueMapRangeOfStringType::CONS_STRING.second {
            return optional_2::from_value(dispatcher.base_closure_____.call(unchecked_cast_2(string)));
        }
        if map <= UniqueMapRangeOfStringType::SLICED_STRING.second {
            return optional_2::from_nullopt_t(dispatcher.base_closure____.call(unchecked_cast_2(string)));
        }
        if map <= UniqueMapRangeOfStringType::THIN_STRING.second {
            return optional_2::from_nullopt_t(dispatcher.base_closure______.call(unchecked_cast_2(string)));
        }
        if !try_report_unreachable(string, self.map) {
            return optional_2::from_value(
                dispatcher.call(unchecked_cast_read_only(get_read_only_roots().empty_string())),
            );
        }
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dispatch_to_specific_type_write_to_flat_closure<T: Copy>(
        &self,
        string: Tagged<String>,
        dispatcher: Ptr<
            Overload_2<
                StringWriteToFlatClosure_2<T>,
                StringWriteToFlatClosure_3<T>,
                StringWriteToFlatClosure_4<T>,
                StringWriteToFlatClosure_5<T>,
                StringWriteToFlatClosure<T>,
                StringWriteToFlatClosure_6<T>,
                StringWriteToFlatClosure_7<T>,
            >,
        >,
    ) -> bool
    where
        *mut T: CopyChars<u8> + CopyChars<u16>,
        StringWriteToFlatClosure<T>: Call,
    {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // DCHECK(IsValidFor(string));
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::compress_object(self.map.base.base.ptr());
        if map <= UniqueMapRangeOfStringType::SEQ_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return dispatcher.call(unchecked_cast_2(string));
            } else {
                return dispatcher.base_closure_.call(unchecked_cast_2(string));
            }
        }
        if map <= UniqueMapRangeOfStringType::EXTERNAL_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return dispatcher.base_closure__.call(unchecked_cast_2(string));
            } else {
                return dispatcher.base_closure___.call(unchecked_cast_2(string));
            }
        }
        if map <= UniqueMapRangeOfStringType::CONS_STRING.second {
            return <StringWriteToFlatClosure<T> as Call>::call(
                &dispatcher.base_closure____,
                unchecked_cast_2::<_, Tagged<ConsString>>(string),
            );
        }
        if map <= UniqueMapRangeOfStringType::SLICED_STRING.second {
            return dispatcher.base_closure_____.call(unchecked_cast_2(string));
        }
        if map <= UniqueMapRangeOfStringType::THIN_STRING.second {
            return dispatcher.base_closure______.call(unchecked_cast_2(string));
        }
        if !try_report_unreachable(string, self.map) {
            return dispatcher.call(unchecked_cast_read_only(get_read_only_roots().empty_string()));
        }
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dispatch_to_specific_type_write_non_cons_to_flat2_closure<T: Copy>(
        &self,
        string: Tagged<String>,
        dispatcher: Ptr<
            Overload<
                WriteNonConsToFlat2Closure_2<T>,
                WriteNonConsToFlat2Closure_3<T>,
                WriteNonConsToFlat2Closure_4<T>,
                WriteNonConsToFlat2Closure_5<T>,
                WriteNonConsToFlat2Closure_6<T>,
                WriteNonConsToFlat2Closure_7<T>,
                WriteNonConsToFlat2Closure<T>,
            >,
        >,
    ) -> Ptr<T>
    where
        *mut T: CopyChars<u8> + CopyChars<u16>,
    {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // DCHECK(IsValidFor(string));
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::compress_object(self.map.base.base.ptr());
        if map <= UniqueMapRangeOfStringType::SEQ_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return dispatcher.call(unchecked_cast_2(string));
            } else {
                return dispatcher.base_closure_.call(unchecked_cast_2(string));
            }
        }
        if map <= UniqueMapRangeOfStringType::EXTERNAL_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return dispatcher.base_closure__.call(unchecked_cast_2(string));
            } else {
                return dispatcher.base_closure___.call(unchecked_cast_2(string));
            }
        }
        if map <= UniqueMapRangeOfStringType::CONS_STRING.second {
            return dispatcher.cast::<WriteNonConsToFlat2Closure<T>>().call(unchecked_cast_2(string));
        }
        if map <= UniqueMapRangeOfStringType::SLICED_STRING.second {
            return dispatcher.base_closure____.call(unchecked_cast_2(string));
        }
        if map <= UniqueMapRangeOfStringType::THIN_STRING.second {
            return dispatcher.base_closure_____.call(unchecked_cast_2(string));
        }
        if !try_report_unreachable(string, self.map) {
            return dispatcher.call(unchecked_cast_read_only(get_read_only_roots().empty_string()));
        }
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dispatch_to_specific_type_is_fast_key_closure(
        &self,
        string: Tagged<String>,
        dispatcher: Ptr<Overload255<IsFastKeyClosure_2, IsFastKeyClosure_3>>,
    ) -> bool {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // DCHECK(IsValidFor(string));
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::compress_object(self.map.base.base.ptr());
        if map <= UniqueMapRangeOfStringType::SEQ_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return dispatcher.call(unchecked_cast_2(string));
            } else {
                return dispatcher
                    .cast::<IsFastKeyClosure>()
                    .call(Tagged::from_tagged(unchecked_cast_2::<_, Tagged<SeqTwoByteString>>(string)));
            }
        }
        if map <= UniqueMapRangeOfStringType::EXTERNAL_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return dispatcher.base_closure_.call(unchecked_cast_2(string));
            } else {
                return dispatcher
                    .cast::<IsFastKeyClosure>()
                    .call(Tagged::from_tagged(unchecked_cast_2::<_, Tagged<ExternalTwoByteString>>(string)));
            }
        }
        if map <= UniqueMapRangeOfStringType::CONS_STRING.second {
            return dispatcher
                .cast::<IsFastKeyClosure>()
                .call(Tagged::from_tagged(unchecked_cast_2::<_, Tagged<ConsString>>(string)));
        }
        if map <= UniqueMapRangeOfStringType::SLICED_STRING.second {
            return dispatcher
                .cast::<IsFastKeyClosure>()
                .call(Tagged::from_tagged(unchecked_cast_2::<_, Tagged<SlicedString>>(string)));
        }
        if map <= UniqueMapRangeOfStringType::THIN_STRING.second {
            return dispatcher
                .cast::<IsFastKeyClosure>()
                .call(Tagged::from_tagged(unchecked_cast_2::<_, Tagged<ThinString>>(string)));
        }
        if !try_report_unreachable(string, self.map) {
            return dispatcher.call(unchecked_cast_read_only(get_read_only_roots().empty_string()));
        }
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dispatch_to_specific_type_get_flat_content_from_direct_string_closure(
        &self,
        ret: Ptr<FlatContent>,
        string: Tagged<String>,
        dispatcher: Ptr<OverloadGetFlatContentFromDirectStringClosure>,
    ) {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // DCHECK(IsValidFor(string));
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::compress_object(self.map.base.base.ptr());
        if map <= UniqueMapRangeOfStringType::SEQ_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                StringGetFlatContentFromDirectStringClosure_2::call(&*dispatcher, ret, unchecked_cast_2(string));
                return;
            } else {
                dispatcher.base_closure_.call(ret, unchecked_cast_2(string));
                return;
            }
        }
        if map <= UniqueMapRangeOfStringType::EXTERNAL_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                dispatcher.base_closure__.call(ret, unchecked_cast_2(string));
                return;
            } else {
                dispatcher.base_closure___.call(ret, unchecked_cast_2(string));
                return;
            }
        }
        if map <= UniqueMapRangeOfStringType::CONS_STRING.second {
            dispatcher
                .cast::<StringGetFlatContentFromDirectStringClosure>()
                .call(ret, Tagged::from_tagged(unchecked_cast_2::<_, Tagged<ConsString>>(string)));
            return;
        }
        if map <= UniqueMapRangeOfStringType::SLICED_STRING.second {
            dispatcher
                .cast::<StringGetFlatContentFromDirectStringClosure>()
                .call(ret, Tagged::from_tagged(unchecked_cast_2::<_, Tagged<SlicedString>>(string)));
            return;
        }
        if map <= UniqueMapRangeOfStringType::THIN_STRING.second {
            dispatcher
                .cast::<StringGetFlatContentFromDirectStringClosure>()
                .call(ret, Tagged::from_tagged(unchecked_cast_2::<_, Tagged<ThinString>>(string)));
            return;
        }
        if !try_report_unreachable(string, self.map) {
            StringGetFlatContentFromDirectStringClosure_2::call(
                &*dispatcher,
                ret,
                unchecked_cast_read_only(get_read_only_roots().empty_string()),
            );
            return;
        }
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dispatch_to_specific_type_address_of_character_at_closure(
        &self,
        string: Tagged<String>,
        dispatcher: Ptr<OverloadAddressOfCharacterAtClosure>,
    ) -> Ptr<u8> {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // DCHECK(IsValidFor(string));
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::compress_object(self.map.base.base.ptr());
        if map <= UniqueMapRangeOfStringType::SEQ_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return StringAddressOfCharacterAtClosure_2::call(&*dispatcher, unchecked_cast_2(string));
            } else {
                return dispatcher.base_closure_.call(unchecked_cast_2(string));
            }
        }
        if map <= UniqueMapRangeOfStringType::EXTERNAL_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return dispatcher.base_closure__.call(unchecked_cast_2(string));
            } else {
                return dispatcher.base_closure___.call(unchecked_cast_2(string));
            }
        }
        if map <= UniqueMapRangeOfStringType::CONS_STRING.second {
            return dispatcher
                .cast::<StringAddressOfCharacterAtClosure>()
                .call(Tagged::from_tagged(unchecked_cast_2::<_, Tagged<ConsString>>(string)));
        }
        if map <= UniqueMapRangeOfStringType::SLICED_STRING.second {
            return dispatcher
                .cast::<StringAddressOfCharacterAtClosure>()
                .call(Tagged::from_tagged(unchecked_cast_2::<_, Tagged<SlicedString>>(string)));
        }
        if map <= UniqueMapRangeOfStringType::THIN_STRING.second {
            return dispatcher
                .cast::<StringAddressOfCharacterAtClosure>()
                .call(Tagged::from_tagged(unchecked_cast_2::<_, Tagged<ThinString>>(string)));
        }
        if !try_report_unreachable(string, self.map) {
            return StringAddressOfCharacterAtClosure_2::call(
                &*dispatcher,
                unchecked_cast_read_only(get_read_only_roots().empty_string()),
            );
        }
        unreachable!()
    }
}

pub trait CallWithValue: Sized {
    unsafe fn call(&self, s: Tagged<SeqOneByteString>) -> Tagged<ConsString>;
}

pub trait CallWithValueSeqTwoByteString: Sized {
    unsafe fn call(&self, s: Tagged<SeqTwoByteString>) -> Tagged<ConsString>;
}

pub trait CallWithValueExternalOneByteString: Sized {
    unsafe fn call(&self, s: Tagged<ExternalOneByteString>) -> Tagged<ConsString>;
}

pub trait CallWithValueExternalTwoByteString: Sized {
    unsafe fn call(&self, s: Tagged<ExternalTwoByteString>) -> Tagged<ConsString>;
}

pub trait Call: Sized {
    unsafe fn call(&self, cons_string: Tagged<ConsString>) -> bool;
}

rt::forward!(StringShape as DispatchToSpecificType<GetImplClosure, i32>: dispatch_to_specific_type(&self, string: Tagged<String>, dispatcher: Ptr<GetImplClosure>) -> i32 = Self::dispatch_to_specific_type_get_impl_closure);

impl<T: Copy>
    DispatchToSpecificType<
        OverloadSerializeJSPrimitiveWrapperClosure<
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4<T>,
        >,
        FastJsonStringifierResult,
    > for StringShape
where
    FastJsonStringifier<T>: WriteQuotedString<T, u8, false>,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure<T>: CallWithStr,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<T>: CallWithStrExternalTwoByteString,
{
    #[inline(always)]
    unsafe fn dispatch_to_specific_type(
        &self,
        string: Tagged<String>,
        dispatcher: Ptr<
            OverloadSerializeJSPrimitiveWrapperClosure<
                FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5<T>,
                FastJsonStringifierSerializeJSPrimitiveWrapperClosure<T>,
                FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6<T>,
                FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<T>,
                FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7<T>,
                FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3<T>,
                FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4<T>,
            >,
        >,
    ) -> FastJsonStringifierResult {
        StringShape::dispatch_to_specific_type_serialize_js_primitive_wrapper_closure::<T>(self, string, dispatcher)
    }
}

rt::forward!(StringShape as DispatchToSpecificType<Overload255<IsFastKeyClosure_2, IsFastKeyClosure_3>, bool>: dispatch_to_specific_type(&self, string: Tagged<String>, dispatcher: Ptr<Overload255<IsFastKeyClosure_2, IsFastKeyClosure_3>>) -> bool = Self::dispatch_to_specific_type_is_fast_key_closure);

impl<T: Copy>
    DispatchToSpecificType<
        Overload<
            StringVisitFlatClosure<T>,
            StringVisitFlatClosure_2<T>,
            StringVisitFlatClosure_3<T>,
            StringVisitFlatClosure_4<T>,
            StringVisitFlatClosure_6<T>,
            StringVisitFlatClosure_7<T>,
            StringVisitFlatClosure_5<T>,
        >,
        optional_3<Tagged<ConsString>>,
    > for StringShape
where
    StringVisitFlatClosure<T>: CallWithValue,
    StringVisitFlatClosure_2<T>: CallWithValueSeqTwoByteString,
    StringVisitFlatClosure_3<T>: CallWithValueExternalOneByteString,
    StringVisitFlatClosure_4<T>: CallWithValueExternalTwoByteString,
{
    #[inline(always)]
    unsafe fn dispatch_to_specific_type(
        &self,
        string: Tagged<String>,
        dispatcher: Ptr<
            Overload<
                StringVisitFlatClosure<T>,
                StringVisitFlatClosure_2<T>,
                StringVisitFlatClosure_3<T>,
                StringVisitFlatClosure_4<T>,
                StringVisitFlatClosure_6<T>,
                StringVisitFlatClosure_7<T>,
                StringVisitFlatClosure_5<T>,
            >,
        >,
    ) -> optional_3<Tagged<ConsString>> {
        StringShape::dispatch_to_specific_type_visit_flat_closure::<T>(self, string, dispatcher)
    }
}

impl<const N: i32, T: Copy>
    DispatchToSpecificType<
        Overload_2<
            StringIsEqualToImplClosure<N, T>,
            StringIsEqualToImplClosure_2<N, T>,
            StringIsEqualToImplClosure_3<N, T>,
            StringIsEqualToImplClosure_4<N, T>,
            StringIsEqualToImplClosure_5<N, T>,
            StringIsEqualToImplClosure_6<N, T>,
            StringIsEqualToImplClosure_7<N, T>,
        >,
        optional_2<bool>,
    > for StringShape
where
    Ptr<u8>: CompareCharsEqual<T>,
    Ptr<u16>: CompareCharsEqual<T>,
{
    #[inline(always)]
    unsafe fn dispatch_to_specific_type(
        &self,
        string: Tagged<String>,
        dispatcher: Ptr<
            Overload_2<
                StringIsEqualToImplClosure<N, T>,
                StringIsEqualToImplClosure_2<N, T>,
                StringIsEqualToImplClosure_3<N, T>,
                StringIsEqualToImplClosure_4<N, T>,
                StringIsEqualToImplClosure_5<N, T>,
                StringIsEqualToImplClosure_6<N, T>,
                StringIsEqualToImplClosure_7<N, T>,
            >,
        >,
    ) -> optional_2<bool> {
        StringShape::dispatch_to_specific_type::<N, T>(self, string, dispatcher)
    }
}

impl<T: Copy>
    DispatchToSpecificType<
        Overload_2<
            StringWriteToFlatClosure_2<T>,
            StringWriteToFlatClosure_3<T>,
            StringWriteToFlatClosure_4<T>,
            StringWriteToFlatClosure_5<T>,
            StringWriteToFlatClosure<T>,
            StringWriteToFlatClosure_6<T>,
            StringWriteToFlatClosure_7<T>,
        >,
        bool,
    > for StringShape
where
    *mut T: CopyChars<u8> + CopyChars<u16>,
    StringWriteToFlatClosure<T>: Call,
{
    #[inline(always)]
    unsafe fn dispatch_to_specific_type(
        &self,
        string: Tagged<String>,
        dispatcher: Ptr<
            Overload_2<
                StringWriteToFlatClosure_2<T>,
                StringWriteToFlatClosure_3<T>,
                StringWriteToFlatClosure_4<T>,
                StringWriteToFlatClosure_5<T>,
                StringWriteToFlatClosure<T>,
                StringWriteToFlatClosure_6<T>,
                StringWriteToFlatClosure_7<T>,
            >,
        >,
    ) -> bool {
        StringShape::dispatch_to_specific_type_write_to_flat_closure::<T>(self, string, dispatcher)
    }
}

impl StringShape {
    #[inline(always)]
    pub unsafe fn is_sequential_one_byte(self) -> bool {
        is_seq_string_map(self.map_or_type()) && is_one_byte_string_map(self.map_or_type())
    }

    #[inline(always)]
    pub unsafe fn is_sequential_two_byte(self) -> bool {
        is_seq_string_map(self.map_or_type()) && is_two_byte_string_map(self.map_or_type())
    }

    #[inline(always)]
    pub unsafe fn is_external_one_byte(self) -> bool {
        is_external_string_map(self.map_or_type()) && is_one_byte_string_map(self.map_or_type())
    }

    #[inline(always)]
    pub unsafe fn is_external_two_byte(self) -> bool {
        is_external_string_map(self.map_or_type()) && is_two_byte_string_map(self.map_or_type())
    }
}

const _: () =
    assert!(STRING_REPRESENTATION_AND_ENCODING_MASK == Internals::STRING_REPRESENTATION_AND_ENCODING_MASK as u32);

const _: () = assert!(STRING_ENCODING_MASK == Internals::STRING_ENCODING_MASK as u32);

const _: () = assert!(v8_primitive::StringEncoding::ONE_BYTE_ENCODING as u32 == kOneByteStringTag);

const _: () = assert!(v8_primitive::StringEncoding::TWO_BYTE_ENCODING as u32 == kTwoByteStringTag);

pub trait DispatchToSpecificType<TDispatcher, T>: Sized {
    unsafe fn dispatch_to_specific_type(&self, string: Tagged<String>, dispatcher: Ptr<TDispatcher>) -> T;
}

impl String {
    /// Run different behavior for each concrete string class type, to a
    /// dispatcher which is overloaded on that class.
    #[inline(always)]
    pub unsafe fn dispatch_to_specific_type<TDispatcher: Copy, T: Copy>(&self, dispatcher: Ptr<TDispatcher>) -> T
    where
        StringShape: DispatchToSpecificType<TDispatcher, T>,
    {
        <StringShape as DispatchToSpecificType<TDispatcher, T>>::dispatch_to_specific_type(
            &StringShape::new(Tagged::from_ptr(self.p())),
            Tagged::from_ptr(self.p()),
            dispatcher,
        )
    }

    /// Check if this string matches the given vector of characters, either as a
    /// whole string or just a prefix.
    ///
    /// The Isolate is passed as "evidence" that this call is on the main thread,
    /// and to distinguish from the LocalIsolate overload.
    #[inline]
    pub unsafe fn is_equal_to_with_isolate<const EQ_TYPE: i32, Char: Copy>(
        &self,
        str_: Vector<Char>,
        isolate: Ptr<Isolate>,
    ) -> bool
    where
        Ptr<u8>: CompareCharsEqual<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(this));
        rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
        self.is_equal_to_impl::<EQ_TYPE, _>(str_, t)
    }

    /// Check if this string matches the given vector of characters, either as a
    /// whole string or just a prefix.
    ///
    /// This is main-thread only, like the Isolate* overload, but additionally
    /// computes the PtrComprCageBase for is_equal_to_impl.
    #[inline]
    pub unsafe fn is_equal_to<const EQ_TYPE: i32, Char: Copy>(&self, str_: Vector<Char>) -> bool
    where
        Ptr<u8>: CompareCharsEqual<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(this));
        rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
        self.is_equal_to_impl::<EQ_TYPE, _>(str_, t)
    }

    /// Convenience method for the above using std::string_view instead.
    #[inline]
    pub unsafe fn is_equal_to_string_view<const EQ_TYPE: i32>(&self, str_: string_view) -> bool {
        self.is_equal_to::<EQ_TYPE, _>(Vector::with_data(str_.data(), str_.size()))
    }

    /// Check if this string matches the given vector of characters, either as a
    /// whole string or just a prefix.
    ///
    /// The LocalIsolate is passed to provide access to the string access lock,
    /// which is taken when reading the string's contents on a background thread.
    #[inline]
    pub unsafe fn is_equal_to_with_isolate_local_isolate<const EQ_TYPE: i32, Char: Copy>(
        &self,
        str_: Vector<Char>,
        isolate: Ptr<LocalIsolate>,
    ) -> bool
    where
        Ptr<u8>: CompareCharsEqual<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        rt::object!(access_guard = SharedStringAccessGuardIfNeeded::construct(isolate));
        self.is_equal_to_impl::<EQ_TYPE, _>(str_, access_guard)
    }

    /// Implementation of the IsEqualTo() public methods. Do not use directly.
    #[inline(always)]
    pub unsafe fn is_equal_to_impl<const EQ_TYPE: i32, Char: Copy>(
        &self,
        mut str_: Vector<Char>,
        access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    ) -> bool
    where
        Ptr<u8>: CompareCharsEqual<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        let mut len = str_.size();
        match EqualityType::from_raw(EQ_TYPE) {
            EqualityType::WholeString => {
                if self.length() as usize != len {
                    return false;
                }
            }
            EqualityType::Prefix => {
                if (self.length() as usize) < len {
                    return false;
                }
            }
            // DCHECK_EQ(length(), len);
            EqualityType::NoLengthCheck => {}
        }
        let mut no_gc = DisallowGarbageCollection::new();
        let mut slice_offset: u32 = 0;
        let mut string = Tagged::from_ptr(self.p());
        let mut data = str_.data();
        loop {
            let ret_: optional_2<bool> = {
                let mut t = rt::room::<
                    Overload_2<
                        StringIsEqualToImplClosure<EQ_TYPE, Char>,
                        StringIsEqualToImplClosure_2<EQ_TYPE, Char>,
                        StringIsEqualToImplClosure_3<EQ_TYPE, Char>,
                        StringIsEqualToImplClosure_4<EQ_TYPE, Char>,
                        StringIsEqualToImplClosure_5<EQ_TYPE, Char>,
                        StringIsEqualToImplClosure_6<EQ_TYPE, Char>,
                        StringIsEqualToImplClosure_7<EQ_TYPE, Char>,
                    >,
                >();
                string.dispatch_to_specific_type::<Overload_2<
                    StringIsEqualToImplClosure<EQ_TYPE, Char>,
                    StringIsEqualToImplClosure_2<EQ_TYPE, Char>,
                    StringIsEqualToImplClosure_3<EQ_TYPE, Char>,
                    StringIsEqualToImplClosure_4<EQ_TYPE, Char>,
                    StringIsEqualToImplClosure_5<EQ_TYPE, Char>,
                    StringIsEqualToImplClosure_6<EQ_TYPE, Char>,
                    StringIsEqualToImplClosure_7<EQ_TYPE, Char>,
                >, _>({
                    t.construct(
                        StringIsEqualToImplClosure::<EQ_TYPE, Char> {
                            no_gc: no_gc.p(),
                            access_guard,
                            slice_offset: slice_offset.p(),
                            data: data.p(),
                            len: len.p(),
                        },
                        StringIsEqualToImplClosure_2::<EQ_TYPE, Char> {
                            no_gc: no_gc.p(),
                            access_guard,
                            slice_offset: slice_offset.p(),
                            data: data.p(),
                            len: len.p(),
                        },
                        StringIsEqualToImplClosure_3::<EQ_TYPE, Char> {
                            slice_offset: slice_offset.p(),
                            data: data.p(),
                            len: len.p(),
                        },
                        StringIsEqualToImplClosure_4::<EQ_TYPE, Char> {
                            slice_offset: slice_offset.p(),
                            data: data.p(),
                            len: len.p(),
                        },
                        StringIsEqualToImplClosure_5::<EQ_TYPE, Char> {
                            slice_offset: slice_offset.p(),
                            string: string.p(),
                            _of: PhantomData,
                        },
                        StringIsEqualToImplClosure_6::<EQ_TYPE, Char> { str_: str_.p(), access_guard },
                        StringIsEqualToImplClosure_7::<EQ_TYPE, Char> { string: string.p(), _of: PhantomData },
                    );
                    t.p()
                })
            };
            if ret_.to_bool() {
                return *ret_.value_mut();
            }
        }
    }

    /// Out-of-line is_equal_to_impl for ConsString.
    #[inline(never)]
    pub unsafe fn is_cons_string_equal_to_impl<Char: Copy>(
        string: Tagged<ConsString>,
        str_: Vector<Char>,
        access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    ) -> bool
    where
        Ptr<u8>: CompareCharsEqual<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        // Already checked the len in is_equal_to_impl. Check GE rather than EQ in case
        // this is a prefix check.
        // DCHECK_GE(string->length(), str.size());
        rt::local!(
            iter = ConsStringIterator::construct_with_cons_string(cast::<ConsString, ConsString, _, _>(string), 0)
        );
        let remaining_str = str_;
        let mut offset: u32 = 0;
        let mut segment = iter.next(offset.p());
        while !segment.base.is_null() {
            // We create the iterator without an offset, so we should never have a
            // per-segment offset.
            // DCHECK_EQ(offset, 0);
            // Compare the individual segment against the appropriate subvector of the
            // remaining string.
            let len = (segment.length() as usize).min(remaining_str.size());
            let sub_str = remaining_str.sub_vector(0, len);
            if !segment.is_equal_to_impl::<{ EqualityType::NoLengthCheck as i32 }, _>(sub_str, access_guard) {
                return false;
            }
            remaining_str.add_assign(len);
            if remaining_str.empty() {
                break;
            }
            segment = iter.next(offset.p());
        }
        // DCHECK_EQ(remaining_str.data(), str.end());
        // DCHECK_EQ(remaining_str.size(), 0);
        true
    }

    /// Get chars from sequential or external strings.
    #[inline]
    pub unsafe fn get_direct_string_chars<Char: Copy>(
        &self,
        no_gc: Ptr<DisallowGarbageCollection>,
        access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    ) -> Ptr<Char>
    where
        Self: GetDirectStringChars<Char>,
    {
        <Self as GetDirectStringChars<Char>>::get_direct_string_chars(
            self,
            StringShape::new(Tagged::from_ptr(self.p())),
            *no_gc,
            access_guard,
        )
    }

    #[inline]
    pub unsafe fn visit_flat_visitor<Visitor: Copy>(
        mut visitor: Ptr<Visitor>,
        mut string: Tagged<Self>,
        offset: u32,
        access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    ) -> Tagged<ConsString>
    where
        StringVisitFlatClosure<Visitor>: CallWithValue,
        StringVisitFlatClosure_2<Visitor>: CallWithValueSeqTwoByteString,
        StringVisitFlatClosure_3<Visitor>: CallWithValueExternalOneByteString,
        StringVisitFlatClosure_4<Visitor>: CallWithValueExternalTwoByteString,
    {
        let mut no_gc = DisallowGarbageCollection::new();
        let mut slice_offset = offset;
        let length = string.length();
        // DCHECK_LE(offset, length);
        loop {
            let ret_: optional_3<Tagged<ConsString>> = {
                let mut t = rt::room::<
                    Overload<
                        StringVisitFlatClosure<Visitor>,
                        StringVisitFlatClosure_2<Visitor>,
                        StringVisitFlatClosure_3<Visitor>,
                        StringVisitFlatClosure_4<Visitor>,
                        StringVisitFlatClosure_6<Visitor>,
                        StringVisitFlatClosure_7<Visitor>,
                        StringVisitFlatClosure_5<Visitor>,
                    >,
                >();
                string.dispatch_to_specific_type::<Overload<
                    StringVisitFlatClosure<Visitor>,
                    StringVisitFlatClosure_2<Visitor>,
                    StringVisitFlatClosure_3<Visitor>,
                    StringVisitFlatClosure_4<Visitor>,
                    StringVisitFlatClosure_6<Visitor>,
                    StringVisitFlatClosure_7<Visitor>,
                    StringVisitFlatClosure_5<Visitor>,
                >, optional_3<Tagged<ConsString>>>({
                    t.construct(
                        StringVisitFlatClosure::<Visitor> {
                            visitor: visitor.p(),
                            no_gc: no_gc.p(),
                            access_guard,
                            slice_offset: slice_offset.p(),
                            length: length.p(),
                            offset: offset.p(),
                        },
                        StringVisitFlatClosure_2::<Visitor> {
                            visitor: visitor.p(),
                            no_gc: no_gc.p(),
                            access_guard,
                            slice_offset: slice_offset.p(),
                            length: length.p(),
                            offset: offset.p(),
                        },
                        StringVisitFlatClosure_3::<Visitor> {
                            visitor: visitor.p(),
                            slice_offset: slice_offset.p(),
                            length: length.p(),
                            offset: offset.p(),
                        },
                        StringVisitFlatClosure_4::<Visitor> {
                            visitor: visitor.p(),
                            slice_offset: slice_offset.p(),
                            length: length.p(),
                            offset: offset.p(),
                        },
                        StringVisitFlatClosure_6::<Visitor> {
                            slice_offset: slice_offset.p(),
                            string: string.p(),
                            _of: PhantomData,
                        },
                        StringVisitFlatClosure_7::<Visitor> { string: string.p(), _of: PhantomData },
                        StringVisitFlatClosure_5::<Visitor> { _empty: 0, _of: PhantomData },
                    );
                    t.p()
                })
            };
            if ret_.to_bool() {
                return *ret_.value_mut();
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Externalization.
    pub unsafe fn mark_for_externalization_during_gc<T: Copy, const N: bool>(
        &self,
        isolate: Ptr<Isolate>,
        resource: Ptr<T>,
    ) -> bool {
        let mut raw_hash = self.raw_hash_field_with_acquire_load_tag(ACQUIRE_LOAD);
        if Name::is_external_forwarding_index(raw_hash) {
            return false;
        }
        if Name::is_internalized_forwarding_index(raw_hash) {
            let forwarding_index =
                BitField::<u32, 4, 28, u32>::decode::<{ BIT_FIELD_MASK_4 }, { BIT_FIELD_SHIFT_4 }>(raw_hash) as i32;
            if !isolate.string_forwarding_table().try_update_external_resource::<_, N>(forwarding_index, resource) {
                // The external resource was concurrently updated by another thread.
                return false;
            }
            resource.cast::<ExternalStringResourceBase>().unaccount(isolate.cast());
            raw_hash = <BitField<bool, 3, 1>>::update::<{ <BitField<bool, 3, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_3 }>(
                raw_hash, true,
            );
            self.set_raw_hash_field_with_release_store_tag(raw_hash, RELEASE_STORE);
            return true;
        }
        // We need to store the hash in the forwarding table, as all non-external
        // shared strings are in-place internalizable. In case the string gets
        // internalized, we have to ensure that we can get the hash from the
        // forwarding table to satisfy the invariant that all internalized strings
        // have a computed hash value.
        if !Name::is_hash_field_computed(raw_hash) {
            raw_hash = self.ensure_raw_hash();
        }
        // DCHECK(is_hash_field_computed(raw_hash));
        resource.cast::<ExternalStringResourceBase>().unaccount(isolate.cast());
        let forwarding_index = isolate.string_forwarding_table().add_external_resource_and_hash::<_, N>(
            Tagged::from_ptr(self.p()),
            resource,
            raw_hash,
        );
        self.set_raw_hash_field_with_release_store_tag(
            Name::create_external_forwarding_index(forwarding_index as u32),
            RELEASE_STORE,
        );
        true
    }

    /// TODO(crbug.com/40096219): Unreachable, see supports_externalization().
    pub unsafe fn make_external_during_gc<T: Copy, const N: bool, U: Copy>(
        &self,
        isolate: Ptr<Isolate>,
        resource: Ptr<T>,
    ) where
        Ptr<Isolate>: ComputeExternalStringMap<N>,
    {
        // DCHECK_NE(isolate->heap()->gc_state(), Heap::NOT_IN_GC);
        let size = self.size(); // Byte size of the original string.
        // DCHECK_GE(size, sizeof(UncachedExternalString));
        // Morph the string to an external string by replacing the map and
        // reinitializing the fields.  This won't work if the space the existing
        // string occupies is too small for a regular external string.  Instead, we
        // resort to an uncached external string instead, omitting the field caching
        // the address of the backing store.  When we encounter uncached external
        // strings in generated code, we need to bailout to runtime.
        let new_map = <Ptr<Isolate> as ComputeExternalStringMap<N>>::compute_external_string_map(
            isolate,
            Tagged::from_ptr(self.p()),
            size,
        );
        // Byte size of the external String object.
        let new_size = self.size_from_map(new_map);
        // Shared strings are never indirect.
        // DCHECK(!StringShape(this).is_indirect());
        if !HeapLayout::in_any_large_space(TaggedHeapObject::from_heap_object(self.base.base.base.p())) {
            isolate.heap_mut().notify_object_size_change(
                TaggedHeapObject::from_heap_object(self.base.base.base.p()),
                size,
                new_size,
                ClearRecordedSlots::new(false),
            );
        }
        // The pointer table slots must be initialized before the new map is
        // installed. Otherwise, a GC marking thread may see the new map before the
        // slots are initialized and attempt to mark the (invalid) table entries as
        // alive.
        self.p().cast::<ExternalString>().init_pointer_table_fields_during_externalization(new_map, isolate);
        // This is run during GC when no sweeping is running, so updating the map can
        // be relaxed.
        self.set_map_no_write_barrier(isolate, new_map);
        let wrapper = ExternalStringResourceWrapper::make(isolate);
        wrapper.set_resource(resource.cast());
        let self_ = cast_ptr::<U, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug());
        self_.arrow().cast::<ExternalString>().set_resource_wrapper(isolate, wrapper);
        isolate.heap_mut().register_external_string(Tagged::from_ptr(self.p()));
    }

    /// Helper function for flattening strings.
    pub unsafe fn write_to_flat<SinkCharT: Copy>(source: Tagged<Self>, sink: Ptr<SinkCharT>, start: u32, length: u32)
    where
        *mut SinkCharT: CopyChars<u8> + CopyChars<SinkCharT> + CopyChars<u16>,
        Ptr<SinkCharT>: WriteNonConsBackwards,
        StringWriteToFlatClosure<SinkCharT>: Call,
    {
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(source));
        if length == 0 {
            return;
        }
        let no_gc = DisallowGarbageCollection::new();
        let shape = StringShape::new(source);
        if shape.is_sequential_one_byte() {
            synchronization_point_test_only!(string_view::of(c"StringWriteToFlatSeqOneByteString"));
            <*mut SinkCharT as CopyChars<u8>>::copy_chars(
                sink.raw(),
                cast::<SeqOneByteString, Self, _, Tagged<SeqOneByteString>>(source)
                    .get_chars(no_gc)
                    .offset(start as isize)
                    .raw(),
                length as usize,
            );
            return;
        }
        // All of a cons string is a common case (strings in {Array.p.join}, parts of
        // a string builder). write_to_flat2 adds up the lengths of the parts. So it is
        // not for background threads, which can meet a cons string that the main
        // thread is about to flatten, and not for sinks outside of the sandbox.
        if shape.is_cons() && start == 0 && length == source.length() && inside_sandbox(sink.raw() as usize) {
            synchronization_point_test_only!(string_view::of(c"StringWriteToFlatConsString"));
            {
                let a = cast::<ConsString, Self, _, Tagged<ConsString>>(source);
                rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
                Self::write_to_flat2(sink, a, 0, length, t, no_gc.p());
            }
            return;
        }
        rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
        Self::write_to_flat_with_access_guard(source, sink, start, length, t);
    }

    pub unsafe fn write_to_flat_with_access_guard<SinkCharT: Copy>(
        mut source: Tagged<Self>,
        mut sink: Ptr<SinkCharT>,
        mut start: u32,
        mut length: u32,
        access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    ) where
        *mut SinkCharT: CopyChars<u8> + CopyChars<u16>,
        StringWriteToFlatClosure<SinkCharT>: Call,
    {
        let mut no_gc = DisallowGarbageCollection::new();
        if length == 0 {
            return;
        }
        loop {
            // DCHECK_GT(length, 0);
            // DCHECK_LE(length, source->length());
            // DCHECK_LT(start, source->length());
            // DCHECK_LE(start + length, source->length());
            if {
                let mut t = rt::room::<
                    Overload_2<
                        StringWriteToFlatClosure_2<SinkCharT>,
                        StringWriteToFlatClosure_3<SinkCharT>,
                        StringWriteToFlatClosure_4<SinkCharT>,
                        StringWriteToFlatClosure_5<SinkCharT>,
                        StringWriteToFlatClosure<SinkCharT>,
                        StringWriteToFlatClosure_6<SinkCharT>,
                        StringWriteToFlatClosure_7<SinkCharT>,
                    >,
                >();
                source.dispatch_to_specific_type::<Overload_2<
                    StringWriteToFlatClosure_2<SinkCharT>,
                    StringWriteToFlatClosure_3<SinkCharT>,
                    StringWriteToFlatClosure_4<SinkCharT>,
                    StringWriteToFlatClosure_5<SinkCharT>,
                    StringWriteToFlatClosure<SinkCharT>,
                    StringWriteToFlatClosure_6<SinkCharT>,
                    StringWriteToFlatClosure_7<SinkCharT>,
                >, _>({
                    t.construct(
                        StringWriteToFlatClosure_2::<SinkCharT> {
                            sink: sink.p(),
                            no_gc: no_gc.p(),
                            access_guard,
                            start: start.p(),
                            length: length.p(),
                        },
                        StringWriteToFlatClosure_3::<SinkCharT> {
                            sink: sink.p(),
                            no_gc: no_gc.p(),
                            access_guard,
                            start: start.p(),
                            length: length.p(),
                        },
                        StringWriteToFlatClosure_4::<SinkCharT> {
                            sink: sink.p(),
                            start: start.p(),
                            length: length.p(),
                        },
                        StringWriteToFlatClosure_5::<SinkCharT> {
                            sink: sink.p(),
                            start: start.p(),
                            length: length.p(),
                        },
                        StringWriteToFlatClosure::<SinkCharT> {
                            start: start.p(),
                            length: length.p(),
                            sink: sink.p(),
                            access_guard,
                            source: source.p(),
                            no_gc: no_gc.p(),
                        },
                        StringWriteToFlatClosure_6::<SinkCharT> {
                            source: source.p(),
                            start: start.p(),
                            _of: PhantomData,
                        },
                        StringWriteToFlatClosure_7::<SinkCharT> { source: source.p(), _of: PhantomData },
                    );
                    t.p()
                })
            } {
                return;
            }
        }
    }

    /// Note: this write_to_flat variant is optimized for the common append-to-end
    /// string builder pattern. Unlike the more generic write_to_flat, it supports
    /// only full string serialization (and *not* substring extraction).
    ///
    /// TODO(jgruber): Rename this and helper functions. Change the signature to
    /// remove src_index and length arguments, which are required to be 0 and
    /// src->length() due to the implementation.
    ///
    /// `src_index` and `length` always refer to the desired substring within
    /// `src`. `dst` is guaranteed to fit `length`, and is written to
    /// starting at index 0.
    pub unsafe fn write_to_flat2<SinkCharT: Copy>(
        dst: Ptr<SinkCharT>,
        src: Tagged<ConsString>,
        src_index: u32,
        length: u32,
        aguard: Ptr<SharedStringAccessGuardIfNeeded>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) where
        Ptr<SinkCharT>: WriteNonConsBackwards,
        *mut SinkCharT: CopyChars<SinkCharT>,
    {
        // DCHECK_NE(length, 0);
        // DCHECK_LE(src_index + length, src->length());
        // Limitations of the current implementation, which only supports flattening
        // the entire string.
        // DCHECK_EQ(src_index, 0);
        // DCHECK_EQ(length, src->length());
        // See also: https://crbug.com/415407113.
        // DCHECK(Sandbox::current()->Contains(dst));
        // The most common form of cons strings are degenerate unbalanced left-heavy
        // binary trees (i.e. where `second` is a flat string and `first` another
        // cons string). This form is created when building a string by appending
        // repeatedly: `str = "a" + "b" + ... + "z";
        //
        // To optimize for this, we flatten in reverse-DFS order, i.e. right-to-left.
        // This way, such a tree needs no stack at all: `second` is written, and
        // `first` is next. Only where `second` is a cons string itself does `first`
        // have to wait.
        //
        // Note this implementation is highly tuned. Please don't change anything
        // without watching benchmark scores.

        let mut rdst = dst.offset(length as isize); // Reverse cursor.
        // What is still to be written, from left to right: strings, and as Smis the
        // lengths of strings that are equal to the one right of them. Their
        // characters are copied from there, so that a tree in which the same strings
        // occur again and again (as `String.prototype.repeat` makes them) takes no
        // longer than its result.
        rt::object!(SmallVector<usize, 32>, stack = <SmallVector<usize, 32>>::construct());
        let mut s = <Tagged<Self>>::from_tagged(src);
        loop {
            let mut shape = StringShape::new(s);
            while shape.is_cons() {
                let cons = cast::<ConsString, Self, _, Tagged<ConsString>>(s);
                let first = cons.first();
                let second = cons.second();
                shape = StringShape::new(second);
                if !shape.is_cons() && first.base.base.ne(second.base.base) {
                    rdst = <Ptr<SinkCharT> as WriteNonConsBackwards>::write_non_cons_backwards(
                        dst, rdst, second, shape, aguard, no_gc,
                    );
                    s = first;
                    shape = StringShape::new(s);
                    continue;
                }
                stack.push_back(if first.base.base.eq(second.base.base) {
                    Smi::from_int(first.length() as i32).ptr()
                } else {
                    first.base.base.ptr()
                });
                s = second;
            }
            rdst =
                <Ptr<SinkCharT> as WriteNonConsBackwards>::write_non_cons_backwards(dst, rdst, s, shape, aguard, no_gc);
            loop {
                if stack.empty() {
                    // DCHECK_EQ(rdst, dst);
                    return;
                }
                let next = TaggedObject::with_usize(*stack.back_mut());
                stack.pop_back(1);
                if !HeapObject::is_smi_object(next) {
                    s = cast::<Self, Object, _, Tagged<Self>>(next);
                    break;
                }
                let repeated = Smi::to_int(next) as u32;
                <*mut SinkCharT as CopyChars<SinkCharT>>::copy_chars(
                    rdst.offset((repeated as isize).wrapping_neg()).raw(),
                    rdst.raw(),
                    repeated as usize,
                );
                rdst = rdst.offset((repeated as isize).wrapping_neg());
            }
        }
    }

    /// Returns whether this string has only one-byte chars, i.e. all of them can
    /// be one-byte encoded.  This might be the case even if the string is
    /// two-byte.  Such strings may appear when the embedder prefers
    /// two-byte external representations even for one-byte data.
    #[inline]
    pub unsafe fn is_one_byte_representation(&self) -> bool { is_one_byte_string_map(self.map()) }

    #[inline]
    pub unsafe fn is_two_byte_representation(&self) -> bool { is_two_byte_string_map(self.map()) }

    /// Cons and slices have an encoding flag that may not represent the actual
    /// encoding of the underlying string.  This is taken into account here.
    /// This function is static because that helps it get inlined.
    /// Requires: string.is_flat()
    #[inline]
    pub unsafe fn is_one_byte_representation_underneath(mut string: Tagged<Self>) -> bool {
        loop {
            let type_ = string.map().instance_type() as u32;
            const { assert!((IS_INDIRECT_STRING_MASK & STRING_ENCODING_MASK) == 0) };
            // DCHECK(string->is_flat());
            match type_ & (IS_INDIRECT_STRING_MASK | STRING_ENCODING_MASK) {
                kOneByteStringTag => return true,
                kTwoByteStringTag => return false,
                // Cons, sliced, thin, strings need to go deeper.
                _ => {
                    string = string.get_underlying();
                }
            }
        }
    }
}

impl FlatStringReader {
    #[inline]
    pub unsafe fn get(&self, index: u32) -> u32 {
        if self.is_one_byte { self.get_as_u8(index) as u32 } else { self.get_as_u16(index) as u32 }
    }

    #[inline]
    pub unsafe fn get_as_u8(&self, index: u32) -> u8 {
        // DCHECK_EQ(is_one_byte, sizeof(Char) == 1);
        // DCHECK_LT(index, length);
        if size_of::<u8>() == 1 {
            *self.start.cast::<u8>().offset(index as isize)
        } else {
            *self.start.cast::<u16>().offset(index as isize) as u8
        }
    }

    #[inline]
    pub unsafe fn get_as_u16(&self, index: u32) -> u16 {
        // DCHECK_EQ(is_one_byte, sizeof(Char) == 1);
        // DCHECK_LT(index, length);
        if size_of::<u16>() == 1 {
            *self.start.cast::<u8>().offset(index as isize) as u16
        } else {
            *self.start.cast::<u16>().offset(index as isize)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequentialStringKey<Char> {
    pub base: StringTableKey,
    pub chars: Vector<Char>,
    pub one_byte_content: optional_2<bool>,
    pub internalized_string: DirectHandle<InternalizedString>,
}

rt::derives!([Char: Copy] SequentialStringKey<Char>, base: StringTableKey);

pub type OneByteStringKey = SequentialStringKey<u8>;

impl<Char: Copy> SequentialStringKey<Char> {
    #[inline]
    pub unsafe fn destroy(&self) { StringTableKey::destroy(self); }

    #[inline]
    pub unsafe fn is_match<IsolateT: Copy>(&self, isolate: Ptr<IsolateT>, s: Tagged<String>) -> bool
    where
        String: IsEqualTo<Char, IsolateT, { EqualityType::NoLengthCheck as i32 }>,
    {
        <String as IsEqualTo<Char, IsolateT, { EqualityType::NoLengthCheck as i32 }>>::is_equal_to(
            &s, self.chars, isolate,
        )
    }

    #[inline]
    // DCHECK(!internalized_string.is_null());
    pub unsafe fn get_handle_for_insertion(&self, isolate: Ptr<Isolate>) -> DirectHandle<InternalizedString> {
        self.internalized_string
    }
}

pub type TwoByteStringKey = SequentialStringKey<u16>;

impl OneByteStringKey {
    #[inline]
    pub unsafe fn construct(&self, chars: Vector<u8>, seed: HashSeed) {
        *self.p().cast::<StringTableKey>().m() = StringTableKey::new(0, chars.length() as u32);
        self.m().vptr = Ptr::new(rt::table!(SEQUENTIAL_STRING_KEY_U8_VTABLE));
        self.m().chars = chars;
        self.m().one_byte_content = optional_2::<bool>::new();
        self.m().internalized_string = <DirectHandle<InternalizedString>>::new();
        let raw_hash_field =
            StringHasher::hash_sequential_string(chars.begin(), chars.length() as u32, seed, self.one_byte_content.p());
        StringTableKey::set_raw_hash_field(self, raw_hash_field);
    }

    #[inline]
    pub unsafe fn new(raw_hash_field: i32, chars: Vector<u8>, convert: bool) -> Self {
        let mut this = Self {
            base: StringTableKey::new(raw_hash_field as u32, chars.length() as u32),
            chars,
            one_byte_content: optional_2::from_value(size_of::<u8>() == 1 || convert),
            internalized_string: DirectHandle::new(),
        };
        this.vptr = Ptr::new(rt::table!(SEQUENTIAL_STRING_KEY_U8_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn prepare_for_insertion_isolate(&self, isolate: Ptr<Isolate>) {
        self.m().internalized_string =
            <DirectHandle<InternalizedString>>::from_handle(isolate.factory().new_one_byte_internalized_string(
                Vector::<u8>::cast_u8(self.chars),
                StringTableKey::raw_hash_field(self),
            ));
    }

    #[inline]
    pub unsafe fn prepare_for_insertion_local_isolate(&self, isolate: Ptr<LocalIsolate>) {
        self.m().internalized_string =
            <DirectHandle<InternalizedString>>::from_handle(isolate.factory().new_one_byte_internalized_string(
                Vector::<u8>::cast_u8(self.chars),
                StringTableKey::raw_hash_field(self),
            ));
    }
}

impl TwoByteStringKey {
    #[inline]
    pub unsafe fn construct(&self, chars: Vector<u16>, seed: HashSeed) {
        *self.p().cast::<StringTableKey>().m() = StringTableKey::new(0, chars.length() as u32);
        self.m().vptr = Ptr::new(rt::table!(SEQUENTIAL_STRING_KEY_U16_VTABLE));
        self.m().chars = chars;
        self.m().one_byte_content = optional_2::<bool>::new();
        self.m().internalized_string = <DirectHandle<InternalizedString>>::new();
        let raw_hash_field =
            StringHasher::hash_sequential_string(chars.begin(), chars.length() as u32, seed, self.one_byte_content.p());
        StringTableKey::set_raw_hash_field(self, raw_hash_field);
    }

    #[inline]
    pub unsafe fn new(raw_hash_field: i32, chars: Vector<u16>, convert: bool) -> Self {
        let mut this = Self {
            base: StringTableKey::new(raw_hash_field as u32, chars.length() as u32),
            chars,
            one_byte_content: optional_2::from_value(size_of::<u16>() == 1 || convert),
            internalized_string: DirectHandle::new(),
        };
        this.vptr = Ptr::new(rt::table!(SEQUENTIAL_STRING_KEY_U16_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn prepare_for_insertion_isolate(&self, isolate: Ptr<Isolate>) {
        let is_one_byte: bool = if self.one_byte_content.has_value() {
            *self.one_byte_content.deref_mut()
        } else {
            is_only8_bit(self.chars.begin(), self.chars.length() as u32)
        };
        if is_one_byte {
            self.m().internalized_string = isolate.factory().new_one_byte_internalized_string_from_two_byte(
                Vector::<u16>::cast_u16(self.chars),
                StringTableKey::raw_hash_field(self),
            );
        } else {
            self.m().internalized_string =
                <DirectHandle<InternalizedString>>::from_handle(isolate.factory().new_two_byte_internalized_string(
                    Vector::<u16>::cast_u16(self.chars),
                    StringTableKey::raw_hash_field(self),
                ));
        }
    }

    #[inline]
    pub unsafe fn prepare_for_insertion_local_isolate(&self, isolate: Ptr<LocalIsolate>) {
        let is_one_byte: bool = if self.one_byte_content.has_value() {
            *self.one_byte_content.deref_mut()
        } else {
            is_only8_bit(self.chars.begin(), self.chars.length() as u32)
        };
        if is_one_byte {
            self.m().internalized_string = isolate.factory().new_one_byte_internalized_string_from_two_byte(
                Vector::<u16>::cast_u16(self.chars),
                StringTableKey::raw_hash_field(self),
            );
        } else {
            self.m().internalized_string =
                <DirectHandle<InternalizedString>>::from_handle(isolate.factory().new_two_byte_internalized_string(
                    Vector::<u16>::cast_u16(self.chars),
                    StringTableKey::raw_hash_field(self),
                ));
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequentialStringKeyVtable<Char> {
    pub destroy: unsafe fn(*mut SequentialStringKey<Char>),
    pub delete: unsafe fn(*mut SequentialStringKey<Char>),
    pub is_thin_string: unsafe fn(*mut SequentialStringKey<Char>) -> bool,
    pub unwrap_thin_string: unsafe fn(*mut SequentialStringKey<Char>) -> Tagged<InternalizedString>,
}

pub type OneByteStringKeyVtable = SequentialStringKeyVtable<u8>;

pub static SEQUENTIAL_STRING_KEY_U8_VTABLE: rt::Const<(rt::VTable<OneByteStringKeyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OneByteStringKeyVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_thin_string: |p0| unsafe { Ptr::new(p0 as *mut StringTableKey).is_thin_string() },
            unwrap_thin_string: |p0| unsafe { Ptr::new(p0 as *mut StringTableKey).unwrap_thin_string() },
        },
    },));

pub type TwoByteStringKeyVtable = SequentialStringKeyVtable<u16>;

pub static SEQUENTIAL_STRING_KEY_U16_VTABLE: rt::Const<(rt::VTable<TwoByteStringKeyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TwoByteStringKeyVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_thin_string: |p0| unsafe { Ptr::new(p0 as *mut StringTableKey).is_thin_string() },
            unwrap_thin_string: |p0| unsafe { Ptr::new(p0 as *mut StringTableKey).unwrap_thin_string() },
        },
    },));

rt::forward!(OneByteStringKey as string_table::New<u8>: new(raw_hash_field: i32, chars: Vector<u8>, convert: bool) -> Self = Self::new);
rt::forward!(TwoByteStringKey as string_table::New<u16>: new(raw_hash_field: i32, chars: Vector<u16>, convert: bool) -> Self = Self::new);

pub trait IsEqualTo<Char, T, const EQ_TYPE: i32>: Sized {
    unsafe fn is_equal_to(&self, str_: Vector<Char>, isolate: Ptr<T>) -> bool;
}

rt::forward!(OneByteStringKey as PrepareForInsertion<Isolate>: prepare_for_insertion(&self, isolate: Ptr<Isolate>) = Self::prepare_for_insertion_isolate);
rt::forward!(OneByteStringKey as PrepareForInsertion<LocalIsolate>: prepare_for_insertion(&self, isolate: Ptr<LocalIsolate>) = Self::prepare_for_insertion_local_isolate);
rt::forward!(TwoByteStringKey as PrepareForInsertion<Isolate>: prepare_for_insertion(&self, isolate: Ptr<Isolate>) = Self::prepare_for_insertion_isolate);
rt::forward!(TwoByteStringKey as PrepareForInsertion<LocalIsolate>: prepare_for_insertion(&self, isolate: Ptr<LocalIsolate>) = Self::prepare_for_insertion_local_isolate);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqSubStringKey<SeqString> {
    pub base: StringTableKey,
    pub string: DirectHandle<SeqString>,
    pub from: i32,
    pub one_byte_content: optional_2<bool>,
    pub internalized_string: DirectHandle<InternalizedString>,
    pub _of: PhantomData<SeqString>,
}

rt::derives!([SeqString: Copy] SeqSubStringKey<SeqString>, base: StringTableKey);

pub type SeqOneByteSubStringKey = SeqSubStringKey<SeqOneByteString>;

impl<SeqString: Copy> SeqSubStringKey<SeqString> {
    #[inline]
    pub unsafe fn destroy(&self) { StringTableKey::destroy(self); }

    #[inline]
    // DCHECK(!internalized_string.is_null());
    pub unsafe fn get_handle_for_insertion(&self, isolate: Ptr<Isolate>) -> DirectHandle<InternalizedString> {
        self.internalized_string
    }
}

pub type SeqTwoByteSubStringKey = SeqSubStringKey<SeqTwoByteString>;

impl SeqOneByteSubStringKey {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, string: DirectHandle<SeqOneByteString>, from: i32, len: i32) {
        *self.p().cast::<StringTableKey>().m() = StringTableKey::new(0, len as u32);
        self.m().vptr = Ptr::new(rt::table!(SEQ_SUB_STRING_KEY_SEQ_ONE_BYTE_STRING_VTABLE));
        self.m().string = string;
        self.m().from = from;
        self.m().one_byte_content = optional_2::<bool>::new();
        self.m().internalized_string = <DirectHandle<InternalizedString>>::new();
        // We have to set the hash later.
        let no_gc = DisallowGarbageCollection::new();
        let raw_hash_field = StringHasher::hash_sequential_string(
            string.get_chars(no_gc).offset(from as isize),
            len as u32,
            HashSeed::from_isolate(isolate),
            self.one_byte_content.p(),
        );
        StringTableKey::set_raw_hash_field(self, raw_hash_field);
        // DCHECK_LE(0, length());
        // DCHECK_LE(from + length(), string->length());
        // DCHECK_EQ(is_seq_one_byte_string(*string), sizeof(Char) == 1);
        // DCHECK_EQ(is_seq_two_byte_string(*string), sizeof(Char) == 2);
    }

    #[inline]
    pub unsafe fn is_match(&self, isolate: Ptr<Isolate>, string: Tagged<String>) -> bool {
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(string));
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(*string));
        let no_gc = DisallowGarbageCollection::new();
        string.is_equal_to_with_isolate::<{ EqualityType::NoLengthCheck as i32 }, _>(
            Vector::with_data(
                self.string.get_chars(no_gc).offset(self.from as isize),
                StringTableKey::length(self) as usize,
            ),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn prepare_for_insertion(&self, isolate: Ptr<Isolate>) {
        let is_one_byte = true;
        if is_one_byte {
            let result = <DirectHandle<SeqOneByteString>>::from_handle(
                isolate.factory().allocate_raw_one_byte_internalized_string(
                    StringTableKey::length(self) as i32,
                    StringTableKey::raw_hash_field(self),
                ),
            );
            let no_gc = DisallowGarbageCollection::new();
            copy_chars_u8_u8(
                result.get_chars(no_gc).raw(),
                self.string.get_chars(no_gc).offset(self.from as isize).raw(),
                StringTableKey::length(self) as usize,
            );
            self.m().internalized_string =
                cast::<InternalizedString, SeqOneByteString, _, DirectHandle<InternalizedString>>(result);
        } else {
            let result = <DirectHandle<SeqTwoByteString>>::from_handle(
                isolate.factory().allocate_raw_two_byte_internalized_string(
                    StringTableKey::length(self) as i32,
                    StringTableKey::raw_hash_field(self),
                ),
            );
            let no_gc = DisallowGarbageCollection::new();
            copy_chars_u8_u16_2(
                result.get_chars(no_gc).raw(),
                self.string.get_chars(no_gc).offset(self.from as isize).raw(),
                StringTableKey::length(self) as usize,
            );
            // DCHECK(!String::is_one_byte(result->get_chars(no_gc), length()));
            self.m().internalized_string =
                cast::<InternalizedString, SeqTwoByteString, _, DirectHandle<InternalizedString>>(result);
        }
    }
}

impl SeqTwoByteSubStringKey {
    #[inline]
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, string: DirectHandle<SeqTwoByteString>, from: i32, len: i32) {
        *self.p().cast::<StringTableKey>().m() = StringTableKey::new(0, len as u32);
        self.m().vptr = Ptr::new(rt::table!(SEQ_SUB_STRING_KEY_SEQ_TWO_BYTE_STRING_VTABLE));
        self.m().string = string;
        self.m().from = from;
        self.m().one_byte_content = optional_2::<bool>::new();
        self.m().internalized_string = <DirectHandle<InternalizedString>>::new();
        // We have to set the hash later.
        let no_gc = DisallowGarbageCollection::new();
        let raw_hash_field = StringHasher::hash_sequential_string(
            string.get_chars(no_gc).offset(from as isize),
            len as u32,
            HashSeed::from_isolate(isolate),
            self.one_byte_content.p(),
        );
        StringTableKey::set_raw_hash_field(self, raw_hash_field);
        // DCHECK_LE(0, length());
        // DCHECK_LE(from + length(), string->length());
        // DCHECK_EQ(is_seq_one_byte_string(*string), sizeof(Char) == 1);
        // DCHECK_EQ(is_seq_two_byte_string(*string), sizeof(Char) == 2);
    }

    #[inline]
    pub unsafe fn is_match(&self, isolate: Ptr<Isolate>, string: Tagged<String>) -> bool {
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(string));
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(*string));
        let no_gc = DisallowGarbageCollection::new();
        string.is_equal_to_with_isolate::<{ EqualityType::NoLengthCheck as i32 }, _>(
            Vector::with_data(
                self.string.get_chars(no_gc).offset(self.from as isize),
                StringTableKey::length(self) as usize,
            ),
            isolate,
        )
    }

    #[inline]
    pub unsafe fn prepare_for_insertion(&self, isolate: Ptr<Isolate>) {
        let is_one_byte: bool = if self.one_byte_content.has_value() {
            *self.one_byte_content.deref_mut()
        } else {
            let no_gc = DisallowGarbageCollection::new();
            is_only8_bit(self.string.get_chars(no_gc).offset(self.from as isize), StringTableKey::length(self))
        };
        if is_one_byte {
            let result = <DirectHandle<SeqOneByteString>>::from_handle(
                isolate.factory().allocate_raw_one_byte_internalized_string(
                    StringTableKey::length(self) as i32,
                    StringTableKey::raw_hash_field(self),
                ),
            );
            let no_gc = DisallowGarbageCollection::new();
            copy_chars_u16_u8(
                result.get_chars(no_gc).raw(),
                self.string.get_chars(no_gc).offset(self.from as isize).raw(),
                StringTableKey::length(self) as usize,
            );
            self.m().internalized_string =
                cast::<InternalizedString, SeqOneByteString, _, DirectHandle<InternalizedString>>(result);
        } else {
            let result = <DirectHandle<SeqTwoByteString>>::from_handle(
                isolate.factory().allocate_raw_two_byte_internalized_string(
                    StringTableKey::length(self) as i32,
                    StringTableKey::raw_hash_field(self),
                ),
            );
            let no_gc = DisallowGarbageCollection::new();
            copy_chars_u16_u16(
                result.get_chars(no_gc).raw(),
                self.string.get_chars(no_gc).offset(self.from as isize).raw(),
                StringTableKey::length(self) as usize,
            );
            // DCHECK(!String::is_one_byte(result->get_chars(no_gc), length()));
            self.m().internalized_string =
                cast::<InternalizedString, SeqTwoByteString, _, DirectHandle<InternalizedString>>(result);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqSubStringKeyVtable<SeqString> {
    pub destroy: unsafe fn(*mut SeqSubStringKey<SeqString>),
    pub delete: unsafe fn(*mut SeqSubStringKey<SeqString>),
    pub is_thin_string: unsafe fn(*mut SeqSubStringKey<SeqString>) -> bool,
    pub unwrap_thin_string: unsafe fn(*mut SeqSubStringKey<SeqString>) -> Tagged<InternalizedString>,
    pub _of: PhantomData<SeqString>,
}

pub type SeqOneByteSubStringKeyVtable = SeqSubStringKeyVtable<SeqOneByteString>;

pub static SEQ_SUB_STRING_KEY_SEQ_ONE_BYTE_STRING_VTABLE: rt::Const<(rt::VTable<SeqOneByteSubStringKeyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SeqOneByteSubStringKeyVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_thin_string: |p0| unsafe { Ptr::new(p0 as *mut StringTableKey).is_thin_string() },
            unwrap_thin_string: |p0| unsafe { Ptr::new(p0 as *mut StringTableKey).unwrap_thin_string() },
            _of: PhantomData,
        },
    },));

pub type SeqTwoByteSubStringKeyVtable = SeqSubStringKeyVtable<SeqTwoByteString>;

pub static SEQ_SUB_STRING_KEY_SEQ_TWO_BYTE_STRING_VTABLE: rt::Const<(rt::VTable<SeqTwoByteSubStringKeyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SeqTwoByteSubStringKeyVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_thin_string: |p0| unsafe { Ptr::new(p0 as *mut StringTableKey).is_thin_string() },
            unwrap_thin_string: |p0| unsafe { Ptr::new(p0 as *mut StringTableKey).unwrap_thin_string() },
            _of: PhantomData,
        },
    },));

rt::forward!(SeqOneByteSubStringKey as Construct<SeqOneByteString>: construct(&self, isolate: Ptr<Isolate>, string: DirectHandle<SeqOneByteString>, from: i32, len: i32) = Self::construct);
rt::forward!(SeqTwoByteSubStringKey as Construct<SeqTwoByteString>: construct(&self, isolate: Ptr<Isolate>, string: DirectHandle<SeqTwoByteString>, from: i32, len: i32) = Self::construct);
rt::forward!(SeqOneByteSubStringKey as IsMatch: is_match(&self, isolate: Ptr<Isolate>, string: Tagged<String>) -> bool = Self::is_match);
rt::forward!(SeqTwoByteSubStringKey as IsMatch: is_match(&self, isolate: Ptr<Isolate>, string: Tagged<String>) -> bool = Self::is_match);
rt::forward!(SeqOneByteSubStringKey as PrepareForInsertion_2: prepare_for_insertion(&self, isolate: Ptr<Isolate>) = Self::prepare_for_insertion);
rt::forward!(SeqTwoByteSubStringKey as PrepareForInsertion_2: prepare_for_insertion(&self, isolate: Ptr<Isolate>) = Self::prepare_for_insertion);

impl String {
    /// String equality operations.
    #[inline]
    pub unsafe fn equals(&self, other: Tagged<Self>) -> bool {
        if eq_tagged_impl(other.base.base, self.base.base.base.p()) {
            return true;
        }
        if is_heap_object::<InternalizedString, CastTraitsInternalizedString>(self.base.base.base.p())
            && is_2::<InternalizedString, _, _, CastTraitsInternalizedString, _>(other)
        {
            return false;
        }
        self.slow_equals(other)
    }

    #[inline]
    pub unsafe fn equals_isolate(isolate: Ptr<Isolate>, one: DirectHandle<Self>, two: DirectHandle<Self>) -> bool {
        if one.is_identical_to_direct_handle(two) {
            return true;
        }
        if is_internalized_string_heap_object(one.deref().base) && is_internalized_string_heap_object(two.deref().base)
        {
            return false;
        }
        Self::slow_equals_isolate(isolate, one, two)
    }
}

impl<Char: Copy, const EQ_TYPE: i32> IsEqualTo<Char, Isolate, EQ_TYPE> for String
where
    Ptr<u8>: CompareCharsEqual<Char>,
    Ptr<u16>: CompareCharsEqual<Char>,
{
    #[inline(always)]
    unsafe fn is_equal_to(&self, str_: Vector<Char>, isolate: Ptr<Isolate>) -> bool {
        String::is_equal_to_with_isolate::<EQ_TYPE, Char>(self, str_, isolate)
    }
}

impl String {
    /// Convenience method for the above using std::string_view instead
    #[inline]
    pub unsafe fn is_equal_to_string_view_with_isolate(&self, str_: string_view, isolate: Ptr<Isolate>) -> bool {
        self.is_equal_to_with_isolate::<{ EqualityType::WholeString as i32 }, _>(
            Vector::with_data(str_.data(), str_.size()),
            isolate,
        )
    }
}

impl<Char: Copy, const EQ_TYPE: i32> IsEqualTo<Char, LocalIsolate, EQ_TYPE> for String
where
    Ptr<u8>: CompareCharsEqual<Char>,
    Ptr<u16>: CompareCharsEqual<Char>,
{
    #[inline(always)]
    unsafe fn is_equal_to(&self, str_: Vector<Char>, isolate: Ptr<LocalIsolate>) -> bool {
        String::is_equal_to_with_isolate_local_isolate::<EQ_TYPE, Char>(self, str_, isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringIsEqualToImplClosure<const EQ_TYPE: i32, Char> {
    pub no_gc: Ptr<DisallowGarbageCollection>,
    pub access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    pub slice_offset: Ptr<u32>,
    pub data: Ptr<Ptr<Char>>,
    pub len: Ptr<usize>,
}

impl<const EQ_TYPE: i32, Char: Copy> StringIsEqualToImplClosure<EQ_TYPE, Char> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<SeqOneByteString>) -> bool
    where
        Ptr<u8>: CompareCharsEqual<Char>,
    {
        <Ptr<u8> as CompareCharsEqual<Char>>::compare_chars_equal(
            s.get_chars_with_access_guard(*self.no_gc, self.access_guard).offset(*self.slice_offset as isize),
            *self.data,
            *self.len,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringIsEqualToImplClosure_2<const EQ_TYPE: i32, Char> {
    pub no_gc: Ptr<DisallowGarbageCollection>,
    pub access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    pub slice_offset: Ptr<u32>,
    pub data: Ptr<Ptr<Char>>,
    pub len: Ptr<usize>,
}

impl<const EQ_TYPE: i32, Char: Copy> StringIsEqualToImplClosure_2<EQ_TYPE, Char> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<SeqTwoByteString>) -> bool
    where
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        <Ptr<u16> as CompareCharsEqual<Char>>::compare_chars_equal(
            s.get_chars_with_access_guard(*self.no_gc, self.access_guard).offset(*self.slice_offset as isize),
            *self.data,
            *self.len,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringIsEqualToImplClosure_3<const EQ_TYPE: i32, Char> {
    pub slice_offset: Ptr<u32>,
    pub data: Ptr<Ptr<Char>>,
    pub len: Ptr<usize>,
}

impl<const EQ_TYPE: i32, Char: Copy> StringIsEqualToImplClosure_3<EQ_TYPE, Char> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<ExternalOneByteString>) -> bool
    where
        Ptr<u8>: CompareCharsEqual<Char>,
    {
        <Ptr<u8> as CompareCharsEqual<Char>>::compare_chars_equal(
            s.get_chars().offset(*self.slice_offset as isize),
            *self.data,
            *self.len,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringIsEqualToImplClosure_4<const EQ_TYPE: i32, Char> {
    pub slice_offset: Ptr<u32>,
    pub data: Ptr<Ptr<Char>>,
    pub len: Ptr<usize>,
}

impl<const EQ_TYPE: i32, Char: Copy> StringIsEqualToImplClosure_4<EQ_TYPE, Char> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<ExternalTwoByteString>) -> bool
    where
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        <Ptr<u16> as CompareCharsEqual<Char>>::compare_chars_equal(
            s.get_chars().offset(*self.slice_offset as isize),
            *self.data,
            *self.len,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringIsEqualToImplClosure_5<const EQ_TYPE: i32, Char> {
    pub slice_offset: Ptr<u32>,
    pub string: Ptr<Tagged<String>>,
    pub _of: PhantomData<Char>,
}

impl<const EQ_TYPE: i32, Char: Copy> StringIsEqualToImplClosure_5<EQ_TYPE, Char> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<SlicedString>) -> nullopt_t {
        *self.slice_offset.m() = (*self.slice_offset).wrapping_add((*s.arrow()).offset() as u32);
        *self.string.m() = s.parent();
        NULLOPT
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringIsEqualToImplClosure_6<const EQ_TYPE: i32, Char> {
    pub str_: Ptr<Vector<Char>>,
    pub access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
}

impl<const EQ_TYPE: i32, Char: Copy> StringIsEqualToImplClosure_6<EQ_TYPE, Char> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<ConsString>) -> bool
    where
        Ptr<u8>: CompareCharsEqual<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        // The ConsString path is more complex and rare, so call out to an
        // out-of-line handler.
        // Slices cannot refer to ConsStrings, so there cannot be a non-zero
        // slice offset here.
        // DCHECK_EQ(slice_offset, 0);
        String::is_cons_string_equal_to_impl(s, *self.str_, self.access_guard)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringIsEqualToImplClosure_7<const EQ_TYPE: i32, Char> {
    pub string: Ptr<Tagged<String>>,
    pub _of: PhantomData<Char>,
}

impl<const EQ_TYPE: i32, Char: Copy> StringIsEqualToImplClosure_7<EQ_TYPE, Char> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<ThinString>) -> nullopt_t {
        self.string.assign::<InternalizedString, _>(s.actual());
        NULLOPT
    }
}

pub trait CompareCharsEqual<rchar>: Sized {
    unsafe fn compare_chars_equal(lhs: Self, rhs: Ptr<rchar>, chars: usize) -> bool;
}

impl String {
    #[inline]
    pub unsafe fn is_one_byte_equal_to(&self, str_: string_view) -> bool {
        self.is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(str_)
    }
}

pub trait GetDirectStringChars<Char>: Sized {
    unsafe fn get_direct_string_chars(
        &self,
        shape: StringShape,
        no_gc: DisallowGarbageCollection,
        access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    ) -> Ptr<Char>;
}

impl String {
    /// Get chars from sequential or external strings. For callers that already
    /// have this string's shape at hand, avoiding a redundant map load.
    #[inline]
    pub unsafe fn get_direct_string_chars_string_shape_u8(
        &self,
        shape: StringShape,
        no_gc: DisallowGarbageCollection,
        access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    ) -> Ptr<u8> {
        // DCHECK(shape.IsValidFor(this));
        // DCHECK(shape.is_direct());
        if shape.is_external() {
            cast_ptr::<ExternalOneByteString, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug()).get_chars()
        } else {
            cast_ptr::<SeqOneByteString, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug())
                .get_chars_with_access_guard(no_gc, access_guard)
        }
    }

    #[inline]
    pub unsafe fn get_direct_string_chars_string_shape_u16(
        &self,
        shape: StringShape,
        no_gc: DisallowGarbageCollection,
        access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    ) -> Ptr<u16> {
        // DCHECK(shape.IsValidFor(this));
        // DCHECK(shape.is_direct());
        if shape.is_external() {
            cast_ptr::<ExternalTwoByteString, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug()).get_chars()
        } else {
            cast_ptr::<SeqTwoByteString, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug())
                .get_chars_with_access_guard(no_gc, access_guard)
        }
    }
}

rt::forward!(String as GetDirectStringChars<u8>: get_direct_string_chars(&self, shape: StringShape, no_gc: DisallowGarbageCollection, access_guard: Ptr<SharedStringAccessGuardIfNeeded>) -> Ptr<u8> = Self::get_direct_string_chars_string_shape_u8);
rt::forward!(String as GetDirectStringChars<u16>: get_direct_string_chars(&self, shape: StringShape, no_gc: DisallowGarbageCollection, access_guard: Ptr<SharedStringAccessGuardIfNeeded>) -> Ptr<u16> = Self::get_direct_string_chars_string_shape_u16);

impl String {
    /// Note: This is an inline method template and exporting it for windows
    /// component builds works only without the EXPORT_TEMPLATE_DECLARE macro.
    /// Note this function is reimplemented by StringSlowFlatten in string.tq.
    /// Keep them in sync.
    /// Note: This is an inline method template and exporting it for windows
    /// component builds works only without the EXPORT_TEMPLATE_DECLARE macro.
    #[inline]
    pub unsafe fn slow_flatten_direct_handle(
        isolate: Ptr<Isolate>,
        cons: DirectHandle<ConsString>,
        mut allocation: AllocationType,
    ) -> DirectHandle<Self> {
        // DCHECK(!cons->is_flat());
        // DCHECK_NE(cons->second()->length(), 0);  // Equivalent to !is_flat.
        // DCHECK(!HeapLayout::in_any_shared_space(*cons));
        let raw_cons = cons.deref();
        // TurboFan can create cons strings with empty first parts. Make sure the
        // cons shape is canonicalized by the end of this function (either here, if
        // returning early, or below). Note this case is very rare in practice.
        if raw_cons.first().length() == 0 {
            let second = raw_cons.second();
            if StringShape::new(second).is_sequential() {
                raw_cons.set_first(second, WriteBarrierMode::UPDATE_WRITE_BARRIER);
                raw_cons.set_second(
                    Tagged::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).empty_string()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                // DCHECK(raw_cons->is_flat());
                return <DirectHandle<Self>>::with_object(second, isolate);
            }
            // Note that the remaining subtree may still be non-flat and we thus
            // need to continue below.
        }
        if !matches!(allocation, AllocationType::SharedOld) {
            if !HeapLayout::in_young_generation_heap_object(raw_cons.base) {
                allocation = AllocationType::Old;
            }
        }
        let length = raw_cons.length();
        let is_one_byte_representation = cons.is_one_byte_representation();
        // DCHECK_EQ(length, cons->length());
        // DCHECK_EQ(is_one_byte_representation, cons->is_one_byte_representation());
        // DCHECK(AllowGarbageCollection::is_allowed());
        let result: DirectHandle<SeqString> = if is_one_byte_representation {
            let flat = <DirectHandle<SeqOneByteString>>::from_handle(
                isolate
                    .factory()
                    .new_raw_one_byte_string(length, allocation, AllocationHint::new())
                    .to_handle_checked(),
            );
            // When the ConsString had a forwarding index, it is possible that it was
            // transitioned to a ThinString (and eventually shortcutted to
            // InternalizedString) during GC.
            let no_gc = DisallowGarbageCollection::new();
            let raw_cons = cons.deref();
            {
                let a = flat.get_chars(no_gc);
                rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
                Self::write_to_flat2(a, raw_cons, 0, length, t, no_gc.p());
            }
            raw_cons.set_first(Tagged::from_tagged(flat.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            raw_cons.set_second(
                Tagged::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).empty_string()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            <DirectHandle<SeqString>>::from_direct_handle_seq_one_byte_string(flat)
        } else {
            let flat = <DirectHandle<SeqTwoByteString>>::from_handle(
                isolate
                    .factory()
                    .new_raw_two_byte_string(length, allocation, AllocationHint::new())
                    .to_handle_checked(),
            );
            // When the ConsString had a forwarding index, it is possible that it was
            // transitioned to a ThinString (and eventually shortcutted to
            // InternalizedString) during GC.
            let no_gc = DisallowGarbageCollection::new();
            let raw_cons = cons.deref();
            {
                let a = flat.get_chars(no_gc);
                rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
                Self::write_to_flat2(a, raw_cons, 0, length, t, no_gc.p());
            }
            raw_cons.set_first(Tagged::from_tagged(flat.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            raw_cons.set_second(
                Tagged::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).empty_string()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            <DirectHandle<SeqString>>::from_direct_handle_seq_two_byte_string(flat)
        };
        // DCHECK(result->is_flat());
        // DCHECK(cons->is_flat());
        <DirectHandle<Self>>::from_direct_handle_seq_string(result)
    }

    #[inline]
    pub unsafe fn slow_flatten_handle(
        isolate: Ptr<Isolate>,
        cons: Handle_2<ConsString>,
        mut allocation: AllocationType,
    ) -> Handle_2<Self> {
        // DCHECK(!cons->is_flat());
        // DCHECK_NE(cons->second()->length(), 0);  // Equivalent to !is_flat.
        // DCHECK(!HeapLayout::in_any_shared_space(*cons));
        let raw_cons = cons.deref();
        // TurboFan can create cons strings with empty first parts. Make sure the
        // cons shape is canonicalized by the end of this function (either here, if
        // returning early, or below). Note this case is very rare in practice.
        if raw_cons.first().length() == 0 {
            let second = raw_cons.second();
            if StringShape::new(second).is_sequential() {
                raw_cons.set_first(second, WriteBarrierMode::UPDATE_WRITE_BARRIER);
                raw_cons.set_second(
                    Tagged::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).empty_string()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                // DCHECK(raw_cons->is_flat());
                return Handle_2::with_object(second, isolate);
            }
            // Note that the remaining subtree may still be non-flat and we thus
            // need to continue below.
        }
        if !matches!(allocation, AllocationType::SharedOld) {
            if !HeapLayout::in_young_generation_heap_object(raw_cons.base) {
                allocation = AllocationType::Old;
            }
        }
        let length = raw_cons.length();
        let is_one_byte_representation = cons.is_one_byte_representation();
        // DCHECK_EQ(length, cons->length());
        // DCHECK_EQ(is_one_byte_representation, cons->is_one_byte_representation());
        // DCHECK(AllowGarbageCollection::is_allowed());
        let result: Handle_2<SeqString> = if is_one_byte_representation {
            let flat = isolate
                .factory()
                .new_raw_one_byte_string(length, allocation, AllocationHint::new())
                .to_handle_checked();
            // When the ConsString had a forwarding index, it is possible that it was
            // transitioned to a ThinString (and eventually shortcutted to
            // InternalizedString) during GC.
            let no_gc = DisallowGarbageCollection::new();
            let raw_cons = cons.deref();
            {
                let a = flat.get_chars(no_gc);
                rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
                Self::write_to_flat2(a, raw_cons, 0, length, t, no_gc.p());
            }
            raw_cons.set_first(Tagged::from_tagged(flat.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            raw_cons.set_second(
                Tagged::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).empty_string()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            Handle_2::<SeqString>::from_handle(flat)
        } else {
            let flat = isolate
                .factory()
                .new_raw_two_byte_string(length, allocation, AllocationHint::new())
                .to_handle_checked();
            // When the ConsString had a forwarding index, it is possible that it was
            // transitioned to a ThinString (and eventually shortcutted to
            // InternalizedString) during GC.
            let no_gc = DisallowGarbageCollection::new();
            let raw_cons = cons.deref();
            {
                let a = flat.get_chars(no_gc);
                rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
                Self::write_to_flat2(a, raw_cons, 0, length, t, no_gc.p());
            }
            raw_cons.set_first(Tagged::from_tagged(flat.deref()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
            raw_cons.set_second(
                Tagged::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).empty_string()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            Handle_2::<SeqString>::from_handle(flat)
        };
        // DCHECK(result->is_flat());
        // DCHECK(cons->is_flat());
        Handle_2::from_handle(result)
    }

    // Flattens the string.  Checks first inline to see if it is
    // necessary. The given `string` is in-place flattened, i.e. both
    //
    //   `t = String::flatten(s); s->is_flat()` and
    //   `t = String::flatten(s); t->is_flat()`
    //
    // hold. `t` may be an unwrapped but semantically equivalent component of `s`.
    //
    // Non-flat ConsStrings are physically flattened by allocating a sequential
    // string with the same data as the given string. The input `string` is
    // mutated to a degenerate form, where the first component is the new
    // sequential string and the second component is the empty string.  This form
    // is considered flat, i.e. the string is in-place flattened.
    //
    // Degenerate cons strings are handled specially by the garbage
    // collector (see is_shortcut_candidate).

    /// Note that regexp_exec_internal currently relies on this to in-place flatten
    /// the input `string`.
    #[inline(always)]
    pub unsafe fn flatten_isolate_string_direct_handle(
        isolate: Ptr<Isolate>,
        string: DirectHandle<Self>,
        allocation: AllocationType,
    ) -> DirectHandle<Self> {
        let mut s = string.deref();
        let mut shape = StringShape::new(s);
        // Shortcut already-flat strings.
        if shape.is_direct() {
            return string;
        }
        if shape.is_cons() {
            // DCHECK(!HeapLayout::in_any_shared_space(s));
            let cons = cast::<ConsString, Self, _, Tagged<ConsString>>(s);
            if !cons.is_flat() {
                // DCHECK_EQ(*string, s);
                let result =
                    Self::slow_flatten_direct_handle(isolate, cast::<ConsString, Self, _, _>(string), allocation);
                // DCHECK(result->is_flat());
                // DCHECK(string->is_flat());  // In-place flattened.
                return result;
            }
            s = cons.first();
            shape = StringShape::new(s);
        }
        if shape.is_thin() {
            s.assign::<InternalizedString, _>(cast::<ThinString, Self, _, Tagged<ThinString>>(s).actual());
            // DCHECK(!is_cons_string(s));
        }
        // DCHECK(s->is_flat());
        // DCHECK(string->is_flat());  // In-place flattened.
        <DirectHandle<Self>>::with_object(s, isolate)
    }

    #[inline(always)]
    pub unsafe fn flatten_isolate_string_handle(
        isolate: Ptr<Isolate>,
        string: Handle_2<Self>,
        allocation: AllocationType,
    ) -> Handle_2<Self> {
        let mut s = string.deref();
        let mut shape = StringShape::new(s);
        // Shortcut already-flat strings.
        if shape.is_direct() {
            return string;
        }
        if shape.is_cons() {
            // DCHECK(!HeapLayout::in_any_shared_space(s));
            let cons = cast::<ConsString, Self, _, Tagged<ConsString>>(s);
            if !cons.is_flat() {
                // DCHECK_EQ(*string, s);
                let result = Self::slow_flatten_handle(isolate, cast::<ConsString, Self, _, _>(string), allocation);
                // DCHECK(result->is_flat());
                // DCHECK(string->is_flat());  // In-place flattened.
                return result;
            }
            s = cons.first();
            shape = StringShape::new(s);
        }
        if shape.is_thin() {
            s.assign::<InternalizedString, _>(cast::<ThinString, Self, _, Tagged<ThinString>>(s).actual());
            // DCHECK(!is_cons_string(s));
        }
        // DCHECK(s->is_flat());
        // DCHECK(string->is_flat());  // In-place flattened.
        Handle_2::with_object(s, isolate)
    }

    #[inline(always)]
    pub unsafe fn flatten(isolate: Ptr<LocalIsolate>, string: DirectHandle<Self>) -> DirectHandle<Self> {
        // We should never pass non-flat strings to String::flatten when off-thread.
        // DCHECK(string->is_flat());
        string
    }

    #[inline(always)]
    pub unsafe fn get_flat_content_from_direct_string(
        ret: Ptr<FlatContent>,
        no_gc: Ptr<DisallowGarbageCollection>,
        string: Tagged<Self>,
        shape: StringShape,
        mut offset: u32,
        mut length: u32,
        access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    ) {
        // DCHECK_LE(offset + length, string->length());
        shape.dispatch_to_specific_type_get_flat_content_from_direct_string_closure(
            ret,
            string,
            Ptr::to(&mut OverloadGetFlatContentFromDirectStringClosure::new(
                StringGetFlatContentFromDirectStringClosure_2 {
                    no_gc,
                    access_guard,
                    offset: offset.p(),
                    length: length.p(),
                },
                StringGetFlatContentFromDirectStringClosure_3 {
                    no_gc,
                    access_guard,
                    offset: offset.p(),
                    length: length.p(),
                },
                StringGetFlatContentFromDirectStringClosure_4 { offset: offset.p(), length: length.p(), no_gc },
                StringGetFlatContentFromDirectStringClosure_5 { offset: offset.p(), length: length.p(), no_gc },
                StringGetFlatContentFromDirectStringClosure { _empty: 0 },
            )),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringGetFlatContentFromDirectStringClosure_2 {
    pub no_gc: Ptr<DisallowGarbageCollection>,
    pub access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    pub offset: Ptr<u32>,
    pub length: Ptr<u32>,
}

impl StringGetFlatContentFromDirectStringClosure_2 {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<FlatContent>, s: Tagged<SeqOneByteString>) {
        *ret.m() = FlatContent::with_start(
            s.get_chars_with_access_guard(*self.no_gc, self.access_guard).offset(*self.offset as isize),
            *self.length,
            self.no_gc,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringGetFlatContentFromDirectStringClosure_3 {
    pub no_gc: Ptr<DisallowGarbageCollection>,
    pub access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    pub offset: Ptr<u32>,
    pub length: Ptr<u32>,
}

impl StringGetFlatContentFromDirectStringClosure_3 {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<FlatContent>, s: Tagged<SeqTwoByteString>) {
        *ret.m() = FlatContent::with_start_u16(
            s.get_chars_with_access_guard(*self.no_gc, self.access_guard).offset(*self.offset as isize),
            *self.length,
            self.no_gc,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringGetFlatContentFromDirectStringClosure_4 {
    pub offset: Ptr<u32>,
    pub length: Ptr<u32>,
    pub no_gc: Ptr<DisallowGarbageCollection>,
}

impl StringGetFlatContentFromDirectStringClosure_4 {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<FlatContent>, s: Tagged<ExternalOneByteString>) {
        *ret.m() = FlatContent::with_start(s.get_chars().offset(*self.offset as isize), *self.length, self.no_gc);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringGetFlatContentFromDirectStringClosure_5 {
    pub offset: Ptr<u32>,
    pub length: Ptr<u32>,
    pub no_gc: Ptr<DisallowGarbageCollection>,
}

impl StringGetFlatContentFromDirectStringClosure_5 {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<FlatContent>, s: Tagged<ExternalTwoByteString>) {
        *ret.m() = FlatContent::with_start_u16(s.get_chars().offset(*self.offset as isize), *self.length, self.no_gc);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringGetFlatContentFromDirectStringClosure {
    pub _empty: u8,
}

impl StringGetFlatContentFromDirectStringClosure {
    #[inline]
    pub unsafe fn call(&self, ret: Ptr<FlatContent>, s: Tagged<String>) { unreachable!() }
}

impl String {
    #[inline(always)]
    pub unsafe fn get_flat_content(&self, ret: Ptr<FlatContent>, no_gc: Ptr<DisallowGarbageCollection>) {
        rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
        self.get_flat_content_with_access_guard(ret, no_gc, t);
    }
}

impl FlatContent {
    /// Constructors only used by String::get_flat_content().
    #[inline]
    pub unsafe fn with_start(start: Ptr<u8>, length: u32, no_gc: Ptr<DisallowGarbageCollection>) -> Self {
        Self { onebyte_start: start, length, state: FlatContentState::ONE_BYTE, no_gc }
    }

    #[inline]
    pub unsafe fn with_start_u16(start: Ptr<u16>, length: u32, no_gc: Ptr<DisallowGarbageCollection>) -> Self {
        let this = Self { onebyte_start: Ptr::null(), length, state: FlatContentState::TWO_BYTE, no_gc };
        *this.twobyte_start().m() = start;
        this
    }
}

impl String {
    #[inline(always)]
    pub unsafe fn get_flat_content_with_access_guard(
        &self,
        ret: Ptr<FlatContent>,
        no_gc: Ptr<DisallowGarbageCollection>,
        access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    ) {
        // The result is built in place. If it went through a std::optional, its fields
        // would be copied in other pieces than they are read in, which stalls the
        // reader until the copy has reached the cache.
        let shape = StringShape::new(Tagged::from_ptr(self.p()));
        if shape.is_direct() {
            Self::get_flat_content_from_direct_string(
                ret,
                no_gc,
                Tagged::from_ptr(self.p()),
                shape,
                0,
                self.length(),
                access_guard,
            );
            return;
        }
        self.slow_get_flat_content(ret, no_gc, access_guard);
    }

    /// Shares the string. Checks inline if the string is already shared or can be
    /// shared by transitioning its map in-place. If neither is possible, flattens
    /// and copies into a new shared sequential string.
    #[inline]
    pub unsafe fn share_direct_handle(isolate: Ptr<Isolate>, string: DirectHandle<Self>) -> DirectHandle<Self> {
        // DCHECK(v8_flags.shared_strings);
        let mut new_map = MaybeDirectHandle::<Map>::new();
        match isolate.factory().compute_sharing_strategy_for_string(string, new_map.p()) {
            StringTransitionStrategy::Copy => Self::slow_share_direct_handle(isolate, string),
            StringTransitionStrategy::InPlace => {
                // A relaxed write is sufficient here, because at this point the string
                // has not yet escaped the current thread.
                // DCHECK(HeapLayout::in_any_shared_space(*string));
                string.set_map_no_write_barrier(isolate, new_map.to_handle_checked().deref());
                string
            }
            StringTransitionStrategy::AlreadyTransitioned => string,
        }
    }

    #[inline]
    pub unsafe fn share_handle(isolate: Ptr<Isolate>, string: Handle_2<Self>) -> Handle_2<Self> {
        // DCHECK(v8_flags.shared_strings);
        let mut new_map = MaybeDirectHandle::<Map>::new();
        match isolate.factory().compute_sharing_strategy_for_string(DirectHandle::from_handle(string), new_map.p()) {
            StringTransitionStrategy::Copy => Self::slow_share_handle(isolate, string),
            StringTransitionStrategy::InPlace => {
                // A relaxed write is sufficient here, because at this point the string
                // has not yet escaped the current thread.
                // DCHECK(HeapLayout::in_any_shared_space(*string));
                string.set_map_no_write_barrier(isolate, new_map.to_handle_checked().deref());
                string
            }
            StringTransitionStrategy::AlreadyTransitioned => string,
        }
    }

    /// Creates an unshared copy of the string. Assumes the string is allocated in
    /// shared space.
    #[inline]
    pub unsafe fn unshare(isolate: Ptr<Isolate>, string: DirectHandle<Self>) -> DirectHandle<Self> {
        // DCHECK(HeapLayout::in_writable_shared_space(*string));
        let length = string.length();
        if string.is_one_byte_representation() {
            let copy = <DirectHandle<SeqOneByteString>>::from_handle(
                isolate
                    .factory()
                    .new_raw_one_byte_string(length, AllocationType::Young, AllocationHint::new())
                    .to_handle_checked(),
            );
            let no_gc = DisallowGarbageCollection::new();
            Self::write_to_flat(string.deref(), copy.get_chars(no_gc), 0, length);
            <DirectHandle<Self>>::from_direct_handle_seq_one_byte_string(copy)
        } else {
            let copy = <DirectHandle<SeqTwoByteString>>::from_handle(
                isolate
                    .factory()
                    .new_raw_two_byte_string(length, AllocationType::Young, AllocationHint::new())
                    .to_handle_checked(),
            );
            let no_gc = DisallowGarbageCollection::new();
            Self::write_to_flat(string.deref(), copy.get_chars(no_gc), 0, length);
            <DirectHandle<Self>>::from_direct_handle_seq_two_byte_string(copy)
        }
    }

    /// Get individual two byte char in the string.  Repeated calls
    /// to this method are not efficient unless the string is flat.
    /// If it is called from a background thread, the LocalIsolate version should
    /// be used.
    #[inline(always)]
    pub unsafe fn get(&self, index: u32) -> u16 {
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(this));
        rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
        self.get_impl(index, t)
    }

    #[inline(always)]
    pub unsafe fn get_with_isolate(&self, index: u32, isolate: Ptr<Isolate>) -> u16 {
        rt::scoped!(SharedStringAccessGuardIfNeeded, scope = SharedStringAccessGuardIfNeeded::with_isolate(isolate));
        self.get_impl(index, scope.p())
    }

    #[inline(always)]
    pub unsafe fn get_with_local_isolate(&self, index: u32, local_isolate: Ptr<LocalIsolate>) -> u16 {
        rt::object!(scope = SharedStringAccessGuardIfNeeded::construct(local_isolate));
        self.get_impl(index, scope)
    }

    /// Method to pass down the access_guard. Useful for recursive calls such as
    /// ThinStrings where we go String::Get into ThinString::Get into String::Get
    /// again for the internalized string.
    #[inline(always)]
    pub unsafe fn get_with_access_guard(&self, index: u32, access_guard: Ptr<SharedStringAccessGuardIfNeeded>) -> u16 {
        self.get_impl(index, access_guard)
    }

    /// Implementation of the Get() public methods. Do not use directly.
    #[inline(always)]
    // DCHECK(index >= 0 && index < length());
    pub unsafe fn get_impl(&self, mut index: u32, access_guard: Ptr<SharedStringAccessGuardIfNeeded>) -> u16 {
        self.dispatch_to_specific_type(Ptr::to(&mut GetImplClosure { index: index.p(), access_guard })) as u16
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetImplClosure {
    pub index: Ptr<u32>,
    pub access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
}

impl GetImplClosure {
    #[inline]
    pub unsafe fn call_cons_string(&self, str_: Tagged<ConsString>) -> u16 { str_.get(*self.index, self.access_guard) }

    #[inline]
    pub unsafe fn call_external_one_byte_string(&self, str_: Tagged<ExternalOneByteString>) -> u8 {
        str_.get(*self.index, self.access_guard)
    }

    #[inline]
    pub unsafe fn call_external_two_byte_string(&self, str_: Tagged<ExternalTwoByteString>) -> u16 {
        str_.get(*self.index, self.access_guard)
    }

    #[inline]
    pub unsafe fn call_seq_one_byte_string(&self, str_: Tagged<SeqOneByteString>) -> u8 {
        str_.get(*self.index, self.access_guard)
    }

    #[inline]
    pub unsafe fn call_seq_two_byte_string(&self, str_: Tagged<SeqTwoByteString>) -> u16 {
        str_.get(*self.index, self.access_guard)
    }

    #[inline]
    pub unsafe fn call_sliced_string(&self, str_: Tagged<SlicedString>) -> u16 {
        str_.get(*self.index, self.access_guard)
    }

    #[inline]
    pub unsafe fn call_thin_string(&self, str_: Tagged<ThinString>) -> u16 { str_.get(*self.index, self.access_guard) }
}

impl String {
    #[inline]
    pub unsafe fn is_flat(&self) -> bool {
        if !StringShape::new(Tagged::from_ptr(self.p())).is_cons() {
            return true;
        }
        cast_ptr::<ConsString, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug()).is_flat()
    }

    #[inline]
    pub unsafe fn is_shared(&self) -> bool {
        let result = StringShape::new(Tagged::from_ptr(self.p())).is_shared();
        rt::dcheck!(
            !result || HeapLayout::in_any_shared_space(TaggedHeapObject::from_heap_object(self.base.base.base.p()))
        );
        result
    }

    /// Returns the parent of a sliced string or first part of a flat cons string.
    /// Requires: StringShape(this).is_indirect() && this->is_flat()
    #[inline]
    pub unsafe fn get_underlying(&self) -> Tagged<Self> {
        // Giving direct access to underlying string only makes sense if the
        // wrapping string is already flattened.
        rt::dcheck!(self.is_flat());
        // DCHECK(StringShape(this).is_indirect());
        const { assert!(offset_of!(ConsString, first) == offset_of!(SlicedString, parent)) };
        const { assert!(offset_of!(ConsString, first) == offset_of!(ThinString, actual)) };
        self.p().cast::<SlicedString>().parent()
    }

    /// May only be called when a SharedStringAccessGuard is not needed (i.e. on
    /// the main thread or on read-only strings).
    #[inline]
    pub unsafe fn visit_flat(
        visitor: Ptr<ContainsOnlyOneByteHelper>,
        string: Tagged<Self>,
        offset: u32,
    ) -> Tagged<ConsString> {
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(string));
        rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
        Self::visit_flat_visitor_contains_only_one_byte_helper(visitor, string, offset, t)
    }

    #[inline]
    pub unsafe fn visit_flat_visitor_contains_only_one_byte_helper(
        mut visitor: Ptr<ContainsOnlyOneByteHelper>,
        mut string: Tagged<Self>,
        mut offset: u32,
        access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    ) -> Tagged<ConsString> {
        let mut no_gc = DisallowGarbageCollection::new();
        let mut slice_offset = offset;
        let length = string.length();
        // DCHECK_LE(offset, length);
        loop {
            let ret_: optional_3<Tagged<ConsString>> = {
                let mut t = rt::room!(OverloadVisitFlatClosure);
                string.dispatch_to_specific_type::<OverloadVisitFlatClosure, optional_3<Tagged<ConsString>>>({
                    t.construct(
                        StringVisitFlatClosure::<ContainsOnlyOneByteHelper> {
                            visitor: visitor.p(),
                            no_gc: no_gc.p(),
                            access_guard,
                            slice_offset: slice_offset.p(),
                            length: length.p(),
                            offset: offset.p(),
                        },
                        StringVisitFlatClosure_2::<ContainsOnlyOneByteHelper> {
                            visitor: visitor.p(),
                            no_gc: no_gc.p(),
                            access_guard,
                            slice_offset: slice_offset.p(),
                            length: length.p(),
                            offset: offset.p(),
                        },
                        StringVisitFlatClosure_3::<ContainsOnlyOneByteHelper> {
                            visitor: visitor.p(),
                            slice_offset: slice_offset.p(),
                            length: length.p(),
                            offset: offset.p(),
                        },
                        StringVisitFlatClosure_4::<ContainsOnlyOneByteHelper> {
                            visitor: visitor.p(),
                            slice_offset: slice_offset.p(),
                            length: length.p(),
                            offset: offset.p(),
                        },
                        StringVisitFlatClosure_6::<ContainsOnlyOneByteHelper> {
                            slice_offset: slice_offset.p(),
                            string: string.p(),
                            _of: PhantomData,
                        },
                        StringVisitFlatClosure_7::<ContainsOnlyOneByteHelper> { string: string.p(), _of: PhantomData },
                        StringVisitFlatClosure_5::<ContainsOnlyOneByteHelper> { _empty: 0, _of: PhantomData },
                    );
                    t.p()
                })
            };
            if ret_.to_bool() {
                return *ret_.value_mut();
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringVisitFlatClosure<Visitor> {
    pub visitor: Ptr<Ptr<Visitor>>,
    pub no_gc: Ptr<DisallowGarbageCollection>,
    pub access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    pub slice_offset: Ptr<u32>,
    pub length: Ptr<u32>,
    pub offset: Ptr<u32>,
}

impl StringVisitFlatClosure<ContainsOnlyOneByteHelper> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<SeqOneByteString>) -> Tagged<ConsString> { Tagged::new() }
}

impl StringVisitFlatClosure<StringCharacterStream> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<SeqOneByteString>) -> Tagged<ConsString> {
        (*self.visitor).visit_one_byte_string(
            s.get_chars_with_access_guard(*self.no_gc, self.access_guard).offset(*self.slice_offset as isize),
            (*self.length).wrapping_sub(*self.offset) as i32,
        );
        Tagged::new()
    }
}

impl StringVisitFlatClosure<StringComparatorState> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<SeqOneByteString>) -> Tagged<ConsString> {
        (*self.visitor).visit_one_byte_string(
            s.get_chars_with_access_guard(*self.no_gc, self.access_guard).offset(*self.slice_offset as isize),
            (*self.length).wrapping_sub(*self.offset) as i32,
        );
        Tagged::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringVisitFlatClosure_2<Visitor> {
    pub visitor: Ptr<Ptr<Visitor>>,
    pub no_gc: Ptr<DisallowGarbageCollection>,
    pub access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    pub slice_offset: Ptr<u32>,
    pub length: Ptr<u32>,
    pub offset: Ptr<u32>,
}

impl StringVisitFlatClosure_2<ContainsOnlyOneByteHelper> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<SeqTwoByteString>) -> Tagged<ConsString> {
        (*self.visitor).visit_two_byte_string(
            s.get_chars_with_access_guard(*self.no_gc, self.access_guard).offset(*self.slice_offset as isize),
            (*self.length).wrapping_sub(*self.offset) as i32,
        );
        Tagged::new()
    }
}

impl StringVisitFlatClosure_2<StringCharacterStream> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<SeqTwoByteString>) -> Tagged<ConsString> {
        (*self.visitor).visit_two_byte_string(
            s.get_chars_with_access_guard(*self.no_gc, self.access_guard).offset(*self.slice_offset as isize),
            (*self.length).wrapping_sub(*self.offset) as i32,
        );
        Tagged::new()
    }
}

impl StringVisitFlatClosure_2<StringComparatorState> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<SeqTwoByteString>) -> Tagged<ConsString> {
        (*self.visitor).visit_two_byte_string(
            s.get_chars_with_access_guard(*self.no_gc, self.access_guard).offset(*self.slice_offset as isize),
            (*self.length).wrapping_sub(*self.offset) as i32,
        );
        Tagged::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringVisitFlatClosure_3<Visitor> {
    pub visitor: Ptr<Ptr<Visitor>>,
    pub slice_offset: Ptr<u32>,
    pub length: Ptr<u32>,
    pub offset: Ptr<u32>,
}

impl StringVisitFlatClosure_3<ContainsOnlyOneByteHelper> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<ExternalOneByteString>) -> Tagged<ConsString> {
        (*self.visitor).visit_one_byte_string(
            s.get_chars().offset(*self.slice_offset as isize),
            (*self.length).wrapping_sub(*self.offset) as i32,
        );
        Tagged::new()
    }
}

impl StringVisitFlatClosure_3<StringCharacterStream> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<ExternalOneByteString>) -> Tagged<ConsString> {
        (*self.visitor).visit_one_byte_string(
            s.get_chars().offset(*self.slice_offset as isize),
            (*self.length).wrapping_sub(*self.offset) as i32,
        );
        Tagged::new()
    }
}

impl StringVisitFlatClosure_3<StringComparatorState> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<ExternalOneByteString>) -> Tagged<ConsString> {
        (*self.visitor).visit_one_byte_string(
            s.get_chars().offset(*self.slice_offset as isize),
            (*self.length).wrapping_sub(*self.offset) as i32,
        );
        Tagged::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringVisitFlatClosure_4<Visitor> {
    pub visitor: Ptr<Ptr<Visitor>>,
    pub slice_offset: Ptr<u32>,
    pub length: Ptr<u32>,
    pub offset: Ptr<u32>,
}

impl StringVisitFlatClosure_4<ContainsOnlyOneByteHelper> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<ExternalTwoByteString>) -> Tagged<ConsString> {
        (*self.visitor).visit_two_byte_string(
            s.get_chars().offset(*self.slice_offset as isize),
            (*self.length).wrapping_sub(*self.offset) as i32,
        );
        Tagged::new()
    }
}

impl StringVisitFlatClosure_4<StringCharacterStream> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<ExternalTwoByteString>) -> Tagged<ConsString> {
        (*self.visitor).visit_two_byte_string(
            s.get_chars().offset(*self.slice_offset as isize),
            (*self.length).wrapping_sub(*self.offset) as i32,
        );
        Tagged::new()
    }
}

impl StringVisitFlatClosure_4<StringComparatorState> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<ExternalTwoByteString>) -> Tagged<ConsString> {
        (*self.visitor).visit_two_byte_string(
            s.get_chars().offset(*self.slice_offset as isize),
            (*self.length).wrapping_sub(*self.offset) as i32,
        );
        Tagged::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringVisitFlatClosure_6<Visitor> {
    pub slice_offset: Ptr<u32>,
    pub string: Ptr<Tagged<String>>,
    pub _of: PhantomData<Visitor>,
}

impl<Visitor: Copy> StringVisitFlatClosure_6<Visitor> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<SlicedString>) -> nullopt_t {
        *self.slice_offset.m() = (*self.slice_offset).wrapping_add((*s.arrow()).offset() as u32);
        *self.string.m() = s.parent();
        NULLOPT
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringVisitFlatClosure_7<Visitor> {
    pub string: Ptr<Tagged<String>>,
    pub _of: PhantomData<Visitor>,
}

impl<Visitor: Copy> StringVisitFlatClosure_7<Visitor> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<ThinString>) -> nullopt_t {
        self.string.assign::<InternalizedString, _>(s.actual());
        NULLOPT
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringVisitFlatClosure_5<Visitor> {
    pub _empty: u8,
    pub _of: PhantomData<Visitor>,
}

impl<Visitor: Copy> StringVisitFlatClosure_5<Visitor> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<ConsString>) -> Tagged<ConsString> { s }
}

rt::forward!(StringVisitFlatClosure<ContainsOnlyOneByteHelper> as CallWithValue: call(&self, s: Tagged<SeqOneByteString>) -> Tagged<ConsString> = Self::call);
rt::forward!(StringVisitFlatClosure<StringCharacterStream> as CallWithValue: call(&self, s: Tagged<SeqOneByteString>) -> Tagged<ConsString> = Self::call);
rt::forward!(StringVisitFlatClosure<StringComparatorState> as CallWithValue: call(&self, s: Tagged<SeqOneByteString>) -> Tagged<ConsString> = Self::call);
rt::forward!(StringVisitFlatClosure_2<ContainsOnlyOneByteHelper> as CallWithValueSeqTwoByteString: call(&self, s: Tagged<SeqTwoByteString>) -> Tagged<ConsString> = Self::call);
rt::forward!(StringVisitFlatClosure_2<StringCharacterStream> as CallWithValueSeqTwoByteString: call(&self, s: Tagged<SeqTwoByteString>) -> Tagged<ConsString> = Self::call);
rt::forward!(StringVisitFlatClosure_2<StringComparatorState> as CallWithValueSeqTwoByteString: call(&self, s: Tagged<SeqTwoByteString>) -> Tagged<ConsString> = Self::call);
rt::forward!(StringVisitFlatClosure_3<ContainsOnlyOneByteHelper> as CallWithValueExternalOneByteString: call(&self, s: Tagged<ExternalOneByteString>) -> Tagged<ConsString> = Self::call);
rt::forward!(StringVisitFlatClosure_3<StringCharacterStream> as CallWithValueExternalOneByteString: call(&self, s: Tagged<ExternalOneByteString>) -> Tagged<ConsString> = Self::call);
rt::forward!(StringVisitFlatClosure_3<StringComparatorState> as CallWithValueExternalOneByteString: call(&self, s: Tagged<ExternalOneByteString>) -> Tagged<ConsString> = Self::call);
rt::forward!(StringVisitFlatClosure_4<ContainsOnlyOneByteHelper> as CallWithValueExternalTwoByteString: call(&self, s: Tagged<ExternalTwoByteString>) -> Tagged<ConsString> = Self::call);
rt::forward!(StringVisitFlatClosure_4<StringCharacterStream> as CallWithValueExternalTwoByteString: call(&self, s: Tagged<ExternalTwoByteString>) -> Tagged<ConsString> = Self::call);
rt::forward!(StringVisitFlatClosure_4<StringComparatorState> as CallWithValueExternalTwoByteString: call(&self, s: Tagged<ExternalTwoByteString>) -> Tagged<ConsString> = Self::call);

impl String {
    /// Computes the number of bytes required for the Utf8 encoding of the string.
    ///
    /// Note: if the given string is not already flat, it will be flattened by
    /// this operation to improve the performance of utf8 encoding.
    #[inline]
    pub unsafe fn utf8_length(isolate: Ptr<Isolate>, mut string: DirectHandle<Self>) -> usize {
        string = Self::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(FlatContent, mut content = string.get_flat_content(no_gc.p()));
        rt::dcheck!(content.is_flat());
        if content.is_one_byte() {
            let vec = content.to_one_byte_vector();
            return utf8_length_from_latin1(vec.begin().raw() as *const i8, vec.size());
        }
        let vec = content.to_uc16_vector();
        let data = vec.begin();
        if validate_utf16(data.raw(), vec.size()) {
            return utf8_length_from_utf16(data.raw(), vec.size());
        }
        // TODO(419496232): Use simdutf once upstream bug is resolved.
        let mut utf8_length: usize = 0;
        let mut last_character = Utf16::NO_PREVIOUS_CHARACTER as u16;
        let range = content.to_uc16_vector();
        for c in rt::values(range.begin(), range.end()) {
            utf8_length = utf8_length.wrapping_add(Utf8::length(c as u32, last_character as i32) as usize);
            last_character = c;
        }
        utf8_length
    }

    /// Returns true if this string has no unpaired surrogates and false otherwise.
    #[inline]
    pub unsafe fn is_well_formed_unicode(isolate: Ptr<Isolate>, mut string: DirectHandle<Self>) -> bool {
        // One-byte strings are definitionally well formed and cannot have unpaired
        // surrogates.
        if string.is_one_byte_representation() {
            return true;
        }
        // TODO(v8:13557): The two-byte case can be optimized by extending the
        // InstanceType. See
        // https://docs.google.com/document/d/15f-1c_Ysw3lvjy_Gx0SmmD9qeO8UuXuAbWIpWCnTDO8/
        string = Self::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
        if Self::is_one_byte_representation_underneath(string.deref()) {
            return true;
        }
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(FlatContent, mut flat = string.get_flat_content(no_gc.p()));
        rt::dcheck!(flat.is_flat());
        let data = flat.to_uc16_vector().begin();
        !Utf16::has_unpaired_surrogate(data, string.length() as usize)
    }

    #[inline]
    pub unsafe fn get_char_vector(&self, no_gc: Ptr<DisallowGarbageCollection>) -> Vector<u8> {
        rt::local!(FlatContent, mut flat = self.get_flat_content(no_gc));
        rt::dcheck!(flat.is_one_byte());
        flat.to_one_byte_vector()
    }
}

rt::forward!(String as GetCharVector<u8>: get_char_vector(&self, no_gc: Ptr<DisallowGarbageCollection>) -> Vector<u8> = Self::get_char_vector);

impl String {
    #[inline]
    pub unsafe fn get_char_vector_u16(&self, no_gc: Ptr<DisallowGarbageCollection>) -> Vector<u16> {
        rt::local!(FlatContent, mut flat = self.get_flat_content(no_gc));
        rt::dcheck!(flat.is_two_byte());
        flat.to_uc16_vector()
    }
}

rt::forward!(String as GetCharVector<u16>: get_char_vector(&self, no_gc: Ptr<DisallowGarbageCollection>) -> Vector<u16> = Self::get_char_vector_u16);

impl SeqOneByteString {
    #[inline]
    // DCHECK(index >= 0 && index < length());
    pub unsafe fn get(&self, index: u32, access_guard: Ptr<SharedStringAccessGuardIfNeeded>) -> u8 {
        *self.chars().cast::<u8>().offset(index as isize)
    }

    #[inline]
    pub unsafe fn seq_one_byte_string_set(&self, index: u32, value: u16) {
        rt::dcheck!(index >= 0);
        rt::dcheck!(index < String::length(self));
        rt::dcheck!(value as i32 <= String::MAX_ONE_BYTE_CHAR_CODE);
        *self.chars_mut().cast::<u8>().offset(index as isize).m() = value as u8;
    }

    #[inline]
    pub unsafe fn seq_one_byte_string_set_chars(&self, index: u32, string: Ptr<u8>, string_length: u32) {
        rt::dcheck!(index.wrapping_add(string_length) < String::length(self));
        let address = self.chars_mut().cast::<u8>().offset(index as isize).cast::<rt::c_void>();
        rt::memcpy(address, string.cast::<rt::c_void>(), string_length as usize);
    }

    /// Get the address of the characters in this string.
    #[inline]
    pub unsafe fn get_chars_address(&self) -> usize { self.chars().cast::<u8>().add(0).raw() as usize }

    /// Get a pointer to the characters of the string. May only be called when a
    /// SharedStringAccessGuard is not needed (i.e. on the main thread or on
    /// read-only strings).
    #[inline(always)]
    // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(this));
    pub unsafe fn get_chars(&self, no_gc: DisallowGarbageCollection) -> Ptr<u8> { self.chars_mut().cast() }

    /// Get a pointer to the characters of the string.
    #[inline(always)]
    pub unsafe fn get_chars_with_access_guard(
        &self,
        no_gc: DisallowGarbageCollection,
        access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    ) -> Ptr<u8> {
        self.chars_mut().cast()
    }
}

impl SeqTwoByteString {
    /// Get the address of the characters in this string.
    #[inline]
    pub unsafe fn get_chars_address(&self) -> usize { self.chars().cast::<u16>().add(0).raw() as usize }

    /// Get a pointer to the characters of the string. May only be called when a
    /// SharedStringAccessGuard is not needed (i.e. on the main thread or on
    /// read-only strings).
    #[inline]
    // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(this));
    pub unsafe fn get_chars(&self, no_gc: DisallowGarbageCollection) -> Ptr<u16> { self.chars_mut().cast() }

    /// Get a pointer to the characters of the string.
    #[inline]
    pub unsafe fn get_chars_with_access_guard(
        &self,
        no_gc: DisallowGarbageCollection,
        access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    ) -> Ptr<u16> {
        self.chars_mut().cast()
    }

    /// Dispatched behavior.
    #[inline]
    // DCHECK(index >= 0 && index < length());
    pub unsafe fn get(&self, index: u32, access_guard: Ptr<SharedStringAccessGuardIfNeeded>) -> u16 {
        *self.chars().cast::<u16>().offset(index as isize)
    }

    #[inline]
    pub unsafe fn seq_two_byte_string_set(&self, index: u32, value: u16) {
        rt::dcheck!(index >= 0 && index < String::length(self));
        *self.chars_mut().cast::<u16>().offset(index as isize).m() = value;
    }
}

impl SeqOneByteString {
    #[inline(always)]
    pub unsafe fn data_size_for(length: i32) -> i32 {
        size_of::<Self>().wrapping_add(length as usize * size_of::<u8>()) as i32
    }
}

impl SeqTwoByteString {
    #[inline(always)]
    pub unsafe fn data_size_for(length: i32) -> i32 {
        size_of::<Self>().wrapping_add((length as usize).wrapping_mul(size_of::<u16>())) as i32
    }
}

impl SeqOneByteString {
    #[inline(always)]
    pub unsafe fn size_for(length: i32) -> i32 { object_pointer_align!(Self::data_size_for(length)) }
}

impl SeqTwoByteString {
    #[inline(always)]
    pub unsafe fn size_for(length: i32) -> i32 { object_pointer_align!(Self::data_size_for(length)) }
}

impl SeqOneByteString {
    /// Due to ThinString rewriting, concurrent visitors need to read the length with
    /// acquire semantics.
    #[inline]
    pub unsafe fn allocated_size(&self) -> i32 {
        Self::size_for(self.length_with_acquire_load_tag(ACQUIRE_LOAD) as i32)
    }
}

impl SeqTwoByteString {
    #[inline]
    pub unsafe fn allocated_size(&self) -> i32 {
        Self::size_for(self.length_with_acquire_load_tag(ACQUIRE_LOAD) as i32)
    }
}

impl SlicedString {
    #[inline]
    pub unsafe fn parent(&self) -> Tagged<String> { self.parent.load() }

    #[inline]
    pub unsafe fn set_parent(&self, parent: Tagged<String>, mode: WriteBarrierMode) {
        rt::dcheck!(is_seq_string_heap_object(parent.base) || is_external_string_heap_object(parent.base));
        self.parent.store(self.base.base.base.base.p(), parent, mode);
    }

    #[inline]
    pub unsafe fn offset(&self) -> i32 { self.offset.load_smi().value() }

    #[inline]
    pub unsafe fn set_offset(&self, value: i32) {
        self.offset.store_smi(self.base.base.base.base.p(), Smi::from_int(value), WriteBarrierMode::SKIP_WRITE_BARRIER);
    }
}

impl ConsString {
    #[inline]
    pub unsafe fn first(&self) -> Tagged<String> { self.first.load() }

    #[inline]
    pub unsafe fn set_first(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        self.first.store(self.base.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn second(&self) -> Tagged<String> { self.second.load() }

    #[inline]
    pub unsafe fn set_second(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        self.second.store(self.base.base.base.base.p(), value, mode);
    }

    #[inline(always)]
    pub unsafe fn is_flat(&self) -> bool { self.second().length() == 0 }
}

impl ThinString {
    #[inline]
    pub unsafe fn actual(&self) -> Tagged<InternalizedString> { self.actual.load() }

    #[inline]
    pub unsafe fn set_actual(&self, value: Tagged<InternalizedString>, mode: WriteBarrierMode) {
        self.actual.store(self.base.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn unchecked_actual(&self) -> TaggedHeapObject { self.actual.load().base }
}

impl ExternalString {
    /// Return whether the external string data pointer is not cached.
    #[inline]
    pub unsafe fn is_uncached(&self) -> bool {
        let type_ = self.map().instance_type();
        (type_ as u32 & UNCACHED_EXTERNAL_STRING_MASK) == kUncachedExternalStringTag
    }

    #[inline]
    pub unsafe fn init_pointer_table_fields(&self, isolate: Ptr<Isolate>) {
        self.resource.setup_lazily_initialized();
        if self.is_uncached() {
            return;
        }
        self.resource_data.init(self.address(), IsolateForSandbox::from_isolate(isolate), NULL_ADDRESS);
    }

    #[inline]
    pub unsafe fn visit_external_pointers(&self, visitor: Ptr<ObjectVisitor>) {
        if self.is_uncached() {
            return;
        }
        visitor.dyn_visit_external_pointer(
            TaggedHeapObject::from_heap_object(self.base.base.base.base.base.p()),
            ExternalPointerSlot::from_1_1(self.resource_data.p()),
        );
    }

    #[inline]
    pub unsafe fn resource_wrapper(&self, isolate: Ptr<Isolate>) -> Ptr<ExternalStringResourceWrapper> {
        Ptr::new(
            self.resource.load(
                IsolateForPointerCompression::new(isolate),
                CppHeapPointerTagRange::new(EXTERNAL_STRING_RESOURCE_TAG),
            ) as *mut ExternalStringResourceWrapper,
        )
    }

    /// The underlying resource, or null if there is none.
    #[inline]
    pub unsafe fn resource(&self, isolate: Ptr<Isolate>) -> Ptr<ExternalStringResourceBase> {
        let wrapper = self.resource_wrapper(isolate);
        if !wrapper.is_null() { wrapper.resource() } else { Ptr::null() }
    }

    /// Used in the serializer/deserializer.
    #[inline]
    pub unsafe fn init_resource_data_after_deserialization(&self, isolate: Ptr<Isolate>) {
        if !self.is_uncached() {
            // DCHECK_EQ(resource_data.load_encoded(), NULL_EXTERNAL_POINTER);
            self.resource_data.init(self.address(), IsolateForSandbox::from_isolate(isolate), NULL_ADDRESS);
        }
        let value = self.resource(isolate);
        self.update_data_cache(isolate, value);
    }

    /// Installs the already allocated `wrapper`.
    #[inline]
    pub unsafe fn set_resource_wrapper(&self, isolate: Ptr<Isolate>, wrapper: Ptr<ExternalStringResourceWrapper>) {
        rt::dcheck!(!wrapper.is_null());
        self.resource.store_lazy(
            IsolateForPointerCompression::new(isolate),
            wrapper.raw() as usize,
            EXTERNAL_STRING_RESOURCE_TAG,
        );
        // TODO(crbug.com/42203417): Find a better solution for
        // cppgc-young-generation, as the string added to the remembered set might
        // become a thin string by the time of the GC.
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(Tagged::from_ptr(self.p())),
            CppHeapPointerSlot::from_cpp_heap_pointer_member(self.resource.p()),
            wrapper.cast(),
        );
        self.update_data_cache(isolate, wrapper.resource());
    }

    /// Update the pointer cache to the external character array.
    /// The cached pointer is always valid, as the external character array does
    /// not move during lifetime.  Deserialization is the only exception, after
    /// which the pointer cache has to be refreshed.
    #[inline]
    pub unsafe fn update_data_cache(&self, isolate: Ptr<Isolate>, resource: Ptr<ExternalStringResourceBase>) {
        if is_heap_object::<ExternalOneByteString, CastTraitsExternalOneByteString>(self.base.base.base.base.base.p()) {
            self.update_data_cache_impl_external_one_byte_string_resource(isolate, resource.cast());
        } else {
            self.update_data_cache_impl_external_string_resource(isolate, resource.cast());
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn update_data_cache_impl_external_one_byte_string_resource(
        &self,
        isolate: Ptr<Isolate>,
        resource: Ptr<ExternalOneByteStringResource>,
    ) {
        if self.is_uncached() {
            if resource.dyn_is_cacheable() {
                resource.update_data_cache();
            }
        } else {
            self.resource_data.store(IsolateForSandbox::from_isolate(isolate), resource.data().raw() as usize);
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn update_data_cache_impl_external_string_resource(
        &self,
        isolate: Ptr<Isolate>,
        resource: Ptr<ExternalStringResource>,
    ) {
        if self.is_uncached() {
            if resource.dyn_is_cacheable() {
                resource.update_data_cache();
            }
        } else {
            self.resource_data.store(IsolateForSandbox::from_isolate(isolate), resource.data().raw() as usize);
        }
    }

    /// Releases the ownership of the resource, if any, to the caller.
    #[inline]
    pub unsafe fn release_resource_for_testing(&self, isolate: Ptr<Isolate>) -> Ptr<ExternalStringResourceBase> {
        let wrapper = self.resource_wrapper(isolate);
        if !wrapper.is_null() { wrapper.release_resource() } else { Ptr::null() }
    }
}

impl ExternalOneByteString {
    /// The underlying resource.
    #[inline]
    pub unsafe fn resource(&self) -> Ptr<ExternalOneByteStringResource> {
        ExternalString::resource(self, Isolate::Current()).cast()
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_chars(&self) -> Ptr<u8> {
        let res = self.resource();
        if self.is_uncached() {
            if res.dyn_is_cacheable() {
                // TODO(solanes): Teach TurboFan/CSA to not bailout to the runtime to
                // avoid this call.
                return res.cached_data().cast();
            }
        }
        res.data().cast()
    }

    pub unsafe fn get_chars_raw(p0: *const Self) -> *const u8 { (*p0).get_chars().raw() }

    /// Dispatched behavior.
    #[inline]
    // DCHECK(index >= 0 && index < length());
    pub unsafe fn get(&self, index: u32, access_guard: Ptr<SharedStringAccessGuardIfNeeded>) -> u8 {
        *self.get_chars().offset(index as isize)
    }
}

impl ExternalTwoByteString {
    /// The underlying string resource.
    #[inline]
    pub unsafe fn resource(&self) -> Ptr<ExternalStringResource> {
        ExternalString::resource(self, Isolate::Current()).cast()
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_chars(&self) -> Ptr<u16> {
        let res = self.resource();
        if self.is_uncached() {
            if res.dyn_is_cacheable() {
                // TODO(solanes): Teach TurboFan/CSA to not bailout to the runtime to
                // avoid this call.
                return res.cached_data();
            }
        }
        res.data()
    }

    /// Dispatched behavior.
    #[inline]
    // DCHECK(index >= 0 && index < length());
    pub unsafe fn get(&self, index: u32, access_guard: Ptr<SharedStringAccessGuardIfNeeded>) -> u16 {
        *self.get_chars().offset(index as isize)
    }
}

impl ConsStringIterator {
    #[inline]
    pub unsafe fn offset_for_depth(depth: i32) -> i32 { depth & Self::DEPTH_MASK }

    #[inline]
    pub unsafe fn push_left(&self, string: Tagged<ConsString>) {
        let v = self.depth;
        self.m().depth = v.wrapping_add(1);
        *self.frames.p().cast::<Tagged<ConsString>>().offset((v & Self::DEPTH_MASK) as isize).m() = string;
    }

    #[inline]
    pub unsafe fn push_right(&self, string: Tagged<ConsString>) {
        // Inplace update.
        *self
            .frames
            .p()
            .cast::<Tagged<ConsString>>()
            .offset((self.depth.wrapping_sub(1) & Self::DEPTH_MASK) as isize)
            .m() = string;
    }

    #[inline]
    pub unsafe fn adjust_maximum_depth(&self) {
        if self.depth > self.maximum_depth {
            self.m().maximum_depth = self.depth;
        }
    }

    #[inline]
    pub unsafe fn pop(&self) {
        rt::dcheck!(self.depth > 0);
        rt::dcheck!(self.depth <= self.maximum_depth);
        self.m().depth = self.depth.wrapping_sub(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringCharacterStream {
    pub iter: ConsStringIterator,
    pub is_one_byte: bool,
    pub buffer8: Ptr<u8>,
    pub end: Ptr<u8>,
    pub access_guard: SharedStringAccessGuardIfNeeded,
}

impl StringCharacterStream {
    #[inline(always)]
    pub unsafe fn buffer16(&self) -> Ptr<Ptr<u16>> { Ptr::new(&raw const self.buffer8 as *mut Ptr<u16>) }
}

impl StringCharacterStream {
    #[inline]
    pub unsafe fn destroy(&self) { self.access_guard.destroy(); }
}

impl rt::Destroy for StringCharacterStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringCharacterStream) { StringCharacterStream::destroy(&*this) }
}

impl StringCharacterStream {
    #[inline]
    pub unsafe fn get_next(&self) -> u16 {
        rt::dcheck!(!self.buffer8.is_null() && !self.end.is_null());
        // Advance cursor if needed.
        if self.buffer8 == self.end {
            self.has_more();
        }
        rt::dcheck!(self.buffer8 < self.end);
        (if self.is_one_byte {
            let v = self.buffer8;
            self.m().buffer8 = v.add(1);
            *v as i32
        } else {
            let p = self.buffer16();
            let v = *p;
            *p.m() = v.add(1);
            *v as i32
        }) as u16
    }

    /// TODO(solanes, v8:7790, chromium:1166095): Assess if we need to use
    /// Isolate/LocalIsolate and pipe them through, instead of using the slow
    /// version of the SharedStringAccessGuardIfNeeded.
    #[inline]
    pub unsafe fn construct(&self, string: Tagged<String>, offset: u32) {
        self.iter.construct();
        self.m().is_one_byte = false;
        self.access_guard.construct_from_string(string);
        self.reset(string, offset);
    }

    #[inline]
    pub unsafe fn reset(&self, mut string: Tagged<String>, mut offset: u32) {
        self.m().buffer8 = Ptr::null();
        self.m().end = Ptr::null();
        let cons_string = String::visit_flat_visitor(self.p(), string, offset, self.access_guard.p());
        self.iter.reset(cons_string, offset);
        if !cons_string.base.is_null() {
            string = self.iter.next(offset.p());
            if !string.base.is_null() {
                String::visit_flat_visitor(self.p(), string, offset, self.access_guard.p());
            }
        }
    }

    #[inline]
    pub unsafe fn has_more(&self) -> bool {
        if self.buffer8 != self.end {
            return true;
        }
        let mut offset: u32 = 0;
        let string = self.iter.next(offset.p());
        rt::dcheck!(offset == 0);
        if string.base.is_null() {
            return false;
        }
        String::visit_flat_visitor(self.p(), string, 0, self.access_guard.p());
        rt::dcheck!(self.buffer8 != self.end);
        true
    }

    #[inline]
    pub unsafe fn visit_one_byte_string(&self, chars: Ptr<u8>, length: i32) {
        self.m().is_one_byte = true;
        self.m().buffer8 = chars;
        self.m().end = chars.offset(length as isize);
    }

    #[inline]
    pub unsafe fn visit_two_byte_string(&self, chars: Ptr<u16>, length: i32) {
        self.m().is_one_byte = false;
        *self.buffer16().m() = chars;
        self.m().end = chars.offset(length as isize).cast();
    }

    /// Counts the number of UTF-8 bytes for `length` characters,
    /// advancing the stream
    #[inline]
    pub unsafe fn count_utf8_bytes(&self, n_chars: u32) -> usize {
        let mut utf8_bytes: usize = 0;
        let mut remaining_chars = n_chars;
        let mut last = Utf16::NO_PREVIOUS_CHARACTER as u16;
        while self.has_more() && {
            let v = remaining_chars;
            remaining_chars = v.wrapping_sub(1);
            v
        } != 0
        {
            let character = self.get_next();
            utf8_bytes = utf8_bytes.wrapping_add(Utf8::length(character as u32, last as i32) as usize);
            last = character;
        }
        utf8_bytes
    }

    /// Counts the number of UTF-8 bytes for `length` characters,
    /// advancing the stream
    ///
    /// Returns the number of UTF-8 bytes written
    #[inline]
    pub unsafe fn write_utf8_bytes(&self, n_chars: u32, output: Ptr<i8>, output_capacity: usize) -> usize {
        let mut pos: usize = 0;
        let mut remaining_chars = n_chars;
        let mut last = Utf16::NO_PREVIOUS_CHARACTER as u16;
        while self.has_more() && {
            let v = remaining_chars;
            remaining_chars = v.wrapping_sub(1);
            v
        } != 0
        {
            let mut character = self.get_next();
            if character == 0 {
                character = b' ' as u16;
            }
            // Ensure that there's sufficient space for this character.
            //
            // This should normally always be the case, unless there is
            // in-sandbox memory corruption.
            // Alternatively, we could also over-allocate the output buffer by three
            // bytes (the maximum we can write OOB) or consider allocating it inside
            // the sandbox, but it's not clear if that would be worth the effort as the
            // performance overhead of this check appears to be negligible in practice.
            let _cmp = Utf8::length(character as u32, last as i32) as usize <= output_capacity.wrapping_sub(pos);
            rt::check!(_cmp, v8_fatal, c"unibrow::Utf8::Length(character, last) <= output_capacity - pos");
            pos = pos.wrapping_add(Utf8::encode(output.add(pos), character as u32, last as i32, false) as usize);
            last = character;
        }
        pos
    }
}

impl String {
    /// Conversion.
    /// "array index": an index allowed by the ES spec for JSArrays.
    #[inline]
    pub unsafe fn as_array_index(&self, index: Ptr<u32>) -> bool {
        let field = self.raw_hash_field();
        if Name::contains_cached_array_index(field) {
            *index.m() = StringHasher::decode_array_index_from_hash_field_with_seed(
                field,
                HashSeed::from_read_only_roots(
                    ReadOnlyHeap::early_get_read_only_roots(TaggedHeapObject::from_heap_object(
                        self.base.base.base.p(),
                    ))
                    .base,
                ),
            );
            return true;
        }
        if Name::is_hash_field_computed(field) && !Name::is_integer_index(field) {
            return false;
        }
        self.slow_as_array_index(index)
    }

    /// "integer index": the string is the decimal representation of an
    /// integer in the range of a size_t. Useful for TypedArray accesses.
    #[inline]
    pub unsafe fn as_integer_index(&self, index: Ptr<usize>) -> bool {
        let field = self.raw_hash_field();
        if Name::contains_cached_array_index(field) {
            *index.m() = StringHasher::decode_array_index_from_hash_field_with_seed(
                field,
                HashSeed::from_read_only_roots(
                    ReadOnlyHeap::early_get_read_only_roots(TaggedHeapObject::from_heap_object(
                        self.base.base.base.p(),
                    ))
                    .base,
                ),
            ) as usize;
            return true;
        }
        if Name::is_hash_field_computed(field) && !Name::is_integer_index(field) {
            return false;
        }
        self.slow_as_integer_index(index)
    }
}

impl Name {
    /// Conversion.
    /// The following methods are defined on the Name class for convenience,
    /// but implemented here because they depend on String methods defined
    /// in this file.
    #[inline]
    pub unsafe fn is_array_index(&self) -> bool {
        let mut index: u32 = 0;
        self.as_array_index(index.p())
    }

    #[inline]
    pub unsafe fn as_array_index(&self, index: Ptr<u32>) -> bool {
        is_heap_object::<String, CastTraitsString>(self.base.base.p())
            && cast_ptr::<String, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug()).as_array_index(index)
    }

    #[inline]
    pub unsafe fn as_integer_index(&self, index: Ptr<usize>) -> bool {
        is_heap_object::<String, CastTraitsString>(self.base.base.p())
            && cast_ptr::<String, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug()).as_integer_index(index)
    }
}

impl SubStringRange {
    #[inline]
    pub unsafe fn new(string: Tagged<String>, no_gc: Ptr<DisallowGarbageCollection>, first: i32, length: i32) -> Self {
        Self { string, first, length: if length == -1 { string.length() } else { length as u32 } as i32, no_gc }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SubStringRangeIterator {
    pub content: FlatContent,
    pub offset: i32,
}

impl SubStringRangeIterator {
    #[inline]
    pub unsafe fn deref(&self) -> u16 { self.content.get(self.offset as u32) }

    #[inline]
    pub unsafe fn ne(&self, other: Ptr<Self>) -> bool {
        !self.content.uses_same_string(other.content.p()) || self.offset != other.offset
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        self.m().offset = self.offset.wrapping_add(1);
        self.p()
    }

    #[inline]
    pub unsafe fn new(from: Tagged<String>, offset: i32, no_gc: Ptr<DisallowGarbageCollection>) -> Self {
        let mut this = Self { content: rt::room!(FlatContent), offset: 0 };
        from.get_flat_content(this.content.p(), no_gc);
        this.offset = offset;
        this
    }
}

impl SubStringRange {
    #[inline]
    pub unsafe fn begin(&self, ret: Ptr<SubStringRangeIterator>) {
        *ret.m() = SubStringRangeIterator::new(self.string, self.first, self.no_gc);
    }

    #[inline]
    pub unsafe fn end(&self, ret: Ptr<SubStringRangeIterator>) {
        *ret.m() = SubStringRangeIterator::new(self.string, self.first.wrapping_add(self.length), self.no_gc);
    }
}

impl SeqOneByteString {
    /// Initializes padding bytes. Potentially zeros tail of the payload too!
    #[inline]
    pub unsafe fn clear_padding_destructively(&self, length: u32) {
        // Ensure we are not killing the map word, which is already set at this point
        const {
            assert!(
                (((size_of::<Self>() + 0 * size_of::<u8>()) as i32 as isize + OBJECT_ALIGNMENT_MASK)
                    & !OBJECT_ALIGNMENT_MASK) as i32 as isize
                    >= OBJECT_ALIGNMENT + TAGGED_SIZE as isize
            )
        };
        rt::memset_inline(
            self.p()
                .cast::<i8>()
                .offset(Self::size_for(length as i32) as isize)
                .offset(OBJECT_ALIGNMENT.wrapping_neg())
                .cast::<rt::c_void>(),
            0i32,
            OBJECT_ALIGNMENT as usize,
        );
    }
}

impl SeqTwoByteString {
    /// Initializes padding bytes. Potentially zeros tail of the payload too!
    #[inline]
    pub unsafe fn clear_padding_destructively(&self, length: u32) {
        // Ensure we are not killing the map word, which is already set at this point
        const {
            assert!(
                (((size_of::<Self>() + 0 * size_of::<u16>()) as i32 as isize + OBJECT_ALIGNMENT_MASK)
                    & !OBJECT_ALIGNMENT_MASK) as i32 as isize
                    >= OBJECT_ALIGNMENT + TAGGED_SIZE as isize
            )
        };
        rt::memset_inline(
            self.p()
                .cast::<i8>()
                .offset(Self::size_for(length as i32) as isize)
                .offset(OBJECT_ALIGNMENT.wrapping_neg())
                .cast::<rt::c_void>(),
            0i32,
            OBJECT_ALIGNMENT as usize,
        );
    }
}

impl String {
    /// Returns true if string can be internalized without copying. In such cases
    /// the string is inserted into the string table and its map is changed to an
    /// internalized equivalent.
    #[inline]
    pub unsafe fn is_in_place_internalizable(string: Tagged<Self>) -> bool {
        Self::is_in_place_internalizable_instance_type(string.map().instance_type())
    }

    #[inline]
    pub unsafe fn is_in_place_internalizable_instance_type(instance_type: InstanceType) -> bool {
        match instance_type {
            instance_types::SEQ_TWO_BYTE_STRING_TYPE
            | instance_types::SEQ_ONE_BYTE_STRING_TYPE
            | instance_types::SHARED_SEQ_TWO_BYTE_STRING_TYPE
            | instance_types::SHARED_SEQ_ONE_BYTE_STRING_TYPE
            | instance_types::EXTERNAL_TWO_BYTE_STRING_TYPE
            | instance_types::EXTERNAL_ONE_BYTE_STRING_TYPE
            | instance_types::SHARED_EXTERNAL_TWO_BYTE_STRING_TYPE
            | instance_types::SHARED_EXTERNAL_ONE_BYTE_STRING_TYPE => true,
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn is_in_place_internalizable_excluding_external(instance_type: InstanceType) -> bool {
        Self::is_in_place_internalizable_instance_type(instance_type) && !is_external_string(instance_type)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqOneByteStringBodyDescriptor {
    pub _empty: u8,
}

impl SeqOneByteStringBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        unchecked_cast_heap_object::<Tagged<SeqOneByteString>>(raw_object).allocated_size()
    }
}

rt::forward!(SeqOneByteStringBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqTwoByteStringBodyDescriptor {
    pub _empty: u8,
}

impl SeqTwoByteStringBodyDescriptor {
    #[inline]
    pub unsafe fn size_of(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 {
        unchecked_cast_heap_object::<Tagged<SeqTwoByteString>>(raw_object).allocated_size()
    }
}

rt::forward!(SeqTwoByteStringBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

impl String {
    pub unsafe fn slow_share_direct_handle(isolate: Ptr<Isolate>, source: DirectHandle<Self>) -> DirectHandle<Self> {
        // DCHECK(v8_flags.shared_strings);
        let flat = Self::flatten_isolate_string_direct_handle(isolate, source, AllocationType::SharedOld);
        // Do not recursively call Share, so directly compute the sharing strategy for
        // the flat string, which could already be a copy or an existing string from
        // e.g. a shortcut ConsString.
        let mut new_map = MaybeDirectHandle::<Map>::new();
        match isolate.factory().compute_sharing_strategy_for_string(flat, new_map.p()) {
            StringTransitionStrategy::Copy => {}
            StringTransitionStrategy::InPlace => {
                // A relaxed write is sufficient here, because at this point the string
                // has not yet escaped the current thread.
                // DCHECK(HeapLayout::in_any_shared_space(*flat));
                flat.set_map_no_write_barrier(isolate, new_map.to_handle_checked().deref());
                return flat;
            }
            StringTransitionStrategy::AlreadyTransitioned => return flat,
        }
        let length = flat.length();
        if flat.is_one_byte_representation() {
            let copy = <DirectHandle<SeqOneByteString>>::from_handle(
                isolate.factory().new_raw_shared_one_byte_string(length).to_handle_checked(),
            );
            let no_gc = DisallowGarbageCollection::new();
            Self::write_to_flat(flat.deref(), copy.get_chars(no_gc), 0, length);
            return DirectHandle::from_direct_handle_seq_one_byte_string(copy);
        }
        let copy = <DirectHandle<SeqTwoByteString>>::from_handle(
            isolate.factory().new_raw_shared_two_byte_string(length).to_handle_checked(),
        );
        let no_gc = DisallowGarbageCollection::new();
        Self::write_to_flat(flat.deref(), copy.get_chars(no_gc), 0, length);
        DirectHandle::from_direct_handle_seq_two_byte_string(copy)
    }

    pub unsafe fn slow_share_handle(isolate: Ptr<Isolate>, source: Handle_2<Self>) -> Handle_2<Self> {
        // DCHECK(v8_flags.shared_strings);
        let flat = Self::flatten_isolate_string_handle(isolate, source, AllocationType::SharedOld);
        // Do not recursively call Share, so directly compute the sharing strategy for
        // the flat string, which could already be a copy or an existing string from
        // e.g. a shortcut ConsString.
        let mut new_map = MaybeDirectHandle::<Map>::new();
        match isolate.factory().compute_sharing_strategy_for_string(DirectHandle::from_handle(flat), new_map.p()) {
            StringTransitionStrategy::Copy => {}
            StringTransitionStrategy::InPlace => {
                // A relaxed write is sufficient here, because at this point the string
                // has not yet escaped the current thread.
                // DCHECK(HeapLayout::in_any_shared_space(*flat));
                flat.set_map_no_write_barrier(isolate, new_map.to_handle_checked().deref());
                return flat;
            }
            StringTransitionStrategy::AlreadyTransitioned => return flat,
        }
        let length = flat.length();
        if flat.is_one_byte_representation() {
            let copy = isolate.factory().new_raw_shared_one_byte_string(length).to_handle_checked();
            let no_gc = DisallowGarbageCollection::new();
            Self::write_to_flat(flat.deref(), copy.get_chars(no_gc), 0, length);
            return Handle_2::from_handle(copy);
        }
        let copy = isolate.factory().new_raw_shared_two_byte_string(length).to_handle_checked();
        let no_gc = DisallowGarbageCollection::new();
        Self::write_to_flat(flat.deref(), copy.get_chars(no_gc), 0, length);
        Handle_2::from_handle(copy)
    }
}

pub unsafe fn migrate_external_string(isolate: Ptr<Isolate>, string: Tagged<String>, internalized: Tagged<String>) {
    let from_wrapper = cast::<ExternalString, String, _, Tagged<ExternalString>>(string).resource_wrapper(isolate);
    rt::dcheck!(!from_wrapper.is_null());
    let mut to = <Tagged<ExternalString>>::new();
    if !try_cast_tagged::<ExternalString, _, _, _, CastTraitsExternalString, _>(internalized, to.p()) {
        // Duped into an existing non-external string.
        return;
    }
    if !to.resource_wrapper(isolate).is_null() {
        // Duped into an existing external string.
        return;
    }
    // |internalized| is a new copy of |string|; hand over the wrapper.
    to.set_resource_wrapper(isolate, from_wrapper);
}

impl ExternalString {
    pub unsafe fn init_pointer_table_fields_during_externalization(&self, new_map: Tagged<Map>, isolate: Ptr<Isolate>) {
        self.resource.setup_lazily_initialized();
        let is_uncached =
            (new_map.instance_type() as u32 & UNCACHED_EXTERNAL_STRING_MASK) == kUncachedExternalStringTag;
        if !is_uncached {
            self.resource_data.init(self.address(), IsolateForSandbox::from_isolate(isolate), NULL_ADDRESS);
        }
    }
}

impl String {
    pub unsafe fn make_thin_isolate(&self, isolate: Ptr<Isolate>, internalized: Tagged<InternalizedString>) {
        let no_gc = DisallowGarbageCollection::new();
        // DCHECK_NE(this, internalized);
        synchronization_point!(string_view::of(c"MakeThinString"));
        let initial_map = self.map_with_tag(ACQUIRE_LOAD);
        let initial_shape = StringShape::from_map(initial_map);
        // DCHECK(!initial_shape.is_thin());
        let mut may_contain_recorded_slots = initial_shape.is_indirect();
        // Recorded slots never live on young-generation pages, so for a young string
        // there is nothing to remove. Checking that here lets
        // Heap::notify_object_size_change() skip its call to
        // Heap::clear_recorded_slot_range() for a sizable fraction of all transitions: a
        // freshly built cons or sliced string that gets internalized has often never
        // been promoted.
        if may_contain_recorded_slots && HeapLayout::in_young_generation_heap_object(Tagged::from_ptr(self.p()).base) {
            may_contain_recorded_slots = false;
        }
        let old_size = self.size_from_map(initial_map);
        let roots = ReadOnlyRoots::from_isolate(isolate);
        let target_map = <Tagged<Map>>::from_tagged_read_only(if internalized.is_one_byte_representation() {
            roots.thin_one_byte_string_map()
        } else {
            roots.thin_two_byte_string_map()
        });
        if initial_shape.is_external() {
            // Notify GC about the layout change before the transition to avoid
            // concurrent marking from observing any in-between state (e.g.
            // ExternalString map where the resource field is overwritten with a
            // tagged pointer).
            // ExternalString -> ThinString transitions can only happen on the
            // main-thread.
            isolate.as_isolate().heap_mut().notify_object_layout_change(
                Tagged::from_ptr(self.p()).base,
                no_gc.p(),
                InvalidateRecordedSlots::new(true),
                InvalidateExternalPointerSlots::new(true),
                size_of::<ThinString>() as i32,
            );
            migrate_external_string(
                isolate.as_isolate(),
                Tagged::from_ptr(self.p()),
                Tagged::from_tagged(internalized),
            );
        }
        // Update actual first and then do release store on the map word. This ensures
        // that the concurrent marker will read the pointer when visiting a
        // ThinString.
        let thin = unchecked_cast_2::<_, Tagged<ThinString>>(Tagged::from_ptr(self.p()));
        thin.set_actual(internalized, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // DCHECK_GE(old_size, sizeof(ThinString));
        let size_delta = old_size.wrapping_sub(size_of::<ThinString>() as i32);
        if size_delta != 0 {
            if !HeapLayout::in_any_large_space(thin.base) {
                isolate.heap_mut().notify_object_size_change(
                    thin.base,
                    old_size,
                    size_of::<ThinString>() as i32,
                    if may_contain_recorded_slots {
                        ClearRecordedSlots::new(true)
                    } else {
                        ClearRecordedSlots::new(false)
                    },
                );
            } else {
                // We don't need special handling for the combination in_any_large_space &&
                // may_contain_recorded_slots, because indirect strings never get that
                // large.
                // DCHECK(!may_contain_recorded_slots);
            }
        }
        if initial_shape.is_external() {
            self.set_map_isolate::<Isolate>(isolate, target_map, RELEASE_STORE);
        } else {
            self.set_map_safe_transition::<Isolate>(isolate, target_map, RELEASE_STORE);
        }
    }

    pub unsafe fn make_thin_local_isolate(&self, isolate: Ptr<LocalIsolate>, internalized: Tagged<InternalizedString>) {
        let no_gc = DisallowGarbageCollection::new();
        // DCHECK_NE(this, internalized);
        synchronization_point!(string_view::of(c"MakeThinString"));
        let initial_map = self.map_with_tag(ACQUIRE_LOAD);
        let initial_shape = StringShape::from_map(initial_map);
        // DCHECK(!initial_shape.is_thin());
        let mut may_contain_recorded_slots = initial_shape.is_indirect();
        // Recorded slots never live on young-generation pages, so for a young string
        // there is nothing to remove. Checking that here lets
        // Heap::notify_object_size_change() skip its call to
        // Heap::clear_recorded_slot_range() for a sizable fraction of all transitions: a
        // freshly built cons or sliced string that gets internalized has often never
        // been promoted.
        if may_contain_recorded_slots && HeapLayout::in_young_generation_heap_object(Tagged::from_ptr(self.p()).base) {
            may_contain_recorded_slots = false;
        }
        let old_size = self.size_from_map(initial_map);
        let roots = ReadOnlyRoots::from_local_isolate(isolate);
        let target_map = <Tagged<Map>>::from_tagged_read_only(if internalized.is_one_byte_representation() {
            roots.thin_one_byte_string_map()
        } else {
            roots.thin_two_byte_string_map()
        });
        if initial_shape.is_external() {
            // Notify GC about the layout change before the transition to avoid
            // concurrent marking from observing any in-between state (e.g.
            // ExternalString map where the resource field is overwritten with a
            // tagged pointer).
            // ExternalString -> ThinString transitions can only happen on the
            // main-thread.
            isolate.as_isolate().heap_mut().notify_object_layout_change(
                Tagged::from_ptr(self.p()).base,
                no_gc.p(),
                InvalidateRecordedSlots::new(true),
                InvalidateExternalPointerSlots::new(true),
                size_of::<ThinString>() as i32,
            );
            migrate_external_string(
                isolate.as_isolate(),
                Tagged::from_ptr(self.p()),
                Tagged::from_tagged(internalized),
            );
        }
        // Update actual first and then do release store on the map word. This ensures
        // that the concurrent marker will read the pointer when visiting a
        // ThinString.
        let thin = unchecked_cast_2::<_, Tagged<ThinString>>(Tagged::from_ptr(self.p()));
        thin.set_actual(internalized, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // DCHECK_GE(old_size, sizeof(ThinString));
        let size_delta = old_size.wrapping_sub(size_of::<ThinString>() as i32);
        if size_delta != 0 {
            if !HeapLayout::in_any_large_space(thin.base) {
                isolate.heap_mut().notify_object_size_change(
                    thin.base,
                    old_size,
                    size_of::<ThinString>() as i32,
                    if may_contain_recorded_slots {
                        ClearRecordedSlots::new(true)
                    } else {
                        ClearRecordedSlots::new(false)
                    },
                );
            } else {
                // We don't need special handling for the combination in_any_large_space &&
                // may_contain_recorded_slots, because indirect strings never get that
                // large.
                // DCHECK(!may_contain_recorded_slots);
            }
        }
        if initial_shape.is_external() {
            self.set_map_isolate::<LocalIsolate>(isolate, target_map, RELEASE_STORE);
        } else {
            self.set_map_safe_transition::<LocalIsolate>(isolate, target_map, RELEASE_STORE);
        }
    }
}

pub unsafe fn compute_external_string_map_no_is_one_byte(
    isolate: Ptr<Isolate>,
    string: Tagged<String>,
    size: i32,
) -> Tagged<Map> {
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let shape = StringShape::new(string);
    let is_internalized = shape.is_internalized();
    let is_shared = shape.is_shared();
    if size < size_of::<ExternalString>() as i32 {
        if is_internalized {
            Tagged::from_tagged_read_only(roots.uncached_external_internalized_two_byte_string_map())
        } else {
            <Tagged<Map>>::from_tagged_read_only(if is_shared {
                roots.shared_uncached_external_two_byte_string_map()
            } else {
                roots.uncached_external_two_byte_string_map()
            })
        }
    } else if is_internalized {
        Tagged::from_tagged_read_only(roots.external_internalized_two_byte_string_map())
    } else {
        <Tagged<Map>>::from_tagged_read_only(if is_shared {
            roots.shared_external_two_byte_string_map()
        } else {
            roots.external_two_byte_string_map()
        })
    }
}

pub unsafe fn compute_external_string_map_is_one_byte(
    isolate: Ptr<Isolate>,
    string: Tagged<String>,
    size: i32,
) -> Tagged<Map> {
    let roots = ReadOnlyRoots::from_isolate(isolate);
    let shape = StringShape::new(string);
    let is_internalized = shape.is_internalized();
    let is_shared = shape.is_shared();
    if size < size_of::<ExternalString>() as i32 {
        if is_internalized {
            Tagged::from_tagged_read_only(roots.uncached_external_internalized_one_byte_string_map())
        } else {
            <Tagged<Map>>::from_tagged_read_only(if is_shared {
                roots.shared_uncached_external_one_byte_string_map()
            } else {
                roots.uncached_external_one_byte_string_map()
            })
        }
    } else if is_internalized {
        Tagged::from_tagged_read_only(roots.external_internalized_one_byte_string_map())
    } else {
        <Tagged<Map>>::from_tagged_read_only(if is_shared {
            roots.shared_external_one_byte_string_map()
        } else {
            roots.external_one_byte_string_map()
        })
    }
}

rt::forward!(Ptr<Isolate> as ComputeExternalStringMap<false>: compute_external_string_map(isolate: Self, string: Tagged<String>, size: i32) -> Tagged<Map> = compute_external_string_map_no_is_one_byte);
rt::forward!(Ptr<Isolate> as ComputeExternalStringMap<true>: compute_external_string_map(isolate: Self, string: Tagged<String>, size: i32) -> Tagged<Map> = compute_external_string_map_is_one_byte);

pub trait ComputeExternalStringMap<const IS_ONE_BYTE: bool>: Sized {
    unsafe fn compute_external_string_map(isolate: Ptr<Isolate>, string: Tagged<String>, size: i32) -> Tagged<Map>;
}

impl String {
    pub unsafe fn make_external(
        isolate: Ptr<Isolate>,
        string: DirectHandle<Self>,
        resource: Ptr<ExternalStringResource>,
    ) -> bool {
        // The wrapper is allocated up front, as this may trigger a GC, which isn't
        // allowed anymore once the transition starts. It takes over the resource only
        // if the transition happens.
        let wrapper = ExternalStringResourceWrapper::make(isolate);
        string.make_external_with_wrapper(isolate, resource, wrapper)
    }

    pub unsafe fn make_external_external_one_byte_string_resource(
        isolate: Ptr<Isolate>,
        string: DirectHandle<Self>,
        resource: Ptr<ExternalOneByteStringResource>,
    ) -> bool {
        // See above.
        let wrapper = ExternalStringResourceWrapper::make(isolate);
        string.make_external_with_wrapper_external_one_byte_string_resource(isolate, resource, wrapper)
    }

    #[cfg(not(feature = "libv8.so"))]
    /// The non-allocating part of make_external().
    pub unsafe fn make_external_with_wrapper(
        &self,
        isolate: Ptr<Isolate>,
        resource: Ptr<ExternalStringResource>,
        wrapper: Ptr<ExternalStringResourceWrapper>,
    ) -> bool {
        // Disallow garbage collection to avoid possible GC vs string access deadlock.
        let no_gc = DisallowGarbageCollection::new();
        rt::dcheck!(!wrapper.is_null());
        rt::dcheck!(wrapper.resource().is_null());
        synchronization_point!(string_view::of(c"MakeExternalTwoByteString"));
        // Externalizing twice leaks the external resource, so it's
        // prohibited by the API.
        rt::dcheck!(self.supports_externalization(v8_primitive::StringEncoding::TWO_BYTE_ENCODING));
        rt::dcheck!(resource.cast::<ExternalStringResourceBase>().dyn_is_cacheable());
        let size = self.size(); // Byte size of the original string.
        // Abort if size does not allow in-place conversion.
        if size < size_of::<UncachedExternalString>() as i32 {
            return false;
        }
        // Read-only strings cannot be made external, since that would mutate the
        // string.
        if HeapLayout::in_read_only_space(TaggedHeapObject::from_heap_object(self.base.base.base.p())) {
            return false;
        }
        if self.is_shared() {
            return self.mark_for_externalization_during_gc::<_, false>(isolate, resource);
        }
        let is_internalized =
            is_heap_object::<InternalizedString, CastTraitsInternalizedString>(self.base.base.base.p());
        let has_pointers = StringShape::new(Tagged::from_ptr(self.p())).is_indirect();
        rt::object!(mutex_guard = MutexGuardIf::construct(isolate.internalized_string_access(), is_internalized));
        // Morph the string to an external string by replacing the map and
        // reinitializing the fields.  This won't work if the space the existing
        // string occupies is too small for a regular external string.  Instead, we
        // resort to an uncached external string instead, omitting the field caching
        // the address of the backing store.  When we encounter uncached external
        // strings in generated code, we need to bailout to runtime.
        let new_map = compute_external_string_map_no_is_one_byte(isolate, Tagged::from_ptr(self.p()), size);
        // Byte size of the external String object.
        let new_size = self.size_from_map(new_map);
        if has_pointers {
            isolate.heap_mut().notify_object_layout_change(
                TaggedHeapObject::from_heap_object(self.base.base.base.p()),
                no_gc.p(),
                InvalidateRecordedSlots::new(true),
                InvalidateExternalPointerSlots::new(false),
                new_size,
            );
        }
        if !HeapLayout::in_any_large_space(TaggedHeapObject::from_heap_object(self.base.base.base.p())) {
            isolate.heap_mut().notify_object_size_change(
                TaggedHeapObject::from_heap_object(self.base.base.base.p()),
                size,
                new_size,
                if has_pointers { ClearRecordedSlots::new(true) } else { ClearRecordedSlots::new(false) },
            );
        } else {
            // We don't need special handling for the combination in_any_large_space &&
            // has_pointers, because indirect strings never get that large.
            rt::dcheck!(!has_pointers);
        }
        // The pointer table slots must be initialized before the new map is
        // installed. Otherwise, a GC marking thread may see the new map before the
        // slots are initialized and attempt to mark the (invalid) table entries as
        // alive.
        self.p().cast::<ExternalString>().init_pointer_table_fields_during_externalization(new_map, isolate);
        // We are storing the new map using release store after creating a filler in
        // the notify_object_size_change call for the left-over space to avoid races with
        // the sweeper thread.
        self.set_map_isolate::<Isolate>(isolate, new_map, RELEASE_STORE);
        let self_ = cast_ptr::<ExternalTwoByteString, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug());
        wrapper.set_resource(resource.cast());
        self_.set_resource_wrapper(isolate, wrapper);
        isolate.heap_mut().register_external_string(Tagged::from_ptr(self.p()));
        // Force regeneration of the hash value.
        if is_internalized {
            self_.ensure_hash();
        }
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_external_with_wrapper_external_one_byte_string_resource(
        &self,
        isolate: Ptr<Isolate>,
        resource: Ptr<ExternalOneByteStringResource>,
        wrapper: Ptr<ExternalStringResourceWrapper>,
    ) -> bool {
        // Disallow garbage collection to avoid possible GC vs string access deadlock.
        let no_gc = DisallowGarbageCollection::new();
        rt::dcheck!(!wrapper.is_null());
        rt::dcheck!(wrapper.resource().is_null());
        synchronization_point!(string_view::of(c"MakeExternalOneByteString"));
        // Externalizing twice leaks the external resource, so it's
        // prohibited by the API.
        rt::dcheck!(self.supports_externalization(v8_primitive::StringEncoding::ONE_BYTE_ENCODING));
        rt::dcheck!(resource.cast::<ExternalStringResourceBase>().dyn_is_cacheable());
        let size = self.size(); // Byte size of the original string.
        // Abort if size does not allow in-place conversion.
        if size < size_of::<UncachedExternalString>() as i32 {
            return false;
        }
        // Read-only strings cannot be made external, since that would mutate the
        // string.
        if HeapLayout::in_read_only_space(TaggedHeapObject::from_heap_object(self.base.base.base.p())) {
            return false;
        }
        if self.is_shared() {
            return self.mark_for_externalization_during_gc::<_, true>(isolate, resource);
        }
        let is_internalized =
            is_heap_object::<InternalizedString, CastTraitsInternalizedString>(self.base.base.base.p());
        let has_pointers = StringShape::new(Tagged::from_ptr(self.p())).is_indirect();
        rt::object!(mutex_guard = MutexGuardIf::construct(isolate.internalized_string_access(), is_internalized));
        // Morph the string to an external string by replacing the map and
        // reinitializing the fields.  This won't work if the space the existing
        // string occupies is too small for a regular external string.  Instead, we
        // resort to an uncached external string instead, omitting the field caching
        // the address of the backing store.  When we encounter uncached external
        // strings in generated code, we need to bailout to runtime.
        let new_map = compute_external_string_map_is_one_byte(isolate, Tagged::from_ptr(self.p()), size);
        if !HeapLayout::in_any_large_space(TaggedHeapObject::from_heap_object(self.base.base.base.p())) {
            // Byte size of the external String object.
            let new_size = self.size_from_map(new_map);
            if has_pointers {
                rt::dcheck!(!HeapLayout::in_writable_shared_space(TaggedHeapObject::from_heap_object(
                    self.base.base.base.p()
                )));
                isolate.heap_mut().notify_object_layout_change(
                    TaggedHeapObject::from_heap_object(self.base.base.base.p()),
                    no_gc.p(),
                    InvalidateRecordedSlots::new(true),
                    InvalidateExternalPointerSlots::new(false),
                    new_size,
                );
            }
            isolate.heap_mut().notify_object_size_change(
                TaggedHeapObject::from_heap_object(self.base.base.base.p()),
                size,
                new_size,
                if has_pointers { ClearRecordedSlots::new(true) } else { ClearRecordedSlots::new(false) },
            );
        } else {
            // We don't need special handling for the combination in_any_large_space &&
            // has_pointers, because indirect strings never get that large.
            rt::dcheck!(!has_pointers);
        }
        // The pointer table slots must be initialized before the new map is
        // installed. Otherwise, a GC marking thread may see the new map before the
        // slots are initialized and attempt to mark the (invalid) table entries as
        // alive.
        self.p().cast::<ExternalString>().init_pointer_table_fields_during_externalization(new_map, isolate);
        // We are storing the new map using release store after creating a filler in
        // the notify_object_size_change call for the left-over space to avoid races with
        // the sweeper thread.
        self.set_map_isolate::<Isolate>(isolate, new_map, RELEASE_STORE);
        let self_ = cast_ptr::<ExternalOneByteString, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug());
        wrapper.set_resource(resource.cast());
        self_.set_resource_wrapper(isolate, wrapper);
        isolate.heap_mut().register_external_string(Tagged::from_ptr(self.p()));
        // Force regeneration of the hash value.
        if is_internalized {
            self_.ensure_hash();
        }
        true
    }

    pub unsafe fn supports_externalization(&self, encoding: v8_primitive::StringEncoding) -> bool {
        if is_heap_object::<ThinString, CastTraitsThinString>(self.base.base.base.p()) {
            return cast_ptr::<ThinString, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug())
                .actual()
                .supports_externalization(encoding);
        }
        // RO_SPACE strings cannot be externalized.
        if HeapLayout::in_read_only_space(TaggedHeapObject::from_heap_object(self.base.base.base.p())) {
            return false;
        }
        rt::dcheck!(size_of::<UncachedExternalString>() as i128 <= HeapObject::size(self) as i128);
        let shape = StringShape::new(Tagged::from_ptr(self.p()));
        // Already an external string.
        if shape.is_external() {
            return false;
        }
        // Only strings in old space can be externalized.
        if HeapLayout::in_young_generation_heap_object(Tagged::from_ptr(self.p()).base) {
            return false;
        }
        let page = MemoryChunk::from_heap_object(Tagged::from_ptr(self.p())).metadata_no_isolate_check_mut();
        if page.is_writable_shared() {
            return false;
        }
        if Isolate::from_heap(page.heap()).is_executing_api_interrupt() {
            // Disallow externalizing strings during API interrupts. In-place
            // externalization shrinks SeqStrings and changes their representation,
            // which would invalidate cached string_prepare_for_get_code_unit pointers in
            // compiled Wasm loops.
            return false;
        }
        // Encoding changes are not supported.
        const { assert!(STRING_ENCODING_MASK == 1 << 3) };
        const { assert!(v8_primitive::StringEncoding::ONE_BYTE_ENCODING as i32 == 1 << 3) };
        const { assert!(v8_primitive::StringEncoding::TWO_BYTE_ENCODING as i32 == 0) };
        (shape.is_one_byte() as u32) << 3 == encoding as u32
    }

    /// Printing utility functions.
    /// - print_uc16 prints the raw string contents to the given stream.
    ///   Non-printable characters are formatted as hex, but otherwise the string
    ///   is printed as-is.
    /// - string_short_print and StringPrint have extra formatting: they add a
    ///   prefix and suffix depending on the string kind, may add other information
    ///   such as the string heap object address, may truncate long strings, etc.
    pub unsafe fn prefix_for_debug_print(&self) -> Ptr<i8> {
        let shape = StringShape::new(Tagged::from_ptr(self.p()));
        if self.is_two_byte_representation() {
            if shape.is_internalized() {
                c"u#".p()
            } else if shape.is_cons() {
                c"uc\"".p()
            } else if shape.is_thin() {
                c"u>\"".p()
            } else if shape.is_external() {
                c"ue\"".p()
            } else {
                c"u\"".p()
            }
        } else if shape.is_internalized() {
            c"#".p()
        } else if shape.is_cons() {
            c"c\"".p()
        } else if shape.is_thin() {
            c">\"".p()
        } else if shape.is_external() {
            c"e\"".p()
        } else {
            c"\"".p()
        }
    }

    pub unsafe fn suffix_for_debug_print(&self) -> Ptr<i8> {
        let shape = StringShape::new(Tagged::from_ptr(self.p()));
        if shape.is_internalized() {
            return Ptr::new(rt::EMPTY.as_ptr());
        }
        c"\"".p()
    }

    pub unsafe fn string_short_print(&self, accumulator: Ptr<StringStream>) {
        let len = self.length();
        (*accumulator).add_with_args_string_view_u32(string_view::of(c"<String[%u]: "), len);
        (*accumulator).add(string_view::from_value(self.prefix_for_debug_print()));
        if len > Self::MAX_SHORT_PRINT_LENGTH {
            (*accumulator).add(string_view::of(c"...<truncated>>"));
            (*accumulator).add(string_view::from_value(self.suffix_for_debug_print()));
            accumulator.put(b'>' as i8);
            return;
        }
        self.print_uc16_string_stream(accumulator, 0, len as i32);
        (*accumulator).add(string_view::from_value(self.suffix_for_debug_print()));
        accumulator.put(b'>' as i8);
    }

    pub unsafe fn print_uc16(&self, os: Ptr<ostream>, start: i32, mut end: i32) {
        if end < 0 {
            end = self.length() as i32;
        }
        rt::object!(stream = StringCharacterStream::construct(Tagged::from_ptr(self.p()), start as u32));
        let mut i = start;
        while i < end && stream.has_more() {
            print_as_uc16(os, Ptr::to(&mut AsUC16::new(stream.get_next())));
            i += 1;
        }
    }

    pub unsafe fn print_uc16_string_stream(&self, accumulator: Ptr<StringStream>, start: i32, mut end: i32) {
        if end < 0 {
            end = self.length() as i32;
        }
        rt::object!(stream = StringCharacterStream::construct(Tagged::from_ptr(self.p()), start as u32));
        let mut i = start;
        while i < end && stream.has_more() {
            let c = stream.get_next();
            if c == b'\n' as u16 {
                (*accumulator).add(string_view::of(c"\\n"));
            } else if c == 13 {
                (*accumulator).add(string_view::of(c"\\r"));
            } else if c == 92 {
                (*accumulator).add(string_view::of(c"\\\\"));
            } else if isprint(c as i32) == 0 {
                (*accumulator).add_with_args_string_view_u16(string_view::of(c"\\x%02x"), c);
            } else {
                accumulator.put(c as i8);
            }
            i += 1;
        }
    }

    /// This is used for calculating array indices but differs from an
    /// Array Index in the regard that this does not support the full
    /// array index range. This only supports positive numbers less than
    /// or equal to INT_MAX.
    ///
    /// String::as_array_index might be a better fit if you're looking to
    /// calculate the array index.
    ///
    /// if val < 0 or val > INT_MAX, returns -1
    /// if 0 <= val <= INT_MAX, returns val
    pub unsafe fn to_array_index(addr: usize) -> i32 {
        let key = <Tagged<Self>>::with_ptr(addr);
        let mut index: u32 = 0;
        if !key.as_array_index(index.p()) {
            return -1;
        }
        if index <= 2147483647 {
            return index as i32;
        }
        -1
    }

    /// ES6 section 7.1.3.1 ToNumber Applied to the String Type
    pub unsafe fn to_number_direct_handle(
        isolate: Ptr<Isolate>,
        subject: DirectHandle<Self>,
    ) -> DirectHandle<Number, Handle<Number>> {
        DirectHandle::from_handle(isolate.factory().new_number_young(string_to_double_isolate(
            isolate,
            subject,
            ConversionFlag::ALLOW_NON_DECIMAL_PREFIX,
            0.0,
        )))
    }

    pub unsafe fn to_number_handle(isolate: Ptr<Isolate>, subject: Handle_2<Self>) -> Handle<Number> {
        isolate.factory().new_number_young(string_to_double_isolate(
            isolate,
            DirectHandle::from_handle(subject),
            ConversionFlag::ALLOW_NON_DECIMAL_PREFIX,
            0.0,
        ))
    }

    pub unsafe fn slow_get_flat_content(
        &self,
        ret: Ptr<FlatContent>,
        no_gc: Ptr<DisallowGarbageCollection>,
        access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    ) {
        let mut string = Tagged::from_ptr(self.p());
        let mut shape = StringShape::new(string);
        let mut offset: u32 = 0;
        // Extract cons- and sliced strings.
        if shape.is_cons() {
            let cons = cast::<ConsString, Self, _, Tagged<ConsString>>(string);
            if !cons.is_flat() {
                *ret.m() = FlatContent::new(no_gc);
                return;
            }
            string = cons.first();
            shape = StringShape::new(string);
        } else if shape.is_sliced() {
            let slice = cast::<SlicedString, Self, _, Tagged<SlicedString>>(string);
            offset = (*slice.arrow()).offset() as u32;
            string = slice.parent();
            shape = StringShape::new(string);
        }
        rt::dcheck!(!shape.is_cons());
        rt::dcheck!(!shape.is_sliced());
        // Extract thin strings.
        if shape.is_thin() {
            let thin = cast::<ThinString, Self, _, Tagged<ThinString>>(string);
            string.assign::<InternalizedString, _>(thin.actual());
            shape = StringShape::new(string);
        }
        rt::dcheck!(shape.is_direct());
        Self::get_flat_content_from_direct_string(ret, no_gc, string, shape, offset, self.length(), access_guard);
    }

    /// Return a UTF8 representation of this string.
    ///
    /// The output string is null terminated and any null characters in the source
    /// string are replaced with spaces. The length of the output buffer is
    /// returned in length_output if that is not a null pointer. This string
    /// should be nearly flat, otherwise the performance of this method may be
    /// very slow (quadratic in the length).
    pub unsafe fn to_c_string_u32(
        &self,
        offset: u32,
        length: u32,
        length_return: Ptr<usize>,
    ) -> UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8> {
        rt::dcheck!(length <= self.length());
        rt::dcheck!(offset <= self.length().wrapping_sub(length));
        let _cmp = length <= Self::MAX_LENGTH;
        rt::check!(_cmp, v8_fatal, c"length <= String::kMaxLength");
        rt::object!(stream = StringCharacterStream::construct(Tagged::from_ptr(self.p()), offset));
        // First, compute the required size of the output buffer.
        let utf8_bytes = stream.count_utf8_bytes(length);
        if !length_return.is_null() {
            *length_return.m() = utf8_bytes;
        }
        // Second, allocate the output buffer.
        let capacity = utf8_bytes.wrapping_add(1);
        let result = new_array::<i8>(capacity);
        // Third, encode the string into the output buffer.
        stream.reset(Tagged::from_ptr(self.p()), offset);
        let pos = stream.write_utf8_bytes(length, result, utf8_bytes);
        // Add an explicit null terminator
        rt::dcheck!(pos < capacity);
        *result.add(pos).m() = 0;
        UniquePtrArray::with_ptr(result)
    }

    pub unsafe fn to_c_string(&self, length_return: Ptr<usize>) -> UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8> {
        self.to_c_string_u32(0, self.length(), length_return)
    }

    pub unsafe fn to_std_string(&self, ret: Ptr<string>) {
        let length = self.length();
        let _cmp = length <= Self::MAX_LENGTH;
        rt::check!(_cmp, v8_fatal, c"length <= String::kMaxLength");
        rt::object!(stream = StringCharacterStream::construct(Tagged::from_ptr(self.p()), 0));
        let utf8_bytes = stream.count_utf8_bytes(length);
        *ret.m() = string::new();
        let _result = rt::guard(ret);
        ret.resize(utf8_bytes);
        stream.reset(Tagged::from_ptr(self.p()), 0);
        stream.write_utf8_bytes(length, ret.data_mut(), utf8_bytes);
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringWriteToFlatClosure_2<SinkCharT> {
    pub sink: Ptr<Ptr<SinkCharT>>,
    pub no_gc: Ptr<DisallowGarbageCollection>,
    pub access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    pub start: Ptr<u32>,
    pub length: Ptr<u32>,
}

impl<SinkCharT: Copy> StringWriteToFlatClosure_2<SinkCharT> {
    #[inline]
    pub unsafe fn call(&self, str_: Tagged<SeqOneByteString>) -> bool
    where
        *mut SinkCharT: CopyChars<u8>,
    {
        synchronization_point_test_only!(string_view::of(c"StringWriteToFlatSeqOneByteString"));
        <*mut SinkCharT as CopyChars<u8>>::copy_chars(
            (*self.sink).raw(),
            str_.get_chars_with_access_guard(*self.no_gc, self.access_guard).offset(*self.start as isize).raw(),
            *self.length as usize,
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringWriteToFlatClosure_3<SinkCharT> {
    pub sink: Ptr<Ptr<SinkCharT>>,
    pub no_gc: Ptr<DisallowGarbageCollection>,
    pub access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    pub start: Ptr<u32>,
    pub length: Ptr<u32>,
}

impl<SinkCharT: Copy> StringWriteToFlatClosure_3<SinkCharT> {
    #[inline]
    pub unsafe fn call(&self, str_: Tagged<SeqTwoByteString>) -> bool
    where
        *mut SinkCharT: CopyChars<u16>,
    {
        synchronization_point_test_only!(string_view::of(c"StringWriteToFlatSeqTwoByteString"));
        <*mut SinkCharT as CopyChars<u16>>::copy_chars(
            (*self.sink).raw(),
            str_.get_chars_with_access_guard(*self.no_gc, self.access_guard).offset(*self.start as isize).raw(),
            *self.length as usize,
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringWriteToFlatClosure_4<SinkCharT> {
    pub sink: Ptr<Ptr<SinkCharT>>,
    pub start: Ptr<u32>,
    pub length: Ptr<u32>,
}

impl<SinkCharT: Copy> StringWriteToFlatClosure_4<SinkCharT> {
    #[inline]
    pub unsafe fn call(&self, str_: Tagged<ExternalOneByteString>) -> bool
    where
        *mut SinkCharT: CopyChars<u8>,
    {
        synchronization_point_test_only!(string_view::of(c"StringWriteToFlatExternalOneByteString"));
        <*mut SinkCharT as CopyChars<u8>>::copy_chars(
            (*self.sink).raw(),
            str_.get_chars().offset(*self.start as isize).raw(),
            *self.length as usize,
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringWriteToFlatClosure_5<SinkCharT> {
    pub sink: Ptr<Ptr<SinkCharT>>,
    pub start: Ptr<u32>,
    pub length: Ptr<u32>,
}

impl<SinkCharT: Copy> StringWriteToFlatClosure_5<SinkCharT> {
    #[inline]
    pub unsafe fn call(&self, str_: Tagged<ExternalTwoByteString>) -> bool
    where
        *mut SinkCharT: CopyChars<u16>,
    {
        synchronization_point_test_only!(string_view::of(c"StringWriteToFlatExternalTwoByteString"));
        <*mut SinkCharT as CopyChars<u16>>::copy_chars(
            (*self.sink).raw(),
            str_.get_chars().offset(*self.start as isize).raw(),
            *self.length as usize,
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringWriteToFlatClosure<SinkCharT> {
    pub start: Ptr<u32>,
    pub length: Ptr<u32>,
    pub sink: Ptr<Ptr<SinkCharT>>,
    pub access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    pub source: Ptr<Tagged<String>>,
    pub no_gc: Ptr<DisallowGarbageCollection>,
}

impl StringWriteToFlatClosure<u8> {
    #[inline]
    pub unsafe fn call(&self, cons_string: Tagged<ConsString>) -> bool {
        synchronization_point_test_only!(string_view::of(c"StringWriteToFlatConsString"));
        let first = cons_string.first();
        let boundary = first.length();
        // Here we explicitly use signed ints as the values can become
        // negative. The sum of {first_length} and {second_length} is
        // always {length}, but the values can become negative, in which
        // case no characters of the respective string are needed.
        let first_length = boundary.wrapping_sub(*self.start) as i32;
        let second_length = (*self.length as i32).wrapping_sub(first_length);
        // DCHECK_EQ(static_cast<uint32_t>(first_length + second_length), length);
        if second_length >= first_length {
            // DCHECK_GT(second_length, 0);
            // Right hand side is longer.  Recurse over left.
            if first_length > 0 {
                // DCHECK_LT(first_length, length);
                // DCHECK_LT(second_length, length);
                String::write_to_flat_with_access_guard(
                    first,
                    *self.sink,
                    *self.start,
                    first_length as u32,
                    self.access_guard,
                );
                if *self.start == 0 && cons_string.second().base.base.eq(first.base.base) {
                    // DCHECK_LE(boundary * 2, length);
                    copy_chars_u8_u8(
                        (*self.sink).offset(boundary as isize).raw(),
                        (*self.sink).raw(),
                        boundary as usize,
                    );
                    return true;
                }
                *self.sink.m() = (*self.sink).offset(first_length as isize);
                *self.start.m() = 0;
                *self.length.m() = (*self.length).wrapping_sub(first_length as u32);
            } else {
                *self.start.m() = (*self.start).wrapping_sub(boundary);
            }
            *self.source.m() = cons_string.second();
        } else {
            // DCHECK_GT(first_length, 0);
            // Left hand side is longer.  Recurse over right.
            if second_length > 0 {
                // DCHECK_LT(first_length, length);
                // DCHECK_LT(second_length, length);
                let second_start = first_length as u32;
                // DCHECK_EQ(second_start + second_length, length);
                let second = cons_string.second();
                // When repeatedly appending to a string, we get a cons string
                // that is unbalanced to the left, a list, essentially.  We
                // inline the common case of sequential one-byte right child.
                if second_length == 1 {
                    *(*self.sink).offset(second_start as isize).m() =
                        second.get_with_access_guard(0, self.access_guard) as u8;
                } else if is_seq_one_byte_string_heap_object(second.base) {
                    copy_chars_u8_u8(
                        (*self.sink).offset(second_start as isize).raw(),
                        cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(second)
                            .get_chars_with_access_guard(*self.no_gc, self.access_guard)
                            .raw(),
                        second_length as usize,
                    );
                } else {
                    String::write_to_flat_with_access_guard(
                        second,
                        (*self.sink).offset(second_start as isize),
                        0,
                        second_length as u32,
                        self.access_guard,
                    );
                }
                *self.length.m() = (*self.length).wrapping_sub(second_length as u32);
            }
            *self.source.m() = first;
        }
        *self.length == 0
    }
}

impl StringWriteToFlatClosure<u16> {
    #[inline]
    pub unsafe fn call(&self, cons_string: Tagged<ConsString>) -> bool {
        synchronization_point_test_only!(string_view::of(c"StringWriteToFlatConsString"));
        let first = cons_string.first();
        let boundary = first.length();
        // Here we explicitly use signed ints as the values can become
        // negative. The sum of {first_length} and {second_length} is
        // always {length}, but the values can become negative, in which
        // case no characters of the respective string are needed.
        let first_length = boundary.wrapping_sub(*self.start) as i32;
        let second_length = (*self.length as i32).wrapping_sub(first_length);
        // DCHECK_EQ(static_cast<uint32_t>(first_length + second_length), length);
        if second_length >= first_length {
            // DCHECK_GT(second_length, 0);
            // Right hand side is longer.  Recurse over left.
            if first_length > 0 {
                // DCHECK_LT(first_length, length);
                // DCHECK_LT(second_length, length);
                String::write_to_flat_with_access_guard(
                    first,
                    *self.sink,
                    *self.start,
                    first_length as u32,
                    self.access_guard,
                );
                if *self.start == 0 && cons_string.second().base.base.eq(first.base.base) {
                    // DCHECK_LE(boundary * 2, length);
                    copy_chars_u16_u16(
                        (*self.sink).offset(boundary as isize).raw(),
                        (*self.sink).raw(),
                        boundary as usize,
                    );
                    return true;
                }
                *self.sink.m() = (*self.sink).offset(first_length as isize);
                *self.start.m() = 0;
                *self.length.m() = (*self.length).wrapping_sub(first_length as u32);
            } else {
                *self.start.m() = (*self.start).wrapping_sub(boundary);
            }
            *self.source.m() = cons_string.second();
        } else {
            // DCHECK_GT(first_length, 0);
            // Left hand side is longer.  Recurse over right.
            if second_length > 0 {
                // DCHECK_LT(first_length, length);
                // DCHECK_LT(second_length, length);
                let second_start = first_length as u32;
                // DCHECK_EQ(second_start + second_length, length);
                let second = cons_string.second();
                // When repeatedly appending to a string, we get a cons string
                // that is unbalanced to the left, a list, essentially.  We
                // inline the common case of sequential one-byte right child.
                if second_length == 1 {
                    *(*self.sink).offset(second_start as isize).m() =
                        second.get_with_access_guard(0, self.access_guard);
                } else if is_seq_one_byte_string_heap_object(second.base) {
                    copy_chars_u8_u16_2(
                        (*self.sink).offset(second_start as isize).raw(),
                        cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(second)
                            .get_chars_with_access_guard(*self.no_gc, self.access_guard)
                            .raw(),
                        second_length as usize,
                    );
                } else {
                    String::write_to_flat_with_access_guard(
                        second,
                        (*self.sink).offset(second_start as isize),
                        0,
                        second_length as u32,
                        self.access_guard,
                    );
                }
                *self.length.m() = (*self.length).wrapping_sub(second_length as u32);
            }
            *self.source.m() = first;
        }
        *self.length == 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringWriteToFlatClosure_6<SinkCharT> {
    pub source: Ptr<Tagged<String>>,
    pub start: Ptr<u32>,
    pub _of: PhantomData<SinkCharT>,
}

impl<SinkCharT: Copy> StringWriteToFlatClosure_6<SinkCharT> {
    #[inline]
    pub unsafe fn call(&self, slice: Tagged<SlicedString>) -> bool {
        synchronization_point_test_only!(string_view::of(c"StringWriteToFlatSlicedString"));
        let offset = (*slice.arrow()).offset() as u32;
        *self.source.m() = slice.parent();
        *self.start.m() = (*self.start).wrapping_add(offset);
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringWriteToFlatClosure_7<SinkCharT> {
    pub source: Ptr<Tagged<String>>,
    pub _of: PhantomData<SinkCharT>,
}

impl<SinkCharT: Copy> StringWriteToFlatClosure_7<SinkCharT> {
    #[inline]
    pub unsafe fn call(&self, thin_string: Tagged<ThinString>) -> bool {
        synchronization_point_test_only!(string_view::of(c"StringWriteToFlatThinString"));
        self.source.assign::<InternalizedString, _>(thin_string.actual());
        false
    }
}

rt::forward!(StringWriteToFlatClosure<u8> as Call: call(&self, cons_string: Tagged<ConsString>) -> bool = Self::call);
rt::forward!(StringWriteToFlatClosure<u16> as Call: call(&self, cons_string: Tagged<ConsString>) -> bool = Self::call);

pub unsafe fn write_non_cons_to_flat2<SinkCharT: Copy>(
    mut src: Tagged<String>,
    shape: StringShape,
    mut dst: Ptr<SinkCharT>,
    mut src_index: u32,
    mut length: u32,
    aguard: Ptr<SharedStringAccessGuardIfNeeded>,
    no_gc: Ptr<DisallowGarbageCollection>,
) -> Ptr<SinkCharT>
where
    *mut SinkCharT: CopyChars<u8> + CopyChars<u16>,
{
    // DCHECK(!shape.is_cons());
    // DCHECK_LE(src_index + length, src->length());
    let mut t = rt::room::<
        Overload<
            WriteNonConsToFlat2Closure_2<SinkCharT>,
            WriteNonConsToFlat2Closure_3<SinkCharT>,
            WriteNonConsToFlat2Closure_4<SinkCharT>,
            WriteNonConsToFlat2Closure_5<SinkCharT>,
            WriteNonConsToFlat2Closure_6<SinkCharT>,
            WriteNonConsToFlat2Closure_7<SinkCharT>,
            WriteNonConsToFlat2Closure<SinkCharT>,
        >,
    >();
    shape.dispatch_to_specific_type_write_non_cons_to_flat2_closure::<SinkCharT>(src, {
        t.construct(
            WriteNonConsToFlat2Closure_2::<SinkCharT> {
                dst: dst.p(),
                no_gc,
                aguard,
                src_index: src_index.p(),
                length: length.p(),
            },
            WriteNonConsToFlat2Closure_3::<SinkCharT> {
                dst: dst.p(),
                no_gc,
                aguard,
                src_index: src_index.p(),
                length: length.p(),
            },
            WriteNonConsToFlat2Closure_4::<SinkCharT> { dst: dst.p(), src_index: src_index.p(), length: length.p() },
            WriteNonConsToFlat2Closure_5::<SinkCharT> { dst: dst.p(), src_index: src_index.p(), length: length.p() },
            WriteNonConsToFlat2Closure_6::<SinkCharT> {
                dst: dst.p(),
                src_index: src_index.p(),
                length: length.p(),
                aguard,
                no_gc,
            },
            WriteNonConsToFlat2Closure_7::<SinkCharT> {
                src: src.p(),
                dst: dst.p(),
                src_index: src_index.p(),
                length: length.p(),
                aguard,
                no_gc,
            },
            WriteNonConsToFlat2Closure::<SinkCharT> { _empty: 0, _of: PhantomData },
        );
        t.p()
    })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2Closure_2<SinkCharT> {
    pub dst: Ptr<Ptr<SinkCharT>>,
    pub no_gc: Ptr<DisallowGarbageCollection>,
    pub aguard: Ptr<SharedStringAccessGuardIfNeeded>,
    pub src_index: Ptr<u32>,
    pub length: Ptr<u32>,
}

impl<SinkCharT: Copy> WriteNonConsToFlat2Closure_2<SinkCharT> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<SeqOneByteString>) -> Ptr<SinkCharT>
    where
        *mut SinkCharT: CopyChars<u8>,
    {
        <*mut SinkCharT as CopyChars<u8>>::copy_chars(
            (*self.dst).raw(),
            s.get_chars_with_access_guard(*self.no_gc, self.aguard).offset(*self.src_index as isize).raw(),
            *self.length as usize,
        );
        (*self.dst).offset(*self.length as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2Closure_3<SinkCharT> {
    pub dst: Ptr<Ptr<SinkCharT>>,
    pub no_gc: Ptr<DisallowGarbageCollection>,
    pub aguard: Ptr<SharedStringAccessGuardIfNeeded>,
    pub src_index: Ptr<u32>,
    pub length: Ptr<u32>,
}

impl<SinkCharT: Copy> WriteNonConsToFlat2Closure_3<SinkCharT> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<SeqTwoByteString>) -> Ptr<SinkCharT>
    where
        *mut SinkCharT: CopyChars<u16>,
    {
        <*mut SinkCharT as CopyChars<u16>>::copy_chars(
            (*self.dst).raw(),
            s.get_chars_with_access_guard(*self.no_gc, self.aguard).offset(*self.src_index as isize).raw(),
            *self.length as usize,
        );
        (*self.dst).offset(*self.length as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2Closure_4<SinkCharT> {
    pub dst: Ptr<Ptr<SinkCharT>>,
    pub src_index: Ptr<u32>,
    pub length: Ptr<u32>,
}

impl<SinkCharT: Copy> WriteNonConsToFlat2Closure_4<SinkCharT> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<ExternalOneByteString>) -> Ptr<SinkCharT>
    where
        *mut SinkCharT: CopyChars<u8>,
    {
        <*mut SinkCharT as CopyChars<u8>>::copy_chars(
            (*self.dst).raw(),
            s.get_chars().offset(*self.src_index as isize).raw(),
            *self.length as usize,
        );
        (*self.dst).offset(*self.length as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2Closure_5<SinkCharT> {
    pub dst: Ptr<Ptr<SinkCharT>>,
    pub src_index: Ptr<u32>,
    pub length: Ptr<u32>,
}

impl<SinkCharT: Copy> WriteNonConsToFlat2Closure_5<SinkCharT> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<ExternalTwoByteString>) -> Ptr<SinkCharT>
    where
        *mut SinkCharT: CopyChars<u16>,
    {
        <*mut SinkCharT as CopyChars<u16>>::copy_chars(
            (*self.dst).raw(),
            s.get_chars().offset(*self.src_index as isize).raw(),
            *self.length as usize,
        );
        (*self.dst).offset(*self.length as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2Closure_6<SinkCharT> {
    pub dst: Ptr<Ptr<SinkCharT>>,
    pub src_index: Ptr<u32>,
    pub length: Ptr<u32>,
    pub aguard: Ptr<SharedStringAccessGuardIfNeeded>,
    pub no_gc: Ptr<DisallowGarbageCollection>,
}

impl<SinkCharT: Copy> WriteNonConsToFlat2Closure_6<SinkCharT> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<SlicedString>) -> Ptr<SinkCharT>
    where
        *mut SinkCharT: CopyChars<u8> + CopyChars<u16>,
    {
        let parent = s.parent();
        write_non_cons_to_flat2(
            parent,
            StringShape::new(parent),
            *self.dst,
            (*self.src_index).wrapping_add((*s.arrow()).offset() as u32),
            *self.length,
            self.aguard,
            self.no_gc,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2Closure_7<SinkCharT> {
    pub src: Ptr<Tagged<String>>,
    pub dst: Ptr<Ptr<SinkCharT>>,
    pub src_index: Ptr<u32>,
    pub length: Ptr<u32>,
    pub aguard: Ptr<SharedStringAccessGuardIfNeeded>,
    pub no_gc: Ptr<DisallowGarbageCollection>,
}

impl<SinkCharT: Copy> WriteNonConsToFlat2Closure_7<SinkCharT> {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<ThinString>) -> Ptr<SinkCharT>
    where
        *mut SinkCharT: CopyChars<u8> + CopyChars<u16>,
    {
        let actual =
            <Tagged<String>>::from_tagged(cast::<ThinString, String, _, Tagged<ThinString>>(*self.src).actual());
        write_non_cons_to_flat2(
            actual,
            StringShape::new(actual),
            *self.dst,
            *self.src_index,
            *self.length,
            self.aguard,
            self.no_gc,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2Closure<SinkCharT> {
    pub _empty: u8,
    pub _of: PhantomData<SinkCharT>,
}

impl<SinkCharT: Copy> WriteNonConsToFlat2Closure<SinkCharT> {
    #[inline]
    pub unsafe fn call(&self, p1: Tagged<ConsString>) -> Ptr<SinkCharT> { unreachable!() }
}

/// Writes {length} characters to where they end right before {end}, and returns
/// where they begin. {dst} is the start of the sink. The sink is filled from its
/// end, so what stands before the characters may change: it is written later.
#[inline(always)]
pub unsafe fn write_chars_backwards<SinkCharT: Copy>(
    dst: Ptr<SinkCharT>,
    end: Ptr<SinkCharT>,
    chars: Ptr<SinkCharT>,
    mut length: u32,
) -> Ptr<SinkCharT>
where
    *mut SinkCharT: CopyChars<SinkCharT>,
{
    let start = end.offset((length as isize).wrapping_neg());
    // Most pieces of a string are short. A whole block for each of them needs
    // neither a call nor a jump that depends on the length.
    let block_size: u32 = 16;
    let block = (16 / size_of::<SinkCharT>()) as u32;
    // Reading before the characters is fine: there is the header of the string,
    // and that of the page before the first string.
    if rt::ptr_diff(end, dst) >= block as isize {
        rt::memcpy_inline(
            end.offset((block as isize).wrapping_neg()).cast::<rt::c_void>(),
            chars.offset(length as isize).offset((block as isize).wrapping_neg()).cast::<rt::c_void>(),
            block_size as usize,
        );
        if length <= block {
            return start;
        }
        length = length.wrapping_sub(block);
        if length <= block {
            rt::memcpy_inline(start.cast::<rt::c_void>(), chars.cast::<rt::c_void>(), block_size as usize);
            return start;
        }
    }
    <*mut SinkCharT as CopyChars<SinkCharT>>::copy_chars(start.raw(), chars.raw(), length as usize);
    start
}

#[inline(always)]
pub unsafe fn write_chars_backwards_2<SinkCharT: Copy, SrcCharT: Copy>(
    dst: Ptr<SinkCharT>,
    end: Ptr<SinkCharT>,
    chars: Ptr<SrcCharT>,
    length: u32,
) -> Ptr<SinkCharT>
where
    *mut SinkCharT: CopyChars<SrcCharT>,
{
    let start = end.offset((length as isize).wrapping_neg());
    <*mut SinkCharT as CopyChars<SrcCharT>>::copy_chars(start.raw(), chars.raw(), length as usize);
    start
}

/// The same for all characters of a string that isn't a cons string.
#[inline(always)]
pub unsafe fn write_non_cons_backwards_u8(
    dst: Ptr<u8>,
    end: Ptr<u8>,
    mut src: Tagged<String>,
    mut shape: StringShape,
    aguard: Ptr<SharedStringAccessGuardIfNeeded>,
    no_gc: Ptr<DisallowGarbageCollection>,
) -> Ptr<u8> {
    // DCHECK(!shape.is_cons());
    let length = src.length();
    let mut offset: u32 = 0;
    if !shape.is_sequential_one_byte() {
        if shape.is_sequential_two_byte() {
            return write_chars_backwards_2(
                dst,
                end,
                cast::<SeqTwoByteString, String, _, Tagged<SeqTwoByteString>>(src)
                    .get_chars_with_access_guard(*no_gc, aguard),
                length,
            );
        }
        if shape.is_sliced() {
            offset = (*cast::<SlicedString, String, _, Tagged<SlicedString>>(src).arrow()).offset() as u32;
            src = cast::<SlicedString, String, _, Tagged<SlicedString>>(src).parent();
            shape = StringShape::new(src);
        }
        if shape.is_thin() {
            src.assign::<InternalizedString, _>(cast::<ThinString, String, _, Tagged<ThinString>>(src).actual());
            shape = StringShape::new(src);
        }
        if !shape.is_sequential_one_byte() {
            let start = end.offset((length as isize).wrapping_neg());
            write_non_cons_to_flat2(src, shape, start, offset, length, aguard, no_gc);
            return start;
        }
    }
    write_chars_backwards(
        dst,
        end,
        cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(src)
            .get_chars_with_access_guard(*no_gc, aguard)
            .offset(offset as isize),
        length,
    )
}

#[inline(always)]
pub unsafe fn write_non_cons_backwards_u16(
    dst: Ptr<u16>,
    end: Ptr<u16>,
    mut src: Tagged<String>,
    mut shape: StringShape,
    aguard: Ptr<SharedStringAccessGuardIfNeeded>,
    no_gc: Ptr<DisallowGarbageCollection>,
) -> Ptr<u16> {
    // DCHECK(!shape.is_cons());
    let length = src.length();
    let mut offset: u32 = 0;
    if !shape.is_sequential_one_byte() {
        if shape.is_sequential_two_byte() {
            return write_chars_backwards(
                dst,
                end,
                cast::<SeqTwoByteString, String, _, Tagged<SeqTwoByteString>>(src)
                    .get_chars_with_access_guard(*no_gc, aguard),
                length,
            );
        }
        if shape.is_sliced() {
            offset = (*cast::<SlicedString, String, _, Tagged<SlicedString>>(src).arrow()).offset() as u32;
            src = cast::<SlicedString, String, _, Tagged<SlicedString>>(src).parent();
            shape = StringShape::new(src);
        }
        if shape.is_thin() {
            src.assign::<InternalizedString, _>(cast::<ThinString, String, _, Tagged<ThinString>>(src).actual());
            shape = StringShape::new(src);
        }
        if !shape.is_sequential_one_byte() {
            let start = end.offset((length as isize).wrapping_neg());
            write_non_cons_to_flat2(src, shape, start, offset, length, aguard, no_gc);
            return start;
        }
    }
    write_chars_backwards_2(
        dst,
        end,
        cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(src)
            .get_chars_with_access_guard(*no_gc, aguard)
            .offset(offset as isize),
        length,
    )
}

rt::forward!(Ptr<u8> as WriteNonConsBackwards: write_non_cons_backwards(dst: Self, end: Self, src: Tagged<String>, shape: StringShape, aguard: Ptr<SharedStringAccessGuardIfNeeded>, no_gc: Ptr<DisallowGarbageCollection>) -> Self = write_non_cons_backwards_u8);
rt::forward!(Ptr<u16> as WriteNonConsBackwards: write_non_cons_backwards(dst: Self, end: Self, src: Tagged<String>, shape: StringShape, aguard: Ptr<SharedStringAccessGuardIfNeeded>, no_gc: Ptr<DisallowGarbageCollection>) -> Self = write_non_cons_backwards_u16);

pub trait WriteNonConsBackwards: Sized {
    unsafe fn write_non_cons_backwards(
        dst: Self,
        end: Self,
        src: Tagged<String>,
        shape: StringShape,
        aguard: Ptr<SharedStringAccessGuardIfNeeded>,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> Self;
}

impl String {
    pub unsafe fn write_utf8(
        isolate: Ptr<Isolate>,
        mut string: DirectHandle<Self>,
        buffer: Ptr<i8>,
        capacity: usize,
        flags: Flags<Utf8EncodingFlag, i32>,
        processed_characters_return: Ptr<usize>,
    ) -> usize {
        // DCHECK_IMPLIES(flags & Utf8EncodingFlag::NullTerminate, capacity > 0);
        rt::dcheck!(!(capacity > 0) || !buffer.is_null());
        string = Self::flatten_isolate_string_direct_handle(isolate, string, AllocationType::Young);
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(FlatContent, mut content = string.get_flat_content(no_gc.p()));
        rt::dcheck!(content.is_flat());
        let encoding_result: EncodingResult = if content.is_one_byte() {
            Utf8::encode_vector_u8(
                content.to_one_byte_vector(),
                buffer,
                capacity,
                bitand_4(flags, Utf8EncodingFlag::NullTerminate).to_mask_type() != 0,
                bitand_4(flags, Utf8EncodingFlag::ReplaceInvalid).to_mask_type() != 0,
            )
        } else {
            Utf8::encode_vector_u16(
                content.to_uc16_vector(),
                buffer,
                capacity,
                bitand_4(flags, Utf8EncodingFlag::NullTerminate).to_mask_type() != 0,
                bitand_4(flags, Utf8EncodingFlag::ReplaceInvalid).to_mask_type() != 0,
            )
        };
        if !processed_characters_return.is_null() {
            *processed_characters_return.m() = encoding_result.characters_processed;
        }
        encoding_result.bytes_written
    }

    /// LINT.IfChange(StringDoesNotContainEscapeCharacters)
    pub unsafe fn does_not_contain_escape_characters(string: Tagged<Self>) -> bool {
        // This method is not optimized. It is only meant to be used in verification
        // code.
        let mut requires_escape = false;
        rt::object!(stream = StringCharacterStream::construct(string, 0));
        while stream.has_more() && !requires_escape {
            let c = stream.get_next();
            requires_escape = c < 0x20 || c == 0x22 || c == 0x5c || (c >= 0xD800 && c <= 0xDFFF);
        }
        !requires_escape
    }
}

// LINT.ThenChange(/src/json/json-stringifier.cc:StringDoesNotContainEscapeCharacters)

pub unsafe fn calculate_line_ends_impl_u8(
    line_ends: Ptr<SmallVector<i32, 32>>,
    src: Vector<u8>,
    include_ending_line: bool,
) {
    let src_len = src.length();
    if src_len > 0 {
        // Scan for line terminators in chunks of 16 bytes using Highway.
        let data = src.begin();
        let tag = rt::room!(Simd<u8, 16>);
        let stride: i32 = 16;
        let v_lf = set_u8(tag, b'\n');
        let v_cr = set_u8(tag, 13);
        let mut i: i32 = 0;
        // Each load is in-bounds, and so is the character after it, which \r\n
        // needs.
        while i < src_len - stride {
            let chunk = load_u(tag, data.offset(i as isize));
            let maybe_line_end = or_mask128(eq(chunk, v_lf), eq(chunk, v_cr));
            let mut mask = bits_from_mask_u8(tag, maybe_line_end);
            while mask != 0 {
                let pos = i.wrapping_add(count_trailing_zeros_non_zero_usize(mask) as i32);
                if is_line_terminator_sequence_u8(
                    *data.offset(pos as isize),
                    *data.offset(pos.wrapping_add(1) as isize),
                ) {
                    line_ends.push_back(pos);
                }
                mask &= mask.wrapping_sub(1);
            }
            i += stride;
        }
        while i < src_len {
            let next: u8 = if i + 1 < src_len { *data.offset((i + 1) as isize) } else { 0 };
            if is_line_terminator_sequence_u8(*data.offset(i as isize), next) {
                line_ends.push_back(i);
            }
            i += 1;
        }
    }
    if include_ending_line {
        // Include one character beyond the end of script. The rewriter uses that
        // position for the implicit return statement.
        line_ends.push_back(src_len);
    }
}

pub unsafe fn calculate_line_ends_impl_u16(
    line_ends: Ptr<SmallVector<i32, 32>>,
    src: Vector<u16>,
    include_ending_line: bool,
) {
    let src_len = src.length();
    if src_len > 0 {
        // Scan for line terminators in chunks of 16 bytes using Highway.
        let data = src.begin();
        let tag = rt::room!(Simd<u16, 8>);
        let stride: i32 = 8;
        let v_lf = set_u16(tag, b'\n' as u16);
        let v_cr = set_u16(tag, 13);
        let mut i: i32 = 0;
        // Each load is in-bounds, and so is the character after it, which \r\n
        // needs.
        while i < src_len - stride {
            let chunk = load_u(tag, data.offset(i as isize));
            let mut maybe_line_end = or_mask128(eq(chunk, v_lf), eq(chunk, v_cr));
            // U+2028 and U+2029, which cannot occur in one-byte strings.
            maybe_line_end =
                or_mask128(maybe_line_end, eq(or::<_, _, u16>(chunk, set_u16(tag, 1)), set_u16(tag, 0x2029)));
            let mut mask = bits_from_mask_u16(tag, maybe_line_end);
            while mask != 0 {
                let pos = i.wrapping_add(count_trailing_zeros_non_zero_usize(mask) as i32);
                if is_line_terminator_sequence_u16(
                    *data.offset(pos as isize),
                    *data.offset(pos.wrapping_add(1) as isize),
                ) {
                    line_ends.push_back(pos);
                }
                mask &= mask.wrapping_sub(1);
            }
            i += stride;
        }
        while i < src_len {
            let next: u16 = if i + 1 < src_len { *data.offset((i + 1) as isize) } else { 0 };
            if is_line_terminator_sequence_u16(*data.offset(i as isize), next) {
                line_ends.push_back(i);
            }
            i += 1;
        }
    }
    if include_ending_line {
        // Include one character beyond the end of script. The rewriter uses that
        // position for the implicit return statement.
        line_ends.push_back(src_len);
    }
}

impl String {
    pub unsafe fn calculate_line_ends_vector_isolate(
        ret: Ptr<SmallVector<i32, 32>>,
        isolate: Ptr<Isolate>,
        mut src: DirectHandle<Self>,
        include_ending_line: bool,
    ) {
        src = Self::flatten_isolate_string_direct_handle(isolate, src, AllocationType::Young);
        let no_gc = DisallowGarbageCollection::new();
        // DCHECK(src->is_flat());
        Self::calculate_line_ends_vector_string(ret, src.deref(), include_ending_line, no_gc.p());
    }

    pub unsafe fn calculate_line_ends_vector_local_isolate(
        ret: Ptr<SmallVector<i32, 32>>,
        isolate: Ptr<LocalIsolate>,
        mut src: DirectHandle<Self>,
        include_ending_line: bool,
    ) {
        src = Self::flatten(isolate, src);
        let no_gc = DisallowGarbageCollection::new();
        // DCHECK(src->is_flat());
        Self::calculate_line_ends_vector_string(ret, src.deref(), include_ending_line, no_gc.p());
    }

    /// Like the above, but guaranteed to not allocate on the V8 heap. Instead of
    /// flattening a non-flat string, its contents are copied into a temporary
    /// off-heap buffer.
    pub unsafe fn calculate_line_ends_vector_string(
        ret: Ptr<SmallVector<i32, 32>>,
        src: Tagged<Self>,
        include_ending_line: bool,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) {
        let length = src.length();
        // Rough estimate of line count based on a roughly estimated average
        // length of packed code. Most scripts have < 32 lines.
        let line_count_estimate = ((length >> 6) + 16) as i32;
        ret.construct();
        let _line_ends = rt::guard(ret);
        ret.reserve(line_count_estimate as usize);
        // Dispatch on type of strings.
        if src.is_flat() {
            rt::local!(FlatContent, mut content = src.get_flat_content(no_gc));
            rt::dcheck!(content.is_flat());
            if content.is_one_byte() {
                calculate_line_ends_impl_u8(ret, content.to_one_byte_vector(), include_ending_line);
            } else {
                calculate_line_ends_impl_u16(ret, content.to_uc16_vector(), include_ending_line);
            }
        } else if src.is_one_byte_representation() {
            // Copy the non-flat string into an off-heap buffer to avoid allocating on
            // the V8 heap.
            rt::object!(mut buffer = UniqueArray::<u8>::new_for_overwrite(length as usize));
            Self::write_to_flat(src, buffer.begin(), 0, length);
            calculate_line_ends_impl_u8(ret, Vector::with_data(buffer.begin(), length as usize), include_ending_line);
        } else {
            rt::object!(mut buffer = UniqueArray::<u16>::new_for_overwrite(length as usize));
            Self::write_to_flat(src, buffer.begin(), 0, length);
            calculate_line_ends_impl_u16(ret, Vector::with_data(buffer.begin(), length as usize), include_ending_line);
        }
        core::mem::forget(_line_ends);
    }

    pub unsafe fn calculate_line_ends_isolate(
        isolate: Ptr<Isolate>,
        src: DirectHandle<Self>,
        include_ending_line: bool,
    ) -> Handle_2<FixedArray> {
        rt::object!(SmallVector<i32, 32>, line_ends = Self::calculate_line_ends_vector_isolate(isolate, src, include_ending_line));
        let line_count = line_ends.size() as i32;
        let array = isolate.factory().new_fixed_array(line_count as u32, AllocationType::Old, AllocationHint::new());
        let raw_array = array.deref();
        for i in 0..line_count {
            raw_array.set(i as u32, Smi::from_int(*line_ends.index_mut(i as usize)));
        }
        array
    }

    pub unsafe fn calculate_line_ends_local_isolate(
        isolate: Ptr<LocalIsolate>,
        src: DirectHandle<Self>,
        include_ending_line: bool,
    ) -> Handle_2<FixedArray> {
        rt::object!(SmallVector<i32, 32>, line_ends = Self::calculate_line_ends_vector_local_isolate(isolate, src, include_ending_line));
        let line_count = line_ends.size() as i32;
        let array = isolate.factory().new_fixed_array(line_count as u32, AllocationType::Old, AllocationHint::new());
        let raw_array = array.deref();
        for i in 0..line_count {
            raw_array.set(i as u32, Smi::from_int(*line_ends.index_mut(i as usize)));
        }
        array
    }
}

rt::forward!(String as CalculateLineEnds<Isolate>: calculate_line_ends(isolate: Ptr<Isolate>, src: DirectHandle<String>, include_ending_line: bool) -> Handle_2<FixedArray> = Self::calculate_line_ends_isolate);
rt::forward!(String as CalculateLineEnds<LocalIsolate>: calculate_line_ends(isolate: Ptr<LocalIsolate>, src: DirectHandle<String>, include_ending_line: bool) -> Handle_2<FixedArray> = Self::calculate_line_ends_local_isolate);

impl String {
    pub unsafe fn slow_equals(&self, other: Tagged<Self>) -> bool {
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(this));
        rt::dcheck!(!SharedStringAccessGuardIfNeeded::is_needed_string_bool(other, true));
        rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
        self.slow_equals_with_access_guard(other, t)
    }

    pub unsafe fn slow_equals_with_access_guard(
        &self,
        other: Tagged<Self>,
        access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    ) -> bool {
        // Fast check: negative check with lengths.
        let len = self.length();
        if len != other.length() {
            return false;
        }
        if len == 0 {
            return true;
        }
        // Fast check: if at least one ThinString is involved, dereference it/them
        // and restart.
        if is_heap_object::<ThinString, CastTraitsThinString>(self.base.base.base.p())
            || is_2::<ThinString, _, _, CastTraitsThinString, _>(other)
        {
            if is_2::<ThinString, _, _, CastTraitsThinString, _>(other) {
                other.assign::<InternalizedString, _>(cast::<ThinString, Self, _, Tagged<ThinString>>(other).actual());
            }
            if is_heap_object::<ThinString, CastTraitsThinString>(self.base.base.base.p()) {
                return cast_ptr::<ThinString, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug())
                    .actual()
                    .equals(other);
            } else {
                return self.equals(other);
            }
        }
        // Fast check: if hash code is computed for both strings
        // a fast negative check can be performed.
        let mut this_hash: u32 = 0;
        let mut other_hash: u32 = 0;
        if self.try_get_hash(this_hash.p()) && other.try_get_hash(other_hash.p()) {
            if this_hash != other_hash {
                return false;
            }
        }
        self.slow_equals_non_thin_same_length_with_access_guard(len, other, access_guard)
    }

    pub unsafe fn slow_equals_non_thin_same_length(&self, len: u32, other: Tagged<Self>) -> bool {
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(this));
        rt::dcheck!(!SharedStringAccessGuardIfNeeded::is_needed_string_bool(other, true));
        rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
        self.slow_equals_non_thin_same_length_with_access_guard(len, other, t)
    }

    pub unsafe fn slow_equals_non_thin_same_length_with_access_guard(
        &self,
        len: u32,
        other: Tagged<Self>,
        access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    ) -> bool {
        let no_gc = DisallowGarbageCollection::new();
        rt::dcheck!(0 != len);
        rt::dcheck!(len == self.length());
        // DCHECK_EQ(len, other->length());
        // We know the strings are both non-empty. Compare the first chars
        // before we try to flatten the strings.
        if self.get_with_access_guard(0, access_guard) != other.get_with_access_guard(0, access_guard) {
            return false;
        }
        if is_heap_object::<SeqOneByteString, CastTraitsSeqOneByteString>(self.base.base.base.p())
            && is_2::<SeqOneByteString, _, _, CastTraitsSeqOneByteString, _>(other)
        {
            let str1 = cast_ptr::<SeqOneByteString, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug())
                .get_chars_with_access_guard(no_gc, access_guard);
            let str2 = cast::<SeqOneByteString, Self, _, Tagged<SeqOneByteString>>(other)
                .get_chars_with_access_guard(no_gc, access_guard);
            return compare_chars_equal(str1, str2, len as usize);
        }
        rt::local!(comparator = StringComparator::construct());
        comparator.equals_string(Tagged::from_ptr(self.p()), other, access_guard)
    }

    pub unsafe fn slow_equals_isolate(
        isolate: Ptr<Isolate>,
        mut one: DirectHandle<Self>,
        mut two: DirectHandle<Self>,
    ) -> bool {
        // Fast check: negative check with lengths.
        let one_length = one.length();
        if one_length != two.length() {
            return false;
        }
        if one_length == 0 {
            return true;
        }
        // Fast check: if at least one ThinString is involved, dereference it/them
        // and restart.
        if is_thin_string_heap_object(one.deref().base) || is_thin_string_heap_object(two.deref().base) {
            if is_thin_string_heap_object(one.deref().base) {
                one = <DirectHandle<Self>>::from_direct_handle_internalized_string(direct_handle_tagged(
                    cast::<ThinString, Self, _, Tagged<ThinString>>(one.deref()).actual(),
                    isolate,
                ));
            }
            if is_thin_string_heap_object(two.deref().base) {
                two = <DirectHandle<Self>>::from_direct_handle_internalized_string(direct_handle_tagged(
                    cast::<ThinString, Self, _, Tagged<ThinString>>(two.deref()).actual(),
                    isolate,
                ));
            }
            return Self::equals_isolate(isolate, one, two);
        }
        // Fast check: if hash code is computed for both strings
        // a fast negative check can be performed.
        let mut one_hash: u32 = 0;
        let mut two_hash: u32 = 0;
        if one.try_get_hash(one_hash.p()) && two.try_get_hash(two_hash.p()) {
            if one_hash != two_hash {
                return false;
            }
        }
        one = Self::flatten_isolate_string_direct_handle(isolate, one, AllocationType::Young);
        two = Self::flatten_isolate_string_direct_handle(isolate, two, AllocationType::Young);
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(FlatContent, mut flat1 = one.get_flat_content(no_gc.p()));
        rt::local!(FlatContent, mut flat2 = two.get_flat_content(no_gc.p()));
        if flat1.is_one_byte() && flat2.is_one_byte() {
            return compare_chars_equal(
                flat1.to_one_byte_vector().begin(),
                flat2.to_one_byte_vector().begin(),
                one_length as usize,
            );
        } else if flat1.is_two_byte() && flat2.is_two_byte() {
            return compare_chars_equal(
                flat1.to_uc16_vector().begin(),
                flat2.to_uc16_vector().begin(),
                one_length as usize,
            );
        } else if flat1.is_one_byte() && flat2.is_two_byte() {
            return compare_chars_equal(
                flat1.to_one_byte_vector().begin(),
                flat2.to_uc16_vector().begin(),
                one_length as usize,
            );
        } else if flat1.is_two_byte() && flat2.is_one_byte() {
            return compare_chars_equal(
                flat1.to_uc16_vector().begin(),
                flat2.to_one_byte_vector().begin(),
                one_length as usize,
            );
        }
        unreachable!()
    }

    /// String relational comparison, implemented according to ES6 section 7.2.11
    /// Abstract Relational Comparison (step 5): The comparison of Strings uses a
    /// simple lexicographic ordering on sequences of code unit values. There is no
    /// attempt to use the more complex, semantically oriented definitions of
    /// character or string equality and collating order defined in the Unicode
    /// specification. Therefore String values that are canonically equal according
    /// to the Unicode standard could test as unequal. In effect this algorithm
    /// assumes that both Strings are already in normalized form. Also, note that
    /// for strings containing supplementary characters, lexicographic ordering on
    /// sequences of UTF-16 code unit values differs from that on sequences of code
    /// point values.
    pub unsafe fn compare(
        isolate: Ptr<Isolate>,
        mut x: DirectHandle<Self>,
        mut y: DirectHandle<Self>,
    ) -> ComparisonResult {
        // A few fast case tests before we flatten.
        if x.is_identical_to_direct_handle(y) {
            return ComparisonResult::Equal;
        } else if y.length() == 0 {
            return if x.length() == 0 { ComparisonResult::Equal } else { ComparisonResult::GreaterThan };
        } else if x.length() == 0 {
            return ComparisonResult::LessThan;
        }
        let d = x.get(0) as i32 - y.get(0) as i32;
        if d < 0 {
            return ComparisonResult::LessThan;
        } else if d > 0 {
            return ComparisonResult::GreaterThan;
        }
        // Slow case.
        x = Self::flatten_isolate_string_direct_handle(isolate, x, AllocationType::Young);
        y = Self::flatten_isolate_string_direct_handle(isolate, y, AllocationType::Young);
        let no_gc = DisallowGarbageCollection::new();
        let mut result = ComparisonResult::Equal;
        let mut prefix_length = x.length();
        if y.length() < prefix_length {
            prefix_length = y.length();
            result = ComparisonResult::GreaterThan;
        } else if y.length() > prefix_length {
            result = ComparisonResult::LessThan;
        }
        rt::local!(FlatContent, mut x_content = x.get_flat_content(no_gc.p()));
        rt::local!(FlatContent, mut y_content = y.get_flat_content(no_gc.p()));
        let r: i32 = if x_content.is_one_byte() {
            let x_chars = x_content.to_one_byte_vector();
            if y_content.is_one_byte() {
                let y_chars = y_content.to_one_byte_vector();
                compare_chars(x_chars.begin(), y_chars.begin(), prefix_length as usize)
            } else {
                let y_chars = y_content.to_uc16_vector();
                compare_chars(x_chars.begin(), y_chars.begin(), prefix_length as usize)
            }
        } else {
            let x_chars = x_content.to_uc16_vector();
            if y_content.is_one_byte() {
                let y_chars = y_content.to_one_byte_vector();
                compare_chars(x_chars.begin(), y_chars.begin(), prefix_length as usize)
            } else {
                let y_chars = y_content.to_uc16_vector();
                compare_chars(x_chars.begin(), y_chars.begin(), prefix_length as usize)
            }
        };
        if r < 0 {
            result = ComparisonResult::LessThan;
        } else if r > 0 {
            result = ComparisonResult::GreaterThan;
        }
        result
    }
}

pub unsafe fn to_valid_index(str_: Tagged<String>, number: TaggedObject) -> u32 {
    let index = positive_number_to_uint32(number);
    let length = str_.length();
    if index > length {
        return length;
    }
    index
}

impl String {
    /// Perform ES6 21.1.3.8, including checking arguments.
    pub unsafe fn index_of(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<Object, Handle<Object>>,
        search: DirectHandle<Object, Handle<Object>>,
        mut position: DirectHandle<Object, Handle<Object>>,
    ) -> TaggedObject {
        if is_null_or_undefined(receiver.deref_object()) {
            throw_new_error_return_failure!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::CalledOnNullOrUndefined,
                    isolate
                        .factory()
                        .new_string_from_ascii_checked(c"String.prototype.indexOf".p(), AllocationType::Young)
                )
            );
        }
        let mut receiver_string = <DirectHandle<Self>>::new();
        assign_return_failure_on_exception!(
            isolate,
            receiver_string.p(),
            Object::to_string_object_direct_handle(isolate, receiver)
        );
        let mut search_string = <DirectHandle<Self>>::new();
        assign_return_failure_on_exception!(
            isolate,
            search_string.p(),
            Object::to_string_object_direct_handle(isolate, search)
        );
        assign_return_failure_on_exception_3!(
            isolate,
            position.p(),
            Object::to_integer_direct_handle(isolate, position)
        );
        let index = to_valid_index(receiver_string.deref(), position.deref_object());
        TaggedObject::from_tagged_impl(
            Smi::from_int(Self::index_of_string(isolate, receiver_string, search_string, index)).base,
        )
    }
}

pub unsafe fn search_string<T: Copy>(
    isolate: Ptr<Isolate>,
    receiver_content: Ptr<FlatContent>,
    pat_vector: Vector<T>,
    start_index: i32,
) -> i32
where
    StringSearch<T, u8>: regexp::New<T>,
    StringSearch<T, u16>: regexp::New<T>,
{
    if receiver_content.is_one_byte() {
        return string_search::search_string(isolate, receiver_content.to_one_byte_vector(), pat_vector, start_index);
    }
    string_search::search_string(isolate, receiver_content.to_uc16_vector(), pat_vector, start_index)
}

impl String {
    /// Perform string match of pattern on subject, starting at start index.
    /// Caller must ensure that 0 <= start_index <= sub->length(), as this does not
    /// check any arguments.
    pub unsafe fn index_of_string(
        isolate: Ptr<Isolate>,
        mut receiver: DirectHandle<Self>,
        mut search: DirectHandle<Self>,
        start_index: u32,
    ) -> i32 {
        // DCHECK_LE(start_index, receiver->length());
        let search_length = search.length();
        if search_length == 0 {
            return start_index as i32;
        }
        let receiver_length = receiver.length();
        if start_index.wrapping_add(search_length) > receiver_length {
            return -1;
        }
        receiver = Self::flatten_isolate_string_direct_handle(isolate, receiver, AllocationType::Young);
        search = Self::flatten_isolate_string_direct_handle(isolate, search, AllocationType::Young);
        let no_gc = DisallowGarbageCollection::new(); // ensure vectors stay valid
        // Extract flattened substrings of cons strings before getting encoding.
        rt::local!(FlatContent, mut receiver_content = receiver.get_flat_content(no_gc.p()));
        rt::local!(FlatContent, mut search_content = search.get_flat_content(no_gc.p()));
        // dispatch on type of strings
        if search_content.is_one_byte() {
            let pat_vector = search_content.to_one_byte_vector();
            return search_string(isolate, Ptr::to(&mut { receiver_content }), pat_vector, start_index as i32);
        }
        let pat_vector = search_content.to_uc16_vector();
        search_string(isolate, Ptr::to(&mut { receiver_content }), pat_vector, start_index as i32)
    }

    /// https://tc39.es/ecma262/#sec-getsubstitution
    /// get_substitution(matched, str, position, captures, replacement)
    /// Expand the $-expressions in the string and return a new string with
    /// the result.
    /// A {start_index} can be passed to specify where to start scanning the
    /// replacement string.
    pub unsafe fn get_substitution(
        isolate: Ptr<Isolate>,
        match_: Ptr<StringMatch>,
        mut replacement: DirectHandle<Self>,
        start_index: u32,
    ) -> MaybeDirectHandle<Self> {
        let factory = isolate.factory();
        let replacement_length = replacement.length() as i32;
        let captures_length = match_.capture_count();
        replacement = Self::flatten_isolate_string_direct_handle(isolate, replacement, AllocationType::Young);
        let dollar_string =
            <DirectHandle<Self>>::from_handle(factory.lookup_single_character_string_from_code(b'$' as u16));
        let mut next_dollar_ix = Self::index_of_string(isolate, replacement, dollar_string, start_index);
        if next_dollar_ix < 0 {
            return MaybeDirectHandle::from_direct_handle(replacement);
        }
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        if next_dollar_ix > 0 {
            builder.append_string_string(factory.new_sub_string_direct_handle(replacement, 0, next_dollar_ix as u32));
        }
        loop {
            let peek_ix = next_dollar_ix.wrapping_add(1);
            if peek_ix >= replacement_length {
                builder.append_character(b'$');
                return builder.finish(ShouldThrow::ThrowOnError);
            }
            let mut continue_from_ix: i32 = -1;
            let peek = replacement.get(peek_ix as u32);
            match peek {
                // $$
                36 /* '$' */ => {
                    builder.append_character(b'$');
                    continue_from_ix = peek_ix + 1;
                }
                // $& - match
                38 /* '&' */ => {
                    builder.append_string_string(match_.get_match());
                    continue_from_ix = peek_ix + 1;
                }
                // $` - prefix
                96 /* '`' */ => {
                    builder.append_string_string(match_.get_prefix());
                    continue_from_ix = peek_ix + 1;
                }
                // $' - suffix
                39 /* '\'' */ => {
                    builder.append_string_string(match_.get_suffix());
                    continue_from_ix = peek_ix + 1;
                }
                48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ => 'switch: {
                    // Valid indices are $1 .. $9, $01 .. $09 and $10 .. $99
                    let mut scaled_index = peek as i32 - b'0' as i32;
                    let mut advance: i32 = 1;
                    if peek_ix + 1 < replacement_length {
                        let next_peek = replacement.get((peek_ix + 1) as u32);
                        if next_peek >= b'0' as u16 && next_peek <= b'9' as u16 {
                            let new_scaled_index = scaled_index.wrapping_mul(10).wrapping_add(next_peek as i32 - b'0' as i32);
                            if new_scaled_index < captures_length {
                                scaled_index = new_scaled_index;
                                advance = 2;
                            }
                        }
                    }
                    if scaled_index == 0 || scaled_index >= captures_length {
                        builder.append_character(b'$');
                        continue_from_ix = peek_ix;
                        break 'switch;
                    }
                    let mut capture_exists = false;
                    let mut capture = <DirectHandle<Self>>::new();
                    assign_return_on_exception!(capture.p(), match_.get_capture(scaled_index, capture_exists.p()));
                    if capture_exists {
                        builder.append_string_string(capture);
                    }
                    continue_from_ix = peek_ix.wrapping_add(advance);
                }
                60 /* '<' */ => 'switch: {
                    // $<name> - named capture
                    if !match_.has_named_captures() {
                        builder.append_character(b'$');
                        continue_from_ix = peek_ix;
                        break 'switch;
                    }
                    let bracket_string = <DirectHandle<Self>>::from_handle(factory.lookup_single_character_string_from_code(b'>' as u16));
                    let closing_bracket_ix = Self::index_of_string(isolate, replacement, bracket_string, (peek_ix + 1) as u32);
                    if closing_bracket_ix == -1 {
                        // No closing bracket was found, treat '$<' as a string literal.
                        builder.append_character(b'$');
                        continue_from_ix = peek_ix;
                        break 'switch;
                    }
                    let capture_name = factory.new_sub_string_direct_handle(replacement, (peek_ix + 1) as u32, closing_bracket_ix as u32);
                    let mut capture = <DirectHandle<Self>>::new();
                    let mut capture_state = CaptureState::UNMATCHED;
                    assign_return_on_exception!(capture.p(), match_.get_named_capture(capture_name, capture_state.p()));
                    if matches!(capture_state, CaptureState::MATCHED) {
                        builder.append_string_string(capture);
                    }
                    continue_from_ix = closing_bracket_ix.wrapping_add(1);
                }
                _ => {
                    builder.append_character(b'$');
                    continue_from_ix = peek_ix;
                }
            }
            // Go the next $ in the replacement.
            // TODO(jgruber): Single-char lookups could be much more efficient.
            rt::dcheck!(continue_from_ix != -1);
            next_dollar_ix = Self::index_of_string(isolate, replacement, dollar_string, continue_from_ix as u32);
            // Return if there are no more $ characters in the replacement. If we
            // haven't reached the end, we need to append the suffix.
            if next_dollar_ix < 0 {
                if continue_from_ix < replacement_length {
                    builder.append_string_string(factory.new_sub_string_direct_handle(
                        replacement,
                        continue_from_ix as u32,
                        replacement_length as u32,
                    ));
                }
                return builder.finish(ShouldThrow::ThrowOnError);
            }
            // Append substring between the previous and the next $ character.
            if next_dollar_ix > continue_from_ix {
                builder.append_string_string(factory.new_sub_string_direct_handle(
                    replacement,
                    continue_from_ix as u32,
                    next_dollar_ix as u32,
                ));
            }
        }
    }
}

pub unsafe fn string_match_backwards_u8_u8(subject: Vector<u8>, pattern: Vector<u8>, idx: i32) -> i32 {
    let pattern_length = pattern.length();
    // DCHECK_GE(pattern_length, 1);
    // DCHECK(idx + pattern_length <= subject.length());
    if size_of::<u8>() == 1 && size_of::<u8>() > 1 {
        for i in 0..pattern_length {
            let c = *pattern.index(i as usize) as u16;
            if c as i32 > String::MAX_ONE_BYTE_CHAR_CODE {
                return -1;
            }
        }
    }
    let pattern_first_char = *pattern.index(0);
    let mut i = idx;
    while i >= 0 {
        'next: {
            if *subject.index(i as usize) != pattern_first_char {
                break 'next;
            }
            let mut j: i32 = 1;
            while j < pattern_length {
                if *pattern.index(j as usize) != *subject.index(i.wrapping_add(j) as usize) {
                    break;
                }
                j += 1;
            }
            if j == pattern_length {
                return i;
            }
        }
        i -= 1;
    }
    -1
}

pub unsafe fn string_match_backwards_u8_u16(subject: Vector<u8>, pattern: Vector<u16>, idx: i32) -> i32 {
    let pattern_length = pattern.length();
    // DCHECK_GE(pattern_length, 1);
    // DCHECK(idx + pattern_length <= subject.length());
    if size_of::<u8>() == 1 && size_of::<u16>() > 1 {
        for i in 0..pattern_length {
            let c = *pattern.index(i as usize);
            if c as i32 > String::MAX_ONE_BYTE_CHAR_CODE {
                return -1;
            }
        }
    }
    let pattern_first_char = *pattern.index(0);
    let mut i = idx;
    while i >= 0 {
        'next: {
            if *subject.index(i as usize) as i32 != pattern_first_char as i32 {
                break 'next;
            }
            let mut j: i32 = 1;
            while j < pattern_length {
                if *pattern.index(j as usize) as i32 != *subject.index(i.wrapping_add(j) as usize) as i32 {
                    break;
                }
                j += 1;
            }
            if j == pattern_length {
                return i;
            }
        }
        i -= 1;
    }
    -1
}

pub unsafe fn string_match_backwards_u16_u8(subject: Vector<u16>, pattern: Vector<u8>, idx: i32) -> i32 {
    let pattern_length = pattern.length();
    // DCHECK_GE(pattern_length, 1);
    // DCHECK(idx + pattern_length <= subject.length());
    if size_of::<u16>() == 1 && size_of::<u8>() > 1 {
        for i in 0..pattern_length {
            let c = *pattern.index(i as usize) as u16;
            if c as i32 > String::MAX_ONE_BYTE_CHAR_CODE {
                return -1;
            }
        }
    }
    let pattern_first_char = *pattern.index(0);
    let mut i = idx;
    while i >= 0 {
        'next: {
            if *subject.index(i as usize) as i32 != pattern_first_char as i32 {
                break 'next;
            }
            let mut j: i32 = 1;
            while j < pattern_length {
                if *pattern.index(j as usize) as i32 != *subject.index(i.wrapping_add(j) as usize) as i32 {
                    break;
                }
                j += 1;
            }
            if j == pattern_length {
                return i;
            }
        }
        i -= 1;
    }
    -1
}

pub unsafe fn string_match_backwards_u16_u16(subject: Vector<u16>, pattern: Vector<u16>, idx: i32) -> i32 {
    let pattern_length = pattern.length();
    // DCHECK_GE(pattern_length, 1);
    // DCHECK(idx + pattern_length <= subject.length());
    if size_of::<u16>() == 1 && size_of::<u16>() > 1 {
        for i in 0..pattern_length {
            let c = *pattern.index(i as usize);
            if c as i32 > String::MAX_ONE_BYTE_CHAR_CODE {
                return -1;
            }
        }
    }
    let pattern_first_char = *pattern.index(0);
    let mut i = idx;
    while i >= 0 {
        'next: {
            if *subject.index(i as usize) != pattern_first_char {
                break 'next;
            }
            let mut j: i32 = 1;
            while j < pattern_length {
                if *pattern.index(j as usize) != *subject.index(i.wrapping_add(j) as usize) {
                    break;
                }
                j += 1;
            }
            if j == pattern_length {
                return i;
            }
        }
        i -= 1;
    }
    -1
}

impl String {
    pub unsafe fn last_index_of(
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<Object, Handle<Object>>,
        search: DirectHandle<Object, Handle<Object>>,
        mut position: DirectHandle<Object, Handle<Object>>,
    ) -> TaggedObject {
        if is_null_or_undefined(receiver.deref_object()) {
            throw_new_error_return_failure!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::CalledOnNullOrUndefined,
                    isolate
                        .factory()
                        .new_string_from_ascii_checked(c"String.prototype.lastIndexOf".p(), AllocationType::Young)
                )
            );
        }
        let mut receiver_string = <DirectHandle<Self>>::new();
        assign_return_failure_on_exception!(
            isolate,
            receiver_string.p(),
            Object::to_string_object_direct_handle(isolate, receiver)
        );
        let mut search_string = <DirectHandle<Self>>::new();
        assign_return_failure_on_exception!(
            isolate,
            search_string.p(),
            Object::to_string_object_direct_handle(isolate, search)
        );
        assign_return_failure_on_exception_3!(
            isolate,
            position.p(),
            Object::to_number_object_direct_handle(isolate, position)
        );
        let mut start_index: u32 = if is_nan(position.deref_object()) {
            receiver_string.length()
        } else {
            assign_return_failure_on_exception_3!(
                isolate,
                position.p(),
                Object::to_integer_direct_handle(isolate, position)
            );
            to_valid_index(receiver_string.deref(), position.deref_object())
        };
        let pattern_length = search_string.length();
        let receiver_length = receiver_string.length();
        if start_index.wrapping_add(pattern_length) > receiver_length {
            start_index = receiver_length.wrapping_sub(pattern_length);
        }
        if pattern_length == 0 {
            return TaggedObject::from_tagged_impl(Smi::from_int(start_index as i32).base);
        }
        receiver_string = Self::flatten_isolate_string_direct_handle(isolate, receiver_string, AllocationType::Young);
        search_string = Self::flatten_isolate_string_direct_handle(isolate, search_string, AllocationType::Young);
        let no_gc = DisallowGarbageCollection::new(); // ensure vectors stay valid
        rt::local!(FlatContent, mut receiver_content = receiver_string.get_flat_content(no_gc.p()));
        rt::local!(FlatContent, mut search_content = search_string.get_flat_content(no_gc.p()));
        let last_index: i32 = if search_content.is_one_byte() {
            let pat_vector = search_content.to_one_byte_vector();
            if receiver_content.is_one_byte() {
                string_match_backwards_u8_u8(receiver_content.to_one_byte_vector(), pat_vector, start_index as i32)
            } else {
                string_match_backwards_u16_u8(receiver_content.to_uc16_vector(), pat_vector, start_index as i32)
            }
        } else {
            let pat_vector = search_content.to_uc16_vector();
            if receiver_content.is_one_byte() {
                string_match_backwards_u8_u16(receiver_content.to_one_byte_vector(), pat_vector, start_index as i32)
            } else {
                string_match_backwards_u16_u16(receiver_content.to_uc16_vector(), pat_vector, start_index as i32)
            }
        };
        TaggedObject::from_tagged_impl(Smi::from_int(last_index).base)
    }

    pub unsafe fn has_one_byte_prefix(&self, str_: string_view) -> bool {
        self.is_equal_to_string_view::<{ EqualityType::Prefix as i32 }>(str_)
    }
}

pub unsafe fn is_identifier_vector_u8(vec: Vector<u8>) -> bool {
    if vec.empty() {
        return false;
    }
    if !is_identifier_start(*vec.index(0) as u32) {
        return false;
    }
    for i in 1..vec.size() {
        if !is_identifier_part(*vec.index(i) as u32) {
            return false;
        }
    }
    true
}

pub unsafe fn is_identifier_vector_u16(vec: Vector<u16>) -> bool {
    if vec.empty() {
        return false;
    }
    if !is_identifier_start(*vec.index(0) as u32) {
        return false;
    }
    for i in 1..vec.size() {
        if !is_identifier_part(*vec.index(i) as u32) {
            return false;
        }
    }
    true
}

impl String {
    /// Returns true if the |str| is a valid ECMAScript identifier.
    pub unsafe fn is_identifier(isolate: Ptr<Isolate>, mut str_: DirectHandle<Self>) -> bool {
        str_ = Self::flatten_isolate_string_direct_handle(isolate, str_, AllocationType::Young);
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(FlatContent, mut flat = str_.get_flat_content(no_gc.p()));
        if flat.is_one_byte() {
            is_identifier_vector_u8(flat.to_one_byte_vector())
        } else {
            is_identifier_vector_u16(flat.to_uc16_vector())
        }
    }
}

pub unsafe fn hash_string<Char: Copy>(
    string: Tagged<String>,
    start: usize,
    length: u32,
    seed: HashSeed,
    access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
    out_one_byte_content: Ptr<optional_2<bool>>,
) -> u32
where
    UniquePtrArray<DefaultDeleteArray<[Char; 0]>, Char>: rt::Destroy,
    DefaultDeleteArray<[Char; 0]>: CallI8<Char>,
    *mut Char: CopyChars<u8> + CopyChars<u16>,
    StringWriteToFlatClosure<Char>: Call,
    String: GetDirectStringChars<Char>,
    Ptr<Char>: TryParseArrayIndex + TryParseIntegerIndex + GetRapidHash,
{
    let no_gc = DisallowGarbageCollection::new();
    if length > String::MAX_HASH_CALC_LENGTH {
        return StringHasher::get_trivial_hash(length);
    }
    rt::scoped!(
        UniquePtrArray<DefaultDeleteArray<[Char; 0]>, Char>,
        buffer = UniquePtrArray::<DefaultDeleteArray<[Char; 0]>, Char>::new()
    );
    let chars: Ptr<Char> = if is_cons_string(string.base) {
        // DCHECK_EQ(0, start);
        // DCHECK(!string->is_flat());
        buffer.reset_with_ptr(rt::operator_new_array(rt::array_size::<Char>(length as usize, 0)).cast());
        String::write_to_flat_with_access_guard(string, buffer.get(), 0, length, access_guard);
        buffer.get()
    } else {
        string.get_direct_string_chars::<Char>(no_gc.p(), access_guard).add(start)
    };
    StringHasher::hash_sequential_string(chars, length, seed, out_one_byte_content)
}

impl String {
    pub unsafe fn compute_and_set_raw_hash(&self) -> u32 {
        self.compute_and_set_raw_hash_with_out_one_byte_content(/* out_one_byte_content= */ Ptr::null())
    }

    pub unsafe fn compute_and_set_raw_hash_with_out_one_byte_content(
        &self,
        out_one_byte_content: Ptr<optional_2<bool>>,
    ) -> u32 {
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(this));
        rt::object!(t = SharedStringAccessGuardIfNeeded::not_needed());
        self.compute_and_set_raw_hash_with_access_guard(t, out_one_byte_content)
    }
}

impl Name {
    /// Sets the hash field only if it is empty. Otherwise does nothing.
    /// This looks like the kind of function we'd put into header files, but it's
    /// only used right below, so putting it here keeps headers leaner and still
    /// allows the compiler to inline it.
    pub unsafe fn set_raw_hash_field_if_empty(&self, hash: u32) {
        let mut field_value = NameHash::new(Self::EMPTY_HASH_FIELD as u32);
        AtomicBaseFalse::<NameHash, __cxx_atomic_base_impl<NameHash>>::compare_exchange_strong(
            &self.raw_hash_field,
            field_value.p(),
            NameHash::new(hash),
            MEMORY_ORDER_SEQ_CST,
        );
        // CAS can only fail if the string is shared or we use the forwarding table
        // for all strings and the hash was already set (by another thread) or it is
        // a forwarding index (that overwrites the previous hash).
        // In all cases we don't want overwrite the old value, so we don't handle the
        // failure case.
        // DCHECK_IMPLIES(!result, (Cast<String>(this)->is_shared() || v8_flags.always_use_string_forwarding_table) &&
        //     (field_value == hash || is_forwarding_index(hash)));
    }
}

impl String {
    pub unsafe fn compute_and_set_raw_hash_with_access_guard(
        &self,
        access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
        out_one_byte_content: Ptr<optional_2<bool>>,
    ) -> u32 {
        // Should only be called if hash code has not yet been computed.
        //
        // If in-place internalizable strings are shared, there may be calls to
        // compute_and_set_raw_hash in parallel. Since only flat strings are in-place
        // internalizable and their contents do not change, the result hash is the
        // same. The raw hash field is stored with relaxed ordering.
        // DCHECK_IMPLIES(!v8_flags.shared_string_table, !has_hash_code());
        // Store the hash code in the object.
        let seed = HashSeed::from_read_only_roots(
            ReadOnlyHeap::early_get_read_only_roots(TaggedHeapObject::from_heap_object(self.base.base.base.p())).base,
        );
        let mut start: usize = 0;
        let mut string = Tagged::from_ptr(self.p());
        let mut shape = StringShape::new(string);
        if shape.is_sliced() {
            let sliced = cast::<SlicedString, Self, _, Tagged<SlicedString>>(string);
            start = (*sliced.arrow()).offset() as usize;
            string = sliced.parent();
            shape = StringShape::new(string);
        }
        if shape.is_cons() && string.is_flat() {
            string = cast::<ConsString, Self, _, Tagged<ConsString>>(string).first();
            shape = StringShape::new(string);
        }
        if shape.is_thin() {
            string.assign::<InternalizedString, _>(cast::<ThinString, Self, _, Tagged<ThinString>>(string).actual());
            shape = StringShape::new(string);
            if self.length() == string.length() {
                // We are not running the hasher; leave out_one_byte_content untouched.
                let raw_hash = string.raw_hash();
                rt::dcheck!(Name::is_hash_field_computed(raw_hash));
                self.set_raw_hash_field(raw_hash);
                return raw_hash;
            }
        }
        let raw_hash_field: u32 = if shape.is_one_byte() {
            hash_string::<u8>(string, start, self.length(), seed, access_guard, out_one_byte_content)
        } else {
            hash_string::<u16>(string, start, self.length(), seed, access_guard, out_one_byte_content)
        };
        self.set_raw_hash_field_if_empty(raw_hash_field);
        // Check the hash code is there (or a forwarding index if the string was
        // internalized/externalized in parallel).
        // DCHECK(has_hash_code() || HasForwardingIndex(ACQUIRE_LOAD));
        // Ensure that the hash value of 0 is never computed.
        // DCHECK_NE(HashBits::decode(raw_hash_field), 0);
        raw_hash_field
    }

    pub unsafe fn slow_as_array_index(&self, index: Ptr<u32>) -> bool {
        let length = self.length();
        if length <= Name::MAX_CACHED_ARRAY_INDEX_LENGTH as u32 {
            let field = self.ensure_raw_hash(); // Force computation of hash code.
            if !Name::is_integer_index(field) {
                return false;
            }
            *index.m() = StringHasher::decode_array_index_from_hash_field_with_seed(
                field,
                HashSeed::from_read_only_roots(
                    ReadOnlyHeap::early_get_read_only_roots(TaggedHeapObject::from_heap_object(
                        self.base.base.base.p(),
                    ))
                    .base,
                ),
            );
            return true;
        }
        if length == 0 || length > Name::MAX_ARRAY_INDEX_SIZE as u32 {
            return false;
        }
        rt::object!(stream = StringCharacterStream::construct(Tagged::from_ptr(self.p()), 0));
        string_to_index_string_character_stream_u32(stream, index)
    }

    pub unsafe fn slow_as_integer_index(&self, index: Ptr<usize>) -> bool {
        let length = self.length();
        if length <= Name::MAX_CACHED_ARRAY_INDEX_LENGTH as u32 {
            let field = self.ensure_raw_hash(); // Force computation of hash code.
            if !Name::is_integer_index(field) {
                return false;
            }
            *index.m() = StringHasher::decode_array_index_from_hash_field_with_seed(
                field,
                HashSeed::from_read_only_roots(
                    ReadOnlyHeap::early_get_read_only_roots(TaggedHeapObject::from_heap_object(
                        self.base.base.base.p(),
                    ))
                    .base,
                ),
            ) as usize;
            return true;
        }
        if length == 0 || length > Name::MAX_INTEGER_INDEX_SIZE as u32 {
            return false;
        }
        rt::object!(stream = StringCharacterStream::construct(Tagged::from_ptr(self.p()), 0));
        string_to_index_string_character_stream_usize(stream, index)
    }

    pub unsafe fn print_on(&self, file: Ptr<IOFILE>) {
        let length = self.length();
        for i in 0..length {
            printf_io_file(file, c"%c".p(), rt::va!(self.get(i) as i32));
        }
    }

    pub unsafe fn print_on_ostream(&self, ostream: Ptr<ostream>) {
        let length = self.length();
        for i in 0..length {
            ostream.put(self.get(i) as i8);
        }
    }
}

impl SeqString {
    /// Truncate the string in-place if possible and return the result.
    /// In case of new_length == 0, the empty string is returned without
    /// truncating the original string.
    pub unsafe fn truncate(isolate: Ptr<Isolate>, string: Handle_2<Self>, new_length: u32) -> Handle_2<String> {
        if new_length == 0 {
            return Handle_2::from_handle(isolate.factory().empty_string());
        }
        let old_length = string.length();
        if old_length <= new_length {
            return Handle_2::from_handle(string);
        }
        let new_size: i32;
        let old_size: i32;
        if is_seq_one_byte_string_heap_object(string.deref().base) {
            old_size = SeqOneByteString::size_for(old_length as i32);
            new_size = SeqOneByteString::size_for(new_length as i32);
        } else {
            // DCHECK(is_seq_two_byte_string(*string));
            old_size = SeqTwoByteString::size_for(old_length as i32);
            new_size = SeqTwoByteString::size_for(new_length as i32);
        }
        let heap = isolate.heap_mut();
        if !HeapLayout::in_any_large_space(string.deref().base) {
            // Sizes are pointer size aligned, so that we can use filler objects
            // that are a multiple of pointer size.
            // No slot invalidation needed since sequential strings hold no recorded
            // slots.
            heap.notify_object_size_change(string.deref().base, old_size, new_size, ClearRecordedSlots::new(false));
        }
        // We are storing the new length using release store after creating a filler
        // for the left-over space to avoid races with the sweeper thread.
        string.set_length_with_release_store_tag(new_length, RELEASE_STORE);
        string.clear_padding();
        Handle_2::from_handle(string)
    }

    pub unsafe fn get_data_and_padding_sizes(&self) -> DataAndPaddingSizes {
        if is_heap_object::<SeqOneByteString, CastTraitsSeqOneByteString>(self.base.base.base.base.p()) {
            return cast_ptr::<SeqOneByteString, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug())
                .get_data_and_padding_sizes();
        }
        cast_ptr::<SeqTwoByteString, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug())
            .get_data_and_padding_sizes()
    }
}

impl SeqOneByteString {
    pub unsafe fn get_data_and_padding_sizes(&self) -> DataAndPaddingSizes {
        let len = self.length();
        let data_size = Self::data_size_for(len as i32);
        let padding_size = Self::size_for(len as i32).wrapping_sub(data_size);
        DataAndPaddingSizes { data_size, padding_size }
    }
}

impl SeqTwoByteString {
    pub unsafe fn get_data_and_padding_sizes(&self) -> DataAndPaddingSizes {
        let len = self.length();
        let data_size = Self::data_size_for(len as i32);
        let padding_size = Self::size_for(len as i32).wrapping_sub(data_size);
        DataAndPaddingSizes { data_size, padding_size }
    }
}

impl SeqString {
    /// Zero out only the padding bytes of this string.
    pub unsafe fn clear_padding(&self) {
        let sz = self.get_data_and_padding_sizes();
        rt::dcheck!(sz.data_size.wrapping_add(sz.padding_size) == HeapObject::size(self));
        if sz.padding_size == 0 {
            return;
        }
        rt::memset(
            Ptr::new(self.address().wrapping_add(sz.data_size as usize) as *mut rt::c_void),
            0i32,
            sz.padding_size as usize,
        );
    }
}

impl ConsString {
    pub unsafe fn get(&self, mut index: u32, access_guard: Ptr<SharedStringAccessGuardIfNeeded>) -> u16 {
        rt::dcheck!(index >= 0 && index < String::length(self));
        // Check for a flattened cons string
        if self.second().length() == 0 {
            let left = self.first();
            return left.get(index);
        }
        let mut string = cast_ptr::<String, _, Tagged<Self>>(self.p(), SourceLocation::current_if_debug());
        loop {
            if StringShape::new(string).is_cons() {
                let cons_string = cast::<Self, String, _, Tagged<Self>>(string);
                let left = cons_string.first();
                if left.length() > index {
                    string = left;
                } else {
                    index = index.wrapping_sub(left.length());
                    string = cons_string.second();
                }
            } else {
                return string.get_with_access_guard(index, access_guard);
            }
        }
    }

    /// Prints the entire cons tree.
    pub unsafe fn print_tree(&self) {
        rt::scoped!(
            StackString,
            s = StackString::with_move(Ptr::to(
                &mut rt::scoped(deque::<pair<Tagged<String>, i32>>::from_string(initializer_list::of(&[
                    pair::<Tagged<String>, i32>::with_u1_string_tagged(self.p(), 0)
                ])))
                .0
            ))
        );
        while !s.empty() {
            let elem = *s.top_mut::<32>();
            s.pop::<32>();
            let depth = elem.second;
            if is_cons_string(elem.first.base) {
                let cons = cast::<Self, String, _, Tagged<Self>>(elem.first);
                rt::printf(c"%d %p\n".p(), rt::va!(depth, Ptr::new(cons.base.base.ptr() as *mut rt::c_void)));
                s.push_move::<32>(Ptr::to(&mut pair::with_u1(cons.second(), depth.wrapping_add(1))));
                s.push_move::<32>(Ptr::to(&mut pair::with_u1(cons.first(), depth.wrapping_add(1))));
            } else {
                rt::printf(c"%d ".p(), rt::va!(depth));
                HeapObject::print_with_obj(TaggedObject::from_tagged_impl(elem.first.base.base));
            }
        }
    }
}

impl ThinString {
    pub unsafe fn get(&self, index: u32, access_guard: Ptr<SharedStringAccessGuardIfNeeded>) -> u16 {
        self.actual().get_with_access_guard(index, access_guard)
    }
}

impl SlicedString {
    pub unsafe fn get(&self, index: u32, access_guard: Ptr<SharedStringAccessGuardIfNeeded>) -> u16 {
        self.parent().get_with_access_guard((self.offset() as u32).wrapping_add(index), access_guard)
    }
}

impl ExternalStringResourceWrapper {
    /// Allocates a wrapper that doesn't own a resource yet.
    pub unsafe fn make(isolate: Ptr<Isolate>) -> Ptr<Self> {
        // The inline API fast paths rely on this layout.
        const { assert!(offset_of!(Self, resource) == Internals::EXTERNAL_STRING_RESOURCE_WRAPPER_RESOURCE_OFFSET as usize) };
        const { assert!(size_of::<Ptr<ExternalStringResourceBase>>() == size_of::<usize>()) };
        // DCHECK(AllowGarbageCollection::is_allowed());
        make_garbage_collected::<Self>(isolate.heap_mut().cpp_heap().get_allocation_handle())
    }

    /// Disposes the resource, if the wrapper still owns one.
    pub unsafe fn destroy(&self) { self.dispose_resource(); }

    #[cfg(not(feature = "libv8.so"))]
    /// Unaccounts the resource from the isolate and disposes it, if the wrapper
    /// still owns one.
    pub unsafe fn dispose_resource(&self) {
        let resource = self.release_resource();
        if resource.is_null() {
            return;
        }
        // Null once the CppHeap is detached, e.g. in its final GC during the
        // isolate's teardown.
        let isolate = Heap::isolate_for_cpp_heap_finalizers(self.p().cast());
        // The embedder callbacks must not allocate on the V8 heap.
        resource.unaccount(isolate.cast());
        resource.dyn_dispose();
    }
}

impl ExternalString {
    /// Size in bytes of the external payload.
    pub unsafe fn external_payload_size(&self) -> i32 {
        let length_multiplier: i32 = if self.is_two_byte_representation() { SHORT_SIZE } else { CHAR_SIZE };
        (self.length() as i32).wrapping_mul(length_multiplier)
    }
}

impl FlatStringReader {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>, str_: DirectHandle<String>) {
        Relocatable::construct(self, isolate);
        self.m().vptr = Ptr::new(rt::table!(FLAT_STRING_READER_VTABLE));
        self.m().str_ = str_;
        self.m().length = str_.length();
        self.post_garbage_collection();
    }

    pub unsafe fn post_garbage_collection(&self) {
        // DCHECK(str_->is_flat());
        let no_gc = DisallowGarbageCollection::new();
        // This does not actually prevent the vector from being relocated later.
        rt::local!(FlatContent, mut content = self.str_.get_flat_content(no_gc.p()));
        rt::dcheck!(content.is_flat());
        self.m().is_one_byte = content.is_one_byte();
        if self.is_one_byte {
            self.m().start = content.to_one_byte_vector().begin().cast();
        } else {
            self.m().start = content.to_uc16_vector().begin().cast();
        }
    }
}

impl ConsStringIterator {
    pub unsafe fn initialize(&self, cons_string: Tagged<ConsString>, offset: u32) {
        rt::dcheck!(!cons_string.base.is_null());
        self.m().root = cons_string;
        self.m().consumed = offset;
        // Force stack blown condition to trigger restart.
        self.m().depth = 1;
        self.m().maximum_depth = Self::STACK_SIZE.wrapping_add(self.depth);
        rt::dcheck!(self.stack_blown());
    }

    pub unsafe fn continue_(&self, offset_out: Ptr<u32>) -> Tagged<String> {
        rt::dcheck!(self.depth != 0);
        rt::dcheck!(0 == *offset_out);
        let mut blew_stack = self.stack_blown();
        let mut string = <Tagged<String>>::new();
        // Get the next leaf if there is one.
        if !blew_stack {
            string = self.next_leaf(blew_stack.p());
        }
        // Restart search from root.
        if blew_stack {
            rt::dcheck!(string.base.is_null());
            string = self.search(offset_out);
        }
        // Ensure future calls return null immediately.
        if string.base.is_null() {
            self.reset(Tagged::new(), 0);
        }
        string
    }

    pub unsafe fn search(&self, offset_out: Ptr<u32>) -> Tagged<String> {
        let mut cons_string = self.root;
        // Reset the stack, pushing the root string.
        self.m().depth = 1;
        self.m().maximum_depth = 1;
        self.m().frames[0] = cons_string;
        let consumed = self.consumed;
        let mut offset: u32 = 0;
        loop {
            // Loop until the string is found which contains the target offset.
            let mut string = cons_string.first();
            let mut length = string.length();
            let type_: i32;
            if consumed < offset.wrapping_add(length) {
                // Target offset is in the left branch.
                // Keep going if we're still in a ConString.
                type_ = string.map().instance_type() as i32;
                if (type_ as u32 & STRING_REPRESENTATION_MASK) == kConsStringTag {
                    cons_string = cast::<ConsString, String, _, Tagged<ConsString>>(string);
                    self.push_left(cons_string);
                    continue;
                }
                // Tell the stack we're done descending.
                self.adjust_maximum_depth();
            } else {
                // Descend right.
                // Update progress through the string.
                offset = offset.wrapping_add(length);
                // Keep going if we're still in a ConString.
                string = cons_string.second();
                type_ = string.map().instance_type() as i32;
                if (type_ as u32 & STRING_REPRESENTATION_MASK) == kConsStringTag {
                    cons_string = cast::<ConsString, String, _, Tagged<ConsString>>(string);
                    self.push_right(cons_string);
                    continue;
                }
                // Need this to be updated for the current string.
                length = string.length();
                // Account for the possibility of an empty right leaf.
                // This happens only if we have asked for an offset outside the string.
                if length == 0 {
                    // Reset so future operations will return null immediately.
                    self.reset(Tagged::new(), 0);
                    return Tagged::new();
                }
                // Tell the stack we're done descending.
                self.adjust_maximum_depth();
                // Pop stack so next iteration is in correct place.
                self.pop();
            }
            rt::dcheck!(length != 0);
            // Adjust return values and exit.
            self.m().consumed = offset.wrapping_add(length);
            *offset_out.m() = consumed.wrapping_sub(offset);
            return string;
        }
    }

    pub unsafe fn next_leaf(&self, blew_stack: Ptr<bool>) -> Tagged<String> {
        loop {
            // Tree traversal complete.
            if self.depth == 0 {
                *blew_stack.m() = false;
                return Tagged::new();
            }
            // We've lost track of higher nodes.
            if self.stack_blown() {
                *blew_stack.m() = true;
                return Tagged::new();
            }
            // Go right.
            let mut cons_string = *self
                .frames
                .p()
                .cast::<Tagged<ConsString>>()
                .offset(Self::offset_for_depth(self.depth.wrapping_sub(1)) as isize);
            let mut string = cons_string.second();
            let mut type_ = string.map().instance_type() as i32;
            if (type_ as u32 & STRING_REPRESENTATION_MASK) != kConsStringTag {
                // Pop stack so next iteration is in correct place.
                self.pop();
                let length = string.length();
                // Could be a flattened ConsString.
                if length == 0 {
                    continue;
                }
                self.m().consumed = self.consumed.wrapping_add(length);
                return string;
            }
            cons_string = cast::<ConsString, String, _, Tagged<ConsString>>(string);
            self.push_right(cons_string);
            // Need to traverse all the way left.
            loop {
                // Continue left.
                string = cons_string.first();
                type_ = string.map().instance_type() as i32;
                if (type_ as u32 & STRING_REPRESENTATION_MASK) != kConsStringTag {
                    self.adjust_maximum_depth();
                    let length = string.length();
                    if length == 0 {
                        // Skip empty left-hand sides of ConsStrings.
                        break;
                    }
                    self.m().consumed = self.consumed.wrapping_add(length);
                    return string;
                }
                cons_string = cast::<ConsString, String, _, Tagged<ConsString>>(string);
                self.push_left(cons_string);
            }
        }
    }
}

impl String {
    /// Returns the address of the character at an offset into this string.
    /// Requires: this->is_flat()
    pub unsafe fn address_of_character_at(
        &self,
        mut start_index: u32,
        no_gc: Ptr<DisallowGarbageCollection>,
    ) -> Ptr<u8> {
        rt::dcheck!(self.is_flat());
        let mut subject = Tagged::from_ptr(self.p());
        let mut shape = StringShape::new(subject);
        if shape.is_cons() {
            subject = cast::<ConsString, Self, _, Tagged<ConsString>>(subject).first();
            shape = StringShape::new(subject);
        } else if shape.is_sliced() {
            start_index = start_index
                .wrapping_add((*cast::<SlicedString, Self, _, Tagged<SlicedString>>(subject).arrow()).offset() as u32);
            subject = cast::<SlicedString, Self, _, Tagged<SlicedString>>(subject).parent();
            shape = StringShape::new(subject);
        }
        if shape.is_thin() {
            subject.assign::<InternalizedString, _>(cast::<ThinString, Self, _, Tagged<ThinString>>(subject).actual());
            shape = StringShape::new(subject);
        }
        check_le_3!(0, start_index, c"0 <= start_index");
        check_le!(start_index, subject.length(), c"start_index <= subject->length()");
        shape.dispatch_to_specific_type_address_of_character_at_closure(
            subject,
            Ptr::to(&mut OverloadAddressOfCharacterAtClosure::new(
                StringAddressOfCharacterAtClosure_2 { no_gc, start_index: start_index.p() },
                StringAddressOfCharacterAtClosure_3 { no_gc, start_index: start_index.p() },
                StringAddressOfCharacterAtClosure_4 { start_index: start_index.p() },
                StringAddressOfCharacterAtClosure_5 { start_index: start_index.p() },
                StringAddressOfCharacterAtClosure { _empty: 0 },
            )),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAddressOfCharacterAtClosure_2 {
    pub no_gc: Ptr<DisallowGarbageCollection>,
    pub start_index: Ptr<u32>,
}

impl StringAddressOfCharacterAtClosure_2 {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<SeqOneByteString>) -> Ptr<u8> {
        s.get_chars(*self.no_gc).offset(*self.start_index as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAddressOfCharacterAtClosure_3 {
    pub no_gc: Ptr<DisallowGarbageCollection>,
    pub start_index: Ptr<u32>,
}

impl StringAddressOfCharacterAtClosure_3 {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<SeqTwoByteString>) -> Ptr<u8> {
        s.get_chars(*self.no_gc).offset(*self.start_index as isize).cast()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAddressOfCharacterAtClosure_4 {
    pub start_index: Ptr<u32>,
}

impl StringAddressOfCharacterAtClosure_4 {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<ExternalOneByteString>) -> Ptr<u8> {
        s.get_chars().offset(*self.start_index as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAddressOfCharacterAtClosure_5 {
    pub start_index: Ptr<u32>,
}

impl StringAddressOfCharacterAtClosure_5 {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<ExternalTwoByteString>) -> Ptr<u8> {
        s.get_chars().offset(*self.start_index as isize).cast()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAddressOfCharacterAtClosure {
    pub _empty: u8,
}

impl StringAddressOfCharacterAtClosure {
    #[inline]
    pub unsafe fn call(&self, s: Tagged<String>) -> Ptr<u8> { unreachable!() }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/objects/string.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
