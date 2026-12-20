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
use crate::lib::__functional::identity::{__identity, identity};
use crate::lib::__functional::ranges_operations::equal_to;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_i8_ptr};
use crate::lib::__utility::element_count::__element_count;
use crate::lib::__utility::pair::pair_i32_i32;
use crate::src::copies::lib::__algorithm::equal::{
    __equal_impl_1_const_i32_ptr_0213, __equal_impl_1_const_u8_ptr_4613, __equal_impl_1_u8_ptr_u8_ptr_902d,
    __equal_iter_impl_const_i32_3de7, __equal_iter_impl_const_i8_c814, __equal_iter_impl_const_u16_6fe2,
    __equal_iter_impl_const_u8_dda9,
};
use crate::src::copies::lib::__algorithm::unwrap_iter::{
    __unwrap_iter_0d20, __unwrap_iter_110d, __unwrap_iter_1c2c, __unwrap_iter_4941, __unwrap_iter_4975,
    __unwrap_iter_5b39, __unwrap_iter_8add, __unwrap_iter_const_i32_ptr_d508, __unwrap_iter_const_u8_ptr_e654,
    __unwrap_iter_f92a, __unwrap_iter_i32_ptr_75bc, __unwrap_iter_i8_ptr_c87f, __unwrap_iter_u8_ptr_6b9a,
};
use crate::src::copies::lib::__iterator::wrap_iter::{
    __Cr___wrap_iter_const_Value_ptr_6149b, __Cr___wrap_iter_const_u16_ptr_b8fd7, __Cr___wrap_iter_u16_ptr_d44c5,
    __wrap_iter_const_Entry_ptr, __wrap_iter_const_i32_ptr, __wrap_iter_const_pair_i32_i32_ptr,
    __wrap_iter_const_u8_ptr, __wrap_iter_i32_ptr, __wrap_iter_u8_ptr, op_sub_const_Entry_ptr, op_sub_const_Value_ptr,
    op_sub_const_i32_ptr, op_sub_const_i8_ptr, op_sub_const_u16_ptr, op_sub_const_u8_ptr, op_sub_i32_ptr,
    op_sub_i8_ptr, op_sub_u8_ptr,
};
use crate::src::copies::lib::__string::constexpr_c_functions::{
    __constexpr_memcmp_equal_i32_i32, __constexpr_memcmp_equal_i8_i8, __constexpr_memcmp_equal_u16_u16,
    __constexpr_memcmp_equal_u8_u8,
};
use crate::src::copies::lib::__tree::{
    __tree_const_iterator_Node_ptr_cf3d, __tree_const_iterator_i32_50d3, __tree_const_iterator_usize_1501,
    __tree_const_iterator_void_ptr_6bc2, op_ne___tree_const_iterator_Node_ptr_cf3d_ref,
    op_ne___tree_const_iterator_i32_50d3_ref, op_ne___tree_const_iterator_usize_1501_ref,
    op_ne___tree_const_iterator_void_ptr_6bc2_ref,
};
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_10238,
    __Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_5a6cc, __invoke___identity_ref_Entry_ref,
    __invoke___identity_ref_Value_ref, __invoke___identity_ref_pair_i32_i32_ref,
};
use crate::src::copies::lib::map::{__map_const_iterator_7d36, op_ne___map_const_iterator_7d36_ref};
use crate::src::debug::debug_interface::ScopeIterator_ScopeType;
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::wasm::wasm_debug::{DebugSideTable_Entry, DebugSideTable_Entry_Value};
use crate::test_::unittests::base::logging_unittest::TestClass1;
use crate::test_::unittests::copies::lib::__algorithm::unwrap_iter::{
    __unwrap_iter_1565, __unwrap_iter_17df, __unwrap_iter_1fa8, __unwrap_iter_25c8, __unwrap_iter_285a,
    __unwrap_iter_287a, __unwrap_iter_32a9, __unwrap_iter_4c69, __unwrap_iter_7a0c, __unwrap_iter_8a56,
    __unwrap_iter_9daf, __unwrap_iter_b2a8, __unwrap_iter_c8bd, __unwrap_iter_const_Value_ptr_31d4, __unwrap_iter_e859,
    __unwrap_iter_f621,
};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_DebugSideTableEntry_ptr, __wrap_iter_const_NumberFormatSpan_ptr, __wrap_iter_const_ScopeType_ptr,
    __wrap_iter_const_SnapshotScopeId_ptr, __wrap_iter_const_Tagged_Object_ptr, __wrap_iter_const_TestClass1_ptr,
    op_sub_u16_ptr,
};
use crate::test_::unittests::copies::lib::__string::constexpr_c_functions::{
    __constexpr_memcmp_equal_ScopeType_ScopeType, __constexpr_memcmp_equal_SnapshotScopeId_SnapshotScopeId,
};
use crate::test_::unittests::copies::lib::__type_traits::invoke::{
    __Cr___invoke___identity_ref_Node_ptr_ref___identity_ref_Node_ptr_ref_88_674cd,
    __Cr___invoke___identity_ref_void_ptr_ref___identity_ref_void_ptr_ref_88_447bc, __invoke___equal_to_ref_2dea,
    __invoke___equal_to_ref_4bad, __invoke___equal_to_ref_7572, __invoke___equal_to_ref_8573,
    __invoke___equal_to_ref_8da0, __invoke___equal_to_ref_aed2, __invoke___equal_to_ref_afd1,
    __invoke___equal_to_ref_b3aa, __invoke___equal_to_ref_d275, __invoke___equal_to_ref_ebfc,
    __invoke___equal_to_ref_ecb9, __invoke___equal_to_ref_i32_ref_i32_ref, __invoke___identity_ref_2cc6,
    __invoke___identity_ref_Tagged_Object_ref, __invoke___identity_ref_TestClass1_ref, __invoke___identity_ref_d2a4,
    __invoke___identity_ref_d38d, __invoke___identity_ref_edc8, __invoke_fn_ref_Entry_ref_Entry_ref,
    __invoke_fn_ref_Value_ref_Value_ref,
};
use crate::test_::unittests::copies::lib::map::{__map_const_iterator_7125, op_ne___map_const_iterator_7125_ref};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;

