// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/member.h

use crate::include::cppgc::member::BasicMember_TreeNode_411a;
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;

impl BasicMember_TreeNode_411a {
    #[inline(always)]
    pub unsafe fn to_TreeNode_ptr(this: *const Self) -> *mut TreeNode { Self::internal_Get_const_8bca7(this) }
}
