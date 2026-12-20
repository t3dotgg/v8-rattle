// Copyright 2014 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/prototype-inl.h, src/objects/prototype.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{WhereToStart, kStartAtPrototype};
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{
    DirectHandle_JSObject, DirectHandle_JSPrototype, DirectHandle_JSProxy, DirectHandle_JSReceiver, DirectHandle_Map,
    DirectHandle_NativeContext, Handle_JSPrototype, handle_JSPrototype, indirect_handle_JSPrototype,
    indirect_handle_JSReceiver_Isolate_ptr,
};
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::objects::casting::{
    Cast_JSObject_JSPrototype_Handle, Cast_JSObject_JSPrototype_Tagged, Cast_JSPrototype_JSPrototype_Handle,
    Cast_JSPrototype_JSPrototype_Tagged, Cast_JSProxy_JSPrototype_Handle, Cast_JSReceiver_JSPrototype_Handle,
    Cast_JSReceiver_JSPrototype_Tagged,
};
use crate::src::objects::heap_object::{HeapObject, IsJSProxy_Tagged_HeapObject};
use crate::src::objects::instance_type::IsJSGlobalProxyMap;
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::map::Map;
use crate::src::objects::objects::IsAccessCheckNeeded_Tagged_HeapObject;
use crate::src::objects::oddball_predicates::IsNull_Tagged_HeapObject;
use crate::src::objects::tagged::{Tagged_JSObject, Tagged_JSPrototype, Tagged_JSReceiver, Tagged_Map};
use crate::src::roots::roots::ReadOnlyRoots;

