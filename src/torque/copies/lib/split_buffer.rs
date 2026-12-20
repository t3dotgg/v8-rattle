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

use crate::lib::algorithm::move_ptr_ptr;
use crate::lib::iterator::{ReverseIteratorString_2, __wrap_iter, distance, move_iterator};
use crate::lib::map::MapJsonValue;
use crate::lib::memory::{
    AllocatorTraitsStringBasicString, UniquePtrAggregateType, UniquePtrAstNode, UniquePtrBitFieldStructType,
    UniquePtrDeclarable, UniquePtrInstanceTypeTree, UniquePtrLocalLabel, UniquePtrLocalValue, UniquePtrNamespace,
    UniquePtrRule, UniquePtrSymbol, UniquePtrType, __allocate_at_least_ref_allocator_2, __allocation_result, allocator,
    allocator_traits,
};
use crate::lib::optional::optional;
use crate::lib::split_buffer::{
    SplitBufferConstructTransactionBlock, SplitBufferConstructTransactionDeclaration,
    SplitBufferConstructTransactionDefinitionLocation, SplitBufferConstructTransactionField,
    SplitBufferConstructTransactionIdentifier, SplitBufferConstructTransactionInstructionAllocator,
    SplitBufferConstructTransactionJsonObject, SplitBufferConstructTransactionSourcePosition,
    SplitBufferConstructTransactionStringAllocator, SplitBufferConstructTransactionTypeChecker,
    SplitBufferConstructTransactionTypePtrAllocator, SplitBufferConstructTransactionVisitResult,
    SplitBufferPtrAllocator, SplitBufferSizeLayoutDeclarationPtrAllocator,
    SplitBufferSizeLayoutDeclarationPtrVectorAllocator, SplitBufferSizeLayoutDefinitionLocation,
    SplitBufferSizeLayoutField, SplitBufferSizeLayoutIdentifier_2, SplitBufferSizeLayoutInstruction,
    SplitBufferSizeLayoutJsonObject, SplitBufferSizeLayoutObjectSlotKind, SplitBufferSizeLayoutSourcePositionAllocator,
    SplitBufferSizeLayoutStringAllocator, SplitBufferSizeLayoutStringPairAllocatorJsonValue_2,
    SplitBufferSizeLayoutStringVectorAllocator, SplitBufferSizeLayoutTypeChecker,
    SplitBufferSizeLayoutTypePtrAllocator, SplitBufferSizeLayoutVisitResult, SplitBufferSourcePosition,
    SplitBufferTorqueMacro, SplitBufferUsizeAllocator, __split_buffer, __split_buffer_pointer_layout,
    __split_buffer_size_layout,
};
use crate::lib::string::basic_string;
use crate::lib::type_traits::integral_constant;
use crate::lib::utility::{PairGenericCallable, PairStringBasicStringConstJsonValue};
use crate::lib::vector::{VectorDeclarationPtrAllocator, VectorStringAllocator};
use crate::src::torque::ast::{
    Annotation, BitFieldDeclaration, ClassFieldExpression, ConditionalAnnotation, Declaration, EnumDescription,
    EnumDescriptionEntry, Expression, GenericParameter, Identifier, LabelAndTypes, NameAndExpression,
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
    TypeAlias, TypeConstraint, Value,
};
use crate::src::torque::earley_parser::{Item, MatchedInput, ParseResult, Symbol};
use crate::src::torque::global_context::KytheInlineMetadata;
use crate::src::torque::implementation_visitor::{Binding, LocalLabel};
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{SourceId, SourcePosition};
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{
    AggregateType, BitField, BuiltinPointerType, ClassType, Field, LabelDeclaration, ObjectSlotKind, Signature, Type,
    TypeChecker, VisitResult,
};
use crate::src::torque::utils::TorqueMessage;

