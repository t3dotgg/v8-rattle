//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__string/constexpr_c_functions.h

use crate::experimental::redline::commands::selftest_selection::FakeComponent;
use crate::experimental::redline::copies::lib::__vector::vector::vector_ArgSpec;
use crate::experimental::redline::core_::builder::{JsType, KnownKey, PrivateName, Variable};
use crate::experimental::redline::core_::component::Component;
use crate::experimental::redline::core_::environment::{ArgSpec, BuiltinFunction, NativeFunction, OptionKey};
use crate::experimental::redline::core_::selection::ParamSpec;
use crate::experimental::redline::engine::stages::CaptureTrigger;
use crate::experimental::redline::fast::ast::{
    Expression, Node, Statement, SwitchCase, TemplateElement, VariableDeclarator,
};
use crate::experimental::redline::fast::scope::{Binding, Scope};
use crate::experimental::redline::generators::api_generators::{ApiGenerator, Param};
use crate::experimental::redline::generators::generator::Generator;
use crate::experimental::redline::generators::shapes_generators::ShapesGenerator;
use crate::experimental::redline::generators::wasm_module::WasmType;
use crate::experimental::redline::mutators::mutator::Mutator;
use crate::lib::__utility::element_count::__element_count;
use crate::lib::string::string;
use crate::lib::string_view::string_view;

