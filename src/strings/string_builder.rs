// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/string-builder-inl.h, src/strings/string-builder.cc, src/strings/string-builder.h

use crate::lib::string_view::string_view;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_11, BitField};
use crate::src::base::logging::dcheck;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::array_vector;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, AllocationType, MAX_INT, ShouldThrow};
use crate::src::execution::isolate::{Isolate, assign_return_on_exception_3, throw_new_error};
use crate::src::handles::handles::{DirectHandle, indirect_handle_with_isolate};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::numbers::conversions::int_to_string_view;
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{CAGE, FIRST, TAG, is_string, object_at, type_of, word};
use crate::src::objects::instance_type::{STRING_REPRESENTATION_MASK, kConsStringTag, kSlicedStringTag, kThinStringTag};
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, is_sequential_one_byte, usual_characters};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ConsString, SeqOneByteString, SeqString, SeqTwoByteString, SlicedString, String, StringEncoding, ThinString,
};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::memcopy::{BLOCK, copy_block, is_on_one_page};
use rt::offset_of;
#[cfg(feature = "dchecks")]
use crate::{src::objects::object_predicates::is_smi_smi};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayBuilder {
    pub array: DirectHandle<FixedArray>,
    pub length: u32,
    pub has_non_smi_elements: bool,
}

impl FixedArrayBuilder {
    #[inline]
    pub unsafe fn array(this: *mut Self) -> DirectHandle<FixedArray> { (*this).array }

