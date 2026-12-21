// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/persistent.h

use crate::include::cppgc::internal::pointer_policies::{KeepLocationPolicy, StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::persistent::{BasicPersistent, PersistentBase};
use crate::include::cppgc::sentinel_pointer::SENTINEL_POINTER;
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_source_location::SourceLocation;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::test_::unittests::heap::cppgc::{
    concurrent_marking_unittest, cross_thread_persistent_unittest, heap_page_unittest,
    heap_statistics_collector_unittest, marker_unittest, marking_verifier_unittest, marking_visitor_unittest,
    member_unittest, persistent_family_unittest, prefinalizer_unittest, sweeper_unittest, testing_unittest,
};
use crate::test_::unittests::heap::cppgc::allocation_unittest::{LargeSampledObject, MovableSampledHolder};
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableHolder;
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentlyTraceable, GCedHolder, GCedWithCallback, Mixin, NotConcurrentlyTraceable, WeakTableHolder,
};
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{
    EphemeronHolder, EphemeronHolderForKeyWithCallback, EphemeronHolderWithMixins,
};
use crate::test_::unittests::heap::cppgc::heap_unittest::{Cloner, Foo};
use crate::test_::unittests::heap::cppgc::marker_unittest::{Holder, ObjectWithEphemeronPair};
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithInConstructionCallback, MixinWithInConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::member_unittest::{DerivedGCed, GCedWithConstWeakMember, GCedWithMembers};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCType, GCedWithCustomWeakCallback, GCedWithInlinedArray, InConstructionWithYoungRef, Large,
    NestedInConstructionWithYoungRef, SimpleGCed, Small,
};
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{
    Child, DestructionCounter, GCed, Parent, TraceCounter,
};
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{GCedWithMixin, LinkedNode};
use crate::test_::unittests::heap::cppgc::workloads_unittest::{DynamicallySizedObject, PointsBack, SubClass, SuperClass};
use crate::test_::unittests::heap::cppgc_js::{
    unified_heap_snapshot_unittest, unified_heap_unittest, young_unified_heap_unittest,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    BaseWithoutName, CompactableGCed, EphemeronContainer, EphemeronKey, ExternalDataWithJSRef,
    GCedWithCppHeapExternalJSRef, GCedWithDynamicName, GCedWithJSRef, GCedWithWeakMember, WrappedContext,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{GCedWithHeapRef, Wrappable, WrappedData};
use rt::{Place as _, Ptr, Text as _};

impl BasicPersistent<GCed, StrongPersistentPolicy> {
    /// Raw value constructors.
    #[inline]
    pub unsafe fn construct_g_ced_ptr_const(&self, raw: Ptr<GCed>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced_const)),
        );
    }

    #[inline]
    pub unsafe fn construct_g_ced_ptr(&self, raw: Ptr<GCed>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced_const(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn trace_as_root_root_visitor(root_visitor: Ptr<RootVisitor>, ptr: Ptr<rt::c_void>) {
        root_visitor.trace_g_ced_basic_persistent(ptr.cast());
    }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root_root_visitor(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign(&self, ptr: Ptr<GCed>) {
        if self.is_valid() {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<GCed>() {
                // Simply assign the pointer reusing the existing node.
                self.p().cast::<PersistentBase>().set_value(ptr.cast());
                return;
            }
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .free_node(self.p().cast::<PersistentBase>().get_node());
            self.p().cast::<PersistentBase>().set_node(Ptr::null());
        }
        self.p().cast::<PersistentBase>().set_value(ptr.cast());
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }
}

impl BasicPersistent<GCed, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr_const(&self, raw: Ptr<GCed>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced_const)),
        );
    }

    #[inline]
    pub unsafe fn construct_g_ced_ptr(&self, raw: Ptr<GCed>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced_const(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn trace_as_root_root_visitor(root_visitor: Ptr<RootVisitor>, ptr: Ptr<rt::c_void>) {
        root_visitor.trace_g_ced_basic_persistent_5(ptr.cast());
    }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root_root_visitor(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign(&self, ptr: Ptr<GCed>) {
        if self.is_valid() {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<GCed>() {
                // Simply assign the pointer reusing the existing node.
                self.p().cast::<PersistentBase>().set_value(ptr.cast());
                return;
            }
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .free_node(self.p().cast::<PersistentBase>().get_node());
            self.p().cast::<PersistentBase>().set_node(Ptr::null());
        }
        self.p().cast::<PersistentBase>().set_value(ptr.cast());
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }
}

impl BasicPersistent<GCedWithMembers, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_members(&self, raw: Ptr<GCedWithMembers>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced_with_members_const)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced_with_members_const(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<MovableSampledHolder, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_movable_sampled_holder(&self, raw: Ptr<MovableSampledHolder>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_movable_sampled_holder)),
        );
    }

    pub unsafe fn trace_as_root_plain_movable_sampled_holder(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<Child, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_child(&self, raw: Ptr<Child>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_child)),
        );
    }

    pub unsafe fn trace_as_root_plain_child(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<Child, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_child(&self, raw: Ptr<Child>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_child)),
        );
    }

    pub unsafe fn trace_as_root_plain_child(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<Cloner, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_persistent(&self, raw: Ptr<Cloner>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_cloner_persistent)),
        );
    }

    #[inline]
    pub unsafe fn construct_weak_persistent(&self, raw: Ptr<Cloner>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_cloner_weak_persistent)),
        );
    }

    #[inline]
    pub unsafe fn construct_cross_thread_persistent(&self, raw: Ptr<Cloner>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_cloner_cross_thread_persistent)),
        );
    }

    #[inline]
    pub unsafe fn construct_weak_cross_thread_persistent(&self, raw: Ptr<Cloner>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_cloner_weak_cross_thread_persistent)),
        );
    }

    pub unsafe fn trace_as_root_plain_cloner_persistent(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn trace_as_root_weak_persistent(root_visitor: Ptr<RootVisitor>, ptr: Ptr<rt::c_void>) {
        root_visitor.trace_cloner_basic_persistent(ptr.cast());
    }

    pub unsafe fn trace_as_root_plain_cloner_weak_persistent(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root_weak_persistent(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn trace_as_root_cross_thread_persistent(root_visitor: Ptr<RootVisitor>, ptr: Ptr<rt::c_void>) {
        root_visitor.trace_cloner_basic_persistent_2(ptr.cast());
    }

    pub unsafe fn trace_as_root_plain_cloner_cross_thread_persistent(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root_cross_thread_persistent(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn trace_as_root_weak_cross_thread_persistent(root_visitor: Ptr<RootVisitor>, ptr: Ptr<rt::c_void>) {
        root_visitor.trace_cloner_basic_persistent_3(ptr.cast());
    }

    pub unsafe fn trace_as_root_plain_cloner_weak_cross_thread_persistent(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root_weak_cross_thread_persistent(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign(&self, ptr: Ptr<Cloner>) {
        if self.is_valid() {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<Cloner>() {
                // Simply assign the pointer reusing the existing node.
                self.p().cast::<PersistentBase>().set_value(ptr.cast());
                return;
            }
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .free_node(self.p().cast::<PersistentBase>().get_node());
            self.p().cast::<PersistentBase>().set_node(Ptr::null());
        }
        self.p().cast::<PersistentBase>().set_value(ptr.cast());
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_cloner_persistent)),
        );
    }
}

impl BasicPersistent<CompactableHolder<10, 10>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_10(&self, raw: Ptr<CompactableHolder<10, 10>>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_compactable_holder)),
        );
    }

    pub unsafe fn trace_as_root_plain_compactable_holder(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<CompactableHolder<1, 1>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_1(&self, raw: Ptr<CompactableHolder<1, 1>>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_compactable_holder)),
        );
    }

    pub unsafe fn trace_as_root_plain_compactable_holder(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<CompactableHolder<3, 3>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_3(&self, raw: Ptr<CompactableHolder<3, 3>>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_compactable_holder)),
        );
    }

    pub unsafe fn trace_as_root_plain_compactable_holder(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<DerivedGCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_derived_g_ced(&self, raw: Ptr<DerivedGCed>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_derived_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_derived_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<persistent_family_unittest::DerivedGCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_derived_g_ced(
        &self,
        raw: Ptr<persistent_family_unittest::DerivedGCed>,
        loc: SourceLocation,
    ) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_derived_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_derived_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<DerivedGCed, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_derived_g_ced(&self, raw: Ptr<DerivedGCed>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_derived_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_derived_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<persistent_family_unittest::DerivedGCed, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_derived_g_ced(
        &self,
        raw: Ptr<persistent_family_unittest::DerivedGCed>,
        loc: SourceLocation,
    ) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_derived_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_derived_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<DestructionCounter, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_destruction_counter(&self, raw: Ptr<DestructionCounter>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_destruction_counter)),
        );
    }

    pub unsafe fn trace_as_root_plain_destruction_counter(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_dynamically_sized_object(&self, raw: Ptr<DynamicallySizedObject>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_dynamically_sized_object)),
        );
    }

    pub unsafe fn trace_as_root_plain_dynamically_sized_object(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<EphemeronHolder, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_ephemeron_holder(&self, raw: Ptr<EphemeronHolder>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_ephemeron_holder)),
        );
    }

    pub unsafe fn trace_as_root_plain_ephemeron_holder(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<EphemeronHolderWithMixins, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_ephemeron_holder_with_mixins(
        &self,
        raw: Ptr<EphemeronHolderWithMixins>,
        loc: SourceLocation,
    ) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_ephemeron_holder_with_mixins)),
        );
    }

    pub unsafe fn trace_as_root_plain_ephemeron_holder_with_mixins(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<Foo, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_foo(&self, raw: Ptr<Foo>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_foo)),
        );
    }

    pub unsafe fn trace_as_root_plain_foo(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<prefinalizer_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(&self, raw: Ptr<prefinalizer_unittest::GCed>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<marker_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(&self, raw: Ptr<marker_unittest::GCed>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<marking_verifier_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(&self, raw: Ptr<marking_verifier_unittest::GCed>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<member_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(&self, raw: Ptr<member_unittest::GCed>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<cross_thread_persistent_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(&self, raw: Ptr<cross_thread_persistent_unittest::GCed>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<marking_visitor_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(&self, raw: Ptr<marking_visitor_unittest::GCed>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<marker_unittest::GCed, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(&self, raw: Ptr<marker_unittest::GCed>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<member_unittest::GCed, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(&self, raw: Ptr<member_unittest::GCed>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<marking_visitor_unittest::GCed, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(&self, raw: Ptr<marking_visitor_unittest::GCed>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<testing_unittest::GCed, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(&self, raw: Ptr<testing_unittest::GCed>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<heap_statistics_collector_unittest::GCed<1>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_1(&self, raw: Ptr<heap_statistics_collector_unittest::GCed<1>>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<sweeper_unittest::GCed<240>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_240(&self, raw: Ptr<sweeper_unittest::GCed<240>>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<sweeper_unittest::GCed<256>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_256(&self, raw: Ptr<sweeper_unittest::GCed<256>>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<GCedHolder<ConcurrentlyTraceable>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_concurrently_traceable(
        &self,
        raw: Ptr<GCedHolder<ConcurrentlyTraceable>>,
        loc: SourceLocation,
    ) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_concurrently_traceable)),
        );
    }

    pub unsafe fn trace_as_root_plain_concurrently_traceable(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<GCedHolder<concurrent_marking_unittest::GCed>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced(&self, raw: Ptr<GCedHolder<concurrent_marking_unittest::GCed>>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced_g_ced_holder)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced_g_ced_holder(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<GCedHolder<GCedWithCallback>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_callback(&self, raw: Ptr<GCedHolder<GCedWithCallback>>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced_with_callback)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced_with_callback(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<GCedHolder<Mixin>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_mixin(&self, raw: Ptr<GCedHolder<Mixin>>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_mixin_g_ced_holder)),
        );
    }

    pub unsafe fn trace_as_root_plain_mixin_g_ced_holder(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<GCedHolder<NotConcurrentlyTraceable>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_not_concurrently_traceable(
        &self,
        raw: Ptr<GCedHolder<NotConcurrentlyTraceable>>,
        loc: SourceLocation,
    ) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_not_concurrently_traceable)),
        );
    }

    pub unsafe fn trace_as_root_plain_not_concurrently_traceable(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<GCedWithConstWeakMember, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_const_weak_member(
        &self,
        raw: Ptr<GCedWithConstWeakMember>,
        loc: SourceLocation,
    ) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced_with_const_weak_member)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced_with_const_weak_member(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<GCedWithCustomWeakCallback, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_custom_weak_callback(
        &self,
        raw: Ptr<GCedWithCustomWeakCallback>,
        loc: SourceLocation,
    ) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced_with_custom_weak_callback)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced_with_custom_weak_callback(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<GCedWithInConstructionCallback, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_in_construction_callback(
        &self,
        raw: Ptr<GCedWithInConstructionCallback>,
        loc: SourceLocation,
    ) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced_with_in_construction_callback)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced_with_in_construction_callback(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<GCedWithInlinedArray<Large>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_large(&self, raw: Ptr<GCedWithInlinedArray<Large>>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_large_g_ced_with_inlined_array)),
        );
    }

    pub unsafe fn trace_as_root_plain_large_g_ced_with_inlined_array(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<GCedWithInlinedArray<Small>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_small(&self, raw: Ptr<GCedWithInlinedArray<Small>>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_small_g_ced_with_inlined_array)),
        );
    }

    pub unsafe fn trace_as_root_plain_small_g_ced_with_inlined_array(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<GCedWithMembers, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_members(&self, raw: Ptr<GCedWithMembers>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced_with_members)),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_root_visitor(root_visitor: Ptr<RootVisitor>, ptr: Ptr<rt::c_void>) {
        root_visitor.trace_g_ced_with_members(ptr.cast());
    }

    pub unsafe fn trace_as_root_plain_g_ced_with_members(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root_root_visitor(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<GCedWithMixin, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_mixin(&self, raw: Ptr<GCedWithMixin>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced_with_mixin)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced_with_mixin(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<Holder, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_holder(&self, raw: Ptr<Holder>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_holder)),
        );
    }

    pub unsafe fn trace_as_root_plain_holder(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<marking_verifier_unittest::Holder, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_callback_and_child(
        &self,
        raw: Ptr<marking_verifier_unittest::Holder>,
        loc: SourceLocation,
    ) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced_with_callback_and_child)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced_with_callback_and_child(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<InConstructionWithYoungRef<{ GCType::Major as i32 }>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_major(
        &self,
        raw: Ptr<InConstructionWithYoungRef<{ GCType::Major as i32 }>>,
        loc: SourceLocation,
    ) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_in_construction_with_young_ref_major)),
        );
    }

    pub unsafe fn trace_as_root_plain_in_construction_with_young_ref_major(
        p0: *mut RootVisitor,
        p1: *const rt::c_void,
    ) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<InConstructionWithYoungRef<{ GCType::Minor as i32 }>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_minor(
        &self,
        raw: Ptr<InConstructionWithYoungRef<{ GCType::Minor as i32 }>>,
        loc: SourceLocation,
    ) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_in_construction_with_young_ref_minor)),
        );
    }

    pub unsafe fn trace_as_root_plain_in_construction_with_young_ref_minor(
        p0: *mut RootVisitor,
        p1: *const rt::c_void,
    ) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<LargeSampledObject, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_large_sampled_object(&self, raw: Ptr<LargeSampledObject>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_large_sampled_object)),
        );
    }

    pub unsafe fn trace_as_root_plain_large_sampled_object(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<LinkedNode, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_linked_node(&self, raw: Ptr<LinkedNode>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_linked_node)),
        );
    }

    pub unsafe fn trace_as_root_plain_linked_node(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<marking_visitor_unittest::Mixin, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_mixin_ptr(&self, raw: Ptr<marking_visitor_unittest::Mixin>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_mixin)),
        );
    }

    pub unsafe fn trace_as_root_plain_mixin(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root_2(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<marking_visitor_unittest::Mixin, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_mixin_ptr(&self, raw: Ptr<marking_visitor_unittest::Mixin>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_mixin)),
        );
    }

    pub unsafe fn trace_as_root_plain_mixin(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<MixinWithInConstructionCallback, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_mixin_with_in_construction_callback(
        &self,
        raw: Ptr<MixinWithInConstructionCallback>,
        loc: SourceLocation,
    ) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_mixin_with_in_construction_callback)),
        );
    }

    pub unsafe fn trace_as_root_plain_mixin_with_in_construction_callback(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root_2(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<NestedInConstructionWithYoungRef, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_minor(&self, raw: Ptr<NestedInConstructionWithYoungRef>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_nested_in_construction_with_young_ref)),
        );
    }

    pub unsafe fn trace_as_root_plain_nested_in_construction_with_young_ref(
        p0: *mut RootVisitor,
        p1: *const rt::c_void,
    ) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<ObjectWithEphemeronPair, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_object_with_ephemeron_pair(&self, raw: Ptr<ObjectWithEphemeronPair>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_object_with_ephemeron_pair)),
        );
    }

    pub unsafe fn trace_as_root_plain_object_with_ephemeron_pair(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<Parent, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_parent(&self, raw: Ptr<Parent>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_parent)),
        );
    }

    pub unsafe fn trace_as_root_plain_parent(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<Parent, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_parent(&self, raw: Ptr<Parent>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_parent)),
        );
    }

    pub unsafe fn trace_as_root_plain_parent(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<PointsBack, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_points_back(&self, raw: Ptr<PointsBack>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_points_back)),
        );
    }

    pub unsafe fn trace_as_root_plain_points_back(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<Large, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_131072(&self, raw: Ptr<Large>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_large_simple_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_large_simple_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign(&self, ptr: Ptr<Large>) {
        if self.is_valid() {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<Large>() {
                // Simply assign the pointer reusing the existing node.
                self.p().cast::<PersistentBase>().set_value(ptr.cast());
                return;
            }
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .free_node(self.p().cast::<PersistentBase>().get_node());
            self.p().cast::<PersistentBase>().set_node(Ptr::null());
        }
        self.p().cast::<PersistentBase>().set_value(ptr.cast());
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_large_simple_g_ced)),
        );
    }
}

