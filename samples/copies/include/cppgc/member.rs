// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/member.h

use crate::include::cppgc::member::BasicMemberRope;
use crate::samples::cppgc::hello_world::Rope;

impl BasicMemberRope {
    #[inline(always)]
    pub unsafe fn deref(this: *const Self) -> *mut Rope { Self::get(this) }
}
