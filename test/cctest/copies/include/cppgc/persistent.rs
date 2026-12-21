// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/persistent.h

use crate::include::cppgc::internal::pointer_policies::{KeepLocationPolicy, StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::persistent::{BasicPersistent, PersistentBase};
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_source_location::SourceLocation;
use crate::test_::cctest::test_api::{GCedWithCppHeapExternalJSRef, TestGarbagedCollectedData};
use rt::{Place as _, Ptr, Text as _};

impl BasicPersistent<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy> {
    /// Raw value constructors.
    #[inline]
    pub unsafe fn construct_g_ced_with_cpp_heap_external_js_ref(
        &self,
        raw: Ptr<GCedWithCppHeapExternalJSRef>,
        loc: SourceLocation,
    ) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced_with_cpp_heap_external_js_ref)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced_with_cpp_heap_external_js_ref(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<TestGarbagedCollectedData, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_test_garbaged_collected_data(
        &self,
        raw: Ptr<TestGarbagedCollectedData>,
        loc: SourceLocation,
    ) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_test_garbaged_collected_data)),
        );
    }

    pub unsafe fn trace_as_root_plain_test_garbaged_collected_data(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<TestGarbagedCollectedData, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_test_garbaged_collected_data(
        &self,
        raw: Ptr<TestGarbagedCollectedData>,
        loc: SourceLocation,
    ) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_test_garbaged_collected_data)),
        );
    }

    pub unsafe fn trace_as_root_plain_test_garbaged_collected_data(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}
