// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/heap-visitor.h

use std::marker::PhantomData;
use crate::src::heap::cppgc_internal::heap_base::{AgeTableResetter, ObjectSizeCounter};
use crate::src::heap::cppgc_internal::heap_object_header::HeapObjectHeader;
use crate::src::heap::cppgc_internal::heap_page::{BasePage, LargePage, NormalPage};
use crate::src::heap::cppgc_internal::heap_space::{BaseSpace, LargePageSpace, NormalPageSpace};
use crate::src::heap::cppgc_internal::heap_statistics_collector::HeapStatisticsCollector;
use crate::src::heap::cppgc_internal::marking_verifier::MarkingVerifierBase;
use crate::src::heap::cppgc_internal::object_allocator::{ResetLinearAllocationBuffersResetter, YoungMarker};
use crate::src::heap::cppgc_internal::raw_heap::RawHeap;
use crate::src::heap::cppgc_internal::remembered_set::{CompressedSlotVisitor, SlotRemover};
use crate::src::heap::cppgc_internal::sweeper::{ConcurrentSweepTask, MutatorThreadSweeper, PrepareForSweepVisitor};
use crate::src::heap::cppgc_internal::unmarker::SequentialUnmarker;
use crate::src::heap::cppgc_js::cpp_snapshot::{LiveObjectsIterator, PrePassIterator};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::workloads_unittest;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::RememberedSetExtractor;
use rt::{Place as _, Ptr, Text as _};

/// Visitor for heap, which also implements the accept (traverse) interface.
/// Implements preorder traversal of the heap. The order of traversal is defined.
/// Implemented as a CRTP visitor to avoid virtual calls and support better
/// inlining.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HeapVisitor<Derived> {
    pub _empty: u8,
    pub _of: PhantomData<Derived>,
}

impl<Derived: Copy> HeapVisitor<Derived> {
    #[inline]
    pub unsafe fn traverse(&self, heap: Ptr<RawHeap>)
    where
        Self: VisitLargePageSpaceImpl + VisitNormalPageSpaceImpl + VisitLargePageImpl + VisitNormalPageImpl,
    {
        if self.visit_heap_impl(heap) {
            return;
        }
        for space in rt::each(heap.begin().__i, heap.end().__i) {
            self.traverse_base_space_2(space.get());
        }
    }

    #[inline]
    pub unsafe fn traverse_raw_heap(&self, heap: Ptr<RawHeap>)
    where
        Self: VisitLargePageSpaceImpl
            + VisitNormalPageSpaceImpl
            + VisitLargePageImpl
            + VisitHeapObjectHeaderImpl
            + VisitNormalPageImpl,
    {
        if self.visit_heap_impl(heap) {
            return;
        }
        for space in rt::each(heap.begin().__i, heap.end().__i) {
            self.traverse_base_space(space.get());
        }
    }

    #[inline]
    pub unsafe fn traverse_base_space_2(&self, space: Ptr<BaseSpace>)
    where
        Self: VisitLargePageSpaceImpl + VisitNormalPageSpaceImpl + VisitLargePageImpl + VisitNormalPageImpl,
    {
        let is_stopped: bool = if space.is_large() {
            <Self as VisitLargePageSpaceImpl>::visit_large_page_space_impl(self, LargePageSpace::from(space))
        } else {
            <Self as VisitNormalPageSpaceImpl>::visit_normal_page_space_impl(self, NormalPageSpace::from_mut(space))
        };
        if is_stopped {
            return;
        }
        for page in rt::values(space.begin_mut().__i, space.end_mut().__i) {
            self.traverse_base_page(page);
        }
    }

    #[inline]
    pub unsafe fn traverse_base_space(&self, space: Ptr<BaseSpace>)
    where
        Self: VisitLargePageSpaceImpl
            + VisitNormalPageSpaceImpl
            + VisitLargePageImpl
            + VisitHeapObjectHeaderImpl
            + VisitNormalPageImpl,
    {
        let is_stopped: bool = if space.is_large() {
            <Self as VisitLargePageSpaceImpl>::visit_large_page_space_impl(self, LargePageSpace::from(space))
        } else {
            <Self as VisitNormalPageSpaceImpl>::visit_normal_page_space_impl(self, NormalPageSpace::from_mut(space))
        };
        if is_stopped {
            return;
        }
        for page in rt::values(space.begin_mut().__i, space.end_mut().__i) {
            self.traverse_base_page_base_page(page);
        }
    }

