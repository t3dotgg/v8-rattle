// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/persistent.h

use crate::include::cppgc::internal::persistent_node::{PersistentNode, PersistentRegion};
use crate::include::cppgc::internal::pointer_policies::{KeepLocationPolicy, StrongPersistentPolicy, WeakPersistentPolicy};
use crate::include::cppgc::persistent::{
    BasicPersistent, BasicPersistent_1e16, BasicPersistent_3387, BasicPersistent_3820, BasicPersistent_73b6,
    BasicPersistent_7b03, BasicPersistent_7c3f, BasicPersistent_9da4, BasicPersistent_GCedHolder_GCed_7fe2,
    BasicPersistent_GCedHolder_Mixin_1b77, BasicPersistent_GCed_131072_161b,
    BasicPersistent_GCed_1_StrongPersistentPolicy, BasicPersistent_GCed_240_StrongPersistentPolicy,
    BasicPersistent_GCed_256_StrongPersistentPolicy, BasicPersistent_GCed_8_StrongPersistentPolicy,
    BasicPersistent_Large_StrongPersistentPolicy, BasicPersistent_SimpleGCed_16_0d75,
    BasicPersistent_Small_StrongPersistentPolicy, BasicPersistent_aa38, BasicPersistent_b189, BasicPersistent_f07d,
    PersistentBase,
};
use crate::include::cppgc::sentinel_pointer::{SentinelPointer, kSentinelPointer};
use crate::include::cppgc::visitor::RootVisitor;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::source_location::source_location;
use crate::opaque::IncompleteType;
use crate::src::execution::microtask_queue::MicrotaskQueue;
use crate::test_::unittests::copies::lib::source_location::{
    __Cr_source_location___impl_value_ddb3f, __Cr_source_location___impl_value_e8fb9,
};
use crate::test_::unittests::heap::cppgc::allocation_unittest::{LargeSampledObject, MovableSampledHolder};
use crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::{
    ConcurrentlyTraceable, GCedHolder, GCedWithCallback, NotConcurrentlyTraceable, WeakTableHolder,
};
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{
    EphemeronHolder, EphemeronHolderForKeyWithCallback, EphemeronHolderWithMixins,
};
use crate::test_::unittests::heap::cppgc::heap_unittest::{Cloner, Foo};
use crate::test_::unittests::heap::cppgc::marker_unittest::{Holder, ObjectWithEphemeronPair};
use crate::test_::unittests::heap::cppgc::marking_verifier_unittest::Holder_GCedWithCallbackAndChild;
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithInConstructionCallback, Mixin, MixinWithInConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::member_unittest::{DerivedGCed, GCedWithConstWeakMember, GCedWithMembers};
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    GCedWithCustomWeakCallback, GCedWithInlinedArray, InConstructionWithYoungRef, NestedInConstructionWithYoungRef_0,
    SimpleGCed,
};
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{
    Child, DestructionCounter, GCed, Parent, TraceCounter,
};
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{GCedWithMixin, LinkedNode};
use crate::test_::unittests::heap::cppgc::workloads_unittest::{DynamicallySizedObject, PointsBack, SubClass, SuperClass};
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    BaseWithoutName, CompactableGCed, CompactableHolder, EphemeronContainer, EphemeronKey, ExternalDataWithJSRef,
    GCedWithCppHeapExternalJSRef, GCedWithDynamicName, GCedWithJSRef, GCedWithWeakMember, WrappedContext,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{GCedWithHeapRef, Wrappable, WrappedData};

/// The basic class from which all Persistent classes are generated.
impl rt::Destroy for BasicPersistent<GCed, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<GCed, StrongPersistentPolicy>) {
        BasicPersistent::<GCed, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<GCed, WeakPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<GCed, WeakPersistentPolicy>) {
        BasicPersistent::<GCed, WeakPersistentPolicy>::internal_dtor_04591(this)
    }
}

impl rt::Destroy for BasicPersistent<GCedWithMembers, WeakPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<GCedWithMembers, WeakPersistentPolicy>) {
        BasicPersistent::<GCedWithMembers, WeakPersistentPolicy>::internal_dtor_04591(this)
    }
}

impl rt::Destroy for BasicPersistent<MovableSampledHolder, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<MovableSampledHolder, StrongPersistentPolicy>) {
        BasicPersistent::<MovableSampledHolder, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<Child, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<Child, StrongPersistentPolicy>) {
        BasicPersistent::<Child, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<Child, WeakPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<Child, WeakPersistentPolicy>) {
        BasicPersistent::<Child, WeakPersistentPolicy>::internal_dtor_04591(this)
    }
}

impl rt::Destroy for BasicPersistent<Cloner, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<Cloner, StrongPersistentPolicy>) {
        BasicPersistent::<Cloner, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<Cloner, WeakPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<Cloner, WeakPersistentPolicy>) {
        BasicPersistent::<Cloner, WeakPersistentPolicy>::internal_dtor_04591(this)
    }
}

impl rt::Destroy for BasicPersistent_3820 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_3820) { BasicPersistent_3820::internal_dtor_5e6fd(this) }
}

impl rt::Destroy for BasicPersistent_7c3f {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_7c3f) { BasicPersistent_7c3f::internal_dtor_5e6fd(this) }
}

impl rt::Destroy for BasicPersistent_73b6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_73b6) { BasicPersistent_73b6::internal_dtor_5e6fd(this) }
}

impl rt::Destroy for BasicPersistent<DerivedGCed, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<DerivedGCed, StrongPersistentPolicy>) {
        BasicPersistent::<DerivedGCed, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy
    for BasicPersistent<
        crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed,
        StrongPersistentPolicy,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut BasicPersistent<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed,
            StrongPersistentPolicy,
        >,
    ) {
        BasicPersistent::<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed,
            StrongPersistentPolicy,
        >::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<DerivedGCed, WeakPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<DerivedGCed, WeakPersistentPolicy>) {
        BasicPersistent::<DerivedGCed, WeakPersistentPolicy>::internal_dtor_04591(this)
    }
}

impl rt::Destroy
    for BasicPersistent<
        crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed,
        WeakPersistentPolicy,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut BasicPersistent<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed,
            WeakPersistentPolicy,
        >,
    ) {
        BasicPersistent::<
            crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed,
            WeakPersistentPolicy,
        >::internal_dtor_04591(this)
    }
}

