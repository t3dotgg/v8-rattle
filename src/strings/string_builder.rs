// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/string-builder-inl.h, src/strings/string-builder.cc, src/strings/string-builder.h

use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bit_field::{BitField_i32_0_11, BitField_i32_11_19, base_kShift_185f4, base_kShift_59609};
use crate::src::base::logging::dcheck;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::base_ArrayVector_T_243_ac2ff;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{AllocationHint, ShouldThrow, allocation_type, kMaxInt, kThrowOnError};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, indirect_handle_Isolate_ptr};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap::Heap;
use crate::src::numbers::conversions::IntToStringView;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_cef79, internal_Cast_T_SourceLocation_520_d1ea1,
    internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::{CAGE, FIRST, IsString, TAG, object_at, type_of, word};
use crate::src::objects::instance_type::{kConsStringTag, kSlicedStringTag, kStringRepresentationMask, kThinStringTag};
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::objects::{Object, is_sequential_one_byte, usual_characters};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    ConsString, InternalizedString, SeqOneByteString, SeqString, SeqTwoByteString, SlicedString, String_,
    String__Encoding, ThinString,
};
use crate::src::objects::tagged::{Tagged_Object, Tagged_Smi, internal_Tagged_c3d49};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::utils::memcopy::{BLOCK, copy_block, is_on_one_page};
use rt::offset_of;

impl ReplacementStringBuilder {
    /// Caution: Callers must ensure the builder has enough capacity.
    #[inline]
    pub unsafe fn AddSubjectSlice_FixedArrayBuilder_ptr(builder: *mut FixedArrayBuilder, from: i32, to: i32) {
        let length = to.wrapping_sub(from);
        if BitField_i32_0_11::base_is_valid_i32_66427::<{ BitField_i32_0_11::base_kMax_4ef19 }>(length)
            && BitField_i32_11_19::base_is_valid_i32_66427::<{ BitField_i32_11_19::base_kMax_f5b39 }>(from)
        {
            let encoded_slice = (BitField_i32_0_11::base_encode_i32_4bdc3::<
                { BitField_i32_0_11::base_kMax_4ef19 },
                { base_kShift_185f4 },
            >(length)
                | BitField_i32_11_19::base_encode_i32_4bdc3::<
                    { BitField_i32_11_19::base_kMax_f5b39 },
                    { base_kShift_59609 },
                >(from)) as i32;
            FixedArrayBuilder::Add(builder, Smi::FromInt(encoded_slice));
        } else {
            // Otherwise encode as two smis.
            FixedArrayBuilder::Add(builder, Smi::FromInt(length.wrapping_neg()));
            FixedArrayBuilder::Add(builder, Smi::FromInt(from));
        }
    }

    #[inline]
    pub unsafe fn AddSubjectSlice(this: *mut Self, from: i32, to: i32) {
        Self::EnsureCapacity(this, 2); // Subject slices are encoded with up to two smis.
        Self::AddSubjectSlice_FixedArrayBuilder_ptr(&raw mut (*this).array_builder_, from, to);
        Self::IncrementCharacterCount(this, to.wrapping_sub(from) as u32);
    }
}

