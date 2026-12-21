//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__compare/synth_three_way.h

use crate::lib::compare::{Closure, weak_ordering};
use crate::src::torque::source_positions::SourceId;
use rt::{Place as _, Ptr, Text as _};

impl Closure {
    #[inline]
    pub unsafe fn call_source_id(&self, __t: SourceId, __u: SourceId) -> weak_ordering {
        if __t.lt(__u) {
            return weak_ordering::LESS;
        }
        if __u.lt(__t) {
            return weak_ordering::GREATER;
        }
        weak_ordering::EQUIVALENT
    }
}
