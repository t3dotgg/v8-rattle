// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/uri.cc, src/strings/uri.h

use crate::include::v8_primitive;
use crate::include::v8_maybe::NULL_MAYBE;
use crate::lib::absl::types::internal::span::Data;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::strings::{hex_char_of_value, hex_value};
use crate::src::base::vector::{ConstVector, static_one_byte_vector, vector_of, vector_of_ref};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::json::json_stringifier::GetCharVector;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::string::{FlatContent, SeqOneByteString, SeqTwoByteString, String};
use crate::src::objects::tagged::TaggedObject;
use crate::src::regexp::regexp::New;
use crate::src::strings::char_predicates::is_alpha_numeric;
use crate::src::strings::string_search::StringSearch;
use crate::src::strings::unicode::{Utf16, Utf8};
use crate::src::utils::memcopy::{copy_chars_u16_u16, copy_chars_u8_u16_2};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::container_mutation_helpers::Size;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uri {
    pub _empty: u8,
}

impl Uri {
    /// ES6 section 18.2.6.2 decodeURI (encodedURI)
    #[inline]
    pub unsafe fn decode_uri(isolate: *mut Isolate, uri: DirectHandle<String>) -> MaybeDirectHandle<String> {
        Self::decode(isolate, uri, true)
    }

    /// ES6 section 18.2.6.3 decodeURIComponent (encodedURIComponent)
    #[inline]
    pub unsafe fn decode_uri_component(
        isolate: *mut Isolate,
        component: DirectHandle<String>,
    ) -> MaybeDirectHandle<String> {
        Self::decode(isolate, component, false)
    }

    /// ES6 section 18.2.6.4 encodeURI (uri)
    #[inline]
    pub unsafe fn encode_uri(isolate: *mut Isolate, uri: DirectHandle<String>) -> MaybeDirectHandle<String> {
        Self::encode(isolate, uri, true)
    }

    /// ES6 section 18.2.6.5 encodeURIComponent (uriComponent)
    #[inline]
    pub unsafe fn encode_uri_component(
        isolate: *mut Isolate,
        component: DirectHandle<String>,
    ) -> MaybeDirectHandle<String> {
        Self::encode(isolate, component, false)
    }
}

pub unsafe fn is_reserved_predicate(c: u16) -> bool {
    match c {
        35 /* '#' */ | 36 /* '$' */ | 38 /* '&' */ | 43 /* '+' */ | 44 /* ',' */ | 47 /* '/' */ | 58 /* ':' */ | 59 /* ';' */ | 61 /* '=' */ | 63 /* '?' */ | 64 /* '@' */ => true,
        _ => false,
    }
}

pub unsafe fn is_replacement_character(octets: *const u8, length: i32) -> bool {
    // The replacement character is at codepoint U+FFFD in the Unicode Specials
    // table. Its UTF-8 encoding is 0xEF 0xBF 0xBD.
    if length != 3 || *octets.add(0) != 0xEF || *octets.add(1) != 0xBF || *octets.add(2) != 0xBD {
        return false;
    }
    true
}

pub unsafe fn decode_octets(octets: *const u8, length: i32, buffer: *mut vector<u16, allocator<u16>>) -> bool {
    let mut cursor: usize = 0;
    let value = Utf8::value_of(octets, length as usize, &raw mut cursor);
    if value == Utf8::BAD_CHAR && !is_replacement_character(octets, length) {
        return false;
    }
    if value <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
        vector::<u16, allocator<u16>>::push_back_move(buffer, value as u16);
    } else {
        vector::<u16, allocator<u16>>::push_back_move(buffer, Utf16::lead_surrogate(value));
        vector::<u16, allocator<u16>>::push_back_move(buffer, Utf16::trail_surrogate(value));
    }
    true
}

pub unsafe fn two_digit_hex(character1: u16, character2: u16) -> i32 {
    if character1 > b'f' as u16 {
        return -1;
    }
    let high = hex_value(character1 as u32);
    if high == -1 {
        return -1;
    }
    if character2 > b'f' as u16 {
        return -1;
    }
    let low = hex_value(character2 as u32);
    if low == -1 {
        return -1;
    }
    (high << 4).wrapping_add(low)
}

pub unsafe fn add_to_buffer_u8(
    decoded: u16,
    uri_content: *mut FlatContent,
    index: i32,
    is_uri: bool,
    buffer: *mut vector<u8, allocator<u8>>,
) {
    if is_uri && is_reserved_predicate(decoded) {
        vector::<u8, allocator<u8>>::push_back_move_3(buffer, b'%');
        let first = FlatContent::get(uri_content, index.wrapping_add(1) as u32);
        let second = FlatContent::get(uri_content, index.wrapping_add(2) as u32);
        vector::<u8, allocator<u8>>::push_back_move_3(buffer, first as u8);
        vector::<u8, allocator<u8>>::push_back_move_3(buffer, second as u8);
    } else {
        vector::<u8, allocator<u8>>::push_back_move_3(buffer, decoded as u8);
    }
}

