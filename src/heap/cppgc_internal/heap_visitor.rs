// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-visitor.h

use crate::src::heap::cppgc_internal::heap_base;
use crate::src::heap::cppgc_internal::heap_base::{
    AgeTableResetter, VisitHeapObjectHeader, VisitLargePage, VisitNormalPage,
};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage, NormalPageIteratorImpl};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LargePageSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::heap_statistics_collector::{
    HeapStatisticsCollector, VisitLargePageSpace, VisitNormalPageSpace,
};
use crate::src::heap::cppgc_internal::marking_verifier::MarkingVerifierBase;
use crate::src::heap::cppgc_internal::object_allocator::{ResetLinearAllocationBuffersResetter, YoungMarker};
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::remembered_set::{CompressedSlotVisitor, SlotRemover};
use crate::src::heap::cppgc_internal::sweeper::PrepareForSweepVisitor;
use crate::src::heap::cppgc_internal::unmarker::SequentialUnmarker;
use crate::src::heap::cppgc_js::cpp_snapshot::{LiveObjectsIterator, PrePassIterator};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::RememberedSetExtractor;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::workloads_unittest::ObjectSizeCounter;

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

impl<Derived: Copy> HeapVisitor<Derived> {
    #[inline]
    pub unsafe fn traverse(this: *mut Self, heap: *mut RawHeap)
    where
        Self: Traverse,
    {
        if Self::visit_heap_impl(this, heap) {
            return;
        }
        for space in rt::each(RawHeap::begin(heap).__i, RawHeap::end(heap).__i) {
            <Self as Traverse>::traverse(this, (*space).get());
        }
    }

