// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-regexp-inl.h, src/objects/js-regexp.cc, src/objects/js-regexp.h

use crate::builtin_definitions::builtin;
use crate::include::v8_maybe::NULL_MAYBE;
use crate::include::v8_regexp::RegExp;
use crate::lib::array::array;
use crate::lib::optional::optional;
use crate::lib::utility::pair;
use crate::src::base::flags;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BitField};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::memory::read_unaligned_value;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::ConstVector;
use crate::src::builtins::builtins::Builtins;
use crate::src::common::globals::{AllocationHint, AllocationType, NewJSObjectType, StoreOrigin, TAGGED_SIZE};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::ptr_compr::TrustedSpaceCompressionScheme;
use crate::src::copies::include::v8_maybe::nothing_should_throw;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{Construct, FactoryBase};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::allocation_site::AllocationSite;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::{cast, trusted_cast, trusted_cast_ptr, unchecked_cast_ptr};
use crate::src::objects::code::Code;
use crate::src::objects::dictionary::{
    BaseDictionaryShape, BaseNameDictionary, BaseNameDictionaryShape, Dictionary, NameDictionary, NameDictionaryShape,
};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase, TrustedFixedArray};
use crate::src::objects::fixed_array_base::{FixedArrayBase, TrustedFixedArrayBase};
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::hash_table::{BaseShape, HashTable};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject, is_js_function};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::{JSFunction, JSFunctionWithPrototype};
use crate::src::objects::js_objects::JSObject;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::is_undefined_object;
use crate::src::objects::property_details::{PropertyCellType, PropertyDetails};
use crate::src::objects::regexp_match_info::RegExpMatchInfo;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{FlatStringReader, String};
use crate::src::objects::struct_::Struct;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedSmi};
use crate::src::objects::tagged_field::{SmiBitFieldMember, TaggedField, TaggedMember};
use crate::src::objects::trusted_object::ExposedTrustedObject;
use crate::src::objects::union::{JSAny, JSPrototype};
use crate::src::regexp::regexp;
use crate::src::regexp::regexp_flags::{Flag, flag, try_flag_from_char};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer::{CodePointerMember, TrustedPointerMember};
use crate::src::sandbox::trusted_pointer_tag::REGEXP_DATA_TRUSTED_POINTER_TAG;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExp {
    pub base: JSObject,
    pub data: TrustedPointerMember<RegExpData>,
    pub flags: TaggedMember<Object>,
}
const _: () = assert!(JSRegExpFlag::None as i32 == RegExp::NONE as i32);
const _: () = assert!(JSRegExpFlag::HasIndices as i32 == RegExp::HAS_INDICES as i32);
const _: () = assert!(JSRegExpFlag::HasIndices as i32 == flag::HAS_INDICES);
const _: () = assert!(JSRegExpFlag::Global as i32 == RegExp::GLOBAL as i32);
const _: () = assert!(JSRegExpFlag::Global as i32 == flag::GLOBAL);
const _: () = assert!(JSRegExpFlag::IgnoreCase as i32 == RegExp::IGNORE_CASE as i32);
const _: () = assert!(JSRegExpFlag::IgnoreCase as i32 == flag::IGNORE_CASE);
const _: () = assert!(JSRegExpFlag::Linear as i32 == RegExp::LINEAR as i32);
const _: () = assert!(JSRegExpFlag::Linear as i32 == flag::LINEAR);
const _: () = assert!(JSRegExpFlag::Multiline as i32 == RegExp::MULTILINE as i32);
const _: () = assert!(JSRegExpFlag::Multiline as i32 == flag::MULTILINE);
const _: () = assert!(JSRegExpFlag::DotAll as i32 == RegExp::DOT_ALL as i32);
const _: () = assert!(JSRegExpFlag::DotAll as i32 == flag::DOT_ALL);
const _: () = assert!(JSRegExpFlag::Unicode as i32 == RegExp::UNICODE as i32);
const _: () = assert!(JSRegExpFlag::Unicode as i32 == flag::UNICODE);
const _: () = assert!(JSRegExpFlag::UnicodeSets as i32 == RegExp::UNICODE_SETS as i32);
const _: () = assert!(JSRegExpFlag::UnicodeSets as i32 == flag::UNICODE_SETS);
const _: () = assert!(JSRegExpFlag::Sticky as i32 == RegExp::STICKY as i32);
const _: () = assert!(JSRegExpFlag::Sticky as i32 == flag::STICKY);

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum JSRegExpFlag {
    None = 0,
    Global,
    IgnoreCase,
    Multiline = 4,
    Sticky = 8,
    Unicode = 16,
    DotAll = 32,
    Linear = 64,
    HasIndices = 128,
    UnicodeSets = 256,
}

impl JSRegExpFlag {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if !matches!(number, 0..=2 | 4 | 8 | 16 | 32 | 64 | 128 | 256) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSRegExp {
    pub const FLAG_COUNT: i32 = 9;

    #[inline]
    pub unsafe fn as_js_regexp_flags(f: Flags<i32, i32, i32>) -> Flags<JSRegExpFlag, u32> {
        <Flags<JSRegExpFlag, u32>>::with_mask(f.to_i32() as u32)
    }

    #[inline]
    pub unsafe fn as_regexp_flags(f: Flags<JSRegExpFlag, u32>) -> Flags<i32, i32, i32> {
        Flags::<i32, i32, i32>::with_mask(f.to_u32() as i32)
    }

    #[inline]
    pub unsafe fn flag_from_char(c: i8) -> optional<i32> {
        let mut f = try_flag_from_char(c);
        if !f.base.base.base.base.base.has_value() {
            return f;
        }
        if *optional::<i32>::value_mut(&raw mut f) == flag::LINEAR
            && !V8_FLAGS.enable_experimental_regexp_engine.to_bool()
        {
            return optional::<i32>::new_2();
        }
        f
    }

    /// Each capture (including the match itself) needs two registers.
    #[inline]
    pub unsafe fn registers_for_capture_count(count: i32) -> i32 { count.wrapping_add(1).wrapping_mul(2) }

    #[inline]
    pub unsafe fn capture_count_for_registers(register_count: i32) -> i32 { register_count.wrapping_sub(2) / 2 }

    /// ATOM regexps don't have captures.
    pub const ATOM_CAPTURE_COUNT: i32 = 0;

    pub const ATOM_REGISTER_COUNT: i32 = 2;

    pub const IN_OBJECT_FIELD_COUNT: i32 = 1;

    /// The initial value of the last_index field on a new JSRegExp instance.
    pub const INITIAL_LAST_INDEX_VALUE: i32 = 0;

    #[inline]
    pub unsafe fn size() -> i32 { Self::SIZE }

