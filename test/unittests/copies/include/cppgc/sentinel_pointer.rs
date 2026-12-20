// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/sentinel-pointer.h

use crate::include::cppgc::sentinel_pointer::SentinelPointer;
use crate::test_::unittests::heap::cppgc::ephemeron_pair_unittest::{EphemeronHolderForKeyWithCallback, KeyWithCallback};
use crate::test_::unittests::heap::cppgc::heap_unittest::{Cloner, ExpectAtomicPause};
use crate::test_::unittests::heap::cppgc::marker_unittest::SimpleObject;
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithInConstructionCallback, MixinWithInConstructionCallback,
};
use crate::test_::unittests::heap::cppgc::member_unittest::GCedWithMembers;
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::SimpleGCed;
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
    pub unsafe fn to_BaseMixin_ptr_const_BaseMixin(self) -> *const BaseMixin {
        Self::kSentinelValue as usize as *const BaseMixin
    }

    #[inline]
    pub unsafe fn to_Child_ptr_const_Child(self) -> *const Child { Self::kSentinelValue as usize as *const Child }

    #[inline]
    pub unsafe fn to_Cloner_WeakPersistent_ptr_const_Cloner_WeakPersistent(self) -> *const Cloner {
        Self::kSentinelValue as usize as *const Cloner
    }

    #[inline]
    pub unsafe fn to_Cloner_WeakCrossThreadPersistent_ptr_3a61(self) -> *const Cloner {
        Self::kSentinelValue as usize as *const Cloner
    }

    #[inline]
    pub unsafe fn to_DestructionCounter_ptr_const_DestructionCounter(self) -> *const DestructionCounter {
        Self::kSentinelValue as usize as *const DestructionCounter
    }

    #[inline]
    pub unsafe fn to_ExpectAtomicPause_ptr_const_ExpectAtomicPause(self) -> *const ExpectAtomicPause {
        Self::kSentinelValue as usize as *const ExpectAtomicPause
    }

    #[inline]
    pub unsafe fn to_GCed_1_ptr_const_GCed_1(self) -> *const GCed<1> { Self::kSentinelValue as usize as *const GCed<1> }

    #[inline]
    pub unsafe fn to_GCedMixin_ptr_const_GCedMixin(self) -> *const GCedMixin {
        Self::kSentinelValue as usize as *const GCedMixin
    }

    #[inline]
    pub unsafe fn to_GCedWithInConstructionCallback_ptr_24d8(self) -> *const GCedWithInConstructionCallback {
        Self::kSentinelValue as usize as *const GCedWithInConstructionCallback
    }

    #[inline]
    pub unsafe fn to_GCedWithMembers_ptr_const_GCedWithMembers(self) -> *const GCedWithMembers {
        Self::kSentinelValue as usize as *const GCedWithMembers
    }

    #[inline]
    pub unsafe fn to_GCedWithMixins_ptr_const_GCedWithMixins(self) -> *const GCedWithMixins {
        Self::kSentinelValue as usize as *const GCedWithMixins
    }

    #[inline]
    pub unsafe fn to_InheritingMixin_ptr_const_InheritingMixin(self) -> *const InheritingMixin {
        Self::kSentinelValue as usize as *const InheritingMixin
    }

    #[inline]
    pub unsafe fn to_KeyWithCallback_ptr_const_KeyWithCallback(self) -> *const KeyWithCallback {
        Self::kSentinelValue as usize as *const KeyWithCallback
    }

    #[inline]
    pub unsafe fn to_MixinWithInConstructionCallback_ptr_b95b(self) -> *const MixinWithInConstructionCallback {
        Self::kSentinelValue as usize as *const MixinWithInConstructionCallback
    }

    #[inline]
    pub unsafe fn to_MutatingPrefinalizer_ptr_const_MutatingPrefinalizer(self) -> *const MutatingPrefinalizer {
        Self::kSentinelValue as usize as *const MutatingPrefinalizer
    }

    #[inline]
    pub unsafe fn to_Parent_ptr_const_Parent(self) -> *const Parent { Self::kSentinelValue as usize as *const Parent }

    #[inline]
    pub unsafe fn to_SimpleObject_ptr_const_SimpleObject(self) -> *const SimpleObject {
        Self::kSentinelValue as usize as *const SimpleObject
    }

    #[inline]
    pub unsafe fn to_SuperClass_ptr_const_SuperClass(self) -> *const SuperClass {
        Self::kSentinelValue as usize as *const SuperClass
    }

    #[inline]
    pub unsafe fn to_TraceCounter_ptr_const_TraceCounter(self) -> *const TraceCounter {
        Self::kSentinelValue as usize as *const TraceCounter
    }

    #[inline]
    pub unsafe fn to_GCedBase_ptr_const_GCedBase(self) -> *const GCedBase {
        Self::kSentinelValue as usize as *const GCedBase
    }

    #[inline]
    pub unsafe fn to_ResettingPreFinalizer_ptr_const_ResettingPreFinalizer(self) -> *const ResettingPreFinalizer {
        Self::kSentinelValue as usize as *const ResettingPreFinalizer
    }

    #[inline]
    pub unsafe fn to_Wrappable_ptr_const_Wrappable(self) -> *const Wrappable {
        Self::kSentinelValue as usize as *const Wrappable
    }

    #[inline]
    pub unsafe fn to_EphemeronKey_ptr_const_EphemeronKey(self) -> *const EphemeronKey {
        Self::kSentinelValue as usize as *const EphemeronKey
    }

    #[inline]
    pub unsafe fn to_Cloner_Persistent_ptr_Cloner_Persistent(self) -> *mut Cloner {
        Self::kSentinelValue as usize as *mut Cloner
    }

    #[inline]
    pub unsafe fn to_Cloner_WeakPersistent_ptr_Cloner_WeakPersistent(self) -> *mut Cloner {
        Self::kSentinelValue as usize as *mut Cloner
    }

    #[inline]
    pub unsafe fn to_DestructionCounter_ptr_DestructionCounter(self) -> *mut DestructionCounter {
        Self::kSentinelValue as usize as *mut DestructionCounter
    }

    #[inline]
    pub unsafe fn to_EphemeronHolderForKeyWithCallback_ptr_31f5(self) -> *mut EphemeronHolderForKeyWithCallback {
        Self::kSentinelValue as usize as *mut EphemeronHolderForKeyWithCallback
    }

    #[inline]
    pub unsafe fn to_GCed_131072_ptr_GCed_131072(
        self,
    ) -> *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072> {
        Self::kSentinelValue as usize as *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<131072>
    }

    #[inline]
    pub unsafe fn to_GCed_8_ptr_GCed_8(self) -> *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8> {
        Self::kSentinelValue as usize as *mut crate::test_::unittests::heap::cppgc::heap_page_unittest::GCed<8>
    }

    #[inline]
    pub unsafe fn to_Large_ptr_Large(self) -> *mut SimpleGCed<131072> {
        Self::kSentinelValue as usize as *mut SimpleGCed<131072>
    }

    #[inline]
    pub unsafe fn to_SimpleGCed_16_ptr_SimpleGCed_16(self) -> *mut SimpleGCed<16> {
        Self::kSentinelValue as usize as *mut SimpleGCed<16>
    }

    #[inline]
    pub unsafe fn to_Small_ptr_Small(self) -> *mut SimpleGCed<64> {
        Self::kSentinelValue as usize as *mut SimpleGCed<64>
    }

    #[inline]
    pub unsafe fn to_Wrappable_ptr_Wrappable(self) -> *mut Wrappable { Self::kSentinelValue as usize as *mut Wrappable }

    #[inline]
    pub unsafe fn to_WrappedData_ptr_WrappedData(self) -> *mut WrappedData {
        Self::kSentinelValue as usize as *mut WrappedData
    }
}
