// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-proxy-inl.h, src/objects/js-proxy.h

use crate::src::base::bit_field::BitField_bool_0_1;
use crate::src::common::globals::kTaggedSize;
use crate::src::objects::heap_object::IsJSReceiver_Tagged_HeapObject;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::Tagged_JSPrototype;
use crate::src::objects::tagged_field::TaggedMember_JSPrototype;
use rt::offset_of;

impl JSProxy {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn target(this: *const Self) -> Tagged_JSPrototype { (*this).target_.internal_load_const_f543d() }

    #[inline]
    pub unsafe fn set_target(this: *mut Self, value: Tagged_JSPrototype, mode: WriteBarrierMode) {
        TaggedMember_JSPrototype::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).target_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn handler(this: *const Self) -> Tagged_JSPrototype { (*this).handler_.internal_load_const_f543d() }

    #[inline]
    pub unsafe fn set_handler(this: *mut Self, value: Tagged_JSPrototype, mode: WriteBarrierMode) {
        TaggedMember_JSPrototype::internal_store_HeapObject_ptr_T_WriteBarrierMode_ae217(
            &raw mut (*this).handler_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> i32 { (*this).flags_ }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: i32) { (*this).flags_ = value; }

    #[inline(always)]
    pub unsafe fn is_revocable(this: *const Self) -> bool {
        BitField_bool_0_1::base_decode_u32_37bc9::<{ BitField_bool_0_1::base_kMask_7f9bd }>(Self::flags(this) as u32)
    }

    #[inline(always)]
    pub unsafe fn IsRevoked(this: *const Self) -> bool { !IsJSReceiver_Tagged_HeapObject(Self::handler(this).base) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSProxy {
    pub base: JSReceiver,
    pub target_: TaggedMember_JSPrototype,
    pub handler_: TaggedMember_JSPrototype,
    pub flags_: i32,
}

pub type JSProxy_AccessKind = u32;
impl JSProxy {
    pub const kGet: JSProxy_AccessKind = 0;
    pub const kSet: JSProxy_AccessKind = 1;

    pub const kMaxIterationLimit: i32 = 100 * 1024;

    pub const kIsRevocableBit: i32 = 1;

    pub const kHeaderSize: i32 = size_of::<Self>() as i32;

    pub const kSize: i32 = Self::kHeaderSize;
}

// kTargetOffset aliases with the elements of JSObject. The fact that
// JSProxy::target is a Javascript value which cannot be confused with an
// elements backing store is exploited by loading from this offset from an
// unknown JSReceiver.
const _: () = assert!(offset_of!(JSObject, elements_) as i32 == offset_of!(JSProxy, target_) as i32);

/// JSProxyRevocableResult is just a JSObject with a specific initial map.
/// This initial map adds in-object properties for "proxy" and "revoke".
/// See https://tc39.es/ecma262/#sec-proxy.revocable
/// Shape-style: no own C++ storage; fields live in the parent JSObject's
/// in-object property slots at fixed offsets past JSObject::kHeaderSize.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSProxyRevocableResult {
    pub base: JSObject,
}

impl JSProxyRevocableResult {
    pub const kProxySlotIndex: i32 = 0;

    pub const kRevokeSlotIndex: i32 = 1;

    pub const kInObjectPropertyCount: i32 = 2;

    pub const kProxyOffset: i32 = JSObject::kHeaderSize + Self::kProxySlotIndex * kTaggedSize;

    pub const kRevokeOffset: i32 = JSObject::kHeaderSize + Self::kRevokeSlotIndex * kTaggedSize;

    pub const kSize: i32 = JSObject::kHeaderSize + Self::kInObjectPropertyCount * kTaggedSize;
}
