// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/utils.h

use crate::lib::initializer_list::initializer_list;
use crate::lib::ostream::{basic_ostream, print_str};
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::basic_string;
use crate::lib::vector::{VectorI32Allocator, eq};
use crate::src::base::macros::{Use, use_};
use crate::src::torque::utils::{BottomOffset, MessageBuilder, Stack, StackRange, TorqueMessageKind};
use rt::offset_of;

pub unsafe fn to_string(ret: *mut basic_string<i8>, args: *const [i8; 13]) {
    rt::object!(stream = basic_stringstream::construct());
    use_!(Use::new::<basic_ostream>(print_str(
        (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        args as *const i8
    )));
    basic_stringstream::str(ret, stream);
}

pub unsafe fn message(ret: *mut MessageBuilder, kind: TorqueMessageKind, args: *const [i8; 13]) {
    {
        rt::temp!(t, basic_string<i8>);
        to_string(t.p(), args);
        MessageBuilder::construct(ret, t.live(), kind);
    }
}

pub unsafe fn lint(ret: *mut MessageBuilder, args: *const [i8; 13]) { message(ret, TorqueMessageKind::Lint, args); }

impl Stack<i32> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) { VectorI32Allocator::destroy(&raw mut (*this).elements); }

    #[inline]
    pub unsafe fn from_i32(initializer: initializer_list<i32>) -> Self {
        rt::temp!(t, VectorI32Allocator);
        VectorI32Allocator::construct_from_initializer_list(t.p(), initializer);
        Self::with_v(t.live())
    }

    #[inline]
    pub unsafe fn with_v(v: *mut VectorI32Allocator) -> Self { Self { elements: VectorI32Allocator::new_move(v) } }

    /// Delete the slots in {range}, moving higher slots to fill the gap.
    #[inline]
    pub unsafe fn delete_range_i32(this: *mut Self, range: StackRange) {
        if range.size() == 0 {
            return;
        }
        let mut i = range.end();
        while i.lt(Self::above_top(this)) {
            *VectorI32Allocator::index(&raw mut (*this).elements, i.offset.wrapping_sub(range.size())) =
                *VectorI32Allocator::index(&raw mut (*this).elements, i.offset);
            BottomOffset::inc(&raw mut i);
        }
        VectorI32Allocator::resize(
            &raw mut (*this).elements,
            VectorI32Allocator::size(&raw const (*this).elements).wrapping_sub(range.size()),
        );
    }

    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        eq::<i32>(&raw const (*this).elements, &raw const (*other).elements)
    }
}

impl rt::Destroy for Stack<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Stack<i32>) { Stack::<i32>::destroy_i32(this) }
}
