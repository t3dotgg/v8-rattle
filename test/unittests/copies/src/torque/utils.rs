// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/utils.h

use crate::lib::__vector::comparison::op_eq;
use crate::lib::__vector::vector::vector_i32;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::basic_string;
use crate::src::torque::utils::{
    BottomOffset, MessageBuilder, Stack, StackRange, ToString_i8_array_ref_40, TorqueMessage_Kind, torque_message_kind,
};

pub unsafe fn Message_i8_array_ref(ret: *mut MessageBuilder, kind: TorqueMessage_Kind, args: *const [i8; 13]) {
    {
        rt::temp!(t_1, basic_string<i8>);
        ToString_i8_array_ref_40::<13>(t_1.p(), args);
        MessageBuilder::ctor(ret, t_1.live(), kind);
    }
}

pub unsafe fn Lint_i8_array_ref(ret: *mut MessageBuilder, args: *const [i8; 13]) {
    Message_i8_array_ref(ret, torque_message_kind::kLint, args);
}

impl rt::Destroy for Stack<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Stack<i32>) { Stack::<i32>::torque_dtor_254cb(this) }
}

impl Stack<i32> {
    #[inline]
    pub unsafe fn torque_dtor_254cb(this: *mut Self) { vector_i32::__Cr_dtor_6810b(&raw mut (*this).elements_); }

    #[inline]
    pub unsafe fn new_initializer_list_i32(initializer: initializer_list<i32>) -> Self {
        rt::temp!(t_1, vector_i32);
        vector_i32::__Cr_ctor_T_494ed(t_1.p(), initializer);
        Self::new_vector_i32(t_1.live())
    }

    #[inline]
    pub unsafe fn new_vector_i32(v: *mut vector_i32) -> Self { Self { elements_: vector_i32::__Cr_new_T_8c437(v) } }

    /// Delete the slots in {range}, moving higher slots to fill the gap.
    #[inline]
    pub unsafe fn torque_DeleteRange_StackRange_9f988(this: *mut Self, range: StackRange) {
        if range.Size() == 0 {
            return;
        }
        let mut i = range.end();
        while i.op_lt(Self::AboveTop(this)) {
            *vector_i32::op_index(&raw mut (*this).elements_, i.offset.wrapping_sub(range.Size())) =
                *vector_i32::op_index(&raw mut (*this).elements_, i.offset);
            BottomOffset::op_inc(&raw mut i);
        }
        vector_i32::__Cr_resize_usize_f75e0(
            &raw mut (*this).elements_,
            vector_i32::size(&raw const (*this).elements_).wrapping_sub(range.Size()),
        );
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        op_eq::<i32>(&raw const (*this).elements_, &raw const (*other).elements_)
    }
}
