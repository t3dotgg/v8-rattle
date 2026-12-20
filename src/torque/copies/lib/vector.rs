//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h, third_party/libc++/src/include/__vector/layout.h, third_party/libc++/src/include/__vector/vector.h

use crate::imports::__libcpp_verbose_abort;
use crate::lib::algorithm::{equal_ptr___wrap_iter, move_ptr_ptr};
use crate::lib::compare::{CmpUnspecifiedParam, le};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{
    ReverseIteratorString_2, __wrap_iter, cmp, distance_4, eq_wrap_iter_ptr, eq_wrap_iter_wrap_iter, next,
    sub_wrap_iter, sub_wrap_iter_ptr_wrap_iter,
};
use crate::lib::map::MapJsonValue;
use crate::lib::memory::{
    AllocatorSourcePosition, AllocatorTraitsStringBasicString, __temp_value, allocator, allocator_traits,
};
use crate::lib::split_buffer::{
    SplitBufferSizeLayoutEnumDescriptionEntry, SplitBufferSizeLayoutFunctionParameter,
    SplitBufferSizeLayoutInstruction, SplitBufferSizeLayoutObjectSlotKind,
    SplitBufferSizeLayoutSourcePositionAllocator, SplitBufferSizeLayoutSourcePositionPairAllocator,
    SplitBufferSizeLayoutStringAllocator, SplitBufferSizeLayoutStringPairAllocatorJsonValue_2,
    SplitBufferSourcePosition, SplitBufferUsizeAllocator, __split_buffer,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::utility::{
    PairStringBasicStringConstJsonValue, PairStringBasicStringConstStringBasicStringConst,
    __exception_guard_exceptions, __make_exception_guard, pair,
};
use crate::lib::vector::{
    VectorAggregateTypePtrAllocator, VectorAggregateTypeUniquePtrAllocator, VectorAnnotation, VectorAstNode,
    VectorBitField, VectorBitFieldDeclaration, VectorBitFieldStructType, VectorBlockPtrAllocator_2, VectorBuiltin,
    VectorBuiltinPointerType, VectorClassFieldExpression, VectorClassType, VectorConditionalAnnotation,
    VectorConstructTransactionBlock, VectorConstructTransactionClassFieldExpression,
    VectorConstructTransactionConditionalAnnotation, VectorConstructTransactionDeclarable,
    VectorConstructTransactionDeclaration, VectorConstructTransactionDefinitionLocation,
    VectorConstructTransactionElementOfImplCorpusTypeAllocator, VectorConstructTransactionExpression_2,
    VectorConstructTransactionField, VectorConstructTransactionGenericCallable,
    VectorConstructTransactionGenericParameter, VectorConstructTransactionIdentifier,
    VectorConstructTransactionInstruction, VectorConstructTransactionJsonObject,
    VectorConstructTransactionLabelDeclaration, VectorConstructTransactionLocalLabel,
    VectorConstructTransactionSourceId, VectorConstructTransactionSourcePosition,
    VectorConstructTransactionStatement_2, VectorConstructTransactionStringAllocator,
    VectorConstructTransactionStringPairAllocatorString, VectorConstructTransactionSymbol,
    VectorConstructTransactionTemplateParameter, VectorConstructTransactionTypeChecker,
    VectorConstructTransactionTypeExpression, VectorConstructTransactionTypePtrAllocator,
    VectorConstructTransactionTypePtrOptionalAllocator, VectorConstructTransactionVisitResult,
    VectorDeclarablePtrAllocator, VectorDeclarableUniquePtrAllocator, VectorDeclarationPtrAllocator,
    VectorDeclarationPtrVectorAllocator, VectorDefinitionLocation, VectorDestroyVectorDeclarationPtrVectorAllocator,
    VectorDestroyVectorElementOfImplCorpusTypeAllocator, VectorDestroyVectorStringAllocator,
    VectorDestroyVectorStringPairAllocatorString, VectorDestroyVectorStringVectorAllocator,
    VectorElementOfImplCorpusTypeAllocator, VectorEnumDescription, VectorEnumDescriptionEntry, VectorEnumEntry,
    VectorExpressionPtrAllocator_2, VectorExternMacro, VectorField, VectorFunctionParameter,
    VectorGenericCallablePtrAllocator, VectorGenericCallablePtrPairAllocator, VectorGenericParameter,
    VectorGenericType, VectorIdentifier_2, VectorInstanceTypeTree, VectorInstruction, VectorItemAllocator,
    VectorItemPtrAllocator, VectorJsonObject, VectorJsonValue_2, VectorKytheInlineMetadata, VectorLabelAndTypes,
    VectorLabelDeclaration, VectorLayoutBlockPtrAllocator_2, VectorLayoutDeclarationPtrAllocator,
    VectorLayoutDeclarationPtrVectorAllocator, VectorLayoutElementOfImplCorpusTypeAllocator,
    VectorLayoutEnumDescriptionEntry, VectorLayoutField, VectorLayoutFunctionParameter, VectorLayoutInstruction,
    VectorLayoutJsonObject, VectorLayoutObjectSlotKind, VectorLayoutSourcePositionAllocator,
    VectorLayoutSourcePositionPairAllocator, VectorLayoutStringAllocator, VectorLayoutStringPairAllocatorJsonValue_2,
    VectorLayoutStringPairAllocatorString, VectorLayoutStringVectorAllocator, VectorLayoutTypePtrAllocator,
    VectorLocalLabelBindingPtrAllocator, VectorLocalLabelBindingUniquePtrAllocator, VectorLocalValue, VectorMacro,
    VectorMatchedInput, VectorMethod, VectorNameAndExpression, VectorNameAndTypeExpression,
    VectorNamespacePtrAllocator, VectorNamespaceUniquePtrAllocator, VectorObjectSlotKind, VectorParseResult,
    VectorRuleUniquePtrAllocator, VectorRuntimeFunction, VectorSignature, VectorSourceId,
    VectorSourcePositionAllocator, VectorSourcePositionPairAllocator, VectorStatementPtrAllocator_2,
    VectorStringAllocator, VectorStringPairAllocatorJsonValue_2, VectorStringPairAllocatorString,
    VectorStringVectorAllocator, VectorStructFieldExpression, VectorSymbolPtrAllocator, VectorSymbolUniquePtrAllocator,
    VectorTemplateParameter, VectorTorqueMacro, VectorTorqueMessage, VectorTryHandler, VectorTypeAlias,
    VectorTypeChecker, VectorTypeConstraint, VectorTypeExpression, VectorTypePtrAllocator,
    VectorTypePtrOptionalAllocator, VectorTypeUniquePtrAllocator, VectorTypeswitchCase, VectorValuePtrAllocator,
    VectorVisitResult,
};
use crate::src::torque::ast::{Declaration, EnumDescriptionEntry};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::algorithm::{__copy_n_declaration, __copy_n_field, move_, move_backward};
use crate::src::torque::copies::lib::memory::{
    __uninitialized_allocator_copy_instruction, __uninitialized_allocator_copy_string,
};
use crate::src::torque::cpp_builder::FunctionParameter;
use crate::src::torque::instructions::Instruction;
use crate::src::torque::source_positions::SourcePosition;
use crate::src::torque::types::{Field, ObjectSlotKind, Type};

#[inline]
pub unsafe fn eq(__x: *const VectorTypePtrAllocator, __y: *const VectorTypePtrAllocator) -> bool {
    let sz: usize = VectorTypePtrAllocator::size(__x);
    sz == VectorTypePtrAllocator::size(__y)
        && equal_ptr___wrap_iter::<*const Type>(
            VectorTypePtrAllocator::begin_const(__x),
            VectorTypePtrAllocator::end_const(__x),
            VectorTypePtrAllocator::begin_const(__y),
        )
}

impl VectorLayoutStringPairAllocatorJsonValue_2 {
    #[inline]
    pub unsafe fn __relocate_string_pair(
        this: *mut Self,
        __buffer: *mut __split_buffer<PairStringBasicStringConstJsonValue>,
    ) {
        SplitBufferSizeLayoutStringPairAllocatorJsonValue_2::__relocate_string_pair___split_buffer(
            __buffer as *mut SplitBufferSizeLayoutStringPairAllocatorJsonValue_2,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
    }
}

impl VectorLayoutInstruction {
    #[inline]
    pub unsafe fn __relocate_instruction(this: *mut Self, __buffer: *mut __split_buffer<Instruction>) {
        SplitBufferSizeLayoutInstruction::__relocate_instruction(
            __buffer as *mut SplitBufferSizeLayoutInstruction,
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
        let result: *mut Instruction = SplitBufferSizeLayoutInstruction::__relocate_with_pivot_instruction(
            __buffer as *mut SplitBufferSizeLayoutInstruction,
            __pivot,
            &raw mut (*this).__begin,
            &raw mut (*this).__size,
            &raw mut (*this).__capacity,
        );
        result
    }
}

impl VectorDestroyVectorStringVectorAllocator {
    #[inline]
    pub unsafe fn call_string_vector(this: *mut Self) {
        if !VectorLayoutStringVectorAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorStringVectorAllocator::clear_string_vector((*this).__vec);
            allocator_traits::<allocator<VectorStringAllocator>>::deallocate_allocator_ref(
                VectorLayoutStringVectorAllocator::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutStringVectorAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorStringVectorAllocator::capacity((*this).__vec),
            );
        }
    }
}

impl VectorDestroyVectorDeclarationPtrVectorAllocator {
    #[inline]
    pub unsafe fn call_declaration(this: *mut Self) {
        if !VectorLayoutDeclarationPtrVectorAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout).is_null() {
            VectorDeclarationPtrVectorAllocator::clear_declaration((*this).__vec);
            allocator_traits::<allocator<VectorDeclarationPtrAllocator>>::deallocate_allocator_ref(
                VectorLayoutDeclarationPtrVectorAllocator::__alloc(&raw mut (*(*this).__vec).__layout),
                VectorLayoutDeclarationPtrVectorAllocator::__begin_ptr(&raw mut (*(*this).__vec).__layout),
                VectorDeclarationPtrVectorAllocator::capacity((*this).__vec),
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

impl rt::Destroy for VectorConstructTransactionTypePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTypePtrAllocator) {
        VectorConstructTransactionTypePtrAllocator::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionTypePtrOptionalAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTypePtrOptionalAllocator) {
        VectorConstructTransactionTypePtrOptionalAllocator::destroy(this)
    }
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

impl rt::Destroy for VectorConstructTransactionGenericParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionGenericParameter) {
        VectorConstructTransactionGenericParameter::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionIdentifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionIdentifier) {
        VectorConstructTransactionIdentifier::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionInstruction) {
        VectorConstructTransactionInstruction::destroy(this)
    }
}

impl rt::Destroy for VectorConstructTransactionLabelDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionLabelDeclaration) {
        VectorConstructTransactionLabelDeclaration::destroy(this)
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

impl VectorStringAllocator {
    #[inline]
    pub unsafe fn construct_from_string(this: *mut Self, __n: usize) {
        (*this).__layout = VectorLayoutStringAllocator::new();
        let mut guard = rt::room!(__exception_guard_exceptions<VectorDestroyVectorStringAllocator>);
        __make_exception_guard::<
            __exception_guard_exceptions<VectorDestroyVectorStringAllocator>,
            VectorDestroyVectorStringAllocator,
        >(&raw mut guard, VectorDestroyVectorStringAllocator::new(this));
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__vallocate_usize_2(this, __n);
            Self::__construct_at_end_string(this, __n);
        }
        __exception_guard_exceptions::<VectorDestroyVectorStringAllocator>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn construct_with_first_first_string_ptr___wrap_iter(
        this: *mut Self,
        __first: __wrap_iter<*const basic_string<i8>>,
        __last: __wrap_iter<*const basic_string<i8>>,
    ) {
        (*this).__layout = VectorLayoutStringAllocator::new();
        let n = distance_4::<__wrap_iter<*const basic_string<i8>>, *const basic_string<i8>>(__first, __last) as usize;
        Self::__init_with_size_6::<__wrap_iter<*const basic_string<i8>>>(this, __first, __last, n);
    }

    ///
    /// [vector.modifiers], modifiers
    ///
    #[inline]
    pub unsafe fn push_back_string_basic_string(this: *mut Self, __x: *const basic_string<i8>) {
        Self::emplace_back_15::<*const basic_string<i8>>(this, __x);
    }

    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_string(this: *mut Self, __args: *mut basic_string<i8>) {
        rt::scoped!(
            VectorConstructTransactionStringAllocator,
            tx = VectorConstructTransactionStringAllocator::new(this, 1)
        );
        AllocatorTraitsStringBasicString::construct_allocator_ref_10::<basic_string<i8>, *mut basic_string<i8>>(
            *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout),
            tx.__pos,
            __args,
        );
        tx.__pos = tx.__pos.add(1);
    }

    #[inline]
    pub unsafe fn insert_move_string(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
        __x: *mut basic_string<i8>,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        Self::emplace_string(this, __position, __x)
    }

    #[inline]
    pub unsafe fn insert_with_last_string_ptr___wrap_iter_reverse_iterator(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
        __first: ReverseIteratorString_2,
        __last: ReverseIteratorString_2,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        Self::__insert_with_size_string_ptr___wrap_iter_reverse_iterator(
            this,
            __position,
            __first,
            __last,
            distance_4::<ReverseIteratorString_2, __wrap_iter<*mut basic_string<i8>>>(__first, __last),
        )
    }

    ///  Default constructs __n objects starting at __layout_.__end_ptr()
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __construct_at_end_string(this: *mut Self, __n: usize) {
        rt::scoped!(
            VectorConstructTransactionStringAllocator,
            tx = VectorConstructTransactionStringAllocator::new(this, __n)
        );
        let new_end = tx.__new_end;
        let mut pos = tx.__pos;
        while pos as *const basic_string<i8> != new_end {
            AllocatorTraitsStringBasicString::construct_i8(
                *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout),
                pos,
            );
            pos = pos.add(1);
            tx.__pos = pos;
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_basic_string_string_allocator(
        this: *mut Self,
    ) -> *mut basic_string<i8> {
        rt::local!(v, __split_buffer<basic_string<i8>>);
        __split_buffer::<basic_string<i8>>::construct_usize_2(
            v,
            Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut basic_string<i8> =
            SplitBufferSizeLayoutStringAllocator::end(v as *mut SplitBufferSizeLayoutStringAllocator);
        AllocatorTraitsStringBasicString::construct_i8(
            *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout),
            end,
        );
        end = end.add(1);
        SplitBufferSizeLayoutStringAllocator::__set_sentinel(v as *mut SplitBufferSizeLayoutStringAllocator, end);
        VectorLayoutStringAllocator::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_view_basic_string_view(
        this: *mut Self,
        __args: *mut basic_string_view<i8, CharTraitsI8>,
    ) -> *mut basic_string<i8> {
        rt::local!(v, __split_buffer<basic_string<i8>>);
        __split_buffer::<basic_string<i8>>::construct_usize_2(
            v,
            Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut basic_string<i8> =
            SplitBufferSizeLayoutStringAllocator::end(v as *mut SplitBufferSizeLayoutStringAllocator);
        AllocatorTraitsStringBasicString::construct_string_basic_string_string_view(
            *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout),
            end,
            *__args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutStringAllocator::__set_sentinel(v as *mut SplitBufferSizeLayoutStringAllocator, end);
        VectorLayoutStringAllocator::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_basic_string(this: *mut Self) -> *mut basic_string<i8> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsStringBasicString::construct_i8(
                *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutStringAllocator::__end_ptr(&raw mut (*this).__layout),
            );
            VectorLayoutStringAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_basic_string_string_allocator(this);
        }
        VectorLayoutStringAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_string_view_basic_string_view(
        this: *mut Self,
        __args: *mut basic_string_view<i8, CharTraitsI8>,
    ) -> *mut basic_string<i8> {
        if Self::size(this) != Self::capacity(this) {
            AllocatorTraitsStringBasicString::construct_string_basic_string_string_view(
                *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutStringAllocator::__end_ptr(&raw mut (*this).__layout),
                *__args,
            );
            VectorLayoutStringAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_view_basic_string_view(this, __args);
        }
        VectorLayoutStringAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn erase_string(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        rt::check!(!eq_wrap_iter_ptr::<basic_string<i8>>(__position, Self::end(this)), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps: isize = sub_wrap_iter::<basic_string<i8>>(__position, Self::cbegin(this));
        let p: *mut basic_string<i8> = VectorLayoutStringAllocator::__begin_ptr(&raw mut (*this).__layout).offset(ps);
        Self::__destruct_at_end_ptr_2(
            this,
            move_(p.add(1), VectorLayoutStringAllocator::__end_ptr(&raw mut (*this).__layout), p),
        );
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn emplace_string(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
        __args: *mut basic_string<i8>,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        let mut p: *mut basic_string<i8> = VectorLayoutStringAllocator::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<basic_string<i8>>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end: *mut basic_string<i8> = VectorLayoutStringAllocator::__end_ptr(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity_string(this, __args);
            } else {
                rt::local!(tmp, __temp_value<basic_string<i8>>);
                __temp_value::<basic_string<i8>>::construct_string(
                    tmp,
                    VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout),
                    __args,
                );
                let _tmp = rt::guard(tmp);
                Self::__move_range_ptr_5(this, p, end, p.add(1));
                <basic_string<i8>>::assign_move(p, __temp_value::<basic_string<i8>>::get(tmp));
            }
        } else {
            rt::local!(v, __split_buffer<basic_string<i8>>);
            __split_buffer::<basic_string<i8>>::construct_usize_2(
                v,
                Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(p, VectorLayoutStringAllocator::__begin_ptr(&raw mut (*this).__layout)) as usize,
                *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout),
            );
            let _v = rt::guard(v);
            __split_buffer::<basic_string<i8>>::emplace_back_string(v, __args);
            p = VectorLayoutStringAllocator::__relocate_with_pivot_split_buffer_ref_2(&raw mut (*this).__layout, v, p);
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_string_ptr___wrap_iter_reverse_iterator(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
        __first: ReverseIteratorString_2,
        __last: ReverseIteratorString_2,
        __n: isize,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        let mut p: *mut basic_string<i8> = VectorLayoutStringAllocator::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<basic_string<i8>>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutStringAllocator::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end: *mut basic_string<i8> = VectorLayoutStringAllocator::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m: ReverseIteratorString_2 = next::<ReverseIteratorString_2>(__first, dx);
                    Self::__construct_at_end_first_10::<ReverseIteratorString_2, ReverseIteratorString_2>(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range_ptr_5(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_2::<ReverseIteratorString_2, ()>(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_ptr_5(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_2::<ReverseIteratorString_2, ()>(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __split_buffer<basic_string<i8>>);
                __split_buffer::<basic_string<i8>>::construct_usize_2(
                    v,
                    Self::__recommend_2(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, VectorLayoutStringAllocator::__begin_ptr(&raw mut (*this).__layout)) as usize,
                    *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout),
                );
                let _v = rt::guard(v);
                __split_buffer::<basic_string<i8>>::__construct_at_end_with_size_string_ptr___wrap_iter_reverse_iterator(v, __first, __n as usize);
                p = VectorLayoutStringAllocator::__relocate_with_pivot_split_buffer_ref_2(
                    &raw mut (*this).__layout,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn resize_string(this: *mut Self, __new_size: usize) {
        let current_size: usize = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end_string(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __split_buffer<basic_string<i8>>);
                __split_buffer::<basic_string<i8>>::construct_usize_2(
                    v,
                    Self::__recommend_2(this, __new_size),
                    current_size,
                    *VectorLayoutStringAllocator::__alloc(&raw mut (*this).__layout),
                );
                let _v = rt::guard(v);
                __split_buffer::<basic_string<i8>>::__construct_at_end_string(v, __new_size.wrapping_sub(current_size));
                VectorLayoutStringAllocator::__relocate(&raw mut (*this).__layout, v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end_ptr_2(
                this,
                VectorLayoutStringAllocator::__begin_ptr(&raw mut (*this).__layout).add(__new_size),
            );
        }
    }
}

impl VectorElementOfImplCorpusTypeAllocator {
    #[inline]
    pub unsafe fn construct_with_x_usize(this: *mut Self, __n: usize, __x: *const usize) {
        (*this).__layout = VectorLayoutElementOfImplCorpusTypeAllocator::new();
        let mut guard = rt::room!(__exception_guard_exceptions<VectorDestroyVectorElementOfImplCorpusTypeAllocator>);
        __make_exception_guard::<
            __exception_guard_exceptions<VectorDestroyVectorElementOfImplCorpusTypeAllocator>,
            VectorDestroyVectorElementOfImplCorpusTypeAllocator,
        >(&raw mut guard, VectorDestroyVectorElementOfImplCorpusTypeAllocator::new(this));
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__vallocate_usize_2(this, __n);
            Self::__construct_at_end_with_x_usize(this, __n, __x);
        }
        __exception_guard_exceptions::<VectorDestroyVectorElementOfImplCorpusTypeAllocator>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn push_back_usize(this: *mut Self, __x: usize) {
        Self::emplace_back_7::<SplitBufferUsizeAllocator>(this, __x);
    }

    ///  Copy constructs __n objects starting at __layout_.__end_ptr() from __x
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == old size() + __n
    ///  Postcondition:  [i] == __x for all i in [size() - __n, __n)
    #[inline]
    pub unsafe fn __construct_at_end_with_x_usize(this: *mut Self, __n: usize, __x: *const usize) {
        rt::scoped!(
            VectorConstructTransactionElementOfImplCorpusTypeAllocator,
            tx = VectorConstructTransactionElementOfImplCorpusTypeAllocator::new(this, __n)
        );
        let new_end = tx.__new_end;
        let mut pos = tx.__pos;
        while pos as *const usize != new_end {
            allocator_traits::<allocator<usize>>::construct_allocator_ref_8::<usize>(
                *VectorLayoutElementOfImplCorpusTypeAllocator::__alloc(&raw mut (*this).__layout),
                pos,
                *__x,
            );
            pos = pos.add(1);
            tx.__pos = pos;
        }
    }
}

impl VectorTypePtrAllocator {
    #[inline]
    pub unsafe fn construct_with_first_first_type(
        this: *mut Self,
        __first: __wrap_iter<*const *const Type>,
        __last: __wrap_iter<*const *const Type>,
    ) {
        (*this).__layout = VectorLayoutTypePtrAllocator::new();
        let n = distance_4::<__wrap_iter<*const *const Type>, *const *const Type>(__first, __last) as usize;
        Self::__init_with_size_4::<__wrap_iter<*const *const Type>>(this, __first, __last, n);
    }
}

impl VectorStringVectorAllocator {
    #[inline]
    pub unsafe fn destroy_string_vector(this: *mut Self) {
        VectorDestroyVectorStringVectorAllocator::call_string_vector(
            &mut VectorDestroyVectorStringVectorAllocator::new(this),
        );
    }

    #[inline]
    pub unsafe fn clear_string_vector(this: *mut Self) {
        Self::__base_destruct_at_end_string_vector(
            this,
            VectorLayoutStringVectorAllocator::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_string_vector(this: *mut Self, __new_last: *mut VectorStringAllocator) {
        let mut soon_to_be_end: *mut VectorStringAllocator =
            VectorLayoutStringVectorAllocator::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<VectorStringAllocator>>::destroy_string_vector(
                *VectorLayoutStringVectorAllocator::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutStringVectorAllocator::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl VectorDeclarationPtrVectorAllocator {
    #[inline]
    pub unsafe fn destroy_declaration(this: *mut Self) {
        VectorDestroyVectorDeclarationPtrVectorAllocator::call_declaration(
            &mut VectorDestroyVectorDeclarationPtrVectorAllocator::new(this),
        );
    }

    #[inline]
    pub unsafe fn clear_declaration(this: *mut Self) {
        Self::__base_destruct_at_end_declaration(
            this,
            VectorLayoutDeclarationPtrVectorAllocator::__begin_ptr(&raw mut (*this).__layout),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_declaration(this: *mut Self, __new_last: *mut VectorDeclarationPtrAllocator) {
        let mut soon_to_be_end: *mut VectorDeclarationPtrAllocator =
            VectorLayoutDeclarationPtrVectorAllocator::__end_ptr(&raw mut (*this).__layout);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<VectorDeclarationPtrAllocator>>::destroy_declaration(
                *VectorLayoutDeclarationPtrVectorAllocator::__alloc(&raw mut (*this).__layout),
                soon_to_be_end,
            );
        }
        VectorLayoutDeclarationPtrVectorAllocator::__set_bound_using_pointer(&raw mut (*this).__layout, __new_last);
    }
}

impl VectorStringPairAllocatorString {
    #[inline]
    pub unsafe fn construct_from_initializer_list_string_pair(
        this: *mut Self,
        __il: initializer_list<PairStringBasicStringConstStringBasicStringConst>,
    ) {
        (*this).__layout = VectorLayoutStringPairAllocatorString::new();
        Self::__init_with_size_string(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn __init_with_size_string(
        this: *mut Self,
        __first: *const PairStringBasicStringConstStringBasicStringConst,
        __last: *const PairStringBasicStringConstStringBasicStringConst,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_exceptions<VectorDestroyVectorStringPairAllocatorString>);
        __make_exception_guard::<
            __exception_guard_exceptions<VectorDestroyVectorStringPairAllocatorString>,
            VectorDestroyVectorStringPairAllocatorString,
        >(&raw mut guard, VectorDestroyVectorStringPairAllocatorString::new(this));
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__vallocate_usize_2(this, __n);
            Self::__construct_at_end_first_string_pair(this, __first, __last, __n);
        }
        __exception_guard_exceptions::<VectorDestroyVectorStringPairAllocatorString>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_string_pair(
        this: *mut Self,
        __first: *const PairStringBasicStringConstStringBasicStringConst,
        __last: *const PairStringBasicStringConstStringBasicStringConst,
        __n: usize,
    ) {
        rt::scoped!(
            VectorConstructTransactionStringPairAllocatorString,
            tx = VectorConstructTransactionStringPairAllocatorString::new(this, __n)
        );
        tx.__pos = __uninitialized_allocator_copy_string(
            VectorLayoutStringPairAllocatorString::__alloc(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }
}

impl VectorSourcePositionAllocator {
    #[inline]
    pub unsafe fn push_back_source_position(this: *mut Self, __x: *const SourcePosition) {
        Self::emplace_back_source_position(this, __x);
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_x_source_position(this: *mut Self, __n: usize, __x: *const SourcePosition) {
        rt::scoped!(
            VectorConstructTransactionSourcePosition,
            tx = VectorConstructTransactionSourcePosition::new(this, __n)
        );
        let new_end = tx.__new_end;
        let mut pos = tx.__pos;
        while pos as *const SourcePosition != new_end {
            allocator_traits::<allocator<SourcePosition>>::construct_allocator_ref_13(
                *VectorLayoutSourcePositionAllocator::__alloc(&raw mut (*this).__layout),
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
        rt::local!(v, __split_buffer<SourcePosition>);
        __split_buffer::<SourcePosition>::construct_usize_2(
            v,
            Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *VectorLayoutSourcePositionAllocator::__alloc(&raw mut (*this).__layout),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut SourcePosition =
            SplitBufferSizeLayoutSourcePositionAllocator::end(v as *mut SplitBufferSizeLayoutSourcePositionAllocator);
        allocator_traits::<allocator<SourcePosition>>::construct_allocator_ref_13(
            *VectorLayoutSourcePositionAllocator::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutSourcePositionAllocator::__set_sentinel(
            v as *mut SplitBufferSizeLayoutSourcePositionAllocator,
            end,
        );
        VectorLayoutSourcePositionAllocator::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_source_position(this: *mut Self, __args: *const SourcePosition) -> *mut SourcePosition {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<SourcePosition>>::construct_allocator_ref_13(
                *VectorLayoutSourcePositionAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutSourcePositionAllocator::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutSourcePositionAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_source_position(this, __args);
        }
        VectorLayoutSourcePositionAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn resize_with_x_source_position(this: *mut Self, __new_size: usize, __x: *const SourcePosition) {
        let current_size: usize = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end_with_x_source_position(this, __new_size.wrapping_sub(current_size), __x);
            } else {
                rt::local!(v, __split_buffer<SourcePosition>);
                __split_buffer::<SourcePosition>::construct_usize_2(
                    v,
                    Self::__recommend_2(this, __new_size),
                    current_size,
                    *VectorLayoutSourcePositionAllocator::__alloc(&raw mut (*this).__layout),
                );
                let _v = rt::guard(v);
                __split_buffer::<SourcePosition>::__construct_at_end_with_x_source_position(
                    v,
                    __new_size.wrapping_sub(current_size),
                    __x,
                );
                VectorLayoutSourcePositionAllocator::__relocate(&raw mut (*this).__layout, v);
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                VectorLayoutSourcePositionAllocator::__begin_ptr(&raw mut (*this).__layout).add(__new_size),
            );
        }
    }
}

impl VectorStringPairAllocatorJsonValue_2 {
    #[inline]
    pub unsafe fn push_back_move_string_pair(this: *mut Self, __x: *mut PairStringBasicStringConstJsonValue) {
        Self::emplace_back_string_pair(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_pair(
        this: *mut Self,
        __args: *mut PairStringBasicStringConstJsonValue,
    ) -> *mut PairStringBasicStringConstJsonValue {
        rt::local!(v, __split_buffer<PairStringBasicStringConstJsonValue>);
        __split_buffer::<PairStringBasicStringConstJsonValue>::construct_usize_2(
            v,
            Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *VectorLayoutStringPairAllocatorJsonValue_2::__alloc(&raw mut (*this).__layout),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut PairStringBasicStringConstJsonValue =
            SplitBufferSizeLayoutStringPairAllocatorJsonValue_2::end(
                v as *mut SplitBufferSizeLayoutStringPairAllocatorJsonValue_2,
            );
        allocator_traits::<allocator<PairStringBasicStringConstJsonValue>>::construct_allocator_ref_10::<
            PairStringBasicStringConstJsonValue,
            *mut PairStringBasicStringConstJsonValue,
        >(*VectorLayoutStringPairAllocatorJsonValue_2::__alloc(&raw mut (*this).__layout), end, __args);
        end = end.add(1);
        SplitBufferSizeLayoutStringPairAllocatorJsonValue_2::__set_sentinel(
            v as *mut SplitBufferSizeLayoutStringPairAllocatorJsonValue_2,
            end,
        );
        VectorLayoutStringPairAllocatorJsonValue_2::__relocate_string_pair(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_pair(
        this: *mut Self,
        __args: *mut PairStringBasicStringConstJsonValue,
    ) -> *mut PairStringBasicStringConstJsonValue {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<PairStringBasicStringConstJsonValue>>::construct_allocator_ref_10::<
                PairStringBasicStringConstJsonValue,
                *mut PairStringBasicStringConstJsonValue,
            >(
                *VectorLayoutStringPairAllocatorJsonValue_2::__alloc(&raw mut (*this).__layout),
                VectorLayoutStringPairAllocatorJsonValue_2::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutStringPairAllocatorJsonValue_2::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_pair(this, __args);
        }
        VectorLayoutStringPairAllocatorJsonValue_2::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorInstruction {
    #[inline]
    pub unsafe fn push_back_move_instruction(this: *mut Self, __x: *mut Instruction) {
        Self::emplace_back_instruction(this, __x);
    }

    #[inline]
    pub unsafe fn insert_with_last_instruction(
        this: *mut Self,
        __position: __wrap_iter<*const Instruction>,
        __first: __wrap_iter<*mut Instruction>,
        __last: __wrap_iter<*mut Instruction>,
    ) -> __wrap_iter<*mut Instruction> {
        Self::__insert_with_size_instruction(
            this,
            __position,
            __first,
            __last,
            distance_4::<__wrap_iter<*mut Instruction>, *mut Instruction>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __construct_at_end_first_instruction(
        this: *mut Self,
        __first: __wrap_iter<*mut Instruction>,
        __last: __wrap_iter<*mut Instruction>,
        __n: usize,
    ) {
        rt::scoped!(VectorConstructTransactionInstruction, tx = VectorConstructTransactionInstruction::new(this, __n));
        tx.__pos = __uninitialized_allocator_copy_instruction(
            VectorLayoutInstruction::__alloc(&raw mut (*this).__layout),
            __first,
            __last,
            tx.__pos,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_instruction(this: *mut Self, __args: *mut Instruction) -> *mut Instruction {
        rt::local!(v, __split_buffer<Instruction>);
        __split_buffer::<Instruction>::construct_usize_2(
            v,
            Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *VectorLayoutInstruction::__alloc(&raw mut (*this).__layout),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut Instruction =
            SplitBufferSizeLayoutInstruction::end(v as *mut SplitBufferSizeLayoutInstruction);
        allocator_traits::<allocator<Instruction>>::construct_instruction(
            *VectorLayoutInstruction::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutInstruction::__set_sentinel(v as *mut SplitBufferSizeLayoutInstruction, end);
        VectorLayoutInstruction::__relocate_instruction(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_instruction(this: *mut Self, __args: *mut Instruction) -> *mut Instruction {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Instruction>>::construct_instruction(
                *VectorLayoutInstruction::__alloc(&raw mut (*this).__layout),
                VectorLayoutInstruction::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutInstruction::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_instruction(this, __args);
        }
        VectorLayoutInstruction::__end_ptr(&raw mut (*this).__layout).sub(1)
    }

    #[inline]
    pub unsafe fn __move_range_instruction(
        this: *mut Self,
        __from_s: *mut Instruction,
        __from_e: *mut Instruction,
        __to: *mut Instruction,
    ) {
        let old_last: *mut Instruction = VectorLayoutInstruction::__end_ptr(&raw mut (*this).__layout);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            rt::scoped!(
                VectorConstructTransactionInstruction,
                tx = VectorConstructTransactionInstruction::new(this, rt::ptr_diff(__from_e, i) as usize)
            );
            let mut pos = tx.__pos;
            while i < __from_e {
                allocator_traits::<allocator<Instruction>>::construct_instruction(
                    *VectorLayoutInstruction::__alloc(&raw mut (*this).__layout),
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

    #[inline]
    pub unsafe fn __insert_with_size_instruction(
        this: *mut Self,
        __position: __wrap_iter<*const Instruction>,
        __first: __wrap_iter<*mut Instruction>,
        __last: __wrap_iter<*mut Instruction>,
        __n: isize,
    ) -> __wrap_iter<*mut Instruction> {
        let mut p: *mut Instruction = VectorLayoutInstruction::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<Instruction>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutInstruction::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end: *mut Instruction = VectorLayoutInstruction::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m: __wrap_iter<*mut Instruction> = next::<__wrap_iter<*mut Instruction>>(__first, dx);
                    Self::__construct_at_end_first_instruction(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_instruction(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_ptr___wrap_iter_4(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_instruction(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_ptr___wrap_iter_4(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __split_buffer<Instruction>);
                __split_buffer::<Instruction>::construct_usize_2(
                    v,
                    Self::__recommend_2(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, VectorLayoutInstruction::__begin_ptr(&raw mut (*this).__layout)) as usize,
                    *VectorLayoutInstruction::__alloc(&raw mut (*this).__layout),
                );
                let _v = rt::guard(v);
                __split_buffer::<Instruction>::__construct_at_end_with_size_instruction(v, __first, __n as usize);
                p = VectorLayoutInstruction::__relocate_with_pivot_instruction(&raw mut (*this).__layout, v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl VectorObjectSlotKind {
    #[inline]
    pub unsafe fn push_back_move_object_slot_kind(this: *mut Self, __x: ObjectSlotKind) {
        Self::emplace_back_object_slot_kind(this, __x);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_object_slot_kind(
        this: *mut Self,
        __args: ObjectSlotKind,
    ) -> *mut ObjectSlotKind {
        rt::local!(v, __split_buffer<ObjectSlotKind>);
        __split_buffer::<ObjectSlotKind>::construct_object_slot_kind(
            v,
            Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *VectorLayoutObjectSlotKind::__alloc(&raw mut (*this).__layout),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut ObjectSlotKind =
            SplitBufferSizeLayoutObjectSlotKind::end(v as *mut SplitBufferSizeLayoutObjectSlotKind);
        allocator_traits::<allocator<ObjectSlotKind>>::construct_allocator_ref_8::<ObjectSlotKind>(
            *VectorLayoutObjectSlotKind::__alloc(&raw mut (*this).__layout),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutObjectSlotKind::__set_sentinel(v as *mut SplitBufferSizeLayoutObjectSlotKind, end);
        VectorLayoutObjectSlotKind::__relocate_split_buffer_ref_2(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_object_slot_kind(this: *mut Self, __args: ObjectSlotKind) -> *mut ObjectSlotKind {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<ObjectSlotKind>>::construct_allocator_ref_8::<ObjectSlotKind>(
                *VectorLayoutObjectSlotKind::__alloc(&raw mut (*this).__layout),
                VectorLayoutObjectSlotKind::__end_ptr(&raw mut (*this).__layout),
                __args,
            );
            VectorLayoutObjectSlotKind::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_object_slot_kind(this, __args);
        }
        VectorLayoutObjectSlotKind::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorJsonObject {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_json_object(this: *mut Self, __args: *const *const MapJsonValue) {
        rt::scoped!(VectorConstructTransactionJsonObject, tx = VectorConstructTransactionJsonObject::new(this, 1));
        allocator_traits::<allocator<*const MapJsonValue>>::construct_allocator_ref_8::<*const MapJsonValue>(
            *VectorLayoutJsonObject::__alloc(&raw mut (*this).__layout),
            tx.__pos,
            *__args,
        );
        tx.__pos = tx.__pos.add(1);
    }

    #[inline]
    pub unsafe fn insert_json_object(
        this: *mut Self,
        __position: __wrap_iter<*const *const MapJsonValue>,
        __x: *const *const MapJsonValue,
    ) -> __wrap_iter<*mut *const MapJsonValue> {
        Self::emplace_json_object(this, __position, __x)
    }

    #[inline]
    pub unsafe fn emplace_json_object(
        this: *mut Self,
        __position: __wrap_iter<*const *const MapJsonValue>,
        __args: *const *const MapJsonValue,
    ) -> __wrap_iter<*mut *const MapJsonValue> {
        let mut p: *mut *const MapJsonValue = VectorLayoutJsonObject::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<*const MapJsonValue>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end: *mut *const MapJsonValue = VectorLayoutJsonObject::__end_ptr(&raw mut (*this).__layout);
            if p == end {
                Self::__emplace_back_assume_capacity_json_object(this, __args);
            } else {
                rt::local!(tmp, __temp_value<*const MapJsonValue>);
                __temp_value::<*const MapJsonValue>::construct_ptr_allocator_ref(
                    tmp,
                    VectorLayoutJsonObject::__alloc(&raw mut (*this).__layout),
                    *__args,
                );
                Self::__move_range_ptr_ptr(this, p, end, p.add(1));
                *p = *__temp_value::<*const MapJsonValue>::get(tmp);
            }
        } else {
            rt::local!(v, __split_buffer<*const MapJsonValue>);
            __split_buffer::<*const MapJsonValue>::construct_usize_2(
                v,
                Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(p, VectorLayoutJsonObject::__begin_ptr(&raw mut (*this).__layout)) as usize,
                *VectorLayoutJsonObject::__alloc(&raw mut (*this).__layout),
            );
            let _v = rt::guard(v);
            __split_buffer::<*const MapJsonValue>::emplace_back_json_object(v, __args);
            p = VectorLayoutJsonObject::__relocate_with_pivot_split_buffer_ref_2(&raw mut (*this).__layout, v, p);
        }
        Self::__make_iter(this, p)
    }
}

impl VectorDeclarationPtrAllocator {
    #[inline]
    pub unsafe fn insert_with_last_declaration(
        this: *mut Self,
        __position: __wrap_iter<*const *mut Declaration>,
        __first: __wrap_iter<*mut *mut Declaration>,
        __last: __wrap_iter<*mut *mut Declaration>,
    ) -> __wrap_iter<*mut *mut Declaration> {
        Self::__insert_with_size_declaration(
            this,
            __position,
            __first,
            __last,
            distance_4::<__wrap_iter<*mut *mut Declaration>, *mut *mut Declaration>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_declaration(
        this: *mut Self,
        __first: __wrap_iter<*mut *mut Declaration>,
        __n: isize,
        __position: *mut *mut Declaration,
    ) {
        __copy_n_declaration(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __insert_with_size_declaration(
        this: *mut Self,
        __position: __wrap_iter<*const *mut Declaration>,
        __first: __wrap_iter<*mut *mut Declaration>,
        __last: __wrap_iter<*mut *mut Declaration>,
        __n: isize,
    ) -> __wrap_iter<*mut *mut Declaration> {
        let mut p: *mut *mut Declaration = VectorLayoutDeclarationPtrAllocator::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<*mut Declaration>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutDeclarationPtrAllocator::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end: *mut *mut Declaration =
                    VectorLayoutDeclarationPtrAllocator::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m: __wrap_iter<*mut *mut Declaration> = next::<__wrap_iter<*mut *mut Declaration>>(__first, dx);
                    Self::__construct_at_end_first_4::<__wrap_iter<*mut *mut Declaration>, *mut *mut Declaration>(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range_ptr_ptr(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_declaration(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_ptr_ptr(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_declaration(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __split_buffer<*mut Declaration>);
                __split_buffer::<*mut Declaration>::construct_usize_2(
                    v,
                    Self::__recommend_2(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, VectorLayoutDeclarationPtrAllocator::__begin_ptr(&raw mut (*this).__layout))
                        as usize,
                    *VectorLayoutDeclarationPtrAllocator::__alloc(&raw mut (*this).__layout),
                );
                let _v = rt::guard(v);
                __split_buffer::<*mut Declaration>::__construct_at_end_with_size_declaration(v, __first, __n as usize);
                p = VectorLayoutDeclarationPtrAllocator::__relocate_with_pivot_split_buffer_ref_2(
                    &raw mut (*this).__layout,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl VectorField {
    #[inline]
    pub unsafe fn insert_with_last_field(
        this: *mut Self,
        __position: __wrap_iter<*const Field>,
        __first: __wrap_iter<*const Field>,
        __last: __wrap_iter<*const Field>,
    ) -> __wrap_iter<*mut Field> {
        Self::__insert_with_size_field(
            this,
            __position,
            __first,
            __last,
            distance_4::<__wrap_iter<*const Field>, *const Field>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_field(
        this: *mut Self,
        __first: __wrap_iter<*const Field>,
        __n: isize,
        __position: *mut Field,
    ) {
        __copy_n_field(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __insert_with_size_field(
        this: *mut Self,
        __position: __wrap_iter<*const Field>,
        __first: __wrap_iter<*const Field>,
        __last: __wrap_iter<*const Field>,
        __n: isize,
    ) -> __wrap_iter<*mut Field> {
        let mut p: *mut Field = VectorLayoutField::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<Field>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= VectorLayoutField::__remaining_capacity(&raw const (*this).__layout) as isize {
                let end: *mut Field = VectorLayoutField::__end_ptr(&raw mut (*this).__layout);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m: __wrap_iter<*const Field> = next::<__wrap_iter<*const Field>>(__first, dx);
                    Self::__construct_at_end_first_10::<__wrap_iter<*const Field>, *const Field>(
                        this,
                        m,
                        __last,
                        __n.wrapping_sub(dx) as usize,
                    );
                    if dx > 0 {
                        Self::__move_range_ptr_5(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_field(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_ptr_5(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_field(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __split_buffer<Field>);
                __split_buffer::<Field>::construct_usize_2(
                    v,
                    Self::__recommend_2(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, VectorLayoutField::__begin_ptr(&raw mut (*this).__layout)) as usize,
                    *VectorLayoutField::__alloc(&raw mut (*this).__layout),
                );
                let _v = rt::guard(v);
                __split_buffer::<Field>::__construct_at_end_with_size_field(v, __first, __n as usize);
                p = VectorLayoutField::__relocate_with_pivot_split_buffer_ref_5(&raw mut (*this).__layout, v, p);
            }
        }
        Self::__make_iter(this, p)
    }
}

impl rt::Destroy for VectorJsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorJsonObject) { VectorJsonObject::destroy_3(this) }
}

impl rt::Destroy for VectorAggregateTypePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorAggregateTypePtrAllocator) { VectorAggregateTypePtrAllocator::destroy_3(this) }
}

impl rt::Destroy for VectorBuiltinPointerType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBuiltinPointerType) { VectorBuiltinPointerType::destroy_3(this) }
}

impl rt::Destroy for VectorClassType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorClassType) { VectorClassType::destroy_3(this) }
}

impl rt::Destroy for VectorExternMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorExternMacro) { VectorExternMacro::destroy_3(this) }
}

impl rt::Destroy for VectorItemPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorItemPtrAllocator) { VectorItemPtrAllocator::destroy_3(this) }
}

impl rt::Destroy for VectorTypePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTypePtrAllocator) { VectorTypePtrAllocator::destroy_3(this) }
}

impl rt::Destroy for VectorTypePtrOptionalAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTypePtrOptionalAllocator) { VectorTypePtrOptionalAllocator::destroy_3(this) }
}

impl rt::Destroy for VectorStringPairAllocatorJsonValue_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringPairAllocatorJsonValue_2) {
        VectorStringPairAllocatorJsonValue_2::destroy_7(this)
    }
}

impl rt::Destroy for VectorGenericCallablePtrPairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGenericCallablePtrPairAllocator) {
        VectorGenericCallablePtrPairAllocator::destroy_8(this)
    }
}

impl rt::Destroy for VectorSourcePositionPairAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSourcePositionPairAllocator) {
        VectorSourcePositionPairAllocator::destroy_3(this)
    }
}

impl rt::Destroy for VectorTorqueMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTorqueMacro) { VectorTorqueMacro::destroy_3(this) }
}

impl rt::Destroy for VectorInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorInstanceTypeTree) { VectorInstanceTypeTree::destroy_15(this) }
}

impl rt::Destroy for VectorAggregateTypeUniquePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorAggregateTypeUniquePtrAllocator) {
        VectorAggregateTypeUniquePtrAllocator::destroy_8(this)
    }
}

impl rt::Destroy for VectorAstNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorAstNode) { VectorAstNode::destroy_8(this) }
}

impl rt::Destroy for VectorLocalLabelBindingUniquePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorLocalLabelBindingUniquePtrAllocator) {
        let _hidden = rt::hide_thrown();
        VectorLocalLabelBindingUniquePtrAllocator::destroy_15(this)
    }
}

impl rt::Destroy for VectorLocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorLocalValue) {
        let _hidden = rt::hide_thrown();
        VectorLocalValue::destroy_15(this)
    }
}

impl rt::Destroy for VectorBitFieldStructType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBitFieldStructType) { VectorBitFieldStructType::destroy_8(this) }
}

impl rt::Destroy for VectorDeclarableUniquePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDeclarableUniquePtrAllocator) {
        VectorDeclarableUniquePtrAllocator::destroy_8(this)
    }
}

impl rt::Destroy for VectorNamespaceUniquePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNamespaceUniquePtrAllocator) {
        VectorNamespaceUniquePtrAllocator::destroy_8(this)
    }
}

impl rt::Destroy for VectorRuleUniquePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorRuleUniquePtrAllocator) { VectorRuleUniquePtrAllocator::destroy_15(this) }
}

impl rt::Destroy for VectorSymbolUniquePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSymbolUniquePtrAllocator) { VectorSymbolUniquePtrAllocator::destroy_15(this) }
}

impl rt::Destroy for VectorTypeUniquePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTypeUniquePtrAllocator) { VectorTypeUniquePtrAllocator::destroy_8(this) }
}

impl rt::Destroy for VectorStringVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringVectorAllocator) {
        VectorStringVectorAllocator::destroy_string_vector(this)
    }
}

impl rt::Destroy for VectorDeclarationPtrVectorAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDeclarationPtrVectorAllocator) {
        VectorDeclarationPtrVectorAllocator::destroy_declaration(this)
    }
}

impl rt::Destroy for VectorAnnotation {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorAnnotation) { VectorAnnotation::destroy_8(this) }
}

impl rt::Destroy for VectorLocalLabelBindingPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorLocalLabelBindingPtrAllocator) {
        VectorLocalLabelBindingPtrAllocator::destroy_3(this)
    }
}

impl rt::Destroy for VectorBitField {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBitField) { VectorBitField::destroy_8(this) }
}

impl rt::Destroy for VectorBitFieldDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBitFieldDeclaration) { VectorBitFieldDeclaration::destroy_3(this) }
}

impl rt::Destroy for VectorBlockPtrAllocator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBlockPtrAllocator_2) { VectorBlockPtrAllocator_2::destroy_3(this) }
}

impl rt::Destroy for VectorBuiltin {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBuiltin) { VectorBuiltin::destroy_3(this) }
}

impl rt::Destroy for VectorClassFieldExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorClassFieldExpression) { VectorClassFieldExpression::destroy_8(this) }
}

impl rt::Destroy for VectorConditionalAnnotation {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConditionalAnnotation) { VectorConditionalAnnotation::destroy_8(this) }
}

impl rt::Destroy for VectorDeclarablePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDeclarablePtrAllocator) { VectorDeclarablePtrAllocator::destroy_3(this) }
}

impl rt::Destroy for VectorDeclarationPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDeclarationPtrAllocator) { VectorDeclarationPtrAllocator::destroy_3(this) }
}

impl rt::Destroy for VectorDefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDefinitionLocation) { VectorDefinitionLocation::destroy_3(this) }
}

impl rt::Destroy for VectorEnumDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEnumDescription) { VectorEnumDescription::destroy_8(this) }
}

impl rt::Destroy for VectorEnumDescriptionEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEnumDescriptionEntry) { VectorEnumDescriptionEntry::destroy_8(this) }
}

impl rt::Destroy for VectorEnumEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorEnumEntry) { VectorEnumEntry::destroy_8(this) }
}

