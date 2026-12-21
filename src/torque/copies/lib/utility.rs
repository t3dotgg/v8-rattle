//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/default_three_way_comparator.h, third_party/libc++/src/include/__utility/exception_guard.h, third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h, third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/swap.h, third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::lib::compare::{
    CmpUnspecifiedParam, SYNTH_THREE_WAY_STATIC, eq_strong_ordering, gt, gt_strong_ordering, lt_strong_ordering,
    lt_weak_ordering, strong_ordering, weak_ordering,
};
use crate::lib::functional::less;
use crate::lib::map::MapSourcePosition;
use crate::lib::memory::{
    AllocatorDestroyRangeReverse, AllocatorDestroyRangeReverseGenericCallable,
    AllocatorDestroyRangeReverseStringPairJsonValue_2, AllocatorDestroyRangeReverseStringPairString, allocator,
};
use crate::lib::optional::optional_2;
use crate::lib::set::{SetItem, SetSourceId};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeEmplaceUniqueClosureCppInclude, TreeEmplaceUniqueClosureCppInclude_2, TreeEmplaceUniqueClosureJsonValue,
    TreeEmplaceUniqueClosureJsonValue_2, TreeEmplaceUniqueClosureStringBasicStringStringBasicString,
    TreeEmplaceUniqueClosureStringBasicStringStringBasicString_2,
    TreeEmplaceUniqueClosureStringBasicStringStringPairMove, TreeEmplaceUniqueClosureStringBasicStringStringPairTuple,
    TreeEmplaceUniqueClosureStringPairString, TreeEmplaceUniqueClosureStringPairString_2,
};
use crate::lib::tuple::{get_mut_tuple_ref_2, tuple_0, tuple_1};
use crate::lib::utility::{
    DefaultThreeWayComparatorSourceId, ExceptionGuardExceptionsDestroyVector, ExceptionGuardExceptionsDestroyVector_2,
    ExceptionGuardExceptionsDestroyVector_3, ExceptionGuardExceptionsDestroyVector_4,
    LazySynthThreeWayComparatorTorqueMacro, PairCppIncludeTreeIterator, PairI32ConstInstanceTypeTree,
    PairInstanceTypeTree, PairSourceIdConst, PairStringBasicStringDeclarable, PairStringBasicStringExternMacro,
    PairStringValueTypeJsonValue, PairStringValueTypeStringBasicString, __default_three_way_comparator_2,
    __eager_compare_result, __exception_guard_exceptions, __integer_sequence, __integer_sequence_0,
    __lazy_compare_result, __priority_tag_1, pair, piecewise_construct_t,
};
use crate::lib::vector::{
    TypeVector, VectorDestroyVectorBlockPtr_2, VectorDestroyVectorConditionalAnnotation,
    VectorDestroyVectorDeclarablePtr, VectorDestroyVectorDeclarationAllocator, VectorDestroyVectorDefinitionLocation,
    VectorDestroyVectorElementOfImplCorpusType, VectorDestroyVectorExpressionAllocator_2,
    VectorDestroyVectorGenericCallablePair, VectorDestroyVectorJsonObject, VectorDestroyVectorLocalLabelPtr,
    VectorDestroyVectorStatement_2, VectorDestroyVectorString, VectorDestroyVectorStringPairPairString,
    VectorDestroyVectorSymbolPtr, VectorDestroyVectorTemplateParameter, VectorDestroyVectorTypeChecker,
    VectorDestroyVectorTypeExpression, VectorDestroyVectorTypePtr, VectorDestroyVectorVisitResult,
    VectorSourcePosition,
};
use crate::src::torque::ast::{
    Annotation, AnnotationParameter, ClassFieldExpression, ConditionalAnnotation, EnumDescription,
    EnumDescriptionEntry, LabelAndTypes,
};
use crate::src::torque::cpp_builder::{FunctionParameter, TemplateParameter};
use crate::src::torque::declarable::{Callable, ExternMacro, GenericCallable, TorqueMacro};
use crate::src::torque::earley_parser::{ParseResult, Symbol};
use crate::src::torque::global_context::{CppInclude, KytheInlineMetadata, PerFileStreams};
use crate::src::torque::implementation_visitor::{Binding, LocalLabel, LocalValue};
use crate::src::torque::instance_type_generator::{CompareUnconstrainedTypes, InstanceTypeTree};
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::message::PublishDiagnosticsNotification;
use crate::src::torque::source_positions::{SourceId, SourcePosition};
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{
    AggregateType, BitField, ClassType, Field, LabelDeclaration, Signature, Type, TypeChecker, TypeLess, VisitResult,
};
use crate::src::torque::utils::{Stack, TorqueMessage};
use rt::{Place as _, Ptr, Text as _};

