// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/prototype-inl.h, src/objects/prototype.h

use crate::src::base::logging::check;
use crate::src::common::globals::WhereToStart;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle, DirectHandleNullJSPrototype, Handle, HandleNullJSPrototype, handle, indirect_handle_with_isolate,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::cast;
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::{HeapObject, is_js_proxy_heap_object};
use crate::src::objects::instance_type::is_js_global_proxy_map;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::map::Map;
use crate::src::objects::objects::is_access_check_needed_heap_object;
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::is_null;
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedJSPrototype, TaggedNullReadOnly};
use crate::src::objects::tagged_impl::New;
use crate::src::objects::union::Union;
use crate::src::roots::roots::ReadOnlyRoots;

// *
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
    pub isolate: *mut Isolate,
    pub object: TaggedJSPrototype,
    /// TODO(372390038): This handle cannot be migrated to a direct one, because
    /// the PrototypeIterator is used as a field in DebugPropertyIterator, which
    /// can be heap allocated.
    pub handle: HandleNullJSPrototype,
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
    pub unsafe fn get_current<T: Copy, T_2: Copy>(this: *const Self) -> T
    where
        T: New<usize>,
    {
        cast::<TaggedJSPrototype, T, T_2, Union<JSReceiver, Null>>((*this).object)
    }

    #[inline]
    pub unsafe fn get_current_with_iterator<T: Copy>(iterator: *const Self) -> DirectHandle<T> {
        DirectHandle::<T>::from_handle(cast::<HandleNullJSPrototype, Handle<T>, T, Union<JSReceiver, Null>>(
            (*iterator).handle,
        ))
    }

    #[inline]
    pub unsafe fn is_at_end(this: *const Self) -> bool { (*this).is_at_end }

    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: DirectHandle<JSReceiver>,
        where_to_start: WhereToStart,
        where_to_end: WhereToEnd,
    ) {
        (*this).isolate = isolate;
        (*this).object = TaggedJSPrototype::new();
        (*this).handle = HandleNullJSPrototype::from_handle::<JSReceiver>(indirect_handle_with_isolate::<JSReceiver>(
            receiver, isolate,
        ));
        (*this).where_to_end = where_to_end;
        (*this).is_at_end = false;
        (*this).seen_proxies = 0;
        check!(!(*this).handle.base.is_null(), c"!handle_.is_null()");
        if matches!(where_to_start, WhereToStart::StartAtPrototype) {
            Self::advance(this);
        }
    }

    #[inline]
    pub unsafe fn construct_tagged(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: Tagged<JSReceiver>,
        where_to_start: WhereToStart,
        where_to_end: WhereToEnd,
    ) {
        (*this).isolate = isolate;
        (*this).object = TaggedJSPrototype::from_tagged::<JSReceiver>(receiver);
        (*this).handle = HandleNullJSPrototype::new();
        (*this).where_to_end = where_to_end;
        (*this).is_at_end = false;
        (*this).seen_proxies = 0;
        if matches!(where_to_start, WhereToStart::StartAtPrototype) {
            Self::advance(this);
        }
    }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate, receiver_map: Tagged<Map>, where_to_end: WhereToEnd) -> Self {
        let mut this = Self {
            isolate,
            object: rt::room!(TaggedJSPrototype),
            handle: rt::room!(HandleNullJSPrototype),
            where_to_end: WhereToEnd::END_AT_NULL,
            is_at_end: false,
            seen_proxies: 0,
        };
        this.object = Map::prototype(Map::get_prototype_chain_root_map(receiver_map.arrow(), this.isolate).arrow());
        this.handle = HandleNullJSPrototype::new();
        this.where_to_end = where_to_end;
        this.is_at_end = is_null(this.object.base);
        this.seen_proxies = 0;
        if !this.is_at_end && matches!(this.where_to_end, WhereToEnd::END_AT_NON_HIDDEN) {
            let map = HeapObject::map(
                cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(this.object).arrow()
                    as *const HeapObject,
            );
            this.is_at_end = !is_js_global_proxy_map(map);
        }
        this
    }

    #[inline]
    pub unsafe fn new_direct_handle(
        isolate: *mut Isolate,
        receiver_map: DirectHandle<Map>,
        where_to_end: WhereToEnd,
    ) -> Self {
        let mut this = Self {
            isolate,
            object: TaggedJSPrototype::new(),
            handle: rt::room!(HandleNullJSPrototype),
            where_to_end: WhereToEnd::END_AT_NULL,
            is_at_end: false,
            seen_proxies: 0,
        };
        this.handle = HandleNullJSPrototype::with_object_tagged(
            Map::prototype(
                Map::get_prototype_chain_root_map(receiver_map.arrow().arrow().arrow(), this.isolate).arrow(),
            ),
            this.isolate,
        );
        this.where_to_end = where_to_end;
        this.is_at_end = is_null(this.handle.deref_2().base);
        this.seen_proxies = 0;
        if !this.is_at_end && matches!(this.where_to_end, WhereToEnd::END_AT_NON_HIDDEN) {
            let map = HeapObject::map(
                cast::<TaggedJSPrototype, Tagged<JSReceiver>, JSReceiver, Union<JSReceiver, Null>>(
                    this.handle.deref_2(),
                )
                .arrow() as *const HeapObject,
            );
            this.is_at_end = !is_js_global_proxy_map(map);
        }
        this
    }

    #[inline]
    pub unsafe fn has_access(this: *const Self) -> bool {
        // We can only perform access check in the handlified version of the
        // PrototypeIterator.
        if is_access_check_needed_heap_object((*this).handle.deref_2().base) {
            return Isolate::may_access(
                (*this).isolate,
                DirectHandle::<NativeContext>::from_handle(Isolate::native_context((*this).isolate)),
                DirectHandle::<JSObject>::from_handle(cast::<
                    HandleNullJSPrototype,
                    Handle<JSObject>,
                    JSObject,
                    Union<JSReceiver, Null>,
                >((*this).handle)),
            );
        }
        true
    }

    #[inline]
    pub unsafe fn advance(this: *mut Self) {
        if (*this).handle.base.is_null() && is_js_proxy_heap_object((*this).object.base) {
            (*this).is_at_end = true;
            TaggedJSPrototype::assign::<TaggedNullReadOnly, ReadOnly<Null>>(
                &raw mut (*this).object,
                ReadOnlyRoots::from_isolate((*this).isolate).null_value(),
            );
            return;
        } else if !(*this).handle.base.is_null() && is_js_proxy_heap_object((*this).handle.deref_2().base) {
            (*this).is_at_end = true;
            (*this).handle = HandleNullJSPrototype::from_handle::<Null>(FactoryBase::<Factory>::null_value(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            ));
            return;
        }
        Self::advance_ignoring_proxies(this);
    }

    #[inline]
    pub unsafe fn advance_ignoring_proxies(this: *mut Self) {
        let object: TaggedJSPrototype =
            if (*this).handle.base.is_null() { (*this).object } else { (*this).handle.deref_2() };
        let map = HeapObject::map(object.base.arrow());
        let prototype = Map::prototype(map.arrow());
        (*this).is_at_end = is_null(prototype.base)
            || (matches!((*this).where_to_end, WhereToEnd::END_AT_NON_HIDDEN) && !is_js_global_proxy_map(map));
        if (*this).handle.base.is_null() {
            (*this).object = prototype;
        } else {
            (*this).handle = handle::<TaggedJSPrototype, Union<JSReceiver, Null>>(prototype, (*this).isolate);
        }
    }

    /// Returns false iff a call to JSProxy::get_prototype throws.
    #[inline]
    pub unsafe fn advance_following_proxies(this: *mut Self) -> bool {
        if !Self::has_access(this) {
            // Abort the lookup if we do not have access to the current object.
            (*this).handle = HandleNullJSPrototype::from_handle::<Null>(FactoryBase::<Factory>::null_value(
                Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
            ));
            (*this).is_at_end = true;
            return true;
        }
        Self::advance_following_proxies_ignoring_access_checks(this)
    }

    #[inline]
    pub unsafe fn advance_following_proxies_ignoring_access_checks(this: *mut Self) -> bool {
        if (*this).handle.base.is_null() || !is_js_proxy_heap_object((*this).handle.deref_2().base) {
            Self::advance_ignoring_proxies(this);
            return true;
        }
        // Due to possible __proto__ recursion limit the number of Proxies
        // we visit to an arbitrarily chosen large number.
        (*this).seen_proxies = (*this).seen_proxies.wrapping_add(1);
        if (*this).seen_proxies > JSProxy::MAX_ITERATION_LIMIT {
            Isolate::stack_overflow((*this).isolate);
            return false;
        }
        let proto = JSProxy::get_prototype(DirectHandle::<JSProxy>::from_handle(cast::<
            HandleNullJSPrototype,
            Handle<JSProxy>,
            JSProxy,
            Union<JSReceiver, Null>,
        >((*this).handle)));
        // TODO(372390038): This can be again simplified when handle migrates to a
        // direct handle.
        let mut proto_direct_handle = DirectHandleNullJSPrototype::new();
        let ok = proto.to_handle(&raw mut proto_direct_handle);
        (*this).handle = indirect_handle_with_isolate::<Union<JSReceiver, Null>>(proto_direct_handle, (*this).isolate);
        if !ok {
            return false;
        }
        (*this).is_at_end =
            matches!((*this).where_to_end, WhereToEnd::END_AT_NON_HIDDEN) || is_null((*this).handle.deref_2().base);
        true
    }
}
