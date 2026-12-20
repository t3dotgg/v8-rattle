// Copyright 2012 The Chromium Authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Copyright 2023 the V8 project authors. All rights reserved.
// This file is a clone of "base/containers/small_map.h" in chromium.
// Keep in sync, especially when fixing bugs.
//
// From src/base/small-map.h

use crate::lib::__functional::operations::equal_to_string;
use crate::lib::string::string;
use crate::src::base::logging::{CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::compiler::backend::move_optimizer::{MoveKey, MoveOptimizer_MigrateMoves_Dummy};
use crate::src::compiler::backend::register_allocator::{
    LinearScanAllocator_ChooseOneOfTwoPredecessorStates_Dummy, TopLevelLiveRange,
};
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::__functional::operations::{
    __Cr_less_Isolate_ptr_394ff, equal_to_MoveKey, equal_to_TopLevelLiveRange_ptr, less_OpIndex, less_void_ptr,
};
use crate::src::copies::lib::__memory::unique_ptr::{
    unique_ptr_Calendar, unique_ptr_DateTimePatternGenerator, unique_ptr_SimpleDateFormat,
};
use crate::src::copies::lib::__utility::pair::{
    __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_53101,
    __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_8904d,
    __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_b796e,
    __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_d39d5,
    __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_e3fcc,
    __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_ece64,
    __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_f1871,
    __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_f1a02,
    __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_08e44,
    __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_6b05a,
    __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_9b347,
    __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_a4bac,
    __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_ad114,
    __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_b6ac8,
    __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_b93a4,
    __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_d493f, __Cr_pair_iterator_bool_037f2,
    __Cr_pair_iterator_bool_26206, __Cr_pair_iterator_bool_350ee, __Cr_pair_iterator_bool_7f9b3,
    __Cr_pair_iterator_bool_9193a, __Cr_pair_iterator_bool_a2dd1, __Cr_pair_iterator_bool_bf1ba,
    __Cr_pair_iterator_bool_bf757, pair_const_Isolate_ptr_HeadAndTail, pair_const_MoveKey_Dummy,
    pair_const_MoveKey_usize, pair_const_OpIndex_OpIndex, pair_const_TopLevelLiveRange_ptr_Vote,
    pair_const_TopLevelLiveRange_ptr_i32, pair_const_string_d470, pair_const_string_efc8,
    pair_const_string_unique_ptr_Calendar, pair_const_void_ptr_HeadAndTail, pair_d755,
};
use crate::src::copies::lib::map::{
    __map_const_iterator_6ef8, __map_const_iterator_c5cf, __map_iterator_0680, __map_iterator_10de,
    __map_iterator_13b8, __map_iterator_148e, __map_iterator_2b9f, __map_iterator_3d6b, __map_iterator_5e4a,
    __map_iterator_cb06, __map_iterator_ccad, __map_iterator_d293, __map_iterator_ec0b, map_0822, map_2ef9, map_44a7,
    map_Isolate_ptr_HeadAndTail, map_MoveKey_Dummy_d057, map_MoveKey_usize_5ca7, map_OpIndex_OpIndex, map_string_41f4,
    map_string_7210, map_string_unique_ptr_Calendar, map_void_ptr_HeadAndTail, op_eq___map_const_iterator_6ef8_ref,
    op_eq___map_const_iterator_c5cf_ref, op_eq___map_iterator_0680_ref, op_eq___map_iterator_10de_ref,
    op_eq___map_iterator_13b8_ref, op_eq___map_iterator_148e_ref, op_eq___map_iterator_2b9f_ref,
    op_eq___map_iterator_3d6b_ref, op_eq___map_iterator_5e4a_ref, op_eq___map_iterator_cb06_ref,
    op_eq___map_iterator_ccad_ref, op_eq___map_iterator_d293_ref, op_eq___map_iterator_ec0b_ref,
};
use crate::src::execution::isolate::Isolate;
use crate::src::zone::zone_containers::{
    ZoneMapInit_40cb, ZoneMapInit_5405, ZoneMapInit_ZoneMap_MoveKey_Dummy, ZoneMapInit_ZoneMap_MoveKey_usize,
    ZoneMapInit_d4c9, ZoneMap_MoveKey_Dummy, ZoneMap_MoveKey_usize, ZoneMap_TopLevelLiveRange_ptr_Dummy,
    ZoneMap_TopLevelLiveRange_ptr_i32, ZoneMap_f56d,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapDefaultInit_map_string_unique_ptr_Calendar {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapDefaultInit_32d1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapDefaultInit_b4e5 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapDefaultInit_map_Isolate_ptr_HeadAndTail {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapDefaultInit_map_OpIndex_OpIndex {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapDefaultInit_map_void_ptr_HeadAndTail {
    pub _empty: u8,
}

impl SmallMapDefaultInit_map_string_unique_ptr_Calendar {
    #[inline]
    pub unsafe fn call(self, map: *mut map_string_unique_ptr_Calendar) {
        map_string_unique_ptr_Calendar::ctor(map);
        map;
    }
}

impl SmallMapDefaultInit_32d1 {
    #[inline]
    pub unsafe fn call(self, map: *mut map_string_41f4) {
        map_string_41f4::ctor(map);
        map;
    }
}

impl SmallMapDefaultInit_b4e5 {
    #[inline]
    pub unsafe fn call(self, map: *mut map_string_7210) {
        map_string_7210::ctor(map);
        map;
    }
}

impl SmallMapDefaultInit_map_Isolate_ptr_HeadAndTail {
    #[inline]
    pub unsafe fn call(self, map: *mut map_Isolate_ptr_HeadAndTail) {
        map_Isolate_ptr_HeadAndTail::ctor(map);
        map;
    }
}

impl SmallMapDefaultInit_map_OpIndex_OpIndex {
    #[inline]
    pub unsafe fn call(self, map: *mut map_OpIndex_OpIndex) {
        map_OpIndex_OpIndex::ctor(map);
        map;
    }
}

impl SmallMapDefaultInit_map_void_ptr_HeadAndTail {
    #[inline]
    pub unsafe fn call(self, map: *mut map_void_ptr_HeadAndTail) {
        map_void_ptr_HeadAndTail::ctor(map);
        map;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct select_equal_key_map_Isolate_ptr_HeadAndTail_0_equal_key {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct select_equal_key_map_OpIndex_OpIndex_0_equal_key {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct select_equal_key_map_void_ptr_HeadAndTail_0_equal_key {
    pub _empty: u8,
}

impl select_equal_key_map_Isolate_ptr_HeadAndTail_0_equal_key {
    #[inline]
    pub unsafe fn call(this: *mut Self, left: *mut Isolate, right: *mut Isolate) -> bool {
        // Implements equality in terms of a strict weak ordering comparator.
        let comp = rt::room!(__Cr_less_Isolate_ptr_394ff);
        !comp.call(left, right) && !comp.call(right, left)
    }
}

impl select_equal_key_map_OpIndex_OpIndex_0_equal_key {
    #[inline]
    pub unsafe fn call(this: *mut Self, left: OpIndex, right: OpIndex) -> bool {
        // Implements equality in terms of a strict weak ordering comparator.
        let comp = rt::room!(less_OpIndex);
        !comp.call(left, right) && !comp.call(right, left)
    }
}

impl select_equal_key_map_void_ptr_HeadAndTail_0_equal_key {
    #[inline]
    pub unsafe fn call(this: *mut Self, left: *mut rt::c_void, right: *mut rt::c_void) -> bool {
        // Implements equality in terms of a strict weak ordering comparator.
        let comp = rt::room!(less_void_ptr);
        !comp.call(left, right) && !comp.call(right, left)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_bc8d {
    // When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    // from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    // UsingFullMap.
    pub size_: usize,
    pub functor_: SmallMapDefaultInit_map_string_unique_ptr_Calendar,
    pub array_: [pair_const_string_unique_ptr_Calendar; 9],
}

impl SmallMap_bc8d {
    #[inline(always)]
    pub unsafe fn map_(&self) -> *mut map_string_unique_ptr_Calendar {
        (&raw const *self as *mut u8).add(16) as *mut map_string_unique_ptr_Calendar
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_abde {
    // When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    // from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    // UsingFullMap.
    pub size_: usize,
    pub functor_: SmallMapDefaultInit_32d1,
    pub array_: [pair_const_string_d470; 9],
}

impl SmallMap_abde {
    #[inline(always)]
    pub unsafe fn map_(&self) -> *mut map_string_41f4 { (&raw const *self as *mut u8).add(16) as *mut map_string_41f4 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_6129 {
    // When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    // from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    // UsingFullMap.
    pub size_: usize,
    pub functor_: SmallMapDefaultInit_b4e5,
    pub array_: [pair_const_string_efc8; 9],
}

impl SmallMap_6129 {
    #[inline(always)]
    pub unsafe fn map_(&self) -> *mut map_string_7210 { (&raw const *self as *mut u8).add(16) as *mut map_string_7210 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_7063 {
    // When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    // from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    // UsingFullMap.
    pub size_: usize,
    pub functor_: SmallMapDefaultInit_map_Isolate_ptr_HeadAndTail,
    pub array_: [pair_const_Isolate_ptr_HeadAndTail; 4],
}

impl SmallMap_7063 {
    #[inline(always)]
    pub unsafe fn map_(&self) -> *mut map_Isolate_ptr_HeadAndTail {
        (&raw const *self as *mut u8).add(16) as *mut map_Isolate_ptr_HeadAndTail
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_map_OpIndex_OpIndex_4_equal_key {
    // When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    // from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    // UsingFullMap.
    pub size_: usize,
    pub functor_: SmallMapDefaultInit_map_OpIndex_OpIndex,
    pub pad_9: [u8; 7],
    pub array_: [pair_const_OpIndex_OpIndex; 4],
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key {
    #[inline(always)]
    pub unsafe fn map_(&self) -> *mut map_OpIndex_OpIndex {
        (&raw const *self as *mut u8).add(16) as *mut map_OpIndex_OpIndex
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_e939 {
    // When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    // from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    // UsingFullMap.
    pub size_: usize,
    pub functor_: SmallMapDefaultInit_map_void_ptr_HeadAndTail,
    pub array_: [pair_const_void_ptr_HeadAndTail; 16],
}

impl SmallMap_e939 {
    #[inline(always)]
    pub unsafe fn map_(&self) -> *mut map_void_ptr_HeadAndTail {
        (&raw const *self as *mut u8).add(16) as *mut map_void_ptr_HeadAndTail
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_c691 {
    // When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    // from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    // UsingFullMap.
    pub size_: usize,
    pub functor_: ZoneMapInit_ZoneMap_MoveKey_Dummy,
    pub bytes: [u64; 48],
}

impl SmallMap_c691 {
    #[inline(always)]
    pub unsafe fn array_(&self) -> *mut [pair_const_MoveKey_Dummy; 16] {
        (&raw const *self as *mut u8).add(16) as *mut [pair_const_MoveKey_Dummy; 16]
    }

    #[inline(always)]
    pub unsafe fn map_(&self) -> *mut ZoneMap_MoveKey_Dummy {
        (&raw const *self as *mut u8).add(16) as *mut ZoneMap_MoveKey_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_efe5 {
    // When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    // from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    // UsingFullMap.
    pub size_: usize,
    pub functor_: ZoneMapInit_ZoneMap_MoveKey_usize,
    pub array_: [pair_const_MoveKey_usize; 16],
}

impl SmallMap_efe5 {
    #[inline(always)]
    pub unsafe fn map_(&self) -> *mut ZoneMap_MoveKey_usize {
        (&raw const *self as *mut u8).add(16) as *mut ZoneMap_MoveKey_usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_aef9 {
    // When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    // from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    // UsingFullMap.
    pub size_: usize,
    pub functor_: ZoneMapInit_40cb,
    pub bytes: [u64; 32],
}

impl SmallMap_aef9 {
    #[inline(always)]
    pub unsafe fn array_(&self) -> *mut [pair_d755; 16] {
        (&raw const *self as *mut u8).add(16) as *mut [pair_d755; 16]
    }

    #[inline(always)]
    pub unsafe fn map_(&self) -> *mut ZoneMap_TopLevelLiveRange_ptr_Dummy {
        (&raw const *self as *mut u8).add(16) as *mut ZoneMap_TopLevelLiveRange_ptr_Dummy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_b8ea {
    // When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    // from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    // UsingFullMap.
    pub size_: usize,
    pub functor_: ZoneMapInit_d4c9,
    pub array_: [pair_const_TopLevelLiveRange_ptr_Vote; 16],
}

impl SmallMap_b8ea {
    #[inline(always)]
    pub unsafe fn map_(&self) -> *mut ZoneMap_f56d { (&raw const *self as *mut u8).add(16) as *mut ZoneMap_f56d }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_4241 {
    // When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    // from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    // UsingFullMap.
    pub size_: usize,
    pub functor_: ZoneMapInit_5405,
    pub bytes: [u64; 32],
}

impl SmallMap_4241 {
    #[inline(always)]
    pub unsafe fn array_(&self) -> *mut [pair_const_TopLevelLiveRange_ptr_i32; 16] {
        (&raw const *self as *mut u8).add(16) as *mut [pair_const_TopLevelLiveRange_ptr_i32; 16]
    }

    #[inline(always)]
    pub unsafe fn map_(&self) -> *mut ZoneMap_TopLevelLiveRange_ptr_i32 {
        (&raw const *self as *mut u8).add(16) as *mut ZoneMap_TopLevelLiveRange_ptr_i32
    }
}

impl SmallMap_bc8d {
    pub const kUsingFullMapSentinel: usize = usize::MAX;
}

impl SmallMap_abde {
    pub const kUsingFullMapSentinel: usize = usize::MAX;
}

impl SmallMap_6129 {
    pub const kUsingFullMapSentinel: usize = usize::MAX;
}

impl SmallMap_7063 {
    pub const kUsingFullMapSentinel: usize = usize::MAX;
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key {
    pub const kUsingFullMapSentinel: usize = usize::MAX;
}

impl SmallMap_e939 {
    pub const kUsingFullMapSentinel: usize = usize::MAX;
}

impl SmallMap_c691 {
    pub const kUsingFullMapSentinel: usize = usize::MAX;
}

impl SmallMap_efe5 {
    pub const kUsingFullMapSentinel: usize = usize::MAX;
}

impl SmallMap_aef9 {
    pub const kUsingFullMapSentinel: usize = usize::MAX;
}

impl SmallMap_b8ea {
    pub const kUsingFullMapSentinel: usize = usize::MAX;
}

impl SmallMap_4241 {
    pub const kUsingFullMapSentinel: usize = usize::MAX;
}

impl SmallMap_bc8d {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).size_ = 0; }
}

impl SmallMap_abde {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).size_ = 0; }
}

impl SmallMap_6129 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).size_ = 0; }
}

impl SmallMap_7063 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            size_: 0,
            functor_: rt::zeroed!(SmallMapDefaultInit_map_Isolate_ptr_HeadAndTail),
            array_: rt::room!([pair_const_Isolate_ptr_HeadAndTail; 4]),
        }
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            size_: 0,
            functor_: rt::zeroed!(SmallMapDefaultInit_map_OpIndex_OpIndex),
            pad_9: [0; 7],
            array_: rt::room!([pair_const_OpIndex_OpIndex; 4]),
        }
    }
}

impl SmallMap_e939 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).size_ = 0; }
}

impl SmallMap_c691 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, functor: ZoneMapInit_ZoneMap_MoveKey_Dummy) {
        (*this).size_ = 0;
        (*this).functor_ = functor;
    }
}

impl SmallMap_efe5 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, functor: ZoneMapInit_ZoneMap_MoveKey_usize) {
        (*this).size_ = 0;
        (*this).functor_ = functor;
    }
}

impl SmallMap_aef9 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, functor: ZoneMapInit_40cb) {
        (*this).size_ = 0;
        (*this).functor_ = functor;
    }
}

impl SmallMap_b8ea {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, functor: ZoneMapInit_d4c9) {
        (*this).size_ = 0;
        (*this).functor_ = functor;
    }
}

impl SmallMap_4241 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, functor: ZoneMapInit_5405) {
        (*this).size_ = 0;
        (*this).functor_ = functor;
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Destroy(this); }
}

impl SmallMap_c691 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Destroy(this); }
}

impl SmallMap_efe5 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Destroy(this); }
}

impl SmallMap_aef9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Destroy(this); }
}

impl SmallMap_b8ea {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Destroy(this); }
}

impl SmallMap_4241 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Destroy(this); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_bc8d_iterator {
    pub array_iter_: *mut pair_const_string_unique_ptr_Calendar,
    pub map_iter_: __map_iterator_5e4a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_abde_iterator {
    pub array_iter_: *mut pair_const_string_d470,
    pub map_iter_: __map_iterator_13b8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_6129_iterator {
    pub array_iter_: *mut pair_const_string_efc8,
    pub map_iter_: __map_iterator_ec0b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_7063_iterator {
    pub array_iter_: *mut pair_const_Isolate_ptr_HeadAndTail,
    pub map_iter_: __map_iterator_10de,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator {
    pub array_iter_: *mut pair_const_OpIndex_OpIndex,
    pub map_iter_: __map_iterator_ccad,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_e939_iterator {
    pub array_iter_: *mut pair_const_void_ptr_HeadAndTail,
    pub map_iter_: __map_iterator_2b9f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_c691_iterator {
    pub array_iter_: *mut pair_const_MoveKey_Dummy,
    pub map_iter_: __map_iterator_3d6b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_efe5_iterator {
    pub array_iter_: *mut pair_const_MoveKey_usize,
    pub map_iter_: __map_iterator_0680,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_aef9_iterator {
    pub array_iter_: *mut pair_d755,
    pub map_iter_: __map_iterator_148e,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_b8ea_iterator {
    pub array_iter_: *mut pair_const_TopLevelLiveRange_ptr_Vote,
    pub map_iter_: __map_iterator_cb06,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_4241_iterator {
    pub array_iter_: *mut pair_const_TopLevelLiveRange_ptr_i32,
    pub map_iter_: __map_iterator_d293,
}

impl SmallMap_7063_iterator {
    #[inline(always)]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ = (*this).array_iter_.add(1);
        } else {
            __map_iterator_10de::op_inc(&raw mut (*this).map_iter_);
        }
        this
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator {
    #[inline(always)]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ = (*this).array_iter_.add(1);
        } else {
            __map_iterator_ccad::op_inc(&raw mut (*this).map_iter_);
        }
        this
    }
}

impl SmallMap_e939_iterator {
    #[inline(always)]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ = (*this).array_iter_.add(1);
        } else {
            __map_iterator_2b9f::op_inc(&raw mut (*this).map_iter_);
        }
        this
    }
}

impl SmallMap_c691_iterator {
    #[inline(always)]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ = (*this).array_iter_.add(1);
        } else {
            __map_iterator_3d6b::op_inc(&raw mut (*this).map_iter_);
        }
        this
    }
}

impl SmallMap_efe5_iterator {
    #[inline(always)]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ = (*this).array_iter_.add(1);
        } else {
            __map_iterator_0680::op_inc(&raw mut (*this).map_iter_);
        }
        this
    }
}

impl SmallMap_aef9_iterator {
    #[inline(always)]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ = (*this).array_iter_.add(1);
        } else {
            __map_iterator_148e::op_inc(&raw mut (*this).map_iter_);
        }
        this
    }
}

impl SmallMap_b8ea_iterator {
    #[inline(always)]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ = (*this).array_iter_.add(1);
        } else {
            __map_iterator_cb06::op_inc(&raw mut (*this).map_iter_);
        }
        this
    }
}

