// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/visitor.h

use crate::include::cppgc::visitor::Visitor;
use crate::src::heap::cppgc_internal::visitor::VisitorBase;
use crate::test_::unittests::heap::cppgc::visitor_unittest::{GCedMixin, GCedWithComposite};

impl VisitorBase {
    #[inline]
    pub unsafe fn trace_raw_for_testing_g_ced_mixin(visitor: *mut Visitor, t: *const GCedMixin) {
        Visitor::trace_impl_2::<GCedMixin>(visitor, t);
    }

    #[inline]
    pub unsafe fn trace_raw_for_testing_g_ced_with_composite(visitor: *mut Visitor, t: *const GCedWithComposite) {
        Visitor::trace_impl_g_ced_with_composite(visitor, t);
    }
}
