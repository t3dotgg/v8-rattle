// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/liveness-broker.h

use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::{
    BasicMember_EphemeronKey_9bf4, BasicMember_GCed_06c3, BasicMember_GCed_673e, BasicMember_KeyWithCallback_cbc6,
    BasicMember_Mixin_e394, BasicMember_SimpleObject_aa68,
};
use crate::include::cppgc::sentinel_pointer::kSentinelPointer;
use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{KeyWithCallback, Mixin};
use crate::test_::unittests::heap::cppgc::heap_unittest::{Cloner, ExpectAtomicPause};
use crate::test_::unittests::heap::cppgc::marker_unittest::SimpleObject;
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithInConstructionCallback, MixinWithInConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::member_unittest::{DerivedGCed, GCedWithMembers};
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{Child, DestructionCounter, Parent, TraceCounter};
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{
    BaseMixin, GCedBase, GCedWithMixins, InheritingMixin, MutatingPrefinalizer,
};
use crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed;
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
                TraceTraitBase::<BaseMixin>::internal_GetTraceDescriptor_void_ptr_7fd75(object as *const rt::c_void)
                    .base_object_payload,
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
                TraceTraitBase::<Child>::internal_GetTraceDescriptor_void_ptr_37230(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_Cloner_WeakPersistent(this: *const Self, object: *const Cloner) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_Cloner_WeakPersistent_ptr_const_Cloner_WeakPersistent()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase::<Cloner>::internal_GetTraceDescriptor_void_ptr_f810f(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_Cloner_WeakCrossThreadPersistent(this: *const Self, object: *const Cloner) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_Cloner_WeakCrossThreadPersistent_ptr_3a61()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase::<Cloner>::internal_GetTraceDescriptor_void_ptr_4e23d(object as *const rt::c_void)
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
            || object == kSentinelPointer.to_DerivedGCed_ptr::<DerivedGCed>()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase::<DerivedGCed>::internal_GetTraceDescriptor_void_ptr_68426(object as *const rt::c_void)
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
        object.is_null() || object == kSentinelPointer.to_DerivedGCed_ptr::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed>() || Self::IsHeapObjectAliveImpl(this, TraceTraitBase::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::DerivedGCed>::internal_GetTraceDescriptor_void_ptr_13cbc(object as *const rt::c_void).base_object_payload)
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
                TraceTraitBase::<DestructionCounter>::internal_GetTraceDescriptor_void_ptr_bed44(
                    object as *const rt::c_void,
                )
                .base_object_payload,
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
                TraceTraitBase::<ExpectAtomicPause>::internal_GetTraceDescriptor_void_ptr_39137(
                    object as *const rt::c_void,
                )
                .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_GCed_1(this: *const Self, object: *const GCed<1>) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == kSentinelPointer.to_GCed_1_ptr_const_GCed_1()
            || Self::IsHeapObjectAliveImpl(
                this,
                TraceTraitBase::<GCed<1>>::internal_GetTraceDescriptor_void_ptr_6dbf5(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_17f8a(
        this: *const Self,
        object: *const crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null() || object == kSentinelPointer.internal_to_GCed_ptr_const_25_395f1::<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed>() || Self::IsHeapObjectAliveImpl(this, TraceTraitBase::<crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_f0fc8(object as *const rt::c_void).base_object_payload)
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
        object.is_null() || object == kSentinelPointer.internal_to_GCed_ptr_const_25_395f1::<crate::test_::unittests::heap::cppgc::visitor_unittest::GCed>() || Self::IsHeapObjectAliveImpl(this, TraceTraitBase::<crate::test_::unittests::heap::cppgc::visitor_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_b2bd3(object as *const rt::c_void).base_object_payload)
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
        object.is_null() || object == kSentinelPointer.internal_to_GCed_ptr_const_25_395f1::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>() || Self::IsHeapObjectAliveImpl(this, TraceTraitBase::<crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_a88d0(object as *const rt::c_void).base_object_payload)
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
        object.is_null() || object == kSentinelPointer.internal_to_GCed_ptr_const_25_395f1::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed>() || Self::IsHeapObjectAliveImpl(this, TraceTraitBase::<crate::test_::unittests::heap::cppgc::prefinalizer_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_cfb52(object as *const rt::c_void).base_object_payload)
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
        object.is_null() || object == kSentinelPointer.internal_to_GCed_ptr_const_25_395f1::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed>() || Self::IsHeapObjectAliveImpl(this, TraceTraitBase::<crate::test_::unittests::heap::cppgc::marker_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_c3254(object as *const rt::c_void).base_object_payload)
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
        object.is_null() || object == kSentinelPointer.internal_to_GCed_ptr_const_25_395f1::<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed>() || Self::IsHeapObjectAliveImpl(this, TraceTraitBase::<crate::test_::unittests::heap::cppgc::marking_verifier_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_283f4(object as *const rt::c_void).base_object_payload)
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
        object.is_null() || object == kSentinelPointer.internal_to_GCed_ptr_const_25_395f1::<crate::test_::unittests::heap::cppgc::member_unittest::GCed>() || Self::IsHeapObjectAliveImpl(this, TraceTraitBase::<crate::test_::unittests::heap::cppgc::member_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_fe1b8(object as *const rt::c_void).base_object_payload)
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
        object.is_null() || object == kSentinelPointer.internal_to_GCed_ptr_const_25_395f1::<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed>() || Self::IsHeapObjectAliveImpl(this, TraceTraitBase::<crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_d05fb(object as *const rt::c_void).base_object_payload)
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
        object.is_null() || object == kSentinelPointer.internal_to_GCed_ptr_const_25_395f1::<crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed>() || Self::IsHeapObjectAliveImpl(this, TraceTraitBase::<crate::test_::unittests::heap::cppgc::liveness_broker_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_1817a(object as *const rt::c_void).base_object_payload)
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
        object.is_null() || object == kSentinelPointer.internal_to_GCed_ptr_const_25_395f1::<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>() || Self::IsHeapObjectAliveImpl(this, TraceTraitBase::<crate::test_::unittests::heap::cppgc::concurrent_marking_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_e00e2(object as *const rt::c_void).base_object_payload)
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
        object.is_null() || object == kSentinelPointer.internal_to_GCed_ptr_const_25_395f1::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed>() || Self::IsHeapObjectAliveImpl(this, TraceTraitBase::<crate::test_::unittests::heap::cppgc::marking_visitor_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_ed278(object as *const rt::c_void).base_object_payload)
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
        object.is_null() || object == kSentinelPointer.internal_to_GCed_ptr_const_25_395f1::<crate::test_::unittests::heap::cppgc::testing_unittest::GCed>() || Self::IsHeapObjectAliveImpl(this, TraceTraitBase::<crate::test_::unittests::heap::cppgc::testing_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_0d9bd(object as *const rt::c_void).base_object_payload)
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
                TraceTraitBase::<GCedMixin>::internal_GetTraceDescriptor_void_ptr_7fd75(object as *const rt::c_void)
                    .base_object_payload,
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
                TraceTraitBase::<GCedWithInConstructionCallback>::internal_GetTraceDescriptor_void_ptr_27dea(
                    object as *const rt::c_void,
                )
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
                TraceTraitBase::<GCedWithMembers>::internal_GetTraceDescriptor_void_ptr_20a10(
                    object as *const rt::c_void,
                )
                .base_object_payload,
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
                TraceTraitBase::<GCedWithMixins>::internal_GetTraceDescriptor_void_ptr_98421(
                    object as *const rt::c_void,
                )
                .base_object_payload,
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
                TraceTraitBase::<InheritingMixin>::internal_GetTraceDescriptor_void_ptr_7fd75(
                    object as *const rt::c_void,
                )
                .base_object_payload,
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
                TraceTraitBase::<KeyWithCallback>::internal_GetTraceDescriptor_void_ptr_c5c70(
                    object as *const rt::c_void,
                )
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
                TraceTraitBase::<MixinWithInConstructionCallback>::internal_GetTraceDescriptor_void_ptr_7fd75(
                    object as *const rt::c_void,
                )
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
                TraceTraitBase::<MutatingPrefinalizer>::internal_GetTraceDescriptor_void_ptr_6310d(
                    object as *const rt::c_void,
                )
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
                TraceTraitBase::<Parent>::internal_GetTraceDescriptor_void_ptr_0af6c(object as *const rt::c_void)
                    .base_object_payload,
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
                TraceTraitBase::<SimpleObject>::internal_GetTraceDescriptor_void_ptr_530f9(object as *const rt::c_void)
                    .base_object_payload,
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
                TraceTraitBase::<SuperClass>::internal_GetTraceDescriptor_void_ptr_05178(object as *const rt::c_void)
                    .base_object_payload,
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
                TraceTraitBase::<TraceCounter>::internal_GetTraceDescriptor_void_ptr_de4af(object as *const rt::c_void)
                    .base_object_payload,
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
                TraceTraitBase::<GCedBase>::internal_GetTraceDescriptor_void_ptr_03247(object as *const rt::c_void)
                    .base_object_payload,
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
        object.is_null() || object == kSentinelPointer.internal_to_GCed_ptr_const_25_395f1::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed>() || Self::IsHeapObjectAliveImpl(this, TraceTraitBase::<crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::GCed>::internal_GetTraceDescriptor_void_ptr_cd638(object as *const rt::c_void).base_object_payload)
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
                TraceTraitBase::<ResettingPreFinalizer>::internal_GetTraceDescriptor_void_ptr_350e1(
                    object as *const rt::c_void,
                )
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
                TraceTraitBase::<Wrappable>::internal_GetTraceDescriptor_void_ptr_46491(object as *const rt::c_void)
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
                TraceTraitBase::<EphemeronKey>::internal_GetTraceDescriptor_void_ptr_2508d(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_GCed_BasicMember_GCed_673e_ref(
        this: *const Self,
        weak_member: *const BasicMember_GCed_673e,
    ) -> bool {
        Self::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_17f8a(
            this,
            BasicMember_GCed_673e::internal_Get_const_8bca7(weak_member),
        )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_GCed_BasicMember_GCed_06c3_ref(
        this: *const Self,
        weak_member: *const BasicMember_GCed_06c3,
    ) -> bool {
        Self::cppgc_IsHeapObjectAlive_GCed_GCed_ptr_const_47_3250b(
            this,
            BasicMember_GCed_06c3::internal_Get_const_8bca7(weak_member),
        )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_KeyWithCallback_BasicMember_KeyWithCallback_cbc6_ref(
        this: *const Self,
        weak_member: *const BasicMember_KeyWithCallback_cbc6,
    ) -> bool {
        Self::IsHeapObjectAlive_KeyWithCallback(
            this,
            BasicMember_KeyWithCallback_cbc6::internal_Get_const_8bca7(weak_member),
        )
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_Mixin(this: *const Self, weak_member: *const BasicMember_Mixin_e394) -> bool {
        Self::IsHeapObjectAlive::<Mixin>(this, BasicMember_Mixin_e394::internal_Get_const_8bca7(weak_member))
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_SimpleObject_BasicMember_SimpleObject_aa68_ref(
        this: *const Self,
        weak_member: *const BasicMember_SimpleObject_aa68,
    ) -> bool {
        Self::IsHeapObjectAlive_SimpleObject(this, BasicMember_SimpleObject_aa68::internal_Get_const_8bca7(weak_member))
    }

    #[inline]
    pub unsafe fn IsHeapObjectAlive_EphemeronKey_BasicMember_EphemeronKey_9bf4_ref(
        this: *const Self,
        weak_member: *const BasicMember_EphemeronKey_9bf4,
    ) -> bool {
        Self::IsHeapObjectAlive_EphemeronKey(this, BasicMember_EphemeronKey_9bf4::internal_Get_const_8bca7(weak_member))
    }
}