impl SmallMap_bc8d_iterator {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_unique_ptr_Calendar {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator_5e4a::op_arrow(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_abde_iterator {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_d470 {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator_13b8::op_arrow(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_6129_iterator {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_string_efc8 {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator_ec0b::op_arrow(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_7063_iterator {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_Isolate_ptr_HeadAndTail {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator_10de::op_arrow(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_e939_iterator {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_void_ptr_HeadAndTail {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator_2b9f::op_arrow(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_efe5_iterator {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_MoveKey_usize {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator_0680::op_arrow(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_b8ea_iterator {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_TopLevelLiveRange_ptr_Vote {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator_cb06::op_arrow(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_4241_iterator {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_TopLevelLiveRange_ptr_i32 {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator_d293::op_arrow(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_7063_iterator {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_Isolate_ptr_HeadAndTail {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator_10de::op_deref(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_OpIndex_OpIndex {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator_ccad::op_deref(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_c691_iterator {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_MoveKey_Dummy {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator_3d6b::op_deref(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_efe5_iterator {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_MoveKey_usize {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator_0680::op_deref(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_aef9_iterator {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_d755 {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator_148e::op_deref(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_b8ea_iterator {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_TopLevelLiveRange_ptr_Vote {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator_cb06::op_deref(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_bc8d_iterator {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ == other.array_iter_
        } else {
            other.array_iter_.is_null() && op_eq___map_iterator_5e4a_ref((*this).map_iter_, other.map_iter_)
        }
    }
}

impl SmallMap_abde_iterator {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ == other.array_iter_
        } else {
            other.array_iter_.is_null() && op_eq___map_iterator_13b8_ref((*this).map_iter_, other.map_iter_)
        }
    }
}

impl SmallMap_6129_iterator {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ == other.array_iter_
        } else {
            other.array_iter_.is_null() && op_eq___map_iterator_ec0b_ref((*this).map_iter_, other.map_iter_)
        }
    }
}

impl SmallMap_7063_iterator {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ == other.array_iter_
        } else {
            other.array_iter_.is_null() && op_eq___map_iterator_10de_ref((*this).map_iter_, other.map_iter_)
        }
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ == other.array_iter_
        } else {
            other.array_iter_.is_null() && op_eq___map_iterator_ccad_ref((*this).map_iter_, other.map_iter_)
        }
    }
}

impl SmallMap_e939_iterator {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ == other.array_iter_
        } else {
            other.array_iter_.is_null() && op_eq___map_iterator_2b9f_ref((*this).map_iter_, other.map_iter_)
        }
    }
}

impl SmallMap_c691_iterator {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ == other.array_iter_
        } else {
            other.array_iter_.is_null() && op_eq___map_iterator_3d6b_ref((*this).map_iter_, other.map_iter_)
        }
    }
}

impl SmallMap_efe5_iterator {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ == other.array_iter_
        } else {
            other.array_iter_.is_null() && op_eq___map_iterator_0680_ref((*this).map_iter_, other.map_iter_)
        }
    }
}

impl SmallMap_aef9_iterator {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ == other.array_iter_
        } else {
            other.array_iter_.is_null() && op_eq___map_iterator_148e_ref((*this).map_iter_, other.map_iter_)
        }
    }
}

impl SmallMap_b8ea_iterator {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ == other.array_iter_
        } else {
            other.array_iter_.is_null() && op_eq___map_iterator_cb06_ref((*this).map_iter_, other.map_iter_)
        }
    }
}

impl SmallMap_4241_iterator {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ == other.array_iter_
        } else {
            other.array_iter_.is_null() && op_eq___map_iterator_d293_ref((*this).map_iter_, other.map_iter_)
        }
    }
}

impl SmallMap_bc8d_iterator {
    #[inline(always)]
    pub unsafe fn new_pair_const_string_unique_ptr_Calendar_ptr(
        init: *mut pair_const_string_unique_ptr_Calendar,
    ) -> Self {
        Self { array_iter_: init, map_iter_: __map_iterator_5e4a::new() }
    }
}

impl SmallMap_abde_iterator {
    #[inline(always)]
    pub unsafe fn new_pair_const_string_d470_ptr(init: *mut pair_const_string_d470) -> Self {
        Self { array_iter_: init, map_iter_: __map_iterator_13b8::new() }
    }
}

impl SmallMap_6129_iterator {
    #[inline(always)]
    pub unsafe fn new_pair_const_string_efc8_ptr(init: *mut pair_const_string_efc8) -> Self {
        Self { array_iter_: init, map_iter_: __map_iterator_ec0b::new() }
    }
}

impl SmallMap_7063_iterator {
    #[inline(always)]
    pub unsafe fn new_pair_const_Isolate_ptr_HeadAndTail_ptr(init: *mut pair_const_Isolate_ptr_HeadAndTail) -> Self {
        Self { array_iter_: init, map_iter_: __map_iterator_10de::new() }
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator {
    #[inline(always)]
    pub unsafe fn new_pair_const_OpIndex_OpIndex_ptr(init: *mut pair_const_OpIndex_OpIndex) -> Self {
        Self { array_iter_: init, map_iter_: __map_iterator_ccad::new() }
    }
}

impl SmallMap_e939_iterator {
    #[inline(always)]
    pub unsafe fn new_pair_const_void_ptr_HeadAndTail_ptr(init: *mut pair_const_void_ptr_HeadAndTail) -> Self {
        Self { array_iter_: init, map_iter_: __map_iterator_2b9f::new() }
    }
}

impl SmallMap_c691_iterator {
    #[inline(always)]
    pub unsafe fn new_pair_const_MoveKey_Dummy_ptr(init: *mut pair_const_MoveKey_Dummy) -> Self {
        Self { array_iter_: init, map_iter_: __map_iterator_3d6b::new() }
    }
}

impl SmallMap_efe5_iterator {
    #[inline(always)]
    pub unsafe fn new_pair_const_MoveKey_usize_ptr(init: *mut pair_const_MoveKey_usize) -> Self {
        Self { array_iter_: init, map_iter_: __map_iterator_0680::new() }
    }
}

impl SmallMap_aef9_iterator {
    #[inline(always)]
    pub unsafe fn new(init: *mut pair_d755) -> Self {
        Self { array_iter_: init, map_iter_: __map_iterator_148e::new() }
    }
}

impl SmallMap_b8ea_iterator {
    #[inline(always)]
    pub unsafe fn new_pair_const_TopLevelLiveRange_ptr_Vote_ptr(
        init: *mut pair_const_TopLevelLiveRange_ptr_Vote,
    ) -> Self {
        Self { array_iter_: init, map_iter_: __map_iterator_cb06::new() }
    }
}

impl SmallMap_4241_iterator {
    #[inline(always)]
    pub unsafe fn new_pair_const_TopLevelLiveRange_ptr_i32_ptr(
        init: *mut pair_const_TopLevelLiveRange_ptr_i32,
    ) -> Self {
        Self { array_iter_: init, map_iter_: __map_iterator_d293::new() }
    }
}

impl SmallMap_bc8d_iterator {
    #[inline(always)]
    pub unsafe fn new(init: __map_iterator_5e4a) -> Self {
        Self { array_iter_: std::ptr::null_mut::<pair_const_string_unique_ptr_Calendar>(), map_iter_: init }
    }
}

impl SmallMap_abde_iterator {
    #[inline(always)]
    pub unsafe fn new(init: __map_iterator_13b8) -> Self {
        Self { array_iter_: std::ptr::null_mut::<pair_const_string_d470>(), map_iter_: init }
    }
}

impl SmallMap_6129_iterator {
    #[inline(always)]
    pub unsafe fn new(init: __map_iterator_ec0b) -> Self {
        Self { array_iter_: std::ptr::null_mut::<pair_const_string_efc8>(), map_iter_: init }
    }
}

impl SmallMap_7063_iterator {
    #[inline(always)]
    pub unsafe fn new(init: __map_iterator_10de) -> Self {
        Self { array_iter_: std::ptr::null_mut::<pair_const_Isolate_ptr_HeadAndTail>(), map_iter_: init }
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator {
    #[inline(always)]
    pub unsafe fn new(init: __map_iterator_ccad) -> Self {
        Self { array_iter_: std::ptr::null_mut::<pair_const_OpIndex_OpIndex>(), map_iter_: init }
    }
}

impl SmallMap_e939_iterator {
    #[inline(always)]
    pub unsafe fn new(init: __map_iterator_2b9f) -> Self {
        Self { array_iter_: std::ptr::null_mut::<pair_const_void_ptr_HeadAndTail>(), map_iter_: init }
    }
}

impl SmallMap_c691_iterator {
    #[inline(always)]
    pub unsafe fn new(init: __map_iterator_3d6b) -> Self {
        Self { array_iter_: std::ptr::null_mut::<pair_const_MoveKey_Dummy>(), map_iter_: init }
    }
}

impl SmallMap_efe5_iterator {
    #[inline(always)]
    pub unsafe fn new(init: __map_iterator_0680) -> Self {
        Self { array_iter_: std::ptr::null_mut::<pair_const_MoveKey_usize>(), map_iter_: init }
    }
}

impl SmallMap_aef9_iterator {
    #[inline(always)]
    pub unsafe fn new___map_iterator_148e_ref(init: __map_iterator_148e) -> Self {
        Self { array_iter_: std::ptr::null_mut::<pair_d755>(), map_iter_: init }
    }
}

impl SmallMap_b8ea_iterator {
    #[inline(always)]
    pub unsafe fn new(init: __map_iterator_cb06) -> Self {
        Self { array_iter_: std::ptr::null_mut::<pair_const_TopLevelLiveRange_ptr_Vote>(), map_iter_: init }
    }
}

impl SmallMap_4241_iterator {
    #[inline(always)]
    pub unsafe fn new(init: __map_iterator_d293) -> Self {
        Self { array_iter_: std::ptr::null_mut::<pair_const_TopLevelLiveRange_ptr_i32>(), map_iter_: init }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator {
    pub array_iter_: *const pair_const_OpIndex_OpIndex,
    pub map_iter_: __map_const_iterator_c5cf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_4241_const_iterator {
    pub array_iter_: *const pair_const_TopLevelLiveRange_ptr_i32,
    pub map_iter_: __map_const_iterator_6ef8,
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator {
    #[inline(always)]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ = (*this).array_iter_.add(1);
        } else {
            __map_const_iterator_c5cf::op_inc(&raw mut (*this).map_iter_);
        }
        this
    }
}

impl SmallMap_4241_const_iterator {
    #[inline(always)]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ = (*this).array_iter_.add(1);
        } else {
            __map_const_iterator_6ef8::op_inc(&raw mut (*this).map_iter_);
        }
        this
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_OpIndex_OpIndex {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_const_iterator_c5cf::op_deref(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_4241_const_iterator {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *const pair_const_TopLevelLiveRange_ptr_i32 {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_const_iterator_6ef8::op_deref(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if !(*this).array_iter_.is_null() {
            return (*this).array_iter_ == (*other).array_iter_;
        }
        (*other).array_iter_.is_null() && op_eq___map_const_iterator_c5cf_ref((*this).map_iter_, (*other).map_iter_)
    }
}

impl SmallMap_4241_const_iterator {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if !(*this).array_iter_.is_null() {
            return (*this).array_iter_ == (*other).array_iter_;
        }
        (*other).array_iter_.is_null() && op_eq___map_const_iterator_6ef8_ref((*this).map_iter_, (*other).map_iter_)
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator {
    #[inline(always)]
    pub unsafe fn new_pair_const_OpIndex_OpIndex_ptr(init: *const pair_const_OpIndex_OpIndex) -> Self {
        Self { array_iter_: init, map_iter_: __map_const_iterator_c5cf::new() }
    }
}

impl SmallMap_4241_const_iterator {
    #[inline(always)]
    pub unsafe fn new_pair_const_TopLevelLiveRange_ptr_i32_ptr(
        init: *const pair_const_TopLevelLiveRange_ptr_i32,
    ) -> Self {
        Self { array_iter_: init, map_iter_: __map_const_iterator_6ef8::new() }
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator {
    #[inline(always)]
    pub unsafe fn new(init: __map_const_iterator_c5cf) -> Self {
        Self { array_iter_: std::ptr::null::<pair_const_OpIndex_OpIndex>(), map_iter_: init }
    }
}

impl SmallMap_4241_const_iterator {
    #[inline(always)]
    pub unsafe fn new(init: __map_const_iterator_6ef8) -> Self {
        Self { array_iter_: std::ptr::null::<pair_const_TopLevelLiveRange_ptr_i32>(), map_iter_: init }
    }
}

impl SmallMap_bc8d {
    #[inline]
    pub unsafe fn find(this: *mut Self, key: *const string) -> SmallMap_bc8d_iterator {
        let compare = rt::room!(equal_to_string);
        if Self::UsingFullMap(this) {
            return SmallMap_bc8d_iterator::new(map_string_unique_ptr_Calendar::find(Self::map(this), key));
        }
        let mut i: usize = 0;
        while i < (*this).size_ {
            if compare.__Cr_call_string_ref_string_ref_const_d583a(
                &raw const (*(&raw mut (*this).array_ as *mut pair_const_string_unique_ptr_Calendar).add(i)).first,
                key,
            ) {
                return SmallMap_bc8d_iterator::new_pair_const_string_unique_ptr_Calendar_ptr(
                    (&raw mut (*this).array_ as *mut pair_const_string_unique_ptr_Calendar).add(i),
                );
            }
            i = i.wrapping_add(1);
        }
        SmallMap_bc8d_iterator::new_pair_const_string_unique_ptr_Calendar_ptr(
            (&raw mut (*this).array_ as *mut pair_const_string_unique_ptr_Calendar).add((*this).size_),
        )
    }
}

impl SmallMap_abde {
    #[inline]
    pub unsafe fn find(this: *mut Self, key: *const string) -> SmallMap_abde_iterator {
        let compare = rt::room!(equal_to_string);
        if Self::UsingFullMap(this) {
            return SmallMap_abde_iterator::new(map_string_41f4::find(Self::map(this), key));
        }
        let mut i: usize = 0;
        while i < (*this).size_ {
            if compare.__Cr_call_string_ref_string_ref_const_d583a(
                &raw const (*(&raw mut (*this).array_ as *mut pair_const_string_d470).add(i)).first,
                key,
            ) {
                return SmallMap_abde_iterator::new_pair_const_string_d470_ptr(
                    (&raw mut (*this).array_ as *mut pair_const_string_d470).add(i),
                );
            }
            i = i.wrapping_add(1);
        }
        SmallMap_abde_iterator::new_pair_const_string_d470_ptr(
            (&raw mut (*this).array_ as *mut pair_const_string_d470).add((*this).size_),
        )
    }
}

impl SmallMap_6129 {
    #[inline]
    pub unsafe fn find(this: *mut Self, key: *const string) -> SmallMap_6129_iterator {
        let compare = rt::room!(equal_to_string);
        if Self::UsingFullMap(this) {
            return SmallMap_6129_iterator::new(map_string_7210::find(Self::map(this), key));
        }
        let mut i: usize = 0;
        while i < (*this).size_ {
            if compare.__Cr_call_string_ref_string_ref_const_d583a(
                &raw const (*(&raw mut (*this).array_ as *mut pair_const_string_efc8).add(i)).first,
                key,
            ) {
                return SmallMap_6129_iterator::new_pair_const_string_efc8_ptr(
                    (&raw mut (*this).array_ as *mut pair_const_string_efc8).add(i),
                );
            }
            i = i.wrapping_add(1);
        }
        SmallMap_6129_iterator::new_pair_const_string_efc8_ptr(
            (&raw mut (*this).array_ as *mut pair_const_string_efc8).add((*this).size_),
        )
    }
}

impl SmallMap_7063 {
    #[inline]
    pub unsafe fn find(this: *mut Self, key: *const *mut Isolate) -> SmallMap_7063_iterator {
        let mut compare = rt::room!(select_equal_key_map_Isolate_ptr_HeadAndTail_0_equal_key);
        if Self::UsingFullMap(this) {
            return SmallMap_7063_iterator::new(map_Isolate_ptr_HeadAndTail::find(Self::map(this), key));
        }
        for i in 0..(*this).size_ {
            if select_equal_key_map_Isolate_ptr_HeadAndTail_0_equal_key::call(
                &raw mut compare,
                (*(&raw mut (*this).array_ as *mut pair_const_Isolate_ptr_HeadAndTail).add(i)).first,
                *key,
            ) {
                return SmallMap_7063_iterator::new_pair_const_Isolate_ptr_HeadAndTail_ptr(
                    (&raw mut (*this).array_ as *mut pair_const_Isolate_ptr_HeadAndTail).add(i),
                );
            }
        }
        SmallMap_7063_iterator::new_pair_const_Isolate_ptr_HeadAndTail_ptr(
            (&raw mut (*this).array_ as *mut pair_const_Isolate_ptr_HeadAndTail).add((*this).size_),
        )
    }
}

impl SmallMap_e939 {
    #[inline]
    pub unsafe fn find(this: *mut Self, key: *const *mut rt::c_void) -> SmallMap_e939_iterator {
        let mut compare = rt::room!(select_equal_key_map_void_ptr_HeadAndTail_0_equal_key);
        if Self::UsingFullMap(this) {
            return SmallMap_e939_iterator::new(map_void_ptr_HeadAndTail::find(Self::map(this), key));
        }
        for i in 0..(*this).size_ {
            if select_equal_key_map_void_ptr_HeadAndTail_0_equal_key::call(
                &raw mut compare,
                (*(&raw mut (*this).array_ as *mut pair_const_void_ptr_HeadAndTail).add(i)).first,
                *key,
            ) {
                return SmallMap_e939_iterator::new_pair_const_void_ptr_HeadAndTail_ptr(
                    (&raw mut (*this).array_ as *mut pair_const_void_ptr_HeadAndTail).add(i),
                );
            }
        }
        SmallMap_e939_iterator::new_pair_const_void_ptr_HeadAndTail_ptr(
            (&raw mut (*this).array_ as *mut pair_const_void_ptr_HeadAndTail).add((*this).size_),
        )
    }
}

impl SmallMap_c691 {
    #[inline]
    pub unsafe fn find(this: *mut Self, key: *const MoveKey) -> SmallMap_c691_iterator {
        let compare = rt::room!(equal_to_MoveKey);
        if Self::UsingFullMap(this) {
            return SmallMap_c691_iterator::new(map_MoveKey_Dummy_d057::find(
                Self::map(this) as *mut map_MoveKey_Dummy_d057,
                key,
            ));
        }
        for i in 0..(*this).size_ {
            if compare.call(&raw const (*((*this).array_() as *mut pair_const_MoveKey_Dummy).add(i)).first, key) {
                return SmallMap_c691_iterator::new_pair_const_MoveKey_Dummy_ptr(
                    ((*this).array_() as *mut pair_const_MoveKey_Dummy).add(i),
                );
            }
        }
        SmallMap_c691_iterator::new_pair_const_MoveKey_Dummy_ptr(
            ((*this).array_() as *mut pair_const_MoveKey_Dummy).add((*this).size_),
        )
    }
}

impl SmallMap_efe5 {
    #[inline]
    pub unsafe fn find(this: *mut Self, key: *const MoveKey) -> SmallMap_efe5_iterator {
        let compare = rt::room!(equal_to_MoveKey);
        if Self::UsingFullMap(this) {
            return SmallMap_efe5_iterator::new(map_MoveKey_usize_5ca7::find(
                Self::map(this) as *mut map_MoveKey_usize_5ca7,
                key,
            ));
        }
        for i in 0..(*this).size_ {
            if compare.call(&raw const (*(&raw mut (*this).array_ as *mut pair_const_MoveKey_usize).add(i)).first, key)
            {
                return SmallMap_efe5_iterator::new_pair_const_MoveKey_usize_ptr(
                    (&raw mut (*this).array_ as *mut pair_const_MoveKey_usize).add(i),
                );
            }
        }
        SmallMap_efe5_iterator::new_pair_const_MoveKey_usize_ptr(
            (&raw mut (*this).array_ as *mut pair_const_MoveKey_usize).add((*this).size_),
        )
    }
}

impl SmallMap_aef9 {
    #[inline]
    pub unsafe fn find(this: *mut Self, key: *const *mut TopLevelLiveRange) -> SmallMap_aef9_iterator {
        let compare = rt::room!(equal_to_TopLevelLiveRange_ptr);
        if Self::UsingFullMap(this) {
            return SmallMap_aef9_iterator::new___map_iterator_148e_ref(map_0822::find(
                Self::map(this) as *mut map_0822,
                key,
            ));
        }
        for i in 0..(*this).size_ {
            if compare.call((*((*this).array_() as *mut pair_d755).add(i)).first, *key) {
                return SmallMap_aef9_iterator::new(((*this).array_() as *mut pair_d755).add(i));
            }
        }
        SmallMap_aef9_iterator::new(((*this).array_() as *mut pair_d755).add((*this).size_))
    }
}

impl SmallMap_4241 {
    #[inline]
    pub unsafe fn find(this: *mut Self, key: *const *mut TopLevelLiveRange) -> SmallMap_4241_iterator {
        let compare = rt::room!(equal_to_TopLevelLiveRange_ptr);
        if Self::UsingFullMap(this) {
            return SmallMap_4241_iterator::new(map_44a7::find(Self::map(this) as *mut map_44a7, key));
        }
        for i in 0..(*this).size_ {
            if compare.call((*((*this).array_() as *mut pair_const_TopLevelLiveRange_ptr_i32).add(i)).first, *key) {
                return SmallMap_4241_iterator::new_pair_const_TopLevelLiveRange_ptr_i32_ptr(
                    ((*this).array_() as *mut pair_const_TopLevelLiveRange_ptr_i32).add(i),
                );
            }
        }
        SmallMap_4241_iterator::new_pair_const_TopLevelLiveRange_ptr_i32_ptr(
            ((*this).array_() as *mut pair_const_TopLevelLiveRange_ptr_i32).add((*this).size_),
        )
    }
}

impl SmallMap_bc8d {
    // Invalidates iterators.
    #[inline]
    pub unsafe fn op_index(this: *mut Self, key: *const string) -> *mut unique_ptr_Calendar {
        let compare = rt::room!(equal_to_string);
        if Self::UsingFullMap(this) {
            return map_string_unique_ptr_Calendar::op_index((*this).map_(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index: usize = i.wrapping_sub(1);
            if compare.__Cr_call_string_ref_string_ref_const_d583a(
                &raw const (*(&raw mut (*this).array_ as *mut pair_const_string_unique_ptr_Calendar).add(index)).first,
                key,
            ) {
                return &raw mut (*(&raw mut (*this).array_ as *mut pair_const_string_unique_ptr_Calendar).add(index))
                    .second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 9 {
            Self::ConvertToRealMap(this);
            return map_string_unique_ptr_Calendar::op_index((*this).map_(), key);
        }
        {
            rt::temp!(t_2, unique_ptr_Calendar);
            let p_1 = (&raw mut (*this).array_ as *mut pair_const_string_unique_ptr_Calendar).add((*this).size_);
            *t_2.p() = unique_ptr_Calendar::new_default_delete_Calendar_0();
            pair_const_string_unique_ptr_Calendar::ctor_string_ref_unique_ptr_Calendar_0(p_1, key, t_2.live());
            p_1
        };
        let v_3 = (*this).size_;
        (*this).size_ = v_3.wrapping_add(1);
        &raw mut (*(&raw mut (*this).array_ as *mut pair_const_string_unique_ptr_Calendar).add(v_3)).second
    }
}

impl SmallMap_abde {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, key: *const string) -> *mut unique_ptr_DateTimePatternGenerator {
        let compare = rt::room!(equal_to_string);
        if Self::UsingFullMap(this) {
            return map_string_41f4::op_index((*this).map_(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index: usize = i.wrapping_sub(1);
            if compare.__Cr_call_string_ref_string_ref_const_d583a(
                &raw const (*(&raw mut (*this).array_ as *mut pair_const_string_d470).add(index)).first,
                key,
            ) {
                return &raw mut (*(&raw mut (*this).array_ as *mut pair_const_string_d470).add(index)).second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 9 {
            Self::ConvertToRealMap(this);
            return map_string_41f4::op_index((*this).map_(), key);
        }
        {
            rt::temp!(t_2, unique_ptr_DateTimePatternGenerator);
            let p_1 = (&raw mut (*this).array_ as *mut pair_const_string_d470).add((*this).size_);
            *t_2.p() = unique_ptr_DateTimePatternGenerator::new_fdb2();
            pair_const_string_d470::ctor_string_ref_9e7d(p_1, key, t_2.live());
            p_1
        };
        let v_3 = (*this).size_;
        (*this).size_ = v_3.wrapping_add(1);
        &raw mut (*(&raw mut (*this).array_ as *mut pair_const_string_d470).add(v_3)).second
    }
}

impl SmallMap_6129 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, key: *const string) -> *mut unique_ptr_SimpleDateFormat {
        let compare = rt::room!(equal_to_string);
        if Self::UsingFullMap(this) {
            return map_string_7210::op_index((*this).map_(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index: usize = i.wrapping_sub(1);
            if compare.__Cr_call_string_ref_string_ref_const_d583a(
                &raw const (*(&raw mut (*this).array_ as *mut pair_const_string_efc8).add(index)).first,
                key,
            ) {
                return &raw mut (*(&raw mut (*this).array_ as *mut pair_const_string_efc8).add(index)).second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 9 {
            Self::ConvertToRealMap(this);
            return map_string_7210::op_index((*this).map_(), key);
        }
        {
            rt::temp!(t_2, unique_ptr_SimpleDateFormat);
            let p_1 = (&raw mut (*this).array_ as *mut pair_const_string_efc8).add((*this).size_);
            *t_2.p() = unique_ptr_SimpleDateFormat::new_de28();
            pair_const_string_efc8::ctor_string_ref_2619(p_1, key, t_2.live());
            p_1
        };
        let v_3 = (*this).size_;
        (*this).size_ = v_3.wrapping_add(1);
        &raw mut (*(&raw mut (*this).array_ as *mut pair_const_string_efc8).add(v_3)).second
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, key: *const OpIndex) -> *mut OpIndex {
        let mut compare = rt::room!(select_equal_key_map_OpIndex_OpIndex_0_equal_key);
        if Self::UsingFullMap(this) {
            return map_OpIndex_OpIndex::op_index((*this).map_(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index: usize = i.wrapping_sub(1);
            if select_equal_key_map_OpIndex_OpIndex_0_equal_key::call(
                &raw mut compare,
                (*(&raw mut (*this).array_ as *mut pair_const_OpIndex_OpIndex).add(index)).first,
                *key,
            ) {
                return &raw mut (*(&raw mut (*this).array_ as *mut pair_const_OpIndex_OpIndex).add(index)).second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 4 {
            Self::ConvertToRealMap(this);
            return map_OpIndex_OpIndex::op_index((*this).map_(), key);
        }
        rt::new_at(
            (&raw mut (*this).array_ as *mut pair_const_OpIndex_OpIndex).add((*this).size_),
            pair_const_OpIndex_OpIndex::new_OpIndex_ref_OpIndex_0(*key, OpIndex::new()),
        );
        let v_2 = (*this).size_;
        (*this).size_ = v_2.wrapping_add(1);
        &raw mut (*(&raw mut (*this).array_ as *mut pair_const_OpIndex_OpIndex).add(v_2)).second
    }
}

impl SmallMap_7063 {
    // Invalidates iterators.
    #[inline]
    pub unsafe fn insert(
        this: *mut Self,
        x: *const pair_const_Isolate_ptr_HeadAndTail,
    ) -> __Cr_pair_iterator_bool_7f9b3 {
        let mut compare = rt::room!(select_equal_key_map_Isolate_ptr_HeadAndTail_0_equal_key);
        if Self::UsingFullMap(this) {
            let ret_ = map_Isolate_ptr_HeadAndTail::__Cr_insert_pair_const_Isolate_ptr_HeadAndTail_ref_b7616(
                (*this).map_(),
                x,
            );
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_ad114(
                SmallMap_7063_iterator::new(ret_.first),
                ret_.second,
            );
        }
        for i in 0..(*this).size_ {
            if select_equal_key_map_Isolate_ptr_HeadAndTail_0_equal_key::call(
                &raw mut compare,
                (*(&raw mut (*this).array_ as *mut pair_const_Isolate_ptr_HeadAndTail).add(i)).first,
                (*x).first,
            ) {
                return __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_d39d5(
                    SmallMap_7063_iterator::new_pair_const_Isolate_ptr_HeadAndTail_ptr(
                        (&raw mut (*this).array_ as *mut pair_const_Isolate_ptr_HeadAndTail).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size_ == 4 {
            Self::ConvertToRealMap(this);
            let ret_ = map_Isolate_ptr_HeadAndTail::__Cr_insert_pair_const_Isolate_ptr_HeadAndTail_ref_b7616(
                (*this).map_(),
                x,
            );
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_ad114(
                SmallMap_7063_iterator::new(ret_.first),
                ret_.second,
            );
        }
        rt::new_at((&raw mut (*this).array_ as *mut pair_const_Isolate_ptr_HeadAndTail).add((*this).size_), *x);
        let v_2 = (*this).size_;
        (*this).size_ = v_2.wrapping_add(1);
        __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_d39d5(
            SmallMap_7063_iterator::new_pair_const_Isolate_ptr_HeadAndTail_ptr(
                (&raw mut (*this).array_ as *mut pair_const_Isolate_ptr_HeadAndTail).add(v_2),
            ),
            true,
        )
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key {
    #[inline]
    pub unsafe fn insert(this: *mut Self, x: *const pair_const_OpIndex_OpIndex) -> __Cr_pair_iterator_bool_9193a {
        let mut compare = rt::room!(select_equal_key_map_OpIndex_OpIndex_0_equal_key);
        if Self::UsingFullMap(this) {
            let ret_ = map_OpIndex_OpIndex::__Cr_insert_pair_const_OpIndex_OpIndex_ref_7512b((*this).map_(), x);
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_08e44(
                SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator::new(ret_.first),
                ret_.second,
            );
        }
        for i in 0..(*this).size_ {
            if select_equal_key_map_OpIndex_OpIndex_0_equal_key::call(
                &raw mut compare,
                (*(&raw mut (*this).array_ as *mut pair_const_OpIndex_OpIndex).add(i)).first,
                (*x).first,
            ) {
                return __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_53101(
                    SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator::new_pair_const_OpIndex_OpIndex_ptr(
                        (&raw mut (*this).array_ as *mut pair_const_OpIndex_OpIndex).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size_ == 4 {
            Self::ConvertToRealMap(this);
            let ret_ = map_OpIndex_OpIndex::__Cr_insert_pair_const_OpIndex_OpIndex_ref_7512b((*this).map_(), x);
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_08e44(
                SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator::new(ret_.first),
                ret_.second,
            );
        }
        rt::new_at((&raw mut (*this).array_ as *mut pair_const_OpIndex_OpIndex).add((*this).size_), *x);
        let v_2 = (*this).size_;
        (*this).size_ = v_2.wrapping_add(1);
        __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_53101(
            SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator::new_pair_const_OpIndex_OpIndex_ptr(
                (&raw mut (*this).array_ as *mut pair_const_OpIndex_OpIndex).add(v_2),
            ),
            true,
        )
    }
}

impl SmallMap_e939 {
    #[inline]
    pub unsafe fn insert(this: *mut Self, x: *const pair_const_void_ptr_HeadAndTail) -> __Cr_pair_iterator_bool_a2dd1 {
        let mut compare = rt::room!(select_equal_key_map_void_ptr_HeadAndTail_0_equal_key);
        if Self::UsingFullMap(this) {
            let ret_ =
                map_void_ptr_HeadAndTail::__Cr_insert_pair_const_void_ptr_HeadAndTail_ref_650a3((*this).map_(), x);
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_a4bac(
                SmallMap_e939_iterator::new(ret_.first),
                ret_.second,
            );
        }
        for i in 0..(*this).size_ {
            if select_equal_key_map_void_ptr_HeadAndTail_0_equal_key::call(
                &raw mut compare,
                (*(&raw mut (*this).array_ as *mut pair_const_void_ptr_HeadAndTail).add(i)).first,
                (*x).first,
            ) {
                return __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_ece64(
                    SmallMap_e939_iterator::new_pair_const_void_ptr_HeadAndTail_ptr(
                        (&raw mut (*this).array_ as *mut pair_const_void_ptr_HeadAndTail).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size_ == 16 {
            Self::ConvertToRealMap(this);
            let ret_ =
                map_void_ptr_HeadAndTail::__Cr_insert_pair_const_void_ptr_HeadAndTail_ref_650a3((*this).map_(), x);
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_a4bac(
                SmallMap_e939_iterator::new(ret_.first),
                ret_.second,
            );
        }
        rt::new_at((&raw mut (*this).array_ as *mut pair_const_void_ptr_HeadAndTail).add((*this).size_), *x);
        let v_2 = (*this).size_;
        (*this).size_ = v_2.wrapping_add(1);
        __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_ece64(
            SmallMap_e939_iterator::new_pair_const_void_ptr_HeadAndTail_ptr(
                (&raw mut (*this).array_ as *mut pair_const_void_ptr_HeadAndTail).add(v_2),
            ),
            true,
        )
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key {
    // Invalidates iterators.
    #[inline]
    pub unsafe fn insert_iterator(
        this: *mut Self,
        mut f: SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator,
        l: SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator,
    ) {
        while !SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator::op_eq(&raw const f, l) {
            Self::insert(this, SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator::op_deref(&raw const f));
            SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator::op_inc(&raw mut f);
        }
    }
}

impl SmallMap_c691 {
    // Invalidates iterators.
    #[inline]
    pub unsafe fn emplace_MoveKey_ref_Dummy(
        this: *mut Self,
        args: *mut MoveKey,
        args_2: *mut MoveOptimizer_MigrateMoves_Dummy,
    ) -> __Cr_pair_iterator_bool_bf1ba {
        let compare = rt::room!(equal_to_MoveKey);
        if Self::UsingFullMap(this) {
            let ret_ = map_MoveKey_Dummy_d057::emplace_MoveKey_ref_Dummy(
                (*this).map_() as *mut map_MoveKey_Dummy_d057,
                args,
                args_2,
            );
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_6b05a(
                SmallMap_c691_iterator::new(ret_.first),
                ret_.second,
            );
        }
        let mut x = pair_const_MoveKey_Dummy::new_MoveKey_ref_Dummy_0(*args, *args_2);
        for i in 0..(*this).size_ {
            if compare.call(
                &raw const (*((*this).array_() as *mut pair_const_MoveKey_Dummy).add(i)).first,
                &raw const x.first,
            ) {
                return __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_e3fcc(
                    SmallMap_c691_iterator::new_pair_const_MoveKey_Dummy_ptr(
                        ((*this).array_() as *mut pair_const_MoveKey_Dummy).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size_ == 16 {
            Self::ConvertToRealMap(this);
            let ret_ = map_MoveKey_Dummy_d057::emplace_pair_const_MoveKey_Dummy(
                (*this).map_() as *mut map_MoveKey_Dummy_d057,
                &raw mut x,
            );
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_6b05a(
                SmallMap_c691_iterator::new(ret_.first),
                ret_.second,
            );
        }
        rt::new_at(((*this).array_() as *mut pair_const_MoveKey_Dummy).add((*this).size_), x);
        __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_e3fcc(
            SmallMap_c691_iterator::new_pair_const_MoveKey_Dummy_ptr(
                ((*this).array_() as *mut pair_const_MoveKey_Dummy).add({
                    let v_2 = (*this).size_;
                    (*this).size_ = v_2.wrapping_add(1);
                    v_2
                }),
            ),
            true,
        )
    }
}

impl SmallMap_efe5 {
    #[inline]
    pub unsafe fn emplace_MoveKey_ref_i32(
        this: *mut Self,
        args: *mut MoveKey,
        args_2: *mut i32,
    ) -> __Cr_pair_iterator_bool_350ee {
        let compare = rt::room!(equal_to_MoveKey);
        if Self::UsingFullMap(this) {
            let ret_ = map_MoveKey_usize_5ca7::emplace_MoveKey_ref_i32(
                (*this).map_() as *mut map_MoveKey_usize_5ca7,
                args,
                args_2,
            );
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_9b347(
                SmallMap_efe5_iterator::new(ret_.first),
                ret_.second,
            );
        }
        let mut x = pair_const_MoveKey_usize::new_MoveKey_ref_i32_0(*args, *args_2);
        for i in 0..(*this).size_ {
            if compare.call(
                &raw const (*(&raw mut (*this).array_ as *mut pair_const_MoveKey_usize).add(i)).first,
                &raw const x.first,
            ) {
                return __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_f1a02(
                    SmallMap_efe5_iterator::new_pair_const_MoveKey_usize_ptr(
                        (&raw mut (*this).array_ as *mut pair_const_MoveKey_usize).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size_ == 16 {
            Self::ConvertToRealMap(this);
            let ret_ = map_MoveKey_usize_5ca7::emplace_pair_const_MoveKey_usize(
                (*this).map_() as *mut map_MoveKey_usize_5ca7,
                &raw mut x,
            );
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_9b347(
                SmallMap_efe5_iterator::new(ret_.first),
                ret_.second,
            );
        }
        rt::new_at((&raw mut (*this).array_ as *mut pair_const_MoveKey_usize).add((*this).size_), x);
        let v_2 = (*this).size_;
        (*this).size_ = v_2.wrapping_add(1);
        __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_f1a02(
            SmallMap_efe5_iterator::new_pair_const_MoveKey_usize_ptr(
                (&raw mut (*this).array_ as *mut pair_const_MoveKey_usize).add(v_2),
            ),
            true,
        )
    }
}

impl SmallMap_aef9 {
    #[inline]
    pub unsafe fn emplace_TopLevelLiveRange_ptr_ref_Dummy(
        this: *mut Self,
        args: *mut *mut TopLevelLiveRange,
        args_2: *mut LinearScanAllocator_ChooseOneOfTwoPredecessorStates_Dummy,
    ) -> __Cr_pair_iterator_bool_037f2 {
        let compare = rt::room!(equal_to_TopLevelLiveRange_ptr);
        if Self::UsingFullMap(this) {
            let ret_ = map_0822::emplace_TopLevelLiveRange_ptr_ref_Dummy((*this).map_() as *mut map_0822, args, args_2);
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_b6ac8(
                SmallMap_aef9_iterator::new___map_iterator_148e_ref(ret_.first),
                ret_.second,
            );
        }
        let mut x = pair_d755::new_2dbc(*args, *args_2);
        for i in 0..(*this).size_ {
            if compare.call((*((*this).array_() as *mut pair_d755).add(i)).first, x.first) {
                return __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_8904d(
                    SmallMap_aef9_iterator::new(((*this).array_() as *mut pair_d755).add(i)),
                    false,
                );
            }
        }
        if (*this).size_ == 16 {
            Self::ConvertToRealMap(this);
            let ret_ = map_0822::emplace_8e49((*this).map_() as *mut map_0822, &raw mut x);
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_b6ac8(
                SmallMap_aef9_iterator::new___map_iterator_148e_ref(ret_.first),
                ret_.second,
            );
        }
        rt::new_at(((*this).array_() as *mut pair_d755).add((*this).size_), x);
        __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_8904d(
            SmallMap_aef9_iterator::new(((*this).array_() as *mut pair_d755).add({
                let v_2 = (*this).size_;
                (*this).size_ = v_2.wrapping_add(1);
                v_2
            })),
            true,
        )
    }
}

impl SmallMap_4241 {
    #[inline]
    pub unsafe fn emplace_TopLevelLiveRange_ptr_i32(
        this: *mut Self,
        args: *mut *mut TopLevelLiveRange,
        args_2: *mut i32,
    ) -> __Cr_pair_iterator_bool_bf757 {
        let compare = rt::room!(equal_to_TopLevelLiveRange_ptr);
        if Self::UsingFullMap(this) {
            let ret_ = map_44a7::emplace_TopLevelLiveRange_ptr_i32((*this).map_() as *mut map_44a7, args, args_2);
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_b93a4(
                SmallMap_4241_iterator::new(ret_.first),
                ret_.second,
            );
        }
        let mut x = pair_const_TopLevelLiveRange_ptr_i32::new_TopLevelLiveRange_ptr_i32_0(*args, *args_2);
        for i in 0..(*this).size_ {
            if compare.call((*((*this).array_() as *mut pair_const_TopLevelLiveRange_ptr_i32).add(i)).first, x.first) {
                return __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_b796e(
                    SmallMap_4241_iterator::new_pair_const_TopLevelLiveRange_ptr_i32_ptr(
                        ((*this).array_() as *mut pair_const_TopLevelLiveRange_ptr_i32).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size_ == 16 {
            Self::ConvertToRealMap(this);
            let ret_ = map_44a7::emplace_68d2((*this).map_() as *mut map_44a7, &raw mut x);
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_b93a4(
                SmallMap_4241_iterator::new(ret_.first),
                ret_.second,
            );
        }
        rt::new_at(((*this).array_() as *mut pair_const_TopLevelLiveRange_ptr_i32).add((*this).size_), x);
        __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_b796e(
            SmallMap_4241_iterator::new_pair_const_TopLevelLiveRange_ptr_i32_ptr(
                ((*this).array_() as *mut pair_const_TopLevelLiveRange_ptr_i32).add({
                    let v_2 = (*this).size_;
                    (*this).size_ = v_2.wrapping_add(1);
                    v_2
                }),
            ),
            true,
        )
    }

    #[inline]
    pub unsafe fn emplace_f1a1(
        this: *mut Self,
        args: *const *mut TopLevelLiveRange,
        args_2: *mut i32,
    ) -> __Cr_pair_iterator_bool_bf757 {
        let compare = rt::room!(equal_to_TopLevelLiveRange_ptr);
        if Self::UsingFullMap(this) {
            let ret_ = map_44a7::emplace_9c50((*this).map_() as *mut map_44a7, args, args_2);
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_b93a4(
                SmallMap_4241_iterator::new(ret_.first),
                ret_.second,
            );
        }
        let mut x = pair_const_TopLevelLiveRange_ptr_i32::new_0c3c(*args, *args_2);
        for i in 0..(*this).size_ {
            if compare.call((*((*this).array_() as *mut pair_const_TopLevelLiveRange_ptr_i32).add(i)).first, x.first) {
                return __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_b796e(
                    SmallMap_4241_iterator::new_pair_const_TopLevelLiveRange_ptr_i32_ptr(
                        ((*this).array_() as *mut pair_const_TopLevelLiveRange_ptr_i32).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size_ == 16 {
            Self::ConvertToRealMap(this);
            let ret_ = map_44a7::emplace_68d2((*this).map_() as *mut map_44a7, &raw mut x);
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_b93a4(
                SmallMap_4241_iterator::new(ret_.first),
                ret_.second,
            );
        }
        rt::new_at(((*this).array_() as *mut pair_const_TopLevelLiveRange_ptr_i32).add((*this).size_), x);
        __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_b796e(
            SmallMap_4241_iterator::new_pair_const_TopLevelLiveRange_ptr_i32_ptr(
                ((*this).array_() as *mut pair_const_TopLevelLiveRange_ptr_i32).add({
                    let v_2 = (*this).size_;
                    (*this).size_ = v_2.wrapping_add(1);
                    v_2
                }),
            ),
            true,
        )
    }
}

impl SmallMap_b8ea {
    // Invalidates iterators.
    #[inline]
    pub unsafe fn try_emplace_i32(
        this: *mut Self,
        key: *const *mut TopLevelLiveRange,
        args: *mut i32,
    ) -> __Cr_pair_iterator_bool_26206 {
        let compare = rt::room!(equal_to_TopLevelLiveRange_ptr);
        if Self::UsingFullMap(this) {
            let ret_ = map_2ef9::try_emplace_i32((*this).map_() as *mut map_2ef9, key, args);
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_d493f(
                SmallMap_b8ea_iterator::new(ret_.first),
                ret_.second,
            );
        }
        for i in 0..(*this).size_ {
            if compare
                .call((*(&raw mut (*this).array_ as *mut pair_const_TopLevelLiveRange_ptr_Vote).add(i)).first, *key)
            {
                return __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_f1871(
                    SmallMap_b8ea_iterator::new_pair_const_TopLevelLiveRange_ptr_Vote_ptr(
                        (&raw mut (*this).array_ as *mut pair_const_TopLevelLiveRange_ptr_Vote).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size_ == 16 {
            Self::ConvertToRealMap(this);
            let ret_ = map_2ef9::try_emplace_i32((*this).map_() as *mut map_2ef9, key, args);
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_d493f(
                SmallMap_b8ea_iterator::new(ret_.first),
                ret_.second,
            );
        }
        let p_1 = (&raw mut (*this).array_ as *mut pair_const_TopLevelLiveRange_ptr_Vote).add((*this).size_);
        pair_const_TopLevelLiveRange_ptr_Vote::ctor_TopLevelLiveRange_ptr_ref_i32_0(p_1, *key, *args);
        p_1;
        let v_2 = (*this).size_;
        (*this).size_ = v_2.wrapping_add(1);
        __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_f1871(
            SmallMap_b8ea_iterator::new_pair_const_TopLevelLiveRange_ptr_Vote_ptr(
                (&raw mut (*this).array_ as *mut pair_const_TopLevelLiveRange_ptr_Vote).add(v_2),
            ),
            true,
        )
    }
}

impl SmallMap_7063 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> SmallMap_7063_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_7063_iterator::new(map_Isolate_ptr_HeadAndTail::begin((*this).map_()))
        } else {
            SmallMap_7063_iterator::new_pair_const_Isolate_ptr_HeadAndTail_ptr(
                &raw mut (*this).array_ as *mut pair_const_Isolate_ptr_HeadAndTail,
            )
        }
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator::new(map_OpIndex_OpIndex::begin((*this).map_()))
        } else {
            SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator::new_pair_const_OpIndex_OpIndex_ptr(
                &raw mut (*this).array_ as *mut pair_const_OpIndex_OpIndex,
            )
        }
    }
}

impl SmallMap_e939 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> SmallMap_e939_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_e939_iterator::new(map_void_ptr_HeadAndTail::begin((*this).map_()))
        } else {
            SmallMap_e939_iterator::new_pair_const_void_ptr_HeadAndTail_ptr(
                &raw mut (*this).array_ as *mut pair_const_void_ptr_HeadAndTail,
            )
        }
    }
}

impl SmallMap_c691 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> SmallMap_c691_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_c691_iterator::new(map_MoveKey_Dummy_d057::begin((*this).map_() as *mut map_MoveKey_Dummy_d057))
        } else {
            SmallMap_c691_iterator::new_pair_const_MoveKey_Dummy_ptr((*this).array_() as *mut pair_const_MoveKey_Dummy)
        }
    }
}

impl SmallMap_efe5 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> SmallMap_efe5_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_efe5_iterator::new(map_MoveKey_usize_5ca7::begin((*this).map_() as *mut map_MoveKey_usize_5ca7))
        } else {
            SmallMap_efe5_iterator::new_pair_const_MoveKey_usize_ptr(
                &raw mut (*this).array_ as *mut pair_const_MoveKey_usize,
            )
        }
    }
}

impl SmallMap_aef9 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> SmallMap_aef9_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_aef9_iterator::new___map_iterator_148e_ref(map_0822::begin((*this).map_() as *mut map_0822))
        } else {
            SmallMap_aef9_iterator::new((*this).array_() as *mut pair_d755)
        }
    }
}

impl SmallMap_b8ea {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> SmallMap_b8ea_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_b8ea_iterator::new(map_2ef9::begin((*this).map_() as *mut map_2ef9))
        } else {
            SmallMap_b8ea_iterator::new_pair_const_TopLevelLiveRange_ptr_Vote_ptr(
                &raw mut (*this).array_ as *mut pair_const_TopLevelLiveRange_ptr_Vote,
            )
        }
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator::new(map_OpIndex_OpIndex::begin_const(
                (*this).map_(),
            ))
        } else {
            SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator::new_pair_const_OpIndex_OpIndex_ptr(
                &raw const (*this).array_ as *const pair_const_OpIndex_OpIndex,
            )
        }
    }
}

impl SmallMap_4241 {
    #[inline]
    pub unsafe fn begin(this: *const Self) -> SmallMap_4241_const_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_4241_const_iterator::new(map_44a7::begin((*this).map_() as *const map_44a7))
        } else {
            SmallMap_4241_const_iterator::new_pair_const_TopLevelLiveRange_ptr_i32_ptr(
                (*this).array_() as *const pair_const_TopLevelLiveRange_ptr_i32
            )
        }
    }
}

impl SmallMap_bc8d {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> SmallMap_bc8d_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_bc8d_iterator::new(map_string_unique_ptr_Calendar::end((*this).map_()))
        } else {
            SmallMap_bc8d_iterator::new_pair_const_string_unique_ptr_Calendar_ptr(
                (&raw mut (*this).array_ as *mut pair_const_string_unique_ptr_Calendar).add((*this).size_),
            )
        }
    }
}

impl SmallMap_abde {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> SmallMap_abde_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_abde_iterator::new(map_string_41f4::end((*this).map_()))
        } else {
            SmallMap_abde_iterator::new_pair_const_string_d470_ptr(
                (&raw mut (*this).array_ as *mut pair_const_string_d470).add((*this).size_),
            )
        }
    }
}

impl SmallMap_6129 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> SmallMap_6129_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_6129_iterator::new(map_string_7210::end((*this).map_()))
        } else {
            SmallMap_6129_iterator::new_pair_const_string_efc8_ptr(
                (&raw mut (*this).array_ as *mut pair_const_string_efc8).add((*this).size_),
            )
        }
    }
}

impl SmallMap_7063 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> SmallMap_7063_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_7063_iterator::new(map_Isolate_ptr_HeadAndTail::end((*this).map_()))
        } else {
            SmallMap_7063_iterator::new_pair_const_Isolate_ptr_HeadAndTail_ptr(
                (&raw mut (*this).array_ as *mut pair_const_Isolate_ptr_HeadAndTail).add((*this).size_),
            )
        }
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator::new(map_OpIndex_OpIndex::end((*this).map_()))
        } else {
            SmallMap_map_OpIndex_OpIndex_4_equal_key_iterator::new_pair_const_OpIndex_OpIndex_ptr(
                (&raw mut (*this).array_ as *mut pair_const_OpIndex_OpIndex).add((*this).size_),
            )
        }
    }
}

impl SmallMap_e939 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> SmallMap_e939_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_e939_iterator::new(map_void_ptr_HeadAndTail::end((*this).map_()))
        } else {
            SmallMap_e939_iterator::new_pair_const_void_ptr_HeadAndTail_ptr(
                (&raw mut (*this).array_ as *mut pair_const_void_ptr_HeadAndTail).add((*this).size_),
            )
        }
    }
}

impl SmallMap_c691 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> SmallMap_c691_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_c691_iterator::new(map_MoveKey_Dummy_d057::end((*this).map_() as *mut map_MoveKey_Dummy_d057))
        } else {
            SmallMap_c691_iterator::new_pair_const_MoveKey_Dummy_ptr(
                ((*this).array_() as *mut pair_const_MoveKey_Dummy).add((*this).size_),
            )
        }
    }
}

impl SmallMap_efe5 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> SmallMap_efe5_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_efe5_iterator::new(map_MoveKey_usize_5ca7::end((*this).map_() as *mut map_MoveKey_usize_5ca7))
        } else {
            SmallMap_efe5_iterator::new_pair_const_MoveKey_usize_ptr(
                (&raw mut (*this).array_ as *mut pair_const_MoveKey_usize).add((*this).size_),
            )
        }
    }
}

impl SmallMap_aef9 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> SmallMap_aef9_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_aef9_iterator::new___map_iterator_148e_ref(map_0822::end((*this).map_() as *mut map_0822))
        } else {
            SmallMap_aef9_iterator::new(((*this).array_() as *mut pair_d755).add((*this).size_))
        }
    }
}

impl SmallMap_b8ea {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> SmallMap_b8ea_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_b8ea_iterator::new(map_2ef9::end((*this).map_() as *mut map_2ef9))
        } else {
            SmallMap_b8ea_iterator::new_pair_const_TopLevelLiveRange_ptr_Vote_ptr(
                (&raw mut (*this).array_ as *mut pair_const_TopLevelLiveRange_ptr_Vote).add((*this).size_),
            )
        }
    }
}

impl SmallMap_4241 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> SmallMap_4241_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_4241_iterator::new(map_44a7::end((*this).map_() as *mut map_44a7))
        } else {
            SmallMap_4241_iterator::new_pair_const_TopLevelLiveRange_ptr_i32_ptr(
                ((*this).array_() as *mut pair_const_TopLevelLiveRange_ptr_i32).add((*this).size_),
            )
        }
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator::new(map_OpIndex_OpIndex::end_const((*this).map_()))
        } else {
            SmallMap_map_OpIndex_OpIndex_4_equal_key_const_iterator::new_pair_const_OpIndex_OpIndex_ptr(
                (&raw const (*this).array_ as *const pair_const_OpIndex_OpIndex).add((*this).size_),
            )
        }
    }
}

impl SmallMap_4241 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> SmallMap_4241_const_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_4241_const_iterator::new(map_44a7::end_const((*this).map_() as *const map_44a7))
        } else {
            SmallMap_4241_const_iterator::new_pair_const_TopLevelLiveRange_ptr_i32_ptr(
                ((*this).array_() as *const pair_const_TopLevelLiveRange_ptr_i32).add((*this).size_),
            )
        }
    }
}

impl SmallMap_bc8d {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        if Self::UsingFullMap(this) {
            map_string_unique_ptr_Calendar::dtor((*this).map_());
        } else {
            let mut i: usize = 0;
            while i < (*this).size_ {
                pair_const_string_unique_ptr_Calendar::dtor(
                    (&raw mut (*this).array_ as *mut pair_const_string_unique_ptr_Calendar).add(i),
                );
                i = i.wrapping_add(1);
            }
        }
        (*this).size_ = 0;
    }
}

impl SmallMap_abde {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        if Self::UsingFullMap(this) {
            map_string_41f4::dtor((*this).map_());
        } else {
            let mut i: usize = 0;
            while i < (*this).size_ {
                pair_const_string_d470::dtor((&raw mut (*this).array_ as *mut pair_const_string_d470).add(i));
                i = i.wrapping_add(1);
            }
        }
        (*this).size_ = 0;
    }
}

impl SmallMap_6129 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        if Self::UsingFullMap(this) {
            map_string_7210::dtor((*this).map_());
        } else {
            let mut i: usize = 0;
            while i < (*this).size_ {
                pair_const_string_efc8::dtor((&raw mut (*this).array_ as *mut pair_const_string_efc8).add(i));
                i = i.wrapping_add(1);
            }
        }
        (*this).size_ = 0;
    }
}

impl SmallMap_7063 {
    // Invalidates iterators. Returns iterator following the last removed element.
    #[inline]
    pub unsafe fn erase(this: *mut Self, position: *const SmallMap_7063_iterator) -> SmallMap_7063_iterator {
        if Self::UsingFullMap(this) {
            return SmallMap_7063_iterator::new(map_Isolate_ptr_HeadAndTail::erase(
                (*this).map_(),
                (*position).map_iter_,
            ));
        }
        let i =
            rt::ptr_diff((*position).array_iter_, &raw mut (*this).array_ as *const pair_const_Isolate_ptr_HeadAndTail)
                as usize;
        let _cmp = CmpLEImpl_usize_usize(i, (*this).size_);
        rt::check!(_cmp, V8_Fatal, c"i <= size_");
        (*this).size_ = (*this).size_.wrapping_sub(1);
        if i != (*this).size_ {
            rt::new_at(
                (&raw mut (*this).array_ as *mut pair_const_Isolate_ptr_HeadAndTail).add(i),
                *(&raw mut (*this).array_ as *mut pair_const_Isolate_ptr_HeadAndTail).add((*this).size_),
            );
            return SmallMap_7063_iterator::new_pair_const_Isolate_ptr_HeadAndTail_ptr(
                (&raw mut (*this).array_ as *mut pair_const_Isolate_ptr_HeadAndTail).add(i),
            );
        }
        Self::end(this)
    }
}

impl SmallMap_e939 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, position: *const SmallMap_e939_iterator) -> SmallMap_e939_iterator {
        if Self::UsingFullMap(this) {
            return SmallMap_e939_iterator::new(map_void_ptr_HeadAndTail::erase((*this).map_(), (*position).map_iter_));
        }
        let i = rt::ptr_diff((*position).array_iter_, &raw mut (*this).array_ as *const pair_const_void_ptr_HeadAndTail)
            as usize;
        let _cmp = CmpLEImpl_usize_usize(i, (*this).size_);
        rt::check!(_cmp, V8_Fatal, c"i <= size_");
        (*this).size_ = (*this).size_.wrapping_sub(1);
        if i != (*this).size_ {
            rt::new_at(
                (&raw mut (*this).array_ as *mut pair_const_void_ptr_HeadAndTail).add(i),
                *(&raw mut (*this).array_ as *mut pair_const_void_ptr_HeadAndTail).add((*this).size_),
            );
            return SmallMap_e939_iterator::new_pair_const_void_ptr_HeadAndTail_ptr(
                (&raw mut (*this).array_ as *mut pair_const_void_ptr_HeadAndTail).add(i),
            );
        }
        Self::end(this)
    }
}

impl SmallMap_c691 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, position: *const SmallMap_c691_iterator) -> SmallMap_c691_iterator {
        if Self::UsingFullMap(this) {
            return SmallMap_c691_iterator::new(map_MoveKey_Dummy_d057::erase(
                (*this).map_() as *mut map_MoveKey_Dummy_d057,
                (*position).map_iter_,
            ));
        }
        let i = rt::ptr_diff((*position).array_iter_, (*this).array_() as *const pair_const_MoveKey_Dummy) as usize;
        let _cmp = CmpLEImpl_usize_usize(i, (*this).size_);
        rt::check!(_cmp, V8_Fatal, c"i <= size_");
        (*this).size_ = (*this).size_.wrapping_sub(1);
        if i != (*this).size_ {
            rt::new_at(
                ((*this).array_() as *mut pair_const_MoveKey_Dummy).add(i),
                *((*this).array_() as *mut pair_const_MoveKey_Dummy).add((*this).size_),
            );
            return SmallMap_c691_iterator::new_pair_const_MoveKey_Dummy_ptr(
                ((*this).array_() as *mut pair_const_MoveKey_Dummy).add(i),
            );
        }
        Self::end(this)
    }
}

impl SmallMap_efe5 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, position: *const SmallMap_efe5_iterator) -> SmallMap_efe5_iterator {
        if Self::UsingFullMap(this) {
            return SmallMap_efe5_iterator::new(map_MoveKey_usize_5ca7::erase(
                (*this).map_() as *mut map_MoveKey_usize_5ca7,
                (*position).map_iter_,
            ));
        }
        let i =
            rt::ptr_diff((*position).array_iter_, &raw mut (*this).array_ as *const pair_const_MoveKey_usize) as usize;
        let _cmp = CmpLEImpl_usize_usize(i, (*this).size_);
        rt::check!(_cmp, V8_Fatal, c"i <= size_");
        (*this).size_ = (*this).size_.wrapping_sub(1);
        if i != (*this).size_ {
            rt::new_at(
                (&raw mut (*this).array_ as *mut pair_const_MoveKey_usize).add(i),
                *(&raw mut (*this).array_ as *mut pair_const_MoveKey_usize).add((*this).size_),
            );
            return SmallMap_efe5_iterator::new_pair_const_MoveKey_usize_ptr(
                (&raw mut (*this).array_ as *mut pair_const_MoveKey_usize).add(i),
            );
        }
        Self::end(this)
    }
}

impl SmallMap_aef9 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, position: *const SmallMap_aef9_iterator) -> SmallMap_aef9_iterator {
        if Self::UsingFullMap(this) {
            return SmallMap_aef9_iterator::new___map_iterator_148e_ref(map_0822::erase(
                (*this).map_() as *mut map_0822,
                (*position).map_iter_,
            ));
        }
        let i = rt::ptr_diff((*position).array_iter_, (*this).array_() as *const pair_d755) as usize;
        let _cmp = CmpLEImpl_usize_usize(i, (*this).size_);
        rt::check!(_cmp, V8_Fatal, c"i <= size_");
        (*this).size_ = (*this).size_.wrapping_sub(1);
        if i != (*this).size_ {
            rt::new_at(
                ((*this).array_() as *mut pair_d755).add(i),
                *((*this).array_() as *mut pair_d755).add((*this).size_),
            );
            return SmallMap_aef9_iterator::new(((*this).array_() as *mut pair_d755).add(i));
        }
        Self::end(this)
    }
}

impl SmallMap_4241 {
    #[inline]
    pub unsafe fn erase(this: *mut Self, position: *const SmallMap_4241_iterator) -> SmallMap_4241_iterator {
        if Self::UsingFullMap(this) {
            return SmallMap_4241_iterator::new(map_44a7::erase(
                (*this).map_() as *mut map_44a7,
                (*position).map_iter_,
            ));
        }
        let i = rt::ptr_diff((*position).array_iter_, (*this).array_() as *const pair_const_TopLevelLiveRange_ptr_i32)
            as usize;
        let _cmp = CmpLEImpl_usize_usize(i, (*this).size_);
        rt::check!(_cmp, V8_Fatal, c"i <= size_");
        (*this).size_ = (*this).size_.wrapping_sub(1);
        if i != (*this).size_ {
            rt::new_at(
                ((*this).array_() as *mut pair_const_TopLevelLiveRange_ptr_i32).add(i),
                *((*this).array_() as *mut pair_const_TopLevelLiveRange_ptr_i32).add((*this).size_),
            );
            return SmallMap_4241_iterator::new_pair_const_TopLevelLiveRange_ptr_i32_ptr(
                ((*this).array_() as *mut pair_const_TopLevelLiveRange_ptr_i32).add(i),
            );
        }
        Self::end(this)
    }
}

impl SmallMap_e939 {
    #[inline]
    pub unsafe fn erase_void_ptr_ref(this: *mut Self, key: *const *mut rt::c_void) -> usize {
        let iter = Self::find(this, key);
        if SmallMap_e939_iterator::op_eq(&raw const iter, Self::end(this)) {
            return 0;
        }
        Self::erase(this, &raw const iter);
        1
    }
}

impl SmallMap_bc8d {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::UsingFullMap(this) { map_string_unique_ptr_Calendar::size((*this).map_()) } else { (*this).size_ }
    }
}

impl SmallMap_abde {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::UsingFullMap(this) { map_string_41f4::size((*this).map_()) } else { (*this).size_ }
    }
}

impl SmallMap_6129 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::UsingFullMap(this) { map_string_7210::size((*this).map_()) } else { (*this).size_ }
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::UsingFullMap(this) { map_OpIndex_OpIndex::size((*this).map_()) } else { (*this).size_ }
    }
}

impl SmallMap_efe5 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::UsingFullMap(this) {
            map_MoveKey_usize_5ca7::size((*this).map_() as *const map_MoveKey_usize_5ca7)
        } else {
            (*this).size_
        }
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        if Self::UsingFullMap(this) { map_OpIndex_OpIndex::empty((*this).map_()) } else { (*this).size_ == 0 }
    }
}

impl SmallMap_c691 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        if Self::UsingFullMap(this) {
            map_MoveKey_Dummy_d057::empty((*this).map_() as *const map_MoveKey_Dummy_d057)
        } else {
            (*this).size_ == 0
        }
    }
}

impl SmallMap_efe5 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        if Self::UsingFullMap(this) {
            map_MoveKey_usize_5ca7::empty((*this).map_() as *const map_MoveKey_usize_5ca7)
        } else {
            (*this).size_ == 0
        }
    }
}

impl SmallMap_bc8d {
    // Returns true if we have fallen back to using the underlying map
    // representation.
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == Self::kUsingFullMapSentinel }
}

impl SmallMap_abde {
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == Self::kUsingFullMapSentinel }
}

impl SmallMap_6129 {
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == Self::kUsingFullMapSentinel }
}

impl SmallMap_7063 {
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == Self::kUsingFullMapSentinel }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key {
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == Self::kUsingFullMapSentinel }
}

impl SmallMap_e939 {
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == Self::kUsingFullMapSentinel }
}

impl SmallMap_c691 {
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == Self::kUsingFullMapSentinel }
}