    #[inline]
    pub unsafe fn traverse_base_page(&self, page: Ptr<BasePage>)
    where
        Self: VisitLargePageImpl + VisitNormalPageImpl,
    {
        if page.is_large() {
            let large_page = LargePage::from_mut(page);
            if <Self as VisitLargePageImpl>::visit_large_page_impl(self, large_page) {
                return;
            }
            self.visit_heap_object_header_impl(large_page.object_header_mut());
        } else {
            let normal_page = NormalPage::from_mut(page);
            if <Self as VisitNormalPageImpl>::visit_normal_page_impl(self, normal_page) {
                return;
            }
            let begin = normal_page.begin_mut();
            let end = normal_page.end_mut();
            while begin.ne(end) {
                begin.inc();
            }
        }
    }

    #[inline]
    pub unsafe fn traverse_base_page_base_page(&self, page: Ptr<BasePage>)
    where
        Self: VisitLargePageImpl + VisitHeapObjectHeaderImpl + VisitNormalPageImpl,
    {
        if page.is_large() {
            let large_page = LargePage::from_mut(page);
            if <Self as VisitLargePageImpl>::visit_large_page_impl(self, large_page) {
                return;
            }
            <Self as VisitHeapObjectHeaderImpl>::visit_heap_object_header_impl(self, large_page.object_header_mut());
        } else {
            let normal_page = NormalPage::from_mut(page);
            if <Self as VisitNormalPageImpl>::visit_normal_page_impl(self, normal_page) {
                return;
            }
            let begin = normal_page.begin_mut();
            let end = normal_page.end_mut();
            while begin.ne(end) {
                let header = begin.deref();
                <Self as VisitHeapObjectHeaderImpl>::visit_heap_object_header_impl(self, header);
                begin.inc();
            }
        }
    }

    /// Visitor functions return true if no deeper processing is required.
    /// Users are supposed to override functions that need special treatment.
    #[inline]
    pub unsafe fn visit_heap(&self, p1: Ptr<RawHeap>) -> bool { false }

    #[inline]
    pub unsafe fn visit_normal_page_space(&self, p1: Ptr<NormalPageSpace>) -> bool { false }

    #[inline]
    pub unsafe fn visit_large_page_space(&self, p1: Ptr<LargePageSpace>) -> bool { false }

    #[inline]
    pub unsafe fn visit_normal_page(&self, p1: Ptr<NormalPage>) -> bool { false }

    #[inline]
    pub unsafe fn visit_large_page(&self, p1: Ptr<LargePage>) -> bool { false }

    #[inline]
    pub unsafe fn visit_heap_object_header(&self, p1: Ptr<HeapObjectHeader>) -> bool { false }

    #[inline]
    pub unsafe fn to_derived(&self) -> Ptr<Derived> { self.p().cast() }

    #[inline]
    pub unsafe fn visit_heap_impl(&self, heap: Ptr<RawHeap>) -> bool {
        self.to_derived().cast::<Self>().visit_heap(heap)
    }

    #[inline]
    pub unsafe fn visit_normal_page_space_impl(&self, space: Ptr<NormalPageSpace>) -> bool {
        self.to_derived().cast::<Self>().visit_normal_page_space(space)
    }

    #[inline]
    pub unsafe fn visit_large_page_space_impl(&self, space: Ptr<LargePageSpace>) -> bool {
        self.to_derived().cast::<Self>().visit_large_page_space(space)
    }

    #[inline]
    pub unsafe fn visit_normal_page_impl(&self, page: Ptr<NormalPage>) -> bool {
        self.to_derived().cast::<Self>().visit_normal_page(page)
    }

    #[inline]
    pub unsafe fn visit_large_page_impl(&self, page: Ptr<LargePage>) -> bool {
        self.to_derived().cast::<Self>().visit_large_page(page)
    }

    #[inline]
    pub unsafe fn visit_heap_object_header_impl(&self, header: Ptr<HeapObjectHeader>) -> bool {
        self.to_derived().cast::<Self>().visit_heap_object_header(header)
    }
}

impl HeapVisitor<MarkingVerifierBase> {
    #[inline]
    pub unsafe fn traverse_marking_verifier_base(&self, heap: Ptr<RawHeap>) {
        if self.visit_heap_impl_marking_verifier_base(heap) {
            return;
        }
        for space in rt::each(heap.begin().__i, heap.end().__i) {
            self.traverse_base_space(space.get());
        }
    }

