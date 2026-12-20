// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/cppgc/internal/finalizer-trait.h

use crate::test_::unittests::execution::thread_termination_unittest::{ConsoleImpl, ConsoleImpl_vtable};
use crate::test_::unittests::heap::cppgc::allocation_unittest::LargeObjectCheckingPayloadForZeroMemory;
use crate::test_::unittests::heap::cppgc::compactor_unittest::CompactableGCed;
use crate::test_::unittests::heap::cppgc::concurrent_sweeper_unittest::{
    LargeFinalizable, LargeFinalizable_vtable, NormalFinalizable, NormalFinalizable_vtable,
};
use crate::test_::unittests::heap::cppgc::cross_thread_persistent_unittest::GCed;
use crate::test_::unittests::heap::cppgc::custom_spaces_unittest::{
    CustomGCed1, CustomGCed2, CustomGCedFinal1, CustomGCedFinal2,
};
use crate::test_::unittests::heap::cppgc::finalizer_trait_unittest::{
    TypeWithCustomFinalizationMethod, TypeWithCustomFinalizationMethodAtBase, TypeWithDestructor,
    TypeWithVirtualDestructorBase, TypeWithVirtualDestructorBase_vtable,
};
use crate::test_::unittests::heap::cppgc::gc_info_unittest::{
    BaseWithVirtualDestructor, BaseWithVirtualDestructor_vtable, ChildOfBaseWithVirtualDestructor,
    ChildOfBaseWithVirtualDestructor_vtable,
};
use crate::test_::unittests::heap::cppgc::heap_unittest::{
    Cloner_CrossThreadPersistent, Cloner_Persistent, Cloner_WeakCrossThreadPersistent, Cloner_WeakPersistent,
    ExpectAtomicPause, Foo, GCedExpectSweepingOnOwningThread, GCedWithFinalizer,
};
use crate::test_::unittests::heap::cppgc::marking_visitor_unittest::{
    GCedWithDestructor, GCedWithInConstructionCallbackWithMember,
};
use crate::test_::unittests::heap::cppgc::member_unittest::GCedWithMembers;
use crate::test_::unittests::heap::cppgc::minor_gc_unittest::{
    Large, Large_vtable, SimpleGCed_16, SimpleGCed_16_vtable, Small, Small_vtable,
};
use crate::test_::unittests::heap::cppgc::persistent_family_unittest::DestructionCounter;
use crate::test_::unittests::heap::cppgc::sweeper_unittest::{
    AllocatingFinalizer, GCInDestructor, GCed_1, GCed_128, GCed_128_vtable, GCed_131072, GCed_131072_vtable,
    GCed_1_vtable, GCed_240, GCed_240_vtable, GCed_256, GCed_256_vtable, GCed_32, GCed_32_vtable, GCed_64,
    GCed_64_vtable, GCed_8, GCed_8_vtable, Holder,
};
use crate::test_::unittests::heap::cppgc::workloads_unittest::{
    PointsBack, SubClass, SubData, SuperClass, SuperClass_vtable,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::{
    CompactableGCed_vtable, GCedWithDynamicName, GCedWithDynamicName_vtable, WrappedContext, WrappedContext_vtable,
};
use crate::test_::unittests::heap::cppgc_js::unified_heap_unittest::{ResetReferenceInDestructorObject, Wrappable};
use crate::test_::unittests::snapshot::serialize_unittest::{DummyWrappable, DummyWrappable_vtable};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_AllocatingFinalizer_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_BaseWithVirtualDestructor_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_aca6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_Cloner_Persistent_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_Cloner_WeakPersistent_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_Cloner_CrossThreadPersistent_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_07fa {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FinalizerTraitImpl_CompactableGCed_1_39954 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_CustomGCed1_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_CustomGCed2_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_CustomGCedFinal1_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_CustomGCedFinal2_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_DestructionCounter_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_ExpectAtomicPause_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_LargeFinalizable_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_NormalFinalizable_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_Foo_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCInDestructor_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCed_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCed_128_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCed_131072_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCed_1_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCed_240_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCed_256_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCed_32_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCed_64_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCed_8_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_6869 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCedWithDestructor_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCedWithFinalizer_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_f0fe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCedWithMembers_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_Holder_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_c10f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_PointsBack_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_Large_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_SimpleGCed_16_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_Small_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_SubClass_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_SubData_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_SuperClass_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_c9a3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_c72a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_TypeWithDestructor_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_TypeWithVirtualDestructorBase_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_ConsoleImpl_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCedWithDynamicName_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_8e50 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FinalizerTraitImpl_Wrappable_1_f3140 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FinalizerTraitImpl_Wrappable_1_b3828 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_WrappedContext_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FinalizerTraitImpl_CompactableGCed_1_b3dd9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_DummyWrappable_1 {
    pub _empty: u8,
}

// Dispatch to custom FinalizeGarbageCollectedObject().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_c9a3_Custom {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_c72a_Custom {
    pub _empty: u8,
}

impl FinalizerTraitImpl_c9a3_Custom {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        TypeWithCustomFinalizationMethod::FinalizeGarbageCollectedObject(obj as *mut TypeWithCustomFinalizationMethod);
    }
}

