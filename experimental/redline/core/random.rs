// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/core/random.h

use crate::experimental::redline::copies::lib::__utility::pair::{pair_d135, pair_string_view_bool, pair_string_view_i32};
use crate::experimental::redline::copies::lib::__vector::vector::{
    __Cr_vector_Slot_60d2d, vector_8dc0, vector_BuiltinFunction, vector_BuiltinGlobal, vector_Candidate,
    vector_DiscoveredMember, vector_JsType, vector_MemberSlot, vector_NativeFunction, vector_Node_ptr,
    vector_PrivateName, vector_ViewInfo, vector_const_BuiltinGlobal_ptr, vector_const_KnownKey_ptr,
    vector_const_PrivateName_ptr, vector_const_Variable_ptr, vector_const_ViewInfo_ptr, vector_pair_string_view_bool,
    vector_pair_string_view_i32, vector_pair_string_view_string_view,
};
use crate::experimental::redline::copies::lib::initializer_list::{
    initializer_list_ImitationKind, initializer_list_JsType, initializer_list_LogicalOp, initializer_list_UnaryOp,
};
use crate::experimental::redline::core_::builder::{
    Builder_MemberSlot, Builder_Slot, JsType, KnownKey, PrivateName, Variable,
};
use crate::experimental::redline::core_::environment::{BuiltinFunction, BuiltinGlobal, DiscoveredMember, NativeFunction};
use crate::experimental::redline::fast::ast::{LogicalOp, Node, UnaryOp};
use crate::experimental::redline::generators::codegen::CodeGen_BooleanMethodCall_Candidate;
use crate::experimental::redline::generators::shapes_generators::ImitationKind;
use crate::experimental::redline::generators::values_generators::ViewInfo;
use crate::lib::__vector::vector::vector_usize;
use crate::lib::initializer_list::initializer_list_const_i8_ptr;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__utility::pair::pair_string_view_string_view;
use crate::src::copies::lib::__vector::vector::{
    vector_const_i8_ptr, vector_f64, vector_i32, vector_isize, vector_string_view,
};
use crate::src::copies::lib::initializer_list::{initializer_list_f64, initializer_list_i8};

// Deterministic pseudo random generator (xoshiro256**). Every worker and
// every command owns one, seeded from the run seed, so that a run can be
// replayed from its event log.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Random {
    pub state_: [usize; 4],
}

impl Random {
    #[inline]
    pub unsafe fn new(seed: usize) -> Self {
        let mut this = Self { state_: rt::room!([usize; 4]) };
        Self::Seed(&raw mut this, seed);
        this
    }

    #[inline]
    pub unsafe fn Seed(this: *mut Self, mut seed: usize) {
        // splitmix64 to spread the seed over the state.
        for word in rt::each_in(&raw mut (*this).state_) {
            seed = (seed as u64).wrapping_add(0x9E3779B97F4A7C15) as usize;
            let mut z = seed;
            z = ((z ^ (z >> 30)) as u64).wrapping_mul(0xBF58476D1CE4E5B9) as usize;
            z = ((z ^ (z >> 27)) as u64).wrapping_mul(0x94D049BB133111EB) as usize;
            *word = z ^ (z >> 31);
        }
    }

    #[inline]
    pub unsafe fn Next(this: *mut Self) -> usize {
        let result: usize = Self::Rotl((*this).state_[1].wrapping_mul(5), 7).wrapping_mul(9);
        let t: usize = (*this).state_[1] << 17;
        (*this).state_[2] ^= (*this).state_[0];
        (*this).state_[3] ^= (*this).state_[1];
        (*this).state_[1] ^= (*this).state_[2];
        (*this).state_[0] ^= (*this).state_[3];
        (*this).state_[2] ^= t;
        (*this).state_[3] = Self::Rotl((*this).state_[3], 45);
        result
    }

    // Uniform in [0, n). n == 0 returns 0.
    #[inline]
    pub unsafe fn Uniform(this: *mut Self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        // Lemire's nearly divisionless method.
        let mut l: usize = 0;
        let mut h = Self::MulHigh(Self::Next(this), n, &raw mut l);
        if l < n {
            let t: usize = rt::rem(0usize.wrapping_sub(n), n);
            while l < t {
                h = Self::MulHigh(Self::Next(this), n, &raw mut l);
            }
        }
        h
    }

    #[inline]
    pub unsafe fn Index(this: *mut Self, n: usize) -> usize { Self::Uniform(this, n) }

    // Uniform in [lo, hi] (inclusive).
    #[inline]
    pub unsafe fn Range(this: *mut Self, lo: isize, hi: isize) -> isize {
        if hi <= lo {
            return lo;
        }
        let span: usize = (hi as usize).wrapping_sub(lo as usize);
        if span == usize::MAX {
            return Self::Next(this) as isize;
        }
        (lo as usize).wrapping_add(Self::Uniform(this, span.wrapping_add(1))) as isize
    }

    // Uniform in [0, 1).
    #[inline]
    pub unsafe fn Double(this: *mut Self) -> f64 { (Self::Next(this) >> 11) as f64 * 1.1102230246251565e-16 }