impl IncrementalStringBuilder {
    #[inline(always)]
    pub unsafe fn Append<DestChar: Copy>(this: *mut Self, c: i8) {
        if size_of::<DestChar>() == 1 {
            SeqOneByteString::SeqOneByteStringSet(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqOneByteString>(
                    (*this).current_part_.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                {
                    let v_1 = (*this).current_index_;
                    (*this).current_index_ = v_1.wrapping_add(1);
                    v_1
                } as u32,
                c as u16,
            );
        } else {
            SeqTwoByteString::SeqTwoByteStringSet(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqTwoByteString>(
                    (*this).current_part_.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                {
                    let v_2 = (*this).current_index_;
                    (*this).current_index_ = v_2.wrapping_add(1);
                    v_2
                } as u32,
                c as u16,
            );
        }
        if (*this).current_index_ == (*this).part_length_ {
            Self::Extend(this);
        }
    }

    #[inline(always)]
    pub unsafe fn Append_u8<DestChar: Copy>(this: *mut Self, c: u8) {
        if size_of::<DestChar>() == 1 {
            SeqOneByteString::SeqOneByteStringSet(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqOneByteString>(
                    (*this).current_part_.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                {
                    let v_1 = (*this).current_index_;
                    (*this).current_index_ = v_1.wrapping_add(1);
                    v_1
                } as u32,
                c as u16,
            );
        } else {
            SeqTwoByteString::SeqTwoByteStringSet(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqTwoByteString>(
                    (*this).current_part_.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                {
                    let v_2 = (*this).current_index_;
                    (*this).current_index_ = v_2.wrapping_add(1);
                    v_2
                } as u32,
                c as u16,
            );
        }
        if (*this).current_index_ == (*this).part_length_ {
            Self::Extend(this);
        }
    }

    #[inline(always)]
    pub unsafe fn AppendCStringLiteral<const N: usize, const N_2: i32>(this: *mut Self, literal: *const [i8; N]) {
        // Note that the literal contains the zero char.
        let length: i32 = N_2 - 1;
        if length == 1 {
            Self::AppendCharacter(this, (*literal)[0] as u8);
            return;
        }
        if (*this).encoding_ == String_::ONE_BYTE_ENCODING && Self::CurrentPartCanFit(this, N_2) {
            let chars = literal as *const u8;
            SeqOneByteString::SeqOneByteStringSetChars(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqOneByteString>(
                    (*this).current_part_.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                (*this).current_index_ as u32,
                chars,
                length as u32,
            );
            (*this).current_index_ = (*this).current_index_.wrapping_add(length);
            if (*this).current_index_ == (*this).part_length_ {
                Self::Extend(this);
            }
            return;
        }
        Self::AppendCString_i8(this, literal as *const i8);
    }

    #[inline(always)]
    pub unsafe fn Append_const_u16_const_u16(this: *mut Self, c: u16) {
        if size_of::<u16>() == 1 {
            SeqOneByteString::SeqOneByteStringSet(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqOneByteString>(
                    (*this).current_part_.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                {
                    let v_1 = (*this).current_index_;
                    (*this).current_index_ = v_1.wrapping_add(1);
                    v_1
                } as u32,
                c,
            );
        } else {
            SeqTwoByteString::SeqTwoByteStringSet(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqTwoByteString>(
                    (*this).current_part_.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                {
                    let v_2 = (*this).current_index_;
                    (*this).current_index_ = v_2.wrapping_add(1);
                    v_2
                } as u32,
                c,
            );
        }
        if (*this).current_index_ == (*this).part_length_ {
            Self::Extend(this);
        }
    }

    #[inline(always)]
    pub unsafe fn AppendCharacter(this: *mut Self, c: u8) {
        if (*this).encoding_ == String_::ONE_BYTE_ENCODING {
            Self::Append_u8::<u8>(this, c);
        } else {
            Self::Append_u8::<u16>(this, c);
        }
    }

    #[inline(always)]
    pub unsafe fn AppendCString_i8(this: *mut Self, mut s: *const i8) {
        if (*this).encoding_ == String_::ONE_BYTE_ENCODING {
            while *s != 0 {
                Self::Append::<u8>(this, *s);
                s = s.add(1);
            }
        } else {
            while *s != 0 {
                Self::Append::<u16>(this, *s);
                s = s.add(1);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn AppendString(this: *mut Self, str_: basic_string_view<i8, char_traits_i8>) {
        let length = str_.length() as u32;
        if (*this).encoding_ == String_::ONE_BYTE_ENCODING && Self::CurrentPartCanFit(this, length as i32) {
            SeqOneByteString::SeqOneByteStringSetChars(
                internal_Cast_T_SourceLocation_520_d1ea1::<String_, SeqOneByteString>(
                    (*this).current_part_.internal_op_deref_const_6bcd5(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                (*this).current_index_ as u32,
                str_.data() as *const u8,
                length,
            );
            (*this).current_index_ = (*this).current_index_.wrapping_add(str_.length() as i32);
            if (*this).current_index_ == (*this).part_length_ {
                Self::Extend(this);
            }
        } else {
            for i in 0..str_.length() {
                Self::AppendCharacter(this, *str_.op_index(i) as u8);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn AppendInt(this: *mut Self, i: i32) {
        rt::local!(buffer, [i8; Self::kIntToStringViewBufferSize as usize]);
        let str_ = IntToStringView(i, base_ArrayVector_T_243_ac2ff::<i8, 11>(buffer));
        Self::AppendString(this, str_);
    }

    /// Change encoding to two-byte.
    #[inline(always)]
    pub unsafe fn ChangeEncoding(this: *mut Self) {
        Self::ShrinkCurrentPart(this);
        (*this).encoding_ = String_::TWO_BYTE_ENCODING;
        Self::Extend(this);
    }

    #[inline(always)]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory { Isolate::factory((*this).isolate_) }

    /// Shrink current part to the right size.
    #[inline(always)]
    pub unsafe fn ShrinkCurrentPart(this: *mut Self) {
        Self::set_current_part(
            this,
            DirectHandle::<String_>::internal_new_T_674_f08ef(SeqString::Truncate(
                (*this).isolate_,
                indirect_handle_Isolate_ptr::<SeqString>(
                    internal_Cast_T_SourceLocation_520_cef79::<String_, SeqString>(
                        Self::current_part(this),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    (*this).isolate_,
                ),
                (*this).current_index_ as u32,
            )),
        );
    }
}

pub unsafe fn StringBuilderConcatHelper_u8(
    special: internal_Tagged_c3d49<String_>,
    sink: *mut u8,
    fixed_array: internal_Tagged_c3d49<FixedArray>,
    array_length: u32,
) {
    let array = rt::bit_cast::<_, usize>(fixed_array);
    let cage = array & CAGE;
    let subject = characters_of(rt::bit_cast::<_, usize>(special));
    // The sink is always the start of a string that was made for this text, so its length stands before it.
    let sink_end = (sink as usize).wrapping_add(*sink.cast::<u32>().wrapping_sub(1) as usize);
    dcheck!(is_sequential_one_byte((sink as usize).wrapping_sub(CHARS - TAG)), c"the sink is a string's");
    let mut sink = sink as usize;
    let mut element = array.wrapping_add(FIRST - TAG);
    let end = element.wrapping_add((array_length as usize).wrapping_mul(4));
    loop {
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
            String_::WriteToFlat_u8(
                rt::bit_cast::<usize, internal_Tagged_c3d49<String_>>(string),
                sink as *mut u8,
                0,
                length,
            );
        } else {
            // Position and length are encoded in one Smi, or in two of which the first one is negative.
            let slice = value as i32 >> 1;
            let position;
            if slice > 0 {
                position = BitField_i32_11_19::base_decode_u32_94e85::<
                    { BitField_i32_11_19::base_kMask_cd29d },
                    { base_kShift_59609 },
                >(slice as u32) as u32;
                length = BitField_i32_0_11::base_decode_u32_94e85::<
                    { BitField_i32_0_11::base_kMask_3b058 },
                    { base_kShift_185f4 },
                >(slice as u32) as u32;
            } else {
                position = (*(element as *const u32) as i32 >> 1) as u32;
                length = slice.wrapping_neg() as u32;
                element = element.wrapping_add(4);
            }
            String_::WriteToFlat_u8(special, sink as *mut u8, position, length);
        }
        sink = sink.wrapping_add(length as usize);
    }
    dcheck!(sink == sink_end, c"the sink is full");
}

pub unsafe fn StringBuilderConcatHelper_u16(
    special: internal_Tagged_c3d49<String_>,
    sink: *mut u16,
    fixed_array: internal_Tagged_c3d49<FixedArray>,
    array_length: u32,
) {
    let mut position: i32 = 0;
    let mut i: u32 = 0;
    while i < array_length {
        let element = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            fixed_array.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            i,
        );
        if IsSmi_Tagged_Object(element) {
            // Smi encoding of position and length.
            let encoded_slice = Smi::ToInt(element);
            let pos: i32;
            let len: i32;
            if encoded_slice > 0 {
                // Position and length encoded in one smi.
                pos = BitField_i32_11_19::base_decode_u32_94e85::<
                    { BitField_i32_11_19::base_kMask_cd29d },
                    { base_kShift_59609 },
                >(encoded_slice as u32);
                len = BitField_i32_0_11::base_decode_u32_94e85::<
                    { BitField_i32_0_11::base_kMask_3b058 },
                    { base_kShift_185f4 },
                >(encoded_slice as u32);
            } else {
                // Position and length encoded in two smis.
                i += 1;
                let obj = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    fixed_array.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i,
                );
                pos = Smi::ToInt(obj);
                len = encoded_slice.wrapping_neg();
            }
            String_::WriteToFlat_u16(special, sink.offset(position as isize), pos as u32, len as u32);
            position = position.wrapping_add(len);
        } else {
            let string = internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(
                element,
                SourceLocation::CurrentIfDebug(),
            );
            let element_length = String_::length(string.op_arrow()) as i32;
            String_::WriteToFlat_u16(string, sink.offset(position as isize), 0, element_length as u32);
            position = position.wrapping_add(element_length);
        }
        i = i.wrapping_add(1);
    }
}

/// Returns the result length of the concatenation.
/// On illegal argument, -1 is returned.
pub unsafe fn StringBuilderConcatLength(
    special_length: i32,
    fixed_array: internal_Tagged_c3d49<FixedArray>,
    array_length: i32,
    one_byte: *mut bool,
) -> i32 {
    let mut position: i32 = 0;
    let mut i: i32 = 0;
    while i < array_length {
        let elt = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            fixed_array.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
            i as u32,
        );
        let increment: u32;
        if IsSmi_Tagged_Object(elt) {
            // Smi encoding of position and length.
            let smi_value = Smi::ToInt(elt);
            let pos: i32;
            let len: i32;
            if smi_value > 0 {
                // Position and length encoded in one smi.
                pos = BitField_i32_11_19::base_decode_u32_94e85::<
                    { BitField_i32_11_19::base_kMask_cd29d },
                    { base_kShift_59609 },
                >(smi_value as u32);
                len = BitField_i32_0_11::base_decode_u32_94e85::<
                    { BitField_i32_0_11::base_kMask_3b058 },
                    { base_kShift_185f4 },
                >(smi_value as u32);
            } else {
                // Position and length encoded in two smis.
                len = smi_value.wrapping_neg();
                // Get the position and check that it is a positive smi.
                i += 1;
                if i >= array_length {
                    return -1;
                }
                let next_smi = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    fixed_array.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    i as u32,
                );
                if !IsSmi_Tagged_Object(next_smi) {
                    return -1;
                }
                pos = Smi::ToInt(next_smi);
                if pos < 0 {
                    return -1;
                }
            }
            if pos > special_length || len > special_length.wrapping_sub(pos) {
                return -1;
            }
            increment = len as u32;
        } else if IsString(elt) {
            let element =
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(elt, SourceLocation::CurrentIfDebug());
            let element_length = String_::length(element.op_arrow()) as i32;
            increment = element_length as u32;
            if *one_byte && !String_::IsOneByteRepresentation(element.op_arrow()) {
                *one_byte = false;
            }
        } else {
            return -1;
        }
        if increment > String_::kMaxLength.wrapping_sub(position as u32) {
            // Provoke throw on allocation.
            return kMaxInt;
        }
        position = position.wrapping_add(increment as i32);
        i = i.wrapping_add(1);
    }
    position
}

impl FixedArrayBuilder {
    pub unsafe fn ctor_u32(this: *mut Self, isolate: *mut Isolate, initial_capacity: u32) {
        (*this).array_ = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                initial_capacity,
                allocation_type::kYoung,
            ),
        );
        (*this).length_ = 0;
        (*this).has_non_smi_elements_ = false;
        // Require a non-zero initial size. Ensures that doubling the size to
        // extend the array will work.
    }

    pub unsafe fn ctor_DirectHandle_FixedArray(this: *mut Self, backing_store: DirectHandle<FixedArray>) {
        (*this).array_ = backing_store;
        (*this).length_ = 0;
        (*this).has_non_smi_elements_ = false;
        // Require a non-zero initial size. Ensures that doubling the size to
        // extend the array will work.
    }

    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).array_ = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_empty_fixed_array_fccb0(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>
            ),
        );
        (*this).length_ = 0;
        (*this).has_non_smi_elements_ = false;
    }

    /// Creates a FixedArrayBuilder which allocates its backing store lazily when
    /// EnsureCapacity is called.
    pub unsafe fn Lazy(isolate: *mut Isolate) -> Self {
        rt::local!(v_1, Self);
        Self::ctor(v_1, isolate);
        *v_1
    }

    pub unsafe fn HasCapacity(this: *mut Self, elements: u32) -> bool {
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            (*this).array_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let required_length = (*this).length_.wrapping_add(elements);
        length >= required_length
    }

    pub unsafe fn EnsureCapacity(this: *mut Self, isolate: *mut Isolate, elements: u32) {
        let length = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
            (*this).array_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase,
        ));
        let required_length = (*this).length_.wrapping_add(elements);
        if length < required_length {
            if length == 0 {
                let kInitialCapacityForLazy: u32 = 16;
                (*this).array_ = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                    FactoryBase::<Factory>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        kInitialCapacityForLazy.max(elements),
                        allocation_type::kYoung,
                    ),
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
            let extended_array = DirectHandle::<FixedArray>::internal_new_T_674_f08ef(
                FactoryBase::<Factory>::internal_NewFixedArrayWithHoles_u32_AllocationType_83282(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                    new_length,
                    allocation_type::kYoung,
                ),
            );
            <TaggedArrayBase<FixedArray, Object>>::CopyElements_Tagged_FixedArray(
                isolate,
                extended_array.internal_op_deref_const_6bcd5(),
                0,
                (*this).array_.internal_op_deref_const_6bcd5(),
                0,
                (*this).length_,
                kDefaultMode,
            );
            (*this).array_ = extended_array;
        }
    }

    pub unsafe fn Add_Tagged_Object(this: *mut Self, value: Tagged_Object) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            (*this).array_.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase<FixedArray, Object>,
            (*this).length_,
            value,
            kDefaultMode,
        );
        (*this).length_ = (*this).length_.wrapping_add(1);
        (*this).has_non_smi_elements_ = true;
    }

    pub unsafe fn Add(this: *mut Self, value: Tagged_Smi) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            (*this).array_.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut TaggedArrayBase<FixedArray, Object>,
            (*this).length_,
            value,
        );
        (*this).length_ = (*this).length_.wrapping_add(1);
    }

