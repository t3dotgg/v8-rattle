// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/string-util.cc, src/inspector/string-util.h

use std::ptr;
use crate::include::v8_inspector::{StringBuffer, StringView};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_maybe::{Maybe, NewWithZone, just, nothing};
use crate::include::v8_primitive::{NewStringType, String, WriteFlags};
use crate::include::v8_value::Value;
use crate::lib::memory::{
    DefaultDeleteArray, NewWithData, UniquePtrArray, allocator, default_delete, make_shared, make_shared_with_2_args,
    make_shared_with_arg, make_unique, make_unique_with_args_3, shared_ptr, unique_ptr,
};
use crate::lib::span::span;
use crate::lib::string::u16string;
use crate::lib::string_view::string_view;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::copies::lib::memory::make_unique_with_args_string_buffer16;
use crate::src::inspector::string_16::{String16, String16Builder};
use crate::third_party::inspector_protocol::crdtp::cbor::{CBORTokenTag, encode_binary, encode_from_utf16};
use crate::third_party::inspector_protocol::crdtp::protocol_core::{DeserializerState, Serialize};
use crate::third_party::inspector_protocol::crdtp::status::Error;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringUtil {
    pub _empty: u8,
}

impl StringUtil {
    #[inline]
    pub unsafe fn from_utf8(ret: Ptr<String16>, data: Ptr<u8>, length: usize) {
        String16::from_utf8(ret, data.cast(), length);
    }

    #[inline]
    pub unsafe fn from_utf16_le(ret: Ptr<String16>, data: Ptr<u16>, length: usize) {
        String16::from_utf16_le_2(ret, data, length);
    }

    #[inline]
    pub unsafe fn characters_latin1(s: Ptr<String16>) -> Ptr<u8> { Ptr::null() }

    #[inline]
    pub unsafe fn characters_utf8(s: Ptr<String16>) -> Ptr<u8> { Ptr::null() }

    #[inline]
    pub unsafe fn characters_utf16(s: Ptr<String16>) -> Ptr<u16> { s.characters16() }

    #[inline]
    pub unsafe fn character_count(s: Ptr<String16>) -> usize { s.length() }
}

/// A read-only sequence of uninterpreted bytes with reference-counted storage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Binary {
    pub bytes: shared_ptr<vector<u8, allocator<u8>>>,
}

impl Binary {
    #[inline]
    pub unsafe fn new_copy(other: Self) -> Self { Self { bytes: shared_ptr::new_copy(other.bytes) } }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { bytes: shared_ptr::new_move(other.bytes.p()) } }

    #[inline]
    pub unsafe fn assign(&self, other: Self) -> Ptr<Self> {
        self.bytes.assign(other.bytes);
        self.p()
    }

    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.bytes.assign_move(other.bytes.p());
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.bytes.destroy(); }
}

rt::forward!(Binary as NewWithZone<Ptr<Binary>, false, (), (), (), false>: new(other: Ptr<Binary>) -> Self = Self::new_move);

impl Binary {
    #[inline]
    pub unsafe fn new() -> Self { Self { bytes: make_shared() } }

    #[inline]
    pub unsafe fn data(self) -> Ptr<u8> { self.bytes.data_mut() }

    #[inline]
    pub unsafe fn size(self) -> usize { self.bytes.size() }

    #[inline]
    pub unsafe fn from_span(span: span<u8>) -> Self {
        Self::with_bytes(make_shared_with_2_args(span.begin(), span.end()))
    }

    #[inline]
    pub unsafe fn from_bytes(bytes: Ptr<vector<u8, allocator<u8>>>) -> Self {
        Self::with_bytes(make_shared_with_arg(bytes))
    }

    #[inline]
    pub unsafe fn with_bytes(mut bytes: shared_ptr<vector<u8, allocator<u8>>>) -> Self {
        let _bytes = rt::guard(bytes.p());
        Self { bytes: shared_ptr::new_copy(bytes) }
    }
}

