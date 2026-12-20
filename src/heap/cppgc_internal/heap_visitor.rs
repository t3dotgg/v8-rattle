// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-visitor.h

use crate::src::heap::cppgc_internal::heap_base::{AgeTableResetter, ObjectSizeCounter};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{
    BasePage, LargePage, NormalPage, NormalPage_IteratorImpl_HeapObjectHeader,
};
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

// Visitor for heap, which also implements the accept (traverse) interface.
// Implements preorder traversal of the heap. The order of traversal is defined.
// Implemented as a CRTP visitor to avoid virtual calls and support better
// inlining.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapVisitor_Resetter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapVisitor_YoungMarker {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapVisitor_AgeTableResetter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapVisitor_CompressedSlotVisitor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapVisitor_ConcurrentSweepTask {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapVisitor_MutatorThreadSweeper {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapVisitor_ObjectSizeCounter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapVisitor_PrepareForSweepVisitor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapVisitor_SlotRemover {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapVisitor_HeapStatisticsCollector {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapVisitor_MarkingVerifierBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapVisitor_SequentialUnmarker {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapVisitor_LiveObjectsIterator {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapVisitor_PrePassIterator {
    pub _empty: u8,
}

impl HeapVisitor_Resetter {
    #[inline]
    pub unsafe fn Traverse(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::Traverse_BaseSpace_ref(this, (*space).get());
        }
    }
}

impl HeapVisitor_YoungMarker {
    #[inline]
    pub unsafe fn Traverse(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::Traverse_BaseSpace_ref(this, (*space).get());
        }
    }
}

impl HeapVisitor_AgeTableResetter {
    #[inline]
    pub unsafe fn Traverse(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::Traverse_BaseSpace_ref(this, (*space).get());
        }
    }
}

impl HeapVisitor_CompressedSlotVisitor {
    #[inline]
    pub unsafe fn Traverse(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::Traverse_BaseSpace_ref(this, (*space).get());
        }
    }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn Traverse(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::Traverse_BaseSpace_ref(this, (*space).get());
        }
    }
}

impl HeapVisitor_PrepareForSweepVisitor {
    #[inline]
    pub unsafe fn Traverse(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::Traverse_BaseSpace_ref(this, (*space).get());
        }
    }
}

impl HeapVisitor_SlotRemover {
    #[inline]
    pub unsafe fn Traverse(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::Traverse_BaseSpace_ref(this, (*space).get());
        }
    }
}

impl HeapVisitor_HeapStatisticsCollector {
    #[inline]
    pub unsafe fn Traverse(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::Traverse_BaseSpace_ref(this, (*space).get());
        }
    }
}

impl HeapVisitor_MarkingVerifierBase {
    #[inline]
    pub unsafe fn Traverse(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::Traverse_BaseSpace_ref(this, (*space).get());
        }
    }
}

impl HeapVisitor_SequentialUnmarker {
    #[inline]
    pub unsafe fn Traverse(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::Traverse_BaseSpace_ref(this, (*space).get());
        }
    }
}

impl HeapVisitor_LiveObjectsIterator {
    #[inline]
    pub unsafe fn Traverse(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::Traverse_BaseSpace_ref(this, (*space).get());
        }
    }
}

impl HeapVisitor_PrePassIterator {
    #[inline]
    pub unsafe fn Traverse(this: *mut Self, heap: *mut RawHeap) {
        if Self::VisitHeapImpl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i_, RawHeap::end(heap).__i_) {
            Self::Traverse_BaseSpace_ref(this, (*space).get());
        }
    }
}

impl HeapVisitor_Resetter {
    #[inline]
    pub unsafe fn Traverse_BaseSpace_ref(this: *mut Self, space: *mut BaseSpace) {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::VisitLargePageSpaceImpl(this, LargePageSpace::From(space))
        } else {
            Self::VisitNormalPageSpaceImpl(this, NormalPageSpace::internal_From_BaseSpace_ref_23387(space))
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i_, BaseSpace::end(space).__i_) {
            Self::Traverse_BasePage_ref(this, page);
        }
    }
}

impl HeapVisitor_YoungMarker {
    #[inline]
    pub unsafe fn Traverse_BaseSpace_ref(this: *mut Self, space: *mut BaseSpace) {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::VisitLargePageSpaceImpl(this, LargePageSpace::From(space))
        } else {
            Self::VisitNormalPageSpaceImpl(this, NormalPageSpace::internal_From_BaseSpace_ref_23387(space))
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i_, BaseSpace::end(space).__i_) {
            Self::Traverse_BasePage_ref(this, page);
        }
    }
}

impl HeapVisitor_AgeTableResetter {
    #[inline]
    pub unsafe fn Traverse_BaseSpace_ref(this: *mut Self, space: *mut BaseSpace) {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::VisitLargePageSpaceImpl(this, LargePageSpace::From(space))
        } else {
            Self::VisitNormalPageSpaceImpl(this, NormalPageSpace::internal_From_BaseSpace_ref_23387(space))
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i_, BaseSpace::end(space).__i_) {
            Self::Traverse_BasePage_ref(this, page);
        }
    }
}

impl HeapVisitor_CompressedSlotVisitor {
    #[inline]
    pub unsafe fn Traverse_BaseSpace_ref(this: *mut Self, space: *mut BaseSpace) {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::VisitLargePageSpaceImpl(this, LargePageSpace::From(space))
        } else {
            Self::VisitNormalPageSpaceImpl(this, NormalPageSpace::internal_From_BaseSpace_ref_23387(space))
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i_, BaseSpace::end(space).__i_) {
            Self::Traverse_BasePage_ref(this, page);
        }
    }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn Traverse_BaseSpace_ref(this: *mut Self, space: *mut BaseSpace) {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::VisitLargePageSpaceImpl(this, LargePageSpace::From(space))
        } else {
            Self::VisitNormalPageSpaceImpl(this, NormalPageSpace::internal_From_BaseSpace_ref_23387(space))
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i_, BaseSpace::end(space).__i_) {
            Self::Traverse_BasePage_ref(this, page);
        }
    }
}

impl HeapVisitor_PrepareForSweepVisitor {
    #[inline]
    pub unsafe fn Traverse_BaseSpace_ref(this: *mut Self, space: *mut BaseSpace) {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::VisitLargePageSpaceImpl(this, LargePageSpace::From(space))
        } else {
            Self::VisitNormalPageSpaceImpl(this, NormalPageSpace::internal_From_BaseSpace_ref_23387(space))
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i_, BaseSpace::end(space).__i_) {
            Self::Traverse_BasePage_ref(this, page);
        }
    }
}

