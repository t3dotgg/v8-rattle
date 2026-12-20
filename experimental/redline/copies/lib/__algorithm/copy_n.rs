//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_n.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::__algorithm::copy::{
    __copy_018e, __copy_1837, __copy_242c, __copy_280e, __copy_326e, __copy_35b2, __copy_399b, __copy_3d79,
    __copy_3ee4, __copy_4166, __copy_41ee, __copy_42a3, __copy_5aae, __copy_6847, __copy_68e0, __copy_74a2,
    __copy_9a3a, __copy_a80d, __copy_a975, __copy_aaaa, __copy_aab0, __copy_bc14, __copy_be43,
    __copy_const_JsType_ptr_42b3, __copy_d60c, __copy_d8ed, __copy_daea, __copy_e38b, __copy_e536, __copy_f27e,
    __copy_fc95,
};
use crate::experimental::redline::copies::lib::__algorithm::in_out_result::{
    __in_out_result_0e41, __in_out_result_1cd5, __in_out_result_1dc5, __in_out_result_2325, __in_out_result_2bee,
    __in_out_result_2c53, __in_out_result_3233, __in_out_result_34ed, __in_out_result_38b1, __in_out_result_3967,
    __in_out_result_3dba, __in_out_result_47da, __in_out_result_48ea, __in_out_result_5458, __in_out_result_599b,
    __in_out_result_5c8e, __in_out_result_6ca4, __in_out_result_8004, __in_out_result_80e8, __in_out_result_95f1,
    __in_out_result___wrap_iter_u32_ptr_u32_ptr, __in_out_result_b0df, __in_out_result_baad, __in_out_result_c212,
    __in_out_result_c96b, __in_out_result_const_JsType_ptr_JsType_ptr, __in_out_result_const_Variable_ptr_Variable_ptr,
    __in_out_result_e960, __in_out_result_eda2, __in_out_result_f59a, __in_out_result_f8e2,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Expression_ptr_ptr, __wrap_iter_JsType_ptr, __wrap_iter_Node_ptr_ptr, __wrap_iter_Statement_ptr_ptr,
    __wrap_iter_SwitchCase_ptr_ptr, __wrap_iter_VariableDeclarator_ptr_ptr, __wrap_iter_WasmType_ptr,
    __wrap_iter_const_Statement_ptr_ptr,
};
use crate::experimental::redline::copies::lib::__utility::pair::{pair_string_JsonValue, pair_string_view_i32};
use crate::experimental::redline::core_::builder::{JsType, PrivateName, Variable};
use crate::experimental::redline::core_::environment::{BuiltinFunction, BuiltinGlobal, BuiltinType, NativeFunction};
use crate::experimental::redline::engine::stages::CaptureTrigger;
use crate::experimental::redline::fast::ast::{Expression, Node, Statement, SwitchCase, VariableDeclarator};
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::generators::wasm_module::WasmType;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_string_ptr, __wrap_iter_string_ptr};
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__algorithm::copy::{__copy_const_f64_ptr_bb51, __copy_const_u32_ptr_f6dd};
use crate::src::copies::lib::__algorithm::in_out_result::{
    __in_out_result_const_f64_ptr_f64_ptr, __in_out_result_const_u32_ptr_u32_ptr,
};
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_string_view_ptr, __wrap_iter_u32_ptr};
use crate::src::copies::lib::__utility::pair::{pair_string_view_string_view, pair_u32_u32};

