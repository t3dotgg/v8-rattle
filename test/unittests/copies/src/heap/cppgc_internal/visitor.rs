// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/cppgc-internal/visitor.h

use crate::include::cppgc::internal::member_storage::{CompressedPointer, RawPointer};
use crate::include::cppgc::visitor::Visitor;
use crate::src::heap::cppgc_internal::visitor::VisitorBase;
use crate::test_::unittests::heap::cppgc::visitor_unittest::{
    GCed, GCedMixin, GCedWithComposite, GCedWithCompositeWithVtable, GCedWithMultipleComposite,
    GCedWithMultipleCompositeUninitializedVtable, GCedWithMultipleMember,
};

impl VisitorBase {
    #[inline]
    pub unsafe fn TraceRawForTesting_GCed(visitor: *mut Visitor, t: *const GCed) {
        Visitor::cppgc_TraceImpl_GCed_GCed_ptr_443_86e31(visitor, t);
    }

    #[inline]
    pub unsafe fn TraceRawForTesting_GCedMixin(visitor: *mut Visitor, t: *const GCedMixin) {
        Visitor::TraceImpl::<GCedMixin>(visitor, t);
    }

    #[inline]
    pub unsafe fn TraceRawForTesting_GCedWithComposite(visitor: *mut Visitor, t: *const GCedWithComposite) {
        Visitor::TraceImpl_GCedWithComposite(visitor, t);
    }

    #[inline]
    pub unsafe fn TraceRawForTesting_GCedWithCompositeWithVtable(
        visitor: *mut Visitor,
        t: *const GCedWithCompositeWithVtable,
    ) {
        Visitor::TraceImpl_GCedWithCompositeWithVtable(visitor, t);
    }

    #[inline]
    pub unsafe fn TraceRawForTesting_GCedWithMultipleComposite(
        visitor: *mut Visitor,
        t: *const GCedWithMultipleComposite,
    ) {
        Visitor::TraceImpl_GCedWithMultipleComposite(visitor, t);
    }

    #[inline]
    pub unsafe fn TraceRawForTesting_db89(
        visitor: *mut Visitor,
        t: *const GCedWithMultipleCompositeUninitializedVtable,
    ) {
        Visitor::TraceImpl_91cf(visitor, t);
    }

    #[inline]
    pub unsafe fn TraceRawForTesting_f88e(visitor: *mut Visitor, t: *const GCedWithMultipleMember<CompressedPointer>) {
        Visitor::TraceImpl_3213(visitor, t);
    }

    #[inline]
    pub unsafe fn TraceRawForTesting_36a1(visitor: *mut Visitor, t: *const GCedWithMultipleMember<RawPointer>) {
        Visitor::TraceImpl_a36e(visitor, t);
    }
}
