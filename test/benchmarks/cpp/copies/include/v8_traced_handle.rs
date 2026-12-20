// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-traced-handle.h

use crate::include::v8_handle_base::IndirectHandleBase;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::Local_Value;
use crate::include::v8_traced_handle::{
    BasicTracedReference_Value, TracedReferenceBase, TracedReference_Value, traced_reference_handling,
    traced_reference_store_mode,
};
use crate::lib::__atomic::memory_order::memory_order_release;

impl TracedReference_Value {
    #[inline(always)]
    pub unsafe fn Reset_Value(this: *mut Self, isolate: *mut Isolate, other: *const Local_Value) {
        TracedReferenceBase::Reset(&raw mut (*this).base.base);
        if (*other).base.base.IsEmpty() {
            return;
        }
        TracedReferenceBase::SetSlotThreadSafe(
            &raw mut (*this).base.base,
            BasicTracedReference_Value::NewFromNonEmptyValue(
                isolate,
                Local_Value::op_deref(other),
                IndirectHandleBase::slot(&raw mut (*this).base.base.base),
                traced_reference_store_mode::kAssigningStore,
                traced_reference_handling::kDefault,
            ),
            memory_order_release,
        );
    }
}
