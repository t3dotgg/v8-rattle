//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/comparison.h, third_party/libc++/src/include/__vector/vector.h

use std::marker::PhantomData;
use crate::imports::__libcpp_verbose_abort;
use crate::lib::algorithm::{equal_wrap_iter, move_ptr_ptr};
use crate::lib::compare::{CmpUnspecifiedParam, le};
use crate::lib::iterator::{
    __wrap_iter, cmp, distance, eq_wrap_iter, eq_wrap_iter_ptr, next, random_access_iterator_tag, reverse_iterator,
    sub_wrap_iter,
};
use crate::lib::map::JsonObject;
use crate::lib::memory::{UniquePtrLocalLabel, UniquePtrLocalValue, __temp_value, allocator, allocator_traits};
use crate::lib::split_buffer::{SplitBufferUsize, __split_buffer};
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::utility::{__exception_guard_exceptions, __make_exception_guard, pair};
use crate::lib::vector::{
    GenericParameters, JsonArray, LabelAndTypesVector, LabelDeclarationVector, NameVector, TypeVector,
    VectorAggregateType, VectorAstNode, VectorBitFieldStructType, VectorConstructTransaction,
    VectorConstructTransactionBlock, VectorConstructTransactionClassFieldExpression,
    VectorConstructTransactionConditionalAnnotation, VectorConstructTransactionDeclarable,
    VectorConstructTransactionDeclaration, VectorConstructTransactionDefinitionLocation,
    VectorConstructTransactionElementOfImplCorpusType, VectorConstructTransactionExpression_2,
    VectorConstructTransactionField, VectorConstructTransactionGenericCallable, VectorConstructTransactionInstruction,
    VectorConstructTransactionJsonObject, VectorConstructTransactionLocalLabel, VectorConstructTransactionSourceId,
    VectorConstructTransactionSourcePosition, VectorConstructTransactionStatement_2, VectorConstructTransactionSymbol,
    VectorConstructTransactionTemplateParameter, VectorConstructTransactionTypeChecker,
    VectorConstructTransactionTypeExpression, VectorConstructTransactionTypePtr, VectorConstructTransactionVisitResult,
    VectorDeclarable, VectorDeclaration, VectorDestroyVectorElementOfImplCorpusType, VectorGenericCallable,
    VectorInstanceTypeTree, VectorLocalLabel, VectorNamespace, VectorRule, VectorSourcePosition,
    VectorStringPairJsonValue_2, VectorStringVector, VectorSymbol, VectorTorqueMacro, VectorTypePtr,
    VectorTypeUniquePtr, __vector_layout, vector,
};
use crate::src::torque::ast::{
    Annotation, BitFieldDeclaration, ClassFieldExpression, ConditionalAnnotation, Declaration, EnumDescription,
    EnumDescriptionEntry, Expression, GenericParameter, Identifier, NameAndExpression, NameAndTypeExpression,
    Statement, StructFieldExpression, TryHandler, TypeExpression, TypeswitchCase,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::algorithm::{__copy_n_declaration, move_};
use crate::src::torque::cpp_builder::{FunctionParameter, TemplateParameter};
use crate::src::torque::declarable::{
    Builtin, Declarable, ExternMacro, GenericCallable, GenericType, Macro, Method, Namespace, RuntimeFunction,
    TypeAlias, TypeConstraint, Value,
};
use crate::src::torque::earley_parser::{Item, MatchedInput, ParseResult, Symbol};
use crate::src::torque::global_context::KytheInlineMetadata;
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
use crate::src::torque::source_positions::{SourceId, SourcePosition};
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{
    AggregateType, BitField, BuiltinPointerType, ClassType, Field, LabelDeclaration, ObjectSlotKind, Signature, Type,
    TypeChecker, VisitResult,
};
use crate::src::torque::utils::TorqueMessage;
use rt::{Place as _, Ptr, Text as _};

#[inline]
pub unsafe fn eq(__x: Ptr<TypeVector>, __y: Ptr<TypeVector>) -> bool {
    let sz: usize = __x.size();
    sz == __y.size() && equal_wrap_iter::<Ptr<Type>>(__x.begin(), __x.end(), __y.begin())
}

impl rt::Destroy for VectorConstructTransactionJsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionJsonObject) {
        VectorConstructTransactionJsonObject::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransaction<Ptr<Type>, allocator<Ptr<Type>>, TypeVector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransaction<Ptr<Type>, allocator<Ptr<Type>>, TypeVector>) {
        VectorConstructTransaction::<Ptr<Type>, allocator<Ptr<Type>>, TypeVector>::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTypePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTypePtr) {
        VectorConstructTransactionTypePtr::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionGenericCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionGenericCallable) {
        VectorConstructTransactionGenericCallable::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionLocalLabel) {
        VectorConstructTransactionLocalLabel::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionBlock) { VectorConstructTransactionBlock::destroy(&*this) }
}