impl SmallMap_efe5 {
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == Self::kUsingFullMapSentinel }
}

impl SmallMap_aef9 {
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == Self::kUsingFullMapSentinel }
}

impl SmallMap_b8ea {
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == Self::kUsingFullMapSentinel }
}

impl SmallMap_4241 {
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == Self::kUsingFullMapSentinel }
}

impl SmallMap_bc8d {
    #[inline(always)]
    pub unsafe fn map(this: *mut Self) -> *mut map_string_unique_ptr_Calendar {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        (*this).map_()
    }
}

impl SmallMap_abde {
    #[inline(always)]
    pub unsafe fn map(this: *mut Self) -> *mut map_string_41f4 {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        (*this).map_()
    }
}

impl SmallMap_6129 {
    #[inline(always)]
    pub unsafe fn map(this: *mut Self) -> *mut map_string_7210 {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        (*this).map_()
    }
}

impl SmallMap_7063 {
    #[inline(always)]
    pub unsafe fn map(this: *mut Self) -> *mut map_Isolate_ptr_HeadAndTail {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        (*this).map_()
    }
}

impl SmallMap_e939 {
    #[inline(always)]
    pub unsafe fn map(this: *mut Self) -> *mut map_void_ptr_HeadAndTail {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        (*this).map_()
    }
}

