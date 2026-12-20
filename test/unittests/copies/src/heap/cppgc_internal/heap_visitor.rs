// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-visitor.h

use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{
    BasePage, LargePage, NormalPage, NormalPage_IteratorImpl_HeapObjectHeader,
};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LargePageSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::RememberedSetExtractor;
use crate::test_::unittests::heap::cppgc::workloads_unittest::ObjectSizeCounter;

// Visitor for heap, which also implements the accept (traverse) interface.
// Implements preorder traversal of the heap. The order of traversal is defined.
// Implemented as a CRTP visitor to avoid virtual calls and support better
// inlining.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapVisitor_ObjectSizeCounter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapVisitor_RememberedSetExtractor {
    pub _empty: u8,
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

impl HeapVisitor_RememberedSetExtractor {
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

impl HeapVisitor_RememberedSetExtractor {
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

impl HeapVisitor_RememberedSetExtractor {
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

impl HeapVisitor_ObjectSizeCounter {
    // Visitor functions return true if no deeper processing is required.
    // Users are supposed to override functions that need special treatment.
    #[inline]
    pub unsafe fn VisitHeap(this: *mut Self, p1: *mut RawHeap) -> bool { false }
}

impl HeapVisitor_RememberedSetExtractor {
    #[inline]
    pub unsafe fn VisitHeap(this: *mut Self, p1: *mut RawHeap) -> bool { false }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn VisitNormalPageSpace(this: *mut Self, p1: *mut NormalPageSpace) -> bool { false }
}

impl HeapVisitor_RememberedSetExtractor {
    #[inline]
    pub unsafe fn VisitNormalPageSpace(this: *mut Self, p1: *mut NormalPageSpace) -> bool { false }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn VisitLargePageSpace(this: *mut Self, p1: *mut LargePageSpace) -> bool { false }
}

impl HeapVisitor_RememberedSetExtractor {
    #[inline]
    pub unsafe fn VisitLargePageSpace(this: *mut Self, p1: *mut LargePageSpace) -> bool { false }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn VisitNormalPage(this: *mut Self, p1: *mut NormalPage) -> bool { false }

    #[inline]
    pub unsafe fn VisitLargePage(this: *mut Self, p1: *mut LargePage) -> bool { false }
}

impl HeapVisitor_RememberedSetExtractor {
    #[inline]
    pub unsafe fn VisitHeapObjectHeader(this: *mut Self, p1: *mut HeapObjectHeader) -> bool { false }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn ToDerived(this: *mut Self) -> *mut ObjectSizeCounter { this as *mut ObjectSizeCounter }
}

impl HeapVisitor_RememberedSetExtractor {
    #[inline]
    pub unsafe fn ToDerived(this: *mut Self) -> *mut RememberedSetExtractor { this as *mut RememberedSetExtractor }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn VisitHeapImpl(this: *mut Self, heap: *mut RawHeap) -> bool {
        Self::VisitHeap(Self::ToDerived(this) as *mut Self, heap)
    }
}

impl HeapVisitor_RememberedSetExtractor {
    #[inline]
    pub unsafe fn VisitHeapImpl(this: *mut Self, heap: *mut RawHeap) -> bool {
        Self::VisitHeap(Self::ToDerived(this) as *mut Self, heap)
    }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn VisitNormalPageSpaceImpl(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        Self::VisitNormalPageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_RememberedSetExtractor {
    #[inline]
    pub unsafe fn VisitNormalPageSpaceImpl(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        Self::VisitNormalPageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn VisitLargePageSpaceImpl(this: *mut Self, space: *mut LargePageSpace) -> bool {
        Self::VisitLargePageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_RememberedSetExtractor {
    #[inline]
    pub unsafe fn VisitLargePageSpaceImpl(this: *mut Self, space: *mut LargePageSpace) -> bool {
        Self::VisitLargePageSpace(Self::ToDerived(this) as *mut Self, space)
    }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn VisitNormalPageImpl(this: *mut Self, page: *mut NormalPage) -> bool {
        Self::VisitNormalPage(Self::ToDerived(this) as *mut Self, page)
    }
}

impl HeapVisitor_RememberedSetExtractor {
    #[inline]
    pub unsafe fn VisitNormalPageImpl(this: *mut Self, page: *mut NormalPage) -> bool {
        RememberedSetExtractor::VisitNormalPage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn VisitLargePageImpl(this: *mut Self, page: *mut LargePage) -> bool {
        Self::VisitLargePage(Self::ToDerived(this) as *mut Self, page)
    }
}

impl HeapVisitor_RememberedSetExtractor {
    #[inline]
    pub unsafe fn VisitLargePageImpl(this: *mut Self, page: *mut LargePage) -> bool {
        RememberedSetExtractor::VisitLargePage(Self::ToDerived(this), page)
    }
}

impl HeapVisitor_ObjectSizeCounter {
    #[inline]
    pub unsafe fn VisitHeapObjectHeaderImpl(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        ObjectSizeCounter::VisitHeapObjectHeader(Self::ToDerived(this), header)
    }
}

impl HeapVisitor_RememberedSetExtractor {
    #[inline]
    pub unsafe fn VisitHeapObjectHeaderImpl(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        Self::VisitHeapObjectHeader(Self::ToDerived(this) as *mut Self, header)
    }
}
