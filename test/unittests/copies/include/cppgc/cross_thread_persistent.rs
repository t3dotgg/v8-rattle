// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/cross-thread-persistent.h

use crate::include::cppgc::cross_thread_persistent::{BasicCrossThreadPersistent, CrossThreadPersistentBase, UnsafeCtorTag};
use crate::include::cppgc::internal::persistent_node::PersistentRegionLock;
use crate::include::cppgc::internal::pointer_policies::{
    KeepLocationPolicy, StrongCrossThreadPersistentPolicy, WeakCrossThreadPersistentPolicy,
};
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::source_location;
use crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_449_VALUE;
use crate::test_::unittests::heap::cppgc::{cross_thread_persistent_unittest, sweeper_unittest};
use crate::test_::unittests::heap::cppgc::heap_unittest::Cloner;
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{Child, DerivedGCed, GCed, Parent};
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest;
use rt::{Place as _, Ptr, Text as _};

impl BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_const(&self, raw: Ptr<GCed>, loc: SourceLocation) {
        *self.p().cast::<CrossThreadPersistentBase>().m() = CrossThreadPersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw.cast()) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = StrongCrossThreadPersistentPolicy::get_persistent_region(raw.cast());
        self.base_cross_thread_persistent_base
            .set_node(region.allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced_const)));
    }

    #[inline]
    pub unsafe fn construct_g_ced(&self, raw: Ptr<GCed>, loc: SourceLocation) {
        *self.p().cast::<CrossThreadPersistentBase>().m() = CrossThreadPersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw.cast()) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = StrongCrossThreadPersistentPolicy::get_persistent_region(raw.cast());
        self.base_cross_thread_persistent_base
            .set_node(region.allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)));
    }

    pub unsafe fn trace_as_root_plain_g_ced_const(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: Ptr<RootVisitor>, ptr: Ptr<rt::c_void>) {
        root_visitor.trace_g_ced_basic_cross_thread_persistent(ptr.cast());
    }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root_g_ced(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign_unsafe(&self, ptr: Ptr<GCed>) {
        let mut old_value = self.base_cross_thread_persistent_base.get_value();
        if Self::is_valid(old_value) {
            rt::object!(guard = PersistentRegionLock::construct());
            old_value = self.base_cross_thread_persistent_base.get_value();
            // The fast path check (is_valid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::is_valid(old_value) {
                let region = StrongCrossThreadPersistentPolicy::get_persistent_region(old_value);
                if Self::is_valid(ptr.cast())
                    && region == StrongCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
                {
                    self.base_cross_thread_persistent_base.set_value(ptr.cast());
                    return;
                }
                region.free_node(self.base_cross_thread_persistent_base.get_node());
                self.base_cross_thread_persistent_base.set_node(Ptr::null());
            }
        }
        self.base_cross_thread_persistent_base.set_value(ptr.cast());
        if !Self::is_valid(ptr.cast()) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        self.base_cross_thread_persistent_base.set_node(
            StrongCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }

    #[inline]
    pub unsafe fn assign_safe(&self, p1: Ptr<PersistentRegionLock>, ptr: Ptr<GCed>) {
        PersistentRegionLock::assert_locked();
        let old_value = self.base_cross_thread_persistent_base.get_value();
        if Self::is_valid(old_value) {
            let region = StrongCrossThreadPersistentPolicy::get_persistent_region(old_value);
            if Self::is_valid(ptr.cast())
                && region == StrongCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
            {
                self.base_cross_thread_persistent_base.set_value(ptr.cast());
                return;
            }
            region.free_node(self.base_cross_thread_persistent_base.get_node());
            self.base_cross_thread_persistent_base.set_node(Ptr::null());
        }
        self.base_cross_thread_persistent_base.set_value(ptr.cast());
        if !Self::is_valid(ptr.cast()) {
            return;
        }
        self.base_cross_thread_persistent_base.set_node(
            StrongCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }
}

impl BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_const(&self, raw: Ptr<GCed>, loc: SourceLocation) {
        *self.p().cast::<CrossThreadPersistentBase>().m() = CrossThreadPersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw.cast()) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = WeakCrossThreadPersistentPolicy::get_persistent_region(raw.cast());
        self.base_cross_thread_persistent_base
            .set_node(region.allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced_const)));
    }

    #[inline]
    pub unsafe fn construct_g_ced(&self, raw: Ptr<GCed>, loc: SourceLocation) {
        *self.p().cast::<CrossThreadPersistentBase>().m() = CrossThreadPersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw.cast()) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = WeakCrossThreadPersistentPolicy::get_persistent_region(raw.cast());
        self.base_cross_thread_persistent_base
            .set_node(region.allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)));
    }

    #[inline]
    pub unsafe fn lock(&self, ret: Ptr<BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>>) {
        ret.construct_with_other(
            self.p(),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_449_VALUE.p() }),
        );
    }

    pub unsafe fn trace_as_root_plain_g_ced_const(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: Ptr<RootVisitor>, ptr: Ptr<rt::c_void>) {
        root_visitor.trace_g_ced_basic_cross_thread_persistent_3(ptr.cast());
    }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root_g_ced(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign_unsafe(&self, ptr: Ptr<GCed>) {
        let mut old_value = self.base_cross_thread_persistent_base.get_value();
        if Self::is_valid(old_value) {
            rt::object!(guard = PersistentRegionLock::construct());
            old_value = self.base_cross_thread_persistent_base.get_value();
            // The fast path check (is_valid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::is_valid(old_value) {
                let region = WeakCrossThreadPersistentPolicy::get_persistent_region(old_value);
                if Self::is_valid(ptr.cast())
                    && region == WeakCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
                {
                    self.base_cross_thread_persistent_base.set_value(ptr.cast());
                    return;
                }
                region.free_node(self.base_cross_thread_persistent_base.get_node());
                self.base_cross_thread_persistent_base.set_node(Ptr::null());
            }
        }
        self.base_cross_thread_persistent_base.set_value(ptr.cast());
        if !Self::is_valid(ptr.cast()) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        self.base_cross_thread_persistent_base.set_node(
            WeakCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }

    #[inline]
    pub unsafe fn assign_safe(&self, p1: Ptr<PersistentRegionLock>, ptr: Ptr<GCed>) {
        PersistentRegionLock::assert_locked();
        let old_value = self.base_cross_thread_persistent_base.get_value();
        if Self::is_valid(old_value) {
            let region = WeakCrossThreadPersistentPolicy::get_persistent_region(old_value);
            if Self::is_valid(ptr.cast())
                && region == WeakCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
            {
                self.base_cross_thread_persistent_base.set_value(ptr.cast());
                return;
            }
            region.free_node(self.base_cross_thread_persistent_base.get_node());
            self.base_cross_thread_persistent_base.set_node(Ptr::null());
        }
        self.base_cross_thread_persistent_base.set_value(ptr.cast());
        if !Self::is_valid(ptr.cast()) {
            return;
        }
        self.base_cross_thread_persistent_base.set_node(
            WeakCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }
}

impl BasicCrossThreadPersistent<DerivedGCed, StrongCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_derived_g_ced(&self, raw: Ptr<DerivedGCed>, loc: SourceLocation) {
        *self.p().cast::<CrossThreadPersistentBase>().m() = CrossThreadPersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw.cast()) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = StrongCrossThreadPersistentPolicy::get_persistent_region(raw.cast());
        self.base_cross_thread_persistent_base
            .set_node(region.allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_derived_g_ced)));
    }

    pub unsafe fn trace_as_root_plain_derived_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicCrossThreadPersistent<DerivedGCed, WeakCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_derived_g_ced(&self, raw: Ptr<DerivedGCed>, loc: SourceLocation) {
        *self.p().cast::<CrossThreadPersistentBase>().m() = CrossThreadPersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw.cast()) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = WeakCrossThreadPersistentPolicy::get_persistent_region(raw.cast());
        self.base_cross_thread_persistent_base
            .set_node(region.allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_derived_g_ced)));
    }

    pub unsafe fn trace_as_root_plain_derived_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicCrossThreadPersistent<cross_thread_persistent_unittest::GCed, StrongCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced(&self, raw: Ptr<cross_thread_persistent_unittest::GCed>, loc: SourceLocation) {
        *self.p().cast::<CrossThreadPersistentBase>().m() = CrossThreadPersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw.cast()) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = StrongCrossThreadPersistentPolicy::get_persistent_region(raw.cast());
        self.base_cross_thread_persistent_base
            .set_node(region.allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)));
    }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign_safe(&self, p1: Ptr<PersistentRegionLock>, ptr: Ptr<cross_thread_persistent_unittest::GCed>) {
        PersistentRegionLock::assert_locked();
        let old_value = self.base_cross_thread_persistent_base.get_value();
        if Self::is_valid(old_value) {
            let region = StrongCrossThreadPersistentPolicy::get_persistent_region(old_value);
            if Self::is_valid(ptr.cast())
                && region == StrongCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
            {
                self.base_cross_thread_persistent_base.set_value(ptr.cast());
                return;
            }
            region.free_node(self.base_cross_thread_persistent_base.get_node());
            self.base_cross_thread_persistent_base.set_node(Ptr::null());
        }
        self.base_cross_thread_persistent_base.set_value(ptr.cast());
        if !Self::is_valid(ptr.cast()) {
            return;
        }
        self.base_cross_thread_persistent_base.set_node(
            StrongCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }
}