impl DefaultThreeWayComparatorSourceId {
    #[inline]
    pub unsafe fn call_torque_macro(
        __lhs: pair<Ptr<TorqueMacro>, SourceId>,
        __rhs: pair<Ptr<TorqueMacro>, SourceId>,
    ) -> i32 {
        let res: weak_ordering = cmp(__lhs, __rhs);
        if lt_weak_ordering(res, CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if gt(res, CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl __default_three_way_comparator_2<string, string> {
    #[inline]
    pub unsafe fn call_string_basic_string(__lhs: Ptr<string>, __rhs: Ptr<string>) -> i32 {
        let res: strong_ordering = crate::lib::string::cmp(__lhs, __rhs);
        if lt_strong_ordering(res, CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if gt_strong_ordering(res, CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

// __exception_guard is a helper class for writing code with the strong exception guarantee.
//
// When writing code that can throw an exception, one can store rollback instructions in an
// exception guard so that if an exception is thrown at any point during the lifetime of the
// exception guard, it will be rolled back automatically. When the exception guard is done, one
// must mark it as being complete so it isn't rolled back when the exception guard is destroyed.
//
// Exception guards are not default constructible, they can't be copied or assigned to, but
// they can be moved around for convenience.
//
// __exception_guard is a no-op in -fno-exceptions mode to produce better code-gen. This means
// that we don't provide the strong exception guarantees. However, Clang doesn't generate cleanup
// code with exceptions disabled, so even if we wanted to provide the strong exception guarantees
// we couldn't. This is also only relevant for constructs with a stack of
// -fexceptions > -fno-exceptions > -fexceptions code, since the exception can't be caught where
// exceptions are disabled. While -fexceptions > -fno-exceptions is quite common
// (e.g. libc++.dylib > -fno-exceptions), having another layer with exceptions enabled seems a lot
// less common, especially one that tries to catch an exception through -fno-exceptions code.
//
// __exception_guard can help greatly simplify code that would normally be cluttered by
// `#if _LIBCPP_HAS_EXCEPTIONS`. For example:
//
//    template <class Iterator, class Size, class OutputIterator>
//    Iterator uninitialized_copy_n(Iterator iter, Size n, OutputIterator out) {
//        typedef typename iterator_traits<Iterator>::value_type value_type;
//        __exception_guard guard([start=out, &out] {
//            std::destroy(start, out);
//        });
//
//        for (; n > 0; ++iter, ++out, --n) {
//            ::new ((void*)std::addressof(*out)) value_type(*iter);
//        }
//        guard.__complete();
//        return out;
//    }

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseStringPairString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseStringPairString>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseStringPairString>::destroy(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseStringPairJsonValue_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseStringPairJsonValue_2>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseStringPairJsonValue_2>::destroy(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseGenericCallable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseGenericCallable>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseGenericCallable>::destroy(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<string>, Ptr<string>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<string>, Ptr<string>>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<string>, Ptr<string>>>::destroy(&*this)
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<Annotation>, Ptr<Annotation>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<Annotation>, Ptr<Annotation>>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<Annotation>, Ptr<Annotation>>>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<BitField>, Ptr<BitField>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<BitField>, Ptr<BitField>>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<BitField>, Ptr<BitField>>>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<
        AllocatorDestroyRangeReverse<allocator<ClassFieldExpression>, Ptr<ClassFieldExpression>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<
            AllocatorDestroyRangeReverse<allocator<ClassFieldExpression>, Ptr<ClassFieldExpression>>,
        >,
    ) {
        __exception_guard_exceptions::<
            AllocatorDestroyRangeReverse<allocator<ClassFieldExpression>, Ptr<ClassFieldExpression>>,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<
        AllocatorDestroyRangeReverse<allocator<ConditionalAnnotation>, Ptr<ConditionalAnnotation>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<
            AllocatorDestroyRangeReverse<allocator<ConditionalAnnotation>, Ptr<ConditionalAnnotation>>,
        >,
    ) {
        __exception_guard_exceptions::<
            AllocatorDestroyRangeReverse<allocator<ConditionalAnnotation>, Ptr<ConditionalAnnotation>>,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<
        AllocatorDestroyRangeReverse<allocator<EnumDescriptionEntry>, Ptr<EnumDescriptionEntry>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<
            AllocatorDestroyRangeReverse<allocator<EnumDescriptionEntry>, Ptr<EnumDescriptionEntry>>,
        >,
    ) {
        __exception_guard_exceptions::<
            AllocatorDestroyRangeReverse<allocator<EnumDescriptionEntry>, Ptr<EnumDescriptionEntry>>,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<EnumDescription>, Ptr<EnumDescription>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<
            AllocatorDestroyRangeReverse<allocator<EnumDescription>, Ptr<EnumDescription>>,
        >,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<EnumDescription>, Ptr<EnumDescription>>>::destroy(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<EnumEntry>, Ptr<EnumEntry>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<EnumEntry>, Ptr<EnumEntry>>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<EnumEntry>, Ptr<EnumEntry>>>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<Field>, Ptr<Field>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<Field>, Ptr<Field>>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<Field>, Ptr<Field>>>::destroy(&*this)
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<
        AllocatorDestroyRangeReverse<allocator<KytheInlineMetadata>, Ptr<KytheInlineMetadata>>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<
            AllocatorDestroyRangeReverse<allocator<KytheInlineMetadata>, Ptr<KytheInlineMetadata>>,
        >,
    ) {
        __exception_guard_exceptions::<
            AllocatorDestroyRangeReverse<allocator<KytheInlineMetadata>, Ptr<KytheInlineMetadata>>,
        >::destroy(&*this)
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<Instruction>, Ptr<Instruction>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<Instruction>, Ptr<Instruction>>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<Instruction>, Ptr<Instruction>>>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<LabelAndTypes>, Ptr<LabelAndTypes>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<
            AllocatorDestroyRangeReverse<allocator<LabelAndTypes>, Ptr<LabelAndTypes>>,
        >,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<LabelAndTypes>, Ptr<LabelAndTypes>>>::destroy(&*this)
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<LabelDeclaration>, Ptr<LabelDeclaration>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<
            AllocatorDestroyRangeReverse<allocator<LabelDeclaration>, Ptr<LabelDeclaration>>,
        >,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<LabelDeclaration>, Ptr<LabelDeclaration>>>::destroy(&*this)
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<ParseResult>, Ptr<ParseResult>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<ParseResult>, Ptr<ParseResult>>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<ParseResult>, Ptr<ParseResult>>>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<Signature>, Ptr<Signature>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<Signature>, Ptr<Signature>>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<Signature>, Ptr<Signature>>>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<TorqueMessage>, Ptr<TorqueMessage>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<
            AllocatorDestroyRangeReverse<allocator<TorqueMessage>, Ptr<TorqueMessage>>,
        >,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<TorqueMessage>, Ptr<TorqueMessage>>>::destroy(&*this)
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<TypeChecker>, Ptr<TypeChecker>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<TypeChecker>, Ptr<TypeChecker>>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<TypeChecker>, Ptr<TypeChecker>>>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<VisitResult>, Ptr<VisitResult>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<VisitResult>, Ptr<VisitResult>>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<VisitResult>, Ptr<VisitResult>>>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<FunctionParameter>, Ptr<FunctionParameter>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<
            AllocatorDestroyRangeReverse<allocator<FunctionParameter>, Ptr<FunctionParameter>>,
        >,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<FunctionParameter>, Ptr<FunctionParameter>>>::destroy(&*this)
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<TemplateParameter>, Ptr<TemplateParameter>>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<
            AllocatorDestroyRangeReverse<allocator<TemplateParameter>, Ptr<TemplateParameter>>,
        >,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<TemplateParameter>, Ptr<TemplateParameter>>>::destroy(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<JsonValue>, Ptr<JsonValue>>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<JsonValue>, Ptr<JsonValue>>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<JsonValue>, Ptr<JsonValue>>>::destroy(
            &*this,
        )
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorJsonObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorJsonObject>) {
        __exception_guard_exceptions::<VectorDestroyVectorJsonObject>::destroy(&*this)
    }
}

impl rt::Destroy for ExceptionGuardExceptionsDestroyVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExceptionGuardExceptionsDestroyVector) {
        ExceptionGuardExceptionsDestroyVector::destroy(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorTypePtr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorTypePtr>) {
        __exception_guard_exceptions::<VectorDestroyVectorTypePtr>::destroy(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorStringPairPairString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorStringPairPairString>) {
        __exception_guard_exceptions::<VectorDestroyVectorStringPairPairString>::destroy_2(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorGenericCallablePair> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorGenericCallablePair>) {
        __exception_guard_exceptions::<VectorDestroyVectorGenericCallablePair>::destroy_2(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorString>) {
        __exception_guard_exceptions::<VectorDestroyVectorString>::destroy_2(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorElementOfImplCorpusType>) {
        __exception_guard_exceptions::<VectorDestroyVectorElementOfImplCorpusType>::destroy(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorLocalLabelPtr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorLocalLabelPtr>) {
        __exception_guard_exceptions::<VectorDestroyVectorLocalLabelPtr>::destroy(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorBlockPtr_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorBlockPtr_2>) {
        __exception_guard_exceptions::<VectorDestroyVectorBlockPtr_2>::destroy(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorConditionalAnnotation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorConditionalAnnotation>) {
        __exception_guard_exceptions::<VectorDestroyVectorConditionalAnnotation>::destroy_2(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorDeclarablePtr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorDeclarablePtr>) {
        __exception_guard_exceptions::<VectorDestroyVectorDeclarablePtr>::destroy(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorDeclarationAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorDeclarationAllocator>) {
        __exception_guard_exceptions::<VectorDestroyVectorDeclarationAllocator>::destroy(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorDefinitionLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorDefinitionLocation>) {
        __exception_guard_exceptions::<VectorDestroyVectorDefinitionLocation>::destroy(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorExpressionAllocator_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorExpressionAllocator_2>) {
        __exception_guard_exceptions::<VectorDestroyVectorExpressionAllocator_2>::destroy(&*this)
    }
}

impl rt::Destroy for ExceptionGuardExceptionsDestroyVector_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExceptionGuardExceptionsDestroyVector_2) {
        ExceptionGuardExceptionsDestroyVector_2::destroy(&*this)
    }
}

impl rt::Destroy for ExceptionGuardExceptionsDestroyVector_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExceptionGuardExceptionsDestroyVector_3) {
        ExceptionGuardExceptionsDestroyVector_3::destroy(&*this)
    }
}

impl rt::Destroy for ExceptionGuardExceptionsDestroyVector_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExceptionGuardExceptionsDestroyVector_4) {
        ExceptionGuardExceptionsDestroyVector_4::destroy_2(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorStatement_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorStatement_2>) {
        __exception_guard_exceptions::<VectorDestroyVectorStatement_2>::destroy(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorSymbolPtr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorSymbolPtr>) {
        __exception_guard_exceptions::<VectorDestroyVectorSymbolPtr>::destroy(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorTypeChecker> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorTypeChecker>) {
        __exception_guard_exceptions::<VectorDestroyVectorTypeChecker>::destroy_2(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorTypeExpression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorTypeExpression>) {
        __exception_guard_exceptions::<VectorDestroyVectorTypeExpression>::destroy(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorVisitResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorVisitResult>) {
        __exception_guard_exceptions::<VectorDestroyVectorVisitResult>::destroy_2(&*this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorTemplateParameter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorTemplateParameter>) {
        __exception_guard_exceptions::<VectorDestroyVectorTemplateParameter>::destroy_2(&*this)
    }
}

impl __lazy_compare_result<less<SourceId>, SourceId> {
    #[inline]
    pub unsafe fn __less_source_id(&self) -> bool {
        let result: bool = self.__comp.call(*self.__lhs, *self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_source_id(&self) -> bool {
        let result: bool = self.__comp.call(*self.__rhs, *self.__lhs);
        result
    }
}

impl __lazy_compare_result<CompareUnconstrainedTypes, Ptr<InstanceTypeTree>> {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result: bool = self.__comp.call(*self.__lhs, *self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result: bool = self.__comp.call(*self.__rhs, *self.__lhs);
        result
    }
}

impl __lazy_compare_result<TypeLess, Ptr<Type>> {
    #[inline]
    pub unsafe fn __less(&self) -> bool {
        let result: bool = self.__comp.call(*self.__lhs, *self.__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(&self) -> bool {
        let result: bool = self.__comp.call(*self.__rhs, *self.__lhs);
        result
    }
}

impl LazySynthThreeWayComparatorTorqueMacro {
    /// Same comment as above.
    #[inline]
    pub unsafe fn call_void(
        __lhs: pair<Ptr<TorqueMacro>, SourceId>,
        __rhs: pair<Ptr<TorqueMacro>, SourceId>,
    ) -> __eager_compare_result {
        __eager_compare_result::new(DefaultThreeWayComparatorSourceId::call_torque_macro(__lhs, __rhs))
    }
}

impl pair<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy(); }
}

impl pair<pair<usize, Ptr<Symbol>>, SetItem> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy_5(); }
}

impl pair<string, MapSourcePosition> {
    #[inline]
    pub unsafe fn destroy_string(&self) {
        self.second.destroy_2();
        self.first.destroy();
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t(
        &self,
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<string>>>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) {
        self.m().first = string::new_copy(get_mut_tuple_ref_2(__first_args));

        self.second.construct();
    }
}

impl pair<string, pair<AnnotationParameter, SourcePosition>> {
    #[inline]
    pub unsafe fn destroy_annotation_parameter(&self) {
        self.second.destroy();
        self.first.destroy();
    }

    #[inline]
    pub unsafe fn with_t1_string_basic_string(
        __t1: Ptr<string>,
        __t2: Ptr<pair<AnnotationParameter, SourcePosition>>,
    ) -> Self {
        Self { first: string::new_copy(__t1), second: pair::<AnnotationParameter, SourcePosition>::new_copy(__t2) }
    }
}

impl pair<string, LocalValue> {
    #[inline]
    pub unsafe fn destroy_local_value(&self) {
        self.second.destroy();
        self.first.destroy();
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().first = string::new_copy(other.first.p());

        self.second.construct_move(other.second.p());
    }

    #[inline]
    pub unsafe fn construct_with_u1(&self, __u1: Ptr<string>, __u2: Ptr<LocalValue>) {
        self.m().first = string::new_copy(__u1);

        self.second.construct_move(__u2);
    }
}

impl pair<string, Symbol> {
    #[inline]
    pub unsafe fn destroy_symbol(&self) {
        self.second.destroy();
        self.first.destroy();
    }
}

impl pair<string, VisitResult> {
    #[inline]
    pub unsafe fn destroy_visit_result(&self) {
        self.second.destroy();
        self.first.destroy();
    }
}

impl pair<SourceId, PerFileStreams> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy(); }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t(
        &self,
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<SourceId>>>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) {
        self.m().first = *get_mut_tuple_ref_2(__first_args);
        self.second.construct();
    }
}

impl pair<SourceId, PublishDiagnosticsNotification> {
    #[inline]
    pub unsafe fn destroy(&self) { self.second.destroy(); }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t(
        &self,
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<SourceId>>>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) {
        self.m().first = *get_mut_tuple_ref_2(__first_args);
        self.second.construct();
    }
}

impl pair<AnnotationParameter, SourcePosition> {
    #[inline]
    pub unsafe fn destroy(&self) { self.first.destroy(); }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { first: AnnotationParameter::new_copy(other.first.p()), second: other.second }
    }

    #[inline]
    pub unsafe fn with_u1_annotation_parameter(__u1: Ptr<AnnotationParameter>, __u2: Ptr<SourcePosition>) -> Self {
        Self { first: AnnotationParameter::new_copy(__u1), second: *__u2 }
    }
}

impl pair<DefinitionLocation, string> {
    #[inline]
    pub unsafe fn with_t1_definition_location(__t1: Ptr<DefinitionLocation>, __t2: Ptr<string>) -> Self {
        Self { first: *__t1, second: string::new_copy(__t2) }
    }

    #[inline]
    pub unsafe fn with_u1_definition_location(__u1: Ptr<DefinitionLocation>, __u2: Ptr<string>) -> Self {
        Self { first: *__u1, second: string::new_move(__u2) }
    }
}

impl pair<string, string> {
    #[inline]
    pub unsafe fn with_u1_string_basic_string_i8(__u1: Ptr<string>, __u2: Ptr<[i8; 24]>) -> Self {
        Self { first: string::new_copy(__u1), second: string::with_value(__u2.cast(), rt::zeroed!(allocator<i8>)) }
    }

    #[inline]
    pub unsafe fn with_u1_string_basic_string_i8_basic_string(__u1: Ptr<string>, __u2: Ptr<[i8; 27]>) -> Self {
        Self { first: string::new_move(__u1), second: string::with_value(__u2.cast(), rt::zeroed!(allocator<i8>)) }
    }

    #[inline]
    pub unsafe fn assign_move_string_basic_string(&self, __p: Ptr<Self>) -> Ptr<Self> {
        self.first.assign_move(__p.first.p());
        self.second.assign_move(__p.second.p());
        self.p()
    }
}

impl pair<string, bool> {
    #[inline]
    pub unsafe fn with_pc_bool(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<Ptr<string>>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_bool(
            __pc,
            __first_args.p(),
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_bool(
        p1: piecewise_construct_t,
        __first_args: Ptr<tuple_1<Ptr<string>>>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: string::new_move(get_mut_tuple_ref_2(__first_args)), second: false }
    }
}

impl rt::Destroy for pair<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol>) {
        pair::<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol>::destroy(&*this)
    }
}

impl rt::Destroy for pair<pair<usize, Ptr<Symbol>>, SetItem> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<pair<usize, Ptr<Symbol>>, SetItem>) {
        pair::<pair<usize, Ptr<Symbol>>, SetItem>::destroy(&*this)
    }
}

impl rt::Destroy for pair<string, bool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, bool>) { pair::<string, bool>::destroy(&*this) }
}

impl rt::Destroy for pair<string, Ptr<AggregateType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, Ptr<AggregateType>>) {
        pair::<string, Ptr<AggregateType>>::destroy(&*this)
    }
}

impl rt::Destroy for pair<string, Ptr<ClassType>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, Ptr<ClassType>>) { pair::<string, Ptr<ClassType>>::destroy(&*this) }
}

impl rt::Destroy for pair<string, MapSourcePosition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, MapSourcePosition>) {
        pair::<string, MapSourcePosition>::destroy_string(&*this)
    }
}

impl rt::Destroy for pair<string, optional_2<Ptr<Binding<LocalLabel>>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, optional_2<Ptr<Binding<LocalLabel>>>>) {
        pair::<string, optional_2<Ptr<Binding<LocalLabel>>>>::destroy(&*this)
    }
}

impl rt::Destroy for pair<string, optional_2<Ptr<Binding<LocalValue>>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, optional_2<Ptr<Binding<LocalValue>>>>) {
        pair::<string, optional_2<Ptr<Binding<LocalValue>>>>::destroy(&*this)
    }
}

impl rt::Destroy for pair<string, pair<AnnotationParameter, SourcePosition>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, pair<AnnotationParameter, SourcePosition>>) {
        pair::<string, pair<AnnotationParameter, SourcePosition>>::destroy_annotation_parameter(&*this)
    }
}

impl rt::Destroy for PairStringBasicStringExternMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringExternMacro) {
        PairStringBasicStringExternMacro::destroy_4(&*this)
    }
}

