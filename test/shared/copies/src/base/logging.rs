// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_Object, Tagged_Smi, Tagged_Union_String__Undefined, internal_Tagged_c3d49,
};

#[inline(always)]
pub unsafe fn CmpEQImpl_const_i8_ptr_string_ref(lhs: *const i8, rhs: *const string) -> bool {
    op_eq_i8_char_traits_i8_allocator_i8(rhs, lhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_string_ref_string_ref(lhs: *const string, rhs: *const string) -> bool {
    op_eq_i8_char_traits_i8_allocator_i8_string_ref(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_string_view_ref_const_i8_ptr(
    lhs: basic_string_view<i8, char_traits_i8>,
    rhs: *const i8,
) -> bool {
    op_eq_i8_char_traits_i8_1(lhs, basic_string_view::<i8, char_traits_i8>::__Cr_new_i8_ptr_1bb49(rhs))
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(lhs: Tagged_Smi, rhs: Tagged_Object) -> bool {
    lhs.base.op_eq::<1>(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(lhs: Tagged_Smi, rhs: Tagged_Smi) -> bool {
    lhs.base.op_eq::<1>(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_cac3(
    lhs: internal_Tagged_c3d49<String_, Tagged_HeapObject>,
    rhs: Tagged_Union_String__Undefined,
) -> bool {
    lhs.base.base.op_eq::<1>(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_f64_i32(lhs: f64, rhs: i32) -> bool { lhs == rhs as f64 }

#[inline(always)]
pub unsafe fn CmpEQImpl_f64_u32(lhs: f64, rhs: u32) -> bool { lhs == rhs as f64 }

#[inline(always)]
pub unsafe fn CmpEQImpl_f32_f64(lhs: f32, rhs: f64) -> bool { lhs as f64 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_i16(lhs: i32, rhs: i16) -> bool { lhs == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_u32_f64(lhs: u32, rhs: f64) -> bool { lhs as f64 == rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_0ad5(
    lhs: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
    rhs: internal_Tagged_c3d49<FixedArray, Tagged_HeapObject>,
) -> bool {
    lhs.base.base.op_ne::<1>(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpNEImpl_isize_isize(lhs: isize, rhs: isize) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_f64_f64(lhs: f64, rhs: f64) -> bool { lhs < rhs }

#[inline(always)]
pub unsafe fn CmpGEImpl_f64_f64(lhs: f64, rhs: f64) -> bool { lhs >= rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i8_u16(lhs: i8, rhs: u16) -> bool { lhs >= 0 && lhs as u8 as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_u8(lhs: i32, rhs: u8) -> bool { lhs >= 0 && lhs as u32 == rhs as u32 }
