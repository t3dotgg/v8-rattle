// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/string-util.cc, src/inspector/string-util.h

use crate::include::v8_inspector::{StringBuffer, StringView};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{AssignMove, Destroy, Maybe, NewWithZone, just, nothing_7};
use crate::include::v8_primitive::{NewStringType, String, WriteFlags};
use crate::include::v8_value::Value;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::{
    NewWithData, UniquePtrArray_2, allocator, default_delete, make_shared, make_shared_0_2, make_shared_2, make_unique,
    make_unique_with_args_move, shared_ptr, unique_ptr,
};
use crate::lib::span::span;
use crate::lib::string::u16string;
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::inspector::string_16::{String16, String16Builder};
use crate::third_party::inspector_protocol::crdtp::cbor::{CBORTokenTag, CBORTokenizer, encode_binary, encode_from_utf16};
use crate::third_party::inspector_protocol::crdtp::protocol_core::{DeserializerState, Serialize};
use crate::third_party::inspector_protocol::crdtp::status::Error;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringUtil {
    pub _empty: u8,
}

impl StringUtil {
    #[inline]
    pub unsafe fn from_utf8(ret: *mut String16, data: *const u8, length: usize) {
        String16::from_utf8(ret, data as *const i8, length);
    }

    #[inline]
    pub unsafe fn from_utf16_le(ret: *mut String16, data: *const u16, length: usize) {
        String16::from_utf16_le_2(ret, data, length);
    }

    #[inline]
    pub unsafe fn characters_latin1(s: *const String16) -> *const u8 { std::ptr::null::<u8>() }

    #[inline]
    pub unsafe fn characters_utf8(s: *const String16) -> *const u8 { std::ptr::null::<u8>() }

    #[inline]
    pub unsafe fn characters_utf16(s: *const String16) -> *const u16 { String16::characters16(s) }

    #[inline]
    pub unsafe fn character_count(s: *const String16) -> usize { String16::length(s) }
}

/// A read-only sequence of uninterpreted bytes with reference-counted storage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Binary {
    pub bytes: shared_ptr<vector<u8, allocator<u8>>>,
}

impl Binary {
    #[inline]
    pub unsafe fn new_copy(other: Self) -> Self {
        Self { bytes: <shared_ptr<vector<u8, allocator<u8>>>>::new_copy(other.bytes) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { bytes: <shared_ptr<vector<u8, allocator<u8>>>>::new_move(&raw mut (*other).bytes) }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: Self) -> *mut Self {
        <shared_ptr<vector<u8, allocator<u8>>>>::assign(&raw mut (*this).bytes, other.bytes);
        this
    }

    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        <shared_ptr<vector<u8, allocator<u8>>>>::assign_move(&raw mut (*this).bytes, &raw mut (*other).bytes);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <shared_ptr<vector<u8, allocator<u8>>>>::destroy(&raw mut (*this).bytes); }
}