impl rt::Destroy for BasicPersistent<DestructionCounter, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<DestructionCounter, StrongPersistentPolicy>) {
        BasicPersistent::<DestructionCounter, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<DestructionCounter, WeakPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<DestructionCounter, WeakPersistentPolicy>) {
        BasicPersistent::<DestructionCounter, WeakPersistentPolicy>::internal_dtor_04591(this)
    }
}

impl rt::Destroy for BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy>) {
        BasicPersistent::<DynamicallySizedObject, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<EphemeronHolder, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<EphemeronHolder, StrongPersistentPolicy>) {
        BasicPersistent::<EphemeronHolder, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy>) {
        BasicPersistent::<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<EphemeronHolderWithMixins, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<EphemeronHolderWithMixins, StrongPersistentPolicy>) {
        BasicPersistent::<EphemeronHolderWithMixins, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<Foo, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<Foo, StrongPersistentPolicy>) {
        BasicPersistent::<Foo, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy
    for BasicPersistent<crate::test_::unittests::heap::cppgc::marker_unittest::GCed, StrongPersistentPolicy>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut BasicPersistent<crate::test_::unittests::heap::cppgc::marker_unittest::GCed, StrongPersistentPolicy>,
    ) {
        BasicPersistent::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy
    for BasicPersistent<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed, StrongPersistentPolicy>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut BasicPersistent<
            crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed,
            StrongPersistentPolicy,
        >,
    ) {
        BasicPersistent::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy
    for BasicPersistent<
        crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
        StrongPersistentPolicy,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut BasicPersistent<
            crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
            StrongPersistentPolicy,
        >,
    ) {
        BasicPersistent::<
            crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
            StrongPersistentPolicy,
        >::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy
    for BasicPersistent<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed, StrongPersistentPolicy>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut BasicPersistent<
            crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
            StrongPersistentPolicy,
        >,
    ) {
        BasicPersistent::<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy
    for BasicPersistent<crate::test_::unittests::heap::cppgc::member_unittest::GCed, StrongPersistentPolicy>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut BasicPersistent<crate::test_::unittests::heap::cppgc::member_unittest::GCed, StrongPersistentPolicy>,
    ) {
        BasicPersistent::<crate::test_::unittests::heap::cppgc::member_unittest::GCed, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy
    for BasicPersistent<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed, StrongPersistentPolicy>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut BasicPersistent<
            crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed,
            StrongPersistentPolicy,
        >,
    ) {
        BasicPersistent::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy
    for BasicPersistent<crate::test_::unittests::heap::cppgc::member_unittest::GCed, WeakPersistentPolicy>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut BasicPersistent<crate::test_::unittests::heap::cppgc::member_unittest::GCed, WeakPersistentPolicy>,
    ) {
        BasicPersistent::<crate::test_::unittests::heap::cppgc::member_unittest::GCed, WeakPersistentPolicy>::internal_dtor_04591(this)
    }
}

impl rt::Destroy
    for BasicPersistent<crate::test_::unittests::heap::cppgc::marker_unittest::GCed, WeakPersistentPolicy>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut BasicPersistent<crate::test_::unittests::heap::cppgc::marker_unittest::GCed, WeakPersistentPolicy>,
    ) {
        BasicPersistent::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed, WeakPersistentPolicy>::internal_dtor_04591(this)
    }
}

impl rt::Destroy
    for BasicPersistent<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed, WeakPersistentPolicy>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut BasicPersistent<
            crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed,
            WeakPersistentPolicy,
        >,
    ) {
        BasicPersistent::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed, WeakPersistentPolicy>::internal_dtor_04591(this)
    }
}

impl rt::Destroy
    for BasicPersistent<crate::test_::unittests::heap::cppgc::testing_unittest::GCed, WeakPersistentPolicy>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut BasicPersistent<crate::test_::unittests::heap::cppgc::testing_unittest::GCed, WeakPersistentPolicy>,
    ) {
        BasicPersistent::<crate::test_::unittests::heap::cppgc::testing_unittest::GCed, WeakPersistentPolicy>::internal_dtor_04591(this)
    }
}

impl rt::Destroy for BasicPersistent_GCed_1_StrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_GCed_1_StrongPersistentPolicy) {
        BasicPersistent_GCed_1_StrongPersistentPolicy::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent_GCed_240_StrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_GCed_240_StrongPersistentPolicy) {
        BasicPersistent_GCed_240_StrongPersistentPolicy::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent_GCed_256_StrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_GCed_256_StrongPersistentPolicy) {
        BasicPersistent_GCed_256_StrongPersistentPolicy::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent_9da4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_9da4) { BasicPersistent_9da4::internal_dtor_5e6fd(this) }
}

impl rt::Destroy for BasicPersistent_GCedHolder_GCed_7fe2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_GCedHolder_GCed_7fe2) {
        BasicPersistent_GCedHolder_GCed_7fe2::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent_1e16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_1e16) { BasicPersistent_1e16::internal_dtor_5e6fd(this) }
}

impl rt::Destroy for BasicPersistent_GCedHolder_Mixin_1b77 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_GCedHolder_Mixin_1b77) {
        BasicPersistent_GCedHolder_Mixin_1b77::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent_7b03 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_7b03) { BasicPersistent_7b03::internal_dtor_5e6fd(this) }
}

impl rt::Destroy for BasicPersistent<GCedWithConstWeakMember, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<GCedWithConstWeakMember, StrongPersistentPolicy>) {
        BasicPersistent::<GCedWithConstWeakMember, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<GCedWithCustomWeakCallback, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<GCedWithCustomWeakCallback, StrongPersistentPolicy>) {
        BasicPersistent::<GCedWithCustomWeakCallback, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<GCedWithInConstructionCallback, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<GCedWithInConstructionCallback, StrongPersistentPolicy>) {
        BasicPersistent::<GCedWithInConstructionCallback, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent_f07d {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_f07d) { BasicPersistent_f07d::internal_dtor_5e6fd(this) }
}

impl rt::Destroy for BasicPersistent_b189 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_b189) { BasicPersistent_b189::internal_dtor_5e6fd(this) }
}

