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
use crate::lib::__algorithm::unwrap_iter::{
    __Cr___unwrap_iter_T_62_4b333, __Cr___unwrap_iter_T_62_5a597, __Cr___unwrap_iter_T_62_94129,
};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__Cr_op_sub_T_T_218_cf9af, __Cr_op_sub_T_T_218_d2053, __wrap_iter};
use crate::lib::__string::constexpr_c_functions::{
    __Cr___constexpr_memcmp_equal_T_T___element_count_103_d2e51,
    __Cr___constexpr_memcmp_equal_T_T___element_count_103_e11c7,
};
use crate::lib::__tree::{__Cr___tree_node_c55ed, __Cr_op_ne_T_T_76893, __tree_const_iterator};
use crate::lib::__type_traits::invoke::{
    __Cr___invoke___equal_to_ref_T_T_88_a172d, __Cr___invoke_fn_ref_T_T_88_e6805, __invoke___identity_ref,
};
use crate::lib::__utility::element_count::__element_count;

#[inline]
pub unsafe fn __Cr___equal_iter_impl_T_T_T___equal_to_ref___identity_ref___identity__644e3<_Tp: Copy>(
    __first1: *mut _Tp,
    __last1: *mut _Tp,
    __first2: *mut _Tp,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __Cr___constexpr_memcmp_equal_T_T___element_count_103_d2e51::<_Tp>(
        __first1,
        __first2,
        rt::ptr_diff(__last1, __first1) as __element_count,
    )
}

#[inline]
pub unsafe fn __Cr___equal_iter_impl_T_T_T___equal_to_ref___identity_ref___identity__d4b1b<_Tp: Copy>(
    __first1: *mut _Tp,
    __last1: *mut _Tp,
    __first2: *const _Tp,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __Cr___constexpr_memcmp_equal_T_T___element_count_103_d2e51::<_Tp>(
        __first1,
        __first2,
        rt::ptr_diff(__last1, __first1) as __element_count,
    )
}

#[inline]
pub unsafe fn __equal_iter_impl<_Tp: Copy, _BinaryPredicate: Copy, _Proj1: Copy>(
    __first1: *const _Tp,
    __last1: *const _Tp,
    __first2: *const _Tp,
    p4: _BinaryPredicate,
    p5: _Proj1,
    p6: _Proj1,
) -> bool {
    __Cr___constexpr_memcmp_equal_T_T___element_count_103_d2e51::<_Tp>(
        __first1,
        __first2,
        rt::ptr_diff(__last1, __first1) as __element_count,
    )
}

#[inline]
pub unsafe fn __Cr___equal_iter_impl_T_T_T___equal_to_ref___identity_ref___identity__64153<_Tp: Copy>(
    __first1: *const _Tp,
    __last1: *const _Tp,
    __first2: *const _Tp,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __Cr___constexpr_memcmp_equal_T_T___element_count_103_e11c7::<_Tp>(
        __first1,
        __first2,
        rt::ptr_diff(__last1, __first1) as __element_count,
    )
}

#[inline]
pub unsafe fn __Cr___equal_iter_impl_T_T_T___equal_to_ref___identity_ref___identity__e831b<_Tp: Copy>(
    __first1: *mut _Tp,
    __last1: *mut _Tp,
    __first2: *const _Tp,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __Cr___constexpr_memcmp_equal_T_T___element_count_103_e11c7::<_Tp>(
        __first1,
        __first2,
        rt::ptr_diff(__last1, __first1) as __element_count,
    )
}

#[inline]
pub unsafe fn __Cr___equal_iter_impl_T_T_T___equal_to_ref___identity_ref___identity__ba82f<_Tp: Copy>(
    __first1: *mut _Tp,
    __last1: *mut _Tp,
    __first2: *mut _Tp,
    p4: __equal_to,
    p5: __identity,
    p6: __identity,
) -> bool {
    __Cr___constexpr_memcmp_equal_T_T___element_count_103_e11c7::<_Tp>(
        __first1,
        __first2,
        rt::ptr_diff(__last1, __first1) as __element_count,
    )
}