    #[inline]
    pub unsafe fn visit_heap_impl_marking_verifier_base(&self, heap: Ptr<RawHeap>) -> bool {
        self.to_derived().cast::<Self>().visit_heap(heap)
    }

    #[inline]
    pub unsafe fn visit_normal_page_space_impl_marking_verifier_base(&self, space: Ptr<NormalPageSpace>) -> bool {
        self.to_derived().cast::<Self>().visit_normal_page_space(space)
    }

    #[inline]
    pub unsafe fn visit_large_page_space_impl_marking_verifier_base(&self, space: Ptr<LargePageSpace>) -> bool {
        self.to_derived().cast::<Self>().visit_large_page_space(space)
    }

    #[inline]
    pub unsafe fn visit_normal_page_impl_marking_verifier_base(&self, page: Ptr<NormalPage>) -> bool {
        self.to_derived().visit_normal_page(page)
    }

    #[inline]
    pub unsafe fn visit_large_page_impl_marking_verifier_base(&self, page: Ptr<LargePage>) -> bool {
        self.to_derived().visit_large_page(page)
    }

    #[inline]
    pub unsafe fn visit_heap_object_header_impl_marking_verifier_base(&self, header: Ptr<HeapObjectHeader>) -> bool {
        self.to_derived().visit_heap_object_header(header)
    }
}

impl HeapVisitor<ConcurrentSweepTask> {
    #[inline]
    pub unsafe fn traverse_base_page_concurrent_sweep_task(&self, page: Ptr<BasePage>) {
        if page.is_large() {
            let large_page = LargePage::from_mut(page);
            if self.visit_large_page_impl_concurrent_sweep_task(large_page) {
                return;
            }
            self.visit_heap_object_header_impl_concurrent_sweep_task(large_page.object_header_mut());
        } else {
            let normal_page = NormalPage::from_mut(page);
            if self.visit_normal_page_impl_concurrent_sweep_task(normal_page) {
                return;
            }
            let begin = normal_page.begin_mut();
            let end = normal_page.end_mut();
            while begin.ne(end) {
                begin.inc();
            }
        }
    }

    #[inline]
    pub unsafe fn visit_normal_page_impl_concurrent_sweep_task(&self, page: Ptr<NormalPage>) -> bool {
        self.to_derived().visit_normal_page(page)
    }

    #[inline]
    pub unsafe fn visit_large_page_impl_concurrent_sweep_task(&self, page: Ptr<LargePage>) -> bool {
        self.to_derived().visit_large_page(page)
    }

    #[inline]
    pub unsafe fn visit_heap_object_header_impl_concurrent_sweep_task(&self, header: Ptr<HeapObjectHeader>) -> bool {
        self.to_derived().cast::<Self>().visit_heap_object_header(header)
    }
}

impl HeapVisitor<ResetLinearAllocationBuffersResetter> {
    #[inline]
    pub unsafe fn visit_normal_page_space_impl_reset_linear_allocation_buffers_resetter(
        &self,
        space: Ptr<NormalPageSpace>,
    ) -> bool {
        self.to_derived().visit_normal_page_space(space)
    }

    #[inline]
    pub unsafe fn visit_large_page_space_impl_reset_linear_allocation_buffers_resetter(
        &self,
        space: Ptr<LargePageSpace>,
    ) -> bool {
        self.to_derived().visit_large_page_space(space)
    }
}

impl HeapVisitor<PrepareForSweepVisitor> {
    #[inline]
    pub unsafe fn visit_normal_page_space_impl_prepare_for_sweep_visitor(&self, space: Ptr<NormalPageSpace>) -> bool {
        self.to_derived().visit_normal_page_space(space)
    }

    #[inline]
    pub unsafe fn visit_large_page_space_impl_prepare_for_sweep_visitor(&self, space: Ptr<LargePageSpace>) -> bool {
        self.to_derived().visit_large_page_space(space)
    }
}

impl HeapVisitor<HeapStatisticsCollector> {
    #[inline]
    pub unsafe fn visit_normal_page_space_impl_heap_statistics_collector(&self, space: Ptr<NormalPageSpace>) -> bool {
        self.to_derived().visit_normal_page_space(space)
    }

