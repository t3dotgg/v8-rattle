// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/free-list.h

use crate::src::heap::free_list::FreeListCategory;
use crate::src::objects::free_space::FreeSpace;
use crate::test_::unittests::heap::heap_unittest::HeapTest_BlackAllocatedPages_Test_TestBody_Lambda_call_Lambda_call_Lambda;
use crate::test_::unittests::heap::heap_utils::{
    FillPageInPagedSpace_Lambda_call_Lambda_121, FillPageInPagedSpace_Lambda_call_Lambda_155,
};

impl FreeListCategory {
    #[inline]
    pub unsafe fn internal_IterateNodesForTesting_Lambda_Lambda_86_ccc5c(
        this: *mut Self,
        callback: HeapTest_BlackAllocatedPages_Test_TestBody_Lambda_call_Lambda_call_Lambda,
    ) {
        let mut cur_node = Self::top(this);
        while !cur_node.base.is_null() {
            HeapTest_BlackAllocatedPages_Test_TestBody_Lambda_call_Lambda_call_Lambda::call(
                &raw const callback,
                cur_node,
            );
            cur_node = FreeSpace::next(cur_node.op_arrow());
        }
    }

    #[inline]
    pub unsafe fn internal_IterateNodesForTesting_Lambda_Lambda_86_0d3aa(
        this: *mut Self,
        callback: FillPageInPagedSpace_Lambda_call_Lambda_121,
    ) {
        let mut cur_node = Self::top(this);
        while !cur_node.base.is_null() {
            FillPageInPagedSpace_Lambda_call_Lambda_121::call(&raw const callback, cur_node);
            cur_node = FreeSpace::next(cur_node.op_arrow());
        }
    }

    #[inline]
    pub unsafe fn internal_IterateNodesForTesting_Lambda_Lambda_86_e3c07(
        this: *mut Self,
        callback: FillPageInPagedSpace_Lambda_call_Lambda_155,
    ) {
        let mut cur_node = Self::top(this);
        while !cur_node.base.is_null() {
            FillPageInPagedSpace_Lambda_call_Lambda_155::call(&raw const callback, cur_node);
            cur_node = FreeSpace::next(cur_node.op_arrow());
        }
    }
}
