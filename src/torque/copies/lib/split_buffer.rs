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

use crate::lib::iterator::{__wrap_iter, move_iterator, reverse_iterator};
use crate::lib::map::JsonObject;
use crate::lib::memory::{
    UniquePtrLocalLabel, UniquePtrLocalValue, __allocate_at_least_mut_allocator, __allocation_result, allocator,
    allocator_traits, default_delete, unique_ptr,
};
use crate::lib::optional::optional_2;
use crate::lib::split_buffer::{
    SplitBufferAllocator, SplitBufferConstructTransactionBlock, SplitBufferConstructTransactionDeclaration,
    SplitBufferConstructTransactionDefinitionLocation, SplitBufferConstructTransactionField,
    SplitBufferConstructTransactionIdentifier, SplitBufferConstructTransactionInstructionAllocator,
    SplitBufferConstructTransactionJsonObject, SplitBufferConstructTransactionSourcePosition,
    SplitBufferConstructTransactionStringAllocator, SplitBufferConstructTransactionTypeChecker,
    SplitBufferConstructTransactionTypePtr, SplitBufferConstructTransactionVisitResult, SplitBufferUsize,
    __split_buffer, __split_buffer_size_layout,
};
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::torque::ast::{
    Annotation, AstNode, BitFieldDeclaration, ClassFieldExpression, ConditionalAnnotation, Declaration,
    EnumDescription, EnumDescriptionEntry, Expression, GenericParameter, Identifier, LabelAndTypes, NameAndExpression,
    NameAndTypeExpression, Statement, StructFieldExpression, TryHandler, TypeExpression, TypeswitchCase,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::algorithm::move_;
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
use rt::{Place as _, Ptr, Text as _};

impl rt::Destroy for SplitBufferConstructTransactionJsonObject {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionJsonObject) {
        SplitBufferConstructTransactionJsonObject::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTypePtr {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTypePtr) {
        SplitBufferConstructTransactionTypePtr::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionBlock) {
        SplitBufferConstructTransactionBlock::destroy_2(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDeclaration) {
        SplitBufferConstructTransactionDeclaration::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionDefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionDefinitionLocation) {
        SplitBufferConstructTransactionDefinitionLocation::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionField {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionField) {
        SplitBufferConstructTransactionField::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionIdentifier {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionIdentifier) {
        SplitBufferConstructTransactionIdentifier::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionInstructionAllocator {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionInstructionAllocator) {
        SplitBufferConstructTransactionInstructionAllocator::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionSourcePosition) {
        SplitBufferConstructTransactionSourcePosition::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionTypeChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionTypeChecker) {
        SplitBufferConstructTransactionTypeChecker::destroy(&*this)
    }
}

impl rt::Destroy for SplitBufferConstructTransactionVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferConstructTransactionVisitResult) {
        SplitBufferConstructTransactionVisitResult::destroy(&*this)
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
impl rt::Destroy for __split_buffer<Ptr<JsonObject>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<JsonObject>>) {
        __split_buffer::<Ptr<JsonObject>>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<AggregateType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<AggregateType>>) {
        __split_buffer::<Ptr<AggregateType>>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<BuiltinPointerType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<BuiltinPointerType>>) {
        __split_buffer::<Ptr<BuiltinPointerType>>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<ClassType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<ClassType>>) { __split_buffer::<Ptr<ClassType>>::destroy_3(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<ExternMacro>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<ExternMacro>>) {
        __split_buffer::<Ptr<ExternMacro>>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Item>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Item>>) { __split_buffer::<Ptr<Item>>::destroy_3(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<Type>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Type>>) { __split_buffer::<Ptr<Type>>::destroy_3(&*this) }
}

impl rt::Destroy for __split_buffer<optional_2<Ptr<Type>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<optional_2<Ptr<Type>>>) {
        __split_buffer::<optional_2<Ptr<Type>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<string, JsonValue>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<string, JsonValue>>) {
        __split_buffer::<pair<string, JsonValue>>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<Ptr<GenericCallable>, string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<Ptr<GenericCallable>, string>>) {
        __split_buffer::<pair<Ptr<GenericCallable>, string>>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<SourcePosition, SourcePosition>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<SourcePosition, SourcePosition>>) {
        __split_buffer::<pair<SourcePosition, SourcePosition>>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<pair<Ptr<TorqueMacro>, SourceId>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<pair<Ptr<TorqueMacro>, SourceId>>) {
        __split_buffer::<pair<Ptr<TorqueMacro>, SourceId>>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>) {
        __split_buffer::<unique_ptr<InstanceTypeTree, default_delete<InstanceTypeTree>>>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<AggregateType, default_delete<AggregateType>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<AggregateType, default_delete<AggregateType>>>) {
        __split_buffer::<unique_ptr<AggregateType, default_delete<AggregateType>>>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<AstNode, default_delete<AstNode>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<AstNode, default_delete<AstNode>>>) {
        __split_buffer::<unique_ptr<AstNode, default_delete<AstNode>>>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrLocalLabel> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrLocalLabel>) {
        let _hidden = rt::hide_thrown();
        __split_buffer::<UniquePtrLocalLabel>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<UniquePtrLocalValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<UniquePtrLocalValue>) {
        let _hidden = rt::hide_thrown();
        __split_buffer::<UniquePtrLocalValue>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<BitFieldStructType, default_delete<BitFieldStructType>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<BitFieldStructType, default_delete<BitFieldStructType>>>) {
        __split_buffer::<unique_ptr<BitFieldStructType, default_delete<BitFieldStructType>>>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Declarable, default_delete<Declarable>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Declarable, default_delete<Declarable>>>) {
        __split_buffer::<unique_ptr<Declarable, default_delete<Declarable>>>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Namespace, default_delete<Namespace>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Namespace, default_delete<Namespace>>>) {
        __split_buffer::<unique_ptr<Namespace, default_delete<Namespace>>>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Rule, default_delete<Rule>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Rule, default_delete<Rule>>>) {
        __split_buffer::<unique_ptr<Rule, default_delete<Rule>>>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Symbol, default_delete<Symbol>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Symbol, default_delete<Symbol>>>) {
        __split_buffer::<unique_ptr<Symbol, default_delete<Symbol>>>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<unique_ptr<Type, default_delete<Type>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<unique_ptr<Type, default_delete<Type>>>) {
        __split_buffer::<unique_ptr<Type, default_delete<Type>>>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<vector<string, allocator<string>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<vector<string, allocator<string>>>) {
        __split_buffer::<vector<string, allocator<string>>>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>) {
        __split_buffer::<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<Annotation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Annotation>) { __split_buffer::<Annotation>::destroy_4(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<Binding<LocalLabel>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Binding<LocalLabel>>>) {
        __split_buffer::<Ptr<Binding<LocalLabel>>>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<BitField> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BitField>) { __split_buffer::<BitField>::destroy_4(&*this) }
}

impl rt::Destroy for __split_buffer<BitFieldDeclaration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<BitFieldDeclaration>) {
        __split_buffer::<BitFieldDeclaration>::destroy_3(&*this)
    }
}

impl rt::Destroy for SplitBufferAllocator<Ptr<Ptr<Block>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut SplitBufferAllocator<Ptr<Ptr<Block>>>) {
        SplitBufferAllocator::<Ptr<Ptr<Block>>>::destroy_2(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Block>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Block>>) { __split_buffer::<Ptr<Block>>::destroy_3(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<Builtin>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Builtin>>) { __split_buffer::<Ptr<Builtin>>::destroy_3(&*this) }
}

impl rt::Destroy for __split_buffer<ClassFieldExpression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ClassFieldExpression>) {
        __split_buffer::<ClassFieldExpression>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<ConditionalAnnotation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ConditionalAnnotation>) {
        __split_buffer::<ConditionalAnnotation>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Declarable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Declarable>>) {
        __split_buffer::<Ptr<Declarable>>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Declaration>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Declaration>>) {
        __split_buffer::<Ptr<Declaration>>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<DefinitionLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<DefinitionLocation>) {
        __split_buffer::<DefinitionLocation>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<EnumDescription> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EnumDescription>) {
        __split_buffer::<EnumDescription>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<EnumDescriptionEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EnumDescriptionEntry>) {
        __split_buffer::<EnumDescriptionEntry>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<EnumEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<EnumEntry>) { __split_buffer::<EnumEntry>::destroy_4(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<Expression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Expression>>) {
        __split_buffer::<Ptr<Expression>>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<Field> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Field>) { __split_buffer::<Field>::destroy_4(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<GenericCallable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<GenericCallable>>) {
        __split_buffer::<Ptr<GenericCallable>>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<GenericParameter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<GenericParameter>) {
        __split_buffer::<GenericParameter>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<GenericType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<GenericType>>) {
        __split_buffer::<Ptr<GenericType>>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<KytheInlineMetadata> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<KytheInlineMetadata>) {
        __split_buffer::<KytheInlineMetadata>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Identifier>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Identifier>>) {
        __split_buffer::<Ptr<Identifier>>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<Instruction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Instruction>) { __split_buffer::<Instruction>::destroy_4(&*this) }
}

impl rt::Destroy for __split_buffer<Item> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Item>) { __split_buffer::<Item>::destroy_3(&*this) }
}