    #[inline]
    pub unsafe fn visit_large_page_space_impl_heap_statistics_collector(&self, space: Ptr<LargePageSpace>) -> bool {
        self.to_derived().visit_large_page_space(space)
    }

    #[inline]
    pub unsafe fn visit_normal_page_impl_heap_statistics_collector(&self, page: Ptr<NormalPage>) -> bool {
        self.to_derived().visit_normal_page(page)
    }

    #[inline]
    pub unsafe fn visit_large_page_impl_heap_statistics_collector(&self, page: Ptr<LargePage>) -> bool {
        self.to_derived().visit_large_page(page)
    }

    #[inline]
    pub unsafe fn visit_heap_object_header_impl_heap_statistics_collector(
        &self,
        header: Ptr<HeapObjectHeader>,
    ) -> bool {
        self.to_derived().visit_heap_object_header(header)
    }
}

impl HeapVisitor<YoungMarker> {
    #[inline]
    pub unsafe fn visit_normal_page_impl_young_marker(&self, page: Ptr<NormalPage>) -> bool {
        self.to_derived().visit_normal_page(page)
    }

    #[inline]
    pub unsafe fn visit_large_page_impl_young_marker(&self, page: Ptr<LargePage>) -> bool {
        self.to_derived().visit_large_page(page)
    }
}

impl HeapVisitor<AgeTableResetter> {
    #[inline]
    pub unsafe fn visit_normal_page_impl_age_table_resetter(&self, page: Ptr<NormalPage>) -> bool {
        self.to_derived().visit_normal_page(page)
    }

    #[inline]
    pub unsafe fn visit_large_page_impl_age_table_resetter(&self, page: Ptr<LargePage>) -> bool {
        self.to_derived().visit_large_page(page)
    }
}

impl HeapVisitor<CompressedSlotVisitor> {
    #[inline]
    pub unsafe fn visit_normal_page_impl_compressed_slot_visitor(&self, page: Ptr<NormalPage>) -> bool {
        self.to_derived().visit_normal_page(page)
    }

    #[inline]
    pub unsafe fn visit_large_page_impl_compressed_slot_visitor(&self, page: Ptr<LargePage>) -> bool {
        self.to_derived().visit_large_page(page)
    }
}

impl HeapVisitor<MutatorThreadSweeper> {
    #[inline]
    pub unsafe fn visit_normal_page_impl_mutator_thread_sweeper(&self, page: Ptr<NormalPage>) -> bool {
        self.to_derived().visit_normal_page(page)
    }

    #[inline]
    pub unsafe fn visit_large_page_impl_mutator_thread_sweeper(&self, page: Ptr<LargePage>) -> bool {
        self.to_derived().visit_large_page(page)
    }
}

impl HeapVisitor<SlotRemover> {
    #[inline]
    pub unsafe fn visit_normal_page_impl_slot_remover(&self, page: Ptr<NormalPage>) -> bool {
        self.to_derived().visit_normal_page(page)
    }

    #[inline]
    pub unsafe fn visit_large_page_impl_slot_remover(&self, page: Ptr<LargePage>) -> bool {
        self.to_derived().visit_large_page(page)
    }
}

impl HeapVisitor<SequentialUnmarker> {
    #[inline]
    pub unsafe fn visit_normal_page_impl_sequential_unmarker(&self, page: Ptr<NormalPage>) -> bool {
        self.to_derived().visit_normal_page(page)
    }

    #[inline]
    pub unsafe fn visit_large_page_impl_sequential_unmarker(&self, page: Ptr<LargePage>) -> bool {
        self.to_derived().visit_large_page(page)
    }

    #[inline]
    pub unsafe fn visit_heap_object_header_impl_sequential_unmarker(&self, header: Ptr<HeapObjectHeader>) -> bool {
        self.to_derived().visit_heap_object_header(header)
    }
}

impl HeapVisitor<ObjectSizeCounter> {
    #[inline]
    pub unsafe fn visit_heap_object_header_impl_object_size_counter(&self, header: Ptr<HeapObjectHeader>) -> bool {
        self.to_derived().visit_heap_object_header(header)
    }
}

impl HeapVisitor<LiveObjectsIterator> {
    #[inline]
    pub unsafe fn visit_heap_object_header_impl_live_objects_iterator(&self, header: Ptr<HeapObjectHeader>) -> bool {
        self.to_derived().visit_heap_object_header(header)
    }
}