impl SplitBufferSizeLayoutStringPairAllocatorJsonValue_2 {
    /// Relocates the objects in the range `[__first, __first + __n)` to the front of the buffer, then
    /// swaps `__first`, `__n`, and `__capacity` with `__begin_`, `__size_`, and `__capacity_`,
    /// respectively.
    ///
    /// Precondition: `__front_spare() == __n`.
    /// Exceptions: This function has a strong exception guarantee.
    #[inline]
    pub unsafe fn __relocate_string_pair___split_buffer(
        this: *mut Self,
        __first: *mut *mut PairStringBasicStringConstJsonValue,
        __n: *mut usize,
        __capacity: *mut usize,
    ) {
        let new_begin = (*this).__begin.offset((*__n as isize).wrapping_neg());
        let last = (*__first).add(*__n);
        __uninitialized_allocator_relocate_string(
            &raw mut (*this).__front_cap as *mut allocator<PairStringBasicStringConstJsonValue>,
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

impl SplitBufferSizeLayoutInstruction {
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

impl rt::Destroy for SplitBufferConstructTransactionJsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionJsonObject) {
        SplitBufferConstructTransactionJsonObject::destroy::<SplitBufferSizeLayoutJsonObject>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTypePtrAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTypePtrAllocator) {
        SplitBufferConstructTransactionTypePtrAllocator::destroy::<SplitBufferSizeLayoutTypePtrAllocator>(this)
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
        SplitBufferConstructTransactionDeclaration::destroy::<SplitBufferSizeLayoutDeclarationPtrAllocator>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDefinitionLocation) {
        SplitBufferConstructTransactionDefinitionLocation::destroy::<SplitBufferSizeLayoutDefinitionLocation>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionField {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionField) {
        SplitBufferConstructTransactionField::destroy::<SplitBufferSizeLayoutField>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionIdentifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionIdentifier) {
        SplitBufferConstructTransactionIdentifier::destroy::<SplitBufferSizeLayoutIdentifier_2>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionInstructionAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionInstructionAllocator) {
        SplitBufferConstructTransactionInstructionAllocator::destroy::<SplitBufferSizeLayoutInstruction>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSourcePosition) {
        SplitBufferConstructTransactionSourcePosition::destroy::<SplitBufferSizeLayoutSourcePositionAllocator>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTypeChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTypeChecker) {
        SplitBufferConstructTransactionTypeChecker::destroy::<SplitBufferSizeLayoutTypeChecker>(this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionVisitResult) {
        SplitBufferConstructTransactionVisitResult::destroy::<SplitBufferSizeLayoutVisitResult>(this)
    }
}

impl __split_buffer<VectorStringAllocator> {
    #[inline]
    pub unsafe fn clear_string_vector(this: *mut Self) {
        Self::__destruct_at_end_string_vector(
            this,
            SplitBufferSizeLayoutStringVectorAllocator::begin(this as *mut SplitBufferSizeLayoutStringVectorAllocator),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_string_vector(this: *mut Self, __new_last: *mut VectorStringAllocator) {
        Self::__destruct_at_end_with_false_type_string_vector(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_string_vector(
        this: *mut Self,
        __new_last: *mut VectorStringAllocator,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut VectorStringAllocator =
            SplitBufferSizeLayoutStringVectorAllocator::end(this as *mut SplitBufferSizeLayoutStringVectorAllocator);
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<VectorStringAllocator>>::destroy_string_vector(
                *SplitBufferSizeLayoutStringVectorAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutStringVectorAllocator,
                ),
                end,
            );
        }
        SplitBufferSizeLayoutStringVectorAllocator::__set_sentinel(
            this as *mut SplitBufferSizeLayoutStringVectorAllocator,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_string_vector(this: *mut Self) {
        Self::clear_string_vector(this);
        if !SplitBufferSizeLayoutStringVectorAllocator::__front_cap(
            this as *mut SplitBufferSizeLayoutStringVectorAllocator,
        )
        .is_null()
        {
            allocator_traits::<allocator<VectorStringAllocator>>::deallocate_allocator_ref(
                SplitBufferSizeLayoutStringVectorAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutStringVectorAllocator,
                ),
                SplitBufferSizeLayoutStringVectorAllocator::__front_cap(
                    this as *mut SplitBufferSizeLayoutStringVectorAllocator,
                ),
                SplitBufferSizeLayoutStringVectorAllocator::capacity(
                    this as *const SplitBufferSizeLayoutStringVectorAllocator,
                ),
            );
        }
    }
}

impl __split_buffer<VectorDeclarationPtrAllocator> {
    #[inline]
    pub unsafe fn clear_declaration(this: *mut Self) {
        Self::__destruct_at_end_declaration(
            this,
            SplitBufferSizeLayoutDeclarationPtrVectorAllocator::begin(
                this as *mut SplitBufferSizeLayoutDeclarationPtrVectorAllocator,
            ),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_declaration(this: *mut Self, __new_last: *mut VectorDeclarationPtrAllocator) {
        Self::__destruct_at_end_with_false_type_declaration(this, __new_last, rt::zeroed!(integral_constant<bool>));
    }

    #[inline]
    pub unsafe fn __destruct_at_end_with_false_type_declaration(
        this: *mut Self,
        __new_last: *mut VectorDeclarationPtrAllocator,
        p2: integral_constant<bool>,
    ) {
        let mut end: *mut VectorDeclarationPtrAllocator = SplitBufferSizeLayoutDeclarationPtrVectorAllocator::end(
            this as *mut SplitBufferSizeLayoutDeclarationPtrVectorAllocator,
        );
        // Updating begin at every iteration is unnecessary because destruction can't throw.
        while __new_last != end {
            end = end.sub(1);
            allocator_traits::<allocator<VectorDeclarationPtrAllocator>>::destroy_declaration(
                *SplitBufferSizeLayoutDeclarationPtrVectorAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutDeclarationPtrVectorAllocator,
                ),
                end,
            );
        }
        SplitBufferSizeLayoutDeclarationPtrVectorAllocator::__set_sentinel(
            this as *mut SplitBufferSizeLayoutDeclarationPtrVectorAllocator,
            end,
        );
    }

    #[inline]
    pub unsafe fn destroy_declaration(this: *mut Self) {
        Self::clear_declaration(this);
        if !SplitBufferSizeLayoutDeclarationPtrVectorAllocator::__front_cap(
            this as *mut SplitBufferSizeLayoutDeclarationPtrVectorAllocator,
        )
        .is_null()
        {
            allocator_traits::<allocator<VectorDeclarationPtrAllocator>>::deallocate_allocator_ref(
                SplitBufferSizeLayoutDeclarationPtrVectorAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutDeclarationPtrVectorAllocator,
                ),
                SplitBufferSizeLayoutDeclarationPtrVectorAllocator::__front_cap(
                    this as *mut SplitBufferSizeLayoutDeclarationPtrVectorAllocator,
                ),
                SplitBufferSizeLayoutDeclarationPtrVectorAllocator::capacity(
                    this as *const SplitBufferSizeLayoutDeclarationPtrVectorAllocator,
                ),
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
///
impl rt::Destroy for __split_buffer<*const MapJsonValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*const MapJsonValue>) {
        __split_buffer::<*const MapJsonValue>::destroy_3(this)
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

impl rt::Destroy for __split_buffer<PairStringBasicStringConstJsonValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairStringBasicStringConstJsonValue>) {
        __split_buffer::<PairStringBasicStringConstJsonValue>::destroy_7(this)
    }
}

impl rt::Destroy for __split_buffer<PairGenericCallable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<PairGenericCallable>) {
        __split_buffer::<PairGenericCallable>::destroy_8(this)
    }
}

impl rt::Destroy for SplitBufferSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferSourcePosition) { SplitBufferSourcePosition::destroy_3(this) }
}

impl rt::Destroy for SplitBufferTorqueMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferTorqueMacro) { SplitBufferTorqueMacro::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<UniquePtrInstanceTypeTree> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrInstanceTypeTree>) {
        __split_buffer::<UniquePtrInstanceTypeTree>::destroy_14(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrAggregateType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrAggregateType>) {
        __split_buffer::<UniquePtrAggregateType>::destroy_8(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrAstNode> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrAstNode>) {
        __split_buffer::<UniquePtrAstNode>::destroy_8(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrLocalLabel> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrLocalLabel>) {
        let _hidden = rt::hide_thrown();
        __split_buffer::<UniquePtrLocalLabel>::destroy_14(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrLocalValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrLocalValue>) {
        let _hidden = rt::hide_thrown();
        __split_buffer::<UniquePtrLocalValue>::destroy_14(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrBitFieldStructType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrBitFieldStructType>) {
        __split_buffer::<UniquePtrBitFieldStructType>::destroy_8(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrDeclarable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrDeclarable>) {
        __split_buffer::<UniquePtrDeclarable>::destroy_8(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrNamespace> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrNamespace>) {
        __split_buffer::<UniquePtrNamespace>::destroy_8(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrRule> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrRule>) { __split_buffer::<UniquePtrRule>::destroy_14(this) }
}

impl rt::Destroy for __split_buffer<UniquePtrSymbol> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrSymbol>) {
        __split_buffer::<UniquePtrSymbol>::destroy_14(this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrType>) { __split_buffer::<UniquePtrType>::destroy_8(this) }
}

impl rt::Destroy for __split_buffer<VectorStringAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VectorStringAllocator>) {
        __split_buffer::<VectorStringAllocator>::destroy_string_vector(this)
    }
}

impl rt::Destroy for __split_buffer<VectorDeclarationPtrAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VectorDeclarationPtrAllocator>) {
        __split_buffer::<VectorDeclarationPtrAllocator>::destroy_declaration(this)
    }
}

impl rt::Destroy for __split_buffer<Annotation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Annotation>) { __split_buffer::<Annotation>::destroy_8(this) }
}

impl rt::Destroy for __split_buffer<*mut Binding<LocalLabel>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Binding<LocalLabel>>) {
        __split_buffer::<*mut Binding<LocalLabel>>::destroy_3(this)
    }
}

impl rt::Destroy for __split_buffer<BitField> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BitField>) { __split_buffer::<BitField>::destroy_8(this) }
}