impl rt::Destroy for Binary {
    #[inline(always)]
    unsafe fn destroy(this: *mut Binary) { Binary::destroy(&*this) }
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

pub unsafe fn convert_associated_data(ret: Ptr<String16>, data: string_view) { ret.construct_from_string_view(data); }

pub unsafe fn split_byte(byte: u8, split: u8) -> pair<u8, u8> {
    pair::<u8, u8>::with_u1_u8(
        (byte as i32).wrapping_shr(split as u32),
        (byte as i32 & 1i32.wrapping_shl(split as u32).wrapping_sub(1)).wrapping_shl((6 - split as i32) as u32),
    )
}

pub unsafe fn decode_byte(byte: i8) -> Maybe<u8> {
    if b'A' as i8 <= byte && byte <= b'Z' as i8 {
        return just((byte as u8).wrapping_sub(b'A'));
    }
    if b'a' as i8 <= byte && byte <= b'z' as i8 {
        return just((byte as u8).wrapping_sub(b'a').wrapping_add(26));
    }
    if b'0' as i8 <= byte && byte <= b'9' as i8 {
        return just((byte as u8).wrapping_sub(b'0').wrapping_add(26).wrapping_add(26));
    }
    if byte as u8 == b'+' {
        return just(62);
    }
    if byte as u8 == b'/' {
        return just(63);
    }
    nothing::<u8>()
}

impl Binary {
    pub unsafe fn to_base64(&self, ret: Ptr<String16>) {
        let table = c"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/".p();
        if self.size() == 0 {
            *ret.m() = String16::new();
            return;
        }
        rt::scoped!(u16string, result = u16string::new());
        result.reserve(4usize.wrapping_mul(self.size().wrapping_add(2) / 3));
        let mut last: u8 = 0;
        let mut n: usize = 0;
        while n < self.size() {
            let split = split_byte(*self.bytes.deref().index_mut(n), (2 + 2 * (n % 3)) as u8);
            result.push_back(*table.offset((split.first | last) as isize) as u16);
            n += 1;
            if n < self.size() && n % 3 == 0 {
                result.push_back(*table.offset(split.second as isize) as u16);
                last = 0;
            } else {
                last = split.second;
            }
        }
        result.push_back(*table.offset(last as isize) as u16);
        while result.size() % 4 > 0 {
            result.push_back(b'=' as u16);
        }
        ret.construct_from_u16string(result.p());
    }

