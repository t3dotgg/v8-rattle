// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/back_insert_iterator.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__split_buffer::__Cr___split_buffer_03b59;
use crate::lib::__vector::vector::__Cr_vector_a38e9;
use crate::lib::string::basic_string;
#[cfg(feature = "v8")]
use crate::src::base::small_vector::base_SmallVector_fb147;
#[cfg(feature = "v8")]
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct back_insert_iterator<_Container> {
    pub container: *mut _Container,
}

#[cfg(feature = "v8")]
pub type back_insert_iterator_bf2d =
    back_insert_iterator<base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>;

impl<_Container: Copy> back_insert_iterator<_Container> {
    #[inline]
    pub unsafe fn new(__x: *mut _Container) -> Self { Self { container: __x } }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self { *this }
}

impl back_insert_iterator<basic_string<i8>> {
    #[inline]
    pub unsafe fn __Cr_op_assign_i8_ref_99c2d(this: *mut Self, __value: i8) -> *mut Self {
        <basic_string<i8>>::push_back((*this).container, __value);
        this
    }
}

impl<T: Copy> back_insert_iterator<__Cr_vector_a38e9<T, allocator<T>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn __Cr_op_assign_T_6d237(this: *mut Self, __value: T) -> *mut Self
    where
        __Cr___split_buffer_03b59<T>: rt::Destroy,
    {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_push_back_T_6a5d9((*this).container, __value);
        this
    }

    #[cfg(feature = "v8")]
    #[inline]
    pub unsafe fn __Cr_op_assign_T_6d661(this: *mut Self, __value: T) -> *mut Self
    where
        __Cr___split_buffer_03b59<T>: rt::Destroy,
    {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_push_back_T_7444b((*this).container, __value);
        this
    }
}

#[inline]
pub unsafe fn back_inserter<_Container: Copy>(__x: *mut _Container) -> back_insert_iterator<_Container> {
    back_insert_iterator::<_Container>::new(__x)
}
