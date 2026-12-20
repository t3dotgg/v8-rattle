// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/cross-thread-persistent.h

use crate::include::cppgc::cross_thread_persistent::{
    BasicCrossThreadPersistent, BasicCrossThreadPersistentStrongCrossThreadPersistentPolicy,
    BasicCrossThreadPersistentWeakCrossThreadPersistentPolicy, CrossThreadPersistentBase, UnsafeCtorTag,
};
use crate::include::cppgc::internal::persistent_node::{CrossThreadPersistentRegion, PersistentNode, PersistentRegionLock};
use crate::include::cppgc::internal::pointer_policies::{
    KeepLocationPolicy, StrongCrossThreadPersistentPolicy, WeakCrossThreadPersistentPolicy,
};
use crate::include::cppgc::persistent::PersistentBase;
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::source_location;
use crate::test_::unittests::copies::lib::source_location::SOURCE_LOCATION_IMPL_359_VALUE;
use crate::test_::unittests::heap::cppgc::{cross_thread_persistent_unittest, sweeper_unittest};
use crate::test_::unittests::heap::cppgc::heap_unittest::Cloner;
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{Child, DerivedGCed, GCed, Parent};
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest;

impl BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_const(this: *mut Self, raw: *const GCed, loc: SourceLocation) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::with_raw(raw as *const rt::c_void);
        (*this).base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw as *const rt::c_void) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = StrongCrossThreadPersistentPolicy::get_persistent_region(raw as *const rt::c_void);
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                region,
                this as *mut rt::c_void,
                Some(Self::trace_as_root_g_ced_const),
            ),
        );
    }

    #[inline]
    pub unsafe fn construct_g_ced(this: *mut Self, raw: *mut GCed, loc: SourceLocation) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::with_raw(raw as *const rt::c_void);
        (*this).base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw as *const rt::c_void) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = StrongCrossThreadPersistentPolicy::get_persistent_region(raw as *const rt::c_void);
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                region,
                this as *mut rt::c_void,
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced_const(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_g_ced_basic_cross_thread_persistent(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_g_ced_basic_cross_thread_persistent_2(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign_unsafe(this: *mut Self, ptr: *mut GCed) {
        let mut old_value = PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base);
        if Self::is_valid(old_value) {
            rt::object!(guard = PersistentRegionLock::construct());
            old_value = PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base);
            // The fast path check (is_valid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::is_valid(old_value) {
                let region = StrongCrossThreadPersistentPolicy::get_persistent_region(old_value);
                if Self::is_valid(ptr as *const rt::c_void)
                    && region == StrongCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void)
                {
                    PersistentBase::set_value(
                        &raw mut (*this).base_cross_thread_persistent_base.base,
                        ptr as *const rt::c_void,
                    );
                    return;
                }
                CrossThreadPersistentRegion::free_node(
                    region,
                    PersistentBase::get_node(&raw const (*this).base_cross_thread_persistent_base.base),
                );
                PersistentBase::set_node(
                    &raw mut (*this).base_cross_thread_persistent_base.base,
                    std::ptr::null_mut::<PersistentNode>(),
                );
            }
        }
        PersistentBase::set_value(&raw mut (*this).base_cross_thread_persistent_base.base, ptr as *const rt::c_void);
        if !Self::is_valid(ptr as *const rt::c_void) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                StrongCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn assign_safe(this: *mut Self, p1: *mut PersistentRegionLock, ptr: *mut GCed) {
        PersistentRegionLock::assert_locked();
        let old_value = PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base);
        if Self::is_valid(old_value) {
            let region = StrongCrossThreadPersistentPolicy::get_persistent_region(old_value);
            if Self::is_valid(ptr as *const rt::c_void)
                && region == StrongCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void)
            {
                PersistentBase::set_value(
                    &raw mut (*this).base_cross_thread_persistent_base.base,
                    ptr as *const rt::c_void,
                );
                return;
            }
            CrossThreadPersistentRegion::free_node(
                region,
                PersistentBase::get_node(&raw const (*this).base_cross_thread_persistent_base.base),
            );
            PersistentBase::set_node(
                &raw mut (*this).base_cross_thread_persistent_base.base,
                std::ptr::null_mut::<PersistentNode>(),
            );
        }
        PersistentBase::set_value(&raw mut (*this).base_cross_thread_persistent_base.base, ptr as *const rt::c_void);
        if !Self::is_valid(ptr as *const rt::c_void) {
            return;
        }
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                StrongCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }
}

