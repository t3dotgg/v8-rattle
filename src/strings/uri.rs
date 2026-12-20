// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/uri.cc, src/strings/uri.h

use crate::include::v8_maybe::kNullMaybe;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strings::{HexCharOfValue, HexValue};
use crate::src::base::vector::{
    StaticOneByteVector_2, VectorOf_ResizableBuffer_u8_ref, VectorOf_vector_u8_ref, Vector_const_u16, Vector_const_u8,
};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, allocation_type};
use crate::src::common::message_template::message_template;
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_u8};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_JSFunction, DirectHandle_SeqTwoByteString, DirectHandle_String_, Handle_SeqOneByteString,
    Handle_SeqTwoByteString, Handle_String_,
};
use crate::src::handles::maybe_handles::{MaybeDirectHandle_String_, MaybeHandle_String_};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::string::{SeqOneByteString, SeqTwoByteString, String_, String__FlatContent};
use crate::src::objects::tagged::Tagged_Object;
use crate::src::strings::char_predicates::IsAlphaNumeric;
use crate::src::strings::string_search::{StringSearch_u8_u16, StringSearch_u8_u8};
use crate::src::strings::unicode::{Utf16, Utf8};
use crate::src::utils::memcopy::{CopyChars_u16_u16, internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9};

pub unsafe fn IsReservedPredicate(c: u16) -> bool {
    match c {
        35 /* '#' */ | 36 /* '$' */ | 38 /* '&' */ | 43 /* '+' */ | 44 /* ',' */ | 47 /* '/' */ | 58 /* ':' */ | 59 /* ';' */ | 61 /* '=' */ | 63 /* '?' */ | 64 /* '@' */ => true,
        _ => false,
    }
}

pub unsafe fn IsReplacementCharacter(octets: *const u8, length: i32) -> bool {
    // The replacement character is at codepoint U+FFFD in the Unicode Specials
    // table. Its UTF-8 encoding is 0xEF 0xBF 0xBD.
    if length != 3 || *octets.add(0) != 0xEF || *octets.add(1) != 0xBF || *octets.add(2) != 0xBD {
        return false;
    }
    true
}

pub unsafe fn DecodeOctets(octets: *const u8, length: i32, buffer: *mut __Cr_vector_u16_afb8d) -> bool {
    let mut cursor: usize = 0;
    let value = Utf8::ValueOf(octets, length as usize, &raw mut cursor);
    if value == Utf8::kBadChar && !IsReplacementCharacter(octets, length) {
        return false;
    }
    if value <= Utf16::kMaxNonSurrogateCharCode {
        __Cr_vector_u16_afb8d::__Cr_push_back_u16_ref_ccd42(buffer, &mut (value as u16));
    } else {
        __Cr_vector_u16_afb8d::__Cr_push_back_u16_ref_ccd42(buffer, &mut Utf16::LeadSurrogate(value));
        __Cr_vector_u16_afb8d::__Cr_push_back_u16_ref_ccd42(buffer, &mut Utf16::TrailSurrogate(value));
    }
    true
}

pub unsafe fn TwoDigitHex(character1: u16, character2: u16) -> i32 {
    if character1 > b'f' as u16 {
        return -1;
    }
    let high = HexValue(character1 as u32);
    if high == -1 {
        return -1;
    }
    if character2 > b'f' as u16 {
        return -1;
    }
    let low = HexValue(character2 as u32);
    if low == -1 {
        return -1;
    }
    (high << 4).wrapping_add(low)
}

pub unsafe fn AddToBuffer_u8(
    decoded: u16,
    uri_content: *mut String__FlatContent,
    index: i32,
    is_uri: bool,
    buffer: *mut vector_u8,
) {
    if is_uri && IsReservedPredicate(decoded) {
        vector_u8::__Cr_push_back_u8_ref_069f1(buffer, &mut b'%');
        let first = String__FlatContent::Get(uri_content, index.wrapping_add(1) as u32);
        let second = String__FlatContent::Get(uri_content, index.wrapping_add(2) as u32);
        vector_u8::__Cr_push_back_u8_ref_069f1(buffer, &mut (first as u8));
        vector_u8::__Cr_push_back_u8_ref_069f1(buffer, &mut (second as u8));
    } else {
        vector_u8::__Cr_push_back_u8_ref_069f1(buffer, &mut (decoded as u8));
    }
}

pub unsafe fn AddToBuffer_u16(
    decoded: u16,
    uri_content: *mut String__FlatContent,
    index: i32,
    is_uri: bool,
    buffer: *mut __Cr_vector_u16_afb8d,
) {
    if is_uri && IsReservedPredicate(decoded) {
        __Cr_vector_u16_afb8d::__Cr_push_back_u16_ref_ccd42(buffer, &mut (b'%' as u16));
        let first = String__FlatContent::Get(uri_content, index.wrapping_add(1) as u32);
        let second = String__FlatContent::Get(uri_content, index.wrapping_add(2) as u32);
        __Cr_vector_u16_afb8d::__Cr_push_back_u16_ref_701cc(buffer, &raw const first);
        __Cr_vector_u16_afb8d::__Cr_push_back_u16_ref_701cc(buffer, &raw const second);
    } else {
        __Cr_vector_u16_afb8d::__Cr_push_back_u16_ref_701cc(buffer, &raw const decoded);
    }
}

