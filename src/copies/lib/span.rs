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

use crate::include::v8_context::Context;
use crate::include::v8_local_handle::{Local, LocalVector};
use crate::include::v8_value::Value;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::ranges::{DATA, SIZE};
use crate::lib::span::span;
use crate::lib::vector::vector;
use crate::src::base::unique_array::UniqueArray;
use crate::src::handles::handles::{DirectHandle, DirectHandleVector, MapHandles};
use crate::src::objects::js_duration_format::FieldStyle;
use crate::src::objects::map::Map;
use rt::{Place as _, Ptr, Text as _};

impl span<u8> {
    #[inline]
    pub unsafe fn from_value_u8_vector(__r: Ptr<vector<u8, allocator<u8>>>) -> Self {
        Self { __data: DATA.call_u8_vector(__r), __size: SIZE.call_value(__r) }
    }

    #[inline]
    pub unsafe fn from_value_u8_unique_array(__r: Ptr<UniqueArray<u8>>) -> Self {
        Self { __data: DATA.call_u8_unique_array(__r), __size: SIZE.call_value_u8_unique_array(__r) }
    }
}

impl span<Local<Context>> {
    #[inline]
    pub unsafe fn from_value_context(__r: Ptr<LocalVector<Context>>) -> Self {
        Self { __data: DATA.call_local_vector(__r), __size: SIZE.call_value_local_vector_ref(__r) }
    }
}

impl span<Local<Value>> {
    #[inline]
    pub unsafe fn from_value_value(__r: Ptr<LocalVector<Value>>) -> Self {
        Self { __data: DATA.call_local_vector(__r), __size: SIZE.call_value_local_vector_ref(__r) }
    }
}

impl span<FieldStyle> {
    #[inline]
    pub unsafe fn from_value_field_style(__r: initializer_list<FieldStyle>) -> Self {
        Self { __data: DATA.call_field_style(__r), __size: SIZE.call_value_field_style(__r) }
    }
}

impl span<DirectHandle<Map>> {
    #[inline]
    pub unsafe fn from_value_map_handles(__r: Ptr<MapHandles>) -> Self {
        Self { __data: DATA.call_map_handles(__r), __size: SIZE.call_value_map_handles(__r) }
    }

    #[inline]
    pub unsafe fn from_value_map(__r: Ptr<DirectHandleVector<Map>>) -> Self {
        Self { __data: DATA.call_map(__r), __size: SIZE.call_value_map(__r) }
    }
}