impl rt::Destroy for __split_buffer<LabelAndTypes> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LabelAndTypes>) { __split_buffer::<LabelAndTypes>::destroy_4(&*this) }
}

impl rt::Destroy for __split_buffer<LabelDeclaration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<LabelDeclaration>) {
        __split_buffer::<LabelDeclaration>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Macro>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Macro>>) { __split_buffer::<Ptr<Macro>>::destroy_3(&*this) }
}

impl rt::Destroy for __split_buffer<MatchedInput> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<MatchedInput>) { __split_buffer::<MatchedInput>::destroy_3(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<Method>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Method>>) { __split_buffer::<Ptr<Method>>::destroy_3(&*this) }
}

impl rt::Destroy for __split_buffer<NameAndExpression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<NameAndExpression>) {
        __split_buffer::<NameAndExpression>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<NameAndTypeExpression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<NameAndTypeExpression>) {
        __split_buffer::<NameAndTypeExpression>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Namespace>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Namespace>>) { __split_buffer::<Ptr<Namespace>>::destroy_3(&*this) }
}

impl rt::Destroy for __split_buffer<ObjectSlotKind> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ObjectSlotKind>) { __split_buffer::<ObjectSlotKind>::destroy_3(&*this) }
}

impl rt::Destroy for __split_buffer<ParseResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<ParseResult>) { __split_buffer::<ParseResult>::destroy_4(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<RuntimeFunction>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<RuntimeFunction>>) {
        __split_buffer::<Ptr<RuntimeFunction>>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<Signature> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Signature>) { __split_buffer::<Signature>::destroy_4(&*this) }
}