impl FinalizerTraitImpl_c72a_Custom {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        TypeWithCustomFinalizationMethodAtBase::FinalizeGarbageCollectedObject(
            obj as *mut TypeWithCustomFinalizationMethodAtBase,
        );
    }
}

// Dispatch to regular destructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_AllocatingFinalizer_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_BaseWithVirtualDestructor_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_aca6_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_Cloner_Persistent_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_Cloner_WeakPersistent_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_Cloner_CrossThreadPersistent_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_07fa_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FinalizerTraitImpl_CompactableGCed_1_Destructor_1a321 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_CustomGCed1_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_CustomGCed2_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_CustomGCedFinal1_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_CustomGCedFinal2_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_DestructionCounter_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_ExpectAtomicPause_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_LargeFinalizable_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_NormalFinalizable_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_Foo_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCInDestructor_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCed_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCed_128_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCed_131072_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCed_1_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCed_240_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCed_256_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCed_32_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCed_64_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCed_8_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_6869_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCedWithDestructor_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCedWithFinalizer_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_f0fe_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCedWithMembers_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_Holder_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_c10f_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_PointsBack_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_Large_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_SimpleGCed_16_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_Small_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_SubClass_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_SubData_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_SuperClass_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_TypeWithDestructor_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_TypeWithVirtualDestructorBase_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_ConsoleImpl_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_GCedWithDynamicName_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_8e50_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FinalizerTraitImpl_Wrappable_1_Destructor_276a3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FinalizerTraitImpl_Wrappable_1_Destructor_5525e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_WrappedContext_1_Destructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FinalizerTraitImpl_CompactableGCed_1_Destructor_1cc18 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTraitImpl_DummyWrappable_1_Destructor {
    pub _empty: u8,
}

impl FinalizerTraitImpl_AllocatingFinalizer_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { AllocatingFinalizer::dtor(obj as *mut AllocatingFinalizer); }
}

impl FinalizerTraitImpl_BaseWithVirtualDestructor_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const BaseWithVirtualDestructor_vtable)).destroy)(obj as *mut BaseWithVirtualDestructor);
    }
}

impl FinalizerTraitImpl_aca6_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const ChildOfBaseWithVirtualDestructor_vtable)).destroy)(
            obj as *mut ChildOfBaseWithVirtualDestructor,
        );
    }
}

impl FinalizerTraitImpl_Cloner_Persistent_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { Cloner_Persistent::dtor(obj as *mut Cloner_Persistent); }
}

impl FinalizerTraitImpl_Cloner_WeakPersistent_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { Cloner_WeakPersistent::dtor(obj as *mut Cloner_WeakPersistent); }
}

impl FinalizerTraitImpl_Cloner_CrossThreadPersistent_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        Cloner_CrossThreadPersistent::dtor(obj as *mut Cloner_CrossThreadPersistent);
    }
}

impl FinalizerTraitImpl_07fa_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        Cloner_WeakCrossThreadPersistent::dtor(obj as *mut Cloner_WeakCrossThreadPersistent);
    }
}