impl rt::Destroy for __split_buffer<BitFieldDeclaration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BitFieldDeclaration>) {
        __split_buffer::<BitFieldDeclaration>::destroy_3(this)
    }
}

impl rt::Destroy for SplitBufferPtrAllocator<*mut *mut Block> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferPtrAllocator<*mut *mut Block>) {
        SplitBufferPtrAllocator::<*mut *mut Block>::destroy_2(this)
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
        __split_buffer::<ClassFieldExpression>::destroy_8(this)
    }
}

impl rt::Destroy for __split_buffer<ConditionalAnnotation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ConditionalAnnotation>) {
        __split_buffer::<ConditionalAnnotation>::destroy_8(this)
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
    unsafe fn destroy(this: *mut __split_buffer<EnumDescription>) { __split_buffer::<EnumDescription>::destroy_8(this) }
}

impl rt::Destroy for __split_buffer<EnumDescriptionEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EnumDescriptionEntry>) {
        __split_buffer::<EnumDescriptionEntry>::destroy_8(this)
    }
}

impl rt::Destroy for __split_buffer<EnumEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EnumEntry>) { __split_buffer::<EnumEntry>::destroy_8(this) }
}

impl rt::Destroy for __split_buffer<*mut Expression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Expression>) { __split_buffer::<*mut Expression>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<Field> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Field>) { __split_buffer::<Field>::destroy_8(this) }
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
        __split_buffer::<KytheInlineMetadata>::destroy_8(this)
    }
}

