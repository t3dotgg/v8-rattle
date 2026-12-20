//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/default_three_way_comparator.h, third_party/libc++/src/include/__utility/exception_guard.h, third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h, third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::lib::compare::{
    Closure, CmpUnspecifiedParam, SYNTH_THREE_WAY_STATIC, eq_strong_ordering, gt, gt_strong_ordering,
    lt_strong_ordering, lt_weak_ordering, strong_ordering, weak_ordering,
};
use crate::lib::functional::{LessVoid, less};
use crate::lib::hash_table::{
    HashNodeStringBasicStringString, HashTableEmplaceUniqueClosureStringHashValueTypeString,
    HashTableEmplaceUniqueClosureStringHashValueTypeString_2, __hash_iterator,
};
use crate::lib::map::{
    LazySynthThreeWayComparatorStringBasicStringDefinitionLocation, MapSourcePosition,
    MapValueCompareStringVoidDefinitionLocation,
};
use crate::lib::memory::{
    AllocatorDestroyRangeReverse, AllocatorDestroyRangeReverseGenericCallable,
    AllocatorDestroyRangeReverseStringPairJsonValue_2, AllocatorDestroyRangeReverseStringPairString, allocator,
};
use crate::lib::optional::optional;
use crate::lib::set::{SetItem, SetSourceId};
use crate::lib::string::string;
use crate::lib::tree::{
    TreeEmplaceUniqueClosureCppInclude, TreeEmplaceUniqueClosureCppInclude_2,
    TreeEmplaceUniqueClosureDefinitionLocation, TreeEmplaceUniqueClosureDefinitionLocation_2,
    TreeEmplaceUniqueClosureInstanceTypeTree, TreeEmplaceUniqueClosureInstanceTypeTree_2, TreeEmplaceUniqueClosureItem,
    TreeEmplaceUniqueClosureItem_2, TreeEmplaceUniqueClosureSourceId_2, TreeEmplaceUniqueClosureSourceId_3,
    TreeEmplaceUniqueClosureSourceId_4, TreeEmplaceUniqueClosureSourceId_5, TreeEmplaceUniqueClosureStringMap,
    TreeEmplaceUniqueClosureStringMap_2, TreeEmplaceUniqueClosureTorqueMacro, TreeEmplaceUniqueClosureTorqueMacro_2,
    TreeEmplaceUniqueClosureType, TreeEmplaceUniqueClosureType_2, TreeEmplaceUniqueClosureType_3,
    TreeEmplaceUniqueClosureType_4,
};
use crate::lib::tuple::{get_mut_tuple_ref_2, get_mut_tuple_ref_3, tuple_0, tuple_1, tuple_1_2};
use crate::lib::utility::{
    DefaultThreeWayComparatorTorqueMacro, ExceptionGuardExceptionsDestroyVector,
    ExceptionGuardExceptionsDestroyVector_2, ExceptionGuardExceptionsDestroyVector_3,
    ExceptionGuardExceptionsDestroyVector_4, LazySynthThreeWayComparatorTorqueMacro, PairCppIncludeTreeIterator,
    PairDefinitionLocation, PairI32ConstInstanceTypeTree, PairInstanceTypeTree, PairInstanceTypeTreeValueType,
    PairItemTreeIterator, PairSourceIdConst, PairSourceIdTreeIterator, PairStringBasicStringDeclarable,
    PairStringBasicStringExternMacro, PairStringValueTypeStringMapSourcePosition, PairTorqueMacroTreeIterator,
    PairTypeTreeIterator, __default_three_way_comparator_2, __eager_compare_result, __exception_guard_exceptions,
    __integer_sequence, __integer_sequence_0, __lazy_compare_result, __lazy_synth_three_way_comparator_2,
    __priority_tag_1, pair, piecewise_construct_t,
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
use crate::src::torque::earley_parser::{Item, ParseResult, Symbol};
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
use crate::src::torque::utils::TorqueMessage;

impl DefaultThreeWayComparatorTorqueMacro {
    #[inline]
    pub unsafe fn call(__lhs: pair<*mut TorqueMacro, SourceId>, __rhs: pair<*mut TorqueMacro, SourceId>) -> i32 {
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
    pub unsafe fn call_string(__lhs: *const string, __rhs: *const string) -> i32 {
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

impl __exception_guard_exceptions<VectorDestroyVectorStringPairPairString> {
    #[inline]
    pub unsafe fn destroy_destroy_vector(this: *mut Self) {
        if !(*this).__completed {
            VectorDestroyVectorStringPairPairString::call_3(&raw mut (*this).__rollback);
        }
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
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseStringPairString>::destroy_2(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseStringPairJsonValue_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseStringPairJsonValue_2>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseStringPairJsonValue_2>::destroy_2(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseGenericCallable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseGenericCallable>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseGenericCallable>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<string>, *mut string>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<string>, *mut string>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<string>, *mut string>>::destroy(this)
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<Annotation>, *mut Annotation>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<Annotation>, *mut Annotation>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<Annotation>, *mut Annotation>>::destroy(
            this,
        )
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<BitField>, *mut BitField>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<BitField>, *mut BitField>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<BitField>, *mut BitField>>::destroy(this)
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<
        AllocatorDestroyRangeReverse<allocator<ClassFieldExpression>, *mut ClassFieldExpression>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<
            AllocatorDestroyRangeReverse<allocator<ClassFieldExpression>, *mut ClassFieldExpression>,
        >,
    ) {
        __exception_guard_exceptions::<
            AllocatorDestroyRangeReverse<allocator<ClassFieldExpression>, *mut ClassFieldExpression>,
        >::destroy(this)
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<
        AllocatorDestroyRangeReverse<allocator<ConditionalAnnotation>, *mut ConditionalAnnotation>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<
            AllocatorDestroyRangeReverse<allocator<ConditionalAnnotation>, *mut ConditionalAnnotation>,
        >,
    ) {
        __exception_guard_exceptions::<
            AllocatorDestroyRangeReverse<allocator<ConditionalAnnotation>, *mut ConditionalAnnotation>,
        >::destroy(this)
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<
        AllocatorDestroyRangeReverse<allocator<EnumDescriptionEntry>, *mut EnumDescriptionEntry>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<
            AllocatorDestroyRangeReverse<allocator<EnumDescriptionEntry>, *mut EnumDescriptionEntry>,
        >,
    ) {
        __exception_guard_exceptions::<
            AllocatorDestroyRangeReverse<allocator<EnumDescriptionEntry>, *mut EnumDescriptionEntry>,
        >::destroy(this)
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<EnumDescription>, *mut EnumDescription>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<
            AllocatorDestroyRangeReverse<allocator<EnumDescription>, *mut EnumDescription>,
        >,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<EnumDescription>, *mut EnumDescription>>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<EnumEntry>, *mut EnumEntry>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<EnumEntry>, *mut EnumEntry>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<EnumEntry>, *mut EnumEntry>>::destroy(
            this,
        )
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<Field>, *mut Field>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<Field>, *mut Field>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<Field>, *mut Field>>::destroy(this)
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<
        AllocatorDestroyRangeReverse<allocator<KytheInlineMetadata>, *mut KytheInlineMetadata>,
    >
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<
            AllocatorDestroyRangeReverse<allocator<KytheInlineMetadata>, *mut KytheInlineMetadata>,
        >,
    ) {
        __exception_guard_exceptions::<
            AllocatorDestroyRangeReverse<allocator<KytheInlineMetadata>, *mut KytheInlineMetadata>,
        >::destroy(this)
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<Instruction>, *mut Instruction>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<Instruction>, *mut Instruction>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<Instruction>, *mut Instruction>>::destroy(
            this,
        )
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<LabelAndTypes>, *mut LabelAndTypes>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<
            AllocatorDestroyRangeReverse<allocator<LabelAndTypes>, *mut LabelAndTypes>,
        >,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<LabelAndTypes>, *mut LabelAndTypes>>::destroy(this)
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<LabelDeclaration>, *mut LabelDeclaration>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<
            AllocatorDestroyRangeReverse<allocator<LabelDeclaration>, *mut LabelDeclaration>,
        >,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<LabelDeclaration>, *mut LabelDeclaration>>::destroy(this)
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<ParseResult>, *mut ParseResult>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<ParseResult>, *mut ParseResult>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<ParseResult>, *mut ParseResult>>::destroy(
            this,
        )
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<Signature>, *mut Signature>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<Signature>, *mut Signature>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<Signature>, *mut Signature>>::destroy(
            this,
        )
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<TorqueMessage>, *mut TorqueMessage>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<
            AllocatorDestroyRangeReverse<allocator<TorqueMessage>, *mut TorqueMessage>,
        >,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<TorqueMessage>, *mut TorqueMessage>>::destroy(this)
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<TypeChecker>, *mut TypeChecker>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<TypeChecker>, *mut TypeChecker>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<TypeChecker>, *mut TypeChecker>>::destroy(
            this,
        )
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<VisitResult>, *mut VisitResult>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<VisitResult>, *mut VisitResult>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<VisitResult>, *mut VisitResult>>::destroy(
            this,
        )
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<FunctionParameter>, *mut FunctionParameter>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<
            AllocatorDestroyRangeReverse<allocator<FunctionParameter>, *mut FunctionParameter>,
        >,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<FunctionParameter>, *mut FunctionParameter>>::destroy(this)
    }
}

impl rt::Destroy
    for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<TemplateParameter>, *mut TemplateParameter>>
{
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<
            AllocatorDestroyRangeReverse<allocator<TemplateParameter>, *mut TemplateParameter>,
        >,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<TemplateParameter>, *mut TemplateParameter>>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<JsonValue>, *mut JsonValue>> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<JsonValue>, *mut JsonValue>>,
    ) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverse<allocator<JsonValue>, *mut JsonValue>>::destroy(
            this,
        )
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorJsonObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorJsonObject>) {
        __exception_guard_exceptions::<VectorDestroyVectorJsonObject>::destroy_2(this)
    }
}

impl rt::Destroy for ExceptionGuardExceptionsDestroyVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExceptionGuardExceptionsDestroyVector) {
        ExceptionGuardExceptionsDestroyVector::destroy_2(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorTypePtr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorTypePtr>) {
        __exception_guard_exceptions::<VectorDestroyVectorTypePtr>::destroy_2(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorStringPairPairString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorStringPairPairString>) {
        __exception_guard_exceptions::<VectorDestroyVectorStringPairPairString>::destroy_destroy_vector(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorGenericCallablePair> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorGenericCallablePair>) {
        __exception_guard_exceptions::<VectorDestroyVectorGenericCallablePair>::destroy_3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorString>) {
        __exception_guard_exceptions::<VectorDestroyVectorString>::destroy_3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorElementOfImplCorpusType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorElementOfImplCorpusType>) {
        __exception_guard_exceptions::<VectorDestroyVectorElementOfImplCorpusType>::destroy_2(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorLocalLabelPtr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorLocalLabelPtr>) {
        __exception_guard_exceptions::<VectorDestroyVectorLocalLabelPtr>::destroy_2(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorBlockPtr_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorBlockPtr_2>) {
        __exception_guard_exceptions::<VectorDestroyVectorBlockPtr_2>::destroy_2(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorConditionalAnnotation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorConditionalAnnotation>) {
        __exception_guard_exceptions::<VectorDestroyVectorConditionalAnnotation>::destroy_3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorDeclarablePtr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorDeclarablePtr>) {
        __exception_guard_exceptions::<VectorDestroyVectorDeclarablePtr>::destroy_2(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorDeclarationAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorDeclarationAllocator>) {
        __exception_guard_exceptions::<VectorDestroyVectorDeclarationAllocator>::destroy_2(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorDefinitionLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorDefinitionLocation>) {
        __exception_guard_exceptions::<VectorDestroyVectorDefinitionLocation>::destroy_2(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorExpressionAllocator_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorExpressionAllocator_2>) {
        __exception_guard_exceptions::<VectorDestroyVectorExpressionAllocator_2>::destroy_2(this)
    }
}

impl rt::Destroy for ExceptionGuardExceptionsDestroyVector_2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExceptionGuardExceptionsDestroyVector_2) {
        ExceptionGuardExceptionsDestroyVector_2::destroy_2(this)
    }
}

impl rt::Destroy for ExceptionGuardExceptionsDestroyVector_3 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExceptionGuardExceptionsDestroyVector_3) {
        ExceptionGuardExceptionsDestroyVector_3::destroy_2(this)
    }
}

impl rt::Destroy for ExceptionGuardExceptionsDestroyVector_4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExceptionGuardExceptionsDestroyVector_4) {
        ExceptionGuardExceptionsDestroyVector_4::destroy_3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorStatement_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorStatement_2>) {
        __exception_guard_exceptions::<VectorDestroyVectorStatement_2>::destroy_2(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorSymbolPtr> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorSymbolPtr>) {
        __exception_guard_exceptions::<VectorDestroyVectorSymbolPtr>::destroy_2(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorTypeChecker> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorTypeChecker>) {
        __exception_guard_exceptions::<VectorDestroyVectorTypeChecker>::destroy_3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorTypeExpression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorTypeExpression>) {
        __exception_guard_exceptions::<VectorDestroyVectorTypeExpression>::destroy_2(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorVisitResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorVisitResult>) {
        __exception_guard_exceptions::<VectorDestroyVectorVisitResult>::destroy_3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorTemplateParameter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorTemplateParameter>) {
        __exception_guard_exceptions::<VectorDestroyVectorTemplateParameter>::destroy_3(this)
    }
}

impl __lazy_compare_result<less<SourceId>, SourceId> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, Option<unsafe fn(*mut *const i8) -> bool>> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call_fn(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call_fn(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, CppInclude> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call_3::<*const CppInclude>((*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call_3::<*const CppInclude>((*this).__rhs, (*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, DefinitionLocation> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call_2::<DefinitionLocation>((*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call_2::<DefinitionLocation>((*this).__rhs, (*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, SourceId> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call_source_id(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call_source_id(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<CompareUnconstrainedTypes, *mut InstanceTypeTree> {
    #[inline]
    pub unsafe fn __less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<TypeLess, *const Type> {
    #[inline]
    pub unsafe fn __less_type_less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_type_less(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl LazySynthThreeWayComparatorTorqueMacro {
    /// Same comment as above.
    #[inline]
    pub unsafe fn call_void(
        __lhs: pair<*mut TorqueMacro, SourceId>,
        __rhs: pair<*mut TorqueMacro, SourceId>,
    ) -> __eager_compare_result {
        __eager_compare_result::new(DefaultThreeWayComparatorTorqueMacro::call(__lhs, __rhs))
    }
}

impl pair<pair<usize, *mut Symbol>, SetItem> {
    #[inline]
    pub unsafe fn destroy_item(this: *mut Self) { SetItem::destroy_5(&raw mut (*this).second); }
}

impl pair<string, MapSourcePosition> {
    #[inline]
    pub unsafe fn destroy_string_map(this: *mut Self) {
        MapSourcePosition::destroy_4(&raw mut (*this).second);
        string::destroy(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn construct_with_pc_string_map(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const string>,
        __second_args: tuple_0,
    ) {
        Self::construct_with_piecewise_construct_t_string_map(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_string_map(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const string>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) {
        (*this).first = string::new_copy(get_mut_tuple_ref_2::<string>(__first_args));

        MapSourcePosition::construct(&raw mut (*this).second);
    }
}

impl pair<string, pair<AnnotationParameter, SourcePosition>> {
    #[inline]
    pub unsafe fn destroy_annotation_parameter(this: *mut Self) {
        pair::<AnnotationParameter, SourcePosition>::destroy_2(&raw mut (*this).second);
        string::destroy(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn new_move_string_basic_string(other: *mut Self) -> Self {
        Self {
            first: string::new_copy(&raw const (*other).first),
            second: pair::<AnnotationParameter, SourcePosition>::new_move(&raw mut (*other).second),
        }
    }

    #[inline]
    pub unsafe fn with_t1_string_basic_string(
        __t1: *const string,
        __t2: *const pair<AnnotationParameter, SourcePosition>,
    ) -> Self {
        Self {
            first: string::new_copy(__t1),
            second: pair::<AnnotationParameter, SourcePosition>::new_copy_pair_2(__t2),
        }
    }
}

impl pair<string, string> {
    #[inline]
    pub unsafe fn new_move_string_basic_string(other: *mut Self) -> Self {
        Self { first: string::new_copy(&raw const (*other).first), second: string::new_move(&raw mut (*other).second) }
    }

    #[inline]
    pub unsafe fn with_u1_string_ref_string(__u1: *mut string, __u2: *const string) -> Self {
        Self { first: string::new_copy(__u1), second: string::new_copy(__u2) }
    }

    #[inline]
    pub unsafe fn with_u1_string_ref_string_ref(__u1: *mut string, __u2: *mut string) -> Self {
        Self { first: string::new_copy(__u1), second: string::new_copy(__u2) }
    }

    #[inline]
    pub unsafe fn assign_move_string(this: *mut Self, __p: *mut Self) -> *mut Self {
        string::assign_move(&raw mut (*this).first, &raw mut (*__p).first);
        string::assign_move(&raw mut (*this).second, &raw mut (*__p).second);
        this
    }
}

impl pair<string, LocalValue> {
    #[inline]
    pub unsafe fn construct_move_string_const(this: *mut Self, other: *mut Self) {
        (*this).first = string::new_copy(&raw const (*other).first);

        LocalValue::construct_move(&raw mut (*this).second, &raw mut (*other).second);
    }

    #[inline]
    pub unsafe fn construct_with_u1_string(this: *mut Self, __u1: *const string, __u2: *mut LocalValue) {
        (*this).first = string::new_copy(__u1);

        LocalValue::construct_move(&raw mut (*this).second, __u2);
    }
}

impl pair<DefinitionLocation, string> {
    #[inline]
    pub unsafe fn with_t1_definition_location(__t1: *const DefinitionLocation, __t2: *const string) -> Self {
        Self { first: *__t1, second: string::new_copy(__t2) }
    }

    #[inline]
    pub unsafe fn with_u1_definition_location(__u1: *const DefinitionLocation, __u2: *mut string) -> Self {
        Self { first: *__u1, second: string::new_move(__u2) }
    }
}

impl pair<string, bool> {
    #[inline]
    pub unsafe fn with_pc_bool(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1_2<*mut string>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_bool(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_bool(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1_2<*mut string>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self { first: string::new_move(get_mut_tuple_ref_3::<string>(__first_args)), second: false }
    }
}

impl pair<TypeVector, *const Type> {
    #[inline]
    pub unsafe fn with_pc_type(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const TypeVector>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_type(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_type(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const TypeVector>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self {
            first: TypeVector::new_copy_2(get_mut_tuple_ref_2::<TypeVector>(__first_args)),
            second: std::ptr::null::<Type>(),
        }
    }
}

impl pair<TypeVector, *mut Callable> {
    #[inline]
    pub unsafe fn with_pc_callable(
        __pc: piecewise_construct_t,
        mut __first_args: tuple_1<*const TypeVector>,
        __second_args: tuple_0,
    ) -> Self {
        Self::with_piecewise_construct_t_callable(
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_0),
            rt::zeroed!(__integer_sequence),
        )
    }

    #[inline]
    pub unsafe fn with_piecewise_construct_t_callable(
        p1: piecewise_construct_t,
        __first_args: *mut tuple_1<*const TypeVector>,
        __second_args: tuple_0,
        p4: __integer_sequence_0,
        p5: __integer_sequence,
    ) -> Self {
        Self {
            first: TypeVector::new_copy_2(get_mut_tuple_ref_2::<TypeVector>(__first_args)),
            second: std::ptr::null_mut::<Callable>(),
        }
    }
}

impl rt::Destroy for pair<Option<unsafe fn(*mut *const i8) -> bool>, Symbol> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>) {
        pair::<Option<unsafe fn(*mut *const i8) -> bool>, Symbol>::destroy::<(), 0>(this)
    }
}

impl rt::Destroy for pair<pair<usize, *mut Symbol>, SetItem> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<pair<usize, *mut Symbol>, SetItem>) {
        pair::<pair<usize, *mut Symbol>, SetItem>::destroy_item(this)
    }
}

impl rt::Destroy for pair<string, bool> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, bool>) { pair::<string, bool>::destroy_2(this) }
}

impl rt::Destroy for pair<string, *const AggregateType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, *const AggregateType>) {
        pair::<string, *const AggregateType>::destroy_2(this)
    }
}

impl rt::Destroy for pair<string, *const ClassType> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, *const ClassType>) { pair::<string, *const ClassType>::destroy_2(this) }
}

impl rt::Destroy for pair<string, MapSourcePosition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, MapSourcePosition>) {
        pair::<string, MapSourcePosition>::destroy_string_map(this)
    }
}

impl rt::Destroy for pair<string, optional<*mut Binding<LocalLabel>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, optional<*mut Binding<LocalLabel>>>) {
        pair::<string, optional<*mut Binding<LocalLabel>>>::destroy_2(this)
    }
}

impl rt::Destroy for pair<string, optional<*mut Binding<LocalValue>>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, optional<*mut Binding<LocalValue>>>) {
        pair::<string, optional<*mut Binding<LocalValue>>>::destroy_2(this)
    }
}

impl rt::Destroy for pair<string, pair<AnnotationParameter, SourcePosition>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, pair<AnnotationParameter, SourcePosition>>) {
        pair::<string, pair<AnnotationParameter, SourcePosition>>::destroy_annotation_parameter(this)
    }
}

impl rt::Destroy for PairStringBasicStringExternMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringExternMacro) { PairStringBasicStringExternMacro::destroy_4(this) }
}

impl rt::Destroy for PairStringBasicStringDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringDeclarable) { PairStringBasicStringDeclarable::destroy_4(this) }
}

impl rt::Destroy for pair<string, usize> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, usize>) { pair::<string, usize>::destroy_2(this) }
}

impl rt::Destroy for pair<string, LocalValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, LocalValue>) { pair::<string, LocalValue>::destroy_3(this) }
}

impl rt::Destroy for pair<string, Symbol> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, Symbol>) { pair::<string, Symbol>::destroy_3(this) }
}

impl rt::Destroy for pair<string, VisitResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, VisitResult>) { pair::<string, VisitResult>::destroy_3(this) }
}

impl rt::Destroy for pair<string, JsonValue> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<string, JsonValue>) { pair::<string, JsonValue>::destroy_3(this) }
}

