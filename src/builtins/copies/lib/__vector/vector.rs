//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__iterator::distance::distance_u8_ptr;
use crate::lib::stdexcept::__Cr___throw_length_error_i8_ptr_ab1ed;
use crate::src::builtins::copies::lib::__iterator::distance::distance_const_Node_ptr_ptr;
use crate::src::builtins::copies::lib::__iterator::reverse_iterator::reverse_iterator_b256;
use crate::src::builtins::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_35e7, __wrap_iter_CodeAssemblerLabel_ptr_ptr, __wrap_iter_MachineRepresentation_ptr,
    __wrap_iter_const_pair_const_i8_ptr_i32_ptr, __wrap_iter_unique_ptr_Block_ptr, __wrap_iter_unique_ptr_Handler_ptr,
};
use crate::src::builtins::copies::lib::__memory::allocator_traits::{
    allocator_traits_8cad, allocator_traits_allocator_CodeAssemblerLabel_ptr,
    allocator_traits_allocator_unique_ptr_Block, allocator_traits_allocator_unique_ptr_Handler,
};
use crate::src::builtins::copies::lib::__memory::pointer_traits::{
    __to_address_CodeAssemblerLabel_ptr, __to_address_unique_ptr_Block, __to_address_unique_ptr_CodeAssemblerLabel,
    __to_address_unique_ptr_Handler,
};
use crate::src::builtins::copies::lib::__memory::uninitialized_algorithms::__uninitialized_allocator_copy_3ade;
use crate::src::builtins::copies::lib::__memory::unique_ptr::{
    unique_ptr_Block, unique_ptr_CodeAssemblerLabel, unique_ptr_Handler,
};
use crate::src::builtins::copies::lib::__split_buffer::{
    __split_buffer_0a88, __split_buffer_8220, __split_buffer_92ab, __split_buffer_c302,
    __split_buffer_size_layout_651d, __split_buffer_size_layout_83ff, __split_buffer_size_layout_8604,
    __split_buffer_size_layout_dc73, __split_buffer_size_layout_e0ff, __split_buffer_unique_ptr_Block_a84d,
};
use crate::src::builtins::copies::lib::__utility::exception_guard::{
    __exception_guard_noexceptions___destroy_vector, __make_exception_guard___destroy_vector,
};
use crate::src::builtins::copies::lib::__vector::layout::{
    __vector_layout_0ac3, __vector_layout_1819, __vector_layout_6c8f, __vector_layout_unique_ptr_Block_90da,
};
use crate::src::codegen::machine_type::MachineRepresentation;
use crate::src::compiler::code_assembler::CodeAssemblerLabel;
use crate::src::compiler::node::Node;
use crate::src::copies::lib::__memory::allocate_at_least::__allocate_at_least_d5c2_allocator_pair_const_i8_ptr_i32_ref;
use crate::src::copies::lib::__memory::allocator_traits::{
    allocator_traits_allocator_MachineRepresentation, allocator_traits_allocator_pair_const_i8_ptr_i32,
};
use crate::src::copies::lib::__memory::pointer_traits::{
    __to_address_MachineRepresentation, __to_address_pair_const_i8_ptr_i32,
};
use crate::src::copies::lib::__split_buffer::{__split_buffer_7e35, __split_buffer_size_layout_e455};
use crate::src::copies::lib::__utility::exception_guard::{
    __Cr___exception_guard_noexceptions___destroy_vector_eae69,
    __Cr___make_exception_guard___destroy_vector___destroy_vector_135_062e2,
};
use crate::src::copies::lib::__utility::pair::pair_const_i8_ptr_i32;
use crate::src::copies::lib::__vector::layout::{
    __Cr___vector_layout_Node_ptr_allocator_Node_ptr_d5dc8, __vector_layout_b8d7, __vector_layout_f3cc,
    __vector_layout_u8_allocator_u8,
};
use crate::src::copies::lib::__vector::vector::{
    __Cr_vector_Node_ptr_6063a, vector_MachineRepresentation, vector_MachineRepresentation__ConstructTransaction,
    vector_pair_const_i8_ptr_i32, vector_pair_const_i8_ptr_i32__ConstructTransaction,
    vector_pair_const_i8_ptr_i32___destroy_vector, vector_u8, vector_u8___destroy_vector,
};

impl rt::Destroy for vector_pair_const_i8_ptr_i32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_const_i8_ptr_i32) { vector_pair_const_i8_ptr_i32::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_CodeAssemblerLabel {
    pub __layout_: __vector_layout_6c8f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_Block {
    pub __layout_: __vector_layout_unique_ptr_Block_90da,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_Handler {
    pub __layout_: __vector_layout_0ac3,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_CodeAssemblerLabel_ptr {
    pub __layout_: __vector_layout_1819,
}

impl rt::Destroy for vector_CodeAssemblerLabel_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CodeAssemblerLabel_ptr) { vector_CodeAssemblerLabel_ptr::dtor(this) }
}

impl vector_unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_6c8f::new() } }
}

impl vector_unique_ptr_Block {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_unique_ptr_Block_90da::new() } }
}

impl vector_unique_ptr_Handler {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_0ac3::new() } }
}

impl vector_MachineRepresentation {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_b8d7::new() } }
}

impl vector_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_1819::new() } }
}

impl vector_u8 {
    #[inline]
    pub unsafe fn ctor_u8_ptr_0(this: *mut Self, __first: *mut u8, __last: *mut u8) {
        (*this).__layout_ = __vector_layout_u8_allocator_u8::new();
        let n = distance_u8_ptr(__first, __last) as usize;
        Self::__init_with_size_u8_ptr_u8_ptr(this, __first, __last, n);
    }
}

