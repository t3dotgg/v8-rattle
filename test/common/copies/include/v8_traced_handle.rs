// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-traced-handle.h

use crate::include::v8_internal::ValueHelper;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_traced_handle::{
    BasicTracedReference_Value, TracedReferenceBase, TracedReferenceHandling, TracedReferenceStoreMode,
    TracedReference_Value,
};
use crate::include::v8_value::Value;
use crate::src::api::api::GlobalizeTracedReference;

impl BasicTracedReference_Value {
    // *
    // An empty BasicTracedReference without storage cell.
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TracedReferenceBase::new() } }
}

impl TracedReference_Value {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: BasicTracedReference_Value::new() } }
}

impl BasicTracedReference_Value {
    // --- Implementation ---
    #[inline(always)]
    pub unsafe fn NewFromNonEmptyValue(
        isolate: *mut Isolate,
        that: *mut Value,
        slot: *mut *mut usize,
        store_mode: TracedReferenceStoreMode,
        reference_handling: TracedReferenceHandling,
    ) -> *mut usize {
        GlobalizeTracedReference(
            isolate as *mut crate::src::execution::isolate::Isolate,
            ValueHelper::ValueAsAddress_Value(that),
            slot as *mut usize,
            store_mode,
            reference_handling,
        )
    }
}
