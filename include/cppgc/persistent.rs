// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/persistent.h

use crate::include::v8_microtask_queue;
use crate::include::cppgc::internal::persistent_node::{PersistentNode, PersistentRegion};
use crate::include::cppgc::internal::pointer_policies::{KeepLocationPolicy, StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::sentinel_pointer::{SENTINEL_POINTER, SentinelPointer};
use crate::include::cppgc::visitor::{GetFromGc, GetFromGc_2, RootVisitor};
use crate::include::v8_inspector::ManagedChannel;
use crate::include::v8_maybe::{Dtor, OpAssign};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::NewWithLoc;
use crate::lib::source_location::source_location_impl;
use crate::src::debug::interface_types::ConsoleDelegate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::heap::cppgc_internal::persistent_node::ClearFromGc;
use crate::src::heap::memory_pool::Ctor;
use crate::src::inspector::v8_console::{CommandLineAPIScopeData, V8Console};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::ToBool_2;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::ToPtr;
use std::ptr;
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::lib::memory::ConstructCopy;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::cppgc::persistent;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::{cross_thread_persistent_unittest, heap_page_unittest, marker_unittest};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::EphemeronHolderForKeyWithCallback;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_unittest::Cloner;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    ConstructGCedWithInlinedArray, GCedWithInlinedArray, Large, SimpleGCed, Small,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{
    Child, DerivedGCed, DestructionCounter, GCed, Parent,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::workloads_unittest::{SubClass, SuperClass};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{Wrappable, WrappedData};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest::EqWithP1;
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::member::BasicMember;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::source_location::source_location;
#[cfg(not(feature = "libv8.so"))]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest;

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
    pub unsafe fn new() -> Self { Self { raw: ptr::null(), node: ptr::null_mut() } }

    #[inline]
    pub unsafe fn with_raw(raw: *const rt::c_void) -> Self { Self { raw, node: ptr::null_mut() } }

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
        (*(this as *mut Self)).raw = ptr::null();
        (*(this as *mut Self)).node = ptr::null_mut();
    }
}

rt::forward!(PersistentBase as ClearFromGc: clear_from_gc(this: *const Self) = Self::clear_from_gc);

/// The basic class from which all Persistent classes are generated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent<T, WeaknessPolicy> {
    pub base_persistent_base: PersistentBase,
    pub base_location_policy: KeepLocationPolicy,
    pub _of: PhantomData<(T, WeaknessPolicy)>,
}

impl<T: Copy, WeaknessPolicy: Copy> BasicPersistent<T, WeaknessPolicy> {
    /// Null-state/sentinel constructors.
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_persistent_base: PersistentBase::new(),
            base_location_policy: KeepLocationPolicy::with_location(loc),
            _of: PhantomData,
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
        <Self as Construct<T>>::construct(this, BasicPersistent::get(other) as *mut T, loc);
    }

    #[inline]
    pub unsafe fn construct_with_other_g_ced<OtherWeaknessPolicy: Copy>(
        this: *mut Self,
        other: *const BasicPersistent<T, OtherWeaknessPolicy>,
        loc: SourceLocation,
    ) where
        Self: Construct<T>,
    {
        <Self as Construct<T>>::construct(this, BasicPersistent::get(other), loc);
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
        PersistentBase::set_value(other as *mut PersistentBase, ptr::null());
        PersistentBase::set_node(other as *mut PersistentBase, ptr::null_mut());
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
        PersistentBase::set_value(other as *mut PersistentBase, ptr::null());
        PersistentBase::set_node(other as *mut PersistentBase, ptr::null_mut());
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
    pub unsafe fn to_ptr(this: *const Self) -> *mut T { Self::get(this) }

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
            PersistentBase::set_node(this as *mut PersistentBase, ptr::null_mut());
        }
        PersistentBase::set_value(this as *mut PersistentBase, ptr::null());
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
            && PersistentBase::get_value(this as *const PersistentBase) != SENTINEL_POINTER.to_ptr_const::<rt::c_void>()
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
impl<WeaknessPolicy: Copy> BasicPersistent<GCed, WeaknessPolicy> {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void, loc: SourceLocation) -> Self {
        Self {
            base_persistent_base: PersistentBase::new(),
            base_location_policy: KeepLocationPolicy::with_location(loc),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_value(s: SentinelPointer, loc: SourceLocation) -> Self {
        Self {
            base_persistent_base: PersistentBase::with_raw(s.to_ptr_const::<rt::c_void>()),
            base_location_policy: KeepLocationPolicy::with_location(loc),
            _of: PhantomData,
        }
    }

    /// Copy ctor.
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, other: *const Self, loc: SourceLocation)
    where
        Self: Construct<GCed>,
    {
        <Self as Construct<GCed>>::construct(this, Self::get(other), loc);
    }

