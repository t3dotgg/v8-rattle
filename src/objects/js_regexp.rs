// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-regexp-inl.h, src/objects/js-regexp.cc, src/objects/js-regexp.h

use crate::builtin_definitions::builtin;
use crate::include::v8_maybe::nothing;
use crate::include::v8_regexp::RegExp;
use crate::lib::array::array;
use crate::lib::optional::{optional_2, optional_3};
use crate::lib::utility::pair;
use crate::src::base::flags;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_1, BitField};
use crate::src::base::flags::{Flags, bitand_4};
use crate::src::base::memory::read_unaligned_value;
use crate::src::base::vector::Vector;
use crate::src::common::globals::{AllocationHint, AllocationType, NewJSObjectType, ShouldThrow, StoreOrigin, TAGGED_SIZE};
use crate::src::common::message_template::MessageTemplate;
use crate::src::common::ptr_compr::TrustedSpaceCompressionScheme;
use crate::src::execution::isolate::{Isolate, return_on_exception, throw_new_error};
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, NULL_MAYBE_HANDLE};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::{cast, trusted_cast, trusted_cast_ptr};
use crate::src::objects::code::Code;
use crate::src::objects::dictionary::{
    BaseDictionaryShape, BaseNameDictionary, BaseNameDictionaryShape, NameDictionary, NameDictionaryShape,
};
use crate::src::objects::elements_kind::ElementsKind;
use crate::src::objects::field_index::FieldIndex;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TrustedFixedArray};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::fixed_primitive_array::TrustedByteArray;
use crate::src::objects::hash_table::{BaseShape, HashTable, MAX_CAPACITY};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject, is_js_function};
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::js_array::JSArray;
use crate::src::objects::js_function::{JSFunction, JSFunctionWithPrototype};
use crate::src::objects::js_objects::JSObject;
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
use crate::src::regexp::regexp;
use crate::src::regexp::regexp_flags::{flag, try_flag_from_char};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::sandbox::trusted_pointer::{CodePointerMember, TrustedPointerMember};
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::dictionary::Dictionary};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExp {
    pub base: JSObject,
    pub data: TrustedPointerMember<RegExpData>,
    pub flags: TaggedMember<Object>,
}

rt::derives!(JSRegExp, base: JSObject);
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
        Flags::with_mask(f.to_mask_type() as u32)
    }

    #[inline]
    pub unsafe fn as_regexp_flags(f: Flags<JSRegExpFlag, u32>) -> Flags<i32, i32, i32> {
        Flags::with_mask(f.to_mask_type() as i32)
    }

    #[inline]
    pub unsafe fn flag_from_char(c: i8) -> optional_2<i32> {
        let f = try_flag_from_char(c);
        if !f.has_value() {
            return f;
        }
        if *f.value_mut() == flag::LINEAR && !V8_FLAGS.enable_experimental_regexp_engine.to_value() {
            return optional_2::new();
        }
        f
    }

    /// Each capture (including the match itself) needs two registers.
    #[inline]
    pub unsafe fn registers_for_capture_count(count: i32) -> i32 { count.wrapping_add(1).wrapping_mul(2) }

    #[inline]
    // DCHECK_EQ(register_count % 2, 0);
    // DCHECK_GE(register_count, 2);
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
    flags::bitor(<Flags<JSRegExpFlag, u32>>::from_flag_js_regexp_flag(lhs), rhs)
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
    pub capture_count: TaggedMember<Smi>,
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

rt::derives!(RegExpData, base: ExposedTrustedObject);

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
        pair::with_u1(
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

rt::derives!(RegExpDataWrapper, base: Struct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AtomRegExpData {
    pub base: RegExpData,
    pub pattern: TaggedMember<String>,
    pub ticks_until_tier_up: TaggedMember<Smi>,
    pub irregexp_data: TaggedMember<IrRegExpData, TrustedSpaceCompressionScheme>,
}

rt::derives!(AtomRegExpData, base: RegExpData);

impl AtomRegExpData {
    /// Longer patterns take too long to compile, and skip far in the runtime.
    pub const MAX_LENGTH_FOR_TIER_UP: u32 = 100;

    pub const SUBJECT_LENGTH_PER_TIER_UP_TICK: i32 = 32;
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
    pub ticks_until_tier_up: TaggedMember<Smi>,
    pub backtrack_limit: TaggedMember<Smi>,
    pub bit_field: SmiBitFieldMember<IrRegExpDataBits>,
}

rt::derives!(IrRegExpData, base: RegExpData);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IrRegExpDataBits {
    pub base: BitFieldGroup<IrRegExpDataBits, u32>,
}

rt::derives!(IrRegExpDataBits, base: BitFieldGroup<IrRegExpDataBits, u32>);

impl IrRegExpDataBits {
    #[inline]
    pub unsafe fn with_can_be_zero_length(self, value: bool) -> Self {
        self.with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_0 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn with_is_linear_executable(self, value: bool) -> Self {
        self.with::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_1 }, 0, 0>(value)
    }

    #[inline]
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::new() } }
}

