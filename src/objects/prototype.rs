// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/prototype-inl.h, src/objects/prototype.h

use crate::src::base::logging::check;
use crate::src::builtins::builtins_utils;
use crate::src::common::globals::WhereToStart;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, handle, indirect_handle_with_isolate};
use crate::src::objects::casting::{New, cast};
use crate::src::objects::heap_object::is_js_proxy_heap_object;
use crate::src::objects::instance_type::is_js_global_proxy_map;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::map::Map;
use crate::src::objects::objects::is_access_check_needed_heap_object;
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::is_null;
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedUnion};
use crate::src::objects::union::JSPrototype;
use crate::src::roots::roots::ReadOnlyRoots;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_js_receiver_heap_object};

// A class to uniformly access the prototype of any Object and walk its
// prototype chain.
//
// The PrototypeIterator can either start at the prototype (default), or
// include the receiver itself. If a PrototypeIterator is constructed for a
// Map, it will always start at the prototype.
//
// The PrototypeIterator can either run to the null_value(), the first
// non-hidden prototype, or a given object.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeIterator {
    pub isolate: Ptr<Isolate>,
    pub object: TaggedUnion<JSPrototype>,
    /// TODO(372390038): This handle cannot be migrated to a direct one, because
    /// the PrototypeIterator is used as a field in DebugPropertyIterator, which
    /// can be heap allocated.
    pub handle: Handle<JSPrototype>,
    pub where_to_end: WhereToEnd,
    pub is_at_end: bool,
    pub seen_proxies: i32,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WhereToEnd {
    END_AT_NULL,
    END_AT_NON_HIDDEN,
}

impl PrototypeIterator {
    #[inline]
    // DCHECK(handle.is_null());
    pub unsafe fn get_current<T_2: Copy, T: Copy>(&self) -> T
    where
        T: New<usize>,
    {
        cast::<T_2, JSPrototype, _, _>(self.object)
    }

    #[inline]
    // DCHECK(!iterator.handle.is_null());
    // DCHECK_EQ(iterator.object, Tagged<HeapObject>());
    pub unsafe fn get_current_with_iterator<T: Copy, U: Copy>(iterator: Ptr<Self>) -> DirectHandle<T, U>
    where
        U: builtins_utils::New,
    {
        DirectHandle::from_handle(cast::<T, JSPrototype, _, U>(iterator.handle))
    }