impl rt::Destroy for PairStringBasicStringDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringDeclarable) { PairStringBasicStringDeclarable::destroy_4(&*this) }
}

impl rt::Destroy for pair<string, usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, usize>) { pair::<string, usize>::destroy(&*this) }
}

impl rt::Destroy for pair<string, LocalValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, LocalValue>) { pair::<string, LocalValue>::destroy_local_value(&*this) }
}

impl rt::Destroy for pair<string, Symbol> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, Symbol>) { pair::<string, Symbol>::destroy_symbol(&*this) }
}

impl rt::Destroy for pair<string, VisitResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, VisitResult>) {
        pair::<string, VisitResult>::destroy_visit_result(&*this)
    }
}

impl rt::Destroy for pair<string, JsonValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, JsonValue>) { pair::<string, JsonValue>::destroy_2(&*this) }
}

impl rt::Destroy for pair<TypeVector, Ptr<Type>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<TypeVector, Ptr<Type>>) { pair::<TypeVector, Ptr<Type>>::destroy(&*this) }
}

impl rt::Destroy for pair<TypeVector, Ptr<Callable>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<TypeVector, Ptr<Callable>>) { pair::<TypeVector, Ptr<Callable>>::destroy(&*this) }
}

impl rt::Destroy for pair<Ptr<ExternMacro>, string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<Ptr<ExternMacro>, string>) { pair::<Ptr<ExternMacro>, string>::destroy_2(&*this) }
}

