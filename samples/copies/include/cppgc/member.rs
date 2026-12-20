// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/member.h

use crate::include::cppgc::member::BasicMember_Rope_0d43;
use crate::samples::cppgc::hello_world::Rope;

impl BasicMember_Rope_0d43 {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut Rope { Self::internal_Get_const_8bca7(this) }
}
