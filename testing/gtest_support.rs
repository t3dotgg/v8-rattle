// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From testing/gtest-support.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::string::basic_string;

#[inline]
pub unsafe fn GetTypeName_i8(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::ctor_0(ret, c"signed char".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn GetTypeName_u8(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::ctor_0(ret, c"unsigned char".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn GetTypeName_i16(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::ctor_0(ret, c"short".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn GetTypeName_u16(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::ctor_0(ret, c"unsigned short".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn GetTypeName_i32(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::ctor_0(ret, c"int".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn GetTypeName_u32(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::ctor_0(ret, c"unsigned int".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn GetTypeName_isize(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::ctor_0(ret, c"long".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn GetTypeName_usize(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::ctor_0(ret, c"unsigned long".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn GetTypeName_i64(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::ctor_0(ret, c"long long".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn GetTypeName_u64(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::ctor_0(ret, c"unsigned long long".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn GetTypeName_f32(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::ctor_0(ret, c"float".as_ptr(), rt::zeroed!(allocator<i8>));
}

#[inline]
pub unsafe fn GetTypeName_f64(ret: *mut basic_string<i8>) {
    <basic_string<i8>>::ctor_0(ret, c"double".as_ptr(), rt::zeroed!(allocator<i8>));
}