impl internal_FinalizerTraitImpl_CompactableGCed_1_Destructor_1a321 {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { CompactableGCed::dtor(obj as *mut CompactableGCed); }
}

impl FinalizerTraitImpl_CustomGCed1_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { CustomGCed1::dtor(obj as *mut CustomGCed1); }
}

impl FinalizerTraitImpl_CustomGCed2_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { CustomGCed2::dtor(obj as *mut CustomGCed2); }
}

impl FinalizerTraitImpl_CustomGCedFinal1_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { CustomGCedFinal1::dtor(obj as *mut CustomGCedFinal1); }
}

impl FinalizerTraitImpl_CustomGCedFinal2_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { CustomGCedFinal2::dtor(obj as *mut CustomGCedFinal2); }
}

impl FinalizerTraitImpl_DestructionCounter_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { DestructionCounter::dtor(obj as *mut DestructionCounter); }
}

impl FinalizerTraitImpl_ExpectAtomicPause_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { ExpectAtomicPause::dtor(obj as *mut ExpectAtomicPause); }
}

impl FinalizerTraitImpl_LargeFinalizable_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const LargeFinalizable_vtable)).destroy)(obj as *mut LargeFinalizable);
    }
}

impl FinalizerTraitImpl_NormalFinalizable_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const NormalFinalizable_vtable)).destroy)(obj as *mut NormalFinalizable);
    }
}

impl FinalizerTraitImpl_Foo_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { Foo::dtor(obj as *mut Foo); }
}

impl FinalizerTraitImpl_GCInDestructor_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { GCInDestructor::dtor(obj as *mut GCInDestructor); }
}

impl FinalizerTraitImpl_GCed_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { GCed::dtor(obj as *mut GCed); }
}

impl FinalizerTraitImpl_GCed_128_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const GCed_128_vtable)).destroy)(obj as *mut GCed_128);
    }
}

impl FinalizerTraitImpl_GCed_131072_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const GCed_131072_vtable)).destroy)(obj as *mut GCed_131072);
    }
}

impl FinalizerTraitImpl_GCed_1_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { ((**(obj as *const *const GCed_1_vtable)).destroy)(obj as *mut GCed_1); }
}

impl FinalizerTraitImpl_GCed_240_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const GCed_240_vtable)).destroy)(obj as *mut GCed_240);
    }
}

impl FinalizerTraitImpl_GCed_256_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const GCed_256_vtable)).destroy)(obj as *mut GCed_256);
    }
}

impl FinalizerTraitImpl_GCed_32_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const GCed_32_vtable)).destroy)(obj as *mut GCed_32);
    }
}

impl FinalizerTraitImpl_GCed_64_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const GCed_64_vtable)).destroy)(obj as *mut GCed_64);
    }
}

impl FinalizerTraitImpl_GCed_8_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { ((**(obj as *const *const GCed_8_vtable)).destroy)(obj as *mut GCed_8); }
}

impl FinalizerTraitImpl_6869_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        GCedExpectSweepingOnOwningThread::dtor(obj as *mut GCedExpectSweepingOnOwningThread);
    }
}

impl FinalizerTraitImpl_GCedWithDestructor_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { GCedWithDestructor::dtor(obj as *mut GCedWithDestructor); }
}

impl FinalizerTraitImpl_GCedWithFinalizer_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { GCedWithFinalizer::dtor(obj as *mut GCedWithFinalizer); }
}

impl FinalizerTraitImpl_f0fe_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        GCedWithInConstructionCallbackWithMember::dtor(obj as *mut GCedWithInConstructionCallbackWithMember);
    }
}

impl FinalizerTraitImpl_GCedWithMembers_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { GCedWithMembers::dtor(obj as *mut GCedWithMembers); }
}

impl FinalizerTraitImpl_Holder_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { Holder::dtor(obj as *mut Holder); }
}

impl FinalizerTraitImpl_c10f_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        LargeObjectCheckingPayloadForZeroMemory::dtor(obj as *mut LargeObjectCheckingPayloadForZeroMemory);
    }
}

impl FinalizerTraitImpl_PointsBack_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { PointsBack::dtor(obj as *mut PointsBack); }
}