impl rt::Destroy for VectorConstructTransactionClassFieldExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionClassFieldExpression) {
        VectorConstructTransactionClassFieldExpression::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionConditionalAnnotation {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionConditionalAnnotation) {
        VectorConstructTransactionConditionalAnnotation::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDeclarable) {
        VectorConstructTransactionDeclarable::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDeclaration) {
        VectorConstructTransactionDeclaration::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionDefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionDefinitionLocation) {
        VectorConstructTransactionDefinitionLocation::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionExpression_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionExpression_2) {
        VectorConstructTransactionExpression_2::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionField {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionField) { VectorConstructTransactionField::destroy(&*this) }
}

impl rt::Destroy for VectorConstructTransaction<GenericParameter, allocator<GenericParameter>, GenericParameters> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransaction<GenericParameter, allocator<GenericParameter>, GenericParameters>,
    ) {
        VectorConstructTransaction::<GenericParameter, allocator<GenericParameter>, GenericParameters>::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransaction<Ptr<Identifier>, allocator<Ptr<Identifier>>, NameVector> {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransaction<Ptr<Identifier>, allocator<Ptr<Identifier>>, NameVector>) {
        VectorConstructTransaction::<Ptr<Identifier>, allocator<Ptr<Identifier>>, NameVector>::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionInstruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionInstruction) {
        VectorConstructTransactionInstruction::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransaction<LabelDeclaration, allocator<LabelDeclaration>, LabelDeclarationVector> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut VectorConstructTransaction<LabelDeclaration, allocator<LabelDeclaration>, LabelDeclarationVector>,
    ) {
        VectorConstructTransaction::<LabelDeclaration, allocator<LabelDeclaration>, LabelDeclarationVector>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy for VectorConstructTransactionSourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSourceId) {
        VectorConstructTransactionSourceId::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSourcePosition) {
        VectorConstructTransactionSourcePosition::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionStatement_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionStatement_2) {
        VectorConstructTransactionStatement_2::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionSymbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionSymbol) { VectorConstructTransactionSymbol::destroy(&*this) }
}

impl rt::Destroy for VectorConstructTransactionTypeChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTypeChecker) {
        VectorConstructTransactionTypeChecker::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTypeExpression) {
        VectorConstructTransactionTypeExpression::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionVisitResult) {
        VectorConstructTransactionVisitResult::destroy(&*this)
    }
}

impl rt::Destroy for VectorConstructTransactionTemplateParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorConstructTransactionTemplateParameter) {
        VectorConstructTransactionTemplateParameter::destroy(&*this)
    }
}

impl vector<usize, allocator<usize>> {
    #[inline]
    pub unsafe fn with_n_and_value_usize(__n: usize, __x: Ptr<usize>) -> Self {
        let mut this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let mut guard = rt::room!(__exception_guard_exceptions<VectorDestroyVectorElementOfImplCorpusType>);
        __make_exception_guard::<VectorDestroyVectorElementOfImplCorpusType, _>(
            guard.p(),
            VectorDestroyVectorElementOfImplCorpusType::new(this.p()),
        );
        let _guard = rt::guard(guard.p());
        if __n > 0 {
            this.__vallocate_2(__n);
            this.__construct_at_end_with_value_usize(__n, __x);
        }
        guard.__complete();
        this
    }

    ///
    /// [vector.modifiers], modifiers
    #[inline]
    pub unsafe fn push_back_copy_usize(&self, __x: usize) { self.emplace_back_usize_allocator(__x); }

