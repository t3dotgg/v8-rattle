//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_n.h

use crate::lib::__algorithm::in_out_result::__in_out_result_const_string_ptr_string_ptr;
use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::lib::string::string;
use crate::src::torque::ast::{ClassFieldExpression, ConditionalAnnotation, Declaration};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__algorithm::copy::{
    __copy_1670, __copy_1915, __copy_5d47, __copy_6102, __copy_638c, __copy_6fed, __copy_7021, __copy_729f,
    __copy_7c84, __copy_a67b, __copy_bdd7, __copy_c4f8, __copy_const_string_ptr_b06e, __copy_fa9f,
};
use crate::src::torque::copies::lib::__algorithm::in_out_result::{
    __in_out_result_0b41, __in_out_result_1878, __in_out_result_269e, __in_out_result_2bd6, __in_out_result_39a3,
    __in_out_result_3c2d, __in_out_result_4f6a, __in_out_result_5d65, __in_out_result_738f, __in_out_result_9bb8,
    __in_out_result_const_SourceId_ptr_SourceId_ptr, __in_out_result_const_Type_ptr_ptr_Type_ptr_ptr,
    __in_out_result_ff85,
};
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Declaration_ptr_ptr, __wrap_iter_Instruction_ptr, __wrap_iter_TypeChecker_ptr,
    __wrap_iter_VisitResult_ptr, __wrap_iter_const_Field_ptr,
};
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::{Field, Type, TypeChecker, VisitResult};

#[inline]
pub unsafe fn __copy_n_52ce(
    __first: *const string,
    __n: isize,
    __result: *mut string,
) -> __in_out_result_const_string_ptr_string_ptr {
    if __n <= 0 {
        return __in_out_result_const_string_ptr_string_ptr { __in_: __first, __out_: __result };
    }
    __copy_const_string_ptr_b06e(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_d3fc(
    __first: *const ClassFieldExpression,
    __n: isize,
    __result: *mut ClassFieldExpression,
) -> __in_out_result_269e {
    if __n <= 0 {
        return __in_out_result_269e { __in_: __first, __out_: __result };
    }
    __copy_c4f8(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_8720(
    __first: *const ConditionalAnnotation,
    __n: isize,
    __result: *mut ConditionalAnnotation,
) -> __in_out_result_2bd6 {
    if __n <= 0 {
        return __in_out_result_2bd6 { __in_: __first, __out_: __result };
    }
    __copy_fa9f(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_a9a4(
    __first: *const DefinitionLocation,
    __n: isize,
    __result: *mut DefinitionLocation,
) -> __in_out_result_738f {
    if __n <= 0 {
        return __in_out_result_738f { __in_: __first, __out_: __result };
    }
    __copy_6fed(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_69e6(
    __first: *const SourceId,
    __n: isize,
    __result: *mut SourceId,
) -> __in_out_result_const_SourceId_ptr_SourceId_ptr {
    if __n <= 0 {
        return __in_out_result_const_SourceId_ptr_SourceId_ptr { __in_: __first, __out_: __result };
    }
    __copy_729f(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_27c5(
    __first: *const *const Type,
    __n: isize,
    __result: *mut *const Type,
) -> __in_out_result_const_Type_ptr_ptr_Type_ptr_ptr {
    if __n <= 0 {
        return __in_out_result_const_Type_ptr_ptr_Type_ptr_ptr { __in_: __first, __out_: __result };
    }
    __copy_5d47(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_2ded(
    __first: __wrap_iter_const_Field_ptr,
    __n: isize,
    __result: *mut Field,
) -> __in_out_result_39a3 {
    if __n <= 0 {
        return __in_out_result_39a3 { __in_: __first, __out_: __result };
    }
    __copy_638c(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_a2f6(
    __first: __wrap_iter_Declaration_ptr_ptr,
    __n: isize,
    __result: *mut *mut Declaration,
) -> __in_out_result_5d65 {
    if __n <= 0 {
        return __in_out_result_5d65 { __in_: __first, __out_: __result };
    }
    __copy_bdd7(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_eb1e(
    __first: __wrap_iter_Instruction_ptr,
    __n: isize,
    __result: *mut Instruction,
) -> __in_out_result_3c2d {
    if __n <= 0 {
        return __in_out_result_3c2d { __in_: __first, __out_: __result };
    }
    __copy_1670(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_06d9(
    __first: __wrap_iter_TypeChecker_ptr,
    __n: isize,
    __result: *mut TypeChecker,
) -> __in_out_result_1878 {
    if __n <= 0 {
        return __in_out_result_1878 { __in_: __first, __out_: __result };
    }
    __copy_7c84(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_ecfc(
    __first: __wrap_iter_VisitResult_ptr,
    __n: isize,
    __result: *mut VisitResult,
) -> __in_out_result_0b41 {
    if __n <= 0 {
        return __in_out_result_0b41 { __in_: __first, __out_: __result };
    }
    __copy_6102(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_5c6f(
    __first: reverse_iterator___wrap_iter_string_ptr,
    __n: isize,
    __result: *mut string,
) -> __in_out_result_9bb8 {
    if __n <= 0 {
        return __in_out_result_9bb8 { __in_: __first, __out_: __result };
    }
    __copy_1915(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_268b(__first: *const *mut Block, __n: isize, __result: *mut *mut Block) -> __in_out_result_ff85 {
    if __n <= 0 {
        return __in_out_result_ff85 { __in_: __first, __out_: __result };
    }
    __copy_7021(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_3460(
    __first: *const *mut Declaration,
    __n: isize,
    __result: *mut *mut Declaration,
) -> __in_out_result_4f6a {
    if __n <= 0 {
        return __in_out_result_4f6a { __in_: __first, __out_: __result };
    }
    __copy_a67b(__first, __first.offset(__n), __result)
}
