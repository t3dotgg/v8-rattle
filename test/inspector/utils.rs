// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/utils.cc

use crate::include::v8_inspector::StringView;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_primitive::{NewStringType, String, WriteFlags};
use crate::lib::string::basic_string;
use crate::lib::vector::{VectorU16Allocator, VectorWasmType};

pub unsafe fn to_bytes(ret: *mut VectorWasmType, isolate: *mut Isolate, str_: Local<String>) {
    let length = String::length(Local::<String>::arrow(&raw const str_)) as u32;
    VectorWasmType::construct_from_usize(ret, length as usize);
    let _buffer = rt::guard(ret);
    String::write_one_byte(
        Local::<String>::arrow(&raw const str_),
        isolate,
        0,
        length,
        VectorWasmType::data(ret),
        WriteFlags::NONE as i32,
    );
    core::mem::forget(_buffer);
}

pub unsafe fn to_v8_string(isolate: *mut Isolate, str_: *const i8) -> Local<String> {
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, str_, NewStringType::Normal, -1))
}

pub unsafe fn to_v8_string_u8(isolate: *mut Isolate, bytes: *const VectorWasmType) -> Local<String> {
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_one_byte(
        isolate,
        VectorWasmType::data_const(bytes),
        NewStringType::Normal,
        VectorWasmType::size(bytes) as i32,
    ))
}

pub unsafe fn to_v8_string_string(isolate: *mut Isolate, buffer: *const basic_string<i8>) -> Local<String> {
    let length = <basic_string<i8>>::size(buffer) as i32;
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
        isolate,
        <basic_string<i8>>::data(buffer),
        NewStringType::Normal,
        length,
    ))
}

pub unsafe fn to_v8_string_u16(isolate: *mut Isolate, buffer: *const VectorU16Allocator) -> Local<String> {
    let length = VectorU16Allocator::size(buffer) as i32;
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_two_byte(
        isolate,
        VectorU16Allocator::data_const(buffer),
        NewStringType::Normal,
        length,
    ))
}

pub unsafe fn to_v8_string_string_view(isolate: *mut Isolate, string: *const StringView) -> Local<String> {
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

pub unsafe fn to_vector(ret: *mut VectorU16Allocator, isolate: *mut Isolate, str_: Local<String>) {
    let length = String::length(Local::<String>::arrow(&raw const str_)) as u32;
    VectorU16Allocator::construct(ret, length as usize);
    let _buffer = rt::guard(ret);
    String::write(
        Local::<String>::arrow(&raw const str_),
        isolate,
        0,
        length,
        VectorU16Allocator::data(ret),
        WriteFlags::NONE as i32,
    );
    core::mem::forget(_buffer);
}