rt::forward!(Binary as NewWithZone<*mut Binary, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(Binary as AssignMove<*mut Binary, (), (), ()>: assign_move(this: *mut Self, other: *mut Self) -> *mut Self = Self::assign_move);
rt::forward!(Binary as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl Binary {
    #[inline]
    pub unsafe fn new() -> Self { Self { bytes: make_shared_2::<vector<u8, allocator<u8>>>() } }

    #[inline]
    pub unsafe fn data(self) -> *const u8 { vector::<u8, allocator<u8>>::data_mut(self.bytes.arrow()) }

    #[inline]
    pub unsafe fn size(self) -> usize { vector::<u8, allocator<u8>>::size(self.bytes.arrow()) }

    #[inline]
    pub unsafe fn from_span(span: span<u8, *const u8>) -> Self {
        Self::with_bytes(make_shared_0_2::<
            __wrap_iter<*const u8>,
            __wrap_iter<*const u8>,
            vector<u8, allocator<u8>>,
            __wrap_iter<*const u8>,
            __wrap_iter<*const u8>,
        >(span.begin(), span.end()))
    }

    #[inline]
    pub unsafe fn from_bytes(bytes: *mut vector<u8, allocator<u8>>) -> Self {
        Self::with_bytes(make_shared::<
            *mut vector<u8, allocator<u8>>,
            vector<u8, allocator<u8>>,
            vector<u8, allocator<u8>>,
        >(bytes))
    }

    #[inline]
    pub unsafe fn with_bytes(mut bytes: shared_ptr<vector<u8, allocator<u8>>>) -> Self {
        let _bytes = rt::guard(&raw mut bytes);
        Self { bytes: <shared_ptr<vector<u8, allocator<u8>>>>::new_copy(bytes) }
    }
}

impl rt::Destroy for Binary {
    #[inline(always)]
    unsafe fn destroy(this: *mut Binary) { Binary::destroy(this) }
}

// See third_party/inspector_protocol/crdtp/serializer_traits.h.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraitsString16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraitsBinary {
    pub _empty: u8,
}

pub unsafe fn convert_associated_data(ret: *mut String16, data: string_view) {
    String16::construct_from_string_view(ret, data);
}

pub unsafe fn split_byte(byte: u8, split: u8) -> pair<u8, u8> {
    pair::<u8, u8>::with_u1_i32_u8(
        (byte as i32).wrapping_shr(split as u32),
        (byte as i32 & 1i32.wrapping_shl(split as u32).wrapping_sub(1)).wrapping_shl((6 - split as i32) as u32),
    )
}

pub unsafe fn decode_byte(byte: i8) -> Maybe<u8> {
    if b'A' as i8 <= byte && byte <= b'Z' as i8 {
        return just::<u8>((byte as u8).wrapping_sub(b'A'));
    }
    if b'a' as i8 <= byte && byte <= b'z' as i8 {
        return just::<u8>((byte as u8).wrapping_sub(b'a').wrapping_add(26));
    }
    if b'0' as i8 <= byte && byte <= b'9' as i8 {
        return just::<u8>((byte as u8).wrapping_sub(b'0').wrapping_add(26).wrapping_add(26));
    }
    if byte as u8 == b'+' {
        return just::<u8>(62);
    }
    if byte as u8 == b'/' {
        return just::<u8>(63);
    }
    nothing_7()
}

impl Binary {
    pub unsafe fn to_base64(ret: *mut String16, this: *const Self) {
        let table: *const i8 = c"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/".as_ptr();
        if (*this).size() == 0 {
            *ret = String16::new();
            return;
        }
        rt::scoped!(u16string, result = u16string::new());
        u16string::reserve(&raw mut result, 4usize.wrapping_mul((*this).size().wrapping_add(2) / 3));
        let mut last: u8 = 0;
        let mut n: usize = 0;
        while n < (*this).size() {
            let split =
                split_byte(*vector::<u8, allocator<u8>>::index_mut((*this).bytes.deref(), n), (2 + 2 * (n % 3)) as u8);
            u16string::push_back(&raw mut result, *table.offset((split.first | last) as isize) as u16);
            n += 1;
            if n < (*this).size() && n % 3 == 0 {
                u16string::push_back(&raw mut result, *table.offset(split.second as isize) as u16);
                last = 0;
            } else {
                last = split.second;
            }
        }
        u16string::push_back(&raw mut result, *table.offset(last as isize) as u16);
        while u16string::size(&raw const result) % 4 > 0 {
            u16string::push_back(&raw mut result, b'=' as u16);
        }
        String16::construct_from_u16string(ret, &raw mut result);
    }

    pub unsafe fn from_base64(base64: *const String16, success: *mut bool) -> Self {
        if String16::is_empty(base64) {
            *success = true;
            return Self::new();
        }
        *success = false;
        // Fail if the length is invalid or decoding would overflow.
        if String16::length(base64) % 4 != 0 || String16::length(base64).wrapping_add(4) < String16::length(base64) {
            return Self::new();
        }
        rt::scoped!(vector<u8, allocator<u8>>, result = vector::<u8, allocator<u8>>::new());
        vector::<u8, allocator<u8>>::reserve_4(&raw mut result, 3usize.wrapping_mul(String16::length(base64)) / 4);
        let pad = b'=' as i8;
        // Iterate groups of four
        let mut i: usize = 0;
        while i < String16::length(base64) {
            let mut a: u8 = 0;
            let mut b: u8 = 0;
            let mut c: u8 = 0;
            let mut d: u8 = 0;
            if !Maybe::<u8>::to(&decode_byte(String16::index(base64, i) as i8), &raw mut a) {
                return Self::new();
            }
            if !Maybe::<u8>::to(&decode_byte(String16::index(base64, i + 1) as i8), &raw mut b) {
                return Self::new();
            }
            if !Maybe::<u8>::to(&decode_byte(String16::index(base64, i.wrapping_add(2)) as i8), &raw mut c) {
                // Padding is allowed only in the group on the last two positions
                if i.wrapping_add(4) < String16::length(base64)
                    || String16::index(base64, i.wrapping_add(2)) as i32 != pad as i32
                    || String16::index(base64, i.wrapping_add(3)) as i32 != pad as i32
                {
                    return Self::new();
                }
            }
            if !Maybe::<u8>::to(&decode_byte(String16::index(base64, i.wrapping_add(3)) as i8), &raw mut d) {
                // Padding is allowed only in the group on the last two positions
                if i.wrapping_add(4) < String16::length(base64)
                    || String16::index(base64, i.wrapping_add(3)) as i32 != pad as i32
                {
                    return Self::new();
                }
            }
            vector::<u8, allocator<u8>>::push_back_move_3(&raw mut result, (a << 2) | (b as i32 >> 4) as u8);
            if String16::index(base64, i.wrapping_add(2)) != b'=' as u16 {
                vector::<u8, allocator<u8>>::push_back_move_3(
                    &raw mut result,
                    (0xFF & (b << 4)) | (c as i32 >> 2) as u8,
                );
            }
            if String16::index(base64, i.wrapping_add(3)) != b'=' as u16 {
                vector::<u8, allocator<u8>>::push_back_move_3(&raw mut result, (0xFF & (c << 6)) | d);
            }
            i = i.wrapping_add(4);
        }
        *success = true;
        Self::with_bytes(make_shared::<
            *mut vector<u8, allocator<u8>>,
            vector<u8, allocator<u8>>,
            vector<u8, allocator<u8>>,
        >(&raw mut result))
    }
}

pub unsafe fn to_v8_string(isolate: *mut Isolate, string: *const String16) -> Local<String> {
    if String16::is_empty(string) {
        return String::empty(isolate);
    }
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_two_byte(
        isolate,
        String16::characters16(string),
        NewStringType::Normal,
        String16::length(string) as i32,
    ))
}

