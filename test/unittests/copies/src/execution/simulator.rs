// Copyright 2009 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/simulator.h

use crate::src::execution::isolate::Isolate;
use crate::src::objects::code::Code;
use crate::src::objects::tagged::Tagged_Code;
use crate::src::sandbox::hardware_support::EnterSandboxScope;
use crate::test_::common::copies::src::execution::simulator::GeneratedCode_i32;

// Use this class either as {GeneratedCode<ret, arg1, arg2>} or
// {GeneratedCode<ret(arg1, arg2)>} (see specialization below).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_bool_i32_ptr_i32_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut i32, *mut i32) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_f64_f64_f64_f64_3298 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(f64, f64, f64, f64, f64, f64, f64, f64, f64, isize) -> f64>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_f64_f64_f64 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(f64, f64) -> f64>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_f64_f64 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(f64) -> f64>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_f64_isize_isize_8731 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(isize, isize, isize, isize, isize, isize, isize, isize, isize, f64) -> f64>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_f64 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn() -> f64>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_f32_f32_f32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(f32, f32) -> f32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn() -> *mut i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_f64_ptr_f64_ptr_f64_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut f64, *mut f64, *mut f64) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_f64_ptr_f64_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut f64, *mut f64) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_f64_ptr_u16_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut f64, *mut u16) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_f64_f64_f64 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(f64, f64, f64) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_f32_ptr_f32_ptr_f32_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut f32, *mut f32, *mut f32) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_f32_ptr_f32_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut f32, *mut f32) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_f32_ptr_i32_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut f32, *mut i32) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_f32_f32_f32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(f32, f32, f32) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_f32_f32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(f32, f32) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_i32_i32_ptr_i32_ptr_i32_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(i32, *mut i32, *mut i32, *mut i32) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_i32_i32_i32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(i32, i32, i32) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_i32_i32_u32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(i32, i32, u32) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_i32_i32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(i32, i32) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_i32_u32_i32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(i32, u32, i32) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_i32_u32_u32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(i32, u32, u32) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_i32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(i32) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_isize_ptr_isize_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut isize, *mut isize) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_isize_4703 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(isize, *mut isize, *mut isize, *mut isize) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_isize_isize {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(isize, isize) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_isize {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(isize) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_i16_ptr_i32_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut i16, *mut i32) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_i16_i16_ptr_i16_ptr_i16_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(i16, *mut i16, *mut i16, *mut i16) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_i8_ptr_i16_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut i8, *mut i16) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_i8_ptr_i8_ptr_i16_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut i8, *mut i8, *mut i16) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_i8_ptr_i8_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut i8, *mut i8) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_i8_i8_ptr_i8_ptr_i8_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(i8, *mut i8, *mut i8, *mut i8) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_u8_ptr_u16_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut u8, *mut u16) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_u32_i32_u32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(u32, i32, u32) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_u32_u32_u32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(u32, u32, u32) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_u32_u32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(u32, u32) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_u32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(u32) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_usize_ptr_d7e2 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut usize, *mut usize, *mut usize, *mut usize) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_usize_ptr_37c0 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut usize, *mut usize, *mut usize) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_usize {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(usize) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_u16_ptr_i16_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut u16, *mut i16) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_u16_ptr_u32_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut u16, *mut u32) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_u16_ptr_u16_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut u16, *mut u16) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_void_ptr_void_ptr_i32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, i32) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_void_ptr_d663 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_:
        Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_void_ptr_3196 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_void_ptr_void_ptr_void_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_void_ptr_void_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i32_void_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut rt::c_void) -> i32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_isize_f64_f64_83b9 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<
        unsafe fn(
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
        ) -> isize,
    >,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_isize_f64_f64_eb14 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<
        unsafe fn(
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
        ) -> isize,
    >,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_isize_f64_f64_0eb3 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(f64, f64, f64, f64, f64, f64, f64, f64, f64, f64) -> isize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_isize_f64_isize_e13c {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<
        unsafe fn(
            f64,
            isize,
            f64,
            isize,
            f64,
            isize,
            f64,
            isize,
            f64,
            isize,
            f64,
            isize,
            f64,
            isize,
            f64,
            isize,
            f64,
            isize,
            f64,
            isize,
        ) -> isize,
    >,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_isize_isize_f64_a5f0 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<
        unsafe fn(
            isize,
            f64,
            isize,
            f64,
            isize,
            f64,
            isize,
            f64,
            isize,
            f64,
            isize,
            f64,
            isize,
            f64,
            isize,
            f64,
            isize,
            f64,
            isize,
            f64,
        ) -> isize,
    >,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_isize_isize_f64_c577 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(isize, f64, isize, f64, isize, f64, isize, f64, isize, f64, isize) -> isize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_isize_isize_f64_isize {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(isize, f64, isize) -> isize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_isize_isize_a07f {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<
        unsafe fn(
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
            f64,
        ) -> isize,
    >,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_isize_isize_c73c {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<
        unsafe fn(
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
            isize,
        ) -> isize,
    >,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_isize_isize_bd22 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(isize, isize, isize, isize, isize, isize, isize, isize, isize, isize) -> isize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_isize_isize_isize {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(isize, isize) -> isize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_isize_isize {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(isize) -> isize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_isize {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn() -> isize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i16 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn() -> i16>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_i8 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn() -> i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_u8 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn() -> u8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_u32_f64_f64_f64_f64 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(f64, f64, f64, f64) -> u32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_u32_f64 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(f64) -> u32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_u32_f32_f32_f32_f32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(f32, f32, f32, f32) -> u32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_u32_u32_u32_f32_f64 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(u32, u32, f32, f64) -> u32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_u32_u32_u32_u32_u32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(u32, u32, u32, u32) -> u32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_u32_u32_u32_u32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(u32, u32, u32) -> u32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_u32_u32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(u32) -> u32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_u32_usize_usize_usize_usize {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(usize, usize, usize, usize) -> u32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_u32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn() -> u32>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_usize_i32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(i32) -> usize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_usize_usize_ptr_usize_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut usize, *mut usize) -> usize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_usize_usize {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(usize) -> usize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_usize {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn() -> usize>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_u16_u16_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut u16) -> u16>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_u16 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn() -> u16>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_void_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn() -> *mut rt::c_void>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_void_const_u32_ptr_u32_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*const u32, *mut u32)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_void_i32 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(i32)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_void_void_ptr_8696 {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_void_void_ptr_void_ptr_void_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void, *mut rt::c_void)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_void_void_ptr_void_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut rt::c_void, *mut rt::c_void)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_void_void_ptr {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn(*mut rt::c_void)>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GeneratedCode_void {
    pub isolate_: *mut Isolate,
    pub fn_ptr_: Option<unsafe fn()>,
}

impl GeneratedCode_bool_i32_ptr_i32_ptr {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_f64_f64_f64_f64_3298 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_f64_f64_f64 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_f64_f64 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_f64_isize_isize_8731 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_f64 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_f32_f32_f32 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_ptr {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_f64_f64_f64 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_f32_f32_f32 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_f32_f32 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_i32_i32_i32 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_i32_i32_u32 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_i32_i32 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_i32_u32_i32 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_i32_u32_u32 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_i32 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_isize {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_u32_i32_u32 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_u32_u32_u32 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_u32_u32 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_u32 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_usize {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_void_ptr_void_ptr_i32 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_void_ptr_d663 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_void_ptr_3196 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_void_ptr_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_void_ptr {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_isize_f64_f64_83b9 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_isize_f64_f64_eb14 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_isize_f64_f64_0eb3 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_isize_f64_isize_e13c {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_isize_isize_f64_a5f0 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_isize_isize_f64_c577 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_isize_isize_f64_isize {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_isize_isize_a07f {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_isize_isize_c73c {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_isize_isize_bd22 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_isize_isize_isize {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_isize_isize {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_isize {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i16 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i8 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_u8 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_u32_f64_f64_f64_f64 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_u32_f64 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_u32_f32_f32_f32_f32 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_u32_u32_u32_f32_f64 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_u32_u32_u32_u32_u32 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_u32_u32_u32_u32 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_u32_u32 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_u32_usize_usize_usize_usize {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_u32 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_usize_i32 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_usize_usize {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_usize {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_u16 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_void_ptr {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_void_void_ptr_8696 {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_void_void_ptr_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_void_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_void_void_ptr {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_void {
    #[inline]
    pub unsafe fn FromAddress(isolate: *mut Isolate, addr: usize) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(addr) }
    }
}

impl GeneratedCode_i32_f64_ptr_f64_ptr_f64_ptr {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_f64_ptr_f64_ptr {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_f64_ptr_u16_ptr {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_f32_ptr_f32_ptr_f32_ptr {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_f32_ptr_f32_ptr {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_f32_ptr_i32_ptr {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_i32_i32_ptr_i32_ptr_i32_ptr {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_i32 {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_isize_ptr_isize_ptr {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_isize_4703 {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_isize_isize {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_i16_ptr_i32_ptr {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_i16_i16_ptr_i16_ptr_i16_ptr {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_i8_ptr_i16_ptr {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_i8_ptr_i8_ptr_i16_ptr {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_i8_ptr_i8_ptr {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_i8_i8_ptr_i8_ptr_i8_ptr {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_u8_ptr_u16_ptr {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_usize_ptr_d7e2 {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_usize_ptr_37c0 {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_u16_ptr_i16_ptr {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_u16_ptr_u32_ptr {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32_u16_ptr_u16_ptr {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_i32 {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_isize {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_usize_usize_ptr_usize_ptr {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_usize_usize {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_u16_u16_ptr {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_void_const_u32_ptr_u32_ptr {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_void_i32 {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_void {
    #[inline]
    pub unsafe fn FromBuffer(isolate: *mut Isolate, buffer: *mut u8) -> Self {
        Self { isolate_: isolate, fn_ptr_: rt::fn_from_word(buffer as usize) }
    }
}

impl GeneratedCode_f32_f32_f32 {
    #[inline]
    pub unsafe fn FromCode(isolate: *mut Isolate, code: Tagged_Code) -> Self {
        Self::FromAddress(isolate, Code::instruction_start(code.op_arrow()))
    }
}

impl GeneratedCode_i32_f64_f64_f64 {
    #[inline]
    pub unsafe fn FromCode(isolate: *mut Isolate, code: Tagged_Code) -> Self {
        Self::FromAddress(isolate, Code::instruction_start(code.op_arrow()))
    }
}

impl GeneratedCode_i32_f32_f32_f32 {
    #[inline]
    pub unsafe fn FromCode(isolate: *mut Isolate, code: Tagged_Code) -> Self {
        Self::FromAddress(isolate, Code::instruction_start(code.op_arrow()))
    }
}

impl GeneratedCode_i32_f32_f32 {
    #[inline]
    pub unsafe fn FromCode(isolate: *mut Isolate, code: Tagged_Code) -> Self {
        Self::FromAddress(isolate, Code::instruction_start(code.op_arrow()))
    }
}

impl GeneratedCode_i32_isize {
    #[inline]
    pub unsafe fn FromCode(isolate: *mut Isolate, code: Tagged_Code) -> Self {
        Self::FromAddress(isolate, Code::instruction_start(code.op_arrow()))
    }
}

impl GeneratedCode_isize {
    #[inline]
    pub unsafe fn FromCode(isolate: *mut Isolate, code: Tagged_Code) -> Self {
        Self::FromAddress(isolate, Code::instruction_start(code.op_arrow()))
    }
}

impl GeneratedCode_u32_f64 {
    #[inline]
    pub unsafe fn FromCode(isolate: *mut Isolate, code: Tagged_Code) -> Self {
        Self::FromAddress(isolate, Code::instruction_start(code.op_arrow()))
    }
}

impl GeneratedCode_usize {
    #[inline]
    pub unsafe fn FromCode(isolate: *mut Isolate, code: Tagged_Code) -> Self {
        Self::FromAddress(isolate, Code::instruction_start(code.op_arrow()))
    }
}

impl GeneratedCode_bool_i32_ptr_i32_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut i32, args_2: *mut i32) -> bool {
        rt::call_machine_code::<bool, (*mut i32, *mut i32)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_f64_f64_f64_f64_3298 {
    #[inline]
    pub unsafe fn Call(
        this: *mut Self,
        args: f64,
        args_2: f64,
        args_3: f64,
        args_4: f64,
        args_5: f64,
        args_6: f64,
        args_7: f64,
        args_8: f64,
        args_9: f64,
        args_10: isize,
    ) -> f64 {
        rt::call_machine_code::<f64, (f64, f64, f64, f64, f64, f64, f64, f64, f64, isize)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10),
        )
    }
}

impl GeneratedCode_f64_f64_f64 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: f64, args_2: f64) -> f64 {
        rt::call_machine_code::<f64, (f64, f64)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_f64_f64 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: f64) -> f64 {
        rt::call_machine_code::<f64, (f64,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }
}

impl GeneratedCode_f64_isize_isize_8731 {
    #[inline]
    pub unsafe fn Call(
        this: *mut Self,
        args: isize,
        args_2: isize,
        args_3: isize,
        args_4: isize,
        args_5: isize,
        args_6: isize,
        args_7: isize,
        args_8: isize,
        args_9: isize,
        args_10: f64,
    ) -> f64 {
        rt::call_machine_code::<f64, (isize, isize, isize, isize, isize, isize, isize, isize, isize, f64)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10),
        )
    }
}

impl GeneratedCode_f64 {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> f64 { rt::call_machine_code::<f64, ()>(rt::fn_address((*this).fn_ptr_), ()) }
}

impl GeneratedCode_f32_f32_f32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: f32, args_2: f32) -> f32 {
        rt::call_machine_code::<f32, (f32, f32)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> *mut i32 {
        rt::call_machine_code::<*mut i32, ()>(rt::fn_address((*this).fn_ptr_), ())
    }
}

impl GeneratedCode_i32_f64_ptr_f64_ptr_f64_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut f64, args_2: *mut f64, args_3: *mut f64) -> i32 {
        rt::call_machine_code::<i32, (*mut f64, *mut f64, *mut f64)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3),
        )
    }
}

impl GeneratedCode_i32_f64_ptr_f64_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut f64, args_2: *mut f64) -> i32 {
        rt::call_machine_code::<i32, (*mut f64, *mut f64)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_f64_ptr_u16_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut f64, args_2: *mut u16) -> i32 {
        rt::call_machine_code::<i32, (*mut f64, *mut u16)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_f64_f64_f64 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: f64, args_2: f64, args_3: f64) -> i32 {
        rt::call_machine_code::<i32, (f64, f64, f64)>(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3))
    }
}

impl GeneratedCode_i32_f32_ptr_f32_ptr_f32_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut f32, args_2: *mut f32, args_3: *mut f32) -> i32 {
        rt::call_machine_code::<i32, (*mut f32, *mut f32, *mut f32)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3),
        )
    }
}

impl GeneratedCode_i32_f32_ptr_f32_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut f32, args_2: *mut f32) -> i32 {
        rt::call_machine_code::<i32, (*mut f32, *mut f32)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_f32_ptr_i32_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut f32, args_2: *mut i32) -> i32 {
        rt::call_machine_code::<i32, (*mut f32, *mut i32)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_f32_f32_f32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: f32, args_2: f32, args_3: f32) -> i32 {
        rt::call_machine_code::<i32, (f32, f32, f32)>(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3))
    }
}

impl GeneratedCode_i32_f32_f32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: f32, args_2: f32) -> i32 {
        rt::call_machine_code::<i32, (f32, f32)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_i32_i32_ptr_i32_ptr_i32_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: i32, args_2: *mut i32, args_3: *mut i32, args_4: *mut i32) -> i32 {
        rt::call_machine_code::<i32, (i32, *mut i32, *mut i32, *mut i32)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode_i32_i32_i32_i32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: i32, args_2: i32, args_3: i32) -> i32 {
        rt::call_machine_code::<i32, (i32, i32, i32)>(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3))
    }
}

impl GeneratedCode_i32_i32_i32_u32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: i32, args_2: i32, args_3: u32) -> i32 {
        rt::call_machine_code::<i32, (i32, i32, u32)>(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3))
    }
}

impl GeneratedCode_i32_i32_i32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: i32, args_2: i32) -> i32 {
        rt::call_machine_code::<i32, (i32, i32)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_i32_u32_i32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: i32, args_2: u32, args_3: i32) -> i32 {
        rt::call_machine_code::<i32, (i32, u32, i32)>(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3))
    }
}

impl GeneratedCode_i32_i32_u32_u32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: i32, args_2: u32, args_3: u32) -> i32 {
        rt::call_machine_code::<i32, (i32, u32, u32)>(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3))
    }
}

impl GeneratedCode_i32_i32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: i32) -> i32 {
        rt::call_machine_code::<i32, (i32,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }
}

impl GeneratedCode_i32_isize_ptr_isize_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut isize, args_2: *mut isize) -> i32 {
        rt::call_machine_code::<i32, (*mut isize, *mut isize)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_isize_4703 {
    #[inline]
    pub unsafe fn Call(
        this: *mut Self,
        args: isize,
        args_2: *mut isize,
        args_3: *mut isize,
        args_4: *mut isize,
    ) -> i32 {
        rt::call_machine_code::<i32, (isize, *mut isize, *mut isize, *mut isize)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode_i32_isize_isize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: isize, args_2: isize) -> i32 {
        rt::call_machine_code::<i32, (isize, isize)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_isize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: isize) -> i32 {
        rt::call_machine_code::<i32, (isize,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }
}

impl GeneratedCode_i32_i16_ptr_i32_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut i16, args_2: *mut i32) -> i32 {
        rt::call_machine_code::<i32, (*mut i16, *mut i32)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_i16_i16_ptr_i16_ptr_i16_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: i16, args_2: *mut i16, args_3: *mut i16, args_4: *mut i16) -> i32 {
        rt::call_machine_code::<i32, (i16, *mut i16, *mut i16, *mut i16)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode_i32_i8_ptr_i16_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut i8, args_2: *mut i16) -> i32 {
        rt::call_machine_code::<i32, (*mut i8, *mut i16)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_i8_ptr_i8_ptr_i16_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut i8, args_2: *mut i8, args_3: *mut i16) -> i32 {
        rt::call_machine_code::<i32, (*mut i8, *mut i8, *mut i16)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3),
        )
    }
}

impl GeneratedCode_i32_i8_ptr_i8_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut i8, args_2: *mut i8) -> i32 {
        rt::call_machine_code::<i32, (*mut i8, *mut i8)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_i8_i8_ptr_i8_ptr_i8_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: i8, args_2: *mut i8, args_3: *mut i8, args_4: *mut i8) -> i32 {
        rt::call_machine_code::<i32, (i8, *mut i8, *mut i8, *mut i8)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode_i32_u8_ptr_u16_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut u8, args_2: *mut u16) -> i32 {
        rt::call_machine_code::<i32, (*mut u8, *mut u16)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_u32_i32_u32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: u32, args_2: i32, args_3: u32) -> i32 {
        rt::call_machine_code::<i32, (u32, i32, u32)>(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3))
    }
}

impl GeneratedCode_i32_u32_u32_u32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: u32, args_2: u32, args_3: u32) -> i32 {
        rt::call_machine_code::<i32, (u32, u32, u32)>(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3))
    }
}

impl GeneratedCode_i32_u32_u32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: u32, args_2: u32) -> i32 {
        rt::call_machine_code::<i32, (u32, u32)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_u32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: u32) -> i32 {
        rt::call_machine_code::<i32, (u32,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }
}

impl GeneratedCode_i32_usize_ptr_d7e2 {
    #[inline]
    pub unsafe fn Call(
        this: *mut Self,
        args: *mut usize,
        args_2: *mut usize,
        args_3: *mut usize,
        args_4: *mut usize,
    ) -> i32 {
        rt::call_machine_code::<i32, (*mut usize, *mut usize, *mut usize, *mut usize)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode_i32_usize_ptr_37c0 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut usize, args_2: *mut usize, args_3: *mut usize) -> i32 {
        rt::call_machine_code::<i32, (*mut usize, *mut usize, *mut usize)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3),
        )
    }
}

impl GeneratedCode_i32_usize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: usize) -> i32 {
        rt::call_machine_code::<i32, (usize,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }
}

impl GeneratedCode_i32_u16_ptr_i16_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut u16, args_2: *mut i16) -> i32 {
        rt::call_machine_code::<i32, (*mut u16, *mut i16)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_u16_ptr_u32_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut u16, args_2: *mut u32) -> i32 {
        rt::call_machine_code::<i32, (*mut u16, *mut u32)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_u16_ptr_u16_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut u16, args_2: *mut u16) -> i32 {
        rt::call_machine_code::<i32, (*mut u16, *mut u16)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_i32_void_ptr_void_ptr_i32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void, args_3: i32) -> i32 {
        rt::call_machine_code::<i32, (*mut rt::c_void, *mut rt::c_void, i32)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3),
        )
    }
}

impl GeneratedCode_i32_void_ptr_d663 {
    #[inline]
    pub unsafe fn Call(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
        args_5: *mut rt::c_void,
    ) -> i32 {
        rt::call_machine_code::<
            i32,
            (*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void),
        >(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3, args_4, args_5))
    }
}

impl GeneratedCode_i32_void_ptr_3196 {
    #[inline]
    pub unsafe fn Call(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
    ) -> i32 {
        rt::call_machine_code::<i32, (*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode_i32_void_ptr_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn Call(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
    ) -> i32 {
        rt::call_machine_code::<i32, (*mut rt::c_void, *mut rt::c_void, *mut rt::c_void)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3),
        )
    }
}

impl GeneratedCode_i32_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void) -> i32 {
        rt::call_machine_code::<i32, (*mut rt::c_void, *mut rt::c_void)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2),
        )
    }
}

