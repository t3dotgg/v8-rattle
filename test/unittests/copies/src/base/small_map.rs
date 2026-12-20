// Copyright 2012 The Chromium Authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Copyright 2023 the V8 project authors. All rights reserved.
// This file is a clone of "base/containers/small_map.h" in chromium.
// Keep in sync, especially when fixing bugs.
//
// From src/base/small-map.h

use crate::lib::__functional::operations::{equal_to_string, less_i32, less_string};
use crate::lib::string::string;
use crate::src::base::logging::{CmpLEImpl_usize_usize, V8_Fatal};
use crate::src::compiler::turboshaft::graph::Block;
use crate::src::copies::lib::__functional::operations::{equal_to_i32, less_usize};
use crate::src::copies::lib::__utility::pair::{pair_const_i32_i32, pair_const_string_i32};
use crate::src::copies::lib::map::{__map_iterator_8192, map_i32_i32};
use crate::src::copies::lib::unordered_map::{
    __hash_map_const_iterator_d820, __hash_map_iterator_2f15, op_eq___hash_map_const_iterator_d820_ref,
    op_eq___hash_map_iterator_2f15_ref, unordered_map_i32_i32, unordered_map_string_i32,
};
use crate::test_::unittests::base::smallmap_unittest::{
    MoveOnlyType_i32, MoveOnlyType_usize, unordered_map_add_item, unordered_map_add_item_initializer,
};
use crate::test_::unittests::compiler::turboshaft::reducer_test::TestInstance_CapturedOperation;
use crate::test_::unittests::copies::lib::__utility::pair::{
    __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_2460d,
    __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_efaf1,
    __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_0b6ef,
    __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_e8ecc, __Cr_pair_iterator_bool_cfabd,
    __Cr_pair_iterator_bool_e06eb, pair_const_i32_Block_ptr, pair_const_i32_MoveOnlyType_i32,
    pair_const_string_CapturedOperation, pair_const_usize_MoveOnlyType_usize,
};
use crate::test_::unittests::copies::lib::map::{
    __map_const_iterator_2d2f, __map_iterator_0d1f, __map_iterator_2351, __map_iterator_72d2, __map_iterator_b80f,
    map_i32_Block_ptr, map_i32_MoveOnlyType_i32, map_string_CapturedOperation, map_usize_MoveOnlyType_usize, op_eq,
    op_eq___map_iterator_8192_ref, op_eq___map_iterator_b80f_ref,
};
use crate::test_::unittests::copies::lib::unordered_map::{
    __hash_map_const_iterator_8443, __hash_map_iterator_cdbb, op_eq___hash_map_const_iterator_8443_ref,
    op_eq___hash_map_iterator_cdbb_ref,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapDefaultInit_map_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapDefaultInit_map_i32_MoveOnlyType_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapDefaultInit_map_i32_Block_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapDefaultInit_map_string_CapturedOperation {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapDefaultInit_map_usize_MoveOnlyType_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapDefaultInit_unordered_map_i32_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMapDefaultInit_unordered_map_string_i32 {
    pub _empty: u8,
}

impl SmallMapDefaultInit_map_i32_i32 {
    #[inline]
    pub unsafe fn call(self, map: *mut map_i32_i32) {
        map_i32_i32::ctor(map);
        map;
    }
}

impl SmallMapDefaultInit_map_i32_MoveOnlyType_i32 {
    #[inline]
    pub unsafe fn call(self, map: *mut map_i32_MoveOnlyType_i32) {
        map_i32_MoveOnlyType_i32::ctor(map);
        map;
    }
}

impl SmallMapDefaultInit_map_i32_Block_ptr {
    #[inline]
    pub unsafe fn call(self, map: *mut map_i32_Block_ptr) {
        map_i32_Block_ptr::ctor(map);
        map;
    }
}

impl SmallMapDefaultInit_map_string_CapturedOperation {
    #[inline]
    pub unsafe fn call(self, map: *mut map_string_CapturedOperation) {
        map_string_CapturedOperation::ctor(map);
        map;
    }
}

impl SmallMapDefaultInit_map_usize_MoveOnlyType_usize {
    #[inline]
    pub unsafe fn call(self, map: *mut map_usize_MoveOnlyType_usize) {
        map_usize_MoveOnlyType_usize::ctor(map);
        map;
    }
}

impl SmallMapDefaultInit_unordered_map_i32_i32 {
    #[inline]
    pub unsafe fn call(self, map: *mut unordered_map_i32_i32) { rt::new_at(map, unordered_map_i32_i32::new()); }
}

impl SmallMapDefaultInit_unordered_map_string_i32 {
    #[inline]
    pub unsafe fn call(self, map: *mut unordered_map_string_i32) { rt::new_at(map, unordered_map_string_i32::new()); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct select_equal_key_map_i32_MoveOnlyType_i32_0_equal_key {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct select_equal_key_map_i32_Block_ptr_0_equal_key {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct select_equal_key_map_string_CapturedOperation_0_equal_key {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct select_equal_key_map_usize_MoveOnlyType_usize_0_equal_key {
    pub _empty: u8,
}

impl select_equal_key_map_i32_MoveOnlyType_i32_0_equal_key {
    #[inline]
    pub unsafe fn call(this: *mut Self, left: i32, right: i32) -> bool {
        // Implements equality in terms of a strict weak ordering comparator.
        let comp = rt::room!(less_i32);
        !comp.__Cr_call_i32_ref_i32_ref_const_d4e36(left, right)
            && !comp.__Cr_call_i32_ref_i32_ref_const_d4e36(right, left)
    }
}

impl select_equal_key_map_i32_Block_ptr_0_equal_key {
    #[inline]
    pub unsafe fn call(this: *mut Self, left: i32, right: i32) -> bool {
        // Implements equality in terms of a strict weak ordering comparator.
        let comp = rt::room!(less_i32);
        !comp.__Cr_call_i32_ref_i32_ref_const_d4e36(left, right)
            && !comp.__Cr_call_i32_ref_i32_ref_const_d4e36(right, left)
    }
}

impl select_equal_key_map_string_CapturedOperation_0_equal_key {
    #[inline]
    pub unsafe fn call(this: *mut Self, left: *const string, right: *const string) -> bool {
        // Implements equality in terms of a strict weak ordering comparator.
        let comp = rt::room!(less_string);
        !comp.__Cr_call_string_ref_string_ref_const_a9e2f(left, right)
            && !comp.__Cr_call_string_ref_string_ref_const_a9e2f(right, left)
    }
}

impl select_equal_key_map_usize_MoveOnlyType_usize_0_equal_key {
    #[inline]
    pub unsafe fn call(this: *mut Self, left: usize, right: usize) -> bool {
        // Implements equality in terms of a strict weak ordering comparator.
        let comp = rt::room!(less_usize);
        !comp.call(left, right) && !comp.call(right, left)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_map_i32_i32_4_equal_to_i32 {
    // When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    // from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    // UsingFullMap.
    pub size_: usize,
    pub functor_: SmallMapDefaultInit_map_i32_i32,
    pub pad_9: [u8; 7],
    pub array_: [pair_const_i32_i32; 4],
}

impl SmallMap_map_i32_i32_4_equal_to_i32 {
    #[inline(always)]
    pub unsafe fn map_(&self) -> *mut map_i32_i32 { (&raw const *self as *mut u8).add(16) as *mut map_i32_i32 }
}

impl rt::Destroy for SmallMap_map_i32_i32_4_equal_to_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMap_map_i32_i32_4_equal_to_i32) {
        SmallMap_map_i32_i32_4_equal_to_i32::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_map_i32_i32_4_equal_key {
    // When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    // from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    // UsingFullMap.
    pub size_: usize,
    pub functor_: SmallMapDefaultInit_map_i32_i32,
    pub pad_9: [u8; 7],
    pub array_: [pair_const_i32_i32; 4],
}

impl SmallMap_map_i32_i32_4_equal_key {
    #[inline(always)]
    pub unsafe fn map_(&self) -> *mut map_i32_i32 { (&raw const *self as *mut u8).add(16) as *mut map_i32_i32 }
}

impl rt::Destroy for SmallMap_map_i32_i32_4_equal_key {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMap_map_i32_i32_4_equal_key) { SmallMap_map_i32_i32_4_equal_key::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_38ac {
    // When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    // from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    // UsingFullMap.
    pub size_: usize,
    pub functor_: SmallMapDefaultInit_map_i32_MoveOnlyType_i32,
    pub map_: map_i32_MoveOnlyType_i32,
}

impl SmallMap_38ac {
    #[inline(always)]
    pub unsafe fn array_(&self) -> *mut [pair_const_i32_MoveOnlyType_i32; 2] {
        (&raw const *self as *mut u8).add(16) as *mut [pair_const_i32_MoveOnlyType_i32; 2]
    }
}

impl rt::Destroy for SmallMap_38ac {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMap_38ac) { SmallMap_38ac::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_map_i32_Block_ptr_8_equal_key {
    // When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    // from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    // UsingFullMap.
    pub size_: usize,
    pub functor_: SmallMapDefaultInit_map_i32_Block_ptr,
    pub bytes: [u64; 16],
}

impl SmallMap_map_i32_Block_ptr_8_equal_key {
    #[inline(always)]
    pub unsafe fn array_(&self) -> *mut [pair_const_i32_Block_ptr; 8] {
        (&raw const *self as *mut u8).add(16) as *mut [pair_const_i32_Block_ptr; 8]
    }

    #[inline(always)]
    pub unsafe fn map_(&self) -> *mut map_i32_Block_ptr {
        (&raw const *self as *mut u8).add(16) as *mut map_i32_Block_ptr
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_fb36 {
    // When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    // from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    // UsingFullMap.
    pub size_: usize,
    pub functor_: SmallMapDefaultInit_map_string_CapturedOperation,
    pub array_: [pair_const_string_CapturedOperation; 4],
}

impl SmallMap_fb36 {
    #[inline(always)]
    pub unsafe fn map_(&self) -> *mut map_string_CapturedOperation {
        (&raw const *self as *mut u8).add(16) as *mut map_string_CapturedOperation
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_3b85 {
    // When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    // from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    // UsingFullMap.
    pub size_: usize,
    pub functor_: SmallMapDefaultInit_map_usize_MoveOnlyType_usize,
    pub array_: [pair_const_usize_MoveOnlyType_usize; 4],
}

impl SmallMap_3b85 {
    #[inline(always)]
    pub unsafe fn map_(&self) -> *mut map_usize_MoveOnlyType_usize {
        (&raw const *self as *mut u8).add(16) as *mut map_usize_MoveOnlyType_usize
    }
}

impl rt::Destroy for SmallMap_3b85 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMap_3b85) { SmallMap_3b85::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_a279 {
    // When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    // from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    // UsingFullMap.
    pub size_: usize,
    pub functor_: SmallMapDefaultInit_unordered_map_i32_i32,
    pub map_: unordered_map_i32_i32,
}

impl SmallMap_a279 {
    #[inline(always)]
    pub unsafe fn array_(&self) -> *mut [pair_const_i32_i32; 4] {
        (&raw const *self as *mut u8).add(16) as *mut [pair_const_i32_i32; 4]
    }
}

impl rt::Destroy for SmallMap_a279 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMap_a279) { SmallMap_a279::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_16a0 {
    // When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    // from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    // UsingFullMap.
    pub size_: usize,
    pub functor_: SmallMapDefaultInit_unordered_map_string_i32,
    pub bytes: [u64; 16],
}

impl SmallMap_16a0 {
    #[inline(always)]
    pub unsafe fn array_(&self) -> *mut [pair_const_string_i32; 4] {
        (&raw const *self as *mut u8).add(16) as *mut [pair_const_string_i32; 4]
    }

    #[inline(always)]
    pub unsafe fn map_(&self) -> *mut unordered_map_string_i32 {
        (&raw const *self as *mut u8).add(16) as *mut unordered_map_string_i32
    }
}

impl rt::Destroy for SmallMap_16a0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMap_16a0) { SmallMap_16a0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_2dbe {
    // When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    // from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    // UsingFullMap.
    pub size_: usize,
    pub functor_: unordered_map_add_item_initializer,
    pub map_: unordered_map_add_item,
}

impl SmallMap_2dbe {
    #[inline(always)]
    pub unsafe fn array_(&self) -> *mut [pair_const_i32_i32; 4] {
        (&raw const *self as *mut u8).add(16) as *mut [pair_const_i32_i32; 4]
    }
}

impl rt::Destroy for SmallMap_2dbe {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMap_2dbe) { SmallMap_2dbe::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_1524 {
    // When `size_ == kUsingFullMapSentinel`, we have switched storage strategies
    // from `array_[kArraySize] to `NormalMap map_`. See ConvertToRealMap and
    // UsingFullMap.
    pub size_: usize,
    pub functor_: Option<unsafe fn(*mut unordered_map_add_item)>,
    pub map_: unordered_map_add_item,
}

impl SmallMap_1524 {
    #[inline(always)]
    pub unsafe fn array_(&self) -> *mut [pair_const_i32_i32; 4] {
        (&raw const *self as *mut u8).add(16) as *mut [pair_const_i32_i32; 4]
    }
}

impl rt::Destroy for SmallMap_1524 {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMap_1524) { SmallMap_1524::dtor(this) }
}

impl SmallMap_map_i32_i32_4_equal_to_i32 {
    pub const kUsingFullMapSentinel: usize = usize::MAX;
}

impl SmallMap_map_i32_i32_4_equal_key {
    pub const kUsingFullMapSentinel: usize = usize::MAX;
}

impl SmallMap_38ac {
    pub const kUsingFullMapSentinel: usize = usize::MAX;
}

impl SmallMap_map_i32_Block_ptr_8_equal_key {
    pub const kUsingFullMapSentinel: usize = usize::MAX;
}

impl SmallMap_fb36 {
    pub const kUsingFullMapSentinel: usize = usize::MAX;
}

impl SmallMap_3b85 {
    pub const kUsingFullMapSentinel: usize = usize::MAX;
}

impl SmallMap_a279 {
    pub const kUsingFullMapSentinel: usize = usize::MAX;
}

impl SmallMap_16a0 {
    pub const kUsingFullMapSentinel: usize = usize::MAX;
}

impl SmallMap_2dbe {
    pub const kUsingFullMapSentinel: usize = usize::MAX;
}

impl SmallMap_1524 {
    pub const kUsingFullMapSentinel: usize = usize::MAX;
}

impl SmallMap_map_i32_i32_4_equal_to_i32 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            size_: 0,
            functor_: rt::zeroed!(SmallMapDefaultInit_map_i32_i32),
            pad_9: [0; 7],
            array_: rt::room!([pair_const_i32_i32; 4]),
        }
    }
}

impl SmallMap_map_i32_i32_4_equal_key {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            size_: 0,
            functor_: rt::zeroed!(SmallMapDefaultInit_map_i32_i32),
            pad_9: [0; 7],
            array_: rt::room!([pair_const_i32_i32; 4]),
        }
    }
}

impl SmallMap_38ac {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            size_: 0,
            functor_: rt::zeroed!(SmallMapDefaultInit_map_i32_MoveOnlyType_i32),
            map_: rt::room!(map_i32_MoveOnlyType_i32),
        }
    }
}

impl SmallMap_map_i32_Block_ptr_8_equal_key {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).size_ = 0; }
}

impl SmallMap_fb36 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).size_ = 0; }
}

impl SmallMap_3b85 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            size_: 0,
            functor_: rt::zeroed!(SmallMapDefaultInit_map_usize_MoveOnlyType_usize),
            array_: rt::room!([pair_const_usize_MoveOnlyType_usize; 4]),
        }
    }
}