impl HeapVisitor_SlotRemover {
    #[inline]
    pub unsafe fn Traverse_BaseSpace_ref(this: *mut Self, space: *mut BaseSpace) {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::VisitLargePageSpaceImpl(this, LargePageSpace::From(space))
        } else {
            Self::VisitNormalPageSpaceImpl(this, NormalPageSpace::internal_From_BaseSpace_ref_23387(space))
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i_, BaseSpace::end(space).__i_) {
            Self::Traverse_BasePage_ref(this, page);
        }
    }
}

impl HeapVisitor_HeapStatisticsCollector {
    #[inline]
    pub unsafe fn Traverse_BaseSpace_ref(this: *mut Self, space: *mut BaseSpace) {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::VisitLargePageSpaceImpl(this, LargePageSpace::From(space))
        } else {
            Self::VisitNormalPageSpaceImpl(this, NormalPageSpace::internal_From_BaseSpace_ref_23387(space))
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i_, BaseSpace::end(space).__i_) {
            Self::Traverse_BasePage_ref(this, page);
        }
    }
}

impl HeapVisitor_MarkingVerifierBase {
    #[inline]
    pub unsafe fn Traverse_BaseSpace_ref(this: *mut Self, space: *mut BaseSpace) {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::VisitLargePageSpaceImpl(this, LargePageSpace::From(space))
        } else {
            Self::VisitNormalPageSpaceImpl(this, NormalPageSpace::internal_From_BaseSpace_ref_23387(space))
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i_, BaseSpace::end(space).__i_) {
            Self::Traverse_BasePage_ref(this, page);
        }
    }
}

impl HeapVisitor_SequentialUnmarker {
    #[inline]
    pub unsafe fn Traverse_BaseSpace_ref(this: *mut Self, space: *mut BaseSpace) {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::VisitLargePageSpaceImpl(this, LargePageSpace::From(space))
        } else {
            Self::VisitNormalPageSpaceImpl(this, NormalPageSpace::internal_From_BaseSpace_ref_23387(space))
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i_, BaseSpace::end(space).__i_) {
            Self::Traverse_BasePage_ref(this, page);
        }
    }
}

impl HeapVisitor_LiveObjectsIterator {
    #[inline]
    pub unsafe fn Traverse_BaseSpace_ref(this: *mut Self, space: *mut BaseSpace) {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::VisitLargePageSpaceImpl(this, LargePageSpace::From(space))
        } else {
            Self::VisitNormalPageSpaceImpl(this, NormalPageSpace::internal_From_BaseSpace_ref_23387(space))
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i_, BaseSpace::end(space).__i_) {
            Self::Traverse_BasePage_ref(this, page);
        }
    }
}

impl HeapVisitor_PrePassIterator {
    #[inline]
    pub unsafe fn Traverse_BaseSpace_ref(this: *mut Self, space: *mut BaseSpace) {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::VisitLargePageSpaceImpl(this, LargePageSpace::From(space))
        } else {
            Self::VisitNormalPageSpaceImpl(this, NormalPageSpace::internal_From_BaseSpace_ref_23387(space))
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i_, BaseSpace::end(space).__i_) {
            Self::Traverse_BasePage_ref(this, page);
        }
    }
}

impl HeapVisitor_Resetter {
    #[inline]
    pub unsafe fn Traverse_BasePage_ref(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::VisitLargePageImpl(this, large_page) {
                return;
            }
            Self::VisitHeapObjectHeaderImpl(this, LargePage::ObjectHeader(large_page));
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::VisitNormalPageImpl(this, normal_page) {
                return;
            }
            let range_1: *mut NormalPage = normal_page;
            let mut begin_1 = NormalPage::begin(range_1);
            let end_1 = NormalPage::end(range_1);
            while NormalPage_IteratorImpl_HeapObjectHeader::op_ne(&raw const begin_1, end_1) {
                let header: *mut HeapObjectHeader =
                    NormalPage_IteratorImpl_HeapObjectHeader::op_deref(&raw mut begin_1);
                NormalPage_IteratorImpl_HeapObjectHeader::op_inc(&raw mut begin_1);
            }
        }
    }
}

impl HeapVisitor_YoungMarker {
    #[inline]
    pub unsafe fn Traverse_BasePage_ref(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::VisitLargePageImpl(this, large_page) {
                return;
            }
            Self::VisitHeapObjectHeaderImpl(this, LargePage::ObjectHeader(large_page));
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::VisitNormalPageImpl(this, normal_page) {
                return;
            }
            let range_1: *mut NormalPage = normal_page;
            let mut begin_1 = NormalPage::begin(range_1);
            let end_1 = NormalPage::end(range_1);
            while NormalPage_IteratorImpl_HeapObjectHeader::op_ne(&raw const begin_1, end_1) {
                let header: *mut HeapObjectHeader =
                    NormalPage_IteratorImpl_HeapObjectHeader::op_deref(&raw mut begin_1);
                NormalPage_IteratorImpl_HeapObjectHeader::op_inc(&raw mut begin_1);
            }
        }
    }
}

impl HeapVisitor_AgeTableResetter {
    #[inline]
    pub unsafe fn Traverse_BasePage_ref(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::VisitLargePageImpl(this, large_page) {
                return;
            }
            Self::VisitHeapObjectHeaderImpl(this, LargePage::ObjectHeader(large_page));
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::VisitNormalPageImpl(this, normal_page) {
                return;
            }
            let range_1: *mut NormalPage = normal_page;
            let mut begin_1 = NormalPage::begin(range_1);
            let end_1 = NormalPage::end(range_1);
            while NormalPage_IteratorImpl_HeapObjectHeader::op_ne(&raw const begin_1, end_1) {
                let header: *mut HeapObjectHeader =
                    NormalPage_IteratorImpl_HeapObjectHeader::op_deref(&raw mut begin_1);
                NormalPage_IteratorImpl_HeapObjectHeader::op_inc(&raw mut begin_1);
            }
        }
    }
}

impl HeapVisitor_CompressedSlotVisitor {
    #[inline]
    pub unsafe fn Traverse_BasePage_ref(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::VisitLargePageImpl(this, large_page) {
                return;
            }
            Self::VisitHeapObjectHeaderImpl(this, LargePage::ObjectHeader(large_page));
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::VisitNormalPageImpl(this, normal_page) {
                return;
            }
            let range_1: *mut NormalPage = normal_page;
            let mut begin_1 = NormalPage::begin(range_1);
            let end_1 = NormalPage::end(range_1);
            while NormalPage_IteratorImpl_HeapObjectHeader::op_ne(&raw const begin_1, end_1) {
                let header: *mut HeapObjectHeader =
                    NormalPage_IteratorImpl_HeapObjectHeader::op_deref(&raw mut begin_1);
                NormalPage_IteratorImpl_HeapObjectHeader::op_inc(&raw mut begin_1);
            }
        }
    }
}