impl PrototypeIterator {
    #[inline]
    pub unsafe fn ctor_DirectHandle_JSReceiver(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: DirectHandle_JSReceiver,
        where_to_start: WhereToStart,
        where_to_end: PrototypeIterator_WhereToEnd,
    ) {
        (*this).isolate_ = isolate;
        (*this).object_ = Tagged_JSPrototype::new();
        (*this).handle_ = Handle_JSPrototype::new_JSReceiver(indirect_handle_JSReceiver_Isolate_ptr(receiver, isolate));
        (*this).where_to_end_ = where_to_end;
        (*this).is_at_end_ = false;
        (*this).seen_proxies_ = 0;
        rt::check!(!(*this).handle_.base.is_null(), V8_Fatal, c"!handle_.is_null()");
        if where_to_start as i32 == kStartAtPrototype as i32 {
            Self::Advance(this);
        }
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: Tagged_JSReceiver,
        where_to_start: WhereToStart,
        where_to_end: PrototypeIterator_WhereToEnd,
    ) {
        (*this).isolate_ = isolate;
        (*this).object_ = Tagged_JSPrototype::new_JSReceiver(receiver);
        (*this).handle_ = Handle_JSPrototype::new();
        (*this).where_to_end_ = where_to_end;
        (*this).is_at_end_ = false;
        (*this).seen_proxies_ = 0;
        if where_to_start as i32 == kStartAtPrototype as i32 {
            Self::Advance(this);
        }
    }

    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        receiver_map: Tagged_Map,
        where_to_end: PrototypeIterator_WhereToEnd,
    ) -> Self {
        let mut this = Self {
            isolate_: isolate,
            object_: rt::room!(Tagged_JSPrototype),
            handle_: rt::room!(Handle_JSPrototype),
            where_to_end_: 0,
            is_at_end_: false,
            seen_proxies_: 0,
        };
        this.object_ = Map::prototype(Map::GetPrototypeChainRootMap(receiver_map.op_arrow(), this.isolate_).op_arrow());
        this.handle_ = Handle_JSPrototype::new();
        this.where_to_end_ = where_to_end;
        this.is_at_end_ = IsNull_Tagged_HeapObject(this.object_.base);
        this.seen_proxies_ = 0;
        if !this.is_at_end_ && this.where_to_end_ as i32 == Self::END_AT_NON_HIDDEN as i32 {
            let map = HeapObject::map(
                Cast_JSReceiver_JSPrototype_Tagged(this.object_, SourceLocation::CurrentIfDebug()).op_arrow()
                    as *const HeapObject,
            );
            this.is_at_end_ = !IsJSGlobalProxyMap(map);
        }
        this
    }

    #[inline]
    pub unsafe fn new_DirectHandle_Map(
        isolate: *mut Isolate,
        receiver_map: DirectHandle_Map,
        where_to_end: PrototypeIterator_WhereToEnd,
    ) -> Self {
        let mut this = Self {
            isolate_: isolate,
            object_: Tagged_JSPrototype::new(),
            handle_: rt::room!(Handle_JSPrototype),
            where_to_end_: 0,
            is_at_end_: false,
            seen_proxies_: 0,
        };
        this.handle_ = Handle_JSPrototype::new_Tagged_JSPrototype(
            Map::prototype(
                Map::GetPrototypeChainRootMap(receiver_map.op_arrow().op_arrow().op_arrow(), this.isolate_).op_arrow(),
            ),
            this.isolate_,
        );
        this.where_to_end_ = where_to_end;
        this.is_at_end_ = IsNull_Tagged_HeapObject(this.handle_.op_deref().base);
        this.seen_proxies_ = 0;
        if !this.is_at_end_ && this.where_to_end_ as i32 == Self::END_AT_NON_HIDDEN as i32 {
            let map = HeapObject::map(
                Cast_JSReceiver_JSPrototype_Tagged(this.handle_.op_deref(), SourceLocation::CurrentIfDebug()).op_arrow()
                    as *const HeapObject,
            );
            this.is_at_end_ = !IsJSGlobalProxyMap(map);
        }
        this
    }

    #[inline]
    pub unsafe fn HasAccess(this: *const Self) -> bool {
        if IsAccessCheckNeeded_Tagged_HeapObject((*this).handle_.op_deref().base) {
            return Isolate::MayAccess(
                (*this).isolate_,
                DirectHandle_NativeContext::new_NativeContext(Isolate::native_context((*this).isolate_)),
                DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSPrototype_Handle(
                    (*this).handle_,
                    SourceLocation::CurrentIfDebug(),
                )),
            );
        }
        true
    }

    #[inline]
    pub unsafe fn Advance(this: *mut Self) {
        if (*this).handle_.base.is_null() && IsJSProxy_Tagged_HeapObject((*this).object_.base) {
            (*this).is_at_end_ = true;
            Tagged_JSPrototype::op_assign_ReadOnly_Null(
                &raw mut (*this).object_,
                ReadOnlyRoots::new_Isolate_ptr((*this).isolate_).null_value(),
            );
            return;
        } else if !(*this).handle_.base.is_null() && IsJSProxy_Tagged_HeapObject((*this).handle_.op_deref().base) {
            (*this).is_at_end_ = true;
            (*this).handle_ = Handle_JSPrototype::new_Null(FactoryBase_Factory::null_value(Isolate::factory(
                (*this).isolate_,
            )
                as *mut FactoryBase_Factory));
            return;
        }
        Self::AdvanceIgnoringProxies(this);
    }

    #[inline]
    pub unsafe fn AdvanceIgnoringProxies(this: *mut Self) {
        let object: Tagged_JSPrototype =
            if (*this).handle_.base.is_null() { (*this).object_ } else { (*this).handle_.op_deref() };
        let map = HeapObject::map(object.base.op_arrow());
        let prototype = Map::prototype(map.op_arrow());
        (*this).is_at_end_ = IsNull_Tagged_HeapObject(prototype.base)
            || ((*this).where_to_end_ as i32 == Self::END_AT_NON_HIDDEN as i32 && !IsJSGlobalProxyMap(map));
        if (*this).handle_.base.is_null() {
            (*this).object_ = prototype;
        } else {
            (*this).handle_ = handle_JSPrototype(prototype, (*this).isolate_);
        }
    }

    #[inline]
    pub unsafe fn AdvanceFollowingProxies(this: *mut Self) -> bool {
        if !Self::HasAccess(this) {
            // Abort the lookup if we do not have access to the current object.
            (*this).handle_ = Handle_JSPrototype::new_Null(FactoryBase_Factory::null_value(Isolate::factory(
                (*this).isolate_,
            )
                as *mut FactoryBase_Factory));
            (*this).is_at_end_ = true;
            return true;
        }
        Self::AdvanceFollowingProxiesIgnoringAccessChecks(this)
    }

    #[inline]
    pub unsafe fn AdvanceFollowingProxiesIgnoringAccessChecks(this: *mut Self) -> bool {
        if (*this).handle_.base.is_null() || !IsJSProxy_Tagged_HeapObject((*this).handle_.op_deref().base) {
            Self::AdvanceIgnoringProxies(this);
            return true;
        }
        // Due to possible __proto__ recursion limit the number of Proxies
        // we visit to an arbitrarily chosen large number.
        (*this).seen_proxies_ = (*this).seen_proxies_.wrapping_add(1);
        if (*this).seen_proxies_ > JSProxy::kMaxIterationLimit {
            Isolate::StackOverflow((*this).isolate_);
            return false;
        }
        let proto = JSProxy::GetPrototype(DirectHandle_JSProxy::new_JSProxy(Cast_JSProxy_JSPrototype_Handle(
            (*this).handle_,
            SourceLocation::CurrentIfDebug(),
        )));
        // TODO(372390038): This can be again simplified when handle_ migrates to a
        // direct handle.
        let mut proto_direct_handle = DirectHandle_JSPrototype::new();
        let ok: bool = proto.ToHandle_JSPrototype(&raw mut proto_direct_handle);
        (*this).handle_ = indirect_handle_JSPrototype(proto_direct_handle, (*this).isolate_);
        if !ok {
            return false;
        }
        (*this).is_at_end_ = (*this).where_to_end_ as i32 == Self::END_AT_NON_HIDDEN as i32
            || IsNull_Tagged_HeapObject((*this).handle_.op_deref().base);
        true
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrototypeIterator {
    pub isolate_: *mut Isolate,
    pub object_: Tagged_JSPrototype,
    // TODO(372390038): This handle cannot be migrated to a direct one, because
    // the PrototypeIterator is used as a field in DebugPropertyIterator, which
    // can be heap allocated.
    pub handle_: Handle_JSPrototype,
    pub where_to_end_: PrototypeIterator_WhereToEnd,
    pub is_at_end_: bool,
    pub seen_proxies_: i32,
}

pub type PrototypeIterator_WhereToEnd = u32;
impl PrototypeIterator {
    pub const END_AT_NULL: PrototypeIterator_WhereToEnd = 0;
    pub const END_AT_NON_HIDDEN: PrototypeIterator_WhereToEnd = 1;

    #[inline]
    pub unsafe fn GetCurrent_JSObject(this: *const Self) -> Tagged_JSObject {
        Cast_JSObject_JSPrototype_Tagged((*this).object_, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn GetCurrent_JSReceiver(this: *const Self) -> Tagged_JSReceiver {
        Cast_JSReceiver_JSPrototype_Tagged((*this).object_, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn GetCurrent_JSPrototype(this: *const Self) -> Tagged_JSPrototype {
        Cast_JSPrototype_JSPrototype_Tagged((*this).object_, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn GetCurrent_JSObject_PrototypeIterator_ref(iterator: *const Self) -> DirectHandle_JSObject {
        DirectHandle_JSObject::new_JSObject(Cast_JSObject_JSPrototype_Handle(
            (*iterator).handle_,
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetCurrent_JSReceiver_PrototypeIterator_ref(iterator: *const Self) -> DirectHandle_JSReceiver {
        DirectHandle_JSReceiver::new_JSReceiver(Cast_JSReceiver_JSPrototype_Handle(
            (*iterator).handle_,
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn GetCurrent_JSPrototype_PrototypeIterator_ref(iterator: *const Self) -> DirectHandle_JSPrototype {
        DirectHandle_JSPrototype::new_JSPrototype(Cast_JSPrototype_JSPrototype_Handle(
            (*iterator).handle_,
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn IsAtEnd(this: *const Self) -> bool { (*this).is_at_end_ }
}
