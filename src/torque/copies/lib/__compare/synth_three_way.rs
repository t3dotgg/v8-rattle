//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__compare/synth_three_way.h

use crate::lib::__compare::ordering::{strong_ordering, weak_ordering};
use crate::lib::__compare::synth_three_way::Lambda;
use crate::src::torque::declarable::TorqueMacro;
use crate::src::torque::source_positions::SourceId;

impl Lambda {
    #[inline]
    pub unsafe fn call_SourceId_SourceId(this: *const Self, __t: SourceId, __u: SourceId) -> weak_ordering {
        if __t.op_lt(__u) {
            return weak_ordering::less;
        }
        if __u.op_lt(__t) {
            return weak_ordering::greater;
        }
        weak_ordering::equivalent
    }

    #[inline]
    pub unsafe fn call_TorqueMacro_ptr_TorqueMacro_ptr(
        this: *const Self,
        __t: *mut TorqueMacro,
        __u: *mut TorqueMacro,
    ) -> strong_ordering {
        if __t < __u {
            strong_ordering::less
        } else if __t > __u {
            strong_ordering::greater
        } else {
            strong_ordering::equal
        }
    }
}
