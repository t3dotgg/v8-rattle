// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::include::v8_callbacks::GCCallbackFlags;
use crate::include::v8_local_handle::Local_Context;
use crate::include::v8_script::{Module_Status, ScriptCompiler_InMemoryCacheResult};
use crate::lib::string::{op_eq_i8_char_traits_i8_allocator_i8, op_eq_i8_char_traits_i8_allocator_i8_string_ref, string};
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::src::objects::feedback_vector::FeedbackSlotKind;
use crate::src::objects::tagged::{
    Tagged_FixedArray, Tagged_NativeContext, Tagged_Object, Tagged_Smi, Tagged_String_, Tagged_Union_String__Undefined,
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
pub unsafe fn CmpEQImpl_string_view_ref_const_i8_ptr(lhs: string_view, rhs: *const i8) -> bool {
    op_eq_i8_char_traits_i8_1(lhs, string_view::__Cr_new_i8_ptr_1bb49(rhs))
}

#[inline(always)]
pub unsafe fn CmpEQImpl_12b8(lhs: *const Local_Context, rhs: *const Local_Context) -> bool {
    Local_Context::op_eq_Context(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_f7ec(lhs: Tagged_FixedArray, rhs: Tagged_FixedArray) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_c160(lhs: Tagged_NativeContext, rhs: Tagged_NativeContext) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Tagged_Smi_ref_Tagged_Object_ref(lhs: Tagged_Smi, rhs: Tagged_Object) -> bool {
    lhs.base.op_eq_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Tagged_Smi_ref_Tagged_Smi_ref(lhs: Tagged_Smi, rhs: Tagged_Smi) -> bool {
    lhs.base.op_eq_1_usize(rhs.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_cac3(lhs: Tagged_String_, rhs: Tagged_Union_String__Undefined) -> bool {
    lhs.base.base.op_eq_1_usize(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_f64_f64(lhs: f64, rhs: f64) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_f64_i32(lhs: f64, rhs: i32) -> bool { lhs == rhs as f64 }

#[inline(always)]
pub unsafe fn CmpEQImpl_f64_u32(lhs: f64, rhs: u32) -> bool { lhs == rhs as f64 }

#[inline(always)]
pub unsafe fn CmpEQImpl_f32_f64(lhs: f32, rhs: f64) -> bool { lhs as f64 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_f32_f32(lhs: f32, rhs: f32) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_ptr_void_ptr(lhs: *mut i32, rhs: *mut rt::c_void) -> bool { lhs as *mut rt::c_void == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_i16(lhs: i32, rhs: i16) -> bool { lhs == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_mutrtcvoid_void_ptr(lhs: *mut rt::c_void, rhs: *mut rt::c_void) -> bool { rhs.is_null() }

#[inline(always)]
pub unsafe fn CmpEQImpl_u32_f64(lhs: u32, rhs: f64) -> bool { lhs as f64 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_GCCallbackFlags_GCCallbackFlags(lhs: GCCallbackFlags, rhs: GCCallbackFlags) -> bool {
    lhs as i32 == rhs as i32
}

#[inline(always)]
pub unsafe fn CmpEQImpl_Status_Status(lhs: Module_Status, rhs: Module_Status) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_34ac(lhs: ScriptCompiler_InMemoryCacheResult, rhs: ScriptCompiler_InMemoryCacheResult) -> bool {
    lhs == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_FeedbackSlotKind_073e(lhs: FeedbackSlotKind, rhs: FeedbackSlotKind) -> bool { lhs == rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_0ad5(lhs: Tagged_FixedArray, rhs: Tagged_FixedArray) -> bool {
    lhs.base.base.op_ne_1_usize(rhs.base.base)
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
