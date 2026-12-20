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
    DirectHandle, DirectHandle_JSPrototype, Handle_JSPrototype, indirect_handle_Isolate_ptr,
    internal_handle_T_Isolate_ptr_72_f71df,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::objects::casting::{
    internal_Cast_T_SourceLocation_520_31341, internal_Cast_T_SourceLocation_520_aa431,
    internal_Cast_T_SourceLocation_520_d4b93,
};
use crate::src::objects::contexts::NativeContext;
use crate::src::objects::heap_object::{HeapObject, IsJSProxy_Tagged_HeapObject};
use crate::src::objects::instance_type::IsJSGlobalProxyMap;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::js_proxy::JSProxy;
use crate::src::objects::map::Map;
use crate::src::objects::objects::IsAccessCheckNeeded_Tagged_HeapObject;
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::IsNull_Tagged_HeapObject;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_JSPrototype, internal_Tagged_c3d49};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::roots::roots::ReadOnlyRoots;

impl PrototypeIterator {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn ctor_DirectHandle_JSReceiver(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: DirectHandle<JSReceiver>,
        where_to_start: WhereToStart,
        where_to_end: PrototypeIterator_WhereToEnd,
    ) {
        (*this).isolate_ = isolate;
        (*this).object_ = Tagged_JSPrototype::internal_new_2bde7();
        (*this).handle_ =
            Handle_JSPrototype::new_T_172::<JSReceiver>(indirect_handle_Isolate_ptr::<JSReceiver>(receiver, isolate));
        (*this).where_to_end_ = where_to_end;
        (*this).is_at_end_ = false;
        (*this).seen_proxies_ = 0;
        rt::check!(!(*this).handle_.base.is_null(), V8_Fatal, c"!handle_.is_null()");
        if where_to_start == kStartAtPrototype {
            Self::Advance(this);
        }
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        receiver: internal_Tagged_c3d49<JSReceiver, Tagged_HeapObject>,
        where_to_start: WhereToStart,
        where_to_end: PrototypeIterator_WhereToEnd,
    ) {
        (*this).isolate_ = isolate;
        (*this).object_ = Tagged_JSPrototype::internal_new_T_674_418ab::<JSReceiver>(receiver);
        (*this).handle_ = Handle_JSPrototype::new();
        (*this).where_to_end_ = where_to_end;
        (*this).is_at_end_ = false;
        (*this).seen_proxies_ = 0;
        if where_to_start == kStartAtPrototype {
            Self::Advance(this);
        }
    }