pub unsafe fn IntoTwoByte(
    index: i32,
    is_uri: bool,
    uri_length: i32,
    uri_content: *mut String__FlatContent,
    buffer: *mut __Cr_vector_u16_afb8d,
) -> bool {
    let mut k = index;
    while k < uri_length {
        let code = String__FlatContent::Get(uri_content, k as u32);
        if code == b'%' as u16 {
            let mut two_digits: i32 = 0;
            if k.wrapping_add(2) >= uri_length || {
                two_digits = TwoDigitHex(
                    String__FlatContent::Get(uri_content, k.wrapping_add(1) as u32),
                    String__FlatContent::Get(uri_content, k.wrapping_add(2) as u32),
                );
                two_digits
            } < 0
            {
                return false;
            }
            k = k.wrapping_add(2);
            let decoded = two_digits as u16;
            if decoded as u32 > Utf8::kMaxOneByteChar {
                let mut octets = rt::room!([u8; 4]);
                octets[0] = decoded as u8;
                let mut number_of_continuation_bytes: i32 = 0;
                while ((decoded as i32).wrapping_shl({
                    number_of_continuation_bytes = number_of_continuation_bytes.wrapping_add(1);
                    number_of_continuation_bytes
                } as u32)
                    & 0x80)
                    != 0
                {
                    if number_of_continuation_bytes > 3 || k.wrapping_add(3) >= uri_length {
                        return false;
                    }
                    k = k.wrapping_add(1);
                    if String__FlatContent::Get(uri_content, k as u32) != b'%' as u16 || {
                        two_digits = TwoDigitHex(
                            String__FlatContent::Get(uri_content, k.wrapping_add(1) as u32),
                            String__FlatContent::Get(uri_content, k.wrapping_add(2) as u32),
                        );
                        two_digits
                    } < 0
                    {
                        return false;
                    }
                    k = k.wrapping_add(2);
                    let continuation_byte = two_digits as u16;
                    *(&raw mut octets as *mut u8).offset(number_of_continuation_bytes as isize) =
                        continuation_byte as u8;
                }
                if !DecodeOctets(&raw mut octets as *const u8, number_of_continuation_bytes, buffer) {
                    return false;
                }
            } else {
                AddToBuffer_u16(decoded, uri_content, k.wrapping_sub(2), is_uri, buffer);
            }
        } else {
            __Cr_vector_u16_afb8d::__Cr_push_back_u16_ref_701cc(buffer, &raw const code);
        }
        k = k.wrapping_add(1);
    }
    true
}

pub unsafe fn IntoOneAndTwoByte(
    uri: DirectHandle_String_,
    is_uri: bool,
    one_byte_buffer: *mut vector_u8,
    two_byte_buffer: *mut __Cr_vector_u16_afb8d,
) -> bool {
    let no_gc = DisallowGarbageCollection::new();
    let mut uri_content = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut uri_content, uri.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
    let uri_length = String_::length(uri.op_arrow().op_arrow().op_arrow()) as i32;
    let mut k: i32 = 0;
    while k < uri_length {
        let code = String__FlatContent::Get(&raw const uri_content, k as u32);
        if code == b'%' as u16 {
            let mut two_digits: i32 = 0;
            if k.wrapping_add(2) >= uri_length || {
                two_digits = TwoDigitHex(
                    String__FlatContent::Get(&raw const uri_content, k.wrapping_add(1) as u32),
                    String__FlatContent::Get(&raw const uri_content, k.wrapping_add(2) as u32),
                );
                two_digits
            } < 0
            {
                return false;
            }
            let decoded = two_digits as u16;
            if decoded as u32 > Utf8::kMaxOneByteChar {
                return IntoTwoByte(k, is_uri, uri_length, &raw mut uri_content, two_byte_buffer);
            }
            AddToBuffer_u8(decoded, &raw mut uri_content, k, is_uri, one_byte_buffer);
            k = k.wrapping_add(2);
        } else {
            if code as u32 > Utf8::kMaxOneByteChar {
                return IntoTwoByte(k, is_uri, uri_length, &raw mut uri_content, two_byte_buffer);
            }
            vector_u8::__Cr_push_back_u8_ref_069f1(one_byte_buffer, &mut (code as u8));
        }
        k = k.wrapping_add(1);
    }
    true
}

