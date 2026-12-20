// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/advance.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__iterator::iterator_traits::{
    bidirectional_iterator_tag, forward_iterator_tag, input_iterator_tag, random_access_iterator_tag,
};
use crate::lib::__utility::convert_to_integral::{__Cr___convert_to_integral_isize_0cb1d, __convert_to_integral};
use crate::src::copies::lib::__iterator::wrap_iter::__Cr___wrap_iter_u16_ptr_d44c5;
use crate::src::copies::lib::__tree::{__tree_const_iterator_i32_50d3, __tree_const_iterator_usize_1501};
use crate::src::wasm::value_type::ValueType;
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_37a1, __wrap_iter_761e, __wrap_iter_85cb, __wrap_iter_ASTNode_ptr, __wrap_iter_Edge_ptr,
    __wrap_iter_Handle_FixedArray_ptr, __wrap_iter_const_CopyableAny_ptr, __wrap_iter_const_DictionaryEntry_string_ptr,
    __wrap_iter_const_FieldType_ptr, __wrap_iter_const_StateTransition_ptr, __wrap_iter_const_ValType_ptr,
    __wrap_iter_const_i16_ptr, __wrap_iter_fb81, __wrap_iter_pair_usize_i32_ptr, __wrap_iter_raw_view_ptr,
};
use crate::test_::unittests::copies::lib::__tree::__tree_const_iterator_6732;
use crate::test_::unittests::copies::lib::list::{
    __list_iterator_0a15, __list_iterator_199d, __list_iterator_2401, __list_iterator_47e2, __list_iterator_8479,
    __list_iterator_CopyableAny_void_ptr, __list_iterator_ElementOfImplCorpusType_void_ptr, __list_iterator_c9d6,
    __list_iterator_cbf7, __list_iterator_e52d, __list_iterator_f661, __list_iterator_fa09,
    __list_iterator_i32_void_ptr, __list_iterator_tuple_i8_void_ptr,
};
use crate::test_::unittests::copies::src::base::threaded_list::ThreadedListBase_fd94_Iterator_;

#[inline]
pub unsafe fn __advance_Iterator_(__i: *mut ThreadedListBase_fd94_Iterator_, mut __n: isize, p3: input_iterator_tag) {
    while __n > 0 {
        ThreadedListBase_fd94_Iterator_::op_inc(__i);
        __n = __n.wrapping_sub(1);
    }
}

