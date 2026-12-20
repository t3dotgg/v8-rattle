// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-heap-broker-base.h

use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::js_heap_broker::{CurrentHeapBrokerScope, JSHeapBroker, JSHeapBrokerScopeForTesting};
use crate::src::copies::lib::__memory::unique_ptr::{
    make_unique_4c41, unique_ptr_CanonicalHandlesMap, unique_ptr_PersistentHandles,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    Handle_Context, Handle_HeapNumber, Handle_JSObject, Handle_NativeContext, Handle_Number, Handle_ScopeInfo,
    Handle_String_,
};
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::objects::tagged::{
    Tagged_Context, Tagged_HeapNumber, Tagged_JSObject, Tagged_NativeContext, Tagged_Number, Tagged_Object,
    Tagged_ScopeInfo, Tagged_String_,
};
use crate::src::utils::identity_map::CanonicalHandlesMap;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use crate::test_::unittests::copies::lib::__memory::unique_ptr::op_eq_435d;
use crate::test_::unittests::copies::lib::__optional::optional::optional_PersistentHandlesScope;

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
    pub unsafe fn dtor(this: *mut Self) { unique_ptr_CanonicalHandlesMap::dtor(&raw mut (*this).canonical_handles_); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, zone: *mut Zone) -> Self {
        Self {
            isolate_: isolate,
            canonical_handles_: make_unique_4c41(Isolate::heap(isolate), ZoneAllocationPolicy::new_Zone_ptr(zone)),
        }
    }

    #[inline]
    pub unsafe fn Create_Context_Tagged_Context(this: *mut Self, object: Tagged_Context) -> Handle_Context {
        rt::check!(
            !op_eq_435d((*this).canonical_handles_, std::ptr::null_mut::<rt::c_void>()),
            V8_Fatal,
            c"(canonical_handles_) != nullptr"
        );
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_.op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if !find_result.already_exists {
            *find_result.entry =
                Handle_Context::new_Tagged_Context_Isolate_ptr(object, (*this).isolate_).base.location();
        }
        Handle_Context::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn Create_NativeContext_Tagged_NativeContext(
        this: *mut Self,
        object: Tagged_NativeContext,
    ) -> Handle_NativeContext {
        rt::check!(
            !op_eq_435d((*this).canonical_handles_, std::ptr::null_mut::<rt::c_void>()),
            V8_Fatal,
            c"(canonical_handles_) != nullptr"
        );
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_.op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if !find_result.already_exists {
            *find_result.entry =
                Handle_NativeContext::new_Tagged_NativeContext(object, (*this).isolate_).base.location();
        }
        Handle_NativeContext::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn Create_String__Tagged_String_(this: *mut Self, object: Tagged_String_) -> Handle_String_ {
        rt::check!(
            !op_eq_435d((*this).canonical_handles_, std::ptr::null_mut::<rt::c_void>()),
            V8_Fatal,
            c"(canonical_handles_) != nullptr"
        );
        let find_result = CanonicalHandlesMap::FindOrInsert(
            (*this).canonical_handles_.op_arrow(),
            Tagged_Object::new_TaggedImpl_1_usize(object.base.base),
        );
        if !find_result.already_exists {
            *find_result.entry =
                Handle_String_::new_Tagged_String__Isolate_ptr(object, (*this).isolate_).base.location();
        }
        Handle_String_::new_usize_ptr(*find_result.entry)
    }

    #[inline]
    pub unsafe fn Create_Context(this: *mut Self, handle: Handle_Context) -> Handle_Context {
        Self::Create_Context_Tagged_Context(this, handle.op_deref())
    }

    #[inline]
    pub unsafe fn Create_NativeContext(this: *mut Self, handle: Handle_NativeContext) -> Handle_NativeContext {
        Self::Create_NativeContext_Tagged_NativeContext(this, handle.op_deref())
    }

    #[inline]
    pub unsafe fn Create_String_(this: *mut Self, handle: Handle_String_) -> Handle_String_ {
        Self::Create_String__Tagged_String_(this, handle.op_deref())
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
    pub persistent_scope_: optional_PersistentHandlesScope,
}

impl JSHeapBrokerTestBase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut isolate: *mut Isolate, zone: *mut Zone) {
        JSHeapBroker::ctor(&raw mut (*this).broker_, isolate, zone);
        (*this).broker_scope_ = JSHeapBrokerScopeForTesting::new(
            &raw mut (*this).broker_,
            make_unique_4c41(Isolate::heap(isolate), ZoneAllocationPolicy::new_Zone_ptr(zone)),
        );
        _ = CurrentHeapBrokerScope::new(&raw mut (*this).broker_);
        (*this).persistent_scope_ = optional_PersistentHandlesScope::new();
        if !PersistentHandlesScope::IsActive(isolate) {
            optional_PersistentHandlesScope::emplace_Isolate_ptr_ref_0(
                &raw mut (*this).persistent_scope_,
                &raw mut isolate,
            );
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
        (*this).persistent_scope_ = optional_PersistentHandlesScope::new();
        if !PersistentHandlesScope::IsActive(isolate) {
            optional_PersistentHandlesScope::emplace_Isolate_ptr_ref_0(
                &raw mut (*this).persistent_scope_,
                &raw mut isolate,
            );
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if optional_PersistentHandlesScope::to_bool(&raw const (*this).persistent_scope_) {
            &mut rt::scoped(PersistentHandlesScope::Detach(optional_PersistentHandlesScope::op_arrow(
                &raw mut (*this).persistent_scope_,
            )))
            .0 as *mut unique_ptr_PersistentHandles;
        }
        optional_PersistentHandlesScope::dtor(&raw mut (*this).persistent_scope_);
        JSHeapBrokerScopeForTesting::dtor(&raw mut (*this).broker_scope_);
        JSHeapBroker::dtor(&raw mut (*this).broker_);
    }

    #[inline]
    pub unsafe fn broker(this: *mut Self) -> *mut JSHeapBroker { &raw mut (*this).broker_ }

    #[inline]
    pub unsafe fn CanonicalHandle_Context(this: *mut Self, object: Tagged_Context) -> Handle_Context {
        JSHeapBroker::CanonicalPersistentHandle_Context(Self::broker(this), object)
    }

    #[inline]
    pub unsafe fn CanonicalHandle_HeapNumber(this: *mut Self, object: Tagged_HeapNumber) -> Handle_HeapNumber {
        JSHeapBroker::CanonicalPersistentHandle_HeapNumber_Tagged_HeapNumber(Self::broker(this), object)
    }

    #[inline]
    pub unsafe fn CanonicalHandle_JSObject(this: *mut Self, object: Tagged_JSObject) -> Handle_JSObject {
        JSHeapBroker::CanonicalPersistentHandle_JSObject_Tagged_JSObject(Self::broker(this), object)
    }

    #[inline]
    pub unsafe fn CanonicalHandle_NativeContext(this: *mut Self, object: Tagged_NativeContext) -> Handle_NativeContext {
        JSHeapBroker::CanonicalPersistentHandle_NativeContext(Self::broker(this), object)
    }

    #[inline]
    pub unsafe fn CanonicalHandle_ScopeInfo(this: *mut Self, object: Tagged_ScopeInfo) -> Handle_ScopeInfo {
        JSHeapBroker::CanonicalPersistentHandle_ScopeInfo_Tagged_ScopeInfo(Self::broker(this), object)
    }

    #[inline]
    pub unsafe fn CanonicalHandle_String_(this: *mut Self, object: Tagged_String_) -> Handle_String_ {
        JSHeapBroker::CanonicalPersistentHandle_String__Tagged_String_(Self::broker(this), object)
    }

    #[inline]
    pub unsafe fn CanonicalHandle_Number(this: *mut Self, object: Tagged_Number) -> Handle_Number {
        JSHeapBroker::CanonicalPersistentHandle_Number(Self::broker(this), object)
    }
}