impl rt::Destroy for pair<TypeVector, *const Type> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<TypeVector, *const Type>) { pair::<TypeVector, *const Type>::destroy_5(this) }
}

impl rt::Destroy for pair<TypeVector, *mut Callable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<TypeVector, *mut Callable>) { pair::<TypeVector, *mut Callable>::destroy_5(this) }
}

impl rt::Destroy for pair<*const ExternMacro, string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<*const ExternMacro, string>) {
        pair::<*const ExternMacro, string>::destroy::<(), 0>(this)
    }
}

impl rt::Destroy for pair<SourceId, SetSourceId> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<SourceId, SetSourceId>) { pair::<SourceId, SetSourceId>::destroy_4(this) }
}

impl rt::Destroy for pair<SourceId, VectorSourcePosition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<SourceId, VectorSourcePosition>) {
        pair::<SourceId, VectorSourcePosition>::destroy_4(this)
    }
}

impl rt::Destroy for PairSourceIdConst {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairSourceIdConst) { PairSourceIdConst::destroy_4(this) }
}

impl rt::Destroy for pair<SourceId, PerFileStreams> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<SourceId, PerFileStreams>) {
        pair::<SourceId, PerFileStreams>::destroy::<(), 0>(this)
    }
}

impl rt::Destroy for pair<SourceId, PublishDiagnosticsNotification> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<SourceId, PublishDiagnosticsNotification>) {
        pair::<SourceId, PublishDiagnosticsNotification>::destroy::<(), 0>(this)
    }
}