impl __Cr_vector_Node_ptr_6063a {
    #[inline]
    pub unsafe fn ctor_const_Node_ptr_ptr_0(this: *mut Self, __first: *const *mut Node, __last: *const *mut Node) {
        (*this).__layout_ = __Cr___vector_layout_Node_ptr_allocator_Node_ptr_d5dc8::new();
        let n = distance_const_Node_ptr_ptr(__first, __last) as usize;
        Self::__init_with_size_c754(this, __first, __last, n);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_CodeAssemblerLabel___destroy_vector {
    pub __vec_: *mut vector_unique_ptr_CodeAssemblerLabel,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_Block___destroy_vector {
    pub __vec_: *mut vector_unique_ptr_Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_Handler___destroy_vector {
    pub __vec_: *mut vector_unique_ptr_Handler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_CodeAssemblerLabel_ptr___destroy_vector {
    pub __vec_: *mut vector_CodeAssemblerLabel_ptr,
}

impl vector_unique_ptr_CodeAssemblerLabel___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_unique_ptr_CodeAssemblerLabel) -> Self { Self { __vec_: __vec } }
}

impl vector_unique_ptr_Block___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_unique_ptr_Block) -> Self { Self { __vec_: __vec } }
}

impl vector_unique_ptr_Handler___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_unique_ptr_Handler) -> Self { Self { __vec_: __vec } }
}

impl vector_CodeAssemblerLabel_ptr___destroy_vector {
    #[inline]
    pub unsafe fn new(__vec: *mut vector_CodeAssemblerLabel_ptr) -> Self { Self { __vec_: __vec } }
}

impl vector_unique_ptr_CodeAssemblerLabel___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_6c8f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_CodeAssemblerLabel::clear((*this).__vec_);
            allocator_traits_8cad::deallocate(
                __vector_layout_6c8f::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_6c8f::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_CodeAssemblerLabel::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Block___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_unique_ptr_Block_90da::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Block::clear((*this).__vec_);
            allocator_traits_allocator_unique_ptr_Block::deallocate(
                __vector_layout_unique_ptr_Block_90da::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_unique_ptr_Block_90da::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Block::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Handler___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_0ac3::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Handler::clear((*this).__vec_);
            allocator_traits_allocator_unique_ptr_Handler::deallocate(
                __vector_layout_0ac3::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_0ac3::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Handler::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_CodeAssemblerLabel_ptr___destroy_vector {
    #[inline]
    pub unsafe fn call(this: *mut Self) {
        if !__vector_layout_1819::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_CodeAssemblerLabel_ptr::clear((*this).__vec_);
            allocator_traits_allocator_CodeAssemblerLabel_ptr::deallocate(
                __vector_layout_1819::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_1819::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_CodeAssemblerLabel_ptr::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_unique_ptr_CodeAssemblerLabel___destroy_vector::call(
            &mut vector_unique_ptr_CodeAssemblerLabel___destroy_vector::new(this),
        );
    }
}

impl vector_unique_ptr_Block {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_unique_ptr_Block___destroy_vector::call(&mut vector_unique_ptr_Block___destroy_vector::new(this));
    }
}

impl vector_unique_ptr_Handler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_unique_ptr_Handler___destroy_vector::call(&mut vector_unique_ptr_Handler___destroy_vector::new(this));
    }
}

impl vector_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_CodeAssemblerLabel_ptr___destroy_vector::call(&mut vector_CodeAssemblerLabel_ptr___destroy_vector::new(
            this,
        ));
    }
}

impl vector_pair_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_f3cc::new_allocator_pair_const_i8_ptr_i32_ref(
            allocator_traits_allocator_pair_const_i8_ptr_i32::select_on_container_copy_construction_7af8(
                *__vector_layout_f3cc::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_728a(
            this,
            __vector_layout_f3cc::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_f3cc::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> __wrap_iter_const_pair_const_i8_ptr_i32_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_d19e(__vector_layout_f3cc::__begin_ptr_const(
                &raw const (*this).__layout_,
            )),
        )
    }
}

impl vector_unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_35e7 {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_20dd(__vector_layout_6c8f::__end_ptr(&raw mut (*this).__layout_)),
        )
    }
}

impl vector_unique_ptr_Block {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_unique_ptr_Block_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_unique_ptr_Block_ptr_0(__vector_layout_unique_ptr_Block_90da::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_unique_ptr_Handler {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_unique_ptr_Handler_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_unique_ptr_Handler_ptr_0(__vector_layout_0ac3::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_MachineRepresentation {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_MachineRepresentation_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_MachineRepresentation_ptr_0(__vector_layout_b8d7::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter_CodeAssemblerLabel_ptr_ptr {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_CodeAssemblerLabel_ptr_ptr_0(__vector_layout_1819::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }
}

impl vector_pair_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __wrap_iter_const_pair_const_i8_ptr_i32_ptr {
        Self::__make_iter_const(
            this,
            Self::__add_alignment_assumption_d19e(__vector_layout_f3cc::__end_ptr_const(&raw const (*this).__layout_)),
        )
    }

    #[inline]
    pub unsafe fn rbegin(this: *const Self) -> reverse_iterator_b256 {
        reverse_iterator_b256::new(Self::end_const(this))
    }

    #[inline]
    pub unsafe fn rend(this: *const Self) -> reverse_iterator_b256 { reverse_iterator_b256::new(Self::begin(this)) }
}

impl vector_unique_ptr_CodeAssemblerLabel {
    //
    // [vector.capacity], capacity
    //
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_6c8f::__size(&raw const (*this).__layout_) }
}

impl vector_unique_ptr_Block {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_unique_ptr_Block_90da::__size(&raw const (*this).__layout_)
    }
}

impl vector_unique_ptr_Handler {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_0ac3::__size(&raw const (*this).__layout_) }
}

impl vector_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { __vector_layout_1819::__size(&raw const (*this).__layout_) }
}

impl vector_unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_6c8f::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_unique_ptr_Block {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_unique_ptr_Block_90da::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_unique_ptr_Handler {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_0ac3::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_1819::__capacity(&raw const (*this).__layout_)
    }
}

impl vector_unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_6c8f::__empty(&raw const (*this).__layout_) }
}

