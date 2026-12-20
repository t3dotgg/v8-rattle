// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/persistent.h

use crate::experimental::fuzztests::modules_fuzztest::{AssignMove, Destroy};
use crate::experimental::redline::base::json_parser;
use crate::include::v8_microtask_queue;
use crate::include::cppgc::cross_thread_persistent::{ClearFromGc, GetFromGc, GetFromGc_2, New, ToBool, ToGCedPtr};
use crate::include::cppgc::internal::persistent_node::{PersistentNode, PersistentRegion};
use crate::include::cppgc::internal::pointer_policies::{KeepLocationPolicy, StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::sentinel_pointer::{SENTINEL_POINTER, SentinelPointer};
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_inspector::ManagedChannel;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::{ToValue, source_location};
use crate::src::debug::interface_types::ConsoleDelegate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::heap::cppgc_internal::pointer_policies::GetPersistentRegion;
use crate::src::inspector::v8_console::{CommandLineAPIScopeData, V8Console};
#[cfg(feature = "unittests")]
use crate::include::cppgc::cross_thread_persistent::{ConstructCopy, ToDerivedGCedPtr};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::cppgc::persistent;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::{
    concurrent_marking_unittest, cross_thread_persistent_unittest, marker_unittest, persistent_family_unittest,
    sweeper_unittest,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableHolder;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentlyTraceable, GCedHolder, GCedWithCallback, Mixin, NotConcurrentlyTraceable,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::EphemeronHolderForKeyWithCallback;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_page_unittest::GCedVtable;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_unittest::Cloner;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCType, GCedWithInlinedArray, InConstructionWithYoungRef, SimpleGCedVtable,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{Child, DerivedGCed, DestructionCounter, Parent};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::workloads_unittest::{SubClass, SuperClass};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{Wrappable, WrappedData};

/// PersistentBase always refers to the object as const object and defers to
/// BasicPersistent on casting to the right type as needed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase {
    pub raw: *const rt::c_void,
    pub node: *mut PersistentNode,
}

impl PersistentBase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { raw: std::ptr::null::<rt::c_void>(), node: std::ptr::null_mut::<PersistentNode>() }
    }

    #[inline]
    pub unsafe fn with_raw(raw: *const rt::c_void) -> Self {
        Self { raw, node: std::ptr::null_mut::<PersistentNode>() }
    }

    #[inline]
    pub unsafe fn get_value(this: *const Self) -> *const rt::c_void { (*(this as *mut Self)).raw }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: *const rt::c_void) { (*this).raw = value; }

    #[inline]
    pub unsafe fn get_node(this: *const Self) -> *mut PersistentNode { (*(this as *mut Self)).node }

    #[inline]
    pub unsafe fn set_node(this: *mut Self, node: *mut PersistentNode) { (*this).node = node; }

    /// Performs a shallow clear which assumes that internal persistent nodes are
    /// destroyed elsewhere.
    #[inline]
    pub unsafe fn clear_from_gc(this: *const Self) {
        (*(this as *mut Self)).raw = std::ptr::null::<rt::c_void>();
        (*(this as *mut Self)).node = std::ptr::null_mut::<PersistentNode>();
    }
}

impl ClearFromGc for PersistentBase {
    #[inline(always)]
    unsafe fn clear_from_gc(this: *const Self) { PersistentBase::clear_from_gc(this) }
}

/// The basic class from which all Persistent classes are generated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent<T, WeaknessPolicy> {
    pub base_persistent_base: PersistentBase,
    pub base_location_policy: KeepLocationPolicy,
    pub _of: std::marker::PhantomData<(T, WeaknessPolicy)>,
}

