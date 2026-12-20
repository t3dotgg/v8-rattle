// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From testing/gtest-support.h

use crate::lib::memory::allocator;
use crate::lib::string::basic_string;

#[inline]
pub unsafe fn get_type_name(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::construct_with_s(ret, c"signed char".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_u8(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::construct_with_s(ret, c"unsigned char".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_i16(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::construct_with_s(ret, c"short".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_u16(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::construct_with_s(ret, c"unsigned short".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_i32(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::construct_with_s(ret, c"int".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_u32(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::construct_with_s(ret, c"unsigned int".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_isize(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::construct_with_s(ret, c"long".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_usize(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::construct_with_s(ret, c"unsigned long".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_i64(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::construct_with_s(ret, c"long long".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_u64(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::construct_with_s(ret, c"unsigned long long".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_f32(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::construct_with_s(ret, c"float".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_f64(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::construct_with_s(ret, c"double".as_ptr(), rt::zeroed!(allocator<i8>));
}