    pub unsafe fn from_base64(base64: Ptr<String16>, success: Ptr<bool>) -> Self {
        if base64.is_empty() {
            *success.m() = true;
            return Self::new();
        }
        *success.m() = false;
        // Fail if the length is invalid or decoding would overflow.
        if base64.length() % 4 != 0 || base64.length().wrapping_add(4) < base64.length() {
            return Self::new();
        }
        rt::scoped!(vector<u8, allocator<u8>>, result = vector::<u8, allocator<u8>>::new());
        result.reserve(3usize.wrapping_mul(base64.length()) / 4);
        let pad = b'=' as i8;
        // Iterate groups of four
        let mut i: usize = 0;
        while i < base64.length() {
            let mut a: u8 = 0;
            let mut b: u8 = 0;
            let mut c: u8 = 0;
            let mut d: u8 = 0;
            if !decode_byte(base64.index(i) as i8).to(a.p()) {
                return Self::new();
            }
            if !decode_byte(base64.index(i + 1) as i8).to(b.p()) {
                return Self::new();
            }
            if !decode_byte(base64.index(i.wrapping_add(2)) as i8).to(c.p()) {
                // Padding is allowed only in the group on the last two positions
                if i.wrapping_add(4) < base64.length()
                    || base64.index(i.wrapping_add(2)) as i32 != pad as i32
                    || base64.index(i.wrapping_add(3)) as i32 != pad as i32
                {
                    return Self::new();
                }
            }
            if !decode_byte(base64.index(i.wrapping_add(3)) as i8).to(d.p()) {
                // Padding is allowed only in the group on the last two positions
                if i.wrapping_add(4) < base64.length() || base64.index(i.wrapping_add(3)) as i32 != pad as i32 {
                    return Self::new();
                }
            }
            result.push_back_move((a << 2) | (b as i32 >> 4) as u8);
            if base64.index(i.wrapping_add(2)) != b'=' as u16 {
                result.push_back_move((0xFF & (b << 4)) | (c as i32 >> 2) as u8);
            }
            if base64.index(i.wrapping_add(3)) != b'=' as u16 {
                result.push_back_move((0xFF & (c << 6)) | d);
            }
            i = i.wrapping_add(4);
        }
        *success.m() = true;
        Self::with_bytes(make_shared_with_arg(result.p()))
    }
}

pub unsafe fn to_v8_string(isolate: Ptr<Isolate>, string: Ptr<String16>) -> Local<String> {
    if string.is_empty() {
        return String::empty(isolate);
    }
    rt::dcheck!(String::MAX_LENGTH as usize > string.length());
    Ptr::to(&mut String::new_from_two_byte(
        isolate,
        string.characters16(),
        NewStringType::Normal,
        string.length() as i32,
    ))
    .to_local_checked()
}

pub unsafe fn to_v8_string_internalized(isolate: Ptr<Isolate>, string: Ptr<String16>) -> Local<String> {
    if string.is_empty() {
        return String::empty(isolate);
    }
    rt::dcheck!(String::MAX_LENGTH as usize > string.length());
    Ptr::to(&mut String::new_from_two_byte(
        isolate,
        string.characters16(),
        NewStringType::Internalized,
        string.length() as i32,
    ))
    .to_local_checked()
}

pub unsafe fn to_v8_string_internalized_str(isolate: Ptr<Isolate>, str_: Ptr<i8>) -> Local<String> {
    Ptr::to(&mut String::new_from_utf8(isolate, str_, NewStringType::Internalized, -1)).to_local_checked()
}

pub unsafe fn to_v8_string_string_view(isolate: Ptr<Isolate>, string: Ptr<StringView>) -> Local<String> {
    if string.length() == 0 {
        return String::empty(isolate);
    }
    rt::dcheck!(String::MAX_LENGTH as usize > string.length());
    if string.is8_bit() {
        return Ptr::to(&mut String::new_from_one_byte(
            isolate,
            string.characters8(),
            NewStringType::Normal,
            string.length() as i32,
        ))
        .to_local_checked();
    }
    Ptr::to(&mut String::new_from_two_byte(
        isolate,
        string.characters16(),
        NewStringType::Normal,
        string.length() as i32,
    ))
    .to_local_checked()
}

/// TODO(dgozman): rename to toString16.
pub unsafe fn to_protocol_string(ret: Ptr<String16>, isolate: Ptr<Isolate>, value: Local<String>) {
    if value.base.is_empty() || value.is_null_or_undefined() {
        *ret.m() = String16::new();
        return;
    }
    let length = value.length() as u32;
    rt::scoped!(
        UniquePtrArray<DefaultDeleteArray<[u16; 0]>, u16>,
        buffer = UniquePtrArray::<DefaultDeleteArray<[u16; 0]>, u16>::with_ptr(
            rt::operator_new_array(rt::array_size::<u16>(length as usize, 0)).cast()
        )
    );
    value.write(isolate, 0, length, buffer.get(), WriteFlags::NONE as i32);
    ret.construct_with_size(buffer.get(), length as usize);
}

/// Converts a v8::String to String16 truncated to at most |maxLength| UTF-16
/// code units (appending U+2026 '…' when truncated, without splitting a UTF-16
/// surrogate pair). Copies only the prefix via v8::String::write so arbitrarily
/// large JS strings (e.g. Symbol.toStringTag values up to
/// v8::String::MAX_LENGTH) never materialize large intermediate String16
/// allocations on the C++ heap.
pub unsafe fn to_protocol_string_truncated(
    ret: Ptr<String16>,
    isolate: Ptr<Isolate>,
    value: Local<String>,
    max_length: usize,
) {
    if value.base.is_empty() || value.is_null_or_undefined() {
        *ret.m() = String16::new();
        return;
    }
    let length = value.length() as u32;
    if length == 0 || max_length == 0 {
        *ret.m() = String16::new();
        return;
    }
    if length as usize <= max_length {
        to_protocol_string(ret, isolate, value);
        return;
    }
    rt::scoped!(
        UniquePtrArray<DefaultDeleteArray<[u16; 0]>, u16>,
        buffer = UniquePtrArray::<DefaultDeleteArray<[u16; 0]>, u16>::with_ptr(
            rt::operator_new_array(rt::array_size::<u16>(max_length + 1, 0)).cast()
        )
    );
    value.write(isolate, 0, max_length as u32, buffer.get(), WriteFlags::NONE as i32);
    let mut cut_index = max_length;
    // If the truncation boundary falls on a high (leading) surrogate
    // (0xD800..0xDBFF), back off by one code unit to avoid leaving an unpaired
    // leading surrogate before the ellipsis.
    if cut_index > 0 && *buffer.index(cut_index - 1) >= 0xD800 && *buffer.index(cut_index - 1) <= 0xDBFF {
        cut_index -= 1;
    }
    let horizontal_ellipsis: u16 = 0x2026; // U+2026 HORIZONTAL ELLIPSIS ('…')
    *buffer.index(cut_index).m() = horizontal_ellipsis;
    ret.construct_with_size(buffer.get(), cut_index.wrapping_add(1));
}

pub unsafe fn to_protocol_string_with_type_check(ret: Ptr<String16>, isolate: Ptr<Isolate>, value: Local<Value>) {
    if value.base.is_empty() || !value.is_string() {
        *ret.m() = String16::new();
        return;
    }
    to_protocol_string(ret, isolate, value.as_string());
}

pub unsafe fn to_string16(ret: Ptr<String16>, string: Ptr<StringView>) {
    if string.length() == 0 {
        *ret.m() = String16::new();
        return;
    }
    if string.is8_bit() {
        ret.construct_str(string.characters8().cast(), string.length());
        return;
    }
    ret.construct_with_size_2(string.characters16(), string.length());
}

pub unsafe fn to_string_view(string: Ptr<String16>) -> StringView {
    if string.is_empty() {
        return StringView::new();
    }
    StringView::with_characters_u16(string.characters16(), string.length())
}

pub unsafe fn string_view_starts_with(string: Ptr<StringView>, prefix: Ptr<i8>) -> bool {
    if string.length() == 0 {
        return *prefix == 0;
    }
    if string.is8_bit() {
        let mut i: usize = 0;
        let mut j: usize = 0;
        while *prefix.add(j) != 0 && i < string.length() {
            if *string.characters8().add(i) as i32 != *prefix.add(j) as i32 {
                return false;
            }
            i += 1;
            j = j.wrapping_add(1);
        }
    } else {
        let mut i: usize = 0;
        let mut j: usize = 0;
        while *prefix.add(j) != 0 && i < string.length() {
            if *string.characters16().add(i) as i32 != *prefix.add(j) as i32 {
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

rt::derives!(EmptyStringBuffer, base: StringBuffer);

impl EmptyStringBuffer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: StringBuffer::new() };
        this.vptr = Ptr::new(rt::table!(EMPTY_STRING_BUFFER_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<EmptyStringBufferVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { StringBuffer::destroy(self); }

    #[inline]
    pub unsafe fn string(&self) -> StringView { StringView::new() }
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
        type_info: ptr::null(),
        slots: EmptyStringBufferVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            string: |p0| unsafe { (*p0).string() },
        },
    },));

/// Contains LATIN1 text data or CBOR encoded binary data in a vector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuffer8 {
    pub base: StringBuffer,
    pub data: vector<u8, allocator<u8>>,
}

rt::derives!(StringBuffer8, base: StringBuffer);

impl StringBuffer8 {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<StringBuffer8Vtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(STRING_BUFFER8_VTABLE));
        self.data.destroy();
        StringBuffer::destroy(self);
    }

    #[inline]
    pub unsafe fn new(data: Ptr<vector<u8, allocator<u8>>>) -> Self {
        let mut this = Self { base: StringBuffer::new(), data: vector::new_move(data) };
        this.vptr = Ptr::new(rt::table!(STRING_BUFFER8_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn string(&self) -> StringView { StringView::with_characters(self.data.data(), self.data.size()) }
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
    type_info: ptr::null(),
    slots: StringBuffer8Vtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        string: |p0| unsafe { (*p0).string() },
    },
},));