impl HeapVisitor_ConcurrentSweepTask {
    #[inline]
    pub unsafe fn Traverse(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::VisitLargePageImpl(this, large_page) {
                return;
            }
            Self::VisitHeapObjectHeaderImpl(this, LargePage::ObjectHeader(large_page));
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::VisitNormalPageImpl(this, normal_page) {
                return;
            }
            let range_1: *mut NormalPage = normal_page;
            let mut begin_1 = NormalPage::begin(range_1);
            let end_1 = NormalPage::end(range_1);
            while NormalPage_IteratorImpl_HeapObjectHeader::op_ne(&raw const begin_1, end_1) {
                let header: *mut HeapObjectHeader =
                    NormalPage_IteratorImpl_HeapObjectHeader::op_deref(&raw mut begin_1);
                NormalPage_IteratorImpl_HeapObjectHeader::op_inc(&raw mut begin_1);
            }
        }
    }
}

impl HeapVisitor_MutatorThreadSweeper {
    #[inline]
    pub unsafe fn Traverse(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::VisitLargePageImpl(this, large_page) {
                return;
            }
            Self::VisitHeapObjectHeaderImpl(this, LargePage::ObjectHeader(large_page));
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::VisitNormalPageImpl(this, normal_page) {
                return;
            }
            let range_1: *mut NormalPage = normal_page;
            let mut begin_1 = NormalPage::begin(range_1);
            let end_1 = NormalPage::end(range_1);
            while NormalPage_IteratorImpl_HeapObjectHeader::op_ne(&raw const begin_1, end_1) {
                let header: *mut HeapObjectHeader =
                    NormalPage_IteratorImpl_HeapObjectHeader::op_deref(&raw mut begin_1);
                NormalPage_IteratorImpl_HeapObjectHeader::op_inc(&raw mut begin_1);
            }
        }
    }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn Traverse_BasePage_ref(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::VisitLargePageImpl(this, large_page) {
                return;
            }
            Self::VisitHeapObjectHeaderImpl(this, LargePage::ObjectHeader(large_page));
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::VisitNormalPageImpl(this, normal_page) {
                return;
            }
            let range_1: *mut NormalPage = normal_page;
            let mut begin_1 = NormalPage::begin(range_1);
            let end_1 = NormalPage::end(range_1);
            while NormalPage_IteratorImpl_HeapObjectHeader::op_ne(&raw const begin_1, end_1) {
                let header: *mut HeapObjectHeader =
                    NormalPage_IteratorImpl_HeapObjectHeader::op_deref(&raw mut begin_1);
                Self::VisitHeapObjectHeaderImpl(this, header);
                NormalPage_IteratorImpl_HeapObjectHeader::op_inc(&raw mut begin_1);
            }
        }
    }
}

impl HeapVisitor_PrepareForSweepVisitor {
    #[inline]
    pub unsafe fn Traverse_BasePage_ref(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::VisitLargePageImpl(this, large_page) {
                return;
            }
            Self::VisitHeapObjectHeaderImpl(this, LargePage::ObjectHeader(large_page));
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::VisitNormalPageImpl(this, normal_page) {
                return;
            }
            let range_1: *mut NormalPage = normal_page;
            let mut begin_1 = NormalPage::begin(range_1);
            let end_1 = NormalPage::end(range_1);
            while NormalPage_IteratorImpl_HeapObjectHeader::op_ne(&raw const begin_1, end_1) {
                let header: *mut HeapObjectHeader =
                    NormalPage_IteratorImpl_HeapObjectHeader::op_deref(&raw mut begin_1);
                NormalPage_IteratorImpl_HeapObjectHeader::op_inc(&raw mut begin_1);
            }
        }
    }
}

impl HeapVisitor_SlotRemover {
    #[inline]
    pub unsafe fn Traverse_BasePage_ref(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::VisitLargePageImpl(this, large_page) {
                return;
            }
            Self::VisitHeapObjectHeaderImpl(this, LargePage::ObjectHeader(large_page));
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::VisitNormalPageImpl(this, normal_page) {
                return;
            }
            let range_1: *mut NormalPage = normal_page;
            let mut begin_1 = NormalPage::begin(range_1);
            let end_1 = NormalPage::end(range_1);
            while NormalPage_IteratorImpl_HeapObjectHeader::op_ne(&raw const begin_1, end_1) {
                let header: *mut HeapObjectHeader =
                    NormalPage_IteratorImpl_HeapObjectHeader::op_deref(&raw mut begin_1);
                NormalPage_IteratorImpl_HeapObjectHeader::op_inc(&raw mut begin_1);
            }
        }
    }
}

impl HeapVisitor_HeapStatisticsCollector {
    #[inline]
    pub unsafe fn Traverse_BasePage_ref(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::VisitLargePageImpl(this, large_page) {
                return;
            }
            Self::VisitHeapObjectHeaderImpl(this, LargePage::ObjectHeader(large_page));
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::VisitNormalPageImpl(this, normal_page) {
                return;
            }
            let range_1: *mut NormalPage = normal_page;
            let mut begin_1 = NormalPage::begin(range_1);
            let end_1 = NormalPage::end(range_1);
            while NormalPage_IteratorImpl_HeapObjectHeader::op_ne(&raw const begin_1, end_1) {
                let header: *mut HeapObjectHeader =
                    NormalPage_IteratorImpl_HeapObjectHeader::op_deref(&raw mut begin_1);
                Self::VisitHeapObjectHeaderImpl(this, header);
                NormalPage_IteratorImpl_HeapObjectHeader::op_inc(&raw mut begin_1);
            }
        }
    }
}

impl HeapVisitor_MarkingVerifierBase {
    #[inline]
    pub unsafe fn Traverse_BasePage_ref(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::VisitLargePageImpl(this, large_page) {
                return;
            }
            Self::VisitHeapObjectHeaderImpl(this, LargePage::ObjectHeader(large_page));
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::VisitNormalPageImpl(this, normal_page) {
                return;
            }
            let range_1: *mut NormalPage = normal_page;
            let mut begin_1 = NormalPage::begin(range_1);
            let end_1 = NormalPage::end(range_1);
            while NormalPage_IteratorImpl_HeapObjectHeader::op_ne(&raw const begin_1, end_1) {
                let header: *mut HeapObjectHeader =
                    NormalPage_IteratorImpl_HeapObjectHeader::op_deref(&raw mut begin_1);
                Self::VisitHeapObjectHeaderImpl(this, header);
                NormalPage_IteratorImpl_HeapObjectHeader::op_inc(&raw mut begin_1);
            }
        }
    }
}

