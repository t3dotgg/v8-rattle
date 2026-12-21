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
        &self,
        object: Ptr<rt::c_void>,
        desc: TraceDescriptor,
        weak_callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        parameter: Ptr<rt::c_void>,
    ) {
        // Filter out already marked values. The write barrier for WeakMember
        // ensures that any newly set value after this point is kept alive and does
        // not require the callback.
        let header = HeapObjectHeader::from_object(desc.base_object_payload);
        if !header.is_in_construction::<{ AccessMode::Atomic as u8 }>()
            && header.is_marked::<{ AccessMode::Atomic as u8 }>()
        {
            return;
        }
        self.parallel_weak_callback_worklist.push(WeakCallbackItem { callback: weak_callback, parameter });
    }

    #[inline]
    pub unsafe fn register_weak_container_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        object: Ptr<rt::c_void>,
    ) {
        self.weak_container_callback_worklist.push(WeakCallbackItem { callback, parameter: object });
    }

    #[inline]
    pub unsafe fn register_weak_custom_callback(
        &self,
        callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        object: Ptr<rt::c_void>,
    ) {
        self.weak_custom_callback_worklist.push(WeakCallbackItem { callback, parameter: object });
    }

    /// Weak containers are special in that they may require re-tracing if
    /// reachable through stack, even if the container was already traced before.
    /// process_weak_container records which weak containers were already marked so
    /// that conservative stack scanning knows to retrace them.
    #[inline]
    pub unsafe fn process_weak_container(
        &self,
        object: Ptr<rt::c_void>,
        desc: TraceDescriptor,
        callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        data: Ptr<rt::c_void>,
    ) {
        let header = HeapObjectHeader::from_object_mut(object);
        if header.is_in_construction::<{ AccessMode::Atomic as u8 }>() {
            self.not_fully_constructed_worklist.push(header);
            return;
        }
        self.register_weak_container(header);
        // Only mark the container initially. Its buckets will be processed after
        // marking.
        if !self.mark_no_push(header) {
            return;
        }
        // Register final weak processing of the backing store.
        self.register_weak_container_callback(callback, data);
        // Weak containers might not require tracing. In such cases the callback in
        // the TraceDescriptor will be nullptr. For ephemerons the callback will be
        // non-nullptr so that the container is traced and the ephemeron pairs are
        // processed.
        if desc.callback.is_some() {
            self.push_marked(header, desc);
        } else {
            // For weak containers, there's no trace callback and no processing loop to
            // update the marked bytes, hence inline that here.
            self.account_marked_bytes(header);
        }
    }
}

impl MutatorMarkingState {
    #[inline]
    pub unsafe fn invoke_weak_roots_callback_if_needed(
        &self,
        object: Ptr<rt::c_void>,
        desc: TraceDescriptor,
        weak_callback: Option<unsafe extern "C" fn(*const LivenessBroker, *const rt::c_void)>,
        parameter: Ptr<rt::c_void>,
    ) {
        rt::known(weak_callback)(Ptr::to(&mut LivenessBrokerFactory::create()).raw(), parameter.raw());
    }
}

pub trait TraceImpl<const MODE: u8>: Sized {
    unsafe fn trace_impl(&self, visitor: Ptr<Visitor>);
}

pub unsafe fn dynamically_trace_marked_object<const MODE: u8>(visitor: Ptr<Visitor>, header: Ptr<HeapObjectHeader>)
where
    HeapObjectHeader: TraceImpl<MODE>,
{
    <HeapObjectHeader as TraceImpl<MODE>>::trace_impl(&header, visitor);
}
