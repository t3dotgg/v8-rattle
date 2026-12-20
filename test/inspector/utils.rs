// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/utils.cc

use crate::include::v8_inspector::StringView;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_primitive::{NewStringType, String, WriteFlags};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::vector::vector;

pub unsafe fn to_bytes(ret: *mut vector<u8, allocator<u8>>, isolate: *mut Isolate, str_: Local<String>) {
    let length = String::length(Local::<String>::arrow(&raw const str_)) as u32;
    *ret = vector::<u8, allocator<u8>>::with_n_usize(length as usize);
    let _buffer = rt::guard(ret);
    String::write_one_byte(
        Local::<String>::arrow(&raw const str_),
        isolate,
        0,
        length,
        vector::<u8, allocator<u8>>::data_mut(ret),
        WriteFlags::NONE as i32,
    );
    core::mem::forget(_buffer);
}

pub unsafe fn to_v8_string(isolate: *mut Isolate, str_: *const i8) -> Local<String> {
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(isolate, str_, NewStringType::Normal, -1))
}

pub unsafe fn to_v8_string_u8(isolate: *mut Isolate, bytes: *const vector<u8, allocator<u8>>) -> Local<String> {
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_one_byte(
        isolate,
        vector::<u8, allocator<u8>>::data(bytes),
        NewStringType::Normal,
        vector::<u8, allocator<u8>>::size(bytes) as i32,
    ))
}

pub unsafe fn to_v8_string_string(isolate: *mut Isolate, buffer: *const string) -> Local<String> {
    let length = string::size(buffer) as i32;
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_utf8(
        isolate,
        string::data(buffer),
        NewStringType::Normal,
        length,
    ))
}

pub unsafe fn to_v8_string_u16(isolate: *mut Isolate, buffer: *const vector<u16, allocator<u16>>) -> Local<String> {
    let length = vector::<u16, allocator<u16>>::size(buffer) as i32;
    MaybeLocal::<String>::to_local_checked(&mut String::new_from_two_byte(
        isolate,
        vector::<u16, allocator<u16>>::data(buffer),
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

pub unsafe fn to_vector(ret: *mut vector<u16, allocator<u16>>, isolate: *mut Isolate, str_: Local<String>) {
    let length = String::length(Local::<String>::arrow(&raw const str_)) as u32;
    *ret = vector::<u16, allocator<u16>>::with_n(length as usize);
    let _buffer = rt::guard(ret);
    String::write(
        Local::<String>::arrow(&raw const str_),
        isolate,
        0,
        length,
        vector::<u16, allocator<u16>>::data_mut(ret),
        WriteFlags::NONE as i32,
    );
    core::mem::forget(_buffer);
}
