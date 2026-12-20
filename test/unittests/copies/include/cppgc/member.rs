// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/member.h

use crate::include::cppgc::internal::member_storage::{
    CompressedPointer, CompressedPointer_AtomicInitializerTag, RawPointer, op_eq, op_eq_CompressedPointer,
};
use crate::include::cppgc::internal::pointer_policies::DijkstraWriteBarrierPolicy;
use crate::include::cppgc::member::{MemberBase_CompressedPointer, MemberBase_RawPointer};
use crate::include::cppgc::sentinel_pointer::SentinelPointer;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::test_::unittests::copies::include::cppgc::persistent::{
    BasicPersistent_DerivedGCed_56c6, internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23,
    internal_BasicPersistent_GCed_StrongPersistentPolicy_57466,
    internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8,
};
use crate::test_::unittests::copies::lib::__atomic::atomic::{
    __atomic_base_CompressedPointer_0, __atomic_base_RawPointer_0,
};
use crate::test_::unittests::heap::cppgc::allocation_unittest::MovableSampledGCed;
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed;
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentlyTraceable, NotConcurrentlyTraceable, WeakTableBacking,
};
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::KeyWithCallback;
use crate::test_::unittests::heap::cppgc::heap_unittest::GCedWithFinalizer;
use crate::test_::unittests::heap::cppgc::marker_unittest::{GCedWithCallback, SimpleObject};
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCedWithCallbackAndChild;
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithDestructor, GCedWithInConstructionCallback, Mixin, MixinWithInConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::member_unittest::{
    CustomCheckingPolicy, CustomWriteBarrierPolicy, DerivedGCed, DerivedMixin, GCed, GCedWithMembers,
};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    Large, NestedInConstructionWithYoungRef_0, SimpleGCedBase, Small,
};
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::LinkedNode;
use crate::test_::unittests::heap::cppgc::visitor_unittest::{GCedMixin, GCedWithComposite};
use crate::test_::unittests::heap::cppgc::workloads_unittest::{PointsBack, SubData, SuperClass};
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    BaseWithoutName, EphemeronContainerBacking, EphemeronKey, EphemeronValue,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberBase_CompressedPointer_AtomicInitializerTag {
    pub _empty: u8,
}

impl MemberBase_RawPointer {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { raw_: RawPointer::new() } }

    #[inline(always)]
    pub unsafe fn new_void_ptr(value: *const rt::c_void) -> Self { Self { raw_: RawPointer::new_void_ptr(value) } }
}

impl MemberBase_CompressedPointer {
    #[inline(always)]
    pub unsafe fn ctor(
        this: *mut Self,
        value: *const rt::c_void,
        p2: MemberBase_CompressedPointer_AtomicInitializerTag,
    ) {
        CompressedPointer::ctor(&raw mut (*this).raw_, value, CompressedPointer_AtomicInitializerTag { _empty: 0 });
    }

    #[inline(always)]
    pub unsafe fn new_CompressedPointer(raw: CompressedPointer) -> Self { Self { raw_: raw } }
}

impl MemberBase_RawPointer {
    #[inline(always)]
    pub unsafe fn GetRawSlot(this: *const Self) -> *mut *const rt::c_void { this as *mut *const rt::c_void }

    #[inline(always)]
    pub unsafe fn GetRaw(this: *const Self) -> *const rt::c_void { (*(this as *mut Self)).raw_.Load() }

    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        RawPointer::LoadAtomic(&raw const (*(this as *mut Self)).raw_)
    }

    #[inline(always)]
    pub unsafe fn SetRawAtomic(this: *mut Self, value: *const rt::c_void) {
        RawPointer::StoreAtomic(&raw mut (*this).raw_, value);
    }
}

impl MemberBase_CompressedPointer {
    #[inline(always)]
    pub unsafe fn GetRawStorage(this: *const Self) -> CompressedPointer { (*(this as *mut Self)).raw_ }
}

impl MemberBase_RawPointer {
    #[inline(always)]
    pub unsafe fn GetRawStorage(this: *const Self) -> RawPointer { (*(this as *mut Self)).raw_ }
}

impl MemberBase_CompressedPointer {
    #[inline(always)]
    pub unsafe fn SetRawStorageAtomic(this: *mut Self, other: CompressedPointer) {
        __atomic_base_CompressedPointer_0::store(
            &raw mut (*this).raw_ as *mut __atomic_base_CompressedPointer_0,
            other,
            memory_order_relaxed,
        );
    }
}

impl MemberBase_RawPointer {
    #[inline(always)]
    pub unsafe fn SetRawStorageAtomic(this: *mut Self, other: RawPointer) {
        __atomic_base_RawPointer_0::store(
            &raw mut (*this).raw_ as *mut __atomic_base_RawPointer_0,
            other,
            memory_order_relaxed,
        );
    }
}

impl MemberBase_CompressedPointer {
    #[inline(always)]
    pub unsafe fn ClearFromGC(this: *const Self) { CompressedPointer::Clear(&raw mut (*(this as *mut Self)).raw_); }
}

