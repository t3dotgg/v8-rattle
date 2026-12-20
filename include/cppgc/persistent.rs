// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/persistent.h

use crate::include::cppgc::internal::member_storage::CompressedPointer;
use crate::include::cppgc::internal::persistent_node::{PersistentNode, PersistentRegion};
use crate::include::cppgc::internal::pointer_policies::{
    DisabledCheckingPolicy, KeepLocationPolicy, StrongPersistentPolicy, WeakPersistentPolicy,
};
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::sentinel_pointer::{SentinelPointer, kSentinelPointer};
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_inspector::V8Inspector_ManagedChannel;
use crate::include::v8_source_location::SourceLocation;
use crate::src::debug::interface_types::ConsoleDelegate;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::src::inspector::v8_console::{V8Console, V8Console_CommandLineAPIScope_Data};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableHolder;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentlyTraceable, GCedHolder, GCedWithCallback, Mixin, NotConcurrentlyTraceable,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed;
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCedWithInlinedArray, InConstructionWithYoungRef, SimpleGCed,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed;

/// PersistentBase always refers to the object as const object and defers to
/// BasicPersistent on casting to the right type as needed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PersistentBase {
    pub raw_: *const rt::c_void,
    pub node_: *mut PersistentNode,
}

impl PersistentBase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { raw_: std::ptr::null::<rt::c_void>(), node_: std::ptr::null_mut::<PersistentNode>() }
    }

    #[inline]
    pub unsafe fn new_void_ptr(raw: *const rt::c_void) -> Self {
        Self { raw_: raw, node_: std::ptr::null_mut::<PersistentNode>() }
    }

    #[inline]
    pub unsafe fn GetValue(this: *const Self) -> *const rt::c_void { (*(this as *mut Self)).raw_ }

    #[inline]
    pub unsafe fn SetValue(this: *mut Self, value: *const rt::c_void) { (*this).raw_ = value; }

    #[inline]
    pub unsafe fn GetNode(this: *const Self) -> *mut PersistentNode { (*(this as *mut Self)).node_ }

    #[inline]
    pub unsafe fn SetNode(this: *mut Self, node: *mut PersistentNode) { (*this).node_ = node; }

    /// Performs a shallow clear which assumes that internal persistent nodes are
    /// destroyed elsewhere.
    #[inline]
    pub unsafe fn ClearFromGC(this: *const Self) {
        (*(this as *mut Self)).raw_ = std::ptr::null::<rt::c_void>();
        (*(this as *mut Self)).node_ = std::ptr::null_mut::<PersistentNode>();
    }
}

/// The basic class from which all Persistent classes are generated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent<T, WeaknessPolicy> {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
    pub _of: std::marker::PhantomData<(T, WeaknessPolicy)>,
}

#[cfg(feature = "unittests")]
pub type BasicPersistent_3820 = BasicPersistent<CompactableHolder<10, 10>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent_7c3f = BasicPersistent<CompactableHolder<1, 1>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent_73b6 = BasicPersistent<CompactableHolder<3, 3>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent_GCed_131072_161b = BasicPersistent<GCed<131072>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent_GCed_1_StrongPersistentPolicy = BasicPersistent<
    crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>,
    StrongPersistentPolicy,
>;

#[cfg(feature = "unittests")]
pub type BasicPersistent_GCed_240_StrongPersistentPolicy =
    BasicPersistent<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent_GCed_256_StrongPersistentPolicy =
    BasicPersistent<crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent_GCed_8_StrongPersistentPolicy = BasicPersistent<GCed<8>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent_9da4 = BasicPersistent<GCedHolder<ConcurrentlyTraceable>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent_GCedHolder_GCed_7fe2 = BasicPersistent<
    GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>,
    StrongPersistentPolicy,
>;