    pub unsafe fn capacity(this: *mut Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        FixedArrayBase::ulength(
            (*this).array_.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const FixedArrayBase
        )
    }
}

impl ReplacementStringBuilder {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, subject: DirectHandle<String_>, estimated_part_count: u32) {
        (*this).heap_ = heap;
        FixedArrayBuilder::ctor_u32(&raw mut (*this).array_builder_, Isolate::FromHeap(heap), estimated_part_count);
        (*this).subject_ = subject;
        (*this).character_count_ = 0;
        (*this).is_one_byte_ =
            String_::IsOneByteRepresentation(subject.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        // Require a non-zero initial size. Ensures that doubling the size to
        // extend the array will work.
    }

    pub unsafe fn EnsureCapacity(this: *mut Self, elements: u32) {
        FixedArrayBuilder::EnsureCapacity(&raw mut (*this).array_builder_, Isolate::FromHeap((*this).heap_), elements);
    }

    pub unsafe fn AddString(this: *mut Self, string: DirectHandle<String_>) {
        let length = String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        Self::AddElement(this, DirectHandle::<Object>::new_T_669::<String_>(string));
        if !String_::IsOneByteRepresentation(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            (*this).is_one_byte_ = false;
        }
        Self::IncrementCharacterCount(this, length);
    }

