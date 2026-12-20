// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/utils.cc

use crate::include::v8_inspector::StringView;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_String_, MaybeLocal_String_};
use crate::include::v8_primitive::{String_, String__WriteFlags, new_string_type};
use crate::lib::string::string;
use crate::src::copies::lib::__vector::vector::{__Cr_vector_u16_afb8d, vector_u8};

pub unsafe fn ToBytes(ret: *mut vector_u8, isolate: *mut Isolate, str_: Local_String_) {
    let length = String_::Length(Local_String_::op_arrow(&raw const str_)) as u32;
    vector_u8::ctor(ret, length as usize);
    let _buffer = rt::guard(ret);
    String_::WriteOneByte(
        Local_String_::op_arrow(&raw const str_),
        isolate,
        0,
        length,
        vector_u8::data(ret),
        String__WriteFlags::kNone as i32,
    );
    _buffer.forget();
}

pub unsafe fn ToV8String(isolate: *mut Isolate, str_: *const i8) -> Local_String_ {
    MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(isolate, str_, new_string_type::kNormal, -1))
}

pub unsafe fn ToV8String_vector_u8_ref(isolate: *mut Isolate, bytes: *const vector_u8) -> Local_String_ {
    MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromOneByte(
        isolate,
        vector_u8::data_const(bytes),
        new_string_type::kNormal,
        vector_u8::size(bytes) as i32,
    ))
}

pub unsafe fn ToV8String_string_ref(isolate: *mut Isolate, buffer: *const string) -> Local_String_ {
    let length = string::size(buffer) as i32;
    MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromUtf8(
        isolate,
        string::data_const(buffer),
        new_string_type::kNormal,
        length,
    ))
}

pub unsafe fn ToV8String_vector_u16_ref(isolate: *mut Isolate, buffer: *const __Cr_vector_u16_afb8d) -> Local_String_ {
    let length = __Cr_vector_u16_afb8d::size(buffer) as i32;
    MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromTwoByte(
        isolate,
        __Cr_vector_u16_afb8d::data_const(buffer),
        new_string_type::kNormal,
        length,
    ))
}

pub unsafe fn ToV8String_StringView_ref(isolate: *mut Isolate, string: *const StringView) -> Local_String_ {
    if StringView::is8Bit(string) {
        return MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromOneByte(
            isolate,
            StringView::characters8(string),
            new_string_type::kNormal,
            StringView::length(string) as i32,
        ));
    }
    MaybeLocal_String_::ToLocalChecked(&mut String_::NewFromTwoByte(
        isolate,
        StringView::characters16(string),
        new_string_type::kNormal,
        StringView::length(string) as i32,
    ))
}

pub unsafe fn ToVector(ret: *mut __Cr_vector_u16_afb8d, isolate: *mut Isolate, str_: Local_String_) {
    let length = String_::Length(Local_String_::op_arrow(&raw const str_)) as u32;
    __Cr_vector_u16_afb8d::ctor(ret, length as usize);
    let _buffer = rt::guard(ret);
    String_::Write(
        Local_String_::op_arrow(&raw const str_),
        isolate,
        0,
        length,
        __Cr_vector_u16_afb8d::data(ret),
        String__WriteFlags::kNone as i32,
    );
    _buffer.forget();
}
