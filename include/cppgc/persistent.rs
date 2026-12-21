// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/persistent.h

use crate::include::v8_microtask_queue;
use crate::include::cppgc::internal::persistent_node::{PersistentNode, PersistentRegion};
use crate::include::cppgc::internal::pointer_policies::{KeepLocationPolicy, StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::sentinel_pointer::{SENTINEL_POINTER, SentinelPointer};
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_inspector::ManagedChannel;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::NewWithLoc;
use crate::lib::source_location::source_location_impl;
use crate::src::debug::interface_types::ConsoleDelegate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::inspector::v8_console::{CommandLineAPIScopeData, V8Console};
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::include::cppgc::persistent;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::{
    cross_thread_persistent_unittest, heap_page_unittest, marker_unittest, minor_gc_unittest,
};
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
use crate::include::cppgc::trace_trait::{GetTraceDescriptor, TraceTraitImpl};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::source_location::source_location;

/// PersistentBase always refers to the object as const object and defers to
/// BasicPersistent on casting to the right type as needed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase {
    pub raw: Ptr<rt::c_void>,
    pub node: Ptr<PersistentNode>,
}

impl PersistentBase {
    #[inline]
    pub unsafe fn new() -> Self { Self { raw: Ptr::null(), node: Ptr::null() } }

    #[inline]
    pub unsafe fn with_raw(raw: Ptr<rt::c_void>) -> Self { Self { raw, node: Ptr::null() } }

    #[inline]
    pub unsafe fn get_value(&self) -> Ptr<rt::c_void> { self.raw }

    #[inline]
    pub unsafe fn set_value(&self, value: Ptr<rt::c_void>) { self.m().raw = value; }

    #[inline]
    pub unsafe fn get_node(&self) -> Ptr<PersistentNode> { self.node }

    #[inline]
    pub unsafe fn set_node(&self, node: Ptr<PersistentNode>) { self.m().node = node; }

