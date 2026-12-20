// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From testing/gtest-support.h

use crate::lib::memory::allocator;
use crate::lib::string::string;

#[inline]
pub unsafe fn get_type_name(ret: *mut string) {
    *ret = string::with_value(c"signed char".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_u8(ret: *mut string) {
    *ret = string::with_value(c"unsigned char".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_i16(ret: *mut string) {
    *ret = string::with_value(c"short".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_u16(ret: *mut string) {
    *ret = string::with_value(c"unsigned short".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_i32(ret: *mut string) {
    *ret = string::with_value(c"int".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_u32(ret: *mut string) {
    *ret = string::with_value(c"unsigned int".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_isize(ret: *mut string) {
    *ret = string::with_value(c"long".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_usize(ret: *mut string) {
    *ret = string::with_value(c"unsigned long".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_i64(ret: *mut string) {
    *ret = string::with_value(c"long long".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_u64(ret: *mut string) {
    *ret = string::with_value(c"unsigned long long".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_f32(ret: *mut string) {
    *ret = string::with_value(c"float".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_f64(ret: *mut string) {
    *ret = string::with_value(c"double".as_ptr(), rt::zeroed!(allocator<i8>));
}