    /// Descriptor array index to important methods in the prototype.
    pub const EXEC_FUNCTION_DESCRIPTOR_INDEX: i32 = 1;

    pub const SYMBOL_MATCH_FUNCTION_DESCRIPTOR_INDEX: i32 = 15;

    pub const SYMBOL_MATCH_ALL_FUNCTION_DESCRIPTOR_INDEX: i32 = 16;

    pub const SYMBOL_REPLACE_FUNCTION_DESCRIPTOR_INDEX: i32 = 17;

    pub const SYMBOL_SEARCH_FUNCTION_DESCRIPTOR_INDEX: i32 = 18;

    pub const SYMBOL_SPLIT_FUNCTION_DESCRIPTOR_INDEX: i32 = 19;

    /// The uninitialized value for a regexp code object.
    pub const UNINITIALIZED_VALUE: i32 = -1;

    /// If the backtrack limit is set to this marker value, no limit is applied.
    pub const NO_BACKTRACK_LIMIT: u32 = 0;

    /// The heuristic value for the length of the subject string for which we
    /// tier-up to the compiler immediately, instead of using the interpreter.
    pub const TIER_UP_FOR_SUBJECT_LENGTH_VALUE: i32 = 1000;

    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    pub const LAST_INDEX_OFFSET: i32 = Self::HEADER_SIZE;