#[inline]
pub unsafe fn __equal_iter_impl_i8_i8___equal_to_4ffe(
    __first1: *mut i8,
    __last1: *mut i8,
    __first2: *mut i8,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_i8_i8(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_i8_const_i8_1fad(
    __first1: *mut i8,
    __last1: *mut i8,
    __first2: *const i8,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_i8_i8(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_const_u8_ce00(
    __first1: *const u8,
    __last1: *const u8,
    __first2: *const u8,
    p4: equal_to,
    p5: identity,
    p6: identity,
) -> bool {
    __constexpr_memcmp_equal_u8_u8(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_const_ScopeType_e9b7(
    __first1: *const ScopeIterator_ScopeType,
    __last1: *const ScopeIterator_ScopeType,
    __first2: *const ScopeIterator_ScopeType,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_ScopeType_ScopeType(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_520d(
    __first1: *const SnapshotScopeId,
    __last1: *const SnapshotScopeId,
    __first2: *const SnapshotScopeId,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_SnapshotScopeId_SnapshotScopeId(
        __first1,
        __first2,
        rt::ptr_diff(__last1, __first1) as __element_count,
    )
}

#[inline]
pub unsafe fn __equal_iter_impl_i32_const_i32_17cc(
    __first1: *mut i32,
    __last1: *mut i32,
    __first2: *const i32,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_i32_i32(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_i32_i32_2175(
    __first1: *mut i32,
    __last1: *mut i32,
    __first2: *mut i32,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_i32_i32(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_u8_u8___equal_to_94ef(
    __first1: *mut u8,
    __last1: *mut u8,
    __first2: *mut u8,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_u8_u8(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_u16_const_u16_8def(
    __first1: *mut u16,
    __last1: *mut u16,
    __first2: *const u16,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __constexpr_memcmp_equal_u16_u16(__first1, __first2, rt::ptr_diff(__last1, __first1) as __element_count)
}

#[inline]
pub unsafe fn __equal_iter_impl_2a37(
    mut __first1: *const pair_i32_i32,
    __last1: *const pair_i32_i32,
    mut __first2: *const pair_i32_i32,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke___equal_to_ref_aed2(
            __pred,
            *__invoke___identity_ref_pair_i32_i32_ref(__proj1, __first1),
            *__invoke___identity_ref_pair_i32_i32_ref(__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_674f(
    mut __first1: *const TestClass1,
    __last1: *const TestClass1,
    mut __first2: *const TestClass1,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke___equal_to_ref_8da0(
            __pred,
            *__invoke___identity_ref_TestClass1_ref(__proj1, __first1),
            *__invoke___identity_ref_TestClass1_ref(__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_1641(
    mut __first1: *const NumberFormatSpan,
    __last1: *const NumberFormatSpan,
    mut __first2: *const NumberFormatSpan,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke___equal_to_ref_7572(
            *__pred,
            __invoke___identity_ref_edc8(*__proj1, __first1),
            __invoke___identity_ref_edc8(*__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_8a34(
    mut __first1: *const Tagged_Object,
    __last1: *const Tagged_Object,
    mut __first2: *const Tagged_Object,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke___equal_to_ref_ebfc(
            __pred,
            *__invoke___identity_ref_Tagged_Object_ref(__proj1, __first1),
            *__invoke___identity_ref_Tagged_Object_ref(__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_bc1e(
    mut __first1: *const DebugSideTableEntry,
    __last1: *const DebugSideTableEntry,
    mut __first2: *const DebugSideTableEntry,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke___equal_to_ref_2dea(
            *__pred,
            __invoke___identity_ref_d2a4(*__proj1, __first1),
            __invoke___identity_ref_d2a4(*__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_const_Entry_ptr_7831(
    mut __first1: *const DebugSideTable_Entry,
    __last1: *const DebugSideTable_Entry,
    mut __first2: *const DebugSideTable_Entry,
    __pred: *mut Option<unsafe fn(*const DebugSideTable_Entry, *const DebugSideTable_Entry) -> bool>,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke_fn_ref_Entry_ref_Entry_ref(
            *__pred,
            __invoke___identity_ref_Entry_ref(*__proj1, __first1),
            __invoke___identity_ref_Entry_ref(*__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_const_Value_ptr_aaf7(
    mut __first1: *const DebugSideTable_Entry_Value,
    __last1: *const DebugSideTable_Entry_Value,
    mut __first2: *const DebugSideTable_Entry_Value,
    __pred: *mut Option<unsafe fn(*const DebugSideTable_Entry_Value, *const DebugSideTable_Entry_Value) -> bool>,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke_fn_ref_Value_ref_Value_ref(
            *__pred,
            __invoke___identity_ref_Value_ref(*__proj1, __first1),
            __invoke___identity_ref_Value_ref(*__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_const_Value_ptr_7c98(
    mut __first1: *const DebugSideTable_Entry_Value,
    __last1: *const DebugSideTable_Entry_Value,
    mut __first2: *const DebugSideTable_Entry_Value,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke___equal_to_ref_8573(
            *__pred,
            __invoke___identity_ref_Value_ref(*__proj1, __first1),
            __invoke___identity_ref_Value_ref(*__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_5e0f(
    mut __first1: __map_const_iterator_7d36,
    __last1: __map_const_iterator_7d36,
    mut __first2: __map_const_iterator_7d36,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while op_ne___map_const_iterator_7d36_ref(__first1, __last1) {
        if !__invoke___equal_to_ref_ecb9(
            __pred,
            *__invoke___identity_ref_2cc6(__proj1, __map_const_iterator_7d36::op_deref(&raw const __first1)),
            *__invoke___identity_ref_2cc6(__proj2, __map_const_iterator_7d36::op_deref(&raw const __first2)),
        ) {
            return false;
        }
        __map_const_iterator_7d36::op_inc(&raw mut __first1);
        __map_const_iterator_7d36::op_inc(&raw mut __first2);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_f970(
    mut __first1: __map_const_iterator_7125,
    __last1: __map_const_iterator_7125,
    mut __first2: __map_const_iterator_7125,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while op_ne___map_const_iterator_7125_ref(__first1, __last1) {
        if !__invoke___equal_to_ref_afd1(
            __pred,
            __invoke___identity_ref_d38d(__proj1, __map_const_iterator_7125::op_deref(&raw const __first1)),
            __invoke___identity_ref_d38d(__proj2, __map_const_iterator_7125::op_deref(&raw const __first2)),
        ) {
            return false;
        }
        __map_const_iterator_7125::op_inc(&raw mut __first1);
        __map_const_iterator_7125::op_inc(&raw mut __first2);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_eb99(
    mut __first1: __tree_const_iterator_i32_50d3,
    __last1: __tree_const_iterator_i32_50d3,
    mut __first2: __tree_const_iterator_i32_50d3,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while op_ne___tree_const_iterator_i32_50d3_ref(__first1, __last1) {
        if !__invoke___equal_to_ref_i32_ref_i32_ref(
            __pred,
            *__Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_10238(
                __proj1,
                __tree_const_iterator_i32_50d3::op_deref(&raw const __first1),
            ),
            *__Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_10238(
                __proj2,
                __tree_const_iterator_i32_50d3::op_deref(&raw const __first2),
            ),
        ) {
            return false;
        }
        __tree_const_iterator_i32_50d3::op_inc(&raw mut __first1);
        __tree_const_iterator_i32_50d3::op_inc(&raw mut __first2);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_8114(
    mut __first1: __tree_const_iterator_usize_1501,
    __last1: __tree_const_iterator_usize_1501,
    mut __first2: __tree_const_iterator_usize_1501,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while op_ne___tree_const_iterator_usize_1501_ref(__first1, __last1) {
        if !__invoke___equal_to_ref_b3aa(
            __pred,
            *__Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_5a6cc(
                __proj1,
                __tree_const_iterator_usize_1501::op_deref(&raw const __first1),
            ),
            *__Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_5a6cc(
                __proj2,
                __tree_const_iterator_usize_1501::op_deref(&raw const __first2),
            ),
        ) {
            return false;
        }
        __tree_const_iterator_usize_1501::op_inc(&raw mut __first1);
        __tree_const_iterator_usize_1501::op_inc(&raw mut __first2);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_f0c3(
    mut __first1: __tree_const_iterator_Node_ptr_cf3d,
    __last1: __tree_const_iterator_Node_ptr_cf3d,
    mut __first2: __tree_const_iterator_Node_ptr_cf3d,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while op_ne___tree_const_iterator_Node_ptr_cf3d_ref(__first1, __last1) {
        if !__invoke___equal_to_ref_d275(
            __pred,
            *__Cr___invoke___identity_ref_Node_ptr_ref___identity_ref_Node_ptr_ref_88_674cd(
                __proj1,
                __tree_const_iterator_Node_ptr_cf3d::op_deref(&raw const __first1),
            ),
            *__Cr___invoke___identity_ref_Node_ptr_ref___identity_ref_Node_ptr_ref_88_674cd(
                __proj2,
                __tree_const_iterator_Node_ptr_cf3d::op_deref(&raw const __first2),
            ),
        ) {
            return false;
        }
        __tree_const_iterator_Node_ptr_cf3d::op_inc(&raw mut __first1);
        __tree_const_iterator_Node_ptr_cf3d::op_inc(&raw mut __first2);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_eed8(
    mut __first1: __tree_const_iterator_void_ptr_6bc2,
    __last1: __tree_const_iterator_void_ptr_6bc2,
    mut __first2: __tree_const_iterator_void_ptr_6bc2,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while op_ne___tree_const_iterator_void_ptr_6bc2_ref(__first1, __last1) {
        if !__invoke___equal_to_ref_4bad(
            __pred,
            *__Cr___invoke___identity_ref_void_ptr_ref___identity_ref_void_ptr_ref_88_447bc(
                __proj1,
                __tree_const_iterator_void_ptr_6bc2::op_deref(&raw const __first1),
            ),
            *__Cr___invoke___identity_ref_void_ptr_ref___identity_ref_void_ptr_ref_88_447bc(
                __proj2,
                __tree_const_iterator_void_ptr_6bc2::op_deref(&raw const __first2),
            ),
        ) {
            return false;
        }
        __tree_const_iterator_void_ptr_6bc2::op_inc(&raw mut __first1);
        __tree_const_iterator_void_ptr_6bc2::op_inc(&raw mut __first2);
    }
    true
}

#[inline]
pub unsafe fn equal_const_u8_ptr_0340(
    __first1: *const u8,
    __last1: *const u8,
    __first2: __wrap_iter_const_u8_ptr,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_const_u8_dda9(
        __unwrap_iter_const_u8_ptr_e654(__first1),
        __unwrap_iter_const_u8_ptr_e654(__last1),
        __unwrap_iter_4975(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_f3af(
    __first1: __map_const_iterator_7d36,
    __last1: __map_const_iterator_7d36,
    __first2: __map_const_iterator_7d36,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_5e0f(
        __unwrap_iter_4c69(__first1),
        __unwrap_iter_4c69(__last1),
        __unwrap_iter_4c69(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_8a80(
    __first1: __map_const_iterator_7125,
    __last1: __map_const_iterator_7125,
    __first2: __map_const_iterator_7125,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_f970(
        __unwrap_iter_287a(__first1),
        __unwrap_iter_287a(__last1),
        __unwrap_iter_287a(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_2adb(
    __first1: __tree_const_iterator_i32_50d3,
    __last1: __tree_const_iterator_i32_50d3,
    __first2: __tree_const_iterator_i32_50d3,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_eb99(
        __unwrap_iter_8add(__first1),
        __unwrap_iter_8add(__last1),
        __unwrap_iter_8add(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_9c4c(
    __first1: __tree_const_iterator_usize_1501,
    __last1: __tree_const_iterator_usize_1501,
    __first2: __tree_const_iterator_usize_1501,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_8114(
        __unwrap_iter_e859(__first1),
        __unwrap_iter_e859(__last1),
        __unwrap_iter_e859(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_aa60(
    __first1: __tree_const_iterator_Node_ptr_cf3d,
    __last1: __tree_const_iterator_Node_ptr_cf3d,
    __first2: __tree_const_iterator_Node_ptr_cf3d,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_f0c3(
        __unwrap_iter_f621(__first1),
        __unwrap_iter_f621(__last1),
        __unwrap_iter_f621(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_58bb(
    __first1: __tree_const_iterator_void_ptr_6bc2,
    __last1: __tree_const_iterator_void_ptr_6bc2,
    __first2: __tree_const_iterator_void_ptr_6bc2,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_eed8(
        __unwrap_iter_1fa8(__first1),
        __unwrap_iter_1fa8(__last1),
        __unwrap_iter_1fa8(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_3959(
    __first1: __wrap_iter_const_i8_ptr,
    __last1: __wrap_iter_const_i8_ptr,
    __first2: __wrap_iter_const_i8_ptr,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_const_i8_c814(
        __unwrap_iter_110d(__first1),
        __unwrap_iter_110d(__last1),
        __unwrap_iter_110d(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_714e(
    __first1: __wrap_iter_const_i32_ptr,
    __last1: __wrap_iter_const_i32_ptr,
    __first2: __wrap_iter_const_i32_ptr,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_const_i32_3de7(
        __unwrap_iter_f92a(__first1),
        __unwrap_iter_f92a(__last1),
        __unwrap_iter_f92a(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_6e88(
    __first1: __wrap_iter_const_pair_i32_i32_ptr,
    __last1: __wrap_iter_const_pair_i32_i32_ptr,
    __first2: __wrap_iter_const_pair_i32_i32_ptr,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_2a37(
        __unwrap_iter_7a0c(__first1),
        __unwrap_iter_7a0c(__last1),
        __unwrap_iter_7a0c(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_043d(
    __first1: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __last1: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __first2: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_const_u16_6fe2(
        __unwrap_iter_5b39(__first1),
        __unwrap_iter_5b39(__last1),
        __unwrap_iter_5b39(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_f738(
    __first1: __wrap_iter_const_TestClass1_ptr,
    __last1: __wrap_iter_const_TestClass1_ptr,
    __first2: __wrap_iter_const_TestClass1_ptr,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_674f(
        __unwrap_iter_8a56(__first1),
        __unwrap_iter_8a56(__last1),
        __unwrap_iter_8a56(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_eee7(
    __first1: __wrap_iter_const_ScopeType_ptr,
    __last1: __wrap_iter_const_ScopeType_ptr,
    __first2: __wrap_iter_const_ScopeType_ptr,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_const_ScopeType_e9b7(
        __unwrap_iter_b2a8(__first1),
        __unwrap_iter_b2a8(__last1),
        __unwrap_iter_b2a8(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_a23a(
    __first1: __wrap_iter_const_SnapshotScopeId_ptr,
    __last1: __wrap_iter_const_SnapshotScopeId_ptr,
    __first2: __wrap_iter_const_SnapshotScopeId_ptr,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_520d(
        __unwrap_iter_c8bd(__first1),
        __unwrap_iter_c8bd(__last1),
        __unwrap_iter_c8bd(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_c1c6(
    __first1: __wrap_iter_const_NumberFormatSpan_ptr,
    __last1: __wrap_iter_const_NumberFormatSpan_ptr,
    __first2: __wrap_iter_const_NumberFormatSpan_ptr,
    mut __pred: __equal_to,
) -> bool {
    let mut proj = rt::room!(__identity);
    __equal_iter_impl_1641(
        __unwrap_iter_9daf(__first1),
        __unwrap_iter_9daf(__last1),
        __unwrap_iter_9daf(__first2),
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn equal_d72c(
    __first1: __wrap_iter_const_Tagged_Object_ptr,
    __last1: __wrap_iter_const_Tagged_Object_ptr,
    __first2: __wrap_iter_const_Tagged_Object_ptr,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_8a34(
        __unwrap_iter_32a9(__first1),
        __unwrap_iter_32a9(__last1),
        __unwrap_iter_32a9(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_62af(
    __first1: __wrap_iter_const_DebugSideTableEntry_ptr,
    __last1: __wrap_iter_const_DebugSideTableEntry_ptr,
    __first2: __wrap_iter_const_DebugSideTableEntry_ptr,
    mut __pred: __equal_to,
) -> bool {
    let mut proj = rt::room!(__identity);
    __equal_iter_impl_bc1e(
        __unwrap_iter_285a(__first1),
        __unwrap_iter_285a(__last1),
        __unwrap_iter_285a(__first2),
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn equal_const_u8_ptr_13d9(
    __first1: *const u8,
    __last1: *const u8,
    __first2: __wrap_iter_const_u8_ptr,
) -> bool {
    equal_const_u8_ptr_0340(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_7254(
    __first1: __map_const_iterator_7d36,
    __last1: __map_const_iterator_7d36,
    __first2: __map_const_iterator_7d36,
) -> bool {
    equal_f3af(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_ad48(
    __first1: __map_const_iterator_7125,
    __last1: __map_const_iterator_7125,
    __first2: __map_const_iterator_7125,
) -> bool {
    equal_8a80(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_188d(
    __first1: __tree_const_iterator_i32_50d3,
    __last1: __tree_const_iterator_i32_50d3,
    __first2: __tree_const_iterator_i32_50d3,
) -> bool {
    equal_2adb(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_7628(
    __first1: __tree_const_iterator_usize_1501,
    __last1: __tree_const_iterator_usize_1501,
    __first2: __tree_const_iterator_usize_1501,
) -> bool {
    equal_9c4c(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_9937(
    __first1: __tree_const_iterator_Node_ptr_cf3d,
    __last1: __tree_const_iterator_Node_ptr_cf3d,
    __first2: __tree_const_iterator_Node_ptr_cf3d,
) -> bool {
    equal_aa60(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_df3b(
    __first1: __tree_const_iterator_void_ptr_6bc2,
    __last1: __tree_const_iterator_void_ptr_6bc2,
    __first2: __tree_const_iterator_void_ptr_6bc2,
) -> bool {
    equal_58bb(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_2bf7(
    __first1: __wrap_iter_const_i8_ptr,
    __last1: __wrap_iter_const_i8_ptr,
    __first2: __wrap_iter_const_i8_ptr,
) -> bool {
    equal_3959(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_019e(
    __first1: __wrap_iter_const_i32_ptr,
    __last1: __wrap_iter_const_i32_ptr,
    __first2: __wrap_iter_const_i32_ptr,
) -> bool {
    equal_714e(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_b922(
    __first1: __wrap_iter_const_pair_i32_i32_ptr,
    __last1: __wrap_iter_const_pair_i32_i32_ptr,
    __first2: __wrap_iter_const_pair_i32_i32_ptr,
) -> bool {
    equal_6e88(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_ccd1(
    __first1: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __last1: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __first2: __Cr___wrap_iter_const_u16_ptr_b8fd7,
) -> bool {
    equal_043d(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_1550(
    __first1: __wrap_iter_const_TestClass1_ptr,
    __last1: __wrap_iter_const_TestClass1_ptr,
    __first2: __wrap_iter_const_TestClass1_ptr,
) -> bool {
    equal_f738(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_f4eb(
    __first1: __wrap_iter_const_ScopeType_ptr,
    __last1: __wrap_iter_const_ScopeType_ptr,
    __first2: __wrap_iter_const_ScopeType_ptr,
) -> bool {
    equal_eee7(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_db20(
    __first1: __wrap_iter_const_SnapshotScopeId_ptr,
    __last1: __wrap_iter_const_SnapshotScopeId_ptr,
    __first2: __wrap_iter_const_SnapshotScopeId_ptr,
) -> bool {
    equal_a23a(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_8b8b(
    __first1: __wrap_iter_const_NumberFormatSpan_ptr,
    __last1: __wrap_iter_const_NumberFormatSpan_ptr,
    __first2: __wrap_iter_const_NumberFormatSpan_ptr,
) -> bool {
    equal_c1c6(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_7da0(
    __first1: __wrap_iter_const_Tagged_Object_ptr,
    __last1: __wrap_iter_const_Tagged_Object_ptr,
    __first2: __wrap_iter_const_Tagged_Object_ptr,
) -> bool {
    equal_d72c(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_9855(
    __first1: __wrap_iter_const_DebugSideTableEntry_ptr,
    __last1: __wrap_iter_const_DebugSideTableEntry_ptr,
    __first2: __wrap_iter_const_DebugSideTableEntry_ptr,
) -> bool {
    equal_62af(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn __equal_impl_1_i8_ptr_i8_ptr_7bf2(
    __first1: *mut i8,
    __last1: *mut i8,
    __first2: *mut i8,
    __last2: *mut i8,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __equal_iter_impl_i8_i8___equal_to_4ffe(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_1_i8_ptr_i8_ptr_0408(
    __first1: *mut i8,
    __last1: *mut i8,
    __first2: *const i8,
    __last2: *const i8,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __equal_iter_impl_i8_const_i8_1fad(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_1_const_i8_ptr_6db3(
    __first1: *const i8,
    __last1: *const i8,
    __first2: *const i8,
    __last2: *const i8,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __equal_iter_impl_const_i8_c814(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_1_const_u8_ptr_da96(
    __first1: *const u8,
    __last1: *const u8,
    __first2: *const u8,
    __last2: *const u8,
    __comp: equal_to,
    __proj1: identity,
    __proj2: identity,
) -> bool {
    __equal_iter_impl_const_u8_ce00(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_1_f3a3(
    __first1: *const DebugSideTable_Entry,
    __last1: *const DebugSideTable_Entry,
    __first2: *const DebugSideTable_Entry,
    __last2: *const DebugSideTable_Entry,
    __comp: *mut Option<unsafe fn(*const DebugSideTable_Entry, *const DebugSideTable_Entry) -> bool>,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    __equal_iter_impl_const_Entry_ptr_7831(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_1_539a(
    __first1: *const DebugSideTable_Entry_Value,
    __last1: *const DebugSideTable_Entry_Value,
    __first2: *const DebugSideTable_Entry_Value,
    __last2: *const DebugSideTable_Entry_Value,
    __comp: *mut Option<unsafe fn(*const DebugSideTable_Entry_Value, *const DebugSideTable_Entry_Value) -> bool>,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    __equal_iter_impl_const_Value_ptr_aaf7(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_1_187b(
    __first1: *const DebugSideTable_Entry_Value,
    __last1: *const DebugSideTable_Entry_Value,
    __first2: *const DebugSideTable_Entry_Value,
    __last2: *const DebugSideTable_Entry_Value,
    __comp: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    __equal_iter_impl_const_Value_ptr_7c98(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_1_i32_ptr_aebb(
    __first1: *mut i32,
    __last1: *mut i32,
    __first2: *const i32,
    __last2: *const i32,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __equal_iter_impl_i32_const_i32_17cc(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_1_i32_ptr_0f5a(
    __first1: *mut i32,
    __last1: *mut i32,
    __first2: *mut i32,
    __last2: *mut i32,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __equal_iter_impl_i32_i32_2175(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_1_u8_ptr_u8_ptr_3d97(
    __first1: *mut u8,
    __last1: *mut u8,
    __first2: *mut u8,
    __last2: *mut u8,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __equal_iter_impl_u8_u8___equal_to_94ef(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __equal_impl_1_u16_ptr_16a4(
    __first1: *mut u16,
    __last1: *mut u16,
    __first2: *const u16,
    __last2: *const u16,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __equal_iter_impl_u16_const_u16_8def(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn equal_i8_ptr_i8_ptr___equal_to(
    __first1: *mut i8,
    __last1: *mut i8,
    __first2: *mut i8,
    __last2: *mut i8,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_i8_ptr_i8_ptr_7bf2(
        __unwrap_iter_i8_ptr_c87f(__first1),
        __unwrap_iter_i8_ptr_c87f(__last1),
        __unwrap_iter_i8_ptr_c87f(__first2),
        __unwrap_iter_i8_ptr_c87f(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_i8_ptr_const_i8_ptr___equal_to(
    __first1: *mut i8,
    __last1: *mut i8,
    __first2: *const i8,
    __last2: *const i8,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_i8_ptr_i8_ptr_0408(
        __unwrap_iter_i8_ptr_c87f(__first1),
        __unwrap_iter_i8_ptr_c87f(__last1),
        __unwrap_iter_const_i8_ptr_cc25(__first2),
        __unwrap_iter_const_i8_ptr_cc25(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_const_i8_ptr_804c(
    __first1: *const i8,
    __last1: *const i8,
    __first2: *const i8,
    __last2: *const i8,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_const_i8_ptr_6db3(
        __unwrap_iter_const_i8_ptr_cc25(__first1),
        __unwrap_iter_const_i8_ptr_cc25(__last1),
        __unwrap_iter_const_i8_ptr_cc25(__first2),
        __unwrap_iter_const_i8_ptr_cc25(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_const_i32_ptr_60ff(
    __first1: *const i32,
    __last1: *const i32,
    __first2: *const i32,
    __last2: *const i32,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_const_i32_ptr_0213(
        __unwrap_iter_const_i32_ptr_d508(__first1),
        __unwrap_iter_const_i32_ptr_d508(__last1),
        __unwrap_iter_const_i32_ptr_d508(__first2),
        __unwrap_iter_const_i32_ptr_d508(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_const_u8_ptr_1e50(
    __first1: *const u8,
    __last1: *const u8,
    __first2: __wrap_iter_const_u8_ptr,
    __last2: __wrap_iter_const_u8_ptr,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != op_sub_const_u8_ptr(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_const_u8_ptr_4613(
        __unwrap_iter_const_u8_ptr_e654(__first1),
        __unwrap_iter_const_u8_ptr_e654(__last1),
        __unwrap_iter_4975(__first2),
        __unwrap_iter_4975(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_const_Value_ptr_63b1(
    __first1: *const DebugSideTable_Entry_Value,
    __last1: *const DebugSideTable_Entry_Value,
    __first2: *const DebugSideTable_Entry_Value,
    __last2: *const DebugSideTable_Entry_Value,
    mut __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let mut proj = rt::room!(__identity);
    __equal_impl_1_187b(
        __unwrap_iter_const_Value_ptr_31d4(__first1),
        __unwrap_iter_const_Value_ptr_31d4(__last1),
        __unwrap_iter_const_Value_ptr_31d4(__first2),
        __unwrap_iter_const_Value_ptr_31d4(__last2),
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn equal_i32_ptr_const_i32_ptr___equal_to(
    __first1: *mut i32,
    __last1: *mut i32,
    __first2: *const i32,
    __last2: *const i32,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_i32_ptr_aebb(
        __unwrap_iter_i32_ptr_75bc(__first1),
        __unwrap_iter_i32_ptr_75bc(__last1),
        __unwrap_iter_const_i32_ptr_d508(__first2),
        __unwrap_iter_const_i32_ptr_d508(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_i32_ptr_i32_ptr___equal_to(
    __first1: *mut i32,
    __last1: *mut i32,
    __first2: *mut i32,
    __last2: *mut i32,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_i32_ptr_0f5a(
        __unwrap_iter_i32_ptr_75bc(__first1),
        __unwrap_iter_i32_ptr_75bc(__last1),
        __unwrap_iter_i32_ptr_75bc(__first2),
        __unwrap_iter_i32_ptr_75bc(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_i32_ptr_067b(
    __first1: *mut i32,
    __last1: *mut i32,
    __first2: __wrap_iter_const_i32_ptr,
    __last2: __wrap_iter_const_i32_ptr,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != op_sub_const_i32_ptr(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_i32_ptr_aebb(
        __unwrap_iter_i32_ptr_75bc(__first1),
        __unwrap_iter_i32_ptr_75bc(__last1),
        __unwrap_iter_f92a(__first2),
        __unwrap_iter_f92a(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_252f(
    __first1: __wrap_iter_i8_ptr,
    __last1: __wrap_iter_i8_ptr,
    __first2: __wrap_iter_const_i8_ptr,
    __last2: __wrap_iter_const_i8_ptr,
    __pred: __equal_to,
) -> bool {
    if op_sub_i8_ptr(__last1, __first1) != op_sub_const_i8_ptr(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_i8_ptr_i8_ptr_0408(
        __unwrap_iter_4941(__first1),
        __unwrap_iter_4941(__last1),
        __unwrap_iter_110d(__first2),
        __unwrap_iter_110d(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_2fa3(
    __first1: __wrap_iter_const_Entry_ptr,
    __last1: __wrap_iter_const_Entry_ptr,
    __first2: __wrap_iter_const_Entry_ptr,
    __last2: __wrap_iter_const_Entry_ptr,
    mut __pred: Option<unsafe fn(*const DebugSideTable_Entry, *const DebugSideTable_Entry) -> bool>,
) -> bool {
    if op_sub_const_Entry_ptr(__last1, __first1) != op_sub_const_Entry_ptr(__last2, __first2) {
        return false;
    }
    let mut proj = rt::room!(__identity);
    __equal_impl_1_f3a3(
        __unwrap_iter_17df(__first1),
        __unwrap_iter_17df(__last1),
        __unwrap_iter_17df(__first2),
        __unwrap_iter_17df(__last2),
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn equal_1664(
    __first1: __Cr___wrap_iter_const_Value_ptr_6149b,
    __last1: __Cr___wrap_iter_const_Value_ptr_6149b,
    __first2: __Cr___wrap_iter_const_Value_ptr_6149b,
    __last2: __Cr___wrap_iter_const_Value_ptr_6149b,
    mut __pred: Option<unsafe fn(*const DebugSideTable_Entry_Value, *const DebugSideTable_Entry_Value) -> bool>,
) -> bool {
    if op_sub_const_Value_ptr(__last1, __first1) != op_sub_const_Value_ptr(__last2, __first2) {
        return false;
    }
    let mut proj = rt::room!(__identity);
    __equal_impl_1_539a(
        __unwrap_iter_1565(__first1),
        __unwrap_iter_1565(__last1),
        __unwrap_iter_1565(__first2),
        __unwrap_iter_1565(__last2),
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn equal_5e37(
    __first1: __wrap_iter_i32_ptr,
    __last1: __wrap_iter_i32_ptr,
    __first2: __wrap_iter_const_i32_ptr,
    __last2: __wrap_iter_const_i32_ptr,
    __pred: __equal_to,
) -> bool {
    if op_sub_i32_ptr(__last1, __first1) != op_sub_const_i32_ptr(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_i32_ptr_aebb(
        __unwrap_iter_1c2c(__first1),
        __unwrap_iter_1c2c(__last1),
        __unwrap_iter_f92a(__first2),
        __unwrap_iter_f92a(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_b549(
    __first1: __wrap_iter_u8_ptr,
    __last1: __wrap_iter_u8_ptr,
    __first2: __wrap_iter_const_u8_ptr,
    __last2: __wrap_iter_const_u8_ptr,
    __pred: __equal_to,
) -> bool {
    if op_sub_u8_ptr(__last1, __first1) != op_sub_const_u8_ptr(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_u8_ptr_u8_ptr_902d(
        __unwrap_iter_0d20(__first1),
        __unwrap_iter_0d20(__last1),
        __unwrap_iter_4975(__first2),
        __unwrap_iter_4975(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_6b41(
    __first1: __Cr___wrap_iter_u16_ptr_d44c5,
    __last1: __Cr___wrap_iter_u16_ptr_d44c5,
    __first2: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __last2: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __pred: __equal_to,
) -> bool {
    if op_sub_u16_ptr(__last1, __first1) != op_sub_const_u16_ptr(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_u16_ptr_16a4(
        __unwrap_iter_25c8(__first1),
        __unwrap_iter_25c8(__last1),
        __unwrap_iter_5b39(__first2),
        __unwrap_iter_5b39(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_u8_ptr_u8_ptr___equal_to(
    __first1: *mut u8,
    __last1: *mut u8,
    __first2: *mut u8,
    __last2: *mut u8,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl_1_u8_ptr_u8_ptr_3d97(
        __unwrap_iter_u8_ptr_6b9a(__first1),
        __unwrap_iter_u8_ptr_6b9a(__last1),
        __unwrap_iter_u8_ptr_6b9a(__first2),
        __unwrap_iter_u8_ptr_6b9a(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_i8_ptr_i8_ptr(__first1: *mut i8, __last1: *mut i8, __first2: *mut i8, __last2: *mut i8) -> bool {
    equal_i8_ptr_i8_ptr___equal_to(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_i8_ptr_const_i8_ptr(
    __first1: *mut i8,
    __last1: *mut i8,
    __first2: *const i8,
    __last2: *const i8,
) -> bool {
    equal_i8_ptr_const_i8_ptr___equal_to(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_const_i8_ptr_const_i8_ptr(
    __first1: *const i8,
    __last1: *const i8,
    __first2: *const i8,
    __last2: *const i8,
) -> bool {
    equal_const_i8_ptr_804c(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_const_i32_ptr_const_i32_ptr(
    __first1: *const i32,
    __last1: *const i32,
    __first2: *const i32,
    __last2: *const i32,
) -> bool {
    equal_const_i32_ptr_60ff(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_const_u8_ptr_bafa(
    __first1: *const u8,
    __last1: *const u8,
    __first2: __wrap_iter_const_u8_ptr,
    __last2: __wrap_iter_const_u8_ptr,
) -> bool {
    equal_const_u8_ptr_1e50(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_const_Value_ptr_const_Value_ptr(
    __first1: *const DebugSideTable_Entry_Value,
    __last1: *const DebugSideTable_Entry_Value,
    __first2: *const DebugSideTable_Entry_Value,
    __last2: *const DebugSideTable_Entry_Value,
) -> bool {
    equal_const_Value_ptr_63b1(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_i32_ptr_const_i32_ptr(
    __first1: *mut i32,
    __last1: *mut i32,
    __first2: *const i32,
    __last2: *const i32,
) -> bool {
    equal_i32_ptr_const_i32_ptr___equal_to(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_i32_ptr_i32_ptr(
    __first1: *mut i32,
    __last1: *mut i32,
    __first2: *mut i32,
    __last2: *mut i32,
) -> bool {
    equal_i32_ptr_i32_ptr___equal_to(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_i32_ptr_a686(
    __first1: *mut i32,
    __last1: *mut i32,
    __first2: __wrap_iter_const_i32_ptr,
    __last2: __wrap_iter_const_i32_ptr,
) -> bool {
    equal_i32_ptr_067b(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_7d4e(
    __first1: __wrap_iter_i8_ptr,
    __last1: __wrap_iter_i8_ptr,
    __first2: __wrap_iter_const_i8_ptr,
    __last2: __wrap_iter_const_i8_ptr,
) -> bool {
    equal_252f(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_e889(
    __first1: __wrap_iter_i32_ptr,
    __last1: __wrap_iter_i32_ptr,
    __first2: __wrap_iter_const_i32_ptr,
    __last2: __wrap_iter_const_i32_ptr,
) -> bool {
    equal_5e37(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_04d8(
    __first1: __wrap_iter_u8_ptr,
    __last1: __wrap_iter_u8_ptr,
    __first2: __wrap_iter_const_u8_ptr,
    __last2: __wrap_iter_const_u8_ptr,
) -> bool {
    equal_b549(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_0f68(
    __first1: __Cr___wrap_iter_u16_ptr_d44c5,
    __last1: __Cr___wrap_iter_u16_ptr_d44c5,
    __first2: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __last2: __Cr___wrap_iter_const_u16_ptr_b8fd7,
) -> bool {
    equal_6b41(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_u8_ptr_u8_ptr(__first1: *mut u8, __last1: *mut u8, __first2: *mut u8, __last2: *mut u8) -> bool {
    equal_u8_ptr_u8_ptr___equal_to(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}