    /// Constructor from member.
    #[inline]
    pub unsafe fn construct_with_member<MemberBarrierPolicy: Copy, MemberWeaknessTag: Copy>(
        this: *mut Self,
        member: *const BasicMember<GCed, MemberBarrierPolicy, MemberWeaknessTag>,
        loc: SourceLocation,
    ) where
        Self: Construct<GCed>,
    {
        <Self as Construct<GCed>>::construct(this, BasicMember::get(member), loc);
    }

    #[inline]
    pub unsafe fn assign_basic_persistent_keep_location_policy<OtherWeaknessPolicy: Copy>(
        this: *mut Self,
        other: *const BasicPersistent<DerivedGCed, OtherWeaknessPolicy>,
    ) -> *mut Self
    where
        Self: Assign<GCed>,
    {
        Self::assign_2(this, BasicPersistent::get(other) as *mut GCed)
    }

    #[inline]
    pub unsafe fn assign_basic_persistent_keep_location_policy_g_ced<OtherWeaknessPolicy: Copy>(
        this: *mut Self,
        other: *const BasicPersistent<GCed, OtherWeaknessPolicy>,
    ) -> *mut Self
    where
        Self: Assign<GCed>,
    {
        Self::assign_2(this, BasicPersistent::get(other))
    }

    /// Assignment from member.
    #[inline]
    pub unsafe fn assign_g_ced<MemberBarrierPolicy: Copy, MemberWeaknessTag: Copy>(
        this: *mut Self,
        member: *const BasicMember<GCed, MemberBarrierPolicy, MemberWeaknessTag>,
    ) -> *mut Self
    where
        Self: Assign<GCed>,
    {
        Self::assign_2(this, BasicMember::get(member))
    }

    #[inline]
    pub unsafe fn assign_sentinel_pointer(this: *mut Self, s: SentinelPointer) -> *mut Self
    where
        Self: Assign<GCed>,
    {
        <Self as Assign<GCed>>::assign(this, s.to_ptr::<GCed>());
        this
    }
}

impl BasicPersistent<MicrotaskQueue, WeakPersistentPolicy> {
    #[cfg(not(feature = "libv8.so"))]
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

#[cfg(not(feature = "libv8.so"))]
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
        RootVisitor::trace(root_visitor, ptr as *const Self);
    }
}

#[cfg(not(feature = "libv8.so"))]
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
        RootVisitor::trace(root_visitor, ptr as *const Self);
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
        BasicPersistent<Child, WeaknessPolicy>: ConstructChild,
        Parent: ToValue<WeaknessPolicy>,
    {
        <BasicPersistent<Child, WeaknessPolicy> as ConstructChild>::construct(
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

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut v8_microtask_queue::MicrotaskQueue) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<v8_microtask_queue::MicrotaskQueue>() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::free_node(
                WeakPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, ptr::null_mut());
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

#[cfg(not(feature = "libv8.so"))]
impl BasicPersistent<ConsoleDelegate, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn trace_as_root_console_delegate(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace_basic_persistent(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut ConsoleDelegate) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<ConsoleDelegate>() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::free_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, ptr::null_mut());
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

#[cfg(not(feature = "libv8.so"))]
impl BasicPersistent<MicrotaskQueue, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn trace_as_root_microtask_queue(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut MicrotaskQueue) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<MicrotaskQueue>() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::free_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, ptr::null_mut());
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