pub unsafe fn to_v8_string_internalized(isolate: *mut Isolate, string: *const String16) -> Local<String> {
    if String16::is_empty(string) {
        return String::empty(isolate);
    }
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_two_byte(
        isolate,
        String16::characters16(string),
        NewStringType::Internalized,
        String16::length(string) as i32,
    ))
}

pub unsafe fn to_v8_string_internalized_str(isolate: *mut Isolate, str_: *const i8) -> Local<String> {
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, str_, NewStringType::Internalized, -1))
}

pub unsafe fn to_v8_string_string_view(isolate: *mut Isolate, string: *const StringView) -> Local<String> {
    if StringView::length(string) == 0 {
        return String::empty(isolate);
    }
    if StringView::is8_bit(string) {
        return MaybeLocal::<String>::to_local_checked(&mut String::new_from_one_byte(
            isolate,
            StringView::characters8(string),
            NewStringType::Normal,
            StringView::length(string) as i32,
        ));
    }
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_two_byte(
        isolate,
        StringView::characters16(string),
        NewStringType::Normal,
        StringView::length(string) as i32,
    ))
}

/// TODO(dgozman): rename to toString16.
pub unsafe fn to_protocol_string(ret: *mut String16, isolate: *mut Isolate, value: Local<String>) {
    if value.base.base.is_empty()
        || Value::is_null_or_undefined(Local::<String>::arrow(&raw const value) as *const Value)
    {
        *ret = String16::new();
        return;
    }
    let length = String::length(Local::<String>::arrow(&raw const value)) as u32;
    rt::scoped!(UniquePtrArray_2<[u16; 0], *mut u16>, buffer = UniquePtrArray_2::<[u16; 0], *mut u16>::with_ptr(rt::operator_new_array(rt::array_size::<u16>(length as usize, 0)) as *mut u16));
    String::write(Local::<String>::arrow(&raw const value), isolate, 0, length, buffer.get(), WriteFlags::NONE as i32);
    String16::construct_with_size(ret, buffer.get(), length as usize);
}

