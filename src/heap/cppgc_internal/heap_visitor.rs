// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-visitor.h

use crate::src::heap::cppgc_internal::heap_base::{AgeTableResetter, ObjectSizeCounter};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage, NormalPage_IteratorImpl};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LargePageSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::heap_statistics_collector::HeapStatisticsCollector;
use crate::src::heap::cppgc_internal::marking_verifier::MarkingVerifierBase;
use crate::src::heap::cppgc_internal::object_allocator::{
    ObjectAllocator_MarkAllPagesAsYoung_YoungMarker, ObjectAllocator_ResetLinearAllocationBuffers_Resetter,
};
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::remembered_set::{CompressedSlotVisitor, SlotRemover};
use crate::src::heap::cppgc_internal::sweeper::{ConcurrentSweepTask, MutatorThreadSweeper, PrepareForSweepVisitor};
use crate::src::heap::cppgc_internal::unmarker::SequentialUnmarker;
use crate::src::heap::cppgc_js::cpp_snapshot::{LiveObjectsIterator, PrePassIterator};

/// Visitor for heap, which also implements the accept (traverse) interface.
/// Implements preorder traversal of the heap. The order of traversal is defined.
/// Implemented as a CRTP visitor to avoid virtual calls and support better
/// inlining.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapVisitor<Derived> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Derived>,
}

impl HeapVisitor<ObjectAllocator_ResetLinearAllocationBuffers_Resetter> {
    #[inline]
    pub unsafe fn internal_Traverse_RawHeap_ref_53242(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::internal_Traverse_BaseSpace_ref_9333c(this, (*space).get());
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BaseSpace_ref_9333c(this: *mut Self, space: *mut BaseSpace) {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::internal_VisitLargePageSpaceImpl_LargePageSpace_ref_4ac36(this, LargePageSpace::From(space))
        } else {
            Self::internal_VisitNormalPageSpaceImpl_NormalPageSpace_ref_18cba(
                this,
                NormalPageSpace::internal_From_BaseSpace_ref_23387(space),
            )
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i_, BaseSpace::end(space).__i_) {
            Self::internal_Traverse_BasePage_ref_4aa25(this, page);
        }
    }

    #[inline]
    pub unsafe fn internal_VisitNormalPageSpaceImpl_NormalPageSpace_ref_18cba(
        this: *mut Self,
        space: *mut NormalPageSpace,
    ) -> bool {
        ObjectAllocator_ResetLinearAllocationBuffers_Resetter::VisitNormalPageSpace(Self::ToDerived(this), space)
    }

    #[inline]
    pub unsafe fn internal_VisitLargePageSpaceImpl_LargePageSpace_ref_4ac36(
        this: *mut Self,
        space: *mut LargePageSpace,
    ) -> bool {
        ObjectAllocator_ResetLinearAllocationBuffers_Resetter::VisitLargePageSpace(Self::ToDerived(this), space)
    }
}