impl HeapVisitor<PrePassIterator> {
    #[inline]
    pub unsafe fn visit_heap_object_header_impl_pre_pass_iterator(&self, header: Ptr<HeapObjectHeader>) -> bool {
        self.to_derived().visit_heap_object_header(header)
    }
}

pub trait VisitNormalPageSpaceImpl: Sized {
    unsafe fn visit_normal_page_space_impl(&self, space: Ptr<NormalPageSpace>) -> bool;
}

pub trait VisitLargePageSpaceImpl: Sized {
    unsafe fn visit_large_page_space_impl(&self, space: Ptr<LargePageSpace>) -> bool;
}

pub trait VisitNormalPageImpl: Sized {
    unsafe fn visit_normal_page_impl(&self, page: Ptr<NormalPage>) -> bool;
}

pub trait VisitLargePageImpl: Sized {
    unsafe fn visit_large_page_impl(&self, page: Ptr<LargePage>) -> bool;
}

pub trait VisitHeapObjectHeaderImpl: Sized {
    unsafe fn visit_heap_object_header_impl(&self, header: Ptr<HeapObjectHeader>) -> bool;
}

rt::forward!(HeapVisitor<ResetLinearAllocationBuffersResetter> as VisitNormalPageSpaceImpl: visit_normal_page_space_impl(&self, space: Ptr<NormalPageSpace>) -> bool = Self::visit_normal_page_space_impl_reset_linear_allocation_buffers_resetter);
rt::forward!(HeapVisitor<YoungMarker> as VisitNormalPageSpaceImpl: visit_normal_page_space_impl(&self, space: Ptr<NormalPageSpace>) -> bool = Self::visit_normal_page_space_impl);
rt::forward!(HeapVisitor<AgeTableResetter> as VisitNormalPageSpaceImpl: visit_normal_page_space_impl(&self, space: Ptr<NormalPageSpace>) -> bool = Self::visit_normal_page_space_impl);
rt::forward!(HeapVisitor<CompressedSlotVisitor> as VisitNormalPageSpaceImpl: visit_normal_page_space_impl(&self, space: Ptr<NormalPageSpace>) -> bool = Self::visit_normal_page_space_impl);
rt::forward!(HeapVisitor<ObjectSizeCounter> as VisitNormalPageSpaceImpl: visit_normal_page_space_impl(&self, space: Ptr<NormalPageSpace>) -> bool = Self::visit_normal_page_space_impl);
#[cfg(feature = "unittests")]
rt::forward!(HeapVisitor<workloads_unittest::ObjectSizeCounter> as VisitNormalPageSpaceImpl: visit_normal_page_space_impl(&self, space: Ptr<NormalPageSpace>) -> bool = Self::visit_normal_page_space_impl);
#[cfg(feature = "unittests")]
rt::forward!(HeapVisitor<RememberedSetExtractor> as VisitNormalPageSpaceImpl: visit_normal_page_space_impl(&self, space: Ptr<NormalPageSpace>) -> bool = Self::visit_normal_page_space_impl);
rt::forward!(HeapVisitor<SlotRemover> as VisitNormalPageSpaceImpl: visit_normal_page_space_impl(&self, space: Ptr<NormalPageSpace>) -> bool = Self::visit_normal_page_space_impl);
rt::forward!(HeapVisitor<SequentialUnmarker> as VisitNormalPageSpaceImpl: visit_normal_page_space_impl(&self, space: Ptr<NormalPageSpace>) -> bool = Self::visit_normal_page_space_impl);
rt::forward!(HeapVisitor<LiveObjectsIterator> as VisitNormalPageSpaceImpl: visit_normal_page_space_impl(&self, space: Ptr<NormalPageSpace>) -> bool = Self::visit_normal_page_space_impl);
rt::forward!(HeapVisitor<PrePassIterator> as VisitNormalPageSpaceImpl: visit_normal_page_space_impl(&self, space: Ptr<NormalPageSpace>) -> bool = Self::visit_normal_page_space_impl);
rt::forward!(HeapVisitor<PrepareForSweepVisitor> as VisitNormalPageSpaceImpl: visit_normal_page_space_impl(&self, space: Ptr<NormalPageSpace>) -> bool = Self::visit_normal_page_space_impl_prepare_for_sweep_visitor);
rt::forward!(HeapVisitor<HeapStatisticsCollector> as VisitNormalPageSpaceImpl: visit_normal_page_space_impl(&self, space: Ptr<NormalPageSpace>) -> bool = Self::visit_normal_page_space_impl_heap_statistics_collector);
rt::forward!(HeapVisitor<MarkingVerifierBase> as VisitNormalPageSpaceImpl: visit_normal_page_space_impl(&self, space: Ptr<NormalPageSpace>) -> bool = Self::visit_normal_page_space_impl_marking_verifier_base);
rt::forward!(HeapVisitor<ResetLinearAllocationBuffersResetter> as VisitLargePageSpaceImpl: visit_large_page_space_impl(&self, space: Ptr<LargePageSpace>) -> bool = Self::visit_large_page_space_impl_reset_linear_allocation_buffers_resetter);
rt::forward!(HeapVisitor<YoungMarker> as VisitLargePageSpaceImpl: visit_large_page_space_impl(&self, space: Ptr<LargePageSpace>) -> bool = Self::visit_large_page_space_impl);
rt::forward!(HeapVisitor<AgeTableResetter> as VisitLargePageSpaceImpl: visit_large_page_space_impl(&self, space: Ptr<LargePageSpace>) -> bool = Self::visit_large_page_space_impl);
rt::forward!(HeapVisitor<CompressedSlotVisitor> as VisitLargePageSpaceImpl: visit_large_page_space_impl(&self, space: Ptr<LargePageSpace>) -> bool = Self::visit_large_page_space_impl);
rt::forward!(HeapVisitor<ObjectSizeCounter> as VisitLargePageSpaceImpl: visit_large_page_space_impl(&self, space: Ptr<LargePageSpace>) -> bool = Self::visit_large_page_space_impl);
#[cfg(feature = "unittests")]
rt::forward!(HeapVisitor<workloads_unittest::ObjectSizeCounter> as VisitLargePageSpaceImpl: visit_large_page_space_impl(&self, space: Ptr<LargePageSpace>) -> bool = Self::visit_large_page_space_impl);
#[cfg(feature = "unittests")]
rt::forward!(HeapVisitor<RememberedSetExtractor> as VisitLargePageSpaceImpl: visit_large_page_space_impl(&self, space: Ptr<LargePageSpace>) -> bool = Self::visit_large_page_space_impl);
rt::forward!(HeapVisitor<SlotRemover> as VisitLargePageSpaceImpl: visit_large_page_space_impl(&self, space: Ptr<LargePageSpace>) -> bool = Self::visit_large_page_space_impl);
rt::forward!(HeapVisitor<SequentialUnmarker> as VisitLargePageSpaceImpl: visit_large_page_space_impl(&self, space: Ptr<LargePageSpace>) -> bool = Self::visit_large_page_space_impl);
rt::forward!(HeapVisitor<LiveObjectsIterator> as VisitLargePageSpaceImpl: visit_large_page_space_impl(&self, space: Ptr<LargePageSpace>) -> bool = Self::visit_large_page_space_impl);
rt::forward!(HeapVisitor<PrePassIterator> as VisitLargePageSpaceImpl: visit_large_page_space_impl(&self, space: Ptr<LargePageSpace>) -> bool = Self::visit_large_page_space_impl);
rt::forward!(HeapVisitor<PrepareForSweepVisitor> as VisitLargePageSpaceImpl: visit_large_page_space_impl(&self, space: Ptr<LargePageSpace>) -> bool = Self::visit_large_page_space_impl_prepare_for_sweep_visitor);
rt::forward!(HeapVisitor<HeapStatisticsCollector> as VisitLargePageSpaceImpl: visit_large_page_space_impl(&self, space: Ptr<LargePageSpace>) -> bool = Self::visit_large_page_space_impl_heap_statistics_collector);
rt::forward!(HeapVisitor<MarkingVerifierBase> as VisitLargePageSpaceImpl: visit_large_page_space_impl(&self, space: Ptr<LargePageSpace>) -> bool = Self::visit_large_page_space_impl_marking_verifier_base);
rt::forward!(HeapVisitor<ResetLinearAllocationBuffersResetter> as VisitNormalPageImpl: visit_normal_page_impl(&self, page: Ptr<NormalPage>) -> bool = Self::visit_normal_page_impl);
rt::forward!(HeapVisitor<ObjectSizeCounter> as VisitNormalPageImpl: visit_normal_page_impl(&self, page: Ptr<NormalPage>) -> bool = Self::visit_normal_page_impl);
#[cfg(feature = "unittests")]
rt::forward!(HeapVisitor<workloads_unittest::ObjectSizeCounter> as VisitNormalPageImpl: visit_normal_page_impl(&self, page: Ptr<NormalPage>) -> bool = Self::visit_normal_page_impl);
rt::forward!(HeapVisitor<PrepareForSweepVisitor> as VisitNormalPageImpl: visit_normal_page_impl(&self, page: Ptr<NormalPage>) -> bool = Self::visit_normal_page_impl);
rt::forward!(HeapVisitor<LiveObjectsIterator> as VisitNormalPageImpl: visit_normal_page_impl(&self, page: Ptr<NormalPage>) -> bool = Self::visit_normal_page_impl);
rt::forward!(HeapVisitor<PrePassIterator> as VisitNormalPageImpl: visit_normal_page_impl(&self, page: Ptr<NormalPage>) -> bool = Self::visit_normal_page_impl);
rt::forward!(HeapVisitor<YoungMarker> as VisitNormalPageImpl: visit_normal_page_impl(&self, page: Ptr<NormalPage>) -> bool = Self::visit_normal_page_impl_young_marker);
rt::forward!(HeapVisitor<AgeTableResetter> as VisitNormalPageImpl: visit_normal_page_impl(&self, page: Ptr<NormalPage>) -> bool = Self::visit_normal_page_impl_age_table_resetter);
rt::forward!(HeapVisitor<CompressedSlotVisitor> as VisitNormalPageImpl: visit_normal_page_impl(&self, page: Ptr<NormalPage>) -> bool = Self::visit_normal_page_impl_compressed_slot_visitor);
rt::forward!(HeapVisitor<MutatorThreadSweeper> as VisitNormalPageImpl: visit_normal_page_impl(&self, page: Ptr<NormalPage>) -> bool = Self::visit_normal_page_impl_mutator_thread_sweeper);
#[cfg(feature = "unittests")]
rt::forward!(HeapVisitor<RememberedSetExtractor> as VisitNormalPageImpl: visit_normal_page_impl(&self, page: Ptr<NormalPage>) -> bool = Self::visit_normal_page_impl_remembered_set_extractor);
rt::forward!(HeapVisitor<SlotRemover> as VisitNormalPageImpl: visit_normal_page_impl(&self, page: Ptr<NormalPage>) -> bool = Self::visit_normal_page_impl_slot_remover);
rt::forward!(HeapVisitor<HeapStatisticsCollector> as VisitNormalPageImpl: visit_normal_page_impl(&self, page: Ptr<NormalPage>) -> bool = Self::visit_normal_page_impl_heap_statistics_collector);
rt::forward!(HeapVisitor<MarkingVerifierBase> as VisitNormalPageImpl: visit_normal_page_impl(&self, page: Ptr<NormalPage>) -> bool = Self::visit_normal_page_impl_marking_verifier_base);
rt::forward!(HeapVisitor<SequentialUnmarker> as VisitNormalPageImpl: visit_normal_page_impl(&self, page: Ptr<NormalPage>) -> bool = Self::visit_normal_page_impl_sequential_unmarker);
rt::forward!(HeapVisitor<ResetLinearAllocationBuffersResetter> as VisitLargePageImpl: visit_large_page_impl(&self, page: Ptr<LargePage>) -> bool = Self::visit_large_page_impl);
rt::forward!(HeapVisitor<ObjectSizeCounter> as VisitLargePageImpl: visit_large_page_impl(&self, page: Ptr<LargePage>) -> bool = Self::visit_large_page_impl);
#[cfg(feature = "unittests")]
rt::forward!(HeapVisitor<workloads_unittest::ObjectSizeCounter> as VisitLargePageImpl: visit_large_page_impl(&self, page: Ptr<LargePage>) -> bool = Self::visit_large_page_impl);
rt::forward!(HeapVisitor<PrepareForSweepVisitor> as VisitLargePageImpl: visit_large_page_impl(&self, page: Ptr<LargePage>) -> bool = Self::visit_large_page_impl);
rt::forward!(HeapVisitor<LiveObjectsIterator> as VisitLargePageImpl: visit_large_page_impl(&self, page: Ptr<LargePage>) -> bool = Self::visit_large_page_impl);
rt::forward!(HeapVisitor<PrePassIterator> as VisitLargePageImpl: visit_large_page_impl(&self, page: Ptr<LargePage>) -> bool = Self::visit_large_page_impl);
rt::forward!(HeapVisitor<YoungMarker> as VisitLargePageImpl: visit_large_page_impl(&self, page: Ptr<LargePage>) -> bool = Self::visit_large_page_impl_young_marker);
rt::forward!(HeapVisitor<AgeTableResetter> as VisitLargePageImpl: visit_large_page_impl(&self, page: Ptr<LargePage>) -> bool = Self::visit_large_page_impl_age_table_resetter);
rt::forward!(HeapVisitor<CompressedSlotVisitor> as VisitLargePageImpl: visit_large_page_impl(&self, page: Ptr<LargePage>) -> bool = Self::visit_large_page_impl_compressed_slot_visitor);
rt::forward!(HeapVisitor<MutatorThreadSweeper> as VisitLargePageImpl: visit_large_page_impl(&self, page: Ptr<LargePage>) -> bool = Self::visit_large_page_impl_mutator_thread_sweeper);
#[cfg(feature = "unittests")]
rt::forward!(HeapVisitor<RememberedSetExtractor> as VisitLargePageImpl: visit_large_page_impl(&self, page: Ptr<LargePage>) -> bool = Self::visit_large_page_impl_remembered_set_extractor);
rt::forward!(HeapVisitor<SlotRemover> as VisitLargePageImpl: visit_large_page_impl(&self, page: Ptr<LargePage>) -> bool = Self::visit_large_page_impl_slot_remover);
rt::forward!(HeapVisitor<HeapStatisticsCollector> as VisitLargePageImpl: visit_large_page_impl(&self, page: Ptr<LargePage>) -> bool = Self::visit_large_page_impl_heap_statistics_collector);
rt::forward!(HeapVisitor<MarkingVerifierBase> as VisitLargePageImpl: visit_large_page_impl(&self, page: Ptr<LargePage>) -> bool = Self::visit_large_page_impl_marking_verifier_base);
rt::forward!(HeapVisitor<SequentialUnmarker> as VisitLargePageImpl: visit_large_page_impl(&self, page: Ptr<LargePage>) -> bool = Self::visit_large_page_impl_sequential_unmarker);
rt::forward!(HeapVisitor<ObjectSizeCounter> as VisitHeapObjectHeaderImpl: visit_heap_object_header_impl(&self, header: Ptr<HeapObjectHeader>) -> bool = Self::visit_heap_object_header_impl_object_size_counter);
#[cfg(feature = "unittests")]
rt::forward!(HeapVisitor<workloads_unittest::ObjectSizeCounter> as VisitHeapObjectHeaderImpl: visit_heap_object_header_impl(&self, header: Ptr<HeapObjectHeader>) -> bool = Self::visit_heap_object_header_impl_object_size_counter);
rt::forward!(HeapVisitor<HeapStatisticsCollector> as VisitHeapObjectHeaderImpl: visit_heap_object_header_impl(&self, header: Ptr<HeapObjectHeader>) -> bool = Self::visit_heap_object_header_impl_heap_statistics_collector);
rt::forward!(HeapVisitor<MarkingVerifierBase> as VisitHeapObjectHeaderImpl: visit_heap_object_header_impl(&self, header: Ptr<HeapObjectHeader>) -> bool = Self::visit_heap_object_header_impl_marking_verifier_base);
rt::forward!(HeapVisitor<SequentialUnmarker> as VisitHeapObjectHeaderImpl: visit_heap_object_header_impl(&self, header: Ptr<HeapObjectHeader>) -> bool = Self::visit_heap_object_header_impl_sequential_unmarker);
rt::forward!(HeapVisitor<LiveObjectsIterator> as VisitHeapObjectHeaderImpl: visit_heap_object_header_impl(&self, header: Ptr<HeapObjectHeader>) -> bool = Self::visit_heap_object_header_impl_live_objects_iterator);
rt::forward!(HeapVisitor<PrePassIterator> as VisitHeapObjectHeaderImpl: visit_heap_object_header_impl(&self, header: Ptr<HeapObjectHeader>) -> bool = Self::visit_heap_object_header_impl_pre_pass_iterator);
