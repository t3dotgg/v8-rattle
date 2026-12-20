//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/sort.h

use crate::imports::{__Cr___sort___less_i8_ref_i8_ptr_i8_ptr_i8_ptr___less_i8_ref_833_5ff87, __libcpp_verbose_abort_87ddb};
use crate::lib::__algorithm::comp::{__Cr___less_9257e, __Cr___less_a4035};
use crate::lib::__algorithm::iterator_operations::_IterOps__ClassicAlgPolicy;
use crate::lib::__algorithm::sort::__Cr___sort_dispatch_T_T_fn_ref_864_8afd7;
use crate::lib::__algorithm::unwrap_iter::{__Cr___unwrap_iter_T_62_5a597, __Cr___unwrap_iter_T_62_94129};
use crate::lib::__bit::bit_log2::__bit_log2;
use crate::lib::__iterator::wrap_iter::{
    __Cr_op_eq_T_T_bc68b, __wrap_iter, __wrap_iter_pair_string_Regexp_ptr_ptr, __wrap_iter_pair_usize_i32_ptr,
};
use crate::lib::__type_traits::make_unsigned::__to_unsigned_like_isize;
use crate::lib::__utility::pair::{__Cr_make_pair_T_T_525_9be21, pair, pair_pair_string_Regexp_ptr_ptr_bool};
use crate::lib::string::string;
use crate::src::objects::tagged::Tagged_Object;
use crate::test_::unittests::copies::lib::__algorithm::partial_sort::{
    __partial_sort_5b0d, __partial_sort_aa33, __partial_sort_b7c6, __partial_sort_da3d,
};
use crate::test_::unittests::profiler::heap_snapshot_scopes_unittest::SnapshotScopeId;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::{
    RegexpDFA_BuildEntireDFA_Lambda_322, RegexpDFA_State_StateTransition,
};
use crate::third_party::re2::src::re2::regexp::Regexp;
use crate::third_party::re2::src::re2::set::RE2_Set_Compile_Lambda;
use crate::third_party::re2::src::re2::sparse_array::SparseArray_IndexValue;

