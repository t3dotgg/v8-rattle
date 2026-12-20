//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/default_three_way_comparator.h, third_party/libc++/src/include/__utility/exception_guard.h, third_party/libc++/src/include/__utility/lazy_synth_three_way_comparator.h, third_party/libc++/src/include/__utility/pair.h, third_party/libc++/src/include/__utility/try_key_extraction.h

use crate::lib::string;
use crate::lib::compare::{
    Closure, CmpUnspecifiedParam, SYNTH_THREE_WAY_STATIC, eq_strong_ordering, gt, gt_strong_ordering,
    lt_strong_ordering, lt_weak_ordering, strong_ordering, weak_ordering,
};
use crate::lib::functional::LessVoid;
use crate::lib::hash_table::{
    HashIteratorBlock, HashIteratorClassType, HashIteratorMacro, HashIteratorString,
    HashTableEmplaceUniqueClosureBlockPtrBlock, HashTableEmplaceUniqueClosureBlockPtrBlock_2,
    HashTableEmplaceUniqueClosureCallable, HashTableEmplaceUniqueClosureCallable_2,
    HashTableEmplaceUniqueClosureClassTypePtr, HashTableEmplaceUniqueClosureClassTypePtr_2,
    HashTableEmplaceUniqueClosureExpressionPtrMoveTuple, HashTableEmplaceUniqueClosureExpressionPtrMoveTuple_2,
    HashTableEmplaceUniqueClosureMacro, HashTableEmplaceUniqueClosureMacro_2,
    HashTableEmplaceUniqueClosureStringBasicStringString, HashTableEmplaceUniqueClosureStringBasicStringString_2,
    HashTableEmplaceUniqueClosureStringMoveTupleBool, HashTableEmplaceUniqueClosureStringMoveTupleBool_2,
    HashTableEmplaceUniqueClosureUsizeHashValueTypeUsize, HashTableEmplaceUniqueClosureUsizeHashValueTypeUsize_2,
};
use crate::lib::map::MapSourcePosition;
use crate::lib::memory::{
    AllocatorDestroyRangeReverseAnnotation, AllocatorDestroyRangeReverseBitField,
    AllocatorDestroyRangeReverseClassFieldExpression, AllocatorDestroyRangeReverseConditionalAnnotation,
    AllocatorDestroyRangeReverseEnumDescription, AllocatorDestroyRangeReverseEnumDescriptionEntry,
    AllocatorDestroyRangeReverseEnumEntry, AllocatorDestroyRangeReverseField,
    AllocatorDestroyRangeReverseFunctionParameter, AllocatorDestroyRangeReverseGenericCallable,
    AllocatorDestroyRangeReverseInstruction, AllocatorDestroyRangeReverseJsonValue_2,
    AllocatorDestroyRangeReverseKytheInlineMetadata, AllocatorDestroyRangeReverseLabelAndTypes,
    AllocatorDestroyRangeReverseLabelDeclaration, AllocatorDestroyRangeReverseParseResult,
    AllocatorDestroyRangeReverseSignature, AllocatorDestroyRangeReverseStringBasicString,
    AllocatorDestroyRangeReverseStringPairJsonValue_2, AllocatorDestroyRangeReverseStringPairString,
    AllocatorDestroyRangeReverseTemplateParameter, AllocatorDestroyRangeReverseTorqueMessage,
    AllocatorDestroyRangeReverseTypeChecker, AllocatorDestroyRangeReverseVisitResult, UniquePtrInstanceTypeTree,
    UniquePtrStringValueTypeTreeNodeStringBasicString,
};
use crate::lib::set::{SetItem, SetSourceId};
use crate::lib::string::basic_string;
use crate::lib::tree::{
    TreeEmplaceUniqueClosureCppInclude, TreeEmplaceUniqueClosureCppInclude_2,
    TreeEmplaceUniqueClosureDefinitionLocation, TreeEmplaceUniqueClosureDefinitionLocation_2,
    TreeEmplaceUniqueClosureInstanceTypeTree, TreeEmplaceUniqueClosureInstanceTypeTree_2,
    TreeEmplaceUniqueClosureSourceIdSourceId, TreeEmplaceUniqueClosureSourceIdSourceId_2,
    TreeEmplaceUniqueClosureSourceIdSourceId_3, TreeEmplaceUniqueClosureSourceIdSourceId_4,
    TreeEmplaceUniqueClosureStringBasicStringI8, TreeEmplaceUniqueClosureStringBasicStringI8Allocator,
    TreeEmplaceUniqueClosureStringBasicStringI8Allocator_2, TreeEmplaceUniqueClosureStringBasicStringI8_2,
    TreeEmplaceUniqueClosureStringMoveTupleJsonValue, TreeEmplaceUniqueClosureStringMoveTupleJsonValue_2,
    TreeEmplaceUniqueClosureStringMoveTupleStringString, TreeEmplaceUniqueClosureStringMoveTupleStringString_2,
    TreeEmplaceUniqueClosureStringTupleJsonValue, TreeEmplaceUniqueClosureStringTupleJsonValue_2,
    TreeEmplaceUniqueClosureStringValueTypeJsonValue, TreeEmplaceUniqueClosureStringValueTypeJsonValue_2,
    TreeInsertRangeUniqueClosureStringPtr, TreeInsertRangeUniqueClosureStringPtr_2, TreeIteratorCppInclude,
    TreeIteratorI8CharTraits, TreeIteratorInstanceTypeTreeInstanceTypeTree, TreeIteratorJsonValue,
    TreeIteratorSourceId, TreeIteratorStringBasicStringConst, TreeIteratorStringBasicStringDefinitionLocation,
};
use crate::lib::tuple::{get_0, tuple, tuple_5};
use crate::lib::utility::{
    DefaultThreeWayComparatorString, DefaultThreeWayComparatorTorqueMacro, IntegerSequence0_3, LazyCompareResultFn,
    LazyCompareResultSourceId, LazySynthThreeWayComparatorTorqueMacro,
    PairCallablePtrHashValueTypeHashNodePtrHashIterator, PairDefinitionLocationConst, PairExpression,
    PairExternMacroPtrConst, PairFnConst, PairGenericCallable, PairSourceId, PairStringBasicStringConstAggregateType,
    PairStringBasicStringConstAnnotationParameter, PairStringBasicStringConstBool, PairStringBasicStringConstClassType,
    PairStringBasicStringConstDeclarable, PairStringBasicStringConstExternMacro, PairStringBasicStringConstJsonValue,
    PairStringBasicStringConstLocalLabel, PairStringBasicStringConstLocalValue,
    PairStringBasicStringConstLocalValueBindingPtrOptional, PairStringBasicStringConstStringBasicStringConst,
    PairStringBasicStringConstStringMapSourcePosition, PairStringBasicStringConstSymbol,
    PairStringBasicStringConstUsize, PairStringBasicStringConstVisitResult, PairStringHashNodePtrHashIterator,
    PairUsizeHashValueTypeHashNodePtrHashIterator_7, PairUsizePairConstItem, PriorityTag1, __eager_compare_result,
    __exception_guard_exceptions, __integer_sequence, __lazy_compare_result, pair, piecewise_construct_t,
};
use crate::lib::vector::{
    VectorDeclarablePtrAllocator, VectorDestroyVectorBlockPtrAllocator_2, VectorDestroyVectorConditionalAnnotation,
    VectorDestroyVectorDeclarablePtrAllocator, VectorDestroyVectorDeclarationPtrAllocator,
    VectorDestroyVectorDefinitionLocation, VectorDestroyVectorElementOfImplCorpusTypeAllocator,
    VectorDestroyVectorExpressionPtrAllocator_2, VectorDestroyVectorGenericCallablePtrPairAllocator,
    VectorDestroyVectorGenericParameter, VectorDestroyVectorIdentifier_2, VectorDestroyVectorJsonObject,
    VectorDestroyVectorLabelDeclaration, VectorDestroyVectorLocalLabelBindingPtrAllocator,
    VectorDestroyVectorStatementPtrAllocator_2, VectorDestroyVectorStringAllocator,
    VectorDestroyVectorStringPairAllocatorString, VectorDestroyVectorSymbolPtrAllocator,
    VectorDestroyVectorTemplateParameter, VectorDestroyVectorTypeChecker, VectorDestroyVectorTypeExpression,
    VectorDestroyVectorTypePtrAllocator, VectorDestroyVectorTypePtrOptionalAllocator, VectorDestroyVectorVisitResult,
    VectorSourcePositionPairAllocator, VectorTypePtrAllocator,
};
use crate::src::torque::ast::{AnnotationParameter, Expression};
use crate::src::torque::cfg::Block;
use crate::src::torque::declarable::{Callable, Macro, TorqueMacro};
use crate::src::torque::earley_parser::Symbol;
use crate::src::torque::global_context::{CppInclude, PerFileStreams};
use crate::src::torque::implementation_visitor::LocalValue;
use crate::src::torque::instance_type_generator::{CompareUnconstrainedTypes, InstanceTypeTree};
use crate::src::torque::instructions::DefinitionLocation;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{SourceId, SourcePosition};
use crate::src::torque::types::{ClassType, Type, TypeLess};