#[cfg(feature = "unittests")]
pub type BasicPersistent10 = BasicPersistent<CompactableHolder<10, 10>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent1CompactableHolder = BasicPersistent<CompactableHolder<1, 1>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent3 = BasicPersistent<CompactableHolder<3, 3>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent131072GCed = BasicPersistent<GCedVtable<131072>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent1GCed = BasicPersistent<GCed<1>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent240 = BasicPersistent<sweeper_unittest::GCed<240>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent256 = BasicPersistent<sweeper_unittest::GCed<256>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent8 = BasicPersistent<GCedVtable<8>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistentConcurrentlyTraceable =
    BasicPersistent<GCedHolder<ConcurrentlyTraceable>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistentGCed = BasicPersistent<GCedHolder<concurrent_marking_unittest::GCed>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistentGCedWithCallback = BasicPersistent<GCedHolder<GCedWithCallback>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistentMixin = BasicPersistent<GCedHolder<Mixin>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistentNotConcurrentlyTraceable =
    BasicPersistent<GCedHolder<NotConcurrentlyTraceable>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistentLarge = BasicPersistent<GCedWithInlinedArray<SimpleGCedVtable<131072>>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistentSmall = BasicPersistent<GCedWithInlinedArray<SimpleGCedVtable<64>>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistentMajor =
    BasicPersistent<InConstructionWithYoungRef<{ GCType::Major as i32 }>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistentMinor =
    BasicPersistent<InConstructionWithYoungRef<{ GCType::Minor as i32 }>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent131072Large = BasicPersistent<SimpleGCedVtable<131072>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent16 = BasicPersistent<SimpleGCedVtable<16>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent64 = BasicPersistent<SimpleGCedVtable<64>, StrongPersistentPolicy>;

impl<T: Copy, WeaknessPolicy: Copy> BasicPersistent<T, WeaknessPolicy> {
    /// Null-state/sentinel constructors.
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_persistent_base: PersistentBase::new(),
            base_location_policy: KeepLocationPolicy::with_location(loc),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn construct_g_ced_2(this: *mut Self, raw: *mut T, loc: SourceLocation)
    where
        Self: Construct<T>,
    {
        <Self as Construct<T>>::construct(this, raw, loc);
    }

    /// Heterogeneous ctor.
    #[inline]
    pub unsafe fn construct_with_other<U: Copy, OtherWeaknessPolicy: Copy>(
        this: *mut Self,
        other: *const BasicPersistent<U, OtherWeaknessPolicy>,
        loc: SourceLocation,
    ) where
        Self: Construct<T>,
    {
        <Self as Construct<T>>::construct(this, BasicPersistent::<U, OtherWeaknessPolicy>::get(other) as *mut T, loc);
    }

    #[inline]
    pub unsafe fn construct_with_other_g_ced<OtherWeaknessPolicy: Copy>(
        this: *mut Self,
        other: *const BasicPersistent<T, OtherWeaknessPolicy>,
        loc: SourceLocation,
    ) where
        Self: Construct<T>,
    {
        <Self as Construct<T>>::construct(this, BasicPersistent::<T, OtherWeaknessPolicy>::get(other), loc);
    }

