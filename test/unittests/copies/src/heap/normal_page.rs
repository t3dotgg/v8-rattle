// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/normal-page-inl.h

use crate::src::heap::free_list::{FreeList, kFirstCategory};
use crate::src::heap::normal_page::NormalPage;
use crate::test_::unittests::heap::heap_unittest::HeapTest_BlackAllocatedPages_Test_TestBody_Lambda_call_Lambda;
use crate::test_::unittests::heap::heap_utils::{FillPageInPagedSpace_Lambda_119, FillPageInPagedSpace_Lambda_150};

impl NormalPage {
    #[inline]
    pub unsafe fn internal_ForAllFreeListCategories_Lambda_Lambda_38_c5fcd(
        this: *mut Self,
        callback: HeapTest_BlackAllocatedPages_Test_TestBody_Lambda_call_Lambda,
    ) {
        for i in kFirstCategory..FreeList::kNumberOfCategories {
            HeapTest_BlackAllocatedPages_Test_TestBody_Lambda_call_Lambda::call(
                &raw const callback,
                (*this).base.categories_.offset(i as isize),
            );
        }
    }

    #[inline]
    pub unsafe fn internal_ForAllFreeListCategories_Lambda_Lambda_38_42b5e(
        this: *mut Self,
        callback: FillPageInPagedSpace_Lambda_119,
    ) {
        for i in kFirstCategory..FreeList::kNumberOfCategories {
            FillPageInPagedSpace_Lambda_119::call(&raw const callback, (*this).base.categories_.offset(i as isize));
        }
    }

    #[inline]
    pub unsafe fn internal_ForAllFreeListCategories_Lambda_Lambda_38_7d00d(
        this: *mut Self,
        callback: FillPageInPagedSpace_Lambda_150,
    ) {
        for i in kFirstCategory..FreeList::kNumberOfCategories {
            FillPageInPagedSpace_Lambda_150::call(&raw const callback, (*this).base.categories_.offset(i as isize));
        }
    }
}