impl DefaultThreeWayComparatorTorqueMacro {
    #[inline]
    pub unsafe fn call_torque_macro(
        __lhs: pair<*mut TorqueMacro, SourceId>,
        __rhs: pair<*mut TorqueMacro, SourceId>,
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

impl DefaultThreeWayComparatorString {
    #[inline]
    pub unsafe fn call_string_basic_string(__lhs: *const basic_string<i8>, __rhs: *const basic_string<i8>) -> i32 {
        let res: strong_ordering = string::cmp(__lhs, __rhs);
        if lt_strong_ordering(res, CmpUnspecifiedParam { _empty: 0 }) {
            return -1;
        }
        if gt_strong_ordering(res, CmpUnspecifiedParam { _empty: 0 }) {
            return 1;
        }
        0
    }
}

impl __exception_guard_exceptions<VectorDestroyVectorStringPairAllocatorString> {
    #[inline]
    pub unsafe fn destroy_destroy_vector(this: *mut Self) {
        if !(*this).__completed {
            VectorDestroyVectorStringPairAllocatorString::call_8(&raw mut (*this).__rollback);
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
//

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

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseStringBasicString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseStringBasicString>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseStringBasicString>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseAnnotation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseAnnotation>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseAnnotation>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseBitField> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseBitField>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseBitField>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseClassFieldExpression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseClassFieldExpression>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseClassFieldExpression>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseConditionalAnnotation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseConditionalAnnotation>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseConditionalAnnotation>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseEnumDescriptionEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseEnumDescriptionEntry>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseEnumDescriptionEntry>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseEnumDescription> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseEnumDescription>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseEnumDescription>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseEnumEntry> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseEnumEntry>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseEnumEntry>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseField> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseField>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseField>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseKytheInlineMetadata> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseKytheInlineMetadata>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseKytheInlineMetadata>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseInstruction> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseInstruction>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseInstruction>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseLabelAndTypes> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseLabelAndTypes>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseLabelAndTypes>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseLabelDeclaration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseLabelDeclaration>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseLabelDeclaration>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseParseResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseParseResult>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseParseResult>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseSignature> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseSignature>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseSignature>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseTorqueMessage> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseTorqueMessage>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseTorqueMessage>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseTypeChecker> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseTypeChecker>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseTypeChecker>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseVisitResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseVisitResult>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseVisitResult>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseFunctionParameter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseFunctionParameter>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseFunctionParameter>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseTemplateParameter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseTemplateParameter>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseTemplateParameter>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<AllocatorDestroyRangeReverseJsonValue_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<AllocatorDestroyRangeReverseJsonValue_2>) {
        __exception_guard_exceptions::<AllocatorDestroyRangeReverseJsonValue_2>::destroy(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorJsonObject> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorJsonObject>) {
        __exception_guard_exceptions::<VectorDestroyVectorJsonObject>::destroy_3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorTypePtrAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorTypePtrAllocator>) {
        __exception_guard_exceptions::<VectorDestroyVectorTypePtrAllocator>::destroy_3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorTypePtrOptionalAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorTypePtrOptionalAllocator>) {
        __exception_guard_exceptions::<VectorDestroyVectorTypePtrOptionalAllocator>::destroy_3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorStringPairAllocatorString> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorStringPairAllocatorString>) {
        __exception_guard_exceptions::<VectorDestroyVectorStringPairAllocatorString>::destroy_destroy_vector(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorGenericCallablePtrPairAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorGenericCallablePtrPairAllocator>) {
        __exception_guard_exceptions::<VectorDestroyVectorGenericCallablePtrPairAllocator>::destroy_4(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorStringAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorStringAllocator>) {
        __exception_guard_exceptions::<VectorDestroyVectorStringAllocator>::destroy_4(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorElementOfImplCorpusTypeAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorElementOfImplCorpusTypeAllocator>) {
        __exception_guard_exceptions::<VectorDestroyVectorElementOfImplCorpusTypeAllocator>::destroy_3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorLocalLabelBindingPtrAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorLocalLabelBindingPtrAllocator>) {
        __exception_guard_exceptions::<VectorDestroyVectorLocalLabelBindingPtrAllocator>::destroy_3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorBlockPtrAllocator_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorBlockPtrAllocator_2>) {
        __exception_guard_exceptions::<VectorDestroyVectorBlockPtrAllocator_2>::destroy_3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorConditionalAnnotation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorConditionalAnnotation>) {
        __exception_guard_exceptions::<VectorDestroyVectorConditionalAnnotation>::destroy_4(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorDeclarablePtrAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorDeclarablePtrAllocator>) {
        __exception_guard_exceptions::<VectorDestroyVectorDeclarablePtrAllocator>::destroy_3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorDeclarationPtrAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorDeclarationPtrAllocator>) {
        __exception_guard_exceptions::<VectorDestroyVectorDeclarationPtrAllocator>::destroy_3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorDefinitionLocation> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorDefinitionLocation>) {
        __exception_guard_exceptions::<VectorDestroyVectorDefinitionLocation>::destroy_3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorExpressionPtrAllocator_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorExpressionPtrAllocator_2>) {
        __exception_guard_exceptions::<VectorDestroyVectorExpressionPtrAllocator_2>::destroy_3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorGenericParameter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorGenericParameter>) {
        __exception_guard_exceptions::<VectorDestroyVectorGenericParameter>::destroy_3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorIdentifier_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorIdentifier_2>) {
        __exception_guard_exceptions::<VectorDestroyVectorIdentifier_2>::destroy_3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorLabelDeclaration> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorLabelDeclaration>) {
        __exception_guard_exceptions::<VectorDestroyVectorLabelDeclaration>::destroy_4(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorStatementPtrAllocator_2> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorStatementPtrAllocator_2>) {
        __exception_guard_exceptions::<VectorDestroyVectorStatementPtrAllocator_2>::destroy_3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorSymbolPtrAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorSymbolPtrAllocator>) {
        __exception_guard_exceptions::<VectorDestroyVectorSymbolPtrAllocator>::destroy_3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorTypeChecker> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorTypeChecker>) {
        __exception_guard_exceptions::<VectorDestroyVectorTypeChecker>::destroy_4(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorTypeExpression> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorTypeExpression>) {
        __exception_guard_exceptions::<VectorDestroyVectorTypeExpression>::destroy_3(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorVisitResult> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorVisitResult>) {
        __exception_guard_exceptions::<VectorDestroyVectorVisitResult>::destroy_4(this)
    }
}

impl rt::Destroy for __exception_guard_exceptions<VectorDestroyVectorTemplateParameter> {
    #[inline(always)]
    unsafe fn destroy(this: *mut __exception_guard_exceptions<VectorDestroyVectorTemplateParameter>) {
        __exception_guard_exceptions::<VectorDestroyVectorTemplateParameter>::destroy_4(this)
    }
}

impl LazyCompareResultSourceId {
    #[inline]
    pub unsafe fn __less_source_id(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call_source_id(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_source_id(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call_source_id(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl LazyCompareResultFn {
    #[inline]
    pub unsafe fn __less_fn(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call_fn(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_fn(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call_fn(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, CppInclude> {
    #[inline]
    pub unsafe fn __less_cpp_include(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call_2::<*const CppInclude>((*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_cpp_include(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call_2::<*const CppInclude>((*this).__rhs, (*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, DefinitionLocation> {
    #[inline]
    pub unsafe fn __less_definition_location(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call_3::<DefinitionLocation>((*this).__lhs, (*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_definition_location(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call_3::<DefinitionLocation>((*this).__rhs, (*this).__lhs);
        result
    }
}

impl __lazy_compare_result<LessVoid, SourceId> {
    #[inline]
    pub unsafe fn __less_source_id(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call_source_id(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_source_id(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call_source_id(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<CompareUnconstrainedTypes, *mut InstanceTypeTree> {
    #[inline]
    pub unsafe fn __less_instance_type_tree(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_instance_type_tree(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call(*(*this).__rhs, *(*this).__lhs);
        result
    }
}

impl __lazy_compare_result<TypeLess, *const Type> {
    #[inline]
    pub unsafe fn __less_type(this: *const Self) -> bool {
        let result: bool = (*(*this).__comp).call(*(*this).__lhs, *(*this).__rhs);
        result
    }

    #[inline]
    pub unsafe fn __greater_type(this: *const Self) -> bool {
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
        __eager_compare_result::new(DefaultThreeWayComparatorTorqueMacro::call_torque_macro(__lhs, __rhs))
    }
}

impl PairUsizePairConstItem {
    #[inline]
    pub unsafe fn destroy_item(this: *mut Self) { SetItem::destroy_4(&raw mut (*this).second); }
}

impl PairStringBasicStringConstStringMapSourcePosition {
    #[inline]
    pub unsafe fn destroy_string_map(this: *mut Self) {
        MapSourcePosition::destroy_9(&raw mut (*this).second);
        <basic_string<i8>>::destroy(&raw mut (*this).first);
    }
}

impl PairStringBasicStringConstAnnotationParameter {
    #[inline]
    pub unsafe fn destroy_annotation_parameter(this: *mut Self) {
        pair::<AnnotationParameter, SourcePosition>::destroy_4(&raw mut (*this).second);
        <basic_string<i8>>::destroy(&raw mut (*this).first);
    }

    #[inline]
    pub unsafe fn construct_with_t1_string_basic_string_const(
        this: *mut Self,
        __t1: *const basic_string<i8>,
        __t2: *const pair<AnnotationParameter, SourcePosition>,
    ) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).first, __t1);

        pair::<AnnotationParameter, SourcePosition>::construct_copy_pair(&raw mut (*this).second, __t2);
    }
}

impl PairStringBasicStringConstStringBasicStringConst {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct(&raw mut (*this).first);
        <basic_string<i8>>::construct(&raw mut (*this).second);
    }

    #[inline]
    pub unsafe fn construct_with_u1_string_string(
        this: *mut Self,
        __u1: *mut basic_string<i8>,
        __u2: *const basic_string<i8>,
    ) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).first, __u1);

        <basic_string<i8>>::construct_copy(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn construct_with_u1_string_ref_string_ref(
        this: *mut Self,
        __u1: *mut basic_string<i8>,
        __u2: *mut basic_string<i8>,
    ) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).first, __u1);

        <basic_string<i8>>::construct_copy(&raw mut (*this).second, __u2);
    }

    #[inline]
    pub unsafe fn assign_move_string(this: *mut Self, __p: *mut Self) -> *mut Self {
        <basic_string<i8>>::assign_move(&raw mut (*this).first, &raw mut (*__p).first);
        <basic_string<i8>>::assign_move(&raw mut (*this).second, &raw mut (*__p).second);
        this
    }
}

impl PairStringBasicStringConstJsonValue {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct(&raw mut (*this).first);
        (*this).second = rt::zeroed!(JsonValue);
        JsonValue::construct(&raw mut (*this).second);
    }
}

impl PairDefinitionLocationConst {
    #[inline]
    pub unsafe fn construct_with_t1_definition_location(
        this: *mut Self,
        __t1: *const DefinitionLocation,
        __t2: *const basic_string<i8>,
    ) {
        (*this).first = *__t1;
        <basic_string<i8>>::construct_copy(&raw mut (*this).second, __t2);
    }

    #[inline]
    pub unsafe fn construct_with_u1_string_basic_string(
        this: *mut Self,
        __u1: *const DefinitionLocation,
        __u2: *mut basic_string<i8>,
    ) {
        (*this).first = *__u1;
        <basic_string<i8>>::construct_move(&raw mut (*this).second, __u2);
    }
}

impl PairStringBasicStringConstLocalValue {
    #[inline]
    pub unsafe fn construct_with_u1_local_value(this: *mut Self, __u1: *const basic_string<i8>, __u2: *mut LocalValue) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).first, __u1);

        LocalValue::construct_move(&raw mut (*this).second, __u2);
    }
}

impl PairStringBasicStringConstBool {
    #[inline]
    pub unsafe fn construct_with_pc_bool(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: tuple<*mut basic_string<i8>>,
        __second_args: tuple_5,
    ) {
        Self::construct_with_piecewise_construct_t_bool(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(IntegerSequence0_3),
            rt::zeroed!(__integer_sequence),
        );
    }

    #[inline]
    pub unsafe fn construct_with_piecewise_construct_t_bool(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut tuple<*mut basic_string<i8>>,
        __second_args: tuple_5,
        p4: IntegerSequence0_3,
        p5: __integer_sequence,
    ) {
        <basic_string<i8>>::construct_move(&raw mut (*this).first, get_0::<*mut basic_string<i8>>(__first_args));
        (*this).second = false;
    }
}

impl rt::Destroy for PairFnConst {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairFnConst) { PairFnConst::destroy::<(), 0>(this) }
}

impl rt::Destroy for PairUsizePairConstItem {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairUsizePairConstItem) { PairUsizePairConstItem::destroy_item(this) }
}

impl rt::Destroy for PairStringBasicStringConstBool {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstBool) { PairStringBasicStringConstBool::destroy_4(this) }
}

impl rt::Destroy for PairStringBasicStringConstAggregateType {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstAggregateType) {
        PairStringBasicStringConstAggregateType::destroy_4(this)
    }
}

impl rt::Destroy for PairStringBasicStringConstClassType {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstClassType) {
        PairStringBasicStringConstClassType::destroy_4(this)
    }
}

impl rt::Destroy for PairStringBasicStringConstStringMapSourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstStringMapSourcePosition) {
        PairStringBasicStringConstStringMapSourcePosition::destroy_string_map(this)
    }
}

impl rt::Destroy for PairStringBasicStringConstLocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstLocalLabel) {
        PairStringBasicStringConstLocalLabel::destroy_4(this)
    }
}

impl rt::Destroy for PairStringBasicStringConstLocalValueBindingPtrOptional {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstLocalValueBindingPtrOptional) {
        PairStringBasicStringConstLocalValueBindingPtrOptional::destroy_4(this)
    }
}

impl rt::Destroy for PairStringBasicStringConstAnnotationParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstAnnotationParameter) {
        PairStringBasicStringConstAnnotationParameter::destroy_annotation_parameter(this)
    }
}

impl rt::Destroy for PairStringBasicStringConstExternMacro {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstExternMacro) {
        PairStringBasicStringConstExternMacro::destroy_9(this)
    }
}

impl rt::Destroy for PairStringBasicStringConstDeclarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstDeclarable) {
        PairStringBasicStringConstDeclarable::destroy_9(this)
    }
}

impl rt::Destroy for PairStringBasicStringConstUsize {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstUsize) { PairStringBasicStringConstUsize::destroy_4(this) }
}

impl rt::Destroy for PairStringBasicStringConstLocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstLocalValue) {
        PairStringBasicStringConstLocalValue::destroy_6(this)
    }
}

impl rt::Destroy for PairStringBasicStringConstSymbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstSymbol) { PairStringBasicStringConstSymbol::destroy_6(this) }
}

impl rt::Destroy for PairStringBasicStringConstVisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstVisitResult) {
        PairStringBasicStringConstVisitResult::destroy_6(this)
    }
}

impl rt::Destroy for PairStringBasicStringConstJsonValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairStringBasicStringConstJsonValue) {
        PairStringBasicStringConstJsonValue::destroy_6(this)
    }
}

impl rt::Destroy for pair<VectorTypePtrAllocator, *const Type> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<VectorTypePtrAllocator, *const Type>) {
        pair::<VectorTypePtrAllocator, *const Type>::destroy_10(this)
    }
}