impl FinalizerTraitImpl_Large_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { ((**(obj as *const *const Large_vtable)).destroy)(obj as *mut Large); }
}

impl FinalizerTraitImpl_SimpleGCed_16_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const SimpleGCed_16_vtable)).destroy)(obj as *mut SimpleGCed_16);
    }
}

impl FinalizerTraitImpl_Small_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { ((**(obj as *const *const Small_vtable)).destroy)(obj as *mut Small); }
}

impl FinalizerTraitImpl_SubClass_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { SubClass::dtor(obj as *mut SubClass); }
}

impl FinalizerTraitImpl_SubData_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { SubData::dtor(obj as *mut SubData); }
}

impl FinalizerTraitImpl_SuperClass_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const SuperClass_vtable)).destroy)(obj as *mut SuperClass);
    }
}

impl FinalizerTraitImpl_TypeWithDestructor_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { TypeWithDestructor::dtor(obj as *mut TypeWithDestructor); }
}

impl FinalizerTraitImpl_TypeWithVirtualDestructorBase_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const TypeWithVirtualDestructorBase_vtable)).destroy)(
            obj as *mut TypeWithVirtualDestructorBase,
        );
    }
}

impl FinalizerTraitImpl_ConsoleImpl_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const ConsoleImpl_vtable)).destroy)(obj as *mut ConsoleImpl);
    }
}

impl FinalizerTraitImpl_GCedWithDynamicName_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const GCedWithDynamicName_vtable)).destroy)(obj as *mut GCedWithDynamicName);
    }
}

impl FinalizerTraitImpl_8e50_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ResetReferenceInDestructorObject::dtor(obj as *mut ResetReferenceInDestructorObject);
    }
}

impl internal_FinalizerTraitImpl_Wrappable_1_Destructor_5525e {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) { Wrappable::dtor(obj as *mut Wrappable); }
}

impl internal_FinalizerTraitImpl_Wrappable_1_Destructor_276a3 {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable::dtor(
            obj as *mut crate::test_::unittests::heap::cppgc_js::young_unified_heap_unittest::Wrappable,
        );
    }
}

impl FinalizerTraitImpl_WrappedContext_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const WrappedContext_vtable)).destroy)(obj as *mut WrappedContext);
    }
}

impl internal_FinalizerTraitImpl_CompactableGCed_1_Destructor_1cc18 {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const CompactableGCed_vtable)).destroy)(
            obj as *mut crate::test_::unittests::heap::cppgc_js::unified_heap_snapshot_unittest::CompactableGCed,
        );
    }
}

impl FinalizerTraitImpl_DummyWrappable_1_Destructor {
    #[inline]
    pub unsafe fn Call(obj: *mut rt::c_void) {
        ((**(obj as *const *const DummyWrappable_vtable)).destroy)(obj as *mut DummyWrappable);
    }
}

impl FinalizerTraitImpl_AllocatingFinalizer_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_AllocatingFinalizer_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_BaseWithVirtualDestructor_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) {
        FinalizerTraitImpl_BaseWithVirtualDestructor_1_Destructor::Call(obj);
    }
}

impl FinalizerTraitImpl_aca6 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_aca6_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_Cloner_Persistent_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_Cloner_Persistent_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_Cloner_WeakPersistent_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_Cloner_WeakPersistent_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_Cloner_CrossThreadPersistent_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) {
        FinalizerTraitImpl_Cloner_CrossThreadPersistent_1_Destructor::Call(obj);
    }
}

impl FinalizerTraitImpl_07fa {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_07fa_Destructor::Call(obj); }
}

impl internal_FinalizerTraitImpl_CompactableGCed_1_39954 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) {
        internal_FinalizerTraitImpl_CompactableGCed_1_Destructor_1a321::Call(obj);
    }
}

