//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/comp.h

use crate::lib::__algorithm::comp::{__equal_to, __less};
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185};
use crate::lib::__utility::pair::pair_usize_usize;
use crate::lib::string::{
    op_cmp_i8_char_traits_i8_allocator_i8_string_ref, op_eq_i8_char_traits_i8_allocator_i8_string_ref, string,
};
use crate::src::base::platform::time::TimeDelta;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::backend::register_allocator::{LifetimePosition, UseInterval};
use crate::src::compiler::compilation_dependencies::CompilationDependency;
use crate::src::compiler::heap_refs::ObjectData;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::compiler::turboshaft::store_store_elimination_reducer::StoreObservability;
use crate::src::copies::lib::__utility::pair::{
    __Cr_pair_const_Node_ptr_FieldInfo_6db4b, op_cmp_usize_usize_usize_usize, op_eq_const_Node_ptr_76cf,
    op_eq_const_Node_ptr_cca1, pair_const_Node_ptr_89b7,
};
use crate::src::debug::debug_coverage::SharedFunctionInfoAndCount;
use crate::src::flags::flags::FlagValue_i32;
use crate::src::objects::slots::{
    UnalignedSlot_f32_Reference, UnalignedSlot_f64_Reference, UnalignedSlot_i16_Reference, UnalignedSlot_i32_Reference,
    UnalignedSlot_i8_Reference, UnalignedSlot_isize_Reference, UnalignedSlot_u16_Reference,
    UnalignedSlot_u32_Reference, UnalignedSlot_u8_Reference, UnalignedSlot_usize_Reference,
};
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
    pub unsafe fn call_2166(self, __x: pair_const_Node_ptr_89b7, __y: pair_const_Node_ptr_89b7) -> bool {
        op_eq_const_Node_ptr_76cf(__x, __y)
    }

    #[inline]
    pub unsafe fn call_fc4d(
        self,
        __x: *const __Cr_pair_const_Node_ptr_FieldInfo_6db4b,
        __y: *const __Cr_pair_const_Node_ptr_FieldInfo_6db4b,
    ) -> bool {
        op_eq_const_Node_ptr_cca1(__x, __y)
    }

    #[inline]
    pub unsafe fn call_string_string(self, __x: *const string, __y: *const string) -> bool {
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

// The definition is required because __less is part of the ABI, but it's empty
// because all comparisons should be transparent.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct __less_f64 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __less_f32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __less_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __less_isize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __less_i16 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __less_i8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __less_u8 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __less_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __less_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __less_u16 {
    pub _empty: u8,
}

impl __less {
    #[inline]
    pub unsafe fn __Cr_call_const_i8_ptr_const_i8_ptr_i8_ptr_ref_i8_ptr_ref_const_42_d23cf(
        self,
        __lhs: *const i8,
        __rhs: *const i8,
    ) -> bool {
        __lhs < __rhs
    }

    #[inline]
    pub unsafe fn call_const_u16_ptr_const_u16_ptr(self, __lhs: *const u16, __rhs: *const u16) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call_const_u8_ptr_const_u8_ptr(self, __lhs: *const u8, __rhs: *const u8) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call_48d3(self, __lhs: *const CompilationDependency, __rhs: *const CompilationDependency) -> bool {
        __lhs < __rhs
    }

    #[inline]
    pub unsafe fn call_f64_f64(self, __lhs: f64, __rhs: f64) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call_f64_Reference(self, __lhs: f64, __rhs: UnalignedSlot_f64_Reference) -> bool {
        __lhs < __rhs.to_f64()
    }

    #[inline]
    pub unsafe fn call_f32_Reference(self, __lhs: f32, __rhs: UnalignedSlot_f32_Reference) -> bool {
        __lhs < __rhs.to_f32()
    }

    #[inline]
    pub unsafe fn call_i32_i32(self, __lhs: i32, __rhs: i32) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call_i32_Reference(self, __lhs: i32, __rhs: UnalignedSlot_i32_Reference) -> bool {
        __lhs < __rhs.to_i32()
    }

