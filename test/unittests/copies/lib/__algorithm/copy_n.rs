//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_n.h

use crate::src::copies::lib::__algorithm::copy::{__copy_const_i32_ptr_f309, __copy_i32_ptr_i32_ptr_i32_ptr};
use crate::src::copies::lib::__algorithm::copy_n::__copy_n_e1c7;
use crate::src::copies::lib::__algorithm::in_out_result::{
    __in_out_result_const_i32_ptr_i32_ptr, __in_out_result_i32_ptr_i32_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{__Cr___wrap_iter_const_u16_ptr_b8fd7, __wrap_iter_const_i32_ptr};
use crate::src::handles::handles::Handle_FixedArray;
use crate::test_::unittests::copies::lib::__algorithm::copy::{
    __copy_1a3d, __copy_2d9a, __copy_44a8, __copy_525d, __copy_6d41, __copy_7f7c, __copy_85d3,
    __copy_IndexValue_ptr_3297, __copy_IndexValue_ptr_b05d, __copy_a6ed, __copy_b623, __copy_cce6,
    __copy_const_Edge_ptr_55f2, __copy_d04e, __copy_db15, __copy_e32d,
};
use crate::test_::unittests::copies::lib::__algorithm::in_out_result::{
    __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_c2baa, __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_dd3d9,
    __in_out_result_1f23, __in_out_result_2c3e, __in_out_result_33ea, __in_out_result_3bab, __in_out_result_47f3,
    __in_out_result_48cd, __in_out_result_52a0, __in_out_result___wrap_iter_Edge_ptr_Edge_ptr, __in_out_result_a911,
    __in_out_result_b103, __in_out_result_const_ASTNode_ptr_ASTNode_ptr, __in_out_result_const_Edge_ptr_Edge_ptr,
    __in_out_result_e89a, __in_out_result_f9dd,
};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_37a1, __wrap_iter_761e, __wrap_iter_85cb, __wrap_iter_Edge_ptr, __wrap_iter_Handle_FixedArray_ptr,
    __wrap_iter_const_CopyableAny_ptr, __wrap_iter_const_DictionaryEntry_string_ptr, __wrap_iter_const_FieldType_ptr,
    __wrap_iter_const_ValType_ptr, __wrap_iter_const_i16_ptr,
};
use crate::test_::unittests::wasm::type_canonicalization_fuzztest::{FieldType, ValType};
use crate::third_party::fuzztest::src::fuzztest::internal::any::CopyableAny;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_grammar_impl::ASTNode;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::regexp_dfa::RegexpDFA_Edge;
use crate::third_party::fuzztest::src::fuzztest::internal::table_of_recent_compares::{
    DictionaryEntry_string, DictionaryEntry_vector_i32, DictionaryEntry_vector_u16, DictionaryEntry_vector_u8,
};
use crate::third_party::re2::src::re2::sparse_array::{SparseArray_Thread_ptr_IndexValue, SparseArray_i32_IndexValue};

