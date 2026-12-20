// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__split_buffer

use crate::lib::algorithm::move_ptr;
use crate::lib::iterator::{__wrap_iter, distance, move_iterator, reverse_iterator};
use crate::lib::map::JsonObject;
use crate::lib::memory::{
    AllocatorTraitsDeclaration, AllocatorTraitsStringVector, UniquePtrLocalLabel, UniquePtrLocalValue,
    __allocate_at_least_mut_allocator, __allocation_result, __uninitialized_allocator_relocate_allocator_5, allocator,
    allocator_traits, default_delete, unique_ptr,
};
use crate::lib::optional::optional;
use crate::lib::split_buffer::{
    SplitBufferAllocator, SplitBufferConstructTransactionBlock, SplitBufferConstructTransactionDeclaration,
    SplitBufferConstructTransactionDefinitionLocation, SplitBufferConstructTransactionField,
    SplitBufferConstructTransactionIdentifier, SplitBufferConstructTransactionInstructionAllocator,
    SplitBufferConstructTransactionJsonObject, SplitBufferConstructTransactionSourcePosition,
    SplitBufferConstructTransactionStringAllocator, SplitBufferConstructTransactionTypeChecker,
    SplitBufferConstructTransactionTypePtr, SplitBufferConstructTransactionVisitResult,
    SplitBufferSizeLayoutDeclaration, SplitBufferSizeLayoutStringPairJsonValue_2, SplitBufferSizeLayoutStringVector,
    SplitBufferUsize, __split_buffer, __split_buffer_pointer_layout, __split_buffer_size_layout,
};
use crate::lib::string::string;
use crate::lib::type_traits::false_type;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::torque::ast::{
    Annotation, AstNode, BitFieldDeclaration, ClassFieldExpression, ConditionalAnnotation, Declaration,
    EnumDescription, EnumDescriptionEntry, Expression, GenericParameter, Identifier, LabelAndTypes, NameAndExpression,
    NameAndTypeExpression, Statement, StructFieldExpression, TryHandler, TypeExpression, TypeswitchCase,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::algorithm::move_;
use crate::src::torque::copies::lib::memory::{
    __allocate_at_least, __uninitialized_allocator_relocate_instruction, __uninitialized_allocator_relocate_string,
};
use crate::src::torque::cpp_builder::FunctionParameter;
use crate::src::torque::declarable::{
    Builtin, Declarable, ExternMacro, GenericCallable, GenericType, Macro, Method, Namespace, RuntimeFunction,
    TorqueMacro, TypeAlias, TypeConstraint, Value,
};
use crate::src::torque::earley_parser::{Item, MatchedInput, ParseResult, Rule, Symbol};
use crate::src::torque::global_context::KytheInlineMetadata;
use crate::src::torque::implementation_visitor::{Binding, LocalLabel};
use crate::src::torque::instance_type_generator::InstanceTypeTree;
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{SourceId, SourcePosition};
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{
    AggregateType, BitField, BitFieldStructType, BuiltinPointerType, ClassType, Field, LabelDeclaration,
    ObjectSlotKind, Signature, Type, TypeChecker, VisitResult,
};
use crate::src::torque::utils::TorqueMessage;

impl SplitBufferSizeLayoutStringPairJsonValue_2 {
    /// Relocates the objects in the range `[__first, __first + __n)` to the front of the buffer, then
    /// swaps `__first`, `__n`, and `__capacity` with `__begin_`, `__size_`, and `__capacity_`,
    /// respectively.
    ///
    /// Precondition: `__front_spare() == __n`.
    /// Exceptions: This function has a strong exception guarantee.
    #[inline]
    pub unsafe fn __relocate_string(
        this: *mut Self,
        __first: *mut *mut pair<string, JsonValue>,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_string(
            &raw mut (*this).__front_cap as *mut allocator<pair<string, JsonValue>>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }
}

impl __split_buffer_size_layout<__split_buffer<Instruction>, Instruction> {
    #[inline]
    pub unsafe fn __relocate_instruction(
        this: *mut Self,
        __first: *mut *mut Instruction,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_instruction(
            &raw mut (*this).__front_cap as *mut allocator<Instruction>,
            *__first,
            last,
            new_begin,
        );
        Self::__set_valid_range(this, new_begin, Self::end(this));
        *__n = 0;
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
    }

    /// Relocates the objects in the range `[__first, __pivot)` to the front of the buffer, the
    /// objects in `[__pivot, __first + __n)` to the back of the buffer, then swaps `__first`, `__n`,
    /// and `__capacity` with `__begin_`, `__size_`, and `__capacity_`, respectively.
    ///
    /// Preconditions:
    ///   * `__front_spare() == __pivot - __first`
    ///   * `__back_spare() == __last - __pivot`
    /// Exceptions: This function has a strong exception guarantee if `__first == __pivot` or
    /// `__first + __n == __pivot`.
    #[inline]
    pub unsafe fn __relocate_with_pivot_instruction(
        this: *mut Self,
        __pivot: *mut Instruction,
        __first: *mut *mut Instruction,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut Instruction {
        let result = (*this).__begin;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_instruction(
            &raw mut (*this).__front_cap as *mut allocator<Instruction>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size = (*this).__size.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_instruction(
            &raw mut (*this).__front_cap as *mut allocator<Instruction>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin = new_begin;
        (*this).__size = (*this).__size.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
        result
    }
}

impl __split_buffer_size_layout<__split_buffer<VisitResult>, VisitResult> {
    #[inline]
    pub unsafe fn __relocate_with_pivot_visit_result(
        this: *mut Self,
        __pivot: *mut VisitResult,
        __first: *mut *mut VisitResult,
        __n: *mut usize,
        __capacity: *mut usize,
    ) -> *mut VisitResult {
        let result = (*this).__begin;
        let last = (*__first).add(*__n);
        // We relocate elements in reverse order to ensure that a throwing relocation operation leaves the
        // buffer in a valid state.
        __uninitialized_allocator_relocate_allocator_5::<VisitResult>(
            &raw mut (*this).__front_cap as *mut allocator<VisitResult>,
            __pivot,
            last,
            Self::end(this),
        );
        let relocated_so_far: isize = rt::ptr_diff(last, __pivot);
        (*this).__size = (*this).__size.wrapping_add(relocated_so_far as usize);
        *__n = (*__n).wrapping_sub(relocated_so_far as usize); // The objects in [__pivot, __last) have been destroyed by relocating them.
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        __uninitialized_allocator_relocate_allocator_5::<VisitResult>(
            &raw mut (*this).__front_cap as *mut allocator<VisitResult>,
            *__first,
            __pivot,
            new_begin,
        );
        (*this).__begin = new_begin;
        (*this).__size = (*this).__size.wrapping_add(*__n);
        *__n = 0; // All the objects have been destroyed by relocating them.
        Self::__swap_layouts(this, __first, __n, __capacity);
        (*this).__front_cap = (*this).__begin;
        result
    }
}

impl rt::Destroy for SplitBufferConstructTransactionJsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionJsonObject) {
        SplitBufferConstructTransactionJsonObject::destroy::<
            __split_buffer_size_layout<__split_buffer<*const JsonObject>, *const JsonObject>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTypePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTypePtr) {
        SplitBufferConstructTransactionTypePtr::destroy::<
            __split_buffer_size_layout<__split_buffer<*const Type>, *const Type>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionBlock) {
        SplitBufferConstructTransactionBlock::destroy::<__split_buffer_pointer_layout<*mut *mut Block>>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDeclaration) {
        SplitBufferConstructTransactionDeclaration::destroy::<
            __split_buffer_size_layout<__split_buffer<*mut Declaration>, *mut Declaration>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDefinitionLocation) {
        SplitBufferConstructTransactionDefinitionLocation::destroy::<
            __split_buffer_size_layout<__split_buffer<DefinitionLocation>, DefinitionLocation>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionField {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionField) {
        SplitBufferConstructTransactionField::destroy::<__split_buffer_size_layout<__split_buffer<Field>, Field>>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionIdentifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionIdentifier) {
        SplitBufferConstructTransactionIdentifier::destroy::<
            __split_buffer_size_layout<__split_buffer<*mut Identifier>, *mut Identifier>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionInstructionAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionInstructionAllocator) {
        SplitBufferConstructTransactionInstructionAllocator::destroy::<
            __split_buffer_size_layout<__split_buffer<Instruction>, Instruction>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSourcePosition) {
        SplitBufferConstructTransactionSourcePosition::destroy::<
            __split_buffer_size_layout<__split_buffer<SourcePosition>, SourcePosition>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTypeChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTypeChecker) {
        SplitBufferConstructTransactionTypeChecker::destroy::<
            __split_buffer_size_layout<__split_buffer<TypeChecker>, TypeChecker>,
        >(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionVisitResult) {
        SplitBufferConstructTransactionVisitResult::destroy::<
            __split_buffer_size_layout<__split_buffer<VisitResult>, VisitResult>,
        >(this)
    }
}

impl __split_buffer<vector<string, allocator<string>>> {
    #[inline]
    pub unsafe fn clear_string(this: *mut Self) {
        Self::__destruct_at_end_string_vector(
            this,
            SplitBufferSizeLayoutStringVector::begin(this as *mut SplitBufferSizeLayoutStringVector),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_string_vector(this: *mut Self, __new_last: *mut vector<string, allocator<string>>) {
        Self::__destruct_at_end_with_false_type_string_vector(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_string_vector(
        this: *mut Self,
        __new_last: *mut vector<string, allocator<string>>,
        p2: false_type,
    ) {
        let mut end: *mut vector<string, allocator<string>> =
            SplitBufferSizeLayoutStringVector::end(this as *mut SplitBufferSizeLayoutStringVector);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            AllocatorTraitsStringVector::destroy_string_vector(
                *SplitBufferSizeLayoutStringVector::__get_allocator(this as *mut SplitBufferSizeLayoutStringVector),
                end,
            );
        }
        SplitBufferSizeLayoutStringVector::__set_sentinel(this as *mut SplitBufferSizeLayoutStringVector, end);
    }

    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        Self::clear_string(this);
        if !SplitBufferSizeLayoutStringVector::__front_cap(this as *mut SplitBufferSizeLayoutStringVector).is_null() {
            AllocatorTraitsStringVector::deallocate_allocator(
                SplitBufferSizeLayoutStringVector::__get_allocator(this as *mut SplitBufferSizeLayoutStringVector),
                SplitBufferSizeLayoutStringVector::__front_cap(this as *mut SplitBufferSizeLayoutStringVector),
                SplitBufferSizeLayoutStringVector::capacity(this as *const SplitBufferSizeLayoutStringVector),
            );
        }
    }
}

impl __split_buffer<vector<*mut Declaration, allocator<*mut Declaration>>> {
    #[inline]
    pub unsafe fn clear_declaration(this: *mut Self) {
        Self::__destruct_at_end_declaration(
            this,
            SplitBufferSizeLayoutDeclaration::begin(this as *mut SplitBufferSizeLayoutDeclaration),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_declaration(
        this: *mut Self,
        __new_last: *mut vector<*mut Declaration, allocator<*mut Declaration>>,
    ) {
        Self::__destruct_at_end_with_false_type_declaration(this, __new_last, rt::zeroed!(false_type));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_declaration(
        this: *mut Self,
        __new_last: *mut vector<*mut Declaration, allocator<*mut Declaration>>,
        p2: false_type,
    ) {
        let mut end: *mut vector<*mut Declaration, allocator<*mut Declaration>> =
            SplitBufferSizeLayoutDeclaration::end(this as *mut SplitBufferSizeLayoutDeclaration);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            AllocatorTraitsDeclaration::destroy_declaration(
                *SplitBufferSizeLayoutDeclaration::__get_allocator(this as *mut SplitBufferSizeLayoutDeclaration),
                end,
            );
        }
        SplitBufferSizeLayoutDeclaration::__set_sentinel(this as *mut SplitBufferSizeLayoutDeclaration, end);
    }

    #[inline]
    pub unsafe fn destroy_declaration(this: *mut Self) {
        Self::clear_declaration(this);
        if !SplitBufferSizeLayoutDeclaration::__front_cap(this as *mut SplitBufferSizeLayoutDeclaration).is_null() {
            AllocatorTraitsDeclaration::deallocate_allocator(
                SplitBufferSizeLayoutDeclaration::__get_allocator(this as *mut SplitBufferSizeLayoutDeclaration),
                SplitBufferSizeLayoutDeclaration::__front_cap(this as *mut SplitBufferSizeLayoutDeclaration),
                SplitBufferSizeLayoutDeclaration::capacity(this as *const SplitBufferSizeLayoutDeclaration),
            );
        }
    }
}

/// `__split_buffer` is a contiguous array data structure. It may hold spare capacity at both ends of
/// the sequence. This allows for a `__split_buffer` to grow from both the front and the back without
/// relocating its contents until it runs out of room. This characteristic sets it apart from
/// `std::vector`, which only holds spare capacity at its end. As such, `__split_buffer` is useful
/// for implementing both `std::vector` and `std::deque`.
///
/// The sequence is stored as a contiguous chunk of memory delimited by the following "pointers" (`o` denotes
/// uninitialized memory and `x` denotes a valid object):
///
///     |oooooooooooooooooooxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxxoooooooooooooooooooooooo|
///      ^                  ^                                    ^                       ^
///  __front_cap_        __begin_                              __end_               __back_cap_
///
/// The range [__front_cap_, __begin_) contains uninitialized memory. It is referred to as the "front spare capacity".
/// The range [__begin_, __end_) contains valid objects. It is referred to as the "valid range".
/// The range [__end_, __back_cap_) contains uninitialized memory. It is referred to as the "back spare capacity".
///
/// The layout of `__split_buffer` is determined by the `_Layout` template template parameter. This
/// `_Layout` allows the above pointers to be stored as different representations, such as integer
/// offsets. A layout class template must provide the following interface:
///
///    template<class _Tp, class _Allocator, class _Layout>
///    class __layout {
///    protected:
///      using value_type                     = _Tp;
///      using allocator_type                 = _Allocator;
///      using __alloc_traits                 = allocator_traits<allocator_type>;
///      using reference                      = value_type&;
///      using const_reference                = const value_type&;
///      using size_type                      = typename __alloc_traits::size_type;
///      using difference_type                = typename __alloc_traits::difference_type;
///      using pointer                        = typename __alloc_traits::pointer;
///      using const_pointer                  = typename __alloc_traits::const_pointer;
///      using iterator                       = pointer;
///      using const_iterator                 = const_pointer;
///      using __sentinel_type                = /* type that represents the layout's sentinel */;
///
///    public:
///      __layout() = default;
///      explicit __layout(const allocator_type&);
///
///      pointer __front_cap();
///      const_pointer __front_cap() const;
///
///      pointer begin();
///      const_pointer begin() const;
///
///      pointer end();
///      pointer end() const;
///
///      size_type size() const;
///      bool empty() const;
///      size_type capacity() const;
///
///      allocator_type& __get_allocator();
///      allocator_type const& __get_allocator() const;
///
///      __sentinel_type __raw_sentinel() const;
///      __sentinel_type __raw_capacity() const;
///
///      void __set_data(pointer);
///      void __set_valid_range(pointer __begin, pointer __end);
///      void __set_valid_range(pointer __begin, size_type __size);
///      void __set_sentinel(pointer __end);
///      void __set_sentinel(size_type __size);
///
///      void __set_capacity(size_type __capacity);
///      void __set_capacity(pointer __capacity);
///
///      size_type __front_spare() const;
///      size_type __back_spare() const;
///
///      reference back();
///      const_reference back() const;
///
///      template<class _OtherLayout>
///      void __swap_without_allocator(_OtherLayout&);
///      void swap(__layout&);
///
///      void __reset();
///      void __copy_without_alloc(__layout const&);
///    };
impl rt::Destroy for __split_buffer<*const JsonObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const JsonObject>) {
        __split_buffer::<*const JsonObject>::destroy_3(this)
    }
}

impl rt::Destroy for __split_buffer<*const AggregateType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const AggregateType>) {
        __split_buffer::<*const AggregateType>::destroy_3(this)
    }
}

impl rt::Destroy for __split_buffer<*const BuiltinPointerType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const BuiltinPointerType>) {
        __split_buffer::<*const BuiltinPointerType>::destroy_3(this)
    }
}

impl rt::Destroy for __split_buffer<*const ClassType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const ClassType>) {
        __split_buffer::<*const ClassType>::destroy_3(this)
    }
}

impl rt::Destroy for __split_buffer<*const ExternMacro> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const ExternMacro>) {
        __split_buffer::<*const ExternMacro>::destroy_3(this)
    }
}

