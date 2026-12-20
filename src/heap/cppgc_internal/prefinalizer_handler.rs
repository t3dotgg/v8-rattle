// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/prefinalizer-handler.cc, src/heap/cppgc-internal/prefinalizer-handler.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::prefinalizer::PrefinalizerRegistration;
use crate::lib::iterator::__wrap_iter;
use crate::lib::utility::exchange;
use crate::lib::vector::VectorPreFinalizer;
use crate::src::base::logging::check;
use crate::src::copies::lib::algorithm::remove_if_pre_finalizer;
use crate::src::heap::collection_barrier::Construct;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::liveness_broker::LivenessBrokerFactory;
use crate::src::heap::cppgc_internal::object_allocator::ObjectAllocator;
use crate::src::heap::cppgc_internal::stats_collector::{
    ScopeContext, StatsCollectorInternalScope, StatsCollectorScopeId, TraceCategory,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreFinalizer {
    pub object: *mut rt::c_void,
    pub callback: Option<unsafe fn(*const LivenessBroker, *mut rt::c_void) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreFinalizerHandler {
    /// Pre-finalizers are called in the reverse order in which they are
    /// registered by the constructors (including constructors of Mixin
    /// objects) for an object, by processing the ordered_pre_finalizers
    /// back-to-front.
    pub ordered_pre_finalizers: VectorPreFinalizer,
    pub current_ordered_pre_finalizers: *mut VectorPreFinalizer,
    pub heap: *mut HeapBase,
    pub is_invoking: bool,
    /// Counter of bytes allocated during prefinalizers.
    pub bytes_allocated_in_prefinalizers: usize,
}

impl PreFinalizerHandler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorPreFinalizer::destroy(&raw mut (*this).ordered_pre_finalizers); }
}

impl Destroy<(), (), (), 0, 0, 0> for PreFinalizerHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { PreFinalizerHandler::destroy(this) }
}

impl PreFinalizerHandler {
    #[inline]
    pub unsafe fn is_invoking_pre_finalizers(this: *const Self) -> bool { (*this).is_invoking }

    #[inline]
    pub unsafe fn extract_bytes_allocated_in_prefinalizers(this: *mut Self) -> usize {
        exchange::<usize, i32, i32>(&raw mut (*this).bytes_allocated_in_prefinalizers, 0)
    }
}

impl PrefinalizerRegistration {
    pub unsafe fn construct(
        this: *mut Self,
        object: *mut rt::c_void,
        callback: Option<unsafe fn(*const LivenessBroker, *mut rt::c_void) -> bool>,
    ) {
        let page = BasePage::from_payload(object);
        PreFinalizerHandler::register_prefinalizer(
            HeapBase::prefinalizer_handler(BasePage::heap(page)),
            PreFinalizer { object, callback },
        );
    }
}

impl PreFinalizer {
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        (*this).object == (*other).object && rt::fn_address((*this).callback) == rt::fn_address((*other).callback)
    }
}

impl PreFinalizerHandler {
    pub unsafe fn construct(this: *mut Self, heap: *mut HeapBase) {
        (*this).ordered_pre_finalizers = VectorPreFinalizer::new();
        (*this).current_ordered_pre_finalizers = &raw mut (*this).ordered_pre_finalizers;
        (*this).heap = heap;
        (*this).is_invoking = false;
        (*this).bytes_allocated_in_prefinalizers = 0;
    }
}

impl Construct<HeapBase> for PreFinalizerHandler {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, heap: *mut HeapBase) { PreFinalizerHandler::construct(this, heap) }
}

impl PreFinalizerHandler {
    pub unsafe fn register_prefinalizer(this: *mut Self, pre_finalizer: PreFinalizer) {
        VectorPreFinalizer::push_back((*this).current_ordered_pre_finalizers, pre_finalizer);
    }

    pub unsafe fn invoke_pre_finalizers(this: *mut Self) {
        let _stats_scope =
            rt::scoped(<StatsCollectorInternalScope<
                { TraceCategory::Enabled as u32 },
                { ScopeContext::MutatorThread as u32 },
            >>::new(HeapBase::stats_collector((*this).heap), StatsCollectorScopeId::AtomicSweep));
        let _nested_stats_scope = rt::scoped(<StatsCollectorInternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            HeapBase::stats_collector((*this).heap),
            StatsCollectorScopeId::SweepInvokePreFinalizers,
        ));
        let liveness_broker = LivenessBrokerFactory::create();
        (*this).is_invoking = true;
        // Reset all LABs to force allocations to the slow path for black allocation.
        // This also ensures that a CHECK() hits in case prefinalizers allocate in the
        // configuration that prohibits this.
        ObjectAllocator::reset_linear_allocation_buffers(HeapBase::object_allocator((*this).heap));
        // Prefinalizers can allocate other objects with prefinalizers, which will
        // modify ordered_pre_finalizers and break iterators.
        rt::scoped!(VectorPreFinalizer, new_ordered_pre_finalizers = VectorPreFinalizer::new());
        (*this).current_ordered_pre_finalizers = &raw mut new_ordered_pre_finalizers;
        VectorPreFinalizer::erase_wrap_iter(
            &raw mut (*this).ordered_pre_finalizers,
            __wrap_iter::<*const PreFinalizer>::from_ptr(VectorPreFinalizer::begin(
                &raw mut (*this).ordered_pre_finalizers,
            )),
            __wrap_iter::<*const PreFinalizer>::from_ptr(
                remove_if_pre_finalizer(
                    VectorPreFinalizer::rbegin(&raw mut (*this).ordered_pre_finalizers),
                    VectorPreFinalizer::rend(&raw mut (*this).ordered_pre_finalizers),
                    InvokePreFinalizersClosure { liveness_broker },
                )
                .base(),
            ),
        );
        check!(VectorPreFinalizer::empty(&raw const new_ordered_pre_finalizers), c"new_ordered_pre_finalizers.empty()");
        (*this).current_ordered_pre_finalizers = &raw mut (*this).ordered_pre_finalizers;
        (*this).is_invoking = false;
        VectorPreFinalizer::shrink_to_fit(&raw mut (*this).ordered_pre_finalizers);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InvokePreFinalizersClosure {
    pub liveness_broker: LivenessBroker,
}

impl InvokePreFinalizersClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, pf: PreFinalizer) -> bool {
        rt::known(pf.callback)(&raw const (*this).liveness_broker, pf.object)
    }
}

impl Call<PreFinalizer, bool, 0, (), 0> for InvokePreFinalizersClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, pf: PreFinalizer) -> bool { InvokePreFinalizersClosure::call(this, pf) }
}

impl PreFinalizerHandler {
    /// Checks that the current thread is the thread that created the heap.
    pub unsafe fn current_thread_is_creation_thread(this: *mut Self) -> bool { true }

    pub unsafe fn notify_allocation_in_prefinalizer(this: *mut Self, size: usize) {
        (*this).bytes_allocated_in_prefinalizers = (*this).bytes_allocated_in_prefinalizers.wrapping_add(size);
    }
}