    /// Move ctor. The heterogeneous move ctor is not supported since e.g.
    /// persistent can't reuse persistent node from weak persistent.
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        *(this as *mut PersistentBase) = (*other).base_persistent_base;
        (*this).base_location_policy = (*other).base_location_policy;
        if !Self::is_valid(this) {
            return;
        }
        PersistentNode::update_owner(PersistentBase::get_node(this as *const PersistentBase), this as *mut rt::c_void);
        PersistentBase::set_value(other as *mut PersistentBase, std::ptr::null::<rt::c_void>());
        PersistentBase::set_node(other as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        WeaknessPolicy: GetPersistentRegion,
    {
        Self::clear(this);
    }

    /// Copy assignment.
    #[inline]
    pub unsafe fn assign_basic_persistent(this: *mut Self, other: *const Self) -> *mut Self
    where
        Self: Assign<T>,
    {
        Self::assign_2(this, Self::get(other))
    }

    /// Move assignment.
    #[inline]
    pub unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self
    where
        WeaknessPolicy: GetPersistentRegion,
    {
        if this == other {
            return this;
        }
        Self::clear(this);
        *(this as *mut PersistentBase) = (*other).base_persistent_base;
        (*this).base_location_policy = (*other).base_location_policy;
        if !Self::is_valid(this) {
            return this;
        }
        PersistentNode::update_owner(PersistentBase::get_node(this as *const PersistentBase), this as *mut rt::c_void);
        PersistentBase::set_value(other as *mut PersistentBase, std::ptr::null::<rt::c_void>());
        PersistentBase::set_node(other as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        this
    }

    #[inline]
    pub unsafe fn assign_2(this: *mut Self, other: *mut T) -> *mut Self
    where
        Self: Assign<T>,
    {
        <Self as Assign<T>>::assign(this, other);
        this
    }

    #[inline]
    pub unsafe fn assign_mutrtcvoid(this: *mut Self, p1: *mut rt::c_void) -> *mut Self
    where
        WeaknessPolicy: GetPersistentRegion,
    {
        Self::clear(this);
        this
    }

    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !Self::get(this).is_null() }

    /// Historically we allow implicit conversions to T*.
    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn to_g_ced_ptr(this: *const Self) -> *mut T { Self::get(this) }

    #[inline]
    pub unsafe fn arrow(this: *const Self) -> *mut T { Self::get(this) }

    /// CFI cast exemption to allow passing SentinelPointer through T* and support
    /// heterogeneous assignments between different Member and Persistent handles
    /// based on their actual types.
    #[inline]
    pub unsafe fn get(this: *const Self) -> *mut T {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::get_value(this as *const PersistentBase) as *mut T
    }

    #[inline]
    pub unsafe fn get_2(this: *const Self) -> *const T {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::get_value(this as *const PersistentBase) as *const T
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self)
    where
        WeaknessPolicy: GetPersistentRegion,
    {
        // Simplified version of `Assign()` to allow calling without a complete type
        // `T`.
        if Self::is_valid(this) {
            PersistentRegion::free_node(
                <WeaknessPolicy as GetPersistentRegion>::get_persistent_region(PersistentBase::get_value(
                    this as *const PersistentBase,
                )),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::set_value(this as *mut PersistentBase, std::ptr::null::<rt::c_void>());
    }

    #[inline]
    pub unsafe fn release(this: *mut Self) -> *mut T
    where
        WeaknessPolicy: GetPersistentRegion,
    {
        let result = Self::get(this);
        Self::clear(this);
        result
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self) -> bool {
        // Ideally, handling SENTINEL_POINTER would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::get_value(this as *const PersistentBase).is_null()
            && PersistentBase::get_value(this as *const PersistentBase) != SENTINEL_POINTER.to_void_ptr_void_const()
    }

    /// Set Get() for details.
    #[inline]
    pub unsafe fn get_from_gc(this: *const Self) -> *mut T {
        PersistentBase::get_value(this as *const PersistentBase) as *mut T
    }

    #[inline]
    pub unsafe fn get_from_gc_2(this: *const Self) -> *const T {
        PersistentBase::get_value(this as *const PersistentBase) as *const T
    }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy> BasicPersistent<persistent_family_unittest::GCed, WeaknessPolicy> {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void, loc: SourceLocation) -> Self {
        Self {
            base_persistent_base: PersistentBase::new(),
            base_location_policy: KeepLocationPolicy::with_location(loc),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_s(s: SentinelPointer, loc: SourceLocation) -> Self {
        Self {
            base_persistent_base: PersistentBase::with_raw(s.to_void_ptr_void_const()),
            base_location_policy: KeepLocationPolicy::with_location(loc),
            _of: std::marker::PhantomData,
        }
    }

    /// Copy ctor.
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self, loc: SourceLocation)
    where
        Self: Construct<persistent_family_unittest::GCed>,
    {
        <Self as Construct<persistent_family_unittest::GCed>>::construct(this, Self::get(other), loc);
    }

    /// Constructor from member.
    #[inline]
    pub unsafe fn construct_with_member<MemberBarrierPolicy: Copy, MemberWeaknessTag: Copy>(
        this: *mut Self,
        member: *const BasicMember<persistent_family_unittest::GCed, MemberBarrierPolicy, MemberWeaknessTag>,
        loc: SourceLocation,
    ) where
        Self: Construct<persistent_family_unittest::GCed>,
    {
        <Self as Construct<persistent_family_unittest::GCed>>::construct(
            this,
            <BasicMember<persistent_family_unittest::GCed, MemberBarrierPolicy, MemberWeaknessTag>>::get(member),
            loc,
        );
    }

    #[inline]
    pub unsafe fn assign_basic_persistent_keep_location_policy<OtherWeaknessPolicy: Copy>(
        this: *mut Self,
        other: *const BasicPersistent<DerivedGCed, OtherWeaknessPolicy>,
    ) -> *mut Self
    where
        Self: Assign<persistent_family_unittest::GCed>,
    {
        Self::assign_2(
            this,
            BasicPersistent::<DerivedGCed, OtherWeaknessPolicy>::get(other) as *mut persistent_family_unittest::GCed,
        )
    }

    #[inline]
    pub unsafe fn assign_basic_persistent_keep_location_policy_g_ced<OtherWeaknessPolicy: Copy>(
        this: *mut Self,
        other: *const BasicPersistent<persistent_family_unittest::GCed, OtherWeaknessPolicy>,
    ) -> *mut Self
    where
        Self: Assign<persistent_family_unittest::GCed>,
    {
        Self::assign_2(this, BasicPersistent::<persistent_family_unittest::GCed, OtherWeaknessPolicy>::get(other))
    }

    /// Assignment from member.
    #[inline]
    pub unsafe fn assign_g_ced<MemberBarrierPolicy: Copy, MemberWeaknessTag: Copy>(
        this: *mut Self,
        member: *const BasicMember<persistent_family_unittest::GCed, MemberBarrierPolicy, MemberWeaknessTag>,
    ) -> *mut Self
    where
        Self: Assign<persistent_family_unittest::GCed>,
    {
        Self::assign_2(
            this,
            <BasicMember<persistent_family_unittest::GCed, MemberBarrierPolicy, MemberWeaknessTag>>::get(member),
        )
    }

    #[inline]
    pub unsafe fn assign_sentinel_pointer(this: *mut Self, s: SentinelPointer) -> *mut Self
    where
        Self: Assign<persistent_family_unittest::GCed>,
    {
        <Self as Assign<persistent_family_unittest::GCed>>::assign(
            this,
            s.to_g_ced_ptr::<persistent_family_unittest::GCed>(),
        );
        this
    }
}

impl BasicPersistent<MicrotaskQueue, WeakPersistentPolicy> {
    /// Raw value constructors.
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
                WeakPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::trace_as_root_microtask_queue),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_microtask_queue(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_microtask_queue_2(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<CommandLineAPIScopeData, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_command_line_api_scope_data(
        this: *mut Self,
        raw: *mut CommandLineAPIScopeData,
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
                Some(Self::trace_as_root_command_line_api_scope_data),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_command_line_api_scope_data(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<CommandLineAPIScopeData>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<ManagedChannel, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_managed_channel(this: *mut Self, raw: *mut ManagedChannel, loc: SourceLocation) {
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
                Some(Self::trace_as_root_managed_channel),
            ),
        );
    }

    #[inline]
    pub unsafe fn trace_as_root_managed_channel(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<ManagedChannel>(root_visitor, ptr as *const Self);
    }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy> BasicPersistent<DerivedGCed, WeaknessPolicy> {
    #[inline]
    pub unsafe fn to_derived_g_ced_ptr(this: *const Self) -> *mut DerivedGCed { Self::get(this) }
}

impl BasicPersistent<MicrotaskQueue, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn to_microtask_queue_ptr(this: *const Self) -> *mut MicrotaskQueue { Self::get(this) }

    #[inline]
    pub unsafe fn trace_as_root_microtask_queue(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<MicrotaskQueue>(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut MicrotaskQueue) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_microtask_queue_ptr::<MicrotaskQueue>() {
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
                Some(Self::trace_as_root_microtask_queue),
            ),
        );
    }
}

impl<T: Copy> BasicPersistent<T, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn deref(this: *const Self) -> *mut T { Self::get(this) }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy> BasicPersistent<Parent, WeaknessPolicy> {
    #[inline]
    pub unsafe fn to(ret: *mut BasicPersistent<Child, WeaknessPolicy>, this: *const Self)
    where
        BasicPersistent<Child, WeaknessPolicy>: Construct_3,
        Parent: ToValue<WeaknessPolicy>,
    {
        <BasicPersistent<Child, WeaknessPolicy> as Construct_3>::construct(
            ret,
            Self::get(this) as *mut Child,
            SourceLocation::current(source_location { __ptr: <Parent as ToValue<WeaknessPolicy>>::value().p() }),
        );
    }
}

impl BasicPersistent<v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn trace_as_root_microtask_queue(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_microtask_queue(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut v8_microtask_queue::MicrotaskQueue) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_microtask_queue_ptr::<v8_microtask_queue::MicrotaskQueue>()
            {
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
                Some(Self::trace_as_root_microtask_queue),
            ),
        );
    }
}

impl BasicPersistent<ConsoleDelegate, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn trace_as_root_console_delegate(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_basic_persistent::<ConsoleDelegate>(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut ConsoleDelegate) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_console_delegate_ptr() {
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
                Some(Self::trace_as_root_console_delegate),
            ),
        );
    }
}