impl BasicCrossThreadPersistent<GCed, WeakCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_const(this: *mut Self, raw: *const GCed, loc: SourceLocation) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::with_raw(raw as *const rt::c_void);
        (*this).base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw as *const rt::c_void) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = WeakCrossThreadPersistentPolicy::get_persistent_region(raw as *const rt::c_void);
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                region,
                this as *mut rt::c_void,
                Some(Self::trace_as_root_g_ced_const),
            ),
        );
    }

    #[inline]
    pub unsafe fn construct_g_ced(this: *mut Self, raw: *mut GCed, loc: SourceLocation) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::with_raw(raw as *const rt::c_void);
        (*this).base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw as *const rt::c_void) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = WeakCrossThreadPersistentPolicy::get_persistent_region(raw as *const rt::c_void);
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                region,
                this as *mut rt::c_void,
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn lock(
        ret: *mut BasicCrossThreadPersistent<GCed, StrongCrossThreadPersistentPolicy>,
        this: *const Self,
    ) {
        BasicCrossThreadPersistent::<GCed, StrongCrossThreadPersistentPolicy>::construct_with_other::<
            GCed,
            WeakCrossThreadPersistentPolicy,
        >(ret, this, SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_359_VALUE.p() }));
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced_const(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_g_ced_basic_cross_thread_persistent_3(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_g_ced_basic_cross_thread_persistent_4(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign_unsafe(this: *mut Self, ptr: *mut GCed) {
        let mut old_value = PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base);
        if Self::is_valid(old_value) {
            rt::object!(guard = PersistentRegionLock::construct());
            old_value = PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base);
            // The fast path check (is_valid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::is_valid(old_value) {
                let region = WeakCrossThreadPersistentPolicy::get_persistent_region(old_value);
                if Self::is_valid(ptr as *const rt::c_void)
                    && region == WeakCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void)
                {
                    PersistentBase::set_value(
                        &raw mut (*this).base_cross_thread_persistent_base.base,
                        ptr as *const rt::c_void,
                    );
                    return;
                }
                CrossThreadPersistentRegion::free_node(
                    region,
                    PersistentBase::get_node(&raw const (*this).base_cross_thread_persistent_base.base),
                );
                PersistentBase::set_node(
                    &raw mut (*this).base_cross_thread_persistent_base.base,
                    std::ptr::null_mut::<PersistentNode>(),
                );
            }
        }
        PersistentBase::set_value(&raw mut (*this).base_cross_thread_persistent_base.base, ptr as *const rt::c_void);
        if !Self::is_valid(ptr as *const rt::c_void) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                WeakCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn assign_safe(this: *mut Self, p1: *mut PersistentRegionLock, ptr: *mut GCed) {
        PersistentRegionLock::assert_locked();
        let old_value = PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base);
        if Self::is_valid(old_value) {
            let region = WeakCrossThreadPersistentPolicy::get_persistent_region(old_value);
            if Self::is_valid(ptr as *const rt::c_void)
                && region == WeakCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void)
            {
                PersistentBase::set_value(
                    &raw mut (*this).base_cross_thread_persistent_base.base,
                    ptr as *const rt::c_void,
                );
                return;
            }
            CrossThreadPersistentRegion::free_node(
                region,
                PersistentBase::get_node(&raw const (*this).base_cross_thread_persistent_base.base),
            );
            PersistentBase::set_node(
                &raw mut (*this).base_cross_thread_persistent_base.base,
                std::ptr::null_mut::<PersistentNode>(),
            );
        }
        PersistentBase::set_value(&raw mut (*this).base_cross_thread_persistent_base.base, ptr as *const rt::c_void);
        if !Self::is_valid(ptr as *const rt::c_void) {
            return;
        }
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                WeakCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }
}

