// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::include::v8_script::{InMemoryCacheResult, ModuleStatus};
use crate::lib::string_view;
use crate::lib::string::{CharTraitsI8, basic_string, eq, eq_str};
use crate::lib::string_view::basic_string_view;
use crate::src::objects::feedback_vector::FeedbackSlotKind;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::string::String;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedStringUnion};

#[inline(always)]
pub unsafe fn cmp_eq_impl_str(lhs: *const i8, rhs: *const basic_string<i8>) -> bool { eq_str(rhs, lhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_string_2(lhs: *const basic_string<i8>, rhs: *const basic_string<i8>) -> bool { eq(lhs, rhs) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_string_view(lhs: basic_string_view<i8, CharTraitsI8>, rhs: *const i8) -> bool {
    string_view::eq(lhs, basic_string_view::<i8, CharTraitsI8>::from_s(rhs))
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_smi_object(lhs: TaggedSmi, rhs: TaggedObject) -> bool { lhs.base.eq(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_smi_smi(lhs: TaggedSmi, rhs: TaggedSmi) -> bool { lhs.base.eq(rhs.base) }

#[inline(always)]
pub unsafe fn cmp_eq_impl_string(lhs: Tagged<String>, rhs: TaggedStringUnion) -> bool {
    lhs.base.base.eq(rhs.base.base)
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_f64_i32(lhs: f64, rhs: i32) -> bool { lhs == rhs as f64 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_f64_u32(lhs: f64, rhs: u32) -> bool { lhs == rhs as f64 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_f32(lhs: f32, rhs: f64) -> bool { lhs as f64 == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i32(lhs: i32, rhs: i16) -> bool { lhs == rhs as i32 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_u32(lhs: u32, rhs: f64) -> bool { lhs as f64 == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_module_status(lhs: ModuleStatus, rhs: ModuleStatus) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_in_memory_cache_result(lhs: InMemoryCacheResult, rhs: InMemoryCacheResult) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn cmp_eq_impl_feedback_slot_kind(lhs: FeedbackSlotKind, rhs: FeedbackSlotKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn cmp_ne_impl_fixed_array(lhs: Tagged<FixedArray>, rhs: Tagged<FixedArray>) -> bool {
    lhs.base.base.ne(rhs.base.base)
}

#[inline(always)]
pub unsafe fn cmp_ne_impl_isize(lhs: isize, rhs: isize) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn cmp_lt_impl(lhs: f64, rhs: f64) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn cmp_ge_impl(lhs: f64, rhs: f64) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i8(lhs: i8, rhs: u16) -> bool { lhs >= 0 && lhs as u8 as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn cmp_eq_impl_i32_2(lhs: i32, rhs: u8) -> bool { lhs >= 0 && lhs as u32 == rhs as u32 }
