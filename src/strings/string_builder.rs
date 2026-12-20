// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/string-builder-inl.h, src/strings/string-builder.cc, src/strings/string-builder.h

use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::string_view::string_view;
use crate::src::base::bit_field::{BitField_i32_0_11, BitField_i32_11_19};
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::base::vector::ArrayVector_i8_11;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, ShouldThrow, allocation_type, kMaxInt, kThrowOnError};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_FixedArray, DirectHandle_Object, DirectHandle_SeqOneByteString, DirectHandle_SeqTwoByteString,
    DirectHandle_String_, indirect_handle_SeqString, indirect_handle_String__Isolate_ptr,
};
use crate::src::handles::maybe_handles::MaybeDirectHandle_String_;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap::Heap;
use crate::src::numbers::conversions::IntToStringView;
use crate::src::objects::casting::{
    Cast_SeqOneByteString_20ca, Cast_SeqOneByteString_String__Tagged, Cast_SeqString_String__DirectHandle,
    Cast_SeqTwoByteString_String__Tagged, Cast_SeqTwoByteString_c239, Cast_String__6423, Cast_String__Object_Tagged,
    Cast_String__c411,
};
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::heap_object::IsString;
use crate::src::objects::object_predicates::IsSmi_Tagged_Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{SeqOneByteString, SeqString, SeqTwoByteString, String_, String__Encoding};
use crate::src::objects::tagged::{Tagged_FixedArray, Tagged_Object, Tagged_Smi, Tagged_String_};
use crate::src::roots::roots::ReadOnlyRoots;

impl ReplacementStringBuilder {
    // static
    #[inline]
    pub unsafe fn AddSubjectSlice_FixedArrayBuilder_ptr(builder: *mut FixedArrayBuilder, from: i32, to: i32) {
        let length: i32 = to.wrapping_sub(from);
        if BitField_i32_0_11::is_valid(length) && BitField_i32_11_19::is_valid(from) {
            let encoded_slice = (BitField_i32_0_11::encode(length) | BitField_i32_11_19::encode(from)) as i32;
            FixedArrayBuilder::Add(builder, Smi::FromInt(encoded_slice));
        } else {
            // Otherwise encode as two smis.
            FixedArrayBuilder::Add(builder, Smi::FromInt(length.wrapping_neg()));
            FixedArrayBuilder::Add(builder, Smi::FromInt(from));
        }
    }

    #[inline]
    pub unsafe fn AddSubjectSlice(this: *mut Self, from: i32, to: i32) {
        Self::EnsureCapacity(this, 2);
        Self::AddSubjectSlice_FixedArrayBuilder_ptr(&raw mut (*this).array_builder_, from, to);
        Self::IncrementCharacterCount(this, to.wrapping_sub(from) as u32);
    }
}

