// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/liveness-broker.h

use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::sentinel_pointer::kSentinelPointer;
use crate::test_::unittests::copies::include::cppgc::member::{
    BasicMember_EphemeronKey_9bf4, BasicMember_GCed_06c3, BasicMember_GCed_673e, BasicMember_KeyWithCallback_cbc6,
    BasicMember_Mixin_e394, BasicMember_SimpleObject_aa68,
};
use crate::test_::unittests::copies::include::cppgc::trace_trait::{
    TraceTraitBase_BaseMixin, TraceTraitBase_Cloner_WeakCrossThreadPersistent, TraceTraitBase_Cloner_WeakPersistent,
    TraceTraitBase_DestructionCounter, TraceTraitBase_EphemeronKey, TraceTraitBase_ExpectAtomicPause,
    TraceTraitBase_GCedBase, TraceTraitBase_GCedMixin, TraceTraitBase_GCedWithInConstructionCallback,
    TraceTraitBase_GCedWithMembers, TraceTraitBase_GCedWithMixins, TraceTraitBase_InheritingMixin,
    TraceTraitBase_KeyWithCallback, TraceTraitBase_MixinWithInConstructionCallback,
    TraceTraitBase_MutatingPrefinalizer, TraceTraitBase_Parent, TraceTraitBase_ResettingPreFinalizer,
    TraceTraitBase_SimpleObject, TraceTraitBase_SuperClass, TraceTraitBase_TraceCounter,
    internal_TraceTraitBase_Child_1a82d, internal_TraceTraitBase_DerivedGCed_999cf,
    internal_TraceTraitBase_DerivedGCed_ab124, internal_TraceTraitBase_GCed_1_e7452,
    internal_TraceTraitBase_GCed_49bdb, internal_TraceTraitBase_GCed_702b3, internal_TraceTraitBase_GCed_7dc0e,
    internal_TraceTraitBase_GCed_8a879, internal_TraceTraitBase_GCed_944e3, internal_TraceTraitBase_GCed_9554e,
    internal_TraceTraitBase_GCed_99582, internal_TraceTraitBase_GCed_a780a, internal_TraceTraitBase_GCed_ad03b,
    internal_TraceTraitBase_GCed_c362d, internal_TraceTraitBase_GCed_d5067, internal_TraceTraitBase_GCed_ec9ce,
    internal_TraceTraitBase_GCed_ef84c, internal_TraceTraitBase_Mixin_393b7, internal_TraceTraitBase_Mixin_b8396,
    internal_TraceTraitBase_Mixin_cca97, internal_TraceTraitBase_Wrappable_d334f,
};
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{GCed, KeyWithCallback, Mixin};
use crate::test_::unittests::heap::cppgc::heap_unittest::{
    Cloner_WeakCrossThreadPersistent, Cloner_WeakPersistent, ExpectAtomicPause,
};
use crate::test_::unittests::heap::cppgc::marker_unittest::SimpleObject;
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithInConstructionCallback, MixinWithInConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::member_unittest::{DerivedGCed, GCedWithMembers};
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{Child, DestructionCounter, Parent, TraceCounter};
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{
    BaseMixin, GCedBase, GCedWithMixins, InheritingMixin, MutatingPrefinalizer,
};
use crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed_1;
use crate::test_::unittests::heap::cppgc::visitor_unittest::GCedMixin;
use crate::test_::unittests::heap::cppgc::workloads_unittest::SuperClass;
use crate::test_::unittests::heap::cppgc_js::traced_reference_unittest::ResettingPreFinalizer;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::Wrappable;