impl BasicCrossThreadPersistent<cross_thread_persistent_unittest::GCed, WeakCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced(&self, raw: Ptr<cross_thread_persistent_unittest::GCed>, loc: SourceLocation) {
        *self.p().cast::<CrossThreadPersistentBase>().m() = CrossThreadPersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw.cast()) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = WeakCrossThreadPersistentPolicy::get_persistent_region(raw.cast());
        self.base_cross_thread_persistent_base
            .set_node(region.allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)));
    }

    #[inline]
    pub unsafe fn deref(&self) -> Ptr<cross_thread_persistent_unittest::GCed> { self.get() }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign_safe(&self, p1: Ptr<PersistentRegionLock>, ptr: Ptr<cross_thread_persistent_unittest::GCed>) {
        PersistentRegionLock::assert_locked();
        let old_value = self.base_cross_thread_persistent_base.get_value();
        if Self::is_valid(old_value) {
            let region = WeakCrossThreadPersistentPolicy::get_persistent_region(old_value);
            if Self::is_valid(ptr.cast())
                && region == WeakCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
            {
                self.base_cross_thread_persistent_base.set_value(ptr.cast());
                return;
            }
            region.free_node(self.base_cross_thread_persistent_base.get_node());
            self.base_cross_thread_persistent_base.set_node(Ptr::null());
        }
        self.base_cross_thread_persistent_base.set_value(ptr.cast());
        if !Self::is_valid(ptr.cast()) {
            return;
        }
        self.base_cross_thread_persistent_base.set_node(
            WeakCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }
}

