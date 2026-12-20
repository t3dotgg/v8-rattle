// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/inspector/string-util.cc, src/inspector/string-util.h

use crate::include::v8_inspector::{StringBuffer, StringView};
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::{Maybe, v8_Just_T_148_b0ff5, v8_Nothing_135_2a129};
use crate::include::v8_primitive::{String_, String__WriteFlags, new_string_type};
use crate::include::v8_value::Value;
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::{
    make_unique_T_712, unique_ptr_StringBuffer, unique_ptr_StringBuffer16, unique_ptr_StringBuffer8,
    unique_ptr_u16_array,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::string::u16string;
use crate::lib::string_view::basic_string_view;
use crate::src::copies::lib::__memory::shared_ptr::{
    make_shared_vector_u8_0, make_shared_vector_u8_447d, make_shared_vector_u8_vector_u8_0,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_StringBuffer16_String16_0, make_unique_StringBuffer8_vector_u8_0,
};
use crate::src::inspector::string_16::{String16, String16Builder};
use crate::third_party::inspector_protocol::crdtp::cbor::{CBORTokenizer, EncodeBinary, EncodeFromUTF16, cbor_token_tag};
use crate::third_party::inspector_protocol::crdtp::protocol_core::DeserializerState;
use crate::third_party::inspector_protocol::crdtp::status::error;

pub unsafe fn SplitByte(byte: u8, split: u8) -> pair<u8, u8> {
    pair::<u8, u8>::__Cr_new_i32_i32_0_i32_ref_i32_ref_155_9c0ba(
        (byte as i32).wrapping_shr(split as u32),
        (byte as i32 & 1i32.wrapping_shl(split as u32).wrapping_sub(1))
            .wrapping_shl(6i32.wrapping_sub(split as i32) as u32),
    )
}

pub unsafe fn DecodeByte(byte: i8) -> Maybe<u8> {
    if b'A' as i8 <= byte && byte <= b'Z' as i8 {
        return v8_Just_T_148_b0ff5::<u8>((byte as u8).wrapping_sub(b'A'));
    }
    if b'a' as i8 <= byte && byte <= b'z' as i8 {
        return v8_Just_T_148_b0ff5::<u8>((byte as u8).wrapping_sub(b'a').wrapping_add(26));
    }
    if b'0' as i8 <= byte && byte <= b'9' as i8 {
        return v8_Just_T_148_b0ff5::<u8>((byte as u8).wrapping_sub(b'0').wrapping_add(26).wrapping_add(26));
    }
    if byte as u8 == b'+' {
        return v8_Just_T_148_b0ff5::<u8>(62);
    }
    if byte as u8 == b'/' {
        return v8_Just_T_148_b0ff5::<u8>(63);
    }
    v8_Nothing_135_2a129()
}

impl Binary {
    pub unsafe fn toBase64(ret: *mut String16, this: *const Self) {
        let table: *const i8 = c"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/".as_ptr();
        if (*this).size() == 0 {
            String16::ctor(ret);
            return;
        }
        rt::local!(result, u16string);
        u16string::ctor(result);
        let _result = rt::guard(result);
        u16string::__Cr_reserve_usize_9c51a(result, 4usize.wrapping_mul((*this).size().wrapping_add(2) / 3));
        let mut last: u8 = 0;
        let mut n: usize = 0;
        while n < (*this).size() {
            let split = SplitByte(
                *vector_JsType::op_index((*this).bytes_.op_deref(), n),
                2usize.wrapping_add(2usize.wrapping_mul(n % 3)) as u8,
            );
            u16string::push_back_u16(result, *table.offset((split.first | last) as isize) as u16);
            n = n.wrapping_add(1);
            if n < (*this).size() && n % 3 == 0 {
                u16string::push_back_u16(result, *table.offset(split.second as isize) as u16);
                last = 0;
            } else {
                last = split.second;
            }
        }
        u16string::push_back_u16(result, *table.offset(last as isize) as u16);
        while u16string::__Cr_size_const_46945(result) % 4 > 0 {
            u16string::push_back_u16(result, b'=' as u16);
        }
        String16::v8_inspector_ctor_u16string_ref_a15d9(ret, result);
    }

    pub unsafe fn fromBase64(base64: *const String16, success: *mut bool) -> Self {
        if String16::isEmpty(base64) {
            *success = true;
            return Self::new();
        }
        *success = false;
        // Fail if the length is invalid or decoding would overflow.
        if String16::length(base64) % 4 != 0 || String16::length(base64).wrapping_add(4) < String16::length(base64) {
            return Self::new();
        }
        let mut result = vector_JsType::new();
        let _result = rt::guard(&raw mut result);
        vector_JsType::__Cr_reserve_usize_4df19(&raw mut result, 3usize.wrapping_mul(String16::length(base64)) / 4);
        let pad = b'=' as i8;
        // Iterate groups of four
        let mut i: usize = 0;
        while i < String16::length(base64) {
            let mut a: u8 = 0;
            let mut b: u8 = 0;
            let mut c: u8 = 0;
            let mut d: u8 = 0;
            if !Maybe::<u8>::v8_To_T_const_78c1d(&DecodeByte(String16::op_index(base64, i) as i8), &raw mut a) {
                return Self::new();
            }
            if !Maybe::<u8>::v8_To_T_const_78c1d(
                &DecodeByte(String16::op_index(base64, i.wrapping_add(1)) as i8),
                &raw mut b,
            ) {
                return Self::new();
            }
            if !Maybe::<u8>::v8_To_T_const_78c1d(
                &DecodeByte(String16::op_index(base64, i.wrapping_add(2)) as i8),
                &raw mut c,
            ) {
                // Padding is allowed only in the group on the last two positions
                if i.wrapping_add(4) < String16::length(base64)
                    || String16::op_index(base64, i.wrapping_add(2)) as i32 != pad as i32
                    || String16::op_index(base64, i.wrapping_add(3)) as i32 != pad as i32
                {
                    return Self::new();
                }
            }
            if !Maybe::<u8>::v8_To_T_const_78c1d(
                &DecodeByte(String16::op_index(base64, i.wrapping_add(3)) as i8),
                &raw mut d,
            ) {
                // Padding is allowed only in the group on the last two positions
                if i.wrapping_add(4) < String16::length(base64)
                    || String16::op_index(base64, i.wrapping_add(3)) as i32 != pad as i32
                {
                    return Self::new();
                }
            }
            vector_JsType::__Cr_push_back_T_780bf(&raw mut result, (a << 2) | (b as i32 >> 4) as u8);
            if String16::op_index(base64, i.wrapping_add(2)) != b'=' as u16 {
                vector_JsType::__Cr_push_back_T_780bf(&raw mut result, (0xFF & (b << 4)) | (c as i32 >> 2) as u8);
            }
            if String16::op_index(base64, i.wrapping_add(3)) != b'=' as u16 {
                vector_JsType::__Cr_push_back_T_780bf(&raw mut result, (0xFF & (c << 6)) | d);
            }
            i = i.wrapping_add(4);
        }
        *success = true;
        Self::new_shared_ptr_vector_u8(make_shared_vector_u8_vector_u8_0(&raw mut result))
    }
}

pub unsafe fn toV8String(isolate: *mut Isolate, string: *const String16) -> Local<String_> {
    if String16::isEmpty(string) {
        return String_::Empty(isolate);
    }
    MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromTwoByte(
        isolate,
        String16::characters16(string),
        new_string_type::kNormal,
        String16::length(string) as i32,
    ))
}