impl rt::Destroy for pair<SourceId, SetSourceId> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<SourceId, SetSourceId>) { pair::<SourceId, SetSourceId>::destroy_2(&*this) }
}

impl rt::Destroy for pair<SourceId, VectorSourcePosition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<SourceId, VectorSourcePosition>) {
        pair::<SourceId, VectorSourcePosition>::destroy(&*this)
    }
}

impl rt::Destroy for PairSourceIdConst {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairSourceIdConst) { PairSourceIdConst::destroy(&*this) }
}

impl rt::Destroy for pair<SourceId, PerFileStreams> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<SourceId, PerFileStreams>) { pair::<SourceId, PerFileStreams>::destroy(&*this) }
}

impl rt::Destroy for pair<SourceId, PublishDiagnosticsNotification> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<SourceId, PublishDiagnosticsNotification>) {
        pair::<SourceId, PublishDiagnosticsNotification>::destroy(&*this)
    }
}

impl rt::Destroy for PairI32ConstInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairI32ConstInstanceTypeTree) { PairI32ConstInstanceTypeTree::destroy_2(&*this) }
}

impl rt::Destroy for PairInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairInstanceTypeTree) { PairInstanceTypeTree::destroy_2(&*this) }
}

impl rt::Destroy for pair<AnnotationParameter, SourcePosition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<AnnotationParameter, SourcePosition>) {
        pair::<AnnotationParameter, SourcePosition>::destroy(&*this)
    }
}