impl HeapVisitor_SequentialUnmarker {
    #[inline]
    pub unsafe fn Traverse_BasePage_ref(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::VisitLargePageImpl(this, large_page) {
                return;
            }
            Self::VisitHeapObjectHeaderImpl(this, LargePage::ObjectHeader(large_page));
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::VisitNormalPageImpl(this, normal_page) {
                return;
            }
            let range_1: *mut NormalPage = normal_page;
            let mut begin_1 = NormalPage::begin(range_1);
            let end_1 = NormalPage::end(range_1);
            while NormalPage_IteratorImpl_HeapObjectHeader::op_ne(&raw const begin_1, end_1) {
                let header: *mut HeapObjectHeader =
                    NormalPage_IteratorImpl_HeapObjectHeader::op_deref(&raw mut begin_1);
                Self::VisitHeapObjectHeaderImpl(this, header);
                NormalPage_IteratorImpl_HeapObjectHeader::op_inc(&raw mut begin_1);
            }
        }
    }
}

impl HeapVisitor_LiveObjectsIterator {
    #[inline]
    pub unsafe fn Traverse_BasePage_ref(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::VisitLargePageImpl(this, large_page) {
                return;
            }
            Self::VisitHeapObjectHeaderImpl(this, LargePage::ObjectHeader(large_page));
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::VisitNormalPageImpl(this, normal_page) {
                return;
            }
            let range_1: *mut NormalPage = normal_page;
            let mut begin_1 = NormalPage::begin(range_1);
            let end_1 = NormalPage::end(range_1);
            while NormalPage_IteratorImpl_HeapObjectHeader::op_ne(&raw const begin_1, end_1) {
                let header: *mut HeapObjectHeader =
                    NormalPage_IteratorImpl_HeapObjectHeader::op_deref(&raw mut begin_1);
                Self::VisitHeapObjectHeaderImpl(this, header);
                NormalPage_IteratorImpl_HeapObjectHeader::op_inc(&raw mut begin_1);
            }
        }
    }
}

impl HeapVisitor_PrePassIterator {
    #[inline]
    pub unsafe fn Traverse_BasePage_ref(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::internal_From_BasePage_ptr_458e0(page);
            if Self::VisitLargePageImpl(this, large_page) {
                return;
            }
            Self::VisitHeapObjectHeaderImpl(this, LargePage::ObjectHeader(large_page));
        } else {
            let normal_page = NormalPage::internal_From_BasePage_ptr_53d57(page);
            if Self::VisitNormalPageImpl(this, normal_page) {
                return;
            }
            let range_1: *mut NormalPage = normal_page;
            let mut begin_1 = NormalPage::begin(range_1);
            let end_1 = NormalPage::end(range_1);
            while NormalPage_IteratorImpl_HeapObjectHeader::op_ne(&raw const begin_1, end_1) {
                let header: *mut HeapObjectHeader =
                    NormalPage_IteratorImpl_HeapObjectHeader::op_deref(&raw mut begin_1);
                Self::VisitHeapObjectHeaderImpl(this, header);
                NormalPage_IteratorImpl_HeapObjectHeader::op_inc(&raw mut begin_1);
            }
        }
    }
}

impl HeapVisitor_Resetter {
    // Visitor functions return true if no deeper processing is required.
    // Users are supposed to override functions that need special treatment.
    #[inline]
    pub unsafe fn VisitHeap(this: *mut Self, p1: *mut RawHeap) -> bool { false }
}

impl HeapVisitor_YoungMarker {
    #[inline]
    pub unsafe fn VisitHeap(this: *mut Self, p1: *mut RawHeap) -> bool { false }
}

impl HeapVisitor_AgeTableResetter {
    #[inline]
    pub unsafe fn VisitHeap(this: *mut Self, p1: *mut RawHeap) -> bool { false }
}

impl HeapVisitor_CompressedSlotVisitor {
    #[inline]
    pub unsafe fn VisitHeap(this: *mut Self, p1: *mut RawHeap) -> bool { false }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn VisitHeap(this: *mut Self, p1: *mut RawHeap) -> bool { false }
}

impl HeapVisitor_PrepareForSweepVisitor {
    #[inline]
    pub unsafe fn VisitHeap(this: *mut Self, p1: *mut RawHeap) -> bool { false }
}

impl HeapVisitor_SlotRemover {
    #[inline]
    pub unsafe fn VisitHeap(this: *mut Self, p1: *mut RawHeap) -> bool { false }
}

impl HeapVisitor_HeapStatisticsCollector {
    #[inline]
    pub unsafe fn VisitHeap(this: *mut Self, p1: *mut RawHeap) -> bool { false }
}

impl HeapVisitor_MarkingVerifierBase {
    #[inline]
    pub unsafe fn VisitHeap(this: *mut Self, p1: *mut RawHeap) -> bool { false }
}

impl HeapVisitor_SequentialUnmarker {
    #[inline]
    pub unsafe fn VisitHeap(this: *mut Self, p1: *mut RawHeap) -> bool { false }
}

impl HeapVisitor_LiveObjectsIterator {
    #[inline]
    pub unsafe fn VisitHeap(this: *mut Self, p1: *mut RawHeap) -> bool { false }
}

impl HeapVisitor_PrePassIterator {
    #[inline]
    pub unsafe fn VisitHeap(this: *mut Self, p1: *mut RawHeap) -> bool { false }
}

impl HeapVisitor_YoungMarker {
    #[inline]
    pub unsafe fn VisitNormalPageSpace(this: *mut Self, p1: *mut NormalPageSpace) -> bool { false }
}

impl HeapVisitor_AgeTableResetter {
    #[inline]
    pub unsafe fn VisitNormalPageSpace(this: *mut Self, p1: *mut NormalPageSpace) -> bool { false }
}

impl HeapVisitor_CompressedSlotVisitor {
    #[inline]
    pub unsafe fn VisitNormalPageSpace(this: *mut Self, p1: *mut NormalPageSpace) -> bool { false }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn VisitNormalPageSpace(this: *mut Self, p1: *mut NormalPageSpace) -> bool { false }
}

impl HeapVisitor_SlotRemover {
    #[inline]
    pub unsafe fn VisitNormalPageSpace(this: *mut Self, p1: *mut NormalPageSpace) -> bool { false }
}

impl HeapVisitor_MarkingVerifierBase {
    #[inline]
    pub unsafe fn VisitNormalPageSpace(this: *mut Self, p1: *mut NormalPageSpace) -> bool { false }
}

