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
use crate::lib::__algorithm::equal::{
    __Cr___equal_impl_T_T_T_T___equal_to_ref___identity_ref___identit_90a6d, __equal_impl, __equal_iter_impl,
};
use crate::lib::__algorithm::unwrap_iter::{
    __Cr___unwrap_iter_T_62_4b333, __Cr___unwrap_iter_T_62_5a597, __Cr___unwrap_iter_T_62_94129,
};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__Cr_op_sub_T_T_218_d2053, __wrap_iter, __wrap_iter_const_pair_i32_i32_ptr};
use crate::lib::__tree::{
    __Cr___tree_node_51565, __Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator_17de,
    __tree_const_iterator_5da7, __tree_const_iterator_i32_50d3, __tree_const_iterator_usize_1501,
    __tree_node___value_type_Key_Key_void_ptr, __tree_node___value_type_i32_i32_void_ptr,
};
use crate::lib::__type_traits::invoke::{
    __Cr___invoke___equal_to_ref_T_T_88_fe419, __invoke___equal_to_ref_i32_ref_i32_ref_88,
    __invoke___equal_to_ref_usize_ref_usize_ref_88, __invoke___identity_ref,
};
use crate::lib::__utility::pair::pair;
use crate::lib::map::{__Cr_op_ne_T_T_02a41, __map_const_iterator};
use crate::src::objects::intl_objects::NumberFormatSpan;
use crate::src::objects::tagged::Tagged_Object;
use crate::src::wasm::wasm_debug::DebugSideTable_Entry_Value;
use crate::test_::unittests::base::logging_unittest::TestClass1;
use crate::test_::unittests::compiler::gap_resolver_unittest::InterpreterState_Key;
use crate::test_::unittests::copies::lib::__type_traits::invoke::{
    __invoke___equal_to_ref_2dea, __invoke___equal_to_ref_7572, __invoke___equal_to_ref_8573,
    __invoke___equal_to_ref_8da0, __invoke___equal_to_ref_afd1, __invoke___equal_to_ref_ebfc,
};
use crate::test_::unittests::wasm::liftoff_inspection_unittest::DebugSideTableEntry;

