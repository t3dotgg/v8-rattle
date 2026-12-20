//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/comp.h

use crate::lib::__algorithm::comp::{__Cr___less_9257e, __equal_to};
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__utility::pair::{pair, pair_Node_ptr_ZoneCompactSet_MapRef};
use crate::lib::string::{
    basic_string, op_cmp_i8_char_traits_i8_allocator_i8_string_ref, op_eq_i8_char_traits_i8_allocator_i8_string_ref,
};
use crate::src::base::platform::time::TimeDelta;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::backend::register_allocator::{LifetimePosition, UseInterval};
use crate::src::compiler::load_elimination::LoadElimination_FieldInfo;
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::__utility::pair::{
    op_cmp_usize_usize_usize_usize, op_eq_const_Node_ptr_76cf, op_eq_const_Node_ptr_cca1,
};
use crate::src::debug::debug_coverage::SharedFunctionInfoAndCount;
use crate::src::flags::flags::FlagValue;
use crate::src::objects::slots::UnalignedSlot_Reference;
use crate::src::profiler::profile_generator::SourcePositionTable_SourcePositionTuple;
use crate::src::wasm::value_type::{CanonicalTypeIndex, ValueType};

impl __equal_to {
    #[inline]
    pub unsafe fn call_i8_i8(self, __x: i8, __y: i8) -> bool { __x == __y }

    #[inline]
    pub unsafe fn call_i8_u8(self, __x: i8, __y: u8) -> bool { __x as i32 == __y as i32 }

    #[inline]
    pub unsafe fn call_f64_f64(self, __x: f64, __y: f64) -> bool { __x == __y }

    #[inline]
    pub unsafe fn call_f32_f32(self, __x: f32, __y: f32) -> bool { __x == __y }

    #[inline]
    pub unsafe fn call_i32_i32(self, __x: i32, __y: i32) -> bool { __x == __y }

    #[inline]
    pub unsafe fn call_2166(
        self,
        __x: pair_Node_ptr_ZoneCompactSet_MapRef,
        __y: pair_Node_ptr_ZoneCompactSet_MapRef,
    ) -> bool {
        op_eq_const_Node_ptr_76cf(__x, __y)
    }

    #[inline]
    pub unsafe fn call_fc4d(
        self,
        __x: *const pair<*mut Node, LoadElimination_FieldInfo>,
        __y: *const pair<*mut Node, LoadElimination_FieldInfo>,
    ) -> bool {
        op_eq_const_Node_ptr_cca1(__x, __y)
    }

    #[inline]
    pub unsafe fn call_string_string(self, __x: *const basic_string<i8>, __y: *const basic_string<i8>) -> bool {
        op_eq_i8_char_traits_i8_allocator_i8_string_ref(__x, __y)
    }

    #[inline]
    pub unsafe fn call_u8_i8(self, __x: u8, __y: i8) -> bool { __x as i32 == __y as i32 }

    #[inline]
    pub unsafe fn call_u32_u32(self, __x: u32, __y: u32) -> bool { __x == __y }

    #[inline]
    pub unsafe fn call_usize_usize(self, __x: usize, __y: usize) -> bool { __x == __y }

    #[inline]
    pub unsafe fn call_u16_u16(self, __x: u16, __y: u16) -> bool { __x == __y }

    #[inline]
    pub unsafe fn call_MachineType_MachineType(self, __x: MachineType, __y: MachineType) -> bool { __x.op_eq(__y) }

    #[inline]
    pub unsafe fn call_OpIndex_OpIndex(self, __x: OpIndex, __y: OpIndex) -> bool { __x.op_eq(__y) }

    #[inline]
    pub unsafe fn call_ValueType_ValueType(self, __x: ValueType, __y: ValueType) -> bool { __x.op_eq(__y) }
}

impl __Cr___less_9257e {
    #[inline]
    pub unsafe fn call_f64_f64(self, __lhs: f64, __rhs: f64) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call_f64_Reference(self, __lhs: f64, __rhs: UnalignedSlot_Reference<f64>) -> bool {
        __lhs < __rhs.to_f64()
    }

    #[inline]
    pub unsafe fn call_f32_Reference(self, __lhs: f32, __rhs: UnalignedSlot_Reference<f32>) -> bool {
        __lhs < __rhs.to_f32()
    }

    #[inline]
    pub unsafe fn call_i32_Reference(self, __lhs: i32, __rhs: UnalignedSlot_Reference<i32>) -> bool {
        __lhs < __rhs.to_i32()
    }

