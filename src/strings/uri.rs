// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/strings/uri.cc, src/strings/uri.h

use crate::include::v8_primitive;
use crate::include::v8_maybe::NULL_MAYBE;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::base::strings::{hex_char_of_value, hex_value};
use crate::src::base::vector::{Vector, static_one_byte_vector, vector_of};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationHint, AllocationType};
use crate::src::common::message_template::MessageTemplate;
use crate::src::execution::isolate::{Isolate, assign_return_on_exception_3, throw_new_error};
use crate::src::handles::handles::{DirectHandle, Handle_2};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::json::json_stringifier::GetCharVector;
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::string::{FlatContent, SeqOneByteString, SeqTwoByteString, String};
use crate::src::regexp::regexp::New;
use crate::src::strings::char_predicates::is_alpha_numeric;
use crate::src::strings::string_search::StringSearch;
use crate::src::strings::unicode::{Utf16, Utf8};
use crate::src::utils::memcopy::{copy_chars_u16_u16, copy_chars_u8_u16_2};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Uri {
    pub _empty: u8,
}

impl Uri {
    /// ES6 section 18.2.6.2 decodeURI (encodedURI)
    #[inline]
    pub unsafe fn decode_uri(isolate: Ptr<Isolate>, uri: DirectHandle<String>) -> MaybeDirectHandle<String> {
        Self::decode(isolate, uri, true)
    }

    /// ES6 section 18.2.6.3 decodeURIComponent (encodedURIComponent)
    #[inline]
    pub unsafe fn decode_uri_component(
        isolate: Ptr<Isolate>,
        component: DirectHandle<String>,
    ) -> MaybeDirectHandle<String> {
        Self::decode(isolate, component, false)
    }

    /// ES6 section 18.2.6.4 encodeURI (uri)
    #[inline]
    pub unsafe fn encode_uri(isolate: Ptr<Isolate>, uri: DirectHandle<String>) -> MaybeDirectHandle<String> {
        Self::encode(isolate, uri, true)
    }