// The basic class from which all Member classes are 'generated'.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_const_GCed_a6c6 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_const_GCed_a77d {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_const_GCed_e2ca {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_24a8 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_f489 {
    pub base: MemberBase_RawPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_CompactableGCed_9dbc {
    pub base: MemberBase_RawPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_cfe0 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_DerivedGCed_3618 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_DerivedGCed_fc00 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_DerivedGCed_b3a2 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_DerivedMixin_78f8 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberWithCustomBarrier {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberWithCustomChecking {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCed_78d7 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCed_990e {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCed_96c5 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCed_04ec {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCed_2600 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCed_ddf7 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCed_ccab {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCed_3332 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCed_89ac {
    pub base: MemberBase_RawPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCed_50b4 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCed_1d24 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCed_5bc5 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCed_f324 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCed_adc7 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCed_d180 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCed_673e {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCed_4afd {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCed_06c3 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCed_53e2 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCedMixin_b234 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCedWithCallback_146f {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCedWithCallback_1b63 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_9364 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_501a {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_22e9 {
    pub base: MemberBase_RawPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_df47 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_2195 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_4353 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_3dfe {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCedWithMembers_a876 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCedWithMembers_3a38 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_KeyWithCallback_cbc6 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_LinkedNode_fd3e {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_Mixin_5322 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_Mixin_67a9 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_Mixin_c8b2 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_Mixin_4b7b {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_Mixin_e394 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_Mixin_4200 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_b783 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_b5a8 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_5294 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_992f {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_PointsBack_77e0 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_Large_757b {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_Small_7548 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_SimpleGCedBase_9e4f {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_SimpleObject_8bcc {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_SimpleObject_aa68 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_SubData_7dce {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_SuperClass_223c {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_WeakTableBacking_69b1 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_BaseWithoutName_a71d {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_GCed_4522 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_CompactableGCed_056e {
    pub base: MemberBase_RawPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_6146 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_EphemeronKey_9bf4 {
    pub base: MemberBase_CompressedPointer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicMember_EphemeronValue_a9bb {
    pub base: MemberBase_CompressedPointer,
}

impl BasicMember_f489 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_RawPointer::new() } }
}

impl BasicMember_CompactableGCed_9dbc {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_RawPointer::new() } }
}

impl BasicMember_cfe0 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_DerivedMixin_78f8 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl MemberWithCustomChecking {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_GCed_96c5 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_GCed_04ec {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_GCed_ddf7 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_GCed_ccab {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_GCed_3332 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_GCed_f324 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_GCed_adc7 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_GCedWithCallback_146f {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_GCedWithCallback_1b63 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_501a {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_22e9 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_RawPointer::new() } }
}

impl BasicMember_df47 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_Mixin_67a9 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_Mixin_4b7b {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_992f {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_Large_757b {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_Small_7548 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_SimpleGCedBase_9e4f {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_SuperClass_223c {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_WeakTableBacking_69b1 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_BaseWithoutName_a71d {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_GCed_4522 {
    #[inline(always)]
    pub unsafe fn new() -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_const_GCed_a6c6 {
    #[inline(always)]
    pub unsafe fn new(p1: *mut rt::c_void) -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_const_GCed_a77d {
    #[inline(always)]
    pub unsafe fn new(p1: *mut rt::c_void) -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_const_GCed_e2ca {
    #[inline(always)]
    pub unsafe fn new(p1: *mut rt::c_void) -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_CompactableGCed_9dbc {
    #[inline(always)]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self { Self { base: MemberBase_RawPointer::new() } }
}

impl MemberWithCustomBarrier {
    #[inline(always)]
    pub unsafe fn new(p1: *mut rt::c_void) -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_GCed_ccab {
    #[inline(always)]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void) -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_9364 {
    #[inline(always)]
    pub unsafe fn new(p1: *mut rt::c_void) -> Self { Self { base: MemberBase_CompressedPointer::new() } }
}

impl BasicMember_CompactableGCed_056e {
    #[inline(always)]
    pub unsafe fn new(p1: *mut rt::c_void) -> Self { Self { base: MemberBase_RawPointer::new() } }
}

impl BasicMember_24a8 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *const GCedWithMembers) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_DerivedGCed_3618 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut DerivedGCed) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_DerivedGCed_fc00 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut DerivedGCed) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_DerivedGCed_b3a2 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut DerivedGCed) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_DerivedMixin_78f8 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut DerivedMixin) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl MemberWithCustomBarrier {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCed) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
        Self::InitializingWriteBarrier(this, raw);
    }
}

impl BasicMember_GCed_78d7 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCed) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_GCed_96c5 {
    #[inline(always)]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed,
    ) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_GCed_2600 {
    #[inline(always)]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
    ) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_GCed_ddf7 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_GCed_ccab {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_GCed_3332 {
    #[inline(always)]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
    ) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_GCed_89ac {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCed) {
        *(this as *mut MemberBase_RawPointer) = MemberBase_RawPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCed) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_GCed_1d24 {
    #[inline(always)]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
    ) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_GCed_5bc5 {
    #[inline(always)]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed,
    ) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_GCed_d180 {
    #[inline(always)]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
    ) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_GCed_673e {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCed) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_GCed_06c3 {
    #[inline(always)]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed,
    ) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_GCed_53e2 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut crate::test_::unittests::heap::cppgc::visitor_unittest::GCed) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_GCedMixin_b234 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedMixin) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_GCedWithCallback_146f {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedWithCallback) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_2195 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedWithFinalizer) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_4353 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedWithInConstructionCallback) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_3dfe {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedWithInConstructionCallback) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_GCedWithMembers_a876 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedWithMembers) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_GCedWithMembers_3a38 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedWithMembers) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_KeyWithCallback_cbc6 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut KeyWithCallback) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_LinkedNode_fd3e {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut LinkedNode) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_Mixin_5322 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Mixin) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_Mixin_c8b2 {
    #[inline(always)]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::Mixin,
    ) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_Mixin_e394 {
    #[inline(always)]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::Mixin,
    ) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_Mixin_4200 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Mixin) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_b783 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut MixinWithInConstructionCallback) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_b5a8 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut MixinWithInConstructionCallback) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_5294 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut NestedInConstructionWithYoungRef_0) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_PointsBack_77e0 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut PointsBack) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_Large_757b {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Large) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_Small_7548 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Small) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_SimpleObject_8bcc {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut SimpleObject) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_SimpleObject_aa68 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut SimpleObject) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_SubData_7dce {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut SubData) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_WeakTableBacking_69b1 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut WeakTableBacking) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_BaseWithoutName_a71d {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut BaseWithoutName) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_6146 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut EphemeronContainerBacking) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_EphemeronKey_9bf4 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut EphemeronKey) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_EphemeronValue_a9bb {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: *mut EphemeronValue) {
        *(this as *mut MemberBase_CompressedPointer) =
            MemberBase_CompressedPointer::new_void_ptr(raw as *const rt::c_void);
    }
}

impl BasicMember_BaseWithoutName_a71d {
    #[inline(always)]
    pub unsafe fn ctor_BaseWithoutName_ref(this: *mut Self, raw: *mut BaseWithoutName) { Self::ctor(this, raw); }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn ctor_mutrtcvoid(
        this: *mut Self,
        p1: *mut rt::c_void,
        atomic: MemberBase_CompressedPointer_AtomicInitializerTag,
    ) {
        MemberBase_CompressedPointer::ctor(
            this as *mut MemberBase_CompressedPointer,
            std::ptr::null::<rt::c_void>(),
            atomic,
        );
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn ctor_mutrtcvoid(
        this: *mut Self,
        p1: *mut rt::c_void,
        atomic: MemberBase_CompressedPointer_AtomicInitializerTag,
    ) {
        MemberBase_CompressedPointer::ctor(
            this as *mut MemberBase_CompressedPointer,
            std::ptr::null::<rt::c_void>(),
            atomic,
        );
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn ctor_mutrtcvoid(
        this: *mut Self,
        p1: *mut rt::c_void,
        atomic: MemberBase_CompressedPointer_AtomicInitializerTag,
    ) {
        MemberBase_CompressedPointer::ctor(
            this as *mut MemberBase_CompressedPointer,
            std::ptr::null::<rt::c_void>(),
            atomic,
        );
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn ctor_SentinelPointer(
        this: *mut Self,
        s: SentinelPointer,
        atomic: MemberBase_CompressedPointer_AtomicInitializerTag,
    ) {
        MemberBase_CompressedPointer::ctor(
            this as *mut MemberBase_CompressedPointer,
            s.to_void_ptr_const_void(),
            atomic,
        );
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn ctor_SentinelPointer(
        this: *mut Self,
        s: SentinelPointer,
        atomic: MemberBase_CompressedPointer_AtomicInitializerTag,
    ) {
        MemberBase_CompressedPointer::ctor(
            this as *mut MemberBase_CompressedPointer,
            s.to_void_ptr_const_void(),
            atomic,
        );
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn ctor_SentinelPointer(
        this: *mut Self,
        s: SentinelPointer,
        atomic: MemberBase_CompressedPointer_AtomicInitializerTag,
    ) {
        MemberBase_CompressedPointer::ctor(
            this as *mut MemberBase_CompressedPointer,
            s.to_void_ptr_const_void(),
            atomic,
        );
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn ctor_AtomicInitializerTag(
        this: *mut Self,
        raw: *mut GCed,
        atomic: MemberBase_CompressedPointer_AtomicInitializerTag,
    ) {
        MemberBase_CompressedPointer::ctor(this as *mut MemberBase_CompressedPointer, raw as *const rt::c_void, atomic);
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn ctor_AtomicInitializerTag(
        this: *mut Self,
        raw: *mut GCed,
        atomic: MemberBase_CompressedPointer_AtomicInitializerTag,
    ) {
        MemberBase_CompressedPointer::ctor(this as *mut MemberBase_CompressedPointer, raw as *const rt::c_void, atomic);
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn ctor_AtomicInitializerTag(
        this: *mut Self,
        raw: *mut GCed,
        atomic: MemberBase_CompressedPointer_AtomicInitializerTag,
    ) {
        MemberBase_CompressedPointer::ctor(this as *mut MemberBase_CompressedPointer, raw as *const rt::c_void, atomic);
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn ctor_GCed_ref(
        this: *mut Self,
        raw: *mut GCed,
        atomic: MemberBase_CompressedPointer_AtomicInitializerTag,
    ) {
        Self::ctor_AtomicInitializerTag(this, raw, atomic);
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn ctor_GCed_ref(
        this: *mut Self,
        raw: *mut GCed,
        atomic: MemberBase_CompressedPointer_AtomicInitializerTag,
    ) {
        Self::ctor_AtomicInitializerTag(this, raw, atomic);
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn ctor_GCed_ref(
        this: *mut Self,
        raw: *mut GCed,
        atomic: MemberBase_CompressedPointer_AtomicInitializerTag,
    ) {
        Self::ctor_AtomicInitializerTag(this, raw, atomic);
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn internal_ctor_BasicMember_GCed_990e_ref_27c49(this: *mut Self, other: *const Self) {
        Self::ctor_CompressedPointer(this, Self::GetRawStorage(other));
    }
}

impl BasicMember_GCed_2600 {
    #[inline(always)]
    pub unsafe fn ctor_BasicMember_GCed_2600_ref(this: *mut Self, other: *const Self) {
        Self::ctor_CompressedPointer(this, Self::GetRawStorage(other));
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn internal_ctor_BasicMember_GCed_50b4_ref_87ff8(this: *mut Self, other: *const Self) {
        Self::ctor_CompressedPointer(this, Self::GetRawStorage(other));
    }
}

impl BasicMember_GCed_1d24 {
    #[inline(always)]
    pub unsafe fn ctor_BasicMember_GCed_1d24_ref(this: *mut Self, other: *const Self) {
        Self::ctor_CompressedPointer(this, Self::GetRawStorage(other));
    }
}

impl BasicMember_GCed_d180 {
    #[inline(always)]
    pub unsafe fn ctor_BasicMember_GCed_d180_ref(this: *mut Self, other: *const Self) {
        Self::ctor_CompressedPointer(this, Self::GetRawStorage(other));
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn internal_ctor_BasicMember_GCed_4afd_ref_1c81e(this: *mut Self, other: *const Self) {
        Self::ctor_CompressedPointer(this, Self::GetRawStorage(other));
    }
}

impl BasicMember_df47 {
    #[inline(always)]
    pub unsafe fn ctor_BasicMember_df47_ref(this: *mut Self, other: *const Self) {
        Self::ctor(this, Self::GetRawStorage(other));
    }
}

impl BasicMember_GCed_990e {
    // Heterogeneous copy constructors. When the source pointer have a different
    // type, perform a compress-decompress round, because the source pointer may
    // need to be adjusted.
    #[inline(always)]
    pub unsafe fn ctor_GCed_1b41(this: *mut Self, other: *const BasicMember_GCed_4afd) {
        Self::ctor_CompressedPointer(this, BasicMember_GCed_4afd::GetRawStorage(other));
    }

    #[inline(always)]
    pub unsafe fn ctor_GCed_410b(this: *mut Self, other: *const BasicMember_GCed_50b4) {
        Self::ctor_CompressedPointer(this, BasicMember_GCed_50b4::GetRawStorage(other));
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn ctor_GCed_d7ea(this: *mut Self, other: *const BasicMember_GCed_990e) {
        Self::ctor_CompressedPointer(this, BasicMember_GCed_990e::GetRawStorage(other));
    }

    #[inline(always)]
    pub unsafe fn ctor_GCed_1a63(this: *mut Self, other: *const BasicMember_GCed_4afd) {
        Self::ctor_CompressedPointer(this, BasicMember_GCed_4afd::GetRawStorage(other));
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn ctor_GCed_13e8(this: *mut Self, other: *const BasicMember_GCed_990e) {
        Self::ctor_CompressedPointer(this, BasicMember_GCed_990e::GetRawStorage(other));
    }

    #[inline(always)]
    pub unsafe fn ctor_GCed_7918(this: *mut Self, other: *const BasicMember_GCed_50b4) {
        Self::ctor_CompressedPointer(this, BasicMember_GCed_50b4::GetRawStorage(other));
    }
}

impl BasicMember_DerivedMixin_78f8 {
    #[inline(always)]
    pub unsafe fn ctor_DerivedGCed_4b62(this: *mut Self, other: *const BasicMember_DerivedGCed_3618) {
        let p_ = BasicMember_DerivedGCed_3618::Get(other);
        Self::ctor(
            this,
            if p_.is_null() { std::ptr::null_mut::<DerivedMixin>() } else { &raw mut (*p_).base_DerivedMixin },
        );
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn ctor_DerivedGCed_63ca(this: *mut Self, other: *const BasicMember_DerivedGCed_3618) {
        Self::ctor(this, BasicMember_DerivedGCed_3618::Get(other) as *mut GCed);
    }

    #[inline(always)]
    pub unsafe fn ctor_DerivedGCed_bea3(this: *mut Self, other: *const BasicMember_DerivedGCed_b3a2) {
        Self::ctor(this, BasicMember_DerivedGCed_b3a2::Get(other) as *mut GCed);
    }

    #[inline(always)]
    pub unsafe fn ctor_DerivedGCed_e113(this: *mut Self, other: *const BasicMember_DerivedGCed_fc00) {
        Self::ctor(this, BasicMember_DerivedGCed_fc00::Get(other) as *mut GCed);
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn ctor_DerivedGCed_ebbe(this: *mut Self, other: *const BasicMember_DerivedGCed_3618) {
        Self::ctor(this, BasicMember_DerivedGCed_3618::Get(other) as *mut GCed);
    }

    #[inline(always)]
    pub unsafe fn ctor_DerivedGCed_d09c(this: *mut Self, other: *const BasicMember_DerivedGCed_b3a2) {
        Self::ctor(this, BasicMember_DerivedGCed_b3a2::Get(other) as *mut GCed);
    }

    #[inline(always)]
    pub unsafe fn ctor_DerivedGCed_1d48(this: *mut Self, other: *const BasicMember_DerivedGCed_fc00) {
        Self::ctor(this, BasicMember_DerivedGCed_fc00::Get(other) as *mut GCed);
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn ctor_DerivedGCed_5ac0(this: *mut Self, other: *const BasicMember_DerivedGCed_3618) {
        Self::ctor(this, BasicMember_DerivedGCed_3618::Get(other) as *mut GCed);
    }

    #[inline(always)]
    pub unsafe fn ctor_DerivedGCed_ecef(this: *mut Self, other: *const BasicMember_DerivedGCed_b3a2) {
        Self::ctor(this, BasicMember_DerivedGCed_b3a2::Get(other) as *mut GCed);
    }

    #[inline(always)]
    pub unsafe fn ctor_DerivedGCed_3664(this: *mut Self, other: *const BasicMember_DerivedGCed_fc00) {
        Self::ctor(this, BasicMember_DerivedGCed_fc00::Get(other) as *mut GCed);
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn internal_ctor_BasicMember_GCed_990e_ref_c9c2c(this: *mut Self, other: *mut Self) {
        Self::ctor_CompressedPointer(this, Self::GetRawStorage(other));
        Self::Clear(other);
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn internal_ctor_BasicMember_GCed_50b4_ref_cb6a9(this: *mut Self, other: *mut Self) {
        Self::ctor_CompressedPointer(this, Self::GetRawStorage(other));
        Self::Clear(other);
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn internal_ctor_BasicMember_GCed_4afd_ref_54f95(this: *mut Self, other: *mut Self) {
        Self::ctor_CompressedPointer(this, Self::GetRawStorage(other));
        Self::Clear(other);
    }
}

impl BasicMember_GCed_990e {
    // Heterogeneous move constructors. When the source pointer have a different
    // type, perform a compress-decompress round, because the source pointer may
    // need to be adjusted.
    #[inline(always)]
    pub unsafe fn ctor_GCed_400a(this: *mut Self, other: *mut BasicMember_GCed_4afd) {
        Self::ctor_CompressedPointer(this, BasicMember_GCed_4afd::GetRawStorage(other));
        BasicMember_GCed_4afd::Clear(other);
    }

    #[inline(always)]
    pub unsafe fn ctor_GCed_9dc0(this: *mut Self, other: *mut BasicMember_GCed_50b4) {
        Self::ctor_CompressedPointer(this, BasicMember_GCed_50b4::GetRawStorage(other));
        BasicMember_GCed_50b4::Clear(other);
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn ctor_GCed_b97d(this: *mut Self, other: *mut BasicMember_GCed_990e) {
        Self::ctor_CompressedPointer(this, BasicMember_GCed_990e::GetRawStorage(other));
        BasicMember_GCed_990e::Clear(other);
    }

    #[inline(always)]
    pub unsafe fn ctor_GCed_d37d(this: *mut Self, other: *mut BasicMember_GCed_4afd) {
        Self::ctor_CompressedPointer(this, BasicMember_GCed_4afd::GetRawStorage(other));
        BasicMember_GCed_4afd::Clear(other);
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn ctor_GCed_7b81(this: *mut Self, other: *mut BasicMember_GCed_990e) {
        Self::ctor_CompressedPointer(this, BasicMember_GCed_990e::GetRawStorage(other));
        BasicMember_GCed_990e::Clear(other);
    }

    #[inline(always)]
    pub unsafe fn ctor_GCed_d458(this: *mut Self, other: *mut BasicMember_GCed_50b4) {
        Self::ctor_CompressedPointer(this, BasicMember_GCed_50b4::GetRawStorage(other));
        BasicMember_GCed_50b4::Clear(other);
    }
}

impl BasicMember_DerivedMixin_78f8 {
    #[inline(always)]
    pub unsafe fn ctor_DerivedGCed_64d6(this: *mut Self, other: *mut BasicMember_DerivedGCed_3618) {
        let p_ = BasicMember_DerivedGCed_3618::Get(other);
        Self::ctor(
            this,
            if p_.is_null() { std::ptr::null_mut::<DerivedMixin>() } else { &raw mut (*p_).base_DerivedMixin },
        );
        BasicMember_DerivedGCed_3618::Clear(other);
    }
}

impl BasicMember_GCed_990e {
    // Construction from Persistent.
    #[inline(always)]
    pub unsafe fn ctor_DerivedGCed_c06b(this: *mut Self, p: *const BasicPersistent_DerivedGCed_56c6) {
        Self::ctor(this, BasicPersistent_DerivedGCed_56c6::Get(p) as *mut GCed);
    }

    #[inline(always)]
    pub unsafe fn ctor_DerivedGCed_a798(
        this: *mut Self,
        p: *const internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23,
    ) {
        Self::ctor(this, internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::Get(p) as *mut GCed);
    }

    #[inline(always)]
    pub unsafe fn ctor_GCed_3172(
        this: *mut Self,
        p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_57466,
    ) {
        Self::ctor(this, internal_BasicPersistent_GCed_StrongPersistentPolicy_57466::Get(p));
    }

    #[inline(always)]
    pub unsafe fn ctor_GCed_9c87(this: *mut Self, p: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8) {
        Self::ctor(this, internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::Get(p));
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn ctor_DerivedGCed_1875(this: *mut Self, p: *const BasicPersistent_DerivedGCed_56c6) {
        Self::ctor(this, BasicPersistent_DerivedGCed_56c6::Get(p) as *mut GCed);
    }

    #[inline(always)]
    pub unsafe fn ctor_DerivedGCed_c0de(
        this: *mut Self,
        p: *const internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23,
    ) {
        Self::ctor(this, internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::Get(p) as *mut GCed);
    }

    #[inline(always)]
    pub unsafe fn ctor_GCed_8e59(
        this: *mut Self,
        p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_57466,
    ) {
        Self::ctor(this, internal_BasicPersistent_GCed_StrongPersistentPolicy_57466::Get(p));
    }

    #[inline(always)]
    pub unsafe fn ctor_GCed_2721(this: *mut Self, p: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8) {
        Self::ctor(this, internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::Get(p));
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn ctor_DerivedGCed_2991(this: *mut Self, p: *const BasicPersistent_DerivedGCed_56c6) {
        Self::ctor(this, BasicPersistent_DerivedGCed_56c6::Get(p) as *mut GCed);
    }

    #[inline(always)]
    pub unsafe fn ctor_DerivedGCed_51b3(
        this: *mut Self,
        p: *const internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23,
    ) {
        Self::ctor(this, internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::Get(p) as *mut GCed);
    }

    #[inline(always)]
    pub unsafe fn ctor_GCed_ffe6(
        this: *mut Self,
        p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_57466,
    ) {
        Self::ctor(this, internal_BasicPersistent_GCed_StrongPersistentPolicy_57466::Get(p));
    }

    #[inline(always)]
    pub unsafe fn ctor_GCed_6424(this: *mut Self, p: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8) {
        Self::ctor(this, internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::Get(p));
    }
}

impl BasicMember_CompactableGCed_9dbc {
    #[inline(always)]
    pub unsafe fn op_assign_BasicMember_CompactableGCed_9dbc_ref(this: *mut Self, other: *const Self) -> *mut Self {
        Self::op_assign(this, Self::GetRawStorage(other))
    }
}

impl MemberWithCustomBarrier {
    #[inline(always)]
    pub unsafe fn op_assign_MemberWithCustomBarrier_ref(this: *mut Self, other: *const Self) -> *mut Self {
        Self::op_assign_CompressedPointer(this, Self::GetRawStorage(other))
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn internal_op_assign_BasicMember_GCed_990e_ref_31e7a(this: *mut Self, other: *const Self) -> *mut Self {
        Self::op_assign_CompressedPointer(this, Self::GetRawStorage(other))
    }
}

impl BasicMember_GCed_ccab {
    #[inline(always)]
    pub unsafe fn op_assign_BasicMember_GCed_ccab_ref(this: *mut Self, other: *const Self) -> *mut Self {
        Self::op_assign_CompressedPointer(this, Self::GetRawStorage(other))
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn internal_op_assign_BasicMember_GCed_50b4_ref_9fcd9(this: *mut Self, other: *const Self) -> *mut Self {
        Self::op_assign_CompressedPointer(this, Self::GetRawStorage(other))
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn internal_op_assign_BasicMember_GCed_4afd_ref_2a42c(this: *mut Self, other: *const Self) -> *mut Self {
        Self::op_assign_CompressedPointer(this, Self::GetRawStorage(other))
    }
}

impl BasicMember_LinkedNode_fd3e {
    #[inline(always)]
    pub unsafe fn op_assign_BasicMember_LinkedNode_fd3e_ref(this: *mut Self, other: *const Self) -> *mut Self {
        Self::op_assign(this, Self::GetRawStorage(other))
    }
}

impl BasicMember_WeakTableBacking_69b1 {
    #[inline(always)]
    pub unsafe fn op_assign_BasicMember_WeakTableBacking_69b1_ref(this: *mut Self, other: *const Self) -> *mut Self {
        Self::op_assign(this, Self::GetRawStorage(other))
    }
}

impl BasicMember_DerivedMixin_78f8 {
    // Heterogeneous copy assignment. When the source pointer have a different
    // type, perform a compress-decompress round, because the source pointer may
    // need to be adjusted.
    #[inline(always)]
    pub unsafe fn op_assign_DerivedGCed_01d9(this: *mut Self, other: *const BasicMember_DerivedGCed_3618) -> *mut Self {
        let p_ = BasicMember_DerivedGCed_3618::Get(other);
        Self::op_assign(
            this,
            if p_.is_null() { std::ptr::null_mut::<DerivedMixin>() } else { &raw mut (*p_).base_DerivedMixin },
        )
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn op_assign_DerivedGCed_6de8(this: *mut Self, other: *const BasicMember_DerivedGCed_3618) -> *mut Self {
        Self::op_assign(this, BasicMember_DerivedGCed_3618::Get(other) as *mut GCed)
    }

    #[inline(always)]
    pub unsafe fn op_assign_DerivedGCed_4a7f(this: *mut Self, other: *const BasicMember_DerivedGCed_fc00) -> *mut Self {
        Self::op_assign(this, BasicMember_DerivedGCed_fc00::Get(other) as *mut GCed)
    }

    #[inline(always)]
    pub unsafe fn op_assign_DerivedGCed_7724(this: *mut Self, other: *const BasicMember_DerivedGCed_b3a2) -> *mut Self {
        Self::op_assign(this, BasicMember_DerivedGCed_b3a2::Get(other) as *mut GCed)
    }

    #[inline(always)]
    pub unsafe fn op_assign_GCed_9690(this: *mut Self, other: *const BasicMember_GCed_50b4) -> *mut Self {
        Self::op_assign_CompressedPointer(this, BasicMember_GCed_50b4::GetRawStorage(other))
    }

    #[inline(always)]
    pub unsafe fn op_assign_GCed_21e0(this: *mut Self, other: *const BasicMember_GCed_4afd) -> *mut Self {
        Self::op_assign_CompressedPointer(this, BasicMember_GCed_4afd::GetRawStorage(other))
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn op_assign_DerivedGCed_639f(this: *mut Self, other: *const BasicMember_DerivedGCed_3618) -> *mut Self {
        Self::op_assign(this, BasicMember_DerivedGCed_3618::Get(other) as *mut GCed)
    }

    #[inline(always)]
    pub unsafe fn op_assign_DerivedGCed_e5f8(this: *mut Self, other: *const BasicMember_DerivedGCed_fc00) -> *mut Self {
        Self::op_assign(this, BasicMember_DerivedGCed_fc00::Get(other) as *mut GCed)
    }

    #[inline(always)]
    pub unsafe fn op_assign_DerivedGCed_5ac7(this: *mut Self, other: *const BasicMember_DerivedGCed_b3a2) -> *mut Self {
        Self::op_assign(this, BasicMember_DerivedGCed_b3a2::Get(other) as *mut GCed)
    }

    #[inline(always)]
    pub unsafe fn op_assign_GCed_ba90(this: *mut Self, other: *const BasicMember_GCed_990e) -> *mut Self {
        Self::op_assign_CompressedPointer(this, BasicMember_GCed_990e::GetRawStorage(other))
    }

    #[inline(always)]
    pub unsafe fn op_assign_GCed_b4c0(this: *mut Self, other: *const BasicMember_GCed_4afd) -> *mut Self {
        Self::op_assign_CompressedPointer(this, BasicMember_GCed_4afd::GetRawStorage(other))
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn op_assign_DerivedGCed_a9fa(this: *mut Self, other: *const BasicMember_DerivedGCed_3618) -> *mut Self {
        Self::op_assign(this, BasicMember_DerivedGCed_3618::Get(other) as *mut GCed)
    }

    #[inline(always)]
    pub unsafe fn op_assign_DerivedGCed_ab24(this: *mut Self, other: *const BasicMember_DerivedGCed_fc00) -> *mut Self {
        Self::op_assign(this, BasicMember_DerivedGCed_fc00::Get(other) as *mut GCed)
    }

    #[inline(always)]
    pub unsafe fn op_assign_DerivedGCed_9da9(this: *mut Self, other: *const BasicMember_DerivedGCed_b3a2) -> *mut Self {
        Self::op_assign(this, BasicMember_DerivedGCed_b3a2::Get(other) as *mut GCed)
    }

    #[inline(always)]
    pub unsafe fn op_assign_GCed_4d00(this: *mut Self, other: *const BasicMember_GCed_990e) -> *mut Self {
        Self::op_assign_CompressedPointer(this, BasicMember_GCed_990e::GetRawStorage(other))
    }

    #[inline(always)]
    pub unsafe fn op_assign_GCed_7651(this: *mut Self, other: *const BasicMember_GCed_50b4) -> *mut Self {
        Self::op_assign_CompressedPointer(this, BasicMember_GCed_50b4::GetRawStorage(other))
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn internal_op_assign_BasicMember_GCed_990e_ref_657a7(this: *mut Self, other: *mut Self) -> *mut Self {
        Self::op_assign_CompressedPointer(this, Self::GetRawStorage(other));
        Self::Clear(other);
        this
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn internal_op_assign_BasicMember_GCed_50b4_ref_bd141(this: *mut Self, other: *mut Self) -> *mut Self {
        Self::op_assign_CompressedPointer(this, Self::GetRawStorage(other));
        Self::Clear(other);
        this
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn internal_op_assign_BasicMember_GCed_4afd_ref_4e7f2(this: *mut Self, other: *mut Self) -> *mut Self {
        Self::op_assign_CompressedPointer(this, Self::GetRawStorage(other));
        Self::Clear(other);
        this
    }
}

impl BasicMember_BaseWithoutName_a71d {
    #[inline(always)]
    pub unsafe fn op_assign_BasicMember_BaseWithoutName_a71d_ref(this: *mut Self, other: *mut Self) -> *mut Self {
        Self::op_assign(this, Self::GetRawStorage(other));
        Self::Clear(other);
        this
    }
}

impl BasicMember_DerivedMixin_78f8 {
    // Heterogeneous move assignment. When the source pointer have a different
    // type, perform a compress-decompress round, because the source pointer may
    // need to be adjusted.
    #[inline(always)]
    pub unsafe fn op_assign_DerivedGCed_9734(this: *mut Self, other: *mut BasicMember_DerivedGCed_3618) -> *mut Self {
        let p_ = BasicMember_DerivedGCed_3618::Get(other);
        Self::op_assign(
            this,
            if p_.is_null() { std::ptr::null_mut::<DerivedMixin>() } else { &raw mut (*p_).base_DerivedMixin },
        );
        BasicMember_DerivedGCed_3618::Clear(other);
        this
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn op_assign_GCed_e86b(this: *mut Self, other: *mut BasicMember_GCed_50b4) -> *mut Self {
        Self::op_assign_CompressedPointer(this, BasicMember_GCed_50b4::GetRawStorage(other));
        BasicMember_GCed_50b4::Clear(other);
        this
    }

    #[inline(always)]
    pub unsafe fn op_assign_GCed_a18b(this: *mut Self, other: *mut BasicMember_GCed_4afd) -> *mut Self {
        Self::op_assign_CompressedPointer(this, BasicMember_GCed_4afd::GetRawStorage(other));
        BasicMember_GCed_4afd::Clear(other);
        this
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn op_assign_GCed_1960(this: *mut Self, other: *mut BasicMember_GCed_990e) -> *mut Self {
        Self::op_assign_CompressedPointer(this, BasicMember_GCed_990e::GetRawStorage(other));
        BasicMember_GCed_990e::Clear(other);
        this
    }

    #[inline(always)]
    pub unsafe fn op_assign_GCed_773b(this: *mut Self, other: *mut BasicMember_GCed_4afd) -> *mut Self {
        Self::op_assign_CompressedPointer(this, BasicMember_GCed_4afd::GetRawStorage(other));
        BasicMember_GCed_4afd::Clear(other);
        this
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn op_assign_GCed_4a32(this: *mut Self, other: *mut BasicMember_GCed_990e) -> *mut Self {
        Self::op_assign_CompressedPointer(this, BasicMember_GCed_990e::GetRawStorage(other));
        BasicMember_GCed_990e::Clear(other);
        this
    }

    #[inline(always)]
    pub unsafe fn op_assign_GCed_de07(this: *mut Self, other: *mut BasicMember_GCed_50b4) -> *mut Self {
        Self::op_assign_CompressedPointer(this, BasicMember_GCed_50b4::GetRawStorage(other));
        BasicMember_GCed_50b4::Clear(other);
        this
    }
}

impl BasicMember_GCed_990e {
    // Assignment from Persistent.
    #[inline(always)]
    pub unsafe fn op_assign_DerivedGCed_fbd0(
        this: *mut Self,
        other: *const BasicPersistent_DerivedGCed_56c6,
    ) -> *mut Self {
        Self::op_assign(this, BasicPersistent_DerivedGCed_56c6::Get(other) as *mut GCed)
    }

    #[inline(always)]
    pub unsafe fn op_assign_DerivedGCed_3a97(
        this: *mut Self,
        other: *const internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23,
    ) -> *mut Self {
        Self::op_assign(this, internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::Get(other) as *mut GCed)
    }

    #[inline(always)]
    pub unsafe fn op_assign_GCed_36bd(
        this: *mut Self,
        other: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_57466,
    ) -> *mut Self {
        Self::op_assign(this, internal_BasicPersistent_GCed_StrongPersistentPolicy_57466::Get(other))
    }

    #[inline(always)]
    pub unsafe fn op_assign_GCed_8b87(
        this: *mut Self,
        other: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8,
    ) -> *mut Self {
        Self::op_assign(this, internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::Get(other))
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn op_assign_DerivedGCed_7aed(
        this: *mut Self,
        other: *const BasicPersistent_DerivedGCed_56c6,
    ) -> *mut Self {
        Self::op_assign(this, BasicPersistent_DerivedGCed_56c6::Get(other) as *mut GCed)
    }

    #[inline(always)]
    pub unsafe fn op_assign_DerivedGCed_49d3(
        this: *mut Self,
        other: *const internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23,
    ) -> *mut Self {
        Self::op_assign(this, internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::Get(other) as *mut GCed)
    }

    #[inline(always)]
    pub unsafe fn op_assign_GCed_8d59(
        this: *mut Self,
        other: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_57466,
    ) -> *mut Self {
        Self::op_assign(this, internal_BasicPersistent_GCed_StrongPersistentPolicy_57466::Get(other))
    }

    #[inline(always)]
    pub unsafe fn op_assign_GCed_ae9c(
        this: *mut Self,
        other: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8,
    ) -> *mut Self {
        Self::op_assign(this, internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::Get(other))
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn op_assign_DerivedGCed_47c7(
        this: *mut Self,
        other: *const BasicPersistent_DerivedGCed_56c6,
    ) -> *mut Self {
        Self::op_assign(this, BasicPersistent_DerivedGCed_56c6::Get(other) as *mut GCed)
    }

    #[inline(always)]
    pub unsafe fn op_assign_DerivedGCed_92ba(
        this: *mut Self,
        other: *const internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23,
    ) -> *mut Self {
        Self::op_assign(this, internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::Get(other) as *mut GCed)
    }

    #[inline(always)]
    pub unsafe fn op_assign_GCed_78c6(
        this: *mut Self,
        other: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_57466,
    ) -> *mut Self {
        Self::op_assign(this, internal_BasicPersistent_GCed_StrongPersistentPolicy_57466::Get(other))
    }

    #[inline(always)]
    pub unsafe fn op_assign_GCed_98d2(
        this: *mut Self,
        other: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8,
    ) -> *mut Self {
        Self::op_assign(this, internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::Get(other))
    }
}

impl BasicMember_f489 {
    #[inline(always)]
    pub unsafe fn op_assign_MovableSampledGCed_ptr(this: *mut Self, other: *mut MovableSampledGCed) -> *mut Self {
        MemberBase_RawPointer::SetRawAtomic(this as *mut MemberBase_RawPointer, other as *const rt::c_void);
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_CompactableGCed_9dbc {
    #[inline(always)]
    pub unsafe fn op_assign_CompactableGCed_ptr(this: *mut Self, other: *mut CompactableGCed) -> *mut Self {
        MemberBase_RawPointer::SetRawAtomic(this as *mut MemberBase_RawPointer, other as *const rt::c_void);
        Self::AssigningWriteBarrier_CompactableGCed_ptr(this, other);
        this
    }
}

impl BasicMember_cfe0 {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: *mut ConcurrentlyTraceable) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_DerivedGCed_3618 {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: *mut DerivedGCed) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_DerivedMixin_78f8 {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: *mut DerivedMixin) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl MemberWithCustomBarrier {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: *mut GCed) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier_GCed_ptr(this, other);
        this
    }
}

impl MemberWithCustomChecking {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: *mut GCed) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        Self::CheckPointer(this, other);
        this
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: *mut GCed) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier_GCed_ptr(this, other);
        this
    }
}

impl BasicMember_GCed_96c5 {
    #[inline(always)]
    pub unsafe fn op_assign(
        this: *mut Self,
        other: *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed,
    ) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_GCed_04ec {
    #[inline(always)]
    pub unsafe fn op_assign(
        this: *mut Self,
        other: *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed,
    ) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_GCed_ddf7 {
    #[inline(always)]
    pub unsafe fn op_assign(
        this: *mut Self,
        other: *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
    ) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_GCed_ccab {
    #[inline(always)]
    pub unsafe fn op_assign(
        this: *mut Self,
        other: *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed,
    ) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier_GCed_ptr(this, other);
        this
    }
}

impl BasicMember_GCed_3332 {
    #[inline(always)]
    pub unsafe fn op_assign(
        this: *mut Self,
        other: *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
    ) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_GCed_89ac {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: *mut GCed) -> *mut Self {
        MemberBase_RawPointer::SetRawAtomic(this as *mut MemberBase_RawPointer, other as *const rt::c_void);
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: *mut GCed) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        this
    }
}

impl BasicMember_GCed_f324 {
    #[inline(always)]
    pub unsafe fn op_assign(
        this: *mut Self,
        other: *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
    ) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_GCed_adc7 {
    #[inline(always)]
    pub unsafe fn op_assign(
        this: *mut Self,
        other: *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
    ) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: *mut GCed) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier_GCed_ptr(this, other);
        this
    }
}

impl BasicMember_GCedWithCallback_146f {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: *mut GCedWithCallback) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_GCedWithCallback_1b63 {
    #[inline(always)]
    pub unsafe fn op_assign(
        this: *mut Self,
        other: *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithCallback,
    ) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_9364 {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: *mut GCedWithCallbackAndChild) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_501a {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: *mut GCedWithComposite) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_22e9 {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: *mut GCedWithComposite) -> *mut Self {
        MemberBase_RawPointer::SetRawAtomic(this as *mut MemberBase_RawPointer, other as *const rt::c_void);
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_df47 {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: *mut GCedWithDestructor) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_Mixin_67a9 {
    #[inline(always)]
    pub unsafe fn op_assign(
        this: *mut Self,
        other: *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::Mixin,
    ) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_Mixin_4b7b {
    #[inline(always)]
    pub unsafe fn op_assign(
        this: *mut Self,
        other: *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::Mixin,
    ) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_992f {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: *mut NotConcurrentlyTraceable) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_Small_7548 {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Small) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_SimpleGCedBase_9e4f {
    #[inline(always)]
    pub unsafe fn op_assign_SimpleGCedBase_ptr(this: *mut Self, other: *mut SimpleGCedBase) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_SuperClass_223c {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: *mut SuperClass) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_BaseWithoutName_a71d {
    #[inline(always)]
    pub unsafe fn op_assign_BaseWithoutName_ptr(this: *mut Self, other: *mut BaseWithoutName) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier_BaseWithoutName_ptr(this, other);
        this
    }
}

impl BasicMember_GCed_4522 {
    #[inline(always)]
    pub unsafe fn op_assign(
        this: *mut Self,
        other: *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
    ) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_CompactableGCed_056e {
    #[inline(always)]
    pub unsafe fn op_assign(
        this: *mut Self,
        other: *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
    ) -> *mut Self {
        MemberBase_RawPointer::SetRawAtomic(this as *mut MemberBase_RawPointer, other as *const rt::c_void);
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_EphemeronKey_9bf4 {
    #[inline(always)]
    pub unsafe fn op_assign_EphemeronKey_ptr(this: *mut Self, other: *mut EphemeronKey) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_EphemeronValue_a9bb {
    #[inline(always)]
    pub unsafe fn op_assign_EphemeronValue_ptr(this: *mut Self, other: *mut EphemeronValue) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            other as *const rt::c_void,
        );
        Self::AssigningWriteBarrier(this, other);
        this
    }
}

impl BasicMember_f489 {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::Clear(this);
        this
    }
}

impl BasicMember_CompactableGCed_9dbc {
    #[inline(always)]
    pub unsafe fn op_assign_mutrtcvoid(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::Clear(this);
        this
    }
}

impl MemberWithCustomBarrier {
    #[inline(always)]
    pub unsafe fn op_assign_mutrtcvoid(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::Clear(this);
        this
    }
}

impl BasicMember_GCed_78d7 {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::Clear(this);
        this
    }
}

impl BasicMember_GCed_673e {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::Clear(this);
        this
    }
}

impl BasicMember_KeyWithCallback_cbc6 {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::Clear(this);
        this
    }
}

impl BasicMember_Mixin_c8b2 {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::Clear(this);
        this
    }
}

impl BasicMember_Mixin_e394 {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::Clear(this);
        this
    }
}

impl BasicMember_SimpleObject_8bcc {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::Clear(this);
        this
    }
}

impl BasicMember_SimpleObject_aa68 {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::Clear(this);
        this
    }
}

impl BasicMember_EphemeronKey_9bf4 {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::Clear(this);
        this
    }
}

impl BasicMember_EphemeronValue_a9bb {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::Clear(this);
        this
    }
}

impl MemberWithCustomBarrier {
    #[inline(always)]
    pub unsafe fn op_assign_SentinelPointer(this: *mut Self, s: SentinelPointer) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            s.to_void_ptr_const_void(),
        );
        this
    }
}

impl BasicMember_GCed_ccab {
    #[inline(always)]
    pub unsafe fn op_assign_SentinelPointer(this: *mut Self, s: SentinelPointer) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            s.to_void_ptr_const_void(),
        );
        this
    }
}

impl BasicMember_SimpleGCedBase_9e4f {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, s: SentinelPointer) -> *mut Self {
        MemberBase_CompressedPointer::SetRawAtomic(
            this as *mut MemberBase_CompressedPointer,
            s.to_void_ptr_const_void(),
        );
        this
    }
}

impl MemberWithCustomBarrier {
    #[inline(always)]
    pub unsafe fn Swap_StrongMemberTag_4111(this: *mut Self, other: *mut Self) {
        let tmp = Self::GetRawStorage(this);
        Self::op_assign_MemberWithCustomBarrier_ref(this, other);
        Self::op_assign_CompressedPointer(other, tmp);
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn Swap_StrongMemberTag_d07b(this: *mut Self, other: *mut Self) {
        let tmp = Self::GetRawStorage(this);
        Self::internal_op_assign_BasicMember_GCed_990e_ref_31e7a(this, other);
        Self::op_assign_CompressedPointer(other, tmp);
    }

    #[inline(always)]
    pub unsafe fn Swap_3f04(this: *mut Self, other: *mut BasicMember_GCed_50b4) {
        let tmp = Self::GetRawStorage(this);
        Self::op_assign_GCed_9690(this, other);
        BasicMember_GCed_50b4::op_assign_CompressedPointer(other, tmp);
    }

    #[inline(always)]
    pub unsafe fn Swap_WeakMemberTag_91cc(this: *mut Self, other: *mut BasicMember_GCed_4afd) {
        let tmp = Self::GetRawStorage(this);
        Self::op_assign_GCed_21e0(this, other);
        BasicMember_GCed_4afd::op_assign_CompressedPointer(other, tmp);
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn Swap_StrongMemberTag_89c7(this: *mut Self, other: *mut BasicMember_GCed_990e) {
        let tmp = Self::GetRawStorage(this);
        Self::op_assign_GCed_ba90(this, other);
        BasicMember_GCed_990e::op_assign_CompressedPointer(other, tmp);
    }

    #[inline(always)]
    pub unsafe fn Swap_bb04(this: *mut Self, other: *mut Self) {
        let tmp = Self::GetRawStorage(this);
        Self::internal_op_assign_BasicMember_GCed_50b4_ref_9fcd9(this, other);
        Self::op_assign_CompressedPointer(other, tmp);
    }

    #[inline(always)]
    pub unsafe fn Swap_WeakMemberTag_0b79(this: *mut Self, other: *mut BasicMember_GCed_4afd) {
        let tmp = Self::GetRawStorage(this);
        Self::op_assign_GCed_b4c0(this, other);
        BasicMember_GCed_4afd::op_assign_CompressedPointer(other, tmp);
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn Swap_StrongMemberTag_1937(this: *mut Self, other: *mut BasicMember_GCed_990e) {
        let tmp = Self::GetRawStorage(this);
        Self::op_assign_GCed_4d00(this, other);
        BasicMember_GCed_990e::op_assign_CompressedPointer(other, tmp);
    }

    #[inline(always)]
    pub unsafe fn Swap_f1f1(this: *mut Self, other: *mut BasicMember_GCed_50b4) {
        let tmp = Self::GetRawStorage(this);
        Self::op_assign_GCed_7651(this, other);
        BasicMember_GCed_50b4::op_assign_CompressedPointer(other, tmp);
    }

    #[inline(always)]
    pub unsafe fn Swap_WeakMemberTag_e0d5(this: *mut Self, other: *mut Self) {
        let tmp = Self::GetRawStorage(this);
        Self::internal_op_assign_BasicMember_GCed_4afd_ref_2a42c(this, other);
        Self::op_assign_CompressedPointer(other, tmp);
    }
}

impl BasicMember_WeakTableBacking_69b1 {
    #[inline(always)]
    pub unsafe fn Swap_StrongMemberTag_6bcc(this: *mut Self, other: *mut Self) {
        let tmp = Self::GetRawStorage(this);
        Self::op_assign_BasicMember_WeakTableBacking_69b1_ref(this, other);
        Self::op_assign(other, tmp);
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        !MemberBase_CompressedPointer::IsCleared(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        !MemberBase_CompressedPointer::IsCleared(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        !MemberBase_CompressedPointer::IsCleared(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCedWithMembers_3a38 {
    #[inline(always)]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        !MemberBase_CompressedPointer::IsCleared(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_LinkedNode_fd3e {
    #[inline(always)]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        !MemberBase_CompressedPointer::IsCleared(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_WeakTableBacking_69b1 {
    #[inline(always)]
    pub unsafe fn to_bool(this: *const Self) -> bool {
        !MemberBase_CompressedPointer::IsCleared(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_24a8 {
    #[inline(always)]
    pub unsafe fn to_GCedWithMembers_ptr(this: *const Self) -> *const GCedWithMembers { Self::Get(this) }
}

impl BasicMember_CompactableGCed_9dbc {
    #[inline(always)]
    pub unsafe fn to_CompactableGCed_ptr(this: *const Self) -> *mut CompactableGCed { Self::Get(this) }
}

impl MemberWithCustomBarrier {
    #[inline(always)]
    pub unsafe fn to_GCed_ptr(this: *const Self) -> *mut GCed { Self::Get(this) }
}

impl BasicMember_GCed_96c5 {
    #[inline(always)]
    pub unsafe fn to_GCed_ptr(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed {
        Self::Get(this)
    }
}

impl BasicMember_GCed_2600 {
    #[inline(always)]
    pub unsafe fn to_GCed_ptr(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed {
        Self::Get(this)
    }
}

impl BasicMember_GCed_ddf7 {
    #[inline(always)]
    pub unsafe fn to_GCed_ptr(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed {
        Self::Get(this)
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn to_GCed_ptr(this: *const Self) -> *mut GCed { Self::Get(this) }
}

impl BasicMember_GCed_1d24 {
    #[inline(always)]
    pub unsafe fn to_GCed_ptr(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed {
        Self::Get(this)
    }
}

impl BasicMember_GCed_5bc5 {
    #[inline(always)]
    pub unsafe fn to_GCed_ptr(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed {
        Self::Get(this)
    }
}

impl BasicMember_GCed_d180 {
    #[inline(always)]
    pub unsafe fn to_GCed_ptr(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed {
        Self::Get(this)
    }
}

impl BasicMember_GCed_53e2 {
    #[inline(always)]
    pub unsafe fn to_GCed_ptr(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::visitor_unittest::GCed {
        Self::Get(this)
    }
}

impl BasicMember_LinkedNode_fd3e {
    #[inline(always)]
    pub unsafe fn to_LinkedNode_ptr(this: *const Self) -> *mut LinkedNode { Self::Get(this) }
}

impl BasicMember_Small_7548 {
    #[inline(always)]
    pub unsafe fn to_Small_ptr(this: *const Self) -> *mut Small { Self::Get(this) }
}

impl BasicMember_SuperClass_223c {
    #[inline(always)]
    pub unsafe fn to_SuperClass_ptr(this: *const Self) -> *mut SuperClass { Self::Get(this) }
}

impl BasicMember_CompactableGCed_9dbc {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut CompactableGCed { Self::Get(this) }
}

impl BasicMember_GCed_04ec {
    #[inline(always)]
    pub unsafe fn op_arrow(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed {
        Self::Get(this)
    }
}

impl BasicMember_GCedWithCallback_1b63 {
    #[inline(always)]
    pub unsafe fn op_arrow(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithCallback {
        Self::Get(this)
    }
}

impl BasicMember_LinkedNode_fd3e {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut LinkedNode { Self::Get(this) }
}

impl BasicMember_Mixin_4b7b {
    #[inline(always)]
    pub unsafe fn op_arrow(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::Mixin {
        Self::Get(this)
    }
}

impl BasicMember_PointsBack_77e0 {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut PointsBack { Self::Get(this) }
}

impl BasicMember_WeakTableBacking_69b1 {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut WeakTableBacking { Self::Get(this) }
}

impl BasicMember_BaseWithoutName_a71d {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut BaseWithoutName { Self::Get(this) }
}

impl BasicMember_6146 {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut EphemeronContainerBacking { Self::Get(this) }
}

impl BasicMember_const_GCed_a6c6 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *const GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *const GCed
    }
}

impl BasicMember_const_GCed_a77d {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *const GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *const GCed
    }
}

impl BasicMember_const_GCed_e2ca {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *const GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *const GCed
    }
}

impl BasicMember_24a8 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *const GCedWithMembers {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *const GCedWithMembers
    }
}

impl BasicMember_f489 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut MovableSampledGCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_RawPointer::GetRaw(this as *const MemberBase_RawPointer) as *mut MovableSampledGCed
    }
}

impl BasicMember_CompactableGCed_9dbc {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut CompactableGCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_RawPointer::GetRaw(this as *const MemberBase_RawPointer) as *mut CompactableGCed
    }
}

impl BasicMember_DerivedGCed_3618 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut DerivedGCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut DerivedGCed
    }
}

impl BasicMember_DerivedGCed_fc00 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut DerivedGCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut DerivedGCed
    }
}

impl BasicMember_DerivedGCed_b3a2 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut DerivedGCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut DerivedGCed
    }
}

impl BasicMember_DerivedMixin_78f8 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut DerivedMixin {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut DerivedMixin
    }
}

impl MemberWithCustomBarrier {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut GCed
    }
}

impl BasicMember_GCed_78d7 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut GCed
    }
}

impl BasicMember_GCed_96c5 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed
    }
}

impl BasicMember_GCed_04ec {
    #[inline(always)]
    pub unsafe fn Get(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed
    }
}

impl BasicMember_GCed_2600 {
    #[inline(always)]
    pub unsafe fn Get(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed
    }
}

impl BasicMember_GCed_ddf7 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed
    }
}

impl BasicMember_GCed_ccab {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed
    }
}

impl BasicMember_GCed_3332 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed
    }
}

impl BasicMember_GCed_89ac {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_RawPointer::GetRaw(this as *const MemberBase_RawPointer) as *mut GCed
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut GCed
    }
}

impl BasicMember_GCed_1d24 {
    #[inline(always)]
    pub unsafe fn Get(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed
    }
}

impl BasicMember_GCed_5bc5 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed
    }
}

impl BasicMember_GCed_f324 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed
    }
}

impl BasicMember_GCed_adc7 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed
    }
}

impl BasicMember_GCed_d180 {
    #[inline(always)]
    pub unsafe fn Get(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed
    }
}

impl BasicMember_GCed_673e {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut GCed
    }
}

impl BasicMember_GCed_06c3 {
    #[inline(always)]
    pub unsafe fn Get(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed
    }
}

impl BasicMember_GCed_53e2 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::visitor_unittest::GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut crate::test_::unittests::heap::cppgc::visitor_unittest::GCed
    }
}

impl BasicMember_GCedMixin_b234 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut GCedMixin {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut GCedMixin
    }
}

impl BasicMember_GCedWithCallback_1b63 {
    #[inline(always)]
    pub unsafe fn Get(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithCallback {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithCallback
    }
}

impl BasicMember_501a {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut GCedWithComposite {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut GCedWithComposite
    }
}

impl BasicMember_22e9 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut GCedWithComposite {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_RawPointer::GetRaw(this as *const MemberBase_RawPointer) as *mut GCedWithComposite
    }
}

impl BasicMember_df47 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut GCedWithDestructor {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut GCedWithDestructor
    }
}

impl BasicMember_3dfe {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut GCedWithInConstructionCallback {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut GCedWithInConstructionCallback
    }
}

impl BasicMember_GCedWithMembers_3a38 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut GCedWithMembers {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut GCedWithMembers
    }
}

impl BasicMember_KeyWithCallback_cbc6 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut KeyWithCallback {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut KeyWithCallback
    }
}

impl BasicMember_LinkedNode_fd3e {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut LinkedNode {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut LinkedNode
    }
}

impl BasicMember_Mixin_c8b2 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::Mixin {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::Mixin
    }
}

impl BasicMember_Mixin_4b7b {
    #[inline(always)]
    pub unsafe fn Get(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::Mixin {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::Mixin
    }
}

impl BasicMember_Mixin_e394 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::Mixin {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::Mixin
    }
}

impl BasicMember_Mixin_4200 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut Mixin {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut Mixin
    }
}

impl BasicMember_b5a8 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut MixinWithInConstructionCallback {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut MixinWithInConstructionCallback
    }
}

impl BasicMember_5294 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut NestedInConstructionWithYoungRef_0 {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut NestedInConstructionWithYoungRef_0
    }
}

impl BasicMember_PointsBack_77e0 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut PointsBack {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut PointsBack
    }
}

impl BasicMember_Large_757b {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut Large {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut Large
    }
}

impl BasicMember_Small_7548 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut Small {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut Small
    }
}

impl BasicMember_SimpleGCedBase_9e4f {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut SimpleGCedBase {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut SimpleGCedBase
    }
}

impl BasicMember_SimpleObject_aa68 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut SimpleObject {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut SimpleObject
    }
}

impl BasicMember_SuperClass_223c {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut SuperClass {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut SuperClass
    }
}

impl BasicMember_WeakTableBacking_69b1 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut WeakTableBacking {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut WeakTableBacking
    }
}

impl BasicMember_BaseWithoutName_a71d {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut BaseWithoutName {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut BaseWithoutName
    }
}

impl BasicMember_GCed_4522 {
    #[inline(always)]
    pub unsafe fn Get(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed
    }
}

impl BasicMember_CompactableGCed_056e {
    #[inline(always)]
    pub unsafe fn Get(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_RawPointer::GetRaw(this as *const MemberBase_RawPointer)
            as *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed
    }
}

impl BasicMember_6146 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut EphemeronContainerBacking {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer)
            as *mut EphemeronContainerBacking
    }
}

impl BasicMember_EphemeronKey_9bf4 {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut EphemeronKey {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut EphemeronKey
    }
}

impl BasicMember_EphemeronValue_a9bb {
    #[inline(always)]
    pub unsafe fn Get(this: *const Self) -> *mut EphemeronValue {
        // Executed by the mutator, hence non atomic load.
        //
        // The const_cast below removes the constness from MemberBase storage. The
        // following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        MemberBase_CompressedPointer::GetRaw(this as *const MemberBase_CompressedPointer) as *mut EphemeronValue
    }
}

impl BasicMember_const_GCed_a6c6 {
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) {
        MemberBase_CompressedPointer::SetRawStorageAtomic(
            this as *mut MemberBase_CompressedPointer,
            CompressedPointer::new(),
        );
    }
}

impl BasicMember_const_GCed_a77d {
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) {
        MemberBase_CompressedPointer::SetRawStorageAtomic(
            this as *mut MemberBase_CompressedPointer,
            CompressedPointer::new(),
        );
    }
}

impl BasicMember_const_GCed_e2ca {
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) {
        MemberBase_CompressedPointer::SetRawStorageAtomic(
            this as *mut MemberBase_CompressedPointer,
            CompressedPointer::new(),
        );
    }
}

impl BasicMember_f489 {
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) {
        MemberBase_RawPointer::SetRawStorageAtomic(this as *mut MemberBase_RawPointer, RawPointer::new());
    }
}

impl BasicMember_CompactableGCed_9dbc {
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) {
        MemberBase_RawPointer::SetRawStorageAtomic(this as *mut MemberBase_RawPointer, RawPointer::new());
    }
}

impl BasicMember_DerivedGCed_3618 {
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) {
        MemberBase_CompressedPointer::SetRawStorageAtomic(
            this as *mut MemberBase_CompressedPointer,
            CompressedPointer::new(),
        );
    }
}

impl MemberWithCustomBarrier {
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) {
        MemberBase_CompressedPointer::SetRawStorageAtomic(
            this as *mut MemberBase_CompressedPointer,
            CompressedPointer::new(),
        );
    }
}

