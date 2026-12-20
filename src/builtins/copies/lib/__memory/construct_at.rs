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
use crate::lib::__hash_table::__hash_node_9506;
use crate::lib::__memory::allocator::allocator_13de;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::tuple::{__Cr_tuple_string_ref_3e9f0, tuple};
use crate::src::builtins::builtins_array_gen::ArrayBuiltinsAssembler;
use crate::src::builtins::copies::lib::__hash_table::__hash_node_e5e0;
use crate::src::builtins::copies::lib::__memory::allocator::{allocator_88ad, allocator_9bfc};
use crate::src::builtins::copies::lib::__memory::unique_ptr::{
    unique_ptr_Block, unique_ptr_CodeAssemblerLabel, unique_ptr_Handler,
};
use crate::src::builtins::copies::lib::__utility::pair::{pair_const_string_757d, pair_pair_usize_usize_bool};
use crate::src::builtins::copies::lib::list::{
    __list_node_CodeAssemblerLabel_void_ptr, __list_node_base_CodeAssemblerLabel_void_ptr,
};
use crate::src::builtins::torque_runtime::Function;
use crate::src::codegen::code_stub_assembler::{CodeStubArguments, CodeStubAssembler};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::codegen::tnode::{TNode_BoolT, TNode_Float64T, TNode_IntPtrT, TNode_Object, TNode_Smi, TNode_String_};
use crate::src::compiler::code_assembler::{CodeAssembler, CodeAssemblerLabel};
use crate::src::copies::lib::__tree::__tree_node_0dde;
use crate::src::copies::lib::__utility::pair::{pair_const_i8_ptr_i32, pair_const_pair_usize_usize_bool};

#[inline]
pub unsafe fn construct_at_4ec3(
    __location: *mut __hash_node_e5e0,
    __args: usize,
    __args_3: allocator_9bfc,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_string_ref_3e9f0,
    __args_6: tuple,
) -> *mut __hash_node_e5e0 {
    __hash_node_e5e0::ctor_1cd1(__location, __args, __args_3, __args_4, __args_5, __args_6);
    __location
}

