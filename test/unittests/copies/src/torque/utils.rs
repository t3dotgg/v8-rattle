// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/utils.h

use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::allocator;
use crate::lib::ostream::print_str;
use crate::lib::sstream::stringstream;
use crate::lib::string::string;
use crate::lib::vector::{eq, vector};
use crate::src::base::macros::{Use, use_2};
use crate::src::torque::utils::{MessageBuilder, Stack, StackRange, TorqueMessageKind};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

pub unsafe fn to_string(ret: Ptr<string>, args: Ptr<[i8; 13]>) {
    rt::object!(stream = stringstream::construct());
    use_2!(Use::new(print_str(stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), args.cast())));
    stream.str(ret);
}

pub unsafe fn message(ret: Ptr<MessageBuilder>, kind: TorqueMessageKind, args: Ptr<[i8; 13]>) {
    rt::object!(string, t = to_string(args));
    ret.construct(t, kind);
}

pub unsafe fn lint(ret: Ptr<MessageBuilder>, args: Ptr<[i8; 13]>) { message(ret, TorqueMessageKind::Lint, args); }

impl Stack<i32> {
    #[inline]
    pub unsafe fn destroy_i32(&self) { self.elements.destroy(); }

    #[inline]
    pub unsafe fn from_i32(initializer: initializer_list<i32>) -> Self {
        Self::with_i32(Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer)).0))
    }

    #[inline]
    pub unsafe fn with_i32(v: Ptr<vector<i32, allocator<i32>>>) -> Self { Self { elements: vector::new_move(v) } }

    /// Delete the slots in {range}, moving higher slots to fill the gap.
    #[inline]
    pub unsafe fn delete_range_i32(&self, range: StackRange) {
        // DCHECK_LE(range.end(), above_top());
        if range.size() == 0 {
            return;
        }
        let i = range.end();
        while i.lt(self.above_top()) {
            *self.elements.index_mut(i.offset.wrapping_sub(range.size())).m() = *self.elements.index_mut(i.offset);
            i.inc();
        }
        self.elements.resize(self.elements.size().wrapping_sub(range.size()));
    }

    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool { eq(self.elements.p(), other.elements.p()) }
}

impl rt::Destroy for Stack<i32> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Stack<i32>) { Stack::<i32>::destroy_i32(&*this) }
}
