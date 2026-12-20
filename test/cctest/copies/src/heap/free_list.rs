// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/free-list.h

use crate::src::heap::free_list::FreeListCategory;
use crate::src::objects::free_space::FreeSpace;
use crate::test_::cctest::heap::heap_utils::{
    FillPageInPagedSpace_Lambda_call_Lambda_130, FillPageInPagedSpace_Lambda_call_Lambda_162,
};

impl FreeListCategory {
    #[inline]
    pub unsafe fn internal_IterateNodesForTesting_Lambda_Lambda_86_a4ff3(
        this: *mut Self,
        callback: FillPageInPagedSpace_Lambda_call_Lambda_130,
    ) {
        let mut cur_node = Self::top(this);
        while !cur_node.base.is_null() {
            FillPageInPagedSpace_Lambda_call_Lambda_130::call(&raw const callback, cur_node);
            cur_node = FreeSpace::next(cur_node.op_arrow());
        }
    }

    #[inline]
    pub unsafe fn internal_IterateNodesForTesting_Lambda_Lambda_86_b650e(
        this: *mut Self,
        callback: FillPageInPagedSpace_Lambda_call_Lambda_162,
    ) {
        let mut cur_node = Self::top(this);
        while !cur_node.base.is_null() {
            FillPageInPagedSpace_Lambda_call_Lambda_162::call(&raw const callback, cur_node);
            cur_node = FreeSpace::next(cur_node.op_arrow());
        }
    }
}