impl rt::Destroy for pair<VectorTypePtrAllocator, *mut Callable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<VectorTypePtrAllocator, *mut Callable>) {
        pair::<VectorTypePtrAllocator, *mut Callable>::destroy_10(this)
    }
}

impl rt::Destroy for PairExternMacroPtrConst {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairExternMacroPtrConst) { PairExternMacroPtrConst::destroy::<(), 0>(this) }
}

impl rt::Destroy for pair<SourceId, SetSourceId> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<SourceId, SetSourceId>) { pair::<SourceId, SetSourceId>::destroy_11(this) }
}

impl rt::Destroy for pair<SourceId, VectorSourcePositionPairAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<SourceId, VectorSourcePositionPairAllocator>) {
        pair::<SourceId, VectorSourcePositionPairAllocator>::destroy_12(this)
    }
}

impl rt::Destroy for pair<SourceId, VectorDeclarablePtrAllocator> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<SourceId, VectorDeclarablePtrAllocator>) {
        pair::<SourceId, VectorDeclarablePtrAllocator>::destroy_12(this)
    }
}

impl rt::Destroy for pair<SourceId, PerFileStreams> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<SourceId, PerFileStreams>) {
        pair::<SourceId, PerFileStreams>::destroy::<(), 0>(this)
    }
}