impl BasicPersistent<SimpleGCed<16>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_16(&self, raw: Ptr<SimpleGCed<16>>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_simple_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_simple_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign(&self, ptr: Ptr<SimpleGCed<16>>) {
        if self.is_valid() {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<SimpleGCed<16>>() {
                // Simply assign the pointer reusing the existing node.
                self.p().cast::<PersistentBase>().set_value(ptr.cast());
                return;
            }
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .free_node(self.p().cast::<PersistentBase>().get_node());
            self.p().cast::<PersistentBase>().set_node(Ptr::null());
        }
        self.p().cast::<PersistentBase>().set_value(ptr.cast());
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_simple_g_ced)),
        );
    }
}

impl BasicPersistent<Small, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_64(&self, raw: Ptr<Small>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_small_simple_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_small_simple_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign(&self, ptr: Ptr<Small>) {
        if self.is_valid() {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<Small>() {
                // Simply assign the pointer reusing the existing node.
                self.p().cast::<PersistentBase>().set_value(ptr.cast());
                return;
            }
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .free_node(self.p().cast::<PersistentBase>().get_node());
            self.p().cast::<PersistentBase>().set_node(Ptr::null());
        }
        self.p().cast::<PersistentBase>().set_value(ptr.cast());
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_small_simple_g_ced)),
        );
    }
}