    ///  Copy constructs __n objects starting at __layout_.__end_ptr() from __x
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == old size() + __n
    ///  Postcondition:  [i] == __x for all i in [size() - __n, __n)
    #[inline]
    pub unsafe fn __construct_at_end_with_value_usize(&self, __n: usize, __x: Ptr<usize>) {
        rt::scoped!(
            VectorConstructTransactionElementOfImplCorpusType,
            tx = VectorConstructTransactionElementOfImplCorpusType::new(self.p(), __n)
        );
        let new_end = tx.__new_end;
        let mut pos = tx.__pos;
        while pos != new_end {
            allocator_traits::<allocator<usize>>::construct_with_arg_2(*self.__layout.__alloc_mut(), pos, *__x);
            pos = pos.add(1);
            tx.__pos = pos;
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_usize_allocator(&self, __args: usize) -> Ptr<usize> {
        rt::scoped!(
            SplitBufferUsize,
            v = SplitBufferUsize::new(
                self.__recommend_2(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: Ptr<usize> = v.end();
        allocator_traits::<allocator<usize>>::construct_with_arg_2(*self.__layout.__alloc_mut(), end, __args);
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_usize(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_usize_allocator(&self, __args: usize) -> Ptr<usize> {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<usize>>::construct_with_arg_2::<usize, _, _, _>(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                __args,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_usize_allocator(__args);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl TypeVector {
    #[inline]
    pub unsafe fn with_first_first_type(
        __first: __wrap_iter<Ptr<Ptr<Type>>>,
        __last: __wrap_iter<Ptr<Ptr<Type>>>,
    ) -> Self {
        let this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = distance(__first, __last) as usize;
        this.__init_with_size_4(__first, __last, n);
        this
    }
}

impl vector<string, allocator<string>> {
    #[inline]
    pub unsafe fn with_first_first_string(__first: __wrap_iter<Ptr<string>>, __last: __wrap_iter<Ptr<string>>) -> Self {
        let this = Self { __layout: __vector_layout::new(), _of: PhantomData };
        let n = distance(__first, __last) as usize;
        this.__init_with_size_5(__first, __last, n);
        this
    }

    #[inline]
    pub unsafe fn insert_string(
        &self,
        __position: __wrap_iter<Ptr<string>>,
        __x: Ptr<string>,
    ) -> __wrap_iter<Ptr<string>> {
        self.emplace_string(__position, __x)
    }

    #[inline]
    pub unsafe fn insert_copy_with_last_string(
        &self,
        __position: __wrap_iter<Ptr<string>>,
        __first: reverse_iterator<__wrap_iter<Ptr<string>>>,
        __last: reverse_iterator<__wrap_iter<Ptr<string>>>,
    ) -> __wrap_iter<Ptr<string>> {
        self.__insert_with_size_string(__position, __first, __last, distance(__first, __last))
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_i8(&self) -> Ptr<string> {
        rt::scoped!(
            __split_buffer<string>,
            v = __split_buffer::new_2(
                self.__recommend_2(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: Ptr<string> = v.end();
        allocator_traits::construct_allocator_ref(*self.__layout.__alloc_mut(), end);
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v.p());
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_allocator(&self, __args: Ptr<string_view>) -> Ptr<string> {
        rt::scoped!(
            __split_buffer<string>,
            v = __split_buffer::new_2(
                self.__recommend_2(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: Ptr<string> = v.end();
        allocator_traits::<allocator<string>>::construct_with_arg_2::<_, string_view, _, _>(
            *self.__layout.__alloc_mut(),
            end,
            *__args,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_i8(&self) -> Ptr<string> {
        if self.size() != self.capacity() {
            allocator_traits::construct_allocator_ref(*self.__layout.__alloc_mut(), self.__layout.__end_ptr_mut());
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_i8();
        }
        self.__layout.__end_ptr_mut().sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_string_allocator(&self, __args: Ptr<string_view>) -> Ptr<string> {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<string>>::construct_with_arg_2::<string, string_view, _, _>(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                *__args,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_string_allocator(__args);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }

    #[inline]
    pub unsafe fn erase_string(&self, __position: __wrap_iter<Ptr<string>>) -> __wrap_iter<Ptr<string>> {
        rt::check!(!eq_wrap_iter_ptr(__position, self.end_mut()), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr() as *mut i8));
        let ps: isize = sub_wrap_iter(__position, self.cbegin());
        let p: Ptr<string> = self.__layout.__begin_ptr_mut().offset(ps);
        self.__destruct_at_end_ptr_2(move_(p.add(1), self.__layout.__end_ptr_mut(), p));
        self.__make_iter(p)
    }

    #[inline]
    pub unsafe fn emplace_string(
        &self,
        __position: __wrap_iter<Ptr<string>>,
        __args: Ptr<string>,
    ) -> __wrap_iter<Ptr<string>> {
        let mut p: Ptr<string> = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if self.size() != self.capacity() {
            let end: Ptr<string> = self.__layout.__end_ptr_mut();
            if p == end {
                self.__emplace_back_assume_capacity_move(__args);
            } else {
                rt::local!(tmp, __temp_value<string>);
                tmp.construct_2::<string, _>(self.__layout.__alloc_mut(), __args);
                let _tmp = rt::guard(tmp);
                self.__move_range_4(p, end, p.add(1));
                p.assign_move(tmp.get());
            }
        } else {
            rt::scoped!(
                __split_buffer<string>,
                v = __split_buffer::new_2(
                    self.__recommend_2(self.size().wrapping_add(1)),
                    rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                    *self.__layout.__alloc_mut()
                )
            );
            v.emplace_back_string(__args);
            p = self.__layout.__relocate_with_pivot_split_buffer_ref_2(v.p(), p);
        }
        self.__make_iter(p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_string(
        &self,
        __position: __wrap_iter<Ptr<string>>,
        __first: reverse_iterator<__wrap_iter<Ptr<string>>>,
        __last: reverse_iterator<__wrap_iter<Ptr<string>>>,
        __n: isize,
    ) -> __wrap_iter<Ptr<string>> {
        let mut p: Ptr<string> = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if __n > 0 {
            if __n <= self.__layout.__remaining_capacity() as isize {
                let end: Ptr<string> = self.__layout.__end_ptr_mut();
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m: reverse_iterator<__wrap_iter<Ptr<string>>> =
                        next::<_, random_access_iterator_tag>(__first, dx);
                    self.__construct_at_end_first_5(m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        self.__move_range_4(p, old_last, p.offset(__n));
                        self.__insert_assign_n_unchecked_2::<_, ()>(__first, dx, p);
                    }
                } else {
                    self.__move_range_4(p, old_last, p.offset(__n));
                    self.__insert_assign_n_unchecked_2::<_, ()>(__first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<string>,
                    v = __split_buffer::new_2(
                        self.__recommend_2(self.size().wrapping_add(__n as usize)),
                        rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                        *self.__layout.__alloc_mut()
                    )
                );
                v.__construct_at_end_with_size_string(__first, __n as usize);
                p = self.__layout.__relocate_with_pivot_split_buffer_ref_2(v.p(), p);
            }
        }
        self.__make_iter(p)
    }

    #[inline]
    pub unsafe fn resize_string(&self, __new_size: usize) {
        let current_size: usize = self.size();
        if current_size < __new_size {
            if __new_size <= self.capacity() {
                self.__construct_at_end_2(__new_size.wrapping_sub(current_size));
            } else {
                rt::scoped!(
                    __split_buffer<string>,
                    v = __split_buffer::new_2(
                        self.__recommend_2(__new_size),
                        current_size,
                        *self.__layout.__alloc_mut()
                    )
                );
                v.__construct_at_end_2(__new_size.wrapping_sub(current_size));
                self.__layout.__relocate(v.p());
            }
        } else if current_size > __new_size {
            self.__destruct_at_end_ptr_2(self.__layout.__begin_ptr_mut().add(__new_size));
        }
    }
}

impl vector<Ptr<Declaration>, allocator<Ptr<Declaration>>> {
    #[inline]
    pub unsafe fn insert_copy_with_last_declaration(
        &self,
        __position: __wrap_iter<Ptr<Ptr<Declaration>>>,
        __first: __wrap_iter<Ptr<Ptr<Declaration>>>,
        __last: __wrap_iter<Ptr<Ptr<Declaration>>>,
    ) -> __wrap_iter<Ptr<Ptr<Declaration>>> {
        self.__insert_with_size_declaration(__position, __first, __last, distance(__first, __last))
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_declaration(
        &self,
        __first: __wrap_iter<Ptr<Ptr<Declaration>>>,
        __n: isize,
        __position: Ptr<Ptr<Declaration>>,
    ) {
        __copy_n_declaration(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __insert_with_size_declaration(
        &self,
        __position: __wrap_iter<Ptr<Ptr<Declaration>>>,
        __first: __wrap_iter<Ptr<Ptr<Declaration>>>,
        __last: __wrap_iter<Ptr<Ptr<Declaration>>>,
        __n: isize,
    ) -> __wrap_iter<Ptr<Ptr<Declaration>>> {
        let mut p: Ptr<Ptr<Declaration>> =
            self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__position, self.begin_mut()));
        if __n > 0 {
            if __n <= self.__layout.__remaining_capacity() as isize {
                let end: Ptr<Ptr<Declaration>> = self.__layout.__end_ptr_mut();
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m: __wrap_iter<Ptr<Ptr<Declaration>>> = next(__first, dx);
                    self.__construct_at_end_first_6(m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        self.__move_range_ptr(p, old_last, p.offset(__n));
                        self.__insert_assign_n_unchecked_declaration(__first, dx, p);
                    }
                } else {
                    self.__move_range_ptr(p, old_last, p.offset(__n));
                    self.__insert_assign_n_unchecked_declaration(__first, __n, p);
                }
            } else {
                rt::scoped!(
                    __split_buffer<Ptr<Declaration>>,
                    v = __split_buffer::new_2(
                        self.__recommend_2(self.size().wrapping_add(__n as usize)),
                        rt::ptr_diff(p, self.__layout.__begin_ptr_mut()) as usize,
                        *self.__layout.__alloc_mut()
                    )
                );
                v.__construct_at_end_with_size_wrap_iter_3(__first, __n as usize);
                p = self.__layout.__relocate_with_pivot_split_buffer_ref_2(v.p(), p);
            }
        }
        self.__make_iter(p)
    }
}

impl rt::Destroy for vector<Ptr<JsonObject>, allocator<Ptr<JsonObject>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<JsonObject>, allocator<Ptr<JsonObject>>>) {
        vector::<Ptr<JsonObject>, allocator<Ptr<JsonObject>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<Ptr<AggregateType>, allocator<Ptr<AggregateType>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<AggregateType>, allocator<Ptr<AggregateType>>>) {
        vector::<Ptr<AggregateType>, allocator<Ptr<AggregateType>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<Ptr<BuiltinPointerType>, allocator<Ptr<BuiltinPointerType>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<BuiltinPointerType>, allocator<Ptr<BuiltinPointerType>>>) {
        vector::<Ptr<BuiltinPointerType>, allocator<Ptr<BuiltinPointerType>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<Ptr<ClassType>, allocator<Ptr<ClassType>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<ClassType>, allocator<Ptr<ClassType>>>) {
        vector::<Ptr<ClassType>, allocator<Ptr<ClassType>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<Ptr<ExternMacro>, allocator<Ptr<ExternMacro>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<ExternMacro>, allocator<Ptr<ExternMacro>>>) {
        vector::<Ptr<ExternMacro>, allocator<Ptr<ExternMacro>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Item>, allocator<Ptr<Item>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Item>, allocator<Ptr<Item>>>) {
        vector::<Ptr<Item>, allocator<Ptr<Item>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for TypeVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut TypeVector) { TypeVector::destroy_3(&*this) }
}

impl rt::Destroy for VectorTypePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTypePtr) { VectorTypePtr::destroy_3(&*this) }
}

impl rt::Destroy for VectorStringPairJsonValue_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringPairJsonValue_2) { VectorStringPairJsonValue_2::destroy_4(&*this) }
}

impl rt::Destroy for VectorGenericCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorGenericCallable) { VectorGenericCallable::destroy_4(&*this) }
}

impl rt::Destroy for VectorSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSourcePosition) { VectorSourcePosition::destroy_3(&*this) }
}

impl rt::Destroy for VectorTorqueMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTorqueMacro) { VectorTorqueMacro::destroy_3(&*this) }
}

impl rt::Destroy for VectorInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorInstanceTypeTree) { VectorInstanceTypeTree::destroy_4(&*this) }
}

impl rt::Destroy for VectorAggregateType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorAggregateType) { VectorAggregateType::destroy_4(&*this) }
}

impl rt::Destroy for VectorAstNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorAstNode) { VectorAstNode::destroy_4(&*this) }
}

impl rt::Destroy for vector<UniquePtrLocalLabel, allocator<UniquePtrLocalLabel>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<UniquePtrLocalLabel, allocator<UniquePtrLocalLabel>>) {
        let _hidden = rt::hide_thrown();
        vector::<UniquePtrLocalLabel, allocator<UniquePtrLocalLabel>>::destroy_4(&*this)
    }
}

impl rt::Destroy for vector<UniquePtrLocalValue, allocator<UniquePtrLocalValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<UniquePtrLocalValue, allocator<UniquePtrLocalValue>>) {
        let _hidden = rt::hide_thrown();
        vector::<UniquePtrLocalValue, allocator<UniquePtrLocalValue>>::destroy_4(&*this)
    }
}

