//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h, third_party/libc++/src/include/__vector/layout.h, third_party/libc++/src/include/__vector/vector.h

use std::marker::PhantomData;
use crate::imports::__libcpp_verbose_abort;
use crate::lib::algorithm::{__unwrap_iter_impl, equal_wrap_iter, move_backward_ptr_2, move_ptr_ptr};
use crate::lib::compare::{CmpUnspecifiedParam, le};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{
    __wrap_iter, cmp, distance_2, eq_wrap_iter_ptr, eq_wrap_iter_wrap_iter, next, sub_wrap_iter,
    sub_wrap_iter_ptr_wrap_iter,
};
use crate::lib::map::JsonObject;
use crate::lib::memory::{
    AllocatorTraitsDeclaration, AllocatorTraitsStringVector, UniquePtrLocalLabel, UniquePtrLocalValue, __temp_value,
    allocator, allocator_traits, default_delete, unique_ptr,
};
use crate::lib::optional::optional;
use crate::lib::split_buffer::{
    SplitBufferSizeLayoutSourcePosition, SplitBufferSizeLayoutStringPairJsonValue_2,
    SplitBufferSizeLayoutStringPairString, SplitBufferUsize, __split_buffer, __split_buffer_size_layout,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::{
    ExceptionGuardExceptionsDestroyVector, __exception_guard_exceptions, __make_exception_guard, pair,
};
use crate::lib::vector::{
    GenericParameters, JsonArray, LabelAndTypesVector, LabelDeclarationVector, NameVector, TypeVector,
    VectorAggregateType, VectorAstNode, VectorBitFieldStructType, VectorConstructTransaction,
    VectorConstructTransactionBlock, VectorConstructTransactionClassFieldExpression,
    VectorConstructTransactionConditionalAnnotation, VectorConstructTransactionDeclarable,
    VectorConstructTransactionDeclaration, VectorConstructTransactionDefinitionLocation,
    VectorConstructTransactionElementOfImplCorpusType, VectorConstructTransactionExpression_2,
    VectorConstructTransactionField, VectorConstructTransactionGenericCallable, VectorConstructTransactionInstruction,
    VectorConstructTransactionJsonObject, VectorConstructTransactionLocalLabel, VectorConstructTransactionSourceId,
    VectorConstructTransactionSourcePosition, VectorConstructTransactionStatement_2,
    VectorConstructTransactionStringAllocator, VectorConstructTransactionStringPairString,
    VectorConstructTransactionSymbol, VectorConstructTransactionTemplateParameter,
    VectorConstructTransactionTypeChecker, VectorConstructTransactionTypeExpression, VectorConstructTransactionTypePtr,
    VectorConstructTransactionVisitResult, VectorDeclarable, VectorDeclaration, VectorDestroyVectorDeclarationVector,
    VectorDestroyVectorElementOfImplCorpusType, VectorDestroyVectorGenericCallablePair, VectorDestroyVectorString,
    VectorDestroyVectorStringPairPairString, VectorDestroyVectorStringVector, VectorDestroyVectorTypePtr,
    VectorDestroyVectorVisitResult, VectorGenericCallable, VectorInstanceTypeTree, VectorLayoutDeclaration,
    VectorLayoutGenericCallable, VectorLayoutSourcePosition, VectorLayoutStringPairJsonValue_2,
    VectorLayoutStringPairString, VectorLayoutStringVector, VectorLayoutTypePtr, VectorLocalLabel, VectorNamespace,
    VectorRule, VectorSourcePosition, VectorStringPairJsonValue_2, VectorStringPairString, VectorStringVector,
    VectorSymbol, VectorTorqueMacro, VectorTypePtr, VectorTypeUniquePtr, __vector_layout, vector,
    vector_destroy_vector,
};
use crate::src::torque::ast::{
    Annotation, BitFieldDeclaration, ClassFieldExpression, ConditionalAnnotation, Declaration, EnumDescription,
    EnumDescriptionEntry, Expression, GenericParameter, Identifier, NameAndExpression, NameAndTypeExpression,
    Statement, StructFieldExpression, TryHandler, TypeExpression, TypeswitchCase,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::algorithm::{__copy_n, move_, move_backward};
use crate::src::torque::copies::lib::memory::{
    __uninitialized_allocator_copy_generic_callable, __uninitialized_allocator_copy_string,
    __uninitialized_allocator_copy_visit_result, __uninitialized_allocator_copy_visit_result_wrap_iter,
};
use crate::src::torque::cpp_builder::{FunctionParameter, TemplateParameter};
use crate::src::torque::declarable::{
    Builtin, Declarable, ExternMacro, GenericCallable, GenericType, Macro, Method, Namespace, RuntimeFunction,
    TypeAlias, TypeConstraint, Value,
};
use crate::src::torque::earley_parser::{Item, MatchedInput, ParseResult, Rule, Symbol};
use crate::src::torque::global_context::KytheInlineMetadata;
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{SourceId, SourcePosition};
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{
    AggregateType, BitField, BuiltinPointerType, ClassType, Field, LabelDeclaration, ObjectSlotKind, Signature, Type,
    TypeChecker, VisitResult,
};
use crate::src::torque::utils::TorqueMessage;

#[inline]
pub unsafe fn eq(__x: *const TypeVector, __y: *const TypeVector) -> bool {
    let sz: usize = TypeVector::size(__x);
    sz == TypeVector::size(__y)
        && equal_wrap_iter::<*const Type>(TypeVector::begin(__x), TypeVector::end(__x), TypeVector::begin(__y))
}

impl VectorLayoutStringPairJsonValue_2 {
    #[inline]
    pub unsafe fn __relocate_string(this: *mut Self, __buffer: *mut __split_buffer<pair<string, JsonValue>>) {
        SplitBufferSizeLayoutStringPairJsonValue_2::__relocate_string(
            __buffer as *mut SplitBufferSizeLayoutStringPairJsonValue_2,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl __vector_layout<Instruction, allocator<Instruction>> {
    #[inline]
    pub unsafe fn __relocate_instruction(this: *mut Self, __buffer: *mut __split_buffer<Instruction>) {
        __split_buffer_size_layout::<__split_buffer<Instruction>, Instruction>::__relocate_instruction(
            __buffer as *mut __split_buffer_size_layout<__split_buffer<Instruction>, Instruction>,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }

    #[inline]
    pub unsafe fn __relocate_with_pivot_instruction(
        this: *mut Self,
        __buffer: *mut __split_buffer<Instruction>,
        __pivot: *mut Instruction,
    ) -> *mut Instruction {
        let result: *mut Instruction =
            __split_buffer_size_layout::<__split_buffer<Instruction>, Instruction>::__relocate_with_pivot_instruction(
                __buffer as *mut __split_buffer_size_layout<__split_buffer<Instruction>, Instruction>,
                __pivot,
                &raw mut (*this).__begin,
                &raw mut (*this).__size,
                &raw mut (*this).__capacity,
            );
        result
    }
}

impl __vector_layout<VisitResult, allocator<VisitResult>> {
    #[inline]
    pub unsafe fn __relocate_with_pivot_visit_result(
        this: *mut Self,
        __buffer: *mut __split_buffer<VisitResult>,
        __pivot: *mut VisitResult,
    ) -> *mut VisitResult {
        let result: *mut VisitResult =
            __split_buffer_size_layout::<__split_buffer<VisitResult>, VisitResult>::__relocate_with_pivot_visit_result(
                __buffer as *mut __split_buffer_size_layout<__split_buffer<VisitResult>, VisitResult>,
                __pivot,
                &raw mut (*this).__begin,
                &raw mut (*this).__size,
                &raw mut (*this).__capacity,
            );
        result
    }
}

impl VectorDestroyVectorStringVector {
    #[inline]
    pub unsafe fn call_string_vector(this: *mut Self) {
        if !VectorLayoutStringVector::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorStringVector::clear_string_vector((*this).__vec);
            AllocatorTraitsStringVector::deallocate_allocator(
                VectorLayoutStringVector::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                VectorLayoutStringVector::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                VectorStringVector::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorDeclarationVector {
    #[inline]
    pub unsafe fn call_declaration(this: *mut Self) {
        if !VectorLayoutDeclaration::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorDeclaration::clear_declaration((*this).__vec);
            AllocatorTraitsDeclaration::deallocate_allocator(
                VectorLayoutDeclaration::__alloc_mut(&raw mut (*(*this).__vec).__layout),
                VectorLayoutDeclaration::__begin_ptr_mut(&raw mut (*(*this).__vec).__layout),
                VectorDeclaration::capacity((*this).__vec),
            );
        }
    }
}

impl rt::Destroy for VectorConstructTransactionJsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionJsonObject) {
        VectorConstructTransactionJsonObject::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransaction<*const Type, allocator<*const Type>, TypeVector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransaction<*const Type, allocator<*const Type>, TypeVector>) {
        VectorConstructTransaction::<*const Type, allocator<*const Type>, TypeVector>::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTypePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTypePtr) { VectorConstructTransactionTypePtr::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionGenericCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionGenericCallable) {
        VectorConstructTransactionGenericCallable::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionLocalLabel) {
        VectorConstructTransactionLocalLabel::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBlock) { VectorConstructTransactionBlock::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionClassFieldExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionClassFieldExpression) {
        VectorConstructTransactionClassFieldExpression::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionConditionalAnnotation {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionConditionalAnnotation) {
        VectorConstructTransactionConditionalAnnotation::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDeclarable) {
        VectorConstructTransactionDeclarable::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDeclaration) {
        VectorConstructTransactionDeclaration::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionDefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDefinitionLocation) {
        VectorConstructTransactionDefinitionLocation::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionExpression_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionExpression_2) {
        VectorConstructTransactionExpression_2::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionField {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionField) { VectorConstructTransactionField::destroy(this) }
}

impl rt::Destroy for VectorConstructTransaction<GenericParameter, allocator<GenericParameter>, GenericParameters> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransaction<GenericParameter, allocator<GenericParameter>, GenericParameters>,
    ) {
        VectorConstructTransaction::<GenericParameter, allocator<GenericParameter>, GenericParameters>::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransaction<*mut Identifier, allocator<*mut Identifier>, NameVector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransaction<*mut Identifier, allocator<*mut Identifier>, NameVector>) {
        VectorConstructTransaction::<*mut Identifier, allocator<*mut Identifier>, NameVector>::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionInstruction) {
        VectorConstructTransactionInstruction::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransaction<LabelDeclaration, allocator<LabelDeclaration>, LabelDeclarationVector> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransaction<LabelDeclaration, allocator<LabelDeclaration>, LabelDeclarationVector>,
    ) {
        VectorConstructTransaction::<LabelDeclaration, allocator<LabelDeclaration>, LabelDeclarationVector>::destroy(
            this,
        )
    }
}

impl rt::Destroy for VectorConstructTransactionSourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSourceId) {
        VectorConstructTransactionSourceId::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSourcePosition) {
        VectorConstructTransactionSourcePosition::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionStatement_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStatement_2) {
        VectorConstructTransactionStatement_2::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionSymbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSymbol) { VectorConstructTransactionSymbol::destroy(this) }
}

impl rt::Destroy for VectorConstructTransactionTypeChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTypeChecker) {
        VectorConstructTransactionTypeChecker::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTypeExpression) {
        VectorConstructTransactionTypeExpression::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionVisitResult) {
        VectorConstructTransactionVisitResult::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTemplateParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTemplateParameter) {
        VectorConstructTransactionTemplateParameter::destroy(this)
    }
}

impl TypeVector {
    #[inline]
    pub unsafe fn with_n_type(__n: usize) -> Self {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let mut guard = rt::room!(ExceptionGuardExceptionsDestroyVector);
        __make_exception_guard::<vector_destroy_vector<*const Type, allocator<*const Type>, Self>, _>(
            &raw mut guard,
            vector_destroy_vector::<*const Type, allocator<*const Type>, Self>::new(&raw mut this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__vallocate_2(&raw mut this, __n);
            Self::__construct_at_end(&raw mut this, __n);
        }
        ExceptionGuardExceptionsDestroyVector::__complete(&raw mut guard);
        this
    }

    #[inline]
    pub unsafe fn with_first_first_type(
        __first: __wrap_iter<*const *const Type>,
        __last: __wrap_iter<*const *const Type>,
    ) -> Self {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = distance_2(__first, __last) as usize;
        Self::__init_with_size_3(&raw mut this, __first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn back_mut_type(this: *mut Self) -> *mut *const Type {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end_mut(this).index(-1)
    }

    #[inline]
    pub unsafe fn resize_type(this: *mut Self, __new_size: usize) {
        let current_size: usize = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::scoped!(
                    __split_buffer<*const Type>,
                    v = __split_buffer::new_2(
                        Self::__recommend_2(this, __new_size),
                        current_size,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::__construct_at_end(&raw mut v, __new_size.wrapping_sub(current_size));
                __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).add(__new_size));
        }
    }
}

impl VectorTypePtr {
    #[inline]
    pub unsafe fn with_n_type_optional(__n: usize) -> Self {
        let mut this = Self { __layout: VectorLayoutTypePtr::new(), _of: PhantomData };
        let mut guard = rt::room!(__exception_guard_exceptions<VectorDestroyVectorTypePtr>);
        __make_exception_guard::<VectorDestroyVectorTypePtr, _>(
            &raw mut guard,
            VectorDestroyVectorTypePtr::new(&raw mut this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__vallocate_2(&raw mut this, __n);
            Self::__construct_at_end_type(&raw mut this, __n);
        }
        __exception_guard_exceptions::__complete(&raw mut guard);
        this
    }

    ///  Default constructs __n objects starting at __layout_.__end_ptr()
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __construct_at_end_type(this: *mut Self, __n: usize) {
        rt::scoped!(VectorConstructTransactionTypePtr, tx = VectorConstructTransactionTypePtr::new(this, __n));
        let new_end = tx.__new_end;
        let mut pos = tx.__pos;
        while pos as *const optional<*const Type> != new_end {
            allocator_traits::<allocator<optional<*const Type>>>::construct_type_optional(
                *VectorLayoutTypePtr::__alloc_mut(&raw mut (*this).__layout),
                pos,
            );
            pos = pos.add(1);
            tx.__pos = pos;
        }
    }
}

impl vector<string, allocator<string>> {
    #[inline]
    pub unsafe fn with_n_string(__n: usize) -> Self {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let mut guard = rt::room!(__exception_guard_exceptions<VectorDestroyVectorString>);
        __make_exception_guard::<VectorDestroyVectorString, _>(
            &raw mut guard,
            VectorDestroyVectorString::new(&raw mut this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__vallocate_2(&raw mut this, __n);
            Self::__construct_at_end_usize(&raw mut this, __n);
        }
        __exception_guard_exceptions::__complete(&raw mut guard);
        this
    }

    #[inline]
    pub unsafe fn with_first_first_string_ptr(
        __first: __wrap_iter<*const string>,
        __last: __wrap_iter<*const string>,
    ) -> Self {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = distance_2(__first, __last) as usize;
        Self::__init_with_size_4(&raw mut this, __first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn back_mut_string(this: *mut Self) -> *mut string {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end_mut(this).index(-1)
    }

    ///
    /// [vector.modifiers], modifiers
    #[inline]
    pub unsafe fn push_back_copy_string_basic_string(this: *mut Self, __x: *const string) {
        Self::emplace_back_with_arg_10(this, __x);
    }

    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_string(this: *mut Self, __args: *mut string) {
        rt::scoped!(
            VectorConstructTransactionStringAllocator,
            tx = VectorConstructTransactionStringAllocator::new(this, 1)
        );
        allocator_traits::construct_with_arg_allocator_2(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            tx.__pos,
            __args,
        );
        tx.__pos = tx.__pos.add(1);
    }

    #[inline]
    pub unsafe fn insert_string(
        this: *mut Self,
        __position: __wrap_iter<*const string>,
        __x: *mut string,
    ) -> __wrap_iter<*mut string> {
        Self::emplace_string(this, __position, __x)
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_basic_string_string_allocator(this: *mut Self) -> *mut string {
        rt::scoped!(
            __split_buffer<string>,
            v = __split_buffer::new_2(
                Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut string = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_allocator_3(*__vector_layout::__alloc_mut(&raw mut (*this).__layout), end);
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_view_basic_string_view(
        this: *mut Self,
        __args: *mut string_view,
    ) -> *mut string {
        rt::scoped!(
            __split_buffer<string>,
            v = __split_buffer::new_2(
                Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut string = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::<allocator<string>>::construct_i8(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_basic_string_string_allocator(this: *mut Self) -> *mut string {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_allocator_3(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_basic_string_string_allocator(this);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_string_view_basic_string_view(this: *mut Self, __args: *mut string_view) -> *mut string {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<string>>::construct_i8(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                *__args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_view_basic_string_view(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn erase_string(this: *mut Self, __position: __wrap_iter<*const string>) -> __wrap_iter<*mut string> {
        rt::check!(!eq_wrap_iter_ptr(__position, Self::end_mut(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps: isize = sub_wrap_iter(__position, Self::cbegin(this));
        let p: *mut string = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).offset(ps);
        Self::__destruct_at_end_ptr_2(
            this,
            move_(p.add(1), __vector_layout::__end_ptr_mut(&raw mut (*this).__layout), p),
        );
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn emplace_string(
        this: *mut Self,
        __position: __wrap_iter<*const string>,
        __args: *mut string,
    ) -> __wrap_iter<*mut string> {
        let mut p: *mut string = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if Self::size(this) != Self::capacity(this) {
            let end: *mut string = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity_string(this, __args);
            } else {
                rt::local!(tmp, __temp_value<string>);
                __temp_value::<string>::construct_string(
                    tmp,
                    __vector_layout::__alloc_mut(&raw mut (*this).__layout),
                    __args,
                );
                let _tmp = rt::guard(tmp);
                Self::__move_range_3(this, p, end, p.add(1));
                string::assign_move(p, __temp_value::get(tmp));
            }
        } else {
            rt::scoped!(
                __split_buffer<string>,
                v = __split_buffer::new_2(
                    Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
                    rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __split_buffer::<string>::emplace_back_string(&raw mut v, __args);
            p = __vector_layout::__relocate_with_pivot_split_buffer_ref(&raw mut (*this).__layout, &raw mut v, p);
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn resize_string(this: *mut Self, __new_size: usize) {
        let current_size: usize = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end_usize(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::scoped!(
                    __split_buffer<string>,
                    v = __split_buffer::new_2(
                        Self::__recommend_2(this, __new_size),
                        current_size,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::__construct_at_end_2(&raw mut v, __new_size.wrapping_sub(current_size));
                __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end_ptr_2(
                this,
                __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).add(__new_size),
            );
        }
    }
}

impl vector<usize, allocator<usize>> {
    #[inline]
    pub unsafe fn with_n_and_value_usize(__n: usize, __x: *const usize) -> Self {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let mut guard = rt::room!(__exception_guard_exceptions<VectorDestroyVectorElementOfImplCorpusType>);
        __make_exception_guard::<VectorDestroyVectorElementOfImplCorpusType, _>(
            &raw mut guard,
            VectorDestroyVectorElementOfImplCorpusType::new(&raw mut this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__vallocate_2(&raw mut this, __n);
            Self::__construct_at_end_with_value_usize(&raw mut this, __n, __x);
        }
        __exception_guard_exceptions::__complete(&raw mut guard);
        this
    }

    #[inline]
    pub unsafe fn push_back_copy_usize(this: *mut Self, __x: usize) { Self::emplace_back_usize(this, __x); }

    ///  Copy constructs __n objects starting at __layout_.__end_ptr() from __x
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == old size() + __n
    ///  Postcondition:  [i] == __x for all i in [size() - __n, __n)
    #[inline]
    pub unsafe fn __construct_at_end_with_value_usize(this: *mut Self, __n: usize, __x: *const usize) {
        rt::scoped!(
            VectorConstructTransactionElementOfImplCorpusType,
            tx = VectorConstructTransactionElementOfImplCorpusType::new(this, __n)
        );
        let new_end = tx.__new_end;
        let mut pos = tx.__pos;
        while pos as *const usize != new_end {
            allocator_traits::construct_with_arg_allocator(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                pos,
                *__x,
            );
            pos = pos.add(1);
            tx.__pos = pos;
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_usize(this: *mut Self, __args: usize) -> *mut usize {
        rt::scoped!(
            SplitBufferUsize,
            v = SplitBufferUsize::new(
                Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut usize = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg_allocator(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate_usize(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_usize(this: *mut Self, __args: usize) -> *mut usize {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg_allocator(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_usize(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorStringVector {
    #[inline]
    pub unsafe fn destroy_string_vector(this: *mut Self) {
        VectorDestroyVectorStringVector::call_string_vector(&mut VectorDestroyVectorStringVector::new(this));
    }

    #[inline]
    pub unsafe fn clear_string_vector(this: *mut Self) {
        Self::__base_destruct_at_end_string_vector(
            this,
            VectorLayoutStringVector::__begin_ptr_mut(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_string_vector(
        this: *mut Self,
        __new_last: *mut vector<string, allocator<string>>,
    ) {
        let mut soon_to_be_end: *mut vector<string, allocator<string>> =
            VectorLayoutStringVector::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            AllocatorTraitsStringVector::destroy_string_vector(
                *VectorLayoutStringVector::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutStringVector::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl VectorDeclaration {
    #[inline]
    pub unsafe fn destroy_declaration(this: *mut Self) {
        VectorDestroyVectorDeclarationVector::call_declaration(&mut VectorDestroyVectorDeclarationVector::new(this));
    }

    #[inline]
    pub unsafe fn clear_declaration(this: *mut Self) {
        Self::__base_destruct_at_end_declaration(
            this,
            VectorLayoutDeclaration::__begin_ptr_mut(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_declaration(
        this: *mut Self,
        __new_last: *mut vector<*mut Declaration, allocator<*mut Declaration>>,
    ) {
        let mut soon_to_be_end: *mut vector<*mut Declaration, allocator<*mut Declaration>> =
            VectorLayoutDeclaration::__end_ptr_mut(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            AllocatorTraitsDeclaration::destroy_declaration(
                *VectorLayoutDeclaration::__alloc_mut(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutDeclaration::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl VectorGenericCallable {
    #[inline]
    pub unsafe fn new_copy_generic_callable(__x: *const Self) -> Self {
        let mut this = Self {
            __layout: VectorLayoutGenericCallable::with_allocator(
                allocator_traits::select_on_container_copy_construction(*VectorLayoutGenericCallable::__alloc(
                    &raw const (*__x).__layout,
                )),
            ),
            _of: PhantomData,
        };
        Self::__init_with_size_generic_callable(
            &raw mut this,
            VectorLayoutGenericCallable::__begin_ptr(&raw const (*__x).__layout),
            VectorLayoutGenericCallable::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[inline]
    pub unsafe fn __init_with_size_generic_callable(
        this: *mut Self,
        __first: *const pair<*mut GenericCallable, string>,
        __last: *const pair<*mut GenericCallable, string>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_exceptions<VectorDestroyVectorGenericCallablePair>);
        __make_exception_guard::<VectorDestroyVectorGenericCallablePair, _>(
            &raw mut guard,
            VectorDestroyVectorGenericCallablePair::new(this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__vallocate_2(this, __n);
            Self::__construct_at_end_first_generic_callable(this, __first, __last, __n);
        }
        __exception_guard_exceptions::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_generic_callable(
        this: *mut Self,
        __first: *const pair<*mut GenericCallable, string>,
        __last: *const pair<*mut GenericCallable, string>,
        __n: usize,
    ) {
        rt::scoped!(
            VectorConstructTransactionGenericCallable,
            tx = VectorConstructTransactionGenericCallable::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_generic_callable(
            VectorLayoutGenericCallable::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }
}

impl vector<VisitResult, allocator<VisitResult>> {
    #[inline]
    pub unsafe fn new_copy_visit_result(__x: *const Self) -> Self {
        let mut this = Self {
            __layout: __vector_layout::with_allocator(allocator_traits::select_on_container_copy_construction(
                *__vector_layout::__alloc(&raw const (*__x).__layout),
            )),
            _of: PhantomData,
        };
        Self::__init_with_size_visit_result(
            &raw mut this,
            __vector_layout::__begin_ptr(&raw const (*__x).__layout),
            __vector_layout::__end_ptr(&raw const (*__x).__layout),
            Self::size(__x),
        );
        this
    }

    #[inline]
    pub unsafe fn from_initializer_list_visit_result(__il: initializer_list<VisitResult>) -> Self {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        Self::__init_with_size_visit_result(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }

    #[inline]
    pub unsafe fn back_mut_visit_result(this: *mut Self) -> *mut VisitResult {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end_mut(this).index(-1)
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_visit_result(
        this: *mut Self,
        __position: __wrap_iter<*const VisitResult>,
        __first: __wrap_iter<*mut VisitResult>,
        __last: __wrap_iter<*mut VisitResult>,
    ) -> __wrap_iter<*mut VisitResult> {
        Self::__insert_with_size_visit_result(this, __position, __first, __last, distance_2(__first, __last))
    }

    #[inline]
    pub unsafe fn __init_with_size_visit_result(
        this: *mut Self,
        __first: *const VisitResult,
        __last: *const VisitResult,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_exceptions<VectorDestroyVectorVisitResult>);
        __make_exception_guard::<VectorDestroyVectorVisitResult, _>(
            &raw mut guard,
            VectorDestroyVectorVisitResult::new(this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__vallocate_2(this, __n);
            Self::__construct_at_end_first_visit_result(this, __first, __last, __n);
        }
        __exception_guard_exceptions::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_visit_result(
        this: *mut Self,
        __first: *const VisitResult,
        __last: *const VisitResult,
        __n: usize,
    ) {
        rt::scoped!(VectorConstructTransactionVisitResult, tx = VectorConstructTransactionVisitResult::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_visit_result(
            __vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_visit_result_wrap_iter(
        this: *mut Self,
        __first: __wrap_iter<*mut VisitResult>,
        __last: __wrap_iter<*mut VisitResult>,
        __n: usize,
    ) {
        rt::scoped!(VectorConstructTransactionVisitResult, tx = VectorConstructTransactionVisitResult::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_visit_result_wrap_iter(
            __vector_layout::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline]
    pub unsafe fn __move_range_visit_result(
        this: *mut Self,
        __from_s: *mut VisitResult,
        __from_e: *mut VisitResult,
        __to: *mut VisitResult,
    ) {
        let old_last: *mut VisitResult = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(
                VectorConstructTransactionVisitResult,
                tx = VectorConstructTransactionVisitResult::new(this, rt::ptr_diff(__from_e, i) as usize)
            );
            let mut pos = tx.__pos;
            while i < __from_e {
                allocator_traits::construct_with_arg_allocator_4(
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos = pos;
            }
        }
        move_backward_ptr_2(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __insert_with_size_visit_result(
        this: *mut Self,
        __position: __wrap_iter<*const VisitResult>,
        __first: __wrap_iter<*mut VisitResult>,
        __last: __wrap_iter<*mut VisitResult>,
        __n: isize,
    ) -> __wrap_iter<*mut VisitResult> {
        let mut p: *mut VisitResult = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end: *mut VisitResult = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m: __wrap_iter<*mut VisitResult> = next(__first, dx);
                    Self::__construct_at_end_first_visit_result_wrap_iter(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range_visit_result(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_4::<_, _, __unwrap_iter_impl<__wrap_iter<*mut VisitResult>>>(
                            this, __first, dx, p,
                        );
                    }
                } else {
                    Self::__move_range_visit_result(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_4::<_, _, __unwrap_iter_impl<__wrap_iter<*mut VisitResult>>>(
                        this, __first, __n, p,
                    );
                }
            } else {
                rt::scoped!(
                    __split_buffer<VisitResult>,
                    v = __split_buffer::new_2(
                        Self::__recommend_2(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<VisitResult>::__construct_at_end_with_size_visit_result(
                    &raw mut v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout::<VisitResult, allocator<VisitResult>>::__relocate_with_pivot_visit_result(
                    &raw mut (*this).__layout,
                    &raw mut v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl VectorStringPairString {
    #[inline]
    pub unsafe fn from_initializer_list_string_pair(__il: initializer_list<pair<string, string>>) -> Self {
        let mut this = Self { __layout: VectorLayoutStringPairString::new(), _of: PhantomData };
        Self::__init_with_size_string_pair(&raw mut this, __il.begin(), __il.end(), __il.size());
        this
    }

    #[inline]
    pub unsafe fn push_back_string_pair_string(this: *mut Self, __x: *mut pair<string, string>) {
        Self::emplace_back_string_pair_string_move(this, __x);
    }

    #[inline]
    pub unsafe fn __init_with_size_string_pair(
        this: *mut Self,
        __first: *const pair<string, string>,
        __last: *const pair<string, string>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_exceptions<VectorDestroyVectorStringPairPairString>);
        __make_exception_guard::<VectorDestroyVectorStringPairPairString, _>(
            &raw mut guard,
            VectorDestroyVectorStringPairPairString::new(this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__vallocate_2(this, __n);
            Self::__construct_at_end_first_string_pair(this, __first, __last, __n);
        }
        __exception_guard_exceptions::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_string_pair(
        this: *mut Self,
        __first: *const pair<string, string>,
        __last: *const pair<string, string>,
        __n: usize,
    ) {
        rt::scoped!(
            VectorConstructTransactionStringPairString,
            tx = VectorConstructTransactionStringPairString::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_string(
            VectorLayoutStringPairString::__alloc_mut(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_pair_string_move(
        this: *mut Self,
        __args: *mut pair<string, string>,
    ) -> *mut pair<string, string> {
        rt::scoped!(
            __split_buffer<pair<string, string>>,
            v = __split_buffer::new_2(
                Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutStringPairString::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut pair<string, string> = SplitBufferSizeLayoutStringPairString::end(&raw mut v.base);
        allocator_traits::construct_string_move_string_pair(
            *VectorLayoutStringPairString::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutStringPairString::__set_sentinel(&raw mut v.base, end);
        VectorLayoutStringPairString::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_pair_string_move(
        this: *mut Self,
        __args: *mut pair<string, string>,
    ) -> *mut pair<string, string> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_string_move_string_pair(
                *VectorLayoutStringPairString::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutStringPairString::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutStringPairString::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_pair_string_move(this, __args);
        }
        VectorLayoutStringPairString::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<*const JsonObject, allocator<*const JsonObject>> {
    #[inline]
    pub unsafe fn back_mut_json_object(this: *mut Self) -> *mut *const JsonObject {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end_mut(this).index(-1)
    }

    #[inline]
    pub unsafe fn back_json_object(this: *const Self) -> *const *const JsonObject {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:447: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).index(-1)
    }

    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_json_object(this: *mut Self, __args: *const *const JsonObject) {
        rt::scoped!(VectorConstructTransactionJsonObject, tx = VectorConstructTransactionJsonObject::new(this, 1));
        allocator_traits::construct_with_arg_allocator(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            tx.__pos,
            *__args,
        );
        tx.__pos = tx.__pos.add(1);
    }

    #[inline]
    pub unsafe fn insert_copy_json_object(
        this: *mut Self,
        __position: __wrap_iter<*const *const JsonObject>,
        __x: *const *const JsonObject,
    ) -> __wrap_iter<*mut *const JsonObject> {
        Self::emplace_json_object(this, __position, __x)
    }

    #[inline]
    pub unsafe fn emplace_json_object(
        this: *mut Self,
        __position: __wrap_iter<*const *const JsonObject>,
        __args: *const *const JsonObject,
    ) -> __wrap_iter<*mut *const JsonObject> {
        let mut p: *mut *const JsonObject = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if Self::size(this) != Self::capacity(this) {
            let end: *mut *const JsonObject = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity_json_object(this, __args);
            } else {
                rt::local!(tmp, __temp_value<*const JsonObject>);
                __temp_value::construct_ptr(tmp, __vector_layout::__alloc_mut(&raw mut (*this).__layout), *__args);
                Self::__move_range_ptr(this, p, end, p.add(1));
                *p = *__temp_value::get(tmp);
            }
        } else {
            rt::scoped!(
                __split_buffer<*const JsonObject>,
                v = __split_buffer::new_2(
                    Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
                    rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                )
            );
            __split_buffer::<*const JsonObject>::emplace_back_json_object(&raw mut v, __args);
            p = __vector_layout::__relocate_with_pivot_split_buffer_ref(&raw mut (*this).__layout, &raw mut v, p);
        }
        Self::__make_iter(this, p)
    }
}

impl vector<*const Item, allocator<*const Item>> {
    #[inline]
    pub unsafe fn back_mut_item_ptr(this: *mut Self) -> *mut *const Item {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end_mut(this).index(-1)
    }
}

impl VectorNamespace {
    #[inline]
    pub unsafe fn back_mut_namespace(this: *mut Self) -> *mut unique_ptr<Namespace, default_delete<Namespace>> {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end_mut(this).index(-1)
    }
}

impl VectorRule {
    #[inline]
    pub unsafe fn back_mut_rule(this: *mut Self) -> *mut unique_ptr<Rule, default_delete<Rule>> {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end_mut(this).index(-1)
    }
}

impl vector<DefinitionLocation, allocator<DefinitionLocation>> {
    #[inline]
    pub unsafe fn back_mut_definition_location(this: *mut Self) -> *mut DefinitionLocation {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end_mut(this).index(-1)
    }

    #[inline]
    pub unsafe fn resize_definition_location(this: *mut Self, __new_size: usize) {
        let current_size: usize = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end_usize(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::scoped!(
                    __split_buffer<DefinitionLocation>,
                    v = __split_buffer::new_2(
                        Self::__recommend_2(this, __new_size),
                        current_size,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::__construct_at_end_2(&raw mut v, __new_size.wrapping_sub(current_size));
                __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).add(__new_size));
        }
    }
}

impl vector<Field, allocator<Field>> {
    #[inline]
    pub unsafe fn back_mut_field(this: *mut Self) -> *mut Field {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end_mut(this).index(-1)
    }

    #[inline]
    pub unsafe fn back_field(this: *const Self) -> *const Field {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:447: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).index(-1)
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_field(
        this: *mut Self,
        __position: __wrap_iter<*const Field>,
        __first: __wrap_iter<*const Field>,
        __last: __wrap_iter<*const Field>,
    ) -> __wrap_iter<*mut Field> {
        Self::__insert_with_size_field(this, __position, __first, __last, distance_2(__first, __last))
    }

    #[inline]
    pub unsafe fn __insert_with_size_field(
        this: *mut Self,
        __position: __wrap_iter<*const Field>,
        __first: __wrap_iter<*const Field>,
        __last: __wrap_iter<*const Field>,
        __n: isize,
    ) -> __wrap_iter<*mut Field> {
        let mut p: *mut Field = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end: *mut Field = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m: __wrap_iter<*const Field> = next(__first, dx);
                    Self::__construct_at_end_first_3(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_3(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_4::<_, _, __unwrap_iter_impl<__wrap_iter<*const Field>>>(
                            this, __first, dx, p,
                        );
                    }
                } else {
                    Self::__move_range_3(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_4::<_, _, __unwrap_iter_impl<__wrap_iter<*const Field>>>(
                        this, __first, __n, p,
                    );
                }
            } else {
                rt::scoped!(
                    __split_buffer<Field>,
                    v = __split_buffer::new_2(
                        Self::__recommend_2(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<Field>::__construct_at_end_with_size_field(&raw mut v, __first, __n as usize);
                p = __vector_layout::__relocate_with_pivot_split_buffer_ref_4(&raw mut (*this).__layout, &raw mut v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector<Instruction, allocator<Instruction>> {
    #[inline]
    pub unsafe fn back_mut_instruction(this: *mut Self) -> *mut Instruction {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end_mut(this).index(-1)
    }

    #[inline]
    pub unsafe fn back_instruction(this: *const Self) -> *const Instruction {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:447: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).index(-1)
    }

    #[inline]
    pub unsafe fn push_back_instruction(this: *mut Self, __x: *mut Instruction) {
        Self::emplace_back_instruction(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_instruction(this: *mut Self, __args: *mut Instruction) -> *mut Instruction {
        rt::scoped!(
            __split_buffer<Instruction>,
            v = __split_buffer::new_2(
                Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut Instruction = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg_allocator_5(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::<Instruction, allocator<Instruction>>::__relocate_instruction(
            &raw mut (*this).__layout,
            &raw mut v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_instruction(this: *mut Self, __args: *mut Instruction) -> *mut Instruction {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg_allocator_5(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_instruction(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn __move_range_instruction(
        this: *mut Self,
        __from_s: *mut Instruction,
        __from_e: *mut Instruction,
        __to: *mut Instruction,
    ) {
        let old_last: *mut Instruction = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(
                VectorConstructTransactionInstruction,
                tx = VectorConstructTransactionInstruction::new(this, rt::ptr_diff(__from_e, i) as usize)
            );
            let mut pos = tx.__pos;
            while i < __from_e {
                allocator_traits::construct_with_arg_allocator_5(
                    *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos = pos;
            }
        }
        move_backward(__from_s, __from_s.offset(n), old_last);
    }
}

impl vector<Item, allocator<Item>> {
    #[inline]
    pub unsafe fn back_mut_item(this: *mut Self) -> *mut Item {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end_mut(this).index(-1)
    }
}

impl vector<ObjectSlotKind, allocator<ObjectSlotKind>> {
    #[inline]
    pub unsafe fn back_mut_object_slot_kind(this: *mut Self) -> *mut ObjectSlotKind {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end_mut(this).index(-1)
    }
}

impl JsonArray {
    #[inline]
    pub unsafe fn back_mut_json_value(this: *mut Self) -> *mut JsonValue {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end_mut(this).index(-1)
    }
}

impl vector<SourcePosition, allocator<SourcePosition>> {
    #[inline]
    pub unsafe fn push_back_copy_source_position(this: *mut Self, __x: *const SourcePosition) {
        Self::emplace_back_source_position(this, __x);
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_value_source_position(
        this: *mut Self,
        __n: usize,
        __x: *const SourcePosition,
    ) {
        rt::scoped!(
            VectorConstructTransactionSourcePosition,
            tx = VectorConstructTransactionSourcePosition::new(this, __n)
        );
        let new_end = tx.__new_end;
        let mut pos = tx.__pos;
        while pos as *const SourcePosition != new_end {
            allocator_traits::construct_with_arg_allocator_7(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                pos,
                __x,
            );
            pos = pos.add(1);
            tx.__pos = pos;
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_source_position(
        this: *mut Self,
        __args: *const SourcePosition,
    ) -> *mut SourcePosition {
        rt::scoped!(
            __split_buffer<SourcePosition>,
            v = __split_buffer::new_2(
                Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut SourcePosition = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_arg_allocator_7(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_source_position(this: *mut Self, __args: *const SourcePosition) -> *mut SourcePosition {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_arg_allocator_7(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_source_position(this, __args);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn resize_with_value_source_position(this: *mut Self, __new_size: usize, __x: *const SourcePosition) {
        let current_size: usize = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end_with_value_source_position(this, __new_size.wrapping_sub(current_size), __x);
            } else {
                rt::scoped!(
                    __split_buffer<SourcePosition>,
                    v = __split_buffer::new_2(
                        Self::__recommend_2(this, __new_size),
                        current_size,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<SourcePosition>::__construct_at_end_with_value_source_position(
                    &raw mut v,
                    __new_size.wrapping_sub(current_size),
                    __x,
                );
                __vector_layout::__relocate(&raw mut (*this).__layout, &raw mut v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(this, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout).add(__new_size));
        }
    }
}

impl VectorStringPairJsonValue_2 {
    #[inline]
    pub unsafe fn push_back_string_pair_json_value(this: *mut Self, __x: *mut pair<string, JsonValue>) {
        Self::emplace_back_string_pair_json_value(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_pair_json_value(
        this: *mut Self,
        __args: *mut pair<string, JsonValue>,
    ) -> *mut pair<string, JsonValue> {
        rt::scoped!(
            __split_buffer<pair<string, JsonValue>>,
            v = __split_buffer::new_2(
                Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutStringPairJsonValue_2::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut pair<string, JsonValue> = SplitBufferSizeLayoutStringPairJsonValue_2::end(&raw mut v.base);
        allocator_traits::construct_string_move_string_pair(
            *VectorLayoutStringPairJsonValue_2::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutStringPairJsonValue_2::__set_sentinel(&raw mut v.base, end);
        VectorLayoutStringPairJsonValue_2::__relocate_string(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_pair_json_value(
        this: *mut Self,
        __args: *mut pair<string, JsonValue>,
    ) -> *mut pair<string, JsonValue> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_string_move_string_pair(
                *VectorLayoutStringPairJsonValue_2::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutStringPairJsonValue_2::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutStringPairJsonValue_2::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_pair_json_value(this, __args);
        }
        VectorLayoutStringPairJsonValue_2::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<*mut Declaration, allocator<*mut Declaration>> {
    #[inline]
    pub unsafe fn insert_copy_with_last_declaration(
        this: *mut Self,
        __position: __wrap_iter<*const *mut Declaration>,
        __first: __wrap_iter<*mut *mut Declaration>,
        __last: __wrap_iter<*mut *mut Declaration>,
    ) -> __wrap_iter<*mut *mut Declaration> {
        Self::__insert_with_size_declaration(this, __position, __first, __last, distance_2(__first, __last))
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_declaration(
        this: *mut Self,
        __first: __wrap_iter<*mut *mut Declaration>,
        __n: isize,
        __position: *mut *mut Declaration,
    ) {
        __copy_n(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __insert_with_size_declaration(
        this: *mut Self,
        __position: __wrap_iter<*const *mut Declaration>,
        __first: __wrap_iter<*mut *mut Declaration>,
        __last: __wrap_iter<*mut *mut Declaration>,
        __n: isize,
    ) -> __wrap_iter<*mut *mut Declaration> {
        let mut p: *mut *mut Declaration = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__position, Self::begin_mut(this)));
        if __n > 0 {
            if __n <= __vector_layout::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end: *mut *mut Declaration = __vector_layout::__end_ptr_mut(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m: __wrap_iter<*mut *mut Declaration> = next(__first, dx);
                    Self::__construct_at_end_first_5(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_ptr(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_declaration(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_ptr(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_declaration(this, __first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<*mut Declaration>,
                    v = __split_buffer::new_2(
                        Self::__recommend_2(this, Self::size(this).wrapping_add(__n as usize)),
                        rt::ptr_diff(p, __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)) as usize,
                        *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
                    )
                );
                __split_buffer::<*mut Declaration>::__construct_at_end_with_size_declaration(
                    &raw mut v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout::__relocate_with_pivot_split_buffer_ref(&raw mut (*this).__layout, &raw mut v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl rt::Destroy for vector<*const JsonObject, allocator<*const JsonObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const JsonObject, allocator<*const JsonObject>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<*const AggregateType, allocator<*const AggregateType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const AggregateType, allocator<*const AggregateType>>) {
        vector::destroy_3(this)
    }
}

impl rt::Destroy for vector<*const BuiltinPointerType, allocator<*const BuiltinPointerType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const BuiltinPointerType, allocator<*const BuiltinPointerType>>) {
        vector::destroy_3(this)
    }
}

impl rt::Destroy for vector<*const ClassType, allocator<*const ClassType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const ClassType, allocator<*const ClassType>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<*const ExternMacro, allocator<*const ExternMacro>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const ExternMacro, allocator<*const ExternMacro>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<*const Item, allocator<*const Item>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*const Item, allocator<*const Item>>) { vector::destroy_3(this) }
}

impl rt::Destroy for TypeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeVector) { TypeVector::destroy_3(this) }
}

impl rt::Destroy for VectorTypePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTypePtr) { VectorTypePtr::destroy_3(this) }
}

impl rt::Destroy for VectorStringPairJsonValue_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringPairJsonValue_2) { VectorStringPairJsonValue_2::destroy_7(this) }
}

impl rt::Destroy for VectorGenericCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGenericCallable) { VectorGenericCallable::destroy_4(this) }
}

impl rt::Destroy for VectorSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSourcePosition) { VectorSourcePosition::destroy_3(this) }
}

impl rt::Destroy for VectorTorqueMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTorqueMacro) { VectorTorqueMacro::destroy_3(this) }
}

impl rt::Destroy for VectorInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorInstanceTypeTree) { VectorInstanceTypeTree::destroy_6(this) }
}

impl rt::Destroy for VectorAggregateType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorAggregateType) { VectorAggregateType::destroy_4(this) }
}

impl rt::Destroy for VectorAstNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorAstNode) { VectorAstNode::destroy_4(this) }
}

impl rt::Destroy for vector<UniquePtrLocalLabel, allocator<UniquePtrLocalLabel>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<UniquePtrLocalLabel, allocator<UniquePtrLocalLabel>>) {
        let _hidden = rt::hide_thrown();
        vector::<UniquePtrLocalLabel, allocator<UniquePtrLocalLabel>>::destroy_6(this)
    }
}

impl rt::Destroy for vector<UniquePtrLocalValue, allocator<UniquePtrLocalValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<UniquePtrLocalValue, allocator<UniquePtrLocalValue>>) {
        let _hidden = rt::hide_thrown();
        vector::<UniquePtrLocalValue, allocator<UniquePtrLocalValue>>::destroy_6(this)
    }
}

impl rt::Destroy for VectorBitFieldStructType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBitFieldStructType) { VectorBitFieldStructType::destroy_4(this) }
}

impl rt::Destroy for VectorDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDeclarable) { VectorDeclarable::destroy_4(this) }
}

impl rt::Destroy for VectorNamespace {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNamespace) { VectorNamespace::destroy_4(this) }
}

impl rt::Destroy for VectorRule {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorRule) { VectorRule::destroy_6(this) }
}

impl rt::Destroy for VectorSymbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSymbol) { VectorSymbol::destroy_6(this) }
}

impl rt::Destroy for VectorTypeUniquePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTypeUniquePtr) { VectorTypeUniquePtr::destroy_4(this) }
}

impl rt::Destroy for VectorStringVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringVector) { VectorStringVector::destroy_string_vector(this) }
}

impl rt::Destroy for VectorDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDeclaration) { VectorDeclaration::destroy_declaration(this) }
}

impl rt::Destroy for vector<Annotation, allocator<Annotation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Annotation, allocator<Annotation>>) { vector::destroy_4(this) }
}

impl rt::Destroy for VectorLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorLocalLabel) { VectorLocalLabel::destroy_3(this) }
}

impl rt::Destroy for vector<BitField, allocator<BitField>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BitField, allocator<BitField>>) { vector::destroy_4(this) }
}

impl rt::Destroy for vector<BitFieldDeclaration, allocator<BitFieldDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>) {
        vector::destroy_3(this)
    }
}

impl rt::Destroy for vector<*mut Block, allocator<*mut Block>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Block, allocator<*mut Block>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<*mut Builtin, allocator<*mut Builtin>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Builtin, allocator<*mut Builtin>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<ClassFieldExpression, allocator<ClassFieldExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ClassFieldExpression, allocator<ClassFieldExpression>>) {
        vector::destroy_4(this)
    }
}

impl rt::Destroy for vector<ConditionalAnnotation, allocator<ConditionalAnnotation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ConditionalAnnotation, allocator<ConditionalAnnotation>>) {
        vector::destroy_4(this)
    }
}

impl rt::Destroy for vector<*mut Declarable, allocator<*mut Declarable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Declarable, allocator<*mut Declarable>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<*mut Declaration, allocator<*mut Declaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Declaration, allocator<*mut Declaration>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<DefinitionLocation, allocator<DefinitionLocation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<DefinitionLocation, allocator<DefinitionLocation>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<EnumDescription, allocator<EnumDescription>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<EnumDescription, allocator<EnumDescription>>) { vector::destroy_4(this) }
}

impl rt::Destroy for vector<EnumDescriptionEntry, allocator<EnumDescriptionEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<EnumDescriptionEntry, allocator<EnumDescriptionEntry>>) {
        vector::destroy_4(this)
    }
}

impl rt::Destroy for vector<EnumEntry, allocator<EnumEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<EnumEntry, allocator<EnumEntry>>) { vector::destroy_4(this) }
}

impl rt::Destroy for vector<*mut Expression, allocator<*mut Expression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Expression, allocator<*mut Expression>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<Field, allocator<Field>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Field, allocator<Field>>) { vector::destroy_4(this) }
}

impl rt::Destroy for vector<*mut GenericCallable, allocator<*mut GenericCallable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut GenericCallable, allocator<*mut GenericCallable>>) {
        vector::destroy_3(this)
    }
}

impl rt::Destroy for GenericParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut GenericParameters) { GenericParameters::destroy_3(this) }
}

impl rt::Destroy for vector<*mut GenericType, allocator<*mut GenericType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut GenericType, allocator<*mut GenericType>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<KytheInlineMetadata, allocator<KytheInlineMetadata>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<KytheInlineMetadata, allocator<KytheInlineMetadata>>) {
        vector::destroy_4(this)
    }
}

impl rt::Destroy for NameVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut NameVector) { NameVector::destroy_3(this) }
}

impl rt::Destroy for vector<Instruction, allocator<Instruction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Instruction, allocator<Instruction>>) { vector::destroy_4(this) }
}

impl rt::Destroy for vector<Item, allocator<Item>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Item, allocator<Item>>) { vector::destroy_3(this) }
}

impl rt::Destroy for LabelAndTypesVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut LabelAndTypesVector) { LabelAndTypesVector::destroy_4(this) }
}

impl rt::Destroy for LabelDeclarationVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut LabelDeclarationVector) { LabelDeclarationVector::destroy_4(this) }
}

impl rt::Destroy for vector<*mut Macro, allocator<*mut Macro>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Macro, allocator<*mut Macro>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<MatchedInput, allocator<MatchedInput>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MatchedInput, allocator<MatchedInput>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<*mut Method, allocator<*mut Method>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Method, allocator<*mut Method>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<NameAndExpression, allocator<NameAndExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<NameAndExpression, allocator<NameAndExpression>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<NameAndTypeExpression, allocator<NameAndTypeExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>) {
        vector::destroy_3(this)
    }
}

impl rt::Destroy for vector<*mut Namespace, allocator<*mut Namespace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Namespace, allocator<*mut Namespace>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<ObjectSlotKind, allocator<ObjectSlotKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ObjectSlotKind, allocator<ObjectSlotKind>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<ParseResult, allocator<ParseResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ParseResult, allocator<ParseResult>>) { vector::destroy_4(this) }
}

impl rt::Destroy for vector<*mut RuntimeFunction, allocator<*mut RuntimeFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut RuntimeFunction, allocator<*mut RuntimeFunction>>) {
        vector::destroy_3(this)
    }
}

impl rt::Destroy for vector<Signature, allocator<Signature>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Signature, allocator<Signature>>) { vector::destroy_4(this) }
}

impl rt::Destroy for vector<SourceId, allocator<SourceId>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SourceId, allocator<SourceId>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<SourcePosition, allocator<SourcePosition>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SourcePosition, allocator<SourcePosition>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<*mut Statement, allocator<*mut Statement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Statement, allocator<*mut Statement>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<StructFieldExpression, allocator<StructFieldExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<StructFieldExpression, allocator<StructFieldExpression>>) {
        vector::destroy_3(this)
    }
}

impl rt::Destroy for vector<*mut Symbol, allocator<*mut Symbol>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Symbol, allocator<*mut Symbol>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<TorqueMessage, allocator<TorqueMessage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TorqueMessage, allocator<TorqueMessage>>) { vector::destroy_4(this) }
}

impl rt::Destroy for vector<*mut TryHandler, allocator<*mut TryHandler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut TryHandler, allocator<*mut TryHandler>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<*mut TypeAlias, allocator<*mut TypeAlias>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut TypeAlias, allocator<*mut TypeAlias>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<TypeChecker, allocator<TypeChecker>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TypeChecker, allocator<TypeChecker>>) { vector::destroy_4(this) }
}

impl rt::Destroy for vector<TypeConstraint, allocator<TypeConstraint>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TypeConstraint, allocator<TypeConstraint>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<*mut TypeExpression, allocator<*mut TypeExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut TypeExpression, allocator<*mut TypeExpression>>) {
        vector::destroy_3(this)
    }
}

impl rt::Destroy for vector<TypeswitchCase, allocator<TypeswitchCase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TypeswitchCase, allocator<TypeswitchCase>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<*mut Value, allocator<*mut Value>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<*mut Value, allocator<*mut Value>>) { vector::destroy_3(this) }
}

impl rt::Destroy for vector<VisitResult, allocator<VisitResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<VisitResult, allocator<VisitResult>>) { vector::destroy_4(this) }
}

impl rt::Destroy for vector<FunctionParameter, allocator<FunctionParameter>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<FunctionParameter, allocator<FunctionParameter>>) { vector::destroy_4(this) }
}

impl rt::Destroy for vector<TemplateParameter, allocator<TemplateParameter>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TemplateParameter, allocator<TemplateParameter>>) { vector::destroy_4(this) }
}

impl rt::Destroy for JsonArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonArray) { JsonArray::destroy_4(this) }
}

impl VectorSourcePosition {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_source_position_ref(
        this: *mut Self,
        __args: *mut SourcePosition,
        __args_2: *mut SourcePosition,
    ) -> *mut pair<SourcePosition, SourcePosition> {
        rt::scoped!(
            __split_buffer<pair<SourcePosition, SourcePosition>>,
            v = __split_buffer::new_2(
                Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *VectorLayoutSourcePosition::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut pair<SourcePosition, SourcePosition> =
            SplitBufferSizeLayoutSourcePosition::end(&raw mut v.base);
        allocator_traits::<allocator<pair<SourcePosition, SourcePosition>>>::construct_source_position(
            *VectorLayoutSourcePosition::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        SplitBufferSizeLayoutSourcePosition::__set_sentinel(&raw mut v.base, end);
        VectorLayoutSourcePosition::__relocate(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_source_position_ref(
        this: *mut Self,
        __args: *mut SourcePosition,
        __args_2: *mut SourcePosition,
    ) -> *mut pair<SourcePosition, SourcePosition> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair<SourcePosition, SourcePosition>>>::construct_source_position(
                *VectorLayoutSourcePosition::__alloc_mut(&raw mut (*this).__layout),
                VectorLayoutSourcePosition::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
            );
            VectorLayoutSourcePosition::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_source_position_ref(this, __args, __args_2);
        }
        VectorLayoutSourcePosition::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<EnumDescriptionEntry, allocator<EnumDescriptionEntry>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_basic_string_string_ref(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut string,
    ) -> *mut EnumDescriptionEntry {
        rt::scoped!(
            __split_buffer<EnumDescriptionEntry>,
            v = __split_buffer::new_2(
                Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut EnumDescriptionEntry = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_2_args_allocator_ref::<string, *mut string, _, _>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate_split_buffer_6(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_basic_string_string_ref(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut string,
    ) -> *mut EnumDescriptionEntry {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_2_args_allocator_ref::<string, *mut string, _, _>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_basic_string_string_ref(this, __args, __args_2);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<FunctionParameter, allocator<FunctionParameter>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_basic_string_string_basic_string(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut string,
        __args_3: *mut string,
    ) -> *mut FunctionParameter {
        rt::scoped!(
            __split_buffer<FunctionParameter>,
            v = __split_buffer::new_2(
                Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
                Self::size(this),
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout)
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut FunctionParameter = __split_buffer_size_layout::end(&raw mut v.base);
        allocator_traits::construct_with_3_args_allocator::<_, string, string, string, _, _, _>(
            *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout::__set_sentinel(&raw mut v.base, end);
        __vector_layout::__relocate_split_buffer_6(&raw mut (*this).__layout, &raw mut v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_basic_string_string_basic_string(
        this: *mut Self,
        __args: *mut string,
        __args_2: *mut string,
        __args_3: *mut string,
    ) -> *mut FunctionParameter {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::construct_with_3_args_allocator::<FunctionParameter, string, string, string, _, _, _>(
                *__vector_layout::__alloc_mut(&raw mut (*this).__layout),
                __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_basic_string_string_basic_string(this, __args, __args_2, __args_3);
        }
        __vector_layout::__end_ptr_mut(&raw mut (*this).__layout).sub(1)
    }
}

impl vector<*mut Block, allocator<*mut Block>> {
    #[inline]
    pub unsafe fn erase_wrap_iter_block(
        this: *mut Self,
        __first: __wrap_iter<*const *mut Block>,
        __last: __wrap_iter<*const *mut Block>,
    ) -> __wrap_iter<*mut *mut Block> {
        rt::check!(le(cmp(__first, __last), CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p: *mut *mut Block = __vector_layout::__begin_ptr_mut(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter(__first, Self::begin_mut(this)));
        if !eq_wrap_iter_wrap_iter(__first, __last) {
            Self::__destruct_at_end(
                this,
                move_ptr_ptr(
                    p.offset(sub_wrap_iter(__last, __first)),
                    __vector_layout::__end_ptr_mut(&raw mut (*this).__layout),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }
}