impl HeapVisitor_SequentialUnmarker {
    #[inline]
    pub unsafe fn VisitNormalPageSpace(this: *mut Self, p1: *mut NormalPageSpace) -> bool { false }
}

impl HeapVisitor_LiveObjectsIterator {
    #[inline]
    pub unsafe fn VisitNormalPageSpace(this: *mut Self, p1: *mut NormalPageSpace) -> bool { false }
}

impl HeapVisitor_PrePassIterator {
    #[inline]
    pub unsafe fn VisitNormalPageSpace(this: *mut Self, p1: *mut NormalPageSpace) -> bool { false }
}

impl HeapVisitor_YoungMarker {
    #[inline]
    pub unsafe fn VisitLargePageSpace(this: *mut Self, p1: *mut LargePageSpace) -> bool { false }
}

impl HeapVisitor_AgeTableResetter {
    #[inline]
    pub unsafe fn VisitLargePageSpace(this: *mut Self, p1: *mut LargePageSpace) -> bool { false }
}

impl HeapVisitor_CompressedSlotVisitor {
    #[inline]
    pub unsafe fn VisitLargePageSpace(this: *mut Self, p1: *mut LargePageSpace) -> bool { false }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn VisitLargePageSpace(this: *mut Self, p1: *mut LargePageSpace) -> bool { false }
}

impl HeapVisitor_SlotRemover {
    #[inline]
    pub unsafe fn VisitLargePageSpace(this: *mut Self, p1: *mut LargePageSpace) -> bool { false }
}

impl HeapVisitor_MarkingVerifierBase {
    #[inline]
    pub unsafe fn VisitLargePageSpace(this: *mut Self, p1: *mut LargePageSpace) -> bool { false }
}

impl HeapVisitor_SequentialUnmarker {
    #[inline]
    pub unsafe fn VisitLargePageSpace(this: *mut Self, p1: *mut LargePageSpace) -> bool { false }
}

impl HeapVisitor_LiveObjectsIterator {
    #[inline]
    pub unsafe fn VisitLargePageSpace(this: *mut Self, p1: *mut LargePageSpace) -> bool { false }
}

impl HeapVisitor_PrePassIterator {
    #[inline]
    pub unsafe fn VisitLargePageSpace(this: *mut Self, p1: *mut LargePageSpace) -> bool { false }
}

impl HeapVisitor_Resetter {
    #[inline]
    pub unsafe fn VisitNormalPage(this: *mut Self, p1: *mut NormalPage) -> bool { false }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn VisitNormalPage(this: *mut Self, p1: *mut NormalPage) -> bool { false }
}

impl HeapVisitor_PrepareForSweepVisitor {
    #[inline]
    pub unsafe fn VisitNormalPage(this: *mut Self, p1: *mut NormalPage) -> bool { false }
}

impl HeapVisitor_LiveObjectsIterator {
    #[inline]
    pub unsafe fn VisitNormalPage(this: *mut Self, p1: *mut NormalPage) -> bool { false }
}

impl HeapVisitor_PrePassIterator {
    #[inline]
    pub unsafe fn VisitNormalPage(this: *mut Self, p1: *mut NormalPage) -> bool { false }
}

impl HeapVisitor_Resetter {
    #[inline]
    pub unsafe fn VisitLargePage(this: *mut Self, p1: *mut LargePage) -> bool { false }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn VisitLargePage(this: *mut Self, p1: *mut LargePage) -> bool { false }
}

impl HeapVisitor_PrepareForSweepVisitor {
    #[inline]
    pub unsafe fn VisitLargePage(this: *mut Self, p1: *mut LargePage) -> bool { false }
}

impl HeapVisitor_LiveObjectsIterator {
    #[inline]
    pub unsafe fn VisitLargePage(this: *mut Self, p1: *mut LargePage) -> bool { false }
}

impl HeapVisitor_PrePassIterator {
    #[inline]
    pub unsafe fn VisitLargePage(this: *mut Self, p1: *mut LargePage) -> bool { false }
}

impl HeapVisitor_Resetter {
    #[inline]
    pub unsafe fn VisitHeapObjectHeader(this: *mut Self, p1: *mut HeapObjectHeader) -> bool { false }
}

impl HeapVisitor_YoungMarker {
    #[inline]
    pub unsafe fn VisitHeapObjectHeader(this: *mut Self, p1: *mut HeapObjectHeader) -> bool { false }
}

impl HeapVisitor_AgeTableResetter {
    #[inline]
    pub unsafe fn VisitHeapObjectHeader(this: *mut Self, p1: *mut HeapObjectHeader) -> bool { false }
}

impl HeapVisitor_CompressedSlotVisitor {
    #[inline]
    pub unsafe fn VisitHeapObjectHeader(this: *mut Self, p1: *mut HeapObjectHeader) -> bool { false }
}

impl HeapVisitor_ConcurrentSweepTask {
    #[inline]
    pub unsafe fn VisitHeapObjectHeader(this: *mut Self, p1: *mut HeapObjectHeader) -> bool { false }
}

impl HeapVisitor_MutatorThreadSweeper {
    #[inline]
    pub unsafe fn VisitHeapObjectHeader(this: *mut Self, p1: *mut HeapObjectHeader) -> bool { false }
}

impl HeapVisitor_PrepareForSweepVisitor {
    #[inline]
    pub unsafe fn VisitHeapObjectHeader(this: *mut Self, p1: *mut HeapObjectHeader) -> bool { false }
}

impl HeapVisitor_SlotRemover {
    #[inline]
    pub unsafe fn VisitHeapObjectHeader(this: *mut Self, p1: *mut HeapObjectHeader) -> bool { false }
}

impl HeapVisitor_Resetter {
    #[inline]
    pub unsafe fn ToDerived(this: *mut Self) -> *mut ObjectAllocator_ResetLinearAllocationBuffers_Resetter {
        this as *mut ObjectAllocator_ResetLinearAllocationBuffers_Resetter
    }
}

impl HeapVisitor_YoungMarker {
    #[inline]
    pub unsafe fn ToDerived(this: *mut Self) -> *mut ObjectAllocator_MarkAllPagesAsYoung_YoungMarker {
        this as *mut ObjectAllocator_MarkAllPagesAsYoung_YoungMarker
    }
}

impl HeapVisitor_AgeTableResetter {
    #[inline]
    pub unsafe fn ToDerived(this: *mut Self) -> *mut AgeTableResetter { this as *mut AgeTableResetter }
}

impl HeapVisitor_CompressedSlotVisitor {
    #[inline]
    pub unsafe fn ToDerived(this: *mut Self) -> *mut CompressedSlotVisitor { this as *mut CompressedSlotVisitor }
}