impl LivenessBroker {
    #[inline]
    pub unsafe fn IsHeapObjectAlive_BaseMixin(this: *const Self, object: *const BaseMixin) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_BaseMixin_ptr_const_BaseMixin()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase_BaseMixin::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_Child(this: *const Self, object: *const Child) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_Child_ptr_const_Child()
            || Self::IsHeapObjectAliveImpl(
                this,
                internal_TraceTraitBase_Child_1a82d::GetTraceDescriptor(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_Cloner_WeakPersistent(
        this: *const Self,
        object: *const Cloner_WeakPersistent,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_Cloner_WeakPersistent_ptr_const_Cloner_WeakPersistent()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase_Cloner_WeakPersistent::GetTraceDescriptor(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_Cloner_WeakCrossThreadPersistent(
        this: *const Self,
        object: *const Cloner_WeakCrossThreadPersistent,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_Cloner_WeakCrossThreadPersistent_ptr_3a61()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase_Cloner_WeakCrossThreadPersistent::GetTraceDescriptor(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn cppgc_IsHeapObjectAlive_DerivedGCed_DerivedGCed_ptr_const_47_c8a0f(
        this: *const Self,
        object: *const DerivedGCed,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.internal_to_DerivedGCed_ptr_const_DerivedGCed_const_25_226dc()
            || Self::IsHeapObjectAliveImpl(
                this,
                internal_TraceTraitBase_DerivedGCed_999cf::GetTraceDescriptor(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn cppgc_IsHeapObjectAlive_DerivedGCed_DerivedGCed_ptr_const_47_3ce23(
        this: *const Self,
        object: *const crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.internal_to_DerivedGCed_ptr_const_DerivedGCed_const_25_62f72()
            || Self::IsHeapObjectAliveImpl(
                this,
                internal_TraceTraitBase_DerivedGCed_ab124::GetTraceDescriptor(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_DestructionCounter(this: *const Self, object: *const DestructionCounter) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_DestructionCounter_ptr_const_DestructionCounter()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase_DestructionCounter::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_ExpectAtomicPause(this: *const Self, object: *const ExpectAtomicPause) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_ExpectAtomicPause_ptr_const_ExpectAtomicPause()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase_ExpectAtomicPause::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_GCed_1(this: *const Self, object: *const GCed_1) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_GCed_1_ptr_const_GCed_1()
            || Self::IsHeapObjectAliveImpl(
                this,
                internal_TraceTraitBase_GCed_1_e7452::GetTraceDescriptor(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_17f8a(this: *const Self, object: *const GCed) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.internal_to_GCed_ptr_const_GCed_const_25_3931e()
            || Self::IsHeapObjectAliveImpl(
                this,
                internal_TraceTraitBase_GCed_99582::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_3a8cb(
        this: *const Self,
        object: *const crate::test_::unittests::heap::cppgc::visitor_unittest::GCed,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.internal_to_GCed_ptr_const_GCed_const_25_e4b44()
            || Self::IsHeapObjectAliveImpl(
                this,
                internal_TraceTraitBase_GCed_a780a::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_ac7db(
        this: *const Self,
        object: *const crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.internal_to_GCed_ptr_const_GCed_const_25_e498f()
            || Self::IsHeapObjectAliveImpl(
                this,
                internal_TraceTraitBase_GCed_944e3::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_593e2(
        this: *const Self,
        object: *const crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.internal_to_GCed_ptr_const_GCed_const_25_cc044()
            || Self::IsHeapObjectAliveImpl(
                this,
                internal_TraceTraitBase_GCed_7dc0e::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_e707d(
        this: *const Self,
        object: *const crate::test_::unittests::heap::cppgc::marker_unittest::GCed,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.internal_to_GCed_ptr_const_GCed_const_25_d62dc()
            || Self::IsHeapObjectAliveImpl(
                this,
                internal_TraceTraitBase_GCed_702b3::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_e04f7(
        this: *const Self,
        object: *const crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.internal_to_GCed_ptr_const_GCed_const_25_3dbb7()
            || Self::IsHeapObjectAliveImpl(
                this,
                internal_TraceTraitBase_GCed_ad03b::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_3d0f9(
        this: *const Self,
        object: *const crate::test_::unittests::heap::cppgc::member_unittest::GCed,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.internal_to_GCed_ptr_const_GCed_const_25_1ca15()
            || Self::IsHeapObjectAliveImpl(
                this,
                internal_TraceTraitBase_GCed_8a879::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_ccaf5(
        this: *const Self,
        object: *const crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.internal_to_GCed_ptr_const_GCed_const_25_96699()
            || Self::IsHeapObjectAliveImpl(
                this,
                internal_TraceTraitBase_GCed_d5067::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_31f26(
        this: *const Self,
        object: *const crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.internal_to_GCed_ptr_const_GCed_const_25_bb759()
            || Self::IsHeapObjectAliveImpl(
                this,
                internal_TraceTraitBase_GCed_49bdb::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_3250b(
        this: *const Self,
        object: *const crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.internal_to_GCed_ptr_const_GCed_const_25_9bbe2()
            || Self::IsHeapObjectAliveImpl(
                this,
                internal_TraceTraitBase_GCed_ec9ce::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_4849d(
        this: *const Self,
        object: *const crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.internal_to_GCed_ptr_const_GCed_const_25_e94cb()
            || Self::IsHeapObjectAliveImpl(
                this,
                internal_TraceTraitBase_GCed_c362d::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_d1552(
        this: *const Self,
        object: *const crate::test_::unittests::heap::cppgc::testing_unittest::GCed,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.internal_to_GCed_ptr_const_GCed_const_25_9a35d()
            || Self::IsHeapObjectAliveImpl(
                this,
                internal_TraceTraitBase_GCed_9554e::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_GCedMixin(this: *const Self, object: *const GCedMixin) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_GCedMixin_ptr_const_GCedMixin()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase_GCedMixin::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_GCedWithInConstructionCallback(
        this: *const Self,
        object: *const GCedWithInConstructionCallback,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_GCedWithInConstructionCallback_ptr_24d8()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase_GCedWithInConstructionCallback::GetTraceDescriptor(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_GCedWithMembers(this: *const Self, object: *const GCedWithMembers) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_GCedWithMembers_ptr_const_GCedWithMembers()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase_GCedWithMembers::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_GCedWithMixins(this: *const Self, object: *const GCedWithMixins) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_GCedWithMixins_ptr_const_GCedWithMixins()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase_GCedWithMixins::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_InheritingMixin(this: *const Self, object: *const InheritingMixin) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_InheritingMixin_ptr_const_InheritingMixin()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase_InheritingMixin::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_KeyWithCallback(this: *const Self, object: *const KeyWithCallback) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_KeyWithCallback_ptr_const_KeyWithCallback()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase_KeyWithCallback::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn cppgc_IsHeapObjectAlive_Mixin_Mixin_ptr_const_47_457b8(
        this: *const Self,
        object: *const Mixin,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.internal_to_Mixin_ptr_const_Mixin_const_25_4d125()
            || Self::IsHeapObjectAliveImpl(
                this,
                internal_TraceTraitBase_Mixin_cca97::GetTraceDescriptor(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn cppgc_IsHeapObjectAlive_Mixin_Mixin_ptr_const_47_1e42e(
        this: *const Self,
        object: *const crate::test_::unittests::heap::cppgc::marking_visitor_unittest::Mixin,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.internal_to_Mixin_ptr_const_Mixin_const_25_b8e38()
            || Self::IsHeapObjectAliveImpl(
                this,
                internal_TraceTraitBase_Mixin_393b7::GetTraceDescriptor(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn cppgc_IsHeapObjectAlive_Mixin_Mixin_ptr_const_47_5ca22(
        this: *const Self,
        object: *const crate::test_::unittests::heap::cppgc::prefinalizer_unittest::Mixin,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.internal_to_Mixin_ptr_const_Mixin_const_25_8cb53()
            || Self::IsHeapObjectAliveImpl(
                this,
                internal_TraceTraitBase_Mixin_b8396::GetTraceDescriptor(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_MixinWithInConstructionCallback(
        this: *const Self,
        object: *const MixinWithInConstructionCallback,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_MixinWithInConstructionCallback_ptr_b95b()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase_MixinWithInConstructionCallback::GetTraceDescriptor(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_MutatingPrefinalizer(
        this: *const Self,
        object: *const MutatingPrefinalizer,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_MutatingPrefinalizer_ptr_const_MutatingPrefinalizer()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase_MutatingPrefinalizer::GetTraceDescriptor(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_Parent(this: *const Self, object: *const Parent) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_Parent_ptr_const_Parent()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase_Parent::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_SimpleObject(this: *const Self, object: *const SimpleObject) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_SimpleObject_ptr_const_SimpleObject()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase_SimpleObject::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_SuperClass(this: *const Self, object: *const SuperClass) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_SuperClass_ptr_const_SuperClass()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase_SuperClass::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_TraceCounter(this: *const Self, object: *const TraceCounter) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_TraceCounter_ptr_const_TraceCounter()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase_TraceCounter::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_GCedBase(this: *const Self, object: *const GCedBase) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_GCedBase_ptr_const_GCedBase()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase_GCedBase::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_b16a1(
        this: *const Self,
        object: *const crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.internal_to_GCed_ptr_const_GCed_const_25_24579()
            || Self::IsHeapObjectAliveImpl(
                this,
                internal_TraceTraitBase_GCed_ef84c::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_ResettingPreFinalizer(
        this: *const Self,
        object: *const ResettingPreFinalizer,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_ResettingPreFinalizer_ptr_const_ResettingPreFinalizer()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase_ResettingPreFinalizer::GetTraceDescriptor(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_Wrappable(this: *const Self, object: *const Wrappable) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_Wrappable_ptr_const_Wrappable()
            || Self::IsHeapObjectAliveImpl(
                this,
                internal_TraceTraitBase_Wrappable_d334f::GetTraceDescriptor(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_EphemeronKey(this: *const Self, object: *const EphemeronKey) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_EphemeronKey_ptr_const_EphemeronKey()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase_EphemeronKey::GetTraceDescriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_GCed_BasicMember_GCed_673e_ref(
        this: *const Self,
        weak_member: *const BasicMember_GCed_673e,
    ) -> bool {
        Self::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_17f8a(this, BasicMember_GCed_673e::Get(weak_member))
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_GCed_BasicMember_GCed_06c3_ref(
        this: *const Self,
        weak_member: *const BasicMember_GCed_06c3,
    ) -> bool {
        Self::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_3250b(this, BasicMember_GCed_06c3::Get(weak_member))
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_KeyWithCallback_BasicMember_KeyWithCallback_cbc6_ref(
        this: *const Self,
        weak_member: *const BasicMember_KeyWithCallback_cbc6,
    ) -> bool {
        Self::IsHeapObjectAlive_KeyWithCallback(this, BasicMember_KeyWithCallback_cbc6::Get(weak_member))
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_Mixin_BasicMember_Mixin_e394_ref(
        this: *const Self,
        weak_member: *const BasicMember_Mixin_e394,
    ) -> bool {
        Self::cppgc_IsHeapObjectAlive_Mixin_Mixin_ptr_const_47_457b8(this, BasicMember_Mixin_e394::Get(weak_member))
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_SimpleObject_BasicMember_SimpleObject_aa68_ref(
        this: *const Self,
        weak_member: *const BasicMember_SimpleObject_aa68,
    ) -> bool {
        Self::IsHeapObjectAlive_SimpleObject(this, BasicMember_SimpleObject_aa68::Get(weak_member))
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_EphemeronKey_BasicMember_EphemeronKey_9bf4_ref(
        this: *const Self,
        weak_member: *const BasicMember_EphemeronKey_9bf4,
    ) -> bool {
        Self::IsHeapObjectAlive_EphemeronKey(this, BasicMember_EphemeronKey_9bf4::Get(weak_member))
    }
}