impl BasicCrossThreadPersistent<DerivedGCed, StrongCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_derived_g_ced(this: *mut Self, raw: *mut DerivedGCed, loc: SourceLocation) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::with_raw(raw as *const rt::c_void);
        (*this).base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw as *const rt::c_void) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = StrongCrossThreadPersistentPolicy::get_persistent_region(raw as *const rt::c_void);
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                region,
                this as *mut rt::c_void,
                Some(Self::trace_as_root_derived_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_derived_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_basic_cross_thread_persistent::<DerivedGCed>(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent<DerivedGCed, WeakCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_derived_g_ced(this: *mut Self, raw: *mut DerivedGCed, loc: SourceLocation) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::with_raw(raw as *const rt::c_void);
        (*this).base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw as *const rt::c_void) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = WeakCrossThreadPersistentPolicy::get_persistent_region(raw as *const rt::c_void);
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                region,
                this as *mut rt::c_void,
                Some(Self::trace_as_root_derived_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_derived_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_derived_g_ced_basic_cross_thread_persistent(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent<cross_thread_persistent_unittest::GCed, StrongCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced(
        this: *mut Self,
        raw: *mut cross_thread_persistent_unittest::GCed,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::with_raw(raw as *const rt::c_void);
        (*this).base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw as *const rt::c_void) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = StrongCrossThreadPersistentPolicy::get_persistent_region(raw as *const rt::c_void);
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                region,
                this as *mut rt::c_void,
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_basic_cross_thread_persistent::<cross_thread_persistent_unittest::GCed>(
            root_visitor,
            ptr as *const Self,
        );
    }

    #[inline]
    pub unsafe fn assign_safe(
        this: *mut Self,
        p1: *mut PersistentRegionLock,
        ptr: *mut cross_thread_persistent_unittest::GCed,
    ) {
        PersistentRegionLock::assert_locked();
        let old_value = PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base);
        if Self::is_valid(old_value) {
            let region = StrongCrossThreadPersistentPolicy::get_persistent_region(old_value);
            if Self::is_valid(ptr as *const rt::c_void)
                && region == StrongCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void)
            {
                PersistentBase::set_value(
                    &raw mut (*this).base_cross_thread_persistent_base.base,
                    ptr as *const rt::c_void,
                );
                return;
            }
            CrossThreadPersistentRegion::free_node(
                region,
                PersistentBase::get_node(&raw const (*this).base_cross_thread_persistent_base.base),
            );
            PersistentBase::set_node(
                &raw mut (*this).base_cross_thread_persistent_base.base,
                std::ptr::null_mut::<PersistentNode>(),
            );
        }
        PersistentBase::set_value(&raw mut (*this).base_cross_thread_persistent_base.base, ptr as *const rt::c_void);
        if !Self::is_valid(ptr as *const rt::c_void) {
            return;
        }
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                StrongCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }
}

impl BasicCrossThreadPersistent<cross_thread_persistent_unittest::GCed, WeakCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced(
        this: *mut Self,
        raw: *mut cross_thread_persistent_unittest::GCed,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::with_raw(raw as *const rt::c_void);
        (*this).base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw as *const rt::c_void) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = WeakCrossThreadPersistentPolicy::get_persistent_region(raw as *const rt::c_void);
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                region,
                this as *mut rt::c_void,
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn deref(this: *const Self) -> *mut cross_thread_persistent_unittest::GCed { Self::get(this) }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_g_ced_basic_cross_thread_persistent_5(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign_safe(
        this: *mut Self,
        p1: *mut PersistentRegionLock,
        ptr: *mut cross_thread_persistent_unittest::GCed,
    ) {
        PersistentRegionLock::assert_locked();
        let old_value = PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base);
        if Self::is_valid(old_value) {
            let region = WeakCrossThreadPersistentPolicy::get_persistent_region(old_value);
            if Self::is_valid(ptr as *const rt::c_void)
                && region == WeakCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void)
            {
                PersistentBase::set_value(
                    &raw mut (*this).base_cross_thread_persistent_base.base,
                    ptr as *const rt::c_void,
                );
                return;
            }
            CrossThreadPersistentRegion::free_node(
                region,
                PersistentBase::get_node(&raw const (*this).base_cross_thread_persistent_base.base),
            );
            PersistentBase::set_node(
                &raw mut (*this).base_cross_thread_persistent_base.base,
                std::ptr::null_mut::<PersistentNode>(),
            );
        }
        PersistentBase::set_value(&raw mut (*this).base_cross_thread_persistent_base.base, ptr as *const rt::c_void);
        if !Self::is_valid(ptr as *const rt::c_void) {
            return;
        }
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                WeakCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }
}