impl HeapVisitor_ConcurrentSweepTask {
    #[inline]
    pub unsafe fn ToDerived(this: *mut Self) -> *mut ConcurrentSweepTask { this as *mut ConcurrentSweepTask }
}

impl HeapVisitor_MutatorThreadSweeper {
    #[inline]
    pub unsafe fn ToDerived(this: *mut Self) -> *mut MutatorThreadSweeper { this as *mut MutatorThreadSweeper }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn ToDerived(this: *mut Self) -> *mut ObjectSizeCounter { this as *mut ObjectSizeCounter }
}

impl HeapVisitor_PrepareForSweepVisitor {
    #[inline]
    pub unsafe fn ToDerived(this: *mut Self) -> *mut PrepareForSweepVisitor { this as *mut PrepareForSweepVisitor }
}

impl HeapVisitor_SlotRemover {
    #[inline]
    pub unsafe fn ToDerived(this: *mut Self) -> *mut SlotRemover { this as *mut SlotRemover }
}

impl HeapVisitor_HeapStatisticsCollector {
    #[inline]
    pub unsafe fn ToDerived(this: *mut Self) -> *mut HeapStatisticsCollector { this as *mut HeapStatisticsCollector }
}

impl HeapVisitor_MarkingVerifierBase {
    #[inline]
    pub unsafe fn ToDerived(this: *mut Self) -> *mut MarkingVerifierBase { this as *mut MarkingVerifierBase }
}

impl HeapVisitor_SequentialUnmarker {
    #[inline]
    pub unsafe fn ToDerived(this: *mut Self) -> *mut SequentialUnmarker { this as *mut SequentialUnmarker }
}

impl HeapVisitor_LiveObjectsIterator {
    #[inline]
    pub unsafe fn ToDerived(this: *mut Self) -> *mut LiveObjectsIterator { this as *mut LiveObjectsIterator }
}

impl HeapVisitor_PrePassIterator {
    #[inline]
    pub unsafe fn ToDerived(this: *mut Self) -> *mut PrePassIterator { this as *mut PrePassIterator }
}

impl HeapVisitor_Resetter {
    #[inline]
    pub unsafe fn VisitHeapImpl(this: *mut Self, heap: *mut RawHeap) -> bool {
        Self::VisitHeap(Self::ToDerived(this) as *mut Self, heap)
    }
}

impl HeapVisitor_YoungMarker {
    #[inline]
    pub unsafe fn VisitHeapImpl(this: *mut Self, heap: *mut RawHeap) -> bool {
        Self::VisitHeap(Self::ToDerived(this) as *mut Self, heap)
    }
}

impl HeapVisitor_AgeTableResetter {
    #[inline]
    pub unsafe fn VisitHeapImpl(this: *mut Self, heap: *mut RawHeap) -> bool {
        Self::VisitHeap(Self::ToDerived(this) as *mut Self, heap)
    }
}

impl HeapVisitor_CompressedSlotVisitor {
    #[inline]
    pub unsafe fn VisitHeapImpl(this: *mut Self, heap: *mut RawHeap) -> bool {
        Self::VisitHeap(Self::ToDerived(this) as *mut Self, heap)
    }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn VisitHeapImpl(this: *mut Self, heap: *mut RawHeap) -> bool {
        Self::VisitHeap(Self::ToDerived(this) as *mut Self, heap)
    }
}

impl HeapVisitor_PrepareForSweepVisitor {
    #[inline]
    pub unsafe fn VisitHeapImpl(this: *mut Self, heap: *mut RawHeap) -> bool {
        Self::VisitHeap(Self::ToDerived(this) as *mut Self, heap)
    }
}

impl HeapVisitor_SlotRemover {
    #[inline]
    pub unsafe fn VisitHeapImpl(this: *mut Self, heap: *mut RawHeap) -> bool {
        Self::VisitHeap(Self::ToDerived(this) as *mut Self, heap)
    }
}

impl HeapVisitor_HeapStatisticsCollector {
    #[inline]
    pub unsafe fn VisitHeapImpl(this: *mut Self, heap: *mut RawHeap) -> bool {
        Self::VisitHeap(Self::ToDerived(this) as *mut Self, heap)
    }
}

impl HeapVisitor_MarkingVerifierBase {
    #[inline]
    pub unsafe fn VisitHeapImpl(this: *mut Self, heap: *mut RawHeap) -> bool {
        Self::VisitHeap(Self::ToDerived(this) as *mut Self, heap)
    }
}

impl HeapVisitor_SequentialUnmarker {
    #[inline]
    pub unsafe fn VisitHeapImpl(this: *mut Self, heap: *mut RawHeap) -> bool {
        Self::VisitHeap(Self::ToDerived(this) as *mut Self, heap)
    }
}

impl HeapVisitor_LiveObjectsIterator {
    #[inline]
    pub unsafe fn VisitHeapImpl(this: *mut Self, heap: *mut RawHeap) -> bool {
        Self::VisitHeap(Self::ToDerived(this) as *mut Self, heap)
    }
}

impl HeapVisitor_PrePassIterator {
    #[inline]
    pub unsafe fn VisitHeapImpl(this: *mut Self, heap: *mut RawHeap) -> bool {
        Self::VisitHeap(Self::ToDerived(this) as *mut Self, heap)
    }
}

impl HeapVisitor_Resetter {
    #[inline]
    pub unsafe fn VisitNormalPageSpaceImpl(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        ObjectAllocator_ResetLinearAllocationBuffers_Resetter::VisitNormalPageSpace(Self::ToDerived(this), space)
    }
}

