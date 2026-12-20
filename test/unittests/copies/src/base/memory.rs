// Copyright 2011 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/memory.h

use crate::src::base::memory::{
    ReadUnalignedValue_f32, ReadUnalignedValue_f64, ReadUnalignedValue_i16, ReadUnalignedValue_i8,
    ReadUnalignedValue_isize, WriteUnalignedValue_f32, WriteUnalignedValue_f64, WriteUnalignedValue_i16,
    WriteUnalignedValue_i32, WriteUnalignedValue_i8, WriteUnalignedValue_isize, WriteUnalignedValue_u16,
    WriteUnalignedValue_u8,
};

#[inline]
pub unsafe fn ReadLittleEndianValue_f64(p: usize) -> f64 { ReadUnalignedValue_f64(p) }

#[inline]
pub unsafe fn ReadLittleEndianValue_f32(p: usize) -> f32 { ReadUnalignedValue_f32(p) }

#[inline]
pub unsafe fn ReadLittleEndianValue_isize(p: usize) -> isize { ReadUnalignedValue_isize(p) }

#[inline]
pub unsafe fn ReadLittleEndianValue_i16(p: usize) -> i16 { ReadUnalignedValue_i16(p) }

#[inline]
pub unsafe fn ReadLittleEndianValue_i8(p: usize) -> i8 { ReadUnalignedValue_i8(p) }

#[inline]
pub unsafe fn WriteLittleEndianValue_f64(p: usize, value: f64) { WriteUnalignedValue_f64(p, value); }

#[inline]
pub unsafe fn WriteLittleEndianValue_f32(p: usize, value: f32) { WriteUnalignedValue_f32(p, value); }

#[inline]
pub unsafe fn WriteLittleEndianValue_i32(p: usize, value: i32) { WriteUnalignedValue_i32(p, value); }

#[inline]
pub unsafe fn WriteLittleEndianValue_isize(p: usize, value: isize) { WriteUnalignedValue_isize(p, value); }

#[inline]
pub unsafe fn WriteLittleEndianValue_i16(p: usize, value: i16) { WriteUnalignedValue_i16(p, value); }

#[inline]
pub unsafe fn WriteLittleEndianValue_i8(p: usize, value: i8) { WriteUnalignedValue_i8(p, value); }

#[inline]
pub unsafe fn WriteLittleEndianValue_u8(p: usize, value: u8) { WriteUnalignedValue_u8(p, value); }

#[inline]
pub unsafe fn WriteLittleEndianValue_u16(p: usize, value: u16) { WriteUnalignedValue_u16(p, value); }

#[inline]
pub unsafe fn ReadLittleEndianValue_i32(p: *mut i32) -> i32 {
    crate::test_::common::copies::src::base::memory::ReadLittleEndianValue_i32(p as usize)
}

#[inline]
pub unsafe fn ReadLittleEndianValue_isize_isize_ptr(p: *mut isize) -> isize { ReadLittleEndianValue_isize(p as usize) }

#[inline]
pub unsafe fn WriteLittleEndianValue_f64_f64_ptr(p: *mut f64, value: f64) {
    WriteLittleEndianValue_f64(p as usize, value);
}

#[inline]
pub unsafe fn WriteLittleEndianValue_f32_f32_ptr(p: *mut f32, value: f32) {
    WriteLittleEndianValue_f32(p as usize, value);
}

#[inline]
pub unsafe fn WriteLittleEndianValue_i32_i32_ptr(p: *mut i32, value: i32) {
    WriteLittleEndianValue_i32(p as usize, value);
}

#[inline]
pub unsafe fn WriteLittleEndianValue_isize_isize_ptr(p: *mut isize, value: isize) {
    WriteLittleEndianValue_isize(p as usize, value);
}

#[inline]
pub unsafe fn WriteLittleEndianValue_i16_i16_ptr(p: *mut i16, value: i16) {
    WriteLittleEndianValue_i16(p as usize, value);
}

#[inline]
pub unsafe fn WriteLittleEndianValue_i8_i8_ptr(p: *mut i8, value: i8) { WriteLittleEndianValue_i8(p as usize, value); }

#[inline]
pub unsafe fn WriteLittleEndianValue_u8_u8_ptr(p: *mut u8, value: u8) { WriteLittleEndianValue_u8(p as usize, value); }

#[inline]
pub unsafe fn WriteLittleEndianValue_u32(p: *mut u32, value: u32) {
    crate::src::base::memory::WriteLittleEndianValue_u32(p as usize, value);
}

#[inline]
pub unsafe fn WriteLittleEndianValue_usize(p: *mut usize, value: usize) {
    crate::src::base::memory::WriteLittleEndianValue_usize(p as usize, value);
}

#[inline]
pub unsafe fn WriteLittleEndianValue_u16_u16_ptr(p: *mut u16, value: u16) {
    WriteLittleEndianValue_u16(p as usize, value);
}