impl rt::Destroy for __split_buffer<*const Item> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const Item>) { __split_buffer::<*const Item>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<*const Type> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const Type>) { __split_buffer::<*const Type>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<optional<*const Type>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<optional<*const Type>>) {
        __split_buffer::<optional<*const Type>>::destroy_3(this)
    }
}

impl rt::Destroy for __split_buffer<pair<string, JsonValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<string, JsonValue>>) {
        __split_buffer::<pair<string, JsonValue>>::destroy_7(this)
    }
}

impl rt::Destroy for __split_buffer<pair<*mut GenericCallable, string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<*mut GenericCallable, string>>) {
        __split_buffer::<pair<*mut GenericCallable, string>>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<pair<SourcePosition, SourcePosition>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<SourcePosition, SourcePosition>>) {
        __split_buffer::<pair<SourcePosition, SourcePosition>>::destroy_3(this)
    }
}

impl rt::Destroy for __split_buffer<pair<*mut TorqueMacro, SourceId>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<*mut TorqueMacro, SourceId>>) {
        __split_buffer::<pair<*mut TorqueMacro, SourceId>>::destroy_3(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>) {
        __split_buffer::<unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>::destroy_6(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<AggregateType, default_delete<AggregateType>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<AggregateType, default_delete<AggregateType>>>) {
        __split_buffer::<unique_ptr<AggregateType, default_delete<AggregateType>>>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<AstNode, default_delete<AstNode>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<AstNode, default_delete<AstNode>>>) {
        __split_buffer::<unique_ptr<AstNode, default_delete<AstNode>>>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrLocalLabel> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrLocalLabel>) {
        let _hidden = rt::hide_thrown();
        __split_buffer::<UniquePtrLocalLabel>::destroy_6(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrLocalValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrLocalValue>) {
        let _hidden = rt::hide_thrown();
        __split_buffer::<UniquePtrLocalValue>::destroy_6(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<BitFieldStructType, default_delete<BitFieldStructType>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<BitFieldStructType, default_delete<BitFieldStructType>>>) {
        __split_buffer::<unique_ptr<BitFieldStructType, default_delete<BitFieldStructType>>>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Declarable, default_delete<Declarable>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Declarable, default_delete<Declarable>>>) {
        __split_buffer::<unique_ptr<Declarable, default_delete<Declarable>>>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Namespace, default_delete<Namespace>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Namespace, default_delete<Namespace>>>) {
        __split_buffer::<unique_ptr<Namespace, default_delete<Namespace>>>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Rule, default_delete<Rule>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Rule, default_delete<Rule>>>) {
        __split_buffer::<unique_ptr<Rule, default_delete<Rule>>>::destroy_6(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Symbol, default_delete<Symbol>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Symbol, default_delete<Symbol>>>) {
        __split_buffer::<unique_ptr<Symbol, default_delete<Symbol>>>::destroy_6(this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Type, default_delete<Type>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Type, default_delete<Type>>>) {
        __split_buffer::<unique_ptr<Type, default_delete<Type>>>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<vector<string, allocator<string>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<vector<string, allocator<string>>>) {
        __split_buffer::<vector<string, allocator<string>>>::destroy_string(this)
    }
}

impl rt::Destroy for __split_buffer<vector<*mut Declaration, allocator<*mut Declaration>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<vector<*mut Declaration, allocator<*mut Declaration>>>) {
        __split_buffer::<vector<*mut Declaration, allocator<*mut Declaration>>>::destroy_declaration(this)
    }
}

impl rt::Destroy for __split_buffer<Annotation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Annotation>) { __split_buffer::<Annotation>::destroy_4(this) }
}

impl rt::Destroy for __split_buffer<*mut Binding<LocalLabel>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Binding<LocalLabel>>) {
        __split_buffer::<*mut Binding<LocalLabel>>::destroy_3(this)
    }
}