pub unsafe fn toV8StringInternalized_String16_ref(isolate: *mut Isolate, string: *const String16) -> Local<String_> {
    if String16::isEmpty(string) {
        return String_::Empty(isolate);
    }
    MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromTwoByte(
        isolate,
        String16::characters16(string),
        new_string_type::kInternalized,
        String16::length(string) as i32,
    ))
}

pub unsafe fn toV8StringInternalized(isolate: *mut Isolate, str_: *const i8) -> Local<String_> {
    MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(isolate, str_, new_string_type::kInternalized, -1))
}

pub unsafe fn toV8String_StringView_ref(isolate: *mut Isolate, string: *const StringView) -> Local<String_> {
    if StringView::length(string) == 0 {
        return String_::Empty(isolate);
    }
    if StringView::is8Bit(string) {
        return MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromOneByte(
            isolate,
            StringView::characters8(string),
            new_string_type::kNormal,
            StringView::length(string) as i32,
        ));
    }
    MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromTwoByte(
        isolate,
        StringView::characters16(string),
        new_string_type::kNormal,
        StringView::length(string) as i32,
    ))
}

/// TODO(dgozman): rename to toString16.
pub unsafe fn toProtocolString(ret: *mut String16, isolate: *mut Isolate, value: Local<String_>) {
    if value.base.base.IsEmpty()
        || Value::IsNullOrUndefined(Local::<String_>::op_arrow(&raw const value) as *const Value)
    {
        String16::ctor(ret);
        return;
    }
    let length = String_::Length(Local::<String_>::op_arrow(&raw const value)) as u32;
    let mut buffer =
        unique_ptr_u16_array::new_445(rt::operator_new(rt::array_size::<u16>(length as usize, 0)) as *mut u16);
    let _buffer = rt::guard(&raw mut buffer);
    String_::Write(
        Local::<String_>::op_arrow(&raw const value),
        isolate,
        0,
        length,
        buffer.get(),
        String__WriteFlags::kNone as i32,
    );
    String16::v8_inspector_ctor_u16_ptr_usize_d7b1a(ret, buffer.get(), length as usize);
}

