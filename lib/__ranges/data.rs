// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__ranges/data.h

use crate::include::v8_local_handle::{Local, LocalVector};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__vector::vector::{__Cr_vector_a38e9, vector_JsType};
use crate::lib::initializer_list::initializer_list;
use crate::src::base::unique_array::UniqueArray;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::handles::handles::{DirectHandle, DirectHandleSmallVector, DirectHandleVector};
use crate::src::objects::js_duration_format::JSDurationFormat_FieldStyle;
use crate::src::objects::map::Map;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __fn {
    pub _empty: u8,
}

impl __fn {
    #[inline]
    pub unsafe fn call_initializer_list_FieldStyle_ref(
        self,
        __t: initializer_list<i32>,
    ) -> *const JSDurationFormat_FieldStyle {
        __t.data()
    }

    #[inline]
    pub unsafe fn call_vector_u8_ref(self, __t: *const vector_JsType) -> *const u8 { vector_JsType::data_const(__t) }

    #[inline]
    pub unsafe fn __data_call_T_const_54_80faf<T: Copy>(self, __t: base_Vector_02473<T>) -> *mut T { __t.data() }

    #[inline]
    pub unsafe fn __data_call_T_const_54_67c95<T: Copy>(self, __t: base_Vector_d161b<T>) -> *const T { __t.data() }

    #[inline]
    pub unsafe fn __data_call_T_const_54_2b195<T: Copy>(self, __t: *mut __Cr_vector_a38e9<T, allocator<T>>) -> *mut T {
        __Cr_vector_a38e9::<T, allocator<T>>::data(__t)
    }

    #[inline]
    pub unsafe fn __data_call_T_const_54_618d7<T: Copy>(self, __t: *mut LocalVector<T>) -> *mut Local<T> {
        LocalVector::<T>::data(__t)
    }

    #[inline]
    pub unsafe fn call_UniqueArray_const_u8_ref(self, __t: *mut UniqueArray<u8, *const u8>) -> *const u8 {
        UniqueArray::<u8, *const u8>::data(__t)
    }

    #[inline]
    pub unsafe fn call_MapHandles_ref(self, __t: *mut DirectHandleSmallVector<Map, 4>) -> *mut DirectHandle<Map> {
        DirectHandleSmallVector::<Map, 4>::data(__t)
    }

    #[inline]
    pub unsafe fn call_DirectHandleVector_Map_ref(self, __t: *mut DirectHandleVector<Map>) -> *mut DirectHandle<Map> {
        DirectHandleVector::<Map>::data(__t)
    }
}

pub const data: __fn = __fn { _empty: 0 };