impl BasicPersistent<V8Console, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn trace_as_root_v8_console(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace::<V8Console>(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut V8Console) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_v8_console_ptr() {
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
                Some(Self::trace_as_root_v8_console),
            ),
        );
    }
}

impl<T: Copy> BasicPersistent<T, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn clear_from_gc(this: *const Self) {
        if Self::is_valid(this) {
            PersistentRegion::free_node(
                WeakPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::clear_from_gc(this as *const PersistentBase);
        }
    }
}

impl<T: Copy, WeaknessPolicy: Copy> rt::Destroy for BasicPersistent<T, WeaknessPolicy>
where
    WeaknessPolicy: GetPersistentRegion,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<T, WeaknessPolicy>) {
        BasicPersistent::<T, WeaknessPolicy>::destroy(this)
    }
}

impl<T: Copy, WeaknessPolicy: Copy> New for BasicPersistent<T, WeaknessPolicy> {
    #[inline(always)]
    unsafe fn new(loc: SourceLocation) -> Self { BasicPersistent::<T, WeaknessPolicy>::new(loc) }
}

#[cfg(feature = "unittests")]
pub trait Construct_3: Sized {
    unsafe fn construct(this: *mut Self, raw: *mut Child, loc: SourceLocation);
}

pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, raw: *mut T, loc: SourceLocation);
}

