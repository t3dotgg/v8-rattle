// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/sentinel-pointer.h

use crate::include::cppgc::sentinel_pointer::SentinelPointer;
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{EphemeronHolderForKeyWithCallback, KeyWithCallback};
use crate::test_::unittests::heap::cppgc::heap_page_unittest::GCedVtable;
use crate::test_::unittests::heap::cppgc::heap_unittest::{Cloner, ExpectAtomicPause};
use crate::test_::unittests::heap::cppgc::marker_unittest::SimpleObject;
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithInConstructionCallback, MixinWithInConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::member_unittest::GCedWithMembers;
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::SimpleGCedVtable;
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::{Child, DestructionCounter, Parent, TraceCounter};
use crate::test_::unittests::heap::cppgc::prefinalizer_unittest::{
    BaseMixin, GCedBase, GCedWithMixins, InheritingMixin, MutatingPrefinalizer,
};
use crate::test_::unittests::heap::cppgc::sweeper_unittest::GCed;
use crate::test_::unittests::heap::cppgc::visitor_unittest::GCedMixin;
use crate::test_::unittests::heap::cppgc::workloads_unittest::SuperClass;
use crate::test_::unittests::heap::cppgc_js::traced_reference_unittest::ResettingPreFinalizer;
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::EphemeronKey;
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{Wrappable, WrappedData};

impl SentinelPointer {
    #[inline]
    pub unsafe fn to_base_mixin_ptr(self) -> *const BaseMixin { Self::SENTINEL_VALUE as usize as *const BaseMixin }

    #[inline]
    pub unsafe fn to_child_ptr(self) -> *const Child { Self::SENTINEL_VALUE as usize as *const Child }

    #[inline]
    pub unsafe fn to_cloner_ptr_cloner_const(self) -> *const Cloner { Self::SENTINEL_VALUE as usize as *const Cloner }

    #[inline]
    pub unsafe fn to_cloner_ptr_cloner_2(self) -> *const Cloner { Self::SENTINEL_VALUE as usize as *const Cloner }

    #[inline]
    pub unsafe fn to_destruction_counter_ptr_destruction_counter_const(self) -> *const DestructionCounter {
        Self::SENTINEL_VALUE as usize as *const DestructionCounter
    }

    #[inline]
    pub unsafe fn to_expect_atomic_pause_ptr(self) -> *const ExpectAtomicPause {
        Self::SENTINEL_VALUE as usize as *const ExpectAtomicPause
    }

    #[inline]
    pub unsafe fn to_g_ced_ptr_g_ced_2(self) -> *const GCed<1> { Self::SENTINEL_VALUE as usize as *const GCed<1> }

    #[inline]
    pub unsafe fn to_g_ced_mixin_ptr(self) -> *const GCedMixin { Self::SENTINEL_VALUE as usize as *const GCedMixin }

    #[inline]
    pub unsafe fn to_g_ced_with_in_construction_callback_ptr(self) -> *const GCedWithInConstructionCallback {
        Self::SENTINEL_VALUE as usize as *const GCedWithInConstructionCallback
    }

    #[inline]
    pub unsafe fn to_g_ced_with_members_ptr(self) -> *const GCedWithMembers {
        Self::SENTINEL_VALUE as usize as *const GCedWithMembers
    }

    #[inline]
    pub unsafe fn to_g_ced_with_mixins_ptr(self) -> *const GCedWithMixins {
        Self::SENTINEL_VALUE as usize as *const GCedWithMixins
    }

    #[inline]
    pub unsafe fn to_inheriting_mixin_ptr(self) -> *const InheritingMixin {
        Self::SENTINEL_VALUE as usize as *const InheritingMixin
    }

    #[inline]
    pub unsafe fn to_key_with_callback_ptr(self) -> *const KeyWithCallback {
        Self::SENTINEL_VALUE as usize as *const KeyWithCallback
    }

    #[inline]
    pub unsafe fn to_mixin_with_in_construction_callback_ptr(self) -> *const MixinWithInConstructionCallback {
        Self::SENTINEL_VALUE as usize as *const MixinWithInConstructionCallback
    }