impl BasicPersistent<SubClass, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_sub_class(&self, raw: Ptr<SubClass>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_sub_class)),
        );
    }

    pub unsafe fn trace_as_root_plain_sub_class(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<SuperClass, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_super_class(&self, raw: Ptr<SuperClass>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_super_class)),
        );
    }

    pub unsafe fn trace_as_root_plain_super_class(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<TraceCounter, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_trace_counter(&self, raw: Ptr<TraceCounter>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_trace_counter)),
        );
    }

    pub unsafe fn trace_as_root_plain_trace_counter(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<TraceCounter, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_trace_counter(&self, raw: Ptr<TraceCounter>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_trace_counter)),
        );
    }

    pub unsafe fn trace_as_root_plain_trace_counter(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<WeakTableHolder, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_weak_table_holder(&self, raw: Ptr<WeakTableHolder>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_weak_table_holder)),
        );
    }

    pub unsafe fn trace_as_root_plain_weak_table_holder(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<BaseWithoutName, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_base_without_name(&self, raw: Ptr<BaseWithoutName>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_base_without_name)),
        );
    }

    pub unsafe fn trace_as_root_plain_base_without_name(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<ExternalDataWithJSRef, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_external_data_with_js_ref(&self, raw: Ptr<ExternalDataWithJSRef>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_external_data_with_js_ref)),
        );
    }

    pub unsafe fn trace_as_root_plain_external_data_with_js_ref(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<unified_heap_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(&self, raw: Ptr<unified_heap_unittest::GCed>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<unified_heap_snapshot_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(&self, raw: Ptr<unified_heap_snapshot_unittest::GCed>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy> {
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

impl BasicPersistent<GCedWithDynamicName, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_dynamic_name(&self, raw: Ptr<GCedWithDynamicName>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced_with_dynamic_name)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced_with_dynamic_name(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<GCedWithHeapRef, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_heap_ref(&self, raw: Ptr<GCedWithHeapRef>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced_with_heap_ref)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced_with_heap_ref(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<GCedWithJSRef, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_js_ref(&self, raw: Ptr<GCedWithJSRef>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced_with_js_ref)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced_with_js_ref(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<Wrappable, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_wrappable(&self, raw: Ptr<Wrappable>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_wrappable)),
        );
    }

    pub unsafe fn trace_as_root_plain_wrappable(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign(&self, ptr: Ptr<Wrappable>) {
        if self.is_valid() {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<Wrappable>() {
                // Simply assign the pointer reusing the existing node.
                self.p().cast::<PersistentBase>().set_value(ptr.cast());
                return;
            }
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .free_node(self.p().cast::<PersistentBase>().get_node());
            self.p().cast::<PersistentBase>().set_node(Ptr::null());
        }
        self.p().cast::<PersistentBase>().set_value(ptr.cast());
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_wrappable)),
        );
    }
}

impl BasicPersistent<young_unified_heap_unittest::Wrappable, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_wrappable(&self, raw: Ptr<young_unified_heap_unittest::Wrappable>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_wrappable)),
        );
    }

    pub unsafe fn trace_as_root_plain_wrappable(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<Wrappable, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_wrappable(&self, raw: Ptr<Wrappable>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_wrappable)),
        );
    }

    pub unsafe fn trace_as_root_plain_wrappable(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<WrappedContext, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_wrapped_context(&self, raw: Ptr<WrappedContext>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_wrapped_context)),
        );
    }

    pub unsafe fn trace_as_root_plain_wrapped_context(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<CompactableGCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_compactable_g_ced(&self, raw: Ptr<CompactableGCed>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_compactable_g_ced)),
        );
    }

    pub unsafe fn trace_as_root_plain_compactable_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<unified_heap_snapshot_unittest::CompactableHolder, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_compactable_holder(
        &self,
        raw: Ptr<unified_heap_snapshot_unittest::CompactableHolder>,
        loc: SourceLocation,
    ) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_compactable_holder)),
        );
    }

    pub unsafe fn trace_as_root_plain_compactable_holder(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<EphemeronContainer, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_ephemeron_container(&self, raw: Ptr<EphemeronContainer>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_ephemeron_container)),
        );
    }

    pub unsafe fn trace_as_root_plain_ephemeron_container(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<EphemeronKey, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_ephemeron_key(&self, raw: Ptr<EphemeronKey>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_ephemeron_key)),
        );
    }

    pub unsafe fn trace_as_root_plain_ephemeron_key(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<GCedWithWeakMember, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_weak_member(&self, raw: Ptr<GCedWithWeakMember>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced_with_weak_member)),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced_with_weak_member(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicPersistent<MicrotaskQueue, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_microtask_queue(&self, raw: Ptr<MicrotaskQueue>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_microtask_queue)),
        );
    }
}