impl BasicMember_GCed_78d7 {
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) {
        MemberBase_CompressedPointer::SetRawStorageAtomic(
            this as *mut MemberBase_CompressedPointer,
            CompressedPointer::new(),
        );
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) {
        MemberBase_CompressedPointer::SetRawStorageAtomic(
            this as *mut MemberBase_CompressedPointer,
            CompressedPointer::new(),
        );
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) {
        MemberBase_CompressedPointer::SetRawStorageAtomic(
            this as *mut MemberBase_CompressedPointer,
            CompressedPointer::new(),
        );
    }
}

impl BasicMember_GCed_673e {
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) {
        MemberBase_CompressedPointer::SetRawStorageAtomic(
            this as *mut MemberBase_CompressedPointer,
            CompressedPointer::new(),
        );
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) {
        MemberBase_CompressedPointer::SetRawStorageAtomic(
            this as *mut MemberBase_CompressedPointer,
            CompressedPointer::new(),
        );
    }
}

impl BasicMember_GCed_06c3 {
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) {
        MemberBase_CompressedPointer::SetRawStorageAtomic(
            this as *mut MemberBase_CompressedPointer,
            CompressedPointer::new(),
        );
    }
}

impl BasicMember_KeyWithCallback_cbc6 {
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) {
        MemberBase_CompressedPointer::SetRawStorageAtomic(
            this as *mut MemberBase_CompressedPointer,
            CompressedPointer::new(),
        );
    }
}