impl rt::Destroy for VectorExpressionPtrAllocator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorExpressionPtrAllocator_2) { VectorExpressionPtrAllocator_2::destroy_3(this) }
}

impl rt::Destroy for VectorField {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorField) { VectorField::destroy_8(this) }
}

impl rt::Destroy for VectorGenericCallablePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGenericCallablePtrAllocator) {
        VectorGenericCallablePtrAllocator::destroy_3(this)
    }
}

impl rt::Destroy for VectorGenericParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGenericParameter) { VectorGenericParameter::destroy_3(this) }
}

impl rt::Destroy for VectorGenericType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGenericType) { VectorGenericType::destroy_3(this) }
}

impl rt::Destroy for VectorKytheInlineMetadata {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorKytheInlineMetadata) { VectorKytheInlineMetadata::destroy_8(this) }
}

impl rt::Destroy for VectorIdentifier_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorIdentifier_2) { VectorIdentifier_2::destroy_3(this) }
}

impl rt::Destroy for VectorInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorInstruction) { VectorInstruction::destroy_8(this) }
}

impl rt::Destroy for VectorItemAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorItemAllocator) { VectorItemAllocator::destroy_3(this) }
}

impl rt::Destroy for VectorLabelAndTypes {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorLabelAndTypes) { VectorLabelAndTypes::destroy_8(this) }
}

