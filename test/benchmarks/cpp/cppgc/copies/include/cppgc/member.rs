// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/member.h

use crate::include::cppgc::member::BasicMemberTreeNode;
use crate::test_::benchmarks::cpp::cppgc::binary_trees_perf::TreeNode;

impl BasicMemberTreeNode {
    #[inline(always)]
    pub unsafe fn to_tree_node_ptr(this: *const Self) -> *mut TreeNode { Self::get(this) }
}