    #[inline]
    pub unsafe fn call_isize_Reference(self, __lhs: isize, __rhs: UnalignedSlot_Reference<isize>) -> bool {
        __lhs < __rhs.to_isize()
    }

    #[inline]
    pub unsafe fn call_i16_Reference(self, __lhs: i16, __rhs: UnalignedSlot_Reference<i16>) -> bool {
        __lhs < __rhs.to_i16()
    }

    #[inline]
    pub unsafe fn call_i8_Reference(self, __lhs: i8, __rhs: UnalignedSlot_Reference<i8>) -> bool {
        __lhs < __rhs.to_i8()
    }

    #[inline]
    pub unsafe fn call_pair_usize_usize_6fa8(self, __lhs: pair<usize, usize>, __rhs: pair<usize, usize>) -> bool {
        __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            op_cmp_usize_usize_usize_usize(__lhs, __rhs),
            _CmpUnspecifiedParam { _empty: 0 },
        )
    }

    #[inline]
    pub unsafe fn __Cr_call_string_string_string_ref_string_ref_const_42_8f4cd(
        self,
        __lhs: *const basic_string<i8>,
        __rhs: *const basic_string<i8>,
    ) -> bool {
        __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            op_cmp_i8_char_traits_i8_allocator_i8_string_ref(__lhs, __rhs),
            _CmpUnspecifiedParam { _empty: 0 },
        )
    }

    #[inline]
    pub unsafe fn call_u8_Reference(self, __lhs: u8, __rhs: UnalignedSlot_Reference<u8>) -> bool {
        __lhs < __rhs.to_u8()
    }

    #[inline]
    pub unsafe fn call_u32_u32(self, __lhs: u32, __rhs: u32) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call_u32_Reference(self, __lhs: u32, __rhs: UnalignedSlot_Reference<u32>) -> bool {
        __lhs < __rhs.to_u32()
    }

    #[inline]
    pub unsafe fn call_usize_usize(self, __lhs: usize, __rhs: usize) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call_usize_Reference(self, __lhs: usize, __rhs: UnalignedSlot_Reference<usize>) -> bool {
        __lhs < __rhs.to_usize()
    }

    #[inline]
    pub unsafe fn call_u16_Reference(self, __lhs: u16, __rhs: UnalignedSlot_Reference<u16>) -> bool {
        __lhs < __rhs.to_u16()
    }

    #[inline]
    pub unsafe fn call_TimeDelta_TimeDelta(self, __lhs: TimeDelta, __rhs: TimeDelta) -> bool {
        __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(__lhs.op_cmp(__rhs), _CmpUnspecifiedParam { _empty: 0 })
    }

    #[inline]
    pub unsafe fn call_2176(
        self,
        __lhs: *const SharedFunctionInfoAndCount,
        __rhs: *const SharedFunctionInfoAndCount,
    ) -> bool {
        SharedFunctionInfoAndCount::op_lt(__lhs, __rhs)
    }

    #[inline]
    pub unsafe fn call_FlagValue_i32_FlagValue_i32(self, __lhs: FlagValue<i32>, __rhs: FlagValue<i32>) -> bool {
        __lhs.to_i32() < __rhs.to_i32()
    }

    #[inline]
    pub unsafe fn call_dee9(
        self,
        __lhs: SourcePositionTable_SourcePositionTuple,
        __rhs: SourcePositionTable_SourcePositionTuple,
    ) -> bool {
        __lhs.op_lt(__rhs)
    }

    #[inline]
    pub unsafe fn call_Reference_f64(self, __lhs: UnalignedSlot_Reference<f64>, __rhs: f64) -> bool {
        __lhs.to_f64() < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6cfd7(
        self,
        __lhs: UnalignedSlot_Reference<f64>,
        __rhs: UnalignedSlot_Reference<f64>,
    ) -> bool {
        __lhs.internal_op_lt_Reference_ref_const_6eaa7(__rhs)
    }

    #[inline]
    pub unsafe fn call_Reference_f32(self, __lhs: UnalignedSlot_Reference<f32>, __rhs: f32) -> bool {
        __lhs.to_f32() < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_91bbc(
        self,
        __lhs: UnalignedSlot_Reference<f32>,
        __rhs: UnalignedSlot_Reference<f32>,
    ) -> bool {
        __lhs.internal_op_lt_Reference_ref_const_08018(__rhs)
    }

    #[inline]
    pub unsafe fn call_Reference_i32(self, __lhs: UnalignedSlot_Reference<i32>, __rhs: i32) -> bool {
        __lhs.to_i32() < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_ad3ba(
        self,
        __lhs: UnalignedSlot_Reference<i32>,
        __rhs: UnalignedSlot_Reference<i32>,
    ) -> bool {
        __lhs.internal_op_lt_Reference_ref_const_e43c0(__rhs)
    }

    #[inline]
    pub unsafe fn call_Reference_isize(self, __lhs: UnalignedSlot_Reference<isize>, __rhs: isize) -> bool {
        __lhs.to_isize() < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_788b8(
        self,
        __lhs: UnalignedSlot_Reference<isize>,
        __rhs: UnalignedSlot_Reference<isize>,
    ) -> bool {
        __lhs.internal_op_lt_Reference_ref_const_dc923(__rhs)
    }

    #[inline]
    pub unsafe fn call_Reference_i16(self, __lhs: UnalignedSlot_Reference<i16>, __rhs: i16) -> bool {
        __lhs.to_i16() < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_b39f9(
        self,
        __lhs: UnalignedSlot_Reference<i16>,
        __rhs: UnalignedSlot_Reference<i16>,
    ) -> bool {
        __lhs.internal_op_lt_Reference_ref_const_2b9a9(__rhs)
    }

    #[inline]
    pub unsafe fn call_Reference_i8(self, __lhs: UnalignedSlot_Reference<i8>, __rhs: i8) -> bool {
        __lhs.to_i8() < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_696a5(
        self,
        __lhs: UnalignedSlot_Reference<i8>,
        __rhs: UnalignedSlot_Reference<i8>,
    ) -> bool {
        __lhs.internal_op_lt_Reference_ref_const_af2e5(__rhs)
    }

    #[inline]
    pub unsafe fn call_Reference_u8(self, __lhs: UnalignedSlot_Reference<u8>, __rhs: u8) -> bool {
        __lhs.to_u8() < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_0e3a8(
        self,
        __lhs: UnalignedSlot_Reference<u8>,
        __rhs: UnalignedSlot_Reference<u8>,
    ) -> bool {
        __lhs.internal_op_lt_Reference_ref_const_8535a(__rhs)
    }

    #[inline]
    pub unsafe fn call_Reference_u32(self, __lhs: UnalignedSlot_Reference<u32>, __rhs: u32) -> bool {
        __lhs.to_u32() < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_7fa2b(
        self,
        __lhs: UnalignedSlot_Reference<u32>,
        __rhs: UnalignedSlot_Reference<u32>,
    ) -> bool {
        __lhs.internal_op_lt_Reference_ref_const_15811(__rhs)
    }

    #[inline]
    pub unsafe fn call_Reference_usize(self, __lhs: UnalignedSlot_Reference<usize>, __rhs: usize) -> bool {
        __lhs.to_usize() < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6b627(
        self,
        __lhs: UnalignedSlot_Reference<usize>,
        __rhs: UnalignedSlot_Reference<usize>,
    ) -> bool {
        __lhs.internal_op_lt_Reference_ref_const_0b782(__rhs)
    }

    #[inline]
    pub unsafe fn call_Reference_u16(self, __lhs: UnalignedSlot_Reference<u16>, __rhs: u16) -> bool {
        __lhs.to_u16() < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_548d6(
        self,
        __lhs: UnalignedSlot_Reference<u16>,
        __rhs: UnalignedSlot_Reference<u16>,
    ) -> bool {
        __lhs.internal_op_lt_Reference_ref_const_8ff1f(__rhs)
    }

    #[inline]
    pub unsafe fn call_LifetimePosition_61a7(self, __lhs: LifetimePosition, __rhs: LifetimePosition) -> bool {
        __lhs.op_lt(__rhs)
    }

    #[inline]
    pub unsafe fn call_UseInterval_UseInterval(self, __lhs: UseInterval, __rhs: UseInterval) -> bool {
        __lhs.op_lt(__rhs)
    }

    #[inline]
    pub unsafe fn call_6d42(self, __lhs: CanonicalTypeIndex, __rhs: CanonicalTypeIndex) -> bool {
        __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(__lhs.op_cmp(__rhs), _CmpUnspecifiedParam { _empty: 0 })
    }
}
