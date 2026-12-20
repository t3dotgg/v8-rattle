// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/initializer_list

use crate::src::builtins::copies::lib::__utility::pair::pair_TNode_Object_const_i8_ptr;
use crate::src::codegen::tnode::TNode_Object;
use crate::src::compiler::code_assembler::CodeAssemblerVariable;
use crate::src::compiler::node::Node;
use crate::src::copies::lib::__utility::pair::pair_MachineType_Node_ptr;
use crate::src::copies::lib::initializer_list::{
    initializer_list_Node_ptr, initializer_list_TNode_Object, initializer_list_const_OpIndex,
    initializer_list_pair_MachineType_Node_ptr,
};
use crate::src::heap::setup_heap_internal::{ConstantStringInit, StringTypeInit, StructInit};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_pair_TNode_Object_const_i8_ptr {
    pub __begin_: *const pair_TNode_Object_const_i8_ptr,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_ConstantStringInit {
    pub __begin_: *const ConstantStringInit,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_StringTypeInit {
    pub __begin_: *const StringTypeInit,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_StructInit {
    pub __begin_: *const StructInit,
    pub __size_: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct initializer_list_CodeAssemblerVariable_ptr {
    pub __begin_: *const *mut CodeAssemblerVariable,
    pub __size_: usize,
}

impl initializer_list_pair_MachineType_Node_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<pair_MachineType_Node_ptr>(), __size_: 0 } }
}

impl initializer_list_pair_TNode_Object_const_i8_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<pair_TNode_Object_const_i8_ptr>(), __size_: 0 } }
}

impl initializer_list_TNode_Object {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<TNode_Object>(), __size_: 0 } }
}

impl initializer_list_Node_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __begin_: std::ptr::null::<*mut Node>(), __size_: 0 } }
}

impl initializer_list_const_OpIndex {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_CodeAssemblerVariable_ptr {
    #[inline]
    pub unsafe fn size(self) -> usize { self.__size_ }
}

impl initializer_list_ConstantStringInit {
    #[inline]
    pub unsafe fn begin(self) -> *const ConstantStringInit { self.__begin_ }
}

impl initializer_list_StringTypeInit {
    #[inline]
    pub unsafe fn begin(self) -> *const StringTypeInit { self.__begin_ }
}

impl initializer_list_StructInit {
    #[inline]
    pub unsafe fn begin(self) -> *const StructInit { self.__begin_ }
}

impl initializer_list_CodeAssemblerVariable_ptr {
    #[inline]
    pub unsafe fn begin(self) -> *const *mut CodeAssemblerVariable { self.__begin_ }
}

impl initializer_list_ConstantStringInit {
    #[inline]
    pub unsafe fn end(self) -> *const ConstantStringInit { self.__begin_.add(self.__size_) }
}

impl initializer_list_StringTypeInit {
    #[inline]
    pub unsafe fn end(self) -> *const StringTypeInit { self.__begin_.add(self.__size_) }
}

impl initializer_list_StructInit {
    #[inline]
    pub unsafe fn end(self) -> *const StructInit { self.__begin_.add(self.__size_) }
}

impl initializer_list_CodeAssemblerVariable_ptr {
    #[inline]
    pub unsafe fn end(self) -> *const *mut CodeAssemblerVariable { self.__begin_.add(self.__size_) }
}
