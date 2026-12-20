// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===---------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/span

use crate::lib::__ranges::data::data;
use crate::lib::__ranges::size::size;
use crate::lib::__vector::vector::vector_JsType;
use crate::lib::initializer_list::initializer_list;
use crate::lib::span::__Cr_span_af3c9;
use crate::src::base::unique_array::UniqueArray;
use crate::src::handles::handles::{DirectHandle, DirectHandleSmallVector, DirectHandleVector};
use crate::src::objects::map::Map;

impl __Cr_span_af3c9<u8, *const u8> {
    #[inline]
    pub unsafe fn new_vector_u8_ref(__r: *const vector_JsType) -> Self {
        Self {
            __data_: data.call_vector_u8_ref(__r),
            __size_: size.call_vector_u8_ref(__r),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_UniqueArray_const_u8_ref(__r: *mut UniqueArray<u8, *const u8>) -> Self {
        Self {
            __data_: data.call_UniqueArray_const_u8_ref(__r),
            __size_: size.call_UniqueArray_const_u8_ref(__r),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn __Cr_size_bytes_const_2662f(self) -> usize { self.__size_ * size_of::<u8>() }
}

impl __Cr_span_af3c9<i32, *const i32> {
    #[inline]
    pub unsafe fn new_initializer_list_FieldStyle_ref(__r: initializer_list<i32>) -> Self {
        Self {
            __data_: data.call_initializer_list_FieldStyle_ref(__r),
            __size_: size.call_initializer_list_FieldStyle_ref(__r),
            _of: std::marker::PhantomData,
        }
    }
}

impl __Cr_span_af3c9<DirectHandle<Map>> {
    #[inline]
    pub unsafe fn new_MapHandles_ref(__r: *mut DirectHandleSmallVector<Map, 4>) -> Self {
        Self {
            __data_: data.call_MapHandles_ref(__r),
            __size_: size.call_MapHandles_ref(__r),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_DirectHandleVector_Map_ref(__r: *mut DirectHandleVector<Map>) -> Self {
        Self {
            __data_: data.call_DirectHandleVector_Map_ref(__r),
            __size_: size.call_DirectHandleVector_Map_ref(__r),
            _of: std::marker::PhantomData,
        }
    }
}
