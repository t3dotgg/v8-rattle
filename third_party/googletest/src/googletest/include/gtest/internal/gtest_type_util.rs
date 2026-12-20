// Copyright 2008 Google Inc.
// All Rights Reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googletest/include/gtest/internal/gtest-type-util.h

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;

// GetTypeName<T>() returns a human-readable name of type T if and only if
// RTTI is enabled, otherwise it returns a dummy type name.
// NB: This function is also used in Google Mock, so don't move it inside of
// the typed-test-only section below.
pub unsafe fn GetTypeName_Large(ret: *mut string) {
    string::ctor_0(ret, c"<type>".as_ptr(), rt::zeroed!(allocator_i8));
}

pub unsafe fn GetTypeName_Small(ret: *mut string) {
    string::ctor_0(ret, c"<type>".as_ptr(), rt::zeroed!(allocator_i8));
}

pub unsafe fn GetTypeName_string(ret: *mut string) {
    string::ctor_0(ret, c"<type>".as_ptr(), rt::zeroed!(allocator_i8));
}

pub unsafe fn GetTypeName_vector_u8(ret: *mut string) {
    string::ctor_0(ret, c"<type>".as_ptr(), rt::zeroed!(allocator_i8));
}

pub unsafe fn GetTypeName_Float32Type(ret: *mut string) {
    string::ctor_0(ret, c"<type>".as_ptr(), rt::zeroed!(allocator_i8));
}

pub unsafe fn GetTypeName_Float64Type(ret: *mut string) {
    string::ctor_0(ret, c"<type>".as_ptr(), rt::zeroed!(allocator_i8));
}

pub unsafe fn GetTypeName_Word32Type(ret: *mut string) {
    string::ctor_0(ret, c"<type>".as_ptr(), rt::zeroed!(allocator_i8));
}

pub unsafe fn GetTypeName_Word64Type(ret: *mut string) {
    string::ctor_0(ret, c"<type>".as_ptr(), rt::zeroed!(allocator_i8));
}

pub unsafe fn GetTypeName_GroupPortableImpl(ret: *mut string) {
    string::ctor_0(ret, c"<type>".as_ptr(), rt::zeroed!(allocator_i8));
}

pub unsafe fn GetTypeName_GroupSse2Impl(ret: *mut string) {
    string::ctor_0(ret, c"<type>".as_ptr(), rt::zeroed!(allocator_i8));
}

pub unsafe fn GetTypeName_GroupSse2Polyfill(ret: *mut string) {
    string::ctor_0(ret, c"<type>".as_ptr(), rt::zeroed!(allocator_i8));
}

// Tuple-like type lists
#[repr(C)]
#[derive(Clone, Copy)]
pub struct gtest_type_params_MinorGCTestForType_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_f32_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_i32_u32_isize_usize_f32_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_i32_u32_isize_a525 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_i32_u32_isize_dfe4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_i32_u32_isize_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_i64_u64_i8_u8_7ba2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_i64_u64_i8_u8_a7f2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_isize_usize_f32_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_isize_usize_i64_0b86 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_isize_usize_i64_ef7e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_isize_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_i16_u16_i32_u32_3085 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_i16_u16_i32_u32_af59 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_i16_u16_i32_u32_00bf {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_i16_u16_i32_u32_isize_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_i8_u8_i16_u16_156c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_i8_u8_i16_u16_425d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_i8_u8_i16_u16_d9f0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_i8_u8_i16_u16_05e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_vector_u8_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_u8_i16_u16_i32_0122 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_u8_i16_u16_i32_a488 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_u8_i16_u16_i32_4ba8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_u8_i16_u16_i32_u32_isize_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_u8_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_u32_isize_usize_f32_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_u32_isize_usize_c7ba {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_u32_isize_usize_8df7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_u32_isize_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_u64_i8_u8_i16_7e9d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_u64_i8_u8_i16_f5e0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_usize_f32_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_usize_i64_u64_i8_2638 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_usize_i64_u64_i8_bf1c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_u16_i32_u32_isize_usize_f32_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_u16_i32_u32_1762 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_u16_i32_u32_43bb {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_u16_i32_u32_isize_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_Float32Type_Float64Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_Word32Type_Word64Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_GroupSse2Impl_383c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_f08a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_Large {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_string {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_u16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_Float64Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_Word64Type {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Types_GroupPortableImpl {
    pub _empty: u8,
}
