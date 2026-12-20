// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/prefinalizer-handler.cc, src/heap/cppgc-internal/prefinalizer-handler.h

use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::prefinalizer::PrefinalizerRegistration;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__vector::vector::vector_PreFinalizer;
use crate::src::base::logging::V8_Fatal;
use crate::src::copies::lib::__algorithm::remove_if::remove_if_2c14;
use crate::src::copies::lib::__utility::exchange::exchange_usize_i32;
use crate::src::heap::cppgc_internal::heap_base::HeapBase;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::cppgc_internal::liveness_broker::LivenessBrokerFactory;
use crate::src::heap::cppgc_internal::object_allocator::ObjectAllocator;
use crate::src::heap::cppgc_internal::stats_collector::{StatsCollector, StatsCollector_InternalScope};

impl PrefinalizerRegistration {
    pub unsafe fn ctor(
        this: *mut Self,
        object: *mut rt::c_void,
        callback: Option<unsafe fn(*const LivenessBroker, *mut rt::c_void) -> bool>,
    ) {
        let page = BasePage::internal_FromPayload_void_ptr_18f29(object);
        PreFinalizerHandler::RegisterPrefinalizer(
            HeapBase::prefinalizer_handler(BasePage::heap(page)),
            PreFinalizer { object, callback },
        );
    }
}

impl PreFinalizer {
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        (*this).object == (*other).object && rt::fn_address((*this).callback) == rt::fn_address((*other).callback)
    }
}

impl PreFinalizerHandler {
    pub unsafe fn ctor(this: *mut Self, heap: *mut HeapBase) {
        (*this).ordered_pre_finalizers_ = vector_PreFinalizer::new();
        (*this).current_ordered_pre_finalizers_ = &raw mut (*this).ordered_pre_finalizers_;
        (*this).heap_ = heap;
        (*this).is_invoking_ = false;
        (*this).bytes_allocated_in_prefinalizers = 0;
    }

    pub unsafe fn RegisterPrefinalizer(this: *mut Self, pre_finalizer: PreFinalizer) {
        vector_PreFinalizer::__Cr_push_back_T_7444b((*this).current_ordered_pre_finalizers_, pre_finalizer);
    }

    pub unsafe fn InvokePreFinalizers(this: *mut Self) {
        let _stats_scope = rt::scoped(StatsCollector_InternalScope::<0, 0>::new(
            HeapBase::stats_collector((*this).heap_),
            StatsCollector::kAtomicSweep,
        ));
        let _nested_stats_scope = rt::scoped(StatsCollector_InternalScope::<0, 0>::new(
            HeapBase::stats_collector((*this).heap_),
            StatsCollector::kSweepInvokePreFinalizers,
        ));
        let liveness_broker = LivenessBrokerFactory::Create();
        (*this).is_invoking_ = true;
        // Reset all LABs to force allocations to the slow path for black allocation.
        // This also ensures that a CHECK() hits in case prefinalizers allocate in the
        // configuration that prohibits this.
        ObjectAllocator::ResetLinearAllocationBuffers(HeapBase::object_allocator((*this).heap_));
        // Prefinalizers can allocate other objects with prefinalizers, which will
        // modify ordered_pre_finalizers_ and break iterators.
        let mut new_ordered_pre_finalizers = vector_PreFinalizer::new();
        let _new_ordered_pre_finalizers = rt::guard(&raw mut new_ordered_pre_finalizers);
        (*this).current_ordered_pre_finalizers_ = &raw mut new_ordered_pre_finalizers;
        vector_PreFinalizer::__Cr_erase_T_T_dadc1(
            &raw mut (*this).ordered_pre_finalizers_,
            __wrap_iter::<*const PreFinalizer>::new_T_56(vector_PreFinalizer::begin(
                &raw mut (*this).ordered_pre_finalizers_,
            )),
            __wrap_iter::<*const PreFinalizer>::new_T_56(
                remove_if_2c14(
                    vector_PreFinalizer::rbegin(&raw mut (*this).ordered_pre_finalizers_),
                    vector_PreFinalizer::rend(&raw mut (*this).ordered_pre_finalizers_),
                    PreFinalizerHandler_InvokePreFinalizers_Lambda { liveness_broker },
                )
                .base(),
            ),
        );
        rt::check!(
            vector_PreFinalizer::empty(&raw const new_ordered_pre_finalizers),
            V8_Fatal,
            c"new_ordered_pre_finalizers.empty()"
        );
        (*this).current_ordered_pre_finalizers_ = &raw mut (*this).ordered_pre_finalizers_;
        (*this).is_invoking_ = false;
        vector_PreFinalizer::shrink_to_fit(&raw mut (*this).ordered_pre_finalizers_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreFinalizerHandler_InvokePreFinalizers_Lambda {
    pub liveness_broker: LivenessBroker,
}

impl PreFinalizerHandler_InvokePreFinalizers_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, pf: PreFinalizer) -> bool {
        rt::known(pf.callback)(&raw const (*this).liveness_broker, pf.object)
    }
}

impl PreFinalizerHandler {
    /// Checks that the current thread is the thread that created the heap.
    pub unsafe fn CurrentThreadIsCreationThread(this: *mut Self) -> bool { true }

    pub unsafe fn NotifyAllocationInPrefinalizer(this: *mut Self, size: usize) {
        (*this).bytes_allocated_in_prefinalizers = (*this).bytes_allocated_in_prefinalizers.wrapping_add(size);
    }
}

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
    /// objects) for an object, by processing the ordered_pre_finalizers_
    /// back-to-front.
    pub ordered_pre_finalizers_: vector_PreFinalizer,
    pub current_ordered_pre_finalizers_: *mut vector_PreFinalizer,
    pub heap_: *mut HeapBase,
    pub is_invoking_: bool,
    /// Counter of bytes allocated during prefinalizers.
    pub bytes_allocated_in_prefinalizers: usize,
}

impl PreFinalizerHandler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_PreFinalizer::__Cr_dtor_6810b(&raw mut (*this).ordered_pre_finalizers_);
    }

    #[inline]
    pub unsafe fn IsInvokingPreFinalizers(this: *const Self) -> bool { (*this).is_invoking_ }

    #[inline]
    pub unsafe fn ExtractBytesAllocatedInPrefinalizers(this: *mut Self) -> usize {
        exchange_usize_i32(&raw mut (*this).bytes_allocated_in_prefinalizers, 0)
    }
}