    #[inline]
    pub unsafe fn traverse_base_space_base_space(this: *mut Self, space: *mut BaseSpace)
    where
        Derived: VisitLargePageSpace + VisitNormalPageSpace,
    {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::visit_large_page_space_impl_2(this, LargePageSpace::from(space))
        } else {
            Self::visit_normal_page_space_impl_2(this, NormalPageSpace::from(space))
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i, BaseSpace::end(space).__i) {
            Self::traverse_base_page_2(this, page);
        }
    }

    #[inline]
    pub unsafe fn traverse_base_space(this: *mut Self, space: *mut BaseSpace)
    where
        Derived: VisitLargePage + VisitNormalPage,
    {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::visit_large_page_space_impl(this, LargePageSpace::from(space))
        } else {
            Self::visit_normal_page_space_impl(this, NormalPageSpace::from(space))
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i, BaseSpace::end(space).__i) {
            Self::traverse_base_page(this, page);
        }
    }

    #[inline]
    pub unsafe fn traverse_base_space_base_space_2(this: *mut Self, space: *mut BaseSpace)
    where
        Derived: VisitHeapObjectHeader,
    {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::visit_large_page_space_impl(this, LargePageSpace::from(space))
        } else {
            Self::visit_normal_page_space_impl(this, NormalPageSpace::from(space))
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i, BaseSpace::end(space).__i) {
            Self::traverse_base_page_3(this, page);
        }
    }

    #[inline]
    pub unsafe fn traverse_base_space_base_space_3(this: *mut Self, space: *mut BaseSpace)
    where
        Derived: VisitLargePage + VisitHeapObjectHeader + VisitNormalPage,
    {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::visit_large_page_space_impl(this, LargePageSpace::from(space))
        } else {
            Self::visit_normal_page_space_impl(this, NormalPageSpace::from(space))
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i, BaseSpace::end(space).__i) {
            Self::traverse_base_page_4(this, page);
        }
    }

    #[inline]
    pub unsafe fn traverse_base_page_2(this: *mut Self, page: *mut BasePage) {
        if BasePage::is_large(page) {
            let large_page = LargePage::from(page);
            if Self::visit_large_page_impl_2(this, large_page) {
                return;
            }
            Self::visit_heap_object_header_impl_2(this, LargePage::object_header(large_page));
        } else {
            let normal_page = NormalPage::from(page);
            if Self::visit_normal_page_impl_2(this, normal_page) {
                return;
            }
            let mut begin = NormalPage::begin(normal_page);
            let end = NormalPage::end(normal_page);
            while NormalPageIteratorImpl::<*mut HeapObjectHeader>::ne(&raw const begin, end) {
                NormalPageIteratorImpl::<*mut HeapObjectHeader>::inc(&raw mut begin);
            }
        }
    }

    #[inline]
    pub unsafe fn traverse_base_page(this: *mut Self, page: *mut BasePage)
    where
        Derived: VisitLargePage + VisitNormalPage,
    {
        if BasePage::is_large(page) {
            let large_page = LargePage::from(page);
            if Self::visit_large_page_impl(this, large_page) {
                return;
            }
            Self::visit_heap_object_header_impl_2(this, LargePage::object_header(large_page));
        } else {
            let normal_page = NormalPage::from(page);
            if Self::visit_normal_page_impl(this, normal_page) {
                return;
            }
            let mut begin = NormalPage::begin(normal_page);
            let end = NormalPage::end(normal_page);
            while NormalPageIteratorImpl::<*mut HeapObjectHeader>::ne(&raw const begin, end) {
                NormalPageIteratorImpl::<*mut HeapObjectHeader>::inc(&raw mut begin);
            }
        }
    }

    #[inline]
    pub unsafe fn traverse_base_page_3(this: *mut Self, page: *mut BasePage)
    where
        Derived: VisitHeapObjectHeader,
    {
        if BasePage::is_large(page) {
            let large_page = LargePage::from(page);
            if Self::visit_large_page_impl_2(this, large_page) {
                return;
            }
            Self::visit_heap_object_header_impl(this, LargePage::object_header(large_page));
        } else {
            let normal_page = NormalPage::from(page);
            if Self::visit_normal_page_impl_2(this, normal_page) {
                return;
            }
            let mut begin = NormalPage::begin(normal_page);
            let end = NormalPage::end(normal_page);
            while NormalPageIteratorImpl::<*mut HeapObjectHeader>::ne(&raw const begin, end) {
                let header = NormalPageIteratorImpl::<*mut HeapObjectHeader>::deref(&raw mut begin);
                Self::visit_heap_object_header_impl(this, header);
                NormalPageIteratorImpl::<*mut HeapObjectHeader>::inc(&raw mut begin);
            }
        }
    }

    #[inline]
    pub unsafe fn traverse_base_page_4(this: *mut Self, page: *mut BasePage)
    where
        Derived: VisitLargePage + VisitHeapObjectHeader + VisitNormalPage,
    {
        if BasePage::is_large(page) {
            let large_page = LargePage::from(page);
            if Self::visit_large_page_impl(this, large_page) {
                return;
            }
            Self::visit_heap_object_header_impl(this, LargePage::object_header(large_page));
        } else {
            let normal_page = NormalPage::from(page);
            if Self::visit_normal_page_impl(this, normal_page) {
                return;
            }
            let mut begin = NormalPage::begin(normal_page);
            let end = NormalPage::end(normal_page);
            while NormalPageIteratorImpl::<*mut HeapObjectHeader>::ne(&raw const begin, end) {
                let header = NormalPageIteratorImpl::<*mut HeapObjectHeader>::deref(&raw mut begin);
                Self::visit_heap_object_header_impl(this, header);
                NormalPageIteratorImpl::<*mut HeapObjectHeader>::inc(&raw mut begin);
            }
        }
    }

    /// Visitor functions return true if no deeper processing is required.
    /// Users are supposed to override functions that need special treatment.
    #[inline]
    pub unsafe fn visit_heap(this: *mut Self, p1: *mut RawHeap) -> bool { false }

    #[inline]
    pub unsafe fn visit_normal_page_space(this: *mut Self, p1: *mut NormalPageSpace) -> bool { false }

    #[inline]
    pub unsafe fn visit_large_page_space(this: *mut Self, p1: *mut LargePageSpace) -> bool { false }

    #[inline]
    pub unsafe fn visit_normal_page(this: *mut Self, p1: *mut NormalPage) -> bool { false }

    #[inline]
    pub unsafe fn visit_large_page(this: *mut Self, p1: *mut LargePage) -> bool { false }

    #[inline]
    pub unsafe fn visit_heap_object_header(this: *mut Self, p1: *mut HeapObjectHeader) -> bool { false }

    #[inline]
    pub unsafe fn to_derived(this: *mut Self) -> *mut Derived { this as *mut Derived }

    #[inline]
    pub unsafe fn visit_heap_impl(this: *mut Self, heap: *mut RawHeap) -> bool {
        Self::visit_heap(Self::to_derived(this) as *mut Self, heap)
    }

    #[inline]
    pub unsafe fn visit_normal_page_space_impl_2(this: *mut Self, space: *mut NormalPageSpace) -> bool
    where
        Derived: VisitNormalPageSpace,
    {
        <Derived as VisitNormalPageSpace>::visit_normal_page_space(Self::to_derived(this), space)
    }

    #[inline]
    pub unsafe fn visit_normal_page_space_impl(this: *mut Self, space: *mut NormalPageSpace) -> bool {
        Self::visit_normal_page_space(Self::to_derived(this) as *mut Self, space)
    }

    #[inline]
    pub unsafe fn visit_large_page_space_impl_2(this: *mut Self, space: *mut LargePageSpace) -> bool
    where
        Derived: VisitLargePageSpace,
    {
        <Derived as VisitLargePageSpace>::visit_large_page_space(Self::to_derived(this), space)
    }

    #[inline]
    pub unsafe fn visit_large_page_space_impl(this: *mut Self, space: *mut LargePageSpace) -> bool {
        Self::visit_large_page_space(Self::to_derived(this) as *mut Self, space)
    }

    #[inline]
    pub unsafe fn visit_normal_page_impl_2(this: *mut Self, page: *mut NormalPage) -> bool {
        Self::visit_normal_page(Self::to_derived(this) as *mut Self, page)
    }

    #[inline]
    pub unsafe fn visit_normal_page_impl(this: *mut Self, page: *mut NormalPage) -> bool
    where
        Derived: VisitNormalPage,
    {
        <Derived as VisitNormalPage>::visit_normal_page(Self::to_derived(this), page)
    }

    #[inline]
    pub unsafe fn visit_large_page_impl_2(this: *mut Self, page: *mut LargePage) -> bool {
        Self::visit_large_page(Self::to_derived(this) as *mut Self, page)
    }

    #[inline]
    pub unsafe fn visit_large_page_impl(this: *mut Self, page: *mut LargePage) -> bool
    where
        Derived: VisitLargePage,
    {
        <Derived as VisitLargePage>::visit_large_page(Self::to_derived(this), page)
    }

    #[inline]
    pub unsafe fn visit_heap_object_header_impl_2(this: *mut Self, header: *mut HeapObjectHeader) -> bool {
        Self::visit_heap_object_header(Self::to_derived(this) as *mut Self, header)
    }

    #[inline]
    pub unsafe fn visit_heap_object_header_impl(this: *mut Self, header: *mut HeapObjectHeader) -> bool
    where
        Derived: VisitHeapObjectHeader,
    {
        <Derived as VisitHeapObjectHeader>::visit_heap_object_header(Self::to_derived(this), header)
    }
}

