// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/liveness-broker.h

use crate::include::cppgc::internal::pointer_policies::DijkstraWriteBarrierPolicy;
use crate::include::cppgc::liveness_broker::LivenessBroker;
use crate::include::cppgc::member::BasicMember;
use crate::include::cppgc::sentinel_pointer::SENTINEL_POINTER;
use crate::include::cppgc::trace_trait::TraceTraitBase;
use crate::opaque::WeakMemberTag;
use crate::test_::unittests::heap::cppgc::persistent_family_unittest;
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{KeyWithCallback, Mixin};
use crate::test_::unittests::heap::cppgc::heap_unittest::{Cloner, ExpectAtomicPause};
use crate::test_::unittests::heap::cppgc::marker_unittest::SimpleObject;
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithInConstructionCallback, MixinWithInConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::member_unittest::GCedWithMembers;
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
    pub unsafe fn is_heap_object_alive_base_mixin(this: *const Self, object: *const BaseMixin) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_base_mixin_ptr()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<BaseMixin>::get_trace_descriptor_void(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_child(this: *const Self, object: *const Child) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_child_ptr()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<Child>::get_trace_descriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_cloner(this: *const Self, object: *const Cloner) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_cloner_ptr_const()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<Cloner>::get_trace_descriptor_cloner_weak_persistent(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_cloner_2(this: *const Self, object: *const Cloner) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_cloner_ptr_cloner()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<Cloner>::get_trace_descriptor_cloner_weak_cross_thread_persistent(
                    object as *const rt::c_void,
                )
                .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_destruction_counter(
        this: *const Self,
        object: *const DestructionCounter,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_destruction_counter_ptr_const()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<DestructionCounter>::get_trace_descriptor(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_expect_atomic_pause(
        this: *const Self,
        object: *const ExpectAtomicPause,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_expect_atomic_pause_ptr()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<ExpectAtomicPause>::get_trace_descriptor(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_g_ced(this: *const Self, object: *const GCed<1>) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_g_ced_ptr_g_ced_2()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<GCed<1>>::get_trace_descriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_g_ced_2(
        this: *const Self,
        object: *const persistent_family_unittest::GCed,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_g_ced_ptr_g_ced::<persistent_family_unittest::GCed>()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<persistent_family_unittest::GCed>::get_trace_descriptor_g_ced(
                    object as *const rt::c_void,
                )
                .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_g_ced_mixin(this: *const Self, object: *const GCedMixin) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_g_ced_mixin_ptr()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<GCedMixin>::get_trace_descriptor_void(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_g_ced_with_in_construction_callback(
        this: *const Self,
        object: *const GCedWithInConstructionCallback,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_g_ced_with_in_construction_callback_ptr()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<GCedWithInConstructionCallback>::get_trace_descriptor(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_g_ced_with_members(this: *const Self, object: *const GCedWithMembers) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_g_ced_with_members_ptr()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<GCedWithMembers>::get_trace_descriptor_g_ced_with_members(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_g_ced_with_mixins(this: *const Self, object: *const GCedWithMixins) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_g_ced_with_mixins_ptr()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<GCedWithMixins>::get_trace_descriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_inheriting_mixin(this: *const Self, object: *const InheritingMixin) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_inheriting_mixin_ptr()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<InheritingMixin>::get_trace_descriptor_void(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_key_with_callback(this: *const Self, object: *const KeyWithCallback) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_key_with_callback_ptr()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<KeyWithCallback>::get_trace_descriptor(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_mixin_with_in_construction_callback(
        this: *const Self,
        object: *const MixinWithInConstructionCallback,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_mixin_with_in_construction_callback_ptr()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<MixinWithInConstructionCallback>::get_trace_descriptor_void(
                    object as *const rt::c_void,
                )
                .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_mutating_prefinalizer(
        this: *const Self,
        object: *const MutatingPrefinalizer,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_mutating_prefinalizer_ptr()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<MutatingPrefinalizer>::get_trace_descriptor(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_parent(this: *const Self, object: *const Parent) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_parent_ptr()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<Parent>::get_trace_descriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_simple_object(this: *const Self, object: *const SimpleObject) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_simple_object_ptr()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<SimpleObject>::get_trace_descriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_super_class(this: *const Self, object: *const SuperClass) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_super_class_ptr()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<SuperClass>::get_trace_descriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_trace_counter(this: *const Self, object: *const TraceCounter) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_trace_counter_ptr()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<TraceCounter>::get_trace_descriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_g_ced_base(this: *const Self, object: *const GCedBase) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_g_ced_base_ptr()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<GCedBase>::get_trace_descriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_resetting_pre_finalizer(
        this: *const Self,
        object: *const ResettingPreFinalizer,
    ) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_resetting_pre_finalizer_ptr()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<ResettingPreFinalizer>::get_trace_descriptor(object as *const rt::c_void)
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_wrappable(this: *const Self, object: *const Wrappable) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_wrappable_ptr_const()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<Wrappable>::get_trace_descriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_ephemeron_key(this: *const Self, object: *const EphemeronKey) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_ephemeron_key_ptr()
            || Self::is_heap_object_alive_impl(
                this,
                TraceTraitBase::<EphemeronKey>::get_trace_descriptor(object as *const rt::c_void).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_basic_member_key_with_callback(
        this: *const Self,
        weak_member: *const BasicMember<KeyWithCallback, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    ) -> bool {
        Self::is_heap_object_alive_key_with_callback(
            this,
            <BasicMember<KeyWithCallback, WeakMemberTag, DijkstraWriteBarrierPolicy>>::get(weak_member),
        )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_basic_member_mixin(
        this: *const Self,
        weak_member: *const BasicMember<Mixin, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    ) -> bool {
        Self::is_heap_object_alive_mixin::<Mixin>(
            this,
            <BasicMember<Mixin, WeakMemberTag, DijkstraWriteBarrierPolicy>>::get(weak_member),
        )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_basic_member_simple_object(
        this: *const Self,
        weak_member: *const BasicMember<SimpleObject, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    ) -> bool {
        Self::is_heap_object_alive_simple_object(
            this,
            <BasicMember<SimpleObject, WeakMemberTag, DijkstraWriteBarrierPolicy>>::get(weak_member),
        )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_basic_member_ephemeron_key(
        this: *const Self,
        weak_member: *const BasicMember<EphemeronKey, WeakMemberTag, DijkstraWriteBarrierPolicy>,
    ) -> bool {
        Self::is_heap_object_alive_ephemeron_key(
            this,
            <BasicMember<EphemeronKey, WeakMemberTag, DijkstraWriteBarrierPolicy>>::get(weak_member),
        )
    }
}