impl GeneratedCode_i32_void_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut rt::c_void) -> i32 {
        rt::call_machine_code::<i32, (*mut rt::c_void,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }
}

impl GeneratedCode_isize_f64_f64_83b9 {
    #[inline]
    pub unsafe fn Call(
        this: *mut Self,
        args: f64,
        args_2: f64,
        args_3: f64,
        args_4: f64,
        args_5: f64,
        args_6: f64,
        args_7: f64,
        args_8: f64,
        args_9: f64,
        args_10: f64,
        args_11: f64,
        args_12: f64,
        args_13: f64,
        args_14: f64,
        args_15: f64,
        args_16: f64,
        args_17: f64,
        args_18: f64,
        args_19: f64,
        args_20: f64,
    ) -> isize {
        rt::call_machine_code::<
            isize,
            (f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64, f64),
        >(
            rt::fn_address((*this).fn_ptr_),
            (
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
                args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
            ),
        )
    }
}

impl GeneratedCode_isize_f64_f64_eb14 {
    #[inline]
    pub unsafe fn Call(
        this: *mut Self,
        args: f64,
        args_2: f64,
        args_3: f64,
        args_4: f64,
        args_5: f64,
        args_6: f64,
        args_7: f64,
        args_8: f64,
        args_9: f64,
        args_10: f64,
        args_11: isize,
        args_12: isize,
        args_13: isize,
        args_14: isize,
        args_15: isize,
        args_16: isize,
        args_17: isize,
        args_18: isize,
        args_19: isize,
        args_20: isize,
    ) -> isize {
        rt::call_machine_code::<
            isize,
            (
                f64,
                f64,
                f64,
                f64,
                f64,
                f64,
                f64,
                f64,
                f64,
                f64,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
            ),
        >(
            rt::fn_address((*this).fn_ptr_),
            (
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
                args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
            ),
        )
    }
}