/// Converts a v8::String to String16 truncated to at most |maxLength| UTF-16
/// code units (appending U+2026 '…' when truncated, without splitting a UTF-16
/// surrogate pair). Copies only the prefix via v8::String::Write so arbitrarily
/// large JS strings (e.g. Symbol.toStringTag values up to
/// v8::String::kMaxLength) never materialize large intermediate String16
/// allocations on the C++ heap.
pub unsafe fn toProtocolStringTruncated(
    ret: *mut String16,
    isolate: *mut Isolate,
    value: Local<String_>,
    maxLength: usize,
) {
    if value.base.base.IsEmpty()
        || Value::IsNullOrUndefined(Local::<String_>::op_arrow(&raw const value) as *const Value)
    {
        String16::ctor(ret);
        return;
    }
    let length = String_::Length(Local::<String_>::op_arrow(&raw const value)) as u32;
    if length == 0 || maxLength == 0 {
        String16::ctor(ret);
        return;
    }
    if length as usize <= maxLength {
        toProtocolString(ret, isolate, value);
        return;
    }
    let mut buffer = unique_ptr_u16_array::new_445(
        rt::operator_new(rt::array_size::<u16>(maxLength.wrapping_add(1), 0)) as *mut u16,
    );
    let _buffer = rt::guard(&raw mut buffer);
    String_::Write(
        Local::<String_>::op_arrow(&raw const value),
        isolate,
        0,
        maxLength as u32,
        buffer.get(),
        String__WriteFlags::kNone as i32,
    );
    let mut cutIndex = maxLength;
    // If the truncation boundary falls on a high (leading) surrogate
    // (0xD800..0xDBFF), back off by one code unit to avoid leaving an unpaired
    // leading surrogate before the ellipsis.
    if cutIndex > 0
        && *buffer.__Cr_op_index_usize_const_49957(cutIndex.wrapping_sub(1)) >= 0xD800
        && *buffer.__Cr_op_index_usize_const_49957(cutIndex.wrapping_sub(1)) <= 0xDBFF
    {
        cutIndex = cutIndex.wrapping_sub(1);
    }
    let kHorizontalEllipsis: u16 = 0x2026; // U+2026 HORIZONTAL ELLIPSIS ('…')
    *buffer.__Cr_op_index_usize_const_49957(cutIndex) = kHorizontalEllipsis;
    String16::v8_inspector_ctor_u16_ptr_usize_d7b1a(ret, buffer.get(), cutIndex.wrapping_add(1));
}