/// Converts a v8::String to String16 truncated to at most |maxLength| UTF-16
/// code units (appending U+2026 '…' when truncated, without splitting a UTF-16
/// surrogate pair). Copies only the prefix via v8::String::Write so arbitrarily
/// large JS strings (e.g. Symbol.toStringTag values up to
/// v8::String::MAX_LENGTH) never materialize large intermediate String16
/// allocations on the C++ heap.
pub unsafe fn to_protocol_string_truncated(
    ret: *mut String16,
    isolate: *mut Isolate,
    value: Local<String>,
    max_length: usize,
) {
    if value.base.base.is_empty()
        || Value::is_null_or_undefined(Local::<String>::arrow(&raw const value) as *const Value)
    {
        *ret = String16::new();
        return;
    }
    let length = String::length(Local::<String>::arrow(&raw const value)) as u32;
    if length == 0 || max_length == 0 {
        *ret = String16::new();
        return;
    }
    if length as usize <= max_length {
        to_protocol_string(ret, isolate, value);
        return;
    }
    rt::scoped!(UniquePtrArray_2<[u16; 0], *mut u16>, buffer = UniquePtrArray_2::<[u16; 0], *mut u16>::with_ptr(rt::operator_new_array(rt::array_size::<u16>(max_length + 1, 0)) as *mut u16));
    String::write(
        Local::<String>::arrow(&raw const value),
        isolate,
        0,
        max_length as u32,
        buffer.get(),
        WriteFlags::NONE as i32,
    );
    let mut cut_index = max_length;
    // If the truncation boundary falls on a high (leading) surrogate
    // (0xD800..0xDBFF), back off by one code unit to avoid leaving an unpaired
    // leading surrogate before the ellipsis.
    if cut_index > 0 && *buffer.index(cut_index - 1) >= 0xD800 && *buffer.index(cut_index - 1) <= 0xDBFF {
        cut_index -= 1;
    }
    let horizontal_ellipsis: u16 = 0x2026; // U+2026 HORIZONTAL ELLIPSIS ('…')
    *buffer.index(cut_index) = horizontal_ellipsis;
    String16::construct_with_size(ret, buffer.get(), cut_index.wrapping_add(1));
}

pub unsafe fn to_protocol_string_with_type_check(ret: *mut String16, isolate: *mut Isolate, value: Local<Value>) {
    if value.base.base.is_empty() || !Value::is_string(Local::<Value>::arrow(&raw const value)) {
        *ret = String16::new();
        return;
    }
    to_protocol_string(ret, isolate, value.as_string());
}

pub unsafe fn to_string16(ret: *mut String16, string: *const StringView) {
    if StringView::length(string) == 0 {
        *ret = String16::new();
        return;
    }
    if StringView::is8_bit(string) {
        String16::construct_str(ret, StringView::characters8(string) as *const i8, StringView::length(string));
        return;
    }
    String16::construct_with_size_2(ret, StringView::characters16(string), StringView::length(string));
}

pub unsafe fn to_string_view(string: *const String16) -> StringView {
    if String16::is_empty(string) {
        return StringView::new();
    }
    StringView::with_characters_u16(String16::characters16(string), String16::length(string))
}