pub unsafe fn add_to_buffer_u16(
    decoded: u16,
    uri_content: *mut FlatContent,
    index: i32,
    is_uri: bool,
    buffer: *mut vector<u16, allocator<u16>>,
) {
    if is_uri && is_reserved_predicate(decoded) {
        vector::<u16, allocator<u16>>::push_back_move(buffer, b'%' as u16);
        let first = FlatContent::get(uri_content, index.wrapping_add(1) as u32);
        let second = FlatContent::get(uri_content, index.wrapping_add(2) as u32);
        vector::<u16, allocator<u16>>::push_back_copy(buffer, first);
        vector::<u16, allocator<u16>>::push_back_copy(buffer, second);
    } else {
        vector::<u16, allocator<u16>>::push_back_copy(buffer, decoded);
    }
}

pub unsafe fn into_two_byte(
    index: i32,
    is_uri: bool,
    uri_length: i32,
    uri_content: *mut FlatContent,
    buffer: *mut vector<u16, allocator<u16>>,
) -> bool {
    let mut k = index;
    while k < uri_length {
        let code = FlatContent::get(uri_content, k as u32);
        if code == b'%' as u16 {
            let mut two_digits: i32 = 0;
            if k.wrapping_add(2) >= uri_length || {
                two_digits = two_digit_hex(
                    FlatContent::get(uri_content, k.wrapping_add(1) as u32),
                    FlatContent::get(uri_content, k.wrapping_add(2) as u32),
                );
                two_digits
            } < 0
            {
                return false;
            }
            k = k.wrapping_add(2);
            let decoded = two_digits as u16;
            if decoded as u32 > Utf8::MAX_ONE_BYTE_CHAR {
                let mut octets = rt::room!([u8; Utf8::MAX_ENCODED_SIZE as usize]);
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
                    if FlatContent::get(uri_content, k as u32) != b'%' as u16 || {
                        two_digits = two_digit_hex(
                            FlatContent::get(uri_content, k.wrapping_add(1) as u32),
                            FlatContent::get(uri_content, k.wrapping_add(2) as u32),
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
                if !decode_octets(&raw mut octets as *const u8, number_of_continuation_bytes, buffer) {
                    return false;
                }
            } else {
                add_to_buffer_u16(decoded, uri_content, k.wrapping_sub(2), is_uri, buffer);
            }
        } else {
            vector::<u16, allocator<u16>>::push_back_copy(buffer, code);
        }
        k = k.wrapping_add(1);
    }
    true
}

pub unsafe fn into_one_and_two_byte(
    uri: DirectHandle<String>,
    is_uri: bool,
    one_byte_buffer: *mut vector<u8, allocator<u8>>,
    two_byte_buffer: *mut vector<u16, allocator<u16>>,
) -> bool {
    let no_gc = DisallowGarbageCollection::new();
    let mut uri_content = rt::room!(FlatContent);
    String::get_flat_content(&raw mut uri_content, uri.arrow().arrow().arrow(), &raw const no_gc);
    let uri_length = String::length(uri.arrow().arrow().arrow()) as i32;
    let mut k: i32 = 0;
    while k < uri_length {
        let code = FlatContent::get(&raw const uri_content, k as u32);
        if code == b'%' as u16 {
            let mut two_digits: i32 = 0;
            if k.wrapping_add(2) >= uri_length || {
                two_digits = two_digit_hex(
                    FlatContent::get(&raw const uri_content, k.wrapping_add(1) as u32),
                    FlatContent::get(&raw const uri_content, k.wrapping_add(2) as u32),
                );
                two_digits
            } < 0
            {
                return false;
            }
            let decoded = two_digits as u16;
            if decoded as u32 > Utf8::MAX_ONE_BYTE_CHAR {
                return into_two_byte(k, is_uri, uri_length, &raw mut uri_content, two_byte_buffer);
            }
            add_to_buffer_u8(decoded, &raw mut uri_content, k, is_uri, one_byte_buffer);
            k = k.wrapping_add(2);
        } else {
            if code as u32 > Utf8::MAX_ONE_BYTE_CHAR {
                return into_two_byte(k, is_uri, uri_length, &raw mut uri_content, two_byte_buffer);
            }
            vector::<u8, allocator<u8>>::push_back_move_3(one_byte_buffer, code as u8);
        }
        k = k.wrapping_add(1);
    }
    true
}

impl Uri {
    pub unsafe fn decode(
        isolate: *mut Isolate,
        mut uri: DirectHandle<String>,
        is_uri: bool,
    ) -> MaybeDirectHandle<String> {
        uri = String::flatten_isolate_string_direct_handle(isolate, uri, AllocationType::Young);
        rt::scoped!(vector<u8, allocator<u8>>, one_byte_buffer = vector::<u8, allocator<u8>>::new());
        rt::scoped!(vector<u16, allocator<u16>>, two_byte_buffer = vector::<u16, allocator<u16>>::new());
        if !into_one_and_two_byte(uri, is_uri, &raw mut one_byte_buffer, &raw mut two_byte_buffer) {
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_error_js_function_js_function(
                        Isolate::factory(isolate),
                        DirectHandle::<JSFunction>::from_handle(Isolate::uri_error_function(isolate)),
                        MessageTemplate::URIMalformed,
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
        if vector::<u16, allocator<u16>>::empty(&raw const two_byte_buffer) {
            return MaybeDirectHandle::from_maybe_handle(FactoryBase::<Factory>::new_string_from_one_byte(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                vector_of::<vector<u8, allocator<u8>>, u8>(&raw mut one_byte_buffer).to_u8_vector(),
                AllocationType::Young,
            ));
        }
        let mut result = DirectHandle::<SeqTwoByteString>::new();
        let result_length =
            vector::<u8, allocator<u8>>::size(&raw const one_byte_buffer)
                .wrapping_add(vector::<u16, allocator<u16>>::size(&raw const two_byte_buffer)) as u32;
        if !FactoryBase::<Factory>::new_raw_two_byte_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            result_length,
            AllocationType::Young,
            AllocationHint::new(),
        )
        .to_direct_handle(&raw mut result)
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let no_gc = DisallowGarbageCollection::new();
        let mut chars = SeqTwoByteString::get_chars(result.arrow().arrow().arrow(), no_gc);
        if !vector::<u8, allocator<u8>>::empty(&raw const one_byte_buffer) {
            copy_chars_u8_u16_2(
                chars,
                vector::<u8, allocator<u8>>::data_mut(&raw mut one_byte_buffer),
                vector::<u8, allocator<u8>>::size(&raw const one_byte_buffer),
            );
            chars = chars.add(vector::<u8, allocator<u8>>::size(&raw const one_byte_buffer));
        }
        if !vector::<u16, allocator<u16>>::empty(&raw const two_byte_buffer) {
            copy_chars_u16_u16(
                chars,
                vector::<u16, allocator<u16>>::data_mut(&raw mut two_byte_buffer),
                vector::<u16, allocator<u16>>::size(&raw const two_byte_buffer),
            );
        }
        MaybeDirectHandle::from_direct_handle_seq_two_byte_string(result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResizableBuffer {
    pub data: *mut u8,
    pub capacity: usize,
    pub size: usize,
    pub max_capacity: usize,
}

impl ResizableBuffer {
    #[inline]
    pub unsafe fn new(initial_capacity: usize, max_capacity: usize) -> Self {
        // Check that `max_capacity` is not so large that `capacity * 2`
        // could overflow.
        Self {
            data: rt::operator_new_array(rt::array_size::<u8>(initial_capacity, 0)) as *mut u8,
            capacity: initial_capacity,
            size: 0,
            max_capacity,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*this).data.is_null() {
            rt::operator_delete_array((*this).data as *mut rt::c_void);
        }
    }

    #[inline]
    pub unsafe fn try_push_back_i8(this: *mut Self, args: i8, args_2: i8, args_3: i8) -> bool {
        let arg_count: usize = 3;
        if (*this).size.wrapping_add(arg_count) > (*this).capacity {
            if !Self::try_expand(this, arg_count) {
                return false;
            }
        }
        *(*this).data.add({
            let v = (*this).size;
            (*this).size = v.wrapping_add(1);
            v
        }) = args as u8;
        *(*this).data.add({
            let v = (*this).size;
            (*this).size = v.wrapping_add(1);
            v
        }) = args_2 as u8;
        *(*this).data.add({
            let v = (*this).size;
            (*this).size = v.wrapping_add(1);
            v
        }) = args_3 as u8;
        true
    }

    #[inline]
    pub unsafe fn try_push_back_u8(this: *mut Self, args: u8) -> bool {
        let arg_count: usize = 1;
        if (*this).size.wrapping_add(arg_count) > (*this).capacity {
            if !Self::try_expand(this, arg_count) {
                return false;
            }
        }
        *(*this).data.add({
            let v = (*this).size;
            (*this).size = v.wrapping_add(1);
            v
        }) = args;
        true
    }

    #[inline]
    pub unsafe fn try_push_back_u16(this: *mut Self, args: u16) -> bool {
        let arg_count: usize = 1;
        if (*this).size.wrapping_add(arg_count) > (*this).capacity {
            if !Self::try_expand(this, arg_count) {
                return false;
            }
        }
        *(*this).data.add({
            let v = (*this).size;
            (*this).size = v.wrapping_add(1);
            v
        }) = args as u8;
        true
    }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *const u8 { (*this).data }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { (*this).size }

    #[inline]
    pub unsafe fn try_expand(this: *mut Self, required_size: usize) -> bool {
        let minimum_capacity = (*this).size.wrapping_add(required_size);
        let new_capacity = (*this).capacity.wrapping_mul(2).wrapping_add(required_size).min((*this).max_capacity);
        if new_capacity < minimum_capacity {
            return false;
        }
        let new_data = rt::operator_new_array(rt::array_size::<u8>(new_capacity, 0)) as *mut u8;
        rt::memcpy(new_data as *mut rt::c_void, (*this).data as *const rt::c_void, (*this).size * size_of::<u8>());
        if !(*this).data.is_null() {
            rt::operator_delete_array((*this).data as *mut rt::c_void);
        }
        (*this).data = new_data;
        (*this).capacity = new_capacity;
        true
    }
}

impl rt::Destroy for ResizableBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResizableBuffer) { ResizableBuffer::destroy(this) }
}

rt::forward!(ResizableBuffer as Data<*const ResizableBuffer, *const u8>: data(this: *const Self) -> *const u8 = Self::data);
rt::forward!(ResizableBuffer as Size: size(this: *const Self) -> usize = Self::size);

pub unsafe fn is_unescape_predicate_in_uri_component(c: u16) -> bool {
    if is_alpha_numeric(c as u32) {
        return true;
    }
    match c {
        33 /* '!' */ | 39 /* '\'' */ | 40 /* '(' */ | 41 /* ')' */ | 42 /* '*' */ | 45 /* '-' */ | 46 /* '.' */ | 95 /* '_' */ | 126 /* '~' */ => true,
        _ => false,
    }
}

pub unsafe fn is_uri_separator(c: u16) -> bool {
    match c {
        35 /* '#' */ | 58 /* ':' */ | 59 /* ';' */ | 47 /* '/' */ | 63 /* '?' */ | 36 /* '$' */ | 38 /* '&' */ | 43 /* '+' */ | 44 /* ',' */ | 64 /* '@' */ | 61 /* '=' */ => true,
        _ => false,
    }
}

pub unsafe fn add_encoded_octet_to_buffer(octet: u8, buffer: *mut ResizableBuffer) -> bool {
    ResizableBuffer::try_push_back_i8(
        buffer,
        b'%' as i8,
        hex_char_of_value(octet as i32 >> 4),
        hex_char_of_value((octet & 0x0F) as i32),
    )
}

pub unsafe fn encode(c: u32, buffer: *mut ResizableBuffer) -> bool {
    let mut s: [i8; 4] = [0; 4];
    let number_of_bytes = Utf8::encode(&raw mut s as *mut i8, c, Utf16::NO_PREVIOUS_CHARACTER, false) as i32;
    for k in 0..number_of_bytes {
        if !add_encoded_octet_to_buffer(*(&raw mut s as *mut i8).offset(k as isize) as u8, buffer) {
            return false;
        }
    }
    true
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum EncodeStatus {
    Success,
    UriError,
    AllocationFailure,
}

pub unsafe fn encode_helper_one_byte(
    uri_content: ConstVector<u8>,
    is_uri: bool,
    buffer: *mut ResizableBuffer,
) -> EncodeStatus {
    for c in rt::values(uri_content.begin(), uri_content.end()) {
        if is_unescape_predicate_in_uri_component(c as u16) || (is_uri && is_uri_separator(c as u16)) {
            if !ResizableBuffer::try_push_back_u8(buffer, c) {
                return EncodeStatus::AllocationFailure;
            }
        } else if !encode(c as u32, buffer) {
            return EncodeStatus::AllocationFailure;
        }
    }
    EncodeStatus::Success
}

pub unsafe fn encode_helper_two_byte(
    uri_content: ConstVector<u16>,
    is_uri: bool,
    buffer: *mut ResizableBuffer,
) -> EncodeStatus {
    let mut k: i32 = 0;
    while k < uri_content.length() {
        'next: {
            let cc1 = *uri_content.index(k as usize);
            if Utf16::is_lead_surrogate(cc1 as i32) {
                k += 1;
                if k >= uri_content.length() {
                    // A lead surrogate was found without a tail surrogate.
                    return EncodeStatus::UriError;
                }
                let cc2 = *uri_content.index(k as usize);
                if !Utf16::is_trail_surrogate(cc2 as i32) {
                    // A lead surrogate was found without a tail surrogate.
                    return EncodeStatus::UriError;
                }
                if !encode(Utf16::combine_surrogate_pair(cc1 as u32, cc2 as u32) as u32, buffer) {
                    return EncodeStatus::AllocationFailure;
                }
                break 'next;
            }
            if Utf16::is_trail_surrogate(cc1 as i32) {
                // A tail surrogate was found without a preceding lead surrogate.
                return EncodeStatus::UriError;
            }
            if is_unescape_predicate_in_uri_component(cc1) || (is_uri && is_uri_separator(cc1)) {
                if !ResizableBuffer::try_push_back_u16(buffer, cc1) {
                    return EncodeStatus::AllocationFailure;
                }
            } else if !encode(cc1 as u32, buffer) {
                return EncodeStatus::AllocationFailure;
            }
        }
        k = k.wrapping_add(1);
    }
    EncodeStatus::Success
}

pub unsafe fn encode_helper(uri: DirectHandle<String>, is_uri: bool, buffer: *mut ResizableBuffer) -> EncodeStatus {
    let no_gc = DisallowGarbageCollection::new();
    let mut uri_content = rt::room!(FlatContent);
    String::get_flat_content(&raw mut uri_content, uri.arrow().arrow().arrow(), &raw const no_gc);
    if FlatContent::is_one_byte(&raw const uri_content) {
        return encode_helper_one_byte(FlatContent::to_one_byte_vector(&raw const uri_content), is_uri, buffer);
    }
    encode_helper_two_byte(FlatContent::to_uc16_vector(&raw const uri_content), is_uri, buffer)
}

impl Uri {
    pub unsafe fn encode(
        isolate: *mut Isolate,
        mut uri: DirectHandle<String>,
        is_uri: bool,
    ) -> MaybeDirectHandle<String> {
        uri = String::flatten_isolate_string_direct_handle(isolate, uri, AllocationType::Young);
        rt::scoped!(
            ResizableBuffer,
            buffer = ResizableBuffer::new(
                String::length(uri.arrow().arrow().arrow()) as usize,
                v8_primitive::String::MAX_LENGTH as usize
            )
        );
        let status = encode_helper(uri, is_uri, &raw mut buffer);
        match status {
            EncodeStatus::Success => {
                return MaybeDirectHandle::<String>::from_maybe_handle(
                    FactoryBase::<Factory>::new_string_from_one_byte(
                        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                        vector_of_ref::<ResizableBuffer, ConstVector<u8>, *const u8>(&raw mut buffer),
                        AllocationType::Young,
                    ),
                );
            }
            EncodeStatus::UriError => {
                Isolate::throw(
                    isolate,
                    TaggedObject::from_tagged_impl(
                        Factory::new_error_js_function_js_function(
                            Isolate::factory(isolate),
                            DirectHandle::<JSFunction>::from_handle(Isolate::uri_error_function(isolate)),
                            MessageTemplate::URIMalformed,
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
            EncodeStatus::AllocationFailure => {
                Isolate::throw(
                    isolate,
                    Factory::new_invalid_string_length_error(Isolate::factory(isolate)).deref_object(),
                    std::ptr::null_mut::<MessageLocation>(),
                    false,
                );
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
    }
}

pub unsafe fn unescape_char_u8(vector: ConstVector<u8>, i: i32, length: i32, step: *mut i32) -> i32 {
    let character = *vector.index(i as usize) as u16;
    let mut hi: i32 = 0;
    let mut lo: i32 = 0;
    if character == b'%' as u16
        && i <= length.wrapping_sub(6)
        && *vector.index(i.wrapping_add(1) as usize) == b'u'
        && {
            hi = two_digit_hex(
                *vector.index(i.wrapping_add(2) as usize) as u16,
                *vector.index(i.wrapping_add(3) as usize) as u16,
            );
            hi
        } > -1
        && {
            lo = two_digit_hex(
                *vector.index(i.wrapping_add(4) as usize) as u16,
                *vector.index(i.wrapping_add(5) as usize) as u16,
            );
            lo
        } > -1
    {
        *step = 6;
        (hi << 8).wrapping_add(lo)
    } else if character == b'%' as u16 && i <= length.wrapping_sub(3) && {
        lo = two_digit_hex(
            *vector.index(i.wrapping_add(1) as usize) as u16,
            *vector.index(i.wrapping_add(2) as usize) as u16,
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

pub unsafe fn unescape_char_u16(vector: ConstVector<u16>, i: i32, length: i32, step: *mut i32) -> i32 {
    let character = *vector.index(i as usize);
    let mut hi: i32 = 0;
    let mut lo: i32 = 0;
    if character == b'%' as u16
        && i <= length.wrapping_sub(6)
        && *vector.index(i.wrapping_add(1) as usize) == b'u' as u16
        && {
            hi = two_digit_hex(*vector.index(i.wrapping_add(2) as usize), *vector.index(i.wrapping_add(3) as usize));
            hi
        } > -1
        && {
            lo = two_digit_hex(*vector.index(i.wrapping_add(4) as usize), *vector.index(i.wrapping_add(5) as usize));
            lo
        } > -1
    {
        *step = 6;
        (hi << 8).wrapping_add(lo)
    } else if character == b'%' as u16 && i <= length.wrapping_sub(3) && {
        lo = two_digit_hex(*vector.index(i.wrapping_add(1) as usize), *vector.index(i.wrapping_add(2) as usize));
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

rt::forward!(ConstVector<u8> as UnescapeChar: unescape_char(vector: Self, i: i32, length: i32, step: *mut i32) -> i32 = unescape_char_u8);
rt::forward!(ConstVector<u16> as UnescapeChar: unescape_char(vector: Self, i: i32, length: i32, step: *mut i32) -> i32 = unescape_char_u16);

pub trait UnescapeChar: Sized {
    unsafe fn unescape_char(vector: Self, i: i32, length: i32, step: *mut i32) -> i32;
}

pub unsafe fn unescape_slow<Char: Copy>(
    isolate: *mut Isolate,
    string: DirectHandle<String>,
    start_index: i32,
) -> MaybeHandle<String>
where
    String: GetCharVector<Char>,
    ConstVector<Char>: UnescapeChar,
{
    let mut one_byte = true;
    let length = String::length(string.arrow().arrow().arrow());
    let mut unescaped_length: i32 = 0;
    let no_gc = DisallowGarbageCollection::new();
    let vector = <String as GetCharVector<Char>>::get_char_vector(string.arrow().arrow().arrow(), &raw const no_gc);
    let mut i = start_index as u32;
    while i < length {
        let mut step: i32 = 0;
        if <ConstVector<Char> as UnescapeChar>::unescape_char(vector, i as i32, length as i32, &raw mut step)
            > String::MAX_ONE_BYTE_CHAR_CODE
        {
            one_byte = false;
        }
        i = i.wrapping_add(step as u32);
        unescaped_length = unescaped_length.wrapping_add(1);
    }
    let first_part = Factory::new_proper_sub_string(Isolate::factory(isolate), string, 0, start_index as u32);
    let mut dest_position: i32 = 0;
    let second_part: Handle<String> = if one_byte {
        let dest = FactoryBase::<Factory>::new_raw_one_byte_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            unescaped_length as u32,
            AllocationType::Young,
            AllocationHint::new(),
        )
        .to_handle_checked();
        let no_gc = DisallowGarbageCollection::new();
        let vector = <String as GetCharVector<Char>>::get_char_vector(string.arrow().arrow().arrow(), &raw const no_gc);
        let mut i = start_index as u32;
        while i < length {
            let mut step: i32 = 0;
            SeqOneByteString::seq_one_byte_string_set(
                dest.arrow().arrow(),
                dest_position as u32,
                <ConstVector<Char> as UnescapeChar>::unescape_char(vector, i as i32, length as i32, &raw mut step)
                    as u16,
            );
            i = i.wrapping_add(step as u32);
            dest_position = dest_position.wrapping_add(1);
        }
        Handle::<String>::from_handle::<SeqOneByteString>(dest)
    } else {
        let dest = FactoryBase::<Factory>::new_raw_two_byte_string(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            unescaped_length as u32,
            AllocationType::Young,
            AllocationHint::new(),
        )
        .to_handle_checked();
        let no_gc = DisallowGarbageCollection::new();
        let vector = <String as GetCharVector<Char>>::get_char_vector(string.arrow().arrow().arrow(), &raw const no_gc);
        let mut i = start_index as u32;
        while i < length {
            let mut step: i32 = 0;
            SeqTwoByteString::seq_two_byte_string_set(
                dest.arrow().arrow(),
                dest_position as u32,
                <ConstVector<Char> as UnescapeChar>::unescape_char(vector, i as i32, length as i32, &raw mut step)
                    as u16,
            );
            i = i.wrapping_add(step as u32);
            dest_position = dest_position.wrapping_add(1);
        }
        Handle::<String>::from_handle::<SeqTwoByteString>(dest)
    };
    FactoryBase::<Factory>::new_cons_string_left_handle(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        first_part,
        second_part,
        AllocationType::Young,
    )
}

pub unsafe fn is_not_escaped(c: u16) -> bool {
    if is_alpha_numeric(c as u32) {
        return true;
    }
    //  @*_+-./
    match c {
        64 /* '@' */ | 42 /* '*' */ | 95 /* '_' */ | 43 /* '+' */ | 45 /* '-' */ | 46 /* '.' */ | 47 /* '/' */ => true,
        _ => false,
    }
}

pub unsafe fn unescape_private<Char: Copy>(isolate: *mut Isolate, source: Handle<String>) -> MaybeHandle<String>
where
    StringSearch<u8, Char>: New<u8>,
    String: GetCharVector<Char>,
    ConstVector<Char>: UnescapeChar,
{
    let no_gc = DisallowGarbageCollection::new();
    let mut search =
        <StringSearch<u8, Char> as New<u8>>::new(isolate, static_one_byte_vector::<2>(rt::literal(b"%\0")));
    let index = StringSearch::<u8, Char>::search(
        &raw mut search,
        <String as GetCharVector<Char>>::get_char_vector(source.arrow().arrow(), &raw const no_gc),
        0,
    );
    if index < 0 {
        return MaybeHandle::from_handle::<String>(source);
    }
    unescape_slow::<Char>(isolate, DirectHandle::<String>::from_handle(source), index)
}

pub unsafe fn escape_private_u8(isolate: *mut Isolate, string: Handle<String>) -> MaybeHandle<String> {
    let mut escaped_length: u32 = 0;
    let length = String::length(string.arrow().arrow());
    let no_gc = DisallowGarbageCollection::new();
    let vector = String::get_char_vector(string.arrow().arrow(), &raw const no_gc);
    for i in 0..length {
        let c = *vector.index(i as usize) as u16;
        if c >= 256 {
            escaped_length = escaped_length.wrapping_add(6);
        } else if is_not_escaped(c) {
            escaped_length = escaped_length.wrapping_add(1);
        } else {
            escaped_length = escaped_length.wrapping_add(3);
        }
        // We don't allow strings that are longer than a maximal length.
        if escaped_length > String::MAX_LENGTH {
            // Provoke exception.
            break;
        }
    }
    // No length change implies no change.  Return original string if no change.
    if escaped_length == length {
        return MaybeHandle::from_handle::<String>(string);
    }
    let mut dest = Handle::<SeqOneByteString>::new();
    if !FactoryBase::<Factory>::new_raw_one_byte_string(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        escaped_length,
        AllocationType::Young,
        AllocationHint::new(),
    )
    .to(&raw mut dest)
    {
        return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let mut dest_position: i32 = 0;
    let no_gc = DisallowGarbageCollection::new();
    let vector = String::get_char_vector(string.arrow().arrow(), &raw const no_gc);
    for i in 0..length {
        let c = *vector.index(i as usize) as u16;
        if c >= 256 {
            SeqOneByteString::seq_one_byte_string_set(dest.arrow().arrow(), dest_position as u32, b'%' as u16);
            SeqOneByteString::seq_one_byte_string_set(
                dest.arrow().arrow(),
                dest_position.wrapping_add(1) as u32,
                b'u' as u16,
            );
            SeqOneByteString::seq_one_byte_string_set(
                dest.arrow().arrow(),
                dest_position.wrapping_add(2) as u32,
                hex_char_of_value(c as i32 >> 12) as u16,
            );
            SeqOneByteString::seq_one_byte_string_set(
                dest.arrow().arrow(),
                dest_position.wrapping_add(3) as u32,
                hex_char_of_value((c as i32 >> 8) & 0xF) as u16,
            );
            SeqOneByteString::seq_one_byte_string_set(
                dest.arrow().arrow(),
                dest_position.wrapping_add(4) as u32,
                hex_char_of_value((c as i32 >> 4) & 0xF) as u16,
            );
            SeqOneByteString::seq_one_byte_string_set(
                dest.arrow().arrow(),
                dest_position.wrapping_add(5) as u32,
                hex_char_of_value((c & 0xF) as i32) as u16,
            );
            dest_position = dest_position.wrapping_add(6);
        } else if is_not_escaped(c) {
            SeqOneByteString::seq_one_byte_string_set(dest.arrow().arrow(), dest_position as u32, c);
            dest_position = dest_position.wrapping_add(1);
        } else {
            SeqOneByteString::seq_one_byte_string_set(dest.arrow().arrow(), dest_position as u32, b'%' as u16);
            SeqOneByteString::seq_one_byte_string_set(
                dest.arrow().arrow(),
                dest_position.wrapping_add(1) as u32,
                hex_char_of_value(c as i32 >> 4) as u16,
            );
            SeqOneByteString::seq_one_byte_string_set(
                dest.arrow().arrow(),
                dest_position.wrapping_add(2) as u32,
                hex_char_of_value((c & 0xF) as i32) as u16,
            );
            dest_position = dest_position.wrapping_add(3);
        }
    }
    MaybeHandle::from_handle::<SeqOneByteString>(dest)
}

pub unsafe fn escape_private_u16(isolate: *mut Isolate, string: Handle<String>) -> MaybeHandle<String> {
    let mut escaped_length: u32 = 0;
    let length = String::length(string.arrow().arrow());
    let no_gc = DisallowGarbageCollection::new();
    let vector = String::get_char_vector_u16(string.arrow().arrow(), &raw const no_gc);
    for i in 0..length {
        let c = *vector.index(i as usize);
        if c >= 256 {
            escaped_length = escaped_length.wrapping_add(6);
        } else if is_not_escaped(c) {
            escaped_length = escaped_length.wrapping_add(1);
        } else {
            escaped_length = escaped_length.wrapping_add(3);
        }
        // We don't allow strings that are longer than a maximal length.
        if escaped_length > String::MAX_LENGTH {
            // Provoke exception.
            break;
        }
    }
    // No length change implies no change.  Return original string if no change.
    if escaped_length == length {
        return MaybeHandle::from_handle::<String>(string);
    }
    let mut dest = Handle::<SeqOneByteString>::new();
    if !FactoryBase::<Factory>::new_raw_one_byte_string(
        Isolate::factory(isolate) as *mut FactoryBase<Factory>,
        escaped_length,
        AllocationType::Young,
        AllocationHint::new(),
    )
    .to(&raw mut dest)
    {
        return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
    }
    let mut dest_position: i32 = 0;
    let no_gc = DisallowGarbageCollection::new();
    let vector = String::get_char_vector_u16(string.arrow().arrow(), &raw const no_gc);
    for i in 0..length {
        let c = *vector.index(i as usize);
        if c >= 256 {
            SeqOneByteString::seq_one_byte_string_set(dest.arrow().arrow(), dest_position as u32, b'%' as u16);
            SeqOneByteString::seq_one_byte_string_set(
                dest.arrow().arrow(),
                dest_position.wrapping_add(1) as u32,
                b'u' as u16,
            );
            SeqOneByteString::seq_one_byte_string_set(
                dest.arrow().arrow(),
                dest_position.wrapping_add(2) as u32,
                hex_char_of_value(c as i32 >> 12) as u16,
            );
            SeqOneByteString::seq_one_byte_string_set(
                dest.arrow().arrow(),
                dest_position.wrapping_add(3) as u32,
                hex_char_of_value((c as i32 >> 8) & 0xF) as u16,
            );
            SeqOneByteString::seq_one_byte_string_set(
                dest.arrow().arrow(),
                dest_position.wrapping_add(4) as u32,
                hex_char_of_value((c as i32 >> 4) & 0xF) as u16,
            );
            SeqOneByteString::seq_one_byte_string_set(
                dest.arrow().arrow(),
                dest_position.wrapping_add(5) as u32,
                hex_char_of_value((c & 0xF) as i32) as u16,
            );
            dest_position = dest_position.wrapping_add(6);
        } else if is_not_escaped(c) {
            SeqOneByteString::seq_one_byte_string_set(dest.arrow().arrow(), dest_position as u32, c);
            dest_position = dest_position.wrapping_add(1);
        } else {
            SeqOneByteString::seq_one_byte_string_set(dest.arrow().arrow(), dest_position as u32, b'%' as u16);
            SeqOneByteString::seq_one_byte_string_set(
                dest.arrow().arrow(),
                dest_position.wrapping_add(1) as u32,
                hex_char_of_value(c as i32 >> 4) as u16,
            );
            SeqOneByteString::seq_one_byte_string_set(
                dest.arrow().arrow(),
                dest_position.wrapping_add(2) as u32,
                hex_char_of_value((c & 0xF) as i32) as u16,
            );
            dest_position = dest_position.wrapping_add(3);
        }
    }
    MaybeHandle::from_handle::<SeqOneByteString>(dest)
}

impl Uri {
    /// ES6 section B.2.1.1 escape (string)
    pub unsafe fn escape(isolate: *mut Isolate, mut string: Handle<String>) -> MaybeDirectHandle<String> {
        string = String::flatten_isolate_string_handle(isolate, string, AllocationType::Young);
        MaybeDirectHandle::from_maybe_handle(if String::is_one_byte_representation_underneath(string.deref()) {
            escape_private_u8(isolate, string)
        } else {
            escape_private_u16(isolate, string)
        })
    }

    /// ES6 section B.2.1.2 unescape (string)
    pub unsafe fn unescape(isolate: *mut Isolate, mut string: Handle<String>) -> MaybeDirectHandle<String> {
        string = String::flatten_isolate_string_handle(isolate, string, AllocationType::Young);
        MaybeDirectHandle::from_maybe_handle(if String::is_one_byte_representation_underneath(string.deref()) {
            unescape_private::<u8>(isolate, string)
        } else {
            unescape_private::<u16>(isolate, string)
        })
    }
}
