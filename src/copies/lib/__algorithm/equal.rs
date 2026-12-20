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
use crate::lib::__algorithm::equal::__Cr___equal_impl_T_T_T_T___equal_to_ref___identity_ref___identit_4bc0f;
use crate::lib::__algorithm::unwrap_iter::{
    __Cr___unwrap_iter_T_62_4b333, __Cr___unwrap_iter_T_62_5a597, __Cr___unwrap_iter_T_62_94129,
};
use crate::lib::__functional::bind_front::__bind_front_t;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__Cr_op_sub_T_T_218_d2053, __wrap_iter};
use crate::lib::__tree::{__Cr___tree_node_c55ed, __tree_const_iterator_5906, __tree_const_iterator_fb22, __tree_node_f711};
use crate::lib::__type_traits::invoke::__invoke___identity_ref;
use crate::lib::__utility::pair::{pair, pair_Node_ptr_ZoneCompactSet_MapRef};
use crate::lib::map::{__Cr_op_ne_T_T_02a41, __map_const_iterator};
use crate::lib::string::basic_string;
use crate::opaque::__value_type_Node_ptr_ZoneCompactSet_MapRef;
use crate::src::codegen::machine_type::MachineType;
use crate::src::compiler::heap_refs::MapRef;
use crate::src::compiler::load_elimination::LoadElimination_FieldInfo;
use crate::src::compiler::node::Node;
use crate::src::compiler::turboshaft::index::OpIndex;
use crate::src::copies::lib::__type_traits::invoke::{
    __invoke_3bdb, __invoke_4210, __invoke___equal_to_ref_1c06, __invoke___equal_to_ref_35e4,
    __invoke___equal_to_ref_5510, __invoke___equal_to_ref_6c3d, __invoke___equal_to_ref_7dcb,
    __invoke___equal_to_ref_c7d8, __invoke___equal_to_ref_i8_ref_u8_ref, __invoke___equal_to_ref_u8_ref_i8_ref,
};
use crate::src::wasm::canonical_types::{TypeCanonicalizer_CanonicalEquality, TypeCanonicalizer_CanonicalType};
use crate::src::wasm::value_type::{CanonicalValueType, ValueType};
use crate::src::zone::zone_compact_set::ZoneCompactSet;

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
            *__invoke___identity_ref::<*const i8>(__proj1, __first1),
            *__invoke___identity_ref::<*const u8>(__proj2, __first2),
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
    mut __first1: *const basic_string<i8>,
    __last1: *const basic_string<i8>,
    mut __first2: *const basic_string<i8>,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke___equal_to_ref_1c06(
            __pred,
            __invoke___identity_ref::<*const basic_string<i8>>(__proj1, __first1),
            __invoke___identity_ref::<*const basic_string<i8>>(__proj2, __first2),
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
            *__invoke___identity_ref::<*const u8>(__proj1, __first1),
            *__invoke___identity_ref::<*const i8>(__proj2, __first2),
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
            *__invoke___identity_ref::<*const OpIndex>(__proj1, __first1),
            *__invoke___identity_ref::<*const OpIndex>(__proj2, __first2),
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
    __pred: *mut __bind_front_t<*const TypeCanonicalizer_CanonicalEquality>,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke_3bdb(
            __pred,
            *__invoke___identity_ref::<*const CanonicalValueType>(*__proj1, __first1),
            *__invoke___identity_ref::<*const CanonicalValueType>(*__proj2, __first2),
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
    __pred: *mut __bind_front_t<*const TypeCanonicalizer_CanonicalEquality>,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    while __first1 != __last1 {
        if !__invoke_4210(
            __pred,
            __invoke___identity_ref::<*const TypeCanonicalizer_CanonicalType>(*__proj1, __first1),
            __invoke___identity_ref::<*const TypeCanonicalizer_CanonicalType>(*__proj2, __first2),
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
            *__invoke___identity_ref::<*const ValueType>(__proj1, __first1),
            *__invoke___identity_ref::<*const ValueType>(__proj2, __first2),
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
    mut __first1: __map_const_iterator<__tree_const_iterator_fb22>,
    __last1: __map_const_iterator<__tree_const_iterator_fb22>,
    mut __first2: __map_const_iterator<__tree_const_iterator_fb22>,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while __Cr_op_ne_T_T_02a41::<
        *mut Node,
        ZoneCompactSet<MapRef>,
        __Cr___tree_node_c55ed<__value_type_Node_ptr_ZoneCompactSet_MapRef, pair_Node_ptr_ZoneCompactSet_MapRef>,
    >(__first1, __last1)
    {
        if !__invoke___equal_to_ref_35e4(
            __pred,
            *__invoke___identity_ref::<*const pair_Node_ptr_ZoneCompactSet_MapRef>(
                __proj1,
                __map_const_iterator::<__tree_const_iterator_fb22>::__Cr_op_deref_const_ff0ab(&raw const __first1),
            ),
            *__invoke___identity_ref::<*const pair_Node_ptr_ZoneCompactSet_MapRef>(
                __proj2,
                __map_const_iterator::<__tree_const_iterator_fb22>::__Cr_op_deref_const_ff0ab(&raw const __first2),
            ),
        ) {
            return false;
        }
        __map_const_iterator::<__tree_const_iterator_fb22>::op_inc(&raw mut __first1);
        __map_const_iterator::<__tree_const_iterator_fb22>::op_inc(&raw mut __first2);
    }
    true
}

#[inline]
pub unsafe fn __equal_iter_impl_8548(
    mut __first1: __map_const_iterator<__tree_const_iterator_5906>,
    __last1: __map_const_iterator<__tree_const_iterator_5906>,
    mut __first2: __map_const_iterator<__tree_const_iterator_5906>,
    __pred: *mut __equal_to,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    while __Cr_op_ne_T_T_02a41::<*mut Node, LoadElimination_FieldInfo, __tree_node_f711>(__first1, __last1) {
        if !__invoke___equal_to_ref_5510(
            *__pred,
            __invoke___identity_ref::<*const pair<*mut Node, LoadElimination_FieldInfo>>(
                *__proj1,
                __map_const_iterator::<__tree_const_iterator_5906>::__Cr_op_deref_const_ff0ab(&raw const __first1),
            ),
            __invoke___identity_ref::<*const pair<*mut Node, LoadElimination_FieldInfo>>(
                *__proj2,
                __map_const_iterator::<__tree_const_iterator_5906>::__Cr_op_deref_const_ff0ab(&raw const __first2),
            ),
        ) {
            return false;
        }
        __map_const_iterator::<__tree_const_iterator_5906>::op_inc(&raw mut __first1);
        __map_const_iterator::<__tree_const_iterator_5906>::op_inc(&raw mut __first2);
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
            *__invoke___identity_ref::<*mut MachineType>(__proj1, __first1),
            *__invoke___identity_ref::<*mut MachineType>(__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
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
        __Cr___unwrap_iter_T_62_5a597::<*const ValueType>(__first1),
        __Cr___unwrap_iter_T_62_5a597::<*const ValueType>(__last1),
        __Cr___unwrap_iter_T_62_5a597::<*const ValueType>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_4e3c(
    __first1: __map_const_iterator<__tree_const_iterator_fb22>,
    __last1: __map_const_iterator<__tree_const_iterator_fb22>,
    __first2: __map_const_iterator<__tree_const_iterator_fb22>,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_df97(
        __Cr___unwrap_iter_T_62_4b333::<__map_const_iterator<__tree_const_iterator_fb22>>(__first1),
        __Cr___unwrap_iter_T_62_4b333::<__map_const_iterator<__tree_const_iterator_fb22>>(__last1),
        __Cr___unwrap_iter_T_62_4b333::<__map_const_iterator<__tree_const_iterator_fb22>>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_9d09(
    __first1: __map_const_iterator<__tree_const_iterator_5906>,
    __last1: __map_const_iterator<__tree_const_iterator_5906>,
    __first2: __map_const_iterator<__tree_const_iterator_5906>,
    mut __pred: __equal_to,
) -> bool {
    let mut proj = rt::room!(__identity);
    __equal_iter_impl_8548(
        __Cr___unwrap_iter_T_62_4b333::<__map_const_iterator<__tree_const_iterator_5906>>(__first1),
        __Cr___unwrap_iter_T_62_4b333::<__map_const_iterator<__tree_const_iterator_5906>>(__last1),
        __Cr___unwrap_iter_T_62_4b333::<__map_const_iterator<__tree_const_iterator_5906>>(__first2),
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn equal_a542(
    __first1: __wrap_iter<*const i8>,
    __last1: __wrap_iter<*const i8>,
    __first2: *const u8,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_const_i8_ptr_8161(
        __Cr___unwrap_iter_T_62_94129::<*const i8>(__first1),
        __Cr___unwrap_iter_T_62_94129::<*const i8>(__last1),
        __Cr___unwrap_iter_T_62_5a597::<*const u8>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_679d(
    __first1: __wrap_iter<*const basic_string<i8>>,
    __last1: __wrap_iter<*const basic_string<i8>>,
    __first2: __wrap_iter<*const basic_string<i8>>,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_const_string_ptr_15a4(
        __Cr___unwrap_iter_T_62_94129::<*const basic_string<i8>>(__first1),
        __Cr___unwrap_iter_T_62_94129::<*const basic_string<i8>>(__last1),
        __Cr___unwrap_iter_T_62_94129::<*const basic_string<i8>>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_0f67(
    __first1: __wrap_iter<*const u8>,
    __last1: __wrap_iter<*const u8>,
    __first2: __wrap_iter<*const i8>,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl_const_u8_ptr_6d4d(
        __Cr___unwrap_iter_T_62_94129::<*const u8>(__first1),
        __Cr___unwrap_iter_T_62_94129::<*const u8>(__last1),
        __Cr___unwrap_iter_T_62_94129::<*const i8>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_abf0(__first1: *const ValueType, __last1: *const ValueType, __first2: *const ValueType) -> bool {
    equal_c4cd(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_89ea(
    __first1: __map_const_iterator<__tree_const_iterator_fb22>,
    __last1: __map_const_iterator<__tree_const_iterator_fb22>,
    __first2: __map_const_iterator<__tree_const_iterator_fb22>,
) -> bool {
    equal_4e3c(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_647f(
    __first1: __map_const_iterator<__tree_const_iterator_5906>,
    __last1: __map_const_iterator<__tree_const_iterator_5906>,
    __first2: __map_const_iterator<__tree_const_iterator_5906>,
) -> bool {
    equal_9d09(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_0429(
    __first1: __wrap_iter<*const i8>,
    __last1: __wrap_iter<*const i8>,
    __first2: *const u8,
) -> bool {
    equal_a542(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_df28(
    __first1: __wrap_iter<*const basic_string<i8>>,
    __last1: __wrap_iter<*const basic_string<i8>>,
    __first2: __wrap_iter<*const basic_string<i8>>,
) -> bool {
    equal_679d(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn equal_ec43(
    __first1: __wrap_iter<*const u8>,
    __last1: __wrap_iter<*const u8>,
    __first2: __wrap_iter<*const i8>,
) -> bool {
    equal_0f67(__first1, __last1, __first2, rt::zeroed!(__equal_to))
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
    __comp: *mut __bind_front_t<*const TypeCanonicalizer_CanonicalEquality>,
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
    __comp: *mut __bind_front_t<*const TypeCanonicalizer_CanonicalEquality>,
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
pub unsafe fn equal_const_i32_ptr_7767(
    __first1: *const i32,
    __last1: *const i32,
    __first2: __wrap_iter<*const i32>,
    __last2: __wrap_iter<*const i32>,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != __Cr_op_sub_T_T_218_d2053::<i32>(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __Cr___equal_impl_T_T_T_T___equal_to_ref___identity_ref___identit_4bc0f::<i32>(
        __Cr___unwrap_iter_T_62_5a597::<*const i32>(__first1),
        __Cr___unwrap_iter_T_62_5a597::<*const i32>(__last1),
        __Cr___unwrap_iter_T_62_94129::<*const i32>(__first2),
        __Cr___unwrap_iter_T_62_94129::<*const i32>(__last2),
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
        __Cr___unwrap_iter_T_62_5a597::<*const OpIndex>(__first1),
        __Cr___unwrap_iter_T_62_5a597::<*const OpIndex>(__last1),
        __Cr___unwrap_iter_T_62_5a597::<*const OpIndex>(__first2),
        __Cr___unwrap_iter_T_62_5a597::<*const OpIndex>(__last2),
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
    mut __pred: __bind_front_t<*const TypeCanonicalizer_CanonicalEquality>,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let mut proj = rt::room!(__identity);
    __equal_impl_1_5d2b(
        __Cr___unwrap_iter_T_62_5a597::<*const CanonicalValueType>(__first1),
        __Cr___unwrap_iter_T_62_5a597::<*const CanonicalValueType>(__last1),
        __Cr___unwrap_iter_T_62_5a597::<*const CanonicalValueType>(__first2),
        __Cr___unwrap_iter_T_62_5a597::<*const CanonicalValueType>(__last2),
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
    mut __pred: __bind_front_t<*const TypeCanonicalizer_CanonicalEquality>,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let mut proj = rt::room!(__identity);
    __equal_impl_1_1a0a(
        __Cr___unwrap_iter_T_62_5a597::<*const TypeCanonicalizer_CanonicalType>(__first1),
        __Cr___unwrap_iter_T_62_5a597::<*const TypeCanonicalizer_CanonicalType>(__last1),
        __Cr___unwrap_iter_T_62_5a597::<*const TypeCanonicalizer_CanonicalType>(__first2),
        __Cr___unwrap_iter_T_62_5a597::<*const TypeCanonicalizer_CanonicalType>(__last2),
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
        __Cr___unwrap_iter_T_62_5a597::<*const ValueType>(__first1),
        __Cr___unwrap_iter_T_62_5a597::<*const ValueType>(__last1),
        __Cr___unwrap_iter_T_62_5a597::<*const ValueType>(__first2),
        __Cr___unwrap_iter_T_62_5a597::<*const ValueType>(__last2),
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
        __Cr___unwrap_iter_T_62_5a597::<*mut MachineType>(__first1),
        __Cr___unwrap_iter_T_62_5a597::<*mut MachineType>(__last1),
        __Cr___unwrap_iter_T_62_5a597::<*mut MachineType>(__first2),
        __Cr___unwrap_iter_T_62_5a597::<*mut MachineType>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_const_i32_ptr_84e4(
    __first1: *const i32,
    __last1: *const i32,
    __first2: __wrap_iter<*const i32>,
    __last2: __wrap_iter<*const i32>,
) -> bool {
    equal_const_i32_ptr_7767(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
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
pub unsafe fn equal_MachineType_ptr_MachineType_ptr(
    __first1: *mut MachineType,
    __last1: *mut MachineType,
    __first2: *mut MachineType,
    __last2: *mut MachineType,
) -> bool {
    equal_MachineType_ptr_d40b(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}
