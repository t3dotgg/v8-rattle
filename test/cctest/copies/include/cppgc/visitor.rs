// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/visitor.h

use crate::include::cppgc::internal::pointer_policies::WeakPersistentPolicy;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::persistent::BasicPersistent;
use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::include::cppgc::visitor::RootVisitor;
use crate::test_::cctest::test_api::TestGarbagedCollectedData;
use rt::{Place as _, Ptr, Text as _};

impl RootVisitor {
    #[inline]
    pub unsafe fn trace_test_garbaged_collected_data(
        &self,
        p: Ptr<BasicPersistent<TestGarbagedCollectedData, WeakPersistentPolicy>>,
    ) {
        let object = Self::extract(p);
        if object.is_null() {
            return;
        }
        self.dyn_visit_weak_root(
            object,
            TraceTraitBase::<TestGarbagedCollectedData>::get_trace_descriptor(object),
            Some(Self::handle_weak_plain_test_garbaged_collected_data),
            p.cast(),
            Self::extract_location(p),
        );
    }

    pub unsafe fn handle_weak_plain_test_garbaged_collected_data(p0: *const LivenessBroker, p1: *const rt::c_void) {
        Self::handle_weak::<TestGarbagedCollectedData>(Ptr::new(p0), Ptr::new(p1))
    }
}