impl rt::Destroy for VectorBitFieldStructType {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorBitFieldStructType) { VectorBitFieldStructType::destroy_4(&*this) }
}

impl rt::Destroy for VectorDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDeclarable) { VectorDeclarable::destroy_4(&*this) }
}

impl rt::Destroy for VectorNamespace {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorNamespace) { VectorNamespace::destroy_4(&*this) }
}

impl rt::Destroy for VectorRule {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorRule) { VectorRule::destroy_4(&*this) }
}

impl rt::Destroy for VectorSymbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorSymbol) { VectorSymbol::destroy_4(&*this) }
}

impl rt::Destroy for VectorTypeUniquePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorTypeUniquePtr) { VectorTypeUniquePtr::destroy_4(&*this) }
}

impl rt::Destroy for VectorStringVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorStringVector) { VectorStringVector::destroy_4(&*this) }
}

impl rt::Destroy for VectorDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorDeclaration) { VectorDeclaration::destroy_4(&*this) }
}

impl rt::Destroy for vector<Annotation, allocator<Annotation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Annotation, allocator<Annotation>>) {
        vector::<Annotation, allocator<Annotation>>::destroy_4(&*this)
    }
}

impl rt::Destroy for VectorLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut VectorLocalLabel) { VectorLocalLabel::destroy_3(&*this) }
}

