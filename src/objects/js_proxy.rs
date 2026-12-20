// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/js-proxy-inl.h, src/objects/js-proxy.h

use crate::src::base::bit_field::BitField;
use crate::src::common::globals::TAGGED_SIZE;
use crate::src::objects::heap_object::is_js_receiver_heap_object;
use crate::src::objects::js_objects::{JSObject, JSReceiver};
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::TaggedUnion;
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::JSPrototype;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSProxy {
    pub base: JSReceiver,
    pub target: TaggedMember<JSPrototype>,
    pub handler: TaggedMember<JSPrototype>,
    pub flags: i32,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AccessKind {
    Get,
    Set,
}

impl AccessKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::Set as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl JSProxy {
    pub const MAX_ITERATION_LIMIT: i32 = 100 * 1024;

    pub const IS_REVOCABLE_BIT: i32 = 1;

    pub const HEADER_SIZE: i32 = size_of::<Self>() as i32;

    pub const SIZE: i32 = Self::HEADER_SIZE;
}

// TARGET_OFFSET aliases with the elements of JSObject. The fact that
// JSProxy::target is a Javascript value which cannot be confused with an
// elements backing store is exploited by loading from this offset from an
// unknown JSReceiver.
const _: () = assert!(offset_of!(JSObject, elements) as i32 == offset_of!(JSProxy, target) as i32);

/// JSProxyRevocableResult is just a JSObject with a specific initial map.
/// This initial map adds in-object properties for "proxy" and "revoke".
/// See https://tc39.es/ecma262/#sec-proxy.revocable
/// Shape-style: no own C++ storage; fields live in the parent JSObject's
/// in-object property slots at fixed offsets past JSObject::HEADER_SIZE.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSProxyRevocableResult {
    pub base: JSObject,
}

impl JSProxyRevocableResult {
    pub const PROXY_SLOT_INDEX: i32 = 0;

    pub const REVOKE_SLOT_INDEX: i32 = 1;

    pub const IN_OBJECT_PROPERTY_COUNT: i32 = 2;

    pub const PROXY_OFFSET: i32 = JSObject::HEADER_SIZE + Self::PROXY_SLOT_INDEX * TAGGED_SIZE;

    pub const REVOKE_OFFSET: i32 = JSObject::HEADER_SIZE + Self::REVOKE_SLOT_INDEX * TAGGED_SIZE;

    pub const SIZE: i32 = JSObject::HEADER_SIZE + Self::IN_OBJECT_PROPERTY_COUNT * TAGGED_SIZE;
}

impl JSProxy {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn target(this: *const Self) -> TaggedUnion<JSPrototype> { (*this).target.load_2() }

    #[inline]
    pub unsafe fn set_target(this: *mut Self, value: TaggedUnion<JSPrototype>, mode: WriteBarrierMode) {
        <TaggedMember<JSPrototype>>::store_heap_object_ptr(
            &raw mut (*this).target,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn handler(this: *const Self) -> TaggedUnion<JSPrototype> { (*this).handler.load_2() }

    #[inline]
    pub unsafe fn set_handler(this: *mut Self, value: TaggedUnion<JSPrototype>, mode: WriteBarrierMode) {
        <TaggedMember<JSPrototype>>::store_heap_object_ptr(
            &raw mut (*this).handler,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> i32 { (*this).flags }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: i32) { (*this).flags = value; }

    #[inline(always)]
    pub unsafe fn is_revocable(this: *const Self) -> bool {
        <BitField<bool, 0, 1>>::decode::<{ <BitField<bool, 0, 1>>::MASK_BOOL }>(Self::flags(this) as u32)
    }

    #[inline(always)]
    pub unsafe fn is_revoked(this: *const Self) -> bool { !is_js_receiver_heap_object(Self::handler(this).base) }
}