    /// The functions return an alias instead of uint32_t to force appropriate
    /// conversions at the callsites.
    #[inline]
    pub unsafe fn length(this: *mut Self) -> SafeHeapObjectSize { SafeHeapObjectSize::from_copy((*this).length) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReplacementStringBuilder {
    pub heap: *mut Heap,
    pub array_builder: FixedArrayBuilder,
    pub subject: DirectHandle<String>,
    pub character_count: u32,
    pub is_one_byte: bool,
}

impl ReplacementStringBuilder {
    #[inline]
    pub unsafe fn increment_character_count(this: *mut Self, by: u32) {
        if (*this).character_count > String::MAX_LENGTH.wrapping_sub(by) {
            const { assert!(String::MAX_LENGTH < MAX_INT as u32) };
            (*this).character_count = MAX_INT as u32;
        } else {
            (*this).character_count = (*this).character_count.wrapping_add(by);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalStringBuilder {
    pub isolate: *mut Isolate,
    pub encoding: StringEncoding,
    pub overflowed: bool,
    pub part_length: i32,
    pub current_index: i32,
    pub accumulator: DirectHandle<String>,
    pub current_part: DirectHandle<String>,
}

impl IncrementalStringBuilder {
    #[inline(always)]
    pub unsafe fn current_part_can_fit(this: *mut Self, length: i32) -> bool {
        (*this).part_length.wrapping_sub((*this).current_index) > length
    }

    #[inline(always)]
    pub unsafe fn has_overflowed(this: *const Self) -> bool { (*this).overflowed }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate }

    #[inline(always)]
    pub unsafe fn accumulator(this: *mut Self) -> DirectHandle<String> { (*this).accumulator }

    #[inline(always)]
    pub unsafe fn set_accumulator(this: *mut Self, string: DirectHandle<String>) {
        DirectHandle::set_value(&raw mut (*this).accumulator, string.deref());
    }

    #[inline(always)]
    pub unsafe fn current_part(this: *mut Self) -> DirectHandle<String> { (*this).current_part }

    #[inline(always)]
    pub unsafe fn set_current_part(this: *mut Self, string: DirectHandle<String>) {
        DirectHandle::set_value(&raw mut (*this).current_part, string.deref());
    }

    pub const INITIAL_PART_LENGTH: i32 = 32;

    pub const MAX_PART_LENGTH: i32 = 16 * 1024;

    pub const PART_LENGTH_GROWTH_FACTOR: i32 = 2;

    /// sizeof(string) includes \0.
    pub const INT_TO_STRING_VIEW_BUFFER_SIZE: i32 = (c"-2147483648".to_bytes_with_nul().len() - 1) as i32;
}

impl ReplacementStringBuilder {
    /// Caution: Callers must ensure the builder has enough capacity.
    #[inline]
    pub unsafe fn add_subject_slice_fixed_array_builder(builder: *mut FixedArrayBuilder, from: i32, to: i32) {
        rt::dcheck!(from >= 0);
        let length = to.wrapping_sub(from);
        rt::dcheck!(length > 0);
        if <BitField<i32, 0, 11>>::is_valid::<{ <BitField<i32, 0, 11>>::MAX }>(length)
            && <BitField<i32, 11, 19>>::is_valid::<{ <BitField<i32, 11, 19>>::MAX }>(from)
        {
            let encoded_slice =
                (<BitField<i32, 0, 11>>::encode::<{ <BitField<i32, 0, 11>>::MAX }, { BIT_FIELD_SHIFT_0 }>(length)
                    | <BitField<i32, 11, 19>>::encode::<{ <BitField<i32, 11, 19>>::MAX }, { BIT_FIELD_SHIFT_11 }>(from))
                    as i32;
            FixedArrayBuilder::add_smi(builder, Smi::from_int(encoded_slice));
        } else {
            // Otherwise encode as two smis.
            FixedArrayBuilder::add_smi(builder, Smi::from_int(length.wrapping_neg()));
            FixedArrayBuilder::add_smi(builder, Smi::from_int(from));
        }
    }

    #[inline]
    pub unsafe fn add_subject_slice(this: *mut Self, from: i32, to: i32) {
        Self::ensure_capacity(this, 2); // Subject slices are encoded with up to two smis.
        Self::add_subject_slice_fixed_array_builder(&raw mut (*this).array_builder, from, to);
        Self::increment_character_count(this, to.wrapping_sub(from) as u32);
    }
}

impl IncrementalStringBuilder {
    #[inline(always)]
    pub unsafe fn append_i8<DestChar: Copy>(this: *mut Self, c: i8) {
        // DCHECK_EQ(encoding == String::ONE_BYTE_ENCODING, sizeof(DestChar) == 1);
        if size_of::<DestChar>() == 1 {
            // DCHECK_EQ(String::ONE_BYTE_ENCODING, encoding);
            SeqOneByteString::seq_one_byte_string_set(
                cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>((*this).current_part.deref()).arrow(),
                {
                    let v = (*this).current_index;
                    (*this).current_index = v.wrapping_add(1);
                    v
                } as u32,
                c as u16,
            );
        } else {
            // DCHECK_EQ(String::TWO_BYTE_ENCODING, encoding);
            SeqTwoByteString::seq_two_byte_string_set(
                cast::<SeqTwoByteString, String, _, Tagged<SeqTwoByteString>>((*this).current_part.deref()).arrow(),
                {
                    let v = (*this).current_index;
                    (*this).current_index = v.wrapping_add(1);
                    v
                } as u32,
                c as u16,
            );
        }
        if (*this).current_index == (*this).part_length {
            Self::extend(this);
        }
        // DCHECK(has_valid_current_index());
    }

    #[inline(always)]
    pub unsafe fn append<DestChar: Copy>(this: *mut Self, c: u8) {
        // DCHECK_EQ(encoding == String::ONE_BYTE_ENCODING, sizeof(DestChar) == 1);
        if size_of::<DestChar>() == 1 {
            // DCHECK_EQ(String::ONE_BYTE_ENCODING, encoding);
            SeqOneByteString::seq_one_byte_string_set(
                cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>((*this).current_part.deref()).arrow(),
                {
                    let v = (*this).current_index;
                    (*this).current_index = v.wrapping_add(1);
                    v
                } as u32,
                c as u16,
            );
        } else {
            // DCHECK_EQ(String::TWO_BYTE_ENCODING, encoding);
            SeqTwoByteString::seq_two_byte_string_set(
                cast::<SeqTwoByteString, String, _, Tagged<SeqTwoByteString>>((*this).current_part.deref()).arrow(),
                {
                    let v = (*this).current_index;
                    (*this).current_index = v.wrapping_add(1);
                    v
                } as u32,
                c as u16,
            );
        }
        if (*this).current_index == (*this).part_length {
            Self::extend(this);
        }
        // DCHECK(has_valid_current_index());
    }

    #[inline(always)]
    pub unsafe fn append_c_string_literal<const N_2: i32, const N: usize>(this: *mut Self, literal: *const [i8; N]) {
        // Note that the literal contains the zero char.
        let length: i32 = N_2 - 1;
        if length == 1 {
            Self::append_character(this, (*literal)[0] as u8);
            return;
        }
        if matches!((*this).encoding, StringEncoding::ONE_BYTE_ENCODING) && Self::current_part_can_fit(this, N_2) {
            let chars = literal as *const u8;
            SeqOneByteString::seq_one_byte_string_set_chars(
                cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>((*this).current_part.deref()).arrow(),
                (*this).current_index as u32,
                chars,
                length as u32,
            );
            (*this).current_index = (*this).current_index.wrapping_add(length);
            if (*this).current_index == (*this).part_length {
                Self::extend(this);
            }
            // DCHECK(has_valid_current_index());
            return;
        }
        Self::append_c_string(this, literal as *const i8);
    }

    #[inline(always)]
    pub unsafe fn append_u16(this: *mut Self, c: u16) {
        // DCHECK_EQ(encoding == String::ONE_BYTE_ENCODING, sizeof(DestChar) == 1);
        if size_of::<u16>() == 1 {
            // DCHECK_EQ(String::ONE_BYTE_ENCODING, encoding);
            SeqOneByteString::seq_one_byte_string_set(
                cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>((*this).current_part.deref()).arrow(),
                {
                    let v = (*this).current_index;
                    (*this).current_index = v.wrapping_add(1);
                    v
                } as u32,
                c,
            );
        } else {
            // DCHECK_EQ(String::TWO_BYTE_ENCODING, encoding);
            SeqTwoByteString::seq_two_byte_string_set(
                cast::<SeqTwoByteString, String, _, Tagged<SeqTwoByteString>>((*this).current_part.deref()).arrow(),
                {
                    let v = (*this).current_index;
                    (*this).current_index = v.wrapping_add(1);
                    v
                } as u32,
                c,
            );
        }
        if (*this).current_index == (*this).part_length {
            Self::extend(this);
        }
        // DCHECK(has_valid_current_index());
    }

    #[inline(always)]
    pub unsafe fn append_character(this: *mut Self, c: u8) {
        if matches!((*this).encoding, StringEncoding::ONE_BYTE_ENCODING) {
            Self::append::<u8>(this, c);
        } else {
            Self::append::<u16>(this, c);
        }
    }

    #[inline(always)]
    pub unsafe fn append_c_string(this: *mut Self, mut s: *const i8) {
        if matches!((*this).encoding, StringEncoding::ONE_BYTE_ENCODING) {
            while *s != 0 {
                Self::append_i8::<u8>(this, *s);
                s = s.add(1);
            }
        } else {
            while *s != 0 {
                Self::append_i8::<u16>(this, *s);
                s = s.add(1);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn append_string(this: *mut Self, str_: string_view) {
        let length = str_.length() as u32;
        if matches!((*this).encoding, StringEncoding::ONE_BYTE_ENCODING)
            && Self::current_part_can_fit(this, length as i32)
        {
            SeqOneByteString::seq_one_byte_string_set_chars(
                cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>((*this).current_part.deref()).arrow(),
                (*this).current_index as u32,
                str_.data() as *const u8,
                length,
            );
            (*this).current_index = (*this).current_index.wrapping_add(str_.length() as i32);
            if (*this).current_index == (*this).part_length {
                Self::extend(this);
            }
            rt::dcheck!(Self::has_valid_current_index(this));
        } else {
            for i in 0..str_.length() {
                Self::append_character(this, *str_.index(i) as u8);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn append_int(this: *mut Self, i: i32) {
        rt::local!(buffer, [i8; Self::INT_TO_STRING_VIEW_BUFFER_SIZE as usize]);
        let str_ = int_to_string_view(i, array_vector(buffer));
        Self::append_string(this, str_);
    }

    /// Change encoding to two-byte.
    #[inline(always)]
    pub unsafe fn change_encoding(this: *mut Self) {
        rt::dcheck!(matches!((*this).encoding, StringEncoding::ONE_BYTE_ENCODING));
        Self::shrink_current_part(this);
        (*this).encoding = StringEncoding::TWO_BYTE_ENCODING;
        Self::extend(this);
    }

    #[inline(always)]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory { Isolate::factory((*this).isolate) }

    /// Shrink current part to the right size.
    #[inline(always)]
    pub unsafe fn shrink_current_part(this: *mut Self) {
        rt::dcheck!((*this).current_index < (*this).part_length);
        Self::set_current_part(
            this,
            DirectHandle::from_handle(SeqString::truncate(
                (*this).isolate,
                indirect_handle_with_isolate(
                    cast::<SeqString, String, _, DirectHandle<SeqString>>(Self::current_part(this)),
                    (*this).isolate,
                ),
                (*this).current_index as u32,
            )),
        );
    }
}

pub unsafe fn string_builder_concat_helper(
    special: Tagged<String>,
    sink: *mut u8,
    fixed_array: Tagged<FixedArray>,
    array_length: u32,
) {
    let array = rt::bit_cast::<_, usize>(fixed_array);
    let cage = array & CAGE;
    let subject = characters_of(rt::bit_cast::<_, usize>(special));
    // The sink is always the start of a string that was made for this text, so its length stands before it.
    let sink_end = (sink as usize).wrapping_add(*sink.cast::<u32>().wrapping_sub(1) as usize);
    dcheck!(is_sequential_one_byte((sink as usize).wrapping_sub(CHARS - TAG)), c"the sink is a string's");
    let start = sink as usize;
    let mut sink = start;
    let mut element = array.wrapping_add(FIRST - TAG);
    let end = element.wrapping_add((array_length as usize).wrapping_mul(4));
    while element < end {
        (element, sink) = write_short_pieces(element, end, sink, sink_end, subject);
        if element == end {
            break;
        }
        let value = *(element as *const u32);
        element = element.wrapping_add(4);
        let length;
        if value & TAG as u32 != 0 {
            let string = cage.wrapping_add(value as usize);
            length = word(string, STRING_LENGTH);
            String::write_to_flat::<u8>(rt::bit_cast::<usize, Tagged<String>>(string), sink as *mut u8, 0, length);
        } else {
            // Position and length are encoded in one Smi, or in two of which the first one is negative.
            let slice = value as i32 >> 1;
            let position;
            if slice > 0 {
                position = <BitField<i32, 11, 19>>::decode::<
                    { <BitField<i32, 11, 19>>::MASK_I32 },
                    { BIT_FIELD_SHIFT_11 },
                >(slice as u32) as u32;
                length = <BitField<i32, 0, 11>>::decode::<{ <BitField<i32, 0, 11>>::MASK_I32 }, { BIT_FIELD_SHIFT_0 }>(
                    slice as u32,
                ) as u32;
            } else {
                position = (*(element as *const u32) as i32 >> 1) as u32;
                length = slice.wrapping_neg() as u32;
                element = element.wrapping_add(4);
            }
            String::write_to_flat::<u8>(special, sink as *mut u8, position, length);
        }
        // The position has 32 bits as in C++, so wrong lengths in the sandbox lead to no place outside of it.
        sink = start.wrapping_add(sink.wrapping_sub(start).wrapping_add(length as usize) as i32 as usize);
    }
    dcheck!(sink == sink_end, c"the sink is full");
}

pub unsafe fn string_builder_concat_helper_u16(
    special: Tagged<String>,
    sink: *mut u16,
    fixed_array: Tagged<FixedArray>,
    array_length: u32,
) {
    let mut position: i32 = 0;
    let mut i: u32 = 0;
    while i < array_length {
        let element = <TaggedArrayBase<FixedArray, Object>>::get(
            fixed_array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            i,
        );
        if is_smi_object(element) {
            // Smi encoding of position and length.
            let encoded_slice = Smi::to_int(element);
            let pos: i32;
            let len: i32;
            if encoded_slice > 0 {
                // Position and length encoded in one smi.
                pos = <BitField<i32, 11, 19>>::decode::<{ <BitField<i32, 11, 19>>::MASK_I32 }, { BIT_FIELD_SHIFT_11 }>(
                    encoded_slice as u32,
                );
                len = <BitField<i32, 0, 11>>::decode::<{ <BitField<i32, 0, 11>>::MASK_I32 }, { BIT_FIELD_SHIFT_0 }>(
                    encoded_slice as u32,
                );
            } else {
                // Position and length encoded in two smis.
                i += 1;
                let obj = <TaggedArrayBase<FixedArray, Object>>::get(
                    fixed_array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                );
                // DCHECK(is_smi(obj));
                pos = Smi::to_int(obj);
                len = encoded_slice.wrapping_neg();
            }
            String::write_to_flat(special, sink.offset(position as isize), pos as u32, len as u32);
            position = position.wrapping_add(len);
        } else {
            let string = cast::<String, Object, _, Tagged<String>>(element);
            let element_length = String::length(string.arrow()) as i32;
            String::write_to_flat(string, sink.offset(position as isize), 0, element_length as u32);
            position = position.wrapping_add(element_length);
        }
        i = i.wrapping_add(1);
    }
}

/// Returns the result length of the concatenation.
/// On illegal argument, -1 is returned.
pub unsafe fn string_builder_concat_length(
    special_length: i32,
    fixed_array: Tagged<FixedArray>,
    array_length: i32,
    one_byte: *mut bool,
) -> i32 {
    let mut position: i32 = 0;
    let mut i: i32 = 0;
    while i < array_length {
        let elt = <TaggedArrayBase<FixedArray, Object>>::get(
            fixed_array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
            i as u32,
        );
        let increment: u32;
        if is_smi_object(elt) {
            // Smi encoding of position and length.
            let smi_value = Smi::to_int(elt);
            let pos: i32;
            let len: i32;
            if smi_value > 0 {
                // Position and length encoded in one smi.
                pos = <BitField<i32, 11, 19>>::decode::<{ <BitField<i32, 11, 19>>::MASK_I32 }, { BIT_FIELD_SHIFT_11 }>(
                    smi_value as u32,
                );
                len = <BitField<i32, 0, 11>>::decode::<{ <BitField<i32, 0, 11>>::MASK_I32 }, { BIT_FIELD_SHIFT_0 }>(
                    smi_value as u32,
                );
            } else {
                // Position and length encoded in two smis.
                len = smi_value.wrapping_neg();
                // Get the position and check that it is a positive smi.
                i += 1;
                if i >= array_length {
                    return -1;
                }
                let next_smi = <TaggedArrayBase<FixedArray, Object>>::get(
                    fixed_array.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                );
                if !is_smi_object(next_smi) {
                    return -1;
                }
                pos = Smi::to_int(next_smi);
                if pos < 0 {
                    return -1;
                }
            }
            rt::dcheck!(pos >= 0);
            rt::dcheck!(len >= 0);
            if pos > special_length || len > special_length.wrapping_sub(pos) {
                return -1;
            }
            increment = len as u32;
        } else if is_string(elt) {
            let element = cast::<String, Object, _, Tagged<String>>(elt);
            let element_length = String::length(element.arrow()) as i32;
            increment = element_length as u32;
            if *one_byte && !String::is_one_byte_representation(element.arrow()) {
                *one_byte = false;
            }
        } else {
            return -1;
        }
        if increment > String::MAX_LENGTH.wrapping_sub(position as u32) {
            // Provoke throw on allocation.
            return MAX_INT;
        }
        position = position.wrapping_add(increment as i32);
        i = i.wrapping_add(1);
    }
    position
}

impl FixedArrayBuilder {
    pub unsafe fn construct_with_isolate(this: *mut Self, isolate: *mut Isolate, initial_capacity: u32) {
        (*this).array = DirectHandle::from_handle(FactoryBase::<Factory>::new_fixed_array_with_holes::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            initial_capacity,
            AllocationType::Young,
        ));
        (*this).length = 0;
        (*this).has_non_smi_elements = false;
        // Require a non-zero initial size. Ensures that doubling the size to
        // extend the array will work.
        rt::dcheck!(initial_capacity > 0);
    }

    pub unsafe fn construct(this: *mut Self, backing_store: DirectHandle<FixedArray>) {
        (*this).array = backing_store;
        (*this).length = 0;
        (*this).has_non_smi_elements = false;
        // Require a non-zero initial size. Ensures that doubling the size to
        // extend the array will work.
        // DCHECK_GT(backing_store->ulength().value(), 0);
    }

    pub unsafe fn construct_from_isolate(this: *mut Self, isolate: *mut Isolate) {
        (*this).array = DirectHandle::from_handle(FactoryBase::<Factory>::empty_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>
        ));
        (*this).length = 0;
        (*this).has_non_smi_elements = false;
    }

    /// Creates a FixedArrayBuilder which allocates its backing store lazily when
    /// ensure_capacity is called.
    pub unsafe fn lazy(isolate: *mut Isolate) -> Self {
        rt::local!(v = Self::construct_from_isolate(isolate));
        *v
    }

    pub unsafe fn has_capacity(this: *mut Self, elements: u32) -> bool {
        let length = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            (*this).array.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let required_length = (*this).length.wrapping_add(elements);
        length >= required_length
    }

    pub unsafe fn ensure_capacity(this: *mut Self, isolate: *mut Isolate, elements: u32) {
        let length = *SafeHeapObjectSize::value_move(&mut FixedArrayBase::ulength(
            (*this).array.arrow().arrow().arrow() as *const FixedArrayBase,
        ));
        let required_length = (*this).length.wrapping_add(elements);
        if length < required_length {
            if length == 0 {
                let initial_capacity_for_lazy: u32 = 16;
                (*this).array =
                    DirectHandle::from_handle(FactoryBase::<Factory>::new_fixed_array_with_holes::<Isolate>(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        initial_capacity_for_lazy.max(elements),
                        AllocationType::Young,
                    ));
                return;
            }
            let mut new_length = length;
            loop {
                new_length = new_length.wrapping_mul(2);
                if new_length >= required_length {
                    break;
                }
            }
            let extended_array =
                DirectHandle::from_handle(FactoryBase::<Factory>::new_fixed_array_with_holes::<Isolate>(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    new_length,
                    AllocationType::Young,
                ));
            <TaggedArrayBase<FixedArray, Object>>::copy_elements::<CompressedObjectSlot>(
                isolate,
                extended_array.deref(),
                0,
                (*this).array.deref(),
                0,
                (*this).length,
                DEFAULT_MODE,
            );
            (*this).array = extended_array;
        }
    }

    pub unsafe fn add(this: *mut Self, value: TaggedObject) {
        rt::dcheck!(!is_smi_object(value));
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            (*this).array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            (*this).length,
            value,
            DEFAULT_MODE,
        );
        (*this).length = (*this).length.wrapping_add(1);
        (*this).has_non_smi_elements = true;
    }

    pub unsafe fn add_smi(this: *mut Self, value: TaggedSmi) {
        rt::dcheck!(is_smi_smi(value));
        <TaggedArrayBase<FixedArray, Object>>::set(
            (*this).array.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            (*this).length,
            value,
        );
        (*this).length = (*this).length.wrapping_add(1);
    }

    pub unsafe fn capacity(this: *mut Self) -> SafeHeapObjectSize {
        FixedArrayBase::ulength((*this).array.arrow().arrow().arrow() as *const FixedArrayBase)
    }
}

impl ReplacementStringBuilder {
    pub unsafe fn construct(
        this: *mut Self,
        heap: *mut Heap,
        subject: DirectHandle<String>,
        estimated_part_count: u32,
    ) {
        (*this).heap = heap;
        FixedArrayBuilder::construct_with_isolate(
            &raw mut (*this).array_builder,
            Isolate::from_heap(heap),
            estimated_part_count,
        );
        (*this).subject = subject;
        (*this).character_count = 0;
        (*this).is_one_byte = String::is_one_byte_representation(subject.arrow().arrow().arrow());
        // Require a non-zero initial size. Ensures that doubling the size to
        // extend the array will work.
        rt::dcheck!(estimated_part_count > 0);
    }

    pub unsafe fn ensure_capacity(this: *mut Self, elements: u32) {
        FixedArrayBuilder::ensure_capacity(&raw mut (*this).array_builder, Isolate::from_heap((*this).heap), elements);
    }

    pub unsafe fn add_string(this: *mut Self, string: DirectHandle<String>) {
        let length = String::length(string.arrow().arrow().arrow());
        Self::add_element(this, DirectHandle::from_direct_handle(string));
        if !String::is_one_byte_representation(string.arrow().arrow().arrow()) {
            (*this).is_one_byte = false;
        }
        Self::increment_character_count(this, length);
    }

    pub unsafe fn to_string(this: *mut Self) -> MaybeDirectHandle<String> {
        let isolate = Isolate::from_heap((*this).heap);
        let array_builder_len =
            *SafeHeapObjectSize::value_move(&mut FixedArrayBuilder::length(&raw mut (*this).array_builder));
        if array_builder_len == 0 {
            return MaybeDirectHandle::from_handle(FactoryBase::<Factory>::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ));
        }
        let joined_string: DirectHandle<String> = if (*this).is_one_byte {
            let mut seq = DirectHandle::<SeqOneByteString>::new();
            assign_return_on_exception_3!(
                &raw mut seq,
                FactoryBase::new_raw_one_byte_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    (*this).character_count,
                    AllocationType::Young,
                    AllocationHint::new()
                )
            );
            let no_gc = DisallowGarbageCollection::new();
            let char_buffer = SeqOneByteString::get_chars(seq.arrow().arrow().arrow(), no_gc);
            string_builder_concat_helper(
                (*this).subject.deref(),
                char_buffer,
                FixedArrayBuilder::array(&raw mut (*this).array_builder).deref(),
                array_builder_len,
            );
            cast::<String, SeqOneByteString, _, DirectHandle<String>>(seq)
        } else {
            // Two-byte.
            let mut seq = DirectHandle::<SeqTwoByteString>::new();
            assign_return_on_exception_3!(
                &raw mut seq,
                FactoryBase::new_raw_two_byte_string(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    (*this).character_count,
                    AllocationType::Young,
                    AllocationHint::new()
                )
            );
            let no_gc = DisallowGarbageCollection::new();
            let char_buffer = SeqTwoByteString::get_chars(seq.arrow().arrow().arrow(), no_gc);
            string_builder_concat_helper_u16(
                (*this).subject.deref(),
                char_buffer,
                FixedArrayBuilder::array(&raw mut (*this).array_builder).deref(),
                array_builder_len,
            );
            cast::<String, SeqTwoByteString, _, DirectHandle<String>>(seq)
        };
        MaybeDirectHandle::from_direct_handle(joined_string)
    }

    pub unsafe fn add_element(this: *mut Self, element: DirectHandle<Object>) {
        rt::dcheck!(is_smi_object(element.deref_object()) || is_string(element.deref_object()));
        Self::ensure_capacity(this, 1);
        FixedArrayBuilder::add(&raw mut (*this).array_builder, element.deref_object());
    }
}

impl IncrementalStringBuilder {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate = isolate;
        (*this).encoding = StringEncoding::ONE_BYTE_ENCODING;
        (*this).overflowed = false;
        (*this).part_length = Self::INITIAL_PART_LENGTH;
        (*this).current_index = 0;
        (*this).accumulator = DirectHandle::new();
        (*this).current_part = DirectHandle::new();
        // Create an accumulator handle starting with the empty string.
        (*this).accumulator = DirectHandle::make(
            <Tagged<String>>::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).empty_string()),
            isolate,
        );
        (*this).current_part = DirectHandle::<String>::from_handle_seq_one_byte_string(
            FactoryBase::new_raw_one_byte_string(
                Self::factory(this) as *mut FactoryBase<Factory>,
                (*this).part_length as u32,
                AllocationType::Young,
                AllocationHint::new(),
            )
            .to_handle_checked(),
        );
    }

    pub unsafe fn length(this: *const Self) -> i32 {
        (String::length((*this).accumulator.arrow().arrow().arrow()) as i32).wrapping_add((*this).current_index)
    }

    pub unsafe fn has_valid_current_index(this: *const Self) -> bool { (*this).current_index < (*this).part_length }

    /// Add the current part to the accumulator.
    pub unsafe fn accumulate(this: *mut Self, new_part: DirectHandle<String>) {
        let new_accumulator: DirectHandle<String>;
        if String::length(Self::accumulator(this).arrow().arrow().arrow())
            .wrapping_add(String::length(new_part.arrow().arrow().arrow()))
            > String::MAX_LENGTH
        {
            // Set the flag and carry on. Delay throwing the exception till the end.
            new_accumulator = DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::empty_string(Self::factory(this) as *mut FactoryBase<Factory>),
            );
            (*this).overflowed = true;
        } else {
            new_accumulator = DirectHandle::from_handle(
                FactoryBase::<Factory>::new_cons_string_left_handle(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    indirect_handle_with_isolate(Self::accumulator(this), (*this).isolate),
                    indirect_handle_with_isolate(new_part, (*this).isolate),
                    AllocationType::Young,
                )
                .to_handle_checked(),
            );
        }
        Self::set_accumulator(this, new_accumulator);
    }

    /// Finish the current part and allocate a new part.
    pub unsafe fn extend(this: *mut Self) {
        // DCHECK_EQ(current_index, current_part()->length());
        Self::accumulate(this, Self::current_part(this));
        if (*this).part_length <= Self::MAX_PART_LENGTH / Self::PART_LENGTH_GROWTH_FACTOR {
            (*this).part_length = (*this).part_length.wrapping_mul(Self::PART_LENGTH_GROWTH_FACTOR);
        }
        let new_part: DirectHandle<String> = if matches!((*this).encoding, StringEncoding::ONE_BYTE_ENCODING) {
            DirectHandle::<String>::from_handle_seq_one_byte_string(
                FactoryBase::new_raw_one_byte_string(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    (*this).part_length as u32,
                    AllocationType::Young,
                    AllocationHint::new(),
                )
                .to_handle_checked(),
            )
        } else {
            DirectHandle::<String>::from_handle_seq_two_byte_string(
                FactoryBase::new_raw_two_byte_string(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    (*this).part_length as u32,
                    AllocationType::Young,
                    AllocationHint::new(),
                )
                .to_handle_checked(),
            )
        };
        // Reuse the same handle to avoid being invalidated when exiting handle scope.
        Self::set_current_part(this, new_part);
        (*this).current_index = 0;
    }

    pub unsafe fn finish(this: *mut Self, should_throw: ShouldThrow) -> MaybeDirectHandle<String> {
        Self::shrink_current_part(this);
        Self::accumulate(this, Self::current_part(this));
        if (*this).overflowed {
            if matches!(should_throw, ShouldThrow::ThrowOnError) {
                throw_new_error!((*this).isolate, new_invalid_string_length_error());
            }
            return MaybeDirectHandle::new();
        }
        if Isolate::serializer_enabled(Self::isolate(this)) {
            return MaybeDirectHandle::from_handle(Factory::internalize_string_string(
                Self::factory(this),
                indirect_handle_with_isolate(Self::accumulator(this), (*this).isolate),
            ));
        }
        MaybeDirectHandle::from_direct_handle(Self::accumulator(this))
    }

    /// Short strings can be copied directly to {current_part}.
    /// Requires the IncrementalStringBuilder to either have two byte encoding or
    /// the incoming string to have one byte representation "underneath" (The
    /// one byte check requires the string to be flat).
    pub unsafe fn can_append_by_copy(this: *mut Self, string: DirectHandle<String>) -> bool {
        let representation_ok = matches!((*this).encoding, StringEncoding::TWO_BYTE_ENCODING)
            || (String::is_flat(string.arrow().arrow().arrow())
                && String::is_one_byte_representation_underneath(string.deref()));
        representation_ok && Self::current_part_can_fit(this, String::length(string.arrow().arrow().arrow()) as i32)
    }

    pub unsafe fn append_string_by_copy(this: *mut Self, string: DirectHandle<String>) {
        rt::dcheck!(Self::can_append_by_copy(this, string));
        let no_gc = DisallowGarbageCollection::new();
        if matches!((*this).encoding, StringEncoding::ONE_BYTE_ENCODING) {
            String::write_to_flat(
                string.deref(),
                SeqOneByteString::get_chars(
                    cast::<SeqOneByteString, String, _, DirectHandle<SeqOneByteString>>(Self::current_part(this))
                        .arrow()
                        .arrow()
                        .arrow(),
                    no_gc,
                )
                .offset((*this).current_index as isize),
                0,
                String::length(string.arrow().arrow().arrow()),
            );
        } else {
            String::write_to_flat(
                string.deref(),
                SeqTwoByteString::get_chars(
                    cast::<SeqTwoByteString, String, _, DirectHandle<SeqTwoByteString>>(Self::current_part(this))
                        .arrow()
                        .arrow()
                        .arrow(),
                    no_gc,
                )
                .offset((*this).current_index as isize),
                0,
                String::length(string.arrow().arrow().arrow()),
            );
        }
        (*this).current_index =
            (*this).current_index.wrapping_add(String::length(string.arrow().arrow().arrow()) as i32);
        rt::dcheck!((*this).current_index <= (*this).part_length);
        if (*this).current_index == (*this).part_length {
            Self::extend(this);
        }
    }

    pub unsafe fn append_string_string(this: *mut Self, string: DirectHandle<String>) {
        if Self::can_append_by_copy(this, string) {
            Self::append_string_by_copy(this, string);
            return;
        }
        Self::shrink_current_part(this);
        (*this).part_length = Self::INITIAL_PART_LENGTH; // Allocate conservatively.
        Self::extend(this); // Attach current part and allocate new part.
        Self::accumulate(this, string);
    }

    /// Appends {string} if its length is less than {max_length}, otherwise
    /// appends that prefix plus "<...>". Useful for error messages.
    pub unsafe fn append_string_capped(this: *mut Self, mut string: DirectHandle<String>, max_length: u32) {
        if String::length(string.arrow().arrow().arrow()) <= max_length {
            Self::append_string_string(this, string);
            return;
        }
        string = DirectHandle::from_handle(Factory::new_proper_sub_string(
            Isolate::factory((*this).isolate),
            string,
            0,
            max_length,
        ));
        Self::append_string_string(this, string);
        Self::append_c_string_literal::<6, _>(this, rt::literal(b"<...>\0"));
    }
}

const STRING_LENGTH: usize = core::mem::offset_of!(String, length);

const CHARS: usize = core::mem::offset_of!(SeqOneByteString, flexible_array_member_data);

/// The characters of a string if they are one-byte and in the heap, also those of what a slice is a part of, or 0.
unsafe fn characters_of(string: usize) -> usize {
    let (mut string, mut offset) = (string, 0);
    for _ in 0..3 {
        if is_sequential_one_byte(string) {
            return string.wrapping_add(CHARS - TAG).wrapping_add(offset);
        }
        let shape = type_of(string) & STRING_REPRESENTATION_MASK as u32;
        if shape == kSlicedStringTag as u32 {
            offset = (word(string, core::mem::offset_of!(SlicedString, offset)) >> 1) as usize;
            string = object_at(string, core::mem::offset_of!(SlicedString, parent));
        } else if shape == kThinStringTag as u32 {
            string = object_at(string, core::mem::offset_of!(ThinString, actual));
        } else if shape == kConsStringTag as u32
            && word(object_at(string, core::mem::offset_of!(ConsString, second)), STRING_LENGTH) == 0
        {
            string = object_at(string, core::mem::offset_of!(ConsString, first));
        } else {
            return 0;
        }
    }
    0
}

/// Writes strings and slices of up to a block, until something else comes or there is no space for a whole block. Gives the place of the next element, and where the next character goes.
#[inline(never)]
unsafe fn write_short_pieces(
    elements: usize,
    elements_end: usize,
    sink: usize,
    sink_end: usize,
    subject: usize,
) -> (usize, usize) {
    let cage = elements_end & CAGE;
    let last_start = sink_end.wrapping_sub(BLOCK);
    let mut element = elements;
    let mut sink = sink;
    while element != elements_end {
        let value = *(element as *const u32);
        let (chars, length);
        if value & TAG as u32 == 0 {
            let slice = value as i32 >> 1;
            if slice <= 0 || subject == 0 {
                break;
            }
            // Position and length are encoded in one Smi.
            chars = subject.wrapping_add(<BitField<i32, 11, 19>>::decode::<
                { <BitField<i32, 11, 19>>::MASK_I32 },
                { BIT_FIELD_SHIFT_11 },
            >(slice as u32) as usize);
            length = <BitField<i32, 0, 11>>::decode::<{ <BitField<i32, 0, 11>>::MASK_I32 }, { BIT_FIELD_SHIFT_0 }>(
                slice as u32,
            ) as usize;
        } else {
            let string = cage.wrapping_add(value as usize);
            chars = usual_characters(string);
            length = word(string, STRING_LENGTH) as usize;
        }
        if chars == 0 || length > BLOCK || sink > last_start || !is_on_one_page(chars) {
            break;
        }
        copy_block(sink as *mut u8, chars);
        sink = sink.wrapping_add(length);
        element = element.wrapping_add(4);
    }
    (element, sink)
}

const CHECKED: () = assert!(CHARS == STRING_LENGTH + 4);