impl rt::Destroy for vector<BitField, allocator<BitField>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BitField, allocator<BitField>>) {
        vector::<BitField, allocator<BitField>>::destroy_4(&*this)
    }
}

impl rt::Destroy for vector<BitFieldDeclaration, allocator<BitFieldDeclaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>) {
        vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Block>, allocator<Ptr<Block>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Block>, allocator<Ptr<Block>>>) {
        vector::<Ptr<Block>, allocator<Ptr<Block>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Builtin>, allocator<Ptr<Builtin>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Builtin>, allocator<Ptr<Builtin>>>) {
        vector::<Ptr<Builtin>, allocator<Ptr<Builtin>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<ClassFieldExpression, allocator<ClassFieldExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ClassFieldExpression, allocator<ClassFieldExpression>>) {
        vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::destroy_4(&*this)
    }
}

impl rt::Destroy for vector<ConditionalAnnotation, allocator<ConditionalAnnotation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ConditionalAnnotation, allocator<ConditionalAnnotation>>) {
        vector::<ConditionalAnnotation, allocator<ConditionalAnnotation>>::destroy_4(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Declarable>, allocator<Ptr<Declarable>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Declarable>, allocator<Ptr<Declarable>>>) {
        vector::<Ptr<Declarable>, allocator<Ptr<Declarable>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Declaration>, allocator<Ptr<Declaration>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>) {
        vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<DefinitionLocation, allocator<DefinitionLocation>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<DefinitionLocation, allocator<DefinitionLocation>>) {
        vector::<DefinitionLocation, allocator<DefinitionLocation>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<EnumDescription, allocator<EnumDescription>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<EnumDescription, allocator<EnumDescription>>) {
        vector::<EnumDescription, allocator<EnumDescription>>::destroy_4(&*this)
    }
}