impl rt::Destroy for __split_buffer<SourceId> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SourceId>) { __split_buffer::<SourceId>::destroy_3(&*this) }
}

impl rt::Destroy for __split_buffer<SourcePosition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<SourcePosition>) { __split_buffer::<SourcePosition>::destroy_3(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<Statement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Statement>>) { __split_buffer::<Ptr<Statement>>::destroy_3(&*this) }
}

impl rt::Destroy for __split_buffer<StructFieldExpression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<StructFieldExpression>) {
        __split_buffer::<StructFieldExpression>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<Symbol>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Symbol>>) { __split_buffer::<Ptr<Symbol>>::destroy_3(&*this) }
}

impl rt::Destroy for __split_buffer<TorqueMessage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TorqueMessage>) { __split_buffer::<TorqueMessage>::destroy_4(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<TryHandler>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<TryHandler>>) {
        __split_buffer::<Ptr<TryHandler>>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<Ptr<TypeAlias>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<TypeAlias>>) { __split_buffer::<Ptr<TypeAlias>>::destroy_3(&*this) }
}

impl rt::Destroy for __split_buffer<TypeChecker> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TypeChecker>) { __split_buffer::<TypeChecker>::destroy_4(&*this) }
}

impl rt::Destroy for __split_buffer<TypeConstraint> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TypeConstraint>) { __split_buffer::<TypeConstraint>::destroy_3(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<TypeExpression>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<TypeExpression>>) {
        __split_buffer::<Ptr<TypeExpression>>::destroy_3(&*this)
    }
}