    /// ES6 section 18.2.6.5 encodeURIComponent (uriComponent)
    #[inline]
    pub unsafe fn encode_uri_component(
        isolate: Ptr<Isolate>,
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

pub unsafe fn is_replacement_character(octets: Ptr<u8>, length: i32) -> bool {
    // The replacement character is at codepoint U+FFFD in the Unicode Specials
    // table. Its UTF-8 encoding is 0xEF 0xBF 0xBD.
    if length != 3 || *octets.add(0) != 0xEF || *octets.add(1) != 0xBF || *octets.add(2) != 0xBD {
        return false;
    }
    true
}

pub unsafe fn decode_octets(octets: Ptr<u8>, length: i32, buffer: Ptr<vector<u16, allocator<u16>>>) -> bool {
    let mut cursor: usize = 0;
    let value = Utf8::value_of(octets, length as usize, cursor.p());
    if value == Utf8::BAD_CHAR && !is_replacement_character(octets, length) {
        return false;
    }
    if value <= Utf16::MAX_NON_SURROGATE_CHAR_CODE {
        buffer.push_back_move(value as u16);
    } else {
        buffer.push_back_move(Utf16::lead_surrogate(value));
        buffer.push_back_move(Utf16::trail_surrogate(value));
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
    uri_content: Ptr<FlatContent>,
    index: i32,
    is_uri: bool,
    buffer: Ptr<vector<u8, allocator<u8>>>,
) {
    if is_uri && is_reserved_predicate(decoded) {
        buffer.push_back_move(b'%');
        let first = uri_content.get(index.wrapping_add(1) as u32);
        let second = uri_content.get(index.wrapping_add(2) as u32);
        // DCHECK_GT(std::numeric_limits<T>::max(), first);
        // DCHECK_GT(std::numeric_limits<T>::max(), second);
        buffer.push_back_move(first as u8);
        buffer.push_back_move(second as u8);
    } else {
        buffer.push_back_move(decoded as u8);
    }
}

pub unsafe fn add_to_buffer_u16(
    decoded: u16,
    uri_content: Ptr<FlatContent>,
    index: i32,
    is_uri: bool,
    buffer: Ptr<vector<u16, allocator<u16>>>,
) {
    if is_uri && is_reserved_predicate(decoded) {
        buffer.push_back_move(b'%' as u16);
        let first = uri_content.get(index.wrapping_add(1) as u32);
        let second = uri_content.get(index.wrapping_add(2) as u32);
        // DCHECK_GT(std::numeric_limits<T>::max(), first);
        // DCHECK_GT(std::numeric_limits<T>::max(), second);
        buffer.push_back_copy(first);
        buffer.push_back_copy(second);
    } else {
        buffer.push_back_copy(decoded);
    }
}

pub unsafe fn into_two_byte(
    index: i32,
    is_uri: bool,
    uri_length: i32,
    uri_content: Ptr<FlatContent>,
    buffer: Ptr<vector<u16, allocator<u16>>>,
) -> bool {
    let mut k = index;
    while k < uri_length {
        let code = uri_content.get(k as u32);
        if code == b'%' as u16 {
            let mut two_digits: i32 = 0;
            if k.wrapping_add(2) >= uri_length || {
                two_digits =
                    two_digit_hex(uri_content.get(k.wrapping_add(1) as u32), uri_content.get(k.wrapping_add(2) as u32));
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
                    if uri_content.get({
                        k = k.wrapping_add(1);
                        k
                    } as u32)
                        != b'%' as u16
                        || {
                            two_digits = two_digit_hex(
                                uri_content.get(k.wrapping_add(1) as u32),
                                uri_content.get(k.wrapping_add(2) as u32),
                            );
                            two_digits
                        } < 0
                    {
                        return false;
                    }
                    k = k.wrapping_add(2);
                    let continuation_byte = two_digits as u16;
                    *octets.p().cast::<u8>().offset(number_of_continuation_bytes as isize).m() =
                        continuation_byte as u8;
                }
                if !decode_octets(octets.p().cast(), number_of_continuation_bytes, buffer) {
                    return false;
                }
            } else {
                add_to_buffer_u16(decoded, uri_content, k.wrapping_sub(2), is_uri, buffer);
            }
        } else {
            buffer.push_back_copy(code);
        }
        k = k.wrapping_add(1);
    }
    true
}

pub unsafe fn into_one_and_two_byte(
    uri: DirectHandle<String>,
    is_uri: bool,
    one_byte_buffer: Ptr<vector<u8, allocator<u8>>>,
    two_byte_buffer: Ptr<vector<u16, allocator<u16>>>,
) -> bool {
    let no_gc = DisallowGarbageCollection::new();
    rt::local!(FlatContent, mut uri_content = uri.get_flat_content(no_gc.p()));
    let uri_length = uri.length() as i32;
    let mut k: i32 = 0;
    while k < uri_length {
        let code = uri_content.get(k as u32);
        if code == b'%' as u16 {
            let mut two_digits: i32 = 0;
            if k.wrapping_add(2) >= uri_length || {
                two_digits =
                    two_digit_hex(uri_content.get(k.wrapping_add(1) as u32), uri_content.get(k.wrapping_add(2) as u32));
                two_digits
            } < 0
            {
                return false;
            }
            let decoded = two_digits as u16;
            if decoded as u32 > Utf8::MAX_ONE_BYTE_CHAR {
                return into_two_byte(k, is_uri, uri_length, uri_content.p(), two_byte_buffer);
            }
            add_to_buffer_u8(decoded, uri_content.p(), k, is_uri, one_byte_buffer);
            k = k.wrapping_add(2);
        } else {
            if code as u32 > Utf8::MAX_ONE_BYTE_CHAR {
                return into_two_byte(k, is_uri, uri_length, uri_content.p(), two_byte_buffer);
            }
            one_byte_buffer.push_back_move(code as u8);
        }
        k = k.wrapping_add(1);
    }
    true
}

impl Uri {
    pub unsafe fn decode(
        isolate: Ptr<Isolate>,
        mut uri: DirectHandle<String>,
        is_uri: bool,
    ) -> MaybeDirectHandle<String> {
        uri = String::flatten_isolate_string_direct_handle(isolate, uri, AllocationType::Young);
        rt::scoped!(vector<u8, allocator<u8>>, one_byte_buffer = vector::<u8, allocator<u8>>::new());
        rt::scoped!(vector<u16, allocator<u16>>, two_byte_buffer = vector::<u16, allocator<u16>>::new());
        if !into_one_and_two_byte(uri, is_uri, one_byte_buffer.p(), two_byte_buffer.p()) {
            throw_new_error!(
                isolate,
                new_error_js_function_js_function(
                    <DirectHandle<JSFunction>>::from_handle(isolate.uri_error_function()),
                    MessageTemplate::URIMalformed
                )
            );
        }
        if two_byte_buffer.empty() {
            return MaybeDirectHandle::from_maybe_handle(
                isolate
                    .factory()
                    .new_string_from_one_byte(vector_of(one_byte_buffer.p()).to_vector(), AllocationType::Young),
            );
        }
        let mut result = <DirectHandle<SeqTwoByteString>>::new();
        let result_length = one_byte_buffer.size().wrapping_add(two_byte_buffer.size()) as u32;
        if !isolate
            .factory()
            .new_raw_two_byte_string(result_length, AllocationType::Young, AllocationHint::new())
            .to_direct_handle_direct_handle_ptr(result.p())
        {
            return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let no_gc = DisallowGarbageCollection::new();
        let mut chars = result.get_chars(no_gc);
        if !one_byte_buffer.empty() {
            copy_chars_u8_u16_2(chars.raw(), one_byte_buffer.data_mut().raw(), one_byte_buffer.size());
            chars = chars.add(one_byte_buffer.size());
        }
        if !two_byte_buffer.empty() {
            copy_chars_u16_u16(chars.raw(), two_byte_buffer.data_mut().raw(), two_byte_buffer.size());
        }
        MaybeDirectHandle::from_direct_handle_seq_two_byte_string(result)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResizableBuffer {
    pub data: Ptr<u8>,
    pub capacity: usize,
    pub size: usize,
    pub max_capacity: usize,
}

impl ResizableBuffer {
    #[inline]
    pub unsafe fn new(initial_capacity: usize, max_capacity: usize) -> Self {
        // DCHECK_LE(capacity, max_capacity);
        // Check that `max_capacity` is not so large that `capacity * 2`
        // could overflow.
        // DCHECK_LE(max_capacity, std::numeric_limits<size_t>::max() / 2);
        Self {
            data: rt::operator_new_array(rt::array_size::<u8>(initial_capacity, 0)).cast(),
            capacity: initial_capacity,
            size: 0,
            max_capacity,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.data.is_null() {
            rt::operator_delete_array(self.data.cast::<rt::c_void>());
        }
    }

    #[inline]
    pub unsafe fn try_push_back_i8(&self, args: i8, args_2: i8, args_3: i8) -> bool {
        let arg_count: usize = 3;
        if self.size.wrapping_add(arg_count) > self.capacity {
            if !self.try_expand(arg_count) {
                return false;
            }
        }
        *self
            .data
            .add({
                let v = self.size;
                self.m().size = v.wrapping_add(1);
                v
            })
            .m() = args as u8;
        *self
            .data
            .add({
                let v = self.size;
                self.m().size = v.wrapping_add(1);
                v
            })
            .m() = args_2 as u8;
        *self
            .data
            .add({
                let v = self.size;
                self.m().size = v.wrapping_add(1);
                v
            })
            .m() = args_3 as u8;
        true
    }

    #[inline]
    pub unsafe fn try_push_back_u8(&self, args: u8) -> bool {
        let arg_count: usize = 1;
        if self.size.wrapping_add(arg_count) > self.capacity {
            if !self.try_expand(arg_count) {
                return false;
            }
        }
        *self
            .data
            .add({
                let v = self.size;
                self.m().size = v.wrapping_add(1);
                v
            })
            .m() = args;
        true
    }

    #[inline]
    pub unsafe fn try_push_back_u16(&self, args: u16) -> bool {
        let arg_count: usize = 1;
        if self.size.wrapping_add(arg_count) > self.capacity {
            if !self.try_expand(arg_count) {
                return false;
            }
        }
        *self
            .data
            .add({
                let v = self.size;
                self.m().size = v.wrapping_add(1);
                v
            })
            .m() = args as u8;
        true
    }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<u8> { self.data }

    #[inline]
    pub unsafe fn size(&self) -> usize { self.size }

    #[inline]
    pub unsafe fn try_expand(&self, required_size: usize) -> bool {
        let minimum_capacity = self.size.wrapping_add(required_size);
        let new_capacity = self.capacity.wrapping_mul(2).wrapping_add(required_size).min(self.max_capacity);
        if new_capacity < minimum_capacity {
            return false;
        }
        let new_data = rt::operator_new_array(rt::array_size::<u8>(new_capacity, 0)).cast::<u8>();
        rt::memcpy(
            new_data.cast::<rt::c_void>(),
            self.data.cast::<rt::c_void>(),
            self.size.wrapping_mul(size_of::<u8>()),
        );
        if !self.data.is_null() {
            rt::operator_delete_array(self.data.cast::<rt::c_void>());
        }
        self.m().data = new_data;
        self.m().capacity = new_capacity;
        true
    }
}

impl rt::Destroy for ResizableBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ResizableBuffer) { ResizableBuffer::destroy(&*this) }
}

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

pub unsafe fn add_encoded_octet_to_buffer(octet: u8, buffer: Ptr<ResizableBuffer>) -> bool {
    buffer.try_push_back_i8(b'%' as i8, hex_char_of_value(octet as i32 >> 4), hex_char_of_value((octet & 0x0F) as i32))
}

pub unsafe fn encode(c: u32, buffer: Ptr<ResizableBuffer>) -> bool {
    let mut s: [i8; 4] = [0; 4];
    let number_of_bytes = Utf8::encode(s.p().cast(), c, Utf16::NO_PREVIOUS_CHARACTER, false) as i32;
    for k in 0..number_of_bytes {
        if !add_encoded_octet_to_buffer(*s.p().cast::<i8>().offset(k as isize) as u8, buffer) {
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
    uri_content: Vector<u8>,
    is_uri: bool,
    buffer: Ptr<ResizableBuffer>,
) -> EncodeStatus {
    for c in rt::values(uri_content.begin(), uri_content.end()) {
        if is_unescape_predicate_in_uri_component(c as u16) || (is_uri && is_uri_separator(c as u16)) {
            if !buffer.try_push_back_u8(c) {
                return EncodeStatus::AllocationFailure;
            }
        } else if !encode(c as u32, buffer) {
            return EncodeStatus::AllocationFailure;
        }
    }
    EncodeStatus::Success
}

pub unsafe fn encode_helper_two_byte(
    uri_content: Vector<u16>,
    is_uri: bool,
    buffer: Ptr<ResizableBuffer>,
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
                if !buffer.try_push_back_u16(cc1) {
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

pub unsafe fn encode_helper(uri: DirectHandle<String>, is_uri: bool, buffer: Ptr<ResizableBuffer>) -> EncodeStatus {
    let no_gc = DisallowGarbageCollection::new();
    rt::local!(FlatContent, mut uri_content = uri.get_flat_content(no_gc.p()));
    if uri_content.is_one_byte() {
        return encode_helper_one_byte(uri_content.to_one_byte_vector(), is_uri, buffer);
    }
    encode_helper_two_byte(uri_content.to_uc16_vector(), is_uri, buffer)
}

impl Uri {
    pub unsafe fn encode(
        isolate: Ptr<Isolate>,
        mut uri: DirectHandle<String>,
        is_uri: bool,
    ) -> MaybeDirectHandle<String> {
        uri = String::flatten_isolate_string_direct_handle(isolate, uri, AllocationType::Young);
        rt::scoped!(
            ResizableBuffer,
            buffer = ResizableBuffer::new(uri.length() as usize, v8_primitive::String::MAX_LENGTH as usize)
        );
        let status = encode_helper(uri, is_uri, buffer.p());
        match status {
            EncodeStatus::Success => {
                return MaybeDirectHandle::from_maybe_handle(
                    isolate.factory().new_string_from_one_byte(vector_of(buffer.p()), AllocationType::Young),
                );
            }
            EncodeStatus::UriError => {
                throw_new_error!(
                    isolate,
                    new_error_js_function_js_function(
                        <DirectHandle<JSFunction>>::from_handle(isolate.uri_error_function()),
                        MessageTemplate::URIMalformed
                    )
                );
            }
            EncodeStatus::AllocationFailure => {
                isolate.throw(isolate.factory().new_invalid_string_length_error().deref_object(), Ptr::null(), false);
                return MaybeDirectHandle::from_null_maybe_type(NULL_MAYBE);
            }
        }
    }
}

pub unsafe fn unescape_char_u8(vector: Vector<u8>, i: i32, length: i32, step: Ptr<i32>) -> i32 {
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
        *step.m() = 6;
        (hi << 8).wrapping_add(lo)
    } else if character == b'%' as u16 && i <= length.wrapping_sub(3) && {
        lo = two_digit_hex(
            *vector.index(i.wrapping_add(1) as usize) as u16,
            *vector.index(i.wrapping_add(2) as usize) as u16,
        );
        lo
    } > -1
    {
        *step.m() = 3;
        lo
    } else {
        *step.m() = 1;
        character as i32
    }
}

pub unsafe fn unescape_char_u16(vector: Vector<u16>, i: i32, length: i32, step: Ptr<i32>) -> i32 {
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
        *step.m() = 6;
        (hi << 8).wrapping_add(lo)
    } else if character == b'%' as u16 && i <= length.wrapping_sub(3) && {
        lo = two_digit_hex(*vector.index(i.wrapping_add(1) as usize), *vector.index(i.wrapping_add(2) as usize));
        lo
    } > -1
    {
        *step.m() = 3;
        lo
    } else {
        *step.m() = 1;
        character as i32
    }
}

rt::forward!(Vector<u8> as UnescapeChar: unescape_char(vector: Self, i: i32, length: i32, step: Ptr<i32>) -> i32 = unescape_char_u8);
rt::forward!(Vector<u16> as UnescapeChar: unescape_char(vector: Self, i: i32, length: i32, step: Ptr<i32>) -> i32 = unescape_char_u16);

pub trait UnescapeChar: Sized {
    unsafe fn unescape_char(vector: Self, i: i32, length: i32, step: Ptr<i32>) -> i32;
}

pub unsafe fn unescape_slow<Char: Copy>(
    isolate: Ptr<Isolate>,
    string: DirectHandle<String>,
    start_index: i32,
) -> MaybeHandle<String>
where
    String: GetCharVector<Char>,
    Vector<Char>: UnescapeChar,
{
    let mut one_byte = true;
    let length = string.length();
    let mut unescaped_length: i32 = 0;
    let no_gc = DisallowGarbageCollection::new();
    let vector = <String as GetCharVector<Char>>::get_char_vector(&string, no_gc.p());
    let mut i = start_index as u32;
    while i < length {
        let mut step: i32 = 0;
        if <Vector<Char> as UnescapeChar>::unescape_char(vector, i as i32, length as i32, step.p())
            > String::MAX_ONE_BYTE_CHAR_CODE
        {
            one_byte = false;
        }
        i = i.wrapping_add(step as u32);
        unescaped_length = unescaped_length.wrapping_add(1);
    }
    // DCHECK_LT(start_index, length);
    let first_part = isolate.factory().new_proper_sub_string(string, 0, start_index as u32);
    let mut dest_position: i32 = 0;
    // DCHECK_LE(unescaped_length, String::MAX_LENGTH);
    let second_part: Handle_2<String> = if one_byte {
        let dest = isolate
            .factory()
            .new_raw_one_byte_string(unescaped_length as u32, AllocationType::Young, AllocationHint::new())
            .to_handle_checked();
        let no_gc = DisallowGarbageCollection::new();
        let vector = <String as GetCharVector<Char>>::get_char_vector(&string, no_gc.p());
        let mut i = start_index as u32;
        while i < length {
            let mut step: i32 = 0;
            dest.seq_one_byte_string_set(
                dest_position as u32,
                <Vector<Char> as UnescapeChar>::unescape_char(vector, i as i32, length as i32, step.p()) as u16,
            );
            i = i.wrapping_add(step as u32);
            dest_position = dest_position.wrapping_add(1);
        }
        Handle_2::<String>::from_handle(dest)
    } else {
        let dest = isolate
            .factory()
            .new_raw_two_byte_string(unescaped_length as u32, AllocationType::Young, AllocationHint::new())
            .to_handle_checked();
        let no_gc = DisallowGarbageCollection::new();
        let vector = <String as GetCharVector<Char>>::get_char_vector(&string, no_gc.p());
        let mut i = start_index as u32;
        while i < length {
            let mut step: i32 = 0;
            dest.seq_two_byte_string_set(
                dest_position as u32,
                <Vector<Char> as UnescapeChar>::unescape_char(vector, i as i32, length as i32, step.p()) as u16,
            );
            i = i.wrapping_add(step as u32);
            dest_position = dest_position.wrapping_add(1);
        }
        Handle_2::<String>::from_handle(dest)
    };
    isolate.factory().new_cons_string_left_handle(first_part, second_part, AllocationType::Young)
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

pub unsafe fn unescape_private<Char: Copy>(isolate: Ptr<Isolate>, source: Handle_2<String>) -> MaybeHandle<String>
where
    StringSearch<u8, Char>: New<u8>,
    String: GetCharVector<Char>,
    Vector<Char>: UnescapeChar,
{
    let no_gc = DisallowGarbageCollection::new();
    let search =
        <StringSearch<u8, Char> as New<u8>>::new(isolate, static_one_byte_vector::<2>(Ptr::new(rt::literal(b"%\0"))));
    let index = search.search(<String as GetCharVector<Char>>::get_char_vector(&source, no_gc.p()), 0);
    if index < 0 {
        return MaybeHandle::from_handle(source);
    }
    unescape_slow::<Char>(isolate, DirectHandle::from_handle(source), index)
}

pub unsafe fn escape_private_u8(isolate: Ptr<Isolate>, string: Handle_2<String>) -> MaybeHandle<String> {
    // DCHECK(string->is_flat());
    let mut escaped_length: u32 = 0;
    let length = string.length();
    let no_gc = DisallowGarbageCollection::new();
    let vector = string.get_char_vector(no_gc.p());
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
        // DCHECK_LT(String::MAX_LENGTH, 0x7FFFFFFF - 6);  // Cannot overflow.
        if escaped_length > String::MAX_LENGTH {
            // Provoke exception.
            break;
        }
    }
    // No length change implies no change.  Return original string if no change.
    if escaped_length == length {
        return MaybeHandle::from_handle(string);
    }
    let mut dest = Handle_2::<SeqOneByteString>::new();
    assign_return_on_exception_3!(
        dest.p(),
        isolate.factory().new_raw_one_byte_string(escaped_length, AllocationType::Young, AllocationHint::new())
    );
    let mut dest_position: i32 = 0;
    let no_gc = DisallowGarbageCollection::new();
    let vector = string.get_char_vector(no_gc.p());
    for i in 0..length {
        let c = *vector.index(i as usize) as u16;
        if c >= 256 {
            dest.seq_one_byte_string_set(dest_position as u32, b'%' as u16);
            dest.seq_one_byte_string_set(dest_position.wrapping_add(1) as u32, b'u' as u16);
            dest.seq_one_byte_string_set(
                dest_position.wrapping_add(2) as u32,
                hex_char_of_value(c as i32 >> 12) as u16,
            );
            dest.seq_one_byte_string_set(
                dest_position.wrapping_add(3) as u32,
                hex_char_of_value((c as i32 >> 8) & 0xF) as u16,
            );
            dest.seq_one_byte_string_set(
                dest_position.wrapping_add(4) as u32,
                hex_char_of_value((c as i32 >> 4) & 0xF) as u16,
            );
            dest.seq_one_byte_string_set(
                dest_position.wrapping_add(5) as u32,
                hex_char_of_value((c & 0xF) as i32) as u16,
            );
            dest_position = dest_position.wrapping_add(6);
        } else if is_not_escaped(c) {
            dest.seq_one_byte_string_set(dest_position as u32, c);
            dest_position = dest_position.wrapping_add(1);
        } else {
            dest.seq_one_byte_string_set(dest_position as u32, b'%' as u16);
            dest.seq_one_byte_string_set(dest_position.wrapping_add(1) as u32, hex_char_of_value(c as i32 >> 4) as u16);
            dest.seq_one_byte_string_set(
                dest_position.wrapping_add(2) as u32,
                hex_char_of_value((c & 0xF) as i32) as u16,
            );
            dest_position = dest_position.wrapping_add(3);
        }
    }
    MaybeHandle::from_handle(dest)
}

pub unsafe fn escape_private_u16(isolate: Ptr<Isolate>, string: Handle_2<String>) -> MaybeHandle<String> {
    // DCHECK(string->is_flat());
    let mut escaped_length: u32 = 0;
    let length = string.length();
    let no_gc = DisallowGarbageCollection::new();
    let vector = string.get_char_vector_u16(no_gc.p());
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
        // DCHECK_LT(String::MAX_LENGTH, 0x7FFFFFFF - 6);  // Cannot overflow.
        if escaped_length > String::MAX_LENGTH {
            // Provoke exception.
            break;
        }
    }
    // No length change implies no change.  Return original string if no change.
    if escaped_length == length {
        return MaybeHandle::from_handle(string);
    }
    let mut dest = Handle_2::<SeqOneByteString>::new();
    assign_return_on_exception_3!(
        dest.p(),
        isolate.factory().new_raw_one_byte_string(escaped_length, AllocationType::Young, AllocationHint::new())
    );
    let mut dest_position: i32 = 0;
    let no_gc = DisallowGarbageCollection::new();
    let vector = string.get_char_vector_u16(no_gc.p());
    for i in 0..length {
        let c = *vector.index(i as usize);
        if c >= 256 {
            dest.seq_one_byte_string_set(dest_position as u32, b'%' as u16);
            dest.seq_one_byte_string_set(dest_position.wrapping_add(1) as u32, b'u' as u16);
            dest.seq_one_byte_string_set(
                dest_position.wrapping_add(2) as u32,
                hex_char_of_value(c as i32 >> 12) as u16,
            );
            dest.seq_one_byte_string_set(
                dest_position.wrapping_add(3) as u32,
                hex_char_of_value((c as i32 >> 8) & 0xF) as u16,
            );
            dest.seq_one_byte_string_set(
                dest_position.wrapping_add(4) as u32,
                hex_char_of_value((c as i32 >> 4) & 0xF) as u16,
            );
            dest.seq_one_byte_string_set(
                dest_position.wrapping_add(5) as u32,
                hex_char_of_value((c & 0xF) as i32) as u16,
            );
            dest_position = dest_position.wrapping_add(6);
        } else if is_not_escaped(c) {
            dest.seq_one_byte_string_set(dest_position as u32, c);
            dest_position = dest_position.wrapping_add(1);
        } else {
            dest.seq_one_byte_string_set(dest_position as u32, b'%' as u16);
            dest.seq_one_byte_string_set(dest_position.wrapping_add(1) as u32, hex_char_of_value(c as i32 >> 4) as u16);
            dest.seq_one_byte_string_set(
                dest_position.wrapping_add(2) as u32,
                hex_char_of_value((c & 0xF) as i32) as u16,
            );
            dest_position = dest_position.wrapping_add(3);
        }
    }
    MaybeHandle::from_handle(dest)
}

impl Uri {
    /// ES6 section B.2.1.1 escape (string)
    pub unsafe fn escape(isolate: Ptr<Isolate>, mut string: Handle_2<String>) -> MaybeDirectHandle<String> {
        string = String::flatten_isolate_string_handle(isolate, string, AllocationType::Young);
        MaybeDirectHandle::from_maybe_handle(if String::is_one_byte_representation_underneath(string.deref()) {
            escape_private_u8(isolate, string)
        } else {
            escape_private_u16(isolate, string)
        })
    }

    /// ES6 section B.2.1.2 unescape (string)
    pub unsafe fn unescape(isolate: Ptr<Isolate>, mut string: Handle_2<String>) -> MaybeDirectHandle<String> {
        string = String::flatten_isolate_string_handle(isolate, string, AllocationType::Young);
        MaybeDirectHandle::from_maybe_handle(if String::is_one_byte_representation_underneath(string.deref()) {
            unescape_private::<u8>(isolate, string)
        } else {
            unescape_private::<u16>(isolate, string)
        })
    }
}