impl rt::Destroy for vector<EnumDescriptionEntry, allocator<EnumDescriptionEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<EnumDescriptionEntry, allocator<EnumDescriptionEntry>>) {
        vector::<EnumDescriptionEntry, allocator<EnumDescriptionEntry>>::destroy_4(&*this)
    }
}

impl rt::Destroy for vector<EnumEntry, allocator<EnumEntry>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<EnumEntry, allocator<EnumEntry>>) {
        vector::<EnumEntry, allocator<EnumEntry>>::destroy_4(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Expression>, allocator<Ptr<Expression>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Expression>, allocator<Ptr<Expression>>>) {
        vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<Field, allocator<Field>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Field, allocator<Field>>) {
        vector::<Field, allocator<Field>>::destroy_4(&*this)
    }
}

impl rt::Destroy for vector<Ptr<GenericCallable>, allocator<Ptr<GenericCallable>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<GenericCallable>, allocator<Ptr<GenericCallable>>>) {
        vector::<Ptr<GenericCallable>, allocator<Ptr<GenericCallable>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for GenericParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut GenericParameters) { GenericParameters::destroy_3(&*this) }
}

impl rt::Destroy for vector<Ptr<GenericType>, allocator<Ptr<GenericType>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<GenericType>, allocator<Ptr<GenericType>>>) {
        vector::<Ptr<GenericType>, allocator<Ptr<GenericType>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<KytheInlineMetadata, allocator<KytheInlineMetadata>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<KytheInlineMetadata, allocator<KytheInlineMetadata>>) {
        vector::<KytheInlineMetadata, allocator<KytheInlineMetadata>>::destroy_4(&*this)
    }
}

impl rt::Destroy for NameVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut NameVector) { NameVector::destroy_3(&*this) }
}

impl rt::Destroy for vector<Instruction, allocator<Instruction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Instruction, allocator<Instruction>>) {
        vector::<Instruction, allocator<Instruction>>::destroy_4(&*this)
    }
}

impl rt::Destroy for vector<Item, allocator<Item>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Item, allocator<Item>>) { vector::<Item, allocator<Item>>::destroy_3(&*this) }
}

impl rt::Destroy for LabelAndTypesVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut LabelAndTypesVector) { LabelAndTypesVector::destroy_4(&*this) }
}

impl rt::Destroy for LabelDeclarationVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut LabelDeclarationVector) { LabelDeclarationVector::destroy_4(&*this) }
}

impl rt::Destroy for vector<Ptr<Macro>, allocator<Ptr<Macro>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Macro>, allocator<Ptr<Macro>>>) {
        vector::<Ptr<Macro>, allocator<Ptr<Macro>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<MatchedInput, allocator<MatchedInput>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<MatchedInput, allocator<MatchedInput>>) {
        vector::<MatchedInput, allocator<MatchedInput>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Method>, allocator<Ptr<Method>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Method>, allocator<Ptr<Method>>>) {
        vector::<Ptr<Method>, allocator<Ptr<Method>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<NameAndExpression, allocator<NameAndExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<NameAndExpression, allocator<NameAndExpression>>) {
        vector::<NameAndExpression, allocator<NameAndExpression>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<NameAndTypeExpression, allocator<NameAndTypeExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>) {
        vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Namespace>, allocator<Ptr<Namespace>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Namespace>, allocator<Ptr<Namespace>>>) {
        vector::<Ptr<Namespace>, allocator<Ptr<Namespace>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<ObjectSlotKind, allocator<ObjectSlotKind>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ObjectSlotKind, allocator<ObjectSlotKind>>) {
        vector::<ObjectSlotKind, allocator<ObjectSlotKind>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<ParseResult, allocator<ParseResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<ParseResult, allocator<ParseResult>>) {
        vector::<ParseResult, allocator<ParseResult>>::destroy_4(&*this)
    }
}