impl BasicMember_Mixin_c8b2 {
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) {
        MemberBase_CompressedPointer::SetRawStorageAtomic(
            this as *mut MemberBase_CompressedPointer,
            CompressedPointer::new(),
        );
    }
}

impl BasicMember_Mixin_e394 {
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) {
        MemberBase_CompressedPointer::SetRawStorageAtomic(
            this as *mut MemberBase_CompressedPointer,
            CompressedPointer::new(),
        );
    }
}

impl BasicMember_SimpleObject_8bcc {
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) {
        MemberBase_CompressedPointer::SetRawStorageAtomic(
            this as *mut MemberBase_CompressedPointer,
            CompressedPointer::new(),
        );
    }
}

impl BasicMember_SimpleObject_aa68 {
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) {
        MemberBase_CompressedPointer::SetRawStorageAtomic(
            this as *mut MemberBase_CompressedPointer,
            CompressedPointer::new(),
        );
    }
}

impl BasicMember_BaseWithoutName_a71d {
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) {
        MemberBase_CompressedPointer::SetRawStorageAtomic(
            this as *mut MemberBase_CompressedPointer,
            CompressedPointer::new(),
        );
    }
}

impl BasicMember_EphemeronKey_9bf4 {
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) {
        MemberBase_CompressedPointer::SetRawStorageAtomic(
            this as *mut MemberBase_CompressedPointer,
            CompressedPointer::new(),
        );
    }
}