impl BasicPersistent<Cloner, WeakPersistentPolicy> {
    pub unsafe fn trace_as_root_plain_cloner_weak_persistent(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign(&self, ptr: Ptr<Cloner>) {
        if self.is_valid() {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<Cloner>() {
                // Simply assign the pointer reusing the existing node.
                self.p().cast::<PersistentBase>().set_value(ptr.cast());
                return;
            }
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .free_node(self.p().cast::<PersistentBase>().get_node());
            self.p().cast::<PersistentBase>().set_node(Ptr::null());
        }
        self.p().cast::<PersistentBase>().set_value(ptr.cast());
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_cloner_weak_persistent)),
        );
    }
}

impl BasicPersistent<DestructionCounter, WeakPersistentPolicy> {
    pub unsafe fn trace_as_root_plain_destruction_counter(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign(&self, ptr: Ptr<DestructionCounter>) {
        if self.is_valid() {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<DestructionCounter>() {
                // Simply assign the pointer reusing the existing node.
                self.p().cast::<PersistentBase>().set_value(ptr.cast());
                return;
            }
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .free_node(self.p().cast::<PersistentBase>().get_node());
            self.p().cast::<PersistentBase>().set_node(Ptr::null());
        }
        self.p().cast::<PersistentBase>().set_value(ptr.cast());
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_destruction_counter)),
        );
    }
}