#[cfg(feature = "unittests")]
pub trait Construct_2<const N: usize>: Sized {
    unsafe fn construct(this: *mut Self, raw: *mut SimpleGCedVtable<N>, loc: SourceLocation);
}

#[cfg(feature = "unittests")]
impl Construct_3 for BasicPersistent<Child, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, raw: *mut Child, loc: SourceLocation) {
        BasicPersistent::<Child, StrongPersistentPolicy>::construct_child(this, raw, loc)
    }
}

#[cfg(feature = "unittests")]
impl Construct_3 for BasicPersistent<Child, WeakPersistentPolicy> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, raw: *mut Child, loc: SourceLocation) {
        BasicPersistent::<Child, WeakPersistentPolicy>::construct_child(this, raw, loc)
    }
}

#[cfg(feature = "unittests")]
impl Construct<persistent_family_unittest::GCed>
    for BasicPersistent<persistent_family_unittest::GCed, StrongPersistentPolicy>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, raw: *mut persistent_family_unittest::GCed, loc: SourceLocation) {
        BasicPersistent::<persistent_family_unittest::GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(
            this, raw, loc,
        )
    }
}

#[cfg(feature = "unittests")]
impl Construct<cross_thread_persistent_unittest::GCed>
    for BasicPersistent<cross_thread_persistent_unittest::GCed, StrongPersistentPolicy>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, raw: *mut cross_thread_persistent_unittest::GCed, loc: SourceLocation) {
        BasicPersistent::<cross_thread_persistent_unittest::GCed, StrongPersistentPolicy>::construct_g_ced_ptr_g_ced(
            this, raw, loc,
        )
    }
}

#[cfg(feature = "unittests")]
impl Construct<marker_unittest::GCed> for BasicPersistent<marker_unittest::GCed, WeakPersistentPolicy> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, raw: *mut marker_unittest::GCed, loc: SourceLocation) {
        BasicPersistent::<marker_unittest::GCed, WeakPersistentPolicy>::construct_g_ced_ptr_g_ced(this, raw, loc)
    }
}

#[cfg(feature = "unittests")]
impl Construct<persistent_family_unittest::GCed>
    for BasicPersistent<persistent_family_unittest::GCed, WeakPersistentPolicy>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, raw: *mut persistent_family_unittest::GCed, loc: SourceLocation) {
        BasicPersistent::<persistent_family_unittest::GCed, WeakPersistentPolicy>::construct_g_ced_ptr_g_ced(
            this, raw, loc,
        )
    }
}