    pub const SIZE: i32 = Self::HEADER_SIZE + Self::IN_OBJECT_FIELD_COUNT * TAGGED_SIZE;
}

#[inline]
pub unsafe fn bitor(lhs: JSRegExpFlag, rhs: JSRegExpFlag) -> Flags<JSRegExpFlag, u32> {
    flags::bitor::<JSRegExpFlag, u32>(<Flags<JSRegExpFlag, u32>>::from_flag_js_regexp_flag(lhs), rhs)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpData {
    pub base: ExposedTrustedObject,
    pub type_tag: TaggedMember<Smi>,
    pub original_source: TaggedMember<String>,
    pub escaped_source: TaggedMember<String>,
    pub flags: TaggedMember<Smi>,
    pub wrapper: TaggedMember<RegExpDataWrapper>,
    pub quick_check_mask: u32,
    pub quick_check_value: u32,
    /// One bit per latin-1 character.  Set means no match can begin with that
    /// character; clear means "maybe".
    ///
    /// TODO(jgruber): Move the quick-check fields down to IrRegExpData.  Only
    /// Irregexp ever fills them in, so ATOM data pays 40 bytes for nothing.
    /// EXPERIMENTAL data is already an IrRegExpData, but shares the exec path's
    /// check with IRREGEXP and does not fill the fields in either, so the fields
    /// stay dead there whichever class they live on.
    pub quick_check_reject_bitset: [u32; RegExpData::QUICK_CHECK_BITSET_WORDS as usize],
    pub internal_flags: u32,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RegExpDataType {
    /// A simple string match.
    ATOM,
    /// Compiled with Irregexp (code or bytecode).
    IRREGEXP,
    /// Compiled to use the experimental linear time engine.
    EXPERIMENTAL,
}

/// Flags not exposed to JS, stored separately from flags above.
/// TODO(jgruber): Merge these into flags, which has spare bits.
pub type InternalFlag = u32;
impl RegExpData {
    /// Set if either quick-check filter was built.  Most regexps get neither,
    /// so this lets the exec path skip straight past both with one test
    /// instead of loading the subject and running the bitset check to find out.
    pub const HAS_QUICK_CHECK: InternalFlag = 1 << 0;
}

impl RegExpDataType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::EXPERIMENTAL as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl RegExpData {
    /// The first-character bitset covers the latin-1 range, one bit per character.
    pub const QUICK_CHECK_BITSET_CHARS: i32 = 256;

    pub const QUICK_CHECK_BITSET_BITS_PER_WORD: i32 = 32;

    pub const QUICK_CHECK_BITSET_WORDS: i32 = Self::QUICK_CHECK_BITSET_CHARS / Self::QUICK_CHECK_BITSET_BITS_PER_WORD;

    /// Where |c| lives in the bitset: which word to load, and which bit to test
    /// in it.  For 'a' (97) that is word 3, bit 1.
    #[inline]
    pub unsafe fn quick_check_bitset_bit(c: u8) -> pair<i32, u32> {
        pair::<i32, u32>::with_u1(
            c as i32 / Self::QUICK_CHECK_BITSET_BITS_PER_WORD,
            1 << (c as i32 % Self::QUICK_CHECK_BITSET_BITS_PER_WORD),
        )
    }

    #[inline]
    pub unsafe fn type_supports_captures(t: RegExpDataType) -> bool {
        matches!(t, RegExpDataType::IRREGEXP | RegExpDataType::EXPERIMENTAL)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpDataWrapper {
    pub base: Struct,
    pub data: TrustedPointerMember<RegExpData>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomRegExpData {
    pub base: RegExpData,
    pub pattern: TaggedMember<String>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IrRegExpData {
    pub base: RegExpData,
    pub latin1_bytecode: TaggedMember<TrustedByteArray, TrustedSpaceCompressionScheme>,
    pub uc16_bytecode: TaggedMember<TrustedByteArray, TrustedSpaceCompressionScheme>,
    pub capture_name_map: TaggedMember<TrustedFixedArray, TrustedSpaceCompressionScheme>,
    pub latin1_code: CodePointerMember,
    pub uc16_code: CodePointerMember,
    pub max_register_count: TaggedMember<Smi>,
    pub capture_count: TaggedMember<Smi>,
    pub ticks_until_tier_up: TaggedMember<Smi>,
    pub backtrack_limit: TaggedMember<Smi>,
    pub bit_field: SmiBitFieldMember<IrRegExpDataBits>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IrRegExpDataBits {
    pub base: BitFieldGroup<IrRegExpDataBits, u32>,
}

impl IrRegExpDataBits {
    #[inline]
    pub unsafe fn with_can_be_zero_length(self, value: bool) -> Self {
        self.base.with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_is_linear_executable(self, value: bool) -> Self {
        self.base.with::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_1 }, 0, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::new() } }
}

rt::forward!(IrRegExpDataBits as New<u32>: new(p1: u32) -> Self = Self::from_u32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExpResult {
    pub base: JSArray,
}

impl JSRegExpResult {
    // TODO(joshualitt): We would like to add printers and verifiers to
    // JSRegExpResult, and maybe JSRegExpResultIndices, but both have the same
    // instance type as JSArray.

    /// Slot indices of the in-object properties, relative to JSArray::HEADER_SIZE.
    pub const INDEX_SLOT_INDEX: i32 = 0;

    pub const INPUT_SLOT_INDEX: i32 = 1;

    pub const GROUPS_SLOT_INDEX: i32 = 2;

    pub const REGEXP_INPUT_SLOT_INDEX: i32 = 3;

    pub const REGEXP_LAST_INDEX_SLOT_INDEX: i32 = 4;

    pub const IN_OBJECT_PROPERTY_COUNT: i32 = 5;

    pub const INDEX_OFFSET: i32 = JSArray::HEADER_SIZE + Self::INDEX_SLOT_INDEX * TAGGED_SIZE;

    pub const INPUT_OFFSET: i32 = JSArray::HEADER_SIZE + Self::INPUT_SLOT_INDEX * TAGGED_SIZE;

    pub const GROUPS_OFFSET: i32 = JSArray::HEADER_SIZE + Self::GROUPS_SLOT_INDEX * TAGGED_SIZE;

    pub const REGEXP_INPUT_OFFSET: i32 = JSArray::HEADER_SIZE + Self::REGEXP_INPUT_SLOT_INDEX * TAGGED_SIZE;

    pub const REGEXP_LAST_INDEX_OFFSET: i32 = JSArray::HEADER_SIZE + Self::REGEXP_LAST_INDEX_SLOT_INDEX * TAGGED_SIZE;

    pub const SIZE: i32 = JSArray::HEADER_SIZE + Self::IN_OBJECT_PROPERTY_COUNT * TAGGED_SIZE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExpResultWithIndices {
    pub base: JSRegExpResult,
}

impl JSRegExpResultWithIndices {
    /// Additional in-object property past JSRegExpResult's fields.
    pub const ADDITIONAL_IN_OBJECT_PROPERTY_COUNT: i32 = 1;

    pub const INDICES_OFFSET: i32 = JSRegExpResult::SIZE;

    pub const SIZE: i32 = JSRegExpResult::SIZE + Self::ADDITIONAL_IN_OBJECT_PROPERTY_COUNT * TAGGED_SIZE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExpResultIndices {
    pub base: JSArray,
}

impl JSRegExpResultIndices {
    pub const GROUPS_SLOT_INDEX: i32 = 0;

    pub const IN_OBJECT_PROPERTY_COUNT: i32 = 1;

    pub const GROUPS_OFFSET: i32 = JSArray::HEADER_SIZE + Self::GROUPS_SLOT_INDEX * TAGGED_SIZE;

    pub const SIZE: i32 = JSArray::HEADER_SIZE + Self::IN_OBJECT_PROPERTY_COUNT * TAGGED_SIZE;

    /// Descriptor index of groups.
    pub const GROUPS_DESCRIPTOR_INDEX: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExpConstructor {
    pub base: JSFunctionWithPrototype,
}

impl JSRegExp {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn last_index(this: *const Self) -> TaggedObject {
        <TaggedField<Object, 20>>::load::<TaggedObject, 20>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            0,
        )
    }

    #[inline]
    pub unsafe fn set_last_index(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedField<Object, 20>>::store_object::<20>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base.base),
            value,
        );
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot_object(
            &raw mut (*this).base.base.base,
            HeapObject::raw_maybe_weak_field(&raw const (*this).base.base.base, Self::LAST_INDEX_OFFSET),
            value,
            mode,
        );
    }

    /// Instance fields accessors.
    /// Returns the escaped source as specced by
    /// https://tc39.es/ecma262/#sec-escaperegexppattern.
    #[inline]
    pub unsafe fn source(this: *const Self, isolate: IsolateForSandbox) -> Tagged<String> {
        RegExpData::escaped_source(Self::data(this, isolate).arrow())
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags<JSRegExpFlag, u32> {
        let smi = cast::<TaggedObject, TaggedSmi, Smi, Object>((*this).flags.load_object());
        <Flags<JSRegExpFlag, u32>>::with_mask(smi.value() as u32)
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_object(&raw mut (*this).flags, &raw mut (*this).base.base.base, value, mode);
    }

    #[inline]
    pub unsafe fn data(this: *const Self, isolate: IsolateForSandbox) -> Tagged<RegExpData> {
        TrustedPointerMember::<RegExpData>::load::<{ REGEXP_DATA_TRUSTED_POINTER_TAG }>(
            &raw const (*this).data,
            isolate,
        )
    }

    #[inline]
    pub unsafe fn set_data(this: *mut Self, value: Tagged<RegExpData>, mode: WriteBarrierMode) {
        TrustedPointerMember::<RegExpData>::store::<Tagged<RegExpData>, { REGEXP_DATA_TRUSTED_POINTER_TAG }>(
            &raw mut (*this).data,
            &raw mut (*this).base.base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_data(this: *const Self) -> bool {
        !TrustedPointerMember::<RegExpData>::is_empty(&raw const (*this).data)
    }

    #[inline]
    pub unsafe fn clear_data(this: *mut Self) {
        TrustedPointerMember::<RegExpData>::clear(&raw mut (*this).data, &raw mut (*this).base.base.base);
    }

    #[inline]
    pub unsafe fn flags_to_string(flags: Flags<JSRegExpFlag, u32>, out_buffer: *mut array<i8, 10>) -> *const i8 {
        let mut cursor: i32 = 0;
        let buffer = out_buffer;
        if bitand_4::<JSRegExpFlag, u32>(flags, JSRegExpFlag::HasIndices).to_u32() != 0 {
            let v_2 = cursor;
            cursor = v_2.wrapping_add(1);
            *array::<i8, 10>::index_mut(buffer, v_2 as usize) = b'd' as i8;
        }
        if bitand_4::<JSRegExpFlag, u32>(flags, JSRegExpFlag::Global).to_u32() != 0 {
            let v_2 = cursor;
            cursor = v_2.wrapping_add(1);
            *array::<i8, 10>::index_mut(buffer, v_2 as usize) = b'g' as i8;
        }
        if bitand_4::<JSRegExpFlag, u32>(flags, JSRegExpFlag::IgnoreCase).to_u32() != 0 {
            let v_2 = cursor;
            cursor = v_2.wrapping_add(1);
            *array::<i8, 10>::index_mut(buffer, v_2 as usize) = b'i' as i8;
        }
        if bitand_4::<JSRegExpFlag, u32>(flags, JSRegExpFlag::Linear).to_u32() != 0 {
            let v_2 = cursor;
            cursor = v_2.wrapping_add(1);
            *array::<i8, 10>::index_mut(buffer, v_2 as usize) = b'l' as i8;
        }
        if bitand_4::<JSRegExpFlag, u32>(flags, JSRegExpFlag::Multiline).to_u32() != 0 {
            let v_2 = cursor;
            cursor = v_2.wrapping_add(1);
            *array::<i8, 10>::index_mut(buffer, v_2 as usize) = b'm' as i8;
        }
        if bitand_4::<JSRegExpFlag, u32>(flags, JSRegExpFlag::DotAll).to_u32() != 0 {
            let v_2 = cursor;
            cursor = v_2.wrapping_add(1);
            *array::<i8, 10>::index_mut(buffer, v_2 as usize) = b's' as i8;
        }
        if bitand_4::<JSRegExpFlag, u32>(flags, JSRegExpFlag::Unicode).to_u32() != 0 {
            let v_2 = cursor;
            cursor = v_2.wrapping_add(1);
            *array::<i8, 10>::index_mut(buffer, v_2 as usize) = b'u' as i8;
        }
        if bitand_4::<JSRegExpFlag, u32>(flags, JSRegExpFlag::UnicodeSets).to_u32() != 0 {
            let v_2 = cursor;
            cursor = v_2.wrapping_add(1);
            *array::<i8, 10>::index_mut(buffer, v_2 as usize) = b'v' as i8;
        }
        if bitand_4::<JSRegExpFlag, u32>(flags, JSRegExpFlag::Sticky).to_u32() != 0 {
            let v_2 = cursor;
            cursor = v_2.wrapping_add(1);
            *array::<i8, 10>::index_mut(buffer, v_2 as usize) = b'y' as i8;
        }
        let v_2 = cursor;
        cursor = v_2.wrapping_add(1);
        *array::<i8, 10>::index_mut(buffer, v_2 as usize) = 0;
        array::<i8, 10>::data_mut(buffer)
    }
}

impl RegExpData {
    #[inline]
    pub unsafe fn type_tag(this: *const Self) -> RegExpDataType {
        RegExpDataType::from_raw((*this).type_tag.load_smi().value() as u8)
    }

    #[inline]
    pub unsafe fn set_type_tag(this: *mut Self, type_: RegExpDataType) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).type_tag,
            this as *mut HeapObject,
            Smi::from_enum_regexp_data_type(type_),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn original_source(this: *const Self) -> Tagged<String> { (*this).original_source.load() }

    #[inline]
    pub unsafe fn set_original_source(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).original_source, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn escaped_source(this: *const Self) -> Tagged<String> { (*this).escaped_source.load() }

    #[inline]
    pub unsafe fn set_escaped_source(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).escaped_source, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> Flags<JSRegExpFlag, u32> {
        <Flags<JSRegExpFlag, u32>>::with_mask((*this).flags.load_smi().value() as u32)
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, flags: Flags<JSRegExpFlag, u32>) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).flags,
            this as *mut HeapObject,
            Smi::from_int(flags.to_u32() as i32),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn wrapper(this: *const Self) -> Tagged<RegExpDataWrapper> { (*this).wrapper.load() }

    #[inline]
    pub unsafe fn set_wrapper(this: *mut Self, value: Tagged<RegExpDataWrapper>, mode: WriteBarrierMode) {
        <TaggedMember<RegExpDataWrapper>>::store(&raw mut (*this).wrapper, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn quick_check_mask(this: *const Self) -> u32 { (*this).quick_check_mask }

    #[inline]
    pub unsafe fn set_quick_check_mask(this: *mut Self, value: u32) { (*this).quick_check_mask = value; }

    #[inline]
    pub unsafe fn quick_check_value(this: *const Self) -> u32 { (*this).quick_check_value }

    #[inline]
    pub unsafe fn set_quick_check_value(this: *mut Self, value: u32) { (*this).quick_check_value = value; }

    #[inline]
    pub unsafe fn set_quick_check_reject_bitset_word(this: *mut Self, index: i32, value: u32) {
        *(&raw mut (*this).quick_check_reject_bitset as *mut u32).offset(index as isize) = value;
    }

    #[inline]
    pub unsafe fn internal_flags(this: *const Self) -> u32 { (*this).internal_flags }

    #[inline]
    pub unsafe fn set_internal_flags(this: *mut Self, value: u32) { (*this).internal_flags = value; }

    #[inline]
    pub unsafe fn clear_quick_check(this: *mut Self) {
        (*this).quick_check_mask = 0;
        (*this).quick_check_value = 0;
        for i in 0..Self::QUICK_CHECK_BITSET_WORDS {
            *(&raw mut (*this).quick_check_reject_bitset as *mut u32).offset(i as isize) = 0;
        }
        // HAS_QUICK_CHECK is the only internal flag, so this clears the quick check
        // too.  The padding just tags along, since it sits in the same tail and is
        // otherwise never written.
        (*this).internal_flags = 0;
    }

    #[inline]
    pub unsafe fn capture_count(this: *const Self) -> i32 {
        match Self::type_tag(this) {
            RegExpDataType::ATOM => 0,
            RegExpDataType::EXPERIMENTAL | RegExpDataType::IRREGEXP => {
                IrRegExpData::capture_count(unchecked_cast_ptr::<Self, IrRegExpData, Tagged<Self>>(this).arrow())
            }
        }
    }
}

impl RegExpDataWrapper {
    #[inline]
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).regexp_data_wrapper_map());
        (*this).data = TrustedPointerMember::<RegExpData>::new();
    }
}

rt::forward!(RegExpDataWrapper as Construct: construct(this: *mut Self, witness: *const AllocationWitness) = Self::construct);

impl RegExpDataWrapper {
    #[inline]
    pub unsafe fn data(this: *const Self, isolate: IsolateForSandbox) -> Tagged<RegExpData> {
        TrustedPointerMember::<RegExpData>::load::<{ REGEXP_DATA_TRUSTED_POINTER_TAG }>(
            &raw const (*this).data,
            isolate,
        )
    }

    #[inline]
    pub unsafe fn set_data(this: *mut Self, value: Tagged<RegExpData>, mode: WriteBarrierMode) {
        TrustedPointerMember::<RegExpData>::store::<Tagged<RegExpData>, { REGEXP_DATA_TRUSTED_POINTER_TAG }>(
            &raw mut (*this).data,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

impl AtomRegExpData {
    #[inline]
    pub unsafe fn pattern(this: *const Self) -> Tagged<String> { (*this).pattern.load() }

    #[inline]
    pub unsafe fn set_pattern(this: *mut Self, value: Tagged<String>, mode: WriteBarrierMode) {
        <TaggedMember<String>>::store(&raw mut (*this).pattern, this as *mut HeapObject, value, mode);
    }
}

impl IrRegExpData {
    #[inline]
    pub unsafe fn latin1_code(this: *const Self, isolate: IsolateForSandbox) -> Tagged<Code> {
        CodePointerMember::load_2::<13>(&raw const (*this).latin1_code, isolate)
    }

    #[inline]
    pub unsafe fn set_latin1_code(this: *mut Self, value: Tagged<Code>, mode: WriteBarrierMode) {
        CodePointerMember::store_2::<13>(&raw mut (*this).latin1_code, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn has_latin1_code(this: *const Self) -> bool {
        !CodePointerMember::is_empty(&raw const (*this).latin1_code)
    }

    #[inline]
    pub unsafe fn clear_latin1_code(this: *mut Self) {
        CodePointerMember::clear(&raw mut (*this).latin1_code, this as *mut HeapObject);
    }

    #[inline]
    pub unsafe fn uc16_code(this: *const Self, isolate: IsolateForSandbox) -> Tagged<Code> {
        CodePointerMember::load_2::<13>(&raw const (*this).uc16_code, isolate)
    }

    #[inline]
    pub unsafe fn set_uc16_code(this: *mut Self, value: Tagged<Code>, mode: WriteBarrierMode) {
        CodePointerMember::store_2::<13>(&raw mut (*this).uc16_code, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn has_uc16_code(this: *const Self) -> bool {
        !CodePointerMember::is_empty(&raw const (*this).uc16_code)
    }

    #[inline]
    pub unsafe fn clear_uc16_code(this: *mut Self) {
        CodePointerMember::clear(&raw mut (*this).uc16_code, this as *mut HeapObject);
    }

    #[inline]
    pub unsafe fn has_code(this: *const Self, is_one_byte: bool) -> bool {
        if is_one_byte { Self::has_latin1_code(this) } else { Self::has_uc16_code(this) }
    }

    #[inline]
    pub unsafe fn set_code(this: *mut Self, is_one_byte: bool, code: Tagged<Code>) {
        if is_one_byte {
            Self::set_latin1_code(this, code, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else {
            Self::set_uc16_code(this, code, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
    }

    #[inline]
    pub unsafe fn code(this: *const Self, isolate: IsolateForSandbox, is_one_byte: bool) -> Tagged<Code> {
        if is_one_byte { Self::latin1_code(this, isolate) } else { Self::uc16_code(this, isolate) }
    }

    #[inline]
    pub unsafe fn latin1_bytecode(this: *const Self) -> Tagged<TrustedByteArray> { (*this).latin1_bytecode.load() }

    #[inline]
    pub unsafe fn set_latin1_bytecode(this: *mut Self, value: Tagged<TrustedByteArray>, mode: WriteBarrierMode) {
        TaggedMember::<TrustedByteArray, TrustedSpaceCompressionScheme>::store(
            &raw mut (*this).latin1_bytecode,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_latin1_bytecode(this: *const Self) -> bool { !(*this).latin1_bytecode.load().base.is_null() }

    #[inline]
    pub unsafe fn clear_latin1_bytecode(this: *mut Self) {
        TaggedMember::<TrustedByteArray, TrustedSpaceCompressionScheme>::store(
            &raw mut (*this).latin1_bytecode,
            this as *mut HeapObject,
            <Tagged<TrustedByteArray>>::new(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn uc16_bytecode(this: *const Self) -> Tagged<TrustedByteArray> { (*this).uc16_bytecode.load() }

    #[inline]
    pub unsafe fn set_uc16_bytecode(this: *mut Self, value: Tagged<TrustedByteArray>, mode: WriteBarrierMode) {
        TaggedMember::<TrustedByteArray, TrustedSpaceCompressionScheme>::store(
            &raw mut (*this).uc16_bytecode,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn has_uc16_bytecode(this: *const Self) -> bool { !(*this).uc16_bytecode.load().base.is_null() }

    #[inline]
    pub unsafe fn clear_uc16_bytecode(this: *mut Self) {
        TaggedMember::<TrustedByteArray, TrustedSpaceCompressionScheme>::store(
            &raw mut (*this).uc16_bytecode,
            this as *mut HeapObject,
            <Tagged<TrustedByteArray>>::new(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn capture_name_map(this: *const Self) -> Tagged<TrustedFixedArray> { (*this).capture_name_map.load() }

    #[inline]
    pub unsafe fn set_capture_name_map_tagged(
        this: *mut Self,
        value: Tagged<TrustedFixedArray>,
        mode: WriteBarrierMode,
    ) {
        TaggedMember::<TrustedFixedArray, TrustedSpaceCompressionScheme>::store(
            &raw mut (*this).capture_name_map,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_capture_name_map(this: *mut Self, value: DirectHandle<TrustedFixedArray>) {
        if value.is_null() {
            Self::clear_capture_name_map(this);
        } else {
            Self::set_capture_name_map_tagged(this, value.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
    }

    #[inline]
    pub unsafe fn has_capture_name_map(this: *const Self) -> bool { !(*this).capture_name_map.load().base.is_null() }

    #[inline]
    pub unsafe fn clear_capture_name_map(this: *mut Self) {
        TaggedMember::<TrustedFixedArray, TrustedSpaceCompressionScheme>::store(
            &raw mut (*this).capture_name_map,
            this as *mut HeapObject,
            <Tagged<TrustedFixedArray>>::new(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn has_bytecode(this: *const Self, is_one_byte: bool) -> bool {
        if is_one_byte { Self::has_latin1_bytecode(this) } else { Self::has_uc16_bytecode(this) }
    }

    #[inline]
    pub unsafe fn clear_bytecode(this: *mut Self, is_one_byte: bool) {
        if is_one_byte {
            Self::clear_latin1_bytecode(this);
        } else {
            Self::clear_uc16_bytecode(this);
        }
    }

    #[inline]
    pub unsafe fn set_bytecode(this: *mut Self, is_one_byte: bool, bytecode: Tagged<TrustedByteArray>) {
        if is_one_byte {
            Self::set_latin1_bytecode(this, bytecode, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else {
            Self::set_uc16_bytecode(this, bytecode, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
    }

    #[inline]
    pub unsafe fn bytecode(this: *const Self, is_one_byte: bool) -> Tagged<TrustedByteArray> {
        if is_one_byte { Self::latin1_bytecode(this) } else { Self::uc16_bytecode(this) }
    }

    #[inline]
    pub unsafe fn max_register_count(this: *const Self) -> i32 { (*this).max_register_count.load_smi().value() }

    #[inline]
    pub unsafe fn set_max_register_count(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).max_register_count,
            this as *mut HeapObject,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Number of captures (without the match itself).
    #[inline]
    pub unsafe fn capture_count(this: *const Self) -> i32 { (*this).capture_count.load_smi().value() }

    #[inline]
    pub unsafe fn set_capture_count(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).capture_count,
            this as *mut HeapObject,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn ticks_until_tier_up(this: *const Self) -> i32 { (*this).ticks_until_tier_up.load_smi().value() }

    #[inline]
    pub unsafe fn set_ticks_until_tier_up(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).ticks_until_tier_up,
            this as *mut HeapObject,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn backtrack_limit(this: *const Self) -> i32 { (*this).backtrack_limit.load_smi().value() }

    #[inline]
    pub unsafe fn set_backtrack_limit(this: *mut Self, value: i32) {
        <TaggedMember<Smi>>::store_smi(
            &raw mut (*this).backtrack_limit,
            this as *mut HeapObject,
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn bit_field(this: *const Self) -> IrRegExpDataBits { (*this).bit_field.load() }

    #[inline]
    pub unsafe fn set_bit_field(this: *mut Self, value: IrRegExpDataBits) {
        SmiBitFieldMember::<IrRegExpDataBits>::store(&raw mut (*this).bit_field, value);
    }

    #[inline]
    pub unsafe fn can_be_zero_length(this: *const Self) -> bool {
        Self::bit_field(this).base.get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_can_be_zero_length(this: *mut Self, value: bool) {
        Self::set_bit_field(
            this,
            Self::bit_field(this)
                .base
                .with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_linear_executable(this: *const Self) -> bool {
        Self::bit_field(this).base.get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0, 0>()
    }
}

impl JSRegExpResultIndices {
    pub unsafe fn build_indices(
        isolate: *mut Isolate,
        match_info: DirectHandle<RegExpMatchInfo>,
        re_data: DirectHandle<RegExpData>,
    ) -> DirectHandle<Self> {
        let indices = DirectHandle::<Self>::from_handle(cast::<Handle<JSObject>, Handle<Self>, Self, JSObject>(
            Factory::new_js_object_from_map(
                Isolate::factory(isolate),
                DirectHandle::<Map>::from_handle(Isolate::regexp_result_indices_map(isolate)),
                AllocationType::Young,
                MaybeDirectHandle::<AllocationSite>::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ),
        ));
        // Initialize indices length to avoid having a partially initialized object
        // should GC be triggered by creating a NewFixedArray.
        JSArray::set_length(indices.arrow().arrow().arrow() as *mut JSArray, Smi::zero());
        // Build indices array from RegExpMatchInfo.
        let num_indices = RegExpMatchInfo::number_of_capture_registers(match_info.arrow().arrow().arrow());
        let num_results = num_indices >> 1;
        let indices_array = DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            num_results as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        JSArray::set_content(
            isolate,
            DirectHandle::<JSArray>::from_direct_handle_js_regexp_result_indices(indices),
            DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(indices_array),
        );
        for i in 0..num_results {
            let start_offset =
                RegExpMatchInfo::capture(match_info.arrow().arrow().arrow(), RegExpMatchInfo::capture_start_index(i));
            let end_offset =
                RegExpMatchInfo::capture(match_info.arrow().arrow().arrow(), RegExpMatchInfo::capture_end_index(i));
            // Any unmatched captures are set to undefined, otherwise we set them to a
            // subarray of the indices.
            if start_offset == -1 {
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    indices_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                    TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
                    ),
                    DEFAULT_MODE,
                );
            } else {
                let indices_sub_array =
                    DirectHandle::<FixedArray>::from_handle(FactoryBase::<Factory>::new_fixed_array(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        2,
                        AllocationType::Young,
                        AllocationHint::new(),
                    ));
                <TaggedArrayBase<FixedArray, Object>>::set(
                    indices_sub_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    0,
                    Smi::from_int(start_offset),
                );
                <TaggedArrayBase<FixedArray, Object>>::set(
                    indices_sub_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    1,
                    Smi::from_int(end_offset),
                );
                let indices_sub_jsarray =
                    DirectHandle::<JSArray>::from_handle(Factory::new_js_array_with_elements_u32(
                        Isolate::factory(isolate),
                        DirectHandle::<FixedArrayBase>::from_direct_handle_fixed_array(indices_sub_array),
                        ElementsKind::PACKED_SMI_ELEMENTS,
                        2,
                        AllocationType::Young,
                    ));
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    indices_array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                    TaggedObject::from_tagged_impl(indices_sub_jsarray.deref().base.base),
                    DEFAULT_MODE,
                );
            }
        }
        // If there are no capture groups, set the groups property to undefined.
        let groups_index = FieldIndex::for_descriptor(
            HeapObject::map(indices.arrow().arrow().arrow() as *const HeapObject),
            InternalIndex::new(Self::GROUPS_DESCRIPTOR_INDEX as usize),
        );
        if !matches!(RegExpData::type_tag(re_data.arrow().arrow().arrow()), RegExpDataType::IRREGEXP)
            || !IrRegExpData::has_capture_name_map(
                trusted_cast::<DirectHandle<RegExpData>, DirectHandle<IrRegExpData>, IrRegExpData, RegExpData>(re_data)
                    .arrow()
                    .arrow()
                    .arrow(),
            )
        {
            JSObject::fast_property_at_put(
                indices.arrow().arrow().arrow() as *mut JSObject,
                groups_index,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return indices;
        }
        // Create a groups property which returns a dictionary of named captures to
        // their corresponding capture indices.
        let names = direct_handle_tagged::<Tagged<TrustedFixedArray>, TrustedFixedArray>(
            IrRegExpData::capture_name_map(
                trusted_cast::<DirectHandle<RegExpData>, DirectHandle<IrRegExpData>, IrRegExpData, RegExpData>(re_data)
                    .arrow()
                    .arrow()
                    .arrow(),
            ),
            isolate,
        );
        let num_names = (*SafeHeapObjectSize::value_move(&mut TrustedFixedArrayBase::ulength(
            names.arrow().arrow().arrow() as *const TrustedFixedArrayBase,
        )) >> 1) as i32;
        let group_names = DirectHandle::<HeapObject>::from_direct_handle_name_dictionary(Factory::new_name_dictionary(
            Isolate::factory(isolate),
            num_names,
        ));
        let mut group_names_dict =
            cast::<DirectHandle<HeapObject>, DirectHandle<NameDictionary>, NameDictionary, HeapObject>(group_names);
        for i in 0..num_names {
            let base_offset = i.wrapping_mul(2);
            let name_offset = base_offset;
            let index_offset = base_offset.wrapping_add(1);
            let name = DirectHandle::<String>::with_object(
                cast::<TaggedObject, Tagged<String>, String, Object>(TaggedArrayBase::<
                    TrustedFixedArray,
                    Object,
                    TrustedFixedArrayBase,
                >::get(
                    names.arrow().arrow().arrow()
                        as *const TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase>,
                    name_offset as u32,
                )),
                isolate,
            );
            let smi_index = cast::<TaggedObject, TaggedSmi, Smi, Object>(TaggedArrayBase::<
                TrustedFixedArray,
                Object,
                TrustedFixedArrayBase,
            >::get(
                names.arrow().arrow().arrow()
                    as *const TaggedArrayBase<TrustedFixedArray, Object, TrustedFixedArrayBase>,
                index_offset as u32,
            ));
            let mut capture_indices = DirectHandle::<Object>::with_object_object(
                <TaggedArrayBase<FixedArray, Object>>::get(
                    indices_array.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    smi_index.value() as u32,
                ),
                isolate,
            );
            if !is_undefined_object(capture_indices.deref_object()) {
                capture_indices =
                    DirectHandle::<Object>::from_direct_handle_js_array(cast::<
                        DirectHandle<Object>,
                        DirectHandle<JSArray>,
                        JSArray,
                        Object,
                    >(capture_indices));
            }
            let group_entry = HashTable::<NameDictionary, NameDictionaryShape>::find_entry::<
                DirectHandle<Name>,
                { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK },
                BaseNameDictionaryShape,
                BaseNameDictionaryShape,
            >(
                group_names_dict.arrow().arrow().arrow() as *mut HashTable<NameDictionary, NameDictionaryShape>,
                isolate,
                DirectHandle::<Name>::from_direct_handle(name),
            );
            // Duplicate group entries are possible if the capture groups are in
            // different alternatives, i.e. only one of them can actually match.
            // Therefore when we find a duplicate entry, either the current entry is
            // undefined (didn't match anything) or the indices for the current capture
            // are undefined. In the latter case we don't do anything, in the former
            // case we update the entry.
            if group_entry.is_found() {
                if !is_undefined_object(capture_indices.deref_object()) {
                    Dictionary::<NameDictionary, NameDictionaryShape>::value_at_put::<
                        { NameDictionary::ENTRY_VALUE_INDEX },
                    >(
                        group_names_dict.arrow().arrow().arrow()
                            as *mut Dictionary<NameDictionary, NameDictionaryShape>,
                        group_entry,
                        capture_indices.deref_object(),
                        WriteBarrierMode::UPDATE_WRITE_BARRIER,
                    );
                }
            } else {
                group_names_dict = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add::<
                    BaseShape<DirectHandle<Name>>,
                    BaseDictionaryShape<DirectHandle<Name>>,
                    NameDictionaryShape,
                    { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                    { NameDictionary::ENTRY_DETAILS_INDEX },
                >(
                    isolate,
                    group_names_dict,
                    DirectHandle::<Name>::from_direct_handle(name),
                    capture_indices,
                    PropertyDetails::empty(PropertyCellType::NO_CELL),
                    std::ptr::null_mut::<InternalIndex>(),
                )
                .to_handle_checked();
            }
        }
        // Convert group_names to a JSObject and store at the groups property of the
        // result indices.
        let elements = DirectHandle::<FixedArrayBase>::from_handle_fixed_array(
            FactoryBase::<Factory>::empty_fixed_array(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
        );
        let null = DirectHandle::<Null>::from_handle(FactoryBase::<Factory>::null_value(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ));
        let js_group_names = Factory::new_slow_js_object_with_properties_and_elements(
            Isolate::factory(isolate),
            DirectHandle::<JSPrototype>::from_direct_handle_null(null),
            group_names,
            elements,
        );
        JSObject::fast_property_at_put(
            indices.arrow().arrow().arrow() as *mut JSObject,
            groups_index,
            TaggedObject::from_tagged_impl(js_group_names.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        indices
    }
}

impl JSRegExp {
    pub unsafe fn flags_from_string(
        isolate: *mut Isolate,
        flags: DirectHandle<String>,
    ) -> optional<Flags<JSRegExpFlag, u32>> {
        let length = String::length(flags.arrow().arrow().arrow()) as i32;
        // A longer flags string cannot be valid.
        if length > Self::FLAG_COUNT {
            return optional::new();
        }
        let mut value = Flags::<i32, i32, i32>::new();
        rt::object!(
            reader = FlatStringReader::construct(
                isolate,
                String::flatten_isolate_string_direct_handle(isolate, flags, AllocationType::Young)
            )
        );
        for i in 0..length {
            let mut flag = Self::flag_from_char(FlatStringReader::get(reader, i as u32) as i8);
            if !flag.base.base.base.base.base.has_value() {
                return optional::new();
            }
            if bitand_4::<Flag, i32>(value, *optional::<i32>::value_mut(&raw mut flag)).to_i32() != 0 {
                // Duplicate.
                return optional::new();
            }
            Flags::<i32, i32, i32>::bitor_assign(&raw mut value, *optional::<i32>::value_mut(&raw mut flag));
        }
        optional::from_v(Self::as_js_regexp_flags(value))
    }

    pub unsafe fn string_from_flags(isolate: *mut Isolate, flags: Flags<JSRegExpFlag, u32>) -> DirectHandle<String> {
        rt::local!(buffer, array<i8, 10>);
        DirectHandle::from_handle(FactoryBase::<Factory>::new_string_from_ascii_checked(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            Self::flags_to_string(flags, buffer),
            AllocationType::Young,
        ))
    }

    pub unsafe fn make(
        isolate: *mut Isolate,
        original_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        backtrack_limit: u32,
    ) -> MaybeDirectHandle<Self> {
        let constructor = DirectHandle::<JSFunction>::from_handle(Isolate::regexp_function(isolate));
        let regexp = DirectHandle::<Self>::from_handle(cast::<Handle<JSObject>, Handle<Self>, Self, JSObject>(
            Factory::new_js_object(
                Isolate::factory(isolate),
                constructor,
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ),
        ));
        // Clear the data field, as a GC can be triggered before the field is set
        // during compilation.
        Self::clear_data(regexp.arrow().arrow().arrow());
        Self::initialize_js_regexp_flag(isolate, regexp, original_source, flags, backtrack_limit)
    }

    pub unsafe fn initialize(
        isolate: *mut Isolate,
        regexp: DirectHandle<Self>,
        original_source: DirectHandle<String>,
        flags_string: DirectHandle<String>,
    ) -> MaybeDirectHandle<Self> {
        let mut flags = Self::flags_from_string(isolate, flags_string);
        if !flags.base.base.base.base.base.has_value()
            || !regexp::RegExp::verify_flags(Self::as_regexp_flags(*optional::<Flags<JSRegExpFlag, u32>>::value_mut(
                &raw mut flags,
            )))
        {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_syntax_error_with_args_direct_handle(
                        Isolate::factory(isolate),
                        MessageTemplate::InvalidRegExpFlags,
                        flags_string,
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        Self::initialize_js_regexp_flag(
            isolate,
            regexp,
            original_source,
            *optional::<Flags<JSRegExpFlag, u32>>::value_mut(&raw mut flags),
            Self::NO_BACKTRACK_LIMIT,
        )
    }

    pub unsafe fn initialize_js_regexp_flag(
        isolate: *mut Isolate,
        regexp: DirectHandle<Self>,
        mut original_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        backtrack_limit: u32,
    ) -> MaybeDirectHandle<Self> {
        let factory = Isolate::factory(isolate);
        // If source is the empty string we set it to "(?:)" instead as
        // suggested by ECMA-262, 5th, section 15.10.4.1.
        if String::length(original_source.arrow().arrow().arrow()) == 0 {
            original_source =
                DirectHandle::<String>::from_handle_internalized_string(FactoryBase::<Factory>::query_colon_string::<
                    Isolate,
                >(
                    factory as *mut FactoryBase<Factory>
                ));
        }
        original_source = String::flatten_isolate_string_direct_handle(isolate, original_source, AllocationType::Young);
        if regexp::RegExp::compile(isolate, regexp, original_source, Self::as_regexp_flags(flags), backtrack_limit)
            .is_empty()
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        Self::set_flags(
            regexp.arrow().arrow().arrow(),
            TaggedObject::from_tagged_impl(Smi::from_int(flags.to_u32() as i32).base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let map = HeapObject::map(regexp.arrow().arrow().arrow() as *const HeapObject);
        let constructor = Map::get_constructor(map.arrow());
        if is_js_function(constructor)
            && JSFunction::initial_map(
                cast::<TaggedObject, Tagged<JSFunction>, JSFunction, Object>(constructor).arrow(),
            )
            .base
            .base
            .eq(map.base.base)
        {
            // If we still have the original map, set in-object properties directly.
            JSObject::in_object_property_put_at_offset(
                regexp.arrow().arrow().arrow() as *mut JSObject,
                Self::LAST_INDEX_OFFSET,
                TaggedObject::from_tagged_impl(Smi::from_int(Self::INITIAL_LAST_INDEX_VALUE).base),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        } else {
            // Map has changed, so use generic, but slower, method.
            if Object::set_property_isolate(
                isolate,
                DirectHandle::<JSAny>::from_direct_handle_js_regexp(regexp),
                DirectHandle::<Name>::from_handle_internalized_string(FactoryBase::<Factory>::last_index_string::<
                    Isolate,
                >(
                    factory as *mut FactoryBase<Factory>
                )),
                DirectHandle::<Object>::from_direct_handle_smi(DirectHandle::<Smi>::with_object_smi(
                    Smi::from_int(Self::INITIAL_LAST_INDEX_VALUE),
                    isolate,
                )),
                StoreOrigin::MaybeKeyed,
                nothing_should_throw(),
            )
            .is_empty()
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
        MaybeDirectHandle::from_direct_handle(regexp)
    }
}

impl RegExpData {
    pub unsafe fn has_compiled_code(this: *const Self) -> bool {
        if !matches!(Self::type_tag(this), RegExpDataType::IRREGEXP) {
            return false;
        }
        let re_data = trusted_cast_ptr::<Self, Tagged<IrRegExpData>, Tagged<Self>, IrRegExpData>(this);
        IrRegExpData::has_latin1_code(re_data.arrow()) || IrRegExpData::has_uc16_code(re_data.arrow())
    }

    /// True iff the quick-check filters prove that no match can begin at
    /// |subject[index]|.  |subject| must be one-byte and flat.  Mirrored by
    /// regexp_exec_internal in builtins-regexp-gen.cc; keep the two in sync.
    pub unsafe fn quick_check_rejects(this: *const Self, subject: ConstVector<u8>, index: i32) -> bool {
        if (Self::internal_flags(this) & Self::HAS_QUICK_CHECK) == 0 {
            return false;
        }
        let remaining = subject.length().wrapping_sub(index);
        // The mask compares four characters at once, so it needs four to be left.
        // Near the end of the subject we skip it and fall through to the bitset,
        // which only ever looks at one.
        if Self::quick_check_mask(this) != 0 && remaining >= size_of::<u32>() as i32 {
            let chars = read_unaligned_value::<u32>(subject.begin().offset(index as isize) as usize);
            if (chars & Self::quick_check_mask(this)) != Self::quick_check_value(this) {
                return true;
            }
        }
        // A set bit means "no match can start with this character", so an all-zero
        // bitset rejects nothing and costs us only the test.  There is nothing to
        // look at only once the position is past the last character.
        if remaining == 0 {
            return false;
        }
        let pair { first: word, second: bit } = Self::quick_check_bitset_bit(*subject.index(index as usize));
        (*(&raw const (*this).quick_check_reject_bitset as *const u32).offset(word as isize) & bit) != 0
    }
}

impl IrRegExpData {
    /// Only irregexps are subject to tier-up.
    pub unsafe fn can_tier_up(this: *mut Self) -> bool {
        V8_FLAGS.regexp_tier_up.to_bool()
            && matches!(RegExpData::type_tag(this as *const RegExpData), RegExpDataType::IRREGEXP)
    }

    /// An irregexp is considered to be marked for tier up if the tier-up ticks
    /// value reaches zero.
    pub unsafe fn marked_for_tier_up(this: *mut Self) -> bool {
        if !Self::can_tier_up(this) {
            return false;
        }
        Self::ticks_until_tier_up(this) == 0
    }

    pub unsafe fn reset_last_tier_up_tick(this: *mut Self) {
        let tier_up_ticks = Self::ticks_until_tier_up(this);
        Self::set_ticks_until_tier_up(this, tier_up_ticks.wrapping_add(1));
    }

    pub unsafe fn tier_up_tick(this: *mut Self) {
        let tier_up_ticks = Self::ticks_until_tier_up(this);
        if tier_up_ticks == 0 {
            return;
        }
        Self::set_ticks_until_tier_up(this, tier_up_ticks.wrapping_sub(1));
    }

    pub unsafe fn mark_tier_up_for_next_exec(this: *mut Self) { Self::set_ticks_until_tier_up(this, 0); }

    pub unsafe fn should_produce_bytecode(this: *mut Self) -> bool {
        V8_FLAGS.regexp_interpret_all.to_bool()
            || (V8_FLAGS.regexp_tier_up.to_bool() && !Self::marked_for_tier_up(this))
    }

    pub unsafe fn discard_compiled_code_for_serialization(this: *mut Self) {
        Self::clear_latin1_code(this);
        Self::clear_uc16_code(this);
        Self::clear_latin1_bytecode(this);
        Self::clear_uc16_bytecode(this);
    }

    /// Sets the bytecode as well as initializing trampoline slots to the
    /// RegExpExperimentalTrampoline.
    pub unsafe fn set_bytecode_for_experimental(
        this: *mut Self,
        isolate: *mut Isolate,
        bytecode: Tagged<TrustedByteArray>,
    ) {
        Self::set_latin1_bytecode(this, bytecode, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Self::set_uc16_bytecode(this, bytecode, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let trampoline =
            Builtins::code_handle(Isolate::builtins(isolate), builtin::RegExpExperimentalTrampoline).deref();
        Self::set_latin1_code(this, trampoline, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        Self::set_uc16_code(this, trampoline, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
}