#[cfg(feature = "unittests")]
pub type BasicPersistent_1e16 = BasicPersistent<GCedHolder<GCedWithCallback>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent_GCedHolder_Mixin_1b77 = BasicPersistent<GCedHolder<Mixin>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent_7b03 = BasicPersistent<GCedHolder<NotConcurrentlyTraceable>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent_f07d = BasicPersistent<GCedWithInlinedArray<SimpleGCed<131072>>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent_b189 = BasicPersistent<GCedWithInlinedArray<SimpleGCed<64>>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent_3387 = BasicPersistent<InConstructionWithYoungRef<1>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent_aa38 = BasicPersistent<InConstructionWithYoungRef<0>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent_Large_StrongPersistentPolicy = BasicPersistent<SimpleGCed<131072>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent_SimpleGCed_16_0d75 = BasicPersistent<SimpleGCed<16>, StrongPersistentPolicy>;

#[cfg(feature = "unittests")]
pub type BasicPersistent_Small_StrongPersistentPolicy = BasicPersistent<SimpleGCed<64>, StrongPersistentPolicy>;

impl rt::Destroy for BasicPersistent<MicrotaskQueue, WeakPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<MicrotaskQueue, WeakPersistentPolicy>) {
        BasicPersistent::<MicrotaskQueue, WeakPersistentPolicy>::internal_dtor_04591(this)
    }
}

impl<T: Copy, WeaknessPolicy: Copy> BasicPersistent<T, WeaknessPolicy> {
    /// Null-state/sentinel constructors.
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
            _of: std::marker::PhantomData,
        }
    }

    /// Move ctor. The heterogeneous move ctor is not supported since e.g.
    /// persistent can't reuse persistent node from weak persistent.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, other: *mut Self, loc: SourceLocation) {
        *(this as *mut PersistentBase) = (*other).base_PersistentBase;
        (*this).base_KeepLocationPolicy = (*other).base_KeepLocationPolicy;
        if !Self::IsValid(this) {
            return;
        }
        PersistentNode::UpdateOwner(PersistentBase::GetNode(this as *const PersistentBase), this as *mut rt::c_void);
        PersistentBase::SetValue(other as *mut PersistentBase, std::ptr::null::<rt::c_void>());
        PersistentBase::SetNode(other as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
    }

    #[inline]
    pub unsafe fn internal_to_bool_const_1d4f7(this: *const Self) -> bool {
        !Self::internal_Get_const_4bcfd(this).is_null()
    }

    /// Historically we allow implicit conversions to T*.
    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn to_GCed_ptr(this: *const Self) -> *mut T { Self::internal_Get_const_4bcfd(this) }

    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut T { Self::internal_Get_const_4bcfd(this) }

    /// CFI cast exemption to allow passing SentinelPointer through T* and support
    /// heterogeneous assignments between different Member and Persistent handles
    /// based on their actual types.
    #[inline]
    pub unsafe fn internal_Get_const_4bcfd(this: *const Self) -> *mut T {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut T
    }

    #[inline]
    pub unsafe fn internal_Get_const_7d537(this: *const Self) -> *const T {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *const T
    }

    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }

    /// Set Get() for details.
    #[inline]
    pub unsafe fn internal_GetFromGC_const_613c7(this: *const Self) -> *mut T {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut T
    }

    #[inline]
    pub unsafe fn internal_GetFromGC_const_366b7(this: *const Self) -> *const T {
        PersistentBase::GetValue(this as *const PersistentBase) as *const T
    }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy>
    BasicPersistent<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, WeaknessPolicy>
{
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void, loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_SentinelPointer(s: SentinelPointer, loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new_void_ptr(s.to_void_ptr_const_void()),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
            _of: std::marker::PhantomData,
        }
    }
}