impl GeneratedCode_isize_f64_f64_0eb3 {
    #[inline]
    pub unsafe fn Call(
        this: *mut Self,
        args: f64,
        args_2: f64,
        args_3: f64,
        args_4: f64,
        args_5: f64,
        args_6: f64,
        args_7: f64,
        args_8: f64,
        args_9: f64,
        args_10: f64,
    ) -> isize {
        rt::call_machine_code::<isize, (f64, f64, f64, f64, f64, f64, f64, f64, f64, f64)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10),
        )
    }
}

impl GeneratedCode_isize_f64_isize_e13c {
    #[inline]
    pub unsafe fn Call(
        this: *mut Self,
        args: f64,
        args_2: isize,
        args_3: f64,
        args_4: isize,
        args_5: f64,
        args_6: isize,
        args_7: f64,
        args_8: isize,
        args_9: f64,
        args_10: isize,
        args_11: f64,
        args_12: isize,
        args_13: f64,
        args_14: isize,
        args_15: f64,
        args_16: isize,
        args_17: f64,
        args_18: isize,
        args_19: f64,
        args_20: isize,
    ) -> isize {
        rt::call_machine_code::<
            isize,
            (
                f64,
                isize,
                f64,
                isize,
                f64,
                isize,
                f64,
                isize,
                f64,
                isize,
                f64,
                isize,
                f64,
                isize,
                f64,
                isize,
                f64,
                isize,
                f64,
                isize,
            ),
        >(
            rt::fn_address((*this).fn_ptr_),
            (
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
                args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
            ),
        )
    }
}