impl rt::Destroy for vector<Ptr<RuntimeFunction>, allocator<Ptr<RuntimeFunction>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<RuntimeFunction>, allocator<Ptr<RuntimeFunction>>>) {
        vector::<Ptr<RuntimeFunction>, allocator<Ptr<RuntimeFunction>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<Signature, allocator<Signature>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Signature, allocator<Signature>>) {
        vector::<Signature, allocator<Signature>>::destroy_4(&*this)
    }
}

impl rt::Destroy for vector<SourceId, allocator<SourceId>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SourceId, allocator<SourceId>>) {
        vector::<SourceId, allocator<SourceId>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<SourcePosition, allocator<SourcePosition>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<SourcePosition, allocator<SourcePosition>>) {
        vector::<SourcePosition, allocator<SourcePosition>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Statement>, allocator<Ptr<Statement>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Statement>, allocator<Ptr<Statement>>>) {
        vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<StructFieldExpression, allocator<StructFieldExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<StructFieldExpression, allocator<StructFieldExpression>>) {
        vector::<StructFieldExpression, allocator<StructFieldExpression>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Symbol>, allocator<Ptr<Symbol>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>) {
        vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<TorqueMessage, allocator<TorqueMessage>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TorqueMessage, allocator<TorqueMessage>>) {
        vector::<TorqueMessage, allocator<TorqueMessage>>::destroy_4(&*this)
    }
}

impl rt::Destroy for vector<Ptr<TryHandler>, allocator<Ptr<TryHandler>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<TryHandler>, allocator<Ptr<TryHandler>>>) {
        vector::<Ptr<TryHandler>, allocator<Ptr<TryHandler>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<Ptr<TypeAlias>, allocator<Ptr<TypeAlias>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<TypeAlias>, allocator<Ptr<TypeAlias>>>) {
        vector::<Ptr<TypeAlias>, allocator<Ptr<TypeAlias>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<TypeChecker, allocator<TypeChecker>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TypeChecker, allocator<TypeChecker>>) {
        vector::<TypeChecker, allocator<TypeChecker>>::destroy_4(&*this)
    }
}

impl rt::Destroy for vector<TypeConstraint, allocator<TypeConstraint>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TypeConstraint, allocator<TypeConstraint>>) {
        vector::<TypeConstraint, allocator<TypeConstraint>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>) {
        vector::<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<TypeswitchCase, allocator<TypeswitchCase>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TypeswitchCase, allocator<TypeswitchCase>>) {
        vector::<TypeswitchCase, allocator<TypeswitchCase>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<Ptr<Value>, allocator<Ptr<Value>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<Ptr<Value>, allocator<Ptr<Value>>>) {
        vector::<Ptr<Value>, allocator<Ptr<Value>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for vector<VisitResult, allocator<VisitResult>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<VisitResult, allocator<VisitResult>>) {
        vector::<VisitResult, allocator<VisitResult>>::destroy_4(&*this)
    }
}

impl rt::Destroy for vector<FunctionParameter, allocator<FunctionParameter>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<FunctionParameter, allocator<FunctionParameter>>) {
        vector::<FunctionParameter, allocator<FunctionParameter>>::destroy_4(&*this)
    }
}

impl rt::Destroy for vector<TemplateParameter, allocator<TemplateParameter>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector<TemplateParameter, allocator<TemplateParameter>>) {
        vector::<TemplateParameter, allocator<TemplateParameter>>::destroy_4(&*this)
    }
}

impl rt::Destroy for JsonArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonArray) { JsonArray::destroy_4(&*this) }
}

impl vector<SourcePosition, allocator<SourcePosition>> {
    #[inline]
    pub unsafe fn __construct_at_end_with_value_source_position(&self, __n: usize, __x: Ptr<SourcePosition>) {
        rt::scoped!(
            VectorConstructTransactionSourcePosition,
            tx = VectorConstructTransactionSourcePosition::new(self.p(), __n)
        );
        let new_end = tx.__new_end;
        let mut pos = tx.__pos;
        while pos != new_end {
            allocator_traits::<allocator<SourcePosition>>::construct_with_arg_2(*self.__layout.__alloc_mut(), pos, __x);
            pos = pos.add(1);
            tx.__pos = pos;
        }
    }

    #[inline]
    pub unsafe fn resize_with_value_source_position(&self, __new_size: usize, __x: Ptr<SourcePosition>) {
        let current_size: usize = self.size();
        if current_size < __new_size {
            if __new_size <= self.capacity() {
                self.__construct_at_end_with_value_source_position(__new_size.wrapping_sub(current_size), __x);
            } else {
                rt::scoped!(
                    __split_buffer<SourcePosition>,
                    v = __split_buffer::new_2(
                        self.__recommend_2(__new_size),
                        current_size,
                        *self.__layout.__alloc_mut()
                    )
                );
                v.__construct_at_end_with_value_source_position(__new_size.wrapping_sub(current_size), __x);
                self.__layout.__relocate(v.p());
            }
        } else if current_size > __new_size {
            self.__destruct_at_end(self.__layout.__begin_ptr_mut().add(__new_size));
        }
    }
}