#[inline]
pub unsafe fn __constexpr_memmove_a0a9(
    __dest: *mut *const Component,
    __src: *const *const Component,
    __n: __element_count,
) -> *mut *const Component {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*const Component>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ddb1(
    __dest: *mut *const Variable,
    __src: *mut *const Variable,
    __n: __element_count,
) -> *mut *const Variable {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*const Variable>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_c06f(
    __dest: *mut *mut FakeComponent,
    __src: *const *mut FakeComponent,
    __n: __element_count,
) -> *mut *mut FakeComponent {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut FakeComponent>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Param_const_Param(
    __dest: *mut Param,
    __src: *const Param,
    __n: __element_count,
) -> *mut Param {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            count.wrapping_sub(1).wrapping_mul(size_of::<Param>()).wrapping_add(17),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ApiGenerator_const_ApiGenerator(
    __dest: *mut ApiGenerator,
    __src: *const ApiGenerator,
    __n: __element_count,
) -> *mut ApiGenerator {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<ApiGenerator>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ArgSpec_const_ArgSpec(
    __dest: *mut ArgSpec,
    __src: *const ArgSpec,
    __n: __element_count,
) -> *mut ArgSpec {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            count.wrapping_sub(1).wrapping_mul(size_of::<ArgSpec>()).wrapping_add(34),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_BuiltinFunction_5062(
    __dest: *mut BuiltinFunction,
    __src: *const BuiltinFunction,
    __n: __element_count,
) -> *mut BuiltinFunction {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<BuiltinFunction>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_BuiltinFunction_BuiltinFunction(
    __dest: *mut BuiltinFunction,
    __src: *mut BuiltinFunction,
    __n: __element_count,
) -> *mut BuiltinFunction {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<BuiltinFunction>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_CaptureTrigger_fbdc(
    __dest: *mut CaptureTrigger,
    __src: *const CaptureTrigger,
    __n: __element_count,
) -> *mut CaptureTrigger {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<CaptureTrigger>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Generator_ptr_71dd(
    __dest: *mut *mut Generator,
    __src: *const *mut Generator,
    __n: __element_count,
) -> *mut *mut Generator {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut Generator>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_JsType_const_JsType(
    __dest: *mut JsType,
    __src: *const JsType,
    __n: __element_count,
) -> *mut JsType {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<JsType>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_JsType_JsType(
    __dest: *mut JsType,
    __src: *mut JsType,
    __n: __element_count,
) -> *mut JsType {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<JsType>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_KnownKey_const_KnownKey(
    __dest: *mut KnownKey,
    __src: *const KnownKey,
    __n: __element_count,
) -> *mut KnownKey {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            count.wrapping_sub(1).wrapping_mul(size_of::<KnownKey>()).wrapping_add(25),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Mutator_ptr_const_Mutator_ptr(
    __dest: *mut *mut Mutator,
    __src: *const *mut Mutator,
    __n: __element_count,
) -> *mut *mut Mutator {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut Mutator>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_NativeFunction_c8d4(
    __dest: *mut NativeFunction,
    __src: *const NativeFunction,
    __n: __element_count,
) -> *mut NativeFunction {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            count.wrapping_sub(1).wrapping_mul(size_of::<NativeFunction>()).wrapping_add(21),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_OptionKey_const_OptionKey(
    __dest: *mut OptionKey,
    __src: *const OptionKey,
    __n: __element_count,
) -> *mut OptionKey {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            count.wrapping_sub(1).wrapping_mul(size_of::<OptionKey>()).wrapping_add(57),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ParamSpec_const_ParamSpec(
    __dest: *mut ParamSpec,
    __src: *const ParamSpec,
    __n: __element_count,
) -> *mut ParamSpec {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<ParamSpec>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_PrivateName_const_PrivateName(
    __dest: *mut PrivateName,
    __src: *const PrivateName,
    __n: __element_count,
) -> *mut PrivateName {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            count.wrapping_sub(1).wrapping_mul(size_of::<PrivateName>()).wrapping_add(21),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_PrivateName_PrivateName(
    __dest: *mut PrivateName,
    __src: *mut PrivateName,
    __n: __element_count,
) -> *mut PrivateName {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            count.wrapping_sub(1).wrapping_mul(size_of::<PrivateName>()).wrapping_add(21),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ShapesGenerator_99a0(
    __dest: *mut ShapesGenerator,
    __src: *const ShapesGenerator,
    __n: __element_count,
) -> *mut ShapesGenerator {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<ShapesGenerator>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Variable_const_Variable(
    __dest: *mut Variable,
    __src: *const Variable,
    __n: __element_count,
) -> *mut Variable {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            count.wrapping_sub(1).wrapping_mul(size_of::<Variable>()).wrapping_add(33),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Variable_Variable(
    __dest: *mut Variable,
    __src: *mut Variable,
    __n: __element_count,
) -> *mut Variable {
    let count = __n;
    if count > 0 {
        rt::memmove(
            __dest as *mut rt::c_void,
            __src as *const rt::c_void,
            count.wrapping_sub(1).wrapping_mul(size_of::<Variable>()).wrapping_add(33),
        );
    }
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_WasmType_const_WasmType(
    __dest: *mut WasmType,
    __src: *const WasmType,
    __n: __element_count,
) -> *mut WasmType {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<WasmType>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_WasmType_WasmType(
    __dest: *mut WasmType,
    __src: *mut WasmType,
    __n: __element_count,
) -> *mut WasmType {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<WasmType>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Binding_ptr_Binding_ptr(
    __dest: *mut *mut Binding,
    __src: *mut *mut Binding,
    __n: __element_count,
) -> *mut *mut Binding {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut Binding>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Expression_ptr_Expression_ptr(
    __dest: *mut *mut Expression,
    __src: *mut *mut Expression,
    __n: __element_count,
) -> *mut *mut Expression {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut Expression>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Expression_ptr_a108(
    __dest: *mut *mut Expression,
    __src: *const *mut Expression,
    __n: __element_count,
) -> *mut *mut Expression {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut Expression>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Node_ptr_Node_ptr(
    __dest: *mut *mut Node,
    __src: *mut *mut Node,
    __n: __element_count,
) -> *mut *mut Node {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut Node>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Node_ptr_const_Node_ptr(
    __dest: *mut *mut Node,
    __src: *const *mut Node,
    __n: __element_count,
) -> *mut *mut Node {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut Node>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Scope_ptr_Scope_ptr(
    __dest: *mut *mut Scope,
    __src: *mut *mut Scope,
    __n: __element_count,
) -> *mut *mut Scope {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut Scope>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Statement_ptr_Statement_ptr(
    __dest: *mut *mut Statement,
    __src: *mut *mut Statement,
    __n: __element_count,
) -> *mut *mut Statement {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut Statement>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_Statement_ptr_1b5b(
    __dest: *mut *mut Statement,
    __src: *const *mut Statement,
    __n: __element_count,
) -> *mut *mut Statement {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut Statement>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SwitchCase_ptr_SwitchCase_ptr(
    __dest: *mut *mut SwitchCase,
    __src: *mut *mut SwitchCase,
    __n: __element_count,
) -> *mut *mut SwitchCase {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SwitchCase>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_SwitchCase_ptr_0013(
    __dest: *mut *mut SwitchCase,
    __src: *const *mut SwitchCase,
    __n: __element_count,
) -> *mut *mut SwitchCase {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut SwitchCase>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_47b3(
    __dest: *mut *mut TemplateElement,
    __src: *const *mut TemplateElement,
    __n: __element_count,
) -> *mut *mut TemplateElement {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut TemplateElement>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_8b23(
    __dest: *mut *mut VariableDeclarator,
    __src: *mut *mut VariableDeclarator,
    __n: __element_count,
) -> *mut *mut VariableDeclarator {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut VariableDeclarator>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_ea80(
    __dest: *mut *mut VariableDeclarator,
    __src: *const *mut VariableDeclarator,
    __n: __element_count,
) -> *mut *mut VariableDeclarator {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut VariableDeclarator>()),
    );
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_string_ptr_string_ptr(
    __dest: *mut *mut string,
    __src: *mut *mut string,
    __n: __element_count,
) -> *mut *mut string {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<*mut string>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_string_view_const_string_view(
    __dest: *mut string_view,
    __src: *const string_view,
    __n: __element_count,
) -> *mut string_view {
    let count = __n;
    rt::memmove(__dest as *mut rt::c_void, __src as *const rt::c_void, count.wrapping_mul(size_of::<string_view>()));
    __dest
}

#[inline]
pub unsafe fn __constexpr_memmove_db23(
    __dest: *mut *mut vector_ArgSpec,
    __src: *mut *mut vector_ArgSpec,
    __n: __element_count,
) -> *mut *mut vector_ArgSpec {
    let count = __n;
    rt::memmove(
        __dest as *mut rt::c_void,
        __src as *const rt::c_void,
        count.wrapping_mul(size_of::<*mut vector_ArgSpec>()),
    );
    __dest
}
