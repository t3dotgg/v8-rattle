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
use crate::include::{v8_isolate, v8_primitive};
use crate::include::cppgc::allocation::{AllocationDispatcher, CanContainMixins, New, make_garbage_collected};
use crate::include::cppgc::internal::finalizer_trait::Dtor;
use crate::include::v8_cppgc::CppHeap;
use crate::include::v8_internal::{CppHeapPointerTagRange, Internals, NULL_ADDRESS, UINTPTR_ALL_BITS_SET};
use crate::include::v8_primitive::{ExternalOneByteStringResource, ExternalStringResource, ExternalStringResourceBase};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::absl::functional::overload::{
    Overload, Overload255, OverloadAddressOfCharacterAtClosure, OverloadSerializeJSPrimitiveWrapperClosure,
    OverloadTryGetFlatContentFromDirectStringClosure, OverloadVisitFlatClosure, Overload_2,
};
use crate::lib::atomic::{MEMORY_ORDER_SEQ_CST, __atomic_base};
use crate::lib::ctype::isprint;
use crate::lib::deque::deque;
use crate::lib::functional::{equal_to, hash};
use crate::lib::hash_table::{__hash_node, __hash_node_destructor};
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrArray_2, allocator, unique_ptr_2};
use crate::lib::optional::{
    NULLOPT, OptionalFlatContent, OptionalMutexGuard, __optional_destruct_base, __optional_storage_base, nullopt_t,
    optional,
};
use crate::lib::ostream::ostream;
use crate::lib::stack::StackString;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::unordered_map::{eq, unordered_map};
use crate::lib::utility::pair;
use crate::lib::x86_64_linux_gnu::bits::types::struct_FILE::IOFILE;
use crate::opaque::__hash_value_type;
use crate::src::api::api;
use crate::src::api::api::ContainsOnlyOneByteHelper;
use crate::src::ast::modules;
use crate::src::ast::ast_value_factory::Factory;
use crate::src::ast::modules::NewFixedArray;
use crate::src::base::atomic_utils::{AsAtomic32, AsAtomicImplCastHelper};
use crate::src::base::bit_field::{BIT_FIELD_MASK_4, BIT_FIELD_SHIFT_3, BIT_FIELD_SHIFT_4, BitField};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::logging::{check_le_3, unreachable, v8_fatal};
use crate::src::base::platform::mutex::MutexGuardIf;
use crate::src::base::small_vector::SmallVector;
use crate::src::base::strong_alias::{ClearRecordedSlots, InvalidateExternalPointerSlots, InvalidateRecordedSlots};
use crate::src::base::synchronization_point_support::{synchronization_point, synchronization_point_test_only};
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::ConstVector;
use crate::src::builtins::builtins_intl::Deref;
use crate::src::codegen::compiler;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AcquireLoadTag, AllocationHint, AllocationType, CHAR_SIZE, MAX_INT, OBJECT_ALIGNMENT,
    OBJECT_ALIGNMENT_MASK, RELEASE_STORE, ReleaseStoreTag, SHORT_SIZE, ShouldThrow, StringTransitionStrategy,
    TAGGED_SIZE, U_INTPTR_SIZE, object_pointer_align,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::copies::base::logging::{cmp_le_impl_i32_u32, cmp_le_impl_u32_usize};
use crate::src::copies::base::macros::is_aligned_usize_i32;
use crate::src::copies::base::small_vector::INLINE_SIZE_32;
use crate::src::execution::isolate::{
    Isolate, assign_return_failure_on_exception, assign_return_failure_on_exception_3, assign_return_on_exception,
    throw_new_error_return_failure,
};
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::{factory, factory_base};
use crate::src::heap::base_page::BasePage;
use crate::src::heap::factory::{Construct, CopyChars};
use crate::src::heap::factory_base::{
    AllocateRawWithImmortalMap, AllocationTypeForInPlaceInternalizableString, CanAllocateInReadOnlySpace,
    ClearPaddingDestructively, FactoryBase, ReadOnlyRoots, SizeFor,
};
use crate::src::heap::heap::Heap;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_visitor::SizeOf;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::local_heap::LocalHeap;
use crate::src::heap::memory_chunk::MemoryChunk;
use crate::src::heap::read_only_heap::ReadOnlyHeap;
use crate::src::json::{json_parser, json_stringifier};
use crate::src::json::json_stringifier::{
    AppendCharacter, FastJsonStringifierResult, FastJsonStringifierSerializeJSPrimitiveWrapperClosure,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2, FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4, FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6, FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7,
    GetCharVector, IsFastKeyClosure, IsFastKeyClosure_2, IsFastKeyClosure_3, OutBuffer,
};
use crate::src::numbers::conversions::{ConversionFlag, positive_number_to_uint32, string_to_double_isolate};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::string_table;
use crate::src::objects::casting::{
    UncheckedCast, cast, cast_ptr, is_2, is_heap_object, try_cast_tagged, unchecked_cast_2, unchecked_cast_heap_object,
    unchecked_cast_read_only,
};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase};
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
use crate::src::objects::intl_objects::IsEqualTo;
use crate::src::objects::map::Map;
use crate::src::objects::name::{Name, NameHash};
use crate::src::objects::objects::{ComparisonResult, Object, Relocatable, WriteBarrierMode, is_nan};
use crate::src::objects::oddball_predicates::is_null_or_undefined;
use crate::src::objects::slots::{CppHeapPointerSlot, ExternalPointerSlot};
use crate::src::objects::smi::Smi;
use crate::src::objects::string_comparator::StringComparator;
use crate::src::objects::string_forwarding_table::StringForwardingTable;
use crate::src::objects::string_table::{
    IsMatch, IsMatchWithString, PrepareForInsertion, PrepareForInsertion_2, StringTableKey,
};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::Number;
use crate::src::objects::visitors::{ObjectVisitor, RootVisitor};
use crate::src::regexp::regexp;
use crate::src::roots::roots;
use crate::src::roots::roots::get_read_only_roots;
use crate::src::sandbox::check::sbxcheck_le;
use crate::src::sandbox::cppheap_pointer::CppHeapPointerMember;
use crate::src::sandbox::cppheap_pointer_tag::EXTERNAL_STRING_RESOURCE_TAG;
use crate::src::sandbox::external_pointer::ExternalPointerMember;
use crate::src::sandbox::isolate::{IsolateForPointerCompression, IsolateForSandbox};
use crate::src::snapshot::deserializer::MakeThin;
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
    GetNext, HasMore, compare_chars, compare_chars_equal, printf_io_file, string_to_index,
    string_to_index_string_character_stream,
};
use crate::third_party::highway::src::hwy::ops::generic_ops;
use crate::third_party::highway::src::hwy::ops::shared::Simd;
use crate::third_party::highway::src::hwy::ops::x86_128::{all_false, load_u, or_mask128, set_u8};
use rt::offset_of;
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
    pub onebyte_start: *const u8,
    pub length: u32,
    pub state: FlatContentState,
    pub no_gc: *const DisallowGarbageCollection,
}

impl FlatContent {
    #[inline(always)]
    pub unsafe fn twobyte_start(&self) -> *mut *const u16 { &raw const self.onebyte_start as *mut *const u16 }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FlatContentState {
    NON_FLAT,
    ONE_BYTE,
    TWO_BYTE,
}

impl FlatContent {
    /// Returns true if the structure contains one-byte content.
    #[inline]
    pub unsafe fn is_one_byte(this: *const Self) -> bool { matches!((*this).state, FlatContentState::ONE_BYTE) }

    /// Returns true if the structure contains two-byte content.
    #[inline]
    pub unsafe fn is_two_byte(this: *const Self) -> bool { matches!((*this).state, FlatContentState::TWO_BYTE) }

    /// Return the one byte content of the string. Only use if is_one_byte()
    /// returns true.
    #[inline]
    // DCHECK_EQ(ONE_BYTE, state);
    pub unsafe fn to_one_byte_vector(this: *const Self) -> ConstVector<u8> {
        ConstVector::with_data((*this).onebyte_start, (*this).length as usize)
    }

    /// Return the two-byte content of the string. Only use if is_two_byte()
    /// returns true.
    #[inline]
    // DCHECK_EQ(TWO_BYTE, state);
    pub unsafe fn to_uc16_vector(this: *const Self) -> ConstVector<u16> {
        ConstVector::with_data(*(*this).twobyte_start(), (*this).length as usize)
    }

    #[inline]
    pub unsafe fn get(this: *const Self, i: u32) -> u16 {
        rt::dcheck!(i < (*this).length);
        rt::dcheck!(!matches!((*this).state, FlatContentState::NON_FLAT));
        if matches!((*this).state, FlatContentState::ONE_BYTE) {
            return *(*this).onebyte_start.offset(i as isize) as u16;
        }
        *(*(*this).twobyte_start()).offset(i as isize)
    }

    #[inline]
    pub unsafe fn uses_same_string(this: *const Self, other: *const Self) -> bool {
        (*this).onebyte_start == (*other).onebyte_start
    }

    #[inline]
    pub unsafe fn length(this: *const Self) -> u32 { (*this).length }

    #[inline]
    pub unsafe fn new(no_gc: *const DisallowGarbageCollection) -> Self {
        Self { onebyte_start: ptr::null(), length: 0, state: FlatContentState::NON_FLAT, no_gc }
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
    pub unsafe fn get_match(this: *mut Self) -> DirectHandle<String> {
        ((**(this as *const *const StringMatchVtable)).get_match)(this)
    }

    #[inline(always)]
    pub unsafe fn get_prefix(this: *mut Self) -> DirectHandle<String> {
        ((**(this as *const *const StringMatchVtable)).get_prefix)(this)
    }

    #[inline(always)]
    pub unsafe fn get_suffix(this: *mut Self) -> DirectHandle<String> {
        ((**(this as *const *const StringMatchVtable)).get_suffix)(this)
    }

    #[inline(always)]
    pub unsafe fn capture_count(this: *mut Self) -> i32 {
        ((**(this as *const *const StringMatchVtable)).capture_count)(this)
    }

    #[inline(always)]
    pub unsafe fn has_named_captures(this: *mut Self) -> bool {
        ((**(this as *const *const StringMatchVtable)).has_named_captures)(this)
    }

    #[inline(always)]
    pub unsafe fn get_capture(this: *mut Self, i: i32, capture_exists: *mut bool) -> MaybeDirectHandle<String> {
        ((**(this as *const *const StringMatchVtable)).get_capture)(this, i, capture_exists)
    }

    #[inline(always)]
    pub unsafe fn get_named_capture(
        this: *mut Self,
        name: DirectHandle<String>,
        state: *mut CaptureState,
    ) -> MaybeDirectHandle<String> {
        ((**(this as *const *const StringMatchVtable)).get_named_capture)(this, rt::same_bytes(name), state)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}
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
        *(&raw mut this as *mut *const rt::Table) = rt::table!(STRING_MATCH_VTABLE);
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
        destroy: StringMatch::destroy,
        delete: |p0| unsafe {
            StringMatch::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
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

    #[inline]
    pub unsafe fn is_ascii(chars: *const i8, length: u32) -> bool { validate_ascii(chars, length as usize) }

    #[inline]
    pub unsafe fn is_ascii_2(chars: *const u8, length: u32) -> bool {
        validate_ascii(chars as *const i8, length as usize)
    }

    #[inline]
    pub unsafe fn non_one_byte_start(mut chars: *const u16, length: u32) -> u32 {
        rt::dcheck!(is_aligned(chars as usize, size_of::<u16>()));
        let start = chars;
        let limit = chars.offset(length as isize);
        if length as usize >= U_INTPTR_SIZE as usize {
            // Check unaligned chars.
            while !is_aligned_usize_i32(chars as usize, U_INTPTR_SIZE) {
                if *chars > Latin1::MAX_CHAR {
                    return rt::ptr_diff(chars, start) as u32;
                }
                chars = chars.add(1);
            }
            // Check aligned words.
            const { assert!(Latin1::MAX_CHAR as i32 == 0xFF) };
            let non_one_byte_mask = UINTPTR_ALL_BITS_SET / 0xFFFF * 0xFF00;
            while chars.add(size_of::<usize>()) <= limit {
                if (*(chars as *const usize) & non_one_byte_mask) != 0 {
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
    pub unsafe fn is_one_byte(chars: *const u16, length: u32) -> bool {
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
    pub no_gc: *const DisallowGarbageCollection,
}

/// The SeqString abstract class captures sequential string values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqString {
    pub base: String,
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqOneByteString {
    pub base: SeqString,
    pub flexible_array_member_data: [u8; 0],
}

impl SeqOneByteString {
    pub const HAS_ONE_BYTE_ENCODING: bool = true;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn chars(this: *const Self) -> *const [u8; 0] { &raw const (*this).flexible_array_member_data }

    #[inline]
    pub unsafe fn chars_mut(this: *mut Self) -> *mut [u8; 0] { &raw mut (*this).flexible_array_member_data }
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

impl SeqTwoByteString {
    pub const HAS_ONE_BYTE_ENCODING: bool = false;

    #[inline]
    pub unsafe fn offset_of_data_start() -> i32 { offset_of!(Self, flexible_array_member_data) as i32 }

    #[inline]
    pub unsafe fn chars(this: *const Self) -> *const [u16; 0] { &raw const (*this).flexible_array_member_data }

    #[inline]
    pub unsafe fn chars_mut(this: *mut Self) -> *mut [u16; 0] { &raw mut (*this).flexible_array_member_data }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConsString {
    pub base: String,
    pub first: TaggedMember<String>,
    pub second: TaggedMember<String>,
}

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SlicedString {
    pub base: String,
    pub parent: TaggedMember<String>,
    pub offset: TaggedMember<Smi>,
}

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
    pub resource: *mut ExternalStringResourceBase,
}

impl ExternalStringResourceWrapper {
    #[inline]
    pub unsafe fn new() -> Self { Self { resource: ptr::null_mut() } }
}

rt::forward!(ExternalStringResourceWrapper as New: new() -> Self = Self::new);

impl ExternalStringResourceWrapper {
    #[inline]
    pub unsafe fn resource(this: *const Self) -> *mut ExternalStringResourceBase { (*this).resource }

    /// Takes over the ownership of `resource`.
    #[inline]
    pub unsafe fn set_resource(this: *mut Self, resource: *mut ExternalStringResourceBase) {
        rt::dcheck!(!resource.is_null());
        rt::dcheck!((*this).resource.is_null());
        (*this).resource = resource;
    }

    /// Gives up the ownership of the resource without disposing it.
    #[inline]
    pub unsafe fn release_resource(this: *mut Self) -> *mut ExternalStringResourceBase {
        let resource = (*this).resource;
        (*this).resource = ptr::null_mut();
        resource
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UncachedExternalString {
    pub base: String,
    pub resource: CppHeapPointerMember,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalString {
    pub base: UncachedExternalString,
    pub resource_data: ExternalPointerMember,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalOneByteString {
    pub base: ExternalString,
}

const _: () = assert!(size_of::<ExternalOneByteString>() == size_of::<ExternalString>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExternalTwoByteString {
    pub base: ExternalString,
}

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
    pub start: *const rt::c_void,
}

impl FlatStringReader {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Relocatable::destroy(this as *mut Relocatable); }

    #[inline]
    pub unsafe fn length(this: *const Self) -> u32 { (*this).length }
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
    unsafe fn destroy(this: *mut FlatStringReader) { FlatStringReader::destroy(this) }
}

pub static FLAT_STRING_READER_VTABLE: rt::Const<(rt::VTable<FlatStringReaderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: FlatStringReaderVtable {
        destroy: FlatStringReader::destroy,
        delete: |p0| unsafe {
            FlatStringReader::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        iterate_instance: |p0, p1| unsafe { Relocatable::iterate_instance(p0 as *mut Relocatable, p1) },
        post_garbage_collection: FlatStringReader::post_garbage_collection,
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
    pub unsafe fn construct(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).frames as *mut Tagged<ConsString>,
            rt::len(&raw const (*this).frames),
            |e_1| *e_1 = <Tagged<ConsString>>::new(),
        );
        (*this).root = Tagged::new();
    }

    #[inline]
    pub unsafe fn construct_with_cons_string(this: *mut Self, cons_string: Tagged<ConsString>, offset: u32) {
        rt::construct_array(
            &raw mut (*this).frames as *mut Tagged<ConsString>,
            rt::len(&raw const (*this).frames),
            |e_1| *e_1 = <Tagged<ConsString>>::new(),
        );
        (*this).root = Tagged::new();
        Self::reset(this, cons_string, offset);
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self, cons_string: Tagged<ConsString>, offset: u32) {
        (*this).depth = 0;
        // Next will always return nullptr.
        if cons_string.base.is_null() {
            return;
        }
        Self::initialize(this, cons_string, offset);
    }

    /// Returns nullptr when complete. The offset_out parameter will be set to the
    /// offset within the returned segment that the user should start looking at,
    /// to match the offset passed into the constructor or Reset -- this will only
    /// be non-zero immediately after construction or Reset, and only if those had
    /// a non-zero offset.
    #[inline]
    pub unsafe fn next(this: *mut Self, offset_out: *mut u32) -> Tagged<String> {
        *offset_out = 0;
        if (*this).depth == 0 {
            return Tagged::new();
        }
        Self::continue_(this, offset_out)
    }

    pub const STACK_SIZE: i32 = 32;

    /// Use a mask instead of doing modulo operations for stack wrapping.
    pub const DEPTH_MASK: i32 = Self::STACK_SIZE - 1;

    #[inline]
    pub unsafe fn stack_blown(this: *mut Self) -> bool {
        (*this).maximum_depth.wrapping_sub((*this).depth) == Self::STACK_SIZE
    }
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
    pub unsafe fn destroy(this: *mut Self) { OptionalMutexGuard::destroy(&raw mut (*this).mutex_guard); }

    /// Creates no MutexGuard for the string access since it was
    /// called from the main thread.
    #[inline]
    pub unsafe fn with_isolate(isolate: *mut Isolate) -> Self { Self { mutex_guard: OptionalMutexGuard::new() } }

    /// Creates a MutexGuard for the string access if it was called
    /// from a background thread.
    #[inline]
    pub unsafe fn construct(this: *mut Self, local_isolate: *mut LocalIsolate) {
        (*this).mutex_guard = OptionalMutexGuard::new();
        if Self::is_needed(local_isolate) {
            OptionalMutexGuard::emplace_with_arg(
                &raw mut (*this).mutex_guard,
                &mut LocalIsolate::internalized_string_access(local_isolate),
            );
        }
    }

    /// Slow version which gets the isolate from the String.
    #[inline]
    pub unsafe fn construct_from_string(this: *mut Self, str_: Tagged<String>) {
        (*this).mutex_guard = OptionalMutexGuard::new();
        let isolate = Self::get_isolate_if_needed(str_);
        if !isolate.is_null() {
            OptionalMutexGuard::emplace_with_arg(
                &raw mut (*this).mutex_guard,
                &mut Isolate::internalized_string_access(isolate),
            );
        }
    }

    #[inline]
    pub unsafe fn construct_with_str(this: *mut Self, str_: Tagged<String>, local_isolate: *mut LocalIsolate) {
        (*this).mutex_guard = OptionalMutexGuard::new();
        if Self::is_needed_string(str_, local_isolate) {
            OptionalMutexGuard::emplace_with_arg(
                &raw mut (*this).mutex_guard,
                &mut LocalIsolate::internalized_string_access(local_isolate),
            );
        }
    }

    #[inline]
    pub unsafe fn not_needed(ret: *mut Self) { *ret = Self::new(); }

    #[inline]
    pub unsafe fn is_needed_string(str_: Tagged<String>, local_isolate: *mut LocalIsolate) -> bool {
        Self::is_needed(local_isolate) && Self::is_needed_string_bool(str_, false)
    }

    #[inline]
    pub unsafe fn is_needed_string_bool(str_: Tagged<String>, check_local_heap: bool) -> bool {
        if check_local_heap {
            let current = LocalHeap::try_get_current();
            if current.is_null() {
                // GC worker threads may access the string content but do not have a
                // LocalHeap.
                rt::dcheck!(matches!(Heap::gc_state(Isolate::heap_mut(Isolate::Current())), HeapState::MARK_COMPACT));
                return false;
            } else if LocalHeap::is_main_thread(current) {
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
    pub unsafe fn is_needed(local_isolate: *mut LocalIsolate) -> bool {
        // TODO(leszeks): Remove the nullptr check for local_isolate.
        !local_isolate.is_null() && !LocalHeap::is_main_thread(LocalIsolate::heap_mut(local_isolate))
    }

    /// Default constructor and move constructor required for the not_needed()
    /// static constructor.
    #[inline]
    pub unsafe fn new() -> Self { Self { mutex_guard: OptionalMutexGuard::new() } }

    /// Returns the Isolate from the String if we need it for the lock.
    #[inline]
    pub unsafe fn get_isolate_if_needed(str_: Tagged<String>) -> *mut Isolate {
        if !Self::is_needed_string_bool(str_, true) {
            return ptr::null_mut();
        }
        rt::dcheck!(!ReadOnlyHeap::contains_heap_object(str_.base));
        let mut isolate = Isolate::Current();
        // For strings in the shared space we need the shared space isolate instead
        // of the current isolate.
        if HeapLayout::in_writable_shared_space(str_.base) {
            isolate = Isolate::shared_space_isolate(isolate);
        }
        rt::dcheck!(Isolate::heap_mut(isolate) == Heap::from_writable_heap_object(str_.base));
        isolate
    }
}

impl rt::Destroy for SharedStringAccessGuardIfNeeded {
    #[inline(always)]
    unsafe fn destroy(this: *mut SharedStringAccessGuardIfNeeded) { SharedStringAccessGuardIfNeeded::destroy(this) }
}

impl String {
    #[inline]
    pub unsafe fn length(this: *const Self) -> u32 { (*this).length }

    #[inline]
    pub unsafe fn length_with_acquire_load_tag(this: *const Self, p1: AcquireLoadTag) -> u32 {
        AsAtomic32::acquire_load_const(&raw const (*this).length)
    }

    #[inline]
    pub unsafe fn set_length(this: *mut Self, value: u32) {
        AsAtomic32::relaxed_store::<_, AsAtomicImplCastHelper<i32, u32>>(&raw mut (*this).length, value);
    }

    #[inline]
    pub unsafe fn set_length_with_release_store_tag(this: *mut Self, value: u32, p2: ReleaseStoreTag) {
        AsAtomic32::release_store::<_, AsAtomicImplCastHelper<i32, u32>>(&raw mut (*this).length, value);
    }
}

impl StringShape {
    #[inline(always)]
    pub unsafe fn new(str_: Tagged<String>) -> Self {
        Self::from_map(HeapObject::map_with_tag(str_.arrow() as *const HeapObject, ACQUIRE_LOAD))
    }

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
    *TRY_REPORT_UNREACHABLE_RECURSION.p() = (*TRY_REPORT_UNREACHABLE_RECURSION.p()).wrapping_add(1);
    Isolate::push_stack_trace_and_die(
        Isolate::Current(),
        c"invalid string dispatch".as_ptr(),
        HeapObject::ptr(string.arrow() as *const HeapObject) as *mut rt::c_void,
        HeapObject::ptr(map.arrow() as *const HeapObject) as *mut rt::c_void,
        ptr::null_mut(),
        ptr::null_mut(),
        ptr::null_mut(),
        ptr::null_mut(),
    )
}

rt::thread_local! { pub static TRY_REPORT_UNREACHABLE_RECURSION: i32; }

pub trait CallWithStr: Sized {
    unsafe fn call(this: *const Self, str_: Tagged<SeqTwoByteString>) -> FastJsonStringifierResult;
}

pub trait CallWithStrExternalTwoByteString: Sized {
    unsafe fn call(this: *const Self, str_: Tagged<ExternalTwoByteString>) -> FastJsonStringifierResult;
}

impl StringShape {
    #[inline(always)]
    pub unsafe fn dispatch_to_specific_type_get_impl_closure(
        this: *const Self,
        string: Tagged<String>,
        dispatcher: *mut GetImplClosure,
    ) -> i32 {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // DCHECK(IsValidFor(string));
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::compress_object((*this).map.base.base.ptr());
        if map <= UniqueMapRangeOfStringType::SEQ_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return GetImplClosure::call(dispatcher, unchecked_cast_2::<_, Tagged<SeqOneByteString>>(string))
                    as i32;
            } else {
                return GetImplClosure::call(dispatcher, unchecked_cast_2::<_, Tagged<SeqTwoByteString>>(string))
                    as i32;
            }
        }
        if map <= UniqueMapRangeOfStringType::EXTERNAL_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return GetImplClosure::call(dispatcher, unchecked_cast_2::<_, Tagged<ExternalOneByteString>>(string))
                    as i32;
            } else {
                return GetImplClosure::call(dispatcher, unchecked_cast_2::<_, Tagged<ExternalTwoByteString>>(string))
                    as i32;
            }
        }
        if map <= UniqueMapRangeOfStringType::CONS_STRING.second {
            return GetImplClosure::call(dispatcher, unchecked_cast_2::<_, Tagged<ConsString>>(string)) as i32;
        }
        if map <= UniqueMapRangeOfStringType::SLICED_STRING.second {
            return GetImplClosure::call(dispatcher, unchecked_cast_2::<_, Tagged<SlicedString>>(string)) as i32;
        }
        if map <= UniqueMapRangeOfStringType::THIN_STRING.second {
            return GetImplClosure::call(dispatcher, unchecked_cast_2::<_, Tagged<ThinString>>(string)) as i32;
        }
        if !try_report_unreachable(string, (*this).map) {
            return GetImplClosure::call(
                dispatcher,
                unchecked_cast_read_only::<_, Tagged<SeqOneByteString>>(get_read_only_roots().empty_string()),
            ) as i32;
        }
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dispatch_to_specific_type_serialize_js_primitive_wrapper_closure<T: Copy>(
        this: *const Self,
        string: Tagged<String>,
        dispatcher: *mut OverloadSerializeJSPrimitiveWrapperClosure<
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7<T>,
        >,
    ) -> FastJsonStringifierResult
    where
        OutBuffer<T>: AppendCharacter<i8>,
        *mut T: CopyChars<u8>,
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
        let map = V8HeapCompressionScheme::compress_object((*this).map.base.base.ptr());
        if map <= UniqueMapRangeOfStringType::SEQ_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3::<T>::call(
                    dispatcher as *const FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3<T>,
                    unchecked_cast_2(string),
                );
            } else {
                return <FastJsonStringifierSerializeJSPrimitiveWrapperClosure<T> as CallWithStr>::call(
                    (dispatcher as *const u8)
                        .add(size_of::<FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3<T>>())
                        as *const FastJsonStringifierSerializeJSPrimitiveWrapperClosure<T>,
                    unchecked_cast_2::<_, Tagged<SeqTwoByteString>>(string),
                );
            }
        }
        if map <= UniqueMapRangeOfStringType::EXTERNAL_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4::<T>::call(
                    (dispatcher as *const u8).add(32)
                        as *const FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4<T>,
                    unchecked_cast_2(string),
                );
            } else {
                return <FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<T> as CallWithStrExternalTwoByteString>::call((dispatcher as *const u8).add(48) as *const FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<T>, unchecked_cast_2::<_, Tagged<ExternalTwoByteString>>(string));
            }
        }
        if map <= UniqueMapRangeOfStringType::CONS_STRING.second {
            return FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6::call(
                dispatcher as *const FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6<T>,
                unchecked_cast_2(string),
            );
        }
        if map <= UniqueMapRangeOfStringType::SLICED_STRING.second {
            return FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7::call(
                dispatcher as *const FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7<T>,
                unchecked_cast_2(string),
            );
        }
        if map <= UniqueMapRangeOfStringType::THIN_STRING.second {
            return FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5::call(
                (dispatcher as *const u8).add(64) as *const FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5<T>,
                unchecked_cast_2(string),
            );
        }
        if !try_report_unreachable(string, (*this).map) {
            return FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3::<T>::call(
                dispatcher as *const FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3<T>,
                unchecked_cast_read_only(get_read_only_roots().empty_string()),
            );
        }
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dispatch_to_specific_type_visit_flat_closure<T: Copy, U: Copy>(
        this: *const Self,
        string: Tagged<String>,
        dispatcher: *mut Overload<
            StringVisitFlatClosure<T, U>,
            StringVisitFlatClosure_2<T, U>,
            StringVisitFlatClosure_3<T, U>,
            StringVisitFlatClosure_4<T, U>,
            StringVisitFlatClosure_5<T>,
            StringVisitFlatClosure_6<T>,
            StringVisitFlatClosure_7<T>,
        >,
    ) -> optional<Tagged<ConsString>>
    where
        StringVisitFlatClosure<T, U>: CallWithValue,
        StringVisitFlatClosure_2<T, U>: CallWithValueSeqTwoByteString,
        StringVisitFlatClosure_3<T, U>: CallWithValueExternalOneByteString,
        StringVisitFlatClosure_4<T, U>: CallWithValueExternalTwoByteString,
    {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // DCHECK(IsValidFor(string));
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::compress_object((*this).map.base.base.ptr());
        if map <= UniqueMapRangeOfStringType::SEQ_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return optional::from_value(<StringVisitFlatClosure<T, U> as CallWithValue>::call(
                    dispatcher as *const StringVisitFlatClosure<T, U>,
                    unchecked_cast_2::<_, Tagged<SeqOneByteString>>(string),
                ));
            } else {
                return optional::from_value(<StringVisitFlatClosure_2<T, U> as CallWithValueSeqTwoByteString>::call(
                    (dispatcher as *const u8).add(size_of::<StringVisitFlatClosure<T, U>>())
                        as *const StringVisitFlatClosure_2<T, U>,
                    unchecked_cast_2::<_, Tagged<SeqTwoByteString>>(string),
                ));
            }
        }
        if map <= UniqueMapRangeOfStringType::EXTERNAL_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return optional::from_value(
                    <StringVisitFlatClosure_3<T, U> as CallWithValueExternalOneByteString>::call(
                        (dispatcher as *const u8).add(96) as *const StringVisitFlatClosure_3<T, U>,
                        unchecked_cast_2::<_, Tagged<ExternalOneByteString>>(string),
                    ),
                );
            } else {
                return optional::from_value(
                    <StringVisitFlatClosure_4<T, U> as CallWithValueExternalTwoByteString>::call(
                        (dispatcher as *const u8).add(128) as *const StringVisitFlatClosure_4<T, U>,
                        unchecked_cast_2::<_, Tagged<ExternalTwoByteString>>(string),
                    ),
                );
            }
        }
        if map <= UniqueMapRangeOfStringType::CONS_STRING.second {
            return optional::from_value(StringVisitFlatClosure_7::call(
                dispatcher as *const StringVisitFlatClosure_7<T>,
                unchecked_cast_2(string),
            ));
        }
        if map <= UniqueMapRangeOfStringType::SLICED_STRING.second {
            return optional::from_nullopt_t(StringVisitFlatClosure_5::call(
                (dispatcher as *const u8).add(160) as *const StringVisitFlatClosure_5<T>,
                unchecked_cast_2(string),
            ));
        }
        if map <= UniqueMapRangeOfStringType::THIN_STRING.second {
            return optional::from_nullopt_t(StringVisitFlatClosure_6::call(
                (dispatcher as *const u8).add(176) as *const StringVisitFlatClosure_6<T>,
                unchecked_cast_2(string),
            ));
        }
        if !try_report_unreachable(string, (*this).map) {
            return optional::from_value(<StringVisitFlatClosure<T, U> as CallWithValue>::call(
                dispatcher as *const StringVisitFlatClosure<T, U>,
                unchecked_cast_read_only::<_, Tagged<SeqOneByteString>>(get_read_only_roots().empty_string()),
            ));
        }
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dispatch_to_specific_type<const N: i32, T: Copy>(
        this: *const Self,
        string: Tagged<String>,
        dispatcher: *mut Overload_2<
            StringIsEqualToImplClosure<N, T>,
            StringIsEqualToImplClosure_2<N, T>,
            StringIsEqualToImplClosure_3<N, T>,
            StringIsEqualToImplClosure_4<N, T>,
            StringIsEqualToImplClosure_5<N, T>,
            StringIsEqualToImplClosure_6<N, T>,
            StringIsEqualToImplClosure_7<N, T>,
        >,
    ) -> optional<bool>
    where
        *const u8: CompareCharsEqual<T>,
        *const u16: CompareCharsEqual<T>,
    {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // DCHECK(IsValidFor(string));
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::compress_object((*this).map.base.base.ptr());
        if map <= UniqueMapRangeOfStringType::SEQ_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return optional::from_value(StringIsEqualToImplClosure::<N, T>::call(
                    dispatcher as *const StringIsEqualToImplClosure<N, T>,
                    unchecked_cast_2(string),
                ));
            } else {
                return optional::from_value(StringIsEqualToImplClosure_2::<N, T>::call(
                    (dispatcher as *const u8).add(size_of::<StringIsEqualToImplClosure<N, T>>())
                        as *const StringIsEqualToImplClosure_2<N, T>,
                    unchecked_cast_2(string),
                ));
            }
        }
        if map <= UniqueMapRangeOfStringType::EXTERNAL_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return optional::from_value(StringIsEqualToImplClosure_3::<N, T>::call(
                    (dispatcher as *const u8).add(80) as *const StringIsEqualToImplClosure_3<N, T>,
                    unchecked_cast_2(string),
                ));
            } else {
                return optional::from_value(StringIsEqualToImplClosure_4::<N, T>::call(
                    (dispatcher as *const u8).add(104) as *const StringIsEqualToImplClosure_4<N, T>,
                    unchecked_cast_2(string),
                ));
            }
        }
        if map <= UniqueMapRangeOfStringType::CONS_STRING.second {
            return optional::from_value(StringIsEqualToImplClosure_6::<N, T>::call(
                (dispatcher as *const u8).add(144) as *const StringIsEqualToImplClosure_6<N, T>,
                unchecked_cast_2(string),
            ));
        }
        if map <= UniqueMapRangeOfStringType::SLICED_STRING.second {
            return optional::<bool>::from_nullopt_t_bool(StringIsEqualToImplClosure_5::call(
                (dispatcher as *const u8).add(128) as *const StringIsEqualToImplClosure_5<N, T>,
                unchecked_cast_2(string),
            ));
        }
        if map <= UniqueMapRangeOfStringType::THIN_STRING.second {
            return optional::<bool>::from_nullopt_t_bool(StringIsEqualToImplClosure_7::call(
                (dispatcher as *const u8).add(160) as *const StringIsEqualToImplClosure_7<N, T>,
                unchecked_cast_2(string),
            ));
        }
        if !try_report_unreachable(string, (*this).map) {
            return optional::from_value(StringIsEqualToImplClosure::<N, T>::call(
                dispatcher as *const StringIsEqualToImplClosure<N, T>,
                unchecked_cast_read_only(get_read_only_roots().empty_string()),
            ));
        }
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dispatch_to_specific_type_write_to_flat_closure<T: Copy>(
        this: *const Self,
        string: Tagged<String>,
        dispatcher: *mut Overload_2<
            StringWriteToFlatClosure_2<T>,
            StringWriteToFlatClosure_3<T>,
            StringWriteToFlatClosure_4<T>,
            StringWriteToFlatClosure_5<T>,
            StringWriteToFlatClosure<T>,
            StringWriteToFlatClosure_6<T>,
            StringWriteToFlatClosure_7<T>,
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
        let map = V8HeapCompressionScheme::compress_object((*this).map.base.base.ptr());
        if map <= UniqueMapRangeOfStringType::SEQ_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return StringWriteToFlatClosure_2::<T>::call(
                    dispatcher as *const StringWriteToFlatClosure_2<T>,
                    unchecked_cast_2(string),
                );
            } else {
                return StringWriteToFlatClosure_3::<T>::call(
                    (dispatcher as *const u8).add(size_of::<StringWriteToFlatClosure_2<T>>())
                        as *const StringWriteToFlatClosure_3<T>,
                    unchecked_cast_2(string),
                );
            }
        }
        if map <= UniqueMapRangeOfStringType::EXTERNAL_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return StringWriteToFlatClosure_4::<T>::call(
                    (dispatcher as *const u8).add(80) as *const StringWriteToFlatClosure_4<T>,
                    unchecked_cast_2(string),
                );
            } else {
                return StringWriteToFlatClosure_5::<T>::call(
                    (dispatcher as *const u8).add(104) as *const StringWriteToFlatClosure_5<T>,
                    unchecked_cast_2(string),
                );
            }
        }
        if map <= UniqueMapRangeOfStringType::CONS_STRING.second {
            return <StringWriteToFlatClosure<T> as Call>::call(
                (dispatcher as *const u8).add(128) as *const StringWriteToFlatClosure<T>,
                unchecked_cast_2::<_, Tagged<ConsString>>(string),
            );
        }
        if map <= UniqueMapRangeOfStringType::SLICED_STRING.second {
            return StringWriteToFlatClosure_6::call(
                (dispatcher as *const u8).add(176) as *const StringWriteToFlatClosure_6<T>,
                unchecked_cast_2(string),
            );
        }
        if map <= UniqueMapRangeOfStringType::THIN_STRING.second {
            return StringWriteToFlatClosure_7::call(
                (dispatcher as *const u8).add(192) as *const StringWriteToFlatClosure_7<T>,
                unchecked_cast_2(string),
            );
        }
        if !try_report_unreachable(string, (*this).map) {
            return StringWriteToFlatClosure_2::<T>::call(
                dispatcher as *const StringWriteToFlatClosure_2<T>,
                unchecked_cast_read_only(get_read_only_roots().empty_string()),
            );
        }
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dispatch_to_specific_type_write_non_cons_to_flat2_closure<T: Copy>(
        this: *const Self,
        string: Tagged<String>,
        dispatcher: *mut Overload<
            WriteNonConsToFlat2Closure<T>,
            WriteNonConsToFlat2Closure_2<T>,
            WriteNonConsToFlat2Closure_3<T>,
            WriteNonConsToFlat2Closure_4<T>,
            WriteNonConsToFlat2Closure_5<T>,
            WriteNonConsToFlat2Closure_6<T>,
            WriteNonConsToFlat2Closure_7<T>,
        >,
    ) -> *mut T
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
        let map = V8HeapCompressionScheme::compress_object((*this).map.base.base.ptr());
        if map <= UniqueMapRangeOfStringType::SEQ_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return WriteNonConsToFlat2Closure::<T>::call(
                    dispatcher as *const WriteNonConsToFlat2Closure<T>,
                    unchecked_cast_2(string),
                );
            } else {
                return WriteNonConsToFlat2Closure_2::<T>::call(
                    (dispatcher as *const u8).add(size_of::<WriteNonConsToFlat2Closure<T>>())
                        as *const WriteNonConsToFlat2Closure_2<T>,
                    unchecked_cast_2(string),
                );
            }
        }
        if map <= UniqueMapRangeOfStringType::EXTERNAL_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return WriteNonConsToFlat2Closure_3::<T>::call(
                    (dispatcher as *const u8).add(80) as *const WriteNonConsToFlat2Closure_3<T>,
                    unchecked_cast_2(string),
                );
            } else {
                return WriteNonConsToFlat2Closure_4::<T>::call(
                    (dispatcher as *const u8).add(104) as *const WriteNonConsToFlat2Closure_4<T>,
                    unchecked_cast_2(string),
                );
            }
        }
        if map <= UniqueMapRangeOfStringType::CONS_STRING.second {
            return WriteNonConsToFlat2Closure_7::call(
                dispatcher as *const WriteNonConsToFlat2Closure_7<T>,
                unchecked_cast_2(string),
            );
        }
        if map <= UniqueMapRangeOfStringType::SLICED_STRING.second {
            return WriteNonConsToFlat2Closure_5::<T>::call(
                (dispatcher as *const u8).add(128) as *const WriteNonConsToFlat2Closure_5<T>,
                unchecked_cast_2(string),
            );
        }
        if map <= UniqueMapRangeOfStringType::THIN_STRING.second {
            return WriteNonConsToFlat2Closure_6::<T>::call(
                (dispatcher as *const u8).add(168) as *const WriteNonConsToFlat2Closure_6<T>,
                unchecked_cast_2(string),
            );
        }
        if !try_report_unreachable(string, (*this).map) {
            return WriteNonConsToFlat2Closure::<T>::call(
                dispatcher as *const WriteNonConsToFlat2Closure<T>,
                unchecked_cast_read_only(get_read_only_roots().empty_string()),
            );
        }
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dispatch_to_specific_type_is_fast_key_closure(
        this: *const Self,
        string: Tagged<String>,
        dispatcher: *mut Overload255<IsFastKeyClosure, IsFastKeyClosure_3>,
    ) -> bool {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // DCHECK(IsValidFor(string));
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::compress_object((*this).map.base.base.ptr());
        if map <= UniqueMapRangeOfStringType::SEQ_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return IsFastKeyClosure::call(dispatcher as *const IsFastKeyClosure, unchecked_cast_2(string));
            } else {
                return IsFastKeyClosure_2::call(
                    dispatcher as *const IsFastKeyClosure_2,
                    Tagged::from_tagged(unchecked_cast_2::<_, Tagged<SeqTwoByteString>>(string)),
                );
            }
        }
        if map <= UniqueMapRangeOfStringType::EXTERNAL_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return IsFastKeyClosure_3::call(
                    rt::base_after::<IsFastKeyClosure, _, _>(dispatcher),
                    unchecked_cast_2(string),
                );
            } else {
                return IsFastKeyClosure_2::call(
                    dispatcher as *const IsFastKeyClosure_2,
                    Tagged::from_tagged(unchecked_cast_2::<_, Tagged<ExternalTwoByteString>>(string)),
                );
            }
        }
        if map <= UniqueMapRangeOfStringType::CONS_STRING.second {
            return IsFastKeyClosure_2::call(
                dispatcher as *const IsFastKeyClosure_2,
                Tagged::from_tagged(unchecked_cast_2::<_, Tagged<ConsString>>(string)),
            );
        }
        if map <= UniqueMapRangeOfStringType::SLICED_STRING.second {
            return IsFastKeyClosure_2::call(
                dispatcher as *const IsFastKeyClosure_2,
                Tagged::from_tagged(unchecked_cast_2::<_, Tagged<SlicedString>>(string)),
            );
        }
        if map <= UniqueMapRangeOfStringType::THIN_STRING.second {
            return IsFastKeyClosure_2::call(
                dispatcher as *const IsFastKeyClosure_2,
                Tagged::from_tagged(unchecked_cast_2::<_, Tagged<ThinString>>(string)),
            );
        }
        if !try_report_unreachable(string, (*this).map) {
            return IsFastKeyClosure::call(
                dispatcher as *const IsFastKeyClosure,
                unchecked_cast_read_only(get_read_only_roots().empty_string()),
            );
        }
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dispatch_to_specific_type_try_get_flat_content_from_direct_string_closure(
        ret: *mut OptionalFlatContent,
        this: *const Self,
        string: Tagged<String>,
        dispatcher: *mut OverloadTryGetFlatContentFromDirectStringClosure,
    ) {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // DCHECK(IsValidFor(string));
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::compress_object((*this).map.base.base.ptr());
        if map <= UniqueMapRangeOfStringType::SEQ_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                *ret = {
                    let mut t = rt::room!(FlatContent);
                    StringTryGetFlatContentFromDirectStringClosure::call(
                        &raw mut t,
                        dispatcher as *const StringTryGetFlatContentFromDirectStringClosure,
                        unchecked_cast_2(string),
                    );
                    OptionalFlatContent::from_value_flat_content(&raw mut t)
                };
                return;
            } else {
                *ret = {
                    let mut t = rt::room!(FlatContent);
                    StringTryGetFlatContentFromDirectStringClosure_3::call(
                        &raw mut t,
                        (dispatcher as *const u8).add(size_of::<StringTryGetFlatContentFromDirectStringClosure>())
                            as *const StringTryGetFlatContentFromDirectStringClosure_3,
                        unchecked_cast_2(string),
                    );
                    OptionalFlatContent::from_value_flat_content(&raw mut t)
                };
                return;
            }
        }
        if map <= UniqueMapRangeOfStringType::EXTERNAL_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                *ret = {
                    let mut t = rt::room!(FlatContent);
                    StringTryGetFlatContentFromDirectStringClosure_4::call(
                        &raw mut t,
                        (dispatcher as *const u8).add(64) as *const StringTryGetFlatContentFromDirectStringClosure_4,
                        unchecked_cast_2(string),
                    );
                    OptionalFlatContent::from_value_flat_content(&raw mut t)
                };
                return;
            } else {
                *ret = {
                    let mut t = rt::room!(FlatContent);
                    StringTryGetFlatContentFromDirectStringClosure_5::call(
                        &raw mut t,
                        (dispatcher as *const u8).add(88) as *const StringTryGetFlatContentFromDirectStringClosure_5,
                        unchecked_cast_2(string),
                    );
                    OptionalFlatContent::from_value_flat_content(&raw mut t)
                };
                return;
            }
        }
        if map <= UniqueMapRangeOfStringType::CONS_STRING.second {
            *ret = OptionalFlatContent::from_nullopt_t(StringTryGetFlatContentFromDirectStringClosure_2::call(
                dispatcher as *const StringTryGetFlatContentFromDirectStringClosure_2,
                Tagged::from_tagged(unchecked_cast_2::<_, Tagged<ConsString>>(string)),
            ));
            return;
        }
        if map <= UniqueMapRangeOfStringType::SLICED_STRING.second {
            *ret = OptionalFlatContent::from_nullopt_t(StringTryGetFlatContentFromDirectStringClosure_2::call(
                dispatcher as *const StringTryGetFlatContentFromDirectStringClosure_2,
                Tagged::from_tagged(unchecked_cast_2::<_, Tagged<SlicedString>>(string)),
            ));
            return;
        }
        if map <= UniqueMapRangeOfStringType::THIN_STRING.second {
            *ret = OptionalFlatContent::from_nullopt_t(StringTryGetFlatContentFromDirectStringClosure_2::call(
                dispatcher as *const StringTryGetFlatContentFromDirectStringClosure_2,
                Tagged::from_tagged(unchecked_cast_2::<_, Tagged<ThinString>>(string)),
            ));
            return;
        }
        if !try_report_unreachable(string, (*this).map) {
            *ret = {
                let mut t = rt::room!(FlatContent);
                StringTryGetFlatContentFromDirectStringClosure::call(
                    &raw mut t,
                    dispatcher as *const StringTryGetFlatContentFromDirectStringClosure,
                    unchecked_cast_read_only(get_read_only_roots().empty_string()),
                );
                OptionalFlatContent::from_value_flat_content(&raw mut t)
            };
            return;
        }
        unreachable!()
    }

    #[inline(always)]
    pub unsafe fn dispatch_to_specific_type_address_of_character_at_closure(
        this: *const Self,
        string: Tagged<String>,
        dispatcher: *mut OverloadAddressOfCharacterAtClosure,
    ) -> *const u8 {
        // Figure out a common return type from the possible dispatcher overloads.
        // The following code inlines the dispatcher calls with V8_INLINE_STATEMENT.
        // This is so that this behaves, as far as the caller is concerned, like an
        // inlined type switch.
        // DCHECK(IsValidFor(string));
        // Check the string map ranges in dense increasing order, to avoid needing
        // to subtract away the lower bound. Don't use the InstanceTypeChecker::IsFoo
        // helpers, because clang doesn't realise it can avoid the subtraction.
        let map = V8HeapCompressionScheme::compress_object((*this).map.base.base.ptr());
        if map <= UniqueMapRangeOfStringType::SEQ_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return StringAddressOfCharacterAtClosure::call(
                    dispatcher as *const StringAddressOfCharacterAtClosure,
                    unchecked_cast_2(string),
                );
            } else {
                return StringAddressOfCharacterAtClosure_3::call(
                    rt::base_after::<StringAddressOfCharacterAtClosure, _, _>(dispatcher),
                    unchecked_cast_2(string),
                );
            }
        }
        if map <= UniqueMapRangeOfStringType::EXTERNAL_STRING.second {
            if (map & STRING_MAP_ENCODING_MASK) == ONE_BYTE_STRING_MAP_BIT {
                return StringAddressOfCharacterAtClosure_4::call(
                    &raw const (*dispatcher).base_closure__,
                    unchecked_cast_2(string),
                );
            } else {
                return StringAddressOfCharacterAtClosure_5::call(
                    &raw const (*dispatcher).base_closure___,
                    unchecked_cast_2(string),
                );
            }
        }
        if map <= UniqueMapRangeOfStringType::CONS_STRING.second {
            return StringAddressOfCharacterAtClosure_2::call(
                dispatcher as *const StringAddressOfCharacterAtClosure_2,
                Tagged::from_tagged(unchecked_cast_2::<_, Tagged<ConsString>>(string)),
            );
        }
        if map <= UniqueMapRangeOfStringType::SLICED_STRING.second {
            return StringAddressOfCharacterAtClosure_2::call(
                dispatcher as *const StringAddressOfCharacterAtClosure_2,
                Tagged::from_tagged(unchecked_cast_2::<_, Tagged<SlicedString>>(string)),
            );
        }
        if map <= UniqueMapRangeOfStringType::THIN_STRING.second {
            return StringAddressOfCharacterAtClosure_2::call(
                dispatcher as *const StringAddressOfCharacterAtClosure_2,
                Tagged::from_tagged(unchecked_cast_2::<_, Tagged<ThinString>>(string)),
            );
        }
        if !try_report_unreachable(string, (*this).map) {
            return StringAddressOfCharacterAtClosure::call(
                dispatcher as *const StringAddressOfCharacterAtClosure,
                unchecked_cast_read_only(get_read_only_roots().empty_string()),
            );
        }
        unreachable!()
    }
}