#[inline]
pub unsafe fn __equal_iter_impl_2a37(
    mut __first1: *const pair<i32, i32>,
    __last1: *const pair<i32, i32>,
    mut __first2: *const pair<i32, i32>,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while __first1 != __last1 {
        if !__Cr___invoke___equal_to_ref_T_T_88_fe419(
            __pred,
            *__invoke___identity_ref::<*const pair<i32, i32>>(__proj1, __first1),
            *__invoke___identity_ref::<*const pair<i32, i32>>(__proj2, __first2),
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
            *__invoke___identity_ref::<*const TestClass1>(__proj1, __first1),
            *__invoke___identity_ref::<*const TestClass1>(__proj2, __first2),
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
            __invoke___identity_ref::<*const NumberFormatSpan>(*__proj1, __first1),
            __invoke___identity_ref::<*const NumberFormatSpan>(*__proj2, __first2),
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
            *__invoke___identity_ref::<*const Tagged_Object>(__proj1, __first1),
            *__invoke___identity_ref::<*const Tagged_Object>(__proj2, __first2),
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
            __invoke___identity_ref::<*const DebugSideTableEntry>(*__proj1, __first1),
            __invoke___identity_ref::<*const DebugSideTableEntry>(*__proj2, __first2),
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
            __invoke___identity_ref::<*const DebugSideTable_Entry_Value>(*__proj1, __first1),
            __invoke___identity_ref::<*const DebugSideTable_Entry_Value>(*__proj2, __first2),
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
    mut __first1: __map_const_iterator<__tree_const_iterator_5da7>,
    __last1: __map_const_iterator<__tree_const_iterator_5da7>,
    mut __first2: __map_const_iterator<__tree_const_iterator_5da7>,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while __Cr_op_ne_T_T_02a41::<i32, i32, __tree_node___value_type_i32_i32_void_ptr>(__first1, __last1) {
        if !__Cr___invoke___equal_to_ref_T_T_88_fe419(
            __pred,
            *__invoke___identity_ref::<*const pair<i32, i32>>(
                __proj1,
                __map_const_iterator::<__tree_const_iterator_5da7>::__Cr_op_deref_const_cfabb(&raw const __first1),
            ),
            *__invoke___identity_ref::<*const pair<i32, i32>>(
                __proj2,
                __map_const_iterator::<__tree_const_iterator_5da7>::__Cr_op_deref_const_cfabb(&raw const __first2),
            ),
        ) {
            return false;
        }
        __map_const_iterator::<__tree_const_iterator_5da7>::op_inc(&raw mut __first1);
        __map_const_iterator::<__tree_const_iterator_5da7>::op_inc(&raw mut __first2);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_f970(
    mut __first1: __map_const_iterator<__tree_const_iterator_17de>,
    __last1: __map_const_iterator<__tree_const_iterator_17de>,
    mut __first2: __map_const_iterator<__tree_const_iterator_17de>,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while __Cr_op_ne_T_T_02a41::<InterpreterState_Key, InterpreterState_Key, __tree_node___value_type_Key_Key_void_ptr>(
        __first1, __last1,
    ) {
        if !__invoke___equal_to_ref_afd1(
            __pred,
            __invoke___identity_ref::<*const pair<InterpreterState_Key, InterpreterState_Key>>(
                __proj1,
                __map_const_iterator::<__tree_const_iterator_17de>::__Cr_op_deref_const_cfabb(&raw const __first1),
            ),
            __invoke___identity_ref::<*const pair<InterpreterState_Key, InterpreterState_Key>>(
                __proj2,
                __map_const_iterator::<__tree_const_iterator_17de>::__Cr_op_deref_const_cfabb(&raw const __first2),
            ),
        ) {
            return false;
        }
        __map_const_iterator::<__tree_const_iterator_17de>::op_inc(&raw mut __first1);
        __map_const_iterator::<__tree_const_iterator_17de>::op_inc(&raw mut __first2);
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
    while __Cr_op_ne_T_T_76893::<i32, __Cr___tree_node_51565<i32>>(__first1, __last1) {
        if !__invoke___equal_to_ref_i32_ref_i32_ref_88(
            __pred,
            *__invoke___identity_ref::<*const i32>(
                __proj1,
                __tree_const_iterator_i32_50d3::__Cr_op_deref_const_d92db(&raw const __first1),
            ),
            *__invoke___identity_ref::<*const i32>(
                __proj2,
                __tree_const_iterator_i32_50d3::__Cr_op_deref_const_d92db(&raw const __first2),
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
    while __Cr_op_ne_T_T_76893::<usize, __Cr___tree_node_c55ed<usize, usize>>(__first1, __last1) {
        if !__invoke___equal_to_ref_usize_ref_usize_ref_88(
            __pred,
            *__invoke___identity_ref::<*const usize>(
                __proj1,
                __tree_const_iterator_usize_1501::__Cr_op_deref_const_5e1ef(&raw const __first1),
            ),
            *__invoke___identity_ref::<*const usize>(
                __proj2,
                __tree_const_iterator_usize_1501::__Cr_op_deref_const_5e1ef(&raw const __first2),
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
pub unsafe fn equal_const_u8_ptr_0340(
    __first1: *const u8,
    __last1: *const u8,
    __first2: __wrap_iter<*const u8>,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl::<u8, __equal_to, __identity>(
        __Cr___unwrap_iter_T_62_5a597::<*const u8>(__first1),
        __Cr___unwrap_iter_T_62_5a597::<*const u8>(__last1),
        __Cr___unwrap_iter_T_62_94129::<*const u8>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_f3af(
    __first1: __map_const_iterator<__tree_const_iterator_5da7>,
    __last1: __map_const_iterator<__tree_const_iterator_5da7>,
    __first2: __map_const_iterator<__tree_const_iterator_5da7>,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_5e0f(
        __Cr___unwrap_iter_T_62_4b333::<__map_const_iterator<__tree_const_iterator_5da7>>(__first1),
        __Cr___unwrap_iter_T_62_4b333::<__map_const_iterator<__tree_const_iterator_5da7>>(__last1),
        __Cr___unwrap_iter_T_62_4b333::<__map_const_iterator<__tree_const_iterator_5da7>>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_8a80(
    __first1: __map_const_iterator<__tree_const_iterator_17de>,
    __last1: __map_const_iterator<__tree_const_iterator_17de>,
    __first2: __map_const_iterator<__tree_const_iterator_17de>,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_f970(
        __Cr___unwrap_iter_T_62_4b333::<__map_const_iterator<__tree_const_iterator_17de>>(__first1),
        __Cr___unwrap_iter_T_62_4b333::<__map_const_iterator<__tree_const_iterator_17de>>(__last1),
        __Cr___unwrap_iter_T_62_4b333::<__map_const_iterator<__tree_const_iterator_17de>>(__first2),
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
        __Cr___unwrap_iter_T_62_4b333::<__tree_const_iterator_i32_50d3>(__first1),
        __Cr___unwrap_iter_T_62_4b333::<__tree_const_iterator_i32_50d3>(__last1),
        __Cr___unwrap_iter_T_62_4b333::<__tree_const_iterator_i32_50d3>(__first2),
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
        __Cr___unwrap_iter_T_62_4b333::<__tree_const_iterator_usize_1501>(__first1),
        __Cr___unwrap_iter_T_62_4b333::<__tree_const_iterator_usize_1501>(__last1),
        __Cr___unwrap_iter_T_62_4b333::<__tree_const_iterator_usize_1501>(__first2),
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
        __Cr___unwrap_iter_T_62_94129::<*const pair<i32, i32>>(__first1),
        __Cr___unwrap_iter_T_62_94129::<*const pair<i32, i32>>(__last1),
        __Cr___unwrap_iter_T_62_94129::<*const pair<i32, i32>>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_f738(
    __first1: __wrap_iter<*const TestClass1>,
    __last1: __wrap_iter<*const TestClass1>,
    __first2: __wrap_iter<*const TestClass1>,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_674f(
        __Cr___unwrap_iter_T_62_94129::<*const TestClass1>(__first1),
        __Cr___unwrap_iter_T_62_94129::<*const TestClass1>(__last1),
        __Cr___unwrap_iter_T_62_94129::<*const TestClass1>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_c1c6(
    __first1: __wrap_iter<*const NumberFormatSpan>,
    __last1: __wrap_iter<*const NumberFormatSpan>,
    __first2: __wrap_iter<*const NumberFormatSpan>,
    mut __pred: __equal_to,
) -> bool {
    let mut proj = rt::room!(__identity);
    __equal_iter_impl_1641(
        __Cr___unwrap_iter_T_62_94129::<*const NumberFormatSpan>(__first1),
        __Cr___unwrap_iter_T_62_94129::<*const NumberFormatSpan>(__last1),
        __Cr___unwrap_iter_T_62_94129::<*const NumberFormatSpan>(__first2),
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn equal_d72c(
    __first1: __wrap_iter<*const Tagged_Object>,
    __last1: __wrap_iter<*const Tagged_Object>,
    __first2: __wrap_iter<*const Tagged_Object>,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_8a34(
        __Cr___unwrap_iter_T_62_94129::<*const Tagged_Object>(__first1),
        __Cr___unwrap_iter_T_62_94129::<*const Tagged_Object>(__last1),
        __Cr___unwrap_iter_T_62_94129::<*const Tagged_Object>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_62af(
    __first1: __wrap_iter<*const DebugSideTableEntry>,
    __last1: __wrap_iter<*const DebugSideTableEntry>,
    __first2: __wrap_iter<*const DebugSideTableEntry>,
    mut __pred: __equal_to,
) -> bool {
    let mut proj = rt::room!(__identity);
    __equal_iter_impl_bc1e(
        __Cr___unwrap_iter_T_62_94129::<*const DebugSideTableEntry>(__first1),
        __Cr___unwrap_iter_T_62_94129::<*const DebugSideTableEntry>(__last1),
        __Cr___unwrap_iter_T_62_94129::<*const DebugSideTableEntry>(__first2),
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn equal_const_u8_ptr_13d9(
    __first1: *const u8,
    __last1: *const u8,
    __first2: __wrap_iter<*const u8>,
) -> bool {
    equal_const_u8_ptr_0340(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_7254(
    __first1: __map_const_iterator<__tree_const_iterator_5da7>,
    __last1: __map_const_iterator<__tree_const_iterator_5da7>,
    __first2: __map_const_iterator<__tree_const_iterator_5da7>,
) -> bool {
    equal_f3af(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_ad48(
    __first1: __map_const_iterator<__tree_const_iterator_17de>,
    __last1: __map_const_iterator<__tree_const_iterator_17de>,
    __first2: __map_const_iterator<__tree_const_iterator_17de>,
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
pub unsafe fn equal_b922(
    __first1: __wrap_iter_const_pair_i32_i32_ptr,
    __last1: __wrap_iter_const_pair_i32_i32_ptr,
    __first2: __wrap_iter_const_pair_i32_i32_ptr,
) -> bool {
    equal_6e88(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_1550(
    __first1: __wrap_iter<*const TestClass1>,
    __last1: __wrap_iter<*const TestClass1>,
    __first2: __wrap_iter<*const TestClass1>,
) -> bool {
    equal_f738(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_8b8b(
    __first1: __wrap_iter<*const NumberFormatSpan>,
    __last1: __wrap_iter<*const NumberFormatSpan>,
    __first2: __wrap_iter<*const NumberFormatSpan>,
) -> bool {
    equal_c1c6(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_7da0(
    __first1: __wrap_iter<*const Tagged_Object>,
    __last1: __wrap_iter<*const Tagged_Object>,
    __first2: __wrap_iter<*const Tagged_Object>,
) -> bool {
    equal_d72c(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_9855(
    __first1: __wrap_iter<*const DebugSideTableEntry>,
    __last1: __wrap_iter<*const DebugSideTableEntry>,
    __first2: __wrap_iter<*const DebugSideTableEntry>,
) -> bool {
    equal_62af(__first1, __last1, __first2, rt::zeroed!(__equal_to))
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
pub unsafe fn equal_const_u8_ptr_1e50(
    __first1: *const u8,
    __last1: *const u8,
    __first2: __wrap_iter<*const u8>,
    __last2: __wrap_iter<*const u8>,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != __Cr_op_sub_T_T_218_d2053::<u8>(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl::<u8, __equal_to, __identity>(
        __Cr___unwrap_iter_T_62_5a597::<*const u8>(__first1),
        __Cr___unwrap_iter_T_62_5a597::<*const u8>(__last1),
        __Cr___unwrap_iter_T_62_94129::<*const u8>(__first2),
        __Cr___unwrap_iter_T_62_94129::<*const u8>(__last2),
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
        __Cr___unwrap_iter_T_62_5a597::<*const DebugSideTable_Entry_Value>(__first1),
        __Cr___unwrap_iter_T_62_5a597::<*const DebugSideTable_Entry_Value>(__last1),
        __Cr___unwrap_iter_T_62_5a597::<*const DebugSideTable_Entry_Value>(__first2),
        __Cr___unwrap_iter_T_62_5a597::<*const DebugSideTable_Entry_Value>(__last2),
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
    __Cr___equal_impl_T_T_T_T___equal_to_ref___identity_ref___identit_90a6d::<i32>(
        __Cr___unwrap_iter_T_62_5a597::<*mut i32>(__first1),
        __Cr___unwrap_iter_T_62_5a597::<*mut i32>(__last1),
        __Cr___unwrap_iter_T_62_5a597::<*const i32>(__first2),
        __Cr___unwrap_iter_T_62_5a597::<*const i32>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_i32_ptr_067b(
    __first1: *mut i32,
    __last1: *mut i32,
    __first2: __wrap_iter<*const i32>,
    __last2: __wrap_iter<*const i32>,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != __Cr_op_sub_T_T_218_d2053::<i32>(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __Cr___equal_impl_T_T_T_T___equal_to_ref___identity_ref___identit_90a6d::<i32>(
        __Cr___unwrap_iter_T_62_5a597::<*mut i32>(__first1),
        __Cr___unwrap_iter_T_62_5a597::<*mut i32>(__last1),
        __Cr___unwrap_iter_T_62_94129::<*const i32>(__first2),
        __Cr___unwrap_iter_T_62_94129::<*const i32>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_const_u8_ptr_bafa(
    __first1: *const u8,
    __last1: *const u8,
    __first2: __wrap_iter<*const u8>,
    __last2: __wrap_iter<*const u8>,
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
pub unsafe fn equal_i32_ptr_a686(
    __first1: *mut i32,
    __last1: *mut i32,
    __first2: __wrap_iter<*const i32>,
    __last2: __wrap_iter<*const i32>,
) -> bool {
    equal_i32_ptr_067b(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}