impl FinalizerTraitImpl_CustomGCed1_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_CustomGCed1_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_CustomGCed2_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_CustomGCed2_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_CustomGCedFinal1_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_CustomGCedFinal1_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_CustomGCedFinal2_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_CustomGCedFinal2_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_DestructionCounter_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_DestructionCounter_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_ExpectAtomicPause_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_ExpectAtomicPause_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_LargeFinalizable_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_LargeFinalizable_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_NormalFinalizable_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_NormalFinalizable_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_Foo_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_Foo_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_GCInDestructor_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCInDestructor_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_GCed_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCed_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_GCed_128_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCed_128_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_GCed_131072_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCed_131072_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_GCed_1_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCed_1_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_GCed_240_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCed_240_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_GCed_256_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCed_256_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_GCed_32_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCed_32_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_GCed_64_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCed_64_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_GCed_8_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCed_8_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_6869 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_6869_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_GCedWithDestructor_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCedWithDestructor_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_GCedWithFinalizer_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCedWithFinalizer_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_f0fe {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_f0fe_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_GCedWithMembers_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCedWithMembers_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_Holder_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_Holder_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_c10f {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_c10f_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_PointsBack_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_PointsBack_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_Large_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_Large_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_SimpleGCed_16_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_SimpleGCed_16_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_Small_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_Small_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_SubClass_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_SubClass_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_SubData_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_SubData_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_SuperClass_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_SuperClass_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_c9a3 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_c9a3_Custom::Call(obj); }
}

impl FinalizerTraitImpl_c72a {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_c72a_Custom::Call(obj); }
}

impl FinalizerTraitImpl_TypeWithDestructor_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_TypeWithDestructor_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_TypeWithVirtualDestructorBase_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) {
        FinalizerTraitImpl_TypeWithVirtualDestructorBase_1_Destructor::Call(obj);
    }
}

impl FinalizerTraitImpl_ConsoleImpl_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_ConsoleImpl_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_GCedWithDynamicName_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCedWithDynamicName_1_Destructor::Call(obj); }
}

impl FinalizerTraitImpl_8e50 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_8e50_Destructor::Call(obj); }
}

impl internal_FinalizerTraitImpl_Wrappable_1_b3828 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) {
        internal_FinalizerTraitImpl_Wrappable_1_Destructor_5525e::Call(obj);
    }
}

impl internal_FinalizerTraitImpl_Wrappable_1_f3140 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) {
        internal_FinalizerTraitImpl_Wrappable_1_Destructor_276a3::Call(obj);
    }
}

impl FinalizerTraitImpl_WrappedContext_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_WrappedContext_1_Destructor::Call(obj); }
}

impl internal_FinalizerTraitImpl_CompactableGCed_1_b3dd9 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) {
        internal_FinalizerTraitImpl_CompactableGCed_1_Destructor_1cc18::Call(obj);
    }
}

impl FinalizerTraitImpl_DummyWrappable_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_DummyWrappable_1_Destructor::Call(obj); }
}

// The FinalizerTrait is used to determine if a type requires finalization and
// what finalization means.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_AllocatingFinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_BaseWithVirtualDestructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_ChildOfBaseWithVirtualDestructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_ClassWithName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_Cloner_Persistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_Cloner_WeakPersistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_Cloner_CrossThreadPersistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_Cloner_WeakCrossThreadPersistent {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FinalizerTrait_CompactableGCed_fdc7e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_CustomGCed1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_CustomGCed2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_CustomGCedFinal1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_CustomGCedFinal2 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_DestructionCounter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_ExpectAtomicPause {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_LargeFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_NormalFinalizable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_Foo {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_GCInDestructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_GCed_128 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_GCed_131072 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_GCed_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_GCed_240 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_GCed_256 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_GCed_32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_GCed_64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_GCed_8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FinalizerTrait_GCed_b4e28 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_GCedExpectSweepingOnOwningThread {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_GCedWithCompositeWithVtable {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_GCedWithDestructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_GCedWithFinalizer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_b730 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_GCedWithMembers {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_f55c {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_Holder {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_20e1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_PointsBack {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_Large {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_SimpleGCed_16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_Small {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_SubClass {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_SubData {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_SuperClass {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_TypeWithCustomFinalizationMethod {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_f0c4 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_TypeWithDestructor {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_TypeWithVirtualDestructorBase {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_ConsoleImpl {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FinalizerTrait_GCed_4f3e6 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FinalizerTrait_GCed_d9d42 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_GCedWithDynamicName {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_ResetReferenceInDestructorObject {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FinalizerTrait_Wrappable_358b7 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FinalizerTrait_Wrappable_05c9a {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_WrappedContext {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_FinalizerTrait_CompactableGCed_d5c16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_GCedWithWeakMember {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FinalizerTrait_DummyWrappable {
    pub _empty: u8,
}