pub unsafe fn toProtocolStringWithTypeCheck(ret: *mut String16, isolate: *mut Isolate, value: Local<Value>) {
    if value.base.base.IsEmpty() || !Value::IsString(Local::<Value>::op_arrow(&raw const value)) {
        String16::ctor(ret);
        return;
    }
    toProtocolString(ret, isolate, value.v8_As_const_432_fa655::<String_>());
}

pub unsafe fn toString16(ret: *mut String16, string: *const StringView) {
    if StringView::length(string) == 0 {
        String16::ctor(ret);
        return;
    }
    if StringView::is8Bit(string) {
        String16::ctor_i8_ptr_usize(ret, StringView::characters8(string) as *const i8, StringView::length(string));
        return;
    }
    String16::v8_inspector_ctor_u16_ptr_usize_a2aae(ret, StringView::characters16(string), StringView::length(string));
}

pub unsafe fn toStringView(string: *const String16) -> StringView {
    if String16::isEmpty(string) {
        return StringView::new();
    }
    StringView::new_u16_ptr(String16::characters16(string), String16::length(string))
}

pub unsafe fn stringViewStartsWith(string: *const StringView, prefix: *const i8) -> bool {
    if StringView::length(string) == 0 {
        return *prefix == 0;
    }
    if StringView::is8Bit(string) {
        let mut i: usize = 0;
        let mut j: usize = 0;
        while *prefix.add(j) != 0 && i < StringView::length(string) {
            if *StringView::characters8(string).add(i) as i32 != *prefix.add(j) as i32 {
                return false;
            }
            i = i.wrapping_add(1);
            j = j.wrapping_add(1);
        }
    } else {
        let mut i: usize = 0;
        let mut j: usize = 0;
        while *prefix.add(j) != 0 && i < StringView::length(string) {
            if *StringView::characters16(string).add(i) as i32 != *prefix.add(j) as i32 {
                return false;
            }
            i = i.wrapping_add(1);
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyStringBuffer_vtable {
    pub destroy: unsafe fn(*mut EmptyStringBuffer),
    pub delete: unsafe fn(*mut EmptyStringBuffer),
    pub string: unsafe fn(*const EmptyStringBuffer) -> StringView,
}

pub static EmptyStringBuffer_VTABLE: rt::Const<(rt::VTable<EmptyStringBuffer_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: EmptyStringBuffer_vtable {
            destroy: EmptyStringBuffer::dtor,
            delete: |p0| unsafe {
                EmptyStringBuffer::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            string: EmptyStringBuffer::string,
        },
    },));

impl EmptyStringBuffer {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: StringBuffer::new() };
        this.base.vptr = &raw const EmptyStringBuffer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { StringBuffer::dtor(this as *mut StringBuffer); }

    #[inline]
    pub unsafe fn string(this: *const Self) -> StringView { StringView::new() }
}

/// Contains LATIN1 text data or CBOR encoded binary data in a vector.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuffer8 {
    pub base: StringBuffer,
    pub data_: vector_JsType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuffer8_vtable {
    pub destroy: unsafe fn(*mut StringBuffer8),
    pub delete: unsafe fn(*mut StringBuffer8),
    pub string: unsafe fn(*const StringBuffer8) -> StringView,
}

pub static StringBuffer8_VTABLE: rt::Const<(rt::VTable<StringBuffer8_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringBuffer8_vtable {
        destroy: StringBuffer8::dtor,
        delete: |p0| unsafe {
            StringBuffer8::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        string: StringBuffer8::string,
    },
},));

impl StringBuffer8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const StringBuffer8_VTABLE.0.0.slots as *const rt::Table;
        vector_JsType::__Cr_dtor_6810b(&raw mut (*this).data_);
        StringBuffer::dtor(this as *mut StringBuffer);
    }

    #[inline]
    pub unsafe fn new(data: *mut vector_JsType) -> Self {
        let mut this = Self { base: StringBuffer::new(), data_: vector_JsType::__Cr_new_T_8c437(data) };
        this.base.vptr = &raw const StringBuffer8_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn string(this: *const Self) -> StringView {
        StringView::new_u8_ptr(
            vector_JsType::data_const(&raw const (*this).data_),
            vector_JsType::size(&raw const (*this).data_),
        )
    }
}