impl rt::Destroy for __split_buffer<BitField> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BitField>) { __split_buffer::<BitField>::destroy_4(this) }
}

impl rt::Destroy for __split_buffer<BitFieldDeclaration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BitFieldDeclaration>) {
        __split_buffer::<BitFieldDeclaration>::destroy_3(this)
    }
}

impl rt::Destroy for SplitBufferAllocator<*mut *mut Block> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<*mut *mut Block>) {
        SplitBufferAllocator::<*mut *mut Block>::destroy_2(this)
    }
}

impl rt::Destroy for __split_buffer<*mut Block> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Block>) { __split_buffer::<*mut Block>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<*mut Builtin> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Builtin>) { __split_buffer::<*mut Builtin>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<ClassFieldExpression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ClassFieldExpression>) {
        __split_buffer::<ClassFieldExpression>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<ConditionalAnnotation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ConditionalAnnotation>) {
        __split_buffer::<ConditionalAnnotation>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<*mut Declarable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Declarable>) { __split_buffer::<*mut Declarable>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<*mut Declaration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Declaration>) {
        __split_buffer::<*mut Declaration>::destroy_3(this)
    }
}

impl rt::Destroy for __split_buffer<DefinitionLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DefinitionLocation>) {
        __split_buffer::<DefinitionLocation>::destroy_3(this)
    }
}