impl FinalizerTrait_AllocatingFinalizer {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_AllocatingFinalizer_1::Finalize(obj); }
}

impl FinalizerTrait_BaseWithVirtualDestructor {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_BaseWithVirtualDestructor_1::Finalize(obj); }
}

impl FinalizerTrait_ChildOfBaseWithVirtualDestructor {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_aca6::Finalize(obj); }
}

impl FinalizerTrait_ClassWithName {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) {}
}

impl FinalizerTrait_Cloner_Persistent {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_Cloner_Persistent_1::Finalize(obj); }
}

impl FinalizerTrait_Cloner_WeakPersistent {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_Cloner_WeakPersistent_1::Finalize(obj); }
}

impl FinalizerTrait_Cloner_CrossThreadPersistent {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_Cloner_CrossThreadPersistent_1::Finalize(obj); }
}

impl FinalizerTrait_Cloner_WeakCrossThreadPersistent {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_07fa::Finalize(obj); }
}

impl internal_FinalizerTrait_CompactableGCed_fdc7e {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { internal_FinalizerTraitImpl_CompactableGCed_1_39954::Finalize(obj); }
}

impl FinalizerTrait_CustomGCed1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_CustomGCed1_1::Finalize(obj); }
}

impl FinalizerTrait_CustomGCed2 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_CustomGCed2_1::Finalize(obj); }
}

impl FinalizerTrait_CustomGCedFinal1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_CustomGCedFinal1_1::Finalize(obj); }
}

impl FinalizerTrait_CustomGCedFinal2 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_CustomGCedFinal2_1::Finalize(obj); }
}

impl FinalizerTrait_DestructionCounter {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_DestructionCounter_1::Finalize(obj); }
}

impl FinalizerTrait_ExpectAtomicPause {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_ExpectAtomicPause_1::Finalize(obj); }
}

impl FinalizerTrait_LargeFinalizable {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_LargeFinalizable_1::Finalize(obj); }
}

impl FinalizerTrait_NormalFinalizable {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_NormalFinalizable_1::Finalize(obj); }
}

impl FinalizerTrait_Foo {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_Foo_1::Finalize(obj); }
}

impl FinalizerTrait_GCInDestructor {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCInDestructor_1::Finalize(obj); }
}

impl FinalizerTrait_GCed_128 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCed_128_1::Finalize(obj); }
}

impl FinalizerTrait_GCed_131072 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCed_131072_1::Finalize(obj); }
}

impl FinalizerTrait_GCed_1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCed_1_1::Finalize(obj); }
}

impl FinalizerTrait_GCed_240 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCed_240_1::Finalize(obj); }
}

impl FinalizerTrait_GCed_256 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCed_256_1::Finalize(obj); }
}

impl FinalizerTrait_GCed_32 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCed_32_1::Finalize(obj); }
}

impl FinalizerTrait_GCed_64 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCed_64_1::Finalize(obj); }
}

impl FinalizerTrait_GCed_8 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCed_8_1::Finalize(obj); }
}

impl internal_FinalizerTrait_GCed_b4e28 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCed_1::Finalize(obj); }
}

impl FinalizerTrait_GCedExpectSweepingOnOwningThread {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_6869::Finalize(obj); }
}

impl FinalizerTrait_GCedWithCompositeWithVtable {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) {}
}

impl FinalizerTrait_GCedWithDestructor {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCedWithDestructor_1::Finalize(obj); }
}

impl FinalizerTrait_GCedWithFinalizer {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCedWithFinalizer_1::Finalize(obj); }
}

impl FinalizerTrait_b730 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_f0fe::Finalize(obj); }
}

impl FinalizerTrait_GCedWithMembers {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCedWithMembers_1::Finalize(obj); }
}