impl BasicCrossThreadPersistent<Parent, StrongCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_parent(&self, raw: Ptr<Parent>, loc: SourceLocation) {
        *self.p().cast::<CrossThreadPersistentBase>().m() = CrossThreadPersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw.cast()) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = StrongCrossThreadPersistentPolicy::get_persistent_region(raw.cast());
        self.base_cross_thread_persistent_base
            .set_node(region.allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_parent)));
    }

    pub unsafe fn trace_as_root_plain_parent(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign_safe(&self, p1: Ptr<PersistentRegionLock>, ptr: Ptr<Parent>) {
        PersistentRegionLock::assert_locked();
        let old_value = self.base_cross_thread_persistent_base.get_value();
        if Self::is_valid(old_value) {
            let region = StrongCrossThreadPersistentPolicy::get_persistent_region(old_value);
            if Self::is_valid(ptr.cast())
                && region == StrongCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
            {
                self.base_cross_thread_persistent_base.set_value(ptr.cast());
                return;
            }
            region.free_node(self.base_cross_thread_persistent_base.get_node());
            self.base_cross_thread_persistent_base.set_node(Ptr::null());
        }
        self.base_cross_thread_persistent_base.set_value(ptr.cast());
        if !Self::is_valid(ptr.cast()) {
            return;
        }
        self.base_cross_thread_persistent_base.set_node(
            StrongCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_parent)),
        );
    }
}