impl GeneratedCode_isize_isize_f64_a5f0 {
    #[inline]
    pub unsafe fn Call(
        this: *mut Self,
        args: isize,
        args_2: f64,
        args_3: isize,
        args_4: f64,
        args_5: isize,
        args_6: f64,
        args_7: isize,
        args_8: f64,
        args_9: isize,
        args_10: f64,
        args_11: isize,
        args_12: f64,
        args_13: isize,
        args_14: f64,
        args_15: isize,
        args_16: f64,
        args_17: isize,
        args_18: f64,
        args_19: isize,
        args_20: f64,
    ) -> isize {
        rt::call_machine_code::<
            isize,
            (
                isize,
                f64,
                isize,
                f64,
                isize,
                f64,
                isize,
                f64,
                isize,
                f64,
                isize,
                f64,
                isize,
                f64,
                isize,
                f64,
                isize,
                f64,
                isize,
                f64,
            ),
        >(
            rt::fn_address((*this).fn_ptr_),
            (
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
                args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
            ),
        )
    }
}

impl GeneratedCode_isize_isize_f64_c577 {
    #[inline]
    pub unsafe fn Call(
        this: *mut Self,
        args: isize,
        args_2: f64,
        args_3: isize,
        args_4: f64,
        args_5: isize,
        args_6: f64,
        args_7: isize,
        args_8: f64,
        args_9: isize,
        args_10: f64,
        args_11: isize,
    ) -> isize {
        rt::call_machine_code::<isize, (isize, f64, isize, f64, isize, f64, isize, f64, isize, f64, isize)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11),
        )
    }
}