impl vector_unique_ptr_Block {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_unique_ptr_Block_90da::__empty(&raw const (*this).__layout_)
    }
}

impl vector_unique_ptr_Handler {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_0ac3::__empty(&raw const (*this).__layout_) }
}

impl vector_MachineRepresentation {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_b8d7::__empty(&raw const (*this).__layout_) }
}

impl vector_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __vector_layout_1819::__empty(&raw const (*this).__layout_) }
}

impl vector_unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_8cad::max_size_3dce(*__vector_layout_6c8f::__alloc_const(&raw const (*this).__layout_))
            .min(isize::MAX as usize)
    }
}

impl vector_unique_ptr_Block {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_unique_ptr_Block::max_size_allocator_unique_ptr_Block_0(
            *__vector_layout_unique_ptr_Block_90da::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_unique_ptr_Handler {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_unique_ptr_Handler::max_size_allocator_unique_ptr_Handler_0(
            *__vector_layout_0ac3::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }
}

impl vector_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits_allocator_CodeAssemblerLabel_ptr::max_size_cba4(*__vector_layout_1819::__alloc_const(
            &raw const (*this).__layout_,
        ))
        .min(isize::MAX as usize)
    }
}

impl vector_unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut unique_ptr_CodeAssemblerLabel {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_unique_ptr_Block {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut unique_ptr_Block {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_unique_ptr_Handler {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut unique_ptr_Handler {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_MachineRepresentation {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut MachineRepresentation {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }
}

impl vector_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut *mut CodeAssemblerLabel {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).op_index(-1)
    }

    //
    // [vector.data], data access
    //
    #[inline]
    pub unsafe fn data(this: *mut Self) -> *mut *mut CodeAssemblerLabel {
        __vector_layout_1819::__data(&raw mut (*this).__layout_)
    }
}

impl vector_pair_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn __Cr_push_back_pair_const_i8_ptr_i32_ref_aebd7(this: *mut Self, __x: *mut pair_const_i8_ptr_i32) {
        Self::emplace_back_pair_const_i8_ptr_i32(this, __x);
    }
}

impl vector_unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut unique_ptr_CodeAssemblerLabel) {
        Self::emplace_back_unique_ptr_CodeAssemblerLabel(this, __x);
    }
}

impl vector_unique_ptr_Block {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut unique_ptr_Block) {
        Self::emplace_back_unique_ptr_Block(this, __x);
    }
}

impl vector_unique_ptr_Handler {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut unique_ptr_Handler) {
        Self::emplace_back_unique_ptr_Handler(this, __x);
    }
}

impl vector_MachineRepresentation {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut MachineRepresentation) {
        Self::emplace_back_MachineRepresentation(this, __x);
    }
}

impl vector_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: *mut *mut CodeAssemblerLabel) {
        Self::emplace_back_CodeAssemblerLabel_ptr(this, __x);
    }
}