rt::forward!(StringBuffer8 as NewWithData<vector<u8, allocator<u8>>>: new(data: Ptr<vector<u8, allocator<u8>>>) -> Self = Self::new);

/// Contains a 16 bit string (String16).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuffer16 {
    pub base: StringBuffer,
    pub data: String16,
}

rt::derives!(StringBuffer16, base: StringBuffer);

impl StringBuffer16 {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<StringBuffer16Vtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(STRING_BUFFER16_VTABLE));
        self.data.destroy();
        StringBuffer::destroy(self);
    }

    #[inline]
    pub unsafe fn new(data: Ptr<String16>) -> Self {
        let mut this = Self { base: StringBuffer::new(), data: String16::new_move(data) };
        this.vptr = Ptr::new(rt::table!(STRING_BUFFER16_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn string(&self) -> StringView {
        StringView::with_characters_u16(self.data.characters16(), self.data.length())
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
    type_info: ptr::null(),
    slots: StringBuffer16Vtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        string: |p0| unsafe { (*p0).string() },
    },
},));

impl StringBuffer {
    /// This method copies contents.
    pub unsafe fn create(string: StringView) -> unique_ptr<Self, default_delete<Self>> {
        if string.length() == 0 {
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<EmptyStringBuffer, default_delete<EmptyStringBuffer>>>(
                    EmptyStringBuffer::new(),
                ))
                .0,
            ));
        }
        if string.is8_bit() {
            return unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique_with_args_3::<StringBuffer8, _>(Ptr::to(
                    &mut rt::scoped(vector::with_first_first(
                        string.characters8(),
                        string.characters8().add(string.length()),
                    ))
                    .0,
                )))
                .0,
            ));
        }
        rt::object!(t = String16::construct_with_size_2(string.characters16(), string.length()));
        rt::scoped!(unique_ptr<StringBuffer16, default_delete<StringBuffer16>>, t_2 = make_unique_with_args_string_buffer16(t));
        unique_ptr::<Self, default_delete<Self>>::from_unique_ptr(t_2.p())
    }
}

