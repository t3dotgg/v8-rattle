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
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::Mixin;
use crate::test_::unittests::heap::cppgc::heap_unittest::Cloner;
use crate::test_::unittests::heap::cppgc::member_unittest::GCedWithMembers;
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::GCed;
use rt::{Place as _, Ptr, Text as _};

impl LivenessBroker {
    #[inline]
    pub unsafe fn is_heap_object_alive_cloner(&self, object: Ptr<Cloner>) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_ptr::<Cloner>()
            || self.is_heap_object_alive_impl(
                TraceTraitBase::<Cloner>::get_trace_descriptor_weak_persistent(object.cast()).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_cloner_2(&self, object: Ptr<Cloner>) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_ptr::<Cloner>()
            || self.is_heap_object_alive_impl(
                TraceTraitBase::<Cloner>::get_trace_descriptor_weak_cross_thread_persistent(object.cast())
                    .base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_g_ced(&self, object: Ptr<GCed>) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_ptr::<GCed>()
            || self.is_heap_object_alive_impl(
                TraceTraitBase::<GCed>::get_trace_descriptor_void(object.cast()).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_g_ced_with_members(&self, object: Ptr<GCedWithMembers>) -> bool {
        // - nullptr objects are considered alive to allow weakness to be used from
        // stack while running into a conservative GC. Treating nullptr as dead
        // would mean that e.g. custom collections could not be strongified on
        // stack.
        // - Sentinel pointers are also preserved in weakness and not cleared.
        object.is_null()
            || object == SENTINEL_POINTER.to_ptr::<GCedWithMembers>()
            || self.is_heap_object_alive_impl(
                TraceTraitBase::<GCedWithMembers>::get_trace_descriptor_void(object.cast()).base_object_payload,
            )
    }

    #[inline]
    pub unsafe fn is_heap_object_alive_basic_member_mixin(
        &self,
        weak_member: Ptr<BasicMember<Mixin, WeakMemberTag, DijkstraWriteBarrierPolicy>>,
    ) -> bool {
        self.is_heap_object_alive_2(weak_member.get())
    }
}