impl vector_pair_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_pair_const_i8_ptr_i32(
        this: *mut Self,
        __args: *mut pair_const_i8_ptr_i32,
    ) {
        let mut tx = vector_pair_const_i8_ptr_i32__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_pair_const_i8_ptr_i32::construct_d988(
            *__vector_layout_f3cc::__alloc(&raw mut (*this).__layout_),
            __to_address_pair_const_i8_ptr_i32(tx.__pos_),
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_unique_ptr_CodeAssemblerLabel(
        this: *mut Self,
        __args: *mut unique_ptr_CodeAssemblerLabel,
    ) {
        let mut tx = vector_unique_ptr_CodeAssemblerLabel__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_8cad::construct_b5e6(
            *__vector_layout_6c8f::__alloc(&raw mut (*this).__layout_),
            __to_address_unique_ptr_CodeAssemblerLabel(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_unique_ptr_Block {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_unique_ptr_Block(this: *mut Self, __args: *mut unique_ptr_Block) {
        let mut tx = vector_unique_ptr_Block__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_unique_ptr_Block::construct_unique_ptr_Block_3aa2(
            *__vector_layout_unique_ptr_Block_90da::__alloc(&raw mut (*this).__layout_),
            __to_address_unique_ptr_Block(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_unique_ptr_Handler {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_unique_ptr_Handler(this: *mut Self, __args: *mut unique_ptr_Handler) {
        let mut tx = vector_unique_ptr_Handler__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_unique_ptr_Handler::construct_5aa4(
            *__vector_layout_0ac3::__alloc(&raw mut (*this).__layout_),
            __to_address_unique_ptr_Handler(tx.__pos_),
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_MachineRepresentation {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_MachineRepresentation(
        this: *mut Self,
        __args: *mut MachineRepresentation,
    ) {
        let mut tx = vector_MachineRepresentation__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_MachineRepresentation::construct_d082(
            *__vector_layout_b8d7::__alloc(&raw mut (*this).__layout_),
            __to_address_MachineRepresentation(tx.__pos_),
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_CodeAssemblerLabel_ptr(
        this: *mut Self,
        __args: *mut *mut CodeAssemblerLabel,
    ) {
        let mut tx = vector_CodeAssemblerLabel_ptr__ConstructTransaction::new(this, 1);
        let ___tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_CodeAssemblerLabel_ptr::construct_96f3(
            *__vector_layout_1819::__alloc(&raw mut (*this).__layout_),
            __to_address_CodeAssemblerLabel_ptr(tx.__pos_),
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }
}

impl vector_unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_6c8f::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_unique_ptr_Block {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(
            this,
            __vector_layout_unique_ptr_Block_90da::__begin_ptr(&raw mut (*this).__layout_),
        );
    }
}

impl vector_unique_ptr_Handler {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_0ac3::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        let old_size = Self::size(this);
        Self::__base_destruct_at_end(this, __vector_layout_1819::__begin_ptr(&raw mut (*this).__layout_));
    }
}

impl vector_pair_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn __vallocate(this: *mut Self, __n: usize) {
        if __n > Self::max_size(this) {
            Self::__throw_length_error();
        }
        let allocation = __allocate_at_least_d5c2_allocator_pair_const_i8_ptr_i32_ref(
            __vector_layout_f3cc::__alloc(&raw mut (*this).__layout_),
            __n,
        );
        __vector_layout_f3cc::__set_layout(&raw mut (*this).__layout_, allocation.ptr, 0, allocation.count);
    }

    #[inline]
    pub unsafe fn __init_with_size_728a(
        this: *mut Self,
        __first: *const pair_const_i8_ptr_i32,
        __last: *const pair_const_i8_ptr_i32,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_noexceptions___destroy_vector);
        __make_exception_guard___destroy_vector(
            &raw mut guard,
            vector_pair_const_i8_ptr_i32___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_7518(this, __first, __last, __n);
        }
        __exception_guard_noexceptions___destroy_vector::__complete(&raw mut guard);
    }
}

impl vector_u8 {
    #[inline]
    pub unsafe fn __init_with_size_u8_ptr_u8_ptr(this: *mut Self, __first: *mut u8, __last: *mut u8, __n: usize) {
        let mut guard = rt::room!(__Cr___exception_guard_noexceptions___destroy_vector_eae69);
        __Cr___make_exception_guard___destroy_vector___destroy_vector_135_062e2(
            &raw mut guard,
            vector_u8___destroy_vector::new(this),
        );
        if __n > 0 {
            Self::__vallocate(this, __n);
            Self::__construct_at_end_u8_ptr_u8_ptr(this, __first, __last, __n);
        }
        __Cr___exception_guard_noexceptions___destroy_vector_eae69::__complete(&raw mut guard);
    }
}

impl vector_unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut unique_ptr_CodeAssemblerLabel) -> __wrap_iter_35e7 {
        __wrap_iter_35e7::new(__p)
    }
}

impl vector_unique_ptr_Block {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut unique_ptr_Block) -> __wrap_iter_unique_ptr_Block_ptr {
        __wrap_iter_unique_ptr_Block_ptr::new(__p)
    }
}

impl vector_unique_ptr_Handler {
    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut unique_ptr_Handler) -> __wrap_iter_unique_ptr_Handler_ptr {
        __wrap_iter_unique_ptr_Handler_ptr::new(__p)
    }
}

impl vector_MachineRepresentation {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut MachineRepresentation,
    ) -> __wrap_iter_MachineRepresentation_ptr {
        __wrap_iter_MachineRepresentation_ptr::new(__p)
    }
}

impl vector_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn __make_iter(
        this: *mut Self,
        __p: *mut *mut CodeAssemblerLabel,
    ) -> __wrap_iter_CodeAssemblerLabel_ptr_ptr {
        __wrap_iter_CodeAssemblerLabel_ptr_ptr::new(__p)
    }
}

impl vector_pair_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn __make_iter_const(
        this: *const Self,
        __p: *const pair_const_i8_ptr_i32,
    ) -> __wrap_iter_const_pair_const_i8_ptr_i32_ptr {
        __wrap_iter_const_pair_const_i8_ptr_i32_ptr::new(__p)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_CodeAssemblerLabel__ConstructTransaction {
    pub __v_: *mut vector_unique_ptr_CodeAssemblerLabel,
    pub __pos_: *mut unique_ptr_CodeAssemblerLabel,
    pub __new_end_: *const unique_ptr_CodeAssemblerLabel,
}

impl rt::Destroy for vector_unique_ptr_CodeAssemblerLabel__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_CodeAssemblerLabel__ConstructTransaction) {
        vector_unique_ptr_CodeAssemblerLabel__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_Block__ConstructTransaction {
    pub __v_: *mut vector_unique_ptr_Block,
    pub __pos_: *mut unique_ptr_Block,
    pub __new_end_: *const unique_ptr_Block,
}

impl rt::Destroy for vector_unique_ptr_Block__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_Block__ConstructTransaction) {
        vector_unique_ptr_Block__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_Handler__ConstructTransaction {
    pub __v_: *mut vector_unique_ptr_Handler,
    pub __pos_: *mut unique_ptr_Handler,
    pub __new_end_: *const unique_ptr_Handler,
}

impl rt::Destroy for vector_unique_ptr_Handler__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_Handler__ConstructTransaction) {
        vector_unique_ptr_Handler__ConstructTransaction::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_CodeAssemblerLabel_ptr__ConstructTransaction {
    pub __v_: *mut vector_CodeAssemblerLabel_ptr,
    pub __pos_: *mut *mut CodeAssemblerLabel,
    pub __new_end_: *const *mut CodeAssemblerLabel,
}

impl rt::Destroy for vector_CodeAssemblerLabel_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_CodeAssemblerLabel_ptr__ConstructTransaction) {
        vector_CodeAssemblerLabel_ptr__ConstructTransaction::dtor(this)
    }
}

impl vector_unique_ptr_CodeAssemblerLabel__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_unique_ptr_CodeAssemblerLabel, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_6c8f::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<unique_ptr_CodeAssemblerLabel>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_unique_ptr_Block__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_unique_ptr_Block, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_unique_ptr_Block_90da::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<unique_ptr_Block>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_unique_ptr_Handler__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_unique_ptr_Handler, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_0ac3::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<unique_ptr_Handler>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_CodeAssemblerLabel_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn new(__v: *mut vector_CodeAssemblerLabel_ptr, __n: usize) -> Self {
        let mut this = Self {
            __v_: __v,
            __pos_: __vector_layout_1819::__end_ptr(&raw mut (*__v).__layout_),
            __new_end_: std::ptr::null::<*mut CodeAssemblerLabel>(),
        };
        this.__new_end_ = this.__pos_.add(__n);
        this
    }
}

impl vector_unique_ptr_CodeAssemblerLabel__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_6c8f::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const unique_ptr_CodeAssemblerLabel != (*this).__new_end_ {}
    }
}

impl vector_unique_ptr_Block__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_unique_ptr_Block_90da::__set_bound_using_pointer(
            &raw mut (*(*this).__v_).__layout_,
            (*this).__pos_,
        );
        if (*this).__pos_ as *const unique_ptr_Block != (*this).__new_end_ {}
    }
}