impl HeapVisitor_YoungMarker {
    #[inline]
    pub unsafe fn VisitNormalPageSpaceImpl(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        Self::VisitNormalPageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_AgeTableResetter {
    #[inline]
    pub unsafe fn VisitNormalPageSpaceImpl(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        Self::VisitNormalPageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_CompressedSlotVisitor {
    #[inline]
    pub unsafe fn VisitNormalPageSpaceImpl(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        Self::VisitNormalPageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn VisitNormalPageSpaceImpl(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        Self::VisitNormalPageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_PrepareForSweepVisitor {
    #[inline]
    pub unsafe fn VisitNormalPageSpaceImpl(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        PrepareForSweepVisitor::VisitNormalPageSpace(Self::ToDerived(this), space)
    }
}

impl HeapVisitor_SlotRemover {
    #[inline]
    pub unsafe fn VisitNormalPageSpaceImpl(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        Self::VisitNormalPageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_HeapStatisticsCollector {
    #[inline]
    pub unsafe fn VisitNormalPageSpaceImpl(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        HeapStatisticsCollector::VisitNormalPageSpace(Self::ToDerived(this), space)
    }
}

impl HeapVisitor_MarkingVerifierBase {
    #[inline]
    pub unsafe fn VisitNormalPageSpaceImpl(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        Self::VisitNormalPageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_SequentialUnmarker {
    #[inline]
    pub unsafe fn VisitNormalPageSpaceImpl(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        Self::VisitNormalPageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_LiveObjectsIterator {
    #[inline]
    pub unsafe fn VisitNormalPageSpaceImpl(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        Self::VisitNormalPageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_PrePassIterator {
    #[inline]
    pub unsafe fn VisitNormalPageSpaceImpl(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        Self::VisitNormalPageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_Resetter {
    #[inline]
    pub unsafe fn VisitLargePageSpaceImpl(this: *mut Self, space: *mut LargePageSpace) -> bool {
        ObjectAllocator_ResetLinearAllocationBuffers_Resetter::VisitLargePageSpace(Self::ToDerived(this), space)
    }
}

impl HeapVisitor_YoungMarker {
    #[inline]
    pub unsafe fn VisitLargePageSpaceImpl(this: *mut Self, space: *mut LargePageSpace) -> bool {
        Self::VisitLargePageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_AgeTableResetter {
    #[inline]
    pub unsafe fn VisitLargePageSpaceImpl(this: *mut Self, space: *mut LargePageSpace) -> bool {
        Self::VisitLargePageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_CompressedSlotVisitor {
    #[inline]
    pub unsafe fn VisitLargePageSpaceImpl(this: *mut Self, space: *mut LargePageSpace) -> bool {
        Self::VisitLargePageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn VisitLargePageSpaceImpl(this: *mut Self, space: *mut LargePageSpace) -> bool {
        Self::VisitLargePageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_PrepareForSweepVisitor {
    #[inline]
    pub unsafe fn VisitLargePageSpaceImpl(this: *mut Self, space: *mut LargePageSpace) -> bool {
        PrepareForSweepVisitor::VisitLargePageSpace(Self::ToDerived(this), space)
    }
}

impl HeapVisitor_SlotRemover {
    #[inline]
    pub unsafe fn VisitLargePageSpaceImpl(this: *mut Self, space: *mut LargePageSpace) -> bool {
        Self::VisitLargePageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_HeapStatisticsCollector {
    #[inline]
    pub unsafe fn VisitLargePageSpaceImpl(this: *mut Self, space: *mut LargePageSpace) -> bool {
        HeapStatisticsCollector::VisitLargePageSpace(Self::ToDerived(this), space)
    }
}

impl HeapVisitor_MarkingVerifierBase {
    #[inline]
    pub unsafe fn VisitLargePageSpaceImpl(this: *mut Self, space: *mut LargePageSpace) -> bool {
        Self::VisitLargePageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_SequentialUnmarker {
    #[inline]
    pub unsafe fn VisitLargePageSpaceImpl(this: *mut Self, space: *mut LargePageSpace) -> bool {
        Self::VisitLargePageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_LiveObjectsIterator {
    #[inline]
    pub unsafe fn VisitLargePageSpaceImpl(this: *mut Self, space: *mut LargePageSpace) -> bool {
        Self::VisitLargePageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_PrePassIterator {
    #[inline]
    pub unsafe fn VisitLargePageSpaceImpl(this: *mut Self, space: *mut LargePageSpace) -> bool {
        Self::VisitLargePageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_Resetter {
    #[inline]
    pub unsafe fn VisitNormalPageImpl(this: *mut Self, page: *mut NormalPage) -> bool {
        Self::VisitNormalPage(Self::ToDerived(this) as *mut Self, page)
    }
}

impl HeapVisitor_YoungMarker {
    #[inline]
    pub unsafe fn VisitNormalPageImpl(this: *mut Self, page: *mut NormalPage) -> bool {
        ObjectAllocator_MarkAllPagesAsYoung_YoungMarker::VisitNormalPage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor_AgeTableResetter {
    #[inline]
    pub unsafe fn VisitNormalPageImpl(this: *mut Self, page: *mut NormalPage) -> bool {
        AgeTableResetter::VisitNormalPage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor_CompressedSlotVisitor {
    #[inline]
    pub unsafe fn VisitNormalPageImpl(this: *mut Self, page: *mut NormalPage) -> bool {
        CompressedSlotVisitor::VisitNormalPage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor_ConcurrentSweepTask {
    #[inline]
    pub unsafe fn VisitNormalPageImpl(this: *mut Self, page: *mut NormalPage) -> bool {
        ConcurrentSweepTask::VisitNormalPage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor_MutatorThreadSweeper {
    #[inline]
    pub unsafe fn VisitNormalPageImpl(this: *mut Self, page: *mut NormalPage) -> bool {
        MutatorThreadSweeper::VisitNormalPage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn VisitNormalPageImpl(this: *mut Self, page: *mut NormalPage) -> bool {
        Self::VisitNormalPage(Self::ToDerived(this) as *mut Self, page)
    }
}

impl HeapVisitor_PrepareForSweepVisitor {
    #[inline]
    pub unsafe fn VisitNormalPageImpl(this: *mut Self, page: *mut NormalPage) -> bool {
        Self::VisitNormalPage(Self::ToDerived(this) as *mut Self, page)
    }
}

impl HeapVisitor_SlotRemover {
    #[inline]
    pub unsafe fn VisitNormalPageImpl(this: *mut Self, page: *mut NormalPage) -> bool {
        SlotRemover::VisitNormalPage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor_HeapStatisticsCollector {
    #[inline]
    pub unsafe fn VisitNormalPageImpl(this: *mut Self, page: *mut NormalPage) -> bool {
        HeapStatisticsCollector::VisitNormalPage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor_MarkingVerifierBase {
    #[inline]
    pub unsafe fn VisitNormalPageImpl(this: *mut Self, page: *mut NormalPage) -> bool {
        MarkingVerifierBase::VisitNormalPage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor_SequentialUnmarker {
    #[inline]
    pub unsafe fn VisitNormalPageImpl(this: *mut Self, page: *mut NormalPage) -> bool {
        SequentialUnmarker::VisitNormalPage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor_LiveObjectsIterator {
    #[inline]
    pub unsafe fn VisitNormalPageImpl(this: *mut Self, page: *mut NormalPage) -> bool {
        Self::VisitNormalPage(Self::ToDerived(this) as *mut Self, page)
    }
}

impl HeapVisitor_PrePassIterator {
    #[inline]
    pub unsafe fn VisitNormalPageImpl(this: *mut Self, page: *mut NormalPage) -> bool {
        Self::VisitNormalPage(Self::ToDerived(this) as *mut Self, page)
    }
}

impl HeapVisitor_Resetter {
    #[inline]
    pub unsafe fn VisitLargePageImpl(this: *mut Self, page: *mut LargePage) -> bool {
        Self::VisitLargePage(Self::ToDerived(this) as *mut Self, page)
    }
}

impl HeapVisitor_YoungMarker {
    #[inline]
    pub unsafe fn VisitLargePageImpl(this: *mut Self, page: *mut LargePage) -> bool {
        ObjectAllocator_MarkAllPagesAsYoung_YoungMarker::VisitLargePage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor_AgeTableResetter {
    #[inline]
    pub unsafe fn VisitLargePageImpl(this: *mut Self, page: *mut LargePage) -> bool {
        AgeTableResetter::VisitLargePage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor_CompressedSlotVisitor {
    #[inline]
    pub unsafe fn VisitLargePageImpl(this: *mut Self, page: *mut LargePage) -> bool {
        CompressedSlotVisitor::VisitLargePage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor_ConcurrentSweepTask {
    #[inline]
    pub unsafe fn VisitLargePageImpl(this: *mut Self, page: *mut LargePage) -> bool {
        ConcurrentSweepTask::VisitLargePage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor_MutatorThreadSweeper {
    #[inline]
    pub unsafe fn VisitLargePageImpl(this: *mut Self, page: *mut LargePage) -> bool {
        MutatorThreadSweeper::VisitLargePage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn VisitLargePageImpl(this: *mut Self, page: *mut LargePage) -> bool {
        Self::VisitLargePage(Self::ToDerived(this) as *mut Self, page)
    }
}

impl HeapVisitor_PrepareForSweepVisitor {
    #[inline]
    pub unsafe fn VisitLargePageImpl(this: *mut Self, page: *mut LargePage) -> bool {
        Self::VisitLargePage(Self::ToDerived(this) as *mut Self, page)
    }
}

impl HeapVisitor_SlotRemover {
    #[inline]
    pub unsafe fn VisitLargePageImpl(this: *mut Self, page: *mut LargePage) -> bool {
        SlotRemover::VisitLargePage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor_HeapStatisticsCollector {
    #[inline]
    pub unsafe fn VisitLargePageImpl(this: *mut Self, page: *mut LargePage) -> bool {
        HeapStatisticsCollector::VisitLargePage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor_MarkingVerifierBase {
    #[inline]
    pub unsafe fn VisitLargePageImpl(this: *mut Self, page: *mut LargePage) -> bool {
        MarkingVerifierBase::VisitLargePage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor_SequentialUnmarker {
    #[inline]
    pub unsafe fn VisitLargePageImpl(this: *mut Self, page: *mut LargePage) -> bool {
        SequentialUnmarker::VisitLargePage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor_LiveObjectsIterator {
    #[inline]
    pub unsafe fn VisitLargePageImpl(this: *mut Self, page: *mut LargePage) -> bool {
        Self::VisitLargePage(Self::ToDerived(this) as *mut Self, page)
    }
}

impl HeapVisitor_PrePassIterator {
    #[inline]
    pub unsafe fn VisitLargePageImpl(this: *mut Self, page: *mut LargePage) -> bool {
        Self::VisitLargePage(Self::ToDerived(this) as *mut Self, page)
    }
}

impl HeapVisitor_Resetter {
    #[inline]
    pub unsafe fn VisitHeapObjectHeaderImpl(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        Self::VisitHeapObjectHeader(Self::ToDerived(this) as *mut Self, header)
    }
}

impl HeapVisitor_YoungMarker {
    #[inline]
    pub unsafe fn VisitHeapObjectHeaderImpl(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        Self::VisitHeapObjectHeader(Self::ToDerived(this) as *mut Self, header)
    }
}

impl HeapVisitor_AgeTableResetter {
    #[inline]
    pub unsafe fn VisitHeapObjectHeaderImpl(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        Self::VisitHeapObjectHeader(Self::ToDerived(this) as *mut Self, header)
    }
}

impl HeapVisitor_CompressedSlotVisitor {
    #[inline]
    pub unsafe fn VisitHeapObjectHeaderImpl(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        Self::VisitHeapObjectHeader(Self::ToDerived(this) as *mut Self, header)
    }
}

impl HeapVisitor_ConcurrentSweepTask {
    #[inline]
    pub unsafe fn VisitHeapObjectHeaderImpl(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        Self::VisitHeapObjectHeader(Self::ToDerived(this) as *mut Self, header)
    }
}

impl HeapVisitor_MutatorThreadSweeper {
    #[inline]
    pub unsafe fn VisitHeapObjectHeaderImpl(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        Self::VisitHeapObjectHeader(Self::ToDerived(this) as *mut Self, header)
    }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn VisitHeapObjectHeaderImpl(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        ObjectSizeCounter::VisitHeapObjectHeader(Self::ToDerived(this), header)
    }
}

impl HeapVisitor_PrepareForSweepVisitor {
    #[inline]
    pub unsafe fn VisitHeapObjectHeaderImpl(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        Self::VisitHeapObjectHeader(Self::ToDerived(this) as *mut Self, header)
    }
}

impl HeapVisitor_SlotRemover {
    #[inline]
    pub unsafe fn VisitHeapObjectHeaderImpl(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        Self::VisitHeapObjectHeader(Self::ToDerived(this) as *mut Self, header)
    }
}

impl HeapVisitor_HeapStatisticsCollector {
    #[inline]
    pub unsafe fn VisitHeapObjectHeaderImpl(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        HeapStatisticsCollector::VisitHeapObjectHeader(Self::ToDerived(this), header)
    }
}

impl HeapVisitor_MarkingVerifierBase {
    #[inline]
    pub unsafe fn VisitHeapObjectHeaderImpl(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        MarkingVerifierBase::VisitHeapObjectHeader(Self::ToDerived(this), header)
    }
}

impl HeapVisitor_SequentialUnmarker {
    #[inline]
    pub unsafe fn VisitHeapObjectHeaderImpl(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        SequentialUnmarker::VisitHeapObjectHeader(Self::ToDerived(this), header)
    }
}

impl HeapVisitor_LiveObjectsIterator {
    #[inline]
    pub unsafe fn VisitHeapObjectHeaderImpl(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        LiveObjectsIterator::VisitHeapObjectHeader(Self::ToDerived(this), header)
    }
}

impl HeapVisitor_PrePassIterator {
    #[inline]
    pub unsafe fn VisitHeapObjectHeaderImpl(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        PrePassIterator::VisitHeapObjectHeader(Self::ToDerived(this), header)
    }
}