#[inline]
pub unsafe fn __copy_n_8b9e(
    __first: *const f64,
    __n: isize,
    __result: *mut f64,
) -> __in_out_result_const_f64_ptr_f64_ptr {
    if __n <= 0 {
        return __in_out_result_const_f64_ptr_f64_ptr { __in_: __first, __out_: __result };
    }
    __copy_const_f64_ptr_bb51(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_d95e(
    __first: *const BuiltinFunction,
    __n: isize,
    __result: *mut BuiltinFunction,
) -> __in_out_result_38b1 {
    if __n <= 0 {
        return __in_out_result_38b1 { __in_: __first, __out_: __result };
    }
    __copy_e536(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_cc4d(
    __first: *const BuiltinGlobal,
    __n: isize,
    __result: *mut BuiltinGlobal,
) -> __in_out_result_599b {
    if __n <= 0 {
        return __in_out_result_599b { __in_: __first, __out_: __result };
    }
    __copy_9a3a(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_cd1c(
    __first: *const BuiltinType,
    __n: isize,
    __result: *mut BuiltinType,
) -> __in_out_result_c212 {
    if __n <= 0 {
        return __in_out_result_c212 { __in_: __first, __out_: __result };
    }
    __copy_e38b(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_63e7(
    __first: *const CaptureTrigger,
    __n: isize,
    __result: *mut CaptureTrigger,
) -> __in_out_result_3dba {
    if __n <= 0 {
        return __in_out_result_3dba { __in_: __first, __out_: __result };
    }
    __copy_a975(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_e185(
    __first: *const JsType,
    __n: isize,
    __result: *mut JsType,
) -> __in_out_result_const_JsType_ptr_JsType_ptr {
    if __n <= 0 {
        return __in_out_result_const_JsType_ptr_JsType_ptr { __in_: __first, __out_: __result };
    }
    __copy_const_JsType_ptr_42b3(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_03b5(__first: *const JsonValue, __n: isize, __result: *mut JsonValue) -> __in_out_result_1dc5 {
    if __n <= 0 {
        return __in_out_result_1dc5 { __in_: __first, __out_: __result };
    }
    __copy_a80d(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_2e84(
    __first: *const NativeFunction,
    __n: isize,
    __result: *mut NativeFunction,
) -> __in_out_result_47da {
    if __n <= 0 {
        return __in_out_result_47da { __in_: __first, __out_: __result };
    }
    __copy_be43(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_1cb9(
    __first: *const PrivateName,
    __n: isize,
    __result: *mut PrivateName,
) -> __in_out_result_baad {
    if __n <= 0 {
        return __in_out_result_baad { __in_: __first, __out_: __result };
    }
    __copy_6847(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_1364(
    __first: *const Variable,
    __n: isize,
    __result: *mut Variable,
) -> __in_out_result_const_Variable_ptr_Variable_ptr {
    if __n <= 0 {
        return __in_out_result_const_Variable_ptr_Variable_ptr { __in_: __first, __out_: __result };
    }
    __copy_aab0(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_ac96(
    __first: *const pair_string_JsonValue,
    __n: isize,
    __result: *mut pair_string_JsonValue,
) -> __in_out_result_2bee {
    if __n <= 0 {
        return __in_out_result_2bee { __in_: __first, __out_: __result };
    }
    __copy_aaaa(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_1da7(
    __first: *const pair_string_string,
    __n: isize,
    __result: *mut pair_string_string,
) -> __in_out_result_1cd5 {
    if __n <= 0 {
        return __in_out_result_1cd5 { __in_: __first, __out_: __result };
    }
    __copy_018e(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_4c14(
    __first: *const pair_string_view_i32,
    __n: isize,
    __result: *mut pair_string_view_i32,
) -> __in_out_result_5458 {
    if __n <= 0 {
        return __in_out_result_5458 { __in_: __first, __out_: __result };
    }
    __copy_35b2(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_3ca1(
    __first: *const pair_string_view_string_view,
    __n: isize,
    __result: *mut pair_string_view_string_view,
) -> __in_out_result_f59a {
    if __n <= 0 {
        return __in_out_result_f59a { __in_: __first, __out_: __result };
    }
    __copy_280e(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_e7c9(
    __first: *const pair_u32_u32,
    __n: isize,
    __result: *mut pair_u32_u32,
) -> __in_out_result_6ca4 {
    if __n <= 0 {
        return __in_out_result_6ca4 { __in_: __first, __out_: __result };
    }
    __copy_1837(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_9295(
    __first: *const string_view,
    __n: isize,
    __result: *mut string_view,
) -> __in_out_result_2325 {
    if __n <= 0 {
        return __in_out_result_2325 { __in_: __first, __out_: __result };
    }
    __copy_4166(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_ac8f(
    __first: *const u32,
    __n: isize,
    __result: *mut u32,
) -> __in_out_result_const_u32_ptr_u32_ptr {
    if __n <= 0 {
        return __in_out_result_const_u32_ptr_u32_ptr { __in_: __first, __out_: __result };
    }
    __copy_const_u32_ptr_f6dd(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_bee7(
    __first: *const *mut FakeComponent,
    __n: isize,
    __result: *mut *mut FakeComponent,
) -> __in_out_result_48ea {
    if __n <= 0 {
        return __in_out_result_48ea { __in_: __first, __out_: __result };
    }
    __copy_74a2(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_1567(
    __first: *const *mut Generator,
    __n: isize,
    __result: *mut *mut Generator,
) -> __in_out_result_3967 {
    if __n <= 0 {
        return __in_out_result_3967 { __in_: __first, __out_: __result };
    }
    __copy_42a3(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_4cad(
    __first: *const *mut Mutator,
    __n: isize,
    __result: *mut *mut Mutator,
) -> __in_out_result_b0df {
    if __n <= 0 {
        return __in_out_result_b0df { __in_: __first, __out_: __result };
    }
    __copy_326e(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_a56c(
    __first: *const *mut Expression,
    __n: isize,
    __result: *mut *mut Expression,
) -> __in_out_result_2c53 {
    if __n <= 0 {
        return __in_out_result_2c53 { __in_: __first, __out_: __result };
    }
    __copy_3d79(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_7731(
    __first: __wrap_iter_const_string_ptr,
    __n: isize,
    __result: *mut string,
) -> __in_out_result_8004 {
    if __n <= 0 {
        return __in_out_result_8004 { __in_: __first, __out_: __result };
    }
    __copy_d8ed(__first, __first.__Cr_op_add_isize_const_d7750(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_88a3(
    __first: __wrap_iter_const_string_view_ptr,
    __n: isize,
    __result: *mut string,
) -> __in_out_result_eda2 {
    if __n <= 0 {
        return __in_out_result_eda2 { __in_: __first, __out_: __result };
    }
    __copy_41ee(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_e39d(
    __first: __wrap_iter_JsType_ptr,
    __n: isize,
    __result: *mut JsType,
) -> __in_out_result_5c8e {
    if __n <= 0 {
        return __in_out_result_5c8e { __in_: __first, __out_: __result };
    }
    __copy_3ee4(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_3c4e(
    __first: __wrap_iter_WasmType_ptr,
    __n: isize,
    __result: *mut WasmType,
) -> __in_out_result_c96b {
    if __n <= 0 {
        return __in_out_result_c96b { __in_: __first, __out_: __result };
    }
    __copy_f27e(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_14e1(
    __first: __wrap_iter_Expression_ptr_ptr,
    __n: isize,
    __result: *mut *mut Expression,
) -> __in_out_result_e960 {
    if __n <= 0 {
        return __in_out_result_e960 { __in_: __first, __out_: __result };
    }
    __copy_bc14(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_d4e9(
    __first: __wrap_iter_Node_ptr_ptr,
    __n: isize,
    __result: *mut *mut Node,
) -> __in_out_result_f8e2 {
    if __n <= 0 {
        return __in_out_result_f8e2 { __in_: __first, __out_: __result };
    }
    __copy_fc95(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_9de7(
    __first: __wrap_iter_Statement_ptr_ptr,
    __n: isize,
    __result: *mut *mut Statement,
) -> __in_out_result_3233 {
    if __n <= 0 {
        return __in_out_result_3233 { __in_: __first, __out_: __result };
    }
    __copy_399b(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_bace(
    __first: __wrap_iter_const_Statement_ptr_ptr,
    __n: isize,
    __result: *mut *mut Statement,
) -> __in_out_result_80e8 {
    if __n <= 0 {
        return __in_out_result_80e8 { __in_: __first, __out_: __result };
    }
    __copy_daea(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_e98e(
    __first: __wrap_iter_SwitchCase_ptr_ptr,
    __n: isize,
    __result: *mut *mut SwitchCase,
) -> __in_out_result_34ed {
    if __n <= 0 {
        return __in_out_result_34ed { __in_: __first, __out_: __result };
    }
    __copy_242c(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_0672(
    __first: __wrap_iter_VariableDeclarator_ptr_ptr,
    __n: isize,
    __result: *mut *mut VariableDeclarator,
) -> __in_out_result_0e41 {
    if __n <= 0 {
        return __in_out_result_0e41 { __in_: __first, __out_: __result };
    }
    __copy_5aae(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_3d0b(
    __first: __wrap_iter_string_ptr,
    __n: isize,
    __result: *mut string,
) -> __in_out_result_95f1 {
    if __n <= 0 {
        return __in_out_result_95f1 { __in_: __first, __out_: __result };
    }
    __copy_68e0(__first, __first.__Cr_op_add_isize_const_20106(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_acc0(
    __first: __wrap_iter_u32_ptr,
    __n: isize,
    __result: *mut u32,
) -> __in_out_result___wrap_iter_u32_ptr_u32_ptr {
    if __n <= 0 {
        return __in_out_result___wrap_iter_u32_ptr_u32_ptr { __in_: __first, __out_: __result };
    }
    __copy_d60c(__first, __first.op_add(__n), __result)
}
