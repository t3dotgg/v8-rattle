// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From test/unittests/compiler/js-heap-broker-base.h

use crate::lib::memory::{default_delete, eq_unique_ptr, make_unique, unique_ptr};
use crate::lib::optional::OptionalPersistentHandlesScope;
use crate::src::base::logging::v8_fatal;
use crate::src::compiler::js_heap_broker::{
    CurrentHeapBrokerScope, FindOrCreateCanonicalPersistentHandle, JSHeapBroker, JSHeapBrokerScopeForTesting,
};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::Handle_2;
use crate::src::handles::persistent_handles::PersistentHandlesScope;
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::utils::identity_map::CanonicalHandlesMap;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CanonicalHandles {
    pub isolate: Ptr<Isolate>,
    pub canonical_handles: unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>>,
}

impl CanonicalHandles {
    #[inline]
    pub unsafe fn destroy(&self) { self.canonical_handles.destroy::<(), (), (), ()>(); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, zone: Ptr<Zone>) -> Self {
        Self {
            isolate,
            canonical_handles: make_unique(CanonicalHandlesMap::new(
                isolate.heap_mut(),
                ZoneAllocationPolicy::with_zone(zone),
            )),
        }
    }

    #[inline]
    pub unsafe fn create<T: Copy>(&self, object: Tagged<T>) -> Handle_2<T> {
        rt::check!(!eq_unique_ptr(self.canonical_handles, Ptr::null()), v8_fatal, c"(canonical_handles_) != nullptr");
        let find_result =
            self.canonical_handles.find_or_insert_tagged(TaggedObject::from_tagged_impl(object.base.base));
        if !find_result.already_exists {
            *find_result.entry.m() = Handle_2::with_object(object, self.isolate).base.location();
        }
        Handle_2::with_location(*find_result.entry)
    }

    #[inline]
    pub unsafe fn create_handle<T: Copy>(&self, handle: Handle_2<T>) -> Handle_2<T> { self.create(handle.deref()) }

    #[inline]
    // DCHECK_NOT_NULL(canonical_handles);
    pub unsafe fn detach(&self) -> unique_ptr<CanonicalHandlesMap, default_delete<CanonicalHandlesMap>> {
        unique_ptr::new_move(self.canonical_handles.p())
    }
}

impl rt::Destroy for CanonicalHandles {
    #[inline(always)]
    unsafe fn destroy(this: *mut CanonicalHandles) { CanonicalHandles::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSHeapBrokerTestBase {
    pub broker: JSHeapBroker,
    pub broker_scope: JSHeapBrokerScopeForTesting,
    pub current_broker: CurrentHeapBrokerScope,
    pub persistent_scope: OptionalPersistentHandlesScope,
}

impl JSHeapBrokerTestBase {
    #[inline]
    pub unsafe fn construct(&self, mut isolate: Ptr<Isolate>, zone: Ptr<Zone>) {
        self.broker.construct(isolate, zone);
        self.m().broker_scope = JSHeapBrokerScopeForTesting::new(
            self.broker.p(),
            make_unique(CanonicalHandlesMap::new(isolate.heap_mut(), ZoneAllocationPolicy::with_zone(zone))),
        );
        _ = CurrentHeapBrokerScope::new(self.broker.p());
        self.m().persistent_scope = OptionalPersistentHandlesScope::new();
        if !PersistentHandlesScope::is_active(isolate) {
            self.persistent_scope.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
        }
    }

    #[inline]
    pub unsafe fn construct_with_handles(
        &self,
        mut isolate: Ptr<Isolate>,
        zone: Ptr<Zone>,
        handles: Ptr<CanonicalHandles>,
    ) {
        self.broker.construct(isolate, zone);
        self.m().broker_scope = JSHeapBrokerScopeForTesting::new(self.broker.p(), handles.detach());
        _ = CurrentHeapBrokerScope::new(self.broker.p());
        self.m().persistent_scope = OptionalPersistentHandlesScope::new();
        if !PersistentHandlesScope::is_active(isolate) {
            self.persistent_scope.emplace_with_arg_2::<Ptr<Ptr<Isolate>>, Ptr<Isolate>>(isolate.p());
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.persistent_scope.to_bool() {
            Ptr::to(&mut rt::scoped(self.persistent_scope.arrow_mut_2().detach()).0);
        }
        self.persistent_scope.destroy();
        self.broker_scope.destroy();
        self.broker.destroy();
    }

    #[inline]
    pub unsafe fn broker(&self) -> Ptr<JSHeapBroker> { self.broker.p() }

    #[inline]
    pub unsafe fn canonical_handle<T_2: Copy, T: Copy, U: Copy>(&self, object: T) -> U
    where
        JSHeapBroker: FindOrCreateCanonicalPersistentHandle<T, U, T_2>,
    {
        self.broker().canonical_persistent_handle::<T_2, T, U>(object)
    }
}