    #[inline]
    pub unsafe fn is_at_end(&self) -> bool { self.is_at_end }

    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        receiver: DirectHandle<JSReceiver>,
        where_to_start: WhereToStart,
        where_to_end: WhereToEnd,
    ) {
        self.m().isolate = isolate;
        self.m().object = <TaggedUnion<JSPrototype>>::new();
        self.m().handle = Handle::<JSPrototype>::from_handle(indirect_handle_with_isolate(receiver, isolate));
        self.m().where_to_end = where_to_end;
        self.m().is_at_end = false;
        self.m().seen_proxies = 0;
        check!(!self.handle.is_null(), c"!handle_.is_null()");
        if matches!(where_to_start, WhereToStart::StartAtPrototype) {
            self.advance();
        }
    }

    #[inline]
    pub unsafe fn construct_tagged(
        &self,
        isolate: Ptr<Isolate>,
        receiver: Tagged<JSReceiver>,
        where_to_start: WhereToStart,
        where_to_end: WhereToEnd,
    ) {
        self.m().isolate = isolate;
        self.m().object = <TaggedUnion<JSPrototype>>::from_tagged(receiver);
        self.m().handle = Handle::<JSPrototype>::new();
        self.m().where_to_end = where_to_end;
        self.m().is_at_end = false;
        self.m().seen_proxies = 0;
        if matches!(where_to_start, WhereToStart::StartAtPrototype) {
            self.advance();
        }
    }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>, receiver_map: Tagged<Map>, where_to_end: WhereToEnd) -> Self {
        let mut this = Self {
            isolate,
            object: rt::room!(TaggedUnion<JSPrototype>),
            handle: rt::room!(Handle<JSPrototype>),
            where_to_end: WhereToEnd::END_AT_NULL,
            is_at_end: false,
            seen_proxies: 0,
        };
        this.object = receiver_map.get_prototype_chain_root_map(this.isolate).prototype();
        this.handle = Handle::<JSPrototype>::new();
        this.where_to_end = where_to_end;
        this.is_at_end = is_null(this.object.base);
        this.seen_proxies = 0;
        if !this.is_at_end && matches!(this.where_to_end, WhereToEnd::END_AT_NON_HIDDEN) {
            rt::dcheck!(is_js_receiver_heap_object(this.object.base));
            let map = cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(this.object).map();
            this.is_at_end = !is_js_global_proxy_map(map);
        }
        this
    }

    #[inline]
    pub unsafe fn new_direct_handle(
        isolate: Ptr<Isolate>,
        receiver_map: DirectHandle<Map>,
        where_to_end: WhereToEnd,
    ) -> Self {
        let mut this = Self {
            isolate,
            object: TaggedUnion::new(),
            handle: rt::room!(Handle<JSPrototype>),
            where_to_end: WhereToEnd::END_AT_NULL,
            is_at_end: false,
            seen_proxies: 0,
        };
        this.handle = Handle::with_object_tagged(
            receiver_map.get_prototype_chain_root_map(this.isolate).prototype(),
            this.isolate,
        );
        this.where_to_end = where_to_end;
        this.is_at_end = is_null(this.handle.deref_2().base);
        this.seen_proxies = 0;
        if !this.is_at_end && matches!(this.where_to_end, WhereToEnd::END_AT_NON_HIDDEN) {
            // DCHECK(is_js_receiver(*handle));
            let map = cast::<JSReceiver, JSPrototype, _, Tagged<JSReceiver>>(this.handle.deref_2()).map();
            this.is_at_end = !is_js_global_proxy_map(map);
        }
        this
    }

    #[inline]
    pub unsafe fn has_access(&self) -> bool {
        // We can only perform access check in the handlified version of the
        // PrototypeIterator.
        rt::dcheck!(!self.handle.base.is_null());
        if is_access_check_needed_heap_object(self.handle.deref_2().base) {
            return self.isolate.may_access(
                DirectHandle::from_handle(self.isolate.native_context()),
                DirectHandle::from_handle(cast::<JSObject, JSPrototype, _, Handle_2<JSObject>>(self.handle)),
            );
        }
        true
    }

    #[inline]
    pub unsafe fn advance(&self) {
        if self.handle.is_null() && is_js_proxy_heap_object(self.object.base) {
            self.m().is_at_end = true;
            self.object.assign::<ReadOnly<Null>, _>(ReadOnlyRoots::from_isolate(self.isolate).null_value());
            return;
        } else if !self.handle.is_null() && is_js_proxy_heap_object(self.handle.deref_2().base) {
            self.m().is_at_end = true;
            self.m().handle = Handle::<JSPrototype>::from_handle(self.isolate.factory().null_value());
            return;
        }
        self.advance_ignoring_proxies();
    }

    #[inline]
    pub unsafe fn advance_ignoring_proxies(&self) {
        let object: TaggedUnion<JSPrototype> = if self.handle.is_null() { self.object } else { self.handle.deref_2() };
        let map = object.base.map();
        let prototype = map.prototype();
        self.m().is_at_end = is_null(prototype.base)
            || (matches!(self.where_to_end, WhereToEnd::END_AT_NON_HIDDEN) && !is_js_global_proxy_map(map));
        if self.handle.is_null() {
            self.m().object = prototype;
        } else {
            self.m().handle = handle::<_, Handle<JSPrototype>>(prototype, self.isolate);
        }
    }

    /// Returns false iff a call to JSProxy::get_prototype throws.
    #[inline]
    pub unsafe fn advance_following_proxies(&self) -> bool {
        rt::dcheck!(!(self.handle.base.is_null() && is_js_proxy_heap_object(self.object.base)));
        if !self.has_access() {
            // Abort the lookup if we do not have access to the current object.
            self.m().handle = Handle::<JSPrototype>::from_handle(self.isolate.factory().null_value());
            self.m().is_at_end = true;
            return true;
        }
        self.advance_following_proxies_ignoring_access_checks()
    }

    #[inline]
    pub unsafe fn advance_following_proxies_ignoring_access_checks(&self) -> bool {
        if self.handle.is_null() || !is_js_proxy_heap_object(self.handle.deref_2().base) {
            self.advance_ignoring_proxies();
            return true;
        }
        // Due to possible __proto__ recursion limit the number of Proxies
        // we visit to an arbitrarily chosen large number.
        self.m().seen_proxies = self.seen_proxies.wrapping_add(1);
        if self.seen_proxies > JSProxy::MAX_ITERATION_LIMIT {
            self.isolate.stack_overflow();
            return false;
        }
        let proto = JSProxy::get_prototype(DirectHandle::from_handle(
            cast::<JSProxy, JSPrototype, _, Handle_2<JSProxy>>(self.handle),
        ));
        // TODO(372390038): This can be again simplified when handle migrates to a
        // direct handle.
        let mut proto_direct_handle = DirectHandle::<JSPrototype, Handle<JSPrototype>>::new();
        let ok = proto.to_handle_direct_handle_ptr(proto_direct_handle.p());
        self.m().handle = indirect_handle_with_isolate(proto_direct_handle, self.isolate);
        if !ok {
            return false;
        }
        self.m().is_at_end =
            matches!(self.where_to_end, WhereToEnd::END_AT_NON_HIDDEN) || is_null(self.handle.deref_2().base);
        true
    }
}