impl rt::Destroy for __split_buffer<*mut Identifier> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut Identifier>) { __split_buffer::<*mut Identifier>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<Instruction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Instruction>) { __split_buffer::<Instruction>::destroy_8(this) }
}

impl rt::Destroy for __split_buffer<Item> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Item>) { __split_buffer::<Item>::destroy_3(this) }
}

impl rt::Destroy for __split_buffer<LabelAndTypes> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LabelAndTypes>) { __split_buffer::<LabelAndTypes>::destroy_8(this) }
}

impl rt::Destroy for __split_buffer<LabelDeclaration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LabelDeclaration>) {
        __split_buffer::<LabelDeclaration>::destroy_8(this)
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
    unsafe fn destroy(this: *mut __split_buffer<ParseResult>) { __split_buffer::<ParseResult>::destroy_8(this) }
}

impl rt::Destroy for __split_buffer<*mut RuntimeFunction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<*mut RuntimeFunction>) {
        __split_buffer::<*mut RuntimeFunction>::destroy_3(this)
    }
}

impl rt::Destroy for __split_buffer<Signature> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Signature>) { __split_buffer::<Signature>::destroy_8(this) }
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
    unsafe fn destroy(this: *mut __split_buffer<TorqueMessage>) { __split_buffer::<TorqueMessage>::destroy_8(this) }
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
    unsafe fn destroy(this: *mut __split_buffer<TypeChecker>) { __split_buffer::<TypeChecker>::destroy_8(this) }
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
    unsafe fn destroy(this: *mut __split_buffer<VisitResult>) { __split_buffer::<VisitResult>::destroy_8(this) }
}