pub trait CallWithValue: Sized {
    unsafe fn call(this: *const Self, s: Tagged<SeqOneByteString>) -> Tagged<ConsString>;
}

pub trait CallWithValueSeqTwoByteString: Sized {
    unsafe fn call(this: *const Self, s: Tagged<SeqTwoByteString>) -> Tagged<ConsString>;
}

pub trait CallWithValueExternalOneByteString: Sized {
    unsafe fn call(this: *const Self, s: Tagged<ExternalOneByteString>) -> Tagged<ConsString>;
}

pub trait CallWithValueExternalTwoByteString: Sized {
    unsafe fn call(this: *const Self, s: Tagged<ExternalTwoByteString>) -> Tagged<ConsString>;
}

pub trait Call: Sized {
    unsafe fn call(this: *const Self, cons_string: Tagged<ConsString>) -> bool;
}

rt::forward!(StringShape as DispatchToSpecificType<GetImplClosure, i32>: dispatch_to_specific_type(this: *const Self, string: Tagged<String>, dispatcher: *mut GetImplClosure) -> i32 = Self::dispatch_to_specific_type_get_impl_closure);

impl<T: Copy>
    DispatchToSpecificType<
        OverloadSerializeJSPrimitiveWrapperClosure<
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7<T>,
        >,
        FastJsonStringifierResult,
    > for StringShape
where
    OutBuffer<T>: AppendCharacter<i8>,
    *mut T: CopyChars<u8>,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure<T>: CallWithStr,
    FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<T>: CallWithStrExternalTwoByteString,
{
    #[inline(always)]
    unsafe fn dispatch_to_specific_type(
        this: *const Self,
        string: Tagged<String>,
        dispatcher: *mut OverloadSerializeJSPrimitiveWrapperClosure<
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_3<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_4<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_2<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_5<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_6<T>,
            FastJsonStringifierSerializeJSPrimitiveWrapperClosure_7<T>,
        >,
    ) -> FastJsonStringifierResult {
        StringShape::dispatch_to_specific_type_serialize_js_primitive_wrapper_closure::<T>(this, string, dispatcher)
    }
}

rt::forward!(StringShape as DispatchToSpecificType<Overload255<IsFastKeyClosure, IsFastKeyClosure_3>, bool>: dispatch_to_specific_type(this: *const Self, string: Tagged<String>, dispatcher: *mut Overload255<IsFastKeyClosure, IsFastKeyClosure_3>) -> bool = Self::dispatch_to_specific_type_is_fast_key_closure);

impl<T: Copy, U: Copy>
    DispatchToSpecificType<
        Overload<
            StringVisitFlatClosure<T, U>,
            StringVisitFlatClosure_2<T, U>,
            StringVisitFlatClosure_3<T, U>,
            StringVisitFlatClosure_4<T, U>,
            StringVisitFlatClosure_5<T>,
            StringVisitFlatClosure_6<T>,
            StringVisitFlatClosure_7<T>,
        >,
        optional<Tagged<ConsString>>,
    > for StringShape