impl BasicPersistent<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy> {
    pub unsafe fn trace_as_root_plain_ephemeron_holder_for_key_with_callback(
        p0: *mut RootVisitor,
        p1: *const rt::c_void,
    ) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign(&self, ptr: Ptr<EphemeronHolderForKeyWithCallback>) {
        if self.is_valid() {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<EphemeronHolderForKeyWithCallback>() {
                // Simply assign the pointer reusing the existing node.
                self.p().cast::<PersistentBase>().set_value(ptr.cast());
                return;
            }
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .free_node(self.p().cast::<PersistentBase>().get_node());
            self.p().cast::<PersistentBase>().set_node(Ptr::null());
        }
        self.p().cast::<PersistentBase>().set_value(ptr.cast());
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_ephemeron_holder_for_key_with_callback)),
        );
    }
}

impl BasicPersistent<heap_page_unittest::GCed<131072>, StrongPersistentPolicy> {
    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign(&self, ptr: Ptr<heap_page_unittest::GCed<131072>>) {
        if self.is_valid() {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<heap_page_unittest::GCed<131072>>() {
                // Simply assign the pointer reusing the existing node.
                self.p().cast::<PersistentBase>().set_value(ptr.cast());
                return;
            }
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .free_node(self.p().cast::<PersistentBase>().get_node());
            self.p().cast::<PersistentBase>().set_node(Ptr::null());
        }
        self.p().cast::<PersistentBase>().set_value(ptr.cast());
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }
}