impl BasicCrossThreadPersistent<Parent, StrongCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_parent(this: *mut Self, raw: *mut Parent, loc: SourceLocation) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::with_raw(raw as *const rt::c_void);
        (*this).base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw as *const rt::c_void) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = StrongCrossThreadPersistentPolicy::get_persistent_region(raw as *const rt::c_void);
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                region,
                this as *mut rt::c_void,
                Some(Self::trace_as_root_parent),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_parent(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_basic_cross_thread_persistent::<Parent>(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign_safe(this: *mut Self, p1: *mut PersistentRegionLock, ptr: *mut Parent) {
        PersistentRegionLock::assert_locked();
        let old_value = PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base);
        if Self::is_valid(old_value) {
            let region = StrongCrossThreadPersistentPolicy::get_persistent_region(old_value);
            if Self::is_valid(ptr as *const rt::c_void)
                && region == StrongCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void)
            {
                PersistentBase::set_value(
                    &raw mut (*this).base_cross_thread_persistent_base.base,
                    ptr as *const rt::c_void,
                );
                return;
            }
            CrossThreadPersistentRegion::free_node(
                region,
                PersistentBase::get_node(&raw const (*this).base_cross_thread_persistent_base.base),
            );
            PersistentBase::set_node(
                &raw mut (*this).base_cross_thread_persistent_base.base,
                std::ptr::null_mut::<PersistentNode>(),
            );
        }
        PersistentBase::set_value(&raw mut (*this).base_cross_thread_persistent_base.base, ptr as *const rt::c_void);
        if !Self::is_valid(ptr as *const rt::c_void) {
            return;
        }
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                StrongCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_parent),
            ),
        );
    }
}

impl BasicCrossThreadPersistent<Parent, WeakCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_parent(this: *mut Self, raw: *mut Parent, loc: SourceLocation) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::with_raw(raw as *const rt::c_void);
        (*this).base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw as *const rt::c_void) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = WeakCrossThreadPersistentPolicy::get_persistent_region(raw as *const rt::c_void);
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                region,
                this as *mut rt::c_void,
                Some(Self::trace_as_root_parent),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_parent(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_parent_basic_cross_thread_persistent(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign_safe(this: *mut Self, p1: *mut PersistentRegionLock, ptr: *mut Parent) {
        PersistentRegionLock::assert_locked();
        let old_value = PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base);
        if Self::is_valid(old_value) {
            let region = WeakCrossThreadPersistentPolicy::get_persistent_region(old_value);
            if Self::is_valid(ptr as *const rt::c_void)
                && region == WeakCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void)
            {
                PersistentBase::set_value(
                    &raw mut (*this).base_cross_thread_persistent_base.base,
                    ptr as *const rt::c_void,
                );
                return;
            }
            CrossThreadPersistentRegion::free_node(
                region,
                PersistentBase::get_node(&raw const (*this).base_cross_thread_persistent_base.base),
            );
            PersistentBase::set_node(
                &raw mut (*this).base_cross_thread_persistent_base.base,
                std::ptr::null_mut::<PersistentNode>(),
            );
        }
        PersistentBase::set_value(&raw mut (*this).base_cross_thread_persistent_base.base, ptr as *const rt::c_void);
        if !Self::is_valid(ptr as *const rt::c_void) {
            return;
        }
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                WeakCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_parent),
            ),
        );
    }
}

