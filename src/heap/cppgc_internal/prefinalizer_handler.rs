// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/prefinalizer-handler.cc, src/heap/cppgc-internal/prefinalizer-handler.h

use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::prefinalizer::PrefinalizerRegistration;
use crate::include::v8_maybe::Dtor;
use crate::lib::iterator::__wrap_iter;
use crate::lib::memory::allocator;
use crate::lib::utility::exchange;
use crate::lib::vector::vector;
use crate::src::base::logging::check;
use crate::src::copies::lib::algorithm::remove_if_pre_finalizer;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::liveness_broker::LivenessBrokerFactory;
use crate::src::heap::cppgc_internal::object_allocator::ObjectAllocator;
use crate::src::heap::cppgc_internal::stats_collector::{InternalScope, ScopeContext, StatsCollectorScopeId, TraceCategory};
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::concurrent_marking::Construct;
#[cfg(feature = "dchecks")]
use crate::{src::heap::cppgc_internal::heap_space::BaseSpace};

#[cfg(not(feature = "libv8.so"))]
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
    pub ordered_pre_finalizers: vector<PreFinalizer, allocator<PreFinalizer>>,
    pub current_ordered_pre_finalizers: *mut vector<PreFinalizer, allocator<PreFinalizer>>,
    pub heap: *mut HeapBase,
    pub is_invoking: bool,
    /// Counter of bytes allocated during prefinalizers.
    pub bytes_allocated_in_prefinalizers: usize,
}

impl PreFinalizerHandler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::destroy(&raw mut (*this).ordered_pre_finalizers); }
}

rt::forward!(PreFinalizerHandler as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl PreFinalizerHandler {
    #[inline]
    pub unsafe fn is_invoking_pre_finalizers(this: *const Self) -> bool { (*this).is_invoking }

    #[inline]
    pub unsafe fn extract_bytes_allocated_in_prefinalizers(this: *mut Self) -> usize {
        exchange(&raw mut (*this).bytes_allocated_in_prefinalizers, 0)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl PrefinalizerRegistration {
    pub unsafe fn construct(
        this: *mut Self,
        object: *mut rt::c_void,
        callback: Option<unsafe fn(*const LivenessBroker, *mut rt::c_void) -> bool>,
    ) {
        let page = BasePage::from_payload_mut(object);
        rt::dcheck!(!BaseSpace::is_compactable(BasePage::space(page)));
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
        (*this).ordered_pre_finalizers = vector::new();
        (*this).current_ordered_pre_finalizers = &raw mut (*this).ordered_pre_finalizers;
        (*this).heap = heap;
        (*this).is_invoking = false;
        (*this).bytes_allocated_in_prefinalizers = 0;
        rt::dcheck!(Self::current_thread_is_creation_thread(this));
    }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(PreFinalizerHandler as Construct<HeapBase>: construct(this: *mut Self, heap: *mut HeapBase) = Self::construct);

impl PreFinalizerHandler {
    pub unsafe fn register_prefinalizer(this: *mut Self, pre_finalizer: PreFinalizer) {
        rt::dcheck!(Self::current_thread_is_creation_thread(this));
        // DCHECK_EQ(ordered_pre_finalizers.end(), std::find(ordered_pre_finalizers.begin(),
        //     ordered_pre_finalizers.end(), pre_finalizer));
        // DCHECK_EQ(current_ordered_pre_finalizers->end(), std::find(current_ordered_pre_finalizers->begin(),
        //     current_ordered_pre_finalizers->end(), pre_finalizer));
        vector::push_back_copy((*this).current_ordered_pre_finalizers, pre_finalizer);
    }

    pub unsafe fn invoke_pre_finalizers(this: *mut Self) {
        let _stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            HeapBase::stats_collector((*this).heap), StatsCollectorScopeId::AtomicSweep
        ));
        let _nested_stats_scope = rt::scoped(<InternalScope<
            { TraceCategory::Enabled as u32 },
            { ScopeContext::MutatorThread as u32 },
        >>::new(
            HeapBase::stats_collector((*this).heap),
            StatsCollectorScopeId::SweepInvokePreFinalizers,
        ));
        rt::dcheck!(Self::current_thread_is_creation_thread(this));
        let liveness_broker = LivenessBrokerFactory::create();
        (*this).is_invoking = true;
        rt::dcheck!(0 == (*this).bytes_allocated_in_prefinalizers);
        // Reset all LABs to force allocations to the slow path for black allocation.
        // This also ensures that a CHECK() hits in case prefinalizers allocate in the
        // configuration that prohibits this.
        ObjectAllocator::reset_linear_allocation_buffers(HeapBase::object_allocator((*this).heap));
        // Prefinalizers can allocate other objects with prefinalizers, which will
        // modify ordered_pre_finalizers and break iterators.
        rt::scoped!(vector<PreFinalizer, allocator<PreFinalizer>>, new_ordered_pre_finalizers = vector::<PreFinalizer, allocator<PreFinalizer>>::new());
        (*this).current_ordered_pre_finalizers = &raw mut new_ordered_pre_finalizers;
        vector::erase_wrap_iter(
            &raw mut (*this).ordered_pre_finalizers,
            __wrap_iter::from_ptr(vector::begin_mut(&raw mut (*this).ordered_pre_finalizers)),
            __wrap_iter::from_ptr(
                remove_if_pre_finalizer(
                    vector::rbegin_mut(&raw mut (*this).ordered_pre_finalizers),
                    vector::rend_mut(&raw mut (*this).ordered_pre_finalizers),
                    move |pf: PreFinalizer| rt::known(pf.callback)(&raw const liveness_broker, pf.object),
                )
                .base(),
            ),
        );
        check!(vector::empty(&raw const new_ordered_pre_finalizers), c"new_ordered_pre_finalizers.empty()");
        (*this).current_ordered_pre_finalizers = &raw mut (*this).ordered_pre_finalizers;
        (*this).is_invoking = false;
        vector::shrink_to_fit(&raw mut (*this).ordered_pre_finalizers);
    }

    /// Checks that the current thread is the thread that created the heap.
    pub unsafe fn current_thread_is_creation_thread(this: *mut Self) -> bool { true }

    pub unsafe fn notify_allocation_in_prefinalizer(this: *mut Self, size: usize) {
        rt::dcheck!(
            (*this).bytes_allocated_in_prefinalizers.wrapping_add(size) > (*this).bytes_allocated_in_prefinalizers
        );
        (*this).bytes_allocated_in_prefinalizers = (*this).bytes_allocated_in_prefinalizers.wrapping_add(size);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../../embed/src/heap/cppgc_internal/prefinalizer_handler.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
