// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/persistent.h

use crate::include::cppgc::internal::persistent_node::{PersistentNode, PersistentRegion};
use crate::include::cppgc::internal::pointer_policies::{KeepLocationPolicy, StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::persistent::{BasicPersistent, PersistentBase};
use crate::include::cppgc::sentinel_pointer::SENTINEL_POINTER;
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_source_location::SourceLocation;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::test_::unittests::copies::heap::cppgc::minor_gc_unittest::NestedInConstructionWithYoungRef;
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
    GCType, GCedWithCustomWeakCallback, GCedWithInlinedArray, InConstructionWithYoungRef, Large, SimpleGCed, Small,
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

impl BasicPersistent<GCed, StrongPersistentPolicy> {
    /// Raw value constructors.
    #[inline]
    pub unsafe fn construct_g_ced_ptr_const(this: *mut Self, raw: *const GCed, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced_const),
            ),
        );
    }

    #[inline]
    pub unsafe fn construct_g_ced_ptr(this: *mut Self, raw: *mut GCed, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced_const(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_g_ced_basic_persistent(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_g_ced_basic_persistent_2(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut GCed) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_g_ced_ptr::<GCed>() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::free_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }
}

impl BasicPersistent<GCed, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr_const(this: *mut Self, raw: *const GCed, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced_const),
            ),
        );
    }

    #[inline]
    pub unsafe fn construct_g_ced_ptr(this: *mut Self, raw: *mut GCed, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced_const(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_g_ced_basic_persistent_3(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_g_ced_basic_persistent_6(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut GCed) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_g_ced_ptr::<GCed>() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::free_node(
                WeakPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                WeakPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }
}

impl BasicPersistent<GCedWithMembers, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_members(this: *mut Self, raw: *const GCedWithMembers, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced_with_members_const),
            ),
        );
    }

    #[inline]
    pub unsafe fn to_bool_g_ced_with_members(this: *const Self) -> bool { !Self::get_2(this).is_null() }

    /// Historically we allow implicit conversions to T*.
    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn to_g_ced_with_members_ptr(this: *const Self) -> *const GCedWithMembers { Self::get_2(this) }

    #[inline]
    pub unsafe fn trace_as_root_g_ced_with_members_const(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_g_ced_with_members_2(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<MovableSampledHolder, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_movable_sampled_holder(
        this: *mut Self,
        raw: *mut MovableSampledHolder,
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
                Some(Self::trace_as_root_movable_sampled_holder),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_movable_sampled_holder(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<MovableSampledHolder>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Child, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_child(this: *mut Self, raw: *mut Child, loc: SourceLocation) {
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
                Some(Self::trace_as_root_child),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_child(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<Child>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Child, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_child(this: *mut Self, raw: *mut Child, loc: SourceLocation) {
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
                Some(Self::trace_as_root_child),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_child(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_child_basic_persistent(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Cloner, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_persistent(this: *mut Self, raw: *mut Cloner, loc: SourceLocation) {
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
                Some(Self::trace_as_root_cloner_persistent),
            ),
        );
    }

    #[inline]
    pub unsafe fn construct_weak_persistent(this: *mut Self, raw: *mut Cloner, loc: SourceLocation) {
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
                Some(Self::trace_as_root_cloner_weak_persistent),
            ),
        );
    }

    #[inline]
    pub unsafe fn construct_cross_thread_persistent(this: *mut Self, raw: *mut Cloner, loc: SourceLocation) {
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
                Some(Self::trace_as_root_cloner_cross_thread_persistent),
            ),
        );
    }

    #[inline]
    pub unsafe fn construct_weak_cross_thread_persistent(this: *mut Self, raw: *mut Cloner, loc: SourceLocation) {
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
                Some(Self::trace_as_root_cloner_weak_cross_thread_persistent),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_cloner_persistent(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<Cloner>(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn trace_as_root_cloner_weak_persistent(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_cloner_basic_persistent(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn trace_as_root_cloner_cross_thread_persistent(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_cloner_basic_persistent_2(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn trace_as_root_cloner_weak_cross_thread_persistent(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::trace_cloner_basic_persistent_3(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut Cloner) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_cloner_ptr_cloner_cloner() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::free_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_cloner_persistent),
            ),
        );
    }
}

impl BasicPersistent<CompactableHolder<10, 10>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_10(this: *mut Self, raw: *mut CompactableHolder<10, 10>, loc: SourceLocation) {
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
                Some(Self::trace_as_root_compactable_holder),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_compactable_holder(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<CompactableHolder<10, 10>>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<CompactableHolder<1, 1>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_1(this: *mut Self, raw: *mut CompactableHolder<1, 1>, loc: SourceLocation) {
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
                Some(Self::trace_as_root_compactable_holder),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_compactable_holder(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<CompactableHolder<1, 1>>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<CompactableHolder<3, 3>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_3(this: *mut Self, raw: *mut CompactableHolder<3, 3>, loc: SourceLocation) {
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
                Some(Self::trace_as_root_compactable_holder),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_compactable_holder(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<CompactableHolder<3, 3>>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<DerivedGCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_derived_g_ced(this: *mut Self, raw: *mut DerivedGCed, loc: SourceLocation) {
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
                Some(Self::trace_as_root_derived_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_derived_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<DerivedGCed>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<persistent_family_unittest::DerivedGCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_derived_g_ced(
        this: *mut Self,
        raw: *mut persistent_family_unittest::DerivedGCed,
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
                Some(Self::trace_as_root_derived_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_derived_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<persistent_family_unittest::DerivedGCed>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<DerivedGCed, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_derived_g_ced(this: *mut Self, raw: *mut DerivedGCed, loc: SourceLocation) {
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
                Some(Self::trace_as_root_derived_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_derived_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_derived_g_ced_basic_persistent(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<persistent_family_unittest::DerivedGCed, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_derived_g_ced(
        this: *mut Self,
        raw: *mut persistent_family_unittest::DerivedGCed,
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
                Some(Self::trace_as_root_derived_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_derived_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_derived_g_ced_basic_persistent_2(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<DestructionCounter, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_destruction_counter(this: *mut Self, raw: *mut DestructionCounter, loc: SourceLocation) {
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
                Some(Self::trace_as_root_destruction_counter),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_destruction_counter(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<DestructionCounter>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_dynamically_sized_object(
        this: *mut Self,
        raw: *mut DynamicallySizedObject,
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
                Some(Self::trace_as_root_dynamically_sized_object),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_dynamically_sized_object(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<DynamicallySizedObject>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<EphemeronHolder, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_ephemeron_holder(this: *mut Self, raw: *mut EphemeronHolder, loc: SourceLocation) {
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
                Some(Self::trace_as_root_ephemeron_holder),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_ephemeron_holder(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<EphemeronHolder>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<EphemeronHolderWithMixins, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_ephemeron_holder_with_mixins(
        this: *mut Self,
        raw: *mut EphemeronHolderWithMixins,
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
                Some(Self::trace_as_root_ephemeron_holder_with_mixins),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_ephemeron_holder_with_mixins(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<EphemeronHolderWithMixins>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Foo, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_foo(this: *mut Self, raw: *mut Foo, loc: SourceLocation) {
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
                Some(Self::trace_as_root_foo),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_foo(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<Foo>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<marker_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(this: *mut Self, raw: *mut marker_unittest::GCed, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<marker_unittest::GCed>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<marking_visitor_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(this: *mut Self, raw: *mut marking_visitor_unittest::GCed, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<marking_visitor_unittest::GCed>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<cross_thread_persistent_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(
        this: *mut Self,
        raw: *mut cross_thread_persistent_unittest::GCed,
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
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<cross_thread_persistent_unittest::GCed>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<marking_verifier_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(this: *mut Self, raw: *mut marking_verifier_unittest::GCed, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<marking_verifier_unittest::GCed>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<member_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(this: *mut Self, raw: *mut member_unittest::GCed, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<member_unittest::GCed>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<prefinalizer_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(this: *mut Self, raw: *mut prefinalizer_unittest::GCed, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<prefinalizer_unittest::GCed>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<member_unittest::GCed, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(this: *mut Self, raw: *mut member_unittest::GCed, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_g_ced_basic_persistent_8(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<marker_unittest::GCed, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(this: *mut Self, raw: *mut marker_unittest::GCed, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_g_ced_basic_persistent_4(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<marking_visitor_unittest::GCed, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(this: *mut Self, raw: *mut marking_visitor_unittest::GCed, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_g_ced_basic_persistent_5(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<testing_unittest::GCed, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(this: *mut Self, raw: *mut testing_unittest::GCed, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_g_ced_basic_persistent_7(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<heap_statistics_collector_unittest::GCed<1>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_1(
        this: *mut Self,
        raw: *mut heap_statistics_collector_unittest::GCed<1>,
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
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<heap_statistics_collector_unittest::GCed<1>>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<sweeper_unittest::GCed<240>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_240(this: *mut Self, raw: *mut sweeper_unittest::GCed<240>, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<sweeper_unittest::GCed<240>>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<sweeper_unittest::GCed<256>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_256(this: *mut Self, raw: *mut sweeper_unittest::GCed<256>, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<sweeper_unittest::GCed<256>>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedHolder<ConcurrentlyTraceable>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_concurrently_traceable(
        this: *mut Self,
        raw: *mut GCedHolder<ConcurrentlyTraceable>,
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
                Some(Self::trace_as_root_concurrently_traceable),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_concurrently_traceable(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<GCedHolder<ConcurrentlyTraceable>>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedHolder<concurrent_marking_unittest::GCed>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced(
        this: *mut Self,
        raw: *mut GCedHolder<concurrent_marking_unittest::GCed>,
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
                Some(Self::trace_as_root_g_ced_g_ced_holder),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced_g_ced_holder(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<GCedHolder<concurrent_marking_unittest::GCed>>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedHolder<GCedWithCallback>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_callback(
        this: *mut Self,
        raw: *mut GCedHolder<GCedWithCallback>,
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
                Some(Self::trace_as_root_g_ced_with_callback),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced_with_callback(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<GCedHolder<GCedWithCallback>>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedHolder<Mixin>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_mixin(this: *mut Self, raw: *mut GCedHolder<Mixin>, loc: SourceLocation) {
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
                Some(Self::trace_as_root_mixin_g_ced_holder),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_mixin_g_ced_holder(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<GCedHolder<Mixin>>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedHolder<NotConcurrentlyTraceable>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_not_concurrently_traceable(
        this: *mut Self,
        raw: *mut GCedHolder<NotConcurrentlyTraceable>,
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
                Some(Self::trace_as_root_not_concurrently_traceable),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_not_concurrently_traceable(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<GCedHolder<NotConcurrentlyTraceable>>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedWithConstWeakMember, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_const_weak_member(
        this: *mut Self,
        raw: *mut GCedWithConstWeakMember,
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
                Some(Self::trace_as_root_g_ced_with_const_weak_member),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced_with_const_weak_member(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<GCedWithConstWeakMember>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedWithCustomWeakCallback, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_custom_weak_callback(
        this: *mut Self,
        raw: *mut GCedWithCustomWeakCallback,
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
                Some(Self::trace_as_root_g_ced_with_custom_weak_callback),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced_with_custom_weak_callback(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::trace::<GCedWithCustomWeakCallback>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedWithInConstructionCallback, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_in_construction_callback(
        this: *mut Self,
        raw: *mut GCedWithInConstructionCallback,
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
                Some(Self::trace_as_root_g_ced_with_in_construction_callback),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced_with_in_construction_callback(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::trace::<GCedWithInConstructionCallback>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedWithInlinedArray<Large>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_large(this: *mut Self, raw: *mut GCedWithInlinedArray<Large>, loc: SourceLocation) {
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
                Some(Self::trace_as_root_large_g_ced_with_inlined_array),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_large_g_ced_with_inlined_array(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<GCedWithInlinedArray<Large>>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedWithInlinedArray<Small>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_small(this: *mut Self, raw: *mut GCedWithInlinedArray<Small>, loc: SourceLocation) {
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
                Some(Self::trace_as_root_small_g_ced_with_inlined_array),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_small_g_ced_with_inlined_array(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<GCedWithInlinedArray<Small>>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedWithMembers, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_members(this: *mut Self, raw: *mut GCedWithMembers, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced_with_members),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced_with_members(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_g_ced_with_members(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedWithMixin, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_mixin(this: *mut Self, raw: *mut GCedWithMixin, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced_with_mixin),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced_with_mixin(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<GCedWithMixin>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Holder, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_holder(this: *mut Self, raw: *mut Holder, loc: SourceLocation) {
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
                Some(Self::trace_as_root_holder),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_holder(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<Holder>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<marking_verifier_unittest::Holder, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_callback_and_child(
        this: *mut Self,
        raw: *mut marking_verifier_unittest::Holder,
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
                Some(Self::trace_as_root_g_ced_with_callback_and_child),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced_with_callback_and_child(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<marking_verifier_unittest::Holder>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<InConstructionWithYoungRef<{ GCType::Major as i32 }>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_major(
        this: *mut Self,
        raw: *mut InConstructionWithYoungRef<{ GCType::Major as i32 }>,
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
                Some(Self::trace_as_root_in_construction_with_young_ref_major),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_in_construction_with_young_ref_major(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::trace::<InConstructionWithYoungRef<{ GCType::Major as i32 }>>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<InConstructionWithYoungRef<{ GCType::Minor as i32 }>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_minor(
        this: *mut Self,
        raw: *mut InConstructionWithYoungRef<{ GCType::Minor as i32 }>,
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
                Some(Self::trace_as_root_in_construction_with_young_ref_minor),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_in_construction_with_young_ref_minor(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::trace::<InConstructionWithYoungRef<{ GCType::Minor as i32 }>>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<LargeSampledObject, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_large_sampled_object(this: *mut Self, raw: *mut LargeSampledObject, loc: SourceLocation) {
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
                Some(Self::trace_as_root_large_sampled_object),
            ),
        );
    }

    #[inline]
    pub unsafe fn to_large_sampled_object_ptr(this: *const Self) -> *mut LargeSampledObject { Self::get(this) }

    #[inline]
    pub unsafe fn trace_as_root_large_sampled_object(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<LargeSampledObject>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<LinkedNode, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_linked_node(this: *mut Self, raw: *mut LinkedNode, loc: SourceLocation) {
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
                Some(Self::trace_as_root_linked_node),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_linked_node(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<LinkedNode>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<marking_visitor_unittest::Mixin, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_mixin_ptr(this: *mut Self, raw: *mut marking_visitor_unittest::Mixin, loc: SourceLocation) {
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
                Some(Self::trace_as_root_mixin),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_mixin(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_basic_persistent::<marking_visitor_unittest::Mixin>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<marking_visitor_unittest::Mixin, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_mixin_ptr(this: *mut Self, raw: *mut marking_visitor_unittest::Mixin, loc: SourceLocation) {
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
                Some(Self::trace_as_root_mixin),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_mixin(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_mixin(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<MixinWithInConstructionCallback, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_mixin_with_in_construction_callback(
        this: *mut Self,
        raw: *mut MixinWithInConstructionCallback,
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
                Some(Self::trace_as_root_mixin_with_in_construction_callback),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_mixin_with_in_construction_callback(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::trace_basic_persistent::<MixinWithInConstructionCallback>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<NestedInConstructionWithYoungRef, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_minor(this: *mut Self, raw: *mut NestedInConstructionWithYoungRef, loc: SourceLocation) {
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
                Some(Self::trace_as_root_nested_in_construction_with_young_ref),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_nested_in_construction_with_young_ref(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::trace::<NestedInConstructionWithYoungRef>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<ObjectWithEphemeronPair, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_object_with_ephemeron_pair(
        this: *mut Self,
        raw: *mut ObjectWithEphemeronPair,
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
                Some(Self::trace_as_root_object_with_ephemeron_pair),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_object_with_ephemeron_pair(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<ObjectWithEphemeronPair>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Parent, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_parent(this: *mut Self, raw: *mut Parent, loc: SourceLocation) {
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
                Some(Self::trace_as_root_parent),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_parent(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<Parent>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Parent, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_parent(this: *mut Self, raw: *mut Parent, loc: SourceLocation) {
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
                Some(Self::trace_as_root_parent),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_parent(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_parent_basic_persistent(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<PointsBack, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_points_back(this: *mut Self, raw: *mut PointsBack, loc: SourceLocation) {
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
                Some(Self::trace_as_root_points_back),
            ),
        );
    }

    #[inline]
    pub unsafe fn to_points_back_ptr(this: *const Self) -> *mut PointsBack { Self::get(this) }

    #[inline]
    pub unsafe fn trace_as_root_points_back(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<PointsBack>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Large, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_131072(this: *mut Self, raw: *mut Large, loc: SourceLocation) {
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
                Some(Self::trace_as_root_large_simple_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_large_simple_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<Large>(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut Large) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_large_ptr() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::free_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_large_simple_g_ced),
            ),
        );
    }
}

impl BasicPersistent<SimpleGCed<16>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_16(this: *mut Self, raw: *mut SimpleGCed<16>, loc: SourceLocation) {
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
                Some(Self::trace_as_root_simple_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_simple_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<SimpleGCed<16>>(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut SimpleGCed<16>) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_simple_g_ced_ptr() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::free_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_simple_g_ced),
            ),
        );
    }
}

impl BasicPersistent<Small, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_64(this: *mut Self, raw: *mut Small, loc: SourceLocation) {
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
                Some(Self::trace_as_root_small_simple_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_small_simple_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<Small>(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut Small) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_small_ptr() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::free_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_small_simple_g_ced),
            ),
        );
    }
}

impl BasicPersistent<SubClass, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_sub_class(this: *mut Self, raw: *mut SubClass, loc: SourceLocation) {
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
                Some(Self::trace_as_root_sub_class),
            ),
        );
    }

    #[inline]
    pub unsafe fn to_sub_class_ptr(this: *const Self) -> *mut SubClass { Self::get(this) }

    #[inline]
    pub unsafe fn trace_as_root_sub_class(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<SubClass>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<SuperClass, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_super_class(this: *mut Self, raw: *mut SuperClass, loc: SourceLocation) {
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
                Some(Self::trace_as_root_super_class),
            ),
        );
    }

    #[inline]
    pub unsafe fn to_super_class_ptr(this: *const Self) -> *mut SuperClass { Self::get(this) }

    #[inline]
    pub unsafe fn trace_as_root_super_class(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<SuperClass>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<TraceCounter, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_trace_counter(this: *mut Self, raw: *mut TraceCounter, loc: SourceLocation) {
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
                Some(Self::trace_as_root_trace_counter),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_trace_counter(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<TraceCounter>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<TraceCounter, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_trace_counter(this: *mut Self, raw: *mut TraceCounter, loc: SourceLocation) {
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
                Some(Self::trace_as_root_trace_counter),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_trace_counter(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_trace_counter(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<WeakTableHolder, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_weak_table_holder(this: *mut Self, raw: *mut WeakTableHolder, loc: SourceLocation) {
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
                Some(Self::trace_as_root_weak_table_holder),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_weak_table_holder(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<WeakTableHolder>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<BaseWithoutName, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_base_without_name(this: *mut Self, raw: *mut BaseWithoutName, loc: SourceLocation) {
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
                Some(Self::trace_as_root_base_without_name),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_base_without_name(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<BaseWithoutName>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<ExternalDataWithJSRef, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_external_data_with_js_ref(
        this: *mut Self,
        raw: *mut ExternalDataWithJSRef,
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
                Some(Self::trace_as_root_external_data_with_js_ref),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_external_data_with_js_ref(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<ExternalDataWithJSRef>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<unified_heap_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(this: *mut Self, raw: *mut unified_heap_unittest::GCed, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<unified_heap_unittest::GCed>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<unified_heap_snapshot_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_ptr(
        this: *mut Self,
        raw: *mut unified_heap_snapshot_unittest::GCed,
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
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<unified_heap_snapshot_unittest::GCed>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy> {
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

impl BasicPersistent<GCedWithDynamicName, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_dynamic_name(
        this: *mut Self,
        raw: *mut GCedWithDynamicName,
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
                Some(Self::trace_as_root_g_ced_with_dynamic_name),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced_with_dynamic_name(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<GCedWithDynamicName>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedWithHeapRef, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_heap_ref(this: *mut Self, raw: *mut GCedWithHeapRef, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced_with_heap_ref),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced_with_heap_ref(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<GCedWithHeapRef>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedWithJSRef, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_js_ref(this: *mut Self, raw: *mut GCedWithJSRef, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced_with_js_ref),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced_with_js_ref(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<GCedWithJSRef>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Wrappable, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_wrappable(this: *mut Self, raw: *mut Wrappable, loc: SourceLocation) {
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
                Some(Self::trace_as_root_wrappable),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_wrappable(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<Wrappable>(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut Wrappable) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_wrappable_ptr() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::free_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_wrappable),
            ),
        );
    }
}

impl BasicPersistent<young_unified_heap_unittest::Wrappable, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_wrappable(
        this: *mut Self,
        raw: *mut young_unified_heap_unittest::Wrappable,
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
                Some(Self::trace_as_root_wrappable),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_wrappable(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<young_unified_heap_unittest::Wrappable>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Wrappable, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_wrappable(this: *mut Self, raw: *mut Wrappable, loc: SourceLocation) {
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
                Some(Self::trace_as_root_wrappable),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_wrappable(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_wrappable(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<WrappedContext, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_wrapped_context(this: *mut Self, raw: *mut WrappedContext, loc: SourceLocation) {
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
                Some(Self::trace_as_root_wrapped_context),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_wrapped_context(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<WrappedContext>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<CompactableGCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_compactable_g_ced(this: *mut Self, raw: *mut CompactableGCed, loc: SourceLocation) {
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
                Some(Self::trace_as_root_compactable_g_ced),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_compactable_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<CompactableGCed>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<unified_heap_snapshot_unittest::CompactableHolder, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_compactable_holder(
        this: *mut Self,
        raw: *mut unified_heap_snapshot_unittest::CompactableHolder,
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
                Some(Self::trace_as_root_compactable_holder),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_compactable_holder(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<unified_heap_snapshot_unittest::CompactableHolder>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<EphemeronContainer, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_ephemeron_container(this: *mut Self, raw: *mut EphemeronContainer, loc: SourceLocation) {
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
                Some(Self::trace_as_root_ephemeron_container),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_ephemeron_container(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<EphemeronContainer>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<EphemeronKey, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_ephemeron_key(this: *mut Self, raw: *mut EphemeronKey, loc: SourceLocation) {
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
                Some(Self::trace_as_root_ephemeron_key),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_ephemeron_key(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<EphemeronKey>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedWithWeakMember, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_g_ced_with_weak_member(this: *mut Self, raw: *mut GCedWithWeakMember, loc: SourceLocation) {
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
                Some(Self::trace_as_root_g_ced_with_weak_member),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_g_ced_with_weak_member(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<GCedWithWeakMember>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<MicrotaskQueue, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_microtask_queue(this: *mut Self, raw: *mut MicrotaskQueue, loc: SourceLocation) {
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
                Some(Self::trace_as_root_microtask_queue),
            ),
        );
    }
}

impl BasicPersistent<Cloner, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn trace_as_root_cloner_weak_persistent(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_cloner_basic_persistent_4(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut Cloner) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_cloner_ptr() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::free_node(
                WeakPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                WeakPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_cloner_weak_persistent),
            ),
        );
    }
}

impl BasicPersistent<DestructionCounter, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn trace_as_root_destruction_counter(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_destruction_counter(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut DestructionCounter) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_destruction_counter_ptr() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::free_node(
                WeakPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                WeakPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_destruction_counter),
            ),
        );
    }
}

impl BasicPersistent<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn trace_as_root_ephemeron_holder_for_key_with_callback(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::trace::<EphemeronHolderForKeyWithCallback>(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut EphemeronHolderForKeyWithCallback) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ephemeron_holder_for_key_with_callback_ptr() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::free_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_ephemeron_holder_for_key_with_callback),
            ),
        );
    }
}

impl BasicPersistent<heap_page_unittest::GCed<131072>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<heap_page_unittest::GCed<131072>>(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut heap_page_unittest::GCed<131072>) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_g_ced_ptr_g_ced_g_ced() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::free_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }
}

impl BasicPersistent<heap_page_unittest::GCed<8>, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn trace_as_root_g_ced(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<heap_page_unittest::GCed<8>>(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut heap_page_unittest::GCed<8>) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_g_ced_ptr_g_ced_g_ced_2() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::free_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_g_ced),
            ),
        );
    }
}

impl BasicPersistent<WrappedData, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn trace_as_root_wrapped_data(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<WrappedData>(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut WrappedData) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_wrapped_data_ptr() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::free_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::is_valid(this) {
            return;
        }
        PersistentBase::set_node(
            this as *mut PersistentBase,
            PersistentRegion::allocate_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_wrapped_data),
            ),
        );
    }
}

pub unsafe fn eq(
    p1: *const BasicPersistent<SuperClass, StrongPersistentPolicy>,
    p2: *const BasicPersistent<SubClass, StrongPersistentPolicy>,
) -> bool {
    BasicPersistent::<SuperClass, StrongPersistentPolicy>::get(p1)
        == BasicPersistent::<SubClass, StrongPersistentPolicy>::get(p2) as *mut SuperClass
}