impl BasicCrossThreadPersistent<unified_heap_snapshot_unittest::GCed, StrongCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced(
        this: *mut Self,
        raw: *mut unified_heap_snapshot_unittest::GCed,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::with_raw(raw as *const rt::c_void);
        (*this).base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw as *const rt::c_void) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        let region = StrongCrossThreadPersistentPolicy::get_persistent_region(raw as *const rt::c_void);
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                region,
                this as *mut rt::c_void,
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_basic_cross_thread_persistent::<unified_heap_snapshot_unittest::GCed>(
            root_visitor,
            ptr as *const Self,
        );
    }
}

impl BasicCrossThreadPersistent<Child, StrongCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_unsafe_ctor_tag(
        this: *mut Self,
        p1: UnsafeCtorTag<StrongCrossThreadPersistentPolicy>,
        raw: *mut Child,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::with_raw(raw as *const rt::c_void);
        (*this).base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw as *const rt::c_void) {
            return;
        }
        let region = StrongCrossThreadPersistentPolicy::get_persistent_region(raw as *const rt::c_void);
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                region,
                this as *mut rt::c_void,
                Some(Self::trace_as_root_child),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_child(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_basic_cross_thread_persistent::<Child>(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent<Child, WeakCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_unsafe_ctor_tag(
        this: *mut Self,
        p1: UnsafeCtorTag<WeakCrossThreadPersistentPolicy>,
        raw: *mut Child,
        loc: SourceLocation,
    ) {
        *(this as *mut CrossThreadPersistentBase) = CrossThreadPersistentBase::with_raw(raw as *const rt::c_void);
        (*this).base_location_policy = KeepLocationPolicy::with_location(loc);
        if !Self::is_valid(raw as *const rt::c_void) {
            return;
        }
        let region = WeakCrossThreadPersistentPolicy::get_persistent_region(raw as *const rt::c_void);
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                region,
                this as *mut rt::c_void,
                Some(Self::trace_as_root_child),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_child(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_child_basic_cross_thread_persistent(root_visitor, ptr as *const Self);
    }
}

impl BasicCrossThreadPersistent<Cloner, StrongCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn trace_as_root_cloner(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_cloner_basic_cross_thread_persistent(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign_unsafe(this: *mut Self, ptr: *mut Cloner) {
        let mut old_value = PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base);
        if Self::is_valid(old_value) {
            rt::object!(guard = PersistentRegionLock::construct());
            old_value = PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base);
            // The fast path check (is_valid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::is_valid(old_value) {
                let region = StrongCrossThreadPersistentPolicy::get_persistent_region(old_value);
                if Self::is_valid(ptr as *const rt::c_void)
                    && region == StrongCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void)
                {
                    PersistentBase::set_value(
                        &raw mut (*this).base_cross_thread_persistent_base.base,
                        ptr as *const rt::c_void,
                    );
                    return;
                }
                CrossThreadPersistentRegion::free_node(
                    region,
                    PersistentBase::get_node(&raw const (*this).base_cross_thread_persistent_base.base),
                );
                PersistentBase::set_node(
                    &raw mut (*this).base_cross_thread_persistent_base.base,
                    std::ptr::null_mut::<PersistentNode>(),
                );
            }
        }
        PersistentBase::set_value(&raw mut (*this).base_cross_thread_persistent_base.base, ptr as *const rt::c_void);
        if !Self::is_valid(ptr as *const rt::c_void) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                StrongCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_cloner),
            ),
        );
    }
}