    #[inline]
    pub unsafe fn Chance(this: *mut Self, probability: f64) -> bool { Self::Double(this) < probability }

    #[inline]
    pub unsafe fn Coin(this: *mut Self) -> bool { (Self::Next(this) & 1) != 0 }

    #[inline]
    pub unsafe fn Pick_f64(this: *mut Self, items: *const vector_f64) -> *const f64 {
        vector_f64::op_index_const(items, Self::Index(this, vector_f64::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_BuiltinFunction(
        this: *mut Self,
        items: *const vector_BuiltinFunction,
    ) -> *const BuiltinFunction {
        vector_BuiltinFunction::op_index(items, Self::Index(this, vector_BuiltinFunction::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_BuiltinGlobal(this: *mut Self, items: *const vector_BuiltinGlobal) -> *const BuiltinGlobal {
        vector_BuiltinGlobal::op_index(items, Self::Index(this, vector_BuiltinGlobal::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_DiscoveredMember(
        this: *mut Self,
        items: *const vector_DiscoveredMember,
    ) -> *const DiscoveredMember {
        vector_DiscoveredMember::op_index(items, Self::Index(this, vector_DiscoveredMember::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_NativeFunction(this: *mut Self, items: *const vector_NativeFunction) -> *const NativeFunction {
        vector_NativeFunction::op_index(items, Self::Index(this, vector_NativeFunction::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_pair_string_view_string_view(
        this: *mut Self,
        items: *const vector_pair_string_view_string_view,
    ) -> *const pair_string_view_string_view {
        vector_pair_string_view_string_view::op_index(
            items,
            Self::Index(this, vector_pair_string_view_string_view::size(items)),
        )
    }

    #[inline]
    pub unsafe fn Pick_string_view(this: *mut Self, items: *const vector_string_view) -> *const string_view {
        vector_string_view::op_index_const(items, Self::Index(this, vector_string_view::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_Candidate(
        this: *mut Self,
        items: *mut vector_Candidate,
    ) -> *mut CodeGen_BooleanMethodCall_Candidate {
        vector_Candidate::op_index(items, Self::Index(this, vector_Candidate::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_const_i8_ptr(this: *mut Self, items: *mut vector_const_i8_ptr) -> *mut *const i8 {
        vector_const_i8_ptr::op_index(items, Self::Index(this, vector_const_i8_ptr::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_const_ViewInfo_ptr(
        this: *mut Self,
        items: *mut vector_const_ViewInfo_ptr,
    ) -> *mut *const ViewInfo {
        vector_const_ViewInfo_ptr::op_index(items, Self::Index(this, vector_const_ViewInfo_ptr::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_const_BuiltinGlobal_ptr(
        this: *mut Self,
        items: *mut vector_const_BuiltinGlobal_ptr,
    ) -> *mut *const BuiltinGlobal {
        vector_const_BuiltinGlobal_ptr::op_index(items, Self::Index(this, vector_const_BuiltinGlobal_ptr::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_const_KnownKey_ptr(
        this: *mut Self,
        items: *mut vector_const_KnownKey_ptr,
    ) -> *mut *const KnownKey {
        vector_const_KnownKey_ptr::op_index(items, Self::Index(this, vector_const_KnownKey_ptr::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_const_PrivateName_ptr(
        this: *mut Self,
        items: *mut vector_const_PrivateName_ptr,
    ) -> *mut *const PrivateName {
        vector_const_PrivateName_ptr::op_index(items, Self::Index(this, vector_const_PrivateName_ptr::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_const_Variable_ptr(
        this: *mut Self,
        items: *mut vector_const_Variable_ptr,
    ) -> *mut *const Variable {
        vector_const_Variable_ptr::op_index(items, Self::Index(this, vector_const_Variable_ptr::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_i32(this: *mut Self, items: *mut vector_i32) -> *mut i32 {
        vector_i32::op_index(items, Self::Index(this, vector_i32::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_isize(this: *mut Self, items: *mut vector_isize) -> *mut isize {
        vector_isize::op_index(items, Self::Index(this, vector_isize::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_ViewInfo(this: *mut Self, items: *mut vector_ViewInfo) -> *mut ViewInfo {
        vector_ViewInfo::op_index(items, Self::Index(this, vector_ViewInfo::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_MemberSlot(this: *mut Self, items: *mut vector_MemberSlot) -> *mut Builder_MemberSlot {
        vector_MemberSlot::op_index(items, Self::Index(this, vector_MemberSlot::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_Slot(this: *mut Self, items: *mut __Cr_vector_Slot_60d2d) -> *mut Builder_Slot {
        __Cr_vector_Slot_60d2d::op_index(items, Self::Index(this, __Cr_vector_Slot_60d2d::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_JsType(this: *mut Self, items: *mut vector_JsType) -> *mut JsType {
        vector_JsType::op_index(items, Self::Index(this, vector_JsType::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_PrivateName(this: *mut Self, items: *mut vector_PrivateName) -> *mut PrivateName {
        vector_PrivateName::op_index(items, Self::Index(this, vector_PrivateName::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_Node_ptr(this: *mut Self, items: *mut vector_Node_ptr) -> *mut *mut Node {
        vector_Node_ptr::op_index(items, Self::Index(this, vector_Node_ptr::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_73ad(this: *mut Self, items: *mut vector_8dc0) -> *mut pair_d135 {
        vector_8dc0::op_index(items, Self::Index(this, vector_8dc0::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_pair_string_view_bool(
        this: *mut Self,
        items: *mut vector_pair_string_view_bool,
    ) -> *mut pair_string_view_bool {
        vector_pair_string_view_bool::op_index(items, Self::Index(this, vector_pair_string_view_bool::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_pair_string_view_i32(
        this: *mut Self,
        items: *mut vector_pair_string_view_i32,
    ) -> *mut pair_string_view_i32 {
        vector_pair_string_view_i32::op_index(items, Self::Index(this, vector_pair_string_view_i32::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_string_view_83(this: *mut Self, items: *mut vector_string_view) -> *mut string_view {
        vector_string_view::op_index(items, Self::Index(this, vector_string_view::size(items)))
    }

    #[inline]
    pub unsafe fn Pick_usize(this: *mut Self, items: *mut vector_usize) -> *mut usize {
        vector_usize::__Cr_op_index_usize_9ebea(items, Self::Index(this, vector_usize::__Cr_size_const_9a6d6(items)))
    }

    #[inline]
    pub unsafe fn Pick_i8(this: *mut Self, items: initializer_list_i8) -> i8 {
        *items.begin().add(Self::Index(this, items.size()))
    }

    #[inline]
    pub unsafe fn Pick_const_i8_ptr_initializer_list_const_i8_ptr(
        this: *mut Self,
        items: initializer_list_const_i8_ptr,
    ) -> *const i8 {
        *items.begin().add(Self::Index(this, items.size()))
    }

    #[inline]
    pub unsafe fn Pick_f64_initializer_list_f64(this: *mut Self, items: initializer_list_f64) -> f64 {
        *items.begin().add(Self::Index(this, items.size()))
    }

    #[inline]
    pub unsafe fn Pick_ImitationKind(this: *mut Self, items: initializer_list_ImitationKind) -> ImitationKind {
        *items.begin().add(Self::Index(this, items.size()))
    }

    #[inline]
    pub unsafe fn Pick_JsType_initializer_list_JsType(this: *mut Self, items: initializer_list_JsType) -> JsType {
        *items.begin().add(Self::Index(this, items.size()))
    }

    #[inline]
    pub unsafe fn Pick_LogicalOp(this: *mut Self, items: initializer_list_LogicalOp) -> LogicalOp {
        *items.begin().add(Self::Index(this, items.size()))
    }

    #[inline]
    pub unsafe fn Pick_UnaryOp(this: *mut Self, items: initializer_list_UnaryOp) -> UnaryOp {
        *items.begin().add(Self::Index(this, items.size()))
    }

    // Index drawn with the given (non-negative) weights.
    #[inline]
    pub unsafe fn Weighted(this: *mut Self, weights: *const vector_f64) -> usize {
        let mut total: f64 = 0.0;
        let mut last_positive: usize = 0;
        for i in 0..vector_f64::size(weights) {
            total += *vector_f64::op_index_const(weights, i);
            if *vector_f64::op_index_const(weights, i) > 0.0 {
                last_positive = i;
            }
        }
        if total <= 0.0 {
            return Self::Index(this, vector_f64::size(weights));
        }
        let mut r: f64 = Self::Double(this) * total;
        for i in 0..vector_f64::size(weights) {
            if r < *vector_f64::op_index_const(weights, i) {
                return i;
            }
            r -= *vector_f64::op_index_const(weights, i);
        }
        last_positive
    }

    // Geometric-ish small count: 0 with probability 1-p, else 1 + ...
    #[inline]
    pub unsafe fn SmallCount(this: *mut Self, max: i32, continue_probability: f64) -> i32 {
        let mut n: i32 = 0;
        while n < max && Self::Chance(this, continue_probability) {
            n = n.wrapping_add(1);
        }
        n
    }

    // A fresh generator derived from this one (for sub-tasks that must not
    // disturb the main stream).
    #[inline]
    pub unsafe fn Fork(this: *mut Self) -> Self { Self::new(Self::Next(this)) }

    #[inline]
    pub unsafe fn Rotl(x: usize, k: i32) -> usize {
        x.wrapping_shl(k as u32) | x.wrapping_shr(64i32.wrapping_sub(k) as u32)
    }

    // Full 64 x 64 -> 128 bit product: returns the high 64 bits and writes
    // the low 64 bits to *lo. The portable branch is for 32-bit targets
    // (ia32, arm), which have no __uint128_t. Both branches give the same
    // result, so a seed gives the same run on every target.
    #[inline]
    pub unsafe fn MulHigh(a: usize, b: usize, lo: *mut usize) -> usize {
        let m: u128 = (a as u128).wrapping_mul(b as u128);
        *lo = m as usize;
        (m >> 64) as usize
    }
}
