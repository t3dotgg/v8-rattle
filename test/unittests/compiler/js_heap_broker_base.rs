// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-heap-broker-base.h

use crate::lib::__memory::unique_ptr::{
    __Cr_default_delete_b7b17, make_unique_T_712, op_eq, unique_ptr_CanonicalHandlesMap, unique_ptr_PersistentHandles,
};
use crate::lib::__optional::optional::{__Cr_optional_695cf, __optional_move_base_PersistentHandlesScope_0};
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::js_heap_broker::{CurrentHeapBrokerScope, JSHeapBroker, JSHeapBrokerScopeForTesting};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{Handle, Handle_Number};
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_Number, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::utils::identity_map::internal_IdentityMap_77165;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalHandles {
    pub isolate_: *mut Isolate,
    pub canonical_handles_: unique_ptr_CanonicalHandlesMap,
}

impl rt::Destroy for CanonicalHandles {
    #[inline(always)]
    unsafe fn destroy(this: *mut CanonicalHandles) { CanonicalHandles::dtor(this) }
}

impl CanonicalHandles {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_CanonicalHandlesMap::__Cr_dtor_6edbe(&raw mut (*this).canonical_handles_);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, zone: *mut Zone) -> Self {
        Self {
            isolate_: isolate,
            canonical_handles_: make_unique_T_712::<internal_IdentityMap_77165<*mut usize>>(
                internal_IdentityMap_77165::<*mut usize>::internal_new_Heap_ptr_ZoneAllocationPolicy_f0d16(
                    Isolate::heap(isolate),
                    ZoneAllocationPolicy::new_Zone_ptr(zone),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn Create<T: Copy>(this: *mut Self, object: internal_Tagged_c3d49<T, Tagged_HeapObject>) -> Handle<T> {
        rt::check!(
            !op_eq::<
                internal_IdentityMap_77165<*mut usize>,
                __Cr_default_delete_b7b17<internal_IdentityMap_77165<*mut usize>>,
            >((*this).canonical_handles_, std::ptr::null_mut::<rt::c_void>()),
            V8_Fatal,
            c"(canonical_handles_) != nullptr"
        );
        let find_result = internal_IdentityMap_77165::<*mut usize>::FindOrInsert(
            (*this).canonical_handles_.op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if !find_result.already_exists {
            *find_result.entry =
                Handle::<T>::internal_new_T_Isolate_ptr_8d6f3(object, (*this).isolate_).base.location();
        }
        Handle::<T>::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn Create_44<T: Copy>(this: *mut Self, handle: Handle<T>) -> Handle<T> {
        Self::Create::<T>(this, handle.internal_op_deref_const_a21ff())
    }

    #[inline]
    pub unsafe fn Detach(this: *mut Self) -> unique_ptr_CanonicalHandlesMap {
        unique_ptr_CanonicalHandlesMap::new(&raw mut (*this).canonical_handles_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSHeapBrokerTestBase {
    pub broker_: JSHeapBroker,
    pub broker_scope_: JSHeapBrokerScopeForTesting,
    pub current_broker_: CurrentHeapBrokerScope,
    pub persistent_scope_: __Cr_optional_695cf<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0>,
}

impl JSHeapBrokerTestBase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut isolate: *mut Isolate, zone: *mut Zone) {
        JSHeapBroker::ctor(&raw mut (*this).broker_, isolate, zone);
        (*this).broker_scope_ = JSHeapBrokerScopeForTesting::new(
            &raw mut (*this).broker_,
            make_unique_T_712::<internal_IdentityMap_77165<*mut usize>>(
                internal_IdentityMap_77165::<*mut usize>::internal_new_Heap_ptr_ZoneAllocationPolicy_f0d16(
                    Isolate::heap(isolate),
                    ZoneAllocationPolicy::new_Zone_ptr(zone),
                ),
            ),
        );
        _ = CurrentHeapBrokerScope::new(&raw mut (*this).broker_);
        (*this).persistent_scope_ = __Cr_optional_695cf::<
            PersistentHandlesScope,
            __optional_move_base_PersistentHandlesScope_0,
        >::__Cr_new_5e35f();
        if !PersistentHandlesScope::IsActive(isolate) {
            __Cr_optional_695cf::<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0>::__Cr_emplace_Isolate_ptr_ref_467_c744d(&raw mut (*this).persistent_scope_, &raw mut isolate);
        }
    }

    #[inline]
    pub unsafe fn ctor_CanonicalHandles_ref(
        this: *mut Self,
        mut isolate: *mut Isolate,
        zone: *mut Zone,
        handles: *mut CanonicalHandles,
    ) {
        JSHeapBroker::ctor(&raw mut (*this).broker_, isolate, zone);
        (*this).broker_scope_ =
            JSHeapBrokerScopeForTesting::new(&raw mut (*this).broker_, CanonicalHandles::Detach(handles));
        _ = CurrentHeapBrokerScope::new(&raw mut (*this).broker_);
        (*this).persistent_scope_ = __Cr_optional_695cf::<
            PersistentHandlesScope,
            __optional_move_base_PersistentHandlesScope_0,
        >::__Cr_new_5e35f();
        if !PersistentHandlesScope::IsActive(isolate) {
            __Cr_optional_695cf::<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0>::__Cr_emplace_Isolate_ptr_ref_467_c744d(&raw mut (*this).persistent_scope_, &raw mut isolate);
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if __Cr_optional_695cf::<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0>::__Cr_to_bool_const_a5a8d(&raw const (*this).persistent_scope_) {
            &mut rt::scoped(PersistentHandlesScope::Detach(__Cr_optional_695cf::<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0>::__Cr_op_arrow_85e75(&raw mut (*this).persistent_scope_))).0 as *mut unique_ptr_PersistentHandles;
        }
        __Cr_optional_695cf::<PersistentHandlesScope, __optional_move_base_PersistentHandlesScope_0>::__Cr_dtor_36724(
            &raw mut (*this).persistent_scope_,
        );
        JSHeapBrokerScopeForTesting::dtor(&raw mut (*this).broker_scope_);
        JSHeapBroker::dtor(&raw mut (*this).broker_);
    }

    #[inline]
    pub unsafe fn broker(this: *mut Self) -> *mut JSHeapBroker { &raw mut (*this).broker_ }

    #[inline]
    pub unsafe fn CanonicalHandle<T: Copy>(
        this: *mut Self,
        object: internal_Tagged_c3d49<T, Tagged_HeapObject>,
    ) -> Handle<T> {
        JSHeapBroker::compiler_CanonicalPersistentHandle_T_293_084a3::<T>(Self::broker(this), object)
    }

    #[inline]
    pub unsafe fn CanonicalHandle_Number(this: *mut Self, object: Tagged_Number) -> Handle_Number {
        JSHeapBroker::compiler_CanonicalPersistentHandle_T_293_76f19::<internal_Union_e13b5<Smi, HeapNumber>>(
            Self::broker(this),
            object,
        )
    }
}