impl SmallMap_c691 {
    #[inline(always)]
    pub unsafe fn map(this: *mut Self) -> *mut ZoneMap_MoveKey_Dummy {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        (*this).map_()
    }
}

impl SmallMap_efe5 {
    #[inline(always)]
    pub unsafe fn map(this: *mut Self) -> *mut ZoneMap_MoveKey_usize {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        (*this).map_()
    }
}

impl SmallMap_aef9 {
    #[inline(always)]
    pub unsafe fn map(this: *mut Self) -> *mut ZoneMap_TopLevelLiveRange_ptr_Dummy {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        (*this).map_()
    }
}

impl SmallMap_4241 {
    #[inline(always)]
    pub unsafe fn map(this: *mut Self) -> *mut ZoneMap_TopLevelLiveRange_ptr_i32 {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        (*this).map_()
    }
}

impl SmallMap_bc8d {
    #[inline(never)]
    pub unsafe fn ConvertToRealMap(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        rt::large!(temp, SmallMap_bc8d_ConvertToRealMap_Storage);
        SmallMap_bc8d_ConvertToRealMap_Storage::ctor(temp);
        let _temp = rt::guard(temp);
        // Move the current elements into a temporary array.
        for i in 0..9usize {
            let p_1 = (&raw mut (*temp).array as *mut pair_const_string_unique_ptr_Calendar).add(i);
            pair_const_string_unique_ptr_Calendar::ctor(
                p_1,
                (&raw mut (*this).array_ as *mut pair_const_string_unique_ptr_Calendar).add(i),
            );
            p_1;
            pair_const_string_unique_ptr_Calendar::dtor(
                (&raw mut (*this).array_ as *mut pair_const_string_unique_ptr_Calendar).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = Self::kUsingFullMapSentinel;
        (*this).functor_.call((*this).map_());
        // Insert elements into it.
        for i in 0..9usize {
            map_string_unique_ptr_Calendar::insert(
                (*this).map_(),
                (&raw mut (*temp).array as *mut pair_const_string_unique_ptr_Calendar).add(i),
            );
            pair_const_string_unique_ptr_Calendar::dtor(
                (&raw mut (*temp).array as *mut pair_const_string_unique_ptr_Calendar).add(i),
            );
        }
    }
}

impl SmallMap_abde {
    #[inline(never)]
    pub unsafe fn ConvertToRealMap(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        rt::large!(temp, SmallMap_abde_ConvertToRealMap_Storage);
        SmallMap_abde_ConvertToRealMap_Storage::ctor(temp);
        let _temp = rt::guard(temp);
        // Move the current elements into a temporary array.
        for i in 0..9usize {
            let p_1 = (&raw mut (*temp).array as *mut pair_const_string_d470).add(i);
            pair_const_string_d470::ctor(p_1, (&raw mut (*this).array_ as *mut pair_const_string_d470).add(i));
            p_1;
            pair_const_string_d470::dtor((&raw mut (*this).array_ as *mut pair_const_string_d470).add(i));
        }
        // Initialize the map.
        (*this).size_ = Self::kUsingFullMapSentinel;
        (*this).functor_.call((*this).map_());
        // Insert elements into it.
        for i in 0..9usize {
            map_string_41f4::insert((*this).map_(), (&raw mut (*temp).array as *mut pair_const_string_d470).add(i));
            pair_const_string_d470::dtor((&raw mut (*temp).array as *mut pair_const_string_d470).add(i));
        }
    }
}

impl SmallMap_6129 {
    #[inline(never)]
    pub unsafe fn ConvertToRealMap(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        rt::large!(temp, SmallMap_6129_ConvertToRealMap_Storage);
        SmallMap_6129_ConvertToRealMap_Storage::ctor(temp);
        let _temp = rt::guard(temp);
        // Move the current elements into a temporary array.
        for i in 0..9usize {
            let p_1 = (&raw mut (*temp).array as *mut pair_const_string_efc8).add(i);
            pair_const_string_efc8::ctor(p_1, (&raw mut (*this).array_ as *mut pair_const_string_efc8).add(i));
            p_1;
            pair_const_string_efc8::dtor((&raw mut (*this).array_ as *mut pair_const_string_efc8).add(i));
        }
        // Initialize the map.
        (*this).size_ = Self::kUsingFullMapSentinel;
        (*this).functor_.call((*this).map_());
        // Insert elements into it.
        for i in 0..9usize {
            map_string_7210::insert((*this).map_(), (&raw mut (*temp).array as *mut pair_const_string_efc8).add(i));
            pair_const_string_efc8::dtor((&raw mut (*temp).array as *mut pair_const_string_efc8).add(i));
        }
    }
}

impl SmallMap_7063 {
    #[inline(never)]
    pub unsafe fn ConvertToRealMap(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMap_7063_ConvertToRealMap_Storage::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair_const_Isolate_ptr_HeadAndTail).add(i),
                *(&raw mut (*this).array_ as *mut pair_const_Isolate_ptr_HeadAndTail).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = Self::kUsingFullMapSentinel;
        (*this).functor_.call((*this).map_());
        // Insert elements into it.
        for i in 0..4usize {
            map_Isolate_ptr_HeadAndTail::__Cr_insert_pair_const_Isolate_ptr_HeadAndTail_ref_2e49f(
                (*this).map_(),
                (&raw mut temp.array as *mut pair_const_Isolate_ptr_HeadAndTail).add(i),
            );
        }
    }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key {
    #[inline(never)]
    pub unsafe fn ConvertToRealMap(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMap_map_OpIndex_OpIndex_4_equal_key_ConvertToRealMap_Storage::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair_const_OpIndex_OpIndex).add(i),
                *(&raw mut (*this).array_ as *mut pair_const_OpIndex_OpIndex).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = Self::kUsingFullMapSentinel;
        (*this).functor_.call((*this).map_());
        // Insert elements into it.
        for i in 0..4usize {
            map_OpIndex_OpIndex::__Cr_insert_pair_const_OpIndex_OpIndex_ref_44393(
                (*this).map_(),
                (&raw mut temp.array as *mut pair_const_OpIndex_OpIndex).add(i),
            );
        }
    }
}

impl SmallMap_e939 {
    #[inline(never)]
    pub unsafe fn ConvertToRealMap(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        rt::large!(temp, SmallMap_e939_ConvertToRealMap_Storage);
        SmallMap_e939_ConvertToRealMap_Storage::ctor(temp);
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                (&raw mut (*temp).array as *mut pair_const_void_ptr_HeadAndTail).add(i),
                *(&raw mut (*this).array_ as *mut pair_const_void_ptr_HeadAndTail).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = Self::kUsingFullMapSentinel;
        (*this).functor_.call((*this).map_());
        // Insert elements into it.
        for i in 0..16usize {
            map_void_ptr_HeadAndTail::__Cr_insert_pair_const_void_ptr_HeadAndTail_ref_8f6e9(
                (*this).map_(),
                (&raw mut (*temp).array as *mut pair_const_void_ptr_HeadAndTail).add(i),
            );
        }
    }
}

impl SmallMap_c691 {
    #[inline(never)]
    pub unsafe fn ConvertToRealMap(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        rt::large!(temp, SmallMap_c691_ConvertToRealMap_Storage);
        SmallMap_c691_ConvertToRealMap_Storage::ctor(temp);
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                (&raw mut (*temp).array as *mut pair_const_MoveKey_Dummy).add(i),
                *((*this).array_() as *mut pair_const_MoveKey_Dummy).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = Self::kUsingFullMapSentinel;
        (*this).functor_.call((*this).map_());
        // Insert elements into it.
        for i in 0..16usize {
            map_MoveKey_Dummy_d057::insert(
                (*this).map_() as *mut map_MoveKey_Dummy_d057,
                (&raw mut (*temp).array as *mut pair_const_MoveKey_Dummy).add(i),
            );
        }
    }
}

impl SmallMap_efe5 {
    #[inline(never)]
    pub unsafe fn ConvertToRealMap(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        rt::large!(temp, SmallMap_efe5_ConvertToRealMap_Storage);
        SmallMap_efe5_ConvertToRealMap_Storage::ctor(temp);
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                (&raw mut (*temp).array as *mut pair_const_MoveKey_usize).add(i),
                *(&raw mut (*this).array_ as *mut pair_const_MoveKey_usize).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = Self::kUsingFullMapSentinel;
        (*this).functor_.call((*this).map_());
        // Insert elements into it.
        for i in 0..16usize {
            map_MoveKey_usize_5ca7::insert(
                (*this).map_() as *mut map_MoveKey_usize_5ca7,
                (&raw mut (*temp).array as *mut pair_const_MoveKey_usize).add(i),
            );
        }
    }
}

impl SmallMap_aef9 {
    #[inline(never)]
    pub unsafe fn ConvertToRealMap(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        rt::large!(temp, SmallMap_aef9_ConvertToRealMap_Storage);
        SmallMap_aef9_ConvertToRealMap_Storage::ctor(temp);
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at((&raw mut (*temp).array as *mut pair_d755).add(i), *((*this).array_() as *mut pair_d755).add(i));
        }
        // Initialize the map.
        (*this).size_ = Self::kUsingFullMapSentinel;
        (*this).functor_.call((*this).map_());
        // Insert elements into it.
        for i in 0..16usize {
            map_0822::insert((*this).map_() as *mut map_0822, (&raw mut (*temp).array as *mut pair_d755).add(i));
        }
    }
}