impl rt::Destroy for BasicPersistent<GCedWithMembers, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<GCedWithMembers, StrongPersistentPolicy>) {
        BasicPersistent::<GCedWithMembers, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<GCedWithMixin, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<GCedWithMixin, StrongPersistentPolicy>) {
        BasicPersistent::<GCedWithMixin, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<Holder, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<Holder, StrongPersistentPolicy>) {
        BasicPersistent::<Holder, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<Holder_GCedWithCallbackAndChild, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<Holder_GCedWithCallbackAndChild, StrongPersistentPolicy>) {
        BasicPersistent::<Holder_GCedWithCallbackAndChild, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent_3387 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_3387) { BasicPersistent_3387::internal_dtor_5e6fd(this) }
}

impl rt::Destroy for BasicPersistent_aa38 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_aa38) { BasicPersistent_aa38::internal_dtor_5e6fd(this) }
}

impl rt::Destroy for BasicPersistent<IncompleteType, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<IncompleteType, StrongPersistentPolicy>) {
        BasicPersistent::<IncompleteType, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<IncompleteType, WeakPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<IncompleteType, WeakPersistentPolicy>) {
        BasicPersistent::<IncompleteType, WeakPersistentPolicy>::internal_dtor_04591(this)
    }
}

impl rt::Destroy for BasicPersistent<LargeSampledObject, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<LargeSampledObject, StrongPersistentPolicy>) {
        BasicPersistent::<LargeSampledObject, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<LinkedNode, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<LinkedNode, StrongPersistentPolicy>) {
        BasicPersistent::<LinkedNode, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<Mixin, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<Mixin, StrongPersistentPolicy>) {
        BasicPersistent::<Mixin, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<Mixin, WeakPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<Mixin, WeakPersistentPolicy>) {
        BasicPersistent::<Mixin, WeakPersistentPolicy>::internal_dtor_04591(this)
    }
}

impl rt::Destroy for BasicPersistent<MixinWithInConstructionCallback, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<MixinWithInConstructionCallback, StrongPersistentPolicy>) {
        BasicPersistent::<MixinWithInConstructionCallback, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<NestedInConstructionWithYoungRef_0, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<NestedInConstructionWithYoungRef_0, StrongPersistentPolicy>) {
        BasicPersistent::<NestedInConstructionWithYoungRef_0, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<ObjectWithEphemeronPair, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<ObjectWithEphemeronPair, StrongPersistentPolicy>) {
        BasicPersistent::<ObjectWithEphemeronPair, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<Parent, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<Parent, StrongPersistentPolicy>) {
        BasicPersistent::<Parent, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<Parent, WeakPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<Parent, WeakPersistentPolicy>) {
        BasicPersistent::<Parent, WeakPersistentPolicy>::internal_dtor_04591(this)
    }
}

impl rt::Destroy for BasicPersistent<PointsBack, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<PointsBack, StrongPersistentPolicy>) {
        BasicPersistent::<PointsBack, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent_Large_StrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_Large_StrongPersistentPolicy) {
        BasicPersistent_Large_StrongPersistentPolicy::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent_SimpleGCed_16_0d75 {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_SimpleGCed_16_0d75) {
        BasicPersistent_SimpleGCed_16_0d75::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent_Small_StrongPersistentPolicy {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent_Small_StrongPersistentPolicy) {
        BasicPersistent_Small_StrongPersistentPolicy::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<SubClass, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<SubClass, StrongPersistentPolicy>) {
        BasicPersistent::<SubClass, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<SuperClass, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<SuperClass, StrongPersistentPolicy>) {
        BasicPersistent::<SuperClass, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<TraceCounter, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<TraceCounter, StrongPersistentPolicy>) {
        BasicPersistent::<TraceCounter, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<TraceCounter, WeakPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<TraceCounter, WeakPersistentPolicy>) {
        BasicPersistent::<TraceCounter, WeakPersistentPolicy>::internal_dtor_04591(this)
    }
}

impl rt::Destroy for BasicPersistent<WeakTableHolder, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<WeakTableHolder, StrongPersistentPolicy>) {
        BasicPersistent::<WeakTableHolder, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<BaseWithoutName, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<BaseWithoutName, StrongPersistentPolicy>) {
        BasicPersistent::<BaseWithoutName, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<ExternalDataWithJSRef, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<ExternalDataWithJSRef, StrongPersistentPolicy>) {
        BasicPersistent::<ExternalDataWithJSRef, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy
    for BasicPersistent<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed, StrongPersistentPolicy>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut BasicPersistent<
            crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed,
            StrongPersistentPolicy,
        >,
    ) {
        BasicPersistent::<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy
    for BasicPersistent<
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
        StrongPersistentPolicy,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut BasicPersistent<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
            StrongPersistentPolicy,
        >,
    ) {
        BasicPersistent::<
            crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
            StrongPersistentPolicy,
        >::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy>) {
        BasicPersistent::<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<GCedWithDynamicName, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<GCedWithDynamicName, StrongPersistentPolicy>) {
        BasicPersistent::<GCedWithDynamicName, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<GCedWithHeapRef, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<GCedWithHeapRef, StrongPersistentPolicy>) {
        BasicPersistent::<GCedWithHeapRef, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<GCedWithJSRef, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<GCedWithJSRef, StrongPersistentPolicy>) {
        BasicPersistent::<GCedWithJSRef, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<Wrappable, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<Wrappable, StrongPersistentPolicy>) {
        BasicPersistent::<Wrappable, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy
    for BasicPersistent<
        crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable,
        StrongPersistentPolicy,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut BasicPersistent<
            crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable,
            StrongPersistentPolicy,
        >,
    ) {
        BasicPersistent::<
            crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable,
            StrongPersistentPolicy,
        >::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<Wrappable, WeakPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<Wrappable, WeakPersistentPolicy>) {
        BasicPersistent::<Wrappable, WeakPersistentPolicy>::internal_dtor_04591(this)
    }
}