impl rt::Destroy for PairSourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairSourceId) { PairSourceId::destroy::<(), 0>(this) }
}

impl rt::Destroy for pair<i32, UniquePtrInstanceTypeTree> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<i32, UniquePtrInstanceTypeTree>) {
        pair::<i32, UniquePtrInstanceTypeTree>::destroy_2(this)
    }
}

impl rt::Destroy for pair<*mut InstanceTypeTree, UniquePtrInstanceTypeTree> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<*mut InstanceTypeTree, UniquePtrInstanceTypeTree>) {
        pair::<*mut InstanceTypeTree, UniquePtrInstanceTypeTree>::destroy_2(this)
    }
}

impl rt::Destroy for pair<AnnotationParameter, SourcePosition> {
    #[inline(always)]
    unsafe fn destroy(this: *mut pair<AnnotationParameter, SourcePosition>) {
        pair::<AnnotationParameter, SourcePosition>::destroy_4(this)
    }
}

impl rt::Destroy for PairDefinitionLocationConst {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairDefinitionLocationConst) { PairDefinitionLocationConst::destroy::<(), 0>(this) }
}

impl rt::Destroy for PairGenericCallable {
    #[inline(always)]
    unsafe fn destroy(this: *mut PairGenericCallable) { PairGenericCallable::destroy::<(), 0>(this) }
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
pub unsafe fn make_pair_string(
    ret: *mut PairDefinitionLocationConst,
    __t1: *const DefinitionLocation,
    __t2: *const basic_string<i8>,
) {
    PairDefinitionLocationConst::construct_with_t1_definition_location(ret, __t1, __t2);
}

#[inline]
pub unsafe fn make_pair_string_basic_string(
    ret: *mut PairDefinitionLocationConst,
    __t1: *const DefinitionLocation,
    __t2: *mut basic_string<i8>,
) {
    PairDefinitionLocationConst::construct_with_u1_string_basic_string(ret, __t1, __t2);
}

pub unsafe fn __try_key_extraction_impl_class_type(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureClassTypePtr,
    p3: HashTableEmplaceUniqueClosureClassTypePtr_2,
    __arg: *mut *const ClassType,
) -> pair<HashIteratorClassType, bool> {
    HashTableEmplaceUniqueClosureClassTypePtr::call_class_type(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_macro(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureMacro,
    p3: HashTableEmplaceUniqueClosureMacro_2,
    __arg: *const *const Macro,
) -> pair<HashIteratorMacro, bool> {
    HashTableEmplaceUniqueClosureMacro::call_macro(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_string___hash_node_ptr___hash_iterator_pair(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureStringBasicStringString,
    p3: HashTableEmplaceUniqueClosureStringBasicStringString_2,
    __arg: *const basic_string<i8>,
) -> PairStringHashNodePtrHashIterator {
    HashTableEmplaceUniqueClosureStringBasicStringString::call_string_basic_string(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_string___tree_iterator_pair_string(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureStringBasicStringI8Allocator,
    p3: TreeEmplaceUniqueClosureStringBasicStringI8Allocator_2,
    __arg: *const basic_string<i8>,
) -> pair<TreeIteratorI8CharTraits, bool> {
    TreeEmplaceUniqueClosureStringBasicStringI8Allocator::call_string::<*const basic_string<i8>>(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_string___tree_iterator_pair_string_basic_string(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureStringBasicStringI8,
    p3: TreeEmplaceUniqueClosureStringBasicStringI8_2,
    __arg: *mut basic_string<i8>,
) -> pair<TreeIteratorI8CharTraits, bool> {
    TreeEmplaceUniqueClosureStringBasicStringI8::call_string::<*mut basic_string<i8>>(
        &raw const __with_key,
        __arg,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_void(
    p1: PriorityTag1,
    __with_key: TreeInsertRangeUniqueClosureStringPtr,
    p3: TreeInsertRangeUniqueClosureStringPtr_2,
    __arg: *const basic_string<i8>,
) {
    TreeInsertRangeUniqueClosureStringPtr::call_string_ptr(&raw const __with_key, __arg, __arg);
}

pub unsafe fn __try_key_extraction_impl_block(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureBlockPtrBlock,
    p3: HashTableEmplaceUniqueClosureBlockPtrBlock_2,
    __arg: *const *mut Block,
) -> pair<HashIteratorBlock, bool> {
    HashTableEmplaceUniqueClosureBlockPtrBlock::call_block_ptr(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_cpp_include(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureCppInclude,
    p3: TreeEmplaceUniqueClosureCppInclude_2,
    __arg: *mut CppInclude,
) -> pair<TreeIteratorCppInclude, bool> {
    TreeEmplaceUniqueClosureCppInclude::call_cpp_include(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_source_id_source_id(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureSourceIdSourceId,
    p3: TreeEmplaceUniqueClosureSourceIdSourceId_4,
    __arg: *const SourceId,
) -> pair<TreeIteratorSourceId, bool> {
    TreeEmplaceUniqueClosureSourceIdSourceId::call_source_id(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_source_id_source_id_move(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureSourceIdSourceId_2,
    p3: TreeEmplaceUniqueClosureSourceIdSourceId_3,
    __arg: *mut SourceId,
) -> pair<TreeIteratorSourceId, bool> {
    TreeEmplaceUniqueClosureSourceIdSourceId_2::call_source_id(&raw const __with_key, __arg, __arg)
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_string(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureStringValueTypeJsonValue,
    p3: TreeEmplaceUniqueClosureStringValueTypeJsonValue_2,
    __arg: *mut PairStringBasicStringConstJsonValue,
) -> pair<TreeIteratorJsonValue, bool> {
    TreeEmplaceUniqueClosureStringValueTypeJsonValue::call_string___value_type(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_usize(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureUsizeHashValueTypeUsize,
    p3: HashTableEmplaceUniqueClosureUsizeHashValueTypeUsize_2,
    __arg: *mut pair<usize, usize>,
) -> PairUsizeHashValueTypeHashNodePtrHashIterator_7 {
    HashTableEmplaceUniqueClosureUsizeHashValueTypeUsize::call_usize___hash_value_type(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_instance_type_tree(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureInstanceTypeTree,
    p3: TreeEmplaceUniqueClosureInstanceTypeTree_2,
    __arg: *mut pair<*mut InstanceTypeTree, UniquePtrInstanceTypeTree>,
) -> pair<TreeIteratorInstanceTypeTreeInstanceTypeTree, bool> {
    TreeEmplaceUniqueClosureInstanceTypeTree::call_instance_type_tree(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_callable(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureCallable,
    p3: HashTableEmplaceUniqueClosureCallable_2,
    __arg: *mut pair<*mut Callable, usize>,
) -> PairCallablePtrHashValueTypeHashNodePtrHashIterator {
    HashTableEmplaceUniqueClosureCallable::call_callable(&raw const __with_key, &raw const (*__arg).first, __arg)
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_definition_location(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureDefinitionLocation,
    p3: TreeEmplaceUniqueClosureDefinitionLocation_2,
    __arg: *mut PairDefinitionLocationConst,
) -> pair<TreeIteratorStringBasicStringDefinitionLocation, bool> {
    TreeEmplaceUniqueClosureDefinitionLocation::call_definition_location(
        &raw const __with_key,
        &raw const (*__arg).first,
        __arg,
    )
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_expression(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureExpressionPtrMoveTuple,
    p3: HashTableEmplaceUniqueClosureExpressionPtrMoveTuple_2,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*mut *const Expression>,
    __tuple2: *mut tuple_5,
) -> PairExpression {
    HashTableEmplaceUniqueClosureExpressionPtrMoveTuple::call_piecewise_construct_t_ptr_tuple_move_2(
        &raw const __with_key,
        get_0::<*mut *const Expression>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_string___hash_value_type___hash_node_ptr___hash_iterator_pair(
    p1: PriorityTag1,
    __with_key: HashTableEmplaceUniqueClosureStringMoveTupleBool,
    p3: HashTableEmplaceUniqueClosureStringMoveTupleBool_2,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*mut basic_string<i8>>,
    __tuple2: *mut tuple_5,
) -> pair<HashIteratorString, bool> {
    HashTableEmplaceUniqueClosureStringMoveTupleBool::call_piecewise_construct_t_string(
        &raw const __with_key,
        get_0::<*mut basic_string<i8>>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_string___value_type___tree_iterator_pair_string_move_tuple(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureStringMoveTupleStringString,
    p3: TreeEmplaceUniqueClosureStringMoveTupleStringString_2,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*mut basic_string<i8>>,
    __tuple2: *mut tuple_5,
) -> pair<TreeIteratorStringBasicStringConst, bool> {
    TreeEmplaceUniqueClosureStringMoveTupleStringString::call::<UniquePtrStringValueTypeTreeNodeStringBasicString>(
        &raw const __with_key,
        get_0::<*mut basic_string<i8>>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_string___value_type___tree_iterator_pair_string_tuple(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureStringTupleJsonValue,
    p3: TreeEmplaceUniqueClosureStringTupleJsonValue_2,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*const basic_string<i8>>,
    __tuple2: *mut tuple_5,
) -> pair<TreeIteratorJsonValue, bool> {
    TreeEmplaceUniqueClosureStringTupleJsonValue::call_string_tuple_move(
        &raw const __with_key,
        get_0::<*const basic_string<i8>>(__tuple1),
        __pc,
        __tuple1,
        __tuple2,
    )
}

pub unsafe fn __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_string___value_type___tree_iterator_pair_string_move_tuple_2(
    p1: PriorityTag1,
    __with_key: TreeEmplaceUniqueClosureStringMoveTupleJsonValue,
    p3: TreeEmplaceUniqueClosureStringMoveTupleJsonValue_2,
    __pc: *const piecewise_construct_t,
    __tuple1: *mut tuple<*mut basic_string<i8>>,
    __tuple2: *mut tuple_5,
) -> pair<TreeIteratorJsonValue, bool> {
    TreeEmplaceUniqueClosureStringMoveTupleJsonValue::call_string_tuple_move(
        &raw const __with_key,
        get_0::<*mut basic_string<i8>>(__tuple1),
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
pub unsafe fn __try_key_extraction_class_type(
    __with_key: HashTableEmplaceUniqueClosureClassTypePtr,
    __without_key: HashTableEmplaceUniqueClosureClassTypePtr_2,
    __args: *mut *const ClassType,
) -> pair<HashIteratorClassType, bool> {
    __try_key_extraction_impl_class_type(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_expression(
    __with_key: HashTableEmplaceUniqueClosureExpressionPtrMoveTuple,
    __without_key: HashTableEmplaceUniqueClosureExpressionPtrMoveTuple_2,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*mut *const Expression>,
    __args_5: *mut tuple_5,
) -> PairExpression {
    __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_expression(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
        __args_4,
        __args_5,
    )
}

pub unsafe fn __try_key_extraction_macro(
    __with_key: HashTableEmplaceUniqueClosureMacro,
    __without_key: HashTableEmplaceUniqueClosureMacro_2,
    __args: *const *const Macro,
) -> pair<HashIteratorMacro, bool> {
    __try_key_extraction_impl_macro(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_string_move_tuple(
    __with_key: HashTableEmplaceUniqueClosureStringMoveTupleBool,
    __without_key: HashTableEmplaceUniqueClosureStringMoveTupleBool_2,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*mut basic_string<i8>>,
    __args_5: *mut tuple_5,
) -> pair<HashIteratorString, bool> {
    __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_string___hash_value_type___hash_node_ptr___hash_iterator_pair(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_string_emplace_unique_closure(
    __with_key: HashTableEmplaceUniqueClosureStringBasicStringString,
    __without_key: HashTableEmplaceUniqueClosureStringBasicStringString_2,
    __args: *const basic_string<i8>,
) -> PairStringHashNodePtrHashIterator {
    __try_key_extraction_impl_string___hash_node_ptr___hash_iterator_pair(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_string_tuple(
    __with_key: TreeEmplaceUniqueClosureStringTupleJsonValue,
    __without_key: TreeEmplaceUniqueClosureStringTupleJsonValue_2,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*const basic_string<i8>>,
    __args_5: *mut tuple_5,
) -> pair<TreeIteratorJsonValue, bool> {
    __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_string___value_type___tree_iterator_pair_string_tuple(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_string_move_tuple_3(
    __with_key: TreeEmplaceUniqueClosureStringMoveTupleJsonValue,
    __without_key: TreeEmplaceUniqueClosureStringMoveTupleJsonValue_2,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*mut basic_string<i8>>,
    __args_5: *mut tuple_5,
) -> pair<TreeIteratorJsonValue, bool> {
    __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_string___value_type___tree_iterator_pair_string_move_tuple_2(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_emplace_unique_closure_string_move_tuple_2(
    __with_key: TreeEmplaceUniqueClosureStringMoveTupleStringString,
    __without_key: TreeEmplaceUniqueClosureStringMoveTupleStringString_2,
    __args: *const piecewise_construct_t,
    __args_4: *mut tuple<*mut basic_string<i8>>,
    __args_5: *mut tuple_5,
) -> pair<TreeIteratorStringBasicStringConst, bool> {
    __try_key_extraction_impl_emplace_unique_closure_piecewise_construct_t_string___value_type___tree_iterator_pair_string_move_tuple(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args, __args_4, __args_5)
}

pub unsafe fn __try_key_extraction_string_emplace_unique_closure_2(
    __with_key: TreeEmplaceUniqueClosureStringBasicStringI8Allocator,
    __without_key: TreeEmplaceUniqueClosureStringBasicStringI8Allocator_2,
    __args: *const basic_string<i8>,
) -> pair<TreeIteratorI8CharTraits, bool> {
    __try_key_extraction_impl_string___tree_iterator_pair_string(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_string_pair_move(
    __with_key: TreeEmplaceUniqueClosureStringValueTypeJsonValue,
    __without_key: TreeEmplaceUniqueClosureStringValueTypeJsonValue_2,
    __args: *mut PairStringBasicStringConstJsonValue,
) -> pair<TreeIteratorJsonValue, bool> {
    __try_key_extraction_impl_emplace_unique_closure_string(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_string_move(
    __with_key: TreeEmplaceUniqueClosureStringBasicStringI8,
    __without_key: TreeEmplaceUniqueClosureStringBasicStringI8_2,
    __args: *mut basic_string<i8>,
) -> pair<TreeIteratorI8CharTraits, bool> {
    __try_key_extraction_impl_string___tree_iterator_pair_string_basic_string(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_string_insert_range_unique_closure(
    __with_key: TreeInsertRangeUniqueClosureStringPtr,
    __without_key: TreeInsertRangeUniqueClosureStringPtr_2,
    __args: *const basic_string<i8>,
) {
    __try_key_extraction_impl_void(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args);
}

pub unsafe fn __try_key_extraction_usize(
    __with_key: HashTableEmplaceUniqueClosureUsizeHashValueTypeUsize,
    __without_key: HashTableEmplaceUniqueClosureUsizeHashValueTypeUsize_2,
    __args: *mut pair<usize, usize>,
) -> PairUsizeHashValueTypeHashNodePtrHashIterator_7 {
    __try_key_extraction_impl_emplace_unique_closure_usize(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_instance_type_tree(
    __with_key: TreeEmplaceUniqueClosureInstanceTypeTree,
    __without_key: TreeEmplaceUniqueClosureInstanceTypeTree_2,
    __args: *mut pair<*mut InstanceTypeTree, UniquePtrInstanceTypeTree>,
) -> pair<TreeIteratorInstanceTypeTreeInstanceTypeTree, bool> {
    __try_key_extraction_impl_emplace_unique_closure_instance_type_tree(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_block(
    __with_key: HashTableEmplaceUniqueClosureBlockPtrBlock,
    __without_key: HashTableEmplaceUniqueClosureBlockPtrBlock_2,
    __args: *const *mut Block,
) -> pair<HashIteratorBlock, bool> {
    __try_key_extraction_impl_block(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_callable(
    __with_key: HashTableEmplaceUniqueClosureCallable,
    __without_key: HashTableEmplaceUniqueClosureCallable_2,
    __args: *mut pair<*mut Callable, usize>,
) -> PairCallablePtrHashValueTypeHashNodePtrHashIterator {
    __try_key_extraction_impl_emplace_unique_closure_callable(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_cpp_include(
    __with_key: TreeEmplaceUniqueClosureCppInclude,
    __without_key: TreeEmplaceUniqueClosureCppInclude_2,
    __args: *mut CppInclude,
) -> pair<TreeIteratorCppInclude, bool> {
    __try_key_extraction_impl_cpp_include(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_definition_location(
    __with_key: TreeEmplaceUniqueClosureDefinitionLocation,
    __without_key: TreeEmplaceUniqueClosureDefinitionLocation_2,
    __args: *mut PairDefinitionLocationConst,
) -> pair<TreeIteratorStringBasicStringDefinitionLocation, bool> {
    __try_key_extraction_impl_emplace_unique_closure_definition_location(
        rt::zeroed!(PriorityTag1),
        __with_key,
        __without_key,
        __args,
    )
}

pub unsafe fn __try_key_extraction_source_id(
    __with_key: TreeEmplaceUniqueClosureSourceIdSourceId,
    __without_key: TreeEmplaceUniqueClosureSourceIdSourceId_4,
    __args: *const SourceId,
) -> pair<TreeIteratorSourceId, bool> {
    __try_key_extraction_impl_source_id_source_id(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}

pub unsafe fn __try_key_extraction_source_id_move(
    __with_key: TreeEmplaceUniqueClosureSourceIdSourceId_2,
    __without_key: TreeEmplaceUniqueClosureSourceIdSourceId_3,
    __args: *mut SourceId,
) -> pair<TreeIteratorSourceId, bool> {
    __try_key_extraction_impl_source_id_source_id_move(rt::zeroed!(PriorityTag1), __with_key, __without_key, __args)
}
