//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy.h

use crate::experimental::redline::base::json_parser::JsonValue;
use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::__algorithm::copy_move_common::{
    __copy_move_unwrap_iters___copy_impl_0506, __copy_move_unwrap_iters___copy_impl_071a,
    __copy_move_unwrap_iters___copy_impl_0a66, __copy_move_unwrap_iters___copy_impl_0b93,
    __copy_move_unwrap_iters___copy_impl_0f81, __copy_move_unwrap_iters___copy_impl_15db,
    __copy_move_unwrap_iters___copy_impl_19ea, __copy_move_unwrap_iters___copy_impl_215f,
    __copy_move_unwrap_iters___copy_impl_242c, __copy_move_unwrap_iters___copy_impl_2793,
    __copy_move_unwrap_iters___copy_impl_284d, __copy_move_unwrap_iters___copy_impl_3c81,
    __copy_move_unwrap_iters___copy_impl_40a8, __copy_move_unwrap_iters___copy_impl_40bf,
    __copy_move_unwrap_iters___copy_impl_5021, __copy_move_unwrap_iters___copy_impl_5174,
    __copy_move_unwrap_iters___copy_impl_5240, __copy_move_unwrap_iters___copy_impl_52ba,
    __copy_move_unwrap_iters___copy_impl_5aec, __copy_move_unwrap_iters___copy_impl_5d0c,
    __copy_move_unwrap_iters___copy_impl_5d11, __copy_move_unwrap_iters___copy_impl_5dbd,
    __copy_move_unwrap_iters___copy_impl_6cda, __copy_move_unwrap_iters___copy_impl_6ed9,
    __copy_move_unwrap_iters___copy_impl_6f25, __copy_move_unwrap_iters___copy_impl_6fbe,
    __copy_move_unwrap_iters___copy_impl_7a07, __copy_move_unwrap_iters___copy_impl_7b6a,
    __copy_move_unwrap_iters___copy_impl_7b93, __copy_move_unwrap_iters___copy_impl_7fc1,
    __copy_move_unwrap_iters___copy_impl_8200, __copy_move_unwrap_iters___copy_impl_8897,
    __copy_move_unwrap_iters___copy_impl_a119, __copy_move_unwrap_iters___copy_impl_a874,
    __copy_move_unwrap_iters___copy_impl_ab70, __copy_move_unwrap_iters___copy_impl_ac35,
    __copy_move_unwrap_iters___copy_impl_acc2, __copy_move_unwrap_iters___copy_impl_ad06,
    __copy_move_unwrap_iters___copy_impl_aedb, __copy_move_unwrap_iters___copy_impl_bc5c,
    __copy_move_unwrap_iters___copy_impl_bd23, __copy_move_unwrap_iters___copy_impl_c1b7,
    __copy_move_unwrap_iters___copy_impl_c2ba, __copy_move_unwrap_iters___copy_impl_d04c,
    __copy_move_unwrap_iters___copy_impl_d33a, __copy_move_unwrap_iters___copy_impl_db91,
    __copy_move_unwrap_iters___copy_impl_e054, __copy_move_unwrap_iters___copy_impl_e1ee,
    __copy_move_unwrap_iters___copy_impl_e663, __copy_move_unwrap_iters___copy_impl_e782,
    __copy_move_unwrap_iters___copy_impl_eba9, __copy_move_unwrap_iters___copy_impl_ef42,
    __copy_move_unwrap_iters___copy_impl_f726, __copy_move_unwrap_iters___copy_impl_f8b7, __copy_trivial_impl_29ac,
    __copy_trivial_impl_3244, __copy_trivial_impl_4128, __copy_trivial_impl_4533, __copy_trivial_impl_4ba3,
    __copy_trivial_impl_6f0f, __copy_trivial_impl_73ab, __copy_trivial_impl_83eb, __copy_trivial_impl_841a,
    __copy_trivial_impl_8b21, __copy_trivial_impl_Expression_ptr_Expression_ptr, __copy_trivial_impl_JsType_JsType,
    __copy_trivial_impl_Node_ptr_Node_ptr, __copy_trivial_impl_Statement_ptr_Statement_ptr,
    __copy_trivial_impl_SwitchCase_ptr_SwitchCase_ptr, __copy_trivial_impl_WasmType_WasmType, __copy_trivial_impl_ce41,
    __copy_trivial_impl_const_ApiGenerator_ApiGenerator, __copy_trivial_impl_const_ArgSpec_ArgSpec,
    __copy_trivial_impl_const_JsType_JsType, __copy_trivial_impl_const_KnownKey_KnownKey,
    __copy_trivial_impl_const_Mutator_ptr_Mutator_ptr, __copy_trivial_impl_const_Node_ptr_Node_ptr,
    __copy_trivial_impl_const_OptionKey_OptionKey, __copy_trivial_impl_const_ParamSpec_ParamSpec,
    __copy_trivial_impl_const_Param_Param, __copy_trivial_impl_const_PrivateName_PrivateName,
    __copy_trivial_impl_const_Variable_Variable, __copy_trivial_impl_const_WasmType_WasmType,
    __copy_trivial_impl_const_string_view_string_view, __copy_trivial_impl_e8aa, __copy_trivial_impl_f62f,
};
use crate::experimental::redline::copies::lib::__algorithm::in_out_result::{
    __in_out_result_0e41, __in_out_result_1cd5, __in_out_result_1dc5, __in_out_result_2325, __in_out_result_23b6,
    __in_out_result_2a7f, __in_out_result_2bee, __in_out_result_2c53, __in_out_result_3233, __in_out_result_34ed,
    __in_out_result_3594, __in_out_result_38b1, __in_out_result_3967, __in_out_result_3dba, __in_out_result_44b9,
    __in_out_result_475a, __in_out_result_47da, __in_out_result_48ea, __in_out_result_4e10, __in_out_result_5458,
    __in_out_result_599b, __in_out_result_5c8e, __in_out_result_6ca4, __in_out_result_6ef6, __in_out_result_8004,
    __in_out_result_80e8, __in_out_result_95f1, __in_out_result_97b2, __in_out_result_9c18,
    __in_out_result_JsType_ptr_JsType_ptr, __in_out_result_Node_ptr_ptr_Node_ptr_ptr,
    __in_out_result_WasmType_ptr_WasmType_ptr, __in_out_result___wrap_iter_u32_ptr_u32_ptr, __in_out_result_b079,
    __in_out_result_b0df, __in_out_result_b42b, __in_out_result_baad, __in_out_result_bc79, __in_out_result_c212,
    __in_out_result_c96b, __in_out_result_const_ArgSpec_ptr_ArgSpec_ptr, __in_out_result_const_JsType_ptr_JsType_ptr,
    __in_out_result_const_KnownKey_ptr_KnownKey_ptr, __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr,
    __in_out_result_const_Param_ptr_Param_ptr, __in_out_result_const_Variable_ptr_Variable_ptr,
    __in_out_result_const_WasmType_ptr_WasmType_ptr, __in_out_result_const_string_view_ptr_string_ptr,
    __in_out_result_d36b, __in_out_result_e07f, __in_out_result_e960, __in_out_result_eda2, __in_out_result_f59a,
    __in_out_result_f8e2, __in_out_result_u32_ptr_bcd9,
};
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Expression_ptr_ptr, __wrap_iter_JsType_ptr, __wrap_iter_Node_ptr_ptr, __wrap_iter_Statement_ptr_ptr,
    __wrap_iter_SwitchCase_ptr_ptr, __wrap_iter_VariableDeclarator_ptr_ptr, __wrap_iter_WasmType_ptr,
    __wrap_iter_const_Statement_ptr_ptr,
};
use crate::experimental::redline::copies::lib::__utility::pair::{pair_string_JsonValue, pair_string_view_i32};
use crate::experimental::redline::core_::builder::{JsType, KnownKey, PrivateName, Variable};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{
    ArgSpec, BuiltinFunction, BuiltinGlobal, BuiltinType, NativeFunction, OptionKey,
};
use crate::experimental::redline::core_::selection::ParamSpec;
use crate::experimental::redline::engine::stages::CaptureTrigger;
use crate::experimental::redline::fast::ast::{
    Expression, Node, Statement, SwitchCase, TemplateElement, VariableDeclarator,
};
use crate::experimental::redline::generators::api_generators::{ApiGenerator, Param};
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::generators::shapes_generators::ShapesGenerator;
use crate::experimental::redline::generators::wasm_module::WasmType;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::lib::__algorithm::copy::__copy_impl;
use crate::lib::__algorithm::in_out_result::__in_out_result_string_ptr_string_ptr;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_string_ptr, __wrap_iter_string_ptr};
use crate::lib::__utility::pair::pair_string_string;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::copies::lib::__algorithm::copy_move_common::__copy_trivial_impl_u32_u32;
use crate::src::copies::lib::__algorithm::in_out_result::__in_out_result_u32_ptr_u32_ptr;
use crate::src::copies::lib::__iterator::back_insert_iterator::back_insert_iterator_vector_u32;
use crate::src::copies::lib::__iterator::wrap_iter::{__wrap_iter_const_string_view_ptr, __wrap_iter_u32_ptr};
use crate::src::copies::lib::__utility::pair::{pair_string_view_string_view, pair_u32_u32};

