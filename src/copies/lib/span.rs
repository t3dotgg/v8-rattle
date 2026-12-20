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

use std::marker::PhantomData;
use crate::include::v8_context::Context;
use crate::include::v8_local_handle::{Local, LocalVector};
use crate::include::v8_value::Value;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::ranges::{DATA, SIZE};
use crate::lib::span::span;
use crate::lib::vector::vector;
use crate::src::base::unique_array::UniqueArray;
use crate::src::objects::js_duration_format::FieldStyle;

impl span<i8> {
    #[inline]
    pub unsafe fn from_array_mut_i8(__arr: *mut array<i8, 256>) -> Self {
        Self { __data: array::<i8, 256>::data_mut_i8(__arr), __size: 256, _of: PhantomData }
    }
}

impl span<u8, *const u8> {
    #[inline]
    pub unsafe fn from_value_u8_vector(__r: *const vector<u8, allocator<u8>>) -> Self {
        Self {
            __data: DATA.call::<_, *const u8, vector<u8, allocator<u8>>>(__r),
            __size: SIZE.call_value_u8(__r),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn from_value_u8_unique_array(__r: *mut UniqueArray<u8, *const u8>) -> Self {
        Self { __data: DATA.call_ref(__r), __size: SIZE.call_value_ref(__r), _of: PhantomData }
    }
}

impl span<Local<Context>, *const Local<Context>> {
    #[inline]
    pub unsafe fn from_value_context(__r: *mut LocalVector<Context>) -> Self {
        Self {
            __data: DATA.call::<_, *mut Local<Context>, LocalVector<Context>>(__r),
            __size: SIZE.call_value_ref(__r),
            _of: PhantomData,
        }
    }
}

impl span<Local<Value>, *const Local<Value>> {
    #[inline]
    pub unsafe fn from_value_value(__r: *mut LocalVector<Value>) -> Self {
        Self {
            __data: DATA.call::<_, *mut Local<Value>, LocalVector<Value>>(__r),
            __size: SIZE.call_value_ref(__r),
            _of: PhantomData,
        }
    }
}

impl span<FieldStyle, *const FieldStyle> {
    #[inline]
    pub unsafe fn from_value_field_style(__r: initializer_list<FieldStyle>) -> Self {
        Self { __data: DATA.call_2(__r), __size: SIZE.call_value(__r), _of: PhantomData }
    }
}