#[cfg(not(feature = "libv8.so"))]
impl BasicPersistent<V8Console, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn trace_as_root_v8_console(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::trace(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, ptr: *mut V8Console) {
        if Self::is_valid(this) {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<V8Console>() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::set_value(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::free_node(
                StrongPersistentPolicy::get_persistent_region(PersistentBase::get_value(this as *const PersistentBase)),
                PersistentBase::get_node(this as *const PersistentBase),
            );
            PersistentBase::set_node(this as *mut PersistentBase, ptr::null_mut());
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

impl<T: Copy, WeaknessPolicy: Copy> NewWithLoc for BasicPersistent<T, WeaknessPolicy> {
    #[inline(always)]
    unsafe fn new(loc: SourceLocation) -> Self { BasicPersistent::<T, WeaknessPolicy>::new(loc) }
}

#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Child, StrongPersistentPolicy> as ConstructChild: construct(this: *mut Self, raw: *mut Child, loc: SourceLocation) = Self::construct_child);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Child, WeakPersistentPolicy> as ConstructChild: construct(this: *mut Self, raw: *mut Child, loc: SourceLocation) = Self::construct_child);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<GCed, StrongPersistentPolicy> as Construct<GCed>: construct(this: *mut Self, raw: *mut GCed, loc: SourceLocation) = Self::construct_g_ced_ptr);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<cross_thread_persistent_unittest::GCed, StrongPersistentPolicy> as Construct<cross_thread_persistent_unittest::GCed>: construct(this: *mut Self, raw: *mut cross_thread_persistent_unittest::GCed, loc: SourceLocation) = Self::construct_g_ced_ptr);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<marker_unittest::GCed, WeakPersistentPolicy> as Construct<marker_unittest::GCed>: construct(this: *mut Self, raw: *mut marker_unittest::GCed, loc: SourceLocation) = Self::construct_g_ced_ptr);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<GCed, WeakPersistentPolicy> as Construct<GCed>: construct(this: *mut Self, raw: *mut GCed, loc: SourceLocation) = Self::construct_g_ced_ptr);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<GCedWithInlinedArray<Large>, StrongPersistentPolicy> as ConstructGCedWithInlinedArray<131072>: construct(this: *mut Self, raw: *mut GCedWithInlinedArray<Large>, loc: SourceLocation) = Self::construct_large);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<GCedWithInlinedArray<Small>, StrongPersistentPolicy> as ConstructGCedWithInlinedArray<64>: construct(this: *mut Self, raw: *mut GCedWithInlinedArray<Small>, loc: SourceLocation) = Self::construct_small);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Parent, StrongPersistentPolicy> as Construct<Parent>: construct(this: *mut Self, raw: *mut Parent, loc: SourceLocation) = Self::construct_parent);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Parent, WeakPersistentPolicy> as Construct<Parent>: construct(this: *mut Self, raw: *mut Parent, loc: SourceLocation) = Self::construct_parent);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Large, StrongPersistentPolicy> as minor_gc_unittest::Construct<131072>: construct(this: *mut Self, raw: *mut Large, loc: SourceLocation) = Self::construct_131072);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Small, StrongPersistentPolicy> as minor_gc_unittest::Construct<64>: construct(this: *mut Self, raw: *mut Small, loc: SourceLocation) = Self::construct_64);

pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, raw: *mut T, loc: SourceLocation);
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy> ConstructCopy for BasicPersistent<GCed, WeaknessPolicy>
where
    Self: Construct<GCed>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, other: *const Self, loc: SourceLocation) {
        BasicPersistent::<GCed, WeaknessPolicy>::construct_copy(this, other, loc)
    }
}

impl<T: Copy, WeaknessPolicy: Copy>
    Ctor<*mut BasicPersistent<T, WeaknessPolicy>, 0, (), (), (), (), (), (), (), (), (), ()>
    for BasicPersistent<T, WeaknessPolicy>
{
    #[inline(always)]
    unsafe fn ctor(this: *mut Self, other: *mut Self) {
        BasicPersistent::<T, WeaknessPolicy>::construct_move(this, other)
    }
}

impl<T: Copy, WeaknessPolicy: Copy> Dtor<(), (), (), 0, 0, 0> for BasicPersistent<T, WeaknessPolicy>
where
    WeaknessPolicy: GetPersistentRegion,
{
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { BasicPersistent::<T, WeaknessPolicy>::destroy(this) }
}

impl<T: Copy, WeaknessPolicy: Copy> OpAssign<*mut BasicPersistent<T, WeaknessPolicy>, (), (), ()>
    for BasicPersistent<T, WeaknessPolicy>
where
    WeaknessPolicy: GetPersistentRegion,
{
    #[inline(always)]
    unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        BasicPersistent::<T, WeaknessPolicy>::assign_move(this, other)
    }
}