/// Contains a 16 bit string (String16).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuffer16 {
    pub base: StringBuffer,
    pub data_: String16,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringBuffer16_vtable {
    pub destroy: unsafe fn(*mut StringBuffer16),
    pub delete: unsafe fn(*mut StringBuffer16),
    pub string: unsafe fn(*const StringBuffer16) -> StringView,
}

pub static StringBuffer16_VTABLE: rt::Const<(rt::VTable<StringBuffer16_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: StringBuffer16_vtable {
        destroy: StringBuffer16::dtor,
        delete: |p0| unsafe {
            StringBuffer16::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        string: StringBuffer16::string,
    },
},));

impl StringBuffer16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const StringBuffer16_VTABLE.0.0.slots as *const rt::Table;
        String16::dtor(&raw mut (*this).data_);
        StringBuffer::dtor(this as *mut StringBuffer);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, data: *mut String16) {
        *(this as *mut StringBuffer) = StringBuffer::new();
        (*this).base.vptr = &raw const StringBuffer16_VTABLE.0.0.slots as *const rt::Table;
        String16::v8_inspector_ctor_String16_ref_63135(&raw mut (*this).data_, data);
    }

    #[inline]
    pub unsafe fn string(this: *const Self) -> StringView {
        StringView::new_u16_ptr(
            String16::characters16(&raw const (*this).data_),
            String16::length(&raw const (*this).data_),
        )
    }
}

impl StringBuffer {
    /// This method copies contents.
    pub unsafe fn create(string: StringView) -> unique_ptr_StringBuffer {
        if StringView::length(&raw const string) == 0 {
            return unique_ptr_StringBuffer::__Cr_new_T_192_5224d::<EmptyStringBuffer>(
                &mut rt::scoped(make_unique_T_712::<EmptyStringBuffer>(EmptyStringBuffer::new())).0,
            );
        }
        if StringView::is8Bit(&raw const string) {
            return {
                rt::temp!(t_1, vector_JsType);
                rt::temp!(t_2, unique_ptr_StringBuffer8);
                vector_JsType::__Cr_ctor_T_T_211_ffbdf(
                    t_1.p(),
                    StringView::characters8(&raw const string),
                    StringView::characters8(&raw const string).add(StringView::length(&raw const string)),
                );
                *t_2.p() = make_unique_StringBuffer8_vector_u8_0(t_1.live());
                unique_ptr_StringBuffer::__Cr_new_T_192_5224d::<StringBuffer8>(t_2.live())
            };
        }
        {
            rt::temp!(t_3, String16);
            rt::temp!(t_4, unique_ptr_StringBuffer16);
            String16::v8_inspector_ctor_u16_ptr_usize_a2aae(
                t_3.p(),
                StringView::characters16(&raw const string),
                StringView::length(&raw const string),
            );
            *t_4.p() = make_unique_StringBuffer16_String16_0(t_3.live());
            unique_ptr_StringBuffer::__Cr_new_T_192_5224d::<StringBuffer16>(t_4.live())
        }
    }
}

/// Creates a string buffer instance which owns |str|, a 16 bit string.
pub unsafe fn StringBufferFrom(str_: *mut String16) -> unique_ptr_StringBuffer {
    if String16::isEmpty(str_) {
        return unique_ptr_StringBuffer::__Cr_new_T_192_5224d::<EmptyStringBuffer>(
            &mut rt::scoped(make_unique_T_712::<EmptyStringBuffer>(EmptyStringBuffer::new())).0,
        );
    }
    unique_ptr_StringBuffer::__Cr_new_T_192_5224d::<StringBuffer16>(
        &mut rt::scoped(make_unique_StringBuffer16_String16_0(str_)).0,
    )
}

