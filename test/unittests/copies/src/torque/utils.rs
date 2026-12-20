// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/utils.h

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str};
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::vector::{eq, vector};
use crate::src::base::macros::{Use, use_};
use crate::src::torque::utils::{BottomOffset, MessageBuilder, Stack, StackRange, TorqueMessageKind};
use rt::offset_of;

pub unsafe fn to_string(ret: *mut string, args: *const [i8; 13]) {
    rt::object!(stream = stringstream::construct());
    use_!(Use::new::<ostream>(print_str(
        (stream as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        args as *const i8
    )));
    stringstream::str(ret, stream);
}

pub unsafe fn message(ret: *mut MessageBuilder, kind: TorqueMessageKind, args: *const [i8; 13]) {
    {
        rt::temp!(t, string);
        to_string(t.p(), args);
        MessageBuilder::construct(ret, t.live(), kind);
    }
}

pub unsafe fn lint(ret: *mut MessageBuilder, args: *const [i8; 13]) { message(ret, TorqueMessageKind::Lint, args); }

impl Stack<i32> {
    #[inline]
    pub unsafe fn destroy_i32(this: *mut Self) { vector::<i32, allocator<i32>>::destroy(&raw mut (*this).elements); }

    #[inline]
    pub unsafe fn from_i32(initializer: initializer_list<i32>) -> Self {
        Self::with_v(&mut rt::scoped(vector::<i32, allocator<i32>>::from_initializer_list(initializer)).0)
    }

    #[inline]
    pub unsafe fn with_v(v: *mut vector<i32, allocator<i32>>) -> Self {
        Self { elements: vector::<i32, allocator<i32>>::new_move(v) }
    }

    /// Delete the slots in {range}, moving higher slots to fill the gap.
    #[inline]
    pub unsafe fn delete_range_i32(this: *mut Self, range: StackRange) {
        if range.size() == 0 {
            return;
        }
        let mut i = range.end();
        while i.lt(Self::above_top(this)) {
            *vector::<i32, allocator<i32>>::index_mut(&raw mut (*this).elements, i.offset.wrapping_sub(range.size())) =
                *vector::<i32, allocator<i32>>::index_mut(&raw mut (*this).elements, i.offset);
            BottomOffset::inc(&raw mut i);
        }
        vector::<i32, allocator<i32>>::resize(
            &raw mut (*this).elements,
            vector::<i32, allocator<i32>>::size(&raw const (*this).elements).wrapping_sub(range.size()),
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