    pub unsafe fn ToString(this: *mut Self) -> MaybeDirectHandle<String_> {
        let isolate = Isolate::FromHeap((*this).heap_);
        let array_builder_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
            &mut FixedArrayBuilder::length(&raw mut (*this).array_builder_),
        );
        if array_builder_len == 0 {
            return MaybeDirectHandle::<String_>::new_T_263::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(
                    Isolate::factory(isolate) as *mut FactoryBase<Factory>
                ),
            );
        }
        let joined_string: DirectHandle<String_> = if (*this).is_one_byte_ {
            let mut seq = DirectHandle::<SeqOneByteString>::new();
            if !FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                (*this).character_count_,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .internal_To_T_const_85_50569(&raw mut seq)
            {
                return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
            }
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let char_buffer =
                SeqOneByteString::GetChars(seq.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc);
            StringBuilderConcatHelper_u8(
                (*this).subject_.internal_op_deref_const_6bcd5(),
                char_buffer,
                FixedArrayBuilder::array(&raw mut (*this).array_builder_).internal_op_deref_const_6bcd5(),
                array_builder_len,
            );
            internal_Cast_T_SourceLocation_520_cef79::<SeqOneByteString, String_>(seq, SourceLocation::CurrentIfDebug())
        } else {
            // Two-byte.
            let mut seq = DirectHandle::<SeqTwoByteString>::new();
            if !FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                (*this).character_count_,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .internal_To_T_const_85_50569(&raw mut seq)
            {
                return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
            }
            let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
            let char_buffer =
                SeqTwoByteString::GetChars(seq.op_arrow().internal_op_arrow_const_e867b().op_arrow(), no_gc);
            StringBuilderConcatHelper_u16(
                (*this).subject_.internal_op_deref_const_6bcd5(),
                char_buffer,
                FixedArrayBuilder::array(&raw mut (*this).array_builder_).internal_op_deref_const_6bcd5(),
                array_builder_len,
            );
            internal_Cast_T_SourceLocation_520_cef79::<SeqTwoByteString, String_>(seq, SourceLocation::CurrentIfDebug())
        };
        MaybeDirectHandle::<String_>::new_T_259::<String_>(joined_string)
    }

    pub unsafe fn AddElement(this: *mut Self, element: DirectHandle<Object>) {
        Self::EnsureCapacity(this, 1);
        FixedArrayBuilder::Add_Tagged_Object(&raw mut (*this).array_builder_, element.internal_op_deref_const_1a7e3());
    }
}