impl HeapVisitor<HeapStatisticsCollector> {
    #[inline]
    pub unsafe fn traverse_base_space_heap_statistics_collector(this: *mut Self, space: *mut BaseSpace) {
        let is_stopped: bool = if BaseSpace::is_large(space) {
            Self::visit_large_page_space_impl_2(this, LargePageSpace::from(space))
        } else {
            Self::visit_normal_page_space_impl_2(this, NormalPageSpace::from(space))
        };
        if is_stopped {
            return;
        }
        for page in rt::values(BaseSpace::begin(space).__i, BaseSpace::end(space).__i) {
            Self::traverse_base_page_4(this, page);
        }
    }
}

pub trait Traverse: Sized {
    unsafe fn traverse(this: *mut Self, space: *mut BaseSpace);
}

impl Traverse for HeapVisitor<ResetLinearAllocationBuffersResetter> {
    #[inline(always)]
    unsafe fn traverse(this: *mut Self, space: *mut BaseSpace) {
        HeapVisitor::<ResetLinearAllocationBuffersResetter>::traverse_base_space_base_space(this, space)
    }
}

impl Traverse for HeapVisitor<PrepareForSweepVisitor> {
    #[inline(always)]
    unsafe fn traverse(this: *mut Self, space: *mut BaseSpace) {
        HeapVisitor::<PrepareForSweepVisitor>::traverse_base_space_base_space(this, space)
    }
}