impl IncrementalStringBuilder {
    #[inline(always)]
    pub unsafe fn Append_i8_u8(this: *mut Self, c: i8) {
        if size_of::<u8>() == 1 {
            SeqOneByteString::SeqOneByteStringSet(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
                Cast_SeqTwoByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn Append_i8_u16(this: *mut Self, c: i8) {
        if size_of::<u16>() == 1 {
            SeqOneByteString::SeqOneByteStringSet(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
                Cast_SeqTwoByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn Append_const_u8_const_u8(this: *mut Self, c: u8) {
        if size_of::<u8>() == 1 {
            SeqOneByteString::SeqOneByteStringSet(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
                Cast_SeqTwoByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn Append_const_u16_const_u16(this: *mut Self, c: u16) {
        if size_of::<u16>() == 1 {
            SeqOneByteString::SeqOneByteStringSet(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
                Cast_SeqTwoByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn Append_u8_u8(this: *mut Self, c: u8) {
        if size_of::<u8>() == 1 {
            SeqOneByteString::SeqOneByteStringSet(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
                Cast_SeqTwoByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn Append_u8_u16(this: *mut Self, c: u8) {
        if size_of::<u16>() == 1 {
            SeqOneByteString::SeqOneByteStringSet(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
                Cast_SeqTwoByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn AppendCharacter(this: *mut Self, c: u8) {
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 {
            Self::Append_u8_u8(this, c);
        } else {
            Self::Append_u8_u16(this, c);
        }
    }

    #[inline(always)]
    pub unsafe fn AppendCStringLiteral_10(this: *mut Self, literal: *const [i8; 10]) {
        // Note that the literal contains the zero char.
        let length: i32 = 10 - 1;
        if length == 1 {
            Self::AppendCharacter(this, (*literal)[0] as u8);
            return;
        }
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 && Self::CurrentPartCanFit(this, 10) {
            let chars = literal as *const u8;
            SeqOneByteString::SeqOneByteStringSetChars(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn AppendCStringLiteral_11(this: *mut Self, literal: *const [i8; 11]) {
        // Note that the literal contains the zero char.
        let length: i32 = 11 - 1;
        if length == 1 {
            Self::AppendCharacter(this, (*literal)[0] as u8);
            return;
        }
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 && Self::CurrentPartCanFit(this, 11) {
            let chars = literal as *const u8;
            SeqOneByteString::SeqOneByteStringSetChars(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn AppendCStringLiteral_12(this: *mut Self, literal: *const [i8; 12]) {
        // Note that the literal contains the zero char.
        let length: i32 = 12 - 1;
        if length == 1 {
            Self::AppendCharacter(this, (*literal)[0] as u8);
            return;
        }
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 && Self::CurrentPartCanFit(this, 12) {
            let chars = literal as *const u8;
            SeqOneByteString::SeqOneByteStringSetChars(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn AppendCStringLiteral_15(this: *mut Self, literal: *const [i8; 15]) {
        // Note that the literal contains the zero char.
        let length: i32 = 15 - 1;
        if length == 1 {
            Self::AppendCharacter(this, (*literal)[0] as u8);
            return;
        }
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 && Self::CurrentPartCanFit(this, 15) {
            let chars = literal as *const u8;
            SeqOneByteString::SeqOneByteStringSetChars(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn AppendCStringLiteral_16(this: *mut Self, literal: *const [i8; 16]) {
        // Note that the literal contains the zero char.
        let length: i32 = 16 - 1;
        if length == 1 {
            Self::AppendCharacter(this, (*literal)[0] as u8);
            return;
        }
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 && Self::CurrentPartCanFit(this, 16) {
            let chars = literal as *const u8;
            SeqOneByteString::SeqOneByteStringSetChars(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn AppendCStringLiteral_19(this: *mut Self, literal: *const [i8; 19]) {
        // Note that the literal contains the zero char.
        let length: i32 = 19 - 1;
        if length == 1 {
            Self::AppendCharacter(this, (*literal)[0] as u8);
            return;
        }
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 && Self::CurrentPartCanFit(this, 19) {
            let chars = literal as *const u8;
            SeqOneByteString::SeqOneByteStringSetChars(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn AppendCStringLiteral_21(this: *mut Self, literal: *const [i8; 21]) {
        // Note that the literal contains the zero char.
        let length: i32 = 21 - 1;
        if length == 1 {
            Self::AppendCharacter(this, (*literal)[0] as u8);
            return;
        }
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 && Self::CurrentPartCanFit(this, 21) {
            let chars = literal as *const u8;
            SeqOneByteString::SeqOneByteStringSetChars(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn AppendCStringLiteral_22(this: *mut Self, literal: *const [i8; 22]) {
        // Note that the literal contains the zero char.
        let length: i32 = 22 - 1;
        if length == 1 {
            Self::AppendCharacter(this, (*literal)[0] as u8);
            return;
        }
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 && Self::CurrentPartCanFit(this, 22) {
            let chars = literal as *const u8;
            SeqOneByteString::SeqOneByteStringSetChars(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn AppendCStringLiteral_29(this: *mut Self, literal: *const [i8; 29]) {
        // Note that the literal contains the zero char.
        let length: i32 = 29 - 1;
        if length == 1 {
            Self::AppendCharacter(this, (*literal)[0] as u8);
            return;
        }
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 && Self::CurrentPartCanFit(this, 29) {
            let chars = literal as *const u8;
            SeqOneByteString::SeqOneByteStringSetChars(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn AppendCStringLiteral_2(this: *mut Self, literal: *const [i8; 2]) {
        // Note that the literal contains the zero char.
        let length: i32 = 2 - 1;
        if length == 1 {
            Self::AppendCharacter(this, (*literal)[0] as u8);
            return;
        }
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 && Self::CurrentPartCanFit(this, 2) {
            let chars = literal as *const u8;
            SeqOneByteString::SeqOneByteStringSetChars(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn AppendCStringLiteral_37(this: *mut Self, literal: *const [i8; 37]) {
        // Note that the literal contains the zero char.
        let length: i32 = 37 - 1;
        if length == 1 {
            Self::AppendCharacter(this, (*literal)[0] as u8);
            return;
        }
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 && Self::CurrentPartCanFit(this, 37) {
            let chars = literal as *const u8;
            SeqOneByteString::SeqOneByteStringSetChars(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn AppendCStringLiteral_3(this: *mut Self, literal: *const [i8; 3]) {
        // Note that the literal contains the zero char.
        let length: i32 = 3 - 1;
        if length == 1 {
            Self::AppendCharacter(this, (*literal)[0] as u8);
            return;
        }
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 && Self::CurrentPartCanFit(this, 3) {
            let chars = literal as *const u8;
            SeqOneByteString::SeqOneByteStringSetChars(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn AppendCStringLiteral_4(this: *mut Self, literal: *const [i8; 4]) {
        // Note that the literal contains the zero char.
        let length: i32 = 4 - 1;
        if length == 1 {
            Self::AppendCharacter(this, (*literal)[0] as u8);
            return;
        }
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 && Self::CurrentPartCanFit(this, 4) {
            let chars = literal as *const u8;
            SeqOneByteString::SeqOneByteStringSetChars(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn AppendCStringLiteral_5(this: *mut Self, literal: *const [i8; 5]) {
        // Note that the literal contains the zero char.
        let length: i32 = 5 - 1;
        if length == 1 {
            Self::AppendCharacter(this, (*literal)[0] as u8);
            return;
        }
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 && Self::CurrentPartCanFit(this, 5) {
            let chars = literal as *const u8;
            SeqOneByteString::SeqOneByteStringSetChars(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn AppendCStringLiteral_6(this: *mut Self, literal: *const [i8; 6]) {
        // Note that the literal contains the zero char.
        let length: i32 = 6 - 1;
        if length == 1 {
            Self::AppendCharacter(this, (*literal)[0] as u8);
            return;
        }
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 && Self::CurrentPartCanFit(this, 6) {
            let chars = literal as *const u8;
            SeqOneByteString::SeqOneByteStringSetChars(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn AppendCStringLiteral_7(this: *mut Self, literal: *const [i8; 7]) {
        // Note that the literal contains the zero char.
        let length: i32 = 7 - 1;
        if length == 1 {
            Self::AppendCharacter(this, (*literal)[0] as u8);
            return;
        }
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 && Self::CurrentPartCanFit(this, 7) {
            let chars = literal as *const u8;
            SeqOneByteString::SeqOneByteStringSetChars(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn AppendCStringLiteral_8(this: *mut Self, literal: *const [i8; 8]) {
        // Note that the literal contains the zero char.
        let length: i32 = 8 - 1;
        if length == 1 {
            Self::AppendCharacter(this, (*literal)[0] as u8);
            return;
        }
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 && Self::CurrentPartCanFit(this, 8) {
            let chars = literal as *const u8;
            SeqOneByteString::SeqOneByteStringSetChars(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn AppendCStringLiteral_9(this: *mut Self, literal: *const [i8; 9]) {
        // Note that the literal contains the zero char.
        let length: i32 = 9 - 1;
        if length == 1 {
            Self::AppendCharacter(this, (*literal)[0] as u8);
            return;
        }
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 && Self::CurrentPartCanFit(this, 9) {
            let chars = literal as *const u8;
            SeqOneByteString::SeqOneByteStringSetChars(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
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
    pub unsafe fn AppendCString_i8(this: *mut Self, mut s: *const i8) {
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 {
            while *s != 0 {
                Self::Append_i8_u8(this, *s);
                s = s.add(1);
            }
        } else {
            while *s != 0 {
                Self::Append_i8_u16(this, *s);
                s = s.add(1);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn AppendString(this: *mut Self, str_: string_view) {
        let length = str_.length() as u32;
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 && Self::CurrentPartCanFit(this, length as i32)
        {
            SeqOneByteString::SeqOneByteStringSetChars(
                Cast_SeqOneByteString_String__Tagged(
                    (*this).current_part_.op_deref(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                (*this).current_index_ as u32,
                str_.__Cr_data_const_6cc5d() as *const u8,
                length,
            );
            (*this).current_index_ = (*this).current_index_.wrapping_add(str_.length() as i32);
            if (*this).current_index_ == (*this).part_length_ {
                Self::Extend(this);
            }
        } else {
            for i in 0..str_.length() {
                Self::AppendCharacter(this, *str_.__Cr_op_index_usize_const_fff00(i) as u8);
            }
        }
    }

    #[inline(always)]
    pub unsafe fn AppendInt(this: *mut Self, i: i32) {
        rt::large!(buffer, [i8; 11]);
        let str_ = IntToStringView(i, ArrayVector_i8_11(buffer));
        Self::AppendString(this, str_);
    }

    // Change encoding to two-byte.
    #[inline(always)]
    pub unsafe fn ChangeEncoding(this: *mut Self) {
        Self::ShrinkCurrentPart(this);
        (*this).encoding_ = String_::TWO_BYTE_ENCODING;
        Self::Extend(this);
    }

    #[inline(always)]
    pub unsafe fn factory(this: *mut Self) -> *mut Factory { Isolate::factory((*this).isolate_) }

    #[inline(always)]
    pub unsafe fn ShrinkCurrentPart(this: *mut Self) {
        Self::set_current_part(
            this,
            DirectHandle_String_::new_String_(SeqString::Truncate(
                (*this).isolate_,
                indirect_handle_SeqString(
                    Cast_SeqString_String__DirectHandle(Self::current_part(this), SourceLocation::CurrentIfDebug()),
                    (*this).isolate_,
                ),
                (*this).current_index_ as u32,
            )),
        );
    }
}

pub unsafe fn StringBuilderConcatHelper_u8(
    special: Tagged_String_,
    sink: *mut u8,
    fixed_array: Tagged_FixedArray,
    array_length: u32,
) {
    let mut position: i32 = 0;
    let mut i: u32 = 0;
    while i < array_length {
        let element = TaggedArrayBase_FixedArray_Object::get(
            fixed_array.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            i,
        );
        if IsSmi_Tagged_Object(element) {
            // Smi encoding of position and length.
            let encoded_slice = Smi::ToInt(element);
            let mut pos: i32 = 0;
            let mut len: i32 = 0;
            if encoded_slice > 0 {
                // Position and length encoded in one smi.
                pos = BitField_i32_11_19::decode(encoded_slice as u32);
                len = BitField_i32_0_11::decode(encoded_slice as u32);
            } else {
                // Position and length encoded in two smis.
                i = i.wrapping_add(1);
                let obj = TaggedArrayBase_FixedArray_Object::get(
                    fixed_array.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                );
                pos = Smi::ToInt(obj);
                len = encoded_slice.wrapping_neg();
            }
            String_::WriteToFlat_u8(special, sink.offset(position as isize), pos as u32, len as u32);
            position = position.wrapping_add(len);
        } else {
            let string = Cast_String__Object_Tagged(element, SourceLocation::CurrentIfDebug());
            let element_length = String_::length(string.op_arrow()) as i32;
            String_::WriteToFlat_u8(string, sink.offset(position as isize), 0, element_length as u32);
            position = position.wrapping_add(element_length);
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn StringBuilderConcatHelper_u16(
    special: Tagged_String_,
    sink: *mut u16,
    fixed_array: Tagged_FixedArray,
    array_length: u32,
) {
    let mut position: i32 = 0;
    let mut i: u32 = 0;
    while i < array_length {
        let element = TaggedArrayBase_FixedArray_Object::get(
            fixed_array.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            i,
        );
        if IsSmi_Tagged_Object(element) {
            // Smi encoding of position and length.
            let encoded_slice = Smi::ToInt(element);
            let mut pos: i32 = 0;
            let mut len: i32 = 0;
            if encoded_slice > 0 {
                // Position and length encoded in one smi.
                pos = BitField_i32_11_19::decode(encoded_slice as u32);
                len = BitField_i32_0_11::decode(encoded_slice as u32);
            } else {
                // Position and length encoded in two smis.
                i = i.wrapping_add(1);
                let obj = TaggedArrayBase_FixedArray_Object::get(
                    fixed_array.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
                    i,
                );
                pos = Smi::ToInt(obj);
                len = encoded_slice.wrapping_neg();
            }
            String_::WriteToFlat_u16(special, sink.offset(position as isize), pos as u32, len as u32);
            position = position.wrapping_add(len);
        } else {
            let string = Cast_String__Object_Tagged(element, SourceLocation::CurrentIfDebug());
            let element_length = String_::length(string.op_arrow()) as i32;
            String_::WriteToFlat_u16(string, sink.offset(position as isize), 0, element_length as u32);
            position = position.wrapping_add(element_length);
        }
        i = i.wrapping_add(1);
    }
}

pub unsafe fn StringBuilderConcatLength(
    special_length: i32,
    fixed_array: Tagged_FixedArray,
    array_length: i32,
    one_byte: *mut bool,
) -> i32 {
    let mut position: i32 = 0;
    let mut i: i32 = 0;
    while i < array_length {
        let mut increment: u32 = 0;
        let elt = TaggedArrayBase_FixedArray_Object::get(
            fixed_array.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
            i as u32,
        );
        if IsSmi_Tagged_Object(elt) {
            // Smi encoding of position and length.
            let smi_value = Smi::ToInt(elt);
            let mut pos: i32 = 0;
            let mut len: i32 = 0;
            if smi_value > 0 {
                // Position and length encoded in one smi.
                pos = BitField_i32_11_19::decode(smi_value as u32);
                len = BitField_i32_0_11::decode(smi_value as u32);
            } else {
                // Position and length encoded in two smis.
                len = smi_value.wrapping_neg();
                // Get the position and check that it is a positive smi.
                i = i.wrapping_add(1);
                if i >= array_length {
                    return -1;
                }
                let next_smi = TaggedArrayBase_FixedArray_Object::get(
                    fixed_array.op_arrow() as *const TaggedArrayBase_FixedArray_Object,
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
            let element = Cast_String__Object_Tagged(elt, SourceLocation::CurrentIfDebug());
            let element_length = String_::length(element.op_arrow()) as i32;
            increment = element_length as u32;
            if *one_byte && !String_::IsOneByteRepresentation(element.op_arrow()) {
                *one_byte = false;
            }
        } else {
            return -1;
        }
        if increment > String_::kMaxLength.wrapping_sub(position as u32) {
            return kMaxInt;
        }
        position = (position as u32).wrapping_add(increment) as i32;
        i = i.wrapping_add(1);
    }
    position
}

impl FixedArrayBuilder {
    pub unsafe fn ctor_u32(this: *mut Self, isolate: *mut Isolate, initial_capacity: u32) {
        (*this).array_ = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArrayWithHoles(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            initial_capacity,
            allocation_type::kYoung,
        ));
        (*this).length_ = 0;
        (*this).has_non_smi_elements_ = false;
    }

    pub unsafe fn ctor_DirectHandle_FixedArray(this: *mut Self, backing_store: DirectHandle_FixedArray) {
        (*this).array_ = backing_store;
        (*this).length_ = 0;
        (*this).has_non_smi_elements_ = false;
    }

    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).array_ = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::empty_fixed_array(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
        ));
        (*this).length_ = 0;
        (*this).has_non_smi_elements_ = false;
    }

    // static
    pub unsafe fn Lazy(isolate: *mut Isolate) -> Self {
        let mut v_1 = rt::room!(Self);
        Self::ctor(&raw mut v_1, isolate);
        v_1
    }

    pub unsafe fn HasCapacity(this: *mut Self, elements: u32) -> bool {
        let length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*(*this).array_.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let required_length: u32 = (*this).length_.wrapping_add(elements);
        length >= required_length
    }

    pub unsafe fn EnsureCapacity(this: *mut Self, isolate: *mut Isolate, elements: u32) {
        let length = *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
            &raw const (*(*this).array_.op_arrow().op_arrow().op_arrow()).base.base,
        ));
        let required_length: u32 = (*this).length_.wrapping_add(elements);
        if length < required_length {
            if length == 0 {
                let kInitialCapacityForLazy: u32 = 16;
                (*this).array_ = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArrayWithHoles(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    kInitialCapacityForLazy.max(elements),
                    allocation_type::kYoung,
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
            let extended_array = DirectHandle_FixedArray::new_FixedArray(FactoryBase_Factory::NewFixedArrayWithHoles(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                new_length,
                allocation_type::kYoung,
            ));
            TaggedArrayBase_FixedArray_Object::CopyElements(
                isolate,
                extended_array.op_deref(),
                0,
                (*this).array_.op_deref(),
                0,
                (*this).length_,
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
            (*this).array_ = extended_array;
        }
    }

    pub unsafe fn Add_Tagged_Object(this: *mut Self, value: Tagged_Object) {
        TaggedArrayBase_FixedArray_Object::set(
            (*this).array_.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            (*this).length_,
            value,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        (*this).length_ = (*this).length_.wrapping_add(1);
        (*this).has_non_smi_elements_ = true;
    }

    pub unsafe fn Add(this: *mut Self, value: Tagged_Smi) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            (*this).array_.op_arrow().op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
            (*this).length_,
            value,
        );
        (*this).length_ = (*this).length_.wrapping_add(1);
    }

    pub unsafe fn capacity(this: *mut Self) -> SafeHeapObjectSize {
        FixedArrayBase::ulength(&raw const (*(*this).array_.op_arrow().op_arrow().op_arrow()).base.base)
    }
}

impl ReplacementStringBuilder {
    pub unsafe fn ctor(this: *mut Self, heap: *mut Heap, subject: DirectHandle_String_, estimated_part_count: u32) {
        (*this).heap_ = heap;
        FixedArrayBuilder::ctor_u32(&raw mut (*this).array_builder_, Isolate::FromHeap(heap), estimated_part_count);
        (*this).subject_ = subject;
        (*this).character_count_ = 0;
        (*this).is_one_byte_ = String_::IsOneByteRepresentation(subject.op_arrow().op_arrow().op_arrow());
    }

    pub unsafe fn EnsureCapacity(this: *mut Self, elements: u32) {
        FixedArrayBuilder::EnsureCapacity(&raw mut (*this).array_builder_, Isolate::FromHeap((*this).heap_), elements);
    }

    pub unsafe fn AddString(this: *mut Self, string: DirectHandle_String_) {
        let length = String_::length(string.op_arrow().op_arrow().op_arrow());
        Self::AddElement(this, DirectHandle_Object::new_String__DirectHandle_String_(string));
        if !String_::IsOneByteRepresentation(string.op_arrow().op_arrow().op_arrow()) {
            (*this).is_one_byte_ = false;
        }
        Self::IncrementCharacterCount(this, length);
    }

    pub unsafe fn ToString(this: *mut Self) -> MaybeDirectHandle_String_ {
        let isolate = Isolate::FromHeap((*this).heap_);
        let array_builder_len =
            *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBuilder::length(&raw mut (*this).array_builder_));
        if array_builder_len == 0 {
            return MaybeDirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
            ));
        }
        let mut joined_string = DirectHandle_String_::new();
        if (*this).is_one_byte_ {
            let mut seq = DirectHandle_SeqOneByteString::new();
            if !FactoryBase_Factory::NewRawOneByteString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                (*this).character_count_,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .To_SeqOneByteString_DirectHandle_SeqOneByteString_ptr(&raw mut seq)
            {
                return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
            }
            let no_gc = DisallowGarbageCollection::new();
            let char_buffer = SeqOneByteString::GetChars(seq.op_arrow().op_arrow().op_arrow(), no_gc);
            StringBuilderConcatHelper_u8(
                (*this).subject_.op_deref(),
                char_buffer,
                FixedArrayBuilder::array(&raw mut (*this).array_builder_).op_deref(),
                array_builder_len,
            );
            joined_string = Cast_String__c411(seq, SourceLocation::CurrentIfDebug());
        } else {
            // Two-byte.
            let mut seq = DirectHandle_SeqTwoByteString::new();
            if !FactoryBase_Factory::NewRawTwoByteString(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                (*this).character_count_,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .To_SeqTwoByteString_DirectHandle_SeqTwoByteString_ptr(&raw mut seq)
            {
                return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
            }
            let no_gc = DisallowGarbageCollection::new();
            let char_buffer = SeqTwoByteString::GetChars(seq.op_arrow().op_arrow().op_arrow(), no_gc);
            StringBuilderConcatHelper_u16(
                (*this).subject_.op_deref(),
                char_buffer,
                FixedArrayBuilder::array(&raw mut (*this).array_builder_).op_deref(),
                array_builder_len,
            );
            joined_string = Cast_String__6423(seq, SourceLocation::CurrentIfDebug());
        }
        MaybeDirectHandle_String_::new_String__DirectHandle_String_(joined_string)
    }

    pub unsafe fn AddElement(this: *mut Self, element: DirectHandle_Object) {
        Self::EnsureCapacity(this, 1);
        FixedArrayBuilder::Add_Tagged_Object(&raw mut (*this).array_builder_, element.op_deref());
    }
}

impl IncrementalStringBuilder {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        (*this).isolate_ = isolate;
        (*this).encoding_ = String_::ONE_BYTE_ENCODING;
        (*this).overflowed_ = false;
        (*this).part_length_ = Self::kInitialPartLength;
        (*this).current_index_ = 0;
        (*this).accumulator_ = DirectHandle_String_::new();
        (*this).current_part_ = DirectHandle_String_::new();
        // Create an accumulator handle starting with the empty string.
        (*this).accumulator_ = DirectHandle_String_::New(
            Tagged_String_::new_ReadOnly_InternalizedString(ReadOnlyRoots::new_Isolate_ptr(isolate).empty_string()),
            isolate,
        );
        (*this).current_part_ = DirectHandle_String_::new_SeqOneByteString(
            FactoryBase_Factory::NewRawOneByteString(
                Self::factory(this) as *mut FactoryBase_Factory,
                (*this).part_length_ as u32,
                allocation_type::kYoung,
                AllocationHint::new(),
            )
            .ToHandleChecked(),
        );
    }

    pub unsafe fn Length(this: *const Self) -> i32 {
        String_::length((*this).accumulator_.op_arrow().op_arrow().op_arrow())
            .wrapping_add((*this).current_index_ as u32) as i32
    }

    pub unsafe fn HasValidCurrentIndex(this: *const Self) -> bool { (*this).current_index_ < (*this).part_length_ }

    pub unsafe fn Accumulate(this: *mut Self, new_part: DirectHandle_String_) {
        let mut new_accumulator = DirectHandle_String_::new();
        if String_::length(Self::accumulator(this).op_arrow().op_arrow().op_arrow())
            .wrapping_add(String_::length(new_part.op_arrow().op_arrow().op_arrow()))
            > String_::kMaxLength
        {
            // Set the flag and carry on. Delay throwing the exception till the end.
            new_accumulator = DirectHandle_String_::new_InternalizedString(FactoryBase_Factory::empty_string(
                Self::factory(this) as *mut FactoryBase_Factory,
            ));
            (*this).overflowed_ = true;
        } else {
            new_accumulator = DirectHandle_String_::new_String_(
                FactoryBase_Factory::NewConsString_Handle(
                    Self::factory(this) as *mut FactoryBase_Factory,
                    indirect_handle_String__Isolate_ptr(Self::accumulator(this), (*this).isolate_),
                    indirect_handle_String__Isolate_ptr(new_part, (*this).isolate_),
                    allocation_type::kYoung,
                )
                .ToHandleChecked(),
            );
        }
        Self::set_accumulator(this, new_accumulator);
    }

    pub unsafe fn Extend(this: *mut Self) {
        Self::Accumulate(this, Self::current_part(this));
        if (*this).part_length_ <= Self::kMaxPartLength / Self::kPartLengthGrowthFactor {
            (*this).part_length_ = (*this).part_length_.wrapping_mul(Self::kPartLengthGrowthFactor);
        }
        let mut new_part = DirectHandle_String_::new();
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 {
            new_part = DirectHandle_String_::new_SeqOneByteString(
                FactoryBase_Factory::NewRawOneByteString(
                    Self::factory(this) as *mut FactoryBase_Factory,
                    (*this).part_length_ as u32,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                )
                .ToHandleChecked(),
            );
        } else {
            new_part = DirectHandle_String_::new_SeqTwoByteString(
                FactoryBase_Factory::NewRawTwoByteString(
                    Self::factory(this) as *mut FactoryBase_Factory,
                    (*this).part_length_ as u32,
                    allocation_type::kYoung,
                    AllocationHint::new(),
                )
                .ToHandleChecked(),
            );
        }
        // Reuse the same handle to avoid being invalidated when exiting handle scope.
        Self::set_current_part(this, new_part);
        (*this).current_index_ = 0;
    }

    pub unsafe fn Finish(this: *mut Self, should_throw: ShouldThrow) -> MaybeDirectHandle_String_ {
        Self::ShrinkCurrentPart(this);
        Self::Accumulate(this, Self::current_part(this));
        if (*this).overflowed_ {
            if should_throw as i32 == kThrowOnError as i32 {
                let isolate__ = (*this).isolate_;
                Isolate::Throw(
                    isolate__,
                    Factory::NewInvalidStringLengthError(Isolate::factory(isolate__)).op_deref(),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
            }
            return MaybeDirectHandle_String_::new();
        }
        if Isolate::serializer_enabled(Self::isolate(this)) {
            return MaybeDirectHandle_String_::new_String_(Factory::InternalizeString_String_(
                Self::factory(this),
                indirect_handle_String__Isolate_ptr(Self::accumulator(this), (*this).isolate_),
            ));
        }
        MaybeDirectHandle_String_::new_String__DirectHandle_String_(Self::accumulator(this))
    }

    // Short strings can be copied directly to {current_part_}.
    // Requires the IncrementalStringBuilder to either have two byte encoding or
    // the incoming string to have one byte representation "underneath" (The
    // one byte check requires the string to be flat).
    pub unsafe fn CanAppendByCopy(this: *mut Self, string: DirectHandle_String_) -> bool {
        let representation_ok: bool = (*this).encoding_ as i32 == String_::TWO_BYTE_ENCODING as i32
            || (String_::IsFlat(string.op_arrow().op_arrow().op_arrow())
                && String_::IsOneByteRepresentationUnderneath(string.op_deref()));
        representation_ok
            && Self::CurrentPartCanFit(this, String_::length(string.op_arrow().op_arrow().op_arrow()) as i32)
    }

    pub unsafe fn AppendStringByCopy(this: *mut Self, string: DirectHandle_String_) {
        let no_gc = DisallowGarbageCollection::new();
        if (*this).encoding_ as i32 == String_::ONE_BYTE_ENCODING as i32 {
            String_::WriteToFlat_u8(
                string.op_deref(),
                SeqOneByteString::GetChars(
                    Cast_SeqOneByteString_20ca(Self::current_part(this), SourceLocation::CurrentIfDebug())
                        .op_arrow()
                        .op_arrow()
                        .op_arrow(),
                    no_gc,
                )
                .offset((*this).current_index_ as isize),
                0,
                String_::length(string.op_arrow().op_arrow().op_arrow()),
            );
        } else {
            String_::WriteToFlat_u16(
                string.op_deref(),
                SeqTwoByteString::GetChars(
                    Cast_SeqTwoByteString_c239(Self::current_part(this), SourceLocation::CurrentIfDebug())
                        .op_arrow()
                        .op_arrow()
                        .op_arrow(),
                    no_gc,
                )
                .offset((*this).current_index_ as isize),
                0,
                String_::length(string.op_arrow().op_arrow().op_arrow()),
            );
        }
        (*this).current_index_ = ((*this).current_index_ as u32)
            .wrapping_add(String_::length(string.op_arrow().op_arrow().op_arrow()))
            as i32;
        if (*this).current_index_ == (*this).part_length_ {
            Self::Extend(this);
        }
    }

    pub unsafe fn AppendString_DirectHandle_String_(this: *mut Self, string: DirectHandle_String_) {
        if Self::CanAppendByCopy(this, string) {
            Self::AppendStringByCopy(this, string);
            return;
        }
        Self::ShrinkCurrentPart(this);
        (*this).part_length_ = Self::kInitialPartLength;
        Self::Extend(this);
        Self::Accumulate(this, string);
    }

    pub unsafe fn AppendStringCapped(this: *mut Self, mut string: DirectHandle_String_, max_length: u32) {
        if String_::length(string.op_arrow().op_arrow().op_arrow()) <= max_length {
            Self::AppendString_DirectHandle_String_(this, string);
            return;
        }
        string = DirectHandle_String_::new_String_(Factory::NewProperSubString(
            Isolate::factory((*this).isolate_),
            string,
            0,
            max_length,
        ));
        Self::AppendString_DirectHandle_String_(this, string);
        Self::AppendCStringLiteral_6(this, c"<...>".as_ptr() as *const [i8; 6]);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedArrayBuilder {
    pub array_: DirectHandle_FixedArray,
    pub length_: u32,
    pub has_non_smi_elements_: bool,
}

impl FixedArrayBuilder {
    #[inline]
    pub unsafe fn array(this: *mut Self) -> DirectHandle_FixedArray { (*this).array_ }

    // The functions return an alias instead of uint32_t to force appropriate
    // conversions at the callsites.
    #[inline]
    pub unsafe fn length(this: *mut Self) -> SafeHeapObjectSize {
        SafeHeapObjectSize::base_new_u32_ref_40648((*this).length_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReplacementStringBuilder {
    pub heap_: *mut Heap,
    pub array_builder_: FixedArrayBuilder,
    pub subject_: DirectHandle_String_,
    pub character_count_: u32,
    pub is_one_byte_: bool,
}

impl ReplacementStringBuilder {
    #[inline]
    pub unsafe fn IncrementCharacterCount(this: *mut Self, by: u32) {
        if (*this).character_count_ > String_::kMaxLength.wrapping_sub(by) {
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
    pub accumulator_: DirectHandle_String_,
    pub current_part_: DirectHandle_String_,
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
    pub unsafe fn accumulator(this: *mut Self) -> DirectHandle_String_ { (*this).accumulator_ }

    #[inline(always)]
    pub unsafe fn set_accumulator(this: *mut Self, string: DirectHandle_String_) {
        DirectHandle_String_::SetValue(&raw mut (*this).accumulator_, string.op_deref());
    }

    #[inline(always)]
    pub unsafe fn current_part(this: *mut Self) -> DirectHandle_String_ { (*this).current_part_ }

    #[inline(always)]
    pub unsafe fn set_current_part(this: *mut Self, string: DirectHandle_String_) {
        DirectHandle_String_::SetValue(&raw mut (*this).current_part_, string.op_deref());
    }

    pub const kInitialPartLength: i32 = 32;

    pub const kMaxPartLength: i32 = 16 * 1024;

    pub const kPartLengthGrowthFactor: i32 = 2;
}