impl GeneratedCode_isize_isize_f64_isize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: isize, args_2: f64, args_3: isize) -> isize {
        rt::call_machine_code::<isize, (isize, f64, isize)>(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3))
    }
}

impl GeneratedCode_isize_isize_a07f {
    #[inline]
    pub unsafe fn Call(
        this: *mut Self,
        args: isize,
        args_2: isize,
        args_3: isize,
        args_4: isize,
        args_5: isize,
        args_6: isize,
        args_7: isize,
        args_8: isize,
        args_9: isize,
        args_10: isize,
        args_11: f64,
        args_12: f64,
        args_13: f64,
        args_14: f64,
        args_15: f64,
        args_16: f64,
        args_17: f64,
        args_18: f64,
        args_19: f64,
        args_20: f64,
    ) -> isize {
        rt::call_machine_code::<
            isize,
            (
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                f64,
                f64,
                f64,
                f64,
                f64,
                f64,
                f64,
                f64,
                f64,
                f64,
            ),
        >(
            rt::fn_address((*this).fn_ptr_),
            (
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
                args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
            ),
        )
    }
}

impl GeneratedCode_isize_isize_c73c {
    #[inline]
    pub unsafe fn Call(
        this: *mut Self,
        args: isize,
        args_2: isize,
        args_3: isize,
        args_4: isize,
        args_5: isize,
        args_6: isize,
        args_7: isize,
        args_8: isize,
        args_9: isize,
        args_10: isize,
        args_11: isize,
        args_12: isize,
        args_13: isize,
        args_14: isize,
        args_15: isize,
        args_16: isize,
        args_17: isize,
        args_18: isize,
        args_19: isize,
        args_20: isize,
    ) -> isize {
        rt::call_machine_code::<
            isize,
            (
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
                isize,
            ),
        >(
            rt::fn_address((*this).fn_ptr_),
            (
                args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
                args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
            ),
        )
    }
}

