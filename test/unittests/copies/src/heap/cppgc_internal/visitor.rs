// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/visitor.h

use crate::include::cppgc::visitor::Visitor;
use crate::src::heap::cppgc_internal::visitor::VisitorBase;
use crate::test_::unittests::heap::cppgc::visitor_unittest::GCedMixin;
use rt::{Place as _, Ptr, Text as _};

impl VisitorBase {
    #[inline]
    pub unsafe fn trace_raw_for_testing_g_ced_mixin(visitor: Ptr<Visitor>, t: Ptr<GCedMixin>) {
        visitor.trace_impl_2(t);
    }
}