impl VectorSourcePosition {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_source_position(
        &self,
        __args: Ptr<SourcePosition>,
        __args_2: Ptr<SourcePosition>,
    ) -> Ptr<pair<SourcePosition, SourcePosition>> {
        rt::scoped!(
            __split_buffer<pair<SourcePosition, SourcePosition>>,
            v = __split_buffer::new_2(
                self.__recommend_2(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: Ptr<pair<SourcePosition, SourcePosition>> = v.end();
        allocator_traits::construct_with_2_args_allocator::<_, _, Ptr<SourcePosition>, _, _>(
            *self.__layout.__alloc_mut(),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_source_position(
        &self,
        __args: Ptr<SourcePosition>,
        __args_2: Ptr<SourcePosition>,
    ) -> Ptr<pair<SourcePosition, SourcePosition>> {
        if self.size() != self.capacity() {
            allocator_traits::construct_with_2_args_allocator::<
                pair<SourcePosition, SourcePosition>,
                _,
                Ptr<SourcePosition>,
                _,
                _,
            >(*self.__layout.__alloc_mut(), self.__layout.__end_ptr_mut(), __args, __args_2);
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_source_position(__args, __args_2);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl vector<EnumDescriptionEntry, allocator<EnumDescriptionEntry>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_enum_description_entry(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<string>,
    ) -> Ptr<EnumDescriptionEntry> {
        rt::scoped!(
            __split_buffer<EnumDescriptionEntry>,
            v = __split_buffer::new_2(
                self.__recommend_2(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: Ptr<EnumDescriptionEntry> = v.end();
        allocator_traits::construct_with_2_args_allocator::<_, string, Ptr<string>, _, _>(
            *self.__layout.__alloc_mut(),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref_3(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_enum_description_entry(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<string>,
    ) -> Ptr<EnumDescriptionEntry> {
        if self.size() != self.capacity() {
            allocator_traits::construct_with_2_args_allocator::<EnumDescriptionEntry, string, Ptr<string>, _, _>(
                *self.__layout.__alloc_mut(),
                self.__layout.__end_ptr_mut(),
                __args,
                __args_2,
            );
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_enum_description_entry(__args, __args_2);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl vector<FunctionParameter, allocator<FunctionParameter>> {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_basic_string(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<string>,
        __args_3: Ptr<string>,
    ) -> Ptr<FunctionParameter> {
        rt::scoped!(
            __split_buffer<FunctionParameter>,
            v = __split_buffer::new_2(
                self.__recommend_2(self.size().wrapping_add(1)),
                self.size(),
                *self.__layout.__alloc_mut()
            )
        );
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: Ptr<FunctionParameter> = v.end();
        allocator_traits::<allocator<FunctionParameter>>::construct_with_3_args_allocator_ref_2::<
            FunctionParameter,
            string,
            string,
            string,
            Ptr<string>,
            Ptr<string>,
            Ptr<string>,
        >(*self.__layout.__alloc_mut(), end, __args, __args_2, __args_3);
        end = end.add(1);
        v.__set_sentinel(end);
        self.__layout.__relocate_split_buffer_ref_3(v.p());
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_basic_string(
        &self,
        __args: Ptr<string>,
        __args_2: Ptr<string>,
        __args_3: Ptr<string>,
    ) -> Ptr<FunctionParameter> {
        if self.size() != self.capacity() {
            allocator_traits::<allocator<FunctionParameter>>::construct_with_3_args_allocator_ref_2::<
                FunctionParameter,
                string,
                string,
                string,
                Ptr<string>,
                Ptr<string>,
                Ptr<string>,
            >(*self.__layout.__alloc_mut(), self.__layout.__end_ptr_mut(), __args, __args_2, __args_3);
            self.__layout.__change_size(1);
        } else {
            self.__emplace_back_slow_path_string_basic_string(__args, __args_2, __args_3);
        }
        self.__layout.__end_ptr_mut().sub(1)
    }
}

impl vector<Ptr<Block>, allocator<Ptr<Block>>> {
    #[inline]
    pub unsafe fn erase_wrap_iter_block(
        &self,
        __first: __wrap_iter<Ptr<Ptr<Block>>>,
        __last: __wrap_iter<Ptr<Ptr<Block>>>,
    ) -> __wrap_iter<Ptr<Ptr<Block>>> {
        rt::check!(le(cmp(__first, __last), CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr() as *mut i8));
        let p: Ptr<Ptr<Block>> = self.__layout.__begin_ptr_mut().offset(sub_wrap_iter(__first, self.begin_mut()));
        if !eq_wrap_iter(__first, __last) {
            self.__destruct_at_end(move_ptr_ptr(
                p.offset(sub_wrap_iter(__last, __first)),
                self.__layout.__end_ptr_mut(),
                p,
            ));
        }
        self.__make_iter(p)
    }
}
