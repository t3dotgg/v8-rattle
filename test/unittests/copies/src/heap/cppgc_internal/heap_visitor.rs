// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-visitor.h

use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage, NormalPage_IteratorImpl};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LargePageSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::heap_visitor::HeapVisitor;
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::RememberedSetExtractor;
use crate::test_::unittests::heap::cppgc::workloads_unittest::ObjectSizeCounter;

impl HeapVisitor<ObjectSizeCounter> {
    #[inline]
    pub unsafe fn internal_Traverse_RawHeap_ref_6df13(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::internal_Traverse_BaseSpace_ref_83514(this, (*space).get());
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BaseSpace_ref_83514(this: *mut Self, space: *mut BaseSpace) {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::internal_VisitLargePageSpaceImpl_LargePageSpace_ref_64877(this, LargePageSpace::From(space))
        } else {
            Self::internal_VisitNormalPageSpaceImpl_NormalPageSpace_ref_f0fcf(
                this,
                NormalPageSpace::internal_From_BaseSpace_ref_23387(space),
            )
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i_, BaseSpace::end(space).__i_) {
            Self::internal_Traverse_BasePage_ref_713c1(this, page);
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BasePage_ref_713c1(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::internal_VisitLargePageImpl_LargePage_ref_947ab(this, large_page) {
                return;
            }
            Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_75dd0(
                this,
                LargePage::ObjectHeader(large_page),
            );
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::internal_VisitNormalPageImpl_NormalPage_ref_28fab(this, normal_page) {
                return;
            }
            let mut begin_1 = NormalPage::begin(normal_page);
            let end_1 = NormalPage::end(normal_page);
            while NormalPage_IteratorImpl::<*mut HeapObjectHeader>::op_ne(&raw const begin_1, end_1) {
                let header = NormalPage_IteratorImpl::<*mut HeapObjectHeader>::op_deref(&raw mut begin_1);
                Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_75dd0(this, header);
                NormalPage_IteratorImpl::<*mut HeapObjectHeader>::internal_op_inc_61c3a(&raw mut begin_1);
            }
        }
    }

    #[inline]
    pub unsafe fn internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_75dd0(
        this: *mut Self,
        header: *mut HeapObjectHeader,
    ) -> bool {
        ObjectSizeCounter::VisitHeapObjectHeader(Self::ToDerived(this), header)
    }
}

impl HeapVisitor<RememberedSetExtractor> {
    #[inline]
    pub unsafe fn internal_Traverse_RawHeap_ref_e3640(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::internal_Traverse_BaseSpace_ref_3bdcd(this, (*space).get());
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BaseSpace_ref_3bdcd(this: *mut Self, space: *mut BaseSpace) {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::internal_VisitLargePageSpaceImpl_LargePageSpace_ref_64877(this, LargePageSpace::From(space))
        } else {
            Self::internal_VisitNormalPageSpaceImpl_NormalPageSpace_ref_f0fcf(
                this,
                NormalPageSpace::internal_From_BaseSpace_ref_23387(space),
            )
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i_, BaseSpace::end(space).__i_) {
            Self::internal_Traverse_BasePage_ref_4eb63(this, page);
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BasePage_ref_4eb63(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::internal_VisitLargePageImpl_LargePage_ref_10024(this, large_page) {
                return;
            }
            Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_2a68f(
                this,
                LargePage::ObjectHeader(large_page),
            );
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::internal_VisitNormalPageImpl_NormalPage_ref_6bbf9(this, normal_page) {
                return;
            }
            let mut begin_1 = NormalPage::begin(normal_page);
            let end_1 = NormalPage::end(normal_page);
            while NormalPage_IteratorImpl::<*mut HeapObjectHeader>::op_ne(&raw const begin_1, end_1) {
                NormalPage_IteratorImpl::<*mut HeapObjectHeader>::internal_op_inc_61c3a(&raw mut begin_1);
            }
        }
    }

    #[inline]
    pub unsafe fn internal_VisitNormalPageImpl_NormalPage_ref_6bbf9(this: *mut Self, page: *mut NormalPage) -> bool {
        RememberedSetExtractor::VisitNormalPage(Self::ToDerived(this), page)
    }

    #[inline]
    pub unsafe fn internal_VisitLargePageImpl_LargePage_ref_10024(this: *mut Self, page: *mut LargePage) -> bool {
        RememberedSetExtractor::VisitLargePage(Self::ToDerived(this), page)
    }
}
