//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/temp_value.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_allocator_string};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __temp_value<_Tp> {
    pub __v: _Tp,
    pub __a: *mut allocator<_Tp>,
}

impl rt::Destroy for __temp_value<basic_string<i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __temp_value<basic_string<i8>>) {
        __temp_value::<basic_string<i8>>::__Cr_dtor_bfd35(this)
    }
}

pub type __temp_value_string_view_45dd = __temp_value<basic_string_view<i8, char_traits_i8>>;

impl<_Tp: Copy> __temp_value<_Tp> {
    #[inline]
    pub unsafe fn __addr(this: *mut Self) -> *mut _Tp { &raw mut (*this).__v }

    #[inline]
    pub unsafe fn get(this: *mut Self) -> *mut _Tp { Self::__addr(this) }

    #[inline]
    pub unsafe fn __Cr_ctor_T_T_47_f69df(this: *mut Self, __alloc: *mut allocator<_Tp>, __args: _Tp) {
        (*this).__a = __alloc;
        allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_17111::<allocator<_Tp>, _Tp>(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_T_47_17cd1(this: *mut Self, __alloc: *mut allocator<_Tp>, __args: _Tp) {
        (*this).__a = __alloc;
        allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_39e6f::<_Tp>(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_T_T_47_c7ae1(this: *mut Self, __alloc: *mut allocator<_Tp>, __args: *mut _Tp) {
        (*this).__a = __alloc;
        allocator_traits::<allocator<_Tp>>::__Cr_construct_T_T_T_361_5c3b5::<allocator<_Tp>, _Tp>(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }
}

impl __temp_value<u16> {
    #[inline]
    pub unsafe fn ctor_allocator_u16_ref(this: *mut Self, __alloc: *mut allocator<u16>, __args: i8) {
        (*this).__a = __alloc;
        allocator_traits::<allocator<u16>>::construct_allocator_u16_ref_u16_ptr_i8_ref_361(
            *(*this).__a,
            Self::__addr(this),
            __args,
        );
    }
}

impl __temp_value<u8> {
    #[inline]
    pub unsafe fn ctor_allocator_u8_ref(this: *mut Self, __alloc: *mut allocator<u8>, __args: i8) {
        (*this).__a = __alloc;
        allocator_traits::<allocator<u8>>::construct_allocator_u8_ref(*(*this).__a, Self::__addr(this), __args);
    }
}

impl __temp_value<basic_string<i8>> {
    #[inline]
    pub unsafe fn __Cr_dtor_bfd35(this: *mut Self) {
        allocator_traits_allocator_string::destroy_string_ptr(*(*this).__a, Self::__addr(this));
    }
}
