// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/logging.h

use crate::include::v8_isolate::IsolateGroup;
use crate::include::v8_metrics::Recorder_ContextId;
use crate::include::v8_primitive::{String__ExternalOneByteStringResource, String__ExternalStringResourceBase};
use crate::include::v8_profiler::{CpuProfileNode, HeapSnapshot};
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::comparison::op_eq_string_allocator_string;
use crate::lib::__vector::vector::vector_string;
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::opaque::GCEpochTag;
use crate::src::base::logging::CmpEQImpl_isize;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::compiler::opcodes::IrOpcode_Value;
use crate::src::objects::map::Map;
use crate::src::objects::tagged::{
    Tagged_HeapObject, Tagged_Object, Tagged_Union_JSReceiver_Undefined, internal_Tagged_351e1, internal_Tagged_c3d49,
};
use crate::src::objects::union::Union_JSReceiver_Map_Tuple2_TheHole;
use crate::src::profiler::profile_generator::CpuProfile;
use crate::test_::cctest::cctest::InitializationState;
use crate::test_::cctest::copies::lib::__optional::comparison::op_eq_usize_usize_0;
use crate::test_::cctest::test_api::{ContextId, TestOneByteResource, TestResource};
use crate::test_::shared::copies::src::base::strong_alias::op_cmp;

#[inline(always)]
pub unsafe fn CmpEQImpl_e1a0(lhs: *mut TestOneByteResource, rhs: *mut String__ExternalStringResourceBase) -> bool {
    &raw mut (*lhs).base.base == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_TestResource_ptr_e3f4(
    lhs: *mut TestResource,
    rhs: *mut String__ExternalStringResourceBase,
) -> bool {
    &raw mut (*lhs).base.base == rhs
}

#[inline(always)]
pub unsafe fn CmpEQImpl_string_view_ref_string_view_ref(
    lhs: basic_string_view<i8, char_traits_i8>,
    rhs: basic_string_view<i8, char_traits_i8>,
) -> bool {
    op_eq_i8_char_traits_i8_1(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_3735(lhs: *const vector_string, rhs: *const vector_string) -> bool {
    op_eq_string_allocator_string(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_71bf(lhs: *const CpuProfileNode, rhs: *mut rt::c_void) -> bool { lhs.is_null() }

#[inline(always)]
pub unsafe fn CmpEQImpl_IsolateGroup_ref_ecf4(lhs: *const IsolateGroup, rhs: *const IsolateGroup) -> bool {
    IsolateGroup::op_eq(lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_d0a2(
    lhs: *const String__ExternalStringResourceBase,
    rhs: *const String__ExternalOneByteStringResource,
) -> bool {
    lhs == rhs as *const String__ExternalStringResourceBase
}

#[inline(always)]
pub unsafe fn CmpEQImpl_88c5(
    lhs: *const String__ExternalStringResourceBase,
    rhs: *mut String__ExternalStringResourceBase,
) -> bool {
    lhs == rhs as *const String__ExternalStringResourceBase
}

#[inline(always)]
pub unsafe fn CmpEQImpl_TimeDelta_ref_TimeDelta_ref(lhs: TimeDelta, rhs: TimeDelta) -> bool { lhs.op_eq(rhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_ca60(lhs: Tagged_Object, rhs: Tagged_Union_JSReceiver_Undefined) -> bool {
    lhs.base.op_eq::<1>(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_cfbb(
    lhs: internal_Tagged_351e1<Union_JSReceiver_Map_Tuple2_TheHole, Tagged_HeapObject>,
    rhs: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
) -> bool {
    lhs.base.base.op_eq::<1>(rhs.base.base)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_ContextId_ref_ContextId_ref(lhs: Recorder_ContextId, rhs: Recorder_ContextId) -> bool {
    lhs.op_eq(rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_f64_usize(lhs: f64, rhs: usize) -> bool { lhs == rhs as f64 }

#[inline(always)]
pub unsafe fn CmpEQImpl_i32_i8(lhs: i32, rhs: i8) -> bool { lhs == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_i64_f64(lhs: i64, rhs: f64) -> bool { lhs as f64 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_isize_i64(lhs: isize, rhs: i64) -> bool { lhs as i64 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_mutrtcvoid_mutrtcvoid(lhs: *mut rt::c_void, rhs: *mut rt::c_void) -> bool {
    std::ptr::null_mut::<rt::c_void>() == std::ptr::null_mut::<rt::c_void>()
}

#[inline(always)]
pub unsafe fn CmpEQImpl_u8_u16(lhs: u8, rhs: u16) -> bool { lhs as i32 == rhs as i32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_u32_u8(lhs: u32, rhs: u8) -> bool { lhs == rhs as u32 }

#[inline(always)]
pub unsafe fn CmpEQImpl_usize_optional_usize_ref(lhs: usize, rhs: *const __Cr_optional_15d95<usize>) -> bool {
    op_eq_usize_usize_0(&raw const lhs, rhs)
}

#[inline(always)]
pub unsafe fn CmpEQImpl_usize_u64(lhs: usize, rhs: u64) -> bool { lhs as u64 == rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_46b7(lhs: InitializationState, rhs: InitializationState) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_1370(lhs: *const HeapSnapshot, rhs: *const HeapSnapshot) -> bool { lhs != rhs }

#[inline(always)]
pub unsafe fn CmpNEImpl_CpuProfile_ptr_mutrtcvoid(lhs: *mut CpuProfile, rhs: *mut rt::c_void) -> bool { !lhs.is_null() }

#[inline(always)]
pub unsafe fn CmpLEImpl_i32_f64(lhs: i32, rhs: f64) -> bool { lhs as f64 <= rhs }

#[inline(always)]
pub unsafe fn CmpLTImpl_GCEpoch_ref_GCEpoch_ref(
    lhs: StrongAlias<GCEpochTag, u32>,
    rhs: StrongAlias<GCEpochTag, u32>,
) -> bool {
    __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(op_cmp(lhs, rhs), _CmpUnspecifiedParam { _empty: 0 })
}

#[inline(always)]
pub unsafe fn CmpEQImpl_i64_usize(lhs: i64, rhs: usize) -> bool { lhs >= 0 && lhs as u64 == rhs as u64 }

#[inline(always)]
pub unsafe fn CmpEQImpl_i16_Value(lhs: i16, rhs: IrOpcode_Value) -> bool { lhs >= 0 && lhs as u16 as u32 == rhs }

#[inline(always)]
pub unsafe fn CmpEQImpl_ContextId_isize(lhs: ContextId, rhs: isize) -> bool { CmpEQImpl_isize(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_usize_i64(lhs: usize, rhs: i64) -> bool { CmpEQImpl_i64_usize(rhs, lhs) }

#[inline(always)]
pub unsafe fn CmpEQImpl_Value_i16(lhs: IrOpcode_Value, rhs: i16) -> bool { CmpEQImpl_i16_Value(rhs, lhs) }