impl Uri {
    pub unsafe fn Decode(
        isolate: *mut Isolate,
        mut uri: DirectHandle_String_,
        is_uri: bool,
    ) -> MaybeDirectHandle_String_ {
        uri = String_::Flatten_String__DirectHandle(isolate, uri, allocation_type::kYoung);
        let mut one_byte_buffer = vector_u8::new();
        let _one_byte_buffer = rt::guard(&raw mut one_byte_buffer);
        let mut two_byte_buffer = __Cr_vector_u16_afb8d::new();
        let _two_byte_buffer = rt::guard(&raw mut two_byte_buffer);
        if !IntoOneAndTwoByte(uri, is_uri, &raw mut one_byte_buffer, &raw mut two_byte_buffer) {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewError_DirectHandle_JSFunction_MessageTemplate_1052(
                        Isolate::factory(isolate__),
                        DirectHandle_JSFunction::new_JSFunction(Isolate::uri_error_function(isolate)),
                        message_template::kURIMalformed,
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        if __Cr_vector_u16_afb8d::empty(&raw const two_byte_buffer) {
            return MaybeDirectHandle_String_::new_String__MaybeHandle_String_(
                FactoryBase_Factory::NewStringFromOneByte(
                    Isolate::factory(isolate) as *mut FactoryBase_Factory,
                    VectorOf_vector_u8_ref(&raw mut one_byte_buffer).to_Vector_const_u8_u8(),
                    allocation_type::kYoung,
                ),
            );
        }
        let mut result = DirectHandle_SeqTwoByteString::new();
        let result_length = vector_u8::size(&raw const one_byte_buffer)
            .wrapping_add(__Cr_vector_u16_afb8d::size(&raw const two_byte_buffer)) as u32;
        if !FactoryBase_Factory::NewRawTwoByteString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            result_length,
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .To_SeqTwoByteString_DirectHandle_SeqTwoByteString_ptr(&raw mut result)
        {
            return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
        }
        let no_gc = DisallowGarbageCollection::new();
        let mut chars = SeqTwoByteString::GetChars(result.op_arrow().op_arrow().op_arrow(), no_gc);
        if !vector_u8::empty(&raw const one_byte_buffer) {
            internal_CopyChars_u8_u16_u16_ptr_u8_ptr_usize_92_07df9(
                chars,
                vector_u8::data(&raw mut one_byte_buffer),
                vector_u8::size(&raw const one_byte_buffer),
            );
            chars = chars.add(vector_u8::size(&raw const one_byte_buffer));
        }
        if !__Cr_vector_u16_afb8d::empty(&raw const two_byte_buffer) {
            CopyChars_u16_u16(
                chars,
                __Cr_vector_u16_afb8d::data(&raw mut two_byte_buffer),
                __Cr_vector_u16_afb8d::size(&raw const two_byte_buffer),
            );
        }
        MaybeDirectHandle_String_::new_SeqTwoByteString(result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResizableBuffer_u8 {
    pub data_: *mut u8,
    pub capacity_: usize,
    pub size_: usize,
    pub max_capacity_: usize,
}

impl rt::Destroy for ResizableBuffer_u8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResizableBuffer_u8) { ResizableBuffer_u8::dtor(this) }
}

impl ResizableBuffer_u8 {
    #[inline]
    pub unsafe fn new(initial_capacity: usize, max_capacity: usize) -> Self {
        Self {
            data_: rt::operator_new(rt::array_size::<u8>(initial_capacity, 0)) as *mut u8,
            capacity_: initial_capacity,
            size_: 0,
            max_capacity_: max_capacity,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).data_.is_null() {
            rt::operator_delete((*this).data_ as *mut rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn TryPushBack_i8_i8_i8(this: *mut Self, args: i8, args_2: i8, args_3: i8) -> bool {
        let arg_count: usize = 3;
        if (*this).size_.wrapping_add(arg_count) > (*this).capacity_ {
            if !Self::TryExpand(this, arg_count) {
                return false;
            }
        }
        *(*this).data_.add({
            let v_1 = (*this).size_;
            (*this).size_ = v_1.wrapping_add(1);
            v_1
        }) = args as u8;
        *(*this).data_.add({
            let v_2 = (*this).size_;
            (*this).size_ = v_2.wrapping_add(1);
            v_2
        }) = args_2 as u8;
        *(*this).data_.add({
            let v_3 = (*this).size_;
            (*this).size_ = v_3.wrapping_add(1);
            v_3
        }) = args_3 as u8;
        true
    }

    #[inline]
    pub unsafe fn TryPushBack_u8(this: *mut Self, args: u8) -> bool {
        let arg_count: usize = 1;
        if (*this).size_.wrapping_add(arg_count) > (*this).capacity_ {
            if !Self::TryExpand(this, arg_count) {
                return false;
            }
        }
        *(*this).data_.add({
            let v_1 = (*this).size_;
            (*this).size_ = v_1.wrapping_add(1);
            v_1
        }) = args;
        true
    }

    #[inline]
    pub unsafe fn TryPushBack_u16(this: *mut Self, args: u16) -> bool {
        let arg_count: usize = 1;
        if (*this).size_.wrapping_add(arg_count) > (*this).capacity_ {
            if !Self::TryExpand(this, arg_count) {
                return false;
            }
        }
        *(*this).data_.add({
            let v_1 = (*this).size_;
            (*this).size_ = v_1.wrapping_add(1);
            v_1
        }) = args as u8;
        true
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { (*this).data_ }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size_ }

    #[inline]
    pub unsafe fn TryExpand(this: *mut Self, required_size: usize) -> bool {
        let minimum_capacity: usize = (*this).size_.wrapping_add(required_size);
        let new_capacity: usize =
            (*this).capacity_.wrapping_mul(2).wrapping_add(required_size).min((*this).max_capacity_);
        if new_capacity < minimum_capacity {
            return false;
        }
        let new_data = rt::operator_new(rt::array_size::<u8>(new_capacity, 0)) as *mut u8;
        rt::memcpy(
            new_data as *mut rt::c_void,
            (*this).data_ as *const rt::c_void,
            (*this).size_.wrapping_mul(size_of::<u8>()),
        );
        if !(*this).data_.is_null() {
            rt::operator_delete((*this).data_ as *mut rt::c_void);
        }
        (*this).data_ = new_data;
        (*this).capacity_ = new_capacity;
        true
    }
}

pub unsafe fn IsUnescapePredicateInUriComponent(c: u16) -> bool {
    if IsAlphaNumeric(c as u32) {
        return true;
    }
    match c {
        33 /* '!' */ | 39 /* '\'' */ | 40 /* '(' */ | 41 /* ')' */ | 42 /* '*' */ | 45 /* '-' */ | 46 /* '.' */ | 95 /* '_' */ | 126 /* '~' */ => true,
        _ => false,
    }
}

pub unsafe fn IsUriSeparator(c: u16) -> bool {
    match c {
        35 /* '#' */ | 58 /* ':' */ | 59 /* ';' */ | 47 /* '/' */ | 63 /* '?' */ | 36 /* '$' */ | 38 /* '&' */ | 43 /* '+' */ | 44 /* ',' */ | 64 /* '@' */ | 61 /* '=' */ => true,
        _ => false,
    }
}

pub unsafe fn AddEncodedOctetToBuffer(octet: u8, buffer: *mut ResizableBuffer_u8) -> bool {
    ResizableBuffer_u8::TryPushBack_i8_i8_i8(
        buffer,
        b'%' as i8,
        HexCharOfValue(octet as i32 >> 4),
        HexCharOfValue((octet & 0x0F) as i32),
    )
}

pub unsafe fn Encode(c: u32, buffer: *mut ResizableBuffer_u8) -> bool {
    let mut s: [i8; 4] = [0; 4];
    let number_of_bytes = Utf8::Encode(&raw mut s as *mut i8, c, Utf16::kNoPreviousCharacter, false) as i32;
    for k in 0..number_of_bytes {
        if !AddEncodedOctetToBuffer(*(&raw mut s as *mut i8).offset(k as isize) as u8, buffer) {
            return false;
        }
    }
    true
}

pub type EncodeStatus = i32;
pub mod encode_status {
    pub const kSuccess: i32 = 0;
    pub const kUriError: i32 = 1;
    pub const kAllocationFailure: i32 = 2;
}

pub unsafe fn EncodeHelperOneByte(
    uri_content: Vector_const_u8,
    is_uri: bool,
    buffer: *mut ResizableBuffer_u8,
) -> EncodeStatus {
    for c in rt::values(uri_content.begin(), uri_content.end()) {
        if IsUnescapePredicateInUriComponent(c as u16) || (is_uri && IsUriSeparator(c as u16)) {
            if !ResizableBuffer_u8::TryPushBack_u8(buffer, c) {
                return encode_status::kAllocationFailure;
            }
        } else if !Encode(c as u32, buffer) {
            return encode_status::kAllocationFailure;
        }
    }
    encode_status::kSuccess
}

pub unsafe fn EncodeHelperTwoByte(
    uri_content: Vector_const_u16,
    is_uri: bool,
    buffer: *mut ResizableBuffer_u8,
) -> EncodeStatus {
    let mut k: i32 = 0;
    while k < uri_content.length() {
        'next: {
            let cc1 = *uri_content.op_index(k as usize);
            if Utf16::IsLeadSurrogate(cc1 as i32) {
                k = k.wrapping_add(1);
                if k >= uri_content.length() {
                    // A lead surrogate was found without a tail surrogate.
                    return encode_status::kUriError;
                }
                let cc2 = *uri_content.op_index(k as usize);
                if !Utf16::IsTrailSurrogate(cc2 as i32) {
                    // A lead surrogate was found without a tail surrogate.
                    return encode_status::kUriError;
                }
                if !Encode(Utf16::CombineSurrogatePair(cc1 as u32, cc2 as u32) as u32, buffer) {
                    return encode_status::kAllocationFailure;
                }
                break 'next;
            }
            if Utf16::IsTrailSurrogate(cc1 as i32) {
                // A tail surrogate was found without a preceding lead surrogate.
                return encode_status::kUriError;
            }
            if IsUnescapePredicateInUriComponent(cc1) || (is_uri && IsUriSeparator(cc1)) {
                if !ResizableBuffer_u8::TryPushBack_u16(buffer, cc1) {
                    return encode_status::kAllocationFailure;
                }
            } else if !Encode(cc1 as u32, buffer) {
                return encode_status::kAllocationFailure;
            }
        }
        k = k.wrapping_add(1);
    }
    encode_status::kSuccess
}

pub unsafe fn EncodeHelper(uri: DirectHandle_String_, is_uri: bool, buffer: *mut ResizableBuffer_u8) -> EncodeStatus {
    let no_gc = DisallowGarbageCollection::new();
    let mut uri_content = rt::room!(String__FlatContent);
    String_::GetFlatContent(&raw mut uri_content, uri.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
    if String__FlatContent::IsOneByte(&raw const uri_content) {
        return EncodeHelperOneByte(String__FlatContent::ToOneByteVector(&raw const uri_content), is_uri, buffer);
    }
    EncodeHelperTwoByte(String__FlatContent::ToUC16Vector(&raw const uri_content), is_uri, buffer)
}

impl Uri {
    pub unsafe fn Encode(
        isolate: *mut Isolate,
        mut uri: DirectHandle_String_,
        is_uri: bool,
    ) -> MaybeDirectHandle_String_ {
        uri = String_::Flatten_String__DirectHandle(isolate, uri, allocation_type::kYoung);
        let mut buffer = ResizableBuffer_u8::new(
            String_::length(uri.op_arrow().op_arrow().op_arrow()) as usize,
            crate::include::v8_primitive::String_::kMaxLength as usize,
        );
        let _buffer = rt::guard(&raw mut buffer);
        let status = EncodeHelper(uri, is_uri, &raw mut buffer);
        match status {
            encode_status::kSuccess => {
                return MaybeDirectHandle_String_::new_String__MaybeHandle_String_(
                    FactoryBase_Factory::NewStringFromOneByte(
                        Isolate::factory(isolate) as *mut FactoryBase_Factory,
                        VectorOf_ResizableBuffer_u8_ref(&raw mut buffer),
                        allocation_type::kYoung,
                    ),
                );
            }
            encode_status::kUriError => {
                let isolate__ = isolate;
                Isolate::Throw(
                    isolate__,
                    Tagged_Object::new_TaggedImpl_1_usize(
                        Factory::NewError_DirectHandle_JSFunction_MessageTemplate_1052(
                            Isolate::factory(isolate__),
                            DirectHandle_JSFunction::new_JSFunction(Isolate::uri_error_function(isolate)),
                            message_template::kURIMalformed,
                        )
                        .op_deref()
                        .base
                        .base,
                    ),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
            }
            encode_status::kAllocationFailure => {
                let isolate___2 = isolate;
                Isolate::Throw(
                    isolate___2,
                    Factory::NewInvalidStringLengthError(Isolate::factory(isolate___2)).op_deref(),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle_String_::new_NullMaybeType(kNullMaybe);
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

pub unsafe fn UnescapeChar_u8(vector: Vector_const_u8, i: i32, length: i32, step: *mut i32) -> i32 {
    let character = *vector.op_index(i as usize) as u16;
    let mut hi: i32 = 0;
    let mut lo: i32 = 0;
    if character == b'%' as u16
        && i <= length.wrapping_sub(6)
        && *vector.op_index(i.wrapping_add(1) as usize) == b'u'
        && {
            hi = TwoDigitHex(
                *vector.op_index(i.wrapping_add(2) as usize) as u16,
                *vector.op_index(i.wrapping_add(3) as usize) as u16,
            );
            hi
        } > -1
        && {
            lo = TwoDigitHex(
                *vector.op_index(i.wrapping_add(4) as usize) as u16,
                *vector.op_index(i.wrapping_add(5) as usize) as u16,
            );
            lo
        } > -1
    {
        *step = 6;
        (hi << 8).wrapping_add(lo)
    } else if character == b'%' as u16 && i <= length.wrapping_sub(3) && {
        lo = TwoDigitHex(
            *vector.op_index(i.wrapping_add(1) as usize) as u16,
            *vector.op_index(i.wrapping_add(2) as usize) as u16,
        );
        lo
    } > -1
    {
        *step = 3;
        lo
    } else {
        *step = 1;
        character as i32
    }
}

pub unsafe fn UnescapeChar_u16(vector: Vector_const_u16, i: i32, length: i32, step: *mut i32) -> i32 {
    let character = *vector.op_index(i as usize);
    let mut hi: i32 = 0;
    let mut lo: i32 = 0;
    if character == b'%' as u16
        && i <= length.wrapping_sub(6)
        && *vector.op_index(i.wrapping_add(1) as usize) == b'u' as u16
        && {
            hi =
                TwoDigitHex(*vector.op_index(i.wrapping_add(2) as usize), *vector.op_index(i.wrapping_add(3) as usize));
            hi
        } > -1
        && {
            lo =
                TwoDigitHex(*vector.op_index(i.wrapping_add(4) as usize), *vector.op_index(i.wrapping_add(5) as usize));
            lo
        } > -1
    {
        *step = 6;
        (hi << 8).wrapping_add(lo)
    } else if character == b'%' as u16 && i <= length.wrapping_sub(3) && {
        lo = TwoDigitHex(*vector.op_index(i.wrapping_add(1) as usize), *vector.op_index(i.wrapping_add(2) as usize));
        lo
    } > -1
    {
        *step = 3;
        lo
    } else {
        *step = 1;
        character as i32
    }
}

pub unsafe fn UnescapeSlow_u8(
    isolate: *mut Isolate,
    string: DirectHandle_String_,
    start_index: i32,
) -> MaybeHandle_String_ {
    let mut one_byte: bool = true;
    let length = String_::length(string.op_arrow().op_arrow().op_arrow());
    let mut unescaped_length: i32 = 0;
    let no_gc = DisallowGarbageCollection::new();
    let vector = String_::GetCharVector_u8(string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
    let mut i = start_index as u32;
    while i < length {
        let mut step: i32 = 0;
        if UnescapeChar_u8(vector, i as i32, length as i32, &raw mut step) > String_::kMaxOneByteCharCode {
            one_byte = false;
        }
        i = i.wrapping_add(step as u32);
        unescaped_length = unescaped_length.wrapping_add(1);
    }
    let first_part = Factory::NewProperSubString(Isolate::factory(isolate), string, 0, start_index as u32);
    let mut dest_position: i32 = 0;
    let mut second_part = Handle_String_::new();
    if one_byte {
        let dest: Handle_SeqOneByteString = FactoryBase_Factory::NewRawOneByteString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            unescaped_length as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .ToHandleChecked();
        let no_gc = DisallowGarbageCollection::new();
        let vector = String_::GetCharVector_u8(string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        let mut i = start_index as u32;
        while i < length {
            let mut step: i32 = 0;
            SeqOneByteString::SeqOneByteStringSet(
                dest.op_arrow().op_arrow(),
                dest_position as u32,
                UnescapeChar_u8(vector, i as i32, length as i32, &raw mut step) as u16,
            );
            i = i.wrapping_add(step as u32);
            dest_position = dest_position.wrapping_add(1);
        }
        second_part = Handle_String_::new_SeqOneByteString(dest);
    } else {
        let dest: Handle_SeqTwoByteString = FactoryBase_Factory::NewRawTwoByteString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            unescaped_length as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .ToHandleChecked();
        let no_gc = DisallowGarbageCollection::new();
        let vector = String_::GetCharVector_u8(string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        let mut i = start_index as u32;
        while i < length {
            let mut step: i32 = 0;
            SeqTwoByteString::SeqTwoByteStringSet(
                dest.op_arrow().op_arrow(),
                dest_position as u32,
                UnescapeChar_u8(vector, i as i32, length as i32, &raw mut step) as u16,
            );
            i = i.wrapping_add(step as u32);
            dest_position = dest_position.wrapping_add(1);
        }
        second_part = Handle_String_::new_SeqTwoByteString(dest);
    }
    FactoryBase_Factory::NewConsString_Handle(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        first_part,
        second_part,
        allocation_type::kYoung,
    )
}

pub unsafe fn UnescapeSlow_u16(
    isolate: *mut Isolate,
    string: DirectHandle_String_,
    start_index: i32,
) -> MaybeHandle_String_ {
    let mut one_byte: bool = true;
    let length = String_::length(string.op_arrow().op_arrow().op_arrow());
    let mut unescaped_length: i32 = 0;
    let no_gc = DisallowGarbageCollection::new();
    let vector = String_::GetCharVector_u16(string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
    let mut i = start_index as u32;
    while i < length {
        let mut step: i32 = 0;
        if UnescapeChar_u16(vector, i as i32, length as i32, &raw mut step) > String_::kMaxOneByteCharCode {
            one_byte = false;
        }
        i = i.wrapping_add(step as u32);
        unescaped_length = unescaped_length.wrapping_add(1);
    }
    let first_part = Factory::NewProperSubString(Isolate::factory(isolate), string, 0, start_index as u32);
    let mut dest_position: i32 = 0;
    let mut second_part = Handle_String_::new();
    if one_byte {
        let dest: Handle_SeqOneByteString = FactoryBase_Factory::NewRawOneByteString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            unescaped_length as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .ToHandleChecked();
        let no_gc = DisallowGarbageCollection::new();
        let vector = String_::GetCharVector_u16(string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        let mut i = start_index as u32;
        while i < length {
            let mut step: i32 = 0;
            SeqOneByteString::SeqOneByteStringSet(
                dest.op_arrow().op_arrow(),
                dest_position as u32,
                UnescapeChar_u16(vector, i as i32, length as i32, &raw mut step) as u16,
            );
            i = i.wrapping_add(step as u32);
            dest_position = dest_position.wrapping_add(1);
        }
        second_part = Handle_String_::new_SeqOneByteString(dest);
    } else {
        let dest: Handle_SeqTwoByteString = FactoryBase_Factory::NewRawTwoByteString(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            unescaped_length as u32,
            allocation_type::kYoung,
            AllocationHint::new(),
        )
        .ToHandleChecked();
        let no_gc = DisallowGarbageCollection::new();
        let vector = String_::GetCharVector_u16(string.op_arrow().op_arrow().op_arrow(), &raw const no_gc);
        let mut i = start_index as u32;
        while i < length {
            let mut step: i32 = 0;
            SeqTwoByteString::SeqTwoByteStringSet(
                dest.op_arrow().op_arrow(),
                dest_position as u32,
                UnescapeChar_u16(vector, i as i32, length as i32, &raw mut step) as u16,
            );
            i = i.wrapping_add(step as u32);
            dest_position = dest_position.wrapping_add(1);
        }
        second_part = Handle_String_::new_SeqTwoByteString(dest);
    }
    FactoryBase_Factory::NewConsString_Handle(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        first_part,
        second_part,
        allocation_type::kYoung,
    )
}

pub unsafe fn IsNotEscaped(c: u16) -> bool {
    if IsAlphaNumeric(c as u32) {
        return true;
    }
    //  @*_+-./
    match c {
        64 /* '@' */ | 42 /* '*' */ | 95 /* '_' */ | 43 /* '+' */ | 45 /* '-' */ | 46 /* '.' */ | 47 /* '/' */ => true,
        _ => false,
    }
}

pub unsafe fn UnescapePrivate_u8(isolate: *mut Isolate, source: Handle_String_) -> MaybeHandle_String_ {
    let no_gc = DisallowGarbageCollection::new();
    let mut search = StringSearch_u8_u8::new(isolate, StaticOneByteVector_2(c"%".as_ptr() as *const [i8; 2]));
    let index: i32 = StringSearch_u8_u8::Search(
        &raw mut search,
        String_::GetCharVector_u8(source.op_arrow().op_arrow(), &raw const no_gc),
        0,
    );
    if index < 0 {
        return MaybeHandle_String_::new_String_(source);
    }
    UnescapeSlow_u8(isolate, DirectHandle_String_::new_String_(source), index)
}

pub unsafe fn UnescapePrivate_u16(isolate: *mut Isolate, source: Handle_String_) -> MaybeHandle_String_ {
    let no_gc = DisallowGarbageCollection::new();
    let mut search = StringSearch_u8_u16::new(isolate, StaticOneByteVector_2(c"%".as_ptr() as *const [i8; 2]));
    let index: i32 = StringSearch_u8_u16::Search(
        &raw mut search,
        String_::GetCharVector_u16(source.op_arrow().op_arrow(), &raw const no_gc),
        0,
    );
    if index < 0 {
        return MaybeHandle_String_::new_String_(source);
    }
    UnescapeSlow_u16(isolate, DirectHandle_String_::new_String_(source), index)
}

pub unsafe fn EscapePrivate_u8(isolate: *mut Isolate, string: Handle_String_) -> MaybeHandle_String_ {
    let mut escaped_length: u32 = 0;
    let length = String_::length(string.op_arrow().op_arrow());
    let no_gc = DisallowGarbageCollection::new();
    let vector = String_::GetCharVector_u8(string.op_arrow().op_arrow(), &raw const no_gc);
    for i in 0..length {
        let c = *vector.op_index(i as usize) as u16;
        if c >= 256 {
            escaped_length = escaped_length.wrapping_add(6);
        } else if IsNotEscaped(c) {
            escaped_length = escaped_length.wrapping_add(1);
        } else {
            escaped_length = escaped_length.wrapping_add(3);
        }
        if escaped_length > String_::kMaxLength {
            break;
        }
    }
    // No length change implies no change.  Return original string if no change.
    if escaped_length == length {
        return MaybeHandle_String_::new_String_(string);
    }
    let mut dest = Handle_SeqOneByteString::new();
    if !FactoryBase_Factory::NewRawOneByteString(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        escaped_length,
        allocation_type::kYoung,
        AllocationHint::new(),
    )
    .To_SeqOneByteString(&raw mut dest)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let mut dest_position: i32 = 0;
    let no_gc = DisallowGarbageCollection::new();
    let vector = String_::GetCharVector_u8(string.op_arrow().op_arrow(), &raw const no_gc);
    for i in 0..length {
        let c = *vector.op_index(i as usize) as u16;
        if c >= 256 {
            SeqOneByteString::SeqOneByteStringSet(dest.op_arrow().op_arrow(), dest_position as u32, b'%' as u16);
            SeqOneByteString::SeqOneByteStringSet(
                dest.op_arrow().op_arrow(),
                dest_position.wrapping_add(1) as u32,
                b'u' as u16,
            );
            SeqOneByteString::SeqOneByteStringSet(
                dest.op_arrow().op_arrow(),
                dest_position.wrapping_add(2) as u32,
                HexCharOfValue(c as i32 >> 12) as u16,
            );
            SeqOneByteString::SeqOneByteStringSet(
                dest.op_arrow().op_arrow(),
                dest_position.wrapping_add(3) as u32,
                HexCharOfValue((c as i32 >> 8) & 0xF) as u16,
            );
            SeqOneByteString::SeqOneByteStringSet(
                dest.op_arrow().op_arrow(),
                dest_position.wrapping_add(4) as u32,
                HexCharOfValue((c as i32 >> 4) & 0xF) as u16,
            );
            SeqOneByteString::SeqOneByteStringSet(
                dest.op_arrow().op_arrow(),
                dest_position.wrapping_add(5) as u32,
                HexCharOfValue((c & 0xF) as i32) as u16,
            );
            dest_position = dest_position.wrapping_add(6);
        } else if IsNotEscaped(c) {
            SeqOneByteString::SeqOneByteStringSet(dest.op_arrow().op_arrow(), dest_position as u32, c);
            dest_position = dest_position.wrapping_add(1);
        } else {
            SeqOneByteString::SeqOneByteStringSet(dest.op_arrow().op_arrow(), dest_position as u32, b'%' as u16);
            SeqOneByteString::SeqOneByteStringSet(
                dest.op_arrow().op_arrow(),
                dest_position.wrapping_add(1) as u32,
                HexCharOfValue(c as i32 >> 4) as u16,
            );
            SeqOneByteString::SeqOneByteStringSet(
                dest.op_arrow().op_arrow(),
                dest_position.wrapping_add(2) as u32,
                HexCharOfValue((c & 0xF) as i32) as u16,
            );
            dest_position = dest_position.wrapping_add(3);
        }
    }
    MaybeHandle_String_::new_SeqOneByteString(dest)
}

pub unsafe fn EscapePrivate_u16(isolate: *mut Isolate, string: Handle_String_) -> MaybeHandle_String_ {
    let mut escaped_length: u32 = 0;
    let length = String_::length(string.op_arrow().op_arrow());
    let no_gc = DisallowGarbageCollection::new();
    let vector = String_::GetCharVector_u16(string.op_arrow().op_arrow(), &raw const no_gc);
    for i in 0..length {
        let c = *vector.op_index(i as usize);
        if c >= 256 {
            escaped_length = escaped_length.wrapping_add(6);
        } else if IsNotEscaped(c) {
            escaped_length = escaped_length.wrapping_add(1);
        } else {
            escaped_length = escaped_length.wrapping_add(3);
        }
        if escaped_length > String_::kMaxLength {
            break;
        }
    }
    // No length change implies no change.  Return original string if no change.
    if escaped_length == length {
        return MaybeHandle_String_::new_String_(string);
    }
    let mut dest = Handle_SeqOneByteString::new();
    if !FactoryBase_Factory::NewRawOneByteString(
        Isolate::factory(isolate) as *mut FactoryBase_Factory,
        escaped_length,
        allocation_type::kYoung,
        AllocationHint::new(),
    )
    .To_SeqOneByteString(&raw mut dest)
    {
        return MaybeHandle_String_::new_NullMaybeType(kNullMaybe);
    }
    let mut dest_position: i32 = 0;
    let no_gc = DisallowGarbageCollection::new();
    let vector = String_::GetCharVector_u16(string.op_arrow().op_arrow(), &raw const no_gc);
    for i in 0..length {
        let c = *vector.op_index(i as usize);
        if c >= 256 {
            SeqOneByteString::SeqOneByteStringSet(dest.op_arrow().op_arrow(), dest_position as u32, b'%' as u16);
            SeqOneByteString::SeqOneByteStringSet(
                dest.op_arrow().op_arrow(),
                dest_position.wrapping_add(1) as u32,
                b'u' as u16,
            );
            SeqOneByteString::SeqOneByteStringSet(
                dest.op_arrow().op_arrow(),
                dest_position.wrapping_add(2) as u32,
                HexCharOfValue(c as i32 >> 12) as u16,
            );
            SeqOneByteString::SeqOneByteStringSet(
                dest.op_arrow().op_arrow(),
                dest_position.wrapping_add(3) as u32,
                HexCharOfValue((c as i32 >> 8) & 0xF) as u16,
            );
            SeqOneByteString::SeqOneByteStringSet(
                dest.op_arrow().op_arrow(),
                dest_position.wrapping_add(4) as u32,
                HexCharOfValue((c as i32 >> 4) & 0xF) as u16,
            );
            SeqOneByteString::SeqOneByteStringSet(
                dest.op_arrow().op_arrow(),
                dest_position.wrapping_add(5) as u32,
                HexCharOfValue((c & 0xF) as i32) as u16,
            );
            dest_position = dest_position.wrapping_add(6);
        } else if IsNotEscaped(c) {
            SeqOneByteString::SeqOneByteStringSet(dest.op_arrow().op_arrow(), dest_position as u32, c);
            dest_position = dest_position.wrapping_add(1);
        } else {
            SeqOneByteString::SeqOneByteStringSet(dest.op_arrow().op_arrow(), dest_position as u32, b'%' as u16);
            SeqOneByteString::SeqOneByteStringSet(
                dest.op_arrow().op_arrow(),
                dest_position.wrapping_add(1) as u32,
                HexCharOfValue(c as i32 >> 4) as u16,
            );
            SeqOneByteString::SeqOneByteStringSet(
                dest.op_arrow().op_arrow(),
                dest_position.wrapping_add(2) as u32,
                HexCharOfValue((c & 0xF) as i32) as u16,
            );
            dest_position = dest_position.wrapping_add(3);
        }
    }
    MaybeHandle_String_::new_SeqOneByteString(dest)
}

impl Uri {
    pub unsafe fn Escape(isolate: *mut Isolate, mut string: Handle_String_) -> MaybeDirectHandle_String_ {
        string = String_::Flatten_String__Handle(isolate, string, allocation_type::kYoung);
        MaybeDirectHandle_String_::new_String__MaybeHandle_String_(
            if String_::IsOneByteRepresentationUnderneath(string.op_deref()) {
                EscapePrivate_u8(isolate, string)
            } else {
                EscapePrivate_u16(isolate, string)
            },
        )
    }

    pub unsafe fn Unescape(isolate: *mut Isolate, mut string: Handle_String_) -> MaybeDirectHandle_String_ {
        string = String_::Flatten_String__Handle(isolate, string, allocation_type::kYoung);
        MaybeDirectHandle_String_::new_String__MaybeHandle_String_(
            if String_::IsOneByteRepresentationUnderneath(string.op_deref()) {
                UnescapePrivate_u8(isolate, string)
            } else {
                UnescapePrivate_u16(isolate, string)
            },
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uri {
    pub _empty: u8,
}

impl Uri {
    // ES6 section 18.2.6.2 decodeURI (encodedURI)
    #[inline]
    pub unsafe fn DecodeUri(isolate: *mut Isolate, uri: DirectHandle_String_) -> MaybeDirectHandle_String_ {
        Self::Decode(isolate, uri, true)
    }

    // ES6 section 18.2.6.3 decodeURIComponent (encodedURIComponent)
    #[inline]
    pub unsafe fn DecodeUriComponent(
        isolate: *mut Isolate,
        component: DirectHandle_String_,
    ) -> MaybeDirectHandle_String_ {
        Self::Decode(isolate, component, false)
    }

    // ES6 section 18.2.6.4 encodeURI (uri)
    #[inline]
    pub unsafe fn EncodeUri(isolate: *mut Isolate, uri: DirectHandle_String_) -> MaybeDirectHandle_String_ {
        Self::Encode(isolate, uri, true)
    }

    // ES6 section 18.2.6.5 encodeURIComponent (uriComponent)
    #[inline]
    pub unsafe fn EncodeUriComponent(
        isolate: *mut Isolate,
        component: DirectHandle_String_,
    ) -> MaybeDirectHandle_String_ {
        Self::Encode(isolate, component, false)
    }
}
