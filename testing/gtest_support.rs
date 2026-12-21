// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From testing/gtest-support.h

use crate::lib::memory::allocator;
use crate::lib::string::string;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn get_type_name(ret: Ptr<string>) {
    *ret.m() = string::with_value(c"signed char".p(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_u8(ret: Ptr<string>) {
    *ret.m() = string::with_value(c"unsigned char".p(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_i16(ret: Ptr<string>) {
    *ret.m() = string::with_value(c"short".p(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_u16(ret: Ptr<string>) {
    *ret.m() = string::with_value(c"unsigned short".p(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_i32(ret: Ptr<string>) {
    *ret.m() = string::with_value(c"int".p(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_u32(ret: Ptr<string>) {
    *ret.m() = string::with_value(c"unsigned int".p(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_isize(ret: Ptr<string>) {
    *ret.m() = string::with_value(c"long".p(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_usize(ret: Ptr<string>) {
    *ret.m() = string::with_value(c"unsigned long".p(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_i64(ret: Ptr<string>) {
    *ret.m() = string::with_value(c"long long".p(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_u64(ret: Ptr<string>) {
    *ret.m() = string::with_value(c"unsigned long long".p(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_f32(ret: Ptr<string>) {
    *ret.m() = string::with_value(c"float".p(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn get_type_name_f64(ret: Ptr<string>) {
    *ret.m() = string::with_value(c"double".p(), rt::zeroed!(allocator<i8>));
}