#[inline]
pub unsafe fn __advance_e3ab(
    __i: *mut __list_iterator_CopyableAny_void_ptr,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) {
    if __n >= 0 {
        while __n > 0 {
            __list_iterator_CopyableAny_void_ptr::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __list_iterator_CopyableAny_void_ptr::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_af5c(
    __i: *mut __list_iterator_ElementOfImplCorpusType_void_ptr,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) {
    if __n >= 0 {
        while __n > 0 {
            __list_iterator_ElementOfImplCorpusType_void_ptr::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __list_iterator_ElementOfImplCorpusType_void_ptr::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance___list_iterator_i32_void_ptr(
    __i: *mut __list_iterator_i32_void_ptr,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) {
    if __n >= 0 {
        while __n > 0 {
            __list_iterator_i32_void_ptr::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __list_iterator_i32_void_ptr::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_c164(
    __i: *mut __list_iterator_tuple_i8_void_ptr,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) {
    if __n >= 0 {
        while __n > 0 {
            __list_iterator_tuple_i8_void_ptr::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __list_iterator_tuple_i8_void_ptr::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_9906(__i: *mut __list_iterator_e52d, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            __list_iterator_e52d::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __list_iterator_e52d::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_fd14(__i: *mut __list_iterator_199d, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            __list_iterator_199d::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __list_iterator_199d::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_a40f(__i: *mut __list_iterator_cbf7, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            __list_iterator_cbf7::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __list_iterator_cbf7::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_dcac(__i: *mut __list_iterator_fa09, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            __list_iterator_fa09::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __list_iterator_fa09::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_ed0b(__i: *mut __list_iterator_0a15, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            __list_iterator_0a15::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __list_iterator_0a15::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_2b76(__i: *mut __list_iterator_2401, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            __list_iterator_2401::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __list_iterator_2401::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_b6c0(__i: *mut __list_iterator_8479, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            __list_iterator_8479::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __list_iterator_8479::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_c936(__i: *mut __list_iterator_47e2, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            __list_iterator_47e2::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __list_iterator_47e2::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_9db7(__i: *mut __list_iterator_c9d6, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            __list_iterator_c9d6::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __list_iterator_c9d6::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_bd01(__i: *mut __list_iterator_f661, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            __list_iterator_f661::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __list_iterator_f661::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_fd15(__i: *mut __tree_const_iterator_i32_50d3, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            __tree_const_iterator_i32_50d3::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __tree_const_iterator_i32_50d3::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_3416(__i: *mut __tree_const_iterator_6732, mut __n: isize, p3: bidirectional_iterator_tag) {
    if __n >= 0 {
        while __n > 0 {
            __tree_const_iterator_6732::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __tree_const_iterator_6732::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_7715(
    __i: *mut __tree_const_iterator_usize_1501,
    mut __n: isize,
    p3: bidirectional_iterator_tag,
) {
    if __n >= 0 {
        while __n > 0 {
            __tree_const_iterator_usize_1501::op_inc(__i);
            __n = __n.wrapping_sub(1);
        }
    } else {
        while __n < 0 {
            __tree_const_iterator_usize_1501::op_dec(__i);
            __n = __n.wrapping_add(1);
        }
    }
}

#[inline]
pub unsafe fn __advance_const_ValueType_ptr(__i: *mut *const ValueType, __n: isize, p3: random_access_iterator_tag) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_i32_ptr_ptr(__i: *mut *mut *mut i32, __n: isize, p3: random_access_iterator_tag) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_i32_ptr(__i: *mut *mut i32, __n: isize, p3: random_access_iterator_tag) {
    *__i = (*__i).offset(__n);
}

#[inline]
pub unsafe fn __advance_32e8(__i: *mut __wrap_iter_const_CopyableAny_ptr, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_const_CopyableAny_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_e4af(
    __i: *mut __wrap_iter_const_DictionaryEntry_string_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_const_DictionaryEntry_string_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_752d(__i: *mut __wrap_iter_761e, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_761e::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_9212(__i: *mut __wrap_iter_37a1, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_37a1::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_6e4d(__i: *mut __wrap_iter_85cb, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_85cb::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_29cc(
    __i: *mut __wrap_iter_const_StateTransition_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_const_StateTransition_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_const_i16_ptr(
    __i: *mut __wrap_iter_const_i16_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_const_i16_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_84ad(__i: *mut __wrap_iter_fb81, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_fb81::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_const_FieldType_ptr(
    __i: *mut __wrap_iter_const_FieldType_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_const_FieldType_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_const_ValType_ptr(
    __i: *mut __wrap_iter_const_ValType_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_const_ValType_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_Edge_ptr(
    __i: *mut __wrap_iter_Edge_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_Edge_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_ASTNode_ptr(
    __i: *mut __wrap_iter_ASTNode_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_ASTNode_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_raw_view_ptr(
    __i: *mut __wrap_iter_raw_view_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_raw_view_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_pair_usize_i32_ptr(
    __i: *mut __wrap_iter_pair_usize_i32_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_pair_usize_i32_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_u16_ptr(
    __i: *mut __Cr___wrap_iter_u16_ptr_d44c5,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __Cr___wrap_iter_u16_ptr_d44c5::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_af21(__i: *mut __wrap_iter_Handle_FixedArray_ptr, __n: isize, p3: random_access_iterator_tag) {
    __wrap_iter_Handle_FixedArray_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn advance_a75f(__i: *mut *const ValueType, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_const_ValueType_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_i32_ptr_ptr_isize_isize_0(__i: *mut *mut *mut i32, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_i32_ptr_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_i32_ptr_isize_isize_0(__i: *mut *mut i32, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_i32_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_18e0(__i: *mut __list_iterator_CopyableAny_void_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_e3ab(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_5d90(__i: *mut __list_iterator_ElementOfImplCorpusType_void_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_af5c(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_f11f(__i: *mut __list_iterator_i32_void_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___list_iterator_i32_void_ptr(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_0d28(__i: *mut __list_iterator_tuple_i8_void_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_c164(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_c588(__i: *mut __list_iterator_e52d, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_9906(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_3914(__i: *mut __list_iterator_199d, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_fd14(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_fdd7(__i: *mut __list_iterator_cbf7, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_a40f(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_e60f(__i: *mut __list_iterator_fa09, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_dcac(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_dd8d(__i: *mut __list_iterator_0a15, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_ed0b(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_f54b(__i: *mut __list_iterator_2401, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_2b76(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_f5a5(__i: *mut __list_iterator_8479, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_b6c0(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_eae4(__i: *mut __list_iterator_47e2, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_c936(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_4302(__i: *mut __list_iterator_c9d6, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_9db7(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_8ef3(__i: *mut __list_iterator_f661, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_bd01(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_d9aa(__i: *mut __tree_const_iterator_i32_50d3, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_fd15(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_ffd5(__i: *mut __tree_const_iterator_6732, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_3416(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_88c6(__i: *mut __tree_const_iterator_usize_1501, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_7715(__i, n, rt::zeroed!(bidirectional_iterator_tag));
}

#[inline]
pub unsafe fn advance_e97e(__i: *mut __wrap_iter_const_CopyableAny_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_32e8(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_25c7(__i: *mut __wrap_iter_const_DictionaryEntry_string_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_e4af(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_adc4(__i: *mut __wrap_iter_761e, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_752d(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_a39c(__i: *mut __wrap_iter_37a1, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_9212(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_8fd3(__i: *mut __wrap_iter_85cb, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_6e4d(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_5b82(__i: *mut __wrap_iter_const_StateTransition_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_29cc(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_256c(__i: *mut __wrap_iter_const_i16_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_const_i16_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_664b(__i: *mut __wrap_iter_fb81, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_84ad(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_ff8c(__i: *mut __wrap_iter_const_FieldType_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_const_FieldType_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_6e7f(__i: *mut __wrap_iter_const_ValType_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_const_ValType_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_36d9(__i: *mut __wrap_iter_Edge_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_Edge_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_2eb4(__i: *mut __wrap_iter_ASTNode_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_ASTNode_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_a526(__i: *mut __wrap_iter_raw_view_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_raw_view_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_98cd(__i: *mut __wrap_iter_pair_usize_i32_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_pair_usize_i32_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_a157(__i: *mut __Cr___wrap_iter_u16_ptr_d44c5, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_u16_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_5639(__i: *mut __wrap_iter_Handle_FixedArray_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance_af21(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_Iterator__i32_i32_0(__i: *mut ThreadedListBase_fd94_Iterator_, __orig_n: i32) {
    let n = __convert_to_integral(__orig_n) as isize;
    rt::check!(n >= 0, __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"advance.h:69: libc++ Hardening assertion __has_bidirectional_iterator_category<_InputIter>::value || __n >= 0 failed: std::advance: Can only pass a negative `n` with a bidirectional_iterator.\n".as_ptr()));
    __advance_Iterator_(
        __i,
        n,
        *(&mut rt::zeroed!(forward_iterator_tag) as *mut forward_iterator_tag as *mut input_iterator_tag),
    );
}