impl SmallMap_a279 {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            size_: 0,
            functor_: rt::zeroed!(SmallMapDefaultInit_unordered_map_i32_i32),
            map_: rt::room!(unordered_map_i32_i32),
        }
    }
}

impl SmallMap_16a0 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { (*this).size_ = 0; }
}

impl SmallMap_2dbe {
    #[inline]
    pub unsafe fn new(functor: unordered_map_add_item_initializer) -> Self {
        Self { size_: 0, functor_: functor, map_: rt::room!(unordered_map_add_item) }
    }
}

impl SmallMap_1524 {
    #[inline]
    pub unsafe fn new(functor: Option<unsafe fn(*mut unordered_map_add_item)>) -> Self {
        Self { size_: 0, functor_: functor, map_: rt::room!(unordered_map_add_item) }
    }
}

impl SmallMap_a279 {
    // Allow copy-constructor and assignment, since STL allows them too.
    #[inline]
    pub unsafe fn ctor(this: *mut Self, src: *const Self) {
        // size_ and functor_ are initted in InitFrom()
        Self::InitFrom(this, src);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, src: *const Self) {
        if src == this as *const Self {
            return;
        }
        // This is not optimal. If src and dest are both using the small array, we
        // could skip the teardown and reconstruct. One problem to be resolved is
        // that the value_type itself is pair<const K, V>, and const K is not
        // assignable.
        Self::Destroy(this);
        Self::InitFrom(this, src);
    }
}

impl SmallMap_map_i32_i32_4_equal_to_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Destroy(this); }
}

impl SmallMap_map_i32_i32_4_equal_key {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Destroy(this); }
}

impl SmallMap_38ac {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Destroy(this); }
}

impl SmallMap_map_i32_Block_ptr_8_equal_key {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Destroy(this); }
}

impl SmallMap_fb36 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Destroy(this); }
}

impl SmallMap_3b85 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Destroy(this); }
}

impl SmallMap_a279 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Destroy(this); }
}

impl SmallMap_16a0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Destroy(this); }
}

impl SmallMap_2dbe {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Destroy(this); }
}

impl SmallMap_1524 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Self::Destroy(this); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_map_i32_i32_4_equal_to_i32_iterator {
    pub array_iter_: *mut pair_const_i32_i32,
    pub map_iter_: __map_iterator_8192,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_38ac_iterator {
    pub array_iter_: *mut pair_const_i32_MoveOnlyType_i32,
    pub map_iter_: __map_iterator_72d2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_map_i32_Block_ptr_8_equal_key_iterator {
    pub array_iter_: *mut pair_const_i32_Block_ptr,
    pub map_iter_: __map_iterator_2351,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_fb36_iterator {
    pub array_iter_: *mut pair_const_string_CapturedOperation,
    pub map_iter_: __map_iterator_0d1f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_3b85_iterator {
    pub array_iter_: *mut pair_const_usize_MoveOnlyType_usize,
    pub map_iter_: __map_iterator_b80f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_a279_iterator {
    pub array_iter_: *mut pair_const_i32_i32,
    pub map_iter_: __hash_map_iterator_cdbb,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_16a0_iterator {
    pub array_iter_: *mut pair_const_string_i32,
    pub map_iter_: __hash_map_iterator_2f15,
}

impl SmallMap_a279_iterator {
    #[inline(always)]
    pub unsafe fn new() -> Self {
        Self { array_iter_: std::ptr::null_mut::<pair_const_i32_i32>(), map_iter_: __hash_map_iterator_cdbb::new() }
    }
}

impl SmallMap_16a0_iterator {
    #[inline(always)]
    pub unsafe fn new() -> Self {
        Self { array_iter_: std::ptr::null_mut::<pair_const_string_i32>(), map_iter_: __hash_map_iterator_2f15::new() }
    }
}

impl SmallMap_map_i32_i32_4_equal_to_i32_iterator {
    #[inline(always)]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ = (*this).array_iter_.add(1);
        } else {
            __map_iterator_8192::op_inc(&raw mut (*this).map_iter_);
        }
        this
    }
}

impl SmallMap_fb36_iterator {
    #[inline(always)]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ = (*this).array_iter_.add(1);
        } else {
            __map_iterator_0d1f::op_inc(&raw mut (*this).map_iter_);
        }
        this
    }
}

impl SmallMap_a279_iterator {
    #[inline(always)]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ = (*this).array_iter_.add(1);
        } else {
            __hash_map_iterator_cdbb::op_inc(&raw mut (*this).map_iter_);
        }
        this
    }
}

impl SmallMap_16a0_iterator {
    #[inline(always)]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ = (*this).array_iter_.add(1);
        } else {
            __hash_map_iterator_2f15::op_inc(&raw mut (*this).map_iter_);
        }
        this
    }
}

impl SmallMap_a279_iterator {
    #[inline(always)]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let result = *this;
        Self::op_inc(this);
        result
    }
}