impl BasicCrossThreadPersistent<Cloner, WeakCrossThreadPersistentPolicy> {
    #[inline]
    pub unsafe fn trace_as_root_cloner(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_cloner_basic_cross_thread_persistent_2(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign_unsafe(this: *mut Self, ptr: *mut Cloner) {
        let mut old_value = PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base);
        if Self::is_valid(old_value) {
            rt::object!(guard = PersistentRegionLock::construct());
            old_value = PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base);
            // The fast path check (is_valid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::is_valid(old_value) {
                let region = WeakCrossThreadPersistentPolicy::get_persistent_region(old_value);
                if Self::is_valid(ptr as *const rt::c_void)
                    && region == WeakCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void)
                {
                    PersistentBase::set_value(
                        &raw mut (*this).base_cross_thread_persistent_base.base,
                        ptr as *const rt::c_void,
                    );
                    return;
                }
                CrossThreadPersistentRegion::free_node(
                    region,
                    PersistentBase::get_node(&raw const (*this).base_cross_thread_persistent_base.base),
                );
                PersistentBase::set_node(
                    &raw mut (*this).base_cross_thread_persistent_base.base,
                    std::ptr::null_mut::<PersistentNode>(),
                );
            }
        }
        PersistentBase::set_value(&raw mut (*this).base_cross_thread_persistent_base.base, ptr as *const rt::c_void);
        if !Self::is_valid(ptr as *const rt::c_void) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                WeakCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_cloner),
            ),
        );
    }
}

impl BasicCrossThreadPersistentStrongCrossThreadPersistentPolicy {
    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_basic_cross_thread_persistent::<sweeper_unittest::GCed<1>>(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign_unsafe(this: *mut Self, ptr: *mut sweeper_unittest::GCed<1>) {
        let mut old_value = PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base);
        if Self::is_valid(old_value) {
            rt::object!(guard = PersistentRegionLock::construct());
            old_value = PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base);
            // The fast path check (is_valid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::is_valid(old_value) {
                let region = StrongCrossThreadPersistentPolicy::get_persistent_region(old_value);
                if Self::is_valid(ptr as *const rt::c_void)
                    && region == StrongCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void)
                {
                    PersistentBase::set_value(
                        &raw mut (*this).base_cross_thread_persistent_base.base,
                        ptr as *const rt::c_void,
                    );
                    return;
                }
                CrossThreadPersistentRegion::free_node(
                    region,
                    PersistentBase::get_node(&raw const (*this).base_cross_thread_persistent_base.base),
                );
                PersistentBase::set_node(
                    &raw mut (*this).base_cross_thread_persistent_base.base,
                    std::ptr::null_mut::<PersistentNode>(),
                );
            }
        }
        PersistentBase::set_value(&raw mut (*this).base_cross_thread_persistent_base.base, ptr as *const rt::c_void);
        if !Self::is_valid(ptr as *const rt::c_void) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                StrongCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }
}

impl BasicCrossThreadPersistentWeakCrossThreadPersistentPolicy {
    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_g_ced_basic_cross_thread_persistent_6(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign_unsafe(this: *mut Self, ptr: *mut sweeper_unittest::GCed<1>) {
        let mut old_value = PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base);
        if Self::is_valid(old_value) {
            rt::object!(guard = PersistentRegionLock::construct());
            old_value = PersistentBase::get_value(&raw const (*this).base_cross_thread_persistent_base.base);
            // The fast path check (is_valid()) does not acquire the lock. Reload
            // the value to ensure the reference has not been cleared.
            if Self::is_valid(old_value) {
                let region = WeakCrossThreadPersistentPolicy::get_persistent_region(old_value);
                if Self::is_valid(ptr as *const rt::c_void)
                    && region == WeakCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void)
                {
                    PersistentBase::set_value(
                        &raw mut (*this).base_cross_thread_persistent_base.base,
                        ptr as *const rt::c_void,
                    );
                    return;
                }
                CrossThreadPersistentRegion::free_node(
                    region,
                    PersistentBase::get_node(&raw const (*this).base_cross_thread_persistent_base.base),
                );
                PersistentBase::set_node(
                    &raw mut (*this).base_cross_thread_persistent_base.base,
                    std::ptr::null_mut::<PersistentNode>(),
                );
            }
        }
        PersistentBase::set_value(&raw mut (*this).base_cross_thread_persistent_base.base, ptr as *const rt::c_void);
        if !Self::is_valid(ptr as *const rt::c_void) {
            return;
        }
        rt::object!(guard = PersistentRegionLock::construct());
        PersistentBase::set_node(
            &raw mut (*this).base_cross_thread_persistent_base.base,
            CrossThreadPersistentRegion::allocate_node(
                WeakCrossThreadPersistentPolicy::get_persistent_region(ptr as *const rt::c_void),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }
}