/// Creates a string buffer instance which owns |str|, a 16 bit string.
pub unsafe fn string_buffer_from(str_: Ptr<String16>) -> unique_ptr<StringBuffer, default_delete<StringBuffer>> {
    if str_.is_empty() {
        return unique_ptr::<StringBuffer, default_delete<StringBuffer>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<EmptyStringBuffer, default_delete<EmptyStringBuffer>>>(
                EmptyStringBuffer::new(),
            ))
            .0,
        ));
    }
    unique_ptr::<StringBuffer, default_delete<StringBuffer>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(make_unique_with_args_string_buffer16(str_)).0,
    ))
}

/// Creates a string buffer instance which owns |str|, an 8 bit string.
/// 8 bit strings are used for LATIN1 text (which subsumes 7 bit ASCII, e.g.
/// our generated JSON), as well as for CBOR encoded binary messages.
pub unsafe fn string_buffer_from_u8(
    str_: Ptr<vector<u8, allocator<u8>>>,
) -> unique_ptr<StringBuffer, default_delete<StringBuffer>> {
    if str_.empty() {
        return unique_ptr::<StringBuffer, default_delete<StringBuffer>>::from_unique_ptr(Ptr::to(
            &mut rt::scoped(make_unique::<_, unique_ptr<EmptyStringBuffer, default_delete<EmptyStringBuffer>>>(
                EmptyStringBuffer::new(),
            ))
            .0,
        ));
    }
    unique_ptr::<StringBuffer, default_delete<StringBuffer>>::from_unique_ptr(Ptr::to(
        &mut rt::scoped(make_unique_with_args_3::<StringBuffer8, _>(str_)).0,
    ))
}

pub unsafe fn stack_trace_id_to_string(ret: Ptr<String16>, id: usize) {
    rt::object!(builder = String16Builder::construct());
    builder.append_number_usize(id);
    builder.to_string(ret);
}

impl ProtocolTypeTraitsString16 {
    pub unsafe fn deserialize(state: Ptr<DeserializerState>, value: Ptr<String16>) -> bool {
        let tokenizer = state.tokenizer();
        if matches!(tokenizer.token_tag(), CBORTokenTag::STRING8) {
            let str_ = tokenizer.get_string8();
            {
                rt::object!(String16, t = StringUtil::from_utf8(str_.data(), str_.size()));
                value.assign_move(t);
            }
            return true;
        }
        if matches!(tokenizer.token_tag(), CBORTokenTag::STRING16) {
            let str_ = tokenizer.get_string16_wire_rep();
            {
                rt::object!(String16, t = StringUtil::from_utf16_le(str_.data().cast(), str_.size() / 2));
                value.assign_move(t);
            }
            return true;
        }
        state.register_error(Error::BINDINGS_STRING_VALUE_EXPECTED);
        false
    }

    pub unsafe fn serialize(value: Ptr<String16>, bytes: Ptr<vector<u8, allocator<u8>>>) {
        encode_from_utf16(span::with_first(value.characters16(), value.length()), bytes);
    }
}

rt::forward!(ProtocolTypeTraitsString16 as Serialize<String16>: serialize(value: Ptr<String16>, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::serialize);

impl ProtocolTypeTraitsBinary {
    pub unsafe fn deserialize(state: Ptr<DeserializerState>, value: Ptr<Binary>) -> bool {
        let tokenizer = state.tokenizer();
        if matches!(tokenizer.token_tag(), CBORTokenTag::BINARY) {
            value.assign_move(Ptr::to(&mut rt::scoped(Binary::from_span(tokenizer.get_binary())).0));
            return true;
        }
        if matches!(tokenizer.token_tag(), CBORTokenTag::STRING8) {
            let str_span = tokenizer.get_string8();
            rt::object!(String16, mut str_ = StringUtil::from_utf8(str_span.data(), str_span.size()));
            let mut success = false;
            value.assign_move(Ptr::to(&mut rt::scoped(Binary::from_base64(str_.p(), success.p())).0));
            return success;
        }
        state.register_error(Error::BINDINGS_BINARY_VALUE_EXPECTED);
        false
    }

    pub unsafe fn serialize(value: Ptr<Binary>, bytes: Ptr<vector<u8, allocator<u8>>>) {
        encode_binary(span::with_first(value.data(), value.size()), bytes);
    }
}

rt::forward!(ProtocolTypeTraitsBinary as Serialize<Binary>: serialize(value: Ptr<Binary>, bytes: Ptr<vector<u8, allocator<u8>>>) = Self::serialize);

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/inspector/string_util.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
