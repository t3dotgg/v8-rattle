// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/visitor.h

use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::include::cppgc::visitor::{RootVisitor, RootVisitorVtable};
use crate::test_::cctest::test_api::TestGarbagedCollectedData;

impl RootVisitor {
    #[inline]
    pub unsafe fn trace_test_garbaged_collected_data(
        this: *mut Self,
        p: *const BasicPersistent<TestGarbagedCollectedData, WeakPersistentPolicy>,
    ) {
        let object = Self::extract::<
            BasicPersistent<TestGarbagedCollectedData, WeakPersistentPolicy>,
            TestGarbagedCollectedData,
        >(p);
        if object.is_null() {
            return;
        }
        ((**(this as *const *const RootVisitorVtable)).visit_weak_root)(
            this,
            object,
            TraceTraitBase::<TestGarbagedCollectedData>::get_trace_descriptor(object),
            Some(Self::handle_weak_test_garbaged_collected_data),
            p as *const rt::c_void,
            rt::same_bytes(Self::extract_location::<TestGarbagedCollectedData, WeakPersistentPolicy>(p)),
        );
    }

    #[inline]
    pub unsafe fn handle_weak_test_garbaged_collected_data(info: *const LivenessBroker, object: *const rt::c_void) {
        let weak = object as *const BasicPersistent<TestGarbagedCollectedData, WeakPersistentPolicy>;
        if !LivenessBroker::is_heap_object_alive_test_garbaged_collected_data(
            info,
            BasicPersistent::<TestGarbagedCollectedData, WeakPersistentPolicy>::get_from_gc(weak),
        ) {
            BasicPersistent::<TestGarbagedCollectedData, WeakPersistentPolicy>::clear_from_gc(weak);
        }
    }
}