#[cfg(feature = "unittests")]
impl Construct<Parent> for BasicPersistent<Parent, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, raw: *mut Parent, loc: SourceLocation) {
        BasicPersistent::<Parent, StrongPersistentPolicy>::construct_parent(this, raw, loc)
    }
}

#[cfg(feature = "unittests")]
impl Construct<Parent> for BasicPersistent<Parent, WeakPersistentPolicy> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, raw: *mut Parent, loc: SourceLocation) {
        BasicPersistent::<Parent, WeakPersistentPolicy>::construct_parent(this, raw, loc)
    }
}

#[cfg(feature = "unittests")]
impl Construct_2<131072> for BasicPersistent131072Large {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, raw: *mut SimpleGCedVtable<131072>, loc: SourceLocation) {
        BasicPersistent131072Large::construct_131072(this, raw, loc)
    }
}

#[cfg(feature = "unittests")]
impl Construct_2<64> for BasicPersistent64 {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, raw: *mut SimpleGCedVtable<64>, loc: SourceLocation) {
        BasicPersistent64::construct_64(this, raw, loc)
    }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy> ConstructCopy for BasicPersistent<persistent_family_unittest::GCed, WeaknessPolicy>
where
    Self: Construct<persistent_family_unittest::GCed>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self, loc: SourceLocation) {
        BasicPersistent::<persistent_family_unittest::GCed, WeaknessPolicy>::construct_copy(this, other, loc)
    }
}

impl<T: Copy, WeaknessPolicy: Copy>
    json_parser::ConstructCopy<*mut BasicPersistent<T, WeaknessPolicy>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for BasicPersistent<T, WeaknessPolicy>
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *mut Self) {
        BasicPersistent::<T, WeaknessPolicy>::construct_move(this, other)
    }
}

impl<T: Copy, WeaknessPolicy: Copy> Destroy<(), (), (), 0, 0, 0> for BasicPersistent<T, WeaknessPolicy>
where
    WeaknessPolicy: GetPersistentRegion,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BasicPersistent::<T, WeaknessPolicy>::destroy(this) }
}

impl<T: Copy, WeaknessPolicy: Copy> AssignMove<*mut BasicPersistent<T, WeaknessPolicy>, (), ()>
    for BasicPersistent<T, WeaknessPolicy>
where
    WeaknessPolicy: GetPersistentRegion,
{
    #[inline(always)]
    unsafe fn assign_move(this: *mut Self, other: *mut Self) -> *mut Self {
        BasicPersistent::<T, WeaknessPolicy>::assign_move(this, other)
    }
}

impl<T: Copy, WeaknessPolicy: Copy> ToBool for BasicPersistent<T, WeaknessPolicy> {
    #[inline(always)]
    unsafe fn to_bool(this: *const Self) -> bool { BasicPersistent::<T, WeaknessPolicy>::to_bool(this) }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy> ToDerivedGCedPtr for BasicPersistent<DerivedGCed, WeaknessPolicy> {
    #[inline(always)]
    unsafe fn to_derived_g_ced_ptr(this: *const Self) -> *mut DerivedGCed {
        BasicPersistent::<DerivedGCed, WeaknessPolicy>::to_derived_g_ced_ptr(this)
    }
}

impl<T: Copy, WeaknessPolicy: Copy> ToGCedPtr<T> for BasicPersistent<T, WeaknessPolicy> {
    #[inline(always)]
    unsafe fn to_g_ced_ptr(this: *const Self) -> *mut T { BasicPersistent::<T, WeaknessPolicy>::to_g_ced_ptr(this) }
}

pub trait Assign<T>: Sized {
    unsafe fn assign(this: *mut Self, ptr: *mut T);
}

#[cfg(feature = "unittests")]
impl Assign<Cloner> for BasicPersistent<Cloner, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, ptr: *mut Cloner) {
        BasicPersistent::<Cloner, StrongPersistentPolicy>::assign(this, ptr)
    }
}

#[cfg(feature = "unittests")]
impl Assign<Cloner> for BasicPersistent<Cloner, WeakPersistentPolicy> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, ptr: *mut Cloner) {
        BasicPersistent::<Cloner, WeakPersistentPolicy>::assign(this, ptr)
    }
}

