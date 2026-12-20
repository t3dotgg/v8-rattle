//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/temp_value.h

use crate::src::copies::lib::__memory::allocator::{
    __Cr_allocator_u16_bd7c8, allocator_93ac, allocator_CachedDebuggingCode, allocator_i32, allocator_u8,
    allocator_unique_ptr_Inspectable,
};
use crate::src::copies::lib::__memory::allocator_traits::{
    __Cr_allocator_traits_allocator_u16_64007, allocator_traits_9706, allocator_traits_allocator_CachedDebuggingCode,
    allocator_traits_allocator_i32, allocator_traits_allocator_u8, allocator_traits_allocator_unique_ptr_Inspectable,
};
use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_Inspectable;
use crate::src::copies::lib::__utility::pair::pair_span_const_u8_f2cd;
use crate::src::wasm::wasm_debug::DebugInfoImpl_CachedDebuggingCode;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_u16_allocator_u16 {
    pub __v: u16,
    pub __a: *mut __Cr_allocator_u16_bd7c8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_i32_allocator_i32 {
    pub __v: i32,
    pub __a: *mut allocator_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_de7a {
    pub __v: pair_span_const_u8_f2cd,
    pub __a: *mut allocator_93ac,
}

impl rt::Destroy for __temp_value_de7a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value_de7a) { __temp_value_de7a::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_c692 {
    pub __v: unique_ptr_Inspectable,
    pub __a: *mut allocator_unique_ptr_Inspectable,
}

impl rt::Destroy for __temp_value_c692 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value_c692) { __temp_value_c692::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_u8_allocator_u8 {
    pub __v: u8,
    pub __a: *mut allocator_u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value_097d {
    pub __v: DebugInfoImpl_CachedDebuggingCode,
    pub __a: *mut allocator_CachedDebuggingCode,
}

impl rt::Destroy for __temp_value_097d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value_097d) { __temp_value_097d::dtor(this) }
}

impl __temp_value_u16_allocator_u16 {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut u16 { &raw mut (*this).__v }
}

impl __temp_value_i32_allocator_i32 {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut i32 { &raw mut (*this).__v }
}

impl __temp_value_de7a {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut pair_span_const_u8_f2cd { &raw mut (*this).__v }
}

impl __temp_value_c692 {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut unique_ptr_Inspectable { &raw mut (*this).__v }
}

impl __temp_value_u8_allocator_u8 {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut u8 { &raw mut (*this).__v }
}

impl __temp_value_097d {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut DebugInfoImpl_CachedDebuggingCode { &raw mut (*this).__v }
}

impl __temp_value_u16_allocator_u16 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut u16 { Self::__addr(this) }
}

impl __temp_value_i32_allocator_i32 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut i32 { Self::__addr(this) }
}

impl __temp_value_de7a {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut pair_span_const_u8_f2cd { Self::__addr(this) }
}

impl __temp_value_c692 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut unique_ptr_Inspectable { Self::__addr(this) }
}

impl __temp_value_u8_allocator_u8 {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut u8 { Self::__addr(this) }
}

impl __temp_value_097d {
    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut DebugInfoImpl_CachedDebuggingCode { Self::__addr(this) }
}