impl IncrementalStringBuilder {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).encoding_ = String_::ONE_BYTE_ENCODING;
        (*this).overflowed_ = false;
        (*this).part_length_ = Self::kInitialPartLength;
        (*this).current_index_ = 0;
        (*this).accumulator_ = DirectHandle::<String_>::new();
        (*this).current_part_ = DirectHandle::<String_>::new();
        // Create an accumulator handle starting with the empty string.
        (*this).accumulator_ = DirectHandle::<String_>::New(
            <internal_Tagged_c3d49<String_>>::internal_new_T_768_ad19d::<InternalizedString>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string(),
            ),
            isolate,
        );
        (*this).current_part_ = DirectHandle::<String_>::internal_new_T_674_84c5b::<SeqOneByteString>(
            FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                Self::factory(this) as *mut FactoryBase<Factory>,
                (*this).part_length_ as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked(),
        );
    }

    pub unsafe fn Length(this: *const Self) -> i32 {
        (String_::length((*this).accumulator_.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32)
            .wrapping_add((*this).current_index_)
    }

    pub unsafe fn HasValidCurrentIndex(this: *const Self) -> bool { (*this).current_index_ < (*this).part_length_ }

    /// Add the current part to the accumulator.
    pub unsafe fn Accumulate(this: *mut Self, new_part: DirectHandle<String_>) {
        let new_accumulator: DirectHandle<String_>;
        if String_::length(Self::accumulator(this).op_arrow().internal_op_arrow_const_e867b().op_arrow())
            .wrapping_add(String_::length(new_part.op_arrow().internal_op_arrow_const_e867b().op_arrow()))
            > String_::kMaxLength
        {
            // Set the flag and carry on. Delay throwing the exception till the end.
            new_accumulator = DirectHandle::<String_>::internal_new_T_674_84c5b::<InternalizedString>(
                FactoryBase::<Factory>::internal_empty_string_2ea47(Self::factory(this) as *mut FactoryBase<Factory>),
            );
            (*this).overflowed_ = true;
        } else {
            new_accumulator = DirectHandle::<String_>::internal_new_T_674_f08ef(FactoryBase::<Factory>::internal_NewConsString_Handle_Handle_String__Handle_String__AllocationType_81_5233d(Self::factory(this) as *mut FactoryBase<Factory>, indirect_handle_Isolate_ptr::<String_>(Self::accumulator(this), (*this).isolate_), indirect_handle_Isolate_ptr::<String_>(new_part, (*this).isolate_), allocation_type::kYoung).ToHandleChecked());
        }
        Self::set_accumulator(this, new_accumulator);
    }

    /// Finish the current part and allocate a new part.
    pub unsafe fn Extend(this: *mut Self) {
        Self::Accumulate(this, Self::current_part(this));
        if (*this).part_length_ <= Self::kMaxPartLength / Self::kPartLengthGrowthFactor {
            (*this).part_length_ = (*this).part_length_.wrapping_mul(Self::kPartLengthGrowthFactor);
        }
        let new_part: DirectHandle<String_> = if (*this).encoding_ == String_::ONE_BYTE_ENCODING {
            DirectHandle::<String_>::internal_new_T_674_84c5b::<SeqOneByteString>(
                FactoryBase::<Factory>::internal_NewRawOneByteString_u32_AllocationType_AllocationHint_1e98a(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    (*this).part_length_ as u32,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                )
                .ToHandleChecked(),
            )
        } else {
            DirectHandle::<String_>::internal_new_T_674_84c5b::<SeqTwoByteString>(
                FactoryBase::<Factory>::internal_NewRawTwoByteString_u32_AllocationType_AllocationHint_2cbcf(
                    Self::factory(this) as *mut FactoryBase<Factory>,
                    (*this).part_length_ as u32,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                )
                .ToHandleChecked(),
            )
        };
        // Reuse the same handle to avoid being invalidated when exiting handle scope.
        Self::set_current_part(this, new_part);
        (*this).current_index_ = 0;
    }

    pub unsafe fn Finish(this: *mut Self, should_throw: ShouldThrow) -> MaybeDirectHandle<String_> {
        Self::ShrinkCurrentPart(this);
        Self::Accumulate(this, Self::current_part(this));
        if (*this).overflowed_ {
            if should_throw == kThrowOnError {
                let isolate = (*this).isolate_;
                Isolate::Throw(
                    isolate,
                    Factory::NewInvalidStringLengthError(Isolate::factory(isolate)).internal_op_deref_const_1a7e3(),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::<String_>::new_NullMaybeType(kNullMaybe);
            }
            return MaybeDirectHandle::<String_>::new();
        }
        if Isolate::serializer_enabled(Self::isolate(this)) {
            return MaybeDirectHandle::<String_>::new_T_263::<String_>(Factory::InternalizeString_String_(
                Self::factory(this),
                indirect_handle_Isolate_ptr::<String_>(Self::accumulator(this), (*this).isolate_),
            ));
        }
        MaybeDirectHandle::<String_>::new_T_259::<String_>(Self::accumulator(this))
    }

    /// Short strings can be copied directly to {current_part_}.
    /// Requires the IncrementalStringBuilder to either have two byte encoding or
    /// the incoming string to have one byte representation "underneath" (The
    /// one byte check requires the string to be flat).
    pub unsafe fn CanAppendByCopy(this: *mut Self, string: DirectHandle<String_>) -> bool {
        let representation_ok = (*this).encoding_ == String_::TWO_BYTE_ENCODING
            || (String_::IsFlat(string.op_arrow().internal_op_arrow_const_e867b().op_arrow())
                && String_::IsOneByteRepresentationUnderneath(string.internal_op_deref_const_6bcd5()));
        representation_ok
            && Self::CurrentPartCanFit(
                this,
                String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32,
            )
    }

    pub unsafe fn AppendStringByCopy(this: *mut Self, string: DirectHandle<String_>) {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        if (*this).encoding_ == String_::ONE_BYTE_ENCODING {
            String_::WriteToFlat_u8(
                string.internal_op_deref_const_6bcd5(),
                SeqOneByteString::GetChars(
                    internal_Cast_T_SourceLocation_520_cef79::<String_, SeqOneByteString>(
                        Self::current_part(this),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                    no_gc,
                )
                .offset((*this).current_index_ as isize),
                0,
                String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
        } else {
            String_::WriteToFlat_u16(
                string.internal_op_deref_const_6bcd5(),
                SeqTwoByteString::GetChars(
                    internal_Cast_T_SourceLocation_520_cef79::<String_, SeqTwoByteString>(
                        Self::current_part(this),
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow()
                    .internal_op_arrow_const_e867b()
                    .op_arrow(),
                    no_gc,
                )
                .offset((*this).current_index_ as isize),
                0,
                String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
        }
        (*this).current_index_ = (*this)
            .current_index_
            .wrapping_add(String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32);
        if (*this).current_index_ == (*this).part_length_ {
            Self::Extend(this);
        }
    }

    pub unsafe fn AppendString_DirectHandle_String_(this: *mut Self, string: DirectHandle<String_>) {
        if Self::CanAppendByCopy(this, string) {
            Self::AppendStringByCopy(this, string);
            return;
        }
        Self::ShrinkCurrentPart(this);
        (*this).part_length_ = Self::kInitialPartLength; // Allocate conservatively.
        Self::Extend(this); // Attach current part and allocate new part.
        Self::Accumulate(this, string);
    }

    /// Appends {string} if its length is less than {max_length}, otherwise
    /// appends that prefix plus "<...>". Useful for error messages.
    pub unsafe fn AppendStringCapped(this: *mut Self, mut string: DirectHandle<String_>, max_length: u32) {
        if String_::length(string.op_arrow().internal_op_arrow_const_e867b().op_arrow()) <= max_length {
            Self::AppendString_DirectHandle_String_(this, string);
            return;
        }
        string = DirectHandle::<String_>::internal_new_T_674_f08ef(Factory::NewProperSubString(
            Isolate::factory((*this).isolate_),
            string,
            0,
            max_length,
        ));
        Self::AppendString_DirectHandle_String_(this, string);
        Self::AppendCStringLiteral::<6, 6>(this, rt::literal(b"<...>\0"));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayBuilder {
    pub array_: DirectHandle<FixedArray>,
    pub length_: u32,
    pub has_non_smi_elements_: bool,
}

impl FixedArrayBuilder {
    #[inline]
    pub unsafe fn array(this: *mut Self) -> DirectHandle<FixedArray> { (*this).array_ }

    /// The functions return an alias instead of uint32_t to force appropriate
    /// conversions at the callsites.
    #[inline]
    pub unsafe fn length(this: *mut Self) -> StrongAlias<HeapObjectSizeTag, u32> {
        StrongAlias::<HeapObjectSizeTag, u32>::base_new_T_feac3((*this).length_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReplacementStringBuilder {
    pub heap_: *mut Heap,
    pub array_builder_: FixedArrayBuilder,
    pub subject_: DirectHandle<String_>,
    pub character_count_: u32,
    pub is_one_byte_: bool,
}

impl ReplacementStringBuilder {
    #[inline]
    pub unsafe fn IncrementCharacterCount(this: *mut Self, by: u32) {
        if (*this).character_count_ > String_::kMaxLength.wrapping_sub(by) {
            const { assert!(String_::kMaxLength < kMaxInt as u32) };
            (*this).character_count_ = kMaxInt as u32;
        } else {
            (*this).character_count_ = (*this).character_count_.wrapping_add(by);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IncrementalStringBuilder {
    pub isolate_: *mut Isolate,
    pub encoding_: String__Encoding,
    pub overflowed_: bool,
    pub part_length_: i32,
    pub current_index_: i32,
    pub accumulator_: DirectHandle<String_>,
    pub current_part_: DirectHandle<String_>,
}

impl IncrementalStringBuilder {
    #[inline(always)]
    pub unsafe fn CurrentPartCanFit(this: *mut Self, length: i32) -> bool {
        (*this).part_length_.wrapping_sub((*this).current_index_) > length
    }

    #[inline(always)]
    pub unsafe fn HasOverflowed(this: *const Self) -> bool { (*this).overflowed_ }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }

    #[inline(always)]
    pub unsafe fn accumulator(this: *mut Self) -> DirectHandle<String_> { (*this).accumulator_ }

    #[inline(always)]
    pub unsafe fn set_accumulator(this: *mut Self, string: DirectHandle<String_>) {
        DirectHandle::<String_>::SetValue(&raw mut (*this).accumulator_, string.internal_op_deref_const_6bcd5());
    }

    #[inline(always)]
    pub unsafe fn current_part(this: *mut Self) -> DirectHandle<String_> { (*this).current_part_ }

    #[inline(always)]
    pub unsafe fn set_current_part(this: *mut Self, string: DirectHandle<String_>) {
        DirectHandle::<String_>::SetValue(&raw mut (*this).current_part_, string.internal_op_deref_const_6bcd5());
    }

    pub const kInitialPartLength: i32 = 32;

    pub const kMaxPartLength: i32 = 16 * 1024;

    pub const kPartLengthGrowthFactor: i32 = 2;

    /// sizeof(string) includes \0.
    pub const kIntToStringViewBufferSize: i32 = (size_of::<[i8; 12]>() - 1) as i32;
}

const STRING_LENGTH: usize = core::mem::offset_of!(String_, length_);

const CHARS: usize = core::mem::offset_of!(SeqOneByteString, flexible_array_member_data_);

/// The characters of a string if they are one-byte and in the heap, also those of what a slice is a part of, or 0.
unsafe fn characters_of(string: usize) -> usize {
    let (mut string, mut offset) = (string, 0);
    for _ in 0..3 {
        if is_sequential_one_byte(string) {
            return string.wrapping_add(CHARS - TAG).wrapping_add(offset);
        }
        let shape = type_of(string) & kStringRepresentationMask as u32;
        if shape == kSlicedStringTag as u32 {
            offset = (word(string, core::mem::offset_of!(SlicedString, offset_)) >> 1) as usize;
            string = object_at(string, core::mem::offset_of!(SlicedString, parent_));
        } else if shape == kThinStringTag as u32 {
            string = object_at(string, core::mem::offset_of!(ThinString, actual_));
        } else if shape == kConsStringTag as u32
            && word(object_at(string, core::mem::offset_of!(ConsString, second_)), STRING_LENGTH) == 0
        {
            string = object_at(string, core::mem::offset_of!(ConsString, first_));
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
            chars = subject.wrapping_add(BitField_i32_11_19::base_decode_u32_94e85::<
                { BitField_i32_11_19::base_kMask_cd29d },
                { base_kShift_59609 },
            >(slice as u32) as usize);
            length = BitField_i32_0_11::base_decode_u32_94e85::<
                { BitField_i32_0_11::base_kMask_3b058 },
                { base_kShift_185f4 },
            >(slice as u32) as usize;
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

const kChecked: () = assert!(CHARS == STRING_LENGTH + 4);