impl rt::Destroy for VectorLabelDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorLabelDeclaration) { VectorLabelDeclaration::destroy_8(this) }
}

impl rt::Destroy for VectorMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMacro) { VectorMacro::destroy_3(this) }
}

impl rt::Destroy for VectorMatchedInput {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMatchedInput) { VectorMatchedInput::destroy_3(this) }
}

impl rt::Destroy for VectorMethod {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorMethod) { VectorMethod::destroy_3(this) }
}

impl rt::Destroy for VectorNameAndExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNameAndExpression) { VectorNameAndExpression::destroy_3(this) }
}

impl rt::Destroy for VectorNameAndTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNameAndTypeExpression) { VectorNameAndTypeExpression::destroy_3(this) }
}

impl rt::Destroy for VectorNamespacePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNamespacePtrAllocator) { VectorNamespacePtrAllocator::destroy_3(this) }
}

impl rt::Destroy for VectorObjectSlotKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorObjectSlotKind) { VectorObjectSlotKind::destroy_3(this) }
}

impl rt::Destroy for VectorParseResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorParseResult) { VectorParseResult::destroy_8(this) }
}

impl rt::Destroy for VectorRuntimeFunction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorRuntimeFunction) { VectorRuntimeFunction::destroy_3(this) }
}

