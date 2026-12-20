// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ranges/size.h

use crate::include::v8_local_handle::LocalVector;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_JsType};
use crate::lib::initializer_list::initializer_list;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::handles::handles::{DirectHandleSmallVector, DirectHandleVector};
use crate::src::objects::map::Map;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __fn {
    pub _empty: u8,
}

impl __fn {
    /// `[range.prim.size]`: `auto(t.size())` is a valid expression.
    #[inline]
    pub unsafe fn call_initializer_list_FieldStyle_ref(self, __t: initializer_list<i32>) -> usize { __t.size() }

    #[inline]
    pub unsafe fn call_vector_u8_ref(self, __t: *const vector_JsType) -> usize { vector_JsType::size(__t) }

    #[inline]
    pub unsafe fn __size_call_T_const_83_e57df<T: Copy>(self, __t: base_Vector_02473<T>) -> usize { __t.size() }

    #[inline]
    pub unsafe fn __size_call_T_const_83_a25c1<T: Copy>(self, __t: base_Vector_d161b<T>) -> usize { __t.size() }

    #[inline]
    pub unsafe fn __size_call_T_const_83_1567f<T: Copy>(self, __t: *mut __Cr_vector_a38e9<T, allocator<T>>) -> usize {
        __Cr_vector_a38e9::<T, allocator<T>>::size(__t)
    }

    #[inline]
    pub unsafe fn __size_call_T_const_83_43025<T: Copy>(self, __t: *mut LocalVector<T>) -> usize {
        LocalVector::<T>::size(__t)
    }

    #[inline]
    pub unsafe fn call_UniqueArray_const_u8_ref(self, __t: *mut UniqueArray<u8, *const u8>) -> usize {
        UniqueArray::<u8, *const u8>::size(__t)
    }

    #[inline]
    pub unsafe fn call_MapHandles_ref(self, __t: *mut DirectHandleSmallVector<Map, 4>) -> usize {
        DirectHandleSmallVector::<Map, 4>::size(__t)
    }

    #[inline]
    pub unsafe fn call_DirectHandleVector_Map_ref(self, __t: *mut DirectHandleVector<Map>) -> usize {
        DirectHandleVector::<Map>::size(__t)
    }
}

pub const size: __fn = __fn { _empty: 0 };