/// Creates a string buffer instance which owns |str|, an 8 bit string.
/// 8 bit strings are used for LATIN1 text (which subsumes 7 bit ASCII, e.g.
/// our generated JSON), as well as for CBOR encoded binary messages.
pub unsafe fn StringBufferFrom_vector_u8(str_: *mut vector_JsType) -> unique_ptr_StringBuffer {
    if vector_JsType::empty(str_) {
        return unique_ptr_StringBuffer::__Cr_new_T_192_5224d::<EmptyStringBuffer>(
            &mut rt::scoped(make_unique_T_712::<EmptyStringBuffer>(EmptyStringBuffer::new())).0,
        );
    }
    unique_ptr_StringBuffer::__Cr_new_T_192_5224d::<StringBuffer8>(
        &mut rt::scoped(make_unique_StringBuffer8_vector_u8_0(str_)).0,
    )
}

pub unsafe fn stackTraceIdToString(ret: *mut String16, id: usize) {
    rt::local!(builder, String16Builder);
    String16Builder::ctor(builder);
    let _builder = rt::guard(builder);
    String16Builder::appendNumber_usize(builder, id);
    String16Builder::toString(ret, builder);
}

impl ProtocolTypeTraits_String16 {
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut String16) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::STRING8 {
            let str_ = CBORTokenizer::GetString8(tokenizer);
            {
                rt::temp!(t_1, String16);
                StringUtil::fromUTF8(t_1.p(), str_.data(), str_.size());
                String16::v8_inspector_op_assign_String16_ref_3cee2(value, t_1.live());
            }
            return true;
        }
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::STRING16 {
            let str_ = CBORTokenizer::GetString16WireRep(tokenizer);
            {
                rt::temp!(t_2, String16);
                StringUtil::fromUTF16LE(t_2.p(), str_.data() as *const u16, str_.size() / 2);
                String16::v8_inspector_op_assign_String16_ref_3cee2(value, t_2.live());
            }
            return true;
        }
        DeserializerState::RegisterError(state, error::BINDINGS_STRING_VALUE_EXPECTED);
        false
    }

    pub unsafe fn Serialize(value: *const String16, bytes: *mut vector_JsType) {
        EncodeFromUTF16(
            __Cr_span_af3c9::<u16, *const u16>::__Cr_new_T_usize_439_c8865(
                String16::characters16(value),
                String16::length(value),
            ),
            bytes,
        );
    }
}

impl ProtocolTypeTraits_Binary {
    pub unsafe fn Deserialize(state: *mut DeserializerState, value: *mut Binary) -> bool {
        let tokenizer = DeserializerState::tokenizer(state);
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::BINARY {
            Binary::protocol_op_assign_Binary_ref_60f47(
                value,
                &mut rt::scoped(Binary::fromSpan(CBORTokenizer::GetBinary(tokenizer))).0,
            );
            return true;
        }
        if CBORTokenizer::TokenTag(tokenizer) == cbor_token_tag::STRING8 {
            let str_span = CBORTokenizer::GetString8(tokenizer);
            let mut str_ = rt::room!(String16);
            StringUtil::fromUTF8(&raw mut str_, str_span.data(), str_span.size());
            let _str = rt::guard(&raw mut str_);
            let mut success = false;
            Binary::protocol_op_assign_Binary_ref_60f47(
                value,
                &mut rt::scoped(Binary::fromBase64(&raw const str_, &raw mut success)).0,
            );
            return success;
        }
        DeserializerState::RegisterError(state, error::BINDINGS_BINARY_VALUE_EXPECTED);
        false
    }