impl GeneratedCode_isize_isize_bd22 {
    #[inline]
    pub unsafe fn Call(
        this: *mut Self,
        args: isize,
        args_2: isize,
        args_3: isize,
        args_4: isize,
        args_5: isize,
        args_6: isize,
        args_7: isize,
        args_8: isize,
        args_9: isize,
        args_10: isize,
    ) -> isize {
        rt::call_machine_code::<isize, (isize, isize, isize, isize, isize, isize, isize, isize, isize, isize)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10),
        )
    }
}

impl GeneratedCode_isize_isize_isize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: isize, args_2: isize) -> isize {
        rt::call_machine_code::<isize, (isize, isize)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_isize_isize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: isize) -> isize {
        rt::call_machine_code::<isize, (isize,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }
}

impl GeneratedCode_isize {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> isize {
        rt::call_machine_code::<isize, ()>(rt::fn_address((*this).fn_ptr_), ())
    }
}

impl GeneratedCode_i16 {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> i16 { rt::call_machine_code::<i16, ()>(rt::fn_address((*this).fn_ptr_), ()) }
}

impl GeneratedCode_i8 {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> i8 { rt::call_machine_code::<i8, ()>(rt::fn_address((*this).fn_ptr_), ()) }
}

impl GeneratedCode_u8 {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> u8 { rt::call_machine_code::<u8, ()>(rt::fn_address((*this).fn_ptr_), ()) }
}

impl GeneratedCode_u32_f64_f64_f64_f64 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: f64, args_2: f64, args_3: f64, args_4: f64) -> u32 {
        rt::call_machine_code::<u32, (f64, f64, f64, f64)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode_u32_f64 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: f64) -> u32 {
        rt::call_machine_code::<u32, (f64,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }
}

impl GeneratedCode_u32_f32_f32_f32_f32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: f32, args_2: f32, args_3: f32, args_4: f32) -> u32 {
        rt::call_machine_code::<u32, (f32, f32, f32, f32)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode_u32_u32_u32_f32_f64 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: u32, args_2: u32, args_3: f32, args_4: f64) -> u32 {
        rt::call_machine_code::<u32, (u32, u32, f32, f64)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode_u32_u32_u32_u32_u32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: u32, args_2: u32, args_3: u32, args_4: u32) -> u32 {
        rt::call_machine_code::<u32, (u32, u32, u32, u32)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode_u32_u32_u32_u32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: u32, args_2: u32, args_3: u32) -> u32 {
        rt::call_machine_code::<u32, (u32, u32, u32)>(rt::fn_address((*this).fn_ptr_), (args, args_2, args_3))
    }
}

impl GeneratedCode_u32_u32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: u32) -> u32 {
        rt::call_machine_code::<u32, (u32,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }
}

impl GeneratedCode_u32_usize_usize_usize_usize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: usize, args_2: usize, args_3: usize, args_4: usize) -> u32 {
        rt::call_machine_code::<u32, (usize, usize, usize, usize)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode_u32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> u32 { rt::call_machine_code::<u32, ()>(rt::fn_address((*this).fn_ptr_), ()) }
}

impl GeneratedCode_usize_i32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: i32) -> usize {
        rt::call_machine_code::<usize, (i32,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }
}

impl GeneratedCode_usize_usize_ptr_usize_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut usize, args_2: *mut usize) -> usize {
        rt::call_machine_code::<usize, (*mut usize, *mut usize)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_usize_usize {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: usize) -> usize {
        rt::call_machine_code::<usize, (usize,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }
}

impl GeneratedCode_usize {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> usize {
        rt::call_machine_code::<usize, ()>(rt::fn_address((*this).fn_ptr_), ())
    }
}

impl GeneratedCode_u16_u16_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut u16) -> u16 {
        rt::call_machine_code::<u16, (*mut u16,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }
}

impl GeneratedCode_u16 {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> u16 { rt::call_machine_code::<u16, ()>(rt::fn_address((*this).fn_ptr_), ()) }
}

impl GeneratedCode_void_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> *mut rt::c_void {
        rt::call_machine_code::<*mut rt::c_void, ()>(rt::fn_address((*this).fn_ptr_), ())
    }
}

impl GeneratedCode_void_const_u32_ptr_u32_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *const u32, args_2: *mut u32) {
        rt::call_machine_code::<(), (*const u32, *mut u32)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_void_i32 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: i32) {
        rt::call_machine_code::<(), (i32,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }
}

impl GeneratedCode_void_void_ptr_8696 {
    #[inline]
    pub unsafe fn Call(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
    ) {
        rt::call_machine_code::<(), (*mut rt::c_void, *mut rt::c_void, *mut rt::c_void, *mut rt::c_void)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3, args_4),
        )
    }
}

impl GeneratedCode_void_void_ptr_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void, args_3: *mut rt::c_void) {
        rt::call_machine_code::<(), (*mut rt::c_void, *mut rt::c_void, *mut rt::c_void)>(
            rt::fn_address((*this).fn_ptr_),
            (args, args_2, args_3),
        )
    }
}

impl GeneratedCode_void_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void) {
        rt::call_machine_code::<(), (*mut rt::c_void, *mut rt::c_void)>(rt::fn_address((*this).fn_ptr_), (args, args_2))
    }
}

impl GeneratedCode_void_void_ptr {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut rt::c_void) {
        rt::call_machine_code::<(), (*mut rt::c_void,)>(rt::fn_address((*this).fn_ptr_), (args,))
    }
}

impl GeneratedCode_void {
    #[inline]
    pub unsafe fn Call(this: *mut Self) { rt::call_machine_code::<(), ()>(rt::fn_address((*this).fn_ptr_), ()) }
}

impl GeneratedCode_bool_i32_ptr_i32_ptr {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: *mut i32, args_2: *mut i32) -> bool {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2)
    }
}

