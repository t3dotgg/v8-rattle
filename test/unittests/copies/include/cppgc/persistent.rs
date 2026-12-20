// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/persistent.h

use crate::include::cppgc::internal::persistent_node::{PersistentNode, PersistentRegion};
use crate::include::cppgc::internal::pointer_policies::{KeepLocationPolicy, StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::persistent::{BasicPersistent_MicrotaskQueue_8722, PersistentBase};
use crate::include::cppgc::sentinel_pointer::{SentinelPointer, kSentinelPointer};
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::source_location;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::test_::unittests::copies::include::cppgc::member::{
    BasicMember_GCed_1d24, BasicMember_GCed_2600, BasicMember_GCed_d180,
};
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_ddb3f, __Cr_source_location___impl_value_e8fb9,
};
use crate::test_::unittests::heap::cppgc::allocation_unittest::{LargeSampledObject, MovableSampledHolder};
use crate::test_::unittests::heap::cppgc::compactor_unittest::{
    CompactableHolder_1, CompactableHolder_10, CompactableHolder_3,
};
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    GCedHolder_ConcurrentlyTraceable, GCedHolder_GCed, GCedHolder_GCedWithCallback, GCedHolder_Mixin,
    GCedHolder_NotConcurrentlyTraceable, WeakTableHolder,
};
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{
    EphemeronHolder, EphemeronHolderForKeyWithCallback, EphemeronHolderWithMixins,
};
use crate::test_::unittests::heap::cppgc::heap_page_unittest::{GCed_131072, GCed_8};
use crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed_1;
use crate::test_::unittests::heap::cppgc::heap_unittest::{
    Cloner_CrossThreadPersistent, Cloner_Persistent, Cloner_WeakCrossThreadPersistent, Cloner_WeakPersistent, Foo,
};
use crate::test_::unittests::heap::cppgc::marker_unittest::{Holder, ObjectWithEphemeronPair};
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::Holder_GCedWithCallbackAndChild;
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithInConstructionCallback, Mixin, MixinWithInConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::member_unittest::{DerivedGCed, GCedWithConstWeakMember, GCedWithMembers};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCedWithCustomWeakCallback, GCedWithInlinedArray_Large, GCedWithInlinedArray_Small, InConstructionWithYoungRef_0,
    InConstructionWithYoungRef_1, Large, NestedInConstructionWithYoungRef_0, SimpleGCed_16, Small,
};
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{
    Child, DestructionCounter, GCed, Parent, TraceCounter,
};
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{GCedWithMixin, LinkedNode};
use crate::test_::unittests::heap::cppgc::sweeper_unittest::{GCed_240, GCed_256};
use crate::test_::unittests::heap::cppgc::workloads_unittest::{DynamicallySizedObject, PointsBack, SubClass, SuperClass};
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    BaseWithoutName, CompactableGCed, CompactableHolder, EphemeronContainer, EphemeronKey, ExternalDataWithJSRef,
    GCedWithCppHeapExternalJSRef, GCedWithDynamicName, GCedWithJSRef, GCedWithWeakMember, WrappedContext,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{GCedWithHeapRef, Wrappable, WrappedData};

