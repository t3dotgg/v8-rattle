// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/utils.h

use crate::lib::__ostream::basic_ostream::{op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::src::base::macros::Use;
use crate::src::copies::lib::__vector::vector::vector_i32;
use crate::src::copies::lib::initializer_list::initializer_list_i32;
use crate::src::torque::utils::{BottomOffset, MessageBuilder, StackRange, TorqueMessage_Kind, torque_message_kind};
use crate::test_::unittests::copies::lib::__vector::comparison::op_eq_i32_allocator_i32;

pub unsafe fn ToString_i8_array_ref(ret: *mut string, args: *const [i8; 13]) {
    rt::large!(stream, stringstream);
    stringstream::ctor(stream);
    let _stream = rt::guard(stream);
    {
        let unused_tmp_array_for_use_macro: [Use; 1] = [Use::new_ostream_ref(op_shl_char_traits_i8_i8_ptr(
            (stream as *mut u8).add(16) as *mut ostream,
            args as *const i8,
        ))];
    }
    stringstream::str__const(ret, stream);
}

pub unsafe fn Message_i8_array_ref(ret: *mut MessageBuilder, kind: TorqueMessage_Kind, args: *const [i8; 13]) {
    {
        rt::temp!(t_1, string);
        ToString_i8_array_ref(t_1.p(), args);
        MessageBuilder::ctor(ret, t_1.live(), kind);
    }
}

pub unsafe fn Lint_i8_array_ref(ret: *mut MessageBuilder, args: *const [i8; 13]) {
    Message_i8_array_ref(ret, torque_message_kind::kLint, args);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Stack_i32 {
    pub elements_: vector_i32,
}

impl rt::Destroy for Stack_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Stack_i32) { Stack_i32::dtor(this) }
}

impl Stack_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_i32::dtor(&raw mut (*this).elements_); }

    #[inline]
    pub unsafe fn new_initializer_list_i32(initializer: initializer_list_i32) -> Self {
        rt::temp!(t_1, vector_i32);
        vector_i32::ctor_initializer_list_i32(t_1.p(), initializer);
        Self::new(t_1.live())
    }

    #[inline]
    pub unsafe fn new(v: *mut vector_i32) -> Self { Self { elements_: vector_i32::new_vector_i32_ref(v) } }

    #[inline]
    pub unsafe fn Size(this: *const Self) -> usize { vector_i32::size(&raw const (*this).elements_) }

    // The invalid offset above the top element. This is useful for StackRange.
    #[inline]
    pub unsafe fn AboveTop(this: *const Self) -> BottomOffset { BottomOffset { offset: Self::Size(this) } }

    // Delete the slots in {range}, moving higher slots to fill the gap.
    #[inline]
    pub unsafe fn DeleteRange(this: *mut Self, range: StackRange) {
        if range.Size() == 0 {
            return;
        }
        let mut i: BottomOffset = range.end();
        while i.op_lt(Self::AboveTop(this)) {
            *vector_i32::op_index(&raw mut (*this).elements_, i.offset.wrapping_sub(range.Size())) =
                *vector_i32::op_index(&raw mut (*this).elements_, i.offset);
            BottomOffset::op_inc(&raw mut i);
        }
        vector_i32::resize(
            &raw mut (*this).elements_,
            vector_i32::size(&raw const (*this).elements_).wrapping_sub(range.Size()),
        );
    }

    #[inline]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        op_eq_i32_allocator_i32(&raw const (*this).elements_, &raw const (*other).elements_)
    }
}
