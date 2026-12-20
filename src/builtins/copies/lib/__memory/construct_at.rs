// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/construct_at.h

use crate::gen_::torque_generated::csa_types::TorqueStructArguments;
use crate::lib::__hash_table::__hash_node;
use crate::lib::__memory::allocator::allocator_9bfc;
use crate::lib::__memory::construct_at::__Cr_construct_at_T_T_35_d9053;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_Block_484a5, unique_ptr_CodeAssemblerLabel, unique_ptr_Handler};
use crate::lib::__utility::pair::pair_const_string_757d;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::opaque::__hash_value_type_string_67a5;
use crate::src::builtins::builtins_array_gen::ArrayBuiltinsAssembler;
use crate::src::builtins::torque_runtime::Function;
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, CodeStubAssembler};
use crate::src::codegen::tnode::TNode;
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerLabel, CodeAssemblerLabel_Type};
use crate::src::objects::objects::Object;
use crate::src::objects::string::String_;

// construct_at

#[inline]
pub unsafe fn construct_at_51ff(
    __location: *mut __hash_node<__hash_value_type_string_67a5, pair_const_string_757d>,
    __hash: usize,
    __na: allocator_9bfc,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_67a5, pair_const_string_757d> {
    __hash_node::<__hash_value_type_string_67a5, pair_const_string_757d>::ctor_1cd1(
        __location, __hash, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_706c(
    __location: *mut pair_const_string_757d,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_string_757d {
    pair_const_string_757d::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_40ae8(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_8bcf(
    __location: *mut CodeAssemblerLabel,
    assembler: *mut CodeAssembler,
    type_: CodeAssemblerLabel_Type,
) -> *mut CodeAssemblerLabel {
    CodeAssemblerLabel::ctor(__location, assembler, type_);
    __location
}

#[inline]
pub unsafe fn __construct_at_d9a0(
    __location: *mut __hash_node<__hash_value_type_string_67a5, pair_const_string_757d>,
    __args: usize,
    __args_3: allocator_9bfc,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_6: __Cr_tuple_ae173,
) -> *mut __hash_node<__hash_value_type_string_67a5, pair_const_string_757d> {
    construct_at_51ff(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_1077(
    __location: *mut pair_const_string_757d,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*const basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_757d {
    construct_at_706c(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_8ee1(
    __location: *mut CodeStubArguments,
    __args: *mut Function,
    __args_3: *mut TorqueStructArguments,
) -> *mut CodeStubArguments {
    __Cr_construct_at_T_T_35_d9053::<CodeStubArguments>(
        __location,
        CodeStubArguments::new(__args as *mut CodeStubAssembler, *__args_3),
    )
}

#[inline]
pub unsafe fn __construct_at_TNode_Object_e4d9(
    __location: *mut TNode<Object>,
    __args: TNode<String_>,
) -> *mut TNode<Object> {
    __Cr_construct_at_T_T_35_d9053::<TNode<Object>>(__location, TNode::<Object>::new_T::<String_>(__args))
}

#[inline]
pub unsafe fn __construct_at_c118(
    __location: *mut CodeAssemblerLabel,
    __args: *mut ArrayBuiltinsAssembler,
) -> *mut CodeAssemblerLabel {
    construct_at_8bcf(__location, __args as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred)
}

// destroy_at

// The internal functions are available regardless of the language version (with the exception of the `__destroy_at`
// taking an array).

#[inline]
pub unsafe fn __destroy_at_6941(__loc: *mut pair_const_string_757d) { pair_const_string_757d::__Cr_dtor_666f8(__loc); }

#[inline]
pub unsafe fn __destroy_at_unique_ptr_CodeAssemblerLabel(__loc: *mut unique_ptr_CodeAssemblerLabel) {
    unique_ptr_CodeAssemblerLabel::__Cr_dtor_3acb7(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Block(__loc: *mut __Cr_unique_ptr_Block_484a5) {
    __Cr_unique_ptr_Block_484a5::__Cr_dtor_5e715(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Handler(__loc: *mut unique_ptr_Handler) {
    unique_ptr_Handler::__Cr_dtor_1d994(__loc);
}

#[inline]
pub unsafe fn __destroy_at_CodeAssemblerLabel(__loc: *mut CodeAssemblerLabel) { CodeAssemblerLabel::dtor(__loc); }
