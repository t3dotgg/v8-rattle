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

use crate::lib::__iterator::back_insert_iterator::{back_insert_iterator, back_insert_iterator_bf2d};
use crate::lib::__vector::vector::__Cr_vector_NormalPage_ptr_f8e8a;
use crate::src::base::small_vector::base_SmallVector_fb147;
use crate::src::compiler::backend::instruction_scheduler::InstructionScheduler_ScheduleGraphNode;
use crate::src::heap::normal_page::NormalPage;
use crate::src::zone::zone_containers::ZoneVector;

impl back_insert_iterator_bf2d {
    #[inline]
    pub unsafe fn op_assign_ScheduleGraphNode_ptr_ref(
        this: *mut Self,
        __value: *mut InstructionScheduler_ScheduleGraphNode,
    ) -> *mut Self {
        <base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>::base_push_back_T_935c9(
            (*this).container,
            __value,
        );
        this
    }
}

impl back_insert_iterator<__Cr_vector_NormalPage_ptr_f8e8a> {
    #[inline]
    pub unsafe fn op_assign_NormalPage_ptr_ref(this: *mut Self, __value: *mut NormalPage) -> *mut Self {
        __Cr_vector_NormalPage_ptr_f8e8a::__Cr_push_back_T_780bf((*this).container, __value);
        this
    }
}

impl back_insert_iterator<ZoneVector<i32>> {
    #[inline]
    pub unsafe fn op_assign_i32_ref(this: *mut Self, __value: *mut i32) -> *mut Self {
        ZoneVector::<i32>::internal_push_back_T_ed28d((*this).container, __value);
        this
    }
}
