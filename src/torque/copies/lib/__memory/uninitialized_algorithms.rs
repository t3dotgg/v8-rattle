// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/uninitialized_algorithms.h

use crate::lib::__algorithm::unwrap_iter::{__Cr___rewrap_iter_T_T_75_3dc93, __Cr___unwrap_iter_T_62_5a597};
use crate::lib::__algorithm::unwrap_range::{
    __Cr___unwrap_range_T_T_35_4158b, __Cr___unwrap_range_T_T_35_8a49b, __Cr___unwrap_range_T_T_35_8c377,
};
use crate::lib::__iterator::reverse_iterator::{
    __Cr_op_ne_T_T_222_5f9c1, reverse_iterator, reverse_iterator___wrap_iter_string_ptr,
};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_allocator_string};
use crate::lib::__memory::uninitialized_algorithms::{
    _AllocatorDestroyRangeReverse_0965, _AllocatorDestroyRangeReverse_0ac5, _AllocatorDestroyRangeReverse_0e26,
    _AllocatorDestroyRangeReverse_17d7, _AllocatorDestroyRangeReverse_2935, _AllocatorDestroyRangeReverse_40bd,
    _AllocatorDestroyRangeReverse_6ada, _AllocatorDestroyRangeReverse_7652, _AllocatorDestroyRangeReverse_7fb3,
    _AllocatorDestroyRangeReverse_80ea, _AllocatorDestroyRangeReverse_8d96, _AllocatorDestroyRangeReverse_9be8,
    _AllocatorDestroyRangeReverse_9d57, _AllocatorDestroyRangeReverse_a3a9, _AllocatorDestroyRangeReverse_a9cb,
    _AllocatorDestroyRangeReverse_acf6, _AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr,
    _AllocatorDestroyRangeReverse_allocator_Field_Field_ptr, _AllocatorDestroyRangeReverse_allocator_string_string_ptr,
    _AllocatorDestroyRangeReverse_d905, _AllocatorDestroyRangeReverse_e252, _AllocatorDestroyRangeReverse_eb67,
    _AllocatorDestroyRangeReverse_ed95, __Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_522d2,
    __Cr___uninitialized_allocator_copy_impl_T_T_T_T_355_b5c97,
};
use crate::lib::__utility::exception_guard::{__Cr___make_exception_guard_T_135_f6fbb, __exception_guard_exceptions};
use crate::lib::__utility::pair::{
    pair, pair_GenericCallable_ptr_string, pair_const_string_JsonValue, pair_const_string_const_string,
    pair_const_string_ptr_be35,
};
use crate::lib::string::basic_string;
use crate::src::torque::ast::{
    Annotation, ClassFieldExpression, ConditionalAnnotation, Declaration, EnumDescription, EnumDescription_Entry,
    LabelAndTypes,
};
use crate::src::torque::copies::lib::__algorithm::copy::copy_5387;
use crate::src::torque::copies::lib::__memory::destroy::{
    __allocator_destroy_1a93, __allocator_destroy_209f, __allocator_destroy_27f6, __allocator_destroy_2c69,
    __allocator_destroy_2edf, __allocator_destroy_2fc3, __allocator_destroy_36f9, __allocator_destroy_4497,
    __allocator_destroy_4542, __allocator_destroy_4ae7, __allocator_destroy_50f4, __allocator_destroy_52e1,
    __allocator_destroy_5de6, __allocator_destroy_5fce, __allocator_destroy_71d5, __allocator_destroy_729f,
    __allocator_destroy_74f2, __allocator_destroy_8266, __allocator_destroy_84d2, __allocator_destroy_86f9,
    __allocator_destroy_8737, __allocator_destroy_8785, __allocator_destroy_890a, __allocator_destroy_8ae8,
    __allocator_destroy_9296, __allocator_destroy_95b4, __allocator_destroy_a459, __allocator_destroy_a9cb,
    __allocator_destroy_allocator_Entry_08cf, __allocator_destroy_allocator_Entry_d839,
    __allocator_destroy_allocator_Field_9fff, __allocator_destroy_allocator_Field_eece,
    __allocator_destroy_allocator_string_ab01, __allocator_destroy_c393, __allocator_destroy_c6fa,
    __allocator_destroy_c915, __allocator_destroy_d879, __allocator_destroy_d8f0, __allocator_destroy_d98c,
    __allocator_destroy_dcc8, __allocator_destroy_e79e, __allocator_destroy_f595, __allocator_destroy_f789,
    __allocator_destroy_ffe9,
};
use crate::src::torque::cpp_builder::{Function_Parameter, TemplateParameter};
use crate::src::torque::earley_parser::ParseResult;
use crate::src::torque::global_context::GlobalContext_KytheInlineMetadata;
use crate::src::torque::instructions::Instruction;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{BitField, Field, LabelDeclaration, Signature, Type, TypeChecker, VisitResult};
use crate::src::torque::utils::TorqueMessage;