pub trait Assign<T>: Sized {
    unsafe fn assign(this: *mut Self, ptr: *mut T);
}

impl<T: Copy, WeaknessPolicy: Copy> ToBool_2 for BasicPersistent<T, WeaknessPolicy> {
    #[inline(always)]
    unsafe fn to_bool(this: *const Self) -> bool { BasicPersistent::<T, WeaknessPolicy>::to_bool(this) }
}

impl<T: Copy, WeaknessPolicy: Copy> ToPtr<T> for BasicPersistent<T, WeaknessPolicy> {
    #[inline(always)]
    unsafe fn to_ptr(this: *const Self) -> *mut T { BasicPersistent::<T, WeaknessPolicy>::to_ptr(this) }
}

pub trait GetPersistentRegion: Sized {
    unsafe fn get_persistent_region(object: *const rt::c_void) -> *mut PersistentRegion;
}

#[cfg(feature = "unittests")]
pub trait ConstructChild: Sized {
    unsafe fn construct(this: *mut Self, raw: *mut Child, loc: SourceLocation);
}

pub trait ToValue<WeaknessPolicy>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Cloner, StrongPersistentPolicy> as Assign<Cloner>: assign(this: *mut Self, ptr: *mut Cloner) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Cloner, WeakPersistentPolicy> as Assign<Cloner>: assign(this: *mut Self, ptr: *mut Cloner) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<DestructionCounter, WeakPersistentPolicy> as Assign<DestructionCounter>: assign(this: *mut Self, ptr: *mut DestructionCounter) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy> as Assign<EphemeronHolderForKeyWithCallback>: assign(this: *mut Self, ptr: *mut EphemeronHolderForKeyWithCallback) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<GCed, StrongPersistentPolicy> as Assign<GCed>: assign(this: *mut Self, ptr: *mut GCed) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<GCed, WeakPersistentPolicy> as Assign<GCed>: assign(this: *mut Self, ptr: *mut GCed) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<heap_page_unittest::GCed<131072>, StrongPersistentPolicy> as Assign<heap_page_unittest::GCed<131072>>: assign(this: *mut Self, ptr: *mut heap_page_unittest::GCed<131072>) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<heap_page_unittest::GCed<8>, StrongPersistentPolicy> as Assign<heap_page_unittest::GCed<8>>: assign(this: *mut Self, ptr: *mut heap_page_unittest::GCed<8>) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Large, StrongPersistentPolicy> as Assign<Large>: assign(this: *mut Self, ptr: *mut Large) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<SimpleGCed<16>, StrongPersistentPolicy> as Assign<SimpleGCed<16>>: assign(this: *mut Self, ptr: *mut SimpleGCed<16>) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Small, StrongPersistentPolicy> as Assign<Small>: assign(this: *mut Self, ptr: *mut Small) = Self::assign);
rt::forward!(BasicPersistent<v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy> as Assign<v8_microtask_queue::MicrotaskQueue>: assign(this: *mut Self, ptr: *mut v8_microtask_queue::MicrotaskQueue) = Self::assign);
rt::forward!(BasicPersistent<ConsoleDelegate, StrongPersistentPolicy> as Assign<ConsoleDelegate>: assign(this: *mut Self, ptr: *mut ConsoleDelegate) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Wrappable, StrongPersistentPolicy> as Assign<Wrappable>: assign(this: *mut Self, ptr: *mut Wrappable) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<WrappedData, StrongPersistentPolicy> as Assign<WrappedData>: assign(this: *mut Self, ptr: *mut WrappedData) = Self::assign);
rt::forward!(BasicPersistent<MicrotaskQueue, StrongPersistentPolicy> as Assign<MicrotaskQueue>: assign(this: *mut Self, ptr: *mut MicrotaskQueue) = Self::assign);
rt::forward!(BasicPersistent<V8Console, StrongPersistentPolicy> as Assign<V8Console>: assign(this: *mut Self, ptr: *mut V8Console) = Self::assign);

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
    p2: *const BasicPersistent<GCed, WeaknessPolicy1>,
) -> bool {
    BasicPersistent::get(p1) as *mut GCed == BasicPersistent::get(p2)
}