impl FinalizerTrait_f55c {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) {}
}

impl FinalizerTrait_Holder {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_Holder_1::Finalize(obj); }
}

impl FinalizerTrait_20e1 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_c10f::Finalize(obj); }
}

impl FinalizerTrait_PointsBack {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_PointsBack_1::Finalize(obj); }
}

impl FinalizerTrait_Large {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_Large_1::Finalize(obj); }
}

impl FinalizerTrait_SimpleGCed_16 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_SimpleGCed_16_1::Finalize(obj); }
}

impl FinalizerTrait_Small {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_Small_1::Finalize(obj); }
}

impl FinalizerTrait_SubClass {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_SubClass_1::Finalize(obj); }
}

impl FinalizerTrait_SubData {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_SubData_1::Finalize(obj); }
}

impl FinalizerTrait_SuperClass {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_SuperClass_1::Finalize(obj); }
}

impl FinalizerTrait_TypeWithCustomFinalizationMethod {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_c9a3::Finalize(obj); }
}

impl FinalizerTrait_f0c4 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_c72a::Finalize(obj); }
}

impl FinalizerTrait_TypeWithDestructor {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_TypeWithDestructor_1::Finalize(obj); }
}

impl FinalizerTrait_TypeWithVirtualDestructorBase {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_TypeWithVirtualDestructorBase_1::Finalize(obj); }
}

impl FinalizerTrait_ConsoleImpl {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_ConsoleImpl_1::Finalize(obj); }
}

impl internal_FinalizerTrait_GCed_d9d42 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) {}
}

impl internal_FinalizerTrait_GCed_4f3e6 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) {}
}

impl FinalizerTrait_GCedWithDynamicName {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_GCedWithDynamicName_1::Finalize(obj); }
}

impl FinalizerTrait_ResetReferenceInDestructorObject {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_8e50::Finalize(obj); }
}

impl internal_FinalizerTrait_Wrappable_05c9a {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { internal_FinalizerTraitImpl_Wrappable_1_f3140::Finalize(obj); }
}

impl internal_FinalizerTrait_Wrappable_358b7 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { internal_FinalizerTraitImpl_Wrappable_1_b3828::Finalize(obj); }
}

impl FinalizerTrait_WrappedContext {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_WrappedContext_1::Finalize(obj); }
}

impl internal_FinalizerTrait_CompactableGCed_d5c16 {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { internal_FinalizerTraitImpl_CompactableGCed_1_b3dd9::Finalize(obj); }
}

impl FinalizerTrait_GCedWithWeakMember {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) {}
}

impl FinalizerTrait_DummyWrappable {
    #[inline]
    pub unsafe fn Finalize(obj: *mut rt::c_void) { FinalizerTraitImpl_DummyWrappable_1::Finalize(obj); }
}

// The callback used to finalize an object of type T.
pub static FinalizerTrait_TypeWithCustomFinalizationMethod_kCallback: rt::Const<Option<unsafe fn(*mut rt::c_void)>> =
    rt::Const::new(Some(FinalizerTrait_TypeWithCustomFinalizationMethod::Finalize));

pub static FinalizerTrait_f0c4_kCallback: rt::Const<Option<unsafe fn(*mut rt::c_void)>> =
    rt::Const::new(Some(FinalizerTrait_f0c4::Finalize));

pub static FinalizerTrait_TypeWithDestructor_kCallback: rt::Const<Option<unsafe fn(*mut rt::c_void)>> =
    rt::Const::new(Some(FinalizerTrait_TypeWithDestructor::Finalize));

pub static FinalizerTrait_TypeWithPrimitive_kCallback: rt::Const<Option<unsafe fn(*mut rt::c_void)>> =
    rt::Const::new(None);

pub static FinalizerTrait_TypeWithVirtualDestructorBase_kCallback: rt::Const<Option<unsafe fn(*mut rt::c_void)>> =
    rt::Const::new(Some(FinalizerTrait_TypeWithVirtualDestructorBase::Finalize));

pub static FinalizerTrait_TypeWithoutDestructor_kCallback: rt::Const<Option<unsafe fn(*mut rt::c_void)>> =
    rt::Const::new(None);