impl rt::Destroy for BasicPersistent<WrappedContext, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<WrappedContext, StrongPersistentPolicy>) {
        BasicPersistent::<WrappedContext, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<WrappedData, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<WrappedData, StrongPersistentPolicy>) {
        BasicPersistent::<WrappedData, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<CompactableGCed, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<CompactableGCed, StrongPersistentPolicy>) {
        BasicPersistent::<CompactableGCed, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<CompactableHolder, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<CompactableHolder, StrongPersistentPolicy>) {
        BasicPersistent::<CompactableHolder, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<EphemeronContainer, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<EphemeronContainer, StrongPersistentPolicy>) {
        BasicPersistent::<EphemeronContainer, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<GCedWithWeakMember, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<GCedWithWeakMember, StrongPersistentPolicy>) {
        BasicPersistent::<GCedWithWeakMember, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl rt::Destroy for BasicPersistent<MicrotaskQueue, StrongPersistentPolicy> {
    #[inline(always)]
    unsafe fn destroy(this: *mut BasicPersistent<MicrotaskQueue, StrongPersistentPolicy>) {
        BasicPersistent::<MicrotaskQueue, StrongPersistentPolicy>::internal_dtor_5e6fd(this)
    }
}

impl BasicPersistent<GCed, StrongPersistentPolicy> {
    /// Raw value constructors.
    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_62997(this: *mut Self, raw: *const GCed, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_e9377),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_fc7ac(this: *mut Self, raw: *mut GCed, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_d2c1a),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_GCed_ref_SourceLocation_58e86(this: *mut Self, raw: *mut GCed, loc: SourceLocation) {
        Self::internal_ctor_GCed_ptr_SourceLocation_fc7ac(this, raw, loc);
    }

    /// Copy ctor.
    #[inline]
    pub unsafe fn ctor_BasicPersistent_GCed_StrongPersistentPolicy_ref(
        this: *mut Self,
        other: *const Self,
        loc: SourceLocation,
    ) {
        Self::internal_ctor_GCed_ptr_SourceLocation_fc7ac(this, Self::internal_Get_const_4bcfd(other), loc);
    }

    /// Heterogeneous ctor.
    #[inline]
    pub unsafe fn ctor_GCed_a2c3(
        this: *mut Self,
        other: *const BasicPersistent<GCed, WeakPersistentPolicy>,
        loc: SourceLocation,
    ) {
        Self::internal_ctor_GCed_ptr_SourceLocation_fc7ac(
            this,
            BasicPersistent::<GCed, WeakPersistentPolicy>::internal_Get_const_4bcfd(other),
            loc,
        );
    }

    /// Copy assignment.
    #[inline]
    pub unsafe fn op_assign_BasicPersistent_GCed_StrongPersistentPolicy_ref(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        Self::internal_op_assign_GCed_ptr_c1b2a(this, Self::internal_Get_const_4bcfd(other))
    }

    #[inline]
    pub unsafe fn op_assign_GCed_28d1(
        this: *mut Self,
        other: *const BasicPersistent<GCed, WeakPersistentPolicy>,
    ) -> *mut Self {
        Self::internal_op_assign_GCed_ptr_c1b2a(
            this,
            BasicPersistent::<GCed, WeakPersistentPolicy>::internal_Get_const_4bcfd(other),
        )
    }

    #[inline]
    pub unsafe fn internal_op_assign_GCed_ptr_c1b2a(this: *mut Self, other: *mut GCed) -> *mut Self {
        Self::internal_Assign_GCed_ptr_07a1b(this, other);
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_SentinelPointer_6895f(this: *mut Self, s: SentinelPointer) -> *mut Self {
        Self::internal_Assign_GCed_ptr_07a1b(this, s.internal_to_GCed_ptr_const_25_c5b67::<GCed>());
        this
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_e9377(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_c6e0(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_d2c1a(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_4a12(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn internal_Assign_GCed_ptr_07a1b(this: *mut Self, ptr: *mut GCed) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.internal_to_GCed_ptr_const_25_c5b67::<GCed>() {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_d2c1a),
            ),
        );
    }
}

impl BasicPersistent<GCed, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_1cdc0(this: *mut Self, raw: *const GCed, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_a42ff),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_9a774(this: *mut Self, raw: *mut GCed, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_3638b),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_GCed_ref_SourceLocation_44f9d(this: *mut Self, raw: *mut GCed, loc: SourceLocation) {
        Self::internal_ctor_GCed_ptr_SourceLocation_9a774(this, raw, loc);
    }

    #[inline]
    pub unsafe fn ctor_BasicPersistent_GCed_WeakPersistentPolicy_ref(
        this: *mut Self,
        other: *const Self,
        loc: SourceLocation,
    ) {
        Self::internal_ctor_GCed_ptr_SourceLocation_9a774(this, Self::internal_Get_const_4bcfd(other), loc);
    }

    #[inline]
    pub unsafe fn ctor_GCed_c6ed(
        this: *mut Self,
        other: *const BasicPersistent<GCed, StrongPersistentPolicy>,
        loc: SourceLocation,
    ) {
        Self::internal_ctor_GCed_ptr_SourceLocation_9a774(
            this,
            BasicPersistent::<GCed, StrongPersistentPolicy>::internal_Get_const_4bcfd(other),
            loc,
        );
    }

    #[inline]
    pub unsafe fn op_assign_BasicPersistent_GCed_WeakPersistentPolicy_ref(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        Self::internal_op_assign_GCed_ptr_1ed9c(this, Self::internal_Get_const_4bcfd(other))
    }

    #[inline]
    pub unsafe fn op_assign_GCed_bebd(
        this: *mut Self,
        other: *const BasicPersistent<GCed, StrongPersistentPolicy>,
    ) -> *mut Self {
        Self::internal_op_assign_GCed_ptr_1ed9c(
            this,
            BasicPersistent::<GCed, StrongPersistentPolicy>::internal_Get_const_4bcfd(other),
        )
    }

    #[inline]
    pub unsafe fn internal_op_assign_GCed_ptr_1ed9c(this: *mut Self, other: *mut GCed) -> *mut Self {
        Self::internal_Assign_GCed_ptr_5cdd8(this, other);
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_mutrtcvoid_1be5b(this: *mut Self, p1: *mut rt::c_void) -> *mut Self {
        Self::internal_Clear_d48cd(this);
        this
    }

    #[inline]
    pub unsafe fn internal_op_assign_SentinelPointer_e10ad(this: *mut Self, s: SentinelPointer) -> *mut Self {
        Self::internal_Assign_GCed_ptr_5cdd8(this, s.internal_to_GCed_ptr_const_25_c5b67::<GCed>());
        this
    }

    #[inline]
    pub unsafe fn internal_Release_fae19(this: *mut Self) -> *mut GCed {
        let result = Self::internal_Get_const_4bcfd(this);
        Self::internal_Clear_d48cd(this);
        result
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_a42ff(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_49f2(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_3638b(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_ddef(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn internal_Assign_GCed_ptr_5cdd8(this: *mut Self, ptr: *mut GCed) {
        if Self::IsValid(this) {
            if !ptr.is_null() && ptr != kSentinelPointer.internal_to_GCed_ptr_const_25_c5b67::<GCed>() {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_3638b),
            ),
        );
    }
}

impl BasicPersistent<GCedWithMembers, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_GCedWithMembers_ptr_SourceLocation_41d28(
        this: *mut Self,
        raw: *const GCedWithMembers,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_702a3),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_to_bool_const_b12c8(this: *const Self) -> bool {
        !Self::internal_Get_const_7d537(this).is_null()
    }

    /// Historically we allow implicit conversions to T*.
    /// NOLINTNEXTLINE
    #[inline]
    pub unsafe fn to_GCedWithMembers_ptr(this: *const Self) -> *const GCedWithMembers {
        Self::internal_Get_const_7d537(this)
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_702a3(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_95b2(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<MovableSampledHolder, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_MovableSampledHolder_ptr(this: *mut Self, raw: *mut MovableSampledHolder, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_43778),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_43778(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_fc29(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Child, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_Child_ptr_SourceLocation_9c332(this: *mut Self, raw: *mut Child, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_27937),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_27937(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_95b0(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Child, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_Child_ptr_SourceLocation_bcd68(this: *mut Self, raw: *mut Child, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_75150),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_75150(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_0be5(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Cloner, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_Cloner_Persistent_ptr(this: *mut Self, raw: *mut Cloner, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_7a0e2),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor_Cloner_WeakPersistent_ptr(this: *mut Self, raw: *mut Cloner, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_cd615),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor_Cloner_CrossThreadPersistent_ptr(this: *mut Self, raw: *mut Cloner, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_0c30b),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor_Cloner_WeakCrossThreadPersistent_ptr(this: *mut Self, raw: *mut Cloner, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_e1ad3),
            ),
        );
    }

    #[inline]
    pub unsafe fn op_assign_Cloner_Persistent_ptr(this: *mut Self, other: *mut Cloner) -> *mut Self {
        Self::Assign_Cloner_Persistent_ptr(this, other);
        this
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_7a0e2(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_878b(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_cd615(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_72d3(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_0c30b(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_9f1d(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_e1ad3(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_73c1(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn Assign_Cloner_Persistent_ptr(this: *mut Self, ptr: *mut Cloner) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_7a0e2),
            ),
        );
    }
}

impl BasicPersistent_3820 {
    #[inline]
    pub unsafe fn ctor_CompactableHolder_10_ptr(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableHolder<10, 10>,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_0d7dc),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_0d7dc(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_8a30(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_7c3f {
    #[inline]
    pub unsafe fn ctor_CompactableHolder_1_ptr(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableHolder<1, 1>,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_57400),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_57400(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_e7ae(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_73b6 {
    #[inline]
    pub unsafe fn ctor_CompactableHolder_3_ptr(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableHolder<3, 3>,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_1d848),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_1d848(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_7e96(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<DerivedGCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_DerivedGCed_ptr_SourceLocation_fa660(
        this: *mut Self,
        raw: *mut DerivedGCed,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_84742),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_84742(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_3565(root_visitor, ptr as *const Self);
    }
}

impl
    BasicPersistent<
        crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed,
        StrongPersistentPolicy,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_DerivedGCed_ptr_SourceLocation_a1883(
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_260cc),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_260cc(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_8aae(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<DerivedGCed, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_DerivedGCed_ptr_SourceLocation_862e5(
        this: *mut Self,
        raw: *mut DerivedGCed,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_5e518),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_5e518(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_6135(root_visitor, ptr as *const Self);
    }
}

impl
    BasicPersistent<crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed, WeakPersistentPolicy>
{
    #[inline]
    pub unsafe fn internal_ctor_DerivedGCed_ptr_SourceLocation_c2488(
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_a38ee),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_a38ee(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_4775(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<DestructionCounter, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_DestructionCounter_ptr(this: *mut Self, raw: *mut DestructionCounter, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_066f9),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_066f9(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_1a0b(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<DynamicallySizedObject, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_DynamicallySizedObject_ptr(
        this: *mut Self,
        raw: *mut DynamicallySizedObject,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_f32d6),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_f32d6(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_8a20(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<EphemeronHolder, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_EphemeronHolder_ptr(this: *mut Self, raw: *mut EphemeronHolder, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_4a61d),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_4a61d(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_20b9(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<EphemeronHolderWithMixins, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_EphemeronHolderWithMixins_ptr(
        this: *mut Self,
        raw: *mut EphemeronHolderWithMixins,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_17997),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_17997(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_78e0(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Foo, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_Foo_ptr(this: *mut Self, raw: *mut Foo, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_34237),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_34237(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_4454(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<crate::test_::unittests::heap::cppgc::marker_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_225d6(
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_04c14),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_04c14(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_64ec(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_f348b(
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_cae14),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_cae14(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_3206(root_visitor, ptr as *const Self);
    }
}

impl
    BasicPersistent<
        crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
        StrongPersistentPolicy,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_e636c(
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_0fbe4),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_ctor_GCed_ref_SourceLocation_82996(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
        loc: SourceLocation,
    ) {
        Self::internal_ctor_GCed_ptr_SourceLocation_e636c(this, raw, loc);
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_0fbe4(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_9932(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_e0dd2(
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_291be),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_291be(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_89a9(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<crate::test_::unittests::heap::cppgc::member_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_304be(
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_39056),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_39056(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_44e3(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_98e51(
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_c02f7),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_c02f7(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_94b6(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<crate::test_::unittests::heap::cppgc::member_unittest::GCed, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_8ff68(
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_592a5),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_592a5(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_1e5e(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<crate::test_::unittests::heap::cppgc::marker_unittest::GCed, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_873df(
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_775e5),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor_GCed_2f9e(
        this: *mut Self,
        other: *const BasicPersistent<
            crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
            StrongPersistentPolicy,
        >,
        loc: SourceLocation,
    ) {
        Self::internal_ctor_GCed_ptr_SourceLocation_873df(this, BasicPersistent::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed, StrongPersistentPolicy>::internal_Get_const_4bcfd(other), loc);
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_775e5(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_02b8(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_2b50a(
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_074ca),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_074ca(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_2267(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<crate::test_::unittests::heap::cppgc::testing_unittest::GCed, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_3b563(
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_f0286),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_f0286(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_ca77(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_GCed_1_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn ctor_GCed_1_ptr(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::heap_statistics_collector_unittest::GCed<1>,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_12a86),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_12a86(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_fc4f(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_GCed_240_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn ctor_GCed_240_ptr(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<240>,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_9ce4b),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_9ce4b(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_bc8f(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_GCed_256_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn ctor_GCed_256_ptr(
        this: *mut Self,
        raw: *mut crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed<256>,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_3e7a1),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_3e7a1(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_74d9(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_9da4 {
    #[inline]
    pub unsafe fn ctor_GCedHolder_ConcurrentlyTraceable_ptr(
        this: *mut Self,
        raw: *mut GCedHolder<ConcurrentlyTraceable>,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_55cb5),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_55cb5(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_19df(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_GCedHolder_GCed_7fe2 {
    #[inline]
    pub unsafe fn ctor_GCedHolder_GCed_ptr(
        this: *mut Self,
        raw: *mut GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_6a015),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_6a015(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_0796(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_1e16 {
    #[inline]
    pub unsafe fn ctor_GCedHolder_GCedWithCallback_ptr(
        this: *mut Self,
        raw: *mut GCedHolder<GCedWithCallback>,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_6a997),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_6a997(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_a955(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_GCedHolder_Mixin_1b77 {
    #[inline]
    pub unsafe fn ctor_GCedHolder_Mixin_ptr(
        this: *mut Self,
        raw: *mut GCedHolder<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::Mixin>,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_7c1ee),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_7c1ee(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_f44b(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_7b03 {
    #[inline]
    pub unsafe fn ctor_GCedHolder_NotConcurrentlyTraceable_ptr(
        this: *mut Self,
        raw: *mut GCedHolder<NotConcurrentlyTraceable>,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_50ed3),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_50ed3(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_e37e(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedWithConstWeakMember, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_GCedWithConstWeakMember_ptr(
        this: *mut Self,
        raw: *mut GCedWithConstWeakMember,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_02130),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_02130(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_5d92(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedWithCustomWeakCallback, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_GCedWithCustomWeakCallback_ptr(
        this: *mut Self,
        raw: *mut GCedWithCustomWeakCallback,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_7cd8c),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_7cd8c(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_fa48(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedWithInConstructionCallback, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_GCedWithInConstructionCallback_ptr(
        this: *mut Self,
        raw: *mut GCedWithInConstructionCallback,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_249b7),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_249b7(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_02bf(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_f07d {
    #[inline]
    pub unsafe fn ctor_GCedWithInlinedArray_Large_ptr(
        this: *mut Self,
        raw: *mut GCedWithInlinedArray<SimpleGCed<131072>>,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_60afd),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_60afd(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_88c3(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_b189 {
    #[inline]
    pub unsafe fn ctor_GCedWithInlinedArray_Small_ptr(
        this: *mut Self,
        raw: *mut GCedWithInlinedArray<SimpleGCed<64>>,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_bf9d4),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_bf9d4(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_de86(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedWithMembers, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_GCedWithMembers_ptr_SourceLocation_823cf(
        this: *mut Self,
        raw: *mut GCedWithMembers,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_7efaf),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_7efaf(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_7762(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedWithMixin, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_GCedWithMixin_ptr(this: *mut Self, raw: *mut GCedWithMixin, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_4ec3e),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_4ec3e(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_727c(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Holder, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_Holder_ptr_SourceLocation_012ac(
        this: *mut Self,
        raw: *mut Holder,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_d5447),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_d5447(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_0594(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Holder_GCedWithCallbackAndChild, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_Holder_GCedWithCallbackAndChild_ptr(
        this: *mut Self,
        raw: *mut Holder_GCedWithCallbackAndChild,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_0809e),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_0809e(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_9d94(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_3387 {
    #[inline]
    pub unsafe fn ctor_InConstructionWithYoungRef_1_ptr(
        this: *mut Self,
        raw: *mut InConstructionWithYoungRef<1>,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_0c7c9),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_0c7c9(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_8900(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_aa38 {
    #[inline]
    pub unsafe fn ctor_InConstructionWithYoungRef_0_ptr(
        this: *mut Self,
        raw: *mut InConstructionWithYoungRef<0>,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_6466a),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_6466a(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_7337(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<LargeSampledObject, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_LargeSampledObject_ptr(this: *mut Self, raw: *mut LargeSampledObject, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_bc0da),
            ),
        );
    }

    #[inline]
    pub unsafe fn to_LargeSampledObject_ptr(this: *const Self) -> *mut LargeSampledObject {
        Self::internal_Get_const_4bcfd(this)
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_bc0da(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_17e5(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<LinkedNode, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_LinkedNode_ptr(this: *mut Self, raw: *mut LinkedNode, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_ea060),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_ea060(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_b89a(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Mixin, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_Mixin_ptr_SourceLocation_1730d(this: *mut Self, raw: *mut Mixin, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_50100),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_50100(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace::<Mixin>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Mixin, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_Mixin_ptr_SourceLocation_1f74b(this: *mut Self, raw: *mut Mixin, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_50acd),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_50acd(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_80fb(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<MixinWithInConstructionCallback, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_MixinWithInConstructionCallback_ptr(
        this: *mut Self,
        raw: *mut MixinWithInConstructionCallback,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_de4ac),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_de4ac(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace::<MixinWithInConstructionCallback>(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<NestedInConstructionWithYoungRef_0, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_NestedInConstructionWithYoungRef_0_ptr(
        this: *mut Self,
        raw: *mut NestedInConstructionWithYoungRef_0,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_cb5a1),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_cb5a1(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_76cb(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<ObjectWithEphemeronPair, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_ObjectWithEphemeronPair_ptr(
        this: *mut Self,
        raw: *mut ObjectWithEphemeronPair,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_ae711),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_ae711(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_82f7(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Parent, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_Parent_ptr_SourceLocation_45b2e(
        this: *mut Self,
        raw: *mut Parent,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_8a594),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor_Child_62c4(
        this: *mut Self,
        other: *const BasicPersistent<Child, StrongPersistentPolicy>,
        loc: SourceLocation,
    ) {
        Self::internal_ctor_Parent_ptr_SourceLocation_45b2e(
            this,
            BasicPersistent::<Child, StrongPersistentPolicy>::internal_Get_const_4bcfd(other) as *mut Parent,
            loc,
        );
    }

    #[inline]
    pub unsafe fn To_Child_c85d(ret: *mut BasicPersistent<Child, StrongPersistentPolicy>, this: *const Self) {
        BasicPersistent::<Child, StrongPersistentPolicy>::internal_ctor_Child_ptr_SourceLocation_9c332(
            ret,
            Self::internal_Get_const_4bcfd(this) as *mut Child,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_e8fb9.p() }),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_8a594(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_0db7(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Parent, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_Parent_ptr_SourceLocation_c191f(
        this: *mut Self,
        raw: *mut Parent,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_beccd),
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor_Child_eec9(
        this: *mut Self,
        other: *const BasicPersistent<Child, WeakPersistentPolicy>,
        loc: SourceLocation,
    ) {
        Self::internal_ctor_Parent_ptr_SourceLocation_c191f(
            this,
            BasicPersistent::<Child, WeakPersistentPolicy>::internal_Get_const_4bcfd(other) as *mut Parent,
            loc,
        );
    }

    #[inline]
    pub unsafe fn To_Child_ee1a(ret: *mut BasicPersistent<Child, WeakPersistentPolicy>, this: *const Self) {
        BasicPersistent::<Child, WeakPersistentPolicy>::internal_ctor_Child_ptr_SourceLocation_bcd68(
            ret,
            Self::internal_Get_const_4bcfd(this) as *mut Child,
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_ddb3f.p() }),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_beccd(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_9799(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<PointsBack, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_PointsBack_ptr(this: *mut Self, raw: *mut PointsBack, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_2719e),
            ),
        );
    }

    #[inline]
    pub unsafe fn to_PointsBack_ptr(this: *const Self) -> *mut PointsBack { Self::internal_Get_const_4bcfd(this) }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_2719e(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_7c56(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent_Large_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn ctor_Large_ptr(this: *mut Self, raw: *mut SimpleGCed<131072>, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_2fd87),
            ),
        );
    }

    #[inline]
    pub unsafe fn op_assign_Large_ptr(this: *mut Self, other: *mut SimpleGCed<131072>) -> *mut Self {
        Self::Assign_Large_ptr(this, other);
        this
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_2fd87(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_32d3(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn Assign_Large_ptr(this: *mut Self, ptr: *mut SimpleGCed<131072>) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_2fd87),
            ),
        );
    }
}

impl BasicPersistent_SimpleGCed_16_0d75 {
    #[inline]
    pub unsafe fn ctor_SimpleGCed_16_ptr(this: *mut Self, raw: *mut SimpleGCed<16>, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_98395),
            ),
        );
    }

    #[inline]
    pub unsafe fn op_assign_SimpleGCed_16_ptr(this: *mut Self, other: *mut SimpleGCed<16>) -> *mut Self {
        Self::Assign_SimpleGCed_16_ptr(this, other);
        this
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_98395(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_9335(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn Assign_SimpleGCed_16_ptr(this: *mut Self, ptr: *mut SimpleGCed<16>) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_98395),
            ),
        );
    }
}

impl BasicPersistent_Small_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn ctor_Small_ptr(this: *mut Self, raw: *mut SimpleGCed<64>, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_a17da),
            ),
        );
    }

    #[inline]
    pub unsafe fn op_assign_Small_ptr(this: *mut Self, other: *mut SimpleGCed<64>) -> *mut Self {
        Self::Assign_Small_ptr(this, other);
        this
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_a17da(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_5cfe(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn Assign_Small_ptr(this: *mut Self, ptr: *mut SimpleGCed<64>) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_a17da),
            ),
        );
    }
}

impl BasicPersistent<SubClass, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_SubClass_ptr(this: *mut Self, raw: *mut SubClass, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_3fac5),
            ),
        );
    }

    #[inline]
    pub unsafe fn to_SubClass_ptr(this: *const Self) -> *mut SubClass { Self::internal_Get_const_4bcfd(this) }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_3fac5(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_5a39(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<SuperClass, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_SuperClass_ptr(this: *mut Self, raw: *mut SuperClass, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_dfd06),
            ),
        );
    }

    #[inline]
    pub unsafe fn to_SuperClass_ptr(this: *const Self) -> *mut SuperClass { Self::internal_Get_const_4bcfd(this) }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_dfd06(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_2102(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<TraceCounter, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_TraceCounter_ptr_SourceLocation_c4204(
        this: *mut Self,
        raw: *mut TraceCounter,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_a64e3),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_a64e3(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_3f4e(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<TraceCounter, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_TraceCounter_ptr_SourceLocation_81097(
        this: *mut Self,
        raw: *mut TraceCounter,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_265a6),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_265a6(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_1a17(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<WeakTableHolder, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_WeakTableHolder_ptr(this: *mut Self, raw: *mut WeakTableHolder, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_b1af3),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_b1af3(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_0cca(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<BaseWithoutName, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_BaseWithoutName_ptr(this: *mut Self, raw: *mut BaseWithoutName, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_1aa5d),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_1aa5d(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_c707(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<ExternalDataWithJSRef, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_ExternalDataWithJSRef_ptr(
        this: *mut Self,
        raw: *mut ExternalDataWithJSRef,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_04e1e),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_04e1e(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_253e(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::GCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_d86ed(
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_5ffe3),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_5ffe3(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_90bc(root_visitor, ptr as *const Self);
    }
}

impl
    BasicPersistent<
        crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
        StrongPersistentPolicy,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_GCed_ptr_SourceLocation_1c99a(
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_db8df),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_db8df(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_abdb(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedWithCppHeapExternalJSRef, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_GCedWithCppHeapExternalJSRef_ptr_SourceLocation_26fe5(
        this: *mut Self,
        raw: *mut GCedWithCppHeapExternalJSRef,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_65212),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_65212(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_7e7f(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedWithDynamicName, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_GCedWithDynamicName_ptr(this: *mut Self, raw: *mut GCedWithDynamicName, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_3db89),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_3db89(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_5a0e(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedWithHeapRef, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_GCedWithHeapRef_ptr(this: *mut Self, raw: *mut GCedWithHeapRef, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_9fbdc),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_9fbdc(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_404b(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedWithJSRef, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_GCedWithJSRef_ptr(this: *mut Self, raw: *mut GCedWithJSRef, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_30eef),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_30eef(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_bd66(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Wrappable, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_Wrappable_ptr_SourceLocation_e7e28(
        this: *mut Self,
        raw: *mut Wrappable,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_84cbd),
            ),
        );
    }

    #[inline]
    pub unsafe fn op_assign_BasicPersistent_Wrappable_StrongPersistentPolicy_ref(
        this: *mut Self,
        other: *const Self,
    ) -> *mut Self {
        Self::op_assign_Wrappable_ptr(this, Self::internal_Get_const_4bcfd(other))
    }

    #[inline]
    pub unsafe fn op_assign_Wrappable_ptr(this: *mut Self, other: *mut Wrappable) -> *mut Self {
        Self::Assign_Wrappable_ptr(this, other);
        this
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_84cbd(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_f27f(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn Assign_Wrappable_ptr(this: *mut Self, ptr: *mut Wrappable) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_84cbd),
            ),
        );
    }
}

impl
    BasicPersistent<
        crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable,
        StrongPersistentPolicy,
    >
{
    #[inline]
    pub unsafe fn internal_ctor_Wrappable_ptr_SourceLocation_224f0(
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_13a12),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_13a12(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_aebb(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<Wrappable, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_Wrappable_ptr_SourceLocation_e7c1b(
        this: *mut Self,
        raw: *mut Wrappable,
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_a85ae),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_a85ae(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_ea3e(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<WrappedContext, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_WrappedContext_ptr(this: *mut Self, raw: *mut WrappedContext, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_22cf4),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_22cf4(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_2002(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<CompactableGCed, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_CompactableGCed_ptr(this: *mut Self, raw: *mut CompactableGCed, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_7a849),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_7a849(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_d1b7(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<CompactableHolder, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_CompactableHolder_ptr(this: *mut Self, raw: *mut CompactableHolder, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_b8674),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_b8674(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_3140(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<EphemeronContainer, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_EphemeronContainer_ptr(this: *mut Self, raw: *mut EphemeronContainer, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_f08bd),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_f08bd(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_6e7c(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<EphemeronKey, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_EphemeronKey_ptr(this: *mut Self, raw: *mut EphemeronKey, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_7a4f0),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_7a4f0(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_9aa1(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<GCedWithWeakMember, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn ctor_GCedWithWeakMember_ptr(this: *mut Self, raw: *mut GCedWithWeakMember, loc: SourceLocation) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_ca5f3),
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_ca5f3(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_0a38(root_visitor, ptr as *const Self);
    }
}

impl BasicPersistent<MicrotaskQueue, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn internal_ctor_MicrotaskQueue_ptr_SourceLocation_8f837(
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
                StrongPersistentPolicy::GetPersistentRegion(PersistentBase::GetValue(this as *const PersistentBase)),
                this as *mut rt::c_void,
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_1635b),
            ),
        );
    }
}

impl BasicPersistent<Cloner, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn op_assign_Cloner_WeakPersistent_ptr(this: *mut Self, other: *mut Cloner) -> *mut Self {
        Self::Assign_Cloner_WeakPersistent_ptr(this, other);
        this
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_ed29e(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_d8e1(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn Assign_Cloner_WeakPersistent_ptr(this: *mut Self, ptr: *mut Cloner) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_ed29e),
            ),
        );
    }
}

impl BasicPersistent<DestructionCounter, WeakPersistentPolicy> {
    #[inline]
    pub unsafe fn op_assign_DestructionCounter_ptr(this: *mut Self, other: *mut DestructionCounter) -> *mut Self {
        Self::Assign_DestructionCounter_ptr(this, other);
        this
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_9e076(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_6a25(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn Assign_DestructionCounter_ptr(this: *mut Self, ptr: *mut DestructionCounter) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_9e076),
            ),
        );
    }
}

impl BasicPersistent<EphemeronHolderForKeyWithCallback, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn op_assign_EphemeronHolderForKeyWithCallback_ptr(
        this: *mut Self,
        other: *mut EphemeronHolderForKeyWithCallback,
    ) -> *mut Self {
        Self::Assign_EphemeronHolderForKeyWithCallback_ptr(this, other);
        this
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_59cf4(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_4d0c(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn Assign_EphemeronHolderForKeyWithCallback_ptr(
        this: *mut Self,
        ptr: *mut EphemeronHolderForKeyWithCallback,
    ) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_59cf4),
            ),
        );
    }
}

impl BasicPersistent_GCed_131072_161b {
    #[inline]
    pub unsafe fn op_assign_GCed_131072_ptr(
        this: *mut Self,
        other: *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>,
    ) -> *mut Self {
        Self::Assign_GCed_131072_ptr(this, other);
        this
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_b3714(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_e241(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn Assign_GCed_131072_ptr(
        this: *mut Self,
        ptr: *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>,
    ) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_b3714),
            ),
        );
    }
}

impl BasicPersistent_GCed_8_StrongPersistentPolicy {
    #[inline]
    pub unsafe fn op_assign_GCed_8_ptr(
        this: *mut Self,
        other: *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>,
    ) -> *mut Self {
        Self::Assign_GCed_8_ptr(this, other);
        this
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_b348c(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_29a5(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn Assign_GCed_8_ptr(
        this: *mut Self,
        ptr: *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>,
    ) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_b348c),
            ),
        );
    }
}

impl BasicPersistent<WrappedData, StrongPersistentPolicy> {
    #[inline]
    pub unsafe fn op_assign_WrappedData_ptr(this: *mut Self, other: *mut WrappedData) -> *mut Self {
        Self::Assign_WrappedData_ptr(this, other);
        this
    }

    #[inline]
    pub unsafe fn internal_TraceAsRoot_RootVisitor_ref_void_ptr_0f03f(
        root_visitor: *mut RootVisitor,
        ptr: *const rt::c_void,
    ) {
        RootVisitor::Trace_5707(root_visitor, ptr as *const Self);
    }

    #[inline]
    pub unsafe fn Assign_WrappedData_ptr(this: *mut Self, ptr: *mut WrappedData) {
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
                Some(Self::internal_TraceAsRoot_RootVisitor_ref_void_ptr_0f03f),
            ),
        );
    }
}

pub unsafe fn op_eq_SuperClass_2751(
    p1: *const BasicPersistent<SuperClass, StrongPersistentPolicy>,
    p2: *const BasicPersistent<SubClass, StrongPersistentPolicy>,
) -> bool {
    BasicPersistent::<SuperClass, StrongPersistentPolicy>::internal_Get_const_4bcfd(p1)
        == BasicPersistent::<SubClass, StrongPersistentPolicy>::internal_Get_const_4bcfd(p2) as *mut SuperClass
}