impl GeneratedCode_f64_f64_f64_f64_3298 {
    #[inline]
    pub unsafe fn CallSandboxed(
        this: *mut Self,
        args: f64,
        args_2: f64,
        args_3: f64,
        args_4: f64,
        args_5: f64,
        args_6: f64,
        args_7: f64,
        args_8: f64,
        args_9: f64,
        args_10: isize,
    ) -> f64 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10)
    }
}

impl GeneratedCode_f64_f64_f64 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: f64, args_2: f64) -> f64 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2)
    }
}

impl GeneratedCode_f64_f64 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: f64) -> f64 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args)
    }
}

impl GeneratedCode_f64_isize_isize_8731 {
    #[inline]
    pub unsafe fn CallSandboxed(
        this: *mut Self,
        args: isize,
        args_2: isize,
        args_3: isize,
        args_4: isize,
        args_5: isize,
        args_6: isize,
        args_7: isize,
        args_8: isize,
        args_9: isize,
        args_10: f64,
    ) -> f64 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10)
    }
}

impl GeneratedCode_f64 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self) -> f64 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this)
    }
}

impl GeneratedCode_i32_ptr {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self) -> *mut i32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this)
    }
}

impl GeneratedCode_i32_i32_i32_i32 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: i32, args_2: i32, args_3: i32) -> i32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3)
    }
}

impl GeneratedCode_i32_i32_i32_u32 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: i32, args_2: i32, args_3: u32) -> i32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3)
    }
}

impl GeneratedCode_i32_i32_i32 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: i32, args_2: i32) -> i32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2)
    }
}

impl GeneratedCode_i32_i32_u32_i32 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: i32, args_2: u32, args_3: i32) -> i32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3)
    }
}

impl GeneratedCode_i32_i32_u32_u32 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: i32, args_2: u32, args_3: u32) -> i32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3)
    }
}

impl GeneratedCode_i32_i32 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: i32) -> i32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args)
    }
}

impl GeneratedCode_i32_isize {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: isize) -> i32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args)
    }
}

impl GeneratedCode_i32_u32_i32_u32 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: u32, args_2: i32, args_3: u32) -> i32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3)
    }
}

impl GeneratedCode_i32_u32_u32_u32 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: u32, args_2: u32, args_3: u32) -> i32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3)
    }
}

impl GeneratedCode_i32_u32_u32 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: u32, args_2: u32) -> i32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2)
    }
}

impl GeneratedCode_i32_u32 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: u32) -> i32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args)
    }
}

impl GeneratedCode_i32_usize {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: usize) -> i32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args)
    }
}

impl GeneratedCode_i32_void_ptr_void_ptr_i32 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void, args_3: i32) -> i32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3)
    }
}

impl GeneratedCode_i32_void_ptr_d663 {
    #[inline]
    pub unsafe fn CallSandboxed(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
        args_5: *mut rt::c_void,
    ) -> i32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3, args_4, args_5)
    }
}

impl GeneratedCode_i32_void_ptr_3196 {
    #[inline]
    pub unsafe fn CallSandboxed(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
    ) -> i32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3, args_4)
    }
}

impl GeneratedCode_i32_void_ptr_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn CallSandboxed(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
    ) -> i32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3)
    }
}

impl GeneratedCode_i32_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void) -> i32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2)
    }
}

impl GeneratedCode_i32_void_ptr {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: *mut rt::c_void) -> i32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args)
    }
}

impl GeneratedCode_i32 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self) -> i32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this)
    }
}

impl GeneratedCode_isize_f64_f64_83b9 {
    #[inline]
    pub unsafe fn CallSandboxed(
        this: *mut Self,
        args: f64,
        args_2: f64,
        args_3: f64,
        args_4: f64,
        args_5: f64,
        args_6: f64,
        args_7: f64,
        args_8: f64,
        args_9: f64,
        args_10: f64,
        args_11: f64,
        args_12: f64,
        args_13: f64,
        args_14: f64,
        args_15: f64,
        args_16: f64,
        args_17: f64,
        args_18: f64,
        args_19: f64,
        args_20: f64,
    ) -> isize {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
            args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        )
    }
}

impl GeneratedCode_isize_f64_f64_eb14 {
    #[inline]
    pub unsafe fn CallSandboxed(
        this: *mut Self,
        args: f64,
        args_2: f64,
        args_3: f64,
        args_4: f64,
        args_5: f64,
        args_6: f64,
        args_7: f64,
        args_8: f64,
        args_9: f64,
        args_10: f64,
        args_11: isize,
        args_12: isize,
        args_13: isize,
        args_14: isize,
        args_15: isize,
        args_16: isize,
        args_17: isize,
        args_18: isize,
        args_19: isize,
        args_20: isize,
    ) -> isize {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
            args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        )
    }
}

impl GeneratedCode_isize_f64_f64_0eb3 {
    #[inline]
    pub unsafe fn CallSandboxed(
        this: *mut Self,
        args: f64,
        args_2: f64,
        args_3: f64,
        args_4: f64,
        args_5: f64,
        args_6: f64,
        args_7: f64,
        args_8: f64,
        args_9: f64,
        args_10: f64,
    ) -> isize {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10)
    }
}

impl GeneratedCode_isize_f64_isize_e13c {
    #[inline]
    pub unsafe fn CallSandboxed(
        this: *mut Self,
        args: f64,
        args_2: isize,
        args_3: f64,
        args_4: isize,
        args_5: f64,
        args_6: isize,
        args_7: f64,
        args_8: isize,
        args_9: f64,
        args_10: isize,
        args_11: f64,
        args_12: isize,
        args_13: f64,
        args_14: isize,
        args_15: f64,
        args_16: isize,
        args_17: f64,
        args_18: isize,
        args_19: f64,
        args_20: isize,
    ) -> isize {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
            args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        )
    }
}

