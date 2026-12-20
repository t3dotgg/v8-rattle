// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/pointer-with-payload.h

use crate::test_::unittests::copies::src::maglev::hamt::HAMT_i32_i32_NodeType;
use crate::test_::unittests::copies::src::zone::zone_compact_set::ZoneCompactSet_HandleLike_Tag;

// PointerWithPayload combines a PointerType* an a small PayloadType into
// one. The bits of the storage type get packed into the lower bits of the
// pointer that are free due to alignment. The user needs to specify how many
// bits are needed to store the PayloadType, allowing Types that by default are
// larger to be stored.
//
// Example:
//   PointerWithPayload<int *, bool, 1> data_and_flag;
//
//   Here we store a bool that needs 1 bit of storage state into the lower bits
//   of int *, which points to some int data;
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerWithPayload_void_Tag_2 {
    pub pointer_with_payload_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PointerWithPayload_void_NodeType_1 {
    pub pointer_with_payload_: usize,
}

impl PointerWithPayload_void_Tag_2 {
    #[inline]
    pub unsafe fn new(payload: ZoneCompactSet_HandleLike_Tag) -> Self {
        Self { pointer_with_payload_: payload as usize }
    }

    #[inline]
    pub unsafe fn new_void_ptr(pointer: *mut rt::c_void, payload: ZoneCompactSet_HandleLike_Tag) -> Self {
        let mut this = Self { pointer_with_payload_: 0 };
        Self::Update(&raw mut this, pointer, payload);
        this
    }
}

impl PointerWithPayload_void_NodeType_1 {
    #[inline]
    pub unsafe fn new(pointer: *mut rt::c_void, payload: HAMT_i32_i32_NodeType) -> Self {
        let mut this = Self { pointer_with_payload_: 0 };
        Self::Update(&raw mut this, pointer, payload);
        this
    }
}

impl PointerWithPayload_void_Tag_2 {
    #[inline(always)]
    pub unsafe fn GetPointerWithKnownPayload(self, payload: ZoneCompactSet_HandleLike_Tag) -> *mut rt::c_void {
        self.pointer_with_payload_.wrapping_sub(payload as usize) as *mut rt::c_void
    }
}

impl PointerWithPayload_void_NodeType_1 {
    #[inline(always)]
    pub unsafe fn GetPointerWithKnownPayload(self, payload: HAMT_i32_i32_NodeType) -> *mut rt::c_void {
        self.pointer_with_payload_.wrapping_sub(payload as usize) as *mut rt::c_void
    }
}

impl PointerWithPayload_void_Tag_2 {
    #[inline(always)]
    pub unsafe fn Update(this: *mut Self, new_pointer: *mut rt::c_void, new_payload: ZoneCompactSet_HandleLike_Tag) {
        (*this).pointer_with_payload_ = new_pointer as usize | new_payload as usize;
    }
}

impl PointerWithPayload_void_NodeType_1 {
    #[inline(always)]
    pub unsafe fn Update(this: *mut Self, new_pointer: *mut rt::c_void, new_payload: HAMT_i32_i32_NodeType) {
        (*this).pointer_with_payload_ = new_pointer as usize | new_payload as usize;
    }
}

impl PointerWithPayload_void_Tag_2 {
    #[inline(always)]
    pub unsafe fn GetPayload(self) -> ZoneCompactSet_HandleLike_Tag {
        (self.pointer_with_payload_ & Self::kPayloadMask) as ZoneCompactSet_HandleLike_Tag
    }
}

impl PointerWithPayload_void_NodeType_1 {
    #[inline(always)]
    pub unsafe fn GetPayload(self) -> HAMT_i32_i32_NodeType {
        (self.pointer_with_payload_ & Self::kPayloadMask) as HAMT_i32_i32_NodeType
    }
}

impl PointerWithPayload_void_Tag_2 {
    #[inline]
    pub unsafe fn raw(self) -> usize { self.pointer_with_payload_ }
}

impl PointerWithPayload_void_NodeType_1 {
    #[inline]
    pub unsafe fn raw(self) -> usize { self.pointer_with_payload_ }
}

impl PointerWithPayload_void_Tag_2 {
    pub const kPayloadMask: usize = (1 << 2) - 1;
}

impl PointerWithPayload_void_NodeType_1 {
    pub const kPayloadMask: usize = (1 << 1) - 1;
}

pub unsafe fn op_eq_void_Tag_2(lhs: PointerWithPayload_void_Tag_2, rhs: PointerWithPayload_void_Tag_2) -> bool {
    lhs.raw() == rhs.raw()
}
