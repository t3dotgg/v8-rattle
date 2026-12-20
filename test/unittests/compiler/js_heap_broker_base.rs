// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-heap-broker-base.h

use crate::lib::memory::{
    UniquePtrCanonicalHandlesMap, UniquePtrPersistentHandles, default_delete, eq_unique_ptr, make_unique,
};
use crate::lib::optional::{OptionalMoveBasePersistentHandlesScope, optional_2};
use crate::src::base::logging::v8_fatal;
use crate::src::compiler::js_heap_broker::{
    CanonicalPersistentHandle, CurrentHeapBrokerScope, JSHeapBroker, JSHeapBrokerScopeForTesting,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle;
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::utils::identity_map::IdentityMapZoneAllocationPolicy;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalHandles {
    pub isolate: *mut Isolate,
    pub canonical_handles: UniquePtrCanonicalHandlesMap,
}

impl CanonicalHandles {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrCanonicalHandlesMap::destroy::<(), (), ()>(&raw mut (*this).canonical_handles);
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, zone: *mut Zone) -> Self {
        Self {
            isolate,
            canonical_handles: make_unique::<IdentityMapZoneAllocationPolicy<*mut usize>>(
                IdentityMapZoneAllocationPolicy::<*mut usize>::new(
                    Isolate::heap(isolate),
                    ZoneAllocationPolicy::with_zone(zone),
                ),
            ),
        }
    }

    #[inline]
    pub unsafe fn create<T: Copy>(this: *mut Self, object: Tagged<T>) -> Handle<T> {
        rt::check!(
            !eq_unique_ptr::<
                IdentityMapZoneAllocationPolicy<*mut usize>,
                default_delete<IdentityMapZoneAllocationPolicy<*mut usize>>,
            >((*this).canonical_handles, std::ptr::null_mut::<rt::c_void>()),
            v8_fatal,
            c"(canonical_handles_) != nullptr"
        );
        let find_result = IdentityMapZoneAllocationPolicy::<*mut usize>::find_or_insert_tagged(
            (*this).canonical_handles.arrow(),
            TaggedObject::from_tagged_impl(object.base.base),
        );
        if !find_result.already_exists {
            *find_result.entry = Handle::<T>::with_object(object, (*this).isolate).base.location();
        }
        Handle::with_location(*find_result.entry)
    }

    #[inline]
    pub unsafe fn create_handle<T: Copy>(this: *mut Self, handle: Handle<T>) -> Handle<T> {
        Self::create::<T>(this, handle.deref())
    }

    #[inline]
    pub unsafe fn detach(this: *mut Self) -> UniquePtrCanonicalHandlesMap {
        UniquePtrCanonicalHandlesMap::new_move(&raw mut (*this).canonical_handles)
    }
}

impl rt::Destroy for CanonicalHandles {
    #[inline(always)]
    unsafe fn destroy(this: *mut CanonicalHandles) { CanonicalHandles::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSHeapBrokerTestBase {
    pub broker: JSHeapBroker,
    pub broker_scope: JSHeapBrokerScopeForTesting,
    pub current_broker: CurrentHeapBrokerScope,
    pub persistent_scope: optional_2<PersistentHandlesScope, OptionalMoveBasePersistentHandlesScope>,
}

impl JSHeapBrokerTestBase {
    #[inline]
    pub unsafe fn construct(this: *mut Self, mut isolate: *mut Isolate, zone: *mut Zone) {
        JSHeapBroker::construct(&raw mut (*this).broker, isolate, zone);
        (*this).broker_scope = JSHeapBrokerScopeForTesting::new(
            &raw mut (*this).broker,
            make_unique::<IdentityMapZoneAllocationPolicy<*mut usize>>(
                IdentityMapZoneAllocationPolicy::<*mut usize>::new(
                    Isolate::heap(isolate),
                    ZoneAllocationPolicy::with_zone(zone),
                ),
            ),
        );
        _ = CurrentHeapBrokerScope::new(&raw mut (*this).broker);
        (*this).persistent_scope = optional_2::<PersistentHandlesScope, OptionalMoveBasePersistentHandlesScope>::new();
        if !PersistentHandlesScope::is_active(isolate) {
            optional_2::<PersistentHandlesScope, OptionalMoveBasePersistentHandlesScope>::emplace_3::<Isolate>(
                &raw mut (*this).persistent_scope,
                &raw mut isolate,
            );
        }
    }

    #[inline]
    pub unsafe fn construct_with_handles(
        this: *mut Self,
        mut isolate: *mut Isolate,
        zone: *mut Zone,
        handles: *mut CanonicalHandles,
    ) {
        JSHeapBroker::construct(&raw mut (*this).broker, isolate, zone);
        (*this).broker_scope =
            JSHeapBrokerScopeForTesting::new(&raw mut (*this).broker, CanonicalHandles::detach(handles));
        _ = CurrentHeapBrokerScope::new(&raw mut (*this).broker);
        (*this).persistent_scope = optional_2::<PersistentHandlesScope, OptionalMoveBasePersistentHandlesScope>::new();
        if !PersistentHandlesScope::is_active(isolate) {
            optional_2::<PersistentHandlesScope, OptionalMoveBasePersistentHandlesScope>::emplace_3::<Isolate>(
                &raw mut (*this).persistent_scope,
                &raw mut isolate,
            );
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if optional_2::<PersistentHandlesScope, OptionalMoveBasePersistentHandlesScope>::to_bool(
            &raw const (*this).persistent_scope,
        ) {
            &mut rt::scoped(PersistentHandlesScope::detach(optional_2::<
                PersistentHandlesScope,
                OptionalMoveBasePersistentHandlesScope,
            >::arrow_mut_2(
                &raw mut (*this).persistent_scope
            )))
            .0 as *mut UniquePtrPersistentHandles;
        }
        optional_2::<PersistentHandlesScope, OptionalMoveBasePersistentHandlesScope>::destroy(
            &raw mut (*this).persistent_scope,
        );
        JSHeapBrokerScopeForTesting::destroy(&raw mut (*this).broker_scope);
        JSHeapBroker::destroy(&raw mut (*this).broker);
    }

    #[inline]
    pub unsafe fn broker(this: *mut Self) -> *mut JSHeapBroker { &raw mut (*this).broker }

    #[inline]
    pub unsafe fn canonical_handle<T: Copy, T_2: Copy>(this: *mut Self, object: T) -> Handle<T_2>
    where
        JSHeapBroker: CanonicalPersistentHandle<T, T_2>,
    {
        <JSHeapBroker as CanonicalPersistentHandle<T, T_2>>::canonical_persistent_handle(Self::broker(this), object)
    }
}