impl Traverse for HeapVisitor<YoungMarker> {
    #[inline(always)]
    unsafe fn traverse(this: *mut Self, space: *mut BaseSpace) {
        HeapVisitor::<YoungMarker>::traverse_base_space(this, space)
    }
}

impl Traverse for HeapVisitor<AgeTableResetter> {
    #[inline(always)]
    unsafe fn traverse(this: *mut Self, space: *mut BaseSpace) {
        HeapVisitor::<AgeTableResetter>::traverse_base_space(this, space)
    }
}

impl Traverse for HeapVisitor<CompressedSlotVisitor> {
    #[inline(always)]
    unsafe fn traverse(this: *mut Self, space: *mut BaseSpace) {
        HeapVisitor::<CompressedSlotVisitor>::traverse_base_space(this, space)
    }
}

#[cfg(feature = "unittests")]
impl Traverse for HeapVisitor<RememberedSetExtractor> {
    #[inline(always)]
    unsafe fn traverse(this: *mut Self, space: *mut BaseSpace) {
        HeapVisitor::<RememberedSetExtractor>::traverse_base_space(this, space)
    }
}

impl Traverse for HeapVisitor<SlotRemover> {
    #[inline(always)]
    unsafe fn traverse(this: *mut Self, space: *mut BaseSpace) {
        HeapVisitor::<SlotRemover>::traverse_base_space(this, space)
    }
}

#[cfg(feature = "unittests")]
impl Traverse for HeapVisitor<ObjectSizeCounter> {
    #[inline(always)]
    unsafe fn traverse(this: *mut Self, space: *mut BaseSpace) {
        HeapVisitor::<ObjectSizeCounter>::traverse_base_space_base_space_2(this, space)
    }
}

impl Traverse for HeapVisitor<heap_base::ObjectSizeCounter> {
    #[inline(always)]
    unsafe fn traverse(this: *mut Self, space: *mut BaseSpace) {
        HeapVisitor::<heap_base::ObjectSizeCounter>::traverse_base_space_base_space_2(this, space)
    }
}

impl Traverse for HeapVisitor<LiveObjectsIterator> {
    #[inline(always)]
    unsafe fn traverse(this: *mut Self, space: *mut BaseSpace) {
        HeapVisitor::<LiveObjectsIterator>::traverse_base_space_base_space_2(this, space)
    }
}

impl Traverse for HeapVisitor<PrePassIterator> {
    #[inline(always)]
    unsafe fn traverse(this: *mut Self, space: *mut BaseSpace) {
        HeapVisitor::<PrePassIterator>::traverse_base_space_base_space_2(this, space)
    }
}

impl Traverse for HeapVisitor<HeapStatisticsCollector> {
    #[inline(always)]
    unsafe fn traverse(this: *mut Self, space: *mut BaseSpace) {
        HeapVisitor::<HeapStatisticsCollector>::traverse_base_space_heap_statistics_collector(this, space)
    }
}

impl Traverse for HeapVisitor<MarkingVerifierBase> {
    #[inline(always)]
    unsafe fn traverse(this: *mut Self, space: *mut BaseSpace) {
        HeapVisitor::<MarkingVerifierBase>::traverse_base_space_base_space_3(this, space)
    }
}

impl Traverse for HeapVisitor<SequentialUnmarker> {
    #[inline(always)]
    unsafe fn traverse(this: *mut Self, space: *mut BaseSpace) {
        HeapVisitor::<SequentialUnmarker>::traverse_base_space_base_space_3(this, space)
    }
}
