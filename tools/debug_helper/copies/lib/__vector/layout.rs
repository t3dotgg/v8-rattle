//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/layout.h

use crate::lib::__split_buffer::{__Cr___split_buffer_03b59, __split_buffer_size_layout_95c8};
use crate::lib::__vector::layout::__vector_layout_TypedObject_9409;
use crate::tools::debug_helper::get_object_properties::TypedObject;

impl __vector_layout_TypedObject_9409 {
    #[inline]
    pub unsafe fn __relocate___split_buffer_TypedObject_11b7_ref(
        this: *mut Self,
        __buffer: *mut __Cr___split_buffer_03b59<TypedObject>,
    ) {
        __split_buffer_size_layout_95c8::__relocate_TypedObject_ptr_ref(
            __buffer as *mut __split_buffer_size_layout_95c8,
            &raw mut (*this).__begin_,
            &raw mut (*this).__size_,
            &raw mut (*this).__capacity_,
        );
    }
}