rt::forward!(IrRegExpDataBits as New<u32>: new(p1: u32) -> Self = Self::from_u32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExpResult {
    pub base: JSArray,
}

rt::derives!(JSRegExpResult, base: JSArray);

impl JSRegExpResult {
    // TODO(joshualitt): We would like to add printers and verifiers to
    // JSRegExpResult, and maybe JSRegExpResultIndices, but both have the same
    // instance type as JSArray.

    /// Slot indices of the in-object properties, relative to JSArray::HEADER_SIZE.
    pub const INDEX_SLOT_INDEX: i32 = 0;

    pub const INPUT_SLOT_INDEX: i32 = 1;

    pub const GROUPS_SLOT_INDEX: i32 = 2;

    pub const IN_OBJECT_PROPERTY_COUNT: i32 = 3;

    pub const INDEX_OFFSET: i32 = JSArray::HEADER_SIZE + Self::INDEX_SLOT_INDEX * TAGGED_SIZE;

    pub const INPUT_OFFSET: i32 = JSArray::HEADER_SIZE + Self::INPUT_SLOT_INDEX * TAGGED_SIZE;

    pub const GROUPS_OFFSET: i32 = JSArray::HEADER_SIZE + Self::GROUPS_SLOT_INDEX * TAGGED_SIZE;

    pub const SIZE: i32 = JSArray::HEADER_SIZE + Self::IN_OBJECT_PROPERTY_COUNT * TAGGED_SIZE;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSRegExpResultWithIndices {
    pub base: JSRegExpResult,
}

rt::derives!(JSRegExpResultWithIndices, base: JSRegExpResult);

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

rt::derives!(JSRegExpResultIndices, base: JSArray);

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

rt::derives!(JSRegExpConstructor, base: JSFunctionWithPrototype);

impl JSRegExp {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn last_index(&self) -> TaggedObject {
        <TaggedField<Object, 20>>::load::<_, 20>(TaggedHeapObject::from_heap_object(self.base.base.base.p()), 0)
    }

    #[inline]
    pub unsafe fn set_last_index(&self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedField<Object, 20>>::store_object::<20>(
            TaggedHeapObject::from_heap_object(self.base.base.base.p()),
            value,
        );
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot_object(
            self.base.base.base.p(),
            self.raw_maybe_weak_field(Self::LAST_INDEX_OFFSET),
            value,
            mode,
        );
    }

    /// Instance fields accessors.
    /// Returns the escaped source as specced by
    /// https://tc39.es/ecma262/#sec-escaperegexppattern.
    #[inline]
    pub unsafe fn source(&self, isolate: IsolateForSandbox) -> Tagged<String> { self.data(isolate).escaped_source() }

    #[inline]
    pub unsafe fn flags(&self) -> Flags<JSRegExpFlag, u32> {
        let smi = cast::<Smi, Object, _, TaggedSmi>(self.flags.load_object());
        Flags::with_mask(smi.value() as u32)
    }

    #[inline]
    pub unsafe fn set_flags(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.flags.store_object(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn data(&self, isolate: IsolateForSandbox) -> Tagged<RegExpData> { self.data.load::<16>(isolate) }

    #[inline]
    pub unsafe fn set_data(&self, value: Tagged<RegExpData>, mode: WriteBarrierMode) {
        self.data.store_2::<16>(self.base.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn has_data(&self) -> bool { !self.data.is_empty() }

    #[inline]
    pub unsafe fn clear_data(&self) { self.data.clear(self.base.base.base.p()); }

    #[inline]
    pub unsafe fn flags_to_string(flags: Flags<JSRegExpFlag, u32>, out_buffer: Ptr<array<i8, 10>>) -> Ptr<i8> {
        let mut cursor: i32 = 0;
        let buffer = out_buffer;
        if bitand_4(flags, JSRegExpFlag::HasIndices).to_mask_type() != 0 {
            *buffer
                .index_mut({
                    let v_2 = cursor;
                    cursor = v_2.wrapping_add(1);
                    v_2
                } as usize)
                .m() = b'd' as i8;
        }
        if bitand_4(flags, JSRegExpFlag::Global).to_mask_type() != 0 {
            *buffer
                .index_mut({
                    let v_2 = cursor;
                    cursor = v_2.wrapping_add(1);
                    v_2
                } as usize)
                .m() = b'g' as i8;
        }
        if bitand_4(flags, JSRegExpFlag::IgnoreCase).to_mask_type() != 0 {
            *buffer
                .index_mut({
                    let v_2 = cursor;
                    cursor = v_2.wrapping_add(1);
                    v_2
                } as usize)
                .m() = b'i' as i8;
        }
        if bitand_4(flags, JSRegExpFlag::Linear).to_mask_type() != 0 {
            *buffer
                .index_mut({
                    let v_2 = cursor;
                    cursor = v_2.wrapping_add(1);
                    v_2
                } as usize)
                .m() = b'l' as i8;
        }
        if bitand_4(flags, JSRegExpFlag::Multiline).to_mask_type() != 0 {
            *buffer
                .index_mut({
                    let v_2 = cursor;
                    cursor = v_2.wrapping_add(1);
                    v_2
                } as usize)
                .m() = b'm' as i8;
        }
        if bitand_4(flags, JSRegExpFlag::DotAll).to_mask_type() != 0 {
            *buffer
                .index_mut({
                    let v_2 = cursor;
                    cursor = v_2.wrapping_add(1);
                    v_2
                } as usize)
                .m() = b's' as i8;
        }
        if bitand_4(flags, JSRegExpFlag::Unicode).to_mask_type() != 0 {
            *buffer
                .index_mut({
                    let v_2 = cursor;
                    cursor = v_2.wrapping_add(1);
                    v_2
                } as usize)
                .m() = b'u' as i8;
        }
        if bitand_4(flags, JSRegExpFlag::UnicodeSets).to_mask_type() != 0 {
            *buffer
                .index_mut({
                    let v_2 = cursor;
                    cursor = v_2.wrapping_add(1);
                    v_2
                } as usize)
                .m() = b'v' as i8;
        }
        if bitand_4(flags, JSRegExpFlag::Sticky).to_mask_type() != 0 {
            *buffer
                .index_mut({
                    let v_2 = cursor;
                    cursor = v_2.wrapping_add(1);
                    v_2
                } as usize)
                .m() = b'y' as i8;
        }
        *buffer
            .index_mut({
                let v_2 = cursor;
                cursor = v_2.wrapping_add(1);
                v_2
            } as usize)
            .m() = 0;
        buffer.data_mut()
    }
}

impl RegExpData {
    #[inline]
    pub unsafe fn type_tag(&self) -> RegExpDataType { RegExpDataType::from_raw(self.type_tag.load_smi().value() as u8) }

    #[inline]
    pub unsafe fn set_type_tag(&self, type_: RegExpDataType) {
        self.type_tag.store_smi(
            self.p().cast(),
            Smi::from_enum_regexp_data_type(type_),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn original_source(&self) -> Tagged<String> { self.original_source.load() }

    #[inline]
    pub unsafe fn set_original_source(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        // DCHECK(value->is_flat());
        self.original_source.store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn escaped_source(&self) -> Tagged<String> { self.escaped_source.load() }

    #[inline]
    pub unsafe fn set_escaped_source(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        // DCHECK(value->is_flat());
        self.escaped_source.store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn flags(&self) -> Flags<JSRegExpFlag, u32> { Flags::with_mask(self.flags.load_smi().value() as u32) }

    #[inline]
    pub unsafe fn set_flags(&self, flags: Flags<JSRegExpFlag, u32>) {
        self.flags.store_smi(
            self.p().cast(),
            Smi::from_int(flags.to_mask_type() as i32),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn wrapper(&self) -> Tagged<RegExpDataWrapper> { self.wrapper.load() }

    #[inline]
    pub unsafe fn set_wrapper(&self, value: Tagged<RegExpDataWrapper>, mode: WriteBarrierMode) {
        self.wrapper.store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn quick_check_mask(&self) -> u32 { self.quick_check_mask }

    #[inline]
    pub unsafe fn set_quick_check_mask(&self, value: u32) { self.m().quick_check_mask = value; }

    #[inline]
    pub unsafe fn quick_check_value(&self) -> u32 { self.quick_check_value }

    #[inline]
    pub unsafe fn set_quick_check_value(&self, value: u32) { self.m().quick_check_value = value; }

    #[inline]
    pub unsafe fn set_quick_check_reject_bitset_word(&self, index: i32, value: u32) {
        rt::dcheck!((index as u32) < Self::QUICK_CHECK_BITSET_WORDS as u32);
        *self.quick_check_reject_bitset.p().cast::<u32>().offset(index as isize).m() = value;
    }

    #[inline]
    pub unsafe fn internal_flags(&self) -> u32 { self.internal_flags }

    #[inline]
    pub unsafe fn set_internal_flags(&self, value: u32) { self.m().internal_flags = value; }

    #[inline]
    pub unsafe fn clear_quick_check(&self) {
        self.m().quick_check_mask = 0;
        self.m().quick_check_value = 0;
        for i in 0..Self::QUICK_CHECK_BITSET_WORDS {
            *self.quick_check_reject_bitset.p().cast::<u32>().offset(i as isize).m() = 0;
        }
        // HAS_QUICK_CHECK is the only internal flag, so this clears the quick check
        // too.  The padding just tags along, since it sits in the same tail and is
        // otherwise never written.
        self.m().internal_flags = 0;
    }

    /// Number of captures (without the match itself).
    #[inline]
    pub unsafe fn capture_count(&self) -> i32 { self.capture_count.load_smi().value() }

    #[inline]
    pub unsafe fn set_capture_count(&self, value: i32) {
        self.capture_count.store_smi(self.p().cast(), Smi::from_int(value), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
}

impl RegExpDataWrapper {
    #[inline]
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>) {
        Struct::construct(self, witness.roots().regexp_data_wrapper_map());
        self.m().data = TrustedPointerMember::<RegExpData>::new();
    }

    #[inline]
    pub unsafe fn data(&self, isolate: IsolateForSandbox) -> Tagged<RegExpData> { self.data.load::<16>(isolate) }

    #[inline]
    pub unsafe fn set_data(&self, value: Tagged<RegExpData>, mode: WriteBarrierMode) {
        self.data.store_2::<16>(self.base.base.p(), value, mode);
    }
}

impl AtomRegExpData {
    #[inline]
    pub unsafe fn pattern(&self) -> Tagged<String> { self.pattern.load() }

    #[inline]
    pub unsafe fn set_pattern(&self, value: Tagged<String>, mode: WriteBarrierMode) {
        self.pattern.store(self.p().cast(), value, mode);
    }

    /// The same pattern with code, once it is used often. This is still an atom
    /// then: whoever has no use for code can go on with the pattern.
    #[inline]
    pub unsafe fn irregexp_data(&self) -> Tagged<IrRegExpData> { self.irregexp_data.load() }

    /// The same pattern with code, once it is used often. This is still an atom
    /// then: whoever has no use for code can go on with the pattern.
    #[inline]
    pub unsafe fn set_irregexp_data(&self, value: Tagged<IrRegExpData>, mode: WriteBarrierMode) {
        self.irregexp_data.store(self.p().cast(), value, mode);
    }

    /// The same pattern with code, once it is used often. This is still an atom
    /// then: whoever has no use for code can go on with the pattern.
    #[inline]
    pub unsafe fn has_irregexp_data(&self) -> bool { !self.irregexp_data.load().base.is_null() }

    /// The same pattern with code, once it is used often. This is still an atom
    /// then: whoever has no use for code can go on with the pattern.
    #[inline]
    pub unsafe fn clear_irregexp_data(&self) {
        self.irregexp_data.store(self.p().cast(), <Tagged<IrRegExpData>>::new(), WriteBarrierMode::SKIP_WRITE_BARRIER);
    }

    /// Is JSRegExp::UNINITIALIZED_VALUE for patterns that aren't compiled.
    #[inline]
    pub unsafe fn ticks_until_tier_up(&self) -> i32 { self.ticks_until_tier_up.load_smi().value() }

    #[inline]
    pub unsafe fn set_ticks_until_tier_up(&self, value: i32) {
        self.ticks_until_tier_up.store_smi(
            self.p().cast(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn marked_for_tier_up(&self) -> bool { self.ticks_until_tier_up() == 0 }
}

impl IrRegExpData {
    #[inline]
    pub unsafe fn latin1_code(&self, isolate: IsolateForSandbox) -> Tagged<Code> {
        self.latin1_code.load::<13>(isolate)
    }

    #[inline]
    pub unsafe fn set_latin1_code(&self, value: Tagged<Code>, mode: WriteBarrierMode) {
        self.latin1_code.store_2::<13>(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn has_latin1_code(&self) -> bool { !self.latin1_code.is_empty() }

    #[inline]
    pub unsafe fn clear_latin1_code(&self) { self.latin1_code.clear(self.p().cast()); }

    #[inline]
    pub unsafe fn uc16_code(&self, isolate: IsolateForSandbox) -> Tagged<Code> { self.uc16_code.load::<13>(isolate) }

    #[inline]
    pub unsafe fn set_uc16_code(&self, value: Tagged<Code>, mode: WriteBarrierMode) {
        self.uc16_code.store_2::<13>(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn has_uc16_code(&self) -> bool { !self.uc16_code.is_empty() }

    #[inline]
    pub unsafe fn clear_uc16_code(&self) { self.uc16_code.clear(self.p().cast()); }

    #[inline]
    pub unsafe fn has_code(&self, is_one_byte: bool) -> bool {
        if is_one_byte { self.has_latin1_code() } else { self.has_uc16_code() }
    }

    #[inline]
    pub unsafe fn set_code(&self, is_one_byte: bool, code: Tagged<Code>) {
        if is_one_byte {
            self.set_latin1_code(code, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else {
            self.set_uc16_code(code, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
    }

    #[inline]
    pub unsafe fn code(&self, isolate: IsolateForSandbox, is_one_byte: bool) -> Tagged<Code> {
        if is_one_byte { self.latin1_code(isolate) } else { self.uc16_code(isolate) }
    }

    #[inline]
    pub unsafe fn latin1_bytecode(&self) -> Tagged<TrustedByteArray> { self.latin1_bytecode.load() }

    #[inline]
    pub unsafe fn set_latin1_bytecode(&self, value: Tagged<TrustedByteArray>, mode: WriteBarrierMode) {
        self.latin1_bytecode.store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn has_latin1_bytecode(&self) -> bool { !self.latin1_bytecode.load().base.is_null() }

    #[inline]
    pub unsafe fn clear_latin1_bytecode(&self) {
        self.latin1_bytecode.store(
            self.p().cast(),
            <Tagged<TrustedByteArray>>::new(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn uc16_bytecode(&self) -> Tagged<TrustedByteArray> { self.uc16_bytecode.load() }

    #[inline]
    pub unsafe fn set_uc16_bytecode(&self, value: Tagged<TrustedByteArray>, mode: WriteBarrierMode) {
        self.uc16_bytecode.store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn has_uc16_bytecode(&self) -> bool { !self.uc16_bytecode.load().base.is_null() }

    #[inline]
    pub unsafe fn clear_uc16_bytecode(&self) {
        self.uc16_bytecode.store(
            self.p().cast(),
            <Tagged<TrustedByteArray>>::new(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn capture_name_map(&self) -> Tagged<TrustedFixedArray> { self.capture_name_map.load() }

    #[inline]
    pub unsafe fn set_capture_name_map_tagged(&self, value: Tagged<TrustedFixedArray>, mode: WriteBarrierMode) {
        self.capture_name_map.store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn set_capture_name_map(&self, value: DirectHandle<TrustedFixedArray>) {
        if value.is_null() {
            self.clear_capture_name_map();
        } else {
            self.set_capture_name_map_tagged(value.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
    }

    #[inline]
    pub unsafe fn has_capture_name_map(&self) -> bool { !self.capture_name_map.load().base.is_null() }

    #[inline]
    pub unsafe fn clear_capture_name_map(&self) {
        self.capture_name_map.store(
            self.p().cast(),
            <Tagged<TrustedFixedArray>>::new(),
            WriteBarrierMode::SKIP_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn has_bytecode(&self, is_one_byte: bool) -> bool {
        if is_one_byte { self.has_latin1_bytecode() } else { self.has_uc16_bytecode() }
    }

    #[inline]
    pub unsafe fn clear_bytecode(&self, is_one_byte: bool) {
        if is_one_byte {
            self.clear_latin1_bytecode();
        } else {
            self.clear_uc16_bytecode();
        }
    }

    #[inline]
    pub unsafe fn set_bytecode(&self, is_one_byte: bool, bytecode: Tagged<TrustedByteArray>) {
        if is_one_byte {
            self.set_latin1_bytecode(bytecode, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else {
            self.set_uc16_bytecode(bytecode, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
    }

    #[inline]
    pub unsafe fn bytecode(&self, is_one_byte: bool) -> Tagged<TrustedByteArray> {
        if is_one_byte { self.latin1_bytecode() } else { self.uc16_bytecode() }
    }

    #[inline]
    pub unsafe fn max_register_count(&self) -> i32 { self.max_register_count.load_smi().value() }

    #[inline]
    pub unsafe fn set_max_register_count(&self, value: i32) {
        self.max_register_count.store_smi(
            self.p().cast(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn ticks_until_tier_up(&self) -> i32 { self.ticks_until_tier_up.load_smi().value() }

    #[inline]
    pub unsafe fn set_ticks_until_tier_up(&self, value: i32) {
        self.ticks_until_tier_up.store_smi(
            self.p().cast(),
            Smi::from_int(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn backtrack_limit(&self) -> i32 { self.backtrack_limit.load_smi().value() }

    #[inline]
    pub unsafe fn set_backtrack_limit(&self, value: i32) {
        self.backtrack_limit.store_smi(self.p().cast(), Smi::from_int(value), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    #[inline]
    pub unsafe fn bit_field(&self) -> IrRegExpDataBits { self.bit_field.load() }

    #[inline]
    pub unsafe fn set_bit_field(&self, value: IrRegExpDataBits) { self.bit_field.store(value); }

    #[inline]
    pub unsafe fn can_be_zero_length(&self) -> bool {
        self.bit_field().get::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, 0>()
    }

    #[inline]
    pub unsafe fn set_can_be_zero_length(&self, value: bool) {
        self.set_bit_field(
            self.bit_field()
                .with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_0 }, 0, 0>(value),
        );
    }

    #[inline]
    pub unsafe fn is_linear_executable(&self) -> bool {
        self.bit_field().get::<bool, 1, 1, { <BitField<bool, 1, 1>>::MASK_BOOL }, 0, 0>()
    }
}

impl JSRegExpResultIndices {
    pub unsafe fn build_indices(
        isolate: Ptr<Isolate>,
        match_info: DirectHandle<RegExpMatchInfo>,
        re_data: DirectHandle<RegExpData>,
    ) -> DirectHandle<Self> {
        let indices = <DirectHandle<Self>>::from_handle(cast::<Self, JSObject, _, Handle_2<Self>>(
            isolate.factory().new_js_object_from_map(
                DirectHandle::from_handle(isolate.regexp_result_indices_map()),
                AllocationType::Young,
                MaybeDirectHandle::from_null_maybe_handle_type(NULL_MAYBE_HANDLE),
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ),
        ));
        // Initialize indices length to avoid having a partially initialized object
        // should GC be triggered by creating a new_fixed_array.
        indices.set_length(Smi::zero());
        // Build indices array from RegExpMatchInfo.
        let num_indices = match_info.number_of_capture_registers();
        let num_results = num_indices >> 1;
        let indices_array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
            num_results as u32,
            AllocationType::Young,
            AllocationHint::new(),
        ));
        JSArray::set_content(
            isolate,
            <DirectHandle<JSArray>>::from_direct_handle_js_regexp_result_indices(indices),
            DirectHandle::from_direct_handle_fixed_array(indices_array),
        );
        for i in 0..num_results {
            let start_offset = match_info.capture(RegExpMatchInfo::capture_start_index(i));
            let end_offset = match_info.capture(RegExpMatchInfo::capture_end_index(i));
            // Any unmatched captures are set to undefined, otherwise we set them to a
            // subarray of the indices.
            if start_offset == -1 {
                indices_array.set_value(
                    i as u32,
                    TaggedObject::from_tagged_impl(
                        ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base,
                    ),
                    DEFAULT_MODE,
                );
            } else {
                let indices_sub_array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().new_fixed_array(
                    2,
                    AllocationType::Young,
                    AllocationHint::new(),
                ));
                indices_sub_array.set(0, Smi::from_int(start_offset));
                indices_sub_array.set(1, Smi::from_int(end_offset));
                let indices_sub_jsarray =
                    <DirectHandle<JSArray>>::from_handle(isolate.factory().new_js_array_with_elements_u32(
                        DirectHandle::from_direct_handle_fixed_array(indices_sub_array),
                        ElementsKind::PACKED_SMI_ELEMENTS,
                        2,
                        AllocationType::Young,
                    ));
                indices_array.set_value(
                    i as u32,
                    TaggedObject::from_tagged_impl(indices_sub_jsarray.deref().base.base),
                    DEFAULT_MODE,
                );
            }
        }
        // If there are no capture groups, set the groups property to undefined.
        let groups_index =
            FieldIndex::for_descriptor(indices.map(), InternalIndex::new(Self::GROUPS_DESCRIPTOR_INDEX as usize));
        if !matches!(re_data.type_tag(), RegExpDataType::IRREGEXP)
            || !trusted_cast::<IrRegExpData, RegExpData, _, DirectHandle<IrRegExpData>>(re_data).has_capture_name_map()
        {
            indices.fast_property_at_put(
                groups_index,
                TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).undefined_value().base.base.base),
                WriteBarrierMode::UPDATE_WRITE_BARRIER,
            );
            return indices;
        }
        // Create a groups property which returns a dictionary of named captures to
        // their corresponding capture indices.
        let names = direct_handle_tagged::<TrustedFixedArray, _, Handle_2<TrustedFixedArray>>(
            trusted_cast::<IrRegExpData, RegExpData, _, DirectHandle<IrRegExpData>>(re_data).capture_name_map(),
            isolate,
        );
        let num_names = (*Ptr::to(&mut names.ulength()).value_move() >> 1) as i32;
        let group_names = <DirectHandle<HeapObject>>::from_direct_handle_name_dictionary(
            isolate.factory().new_name_dictionary(num_names),
        );
        let mut group_names_dict = cast::<NameDictionary, HeapObject, _, DirectHandle<NameDictionary>>(group_names);
        for i in 0..num_names {
            let base_offset = i.wrapping_mul(2);
            let name_offset = base_offset;
            let index_offset = base_offset.wrapping_add(1);
            let name = <DirectHandle<String>>::with_object(
                cast::<String, Object, _, Tagged<String>>(names.get(name_offset as u32)),
                isolate,
            );
            let smi_index = cast::<Smi, Object, _, TaggedSmi>(names.get(index_offset as u32));
            let mut capture_indices = DirectHandle::<Object, Handle<Object>>::with_object_object(
                indices_array.get(smi_index.value() as u32),
                isolate,
            );
            if !is_undefined_object(capture_indices.deref_object()) {
                capture_indices =
                    DirectHandle::<Object, Handle<Object>>::from_direct_handle_js_array(cast::<JSArray, Object, _, _>(
                        capture_indices,
                    ));
            }
            let group_entry = group_names_dict.find_entry::<Isolate, DirectHandle<Name>, { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionaryShape::MATCH_NEEDS_HOLE_CHECK }, BaseNameDictionaryShape, BaseNameDictionaryShape>(isolate, <DirectHandle<Name>>::from_direct_handle(name));
            // Duplicate group entries are possible if the capture groups are in
            // different alternatives, i.e. only one of them can actually match.
            // Therefore when we find a duplicate entry, either the current entry is
            // undefined (didn't match anything) or the indices for the current capture
            // are undefined. In the latter case we don't do anything, in the former
            // case we update the entry.
            if group_entry.is_found() {
                if !is_undefined_object(capture_indices.deref_object()) {
                    rt::dcheck!(is_undefined_object(Dictionary::<NameDictionary, NameDictionaryShape>::value_at(
                        &group_names_dict,
                        group_entry
                    )));
                    group_names_dict.value_at_put::<{ HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX }, { NameDictionary::ENTRY_VALUE_INDEX }>(group_entry, capture_indices.deref_object(), WriteBarrierMode::UPDATE_WRITE_BARRIER);
                }
            } else {
                group_names_dict = BaseNameDictionary::<NameDictionary, NameDictionaryShape>::add::<
                    { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                    BaseShape<DirectHandle<Name>>,
                    BaseDictionaryShape<DirectHandle<Name>>,
                    NameDictionaryShape,
                    { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                    { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
                    { NameDictionary::ENTRY_DETAILS_INDEX },
                    { MAX_CAPACITY },
                >(
                    isolate,
                    group_names_dict,
                    DirectHandle::from_direct_handle(name),
                    capture_indices,
                    PropertyDetails::empty(PropertyCellType::NO_CELL),
                    Ptr::null(),
                )
                .to_handle_checked();
                if name.is_interesting::<Isolate>(isolate) {
                    group_names_dict.set_may_have_interesting_properties(true);
                }
            }
        }
        // Convert group_names to a JSObject and store at the groups property of the
        // result indices.
        let elements = <DirectHandle<FixedArrayBase>>::from_handle_fixed_array(isolate.factory().empty_fixed_array());
        let null = <DirectHandle<Null>>::from_handle(isolate.factory().null_value());
        let js_group_names = isolate.factory().new_slow_js_object_with_properties_and_elements(
            DirectHandle::from_direct_handle_null(null),
            group_names,
            elements,
        );
        indices.fast_property_at_put(
            groups_index,
            TaggedObject::from_tagged_impl(js_group_names.deref().base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        indices
    }
}

impl JSRegExp {
    pub unsafe fn flags_from_string(
        isolate: Ptr<Isolate>,
        flags: DirectHandle<String>,
    ) -> optional_3<Flags<JSRegExpFlag, u32>> {
        let length = flags.length() as i32;
        // A longer flags string cannot be valid.
        if length > Self::FLAG_COUNT {
            return optional_3::new();
        }
        let value = Flags::<i32, i32, i32>::new();
        rt::object!(
            reader = FlatStringReader::construct(
                isolate,
                String::flatten_isolate_string_direct_handle(isolate, flags, AllocationType::Young)
            )
        );
        for i in 0..length {
            let flag = Self::flag_from_char(reader.get(i as u32) as i8);
            if !flag.has_value() {
                return optional_3::new();
            }
            if bitand_4(value, *flag.value_mut()).to_mask_type() != 0 {
                // Duplicate.
                return optional_3::new();
            }
            value.bitor_assign(*flag.value_mut());
        }
        optional_3::from_value(Self::as_js_regexp_flags(value))
    }

    pub unsafe fn string_from_flags(isolate: Ptr<Isolate>, flags: Flags<JSRegExpFlag, u32>) -> DirectHandle<String> {
        rt::local!(buffer, array<i8, 10>);
        DirectHandle::from_handle(
            isolate
                .factory()
                .new_string_from_ascii_checked(Self::flags_to_string(flags, buffer), AllocationType::Young),
        )
    }

    pub unsafe fn make(
        isolate: Ptr<Isolate>,
        original_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        backtrack_limit: u32,
    ) -> MaybeDirectHandle<Self> {
        let constructor = <DirectHandle<JSFunction>>::from_handle(isolate.regexp_function());
        let regexp = <DirectHandle<Self>>::from_handle(cast::<Self, JSObject, _, Handle_2<Self>>(
            isolate.factory().new_js_object(
                constructor,
                AllocationType::Young,
                NewJSObjectType::MaybeEmbedderFieldsAndNoApiWrapper,
            ),
        ));
        // Clear the data field, as a GC can be triggered before the field is set
        // during compilation.
        regexp.clear_data();
        Self::initialize_js_regexp_flag(isolate, regexp, original_source, flags, backtrack_limit)
    }

    pub unsafe fn initialize(
        isolate: Ptr<Isolate>,
        regexp: DirectHandle<Self>,
        original_source: DirectHandle<String>,
        flags_string: DirectHandle<String>,
    ) -> MaybeDirectHandle<Self> {
        let flags = Self::flags_from_string(isolate, flags_string);
        if !flags.base.base.base.base.base.has_value()
            || !regexp::RegExp::verify_flags(Self::as_regexp_flags(*flags.value_mut()))
        {
            throw_new_error!(
                isolate,
                new_syntax_error_with_args_direct_handle(MessageTemplate::InvalidRegExpFlags, flags_string)
            );
        }
        Self::initialize_js_regexp_flag(isolate, regexp, original_source, *flags.value_mut(), Self::NO_BACKTRACK_LIMIT)
    }

    pub unsafe fn initialize_js_regexp_flag(
        isolate: Ptr<Isolate>,
        regexp: DirectHandle<Self>,
        mut original_source: DirectHandle<String>,
        flags: Flags<JSRegExpFlag, u32>,
        backtrack_limit: u32,
    ) -> MaybeDirectHandle<Self> {
        let factory = isolate.factory();
        // If source is the empty string we set it to "(?:)" instead as
        // suggested by ECMA-262, 5th, section 15.10.4.1.
        if original_source.length() == 0 {
            original_source = <DirectHandle<String>>::from_handle_internalized_string(factory.query_colon_string());
        }
        original_source = String::flatten_isolate_string_direct_handle(isolate, original_source, AllocationType::Young);
        return_on_exception!(regexp::RegExp::compile(
            isolate,
            regexp,
            original_source,
            Self::as_regexp_flags(flags),
            backtrack_limit
        ));
        regexp.set_flags(
            TaggedObject::from_tagged_impl(Smi::from_int(flags.to_mask_type() as i32).base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        let map = regexp.map();
        let constructor = map.get_constructor();
        if is_js_function(constructor)
            && cast::<JSFunction, Object, _, Tagged<JSFunction>>(constructor).initial_map().base.base.eq(map.base.base)
        {
            // If we still have the original map, set in-object properties directly.
            regexp.in_object_property_put_at_offset(
                Self::LAST_INDEX_OFFSET,
                TaggedObject::from_tagged_impl(Smi::from_int(Self::INITIAL_LAST_INDEX_VALUE).base),
                WriteBarrierMode::SKIP_WRITE_BARRIER,
            );
        } else {
            // Map has changed, so use generic, but slower, method.
            return_on_exception!(Object::set_property_isolate(
                isolate,
                DirectHandle::from_direct_handle_js_regexp(regexp),
                DirectHandle::from_handle_internalized_string(factory.last_index_string()),
                DirectHandle::from_direct_handle_smi(DirectHandle::<Smi, Handle<Smi>>::with_object_smi(
                    Smi::from_int(Self::INITIAL_LAST_INDEX_VALUE),
                    isolate
                )),
                StoreOrigin::MaybeKeyed,
                nothing::<ShouldThrow>()
            ));
        }
        MaybeDirectHandle::from_direct_handle(regexp)
    }
}

impl RegExpData {
    pub unsafe fn has_compiled_code(&self) -> bool {
        if matches!(self.type_tag(), RegExpDataType::ATOM) {
            return trusted_cast_ptr::<AtomRegExpData, _, Tagged<AtomRegExpData>, Tagged<Self>>(self.p())
                .has_irregexp_data();
        }
        if !matches!(self.type_tag(), RegExpDataType::IRREGEXP) {
            return false;
        }
        let re_data = trusted_cast_ptr::<IrRegExpData, _, Tagged<IrRegExpData>, Tagged<Self>>(self.p());
        re_data.has_latin1_code() || re_data.has_uc16_code()
    }

    /// True iff the quick-check filters prove that no match can begin at
    /// |subject[index]|.  |subject| must be one-byte and flat.  Mirrored by
    /// regexp_exec_internal in builtins-regexp-gen.cc; keep the two in sync.
    pub unsafe fn quick_check_rejects(&self, subject: Vector<u8>, index: i32) -> bool {
        rt::dcheck!(0 <= index);
        // DCHECK_LE(index, subject.length());
        if (self.internal_flags() & Self::HAS_QUICK_CHECK) == 0 {
            return false;
        }
        let remaining = subject.length().wrapping_sub(index);
        // The mask compares four characters at once, so it needs four to be left.
        // Near the end of the subject we skip it and fall through to the bitset,
        // which only ever looks at one.
        if self.quick_check_mask() != 0 && remaining >= size_of::<u32>() as i32 {
            let chars = read_unaligned_value::<u32>(subject.begin().offset(index as isize).raw() as usize);
            if (chars & self.quick_check_mask()) != self.quick_check_value() {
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
        (*self.quick_check_reject_bitset.p().cast::<u32>().offset(word as isize) & bit) != 0
    }
}

impl IrRegExpData {
    /// Only irregexps are subject to tier-up.
    pub unsafe fn can_tier_up(&self) -> bool {
        V8_FLAGS.regexp_tier_up.to_value() && matches!(self.type_tag(), RegExpDataType::IRREGEXP)
    }

    /// An irregexp is considered to be marked for tier up if the tier-up ticks
    /// value reaches zero.
    pub unsafe fn marked_for_tier_up(&self) -> bool {
        if !self.can_tier_up() {
            return false;
        }
        self.ticks_until_tier_up() == 0
    }

    pub unsafe fn reset_last_tier_up_tick(&self) {
        // DCHECK(v8_flags.regexp_tier_up);
        let tier_up_ticks = self.ticks_until_tier_up();
        self.set_ticks_until_tier_up(tier_up_ticks.wrapping_add(1));
    }

    pub unsafe fn tier_up_tick(&self) {
        let tier_up_ticks = self.ticks_until_tier_up();
        if tier_up_ticks == 0 {
            return;
        }
        self.set_ticks_until_tier_up(tier_up_ticks.wrapping_sub(1));
    }

    pub unsafe fn mark_tier_up_for_next_exec(&self) {
        // DCHECK(v8_flags.regexp_tier_up);
        self.set_ticks_until_tier_up(0);
    }

    pub unsafe fn should_produce_bytecode(&self) -> bool {
        V8_FLAGS.regexp_interpret_all.to_value() || (V8_FLAGS.regexp_tier_up.to_value() && !self.marked_for_tier_up())
    }
}

impl RegExpData {
    pub unsafe fn discard_compiled_code_for_serialization(&self) {
        rt::dcheck!(self.has_compiled_code());
        if matches!(self.type_tag(), RegExpDataType::ATOM) {
            let re_data = trusted_cast_ptr::<AtomRegExpData, _, Tagged<AtomRegExpData>, Tagged<Self>>(self.p());
            re_data.clear_irregexp_data();
            re_data.set_ticks_until_tier_up(V8_FLAGS.regexp_tier_up_atoms_ticks.to_value());
            return;
        }
        let re_data = trusted_cast_ptr::<IrRegExpData, _, Tagged<IrRegExpData>, Tagged<Self>>(self.p());
        re_data.clear_latin1_code();
        re_data.clear_uc16_code();
        re_data.clear_latin1_bytecode();
        re_data.clear_uc16_bytecode();
    }
}

impl IrRegExpData {
    /// Sets the bytecode as well as initializing trampoline slots to the
    /// RegExpExperimentalTrampoline.
    pub unsafe fn set_bytecode_for_experimental(&self, isolate: Ptr<Isolate>, bytecode: Tagged<TrustedByteArray>) {
        self.set_latin1_bytecode(bytecode, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.set_uc16_bytecode(bytecode, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        let trampoline = isolate.builtins().code_handle(builtin::RegExpExperimentalTrampoline).deref();
        self.set_latin1_code(trampoline, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.set_uc16_code(trampoline, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }
}
