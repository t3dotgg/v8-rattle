// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/visitor.h

use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::visitor::{RootVisitor, RootVisitor_vtable, Visitor};
use crate::include::v8_source_location::SourceLocation;
use crate::test_::cctest::copies::include::cppgc::persistent::{
    BasicPersistent_06c3, BasicPersistent_b722, BasicPersistent_d2e5,
};
use crate::test_::cctest::copies::include::cppgc::trace_trait::{
    TraceTraitBase_GCedWithCppHeapExternalJSRef, TraceTraitBase_TestGarbagedCollectedData,
};
use crate::test_::cctest::copies::include::v8_cppgc::TraceTrait_TracedReference_Data;
use crate::test_::cctest::copies::include::v8_traced_handle::TracedReference_Data;

impl Visitor {
    // *
    // Trace method for inlined objects that are not allocated themselves but
    // otherwise follow managed heap layout and have a Trace() method.
    //
    // \param object reference of the inlined object.
    #[inline]
    pub unsafe fn Trace_TracedReference_Data(this: *mut Self, object: *const TracedReference_Data) {
        TraceTrait_TracedReference_Data::Trace(this, object as *const rt::c_void);
    }
}

impl RootVisitor {
    #[inline]
    pub unsafe fn Trace_a112(this: *mut Self, p: *const BasicPersistent_b722) {
        let object = Self::Extract_0d91(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_GCedWithCppHeapExternalJSRef::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_6f9e(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_f20e(this: *mut Self, p: *const BasicPersistent_d2e5) {
        let object = Self::Extract_9869(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitRoot)(
            this,
            object,
            TraceTraitBase_TestGarbagedCollectedData::GetTraceDescriptor(object),
            rt::same_bytes(Self::ExtractLocation_2502(p)),
        );
    }

    #[inline]
    pub unsafe fn Trace_ea60(this: *mut Self, p: *const BasicPersistent_06c3) {
        let object = Self::Extract_26eb(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitor_vtable)).VisitWeakRoot)(
            this,
            object,
            TraceTraitBase_TestGarbagedCollectedData::GetTraceDescriptor(object),
            Some(Self::HandleWeak_2489),
            p as *const rt::c_void,
            rt::same_bytes(Self::ExtractLocation_6f5c(p)),
        );
    }

    #[inline]
    pub unsafe fn Extract_0d91(p: *const BasicPersistent_b722) -> *const rt::c_void {
        BasicPersistent_b722::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_9869(p: *const BasicPersistent_d2e5) -> *const rt::c_void {
        BasicPersistent_d2e5::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn Extract_26eb(p: *const BasicPersistent_06c3) -> *const rt::c_void {
        BasicPersistent_06c3::GetFromGC(p) as *const rt::c_void
    }

    #[inline]
    pub unsafe fn ExtractLocation_6f9e(p: *const BasicPersistent_b722) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_2502(p: *const BasicPersistent_d2e5) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn ExtractLocation_6f5c(p: *const BasicPersistent_06c3) -> SourceLocation {
        (*p).base_KeepLocationPolicy.Location()
    }

    #[inline]
    pub unsafe fn HandleWeak_2489(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent_06c3;
        if !LivenessBroker::IsHeapObjectAlive_TestGarbagedCollectedData(info, BasicPersistent_06c3::GetFromGC(weak)) {
            BasicPersistent_06c3::ClearFromGC(weak);
        }
    }
}