impl BasicPersistent<MicrotaskQueue, WeakPersistentPolicy> {
    /// Raw value constructors.
    #[inline]
    pub unsafe fn internal_ctor_MicrotaskQueue_ptr_SourceLocation_261ec(
        this: *mut Self,
        raw: *mut MicrotaskQueue,
        loc: SourceLocation,
    ) {
        *(this as *mut PersistentBase) = PersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(this) {
            return;
        }
        PersistentBase::SetNode(
            this as *mut PersistentBase,
            PersistentRegion::AllocateNode(
                WeakPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_7b373),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_7b373(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_4556(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<V8Console_CommandLineAPIScope_Data, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_Data_ptr(this: *mut Self, raw: *mut V8Console_CommandLineAPIScope_Data, loc: SourceLocation) {
        *(this as *mut PersistentBase) = PersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(this) {
            return;
        }
        PersistentBase::SetNode(
            this as *mut PersistentBase,
            PersistentRegion::AllocateNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_5f1e7),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_5f1e7(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_dcd7(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<V8Inspector_ManagedChannel, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_ManagedChannel_ptr(this: *mut Self, raw: *mut V8Inspector_ManagedChannel, loc: SourceLocation) {
        *(this as *mut PersistentBase) = PersistentBase::new_void_ptr(raw as *const rt::c_void);
        (*this).base_KeepLocationPolicy = KeepLocationPolicy::new_SourceLocation(loc);
        if !Self::IsValid(this) {
            return;
        }
        PersistentBase::SetNode(
            this as *mut PersistentBase,
            PersistentRegion::AllocateNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_44dd3),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_44dd3(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_7ee9(root_visitor, ptr as *const Self);
    }
}

#[cfg(feature = "unittests")]
impl BasicPersistent<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, StrongPersistentPolicy> {
    /// Heterogeneous ctor.
    #[inline]
    pub unsafe fn internal_ctor_T_SourceLocation_96_4d76b<OtherWeaknessPolicy: Copy>(
        this: *mut Self,
        other: *const BasicPersistent<DerivedGCed, OtherWeaknessPolicy>,
        loc: SourceLocation,
    ) {
        BasicPersistent::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_fc7ac(this, BasicPersistent::<DerivedGCed, OtherWeaknessPolicy>::internal_Get_const_4bcfd(other) as *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, loc);
    }

    /// Constructor from member.
    #[inline]
    pub unsafe fn internal_ctor_T_SourceLocation_120_815f7<MemberBarrierPolicy: Copy, MemberWeaknessTag: Copy>(
        this: *mut Self,
        member: *const BasicMember<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            MemberBarrierPolicy,
            MemberWeaknessTag,
            DisabledCheckingPolicy,
            CompressedPointer,
        >,
        loc: SourceLocation,
    ) {
        BasicPersistent::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, StrongPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_fc7ac(this, BasicMember::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, MemberBarrierPolicy, MemberWeaknessTag, DisabledCheckingPolicy, CompressedPointer>::internal_Get_const_8bca7(member), loc);
    }

    #[inline]
    pub unsafe fn internal_op_assign_T_136_963dd<OtherWeaknessPolicy: Copy>(
        this: *mut Self,
        other: *const BasicPersistent<DerivedGCed, OtherWeaknessPolicy>,
    ) -> *mut Self {
        BasicPersistent::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, StrongPersistentPolicy>::internal_op_assign_GCed_ptr_c1b2a(this, BasicPersistent::<DerivedGCed, OtherWeaknessPolicy>::internal_Get_const_4bcfd(other) as *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed)
    }

    /// Assignment from member.
    #[inline]
    pub unsafe fn internal_op_assign_T_161_71927<MemberBarrierPolicy: Copy, MemberWeaknessTag: Copy>(
        this: *mut Self,
        member: *const BasicMember<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            MemberBarrierPolicy,
            MemberWeaknessTag,
            DisabledCheckingPolicy,
            CompressedPointer,
        >,
    ) -> *mut Self {
        BasicPersistent::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, StrongPersistentPolicy>::internal_op_assign_GCed_ptr_c1b2a(this, BasicMember::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, MemberBarrierPolicy, MemberWeaknessTag, DisabledCheckingPolicy, CompressedPointer>::internal_Get_const_8bca7(member))
    }
}

#[cfg(feature = "unittests")]
impl BasicPersistent<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_T_SourceLocation_96_b251d<OtherWeaknessPolicy: Copy>(
        this: *mut Self,
        other: *const BasicPersistent<DerivedGCed, OtherWeaknessPolicy>,
        loc: SourceLocation,
    ) {
        BasicPersistent::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, WeakPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_9a774(this, BasicPersistent::<DerivedGCed, OtherWeaknessPolicy>::internal_Get_const_4bcfd(other) as *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, loc);
    }

    #[inline]
    pub unsafe fn internal_ctor_T_SourceLocation_120_5f2f7<MemberBarrierPolicy: Copy, MemberWeaknessTag: Copy>(
        this: *mut Self,
        member: *const BasicMember<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            MemberBarrierPolicy,
            MemberWeaknessTag,
            DisabledCheckingPolicy,
            CompressedPointer,
        >,
        loc: SourceLocation,
    ) {
        BasicPersistent::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, WeakPersistentPolicy>::internal_ctor_GCed_ptr_SourceLocation_9a774(this, BasicMember::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, MemberBarrierPolicy, MemberWeaknessTag, DisabledCheckingPolicy, CompressedPointer>::internal_Get_const_8bca7(member), loc);
    }

    #[inline]
    pub unsafe fn internal_op_assign_T_136_2b865<OtherWeaknessPolicy: Copy>(
        this: *mut Self,
        other: *const BasicPersistent<DerivedGCed, OtherWeaknessPolicy>,
    ) -> *mut Self {
        BasicPersistent::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, WeakPersistentPolicy>::internal_op_assign_GCed_ptr_1ed9c(this, BasicPersistent::<DerivedGCed, OtherWeaknessPolicy>::internal_Get_const_4bcfd(other) as *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed)
    }

    #[inline]
    pub unsafe fn internal_op_assign_T_161_3b40f<MemberBarrierPolicy: Copy, MemberWeaknessTag: Copy>(
        this: *mut Self,
        member: *const BasicMember<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            MemberBarrierPolicy,
            MemberWeaknessTag,
            DisabledCheckingPolicy,
            CompressedPointer,
        >,
    ) -> *mut Self {
        BasicPersistent::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, WeakPersistentPolicy>::internal_op_assign_GCed_ptr_1ed9c(this, BasicMember::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, MemberBarrierPolicy, MemberWeaknessTag, DisabledCheckingPolicy, CompressedPointer>::internal_Get_const_8bca7(member))
    }
}

impl<T: Copy> BasicPersistent<T, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_dtor_5e6fd(this: *mut Self) { Self::internal_Clear_c443d(this); }

    /// Move assignment.
    #[inline]
    pub unsafe fn internal_op_assign_T_f4f09(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        Self::internal_Clear_c443d(this);
        *(this as *mut PersistentBase) = (*other).base_PersistentBase;
        (*this).base_KeepLocationPolicy = (*other).base_KeepLocationPolicy;
        if !Self::IsValid(this) {
            return this;
        }
        PersistentNode::UpdateOwner(PersistentBase::GetNode(this as *const PersistentBase), this as *mut rt::c_void);
        PersistentBase::SetValue(other as *mut PersistentBase, std::ptr::null::<rt::c_void>());
        PersistentBase::SetNode(other as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_mutrtcvoid_61527(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::internal_Clear_c443d(this);
        this
    }

    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut T { Self::internal_Get_const_4bcfd(this) }

    #[inline]
    pub unsafe fn internal_Clear_c443d(this: *mut Self) {
        // Simplified version of `Assign()` to allow calling without a complete type
        // `T`.
        if Self::IsValid(this) {
            PersistentRegion::FreeNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::SetNode(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::SetValue(this as *mut PersistentBase, std::ptr::null::<rt::c_void>());
    }

    #[inline]
    pub unsafe fn internal_Release_c007d(this: *mut Self) -> *mut T {
        let result = Self::internal_Get_const_4bcfd(this);
        Self::internal_Clear_c443d(this);
        result
    }
}

impl<T: Copy> BasicPersistent<T, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_dtor_04591(this: *mut Self) { Self::internal_Clear_d48cd(this); }

    #[inline]
    pub unsafe fn internal_op_assign_T_4863d(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        Self::internal_Clear_d48cd(this);
        *(this as *mut PersistentBase) = (*other).base_PersistentBase;
        (*this).base_KeepLocationPolicy = (*other).base_KeepLocationPolicy;
        if !Self::IsValid(this) {
            return this;
        }
        PersistentNode::UpdateOwner(PersistentBase::GetNode(this as *const PersistentBase), this as *mut rt::c_void);
        PersistentBase::SetValue(other as *mut PersistentBase, std::ptr::null::<rt::c_void>());
        PersistentBase::SetNode(other as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        this
    }

    #[inline]
    pub unsafe fn internal_Clear_d48cd(this: *mut Self) {
        // Simplified version of `Assign()` to allow calling without a complete type
        // `T`.
        if Self::IsValid(this) {
            PersistentRegion::FreeNode(
                WeakPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::SetNode(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::SetValue(this as *mut PersistentBase, std::ptr::null::<rt::c_void>());
    }

    #[inline]
    pub unsafe fn ClearFromGC(this: *const Self) {
        if Self::IsValid(this) {
            PersistentRegion::FreeNode(
                WeakPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::ClearFromGC(this as *const PersistentBase);
        }
    }
}

impl BasicPersistent<crate::include::v8_microtask_queue::MicrotaskQueue, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_op_assign_MicrotaskQueue_ptr_1bce2(
        this: *mut Self,
        other: *mut crate::include::v8_microtask_queue::MicrotaskQueue,
    ) -> *mut Self {
        Self::internal_Assign_MicrotaskQueue_ptr_d8073(this, other);
        this
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_457e3(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_313b(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn internal_Assign_MicrotaskQueue_ptr_d8073(
        this: *mut Self,
        ptr: *mut crate::include::v8_microtask_queue::MicrotaskQueue,
    ) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.internal_to_MicrotaskQueue_ptr_const_25_726cb::<crate::include::v8_microtask_queue::MicrotaskQueue>() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::SetValue(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::FreeNode(
                WeakPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::SetNode(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::SetValue(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::IsValid(this) {
            return;
        }
        PersistentBase::SetNode(
            this as *mut PersistentBase,
            PersistentRegion::AllocateNode(
                WeakPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_457e3),
            ),
        );
    }
}

impl BasicPersistent<ConsoleDelegate, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn op_assign_ConsoleDelegate_ptr(this: *mut Self, other: *mut ConsoleDelegate) -> *mut Self {
        Self::Assign_ConsoleDelegate_ptr(this, other);
        this
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_bc0cc(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace::<ConsoleDelegate>(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn Assign_ConsoleDelegate_ptr(this: *mut Self, ptr: *mut ConsoleDelegate) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.to_ConsoleDelegate_ptr_ConsoleDelegate() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::SetValue(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::FreeNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::SetNode(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::SetValue(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::IsValid(this) {
            return;
        }
        PersistentBase::SetNode(
            this as *mut PersistentBase,
            PersistentRegion::AllocateNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_bc0cc),
            ),
        );
    }
}

impl BasicPersistent<MicrotaskQueue, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_op_assign_MicrotaskQueue_ptr_97316(
        this: *mut Self,
        other: *mut MicrotaskQueue,
    ) -> *mut Self {
        Self::internal_Assign_MicrotaskQueue_ptr_a2922(this, other);
        this
    }

    #[inline]
    pub unsafe fn to_MicrotaskQueue_ptr(this: *const Self) -> *mut MicrotaskQueue {
        Self::internal_Get_const_4bcfd(this)
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_1635b(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_5f88(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn internal_Assign_MicrotaskQueue_ptr_a2922(this: *mut Self, ptr: *mut MicrotaskQueue) {
        if Self::IsValid(this) {
            if !ptr.is_null()
                && ptr != kSentinelPointer.internal_to_MicrotaskQueue_ptr_const_25_726cb::<MicrotaskQueue>()
            {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::SetValue(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::FreeNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::SetNode(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::SetValue(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::IsValid(this) {
            return;
        }
        PersistentBase::SetNode(
            this as *mut PersistentBase,
            PersistentRegion::AllocateNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_1635b),
            ),
        );
    }
}

impl BasicPersistent<V8Console, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn op_assign_V8Console_ptr(this: *mut Self, other: *mut V8Console) -> *mut Self {
        Self::Assign_V8Console_ptr(this, other);
        this
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_0e800(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_f2d3(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn Assign_V8Console_ptr(this: *mut Self, ptr: *mut V8Console) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.to_V8Console_ptr_V8Console() {
                // Simply assign the pointer reusing the existing node.
                PersistentBase::SetValue(this as *mut PersistentBase, ptr as *const rt::c_void);
                return;
            }
            PersistentRegion::FreeNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                PersistentBase::GetNode(this as *const PersistentBase),
            );
            PersistentBase::SetNode(this as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
        }
        PersistentBase::SetValue(this as *mut PersistentBase, ptr as *const rt::c_void);
        if !Self::IsValid(this) {
            return;
        }
        PersistentBase::SetNode(
            this as *mut PersistentBase,
            PersistentRegion::AllocateNode(
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_0e800),
            ),
        );
    }
}

#[cfg(feature = "unittests")]
impl<WeaknessPolicy: Copy> BasicPersistent<DerivedGCed, WeaknessPolicy> {
    #[inline]
    pub unsafe fn to_DerivedGCed_ptr(this: *const Self) -> *mut DerivedGCed { Self::internal_Get_const_4bcfd(this) }
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_op_eq_T_T_275_42e99<WeaknessPolicy1: Copy>(
    p1: *const BasicPersistent<DerivedGCed, WeaknessPolicy1>,
    p2: *const BasicPersistent<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, WeaknessPolicy1>,
) -> bool {
    BasicPersistent::<DerivedGCed, WeaknessPolicy1>::internal_Get_const_4bcfd(p1) as *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed == BasicPersistent::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, WeaknessPolicy1>::internal_Get_const_4bcfd(p2)
}

#[cfg(feature = "unittests")]
pub unsafe fn internal_op_eq_T_T_275_7cc17<WeaknessPolicy1: Copy, WeaknessPolicy2: Copy>(
    p1: *const BasicPersistent<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, WeaknessPolicy1>,
    p2: *const BasicPersistent<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, WeaknessPolicy2>,
) -> bool {
    BasicPersistent::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, WeaknessPolicy1>::internal_Get_const_4bcfd(p1) == BasicPersistent::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, WeaknessPolicy2>::internal_Get_const_4bcfd(p2)
}

#[cfg(feature = "unittests")]
pub unsafe fn op_ne<WeaknessPolicy1: Copy, WeaknessPolicy2: Copy>(
    p1: *const BasicPersistent<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, WeaknessPolicy1>,
    p2: *const BasicPersistent<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed, WeaknessPolicy2>,
) -> bool {
    !internal_op_eq_T_T_275_7cc17::<WeaknessPolicy1, WeaknessPolicy2>(p1, p2)
}

#[cfg(feature = "unittests")]
pub unsafe fn op_eq_325<MemberWeaknessTag: Copy, MemberWriteBarrierPolicy: Copy, PersistentWeaknessPolicy: Copy>(
    m: *const BasicMember<
        crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
        MemberWeaknessTag,
        MemberWriteBarrierPolicy,
        DisabledCheckingPolicy,
        CompressedPointer,
    >,
    p: *const BasicPersistent<
        crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
        PersistentWeaknessPolicy,
    >,
) -> bool {
    BasicMember::<
        crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
        MemberWeaknessTag,
        MemberWriteBarrierPolicy,
        DisabledCheckingPolicy,
        CompressedPointer,
    >::internal_Get_const_8bca7(m)
        == BasicPersistent::<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
            PersistentWeaknessPolicy,
        >::internal_Get_const_4bcfd(p)
}