#[cfg(feature = "unittests")]
pub unsafe fn eq<WeaknessPolicy1: Copy, WeaknessPolicy2: Copy>(
    p1: *const BasicPersistent<GCed, WeaknessPolicy1>,
    p2: *const BasicPersistent<GCed, WeaknessPolicy2>,
) -> bool {
    BasicPersistent::get(p1) == BasicPersistent::get(p2)
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy1: Copy> EqWithP1<GCed, WeaknessPolicy1> for *const BasicPersistent<DerivedGCed, WeaknessPolicy1> {
    #[inline(always)]
    unsafe fn eq(p1: Self, p2: *const BasicPersistent<GCed, WeaknessPolicy1>) -> bool {
        eq_derived_g_ced::<WeaknessPolicy1>(p1, p2)
    }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy2: Copy, WeaknessPolicy1: Copy> EqWithP1<GCed, WeaknessPolicy2>
    for *const BasicPersistent<GCed, WeaknessPolicy1>
{
    #[inline(always)]
    unsafe fn eq(p1: Self, p2: *const BasicPersistent<GCed, WeaknessPolicy2>) -> bool {
        eq::<WeaknessPolicy1, WeaknessPolicy2>(p1, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*const BasicPersistent<SuperClass, StrongPersistentPolicy> as EqWithP1<SubClass, StrongPersistentPolicy>: eq(p1: Self, p2: *const BasicPersistent<SubClass, StrongPersistentPolicy>) -> bool = persistent::eq);

#[cfg(feature = "unittests")]
pub unsafe fn ne<WeaknessPolicy1: Copy, WeaknessPolicy2: Copy>(
    p1: *const BasicPersistent<GCed, WeaknessPolicy1>,
    p2: *const BasicPersistent<GCed, WeaknessPolicy2>,
) -> bool {
    !eq(p1, p2)
}

#[cfg(feature = "unittests")]
pub unsafe fn eq_g_ced<MemberWriteBarrierPolicy: Copy, MemberWeaknessTag: Copy, PersistentWeaknessPolicy: Copy>(
    m: *const BasicMember<GCed, MemberWeaknessTag, MemberWriteBarrierPolicy>,
    p: *const BasicPersistent<GCed, PersistentWeaknessPolicy>,
) -> bool {
    BasicMember::get(m) == BasicPersistent::get(p)
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/include/cppgc/persistent.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