impl __temp_value_u16_allocator_u16 {
    #[inline]
    pub unsafe fn __Cr_ctor_i8_ref_allocator_u16_ref_i8_ref_47_37613(
        this: *mut Self,
        __alloc: *mut __Cr_allocator_u16_bd7c8,
        __args: i8,
    ) {
        (*this).__a = __alloc;
        __Cr_allocator_traits_allocator_u16_64007::__Cr_construct_u16_i8_ref_0_allocator_u16_ref_u16_ptr_i8_ref_361_105e1(*(*this).__a, Self::__addr(this), __args);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_ref_allocator_u16_ref_i8_ref_47_e2afa(
        this: *mut Self,
        __alloc: *mut __Cr_allocator_u16_bd7c8,
        __args: i8,
    ) {
        (*this).__a = __alloc;
        __Cr_allocator_traits_allocator_u16_64007::__Cr_construct_u16_i8_ref_0_allocator_u16_ref_u16_ptr_i8_ref_361_092c4(*(*this).__a, Self::__addr(this), __args);
    }

    #[inline]
    pub unsafe fn ctor_u16_ref(this: *mut Self, __alloc: *mut __Cr_allocator_u16_bd7c8, __args: u16) {
        (*this).__a = __alloc;
        __Cr_allocator_traits_allocator_u16_64007::__Cr_construct_u16_u16_ref_0_allocator_u16_ref_u16_ptr_u16_ref_361_14f4b(*(*this).__a, Self::__addr(this), __args);
    }
}

impl __temp_value_i32_allocator_i32 {
    #[inline]
    pub unsafe fn ctor_i32_ref(this: *mut Self, __alloc: *mut allocator_i32, __args: i32) {
        (*this).__a = __alloc;
        allocator_traits_allocator_i32::__Cr_construct_i32_i32_ref_0_allocator_i32_ref_i32_ptr_i32_ref_361_8e4a2(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }
}

impl __temp_value_de7a {
    #[inline]
    pub unsafe fn ctor_0724(this: *mut Self, __alloc: *mut allocator_93ac, __args: *mut pair_span_const_u8_f2cd) {
        (*this).__a = __alloc;
        allocator_traits_9706::construct_049e(*(*this).__a, Self::__addr(this), __args);
    }
}

impl __temp_value_c692 {
    #[inline]
    pub unsafe fn ctor_unique_ptr_Inspectable(
        this: *mut Self,
        __alloc: *mut allocator_unique_ptr_Inspectable,
        __args: *mut unique_ptr_Inspectable,
    ) {
        (*this).__a = __alloc;
        allocator_traits_allocator_unique_ptr_Inspectable::construct_71f6(*(*this).__a, Self::__addr(this), __args);
    }
}

impl __temp_value_u8_allocator_u8 {
    #[inline]
    pub unsafe fn __Cr_ctor_i8_ref_allocator_u8_ref_i8_ref_47_bb193(
        this: *mut Self,
        __alloc: *mut allocator_u8,
        __args: i8,
    ) {
        (*this).__a = __alloc;
        allocator_traits_allocator_u8::__Cr_construct_u8_i8_ref_0_allocator_u8_ref_u8_ptr_i8_ref_361_171df(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_i8_ref_allocator_u8_ref_i8_ref_47_e7422(
        this: *mut Self,
        __alloc: *mut allocator_u8,
        __args: i8,
    ) {
        (*this).__a = __alloc;
        allocator_traits_allocator_u8::__Cr_construct_u8_i8_ref_0_allocator_u8_ref_u8_ptr_i8_ref_361_d7af2(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn ctor_u16_ref(this: *mut Self, __alloc: *mut allocator_u8, __args: u16) {
        (*this).__a = __alloc;
        allocator_traits_allocator_u8::construct_u8_u16_ref_0(*(*this).__a, Self::__addr(this), __args);
    }
}

impl __temp_value_097d {
    #[inline]
    pub unsafe fn ctor_CachedDebuggingCode(
        this: *mut Self,
        __alloc: *mut allocator_CachedDebuggingCode,
        __args: *mut DebugInfoImpl_CachedDebuggingCode,
    ) {
        (*this).__a = __alloc;
        allocator_traits_allocator_CachedDebuggingCode::construct_3108(*(*this).__a, Self::__addr(this), __args);
    }
}

impl __temp_value_de7a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { allocator_traits_9706::destroy_1010(*(*this).__a, Self::__addr(this)); }
}

impl __temp_value_c692 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        allocator_traits_allocator_unique_ptr_Inspectable::destroy_unique_ptr_Inspectable_0(
            *(*this).__a,
            Self::__addr(this),
        );
    }
}

impl __temp_value_097d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        allocator_traits_allocator_CachedDebuggingCode::destroy_CachedDebuggingCode_0(*(*this).__a, Self::__addr(this));
    }
}