impl SmallMap_map_i32_i32_4_equal_to_i32_iterator {
    #[inline(always)]
    pub unsafe fn op_dec(this: *mut Self) -> *mut Self {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ = (*this).array_iter_.sub(1);
        } else {
            __map_iterator_8192::op_dec(&raw mut (*this).map_iter_);
        }
        this
    }

    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_i32 {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator_8192::op_arrow(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_map_i32_Block_ptr_8_equal_key_iterator {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_i32_Block_ptr {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator_2351::op_arrow(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_3b85_iterator {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *mut pair_const_usize_MoveOnlyType_usize {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator_b80f::op_arrow(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_a279_iterator {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut pair_const_i32_i32 {
        if !self.array_iter_.is_null() { self.array_iter_ } else { self.map_iter_.op_arrow() }
    }
}

impl SmallMap_16a0_iterator {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *mut pair_const_string_i32 {
        if !self.array_iter_.is_null() { self.array_iter_ } else { self.map_iter_.op_arrow() }
    }
}

impl SmallMap_fb36_iterator {
    #[inline(always)]
    pub unsafe fn op_deref(this: *const Self) -> *mut pair_const_string_CapturedOperation {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_iterator_0d1f::op_deref(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_a279_iterator {
    #[inline(always)]
    pub unsafe fn op_deref(self) -> *mut pair_const_i32_i32 {
        if !self.array_iter_.is_null() { self.array_iter_ } else { self.map_iter_.op_deref() }
    }
}

impl SmallMap_map_i32_i32_4_equal_to_i32_iterator {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ == other.array_iter_
        } else {
            other.array_iter_.is_null() && op_eq___map_iterator_8192_ref((*this).map_iter_, other.map_iter_)
        }
    }
}

impl SmallMap_fb36_iterator {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ == other.array_iter_
        } else {
            other.array_iter_.is_null() && op_eq((*this).map_iter_, other.map_iter_)
        }
    }
}

impl SmallMap_3b85_iterator {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ == other.array_iter_
        } else {
            other.array_iter_.is_null() && op_eq___map_iterator_b80f_ref((*this).map_iter_, other.map_iter_)
        }
    }
}

impl SmallMap_a279_iterator {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ == other.array_iter_
        } else {
            other.array_iter_.is_null() && op_eq___hash_map_iterator_cdbb_ref((*this).map_iter_, other.map_iter_)
        }
    }
}

impl SmallMap_16a0_iterator {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: Self) -> bool {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ == other.array_iter_
        } else {
            other.array_iter_.is_null() && op_eq___hash_map_iterator_2f15_ref((*this).map_iter_, other.map_iter_)
        }
    }
}

impl SmallMap_map_i32_i32_4_equal_to_i32_iterator {
    #[inline(always)]
    pub unsafe fn new(init: *mut pair_const_i32_i32) -> Self {
        Self { array_iter_: init, map_iter_: __map_iterator_8192::new() }
    }
}

impl SmallMap_38ac_iterator {
    #[inline(always)]
    pub unsafe fn new_pair_const_i32_MoveOnlyType_i32_ptr(init: *mut pair_const_i32_MoveOnlyType_i32) -> Self {
        Self { array_iter_: init, map_iter_: __map_iterator_72d2::new() }
    }
}

impl SmallMap_map_i32_Block_ptr_8_equal_key_iterator {
    #[inline(always)]
    pub unsafe fn new_pair_const_i32_Block_ptr_ptr(init: *mut pair_const_i32_Block_ptr) -> Self {
        Self { array_iter_: init, map_iter_: __map_iterator_2351::new() }
    }
}

impl SmallMap_fb36_iterator {
    #[inline(always)]
    pub unsafe fn new_pair_const_string_CapturedOperation_ptr(init: *mut pair_const_string_CapturedOperation) -> Self {
        Self { array_iter_: init, map_iter_: __map_iterator_0d1f::new() }
    }
}

impl SmallMap_3b85_iterator {
    #[inline(always)]
    pub unsafe fn new_pair_const_usize_MoveOnlyType_usize_ptr(init: *mut pair_const_usize_MoveOnlyType_usize) -> Self {
        Self { array_iter_: init, map_iter_: __map_iterator_b80f::new() }
    }
}

impl SmallMap_a279_iterator {
    #[inline(always)]
    pub unsafe fn new_pair_const_i32_i32_ptr(init: *mut pair_const_i32_i32) -> Self {
        Self { array_iter_: init, map_iter_: __hash_map_iterator_cdbb::new() }
    }
}

impl SmallMap_16a0_iterator {
    #[inline(always)]
    pub unsafe fn new_pair_const_string_i32_ptr(init: *mut pair_const_string_i32) -> Self {
        Self { array_iter_: init, map_iter_: __hash_map_iterator_2f15::new() }
    }
}

impl SmallMap_map_i32_i32_4_equal_to_i32_iterator {
    #[inline(always)]
    pub unsafe fn new___map_iterator_8192_ref(init: __map_iterator_8192) -> Self {
        Self { array_iter_: std::ptr::null_mut::<pair_const_i32_i32>(), map_iter_: init }
    }
}

impl SmallMap_38ac_iterator {
    #[inline(always)]
    pub unsafe fn new(init: __map_iterator_72d2) -> Self {
        Self { array_iter_: std::ptr::null_mut::<pair_const_i32_MoveOnlyType_i32>(), map_iter_: init }
    }
}

impl SmallMap_map_i32_Block_ptr_8_equal_key_iterator {
    #[inline(always)]
    pub unsafe fn new(init: __map_iterator_2351) -> Self {
        Self { array_iter_: std::ptr::null_mut::<pair_const_i32_Block_ptr>(), map_iter_: init }
    }
}

impl SmallMap_fb36_iterator {
    #[inline(always)]
    pub unsafe fn new(init: __map_iterator_0d1f) -> Self {
        Self { array_iter_: std::ptr::null_mut::<pair_const_string_CapturedOperation>(), map_iter_: init }
    }
}

impl SmallMap_3b85_iterator {
    #[inline(always)]
    pub unsafe fn new(init: __map_iterator_b80f) -> Self {
        Self { array_iter_: std::ptr::null_mut::<pair_const_usize_MoveOnlyType_usize>(), map_iter_: init }
    }
}

impl SmallMap_a279_iterator {
    #[inline(always)]
    pub unsafe fn new___hash_map_iterator_cdbb_ref(init: __hash_map_iterator_cdbb) -> Self {
        Self { array_iter_: std::ptr::null_mut::<pair_const_i32_i32>(), map_iter_: init }
    }
}

impl SmallMap_16a0_iterator {
    #[inline(always)]
    pub unsafe fn new___hash_map_iterator_2f15_ref(init: __hash_map_iterator_2f15) -> Self {
        Self { array_iter_: std::ptr::null_mut::<pair_const_string_i32>(), map_iter_: init }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_fb36_const_iterator {
    pub array_iter_: *const pair_const_string_CapturedOperation,
    pub map_iter_: __map_const_iterator_2d2f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_a279_const_iterator {
    pub array_iter_: *const pair_const_i32_i32,
    pub map_iter_: __hash_map_const_iterator_d820,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_16a0_const_iterator {
    pub array_iter_: *const pair_const_string_i32,
    pub map_iter_: __hash_map_const_iterator_8443,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_2dbe_const_iterator {
    pub array_iter_: *const pair_const_i32_i32,
    pub map_iter_: __hash_map_const_iterator_d820,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_1524_const_iterator {
    pub array_iter_: *const pair_const_i32_i32,
    pub map_iter_: __hash_map_const_iterator_d820,
}

impl SmallMap_a279_const_iterator {
    #[inline(always)]
    pub unsafe fn new() -> Self {
        Self { array_iter_: std::ptr::null::<pair_const_i32_i32>(), map_iter_: __hash_map_const_iterator_d820::new() }
    }

    #[inline(always)]
    pub unsafe fn new_iterator_ref(other: SmallMap_a279_iterator) -> Self {
        Self {
            array_iter_: other.array_iter_,
            map_iter_: __hash_map_const_iterator_d820::new___hash_map_iterator_cdbb(other.map_iter_),
        }
    }

    #[inline(always)]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_ = (*this).array_iter_.add(1);
        } else {
            __hash_map_const_iterator_d820::op_inc(&raw mut (*this).map_iter_);
        }
        this
    }

    #[inline(always)]
    pub unsafe fn op_post_inc(this: *mut Self, p1: i32) -> Self {
        let result = *this;
        Self::op_inc(this);
        result
    }
}

impl SmallMap_fb36_const_iterator {
    #[inline(always)]
    pub unsafe fn op_arrow(this: *const Self) -> *const pair_const_string_CapturedOperation {
        if !(*this).array_iter_.is_null() {
            (*this).array_iter_
        } else {
            __map_const_iterator_2d2f::op_arrow(&raw const (*this).map_iter_)
        }
    }
}

impl SmallMap_a279_const_iterator {
    #[inline(always)]
    pub unsafe fn op_arrow(self) -> *const pair_const_i32_i32 {
        if !self.array_iter_.is_null() { self.array_iter_ } else { self.map_iter_.op_arrow() }
    }

    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if !(*this).array_iter_.is_null() {
            return (*this).array_iter_ == (*other).array_iter_;
        }
        (*other).array_iter_.is_null()
            && op_eq___hash_map_const_iterator_d820_ref((*this).map_iter_, (*other).map_iter_)
    }
}

impl SmallMap_16a0_const_iterator {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if !(*this).array_iter_.is_null() {
            return (*this).array_iter_ == (*other).array_iter_;
        }
        (*other).array_iter_.is_null()
            && op_eq___hash_map_const_iterator_8443_ref((*this).map_iter_, (*other).map_iter_)
    }
}

impl SmallMap_2dbe_const_iterator {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if !(*this).array_iter_.is_null() {
            return (*this).array_iter_ == (*other).array_iter_;
        }
        (*other).array_iter_.is_null()
            && op_eq___hash_map_const_iterator_d820_ref((*this).map_iter_, (*other).map_iter_)
    }
}

impl SmallMap_1524_const_iterator {
    #[inline(always)]
    pub unsafe fn op_eq(this: *const Self, other: *const Self) -> bool {
        if !(*this).array_iter_.is_null() {
            return (*this).array_iter_ == (*other).array_iter_;
        }
        (*other).array_iter_.is_null()
            && op_eq___hash_map_const_iterator_d820_ref((*this).map_iter_, (*other).map_iter_)
    }
}

impl SmallMap_fb36_const_iterator {
    #[inline(always)]
    pub unsafe fn new_pair_const_string_CapturedOperation_ptr(
        init: *const pair_const_string_CapturedOperation,
    ) -> Self {
        Self { array_iter_: init, map_iter_: __map_const_iterator_2d2f::new() }
    }
}

impl SmallMap_a279_const_iterator {
    #[inline(always)]
    pub unsafe fn new_pair_const_i32_i32_ptr(init: *const pair_const_i32_i32) -> Self {
        Self { array_iter_: init, map_iter_: __hash_map_const_iterator_d820::new() }
    }
}

impl SmallMap_16a0_const_iterator {
    #[inline(always)]
    pub unsafe fn new(init: *const pair_const_string_i32) -> Self {
        Self { array_iter_: init, map_iter_: __hash_map_const_iterator_8443::new() }
    }
}

impl SmallMap_2dbe_const_iterator {
    #[inline(always)]
    pub unsafe fn new(init: *const pair_const_i32_i32) -> Self {
        Self { array_iter_: init, map_iter_: __hash_map_const_iterator_d820::new() }
    }
}

impl SmallMap_1524_const_iterator {
    #[inline(always)]
    pub unsafe fn new(init: *const pair_const_i32_i32) -> Self {
        Self { array_iter_: init, map_iter_: __hash_map_const_iterator_d820::new() }
    }
}

impl SmallMap_fb36_const_iterator {
    #[inline(always)]
    pub unsafe fn new(init: __map_const_iterator_2d2f) -> Self {
        Self { array_iter_: std::ptr::null::<pair_const_string_CapturedOperation>(), map_iter_: init }
    }
}

impl SmallMap_a279_const_iterator {
    #[inline(always)]
    pub unsafe fn new___hash_map_const_iterator_d820_ref(init: __hash_map_const_iterator_d820) -> Self {
        Self { array_iter_: std::ptr::null::<pair_const_i32_i32>(), map_iter_: init }
    }
}

impl SmallMap_16a0_const_iterator {
    #[inline(always)]
    pub unsafe fn new___hash_map_const_iterator_8443_ref(init: __hash_map_const_iterator_8443) -> Self {
        Self { array_iter_: std::ptr::null::<pair_const_string_i32>(), map_iter_: init }
    }
}

impl SmallMap_2dbe_const_iterator {
    #[inline(always)]
    pub unsafe fn new___hash_map_const_iterator_d820_ref(init: __hash_map_const_iterator_d820) -> Self {
        Self { array_iter_: std::ptr::null::<pair_const_i32_i32>(), map_iter_: init }
    }
}

impl SmallMap_1524_const_iterator {
    #[inline(always)]
    pub unsafe fn new___hash_map_const_iterator_d820_ref(init: __hash_map_const_iterator_d820) -> Self {
        Self { array_iter_: std::ptr::null::<pair_const_i32_i32>(), map_iter_: init }
    }
}

impl SmallMap_map_i32_Block_ptr_8_equal_key {
    #[inline]
    pub unsafe fn find(this: *mut Self, key: *const i32) -> SmallMap_map_i32_Block_ptr_8_equal_key_iterator {
        let mut compare = rt::room!(select_equal_key_map_i32_Block_ptr_0_equal_key);
        if Self::UsingFullMap(this) {
            return SmallMap_map_i32_Block_ptr_8_equal_key_iterator::new(map_i32_Block_ptr::find(Self::map(this), key));
        }
        for i in 0..(*this).size_ {
            if select_equal_key_map_i32_Block_ptr_0_equal_key::call(
                &raw mut compare,
                (*((*this).array_() as *mut pair_const_i32_Block_ptr).add(i)).first,
                *key,
            ) {
                return SmallMap_map_i32_Block_ptr_8_equal_key_iterator::new_pair_const_i32_Block_ptr_ptr(
                    ((*this).array_() as *mut pair_const_i32_Block_ptr).add(i),
                );
            }
        }
        SmallMap_map_i32_Block_ptr_8_equal_key_iterator::new_pair_const_i32_Block_ptr_ptr(
            ((*this).array_() as *mut pair_const_i32_Block_ptr).add((*this).size_),
        )
    }
}

impl SmallMap_3b85 {
    #[inline]
    pub unsafe fn find(this: *mut Self, key: *const usize) -> SmallMap_3b85_iterator {
        let mut compare = rt::room!(select_equal_key_map_usize_MoveOnlyType_usize_0_equal_key);
        if Self::UsingFullMap(this) {
            return SmallMap_3b85_iterator::new(map_usize_MoveOnlyType_usize::find(Self::map(this), key));
        }
        for i in 0..(*this).size_ {
            if select_equal_key_map_usize_MoveOnlyType_usize_0_equal_key::call(
                &raw mut compare,
                (*(&raw mut (*this).array_ as *mut pair_const_usize_MoveOnlyType_usize).add(i)).first,
                *key,
            ) {
                return SmallMap_3b85_iterator::new_pair_const_usize_MoveOnlyType_usize_ptr(
                    (&raw mut (*this).array_ as *mut pair_const_usize_MoveOnlyType_usize).add(i),
                );
            }
        }
        SmallMap_3b85_iterator::new_pair_const_usize_MoveOnlyType_usize_ptr(
            (&raw mut (*this).array_ as *mut pair_const_usize_MoveOnlyType_usize).add((*this).size_),
        )
    }
}

impl SmallMap_a279 {
    #[inline]
    pub unsafe fn find(this: *mut Self, key: *const i32) -> SmallMap_a279_iterator {
        let compare = rt::room!(equal_to_i32);
        if Self::UsingFullMap(this) {
            return SmallMap_a279_iterator::new___hash_map_iterator_cdbb_ref(unordered_map_i32_i32::find(
                Self::map(this),
                key,
            ));
        }
        for i in 0..(*this).size_ {
            if compare.call((*((*this).array_() as *mut pair_const_i32_i32).add(i)).first, *key) {
                return SmallMap_a279_iterator::new_pair_const_i32_i32_ptr(
                    ((*this).array_() as *mut pair_const_i32_i32).add(i),
                );
            }
        }
        SmallMap_a279_iterator::new_pair_const_i32_i32_ptr(
            ((*this).array_() as *mut pair_const_i32_i32).add((*this).size_),
        )
    }
}

impl SmallMap_16a0 {
    #[inline]
    pub unsafe fn find(this: *mut Self, key: *const string) -> SmallMap_16a0_iterator {
        let compare = rt::room!(equal_to_string);
        if Self::UsingFullMap(this) {
            return SmallMap_16a0_iterator::new___hash_map_iterator_2f15_ref(unordered_map_string_i32::find(
                Self::map(this),
                key,
            ));
        }
        let mut i: usize = 0;
        while i < (*this).size_ {
            if compare.__Cr_call_string_ref_string_ref_const_d583a(
                &raw const (*((*this).array_() as *mut pair_const_string_i32).add(i)).first,
                key,
            ) {
                return SmallMap_16a0_iterator::new_pair_const_string_i32_ptr(
                    ((*this).array_() as *mut pair_const_string_i32).add(i),
                );
            }
            i = i.wrapping_add(1);
        }
        SmallMap_16a0_iterator::new_pair_const_string_i32_ptr(
            ((*this).array_() as *mut pair_const_string_i32).add((*this).size_),
        )
    }
}

impl SmallMap_fb36 {
    #[inline]
    pub unsafe fn find(this: *const Self, key: *const string) -> SmallMap_fb36_const_iterator {
        let mut compare = rt::room!(select_equal_key_map_string_CapturedOperation_0_equal_key);
        if Self::UsingFullMap(this) {
            return SmallMap_fb36_const_iterator::new(map_string_CapturedOperation::find(Self::map(this), key));
        }
        let mut i: usize = 0;
        while i < (*this).size_ {
            if select_equal_key_map_string_CapturedOperation_0_equal_key::call(
                &raw mut compare,
                &raw const (*(&raw const (*this).array_ as *const pair_const_string_CapturedOperation).add(i)).first,
                key,
            ) {
                return SmallMap_fb36_const_iterator::new_pair_const_string_CapturedOperation_ptr(
                    (&raw const (*this).array_ as *const pair_const_string_CapturedOperation).add(i),
                );
            }
            i = i.wrapping_add(1);
        }
        SmallMap_fb36_const_iterator::new_pair_const_string_CapturedOperation_ptr(
            (&raw const (*this).array_ as *const pair_const_string_CapturedOperation).add((*this).size_),
        )
    }
}

impl SmallMap_a279 {
    #[inline]
    pub unsafe fn find_const(this: *const Self, key: *const i32) -> SmallMap_a279_const_iterator {
        let compare = rt::room!(equal_to_i32);
        if Self::UsingFullMap(this) {
            return SmallMap_a279_const_iterator::new___hash_map_const_iterator_d820_ref(
                unordered_map_i32_i32::find_const(Self::map_const(this), key),
            );
        }
        for i in 0..(*this).size_ {
            if compare.call((*((*this).array_() as *const pair_const_i32_i32).add(i)).first, *key) {
                return SmallMap_a279_const_iterator::new_pair_const_i32_i32_ptr(
                    ((*this).array_() as *const pair_const_i32_i32).add(i),
                );
            }
        }
        SmallMap_a279_const_iterator::new_pair_const_i32_i32_ptr(
            ((*this).array_() as *const pair_const_i32_i32).add((*this).size_),
        )
    }
}

impl SmallMap_16a0 {
    #[inline]
    pub unsafe fn find_const(this: *const Self, key: *const string) -> SmallMap_16a0_const_iterator {
        let compare = rt::room!(equal_to_string);
        if Self::UsingFullMap(this) {
            return SmallMap_16a0_const_iterator::new___hash_map_const_iterator_8443_ref(
                unordered_map_string_i32::find_const(Self::map_const(this), key),
            );
        }
        let mut i: usize = 0;
        while i < (*this).size_ {
            if compare.__Cr_call_string_ref_string_ref_const_d583a(
                &raw const (*((*this).array_() as *const pair_const_string_i32).add(i)).first,
                key,
            ) {
                return SmallMap_16a0_const_iterator::new(((*this).array_() as *const pair_const_string_i32).add(i));
            }
            i = i.wrapping_add(1);
        }
        SmallMap_16a0_const_iterator::new(((*this).array_() as *const pair_const_string_i32).add((*this).size_))
    }
}

impl SmallMap_2dbe {
    #[inline]
    pub unsafe fn find(this: *const Self, key: *const i32) -> SmallMap_2dbe_const_iterator {
        let compare = rt::room!(equal_to_i32);
        if Self::UsingFullMap(this) {
            return SmallMap_2dbe_const_iterator::new___hash_map_const_iterator_d820_ref(
                unordered_map_i32_i32::find_const(Self::map(this) as *const unordered_map_i32_i32, key),
            );
        }
        for i in 0..(*this).size_ {
            if compare.call((*((*this).array_() as *const pair_const_i32_i32).add(i)).first, *key) {
                return SmallMap_2dbe_const_iterator::new(((*this).array_() as *const pair_const_i32_i32).add(i));
            }
        }
        SmallMap_2dbe_const_iterator::new(((*this).array_() as *const pair_const_i32_i32).add((*this).size_))
    }
}

impl SmallMap_1524 {
    #[inline]
    pub unsafe fn find(this: *const Self, key: *const i32) -> SmallMap_1524_const_iterator {
        let compare = rt::room!(equal_to_i32);
        if Self::UsingFullMap(this) {
            return SmallMap_1524_const_iterator::new___hash_map_const_iterator_d820_ref(
                unordered_map_i32_i32::find_const(Self::map(this) as *const unordered_map_i32_i32, key),
            );
        }
        for i in 0..(*this).size_ {
            if compare.call((*((*this).array_() as *const pair_const_i32_i32).add(i)).first, *key) {
                return SmallMap_1524_const_iterator::new(((*this).array_() as *const pair_const_i32_i32).add(i));
            }
        }
        SmallMap_1524_const_iterator::new(((*this).array_() as *const pair_const_i32_i32).add((*this).size_))
    }
}

impl SmallMap_map_i32_i32_4_equal_to_i32 {
    // Invalidates iterators.
    #[inline]
    pub unsafe fn op_index(this: *mut Self, key: *const i32) -> *mut i32 {
        let compare = rt::room!(equal_to_i32);
        if Self::UsingFullMap(this) {
            return map_i32_i32::__Cr_op_index_i32_ref_5e3bc((*this).map_(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index: usize = i.wrapping_sub(1);
            if compare.call((*(&raw mut (*this).array_ as *mut pair_const_i32_i32).add(index)).first, *key) {
                return &raw mut (*(&raw mut (*this).array_ as *mut pair_const_i32_i32).add(index)).second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 4 {
            Self::ConvertToRealMap(this);
            return map_i32_i32::__Cr_op_index_i32_ref_5e3bc((*this).map_(), key);
        }
        rt::new_at(
            (&raw mut (*this).array_ as *mut pair_const_i32_i32).add((*this).size_),
            pair_const_i32_i32::__Cr_new_i32_ref_i32_0_i32_ref_i32_ref_155_854ba(*key, 0),
        );
        let v_2 = (*this).size_;
        (*this).size_ = v_2.wrapping_add(1);
        &raw mut (*(&raw mut (*this).array_ as *mut pair_const_i32_i32).add(v_2)).second
    }
}

impl SmallMap_38ac {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, key: *const i32) -> *mut MoveOnlyType_i32 {
        let mut compare = rt::room!(select_equal_key_map_i32_MoveOnlyType_i32_0_equal_key);
        if Self::UsingFullMap(this) {
            return map_i32_MoveOnlyType_i32::op_index(&raw mut (*this).map_, key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index: usize = i.wrapping_sub(1);
            if select_equal_key_map_i32_MoveOnlyType_i32_0_equal_key::call(
                &raw mut compare,
                (*((*this).array_() as *mut pair_const_i32_MoveOnlyType_i32).add(index)).first,
                *key,
            ) {
                return &raw mut (*((*this).array_() as *mut pair_const_i32_MoveOnlyType_i32).add(index)).second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 2 {
            Self::ConvertToRealMap(this);
            return map_i32_MoveOnlyType_i32::op_index(&raw mut (*this).map_, key);
        }
        {
            let mut t_2 = rt::room!(MoveOnlyType_i32);
            let p_1 = ((*this).array_() as *mut pair_const_i32_MoveOnlyType_i32).add((*this).size_);
            pair_const_i32_MoveOnlyType_i32::ctor_i32_ref_MoveOnlyType_i32_0(p_1, *key, {
                t_2 = MoveOnlyType_i32::new();
                &raw mut t_2
            });
            p_1
        };
        &raw mut (*((*this).array_() as *mut pair_const_i32_MoveOnlyType_i32).add({
            let v_3 = (*this).size_;
            (*this).size_ = v_3.wrapping_add(1);
            v_3
        }))
        .second
    }
}

impl SmallMap_map_i32_Block_ptr_8_equal_key {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, key: *const i32) -> *mut *mut Block {
        let mut compare = rt::room!(select_equal_key_map_i32_Block_ptr_0_equal_key);
        if Self::UsingFullMap(this) {
            return map_i32_Block_ptr::op_index((*this).map_(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index: usize = i.wrapping_sub(1);
            if select_equal_key_map_i32_Block_ptr_0_equal_key::call(
                &raw mut compare,
                (*((*this).array_() as *mut pair_const_i32_Block_ptr).add(index)).first,
                *key,
            ) {
                return &raw mut (*((*this).array_() as *mut pair_const_i32_Block_ptr).add(index)).second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 8 {
            Self::ConvertToRealMap(this);
            return map_i32_Block_ptr::op_index((*this).map_(), key);
        }
        rt::new_at(
            ((*this).array_() as *mut pair_const_i32_Block_ptr).add((*this).size_),
            pair_const_i32_Block_ptr::new_i32_ref_Block_ptr_0(*key, std::ptr::null_mut::<Block>()),
        );
        &raw mut (*((*this).array_() as *mut pair_const_i32_Block_ptr).add({
            let v_2 = (*this).size_;
            (*this).size_ = v_2.wrapping_add(1);
            v_2
        }))
        .second
    }
}

impl SmallMap_fb36 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, key: *const string) -> *mut TestInstance_CapturedOperation {
        let mut compare = rt::room!(select_equal_key_map_string_CapturedOperation_0_equal_key);
        if Self::UsingFullMap(this) {
            return map_string_CapturedOperation::op_index((*this).map_(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index: usize = i.wrapping_sub(1);
            if select_equal_key_map_string_CapturedOperation_0_equal_key::call(
                &raw mut compare,
                &raw const (*(&raw mut (*this).array_ as *mut pair_const_string_CapturedOperation).add(index)).first,
                key,
            ) {
                return &raw mut (*(&raw mut (*this).array_ as *mut pair_const_string_CapturedOperation).add(index))
                    .second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 4 {
            Self::ConvertToRealMap(this);
            return map_string_CapturedOperation::op_index((*this).map_(), key);
        }
        {
            rt::temp!(t_2, TestInstance_CapturedOperation);
            let p_1 = (&raw mut (*this).array_ as *mut pair_const_string_CapturedOperation).add((*this).size_);
            *t_2.p() = rt::zeroed!(TestInstance_CapturedOperation);
            TestInstance_CapturedOperation::ctor(t_2.p());
            pair_const_string_CapturedOperation::ctor_string_ref_CapturedOperation_0(p_1, key, t_2.live());
            p_1
        };
        let v_3 = (*this).size_;
        (*this).size_ = v_3.wrapping_add(1);
        &raw mut (*(&raw mut (*this).array_ as *mut pair_const_string_CapturedOperation).add(v_3)).second
    }
}

impl SmallMap_a279 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, key: *const i32) -> *mut i32 {
        let compare = rt::room!(equal_to_i32);
        if Self::UsingFullMap(this) {
            return unordered_map_i32_i32::op_index(&raw mut (*this).map_, key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index: usize = i.wrapping_sub(1);
            if compare.call((*((*this).array_() as *mut pair_const_i32_i32).add(index)).first, *key) {
                return &raw mut (*((*this).array_() as *mut pair_const_i32_i32).add(index)).second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 4 {
            Self::ConvertToRealMap(this);
            return unordered_map_i32_i32::op_index(&raw mut (*this).map_, key);
        }
        rt::new_at(
            ((*this).array_() as *mut pair_const_i32_i32).add((*this).size_),
            pair_const_i32_i32::__Cr_new_i32_ref_i32_0_i32_ref_i32_ref_155_854ba(*key, 0),
        );
        &raw mut (*((*this).array_() as *mut pair_const_i32_i32).add({
            let v_2 = (*this).size_;
            (*this).size_ = v_2.wrapping_add(1);
            v_2
        }))
        .second
    }
}

impl SmallMap_16a0 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, key: *const string) -> *mut i32 {
        let compare = rt::room!(equal_to_string);
        if Self::UsingFullMap(this) {
            return unordered_map_string_i32::__Cr_op_index_string_ref_b0cf9((*this).map_(), key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index: usize = i.wrapping_sub(1);
            if compare.__Cr_call_string_ref_string_ref_const_d583a(
                &raw const (*((*this).array_() as *mut pair_const_string_i32).add(index)).first,
                key,
            ) {
                return &raw mut (*((*this).array_() as *mut pair_const_string_i32).add(index)).second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 4 {
            Self::ConvertToRealMap(this);
            return unordered_map_string_i32::__Cr_op_index_string_ref_b0cf9((*this).map_(), key);
        }
        let mut t_2: i32 = 0;
        let p_1 = ((*this).array_() as *mut pair_const_string_i32).add((*this).size_);
        pair_const_string_i32::ctor_string_ref_i32_0(p_1, key, &raw mut t_2);
        p_1;
        &raw mut (*((*this).array_() as *mut pair_const_string_i32).add({
            let v_3 = (*this).size_;
            (*this).size_ = v_3.wrapping_add(1);
            v_3
        }))
        .second
    }
}

impl SmallMap_2dbe {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, key: *const i32) -> *mut i32 {
        let compare = rt::room!(equal_to_i32);
        if Self::UsingFullMap(this) {
            return unordered_map_i32_i32::op_index(&raw mut (*this).map_.base, key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index: usize = i.wrapping_sub(1);
            if compare.call((*((*this).array_() as *mut pair_const_i32_i32).add(index)).first, *key) {
                return &raw mut (*((*this).array_() as *mut pair_const_i32_i32).add(index)).second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 4 {
            Self::ConvertToRealMap(this);
            return unordered_map_i32_i32::op_index(&raw mut (*this).map_.base, key);
        }
        rt::new_at(
            ((*this).array_() as *mut pair_const_i32_i32).add((*this).size_),
            pair_const_i32_i32::__Cr_new_i32_ref_i32_0_i32_ref_i32_ref_155_854ba(*key, 0),
        );
        &raw mut (*((*this).array_() as *mut pair_const_i32_i32).add({
            let v_2 = (*this).size_;
            (*this).size_ = v_2.wrapping_add(1);
            v_2
        }))
        .second
    }
}

impl SmallMap_1524 {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, key: *const i32) -> *mut i32 {
        let compare = rt::room!(equal_to_i32);
        if Self::UsingFullMap(this) {
            return unordered_map_i32_i32::op_index(&raw mut (*this).map_.base, key);
        }
        // Search backwards to favor recently-added elements.
        let mut i = (*this).size_;
        while i > 0 {
            let index: usize = i.wrapping_sub(1);
            if compare.call((*((*this).array_() as *mut pair_const_i32_i32).add(index)).first, *key) {
                return &raw mut (*((*this).array_() as *mut pair_const_i32_i32).add(index)).second;
            }
            i = i.wrapping_sub(1);
        }
        if (*this).size_ == 4 {
            Self::ConvertToRealMap(this);
            return unordered_map_i32_i32::op_index(&raw mut (*this).map_.base, key);
        }
        rt::new_at(
            ((*this).array_() as *mut pair_const_i32_i32).add((*this).size_),
            pair_const_i32_i32::__Cr_new_i32_ref_i32_0_i32_ref_i32_ref_155_854ba(*key, 0),
        );
        &raw mut (*((*this).array_() as *mut pair_const_i32_i32).add({
            let v_2 = (*this).size_;
            (*this).size_ = v_2.wrapping_add(1);
            v_2
        }))
        .second
    }
}

impl SmallMap_a279 {
    // Invalidates iterators.
    #[inline]
    pub unsafe fn insert(this: *mut Self, x: *const pair_const_i32_i32) -> __Cr_pair_iterator_bool_e06eb {
        let compare = rt::room!(equal_to_i32);
        if Self::UsingFullMap(this) {
            let ret_ = unordered_map_i32_i32::__Cr_insert_pair_const_i32_i32_ref_24cac(&raw mut (*this).map_, x);
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_0b6ef(
                SmallMap_a279_iterator::new___hash_map_iterator_cdbb_ref(ret_.first),
                ret_.second,
            );
        }
        for i in 0..(*this).size_ {
            if compare.call((*((*this).array_() as *mut pair_const_i32_i32).add(i)).first, (*x).first) {
                return __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_efaf1(
                    SmallMap_a279_iterator::new_pair_const_i32_i32_ptr(
                        ((*this).array_() as *mut pair_const_i32_i32).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size_ == 4 {
            Self::ConvertToRealMap(this);
            let ret_ = unordered_map_i32_i32::__Cr_insert_pair_const_i32_i32_ref_24cac(&raw mut (*this).map_, x);
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_0b6ef(
                SmallMap_a279_iterator::new___hash_map_iterator_cdbb_ref(ret_.first),
                ret_.second,
            );
        }
        rt::new_at(((*this).array_() as *mut pair_const_i32_i32).add((*this).size_), *x);
        __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_efaf1(
            SmallMap_a279_iterator::new_pair_const_i32_i32_ptr(((*this).array_() as *mut pair_const_i32_i32).add({
                let v_2 = (*this).size_;
                (*this).size_ = v_2.wrapping_add(1);
                v_2
            })),
            true,
        )
    }

    // Invalidates iterators.
    #[inline]
    pub unsafe fn insert_1b7b(this: *mut Self, mut f: __hash_map_iterator_cdbb, l: __hash_map_iterator_cdbb) {
        while !op_eq___hash_map_iterator_cdbb_ref(f, l) {
            Self::insert(this, f.op_deref());
            __hash_map_iterator_cdbb::op_inc(&raw mut f);
        }
    }
}

impl SmallMap_3b85 {
    // Invalidates iterators.
    #[inline]
    pub unsafe fn emplace_usize_ref_MoveOnlyType_usize(
        this: *mut Self,
        args: *mut usize,
        args_2: *mut MoveOnlyType_usize,
    ) -> __Cr_pair_iterator_bool_cfabd {
        let mut compare = rt::room!(select_equal_key_map_usize_MoveOnlyType_usize_0_equal_key);
        if Self::UsingFullMap(this) {
            let ret_ = map_usize_MoveOnlyType_usize::emplace_usize_ref_MoveOnlyType_usize((*this).map_(), args, args_2);
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_e8ecc(
                SmallMap_3b85_iterator::new(ret_.first),
                ret_.second,
            );
        }
        let mut x = rt::room!(pair_const_usize_MoveOnlyType_usize);
        pair_const_usize_MoveOnlyType_usize::ctor_usize_ref_MoveOnlyType_usize_0(&raw mut x, *args, args_2);
        for i in 0..(*this).size_ {
            if select_equal_key_map_usize_MoveOnlyType_usize_0_equal_key::call(
                &raw mut compare,
                (*(&raw mut (*this).array_ as *mut pair_const_usize_MoveOnlyType_usize).add(i)).first,
                x.first,
            ) {
                return __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_2460d(
                    SmallMap_3b85_iterator::new_pair_const_usize_MoveOnlyType_usize_ptr(
                        (&raw mut (*this).array_ as *mut pair_const_usize_MoveOnlyType_usize).add(i),
                    ),
                    false,
                );
            }
        }
        if (*this).size_ == 4 {
            Self::ConvertToRealMap(this);
            let ret_ = map_usize_MoveOnlyType_usize::emplace_fb9c((*this).map_(), &raw mut x);
            return __Cr_make_pair_iterator_bool_ref_iterator_ref_bool_ref_525_e8ecc(
                SmallMap_3b85_iterator::new(ret_.first),
                ret_.second,
            );
        }
        let p_1 = (&raw mut (*this).array_ as *mut pair_const_usize_MoveOnlyType_usize).add((*this).size_);
        pair_const_usize_MoveOnlyType_usize::ctor(p_1, &raw mut x);
        p_1;
        let v_2 = (*this).size_;
        (*this).size_ = v_2.wrapping_add(1);
        __Cr_make_pair_iterator_bool_iterator_ref_bool_ref_525_2460d(
            SmallMap_3b85_iterator::new_pair_const_usize_MoveOnlyType_usize_ptr(
                (&raw mut (*this).array_ as *mut pair_const_usize_MoveOnlyType_usize).add(v_2),
            ),
            true,
        )
    }
}

impl SmallMap_map_i32_i32_4_equal_to_i32 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> SmallMap_map_i32_i32_4_equal_to_i32_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_map_i32_i32_4_equal_to_i32_iterator::new___map_iterator_8192_ref(map_i32_i32::begin(
                (*this).map_(),
            ))
        } else {
            SmallMap_map_i32_i32_4_equal_to_i32_iterator::new(&raw mut (*this).array_ as *mut pair_const_i32_i32)
        }
    }
}

impl SmallMap_38ac {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> SmallMap_38ac_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_38ac_iterator::new(map_i32_MoveOnlyType_i32::begin(&raw mut (*this).map_))
        } else {
            SmallMap_38ac_iterator::new_pair_const_i32_MoveOnlyType_i32_ptr(
                (*this).array_() as *mut pair_const_i32_MoveOnlyType_i32
            )
        }
    }
}

impl SmallMap_fb36 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> SmallMap_fb36_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_fb36_iterator::new(map_string_CapturedOperation::begin((*this).map_()))
        } else {
            SmallMap_fb36_iterator::new_pair_const_string_CapturedOperation_ptr(
                &raw mut (*this).array_ as *mut pair_const_string_CapturedOperation,
            )
        }
    }
}

impl SmallMap_a279 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> SmallMap_a279_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_a279_iterator::new___hash_map_iterator_cdbb_ref(unordered_map_i32_i32::begin(
                &raw mut (*this).map_,
            ))
        } else {
            SmallMap_a279_iterator::new_pair_const_i32_i32_ptr((*this).array_() as *mut pair_const_i32_i32)
        }
    }
}

impl SmallMap_16a0 {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> SmallMap_16a0_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_16a0_iterator::new___hash_map_iterator_2f15_ref(unordered_map_string_i32::begin((*this).map_()))
        } else {
            SmallMap_16a0_iterator::new_pair_const_string_i32_ptr((*this).array_() as *mut pair_const_string_i32)
        }
    }
}

impl SmallMap_a279 {
    #[inline]
    pub unsafe fn begin_const(this: *const Self) -> SmallMap_a279_const_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_a279_const_iterator::new___hash_map_const_iterator_d820_ref(unordered_map_i32_i32::begin_const(
                &raw const (*this).map_,
            ))
        } else {
            SmallMap_a279_const_iterator::new_pair_const_i32_i32_ptr((*this).array_() as *const pair_const_i32_i32)
        }
    }
}

impl SmallMap_map_i32_i32_4_equal_to_i32 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> SmallMap_map_i32_i32_4_equal_to_i32_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_map_i32_i32_4_equal_to_i32_iterator::new___map_iterator_8192_ref(map_i32_i32::end((*this).map_()))
        } else {
            SmallMap_map_i32_i32_4_equal_to_i32_iterator::new(
                (&raw mut (*this).array_ as *mut pair_const_i32_i32).add((*this).size_),
            )
        }
    }
}

impl SmallMap_38ac {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> SmallMap_38ac_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_38ac_iterator::new(map_i32_MoveOnlyType_i32::end(&raw mut (*this).map_))
        } else {
            SmallMap_38ac_iterator::new_pair_const_i32_MoveOnlyType_i32_ptr(
                ((*this).array_() as *mut pair_const_i32_MoveOnlyType_i32).add((*this).size_),
            )
        }
    }
}