    pub unsafe fn Serialize(value: *const Binary, bytes: *mut vector_JsType) {
        EncodeBinary(
            __Cr_span_af3c9::<u8, *const u8>::__Cr_new_T_usize_439_c8865((*value).data(), (*value).size()),
            bytes,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringUtil {
    pub _empty: u8,
}

impl StringUtil {
    #[inline]
    pub unsafe fn fromUTF8(ret: *mut String16, data: *const u8, length: usize) {
        String16::fromUTF8(ret, data as *const i8, length);
    }

    #[inline]
    pub unsafe fn fromUTF16LE(ret: *mut String16, data: *const u16, length: usize) {
        String16::v8_inspector_fromUTF16LE_u16_ptr_usize_0f751(ret, data, length);
    }

    #[inline]
    pub unsafe fn CharactersLatin1(s: *const String16) -> *const u8 { std::ptr::null::<u8>() }

    #[inline]
    pub unsafe fn CharactersUTF8(s: *const String16) -> *const u8 { std::ptr::null::<u8>() }

    #[inline]
    pub unsafe fn CharactersUTF16(s: *const String16) -> *const u16 { String16::characters16(s) }

    #[inline]
    pub unsafe fn CharacterCount(s: *const String16) -> usize { String16::length(s) }
}

/// A read-only sequence of uninterpreted bytes with reference-counted storage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Binary {
    pub bytes_: shared_ptr<vector_JsType, *mut vector_JsType>,
}

impl rt::Destroy for Binary {
    #[inline(always)]
    unsafe fn destroy(this: *mut Binary) { Binary::dtor(this) }
}

impl Binary {
    #[inline]
    pub unsafe fn protocol_new_Binary_ref_3134e(p1: Self) -> Self {
        Self { bytes_: shared_ptr::<vector_JsType, *mut vector_JsType>::__Cr_new_T_d58d3(p1.bytes_) }
    }

    #[inline]
    pub unsafe fn protocol_new_Binary_ref_06a1f(p1: *mut Self) -> Self {
        Self { bytes_: shared_ptr::<vector_JsType, *mut vector_JsType>::__Cr_new_T_8c1f9(&raw mut (*p1).bytes_) }
    }

    #[inline]
    pub unsafe fn protocol_op_assign_Binary_ref_8c139(this: *mut Self, p1: Self) -> *mut Self {
        shared_ptr::<vector_JsType, *mut vector_JsType>::__Cr_op_assign_T_ad9e7(&raw mut (*this).bytes_, p1.bytes_);
        this
    }

    #[inline]
    pub unsafe fn protocol_op_assign_Binary_ref_60f47(this: *mut Self, p1: *mut Self) -> *mut Self {
        shared_ptr::<vector_JsType, *mut vector_JsType>::__Cr_op_assign_T_9eac1(
            &raw mut (*this).bytes_,
            &raw mut (*p1).bytes_,
        );
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        shared_ptr::<vector_JsType, *mut vector_JsType>::dtor(&raw mut (*this).bytes_);
    }

    #[inline]
    pub unsafe fn new() -> Self { Self { bytes_: make_shared_vector_u8_0() } }

    #[inline]
    pub unsafe fn data(self) -> *const u8 { vector_JsType::data(self.bytes_.op_arrow()) }

    #[inline]
    pub unsafe fn size(self) -> usize { vector_JsType::size(self.bytes_.op_arrow()) }

    #[inline]
    pub unsafe fn fromSpan(span: __Cr_span_af3c9<u8, *const u8>) -> Self {
        Self::new_shared_ptr_vector_u8(make_shared_vector_u8_447d(span.begin(), span.__Cr_end_const_2c54d()))
    }

    #[inline]
    pub unsafe fn fromBytes(bytes: *mut vector_JsType) -> Self {
        Self::new_shared_ptr_vector_u8(make_shared_vector_u8_vector_u8_0(bytes))
    }

    #[inline]
    pub unsafe fn new_shared_ptr_vector_u8(mut bytes: shared_ptr<vector_JsType, *mut vector_JsType>) -> Self {
        let _bytes = rt::guard(&raw mut bytes);
        Self { bytes_: shared_ptr::<vector_JsType, *mut vector_JsType>::__Cr_new_T_d58d3(bytes) }
    }
}

// See third_party/inspector_protocol/crdtp/serializer_traits.h.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_String16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProtocolTypeTraits_Binary {
    pub _empty: u8,
}

pub unsafe fn ConvertAssociatedData_String16(ret: *mut String16, data: basic_string_view<i8, char_traits_i8>) {
    String16::ctor_string_view(ret, data);
}