impl rt::Destroy for __split_buffer<EnumDescription> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EnumDescription>) { __split_buffer::<EnumDescription>::destroy_4(this) }
}

impl rt::Destroy for __split_buffer<EnumDescriptionEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EnumDescriptionEntry>) {
        __split_buffer::<EnumDescriptionEntry>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<EnumEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EnumEntry>) { __split_buffer::<EnumEntry>::destroy_4(this) }
}

impl rt::Destroy for __split_buffer<*mut Expression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Expression>) { __split_buffer::<*mut Expression>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<Field> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Field>) { __split_buffer::<Field>::destroy_4(this) }
}

impl rt::Destroy for __split_buffer<*mut GenericCallable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut GenericCallable>) {
        __split_buffer::<*mut GenericCallable>::destroy_3(this)
    }
}

impl rt::Destroy for __split_buffer<GenericParameter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GenericParameter>) {
        __split_buffer::<GenericParameter>::destroy_3(this)
    }
}

impl rt::Destroy for __split_buffer<*mut GenericType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut GenericType>) {
        __split_buffer::<*mut GenericType>::destroy_3(this)
    }
}

impl rt::Destroy for __split_buffer<KytheInlineMetadata> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<KytheInlineMetadata>) {
        __split_buffer::<KytheInlineMetadata>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<*mut Identifier> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Identifier>) { __split_buffer::<*mut Identifier>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<Instruction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Instruction>) { __split_buffer::<Instruction>::destroy_4(this) }
}

