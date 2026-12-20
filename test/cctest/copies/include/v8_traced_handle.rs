// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-traced-handle.h

use crate::include::v8_data::Data;
use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_internal::ValueHelper;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local_CppHeapExternal, Local_Data};
use crate::include::v8_traced_handle::{
    TracedReferenceBase, TracedReferenceHandling, TracedReferenceStoreMode, traced_reference_handling,
    traced_reference_store_mode,
};
use crate::lib::__atomic::memory_order::memory_order_release;
use crate::src::api::api::GlobalizeTracedReference;

// *
// A traced handle with copy and move semantics. The handle is to be used
// together as part of GarbageCollected objects (see v8-cppgc.h) or from stack
// and specifies edges from C++ objects to JavaScript.
//
// The exact semantics are:
// - Tracing garbage collections using CppHeap.
// - Non-tracing garbage collections refer to
//  |v8::EmbedderRootsHandler::IsRoot()| whether the handle should
// be treated as root or not.
//
// Note that the base class cannot be instantiated itself, use |TracedReference|
// instead.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicTracedReference_Data {
    pub base: TracedReferenceBase,
}

impl BasicTracedReference_Data {
    // *
    // Construct a Local<T> from this handle.
    #[inline]
    pub unsafe fn Get(this: *const Self, isolate: *mut Isolate) -> Local_Data {
        Local_Data::New_BasicTracedReference_Data_ref(isolate, this)
    }

    // *
    // An empty BasicTracedReference without storage cell.
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TracedReferenceBase::new() } }
}

// *
// A traced handle without destructor that clears the handle. The embedder needs
// to ensure that the handle is not accessed once the V8 object has been
// reclaimed. For more details see BasicTracedReference.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracedReference_Data {
    pub base: BasicTracedReference_Data,
}

impl TracedReference_Data {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: BasicTracedReference_Data::new() } }
}

impl BasicTracedReference_Data {
    // --- Implementation ---
    #[inline(always)]
    pub unsafe fn NewFromNonEmptyValue(
        isolate: *mut Isolate,
        that: *mut Data,
        slot: *mut *mut usize,
        store_mode: TracedReferenceStoreMode,
        reference_handling: TracedReferenceHandling,
    ) -> *mut usize {
        GlobalizeTracedReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_Data(that),
            slot as *mut usize,
            store_mode,
            reference_handling,
        )
    }
}

impl TracedReference_Data {
    #[inline(always)]
    pub unsafe fn Reset_CppHeapExternal(this: *mut Self, isolate: *mut Isolate, other: *const Local_CppHeapExternal) {
        TracedReferenceBase::Reset(&raw mut (*this).base.base);
        if (*other).base.base.IsEmpty() {
            return;
        }
        TracedReferenceBase::SetSlotThreadSafe(
            &raw mut (*this).base.base,
            BasicTracedReference_Data::NewFromNonEmptyValue(
                isolate,
                Local_CppHeapExternal::op_deref(other) as *mut Data,
                IndirectHandleBase::slot(&raw mut (*this).base.base.base),
                traced_reference_store_mode::kAssigningStore,
                traced_reference_handling::kDefault,
            ),
            memory_order_release,
        );
    }
}