impl rt::Destroy for pair<DefinitionLocation, string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<DefinitionLocation, string>) {
        pair::<DefinitionLocation, string>::destroy_2(&*this)
    }
}

impl rt::Destroy for pair<Ptr<GenericCallable>, string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<Ptr<GenericCallable>, string>) {
        pair::<Ptr<GenericCallable>, string>::destroy_2(&*this)
    }
}

// [pairs.spec], specialized algorithms

#[inline]
pub unsafe fn eq(__x: pair<usize, Ptr<Symbol>>, __y: pair<usize, Ptr<Symbol>>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn cmp(__x: pair<Ptr<TorqueMacro>, SourceId>, __y: pair<Ptr<TorqueMacro>, SourceId>) -> weak_ordering {
    let c: strong_ordering = SYNTH_THREE_WAY_STATIC.p().call(__x.first, __y.first);
    if !eq_strong_ordering(c, CmpUnspecifiedParam { _empty: 0 }) {
        return c.to_weak_ordering();
    }
    SYNTH_THREE_WAY_STATIC.p().call_source_id(__x.second, __y.second)
}

#[inline]
pub unsafe fn make_pair(ret: Ptr<pair<DefinitionLocation, string>>, __t1: Ptr<DefinitionLocation>, __t2: Ptr<string>) {
    *ret.m() = pair::<DefinitionLocation, string>::with_t1_definition_location(__t1, __t2);
}

#[inline]
pub unsafe fn swap(__x: Ptr<Stack<Ptr<Type>>>, __y: Ptr<Stack<Ptr<Type>>>) {
    rt::scoped!(Stack<Ptr<Type>>, t = Stack::new_move(__x));
    __x.assign_move(__y);
    __y.assign_move(t.p());
}

pub unsafe fn __try_key_extraction_impl(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosureCppInclude,
    p3: TreeEmplaceUniqueClosureCppInclude_2,
    __arg: Ptr<CppInclude>,
) -> PairCppIncludeTreeIterator {
    __with_key.call(__arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_string(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosureStringBasicStringStringBasicString,
    p3: TreeEmplaceUniqueClosureStringBasicStringStringBasicString_2,
    __arg: Ptr<pair<string, string>>,
) -> PairStringValueTypeStringBasicString {
    __with_key.call_string_value_type(__arg.first.p(), __arg)
}

pub unsafe fn __try_key_extraction_impl_string_mut(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosureStringPairString,
    p3: TreeEmplaceUniqueClosureStringPairString_2,
    __arg1: Ptr<string>,
    __arg2: Ptr<string>,
) -> PairStringValueTypeStringBasicString {
    __with_key.call_string(__arg1, __arg1, __arg2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_tuple(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosureStringBasicStringStringPairMove,
    p3: TreeEmplaceUniqueClosureStringBasicStringStringPairTuple,
    __pc: Ptr<piecewise_construct_t>,
    __tuple1: Ptr<tuple_1<Ptr<string>>>,
    __tuple2: Ptr<tuple_0>,
) -> PairStringValueTypeStringBasicString {
    __with_key.call_piecewise_construct_t_string_tuple(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_move(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosureStringBasicStringStringPairMove,
    p3: TreeEmplaceUniqueClosureStringBasicStringStringPairTuple,
    __pc: Ptr<piecewise_construct_t>,
    __tuple1: Ptr<tuple_1<Ptr<string>>>,
    __tuple2: Ptr<tuple_0>,
) -> PairStringValueTypeStringBasicString {
    __with_key.call_piecewise_construct_t_string_move(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t_move_2(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosureJsonValue,
    p3: TreeEmplaceUniqueClosureJsonValue_2,
    __pc: Ptr<piecewise_construct_t>,
    __tuple1: Ptr<tuple_1<Ptr<string>>>,
    __tuple2: Ptr<tuple_0>,
) -> PairStringValueTypeJsonValue {
    __with_key.call_piecewise_construct_t(get_mut_tuple_ref_2(__tuple1), __pc, __tuple1, __tuple2)
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_piecewise_construct_t_tuple(
    __with_key: TreeEmplaceUniqueClosureStringBasicStringStringPairMove,
    __without_key: TreeEmplaceUniqueClosureStringBasicStringStringPairTuple,
    __args: Ptr<piecewise_construct_t>,
    __args_2: Ptr<tuple_1<Ptr<string>>>,
    __args_3: Ptr<tuple_0>,
) -> PairStringValueTypeStringBasicString {
    __try_key_extraction_impl_piecewise_construct_t_tuple(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_move_2(
    __with_key: TreeEmplaceUniqueClosureJsonValue,
    __without_key: TreeEmplaceUniqueClosureJsonValue_2,
    __args: Ptr<piecewise_construct_t>,
    __args_2: Ptr<tuple_1<Ptr<string>>>,
    __args_3: Ptr<tuple_0>,
) -> PairStringValueTypeJsonValue {
    __try_key_extraction_impl_piecewise_construct_t_move_2(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_piecewise_construct_t_move(
    __with_key: TreeEmplaceUniqueClosureStringBasicStringStringPairMove,
    __without_key: TreeEmplaceUniqueClosureStringBasicStringStringPairTuple,
    __args: Ptr<piecewise_construct_t>,
    __args_2: Ptr<tuple_1<Ptr<string>>>,
    __args_3: Ptr<tuple_0>,
) -> PairStringValueTypeStringBasicString {
    __try_key_extraction_impl_piecewise_construct_t_move(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_string_pair(
    __with_key: TreeEmplaceUniqueClosureStringBasicStringStringBasicString,
    __without_key: TreeEmplaceUniqueClosureStringBasicStringStringBasicString_2,
    __args: Ptr<pair<string, string>>,
) -> PairStringValueTypeStringBasicString {
    __try_key_extraction_impl_string(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string_ref(
    __with_key: TreeEmplaceUniqueClosureStringPairString,
    __without_key: TreeEmplaceUniqueClosureStringPairString_2,
    __args: Ptr<string>,
    __args_2: Ptr<string>,
) -> PairStringValueTypeStringBasicString {
    __try_key_extraction_impl_string_mut(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args, __args_2)
}

pub unsafe fn __try_key_extraction_cpp_include(
    __with_key: TreeEmplaceUniqueClosureCppInclude,
    __without_key: TreeEmplaceUniqueClosureCppInclude_2,
    __args: Ptr<CppInclude>,
) -> PairCppIncludeTreeIterator {
    __try_key_extraction_impl(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}