impl __copy_impl {
    #[inline]
    pub unsafe fn call_5230(
        self,
        mut __first: *const BuiltinGlobal,
        __last: *const BuiltinGlobal,
        mut __result: *mut BuiltinGlobal,
    ) -> __in_out_result_599b {
        while __first != __last {
            BuiltinGlobal::op_assign(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_599b { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_4330(
        self,
        mut __first: *const BuiltinType,
        __last: *const BuiltinType,
        mut __result: *mut BuiltinType,
    ) -> __in_out_result_c212 {
        while __first != __last {
            BuiltinType::op_assign(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_c212 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_d6bf(
        self,
        mut __first: *const JsonValue,
        __last: *const JsonValue,
        mut __result: *mut JsonValue,
    ) -> __in_out_result_1dc5 {
        while __first != __last {
            JsonValue::redline_op_assign_JsonValue_ref_4cc56(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_1dc5 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_2d7e(
        self,
        mut __first: *const pair_string_JsonValue,
        __last: *const pair_string_JsonValue,
        mut __result: *mut pair_string_JsonValue,
    ) -> __in_out_result_2bee {
        while __first != __last {
            pair_string_JsonValue::op_assign(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_2bee { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_e623(
        self,
        mut __first: *const pair_string_string,
        __last: *const pair_string_string,
        mut __result: *mut pair_string_string,
    ) -> __in_out_result_1cd5 {
        while __first != __last {
            pair_string_string::__Cr_op_assign_pair_string_string_ref_21d8c(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_1cd5 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_fa94(
        self,
        mut __first: *const pair_string_view_i32,
        __last: *const pair_string_view_i32,
        mut __result: *mut pair_string_view_i32,
    ) -> __in_out_result_5458 {
        while __first != __last {
            pair_string_view_i32::op_assign(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_5458 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_a0cf(
        self,
        mut __first: *const pair_string_view_string_view,
        __last: *const pair_string_view_string_view,
        mut __result: *mut pair_string_view_string_view,
    ) -> __in_out_result_f59a {
        while __first != __last {
            pair_string_view_string_view::op_assign(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_f59a { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_af94(
        self,
        mut __first: *const pair_u32_u32,
        __last: *const pair_u32_u32,
        mut __result: *mut pair_u32_u32,
    ) -> __in_out_result_6ca4 {
        while __first != __last {
            pair_u32_u32::__Cr_op_assign_pair_u32_u32_ref_49d35(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_6ca4 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_86b3(
        self,
        mut __first: *const string_view,
        __last: *const string_view,
        mut __result: *mut string,
    ) -> __in_out_result_const_string_view_ptr_string_ptr {
        while __first != __last {
            string::op_assign_string_view_0(__result, *__first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_const_string_view_ptr_string_ptr { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_string_ptr_3f00(
        self,
        mut __first: *mut string,
        __last: *mut string,
        mut __result: *mut string,
    ) -> __in_out_result_string_ptr_string_ptr {
        while __first != __last {
            string::__Cr_op_assign_string_ref_d0e05(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result_string_ptr_string_ptr { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_u32_ptr_u32_ptr_504d(
        self,
        mut __first: *mut u32,
        __last: *mut u32,
        mut __result: back_insert_iterator_vector_u32,
    ) -> __in_out_result_u32_ptr_bcd9 {
        while __first != __last {
            back_insert_iterator_vector_u32::op_assign(
                back_insert_iterator_vector_u32::op_deref(&raw mut __result),
                __first,
            );
            __first = __first.add(1);
        }
        __in_out_result_u32_ptr_bcd9 { __in_: __first, __out_: __result }
    }

    // At this point, the iterators have been unwrapped so any `contiguous_iterator` has been unwrapped to a pointer.
    #[inline]
    pub unsafe fn call_const_Param_Param_0(
        self,
        __first: *const Param,
        __last: *const Param,
        __result: *mut Param,
    ) -> __in_out_result_const_Param_ptr_Param_ptr {
        __copy_trivial_impl_const_Param_Param(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_3467(
        self,
        __first: *const ApiGenerator,
        __last: *const ApiGenerator,
        __result: *mut ApiGenerator,
    ) -> __in_out_result_3594 {
        __copy_trivial_impl_const_ApiGenerator_ApiGenerator(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_ArgSpec_ArgSpec_0(
        self,
        __first: *const ArgSpec,
        __last: *const ArgSpec,
        __result: *mut ArgSpec,
    ) -> __in_out_result_const_ArgSpec_ptr_ArgSpec_ptr {
        __copy_trivial_impl_const_ArgSpec_ArgSpec(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_f2f9(
        self,
        __first: *const BuiltinFunction,
        __last: *const BuiltinFunction,
        __result: *mut BuiltinFunction,
    ) -> __in_out_result_38b1 {
        __copy_trivial_impl_29ac(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ed10(
        self,
        __first: *const CaptureTrigger,
        __last: *const CaptureTrigger,
        __result: *mut CaptureTrigger,
    ) -> __in_out_result_3dba {
        __copy_trivial_impl_ce41(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_4964(
        self,
        __first: *const *const Component,
        __last: *const *const Component,
        __result: *mut *const Component,
    ) -> __in_out_result_9c18 {
        __copy_trivial_impl_4ba3(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_JsType_JsType_0(
        self,
        __first: *const JsType,
        __last: *const JsType,
        __result: *mut JsType,
    ) -> __in_out_result_const_JsType_ptr_JsType_ptr {
        __copy_trivial_impl_const_JsType_JsType(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_KnownKey_KnownKey_0(
        self,
        __first: *const KnownKey,
        __last: *const KnownKey,
        __result: *mut KnownKey,
    ) -> __in_out_result_const_KnownKey_ptr_KnownKey_ptr {
        __copy_trivial_impl_const_KnownKey_KnownKey(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_c7ae(
        self,
        __first: *const NativeFunction,
        __last: *const NativeFunction,
        __result: *mut NativeFunction,
    ) -> __in_out_result_47da {
        __copy_trivial_impl_4533(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_OptionKey_OptionKey_0(
        self,
        __first: *const OptionKey,
        __last: *const OptionKey,
        __result: *mut OptionKey,
    ) -> __in_out_result_b42b {
        __copy_trivial_impl_const_OptionKey_OptionKey(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_ParamSpec_ParamSpec_0(
        self,
        __first: *const ParamSpec,
        __last: *const ParamSpec,
        __result: *mut ParamSpec,
    ) -> __in_out_result_b079 {
        __copy_trivial_impl_const_ParamSpec_ParamSpec(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_PrivateName_PrivateName_0(
        self,
        __first: *const PrivateName,
        __last: *const PrivateName,
        __result: *mut PrivateName,
    ) -> __in_out_result_baad {
        __copy_trivial_impl_const_PrivateName_PrivateName(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_9283(
        self,
        __first: *const ShapesGenerator,
        __last: *const ShapesGenerator,
        __result: *mut ShapesGenerator,
    ) -> __in_out_result_6ef6 {
        __copy_trivial_impl_73ab(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_Variable_Variable_0(
        self,
        __first: *const Variable,
        __last: *const Variable,
        __result: *mut Variable,
    ) -> __in_out_result_const_Variable_ptr_Variable_ptr {
        __copy_trivial_impl_const_Variable_Variable(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_WasmType_WasmType_0(
        self,
        __first: *const WasmType,
        __last: *const WasmType,
        __result: *mut WasmType,
    ) -> __in_out_result_const_WasmType_ptr_WasmType_ptr {
        __copy_trivial_impl_const_WasmType_WasmType(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_string_view_string_view_0(
        self,
        __first: *const string_view,
        __last: *const string_view,
        __result: *mut string_view,
    ) -> __in_out_result_2325 {
        __copy_trivial_impl_const_string_view_string_view(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_2d52(
        self,
        __first: *const *mut FakeComponent,
        __last: *const *mut FakeComponent,
        __result: *mut *mut FakeComponent,
    ) -> __in_out_result_48ea {
        __copy_trivial_impl_f62f(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_b48c(
        self,
        __first: *const *mut Generator,
        __last: *const *mut Generator,
        __result: *mut *mut Generator,
    ) -> __in_out_result_3967 {
        __copy_trivial_impl_83eb(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_JsType_JsType_0(
        self,
        __first: *mut JsType,
        __last: *mut JsType,
        __result: *mut JsType,
    ) -> __in_out_result_JsType_ptr_JsType_ptr {
        __copy_trivial_impl_JsType_JsType(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_const_Mutator_ptr_Mutator_ptr_0(
        self,
        __first: *const *mut Mutator,
        __last: *const *mut Mutator,
        __result: *mut *mut Mutator,
    ) -> __in_out_result_b0df {
        __copy_trivial_impl_const_Mutator_ptr_Mutator_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_WasmType_WasmType_0(
        self,
        __first: *mut WasmType,
        __last: *mut WasmType,
        __result: *mut WasmType,
    ) -> __in_out_result_WasmType_ptr_WasmType_ptr {
        __copy_trivial_impl_WasmType_WasmType(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Expression_ptr_Expression_ptr_0(
        self,
        __first: *mut *mut Expression,
        __last: *mut *mut Expression,
        __result: *mut *mut Expression,
    ) -> __in_out_result_44b9 {
        __copy_trivial_impl_Expression_ptr_Expression_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_04df(
        self,
        __first: *const *mut Expression,
        __last: *const *mut Expression,
        __result: *mut *mut Expression,
    ) -> __in_out_result_2c53 {
        __copy_trivial_impl_841a(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_8f6a1(
        self,
        __first: *mut *mut Node,
        __last: *mut *mut Node,
        __result: *mut *mut Node,
    ) -> __in_out_result_Node_ptr_ptr_Node_ptr_ptr {
        __copy_trivial_impl_Node_ptr_Node_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn __Cr_call_const_Node_ptr_Node_ptr_0_Node_ptr_ptr_Node_ptr_ptr_Node_ptr_ptr_const_11_97eda(
        self,
        __first: *const *mut Node,
        __last: *const *mut Node,
        __result: *mut *mut Node,
    ) -> __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
        __copy_trivial_impl_const_Node_ptr_Node_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_Statement_ptr_Statement_ptr_0(
        self,
        __first: *mut *mut Statement,
        __last: *mut *mut Statement,
        __result: *mut *mut Statement,
    ) -> __in_out_result_97b2 {
        __copy_trivial_impl_Statement_ptr_Statement_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_b94e(
        self,
        __first: *const *mut Statement,
        __last: *const *mut Statement,
        __result: *mut *mut Statement,
    ) -> __in_out_result_e07f {
        __copy_trivial_impl_4128(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_SwitchCase_ptr_SwitchCase_ptr_0(
        self,
        __first: *mut *mut SwitchCase,
        __last: *mut *mut SwitchCase,
        __result: *mut *mut SwitchCase,
    ) -> __in_out_result_d36b {
        __copy_trivial_impl_SwitchCase_ptr_SwitchCase_ptr(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_7844(
        self,
        __first: *const *mut SwitchCase,
        __last: *const *mut SwitchCase,
        __result: *mut *mut SwitchCase,
    ) -> __in_out_result_23b6 {
        __copy_trivial_impl_3244(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_0183(
        self,
        __first: *const *mut TemplateElement,
        __last: *const *mut TemplateElement,
        __result: *mut *mut TemplateElement,
    ) -> __in_out_result_4e10 {
        __copy_trivial_impl_e8aa(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_ecb3(
        self,
        __first: *mut *mut VariableDeclarator,
        __last: *mut *mut VariableDeclarator,
        __result: *mut *mut VariableDeclarator,
    ) -> __in_out_result_2a7f {
        __copy_trivial_impl_6f0f(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_659f(
        self,
        __first: *const *mut VariableDeclarator,
        __last: *const *mut VariableDeclarator,
        __result: *mut *mut VariableDeclarator,
    ) -> __in_out_result_bc79 {
        __copy_trivial_impl_8b21(__first, __last, __result)
    }

    #[inline]
    pub unsafe fn call_u32_u32_0(
        self,
        __first: *mut u32,
        __last: *mut u32,
        __result: *mut u32,
    ) -> __in_out_result_u32_ptr_u32_ptr {
        __copy_trivial_impl_u32_u32(__first, __last, __result)
    }
}

#[inline]
pub unsafe fn __copy_const_Param_ptr_8be2(
    __first: *const Param,
    __last: *const Param,
    __result: *mut Param,
) -> __in_out_result_const_Param_ptr_Param_ptr {
    __copy_move_unwrap_iters___copy_impl_6f25(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_4258(
    __first: *const ApiGenerator,
    __last: *const ApiGenerator,
    __result: *mut ApiGenerator,
) -> __in_out_result_3594 {
    __copy_move_unwrap_iters___copy_impl_bd23(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_900b(
    __first: *const ArgSpec,
    __last: *const ArgSpec,
    __result: *mut ArgSpec,
) -> __in_out_result_const_ArgSpec_ptr_ArgSpec_ptr {
    __copy_move_unwrap_iters___copy_impl_5d11(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_e536(
    __first: *const BuiltinFunction,
    __last: *const BuiltinFunction,
    __result: *mut BuiltinFunction,
) -> __in_out_result_38b1 {
    __copy_move_unwrap_iters___copy_impl_0b93(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_9a3a(
    __first: *const BuiltinGlobal,
    __last: *const BuiltinGlobal,
    __result: *mut BuiltinGlobal,
) -> __in_out_result_599b {
    __copy_move_unwrap_iters___copy_impl_3c81(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_e38b(
    __first: *const BuiltinType,
    __last: *const BuiltinType,
    __result: *mut BuiltinType,
) -> __in_out_result_c212 {
    __copy_move_unwrap_iters___copy_impl_aedb(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_a975(
    __first: *const CaptureTrigger,
    __last: *const CaptureTrigger,
    __result: *mut CaptureTrigger,
) -> __in_out_result_3dba {
    __copy_move_unwrap_iters___copy_impl_8200(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_1647(
    __first: *const *const Component,
    __last: *const *const Component,
    __result: *mut *const Component,
) -> __in_out_result_9c18 {
    __copy_move_unwrap_iters___copy_impl_40a8(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_const_JsType_ptr_42b3(
    __first: *const JsType,
    __last: *const JsType,
    __result: *mut JsType,
) -> __in_out_result_const_JsType_ptr_JsType_ptr {
    __copy_move_unwrap_iters___copy_impl_2793(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_a80d(
    __first: *const JsonValue,
    __last: *const JsonValue,
    __result: *mut JsonValue,
) -> __in_out_result_1dc5 {
    __copy_move_unwrap_iters___copy_impl_acc2(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_21f7(
    __first: *const KnownKey,
    __last: *const KnownKey,
    __result: *mut KnownKey,
) -> __in_out_result_const_KnownKey_ptr_KnownKey_ptr {
    __copy_move_unwrap_iters___copy_impl_e054(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_be43(
    __first: *const NativeFunction,
    __last: *const NativeFunction,
    __result: *mut NativeFunction,
) -> __in_out_result_47da {
    __copy_move_unwrap_iters___copy_impl_6fbe(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_ce1e(
    __first: *const OptionKey,
    __last: *const OptionKey,
    __result: *mut OptionKey,
) -> __in_out_result_b42b {
    __copy_move_unwrap_iters___copy_impl_0f81(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_08eb(
    __first: *const ParamSpec,
    __last: *const ParamSpec,
    __result: *mut ParamSpec,
) -> __in_out_result_b079 {
    __copy_move_unwrap_iters___copy_impl_5aec(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_6847(
    __first: *const PrivateName,
    __last: *const PrivateName,
    __result: *mut PrivateName,
) -> __in_out_result_baad {
    __copy_move_unwrap_iters___copy_impl_52ba(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_54fa(
    __first: *const ShapesGenerator,
    __last: *const ShapesGenerator,
    __result: *mut ShapesGenerator,
) -> __in_out_result_6ef6 {
    __copy_move_unwrap_iters___copy_impl_ad06(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_aab0(
    __first: *const Variable,
    __last: *const Variable,
    __result: *mut Variable,
) -> __in_out_result_const_Variable_ptr_Variable_ptr {
    __copy_move_unwrap_iters___copy_impl_d04c(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_ed9e(
    __first: *const WasmType,
    __last: *const WasmType,
    __result: *mut WasmType,
) -> __in_out_result_const_WasmType_ptr_WasmType_ptr {
    __copy_move_unwrap_iters___copy_impl_0506(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_aaaa(
    __first: *const pair_string_JsonValue,
    __last: *const pair_string_JsonValue,
    __result: *mut pair_string_JsonValue,
) -> __in_out_result_2bee {
    __copy_move_unwrap_iters___copy_impl_c1b7(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_018e(
    __first: *const pair_string_string,
    __last: *const pair_string_string,
    __result: *mut pair_string_string,
) -> __in_out_result_1cd5 {
    __copy_move_unwrap_iters___copy_impl_0a66(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_35b2(
    __first: *const pair_string_view_i32,
    __last: *const pair_string_view_i32,
    __result: *mut pair_string_view_i32,
) -> __in_out_result_5458 {
    __copy_move_unwrap_iters___copy_impl_e782(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_280e(
    __first: *const pair_string_view_string_view,
    __last: *const pair_string_view_string_view,
    __result: *mut pair_string_view_string_view,
) -> __in_out_result_f59a {
    __copy_move_unwrap_iters___copy_impl_f726(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_1837(
    __first: *const pair_u32_u32,
    __last: *const pair_u32_u32,
    __result: *mut pair_u32_u32,
) -> __in_out_result_6ca4 {
    __copy_move_unwrap_iters___copy_impl_e663(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_4166(
    __first: *const string_view,
    __last: *const string_view,
    __result: *mut string_view,
) -> __in_out_result_2325 {
    __copy_move_unwrap_iters___copy_impl_db91(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_74a2(
    __first: *const *mut FakeComponent,
    __last: *const *mut FakeComponent,
    __result: *mut *mut FakeComponent,
) -> __in_out_result_48ea {
    __copy_move_unwrap_iters___copy_impl_a874(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_42a3(
    __first: *const *mut Generator,
    __last: *const *mut Generator,
    __result: *mut *mut Generator,
) -> __in_out_result_3967 {
    __copy_move_unwrap_iters___copy_impl_5240(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_JsType_ptr_JsType_ptr_JsType_ptr(
    __first: *mut JsType,
    __last: *mut JsType,
    __result: *mut JsType,
) -> __in_out_result_JsType_ptr_JsType_ptr {
    __copy_move_unwrap_iters___copy_impl_5dbd(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_326e(
    __first: *const *mut Mutator,
    __last: *const *mut Mutator,
    __result: *mut *mut Mutator,
) -> __in_out_result_b0df {
    __copy_move_unwrap_iters___copy_impl_7b6a(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_WasmType_ptr_0b87(
    __first: *mut WasmType,
    __last: *mut WasmType,
    __result: *mut WasmType,
) -> __in_out_result_WasmType_ptr_WasmType_ptr {
    __copy_move_unwrap_iters___copy_impl_e1ee(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_4878(
    __first: *mut *mut Expression,
    __last: *mut *mut Expression,
    __result: *mut *mut Expression,
) -> __in_out_result_44b9 {
    __copy_move_unwrap_iters___copy_impl_7a07(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_3d79(
    __first: *const *mut Expression,
    __last: *const *mut Expression,
    __result: *mut *mut Expression,
) -> __in_out_result_2c53 {
    __copy_move_unwrap_iters___copy_impl_7b93(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_Node_ptr_ptr_199d(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __result: *mut *mut Node,
) -> __in_out_result_Node_ptr_ptr_Node_ptr_ptr {
    __copy_move_unwrap_iters___copy_impl_ab70(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_0972(
    __first: *const *mut Node,
    __last: *const *mut Node,
    __result: *mut *mut Node,
) -> __in_out_result_const_Node_ptr_ptr_Node_ptr_ptr {
    __copy_move_unwrap_iters___copy_impl_5d0c(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_8000(
    __first: *mut *mut Statement,
    __last: *mut *mut Statement,
    __result: *mut *mut Statement,
) -> __in_out_result_97b2 {
    __copy_move_unwrap_iters___copy_impl_19ea(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_93b3(
    __first: *const *mut Statement,
    __last: *const *mut Statement,
    __result: *mut *mut Statement,
) -> __in_out_result_e07f {
    __copy_move_unwrap_iters___copy_impl_242c(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_5e91(
    __first: *mut *mut SwitchCase,
    __last: *mut *mut SwitchCase,
    __result: *mut *mut SwitchCase,
) -> __in_out_result_d36b {
    __copy_move_unwrap_iters___copy_impl_7fc1(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_39d6(
    __first: *const *mut SwitchCase,
    __last: *const *mut SwitchCase,
    __result: *mut *mut SwitchCase,
) -> __in_out_result_23b6 {
    __copy_move_unwrap_iters___copy_impl_bc5c(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_3dd7(
    __first: *const *mut TemplateElement,
    __last: *const *mut TemplateElement,
    __result: *mut *mut TemplateElement,
) -> __in_out_result_4e10 {
    __copy_move_unwrap_iters___copy_impl_5174(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_aa4f(
    __first: *mut *mut VariableDeclarator,
    __last: *mut *mut VariableDeclarator,
    __result: *mut *mut VariableDeclarator,
) -> __in_out_result_2a7f {
    __copy_move_unwrap_iters___copy_impl_284d(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_4e36(
    __first: *const *mut VariableDeclarator,
    __last: *const *mut VariableDeclarator,
    __result: *mut *mut VariableDeclarator,
) -> __in_out_result_bc79 {
    __copy_move_unwrap_iters___copy_impl_eba9(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_d8ed(
    __first: __wrap_iter_const_string_ptr,
    __last: __wrap_iter_const_string_ptr,
    __result: *mut string,
) -> __in_out_result_8004 {
    __copy_move_unwrap_iters___copy_impl_6ed9(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_41ee(
    __first: __wrap_iter_const_string_view_ptr,
    __last: __wrap_iter_const_string_view_ptr,
    __result: *mut string,
) -> __in_out_result_eda2 {
    __copy_move_unwrap_iters___copy_impl_f8b7(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_3ee4(
    __first: __wrap_iter_JsType_ptr,
    __last: __wrap_iter_JsType_ptr,
    __result: *mut JsType,
) -> __in_out_result_5c8e {
    __copy_move_unwrap_iters___copy_impl_c2ba(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_f27e(
    __first: __wrap_iter_WasmType_ptr,
    __last: __wrap_iter_WasmType_ptr,
    __result: *mut WasmType,
) -> __in_out_result_c96b {
    __copy_move_unwrap_iters___copy_impl_a119(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_bc14(
    __first: __wrap_iter_Expression_ptr_ptr,
    __last: __wrap_iter_Expression_ptr_ptr,
    __result: *mut *mut Expression,
) -> __in_out_result_e960 {
    __copy_move_unwrap_iters___copy_impl_ac35(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_fc95(
    __first: __wrap_iter_Node_ptr_ptr,
    __last: __wrap_iter_Node_ptr_ptr,
    __result: *mut *mut Node,
) -> __in_out_result_f8e2 {
    __copy_move_unwrap_iters___copy_impl_15db(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_399b(
    __first: __wrap_iter_Statement_ptr_ptr,
    __last: __wrap_iter_Statement_ptr_ptr,
    __result: *mut *mut Statement,
) -> __in_out_result_3233 {
    __copy_move_unwrap_iters___copy_impl_6cda(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_daea(
    __first: __wrap_iter_const_Statement_ptr_ptr,
    __last: __wrap_iter_const_Statement_ptr_ptr,
    __result: *mut *mut Statement,
) -> __in_out_result_80e8 {
    __copy_move_unwrap_iters___copy_impl_8897(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_242c(
    __first: __wrap_iter_SwitchCase_ptr_ptr,
    __last: __wrap_iter_SwitchCase_ptr_ptr,
    __result: *mut *mut SwitchCase,
) -> __in_out_result_34ed {
    __copy_move_unwrap_iters___copy_impl_d33a(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_5aae(
    __first: __wrap_iter_VariableDeclarator_ptr_ptr,
    __last: __wrap_iter_VariableDeclarator_ptr_ptr,
    __result: *mut *mut VariableDeclarator,
) -> __in_out_result_0e41 {
    __copy_move_unwrap_iters___copy_impl_ef42(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_68e0(
    __first: __wrap_iter_string_ptr,
    __last: __wrap_iter_string_ptr,
    __result: *mut string,
) -> __in_out_result_95f1 {
    __copy_move_unwrap_iters___copy_impl_40bf(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_017a(
    __first: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    __result: back_insert_iterator_vector_u32,
) -> __in_out_result_475a {
    __copy_move_unwrap_iters___copy_impl_071a(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_d60c(
    __first: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    __result: *mut u32,
) -> __in_out_result___wrap_iter_u32_ptr_u32_ptr {
    __copy_move_unwrap_iters___copy_impl_5021(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_u32_ptr_u32_ptr_u32_ptr(
    __first: *mut u32,
    __last: *mut u32,
    __result: *mut u32,
) -> __in_out_result_u32_ptr_u32_ptr {
    __copy_move_unwrap_iters___copy_impl_215f(__first, __last, __result)
}

#[inline]
pub unsafe fn copy_const_Param_ptr_Param_ptr(
    __first: *const Param,
    __last: *const Param,
    __result: *mut Param,
) -> *mut Param {
    __copy_const_Param_ptr_8be2(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_3ff6(
    __first: *const ApiGenerator,
    __last: *const ApiGenerator,
    __result: *mut ApiGenerator,
) -> *mut ApiGenerator {
    __copy_4258(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_ArgSpec_ptr_ArgSpec_ptr(
    __first: *const ArgSpec,
    __last: *const ArgSpec,
    __result: *mut ArgSpec,
) -> *mut ArgSpec {
    __copy_900b(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_b046(
    __first: *const BuiltinFunction,
    __last: *const BuiltinFunction,
    __result: *mut BuiltinFunction,
) -> *mut BuiltinFunction {
    __copy_e536(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_124b(
    __first: *const CaptureTrigger,
    __last: *const CaptureTrigger,
    __result: *mut CaptureTrigger,
) -> *mut CaptureTrigger {
    __copy_a975(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_0f96(
    __first: *const *const Component,
    __last: *const *const Component,
    __result: *mut *const Component,
) -> *mut *const Component {
    __copy_1647(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_JsType_ptr_JsType_ptr(
    __first: *const JsType,
    __last: *const JsType,
    __result: *mut JsType,
) -> *mut JsType {
    __copy_const_JsType_ptr_42b3(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_KnownKey_ptr_KnownKey_ptr(
    __first: *const KnownKey,
    __last: *const KnownKey,
    __result: *mut KnownKey,
) -> *mut KnownKey {
    __copy_21f7(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_13c9(
    __first: *const NativeFunction,
    __last: *const NativeFunction,
    __result: *mut NativeFunction,
) -> *mut NativeFunction {
    __copy_be43(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_49fb(
    __first: *const OptionKey,
    __last: *const OptionKey,
    __result: *mut OptionKey,
) -> *mut OptionKey {
    __copy_ce1e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_9eb4(
    __first: *const ParamSpec,
    __last: *const ParamSpec,
    __result: *mut ParamSpec,
) -> *mut ParamSpec {
    __copy_08eb(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_8876(
    __first: *const PrivateName,
    __last: *const PrivateName,
    __result: *mut PrivateName,
) -> *mut PrivateName {
    __copy_6847(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_4a96(
    __first: *const ShapesGenerator,
    __last: *const ShapesGenerator,
    __result: *mut ShapesGenerator,
) -> *mut ShapesGenerator {
    __copy_54fa(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_Variable_ptr_Variable_ptr(
    __first: *const Variable,
    __last: *const Variable,
    __result: *mut Variable,
) -> *mut Variable {
    __copy_aab0(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_WasmType_ptr_WasmType_ptr(
    __first: *const WasmType,
    __last: *const WasmType,
    __result: *mut WasmType,
) -> *mut WasmType {
    __copy_ed9e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_6ac2(
    __first: *const string_view,
    __last: *const string_view,
    __result: *mut string_view,
) -> *mut string_view {
    __copy_4166(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_53cb(
    __first: *const *mut FakeComponent,
    __last: *const *mut FakeComponent,
    __result: *mut *mut FakeComponent,
) -> *mut *mut FakeComponent {
    __copy_74a2(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_0c37(
    __first: *const *mut Generator,
    __last: *const *mut Generator,
    __result: *mut *mut Generator,
) -> *mut *mut Generator {
    __copy_42a3(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_JsType_ptr_JsType_ptr(
    __first: *mut JsType,
    __last: *mut JsType,
    __result: *mut JsType,
) -> *mut JsType {
    __copy_JsType_ptr_JsType_ptr_JsType_ptr(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_da93(
    __first: *const *mut Mutator,
    __last: *const *mut Mutator,
    __result: *mut *mut Mutator,
) -> *mut *mut Mutator {
    __copy_326e(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_WasmType_ptr_WasmType_ptr(
    __first: *mut WasmType,
    __last: *mut WasmType,
    __result: *mut WasmType,
) -> *mut WasmType {
    __copy_WasmType_ptr_0b87(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_040a(
    __first: *mut *mut Expression,
    __last: *mut *mut Expression,
    __result: *mut *mut Expression,
) -> *mut *mut Expression {
    __copy_4878(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_b228(
    __first: *const *mut Expression,
    __last: *const *mut Expression,
    __result: *mut *mut Expression,
) -> *mut *mut Expression {
    __copy_3d79(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_Node_ptr_ptr_Node_ptr_ptr(
    __first: *mut *mut Node,
    __last: *mut *mut Node,
    __result: *mut *mut Node,
) -> *mut *mut Node {
    __copy_Node_ptr_ptr_199d(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_const_Node_ptr_ptr_Node_ptr_ptr(
    __first: *const *mut Node,
    __last: *const *mut Node,
    __result: *mut *mut Node,
) -> *mut *mut Node {
    __copy_0972(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_832b(
    __first: *mut *mut Statement,
    __last: *mut *mut Statement,
    __result: *mut *mut Statement,
) -> *mut *mut Statement {
    __copy_8000(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_f584(
    __first: *const *mut Statement,
    __last: *const *mut Statement,
    __result: *mut *mut Statement,
) -> *mut *mut Statement {
    __copy_93b3(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_f414(
    __first: *mut *mut SwitchCase,
    __last: *mut *mut SwitchCase,
    __result: *mut *mut SwitchCase,
) -> *mut *mut SwitchCase {
    __copy_5e91(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_6a5b(
    __first: *const *mut SwitchCase,
    __last: *const *mut SwitchCase,
    __result: *mut *mut SwitchCase,
) -> *mut *mut SwitchCase {
    __copy_39d6(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_f068(
    __first: *const *mut TemplateElement,
    __last: *const *mut TemplateElement,
    __result: *mut *mut TemplateElement,
) -> *mut *mut TemplateElement {
    __copy_3dd7(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_1cd1(
    __first: *mut *mut VariableDeclarator,
    __last: *mut *mut VariableDeclarator,
    __result: *mut *mut VariableDeclarator,
) -> *mut *mut VariableDeclarator {
    __copy_aa4f(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_f2d1(
    __first: *const *mut VariableDeclarator,
    __last: *const *mut VariableDeclarator,
    __result: *mut *mut VariableDeclarator,
) -> *mut *mut VariableDeclarator {
    __copy_4e36(__first, __last, __result).__out_
}

#[inline]
pub unsafe fn copy_u32_ptr_u32_ptr(__first: *mut u32, __last: *mut u32, __result: *mut u32) -> *mut u32 {
    __copy_u32_ptr_u32_ptr_u32_ptr(__first, __last, __result).__out_
}
