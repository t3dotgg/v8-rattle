// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/normal-page-inl.h

use crate::src::heap::free_list::{FreeList, kFirstCategory};
use crate::src::heap::normal_page::NormalPage;
use crate::test_::cctest::heap::heap_utils::{FillPageInPagedSpace_Lambda_128, FillPageInPagedSpace_Lambda_157};

impl NormalPage {
    #[inline]
    pub unsafe fn internal_ForAllFreeListCategories_Lambda_Lambda_38_35181(
        this: *mut Self,
        callback: FillPageInPagedSpace_Lambda_128,
    ) {
        for i in kFirstCategory..FreeList::kNumberOfCategories {
            FillPageInPagedSpace_Lambda_128::call(&raw const callback, (*this).base.categories_.offset(i as isize));
        }
    }

    #[inline]
    pub unsafe fn internal_ForAllFreeListCategories_Lambda_Lambda_38_9c1e7(
        this: *mut Self,
        callback: FillPageInPagedSpace_Lambda_157,
    ) {
        for i in kFirstCategory..FreeList::kNumberOfCategories {
            FillPageInPagedSpace_Lambda_157::call(&raw const callback, (*this).base.categories_.offset(i as isize));
        }
    }
}