impl GeneratedCode_isize_isize_f64_a5f0 {
    #[inline]
    pub unsafe fn CallSandboxed(
        this: *mut Self,
        args: isize,
        args_2: f64,
        args_3: isize,
        args_4: f64,
        args_5: isize,
        args_6: f64,
        args_7: isize,
        args_8: f64,
        args_9: isize,
        args_10: f64,
        args_11: isize,
        args_12: f64,
        args_13: isize,
        args_14: f64,
        args_15: isize,
        args_16: f64,
        args_17: isize,
        args_18: f64,
        args_19: isize,
        args_20: f64,
    ) -> isize {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
            args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        )
    }
}

impl GeneratedCode_isize_isize_f64_c577 {
    #[inline]
    pub unsafe fn CallSandboxed(
        this: *mut Self,
        args: isize,
        args_2: f64,
        args_3: isize,
        args_4: f64,
        args_5: isize,
        args_6: f64,
        args_7: isize,
        args_8: f64,
        args_9: isize,
        args_10: f64,
        args_11: isize,
    ) -> isize {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11)
    }
}

impl GeneratedCode_isize_isize_f64_isize {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: isize, args_2: f64, args_3: isize) -> isize {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3)
    }
}

impl GeneratedCode_isize_isize_a07f {
    #[inline]
    pub unsafe fn CallSandboxed(
        this: *mut Self,
        args: isize,
        args_2: isize,
        args_3: isize,
        args_4: isize,
        args_5: isize,
        args_6: isize,
        args_7: isize,
        args_8: isize,
        args_9: isize,
        args_10: isize,
        args_11: f64,
        args_12: f64,
        args_13: f64,
        args_14: f64,
        args_15: f64,
        args_16: f64,
        args_17: f64,
        args_18: f64,
        args_19: f64,
        args_20: f64,
    ) -> isize {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
            args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        )
    }
}

impl GeneratedCode_isize_isize_c73c {
    #[inline]
    pub unsafe fn CallSandboxed(
        this: *mut Self,
        args: isize,
        args_2: isize,
        args_3: isize,
        args_4: isize,
        args_5: isize,
        args_6: isize,
        args_7: isize,
        args_8: isize,
        args_9: isize,
        args_10: isize,
        args_11: isize,
        args_12: isize,
        args_13: isize,
        args_14: isize,
        args_15: isize,
        args_16: isize,
        args_17: isize,
        args_18: isize,
        args_19: isize,
        args_20: isize,
    ) -> isize {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(
            this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10, args_11, args_12,
            args_13, args_14, args_15, args_16, args_17, args_18, args_19, args_20,
        )
    }
}

impl GeneratedCode_isize_isize_bd22 {
    #[inline]
    pub unsafe fn CallSandboxed(
        this: *mut Self,
        args: isize,
        args_2: isize,
        args_3: isize,
        args_4: isize,
        args_5: isize,
        args_6: isize,
        args_7: isize,
        args_8: isize,
        args_9: isize,
        args_10: isize,
    ) -> isize {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3, args_4, args_5, args_6, args_7, args_8, args_9, args_10)
    }
}

impl GeneratedCode_isize_isize_isize {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: isize, args_2: isize) -> isize {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2)
    }
}

impl GeneratedCode_isize_isize {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: isize) -> isize {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args)
    }
}

impl GeneratedCode_isize {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self) -> isize {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this)
    }
}

impl GeneratedCode_i16 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self) -> i16 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this)
    }
}

impl GeneratedCode_i8 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self) -> i8 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this)
    }
}

impl GeneratedCode_u8 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self) -> u8 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this)
    }
}

impl GeneratedCode_u32_f64_f64_f64_f64 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: f64, args_2: f64, args_3: f64, args_4: f64) -> u32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3, args_4)
    }
}

impl GeneratedCode_u32_f32_f32_f32_f32 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: f32, args_2: f32, args_3: f32, args_4: f32) -> u32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3, args_4)
    }
}

impl GeneratedCode_u32_u32_u32_f32_f64 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: u32, args_2: u32, args_3: f32, args_4: f64) -> u32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3, args_4)
    }
}

impl GeneratedCode_u32_u32_u32_u32_u32 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: u32, args_2: u32, args_3: u32, args_4: u32) -> u32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3, args_4)
    }
}

impl GeneratedCode_u32_u32_u32_u32 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: u32, args_2: u32, args_3: u32) -> u32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3)
    }
}

impl GeneratedCode_u32_u32 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: u32) -> u32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args)
    }
}

impl GeneratedCode_u32_usize_usize_usize_usize {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: usize, args_2: usize, args_3: usize, args_4: usize) -> u32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3, args_4)
    }
}

impl GeneratedCode_u32 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self) -> u32 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this)
    }
}

impl GeneratedCode_usize_i32 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: i32) -> usize {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args)
    }
}

impl GeneratedCode_usize_usize {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: usize) -> usize {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args)
    }
}

impl GeneratedCode_usize {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self) -> usize {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this)
    }
}

impl GeneratedCode_u16 {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self) -> u16 {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this)
    }
}

impl GeneratedCode_void_ptr {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self) -> *mut rt::c_void {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this)
    }
}

impl GeneratedCode_void_void_ptr_8696 {
    #[inline]
    pub unsafe fn CallSandboxed(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
        args_4: *mut rt::c_void,
    ) {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3, args_4);
    }
}

impl GeneratedCode_void_void_ptr_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn CallSandboxed(
        this: *mut Self,
        args: *mut rt::c_void,
        args_2: *mut rt::c_void,
        args_3: *mut rt::c_void,
    ) {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2, args_3);
    }
}

impl GeneratedCode_void_void_ptr_void_ptr {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: *mut rt::c_void, args_2: *mut rt::c_void) {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args, args_2);
    }
}

impl GeneratedCode_void_void_ptr {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self, args: *mut rt::c_void) {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this, args);
    }
}

impl GeneratedCode_void {
    #[inline]
    pub unsafe fn CallSandboxed(this: *mut Self) {
        let sandboxed = EnterSandboxScope::new();
        Self::Call(this);
    }
}
