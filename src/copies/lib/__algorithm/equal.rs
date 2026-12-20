// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/equal.h

use crate::lib::__algorithm::comp::__equal_to;
use crate::lib::__algorithm::unwrap_iter::__unwrap_iter_const_i8_ptr_cc25;
use crate::lib::__functional::bind_front::{__bind_front_t_member_448a, __bind_front_t_member_4648};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_const_string_ptr};
use crate::lib::__type_traits::invoke::__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2;
use crate::lib::__utility::element_count::__element_count;
use crate::lib::string::string;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::heap_refs::ObjectData;
use crate::src::compiler::turboshaft::deopt_data::FrameStateData_Instr;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::__algorithm::unwrap_iter::{
    __unwrap_iter_0ad5, __unwrap_iter_0ffa, __unwrap_iter_110d, __unwrap_iter_4975, __unwrap_iter_6c5b,
    __unwrap_iter_Instr_ptr_2aa2, __unwrap_iter_MachineType_ptr_5dda, __unwrap_iter_bcc3, __unwrap_iter_c626,
    __unwrap_iter_cb21, __unwrap_iter_const_bool_ptr_d6a9, __unwrap_iter_const_i32_ptr_d508,
    __unwrap_iter_const_u16_ptr_97a7, __unwrap_iter_const_u8_ptr_e654, __unwrap_iter_d305, __unwrap_iter_da30,
    __unwrap_iter_efe4, __unwrap_iter_f0ad, __unwrap_iter_f92a, __unwrap_iter_u32_ptr_9efb, __unwrap_iter_u8_ptr_6b9a,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_ValueNode_ptr_ptr, __wrap_iter_const_i32_ptr, __wrap_iter_const_u32_ptr,
    __wrap_iter_const_u8_ptr, op_sub_const_i32_ptr,
};
use crate::src::copies::lib::__string::constexpr_c_functions::{
    __constexpr_memcmp_equal_Instr_Instr, __constexpr_memcmp_equal_ObjectData_ptr_ObjectData_ptr,
    __constexpr_memcmp_equal_ValueNode_ptr_ValueNode_ptr, __constexpr_memcmp_equal_bool_bool,
    __constexpr_memcmp_equal_i32_i32, __constexpr_memcmp_equal_i8_i8, __constexpr_memcmp_equal_u16_u16,
    __constexpr_memcmp_equal_u32_u32, __constexpr_memcmp_equal_u8_u8,
};
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_08364,
    __Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_a63ef, __invoke_3bdb, __invoke_4210,
    __invoke___equal_to_ref_1c06, __invoke___equal_to_ref_35e4, __invoke___equal_to_ref_5510,
    __invoke___equal_to_ref_6c3d, __invoke___equal_to_ref_7dcb, __invoke___equal_to_ref_c7d8,
    __invoke___equal_to_ref_i8_ref_u8_ref, __invoke___equal_to_ref_u8_ref_i8_ref, __invoke___identity_ref_10ef,
    __invoke___identity_ref_724e, __invoke___identity_ref_CanonicalType_ref, __invoke___identity_ref_MachineType_ref,
    __invoke___identity_ref_OpIndex_ref, __invoke___identity_ref_ValueType_ref, __invoke___identity_ref_bb80,
};
use crate::src::copies::lib::map::{
    __map_const_iterator_2c4c, __map_const_iterator_ce21, op_ne___map_const_iterator_2c4c_ref,
    op_ne___map_const_iterator_ce21_ref,
};
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::wasm::canonical_types::TypeCanonicalizer_CanonicalType;
use crate::src::wasm::value_type::{CanonicalValueType, ValueType};