impl SmallMap_fb36 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> SmallMap_fb36_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_fb36_iterator::new(map_string_CapturedOperation::end((*this).map_()))
        } else {
            SmallMap_fb36_iterator::new_pair_const_string_CapturedOperation_ptr(
                (&raw mut (*this).array_ as *mut pair_const_string_CapturedOperation).add((*this).size_),
            )
        }
    }
}

impl SmallMap_3b85 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> SmallMap_3b85_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_3b85_iterator::new(map_usize_MoveOnlyType_usize::end((*this).map_()))
        } else {
            SmallMap_3b85_iterator::new_pair_const_usize_MoveOnlyType_usize_ptr(
                (&raw mut (*this).array_ as *mut pair_const_usize_MoveOnlyType_usize).add((*this).size_),
            )
        }
    }
}

impl SmallMap_a279 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> SmallMap_a279_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_a279_iterator::new___hash_map_iterator_cdbb_ref(unordered_map_i32_i32::end(&raw mut (*this).map_))
        } else {
            SmallMap_a279_iterator::new_pair_const_i32_i32_ptr(
                ((*this).array_() as *mut pair_const_i32_i32).add((*this).size_),
            )
        }
    }
}

impl SmallMap_16a0 {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> SmallMap_16a0_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_16a0_iterator::new___hash_map_iterator_2f15_ref(unordered_map_string_i32::end((*this).map_()))
        } else {
            SmallMap_16a0_iterator::new_pair_const_string_i32_ptr(
                ((*this).array_() as *mut pair_const_string_i32).add((*this).size_),
            )
        }
    }
}