impl HeapVisitor<ObjectAllocator_MarkAllPagesAsYoung_YoungMarker> {
    #[inline]
    pub unsafe fn internal_Traverse_RawHeap_ref_6c552(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::internal_Traverse_BaseSpace_ref_7ba97(this, (*space).get());
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BaseSpace_ref_7ba97(this: *mut Self, space: *mut BaseSpace) {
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
            Self::internal_Traverse_BasePage_ref_3eb8b(this, page);
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BasePage_ref_3eb8b(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::internal_VisitLargePageImpl_LargePage_ref_3880f(this, large_page) {
                return;
            }
            Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_2a68f(
                this,
                LargePage::ObjectHeader(large_page),
            );
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::internal_VisitNormalPageImpl_NormalPage_ref_19ed3(this, normal_page) {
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
    pub unsafe fn internal_VisitNormalPageImpl_NormalPage_ref_19ed3(this: *mut Self, page: *mut NormalPage) -> bool {
        ObjectAllocator_MarkAllPagesAsYoung_YoungMarker::VisitNormalPage(Self::ToDerived(this), page)
    }

    #[inline]
    pub unsafe fn internal_VisitLargePageImpl_LargePage_ref_3880f(this: *mut Self, page: *mut LargePage) -> bool {
        ObjectAllocator_MarkAllPagesAsYoung_YoungMarker::VisitLargePage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor<AgeTableResetter> {
    #[inline]
    pub unsafe fn internal_Traverse_RawHeap_ref_d5ea9(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::internal_Traverse_BaseSpace_ref_59470(this, (*space).get());
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BaseSpace_ref_59470(this: *mut Self, space: *mut BaseSpace) {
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
            Self::internal_Traverse_BasePage_ref_12c25(this, page);
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BasePage_ref_12c25(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::internal_VisitLargePageImpl_LargePage_ref_6bd79(this, large_page) {
                return;
            }
            Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_2a68f(
                this,
                LargePage::ObjectHeader(large_page),
            );
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::internal_VisitNormalPageImpl_NormalPage_ref_65972(this, normal_page) {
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
    pub unsafe fn internal_VisitNormalPageImpl_NormalPage_ref_65972(this: *mut Self, page: *mut NormalPage) -> bool {
        AgeTableResetter::VisitNormalPage(Self::ToDerived(this), page)
    }

    #[inline]
    pub unsafe fn internal_VisitLargePageImpl_LargePage_ref_6bd79(this: *mut Self, page: *mut LargePage) -> bool {
        AgeTableResetter::VisitLargePage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor<CompressedSlotVisitor> {
    #[inline]
    pub unsafe fn internal_Traverse_RawHeap_ref_5f986(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::internal_Traverse_BaseSpace_ref_79601(this, (*space).get());
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BaseSpace_ref_79601(this: *mut Self, space: *mut BaseSpace) {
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
            Self::internal_Traverse_BasePage_ref_659ef(this, page);
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BasePage_ref_659ef(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::internal_VisitLargePageImpl_LargePage_ref_2dced(this, large_page) {
                return;
            }
            Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_2a68f(
                this,
                LargePage::ObjectHeader(large_page),
            );
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::internal_VisitNormalPageImpl_NormalPage_ref_1c77e(this, normal_page) {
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
    pub unsafe fn internal_VisitNormalPageImpl_NormalPage_ref_1c77e(this: *mut Self, page: *mut NormalPage) -> bool {
        CompressedSlotVisitor::VisitNormalPage(Self::ToDerived(this), page)
    }

    #[inline]
    pub unsafe fn internal_VisitLargePageImpl_LargePage_ref_2dced(this: *mut Self, page: *mut LargePage) -> bool {
        CompressedSlotVisitor::VisitLargePage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor<ObjectSizeCounter> {
    #[inline]
    pub unsafe fn internal_Traverse_RawHeap_ref_8254b(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::internal_Traverse_BaseSpace_ref_155df(this, (*space).get());
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BaseSpace_ref_155df(this: *mut Self, space: *mut BaseSpace) {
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
            Self::internal_Traverse_BasePage_ref_2b4a8(this, page);
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BasePage_ref_2b4a8(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::internal_VisitLargePageImpl_LargePage_ref_947ab(this, large_page) {
                return;
            }
            Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_94607(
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
                Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_94607(this, header);
                NormalPage_IteratorImpl::<*mut HeapObjectHeader>::internal_op_inc_61c3a(&raw mut begin_1);
            }
        }
    }

    #[inline]
    pub unsafe fn internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_94607(
        this: *mut Self,
        header: *mut HeapObjectHeader,
    ) -> bool {
        ObjectSizeCounter::VisitHeapObjectHeader(Self::ToDerived(this), header)
    }
}

impl HeapVisitor<PrepareForSweepVisitor> {
    #[inline]
    pub unsafe fn internal_Traverse_RawHeap_ref_86388(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::internal_Traverse_BaseSpace_ref_18781(this, (*space).get());
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BaseSpace_ref_18781(this: *mut Self, space: *mut BaseSpace) {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::internal_VisitLargePageSpaceImpl_LargePageSpace_ref_53255(this, LargePageSpace::From(space))
        } else {
            Self::internal_VisitNormalPageSpaceImpl_NormalPageSpace_ref_919c3(
                this,
                NormalPageSpace::internal_From_BaseSpace_ref_23387(space),
            )
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i_, BaseSpace::end(space).__i_) {
            Self::internal_Traverse_BasePage_ref_4aa25(this, page);
        }
    }

    #[inline]
    pub unsafe fn internal_VisitNormalPageSpaceImpl_NormalPageSpace_ref_919c3(
        this: *mut Self,
        space: *mut NormalPageSpace,
    ) -> bool {
        PrepareForSweepVisitor::VisitNormalPageSpace(Self::ToDerived(this), space)
    }

    #[inline]
    pub unsafe fn internal_VisitLargePageSpaceImpl_LargePageSpace_ref_53255(
        this: *mut Self,
        space: *mut LargePageSpace,
    ) -> bool {
        PrepareForSweepVisitor::VisitLargePageSpace(Self::ToDerived(this), space)
    }
}

impl HeapVisitor<SlotRemover> {
    #[inline]
    pub unsafe fn internal_Traverse_RawHeap_ref_27aaa(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::internal_Traverse_BaseSpace_ref_49773(this, (*space).get());
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BaseSpace_ref_49773(this: *mut Self, space: *mut BaseSpace) {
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
            Self::internal_Traverse_BasePage_ref_c61c7(this, page);
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BasePage_ref_c61c7(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::internal_VisitLargePageImpl_LargePage_ref_acb9b(this, large_page) {
                return;
            }
            Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_2a68f(
                this,
                LargePage::ObjectHeader(large_page),
            );
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::internal_VisitNormalPageImpl_NormalPage_ref_d5d99(this, normal_page) {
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
    pub unsafe fn internal_VisitNormalPageImpl_NormalPage_ref_d5d99(this: *mut Self, page: *mut NormalPage) -> bool {
        SlotRemover::VisitNormalPage(Self::ToDerived(this), page)
    }

    #[inline]
    pub unsafe fn internal_VisitLargePageImpl_LargePage_ref_acb9b(this: *mut Self, page: *mut LargePage) -> bool {
        SlotRemover::VisitLargePage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor<HeapStatisticsCollector> {
    #[inline]
    pub unsafe fn internal_Traverse_RawHeap_ref_72a1b(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::internal_Traverse_BaseSpace_ref_e2f52(this, (*space).get());
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BaseSpace_ref_e2f52(this: *mut Self, space: *mut BaseSpace) {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::internal_VisitLargePageSpaceImpl_LargePageSpace_ref_3c363(this, LargePageSpace::From(space))
        } else {
            Self::internal_VisitNormalPageSpaceImpl_NormalPageSpace_ref_99f22(
                this,
                NormalPageSpace::internal_From_BaseSpace_ref_23387(space),
            )
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i_, BaseSpace::end(space).__i_) {
            Self::internal_Traverse_BasePage_ref_5c95f(this, page);
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BasePage_ref_5c95f(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::internal_VisitLargePageImpl_LargePage_ref_347d2(this, large_page) {
                return;
            }
            Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_9189a(
                this,
                LargePage::ObjectHeader(large_page),
            );
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::internal_VisitNormalPageImpl_NormalPage_ref_ff5cd(this, normal_page) {
                return;
            }
            let mut begin_1 = NormalPage::begin(normal_page);
            let end_1 = NormalPage::end(normal_page);
            while NormalPage_IteratorImpl::<*mut HeapObjectHeader>::op_ne(&raw const begin_1, end_1) {
                let header = NormalPage_IteratorImpl::<*mut HeapObjectHeader>::op_deref(&raw mut begin_1);
                Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_9189a(this, header);
                NormalPage_IteratorImpl::<*mut HeapObjectHeader>::internal_op_inc_61c3a(&raw mut begin_1);
            }
        }
    }

    #[inline]
    pub unsafe fn internal_VisitNormalPageSpaceImpl_NormalPageSpace_ref_99f22(
        this: *mut Self,
        space: *mut NormalPageSpace,
    ) -> bool {
        HeapStatisticsCollector::VisitNormalPageSpace(Self::ToDerived(this), space)
    }

    #[inline]
    pub unsafe fn internal_VisitLargePageSpaceImpl_LargePageSpace_ref_3c363(
        this: *mut Self,
        space: *mut LargePageSpace,
    ) -> bool {
        HeapStatisticsCollector::VisitLargePageSpace(Self::ToDerived(this), space)
    }

    #[inline]
    pub unsafe fn internal_VisitNormalPageImpl_NormalPage_ref_ff5cd(this: *mut Self, page: *mut NormalPage) -> bool {
        HeapStatisticsCollector::VisitNormalPage(Self::ToDerived(this), page)
    }

    #[inline]
    pub unsafe fn internal_VisitLargePageImpl_LargePage_ref_347d2(this: *mut Self, page: *mut LargePage) -> bool {
        HeapStatisticsCollector::VisitLargePage(Self::ToDerived(this), page)
    }

    #[inline]
    pub unsafe fn internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_9189a(
        this: *mut Self,
        header: *mut HeapObjectHeader,
    ) -> bool {
        HeapStatisticsCollector::VisitHeapObjectHeader(Self::ToDerived(this), header)
    }
}

impl HeapVisitor<MarkingVerifierBase> {
    #[inline]
    pub unsafe fn internal_Traverse_RawHeap_ref_eceb5(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::internal_Traverse_BaseSpace_ref_45474(this, (*space).get());
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BaseSpace_ref_45474(this: *mut Self, space: *mut BaseSpace) {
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
            Self::internal_Traverse_BasePage_ref_fe6d7(this, page);
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BasePage_ref_fe6d7(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::internal_VisitLargePageImpl_LargePage_ref_1f9bd(this, large_page) {
                return;
            }
            Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_9f626(
                this,
                LargePage::ObjectHeader(large_page),
            );
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::internal_VisitNormalPageImpl_NormalPage_ref_d84d6(this, normal_page) {
                return;
            }
            let mut begin_1 = NormalPage::begin(normal_page);
            let end_1 = NormalPage::end(normal_page);
            while NormalPage_IteratorImpl::<*mut HeapObjectHeader>::op_ne(&raw const begin_1, end_1) {
                let header = NormalPage_IteratorImpl::<*mut HeapObjectHeader>::op_deref(&raw mut begin_1);
                Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_9f626(this, header);
                NormalPage_IteratorImpl::<*mut HeapObjectHeader>::internal_op_inc_61c3a(&raw mut begin_1);
            }
        }
    }

    #[inline]
    pub unsafe fn internal_VisitNormalPageImpl_NormalPage_ref_d84d6(this: *mut Self, page: *mut NormalPage) -> bool {
        MarkingVerifierBase::VisitNormalPage(Self::ToDerived(this), page)
    }

    #[inline]
    pub unsafe fn internal_VisitLargePageImpl_LargePage_ref_1f9bd(this: *mut Self, page: *mut LargePage) -> bool {
        MarkingVerifierBase::VisitLargePage(Self::ToDerived(this), page)
    }

    #[inline]
    pub unsafe fn internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_9f626(
        this: *mut Self,
        header: *mut HeapObjectHeader,
    ) -> bool {
        MarkingVerifierBase::VisitHeapObjectHeader(Self::ToDerived(this), header)
    }
}

impl HeapVisitor<SequentialUnmarker> {
    #[inline]
    pub unsafe fn internal_Traverse_RawHeap_ref_df560(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::internal_Traverse_BaseSpace_ref_6d534(this, (*space).get());
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BaseSpace_ref_6d534(this: *mut Self, space: *mut BaseSpace) {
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
            Self::internal_Traverse_BasePage_ref_e283e(this, page);
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BasePage_ref_e283e(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::internal_VisitLargePageImpl_LargePage_ref_657ad(this, large_page) {
                return;
            }
            Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_51862(
                this,
                LargePage::ObjectHeader(large_page),
            );
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::internal_VisitNormalPageImpl_NormalPage_ref_cacd5(this, normal_page) {
                return;
            }
            let mut begin_1 = NormalPage::begin(normal_page);
            let end_1 = NormalPage::end(normal_page);
            while NormalPage_IteratorImpl::<*mut HeapObjectHeader>::op_ne(&raw const begin_1, end_1) {
                let header = NormalPage_IteratorImpl::<*mut HeapObjectHeader>::op_deref(&raw mut begin_1);
                Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_51862(this, header);
                NormalPage_IteratorImpl::<*mut HeapObjectHeader>::internal_op_inc_61c3a(&raw mut begin_1);
            }
        }
    }

    #[inline]
    pub unsafe fn internal_VisitNormalPageImpl_NormalPage_ref_cacd5(this: *mut Self, page: *mut NormalPage) -> bool {
        SequentialUnmarker::VisitNormalPage(Self::ToDerived(this), page)
    }

    #[inline]
    pub unsafe fn internal_VisitLargePageImpl_LargePage_ref_657ad(this: *mut Self, page: *mut LargePage) -> bool {
        SequentialUnmarker::VisitLargePage(Self::ToDerived(this), page)
    }

    #[inline]
    pub unsafe fn internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_51862(
        this: *mut Self,
        header: *mut HeapObjectHeader,
    ) -> bool {
        SequentialUnmarker::VisitHeapObjectHeader(Self::ToDerived(this), header)
    }
}

impl HeapVisitor<LiveObjectsIterator> {
    #[inline]
    pub unsafe fn internal_Traverse_RawHeap_ref_8a34d(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::internal_Traverse_BaseSpace_ref_fd712(this, (*space).get());
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BaseSpace_ref_fd712(this: *mut Self, space: *mut BaseSpace) {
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
            Self::internal_Traverse_BasePage_ref_02147(this, page);
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BasePage_ref_02147(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::internal_VisitLargePageImpl_LargePage_ref_947ab(this, large_page) {
                return;
            }
            Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_5ef84(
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
                Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_5ef84(this, header);
                NormalPage_IteratorImpl::<*mut HeapObjectHeader>::internal_op_inc_61c3a(&raw mut begin_1);
            }
        }
    }

    #[inline]
    pub unsafe fn internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_5ef84(
        this: *mut Self,
        header: *mut HeapObjectHeader,
    ) -> bool {
        LiveObjectsIterator::VisitHeapObjectHeader(Self::ToDerived(this), header)
    }
}

impl HeapVisitor<PrePassIterator> {
    #[inline]
    pub unsafe fn internal_Traverse_RawHeap_ref_07414(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::internal_Traverse_BaseSpace_ref_7789f(this, (*space).get());
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BaseSpace_ref_7789f(this: *mut Self, space: *mut BaseSpace) {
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
            Self::internal_Traverse_BasePage_ref_464f2(this, page);
        }
    }

    #[inline]
    pub unsafe fn internal_Traverse_BasePage_ref_464f2(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::internal_VisitLargePageImpl_LargePage_ref_947ab(this, large_page) {
                return;
            }
            Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_dfa1a(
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
                Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_dfa1a(this, header);
                NormalPage_IteratorImpl::<*mut HeapObjectHeader>::internal_op_inc_61c3a(&raw mut begin_1);
            }
        }
    }

    #[inline]
    pub unsafe fn internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_dfa1a(
        this: *mut Self,
        header: *mut HeapObjectHeader,
    ) -> bool {
        PrePassIterator::VisitHeapObjectHeader(Self::ToDerived(this), header)
    }
}

impl<Derived: Copy> HeapVisitor<Derived> {
    #[inline]
    pub unsafe fn internal_Traverse_BasePage_ref_4aa25(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::internal_VisitLargePageImpl_LargePage_ref_947ab(this, large_page) {
                return;
            }
            Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_2a68f(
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
                NormalPage_IteratorImpl::<*mut HeapObjectHeader>::internal_op_inc_61c3a(&raw mut begin_1);
            }
        }
    }

    /// Visitor functions return true if no deeper processing is required.
    /// Users are supposed to override functions that need special treatment.
    #[inline]
    pub unsafe fn VisitHeap(this: *mut Self, p1: *mut RawHeap) -> bool { false }

    #[inline]
    pub unsafe fn VisitNormalPageSpace(this: *mut Self, p1: *mut NormalPageSpace) -> bool { false }

    #[inline]
    pub unsafe fn VisitLargePageSpace(this: *mut Self, p1: *mut LargePageSpace) -> bool { false }

    #[inline]
    pub unsafe fn VisitNormalPage(this: *mut Self, p1: *mut NormalPage) -> bool { false }

    #[inline]
    pub unsafe fn VisitLargePage(this: *mut Self, p1: *mut LargePage) -> bool { false }

    #[inline]
    pub unsafe fn VisitHeapObjectHeader(this: *mut Self, p1: *mut HeapObjectHeader) -> bool { false }

    #[inline]
    pub unsafe fn ToDerived(this: *mut Self) -> *mut Derived { this as *mut Derived }

    #[inline]
    pub unsafe fn VisitHeapImpl(this: *mut Self, heap: *mut RawHeap) -> bool {
        Self::VisitHeap(Self::ToDerived(this) as *mut Self, heap)
    }

    #[inline]
    pub unsafe fn internal_VisitNormalPageSpaceImpl_NormalPageSpace_ref_f0fcf(
        this: *mut Self,
        space: *mut NormalPageSpace,
    ) -> bool {
        Self::VisitNormalPageSpace(Self::ToDerived(this) as *mut Self, space)
    }

    #[inline]
    pub unsafe fn internal_VisitLargePageSpaceImpl_LargePageSpace_ref_64877(
        this: *mut Self,
        space: *mut LargePageSpace,
    ) -> bool {
        Self::VisitLargePageSpace(Self::ToDerived(this) as *mut Self, space)
    }

    #[inline]
    pub unsafe fn internal_VisitNormalPageImpl_NormalPage_ref_28fab(this: *mut Self, page: *mut NormalPage) -> bool {
        Self::VisitNormalPage(Self::ToDerived(this) as *mut Self, page)
    }

    #[inline]
    pub unsafe fn internal_VisitLargePageImpl_LargePage_ref_947ab(this: *mut Self, page: *mut LargePage) -> bool {
        Self::VisitLargePage(Self::ToDerived(this) as *mut Self, page)
    }

    #[inline]
    pub unsafe fn internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_2a68f(
        this: *mut Self,
        header: *mut HeapObjectHeader,
    ) -> bool {
        Self::VisitHeapObjectHeader(Self::ToDerived(this) as *mut Self, header)
    }
}

impl HeapVisitor<ConcurrentSweepTask> {
    #[inline]
    pub unsafe fn internal_Traverse_BasePage_ref_31050(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::internal_VisitLargePageImpl_LargePage_ref_8c470(this, large_page) {
                return;
            }
            Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_2a68f(
                this,
                LargePage::ObjectHeader(large_page),
            );
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::internal_VisitNormalPageImpl_NormalPage_ref_557d6(this, normal_page) {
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
    pub unsafe fn internal_VisitNormalPageImpl_NormalPage_ref_557d6(this: *mut Self, page: *mut NormalPage) -> bool {
        ConcurrentSweepTask::VisitNormalPage(Self::ToDerived(this), page)
    }

    #[inline]
    pub unsafe fn internal_VisitLargePageImpl_LargePage_ref_8c470(this: *mut Self, page: *mut LargePage) -> bool {
        ConcurrentSweepTask::VisitLargePage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor<MutatorThreadSweeper> {
    #[inline]
    pub unsafe fn internal_Traverse_BasePage_ref_f4884(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::internal_VisitLargePageImpl_LargePage_ref_164a4(this, large_page) {
                return;
            }
            Self::internal_VisitHeapObjectHeaderImpl_HeapObjectHeader_ref_2a68f(
                this,
                LargePage::ObjectHeader(large_page),
            );
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::internal_VisitNormalPageImpl_NormalPage_ref_0e658(this, normal_page) {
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
    pub unsafe fn internal_VisitNormalPageImpl_NormalPage_ref_0e658(this: *mut Self, page: *mut NormalPage) -> bool {
        MutatorThreadSweeper::VisitNormalPage(Self::ToDerived(this), page)
    }

    #[inline]
    pub unsafe fn internal_VisitLargePageImpl_LargePage_ref_164a4(this: *mut Self, page: *mut LargePage) -> bool {
        MutatorThreadSweeper::VisitLargePage(Self::ToDerived(this), page)
    }
}