#[inline]
pub unsafe fn __copy_n_145b(
    __first: *const RegexpDFA_Edge,
    __n: isize,
    __result: *mut RegexpDFA_Edge,
) -> __in_out_result_const_Edge_ptr_Edge_ptr {
    if __n <= 0 {
        return __in_out_result_const_Edge_ptr_Edge_ptr { __in_: __first, __out_: __result };
    }
    __copy_const_Edge_ptr_55f2(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_93af(
    __first: *const ASTNode,
    __n: isize,
    __result: *mut ASTNode,
) -> __in_out_result_const_ASTNode_ptr_ASTNode_ptr {
    if __n <= 0 {
        return __in_out_result_const_ASTNode_ptr_ASTNode_ptr { __in_: __first, __out_: __result };
    }
    __copy_d04e(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_d636(
    __first: *const i32,
    __n: isize,
    __result: *mut i32,
) -> __in_out_result_const_i32_ptr_i32_ptr {
    if __n <= 0 {
        return __in_out_result_const_i32_ptr_i32_ptr { __in_: __first, __out_: __result };
    }
    __copy_const_i32_ptr_f309(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_124f(__first: *mut i32, __n: isize, __result: *mut i32) -> __in_out_result_i32_ptr_i32_ptr {
    if __n <= 0 {
        return __in_out_result_i32_ptr_i32_ptr { __in_: __first, __out_: __result };
    }
    __copy_i32_ptr_i32_ptr_i32_ptr(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_73fc(
    __first: *mut SparseArray_i32_IndexValue,
    __n: isize,
    __result: *mut SparseArray_i32_IndexValue,
) -> __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_dd3d9 {
    if __n <= 0 {
        return __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_dd3d9 { __in_: __first, __out_: __result };
    }
    __copy_IndexValue_ptr_b05d(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_4bac(
    __first: *mut SparseArray_Thread_ptr_IndexValue,
    __n: isize,
    __result: *mut SparseArray_Thread_ptr_IndexValue,
) -> __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_c2baa {
    if __n <= 0 {
        return __Cr___in_out_result_IndexValue_ptr_IndexValue_ptr_c2baa { __in_: __first, __out_: __result };
    }
    __copy_IndexValue_ptr_3297(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_cd0a(
    __first: __wrap_iter_const_CopyableAny_ptr,
    __n: isize,
    __result: *mut CopyableAny,
) -> __in_out_result_47f3 {
    if __n <= 0 {
        return __in_out_result_47f3 { __in_: __first, __out_: __result };
    }
    __copy_e32d(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_47c3(
    __first: __wrap_iter_const_DictionaryEntry_string_ptr,
    __n: isize,
    __result: *mut DictionaryEntry_string,
) -> __in_out_result_52a0 {
    if __n <= 0 {
        return __in_out_result_52a0 { __in_: __first, __out_: __result };
    }
    __copy_85d3(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_1634(
    __first: __wrap_iter_761e,
    __n: isize,
    __result: *mut DictionaryEntry_vector_i32,
) -> __in_out_result_f9dd {
    if __n <= 0 {
        return __in_out_result_f9dd { __in_: __first, __out_: __result };
    }
    __copy_a6ed(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_7b1a(
    __first: __wrap_iter_37a1,
    __n: isize,
    __result: *mut DictionaryEntry_vector_u8,
) -> __in_out_result_2c3e {
    if __n <= 0 {
        return __in_out_result_2c3e { __in_: __first, __out_: __result };
    }
    __copy_db15(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_33d9(
    __first: __wrap_iter_85cb,
    __n: isize,
    __result: *mut DictionaryEntry_vector_u16,
) -> __in_out_result_a911 {
    if __n <= 0 {
        return __in_out_result_a911 { __in_: __first, __out_: __result };
    }
    __copy_1a3d(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_e011(
    __first: __wrap_iter_const_i32_ptr,
    __n: isize,
    __result: *mut i32,
) -> __in_out_result_e89a {
    if __n <= 0 {
        return __in_out_result_e89a { __in_: __first, __out_: __result };
    }
    __copy_525d(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_812d(
    __first: __wrap_iter_const_i16_ptr,
    __n: isize,
    __result: *mut i16,
) -> __in_out_result_b103 {
    if __n <= 0 {
        return __in_out_result_b103 { __in_: __first, __out_: __result };
    }
    __copy_2d9a(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_dfae(
    __first: __Cr___wrap_iter_const_u16_ptr_b8fd7,
    __n: isize,
    __result: *mut u16,
) -> __in_out_result_3bab {
    if __n <= 0 {
        return __in_out_result_3bab { __in_: __first, __out_: __result };
    }
    __copy_7f7c(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_def5(
    __first: __wrap_iter_const_FieldType_ptr,
    __n: isize,
    __result: *mut FieldType,
) -> __in_out_result_48cd {
    if __n <= 0 {
        return __in_out_result_48cd { __in_: __first, __out_: __result };
    }
    __copy_6d41(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_e7b1(
    __first: __wrap_iter_const_ValType_ptr,
    __n: isize,
    __result: *mut ValType,
) -> __in_out_result_33ea {
    if __n <= 0 {
        return __in_out_result_33ea { __in_: __first, __out_: __result };
    }
    __copy_cce6(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_c3a0(
    __first: __wrap_iter_Edge_ptr,
    __n: isize,
    __result: *mut RegexpDFA_Edge,
) -> __in_out_result___wrap_iter_Edge_ptr_Edge_ptr {
    if __n <= 0 {
        return __in_out_result___wrap_iter_Edge_ptr_Edge_ptr { __in_: __first, __out_: __result };
    }
    __copy_b623(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_1f6b(
    __first: __wrap_iter_Handle_FixedArray_ptr,
    __n: isize,
    __result: *mut Handle_FixedArray,
) -> __in_out_result_1f23 {
    if __n <= 0 {
        return __in_out_result_1f23 { __in_: __first, __out_: __result };
    }
    __copy_44a8(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn copy_n_const_u16_ptr_i32_u16_ptr_0(__first: *const u16, __n: i32, __result: *mut u16) -> *mut u16 {
    let converted = __n;
    __copy_n_e1c7(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_i32_ptr_i32_i32_ptr_0(__first: *mut i32, __n: i32, __result: *mut i32) -> *mut i32 {
    let converted = __n;
    __copy_n_124f(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_IndexValue_ptr_1033(
    __first: *mut SparseArray_i32_IndexValue,
    __n: i32,
    __result: *mut SparseArray_i32_IndexValue,
) -> *mut SparseArray_i32_IndexValue {
    let converted = __n;
    __copy_n_73fc(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_IndexValue_ptr_27a8(
    __first: *mut SparseArray_Thread_ptr_IndexValue,
    __n: i32,
    __result: *mut SparseArray_Thread_ptr_IndexValue,
) -> *mut SparseArray_Thread_ptr_IndexValue {
    let converted = __n;
    __copy_n_4bac(__first, converted as isize, __result).__out_
}