impl SmallMap_b8ea {
    #[inline(never)]
    pub unsafe fn ConvertToRealMap(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        rt::large!(temp, SmallMap_b8ea_ConvertToRealMap_Storage);
        SmallMap_b8ea_ConvertToRealMap_Storage::ctor(temp);
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                (&raw mut (*temp).array as *mut pair_const_TopLevelLiveRange_ptr_Vote).add(i),
                *(&raw mut (*this).array_ as *mut pair_const_TopLevelLiveRange_ptr_Vote).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = Self::kUsingFullMapSentinel;
        (*this).functor_.call((*this).map_());
        // Insert elements into it.
        for i in 0..16usize {
            map_2ef9::insert(
                (*this).map_() as *mut map_2ef9,
                (&raw mut (*temp).array as *mut pair_const_TopLevelLiveRange_ptr_Vote).add(i),
            );
        }
    }
}

impl SmallMap_4241 {
    #[inline(never)]
    pub unsafe fn ConvertToRealMap(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        rt::large!(temp, SmallMap_4241_ConvertToRealMap_Storage);
        SmallMap_4241_ConvertToRealMap_Storage::ctor(temp);
        // Move the current elements into a temporary array.
        for i in 0..16usize {
            rt::new_at(
                (&raw mut (*temp).array as *mut pair_const_TopLevelLiveRange_ptr_i32).add(i),
                *((*this).array_() as *mut pair_const_TopLevelLiveRange_ptr_i32).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = Self::kUsingFullMapSentinel;
        (*this).functor_.call((*this).map_());
        // Insert elements into it.
        for i in 0..16usize {
            map_44a7::insert(
                (*this).map_() as *mut map_44a7,
                (&raw mut (*temp).array as *mut pair_const_TopLevelLiveRange_ptr_i32).add(i),
            );
        }
    }
}

// Storage for the elements in the temporary array. This is intentionally
// declared as a union to avoid having to default-construct |kArraySize|
// elements, only to move construct over them in the initial loop.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_e939_ConvertToRealMap_Storage {
    pub array: [pair_const_void_ptr_HeadAndTail; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_7063_ConvertToRealMap_Storage {
    pub array: [pair_const_Isolate_ptr_HeadAndTail; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_4241_ConvertToRealMap_Storage {
    pub array: [pair_const_TopLevelLiveRange_ptr_i32; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_6129_ConvertToRealMap_Storage {
    pub array: [pair_const_string_efc8; 9],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_bc8d_ConvertToRealMap_Storage {
    pub array: [pair_const_string_unique_ptr_Calendar; 9],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_abde_ConvertToRealMap_Storage {
    pub array: [pair_const_string_d470; 9],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_c691_ConvertToRealMap_Storage {
    pub array: [pair_const_MoveKey_Dummy; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_efe5_ConvertToRealMap_Storage {
    pub array: [pair_const_MoveKey_usize; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_b8ea_ConvertToRealMap_Storage {
    pub array: [pair_const_TopLevelLiveRange_ptr_Vote; 16],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_map_OpIndex_OpIndex_4_equal_key_ConvertToRealMap_Storage {
    pub array: [pair_const_OpIndex_OpIndex; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_aef9_ConvertToRealMap_Storage {
    pub array: [pair_d755; 16],
}

impl rt::Destroy for SmallMap_abde_ConvertToRealMap_Storage {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMap_abde_ConvertToRealMap_Storage) {
        SmallMap_abde_ConvertToRealMap_Storage::dtor(this)
    }
}

impl rt::Destroy for SmallMap_6129_ConvertToRealMap_Storage {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMap_6129_ConvertToRealMap_Storage) {
        SmallMap_6129_ConvertToRealMap_Storage::dtor(this)
    }
}

impl rt::Destroy for SmallMap_bc8d_ConvertToRealMap_Storage {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMap_bc8d_ConvertToRealMap_Storage) {
        SmallMap_bc8d_ConvertToRealMap_Storage::dtor(this)
    }
}

impl SmallMap_bc8d_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {}
}

impl SmallMap_abde_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {}
}

impl SmallMap_6129_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {}
}

impl SmallMap_7063_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn new() -> Self { Self { array: rt::room!([pair_const_Isolate_ptr_HeadAndTail; 4]) } }
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn new() -> Self { Self { array: rt::room!([pair_const_OpIndex_OpIndex; 4]) } }
}

impl SmallMap_e939_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {}
}

impl SmallMap_c691_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {}
}

impl SmallMap_efe5_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {}
}

impl SmallMap_aef9_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {}
}

impl SmallMap_b8ea_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {}
}

impl SmallMap_4241_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {}
}

impl SmallMap_bc8d_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl SmallMap_abde_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl SmallMap_6129_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl SmallMap_map_OpIndex_OpIndex_4_equal_key {
    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::UsingFullMap(this) {
            map_OpIndex_OpIndex::dtor((*this).map_());
        }
    }
}

impl SmallMap_c691 {
    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::UsingFullMap(this) {
            ZoneMap_MoveKey_Dummy::dtor((*this).map_());
        }
    }
}

impl SmallMap_efe5 {
    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::UsingFullMap(this) {
            ZoneMap_MoveKey_usize::dtor((*this).map_());
        }
    }
}

impl SmallMap_aef9 {
    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::UsingFullMap(this) {
            ZoneMap_TopLevelLiveRange_ptr_Dummy::dtor((*this).map_());
        }
    }
}

impl SmallMap_b8ea {
    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::UsingFullMap(this) {
            ZoneMap_f56d::dtor((*this).map_());
        }
    }
}

impl SmallMap_4241 {
    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::UsingFullMap(this) {
            ZoneMap_TopLevelLiveRange_ptr_i32::dtor((*this).map_());
        }
    }
}