where
    StringVisitFlatClosure<T, U>: CallWithValue,
    StringVisitFlatClosure_2<T, U>: CallWithValueSeqTwoByteString,
    StringVisitFlatClosure_3<T, U>: CallWithValueExternalOneByteString,
    StringVisitFlatClosure_4<T, U>: CallWithValueExternalTwoByteString,
{
    #[inline(always)]
    unsafe fn dispatch_to_specific_type(
        this: *const Self,
        string: Tagged<String>,
        dispatcher: *mut Overload<
            StringVisitFlatClosure<T, U>,
            StringVisitFlatClosure_2<T, U>,
            StringVisitFlatClosure_3<T, U>,
            StringVisitFlatClosure_4<T, U>,
            StringVisitFlatClosure_5<T>,
            StringVisitFlatClosure_6<T>,
            StringVisitFlatClosure_7<T>,
        >,
    ) -> optional<Tagged<ConsString>> {
        StringShape::dispatch_to_specific_type_visit_flat_closure::<T, U>(this, string, dispatcher)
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
        optional<bool>,
    > for StringShape
where
    *const u8: CompareCharsEqual<T>,
    *const u16: CompareCharsEqual<T>,
{
    #[inline(always)]
    unsafe fn dispatch_to_specific_type(
        this: *const Self,
        string: Tagged<String>,
        dispatcher: *mut Overload_2<
            StringIsEqualToImplClosure<N, T>,
            StringIsEqualToImplClosure_2<N, T>,
            StringIsEqualToImplClosure_3<N, T>,
            StringIsEqualToImplClosure_4<N, T>,
            StringIsEqualToImplClosure_5<N, T>,
            StringIsEqualToImplClosure_6<N, T>,
            StringIsEqualToImplClosure_7<N, T>,
        >,
    ) -> optional<bool> {
        StringShape::dispatch_to_specific_type::<N, T>(this, string, dispatcher)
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
        this: *const Self,
        string: Tagged<String>,
        dispatcher: *mut Overload_2<
            StringWriteToFlatClosure_2<T>,
            StringWriteToFlatClosure_3<T>,
            StringWriteToFlatClosure_4<T>,
            StringWriteToFlatClosure_5<T>,
            StringWriteToFlatClosure<T>,
            StringWriteToFlatClosure_6<T>,
            StringWriteToFlatClosure_7<T>,
        >,
    ) -> bool {
        StringShape::dispatch_to_specific_type_write_to_flat_closure::<T>(this, string, dispatcher)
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
    unsafe fn dispatch_to_specific_type(
        this: *const StringShape,
        string: Tagged<String>,
        dispatcher: *mut TDispatcher,
    ) -> T;
}

impl String {
    /// Run different behavior for each concrete string class type, to a
    /// dispatcher which is overloaded on that class.
    #[inline(always)]
    pub unsafe fn dispatch_to_specific_type<TDispatcher: Copy, T: Copy>(
        this: *const Self,
        dispatcher: *mut TDispatcher,
    ) -> T
    where
        StringShape: DispatchToSpecificType<TDispatcher, T>,
    {
        <StringShape as DispatchToSpecificType<TDispatcher, T>>::dispatch_to_specific_type(
            &StringShape::new(Tagged::from_ptr(this)),
            Tagged::from_ptr(this),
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
        this: *const Self,
        str_: ConstVector<Char>,
        isolate: *mut Isolate,
    ) -> bool
    where
        *const u8: CompareCharsEqual<Char>,
        *const u16: CompareCharsEqual<Char>,
    {
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(this));
        rt::temp!(t, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::not_needed(t.p());
        Self::is_equal_to_impl::<EQ_TYPE, _>(this, str_, t.live())
    }

    /// Check if this string matches the given vector of characters, either as a
    /// whole string or just a prefix.
    ///
    /// This is main-thread only, like the Isolate* overload, but additionally
    /// computes the PtrComprCageBase for is_equal_to_impl.
    #[inline]
    pub unsafe fn is_equal_to<const EQ_TYPE: i32, Char: Copy>(this: *const Self, str_: ConstVector<Char>) -> bool
    where
        *const u8: CompareCharsEqual<Char>,
        *const u16: CompareCharsEqual<Char>,
    {
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(this));
        rt::temp!(t, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::not_needed(t.p());
        Self::is_equal_to_impl::<EQ_TYPE, _>(this, str_, t.live())
    }

    /// Convenience method for the above using std::string_view instead.
    #[inline]
    pub unsafe fn is_equal_to_string_view<const EQ_TYPE: i32>(this: *const Self, str_: string_view) -> bool {
        Self::is_equal_to::<EQ_TYPE, _>(this, ConstVector::with_data(str_.data(), str_.size()))
    }

    /// Check if this string matches the given vector of characters, either as a
    /// whole string or just a prefix.
    ///
    /// The LocalIsolate is passed to provide access to the string access lock,
    /// which is taken when reading the string's contents on a background thread.
    #[inline]
    pub unsafe fn is_equal_to_with_isolate_local_isolate<const EQ_TYPE: i32, Char: Copy>(
        this: *const Self,
        str_: ConstVector<Char>,
        isolate: *mut LocalIsolate,
    ) -> bool
    where
        *const u8: CompareCharsEqual<Char>,
        *const u16: CompareCharsEqual<Char>,
    {
        rt::object!(access_guard = SharedStringAccessGuardIfNeeded::construct(isolate));
        Self::is_equal_to_impl::<EQ_TYPE, _>(this, str_, access_guard)
    }

    /// Implementation of the IsEqualTo() public methods. Do not use directly.
    #[inline(always)]
    pub unsafe fn is_equal_to_impl<const EQ_TYPE: i32, Char: Copy>(
        this: *const Self,
        mut str_: ConstVector<Char>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool
    where
        *const u8: CompareCharsEqual<Char>,
        *const u16: CompareCharsEqual<Char>,
    {
        let mut len = str_.size();
        match EqualityType::from_raw(EQ_TYPE) {
            EqualityType::WholeString => {
                if Self::length(this) as usize != len {
                    return false;
                }
            }
            EqualityType::Prefix => {
                if (Self::length(this) as usize) < len {
                    return false;
                }
            }
            // DCHECK_EQ(length(), len);
            EqualityType::NoLengthCheck => {}
        }
        let mut no_gc = DisallowGarbageCollection::new();
        let mut slice_offset: u32 = 0;
        let mut string = Tagged::from_ptr(this);
        let mut data = str_.data();
        loop {
            let mut ret_: optional<bool> = {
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
                Self::dispatch_to_specific_type::<
                    Overload_2<
                        StringIsEqualToImplClosure<EQ_TYPE, Char>,
                        StringIsEqualToImplClosure_2<EQ_TYPE, Char>,
                        StringIsEqualToImplClosure_3<EQ_TYPE, Char>,
                        StringIsEqualToImplClosure_4<EQ_TYPE, Char>,
                        StringIsEqualToImplClosure_5<EQ_TYPE, Char>,
                        StringIsEqualToImplClosure_6<EQ_TYPE, Char>,
                        StringIsEqualToImplClosure_7<EQ_TYPE, Char>,
                    >,
                    _,
                >(string.arrow(), {
                    Overload_2::construct(
                        &raw mut t,
                        StringIsEqualToImplClosure::<EQ_TYPE, Char> {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        StringIsEqualToImplClosure_2::<EQ_TYPE, Char> {
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        StringIsEqualToImplClosure_3::<EQ_TYPE, Char> {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        StringIsEqualToImplClosure_4::<EQ_TYPE, Char> {
                            slice_offset: &raw mut slice_offset,
                            data: &raw mut data,
                            len: &raw mut len,
                        },
                        StringIsEqualToImplClosure_5::<EQ_TYPE, Char> {
                            slice_offset: &raw mut slice_offset,
                            string: &raw mut string,
                            _of: PhantomData,
                        },
                        StringIsEqualToImplClosure_6::<EQ_TYPE, Char> { str_: &raw mut str_, access_guard },
                        StringIsEqualToImplClosure_7::<EQ_TYPE, Char> { string: &raw mut string, _of: PhantomData },
                    );
                    &raw mut t
                })
            };
            if ret_.to_bool() {
                return *optional::value_mut(&raw mut ret_);
            }
        }
    }

    /// Out-of-line is_equal_to_impl for ConsString.
    #[inline(never)]
    pub unsafe fn is_cons_string_equal_to_impl<Char: Copy>(
        string: Tagged<ConsString>,
        str_: ConstVector<Char>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool
    where
        *const u8: CompareCharsEqual<Char>,
        *const u16: CompareCharsEqual<Char>,
    {
        // Already checked the len in is_equal_to_impl. Check GE rather than EQ in case
        // this is a prefix check.
        // DCHECK_GE(string->length(), str.size());
        rt::local!(
            iter = ConsStringIterator::construct_with_cons_string(
                cast::<ConsString, ConsString, _, Tagged<ConsString>>(string),
                0
            )
        );
        let mut remaining_str = str_;
        let mut offset: u32 = 0;
        let mut segment = ConsStringIterator::next(iter, &raw mut offset);
        while !segment.base.is_null() {
            // We create the iterator without an offset, so we should never have a
            // per-segment offset.
            // DCHECK_EQ(offset, 0);
            // Compare the individual segment against the appropriate subvector of the
            // remaining string.
            let len = (Self::length(segment.arrow()) as usize).min(remaining_str.size());
            let sub_str = remaining_str.sub_vector(0, len);
            if !Self::is_equal_to_impl::<{ EqualityType::NoLengthCheck as i32 }, _>(
                segment.arrow(),
                sub_str,
                access_guard,
            ) {
                return false;
            }
            ConstVector::add_assign(&raw mut remaining_str, len);
            if remaining_str.empty() {
                break;
            }
            segment = ConsStringIterator::next(iter, &raw mut offset);
        }
        // DCHECK_EQ(remaining_str.data(), str.end());
        // DCHECK_EQ(remaining_str.size(), 0);
        true
    }

    /// Get chars from sequential or external strings.
    #[inline]
    pub unsafe fn get_direct_string_chars<Char: Copy, T: Copy, U: Copy>(
        this: *const Self,
        no_gc: *const DisallowGarbageCollection,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> *const Char
    where
        T: json_stringifier::GetChars<Char>,
        U: GetChars<Char>,
    {
        Self::get_direct_string_chars_string_shape::<Char, T, U>(
            this,
            StringShape::new(Tagged::from_ptr(this)),
            *no_gc,
            access_guard,
        )
    }

    /// Get chars from sequential or external strings. For callers that already
    /// have this string's shape at hand, avoiding a redundant map load.
    #[inline]
    pub unsafe fn get_direct_string_chars_string_shape<Char: Copy, T: Copy, U: Copy>(
        this: *const Self,
        shape: StringShape,
        no_gc: DisallowGarbageCollection,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> *const Char
    where
        T: json_stringifier::GetChars<Char>,
        U: GetChars<Char>,
    {
        // DCHECK(shape.IsValidFor(this));
        // DCHECK(shape.is_direct());
        if shape.is_external() {
            <T as json_stringifier::GetChars<Char>>::get_chars(
                cast_ptr::<T, _, Tagged<Self>>(this, SourceLocation::current_if_debug()).arrow(),
            )
        } else {
            <U as GetChars<Char>>::get_chars(
                cast_ptr::<U, _, Tagged<Self>>(this, SourceLocation::current_if_debug()).arrow(),
                no_gc,
                access_guard,
            )
        }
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
    pub unsafe fn flatten_isolate_cons_string<T: Copy, U: Copy>(
        isolate: *mut Isolate,
        string: T,
        allocation: AllocationType,
    ) -> U
    where
        T: Deref<Tagged<ConsString>> + UncheckedCast<T, ConsString, ConsString>,
        U: api::New<T, ConsString> + compiler::New<Tagged<Self>, *mut Isolate>,
        Self: SlowFlatten<T, U>,
    {
        let mut s = <Tagged<Self>>::from_tagged(<T as Deref<Tagged<ConsString>>>::deref(string));
        let mut shape = StringShape::new(s);
        // Shortcut already-flat strings.
        if shape.is_direct() {
            return <U as api::New<T, ConsString>>::new(string);
        }
        if shape.is_cons() {
            // DCHECK(!HeapLayout::in_any_shared_space(s));
            let cons = cast::<ConsString, Self, Tagged<Self>, Tagged<ConsString>>(s);
            if !ConsString::is_flat(cons.arrow()) {
                // DCHECK_EQ(*string, s);
                let result = <Self as SlowFlatten<T, U>>::slow_flatten(
                    isolate,
                    cast::<ConsString, ConsString, _, T>(string),
                    allocation,
                );
                // DCHECK(result->is_flat());
                // DCHECK(string->is_flat());  // In-place flattened.
                return result;
            }
            s = ConsString::first(cons.arrow());
            shape = StringShape::new(s);
        }
        if shape.is_thin() {
            <Tagged<Self>>::assign::<InternalizedString, Tagged<InternalizedString>>(
                &raw mut s,
                ThinString::actual(cast::<ThinString, Self, Tagged<Self>, Tagged<ThinString>>(s).arrow()),
            );
            // DCHECK(!is_cons_string(s));
        }
        // DCHECK(s->is_flat());
        // DCHECK(string->is_flat());  // In-place flattened.
        <U as compiler::New<Tagged<Self>, *mut Isolate>>::new(s, isolate)
    }

    #[inline(always)]
    pub unsafe fn flatten_isolate<T: Copy, U: Copy>(isolate: *mut Isolate, string: T, allocation: AllocationType) -> T
    where
        T: Deref<Tagged<Self>> + UncheckedCast<U, ConsString, Self> + compiler::New<Tagged<Self>, *mut Isolate>,
        Self: SlowFlatten<U, T>,
    {
        let mut s = <T as Deref<Tagged<Self>>>::deref(string);
        let mut shape = StringShape::new(s);
        // Shortcut already-flat strings.
        if shape.is_direct() {
            return string;
        }
        if shape.is_cons() {
            // DCHECK(!HeapLayout::in_any_shared_space(s));
            let cons = cast::<ConsString, Self, Tagged<Self>, Tagged<ConsString>>(s);
            if !ConsString::is_flat(cons.arrow()) {
                // DCHECK_EQ(*string, s);
                let result = <Self as SlowFlatten<U, T>>::slow_flatten(
                    isolate,
                    cast::<ConsString, Self, T, U>(string),
                    allocation,
                );
                // DCHECK(result->is_flat());
                // DCHECK(string->is_flat());  // In-place flattened.
                return result;
            }
            s = ConsString::first(cons.arrow());
            shape = StringShape::new(s);
        }
        if shape.is_thin() {
            Tagged::assign::<InternalizedString, _>(
                &raw mut s,
                ThinString::actual(cast::<ThinString, Self, Tagged<Self>, Tagged<ThinString>>(s).arrow()),
            );
            // DCHECK(!is_cons_string(s));
        }
        // DCHECK(s->is_flat());
        // DCHECK(string->is_flat());  // In-place flattened.
        <T as compiler::New<Tagged<Self>, *mut Isolate>>::new(s, isolate)
    }

    #[inline]
    pub unsafe fn visit_flat_visitor<Visitor: Copy>(
        mut visitor: *mut Visitor,
        mut string: Tagged<Self>,
        offset: u32,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> Tagged<ConsString>
    where
        Visitor: VisitOneByteString + VisitTwoByteString,
    {
        let mut no_gc = DisallowGarbageCollection::new();
        let mut slice_offset = offset;
        let length = Self::length(string.arrow());
        // DCHECK_LE(offset, length);
        loop {
            let mut ret_: optional<Tagged<ConsString>> = {
                let mut t = rt::room::<
                    Overload<
                        StringVisitFlatClosure<Visitor>,
                        StringVisitFlatClosure_2<Visitor>,
                        StringVisitFlatClosure_3<Visitor>,
                        StringVisitFlatClosure_4<Visitor>,
                        StringVisitFlatClosure_5<Visitor>,
                        StringVisitFlatClosure_6<Visitor>,
                        StringVisitFlatClosure_7<Visitor>,
                    >,
                >();
                Self::dispatch_to_specific_type::<
                    Overload<
                        StringVisitFlatClosure<Visitor>,
                        StringVisitFlatClosure_2<Visitor>,
                        StringVisitFlatClosure_3<Visitor>,
                        StringVisitFlatClosure_4<Visitor>,
                        StringVisitFlatClosure_5<Visitor>,
                        StringVisitFlatClosure_6<Visitor>,
                        StringVisitFlatClosure_7<Visitor>,
                    >,
                    optional<Tagged<ConsString>>,
                >(string.arrow(), {
                    Overload::construct(
                        &raw mut t,
                        StringVisitFlatClosure::<Visitor, *const u32> {
                            visitor: &raw mut visitor,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw const offset,
                        },
                        StringVisitFlatClosure_2::<Visitor, *const u32> {
                            visitor: &raw mut visitor,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw const offset,
                        },
                        StringVisitFlatClosure_3::<Visitor, *const u32> {
                            visitor: &raw mut visitor,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw const offset,
                        },
                        StringVisitFlatClosure_4::<Visitor, *const u32> {
                            visitor: &raw mut visitor,
                            slice_offset: &raw mut slice_offset,
                            length: &raw const length,
                            offset: &raw const offset,
                        },
                        StringVisitFlatClosure_5::<Visitor> {
                            slice_offset: &raw mut slice_offset,
                            string: &raw mut string,
                            _of: PhantomData,
                        },
                        StringVisitFlatClosure_6::<Visitor> { string: &raw mut string, _of: PhantomData },
                        StringVisitFlatClosure_7::<Visitor> { _empty: 0, _of: PhantomData },
                    );
                    &raw mut t
                })
            };
            if ret_.to_bool() {
                return *optional::value_mut(&raw mut ret_);
            }
        }
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Externalization.
    pub unsafe fn mark_for_externalization_during_gc<T: Copy, const N: bool>(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut T,
    ) -> bool {
        let mut raw_hash = Name::raw_hash_field_with_acquire_load_tag(this as *const Name, ACQUIRE_LOAD);
        if Name::is_external_forwarding_index(raw_hash) {
            return false;
        }
        if Name::is_internalized_forwarding_index(raw_hash) {
            let forwarding_index =
                BitField::<u32, 4, 28, u32>::decode::<{ BIT_FIELD_MASK_4 }, { BIT_FIELD_SHIFT_4 }>(raw_hash) as i32;
            if !StringForwardingTable::try_update_external_resource::<_, N>(
                Isolate::string_forwarding_table(isolate),
                forwarding_index,
                resource,
            ) {
                // The external resource was concurrently updated by another thread.
                return false;
            }
            ExternalStringResourceBase::unaccount(
                resource as *mut ExternalStringResourceBase,
                isolate as *mut v8_isolate::Isolate,
            );
            raw_hash = <BitField<bool, 3, 1>>::update::<{ <BitField<bool, 3, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_3 }, 0>(
                raw_hash, true,
            );
            Name::set_raw_hash_field_with_release_store_tag(this as *mut Name, raw_hash, RELEASE_STORE);
            return true;
        }
        // We need to store the hash in the forwarding table, as all non-external
        // shared strings are in-place internalizable. In case the string gets
        // internalized, we have to ensure that we can get the hash from the
        // forwarding table to satisfy the invariant that all internalized strings
        // have a computed hash value.
        if !Name::is_hash_field_computed(raw_hash) {
            raw_hash = Name::ensure_raw_hash(this as *mut Name);
        }
        // DCHECK(is_hash_field_computed(raw_hash));
        ExternalStringResourceBase::unaccount(
            resource as *mut ExternalStringResourceBase,
            isolate as *mut v8_isolate::Isolate,
        );
        let forwarding_index = StringForwardingTable::add_external_resource_and_hash::<_, N>(
            Isolate::string_forwarding_table(isolate),
            Tagged::from_ptr(this),
            resource,
            raw_hash,
        );
        Name::set_raw_hash_field_with_release_store_tag(
            this as *mut Name,
            Name::create_external_forwarding_index(forwarding_index as u32),
            RELEASE_STORE,
        );
        true
    }

    /// TODO(crbug.com/40096219): Unreachable, see supports_externalization().
    pub unsafe fn make_external_during_gc<T: Copy, const N: bool, U: Copy>(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut T,
    ) where
        *mut Isolate: ComputeExternalStringMap<N>,
    {
        // DCHECK_NE(isolate->heap()->gc_state(), Heap::NOT_IN_GC);
        let size = HeapObject::size(&raw const (*this).base.base.base); // Byte size of the original string.
        // DCHECK_GE(size, sizeof(UncachedExternalString));
        // Morph the string to an external string by replacing the map and
        // reinitializing the fields.  This won't work if the space the existing
        // string occupies is too small for a regular external string.  Instead, we
        // resort to an uncached external string instead, omitting the field caching
        // the address of the backing store.  When we encounter uncached external
        // strings in generated code, we need to bailout to runtime.
        let new_map = <*mut Isolate as ComputeExternalStringMap<N>>::compute_external_string_map(
            isolate,
            Tagged::from_ptr(this),
            size,
        );
        // Byte size of the external String object.
        let new_size = HeapObject::size_from_map(&raw const (*this).base.base.base, new_map);
        // Shared strings are never indirect.
        // DCHECK(!StringShape(this).is_indirect());
        if !HeapLayout::in_any_large_space(TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base)) {
            Heap::notify_object_size_change(
                Isolate::heap_mut(isolate),
                TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
                size,
                new_size,
                ClearRecordedSlots::new(false),
            );
        }
        // The pointer table slots must be initialized before the new map is
        // installed. Otherwise, a GC marking thread may see the new map before the
        // slots are initialized and attempt to mark the (invalid) table entries as
        // alive.
        ExternalString::init_pointer_table_fields_during_externalization(this as *mut ExternalString, new_map, isolate);
        // This is run during GC when no sweeping is running, so updating the map can
        // be relaxed.
        HeapObject::set_map_no_write_barrier(&raw mut (*this).base.base.base, isolate, new_map);
        let wrapper = ExternalStringResourceWrapper::make(isolate);
        ExternalStringResourceWrapper::set_resource(wrapper, resource as *mut ExternalStringResourceBase);
        let self_ = cast_ptr::<U, _, Tagged<Self>>(this, SourceLocation::current_if_debug());
        ExternalString::set_resource_wrapper(self_.arrow() as *mut ExternalString, isolate, wrapper);
        Heap::register_external_string(Isolate::heap_mut(isolate), Tagged::from_ptr(this));
    }

    /// Helper function for flattening strings.
    pub unsafe fn write_to_flat<SinkCharT: Copy>(source: Tagged<Self>, sink: *mut SinkCharT, start: u32, length: u32)
    where
        *mut SinkCharT: CopyChars<u8> + CopyChars<u16>,
        StringWriteToFlatClosure<SinkCharT>: Call,
    {
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(source));
        {
            rt::temp!(t, SharedStringAccessGuardIfNeeded);
            SharedStringAccessGuardIfNeeded::not_needed(t.p());
            Self::write_to_flat_with_access_guard(source, sink, start, length, t.live());
        }
    }

    pub unsafe fn write_to_flat_with_access_guard<SinkCharT: Copy>(
        mut source: Tagged<Self>,
        mut sink: *mut SinkCharT,
        mut start: u32,
        mut length: u32,
        access_guard: *const SharedStringAccessGuardIfNeeded,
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
                Self::dispatch_to_specific_type::<
                    Overload_2<
                        StringWriteToFlatClosure_2<SinkCharT>,
                        StringWriteToFlatClosure_3<SinkCharT>,
                        StringWriteToFlatClosure_4<SinkCharT>,
                        StringWriteToFlatClosure_5<SinkCharT>,
                        StringWriteToFlatClosure<SinkCharT>,
                        StringWriteToFlatClosure_6<SinkCharT>,
                        StringWriteToFlatClosure_7<SinkCharT>,
                    >,
                    _,
                >(source.arrow(), {
                    Overload_2::construct(
                        &raw mut t,
                        StringWriteToFlatClosure_2::<SinkCharT> {
                            sink: &raw mut sink,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            start: &raw mut start,
                            length: &raw mut length,
                        },
                        StringWriteToFlatClosure_3::<SinkCharT> {
                            sink: &raw mut sink,
                            no_gc: &raw mut no_gc,
                            access_guard,
                            start: &raw mut start,
                            length: &raw mut length,
                        },
                        StringWriteToFlatClosure_4::<SinkCharT> {
                            sink: &raw mut sink,
                            start: &raw mut start,
                            length: &raw mut length,
                        },
                        StringWriteToFlatClosure_5::<SinkCharT> {
                            sink: &raw mut sink,
                            start: &raw mut start,
                            length: &raw mut length,
                        },
                        StringWriteToFlatClosure::<SinkCharT> {
                            start: &raw mut start,
                            length: &raw mut length,
                            sink: &raw mut sink,
                            access_guard,
                            source: &raw mut source,
                            no_gc: &raw mut no_gc,
                        },
                        StringWriteToFlatClosure_6::<SinkCharT> {
                            source: &raw mut source,
                            start: &raw mut start,
                            _of: PhantomData,
                        },
                        StringWriteToFlatClosure_7::<SinkCharT> { source: &raw mut source, _of: PhantomData },
                    );
                    &raw mut t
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
        dst: *mut SinkCharT,
        src: Tagged<ConsString>,
        src_index: u32,
        length: u32,
        aguard: *const SharedStringAccessGuardIfNeeded,
        no_gc: *const DisallowGarbageCollection,
    ) where
        unique_ptr_2<
            __hash_node<__hash_value_type<usize, *const SinkCharT>, pair<usize, *const SinkCharT>>,
            __hash_node_destructor<
                allocator<__hash_node<__hash_value_type<usize, *const SinkCharT>, pair<usize, *const SinkCharT>>>,
            >,
        >: rt::Destroy,
        *mut SinkCharT: CopyChars<u8> + CopyChars<SinkCharT> + CopyChars<u16>,
    {
        // DCHECK_NE(length, 0);
        // DCHECK(!src->is_flat());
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
        // This way, the stack never grows beyond size 1. Additionally, we elide the
        // stack push for the element that will immediately be processed next.
        // Finally, the iterative algorithm is split into two physically separate
        // loops - the first is optimized for cases when the cons tree contains only
        // sequential one-byte strings. The second handles all other cases
        // generically.
        //
        // Note this implementation is highly tuned. Please don't change anything
        // without watching benchmark scores.

        let mut rdst = dst.offset(length as isize); // Reverse cursor.
        rt::object!(
            SmallVector<Tagged<Self>, 32>,
            stack = <SmallVector<Tagged<Self>, 32>>::construct_with_init::<{ INLINE_SIZE_32 }>(
                initializer_list::of(&[ConsString::first(src.arrow())]),
                rt::zeroed!(allocator<Tagged<Self>>)
            )
        );
        let mut top = ConsString::second(src.arrow());
        rt::scoped!(WriteToFlatRepeatOptimizer<SinkCharT>, ropt = WriteToFlatRepeatOptimizer::<SinkCharT>::new());
        write_to_flat2_impl_wtf_seq_one_byte(&raw mut rdst, &raw mut top, stack, &raw mut ropt, aguard, no_gc);
        write_to_flat2_impl(&raw mut rdst, &raw mut top, stack, &raw mut ropt, aguard, no_gc);
    }

    pub unsafe fn calculate_line_ends<IsolateT: Copy, T: Copy>(
        isolate: *mut IsolateT,
        src: DirectHandle<Self>,
        include_ending_line: bool,
    ) -> Handle<FixedArray>
    where
        Self: CalculateLineEndsVector<IsolateT>,
        FactoryBase<T>: NewFixedArray,
        IsolateT: Factory<T>,
    {
        rt::object!(SmallVector<i32, 32>, line_ends = <Self as CalculateLineEndsVector<IsolateT>>::calculate_line_ends_vector(isolate, src, include_ending_line));
        let line_count = SmallVector::size(line_ends) as i32;
        let array = <FactoryBase<T> as NewFixedArray>::new_fixed_array(
            <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
            line_count as u32,
            AllocationType::Old,
            AllocationHint::new(),
        );
        let raw_array = array.deref();
        for i in 0..line_count {
            <TaggedArrayBase<FixedArray, Object>>::set(
                raw_array.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i as u32,
                Smi::from_int(*SmallVector::index_mut(line_ends, i as usize)),
            );
        }
        array
    }

    #[inline(always)]
    pub unsafe fn dispatch_to_specific_type_try_get_flat_content_from_direct_string_closure(
        ret: *mut OptionalFlatContent,
        this: *const Self,
        dispatcher: *mut OverloadTryGetFlatContentFromDirectStringClosure,
    ) {
        StringShape::dispatch_to_specific_type_try_get_flat_content_from_direct_string_closure(
            ret,
            &StringShape::new(Tagged::from_ptr(this)),
            Tagged::from_ptr(this),
            dispatcher,
        );
    }

    /// Returns whether this string has only one-byte chars, i.e. all of them can
    /// be one-byte encoded.  This might be the case even if the string is
    /// two-byte.  Such strings may appear when the embedder prefers
    /// two-byte external representations even for one-byte data.
    #[inline]
    pub unsafe fn is_one_byte_representation(this: *const Self) -> bool {
        is_one_byte_string_map(HeapObject::map(&raw const (*this).base.base.base))
    }

    #[inline]
    pub unsafe fn is_two_byte_representation(this: *const Self) -> bool {
        is_two_byte_string_map(HeapObject::map(&raw const (*this).base.base.base))
    }

    /// Cons and slices have an encoding flag that may not represent the actual
    /// encoding of the underlying string.  This is taken into account here.
    /// This function is static because that helps it get inlined.
    /// Requires: string.is_flat()
    #[inline]
    pub unsafe fn is_one_byte_representation_underneath(mut string: Tagged<Self>) -> bool {
        loop {
            let type_ = Map::instance_type(HeapObject::map(string.arrow() as *const HeapObject).arrow()) as u32;
            const { assert!((IS_INDIRECT_STRING_MASK & STRING_ENCODING_MASK) == 0) };
            // DCHECK(string->is_flat());
            match type_ & (IS_INDIRECT_STRING_MASK | STRING_ENCODING_MASK) {
                kOneByteStringTag => return true,
                kTwoByteStringTag => return false,
                // Cons, sliced, thin, strings need to go deeper.
                _ => {
                    string = Self::get_underlying(string.arrow());
                }
            }
        }
    }
}

impl FlatStringReader {
    #[inline]
    pub unsafe fn get(this: *const Self, index: u32) -> u32 {
        if (*this).is_one_byte { Self::get_as_u8(this, index) as u32 } else { Self::get_as_u16(this, index) as u32 }
    }

    #[inline]
    pub unsafe fn get_as_u8(this: *const Self, index: u32) -> u8 {
        // DCHECK_EQ(is_one_byte, sizeof(Char) == 1);
        // DCHECK_LT(index, length);
        if size_of::<u8>() == 1 {
            *((*this).start as *const u8).offset(index as isize)
        } else {
            *((*this).start as *const u16).offset(index as isize) as u8
        }
    }

    #[inline]
    pub unsafe fn get_as_u16(this: *const Self, index: u32) -> u16 {
        // DCHECK_EQ(is_one_byte, sizeof(Char) == 1);
        // DCHECK_LT(index, length);
        if size_of::<u16>() == 1 {
            *((*this).start as *const u8).offset(index as isize) as u16
        } else {
            *((*this).start as *const u16).offset(index as isize)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequentialStringKey<Char> {
    pub base: StringTableKey,
    pub chars: ConstVector<Char>,
    pub one_byte_content: optional<bool>,
    pub internalized_string: DirectHandle<InternalizedString>,
}

pub type OneByteStringKey = SequentialStringKey<u8>;

impl OneByteStringKey {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringTableKey::destroy(this as *mut StringTableKey); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, chars: ConstVector<u8>, seed: HashSeed) {
        *(this as *mut StringTableKey) = StringTableKey::new(0, chars.length() as u32);
        (*this).base.vptr = rt::table!(SEQUENTIAL_STRING_KEY_U8_VTABLE);
        (*this).chars = chars;
        (*this).one_byte_content = optional::<bool>::new_bool();
        (*this).internalized_string = DirectHandle::new();
        let raw_hash_field = StringHasher::hash_sequential_string(
            chars.begin(),
            chars.length() as u32,
            seed,
            &raw mut (*this).one_byte_content,
        );
        StringTableKey::set_raw_hash_field(this as *mut StringTableKey, raw_hash_field);
    }

    #[inline]
    pub unsafe fn new(raw_hash_field: i32, chars: ConstVector<u8>, convert: bool) -> Self {
        let mut this = Self {
            base: StringTableKey::new(raw_hash_field as u32, chars.length() as u32),
            chars,
            one_byte_content: optional::from_value(size_of::<u8>() == 1 || convert),
            internalized_string: DirectHandle::new(),
        };
        this.base.vptr = rt::table!(SEQUENTIAL_STRING_KEY_U8_VTABLE);
        this
    }
}

pub type TwoByteStringKey = SequentialStringKey<u16>;

impl TwoByteStringKey {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringTableKey::destroy(this as *mut StringTableKey); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, chars: ConstVector<u16>, seed: HashSeed) {
        *(this as *mut StringTableKey) = StringTableKey::new(0, chars.length() as u32);
        (*this).base.vptr = rt::table!(SEQUENTIAL_STRING_KEY_U16_VTABLE);
        (*this).chars = chars;
        (*this).one_byte_content = optional::<bool>::new_bool();
        (*this).internalized_string = DirectHandle::new();
        let raw_hash_field = StringHasher::hash_sequential_string(
            chars.begin(),
            chars.length() as u32,
            seed,
            &raw mut (*this).one_byte_content,
        );
        StringTableKey::set_raw_hash_field(this as *mut StringTableKey, raw_hash_field);
    }

    #[inline]
    pub unsafe fn new(raw_hash_field: i32, chars: ConstVector<u16>, convert: bool) -> Self {
        let mut this = Self {
            base: StringTableKey::new(raw_hash_field as u32, chars.length() as u32),
            chars,
            one_byte_content: optional::from_value(size_of::<u16>() == 1 || convert),
            internalized_string: DirectHandle::new(),
        };
        this.base.vptr = rt::table!(SEQUENTIAL_STRING_KEY_U16_VTABLE);
        this
    }
}

impl<Char: Copy> SequentialStringKey<Char> {
    #[inline]
    pub unsafe fn is_match<IsolateT: Copy>(this: *mut Self, isolate: *mut IsolateT, s: Tagged<String>) -> bool
    where
        String: IsEqualTo<Char, IsolateT, { EqualityType::NoLengthCheck as i32 }>,
    {
        <String as IsEqualTo<Char, IsolateT, { EqualityType::NoLengthCheck as i32 }>>::is_equal_to(
            s.arrow(),
            (*this).chars,
            isolate,
        )
    }

    #[inline]
    // DCHECK(!internalized_string.is_null());
    pub unsafe fn get_handle_for_insertion(this: *mut Self, isolate: *mut Isolate) -> DirectHandle<InternalizedString> {
        (*this).internalized_string
    }
}

impl OneByteStringKey {
    #[inline]
    pub unsafe fn prepare_for_insertion<IsolateT: Copy, T: Copy>(this: *mut Self, isolate: *mut IsolateT)
    where
        FactoryBase<T>: ReadOnlyRoots + AllocateRawWithImmortalMap + factory_base::Isolate<IsolateT>,
        T: CanAllocateInReadOnlySpace + AllocationTypeForInPlaceInternalizableString,
        Tagged<SeqOneByteString>: modules::Handle<IsolateT, SeqOneByteString>,
        IsolateT: Factory<T>,
    {
        (*this).internalized_string =
            DirectHandle::from_handle(FactoryBase::<T>::new_one_byte_internalized_string::<IsolateT>(
                <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                ConstVector::<u8>::cast_u8((*this).chars),
                StringTableKey::raw_hash_field(this as *const StringTableKey),
            ));
    }
}

impl TwoByteStringKey {
    #[inline]
    pub unsafe fn prepare_for_insertion<IsolateT: Copy, T: Copy>(this: *mut Self, isolate: *mut IsolateT)
    where
        FactoryBase<T>: ReadOnlyRoots + AllocateRawWithImmortalMap + factory_base::Isolate<IsolateT>,
        T: CanAllocateInReadOnlySpace + AllocationTypeForInPlaceInternalizableString,
        Tagged<SeqOneByteString>: modules::Handle<IsolateT, SeqOneByteString>,
        IsolateT: Factory<T>,
        Tagged<SeqTwoByteString>: modules::Handle<IsolateT, SeqTwoByteString>,
    {
        let is_one_byte: bool = if (*this).one_byte_content.base.base.base.base.base.has_value() {
            *optional::deref_mut(&raw mut (*this).one_byte_content)
        } else {
            is_only8_bit((*this).chars.begin(), (*this).chars.length() as u32)
        };
        if is_one_byte {
            (*this).internalized_string = FactoryBase::<T>::new_one_byte_internalized_string_from_two_byte::<IsolateT>(
                <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                ConstVector::<u16>::cast_u16((*this).chars),
                StringTableKey::raw_hash_field(this as *const StringTableKey),
            );
        } else {
            (*this).internalized_string =
                DirectHandle::from_handle(FactoryBase::<T>::new_two_byte_internalized_string::<IsolateT>(
                    <IsolateT as Factory<T>>::factory(isolate) as *mut FactoryBase<T>,
                    ConstVector::<u16>::cast_u16((*this).chars),
                    StringTableKey::raw_hash_field(this as *const StringTableKey),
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
            destroy: OneByteStringKey::destroy,
            delete: |p0| unsafe {
                OneByteStringKey::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_thin_string: |p0| unsafe { StringTableKey::is_thin_string(p0 as *mut StringTableKey) },
            unwrap_thin_string: |p0| unsafe { StringTableKey::unwrap_thin_string(p0 as *mut StringTableKey) },
        },
    },));

pub type TwoByteStringKeyVtable = SequentialStringKeyVtable<u16>;

pub static SEQUENTIAL_STRING_KEY_U16_VTABLE: rt::Const<(rt::VTable<TwoByteStringKeyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TwoByteStringKeyVtable {
            destroy: TwoByteStringKey::destroy,
            delete: |p0| unsafe {
                TwoByteStringKey::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_thin_string: |p0| unsafe { StringTableKey::is_thin_string(p0 as *mut StringTableKey) },
            unwrap_thin_string: |p0| unsafe { StringTableKey::unwrap_thin_string(p0 as *mut StringTableKey) },
        },
    },));

rt::forward!(OneByteStringKey as string_table::New<u8>: new(raw_hash_field: i32, chars: ConstVector<u8>, convert: bool) -> Self = Self::new);
rt::forward!(TwoByteStringKey as string_table::New<u16>: new(raw_hash_field: i32, chars: ConstVector<u16>, convert: bool) -> Self = Self::new);

impl<IsolateT: Copy, Char: Copy> IsMatch<IsolateT> for SequentialStringKey<Char>
where
    String: IsEqualTo<Char, IsolateT, { EqualityType::NoLengthCheck as i32 }>,
{
    #[inline(always)]
    unsafe fn is_match(this: *mut Self, isolate: *mut IsolateT, s: Tagged<String>) -> bool {
        SequentialStringKey::<Char>::is_match::<IsolateT>(this, isolate, s)
    }
}

impl<IsolateT: Copy, T: Copy> PrepareForInsertion_2<IsolateT, T> for OneByteStringKey
where
    FactoryBase<T>: ReadOnlyRoots + AllocateRawWithImmortalMap + factory_base::Isolate<IsolateT>,
    T: CanAllocateInReadOnlySpace + AllocationTypeForInPlaceInternalizableString,
    Tagged<SeqOneByteString>: modules::Handle<IsolateT, SeqOneByteString>,
    IsolateT: Factory<T>,
{
    #[inline(always)]
    unsafe fn prepare_for_insertion(this: *mut Self, isolate: *mut IsolateT) {
        OneByteStringKey::prepare_for_insertion::<IsolateT, T>(this, isolate)
    }
}

impl<IsolateT: Copy, T: Copy> PrepareForInsertion_2<IsolateT, T> for TwoByteStringKey
where
    FactoryBase<T>: ReadOnlyRoots + AllocateRawWithImmortalMap + factory_base::Isolate<IsolateT>,
    T: CanAllocateInReadOnlySpace + AllocationTypeForInPlaceInternalizableString,
    Tagged<SeqOneByteString>: modules::Handle<IsolateT, SeqOneByteString>,
    IsolateT: Factory<T>,
    Tagged<SeqTwoByteString>: modules::Handle<IsolateT, SeqTwoByteString>,
{
    #[inline(always)]
    unsafe fn prepare_for_insertion(this: *mut Self, isolate: *mut IsolateT) {
        TwoByteStringKey::prepare_for_insertion::<IsolateT, T>(this, isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SeqSubStringKey<SeqString> {
    pub base: StringTableKey,
    pub string: DirectHandle<SeqString>,
    pub from: i32,
    pub one_byte_content: optional<bool>,
    pub internalized_string: DirectHandle<InternalizedString>,
    pub _of: PhantomData<SeqString>,
}

pub type SeqOneByteSubStringKey = SeqSubStringKey<SeqOneByteString>;

impl SeqOneByteSubStringKey {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringTableKey::destroy(this as *mut StringTableKey); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        string: DirectHandle<SeqOneByteString>,
        from: i32,
        len: i32,
    ) {
        *(this as *mut StringTableKey) = StringTableKey::new(0, len as u32);
        (*this).base.vptr = rt::table!(SEQ_SUB_STRING_KEY_SEQ_ONE_BYTE_STRING_VTABLE);
        (*this).string = string;
        (*this).from = from;
        (*this).one_byte_content = optional::<bool>::new_bool();
        (*this).internalized_string = DirectHandle::new();
        // We have to set the hash later.
        let no_gc = DisallowGarbageCollection::new();
        let raw_hash_field = StringHasher::hash_sequential_string(
            SeqOneByteString::get_chars(string.arrow().arrow().arrow(), no_gc).offset(from as isize),
            len as u32,
            HashSeed::from_isolate(isolate),
            &raw mut (*this).one_byte_content,
        );
        StringTableKey::set_raw_hash_field(this as *mut StringTableKey, raw_hash_field);
        // DCHECK_LE(0, length());
        // DCHECK_LE(from + length(), string->length());
        // DCHECK_EQ(is_seq_one_byte_string(*string), sizeof(Char) == 1);
        // DCHECK_EQ(is_seq_two_byte_string(*string), sizeof(Char) == 2);
    }

    #[inline]
    pub unsafe fn prepare_for_insertion(this: *mut Self, isolate: *mut Isolate) {
        let is_one_byte = true;
        if is_one_byte {
            let result = DirectHandle::from_handle(
                FactoryBase::<factory::Factory>::allocate_raw_one_byte_internalized_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                    StringTableKey::length(this as *const StringTableKey) as i32,
                    StringTableKey::raw_hash_field(this as *const StringTableKey),
                ),
            );
            let no_gc = DisallowGarbageCollection::new();
            copy_chars_u8_u8(
                SeqOneByteString::get_chars(result.arrow().arrow().arrow(), no_gc),
                SeqOneByteString::get_chars((*this).string.arrow().arrow().arrow(), no_gc)
                    .offset((*this).from as isize),
                StringTableKey::length(this as *const StringTableKey) as usize,
            );
            (*this).internalized_string = cast::<InternalizedString, SeqOneByteString, _, _>(result);
        } else {
            let result = DirectHandle::from_handle(
                FactoryBase::<factory::Factory>::allocate_raw_two_byte_internalized_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                    StringTableKey::length(this as *const StringTableKey) as i32,
                    StringTableKey::raw_hash_field(this as *const StringTableKey),
                ),
            );
            let no_gc = DisallowGarbageCollection::new();
            copy_chars_u8_u16_2(
                SeqTwoByteString::get_chars(result.arrow().arrow().arrow(), no_gc),
                SeqOneByteString::get_chars((*this).string.arrow().arrow().arrow(), no_gc)
                    .offset((*this).from as isize),
                StringTableKey::length(this as *const StringTableKey) as usize,
            );
            // DCHECK(!String::is_one_byte(result->GetChars(no_gc), length()));
            (*this).internalized_string = cast::<InternalizedString, SeqTwoByteString, _, _>(result);
        }
    }
}

pub type SeqTwoByteSubStringKey = SeqSubStringKey<SeqTwoByteString>;

impl SeqTwoByteSubStringKey {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringTableKey::destroy(this as *mut StringTableKey); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        string: DirectHandle<SeqTwoByteString>,
        from: i32,
        len: i32,
    ) {
        *(this as *mut StringTableKey) = StringTableKey::new(0, len as u32);
        (*this).base.vptr = rt::table!(SEQ_SUB_STRING_KEY_SEQ_TWO_BYTE_STRING_VTABLE);
        (*this).string = string;
        (*this).from = from;
        (*this).one_byte_content = optional::<bool>::new_bool();
        (*this).internalized_string = DirectHandle::new();
        // We have to set the hash later.
        let no_gc = DisallowGarbageCollection::new();
        let raw_hash_field = StringHasher::hash_sequential_string(
            SeqTwoByteString::get_chars(string.arrow().arrow().arrow(), no_gc).offset(from as isize),
            len as u32,
            HashSeed::from_isolate(isolate),
            &raw mut (*this).one_byte_content,
        );
        StringTableKey::set_raw_hash_field(this as *mut StringTableKey, raw_hash_field);
        // DCHECK_LE(0, length());
        // DCHECK_LE(from + length(), string->length());
        // DCHECK_EQ(is_seq_one_byte_string(*string), sizeof(Char) == 1);
        // DCHECK_EQ(is_seq_two_byte_string(*string), sizeof(Char) == 2);
    }

    #[inline]
    pub unsafe fn prepare_for_insertion(this: *mut Self, isolate: *mut Isolate) {
        let is_one_byte: bool = if (*this).one_byte_content.base.base.base.base.base.has_value() {
            *optional::deref_mut(&raw mut (*this).one_byte_content)
        } else {
            let no_gc = DisallowGarbageCollection::new();
            is_only8_bit(
                SeqTwoByteString::get_chars((*this).string.arrow().arrow().arrow(), no_gc)
                    .offset((*this).from as isize),
                StringTableKey::length(this as *const StringTableKey),
            )
        };
        if is_one_byte {
            let result = DirectHandle::from_handle(
                FactoryBase::<factory::Factory>::allocate_raw_one_byte_internalized_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                    StringTableKey::length(this as *const StringTableKey) as i32,
                    StringTableKey::raw_hash_field(this as *const StringTableKey),
                ),
            );
            let no_gc = DisallowGarbageCollection::new();
            copy_chars_u16_u8(
                SeqOneByteString::get_chars(result.arrow().arrow().arrow(), no_gc),
                SeqTwoByteString::get_chars((*this).string.arrow().arrow().arrow(), no_gc)
                    .offset((*this).from as isize),
                StringTableKey::length(this as *const StringTableKey) as usize,
            );
            (*this).internalized_string = cast::<InternalizedString, SeqOneByteString, _, _>(result);
        } else {
            let result = DirectHandle::from_handle(
                FactoryBase::<factory::Factory>::allocate_raw_two_byte_internalized_string::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                    StringTableKey::length(this as *const StringTableKey) as i32,
                    StringTableKey::raw_hash_field(this as *const StringTableKey),
                ),
            );
            let no_gc = DisallowGarbageCollection::new();
            copy_chars_u16_u16(
                SeqTwoByteString::get_chars(result.arrow().arrow().arrow(), no_gc),
                SeqTwoByteString::get_chars((*this).string.arrow().arrow().arrow(), no_gc)
                    .offset((*this).from as isize),
                StringTableKey::length(this as *const StringTableKey) as usize,
            );
            // DCHECK(!String::is_one_byte(result->GetChars(no_gc), length()));
            (*this).internalized_string = cast::<InternalizedString, SeqTwoByteString, _, _>(result);
        }
    }
}

impl<SeqString: Copy> SeqSubStringKey<SeqString> {
    #[inline]
    pub unsafe fn is_match<T: Copy>(this: *mut Self, isolate: *mut Isolate, string: Tagged<String>) -> bool
    where
        *const u8: CompareCharsEqual<T>,
        *const u16: CompareCharsEqual<T>,
        SeqString: json_parser::GetChars<T>,
    {
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(string));
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(*string));
        let no_gc = DisallowGarbageCollection::new();
        String::is_equal_to_with_isolate::<{ EqualityType::NoLengthCheck as i32 }, _>(
            string.arrow(),
            ConstVector::with_data(
                <SeqString as json_parser::GetChars<T>>::get_chars((*this).string.arrow().arrow().arrow(), no_gc)
                    .offset((*this).from as isize),
                StringTableKey::length(this as *const StringTableKey) as usize,
            ),
            isolate,
        )
    }

    #[inline]
    // DCHECK(!internalized_string.is_null());
    pub unsafe fn get_handle_for_insertion(this: *mut Self, isolate: *mut Isolate) -> DirectHandle<InternalizedString> {
        (*this).internalized_string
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
            destroy: SeqOneByteSubStringKey::destroy,
            delete: |p0| unsafe {
                SeqOneByteSubStringKey::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_thin_string: |p0| unsafe { StringTableKey::is_thin_string(p0 as *mut StringTableKey) },
            unwrap_thin_string: |p0| unsafe { StringTableKey::unwrap_thin_string(p0 as *mut StringTableKey) },
            _of: PhantomData,
        },
    },));

pub type SeqTwoByteSubStringKeyVtable = SeqSubStringKeyVtable<SeqTwoByteString>;

pub static SEQ_SUB_STRING_KEY_SEQ_TWO_BYTE_STRING_VTABLE: rt::Const<(rt::VTable<SeqTwoByteSubStringKeyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: SeqTwoByteSubStringKeyVtable {
            destroy: SeqTwoByteSubStringKey::destroy,
            delete: |p0| unsafe {
                SeqTwoByteSubStringKey::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_thin_string: |p0| unsafe { StringTableKey::is_thin_string(p0 as *mut StringTableKey) },
            unwrap_thin_string: |p0| unsafe { StringTableKey::unwrap_thin_string(p0 as *mut StringTableKey) },
            _of: PhantomData,
        },
    },));

rt::forward!(SeqOneByteSubStringKey as Construct<SeqOneByteString>: construct(this: *mut Self, isolate: *mut Isolate, string: DirectHandle<SeqOneByteString>, from: i32, len: i32) = Self::construct);
rt::forward!(SeqTwoByteSubStringKey as Construct<SeqTwoByteString>: construct(this: *mut Self, isolate: *mut Isolate, string: DirectHandle<SeqTwoByteString>, from: i32, len: i32) = Self::construct);

impl<SeqString: Copy, T: Copy> IsMatchWithString<T> for SeqSubStringKey<SeqString>
where
    *const u8: CompareCharsEqual<T>,
    *const u16: CompareCharsEqual<T>,
    SeqString: json_parser::GetChars<T>,
{
    #[inline(always)]
    unsafe fn is_match(this: *mut Self, isolate: *mut Isolate, string: Tagged<String>) -> bool {
        SeqSubStringKey::<SeqString>::is_match::<T>(this, isolate, string)
    }
}

rt::forward!(SeqOneByteSubStringKey as PrepareForInsertion: prepare_for_insertion(this: *mut Self, isolate: *mut Isolate) = Self::prepare_for_insertion);
rt::forward!(SeqTwoByteSubStringKey as PrepareForInsertion: prepare_for_insertion(this: *mut Self, isolate: *mut Isolate) = Self::prepare_for_insertion);

impl String {
    /// String equality operations.
    #[inline]
    pub unsafe fn equals(this: *const Self, other: Tagged<Self>) -> bool {
        if eq_tagged_impl(other.base.base, &raw const (*this).base.base.base) {
            return true;
        }
        if is_heap_object::<InternalizedString, CastTraitsInternalizedString>(&raw const (*this).base.base.base)
            && is_2::<InternalizedString, _, _, CastTraitsInternalizedString, _>(other)
        {
            return false;
        }
        Self::slow_equals(this, other)
    }

    #[inline]
    pub unsafe fn equals_isolate(isolate: *mut Isolate, one: DirectHandle<Self>, two: DirectHandle<Self>) -> bool {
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
    *const u8: CompareCharsEqual<Char>,
    *const u16: CompareCharsEqual<Char>,
{
    #[inline(always)]
    unsafe fn is_equal_to(this: *const Self, str_: ConstVector<Char>, isolate: *mut Isolate) -> bool {
        String::is_equal_to_with_isolate::<EQ_TYPE, Char>(this, str_, isolate)
    }
}

impl String {
    /// Convenience method for the above using std::string_view instead
    #[inline]
    pub unsafe fn is_equal_to_string_view_with_isolate(
        this: *const Self,
        str_: string_view,
        isolate: *mut Isolate,
    ) -> bool {
        Self::is_equal_to_with_isolate::<{ EqualityType::WholeString as i32 }, _>(
            this,
            ConstVector::with_data(str_.data(), str_.size()),
            isolate,
        )
    }
}

impl<Char: Copy, const EQ_TYPE: i32> IsEqualTo<Char, LocalIsolate, EQ_TYPE> for String
where
    *const u8: CompareCharsEqual<Char>,
    *const u16: CompareCharsEqual<Char>,
{
    #[inline(always)]
    unsafe fn is_equal_to(this: *const Self, str_: ConstVector<Char>, isolate: *mut LocalIsolate) -> bool {
        String::is_equal_to_with_isolate_local_isolate::<EQ_TYPE, Char>(this, str_, isolate)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringIsEqualToImplClosure<const EQ_TYPE: i32, Char> {
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub data: *mut *const Char,
    pub len: *mut usize,
}

impl<const EQ_TYPE: i32, Char: Copy> StringIsEqualToImplClosure<EQ_TYPE, Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<SeqOneByteString>) -> bool
    where
        *const u8: CompareCharsEqual<Char>,
    {
        <*const u8 as CompareCharsEqual<Char>>::compare_chars_equal(
            SeqOneByteString::get_chars_with_access_guard(s.arrow(), *(*this).no_gc, (*this).access_guard)
                .offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringIsEqualToImplClosure_2<const EQ_TYPE: i32, Char> {
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub data: *mut *const Char,
    pub len: *mut usize,
}

impl<const EQ_TYPE: i32, Char: Copy> StringIsEqualToImplClosure_2<EQ_TYPE, Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<SeqTwoByteString>) -> bool
    where
        *const u16: CompareCharsEqual<Char>,
    {
        <*const u16 as CompareCharsEqual<Char>>::compare_chars_equal(
            SeqTwoByteString::get_chars_with_access_guard(s.arrow(), *(*this).no_gc, (*this).access_guard)
                .offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringIsEqualToImplClosure_3<const EQ_TYPE: i32, Char> {
    pub slice_offset: *mut u32,
    pub data: *mut *const Char,
    pub len: *mut usize,
}

impl<const EQ_TYPE: i32, Char: Copy> StringIsEqualToImplClosure_3<EQ_TYPE, Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<ExternalOneByteString>) -> bool
    where
        *const u8: CompareCharsEqual<Char>,
    {
        <*const u8 as CompareCharsEqual<Char>>::compare_chars_equal(
            ExternalOneByteString::get_chars(s.arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringIsEqualToImplClosure_4<const EQ_TYPE: i32, Char> {
    pub slice_offset: *mut u32,
    pub data: *mut *const Char,
    pub len: *mut usize,
}

impl<const EQ_TYPE: i32, Char: Copy> StringIsEqualToImplClosure_4<EQ_TYPE, Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<ExternalTwoByteString>) -> bool
    where
        *const u16: CompareCharsEqual<Char>,
    {
        <*const u16 as CompareCharsEqual<Char>>::compare_chars_equal(
            ExternalTwoByteString::get_chars(s.arrow()).offset(*(*this).slice_offset as isize),
            *(*this).data,
            *(*this).len,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringIsEqualToImplClosure_5<const EQ_TYPE: i32, Char> {
    pub slice_offset: *mut u32,
    pub string: *mut Tagged<String>,
    pub _of: PhantomData<Char>,
}

impl<const EQ_TYPE: i32, Char: Copy> StringIsEqualToImplClosure_5<EQ_TYPE, Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<SlicedString>) -> nullopt_t {
        *(*this).slice_offset = (*(*this).slice_offset).wrapping_add(SlicedString::offset(s.arrow()) as u32);
        *(*this).string = SlicedString::parent(s.arrow());
        NULLOPT
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringIsEqualToImplClosure_6<const EQ_TYPE: i32, Char> {
    pub str_: *mut ConstVector<Char>,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
}

impl<const EQ_TYPE: i32, Char: Copy> StringIsEqualToImplClosure_6<EQ_TYPE, Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<ConsString>) -> bool
    where
        *const u8: CompareCharsEqual<Char>,
        *const u16: CompareCharsEqual<Char>,
    {
        // The ConsString path is more complex and rare, so call out to an
        // out-of-line handler.
        // Slices cannot refer to ConsStrings, so there cannot be a non-zero
        // slice offset here.
        // DCHECK_EQ(slice_offset, 0);
        String::is_cons_string_equal_to_impl(s, *(*this).str_, (*this).access_guard)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringIsEqualToImplClosure_7<const EQ_TYPE: i32, Char> {
    pub string: *mut Tagged<String>,
    pub _of: PhantomData<Char>,
}

impl<const EQ_TYPE: i32, Char: Copy> StringIsEqualToImplClosure_7<EQ_TYPE, Char> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<ThinString>) -> nullopt_t {
        Tagged::assign::<InternalizedString, _>((*this).string, ThinString::actual(s.arrow()));
        NULLOPT
    }
}

pub trait CompareCharsEqual<rchar>: Sized {
    unsafe fn compare_chars_equal(lhs: Self, rhs: *const rchar, chars: usize) -> bool;
}

impl String {
    #[inline]
    pub unsafe fn is_one_byte_equal_to(this: *mut Self, str_: string_view) -> bool {
        Self::is_equal_to_string_view::<{ EqualityType::WholeString as i32 }>(this, str_)
    }
}

pub trait GetChars<T>: Sized {
    unsafe fn get_chars(
        this: *mut Self,
        no_gc: DisallowGarbageCollection,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> *mut T;
}

impl String {
    /// Note: This is an inline method template and exporting it for windows
    /// component builds works only without the EXPORT_TEMPLATE_DECLARE macro.
    /// Note this function is reimplemented by StringSlowFlatten in string.tq.
    /// Keep them in sync.
    /// Note: This is an inline method template and exporting it for windows
    /// component builds works only without the EXPORT_TEMPLATE_DECLARE macro.
    #[inline]
    pub unsafe fn slow_flatten_direct_handle(
        isolate: *mut Isolate,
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
        if Self::length(ConsString::first(raw_cons.arrow()).arrow()) == 0 {
            let second = ConsString::second(raw_cons.arrow());
            if StringShape::new(second).is_sequential() {
                ConsString::set_first(raw_cons.arrow(), second, WriteBarrierMode::UPDATE_WRITE_BARRIER);
                ConsString::set_second(
                    raw_cons.arrow(),
                    Tagged::from_tagged_internalized_string(roots::ReadOnlyRoots::from_isolate(isolate).empty_string()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                // DCHECK(raw_cons->is_flat());
                return DirectHandle::with_object(second, isolate);
            }
            // Note that the remaining subtree may still be non-flat and we thus
            // need to continue below.
        }
        if !matches!(allocation, AllocationType::SharedOld) {
            if !HeapLayout::in_young_generation_heap_object(raw_cons.base) {
                allocation = AllocationType::Old;
            }
        }
        let length = Self::length(raw_cons.arrow() as *const Self);
        let is_one_byte_representation = Self::is_one_byte_representation(cons.arrow().arrow().arrow() as *const Self);
        // DCHECK_EQ(length, cons->length());
        // DCHECK_EQ(is_one_byte_representation, cons->is_one_byte_representation());
        // DCHECK(AllowGarbageCollection::is_allowed());
        let result: DirectHandle<SeqString> = if is_one_byte_representation {
            let flat = DirectHandle::from_handle(
                FactoryBase::new_raw_one_byte_string(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                    length,
                    allocation,
                    AllocationHint::new(),
                )
                .to_handle_checked(),
            );
            // When the ConsString had a forwarding index, it is possible that it was
            // transitioned to a ThinString (and eventually shortcutted to
            // InternalizedString) during GC.
            let no_gc = DisallowGarbageCollection::new();
            let raw_cons = cons.deref();
            {
                rt::temp!(t, SharedStringAccessGuardIfNeeded);
                Self::write_to_flat2(
                    SeqOneByteString::get_chars(flat.arrow().arrow().arrow(), no_gc),
                    raw_cons,
                    0,
                    length,
                    {
                        SharedStringAccessGuardIfNeeded::not_needed(t.p());
                        t.live()
                    },
                    &raw const no_gc,
                );
            }
            ConsString::set_first(
                raw_cons.arrow(),
                Tagged::from_tagged(flat.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            ConsString::set_second(
                raw_cons.arrow(),
                Tagged::from_tagged_internalized_string(roots::ReadOnlyRoots::from_isolate(isolate).empty_string()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            DirectHandle::<SeqString>::from_direct_handle_seq_one_byte_string(flat)
        } else {
            let flat = DirectHandle::from_handle(
                FactoryBase::new_raw_two_byte_string(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                    length,
                    allocation,
                    AllocationHint::new(),
                )
                .to_handle_checked(),
            );
            // When the ConsString had a forwarding index, it is possible that it was
            // transitioned to a ThinString (and eventually shortcutted to
            // InternalizedString) during GC.
            let no_gc = DisallowGarbageCollection::new();
            let raw_cons = cons.deref();
            {
                rt::temp!(t, SharedStringAccessGuardIfNeeded);
                Self::write_to_flat2(
                    SeqTwoByteString::get_chars(flat.arrow().arrow().arrow(), no_gc),
                    raw_cons,
                    0,
                    length,
                    {
                        SharedStringAccessGuardIfNeeded::not_needed(t.p());
                        t.live()
                    },
                    &raw const no_gc,
                );
            }
            ConsString::set_first(
                raw_cons.arrow(),
                Tagged::from_tagged(flat.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            ConsString::set_second(
                raw_cons.arrow(),
                Tagged::from_tagged_internalized_string(roots::ReadOnlyRoots::from_isolate(isolate).empty_string()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            DirectHandle::<SeqString>::from_direct_handle_seq_two_byte_string(flat)
        };
        // DCHECK(result->is_flat());
        // DCHECK(cons->is_flat());
        DirectHandle::<Self>::from_direct_handle_seq_string(result)
    }

    #[inline]
    pub unsafe fn slow_flatten_handle(
        isolate: *mut Isolate,
        cons: Handle<ConsString>,
        mut allocation: AllocationType,
    ) -> Handle<Self> {
        // DCHECK(!cons->is_flat());
        // DCHECK_NE(cons->second()->length(), 0);  // Equivalent to !is_flat.
        // DCHECK(!HeapLayout::in_any_shared_space(*cons));
        let raw_cons = cons.deref();
        // TurboFan can create cons strings with empty first parts. Make sure the
        // cons shape is canonicalized by the end of this function (either here, if
        // returning early, or below). Note this case is very rare in practice.
        if Self::length(ConsString::first(raw_cons.arrow()).arrow()) == 0 {
            let second = ConsString::second(raw_cons.arrow());
            if StringShape::new(second).is_sequential() {
                ConsString::set_first(raw_cons.arrow(), second, WriteBarrierMode::UPDATE_WRITE_BARRIER);
                ConsString::set_second(
                    raw_cons.arrow(),
                    Tagged::from_tagged_internalized_string(roots::ReadOnlyRoots::from_isolate(isolate).empty_string()),
                    WriteBarrierMode::UPDATE_WRITE_BARRIER,
                );
                // DCHECK(raw_cons->is_flat());
                return Handle::with_object(second, isolate);
            }
            // Note that the remaining subtree may still be non-flat and we thus
            // need to continue below.
        }
        if !matches!(allocation, AllocationType::SharedOld) {
            if !HeapLayout::in_young_generation_heap_object(raw_cons.base) {
                allocation = AllocationType::Old;
            }
        }
        let length = Self::length(raw_cons.arrow() as *const Self);
        let is_one_byte_representation = Self::is_one_byte_representation(cons.arrow().arrow() as *const Self);
        // DCHECK_EQ(length, cons->length());
        // DCHECK_EQ(is_one_byte_representation, cons->is_one_byte_representation());
        // DCHECK(AllowGarbageCollection::is_allowed());
        let result: Handle<SeqString> = if is_one_byte_representation {
            let flat = FactoryBase::new_raw_one_byte_string(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                length,
                allocation,
                AllocationHint::new(),
            )
            .to_handle_checked();
            // When the ConsString had a forwarding index, it is possible that it was
            // transitioned to a ThinString (and eventually shortcutted to
            // InternalizedString) during GC.
            let no_gc = DisallowGarbageCollection::new();
            let raw_cons = cons.deref();
            {
                rt::temp!(t, SharedStringAccessGuardIfNeeded);
                Self::write_to_flat2(
                    SeqOneByteString::get_chars(flat.arrow().arrow(), no_gc),
                    raw_cons,
                    0,
                    length,
                    {
                        SharedStringAccessGuardIfNeeded::not_needed(t.p());
                        t.live()
                    },
                    &raw const no_gc,
                );
            }
            ConsString::set_first(
                raw_cons.arrow(),
                Tagged::from_tagged(flat.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            ConsString::set_second(
                raw_cons.arrow(),
                Tagged::from_tagged_internalized_string(roots::ReadOnlyRoots::from_isolate(isolate).empty_string()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            Handle::<SeqString>::from_handle(flat)
        } else {
            let flat = FactoryBase::new_raw_two_byte_string(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                length,
                allocation,
                AllocationHint::new(),
            )
            .to_handle_checked();
            // When the ConsString had a forwarding index, it is possible that it was
            // transitioned to a ThinString (and eventually shortcutted to
            // InternalizedString) during GC.
            let no_gc = DisallowGarbageCollection::new();
            let raw_cons = cons.deref();
            {
                rt::temp!(t, SharedStringAccessGuardIfNeeded);
                Self::write_to_flat2(
                    SeqTwoByteString::get_chars(flat.arrow().arrow(), no_gc),
                    raw_cons,
                    0,
                    length,
                    {
                        SharedStringAccessGuardIfNeeded::not_needed(t.p());
                        t.live()
                    },
                    &raw const no_gc,
                );
            }
            ConsString::set_first(
                raw_cons.arrow(),
                Tagged::from_tagged(flat.deref()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            ConsString::set_second(
                raw_cons.arrow(),
                Tagged::from_tagged_internalized_string(roots::ReadOnlyRoots::from_isolate(isolate).empty_string()),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            Handle::<SeqString>::from_handle(flat)
        };
        // DCHECK(result->is_flat());
        // DCHECK(cons->is_flat());
        Handle::from_handle(result)
    }
}

rt::forward!(String as SlowFlatten<DirectHandle<ConsString>, DirectHandle<String>>: slow_flatten(isolate: *mut Isolate, cons: DirectHandle<ConsString>, allocation: AllocationType) -> DirectHandle<String> = Self::slow_flatten_direct_handle);
rt::forward!(String as SlowFlatten<Handle<ConsString>, Handle<String>>: slow_flatten(isolate: *mut Isolate, cons: Handle<ConsString>, allocation: AllocationType) -> Handle<String> = Self::slow_flatten_handle);

pub trait SlowFlatten<T, U>: Sized {
    unsafe fn slow_flatten(isolate: *mut Isolate, cons: T, allocation: AllocationType) -> U;
}

impl String {
    #[inline(always)]
    pub unsafe fn flatten(isolate: *mut LocalIsolate, string: DirectHandle<Self>) -> DirectHandle<Self> {
        // We should never pass non-flat strings to String::flatten when off-thread.
        // DCHECK(string->is_flat());
        string
    }

    #[inline(always)]
    pub unsafe fn try_get_flat_content_from_direct_string(
        ret: *mut OptionalFlatContent,
        no_gc: *const DisallowGarbageCollection,
        string: Tagged<Self>,
        mut offset: u32,
        mut length: u32,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) {
        // DCHECK_LE(offset + length, string->length());
        Self::dispatch_to_specific_type_try_get_flat_content_from_direct_string_closure(
            ret,
            string.arrow(),
            &mut OverloadTryGetFlatContentFromDirectStringClosure::new(
                StringTryGetFlatContentFromDirectStringClosure {
                    no_gc,
                    access_guard,
                    offset: &raw mut offset,
                    length: &raw mut length,
                },
                StringTryGetFlatContentFromDirectStringClosure_3 {
                    no_gc,
                    access_guard,
                    offset: &raw mut offset,
                    length: &raw mut length,
                },
                StringTryGetFlatContentFromDirectStringClosure_4 {
                    offset: &raw mut offset,
                    length: &raw mut length,
                    no_gc,
                },
                StringTryGetFlatContentFromDirectStringClosure_5 {
                    offset: &raw mut offset,
                    length: &raw mut length,
                    no_gc,
                },
                StringTryGetFlatContentFromDirectStringClosure_2 { _empty: 0 },
            ),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTryGetFlatContentFromDirectStringClosure {
    pub no_gc: *const DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub offset: *mut u32,
    pub length: *mut u32,
}

impl StringTryGetFlatContentFromDirectStringClosure {
    #[inline]
    pub unsafe fn call(ret: *mut FlatContent, this: *const Self, s: Tagged<SeqOneByteString>) {
        *ret = FlatContent::with_start(
            SeqOneByteString::get_chars_with_access_guard(s.arrow(), *(*this).no_gc, (*this).access_guard)
                .offset(*(*this).offset as isize),
            *(*this).length,
            (*this).no_gc,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTryGetFlatContentFromDirectStringClosure_3 {
    pub no_gc: *const DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub offset: *mut u32,
    pub length: *mut u32,
}

impl StringTryGetFlatContentFromDirectStringClosure_3 {
    #[inline]
    pub unsafe fn call(ret: *mut FlatContent, this: *const Self, s: Tagged<SeqTwoByteString>) {
        *ret = FlatContent::with_start_u16(
            SeqTwoByteString::get_chars_with_access_guard(s.arrow(), *(*this).no_gc, (*this).access_guard)
                .offset(*(*this).offset as isize),
            *(*this).length,
            (*this).no_gc,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTryGetFlatContentFromDirectStringClosure_4 {
    pub offset: *mut u32,
    pub length: *mut u32,
    pub no_gc: *const DisallowGarbageCollection,
}

impl StringTryGetFlatContentFromDirectStringClosure_4 {
    #[inline]
    pub unsafe fn call(ret: *mut FlatContent, this: *const Self, s: Tagged<ExternalOneByteString>) {
        *ret = FlatContent::with_start(
            ExternalOneByteString::get_chars(s.arrow()).offset(*(*this).offset as isize),
            *(*this).length,
            (*this).no_gc,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTryGetFlatContentFromDirectStringClosure_5 {
    pub offset: *mut u32,
    pub length: *mut u32,
    pub no_gc: *const DisallowGarbageCollection,
}

impl StringTryGetFlatContentFromDirectStringClosure_5 {
    #[inline]
    pub unsafe fn call(ret: *mut FlatContent, this: *const Self, s: Tagged<ExternalTwoByteString>) {
        *ret = FlatContent::with_start_u16(
            ExternalTwoByteString::get_chars(s.arrow()).offset(*(*this).offset as isize),
            *(*this).length,
            (*this).no_gc,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTryGetFlatContentFromDirectStringClosure_2 {
    pub _empty: u8,
}

impl StringTryGetFlatContentFromDirectStringClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<String>) -> nullopt_t { NULLOPT }
}

impl String {
    #[inline(always)]
    pub unsafe fn get_flat_content(ret: *mut FlatContent, this: *mut Self, no_gc: *const DisallowGarbageCollection) {
        {
            rt::temp!(t, SharedStringAccessGuardIfNeeded);
            SharedStringAccessGuardIfNeeded::not_needed(t.p());
            Self::get_flat_content_with_access_guard(ret, this, no_gc, t.live());
        }
    }
}

impl FlatContent {
    /// Constructors only used by String::get_flat_content().
    #[inline]
    pub unsafe fn with_start(start: *const u8, length: u32, no_gc: *const DisallowGarbageCollection) -> Self {
        Self { onebyte_start: start, length, state: FlatContentState::ONE_BYTE, no_gc }
    }

    #[inline]
    pub unsafe fn with_start_u16(start: *const u16, length: u32, no_gc: *const DisallowGarbageCollection) -> Self {
        let mut this = Self { onebyte_start: ptr::null(), length, state: FlatContentState::TWO_BYTE, no_gc };
        *this.twobyte_start() = start;
        this
    }
}

impl String {
    #[inline(always)]
    pub unsafe fn get_flat_content_with_access_guard(
        ret: *mut FlatContent,
        this: *mut Self,
        no_gc: *const DisallowGarbageCollection,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) {
        let mut flat_content = rt::room!(OptionalFlatContent);
        Self::try_get_flat_content_from_direct_string(
            &raw mut flat_content,
            no_gc,
            Tagged::from_ptr(this),
            0,
            Self::length(this),
            access_guard,
        );
        let _flat_content = rt::guard(&raw mut flat_content);
        if __optional_storage_base::<FlatContent, __optional_destruct_base<FlatContent>>::has_value(
            &raw const flat_content.base.base.base.base.base,
        ) {
            *ret = *OptionalFlatContent::value_mut(&raw mut flat_content);
            return;
        }
        Self::slow_get_flat_content(ret, this, no_gc, access_guard);
    }

    /// Shares the string. Checks inline if the string is already shared or can be
    /// shared by transitioning its map in-place. If neither is possible, flattens
    /// and copies into a new shared sequential string.
    #[inline]
    pub unsafe fn share_direct_handle(isolate: *mut Isolate, string: DirectHandle<Self>) -> DirectHandle<Self> {
        // DCHECK(v8_flags.shared_strings);
        let mut new_map = MaybeDirectHandle::<Map>::new();
        match factory::Factory::compute_sharing_strategy_for_string(Isolate::factory(isolate), string, &raw mut new_map)
        {
            StringTransitionStrategy::Copy => Self::slow_share_direct_handle(isolate, string),
            StringTransitionStrategy::InPlace => {
                // A relaxed write is sufficient here, because at this point the string
                // has not yet escaped the current thread.
                // DCHECK(HeapLayout::in_any_shared_space(*string));
                HeapObject::set_map_no_write_barrier(
                    string.arrow().arrow().arrow() as *mut HeapObject,
                    isolate,
                    new_map.to_handle_checked().deref(),
                );
                string
            }
            StringTransitionStrategy::AlreadyTransitioned => string,
        }
    }

    #[inline]
    pub unsafe fn share_handle(isolate: *mut Isolate, string: Handle<Self>) -> Handle<Self> {
        // DCHECK(v8_flags.shared_strings);
        let mut new_map = MaybeDirectHandle::<Map>::new();
        match factory::Factory::compute_sharing_strategy_for_string(
            Isolate::factory(isolate),
            DirectHandle::from_handle(string),
            &raw mut new_map,
        ) {
            StringTransitionStrategy::Copy => Self::slow_share_handle(isolate, string),
            StringTransitionStrategy::InPlace => {
                // A relaxed write is sufficient here, because at this point the string
                // has not yet escaped the current thread.
                // DCHECK(HeapLayout::in_any_shared_space(*string));
                HeapObject::set_map_no_write_barrier(
                    string.arrow().arrow() as *mut HeapObject,
                    isolate,
                    new_map.to_handle_checked().deref(),
                );
                string
            }
            StringTransitionStrategy::AlreadyTransitioned => string,
        }
    }

    /// Creates an unshared copy of the string. Assumes the string is allocated in
    /// shared space.
    #[inline]
    pub unsafe fn unshare(isolate: *mut Isolate, string: DirectHandle<Self>) -> DirectHandle<Self> {
        // DCHECK(HeapLayout::in_writable_shared_space(*string));
        let length = Self::length(string.arrow().arrow().arrow());
        if Self::is_one_byte_representation(string.arrow().arrow().arrow()) {
            let copy = DirectHandle::from_handle(
                FactoryBase::new_raw_one_byte_string(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                    length,
                    AllocationType::Young,
                    AllocationHint::new(),
                )
                .to_handle_checked(),
            );
            let no_gc = DisallowGarbageCollection::new();
            Self::write_to_flat(
                string.deref(),
                SeqOneByteString::get_chars(copy.arrow().arrow().arrow(), no_gc),
                0,
                length,
            );
            DirectHandle::<Self>::from_direct_handle_seq_one_byte_string(copy)
        } else {
            let copy = DirectHandle::from_handle(
                FactoryBase::new_raw_two_byte_string(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                    length,
                    AllocationType::Young,
                    AllocationHint::new(),
                )
                .to_handle_checked(),
            );
            let no_gc = DisallowGarbageCollection::new();
            Self::write_to_flat(
                string.deref(),
                SeqTwoByteString::get_chars(copy.arrow().arrow().arrow(), no_gc),
                0,
                length,
            );
            DirectHandle::<Self>::from_direct_handle_seq_two_byte_string(copy)
        }
    }

    /// Get individual two byte char in the string.  Repeated calls
    /// to this method are not efficient unless the string is flat.
    /// If it is called from a background thread, the LocalIsolate version should
    /// be used.
    #[inline(always)]
    pub unsafe fn get(this: *const Self, index: u32) -> u16 {
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(this));
        rt::temp!(t, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::not_needed(t.p());
        Self::get_impl(this, index, t.live())
    }

    #[inline(always)]
    pub unsafe fn get_with_isolate(this: *const Self, index: u32, isolate: *mut Isolate) -> u16 {
        rt::scoped!(SharedStringAccessGuardIfNeeded, scope = SharedStringAccessGuardIfNeeded::with_isolate(isolate));
        Self::get_impl(this, index, &raw const scope)
    }

    #[inline(always)]
    pub unsafe fn get_with_local_isolate(this: *const Self, index: u32, local_isolate: *mut LocalIsolate) -> u16 {
        rt::object!(scope = SharedStringAccessGuardIfNeeded::construct(local_isolate));
        Self::get_impl(this, index, scope)
    }

    /// Method to pass down the access_guard. Useful for recursive calls such as
    /// ThinStrings where we go String::Get into ThinString::Get into String::Get
    /// again for the internalized string.
    #[inline(always)]
    pub unsafe fn get_with_access_guard(
        this: *const Self,
        index: u32,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> u16 {
        Self::get_impl(this, index, access_guard)
    }

    /// Implementation of the Get() public methods. Do not use directly.
    #[inline(always)]
    // DCHECK(index >= 0 && index < length());
    pub unsafe fn get_impl(
        this: *const Self,
        mut index: u32,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> u16 {
        Self::dispatch_to_specific_type(this, &mut GetImplClosure { index: &raw mut index, access_guard }) as u16
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GetImplClosure {
    pub index: *mut u32,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
}

impl GetImplClosure {
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy>(this: *const Self, str_: Tagged<T>) -> U
    where
        T: Get<U>,
    {
        <T as Get<U>>::get(str_.arrow(), *(*this).index, (*this).access_guard)
    }
}

pub trait Get<T>: Sized {
    unsafe fn get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> T;
}

impl String {
    #[inline]
    pub unsafe fn is_flat(this: *const Self) -> bool {
        if !StringShape::new(Tagged::from_ptr(this)).is_cons() {
            return true;
        }
        ConsString::is_flat(cast_ptr::<ConsString, _, Tagged<Self>>(this, SourceLocation::current_if_debug()).arrow())
    }

    #[inline]
    pub unsafe fn is_shared(this: *const Self) -> bool {
        let result = StringShape::new(Tagged::from_ptr(this)).is_shared();
        rt::dcheck!(
            !result
                || HeapLayout::in_any_shared_space(TaggedHeapObject::from_heap_object(
                    &raw const (*this).base.base.base
                ))
        );
        result
    }

    /// Returns the parent of a sliced string or first part of a flat cons string.
    /// Requires: StringShape(this).is_indirect() && this->is_flat()
    #[inline]
    pub unsafe fn get_underlying(this: *const Self) -> Tagged<Self> {
        // Giving direct access to underlying string only makes sense if the
        // wrapping string is already flattened.
        rt::dcheck!(Self::is_flat(this));
        // DCHECK(StringShape(this).is_indirect());
        const { assert!(offset_of!(ConsString, first) == offset_of!(SlicedString, parent)) };
        const { assert!(offset_of!(ConsString, first) == offset_of!(ThinString, actual)) };
        SlicedString::parent(this as *const SlicedString)
    }

    /// May only be called when a SharedStringAccessGuard is not needed (i.e. on
    /// the main thread or on read-only strings).
    #[inline]
    pub unsafe fn visit_flat(
        visitor: *mut ContainsOnlyOneByteHelper,
        string: Tagged<Self>,
        offset: u32,
    ) -> Tagged<ConsString> {
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(string));
        rt::temp!(t, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::not_needed(t.p());
        Self::visit_flat_visitor_contains_only_one_byte_helper(visitor, string, offset, t.live())
    }

    #[inline]
    pub unsafe fn visit_flat_visitor_contains_only_one_byte_helper(
        mut visitor: *mut ContainsOnlyOneByteHelper,
        mut string: Tagged<Self>,
        mut offset: u32,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> Tagged<ConsString> {
        let mut no_gc = DisallowGarbageCollection::new();
        let mut slice_offset = offset;
        let length = Self::length(string.arrow());
        // DCHECK_LE(offset, length);
        loop {
            let mut ret_: optional<Tagged<ConsString>> = {
                let mut t = rt::room!(OverloadVisitFlatClosure);
                Self::dispatch_to_specific_type::<OverloadVisitFlatClosure, optional<Tagged<ConsString>>>(
                    string.arrow(),
                    {
                        OverloadVisitFlatClosure::construct(
                            &raw mut t,
                            StringVisitFlatClosure::<ContainsOnlyOneByteHelper, *mut u32> {
                                visitor: &raw mut visitor,
                                no_gc: &raw mut no_gc,
                                access_guard,
                                slice_offset: &raw mut slice_offset,
                                length: &raw const length,
                                offset: &raw mut offset,
                            },
                            StringVisitFlatClosure_2::<ContainsOnlyOneByteHelper, *mut u32> {
                                visitor: &raw mut visitor,
                                no_gc: &raw mut no_gc,
                                access_guard,
                                slice_offset: &raw mut slice_offset,
                                length: &raw const length,
                                offset: &raw mut offset,
                            },
                            StringVisitFlatClosure_3::<ContainsOnlyOneByteHelper, *mut u32> {
                                visitor: &raw mut visitor,
                                slice_offset: &raw mut slice_offset,
                                length: &raw const length,
                                offset: &raw mut offset,
                            },
                            StringVisitFlatClosure_4::<ContainsOnlyOneByteHelper, *mut u32> {
                                visitor: &raw mut visitor,
                                slice_offset: &raw mut slice_offset,
                                length: &raw const length,
                                offset: &raw mut offset,
                            },
                            StringVisitFlatClosure_5::<ContainsOnlyOneByteHelper> {
                                slice_offset: &raw mut slice_offset,
                                string: &raw mut string,
                                _of: PhantomData,
                            },
                            StringVisitFlatClosure_6::<ContainsOnlyOneByteHelper> {
                                string: &raw mut string,
                                _of: PhantomData,
                            },
                            StringVisitFlatClosure_7::<ContainsOnlyOneByteHelper> { _empty: 0, _of: PhantomData },
                        );
                        &raw mut t
                    },
                )
            };
            if ret_.to_bool() {
                return *optional::value_mut(&raw mut ret_);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringVisitFlatClosure<Visitor, T = *const u32> {
    pub visitor: *mut *mut Visitor,
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub length: *const u32,
    pub offset: T,
}

impl StringVisitFlatClosure<ContainsOnlyOneByteHelper, *mut u32> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<SeqOneByteString>) -> Tagged<ConsString> { Tagged::new() }
}

impl<Visitor: Copy> StringVisitFlatClosure<Visitor> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<SeqOneByteString>) -> Tagged<ConsString>
    where
        Visitor: VisitOneByteString,
    {
        <Visitor as VisitOneByteString>::visit_one_byte_string(
            *(*this).visitor,
            SeqOneByteString::get_chars_with_access_guard(s.arrow(), *(*this).no_gc, (*this).access_guard)
                .offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        Tagged::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringVisitFlatClosure_2<Visitor, T = *const u32> {
    pub visitor: *mut *mut Visitor,
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub slice_offset: *mut u32,
    pub length: *const u32,
    pub offset: T,
}

impl StringVisitFlatClosure_2<ContainsOnlyOneByteHelper, *mut u32> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<SeqTwoByteString>) -> Tagged<ConsString> {
        ContainsOnlyOneByteHelper::visit_two_byte_string(
            *(*this).visitor,
            SeqTwoByteString::get_chars_with_access_guard(s.arrow(), *(*this).no_gc, (*this).access_guard)
                .offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        Tagged::new()
    }
}

impl<Visitor: Copy> StringVisitFlatClosure_2<Visitor> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<SeqTwoByteString>) -> Tagged<ConsString>
    where
        Visitor: VisitTwoByteString,
    {
        <Visitor as VisitTwoByteString>::visit_two_byte_string(
            *(*this).visitor,
            SeqTwoByteString::get_chars_with_access_guard(s.arrow(), *(*this).no_gc, (*this).access_guard)
                .offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        Tagged::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringVisitFlatClosure_3<Visitor, T = *const u32> {
    pub visitor: *mut *mut Visitor,
    pub slice_offset: *mut u32,
    pub length: *const u32,
    pub offset: T,
}

impl StringVisitFlatClosure_3<ContainsOnlyOneByteHelper, *mut u32> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<ExternalOneByteString>) -> Tagged<ConsString> {
        ContainsOnlyOneByteHelper::visit_one_byte_string(
            *(*this).visitor,
            ExternalOneByteString::get_chars(s.arrow()).offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        Tagged::new()
    }
}

impl<Visitor: Copy> StringVisitFlatClosure_3<Visitor> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<ExternalOneByteString>) -> Tagged<ConsString>
    where
        Visitor: VisitOneByteString,
    {
        <Visitor as VisitOneByteString>::visit_one_byte_string(
            *(*this).visitor,
            ExternalOneByteString::get_chars(s.arrow()).offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        Tagged::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringVisitFlatClosure_4<Visitor, T = *const u32> {
    pub visitor: *mut *mut Visitor,
    pub slice_offset: *mut u32,
    pub length: *const u32,
    pub offset: T,
}

impl StringVisitFlatClosure_4<ContainsOnlyOneByteHelper, *mut u32> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<ExternalTwoByteString>) -> Tagged<ConsString> {
        ContainsOnlyOneByteHelper::visit_two_byte_string(
            *(*this).visitor,
            ExternalTwoByteString::get_chars(s.arrow()).offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        Tagged::new()
    }
}

impl<Visitor: Copy> StringVisitFlatClosure_4<Visitor> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<ExternalTwoByteString>) -> Tagged<ConsString>
    where
        Visitor: VisitTwoByteString,
    {
        <Visitor as VisitTwoByteString>::visit_two_byte_string(
            *(*this).visitor,
            ExternalTwoByteString::get_chars(s.arrow()).offset(*(*this).slice_offset as isize),
            (*(*this).length).wrapping_sub(*(*this).offset) as i32,
        );
        Tagged::new()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringVisitFlatClosure_5<Visitor> {
    pub slice_offset: *mut u32,
    pub string: *mut Tagged<String>,
    pub _of: PhantomData<Visitor>,
}

impl<Visitor: Copy> StringVisitFlatClosure_5<Visitor> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<SlicedString>) -> nullopt_t {
        *(*this).slice_offset = (*(*this).slice_offset).wrapping_add(SlicedString::offset(s.arrow()) as u32);
        *(*this).string = SlicedString::parent(s.arrow());
        NULLOPT
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringVisitFlatClosure_6<Visitor> {
    pub string: *mut Tagged<String>,
    pub _of: PhantomData<Visitor>,
}

impl<Visitor: Copy> StringVisitFlatClosure_6<Visitor> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<ThinString>) -> nullopt_t {
        Tagged::assign::<InternalizedString, _>((*this).string, ThinString::actual(s.arrow()));
        NULLOPT
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringVisitFlatClosure_7<Visitor> {
    pub _empty: u8,
    pub _of: PhantomData<Visitor>,
}

impl<Visitor: Copy> StringVisitFlatClosure_7<Visitor> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<ConsString>) -> Tagged<ConsString> { s }
}

pub trait VisitOneByteString: Sized {
    unsafe fn visit_one_byte_string(this: *mut Self, chars: *const u8, length: i32);
}

rt::forward!(StringVisitFlatClosure<ContainsOnlyOneByteHelper, *mut u32> as CallWithValue: call(this: *const Self, s: Tagged<SeqOneByteString>) -> Tagged<ConsString> = Self::call);

impl<Visitor: Copy> CallWithValue for StringVisitFlatClosure<Visitor>
where
    Visitor: VisitOneByteString,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: Tagged<SeqOneByteString>) -> Tagged<ConsString> {
        <StringVisitFlatClosure<Visitor>>::call(this, s)
    }
}

pub trait VisitTwoByteString: Sized {
    unsafe fn visit_two_byte_string(this: *mut Self, chars: *const u16, length: i32);
}

rt::forward!(StringVisitFlatClosure_2<ContainsOnlyOneByteHelper, *mut u32> as CallWithValueSeqTwoByteString: call(this: *const Self, s: Tagged<SeqTwoByteString>) -> Tagged<ConsString> = Self::call);

impl<Visitor: Copy> CallWithValueSeqTwoByteString for StringVisitFlatClosure_2<Visitor>
where
    Visitor: VisitTwoByteString,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: Tagged<SeqTwoByteString>) -> Tagged<ConsString> {
        <StringVisitFlatClosure_2<Visitor>>::call(this, s)
    }
}

rt::forward!(StringVisitFlatClosure_3<ContainsOnlyOneByteHelper, *mut u32> as CallWithValueExternalOneByteString: call(this: *const Self, s: Tagged<ExternalOneByteString>) -> Tagged<ConsString> = Self::call);

impl<Visitor: Copy> CallWithValueExternalOneByteString for StringVisitFlatClosure_3<Visitor>
where
    Visitor: VisitOneByteString,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: Tagged<ExternalOneByteString>) -> Tagged<ConsString> {
        <StringVisitFlatClosure_3<Visitor>>::call(this, s)
    }
}

rt::forward!(StringVisitFlatClosure_4<ContainsOnlyOneByteHelper, *mut u32> as CallWithValueExternalTwoByteString: call(this: *const Self, s: Tagged<ExternalTwoByteString>) -> Tagged<ConsString> = Self::call);

impl<Visitor: Copy> CallWithValueExternalTwoByteString for StringVisitFlatClosure_4<Visitor>
where
    Visitor: VisitTwoByteString,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, s: Tagged<ExternalTwoByteString>) -> Tagged<ConsString> {
        <StringVisitFlatClosure_4<Visitor>>::call(this, s)
    }
}

impl String {
    /// Computes the number of bytes required for the Utf8 encoding of the string.
    ///
    /// Note: if the given string is not already flat, it will be flattened by
    /// this operation to improve the performance of utf8 encoding.
    #[inline]
    pub unsafe fn utf8_length(isolate: *mut Isolate, mut string: DirectHandle<Self>) -> usize {
        string = Self::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, string, AllocationType::Young);
        let no_gc = DisallowGarbageCollection::new();
        let mut content = rt::room!(FlatContent);
        Self::get_flat_content(&raw mut content, string.arrow().arrow().arrow(), &raw const no_gc);
        // DCHECK(content.is_flat());
        if FlatContent::is_one_byte(&raw const content) {
            let vec = FlatContent::to_one_byte_vector(&raw const content);
            return utf8_length_from_latin1(vec.begin() as *const i8, vec.size());
        }
        let vec = FlatContent::to_uc16_vector(&raw const content);
        let data = vec.begin();
        if validate_utf16(data, vec.size()) {
            return utf8_length_from_utf16(data, vec.size());
        }
        // TODO(419496232): Use simdutf once upstream bug is resolved.
        let mut utf8_length: usize = 0;
        let mut last_character = Utf16::NO_PREVIOUS_CHARACTER as u16;
        let range = FlatContent::to_uc16_vector(&raw const content);
        for c in rt::values(range.begin(), range.end()) {
            utf8_length = utf8_length.wrapping_add(Utf8::length(c as u32, last_character as i32) as usize);
            last_character = c;
        }
        utf8_length
    }

    /// Returns true if this string has no unpaired surrogates and false otherwise.
    #[inline]
    pub unsafe fn is_well_formed_unicode(isolate: *mut Isolate, mut string: DirectHandle<Self>) -> bool {
        // One-byte strings are definitionally well formed and cannot have unpaired
        // surrogates.
        if Self::is_one_byte_representation(string.arrow().arrow().arrow()) {
            return true;
        }
        // TODO(v8:13557): The two-byte case can be optimized by extending the
        // InstanceType. See
        // https://docs.google.com/document/d/15f-1c_Ysw3lvjy_Gx0SmmD9qeO8UuXuAbWIpWCnTDO8/
        string = Self::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, string, AllocationType::Young);
        if Self::is_one_byte_representation_underneath(string.deref()) {
            return true;
        }
        let no_gc = DisallowGarbageCollection::new();
        let mut flat = rt::room!(FlatContent);
        Self::get_flat_content(&raw mut flat, string.arrow().arrow().arrow(), &raw const no_gc);
        // DCHECK(flat.is_flat());
        let data = FlatContent::to_uc16_vector(&raw const flat).begin();
        !Utf16::has_unpaired_surrogate(data, Self::length(string.arrow().arrow().arrow()) as usize)
    }

    #[inline]
    pub unsafe fn get_char_vector(this: *mut Self, no_gc: *const DisallowGarbageCollection) -> ConstVector<u8> {
        let mut flat = rt::room!(FlatContent);
        Self::get_flat_content(&raw mut flat, this, no_gc);
        rt::dcheck!(FlatContent::is_one_byte(&raw const flat));
        FlatContent::to_one_byte_vector(&raw const flat)
    }
}

rt::forward!(String as GetCharVector<u8>: get_char_vector(this: *mut Self, no_gc: *const DisallowGarbageCollection) -> ConstVector<u8> = Self::get_char_vector);

impl String {
    #[inline]
    pub unsafe fn get_char_vector_u16(this: *mut Self, no_gc: *const DisallowGarbageCollection) -> ConstVector<u16> {
        let mut flat = rt::room!(FlatContent);
        Self::get_flat_content(&raw mut flat, this, no_gc);
        rt::dcheck!(FlatContent::is_two_byte(&raw const flat));
        FlatContent::to_uc16_vector(&raw const flat)
    }
}

rt::forward!(String as GetCharVector<u16>: get_char_vector(this: *mut Self, no_gc: *const DisallowGarbageCollection) -> ConstVector<u16> = Self::get_char_vector_u16);

impl SeqOneByteString {
    #[inline]
    // DCHECK(index >= 0 && index < length());
    pub unsafe fn get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u8 {
        *(Self::chars(this) as *const u8).offset(index as isize)
    }
}

rt::forward!(SeqOneByteString as Get<u8>: get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u8 = Self::get);

impl SeqOneByteString {
    #[inline]
    pub unsafe fn seq_one_byte_string_set(this: *mut Self, index: u32, value: u16) {
        rt::dcheck!(index >= 0);
        rt::dcheck!(index < String::length(&raw const (*this).base.base));
        rt::dcheck!(value as i32 <= String::MAX_ONE_BYTE_CHAR_CODE);
        *(Self::chars_mut(this) as *mut u8).offset(index as isize) = value as u8;
    }

    #[inline]
    pub unsafe fn seq_one_byte_string_set_chars(this: *mut Self, index: u32, string: *const u8, string_length: u32) {
        rt::dcheck!(index.wrapping_add(string_length) < String::length(&raw const (*this).base.base));
        let address = (Self::chars_mut(this) as *mut u8).offset(index as isize) as *mut rt::c_void;
        rt::memcpy(address, string as *const rt::c_void, string_length as usize);
    }

    /// Get the address of the characters in this string.
    #[inline]
    pub unsafe fn get_chars_address(this: *const Self) -> usize { (Self::chars(this) as *const u8).add(0) as usize }

    /// Get a pointer to the characters of the string. May only be called when a
    /// SharedStringAccessGuard is not needed (i.e. on the main thread or on
    /// read-only strings).
    #[inline(always)]
    // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(this));
    pub unsafe fn get_chars(this: *mut Self, no_gc: DisallowGarbageCollection) -> *mut u8 {
        Self::chars_mut(this) as *mut u8
    }
}

rt::forward!(SeqOneByteString as json_parser::GetChars<u8>: get_chars(this: *mut Self, no_gc: DisallowGarbageCollection) -> *mut u8 = Self::get_chars);

impl SeqOneByteString {
    /// Get a pointer to the characters of the string.
    #[inline(always)]
    pub unsafe fn get_chars_with_access_guard(
        this: *mut Self,
        no_gc: DisallowGarbageCollection,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> *mut u8 {
        Self::chars_mut(this) as *mut u8
    }
}

rt::forward!(SeqOneByteString as GetChars<u8>: get_chars(this: *mut Self, no_gc: DisallowGarbageCollection, access_guard: *const SharedStringAccessGuardIfNeeded) -> *mut u8 = Self::get_chars_with_access_guard);

impl SeqTwoByteString {
    /// Get the address of the characters in this string.
    #[inline]
    pub unsafe fn get_chars_address(this: *const Self) -> usize { (Self::chars(this) as *const u16).add(0) as usize }

    /// Get a pointer to the characters of the string. May only be called when a
    /// SharedStringAccessGuard is not needed (i.e. on the main thread or on
    /// read-only strings).
    #[inline]
    // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(this));
    pub unsafe fn get_chars(this: *mut Self, no_gc: DisallowGarbageCollection) -> *mut u16 {
        Self::chars_mut(this) as *mut u16
    }
}

rt::forward!(SeqTwoByteString as json_parser::GetChars<u16>: get_chars(this: *mut Self, no_gc: DisallowGarbageCollection) -> *mut u16 = Self::get_chars);

impl SeqTwoByteString {
    /// Get a pointer to the characters of the string.
    #[inline]
    pub unsafe fn get_chars_with_access_guard(
        this: *mut Self,
        no_gc: DisallowGarbageCollection,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> *mut u16 {
        Self::chars_mut(this) as *mut u16
    }
}

rt::forward!(SeqTwoByteString as GetChars<u16>: get_chars(this: *mut Self, no_gc: DisallowGarbageCollection, access_guard: *const SharedStringAccessGuardIfNeeded) -> *mut u16 = Self::get_chars_with_access_guard);

impl SeqTwoByteString {
    /// Dispatched behavior.
    #[inline]
    // DCHECK(index >= 0 && index < length());
    pub unsafe fn get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u16 {
        *(Self::chars(this) as *const u16).offset(index as isize)
    }
}

rt::forward!(SeqTwoByteString as Get<u16>: get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u16 = Self::get);

impl SeqTwoByteString {
    #[inline]
    pub unsafe fn seq_two_byte_string_set(this: *mut Self, index: u32, value: u16) {
        rt::dcheck!(index >= 0 && index < String::length(&raw const (*this).base.base));
        *(Self::chars_mut(this) as *mut u16).offset(index as isize) = value;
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

rt::forward!(SeqOneByteString as SizeFor: size_for(length: i32) -> i32 = Self::size_for);

impl SeqTwoByteString {
    #[inline(always)]
    pub unsafe fn size_for(length: i32) -> i32 { object_pointer_align!(Self::data_size_for(length)) }
}

rt::forward!(SeqTwoByteString as SizeFor: size_for(length: i32) -> i32 = Self::size_for);

impl SeqOneByteString {
    /// Due to ThinString rewriting, concurrent visitors need to read the length with
    /// acquire semantics.
    #[inline]
    pub unsafe fn allocated_size(this: *const Self) -> i32 {
        Self::size_for(String::length_with_acquire_load_tag(&raw const (*this).base.base, ACQUIRE_LOAD) as i32)
    }
}

impl SeqTwoByteString {
    #[inline]
    pub unsafe fn allocated_size(this: *const Self) -> i32 {
        Self::size_for(String::length_with_acquire_load_tag(&raw const (*this).base.base, ACQUIRE_LOAD) as i32)
    }
}

impl SlicedString {
    #[inline]
    pub unsafe fn parent(this: *const Self) -> Tagged<String> { (*this).parent.load() }

    #[inline]
    pub unsafe fn set_parent(this: *mut Self, parent: Tagged<String>, mode: WriteBarrierMode) {
        rt::dcheck!(is_seq_string_heap_object(parent.base) || is_external_string_heap_object(parent.base));
        TaggedMember::store(&raw mut (*this).parent, &raw mut (*this).base.base.base.base, parent, mode);
    }

    #[inline]
    pub unsafe fn offset(this: *const Self) -> i32 { (*this).offset.load_smi().value() }

    #[inline]
    pub unsafe fn set_offset(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).offset,
            &raw mut (*this).base.base.base.base,
            Smi::from_int(value),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }
}

impl ConsString {
    #[inline]
    pub unsafe fn first(this: *const Self) -> Tagged<String> { (*this).first.load() }

    #[inline]
    pub unsafe fn set_first(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        TaggedMember::store(&raw mut (*this).first, &raw mut (*this).base.base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn second(this: *const Self) -> Tagged<String> { (*this).second.load() }

    #[inline]
    pub unsafe fn set_second(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        TaggedMember::store(&raw mut (*this).second, &raw mut (*this).base.base.base.base, value, mode);
    }

    /// Doesn't check that the result is a string, even in debug mode.  This is
    /// useful during GC where the mark bits confuse the checks.
    #[inline]
    pub unsafe fn unchecked_first(this: *const Self) -> TaggedObject {
        TaggedObject::from_tagged_impl((*this).first.load().base.base)
    }

    /// Doesn't check that the result is a string, even in debug mode.  This is
    /// useful during GC where the mark bits confuse the checks.
    #[inline]
    pub unsafe fn unchecked_second(this: *const Self) -> TaggedObject {
        TaggedObject::from_tagged_impl(
            TaggedMember::relaxed_load::<Tagged<String>>(&raw const (*this).second).base.base,
        )
    }

    #[inline(always)]
    pub unsafe fn is_flat(this: *const Self) -> bool { String::length(Self::second(this).arrow()) == 0 }
}

impl ThinString {
    #[inline]
    pub unsafe fn actual(this: *const Self) -> Tagged<InternalizedString> { (*this).actual.load() }

    #[inline]
    pub unsafe fn set_actual(this: *mut Self, value: Tagged<InternalizedString>, mode: WriteBarrierMode) {
        TaggedMember::store(&raw mut (*this).actual, &raw mut (*this).base.base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn unchecked_actual(this: *const Self) -> TaggedHeapObject { (*this).actual.load().base }
}

impl ExternalString {
    /// Return whether the external string data pointer is not cached.
    #[inline]
    pub unsafe fn is_uncached(this: *const Self) -> bool {
        let type_ = Map::instance_type(HeapObject::map(&raw const (*this).base.base.base.base.base).arrow());
        (type_ as u32 & UNCACHED_EXTERNAL_STRING_MASK) == kUncachedExternalStringTag
    }

    #[inline]
    pub unsafe fn init_pointer_table_fields(this: *mut Self, isolate: *mut Isolate) {
        CppHeapPointerMember::setup_lazily_initialized(&raw mut (*this).base.resource);
        if Self::is_uncached(this) {
            return;
        }
        ExternalPointerMember::init(
            &raw mut (*this).resource_data,
            HeapObject::address(&raw const (*this).base.base.base.base.base),
            IsolateForSandbox::new(isolate),
            NULL_ADDRESS,
        );
    }

    #[inline]
    pub unsafe fn visit_external_pointers(this: *mut Self, visitor: *mut ObjectVisitor) {
        if Self::is_uncached(this) {
            return;
        }
        ObjectVisitor::dyn_visit_external_pointer(
            visitor,
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base.base.base),
            ExternalPointerSlot::from_1_1(&raw mut (*this).resource_data),
        );
    }

    #[inline]
    pub unsafe fn resource_wrapper(this: *const Self, isolate: *mut Isolate) -> *mut ExternalStringResourceWrapper {
        CppHeapPointerMember::load(
            &raw const (*this).base.resource,
            IsolateForPointerCompression::new(isolate),
            CppHeapPointerTagRange::new(EXTERNAL_STRING_RESOURCE_TAG),
        ) as *mut ExternalStringResourceWrapper
    }

    /// The underlying resource, or null if there is none.
    #[inline]
    pub unsafe fn resource(this: *const Self, isolate: *mut Isolate) -> *mut ExternalStringResourceBase {
        let wrapper = Self::resource_wrapper(this, isolate);
        if !wrapper.is_null() { ExternalStringResourceWrapper::resource(wrapper) } else { ptr::null_mut() }
    }

    /// Used in the serializer/deserializer.
    #[inline]
    pub unsafe fn init_resource_data_after_deserialization(this: *mut Self, isolate: *mut Isolate) {
        if !Self::is_uncached(this) {
            // DCHECK_EQ(resource_data.load_encoded(), NULL_EXTERNAL_POINTER);
            ExternalPointerMember::init(
                &raw mut (*this).resource_data,
                HeapObject::address(&raw const (*this).base.base.base.base.base),
                IsolateForSandbox::new(isolate),
                NULL_ADDRESS,
            );
        }
        let value = Self::resource(this, isolate);
        Self::update_data_cache(this, isolate, value);
    }

    /// Installs the already allocated `wrapper`.
    #[inline]
    pub unsafe fn set_resource_wrapper(
        this: *mut Self,
        isolate: *mut Isolate,
        wrapper: *mut ExternalStringResourceWrapper,
    ) {
        rt::dcheck!(!wrapper.is_null());
        CppHeapPointerMember::store_lazy(
            &raw mut (*this).base.resource,
            IsolateForPointerCompression::new(isolate),
            wrapper as usize,
            EXTERNAL_STRING_RESOURCE_TAG,
        );
        // TODO(crbug.com/42203417): Find a better solution for
        // cppgc-young-generation, as the string added to the remembered set might
        // become a thin string by the time of the GC.
        WriteBarrier::for_cpp_heap_pointer(
            TaggedUnion::from_tagged(Tagged::from_ptr(this)),
            CppHeapPointerSlot::from_cpp_heap_pointer_member(&raw mut (*this).base.resource),
            wrapper as *mut rt::c_void,
        );
        Self::update_data_cache(this, isolate, ExternalStringResourceWrapper::resource(wrapper));
    }

    #[cfg(not(feature = "libv8.so"))]
    /// Update the pointer cache to the external character array.
    /// The cached pointer is always valid, as the external character array does
    /// not move during lifetime.  Deserialization is the only exception, after
    /// which the pointer cache has to be refreshed.
    #[inline]
    pub unsafe fn update_data_cache(this: *mut Self, isolate: *mut Isolate, resource: *mut ExternalStringResourceBase) {
        if is_heap_object::<ExternalOneByteString, CastTraitsExternalOneByteString>(
            &raw const (*this).base.base.base.base.base,
        ) {
            Self::update_data_cache_impl(this, isolate, resource as *mut ExternalOneByteStringResource);
        } else {
            Self::update_data_cache_impl(this, isolate, resource as *mut ExternalStringResource);
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
pub trait Data<T>: Sized {
    unsafe fn data(this: *const Self) -> *const T;
}

#[cfg(not(feature = "libv8.so"))]
pub trait UpdateDataCache: Sized {
    unsafe fn update_data_cache(this: *mut Self);
}

impl ExternalString {
    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn update_data_cache_impl<Resource: Copy, T: Copy>(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut Resource,
    ) where
        Resource: UpdateDataCache + Data<T>,
    {
        if Self::is_uncached(this) {
            if ExternalStringResourceBase::dyn_is_cacheable(resource as *const ExternalStringResourceBase) {
                <Resource as UpdateDataCache>::update_data_cache(resource);
            }
        } else {
            ExternalPointerMember::store(
                &raw mut (*this).resource_data,
                IsolateForSandbox::new(isolate),
                <Resource as Data<T>>::data(resource) as usize,
            );
        }
    }

    /// Releases the ownership of the resource, if any, to the caller.
    #[inline]
    pub unsafe fn release_resource_for_testing(
        this: *mut Self,
        isolate: *mut Isolate,
    ) -> *mut ExternalStringResourceBase {
        let wrapper = Self::resource_wrapper(this, isolate);
        if !wrapper.is_null() { ExternalStringResourceWrapper::release_resource(wrapper) } else { ptr::null_mut() }
    }
}

impl ExternalOneByteString {
    /// The underlying resource.
    #[inline]
    pub unsafe fn resource(this: *const Self) -> *const ExternalOneByteStringResource {
        ExternalString::resource(this as *const ExternalString, Isolate::Current())
            as *const ExternalOneByteStringResource
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_chars(this: *const Self) -> *const u8 {
        let res = Self::resource(this);
        if ExternalString::is_uncached(this as *const ExternalString) {
            if ExternalStringResourceBase::dyn_is_cacheable(res as *const ExternalStringResourceBase) {
                // TODO(solanes): Teach TurboFan/CSA to not bailout to the runtime to
                // avoid this call.
                return ExternalOneByteStringResource::cached_data(res) as *const u8;
            }
        }
        ExternalOneByteStringResource::data(res) as *const u8
    }
}

rt::forward!(ExternalOneByteString as json_stringifier::GetChars<u8>: get_chars(this: *const Self) -> *const u8 = Self::get_chars);

impl ExternalOneByteString {
    /// Dispatched behavior.
    #[inline]
    // DCHECK(index >= 0 && index < length());
    pub unsafe fn get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u8 {
        *Self::get_chars(this).offset(index as isize)
    }
}

rt::forward!(ExternalOneByteString as Get<u8>: get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u8 = Self::get);

impl ExternalTwoByteString {
    /// The underlying string resource.
    #[inline]
    pub unsafe fn resource(this: *const Self) -> *const ExternalStringResource {
        ExternalString::resource(this as *const ExternalString, Isolate::Current()) as *const ExternalStringResource
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn get_chars(this: *const Self) -> *const u16 {
        let res = Self::resource(this);
        if ExternalString::is_uncached(this as *const ExternalString) {
            if ExternalStringResourceBase::dyn_is_cacheable(res as *const ExternalStringResourceBase) {
                // TODO(solanes): Teach TurboFan/CSA to not bailout to the runtime to
                // avoid this call.
                return ExternalStringResource::cached_data(res);
            }
        }
        ExternalStringResource::data(res)
    }
}

rt::forward!(ExternalTwoByteString as json_stringifier::GetChars<u16>: get_chars(this: *const Self) -> *const u16 = Self::get_chars);

impl ExternalTwoByteString {
    /// Dispatched behavior.
    #[inline]
    // DCHECK(index >= 0 && index < length());
    pub unsafe fn get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u16 {
        *Self::get_chars(this).offset(index as isize)
    }
}

rt::forward!(ExternalTwoByteString as Get<u16>: get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u16 = Self::get);

impl ConsStringIterator {
    #[inline]
    pub unsafe fn offset_for_depth(depth: i32) -> i32 { depth & Self::DEPTH_MASK }

    #[inline]
    pub unsafe fn push_left(this: *mut Self, string: Tagged<ConsString>) {
        let v = (*this).depth;
        (*this).depth = v.wrapping_add(1);
        *(&raw mut (*this).frames as *mut Tagged<ConsString>).offset((v & Self::DEPTH_MASK) as isize) = string;
    }

    #[inline]
    pub unsafe fn push_right(this: *mut Self, string: Tagged<ConsString>) {
        // Inplace update.
        *(&raw mut (*this).frames as *mut Tagged<ConsString>)
            .offset(((*this).depth.wrapping_sub(1) & Self::DEPTH_MASK) as isize) = string;
    }

    #[inline]
    pub unsafe fn adjust_maximum_depth(this: *mut Self) {
        if (*this).depth > (*this).maximum_depth {
            (*this).maximum_depth = (*this).depth;
        }
    }

    #[inline]
    pub unsafe fn pop(this: *mut Self) {
        rt::dcheck!((*this).depth > 0);
        rt::dcheck!((*this).depth <= (*this).maximum_depth);
        (*this).depth = (*this).depth.wrapping_sub(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringCharacterStream {
    pub iter: ConsStringIterator,
    pub is_one_byte: bool,
    pub buffer8: *const u8,
    pub end: *const u8,
    pub access_guard: SharedStringAccessGuardIfNeeded,
}

impl StringCharacterStream {
    #[inline(always)]
    pub unsafe fn buffer16(&self) -> *mut *const u16 { &raw const self.buffer8 as *mut *const u16 }
}

impl StringCharacterStream {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { SharedStringAccessGuardIfNeeded::destroy(&raw mut (*this).access_guard); }
}

impl rt::Destroy for StringCharacterStream {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringCharacterStream) { StringCharacterStream::destroy(this) }
}

impl StringCharacterStream {
    #[inline]
    pub unsafe fn get_next(this: *mut Self) -> u16 {
        rt::dcheck!(!(*this).buffer8.is_null() && !(*this).end.is_null());
        // Advance cursor if needed.
        if (*this).buffer8 == (*this).end {
            Self::has_more(this);
        }
        rt::dcheck!((*this).buffer8 < (*this).end);
        (if (*this).is_one_byte {
            let v = (*this).buffer8;
            (*this).buffer8 = v.add(1);
            *v as i32
        } else {
            let p = (*this).buffer16();
            let v = *p;
            *p = v.add(1);
            *v as i32
        }) as u16
    }
}

rt::forward!(StringCharacterStream as GetNext: get_next(this: *mut Self) -> u16 = Self::get_next);

impl StringCharacterStream {
    /// TODO(solanes, v8:7790, chromium:1166095): Assess if we need to use
    /// Isolate/LocalIsolate and pipe them through, instead of using the slow
    /// version of the SharedStringAccessGuardIfNeeded.
    #[inline]
    pub unsafe fn construct(this: *mut Self, string: Tagged<String>, offset: u32) {
        ConsStringIterator::construct(&raw mut (*this).iter);
        (*this).is_one_byte = false;
        SharedStringAccessGuardIfNeeded::construct_from_string(&raw mut (*this).access_guard, string);
        Self::reset(this, string, offset);
    }

    #[inline]
    pub unsafe fn reset(this: *mut Self, mut string: Tagged<String>, mut offset: u32) {
        (*this).buffer8 = ptr::null();
        (*this).end = ptr::null();
        let cons_string = String::visit_flat_visitor(this, string, offset, &raw const (*this).access_guard);
        ConsStringIterator::reset(&raw mut (*this).iter, cons_string, offset);
        if !cons_string.base.is_null() {
            string = ConsStringIterator::next(&raw mut (*this).iter, &raw mut offset);
            if !string.base.is_null() {
                String::visit_flat_visitor(this, string, offset, &raw const (*this).access_guard);
            }
        }
    }

    #[inline]
    pub unsafe fn has_more(this: *mut Self) -> bool {
        if (*this).buffer8 != (*this).end {
            return true;
        }
        let mut offset: u32 = 0;
        let string = ConsStringIterator::next(&raw mut (*this).iter, &raw mut offset);
        rt::dcheck!(offset == 0);
        if string.base.is_null() {
            return false;
        }
        String::visit_flat_visitor(this, string, 0, &raw const (*this).access_guard);
        rt::dcheck!((*this).buffer8 != (*this).end);
        true
    }
}

rt::forward!(StringCharacterStream as HasMore: has_more(this: *mut Self) -> bool = Self::has_more);

impl StringCharacterStream {
    #[inline]
    pub unsafe fn visit_one_byte_string(this: *mut Self, chars: *const u8, length: i32) {
        (*this).is_one_byte = true;
        (*this).buffer8 = chars;
        (*this).end = chars.offset(length as isize);
    }
}

rt::forward!(StringCharacterStream as VisitOneByteString: visit_one_byte_string(this: *mut Self, chars: *const u8, length: i32) = Self::visit_one_byte_string);

impl StringCharacterStream {
    #[inline]
    pub unsafe fn visit_two_byte_string(this: *mut Self, chars: *const u16, length: i32) {
        (*this).is_one_byte = false;
        *(*this).buffer16() = chars;
        (*this).end = chars.offset(length as isize) as *const u8;
    }
}

rt::forward!(StringCharacterStream as VisitTwoByteString: visit_two_byte_string(this: *mut Self, chars: *const u16, length: i32) = Self::visit_two_byte_string);

impl StringCharacterStream {
    /// Counts the number of UTF-8 bytes for `length` characters,
    /// advancing the stream
    #[inline]
    pub unsafe fn count_utf8_bytes(this: *mut Self, n_chars: u32) -> usize {
        let mut utf8_bytes: usize = 0;
        let mut remaining_chars = n_chars;
        let mut last = Utf16::NO_PREVIOUS_CHARACTER as u16;
        while Self::has_more(this) && {
            let v = remaining_chars;
            remaining_chars = v.wrapping_sub(1);
            v
        } != 0
        {
            let character = Self::get_next(this);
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
    pub unsafe fn write_utf8_bytes(this: *mut Self, n_chars: u32, output: *mut i8, output_capacity: usize) -> usize {
        let mut pos: usize = 0;
        let mut remaining_chars = n_chars;
        let mut last = Utf16::NO_PREVIOUS_CHARACTER as u16;
        while Self::has_more(this) && {
            let v = remaining_chars;
            remaining_chars = v.wrapping_sub(1);
            v
        } != 0
        {
            let mut character = Self::get_next(this);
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
            let _cmp =
                cmp_le_impl_u32_usize(Utf8::length(character as u32, last as i32), output_capacity.wrapping_sub(pos));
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
    pub unsafe fn as_array_index(this: *mut Self, index: *mut u32) -> bool {
        let field = Name::raw_hash_field(this as *const Name);
        if Name::contains_cached_array_index(field) {
            *index = StringHasher::decode_array_index_from_hash_field_with_seed(
                field,
                HashSeed::from_read_only_roots(
                    ReadOnlyHeap::early_get_read_only_roots(TaggedHeapObject::from_heap_object(
                        &raw const (*this).base.base.base,
                    ))
                    .base,
                ),
            );
            return true;
        }
        if Name::is_hash_field_computed(field) && !Name::is_integer_index(field) {
            return false;
        }
        Self::slow_as_array_index(this, index)
    }

    /// "integer index": the string is the decimal representation of an
    /// integer in the range of a size_t. Useful for TypedArray accesses.
    #[inline]
    pub unsafe fn as_integer_index(this: *mut Self, index: *mut usize) -> bool {
        let field = Name::raw_hash_field(this as *const Name);
        if Name::contains_cached_array_index(field) {
            *index = StringHasher::decode_array_index_from_hash_field_with_seed(
                field,
                HashSeed::from_read_only_roots(
                    ReadOnlyHeap::early_get_read_only_roots(TaggedHeapObject::from_heap_object(
                        &raw const (*this).base.base.base,
                    ))
                    .base,
                ),
            ) as usize;
            return true;
        }
        if Name::is_hash_field_computed(field) && !Name::is_integer_index(field) {
            return false;
        }
        Self::slow_as_integer_index(this, index)
    }
}

impl Name {
    /// Conversion.
    /// The following methods are defined on the Name class for convenience,
    /// but implemented here because they depend on String methods defined
    /// in this file.
    #[inline]
    pub unsafe fn is_array_index(this: *mut Self) -> bool {
        let mut index: u32 = 0;
        Self::as_array_index(this, &raw mut index)
    }

    #[inline]
    pub unsafe fn as_array_index(this: *mut Self, index: *mut u32) -> bool {
        is_heap_object::<String, CastTraitsString>(&raw const (*this).base.base)
            && String::as_array_index(
                cast_ptr::<String, _, Tagged<Self>>(this, SourceLocation::current_if_debug()).arrow(),
                index,
            )
    }

    #[inline]
    pub unsafe fn as_integer_index(this: *mut Self, index: *mut usize) -> bool {
        is_heap_object::<String, CastTraitsString>(&raw const (*this).base.base)
            && String::as_integer_index(
                cast_ptr::<String, _, Tagged<Self>>(this, SourceLocation::current_if_debug()).arrow(),
                index,
            )
    }
}

impl SubStringRange {
    #[inline]
    pub unsafe fn new(
        string: Tagged<String>,
        no_gc: *const DisallowGarbageCollection,
        first: i32,
        length: i32,
    ) -> Self {
        Self {
            string,
            first,
            length: if length == -1 { String::length(string.arrow()) } else { length as u32 } as i32,
            no_gc,
        }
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
    pub unsafe fn deref(this: *mut Self) -> u16 { FlatContent::get(&raw const (*this).content, (*this).offset as u32) }

    #[inline]
    pub unsafe fn ne(this: *const Self, other: *const Self) -> bool {
        !FlatContent::uses_same_string(&raw const (*this).content, &raw const (*other).content)
            || (*this).offset != (*other).offset
    }

    #[inline]
    pub unsafe fn inc(this: *mut Self) -> *mut Self {
        (*this).offset = (*this).offset.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn new(from: Tagged<String>, offset: i32, no_gc: *const DisallowGarbageCollection) -> Self {
        let mut this = Self { content: rt::room!(FlatContent), offset: 0 };
        String::get_flat_content(&raw mut this.content, from.arrow(), no_gc);
        this.offset = offset;
        this
    }
}

impl SubStringRange {
    #[inline]
    pub unsafe fn begin(ret: *mut SubStringRangeIterator, this: *mut Self) {
        *ret = SubStringRangeIterator::new((*this).string, (*this).first, (*this).no_gc);
    }

    #[inline]
    pub unsafe fn end(ret: *mut SubStringRangeIterator, this: *mut Self) {
        *ret = SubStringRangeIterator::new((*this).string, (*this).first.wrapping_add((*this).length), (*this).no_gc);
    }
}

impl SeqOneByteString {
    /// Initializes padding bytes. Potentially zeros tail of the payload too!
    #[inline]
    pub unsafe fn clear_padding_destructively(this: *mut Self, length: u32) {
        // Ensure we are not killing the map word, which is already set at this point
        const {
            assert!(
                (((size_of::<Self>() + 0 * size_of::<u8>()) as i32 as isize + OBJECT_ALIGNMENT_MASK)
                    & !OBJECT_ALIGNMENT_MASK) as i32 as isize
                    >= OBJECT_ALIGNMENT + TAGGED_SIZE as isize
            )
        };
        rt::memset_inline(
            (this as *mut i8).offset(Self::size_for(length as i32) as isize).offset(OBJECT_ALIGNMENT.wrapping_neg())
                as *mut rt::c_void,
            0i32,
            OBJECT_ALIGNMENT as usize,
        );
    }
}

rt::forward!(SeqOneByteString as ClearPaddingDestructively: clear_padding_destructively(this: *mut Self, length: u32) = Self::clear_padding_destructively);

impl SeqTwoByteString {
    /// Initializes padding bytes. Potentially zeros tail of the payload too!
    #[inline]
    pub unsafe fn clear_padding_destructively(this: *mut Self, length: u32) {
        // Ensure we are not killing the map word, which is already set at this point
        const {
            assert!(
                (((size_of::<Self>() + 0 * size_of::<u16>()) as i32 as isize + OBJECT_ALIGNMENT_MASK)
                    & !OBJECT_ALIGNMENT_MASK) as i32 as isize
                    >= OBJECT_ALIGNMENT + TAGGED_SIZE as isize
            )
        };
        rt::memset_inline(
            (this as *mut i8).offset(Self::size_for(length as i32) as isize).offset(OBJECT_ALIGNMENT.wrapping_neg())
                as *mut rt::c_void,
            0i32,
            OBJECT_ALIGNMENT as usize,
        );
    }
}

rt::forward!(SeqTwoByteString as ClearPaddingDestructively: clear_padding_destructively(this: *mut Self, length: u32) = Self::clear_padding_destructively);

impl String {
    /// Returns true if string can be internalized without copying. In such cases
    /// the string is inserted into the string table and its map is changed to an
    /// internalized equivalent.
    #[inline]
    pub unsafe fn is_in_place_internalizable(string: Tagged<Self>) -> bool {
        Self::is_in_place_internalizable_instance_type(Map::instance_type(
            HeapObject::map(string.arrow() as *const HeapObject).arrow(),
        ))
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
        SeqOneByteString::allocated_size(unchecked_cast_heap_object::<Tagged<SeqOneByteString>>(raw_object).arrow())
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
        SeqTwoByteString::allocated_size(unchecked_cast_heap_object::<Tagged<SeqTwoByteString>>(raw_object).arrow())
    }
}

rt::forward!(SeqTwoByteStringBodyDescriptor as SizeOf<0, 0>: size_of_(map: Tagged<Map>, raw_object: TaggedHeapObject) -> i32 = Self::size_of);

impl String {
    pub unsafe fn slow_share_direct_handle(isolate: *mut Isolate, source: DirectHandle<Self>) -> DirectHandle<Self> {
        // DCHECK(v8_flags.shared_strings);
        let flat = Self::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, source, AllocationType::SharedOld);
        // Do not recursively call Share, so directly compute the sharing strategy for
        // the flat string, which could already be a copy or an existing string from
        // e.g. a shortcut ConsString.
        let mut new_map = MaybeDirectHandle::<Map>::new();
        match factory::Factory::compute_sharing_strategy_for_string(Isolate::factory(isolate), flat, &raw mut new_map) {
            StringTransitionStrategy::Copy => {}
            StringTransitionStrategy::InPlace => {
                // A relaxed write is sufficient here, because at this point the string
                // has not yet escaped the current thread.
                // DCHECK(HeapLayout::in_any_shared_space(*flat));
                HeapObject::set_map_no_write_barrier(
                    flat.arrow().arrow().arrow() as *mut HeapObject,
                    isolate,
                    new_map.to_handle_checked().deref(),
                );
                return flat;
            }
            StringTransitionStrategy::AlreadyTransitioned => return flat,
        }
        let length = Self::length(flat.arrow().arrow().arrow());
        if Self::is_one_byte_representation(flat.arrow().arrow().arrow()) {
            let copy = DirectHandle::from_handle(
                FactoryBase::new_raw_shared_one_byte_string(
                    Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                    length,
                )
                .to_handle_checked(),
            );
            let no_gc = DisallowGarbageCollection::new();
            Self::write_to_flat(
                flat.deref(),
                SeqOneByteString::get_chars(copy.arrow().arrow().arrow(), no_gc),
                0,
                length,
            );
            return DirectHandle::from_direct_handle_seq_one_byte_string(copy);
        }
        let copy = DirectHandle::from_handle(
            FactoryBase::new_raw_shared_two_byte_string(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                length,
            )
            .to_handle_checked(),
        );
        let no_gc = DisallowGarbageCollection::new();
        Self::write_to_flat(flat.deref(), SeqTwoByteString::get_chars(copy.arrow().arrow().arrow(), no_gc), 0, length);
        DirectHandle::from_direct_handle_seq_two_byte_string(copy)
    }

    pub unsafe fn slow_share_handle(isolate: *mut Isolate, source: Handle<Self>) -> Handle<Self> {
        // DCHECK(v8_flags.shared_strings);
        let flat = Self::flatten_isolate::<_, Handle<ConsString>>(isolate, source, AllocationType::SharedOld);
        // Do not recursively call Share, so directly compute the sharing strategy for
        // the flat string, which could already be a copy or an existing string from
        // e.g. a shortcut ConsString.
        let mut new_map = MaybeDirectHandle::<Map>::new();
        match factory::Factory::compute_sharing_strategy_for_string(
            Isolate::factory(isolate),
            DirectHandle::from_handle(flat),
            &raw mut new_map,
        ) {
            StringTransitionStrategy::Copy => {}
            StringTransitionStrategy::InPlace => {
                // A relaxed write is sufficient here, because at this point the string
                // has not yet escaped the current thread.
                // DCHECK(HeapLayout::in_any_shared_space(*flat));
                HeapObject::set_map_no_write_barrier(
                    flat.arrow().arrow() as *mut HeapObject,
                    isolate,
                    new_map.to_handle_checked().deref(),
                );
                return flat;
            }
            StringTransitionStrategy::AlreadyTransitioned => return flat,
        }
        let length = Self::length(flat.arrow().arrow());
        if Self::is_one_byte_representation(flat.arrow().arrow()) {
            let copy = FactoryBase::new_raw_shared_one_byte_string(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                length,
            )
            .to_handle_checked();
            let no_gc = DisallowGarbageCollection::new();
            Self::write_to_flat(flat.deref(), SeqOneByteString::get_chars(copy.arrow().arrow(), no_gc), 0, length);
            return Handle::from_handle(copy);
        }
        let copy = FactoryBase::new_raw_shared_two_byte_string(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            length,
        )
        .to_handle_checked();
        let no_gc = DisallowGarbageCollection::new();
        Self::write_to_flat(flat.deref(), SeqTwoByteString::get_chars(copy.arrow().arrow(), no_gc), 0, length);
        Handle::from_handle(copy)
    }
}

pub unsafe fn migrate_external_string(isolate: *mut Isolate, string: Tagged<String>, internalized: Tagged<String>) {
    let from_wrapper = ExternalString::resource_wrapper(
        cast::<ExternalString, String, _, Tagged<ExternalString>>(string).arrow(),
        isolate,
    );
    rt::dcheck!(!from_wrapper.is_null());
    let mut to = <Tagged<ExternalString>>::new();
    if !try_cast_tagged::<ExternalString, _, _, _, CastTraitsExternalString, _>(internalized, &raw mut to) {
        // Duped into an existing non-external string.
        return;
    }
    if !ExternalString::resource_wrapper(to.arrow(), isolate).is_null() {
        // Duped into an existing external string.
        return;
    }
    // |internalized| is a new copy of |string|; hand over the wrapper.
    ExternalString::set_resource_wrapper(to.arrow(), isolate, from_wrapper);
}

impl ExternalString {
    pub unsafe fn init_pointer_table_fields_during_externalization(
        this: *mut Self,
        new_map: Tagged<Map>,
        isolate: *mut Isolate,
    ) {
        CppHeapPointerMember::setup_lazily_initialized(&raw mut (*this).base.resource);
        let is_uncached =
            (Map::instance_type(new_map.arrow()) as u32 & UNCACHED_EXTERNAL_STRING_MASK) == kUncachedExternalStringTag;
        if !is_uncached {
            ExternalPointerMember::init(
                &raw mut (*this).resource_data,
                HeapObject::address(&raw const (*this).base.base.base.base.base),
                IsolateForSandbox::new(isolate),
                NULL_ADDRESS,
            );
        }
    }
}

impl String {
    pub unsafe fn make_thin_isolate(this: *mut Self, isolate: *mut Isolate, internalized: Tagged<InternalizedString>) {
        let no_gc = DisallowGarbageCollection::new();
        // DCHECK_NE(this, internalized);
        synchronization_point!(string_view::of(c"MakeThinString"));
        let initial_map = HeapObject::map_with_tag(&raw const (*this).base.base.base, ACQUIRE_LOAD);
        let initial_shape = StringShape::from_map(initial_map);
        // DCHECK(!initial_shape.is_thin());
        let mut may_contain_recorded_slots = initial_shape.is_indirect();
        // Recorded slots never live on young-generation pages, so for a young string
        // there is nothing to remove. Checking that here lets
        // Heap::notify_object_size_change() skip its call to
        // Heap::clear_recorded_slot_range() for a sizable fraction of all transitions: a
        // freshly built cons or sliced string that gets internalized has often never
        // been promoted.
        if may_contain_recorded_slots && HeapLayout::in_young_generation_heap_object(Tagged::from_ptr(this).base) {
            may_contain_recorded_slots = false;
        }
        let old_size = HeapObject::size_from_map(&raw const (*this).base.base.base, initial_map);
        let roots = roots::ReadOnlyRoots::from_isolate(isolate);
        let target_map = <Tagged<Map>>::from_tagged_read_only(
            if Self::is_one_byte_representation(internalized.arrow() as *const Self) {
                roots.thin_one_byte_string_map()
            } else {
                roots.thin_two_byte_string_map()
            },
        );
        if initial_shape.is_external() {
            // Notify GC about the layout change before the transition to avoid
            // concurrent marking from observing any in-between state (e.g.
            // ExternalString map where the resource field is overwritten with a
            // tagged pointer).
            // ExternalString -> ThinString transitions can only happen on the
            // main-thread.
            Heap::notify_object_layout_change(
                Isolate::heap_mut(Isolate::as_isolate(isolate)),
                Tagged::from_ptr(this).base,
                &raw const no_gc,
                InvalidateRecordedSlots::new(true),
                InvalidateExternalPointerSlots::new(true),
                size_of::<ThinString>() as i32,
            );
            migrate_external_string(
                Isolate::as_isolate(isolate),
                Tagged::from_ptr(this),
                Tagged::from_tagged(internalized),
            );
        }
        // Update actual first and then do release store on the map word. This ensures
        // that the concurrent marker will read the pointer when visiting a
        // ThinString.
        let thin = unchecked_cast_2::<_, Tagged<ThinString>>(Tagged::from_ptr(this));
        ThinString::set_actual(thin.arrow(), internalized, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // DCHECK_GE(old_size, sizeof(ThinString));
        let size_delta = old_size.wrapping_sub(size_of::<ThinString>() as i32);
        if size_delta != 0 {
            if !HeapLayout::in_any_large_space(thin.base) {
                Heap::notify_object_size_change(
                    Isolate::heap_mut(isolate),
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
            HeapObject::set_map_isolate(&raw mut (*this).base.base.base, isolate, target_map, RELEASE_STORE);
        } else {
            HeapObject::set_map_safe_transition(&raw mut (*this).base.base.base, isolate, target_map, RELEASE_STORE);
        }
    }

    pub unsafe fn make_thin_local_isolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        internalized: Tagged<InternalizedString>,
    ) {
        let no_gc = DisallowGarbageCollection::new();
        // DCHECK_NE(this, internalized);
        synchronization_point!(string_view::of(c"MakeThinString"));
        let initial_map = HeapObject::map_with_tag(&raw const (*this).base.base.base, ACQUIRE_LOAD);
        let initial_shape = StringShape::from_map(initial_map);
        // DCHECK(!initial_shape.is_thin());
        let mut may_contain_recorded_slots = initial_shape.is_indirect();
        // Recorded slots never live on young-generation pages, so for a young string
        // there is nothing to remove. Checking that here lets
        // Heap::notify_object_size_change() skip its call to
        // Heap::clear_recorded_slot_range() for a sizable fraction of all transitions: a
        // freshly built cons or sliced string that gets internalized has often never
        // been promoted.
        if may_contain_recorded_slots && HeapLayout::in_young_generation_heap_object(Tagged::from_ptr(this).base) {
            may_contain_recorded_slots = false;
        }
        let old_size = HeapObject::size_from_map(&raw const (*this).base.base.base, initial_map);
        let roots = roots::ReadOnlyRoots::from_local_isolate(isolate);
        let target_map = <Tagged<Map>>::from_tagged_read_only(
            if Self::is_one_byte_representation(internalized.arrow() as *const Self) {
                roots.thin_one_byte_string_map()
            } else {
                roots.thin_two_byte_string_map()
            },
        );
        if initial_shape.is_external() {
            // Notify GC about the layout change before the transition to avoid
            // concurrent marking from observing any in-between state (e.g.
            // ExternalString map where the resource field is overwritten with a
            // tagged pointer).
            // ExternalString -> ThinString transitions can only happen on the
            // main-thread.
            Heap::notify_object_layout_change(
                Isolate::heap_mut(LocalIsolate::as_isolate(isolate)),
                Tagged::from_ptr(this).base,
                &raw const no_gc,
                InvalidateRecordedSlots::new(true),
                InvalidateExternalPointerSlots::new(true),
                size_of::<ThinString>() as i32,
            );
            migrate_external_string(
                LocalIsolate::as_isolate(isolate),
                Tagged::from_ptr(this),
                Tagged::from_tagged(internalized),
            );
        }
        // Update actual first and then do release store on the map word. This ensures
        // that the concurrent marker will read the pointer when visiting a
        // ThinString.
        let thin = unchecked_cast_2::<_, Tagged<ThinString>>(Tagged::from_ptr(this));
        ThinString::set_actual(thin.arrow(), internalized, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        // DCHECK_GE(old_size, sizeof(ThinString));
        let size_delta = old_size.wrapping_sub(size_of::<ThinString>() as i32);
        if size_delta != 0 {
            if !HeapLayout::in_any_large_space(thin.base) {
                LocalHeap::notify_object_size_change(
                    LocalIsolate::heap_mut(isolate),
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
            HeapObject::set_map_isolate(&raw mut (*this).base.base.base, isolate, target_map, RELEASE_STORE);
        } else {
            HeapObject::set_map_safe_transition(&raw mut (*this).base.base.base, isolate, target_map, RELEASE_STORE);
        }
    }
}

rt::forward!(String as MakeThin<Isolate>: make_thin(this: *mut Self, isolate: *mut Isolate, internalized: Tagged<InternalizedString>) = Self::make_thin_isolate);
rt::forward!(String as MakeThin<LocalIsolate>: make_thin(this: *mut Self, isolate: *mut LocalIsolate, internalized: Tagged<InternalizedString>) = Self::make_thin_local_isolate);

pub unsafe fn compute_external_string_map_no_is_one_byte(
    isolate: *mut Isolate,
    string: Tagged<String>,
    size: i32,
) -> Tagged<Map> {
    let roots = roots::ReadOnlyRoots::from_isolate(isolate);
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
    isolate: *mut Isolate,
    string: Tagged<String>,
    size: i32,
) -> Tagged<Map> {
    let roots = roots::ReadOnlyRoots::from_isolate(isolate);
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

rt::forward!(*mut Isolate as ComputeExternalStringMap<false>: compute_external_string_map(isolate: Self, string: Tagged<String>, size: i32) -> Tagged<Map> = compute_external_string_map_no_is_one_byte);
rt::forward!(*mut Isolate as ComputeExternalStringMap<true>: compute_external_string_map(isolate: Self, string: Tagged<String>, size: i32) -> Tagged<Map> = compute_external_string_map_is_one_byte);

pub trait ComputeExternalStringMap<const IS_ONE_BYTE: bool>: Sized {
    unsafe fn compute_external_string_map(isolate: *mut Isolate, string: Tagged<String>, size: i32) -> Tagged<Map>;
}

impl String {
    pub unsafe fn make_external(
        isolate: *mut Isolate,
        string: DirectHandle<Self>,
        resource: *mut ExternalStringResource,
    ) -> bool {
        // The wrapper is allocated up front, as this may trigger a GC, which isn't
        // allowed anymore once the transition starts. It takes over the resource only
        // if the transition happens.
        let wrapper = ExternalStringResourceWrapper::make(isolate);
        Self::make_external_with_wrapper(string.arrow().arrow().arrow(), isolate, resource, wrapper)
    }

    pub unsafe fn make_external_external_one_byte_string_resource(
        isolate: *mut Isolate,
        string: DirectHandle<Self>,
        resource: *mut ExternalOneByteStringResource,
    ) -> bool {
        // See above.
        let wrapper = ExternalStringResourceWrapper::make(isolate);
        Self::make_external_with_wrapper_external_one_byte_string_resource(
            string.arrow().arrow().arrow(),
            isolate,
            resource,
            wrapper,
        )
    }

    #[cfg(not(feature = "libv8.so"))]
    /// The non-allocating part of make_external().
    pub unsafe fn make_external_with_wrapper(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut ExternalStringResource,
        wrapper: *mut ExternalStringResourceWrapper,
    ) -> bool {
        // Disallow garbage collection to avoid possible GC vs string access deadlock.
        let no_gc = DisallowGarbageCollection::new();
        rt::dcheck!(!wrapper.is_null());
        rt::dcheck!(ExternalStringResourceWrapper::resource(wrapper).is_null());
        synchronization_point!(string_view::of(c"MakeExternalTwoByteString"));
        // Externalizing twice leaks the external resource, so it's
        // prohibited by the API.
        rt::dcheck!(Self::supports_externalization(this, v8_primitive::StringEncoding::TWO_BYTE_ENCODING));
        rt::dcheck!(ExternalStringResourceBase::dyn_is_cacheable(resource as *const ExternalStringResourceBase));
        let size = HeapObject::size(&raw const (*this).base.base.base); // Byte size of the original string.
        // Abort if size does not allow in-place conversion.
        if size < size_of::<UncachedExternalString>() as i32 {
            return false;
        }
        // Read-only strings cannot be made external, since that would mutate the
        // string.
        if HeapLayout::in_read_only_space(TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base)) {
            return false;
        }
        if Self::is_shared(this) {
            return Self::mark_for_externalization_during_gc::<_, false>(this, isolate, resource);
        }
        let is_internalized =
            is_heap_object::<InternalizedString, CastTraitsInternalizedString>(&raw const (*this).base.base.base);
        let has_pointers = StringShape::new(Tagged::from_ptr(this)).is_indirect();
        rt::object!(
            mutex_guard = MutexGuardIf::construct(Isolate::internalized_string_access(isolate), is_internalized)
        );
        // Morph the string to an external string by replacing the map and
        // reinitializing the fields.  This won't work if the space the existing
        // string occupies is too small for a regular external string.  Instead, we
        // resort to an uncached external string instead, omitting the field caching
        // the address of the backing store.  When we encounter uncached external
        // strings in generated code, we need to bailout to runtime.
        let new_map = compute_external_string_map_no_is_one_byte(isolate, Tagged::from_ptr(this), size);
        // Byte size of the external String object.
        let new_size = HeapObject::size_from_map(&raw const (*this).base.base.base, new_map);
        if has_pointers {
            Heap::notify_object_layout_change(
                Isolate::heap_mut(isolate),
                TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
                &raw const no_gc,
                InvalidateRecordedSlots::new(true),
                InvalidateExternalPointerSlots::new(false),
                new_size,
            );
        }
        if !HeapLayout::in_any_large_space(TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base)) {
            Heap::notify_object_size_change(
                Isolate::heap_mut(isolate),
                TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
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
        ExternalString::init_pointer_table_fields_during_externalization(this as *mut ExternalString, new_map, isolate);
        // We are storing the new map using release store after creating a filler in
        // the notify_object_size_change call for the left-over space to avoid races with
        // the sweeper thread.
        HeapObject::set_map_isolate(&raw mut (*this).base.base.base, isolate, new_map, RELEASE_STORE);
        let self_ = cast_ptr::<ExternalTwoByteString, _, Tagged<Self>>(this, SourceLocation::current_if_debug());
        ExternalStringResourceWrapper::set_resource(wrapper, resource as *mut ExternalStringResourceBase);
        ExternalString::set_resource_wrapper(self_.arrow() as *mut ExternalString, isolate, wrapper);
        Heap::register_external_string(Isolate::heap_mut(isolate), Tagged::from_ptr(this));
        // Force regeneration of the hash value.
        if is_internalized {
            Name::ensure_hash(self_.arrow() as *mut Name);
        }
        true
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn make_external_with_wrapper_external_one_byte_string_resource(
        this: *mut Self,
        isolate: *mut Isolate,
        resource: *mut ExternalOneByteStringResource,
        wrapper: *mut ExternalStringResourceWrapper,
    ) -> bool {
        // Disallow garbage collection to avoid possible GC vs string access deadlock.
        let no_gc = DisallowGarbageCollection::new();
        rt::dcheck!(!wrapper.is_null());
        rt::dcheck!(ExternalStringResourceWrapper::resource(wrapper).is_null());
        synchronization_point!(string_view::of(c"MakeExternalOneByteString"));
        // Externalizing twice leaks the external resource, so it's
        // prohibited by the API.
        rt::dcheck!(Self::supports_externalization(this, v8_primitive::StringEncoding::ONE_BYTE_ENCODING));
        rt::dcheck!(ExternalStringResourceBase::dyn_is_cacheable(resource as *const ExternalStringResourceBase));
        let size = HeapObject::size(&raw const (*this).base.base.base); // Byte size of the original string.
        // Abort if size does not allow in-place conversion.
        if size < size_of::<UncachedExternalString>() as i32 {
            return false;
        }
        // Read-only strings cannot be made external, since that would mutate the
        // string.
        if HeapLayout::in_read_only_space(TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base)) {
            return false;
        }
        if Self::is_shared(this) {
            return Self::mark_for_externalization_during_gc::<_, true>(this, isolate, resource);
        }
        let is_internalized =
            is_heap_object::<InternalizedString, CastTraitsInternalizedString>(&raw const (*this).base.base.base);
        let has_pointers = StringShape::new(Tagged::from_ptr(this)).is_indirect();
        rt::object!(
            mutex_guard = MutexGuardIf::construct(Isolate::internalized_string_access(isolate), is_internalized)
        );
        // Morph the string to an external string by replacing the map and
        // reinitializing the fields.  This won't work if the space the existing
        // string occupies is too small for a regular external string.  Instead, we
        // resort to an uncached external string instead, omitting the field caching
        // the address of the backing store.  When we encounter uncached external
        // strings in generated code, we need to bailout to runtime.
        let new_map = compute_external_string_map_is_one_byte(isolate, Tagged::from_ptr(this), size);
        if !HeapLayout::in_any_large_space(TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base)) {
            // Byte size of the external String object.
            let new_size = HeapObject::size_from_map(&raw const (*this).base.base.base, new_map);
            if has_pointers {
                rt::dcheck!(!HeapLayout::in_writable_shared_space(TaggedHeapObject::from_heap_object(
                    &raw const (*this).base.base.base
                )));
                Heap::notify_object_layout_change(
                    Isolate::heap_mut(isolate),
                    TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
                    &raw const no_gc,
                    InvalidateRecordedSlots::new(true),
                    InvalidateExternalPointerSlots::new(false),
                    new_size,
                );
            }
            Heap::notify_object_size_change(
                Isolate::heap_mut(isolate),
                TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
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
        ExternalString::init_pointer_table_fields_during_externalization(this as *mut ExternalString, new_map, isolate);
        // We are storing the new map using release store after creating a filler in
        // the notify_object_size_change call for the left-over space to avoid races with
        // the sweeper thread.
        HeapObject::set_map_isolate(&raw mut (*this).base.base.base, isolate, new_map, RELEASE_STORE);
        let self_ = cast_ptr::<ExternalOneByteString, _, Tagged<Self>>(this, SourceLocation::current_if_debug());
        ExternalStringResourceWrapper::set_resource(wrapper, resource as *mut ExternalStringResourceBase);
        ExternalString::set_resource_wrapper(self_.arrow() as *mut ExternalString, isolate, wrapper);
        Heap::register_external_string(Isolate::heap_mut(isolate), Tagged::from_ptr(this));
        // Force regeneration of the hash value.
        if is_internalized {
            Name::ensure_hash(self_.arrow() as *mut Name);
        }
        true
    }

    pub unsafe fn supports_externalization(this: *mut Self, encoding: v8_primitive::StringEncoding) -> bool {
        if is_heap_object::<ThinString, CastTraitsThinString>(&raw const (*this).base.base.base) {
            return Self::supports_externalization(
                ThinString::actual(
                    cast_ptr::<ThinString, _, Tagged<Self>>(this, SourceLocation::current_if_debug()).arrow(),
                )
                .arrow() as *mut Self,
                encoding,
            );
        }
        // RO_SPACE strings cannot be externalized.
        if HeapLayout::in_read_only_space(TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base)) {
            return false;
        }
        rt::dcheck!(
            size_of::<UncachedExternalString>() as i128 <= HeapObject::size(&raw const (*this).base.base.base) as i128
        );
        let shape = StringShape::new(Tagged::from_ptr(this));
        // Already an external string.
        if shape.is_external() {
            return false;
        }
        // Only strings in old space can be externalized.
        if HeapLayout::in_young_generation_heap_object(Tagged::from_ptr(this).base) {
            return false;
        }
        let page = MemoryChunk::metadata_no_isolate_check_mut(MemoryChunk::from_heap_object(Tagged::from_ptr(this)));
        if BasePage::is_writable_shared(page) {
            return false;
        }
        if Isolate::is_executing_api_interrupt(Isolate::from_heap(BasePage::heap(page))) {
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
    pub unsafe fn prefix_for_debug_print(this: *const Self) -> *const i8 {
        let shape = StringShape::new(Tagged::from_ptr(this));
        if Self::is_two_byte_representation(this) {
            if shape.is_internalized() {
                c"u#".as_ptr()
            } else if shape.is_cons() {
                c"uc\"".as_ptr()
            } else if shape.is_thin() {
                c"u>\"".as_ptr()
            } else if shape.is_external() {
                c"ue\"".as_ptr()
            } else {
                c"u\"".as_ptr()
            }
        } else if shape.is_internalized() {
            c"#".as_ptr()
        } else if shape.is_cons() {
            c"c\"".as_ptr()
        } else if shape.is_thin() {
            c">\"".as_ptr()
        } else if shape.is_external() {
            c"e\"".as_ptr()
        } else {
            c"\"".as_ptr()
        }
    }

    pub unsafe fn suffix_for_debug_print(this: *const Self) -> *const i8 {
        let shape = StringShape::new(Tagged::from_ptr(this));
        if shape.is_internalized() {
            return rt::EMPTY.as_ptr();
        }
        c"\"".as_ptr()
    }

    pub unsafe fn string_short_print(this: *mut Self, accumulator: *mut StringStream) {
        let len = Self::length(this);
        StringStream::add_with_args_string_view_u32(accumulator, string_view::of(c"<String[%u]: "), len);
        StringStream::add(accumulator, string_view::from_value(Self::prefix_for_debug_print(this)));
        if len > Self::MAX_SHORT_PRINT_LENGTH {
            StringStream::add(accumulator, string_view::of(c"...<truncated>>"));
            StringStream::add(accumulator, string_view::from_value(Self::suffix_for_debug_print(this)));
            StringStream::put(accumulator, b'>' as i8);
            return;
        }
        Self::print_uc16_string_stream(this, accumulator, 0, len as i32);
        StringStream::add(accumulator, string_view::from_value(Self::suffix_for_debug_print(this)));
        StringStream::put(accumulator, b'>' as i8);
    }

    pub unsafe fn print_uc16(this: *mut Self, os: *mut ostream, start: i32, mut end: i32) {
        if end < 0 {
            end = Self::length(this) as i32;
        }
        rt::object!(stream = StringCharacterStream::construct(Tagged::from_ptr(this), start as u32));
        let mut i = start;
        while i < end && StringCharacterStream::has_more(stream) {
            print_as_uc16(os, &AsUC16::new(StringCharacterStream::get_next(stream)));
            i += 1;
        }
    }

    pub unsafe fn print_uc16_string_stream(this: *mut Self, accumulator: *mut StringStream, start: i32, mut end: i32) {
        if end < 0 {
            end = Self::length(this) as i32;
        }
        rt::object!(stream = StringCharacterStream::construct(Tagged::from_ptr(this), start as u32));
        let mut i = start;
        while i < end && StringCharacterStream::has_more(stream) {
            let c = StringCharacterStream::get_next(stream);
            if c == b'\n' as u16 {
                StringStream::add(accumulator, string_view::of(c"\\n"));
            } else if c == 13 {
                StringStream::add(accumulator, string_view::of(c"\\r"));
            } else if c == 92 {
                StringStream::add(accumulator, string_view::of(c"\\\\"));
            } else if isprint(c as i32) == 0 {
                StringStream::add_with_args_string_view_u16(accumulator, string_view::of(c"\\x%02x"), c);
            } else {
                StringStream::put(accumulator, c as i8);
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
        if !Self::as_array_index(key.arrow(), &raw mut index) {
            return -1;
        }
        if index <= 2147483647 {
            return index as i32;
        }
        -1
    }

    /// ES6 section 7.1.3.1 ToNumber Applied to the String Type
    pub unsafe fn to_number_direct_handle(isolate: *mut Isolate, subject: DirectHandle<Self>) -> DirectHandle<Number> {
        DirectHandle::from_handle(FactoryBase::<factory::Factory>::new_number_young(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            string_to_double_isolate(isolate, subject, ConversionFlag::ALLOW_NON_DECIMAL_PREFIX, 0.0),
        ))
    }

    pub unsafe fn to_number_handle(isolate: *mut Isolate, subject: Handle<Self>) -> Handle<Number> {
        FactoryBase::<factory::Factory>::new_number_young(
            Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
            string_to_double_isolate(
                isolate,
                DirectHandle::from_handle(subject),
                ConversionFlag::ALLOW_NON_DECIMAL_PREFIX,
                0.0,
            ),
        )
    }

    pub unsafe fn slow_get_flat_content(
        ret: *mut FlatContent,
        this: *mut Self,
        no_gc: *const DisallowGarbageCollection,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) {
        let mut string = Tagged::from_ptr(this);
        let mut shape = StringShape::new(string);
        let mut offset: u32 = 0;
        // Extract cons- and sliced strings.
        if shape.is_cons() {
            let cons = cast::<ConsString, Self, _, Tagged<ConsString>>(string);
            if !ConsString::is_flat(cons.arrow()) {
                *ret = FlatContent::new(no_gc);
                return;
            }
            string = ConsString::first(cons.arrow());
            shape = StringShape::new(string);
        } else if shape.is_sliced() {
            let slice = cast::<SlicedString, Self, _, Tagged<SlicedString>>(string);
            offset = SlicedString::offset(slice.arrow()) as u32;
            string = SlicedString::parent(slice.arrow());
            shape = StringShape::new(string);
        }
        rt::dcheck!(!shape.is_cons());
        rt::dcheck!(!shape.is_sliced());
        // Extract thin strings.
        if shape.is_thin() {
            let thin = cast::<ThinString, Self, _, Tagged<ThinString>>(string);
            Tagged::assign::<InternalizedString, _>(&raw mut string, ThinString::actual(thin.arrow()));
            shape = StringShape::new(string);
        }
        rt::dcheck!(shape.is_direct());
        *ret = {
            rt::temp!(t, OptionalFlatContent);
            Self::try_get_flat_content_from_direct_string(
                t.p(),
                no_gc,
                string,
                offset,
                Self::length(this),
                access_guard,
            );
            *OptionalFlatContent::value_move(t.live())
        };
    }

    /// Return a UTF8 representation of this string.
    ///
    /// The output string is null terminated and any null characters in the source
    /// string are replaced with spaces. The length of the output buffer is
    /// returned in length_output if that is not a null pointer. This string
    /// should be nearly flat, otherwise the performance of this method may be
    /// very slow (quadratic in the length).
    pub unsafe fn to_c_string_u32(
        this: *mut Self,
        offset: u32,
        length: u32,
        length_return: *mut usize,
    ) -> UniquePtrArray_2<[i8; 0], *mut i8> {
        rt::dcheck!(length <= Self::length(this));
        rt::dcheck!(offset <= Self::length(this).wrapping_sub(length));
        sbxcheck_le!(length, c"length <= String::kMaxLength");
        rt::object!(stream = StringCharacterStream::construct(Tagged::from_ptr(this), offset));
        // First, compute the required size of the output buffer.
        let utf8_bytes = StringCharacterStream::count_utf8_bytes(stream, length);
        if !length_return.is_null() {
            *length_return = utf8_bytes;
        }
        // Second, allocate the output buffer.
        let capacity = utf8_bytes.wrapping_add(1);
        let result = new_array::<i8>(capacity);
        // Third, encode the string into the output buffer.
        StringCharacterStream::reset(stream, Tagged::from_ptr(this), offset);
        let pos = StringCharacterStream::write_utf8_bytes(stream, length, result, utf8_bytes);
        // Add an explicit null terminator
        rt::dcheck!(pos < capacity);
        *result.add(pos) = 0;
        UniquePtrArray_2::with_ptr(result)
    }

    pub unsafe fn to_c_string(this: *mut Self, length_return: *mut usize) -> UniquePtrArray_2<[i8; 0], *mut i8> {
        Self::to_c_string_u32(this, 0, Self::length(this), length_return)
    }

    pub unsafe fn to_std_string(ret: *mut string, this: *mut Self) {
        let length = Self::length(this);
        sbxcheck_le!(length, c"length <= String::kMaxLength");
        rt::object!(stream = StringCharacterStream::construct(Tagged::from_ptr(this), 0));
        let utf8_bytes = StringCharacterStream::count_utf8_bytes(stream, length);
        *ret = string::new();
        let _result = rt::guard(ret);
        string::resize(ret, utf8_bytes);
        StringCharacterStream::reset(stream, Tagged::from_ptr(this), 0);
        StringCharacterStream::write_utf8_bytes(stream, length, string::data_mut_i8(ret), utf8_bytes);
        core::mem::forget(_result);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringWriteToFlatClosure_2<SinkCharT> {
    pub sink: *mut *mut SinkCharT,
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub start: *mut u32,
    pub length: *mut u32,
}

impl<SinkCharT: Copy> StringWriteToFlatClosure_2<SinkCharT> {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged<SeqOneByteString>) -> bool
    where
        *mut SinkCharT: CopyChars<u8>,
    {
        synchronization_point_test_only!(string_view::of(c"StringWriteToFlatSeqOneByteString"));
        <*mut SinkCharT as CopyChars<u8>>::copy_chars(
            *(*this).sink,
            SeqOneByteString::get_chars_with_access_guard(str_.arrow(), *(*this).no_gc, (*this).access_guard)
                .offset(*(*this).start as isize),
            *(*this).length as usize,
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringWriteToFlatClosure_3<SinkCharT> {
    pub sink: *mut *mut SinkCharT,
    pub no_gc: *mut DisallowGarbageCollection,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub start: *mut u32,
    pub length: *mut u32,
}

impl<SinkCharT: Copy> StringWriteToFlatClosure_3<SinkCharT> {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged<SeqTwoByteString>) -> bool
    where
        *mut SinkCharT: CopyChars<u16>,
    {
        synchronization_point_test_only!(string_view::of(c"StringWriteToFlatSeqTwoByteString"));
        <*mut SinkCharT as CopyChars<u16>>::copy_chars(
            *(*this).sink,
            SeqTwoByteString::get_chars_with_access_guard(str_.arrow(), *(*this).no_gc, (*this).access_guard)
                .offset(*(*this).start as isize),
            *(*this).length as usize,
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringWriteToFlatClosure_4<SinkCharT> {
    pub sink: *mut *mut SinkCharT,
    pub start: *mut u32,
    pub length: *mut u32,
}

impl<SinkCharT: Copy> StringWriteToFlatClosure_4<SinkCharT> {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged<ExternalOneByteString>) -> bool
    where
        *mut SinkCharT: CopyChars<u8>,
    {
        synchronization_point_test_only!(string_view::of(c"StringWriteToFlatExternalOneByteString"));
        <*mut SinkCharT as CopyChars<u8>>::copy_chars(
            *(*this).sink,
            ExternalOneByteString::get_chars(str_.arrow()).offset(*(*this).start as isize),
            *(*this).length as usize,
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringWriteToFlatClosure_5<SinkCharT> {
    pub sink: *mut *mut SinkCharT,
    pub start: *mut u32,
    pub length: *mut u32,
}

impl<SinkCharT: Copy> StringWriteToFlatClosure_5<SinkCharT> {
    #[inline]
    pub unsafe fn call(this: *const Self, str_: Tagged<ExternalTwoByteString>) -> bool
    where
        *mut SinkCharT: CopyChars<u16>,
    {
        synchronization_point_test_only!(string_view::of(c"StringWriteToFlatExternalTwoByteString"));
        <*mut SinkCharT as CopyChars<u16>>::copy_chars(
            *(*this).sink,
            ExternalTwoByteString::get_chars(str_.arrow()).offset(*(*this).start as isize),
            *(*this).length as usize,
        );
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringWriteToFlatClosure<SinkCharT> {
    pub start: *mut u32,
    pub length: *mut u32,
    pub sink: *mut *mut SinkCharT,
    pub access_guard: *const SharedStringAccessGuardIfNeeded,
    pub source: *mut Tagged<String>,
    pub no_gc: *mut DisallowGarbageCollection,
}

impl StringWriteToFlatClosure<u8> {
    #[inline]
    pub unsafe fn call(this: *const Self, cons_string: Tagged<ConsString>) -> bool {
        synchronization_point_test_only!(string_view::of(c"StringWriteToFlatConsString"));
        let first = ConsString::first(cons_string.arrow());
        let boundary = String::length(first.arrow());
        // Here we explicitly use signed ints as the values can become
        // negative. The sum of {first_length} and {second_length} is
        // always {length}, but the values can become negative, in which
        // case no characters of the respective string are needed.
        let first_length = boundary.wrapping_sub(*(*this).start) as i32;
        let second_length = (*(*this).length as i32).wrapping_sub(first_length);
        // DCHECK_EQ(static_cast<uint32_t>(first_length + second_length), length);
        if second_length >= first_length {
            // DCHECK_GT(second_length, 0);
            // Right hand side is longer.  Recurse over left.
            if first_length > 0 {
                // DCHECK_LT(first_length, length);
                // DCHECK_LT(second_length, length);
                String::write_to_flat_with_access_guard(
                    first,
                    *(*this).sink,
                    *(*this).start,
                    first_length as u32,
                    (*this).access_guard,
                );
                if *(*this).start == 0 && ConsString::second(cons_string.arrow()).base.base.eq(first.base.base) {
                    // DCHECK_LE(boundary * 2, length);
                    copy_chars_u8_u8((*(*this).sink).offset(boundary as isize), *(*this).sink, boundary as usize);
                    return true;
                }
                *(*this).sink = (*(*this).sink).offset(first_length as isize);
                *(*this).start = 0;
                *(*this).length = (*(*this).length).wrapping_sub(first_length as u32);
            } else {
                *(*this).start = (*(*this).start).wrapping_sub(boundary);
            }
            *(*this).source = ConsString::second(cons_string.arrow());
        } else {
            // DCHECK_GT(first_length, 0);
            // Left hand side is longer.  Recurse over right.
            if second_length > 0 {
                // DCHECK_LT(first_length, length);
                // DCHECK_LT(second_length, length);
                let second_start = first_length as u32;
                // DCHECK_EQ(second_start + second_length, length);
                let second = ConsString::second(cons_string.arrow());
                // When repeatedly appending to a string, we get a cons string
                // that is unbalanced to the left, a list, essentially.  We
                // inline the common case of sequential one-byte right child.
                if second_length == 1 {
                    *(*(*this).sink).offset(second_start as isize) =
                        String::get_with_access_guard(second.arrow(), 0, (*this).access_guard) as u8;
                } else if is_seq_one_byte_string_heap_object(second.base) {
                    copy_chars_u8_u8(
                        (*(*this).sink).offset(second_start as isize),
                        SeqOneByteString::get_chars_with_access_guard(
                            cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(second).arrow(),
                            *(*this).no_gc,
                            (*this).access_guard,
                        ),
                        second_length as usize,
                    );
                } else {
                    String::write_to_flat_with_access_guard(
                        second,
                        (*(*this).sink).offset(second_start as isize),
                        0,
                        second_length as u32,
                        (*this).access_guard,
                    );
                }
                *(*this).length = (*(*this).length).wrapping_sub(second_length as u32);
            }
            *(*this).source = first;
        }
        *(*this).length == 0
    }
}

impl StringWriteToFlatClosure<u16> {
    #[inline]
    pub unsafe fn call(this: *const Self, cons_string: Tagged<ConsString>) -> bool {
        synchronization_point_test_only!(string_view::of(c"StringWriteToFlatConsString"));
        let first = ConsString::first(cons_string.arrow());
        let boundary = String::length(first.arrow());
        // Here we explicitly use signed ints as the values can become
        // negative. The sum of {first_length} and {second_length} is
        // always {length}, but the values can become negative, in which
        // case no characters of the respective string are needed.
        let first_length = boundary.wrapping_sub(*(*this).start) as i32;
        let second_length = (*(*this).length as i32).wrapping_sub(first_length);
        // DCHECK_EQ(static_cast<uint32_t>(first_length + second_length), length);
        if second_length >= first_length {
            // DCHECK_GT(second_length, 0);
            // Right hand side is longer.  Recurse over left.
            if first_length > 0 {
                // DCHECK_LT(first_length, length);
                // DCHECK_LT(second_length, length);
                String::write_to_flat_with_access_guard(
                    first,
                    *(*this).sink,
                    *(*this).start,
                    first_length as u32,
                    (*this).access_guard,
                );
                if *(*this).start == 0 && ConsString::second(cons_string.arrow()).base.base.eq(first.base.base) {
                    // DCHECK_LE(boundary * 2, length);
                    copy_chars_u16_u16((*(*this).sink).offset(boundary as isize), *(*this).sink, boundary as usize);
                    return true;
                }
                *(*this).sink = (*(*this).sink).offset(first_length as isize);
                *(*this).start = 0;
                *(*this).length = (*(*this).length).wrapping_sub(first_length as u32);
            } else {
                *(*this).start = (*(*this).start).wrapping_sub(boundary);
            }
            *(*this).source = ConsString::second(cons_string.arrow());
        } else {
            // DCHECK_GT(first_length, 0);
            // Left hand side is longer.  Recurse over right.
            if second_length > 0 {
                // DCHECK_LT(first_length, length);
                // DCHECK_LT(second_length, length);
                let second_start = first_length as u32;
                // DCHECK_EQ(second_start + second_length, length);
                let second = ConsString::second(cons_string.arrow());
                // When repeatedly appending to a string, we get a cons string
                // that is unbalanced to the left, a list, essentially.  We
                // inline the common case of sequential one-byte right child.
                if second_length == 1 {
                    *(*(*this).sink).offset(second_start as isize) =
                        String::get_with_access_guard(second.arrow(), 0, (*this).access_guard);
                } else if is_seq_one_byte_string_heap_object(second.base) {
                    copy_chars_u8_u16_2(
                        (*(*this).sink).offset(second_start as isize),
                        SeqOneByteString::get_chars_with_access_guard(
                            cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(second).arrow(),
                            *(*this).no_gc,
                            (*this).access_guard,
                        ),
                        second_length as usize,
                    );
                } else {
                    String::write_to_flat_with_access_guard(
                        second,
                        (*(*this).sink).offset(second_start as isize),
                        0,
                        second_length as u32,
                        (*this).access_guard,
                    );
                }
                *(*this).length = (*(*this).length).wrapping_sub(second_length as u32);
            }
            *(*this).source = first;
        }
        *(*this).length == 0
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringWriteToFlatClosure_6<SinkCharT> {
    pub source: *mut Tagged<String>,
    pub start: *mut u32,
    pub _of: PhantomData<SinkCharT>,
}

impl<SinkCharT: Copy> StringWriteToFlatClosure_6<SinkCharT> {
    #[inline]
    pub unsafe fn call(this: *const Self, slice: Tagged<SlicedString>) -> bool {
        synchronization_point_test_only!(string_view::of(c"StringWriteToFlatSlicedString"));
        let offset = SlicedString::offset(slice.arrow()) as u32;
        *(*this).source = SlicedString::parent(slice.arrow());
        *(*this).start = (*(*this).start).wrapping_add(offset);
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringWriteToFlatClosure_7<SinkCharT> {
    pub source: *mut Tagged<String>,
    pub _of: PhantomData<SinkCharT>,
}

impl<SinkCharT: Copy> StringWriteToFlatClosure_7<SinkCharT> {
    #[inline]
    pub unsafe fn call(this: *const Self, thin_string: Tagged<ThinString>) -> bool {
        synchronization_point_test_only!(string_view::of(c"StringWriteToFlatThinString"));
        Tagged::assign::<InternalizedString, _>((*this).source, ThinString::actual(thin_string.arrow()));
        false
    }
}

rt::forward!(StringWriteToFlatClosure<u8> as Call: call(this: *const Self, cons_string: Tagged<ConsString>) -> bool = Self::call);
rt::forward!(StringWriteToFlatClosure<u16> as Call: call(this: *const Self, cons_string: Tagged<ConsString>) -> bool = Self::call);

pub unsafe fn write_non_cons_to_flat2<SinkCharT: Copy>(
    mut src: Tagged<String>,
    shape: StringShape,
    mut dst: *mut SinkCharT,
    mut src_index: u32,
    mut length: u32,
    aguard: *const SharedStringAccessGuardIfNeeded,
    no_gc: *const DisallowGarbageCollection,
) -> *mut SinkCharT
where
    *mut SinkCharT: CopyChars<u8> + CopyChars<u16>,
{
    // DCHECK(!shape.is_cons());
    // DCHECK_LE(src_index + length, src->length());
    let mut t = rt::room::<
        Overload<
            WriteNonConsToFlat2Closure<SinkCharT>,
            WriteNonConsToFlat2Closure_2<SinkCharT>,
            WriteNonConsToFlat2Closure_3<SinkCharT>,
            WriteNonConsToFlat2Closure_4<SinkCharT>,
            WriteNonConsToFlat2Closure_5<SinkCharT>,
            WriteNonConsToFlat2Closure_6<SinkCharT>,
            WriteNonConsToFlat2Closure_7<SinkCharT>,
        >,
    >();
    StringShape::dispatch_to_specific_type_write_non_cons_to_flat2_closure::<SinkCharT>(&raw const shape, src, {
        Overload::construct(
            &raw mut t,
            WriteNonConsToFlat2Closure::<SinkCharT> {
                dst: &raw mut dst,
                no_gc,
                aguard,
                src_index: &raw mut src_index,
                length: &raw mut length,
            },
            WriteNonConsToFlat2Closure_2::<SinkCharT> {
                dst: &raw mut dst,
                no_gc,
                aguard,
                src_index: &raw mut src_index,
                length: &raw mut length,
            },
            WriteNonConsToFlat2Closure_3::<SinkCharT> {
                dst: &raw mut dst,
                src_index: &raw mut src_index,
                length: &raw mut length,
            },
            WriteNonConsToFlat2Closure_4::<SinkCharT> {
                dst: &raw mut dst,
                src_index: &raw mut src_index,
                length: &raw mut length,
            },
            WriteNonConsToFlat2Closure_5::<SinkCharT> {
                dst: &raw mut dst,
                src_index: &raw mut src_index,
                length: &raw mut length,
                aguard,
                no_gc,
            },
            WriteNonConsToFlat2Closure_6::<SinkCharT> {
                src: &raw mut src,
                dst: &raw mut dst,
                src_index: &raw mut src_index,
                length: &raw mut length,
                aguard,
                no_gc,
            },
            WriteNonConsToFlat2Closure_7::<SinkCharT> { _empty: 0, _of: PhantomData },
        );
        &raw mut t
    })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2Closure<SinkCharT> {
    pub dst: *mut *mut SinkCharT,
    pub no_gc: *const DisallowGarbageCollection,
    pub aguard: *const SharedStringAccessGuardIfNeeded,
    pub src_index: *mut u32,
    pub length: *mut u32,
}

impl<SinkCharT: Copy> WriteNonConsToFlat2Closure<SinkCharT> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<SeqOneByteString>) -> *mut SinkCharT
    where
        *mut SinkCharT: CopyChars<u8>,
    {
        <*mut SinkCharT as CopyChars<u8>>::copy_chars(
            *(*this).dst,
            SeqOneByteString::get_chars_with_access_guard(s.arrow(), *(*this).no_gc, (*this).aguard)
                .offset(*(*this).src_index as isize),
            *(*this).length as usize,
        );
        (*(*this).dst).offset(*(*this).length as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2Closure_2<SinkCharT> {
    pub dst: *mut *mut SinkCharT,
    pub no_gc: *const DisallowGarbageCollection,
    pub aguard: *const SharedStringAccessGuardIfNeeded,
    pub src_index: *mut u32,
    pub length: *mut u32,
}

impl<SinkCharT: Copy> WriteNonConsToFlat2Closure_2<SinkCharT> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<SeqTwoByteString>) -> *mut SinkCharT
    where
        *mut SinkCharT: CopyChars<u16>,
    {
        <*mut SinkCharT as CopyChars<u16>>::copy_chars(
            *(*this).dst,
            SeqTwoByteString::get_chars_with_access_guard(s.arrow(), *(*this).no_gc, (*this).aguard)
                .offset(*(*this).src_index as isize),
            *(*this).length as usize,
        );
        (*(*this).dst).offset(*(*this).length as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2Closure_3<SinkCharT> {
    pub dst: *mut *mut SinkCharT,
    pub src_index: *mut u32,
    pub length: *mut u32,
}

impl<SinkCharT: Copy> WriteNonConsToFlat2Closure_3<SinkCharT> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<ExternalOneByteString>) -> *mut SinkCharT
    where
        *mut SinkCharT: CopyChars<u8>,
    {
        <*mut SinkCharT as CopyChars<u8>>::copy_chars(
            *(*this).dst,
            ExternalOneByteString::get_chars(s.arrow()).offset(*(*this).src_index as isize),
            *(*this).length as usize,
        );
        (*(*this).dst).offset(*(*this).length as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2Closure_4<SinkCharT> {
    pub dst: *mut *mut SinkCharT,
    pub src_index: *mut u32,
    pub length: *mut u32,
}

impl<SinkCharT: Copy> WriteNonConsToFlat2Closure_4<SinkCharT> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<ExternalTwoByteString>) -> *mut SinkCharT
    where
        *mut SinkCharT: CopyChars<u16>,
    {
        <*mut SinkCharT as CopyChars<u16>>::copy_chars(
            *(*this).dst,
            ExternalTwoByteString::get_chars(s.arrow()).offset(*(*this).src_index as isize),
            *(*this).length as usize,
        );
        (*(*this).dst).offset(*(*this).length as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2Closure_5<SinkCharT> {
    pub dst: *mut *mut SinkCharT,
    pub src_index: *mut u32,
    pub length: *mut u32,
    pub aguard: *const SharedStringAccessGuardIfNeeded,
    pub no_gc: *const DisallowGarbageCollection,
}

impl<SinkCharT: Copy> WriteNonConsToFlat2Closure_5<SinkCharT> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<SlicedString>) -> *mut SinkCharT
    where
        *mut SinkCharT: CopyChars<u8> + CopyChars<u16>,
    {
        let parent = SlicedString::parent(s.arrow());
        write_non_cons_to_flat2(
            parent,
            StringShape::new(parent),
            *(*this).dst,
            (*(*this).src_index).wrapping_add(SlicedString::offset(s.arrow()) as u32),
            *(*this).length,
            (*this).aguard,
            (*this).no_gc,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2Closure_6<SinkCharT> {
    pub src: *mut Tagged<String>,
    pub dst: *mut *mut SinkCharT,
    pub src_index: *mut u32,
    pub length: *mut u32,
    pub aguard: *const SharedStringAccessGuardIfNeeded,
    pub no_gc: *const DisallowGarbageCollection,
}

impl<SinkCharT: Copy> WriteNonConsToFlat2Closure_6<SinkCharT> {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<ThinString>) -> *mut SinkCharT
    where
        *mut SinkCharT: CopyChars<u8> + CopyChars<u16>,
    {
        let actual = <Tagged<String>>::from_tagged(ThinString::actual(
            cast::<ThinString, String, _, Tagged<ThinString>>(*(*this).src).arrow(),
        ));
        write_non_cons_to_flat2(
            actual,
            StringShape::new(actual),
            *(*this).dst,
            *(*this).src_index,
            *(*this).length,
            (*this).aguard,
            (*this).no_gc,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteNonConsToFlat2Closure_7<SinkCharT> {
    pub _empty: u8,
    pub _of: PhantomData<SinkCharT>,
}

impl<SinkCharT: Copy> WriteNonConsToFlat2Closure_7<SinkCharT> {
    #[inline]
    pub unsafe fn call(this: *const Self, p1: Tagged<ConsString>) -> *mut SinkCharT { unreachable!() }
}

#[inline(always)]
pub unsafe fn wtf_push(top: *mut Tagged<String>, stack: *mut SmallVector<Tagged<String>, 32>, value: Tagged<String>) {
    if !(*top).base.is_null() {
        SmallVector::push_back(stack, *top);
    }
    *top = value;
}

#[inline(always)]
pub unsafe fn wtf_try_pop(
    top: *mut Tagged<String>,
    stack: *mut SmallVector<Tagged<String>, 32>,
    value: *mut Tagged<String>,
) -> bool {
    if !(*top).base.is_null() {
        *value = *top;
        *top = Tagged::new();
        return true;
    }
    if !SmallVector::empty(stack) {
        *value = *SmallVector::back_mut(stack);
        SmallVector::pop_back(stack, 1);
        return true;
    }
    false
}

/// Omits repeated flattening of one string (based on pointer identity) by
/// remembering its first flattened position, and simply copying that region
/// when encountering it again.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WriteToFlatRepeatOptimizer<SinkCharT> {
    /// Only enable once we've seen a candidate, to reduce overhead.
    pub enabled: bool,
    /// Maps a Tagged<String>::ptr() to its first flattened occurrence.
    pub first_occurrence: unordered_map<usize, *const SinkCharT, hash<usize>, equal_to<usize>>,
    pub _of: PhantomData<SinkCharT>,
}

impl<SinkCharT: Copy> WriteToFlatRepeatOptimizer<SinkCharT> {
    #[inline]
    pub unsafe fn new() -> Self { Self { enabled: false, first_occurrence: unordered_map::new(), _of: PhantomData } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { unordered_map::destroy(&raw mut (*this).first_occurrence); }

    #[inline(always)]
    pub unsafe fn record_first_occurrence(this: *mut Self, s: Tagged<String>, position: *const SinkCharT)
    where
        unique_ptr_2<
            __hash_node<__hash_value_type<usize, *const SinkCharT>, pair<usize, *const SinkCharT>>,
            __hash_node_destructor<
                allocator<__hash_node<__hash_value_type<usize, *const SinkCharT>, pair<usize, *const SinkCharT>>>,
            >,
        >: rt::Destroy,
    {
        (*this).enabled = true;
        let it = unordered_map::<usize, *const SinkCharT, hash<usize>, equal_to<usize>>::find_mut_2(
            &raw mut (*this).first_occurrence,
            &s.base.base.ptr(),
        );
        if eq(it, unordered_map::end_mut(&raw mut (*this).first_occurrence)) {
            unordered_map::<usize, *const SinkCharT, hash<usize>, equal_to<usize>>::insert_move(
                &raw mut (*this).first_occurrence,
                &mut pair::with_u1(s.base.base.ptr(), position),
            );
        }
    }

    #[inline(always)]
    pub unsafe fn try_apply(this: *mut Self, s: Tagged<String>, current_position: *mut *mut SinkCharT) -> bool
    where
        *mut SinkCharT: CopyChars<SinkCharT>,
    {
        if (*this).enabled {
            let it = unordered_map::<usize, *const SinkCharT, hash<usize>, equal_to<usize>>::find_mut_2(
                &raw mut (*this).first_occurrence,
                &s.base.base.ptr(),
            );
            if !eq(it, unordered_map::end_mut(&raw mut (*this).first_occurrence)) {
                let mut previous_position = (*it.arrow()).second;
                if *current_position as *const SinkCharT != previous_position {
                    let length = String::length(s.arrow());
                    // DCHECK_LE(*current_position, previous_position - length);
                    previous_position = previous_position.offset((length as isize).wrapping_neg());
                    *current_position = (*current_position).offset((length as isize).wrapping_neg());
                    <*mut SinkCharT as CopyChars<SinkCharT>>::copy_chars(
                        *current_position,
                        previous_position,
                        length as usize,
                    );
                    return true;
                }
            }
        }
        false
    }

    #[inline(always)]
    pub unsafe fn enabled(this: *const Self) -> bool { (*this).enabled }
}

impl<SinkCharT: Copy> rt::Destroy for WriteToFlatRepeatOptimizer<SinkCharT> {
    #[inline(always)]
    unsafe fn destroy(this: *mut WriteToFlatRepeatOptimizer<SinkCharT>) { WriteToFlatRepeatOptimizer::destroy(this) }
}

#[inline(always)]
pub unsafe fn write_to_flat2_impl<SinkCharT: Copy>(
    rdst: *mut *mut SinkCharT,
    top: *mut Tagged<String>,
    stack: *mut SmallVector<Tagged<String>, 32>,
    ropt: *mut WriteToFlatRepeatOptimizer<SinkCharT>,
    aguard: *const SharedStringAccessGuardIfNeeded,
    no_gc: *const DisallowGarbageCollection,
) where
    unique_ptr_2<
        __hash_node<__hash_value_type<usize, *const SinkCharT>, pair<usize, *const SinkCharT>>,
        __hash_node_destructor<
            allocator<__hash_node<__hash_value_type<usize, *const SinkCharT>, pair<usize, *const SinkCharT>>>,
        >,
    >: rt::Destroy,
    *mut SinkCharT: CopyChars<SinkCharT> + CopyChars<u8> + CopyChars<u16>,
{
    let mut s = <Tagged<String>>::new();
    while wtf_try_pop(top, stack, &raw mut s) {
        let mut shape = StringShape::new(s);
        if WriteToFlatRepeatOptimizer::<SinkCharT>::try_apply(ropt, s, rdst) {
            continue;
        }
        // Descend into the rightmost leaf and push left branches onto the stack.
        //
        // Alternatively, we could always flatten the shorter side first, where
        // substring length is used as a heuristic for substring tree depth, in
        // order to minimize stack size. That approach has different trade-offs,
        // for example: the stack would have to store both the string and the
        // current `rdst` value, and the write sequence may be less cache-friendly.
        while shape.is_cons() {
            let cons = cast::<ConsString, String, _, Tagged<ConsString>>(s);
            let first = ConsString::first(cons.arrow());
            wtf_push(top, stack, first);
            s = ConsString::second(cons.arrow());
            if s.base.base.eq(first.base.base) {
                WriteToFlatRepeatOptimizer::record_first_occurrence(ropt, s, *rdst);
            }
            shape = StringShape::new(s);
        }
        let length = String::length(s.arrow());
        *rdst = (*rdst).offset((length as isize).wrapping_neg());
        write_non_cons_to_flat2(s, shape, *rdst, 0, length, aguard, no_gc);
    }
}

#[inline(always)]
pub unsafe fn write_to_flat2_impl_wtf_seq_one_byte<SinkCharT: Copy>(
    rdst: *mut *mut SinkCharT,
    top: *mut Tagged<String>,
    stack: *mut SmallVector<Tagged<String>, 32>,
    ropt: *mut WriteToFlatRepeatOptimizer<SinkCharT>,
    aguard: *const SharedStringAccessGuardIfNeeded,
    no_gc: *const DisallowGarbageCollection,
) where
    unique_ptr_2<
        __hash_node<__hash_value_type<usize, *const SinkCharT>, pair<usize, *const SinkCharT>>,
        __hash_node_destructor<
            allocator<__hash_node<__hash_value_type<usize, *const SinkCharT>, pair<usize, *const SinkCharT>>>,
        >,
    >: rt::Destroy,
    *mut SinkCharT: CopyChars<u8>,
{
    let mut s = <Tagged<String>>::new();
    while wtf_try_pop(top, stack, &raw mut s) {
        let mut shape = StringShape::new(s);
        // Descend into the rightmost leaf and push left branches onto the stack.
        //
        // Alternatively, we could always flatten the shorter side first, where
        // substring length is used as a heuristic for substring tree depth, in
        // order to minimize stack size. That approach has different trade-offs,
        // for example: the stack would have to store both the string and the
        // current `rdst` value, and the write sequence may be less cache-friendly.
        while shape.is_cons() {
            let cons = cast::<ConsString, String, _, Tagged<ConsString>>(s);
            let first = ConsString::first(cons.arrow());
            wtf_push(top, stack, first);
            s = ConsString::second(cons.arrow());
            if s.base.base.eq(first.base.base) {
                WriteToFlatRepeatOptimizer::record_first_occurrence(ropt, s, *rdst);
            }
            shape = StringShape::new(s);
        }
        if !shape.is_sequential_one_byte() || WriteToFlatRepeatOptimizer::enabled(ropt) {
            // Exit the specialized variant. Note the caller MUST follow up with
            // the kGeneric variant.
            wtf_push(top, stack, s);
            return;
        }
        let chars = SeqOneByteString::get_chars_with_access_guard(
            cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(s).arrow(),
            *no_gc,
            aguard,
        );
        let length = String::length(s.arrow());
        *rdst = (*rdst).offset((length as isize).wrapping_neg());
        <*mut SinkCharT as CopyChars<u8>>::copy_chars(*rdst, chars, length as usize);
    }
}

impl String {
    pub unsafe fn write_utf8(
        isolate: *mut Isolate,
        mut string: DirectHandle<Self>,
        buffer: *mut i8,
        capacity: usize,
        flags: Flags<Utf8EncodingFlag, i32>,
        processed_characters_return: *mut usize,
    ) -> usize {
        // DCHECK_IMPLIES(flags & Utf8EncodingFlag::NullTerminate, capacity > 0);
        rt::dcheck!(!(capacity > 0) || !buffer.is_null());
        string = Self::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, string, AllocationType::Young);
        let no_gc = DisallowGarbageCollection::new();
        let mut content = rt::room!(FlatContent);
        Self::get_flat_content(&raw mut content, string.arrow().arrow().arrow(), &raw const no_gc);
        // DCHECK(content.is_flat());
        let encoding_result: EncodingResult = if FlatContent::is_one_byte(&raw const content) {
            Utf8::encode_vector_u8(
                FlatContent::to_one_byte_vector(&raw const content),
                buffer,
                capacity,
                bitand_4(flags, Utf8EncodingFlag::NullTerminate).to_mask_type() != 0,
                bitand_4(flags, Utf8EncodingFlag::ReplaceInvalid).to_mask_type() != 0,
            )
        } else {
            Utf8::encode_vector_u16(
                FlatContent::to_uc16_vector(&raw const content),
                buffer,
                capacity,
                bitand_4(flags, Utf8EncodingFlag::NullTerminate).to_mask_type() != 0,
                bitand_4(flags, Utf8EncodingFlag::ReplaceInvalid).to_mask_type() != 0,
            )
        };
        if !processed_characters_return.is_null() {
            *processed_characters_return = encoding_result.characters_processed;
        }
        encoding_result.bytes_written
    }

    /// LINT.IfChange(StringDoesNotContainEscapeCharacters)
    pub unsafe fn does_not_contain_escape_characters(string: Tagged<Self>) -> bool {
        // This method is not optimized. It is only meant to be used in verification
        // code.
        let mut requires_escape = false;
        rt::object!(stream = StringCharacterStream::construct(string, 0));
        while StringCharacterStream::has_more(stream) && !requires_escape {
            let c = StringCharacterStream::get_next(stream);
            requires_escape = c < 0x20 || c == 0x22 || c == 0x5c || (c >= 0xD800 && c <= 0xDFFF);
        }
        !requires_escape
    }
}

// LINT.ThenChange(/src/json/json-stringifier.cc:StringDoesNotContainEscapeCharacters)

pub unsafe fn calculate_line_ends_impl_u8(
    line_ends: *mut SmallVector<i32, 32>,
    src: ConstVector<u8>,
    include_ending_line: bool,
) {
    let src_len = src.length();
    {
        // SIMD fast path for one-byte (Latin-1/ASCII) strings: scan for \n and \r
        // in 16-byte chunks using Highway.  U+2028/U+2029 cannot occur in
        // one-byte encoding so only \n and \r need to be checked.
        if src_len == 0 {
            if include_ending_line {
                SmallVector::push_back(line_ends, 0);
            }
            return;
        }
        let data = src.begin();
        let tag = rt::room!(Simd<u8, 16>);
        let stride: usize = 16;
        let v_lf = set_u8(tag, 0x0A);
        let v_cr = set_u8(tag, 0x0D);
        let mut i: i32 = 0;
        // Ensure every SIMD load is in-bounds AND that the scalar fallback can
        // always peek one character ahead for \r\n detection.
        let simd_end = src_len.wrapping_sub(1).wrapping_sub(stride as i32);
        while i <= simd_end {
            let chunk = load_u(tag, data.offset(i as isize));
            let is_line_end = or_mask128(generic_ops::eq(chunk, v_lf), generic_ops::eq(chunk, v_cr));
            if all_false(tag, is_line_end) {
                i = i.wrapping_add(stride as i32);
                continue;
            }
            // At least one line terminator in this chunk — process scalar.
            let mut j: usize = 0;
            while j < stride {
                // DCHECK_LT(i, src_len - 1);
                if is_line_terminator_sequence_u8(*data.offset(i as isize), *data.offset(i.wrapping_add(1) as isize)) {
                    SmallVector::push_back(line_ends, i);
                }
                j += 1;
                i = i.wrapping_add(1);
            }
        }
        // Scalar tail for remaining characters before the last one.
        while i < src_len.wrapping_sub(1) {
            if is_line_terminator_sequence_u8(*data.offset(i as isize), *data.offset((i + 1) as isize)) {
                SmallVector::push_back(line_ends, i);
            }
            i += 1;
        }
        // Handle the very last character (the loops above stop one short).
        if is_line_terminator_sequence_u8(*data.offset(src_len.wrapping_sub(1) as isize), 0) {
            SmallVector::push_back(line_ends, src_len.wrapping_sub(1));
        }
    }
    if include_ending_line {
        // Include one character beyond the end of script. The rewriter uses that
        // position for the implicit return statement.
        SmallVector::push_back(line_ends, src_len);
    }
}

pub unsafe fn calculate_line_ends_impl_u16(
    line_ends: *mut SmallVector<i32, 32>,
    src: ConstVector<u16>,
    include_ending_line: bool,
) {
    let src_len = src.length();
    // UC16 scalar path — must also handle U+2028 and U+2029.
    for i in 0..src_len.wrapping_sub(1) {
        if is_line_terminator_sequence_u16(*src.index(i as usize), *src.index((i + 1) as usize)) {
            SmallVector::push_back(line_ends, i);
        }
    }
    if src_len > 0 && is_line_terminator_sequence_u16(*src.index((src_len - 1) as usize), 0) {
        SmallVector::push_back(line_ends, src_len - 1);
    }
    if include_ending_line {
        // Include one character beyond the end of script. The rewriter uses that
        // position for the implicit return statement.
        SmallVector::push_back(line_ends, src_len);
    }
}

impl String {
    pub unsafe fn calculate_line_ends_vector_isolate(
        ret: *mut SmallVector<i32, 32>,
        isolate: *mut Isolate,
        mut src: DirectHandle<Self>,
        include_ending_line: bool,
    ) {
        src = Self::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, src, AllocationType::Young);
        let no_gc = DisallowGarbageCollection::new();
        // DCHECK(src->is_flat());
        Self::calculate_line_ends_vector_string(ret, src.deref(), include_ending_line, &raw const no_gc);
    }

    pub unsafe fn calculate_line_ends_vector_local_isolate(
        ret: *mut SmallVector<i32, 32>,
        isolate: *mut LocalIsolate,
        mut src: DirectHandle<Self>,
        include_ending_line: bool,
    ) {
        src = Self::flatten(isolate, src);
        let no_gc = DisallowGarbageCollection::new();
        // DCHECK(src->is_flat());
        Self::calculate_line_ends_vector_string(ret, src.deref(), include_ending_line, &raw const no_gc);
    }
}

rt::forward!(String as CalculateLineEndsVector<Isolate>: calculate_line_ends_vector(ret: *mut SmallVector<i32, 32>, isolate: *mut Isolate, src: DirectHandle<String>, include_ending_line: bool) = Self::calculate_line_ends_vector_isolate);
rt::forward!(String as CalculateLineEndsVector<LocalIsolate>: calculate_line_ends_vector(ret: *mut SmallVector<i32, 32>, isolate: *mut LocalIsolate, src: DirectHandle<String>, include_ending_line: bool) = Self::calculate_line_ends_vector_local_isolate);

impl String {
    /// Like the above, but guaranteed to not allocate on the V8 heap. Instead of
    /// flattening a non-flat string, its contents are copied into a temporary
    /// off-heap buffer.
    pub unsafe fn calculate_line_ends_vector_string(
        ret: *mut SmallVector<i32, 32>,
        src: Tagged<Self>,
        include_ending_line: bool,
        no_gc: *const DisallowGarbageCollection,
    ) {
        let length = Self::length(src.arrow());
        // Rough estimate of line count based on a roughly estimated average
        // length of packed code. Most scripts have < 32 lines.
        let line_count_estimate = ((length >> 6) + 16) as i32;
        SmallVector::construct::<{ INLINE_SIZE_32 }>(ret);
        let _line_ends = rt::guard(ret);
        SmallVector::reserve(ret, line_count_estimate as usize);
        // Dispatch on type of strings.
        if Self::is_flat(src.arrow()) {
            let mut content = rt::room!(FlatContent);
            Self::get_flat_content(&raw mut content, src.arrow(), no_gc);
            // DCHECK(content.is_flat());
            if FlatContent::is_one_byte(&raw const content) {
                calculate_line_ends_impl_u8(
                    ret,
                    FlatContent::to_one_byte_vector(&raw const content),
                    include_ending_line,
                );
            } else {
                calculate_line_ends_impl_u16(ret, FlatContent::to_uc16_vector(&raw const content), include_ending_line);
            }
        } else if Self::is_one_byte_representation(src.arrow()) {
            // Copy the non-flat string into an off-heap buffer to avoid allocating on
            // the V8 heap.
            let mut buffer = rt::room!(UniqueArray<u8>);
            UniqueArray::new_for_overwrite(&raw mut buffer, length as usize);
            let _buffer = rt::guard(&raw mut buffer);
            Self::write_to_flat(src, <UniqueArray<u8>>::begin_u8(&raw const buffer), 0, length);
            calculate_line_ends_impl_u8(
                ret,
                ConstVector::with_data(<UniqueArray<u8>>::begin_u8(&raw const buffer), length as usize),
                include_ending_line,
            );
        } else {
            let mut buffer = rt::room!(UniqueArray<u16>);
            UniqueArray::new_for_overwrite(&raw mut buffer, length as usize);
            let _buffer = rt::guard(&raw mut buffer);
            Self::write_to_flat(src, UniqueArray::begin(&raw const buffer), 0, length);
            calculate_line_ends_impl_u16(
                ret,
                ConstVector::with_data(<UniqueArray<u16>>::begin(&raw const buffer), length as usize),
                include_ending_line,
            );
        }
        core::mem::forget(_line_ends);
    }
}

pub trait CalculateLineEndsVector<IsolateT>: Sized {
    unsafe fn calculate_line_ends_vector(
        ret: *mut SmallVector<i32, 32>,
        isolate: *mut IsolateT,
        src: DirectHandle<String>,
        include_ending_line: bool,
    );
}

impl String {
    pub unsafe fn slow_equals(this: *const Self, other: Tagged<Self>) -> bool {
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(this));
        rt::dcheck!(!SharedStringAccessGuardIfNeeded::is_needed_string_bool(other, true));
        rt::temp!(t, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::not_needed(t.p());
        Self::slow_equals_with_access_guard(this, other, t.live())
    }

    pub unsafe fn slow_equals_with_access_guard(
        this: *const Self,
        mut other: Tagged<Self>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        // Fast check: negative check with lengths.
        let len = Self::length(this);
        if len != Self::length(other.arrow()) {
            return false;
        }
        if len == 0 {
            return true;
        }
        // Fast check: if at least one ThinString is involved, dereference it/them
        // and restart.
        if is_heap_object::<ThinString, CastTraitsThinString>(&raw const (*this).base.base.base)
            || is_2::<ThinString, _, _, CastTraitsThinString, _>(other)
        {
            if is_2::<ThinString, _, _, CastTraitsThinString, _>(other) {
                Tagged::assign::<InternalizedString, _>(
                    &raw mut other,
                    ThinString::actual(cast::<ThinString, Self, _, Tagged<ThinString>>(other).arrow()),
                );
            }
            if is_heap_object::<ThinString, CastTraitsThinString>(&raw const (*this).base.base.base) {
                return Self::equals(
                    ThinString::actual(
                        cast_ptr::<ThinString, _, Tagged<Self>>(this, SourceLocation::current_if_debug()).arrow(),
                    )
                    .arrow() as *const Self,
                    other,
                );
            } else {
                return Self::equals(this, other);
            }
        }
        // Fast check: if hash code is computed for both strings
        // a fast negative check can be performed.
        let mut this_hash: u32 = 0;
        let mut other_hash: u32 = 0;
        if Name::try_get_hash(this as *const Name, &raw mut this_hash)
            && Name::try_get_hash(other.arrow() as *const Name, &raw mut other_hash)
        {
            if this_hash != other_hash {
                return false;
            }
        }
        Self::slow_equals_non_thin_same_length_with_access_guard(this, len, other, access_guard)
    }

    pub unsafe fn slow_equals_non_thin_same_length(this: *const Self, len: u32, other: Tagged<Self>) -> bool {
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(this));
        rt::dcheck!(!SharedStringAccessGuardIfNeeded::is_needed_string_bool(other, true));
        rt::temp!(t, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::not_needed(t.p());
        Self::slow_equals_non_thin_same_length_with_access_guard(this, len, other, t.live())
    }

    pub unsafe fn slow_equals_non_thin_same_length_with_access_guard(
        this: *const Self,
        len: u32,
        other: Tagged<Self>,
        access_guard: *const SharedStringAccessGuardIfNeeded,
    ) -> bool {
        let no_gc = DisallowGarbageCollection::new();
        rt::dcheck!(0 != len);
        rt::dcheck!(len == Self::length(this));
        // DCHECK_EQ(len, other->length());
        // We know the strings are both non-empty. Compare the first chars
        // before we try to flatten the strings.
        if Self::get_with_access_guard(this, 0, access_guard)
            != Self::get_with_access_guard(other.arrow(), 0, access_guard)
        {
            return false;
        }
        if is_heap_object::<SeqOneByteString, CastTraitsSeqOneByteString>(&raw const (*this).base.base.base)
            && is_2::<SeqOneByteString, _, _, CastTraitsSeqOneByteString, _>(other)
        {
            let str1 = SeqOneByteString::get_chars_with_access_guard(
                cast_ptr::<SeqOneByteString, _, Tagged<Self>>(this, SourceLocation::current_if_debug()).arrow(),
                no_gc,
                access_guard,
            ) as *const u8;
            let str2 = SeqOneByteString::get_chars_with_access_guard(
                cast::<SeqOneByteString, Self, _, Tagged<SeqOneByteString>>(other).arrow(),
                no_gc,
                access_guard,
            ) as *const u8;
            return compare_chars_equal(str1, str2, len as usize);
        }
        rt::local!(comparator = StringComparator::construct());
        StringComparator::equals_string(comparator, Tagged::from_ptr(this), other, access_guard)
    }

    pub unsafe fn slow_equals_isolate(
        isolate: *mut Isolate,
        mut one: DirectHandle<Self>,
        mut two: DirectHandle<Self>,
    ) -> bool {
        // Fast check: negative check with lengths.
        let one_length = Self::length(one.arrow().arrow().arrow());
        if one_length != Self::length(two.arrow().arrow().arrow()) {
            return false;
        }
        if one_length == 0 {
            return true;
        }
        // Fast check: if at least one ThinString is involved, dereference it/them
        // and restart.
        if is_thin_string_heap_object(one.deref().base) || is_thin_string_heap_object(two.deref().base) {
            if is_thin_string_heap_object(one.deref().base) {
                one = DirectHandle::<Self>::from_direct_handle_internalized_string(direct_handle_tagged::<
                    InternalizedString,
                    Tagged<InternalizedString>,
                >(
                    ThinString::actual(cast::<ThinString, Self, _, Tagged<ThinString>>(one.deref()).arrow()),
                    isolate,
                ));
            }
            if is_thin_string_heap_object(two.deref().base) {
                two = DirectHandle::<Self>::from_direct_handle_internalized_string(direct_handle_tagged::<
                    InternalizedString,
                    Tagged<InternalizedString>,
                >(
                    ThinString::actual(cast::<ThinString, Self, _, Tagged<ThinString>>(two.deref()).arrow()),
                    isolate,
                ));
            }
            return Self::equals_isolate(isolate, one, two);
        }
        // Fast check: if hash code is computed for both strings
        // a fast negative check can be performed.
        let mut one_hash: u32 = 0;
        let mut two_hash: u32 = 0;
        if Name::try_get_hash(one.arrow().arrow().arrow() as *const Name, &raw mut one_hash)
            && Name::try_get_hash(two.arrow().arrow().arrow() as *const Name, &raw mut two_hash)
        {
            if one_hash != two_hash {
                return false;
            }
        }
        one = Self::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, one, AllocationType::Young);
        two = Self::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, two, AllocationType::Young);
        let no_gc = DisallowGarbageCollection::new();
        let mut flat1 = rt::room!(FlatContent);
        Self::get_flat_content(&raw mut flat1, one.arrow().arrow().arrow(), &raw const no_gc);
        let mut flat2 = rt::room!(FlatContent);
        Self::get_flat_content(&raw mut flat2, two.arrow().arrow().arrow(), &raw const no_gc);
        if FlatContent::is_one_byte(&raw const flat1) && FlatContent::is_one_byte(&raw const flat2) {
            return compare_chars_equal(
                FlatContent::to_one_byte_vector(&raw const flat1).begin(),
                FlatContent::to_one_byte_vector(&raw const flat2).begin(),
                one_length as usize,
            );
        } else if FlatContent::is_two_byte(&raw const flat1) && FlatContent::is_two_byte(&raw const flat2) {
            return compare_chars_equal(
                FlatContent::to_uc16_vector(&raw const flat1).begin(),
                FlatContent::to_uc16_vector(&raw const flat2).begin(),
                one_length as usize,
            );
        } else if FlatContent::is_one_byte(&raw const flat1) && FlatContent::is_two_byte(&raw const flat2) {
            return compare_chars_equal(
                FlatContent::to_one_byte_vector(&raw const flat1).begin(),
                FlatContent::to_uc16_vector(&raw const flat2).begin(),
                one_length as usize,
            );
        } else if FlatContent::is_two_byte(&raw const flat1) && FlatContent::is_one_byte(&raw const flat2) {
            return compare_chars_equal(
                FlatContent::to_uc16_vector(&raw const flat1).begin(),
                FlatContent::to_one_byte_vector(&raw const flat2).begin(),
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
        isolate: *mut Isolate,
        mut x: DirectHandle<Self>,
        mut y: DirectHandle<Self>,
    ) -> ComparisonResult {
        // A few fast case tests before we flatten.
        if x.is_identical_to_direct_handle(y) {
            return ComparisonResult::Equal;
        } else if Self::length(y.arrow().arrow().arrow()) == 0 {
            return if Self::length(x.arrow().arrow().arrow()) == 0 {
                ComparisonResult::Equal
            } else {
                ComparisonResult::GreaterThan
            };
        } else if Self::length(x.arrow().arrow().arrow()) == 0 {
            return ComparisonResult::LessThan;
        }
        let d = Self::get(x.arrow().arrow().arrow(), 0) as i32 - Self::get(y.arrow().arrow().arrow(), 0) as i32;
        if d < 0 {
            return ComparisonResult::LessThan;
        } else if d > 0 {
            return ComparisonResult::GreaterThan;
        }
        // Slow case.
        x = Self::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, x, AllocationType::Young);
        y = Self::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, y, AllocationType::Young);
        let no_gc = DisallowGarbageCollection::new();
        let mut result = ComparisonResult::Equal;
        let mut prefix_length = Self::length(x.arrow().arrow().arrow());
        if Self::length(y.arrow().arrow().arrow()) < prefix_length {
            prefix_length = Self::length(y.arrow().arrow().arrow());
            result = ComparisonResult::GreaterThan;
        } else if Self::length(y.arrow().arrow().arrow()) > prefix_length {
            result = ComparisonResult::LessThan;
        }
        let mut x_content = rt::room!(FlatContent);
        Self::get_flat_content(&raw mut x_content, x.arrow().arrow().arrow(), &raw const no_gc);
        let mut y_content = rt::room!(FlatContent);
        Self::get_flat_content(&raw mut y_content, y.arrow().arrow().arrow(), &raw const no_gc);
        let r: i32 = if FlatContent::is_one_byte(&raw const x_content) {
            let x_chars = FlatContent::to_one_byte_vector(&raw const x_content);
            if FlatContent::is_one_byte(&raw const y_content) {
                let y_chars = FlatContent::to_one_byte_vector(&raw const y_content);
                compare_chars(x_chars.begin(), y_chars.begin(), prefix_length as usize)
            } else {
                let y_chars = FlatContent::to_uc16_vector(&raw const y_content);
                compare_chars(x_chars.begin(), y_chars.begin(), prefix_length as usize)
            }
        } else {
            let x_chars = FlatContent::to_uc16_vector(&raw const x_content);
            if FlatContent::is_one_byte(&raw const y_content) {
                let y_chars = FlatContent::to_one_byte_vector(&raw const y_content);
                compare_chars(x_chars.begin(), y_chars.begin(), prefix_length as usize)
            } else {
                let y_chars = FlatContent::to_uc16_vector(&raw const y_content);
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
    let length = String::length(str_.arrow());
    if index > length {
        return length;
    }
    index
}

impl String {
    /// Perform ES6 21.1.3.8, including checking arguments.
    pub unsafe fn index_of(
        isolate: *mut Isolate,
        receiver: DirectHandle<Object>,
        search: DirectHandle<Object>,
        mut position: DirectHandle<Object>,
    ) -> TaggedObject {
        if is_null_or_undefined(receiver.deref_object()) {
            throw_new_error_return_failure!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::CalledOnNullOrUndefined,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                        c"String.prototype.indexOf".as_ptr(),
                        AllocationType::Young
                    )
                )
            );
        }
        let mut receiver_string = DirectHandle::<Self>::new();
        assign_return_failure_on_exception!(
            isolate,
            &raw mut receiver_string,
            Object::to_string::<_, MaybeDirectHandle<Self>, DirectHandle<Self>>(isolate, receiver)
        );
        let mut search_string = DirectHandle::<Self>::new();
        assign_return_failure_on_exception!(
            isolate,
            &raw mut search_string,
            Object::to_string::<_, MaybeDirectHandle<Self>, DirectHandle<Self>>(isolate, search)
        );
        assign_return_failure_on_exception_3!(
            isolate,
            &raw mut position,
            Object::to_integer_direct_handle(isolate, position)
        );
        let index = to_valid_index(receiver_string.deref(), position.deref_object());
        TaggedObject::from_tagged_impl(
            Smi::from_int(Self::index_of_string(isolate, receiver_string, search_string, index)).base,
        )
    }
}

pub unsafe fn search_string<T: Copy>(
    isolate: *mut Isolate,
    receiver_content: *mut FlatContent,
    pat_vector: ConstVector<T>,
    start_index: i32,
) -> i32
where
    StringSearch<T, u8>: regexp::New<T>,
    StringSearch<T, u16>: regexp::New<T>,
{
    if FlatContent::is_one_byte(receiver_content) {
        return string_search::search_string(
            isolate,
            FlatContent::to_one_byte_vector(receiver_content),
            pat_vector,
            start_index,
        );
    }
    string_search::search_string(isolate, FlatContent::to_uc16_vector(receiver_content), pat_vector, start_index)
}

impl String {
    /// Perform string match of pattern on subject, starting at start index.
    /// Caller must ensure that 0 <= start_index <= sub->length(), as this does not
    /// check any arguments.
    pub unsafe fn index_of_string(
        isolate: *mut Isolate,
        mut receiver: DirectHandle<Self>,
        mut search: DirectHandle<Self>,
        start_index: u32,
    ) -> i32 {
        // DCHECK_LE(start_index, receiver->length());
        let search_length = Self::length(search.arrow().arrow().arrow());
        if search_length == 0 {
            return start_index as i32;
        }
        let receiver_length = Self::length(receiver.arrow().arrow().arrow());
        if start_index.wrapping_add(search_length) > receiver_length {
            return -1;
        }
        receiver = Self::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, receiver, AllocationType::Young);
        search = Self::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, search, AllocationType::Young);
        let no_gc = DisallowGarbageCollection::new(); // ensure vectors stay valid
        // Extract flattened substrings of cons strings before getting encoding.
        let mut receiver_content = rt::room!(FlatContent);
        Self::get_flat_content(&raw mut receiver_content, receiver.arrow().arrow().arrow(), &raw const no_gc);
        let mut search_content = rt::room!(FlatContent);
        Self::get_flat_content(&raw mut search_content, search.arrow().arrow().arrow(), &raw const no_gc);
        // dispatch on type of strings
        if FlatContent::is_one_byte(&raw const search_content) {
            let pat_vector = FlatContent::to_one_byte_vector(&raw const search_content);
            return search_string(isolate, &mut { receiver_content }, pat_vector, start_index as i32);
        }
        let pat_vector = FlatContent::to_uc16_vector(&raw const search_content);
        search_string(isolate, &mut { receiver_content }, pat_vector, start_index as i32)
    }

    /// https://tc39.es/ecma262/#sec-getsubstitution
    /// get_substitution(matched, str, position, captures, replacement)
    /// Expand the $-expressions in the string and return a new string with
    /// the result.
    /// A {start_index} can be passed to specify where to start scanning the
    /// replacement string.
    pub unsafe fn get_substitution(
        isolate: *mut Isolate,
        match_: *mut StringMatch,
        mut replacement: DirectHandle<Self>,
        start_index: u32,
    ) -> MaybeDirectHandle<Self> {
        let factory = Isolate::factory(isolate);
        let replacement_length = Self::length(replacement.arrow().arrow().arrow()) as i32;
        let captures_length = StringMatch::capture_count(match_);
        replacement = Self::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, replacement, AllocationType::Young);
        let dollar_string =
            DirectHandle::from_handle(FactoryBase::<factory::Factory>::lookup_single_character_string_from_code(
                factory as *mut FactoryBase<factory::Factory>,
                b'$' as u16,
            ));
        let mut next_dollar_ix = Self::index_of_string(isolate, replacement, dollar_string, start_index);
        if next_dollar_ix < 0 {
            return MaybeDirectHandle::from_direct_handle(replacement);
        }
        rt::local!(builder = IncrementalStringBuilder::construct(isolate));
        if next_dollar_ix > 0 {
            IncrementalStringBuilder::append_string_string(
                builder,
                factory::Factory::new_sub_string_direct_handle(factory, replacement, 0, next_dollar_ix as u32),
            );
        }
        loop {
            let peek_ix = next_dollar_ix.wrapping_add(1);
            if peek_ix >= replacement_length {
                IncrementalStringBuilder::append_character(builder, b'$');
                return IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError);
            }
            let mut continue_from_ix: i32 = -1;
            let peek = Self::get(replacement.arrow().arrow().arrow(), peek_ix as u32);
            match peek {
                // $$
                36 /* '$' */ => {
                    IncrementalStringBuilder::append_character(builder, b'$');
                    continue_from_ix = peek_ix + 1;
                }
                // $& - match
                38 /* '&' */ => {
                    IncrementalStringBuilder::append_string_string(builder, StringMatch::get_match(match_));
                    continue_from_ix = peek_ix + 1;
                }
                // $` - prefix
                96 /* '`' */ => {
                    IncrementalStringBuilder::append_string_string(builder, StringMatch::get_prefix(match_));
                    continue_from_ix = peek_ix + 1;
                }
                // $' - suffix
                39 /* '\'' */ => {
                    IncrementalStringBuilder::append_string_string(builder, StringMatch::get_suffix(match_));
                    continue_from_ix = peek_ix + 1;
                }
                48 /* '0' */ | 49 /* '1' */ | 50 /* '2' */ | 51 /* '3' */ | 52 /* '4' */ | 53 /* '5' */ | 54 /* '6' */ | 55 /* '7' */ | 56 /* '8' */ | 57 /* '9' */ => 'switch: {
                    // Valid indices are $1 .. $9, $01 .. $09 and $10 .. $99
                    let mut scaled_index = peek as i32 - b'0' as i32;
                    let mut advance: i32 = 1;
                    if peek_ix + 1 < replacement_length {
                        let next_peek = Self::get(replacement.arrow().arrow().arrow(), (peek_ix + 1) as u32);
                        if next_peek >= b'0' as u16 && next_peek <= b'9' as u16 {
                            let new_scaled_index = scaled_index.wrapping_mul(10).wrapping_add(next_peek as i32 - b'0' as i32);
                            if new_scaled_index < captures_length {
                                scaled_index = new_scaled_index;
                                advance = 2;
                            }
                        }
                    }
                    if scaled_index == 0 || scaled_index >= captures_length {
                        IncrementalStringBuilder::append_character(builder, b'$');
                        continue_from_ix = peek_ix;
                        break 'switch;
                    }
                    let mut capture_exists = false;
                    let mut capture = DirectHandle::<Self>::new();
                    assign_return_on_exception!(&raw mut capture, StringMatch::get_capture(match_, scaled_index, &raw mut capture_exists));
                    if capture_exists {
                        IncrementalStringBuilder::append_string_string(builder, capture);
                    }
                    continue_from_ix = peek_ix.wrapping_add(advance);
                }
                60 /* '<' */ => 'switch: {
                    // $<name> - named capture
                    if !StringMatch::has_named_captures(match_) {
                        IncrementalStringBuilder::append_character(builder, b'$');
                        continue_from_ix = peek_ix;
                        break 'switch;
                    }
                    let bracket_string = DirectHandle::from_handle(FactoryBase::<factory::Factory>::lookup_single_character_string_from_code(factory as *mut FactoryBase<factory::Factory>, b'>' as u16));
                    let closing_bracket_ix = Self::index_of_string(isolate, replacement, bracket_string, (peek_ix + 1) as u32);
                    if closing_bracket_ix == -1 {
                        // No closing bracket was found, treat '$<' as a string literal.
                        IncrementalStringBuilder::append_character(builder, b'$');
                        continue_from_ix = peek_ix;
                        break 'switch;
                    }
                    let capture_name = factory::Factory::new_sub_string_direct_handle(factory, replacement, (peek_ix + 1) as u32, closing_bracket_ix as u32);
                    let mut capture = DirectHandle::<Self>::new();
                    let mut capture_state = CaptureState::UNMATCHED;
                    assign_return_on_exception!(&raw mut capture, StringMatch::get_named_capture(match_, capture_name, &raw mut capture_state));
                    if matches!(capture_state, CaptureState::MATCHED) {
                        IncrementalStringBuilder::append_string_string(builder, capture);
                    }
                    continue_from_ix = closing_bracket_ix.wrapping_add(1);
                }
                _ => {
                    IncrementalStringBuilder::append_character(builder, b'$');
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
                    IncrementalStringBuilder::append_string_string(
                        builder,
                        factory::Factory::new_sub_string_direct_handle(
                            factory,
                            replacement,
                            continue_from_ix as u32,
                            replacement_length as u32,
                        ),
                    );
                }
                return IncrementalStringBuilder::finish(builder, ShouldThrow::ThrowOnError);
            }
            // Append substring between the previous and the next $ character.
            if next_dollar_ix > continue_from_ix {
                IncrementalStringBuilder::append_string_string(
                    builder,
                    factory::Factory::new_sub_string_direct_handle(
                        factory,
                        replacement,
                        continue_from_ix as u32,
                        next_dollar_ix as u32,
                    ),
                );
            }
        }
    }
}

pub unsafe fn string_match_backwards_u8_u8(subject: ConstVector<u8>, pattern: ConstVector<u8>, idx: i32) -> i32 {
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

pub unsafe fn string_match_backwards_u8_u16(subject: ConstVector<u8>, pattern: ConstVector<u16>, idx: i32) -> i32 {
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

pub unsafe fn string_match_backwards_u16_u8(subject: ConstVector<u16>, pattern: ConstVector<u8>, idx: i32) -> i32 {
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

pub unsafe fn string_match_backwards_u16_u16(subject: ConstVector<u16>, pattern: ConstVector<u16>, idx: i32) -> i32 {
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
        isolate: *mut Isolate,
        receiver: DirectHandle<Object>,
        search: DirectHandle<Object>,
        mut position: DirectHandle<Object>,
    ) -> TaggedObject {
        if is_null_or_undefined(receiver.deref_object()) {
            throw_new_error_return_failure!(
                isolate,
                new_type_error_with_args_string_handle(
                    MessageTemplate::CalledOnNullOrUndefined,
                    FactoryBase::new_string_from_ascii_checked(
                        Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>,
                        c"String.prototype.lastIndexOf".as_ptr(),
                        AllocationType::Young
                    )
                )
            );
        }
        let mut receiver_string = DirectHandle::<Self>::new();
        assign_return_failure_on_exception!(
            isolate,
            &raw mut receiver_string,
            Object::to_string::<_, MaybeDirectHandle<Self>, DirectHandle<Self>>(isolate, receiver)
        );
        let mut search_string = DirectHandle::<Self>::new();
        assign_return_failure_on_exception!(
            isolate,
            &raw mut search_string,
            Object::to_string::<_, MaybeDirectHandle<Self>, DirectHandle<Self>>(isolate, search)
        );
        assign_return_failure_on_exception_3!(
            isolate,
            &raw mut position,
            Object::to_number::<_, MaybeDirectHandle<Number>, DirectHandle<Number>>(isolate, position)
        );
        let mut start_index: u32 = if is_nan(position.deref_object()) {
            Self::length(receiver_string.arrow().arrow().arrow())
        } else {
            assign_return_failure_on_exception_3!(
                isolate,
                &raw mut position,
                Object::to_integer_direct_handle(isolate, position)
            );
            to_valid_index(receiver_string.deref(), position.deref_object())
        };
        let pattern_length = Self::length(search_string.arrow().arrow().arrow());
        let receiver_length = Self::length(receiver_string.arrow().arrow().arrow());
        if start_index.wrapping_add(pattern_length) > receiver_length {
            start_index = receiver_length.wrapping_sub(pattern_length);
        }
        if pattern_length == 0 {
            return TaggedObject::from_tagged_impl(Smi::from_int(start_index as i32).base);
        }
        receiver_string =
            Self::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, receiver_string, AllocationType::Young);
        search_string =
            Self::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, search_string, AllocationType::Young);
        let no_gc = DisallowGarbageCollection::new(); // ensure vectors stay valid
        let mut receiver_content = rt::room!(FlatContent);
        Self::get_flat_content(&raw mut receiver_content, receiver_string.arrow().arrow().arrow(), &raw const no_gc);
        let mut search_content = rt::room!(FlatContent);
        Self::get_flat_content(&raw mut search_content, search_string.arrow().arrow().arrow(), &raw const no_gc);
        let last_index: i32 = if FlatContent::is_one_byte(&raw const search_content) {
            let pat_vector = FlatContent::to_one_byte_vector(&raw const search_content);
            if FlatContent::is_one_byte(&raw const receiver_content) {
                string_match_backwards_u8_u8(
                    FlatContent::to_one_byte_vector(&raw const receiver_content),
                    pat_vector,
                    start_index as i32,
                )
            } else {
                string_match_backwards_u16_u8(
                    FlatContent::to_uc16_vector(&raw const receiver_content),
                    pat_vector,
                    start_index as i32,
                )
            }
        } else {
            let pat_vector = FlatContent::to_uc16_vector(&raw const search_content);
            if FlatContent::is_one_byte(&raw const receiver_content) {
                string_match_backwards_u8_u16(
                    FlatContent::to_one_byte_vector(&raw const receiver_content),
                    pat_vector,
                    start_index as i32,
                )
            } else {
                string_match_backwards_u16_u16(
                    FlatContent::to_uc16_vector(&raw const receiver_content),
                    pat_vector,
                    start_index as i32,
                )
            }
        };
        TaggedObject::from_tagged_impl(Smi::from_int(last_index).base)
    }

    pub unsafe fn has_one_byte_prefix(this: *mut Self, str_: string_view) -> bool {
        Self::is_equal_to_string_view::<{ EqualityType::Prefix as i32 }>(this, str_)
    }
}

pub unsafe fn is_identifier_vector_u8(vec: ConstVector<u8>) -> bool {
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

pub unsafe fn is_identifier_vector_u16(vec: ConstVector<u16>) -> bool {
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
    pub unsafe fn is_identifier(isolate: *mut Isolate, mut str_: DirectHandle<Self>) -> bool {
        str_ = Self::flatten_isolate::<_, DirectHandle<ConsString>>(isolate, str_, AllocationType::Young);
        let no_gc = DisallowGarbageCollection::new();
        let mut flat = rt::room!(FlatContent);
        Self::get_flat_content(&raw mut flat, str_.arrow().arrow().arrow(), &raw const no_gc);
        if FlatContent::is_one_byte(&raw const flat) {
            is_identifier_vector_u8(FlatContent::to_one_byte_vector(&raw const flat))
        } else {
            is_identifier_vector_u16(FlatContent::to_uc16_vector(&raw const flat))
        }
    }
}

pub unsafe fn hash_string<Char: Copy, T: Copy, U: Copy>(
    string: Tagged<String>,
    start: usize,
    length: u32,
    seed: HashSeed,
    access_guard: *const SharedStringAccessGuardIfNeeded,
    out_one_byte_content: *mut optional<bool>,
) -> u32
where
    UniquePtrArray_2<[Char; 0], *mut Char>: rt::Destroy,
    *mut Char: CopyChars<u8> + CopyChars<u16>,
    StringWriteToFlatClosure<Char>: Call,
    T: json_stringifier::GetChars<Char>,
    U: GetChars<Char>,
    *const Char: TryParseArrayIndex + TryParseIntegerIndex + GetRapidHash,
{
    let no_gc = DisallowGarbageCollection::new();
    if length > String::MAX_HASH_CALC_LENGTH {
        return StringHasher::get_trivial_hash(length);
    }
    rt::scoped!(UniquePtrArray_2<[Char; 0], *mut Char>, buffer = UniquePtrArray_2::<[Char; 0], *mut Char>::new());
    let chars: *const Char = if is_cons_string(string.base) {
        // DCHECK_EQ(0, start);
        // DCHECK(!string->is_flat());
        UniquePtrArray_2::<[Char; 0], *mut Char>::reset_with_ptr(
            &raw mut buffer,
            rt::operator_new_array(rt::array_size::<Char>(length as usize, 0)) as *mut Char,
        );
        String::write_to_flat_with_access_guard(string, buffer.get(), 0, length, access_guard);
        buffer.get()
    } else {
        String::get_direct_string_chars::<Char, T, U>(string.arrow(), &raw const no_gc, access_guard).add(start)
    };
    StringHasher::hash_sequential_string(chars, length, seed, out_one_byte_content)
}

impl String {
    pub unsafe fn compute_and_set_raw_hash(this: *mut Self) -> u32 {
        Self::compute_and_set_raw_hash_with_out_one_byte_content(this, /* out_one_byte_content= */ ptr::null_mut())
    }

    pub unsafe fn compute_and_set_raw_hash_with_out_one_byte_content(
        this: *mut Self,
        out_one_byte_content: *mut optional<bool>,
    ) -> u32 {
        // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(this));
        rt::temp!(t, SharedStringAccessGuardIfNeeded);
        SharedStringAccessGuardIfNeeded::not_needed(t.p());
        Self::compute_and_set_raw_hash_with_access_guard(this, t.live(), out_one_byte_content)
    }
}

impl Name {
    /// Sets the hash field only if it is empty. Otherwise does nothing.
    /// This looks like the kind of function we'd put into header files, but it's
    /// only used right below, so putting it here keeps headers leaner and still
    /// allows the compiler to inline it.
    pub unsafe fn set_raw_hash_field_if_empty(this: *mut Self, hash: u32) {
        let mut field_value = NameHash::new(Self::EMPTY_HASH_FIELD as u32);
        __atomic_base::compare_exchange_strong(
            &raw mut (*this).raw_hash_field.base,
            &raw mut field_value,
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
        this: *mut Self,
        access_guard: *const SharedStringAccessGuardIfNeeded,
        out_one_byte_content: *mut optional<bool>,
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
            ReadOnlyHeap::early_get_read_only_roots(TaggedHeapObject::from_heap_object(
                &raw const (*this).base.base.base,
            ))
            .base,
        );
        let mut start: usize = 0;
        let mut string = Tagged::from_ptr(this);
        let mut shape = StringShape::new(string);
        if shape.is_sliced() {
            let sliced = cast::<SlicedString, Self, _, Tagged<SlicedString>>(string);
            start = SlicedString::offset(sliced.arrow()) as usize;
            string = SlicedString::parent(sliced.arrow());
            shape = StringShape::new(string);
        }
        if shape.is_cons() && Self::is_flat(string.arrow()) {
            string = ConsString::first(cast::<ConsString, Self, _, Tagged<ConsString>>(string).arrow());
            shape = StringShape::new(string);
        }
        if shape.is_thin() {
            Tagged::assign::<InternalizedString, _>(
                &raw mut string,
                ThinString::actual(cast::<ThinString, Self, _, Tagged<ThinString>>(string).arrow()),
            );
            shape = StringShape::new(string);
            if Self::length(this) == Self::length(string.arrow()) {
                // We are not running the hasher; leave out_one_byte_content untouched.
                let raw_hash = Name::raw_hash(string.arrow() as *mut Name);
                rt::dcheck!(Name::is_hash_field_computed(raw_hash));
                Name::set_raw_hash_field(this as *mut Name, raw_hash);
                return raw_hash;
            }
        }
        let raw_hash_field: u32 = if shape.is_one_byte() {
            hash_string::<u8, ExternalOneByteString, SeqOneByteString>(
                string,
                start,
                Self::length(this),
                seed,
                access_guard,
                out_one_byte_content,
            )
        } else {
            hash_string::<u16, ExternalTwoByteString, SeqTwoByteString>(
                string,
                start,
                Self::length(this),
                seed,
                access_guard,
                out_one_byte_content,
            )
        };
        Name::set_raw_hash_field_if_empty(this as *mut Name, raw_hash_field);
        // Check the hash code is there (or a forwarding index if the string was
        // internalized/externalized in parallel).
        // DCHECK(has_hash_code() || HasForwardingIndex(ACQUIRE_LOAD));
        // Ensure that the hash value of 0 is never computed.
        // DCHECK_NE(HashBits::decode(raw_hash_field), 0);
        raw_hash_field
    }

    pub unsafe fn slow_as_array_index(this: *mut Self, index: *mut u32) -> bool {
        let length = Self::length(this);
        if length <= Name::MAX_CACHED_ARRAY_INDEX_LENGTH as u32 {
            let field = Name::ensure_raw_hash(this as *mut Name); // Force computation of hash code.
            if !Name::is_integer_index(field) {
                return false;
            }
            *index = StringHasher::decode_array_index_from_hash_field_with_seed(
                field,
                HashSeed::from_read_only_roots(
                    ReadOnlyHeap::early_get_read_only_roots(TaggedHeapObject::from_heap_object(
                        &raw const (*this).base.base.base,
                    ))
                    .base,
                ),
            );
            return true;
        }
        if length == 0 || length > Name::MAX_ARRAY_INDEX_SIZE as u32 {
            return false;
        }
        rt::object!(stream = StringCharacterStream::construct(Tagged::from_ptr(this), 0));
        string_to_index(stream, index)
    }

    pub unsafe fn slow_as_integer_index(this: *mut Self, index: *mut usize) -> bool {
        let length = Self::length(this);
        if length <= Name::MAX_CACHED_ARRAY_INDEX_LENGTH as u32 {
            let field = Name::ensure_raw_hash(this as *mut Name); // Force computation of hash code.
            if !Name::is_integer_index(field) {
                return false;
            }
            *index = StringHasher::decode_array_index_from_hash_field_with_seed(
                field,
                HashSeed::from_read_only_roots(
                    ReadOnlyHeap::early_get_read_only_roots(TaggedHeapObject::from_heap_object(
                        &raw const (*this).base.base.base,
                    ))
                    .base,
                ),
            ) as usize;
            return true;
        }
        if length == 0 || length > Name::MAX_INTEGER_INDEX_SIZE as u32 {
            return false;
        }
        rt::object!(stream = StringCharacterStream::construct(Tagged::from_ptr(this), 0));
        string_to_index_string_character_stream(stream, index)
    }

    pub unsafe fn print_on(this: *mut Self, file: *mut IOFILE) {
        let length = Self::length(this);
        for i in 0..length {
            printf_io_file(file, c"%c".as_ptr(), rt::va!(Self::get(this, i) as i32));
        }
    }

    pub unsafe fn print_on_ostream(this: *mut Self, ostream: *mut ostream) {
        let length = Self::length(this);
        for i in 0..length {
            ostream::put(ostream, Self::get(this, i) as i8);
        }
    }
}

impl SeqString {
    /// Truncate the string in-place if possible and return the result.
    /// In case of new_length == 0, the empty string is returned without
    /// truncating the original string.
    pub unsafe fn truncate(isolate: *mut Isolate, string: Handle<Self>, new_length: u32) -> Handle<String> {
        if new_length == 0 {
            return Handle::from_handle(FactoryBase::<factory::Factory>::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase<factory::Factory>
            ));
        }
        let old_length = String::length(string.arrow().arrow() as *const String);
        if old_length <= new_length {
            return Handle::from_handle(string);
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
        let heap = Isolate::heap_mut(isolate);
        if !HeapLayout::in_any_large_space(string.deref().base) {
            // Sizes are pointer size aligned, so that we can use filler objects
            // that are a multiple of pointer size.
            // No slot invalidation needed since sequential strings hold no recorded
            // slots.
            Heap::notify_object_size_change(
                heap,
                string.deref().base,
                old_size,
                new_size,
                ClearRecordedSlots::new(false),
            );
        }
        // We are storing the new length using release store after creating a filler
        // for the left-over space to avoid races with the sweeper thread.
        String::set_length_with_release_store_tag(string.arrow().arrow() as *mut String, new_length, RELEASE_STORE);
        Self::clear_padding(string.arrow().arrow());
        Handle::from_handle(string)
    }

    pub unsafe fn get_data_and_padding_sizes(this: *const Self) -> DataAndPaddingSizes {
        if is_heap_object::<SeqOneByteString, CastTraitsSeqOneByteString>(&raw const (*this).base.base.base.base) {
            return SeqOneByteString::get_data_and_padding_sizes(
                cast_ptr::<SeqOneByteString, _, Tagged<Self>>(this, SourceLocation::current_if_debug()).arrow(),
            );
        }
        SeqTwoByteString::get_data_and_padding_sizes(
            cast_ptr::<SeqTwoByteString, _, Tagged<Self>>(this, SourceLocation::current_if_debug()).arrow(),
        )
    }
}

impl SeqOneByteString {
    pub unsafe fn get_data_and_padding_sizes(this: *const Self) -> DataAndPaddingSizes {
        let len = String::length(&raw const (*this).base.base);
        let data_size = Self::data_size_for(len as i32);
        let padding_size = Self::size_for(len as i32).wrapping_sub(data_size);
        DataAndPaddingSizes { data_size, padding_size }
    }
}

impl SeqTwoByteString {
    pub unsafe fn get_data_and_padding_sizes(this: *const Self) -> DataAndPaddingSizes {
        let len = String::length(&raw const (*this).base.base);
        let data_size = Self::data_size_for(len as i32);
        let padding_size = Self::size_for(len as i32).wrapping_sub(data_size);
        DataAndPaddingSizes { data_size, padding_size }
    }
}

impl SeqString {
    /// Zero out only the padding bytes of this string.
    pub unsafe fn clear_padding(this: *mut Self) {
        let sz = Self::get_data_and_padding_sizes(this);
        rt::dcheck!(
            sz.data_size.wrapping_add(sz.padding_size) == HeapObject::size(&raw const (*this).base.base.base.base)
        );
        if sz.padding_size == 0 {
            return;
        }
        rt::memset(
            HeapObject::address(&raw const (*this).base.base.base.base).wrapping_add(sz.data_size as usize)
                as *mut rt::c_void,
            0i32,
            sz.padding_size as usize,
        );
    }
}

impl ConsString {
    pub unsafe fn get(this: *const Self, mut index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u16 {
        rt::dcheck!(index >= 0 && index < String::length(this as *const String));
        // Check for a flattened cons string
        if String::length(Self::second(this).arrow()) == 0 {
            let left = Self::first(this);
            return String::get(left.arrow(), index);
        }
        let mut string = cast_ptr::<String, _, Tagged<Self>>(this, SourceLocation::current_if_debug());
        loop {
            if StringShape::new(string).is_cons() {
                let cons_string = cast::<Self, String, _, Tagged<Self>>(string);
                let left = Self::first(cons_string.arrow());
                if String::length(left.arrow()) > index {
                    string = left;
                } else {
                    index = index.wrapping_sub(String::length(left.arrow()));
                    string = Self::second(cons_string.arrow());
                }
            } else {
                return String::get_with_access_guard(string.arrow(), index, access_guard);
            }
        }
    }
}

rt::forward!(ConsString as Get<u16>: get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u16 = Self::get);

impl ConsString {
    /// Prints the entire cons tree.
    pub unsafe fn print_tree(this: *mut Self) {
        rt::scoped!(
            StackString,
            s = StackString::with_move(
                &mut rt::scoped(deque::<pair<Tagged<String>, i32>>::from_string(initializer_list::of(&[
                    pair::<Tagged<String>, i32>::with_u1_cons_string(this, 0)
                ])))
                .0
            )
        );
        while !StackString::empty(&raw const s) {
            let elem = *StackString::top_mut::<32>(&raw mut s);
            StackString::pop::<32>(&raw mut s);
            let depth = elem.second;
            if is_cons_string(elem.first.base) {
                let cons = cast::<Self, String, _, Tagged<Self>>(elem.first);
                rt::printf(c"%d %p\n".as_ptr(), rt::va!(depth, cons.base.base.ptr() as *mut rt::c_void));
                StackString::push::<32>(
                    &raw mut s,
                    &mut pair::with_u1(Self::second(cons.arrow()), depth.wrapping_add(1)),
                );
                StackString::push::<32>(
                    &raw mut s,
                    &mut pair::with_u1(Self::first(cons.arrow()), depth.wrapping_add(1)),
                );
            } else {
                rt::printf(c"%d ".as_ptr(), rt::va!(depth));
                HeapObject::print_with_obj(TaggedObject::from_tagged_impl(elem.first.base.base));
            }
        }
    }
}

impl ThinString {
    pub unsafe fn get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u16 {
        String::get_with_access_guard(Self::actual(this).arrow() as *const String, index, access_guard)
    }
}

rt::forward!(ThinString as Get<u16>: get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u16 = Self::get);

impl SlicedString {
    pub unsafe fn get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u16 {
        String::get_with_access_guard(
            Self::parent(this).arrow(),
            (Self::offset(this) as u32).wrapping_add(index),
            access_guard,
        )
    }
}

rt::forward!(SlicedString as Get<u16>: get(this: *const Self, index: u32, access_guard: *const SharedStringAccessGuardIfNeeded) -> u16 = Self::get);

impl ExternalStringResourceWrapper {
    /// Allocates a wrapper that doesn't own a resource yet.
    pub unsafe fn make(isolate: *mut Isolate) -> *mut Self {
        // The inline API fast paths rely on this layout.
        const { assert!(offset_of!(Self, resource) == Internals::EXTERNAL_STRING_RESOURCE_WRAPPER_RESOURCE_OFFSET as usize) };
        const { assert!(size_of::<*mut ExternalStringResourceBase>() == size_of::<usize>()) };
        // DCHECK(AllowGarbageCollection::is_allowed());
        make_garbage_collected::<Self, AllocationDispatcher<Self, { CanContainMixins::No as i32 }>, 0>(
            CppHeap::get_allocation_handle(Heap::cpp_heap(Isolate::heap_mut(isolate))),
        )
    }

    /// Disposes the resource, if the wrapper still owns one.
    pub unsafe fn destroy(this: *mut Self) { Self::dispose_resource(this); }
}

rt::forward!(ExternalStringResourceWrapper as Dtor: dtor(this: *mut Self) = Self::destroy);

#[cfg(not(feature = "libv8.so"))]
impl ExternalStringResourceWrapper {
    /// Unaccounts the resource from the isolate and disposes it, if the wrapper
    /// still owns one.
    pub unsafe fn dispose_resource(this: *mut Self) {
        let resource = Self::release_resource(this);
        if resource.is_null() {
            return;
        }
        // Null once the CppHeap is detached, e.g. in its final GC during the
        // isolate's teardown.
        let isolate = Heap::isolate_for_cpp_heap_finalizers(this as *const rt::c_void);
        // The embedder callbacks must not allocate on the V8 heap.
        ExternalStringResourceBase::unaccount(resource, isolate as *mut v8_isolate::Isolate);
        ExternalStringResourceBase::dyn_dispose(resource);
    }
}

impl ExternalString {
    /// Size in bytes of the external payload.
    pub unsafe fn external_payload_size(this: *const Self) -> i32 {
        let length_multiplier: i32 =
            if String::is_two_byte_representation(&raw const (*this).base.base) { SHORT_SIZE } else { CHAR_SIZE };
        (String::length(&raw const (*this).base.base) as i32).wrapping_mul(length_multiplier)
    }
}

impl FlatStringReader {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate, str_: DirectHandle<String>) {
        Relocatable::construct(this as *mut Relocatable, isolate);
        (*this).base.vptr = rt::table!(FLAT_STRING_READER_VTABLE);
        (*this).str_ = str_;
        (*this).length = String::length(str_.arrow().arrow().arrow());
        Self::post_garbage_collection(this);
    }

    pub unsafe fn post_garbage_collection(this: *mut Self) {
        // DCHECK(str_->is_flat());
        let no_gc = DisallowGarbageCollection::new();
        // This does not actually prevent the vector from being relocated later.
        let mut content = rt::room!(FlatContent);
        String::get_flat_content(&raw mut content, (*this).str_.arrow().arrow().arrow(), &raw const no_gc);
        // DCHECK(content.is_flat());
        (*this).is_one_byte = FlatContent::is_one_byte(&raw const content);
        if (*this).is_one_byte {
            (*this).start = FlatContent::to_one_byte_vector(&raw const content).begin() as *const rt::c_void;
        } else {
            (*this).start = FlatContent::to_uc16_vector(&raw const content).begin() as *const rt::c_void;
        }
    }
}

impl ConsStringIterator {
    pub unsafe fn initialize(this: *mut Self, cons_string: Tagged<ConsString>, offset: u32) {
        rt::dcheck!(!cons_string.base.is_null());
        (*this).root = cons_string;
        (*this).consumed = offset;
        // Force stack blown condition to trigger restart.
        (*this).depth = 1;
        (*this).maximum_depth = Self::STACK_SIZE.wrapping_add((*this).depth);
        rt::dcheck!(Self::stack_blown(this));
    }

    pub unsafe fn continue_(this: *mut Self, offset_out: *mut u32) -> Tagged<String> {
        rt::dcheck!((*this).depth != 0);
        rt::dcheck!(0 == *offset_out);
        let mut blew_stack = Self::stack_blown(this);
        let mut string = <Tagged<String>>::new();
        // Get the next leaf if there is one.
        if !blew_stack {
            string = Self::next_leaf(this, &raw mut blew_stack);
        }
        // Restart search from root.
        if blew_stack {
            rt::dcheck!(string.base.is_null());
            string = Self::search(this, offset_out);
        }
        // Ensure future calls return null immediately.
        if string.base.is_null() {
            Self::reset(this, Tagged::new(), 0);
        }
        string
    }

    pub unsafe fn search(this: *mut Self, offset_out: *mut u32) -> Tagged<String> {
        let mut cons_string = (*this).root;
        // Reset the stack, pushing the root string.
        (*this).depth = 1;
        (*this).maximum_depth = 1;
        (*this).frames[0] = cons_string;
        let consumed = (*this).consumed;
        let mut offset: u32 = 0;
        loop {
            // Loop until the string is found which contains the target offset.
            let mut string = ConsString::first(cons_string.arrow());
            let mut length = String::length(string.arrow());
            let type_: i32;
            if consumed < offset.wrapping_add(length) {
                // Target offset is in the left branch.
                // Keep going if we're still in a ConString.
                type_ = Map::instance_type(HeapObject::map(string.arrow() as *const HeapObject).arrow()) as i32;
                if (type_ as u32 & STRING_REPRESENTATION_MASK) == kConsStringTag {
                    cons_string = cast::<ConsString, String, _, Tagged<ConsString>>(string);
                    Self::push_left(this, cons_string);
                    continue;
                }
                // Tell the stack we're done descending.
                Self::adjust_maximum_depth(this);
            } else {
                // Descend right.
                // Update progress through the string.
                offset = offset.wrapping_add(length);
                // Keep going if we're still in a ConString.
                string = ConsString::second(cons_string.arrow());
                type_ = Map::instance_type(HeapObject::map(string.arrow() as *const HeapObject).arrow()) as i32;
                if (type_ as u32 & STRING_REPRESENTATION_MASK) == kConsStringTag {
                    cons_string = cast::<ConsString, String, _, Tagged<ConsString>>(string);
                    Self::push_right(this, cons_string);
                    continue;
                }
                // Need this to be updated for the current string.
                length = String::length(string.arrow());
                // Account for the possibility of an empty right leaf.
                // This happens only if we have asked for an offset outside the string.
                if length == 0 {
                    // Reset so future operations will return null immediately.
                    Self::reset(this, Tagged::new(), 0);
                    return Tagged::new();
                }
                // Tell the stack we're done descending.
                Self::adjust_maximum_depth(this);
                // Pop stack so next iteration is in correct place.
                Self::pop(this);
            }
            rt::dcheck!(length != 0);
            // Adjust return values and exit.
            (*this).consumed = offset.wrapping_add(length);
            *offset_out = consumed.wrapping_sub(offset);
            return string;
        }
    }

    pub unsafe fn next_leaf(this: *mut Self, blew_stack: *mut bool) -> Tagged<String> {
        loop {
            // Tree traversal complete.
            if (*this).depth == 0 {
                *blew_stack = false;
                return Tagged::new();
            }
            // We've lost track of higher nodes.
            if Self::stack_blown(this) {
                *blew_stack = true;
                return Tagged::new();
            }
            // Go right.
            let mut cons_string = *(&raw mut (*this).frames as *mut Tagged<ConsString>)
                .offset(Self::offset_for_depth((*this).depth.wrapping_sub(1)) as isize);
            let mut string = ConsString::second(cons_string.arrow());
            let mut type_ = Map::instance_type(HeapObject::map(string.arrow() as *const HeapObject).arrow()) as i32;
            if (type_ as u32 & STRING_REPRESENTATION_MASK) != kConsStringTag {
                // Pop stack so next iteration is in correct place.
                Self::pop(this);
                let length = String::length(string.arrow());
                // Could be a flattened ConsString.
                if length == 0 {
                    continue;
                }
                (*this).consumed = (*this).consumed.wrapping_add(length);
                return string;
            }
            cons_string = cast::<ConsString, String, _, Tagged<ConsString>>(string);
            Self::push_right(this, cons_string);
            // Need to traverse all the way left.
            loop {
                // Continue left.
                string = ConsString::first(cons_string.arrow());
                type_ = Map::instance_type(HeapObject::map(string.arrow() as *const HeapObject).arrow()) as i32;
                if (type_ as u32 & STRING_REPRESENTATION_MASK) != kConsStringTag {
                    Self::adjust_maximum_depth(this);
                    let length = String::length(string.arrow());
                    if length == 0 {
                        // Skip empty left-hand sides of ConsStrings.
                        break;
                    }
                    (*this).consumed = (*this).consumed.wrapping_add(length);
                    return string;
                }
                cons_string = cast::<ConsString, String, _, Tagged<ConsString>>(string);
                Self::push_left(this, cons_string);
            }
        }
    }
}

impl String {
    /// Returns the address of the character at an offset into this string.
    /// Requires: this->is_flat()
    pub unsafe fn address_of_character_at(
        this: *mut Self,
        mut start_index: u32,
        no_gc: *const DisallowGarbageCollection,
    ) -> *const u8 {
        rt::dcheck!(Self::is_flat(this));
        let mut subject = Tagged::from_ptr(this);
        let mut shape = StringShape::new(subject);
        if shape.is_cons() {
            subject = ConsString::first(cast::<ConsString, Self, _, Tagged<ConsString>>(subject).arrow());
            shape = StringShape::new(subject);
        } else if shape.is_sliced() {
            start_index = start_index.wrapping_add(SlicedString::offset(
                cast::<SlicedString, Self, _, Tagged<SlicedString>>(subject).arrow(),
            ) as u32);
            subject = SlicedString::parent(cast::<SlicedString, Self, _, Tagged<SlicedString>>(subject).arrow());
            shape = StringShape::new(subject);
        }
        if shape.is_thin() {
            Tagged::assign::<InternalizedString, _>(
                &raw mut subject,
                ThinString::actual(cast::<ThinString, Self, _, Tagged<ThinString>>(subject).arrow()),
            );
            shape = StringShape::new(subject);
        }
        let _cmp = cmp_le_impl_i32_u32(0, start_index);
        rt::check!(_cmp, v8_fatal, c"0 <= start_index");
        check_le_3!(start_index, Self::length(subject.arrow()), c"start_index <= subject->length()");
        StringShape::dispatch_to_specific_type_address_of_character_at_closure(
            &raw const shape,
            subject,
            &mut OverloadAddressOfCharacterAtClosure::new(
                StringAddressOfCharacterAtClosure { no_gc, start_index: &raw mut start_index },
                StringAddressOfCharacterAtClosure_3 { no_gc, start_index: &raw mut start_index },
                StringAddressOfCharacterAtClosure_4 { start_index: &raw mut start_index },
                StringAddressOfCharacterAtClosure_5 { start_index: &raw mut start_index },
                StringAddressOfCharacterAtClosure_2 { _empty: 0 },
            ),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAddressOfCharacterAtClosure {
    pub no_gc: *const DisallowGarbageCollection,
    pub start_index: *mut u32,
}

impl StringAddressOfCharacterAtClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<SeqOneByteString>) -> *const u8 {
        SeqOneByteString::get_chars(s.arrow(), *(*this).no_gc).offset(*(*this).start_index as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAddressOfCharacterAtClosure_3 {
    pub no_gc: *const DisallowGarbageCollection,
    pub start_index: *mut u32,
}

impl StringAddressOfCharacterAtClosure_3 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<SeqTwoByteString>) -> *const u8 {
        SeqTwoByteString::get_chars(s.arrow(), *(*this).no_gc).offset(*(*this).start_index as isize) as *const u8
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAddressOfCharacterAtClosure_4 {
    pub start_index: *mut u32,
}

impl StringAddressOfCharacterAtClosure_4 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<ExternalOneByteString>) -> *const u8 {
        ExternalOneByteString::get_chars(s.arrow()).offset(*(*this).start_index as isize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAddressOfCharacterAtClosure_5 {
    pub start_index: *mut u32,
}

impl StringAddressOfCharacterAtClosure_5 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<ExternalTwoByteString>) -> *const u8 {
        ExternalTwoByteString::get_chars(s.arrow()).offset(*(*this).start_index as isize) as *const u8
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringAddressOfCharacterAtClosure_2 {
    pub _empty: u8,
}

impl StringAddressOfCharacterAtClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, s: Tagged<String>) -> *const u8 { unreachable!() }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/objects/string.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