// The basic class from which all Persistent classes are generated.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_const_GCed_989e {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_const_GCed_989e {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_const_GCed_989e) { BasicPersistent_const_GCed_989e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_const_GCed_WeakPersistentPolicy {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_const_GCed_WeakPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_const_GCed_WeakPersistentPolicy) {
        BasicPersistent_const_GCed_WeakPersistentPolicy::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_e05b {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_e05b {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_e05b) { BasicPersistent_e05b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_91fa {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_91fa {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_91fa) { BasicPersistent_91fa::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_Child_StrongPersistentPolicy {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_Child_StrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_Child_StrongPersistentPolicy) {
        BasicPersistent_Child_StrongPersistentPolicy::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_Child_WeakPersistentPolicy {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_Child_WeakPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_Child_WeakPersistentPolicy) {
        BasicPersistent_Child_WeakPersistentPolicy::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_a45b {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_a45b {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_a45b) { BasicPersistent_a45b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_3db1 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_3db1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_3db1) { BasicPersistent_3db1::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_35e6 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_35e6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_35e6) { BasicPersistent_35e6::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_446d {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_446d {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_446d) { BasicPersistent_446d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_f589 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_f589 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_f589) { BasicPersistent_f589::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_3820 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_3820 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_3820) { BasicPersistent_3820::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_7c3f {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_7c3f {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_7c3f) { BasicPersistent_7c3f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_73b6 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_73b6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_73b6) { BasicPersistent_73b6::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_DerivedGCed_56c6 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_DerivedGCed_4903 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_DerivedGCed_56c6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_DerivedGCed_56c6) { BasicPersistent_DerivedGCed_56c6::dtor(this) }
}

impl rt::Destroy for BasicPersistent_DerivedGCed_4903 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_DerivedGCed_4903) { BasicPersistent_DerivedGCed_4903::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23 {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23) {
        internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23::dtor(this)
    }
}

impl rt::Destroy for internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3) {
        internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_e4eb {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_e4eb {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_e4eb) { BasicPersistent_e4eb::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_6970 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_6970 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_6970) { BasicPersistent_6970::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_2344 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_2344 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_2344) { BasicPersistent_2344::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_EphemeronHolder_4d65 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_EphemeronHolder_4d65 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_EphemeronHolder_4d65) {
        BasicPersistent_EphemeronHolder_4d65::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_b2ac {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_b2ac {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_b2ac) { BasicPersistent_b2ac::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_b494 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_b494 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_b494) { BasicPersistent_b494::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_Foo_StrongPersistentPolicy {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_Foo_StrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_Foo_StrongPersistentPolicy) {
        BasicPersistent_Foo_StrongPersistentPolicy::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BasicPersistent_GCed_StrongPersistentPolicy_28026 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BasicPersistent_GCed_StrongPersistentPolicy_67feb {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BasicPersistent_GCed_StrongPersistentPolicy_ca67a {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BasicPersistent_GCed_StrongPersistentPolicy_68501 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BasicPersistent_GCed_StrongPersistentPolicy_57466 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BasicPersistent_GCed_StrongPersistentPolicy_4422b {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4) {
        internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4::dtor(this)
    }
}

impl rt::Destroy for internal_BasicPersistent_GCed_StrongPersistentPolicy_28026 {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_28026) {
        internal_BasicPersistent_GCed_StrongPersistentPolicy_28026::dtor(this)
    }
}

impl rt::Destroy for internal_BasicPersistent_GCed_StrongPersistentPolicy_67feb {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_67feb) {
        internal_BasicPersistent_GCed_StrongPersistentPolicy_67feb::dtor(this)
    }
}

impl rt::Destroy for internal_BasicPersistent_GCed_StrongPersistentPolicy_ca67a {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_ca67a) {
        internal_BasicPersistent_GCed_StrongPersistentPolicy_ca67a::dtor(this)
    }
}

impl rt::Destroy for internal_BasicPersistent_GCed_StrongPersistentPolicy_68501 {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_68501) {
        internal_BasicPersistent_GCed_StrongPersistentPolicy_68501::dtor(this)
    }
}

impl rt::Destroy for internal_BasicPersistent_GCed_StrongPersistentPolicy_57466 {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_57466) {
        internal_BasicPersistent_GCed_StrongPersistentPolicy_57466::dtor(this)
    }
}

impl rt::Destroy for internal_BasicPersistent_GCed_StrongPersistentPolicy_4422b {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_4422b) {
        internal_BasicPersistent_GCed_StrongPersistentPolicy_4422b::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8) {
        internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8::dtor(this)
    }
}

impl rt::Destroy for internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3) {
        internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3::dtor(this)
    }
}

impl rt::Destroy for internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba) {
        internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba::dtor(this)
    }
}

impl rt::Destroy for internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9) {
        internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9::dtor(this)
    }
}

impl rt::Destroy for internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878 {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878) {
        internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_GCed_131072_161b {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_GCed_1_StrongPersistentPolicy {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_GCed_1_StrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_GCed_1_StrongPersistentPolicy) {
        BasicPersistent_GCed_1_StrongPersistentPolicy::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_GCed_240_StrongPersistentPolicy {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_GCed_240_StrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_GCed_240_StrongPersistentPolicy) {
        BasicPersistent_GCed_240_StrongPersistentPolicy::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_GCed_256_StrongPersistentPolicy {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_GCed_256_StrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_GCed_256_StrongPersistentPolicy) {
        BasicPersistent_GCed_256_StrongPersistentPolicy::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_GCed_8_StrongPersistentPolicy {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_9da4 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_9da4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_9da4) { BasicPersistent_9da4::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_GCedHolder_GCed_7fe2 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_GCedHolder_GCed_7fe2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_GCedHolder_GCed_7fe2) {
        BasicPersistent_GCedHolder_GCed_7fe2::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_1e16 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_1e16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_1e16) { BasicPersistent_1e16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_GCedHolder_Mixin_1b77 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_GCedHolder_Mixin_1b77 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_GCedHolder_Mixin_1b77) {
        BasicPersistent_GCedHolder_Mixin_1b77::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_7b03 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_7b03 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_7b03) { BasicPersistent_7b03::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_84ec {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_84ec {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_84ec) { BasicPersistent_84ec::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_7fe2 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_7fe2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_7fe2) { BasicPersistent_7fe2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_fa03 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_fa03 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_fa03) { BasicPersistent_fa03::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_f07d {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_f07d {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_f07d) { BasicPersistent_f07d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_b189 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_b189 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_b189) { BasicPersistent_b189::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_GCedWithMembers_6f83 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_GCedWithMembers_6f83 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_GCedWithMembers_6f83) {
        BasicPersistent_GCedWithMembers_6f83::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_GCedWithMixin_729c {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_GCedWithMixin_729c {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_GCedWithMixin_729c) { BasicPersistent_GCedWithMixin_729c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_Holder_StrongPersistentPolicy {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_Holder_StrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_Holder_StrongPersistentPolicy) {
        BasicPersistent_Holder_StrongPersistentPolicy::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_39aa {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_39aa {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_39aa) { BasicPersistent_39aa::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_3387 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_3387 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_3387) { BasicPersistent_3387::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_aa38 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_aa38 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_aa38) { BasicPersistent_aa38::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_IncompleteType_c5a8 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_IncompleteType_c5a8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_IncompleteType_c5a8) {
        BasicPersistent_IncompleteType_c5a8::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_IncompleteType_ff76 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_IncompleteType_ff76 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_IncompleteType_ff76) {
        BasicPersistent_IncompleteType_ff76::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_d534 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_d534 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_d534) { BasicPersistent_d534::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_LinkedNode_5302 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_LinkedNode_5302 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_LinkedNode_5302) { BasicPersistent_LinkedNode_5302::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_Mixin_StrongPersistentPolicy {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_Mixin_StrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_Mixin_StrongPersistentPolicy) {
        BasicPersistent_Mixin_StrongPersistentPolicy::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_Mixin_WeakPersistentPolicy {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_Mixin_WeakPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_Mixin_WeakPersistentPolicy) {
        BasicPersistent_Mixin_WeakPersistentPolicy::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_a65b {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_a65b {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_a65b) { BasicPersistent_a65b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_462b {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_462b {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_462b) { BasicPersistent_462b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_bc18 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_bc18 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_bc18) { BasicPersistent_bc18::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_Parent_StrongPersistentPolicy {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_Parent_StrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_Parent_StrongPersistentPolicy) {
        BasicPersistent_Parent_StrongPersistentPolicy::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_Parent_WeakPersistentPolicy {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_Parent_WeakPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_Parent_WeakPersistentPolicy) {
        BasicPersistent_Parent_WeakPersistentPolicy::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_PointsBack_6ce3 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_PointsBack_6ce3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_PointsBack_6ce3) { BasicPersistent_PointsBack_6ce3::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_Large_StrongPersistentPolicy {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_Large_StrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_Large_StrongPersistentPolicy) {
        BasicPersistent_Large_StrongPersistentPolicy::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_SimpleGCed_16_0d75 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_SimpleGCed_16_0d75 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_SimpleGCed_16_0d75) { BasicPersistent_SimpleGCed_16_0d75::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_Small_StrongPersistentPolicy {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_Small_StrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_Small_StrongPersistentPolicy) {
        BasicPersistent_Small_StrongPersistentPolicy::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_SubClass_StrongPersistentPolicy {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_SubClass_StrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_SubClass_StrongPersistentPolicy) {
        BasicPersistent_SubClass_StrongPersistentPolicy::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_SuperClass_5a92 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_SuperClass_5a92 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_SuperClass_5a92) { BasicPersistent_SuperClass_5a92::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_TraceCounter_4fe7 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_TraceCounter_4fe7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_TraceCounter_4fe7) { BasicPersistent_TraceCounter_4fe7::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_TraceCounter_c6bd {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_TraceCounter_c6bd {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_TraceCounter_c6bd) { BasicPersistent_TraceCounter_c6bd::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_WeakTableHolder_6fd6 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_WeakTableHolder_6fd6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_WeakTableHolder_6fd6) {
        BasicPersistent_WeakTableHolder_6fd6::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_BaseWithoutName_a2f0 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_BaseWithoutName_a2f0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_BaseWithoutName_a2f0) {
        BasicPersistent_BaseWithoutName_a2f0::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_9dcb {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_9dcb {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_9dcb) { BasicPersistent_9dcb::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BasicPersistent_GCed_StrongPersistentPolicy_1b139 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for internal_BasicPersistent_GCed_StrongPersistentPolicy_1b139 {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_1b139) {
        internal_BasicPersistent_GCed_StrongPersistentPolicy_1b139::dtor(this)
    }
}

impl rt::Destroy for internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d) {
        internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_0f8f {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_0f8f {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_0f8f) { BasicPersistent_0f8f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_4efd {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_4efd {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_4efd) { BasicPersistent_4efd::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_GCedWithHeapRef_721a {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_GCedWithHeapRef_721a {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_GCedWithHeapRef_721a) {
        BasicPersistent_GCedWithHeapRef_721a::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_GCedWithJSRef_5612 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_GCedWithJSRef_5612 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_GCedWithJSRef_5612) { BasicPersistent_GCedWithJSRef_5612::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BasicPersistent_Wrappable_StrongPersistentPolicy_e766a {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_BasicPersistent_Wrappable_StrongPersistentPolicy_4e6da {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for internal_BasicPersistent_Wrappable_StrongPersistentPolicy_e766a {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_BasicPersistent_Wrappable_StrongPersistentPolicy_e766a) {
        internal_BasicPersistent_Wrappable_StrongPersistentPolicy_e766a::dtor(this)
    }
}

impl rt::Destroy for internal_BasicPersistent_Wrappable_StrongPersistentPolicy_4e6da {
    #[inline(always)]
    unsafe fn destroy(this: *mut internal_BasicPersistent_Wrappable_StrongPersistentPolicy_4e6da) {
        internal_BasicPersistent_Wrappable_StrongPersistentPolicy_4e6da::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_Wrappable_WeakPersistentPolicy {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_Wrappable_WeakPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_Wrappable_WeakPersistentPolicy) {
        BasicPersistent_Wrappable_WeakPersistentPolicy::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_WrappedContext_97fb {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_WrappedContext_97fb {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_WrappedContext_97fb) {
        BasicPersistent_WrappedContext_97fb::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_WrappedData_b8a8 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_WrappedData_b8a8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_WrappedData_b8a8) { BasicPersistent_WrappedData_b8a8::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_CompactableGCed_4370 {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_CompactableGCed_4370 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_CompactableGCed_4370) {
        BasicPersistent_CompactableGCed_4370::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_397c {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_397c {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_397c) { BasicPersistent_397c::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_60cd {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_60cd {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_60cd) { BasicPersistent_60cd::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_EphemeronKey_9f7d {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BasicPersistent_9d2d {
    pub base_PersistentBase: PersistentBase,
    pub base_KeepLocationPolicy: KeepLocationPolicy,
}

impl rt::Destroy for BasicPersistent_9d2d {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_9d2d) { BasicPersistent_9d2d::dtor(this) }
}

impl rt::Destroy for BasicPersistent_MicrotaskQueue_8722 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_MicrotaskQueue_8722) {
        BasicPersistent_MicrotaskQueue_8722::dtor(this)
    }
}

impl BasicPersistent_Child_StrongPersistentPolicy {
    // Null-state/sentinel constructors.
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicPersistent_Child_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicPersistent_a45b {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicPersistent_35e6 {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicPersistent_6970 {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicPersistent_b2ac {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicPersistent_GCed_131072_161b {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicPersistent_GCed_8_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicPersistent_IncompleteType_c5a8 {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicPersistent_IncompleteType_ff76 {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl internal_BasicPersistent_Wrappable_StrongPersistentPolicy_e766a {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicPersistent_Wrappable_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicPersistent_WrappedData_b8a8 {
    #[inline]
    pub unsafe fn new(loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void, loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn new_mutrtcvoid(p1: *mut rt::c_void, loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new(),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    #[inline]
    pub unsafe fn new_SentinelPointer(s: SentinelPointer, loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new_void_ptr(s.to_void_ptr_const_void()),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn new_SentinelPointer(s: SentinelPointer, loc: SourceLocation) -> Self {
        Self {
            base_PersistentBase: PersistentBase::new_void_ptr(s.to_void_ptr_const_void()),
            base_KeepLocationPolicy: KeepLocationPolicy::new_SourceLocation(loc),
        }
    }
}

impl BasicPersistent_const_GCed_989e {
    // Raw value constructors.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *const GCed, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_const_GCed_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *const GCed, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_e05b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *const GCedWithMembers, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_91fa {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut MovableSampledHolder, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_Child_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Child, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_Child_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Child, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_a45b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Cloner_Persistent, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_3db1 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Cloner_WeakPersistent, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_446d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Cloner_CrossThreadPersistent, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_f589 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Cloner_WeakCrossThreadPersistent, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_3820 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut CompactableHolder_10, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_7c3f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut CompactableHolder_1, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_73b6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut CompactableHolder_3, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_DerivedGCed_56c6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut DerivedGCed, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_DerivedGCed_4903 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed,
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
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut DerivedGCed, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed,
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_e4eb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut DestructionCounter, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_2344 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut DynamicallySizedObject, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_EphemeronHolder_4d65 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut EphemeronHolder, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_b494 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut EphemeronHolderWithMixins, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_Foo_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Foo, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCed, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_28026 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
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
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_67feb {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed,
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
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_ca67a {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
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
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_68501 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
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
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_57466 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::member_unittest::GCed,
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
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_4422b {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed,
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
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::member_unittest::GCed,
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed,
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCed, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::testing_unittest::GCed,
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_GCed_1_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCed_1, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_GCed_240_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCed_240, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_GCed_256_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCed_256, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_9da4 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedHolder_ConcurrentlyTraceable, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_GCedHolder_GCed_7fe2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedHolder_GCed, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_1e16 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedHolder_GCedWithCallback, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_GCedHolder_Mixin_1b77 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedHolder_Mixin, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_7b03 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedHolder_NotConcurrentlyTraceable, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_84ec {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedWithConstWeakMember, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_7fe2 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedWithCustomWeakCallback, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_fa03 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedWithInConstructionCallback, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_f07d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedWithInlinedArray_Large, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_b189 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedWithInlinedArray_Small, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_GCedWithMembers_6f83 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedWithMembers, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_GCedWithMixin_729c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedWithMixin, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_Holder_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Holder, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_39aa {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Holder_GCedWithCallbackAndChild, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_3387 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut InConstructionWithYoungRef_1, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_aa38 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut InConstructionWithYoungRef_0, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_d534 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut LargeSampledObject, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_LinkedNode_5302 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut LinkedNode, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_Mixin_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Mixin, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_Mixin_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Mixin, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_a65b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut MixinWithInConstructionCallback, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_462b {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut NestedInConstructionWithYoungRef_0, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_bc18 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut ObjectWithEphemeronPair, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_Parent_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Parent, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_Parent_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Parent, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_PointsBack_6ce3 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut PointsBack, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_Large_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Large, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_SimpleGCed_16_0d75 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut SimpleGCed_16, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_Small_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Small, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_SubClass_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut SubClass, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_SuperClass_5a92 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut SuperClass, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_TraceCounter_4fe7 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut TraceCounter, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_TraceCounter_c6bd {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut TraceCounter, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_WeakTableHolder_6fd6 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut WeakTableHolder, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_BaseWithoutName_a2f0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut BaseWithoutName, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_9dcb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut ExternalDataWithJSRef, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_1b139 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed,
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
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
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
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_0f8f {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedWithCppHeapExternalJSRef, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_4efd {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedWithDynamicName, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_GCedWithHeapRef_721a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedWithHeapRef, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_GCedWithJSRef_5612 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedWithJSRef, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_Wrappable_StrongPersistentPolicy_e766a {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Wrappable, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_Wrappable_StrongPersistentPolicy_4e6da {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable,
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
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_Wrappable_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut Wrappable, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_WrappedContext_97fb {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut WrappedContext, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_CompactableGCed_4370 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut CompactableGCed, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_397c {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut CompactableHolder, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_60cd {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut EphemeronContainer, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_EphemeronKey_9f7d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut EphemeronKey, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_9d2d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut GCedWithWeakMember, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_MicrotaskQueue_8722 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, raw: *mut MicrotaskQueue, loc: SourceLocation) {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    #[inline]
    pub unsafe fn ctor_GCed_ref(this: *mut Self, raw: *mut GCed, loc: SourceLocation) { Self::ctor(this, raw, loc); }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_ca67a {
    #[inline]
    pub unsafe fn ctor_GCed_ref(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
        loc: SourceLocation,
    ) {
        Self::ctor(this, raw, loc);
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn ctor_GCed_ref(this: *mut Self, raw: *mut GCed, loc: SourceLocation) { Self::ctor(this, raw, loc); }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    // Copy ctor.
    #[inline]
    pub unsafe fn internal_ctor_BasicPersistent_GCed_StrongPersistentPolicy_ref_4b25a(
        this: *mut Self,
        other: *const Self,
        loc: SourceLocation,
    ) {
        Self::ctor(this, Self::Get(other), loc);
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn internal_ctor_BasicPersistent_GCed_WeakPersistentPolicy_ref_S_2a7c0(
        this: *mut Self,
        other: *const Self,
        loc: SourceLocation,
    ) {
        Self::ctor(this, Self::Get(other), loc);
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    // Heterogeneous ctor.
    #[inline]
    pub unsafe fn ctor_DerivedGCed_e704(
        this: *mut Self,
        other: *const BasicPersistent_DerivedGCed_4903,
        loc: SourceLocation,
    ) {
        Self::ctor(this, BasicPersistent_DerivedGCed_4903::Get(other) as *mut GCed, loc);
    }

    #[inline]
    pub unsafe fn ctor_DerivedGCed_1698(
        this: *mut Self,
        other: *const internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3,
        loc: SourceLocation,
    ) {
        Self::ctor(this, internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3::Get(other) as *mut GCed, loc);
    }

    #[inline]
    pub unsafe fn ctor_GCed_a2c3(
        this: *mut Self,
        other: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
        loc: SourceLocation,
    ) {
        Self::ctor(this, internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9::Get(other), loc);
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn ctor_DerivedGCed_6e64(
        this: *mut Self,
        other: *const BasicPersistent_DerivedGCed_4903,
        loc: SourceLocation,
    ) {
        Self::ctor(this, BasicPersistent_DerivedGCed_4903::Get(other) as *mut GCed, loc);
    }

    #[inline]
    pub unsafe fn ctor_DerivedGCed_bd6e(
        this: *mut Self,
        other: *const internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3,
        loc: SourceLocation,
    ) {
        Self::ctor(this, internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3::Get(other) as *mut GCed, loc);
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3 {
    #[inline]
    pub unsafe fn ctor_GCed_2f9e(
        this: *mut Self,
        other: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_28026,
        loc: SourceLocation,
    ) {
        Self::ctor(this, internal_BasicPersistent_GCed_StrongPersistentPolicy_28026::Get(other), loc);
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn ctor_GCed_c6ed(
        this: *mut Self,
        other: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
        loc: SourceLocation,
    ) {
        Self::ctor(this, internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4::Get(other), loc);
    }
}

impl BasicPersistent_Parent_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn ctor_Child_62c4(
        this: *mut Self,
        other: *const BasicPersistent_Child_StrongPersistentPolicy,
        loc: SourceLocation,
    ) {
        Self::ctor(this, BasicPersistent_Child_StrongPersistentPolicy::Get(other) as *mut Parent, loc);
    }
}

impl BasicPersistent_Parent_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn ctor_Child_eec9(
        this: *mut Self,
        other: *const BasicPersistent_Child_WeakPersistentPolicy,
        loc: SourceLocation,
    ) {
        Self::ctor(this, BasicPersistent_Child_WeakPersistentPolicy::Get(other) as *mut Parent, loc);
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    // Move ctor. The heterogeneous move ctor is not supported since e.g.
    // persistent can't reuse persistent node from weak persistent.
    #[inline]
    pub unsafe fn internal_ctor_BasicPersistent_GCed_StrongPersistentPolicy_ref_e9cfa(
        this: *mut Self,
        other: *mut Self,
        loc: SourceLocation,
    ) {
        *(this as *mut PersistentBase) = (*other).base_PersistentBase;
        (*this).base_KeepLocationPolicy = (*other).base_KeepLocationPolicy;
        if !Self::IsValid(this) {
            return;
        }
        PersistentNode::UpdateOwner(PersistentBase::GetNode(this as *const PersistentBase), this as *mut rt::c_void);
        PersistentBase::SetValue(other as *mut PersistentBase, std::ptr::null::<rt::c_void>());
        PersistentBase::SetNode(other as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn internal_ctor_BasicPersistent_GCed_WeakPersistentPolicy_ref_S_4f675(
        this: *mut Self,
        other: *mut Self,
        loc: SourceLocation,
    ) {
        *(this as *mut PersistentBase) = (*other).base_PersistentBase;
        (*this).base_KeepLocationPolicy = (*other).base_KeepLocationPolicy;
        if !Self::IsValid(this) {
            return;
        }
        PersistentNode::UpdateOwner(PersistentBase::GetNode(this as *const PersistentBase), this as *mut rt::c_void);
        PersistentBase::SetValue(other as *mut PersistentBase, std::ptr::null::<rt::c_void>());
        PersistentBase::SetNode(other as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
    }
}

impl BasicPersistent_GCed_240_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn ctor_BasicPersistent_GCed_240_StrongPersistentPolicy_ref(
        this: *mut Self,
        other: *mut Self,
        loc: SourceLocation,
    ) {
        *(this as *mut PersistentBase) = (*other).base_PersistentBase;
        (*this).base_KeepLocationPolicy = (*other).base_KeepLocationPolicy;
        if !Self::IsValid(this) {
            return;
        }
        PersistentNode::UpdateOwner(PersistentBase::GetNode(this as *const PersistentBase), this as *mut rt::c_void);
        PersistentBase::SetValue(other as *mut PersistentBase, std::ptr::null::<rt::c_void>());
        PersistentBase::SetNode(other as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
    }
}

impl BasicPersistent_Wrappable_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn ctor_BasicPersistent_Wrappable_WeakPersistentPolicy_ref(
        this: *mut Self,
        other: *mut Self,
        loc: SourceLocation,
    ) {
        *(this as *mut PersistentBase) = (*other).base_PersistentBase;
        (*this).base_KeepLocationPolicy = (*other).base_KeepLocationPolicy;
        if !Self::IsValid(this) {
            return;
        }
        PersistentNode::UpdateOwner(PersistentBase::GetNode(this as *const PersistentBase), this as *mut rt::c_void);
        PersistentBase::SetValue(other as *mut PersistentBase, std::ptr::null::<rt::c_void>());
        PersistentBase::SetNode(other as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
    }
}

impl BasicPersistent_EphemeronKey_9f7d {
    #[inline]
    pub unsafe fn ctor_BasicPersistent_EphemeronKey_9f7d_ref(this: *mut Self, other: *mut Self, loc: SourceLocation) {
        *(this as *mut PersistentBase) = (*other).base_PersistentBase;
        (*this).base_KeepLocationPolicy = (*other).base_KeepLocationPolicy;
        if !Self::IsValid(this) {
            return;
        }
        PersistentNode::UpdateOwner(PersistentBase::GetNode(this as *const PersistentBase), this as *mut rt::c_void);
        PersistentBase::SetValue(other as *mut PersistentBase, std::ptr::null::<rt::c_void>());
        PersistentBase::SetNode(other as *mut PersistentBase, std::ptr::null_mut::<PersistentNode>());
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    // Constructor from member.
    #[inline]
    pub unsafe fn ctor_GCed_8b76(this: *mut Self, member: *const BasicMember_GCed_2600, loc: SourceLocation) {
        Self::ctor(this, BasicMember_GCed_2600::Get(member), loc);
    }

    #[inline]
    pub unsafe fn ctor_GCed_35f9(this: *mut Self, member: *const BasicMember_GCed_1d24, loc: SourceLocation) {
        Self::ctor(this, BasicMember_GCed_1d24::Get(member), loc);
    }

    #[inline]
    pub unsafe fn ctor_GCed_6720(this: *mut Self, member: *const BasicMember_GCed_d180, loc: SourceLocation) {
        Self::ctor(this, BasicMember_GCed_d180::Get(member), loc);
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn ctor_GCed_ef1f(this: *mut Self, member: *const BasicMember_GCed_2600, loc: SourceLocation) {
        Self::ctor(this, BasicMember_GCed_2600::Get(member), loc);
    }

    #[inline]
    pub unsafe fn ctor_GCed_eb90(this: *mut Self, member: *const BasicMember_GCed_1d24, loc: SourceLocation) {
        Self::ctor(this, BasicMember_GCed_1d24::Get(member), loc);
    }

    #[inline]
    pub unsafe fn ctor_GCed_41bb(this: *mut Self, member: *const BasicMember_GCed_d180, loc: SourceLocation) {
        Self::ctor(this, BasicMember_GCed_d180::Get(member), loc);
    }
}

impl BasicPersistent_const_GCed_989e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_const_GCed_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_e05b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_91fa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_Child_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_Child_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_a45b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_3db1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_35e6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_446d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_f589 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_3820 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_7c3f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_73b6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_DerivedGCed_56c6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_DerivedGCed_4903 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_e4eb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_6970 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_2344 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_EphemeronHolder_4d65 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_b2ac {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_b494 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_Foo_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_28026 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_67feb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_ca67a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_68501 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_57466 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_4422b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_GCed_131072_161b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_GCed_1_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_GCed_240_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_GCed_256_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_GCed_8_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_9da4 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_GCedHolder_GCed_7fe2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_1e16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_GCedHolder_Mixin_1b77 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_7b03 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_84ec {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_7fe2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_fa03 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_f07d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_b189 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_GCedWithMembers_6f83 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_GCedWithMixin_729c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_Holder_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_39aa {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_3387 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_aa38 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_IncompleteType_c5a8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_IncompleteType_ff76 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_d534 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_LinkedNode_5302 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_Mixin_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_Mixin_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_a65b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_462b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_bc18 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_Parent_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_Parent_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_PointsBack_6ce3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_Large_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_SimpleGCed_16_0d75 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_Small_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_SubClass_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_SuperClass_5a92 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_TraceCounter_4fe7 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_TraceCounter_c6bd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_WeakTableHolder_6fd6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_BaseWithoutName_a2f0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_9dcb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_1b139 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_0f8f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_4efd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_GCedWithHeapRef_721a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_GCedWithJSRef_5612 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl internal_BasicPersistent_Wrappable_StrongPersistentPolicy_e766a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl internal_BasicPersistent_Wrappable_StrongPersistentPolicy_4e6da {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_Wrappable_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_WrappedContext_97fb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_WrappedData_b8a8 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_CompactableGCed_4370 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_397c {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_60cd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_EphemeronKey_9f7d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl BasicPersistent_9d2d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Clear(this); }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    // Copy assignment.
    #[inline]
    pub unsafe fn internal_op_assign_BasicPersistent_GCed_StrongPersistentPolicy_ref_8d22f(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        Self::op_assign(this, Self::Get(other))
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn internal_op_assign_BasicPersistent_GCed_WeakPersistentPolicy_ref_e1677(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        Self::op_assign(this, Self::Get(other))
    }
}

impl internal_BasicPersistent_Wrappable_StrongPersistentPolicy_e766a {
    #[inline]
    pub unsafe fn op_assign_BasicPersistent_Wrappable_StrongPersistentPolicy_ref(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        Self::op_assign(this, Self::Get(other))
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    #[inline]
    pub unsafe fn op_assign_DerivedGCed_5914(
        this: *mut Self,
        other: *const BasicPersistent_DerivedGCed_4903,
    ) -> *mut Self {
        Self::op_assign(this, BasicPersistent_DerivedGCed_4903::Get(other) as *mut GCed)
    }

    #[inline]
    pub unsafe fn op_assign_DerivedGCed_ec90(
        this: *mut Self,
        other: *const internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3,
    ) -> *mut Self {
        Self::op_assign(this, internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3::Get(other) as *mut GCed)
    }

    #[inline]
    pub unsafe fn op_assign_GCed_28d1(
        this: *mut Self,
        other: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    ) -> *mut Self {
        Self::op_assign(this, internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9::Get(other))
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn op_assign_DerivedGCed_6e8b(
        this: *mut Self,
        other: *const BasicPersistent_DerivedGCed_4903,
    ) -> *mut Self {
        Self::op_assign(this, BasicPersistent_DerivedGCed_4903::Get(other) as *mut GCed)
    }

    #[inline]
    pub unsafe fn op_assign_DerivedGCed_2ff2(
        this: *mut Self,
        other: *const internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3,
    ) -> *mut Self {
        Self::op_assign(this, internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3::Get(other) as *mut GCed)
    }

    #[inline]
    pub unsafe fn op_assign_GCed_bebd(
        this: *mut Self,
        other: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    ) -> *mut Self {
        Self::op_assign(this, internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4::Get(other))
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    // Move assignment.
    #[inline]
    pub unsafe fn internal_op_assign_BasicPersistent_GCed_StrongPersistentPolicy_ref_28483(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        if this == other {
            return this;
        }
        Self::Clear(this);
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
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn internal_op_assign_BasicPersistent_GCed_WeakPersistentPolicy_ref_43cdf(
        this: *mut Self,
        other: *mut Self,
    ) -> *mut Self {
        if this == other {
            return this;
        }
        Self::Clear(this);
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
}

impl BasicPersistent_Wrappable_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Self) -> *mut Self {
        if this == other {
            return this;
        }
        Self::Clear(this);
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
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    // Assignment from member.
    #[inline]
    pub unsafe fn op_assign_GCed_702b(this: *mut Self, member: *const BasicMember_GCed_2600) -> *mut Self {
        Self::op_assign(this, BasicMember_GCed_2600::Get(member))
    }

    #[inline]
    pub unsafe fn op_assign_GCed_ccbc(this: *mut Self, member: *const BasicMember_GCed_1d24) -> *mut Self {
        Self::op_assign(this, BasicMember_GCed_1d24::Get(member))
    }

    #[inline]
    pub unsafe fn op_assign_GCed_1d66(this: *mut Self, member: *const BasicMember_GCed_d180) -> *mut Self {
        Self::op_assign(this, BasicMember_GCed_d180::Get(member))
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn op_assign_GCed_d852(this: *mut Self, member: *const BasicMember_GCed_2600) -> *mut Self {
        Self::op_assign(this, BasicMember_GCed_2600::Get(member))
    }

    #[inline]
    pub unsafe fn op_assign_GCed_c916(this: *mut Self, member: *const BasicMember_GCed_1d24) -> *mut Self {
        Self::op_assign(this, BasicMember_GCed_1d24::Get(member))
    }

    #[inline]
    pub unsafe fn op_assign_GCed_99c1(this: *mut Self, member: *const BasicMember_GCed_d180) -> *mut Self {
        Self::op_assign(this, BasicMember_GCed_d180::Get(member))
    }
}

impl BasicPersistent_a45b {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Cloner_Persistent) -> *mut Self {
        Self::Assign(this, other);
        this
    }
}

impl BasicPersistent_35e6 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Cloner_WeakPersistent) -> *mut Self {
        Self::Assign(this, other);
        this
    }
}

impl BasicPersistent_6970 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut DestructionCounter) -> *mut Self {
        Self::Assign(this, other);
        this
    }
}

impl BasicPersistent_b2ac {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut EphemeronHolderForKeyWithCallback) -> *mut Self {
        Self::Assign(this, other);
        this
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut GCed) -> *mut Self {
        Self::Assign(this, other);
        this
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut GCed) -> *mut Self {
        Self::Assign(this, other);
        this
    }
}

impl BasicPersistent_GCed_131072_161b {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut GCed_131072) -> *mut Self {
        Self::Assign(this, other);
        this
    }
}

impl BasicPersistent_GCed_8_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut GCed_8) -> *mut Self {
        Self::Assign(this, other);
        this
    }
}

impl BasicPersistent_Large_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Large) -> *mut Self {
        Self::Assign(this, other);
        this
    }
}

impl BasicPersistent_SimpleGCed_16_0d75 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut SimpleGCed_16) -> *mut Self {
        Self::Assign(this, other);
        this
    }
}

impl BasicPersistent_Small_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Small) -> *mut Self {
        Self::Assign(this, other);
        this
    }
}

impl internal_BasicPersistent_Wrappable_StrongPersistentPolicy_e766a {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut Wrappable) -> *mut Self {
        Self::Assign(this, other);
        this
    }
}

impl BasicPersistent_WrappedData_b8a8 {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, other: *mut WrappedData) -> *mut Self {
        Self::Assign(this, other);
        this
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    #[inline]
    pub unsafe fn op_assign_mutrtcvoid(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::Clear(this);
        this
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn op_assign_mutrtcvoid(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::Clear(this);
        this
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    #[inline]
    pub unsafe fn op_assign_SentinelPointer(this: *mut Self, s: SentinelPointer) -> *mut Self {
        Self::Assign(this, s.internal_to_GCed_ptr_GCed_const_25_09013());
        this
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn op_assign_SentinelPointer(this: *mut Self, s: SentinelPointer) -> *mut Self {
        Self::Assign(this, s.internal_to_GCed_ptr_GCed_const_25_09013());
        this
    }
}

impl BasicPersistent_e05b {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !Self::Get(this).is_null() }
}

impl BasicPersistent_a45b {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !Self::Get(this).is_null() }
}

impl BasicPersistent_35e6 {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !Self::Get(this).is_null() }
}

impl BasicPersistent_6970 {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !Self::Get(this).is_null() }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3 {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !Self::Get(this).is_null() }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878 {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !Self::Get(this).is_null() }
}

impl BasicPersistent_TraceCounter_c6bd {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !Self::Get(this).is_null() }
}

impl BasicPersistent_Wrappable_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn to_bool(this: *const Self) -> bool { !Self::Get(this).is_null() }
}

impl BasicPersistent_e05b {
    // Historically we allow implicit conversions to T*.
    // NOLINTNEXTLINE
    #[inline]
    pub unsafe fn to_GCedWithMembers_ptr(this: *const Self) -> *const GCedWithMembers { Self::Get(this) }
}

impl BasicPersistent_DerivedGCed_4903 {
    #[inline]
    pub unsafe fn to_DerivedGCed_ptr(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed {
        Self::Get(this)
    }
}

impl internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3 {
    #[inline]
    pub unsafe fn to_DerivedGCed_ptr(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed {
        Self::Get(this)
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    #[inline]
    pub unsafe fn to_GCed_ptr(this: *const Self) -> *mut GCed { Self::Get(this) }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_28026 {
    #[inline]
    pub unsafe fn to_GCed_ptr(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed {
        Self::Get(this)
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_67feb {
    #[inline]
    pub unsafe fn to_GCed_ptr(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed {
        Self::Get(this)
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_68501 {
    #[inline]
    pub unsafe fn to_GCed_ptr(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed {
        Self::Get(this)
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3 {
    #[inline]
    pub unsafe fn to_GCed_ptr(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed {
        Self::Get(this)
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba {
    #[inline]
    pub unsafe fn to_GCed_ptr(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed {
        Self::Get(this)
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn to_GCed_ptr(this: *const Self) -> *mut GCed { Self::Get(this) }
}

impl BasicPersistent_d534 {
    #[inline]
    pub unsafe fn to_LargeSampledObject_ptr(this: *const Self) -> *mut LargeSampledObject { Self::Get(this) }
}

impl BasicPersistent_PointsBack_6ce3 {
    #[inline]
    pub unsafe fn to_PointsBack_ptr(this: *const Self) -> *mut PointsBack { Self::Get(this) }
}

impl BasicPersistent_SubClass_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn to_SubClass_ptr(this: *const Self) -> *mut SubClass { Self::Get(this) }
}

impl BasicPersistent_SuperClass_5a92 {
    #[inline]
    pub unsafe fn to_SuperClass_ptr(this: *const Self) -> *mut SuperClass { Self::Get(this) }
}

impl BasicPersistent_91fa {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut MovableSampledHolder { Self::Get(this) }
}

impl BasicPersistent_3820 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut CompactableHolder_10 { Self::Get(this) }
}

impl BasicPersistent_7c3f {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut CompactableHolder_1 { Self::Get(this) }
}

impl BasicPersistent_73b6 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut CompactableHolder_3 { Self::Get(this) }
}

impl BasicPersistent_EphemeronHolder_4d65 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut EphemeronHolder { Self::Get(this) }
}

impl BasicPersistent_b494 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut EphemeronHolderWithMixins { Self::Get(this) }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_28026 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed {
        Self::Get(this)
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_68501 {
    #[inline]
    pub unsafe fn op_arrow(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed {
        Self::Get(this)
    }
}

impl BasicPersistent_9da4 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut GCedHolder_ConcurrentlyTraceable { Self::Get(this) }
}

impl BasicPersistent_GCedHolder_GCed_7fe2 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut GCedHolder_GCed { Self::Get(this) }
}

impl BasicPersistent_1e16 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut GCedHolder_GCedWithCallback { Self::Get(this) }
}

impl BasicPersistent_GCedHolder_Mixin_1b77 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut GCedHolder_Mixin { Self::Get(this) }
}

impl BasicPersistent_7b03 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut GCedHolder_NotConcurrentlyTraceable { Self::Get(this) }
}

impl BasicPersistent_84ec {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut GCedWithConstWeakMember { Self::Get(this) }
}

impl BasicPersistent_f07d {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut GCedWithInlinedArray_Large { Self::Get(this) }
}

impl BasicPersistent_b189 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut GCedWithInlinedArray_Small { Self::Get(this) }
}

impl BasicPersistent_GCedWithMembers_6f83 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut GCedWithMembers { Self::Get(this) }
}

impl BasicPersistent_Holder_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Holder { Self::Get(this) }
}

impl BasicPersistent_39aa {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Holder_GCedWithCallbackAndChild { Self::Get(this) }
}

impl BasicPersistent_3387 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut InConstructionWithYoungRef_1 { Self::Get(this) }
}

impl BasicPersistent_aa38 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut InConstructionWithYoungRef_0 { Self::Get(this) }
}

impl BasicPersistent_LinkedNode_5302 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut LinkedNode { Self::Get(this) }
}

impl BasicPersistent_PointsBack_6ce3 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut PointsBack { Self::Get(this) }
}

impl BasicPersistent_Large_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Large { Self::Get(this) }
}

impl BasicPersistent_Small_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut Small { Self::Get(this) }
}

impl BasicPersistent_SubClass_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut SubClass { Self::Get(this) }
}

impl BasicPersistent_SuperClass_5a92 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut SuperClass { Self::Get(this) }
}

impl BasicPersistent_TraceCounter_4fe7 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut TraceCounter { Self::Get(this) }
}

impl BasicPersistent_WeakTableHolder_6fd6 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut WeakTableHolder { Self::Get(this) }
}

impl BasicPersistent_BaseWithoutName_a2f0 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut BaseWithoutName { Self::Get(this) }
}

impl BasicPersistent_9dcb {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut ExternalDataWithJSRef { Self::Get(this) }
}

impl BasicPersistent_0f8f {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut GCedWithCppHeapExternalJSRef { Self::Get(this) }
}

impl BasicPersistent_4efd {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut GCedWithDynamicName { Self::Get(this) }
}

impl BasicPersistent_GCedWithHeapRef_721a {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut GCedWithHeapRef { Self::Get(this) }
}

impl BasicPersistent_GCedWithJSRef_5612 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut GCedWithJSRef { Self::Get(this) }
}

impl internal_BasicPersistent_Wrappable_StrongPersistentPolicy_4e6da {
    #[inline]
    pub unsafe fn op_arrow(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable {
        Self::Get(this)
    }
}

impl BasicPersistent_WrappedContext_97fb {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut WrappedContext { Self::Get(this) }
}

impl BasicPersistent_397c {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut CompactableHolder { Self::Get(this) }
}

impl BasicPersistent_60cd {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut EphemeronContainer { Self::Get(this) }
}

impl BasicPersistent_9d2d {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut GCedWithWeakMember { Self::Get(this) }
}

impl BasicPersistent_MicrotaskQueue_8722 {
    #[inline]
    pub unsafe fn op_arrow(this: *const Self) -> *mut MicrotaskQueue { Self::Get(this) }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_ca67a {
    #[inline]
    pub unsafe fn op_deref(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed {
        Self::Get(this)
    }
}

impl BasicPersistent_Small_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut Small { Self::Get(this) }
}

impl BasicPersistent_BaseWithoutName_a2f0 {
    #[inline]
    pub unsafe fn op_deref(this: *const Self) -> *mut BaseWithoutName { Self::Get(this) }
}

impl internal_BasicPersistent_Wrappable_StrongPersistentPolicy_4e6da {
    #[inline]
    pub unsafe fn op_deref(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable {
        Self::Get(this)
    }
}

impl BasicPersistent_const_GCed_989e {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const GCed {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *const GCed
    }
}

impl BasicPersistent_const_GCed_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const GCed {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *const GCed
    }
}

impl BasicPersistent_e05b {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *const GCedWithMembers {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *const GCedWithMembers
    }
}

impl BasicPersistent_91fa {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut MovableSampledHolder {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut MovableSampledHolder
    }
}

impl BasicPersistent_Child_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Child {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Child
    }
}

impl BasicPersistent_Child_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Child {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Child
    }
}

impl BasicPersistent_a45b {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Cloner_Persistent {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Cloner_Persistent
    }
}

impl BasicPersistent_3db1 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Cloner_WeakPersistent {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Cloner_WeakPersistent
    }
}

impl BasicPersistent_35e6 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Cloner_WeakPersistent {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Cloner_WeakPersistent
    }
}

impl BasicPersistent_446d {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Cloner_CrossThreadPersistent {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Cloner_CrossThreadPersistent
    }
}

impl BasicPersistent_f589 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Cloner_WeakCrossThreadPersistent {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Cloner_WeakCrossThreadPersistent
    }
}

impl BasicPersistent_3820 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut CompactableHolder_10 {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut CompactableHolder_10
    }
}

impl BasicPersistent_7c3f {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut CompactableHolder_1 {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut CompactableHolder_1
    }
}

impl BasicPersistent_73b6 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut CompactableHolder_3 {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut CompactableHolder_3
    }
}

impl BasicPersistent_DerivedGCed_56c6 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut DerivedGCed {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut DerivedGCed
    }
}

impl BasicPersistent_DerivedGCed_4903 {
    #[inline]
    pub unsafe fn Get(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed
    }
}

impl internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut DerivedGCed {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut DerivedGCed
    }
}

impl internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3 {
    #[inline]
    pub unsafe fn Get(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed
    }
}

impl BasicPersistent_e4eb {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut DestructionCounter {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut DestructionCounter
    }
}

impl BasicPersistent_6970 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut DestructionCounter {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut DestructionCounter
    }
}

impl BasicPersistent_2344 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut DynamicallySizedObject {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut DynamicallySizedObject
    }
}

impl BasicPersistent_EphemeronHolder_4d65 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut EphemeronHolder {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut EphemeronHolder
    }
}

impl BasicPersistent_b494 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut EphemeronHolderWithMixins {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut EphemeronHolderWithMixins
    }
}

impl BasicPersistent_Foo_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Foo {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Foo
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCed {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCed
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_28026 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_67feb {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_ca67a {
    #[inline]
    pub unsafe fn Get(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_68501 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_57466 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::member_unittest::GCed {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::member_unittest::GCed
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::member_unittest::GCed {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::member_unittest::GCed
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCed {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCed
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::testing_unittest::GCed {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::testing_unittest::GCed
    }
}

impl BasicPersistent_GCed_256_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCed_256 {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCed_256
    }
}

impl BasicPersistent_GCed_8_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCed_8 {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCed_8
    }
}

impl BasicPersistent_9da4 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCedHolder_ConcurrentlyTraceable {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedHolder_ConcurrentlyTraceable
    }
}

impl BasicPersistent_GCedHolder_GCed_7fe2 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCedHolder_GCed {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedHolder_GCed
    }
}

impl BasicPersistent_1e16 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCedHolder_GCedWithCallback {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedHolder_GCedWithCallback
    }
}

impl BasicPersistent_GCedHolder_Mixin_1b77 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCedHolder_Mixin {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedHolder_Mixin
    }
}

impl BasicPersistent_7b03 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCedHolder_NotConcurrentlyTraceable {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedHolder_NotConcurrentlyTraceable
    }
}

impl BasicPersistent_84ec {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCedWithConstWeakMember {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithConstWeakMember
    }
}

impl BasicPersistent_f07d {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCedWithInlinedArray_Large {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithInlinedArray_Large
    }
}

impl BasicPersistent_b189 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCedWithInlinedArray_Small {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithInlinedArray_Small
    }
}

impl BasicPersistent_GCedWithMembers_6f83 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCedWithMembers {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithMembers
    }
}

impl BasicPersistent_Holder_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Holder {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Holder
    }
}

impl BasicPersistent_39aa {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Holder_GCedWithCallbackAndChild {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Holder_GCedWithCallbackAndChild
    }
}

impl BasicPersistent_3387 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut InConstructionWithYoungRef_1 {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut InConstructionWithYoungRef_1
    }
}

impl BasicPersistent_aa38 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut InConstructionWithYoungRef_0 {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut InConstructionWithYoungRef_0
    }
}

impl BasicPersistent_d534 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut LargeSampledObject {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut LargeSampledObject
    }
}

impl BasicPersistent_LinkedNode_5302 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut LinkedNode {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut LinkedNode
    }
}

impl BasicPersistent_462b {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut NestedInConstructionWithYoungRef_0 {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut NestedInConstructionWithYoungRef_0
    }
}

impl BasicPersistent_Parent_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Parent {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Parent
    }
}

impl BasicPersistent_Parent_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Parent {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Parent
    }
}

impl BasicPersistent_PointsBack_6ce3 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut PointsBack {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut PointsBack
    }
}

impl BasicPersistent_Large_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Large {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Large
    }
}

impl BasicPersistent_SimpleGCed_16_0d75 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut SimpleGCed_16 {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut SimpleGCed_16
    }
}

impl BasicPersistent_Small_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Small {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Small
    }
}

impl BasicPersistent_SubClass_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut SubClass {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut SubClass
    }
}

impl BasicPersistent_SuperClass_5a92 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut SuperClass {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut SuperClass
    }
}

impl BasicPersistent_TraceCounter_4fe7 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut TraceCounter {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut TraceCounter
    }
}

impl BasicPersistent_TraceCounter_c6bd {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut TraceCounter {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut TraceCounter
    }
}

impl BasicPersistent_WeakTableHolder_6fd6 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut WeakTableHolder {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut WeakTableHolder
    }
}

impl BasicPersistent_BaseWithoutName_a2f0 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut BaseWithoutName {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut BaseWithoutName
    }
}

impl BasicPersistent_9dcb {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut ExternalDataWithJSRef {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut ExternalDataWithJSRef
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d {
    #[inline]
    pub unsafe fn Get(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed
    }
}

impl BasicPersistent_0f8f {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCedWithCppHeapExternalJSRef {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithCppHeapExternalJSRef
    }
}

impl BasicPersistent_4efd {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCedWithDynamicName {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithDynamicName
    }
}

impl BasicPersistent_GCedWithHeapRef_721a {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCedWithHeapRef {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithHeapRef
    }
}

impl BasicPersistent_GCedWithJSRef_5612 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCedWithJSRef {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithJSRef
    }
}

impl internal_BasicPersistent_Wrappable_StrongPersistentPolicy_e766a {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Wrappable {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Wrappable
    }
}

impl internal_BasicPersistent_Wrappable_StrongPersistentPolicy_4e6da {
    #[inline]
    pub unsafe fn Get(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable
    }
}

impl BasicPersistent_Wrappable_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut Wrappable {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Wrappable
    }
}

impl BasicPersistent_WrappedContext_97fb {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut WrappedContext {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut WrappedContext
    }
}

impl BasicPersistent_WrappedData_b8a8 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut WrappedData {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut WrappedData
    }
}

impl BasicPersistent_CompactableGCed_4370 {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut CompactableGCed {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut CompactableGCed
    }
}

impl BasicPersistent_397c {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut CompactableHolder {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut CompactableHolder
    }
}

impl BasicPersistent_60cd {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut EphemeronContainer {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut EphemeronContainer
    }
}

impl BasicPersistent_9d2d {
    #[inline]
    pub unsafe fn Get(this: *const Self) -> *mut GCedWithWeakMember {
        // The const_cast below removes the constness from PersistentBase storage.
        // The following static_cast re-adds any constness if specified through the
        // user-visible template parameter T.
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithWeakMember
    }
}

impl BasicPersistent_const_GCed_989e {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_const_GCed_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_e05b {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_91fa {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_Child_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_Child_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_a45b {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_3db1 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_35e6 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_446d {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_f589 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_3820 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_7c3f {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_73b6 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_DerivedGCed_56c6 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_DerivedGCed_4903 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_e4eb {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_6970 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_2344 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_EphemeronHolder_4d65 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_b2ac {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_b494 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_Foo_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_28026 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_67feb {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_ca67a {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_68501 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_57466 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_4422b {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_GCed_131072_161b {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_GCed_1_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_GCed_240_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_GCed_256_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_GCed_8_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_9da4 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_GCedHolder_GCed_7fe2 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_1e16 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_GCedHolder_Mixin_1b77 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_7b03 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_84ec {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_7fe2 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_fa03 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_f07d {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_b189 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_GCedWithMembers_6f83 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_GCedWithMixin_729c {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_Holder_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_39aa {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_3387 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_aa38 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_IncompleteType_c5a8 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_IncompleteType_ff76 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_d534 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_LinkedNode_5302 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_Mixin_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_Mixin_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_a65b {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_462b {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_bc18 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_Parent_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_Parent_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_PointsBack_6ce3 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_Large_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_SimpleGCed_16_0d75 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_Small_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_SubClass_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_SuperClass_5a92 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_TraceCounter_4fe7 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_TraceCounter_c6bd {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_WeakTableHolder_6fd6 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_BaseWithoutName_a2f0 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_9dcb {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_1b139 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_0f8f {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_4efd {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_GCedWithHeapRef_721a {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_GCedWithJSRef_5612 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl internal_BasicPersistent_Wrappable_StrongPersistentPolicy_e766a {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl internal_BasicPersistent_Wrappable_StrongPersistentPolicy_4e6da {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_Wrappable_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_WrappedContext_97fb {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_WrappedData_b8a8 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_CompactableGCed_4370 {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_397c {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_60cd {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_EphemeronKey_9f7d {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_9d2d {
    #[inline]
    pub unsafe fn Clear(this: *mut Self) {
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
}

impl BasicPersistent_2344 {
    #[inline]
    pub unsafe fn Release(this: *mut Self) -> *mut DynamicallySizedObject {
        let result = Self::Get(this);
        Self::Clear(this);
        result
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    #[inline]
    pub unsafe fn Release(this: *mut Self) -> *mut GCed {
        let result = Self::Get(this);
        Self::Clear(this);
        result
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn Release(this: *mut Self) -> *mut GCed {
        let result = Self::Get(this);
        Self::Clear(this);
        result
    }
}

impl BasicPersistent_PointsBack_6ce3 {
    #[inline]
    pub unsafe fn Release(this: *mut Self) -> *mut PointsBack {
        let result = Self::Get(this);
        Self::Clear(this);
        result
    }
}

impl BasicPersistent_Large_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Release(this: *mut Self) -> *mut Large {
        let result = Self::Get(this);
        Self::Clear(this);
        result
    }
}

impl BasicPersistent_Small_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Release(this: *mut Self) -> *mut Small {
        let result = Self::Get(this);
        Self::Clear(this);
        result
    }
}

impl BasicPersistent_SubClass_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Release(this: *mut Self) -> *mut SubClass {
        let result = Self::Get(this);
        Self::Clear(this);
        result
    }
}

impl BasicPersistent_SuperClass_5a92 {
    #[inline]
    pub unsafe fn Release(this: *mut Self) -> *mut SuperClass {
        let result = Self::Get(this);
        Self::Clear(this);
        result
    }
}

impl BasicPersistent_CompactableGCed_4370 {
    #[inline]
    pub unsafe fn Release(this: *mut Self) -> *mut CompactableGCed {
        let result = Self::Get(this);
        Self::Clear(this);
        result
    }
}

impl BasicPersistent_Parent_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn To_Child_c85d(ret: *mut BasicPersistent_Child_StrongPersistentPolicy, this: *const Self) {
        BasicPersistent_Child_StrongPersistentPolicy::ctor(
            ret,
            Self::Get(this) as *mut Child,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e8fb9.p() }),
        );
    }
}

impl BasicPersistent_Parent_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn To_Child_ee1a(ret: *mut BasicPersistent_Child_WeakPersistentPolicy, this: *const Self) {
        BasicPersistent_Child_WeakPersistentPolicy::ctor(
            ret,
            Self::Get(this) as *mut Child,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ddb3f.p() }),
        );
    }
}

impl BasicPersistent_const_GCed_989e {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_c6e0(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_const_GCed_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_49f2(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_e05b {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_95b2(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_91fa {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_fc29(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_Child_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_95b0(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_Child_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_0be5(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_a45b {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_878b(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_3db1 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_72d3(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_35e6 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_d8e1(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_446d {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_9f1d(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_f589 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_73c1(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_3820 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_8a30(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_7c3f {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_e7ae(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_73b6 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_7e96(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_DerivedGCed_4903 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_8aae(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_DerivedGCed_56c6 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_3565(root_visitor, ptr as *const Self);
    }
}

impl internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_6135(root_visitor, ptr as *const Self);
    }
}

impl internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_4775(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_e4eb {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_1a0b(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_6970 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_6a25(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_2344 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_8a20(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_EphemeronHolder_4d65 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_20b9(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_b2ac {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_4d0c(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_b494 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_78e0(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_Foo_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_4454(root_visitor, ptr as *const Self);
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_4a12(root_visitor, ptr as *const Self);
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_68501 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_89a9(root_visitor, ptr as *const Self);
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_ca67a {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_9932(root_visitor, ptr as *const Self);
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_4422b {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_94b6(root_visitor, ptr as *const Self);
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_57466 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_44e3(root_visitor, ptr as *const Self);
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_28026 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_64ec(root_visitor, ptr as *const Self);
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_67feb {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_3206(root_visitor, ptr as *const Self);
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_02b8(root_visitor, ptr as *const Self);
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_2267(root_visitor, ptr as *const Self);
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_ddef(root_visitor, ptr as *const Self);
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_ca77(root_visitor, ptr as *const Self);
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_1e5e(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_GCed_131072_161b {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_e241(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_GCed_1_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_fc4f(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_GCed_240_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_bc8f(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_GCed_256_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_74d9(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_GCed_8_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_29a5(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_9da4 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_19df(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_GCedHolder_GCed_7fe2 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_0796(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_1e16 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_a955(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_GCedHolder_Mixin_1b77 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_f44b(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_7b03 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_e37e(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_84ec {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_5d92(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_7fe2 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_fa48(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_fa03 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_02bf(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_f07d {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_88c3(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_b189 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_de86(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_GCedWithMembers_6f83 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_7762(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_GCedWithMixin_729c {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_727c(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_Holder_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_0594(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_39aa {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_9d94(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_3387 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_8900(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_aa38 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_7337(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_d534 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_17e5(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_LinkedNode_5302 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_b89a(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_Mixin_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_e9ae(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_Mixin_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_80fb(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_a65b {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_84ff(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_462b {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_76cb(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_bc18 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_82f7(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_Parent_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_0db7(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_Parent_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_9799(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_PointsBack_6ce3 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_7c56(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_Large_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_32d3(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_SimpleGCed_16_0d75 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_9335(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_Small_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_5cfe(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_SubClass_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_5a39(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_SuperClass_5a92 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_2102(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_TraceCounter_4fe7 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_3f4e(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_TraceCounter_c6bd {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_1a17(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_WeakTableHolder_6fd6 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_0cca(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_BaseWithoutName_a2f0 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_c707(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_9dcb {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_253e(root_visitor, ptr as *const Self);
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_abdb(root_visitor, ptr as *const Self);
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_1b139 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_90bc(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_0f8f {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_7e7f(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_4efd {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_5a0e(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_GCedWithHeapRef_721a {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_404b(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_GCedWithJSRef_5612 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_bd66(root_visitor, ptr as *const Self);
    }
}

impl internal_BasicPersistent_Wrappable_StrongPersistentPolicy_4e6da {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_aebb(root_visitor, ptr as *const Self);
    }
}

impl internal_BasicPersistent_Wrappable_StrongPersistentPolicy_e766a {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_f27f(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_Wrappable_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_ea3e(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_WrappedContext_97fb {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_2002(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_WrappedData_b8a8 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_5707(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_CompactableGCed_4370 {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_d1b7(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_397c {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_3140(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_60cd {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_6e7c(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_EphemeronKey_9f7d {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_9aa1(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_9d2d {
    #[inline]
    pub unsafe fn TraceAsRoot(root_visitor: *mut RootVisitor, ptr: *const rt::c_void) {
        RootVisitor::Trace_0a38(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_const_GCed_989e {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_const_GCed_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_e05b {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_91fa {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_Child_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_Child_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_a45b {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_3db1 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_35e6 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_446d {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_f589 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_3820 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_7c3f {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_73b6 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_DerivedGCed_56c6 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_DerivedGCed_4903 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_e4eb {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_6970 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_2344 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_EphemeronHolder_4d65 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_b2ac {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_b494 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_Foo_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_28026 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_67feb {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_ca67a {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_68501 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_57466 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_4422b {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_GCed_131072_161b {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_GCed_1_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_GCed_240_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_GCed_256_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_GCed_8_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_9da4 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_GCedHolder_GCed_7fe2 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_1e16 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_GCedHolder_Mixin_1b77 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_7b03 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_84ec {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_7fe2 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_fa03 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_f07d {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_b189 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_GCedWithMembers_6f83 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_GCedWithMixin_729c {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_Holder_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_39aa {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_3387 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_aa38 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_IncompleteType_c5a8 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_IncompleteType_ff76 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_d534 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_LinkedNode_5302 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_Mixin_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_Mixin_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_a65b {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_462b {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_bc18 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_Parent_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_Parent_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_PointsBack_6ce3 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_Large_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_SimpleGCed_16_0d75 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_Small_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_SubClass_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_SuperClass_5a92 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_TraceCounter_4fe7 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_TraceCounter_c6bd {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_WeakTableHolder_6fd6 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_BaseWithoutName_a2f0 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_9dcb {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_1b139 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_0f8f {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_4efd {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_GCedWithHeapRef_721a {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_GCedWithJSRef_5612 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl internal_BasicPersistent_Wrappable_StrongPersistentPolicy_e766a {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl internal_BasicPersistent_Wrappable_StrongPersistentPolicy_4e6da {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_Wrappable_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_WrappedContext_97fb {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_WrappedData_b8a8 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_CompactableGCed_4370 {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_397c {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_60cd {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_EphemeronKey_9f7d {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_9d2d {
    #[inline]
    pub unsafe fn IsValid(this: *const Self) -> bool {
        // Ideally, handling kSentinelPointer would be done by the embedder. On the
        // other hand, having Persistent aware of it is beneficial since no node
        // gets wasted.
        !PersistentBase::GetValue(this as *const PersistentBase).is_null()
            && PersistentBase::GetValue(this as *const PersistentBase) != kSentinelPointer.to_void_ptr_const_void()
    }
}

impl BasicPersistent_a45b {
    #[inline]
    pub unsafe fn Assign(this: *mut Self, ptr: *mut Cloner_Persistent) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.to_Cloner_Persistent_ptr_Cloner_Persistent() {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_35e6 {
    #[inline]
    pub unsafe fn Assign(this: *mut Self, ptr: *mut Cloner_WeakPersistent) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.to_Cloner_WeakPersistent_ptr_Cloner_WeakPersistent() {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_6970 {
    #[inline]
    pub unsafe fn Assign(this: *mut Self, ptr: *mut DestructionCounter) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.to_DestructionCounter_ptr_DestructionCounter() {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_b2ac {
    #[inline]
    pub unsafe fn Assign(this: *mut Self, ptr: *mut EphemeronHolderForKeyWithCallback) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.to_EphemeronHolderForKeyWithCallback_ptr_31f5() {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    #[inline]
    pub unsafe fn Assign(this: *mut Self, ptr: *mut GCed) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.internal_to_GCed_ptr_GCed_const_25_09013() {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn Assign(this: *mut Self, ptr: *mut GCed) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.internal_to_GCed_ptr_GCed_const_25_09013() {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_GCed_131072_161b {
    #[inline]
    pub unsafe fn Assign(this: *mut Self, ptr: *mut GCed_131072) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.to_GCed_131072_ptr_GCed_131072() {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_GCed_8_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Assign(this: *mut Self, ptr: *mut GCed_8) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.to_GCed_8_ptr_GCed_8() {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_Large_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Assign(this: *mut Self, ptr: *mut Large) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.to_Large_ptr_Large() {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_SimpleGCed_16_0d75 {
    #[inline]
    pub unsafe fn Assign(this: *mut Self, ptr: *mut SimpleGCed_16) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.to_SimpleGCed_16_ptr_SimpleGCed_16() {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_Small_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn Assign(this: *mut Self, ptr: *mut Small) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.to_Small_ptr_Small() {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl internal_BasicPersistent_Wrappable_StrongPersistentPolicy_e766a {
    #[inline]
    pub unsafe fn Assign(this: *mut Self, ptr: *mut Wrappable) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.to_Wrappable_ptr_Wrappable() {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_WrappedData_b8a8 {
    #[inline]
    pub unsafe fn Assign(this: *mut Self, ptr: *mut WrappedData) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.to_WrappedData_ptr_WrappedData() {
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
                Some(Self::TraceAsRoot),
            ),
        );
    }
}

impl BasicPersistent_const_GCed_WeakPersistentPolicy {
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

impl BasicPersistent_e05b {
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

impl BasicPersistent_Child_WeakPersistentPolicy {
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

impl BasicPersistent_35e6 {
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

impl internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23 {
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

impl internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3 {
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

impl BasicPersistent_6970 {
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

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8 {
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

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3 {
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

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba {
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

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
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

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878 {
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

impl BasicPersistent_Mixin_WeakPersistentPolicy {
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

impl BasicPersistent_Parent_WeakPersistentPolicy {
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

impl BasicPersistent_TraceCounter_c6bd {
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

impl BasicPersistent_Wrappable_WeakPersistentPolicy {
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

impl BasicPersistent_const_GCed_989e {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *const GCed {
        PersistentBase::GetValue(this as *const PersistentBase) as *const GCed
    }
}

impl BasicPersistent_const_GCed_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *const GCed {
        PersistentBase::GetValue(this as *const PersistentBase) as *const GCed
    }
}

impl BasicPersistent_e05b {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *const GCedWithMembers {
        PersistentBase::GetValue(this as *const PersistentBase) as *const GCedWithMembers
    }
}

impl BasicPersistent_91fa {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut MovableSampledHolder {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut MovableSampledHolder
    }
}

impl BasicPersistent_Child_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Child {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Child
    }
}

impl BasicPersistent_Child_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Child {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Child
    }
}

impl BasicPersistent_a45b {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Cloner_Persistent {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Cloner_Persistent
    }
}

impl BasicPersistent_3db1 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Cloner_WeakPersistent {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Cloner_WeakPersistent
    }
}

impl BasicPersistent_35e6 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Cloner_WeakPersistent {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Cloner_WeakPersistent
    }
}

impl BasicPersistent_446d {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Cloner_CrossThreadPersistent {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Cloner_CrossThreadPersistent
    }
}

impl BasicPersistent_f589 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Cloner_WeakCrossThreadPersistent {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Cloner_WeakCrossThreadPersistent
    }
}

impl BasicPersistent_3820 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut CompactableHolder_10 {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut CompactableHolder_10
    }
}

impl BasicPersistent_7c3f {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut CompactableHolder_1 {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut CompactableHolder_1
    }
}

impl BasicPersistent_73b6 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut CompactableHolder_3 {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut CompactableHolder_3
    }
}

impl BasicPersistent_DerivedGCed_56c6 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut DerivedGCed {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut DerivedGCed
    }
}

impl BasicPersistent_DerivedGCed_4903 {
    #[inline]
    pub unsafe fn GetFromGC(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed {
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed
    }
}

impl internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_63f23 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut DerivedGCed {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut DerivedGCed
    }
}

impl internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3 {
    #[inline]
    pub unsafe fn GetFromGC(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed {
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed
    }
}

impl BasicPersistent_e4eb {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut DestructionCounter {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut DestructionCounter
    }
}

impl BasicPersistent_6970 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut DestructionCounter {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut DestructionCounter
    }
}

impl BasicPersistent_2344 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut DynamicallySizedObject {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut DynamicallySizedObject
    }
}

impl BasicPersistent_EphemeronHolder_4d65 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut EphemeronHolder {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut EphemeronHolder
    }
}

impl BasicPersistent_b2ac {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut EphemeronHolderForKeyWithCallback {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut EphemeronHolderForKeyWithCallback
    }
}

impl BasicPersistent_b494 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut EphemeronHolderWithMixins {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut EphemeronHolderWithMixins
    }
}

impl BasicPersistent_Foo_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Foo {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Foo
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCed {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCed
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_28026 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed {
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_67feb {
    #[inline]
    pub unsafe fn GetFromGC(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed {
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_ca67a {
    #[inline]
    pub unsafe fn GetFromGC(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed {
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_68501 {
    #[inline]
    pub unsafe fn GetFromGC(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed {
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_57466 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::member_unittest::GCed {
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::member_unittest::GCed
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_4422b {
    #[inline]
    pub unsafe fn GetFromGC(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed {
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_aa0c8 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::member_unittest::GCed {
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::member_unittest::GCed
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_403c3 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed {
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::marker_unittest::GCed
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_f4bba {
    #[inline]
    pub unsafe fn GetFromGC(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed {
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCed {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCed
    }
}

impl internal_BasicPersistent_GCed_WeakPersistentPolicy_fc878 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut crate::test_::unittests::heap::cppgc::testing_unittest::GCed {
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc::testing_unittest::GCed
    }
}

impl BasicPersistent_GCed_131072_161b {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCed_131072 {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCed_131072
    }
}

impl BasicPersistent_GCed_1_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCed_1 {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCed_1
    }
}

impl BasicPersistent_GCed_240_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCed_240 {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCed_240
    }
}

impl BasicPersistent_GCed_256_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCed_256 {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCed_256
    }
}

impl BasicPersistent_GCed_8_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCed_8 {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCed_8
    }
}

impl BasicPersistent_9da4 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCedHolder_ConcurrentlyTraceable {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedHolder_ConcurrentlyTraceable
    }
}

impl BasicPersistent_GCedHolder_GCed_7fe2 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCedHolder_GCed {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedHolder_GCed
    }
}

impl BasicPersistent_1e16 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCedHolder_GCedWithCallback {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedHolder_GCedWithCallback
    }
}

impl BasicPersistent_GCedHolder_Mixin_1b77 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCedHolder_Mixin {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedHolder_Mixin
    }
}

impl BasicPersistent_7b03 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCedHolder_NotConcurrentlyTraceable {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedHolder_NotConcurrentlyTraceable
    }
}

impl BasicPersistent_84ec {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCedWithConstWeakMember {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithConstWeakMember
    }
}

impl BasicPersistent_7fe2 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCedWithCustomWeakCallback {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithCustomWeakCallback
    }
}

impl BasicPersistent_fa03 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCedWithInConstructionCallback {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithInConstructionCallback
    }
}

impl BasicPersistent_f07d {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCedWithInlinedArray_Large {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithInlinedArray_Large
    }
}

impl BasicPersistent_b189 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCedWithInlinedArray_Small {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithInlinedArray_Small
    }
}

impl BasicPersistent_GCedWithMembers_6f83 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCedWithMembers {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithMembers
    }
}

impl BasicPersistent_GCedWithMixin_729c {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCedWithMixin {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithMixin
    }
}

impl BasicPersistent_Holder_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Holder {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Holder
    }
}

impl BasicPersistent_39aa {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Holder_GCedWithCallbackAndChild {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Holder_GCedWithCallbackAndChild
    }
}

impl BasicPersistent_3387 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut InConstructionWithYoungRef_1 {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut InConstructionWithYoungRef_1
    }
}

impl BasicPersistent_aa38 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut InConstructionWithYoungRef_0 {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut InConstructionWithYoungRef_0
    }
}

impl BasicPersistent_d534 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut LargeSampledObject {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut LargeSampledObject
    }
}

impl BasicPersistent_LinkedNode_5302 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut LinkedNode {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut LinkedNode
    }
}

impl BasicPersistent_Mixin_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Mixin {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Mixin
    }
}

impl BasicPersistent_Mixin_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Mixin {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Mixin
    }
}

impl BasicPersistent_a65b {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut MixinWithInConstructionCallback {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut MixinWithInConstructionCallback
    }
}

impl BasicPersistent_462b {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut NestedInConstructionWithYoungRef_0 {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut NestedInConstructionWithYoungRef_0
    }
}

impl BasicPersistent_bc18 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut ObjectWithEphemeronPair {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut ObjectWithEphemeronPair
    }
}

impl BasicPersistent_Parent_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Parent {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Parent
    }
}

impl BasicPersistent_Parent_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Parent {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Parent
    }
}

impl BasicPersistent_PointsBack_6ce3 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut PointsBack {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut PointsBack
    }
}

impl BasicPersistent_Large_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Large {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Large
    }
}

impl BasicPersistent_SimpleGCed_16_0d75 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut SimpleGCed_16 {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut SimpleGCed_16
    }
}

impl BasicPersistent_Small_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Small {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Small
    }
}

impl BasicPersistent_SubClass_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut SubClass {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut SubClass
    }
}

impl BasicPersistent_SuperClass_5a92 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut SuperClass {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut SuperClass
    }
}

impl BasicPersistent_TraceCounter_4fe7 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut TraceCounter {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut TraceCounter
    }
}

impl BasicPersistent_TraceCounter_c6bd {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut TraceCounter {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut TraceCounter
    }
}

impl BasicPersistent_WeakTableHolder_6fd6 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut WeakTableHolder {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut WeakTableHolder
    }
}

impl BasicPersistent_BaseWithoutName_a2f0 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut BaseWithoutName {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut BaseWithoutName
    }
}

impl BasicPersistent_9dcb {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut ExternalDataWithJSRef {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut ExternalDataWithJSRef
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_1b139 {
    #[inline]
    pub unsafe fn GetFromGC(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed {
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed
    }
}

impl internal_BasicPersistent_GCed_StrongPersistentPolicy_e269d {
    #[inline]
    pub unsafe fn GetFromGC(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed {
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed
    }
}

impl BasicPersistent_0f8f {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCedWithCppHeapExternalJSRef {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithCppHeapExternalJSRef
    }
}

impl BasicPersistent_4efd {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCedWithDynamicName {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithDynamicName
    }
}

impl BasicPersistent_GCedWithHeapRef_721a {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCedWithHeapRef {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithHeapRef
    }
}

impl BasicPersistent_GCedWithJSRef_5612 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCedWithJSRef {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithJSRef
    }
}

impl internal_BasicPersistent_Wrappable_StrongPersistentPolicy_e766a {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Wrappable {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Wrappable
    }
}

impl internal_BasicPersistent_Wrappable_StrongPersistentPolicy_4e6da {
    #[inline]
    pub unsafe fn GetFromGC(
        this: *const Self,
    ) -> *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable {
        PersistentBase::GetValue(this as *const PersistentBase)
            as *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable
    }
}

impl BasicPersistent_Wrappable_WeakPersistentPolicy {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut Wrappable {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut Wrappable
    }
}

impl BasicPersistent_WrappedContext_97fb {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut WrappedContext {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut WrappedContext
    }
}

impl BasicPersistent_WrappedData_b8a8 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut WrappedData {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut WrappedData
    }
}

impl BasicPersistent_CompactableGCed_4370 {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut CompactableGCed {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut CompactableGCed
    }
}

impl BasicPersistent_397c {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut CompactableHolder {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut CompactableHolder
    }
}

impl BasicPersistent_60cd {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut EphemeronContainer {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut EphemeronContainer
    }
}

impl BasicPersistent_EphemeronKey_9f7d {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut EphemeronKey {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut EphemeronKey
    }
}

impl BasicPersistent_9d2d {
    #[inline]
    pub unsafe fn GetFromGC(this: *const Self) -> *mut GCedWithWeakMember {
        PersistentBase::GetValue(this as *const PersistentBase) as *mut GCedWithWeakMember
    }
}

pub unsafe fn op_eq_DerivedGCed_92a4(
    p1: *const BasicPersistent_DerivedGCed_4903,
    p2: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
) -> bool {
    BasicPersistent_DerivedGCed_4903::Get(p1) as *mut GCed
        == internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4::Get(p2)
}

pub unsafe fn op_eq_DerivedGCed_bf3e(
    p1: *const internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3,
    p2: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
) -> bool {
    internal_BasicPersistent_DerivedGCed_WeakPersistentPolicy_762d3::Get(p1) as *mut GCed
        == internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9::Get(p2)
}

pub unsafe fn op_eq_GCed_93cb(
    p1: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    p2: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
) -> bool {
    internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4::Get(p1)
        == internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4::Get(p2)
}

pub unsafe fn op_eq_GCed_7dce(
    p1: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    p2: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
) -> bool {
    internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4::Get(p1)
        == internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9::Get(p2)
}

pub unsafe fn op_eq_GCed_ed06(
    p1: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    p2: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
) -> bool {
    internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9::Get(p1)
        == internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4::Get(p2)
}

pub unsafe fn op_eq_GCed_c751(
    p1: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    p2: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
) -> bool {
    internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9::Get(p1)
        == internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9::Get(p2)
}

pub unsafe fn op_eq_SuperClass_2751(
    p1: *const BasicPersistent_SuperClass_5a92,
    p2: *const BasicPersistent_SubClass_StrongPersistentPolicy,
) -> bool {
    BasicPersistent_SuperClass_5a92::Get(p1)
        == BasicPersistent_SubClass_StrongPersistentPolicy::Get(p2) as *mut SuperClass
}

pub unsafe fn op_ne_GCed_3762(
    p1: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    p2: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
) -> bool {
    !op_eq_GCed_93cb(p1, p2)
}

pub unsafe fn op_ne_GCed_6946(
    p1: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
    p2: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
) -> bool {
    !op_eq_GCed_7dce(p1, p2)
}

pub unsafe fn op_ne_GCed_e58b(
    p1: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    p2: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
) -> bool {
    !op_eq_GCed_ed06(p1, p2)
}

pub unsafe fn op_ne_GCed_2ba5(
    p1: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
    p2: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
) -> bool {
    !op_eq_GCed_c751(p1, p2)
}

pub unsafe fn op_eq_GCed_1413(
    m: *const BasicMember_GCed_2600,
    p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
) -> bool {
    BasicMember_GCed_2600::Get(m) == internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4::Get(p)
}

pub unsafe fn op_eq_GCed_610a(
    m: *const BasicMember_GCed_2600,
    p: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
) -> bool {
    BasicMember_GCed_2600::Get(m) == internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9::Get(p)
}

pub unsafe fn op_eq_GCed_7a69(
    m: *const BasicMember_GCed_d180,
    p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
) -> bool {
    BasicMember_GCed_d180::Get(m) == internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4::Get(p)
}

pub unsafe fn op_eq_GCed_0e16(
    m: *const BasicMember_GCed_d180,
    p: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
) -> bool {
    BasicMember_GCed_d180::Get(m) == internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9::Get(p)
}

pub unsafe fn op_eq_GCed_ca3b(
    m: *const BasicMember_GCed_1d24,
    p: *const internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4,
) -> bool {
    BasicMember_GCed_1d24::Get(m) == internal_BasicPersistent_GCed_StrongPersistentPolicy_cfae4::Get(p)
}

pub unsafe fn op_eq_GCed_b478(
    m: *const BasicMember_GCed_1d24,
    p: *const internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9,
) -> bool {
    BasicMember_GCed_1d24::Get(m) == internal_BasicPersistent_GCed_WeakPersistentPolicy_648e9::Get(p)
}
