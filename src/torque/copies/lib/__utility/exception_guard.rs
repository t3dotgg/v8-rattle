//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/exception_guard.h

use crate::copies::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_17d7, _AllocatorDestroyRangeReverse_allocator_string_string_ptr,
};
use crate::lib::__vector::vector::{
    vector_pair_string_string___destroy_vector, vector_string___destroy_vector, vector_usize___destroy_vector,
};
use crate::src::torque::copies::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_0965, _AllocatorDestroyRangeReverse_0ac5, _AllocatorDestroyRangeReverse_0e26,
    _AllocatorDestroyRangeReverse_2935, _AllocatorDestroyRangeReverse_40bd, _AllocatorDestroyRangeReverse_6ada,
    _AllocatorDestroyRangeReverse_7652, _AllocatorDestroyRangeReverse_7fb3, _AllocatorDestroyRangeReverse_80ea,
    _AllocatorDestroyRangeReverse_8d96, _AllocatorDestroyRangeReverse_9be8, _AllocatorDestroyRangeReverse_9d57,
    _AllocatorDestroyRangeReverse_a3a9, _AllocatorDestroyRangeReverse_a9cb, _AllocatorDestroyRangeReverse_acf6,
    _AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr,
    _AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr, _AllocatorDestroyRangeReverse_allocator_Field_Field_ptr,
    _AllocatorDestroyRangeReverse_d905, _AllocatorDestroyRangeReverse_e252, _AllocatorDestroyRangeReverse_eb67,
    _AllocatorDestroyRangeReverse_ed95,
};
use crate::src::torque::copies::lib::__vector::vector::{
    GenericParameters___destroy_vector, LabelDeclarationVector___destroy_vector,
    vector_Binding_LocalLabel_ptr___destroy_vector, vector_Block_ptr___destroy_vector,
    vector_ConditionalAnnotation___destroy_vector, vector_Declarable_ptr___destroy_vector,
    vector_Declaration_ptr___destroy_vector, vector_DefinitionLocation___destroy_vector,
    vector_Expression_ptr___destroy_vector, vector_Identifier_ptr___destroy_vector,
    vector_Statement_ptr___destroy_vector, vector_Symbol_ptr___destroy_vector,
    vector_TemplateParameter___destroy_vector, vector_TypeChecker___destroy_vector,
    vector_TypeExpression_ptr___destroy_vector, vector_VisitResult___destroy_vector,
    vector_const_JsonObject_ptr___destroy_vector, vector_const_Type_ptr___destroy_vector,
    vector_optional_const_Type_ptr___destroy_vector, vector_pair_GenericCallable_ptr_string___destroy_vector,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_54c9 {
    pub __rollback_: _AllocatorDestroyRangeReverse_17d7,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_54c9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_54c9) { __exception_guard_exceptions_54c9::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_6585 {
    pub __rollback_: _AllocatorDestroyRangeReverse_a3a9,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_6585 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_6585) { __exception_guard_exceptions_6585::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_b9ae {
    pub __rollback_: _AllocatorDestroyRangeReverse_7652,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_b9ae {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_b9ae) { __exception_guard_exceptions_b9ae::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_0ec0 {
    pub __rollback_: _AllocatorDestroyRangeReverse_allocator_string_string_ptr,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_0ec0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_0ec0) { __exception_guard_exceptions_0ec0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_9842 {
    pub __rollback_: _AllocatorDestroyRangeReverse_0e26,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_9842 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_9842) { __exception_guard_exceptions_9842::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_4a56 {
    pub __rollback_: _AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_4a56 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_4a56) { __exception_guard_exceptions_4a56::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_340f {
    pub __rollback_: _AllocatorDestroyRangeReverse_2935,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_340f {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_340f) { __exception_guard_exceptions_340f::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_964e {
    pub __rollback_: _AllocatorDestroyRangeReverse_9be8,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_964e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_964e) { __exception_guard_exceptions_964e::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_8a0b {
    pub __rollback_: _AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_8a0b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_8a0b) { __exception_guard_exceptions_8a0b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_a36b {
    pub __rollback_: _AllocatorDestroyRangeReverse_a9cb,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_a36b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_a36b) { __exception_guard_exceptions_a36b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_8247 {
    pub __rollback_: _AllocatorDestroyRangeReverse_9d57,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_8247 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_8247) { __exception_guard_exceptions_8247::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_bcbd {
    pub __rollback_: _AllocatorDestroyRangeReverse_allocator_Field_Field_ptr,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_bcbd {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_bcbd) { __exception_guard_exceptions_bcbd::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_001d {
    pub __rollback_: _AllocatorDestroyRangeReverse_eb67,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_001d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_001d) { __exception_guard_exceptions_001d::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_a860 {
    pub __rollback_: _AllocatorDestroyRangeReverse_acf6,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_a860 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_a860) { __exception_guard_exceptions_a860::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_abc2 {
    pub __rollback_: _AllocatorDestroyRangeReverse_e252,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_abc2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_abc2) { __exception_guard_exceptions_abc2::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_8b16 {
    pub __rollback_: _AllocatorDestroyRangeReverse_80ea,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_8b16 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_8b16) { __exception_guard_exceptions_8b16::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_952b {
    pub __rollback_: _AllocatorDestroyRangeReverse_40bd,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_952b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_952b) { __exception_guard_exceptions_952b::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_2e44 {
    pub __rollback_: _AllocatorDestroyRangeReverse_d905,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_2e44 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_2e44) { __exception_guard_exceptions_2e44::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_65a3 {
    pub __rollback_: _AllocatorDestroyRangeReverse_7fb3,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_65a3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_65a3) { __exception_guard_exceptions_65a3::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_b514 {
    pub __rollback_: _AllocatorDestroyRangeReverse_8d96,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_b514 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_b514) { __exception_guard_exceptions_b514::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_ebb0 {
    pub __rollback_: _AllocatorDestroyRangeReverse_0ac5,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_ebb0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_ebb0) { __exception_guard_exceptions_ebb0::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_38ce {
    pub __rollback_: _AllocatorDestroyRangeReverse_ed95,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_38ce {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_38ce) { __exception_guard_exceptions_38ce::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_ab63 {
    pub __rollback_: _AllocatorDestroyRangeReverse_0965,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_ab63 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_ab63) { __exception_guard_exceptions_ab63::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __exception_guard_exceptions_9d08 {
    pub __rollback_: _AllocatorDestroyRangeReverse_6ada,
    pub __completed_: bool,
}

impl rt::Destroy for __exception_guard_exceptions_9d08 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions_9d08) { __exception_guard_exceptions_9d08::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_c4329 {
    pub __rollback_: vector_const_JsonObject_ptr___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_c4329 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_c4329) {
        __Cr___exception_guard_exceptions___destroy_vector_c4329::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_27e25 {
    pub __rollback_: vector_const_Type_ptr___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_27e25 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_27e25) {
        __Cr___exception_guard_exceptions___destroy_vector_27e25::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_40d79 {
    pub __rollback_: vector_optional_const_Type_ptr___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_40d79 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_40d79) {
        __Cr___exception_guard_exceptions___destroy_vector_40d79::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_6a5dd {
    pub __rollback_: vector_pair_string_string___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_6a5dd {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_6a5dd) {
        __Cr___exception_guard_exceptions___destroy_vector_6a5dd::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_4abc1 {
    pub __rollback_: vector_pair_GenericCallable_ptr_string___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_4abc1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_4abc1) {
        __Cr___exception_guard_exceptions___destroy_vector_4abc1::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_37f5e {
    pub __rollback_: vector_string___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_37f5e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_37f5e) {
        __Cr___exception_guard_exceptions___destroy_vector_37f5e::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_fd72a {
    pub __rollback_: vector_usize___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_fd72a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_fd72a) {
        __Cr___exception_guard_exceptions___destroy_vector_fd72a::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_94419 {
    pub __rollback_: vector_Binding_LocalLabel_ptr___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_94419 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_94419) {
        __Cr___exception_guard_exceptions___destroy_vector_94419::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_bd829 {
    pub __rollback_: vector_Block_ptr___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_bd829 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_bd829) {
        __Cr___exception_guard_exceptions___destroy_vector_bd829::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_d1150 {
    pub __rollback_: vector_ConditionalAnnotation___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_d1150 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_d1150) {
        __Cr___exception_guard_exceptions___destroy_vector_d1150::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_63a6d {
    pub __rollback_: vector_Declarable_ptr___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_63a6d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_63a6d) {
        __Cr___exception_guard_exceptions___destroy_vector_63a6d::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_ab445 {
    pub __rollback_: vector_Declaration_ptr___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_ab445 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_ab445) {
        __Cr___exception_guard_exceptions___destroy_vector_ab445::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_c26ad {
    pub __rollback_: vector_DefinitionLocation___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_c26ad {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_c26ad) {
        __Cr___exception_guard_exceptions___destroy_vector_c26ad::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_caffb {
    pub __rollback_: vector_Expression_ptr___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_caffb {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_caffb) {
        __Cr___exception_guard_exceptions___destroy_vector_caffb::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_08562 {
    pub __rollback_: GenericParameters___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_08562 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_08562) {
        __Cr___exception_guard_exceptions___destroy_vector_08562::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_6d48d {
    pub __rollback_: vector_Identifier_ptr___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_6d48d {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_6d48d) {
        __Cr___exception_guard_exceptions___destroy_vector_6d48d::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_8ce28 {
    pub __rollback_: LabelDeclarationVector___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_8ce28 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_8ce28) {
        __Cr___exception_guard_exceptions___destroy_vector_8ce28::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_31a6b {
    pub __rollback_: vector_Statement_ptr___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_31a6b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_31a6b) {
        __Cr___exception_guard_exceptions___destroy_vector_31a6b::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_69196 {
    pub __rollback_: vector_Symbol_ptr___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_69196 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_69196) {
        __Cr___exception_guard_exceptions___destroy_vector_69196::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_fa91b {
    pub __rollback_: vector_TypeChecker___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_fa91b {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_fa91b) {
        __Cr___exception_guard_exceptions___destroy_vector_fa91b::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_08a48 {
    pub __rollback_: vector_TypeExpression_ptr___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_08a48 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_08a48) {
        __Cr___exception_guard_exceptions___destroy_vector_08a48::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_80a1e {
    pub __rollback_: vector_VisitResult___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_80a1e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_80a1e) {
        __Cr___exception_guard_exceptions___destroy_vector_80a1e::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __Cr___exception_guard_exceptions___destroy_vector_1d1ff {
    pub __rollback_: vector_TemplateParameter___destroy_vector,
    pub __completed_: bool,
}

impl rt::Destroy for __Cr___exception_guard_exceptions___destroy_vector_1d1ff {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr___exception_guard_exceptions___destroy_vector_1d1ff) {
        __Cr___exception_guard_exceptions___destroy_vector_1d1ff::dtor(this)
    }
}

impl __exception_guard_exceptions_54c9 {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_17d7) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_6585 {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_a3a9) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_b9ae {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_7652) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_0ec0 {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_allocator_string_string_ptr) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_9842 {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_0e26) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_4a56 {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_340f {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_2935) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_964e {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_9be8) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_8a0b {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_a36b {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_a9cb) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_8247 {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_9d57) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_bcbd {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_allocator_Field_Field_ptr) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_001d {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_eb67) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_a860 {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_acf6) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_abc2 {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_e252) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_8b16 {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_80ea) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_952b {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_40bd) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_2e44 {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_d905) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_65a3 {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_7fb3) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_b514 {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_8d96) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_ebb0 {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_0ac5) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_38ce {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_ed95) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_ab63 {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_0965) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_9d08 {
    #[inline]
    pub unsafe fn new(__rollback: _AllocatorDestroyRangeReverse_6ada) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_c4329 {
    #[inline]
    pub unsafe fn new(__rollback: vector_const_JsonObject_ptr___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_27e25 {
    #[inline]
    pub unsafe fn new(__rollback: vector_const_Type_ptr___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_40d79 {
    #[inline]
    pub unsafe fn new(__rollback: vector_optional_const_Type_ptr___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_6a5dd {
    #[inline]
    pub unsafe fn new(__rollback: vector_pair_string_string___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_4abc1 {
    #[inline]
    pub unsafe fn new(__rollback: vector_pair_GenericCallable_ptr_string___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_37f5e {
    #[inline]
    pub unsafe fn new(__rollback: vector_string___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_fd72a {
    #[inline]
    pub unsafe fn new(__rollback: vector_usize___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_94419 {
    #[inline]
    pub unsafe fn new(__rollback: vector_Binding_LocalLabel_ptr___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_bd829 {
    #[inline]
    pub unsafe fn new(__rollback: vector_Block_ptr___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_d1150 {
    #[inline]
    pub unsafe fn new(__rollback: vector_ConditionalAnnotation___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_63a6d {
    #[inline]
    pub unsafe fn new(__rollback: vector_Declarable_ptr___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_ab445 {
    #[inline]
    pub unsafe fn new(__rollback: vector_Declaration_ptr___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_c26ad {
    #[inline]
    pub unsafe fn new(__rollback: vector_DefinitionLocation___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_caffb {
    #[inline]
    pub unsafe fn new(__rollback: vector_Expression_ptr___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_08562 {
    #[inline]
    pub unsafe fn new(__rollback: GenericParameters___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_6d48d {
    #[inline]
    pub unsafe fn new(__rollback: vector_Identifier_ptr___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_8ce28 {
    #[inline]
    pub unsafe fn new(__rollback: LabelDeclarationVector___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_31a6b {
    #[inline]
    pub unsafe fn new(__rollback: vector_Statement_ptr___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_69196 {
    #[inline]
    pub unsafe fn new(__rollback: vector_Symbol_ptr___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_fa91b {
    #[inline]
    pub unsafe fn new(__rollback: vector_TypeChecker___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_08a48 {
    #[inline]
    pub unsafe fn new(__rollback: vector_TypeExpression_ptr___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_80a1e {
    #[inline]
    pub unsafe fn new(__rollback: vector_VisitResult___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_1d1ff {
    #[inline]
    pub unsafe fn new(__rollback: vector_TemplateParameter___destroy_vector) -> Self {
        Self { __rollback_: __rollback, __completed_: false }
    }
}

impl __exception_guard_exceptions_54c9 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_6585 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_b9ae {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_0ec0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_9842 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_4a56 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_340f {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_964e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_8a0b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_a36b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_8247 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_bcbd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_001d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_a860 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_abc2 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_8b16 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_952b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_2e44 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_65a3 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_b514 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_ebb0 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_38ce {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_ab63 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_9d08 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_c4329 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_27e25 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_40d79 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_6a5dd {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_4abc1 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_37f5e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_fd72a {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_94419 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_bd829 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_d1150 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_63a6d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_ab445 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_c26ad {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_caffb {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_08562 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_6d48d {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_8ce28 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_31a6b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_69196 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_fa91b {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_08a48 {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_80a1e {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __Cr___exception_guard_exceptions___destroy_vector_1d1ff {
    #[inline]
    pub unsafe fn __complete(this: *mut Self) { (*this).__completed_ = true; }
}

impl __exception_guard_exceptions_54c9 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_17d7::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_6585 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_a3a9::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_b9ae {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_7652::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_0ec0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_allocator_string_string_ptr::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_9842 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_0e26::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_4a56 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_340f {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_2935::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_964e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_9be8::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_8a0b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_a36b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_a9cb::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_8247 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_9d57::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_bcbd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_allocator_Field_Field_ptr::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_001d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_eb67::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_a860 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_acf6::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_abc2 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_e252::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_8b16 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_80ea::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_952b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_40bd::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_2e44 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_d905::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_65a3 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_7fb3::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_b514 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_8d96::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_ebb0 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_0ac5::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_38ce {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_ed95::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_ab63 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_0965::call(&raw const (*this).__rollback_);
        }
    }
}

impl __exception_guard_exceptions_9d08 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            _AllocatorDestroyRangeReverse_6ada::call(&raw const (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_c4329 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            vector_const_JsonObject_ptr___destroy_vector::call(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_27e25 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            vector_const_Type_ptr___destroy_vector::call(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_40d79 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            vector_optional_const_Type_ptr___destroy_vector::call(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_6a5dd {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            vector_pair_string_string___destroy_vector::__Cr_call_51fb6(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_4abc1 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            vector_pair_GenericCallable_ptr_string___destroy_vector::call(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_37f5e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            vector_string___destroy_vector::__Cr_call_5d0fe(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_fd72a {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            vector_usize___destroy_vector::__Cr_call_75097(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_94419 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            vector_Binding_LocalLabel_ptr___destroy_vector::call(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_bd829 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            vector_Block_ptr___destroy_vector::call(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_d1150 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            vector_ConditionalAnnotation___destroy_vector::call(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_63a6d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            vector_Declarable_ptr___destroy_vector::call(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_ab445 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            vector_Declaration_ptr___destroy_vector::call(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_c26ad {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            vector_DefinitionLocation___destroy_vector::call(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_caffb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            vector_Expression_ptr___destroy_vector::call(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_08562 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            GenericParameters___destroy_vector::call(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_6d48d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            vector_Identifier_ptr___destroy_vector::call(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_8ce28 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            LabelDeclarationVector___destroy_vector::call(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_31a6b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            vector_Statement_ptr___destroy_vector::call(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_69196 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            vector_Symbol_ptr___destroy_vector::call(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_fa91b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            vector_TypeChecker___destroy_vector::call(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_08a48 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            vector_TypeExpression_ptr___destroy_vector::call(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_80a1e {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            vector_VisitResult___destroy_vector::call(&raw mut (*this).__rollback_);
        }
    }
}

impl __Cr___exception_guard_exceptions___destroy_vector_1d1ff {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*this).__completed_ {
            vector_TemplateParameter___destroy_vector::call(&raw mut (*this).__rollback_);
        }
    }
}

#[inline]
pub unsafe fn __make_exception_guard_ee65(
    ret: *mut __exception_guard_exceptions_54c9,
    __rollback: _AllocatorDestroyRangeReverse_17d7,
) {
    *ret = __exception_guard_exceptions_54c9::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_391a(
    ret: *mut __exception_guard_exceptions_6585,
    __rollback: _AllocatorDestroyRangeReverse_a3a9,
) {
    *ret = __exception_guard_exceptions_6585::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_2817(
    ret: *mut __exception_guard_exceptions_b9ae,
    __rollback: _AllocatorDestroyRangeReverse_7652,
) {
    *ret = __exception_guard_exceptions_b9ae::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_92f3(
    ret: *mut __exception_guard_exceptions_0ec0,
    __rollback: _AllocatorDestroyRangeReverse_allocator_string_string_ptr,
) {
    *ret = __exception_guard_exceptions_0ec0::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_0545(
    ret: *mut __exception_guard_exceptions_9842,
    __rollback: _AllocatorDestroyRangeReverse_0e26,
) {
    *ret = __exception_guard_exceptions_9842::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_e2fa(
    ret: *mut __exception_guard_exceptions_4a56,
    __rollback: _AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr,
) {
    *ret = __exception_guard_exceptions_4a56::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_2447(
    ret: *mut __exception_guard_exceptions_340f,
    __rollback: _AllocatorDestroyRangeReverse_2935,
) {
    *ret = __exception_guard_exceptions_340f::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_eabe(
    ret: *mut __exception_guard_exceptions_964e,
    __rollback: _AllocatorDestroyRangeReverse_9be8,
) {
    *ret = __exception_guard_exceptions_964e::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_302b(
    ret: *mut __exception_guard_exceptions_8a0b,
    __rollback: _AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr,
) {
    *ret = __exception_guard_exceptions_8a0b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_1edc(
    ret: *mut __exception_guard_exceptions_a36b,
    __rollback: _AllocatorDestroyRangeReverse_a9cb,
) {
    *ret = __exception_guard_exceptions_a36b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_b44a(
    ret: *mut __exception_guard_exceptions_8247,
    __rollback: _AllocatorDestroyRangeReverse_9d57,
) {
    *ret = __exception_guard_exceptions_8247::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_f9b4(
    ret: *mut __exception_guard_exceptions_bcbd,
    __rollback: _AllocatorDestroyRangeReverse_allocator_Field_Field_ptr,
) {
    *ret = __exception_guard_exceptions_bcbd::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_d27a(
    ret: *mut __exception_guard_exceptions_001d,
    __rollback: _AllocatorDestroyRangeReverse_eb67,
) {
    *ret = __exception_guard_exceptions_001d::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_f541(
    ret: *mut __exception_guard_exceptions_a860,
    __rollback: _AllocatorDestroyRangeReverse_acf6,
) {
    *ret = __exception_guard_exceptions_a860::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_d23e(
    ret: *mut __exception_guard_exceptions_abc2,
    __rollback: _AllocatorDestroyRangeReverse_e252,
) {
    *ret = __exception_guard_exceptions_abc2::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_027b(
    ret: *mut __exception_guard_exceptions_8b16,
    __rollback: _AllocatorDestroyRangeReverse_80ea,
) {
    *ret = __exception_guard_exceptions_8b16::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_a424(
    ret: *mut __exception_guard_exceptions_952b,
    __rollback: _AllocatorDestroyRangeReverse_40bd,
) {
    *ret = __exception_guard_exceptions_952b::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_19c7(
    ret: *mut __exception_guard_exceptions_2e44,
    __rollback: _AllocatorDestroyRangeReverse_d905,
) {
    *ret = __exception_guard_exceptions_2e44::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_43f0(
    ret: *mut __exception_guard_exceptions_65a3,
    __rollback: _AllocatorDestroyRangeReverse_7fb3,
) {
    *ret = __exception_guard_exceptions_65a3::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_181e(
    ret: *mut __exception_guard_exceptions_b514,
    __rollback: _AllocatorDestroyRangeReverse_8d96,
) {
    *ret = __exception_guard_exceptions_b514::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_8e2b(
    ret: *mut __exception_guard_exceptions_ebb0,
    __rollback: _AllocatorDestroyRangeReverse_0ac5,
) {
    *ret = __exception_guard_exceptions_ebb0::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_90e0(
    ret: *mut __exception_guard_exceptions_38ce,
    __rollback: _AllocatorDestroyRangeReverse_ed95,
) {
    *ret = __exception_guard_exceptions_38ce::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_9588(
    ret: *mut __exception_guard_exceptions_ab63,
    __rollback: _AllocatorDestroyRangeReverse_0965,
) {
    *ret = __exception_guard_exceptions_ab63::new(__rollback);
}

#[inline]
pub unsafe fn __make_exception_guard_cab6(
    ret: *mut __exception_guard_exceptions_9d08,
    __rollback: _AllocatorDestroyRangeReverse_6ada,
) {
    *ret = __exception_guard_exceptions_9d08::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_c633c(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_c4329,
    __rollback: vector_const_JsonObject_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_c4329::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_bbf12(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_27e25,
    __rollback: vector_const_Type_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_27e25::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_6517f(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_40d79,
    __rollback: vector_optional_const_Type_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_40d79::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_45b9a(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_6a5dd,
    __rollback: vector_pair_string_string___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_6a5dd::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_e2712(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_4abc1,
    __rollback: vector_pair_GenericCallable_ptr_string___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_4abc1::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_b4a6b(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_37f5e,
    __rollback: vector_string___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_37f5e::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_7a7f3(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_fd72a,
    __rollback: vector_usize___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_fd72a::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_963e2(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_94419,
    __rollback: vector_Binding_LocalLabel_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_94419::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_5c4dc(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_bd829,
    __rollback: vector_Block_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_bd829::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_993ef(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_d1150,
    __rollback: vector_ConditionalAnnotation___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_d1150::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_6dc92(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_63a6d,
    __rollback: vector_Declarable_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_63a6d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_94dca(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_ab445,
    __rollback: vector_Declaration_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_ab445::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_29b6a(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_c26ad,
    __rollback: vector_DefinitionLocation___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_c26ad::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_41a10(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_caffb,
    __rollback: vector_Expression_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_caffb::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_91dc4(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_08562,
    __rollback: GenericParameters___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_08562::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_acae3(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_6d48d,
    __rollback: vector_Identifier_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_6d48d::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_cf4cb(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_8ce28,
    __rollback: LabelDeclarationVector___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_8ce28::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_9aa99(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_31a6b,
    __rollback: vector_Statement_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_31a6b::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_53c5c(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_69196,
    __rollback: vector_Symbol_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_69196::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_b5a72(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_fa91b,
    __rollback: vector_TypeChecker___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_fa91b::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_58216(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_08a48,
    __rollback: vector_TypeExpression_ptr___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_08a48::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_7e4ec(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_80a1e,
    __rollback: vector_VisitResult___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_80a1e::new(__rollback);
}

#[inline]
pub unsafe fn __Cr___make_exception_guard___destroy_vector___destroy_vector_135_65990(
    ret: *mut __Cr___exception_guard_exceptions___destroy_vector_1d1ff,
    __rollback: vector_TemplateParameter___destroy_vector,
) {
    *ret = __Cr___exception_guard_exceptions___destroy_vector_1d1ff::new(__rollback);
}