    /// Performs a shallow clear which assumes that internal persistent nodes are
    /// destroyed elsewhere.
    #[inline]
    pub unsafe fn clear_from_gc(&self) {
        self.m().raw = Ptr::null();
        self.m().node = Ptr::null();
    }
}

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
    pub unsafe fn construct_g_ced_2(&self, raw: Ptr<T>, loc: SourceLocation)
    where
        Self: Construct<T>,
    {
        <Self as Construct<T>>::construct(self, raw, loc);
    }

    /// Heterogeneous ctor.
    #[inline]
    pub unsafe fn construct_with_other<U: Copy, OtherWeaknessPolicy: Copy>(
        &self,
        other: Ptr<BasicPersistent<U, OtherWeaknessPolicy>>,
        loc: SourceLocation,
    ) where
        Self: Construct<T>,
    {
        <Self as Construct<T>>::construct(self, other.get().cast(), loc);
    }

    #[inline]
    pub unsafe fn construct_with_other_g_ced<OtherWeaknessPolicy: Copy>(
        &self,
        other: Ptr<BasicPersistent<T, OtherWeaknessPolicy>>,
        loc: SourceLocation,
    ) where
        Self: Construct<T>,
    {
        <Self as Construct<T>>::construct(self, other.get(), loc);
    }

    /// Move ctor. The heterogeneous move ctor is not supported since e.g.
    /// persistent can't reuse persistent node from weak persistent.
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        *self.p().cast::<PersistentBase>().m() = other.base_persistent_base;
        self.m().base_location_policy = other.base_location_policy;
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().get_node().update_owner(self.p().cast());
        other.cast::<PersistentBase>().set_value(Ptr::null());
        other.cast::<PersistentBase>().set_node(Ptr::null());
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        WeaknessPolicy: GetPersistentRegion,
    {
        self.clear();
    }

    /// Copy assignment.
    #[inline]
    pub unsafe fn assign_basic_persistent(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        Self: Assign<T>,
    {
        self.assign_2(other.get())
    }

    /// Move assignment.
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        WeaknessPolicy: GetPersistentRegion,
    {
        if self.p() == other {
            return self.p();
        }
        self.clear();
        *self.p().cast::<PersistentBase>().m() = other.base_persistent_base;
        self.m().base_location_policy = other.base_location_policy;
        if !self.is_valid() {
            return self.p();
        }
        self.p().cast::<PersistentBase>().get_node().update_owner(self.p().cast());
        other.cast::<PersistentBase>().set_value(Ptr::null());
        other.cast::<PersistentBase>().set_node(Ptr::null());
        self.p()
    }

    #[inline]
    pub unsafe fn assign_2(&self, other: Ptr<T>) -> Ptr<Self>
    where
        Self: Assign<T>,
    {
        <Self as Assign<T>>::assign(self, other);
        self.p()
    }

    #[inline]
    pub unsafe fn assign_ptrrtcvoid(&self, p1: Ptr<rt::c_void>) -> Ptr<Self>
    where
        WeaknessPolicy: GetPersistentRegion,
    {
        self.clear();
        self.p()
    }

    #[inline]
    pub unsafe fn to_bool(&self) -> bool { !self.get().is_null() }

    /// Historically we allow implicit conversions to T*.
    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn to_ptr(&self) -> Ptr<T> { self.get() }

    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<T> { self.get() }

    /// CFI cast exemption to allow passing SentinelPointer through T* and support
    /// heterogeneous assignments between different Member and Persistent handles
    /// based on their actual types.
    #[inline]
    pub unsafe fn get(&self) -> Ptr<T> {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        self.p().cast::<PersistentBase>().get_value().cast()
    }

    #[inline]
    pub unsafe fn clear(&self)
    where
        WeaknessPolicy: GetPersistentRegion,
    {
        // Simplified version of `Assign()` to allow calling without a complete type
        // `T`.
        if self.is_valid() {
            <WeaknessPolicy as GetPersistentRegion>::get_persistent_region(
                self.p().cast::<PersistentBase>().get_value(),
            )
            .free_node(self.p().cast::<PersistentBase>().get_node());
            self.p().cast::<PersistentBase>().set_node(Ptr::null());
        }
        self.p().cast::<PersistentBase>().set_value(Ptr::null());
    }

    #[inline]
    pub unsafe fn release(&self) -> Ptr<T>
    where
        WeaknessPolicy: GetPersistentRegion,
    {
        let result = self.get();
        self.clear();
        result
    }

    #[inline]
    pub unsafe fn is_valid(&self) -> bool {
        // Ideally, handling SENTINEL_POINTER would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !self.p().cast::<PersistentBase>().get_value().is_null()
            && self.p().cast::<PersistentBase>().get_value() != SENTINEL_POINTER.to_ptr::<rt::c_void>()
    }

    /// Set Get() for details.
    #[inline]
    pub unsafe fn get_from_gc(&self) -> Ptr<T> { self.p().cast::<PersistentBase>().get_value().cast() }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy> BasicPersistent<GCed, WeaknessPolicy> {
    #[inline]
    pub unsafe fn new_ptrrtcvoid(p1: Ptr<rt::c_void>, loc: SourceLocation) -> Self {
        Self {
            base_persistent_base: PersistentBase::new(),
            base_location_policy: KeepLocationPolicy::with_location(loc),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn with_value(s: SentinelPointer, loc: SourceLocation) -> Self {
        Self {
            base_persistent_base: PersistentBase::with_raw(s.to_ptr::<rt::c_void>()),
            base_location_policy: KeepLocationPolicy::with_location(loc),
            _of: PhantomData,
        }
    }

    /// Copy ctor.
    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>, loc: SourceLocation)
    where
        Self: Construct<GCed>,
    {
        <Self as Construct<GCed>>::construct(self, other.get(), loc);
    }

    /// Constructor from member.
    #[inline]
    pub unsafe fn construct_with_member<MemberBarrierPolicy: Copy, MemberWeaknessTag: Copy>(
        &self,
        member: Ptr<BasicMember<GCed, MemberBarrierPolicy, MemberWeaknessTag>>,
        loc: SourceLocation,
    ) where
        Self: Construct<GCed>,
    {
        <Self as Construct<GCed>>::construct(self, member.get(), loc);
    }

    #[inline]
    pub unsafe fn assign_basic_persistent_keep_location_policy<OtherWeaknessPolicy: Copy>(
        &self,
        other: Ptr<BasicPersistent<DerivedGCed, OtherWeaknessPolicy>>,
    ) -> Ptr<Self>
    where
        Self: Assign<GCed>,
    {
        self.assign_2(other.get().cast())
    }

    #[inline]
    pub unsafe fn assign_basic_persistent_keep_location_policy_g_ced<OtherWeaknessPolicy: Copy>(
        &self,
        other: Ptr<BasicPersistent<GCed, OtherWeaknessPolicy>>,
    ) -> Ptr<Self>
    where
        Self: Assign<GCed>,
    {
        self.assign_2(other.get())
    }

    /// Assignment from member.
    #[inline]
    pub unsafe fn assign_g_ced<MemberBarrierPolicy: Copy, MemberWeaknessTag: Copy>(
        &self,
        member: Ptr<BasicMember<GCed, MemberBarrierPolicy, MemberWeaknessTag>>,
    ) -> Ptr<Self>
    where
        Self: Assign<GCed>,
    {
        self.assign_2(member.get())
    }

    #[inline]
    pub unsafe fn assign_sentinel_pointer(&self, s: SentinelPointer) -> Ptr<Self>
    where
        Self: Assign<GCed>,
    {
        <Self as Assign<GCed>>::assign(self, s.to_ptr::<GCed>());
        self.p()
    }
}

#[cfg(not(feature = "libv8.so"))]
impl BasicPersistent<MicrotaskQueue, WeakPersistentPolicy> {
    /// Raw value constructors.
    #[inline]
    pub unsafe fn construct_microtask_queue(&self, raw: Ptr<MicrotaskQueue>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_microtask_queue)),
        );
    }

    pub unsafe fn trace_as_root_plain_microtask_queue(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl BasicPersistent<CommandLineAPIScopeData, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_command_line_api_scope_data(&self, raw: Ptr<CommandLineAPIScopeData>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_command_line_api_scope_data)),
        );
    }

    pub unsafe fn trace_as_root_plain_command_line_api_scope_data(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

#[cfg(not(feature = "libv8.so"))]
impl BasicPersistent<ManagedChannel, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn construct_managed_channel(&self, raw: Ptr<ManagedChannel>, loc: SourceLocation) {
        *self.p().cast::<PersistentBase>().m() = PersistentBase::with_raw(raw.cast());
        self.m().base_location_policy = KeepLocationPolicy::with_location(loc);
        if !self.is_valid() {
            return;
        }
        self.p().cast::<PersistentBase>().set_node(
            StrongPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_managed_channel)),
        );
    }

    pub unsafe fn trace_as_root_plain_managed_channel(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }
}