    #[inline]
    pub unsafe fn call_isize_Reference(self, __lhs: isize, __rhs: UnalignedSlot_isize_Reference) -> bool {
        __lhs < __rhs.to_isize()
    }

    #[inline]
    pub unsafe fn call_i16_Reference(self, __lhs: i16, __rhs: UnalignedSlot_i16_Reference) -> bool {
        __lhs < __rhs.to_i16()
    }

    #[inline]
    pub unsafe fn call_i8_Reference(self, __lhs: i8, __rhs: UnalignedSlot_i8_Reference) -> bool {
        __lhs < __rhs.to_i8()
    }

    #[inline]
    pub unsafe fn call_pair_usize_usize_6fa8(self, __lhs: pair_usize_usize, __rhs: pair_usize_usize) -> bool {
        __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            op_cmp_usize_usize_usize_usize(__lhs, __rhs),
            _CmpUnspecifiedParam { _empty: 0 },
        )
    }

    #[inline]
    pub unsafe fn __Cr_call_string_string_string_ref_string_ref_const_42_8f4cd(
        self,
        __lhs: *const string,
        __rhs: *const string,
    ) -> bool {
        __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
            op_cmp_i8_char_traits_i8_allocator_i8_string_ref(__lhs, __rhs),
            _CmpUnspecifiedParam { _empty: 0 },
        )
    }

    #[inline]
    pub unsafe fn call_u8_u8(self, __lhs: u8, __rhs: u8) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call_u8_Reference(self, __lhs: u8, __rhs: UnalignedSlot_u8_Reference) -> bool {
        __lhs < __rhs.to_u8()
    }

    #[inline]
    pub unsafe fn call_u32_u32(self, __lhs: u32, __rhs: u32) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call_u32_Reference(self, __lhs: u32, __rhs: UnalignedSlot_u32_Reference) -> bool {
        __lhs < __rhs.to_u32()
    }

    #[inline]
    pub unsafe fn call_usize_usize(self, __lhs: usize, __rhs: usize) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call_usize_Reference(self, __lhs: usize, __rhs: UnalignedSlot_usize_Reference) -> bool {
        __lhs < __rhs.to_usize()
    }

    #[inline]
    pub unsafe fn call_u16_Reference(self, __lhs: u16, __rhs: UnalignedSlot_u16_Reference) -> bool {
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
    pub unsafe fn call_FlagValue_i32_FlagValue_i32(self, __lhs: FlagValue_i32, __rhs: FlagValue_i32) -> bool {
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
    pub unsafe fn call_Reference_f64(self, __lhs: UnalignedSlot_f64_Reference, __rhs: f64) -> bool {
        __lhs.to_f64() < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6cfd7(
        self,
        __lhs: UnalignedSlot_f64_Reference,
        __rhs: UnalignedSlot_f64_Reference,
    ) -> bool {
        __lhs.op_lt(__rhs)
    }

    #[inline]
    pub unsafe fn call_Reference_f32(self, __lhs: UnalignedSlot_f32_Reference, __rhs: f32) -> bool {
        __lhs.to_f32() < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_91bbc(
        self,
        __lhs: UnalignedSlot_f32_Reference,
        __rhs: UnalignedSlot_f32_Reference,
    ) -> bool {
        __lhs.op_lt(__rhs)
    }

    #[inline]
    pub unsafe fn call_Reference_i32(self, __lhs: UnalignedSlot_i32_Reference, __rhs: i32) -> bool {
        __lhs.to_i32() < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_ad3ba(
        self,
        __lhs: UnalignedSlot_i32_Reference,
        __rhs: UnalignedSlot_i32_Reference,
    ) -> bool {
        __lhs.op_lt(__rhs)
    }

    #[inline]
    pub unsafe fn call_Reference_isize(self, __lhs: UnalignedSlot_isize_Reference, __rhs: isize) -> bool {
        __lhs.to_isize() < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_788b8(
        self,
        __lhs: UnalignedSlot_isize_Reference,
        __rhs: UnalignedSlot_isize_Reference,
    ) -> bool {
        __lhs.op_lt(__rhs)
    }

    #[inline]
    pub unsafe fn call_Reference_i16(self, __lhs: UnalignedSlot_i16_Reference, __rhs: i16) -> bool {
        __lhs.to_i16() < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_b39f9(
        self,
        __lhs: UnalignedSlot_i16_Reference,
        __rhs: UnalignedSlot_i16_Reference,
    ) -> bool {
        __lhs.op_lt(__rhs)
    }

    #[inline]
    pub unsafe fn call_Reference_i8(self, __lhs: UnalignedSlot_i8_Reference, __rhs: i8) -> bool {
        __lhs.to_i8() < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_696a5(
        self,
        __lhs: UnalignedSlot_i8_Reference,
        __rhs: UnalignedSlot_i8_Reference,
    ) -> bool {
        __lhs.op_lt(__rhs)
    }

    #[inline]
    pub unsafe fn call_Reference_u8(self, __lhs: UnalignedSlot_u8_Reference, __rhs: u8) -> bool {
        __lhs.to_u8() < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_0e3a8(
        self,
        __lhs: UnalignedSlot_u8_Reference,
        __rhs: UnalignedSlot_u8_Reference,
    ) -> bool {
        __lhs.op_lt(__rhs)
    }

    #[inline]
    pub unsafe fn call_Reference_u32(self, __lhs: UnalignedSlot_u32_Reference, __rhs: u32) -> bool {
        __lhs.to_u32() < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_7fa2b(
        self,
        __lhs: UnalignedSlot_u32_Reference,
        __rhs: UnalignedSlot_u32_Reference,
    ) -> bool {
        __lhs.op_lt(__rhs)
    }

    #[inline]
    pub unsafe fn call_Reference_usize(self, __lhs: UnalignedSlot_usize_Reference, __rhs: usize) -> bool {
        __lhs.to_usize() < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_6b627(
        self,
        __lhs: UnalignedSlot_usize_Reference,
        __rhs: UnalignedSlot_usize_Reference,
    ) -> bool {
        __lhs.op_lt(__rhs)
    }

    #[inline]
    pub unsafe fn call_Reference_u16(self, __lhs: UnalignedSlot_u16_Reference, __rhs: u16) -> bool {
        __lhs.to_u16() < __rhs
    }

    #[inline]
    pub unsafe fn __Cr_call_Reference_Reference_Reference_ref_Reference_ref_const_42_548d6(
        self,
        __lhs: UnalignedSlot_u16_Reference,
        __rhs: UnalignedSlot_u16_Reference,
    ) -> bool {
        __lhs.op_lt(__rhs)
    }

    #[inline]
    pub unsafe fn call_LifetimePosition_61a7(self, __lhs: LifetimePosition, __rhs: LifetimePosition) -> bool {
        __lhs.op_lt(__rhs)
    }

    #[inline]
    pub unsafe fn call_ObjectData_ptr_b499(self, __lhs: *mut ObjectData, __rhs: *const ObjectData) -> bool {
        (__lhs as *const ObjectData) < __rhs
    }

    #[inline]
    pub unsafe fn call_ObjectData_ptr_ObjectData_ptr(self, __lhs: *mut ObjectData, __rhs: *mut ObjectData) -> bool {
        __lhs < __rhs
    }

    #[inline]
    pub unsafe fn call_UseInterval_UseInterval(self, __lhs: UseInterval, __rhs: UseInterval) -> bool {
        __lhs.op_lt(__rhs)
    }

    #[inline]
    pub unsafe fn call_68fb(self, __lhs: StoreObservability, __rhs: StoreObservability) -> bool { __lhs < __rhs }

    #[inline]
    pub unsafe fn call_6d42(self, __lhs: CanonicalTypeIndex, __rhs: CanonicalTypeIndex) -> bool {
        __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(__lhs.op_cmp(__rhs), _CmpUnspecifiedParam { _empty: 0 })
    }
}