impl rt::Destroy for PairI32ConstInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairI32ConstInstanceTypeTree) { PairI32ConstInstanceTypeTree::destroy_4(this) }
}

impl rt::Destroy for PairInstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairInstanceTypeTree) { PairInstanceTypeTree::destroy_4(this) }
}

impl rt::Destroy for pair<AnnotationParameter, SourcePosition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<AnnotationParameter, SourcePosition>) {
        pair::<AnnotationParameter, SourcePosition>::destroy_2(this)
    }
}

impl rt::Destroy for pair<DefinitionLocation, string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<DefinitionLocation, string>) {
        pair::<DefinitionLocation, string>::destroy::<(), 0>(this)
    }
}

impl rt::Destroy for pair<*mut GenericCallable, string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<*mut GenericCallable, string>) {
        pair::<*mut GenericCallable, string>::destroy::<(), 0>(this)
    }
}

// [pairs.spec], specialized algorithms

#[inline]
pub unsafe fn eq(__x: pair<usize, *mut Symbol>, __y: pair<usize, *mut Symbol>) -> bool {
    __x.first == __y.first && __x.second == __y.second
}

#[inline]
pub unsafe fn cmp(__x: pair<*mut TorqueMacro, SourceId>, __y: pair<*mut TorqueMacro, SourceId>) -> weak_ordering {
    let c: strong_ordering = Closure::call::<TorqueMacro>(SYNTH_THREE_WAY_STATIC.p(), __x.first, __y.first);
    if !eq_strong_ordering(c, CmpUnspecifiedParam { _empty: 0 }) {
        return c.to_weak_ordering();
    }
    Closure::call_source_id(SYNTH_THREE_WAY_STATIC.p(), __x.second, __y.second)
}

