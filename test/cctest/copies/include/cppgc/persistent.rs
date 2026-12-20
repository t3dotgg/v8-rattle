// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/persistent.h

use crate::include::cppgc::internal::persistent_node::PersistentRegion;
use crate::include::cppgc::internal::pointer_policies::{KeepLocationPolicy, StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::persistent::{BasicPersistent, PersistentBase};
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_source_location::SourceLocation;
use crate::test_::cctest::test_api::{GCedWithCppHeapExternalJSRef, TestGarbagedCollectedData};

impl BasicPersistent<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy> {
    /// Raw value constructors.
    #[inline]
    pub unsafe fn construct_g_ced_with_cpp_heap_external_js_ref(
        this: *mut Self,
        raw: *mut GCedWithCppHeapExternalJSRef,
        loc: SourceLocation,
    ) {
        *(this as *mut PersistentBase) = PersistentBase::with_raw(raw as *const rt::c_void);
        (*this).base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_g_ced_with_cpp_heap_external_js_ref),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced_with_cpp_heap_external_js_ref(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::trace::<GCedWithCppHeapExternalJSRef>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<TestGarbagedCollectedData, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_test_garbaged_collected_data(
        this: *mut Self,
        raw: *mut TestGarbagedCollectedData,
        loc: SourceLocation,
    ) {
        *(this as *mut PersistentBase) = PersistentBase::with_raw(raw as *const rt::c_void);
        (*this).base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_test_garbaged_collected_data),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_test_garbaged_collected_data(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<TestGarbagedCollectedData>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<TestGarbagedCollectedData, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_test_garbaged_collected_data(
        this: *mut Self,
        raw: *mut TestGarbagedCollectedData,
        loc: SourceLocation,
    ) {
        *(this as *mut PersistentBase) = PersistentBase::with_raw(raw as *const rt::c_void);
        (*this).base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                WeakPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_test_garbaged_collected_data),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_test_garbaged_collected_data(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_test_garbaged_collected_data(root_visitor, ptr as *const Self);
    }
}
