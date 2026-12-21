// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/string-builder-inl.h, src/strings/string-builder.cc, src/strings/string-builder.h

use crate::include::v8_maybe::NULL_MAYBE;
use crate::lib::string_view::string_view;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BIT_FIELD_SHIFT_11, BitField};
use crate::src::base::logging::dcheck;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::array_vector;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, AllocationType, MAX_INT, ShouldThrow};
use crate::src::execution::isolate::{Isolate, throw_new_error_2};
use crate::src::handles::handles::{DirectHandle, Handle, indirect_handle_with_isolate};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::heap::Heap;
use crate::src::numbers::conversions::int_to_string_view;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::heap_object::{CAGE, FIRST, TAG, is_string, object_at, type_of, word};
use crate::src::objects::instance_type::{STRING_REPRESENTATION_MASK, kConsStringTag, kSlicedStringTag, kThinStringTag};
use crate::src::objects::object_predicates::is_smi_object;
use crate::src::objects::objects::{Object, is_sequential_one_byte, usual_characters};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ConsString, InternalizedString, SeqOneByteString, SeqString, SeqTwoByteString, SlicedString, String,
    StringEncoding, ThinString,
};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::memcopy::{BLOCK, copy_block, is_on_one_page};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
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
    pub unsafe fn array(&self) -> DirectHandle<FixedArray> { self.array }

    /// The functions return an alias instead of uint32_t to force appropriate
    /// conversions at the callsites.
    #[inline]
    pub unsafe fn length(&self) -> SafeHeapObjectSize { SafeHeapObjectSize::from_copy(self.length) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReplacementStringBuilder {
    pub heap: Ptr<Heap>,
    pub array_builder: FixedArrayBuilder,
    pub subject: DirectHandle<String>,
    pub character_count: u32,
    pub is_one_byte: bool,
}

impl ReplacementStringBuilder {
    #[inline]
    pub unsafe fn increment_character_count(&self, by: u32) {
        if self.character_count > String::MAX_LENGTH.wrapping_sub(by) {
            const { assert!(String::MAX_LENGTH < MAX_INT as u32) };
            self.m().character_count = MAX_INT as u32;
        } else {
            self.m().character_count = self.character_count.wrapping_add(by);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalStringBuilder {
    pub isolate: Ptr<Isolate>,
    pub encoding: StringEncoding,
    pub overflowed: bool,
    pub part_length: i32,
    pub current_index: i32,
    pub accumulator: DirectHandle<String>,
    pub current_part: DirectHandle<String>,
}

impl IncrementalStringBuilder {
    #[inline(always)]
    pub unsafe fn current_part_can_fit(&self, length: i32) -> bool {
        self.part_length.wrapping_sub(self.current_index) > length
    }

    #[inline(always)]
    pub unsafe fn has_overflowed(&self) -> bool { self.overflowed }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

    #[inline(always)]
    pub unsafe fn accumulator(&self) -> DirectHandle<String> { self.accumulator }

    #[inline(always)]
    pub unsafe fn set_accumulator(&self, string: DirectHandle<String>) { self.accumulator.set_value_(string.deref()); }

    #[inline(always)]
    pub unsafe fn current_part(&self) -> DirectHandle<String> { self.current_part }

    #[inline(always)]
    pub unsafe fn set_current_part(&self, string: DirectHandle<String>) {
        self.current_part.set_value_(string.deref());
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
    pub unsafe fn add_subject_slice_fixed_array_builder(builder: Ptr<FixedArrayBuilder>, from: i32, to: i32) {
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
            (*builder).add_smi(Smi::from_int(encoded_slice));
        } else {
            // Otherwise encode as two smis.
            (*builder).add_smi(Smi::from_int(length.wrapping_neg()));
            (*builder).add_smi(Smi::from_int(from));
        }
    }

    #[inline]
    pub unsafe fn add_subject_slice(&self, from: i32, to: i32) {
        self.ensure_capacity(2); // Subject slices are encoded with up to two smis.
        Self::add_subject_slice_fixed_array_builder(self.array_builder.p(), from, to);
        self.increment_character_count(to.wrapping_sub(from) as u32);
    }
}

impl IncrementalStringBuilder {
    #[inline(always)]
    pub unsafe fn append_i8<DestChar: Copy>(&self, c: i8) {
        // DCHECK_EQ(encoding == String::ONE_BYTE_ENCODING, sizeof(DestChar) == 1);
        if size_of::<DestChar>() == 1 {
            // DCHECK_EQ(String::ONE_BYTE_ENCODING, encoding);
            cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(self.current_part.deref())
                .seq_one_byte_string_set(
                    {
                        let v = self.current_index;
                        self.m().current_index = v.wrapping_add(1);
                        v
                    } as u32,
                    c as u16,
                );
        } else {
            // DCHECK_EQ(String::TWO_BYTE_ENCODING, encoding);
            cast::<SeqTwoByteString, String, _, Tagged<SeqTwoByteString>>(self.current_part.deref())
                .seq_two_byte_string_set(
                    {
                        let v = self.current_index;
                        self.m().current_index = v.wrapping_add(1);
                        v
                    } as u32,
                    c as u16,
                );
        }
        if self.current_index == self.part_length {
            self.extend();
        }
        // DCHECK(has_valid_current_index());
    }

    #[inline(always)]
    pub unsafe fn append<DestChar: Copy>(&self, c: u8) {
        // DCHECK_EQ(encoding == String::ONE_BYTE_ENCODING, sizeof(DestChar) == 1);
        if size_of::<DestChar>() == 1 {
            // DCHECK_EQ(String::ONE_BYTE_ENCODING, encoding);
            cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(self.current_part.deref())
                .seq_one_byte_string_set(
                    {
                        let v = self.current_index;
                        self.m().current_index = v.wrapping_add(1);
                        v
                    } as u32,
                    c as u16,
                );
        } else {
            // DCHECK_EQ(String::TWO_BYTE_ENCODING, encoding);
            cast::<SeqTwoByteString, String, _, Tagged<SeqTwoByteString>>(self.current_part.deref())
                .seq_two_byte_string_set(
                    {
                        let v = self.current_index;
                        self.m().current_index = v.wrapping_add(1);
                        v
                    } as u32,
                    c as u16,
                );
        }
        if self.current_index == self.part_length {
            self.extend();
        }
        // DCHECK(has_valid_current_index());
    }

    #[inline(always)]
    pub unsafe fn append_c_string_literal<const N_2: i32, const N: usize>(&self, literal: Ptr<[i8; N]>) {
        // Note that the literal contains the zero char.
        let length: i32 = N_2 - 1;
        if length == 1 {
            self.append_character(literal[0] as u8);
            return;
        }
        if matches!(self.encoding, StringEncoding::ONE_BYTE_ENCODING) && self.current_part_can_fit(N_2) {
            let chars = literal.cast::<u8>();
            cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(self.current_part.deref())
                .seq_one_byte_string_set_chars(self.current_index as u32, chars, length as u32);
            self.m().current_index = self.current_index.wrapping_add(length);
            if self.current_index == self.part_length {
                self.extend();
            }
            // DCHECK(has_valid_current_index());
            return;
        }
        self.append_c_string(literal.cast());
    }

    #[inline(always)]
    pub unsafe fn append_u16(&self, c: u16) {
        // DCHECK_EQ(encoding == String::ONE_BYTE_ENCODING, sizeof(DestChar) == 1);
        if size_of::<u16>() == 1 {
            // DCHECK_EQ(String::ONE_BYTE_ENCODING, encoding);
            cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(self.current_part.deref())
                .seq_one_byte_string_set(
                    {
                        let v = self.current_index;
                        self.m().current_index = v.wrapping_add(1);
                        v
                    } as u32,
                    c,
                );
        } else {
            // DCHECK_EQ(String::TWO_BYTE_ENCODING, encoding);
            cast::<SeqTwoByteString, String, _, Tagged<SeqTwoByteString>>(self.current_part.deref())
                .seq_two_byte_string_set(
                    {
                        let v = self.current_index;
                        self.m().current_index = v.wrapping_add(1);
                        v
                    } as u32,
                    c,
                );
        }
        if self.current_index == self.part_length {
            self.extend();
        }
        // DCHECK(has_valid_current_index());
    }

    #[inline(always)]
    pub unsafe fn append_character(&self, c: u8) {
        if matches!(self.encoding, StringEncoding::ONE_BYTE_ENCODING) {
            self.append::<u8>(c);
        } else {
            self.append::<u16>(c);
        }
    }

    #[inline(always)]
    pub unsafe fn append_c_string(&self, mut s: Ptr<i8>) {
        if matches!(self.encoding, StringEncoding::ONE_BYTE_ENCODING) {
            while *s != 0 {
                self.append_i8::<u8>(*s);
                s = s.add(1);
            }
        } else {
            while *s != 0 {
                self.append_i8::<u16>(*s);
                s = s.add(1);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn append_string(&self, str_: string_view) {
        let length = str_.length() as u32;
        if matches!(self.encoding, StringEncoding::ONE_BYTE_ENCODING) && self.current_part_can_fit(length as i32) {
            cast::<SeqOneByteString, String, _, Tagged<SeqOneByteString>>(self.current_part.deref())
                .seq_one_byte_string_set_chars(self.current_index as u32, str_.data().cast(), length);
            self.m().current_index = self.current_index.wrapping_add(str_.length() as i32);
            if self.current_index == self.part_length {
                self.extend();
            }
            rt::dcheck!(self.has_valid_current_index());
        } else {
            for i in 0..str_.length() {
                self.append_character(*str_.index(i) as u8);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn append_int(&self, i: i32) {
        rt::local!(buffer, [i8; Self::INT_TO_STRING_VIEW_BUFFER_SIZE as usize]);
        let str_ = int_to_string_view(i, array_vector(buffer));
        self.append_string(str_);
    }

    /// Change encoding to two-byte.
    #[inline(always)]
    pub unsafe fn change_encoding(&self) {
        rt::dcheck!(matches!(self.encoding, StringEncoding::ONE_BYTE_ENCODING));
        self.shrink_current_part();
        self.m().encoding = StringEncoding::TWO_BYTE_ENCODING;
        self.extend();
    }

    #[inline(always)]
    pub unsafe fn factory(&self) -> Ptr<Factory> { self.isolate.factory() }

    /// Shrink current part to the right size.
    #[inline(always)]
    pub unsafe fn shrink_current_part(&self) {
        rt::dcheck!(self.current_index < self.part_length);
        self.set_current_part(DirectHandle::from_handle(SeqString::truncate(
            self.isolate,
            indirect_handle_with_isolate(
                cast::<SeqString, String, _, DirectHandle<SeqString>>(self.current_part()),
                self.isolate,
            ),
            self.current_index as u32,
        )));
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
            String::write_to_flat_raw(rt::bit_cast::<usize, Tagged<String>>(string), sink as *mut u8, 0, length);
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
            String::write_to_flat_raw(special, sink as *mut u8, position, length);
        }
        // The position has 32 bits as in C++, so wrong lengths in the sandbox lead to no place outside of it.
        sink = start.wrapping_add(sink.wrapping_sub(start).wrapping_add(length as usize) as i32 as usize);
    }
    dcheck!(sink == sink_end, c"the sink is full");
}

pub unsafe fn string_builder_concat_helper_u16(
    special: Tagged<String>,
    sink: Ptr<u16>,
    fixed_array: Tagged<FixedArray>,
    array_length: u32,
) {
    let mut position: i32 = 0;
    let mut i: u32 = 0;
    while i < array_length {
        let element = fixed_array.get(i);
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
                let obj = fixed_array.get(i);
                // DCHECK(is_smi(obj));
                pos = Smi::to_int(obj);
                len = encoded_slice.wrapping_neg();
            }
            String::write_to_flat(special, sink.offset(position as isize), pos as u32, len as u32);
            position = position.wrapping_add(len);
        } else {
            let string = cast::<String, Object, _, Tagged<String>>(element);
            let element_length = string.length() as i32;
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
    one_byte: Ptr<bool>,
) -> i32 {
    let mut position: i32 = 0;
    let mut i: i32 = 0;
    while i < array_length {
        let elt = fixed_array.get(i as u32);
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
                let next_smi = fixed_array.get(i as u32);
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
            let element_length = element.length() as i32;
            increment = element_length as u32;
            if *one_byte && !element.is_one_byte_representation() {
                *one_byte.m() = false;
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
    pub unsafe fn construct_with_isolate(&self, isolate: Ptr<Isolate>, initial_capacity: u32) {
        self.m().array = <DirectHandle<FixedArray>>::from_handle(
            isolate.factory().new_fixed_array_with_holes(initial_capacity, AllocationType::Young),
        );
        self.m().length = 0;
        self.m().has_non_smi_elements = false;
        // Require a non-zero initial size. Ensures that doubling the size to
        // extend the array will work.
        rt::dcheck!(initial_capacity > 0);
    }

    pub unsafe fn construct(&self, backing_store: DirectHandle<FixedArray>) {
        self.m().array = backing_store;
        self.m().length = 0;
        self.m().has_non_smi_elements = false;
        // Require a non-zero initial size. Ensures that doubling the size to
        // extend the array will work.
        // DCHECK_GT(backing_store->ulength().value(), 0);
    }

    pub unsafe fn construct_from_isolate(&self, isolate: Ptr<Isolate>) {
        self.m().array = <DirectHandle<FixedArray>>::from_handle(isolate.factory().empty_fixed_array());
        self.m().length = 0;
        self.m().has_non_smi_elements = false;
    }

    /// Creates a FixedArrayBuilder which allocates its backing store lazily when
    /// ensure_capacity is called.
    pub unsafe fn lazy(isolate: Ptr<Isolate>) -> Self {
        rt::local!(v = Self::construct_from_isolate(isolate));
        *v
    }

    pub unsafe fn has_capacity(&self, elements: u32) -> bool {
        let length = *Ptr::to(&mut self.array.ulength()).value_move();
        let required_length = self.length.wrapping_add(elements);
        length >= required_length
    }

    pub unsafe fn ensure_capacity(&self, isolate: Ptr<Isolate>, elements: u32) {
        let length = *Ptr::to(&mut self.array.ulength()).value_move();
        let required_length = self.length.wrapping_add(elements);
        if length < required_length {
            if length == 0 {
                let initial_capacity_for_lazy: u32 = 16;
                self.m().array = <DirectHandle<FixedArray>>::from_handle(
                    isolate
                        .factory()
                        .new_fixed_array_with_holes(initial_capacity_for_lazy.max(elements), AllocationType::Young),
                );
                return;
            }
            let mut new_length = length;
            loop {
                new_length = new_length.wrapping_mul(2);
                if new_length >= required_length {
                    break;
                }
            }
            let extended_array = <DirectHandle<FixedArray>>::from_handle(
                isolate.factory().new_fixed_array_with_holes(new_length, AllocationType::Young),
            );
            <TaggedArrayBase<FixedArray, Object>>::copy_elements(
                isolate,
                extended_array.deref(),
                0,
                self.array.deref(),
                0,
                self.length,
                DEFAULT_MODE,
            );
            self.m().array = extended_array;
        }
    }

    pub unsafe fn add(&self, value: TaggedObject) {
        rt::dcheck!(!is_smi_object(value));
        self.array.set_value(self.length, value, DEFAULT_MODE);
        self.m().length = self.length.wrapping_add(1);
        self.m().has_non_smi_elements = true;
    }

    pub unsafe fn add_smi(&self, value: TaggedSmi) {
        rt::dcheck!(is_smi_smi(value));
        self.array.set(self.length, value);
        self.m().length = self.length.wrapping_add(1);
    }

    pub unsafe fn capacity(&self) -> SafeHeapObjectSize { self.array.ulength() }
}

impl ReplacementStringBuilder {
    pub unsafe fn construct(&self, heap: Ptr<Heap>, subject: DirectHandle<String>, estimated_part_count: u32) {
        self.m().heap = heap;
        self.array_builder.construct_with_isolate(Isolate::from_heap(heap), estimated_part_count);
        self.m().subject = subject;
        self.m().character_count = 0;
        self.m().is_one_byte = subject.is_one_byte_representation();
        // Require a non-zero initial size. Ensures that doubling the size to
        // extend the array will work.
        rt::dcheck!(estimated_part_count > 0);
    }

    pub unsafe fn ensure_capacity(&self, elements: u32) {
        self.array_builder.ensure_capacity(Isolate::from_heap(self.heap), elements);
    }

    pub unsafe fn add_string(&self, string: DirectHandle<String>) {
        let length = string.length();
        self.add_element(DirectHandle::from_direct_handle(string));
        if !string.is_one_byte_representation() {
            self.m().is_one_byte = false;
        }
        self.increment_character_count(length);
    }

    pub unsafe fn to_string(&self) -> MaybeDirectHandle<String> {
        let isolate = Isolate::from_heap(self.heap);
        let array_builder_len = *Ptr::to(&mut self.array_builder.length()).value_move();
        if array_builder_len == 0 {
            return MaybeDirectHandle::from_handle::<InternalizedString, _>(isolate.factory().empty_string());
        }
        let joined_string: DirectHandle<String> = if self.is_one_byte {
            let mut seq = <DirectHandle<SeqOneByteString>>::new();
            if !isolate
                .factory()
                .new_raw_one_byte_string(self.character_count, AllocationType::Young, AllocationHint::new())
                .to_direct_handle_direct_handle_ptr(seq.p())
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            let no_gc = DisallowGarbageCollection::new();
            let char_buffer = seq.get_chars(no_gc);
            string_builder_concat_helper(
                self.subject.deref(),
                char_buffer.raw(),
                self.array_builder.array().deref(),
                array_builder_len,
            );
            cast::<String, SeqOneByteString, _, DirectHandle<String>>(seq)
        } else {
            // Two-byte.
            let mut seq = <DirectHandle<SeqTwoByteString>>::new();
            if !isolate
                .factory()
                .new_raw_two_byte_string(self.character_count, AllocationType::Young, AllocationHint::new())
                .to_direct_handle_direct_handle_ptr(seq.p())
            {
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
            let no_gc = DisallowGarbageCollection::new();
            let char_buffer = seq.get_chars(no_gc);
            string_builder_concat_helper_u16(
                self.subject.deref(),
                char_buffer,
                self.array_builder.array().deref(),
                array_builder_len,
            );
            cast::<String, SeqTwoByteString, _, DirectHandle<String>>(seq)
        };
        MaybeDirectHandle::from_direct_handle(joined_string)
    }

    pub unsafe fn add_element(&self, element: DirectHandle<Object, Handle<Object>>) {
        rt::dcheck!(is_smi_object(element.deref_object()) || is_string(element.deref_object()));
        self.ensure_capacity(1);
        self.array_builder.add(element.deref_object());
    }
}

impl IncrementalStringBuilder {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().isolate = isolate;
        self.m().encoding = StringEncoding::ONE_BYTE_ENCODING;
        self.m().overflowed = false;
        self.m().part_length = Self::INITIAL_PART_LENGTH;
        self.m().current_index = 0;
        self.m().accumulator = <DirectHandle<String>>::new();
        self.m().current_part = <DirectHandle<String>>::new();
        // Create an accumulator handle starting with the empty string.
        self.m().accumulator = DirectHandle::make(
            <Tagged<String>>::from_tagged_internalized_string(ReadOnlyRoots::from_isolate(isolate).empty_string()),
            isolate,
        );
        self.m().current_part = <DirectHandle<String>>::from_handle_seq_one_byte_string(
            self.factory()
                .new_raw_one_byte_string(self.part_length as u32, AllocationType::Young, AllocationHint::new())
                .to_handle_checked(),
        );
    }

    pub unsafe fn length(&self) -> i32 { (self.accumulator.length() as i32).wrapping_add(self.current_index) }

    pub unsafe fn has_valid_current_index(&self) -> bool { self.current_index < self.part_length }

    /// Add the current part to the accumulator.
    pub unsafe fn accumulate(&self, new_part: DirectHandle<String>) {
        let new_accumulator: DirectHandle<String>;
        if self.accumulator().length().wrapping_add(new_part.length()) > String::MAX_LENGTH {
            // Set the flag and carry on. Delay throwing the exception till the end.
            new_accumulator = <DirectHandle<String>>::from_handle_internalized_string(self.factory().empty_string());
            self.m().overflowed = true;
        } else {
            new_accumulator = <DirectHandle<String>>::from_handle(
                self.factory()
                    .new_cons_string_left_handle(
                        indirect_handle_with_isolate(self.accumulator(), self.isolate),
                        indirect_handle_with_isolate(new_part, self.isolate),
                        AllocationType::Young,
                    )
                    .to_handle_checked(),
            );
        }
        self.set_accumulator(new_accumulator);
    }

    /// Finish the current part and allocate a new part.
    pub unsafe fn extend(&self) {
        // DCHECK_EQ(current_index, current_part()->length());
        self.accumulate(self.current_part());
        if self.part_length <= Self::MAX_PART_LENGTH / Self::PART_LENGTH_GROWTH_FACTOR {
            self.m().part_length = self.part_length.wrapping_mul(Self::PART_LENGTH_GROWTH_FACTOR);
        }
        let new_part: DirectHandle<String> = if matches!(self.encoding, StringEncoding::ONE_BYTE_ENCODING) {
            <DirectHandle<String>>::from_handle_seq_one_byte_string(
                self.factory()
                    .new_raw_one_byte_string(self.part_length as u32, AllocationType::Young, AllocationHint::new())
                    .to_handle_checked(),
            )
        } else {
            <DirectHandle<String>>::from_handle_seq_two_byte_string(
                self.factory()
                    .new_raw_two_byte_string(self.part_length as u32, AllocationType::Young, AllocationHint::new())
                    .to_handle_checked(),
            )
        };
        // Reuse the same handle to avoid being invalidated when exiting handle scope.
        self.set_current_part(new_part);
        self.m().current_index = 0;
    }

    pub unsafe fn finish(&self, should_throw: ShouldThrow) -> MaybeDirectHandle<String> {
        self.shrink_current_part();
        self.accumulate(self.current_part());
        if self.overflowed {
            if matches!(should_throw, ShouldThrow::ThrowOnError) {
                throw_new_error_2!(self.isolate, new_invalid_string_length_error());
            }
            return MaybeDirectHandle::new();
        }
        if self.isolate().serializer_enabled() {
            return MaybeDirectHandle::from_handle::<String, _>(
                self.factory()
                    .internalize_string_string(indirect_handle_with_isolate(self.accumulator(), self.isolate)),
            );
        }
        MaybeDirectHandle::from_direct_handle(self.accumulator())
    }

    /// Short strings can be copied directly to {current_part}.
    /// Requires the IncrementalStringBuilder to either have two byte encoding or
    /// the incoming string to have one byte representation "underneath" (The
    /// one byte check requires the string to be flat).
    pub unsafe fn can_append_by_copy(&self, string: DirectHandle<String>) -> bool {
        let representation_ok = matches!(self.encoding, StringEncoding::TWO_BYTE_ENCODING)
            || (string.is_flat() && String::is_one_byte_representation_underneath(string.deref()));
        representation_ok && self.current_part_can_fit(string.length() as i32)
    }

    pub unsafe fn append_string_by_copy(&self, string: DirectHandle<String>) {
        rt::dcheck!(self.can_append_by_copy(string));
        let no_gc = DisallowGarbageCollection::new();
        if matches!(self.encoding, StringEncoding::ONE_BYTE_ENCODING) {
            String::write_to_flat(
                string.deref(),
                cast::<SeqOneByteString, String, _, DirectHandle<SeqOneByteString>>(self.current_part())
                    .get_chars(no_gc)
                    .offset(self.current_index as isize),
                0,
                string.length(),
            );
        } else {
            String::write_to_flat(
                string.deref(),
                cast::<SeqTwoByteString, String, _, DirectHandle<SeqTwoByteString>>(self.current_part())
                    .get_chars(no_gc)
                    .offset(self.current_index as isize),
                0,
                string.length(),
            );
        }
        self.m().current_index = self.current_index.wrapping_add(string.length() as i32);
        rt::dcheck!(self.current_index <= self.part_length);
        if self.current_index == self.part_length {
            self.extend();
        }
    }

    pub unsafe fn append_string_string(&self, string: DirectHandle<String>) {
        if self.can_append_by_copy(string) {
            self.append_string_by_copy(string);
            return;
        }
        self.shrink_current_part();
        self.m().part_length = Self::INITIAL_PART_LENGTH; // Allocate conservatively.
        self.extend(); // Attach current part and allocate new part.
        self.accumulate(string);
    }

    /// Appends {string} if its length is less than {max_length}, otherwise
    /// appends that prefix plus "<...>". Useful for error messages.
    pub unsafe fn append_string_capped(&self, mut string: DirectHandle<String>, max_length: u32) {
        if string.length() <= max_length {
            self.append_string_string(string);
            return;
        }
        string =
            <DirectHandle<String>>::from_handle(self.isolate.factory().new_proper_sub_string(string, 0, max_length));
        self.append_string_string(string);
        self.append_c_string_literal::<6, 6>(Ptr::new(rt::literal(b"<...>\0")));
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
    // Not from the end: behind the last object of the cage begin the next 4 GB.
    let cage = elements & CAGE;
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