#[inline]
pub unsafe fn __equal_iter_impl_fn_ref<T: Copy>(
    mut __first1: *const T,
    __last1: *const T,
    mut __first2: *const T,
    __pred: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    while __first1 != __last1 {
        if !__Cr___invoke_fn_ref_T_T_88_e6805::<*const T, *const T, bool>(
            *__pred,
            __invoke___identity_ref::<*const T>(*__proj1, __first1),
            __invoke___identity_ref::<*const T>(*__proj2, __first2),
        ) {
            return false;
        }
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    true
}

#[inline]
pub unsafe fn __Cr___equal_iter_impl_T_T_T___equal_to_ref___identity_ref___identity__eb64f<T: Copy>(
    mut __first1: __tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>,
    __last1: __tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>,
    mut __first2: __tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>,
    __pred: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    while __Cr_op_ne_T_T_76893::<*mut T, __Cr___tree_node_c55ed<*mut T, *mut T>>(__first1, __last1) {
        if !__Cr___invoke___equal_to_ref_T_T_88_a172d::<T>(
            __pred,
            *__invoke___identity_ref::<*const *mut T>(
                __proj1,
                __tree_const_iterator::<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>::__Cr_op_deref_const_5e1ef(
                    &raw const __first1,
                ),
            ),
            *__invoke___identity_ref::<*const *mut T>(
                __proj2,
                __tree_const_iterator::<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>::__Cr_op_deref_const_5e1ef(
                    &raw const __first2,
                ),
            ),
        ) {
            return false;
        }
        __tree_const_iterator::<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>::op_inc(&raw mut __first1);
        __tree_const_iterator::<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>::op_inc(&raw mut __first2);
    }
    true
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T___equal_to_250_8bc87<T: Copy>(
    __first1: *const T,
    __last1: *const T,
    __first2: *const T,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl::<T, __equal_to, __identity>(
        __Cr___unwrap_iter_T_62_5a597::<*const T>(__first1),
        __Cr___unwrap_iter_T_62_5a597::<*const T>(__last1),
        __Cr___unwrap_iter_T_62_5a597::<*const T>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T___equal_to_250_a333d<T: Copy>(
    __first1: __tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>,
    __last1: __tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>,
    __first2: __tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __Cr___equal_iter_impl_T_T_T___equal_to_ref___identity_ref___identity__eb64f::<T>(
        __Cr___unwrap_iter_T_62_4b333::<__tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>>(
            __first1,
        ),
        __Cr___unwrap_iter_T_62_4b333::<__tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>>(
            __last1,
        ),
        __Cr___unwrap_iter_T_62_4b333::<__tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>>(
            __first2,
        ),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T___equal_to_250_15db5<T: Copy>(
    __first1: __wrap_iter<*const T>,
    __last1: __wrap_iter<*const T>,
    __first2: __wrap_iter<*const T>,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __equal_iter_impl::<T, __equal_to, __identity>(
        __Cr___unwrap_iter_T_62_94129::<*const T>(__first1),
        __Cr___unwrap_iter_T_62_94129::<*const T>(__last1),
        __Cr___unwrap_iter_T_62_94129::<*const T>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T___equal_to_250_bb383<T: Copy>(
    __first1: __wrap_iter<*const T>,
    __last1: __wrap_iter<*const T>,
    __first2: __wrap_iter<*const T>,
    __pred: __equal_to,
) -> bool {
    let proj = rt::room!(__identity);
    __Cr___equal_iter_impl_T_T_T___equal_to_ref___identity_ref___identity__64153::<T>(
        __Cr___unwrap_iter_T_62_94129::<*const T>(__first1),
        __Cr___unwrap_iter_T_62_94129::<*const T>(__last1),
        __Cr___unwrap_iter_T_62_94129::<*const T>(__first2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T_258_0efd9<T: Copy>(__first1: *const T, __last1: *const T, __first2: *const T) -> bool {
    __Cr_equal_T_T_T___equal_to_250_8bc87::<T>(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T_258_5e7bb<T: Copy>(
    __first1: __tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>,
    __last1: __tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>,
    __first2: __tree_const_iterator<*mut T, *mut __Cr___tree_node_c55ed<*mut T, *mut T>>,
) -> bool {
    __Cr_equal_T_T_T___equal_to_250_a333d::<T>(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T_258_bc23d<T: Copy>(
    __first1: __wrap_iter<*const T>,
    __last1: __wrap_iter<*const T>,
    __first2: __wrap_iter<*const T>,
) -> bool {
    __Cr_equal_T_T_T___equal_to_250_15db5::<T>(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T_258_7fa05<T: Copy>(
    __first1: __wrap_iter<*const T>,
    __last1: __wrap_iter<*const T>,
    __first2: __wrap_iter<*const T>,
) -> bool {
    __Cr_equal_T_T_T___equal_to_250_bb383::<T>(__first1, __last1, __first2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn __Cr___equal_impl_T_T_T_T___equal_to_ref___identity_ref___identit_e66d5<T: Copy>(
    __first1: *mut T,
    __last1: *mut T,
    __first2: *mut T,
    __last2: *mut T,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __Cr___equal_iter_impl_T_T_T___equal_to_ref___identity_ref___identity__644e3::<T>(
        __first1, __last1, __first2, __comp, __proj1, __proj2,
    )
}

#[inline]
pub unsafe fn __Cr___equal_impl_T_T_T_T___equal_to_ref___identity_ref___identit_cc20b<T: Copy>(
    __first1: *mut T,
    __last1: *mut T,
    __first2: *const T,
    __last2: *const T,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __Cr___equal_iter_impl_T_T_T___equal_to_ref___identity_ref___identity__d4b1b::<T>(
        __first1, __last1, __first2, __comp, __proj1, __proj2,
    )
}

#[inline]
pub unsafe fn __equal_impl<T: Copy, _Pred: Copy, _Proj1: Copy>(
    __first1: *const T,
    __last1: *const T,
    __first2: *const T,
    __last2: *const T,
    __comp: _Pred,
    __proj1: _Proj1,
    __proj2: _Proj1,
) -> bool {
    __equal_iter_impl::<T, _Pred, _Proj1>(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __Cr___equal_impl_T_T_T_T___equal_to_ref___identity_ref___identit_4bc0f<T: Copy>(
    __first1: *const T,
    __last1: *const T,
    __first2: *const T,
    __last2: *const T,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __Cr___equal_iter_impl_T_T_T___equal_to_ref___identity_ref___identity__64153::<T>(
        __first1, __last1, __first2, __comp, __proj1, __proj2,
    )
}

#[inline]
pub unsafe fn __equal_impl_fn_ref<T: Copy>(
    __first1: *const T,
    __last1: *const T,
    __first2: *const T,
    __last2: *const T,
    __comp: *mut Option<unsafe fn(*const T, *const T) -> bool>,
    __proj1: *mut __identity,
    __proj2: *mut __identity,
) -> bool {
    __equal_iter_impl_fn_ref::<T>(__first1, __last1, __first2, __comp, __proj1, __proj2)
}

#[inline]
pub unsafe fn __Cr___equal_impl_T_T_T_T___equal_to_ref___identity_ref___identit_90a6d<T: Copy>(
    __first1: *mut T,
    __last1: *mut T,
    __first2: *const T,
    __last2: *const T,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __Cr___equal_iter_impl_T_T_T___equal_to_ref___identity_ref___identity__e831b::<T>(
        __first1, __last1, __first2, __comp, __proj1, __proj2,
    )
}

#[inline]
pub unsafe fn __Cr___equal_impl_T_T_T_T___equal_to_ref___identity_ref___identit_1b07b<T: Copy>(
    __first1: *mut T,
    __last1: *mut T,
    __first2: *mut T,
    __last2: *mut T,
    __comp: __equal_to,
    __proj1: __identity,
    __proj2: __identity,
) -> bool {
    __Cr___equal_iter_impl_T_T_T___equal_to_ref___identity_ref___identity__ba82f::<T>(
        __first1, __last1, __first2, __comp, __proj1, __proj2,
    )
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T_T___equal_to_290_902cd<T: Copy>(
    __first1: *mut T,
    __last1: *mut T,
    __first2: *mut T,
    __last2: *mut T,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __Cr___equal_impl_T_T_T_T___equal_to_ref___identity_ref___identit_e66d5::<T>(
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__first1),
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__last1),
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__first2),
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T_T___equal_to_290_13877<T: Copy>(
    __first1: *mut T,
    __last1: *mut T,
    __first2: *const T,
    __last2: *const T,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __Cr___equal_impl_T_T_T_T___equal_to_ref___identity_ref___identit_cc20b::<T>(
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__first1),
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__last1),
        __Cr___unwrap_iter_T_62_5a597::<*const T>(__first2),
        __Cr___unwrap_iter_T_62_5a597::<*const T>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T_T___equal_to_290_d74e9<T: Copy>(
    __first1: *const T,
    __last1: *const T,
    __first2: *const T,
    __last2: *const T,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __equal_impl::<T, __equal_to, __identity>(
        __Cr___unwrap_iter_T_62_5a597::<*const T>(__first1),
        __Cr___unwrap_iter_T_62_5a597::<*const T>(__last1),
        __Cr___unwrap_iter_T_62_5a597::<*const T>(__first2),
        __Cr___unwrap_iter_T_62_5a597::<*const T>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T_T___equal_to_290_ae1c9<T: Copy>(
    __first1: *const T,
    __last1: *const T,
    __first2: *const T,
    __last2: *const T,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __Cr___equal_impl_T_T_T_T___equal_to_ref___identity_ref___identit_4bc0f::<T>(
        __Cr___unwrap_iter_T_62_5a597::<*const T>(__first1),
        __Cr___unwrap_iter_T_62_5a597::<*const T>(__last1),
        __Cr___unwrap_iter_T_62_5a597::<*const T>(__first2),
        __Cr___unwrap_iter_T_62_5a597::<*const T>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T_T___equal_to_290_2fa45<T: Copy>(
    __first1: *mut T,
    __last1: *mut T,
    __first2: *mut T,
    __last2: *mut T,
    __pred: __equal_to,
) -> bool {
    if rt::ptr_diff(__last1, __first1) != rt::ptr_diff(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __Cr___equal_impl_T_T_T_T___equal_to_ref___identity_ref___identit_1b07b::<T>(
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__first1),
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__last1),
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__first2),
        __Cr___unwrap_iter_T_62_5a597::<*mut T>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T_T___equal_to_290_668a7<T: Copy>(
    __first1: __wrap_iter<*mut T>,
    __last1: __wrap_iter<*mut T>,
    __first2: __wrap_iter<*const T>,
    __last2: __wrap_iter<*const T>,
    __pred: __equal_to,
) -> bool {
    if __Cr_op_sub_T_T_218_cf9af::<T>(__last1, __first1) != __Cr_op_sub_T_T_218_d2053::<T>(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __Cr___equal_impl_T_T_T_T___equal_to_ref___identity_ref___identit_cc20b::<T>(
        __Cr___unwrap_iter_T_62_94129::<*mut T>(__first1),
        __Cr___unwrap_iter_T_62_94129::<*mut T>(__last1),
        __Cr___unwrap_iter_T_62_94129::<*const T>(__first2),
        __Cr___unwrap_iter_T_62_94129::<*const T>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn equal_T_T_T_T_fn_290<T: Copy>(
    __first1: __wrap_iter<*const T>,
    __last1: __wrap_iter<*const T>,
    __first2: __wrap_iter<*const T>,
    __last2: __wrap_iter<*const T>,
    mut __pred: Option<unsafe fn(*const T, *const T) -> bool>,
) -> bool {
    if __Cr_op_sub_T_T_218_d2053::<T>(__last1, __first1) != __Cr_op_sub_T_T_218_d2053::<T>(__last2, __first2) {
        return false;
    }
    let mut proj = rt::room!(__identity);
    __equal_impl_fn_ref::<T>(
        __Cr___unwrap_iter_T_62_94129::<*const T>(__first1),
        __Cr___unwrap_iter_T_62_94129::<*const T>(__last1),
        __Cr___unwrap_iter_T_62_94129::<*const T>(__first2),
        __Cr___unwrap_iter_T_62_94129::<*const T>(__last2),
        &raw mut __pred,
        &raw mut proj,
        &raw mut proj,
    )
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T_T___equal_to_290_55667<T: Copy>(
    __first1: __wrap_iter<*mut T>,
    __last1: __wrap_iter<*mut T>,
    __first2: __wrap_iter<*const T>,
    __last2: __wrap_iter<*const T>,
    __pred: __equal_to,
) -> bool {
    if __Cr_op_sub_T_T_218_cf9af::<T>(__last1, __first1) != __Cr_op_sub_T_T_218_d2053::<T>(__last2, __first2) {
        return false;
    }
    let proj = rt::room!(__identity);
    __Cr___equal_impl_T_T_T_T___equal_to_ref___identity_ref___identit_90a6d::<T>(
        __Cr___unwrap_iter_T_62_94129::<*mut T>(__first1),
        __Cr___unwrap_iter_T_62_94129::<*mut T>(__last1),
        __Cr___unwrap_iter_T_62_94129::<*const T>(__first2),
        __Cr___unwrap_iter_T_62_94129::<*const T>(__last2),
        __pred,
        proj,
        proj,
    )
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T_T_315_1a62f<T: Copy>(
    __first1: *mut T,
    __last1: *mut T,
    __first2: *mut T,
    __last2: *mut T,
) -> bool {
    __Cr_equal_T_T_T_T___equal_to_290_902cd::<T>(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T_T_315_5e23b<T: Copy>(
    __first1: *mut T,
    __last1: *mut T,
    __first2: *const T,
    __last2: *const T,
) -> bool {
    __Cr_equal_T_T_T_T___equal_to_290_13877::<T>(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T_T_315_943d9<T: Copy>(
    __first1: *const T,
    __last1: *const T,
    __first2: *const T,
    __last2: *const T,
) -> bool {
    __Cr_equal_T_T_T_T___equal_to_290_d74e9::<T>(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T_T_315_9379d<T: Copy>(
    __first1: *const T,
    __last1: *const T,
    __first2: *const T,
    __last2: *const T,
) -> bool {
    __Cr_equal_T_T_T_T___equal_to_290_ae1c9::<T>(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T_T_315_6a32d<T: Copy>(
    __first1: *mut T,
    __last1: *mut T,
    __first2: *mut T,
    __last2: *mut T,
) -> bool {
    __Cr_equal_T_T_T_T___equal_to_290_2fa45::<T>(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T_T_315_1290d<T: Copy>(
    __first1: __wrap_iter<*mut T>,
    __last1: __wrap_iter<*mut T>,
    __first2: __wrap_iter<*const T>,
    __last2: __wrap_iter<*const T>,
) -> bool {
    __Cr_equal_T_T_T_T___equal_to_290_668a7::<T>(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}

#[inline]
pub unsafe fn __Cr_equal_T_T_T_T_315_3d94b<T: Copy>(
    __first1: __wrap_iter<*mut T>,
    __last1: __wrap_iter<*mut T>,
    __first2: __wrap_iter<*const T>,
    __last2: __wrap_iter<*const T>,
) -> bool {
    __Cr_equal_T_T_T_T___equal_to_290_55667::<T>(__first1, __last1, __first2, __last2, rt::zeroed!(__equal_to))
}
