// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/prefinalizer-handler.cc, src/heap/cppgc-internal/prefinalizer-handler.h

use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::prefinalizer::PrefinalizerRegistration;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::utility::exchange;
use crate::lib::vector::vector;
use crate::src::base::logging::check;
use crate::src::copies::lib::algorithm::remove_if_pre_finalizer;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::liveness_broker::LivenessBrokerFactory;
use crate::src::heap::cppgc_internal::stats_collector::{InternalScope, ScopeContext, StatsCollectorScopeId, TraceCategory};
use rt::{Place as _, Ptr, Text as _};

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreFinalizer {
    pub object: Ptr<rt::c_void>,
    pub callback: Option<unsafe fn(*const LivenessBroker, *mut rt::c_void) -> bool>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreFinalizerHandler {
    /// Pre-finalizers are called in the reverse order in which they are
    /// registered by the constructors (including constructors of Mixin
    /// objects) for an object, by processing the ordered_pre_finalizers
    /// back-to-front.
    pub ordered_pre_finalizers: vector<PreFinalizer, allocator<PreFinalizer>>,
    pub current_ordered_pre_finalizers: Ptr<vector<PreFinalizer, allocator<PreFinalizer>>>,
    pub heap: Ptr<HeapBase>,
    pub is_invoking: bool,
    /// Counter of bytes allocated during prefinalizers.
    pub bytes_allocated_in_prefinalizers: usize,
}

impl PreFinalizerHandler {
    #[inline]
    pub unsafe fn destroy(&self) { self.ordered_pre_finalizers.destroy(); }

    #[inline]
    pub unsafe fn is_invoking_pre_finalizers(&self) -> bool { self.is_invoking }

    #[inline]
    pub unsafe fn extract_bytes_allocated_in_prefinalizers(&self) -> usize {
        exchange(self.bytes_allocated_in_prefinalizers.p(), 0)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl PrefinalizerRegistration {
    pub unsafe fn construct(
        &self,
        object: Ptr<rt::c_void>,
        callback: Option<unsafe fn(*const LivenessBroker, *mut rt::c_void) -> bool>,
    ) {
        let page = BasePage::from_payload_mut(object);
        rt::dcheck!(!page.space().is_compactable());
        page.heap().prefinalizer_handler().register_prefinalizer(PreFinalizer { object, callback });
    }
}

impl PreFinalizer {
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        self.object == other.object && rt::fn_address(self.callback) == rt::fn_address(other.callback)
    }
}

impl PreFinalizerHandler {
    pub unsafe fn construct(&self, heap: Ptr<HeapBase>) {
        self.m().ordered_pre_finalizers = vector::<PreFinalizer, allocator<PreFinalizer>>::new();
        self.m().current_ordered_pre_finalizers = self.ordered_pre_finalizers.p();
        self.m().heap = heap;
        self.m().is_invoking = false;
        self.m().bytes_allocated_in_prefinalizers = 0;
        rt::dcheck!(self.current_thread_is_creation_thread());
    }

    pub unsafe fn register_prefinalizer(&self, pre_finalizer: PreFinalizer) {
        rt::dcheck!(self.current_thread_is_creation_thread());
        // DCHECK_EQ(ordered_pre_finalizers.end(), std::find(ordered_pre_finalizers.begin(),
        //     ordered_pre_finalizers.end(), pre_finalizer));
        // DCHECK_EQ(current_ordered_pre_finalizers->end(), std::find(current_ordered_pre_finalizers->begin(),
        //     current_ordered_pre_finalizers->end(), pre_finalizer));
        self.current_ordered_pre_finalizers.push_back_copy(pre_finalizer);
    }

    pub unsafe fn invoke_pre_finalizers(&self) {
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(self.heap.stats_collector(), StatsCollectorScopeId::AtomicSweep));
        let _nested_stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            self.heap.stats_collector(),
            StatsCollectorScopeId::SweepInvokePreFinalizers,
        ));
        rt::dcheck!(self.current_thread_is_creation_thread());
        let liveness_broker = LivenessBrokerFactory::create();
        self.m().is_invoking = true;
        rt::dcheck!(0 == self.bytes_allocated_in_prefinalizers);
        // Reset all LABs to force allocations to the slow path for black allocation.
        // This also ensures that a CHECK() hits in case prefinalizers allocate in the
        // configuration that prohibits this.
        self.heap.object_allocator().reset_linear_allocation_buffers();
        // Prefinalizers can allocate other objects with prefinalizers, which will
        // modify ordered_pre_finalizers and break iterators.
        rt::scoped!(vector<PreFinalizer, allocator<PreFinalizer>>, new_ordered_pre_finalizers = vector::<PreFinalizer, allocator<PreFinalizer>>::new());
        self.m().current_ordered_pre_finalizers = new_ordered_pre_finalizers.p();
        self.ordered_pre_finalizers.erase_wrap_iter(
            __wrap_iter::from_ptr(self.ordered_pre_finalizers.begin_mut()),
            __wrap_iter::from_ptr(
                remove_if_pre_finalizer(
                    self.ordered_pre_finalizers.rbegin_mut(),
                    self.ordered_pre_finalizers.rend_mut(),
                    move |pf: PreFinalizer| rt::known(pf.callback)(liveness_broker.p().raw(), pf.object.raw()),
                )
                .base(),
            ),
        );
        check!(new_ordered_pre_finalizers.empty(), c"new_ordered_pre_finalizers.empty()");
        self.m().current_ordered_pre_finalizers = self.ordered_pre_finalizers.p();
        self.m().is_invoking = false;
        self.ordered_pre_finalizers.shrink_to_fit();
    }

    /// Checks that the current thread is the thread that created the heap.
    pub unsafe fn current_thread_is_creation_thread(&self) -> bool { true }

    pub unsafe fn notify_allocation_in_prefinalizer(&self, size: usize) {
        rt::dcheck!(self.bytes_allocated_in_prefinalizers.wrapping_add(size) > self.bytes_allocated_in_prefinalizers);
        self.m().bytes_allocated_in_prefinalizers = self.bytes_allocated_in_prefinalizers.wrapping_add(size);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/prefinalizer_handler.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