impl BasicPersistent<heap_page_unittest::GCed<8>, StrongPersistentPolicy> {
    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign(&self, ptr: Ptr<heap_page_unittest::GCed<8>>) {
        if self.is_valid() {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<heap_page_unittest::GCed<8>>() {
                // Simply assign the pointer reusing the existing node.
                self.p().cast::<PersistentBase>().set_value(ptr.cast());
                return;
            }
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .free_node(self.p().cast::<PersistentBase>().get_node());
            self.p().cast::<PersistentBase>().set_node(Ptr::null());
        }
        self.p().cast::<PersistentBase>().set_value(ptr.cast());
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }
}

impl BasicPersistent<WrappedData, StrongPersistentPolicy> {
    pub unsafe fn trace_as_root_plain_wrapped_data(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign(&self, ptr: Ptr<WrappedData>) {
        if self.is_valid() {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<WrappedData>() {
                // Simply assign the pointer reusing the existing node.
                self.p().cast::<PersistentBase>().set_value(ptr.cast());
                return;
            }
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .free_node(self.p().cast::<PersistentBase>().get_node());
            self.p().cast::<PersistentBase>().set_node(Ptr::null());
        }
        self.p().cast::<PersistentBase>().set_value(ptr.cast());
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_wrapped_data)),
        );
    }
}

pub unsafe fn eq(
    p1: Ptr<BasicPersistent<SuperClass, StrongPersistentPolicy>>,
    p2: Ptr<BasicPersistent<SubClass, StrongPersistentPolicy>>,
) -> bool {
    p1.get() == p2.get().cast()
}