    #[inline]
    pub unsafe fn new(
        isolate: *mut Isolate,
        receiver_map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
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
        if !this.is_at_end_ && this.where_to_end_ == Self::END_AT_NON_HIDDEN {
            let map = HeapObject::map(
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSReceiver, Null>, JSReceiver>(
                    this.object_,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HeapObject,
            );
            this.is_at_end_ = !IsJSGlobalProxyMap(map);
        }
        this
    }

    #[inline]
    pub unsafe fn new_DirectHandle_Map(
        isolate: *mut Isolate,
        receiver_map: DirectHandle<Map>,
        where_to_end: PrototypeIterator_WhereToEnd,
    ) -> Self {
        let mut this = Self {
            isolate_: isolate,
            object_: Tagged_JSPrototype::internal_new_2bde7(),
            handle_: rt::room!(Handle_JSPrototype),
            where_to_end_: 0,
            is_at_end_: false,
            seen_proxies_: 0,
        };
        this.handle_ = Handle_JSPrototype::internal_new_T_Isolate_ptr_7cd87(
            Map::prototype(
                Map::GetPrototypeChainRootMap(
                    receiver_map.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    this.isolate_,
                )
                .op_arrow(),
            ),
            this.isolate_,
        );
        this.where_to_end_ = where_to_end;
        this.is_at_end_ = IsNull_Tagged_HeapObject(this.handle_.internal_op_deref_const_693fd().base);
        this.seen_proxies_ = 0;
        if !this.is_at_end_ && this.where_to_end_ == Self::END_AT_NON_HIDDEN {
            let map = HeapObject::map(
                internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSReceiver, Null>, JSReceiver>(
                    this.handle_.internal_op_deref_const_693fd(),
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const HeapObject,
            );
            this.is_at_end_ = !IsJSGlobalProxyMap(map);
        }
        this
    }

    #[inline]
    pub unsafe fn HasAccess(this: *const Self) -> bool {
        // We can only perform access check in the handlified version of the
        // PrototypeIterator.
        if IsAccessCheckNeeded_Tagged_HeapObject((*this).handle_.internal_op_deref_const_693fd().base) {
            return Isolate::MayAccess(
                (*this).isolate_,
                DirectHandle::<NativeContext>::internal_new_T_674_f08ef(Isolate::native_context((*this).isolate_)),
                DirectHandle::<JSObject>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
                    internal_Union_e13b5<JSReceiver, Null>,
                    JSObject,
                >(
                    (*this).handle_, SourceLocation::CurrentIfDebug()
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
        } else if !(*this).handle_.base.is_null()
            && IsJSProxy_Tagged_HeapObject((*this).handle_.internal_op_deref_const_693fd().base)
        {
            (*this).is_at_end_ = true;
            (*this).handle_ = Handle_JSPrototype::new_T_172::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
            ));
            return;
        }
        Self::AdvanceIgnoringProxies(this);
    }

    #[inline]
    pub unsafe fn AdvanceIgnoringProxies(this: *mut Self) {
        let object: Tagged_JSPrototype = if (*this).handle_.base.is_null() {
            (*this).object_
        } else {
            (*this).handle_.internal_op_deref_const_693fd()
        };
        let map = HeapObject::map(object.base.op_arrow());
        let prototype = Map::prototype(map.op_arrow());
        (*this).is_at_end_ = IsNull_Tagged_HeapObject(prototype.base)
            || ((*this).where_to_end_ == Self::END_AT_NON_HIDDEN && !IsJSGlobalProxyMap(map));
        if (*this).handle_.base.is_null() {
            (*this).object_ = prototype;
        } else {
            (*this).handle_ = internal_handle_T_Isolate_ptr_72_f71df::<JSReceiver, Null>(prototype, (*this).isolate_);
        }
    }

    /// Returns false iff a call to JSProxy::GetPrototype throws.
    #[inline]
    pub unsafe fn AdvanceFollowingProxies(this: *mut Self) -> bool {
        if !Self::HasAccess(this) {
            // Abort the lookup if we do not have access to the current object.
            (*this).handle_ = Handle_JSPrototype::new_T_172::<Null>(FactoryBase::<Factory>::internal_null_value_df4cf(
                Isolate::factory((*this).isolate_) as *mut FactoryBase<Factory>,
            ));
            (*this).is_at_end_ = true;
            return true;
        }
        Self::AdvanceFollowingProxiesIgnoringAccessChecks(this)
    }

    #[inline]
    pub unsafe fn AdvanceFollowingProxiesIgnoringAccessChecks(this: *mut Self) -> bool {
        if (*this).handle_.base.is_null()
            || !IsJSProxy_Tagged_HeapObject((*this).handle_.internal_op_deref_const_693fd().base)
        {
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
        let proto = JSProxy::GetPrototype(DirectHandle::<JSProxy>::internal_new_T_674_f08ef(
            internal_Cast_T_SourceLocation_520_d4b93::<internal_Union_e13b5<JSReceiver, Null>, JSProxy>(
                (*this).handle_,
                SourceLocation::CurrentIfDebug(),
            ),
        ));
        // TODO(372390038): This can be again simplified when handle_ migrates to a
        // direct handle.
        let mut proto_direct_handle = DirectHandle_JSPrototype::new();
        let ok = proto.internal_ToHandle_T_const_282_87837(&raw mut proto_direct_handle);
        (*this).handle_ = indirect_handle_Isolate_ptr::<internal_Union_e13b5<JSReceiver, Null>>(
            proto_direct_handle,
            (*this).isolate_,
        );
        if !ok {
            return false;
        }
        (*this).is_at_end_ = (*this).where_to_end_ == Self::END_AT_NON_HIDDEN
            || IsNull_Tagged_HeapObject((*this).handle_.internal_op_deref_const_693fd().base);
        true
    }
}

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
    pub isolate_: *mut Isolate,
    pub object_: Tagged_JSPrototype,
    /// TODO(372390038): This handle cannot be migrated to a direct one, because
    /// the PrototypeIterator is used as a field in DebugPropertyIterator, which
    /// can be heap allocated.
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
    pub unsafe fn GetCurrent<T: Copy>(this: *const Self) -> internal_Tagged_c3d49<T, Tagged_HeapObject> {
        internal_Cast_T_SourceLocation_520_31341::<internal_Union_e13b5<JSReceiver, Null>, T>(
            (*this).object_,
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn GetCurrent_PrototypeIterator_ref<T: Copy>(iterator: *const Self) -> DirectHandle<T> {
        DirectHandle::<T>::internal_new_T_674_f08ef(internal_Cast_T_SourceLocation_520_d4b93::<
            internal_Union_e13b5<JSReceiver, Null>,
            T,
        >((*iterator).handle_, SourceLocation::CurrentIfDebug()))
    }

    #[inline]
    pub unsafe fn GetCurrent_JSPrototype(this: *const Self) -> Tagged_JSPrototype {
        internal_Cast_T_SourceLocation_520_aa431::<
            internal_Union_e13b5<JSReceiver, Null>,
            internal_Union_e13b5<JSReceiver, Null>,
        >((*this).object_, SourceLocation::CurrentIfDebug())
    }

    #[inline]
    pub unsafe fn IsAtEnd(this: *const Self) -> bool { (*this).is_at_end_ }
}