impl SmallMap_a279 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> SmallMap_a279_const_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_a279_const_iterator::new___hash_map_const_iterator_d820_ref(unordered_map_i32_i32::end_const(
                &raw const (*this).map_,
            ))
        } else {
            SmallMap_a279_const_iterator::new_pair_const_i32_i32_ptr(
                ((*this).array_() as *const pair_const_i32_i32).add((*this).size_),
            )
        }
    }
}

impl SmallMap_16a0 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> SmallMap_16a0_const_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_16a0_const_iterator::new___hash_map_const_iterator_8443_ref(unordered_map_string_i32::end_const(
                (*this).map_(),
            ))
        } else {
            SmallMap_16a0_const_iterator::new(((*this).array_() as *const pair_const_string_i32).add((*this).size_))
        }
    }
}

impl SmallMap_2dbe {
    #[inline]
    pub unsafe fn end(this: *const Self) -> SmallMap_2dbe_const_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_2dbe_const_iterator::new___hash_map_const_iterator_d820_ref(unordered_map_i32_i32::end_const(
                &raw const (*this).map_.base,
            ))
        } else {
            SmallMap_2dbe_const_iterator::new(((*this).array_() as *const pair_const_i32_i32).add((*this).size_))
        }
    }
}

impl SmallMap_1524 {
    #[inline]
    pub unsafe fn end(this: *const Self) -> SmallMap_1524_const_iterator {
        if Self::UsingFullMap(this) {
            SmallMap_1524_const_iterator::new___hash_map_const_iterator_d820_ref(unordered_map_i32_i32::end_const(
                &raw const (*this).map_.base,
            ))
        } else {
            SmallMap_1524_const_iterator::new(((*this).array_() as *const pair_const_i32_i32).add((*this).size_))
        }
    }
}

