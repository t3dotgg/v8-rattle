// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/utils.cc

use crate::include::v8_inspector::StringView;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_primitive::{String_, String__WriteFlags, new_string_type};
use crate::lib::__vector::vector::{vector_JsType, vector_u16};
use crate::lib::string::basic_string;

pub unsafe fn ToBytes(ret: *mut vector_JsType, isolate: *mut Isolate, str_: Local<String_>) {
    let length = String_::Length(Local::<String_>::op_arrow(&raw const str_)) as u32;
    vector_JsType::__Cr_ctor_usize_4b223(ret, length as usize);
    let _buffer = rt::guard(ret);
    String_::WriteOneByte(
        Local::<String_>::op_arrow(&raw const str_),
        isolate,
        0,
        length,
        vector_JsType::data(ret),
        String__WriteFlags::kNone as i32,
    );
    core::mem::forget(_buffer);
}

pub unsafe fn ToV8String(isolate: *mut Isolate, str_: *const i8) -> Local<String_> {
    MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(isolate, str_, new_string_type::kNormal, -1))
}

pub unsafe fn ToV8String_vector_u8_ref(isolate: *mut Isolate, bytes: *const vector_JsType) -> Local<String_> {
    MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromOneByte(
        isolate,
        vector_JsType::data_const(bytes),
        new_string_type::kNormal,
        vector_JsType::size(bytes) as i32,
    ))
}

pub unsafe fn ToV8String_string_ref(isolate: *mut Isolate, buffer: *const basic_string<i8>) -> Local<String_> {
    let length = <basic_string<i8>>::__Cr_size_const_a6eef(buffer) as i32;
    MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromUtf8(
        isolate,
        <basic_string<i8>>::__Cr_data_const_40dc9(buffer),
        new_string_type::kNormal,
        length,
    ))
}

pub unsafe fn ToV8String_vector_u16_ref(isolate: *mut Isolate, buffer: *const vector_u16) -> Local<String_> {
    let length = vector_u16::size(buffer) as i32;
    MaybeLocal::<String_>::ToLocalChecked(&mut String_::NewFromTwoByte(
        isolate,
        vector_u16::data_const(buffer),
        new_string_type::kNormal,
        length,
    ))
}

pub unsafe fn ToV8String_StringView_ref(isolate: *mut Isolate, string: *const StringView) -> Local<String_> {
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

pub unsafe fn ToVector(ret: *mut vector_u16, isolate: *mut Isolate, str_: Local<String_>) {
    let length = String_::Length(Local::<String_>::op_arrow(&raw const str_)) as u32;
    vector_u16::__Cr_ctor_usize_1bd8b(ret, length as usize);
    let _buffer = rt::guard(ret);
    String_::Write(
        Local::<String_>::op_arrow(&raw const str_),
        isolate,
        0,
        length,
        vector_u16::data(ret),
        String__WriteFlags::kNone as i32,
    );
    core::mem::forget(_buffer);
}