#[inline]
pub unsafe fn make_pair(
    ret: *mut pair<DefinitionLocation, string>,
    __t1: *const DefinitionLocation,
    __t2: *const string,
) {
    *ret = pair::<DefinitionLocation, string>::with_t1_definition_location(__t1, __t2);
}

#[inline]
pub unsafe fn make_pair_basic_string(
    ret: *mut pair<DefinitionLocation, string>,
    __t1: *const DefinitionLocation,
    __t2: *mut string,
) {
    *ret = pair::<DefinitionLocation, string>::with_u1_definition_location(__t1, __t2);
}

pub unsafe fn __try_key_extraction_impl_item(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosureItem,
    p3: TreeEmplaceUniqueClosureItem_2,
    __arg: *mut *const Item,
) -> PairItemTreeIterator {
    TreeEmplaceUniqueClosureItem::call_item(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_type_move(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosureType,
    p3: TreeEmplaceUniqueClosureType_3,
    __arg: *mut *const Type,
) -> PairTypeTreeIterator {
    TreeEmplaceUniqueClosureType::call_type(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_type(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosureType_2,
    p3: TreeEmplaceUniqueClosureType_4,
    __arg: *const *const Type,
) -> PairTypeTreeIterator {
    TreeEmplaceUniqueClosureType_2::call_type(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_torque_macro(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosureTorqueMacro,
    p3: TreeEmplaceUniqueClosureTorqueMacro_2,
    __arg: *const pair<*mut TorqueMacro, SourceId>,
) -> PairTorqueMacroTreeIterator {
    TreeEmplaceUniqueClosureTorqueMacro::call_torque_macro(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_cpp_include(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosureCppInclude,
    p3: TreeEmplaceUniqueClosureCppInclude_2,
    __arg: *mut CppInclude,
) -> PairCppIncludeTreeIterator {
    TreeEmplaceUniqueClosureCppInclude::call::<
        CppInclude,
        LessVoid,
        __lazy_synth_three_way_comparator_2<LessVoid, CppInclude>,
    >(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_source_id(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosureSourceId_2,
    p3: TreeEmplaceUniqueClosureSourceId_5,
    __arg: *const SourceId,
) -> PairSourceIdTreeIterator {
    TreeEmplaceUniqueClosureSourceId_2::call_source_id(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_source_id_move(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosureSourceId_3,
    p3: TreeEmplaceUniqueClosureSourceId_4,
    __arg: *mut SourceId,
) -> PairSourceIdTreeIterator {
    TreeEmplaceUniqueClosureSourceId_3::call_source_id(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_pair_string(
    p1: __priority_tag_1,
    __with_key: HashTableEmplaceUniqueClosureStringHashValueTypeString,
    p3: HashTableEmplaceUniqueClosureStringHashValueTypeString_2,
    __arg: *const pair<string, string>,
) -> pair<__hash_iterator<*mut HashNodeStringBasicStringString>, bool> {
    HashTableEmplaceUniqueClosureStringHashValueTypeString::call(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_pair_instance_type_tree(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosureInstanceTypeTree,
    p3: TreeEmplaceUniqueClosureInstanceTypeTree_2,
    __arg: *mut PairInstanceTypeTree,
) -> PairInstanceTypeTreeValueType {
    TreeEmplaceUniqueClosureInstanceTypeTree::call_instance_type_tree(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_pair_definition_location(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosureDefinitionLocation,
    p3: TreeEmplaceUniqueClosureDefinitionLocation_2,
    __arg: *mut pair<DefinitionLocation, string>,
) -> PairDefinitionLocation {
    TreeEmplaceUniqueClosureDefinitionLocation::call::<
        DefinitionLocation,
        MapValueCompareStringVoidDefinitionLocation,
        LazySynthThreeWayComparatorStringBasicStringDefinitionLocation,
    >(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_piecewise_construct_t(
    p1: __priority_tag_1,
    __with_key: TreeEmplaceUniqueClosureStringMap,
    p3: TreeEmplaceUniqueClosureStringMap_2,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple_1<*const string>,
    __tuple2: *mut tuple_0,
) -> PairStringValueTypeStringMapSourcePosition {
    TreeEmplaceUniqueClosureStringMap::call_piecewise_construct_t(
        &raw const __with_key,
        get_mut_tuple_ref_2::<string>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

/// This function tries extracting the given _KeyT from _Args...
/// If it succeeds to extract the key, it calls the `__with_key` function with the extracted key and all of the
/// arguments. Otherwise it calls the `__without_key` function with all of the arguments.
///
/// Both `__with_key` and `__without_key` must take all arguments by reference.
pub unsafe fn __try_key_extraction_item(
    __with_key: TreeEmplaceUniqueClosureItem,
    __without_key: TreeEmplaceUniqueClosureItem_2,
    __args: *mut *const Item,
) -> PairItemTreeIterator {
    __try_key_extraction_impl_item(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_type_move(
    __with_key: TreeEmplaceUniqueClosureType,
    __without_key: TreeEmplaceUniqueClosureType_3,
    __args: *mut *const Type,
) -> PairTypeTreeIterator {
    __try_key_extraction_impl_type_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_type(
    __with_key: TreeEmplaceUniqueClosureType_2,
    __without_key: TreeEmplaceUniqueClosureType_4,
    __args: *const *const Type,
) -> PairTypeTreeIterator {
    __try_key_extraction_impl_type(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_torque_macro(
    __with_key: TreeEmplaceUniqueClosureTorqueMacro,
    __without_key: TreeEmplaceUniqueClosureTorqueMacro_2,
    __args: *const pair<*mut TorqueMacro, SourceId>,
) -> PairTorqueMacroTreeIterator {
    __try_key_extraction_impl_torque_macro(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_string(
    __with_key: HashTableEmplaceUniqueClosureStringHashValueTypeString,
    __without_key: HashTableEmplaceUniqueClosureStringHashValueTypeString_2,
    __args: *const pair<string, string>,
) -> pair<__hash_iterator<*mut HashNodeStringBasicStringString>, bool> {
    __try_key_extraction_impl_pair_string(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_emplace_unique_closure(
    __with_key: TreeEmplaceUniqueClosureStringMap,
    __without_key: TreeEmplaceUniqueClosureStringMap_2,
    __args: *const piecewise_construct_t,
    __args_2: *mut tuple_1<*const string>,
    __args_3: *mut tuple_0,
) -> PairStringValueTypeStringMapSourcePosition {
    __try_key_extraction_impl_piecewise_construct_t(
        rt::zeroed!(__priority_tag_1),
        __with_key,
        __without_key,
        __args,
        __args_2,
        __args_3,
    )
}

pub unsafe fn __try_key_extraction_instance_type_tree(
    __with_key: TreeEmplaceUniqueClosureInstanceTypeTree,
    __without_key: TreeEmplaceUniqueClosureInstanceTypeTree_2,
    __args: *mut PairInstanceTypeTree,
) -> PairInstanceTypeTreeValueType {
    __try_key_extraction_impl_pair_instance_type_tree(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_cpp_include(
    __with_key: TreeEmplaceUniqueClosureCppInclude,
    __without_key: TreeEmplaceUniqueClosureCppInclude_2,
    __args: *mut CppInclude,
) -> PairCppIncludeTreeIterator {
    __try_key_extraction_impl_cpp_include(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_definition_location(
    __with_key: TreeEmplaceUniqueClosureDefinitionLocation,
    __without_key: TreeEmplaceUniqueClosureDefinitionLocation_2,
    __args: *mut pair<DefinitionLocation, string>,
) -> PairDefinitionLocation {
    __try_key_extraction_impl_pair_definition_location(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_source_id(
    __with_key: TreeEmplaceUniqueClosureSourceId_2,
    __without_key: TreeEmplaceUniqueClosureSourceId_5,
    __args: *const SourceId,
) -> PairSourceIdTreeIterator {
    __try_key_extraction_impl_source_id(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_source_id_move(
    __with_key: TreeEmplaceUniqueClosureSourceId_3,
    __without_key: TreeEmplaceUniqueClosureSourceId_4,
    __args: *mut SourceId,
) -> PairSourceIdTreeIterator {
    __try_key_extraction_impl_source_id_move(rt::zeroed!(__priority_tag_1), __with_key, __without_key, __args)
}