impl SmallMap_16a0 {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        if Self::UsingFullMap(this) {
            unordered_map_string_i32::dtor((*this).map_());
        } else {
            let mut i: usize = 0;
            while i < (*this).size_ {
                pair_const_string_i32::dtor(((*this).array_() as *mut pair_const_string_i32).add(i));
                i = i.wrapping_add(1);
            }
        }
        (*this).size_ = 0;
    }
}

impl SmallMap_38ac {
    // Invalidates iterators. Returns iterator following the last removed element.
    #[inline]
    pub unsafe fn erase(this: *mut Self, position: *const SmallMap_38ac_iterator) -> SmallMap_38ac_iterator {
        if Self::UsingFullMap(this) {
            return SmallMap_38ac_iterator::new(map_i32_MoveOnlyType_i32::erase(
                &raw mut (*this).map_,
                (*position).map_iter_,
            ));
        }
        let i =
            rt::ptr_diff((*position).array_iter_, (*this).array_() as *const pair_const_i32_MoveOnlyType_i32) as usize;
        let _cmp = CmpLEImpl_usize_usize(i, (*this).size_);
        rt::check!(_cmp, V8_Fatal, c"i <= size_");
        (*this).size_ = (*this).size_.wrapping_sub(1);
        if i != (*this).size_ {
            let p_1 = ((*this).array_() as *mut pair_const_i32_MoveOnlyType_i32).add(i);
            pair_const_i32_MoveOnlyType_i32::ctor(
                p_1,
                ((*this).array_() as *mut pair_const_i32_MoveOnlyType_i32).add((*this).size_),
            );
            p_1;
            return SmallMap_38ac_iterator::new_pair_const_i32_MoveOnlyType_i32_ptr(
                ((*this).array_() as *mut pair_const_i32_MoveOnlyType_i32).add(i),
            );
        }
        Self::end(this)
    }
}