#[cfg(feature = "unittests")]
impl Assign<DestructionCounter> for BasicPersistent<DestructionCounter, WeakPersistentPolicy> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, ptr: *mut DestructionCounter) {
        BasicPersistent::<DestructionCounter, WeakPersistentPolicy>::assign(this, ptr)
    }
}

#[cfg(feature = "unittests")]
impl Assign<EphemeronHolderForKeyWithCallback>
    for BasicPersistent<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy>
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, ptr: *mut EphemeronHolderForKeyWithCallback) {
        BasicPersistent::<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy>::assign(this, ptr)
    }
}

#[cfg(feature = "unittests")]
impl Assign<persistent_family_unittest::GCed>
    for BasicPersistent<persistent_family_unittest::GCed, StrongPersistentPolicy>
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, ptr: *mut persistent_family_unittest::GCed) {
        BasicPersistent::<persistent_family_unittest::GCed, StrongPersistentPolicy>::assign(this, ptr)
    }
}

#[cfg(feature = "unittests")]
impl Assign<persistent_family_unittest::GCed>
    for BasicPersistent<persistent_family_unittest::GCed, WeakPersistentPolicy>
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, ptr: *mut persistent_family_unittest::GCed) {
        BasicPersistent::<persistent_family_unittest::GCed, WeakPersistentPolicy>::assign(this, ptr)
    }
}

#[cfg(feature = "unittests")]
impl Assign<GCedVtable<131072>> for BasicPersistent131072GCed {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, ptr: *mut GCedVtable<131072>) { BasicPersistent131072GCed::assign(this, ptr) }
}

#[cfg(feature = "unittests")]
impl Assign<GCedVtable<8>> for BasicPersistent8 {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, ptr: *mut GCedVtable<8>) { BasicPersistent8::assign(this, ptr) }
}

#[cfg(feature = "unittests")]
impl Assign<SimpleGCedVtable<131072>> for BasicPersistent131072Large {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, ptr: *mut SimpleGCedVtable<131072>) {
        BasicPersistent131072Large::assign(this, ptr)
    }
}

#[cfg(feature = "unittests")]
impl Assign<SimpleGCedVtable<16>> for BasicPersistent16 {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, ptr: *mut SimpleGCedVtable<16>) { BasicPersistent16::assign(this, ptr) }
}

#[cfg(feature = "unittests")]
impl Assign<SimpleGCedVtable<64>> for BasicPersistent64 {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, ptr: *mut SimpleGCedVtable<64>) { BasicPersistent64::assign(this, ptr) }
}

impl Assign<v8_microtask_queue::MicrotaskQueue>
    for BasicPersistent<v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy>
{
    #[inline(always)]
    unsafe fn assign(this: *mut Self, ptr: *mut v8_microtask_queue::MicrotaskQueue) {
        BasicPersistent::<v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy>::assign(this, ptr)
    }
}

impl Assign<ConsoleDelegate> for BasicPersistent<ConsoleDelegate, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, ptr: *mut ConsoleDelegate) {
        BasicPersistent::<ConsoleDelegate, StrongPersistentPolicy>::assign(this, ptr)
    }
}

#[cfg(feature = "unittests")]
impl Assign<Wrappable> for BasicPersistent<Wrappable, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, ptr: *mut Wrappable) {
        BasicPersistent::<Wrappable, StrongPersistentPolicy>::assign(this, ptr)
    }
}

#[cfg(feature = "unittests")]
impl Assign<WrappedData> for BasicPersistent<WrappedData, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, ptr: *mut WrappedData) {
        BasicPersistent::<WrappedData, StrongPersistentPolicy>::assign(this, ptr)
    }
}

impl Assign<MicrotaskQueue> for BasicPersistent<MicrotaskQueue, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, ptr: *mut MicrotaskQueue) {
        BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::assign(this, ptr)
    }
}

impl Assign<V8Console> for BasicPersistent<V8Console, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn assign(this: *mut Self, ptr: *mut V8Console) {
        BasicPersistent::<V8Console, StrongPersistentPolicy>::assign(this, ptr)
    }
}

impl<T: Copy, WeaknessPolicy: Copy> GetFromGc<T> for BasicPersistent<T, WeaknessPolicy> {
    #[inline(always)]
    unsafe fn get_from_gc(this: *const Self) -> *mut T { BasicPersistent::<T, WeaknessPolicy>::get_from_gc(this) }
}