pub unsafe fn string_view_starts_with(string: *const StringView, prefix: *const i8) -> bool {
    if StringView::length(string) == 0 {
        return *prefix == 0;
    }
    if StringView::is8_bit(string) {
        let mut i: usize = 0;
        let mut j: usize = 0;
        while *prefix.add(j) != 0 && i < StringView::length(string) {
            if *StringView::characters8(string).add(i) as i32 != *prefix.add(j) as i32 {
                return false;
            }
            i += 1;
            j = j.wrapping_add(1);
        }
    } else {
        let mut i: usize = 0;
        let mut j: usize = 0;
        while *prefix.add(j) != 0 && i < StringView::length(string) {
            if *StringView::characters16(string).add(i) as i32 != *prefix.add(j) as i32 {
                return false;
            }
            i += 1;
            j = j.wrapping_add(1);
        }
    }
    true
}

/// An empty string buffer doesn't own any string data; its ::string() returns a
/// default-constructed StringView instance.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyStringBuffer {
    pub base: StringBuffer,
}

impl EmptyStringBuffer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: StringBuffer::new() };
        this.base.vptr = rt::table!(EMPTY_STRING_BUFFER_VTABLE);
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const EmptyStringBufferVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringBuffer::destroy(this as *mut StringBuffer); }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(EmptyStringBuffer as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl EmptyStringBuffer {
    #[inline]
    pub unsafe fn string(this: *const Self) -> StringView { StringView::new() }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyStringBufferVtable {
    pub destroy: unsafe fn(*mut EmptyStringBuffer),
    pub delete: unsafe fn(*mut EmptyStringBuffer),
    pub string: unsafe fn(*const EmptyStringBuffer) -> StringView,
}

#[cfg(not(feature = "libv8.so"))]
pub static EMPTY_STRING_BUFFER_VTABLE: rt::Const<(rt::VTable<EmptyStringBufferVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmptyStringBufferVtable {
            destroy: EmptyStringBuffer::destroy,
            delete: |p0| unsafe {
                EmptyStringBuffer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            string: EmptyStringBuffer::string,
        },
    },));

/// Contains LATIN1 text data or CBOR encoded binary data in a vector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuffer8 {
    pub base: StringBuffer,
    pub data: vector<u8, allocator<u8>>,
}