impl _AllocatorDestroyRangeReverse_17d7 {
    #[inline]
    pub unsafe fn __Cr_call_const_9514e(this: *const Self) {
        __allocator_destroy_c915(
            (*this).__alloc_,
            reverse_iterator::<*mut pair_const_string_const_string>::new(*(*this).__last_),
            reverse_iterator::<*mut pair_const_string_const_string>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_a3a9 {
    #[inline]
    pub unsafe fn __Cr_call_const_57122(this: *const Self) {
        __allocator_destroy_4ae7(
            (*this).__alloc_,
            reverse_iterator::<*mut pair_const_string_JsonValue>::new(*(*this).__last_),
            reverse_iterator::<*mut pair_const_string_JsonValue>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_7652 {
    #[inline]
    pub unsafe fn __Cr_call_const_25e7c(this: *const Self) {
        __allocator_destroy_5fce(
            (*this).__alloc_,
            reverse_iterator::<*mut pair_GenericCallable_ptr_string>::new(*(*this).__last_),
            reverse_iterator::<*mut pair_GenericCallable_ptr_string>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_allocator_string_string_ptr {
    #[inline]
    pub unsafe fn __Cr_call_const_ae461(this: *const Self) {
        __allocator_destroy_allocator_string_ab01(
            (*this).__alloc_,
            reverse_iterator::<*mut basic_string<i8>>::new(*(*this).__last_),
            reverse_iterator::<*mut basic_string<i8>>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_0e26 {
    #[inline]
    pub unsafe fn __Cr_call_const_a42c9(this: *const Self) {
        __allocator_destroy_2fc3(
            (*this).__alloc_,
            reverse_iterator::<*mut Annotation>::new(*(*this).__last_),
            reverse_iterator::<*mut Annotation>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr {
    #[inline]
    pub unsafe fn __Cr_call_const_b8589(this: *const Self) {
        __allocator_destroy_d879(
            (*this).__alloc_,
            reverse_iterator::<*mut BitField>::new(*(*this).__last_),
            reverse_iterator::<*mut BitField>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_2935 {
    #[inline]
    pub unsafe fn __Cr_call_const_08a11(this: *const Self) {
        __allocator_destroy_8785(
            (*this).__alloc_,
            reverse_iterator::<*mut ClassFieldExpression>::new(*(*this).__last_),
            reverse_iterator::<*mut ClassFieldExpression>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_9be8 {
    #[inline]
    pub unsafe fn __Cr_call_const_ef873(this: *const Self) {
        __allocator_destroy_f595(
            (*this).__alloc_,
            reverse_iterator::<*mut ConditionalAnnotation>::new(*(*this).__last_),
            reverse_iterator::<*mut ConditionalAnnotation>::new(*(*this).__first_),
        );
    }
}

impl __Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_522d2 {
    #[inline]
    pub unsafe fn __Cr_call_const_15f66(this: *const Self) {
        __allocator_destroy_allocator_Entry_d839(
            (*this).__alloc_,
            reverse_iterator::<*mut EnumDescription_Entry>::new(*(*this).__last_),
            reverse_iterator::<*mut EnumDescription_Entry>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_a9cb {
    #[inline]
    pub unsafe fn __Cr_call_const_3a59f(this: *const Self) {
        __allocator_destroy_1a93(
            (*this).__alloc_,
            reverse_iterator::<*mut EnumDescription>::new(*(*this).__last_),
            reverse_iterator::<*mut EnumDescription>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_9d57 {
    #[inline]
    pub unsafe fn __Cr_call_const_2493b(this: *const Self) {
        __allocator_destroy_71d5(
            (*this).__alloc_,
            reverse_iterator::<*mut EnumEntry>::new(*(*this).__last_),
            reverse_iterator::<*mut EnumEntry>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_allocator_Field_Field_ptr {
    #[inline]
    pub unsafe fn __Cr_call_const_6f016(this: *const Self) {
        __allocator_destroy_allocator_Field_eece(
            (*this).__alloc_,
            reverse_iterator::<*mut Field>::new(*(*this).__last_),
            reverse_iterator::<*mut Field>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_eb67 {
    #[inline]
    pub unsafe fn __Cr_call_const_77dd8(this: *const Self) {
        __allocator_destroy_36f9(
            (*this).__alloc_,
            reverse_iterator::<*mut GlobalContext_KytheInlineMetadata>::new(*(*this).__last_),
            reverse_iterator::<*mut GlobalContext_KytheInlineMetadata>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_acf6 {
    #[inline]
    pub unsafe fn __Cr_call_const_38e08(this: *const Self) {
        __allocator_destroy_2edf(
            (*this).__alloc_,
            reverse_iterator::<*mut Instruction>::new(*(*this).__last_),
            reverse_iterator::<*mut Instruction>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_e252 {
    #[inline]
    pub unsafe fn __Cr_call_const_51367(this: *const Self) {
        __allocator_destroy_f789(
            (*this).__alloc_,
            reverse_iterator::<*mut LabelAndTypes>::new(*(*this).__last_),
            reverse_iterator::<*mut LabelAndTypes>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_80ea {
    #[inline]
    pub unsafe fn __Cr_call_const_e3f2e(this: *const Self) {
        __allocator_destroy_a459(
            (*this).__alloc_,
            reverse_iterator::<*mut LabelDeclaration>::new(*(*this).__last_),
            reverse_iterator::<*mut LabelDeclaration>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_40bd {
    #[inline]
    pub unsafe fn __Cr_call_const_edf1a(this: *const Self) {
        __allocator_destroy_c393(
            (*this).__alloc_,
            reverse_iterator::<*mut ParseResult>::new(*(*this).__last_),
            reverse_iterator::<*mut ParseResult>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_d905 {
    #[inline]
    pub unsafe fn __Cr_call_const_31cfb(this: *const Self) {
        __allocator_destroy_8737(
            (*this).__alloc_,
            reverse_iterator::<*mut Signature>::new(*(*this).__last_),
            reverse_iterator::<*mut Signature>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_7fb3 {
    #[inline]
    pub unsafe fn __Cr_call_const_e435b(this: *const Self) {
        __allocator_destroy_52e1(
            (*this).__alloc_,
            reverse_iterator::<*mut TorqueMessage>::new(*(*this).__last_),
            reverse_iterator::<*mut TorqueMessage>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_8d96 {
    #[inline]
    pub unsafe fn __Cr_call_const_8b07b(this: *const Self) {
        __allocator_destroy_84d2(
            (*this).__alloc_,
            reverse_iterator::<*mut TypeChecker>::new(*(*this).__last_),
            reverse_iterator::<*mut TypeChecker>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_0ac5 {
    #[inline]
    pub unsafe fn __Cr_call_const_e77ec(this: *const Self) {
        __allocator_destroy_9296(
            (*this).__alloc_,
            reverse_iterator::<*mut VisitResult>::new(*(*this).__last_),
            reverse_iterator::<*mut VisitResult>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_ed95 {
    #[inline]
    pub unsafe fn __Cr_call_const_08a1f(this: *const Self) {
        __allocator_destroy_d8f0(
            (*this).__alloc_,
            reverse_iterator::<*mut Function_Parameter>::new(*(*this).__last_),
            reverse_iterator::<*mut Function_Parameter>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_0965 {
    #[inline]
    pub unsafe fn __Cr_call_const_7f9f9(this: *const Self) {
        __allocator_destroy_50f4(
            (*this).__alloc_,
            reverse_iterator::<*mut TemplateParameter>::new(*(*this).__last_),
            reverse_iterator::<*mut TemplateParameter>::new(*(*this).__first_),
        );
    }
}

impl _AllocatorDestroyRangeReverse_6ada {
    #[inline]
    pub unsafe fn __Cr_call_const_c5588(this: *const Self) {
        __allocator_destroy_890a(
            (*this).__alloc_,
            reverse_iterator::<*mut JsonValue>::new(*(*this).__last_),
            reverse_iterator::<*mut JsonValue>::new(*(*this).__first_),
        );
    }
}

/// Copy-construct [__first1, __last1) in [__first2, __first2 + N), where N is distance(__first1, __last1).
///
/// The caller has to ensure that __first2 can hold at least N uninitialized elements. If an exception is thrown the
/// already copied elements are destroyed in reverse order of their construction.
#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_5e39(
    __alloc: *mut allocator<pair_const_string_const_string>,
    mut __first1: *const pair_const_string_const_string,
    __last1: *const pair_const_string_const_string,
    mut __first2: *mut pair_const_string_const_string,
) -> *mut pair_const_string_const_string {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_17d7>);
    __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_17d7>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_17d7::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let _guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits::<allocator<pair_const_string_const_string>>::__Cr_construct_T_T_T_361_b8a59(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_17d7>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_0d2e(
    __alloc: *mut allocator<pair_GenericCallable_ptr_string>,
    mut __first1: *const pair_GenericCallable_ptr_string,
    __last1: *const pair_GenericCallable_ptr_string,
    mut __first2: *mut pair_GenericCallable_ptr_string,
) -> *mut pair_GenericCallable_ptr_string {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_7652>);
    __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_7652>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_7652::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let _guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits::<allocator<pair_GenericCallable_ptr_string>>::construct_a5df(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_7652>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_string_7917(
    __alloc: *mut allocator<basic_string<i8>>,
    mut __first1: *const basic_string<i8>,
    __last1: *const basic_string<i8>,
    mut __first2: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_allocator_string_string_ptr>);
    __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_allocator_string_string_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_string_string_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    let _guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_db93b(
            *__alloc, __first2, __first1,
        );
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_allocator_string_string_ptr>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_string_0fe5(
    __alloc: *mut allocator<basic_string<i8>>,
    mut __first1: reverse_iterator___wrap_iter_string_ptr,
    __last1: reverse_iterator___wrap_iter_string_ptr,
    mut __first2: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_allocator_string_string_ptr>);
    __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_allocator_string_string_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_string_string_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    let _guard = rt::guard(&raw mut guard);
    while __Cr_op_ne_T_T_222_5f9c1::<basic_string<i8>>(__first1, __last1) {
        allocator_traits_allocator_string::__Cr_construct_string_string_ref_0_allocator_string_ref_string_ptr_string_ref_361_8bd7b(*__alloc, __first2, __first1.__Cr_op_deref_const_390b9());
        reverse_iterator___wrap_iter_string_ptr::__Cr_op_inc_993af(&raw mut __first1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_allocator_string_string_ptr>::__complete(
        &raw mut guard,
    );
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_5cb4(
    __alloc: *mut allocator<ClassFieldExpression>,
    mut __first1: *const ClassFieldExpression,
    __last1: *const ClassFieldExpression,
    mut __first2: *mut ClassFieldExpression,
) -> *mut ClassFieldExpression {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_2935>);
    __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_2935>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_2935::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let _guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits::<allocator<ClassFieldExpression>>::construct_9e27(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_2935>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_4217(
    __alloc: *mut allocator<ConditionalAnnotation>,
    mut __first1: *const ConditionalAnnotation,
    __last1: *const ConditionalAnnotation,
    mut __first2: *mut ConditionalAnnotation,
) -> *mut ConditionalAnnotation {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_9be8>);
    __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_9be8>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_9be8::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let _guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits::<allocator<ConditionalAnnotation>>::construct_021b(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_9be8>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_allocator_Field_bfd6(
    __alloc: *mut allocator<Field>,
    mut __first1: *const Field,
    __last1: *const Field,
    mut __first2: *mut Field,
) -> *mut Field {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_allocator_Field_Field_ptr>);
    __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_allocator_Field_Field_ptr>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_allocator_Field_Field_ptr::new(
            __alloc,
            &raw mut destruct_first,
            &raw mut __first2,
        ),
    );
    let _guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits::<allocator<Field>>::construct_Field_Field_ref_0(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_allocator_Field_Field_ptr>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_bbd0(
    __alloc: *mut allocator<Instruction>,
    mut __first1: *mut Instruction,
    __last1: *mut Instruction,
    mut __first2: *mut Instruction,
) -> *mut Instruction {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_acf6>);
    __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_acf6>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_acf6::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let _guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits::<allocator<Instruction>>::construct_allocator_Instruction_ref(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_acf6>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_355d(
    __alloc: *mut allocator<LabelDeclaration>,
    mut __first1: *const LabelDeclaration,
    __last1: *const LabelDeclaration,
    mut __first2: *mut LabelDeclaration,
) -> *mut LabelDeclaration {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_80ea>);
    __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_80ea>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_80ea::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let _guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits::<allocator<LabelDeclaration>>::construct_LabelDeclaration_109a(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_80ea>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_4320(
    __alloc: *mut allocator<TypeChecker>,
    mut __first1: *const TypeChecker,
    __last1: *const TypeChecker,
    mut __first2: *mut TypeChecker,
) -> *mut TypeChecker {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_8d96>);
    __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_8d96>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_8d96::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let _guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits::<allocator<TypeChecker>>::__Cr_construct_TypeChecker_TypeChecker_ref_0_allocator_TypeChecker_ref_TypeChecker_ptr_TypeC_4281d(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_8d96>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_76ad(
    __alloc: *mut allocator<TypeChecker>,
    mut __first1: *mut TypeChecker,
    __last1: *mut TypeChecker,
    mut __first2: *mut TypeChecker,
) -> *mut TypeChecker {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_8d96>);
    __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_8d96>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_8d96::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let _guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits::<allocator<TypeChecker>>::__Cr_construct_TypeChecker_TypeChecker_ref_0_allocator_TypeChecker_ref_TypeChecker_ptr_TypeC_e0b3b(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_8d96>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_42c8(
    __alloc: *mut allocator<VisitResult>,
    mut __first1: *const VisitResult,
    __last1: *const VisitResult,
    mut __first2: *mut VisitResult,
) -> *mut VisitResult {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_0ac5>);
    __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_0ac5>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_0ac5::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let _guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits::<allocator<VisitResult>>::__Cr_construct_VisitResult_VisitResult_ref_0_allocator_VisitResult_ref_VisitResult_ptr_Visit_afe9c(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_0ac5>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_1481(
    __alloc: *mut allocator<VisitResult>,
    mut __first1: *mut VisitResult,
    __last1: *mut VisitResult,
    mut __first2: *mut VisitResult,
) -> *mut VisitResult {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_0ac5>);
    __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_0ac5>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_0ac5::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let _guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits::<allocator<VisitResult>>::__Cr_construct_VisitResult_VisitResult_ref_0_allocator_VisitResult_ref_VisitResult_ptr_Visit_0fe2a(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_0ac5>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_1c1f(
    __alloc: *mut allocator<TemplateParameter>,
    mut __first1: *const TemplateParameter,
    __last1: *const TemplateParameter,
    mut __first2: *mut TemplateParameter,
) -> *mut TemplateParameter {
    let mut destruct_first = __first2;
    let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_0965>);
    __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_0965>(
        &raw mut guard,
        _AllocatorDestroyRangeReverse_0965::new(__alloc, &raw mut destruct_first, &raw mut __first2),
    );
    let _guard = rt::guard(&raw mut guard);
    while __first1 != __last1 {
        allocator_traits::<allocator<TemplateParameter>>::construct_c2bd(*__alloc, __first2, __first1);
        __first1 = __first1.add(1);
        __first2 = __first2.add(1);
    }
    __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_0965>::__complete(&raw mut guard);
    __first2
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_impl_738d(
    p1: allocator<*mut Declaration>,
    __first1: *mut *mut Declaration,
    __last1: *mut *mut Declaration,
    __first2: *mut *mut Declaration,
) -> *mut *mut Declaration {
    copy_5387(__first1, __last1, __first2)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_73b7(
    __alloc: allocator<*const Type>,
    __first1: __wrap_iter<*const *const Type>,
    __last1: __wrap_iter<*const *const Type>,
    __first2: *mut *const Type,
) -> *mut *const Type {
    let unwrapped_range: pair<*const *const Type, *const *const Type> =
        __Cr___unwrap_range_T_T_35_4158b::<*const *const Type>(__first1, __last1);
    let result: *mut *const Type = __Cr___uninitialized_allocator_copy_impl_T_T_T_T_355_b5c97::<*const Type>(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut *const Type>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<*const Type>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_56f9(
    __alloc: *mut allocator<pair_const_string_const_string>,
    __first1: *const pair_const_string_const_string,
    __last1: *const pair_const_string_const_string,
    __first2: *mut pair_const_string_const_string,
) -> *mut pair_const_string_const_string {
    let unwrapped_range: pair<*const pair_const_string_const_string, *const pair_const_string_const_string> =
        __Cr___unwrap_range_T_T_35_8c377::<*const pair_const_string_const_string>(__first1, __last1);
    let result: *mut pair_const_string_const_string = __uninitialized_allocator_copy_impl_5e39(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut pair_const_string_const_string>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<pair_const_string_const_string>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_0be2(
    __alloc: *mut allocator<pair_GenericCallable_ptr_string>,
    __first1: *const pair_GenericCallable_ptr_string,
    __last1: *const pair_GenericCallable_ptr_string,
    __first2: *mut pair_GenericCallable_ptr_string,
) -> *mut pair_GenericCallable_ptr_string {
    let unwrapped_range: pair<*const pair_GenericCallable_ptr_string, *const pair_GenericCallable_ptr_string> =
        __Cr___unwrap_range_T_T_35_8c377::<*const pair_GenericCallable_ptr_string>(__first1, __last1);
    let result: *mut pair_GenericCallable_ptr_string = __uninitialized_allocator_copy_impl_0d2e(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut pair_GenericCallable_ptr_string>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<pair_GenericCallable_ptr_string>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_string_83e5(
    __alloc: *mut allocator<basic_string<i8>>,
    __first1: *const basic_string<i8>,
    __last1: *const basic_string<i8>,
    __first2: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    let unwrapped_range: pair_const_string_ptr_be35 =
        __Cr___unwrap_range_T_T_35_8c377::<*const basic_string<i8>>(__first1, __last1);
    let result: *mut basic_string<i8> = __uninitialized_allocator_copy_impl_allocator_string_7917(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut basic_string<i8>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<basic_string<i8>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_string_3d8c(
    __alloc: *mut allocator<basic_string<i8>>,
    __first1: __wrap_iter<*const basic_string<i8>>,
    __last1: __wrap_iter<*const basic_string<i8>>,
    __first2: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    let unwrapped_range: pair_const_string_ptr_be35 =
        __Cr___unwrap_range_T_T_35_4158b::<*const basic_string<i8>>(__first1, __last1);
    let result: *mut basic_string<i8> = __uninitialized_allocator_copy_impl_allocator_string_7917(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut basic_string<i8>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<basic_string<i8>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_string_0dda(
    __alloc: *mut allocator<basic_string<i8>>,
    __first1: reverse_iterator___wrap_iter_string_ptr,
    __last1: reverse_iterator___wrap_iter_string_ptr,
    __first2: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    let unwrapped_range: pair<reverse_iterator___wrap_iter_string_ptr, reverse_iterator___wrap_iter_string_ptr> =
        __Cr___unwrap_range_T_T_35_8a49b::<reverse_iterator___wrap_iter_string_ptr>(__first1, __last1);
    let result: *mut basic_string<i8> = __uninitialized_allocator_copy_impl_allocator_string_0fe5(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut basic_string<i8>>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<basic_string<i8>>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_22b5(
    __alloc: *mut allocator<ClassFieldExpression>,
    __first1: *const ClassFieldExpression,
    __last1: *const ClassFieldExpression,
    __first2: *mut ClassFieldExpression,
) -> *mut ClassFieldExpression {
    let unwrapped_range: pair<*const ClassFieldExpression, *const ClassFieldExpression> =
        __Cr___unwrap_range_T_T_35_8c377::<*const ClassFieldExpression>(__first1, __last1);
    let result: *mut ClassFieldExpression = __uninitialized_allocator_copy_impl_5cb4(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut ClassFieldExpression>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<ClassFieldExpression>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_8f84(
    __alloc: *mut allocator<ConditionalAnnotation>,
    __first1: *const ConditionalAnnotation,
    __last1: *const ConditionalAnnotation,
    __first2: *mut ConditionalAnnotation,
) -> *mut ConditionalAnnotation {
    let unwrapped_range: pair<*const ConditionalAnnotation, *const ConditionalAnnotation> =
        __Cr___unwrap_range_T_T_35_8c377::<*const ConditionalAnnotation>(__first1, __last1);
    let result: *mut ConditionalAnnotation = __uninitialized_allocator_copy_impl_4217(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut ConditionalAnnotation>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<ConditionalAnnotation>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_553a(
    __alloc: allocator<*mut Declaration>,
    __first1: __wrap_iter<*mut *mut Declaration>,
    __last1: __wrap_iter<*mut *mut Declaration>,
    __first2: *mut *mut Declaration,
) -> *mut *mut Declaration {
    let unwrapped_range: pair<*mut *mut Declaration, *mut *mut Declaration> =
        __Cr___unwrap_range_T_T_35_4158b::<*mut *mut Declaration>(__first1, __last1);
    let result: *mut *mut Declaration = __uninitialized_allocator_copy_impl_738d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut *mut Declaration>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<*mut Declaration>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_allocator_Field_d7aa(
    __alloc: *mut allocator<Field>,
    __first1: __wrap_iter<*const Field>,
    __last1: __wrap_iter<*const Field>,
    __first2: *mut Field,
) -> *mut Field {
    let unwrapped_range: pair<*const Field, *const Field> =
        __Cr___unwrap_range_T_T_35_4158b::<*const Field>(__first1, __last1);
    let result: *mut Field = __uninitialized_allocator_copy_impl_allocator_Field_bfd6(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut Field>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<Field>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_7f41(
    __alloc: *mut allocator<Instruction>,
    __first1: __wrap_iter<*mut Instruction>,
    __last1: __wrap_iter<*mut Instruction>,
    __first2: *mut Instruction,
) -> *mut Instruction {
    let unwrapped_range: pair<*mut Instruction, *mut Instruction> =
        __Cr___unwrap_range_T_T_35_4158b::<*mut Instruction>(__first1, __last1);
    let result: *mut Instruction = __uninitialized_allocator_copy_impl_bbd0(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut Instruction>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<Instruction>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_28a3(
    __alloc: *mut allocator<LabelDeclaration>,
    __first1: *const LabelDeclaration,
    __last1: *const LabelDeclaration,
    __first2: *mut LabelDeclaration,
) -> *mut LabelDeclaration {
    let unwrapped_range: pair<*const LabelDeclaration, *const LabelDeclaration> =
        __Cr___unwrap_range_T_T_35_8c377::<*const LabelDeclaration>(__first1, __last1);
    let result: *mut LabelDeclaration = __uninitialized_allocator_copy_impl_355d(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut LabelDeclaration>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<LabelDeclaration>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_ded7(
    __alloc: *mut allocator<TypeChecker>,
    __first1: *const TypeChecker,
    __last1: *const TypeChecker,
    __first2: *mut TypeChecker,
) -> *mut TypeChecker {
    let unwrapped_range: pair<*const TypeChecker, *const TypeChecker> =
        __Cr___unwrap_range_T_T_35_8c377::<*const TypeChecker>(__first1, __last1);
    let result: *mut TypeChecker = __uninitialized_allocator_copy_impl_4320(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut TypeChecker>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<TypeChecker>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_5582(
    __alloc: *mut allocator<TypeChecker>,
    __first1: __wrap_iter<*mut TypeChecker>,
    __last1: __wrap_iter<*mut TypeChecker>,
    __first2: *mut TypeChecker,
) -> *mut TypeChecker {
    let unwrapped_range: pair<*mut TypeChecker, *mut TypeChecker> =
        __Cr___unwrap_range_T_T_35_4158b::<*mut TypeChecker>(__first1, __last1);
    let result: *mut TypeChecker = __uninitialized_allocator_copy_impl_76ad(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut TypeChecker>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<TypeChecker>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_8279(
    __alloc: *mut allocator<VisitResult>,
    __first1: *const VisitResult,
    __last1: *const VisitResult,
    __first2: *mut VisitResult,
) -> *mut VisitResult {
    let unwrapped_range: pair<*const VisitResult, *const VisitResult> =
        __Cr___unwrap_range_T_T_35_8c377::<*const VisitResult>(__first1, __last1);
    let result: *mut VisitResult = __uninitialized_allocator_copy_impl_42c8(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut VisitResult>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<VisitResult>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_9ffc(
    __alloc: *mut allocator<VisitResult>,
    __first1: __wrap_iter<*mut VisitResult>,
    __last1: __wrap_iter<*mut VisitResult>,
    __first2: *mut VisitResult,
) -> *mut VisitResult {
    let unwrapped_range: pair<*mut VisitResult, *mut VisitResult> =
        __Cr___unwrap_range_T_T_35_4158b::<*mut VisitResult>(__first1, __last1);
    let result: *mut VisitResult = __uninitialized_allocator_copy_impl_1481(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut VisitResult>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<VisitResult>(__first2, result)
}

#[inline]
pub unsafe fn __uninitialized_allocator_copy_93d0(
    __alloc: *mut allocator<TemplateParameter>,
    __first1: *const TemplateParameter,
    __last1: *const TemplateParameter,
    __first2: *mut TemplateParameter,
) -> *mut TemplateParameter {
    let unwrapped_range: pair<*const TemplateParameter, *const TemplateParameter> =
        __Cr___unwrap_range_T_T_35_8c377::<*const TemplateParameter>(__first1, __last1);
    let result: *mut TemplateParameter = __uninitialized_allocator_copy_impl_1c1f(
        __alloc,
        unwrapped_range.first,
        unwrapped_range.second,
        __Cr___unwrap_iter_T_62_5a597::<*mut TemplateParameter>(__first2),
    );
    __Cr___rewrap_iter_T_T_75_3dc93::<TemplateParameter>(__first2, result)
}

/// __uninitialized_allocator_relocate relocates the objects in [__first, __last) into __result.
/// Relocation means that the objects in [__first, __last) are placed into __result as-if by move-construct and destroy,
/// except that the move constructor and destructor may never be called if they are known to be equivalent to a memcpy.
///
/// Preconditions:  __result doesn't contain any objects and [__first, __last) contains objects
/// Postconditions: __result contains the objects from [__first, __last) and
///                 [__first, __last) doesn't contain any objects
///
/// The strong exception guarantee is provided if any of the following are true:
/// - is_nothrow_move_constructible<_ValueType>
/// - is_copy_constructible<_ValueType>
/// - __is_trivially_relocatable_v<_ValueType>
#[inline]
pub unsafe fn __uninitialized_allocator_relocate_17a3(
    __alloc: *mut allocator<pair_const_string_JsonValue>,
    __first: *mut pair_const_string_JsonValue,
    __last: *mut pair_const_string_JsonValue,
    mut __result: *mut pair_const_string_JsonValue,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_a3a9>);
        __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_a3a9>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_a3a9::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<pair_const_string_JsonValue>>::construct_4988(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_a3a9>::__complete(&raw mut guard);
        __allocator_destroy_74f2(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_ce07(
    __alloc: *mut allocator<Annotation>,
    __first: *mut Annotation,
    __last: *mut Annotation,
    mut __result: *mut Annotation,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_0e26>);
        __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_0e26>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_0e26::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Annotation>>::construct_Annotation_Annotation_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_0e26>::__complete(&raw mut guard);
        __allocator_destroy_e79e(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_BitField_BitField_ptr(
    __alloc: *mut allocator<BitField>,
    __first: *mut BitField,
    __last: *mut BitField,
    mut __result: *mut BitField,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr>);
        __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<BitField>>::construct_BitField_BitField_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_allocator_BitField_BitField_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_5de6(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_5caa(
    __alloc: *mut allocator<ClassFieldExpression>,
    __first: *mut ClassFieldExpression,
    __last: *mut ClassFieldExpression,
    mut __result: *mut ClassFieldExpression,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_2935>);
        __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_2935>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_2935::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<ClassFieldExpression>>::construct_cf45(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_2935>::__complete(&raw mut guard);
        __allocator_destroy_209f(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_4571(
    __alloc: *mut allocator<ConditionalAnnotation>,
    __first: *mut ConditionalAnnotation,
    __last: *mut ConditionalAnnotation,
    mut __result: *mut ConditionalAnnotation,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_9be8>);
        __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_9be8>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_9be8::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<ConditionalAnnotation>>::construct_c359(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_9be8>::__complete(&raw mut guard);
        __allocator_destroy_2c69(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Entry_Entry_ptr(
    __alloc: *mut allocator<EnumDescription_Entry>,
    __first: *mut EnumDescription_Entry,
    __last: *mut EnumDescription_Entry,
    mut __result: *mut EnumDescription_Entry,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_exceptions<__Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_522d2>);
        __Cr___make_exception_guard_T_135_f6fbb::<__Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_522d2>(
            &raw mut guard,
            __Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_522d2::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<EnumDescription_Entry>>::__Cr_construct_Entry_Entry_0_allocator_Entry_ref_Entry_ptr_Entry_ref_361_a46bc(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<__Cr__AllocatorDestroyRangeReverse_allocator_Entry_Entry_ptr_522d2>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_allocator_Entry_08cf(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_2335(
    __alloc: *mut allocator<EnumDescription>,
    __first: *mut EnumDescription,
    __last: *mut EnumDescription,
    mut __result: *mut EnumDescription,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_a9cb>);
        __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_a9cb>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_a9cb::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<EnumDescription>>::construct_EnumDescription_94f3(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_a9cb>::__complete(&raw mut guard);
        __allocator_destroy_8ae8(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_81f1(
    __alloc: *mut allocator<EnumEntry>,
    __first: *mut EnumEntry,
    __last: *mut EnumEntry,
    mut __result: *mut EnumEntry,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_9d57>);
        __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_9d57>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_9d57::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<EnumEntry>>::construct_EnumEntry_EnumEntry_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_9d57>::__complete(&raw mut guard);
        __allocator_destroy_27f6(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_allocator_Field_Field_ptr(
    __alloc: *mut allocator<Field>,
    __first: *mut Field,
    __last: *mut Field,
    mut __result: *mut Field,
) {
    {
        let mut destruct_first = __result;
        let mut guard =
            rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_allocator_Field_Field_ptr>);
        __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_allocator_Field_Field_ptr>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_allocator_Field_Field_ptr::new(
                __alloc,
                &raw mut destruct_first,
                &raw mut __result,
            ),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Field>>::construct_Field_Field_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_allocator_Field_Field_ptr>::__complete(
            &raw mut guard,
        );
        __allocator_destroy_allocator_Field_9fff(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_48f1(
    __alloc: *mut allocator<GlobalContext_KytheInlineMetadata>,
    __first: *mut GlobalContext_KytheInlineMetadata,
    __last: *mut GlobalContext_KytheInlineMetadata,
    mut __result: *mut GlobalContext_KytheInlineMetadata,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_eb67>);
        __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_eb67>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_eb67::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<GlobalContext_KytheInlineMetadata>>::construct_a497(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_eb67>::__complete(&raw mut guard);
        __allocator_destroy_729f(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_832b(
    __alloc: *mut allocator<Instruction>,
    __first: *mut Instruction,
    __last: *mut Instruction,
    mut __result: *mut Instruction,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_acf6>);
        __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_acf6>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_acf6::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Instruction>>::construct_allocator_Instruction_ref(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_acf6>::__complete(&raw mut guard);
        __allocator_destroy_ffe9(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_cc8f(
    __alloc: *mut allocator<LabelAndTypes>,
    __first: *mut LabelAndTypes,
    __last: *mut LabelAndTypes,
    mut __result: *mut LabelAndTypes,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_e252>);
        __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_e252>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_e252::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<LabelAndTypes>>::construct_LabelAndTypes_LabelAndTypes_0(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_e252>::__complete(&raw mut guard);
        __allocator_destroy_4542(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_3d7d(
    __alloc: *mut allocator<LabelDeclaration>,
    __first: *mut LabelDeclaration,
    __last: *mut LabelDeclaration,
    mut __result: *mut LabelDeclaration,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_80ea>);
        __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_80ea>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_80ea::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<LabelDeclaration>>::construct_LabelDeclaration_9a45(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_80ea>::__complete(&raw mut guard);
        __allocator_destroy_8266(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_0b1b(
    __alloc: *mut allocator<ParseResult>,
    __first: *mut ParseResult,
    __last: *mut ParseResult,
    mut __result: *mut ParseResult,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_40bd>);
        __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_40bd>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_40bd::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<ParseResult>>::construct_ParseResult_ParseResult_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_40bd>::__complete(&raw mut guard);
        __allocator_destroy_c6fa(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_e4b7(
    __alloc: *mut allocator<Signature>,
    __first: *mut Signature,
    __last: *mut Signature,
    mut __result: *mut Signature,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_d905>);
        __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_d905>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_d905::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Signature>>::construct_Signature_Signature_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_d905>::__complete(&raw mut guard);
        __allocator_destroy_86f9(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_882c(
    __alloc: *mut allocator<TorqueMessage>,
    __first: *mut TorqueMessage,
    __last: *mut TorqueMessage,
    mut __result: *mut TorqueMessage,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_7fb3>);
        __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_7fb3>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_7fb3::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<TorqueMessage>>::construct_TorqueMessage_TorqueMessage_0(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_7fb3>::__complete(&raw mut guard);
        __allocator_destroy_4497(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_f76b(
    __alloc: *mut allocator<TypeChecker>,
    __first: *mut TypeChecker,
    __last: *mut TypeChecker,
    mut __result: *mut TypeChecker,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_8d96>);
        __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_8d96>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_8d96::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<TypeChecker>>::construct_TypeChecker_TypeChecker_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_8d96>::__complete(&raw mut guard);
        __allocator_destroy_d98c(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_8053(
    __alloc: *mut allocator<VisitResult>,
    __first: *mut VisitResult,
    __last: *mut VisitResult,
    mut __result: *mut VisitResult,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_0ac5>);
        __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_0ac5>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_0ac5::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<VisitResult>>::construct_VisitResult_VisitResult_0(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_0ac5>::__complete(&raw mut guard);
        __allocator_destroy_a9cb(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_35aa(
    __alloc: *mut allocator<Function_Parameter>,
    __first: *mut Function_Parameter,
    __last: *mut Function_Parameter,
    mut __result: *mut Function_Parameter,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_ed95>);
        __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_ed95>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_ed95::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<Function_Parameter>>::construct_Parameter_Parameter_0(
                *__alloc, __result, iter,
            );
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_ed95>::__complete(&raw mut guard);
        __allocator_destroy_dcc8(__alloc, __first, __last);
    }
}

#[inline]
pub unsafe fn __uninitialized_allocator_relocate_a0b9(
    __alloc: *mut allocator<JsonValue>,
    __first: *mut JsonValue,
    __last: *mut JsonValue,
    mut __result: *mut JsonValue,
) {
    {
        let mut destruct_first = __result;
        let mut guard = rt::room!(__exception_guard_exceptions<_AllocatorDestroyRangeReverse_6ada>);
        __Cr___make_exception_guard_T_135_f6fbb::<_AllocatorDestroyRangeReverse_6ada>(
            &raw mut guard,
            _AllocatorDestroyRangeReverse_6ada::new(__alloc, &raw mut destruct_first, &raw mut __result),
        );
        let _guard = rt::guard(&raw mut guard);
        let mut iter = __first;
        while iter != __last {
            allocator_traits::<allocator<JsonValue>>::__Cr_construct_JsonValue_JsonValue_0_allocator_JsonValue_ref_JsonValue_ptr_JsonValue_5e5b3(*__alloc, __result, iter);
            iter = iter.add(1);
            __result = __result.add(1);
        }
        __exception_guard_exceptions::<_AllocatorDestroyRangeReverse_6ada>::__complete(&raw mut guard);
        __allocator_destroy_95b4(__alloc, __first, __last);
    }
}