impl<T: Copy, WeaknessPolicy: Copy> GetFromGc_2<T> for BasicPersistent<T, WeaknessPolicy> {
    #[inline(always)]
    unsafe fn get_from_gc(this: *const Self) -> *const T { BasicPersistent::<T, WeaknessPolicy>::get_from_gc_2(this) }
}

#[cfg(feature = "unittests")]
pub unsafe fn eq_derived_g_ced<WeaknessPolicy1: Copy>(
    p1: *const BasicPersistent<DerivedGCed, WeaknessPolicy1>,
    p2: *const BasicPersistent<persistent_family_unittest::GCed, WeaknessPolicy1>,
) -> bool {
    BasicPersistent::<DerivedGCed, WeaknessPolicy1>::get(p1) as *mut persistent_family_unittest::GCed
        == BasicPersistent::<persistent_family_unittest::GCed, WeaknessPolicy1>::get(p2)
}

pub trait Eq<T2, WeaknessPolicy2>: Sized {
    unsafe fn eq(p1: Self, p2: *const BasicPersistent<T2, WeaknessPolicy2>) -> bool;
}

#[cfg(feature = "unittests")]
pub unsafe fn eq<WeaknessPolicy1: Copy, WeaknessPolicy2: Copy>(
    p1: *const BasicPersistent<persistent_family_unittest::GCed, WeaknessPolicy1>,
    p2: *const BasicPersistent<persistent_family_unittest::GCed, WeaknessPolicy2>,
) -> bool {
    BasicPersistent::<persistent_family_unittest::GCed, WeaknessPolicy1>::get(p1)
        == BasicPersistent::<persistent_family_unittest::GCed, WeaknessPolicy2>::get(p2)
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy1: Copy> Eq<persistent_family_unittest::GCed, WeaknessPolicy1>
    for *const BasicPersistent<DerivedGCed, WeaknessPolicy1>
{
    #[inline(always)]
    unsafe fn eq(p1: Self, p2: *const BasicPersistent<persistent_family_unittest::GCed, WeaknessPolicy1>) -> bool {
        eq_derived_g_ced::<WeaknessPolicy1>(p1, p2)
    }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy2: Copy, WeaknessPolicy1: Copy> Eq<persistent_family_unittest::GCed, WeaknessPolicy2>
    for *const BasicPersistent<persistent_family_unittest::GCed, WeaknessPolicy1>
{
    #[inline(always)]
    unsafe fn eq(p1: Self, p2: *const BasicPersistent<persistent_family_unittest::GCed, WeaknessPolicy2>) -> bool {
        eq::<WeaknessPolicy1, WeaknessPolicy2>(p1, p2)
    }
}

#[cfg(feature = "unittests")]
impl Eq<SubClass, StrongPersistentPolicy> for *const BasicPersistent<SuperClass, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn eq(p1: Self, p2: *const BasicPersistent<SubClass, StrongPersistentPolicy>) -> bool {
        persistent::eq(p1, p2)
    }
}

#[cfg(feature = "unittests")]
pub unsafe fn ne<WeaknessPolicy1: Copy, WeaknessPolicy2: Copy>(
    p1: *const BasicPersistent<persistent_family_unittest::GCed, WeaknessPolicy1>,
    p2: *const BasicPersistent<persistent_family_unittest::GCed, WeaknessPolicy2>,
) -> bool {
    !eq::<WeaknessPolicy1, WeaknessPolicy2>(p1, p2)
}

#[cfg(feature = "unittests")]
pub unsafe fn eq_g_ced<MemberWeaknessTag: Copy, MemberWriteBarrierPolicy: Copy, PersistentWeaknessPolicy: Copy>(
    m: *const BasicMember<persistent_family_unittest::GCed, MemberWeaknessTag, MemberWriteBarrierPolicy>,
    p: *const BasicPersistent<persistent_family_unittest::GCed, PersistentWeaknessPolicy>,
) -> bool {
    <BasicMember<persistent_family_unittest::GCed, MemberWeaknessTag, MemberWriteBarrierPolicy>>::get(m)
        == BasicPersistent::<persistent_family_unittest::GCed, PersistentWeaknessPolicy>::get(p)
}