impl vector_unique_ptr_Handler__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_0ac3::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const unique_ptr_Handler != (*this).__new_end_ {}
    }
}

impl vector_CodeAssemblerLabel_ptr__ConstructTransaction {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __vector_layout_1819::__set_bound_using_pointer(&raw mut (*(*this).__v_).__layout_, (*this).__pos_);
        if (*this).__pos_ as *const *mut CodeAssemblerLabel != (*this).__new_end_ {}
    }
}

impl vector_unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_CodeAssemblerLabel) {
        let mut soon_to_be_end = __vector_layout_6c8f::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_8cad::destroy_unique_ptr_CodeAssemblerLabel_0(
                *__vector_layout_6c8f::__alloc(&raw mut (*this).__layout_),
                __to_address_unique_ptr_CodeAssemblerLabel(soon_to_be_end),
            );
        }
        __vector_layout_6c8f::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_Block {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_Block) {
        let mut soon_to_be_end = __vector_layout_unique_ptr_Block_90da::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_unique_ptr_Block::destroy_unique_ptr_Block_0(
                *__vector_layout_unique_ptr_Block_90da::__alloc(&raw mut (*this).__layout_),
                __to_address_unique_ptr_Block(soon_to_be_end),
            );
        }
        __vector_layout_unique_ptr_Block_90da::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_Handler {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut unique_ptr_Handler) {
        let mut soon_to_be_end = __vector_layout_0ac3::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits_allocator_unique_ptr_Handler::destroy_unique_ptr_Handler_0(
                *__vector_layout_0ac3::__alloc(&raw mut (*this).__layout_),
                __to_address_unique_ptr_Handler(soon_to_be_end),
            );
        }
        __vector_layout_0ac3::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut *mut CodeAssemblerLabel) {
        let mut soon_to_be_end = __vector_layout_1819::__end_ptr(&raw mut (*this).__layout_);
        soon_to_be_end = __new_last;
        __vector_layout_1819::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_unique_ptr_Block {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_unique_ptr_Handler {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn __throw_length_error() -> ! { __Cr___throw_length_error_i8_ptr_ab1ed(c"vector".as_ptr()) }
}

impl vector_pair_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn __add_alignment_assumption_d19e(__p: *const pair_const_i8_ptr_i32) -> *const pair_const_i8_ptr_i32 {
        __p
    }
}

impl vector_unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn __add_alignment_assumption_20dd(
        __p: *mut unique_ptr_CodeAssemblerLabel,
    ) -> *mut unique_ptr_CodeAssemblerLabel {
        __p
    }
}

impl vector_unique_ptr_Block {
    #[inline]
    pub unsafe fn __add_alignment_assumption_unique_ptr_Block_ptr_0(
        __p: *mut unique_ptr_Block,
    ) -> *mut unique_ptr_Block {
        __p
    }
}

impl vector_unique_ptr_Handler {
    #[inline]
    pub unsafe fn __add_alignment_assumption_unique_ptr_Handler_ptr_0(
        __p: *mut unique_ptr_Handler,
    ) -> *mut unique_ptr_Handler {
        __p
    }
}

impl vector_MachineRepresentation {
    #[inline]
    pub unsafe fn __add_alignment_assumption_MachineRepresentation_ptr_0(
        __p: *mut MachineRepresentation,
    ) -> *mut MachineRepresentation {
        __p
    }
}

impl vector_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn __add_alignment_assumption_CodeAssemblerLabel_ptr_ptr_0(
        __p: *mut *mut CodeAssemblerLabel,
    ) -> *mut *mut CodeAssemblerLabel {
        __p
    }
}