    #[inline]
    pub unsafe fn to_mutating_prefinalizer_ptr(self) -> *const MutatingPrefinalizer {
        Self::SENTINEL_VALUE as usize as *const MutatingPrefinalizer
    }

    #[inline]
    pub unsafe fn to_parent_ptr(self) -> *const Parent { Self::SENTINEL_VALUE as usize as *const Parent }

    #[inline]
    pub unsafe fn to_simple_object_ptr(self) -> *const SimpleObject {
        Self::SENTINEL_VALUE as usize as *const SimpleObject
    }

    #[inline]
    pub unsafe fn to_super_class_ptr(self) -> *const SuperClass { Self::SENTINEL_VALUE as usize as *const SuperClass }

    #[inline]
    pub unsafe fn to_trace_counter_ptr(self) -> *const TraceCounter {
        Self::SENTINEL_VALUE as usize as *const TraceCounter
    }

    #[inline]
    pub unsafe fn to_g_ced_base_ptr(self) -> *const GCedBase { Self::SENTINEL_VALUE as usize as *const GCedBase }

    #[inline]
    pub unsafe fn to_resetting_pre_finalizer_ptr(self) -> *const ResettingPreFinalizer {
        Self::SENTINEL_VALUE as usize as *const ResettingPreFinalizer
    }

    #[inline]
    pub unsafe fn to_wrappable_ptr_wrappable_const(self) -> *const Wrappable {
        Self::SENTINEL_VALUE as usize as *const Wrappable
    }

    #[inline]
    pub unsafe fn to_ephemeron_key_ptr(self) -> *const EphemeronKey {
        Self::SENTINEL_VALUE as usize as *const EphemeronKey
    }

    #[inline]
    pub unsafe fn to_cloner_ptr_cloner_cloner(self) -> *mut Cloner { Self::SENTINEL_VALUE as usize as *mut Cloner }

    #[inline]
    pub unsafe fn to_cloner_ptr_cloner(self) -> *mut Cloner { Self::SENTINEL_VALUE as usize as *mut Cloner }

    #[inline]
    pub unsafe fn to_destruction_counter_ptr_destruction_counter(self) -> *mut DestructionCounter {
        Self::SENTINEL_VALUE as usize as *mut DestructionCounter
    }

    #[inline]
    pub unsafe fn to_ephemeron_holder_for_key_with_callback_ptr(self) -> *mut EphemeronHolderForKeyWithCallback {
        Self::SENTINEL_VALUE as usize as *mut EphemeronHolderForKeyWithCallback
    }

    #[inline]
    pub unsafe fn to_g_ced_ptr_g_ced_g_ced(self) -> *mut GCedVtable<131072> {
        Self::SENTINEL_VALUE as usize as *mut GCedVtable<131072>
    }

    #[inline]
    pub unsafe fn to_g_ced_ptr_g_ced_g_ced_2(self) -> *mut GCedVtable<8> {
        Self::SENTINEL_VALUE as usize as *mut GCedVtable<8>
    }

    #[inline]
    pub unsafe fn to_large_ptr(self) -> *mut SimpleGCedVtable<131072> {
        Self::SENTINEL_VALUE as usize as *mut SimpleGCedVtable<131072>
    }

    #[inline]
    pub unsafe fn to_simple_g_ced_ptr(self) -> *mut SimpleGCedVtable<16> {
        Self::SENTINEL_VALUE as usize as *mut SimpleGCedVtable<16>
    }

    #[inline]
    pub unsafe fn to_small_ptr(self) -> *mut SimpleGCedVtable<64> {
        Self::SENTINEL_VALUE as usize as *mut SimpleGCedVtable<64>
    }

    #[inline]
    pub unsafe fn to_wrappable_ptr_wrappable(self) -> *mut Wrappable { Self::SENTINEL_VALUE as usize as *mut Wrappable }

    #[inline]
    pub unsafe fn to_wrapped_data_ptr(self) -> *mut WrappedData { Self::SENTINEL_VALUE as usize as *mut WrappedData }
}