impl BasicCrossThreadPersistent<Parent, WeakCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_parent(&self, raw: Ptr<Parent>, loc: SourceLocation) {
        *self.p().cast::<CrossThreadPersistentBase>().m() = CrossThreadPersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw.cast()) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = WeakCrossThreadPersistentPolicy::get_persistent_region(raw.cast());
        self.base_cross_thread_persistent_base
            .set_node(region.allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_parent)));
    }

    pub unsafe fn trace_as_root_plain_parent(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign_safe(&self, p1: Ptr<PersistentRegionLock>, ptr: Ptr<Parent>) {
        PersistentRegionLock::assert_locked();
        let old_value = self.base_cross_thread_persistent_base.get_value();
        if Self::is_valid(old_value) {
            let region = WeakCrossThreadPersistentPolicy::get_persistent_region(old_value);
            if Self::is_valid(ptr.cast())
                && region == WeakCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
            {
                self.base_cross_thread_persistent_base.set_value(ptr.cast());
                return;
            }
            region.free_node(self.base_cross_thread_persistent_base.get_node());
            self.base_cross_thread_persistent_base.set_node(Ptr::null());
        }
        self.base_cross_thread_persistent_base.set_value(ptr.cast());
        if !Self::is_valid(ptr.cast()) {
            return;
        }
        self.base_cross_thread_persistent_base.set_node(
            WeakCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_parent)),
        );
    }
}

impl BasicCrossThreadPersistent<unified_heap_snapshot_unittest::GCed, StrongCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced(&self, raw: Ptr<unified_heap_snapshot_unittest::GCed>, loc: SourceLocation) {
        *self.p().cast::<CrossThreadPersistentBase>().m() = CrossThreadPersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw.cast()) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = StrongCrossThreadPersistentPolicy::get_persistent_region(raw.cast());
        self.base_cross_thread_persistent_base
            .set_node(region.allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)));
    }

    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicCrossThreadPersistent<Child, StrongCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_unsafe_ctor_tag(
        &self,
        p1: UnsafeCtorTag<StrongCrossThreadPersistentPolicy>,
        raw: Ptr<Child>,
        loc: SourceLocation,
    ) {
        *self.p().cast::<CrossThreadPersistentBase>().m() = CrossThreadPersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw.cast()) {
            return;
        }
        let region = StrongCrossThreadPersistentPolicy::get_persistent_region(raw.cast());
        self.base_cross_thread_persistent_base
            .set_node(region.allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_child)));
    }

    pub unsafe fn trace_as_root_plain_child(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_unsafe_ctor_tag(
        &self,
        p1: UnsafeCtorTag<WeakCrossThreadPersistentPolicy>,
        raw: Ptr<Child>,
        loc: SourceLocation,
    ) {
        *self.p().cast::<CrossThreadPersistentBase>().m() = CrossThreadPersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw.cast()) {
            return;
        }
        let region = WeakCrossThreadPersistentPolicy::get_persistent_region(raw.cast());
        self.base_cross_thread_persistent_base
            .set_node(region.allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_child)));
    }

    pub unsafe fn trace_as_root_plain_child(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl BasicCrossThreadPersistent<Cloner, StrongCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn trace_as_root_cloner(root_visitor: Ptr<RootVisitor>, ptr: Ptr<rt::c_void>) {
        root_visitor.trace_cloner_basic_cross_thread_persistent(ptr.cast());
    }

    pub unsafe fn trace_as_root_plain_cloner(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root_cloner(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign_unsafe(&self, ptr: Ptr<Cloner>) {
        let mut old_value = self.base_cross_thread_persistent_base.get_value();
        if Self::is_valid(old_value) {
            rt::object!(guard = PersistentRegionLock::construct());
            old_value = self.base_cross_thread_persistent_base.get_value();
            // The fast path check (is_valid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::is_valid(old_value) {
                let region = StrongCrossThreadPersistentPolicy::get_persistent_region(old_value);
                if Self::is_valid(ptr.cast())
                    && region == StrongCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
                {
                    self.base_cross_thread_persistent_base.set_value(ptr.cast());
                    return;
                }
                region.free_node(self.base_cross_thread_persistent_base.get_node());
                self.base_cross_thread_persistent_base.set_node(Ptr::null());
            }
        }
        self.base_cross_thread_persistent_base.set_value(ptr.cast());
        if !Self::is_valid(ptr.cast()) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        self.base_cross_thread_persistent_base.set_node(
            StrongCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_cloner)),
        );
    }
}