impl rt::Destroy for __split_buffer<TypeswitchCase> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<TypeswitchCase>) { __split_buffer::<TypeswitchCase>::destroy_3(&*this) }
}

impl rt::Destroy for __split_buffer<Ptr<Value>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<Ptr<Value>>) { __split_buffer::<Ptr<Value>>::destroy_3(&*this) }
}

impl rt::Destroy for __split_buffer<VisitResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<VisitResult>) { __split_buffer::<VisitResult>::destroy_4(&*this) }
}

impl rt::Destroy for __split_buffer<FunctionParameter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<FunctionParameter>) {
        __split_buffer::<FunctionParameter>::destroy_4(&*this)
    }
}

impl rt::Destroy for __split_buffer<JsonValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __split_buffer<JsonValue>) { __split_buffer::<JsonValue>::destroy_4(&*this) }
}

impl __split_buffer<SourcePosition> {
    ///  Copy constructs __n objects starting at `end()` from __x
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == old size() + __n
    ///  Postcondition:  [i] == __x for all i in [size() - __n, __n)
    #[inline]
    pub unsafe fn __construct_at_end_with_value_source_position(&self, __n: usize, __x: Ptr<SourcePosition>) {
        rt::scoped!(
            SplitBufferConstructTransactionSourcePosition,
            tx = SplitBufferConstructTransactionSourcePosition::new(self.p(), self.end(), __n)
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<SourcePosition>>::construct_with_arg_2(*self.__get_allocator(), tx.__pos, __x);
            tx.__pos = tx.__pos.add(1);
        }
    }
}

impl __split_buffer<string> {
    #[inline]
    pub unsafe fn __construct_at_end_with_size_string(
        &self,
        __first: reverse_iterator<__wrap_iter<Ptr<string>>>,
        __n: usize,
    ) {
        rt::scoped!(
            SplitBufferConstructTransactionStringAllocator,
            tx = SplitBufferConstructTransactionStringAllocator::new(self.p(), self.end(), __n)
        );
        while tx.__pos != tx.__end {
            allocator_traits::<allocator<string>>::construct_with_arg_2::<_, Ptr<string>, _, Ptr<string>>(
                *self.__get_allocator(),
                tx.__pos,
                __first.deref(),
            );
            tx.__pos = tx.__pos.add(1);
            __first.inc();
        }
    }

    #[inline]
    pub unsafe fn emplace_back_string(&self, __args: Ptr<string>) {
        let mut end: Ptr<string> = self.end();
        if self.__back_spare() == 0 {
            if self.__front_spare() > 0 {
                let mut d = self.__front_spare() as isize;
                d = d.wrapping_add(1) / 2;
                end = move_(self.begin(), end, self.begin().offset(d.wrapping_neg()));
                self.__set_valid_range(self.begin().offset(d.wrapping_neg()), end);
            } else {
                let c: usize = 2usize.wrapping_mul(self.capacity()).max(1);
                rt::scoped!(Self, t = Self::new_2(c, c / 4, *self.__get_allocator()));
                t.__construct_at_end_ptr_move_iterator(
                    move_iterator::<Ptr<string>>::new(self.begin()),
                    move_iterator::new(end),
                );
                __split_buffer_size_layout::<__split_buffer<string>, string>::__swap_without_allocator(
                    self,
                    t.base.p(),
                );
            }
        }
        allocator_traits::<allocator<string>>::construct_with_arg_2::<_, string, _, _>(
            *self.__get_allocator(),
            end,
            __args,
        );
        end = end.add(1);
        self.__set_sentinel(end);
    }
}

impl SplitBufferUsize {
    #[inline]
    pub unsafe fn new(mut __cap: usize, __start: usize, __a: allocator<usize>) -> Self {
        let mut this = Self { base: __split_buffer_size_layout::new(__a) };
        if __cap > 0 {
            let allocation: __allocation_result<Ptr<usize>> =
                __allocate_at_least_mut_allocator::<usize>(this.__get_allocator(), __cap);
            this.__set_data(allocation.ptr);
            __cap = allocation.count;
        }
        let begin: Ptr<usize> = this.__front_cap().add(__start);
        this.__set_valid_range(begin, begin);
        this.__set_capacity(__cap);
        this
    }
}
