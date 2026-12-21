// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/inspector/utils.cc

use crate::include::v8_inspector::StringView;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local;
use crate::include::v8_primitive::{NewStringType, String, WriteFlags};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn to_bytes(ret: Ptr<vector<u8, allocator<u8>>>, isolate: Ptr<Isolate>, str_: Local<String>) {
    let length = str_.length() as u32;
    *ret.m() = vector::<u8, allocator<u8>>::with_n(length as usize);
    let _buffer = rt::guard(ret);
    str_.write_one_byte(isolate, 0, length, ret.data_mut(), WriteFlags::NONE as i32);
    core::mem::forget(_buffer);
}

pub unsafe fn to_v8_string(isolate: Ptr<Isolate>, str_: Ptr<i8>) -> Local<String> {
    Ptr::to(&mut String::new_from_utf8(isolate, str_, NewStringType::Normal, -1)).to_local_checked()
}

pub unsafe fn to_v8_string_u8(isolate: Ptr<Isolate>, bytes: Ptr<vector<u8, allocator<u8>>>) -> Local<String> {
    Ptr::to(&mut String::new_from_one_byte(isolate, bytes.data(), NewStringType::Normal, bytes.size() as i32))
        .to_local_checked()
}

pub unsafe fn to_v8_string_string(isolate: Ptr<Isolate>, buffer: Ptr<string>) -> Local<String> {
    let length = buffer.size() as i32;
    Ptr::to(&mut String::new_from_utf8(isolate, buffer.data(), NewStringType::Normal, length)).to_local_checked()
}

pub unsafe fn to_v8_string_u16(isolate: Ptr<Isolate>, buffer: Ptr<vector<u16, allocator<u16>>>) -> Local<String> {
    let length = buffer.size() as i32;
    Ptr::to(&mut String::new_from_two_byte(isolate, buffer.data(), NewStringType::Normal, length)).to_local_checked()
}

pub unsafe fn to_v8_string_string_view(isolate: Ptr<Isolate>, string: Ptr<StringView>) -> Local<String> {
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

pub unsafe fn to_vector(ret: Ptr<vector<u16, allocator<u16>>>, isolate: Ptr<Isolate>, str_: Local<String>) {
    let length = str_.length() as u32;
    *ret.m() = vector::<u16, allocator<u16>>::with_n(length as usize);
    let _buffer = rt::guard(ret);
    str_.write(isolate, 0, length, ret.data_mut(), WriteFlags::NONE as i32);
    core::mem::forget(_buffer);
}