#[inline]
pub unsafe fn __equal_iter_impl_const_bool_183d(
    __first1: *const bool,
    __last1: *const bool,
    __first2: *const bool,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_bool_bool(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_const_i8_c814(
    __first1: *const i8,
    __last1: *const i8,
    __first2: *const i8,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_i8_i8(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_const_i32_3de7(
    __first1: *const i32,
    __last1: *const i32,
    __first2: *const i32,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_i32_i32(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_const_u8_dda9(
    __first1: *const u8,
    __last1: *const u8,
    __first2: *const u8,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_u8_u8(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_const_u32_68cc(
    __first1: *const u32,
    __last1: *const u32,
    __first2: *const u32,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_u32_u32(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_const_u16_6fe2(
    __first1: *const u16,
    __last1: *const u16,
    __first2: *const u16,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_u16_u16(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_u8_const_u8_d08e(
    __first1: *mut u8,
    __last1: *mut u8,
    __first2: *const u8,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_u8_u8(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_u32_u32_9661(
    __first1: *mut u32,
    __last1: *mut u32,
    __first2: *mut u32,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_u32_u32(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_ObjectData_ptr_91c9(
    __first1: *mut *mut ObjectData,
    __last1: *mut *mut ObjectData,
    __first2: *mut *mut ObjectData,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_ObjectData_ptr_ObjectData_ptr(
        __first1,
        __first2,
        rt::ptr_diff(__last1, __first1) as __element_count,
    )
}

#[inline]
pub unsafe fn __equal_iter_impl_Instr_Instr_287d(
    __first1: *mut FrameStateData_Instr,
    __last1: *mut FrameStateData_Instr,
    __first2: *mut FrameStateData_Instr,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_Instr_Instr(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_12a7(
    __first1: *const *mut ValueNode,
    __last1: *const *mut ValueNode,
    __first2: *const *mut ValueNode,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_ValueNode_ptr_ValueNode_ptr(
        __first1,
        __first2,
        rt::ptr_diff(__last1, __first1) as __element_count,
    )
}

#[inline]
pub unsafe fn __equal_iter_impl_const_i8_ptr_8161(
    mut __first1: *const i8,
    __last1: *const i8,
    mut __first2: *const u8,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke___equal_to_ref_i8_ref_u8_ref(
            __pred,
            *__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2(__proj1, __first1),
            *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_a63ef(__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_const_string_ptr_15a4(
    mut __first1: *const string,
    __last1: *const string,
    mut __first2: *const string,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke___equal_to_ref_1c06(
            *__pred,
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_08364(*__proj1, __first1),
            __Cr___invoke___identity_ref_string_ref___identity_ref_string_ref_88_08364(*__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_const_u8_ptr_6d4d(
    mut __first1: *const u8,
    __last1: *const u8,
    mut __first2: *const i8,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke___equal_to_ref_u8_ref_i8_ref(
            __pred,
            *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_a63ef(__proj1, __first1),
            *__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2(__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_d669(
    mut __first1: *const OpIndex,
    __last1: *const OpIndex,
    mut __first2: *const OpIndex,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke___equal_to_ref_6c3d(
            __pred,
            *__invoke___identity_ref_OpIndex_ref(__proj1, __first1),
            *__invoke___identity_ref_OpIndex_ref(__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_bd91(
    mut __first1: *const CanonicalValueType,
    __last1: *const CanonicalValueType,
    mut __first2: *const CanonicalValueType,
    __pred: *mut __bind_front_t_member_4648,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke_3bdb(
            __pred,
            *__invoke___identity_ref_bb80(*__proj1, __first1),
            *__invoke___identity_ref_bb80(*__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_0441(
    mut __first1: *const TypeCanonicalizer_CanonicalType,
    __last1: *const TypeCanonicalizer_CanonicalType,
    mut __first2: *const TypeCanonicalizer_CanonicalType,
    __pred: *mut __bind_front_t_member_448a,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke_4210(
            __pred,
            __invoke___identity_ref_CanonicalType_ref(*__proj1, __first1),
            __invoke___identity_ref_CanonicalType_ref(*__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_22bd(
    mut __first1: *const ValueType,
    __last1: *const ValueType,
    mut __first2: *const ValueType,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke___equal_to_ref_7dcb(
            __pred,
            *__invoke___identity_ref_ValueType_ref(__proj1, __first1),
            *__invoke___identity_ref_ValueType_ref(__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_df97(
    mut __first1: __map_const_iterator_ce21,
    __last1: __map_const_iterator_ce21,
    mut __first2: __map_const_iterator_ce21,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    while op_ne___map_const_iterator_ce21_ref(__first1, __last1) {
        if !__invoke___equal_to_ref_35e4(
            *__pred,
            *__invoke___identity_ref_724e(*__proj1, __map_const_iterator_ce21::op_deref(&raw const __first1)),
            *__invoke___identity_ref_724e(*__proj2, __map_const_iterator_ce21::op_deref(&raw const __first2)),
        ) {
            return false;
        }
        __map_const_iterator_ce21::op_inc(&raw mut __first1);
        __map_const_iterator_ce21::op_inc(&raw mut __first2);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_8548(
    mut __first1: __map_const_iterator_2c4c,
    __last1: __map_const_iterator_2c4c,
    mut __first2: __map_const_iterator_2c4c,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    while op_ne___map_const_iterator_2c4c_ref(__first1, __last1) {
        if !__invoke___equal_to_ref_5510(
            *__pred,
            __invoke___identity_ref_10ef(*__proj1, __map_const_iterator_2c4c::op_deref(&raw const __first1)),
            __invoke___identity_ref_10ef(*__proj2, __map_const_iterator_2c4c::op_deref(&raw const __first2)),
        ) {
            return false;
        }
        __map_const_iterator_2c4c::op_inc(&raw mut __first1);
        __map_const_iterator_2c4c::op_inc(&raw mut __first2);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_MachineType_ptr_894c(
    mut __first1: *mut MachineType,
    __last1: *mut MachineType,
    mut __first2: *mut MachineType,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke___equal_to_ref_c7d8(
            __pred,
            *__invoke___identity_ref_MachineType_ref(__proj1, __first1),
            *__invoke___identity_ref_MachineType_ref(__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn equal_const_bool_ptr_e64f(
    __first1: *const bool,
    __last1: *const bool,
    __first2: *const bool,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_const_bool_183d(
        __unwrap_iter_const_bool_ptr_d6a9(__first1),
        __unwrap_iter_const_bool_ptr_d6a9(__last1),
        __unwrap_iter_const_bool_ptr_d6a9(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_const_i8_ptr_d052(
    __first1: *const i8,
    __last1: *const i8,
    __first2: *const i8,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_const_i8_c814(
        __unwrap_iter_const_i8_ptr_cc25(__first1),
        __unwrap_iter_const_i8_ptr_cc25(__last1),
        __unwrap_iter_const_i8_ptr_cc25(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_c4cd(
    __first1: *const ValueType,
    __last1: *const ValueType,
    __first2: *const ValueType,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_22bd(
        __unwrap_iter_da30(__first1),
        __unwrap_iter_da30(__last1),
        __unwrap_iter_da30(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_4e3c(
    __first1: __map_const_iterator_ce21,
    __last1: __map_const_iterator_ce21,
    __first2: __map_const_iterator_ce21,
    mut __pred: __equal_to,
) -> bool {
    let mut proj = rt::room!(__identity);
    __equal_iter_impl_df97(
        __unwrap_iter_cb21(__first1),
        __unwrap_iter_cb21(__last1),
        __unwrap_iter_cb21(__first2),
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn equal_9d09(
    __first1: __map_const_iterator_2c4c,
    __last1: __map_const_iterator_2c4c,
    __first2: __map_const_iterator_2c4c,
    mut __pred: __equal_to,
) -> bool {
    let mut proj = rt::room!(__identity);
    __equal_iter_impl_8548(
        __unwrap_iter_d305(__first1),
        __unwrap_iter_d305(__last1),
        __unwrap_iter_d305(__first2),
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn equal_a542(
    __first1: __wrap_iter_const_i8_ptr,
    __last1: __wrap_iter_const_i8_ptr,
    __first2: *const u8,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_const_i8_ptr_8161(
        __unwrap_iter_110d(__first1),
        __unwrap_iter_110d(__last1),
        __unwrap_iter_const_u8_ptr_e654(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_679d(
    __first1: __wrap_iter_const_string_ptr,
    __last1: __wrap_iter_const_string_ptr,
    __first2: __wrap_iter_const_string_ptr,
    mut __pred: __equal_to,
) -> bool {
    let mut proj = rt::room!(__identity);
    __equal_iter_impl_const_string_ptr_15a4(
        __unwrap_iter_bcc3(__first1),
        __unwrap_iter_bcc3(__last1),
        __unwrap_iter_bcc3(__first2),
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn equal_0f67(
    __first1: __wrap_iter_const_u8_ptr,
    __last1: __wrap_iter_const_u8_ptr,
    __first2: __wrap_iter_const_i8_ptr,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_const_u8_ptr_6d4d(
        __unwrap_iter_4975(__first1),
        __unwrap_iter_4975(__last1),
        __unwrap_iter_110d(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_0078(
    __first1: __wrap_iter_const_u8_ptr,
    __last1: __wrap_iter_const_u8_ptr,
    __first2: __wrap_iter_const_u8_ptr,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_const_u8_dda9(
        __unwrap_iter_4975(__first1),
        __unwrap_iter_4975(__last1),
        __unwrap_iter_4975(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_d101(
    __first1: __wrap_iter_const_u32_ptr,
    __last1: __wrap_iter_const_u32_ptr,
    __first2: __wrap_iter_const_u32_ptr,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_const_u32_68cc(
        __unwrap_iter_0ffa(__first1),
        __unwrap_iter_0ffa(__last1),
        __unwrap_iter_0ffa(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_8604(
    __first1: __wrap_iter_const_ValueNode_ptr_ptr,
    __last1: __wrap_iter_const_ValueNode_ptr_ptr,
    __first2: __wrap_iter_const_ValueNode_ptr_ptr,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_12a7(
        __unwrap_iter_c626(__first1),
        __unwrap_iter_c626(__last1),
        __unwrap_iter_c626(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_const_bool_ptr_const_bool_ptr(
    __first1: *const bool,
    __last1: *const bool,
    __first2: *const bool,
) -> bool {
    equal_const_bool_ptr_e64f(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_const_i8_ptr_const_i8_ptr(__first1: *const i8, __last1: *const i8, __first2: *const i8) -> bool {
    equal_const_i8_ptr_d052(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_abf0(__first1: *const ValueType, __last1: *const ValueType, __first2: *const ValueType) -> bool {
    equal_c4cd(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_89ea(
    __first1: __map_const_iterator_ce21,
    __last1: __map_const_iterator_ce21,
    __first2: __map_const_iterator_ce21,
) -> bool {
    equal_4e3c(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_647f(
    __first1: __map_const_iterator_2c4c,
    __last1: __map_const_iterator_2c4c,
    __first2: __map_const_iterator_2c4c,
) -> bool {
    equal_9d09(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_0429(
    __first1: __wrap_iter_const_i8_ptr,
    __last1: __wrap_iter_const_i8_ptr,
    __first2: *const u8,
) -> bool {
    equal_a542(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_df28(
    __first1: __wrap_iter_const_string_ptr,
    __last1: __wrap_iter_const_string_ptr,
    __first2: __wrap_iter_const_string_ptr,
) -> bool {
    equal_679d(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_ec43(
    __first1: __wrap_iter_const_u8_ptr,
    __last1: __wrap_iter_const_u8_ptr,
    __first2: __wrap_iter_const_i8_ptr,
) -> bool {
    equal_0f67(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_cd9a(
    __first1: __wrap_iter_const_u8_ptr,
    __last1: __wrap_iter_const_u8_ptr,
    __first2: __wrap_iter_const_u8_ptr,
) -> bool {
    equal_0078(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_2493(
    __first1: __wrap_iter_const_u32_ptr,
    __last1: __wrap_iter_const_u32_ptr,
    __first2: __wrap_iter_const_u32_ptr,
) -> bool {
    equal_d101(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_e369(
    __first1: __wrap_iter_const_ValueNode_ptr_ptr,
    __last1: __wrap_iter_const_ValueNode_ptr_ptr,
    __first2: __wrap_iter_const_ValueNode_ptr_ptr,
) -> bool {
    equal_8604(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn __equal_impl_1_const_i32_ptr_0213(
    __first1: *const i32,
    __last1: *const i32,
    __first2: *const i32,
    __last2: *const i32,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __equal_iter_impl_const_i32_3de7(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_1_const_u8_ptr_4613(
    __first1: *const u8,
    __last1: *const u8,
    __first2: *const u8,
    __last2: *const u8,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __equal_iter_impl_const_u8_dda9(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_1_const_u16_ptr_0bb9(
    __first1: *const u16,
    __last1: *const u16,
    __first2: *const u16,
    __last2: *const u16,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __equal_iter_impl_const_u16_6fe2(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_1_a42c(
    __first1: *const OpIndex,
    __last1: *const OpIndex,
    __first2: *const OpIndex,
    __last2: *const OpIndex,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __equal_iter_impl_d669(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_1_5d2b(
    __first1: *const CanonicalValueType,
    __last1: *const CanonicalValueType,
    __first2: *const CanonicalValueType,
    __last2: *const CanonicalValueType,
    __comp: *mut __bind_front_t_member_4648,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    __equal_iter_impl_bd91(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_1_1a0a(
    __first1: *const TypeCanonicalizer_CanonicalType,
    __last1: *const TypeCanonicalizer_CanonicalType,
    __first2: *const TypeCanonicalizer_CanonicalType,
    __last2: *const TypeCanonicalizer_CanonicalType,
    __comp: *mut __bind_front_t_member_448a,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    __equal_iter_impl_0441(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_1_df4d(
    __first1: *const ValueType,
    __last1: *const ValueType,
    __first2: *const ValueType,
    __last2: *const ValueType,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __equal_iter_impl_22bd(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_1_u8_ptr_u8_ptr_902d(
    __first1: *mut u8,
    __last1: *mut u8,
    __first2: *const u8,
    __last2: *const u8,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __equal_iter_impl_u8_const_u8_d08e(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_1_u32_ptr_3093(
    __first1: *mut u32,
    __last1: *mut u32,
    __first2: *mut u32,
    __last2: *mut u32,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __equal_iter_impl_u32_u32_9661(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_1_2aac(
    __first1: *mut MachineType,
    __last1: *mut MachineType,
    __first2: *mut MachineType,
    __last2: *mut MachineType,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __equal_iter_impl_MachineType_ptr_894c(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_1_9180(
    __first1: *mut *mut ObjectData,
    __last1: *mut *mut ObjectData,
    __first2: *mut *mut ObjectData,
    __last2: *mut *mut ObjectData,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __equal_iter_impl_ObjectData_ptr_91c9(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_1_Instr_ptr_8e69(
    __first1: *mut FrameStateData_Instr,
    __last1: *mut FrameStateData_Instr,
    __first2: *mut FrameStateData_Instr,
    __last2: *mut FrameStateData_Instr,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __equal_iter_impl_Instr_Instr_287d(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn equal_const_i32_ptr_7767(
    __first1: *const i32,
    __last1: *const i32,
    __first2: __wrap_iter_const_i32_ptr,
    __last2: __wrap_iter_const_i32_ptr,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != op_sub_const_i32_ptr(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_const_i32_ptr_0213(
        __unwrap_iter_const_i32_ptr_d508(__first1),
        __unwrap_iter_const_i32_ptr_d508(__last1),
        __unwrap_iter_f92a(__first2),
        __unwrap_iter_f92a(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_const_u8_ptr_8e3d(
    __first1: *const u8,
    __last1: *const u8,
    __first2: *const u8,
    __last2: *const u8,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_const_u8_ptr_4613(
        __unwrap_iter_const_u8_ptr_e654(__first1),
        __unwrap_iter_const_u8_ptr_e654(__last1),
        __unwrap_iter_const_u8_ptr_e654(__first2),
        __unwrap_iter_const_u8_ptr_e654(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_const_u16_ptr_41e2(
    __first1: *const u16,
    __last1: *const u16,
    __first2: *const u16,
    __last2: *const u16,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_const_u16_ptr_0bb9(
        __unwrap_iter_const_u16_ptr_97a7(__first1),
        __unwrap_iter_const_u16_ptr_97a7(__last1),
        __unwrap_iter_const_u16_ptr_97a7(__first2),
        __unwrap_iter_const_u16_ptr_97a7(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_1e91(
    __first1: *const OpIndex,
    __last1: *const OpIndex,
    __first2: *const OpIndex,
    __last2: *const OpIndex,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_a42c(
        __unwrap_iter_f0ad(__first1),
        __unwrap_iter_f0ad(__last1),
        __unwrap_iter_f0ad(__first2),
        __unwrap_iter_f0ad(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_5cc3(
    __first1: *const CanonicalValueType,
    __last1: *const CanonicalValueType,
    __first2: *const CanonicalValueType,
    __last2: *const CanonicalValueType,
    mut __pred: __bind_front_t_member_4648,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let mut proj = rt::room!(__identity);
    __equal_impl_1_5d2b(
        __unwrap_iter_0ad5(__first1),
        __unwrap_iter_0ad5(__last1),
        __unwrap_iter_0ad5(__first2),
        __unwrap_iter_0ad5(__last2),
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn equal_42e3(
    __first1: *const TypeCanonicalizer_CanonicalType,
    __last1: *const TypeCanonicalizer_CanonicalType,
    __first2: *const TypeCanonicalizer_CanonicalType,
    __last2: *const TypeCanonicalizer_CanonicalType,
    mut __pred: __bind_front_t_member_448a,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let mut proj = rt::room!(__identity);
    __equal_impl_1_1a0a(
        __unwrap_iter_6c5b(__first1),
        __unwrap_iter_6c5b(__last1),
        __unwrap_iter_6c5b(__first2),
        __unwrap_iter_6c5b(__last2),
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn equal_dc19(
    __first1: *const ValueType,
    __last1: *const ValueType,
    __first2: *const ValueType,
    __last2: *const ValueType,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_df4d(
        __unwrap_iter_da30(__first1),
        __unwrap_iter_da30(__last1),
        __unwrap_iter_da30(__first2),
        __unwrap_iter_da30(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_u8_ptr_const_u8_ptr___equal_to(
    __first1: *mut u8,
    __last1: *mut u8,
    __first2: *const u8,
    __last2: *const u8,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_u8_ptr_u8_ptr_902d(
        __unwrap_iter_u8_ptr_6b9a(__first1),
        __unwrap_iter_u8_ptr_6b9a(__last1),
        __unwrap_iter_const_u8_ptr_e654(__first2),
        __unwrap_iter_const_u8_ptr_e654(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_u32_ptr_u32_ptr___equal_to(
    __first1: *mut u32,
    __last1: *mut u32,
    __first2: *mut u32,
    __last2: *mut u32,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_u32_ptr_3093(
        __unwrap_iter_u32_ptr_9efb(__first1),
        __unwrap_iter_u32_ptr_9efb(__last1),
        __unwrap_iter_u32_ptr_9efb(__first2),
        __unwrap_iter_u32_ptr_9efb(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_MachineType_ptr_d40b(
    __first1: *mut MachineType,
    __last1: *mut MachineType,
    __first2: *mut MachineType,
    __last2: *mut MachineType,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_2aac(
        __unwrap_iter_MachineType_ptr_5dda(__first1),
        __unwrap_iter_MachineType_ptr_5dda(__last1),
        __unwrap_iter_MachineType_ptr_5dda(__first2),
        __unwrap_iter_MachineType_ptr_5dda(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_7b01(
    __first1: *mut *mut ObjectData,
    __last1: *mut *mut ObjectData,
    __first2: *mut *mut ObjectData,
    __last2: *mut *mut ObjectData,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_9180(
        __unwrap_iter_efe4(__first1),
        __unwrap_iter_efe4(__last1),
        __unwrap_iter_efe4(__first2),
        __unwrap_iter_efe4(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_Instr_ptr_Instr_ptr___equal_to(
    __first1: *mut FrameStateData_Instr,
    __last1: *mut FrameStateData_Instr,
    __first2: *mut FrameStateData_Instr,
    __last2: *mut FrameStateData_Instr,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_Instr_ptr_8e69(
        __unwrap_iter_Instr_ptr_2aa2(__first1),
        __unwrap_iter_Instr_ptr_2aa2(__last1),
        __unwrap_iter_Instr_ptr_2aa2(__first2),
        __unwrap_iter_Instr_ptr_2aa2(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_const_i32_ptr_84e4(
    __first1: *const i32,
    __last1: *const i32,
    __first2: __wrap_iter_const_i32_ptr,
    __last2: __wrap_iter_const_i32_ptr,
) -> bool {
    equal_const_i32_ptr_7767(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_const_u8_ptr_const_u8_ptr(
    __first1: *const u8,
    __last1: *const u8,
    __first2: *const u8,
    __last2: *const u8,
) -> bool {
    equal_const_u8_ptr_8e3d(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_const_u16_ptr_const_u16_ptr(
    __first1: *const u16,
    __last1: *const u16,
    __first2: *const u16,
    __last2: *const u16,
) -> bool {
    equal_const_u16_ptr_41e2(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_777b(
    __first1: *const OpIndex,
    __last1: *const OpIndex,
    __first2: *const OpIndex,
    __last2: *const OpIndex,
) -> bool {
    equal_1e91(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_b95a(
    __first1: *const ValueType,
    __last1: *const ValueType,
    __first2: *const ValueType,
    __last2: *const ValueType,
) -> bool {
    equal_dc19(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_u8_ptr_const_u8_ptr(
    __first1: *mut u8,
    __last1: *mut u8,
    __first2: *const u8,
    __last2: *const u8,
) -> bool {
    equal_u8_ptr_const_u8_ptr___equal_to(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_u32_ptr_u32_ptr(
    __first1: *mut u32,
    __last1: *mut u32,
    __first2: *mut u32,
    __last2: *mut u32,
) -> bool {
    equal_u32_ptr_u32_ptr___equal_to(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_MachineType_ptr_MachineType_ptr(
    __first1: *mut MachineType,
    __last1: *mut MachineType,
    __first2: *mut MachineType,
    __last2: *mut MachineType,
) -> bool {
    equal_MachineType_ptr_d40b(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_63e6(
    __first1: *mut *mut ObjectData,
    __last1: *mut *mut ObjectData,
    __first2: *mut *mut ObjectData,
    __last2: *mut *mut ObjectData,
) -> bool {
    equal_7b01(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_Instr_ptr_Instr_ptr(
    __first1: *mut FrameStateData_Instr,
    __last1: *mut FrameStateData_Instr,
    __first2: *mut FrameStateData_Instr,
    __last2: *mut FrameStateData_Instr,
) -> bool {
    equal_Instr_ptr_Instr_ptr___equal_to(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}