impl rt::Destroy for VectorSignature {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSignature) { VectorSignature::destroy_8(this) }
}

impl rt::Destroy for VectorSourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSourceId) { VectorSourceId::destroy_3(this) }
}

impl rt::Destroy for VectorSourcePositionAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSourcePositionAllocator) { VectorSourcePositionAllocator::destroy_3(this) }
}

impl rt::Destroy for VectorStatementPtrAllocator_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStatementPtrAllocator_2) { VectorStatementPtrAllocator_2::destroy_3(this) }
}

impl rt::Destroy for VectorStructFieldExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStructFieldExpression) { VectorStructFieldExpression::destroy_3(this) }
}

impl rt::Destroy for VectorSymbolPtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSymbolPtrAllocator) { VectorSymbolPtrAllocator::destroy_3(this) }
}

impl rt::Destroy for VectorTorqueMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTorqueMessage) { VectorTorqueMessage::destroy_8(this) }
}

impl rt::Destroy for VectorTryHandler {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTryHandler) { VectorTryHandler::destroy_3(this) }
}

impl rt::Destroy for VectorTypeAlias {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTypeAlias) { VectorTypeAlias::destroy_3(this) }
}

impl rt::Destroy for VectorTypeChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTypeChecker) { VectorTypeChecker::destroy_8(this) }
}