impl rt::Destroy for __split_buffer<Item> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Item>) { __split_buffer::<Item>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<LabelAndTypes> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LabelAndTypes>) { __split_buffer::<LabelAndTypes>::destroy_4(this) }
}

impl rt::Destroy for __split_buffer<LabelDeclaration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LabelDeclaration>) {
        __split_buffer::<LabelDeclaration>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<*mut Macro> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Macro>) { __split_buffer::<*mut Macro>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<MatchedInput> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MatchedInput>) { __split_buffer::<MatchedInput>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<*mut Method> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Method>) { __split_buffer::<*mut Method>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<NameAndExpression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<NameAndExpression>) {
        __split_buffer::<NameAndExpression>::destroy_3(this)
    }
}

impl rt::Destroy for __split_buffer<NameAndTypeExpression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<NameAndTypeExpression>) {
        __split_buffer::<NameAndTypeExpression>::destroy_3(this)
    }
}

impl rt::Destroy for __split_buffer<*mut Namespace> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Namespace>) { __split_buffer::<*mut Namespace>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<ObjectSlotKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ObjectSlotKind>) { __split_buffer::<ObjectSlotKind>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<ParseResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ParseResult>) { __split_buffer::<ParseResult>::destroy_4(this) }
}

impl rt::Destroy for __split_buffer<*mut RuntimeFunction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut RuntimeFunction>) {
        __split_buffer::<*mut RuntimeFunction>::destroy_3(this)
    }
}

impl rt::Destroy for __split_buffer<Signature> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Signature>) { __split_buffer::<Signature>::destroy_4(this) }
}

impl rt::Destroy for __split_buffer<SourceId> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SourceId>) { __split_buffer::<SourceId>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<SourcePosition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SourcePosition>) { __split_buffer::<SourcePosition>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<*mut Statement> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Statement>) { __split_buffer::<*mut Statement>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<StructFieldExpression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<StructFieldExpression>) {
        __split_buffer::<StructFieldExpression>::destroy_3(this)
    }
}

impl rt::Destroy for __split_buffer<*mut Symbol> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Symbol>) { __split_buffer::<*mut Symbol>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<TorqueMessage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TorqueMessage>) { __split_buffer::<TorqueMessage>::destroy_4(this) }
}

impl rt::Destroy for __split_buffer<*mut TryHandler> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut TryHandler>) { __split_buffer::<*mut TryHandler>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<*mut TypeAlias> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut TypeAlias>) { __split_buffer::<*mut TypeAlias>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<TypeChecker> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TypeChecker>) { __split_buffer::<TypeChecker>::destroy_4(this) }
}

impl rt::Destroy for __split_buffer<TypeConstraint> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TypeConstraint>) { __split_buffer::<TypeConstraint>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<*mut TypeExpression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut TypeExpression>) {
        __split_buffer::<*mut TypeExpression>::destroy_3(this)
    }
}

impl rt::Destroy for __split_buffer<TypeswitchCase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TypeswitchCase>) { __split_buffer::<TypeswitchCase>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<*mut Value> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Value>) { __split_buffer::<*mut Value>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<VisitResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VisitResult>) { __split_buffer::<VisitResult>::destroy_4(this) }
}