impl vector_unique_ptr_CodeAssemblerLabel {
    //  Precondition:  __new_size > capacity()
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_unique_ptr_Block {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_unique_ptr_Handler {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_MachineRepresentation {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }
}

impl vector_pair_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn __construct_at_end_7518(
        this: *mut Self,
        __first: *const pair_const_i8_ptr_i32,
        __last: *const pair_const_i8_ptr_i32,
        __n: usize,
    ) {
        let mut tx = vector_pair_const_i8_ptr_i32__ConstructTransaction::new(this, __n);
        let ___tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_3ade(
            __vector_layout_f3cc::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl vector_MachineRepresentation {
    #[inline]
    pub unsafe fn new_vector_MachineRepresentation_ref(__x: *mut Self) -> Self {
        Self { __layout_: __vector_layout_b8d7::new___vector_layout_b8d7_ref(&raw mut (*__x).__layout_) }
    }
}

impl vector_pair_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_pair_const_i8_ptr_i32(
        this: *mut Self,
        __args: *mut pair_const_i8_ptr_i32,
    ) -> *mut pair_const_i8_ptr_i32 {
        let mut v = rt::room!(__split_buffer_7e35);
        __split_buffer_7e35::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_f3cc::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_e455::end(&raw mut v.base);
        allocator_traits_allocator_pair_const_i8_ptr_i32::construct_d988(
            *__vector_layout_f3cc::__alloc(&raw mut (*this).__layout_),
            __to_address_pair_const_i8_ptr_i32(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_e455::__set_sentinel(&raw mut v.base, end);
        __vector_layout_f3cc::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_unique_ptr_CodeAssemblerLabel(
        this: *mut Self,
        __args: *mut unique_ptr_CodeAssemblerLabel,
    ) -> *mut unique_ptr_CodeAssemblerLabel {
        let mut v = rt::room!(__split_buffer_92ab);
        __split_buffer_92ab::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_6c8f::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_dc73::end(&raw mut v.base);
        allocator_traits_8cad::construct_b5e6(
            *__vector_layout_6c8f::__alloc(&raw mut (*this).__layout_),
            __to_address_unique_ptr_CodeAssemblerLabel(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_dc73::__set_sentinel(&raw mut v.base, end);
        __vector_layout_6c8f::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_unique_ptr_Block {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_unique_ptr_Block(
        this: *mut Self,
        __args: *mut unique_ptr_Block,
    ) -> *mut unique_ptr_Block {
        let mut v = rt::room!(__split_buffer_unique_ptr_Block_a84d);
        __split_buffer_unique_ptr_Block_a84d::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_unique_ptr_Block_90da::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_83ff::end(&raw mut v.base);
        allocator_traits_allocator_unique_ptr_Block::construct_unique_ptr_Block_3aa2(
            *__vector_layout_unique_ptr_Block_90da::__alloc(&raw mut (*this).__layout_),
            __to_address_unique_ptr_Block(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_83ff::__set_sentinel(&raw mut v.base, end);
        __vector_layout_unique_ptr_Block_90da::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_unique_ptr_Handler {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_unique_ptr_Handler(
        this: *mut Self,
        __args: *mut unique_ptr_Handler,
    ) -> *mut unique_ptr_Handler {
        let mut v = rt::room!(__split_buffer_8220);
        __split_buffer_8220::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_0ac3::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_8604::end(&raw mut v.base);
        allocator_traits_allocator_unique_ptr_Handler::construct_5aa4(
            *__vector_layout_0ac3::__alloc(&raw mut (*this).__layout_),
            __to_address_unique_ptr_Handler(end),
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_8604::__set_sentinel(&raw mut v.base, end);
        __vector_layout_0ac3::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_MachineRepresentation {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_MachineRepresentation(
        this: *mut Self,
        __args: *mut MachineRepresentation,
    ) -> *mut MachineRepresentation {
        let mut v = rt::room!(__split_buffer_c302);
        __split_buffer_c302::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_b8d7::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_651d::end(&raw mut v.base);
        allocator_traits_allocator_MachineRepresentation::construct_d082(
            *__vector_layout_b8d7::__alloc(&raw mut (*this).__layout_),
            __to_address_MachineRepresentation(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_651d::__set_sentinel(&raw mut v.base, end);
        __vector_layout_b8d7::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

impl vector_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn __emplace_back_slow_path_CodeAssemblerLabel_ptr(
        this: *mut Self,
        __args: *mut *mut CodeAssemblerLabel,
    ) -> *mut *mut CodeAssemblerLabel {
        let mut v = rt::room!(__split_buffer_0a88);
        __split_buffer_0a88::ctor(
            &raw mut v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_1819::__alloc(&raw mut (*this).__layout_),
        );
        let ___v = rt::guard(&raw mut v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end = __split_buffer_size_layout_e0ff::end(&raw mut v.base);
        allocator_traits_allocator_CodeAssemblerLabel_ptr::construct_96f3(
            *__vector_layout_1819::__alloc(&raw mut (*this).__layout_),
            __to_address_CodeAssemblerLabel_ptr(end),
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_e0ff::__set_sentinel(&raw mut v.base, end);
        __vector_layout_1819::__relocate(&raw mut (*this).__layout_, &raw mut v);
        end
    }
}

// This makes the compiler inline `__else()` if `__cond` is known to be false. Currently LLVM doesn't do that without
// the `__builtin_constant_p`, since it considers `__else` unlikely even through it's known to be run.
// See https://llvm.org/PR154292
#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_2e387(
    __cond: bool,
    __if: vector_unique_ptr_Block_emplace_back_unique_ptr_Block_Lambda_1088,
    __else: vector_unique_ptr_Block_emplace_back_unique_ptr_Block_Lambda_1092,
) {
    if __cond {
        vector_unique_ptr_Block_emplace_back_unique_ptr_Block_Lambda_1088::call(&raw const __if);
    } else {
        vector_unique_ptr_Block_emplace_back_unique_ptr_Block_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_02e16(
    __cond: bool,
    __if: vector_CodeAssemblerLabel_ptr_emplace_back_CodeAssemblerLabel_ptr_Lambda_1088,
    __else: vector_CodeAssemblerLabel_ptr_emplace_back_CodeAssemblerLabel_ptr_Lambda_1092,
) {
    if __cond {
        vector_CodeAssemblerLabel_ptr_emplace_back_CodeAssemblerLabel_ptr_Lambda_1088::call(&raw const __if);
    } else {
        vector_CodeAssemblerLabel_ptr_emplace_back_CodeAssemblerLabel_ptr_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_10ab6(
    __cond: bool,
    __if: vector_unique_ptr_Handler_emplace_back_unique_ptr_Handler_Lambda_1088,
    __else: vector_unique_ptr_Handler_emplace_back_unique_ptr_Handler_Lambda_1092,
) {
    if __cond {
        vector_unique_ptr_Handler_emplace_back_unique_ptr_Handler_Lambda_1088::call(&raw const __if);
    } else {
        vector_unique_ptr_Handler_emplace_back_unique_ptr_Handler_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_53d73(
    __cond: bool,
    __if: vector_MachineRepresentation_emplace_back_MachineRepresentation_Lambda_1088,
    __else: vector_MachineRepresentation_emplace_back_MachineRepresentation_Lambda_1092,
) {
    if __cond {
        vector_MachineRepresentation_emplace_back_MachineRepresentation_Lambda_1088::call(&raw const __if);
    } else {
        vector_MachineRepresentation_emplace_back_MachineRepresentation_Lambda_1092::call(&raw const __else);
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_df8d4(
    __cond: bool,
    __if: vector_unique_ptr_CodeAssemblerLabel_emplace_back_unique_ptr_CodeAssemblerLabel_Lambda_1088,
    __else: vector_unique_ptr_CodeAssemblerLabel_emplace_back_unique_ptr_CodeAssemblerLabel_Lambda_1092,
) {
    if __cond {
        vector_unique_ptr_CodeAssemblerLabel_emplace_back_unique_ptr_CodeAssemblerLabel_Lambda_1088::call(
            &raw const __if,
        );
    } else {
        vector_unique_ptr_CodeAssemblerLabel_emplace_back_unique_ptr_CodeAssemblerLabel_Lambda_1092::call(
            &raw const __else,
        );
    }
}

#[inline]
pub unsafe fn __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_6efc4(
    __cond: bool,
    __if: vector_pair_const_i8_ptr_i32_emplace_back_pair_const_i8_ptr_i32_Lambda_1088,
    __else: vector_pair_const_i8_ptr_i32_emplace_back_pair_const_i8_ptr_i32_Lambda_1092,
) {
    if __cond {
        vector_pair_const_i8_ptr_i32_emplace_back_pair_const_i8_ptr_i32_Lambda_1088::call(&raw const __if);
    } else {
        vector_pair_const_i8_ptr_i32_emplace_back_pair_const_i8_ptr_i32_Lambda_1092::call(&raw const __else);
    }
}

impl vector_pair_const_i8_ptr_i32 {
    #[inline]
    pub unsafe fn emplace_back_pair_const_i8_ptr_i32(
        this: *mut Self,
        __args: *mut pair_const_i8_ptr_i32,
    ) -> *mut pair_const_i8_ptr_i32 {
        let mut end = __vector_layout_f3cc::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_6efc4(
            Self::size(this) != Self::capacity(this),
            vector_pair_const_i8_ptr_i32_emplace_back_pair_const_i8_ptr_i32_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_pair_const_i8_ptr_i32_emplace_back_pair_const_i8_ptr_i32_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_f3cc::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_unique_ptr_CodeAssemblerLabel {
    #[inline]
    pub unsafe fn emplace_back_unique_ptr_CodeAssemblerLabel(
        this: *mut Self,
        __args: *mut unique_ptr_CodeAssemblerLabel,
    ) -> *mut unique_ptr_CodeAssemblerLabel {
        let mut end = __vector_layout_6c8f::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_df8d4(
            Self::size(this) != Self::capacity(this),
            vector_unique_ptr_CodeAssemblerLabel_emplace_back_unique_ptr_CodeAssemblerLabel_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_unique_ptr_CodeAssemblerLabel_emplace_back_unique_ptr_CodeAssemblerLabel_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_6c8f::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_unique_ptr_Block {
    #[inline]
    pub unsafe fn emplace_back_unique_ptr_Block(
        this: *mut Self,
        __args: *mut unique_ptr_Block,
    ) -> *mut unique_ptr_Block {
        let mut end = __vector_layout_unique_ptr_Block_90da::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_2e387(
            Self::size(this) != Self::capacity(this),
            vector_unique_ptr_Block_emplace_back_unique_ptr_Block_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_unique_ptr_Block_emplace_back_unique_ptr_Block_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_unique_ptr_Block_90da::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_unique_ptr_Handler {
    #[inline]
    pub unsafe fn emplace_back_unique_ptr_Handler(
        this: *mut Self,
        __args: *mut unique_ptr_Handler,
    ) -> *mut unique_ptr_Handler {
        let mut end = __vector_layout_0ac3::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_10ab6(
            Self::size(this) != Self::capacity(this),
            vector_unique_ptr_Handler_emplace_back_unique_ptr_Handler_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_unique_ptr_Handler_emplace_back_unique_ptr_Handler_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_0ac3::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_MachineRepresentation {
    #[inline]
    pub unsafe fn emplace_back_MachineRepresentation(
        this: *mut Self,
        __args: *mut MachineRepresentation,
    ) -> *mut MachineRepresentation {
        let mut end = __vector_layout_b8d7::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_53d73(
            Self::size(this) != Self::capacity(this),
            vector_MachineRepresentation_emplace_back_MachineRepresentation_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_MachineRepresentation_emplace_back_MachineRepresentation_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_b8d7::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

impl vector_CodeAssemblerLabel_ptr {
    #[inline]
    pub unsafe fn emplace_back_CodeAssemblerLabel_ptr(
        this: *mut Self,
        __args: *mut *mut CodeAssemblerLabel,
    ) -> *mut *mut CodeAssemblerLabel {
        let mut end = __vector_layout_1819::__end_ptr(&raw mut (*this).__layout_);
        __Cr___if_likely_else_Lambda_Lambda_bool_Lambda_Lambda_1067_02e16(
            Self::size(this) != Self::capacity(this),
            vector_CodeAssemblerLabel_ptr_emplace_back_CodeAssemblerLabel_ptr_Lambda_1088 {
                __args,
                this_: this,
                __end: &raw mut end,
            },
            vector_CodeAssemblerLabel_ptr_emplace_back_CodeAssemblerLabel_ptr_Lambda_1092 {
                __end: &raw mut end,
                __args,
                this_: this,
            },
        );
        __vector_layout_1819::__set_bound_using_pointer(&raw mut (*this).__layout_, end);
        Self::back(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_Block_emplace_back_unique_ptr_Block_Lambda_1088 {
    pub __args: *mut unique_ptr_Block,
    pub this_: *mut vector_unique_ptr_Block,
    pub __end: *mut *mut unique_ptr_Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_Handler_emplace_back_unique_ptr_Handler_Lambda_1088 {
    pub __args: *mut unique_ptr_Handler,
    pub this_: *mut vector_unique_ptr_Handler,
    pub __end: *mut *mut unique_ptr_Handler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_pair_const_i8_ptr_i32_emplace_back_pair_const_i8_ptr_i32_Lambda_1088 {
    pub __args: *mut pair_const_i8_ptr_i32,
    pub this_: *mut vector_pair_const_i8_ptr_i32,
    pub __end: *mut *mut pair_const_i8_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_MachineRepresentation_emplace_back_MachineRepresentation_Lambda_1088 {
    pub __args: *mut MachineRepresentation,
    pub this_: *mut vector_MachineRepresentation,
    pub __end: *mut *mut MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_CodeAssemblerLabel_emplace_back_unique_ptr_CodeAssemblerLabel_Lambda_1088 {
    pub __args: *mut unique_ptr_CodeAssemblerLabel,
    pub this_: *mut vector_unique_ptr_CodeAssemblerLabel,
    pub __end: *mut *mut unique_ptr_CodeAssemblerLabel,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_CodeAssemblerLabel_ptr_emplace_back_CodeAssemblerLabel_ptr_Lambda_1088 {
    pub __args: *mut *mut CodeAssemblerLabel,
    pub this_: *mut vector_CodeAssemblerLabel_ptr,
    pub __end: *mut *mut *mut CodeAssemblerLabel,
}

impl vector_pair_const_i8_ptr_i32_emplace_back_pair_const_i8_ptr_i32_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_pair_const_i8_ptr_i32::__emplace_back_assume_capacity_pair_const_i8_ptr_i32(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_unique_ptr_CodeAssemblerLabel_emplace_back_unique_ptr_CodeAssemblerLabel_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_unique_ptr_CodeAssemblerLabel::__emplace_back_assume_capacity_unique_ptr_CodeAssemblerLabel(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_unique_ptr_Block_emplace_back_unique_ptr_Block_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_unique_ptr_Block::__emplace_back_assume_capacity_unique_ptr_Block((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_unique_ptr_Handler_emplace_back_unique_ptr_Handler_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_unique_ptr_Handler::__emplace_back_assume_capacity_unique_ptr_Handler((*this).this_, (*this).__args);
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_MachineRepresentation_emplace_back_MachineRepresentation_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_MachineRepresentation::__emplace_back_assume_capacity_MachineRepresentation(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

impl vector_CodeAssemblerLabel_ptr_emplace_back_CodeAssemblerLabel_ptr_Lambda_1088 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        vector_CodeAssemblerLabel_ptr::__emplace_back_assume_capacity_CodeAssemblerLabel_ptr(
            (*this).this_,
            (*this).__args,
        );
        *(*this).__end = (*(*this).__end).add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_Block_emplace_back_unique_ptr_Block_Lambda_1092 {
    pub __end: *mut *mut unique_ptr_Block,
    pub __args: *mut unique_ptr_Block,
    pub this_: *mut vector_unique_ptr_Block,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_Handler_emplace_back_unique_ptr_Handler_Lambda_1092 {
    pub __end: *mut *mut unique_ptr_Handler,
    pub __args: *mut unique_ptr_Handler,
    pub this_: *mut vector_unique_ptr_Handler,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_pair_const_i8_ptr_i32_emplace_back_pair_const_i8_ptr_i32_Lambda_1092 {
    pub __end: *mut *mut pair_const_i8_ptr_i32,
    pub __args: *mut pair_const_i8_ptr_i32,
    pub this_: *mut vector_pair_const_i8_ptr_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_MachineRepresentation_emplace_back_MachineRepresentation_Lambda_1092 {
    pub __end: *mut *mut MachineRepresentation,
    pub __args: *mut MachineRepresentation,
    pub this_: *mut vector_MachineRepresentation,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_unique_ptr_CodeAssemblerLabel_emplace_back_unique_ptr_CodeAssemblerLabel_Lambda_1092 {
    pub __end: *mut *mut unique_ptr_CodeAssemblerLabel,
    pub __args: *mut unique_ptr_CodeAssemblerLabel,
    pub this_: *mut vector_unique_ptr_CodeAssemblerLabel,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_CodeAssemblerLabel_ptr_emplace_back_CodeAssemblerLabel_ptr_Lambda_1092 {
    pub __end: *mut *mut *mut CodeAssemblerLabel,
    pub __args: *mut *mut CodeAssemblerLabel,
    pub this_: *mut vector_CodeAssemblerLabel_ptr,
}

impl vector_pair_const_i8_ptr_i32_emplace_back_pair_const_i8_ptr_i32_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_pair_const_i8_ptr_i32::__emplace_back_slow_path_pair_const_i8_ptr_i32((*this).this_, (*this).__args);
    }
}

impl vector_unique_ptr_CodeAssemblerLabel_emplace_back_unique_ptr_CodeAssemblerLabel_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_unique_ptr_CodeAssemblerLabel::__emplace_back_slow_path_unique_ptr_CodeAssemblerLabel(
            (*this).this_,
            (*this).__args,
        );
    }
}

impl vector_unique_ptr_Block_emplace_back_unique_ptr_Block_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_unique_ptr_Block::__emplace_back_slow_path_unique_ptr_Block((*this).this_, (*this).__args);
    }
}

impl vector_unique_ptr_Handler_emplace_back_unique_ptr_Handler_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_unique_ptr_Handler::__emplace_back_slow_path_unique_ptr_Handler((*this).this_, (*this).__args);
    }
}

impl vector_MachineRepresentation_emplace_back_MachineRepresentation_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end =
            vector_MachineRepresentation::__emplace_back_slow_path_MachineRepresentation((*this).this_, (*this).__args);
    }
}

impl vector_CodeAssemblerLabel_ptr_emplace_back_CodeAssemblerLabel_ptr_Lambda_1092 {
    #[inline]
    pub unsafe fn call(this: *const Self) {
        *(*this).__end = vector_CodeAssemblerLabel_ptr::__emplace_back_slow_path_CodeAssemblerLabel_ptr(
            (*this).this_,
            (*this).__args,
        );
    }
}