impl rt::Destroy for VectorTypeConstraint {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTypeConstraint) { VectorTypeConstraint::destroy_3(this) }
}

impl rt::Destroy for VectorTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTypeExpression) { VectorTypeExpression::destroy_3(this) }
}

impl rt::Destroy for VectorTypeswitchCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTypeswitchCase) { VectorTypeswitchCase::destroy_3(this) }
}

impl rt::Destroy for VectorValuePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorValuePtrAllocator) { VectorValuePtrAllocator::destroy_3(this) }
}

impl rt::Destroy for VectorVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorVisitResult) { VectorVisitResult::destroy_8(this) }
}

impl rt::Destroy for VectorFunctionParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorFunctionParameter) { VectorFunctionParameter::destroy_8(this) }
}

impl rt::Destroy for VectorTemplateParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTemplateParameter) { VectorTemplateParameter::destroy_8(this) }
}

impl rt::Destroy for VectorJsonValue_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorJsonValue_2) { VectorJsonValue_2::destroy_8(this) }
}

impl VectorSourcePositionPairAllocator {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_source_position_ref(
        this: *mut Self,
        __args: *mut SourcePosition,
        __args_2: *mut SourcePosition,
    ) -> *mut pair<SourcePosition, SourcePosition> {
        rt::local!(v, SplitBufferSourcePosition);
        SplitBufferSourcePosition::construct_usize_2(
            v,
            Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *VectorLayoutSourcePositionPairAllocator::__alloc(&raw mut (*this).__layout),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut pair<SourcePosition, SourcePosition> = SplitBufferSizeLayoutSourcePositionPairAllocator::end(
            v as *mut SplitBufferSizeLayoutSourcePositionPairAllocator,
        );
        allocator_traits::<AllocatorSourcePosition>::construct_ptr_allocator_ref_2::<
            *mut SourcePosition,
            SourcePosition,
            *mut SourcePosition,
            *mut SourcePosition,
        >(*VectorLayoutSourcePositionPairAllocator::__alloc(&raw mut (*this).__layout), end, __args, __args_2);
        end = end.add(1);
        SplitBufferSizeLayoutSourcePositionPairAllocator::__set_sentinel(
            v as *mut SplitBufferSizeLayoutSourcePositionPairAllocator,
            end,
        );
        VectorLayoutSourcePositionPairAllocator::__relocate(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_source_position_ref(
        this: *mut Self,
        __args: *mut SourcePosition,
        __args_2: *mut SourcePosition,
    ) -> *mut pair<SourcePosition, SourcePosition> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<AllocatorSourcePosition>::construct_ptr_allocator_ref_2::<
                *mut SourcePosition,
                SourcePosition,
                *mut SourcePosition,
                *mut SourcePosition,
            >(
                *VectorLayoutSourcePositionPairAllocator::__alloc(&raw mut (*this).__layout),
                VectorLayoutSourcePositionPairAllocator::__end_ptr(&raw mut (*this).__layout),
                __args,
                __args_2,
            );
            VectorLayoutSourcePositionPairAllocator::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_source_position_ref(this, __args, __args_2);
        }
        VectorLayoutSourcePositionPairAllocator::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorEnumDescriptionEntry {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_basic_string_string_ref(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut basic_string<i8>,
    ) -> *mut EnumDescriptionEntry {
        rt::local!(v, __split_buffer<EnumDescriptionEntry>);
        __split_buffer::<EnumDescriptionEntry>::construct_usize_2(
            v,
            Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *VectorLayoutEnumDescriptionEntry::__alloc(&raw mut (*this).__layout),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut EnumDescriptionEntry =
            SplitBufferSizeLayoutEnumDescriptionEntry::end(v as *mut SplitBufferSizeLayoutEnumDescriptionEntry);
        allocator_traits::<allocator<EnumDescriptionEntry>>::construct_ptr_allocator_ref_2::<
            *mut basic_string<i8>,
            basic_string<i8>,
            basic_string<i8>,
            *mut basic_string<i8>,
        >(*VectorLayoutEnumDescriptionEntry::__alloc(&raw mut (*this).__layout), end, __args, __args_2);
        end = end.add(1);
        SplitBufferSizeLayoutEnumDescriptionEntry::__set_sentinel(
            v as *mut SplitBufferSizeLayoutEnumDescriptionEntry,
            end,
        );
        VectorLayoutEnumDescriptionEntry::__relocate_split_buffer_ref_9(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_basic_string(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut basic_string<i8>,
    ) -> *mut EnumDescriptionEntry {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<EnumDescriptionEntry>>::construct_ptr_allocator_ref_2::<
                *mut basic_string<i8>,
                basic_string<i8>,
                basic_string<i8>,
                *mut basic_string<i8>,
            >(
                *VectorLayoutEnumDescriptionEntry::__alloc(&raw mut (*this).__layout),
                VectorLayoutEnumDescriptionEntry::__end_ptr(&raw mut (*this).__layout),
                __args,
                __args_2,
            );
            VectorLayoutEnumDescriptionEntry::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_basic_string_string_ref(this, __args, __args_2);
        }
        VectorLayoutEnumDescriptionEntry::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorFunctionParameter {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_basic_string_string_basic_string(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut basic_string<i8>,
        __args_3: *mut basic_string<i8>,
    ) -> *mut FunctionParameter {
        rt::local!(v, __split_buffer<FunctionParameter>);
        __split_buffer::<FunctionParameter>::construct_usize_2(
            v,
            Self::__recommend_2(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *VectorLayoutFunctionParameter::__alloc(&raw mut (*this).__layout),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut FunctionParameter =
            SplitBufferSizeLayoutFunctionParameter::end(v as *mut SplitBufferSizeLayoutFunctionParameter);
        allocator_traits::<allocator<FunctionParameter>>::construct_allocator_ref_14::<
            FunctionParameter,
            *mut basic_string<i8>,
            *mut basic_string<i8>,
            *mut basic_string<i8>,
            basic_string<i8>,
            basic_string<i8>,
            basic_string<i8>,
        >(*VectorLayoutFunctionParameter::__alloc(&raw mut (*this).__layout), end, __args, __args_2, __args_3);
        end = end.add(1);
        SplitBufferSizeLayoutFunctionParameter::__set_sentinel(v as *mut SplitBufferSizeLayoutFunctionParameter, end);
        VectorLayoutFunctionParameter::__relocate_split_buffer_ref_9(&raw mut (*this).__layout, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_basic_string(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut basic_string<i8>,
        __args_3: *mut basic_string<i8>,
    ) -> *mut FunctionParameter {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<FunctionParameter>>::construct_allocator_ref_14::<
                FunctionParameter,
                *mut basic_string<i8>,
                *mut basic_string<i8>,
                *mut basic_string<i8>,
                basic_string<i8>,
                basic_string<i8>,
                basic_string<i8>,
            >(
                *VectorLayoutFunctionParameter::__alloc(&raw mut (*this).__layout),
                VectorLayoutFunctionParameter::__end_ptr(&raw mut (*this).__layout),
                __args,
                __args_2,
                __args_3,
            );
            VectorLayoutFunctionParameter::__change_size(&raw mut (*this).__layout, 1);
        } else {
            Self::__emplace_back_slow_path_string_basic_string_string_basic_string(this, __args, __args_2, __args_3);
        }
        VectorLayoutFunctionParameter::__end_ptr(&raw mut (*this).__layout).sub(1)
    }
}

impl VectorBlockPtrAllocator_2 {
    #[inline]
    pub unsafe fn erase_wrap_iter_block(
        this: *mut Self,
        __first: __wrap_iter<*const *mut Block>,
        __last: __wrap_iter<*const *mut Block>,
    ) -> __wrap_iter<*mut *mut Block> {
        rt::check!(le(cmp::<*mut Block>(__first, __last), CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p: *mut *mut Block = VectorLayoutBlockPtrAllocator_2::__begin_ptr(&raw mut (*this).__layout)
            .offset(sub_wrap_iter_ptr_wrap_iter::<*mut Block>(__first, Self::begin(this)));
        if !eq_wrap_iter_wrap_iter::<*mut Block>(__first, __last) {
            Self::__destruct_at_end(
                this,
                move_ptr_ptr::<*mut Block>(
                    p.offset(sub_wrap_iter::<*mut Block>(__last, __first)),
                    VectorLayoutBlockPtrAllocator_2::__end_ptr(&raw mut (*this).__layout),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }
}