impl rt::Destroy for __split_buffer<FunctionParameter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FunctionParameter>) {
        __split_buffer::<FunctionParameter>::destroy_4(this)
    }
}

impl rt::Destroy for __split_buffer<JsonValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<JsonValue>) { __split_buffer::<JsonValue>::destroy_4(this) }
}

impl __split_buffer<SourcePosition> {
    ///  Copy constructs __n objects starting at `end()` from __x
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == old size() + __n
    ///  Postcondition:  [i] == __x for all i in [size() - __n, __n)
    #[inline]
    pub unsafe fn __construct_at_end_with_x_source_position(this: *mut Self, __n: usize, __x: *const SourcePosition) {
        rt::scoped!(
            SplitBufferConstructTransactionSourcePosition,
            tx = SplitBufferConstructTransactionSourcePosition::new(
                this,
                __split_buffer_size_layout::<__split_buffer<SourcePosition>, SourcePosition>::end(
                    this as *mut __split_buffer_size_layout<__split_buffer<SourcePosition>, SourcePosition>
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<SourcePosition>>::construct_allocator_12(
                *__split_buffer_size_layout::<__split_buffer<SourcePosition>, SourcePosition>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<SourcePosition>, SourcePosition>,
                ),
                tx.__pos,
                __x,
            );
            tx.__pos = tx.__pos.add(1);
        }
    }
}

impl __split_buffer<string> {
    #[inline]
    pub unsafe fn __construct_at_end_ptr_string(
        this: *mut Self,
        __first: move_iterator<*mut string>,
        __last: move_iterator<*mut string>,
    ) {
        Self::__construct_at_end_with_size_string_move_iterator(
            this,
            __first,
            distance::<move_iterator<*mut string>>(__first, __last) as usize,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_string_move_iterator(
        this: *mut Self,
        mut __first: move_iterator<*mut string>,
        __n: usize,
    ) {
        rt::scoped!(
            SplitBufferConstructTransactionStringAllocator,
            tx = SplitBufferConstructTransactionStringAllocator::new(
                this,
                __split_buffer_size_layout::<__split_buffer<string>, string>::end(
                    this as *mut __split_buffer_size_layout<__split_buffer<string>, string>
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<string>>::construct_allocator_7::<string, *mut string>(
                *__split_buffer_size_layout::<__split_buffer<string>, string>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<string>, string>,
                ),
                tx.__pos,
                move_iterator::<*mut string>::deref(&raw const __first),
            );
            tx.__pos = tx.__pos.add(1);
            move_iterator::<*mut string>::inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_string_reverse_iterator(
        this: *mut Self,
        mut __first: reverse_iterator<__wrap_iter<*mut string>>,
        __n: usize,
    ) {
        rt::scoped!(
            SplitBufferConstructTransactionStringAllocator,
            tx = SplitBufferConstructTransactionStringAllocator::new(
                this,
                __split_buffer_size_layout::<__split_buffer<string>, string>::end(
                    this as *mut __split_buffer_size_layout<__split_buffer<string>, string>
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<string>>::construct_allocator_10(
                *__split_buffer_size_layout::<__split_buffer<string>, string>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<string>, string>,
                ),
                tx.__pos,
                __first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            reverse_iterator::<__wrap_iter<*mut string>>::inc_2(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn emplace_back_string(this: *mut Self, __args: *mut string) {
        let mut end: *mut string = __split_buffer_size_layout::<__split_buffer<string>, string>::end(
            this as *mut __split_buffer_size_layout<__split_buffer<string>, string>,
        );
        if __split_buffer_size_layout::<__split_buffer<string>, string>::__back_spare(
            this as *const __split_buffer_size_layout<__split_buffer<string>, string>,
        ) == 0
        {
            if __split_buffer_size_layout::<__split_buffer<string>, string>::__front_spare(
                this as *const __split_buffer_size_layout<__split_buffer<string>, string>,
            ) > 0
            {
                let mut d = __split_buffer_size_layout::<__split_buffer<string>, string>::__front_spare(
                    this as *const __split_buffer_size_layout<__split_buffer<string>, string>,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_(
                    __split_buffer_size_layout::<__split_buffer<string>, string>::begin(
                        this as *mut __split_buffer_size_layout<__split_buffer<string>, string>,
                    ),
                    end,
                    __split_buffer_size_layout::<__split_buffer<string>, string>::begin(
                        this as *mut __split_buffer_size_layout<__split_buffer<string>, string>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::<__split_buffer<string>, string>::__set_valid_range(
                    this as *mut __split_buffer_size_layout<__split_buffer<string>, string>,
                    __split_buffer_size_layout::<__split_buffer<string>, string>::begin(
                        this as *mut __split_buffer_size_layout<__split_buffer<string>, string>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(__split_buffer_size_layout::<__split_buffer<string>, string>::capacity(
                        this as *const __split_buffer_size_layout<__split_buffer<string>, string>,
                    ))
                    .max(1);
                rt::scoped!(
                    Self,
                    t = Self::new_usize(
                        c,
                        c / 4,
                        *__split_buffer_size_layout::<__split_buffer<string>, string>::__get_allocator(
                            this as *mut __split_buffer_size_layout<__split_buffer<string>, string>
                        )
                    )
                );
                Self::__construct_at_end_ptr_string(
                    &raw mut t,
                    move_iterator::<*mut string>::new(
                        __split_buffer_size_layout::<__split_buffer<string>, string>::begin(
                            this as *mut __split_buffer_size_layout<__split_buffer<string>, string>,
                        ),
                    ),
                    move_iterator::<*mut string>::new(end),
                );
                __split_buffer_size_layout::<__split_buffer<string>, string>::__swap_without_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<string>, string>,
                    &raw mut t.base,
                );
            }
        }
        allocator_traits::<allocator<string>>::construct_allocator_7::<string, *mut string>(
            *__split_buffer_size_layout::<__split_buffer<string>, string>::__get_allocator(
                this as *mut __split_buffer_size_layout<__split_buffer<string>, string>,
            ),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<string>, string>::__set_sentinel(
            this as *mut __split_buffer_size_layout<__split_buffer<string>, string>,
            end,
        );
    }
}

impl __split_buffer<*mut Declaration> {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_declaration(
        this: *mut Self,
        mut __first: __wrap_iter<*mut *mut Declaration>,
        __n: usize,
    ) {
        rt::scoped!(
            SplitBufferConstructTransactionDeclaration,
            tx = SplitBufferConstructTransactionDeclaration::new(
                this,
                __split_buffer_size_layout::<__split_buffer<*mut Declaration>, *mut Declaration>::end(
                    this as *mut __split_buffer_size_layout<__split_buffer<*mut Declaration>, *mut Declaration>
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<*mut Declaration>>::construct_allocator_6::<*mut Declaration>(
                *__split_buffer_size_layout::<__split_buffer<*mut Declaration>, *mut Declaration>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<*mut Declaration>, *mut Declaration>,
                ),
                tx.__pos,
                *__first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*mut *mut Declaration>::inc(&raw mut __first);
        }
    }
}

impl __split_buffer<Field> {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_field(
        this: *mut Self,
        mut __first: __wrap_iter<*const Field>,
        __n: usize,
    ) {
        rt::scoped!(
            SplitBufferConstructTransactionField,
            tx = SplitBufferConstructTransactionField::new(
                this,
                __split_buffer_size_layout::<__split_buffer<Field>, Field>::end(
                    this as *mut __split_buffer_size_layout<__split_buffer<Field>, Field>
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<Field>>::construct_allocator_7::<Field, *const Field>(
                *__split_buffer_size_layout::<__split_buffer<Field>, Field>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<Field>, Field>,
                ),
                tx.__pos,
                __first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*const Field>::inc(&raw mut __first);
        }
    }
}

impl __split_buffer<VisitResult> {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_visit_result(
        this: *mut Self,
        mut __first: __wrap_iter<*mut VisitResult>,
        __n: usize,
    ) {
        rt::scoped!(
            SplitBufferConstructTransactionVisitResult,
            tx = SplitBufferConstructTransactionVisitResult::new(
                this,
                __split_buffer_size_layout::<__split_buffer<VisitResult>, VisitResult>::end(
                    this as *mut __split_buffer_size_layout<__split_buffer<VisitResult>, VisitResult>
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<VisitResult>>::construct_visit_result(
                *__split_buffer_size_layout::<__split_buffer<VisitResult>, VisitResult>::__get_allocator(
                    this as *mut __split_buffer_size_layout<__split_buffer<VisitResult>, VisitResult>,
                ),
                tx.__pos,
                __first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*mut VisitResult>::inc(&raw mut __first);
        }
    }
}

impl SplitBufferUsize {
    #[inline]
    pub unsafe fn new(mut __cap: usize, __start: usize, __a: allocator<usize>) -> Self {
        let mut this = Self { base: __split_buffer_size_layout::<Self, usize>::new(__a) };
        if __cap > 0 {
            let allocation: __allocation_result<*mut usize> = __allocate_at_least_mut_allocator::<usize>(
                __split_buffer_size_layout::<Self, usize>::__get_allocator(
                    &raw mut this as *mut __split_buffer_size_layout<Self, usize>,
                ),
                __cap,
            );
            __split_buffer_size_layout::<Self, usize>::__set_data(
                &raw mut this as *mut __split_buffer_size_layout<Self, usize>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut usize = __split_buffer_size_layout::<Self, usize>::__front_cap(
            &raw mut this as *mut __split_buffer_size_layout<Self, usize>,
        )
        .add(__start);
        __split_buffer_size_layout::<Self, usize>::__set_valid_range(
            &raw mut this as *mut __split_buffer_size_layout<Self, usize>,
            begin,
            begin,
        );
        __split_buffer_size_layout::<Self, usize>::__set_capacity(
            &raw mut this as *mut __split_buffer_size_layout<Self, usize>,
            __cap,
        );
        this
    }
}

impl __split_buffer<ObjectSlotKind> {
    #[inline]
    pub unsafe fn new_object_slot_kind(mut __cap: usize, __start: usize, __a: allocator<ObjectSlotKind>) -> Self {
        let mut this =
            Self { base: __split_buffer_size_layout::<__split_buffer<ObjectSlotKind>, ObjectSlotKind>::new(__a) };
        if __cap > 0 {
            let allocation: __allocation_result<*mut ObjectSlotKind> = __allocate_at_least(
                __split_buffer_size_layout::<__split_buffer<ObjectSlotKind>, ObjectSlotKind>::__get_allocator(
                    &raw mut this as *mut __split_buffer_size_layout<__split_buffer<ObjectSlotKind>, ObjectSlotKind>,
                ),
                __cap,
            );
            __split_buffer_size_layout::<__split_buffer<ObjectSlotKind>, ObjectSlotKind>::__set_data(
                &raw mut this as *mut __split_buffer_size_layout<__split_buffer<ObjectSlotKind>, ObjectSlotKind>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut ObjectSlotKind =
            __split_buffer_size_layout::<__split_buffer<ObjectSlotKind>, ObjectSlotKind>::__front_cap(
                &raw mut this as *mut __split_buffer_size_layout<__split_buffer<ObjectSlotKind>, ObjectSlotKind>,
            )
            .add(__start);
        __split_buffer_size_layout::<__split_buffer<ObjectSlotKind>, ObjectSlotKind>::__set_valid_range(
            &raw mut this as *mut __split_buffer_size_layout<__split_buffer<ObjectSlotKind>, ObjectSlotKind>,
            begin,
            begin,
        );
        __split_buffer_size_layout::<__split_buffer<ObjectSlotKind>, ObjectSlotKind>::__set_capacity(
            &raw mut this as *mut __split_buffer_size_layout<__split_buffer<ObjectSlotKind>, ObjectSlotKind>,
            __cap,
        );
        this
    }
}

impl __split_buffer<*const JsonObject> {
    #[inline]
    pub unsafe fn emplace_back_json_object(this: *mut Self, __args: *const *const JsonObject) {
        let mut end: *mut *const JsonObject =
            __split_buffer_size_layout::<__split_buffer<*const JsonObject>, *const JsonObject>::end(
                this as *mut __split_buffer_size_layout<__split_buffer<*const JsonObject>, *const JsonObject>,
            );
        if __split_buffer_size_layout::<__split_buffer<*const JsonObject>, *const JsonObject>::__back_spare(
            this as *const __split_buffer_size_layout<__split_buffer<*const JsonObject>, *const JsonObject>,
        ) == 0
        {
            if __split_buffer_size_layout::<__split_buffer<*const JsonObject>, *const JsonObject>::__front_spare(
                this as *const __split_buffer_size_layout<__split_buffer<*const JsonObject>, *const JsonObject>,
            ) > 0
            {
                let mut d =
                    __split_buffer_size_layout::<__split_buffer<*const JsonObject>, *const JsonObject>::__front_spare(
                        this as *const __split_buffer_size_layout<__split_buffer<*const JsonObject>, *const JsonObject>,
                    ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_ptr::<*const JsonObject>(
                    __split_buffer_size_layout::<__split_buffer<*const JsonObject>, *const JsonObject>::begin(
                        this as *mut __split_buffer_size_layout<__split_buffer<*const JsonObject>, *const JsonObject>,
                    ),
                    end,
                    __split_buffer_size_layout::<__split_buffer<*const JsonObject>, *const JsonObject>::begin(
                        this as *mut __split_buffer_size_layout<__split_buffer<*const JsonObject>, *const JsonObject>,
                    )
                    .offset(d.wrapping_neg()),
                );
                __split_buffer_size_layout::<__split_buffer<*const JsonObject>, *const JsonObject>::__set_valid_range(
                    this as *mut __split_buffer_size_layout<__split_buffer<*const JsonObject>, *const JsonObject>,
                    __split_buffer_size_layout::<__split_buffer<*const JsonObject>, *const JsonObject>::begin(
                        this as *mut __split_buffer_size_layout<__split_buffer<*const JsonObject>, *const JsonObject>,
                    )
                    .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(
                        __split_buffer_size_layout::<__split_buffer<*const JsonObject>, *const JsonObject>::capacity(
                            this as *const __split_buffer_size_layout<
                                __split_buffer<*const JsonObject>,
                                *const JsonObject,
                            >,
                        ),
                    )
                    .max(1);
                rt::scoped!(Self, t = Self::new_usize(c, c / 4, *__split_buffer_size_layout::<__split_buffer<*const JsonObject>, *const JsonObject>::__get_allocator(this as *mut __split_buffer_size_layout<__split_buffer<*const JsonObject>, *const JsonObject>)));
                Self::__construct_at_end_ptr_ptr(
                    &raw mut t,
                    move_iterator::<*mut *const JsonObject>::new(__split_buffer_size_layout::<
                        __split_buffer<*const JsonObject>,
                        *const JsonObject,
                    >::begin(
                        this as *mut __split_buffer_size_layout<__split_buffer<*const JsonObject>, *const JsonObject>,
                    )),
                    move_iterator::<*mut *const JsonObject>::new(end),
                );
                __split_buffer_size_layout::<__split_buffer<*const JsonObject>, *const JsonObject>::__swap_without_allocator(this as *mut __split_buffer_size_layout<__split_buffer<*const JsonObject>, *const JsonObject>, &raw mut t.base);
            }
        }
        allocator_traits::<allocator<*const JsonObject>>::construct_allocator_6::<*const JsonObject>(
            *__split_buffer_size_layout::<__split_buffer<*const JsonObject>, *const JsonObject>::__get_allocator(
                this as *mut __split_buffer_size_layout<__split_buffer<*const JsonObject>, *const JsonObject>,
            ),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout::<__split_buffer<*const JsonObject>, *const JsonObject>::__set_sentinel(
            this as *mut __split_buffer_size_layout<__split_buffer<*const JsonObject>, *const JsonObject>,
            end,
        );
    }
}