impl BasicCrossThreadPersistent<Cloner, WeakCrossThreadPersistentPolicy> {
    pub unsafe fn trace_as_root_plain_cloner(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign_unsafe(&self, ptr: Ptr<Cloner>) {
        let mut old_value = self.base_cross_thread_persistent_base.get_value();
        if Self::is_valid(old_value) {
            rt::object!(guard = PersistentRegionLock::construct());
            old_value = self.base_cross_thread_persistent_base.get_value();
            // The fast path check (is_valid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::is_valid(old_value) {
                let region = WeakCrossThreadPersistentPolicy::get_persistent_region(old_value);
                if Self::is_valid(ptr.cast())
                    && region == WeakCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
                {
                    self.base_cross_thread_persistent_base.set_value(ptr.cast());
                    return;
                }
                region.free_node(self.base_cross_thread_persistent_base.get_node());
                self.base_cross_thread_persistent_base.set_node(Ptr::null());
            }
        }
        self.base_cross_thread_persistent_base.set_value(ptr.cast());
        if !Self::is_valid(ptr.cast()) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        self.base_cross_thread_persistent_base.set_node(
            WeakCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_cloner)),
        );
    }
}

impl BasicCrossThreadPersistent<sweeper_unittest::GCed<1>, StrongCrossThreadPersistentPolicy> {
    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign_unsafe(&self, ptr: Ptr<sweeper_unittest::GCed<1>>) {
        let mut old_value = self.base_cross_thread_persistent_base.get_value();
        if Self::is_valid(old_value) {
            rt::object!(guard = PersistentRegionLock::construct());
            old_value = self.base_cross_thread_persistent_base.get_value();
            // The fast path check (is_valid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::is_valid(old_value) {
                let region = StrongCrossThreadPersistentPolicy::get_persistent_region(old_value);
                if Self::is_valid(ptr.cast())
                    && region == StrongCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
                {
                    self.base_cross_thread_persistent_base.set_value(ptr.cast());
                    return;
                }
                region.free_node(self.base_cross_thread_persistent_base.get_node());
                self.base_cross_thread_persistent_base.set_node(Ptr::null());
            }
        }
        self.base_cross_thread_persistent_base.set_value(ptr.cast());
        if !Self::is_valid(ptr.cast()) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        self.base_cross_thread_persistent_base.set_node(
            StrongCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }
}

impl BasicCrossThreadPersistent<sweeper_unittest::GCed<1>, WeakCrossThreadPersistentPolicy> {
    pub unsafe fn trace_as_root_plain_g_ced(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign_unsafe(&self, ptr: Ptr<sweeper_unittest::GCed<1>>) {
        let mut old_value = self.base_cross_thread_persistent_base.get_value();
        if Self::is_valid(old_value) {
            rt::object!(guard = PersistentRegionLock::construct());
            old_value = self.base_cross_thread_persistent_base.get_value();
            // The fast path check (is_valid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::is_valid(old_value) {
                let region = WeakCrossThreadPersistentPolicy::get_persistent_region(old_value);
                if Self::is_valid(ptr.cast())
                    && region == WeakCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
                {
                    self.base_cross_thread_persistent_base.set_value(ptr.cast());
                    return;
                }
                region.free_node(self.base_cross_thread_persistent_base.get_node());
                self.base_cross_thread_persistent_base.set_node(Ptr::null());
            }
        }
        self.base_cross_thread_persistent_base.set_value(ptr.cast());
        if !Self::is_valid(ptr.cast()) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        self.base_cross_thread_persistent_base.set_node(
            WeakCrossThreadPersistentPolicy::get_persistent_region(ptr.cast())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_g_ced)),
        );
    }
}