impl BasicMember_EphemeronValue_a9bb {
    #[inline(always)]
    pub unsafe fn Clear(this: *mut Self) {
        MemberBase_CompressedPointer::SetRawStorageAtomic(
            this as *mut MemberBase_CompressedPointer,
            CompressedPointer::new(),
        );
    }
}

impl BasicMember_const_GCed_a6c6 {
    #[inline(always)]
    pub unsafe fn Release(this: *mut Self) -> *const GCed {
        let result = Self::Get(this);
        Self::Clear(this);
        result
    }
}

impl BasicMember_const_GCed_a77d {
    #[inline(always)]
    pub unsafe fn Release(this: *mut Self) -> *const GCed {
        let result = Self::Get(this);
        Self::Clear(this);
        result
    }
}

impl BasicMember_const_GCed_e2ca {
    #[inline(always)]
    pub unsafe fn Release(this: *mut Self) -> *const GCed {
        let result = Self::Get(this);
        Self::Clear(this);
        result
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn Release(this: *mut Self) -> *mut GCed {
        let result = Self::Get(this);
        Self::Clear(this);
        result
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn Release(this: *mut Self) -> *mut GCed {
        let result = Self::Get(this);
        Self::Clear(this);
        result
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn Release(this: *mut Self) -> *mut GCed {
        let result = Self::Get(this);
        Self::Clear(this);
        result
    }
}

impl BasicMember_f489 {
    #[inline(always)]
    pub unsafe fn GetSlotForTesting(this: *const Self) -> *mut *const MovableSampledGCed {
        MemberBase_RawPointer::GetRawSlot(this as *const MemberBase_RawPointer) as *mut *const MovableSampledGCed
    }
}

impl BasicMember_CompactableGCed_9dbc {
    #[inline(always)]
    pub unsafe fn GetSlotForTesting(this: *const Self) -> *mut *const CompactableGCed {
        MemberBase_RawPointer::GetRawSlot(this as *const MemberBase_RawPointer) as *mut *const CompactableGCed
    }
}

impl BasicMember_GCed_ccab {
    #[inline(always)]
    pub unsafe fn GetSlotForTesting(
        this: *const Self,
    ) -> *mut *const crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed {
        MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer)
            as *mut *const crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed
    }
}

impl BasicMember_SimpleGCedBase_9e4f {
    #[inline(always)]
    pub unsafe fn GetSlotForTesting(this: *const Self) -> *mut *const SimpleGCedBase {
        MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer)
            as *mut *const SimpleGCedBase
    }
}

impl BasicMember_CompactableGCed_056e {
    #[inline(always)]
    pub unsafe fn GetSlotForTesting(
        this: *const Self,
    ) -> *mut *const crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed {
        MemberBase_RawPointer::GetRawSlot(this as *const MemberBase_RawPointer)
            as *mut *const crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed
    }
}

impl BasicMember_CompactableGCed_9dbc {
    #[inline(always)]
    pub unsafe fn GetRawStorage(this: *const Self) -> RawPointer {
        MemberBase_RawPointer::GetRawStorage(this as *const MemberBase_RawPointer)
    }
}

impl BasicMember_DerivedGCed_3618 {
    #[inline(always)]
    pub unsafe fn GetRawStorage(this: *const Self) -> CompressedPointer {
        MemberBase_CompressedPointer::GetRawStorage(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_DerivedMixin_78f8 {
    #[inline(always)]
    pub unsafe fn GetRawStorage(this: *const Self) -> CompressedPointer {
        MemberBase_CompressedPointer::GetRawStorage(this as *const MemberBase_CompressedPointer)
    }
}

impl MemberWithCustomBarrier {
    #[inline(always)]
    pub unsafe fn GetRawStorage(this: *const Self) -> CompressedPointer {
        MemberBase_CompressedPointer::GetRawStorage(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn GetRawStorage(this: *const Self) -> CompressedPointer {
        MemberBase_CompressedPointer::GetRawStorage(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_2600 {
    #[inline(always)]
    pub unsafe fn GetRawStorage(this: *const Self) -> CompressedPointer {
        MemberBase_CompressedPointer::GetRawStorage(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_ccab {
    #[inline(always)]
    pub unsafe fn GetRawStorage(this: *const Self) -> CompressedPointer {
        MemberBase_CompressedPointer::GetRawStorage(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn GetRawStorage(this: *const Self) -> CompressedPointer {
        MemberBase_CompressedPointer::GetRawStorage(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_1d24 {
    #[inline(always)]
    pub unsafe fn GetRawStorage(this: *const Self) -> CompressedPointer {
        MemberBase_CompressedPointer::GetRawStorage(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_d180 {
    #[inline(always)]
    pub unsafe fn GetRawStorage(this: *const Self) -> CompressedPointer {
        MemberBase_CompressedPointer::GetRawStorage(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn GetRawStorage(this: *const Self) -> CompressedPointer {
        MemberBase_CompressedPointer::GetRawStorage(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_df47 {
    #[inline(always)]
    pub unsafe fn GetRawStorage(this: *const Self) -> CompressedPointer {
        MemberBase_CompressedPointer::GetRawStorage(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_LinkedNode_fd3e {
    #[inline(always)]
    pub unsafe fn GetRawStorage(this: *const Self) -> CompressedPointer {
        MemberBase_CompressedPointer::GetRawStorage(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_WeakTableBacking_69b1 {
    #[inline(always)]
    pub unsafe fn GetRawStorage(this: *const Self) -> CompressedPointer {
        MemberBase_CompressedPointer::GetRawStorage(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_BaseWithoutName_a71d {
    #[inline(always)]
    pub unsafe fn GetRawStorage(this: *const Self) -> CompressedPointer {
        MemberBase_CompressedPointer::GetRawStorage(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn ctor_CompressedPointer(this: *mut Self, raw: CompressedPointer) {
        *(this as *mut MemberBase_CompressedPointer) = MemberBase_CompressedPointer::new_CompressedPointer(raw);
    }
}

impl BasicMember_GCed_2600 {
    #[inline(always)]
    pub unsafe fn ctor_CompressedPointer(this: *mut Self, raw: CompressedPointer) {
        *(this as *mut MemberBase_CompressedPointer) = MemberBase_CompressedPointer::new_CompressedPointer(raw);
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn ctor_CompressedPointer(this: *mut Self, raw: CompressedPointer) {
        *(this as *mut MemberBase_CompressedPointer) = MemberBase_CompressedPointer::new_CompressedPointer(raw);
    }
}

impl BasicMember_GCed_1d24 {
    #[inline(always)]
    pub unsafe fn ctor_CompressedPointer(this: *mut Self, raw: CompressedPointer) {
        *(this as *mut MemberBase_CompressedPointer) = MemberBase_CompressedPointer::new_CompressedPointer(raw);
    }
}

impl BasicMember_GCed_d180 {
    #[inline(always)]
    pub unsafe fn ctor_CompressedPointer(this: *mut Self, raw: CompressedPointer) {
        *(this as *mut MemberBase_CompressedPointer) = MemberBase_CompressedPointer::new_CompressedPointer(raw);
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn ctor_CompressedPointer(this: *mut Self, raw: CompressedPointer) {
        *(this as *mut MemberBase_CompressedPointer) = MemberBase_CompressedPointer::new_CompressedPointer(raw);
    }
}

impl BasicMember_df47 {
    #[inline(always)]
    pub unsafe fn ctor(this: *mut Self, raw: CompressedPointer) {
        *(this as *mut MemberBase_CompressedPointer) = MemberBase_CompressedPointer::new_CompressedPointer(raw);
    }
}

impl BasicMember_CompactableGCed_9dbc {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: RawPointer) -> *mut Self {
        MemberBase_RawPointer::SetRawStorageAtomic(this as *mut MemberBase_RawPointer, other);
        Self::AssigningWriteBarrier(this);
        this
    }
}

impl MemberWithCustomBarrier {
    #[inline(always)]
    pub unsafe fn op_assign_CompressedPointer(this: *mut Self, other: CompressedPointer) -> *mut Self {
        MemberBase_CompressedPointer::SetRawStorageAtomic(this as *mut MemberBase_CompressedPointer, other);
        Self::AssigningWriteBarrier(this);
        this
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn op_assign_CompressedPointer(this: *mut Self, other: CompressedPointer) -> *mut Self {
        MemberBase_CompressedPointer::SetRawStorageAtomic(this as *mut MemberBase_CompressedPointer, other);
        Self::AssigningWriteBarrier(this);
        this
    }
}

impl BasicMember_GCed_ccab {
    #[inline(always)]
    pub unsafe fn op_assign_CompressedPointer(this: *mut Self, other: CompressedPointer) -> *mut Self {
        MemberBase_CompressedPointer::SetRawStorageAtomic(this as *mut MemberBase_CompressedPointer, other);
        Self::AssigningWriteBarrier(this);
        this
    }
}

impl BasicMember_GCed_50b4 {
    #[inline(always)]
    pub unsafe fn op_assign_CompressedPointer(this: *mut Self, other: CompressedPointer) -> *mut Self {
        MemberBase_CompressedPointer::SetRawStorageAtomic(this as *mut MemberBase_CompressedPointer, other);
        this
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn op_assign_CompressedPointer(this: *mut Self, other: CompressedPointer) -> *mut Self {
        MemberBase_CompressedPointer::SetRawStorageAtomic(this as *mut MemberBase_CompressedPointer, other);
        Self::AssigningWriteBarrier(this);
        this
    }
}

impl BasicMember_LinkedNode_fd3e {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: CompressedPointer) -> *mut Self {
        MemberBase_CompressedPointer::SetRawStorageAtomic(this as *mut MemberBase_CompressedPointer, other);
        Self::AssigningWriteBarrier(this);
        this
    }
}

impl BasicMember_WeakTableBacking_69b1 {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: CompressedPointer) -> *mut Self {
        MemberBase_CompressedPointer::SetRawStorageAtomic(this as *mut MemberBase_CompressedPointer, other);
        Self::AssigningWriteBarrier(this);
        this
    }
}

impl BasicMember_BaseWithoutName_a71d {
    #[inline(always)]
    pub unsafe fn op_assign(this: *mut Self, other: CompressedPointer) -> *mut Self {
        MemberBase_CompressedPointer::SetRawStorageAtomic(this as *mut MemberBase_CompressedPointer, other);
        Self::AssigningWriteBarrier(this);
        this
    }
}

impl BasicMember_24a8 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_f489 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_RawPointer::GetRawAtomic(this as *const MemberBase_RawPointer)
    }
}

impl BasicMember_CompactableGCed_9dbc {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_RawPointer::GetRawAtomic(this as *const MemberBase_RawPointer)
    }
}

impl BasicMember_cfe0 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_78d7 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_96c5 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_04ec {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_ddf7 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_ccab {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_3332 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_5bc5 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_f324 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_adc7 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_673e {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_06c3 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_53e2 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCedMixin_b234 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCedWithCallback_146f {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCedWithCallback_1b63 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_9364 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_2195 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_4353 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_3dfe {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCedWithMembers_a876 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCedWithMembers_3a38 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_KeyWithCallback_cbc6 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_LinkedNode_fd3e {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_Mixin_5322 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_Mixin_67a9 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_Mixin_c8b2 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_Mixin_4b7b {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_Mixin_e394 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_Mixin_4200 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_b783 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_b5a8 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_5294 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_992f {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_PointsBack_77e0 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_Large_757b {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_Small_7548 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_SimpleGCedBase_9e4f {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_SimpleObject_8bcc {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_SimpleObject_aa68 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_SubData_7dce {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_SuperClass_223c {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_BaseWithoutName_a71d {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_GCed_4522 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_CompactableGCed_056e {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_RawPointer::GetRawAtomic(this as *const MemberBase_RawPointer)
    }
}

impl BasicMember_EphemeronKey_9bf4 {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_EphemeronValue_a9bb {
    #[inline(always)]
    pub unsafe fn GetRawAtomic(this: *const Self) -> *const rt::c_void {
        MemberBase_CompressedPointer::GetRawAtomic(this as *const MemberBase_CompressedPointer)
    }
}

impl BasicMember_24a8 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const GCedWithMembers {
        Self::GetRawAtomic(this) as *const GCedWithMembers
    }
}

impl BasicMember_f489 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const MovableSampledGCed {
        Self::GetRawAtomic(this) as *const MovableSampledGCed
    }
}

impl BasicMember_CompactableGCed_9dbc {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const CompactableGCed {
        Self::GetRawAtomic(this) as *const CompactableGCed
    }
}

impl BasicMember_cfe0 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const ConcurrentlyTraceable {
        Self::GetRawAtomic(this) as *const ConcurrentlyTraceable
    }
}

impl BasicMember_GCed_78d7 {
    #[inline(always)]
    pub unsafe fn GetAtomic(
        this: *const Self,
    ) -> *const crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed {
        Self::GetRawAtomic(this) as *const crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed
    }
}

impl BasicMember_GCed_96c5 {
    #[inline(always)]
    pub unsafe fn GetAtomic(
        this: *const Self,
    ) -> *const crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed {
        Self::GetRawAtomic(this) as *const crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed
    }
}

impl BasicMember_GCed_04ec {
    #[inline(always)]
    pub unsafe fn GetAtomic(
        this: *const Self,
    ) -> *const crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed {
        Self::GetRawAtomic(this) as *const crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed
    }
}

impl BasicMember_GCed_ddf7 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const crate::test_::unittests::heap::cppgc::marker_unittest::GCed {
        Self::GetRawAtomic(this) as *const crate::test_::unittests::heap::cppgc::marker_unittest::GCed
    }
}

impl BasicMember_GCed_ccab {
    #[inline(always)]
    pub unsafe fn GetAtomic(
        this: *const Self,
    ) -> *const crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed {
        Self::GetRawAtomic(this) as *const crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed
    }
}

impl BasicMember_GCed_3332 {
    #[inline(always)]
    pub unsafe fn GetAtomic(
        this: *const Self,
    ) -> *const crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed {
        Self::GetRawAtomic(this) as *const crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed
    }
}

impl BasicMember_GCed_5bc5 {
    #[inline(always)]
    pub unsafe fn GetAtomic(
        this: *const Self,
    ) -> *const crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed {
        Self::GetRawAtomic(this) as *const crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed
    }
}

impl BasicMember_GCed_f324 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const crate::test_::unittests::heap::cppgc::marker_unittest::GCed {
        Self::GetRawAtomic(this) as *const crate::test_::unittests::heap::cppgc::marker_unittest::GCed
    }
}

impl BasicMember_GCed_adc7 {
    #[inline(always)]
    pub unsafe fn GetAtomic(
        this: *const Self,
    ) -> *const crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed {
        Self::GetRawAtomic(this) as *const crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed
    }
}

impl BasicMember_GCed_673e {
    #[inline(always)]
    pub unsafe fn GetAtomic(
        this: *const Self,
    ) -> *const crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed {
        Self::GetRawAtomic(this) as *const crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed
    }
}

impl BasicMember_GCed_06c3 {
    #[inline(always)]
    pub unsafe fn GetAtomic(
        this: *const Self,
    ) -> *const crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed {
        Self::GetRawAtomic(this) as *const crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed
    }
}

impl BasicMember_GCed_53e2 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const crate::test_::unittests::heap::cppgc::visitor_unittest::GCed {
        Self::GetRawAtomic(this) as *const crate::test_::unittests::heap::cppgc::visitor_unittest::GCed
    }
}

impl BasicMember_GCedMixin_b234 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const GCedMixin { Self::GetRawAtomic(this) as *const GCedMixin }
}

impl BasicMember_GCedWithCallback_146f {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const GCedWithCallback {
        Self::GetRawAtomic(this) as *const GCedWithCallback
    }
}

impl BasicMember_GCedWithCallback_1b63 {
    #[inline(always)]
    pub unsafe fn GetAtomic(
        this: *const Self,
    ) -> *const crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithCallback {
        Self::GetRawAtomic(this)
            as *const crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithCallback
    }
}

impl BasicMember_9364 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const GCedWithCallbackAndChild {
        Self::GetRawAtomic(this) as *const GCedWithCallbackAndChild
    }
}

impl BasicMember_2195 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const GCedWithFinalizer {
        Self::GetRawAtomic(this) as *const GCedWithFinalizer
    }
}

impl BasicMember_4353 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const GCedWithInConstructionCallback {
        Self::GetRawAtomic(this) as *const GCedWithInConstructionCallback
    }
}

impl BasicMember_3dfe {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const GCedWithInConstructionCallback {
        Self::GetRawAtomic(this) as *const GCedWithInConstructionCallback
    }
}

impl BasicMember_GCedWithMembers_a876 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const GCedWithMembers {
        Self::GetRawAtomic(this) as *const GCedWithMembers
    }
}

impl BasicMember_GCedWithMembers_3a38 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const GCedWithMembers {
        Self::GetRawAtomic(this) as *const GCedWithMembers
    }
}

impl BasicMember_KeyWithCallback_cbc6 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const KeyWithCallback {
        Self::GetRawAtomic(this) as *const KeyWithCallback
    }
}

impl BasicMember_LinkedNode_fd3e {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const LinkedNode { Self::GetRawAtomic(this) as *const LinkedNode }
}

impl BasicMember_Mixin_5322 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const Mixin { Self::GetRawAtomic(this) as *const Mixin }
}

impl BasicMember_Mixin_67a9 {
    #[inline(always)]
    pub unsafe fn GetAtomic(
        this: *const Self,
    ) -> *const crate::test_::unittests::heap::cppgc::write_barrier_unittest::Mixin {
        Self::GetRawAtomic(this) as *const crate::test_::unittests::heap::cppgc::write_barrier_unittest::Mixin
    }
}

impl BasicMember_Mixin_c8b2 {
    #[inline(always)]
    pub unsafe fn GetAtomic(
        this: *const Self,
    ) -> *const crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::Mixin {
        Self::GetRawAtomic(this) as *const crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::Mixin
    }
}

impl BasicMember_Mixin_4b7b {
    #[inline(always)]
    pub unsafe fn GetAtomic(
        this: *const Self,
    ) -> *const crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::Mixin {
        Self::GetRawAtomic(this) as *const crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::Mixin
    }
}

impl BasicMember_Mixin_e394 {
    #[inline(always)]
    pub unsafe fn GetAtomic(
        this: *const Self,
    ) -> *const crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::Mixin {
        Self::GetRawAtomic(this) as *const crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::Mixin
    }
}

impl BasicMember_Mixin_4200 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const Mixin { Self::GetRawAtomic(this) as *const Mixin }
}

impl BasicMember_b783 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const MixinWithInConstructionCallback {
        Self::GetRawAtomic(this) as *const MixinWithInConstructionCallback
    }
}

impl BasicMember_b5a8 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const MixinWithInConstructionCallback {
        Self::GetRawAtomic(this) as *const MixinWithInConstructionCallback
    }
}

impl BasicMember_5294 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const NestedInConstructionWithYoungRef_0 {
        Self::GetRawAtomic(this) as *const NestedInConstructionWithYoungRef_0
    }
}

impl BasicMember_992f {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const NotConcurrentlyTraceable {
        Self::GetRawAtomic(this) as *const NotConcurrentlyTraceable
    }
}

impl BasicMember_PointsBack_77e0 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const PointsBack { Self::GetRawAtomic(this) as *const PointsBack }
}

impl BasicMember_Large_757b {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const Large { Self::GetRawAtomic(this) as *const Large }
}

impl BasicMember_Small_7548 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const Small { Self::GetRawAtomic(this) as *const Small }
}

impl BasicMember_SimpleGCedBase_9e4f {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const SimpleGCedBase {
        Self::GetRawAtomic(this) as *const SimpleGCedBase
    }
}

impl BasicMember_SimpleObject_8bcc {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const SimpleObject {
        Self::GetRawAtomic(this) as *const SimpleObject
    }
}

impl BasicMember_SimpleObject_aa68 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const SimpleObject {
        Self::GetRawAtomic(this) as *const SimpleObject
    }
}

impl BasicMember_SubData_7dce {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const SubData { Self::GetRawAtomic(this) as *const SubData }
}

impl BasicMember_SuperClass_223c {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const SuperClass { Self::GetRawAtomic(this) as *const SuperClass }
}

impl BasicMember_BaseWithoutName_a71d {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const BaseWithoutName {
        Self::GetRawAtomic(this) as *const BaseWithoutName
    }
}

impl BasicMember_GCed_4522 {
    #[inline(always)]
    pub unsafe fn GetAtomic(
        this: *const Self,
    ) -> *const crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed {
        Self::GetRawAtomic(this) as *const crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed
    }
}

impl BasicMember_CompactableGCed_056e {
    #[inline(always)]
    pub unsafe fn GetAtomic(
        this: *const Self,
    ) -> *const crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed {
        Self::GetRawAtomic(this)
            as *const crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed
    }
}

impl BasicMember_EphemeronKey_9bf4 {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const EphemeronKey {
        Self::GetRawAtomic(this) as *const EphemeronKey
    }
}

impl BasicMember_EphemeronValue_a9bb {
    #[inline(always)]
    pub unsafe fn GetAtomic(this: *const Self) -> *const EphemeronValue {
        Self::GetRawAtomic(this) as *const EphemeronValue
    }
}

impl MemberWithCustomBarrier {
    #[inline(always)]
    pub unsafe fn InitializingWriteBarrier(this: *const Self, value: *mut GCed) {
        CustomWriteBarrierPolicy::InitializingBarrier(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_f489 {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self, value: *mut MovableSampledGCed) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_1(
            MemberBase_RawPointer::GetRawSlot(this as *const MemberBase_RawPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_CompactableGCed_9dbc {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier_CompactableGCed_ptr(this: *const Self, value: *mut CompactableGCed) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_1(
            MemberBase_RawPointer::GetRawSlot(this as *const MemberBase_RawPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_cfe0 {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self, value: *mut ConcurrentlyTraceable) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_DerivedGCed_3618 {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self, value: *mut DerivedGCed) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_DerivedMixin_78f8 {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self, value: *mut DerivedMixin) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl MemberWithCustomBarrier {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier_GCed_ptr(this: *const Self, value: *mut GCed) {
        CustomWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl MemberWithCustomChecking {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self, value: *mut GCed) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier_GCed_ptr(this: *const Self, value: *mut GCed) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_GCed_96c5 {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(
        this: *const Self,
        value: *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed,
    ) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_GCed_04ec {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(
        this: *const Self,
        value: *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed,
    ) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_GCed_ddf7 {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(
        this: *const Self,
        value: *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
    ) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_GCed_ccab {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier_GCed_ptr(
        this: *const Self,
        value: *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::GCed,
    ) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_GCed_3332 {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(
        this: *const Self,
        value: *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
    ) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_GCed_89ac {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self, value: *mut GCed) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_1(
            MemberBase_RawPointer::GetRawSlot(this as *const MemberBase_RawPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_GCed_f324 {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(
        this: *const Self,
        value: *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
    ) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_GCed_adc7 {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(
        this: *const Self,
        value: *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
    ) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier_GCed_ptr(this: *const Self, value: *mut GCed) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_GCedWithCallback_146f {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self, value: *mut GCedWithCallback) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_GCedWithCallback_1b63 {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(
        this: *const Self,
        value: *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCedWithCallback,
    ) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_9364 {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self, value: *mut GCedWithCallbackAndChild) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_501a {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self, value: *mut GCedWithComposite) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_22e9 {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self, value: *mut GCedWithComposite) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_1(
            MemberBase_RawPointer::GetRawSlot(this as *const MemberBase_RawPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_df47 {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self, value: *mut GCedWithDestructor) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_Mixin_67a9 {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(
        this: *const Self,
        value: *mut crate::test_::unittests::heap::cppgc::write_barrier_unittest::Mixin,
    ) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_Mixin_4b7b {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(
        this: *const Self,
        value: *mut crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::Mixin,
    ) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_992f {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self, value: *mut NotConcurrentlyTraceable) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_Small_7548 {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self, value: *mut Small) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_SimpleGCedBase_9e4f {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self, value: *mut SimpleGCedBase) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_SuperClass_223c {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self, value: *mut SuperClass) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_BaseWithoutName_a71d {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier_BaseWithoutName_ptr(this: *const Self, value: *mut BaseWithoutName) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_GCed_4522 {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(
        this: *const Self,
        value: *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
    ) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_CompactableGCed_056e {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(
        this: *const Self,
        value: *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
    ) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_1(
            MemberBase_RawPointer::GetRawSlot(this as *const MemberBase_RawPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_EphemeronKey_9bf4 {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self, value: *mut EphemeronKey) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_EphemeronValue_a9bb {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self, value: *mut EphemeronValue) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            value as *const rt::c_void,
        );
    }
}

impl BasicMember_CompactableGCed_9dbc {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_1_RawPointer(
            MemberBase_RawPointer::GetRawSlot(this as *const MemberBase_RawPointer) as *const rt::c_void,
            MemberBase_RawPointer::GetRawStorage(this as *const MemberBase_RawPointer),
        );
    }
}

impl MemberWithCustomBarrier {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self) {
        CustomWriteBarrierPolicy::AssigningBarrier_0_CompressedPointer(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            MemberBase_CompressedPointer::GetRawStorage(this as *const MemberBase_CompressedPointer),
        );
    }
}

impl BasicMember_GCed_990e {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0_CompressedPointer(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            MemberBase_CompressedPointer::GetRawStorage(this as *const MemberBase_CompressedPointer),
        );
    }
}

impl BasicMember_GCed_ccab {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0_CompressedPointer(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            MemberBase_CompressedPointer::GetRawStorage(this as *const MemberBase_CompressedPointer),
        );
    }
}

impl BasicMember_GCed_4afd {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0_CompressedPointer(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            MemberBase_CompressedPointer::GetRawStorage(this as *const MemberBase_CompressedPointer),
        );
    }
}

impl BasicMember_LinkedNode_fd3e {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0_CompressedPointer(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            MemberBase_CompressedPointer::GetRawStorage(this as *const MemberBase_CompressedPointer),
        );
    }
}

impl BasicMember_WeakTableBacking_69b1 {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0_CompressedPointer(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            MemberBase_CompressedPointer::GetRawStorage(this as *const MemberBase_CompressedPointer),
        );
    }
}

impl BasicMember_BaseWithoutName_a71d {
    #[inline(always)]
    pub unsafe fn AssigningWriteBarrier(this: *const Self) {
        DijkstraWriteBarrierPolicy::AssigningBarrier_0_CompressedPointer(
            MemberBase_CompressedPointer::GetRawSlot(this as *const MemberBase_CompressedPointer) as *const rt::c_void,
            MemberBase_CompressedPointer::GetRawStorage(this as *const MemberBase_CompressedPointer),
        );
    }
}

impl MemberWithCustomChecking {
    #[inline(always)]
    pub unsafe fn CheckPointer(this: *mut Self, value: *mut GCed) {
        CustomCheckingPolicy::CheckPointer_GCed(this as *mut CustomCheckingPolicy, value);
    }
}

impl BasicMember_24a8 {
    #[inline(always)]
    pub unsafe fn ClearFromGC(this: *const Self) {
        MemberBase_CompressedPointer::ClearFromGC(this as *const MemberBase_CompressedPointer);
    }
}

impl BasicMember_GCed_5bc5 {
    #[inline(always)]
    pub unsafe fn ClearFromGC(this: *const Self) {
        MemberBase_CompressedPointer::ClearFromGC(this as *const MemberBase_CompressedPointer);
    }
}

impl BasicMember_GCed_f324 {
    #[inline(always)]
    pub unsafe fn ClearFromGC(this: *const Self) {
        MemberBase_CompressedPointer::ClearFromGC(this as *const MemberBase_CompressedPointer);
    }
}

impl BasicMember_GCed_adc7 {
    #[inline(always)]
    pub unsafe fn ClearFromGC(this: *const Self) {
        MemberBase_CompressedPointer::ClearFromGC(this as *const MemberBase_CompressedPointer);
    }
}

impl BasicMember_GCed_53e2 {
    #[inline(always)]
    pub unsafe fn ClearFromGC(this: *const Self) {
        MemberBase_CompressedPointer::ClearFromGC(this as *const MemberBase_CompressedPointer);
    }
}

impl BasicMember_GCedMixin_b234 {
    #[inline(always)]
    pub unsafe fn ClearFromGC(this: *const Self) {
        MemberBase_CompressedPointer::ClearFromGC(this as *const MemberBase_CompressedPointer);
    }
}

impl BasicMember_3dfe {
    #[inline(always)]
    pub unsafe fn ClearFromGC(this: *const Self) {
        MemberBase_CompressedPointer::ClearFromGC(this as *const MemberBase_CompressedPointer);
    }
}

impl BasicMember_GCedWithMembers_3a38 {
    #[inline(always)]
    pub unsafe fn ClearFromGC(this: *const Self) {
        MemberBase_CompressedPointer::ClearFromGC(this as *const MemberBase_CompressedPointer);
    }
}

impl BasicMember_Mixin_4200 {
    #[inline(always)]
    pub unsafe fn ClearFromGC(this: *const Self) {
        MemberBase_CompressedPointer::ClearFromGC(this as *const MemberBase_CompressedPointer);
    }
}

impl BasicMember_b5a8 {
    #[inline(always)]
    pub unsafe fn ClearFromGC(this: *const Self) {
        MemberBase_CompressedPointer::ClearFromGC(this as *const MemberBase_CompressedPointer);
    }
}

impl BasicMember_SuperClass_223c {
    #[inline(always)]
    pub unsafe fn ClearFromGC(this: *const Self) {
        MemberBase_CompressedPointer::ClearFromGC(this as *const MemberBase_CompressedPointer);
    }
}

impl BasicMember_GCed_4522 {
    #[inline(always)]
    pub unsafe fn ClearFromGC(this: *const Self) {
        MemberBase_CompressedPointer::ClearFromGC(this as *const MemberBase_CompressedPointer);
    }
}

impl BasicMember_24a8 {
    #[inline(always)]
    pub unsafe fn GetFromGC(this: *const Self) -> *const GCedWithMembers { Self::Get(this) }
}

impl BasicMember_GCed_5bc5 {
    #[inline(always)]
    pub unsafe fn GetFromGC(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed {
        Self::Get(this)
    }
}

impl BasicMember_GCed_f324 {
    #[inline(always)]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed {
        Self::Get(this)
    }
}

impl BasicMember_GCed_adc7 {
    #[inline(always)]
    pub unsafe fn GetFromGC(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed {
        Self::Get(this)
    }
}

impl BasicMember_GCed_53e2 {
    #[inline(always)]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::visitor_unittest::GCed {
        Self::Get(this)
    }
}

impl BasicMember_GCedMixin_b234 {
    #[inline(always)]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCedMixin { Self::Get(this) }
}

impl BasicMember_3dfe {
    #[inline(always)]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCedWithInConstructionCallback { Self::Get(this) }
}

impl BasicMember_GCedWithMembers_3a38 {
    #[inline(always)]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCedWithMembers { Self::Get(this) }
}

impl BasicMember_Mixin_4200 {
    #[inline(always)]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Mixin { Self::Get(this) }
}

impl BasicMember_b5a8 {
    #[inline(always)]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut MixinWithInConstructionCallback { Self::Get(this) }
}

impl BasicMember_SuperClass_223c {
    #[inline(always)]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut SuperClass { Self::Get(this) }
}

impl BasicMember_GCed_4522 {
    #[inline(always)]
    pub unsafe fn GetFromGC(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed {
        Self::Get(this)
    }
}

// Member equality operators.
#[inline(always)]
pub unsafe fn op_eq_DerivedGCed_f26d(
    member1: *const BasicMember_DerivedGCed_3618,
    member2: *const BasicMember_DerivedMixin_78f8,
) -> bool {
    // Otherwise, check decompressed pointers.
    let p_ = BasicMember_DerivedGCed_3618::Get(member1);
    (if p_.is_null() { std::ptr::null_mut::<DerivedMixin>() } else { &raw mut (*p_).base_DerivedMixin })
        == BasicMember_DerivedMixin_78f8::Get(member2)
}

#[inline(always)]
pub unsafe fn op_eq_GCed_83f0(member1: *const BasicMember_GCed_990e, member2: *const BasicMember_GCed_990e) -> bool {
    // Check compressed pointers if types are the same.
    op_eq_CompressedPointer(
        BasicMember_GCed_990e::GetRawStorage(member1),
        BasicMember_GCed_990e::GetRawStorage(member2),
    )
}

#[inline(always)]
pub unsafe fn op_eq_GCed_96e9(member1: *const BasicMember_GCed_990e, member2: *const BasicMember_GCed_50b4) -> bool {
    // Check compressed pointers if types are the same.
    op_eq_CompressedPointer(
        BasicMember_GCed_990e::GetRawStorage(member1),
        BasicMember_GCed_50b4::GetRawStorage(member2),
    )
}

#[inline(always)]
pub unsafe fn op_eq_GCed_f12c(member1: *const BasicMember_GCed_990e, member2: *const BasicMember_GCed_4afd) -> bool {
    // Check compressed pointers if types are the same.
    op_eq_CompressedPointer(
        BasicMember_GCed_990e::GetRawStorage(member1),
        BasicMember_GCed_4afd::GetRawStorage(member2),
    )
}

#[inline(always)]
pub unsafe fn op_eq_GCed_66f9(member1: *const BasicMember_GCed_50b4, member2: *const BasicMember_GCed_990e) -> bool {
    // Check compressed pointers if types are the same.
    op_eq_CompressedPointer(
        BasicMember_GCed_50b4::GetRawStorage(member1),
        BasicMember_GCed_990e::GetRawStorage(member2),
    )
}

#[inline(always)]
pub unsafe fn op_eq_GCed_8276(member1: *const BasicMember_GCed_50b4, member2: *const BasicMember_GCed_50b4) -> bool {
    // Check compressed pointers if types are the same.
    op_eq_CompressedPointer(
        BasicMember_GCed_50b4::GetRawStorage(member1),
        BasicMember_GCed_50b4::GetRawStorage(member2),
    )
}

#[inline(always)]
pub unsafe fn op_eq_GCed_c6d0(member1: *const BasicMember_GCed_50b4, member2: *const BasicMember_GCed_4afd) -> bool {
    // Check compressed pointers if types are the same.
    op_eq_CompressedPointer(
        BasicMember_GCed_50b4::GetRawStorage(member1),
        BasicMember_GCed_4afd::GetRawStorage(member2),
    )
}

#[inline(always)]
pub unsafe fn op_eq_GCed_31bb(member1: *const BasicMember_GCed_4afd, member2: *const BasicMember_GCed_990e) -> bool {
    // Check compressed pointers if types are the same.
    op_eq_CompressedPointer(
        BasicMember_GCed_4afd::GetRawStorage(member1),
        BasicMember_GCed_990e::GetRawStorage(member2),
    )
}

#[inline(always)]
pub unsafe fn op_eq_GCed_27a0(member1: *const BasicMember_GCed_4afd, member2: *const BasicMember_GCed_50b4) -> bool {
    // Check compressed pointers if types are the same.
    op_eq_CompressedPointer(
        BasicMember_GCed_4afd::GetRawStorage(member1),
        BasicMember_GCed_50b4::GetRawStorage(member2),
    )
}

#[inline(always)]
pub unsafe fn op_eq_GCed_6150(member1: *const BasicMember_GCed_4afd, member2: *const BasicMember_GCed_4afd) -> bool {
    // Check compressed pointers if types are the same.
    op_eq_CompressedPointer(
        BasicMember_GCed_4afd::GetRawStorage(member1),
        BasicMember_GCed_4afd::GetRawStorage(member2),
    )
}

#[inline(always)]
pub unsafe fn op_ne_DerivedGCed_c073(
    member1: *const BasicMember_DerivedGCed_3618,
    member2: *const BasicMember_DerivedMixin_78f8,
) -> bool {
    !op_eq_DerivedGCed_f26d(member1, member2)
}

#[inline(always)]
pub unsafe fn op_ne_GCed_1ce4(member1: *const BasicMember_GCed_990e, member2: *const BasicMember_GCed_990e) -> bool {
    !op_eq_GCed_83f0(member1, member2)
}

#[inline(always)]
pub unsafe fn op_ne_GCed_4823(member1: *const BasicMember_GCed_990e, member2: *const BasicMember_GCed_50b4) -> bool {
    !op_eq_GCed_96e9(member1, member2)
}

#[inline(always)]
pub unsafe fn op_ne_GCed_1cef(member1: *const BasicMember_GCed_990e, member2: *const BasicMember_GCed_4afd) -> bool {
    !op_eq_GCed_f12c(member1, member2)
}

#[inline(always)]
pub unsafe fn op_ne_GCed_018f(member1: *const BasicMember_GCed_50b4, member2: *const BasicMember_GCed_990e) -> bool {
    !op_eq_GCed_66f9(member1, member2)
}

#[inline(always)]
pub unsafe fn op_ne_GCed_3931(member1: *const BasicMember_GCed_50b4, member2: *const BasicMember_GCed_50b4) -> bool {
    !op_eq_GCed_8276(member1, member2)
}

#[inline(always)]
pub unsafe fn op_ne_GCed_2cce(member1: *const BasicMember_GCed_50b4, member2: *const BasicMember_GCed_4afd) -> bool {
    !op_eq_GCed_c6d0(member1, member2)
}

#[inline(always)]
pub unsafe fn op_ne_GCed_e64c(member1: *const BasicMember_GCed_4afd, member2: *const BasicMember_GCed_990e) -> bool {
    !op_eq_GCed_31bb(member1, member2)
}

#[inline(always)]
pub unsafe fn op_ne_GCed_a395(member1: *const BasicMember_GCed_4afd, member2: *const BasicMember_GCed_50b4) -> bool {
    !op_eq_GCed_27a0(member1, member2)
}

#[inline(always)]
pub unsafe fn op_ne_GCed_91cb(member1: *const BasicMember_GCed_4afd, member2: *const BasicMember_GCed_4afd) -> bool {
    !op_eq_GCed_6150(member1, member2)
}

// Equality with raw pointers.
#[inline(always)]
pub unsafe fn op_eq_CompactableGCed_c2e9(
    member: *const BasicMember_CompactableGCed_9dbc,
    raw: *mut CompactableGCed,
) -> bool {
    // Never allow comparison with erased pointers.
    // Check compressed pointers if types are the same.
    op_eq(BasicMember_CompactableGCed_9dbc::GetRawStorage(member), RawPointer::new_void_ptr(raw as *const rt::c_void))
}

#[inline(always)]
pub unsafe fn op_eq_DerivedGCed_91b8(member: *const BasicMember_DerivedGCed_3618, raw: *mut DerivedGCed) -> bool {
    // Never allow comparison with erased pointers.
    // Check compressed pointers if types are the same.
    op_eq_CompressedPointer(
        BasicMember_DerivedGCed_3618::GetRawStorage(member),
        CompressedPointer::new_void_ptr(raw as *const rt::c_void),
    )
}

#[inline(always)]
pub unsafe fn op_eq_DerivedMixin_186c(member: *const BasicMember_DerivedMixin_78f8, raw: *mut DerivedGCed) -> bool {
    // Never allow comparison with erased pointers.
    // Cast the raw pointer to T, which may adjust the pointer.
    op_eq_CompressedPointer(
        BasicMember_DerivedMixin_78f8::GetRawStorage(member),
        CompressedPointer::new_void_ptr(if raw.is_null() {
            std::ptr::null_mut::<DerivedMixin>()
        } else {
            &raw mut (*raw).base_DerivedMixin
        } as *const rt::c_void),
    )
}

#[inline(always)]
pub unsafe fn op_eq_GCed_0eb9(member: *const BasicMember_GCed_990e, raw: *mut GCed) -> bool {
    // Never allow comparison with erased pointers.
    // Check compressed pointers if types are the same.
    op_eq_CompressedPointer(
        BasicMember_GCed_990e::GetRawStorage(member),
        CompressedPointer::new_void_ptr(raw as *const rt::c_void),
    )
}

#[inline(always)]
pub unsafe fn op_eq_GCed_a9de(member: *const BasicMember_GCed_50b4, raw: *const GCed) -> bool {
    // Never allow comparison with erased pointers.
    // Check compressed pointers if types are the same.
    op_eq_CompressedPointer(
        BasicMember_GCed_50b4::GetRawStorage(member),
        CompressedPointer::new_void_ptr(raw as *const rt::c_void),
    )
}

#[inline(always)]
pub unsafe fn op_eq_GCed_bd47(member: *const BasicMember_GCed_50b4, raw: *mut GCed) -> bool {
    // Never allow comparison with erased pointers.
    // Check compressed pointers if types are the same.
    op_eq_CompressedPointer(
        BasicMember_GCed_50b4::GetRawStorage(member),
        CompressedPointer::new_void_ptr(raw as *const rt::c_void),
    )
}

#[inline(always)]
pub unsafe fn op_eq_GCed_8da3(member: *const BasicMember_GCed_4afd, raw: *mut GCed) -> bool {
    // Never allow comparison with erased pointers.
    // Check compressed pointers if types are the same.
    op_eq_CompressedPointer(
        BasicMember_GCed_4afd::GetRawStorage(member),
        CompressedPointer::new_void_ptr(raw as *const rt::c_void),
    )
}

#[inline(always)]
pub unsafe fn op_ne_DerivedGCed_1840(member: *const BasicMember_DerivedGCed_3618, raw: *mut DerivedGCed) -> bool {
    !op_eq_DerivedGCed_91b8(member, raw)
}

#[inline(always)]
pub unsafe fn op_ne_DerivedMixin_4764(member: *const BasicMember_DerivedMixin_78f8, raw: *mut DerivedGCed) -> bool {
    !op_eq_DerivedMixin_186c(member, raw)
}

#[inline(always)]
pub unsafe fn op_ne_GCed_5a35(member: *const BasicMember_GCed_990e, raw: *mut GCed) -> bool {
    !op_eq_GCed_0eb9(member, raw)
}

#[inline(always)]
pub unsafe fn op_ne_GCed_b2df(member: *const BasicMember_GCed_50b4, raw: *mut GCed) -> bool {
    !op_eq_GCed_bd47(member, raw)
}

#[inline(always)]
pub unsafe fn op_ne_GCed_060a(member: *const BasicMember_GCed_4afd, raw: *mut GCed) -> bool {
    !op_eq_GCed_8da3(member, raw)
}

#[inline(always)]
pub unsafe fn op_eq_CompactableGCed_e623(
    raw: *mut CompactableGCed,
    member: *const BasicMember_CompactableGCed_9dbc,
) -> bool {
    op_eq_CompactableGCed_c2e9(member, raw)
}

#[inline(always)]
pub unsafe fn op_ne_CompactableGCed_3237(
    raw: *mut CompactableGCed,
    member: *const BasicMember_CompactableGCed_9dbc,
) -> bool {
    !op_eq_CompactableGCed_e623(raw, member)
}

// Equality with sentinel.
#[inline(always)]
pub unsafe fn op_eq_GCed_8779(member: *const MemberWithCustomBarrier, p2: SentinelPointer) -> bool {
    MemberWithCustomBarrier::GetRawStorage(member).IsSentinel()
}

#[inline(always)]
pub unsafe fn op_eq_GCed_8c60(s: SentinelPointer, member: *const MemberWithCustomBarrier) -> bool {
    op_eq_GCed_8779(member, s)
}
