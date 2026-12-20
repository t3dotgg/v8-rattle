// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/visitor.h

use crate::include::cppgc::internal::pointer_policies::{StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::include::cppgc::visitor::{RootVisitor, RootVisitor_vtable};
use crate::test_::cctest::test_api::{GCedWithCppHeapExternalJSRef, TestGarbagedCollectedData};

impl RootVisitor {
    #[inline]
    pub unsafe fn Trace_a112(
        this: *mut Self,
        p: *const BasicPersistent<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_30285::<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<GCedWithCppHeapExternalJSRef>::internal_GetTraceDescriptor_void_ptr_de0a4(object),
            rt::same_bytes(Self::ExtractLocation::<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_f20e(
        this: *mut Self,
        p: *const BasicPersistent<TestGarbagedCollectedData, StrongPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_30285::<TestGarbagedCollectedData, StrongPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase::<TestGarbagedCollectedData>::internal_GetTraceDescriptor_void_ptr_60dcc(object),
            rt::same_bytes(Self::ExtractLocation::<TestGarbagedCollectedData, StrongPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_ea60(
        this: *mut Self,
        p: *const BasicPersistent<TestGarbagedCollectedData, WeakPersistentPolicy>,
    ) {
        let object = Self::internal_Extract_T_515_30285::<TestGarbagedCollectedData, WeakPersistentPolicy>(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase::<TestGarbagedCollectedData>::internal_GetTraceDescriptor_void_ptr_60dcc(object),
            Some(Self::HandleWeak_2489),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation::<TestGarbagedCollectedData, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn HandleWeak_2489(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<TestGarbagedCollectedData, WeakPersistentPolicy>;
        if !LivenessBroker::IsHeapObjectAlive_TestGarbagedCollectedData(
            info,
            BasicPersistent::<TestGarbagedCollectedData, WeakPersistentPolicy>::internal_GetFromGC_const_613c7(weak),
        ) {
            BasicPersistent::<TestGarbagedCollectedData, WeakPersistentPolicy>::ClearFromGC(weak);
        }
    }
}