impl StringBuffer8 {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const StringBuffer8Vtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(STRING_BUFFER8_VTABLE);
        vector::<u8, allocator<u8>>::destroy(&raw mut (*this).data);
        StringBuffer::destroy(this as *mut StringBuffer);
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(StringBuffer8 as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl StringBuffer8 {
    #[inline]
    pub unsafe fn new(data: *mut vector<u8, allocator<u8>>) -> Self {
        let mut this = Self { base: StringBuffer::new(), data: vector::<u8, allocator<u8>>::new_move(data) };
        this.base.vptr = rt::table!(STRING_BUFFER8_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn string(this: *const Self) -> StringView {
        StringView::with_characters(
            vector::<u8, allocator<u8>>::data(&raw const (*this).data),
            vector::<u8, allocator<u8>>::size(&raw const (*this).data),
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuffer8Vtable {
    pub destroy: unsafe fn(*mut StringBuffer8),
    pub delete: unsafe fn(*mut StringBuffer8),
    pub string: unsafe fn(*const StringBuffer8) -> StringView,
}

#[cfg(not(feature = "libv8.so"))]
pub static STRING_BUFFER8_VTABLE: rt::Const<(rt::VTable<StringBuffer8Vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringBuffer8Vtable {
        destroy: StringBuffer8::destroy,
        delete: |p0| unsafe {
            StringBuffer8::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        string: StringBuffer8::string,
    },
},));

rt::forward!(StringBuffer8 as NewWithData<vector<u8, allocator<u8>>>: new(data: *mut vector<u8, allocator<u8>>) -> Self = Self::new);

/// Contains a 16 bit string (String16).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuffer16 {
    pub base: StringBuffer,
    pub data: String16,
}

impl StringBuffer16 {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const StringBuffer16Vtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(STRING_BUFFER16_VTABLE);
        String16::destroy(&raw mut (*this).data);
        StringBuffer::destroy(this as *mut StringBuffer);
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(StringBuffer16 as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl StringBuffer16 {
    #[inline]
    pub unsafe fn new(data: *mut String16) -> Self {
        let mut this = Self { base: StringBuffer::new(), data: String16::new_move(data) };
        this.base.vptr = rt::table!(STRING_BUFFER16_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn string(this: *const Self) -> StringView {
        StringView::with_characters_u16(
            String16::characters16(&raw const (*this).data),
            String16::length(&raw const (*this).data),
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuffer16Vtable {
    pub destroy: unsafe fn(*mut StringBuffer16),
    pub delete: unsafe fn(*mut StringBuffer16),
    pub string: unsafe fn(*const StringBuffer16) -> StringView,
}

#[cfg(not(feature = "libv8.so"))]
pub static STRING_BUFFER16_VTABLE: rt::Const<(rt::VTable<StringBuffer16Vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringBuffer16Vtable {
        destroy: StringBuffer16::destroy,
        delete: |p0| unsafe {
            StringBuffer16::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        string: StringBuffer16::string,
    },
},));

rt::forward!(StringBuffer16 as NewWithData<String16>: new(data: *mut String16) -> Self = Self::new);

impl StringBuffer {
    /// This method copies contents.
    pub unsafe fn create(string: StringView) -> unique_ptr<Self, default_delete<Self>> {
        if StringView::length(&raw const string) == 0 {
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                unique_ptr<EmptyStringBuffer, default_delete<EmptyStringBuffer>>,
                EmptyStringBuffer,
            >(
                &mut rt::scoped(make_unique::<
                    EmptyStringBuffer,
                    unique_ptr<EmptyStringBuffer, default_delete<EmptyStringBuffer>>,
                >(EmptyStringBuffer::new()))
                .0,
            );
        }
        if StringView::is8_bit(&raw const string) {
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                unique_ptr<StringBuffer8, default_delete<StringBuffer8>>,
                StringBuffer8,
            >(
                &mut rt::scoped(make_unique_with_args_move::<vector<u8, allocator<u8>>, StringBuffer8>(
                    &mut rt::scoped(vector::<u8, allocator<u8>>::with_first_first_2::<*const u8>(
                        StringView::characters8(&raw const string),
                        StringView::characters8(&raw const string).add(StringView::length(&raw const string)),
                    ))
                    .0,
                ))
                .0,
            );
        }
        {
            rt::temp!(t, String16);
            rt::temp!(t_2, unique_ptr<StringBuffer16, default_delete<StringBuffer16>>);
            String16::construct_with_size_2(
                t.p(),
                StringView::characters16(&raw const string),
                StringView::length(&raw const string),
            );
            *t_2.p() = make_unique_with_args_move::<String16, StringBuffer16>(t.live());
            unique_ptr::<Self, default_delete<Self>>::from_unique_ptr::<
                unique_ptr<StringBuffer16, default_delete<StringBuffer16>>,
                StringBuffer16,
            >(t_2.live())
        }
    }
}

/// Creates a string buffer instance which owns |str|, a 16 bit string.
pub unsafe fn string_buffer_from(str_: *mut String16) -> unique_ptr<StringBuffer, default_delete<StringBuffer>> {
    if String16::is_empty(str_) {
        return unique_ptr::<StringBuffer, default_delete<StringBuffer>>::from_unique_ptr::<
            unique_ptr<EmptyStringBuffer, default_delete<EmptyStringBuffer>>,
            EmptyStringBuffer,
        >(
            &mut rt::scoped(make_unique::<
                EmptyStringBuffer,
                unique_ptr<EmptyStringBuffer, default_delete<EmptyStringBuffer>>,
            >(EmptyStringBuffer::new()))
            .0,
        );
    }
    unique_ptr::<StringBuffer, default_delete<StringBuffer>>::from_unique_ptr::<
        unique_ptr<StringBuffer16, default_delete<StringBuffer16>>,
        StringBuffer16,
    >(&mut rt::scoped(make_unique_with_args_move::<String16, StringBuffer16>(str_)).0)
}

/// Creates a string buffer instance which owns |str|, an 8 bit string.
/// 8 bit strings are used for LATIN1 text (which subsumes 7 bit ASCII, e.g.
/// our generated JSON), as well as for CBOR encoded binary messages.
pub unsafe fn string_buffer_from_u8(
    str_: *mut vector<u8, allocator<u8>>,
) -> unique_ptr<StringBuffer, default_delete<StringBuffer>> {
    if vector::<u8, allocator<u8>>::empty(str_) {
        return unique_ptr::<StringBuffer, default_delete<StringBuffer>>::from_unique_ptr::<
            unique_ptr<EmptyStringBuffer, default_delete<EmptyStringBuffer>>,
            EmptyStringBuffer,
        >(
            &mut rt::scoped(make_unique::<
                EmptyStringBuffer,
                unique_ptr<EmptyStringBuffer, default_delete<EmptyStringBuffer>>,
            >(EmptyStringBuffer::new()))
            .0,
        );
    }
    unique_ptr::<StringBuffer, default_delete<StringBuffer>>::from_unique_ptr::<
        unique_ptr<StringBuffer8, default_delete<StringBuffer8>>,
        StringBuffer8,
    >(&mut rt::scoped(make_unique_with_args_move::<vector<u8, allocator<u8>>, StringBuffer8>(str_)).0)
}

pub unsafe fn stack_trace_id_to_string(ret: *mut String16, id: usize) {
    rt::object!(builder = String16Builder::construct());
    String16Builder::append_number_usize(builder, id);
    String16Builder::to_string(ret, builder);
}

impl ProtocolTypeTraitsString16 {
    pub unsafe fn deserialize(state: *mut DeserializerState, value: *mut String16) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STRING8) {
            let str_ = CBORTokenizer::get_string8(tokenizer);
            {
                rt::temp!(t, String16);
                StringUtil::from_utf8(t.p(), str_.data(), str_.size());
                String16::assign_move(value, t.live());
            }
            return true;
        }
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STRING16) {
            let str_ = CBORTokenizer::get_string16_wire_rep(tokenizer);
            {
                rt::temp!(t, String16);
                StringUtil::from_utf16_le(t.p(), str_.data() as *const u16, str_.size() / 2);
                String16::assign_move(value, t.live());
            }
            return true;
        }
        DeserializerState::register_error(state, Error::BINDINGS_STRING_VALUE_EXPECTED);
        false
    }

    pub unsafe fn serialize(value: *const String16, bytes: *mut vector<u8, allocator<u8>>) {
        encode_from_utf16(
            span::<u16, *const u16>::with_first(String16::characters16(value), String16::length(value)),
            bytes,
        );
    }
}

rt::forward!(ProtocolTypeTraitsString16 as Serialize<String16>: serialize(value: *const String16, bytes: *mut vector<u8, allocator<u8>>) = Self::serialize);

impl ProtocolTypeTraitsBinary {
    pub unsafe fn deserialize(state: *mut DeserializerState, value: *mut Binary) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::BINARY) {
            Binary::assign_move(value, &mut rt::scoped(Binary::from_span(CBORTokenizer::get_binary(tokenizer))).0);
            return true;
        }
        if matches!(CBORTokenizer::token_tag(tokenizer), CBORTokenTag::STRING8) {
            let str_span = CBORTokenizer::get_string8(tokenizer);
            let mut str_ = rt::room!(String16);
            StringUtil::from_utf8(&raw mut str_, str_span.data(), str_span.size());
            let _str = rt::guard(&raw mut str_);
            let mut success = false;
            Binary::assign_move(value, &mut rt::scoped(Binary::from_base64(&raw const str_, &raw mut success)).0);
            return success;
        }
        DeserializerState::register_error(state, Error::BINDINGS_BINARY_VALUE_EXPECTED);
        false
    }

    pub unsafe fn serialize(value: *const Binary, bytes: *mut vector<u8, allocator<u8>>) {
        encode_binary(span::<u8, *const u8>::with_first((*value).data(), (*value).size()), bytes);
    }
}

rt::forward!(ProtocolTypeTraitsBinary as Serialize<Binary>: serialize(value: *const Binary, bytes: *mut vector<u8, allocator<u8>>) = Self::serialize);

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/string_util.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