/// x <= y && y <= z
#[inline]
pub unsafe fn __sort3_bd2f(
    __x: *mut RegexpDFA_State_StateTransition,
    __y: *mut RegexpDFA_State_StateTransition,
    __z: *mut RegexpDFA_State_StateTransition,
    __c: *mut RegexpDFA_BuildEntireDFA_Lambda_322,
) -> bool {
    // if x <= y
    if !RegexpDFA_BuildEntireDFA_Lambda_322::call(__c, __y, __x) {
        // if y <= z
        if !RegexpDFA_BuildEntireDFA_Lambda_322::call(__c, __z, __y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        _IterOps__ClassicAlgPolicy::iter_swap_StateTransition_ptr_ref(__y, __z); // x <= z && y < z
        // if x > y
        if RegexpDFA_BuildEntireDFA_Lambda_322::call(__c, __y, __x) {
            _IterOps__ClassicAlgPolicy::iter_swap_StateTransition_ptr_ref(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if RegexpDFA_BuildEntireDFA_Lambda_322::call(__c, __z, __y) {
        _IterOps__ClassicAlgPolicy::iter_swap_StateTransition_ptr_ref(__x, __z); // x < y && y < z
        return true;
    }
    _IterOps__ClassicAlgPolicy::iter_swap_StateTransition_ptr_ref(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if RegexpDFA_BuildEntireDFA_Lambda_322::call(__c, __z, __y) {
        _IterOps__ClassicAlgPolicy::iter_swap_StateTransition_ptr_ref(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_702c(
    __x: *mut pair<string, *mut Regexp>,
    __y: *mut pair<string, *mut Regexp>,
    __z: *mut pair<string, *mut Regexp>,
    __c: *mut RE2_Set_Compile_Lambda,
) -> bool {
    // if x <= y
    if !RE2_Set_Compile_Lambda::call(__c, __y, __x) {
        // if y <= z
        if !RE2_Set_Compile_Lambda::call(__c, __z, __y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_b9b1d::<Regexp>(__y, __z); // x <= z && y < z
        // if x > y
        if RE2_Set_Compile_Lambda::call(__c, __y, __x) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_b9b1d::<Regexp>(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if RE2_Set_Compile_Lambda::call(__c, __z, __y) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_b9b1d::<Regexp>(__x, __z); // x < y && y < z
        return true;
    }
    _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_b9b1d::<Regexp>(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if RE2_Set_Compile_Lambda::call(__c, __z, __y) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_b9b1d::<Regexp>(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_0c06(
    __x: *mut SnapshotScopeId,
    __y: *mut SnapshotScopeId,
    __z: *mut SnapshotScopeId,
    __c: *mut __Cr___less_9257e,
) -> bool {
    // if x <= y
    if !(*__c).call_SnapshotScopeId_SnapshotScopeId(*__y, *__x) {
        // if y <= z
        if !(*__c).call_SnapshotScopeId_SnapshotScopeId(*__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<SnapshotScopeId>(__y, __z); // x <= z && y < z
        // if x > y
        if (*__c).call_SnapshotScopeId_SnapshotScopeId(*__y, *__x) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<SnapshotScopeId>(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if (*__c).call_SnapshotScopeId_SnapshotScopeId(*__z, *__y) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<SnapshotScopeId>(__x, __z); // x < y && y < z
        return true;
    }
    _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<SnapshotScopeId>(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if (*__c).call_SnapshotScopeId_SnapshotScopeId(*__z, *__y) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<SnapshotScopeId>(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort3_d34c(
    __x: *mut Tagged_Object,
    __y: *mut Tagged_Object,
    __z: *mut Tagged_Object,
    __c: *mut __Cr___less_9257e,
) -> bool {
    // if x <= y
    if !(*__c).call_Tagged_Object_Tagged_Object(*__y, *__x) {
        // if y <= z
        if !(*__c).call_Tagged_Object_Tagged_Object(*__z, *__y) {
            // x <= y && y <= z
            // x <= y && y > z
            return false;
        }
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<Tagged_Object>(__y, __z); // x <= z && y < z
        // if x > y
        if (*__c).call_Tagged_Object_Tagged_Object(*__y, *__x) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<Tagged_Object>(__x, __y); // x < y && y <= z
        }
        // x <= y && y < z
        return true;
    }
    // x > y, if y > z
    if (*__c).call_Tagged_Object_Tagged_Object(*__z, *__y) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<Tagged_Object>(__x, __z); // x < y && y < z
        return true;
    }
    _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<Tagged_Object>(__x, __y); // x > y && y <= z
    // x < y && x <= z
    // if y > z
    if (*__c).call_Tagged_Object_Tagged_Object(*__z, *__y) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<Tagged_Object>(__y, __z); // x <= y && y < z
    }
    true
}

#[inline]
pub unsafe fn __sort4_1ee5(
    __x1: *mut RegexpDFA_State_StateTransition,
    __x2: *mut RegexpDFA_State_StateTransition,
    __x3: *mut RegexpDFA_State_StateTransition,
    __x4: *mut RegexpDFA_State_StateTransition,
    __c: *mut RegexpDFA_BuildEntireDFA_Lambda_322,
) {
    __sort3_bd2f(__x1, __x2, __x3, __c);
    if RegexpDFA_BuildEntireDFA_Lambda_322::call(__c, __x4, __x3) {
        _IterOps__ClassicAlgPolicy::iter_swap_StateTransition_ptr_ref(__x3, __x4);
        if RegexpDFA_BuildEntireDFA_Lambda_322::call(__c, __x3, __x2) {
            _IterOps__ClassicAlgPolicy::iter_swap_StateTransition_ptr_ref(__x2, __x3);
            if RegexpDFA_BuildEntireDFA_Lambda_322::call(__c, __x2, __x1) {
                _IterOps__ClassicAlgPolicy::iter_swap_StateTransition_ptr_ref(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_ec9d(
    __x1: *mut pair<string, *mut Regexp>,
    __x2: *mut pair<string, *mut Regexp>,
    __x3: *mut pair<string, *mut Regexp>,
    __x4: *mut pair<string, *mut Regexp>,
    __c: *mut RE2_Set_Compile_Lambda,
) {
    __sort3_702c(__x1, __x2, __x3, __c);
    if RE2_Set_Compile_Lambda::call(__c, __x4, __x3) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_b9b1d::<Regexp>(__x3, __x4);
        if RE2_Set_Compile_Lambda::call(__c, __x3, __x2) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_b9b1d::<Regexp>(__x2, __x3);
            if RE2_Set_Compile_Lambda::call(__c, __x2, __x1) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_b9b1d::<Regexp>(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_0cd7(
    __x1: *mut SnapshotScopeId,
    __x2: *mut SnapshotScopeId,
    __x3: *mut SnapshotScopeId,
    __x4: *mut SnapshotScopeId,
    __c: *mut __Cr___less_9257e,
) {
    __sort3_0c06(__x1, __x2, __x3, __c);
    if (*__c).call_SnapshotScopeId_SnapshotScopeId(*__x4, *__x3) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<SnapshotScopeId>(__x3, __x4);
        if (*__c).call_SnapshotScopeId_SnapshotScopeId(*__x3, *__x2) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<SnapshotScopeId>(__x2, __x3);
            if (*__c).call_SnapshotScopeId_SnapshotScopeId(*__x2, *__x1) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<SnapshotScopeId>(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort4_c22a(
    __x1: *mut Tagged_Object,
    __x2: *mut Tagged_Object,
    __x3: *mut Tagged_Object,
    __x4: *mut Tagged_Object,
    __c: *mut __Cr___less_9257e,
) {
    __sort3_d34c(__x1, __x2, __x3, __c);
    if (*__c).call_Tagged_Object_Tagged_Object(*__x4, *__x3) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<Tagged_Object>(__x3, __x4);
        if (*__c).call_Tagged_Object_Tagged_Object(*__x3, *__x2) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<Tagged_Object>(__x2, __x3);
            if (*__c).call_Tagged_Object_Tagged_Object(*__x2, *__x1) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<Tagged_Object>(__x1, __x2);
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_456d(
    __x1: *mut RegexpDFA_State_StateTransition,
    __x2: *mut RegexpDFA_State_StateTransition,
    __x3: *mut RegexpDFA_State_StateTransition,
    __x4: *mut RegexpDFA_State_StateTransition,
    __x5: *mut RegexpDFA_State_StateTransition,
    __comp: *mut RegexpDFA_BuildEntireDFA_Lambda_322,
) {
    __sort4_1ee5(__x1, __x2, __x3, __x4, __comp);
    if RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, __x5, __x4) {
        _IterOps__ClassicAlgPolicy::iter_swap_StateTransition_ptr_ref(__x4, __x5);
        if RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, __x4, __x3) {
            _IterOps__ClassicAlgPolicy::iter_swap_StateTransition_ptr_ref(__x3, __x4);
            if RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, __x3, __x2) {
                _IterOps__ClassicAlgPolicy::iter_swap_StateTransition_ptr_ref(__x2, __x3);
                if RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, __x2, __x1) {
                    _IterOps__ClassicAlgPolicy::iter_swap_StateTransition_ptr_ref(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_ecf6(
    __x1: *mut pair<string, *mut Regexp>,
    __x2: *mut pair<string, *mut Regexp>,
    __x3: *mut pair<string, *mut Regexp>,
    __x4: *mut pair<string, *mut Regexp>,
    __x5: *mut pair<string, *mut Regexp>,
    __comp: *mut RE2_Set_Compile_Lambda,
) {
    __sort4_ec9d(__x1, __x2, __x3, __x4, __comp);
    if RE2_Set_Compile_Lambda::call(__comp, __x5, __x4) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_b9b1d::<Regexp>(__x4, __x5);
        if RE2_Set_Compile_Lambda::call(__comp, __x4, __x3) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_b9b1d::<Regexp>(__x3, __x4);
            if RE2_Set_Compile_Lambda::call(__comp, __x3, __x2) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_b9b1d::<Regexp>(__x2, __x3);
                if RE2_Set_Compile_Lambda::call(__comp, __x2, __x1) {
                    _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_b9b1d::<Regexp>(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_7a50(
    __x1: *mut SnapshotScopeId,
    __x2: *mut SnapshotScopeId,
    __x3: *mut SnapshotScopeId,
    __x4: *mut SnapshotScopeId,
    __x5: *mut SnapshotScopeId,
    __comp: *mut __Cr___less_9257e,
) {
    __sort4_0cd7(__x1, __x2, __x3, __x4, __comp);
    if (*__comp).call_SnapshotScopeId_SnapshotScopeId(*__x5, *__x4) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<SnapshotScopeId>(__x4, __x5);
        if (*__comp).call_SnapshotScopeId_SnapshotScopeId(*__x4, *__x3) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<SnapshotScopeId>(__x3, __x4);
            if (*__comp).call_SnapshotScopeId_SnapshotScopeId(*__x3, *__x2) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<SnapshotScopeId>(__x2, __x3);
                if (*__comp).call_SnapshotScopeId_SnapshotScopeId(*__x2, *__x1) {
                    _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<SnapshotScopeId>(__x1, __x2);
                }
            }
        }
    }
}

#[inline]
pub unsafe fn __sort5_be59(
    __x1: *mut Tagged_Object,
    __x2: *mut Tagged_Object,
    __x3: *mut Tagged_Object,
    __x4: *mut Tagged_Object,
    __x5: *mut Tagged_Object,
    __comp: *mut __Cr___less_9257e,
) {
    __sort4_c22a(__x1, __x2, __x3, __x4, __comp);
    if (*__comp).call_Tagged_Object_Tagged_Object(*__x5, *__x4) {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<Tagged_Object>(__x4, __x5);
        if (*__comp).call_Tagged_Object_Tagged_Object(*__x4, *__x3) {
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<Tagged_Object>(__x3, __x4);
            if (*__comp).call_Tagged_Object_Tagged_Object(*__x3, *__x2) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<Tagged_Object>(__x2, __x3);
                if (*__comp).call_Tagged_Object_Tagged_Object(*__x2, *__x1) {
                    _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<Tagged_Object>(__x1, __x2);
                }
            }
        }
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.
pub unsafe fn __insertion_sort_0ad5(
    __first: *mut RegexpDFA_State_StateTransition,
    __last: *mut RegexpDFA_State_StateTransition,
    __comp: *mut RegexpDFA_BuildEntireDFA_Lambda_322,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, i, j) {
            let mut t =
                RegexpDFA_State_StateTransition::new(_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
                    RegexpDFA_State_StateTransition,
                >(i));
            let _t = rt::guard(&raw mut t);
            let mut k = j;
            j = i;
            loop {
                RegexpDFA_State_StateTransition::op_assign(
                    j,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<RegexpDFA_State_StateTransition>(k),
                );
                j = k;
                if !(j != __first
                    && RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, &raw const t, {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            RegexpDFA_State_StateTransition::op_assign(j, &raw mut t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_11fb(
    __first: *mut pair<string, *mut Regexp>,
    __last: *mut pair<string, *mut Regexp>,
    __comp: *mut RE2_Set_Compile_Lambda,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if RE2_Set_Compile_Lambda::call(__comp, i, j) {
            rt::local!(t, pair<string, *mut Regexp>);
            pair::<string, *mut Regexp>::__Cr_ctor_T_4273f(
                t,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<string, *mut Regexp>>(i),
            );
            let _t = rt::guard(t);
            let mut k = j;
            j = i;
            loop {
                pair::<string, *mut Regexp>::__Cr_op_assign_T_c1b97(
                    j,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<string, *mut Regexp>>(k),
                );
                j = k;
                if !(j != __first
                    && RE2_Set_Compile_Lambda::call(__comp, t, {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            pair::<string, *mut Regexp>::__Cr_op_assign_T_c1b97(j, t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_5d14(
    __first: __wrap_iter_pair_usize_i32_ptr,
    __last: __wrap_iter_pair_usize_i32_ptr,
    __comp: *mut __Cr___less_9257e,
) {
    if __Cr_op_eq_T_T_bc68b::<pair<usize, i32>>(__first, __last) {
        return;
    }
    let mut i = __first;
    __wrap_iter_pair_usize_i32_ptr::__Cr_op_inc_0be8d(&raw mut i);
    while !__Cr_op_eq_T_T_bc68b::<pair<usize, i32>>(i, __last) {
        let mut j = i;
        __wrap_iter_pair_usize_i32_ptr::__Cr_op_dec_62b7f(&raw mut j);
        if (*__comp).call_pair_usize_i32_pair_usize_i32(*i.op_deref(), *j.op_deref()) {
            let mut t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<usize, i32>>(i);
            let mut k = j;
            j = i;
            loop {
                pair::<usize, i32>::__Cr_op_assign_T_a1b69(
                    j.op_deref(),
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_d367d::<pair<usize, i32>>(k),
                );
                j = k;
                if !(!__Cr_op_eq_T_T_bc68b::<pair<usize, i32>>(j, __first) && {
                    let p_2 = (*__wrap_iter_pair_usize_i32_ptr::__Cr_op_dec_62b7f(&raw mut k)).op_deref()
                        as *const pair<usize, i32>;
                    (*__comp).call_pair_usize_i32_pair_usize_i32(t, *p_2)
                }) {
                    break;
                }
            }
            pair::<usize, i32>::__Cr_op_assign_T_a1b69(j.op_deref(), &raw mut t);
        }
        __wrap_iter_pair_usize_i32_ptr::__Cr_op_inc_0be8d(&raw mut i);
    }
}

pub unsafe fn __insertion_sort_436a(
    __first: *mut SnapshotScopeId,
    __last: *mut SnapshotScopeId,
    __comp: *mut __Cr___less_9257e,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if (*__comp).call_SnapshotScopeId_SnapshotScopeId(*i, *j) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SnapshotScopeId>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SnapshotScopeId>(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p_2 = k as *const SnapshotScopeId;
                    (*__comp).call_SnapshotScopeId_SnapshotScopeId(t, *p_2)
                }) {
                    break;
                }
            }
            *j = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_38e7(
    __first: *mut Tagged_Object,
    __last: *mut Tagged_Object,
    __comp: *mut __Cr___less_9257e,
) {
    if __first == __last {
        return;
    }
    let mut i = __first;
    i = i.add(1);
    while i != __last {
        let mut j = i;
        j = j.sub(1);
        if (*__comp).call_Tagged_Object_Tagged_Object(*i, *j) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Tagged_Object>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Tagged_Object>(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p_2 = k as *const Tagged_Object;
                    (*__comp).call_Tagged_Object_Tagged_Object(t, *p_2)
                }) {
                    break;
                }
            }
            *j = t;
        }
        i = i.add(1);
    }
}

/// Sort the iterator range [__first, __last) using the comparator __comp using
/// the insertion sort algorithm.  Insertion sort has two loops, outer and inner.
/// The implementation below has no bounds check (unguarded) for the inner loop.
/// Assumes that there is an element in the position (__first - 1) and that each
/// element in the input range is greater or equal to the element at __first - 1.
pub unsafe fn __insertion_sort_unguarded_20dd(
    __first: *mut RegexpDFA_State_StateTransition,
    __last: *mut RegexpDFA_State_StateTransition,
    __comp: *mut RegexpDFA_BuildEntireDFA_Lambda_322,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, i, j) {
            let mut t =
                RegexpDFA_State_StateTransition::new(_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
                    RegexpDFA_State_StateTransition,
                >(i));
            let _t = rt::guard(&raw mut t);
            let mut k = j;
            j = i;
            loop {
                RegexpDFA_State_StateTransition::op_assign(
                    j,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<RegexpDFA_State_StateTransition>(k),
                );
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                k = k.sub(1);
                if !RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, &raw const t, k) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            RegexpDFA_State_StateTransition::op_assign(j, &raw mut t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_a423(
    __first: *mut pair<string, *mut Regexp>,
    __last: *mut pair<string, *mut Regexp>,
    __comp: *mut RE2_Set_Compile_Lambda,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if RE2_Set_Compile_Lambda::call(__comp, i, j) {
            rt::local!(t, pair<string, *mut Regexp>);
            pair::<string, *mut Regexp>::__Cr_ctor_T_4273f(
                t,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<string, *mut Regexp>>(i),
            );
            let _t = rt::guard(t);
            let mut k = j;
            j = i;
            loop {
                pair::<string, *mut Regexp>::__Cr_op_assign_T_c1b97(
                    j,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<string, *mut Regexp>>(k),
                );
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                k = k.sub(1);
                if !RE2_Set_Compile_Lambda::call(__comp, t, k) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            pair::<string, *mut Regexp>::__Cr_op_assign_T_c1b97(j, t);
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_e24c(
    __first: *mut SnapshotScopeId,
    __last: *mut SnapshotScopeId,
    __comp: *mut __Cr___less_9257e,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if (*__comp).call_SnapshotScopeId_SnapshotScopeId(*i, *j) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SnapshotScopeId>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SnapshotScopeId>(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                k = k.sub(1);
                let p_2 = k as *const SnapshotScopeId;
                if !(*__comp).call_SnapshotScopeId_SnapshotScopeId(t, *p_2) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_unguarded_910f(
    __first: *mut Tagged_Object,
    __last: *mut Tagged_Object,
    __comp: *mut __Cr___less_9257e,
) {
    if __first == __last {
        return;
    }
    let leftmost = __first.sub(1);
    let mut i = __first.add(1);
    while i != __last {
        let mut j = i.sub(1);
        if (*__comp).call_Tagged_Object_Tagged_Object(*i, *j) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Tagged_Object>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Tagged_Object>(k);
                j = k;
                rt::check!(k != leftmost, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:293: libc++ Hardening assertion __k != __leftmost failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
                k = k.sub(1);
                let p_2 = k as *const Tagged_Object;
                if !(*__comp).call_Tagged_Object_Tagged_Object(t, *p_2) {
                    break;
                }
            } // No need for bounds check due to the assumption stated above.
            *j = t;
        }
        i = i.add(1);
    }
}

pub unsafe fn __insertion_sort_incomplete_63a3(
    __first: *mut RegexpDFA_State_StateTransition,
    mut __last: *mut RegexpDFA_State_StateTransition,
    __comp: *mut RegexpDFA_BuildEntireDFA_Lambda_322,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            if RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, __last, __first) {
                _IterOps__ClassicAlgPolicy::iter_swap_StateTransition_ptr_ref(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_bd2f(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_1ee5(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_456d(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_bd2f(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, i, j) {
            let mut t =
                RegexpDFA_State_StateTransition::new(_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
                    RegexpDFA_State_StateTransition,
                >(i));
            let _t = rt::guard(&raw mut t);
            let mut k = j;
            j = i;
            loop {
                RegexpDFA_State_StateTransition::op_assign(
                    j,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<RegexpDFA_State_StateTransition>(k),
                );
                j = k;
                if !(j != __first
                    && RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, &raw const t, {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            RegexpDFA_State_StateTransition::op_assign(j, &raw mut t);
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_ae6f(
    __first: *mut pair<string, *mut Regexp>,
    mut __last: *mut pair<string, *mut Regexp>,
    __comp: *mut RE2_Set_Compile_Lambda,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            if RE2_Set_Compile_Lambda::call(__comp, __last, __first) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_b9b1d::<Regexp>(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_702c(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_ec9d(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_ecf6(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_702c(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if RE2_Set_Compile_Lambda::call(__comp, i, j) {
            rt::local!(t, pair<string, *mut Regexp>);
            pair::<string, *mut Regexp>::__Cr_ctor_T_4273f(
                t,
                _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<string, *mut Regexp>>(i),
            );
            let _t = rt::guard(t);
            let mut k = j;
            j = i;
            loop {
                pair::<string, *mut Regexp>::__Cr_op_assign_T_c1b97(
                    j,
                    _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<string, *mut Regexp>>(k),
                );
                j = k;
                if !(j != __first
                    && RE2_Set_Compile_Lambda::call(__comp, t, {
                        k = k.sub(1);
                        k
                    }))
                {
                    break;
                }
            }
            pair::<string, *mut Regexp>::__Cr_op_assign_T_c1b97(j, t);
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_59a6(
    __first: *mut SnapshotScopeId,
    mut __last: *mut SnapshotScopeId,
    __comp: *mut __Cr___less_9257e,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let p_1 = __last as *const SnapshotScopeId;
            let p_2 = __first as *const SnapshotScopeId;
            if (*__comp).call_SnapshotScopeId_SnapshotScopeId(*p_1, *p_2) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<SnapshotScopeId>(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_0c06(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_0cd7(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_7a50(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_0c06(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if (*__comp).call_SnapshotScopeId_SnapshotScopeId(*i, *j) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SnapshotScopeId>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SnapshotScopeId>(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p_4 = k as *const SnapshotScopeId;
                    (*__comp).call_SnapshotScopeId_SnapshotScopeId(t, *p_4)
                }) {
                    break;
                }
            }
            *j = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

pub unsafe fn __insertion_sort_incomplete_a8d4(
    __first: *mut Tagged_Object,
    mut __last: *mut Tagged_Object,
    __comp: *mut __Cr___less_9257e,
) -> bool {
    match rt::ptr_diff(__last, __first) {
        0 | 1 => return true,
        2 => {
            __last = __last.sub(1);
            let p_1 = __last as *const Tagged_Object;
            let p_2 = __first as *const Tagged_Object;
            if (*__comp).call_Tagged_Object_Tagged_Object(*p_1, *p_2) {
                _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<Tagged_Object>(__first, __last);
            }
            return true;
        }
        3 => {
            __sort3_d34c(
                __first,
                __first.add(1),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        4 => {
            __sort4_c22a(
                __first,
                __first.add(1),
                __first.add(2),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        5 => {
            __sort5_be59(
                __first,
                __first.add(1),
                __first.add(2),
                __first.add(3),
                {
                    __last = __last.sub(1);
                    __last
                },
                __comp,
            );
            return true;
        }
        _ => {}
    }
    let mut j = __first.add(2);
    __sort3_d34c(__first, __first.add(1), j, __comp);
    let limit: u32 = 8;
    let mut count: u32 = 0;
    let mut i = j.add(1);
    while i != __last {
        if (*__comp).call_Tagged_Object_Tagged_Object(*i, *j) {
            let t = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Tagged_Object>(i);
            let mut k = j;
            j = i;
            loop {
                *j = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Tagged_Object>(k);
                j = k;
                if !(j != __first && {
                    k = k.sub(1);
                    let p_4 = k as *const Tagged_Object;
                    (*__comp).call_Tagged_Object_Tagged_Object(t, *p_4)
                }) {
                    break;
                }
            }
            *j = t;
            count = count.wrapping_add(1);
            if count == limit {
                i = i.add(1);
                return i == __last;
            }
        }
        j = i;
        i = i.add(1);
    }
    true
}

/// Partition [__first, __last) using the comparator __comp.  *__first has the
/// chosen pivot.  Elements that are equivalent are kept to the right of the
/// pivot.  Returns the iterator for the pivot and a bool value which is true if
/// the provided range is already sorted, false otherwise.  We assume that the
/// length of the range is at least three elements.
pub unsafe fn __partition_with_equals_on_right_33e8(
    mut __first: *mut RegexpDFA_State_StateTransition,
    mut __last: *mut RegexpDFA_State_StateTransition,
    __comp: *mut RegexpDFA_BuildEntireDFA_Lambda_322,
) -> pair<*mut RegexpDFA_State_StateTransition, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot = RegexpDFA_State_StateTransition::new(_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
        RegexpDFA_State_StateTransition,
    >(__first));
    let _pivot = rt::guard(&raw mut pivot);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, __first, &raw const pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !RegexpDFA_BuildEntireDFA_Lambda_322::call(
                __comp,
                {
                    __last = __last.sub(1);
                    __last
                },
                &raw const pivot,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, __last, &raw const pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        _IterOps__ClassicAlgPolicy::iter_swap_StateTransition_ptr_ref(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, __first, &raw const pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, __last, &raw const pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        RegexpDFA_State_StateTransition::op_assign(
            begin,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<RegexpDFA_State_StateTransition>(pivot_pos),
        );
    }
    RegexpDFA_State_StateTransition::op_assign(pivot_pos, &raw mut pivot);
    __Cr_make_pair_T_T_525_9be21::<*mut RegexpDFA_State_StateTransition, bool>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_088e(
    mut __first: *mut pair<string, *mut Regexp>,
    mut __last: *mut pair<string, *mut Regexp>,
    __comp: *mut RE2_Set_Compile_Lambda,
) -> pair_pair_string_Regexp_ptr_ptr_bool {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::local!(pivot, pair<string, *mut Regexp>);
    pair::<string, *mut Regexp>::__Cr_ctor_T_4273f(
        pivot,
        _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<string, *mut Regexp>>(__first),
    );
    let _pivot = rt::guard(pivot);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !RE2_Set_Compile_Lambda::call(__comp, __first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !RE2_Set_Compile_Lambda::call(
                __comp,
                {
                    __last = __last.sub(1);
                    __last
                },
                pivot,
            )
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if RE2_Set_Compile_Lambda::call(__comp, __last, pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_b9b1d::<Regexp>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !RE2_Set_Compile_Lambda::call(__comp, __first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if RE2_Set_Compile_Lambda::call(__comp, __last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        pair::<string, *mut Regexp>::__Cr_op_assign_T_c1b97(
            begin,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<string, *mut Regexp>>(pivot_pos),
        );
    }
    pair::<string, *mut Regexp>::__Cr_op_assign_T_c1b97(pivot_pos, pivot);
    __Cr_make_pair_T_T_525_9be21::<*mut pair<string, *mut Regexp>, bool>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_ede1(
    mut __first: *mut SnapshotScopeId,
    mut __last: *mut SnapshotScopeId,
    __comp: *mut __Cr___less_9257e,
) -> pair<*mut SnapshotScopeId, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SnapshotScopeId>(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !(*__comp).call_SnapshotScopeId_SnapshotScopeId(*__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                let p_1 = __last as *const SnapshotScopeId;
                (*__comp).call_SnapshotScopeId_SnapshotScopeId(*p_1, pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if (*__comp).call_SnapshotScopeId_SnapshotScopeId(*__last, pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<SnapshotScopeId>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !(*__comp).call_SnapshotScopeId_SnapshotScopeId(*__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if (*__comp).call_SnapshotScopeId_SnapshotScopeId(*__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SnapshotScopeId>(pivot_pos);
    }
    *pivot_pos = pivot;
    __Cr_make_pair_T_T_525_9be21::<*mut SnapshotScopeId, bool>(pivot_pos, already_partitioned)
}

pub unsafe fn __partition_with_equals_on_right_61b4(
    mut __first: *mut Tagged_Object,
    mut __last: *mut Tagged_Object,
    __comp: *mut __Cr___less_9257e,
) -> pair<*mut Tagged_Object, bool> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Tagged_Object>(__first);
    // Find the first element greater or equal to the pivot.  It will be always
    // guarded because __introsort will do the median-of-three before calling
    // this.
    loop {
        __first = __first.add(1);
        rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:603: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
        if !(*__comp).call_Tagged_Object_Tagged_Object(*__first, pivot) {
            break;
        }
    }
    // Find the last element less than the pivot.
    if begin == __first.sub(1) {
        while __first < __last
            && !{
                __last = __last.sub(1);
                let p_1 = __last as *const Tagged_Object;
                (*__comp).call_Tagged_Object_Tagged_Object(*p_1, pivot)
            }
        {}
    } else {
        // Guarded.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:615: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if (*__comp).call_Tagged_Object_Tagged_Object(*__last, pivot) {
                break;
            }
        }
    }
    // If the first element greater than or equal to the pivot is at or after the
    // last element less than the pivot, then we have covered the entire range
    // without swapping elements.  This implies the range is already partitioned.
    let already_partitioned = __first >= __last;
    // Go through the remaining elements.  Swap pairs of elements (one to the
    // right of the pivot and the other to left of the pivot) that are not on the
    // correct side of the pivot.
    while __first < __last {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<Tagged_Object>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:633: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if !(*__comp).call_Tagged_Object_Tagged_Object(*__first, pivot) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:638: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if (*__comp).call_Tagged_Object_Tagged_Object(*__last, pivot) {
                break;
            }
        }
    }
    // Move the pivot to its correct position.
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Tagged_Object>(pivot_pos);
    }
    *pivot_pos = pivot;
    __Cr_make_pair_T_T_525_9be21::<*mut Tagged_Object, bool>(pivot_pos, already_partitioned)
}

/// Similar to the above function.  Elements equivalent to the pivot are put to
/// the left of the pivot.  Returns the iterator to the pivot element.
pub unsafe fn __partition_with_equals_on_left_f42e(
    mut __first: *mut RegexpDFA_State_StateTransition,
    mut __last: *mut RegexpDFA_State_StateTransition,
    __comp: *mut RegexpDFA_BuildEntireDFA_Lambda_322,
) -> *mut RegexpDFA_State_StateTransition {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let mut pivot = RegexpDFA_State_StateTransition::new(_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<
        RegexpDFA_State_StateTransition,
    >(__first));
    let _pivot = rt::guard(&raw mut pivot);
    if RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, &raw const pivot, __last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, &raw const pivot, __first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, &raw const pivot, __first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, &raw const pivot, __last) {
                break;
            }
        }
    }
    while __first < __last {
        _IterOps__ClassicAlgPolicy::iter_swap_StateTransition_ptr_ref(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, &raw const pivot, __first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, &raw const pivot, __last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        RegexpDFA_State_StateTransition::op_assign(
            begin,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<RegexpDFA_State_StateTransition>(pivot_pos),
        );
    }
    RegexpDFA_State_StateTransition::op_assign(pivot_pos, &raw mut pivot);
    __first
}

pub unsafe fn __partition_with_equals_on_left_9382(
    mut __first: *mut pair<string, *mut Regexp>,
    mut __last: *mut pair<string, *mut Regexp>,
    __comp: *mut RE2_Set_Compile_Lambda,
) -> *mut pair<string, *mut Regexp> {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    rt::local!(pivot, pair<string, *mut Regexp>);
    pair::<string, *mut Regexp>::__Cr_ctor_T_4273f(
        pivot,
        _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<string, *mut Regexp>>(__first),
    );
    let _pivot = rt::guard(pivot);
    if RE2_Set_Compile_Lambda::call(__comp, pivot, __last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if RE2_Set_Compile_Lambda::call(__comp, pivot, __first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !RE2_Set_Compile_Lambda::call(__comp, pivot, __first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !RE2_Set_Compile_Lambda::call(__comp, pivot, __last) {
                break;
            }
        }
    }
    while __first < __last {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_b9b1d::<Regexp>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if RE2_Set_Compile_Lambda::call(__comp, pivot, __first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !RE2_Set_Compile_Lambda::call(__comp, pivot, __last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        pair::<string, *mut Regexp>::__Cr_op_assign_T_c1b97(
            begin,
            _IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<pair<string, *mut Regexp>>(pivot_pos),
        );
    }
    pair::<string, *mut Regexp>::__Cr_op_assign_T_c1b97(pivot_pos, pivot);
    __first
}

pub unsafe fn __partition_with_equals_on_left_d7bf(
    mut __first: *mut SnapshotScopeId,
    mut __last: *mut SnapshotScopeId,
    __comp: *mut __Cr___less_9257e,
) -> *mut SnapshotScopeId {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SnapshotScopeId>(__first);
    if (*__comp).call_SnapshotScopeId_SnapshotScopeId(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if (*__comp).call_SnapshotScopeId_SnapshotScopeId(pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !(*__comp).call_SnapshotScopeId_SnapshotScopeId(pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !(*__comp).call_SnapshotScopeId_SnapshotScopeId(pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<SnapshotScopeId>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if (*__comp).call_SnapshotScopeId_SnapshotScopeId(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !(*__comp).call_SnapshotScopeId_SnapshotScopeId(pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<SnapshotScopeId>(pivot_pos);
    }
    *pivot_pos = pivot;
    __first
}

pub unsafe fn __partition_with_equals_on_left_c0d5(
    mut __first: *mut Tagged_Object,
    mut __last: *mut Tagged_Object,
    __comp: *mut __Cr___less_9257e,
) -> *mut Tagged_Object {
    let begin = __first; // used for bounds checking, those are not moved around
    let end = __last;
    let pivot = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Tagged_Object>(__first);
    if (*__comp).call_Tagged_Object_Tagged_Object(pivot, *__last.sub(1)) {
        // Guarded.
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:669: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if (*__comp).call_Tagged_Object_Tagged_Object(pivot, *__first) {
                break;
            }
        }
    } else {
        while {
            __first = __first.add(1);
            __first
        } < __last
            && !(*__comp).call_Tagged_Object_Tagged_Object(pivot, *__first)
        {}
    }
    if __first < __last {
        // It will be always guarded because __introsort will do the
        // median-of-three before calling this.
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:682: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !(*__comp).call_Tagged_Object_Tagged_Object(pivot, *__last) {
                break;
            }
        }
    }
    while __first < __last {
        _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<Tagged_Object>(__first, __last);
        loop {
            __first = __first.add(1);
            rt::check!(__first != end, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:692: libc++ Hardening assertion __first != __end failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            if (*__comp).call_Tagged_Object_Tagged_Object(pivot, *__first) {
                break;
            }
        }
        loop {
            rt::check!(__last != begin, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"sort.h:697: libc++ Hardening assertion __last != __begin failed: Would read out of bounds, does your comparator satisfy the strict-weak ordering requirement?\n".as_ptr()));
            __last = __last.sub(1);
            if !(*__comp).call_Tagged_Object_Tagged_Object(pivot, *__last) {
                break;
            }
        }
    }
    let pivot_pos = __first.sub(1);
    if begin != pivot_pos {
        *begin = *_IterOps__ClassicAlgPolicy::__Cr___iter_move_T_117_0ad1b::<Tagged_Object>(pivot_pos);
    }
    *pivot_pos = pivot;
    __first
}

/// The main sorting function.  Implements introsort combined with other ideas:
///  - option of using block quick sort for partitioning,
///  - guarded and unguarded insertion sort for small lengths,
///  - Tuckey's ninther technique for computing the pivot,
///  - check on whether partition was not required.
/// The implementation is partly based on Orson Peters' pattern-defeating
/// quicksort, published at: <https://github.com/orlp/pdqsort>.
pub unsafe fn __introsort_6d35(
    mut __first: *mut RegexpDFA_State_StateTransition,
    mut __last: *mut RegexpDFA_State_StateTransition,
    __comp: *mut RegexpDFA_BuildEntireDFA_Lambda_322,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                if RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, __last, __first) {
                    _IterOps__ClassicAlgPolicy::iter_swap_StateTransition_ptr_ref(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_bd2f(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_1ee5(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_456d(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_0ad5(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_20dd(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_aa33(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_bd2f(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_bd2f(__first.add(1), __first.offset(half_len.wrapping_sub(1)), __last.sub(2), __comp);
            __sort3_bd2f(__first.add(2), __first.offset(half_len.wrapping_add(1)), __last.sub(3), __comp);
            __sort3_bd2f(
                __first.offset(half_len.wrapping_sub(1)),
                __first.offset(half_len),
                __first.offset(half_len.wrapping_add(1)),
                __comp,
            );
            _IterOps__ClassicAlgPolicy::iter_swap_StateTransition_ptr_ref(__first, __first.offset(half_len));
        } else {
            __sort3_bd2f(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !RegexpDFA_BuildEntireDFA_Lambda_322::call(__comp, __first.sub(1), __first) {
            __first = __partition_with_equals_on_left_f42e(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_33e8(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_63a3(__first, i, __comp);
            if __insertion_sort_incomplete_63a3(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_6d35(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_f787(
    mut __first: *mut pair<string, *mut Regexp>,
    mut __last: *mut pair<string, *mut Regexp>,
    __comp: *mut RE2_Set_Compile_Lambda,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                if RE2_Set_Compile_Lambda::call(__comp, __last, __first) {
                    _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_b9b1d::<Regexp>(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_702c(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_ec9d(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_ecf6(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_11fb(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_a423(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_b7c6(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_702c(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_702c(__first.add(1), __first.offset(half_len.wrapping_sub(1)), __last.sub(2), __comp);
            __sort3_702c(__first.add(2), __first.offset(half_len.wrapping_add(1)), __last.sub(3), __comp);
            __sort3_702c(
                __first.offset(half_len.wrapping_sub(1)),
                __first.offset(half_len),
                __first.offset(half_len.wrapping_add(1)),
                __comp,
            );
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_b9b1d::<Regexp>(__first, __first.offset(half_len));
        } else {
            __sort3_702c(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !RE2_Set_Compile_Lambda::call(__comp, __first.sub(1), __first) {
            __first = __partition_with_equals_on_left_9382(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_088e(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_ae6f(__first, i, __comp);
            if __insertion_sort_incomplete_ae6f(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_f787(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_ed49(
    mut __first: *mut SnapshotScopeId,
    mut __last: *mut SnapshotScopeId,
    __comp: *mut __Cr___less_9257e,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                let p_1 = __last as *const SnapshotScopeId;
                let p_2 = __first as *const SnapshotScopeId;
                if (*__comp).call_SnapshotScopeId_SnapshotScopeId(*p_1, *p_2) {
                    _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<SnapshotScopeId>(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_0c06(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_0cd7(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_7a50(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_436a(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_e24c(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_da3d(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_0c06(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_0c06(__first.add(1), __first.offset(half_len.wrapping_sub(1)), __last.sub(2), __comp);
            __sort3_0c06(__first.add(2), __first.offset(half_len.wrapping_add(1)), __last.sub(3), __comp);
            __sort3_0c06(
                __first.offset(half_len.wrapping_sub(1)),
                __first.offset(half_len),
                __first.offset(half_len.wrapping_add(1)),
                __comp,
            );
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<SnapshotScopeId>(
                __first,
                __first.offset(half_len),
            );
        } else {
            __sort3_0c06(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !(*__comp).call_SnapshotScopeId_SnapshotScopeId(*__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_d7bf(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_ede1(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_59a6(__first, i, __comp);
            if __insertion_sort_incomplete_59a6(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_ed49(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

pub unsafe fn __introsort_f977(
    mut __first: *mut Tagged_Object,
    mut __last: *mut Tagged_Object,
    __comp: *mut __Cr___less_9257e,
    mut __depth: isize,
    mut __leftmost: bool,
) {
    // Upper bound for using insertion sort for sorting.
    let limit: isize = 24;
    // Lower bound for using Tuckey's ninther technique for median computation.
    let ninther_threshold: isize = 128;
    loop {
        let len: isize = rt::ptr_diff(__last, __first);
        match len {
            0 | 1 => return,
            2 => {
                __last = __last.sub(1);
                let p_1 = __last as *const Tagged_Object;
                let p_2 = __first as *const Tagged_Object;
                if (*__comp).call_Tagged_Object_Tagged_Object(*p_1, *p_2) {
                    _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<Tagged_Object>(__first, __last);
                }
                return;
            }
            3 => {
                __sort3_d34c(
                    __first,
                    __first.add(1),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            4 => {
                __sort4_c22a(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            5 => {
                __sort5_be59(
                    __first,
                    __first.add(1),
                    __first.add(2),
                    __first.add(3),
                    {
                        __last = __last.sub(1);
                        __last
                    },
                    __comp,
                );
                return;
            }
            _ => {}
        }
        // Use insertion sort if the length of the range is below the specified limit.
        if len < limit {
            if __leftmost {
                __insertion_sort_38e7(__first, __last, __comp);
            } else {
                __insertion_sort_unguarded_910f(__first, __last, __comp);
            }
            return;
        }
        if __depth == 0 {
            // Fallback to heap sort as Introsort suggests.
            __partial_sort_5b0d(__first, __last, __last, __comp);
            return;
        }
        __depth = __depth.wrapping_sub(1);
        let half_len = len / 2;
        // Use Tuckey's ninther technique or median of 3 for pivot selection
        // depending on the length of the range being sorted.
        if len > ninther_threshold {
            __sort3_d34c(__first, __first.offset(half_len), __last.sub(1), __comp);
            __sort3_d34c(__first.add(1), __first.offset(half_len.wrapping_sub(1)), __last.sub(2), __comp);
            __sort3_d34c(__first.add(2), __first.offset(half_len.wrapping_add(1)), __last.sub(3), __comp);
            __sort3_d34c(
                __first.offset(half_len.wrapping_sub(1)),
                __first.offset(half_len),
                __first.offset(half_len.wrapping_add(1)),
                __comp,
            );
            _IterOps__ClassicAlgPolicy::__Cr_iter_swap_T_T_137_4c9b5::<Tagged_Object>(
                __first,
                __first.offset(half_len),
            );
        } else {
            __sort3_d34c(__first.offset(half_len), __first, __last.sub(1), __comp);
        }
        // The elements to the left of the current iterator range are already
        // sorted.  If the current iterator range to be sorted is not the
        // leftmost part of the entire iterator range and the pivot is same as
        // the highest element in the range to the left, then we know that all
        // the elements in the range [first, pivot] would be equal to the pivot,
        // assuming the equal elements are put on the left side when
        // partitioned.  This also means that we do not need to sort the left
        // side of the partition.
        if !__leftmost && !(*__comp).call_Tagged_Object_Tagged_Object(*__first.sub(1), *__first) {
            __first = __partition_with_equals_on_left_c0d5(__first, __last, __comp);
            continue;
        }
        // Use bitset partition only if asked for.
        let ret_ = __partition_with_equals_on_right_61b4(__first, __last, __comp);
        let mut i = ret_.first;
        // [__first, __i) < *__i and *__i <= [__i+1, __last)
        // If we were given a perfect partition, see if insertion sort is quick...
        if ret_.second {
            let fs = __insertion_sort_incomplete_a8d4(__first, i, __comp);
            if __insertion_sort_incomplete_a8d4(i.add(1), __last, __comp) {
                if fs {
                    return;
                }
                __last = i;
                continue;
            } else if fs {
                i = i.add(1);
                __first = i;
                continue;
            }
        }
        // Sort the left partiton recursively and the right partition with tail recursion elimination.
        __introsort_f977(__first, i, __comp, __depth, __leftmost);
        __leftmost = false;
        i = i.add(1);
        __first = i;
    }
}

#[inline]
pub unsafe fn __sort_dispatch_57a7(
    __first: *mut RegexpDFA_State_StateTransition,
    __last: *mut RegexpDFA_State_StateTransition,
    __comp: *mut RegexpDFA_BuildEntireDFA_Lambda_322,
) {
    // log(0) is undefined, so don't try computing the depth
    if __first == __last {
        return;
    }
    let depth_limit = 2usize.wrapping_mul(__bit_log2(__to_unsigned_like_isize(rt::ptr_diff(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    __introsort_6d35(__first, __last, __comp, depth_limit, true);
}

#[inline]
pub unsafe fn __sort_dispatch_0002(
    __first: *mut pair<string, *mut Regexp>,
    __last: *mut pair<string, *mut Regexp>,
    __comp: *mut RE2_Set_Compile_Lambda,
) {
    // log(0) is undefined, so don't try computing the depth
    if __first == __last {
        return;
    }
    let depth_limit = 2usize.wrapping_mul(__bit_log2(__to_unsigned_like_isize(rt::ptr_diff(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    __introsort_f787(__first, __last, __comp, depth_limit, true);
}

#[inline]
pub unsafe fn __sort_dispatch_9f30(
    __first: *mut SnapshotScopeId,
    __last: *mut SnapshotScopeId,
    __comp: *mut __Cr___less_9257e,
) {
    // log(0) is undefined, so don't try computing the depth
    if __first == __last {
        return;
    }
    let depth_limit = 2usize.wrapping_mul(__bit_log2(__to_unsigned_like_isize(rt::ptr_diff(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    __introsort_ed49(__first, __last, __comp, depth_limit, true);
}

#[inline]
pub unsafe fn __sort_dispatch_a7be(
    __first: *mut Tagged_Object,
    __last: *mut Tagged_Object,
    __comp: *mut __Cr___less_9257e,
) {
    // log(0) is undefined, so don't try computing the depth
    if __first == __last {
        return;
    }
    let depth_limit = 2usize.wrapping_mul(__bit_log2(__to_unsigned_like_isize(rt::ptr_diff(__last, __first)))) as isize;
    // Only use bitset partitioning for arithmetic types.  We should also check
    // that the default comparator is in use so that we are sure that there are no
    // branches in the comparator.
    __introsort_f977(__first, __last, __comp, depth_limit, true);
}

pub unsafe fn __sort_dispatch__ClassicAlgPolicy_i8_0(__first: *mut i8, __last: *mut i8, p3: __Cr___less_9257e) {
    let mut comp = rt::room!(__Cr___less_a4035<i8>);
    __Cr___sort___less_i8_ref_i8_ptr_i8_ptr_i8_ptr___less_i8_ref_833_5ff87(__first, __last, &raw mut comp);
}

#[inline]
pub unsafe fn __sort_impl_54a7(
    __first: *mut SparseArray_IndexValue<i32>,
    __last: *mut SparseArray_IndexValue<i32>,
    __comp: *mut Option<unsafe fn(*const SparseArray_IndexValue<i32>, *const SparseArray_IndexValue<i32>) -> bool>,
) {
    __Cr___sort_dispatch_T_T_fn_ref_864_8afd7::<SparseArray_IndexValue<i32>>(
        __Cr___unwrap_iter_T_62_5a597::<*mut SparseArray_IndexValue<i32>>(__first),
        __Cr___unwrap_iter_T_62_5a597::<*mut SparseArray_IndexValue<i32>>(__last),
        __comp,
    );
}

#[inline]
pub unsafe fn __sort_impl_e014(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __comp: *mut __Cr___less_9257e,
) {
    __sort_dispatch__ClassicAlgPolicy_i8_0(
        __Cr___unwrap_iter_T_62_94129::<*mut i8>(__first),
        __Cr___unwrap_iter_T_62_94129::<*mut i8>(__last),
        *__comp,
    );
}

#[inline]
pub unsafe fn __sort_impl_23eb(
    __first: __wrap_iter<*mut RegexpDFA_State_StateTransition>,
    __last: __wrap_iter<*mut RegexpDFA_State_StateTransition>,
    __comp: *mut RegexpDFA_BuildEntireDFA_Lambda_322,
) {
    __sort_dispatch_57a7(
        __Cr___unwrap_iter_T_62_94129::<*mut RegexpDFA_State_StateTransition>(__first),
        __Cr___unwrap_iter_T_62_94129::<*mut RegexpDFA_State_StateTransition>(__last),
        __comp,
    );
}

#[inline]
pub unsafe fn __sort_impl_6d9f(
    __first: __wrap_iter_pair_string_Regexp_ptr_ptr,
    __last: __wrap_iter_pair_string_Regexp_ptr_ptr,
    __comp: *mut RE2_Set_Compile_Lambda,
) {
    __sort_dispatch_0002(
        __Cr___unwrap_iter_T_62_94129::<*mut pair<string, *mut Regexp>>(__first),
        __Cr___unwrap_iter_T_62_94129::<*mut pair<string, *mut Regexp>>(__last),
        __comp,
    );
}

#[inline]
pub unsafe fn __sort_impl_304f(
    __first: __wrap_iter<*mut SnapshotScopeId>,
    __last: __wrap_iter<*mut SnapshotScopeId>,
    __comp: *mut __Cr___less_9257e,
) {
    __sort_dispatch_9f30(
        __Cr___unwrap_iter_T_62_94129::<*mut SnapshotScopeId>(__first),
        __Cr___unwrap_iter_T_62_94129::<*mut SnapshotScopeId>(__last),
        __comp,
    );
}

#[inline]
pub unsafe fn __sort_impl_d7e1(
    __first: __wrap_iter<*mut Tagged_Object>,
    __last: __wrap_iter<*mut Tagged_Object>,
    __comp: *mut __Cr___less_9257e,
) {
    __sort_dispatch_a7be(
        __Cr___unwrap_iter_T_62_94129::<*mut Tagged_Object>(__first),
        __Cr___unwrap_iter_T_62_94129::<*mut Tagged_Object>(__last),
        __comp,
    );
}

#[inline]
pub unsafe fn sort_IndexValue_ptr_fn(
    __first: *mut SparseArray_IndexValue<i32>,
    __last: *mut SparseArray_IndexValue<i32>,
    mut __comp: Option<unsafe fn(*const SparseArray_IndexValue<i32>, *const SparseArray_IndexValue<i32>) -> bool>,
) {
    __sort_impl_54a7(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn sort___wrap_iter_i8_ptr___less(
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __comp: __Cr___less_9257e,
) {
    __sort_impl_e014(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn sort_d893(
    __first: __wrap_iter<*mut RegexpDFA_State_StateTransition>,
    __last: __wrap_iter<*mut RegexpDFA_State_StateTransition>,
    mut __comp: RegexpDFA_BuildEntireDFA_Lambda_322,
) {
    __sort_impl_23eb(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn sort_d392(
    __first: __wrap_iter_pair_string_Regexp_ptr_ptr,
    __last: __wrap_iter_pair_string_Regexp_ptr_ptr,
    mut __comp: RE2_Set_Compile_Lambda,
) {
    __sort_impl_6d9f(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn sort_4302(
    __first: __wrap_iter<*mut SnapshotScopeId>,
    __last: __wrap_iter<*mut SnapshotScopeId>,
    mut __comp: __Cr___less_9257e,
) {
    __sort_impl_304f(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn sort_1007(
    __first: __wrap_iter<*mut Tagged_Object>,
    __last: __wrap_iter<*mut Tagged_Object>,
    mut __comp: __Cr___less_9257e,
) {
    __sort_impl_d7e1(__first, __last, &raw mut __comp);
}

#[inline]
pub unsafe fn sort___wrap_iter_i8_ptr(__first: __wrap_iter<*mut i8>, __last: __wrap_iter<*mut i8>) {
    sort___wrap_iter_i8_ptr___less(__first, __last, rt::zeroed!(__Cr___less_9257e));
}

#[inline]
pub unsafe fn sort___wrap_iter_SnapshotScopeId_ptr(
    __first: __wrap_iter<*mut SnapshotScopeId>,
    __last: __wrap_iter<*mut SnapshotScopeId>,
) {
    sort_4302(__first, __last, rt::zeroed!(__Cr___less_9257e));
}

#[inline]
pub unsafe fn sort___wrap_iter_Tagged_Object_ptr(
    __first: __wrap_iter<*mut Tagged_Object>,
    __last: __wrap_iter<*mut Tagged_Object>,
) {
    sort_1007(__first, __last, rt::zeroed!(__Cr___less_9257e));
}