impl rt::Destroy for __split_buffer<FunctionParameter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FunctionParameter>) {
        __split_buffer::<FunctionParameter>::destroy_8(this)
    }
}

impl rt::Destroy for __split_buffer<JsonValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<JsonValue>) { __split_buffer::<JsonValue>::destroy_8(this) }
}

impl __split_buffer<basic_string<i8>> {
    ///  Default constructs __n objects starting at `end()`
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __construct_at_end_string(this: *mut Self, __n: usize) {
        rt::scoped!(
            SplitBufferConstructTransactionStringAllocator,
            tx = SplitBufferConstructTransactionStringAllocator::new(
                this,
                SplitBufferSizeLayoutStringAllocator::end(this as *mut SplitBufferSizeLayoutStringAllocator),
                __n
            )
        );
        while tx.__pos != tx.__end {
            AllocatorTraitsStringBasicString::construct_i8(
                *SplitBufferSizeLayoutStringAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutStringAllocator,
                ),
                tx.__pos,
            );
            tx.__pos = tx.__pos.add(1);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_ptr_string(
        this: *mut Self,
        __first: move_iterator<*mut basic_string<i8>>,
        __last: move_iterator<*mut basic_string<i8>>,
    ) {
        Self::__construct_at_end_with_size_string_ptr_move_iterator(
            this,
            __first,
            distance::<move_iterator<*mut basic_string<i8>>>(__first, __last) as usize,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_string_ptr_move_iterator(
        this: *mut Self,
        mut __first: move_iterator<*mut basic_string<i8>>,
        __n: usize,
    ) {
        rt::scoped!(
            SplitBufferConstructTransactionStringAllocator,
            tx = SplitBufferConstructTransactionStringAllocator::new(
                this,
                SplitBufferSizeLayoutStringAllocator::end(this as *mut SplitBufferSizeLayoutStringAllocator),
                __n
            )
        );
        while tx.__pos != tx.__end {
            AllocatorTraitsStringBasicString::construct_allocator_ref_10::<basic_string<i8>, *mut basic_string<i8>>(
                *SplitBufferSizeLayoutStringAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutStringAllocator,
                ),
                tx.__pos,
                move_iterator::<*mut basic_string<i8>>::deref(&raw const __first),
            );
            tx.__pos = tx.__pos.add(1);
            move_iterator::<*mut basic_string<i8>>::inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_with_size_string_ptr___wrap_iter_reverse_iterator(
        this: *mut Self,
        mut __first: ReverseIteratorString_2,
        __n: usize,
    ) {
        rt::scoped!(
            SplitBufferConstructTransactionStringAllocator,
            tx = SplitBufferConstructTransactionStringAllocator::new(
                this,
                SplitBufferSizeLayoutStringAllocator::end(this as *mut SplitBufferSizeLayoutStringAllocator),
                __n
            )
        );
        while tx.__pos != tx.__end {
            AllocatorTraitsStringBasicString::construct_ref_7(
                *SplitBufferSizeLayoutStringAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutStringAllocator,
                ),
                tx.__pos,
                __first.deref_4(),
            );
            tx.__pos = tx.__pos.add(1);
            ReverseIteratorString_2::inc(&raw mut __first);
        }
    }

    #[inline]
    pub unsafe fn emplace_back_string(this: *mut Self, __args: *mut basic_string<i8>) {
        let mut end: *mut basic_string<i8> =
            SplitBufferSizeLayoutStringAllocator::end(this as *mut SplitBufferSizeLayoutStringAllocator);
        if SplitBufferSizeLayoutStringAllocator::__back_spare(this as *const SplitBufferSizeLayoutStringAllocator) == 0
        {
            if SplitBufferSizeLayoutStringAllocator::__front_spare(this as *const SplitBufferSizeLayoutStringAllocator)
                > 0
            {
                let mut d = SplitBufferSizeLayoutStringAllocator::__front_spare(
                    this as *const SplitBufferSizeLayoutStringAllocator,
                ) as isize;
                d = d.wrapping_add(1) / 2;
                end = move_(
                    SplitBufferSizeLayoutStringAllocator::begin(this as *mut SplitBufferSizeLayoutStringAllocator),
                    end,
                    SplitBufferSizeLayoutStringAllocator::begin(this as *mut SplitBufferSizeLayoutStringAllocator)
                        .offset(d.wrapping_neg()),
                );
                SplitBufferSizeLayoutStringAllocator::__set_valid_range(
                    this as *mut SplitBufferSizeLayoutStringAllocator,
                    SplitBufferSizeLayoutStringAllocator::begin(this as *mut SplitBufferSizeLayoutStringAllocator)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(SplitBufferSizeLayoutStringAllocator::capacity(
                        this as *const SplitBufferSizeLayoutStringAllocator,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::construct_usize_2(
                    t,
                    c,
                    c / 4,
                    *SplitBufferSizeLayoutStringAllocator::__get_allocator(
                        this as *mut SplitBufferSizeLayoutStringAllocator,
                    ),
                );
                let _t = rt::guard(t);
                Self::__construct_at_end_ptr_string(
                    t,
                    move_iterator::<*mut basic_string<i8>>::new(SplitBufferSizeLayoutStringAllocator::begin(
                        this as *mut SplitBufferSizeLayoutStringAllocator,
                    )),
                    move_iterator::<*mut basic_string<i8>>::new(end),
                );
                SplitBufferSizeLayoutStringAllocator::__swap_without_allocator(
                    this as *mut SplitBufferSizeLayoutStringAllocator,
                    t as *mut SplitBufferSizeLayoutStringAllocator,
                );
            }
        }
        AllocatorTraitsStringBasicString::construct_allocator_ref_10::<basic_string<i8>, *mut basic_string<i8>>(
            *SplitBufferSizeLayoutStringAllocator::__get_allocator(this as *mut SplitBufferSizeLayoutStringAllocator),
            end,
            __args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutStringAllocator::__set_sentinel(this as *mut SplitBufferSizeLayoutStringAllocator, end);
    }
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
                SplitBufferSizeLayoutSourcePositionAllocator::end(
                    this as *mut SplitBufferSizeLayoutSourcePositionAllocator
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<SourcePosition>>::construct_allocator_ref_13(
                *SplitBufferSizeLayoutSourcePositionAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutSourcePositionAllocator,
                ),
                tx.__pos,
                __x,
            );
            tx.__pos = tx.__pos.add(1);
        }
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
                SplitBufferSizeLayoutDeclarationPtrAllocator::end(
                    this as *mut SplitBufferSizeLayoutDeclarationPtrAllocator
                ),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<*mut Declaration>>::construct_allocator_ref_8::<*mut Declaration>(
                *SplitBufferSizeLayoutDeclarationPtrAllocator::__get_allocator(
                    this as *mut SplitBufferSizeLayoutDeclarationPtrAllocator,
                ),
                tx.__pos,
                *__first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*mut *mut Declaration>::inc_2(&raw mut __first);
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
                SplitBufferSizeLayoutField::end(this as *mut SplitBufferSizeLayoutField),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<Field>>::construct_allocator_ref_10::<Field, *const Field>(
                *SplitBufferSizeLayoutField::__get_allocator(this as *mut SplitBufferSizeLayoutField),
                tx.__pos,
                __first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*const Field>::inc(&raw mut __first);
        }
    }
}

impl __split_buffer<Instruction> {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_instruction(
        this: *mut Self,
        mut __first: __wrap_iter<*mut Instruction>,
        __n: usize,
    ) {
        rt::scoped!(
            SplitBufferConstructTransactionInstructionAllocator,
            tx = SplitBufferConstructTransactionInstructionAllocator::new(
                this,
                SplitBufferSizeLayoutInstruction::end(this as *mut SplitBufferSizeLayoutInstruction),
                __n
            )
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<Instruction>>::construct_instruction(
                *SplitBufferSizeLayoutInstruction::__get_allocator(this as *mut SplitBufferSizeLayoutInstruction),
                tx.__pos,
                __first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __wrap_iter::<*mut Instruction>::inc_2(&raw mut __first);
        }
    }
}

impl SplitBufferUsizeAllocator {
    #[inline]
    pub unsafe fn construct(this: *mut Self, mut __cap: usize, __start: usize, __a: allocator<usize>) {
        *(this as *mut __split_buffer_size_layout<Self, usize>) = __split_buffer_size_layout::<Self, usize>::new(__a);
        if __cap > 0 {
            let allocation: __allocation_result<*mut usize> = __allocate_at_least_ref_allocator_2::<usize>(
                __split_buffer_size_layout::<Self, usize>::__get_allocator(
                    this as *mut __split_buffer_size_layout<Self, usize>,
                ),
                __cap,
            );
            __split_buffer_size_layout::<Self, usize>::__set_data(
                this as *mut __split_buffer_size_layout<Self, usize>,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut usize = __split_buffer_size_layout::<Self, usize>::__front_cap(
            this as *mut __split_buffer_size_layout<Self, usize>,
        )
        .add(__start);
        __split_buffer_size_layout::<Self, usize>::__set_valid_range(
            this as *mut __split_buffer_size_layout<Self, usize>,
            begin,
            begin,
        );
        __split_buffer_size_layout::<Self, usize>::__set_capacity(
            this as *mut __split_buffer_size_layout<Self, usize>,
            __cap,
        );
    }
}

impl __split_buffer<ObjectSlotKind> {
    #[inline]
    pub unsafe fn construct_object_slot_kind(
        this: *mut Self,
        mut __cap: usize,
        __start: usize,
        __a: allocator<ObjectSlotKind>,
    ) {
        *(this as *mut SplitBufferSizeLayoutObjectSlotKind) = SplitBufferSizeLayoutObjectSlotKind::new(__a);
        if __cap > 0 {
            let allocation: __allocation_result<*mut ObjectSlotKind> = __allocate_at_least(
                SplitBufferSizeLayoutObjectSlotKind::__get_allocator(this as *mut SplitBufferSizeLayoutObjectSlotKind),
                __cap,
            );
            SplitBufferSizeLayoutObjectSlotKind::__set_data(
                this as *mut SplitBufferSizeLayoutObjectSlotKind,
                allocation.ptr,
            );
            __cap = allocation.count;
        }
        let begin: *mut ObjectSlotKind =
            SplitBufferSizeLayoutObjectSlotKind::__front_cap(this as *mut SplitBufferSizeLayoutObjectSlotKind)
                .add(__start);
        SplitBufferSizeLayoutObjectSlotKind::__set_valid_range(
            this as *mut SplitBufferSizeLayoutObjectSlotKind,
            begin,
            begin,
        );
        SplitBufferSizeLayoutObjectSlotKind::__set_capacity(this as *mut SplitBufferSizeLayoutObjectSlotKind, __cap);
    }
}

impl __split_buffer<*const MapJsonValue> {
    #[inline]
    pub unsafe fn emplace_back_json_object(this: *mut Self, __args: *const *const MapJsonValue) {
        let mut end: *mut *const MapJsonValue =
            SplitBufferSizeLayoutJsonObject::end(this as *mut SplitBufferSizeLayoutJsonObject);
        if SplitBufferSizeLayoutJsonObject::__back_spare(this as *const SplitBufferSizeLayoutJsonObject) == 0 {
            if SplitBufferSizeLayoutJsonObject::__front_spare(this as *const SplitBufferSizeLayoutJsonObject) > 0 {
                let mut d =
                    SplitBufferSizeLayoutJsonObject::__front_spare(this as *const SplitBufferSizeLayoutJsonObject)
                        as isize;
                d = d.wrapping_add(1) / 2;
                end = move_ptr_ptr::<*const MapJsonValue>(
                    SplitBufferSizeLayoutJsonObject::begin(this as *mut SplitBufferSizeLayoutJsonObject),
                    end,
                    SplitBufferSizeLayoutJsonObject::begin(this as *mut SplitBufferSizeLayoutJsonObject)
                        .offset(d.wrapping_neg()),
                );
                SplitBufferSizeLayoutJsonObject::__set_valid_range(
                    this as *mut SplitBufferSizeLayoutJsonObject,
                    SplitBufferSizeLayoutJsonObject::begin(this as *mut SplitBufferSizeLayoutJsonObject)
                        .offset(d.wrapping_neg()),
                    end,
                );
            } else {
                let c: usize = 2usize
                    .wrapping_mul(SplitBufferSizeLayoutJsonObject::capacity(
                        this as *const SplitBufferSizeLayoutJsonObject,
                    ))
                    .max(1);
                rt::local!(t, Self);
                Self::construct_usize_2(
                    t,
                    c,
                    c / 4,
                    *SplitBufferSizeLayoutJsonObject::__get_allocator(this as *mut SplitBufferSizeLayoutJsonObject),
                );
                let _t = rt::guard(t);
                Self::__construct_at_end_ptr_ptr_ptr_move_iterator(
                    t,
                    move_iterator::<*mut *const MapJsonValue>::new(SplitBufferSizeLayoutJsonObject::begin(
                        this as *mut SplitBufferSizeLayoutJsonObject,
                    )),
                    move_iterator::<*mut *const MapJsonValue>::new(end),
                );
                SplitBufferSizeLayoutJsonObject::__swap_without_allocator(
                    this as *mut SplitBufferSizeLayoutJsonObject,
                    t as *mut SplitBufferSizeLayoutJsonObject,
                );
            }
        }
        allocator_traits::<allocator<*const MapJsonValue>>::construct_allocator_ref_8::<*const MapJsonValue>(
            *SplitBufferSizeLayoutJsonObject::__get_allocator(this as *mut SplitBufferSizeLayoutJsonObject),
            end,
            *__args,
        );
        end = end.add(1);
        SplitBufferSizeLayoutJsonObject::__set_sentinel(this as *mut SplitBufferSizeLayoutJsonObject, end);
    }
}