impl SmallMap_16a0 {
    #[inline]
    pub unsafe fn erase_iterator_ref(
        this: *mut Self,
        position: *const SmallMap_16a0_iterator,
    ) -> SmallMap_16a0_iterator {
        if Self::UsingFullMap(this) {
            return SmallMap_16a0_iterator::new___hash_map_iterator_2f15_ref(unordered_map_string_i32::erase(
                (*this).map_(),
                (*position).map_iter_,
            ));
        }
        let i = rt::ptr_diff((*position).array_iter_, (*this).array_() as *const pair_const_string_i32) as usize;
        let _cmp = CmpLEImpl_usize_usize(i, (*this).size_);
        rt::check!(_cmp, V8_Fatal, c"i <= size_");
        pair_const_string_i32::dtor(((*this).array_() as *mut pair_const_string_i32).add(i));
        (*this).size_ = (*this).size_.wrapping_sub(1);
        if i != (*this).size_ {
            let p_1 = ((*this).array_() as *mut pair_const_string_i32).add(i);
            pair_const_string_i32::ctor(p_1, ((*this).array_() as *mut pair_const_string_i32).add((*this).size_));
            p_1;
            pair_const_string_i32::dtor(((*this).array_() as *mut pair_const_string_i32).add((*this).size_));
            return SmallMap_16a0_iterator::new_pair_const_string_i32_ptr(
                ((*this).array_() as *mut pair_const_string_i32).add(i),
            );
        }
        Self::end(this)
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, key: *const string) -> usize {
        let iter = Self::find(this, key);
        if SmallMap_16a0_iterator::op_eq(&raw const iter, Self::end(this)) {
            return 0;
        }
        Self::erase_iterator_ref(this, &raw const iter);
        1
    }

    #[inline]
    pub unsafe fn count(this: *const Self, key: *const string) -> usize {
        (if SmallMap_16a0_const_iterator::op_eq(&Self::find_const(this, key), &Self::end_const(this)) {
            0i32
        } else {
            1i32
        }) as usize
    }
}

impl SmallMap_2dbe {
    #[inline]
    pub unsafe fn count(this: *const Self, key: *const i32) -> usize {
        (if SmallMap_2dbe_const_iterator::op_eq(&Self::find(this, key), &Self::end(this)) { 0i32 } else { 1i32 })
            as usize
    }
}

impl SmallMap_1524 {
    #[inline]
    pub unsafe fn count(this: *const Self, key: *const i32) -> usize {
        (if SmallMap_1524_const_iterator::op_eq(&Self::find(this, key), &Self::end(this)) { 0i32 } else { 1i32 })
            as usize
    }
}

impl SmallMap_map_i32_i32_4_equal_to_i32 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::UsingFullMap(this) { map_i32_i32::size((*this).map_()) } else { (*this).size_ }
    }
}

impl SmallMap_map_i32_i32_4_equal_key {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::UsingFullMap(this) { map_i32_i32::size((*this).map_()) } else { (*this).size_ }
    }
}

impl SmallMap_38ac {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::UsingFullMap(this) { map_i32_MoveOnlyType_i32::size(&raw const (*this).map_) } else { (*this).size_ }
    }
}

impl SmallMap_3b85 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::UsingFullMap(this) { map_usize_MoveOnlyType_usize::size((*this).map_()) } else { (*this).size_ }
    }
}

impl SmallMap_a279 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::UsingFullMap(this) { unordered_map_i32_i32::size(&raw const (*this).map_) } else { (*this).size_ }
    }
}

impl SmallMap_16a0 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::UsingFullMap(this) { unordered_map_string_i32::size((*this).map_()) } else { (*this).size_ }
    }
}

impl SmallMap_2dbe {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::UsingFullMap(this) { unordered_map_i32_i32::size(&raw const (*this).map_.base) } else { (*this).size_ }
    }
}

impl SmallMap_1524 {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        if Self::UsingFullMap(this) { unordered_map_i32_i32::size(&raw const (*this).map_.base) } else { (*this).size_ }
    }
}

impl SmallMap_map_i32_i32_4_equal_to_i32 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        if Self::UsingFullMap(this) { map_i32_i32::empty((*this).map_()) } else { (*this).size_ == 0 }
    }
}

impl SmallMap_3b85 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        if Self::UsingFullMap(this) { map_usize_MoveOnlyType_usize::empty((*this).map_()) } else { (*this).size_ == 0 }
    }
}

impl SmallMap_a279 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        if Self::UsingFullMap(this) {
            unordered_map_i32_i32::empty(&raw const (*this).map_)
        } else {
            (*this).size_ == 0
        }
    }
}

impl SmallMap_16a0 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        if Self::UsingFullMap(this) { unordered_map_string_i32::empty((*this).map_()) } else { (*this).size_ == 0 }
    }
}

impl SmallMap_2dbe {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        if Self::UsingFullMap(this) {
            unordered_map_i32_i32::empty(&raw const (*this).map_.base)
        } else {
            (*this).size_ == 0
        }
    }
}

impl SmallMap_1524 {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        if Self::UsingFullMap(this) {
            unordered_map_i32_i32::empty(&raw const (*this).map_.base)
        } else {
            (*this).size_ == 0
        }
    }
}

impl SmallMap_map_i32_i32_4_equal_to_i32 {
    // Returns true if we have fallen back to using the underlying map
    // representation.
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == Self::kUsingFullMapSentinel }
}

impl SmallMap_map_i32_i32_4_equal_key {
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == Self::kUsingFullMapSentinel }
}

impl SmallMap_38ac {
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == Self::kUsingFullMapSentinel }
}

impl SmallMap_map_i32_Block_ptr_8_equal_key {
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == Self::kUsingFullMapSentinel }
}

impl SmallMap_fb36 {
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == Self::kUsingFullMapSentinel }
}

impl SmallMap_3b85 {
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == Self::kUsingFullMapSentinel }
}

impl SmallMap_a279 {
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == Self::kUsingFullMapSentinel }
}

impl SmallMap_16a0 {
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == Self::kUsingFullMapSentinel }
}

impl SmallMap_2dbe {
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == Self::kUsingFullMapSentinel }
}

impl SmallMap_1524 {
    #[inline]
    pub unsafe fn UsingFullMap(this: *const Self) -> bool { (*this).size_ == Self::kUsingFullMapSentinel }
}

impl SmallMap_map_i32_Block_ptr_8_equal_key {
    #[inline(always)]
    pub unsafe fn map(this: *mut Self) -> *mut map_i32_Block_ptr {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        (*this).map_()
    }
}

impl SmallMap_3b85 {
    #[inline(always)]
    pub unsafe fn map(this: *mut Self) -> *mut map_usize_MoveOnlyType_usize {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        (*this).map_()
    }
}

impl SmallMap_a279 {
    #[inline(always)]
    pub unsafe fn map(this: *mut Self) -> *mut unordered_map_i32_i32 {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        &raw mut (*this).map_
    }
}

impl SmallMap_16a0 {
    #[inline(always)]
    pub unsafe fn map(this: *mut Self) -> *mut unordered_map_string_i32 {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        (*this).map_()
    }
}

impl SmallMap_fb36 {
    #[inline(always)]
    pub unsafe fn map(this: *const Self) -> *const map_string_CapturedOperation {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        (*this).map_()
    }
}

impl SmallMap_a279 {
    #[inline(always)]
    pub unsafe fn map_const(this: *const Self) -> *const unordered_map_i32_i32 {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        &raw const (*this).map_
    }
}

impl SmallMap_16a0 {
    #[inline(always)]
    pub unsafe fn map_const(this: *const Self) -> *const unordered_map_string_i32 {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        (*this).map_()
    }
}

impl SmallMap_2dbe {
    #[inline(always)]
    pub unsafe fn map(this: *const Self) -> *const unordered_map_add_item {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        &raw const (*this).map_
    }
}

impl SmallMap_1524 {
    #[inline(always)]
    pub unsafe fn map(this: *const Self) -> *const unordered_map_add_item {
        rt::check!(Self::UsingFullMap(this), V8_Fatal, c"UsingFullMap()");
        &raw const (*this).map_
    }
}

impl SmallMap_map_i32_i32_4_equal_to_i32 {
    #[inline(never)]
    pub unsafe fn ConvertToRealMap(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMap_map_i32_i32_4_equal_to_i32_ConvertToRealMap_Storage::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair_const_i32_i32).add(i),
                *(&raw mut (*this).array_ as *mut pair_const_i32_i32).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = Self::kUsingFullMapSentinel;
        (*this).functor_.call((*this).map_());
        // Insert elements into it.
        for i in 0..4usize {
            map_i32_i32::insert((*this).map_(), (&raw mut temp.array as *mut pair_const_i32_i32).add(i));
        }
    }
}

impl SmallMap_38ac {
    #[inline(never)]
    pub unsafe fn ConvertToRealMap(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMap_38ac_ConvertToRealMap_Storage::new();
        // Move the current elements into a temporary array.
        for i in 0..2usize {
            let p_1 = (&raw mut temp.array as *mut pair_const_i32_MoveOnlyType_i32).add(i);
            pair_const_i32_MoveOnlyType_i32::ctor(
                p_1,
                ((*this).array_() as *mut pair_const_i32_MoveOnlyType_i32).add(i),
            );
            p_1;
        }
        // Initialize the map.
        (*this).size_ = Self::kUsingFullMapSentinel;
        (*this).functor_.call(&raw mut (*this).map_);
        // Insert elements into it.
        for i in 0..2usize {
            map_i32_MoveOnlyType_i32::insert(
                &raw mut (*this).map_,
                (&raw mut temp.array as *mut pair_const_i32_MoveOnlyType_i32).add(i),
            );
        }
    }
}

impl SmallMap_map_i32_Block_ptr_8_equal_key {
    #[inline(never)]
    pub unsafe fn ConvertToRealMap(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMap_map_i32_Block_ptr_8_equal_key_ConvertToRealMap_Storage::new();
        // Move the current elements into a temporary array.
        for i in 0..8usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair_const_i32_Block_ptr).add(i),
                *((*this).array_() as *mut pair_const_i32_Block_ptr).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = Self::kUsingFullMapSentinel;
        (*this).functor_.call((*this).map_());
        // Insert elements into it.
        for i in 0..8usize {
            map_i32_Block_ptr::insert((*this).map_(), (&raw mut temp.array as *mut pair_const_i32_Block_ptr).add(i));
        }
    }
}