impl<T: Copy> BasicPersistent<T, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn deref(&self) -> Ptr<T> { self.get() }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn trace_as_root(root_visitor: Ptr<RootVisitor>, ptr: Ptr<rt::c_void>)
    where
        TraceTraitImpl<T>: GetTraceDescriptor,
    {
        root_visitor.trace::<T>(ptr.cast());
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline]
    pub unsafe fn trace_as_root_2(root_visitor: Ptr<RootVisitor>, ptr: Ptr<rt::c_void>) {
        root_visitor.trace_basic_persistent::<T>(ptr.cast());
    }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy> BasicPersistent<Parent, WeaknessPolicy> {
    #[inline]
    pub unsafe fn to(&self, ret: Ptr<BasicPersistent<Child, WeaknessPolicy>>)
    where
        BasicPersistent<Child, WeaknessPolicy>: ConstructChild,
        Parent: ToValue<WeaknessPolicy>,
    {
        <BasicPersistent<Child, WeaknessPolicy> as ConstructChild>::construct(
            &ret,
            self.get().cast(),
            SourceLocation::current(source_location { __ptr: <Parent as ToValue<WeaknessPolicy>>::value().p() }),
        );
    }
}

impl<T: Copy> BasicPersistent<T, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn trace_as_root(root_visitor: Ptr<RootVisitor>, ptr: Ptr<rt::c_void>)
    where
        RootVisitor: Trace<T>,
    {
        <RootVisitor as Trace<T>>::trace(&root_visitor, ptr.cast());
    }

    #[inline]
    pub unsafe fn clear_from_gc(&self) {
        if self.is_valid() {
            WeakPersistentPolicy::get_persistent_region(self.p().cast::<PersistentBase>().get_value())
                .free_node(self.p().cast::<PersistentBase>().get_node());
            self.p().cast::<PersistentBase>().clear_from_gc();
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl BasicPersistent<v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy> {
    pub unsafe fn trace_as_root_plain_microtask_queue(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign(&self, ptr: Ptr<v8_microtask_queue::MicrotaskQueue>) {
        if self.is_valid() {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<v8_microtask_queue::MicrotaskQueue>() {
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
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_microtask_queue)),
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl BasicPersistent<ConsoleDelegate, StrongPersistentPolicy> {
    pub unsafe fn trace_as_root_plain_console_delegate(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root_2(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign(&self, ptr: Ptr<ConsoleDelegate>) {
        if self.is_valid() {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<ConsoleDelegate>() {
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
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_console_delegate)),
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl BasicPersistent<MicrotaskQueue, StrongPersistentPolicy> {
    pub unsafe fn trace_as_root_plain_microtask_queue(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign(&self, ptr: Ptr<MicrotaskQueue>) {
        if self.is_valid() {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<MicrotaskQueue>() {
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
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_microtask_queue)),
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl BasicPersistent<V8Console, StrongPersistentPolicy> {
    pub unsafe fn trace_as_root_plain_v8_console(p0: *mut RootVisitor, p1: *const rt::c_void) {
        Self::trace_as_root(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn assign(&self, ptr: Ptr<V8Console>) {
        if self.is_valid() {
            if !ptr.is_null() && ptr != SENTINEL_POINTER.to_ptr::<V8Console>() {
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
                .allocate_node(self.p().cast(), Some(Self::trace_as_root_plain_v8_console)),
        );
    }
}

impl<T: Copy, WeaknessPolicy: Copy> rt::Destroy for BasicPersistent<T, WeaknessPolicy>
where
    WeaknessPolicy: GetPersistentRegion,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<T, WeaknessPolicy>) {
        BasicPersistent::<T, WeaknessPolicy>::destroy(&*this)
    }
}

rt::leads!([T: Copy, WeaknessPolicy: Copy] BasicPersistent<T, WeaknessPolicy> => T, |this| this.arrow());

impl<T: Copy, WeaknessPolicy: Copy> NewWithLoc for BasicPersistent<T, WeaknessPolicy> {
    #[inline(always)]
    unsafe fn new(loc: SourceLocation) -> Self { BasicPersistent::<T, WeaknessPolicy>::new(loc) }
}

#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Child, StrongPersistentPolicy> as ConstructChild: construct(&self, raw: Ptr<Child>, loc: SourceLocation) = Self::construct_child);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Child, WeakPersistentPolicy> as ConstructChild: construct(&self, raw: Ptr<Child>, loc: SourceLocation) = Self::construct_child);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<GCed, StrongPersistentPolicy> as Construct<GCed>: construct(&self, raw: Ptr<GCed>, loc: SourceLocation) = Self::construct_g_ced_ptr);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<cross_thread_persistent_unittest::GCed, StrongPersistentPolicy> as Construct<cross_thread_persistent_unittest::GCed>: construct(&self, raw: Ptr<cross_thread_persistent_unittest::GCed>, loc: SourceLocation) = Self::construct_g_ced_ptr);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<GCed, WeakPersistentPolicy> as Construct<GCed>: construct(&self, raw: Ptr<GCed>, loc: SourceLocation) = Self::construct_g_ced_ptr);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<marker_unittest::GCed, WeakPersistentPolicy> as Construct<marker_unittest::GCed>: construct(&self, raw: Ptr<marker_unittest::GCed>, loc: SourceLocation) = Self::construct_g_ced_ptr);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<GCedWithInlinedArray<Large>, StrongPersistentPolicy> as ConstructGCedWithInlinedArray<131072>: construct(&self, raw: Ptr<GCedWithInlinedArray<Large>>, loc: SourceLocation) = Self::construct_large);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<GCedWithInlinedArray<Small>, StrongPersistentPolicy> as ConstructGCedWithInlinedArray<64>: construct(&self, raw: Ptr<GCedWithInlinedArray<Small>>, loc: SourceLocation) = Self::construct_small);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Parent, StrongPersistentPolicy> as Construct<Parent>: construct(&self, raw: Ptr<Parent>, loc: SourceLocation) = Self::construct_parent);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Parent, WeakPersistentPolicy> as Construct<Parent>: construct(&self, raw: Ptr<Parent>, loc: SourceLocation) = Self::construct_parent);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Large, StrongPersistentPolicy> as minor_gc_unittest::Construct<131072>: construct(&self, raw: Ptr<Large>, loc: SourceLocation) = Self::construct_131072);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Small, StrongPersistentPolicy> as minor_gc_unittest::Construct<64>: construct(&self, raw: Ptr<Small>, loc: SourceLocation) = Self::construct_64);

pub trait Construct<T>: Sized {
    unsafe fn construct(&self, raw: Ptr<T>, loc: SourceLocation);
}

pub trait Assign<T>: Sized {
    unsafe fn assign(&self, ptr: Ptr<T>);
}

pub trait GetPersistentRegion: Sized {
    unsafe fn get_persistent_region(object: Ptr<rt::c_void>) -> Ptr<PersistentRegion>;
}

#[cfg(feature = "unittests")]
pub trait ConstructChild: Sized {
    unsafe fn construct(&self, raw: Ptr<Child>, loc: SourceLocation);
}

pub trait ToValue<WeaknessPolicy>: Sized {
    unsafe fn value() -> &'static rt::Const<source_location_impl>;
}

pub trait Trace<T>: Sized {
    unsafe fn trace(&self, p: Ptr<BasicPersistent<T, WeakPersistentPolicy>>);
}

#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Cloner, StrongPersistentPolicy> as Assign<Cloner>: assign(&self, ptr: Ptr<Cloner>) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Cloner, WeakPersistentPolicy> as Assign<Cloner>: assign(&self, ptr: Ptr<Cloner>) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<DestructionCounter, WeakPersistentPolicy> as Assign<DestructionCounter>: assign(&self, ptr: Ptr<DestructionCounter>) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy> as Assign<EphemeronHolderForKeyWithCallback>: assign(&self, ptr: Ptr<EphemeronHolderForKeyWithCallback>) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<GCed, StrongPersistentPolicy> as Assign<GCed>: assign(&self, ptr: Ptr<GCed>) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<GCed, WeakPersistentPolicy> as Assign<GCed>: assign(&self, ptr: Ptr<GCed>) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<heap_page_unittest::GCed<131072>, StrongPersistentPolicy> as Assign<heap_page_unittest::GCed<131072>>: assign(&self, ptr: Ptr<heap_page_unittest::GCed<131072>>) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<heap_page_unittest::GCed<8>, StrongPersistentPolicy> as Assign<heap_page_unittest::GCed<8>>: assign(&self, ptr: Ptr<heap_page_unittest::GCed<8>>) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Large, StrongPersistentPolicy> as Assign<Large>: assign(&self, ptr: Ptr<Large>) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<SimpleGCed<16>, StrongPersistentPolicy> as Assign<SimpleGCed<16>>: assign(&self, ptr: Ptr<SimpleGCed<16>>) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Small, StrongPersistentPolicy> as Assign<Small>: assign(&self, ptr: Ptr<Small>) = Self::assign);
rt::forward!(BasicPersistent<v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy> as Assign<v8_microtask_queue::MicrotaskQueue>: assign(&self, ptr: Ptr<v8_microtask_queue::MicrotaskQueue>) = Self::assign);
rt::forward!(BasicPersistent<ConsoleDelegate, StrongPersistentPolicy> as Assign<ConsoleDelegate>: assign(&self, ptr: Ptr<ConsoleDelegate>) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<Wrappable, StrongPersistentPolicy> as Assign<Wrappable>: assign(&self, ptr: Ptr<Wrappable>) = Self::assign);
#[cfg(feature = "unittests")]
rt::forward!(BasicPersistent<WrappedData, StrongPersistentPolicy> as Assign<WrappedData>: assign(&self, ptr: Ptr<WrappedData>) = Self::assign);
rt::forward!(BasicPersistent<MicrotaskQueue, StrongPersistentPolicy> as Assign<MicrotaskQueue>: assign(&self, ptr: Ptr<MicrotaskQueue>) = Self::assign);
rt::forward!(BasicPersistent<V8Console, StrongPersistentPolicy> as Assign<V8Console>: assign(&self, ptr: Ptr<V8Console>) = Self::assign);

#[cfg(feature = "unittests")]
pub unsafe fn eq_derived_g_ced<WeaknessPolicy1: Copy>(
    p1: Ptr<BasicPersistent<DerivedGCed, WeaknessPolicy1>>,
    p2: Ptr<BasicPersistent<GCed, WeaknessPolicy1>>,
) -> bool {
    p1.get().cast() == p2.get()
}

#[cfg(feature = "unittests")]
pub unsafe fn eq<WeaknessPolicy1: Copy, WeaknessPolicy2: Copy>(
    p1: Ptr<BasicPersistent<GCed, WeaknessPolicy1>>,
    p2: Ptr<BasicPersistent<GCed, WeaknessPolicy2>>,
) -> bool {
    p1.get() == p2.get()
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy1: Copy> EqWithP1<GCed, WeaknessPolicy1> for Ptr<BasicPersistent<DerivedGCed, WeaknessPolicy1>> {
    #[inline(always)]
    unsafe fn eq(p1: Self, p2: Ptr<BasicPersistent<GCed, WeaknessPolicy1>>) -> bool {
        eq_derived_g_ced::<WeaknessPolicy1>(p1, p2)
    }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy2: Copy, WeaknessPolicy1: Copy> EqWithP1<GCed, WeaknessPolicy2>
    for Ptr<BasicPersistent<GCed, WeaknessPolicy1>>
{
    #[inline(always)]
    unsafe fn eq(p1: Self, p2: Ptr<BasicPersistent<GCed, WeaknessPolicy2>>) -> bool {
        eq::<WeaknessPolicy1, WeaknessPolicy2>(p1, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<BasicPersistent<SuperClass, StrongPersistentPolicy>> as EqWithP1<SubClass, StrongPersistentPolicy>: eq(p1: Self, p2: Ptr<BasicPersistent<SubClass, StrongPersistentPolicy>>) -> bool = persistent::eq);

#[cfg(feature = "unittests")]
pub unsafe fn ne<WeaknessPolicy1: Copy, WeaknessPolicy2: Copy>(
    p1: Ptr<BasicPersistent<GCed, WeaknessPolicy1>>,
    p2: Ptr<BasicPersistent<GCed, WeaknessPolicy2>>,
) -> bool {
    !eq(p1, p2)
}

#[cfg(feature = "unittests")]
pub unsafe fn eq_g_ced<MemberWriteBarrierPolicy: Copy, MemberWeaknessTag: Copy, PersistentWeaknessPolicy: Copy>(
    m: Ptr<BasicMember<GCed, MemberWeaknessTag, MemberWriteBarrierPolicy>>,
    p: Ptr<BasicPersistent<GCed, PersistentWeaknessPolicy>>,
) -> bool {
    m.get() == p.get()
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/include/cppgc/persistent.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
