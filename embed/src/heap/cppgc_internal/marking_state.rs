// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/marking-state.cc, src/heap/cppgc-internal/marking-state.h
// What libv8.so has in another form than src/heap/cppgc_internal/marking_state.rs, or alone.

use super::*;

impl BasicMarkingState {
    #[inline]
    pub unsafe fn register_weak_reference_if_needed(
        this: *mut Self,
        object: *const rt::c_void,
        desc: TraceDescriptor,
        weak_callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        parameter: *const rt::c_void,
    ) {
        // Filter out already marked values. The write barrier for WeakMember
        // ensures that any newly set value after this point is kept alive and does
        // not require the callback.
        let header = HeapObjectHeader::from_object(desc.base_object_payload);
        if !HeapObjectHeader::is_in_construction::<{ AccessMode::Atomic as u8 }>(header)
            && HeapObjectHeader::is_marked::<{ AccessMode::Atomic as u8 }>(header)
        {
            return;
        }
        WorklistLocal::<WeakCallbackItem, 64>::push(
            &raw mut (*this).parallel_weak_callback_worklist,
            WeakCallbackItem { callback: weak_callback, parameter },
        );
    }

    #[inline]
    pub unsafe fn register_weak_container_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        object: *const rt::c_void,
    ) {
        WorklistLocal::<WeakCallbackItem, 64>::push(
            &raw mut (*this).weak_container_callback_worklist,
            WeakCallbackItem { callback, parameter: object },
        );
    }

    #[inline]
    pub unsafe fn register_weak_custom_callback(
        this: *mut Self,
        callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        object: *const rt::c_void,
    ) {
        WorklistLocal::<WeakCallbackItem, 16>::push(
            &raw mut (*this).weak_custom_callback_worklist,
            WeakCallbackItem { callback, parameter: object },
        );
    }

    /// Weak containers are special in that they may require re-tracing if
    /// reachable through stack, even if the container was already traced before.
    /// process_weak_container records which weak containers were already marked so
    /// that conservative stack scanning knows to retrace them.
    #[inline]
    pub unsafe fn process_weak_container(
        this: *mut Self,
        object: *const rt::c_void,
        desc: TraceDescriptor,
        callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        data: *const rt::c_void,
    ) {
        let header = HeapObjectHeader::from_object_mut(object as *mut rt::c_void);
        if HeapObjectHeader::is_in_construction::<{ AccessMode::Atomic as u8 }>(header) {
            ExternalMarkingWorklist::push((*this).base.not_fully_constructed_worklist, header);
            return;
        }
        Self::register_weak_container(this, header);
        // Only mark the container initially. Its buckets will be processed after
        // marking.
        if !MarkingStateBase::mark_no_push(this as *mut MarkingStateBase, header) {
            return;
        }
        // Register final weak processing of the backing store.
        Self::register_weak_container_callback(this, callback, data);
        // Weak containers might not require tracing. In such cases the callback in
        // the TraceDescriptor will be nullptr. For ephemerons the callback will be
        // non-nullptr so that the container is traced and the ephemeron pairs are
        // processed.
        if desc.callback.is_some() {
            MarkingStateBase::push_marked(this as *mut MarkingStateBase, header, desc);
        } else {
            // For weak containers, there's no trace callback and no processing loop to
            // update the marked bytes, hence inline that here.
            Self::account_marked_bytes(this, header);
        }
    }
}

impl MutatorMarkingState {
    #[inline]
    pub unsafe fn invoke_weak_roots_callback_if_needed(
        this: *mut Self,
        object: *const rt::c_void,
        desc: TraceDescriptor,
        weak_callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        parameter: *const rt::c_void,
    ) {
        rt::known(weak_callback)(&LivenessBrokerFactory::create(), parameter);
    }
}

pub trait TraceImpl<const MODE: u8>: Sized {
    unsafe fn trace_impl(this: *const HeapObjectHeader, visitor: *mut Visitor);
}

pub unsafe fn dynamically_trace_marked_object<const MODE: u8>(visitor: *mut Visitor, header: *const HeapObjectHeader)
where
    HeapObjectHeader: TraceImpl<MODE>,
{
    <HeapObjectHeader as TraceImpl<MODE>>::trace_impl(header, visitor);
}