impl SmallMap_fb36 {
    #[inline(never)]
    pub unsafe fn ConvertToRealMap(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        rt::large!(temp, SmallMap_fb36_ConvertToRealMap_Storage);
        SmallMap_fb36_ConvertToRealMap_Storage::ctor(temp);
        let _temp = rt::guard(temp);
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            let p_1 = (&raw mut (*temp).array as *mut pair_const_string_CapturedOperation).add(i);
            pair_const_string_CapturedOperation::ctor(
                p_1,
                (&raw mut (*this).array_ as *mut pair_const_string_CapturedOperation).add(i),
            );
            p_1;
            pair_const_string_CapturedOperation::dtor(
                (&raw mut (*this).array_ as *mut pair_const_string_CapturedOperation).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = Self::kUsingFullMapSentinel;
        (*this).functor_.call((*this).map_());
        // Insert elements into it.
        for i in 0..4usize {
            map_string_CapturedOperation::insert(
                (*this).map_(),
                (&raw mut (*temp).array as *mut pair_const_string_CapturedOperation).add(i),
            );
            pair_const_string_CapturedOperation::dtor(
                (&raw mut (*temp).array as *mut pair_const_string_CapturedOperation).add(i),
            );
        }
    }
}

impl SmallMap_3b85 {
    #[inline(never)]
    pub unsafe fn ConvertToRealMap(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMap_3b85_ConvertToRealMap_Storage::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            let p_1 = (&raw mut temp.array as *mut pair_const_usize_MoveOnlyType_usize).add(i);
            pair_const_usize_MoveOnlyType_usize::ctor(
                p_1,
                (&raw mut (*this).array_ as *mut pair_const_usize_MoveOnlyType_usize).add(i),
            );
            p_1;
        }
        // Initialize the map.
        (*this).size_ = Self::kUsingFullMapSentinel;
        (*this).functor_.call((*this).map_());
        // Insert elements into it.
        for i in 0..4usize {
            map_usize_MoveOnlyType_usize::insert(
                (*this).map_(),
                (&raw mut temp.array as *mut pair_const_usize_MoveOnlyType_usize).add(i),
            );
        }
    }
}

impl SmallMap_a279 {
    #[inline(never)]
    pub unsafe fn ConvertToRealMap(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMap_a279_ConvertToRealMap_Storage::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair_const_i32_i32).add(i),
                *((*this).array_() as *mut pair_const_i32_i32).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = Self::kUsingFullMapSentinel;
        (*this).functor_.call(&raw mut (*this).map_);
        // Insert elements into it.
        for i in 0..4usize {
            unordered_map_i32_i32::__Cr_insert_pair_const_i32_i32_ref_427ca(
                &raw mut (*this).map_,
                (&raw mut temp.array as *mut pair_const_i32_i32).add(i),
            );
        }
    }
}

impl SmallMap_16a0 {
    #[inline(never)]
    pub unsafe fn ConvertToRealMap(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMap_16a0_ConvertToRealMap_Storage::new();
        let _temp = rt::guard(&raw mut temp);
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            let p_1 = (&raw mut temp.array as *mut pair_const_string_i32).add(i);
            pair_const_string_i32::ctor(p_1, ((*this).array_() as *mut pair_const_string_i32).add(i));
            p_1;
            pair_const_string_i32::dtor(((*this).array_() as *mut pair_const_string_i32).add(i));
        }
        // Initialize the map.
        (*this).size_ = Self::kUsingFullMapSentinel;
        (*this).functor_.call((*this).map_());
        // Insert elements into it.
        for i in 0..4usize {
            unordered_map_string_i32::insert(
                (*this).map_(),
                (&raw mut temp.array as *mut pair_const_string_i32).add(i),
            );
            pair_const_string_i32::dtor((&raw mut temp.array as *mut pair_const_string_i32).add(i));
        }
    }
}

impl SmallMap_2dbe {
    #[inline(never)]
    pub unsafe fn ConvertToRealMap(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMap_2dbe_ConvertToRealMap_Storage::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair_const_i32_i32).add(i),
                *((*this).array_() as *mut pair_const_i32_i32).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = Self::kUsingFullMapSentinel;
        unordered_map_add_item_initializer::call(&raw const (*this).functor_, &raw mut (*this).map_);
        // Insert elements into it.
        for i in 0..4usize {
            unordered_map_i32_i32::__Cr_insert_pair_const_i32_i32_ref_427ca(
                &raw mut (*this).map_.base,
                (&raw mut temp.array as *mut pair_const_i32_i32).add(i),
            );
        }
    }
}

impl SmallMap_1524 {
    #[inline(never)]
    pub unsafe fn ConvertToRealMap(this: *mut Self) {
        // Storage for the elements in the temporary array. This is intentionally
        // declared as a union to avoid having to default-construct |kArraySize|
        // elements, only to move construct over them in the initial loop.
        let mut temp = SmallMap_1524_ConvertToRealMap_Storage::new();
        // Move the current elements into a temporary array.
        for i in 0..4usize {
            rt::new_at(
                (&raw mut temp.array as *mut pair_const_i32_i32).add(i),
                *((*this).array_() as *mut pair_const_i32_i32).add(i),
            );
        }
        // Initialize the map.
        (*this).size_ = Self::kUsingFullMapSentinel;
        rt::known((*this).functor_)(&raw mut (*this).map_);
        // Insert elements into it.
        for i in 0..4usize {
            unordered_map_i32_i32::__Cr_insert_pair_const_i32_i32_ref_427ca(
                &raw mut (*this).map_.base,
                (&raw mut temp.array as *mut pair_const_i32_i32).add(i),
            );
        }
    }
}

// Storage for the elements in the temporary array. This is intentionally
// declared as a union to avoid having to default-construct |kArraySize|
// elements, only to move construct over them in the initial loop.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_fb36_ConvertToRealMap_Storage {
    pub array: [pair_const_string_CapturedOperation; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_16a0_ConvertToRealMap_Storage {
    pub array: [pair_const_string_i32; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_2dbe_ConvertToRealMap_Storage {
    pub array: [pair_const_i32_i32; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_1524_ConvertToRealMap_Storage {
    pub array: [pair_const_i32_i32; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_map_i32_i32_4_equal_to_i32_ConvertToRealMap_Storage {
    pub array: [pair_const_i32_i32; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_a279_ConvertToRealMap_Storage {
    pub array: [pair_const_i32_i32; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_3b85_ConvertToRealMap_Storage {
    pub array: [pair_const_usize_MoveOnlyType_usize; 4],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_38ac_ConvertToRealMap_Storage {
    pub array: [pair_const_i32_MoveOnlyType_i32; 2],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallMap_map_i32_Block_ptr_8_equal_key_ConvertToRealMap_Storage {
    pub array: [pair_const_i32_Block_ptr; 8],
}

impl rt::Destroy for SmallMap_16a0_ConvertToRealMap_Storage {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMap_16a0_ConvertToRealMap_Storage) {
        SmallMap_16a0_ConvertToRealMap_Storage::dtor(this)
    }
}

impl rt::Destroy for SmallMap_fb36_ConvertToRealMap_Storage {
    #[inline(always)]
    unsafe fn destroy(this: *mut SmallMap_fb36_ConvertToRealMap_Storage) {
        SmallMap_fb36_ConvertToRealMap_Storage::dtor(this)
    }
}

impl SmallMap_map_i32_i32_4_equal_to_i32_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn new() -> Self { Self { array: rt::room!([pair_const_i32_i32; 4]) } }
}

impl SmallMap_38ac_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn new() -> Self { Self { array: rt::room!([pair_const_i32_MoveOnlyType_i32; 2]) } }
}

impl SmallMap_map_i32_Block_ptr_8_equal_key_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn new() -> Self { Self { array: rt::room!([pair_const_i32_Block_ptr; 8]) } }
}

impl SmallMap_fb36_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {}
}

impl SmallMap_3b85_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn new() -> Self { Self { array: rt::room!([pair_const_usize_MoveOnlyType_usize; 4]) } }
}

impl SmallMap_a279_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn new() -> Self { Self { array: rt::room!([pair_const_i32_i32; 4]) } }
}

impl SmallMap_16a0_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn new() -> Self { Self { array: rt::room!([pair_const_string_i32; 4]) } }
}

impl SmallMap_2dbe_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn new() -> Self { Self { array: rt::room!([pair_const_i32_i32; 4]) } }
}

impl SmallMap_1524_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn new() -> Self { Self { array: rt::room!([pair_const_i32_i32; 4]) } }
}

impl SmallMap_fb36_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl SmallMap_16a0_ConvertToRealMap_Storage {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

impl SmallMap_a279 {
    // Helpers for constructors and destructors.
    #[inline]
    pub unsafe fn InitFrom(this: *mut Self, src: *const Self) {
        (*this).size_ = (*src).size_;
        if Self::UsingFullMap(src) {
            (*this).functor_.call(&raw mut (*this).map_);
            unordered_map_i32_i32::op_assign(&raw mut (*this).map_, &raw const (*src).map_);
        } else {
            let mut i: usize = 0;
            while i < (*this).size_ {
                rt::new_at(
                    ((*this).array_() as *mut pair_const_i32_i32).add(i),
                    *((*src).array_() as *const pair_const_i32_i32).add(i),
                );
                i = i.wrapping_add(1);
            }
        }
    }
}

impl SmallMap_map_i32_i32_4_equal_to_i32 {
    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::UsingFullMap(this) {
            map_i32_i32::dtor((*this).map_());
        }
    }
}

impl SmallMap_map_i32_i32_4_equal_key {
    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::UsingFullMap(this) {
            map_i32_i32::dtor((*this).map_());
        }
    }
}

impl SmallMap_38ac {
    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::UsingFullMap(this) {
            map_i32_MoveOnlyType_i32::dtor(&raw mut (*this).map_);
        }
    }
}

impl SmallMap_map_i32_Block_ptr_8_equal_key {
    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::UsingFullMap(this) {
            map_i32_Block_ptr::dtor((*this).map_());
        }
    }
}

impl SmallMap_fb36 {
    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::UsingFullMap(this) {
            map_string_CapturedOperation::dtor((*this).map_());
        } else {
            let mut i: usize = 0;
            while i < (*this).size_ {
                pair_const_string_CapturedOperation::dtor(
                    (&raw mut (*this).array_ as *mut pair_const_string_CapturedOperation).add(i),
                );
                i = i.wrapping_add(1);
            }
        }
    }
}

impl SmallMap_3b85 {
    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::UsingFullMap(this) {
            map_usize_MoveOnlyType_usize::dtor((*this).map_());
        }
    }
}

impl SmallMap_a279 {
    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::UsingFullMap(this) {
            unordered_map_i32_i32::dtor(&raw mut (*this).map_);
        }
    }
}

impl SmallMap_16a0 {
    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::UsingFullMap(this) {
            unordered_map_string_i32::dtor((*this).map_());
        } else {
            let mut i: usize = 0;
            while i < (*this).size_ {
                pair_const_string_i32::dtor(((*this).array_() as *mut pair_const_string_i32).add(i));
                i = i.wrapping_add(1);
            }
        }
    }
}

impl SmallMap_2dbe {
    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::UsingFullMap(this) {
            unordered_map_add_item::dtor(&raw mut (*this).map_);
        }
    }
}

impl SmallMap_1524 {
    #[inline]
    pub unsafe fn Destroy(this: *mut Self) {
        if Self::UsingFullMap(this) {
            unordered_map_add_item::dtor(&raw mut (*this).map_);
        }
    }
}