#[inline]
pub unsafe fn construct_at_b063(
    __location: *mut __hash_node_9506,
    __args: usize,
    __args_3: allocator_13de,
    __args_4: usize,
    __args_5: usize,
) -> *mut __hash_node_9506 {
    __hash_node_9506::ctor_2d9b(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_8dfd(
    __location: *mut __list_node_CodeAssemblerLabel_void_ptr,
    __args: *mut __list_node_base_CodeAssemblerLabel_void_ptr,
    __args_3: *mut __list_node_base_CodeAssemblerLabel_void_ptr,
) -> *mut __list_node_CodeAssemblerLabel_void_ptr {
    rt::new_at(__location, __list_node_CodeAssemblerLabel_void_ptr::new(__args, __args_3))
}

#[inline]
pub unsafe fn construct_at_4a09(
    __location: *mut __tree_node_0dde,
    __args: allocator_88ad,
    __args_3: *mut pair_pair_usize_usize_bool,
) -> *mut __tree_node_0dde {
    __tree_node_0dde::ctor_664c(__location, __args, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_e929(
    __location: *mut pair_const_i8_ptr_i32,
    __args: pair_const_i8_ptr_i32,
) -> *mut pair_const_i8_ptr_i32 {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_e63d(
    __location: *mut pair_const_pair_usize_usize_bool,
    __args: *mut pair_pair_usize_usize_bool,
) -> *mut pair_const_pair_usize_usize_bool {
    rt::new_at(__location, pair_const_pair_usize_usize_bool::new_pair_usize_usize_bool_0(__args))
}

#[inline]
pub unsafe fn construct_at_de7f(
    __location: *mut pair_const_string_757d,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_757d {
    pair_const_string_757d::ctor_string_ref(__location, __args, __args_3, __args_4);
    __location
}

#[inline]
pub unsafe fn construct_at_5b26(
    __location: *mut unique_ptr_CodeAssemblerLabel,
    __args: *mut unique_ptr_CodeAssemblerLabel,
) -> *mut unique_ptr_CodeAssemblerLabel {
    rt::new_at(__location, unique_ptr_CodeAssemblerLabel::new(__args))
}

#[inline]
pub unsafe fn construct_at_unique_ptr_Block_a98d(
    __location: *mut unique_ptr_Block,
    __args: *mut unique_ptr_Block,
) -> *mut unique_ptr_Block {
    rt::new_at(__location, unique_ptr_Block::new(__args))
}

#[inline]
pub unsafe fn construct_at_3df5(
    __location: *mut unique_ptr_Handler,
    __args: *mut unique_ptr_Handler,
) -> *mut unique_ptr_Handler {
    rt::new_at(__location, unique_ptr_Handler::new(__args))
}

#[inline]
pub unsafe fn construct_at_3451(
    __location: *mut CodeStubArguments,
    __args: *mut Function,
    __args_3: *mut TorqueStructArguments,
) -> *mut CodeStubArguments {
    rt::new_at(__location, CodeStubArguments::new(__args as *mut CodeStubAssembler, *__args_3))
}

#[inline]
pub unsafe fn construct_at_29fa(
    __location: *mut MachineRepresentation,
    __args: MachineRepresentation,
) -> *mut MachineRepresentation {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_TNode_BoolT_6ff5(__location: *mut TNode_BoolT, __args: TNode_BoolT) -> *mut TNode_BoolT {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_TNode_Float64T_b9c3(
    __location: *mut TNode_Float64T,
    __args: TNode_Float64T,
) -> *mut TNode_Float64T {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_TNode_IntPtrT_ecb2(
    __location: *mut TNode_IntPtrT,
    __args: TNode_IntPtrT,
) -> *mut TNode_IntPtrT {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_TNode_IntPtrT_bc88(
    __location: *mut TNode_IntPtrT,
    __args: TNode_IntPtrT,
) -> *mut TNode_IntPtrT {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_TNode_Object_6bab(
    __location: *mut TNode_Object,
    __args: TNode_String_,
) -> *mut TNode_Object {
    rt::new_at(__location, TNode_Object::new_String_(__args))
}

#[inline]
pub unsafe fn construct_at_TNode_Smi_bfc5(__location: *mut TNode_Smi, __args: TNode_Smi) -> *mut TNode_Smi {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_TNode_Smi_4fa2(__location: *mut TNode_Smi, __args: TNode_Smi) -> *mut TNode_Smi {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_a69e(
    __location: *mut *mut CodeAssemblerLabel,
    __args: *mut CodeAssemblerLabel,
) -> *mut *mut CodeAssemblerLabel {
    rt::new_at(__location, __args)
}

#[inline]
pub unsafe fn construct_at_27ee(
    __location: *mut CodeAssemblerLabel,
    __args: *mut ArrayBuiltinsAssembler,
) -> *mut CodeAssemblerLabel {
    CodeAssemblerLabel::ctor(__location, __args as *mut CodeAssembler, CodeAssemblerLabel::kNonDeferred);
    __location
}

#[inline]
pub unsafe fn __construct_at_d9a0(
    __location: *mut __hash_node_e5e0,
    __args: usize,
    __args_3: allocator_9bfc,
    __args_4: piecewise_construct_t,
    __args_5: __Cr_tuple_string_ref_3e9f0,
    __args_6: tuple,
) -> *mut __hash_node_e5e0 {
    construct_at_4ec3(__location, __args, __args_3, __args_4, __args_5, __args_6)
}

#[inline]
pub unsafe fn __construct_at_4756(
    __location: *mut __hash_node_9506,
    __args: usize,
    __args_3: allocator_13de,
    __args_4: usize,
    __args_5: usize,
) -> *mut __hash_node_9506 {
    construct_at_b063(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_6ee3(
    __location: *mut __list_node_CodeAssemblerLabel_void_ptr,
    __args: *mut __list_node_base_CodeAssemblerLabel_void_ptr,
    __args_3: *mut __list_node_base_CodeAssemblerLabel_void_ptr,
) -> *mut __list_node_CodeAssemblerLabel_void_ptr {
    construct_at_8dfd(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_9141(
    __location: *mut __tree_node_0dde,
    __args: allocator_88ad,
    __args_3: *mut pair_pair_usize_usize_bool,
) -> *mut __tree_node_0dde {
    construct_at_4a09(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_7712(
    __location: *mut pair_const_i8_ptr_i32,
    __args: pair_const_i8_ptr_i32,
) -> *mut pair_const_i8_ptr_i32 {
    construct_at_e929(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_a664(
    __location: *mut pair_const_pair_usize_usize_bool,
    __args: *mut pair_pair_usize_usize_bool,
) -> *mut pair_const_pair_usize_usize_bool {
    construct_at_e63d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_1077(
    __location: *mut pair_const_string_757d,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_3e9f0,
    __args_4: tuple,
) -> *mut pair_const_string_757d {
    construct_at_de7f(__location, __args, __args_3, __args_4)
}

#[inline]
pub unsafe fn __construct_at_e8c5(
    __location: *mut unique_ptr_CodeAssemblerLabel,
    __args: *mut unique_ptr_CodeAssemblerLabel,
) -> *mut unique_ptr_CodeAssemblerLabel {
    construct_at_5b26(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_unique_ptr_Block_e8b1(
    __location: *mut unique_ptr_Block,
    __args: *mut unique_ptr_Block,
) -> *mut unique_ptr_Block {
    construct_at_unique_ptr_Block_a98d(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c90a(
    __location: *mut unique_ptr_Handler,
    __args: *mut unique_ptr_Handler,
) -> *mut unique_ptr_Handler {
    construct_at_3df5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_8ee1(
    __location: *mut CodeStubArguments,
    __args: *mut Function,
    __args_3: *mut TorqueStructArguments,
) -> *mut CodeStubArguments {
    construct_at_3451(__location, __args, __args_3)
}

#[inline]
pub unsafe fn __construct_at_5e0e(
    __location: *mut MachineRepresentation,
    __args: MachineRepresentation,
) -> *mut MachineRepresentation {
    construct_at_29fa(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TNode_BoolT_88d7(__location: *mut TNode_BoolT, __args: TNode_BoolT) -> *mut TNode_BoolT {
    construct_at_TNode_BoolT_6ff5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TNode_Float64T_fe54(
    __location: *mut TNode_Float64T,
    __args: TNode_Float64T,
) -> *mut TNode_Float64T {
    construct_at_TNode_Float64T_b9c3(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TNode_IntPtrT_6fdd(
    __location: *mut TNode_IntPtrT,
    __args: TNode_IntPtrT,
) -> *mut TNode_IntPtrT {
    construct_at_TNode_IntPtrT_ecb2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TNode_IntPtrT_0975(
    __location: *mut TNode_IntPtrT,
    __args: TNode_IntPtrT,
) -> *mut TNode_IntPtrT {
    construct_at_TNode_IntPtrT_bc88(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TNode_Object_e4d9(
    __location: *mut TNode_Object,
    __args: TNode_String_,
) -> *mut TNode_Object {
    construct_at_TNode_Object_6bab(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TNode_Smi_ec2c(__location: *mut TNode_Smi, __args: TNode_Smi) -> *mut TNode_Smi {
    construct_at_TNode_Smi_bfc5(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_TNode_Smi_042e(__location: *mut TNode_Smi, __args: TNode_Smi) -> *mut TNode_Smi {
    construct_at_TNode_Smi_4fa2(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_d548(
    __location: *mut *mut CodeAssemblerLabel,
    __args: *mut CodeAssemblerLabel,
) -> *mut *mut CodeAssemblerLabel {
    construct_at_a69e(__location, __args)
}

#[inline]
pub unsafe fn __construct_at_c118(
    __location: *mut CodeAssemblerLabel,
    __args: *mut ArrayBuiltinsAssembler,
) -> *mut CodeAssemblerLabel {
    construct_at_27ee(__location, __args)
}

#[inline]
pub unsafe fn __destroy_at_774b(__loc: *mut __hash_node_e5e0) { __hash_node_e5e0::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_8bb8(__loc: *mut __list_node_CodeAssemblerLabel_void_ptr) {
    __list_node_CodeAssemblerLabel_void_ptr::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_6941(__loc: *mut pair_const_string_757d) { pair_const_string_757d::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_unique_ptr_CodeAssemblerLabel(__loc: *mut unique_ptr_CodeAssemblerLabel) {
    unique_ptr_CodeAssemblerLabel::dtor(__loc);
}

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Block(__loc: *mut unique_ptr_Block) { unique_ptr_Block::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_unique_ptr_Handler(__loc: *mut unique_ptr_Handler) { unique_ptr_Handler::dtor(__loc); }

#[inline]
pub unsafe fn __destroy_at_CodeAssemblerLabel(__loc: *mut CodeAssemblerLabel) { CodeAssemblerLabel::dtor(__loc); }
