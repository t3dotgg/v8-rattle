// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__type_traits/invoke.h

use crate::lib::algorithm::__equal_to;
use crate::lib::ostream::basic_ostream;
use crate::lib::type_traits::{InvokeVoidReturnWrapperVoid, __invoke_void_return_wrapper};
use crate::src::torque::ast::ClassFieldExpression;
use crate::src::torque::declarable::{Macro, Method};
use crate::src::torque::implementation_visitor::{
    GenerateArrayLengthClosure, ImplementationVisitorVisitClosure, LocationReference,
};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::torque_parser::MakeClassDeclarationClosure;
use crate::src::torque::types::{MethodsClosure, Type};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::HashKeyUsizePair;

#[inline]
pub unsafe fn __invoke_generate_array_length_closure(
    ret: *mut LocationReference,
    __args: *mut GenerateArrayLengthClosure,
) {
    rt::ok!(GenerateArrayLengthClosure::call(ret, __args));
}

#[inline]
pub unsafe fn __invoke_visit_closure(__args: *mut ImplementationVisitorVisitClosure, __args_2: *mut basic_ostream) {
    rt::ok!(ImplementationVisitorVisitClosure::call(__args, __args_2));
}

#[inline]
pub unsafe fn __invoke_make_class_declaration_closure(
    __args: *mut MakeClassDeclarationClosure,
    __args_2: *mut ClassFieldExpression,
) -> bool {
    rt::ok!(MakeClassDeclarationClosure::call(__args, __args_2))
}

#[inline]
pub unsafe fn __invoke_methods_closure(__args: *mut MethodsClosure, __args_2: *mut Method) -> bool {
    MethodsClosure::call(__args, __args_2 as *mut Macro)
}

#[inline]
pub unsafe fn __invoke_usize(__args: *mut HashKeyUsizePair, __args_2: usize) -> usize {
    HashKeyUsizePair::call_usize_pair_hash(__args, __args_2)
}

#[inline]
pub unsafe fn __invoke_equal_to(__args: __equal_to, __args_2: *const Type, __args_3: *const Type) -> bool {
    __args.call_type(__args_2, __args_3)
}

#[inline]
pub unsafe fn __invoke_fn(__args: Option<unsafe fn(*mut JsonValue)>, __args_2: *mut JsonValue) {
    {
        rt::temp!(t, JsonValue);
        rt::known(__args)({
            JsonValue::construct_move(t.p(), __args_2);
            t.live()
        });
    }
}

impl __invoke_void_return_wrapper<LocationReference> {
    #[inline]
    pub unsafe fn __call_location_reference(ret: *mut LocationReference, __args: *mut GenerateArrayLengthClosure) {
        rt::ok!(__invoke_generate_array_length_closure(ret, __args));
    }
}

impl InvokeVoidReturnWrapperVoid {
    #[inline]
    pub unsafe fn __call_ostream(__args: *mut ImplementationVisitorVisitClosure, __args_2: *mut basic_ostream) {
        rt::ok!(__invoke_visit_closure(__args, __args_2));
    }

    #[inline]
    pub unsafe fn __call_json_value(__args: Option<unsafe fn(*mut JsonValue)>, __args_2: *mut JsonValue) {
        __invoke_fn(__args, __args_2);
    }
}

#[inline]
pub unsafe fn __invoke_r_generate_array_length_closure(
    ret: *mut LocationReference,
    __args: *mut GenerateArrayLengthClosure,
) {
    rt::ok!(__invoke_void_return_wrapper::<LocationReference>::__call_location_reference(ret, __args));
}

#[inline]
pub unsafe fn __invoke_r_visit_closure(__args: *mut ImplementationVisitorVisitClosure, __args_2: *mut basic_ostream) {
    rt::ok!(InvokeVoidReturnWrapperVoid::__call_ostream(__args, __args_2));
}

#[inline]
pub unsafe fn __invoke_r_fn(__args: Option<unsafe fn(*mut JsonValue)>, __args_2: *mut JsonValue) {
    InvokeVoidReturnWrapperVoid::__call_json_value(__args, __args_2);
}
