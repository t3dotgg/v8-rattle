// Copyright 2007, Google Inc.
// All rights reserved.
//
// Redistribution and use in source and binary forms, with or without
// modification, are permitted provided that the following conditions are
// met:
//
//     * Redistributions of source code must retain the above copyright
// notice, this list of conditions and the following disclaimer.
//     * Redistributions in binary form must reproduce the above
// copyright notice, this list of conditions and the following disclaimer
// in the documentation and/or other materials provided with the
// distribution.
//     * Neither the name of Google Inc. nor the names of its
// contributors may be used to endorse or promote products derived from
// this software without specific prior written permission.
//
// THIS SOFTWARE IS PROVIDED BY THE COPYRIGHT HOLDERS AND CONTRIBUTORS
// "AS IS" AND ANY EXPRESS OR IMPLIED WARRANTIES, INCLUDING, BUT NOT
// LIMITED TO, THE IMPLIED WARRANTIES OF MERCHANTABILITY AND FITNESS FOR
// A PARTICULAR PURPOSE ARE DISCLAIMED. IN NO EVENT SHALL THE COPYRIGHT
// OWNER OR CONTRIBUTORS BE LIABLE FOR ANY DIRECT, INDIRECT, INCIDENTAL,
// SPECIAL, EXEMPLARY, OR CONSEQUENTIAL DAMAGES (INCLUDING, BUT NOT
// LIMITED TO, PROCUREMENT OF SUBSTITUTE GOODS OR SERVICES; LOSS OF USE,
// DATA, OR PROFITS; OR BUSINESS INTERRUPTION) HOWEVER CAUSED AND ON ANY
// THEORY OF LIABILITY, WHETHER IN CONTRACT, STRICT LIABILITY, OR TORT
// (INCLUDING NEGLIGENCE OR OTHERWISE) ARISING IN ANY WAY OUT OF THE USE
// OF THIS SOFTWARE, EVEN IF ADVISED OF THE POSSIBILITY OF SUCH DAMAGE.
//
// From third_party/googletest/src/googlemock/include/gmock/gmock-matchers.h

use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
use crate::include::v8_local_handle::Local;
use crate::include::v8_platform::Task;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::string;
use crate::lib::initializer_list::InitializerListUseCounterFeature;
use crate::lib::ios::ios_base;
use crate::lib::iterator::{
    WrapIterBasicBlock, WrapIterI32MatcherPtr_2, WrapIterNode_2, WrapIterU32MatcherPtr, WrapIterU8MatcherPtr,
    WrapIterUseCounterFeature, __wrap_iter, back_insert_iterator, back_inserter, eq_wrap_iter, eq_wrap_iter_wrap_iter,
};
use crate::lib::map::{MapI32UseCounterFeature, __map_const_iterator, ne_tree_const_iterator};
use crate::lib::memory::{UniquePtrTask, allocator, default_delete, eq_unique_ptr};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, basic_string, eq};
use crate::lib::tree::{TreeConstIteratorUseCounterFeature, TreeNodeI32UseCounterFeature};
use crate::lib::tuple::{
    TupleF64Matcher, TupleF64Task, TupleI32I32I32_4, TupleI32I32I32_5, TupleNodePtrMatcher, TupleNodePtrMatcherNode,
    TupleNodePtrMatcherU32, TupleNodePtrNodeNode_2, TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_4,
    TupleNodePtrNodeU32, TupleStringHasSubstrMatcherPolymorphicMatcherStringEndsWithMatcherPolymorphicMatcher,
    TupleStringHasSubstrMatcherPolymorphicMatcherStringHasSubstrMatcherPolymorphicMatcher, TupleU32Matcher, get_t,
    get_t_0_2, get_t_0_8, get_t_0_tuple, get_t_0_tuple_2, get_t_1, get_t_1_7, get_t_1_tuple_2, get_t_2_2, get_t_2_3,
    get_t_2_8, get_t_3, get_t_3_tuple_2, get_t_4, make_tuple_11, make_tuple_13, make_tuple_2, make_tuple_9, tuple,
    tuple_2, tuple_5,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::{IntegerSequenceUsize, pair};
use crate::lib::vector::{
    VectorBasicBlockPtrMatcherAllocator, VectorI32Allocator, VectorI32MatcherAllocator, VectorI8Allocator,
    VectorMatcherDescriberInterface, VectorNodePtrAllocator_2, VectorNodePtrMatcherAllocator,
    VectorNodePtrMatcherAllocator_2, VectorStringAllocator, VectorStringMatcherAllocator, VectorTryAbortResult,
    VectorU16Allocator, VectorU16MatcherAllocator, VectorU32MatcherAllocator, VectorU8MatcherAllocator,
    VectorUseCounterFeaturePairAllocator, VectorUseCounterFeaturePairMatcherAllocator, VectorWasmType,
};
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::codegen::tnode::{Int32T, IntPtrT, TNode, Uint32T, UintPtrT};
use crate::src::compiler::node::{InputsConstIterator, Node, NodeInputs, NodeUses, UsesConstIterator};
use crate::src::compiler::schedule::BasicBlock;
use crate::src::copies::lib::tuple::make_tuple;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::objects::contexts::Context;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::swiss_hash_table_helpers::{BitMask, BitMaskUsize, ne};
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::zone::zone_containers::ZoneVector;
use crate::test_::unittests::copies::lib::tuple::{make_tuple_mutrtcvoid, make_tuple_node_ptr};
use crate::test_::unittests::copies::src::objects::swiss_hash_table_helpers;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::StlContainerView;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    print_to_string_string, print_to_string_u8, universal_print_i8_ptr, universal_print_status,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::NativeArray;
use crate::testing::gmock_support::{
    BitEqMatcherP, GmockImplVtable, IsNaNMatcher, IsNaNMatcherGmockImpl, IsUndefinedMatcher,
    IsUndefinedMatcherGmockImpl,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers;
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnyOfMatcherImplI32, AnyOfMatcherImplNode, AnyOfMatcherImplString, AnyOfMatcherImplVtable,
    AnyOfMatcherImplVtableI32, AnyOfMatcherImplVtableNode, AnyOfMatcherImplVtableString, AnyOfMatcherImplVtable_2,
    CastAndAppendTransform, ContainsMatcherImplVtable, ContainsMatcherImplVtable_2, ElementsAreArrayMatcher,
    ElementsAreMatcher, ElementsAreMatcherI32, ElementsAreMatcherImpl, ElementsAreMatcherImplBasicBlock,
    ElementsAreMatcherImplBasicBlockPtrZoneVector, ElementsAreMatcherImplI32, ElementsAreMatcherImplNodeInputs,
    ElementsAreMatcherImplNodeUses, ElementsAreMatcherImplU16, ElementsAreMatcherImplU32Array,
    ElementsAreMatcherImplU32BitMask, ElementsAreMatcherImplU8, ElementsAreMatcherImplVtableBasicBlock,
    ElementsAreMatcherImplVtableBasicBlockPtrZoneVector, ElementsAreMatcherImplVtableI32,
    ElementsAreMatcherImplVtableNodeInputs, ElementsAreMatcherImplVtableNodeUses, ElementsAreMatcherImplVtableU16,
    ElementsAreMatcherImplVtableU32Array, ElementsAreMatcherImplVtableU32BitMask, ElementsAreMatcherImplVtableU8,
    ElementsAreMatcherImpl_2, FloatingEqMatcherImplVtable, FloatingEqMatcherImplVtable_2, IsNullMatcher, MatchMatrix,
    MatcherBaseImplF32, MatcherBaseImplF64, MatcherBaseImpl_2, MatcherCastImpl, MatcherCastImplBasicBlockPtrMatcher,
    MatcherCastImplF64, MatcherCastImplI32Matcher, MatcherCastImplI32TupleElementsAreMatcherI32VectorI32_5,
    MatcherCastImplI32TupleElementsAreMatcherU32Array, MatcherCastImplImplContext, MatcherCastImplImplInt32T,
    MatcherCastImplImplIntPtrT, MatcherCastImplImplNode, MatcherCastImplImplObject, MatcherCastImplImplSmi,
    MatcherCastImplImplStatus, MatcherCastImplImplUint32T, MatcherCastImplImplUintPtrT,
    MatcherCastImplImplVtableContext, MatcherCastImplImplVtableInt32T, MatcherCastImplImplVtableIntPtrT,
    MatcherCastImplImplVtableNode, MatcherCastImplImplVtableObject, MatcherCastImplImplVtableSmi,
    MatcherCastImplImplVtableStatus, MatcherCastImplImplVtableUint32T, MatcherCastImplImplVtableUintPtrT,
    MatcherCastImplIsEmptyMatcher, MatcherCastImplIsNullMatcherTask, MatcherCastImplIsUndefinedMatcher,
    MatcherCastImplMutrtcvoid, MatcherCastImplNodePtrContainsMatcher, MatcherCastImplNodePtrMatcherNode_2,
    MatcherCastImplNodePtrMatcherNode_3, MatcherCastImplStrTupleElementsAreMatcher, MatcherCastImplStringMatcher,
    MatcherCastImplStringStrEqualityMatcherPolymorphicMatcher, MatcherCastImplU16, MatcherCastImplU32Matcher,
    MatcherCastImplU8Matcher, MatcherCastImplUseCounterFeature, MatcherCastImplVariadicMatcherI32,
    MatcherCastImplVariadicMatcherTryAbortResult, QuantifierMatcherImplVtable, QuantifierMatcherImplVtable_2,
    StringMatchResultListener, TransformTupleValuesHelperIterateOverTupleNodePtr0NodePtrMatcherVector,
    TransformTupleValuesHelperIterateOverTupleNodePtr1NodePtrMatcherVector,
    TransformTupleValuesHelperIterateOverTupleNodePtr2NodePtrMatcherVector,
    TransformTupleValuesHelperIterateOverTupleNodePtr3NodePtrMatcherVector,
    TransformTupleValuesHelperIterateOverTupleNodePtr4NodePtrMatcherVector,
    TransformTupleValuesHelperIterateOverTupleNodePtr5NodePtrMatcherVector,
    TransformTupleValuesHelperIterateOverTupleNodePtrMatcherMutrtcvoid0,
    TransformTupleValuesHelperIterateOverTupleNodePtrMatcherMutrtcvoid1,
    TransformTupleValuesHelperNodePtrMatcherNodePtr, TransformTupleValuesHelperNodePtrMutrtcvoid, TuplePrefix,
    TuplePrefix0, UnorderedElementsAreMatcher, UnorderedElementsAreMatcherImplBase,
    UnorderedElementsAreMatcherImplVtable, UnorderedElementsAreMatcherImplVtable_2, UnorderedElementsAreMatcherNode,
    UnorderedMatcherRequire, UnorderedMatcherRequireFlags, VariadicMatcher, case_insensitive_c_string_equals,
    elements_are_array_ptr, match_print_and_explain_const, matcher_cast, print_if_not_empty, safe_matcher_cast,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_more_matchers::IsEmptyMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    DummyMatchResultListener, EqMatcher, MatchResultListener, Matcher, MatcherBase, MatcherBaseString,
    MatcherBaseUseCounterFeature, MatcherDescriberInterface, MatcherI32Span, MatcherI32Span_2, MatcherI32Vector,
    MatcherI32Vector_2, MatcherInterfaceI32, MatcherInterfaceU32, MatcherInterfaceVtable, MatcherNodePtrZoneVector,
    MatcherString, MatcherU32Array, MatcherU32BitMask, MatcherUseCounterFeature, MatcherValue, PolymorphicMatcher,
    make_matcher, make_polymorphic_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::{Message, print_message};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalPrinter, print_to_string, print_to_string_6, print_to_string_ptr, universal_print, universal_print_3,
    universal_print_5, universal_print_f64, universal_print_ptr, universal_print_string,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::FloatingPoint;
use crate::third_party::inspector_protocol::crdtp::status::Status;

impl MatcherCastImplStringStrEqualityMatcherPolymorphicMatcher {
    #[inline]
    pub unsafe fn cast_impl_i8(
        ret: *mut Matcher<*const *mut i8, *mut i8>,
        polymorphic_matcher_or_value: *const PolymorphicMatcher<StrEqualityMatcher>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        PolymorphicMatcher::<StrEqualityMatcher>::to_i8_ptr_matcher(ret, polymorphic_matcher_or_value);
    }
}

impl MatcherCastImpl<*const f64, i32> {
    #[inline]
    pub unsafe fn cast_impl_f64(
        ret: *mut Matcher<*const f64, f64>,
        polymorphic_matcher_or_value: i32,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        Matcher::<*const f64, f64>::construct_from_value(ret, polymorphic_matcher_or_value as f64);
    }
}

impl MatcherCastImplF64 {
    #[inline]
    pub unsafe fn cast_impl_f64(
        ret: *mut Matcher<*const f64, f64>,
        polymorphic_matcher_or_value: *const BitEqMatcherP<f64>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        MatcherBaseImplF64::to_f64_matcher(ret, polymorphic_matcher_or_value as *const MatcherBaseImplF64);
    }
}

impl MatcherCastImpl<*const f64, IsNaNMatcher> {
    #[inline]
    pub unsafe fn cast_impl_f64(
        ret: *mut Matcher<*const f64, f64>,
        polymorphic_matcher_or_value: IsNaNMatcher,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        MatcherBaseImpl_2::<IsNaNMatcher>::to_f64_matcher(
            ret,
            MatcherBaseImpl_2::<IsNaNMatcher> { _empty: 0, _of: std::marker::PhantomData },
        );
    }
}

impl MatcherCastImpl<*const f64, FloatingEqMatcher> {
    #[inline]
    pub unsafe fn cast_impl_f64(
        ret: *mut Matcher<*const f64, f64>,
        polymorphic_matcher_or_value: *const FloatingEqMatcher,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        FloatingEqMatcher::to_f64_matcher_2(ret, polymorphic_matcher_or_value);
    }
}

impl MatcherCastImplVariadicMatcherI32 {
    #[inline]
    pub unsafe fn cast_impl_i32(
        ret: *mut Matcher<*const i32, i32>,
        polymorphic_matcher_or_value: *const VariadicMatcher<i32>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        VariadicMatcher::<i32>::to_i32_matcher(ret, polymorphic_matcher_or_value);
    }
}

impl MatcherCastImpl<*const MapI32UseCounterFeature, UnorderedElementsAreArrayMatcher> {
    #[inline]
    pub unsafe fn cast_impl_use_counter_feature(
        ret: *mut Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature>,
        polymorphic_matcher_or_value: *const UnorderedElementsAreArrayMatcher,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        UnorderedElementsAreArrayMatcher::to_use_counter_feature_map_matcher(ret, polymorphic_matcher_or_value);
    }
}

impl MatcherCastImplIsNullMatcherTask {
    #[inline]
    pub unsafe fn cast_impl_task(
        ret: *mut Matcher<*const UniquePtrTask, UniquePtrTask>,
        polymorphic_matcher_or_value: *const PolymorphicMatcher<IsNullMatcher>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        PolymorphicMatcher::<IsNullMatcher>::to_task_unique_ptr_matcher(ret, polymorphic_matcher_or_value);
    }
}

impl MatcherCastImplIsEmptyMatcher {
    #[inline]
    pub unsafe fn cast_impl_string_unordered_set(
        ret: *mut Matcher<*const UnorderedSetString, UnorderedSetString>,
        polymorphic_matcher_or_value: *const PolymorphicMatcher<IsEmptyMatcher>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        PolymorphicMatcher::<IsEmptyMatcher>::to_string_unordered_set_matcher(ret, polymorphic_matcher_or_value);
    }
}

impl MatcherCastImplStrTupleElementsAreMatcher {
    #[inline]
    pub unsafe fn cast_impl_string_vector(
        ret: *mut Matcher<*const VectorStringAllocator, VectorStringAllocator>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<tuple<*const i8>>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        ElementsAreMatcher::<tuple<*const i8>>::to_string_vector_matcher(ret, polymorphic_matcher_or_value);
    }
}

impl MatcherCastImplU16 {
    #[inline]
    pub unsafe fn cast_impl_u16(
        ret: *mut Matcher<*const VectorU16Allocator, VectorU16Allocator>,
        polymorphic_matcher_or_value: *const ElementsAreArrayMatcher<u16>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        ElementsAreArrayMatcher::<u16>::to_u16_vector_matcher(ret, polymorphic_matcher_or_value);
    }
}

impl MatcherCastImpl<*const u8, i32> {
    #[inline]
    pub unsafe fn cast_impl_u8(
        ret: *mut Matcher<*const u8, u8>,
        polymorphic_matcher_or_value: i32,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        Matcher::<*const u8, u8>::construct_from_value(ret, polymorphic_matcher_or_value as u8);
    }
}

impl MatcherCastImpl<*const u32, i32> {
    #[inline]
    pub unsafe fn cast_impl_u32(
        ret: *mut Matcher<*const u32, u32>,
        polymorphic_matcher_or_value: i32,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        Matcher::<*const u32, u32>::construct_from_value(ret, polymorphic_matcher_or_value as u32);
    }
}

impl MatcherCastImplI32TupleElementsAreMatcherU32Array {
    #[inline]
    pub unsafe fn cast_impl_u32_array(
        ret: *mut MatcherU32Array,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<TupleI32I32I32_4>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        ElementsAreMatcher::<TupleI32I32I32_4>::to_u32_array_matcher(ret, polymorphic_matcher_or_value);
    }
}

impl MatcherCastImplIsUndefinedMatcher {
    #[inline]
    pub unsafe fn cast_impl_value(
        ret: *mut MatcherValue,
        polymorphic_matcher_or_value: IsUndefinedMatcher,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        MatcherBaseImpl_2::<IsUndefinedMatcher>::to_value_local_matcher(
            ret,
            MatcherBaseImpl_2::<IsUndefinedMatcher> { _empty: 0, _of: std::marker::PhantomData },
        );
    }
}

impl MatcherCastImplI32TupleElementsAreMatcherI32VectorI32_5 {
    #[inline]
    pub unsafe fn cast_impl_i32_vector(
        ret: *mut MatcherI32Vector_2,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<TupleI32I32I32_5>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        ElementsAreMatcher::<TupleI32I32I32_5>::to_i32_vector_matcher_vector_2(ret, polymorphic_matcher_or_value);
    }
}

impl MatcherCastImplVariadicMatcherTryAbortResult {
    #[inline]
    pub unsafe fn cast_impl_try_abort_result(
        ret: *mut Matcher<*const TryAbortResult, TryAbortResult>,
        polymorphic_matcher_or_value: *const VariadicMatcher<EqMatcher<TryAbortResult>>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        VariadicMatcher::<EqMatcher<TryAbortResult>>::to_try_abort_result_matcher(ret, polymorphic_matcher_or_value);
    }
}

impl MatcherCastImplNodePtrContainsMatcher {
    #[inline]
    pub unsafe fn cast_impl_node_ptr_zone_vector(
        ret: *mut MatcherNodePtrZoneVector,
        polymorphic_matcher_or_value: ContainsMatcher,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        ContainsMatcher::to_node_ptr_zone_vector_matcher(ret, polymorphic_matcher_or_value);
    }
}

impl MatcherCastImplMutrtcvoid {
    #[inline]
    pub unsafe fn cast_impl_node_inputs(
        ret: *mut Matcher<*const NodeInputs, NodeInputs>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<tuple<*mut rt::c_void>>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        ElementsAreMatcher::<tuple<*mut rt::c_void>>::to_node_inputs_matcher_mutrtcvoid(
            ret,
            polymorphic_matcher_or_value,
        );
    }
}

impl MatcherCastImpl<*const *mut Node, *mut rt::c_void> {
    #[inline]
    pub unsafe fn cast_impl_node_ptr(
        ret: *mut Matcher<*const *mut Node, *mut Node>,
        polymorphic_matcher_or_value: *const *mut rt::c_void,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        Matcher::<*const *mut Node, *mut Node>::construct_from_mutrtcvoid(ret, std::ptr::null_mut::<rt::c_void>());
    }
}

impl MatcherCastImplImplContext {
    #[inline]
    pub unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: MatcherInterfaceVtable::<*const TNode<Context>>::new(),
            source_matcher: <Matcher<*mut Node>>::new_copy(source_matcher),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_CAST_IMPL_IMPL_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    /// We delegate the matching logic to the source matcher.
    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        x: *const TNode<Context>,
        listener: *mut MatchResultListener,
    ) -> bool {
        // Do not allow implicitly converting base*/& to derived*/&.
        // Do the cast to `U` explicitly if necessary.
        // Otherwise, let implicit conversions do the trick.
        <MatcherBase<*mut Node>>::match_and_explain(
            &raw const (*this).source_matcher.base,
            &(*x).to_node_ptr(),
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<*mut Node>>::describe_negation_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const MATCHER_CAST_IMPL_IMPL_CONTEXT_VTABLE.0.0.slots as *const rt::Table;
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).source_matcher);
        MatcherInterfaceVtable::<*const TNode<Context>>::destroy(
            this as *mut MatcherInterfaceVtable<*const TNode<Context>>,
        );
    }
}

impl MatcherCastImplImplInt32T {
    #[inline]
    pub unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: MatcherInterfaceVtable::<*const TNode<Int32T>>::new(),
            source_matcher: <Matcher<*mut Node>>::new_copy(source_matcher),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_CAST_IMPL_IMPL_INT32_T_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        x: *const TNode<Int32T>,
        listener: *mut MatchResultListener,
    ) -> bool {
        // Do not allow implicitly converting base*/& to derived*/&.
        // Do the cast to `U` explicitly if necessary.
        // Otherwise, let implicit conversions do the trick.
        <MatcherBase<*mut Node>>::match_and_explain(
            &raw const (*this).source_matcher.base,
            &(*x).to_node_ptr(),
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<*mut Node>>::describe_negation_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const MATCHER_CAST_IMPL_IMPL_INT32_T_VTABLE.0.0.slots as *const rt::Table;
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).source_matcher);
        MatcherInterfaceVtable::<*const TNode<Int32T>>::destroy(
            this as *mut MatcherInterfaceVtable<*const TNode<Int32T>>,
        );
    }
}

impl MatcherCastImplImplIntPtrT {
    #[inline]
    pub unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: MatcherInterfaceVtable::<*const TNode<IntPtrT>>::new(),
            source_matcher: <Matcher<*mut Node>>::new_copy(source_matcher),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_CAST_IMPL_IMPL_INT_PTR_T_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        x: *const TNode<IntPtrT>,
        listener: *mut MatchResultListener,
    ) -> bool {
        // Do not allow implicitly converting base*/& to derived*/&.
        // Do the cast to `U` explicitly if necessary.
        // Otherwise, let implicit conversions do the trick.
        <MatcherBase<*mut Node>>::match_and_explain(
            &raw const (*this).source_matcher.base,
            &(*x).to_node_ptr(),
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<*mut Node>>::describe_negation_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const MATCHER_CAST_IMPL_IMPL_INT_PTR_T_VTABLE.0.0.slots as *const rt::Table;
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).source_matcher);
        MatcherInterfaceVtable::<*const TNode<IntPtrT>>::destroy(
            this as *mut MatcherInterfaceVtable<*const TNode<IntPtrT>>,
        );
    }
}

impl MatcherCastImplImplObject {
    #[inline]
    pub unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: MatcherInterfaceVtable::<*const TNode<Object>>::new(),
            source_matcher: <Matcher<*mut Node>>::new_copy(source_matcher),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_CAST_IMPL_IMPL_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        x: *const TNode<Object>,
        listener: *mut MatchResultListener,
    ) -> bool {
        // Do not allow implicitly converting base*/& to derived*/&.
        // Do the cast to `U` explicitly if necessary.
        // Otherwise, let implicit conversions do the trick.
        <MatcherBase<*mut Node>>::match_and_explain(
            &raw const (*this).source_matcher.base,
            &(*x).to_node_ptr(),
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<*mut Node>>::describe_negation_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const MATCHER_CAST_IMPL_IMPL_OBJECT_VTABLE.0.0.slots as *const rt::Table;
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).source_matcher);
        MatcherInterfaceVtable::<*const TNode<Object>>::destroy(
            this as *mut MatcherInterfaceVtable<*const TNode<Object>>,
        );
    }
}

impl MatcherCastImplImplSmi {
    #[inline]
    pub unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: MatcherInterfaceVtable::<*const TNode<Smi>>::new(),
            source_matcher: <Matcher<*mut Node>>::new_copy(source_matcher),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_CAST_IMPL_IMPL_SMI_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        x: *const TNode<Smi>,
        listener: *mut MatchResultListener,
    ) -> bool {
        // Do not allow implicitly converting base*/& to derived*/&.
        // Do the cast to `U` explicitly if necessary.
        // Otherwise, let implicit conversions do the trick.
        <MatcherBase<*mut Node>>::match_and_explain(
            &raw const (*this).source_matcher.base,
            &(*x).to_node_ptr(),
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<*mut Node>>::describe_negation_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const MATCHER_CAST_IMPL_IMPL_SMI_VTABLE.0.0.slots as *const rt::Table;
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).source_matcher);
        MatcherInterfaceVtable::<*const TNode<Smi>>::destroy(this as *mut MatcherInterfaceVtable<*const TNode<Smi>>);
    }
}

impl MatcherCastImplImplUint32T {
    #[inline]
    pub unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: MatcherInterfaceVtable::<*const TNode<Uint32T>>::new(),
            source_matcher: <Matcher<*mut Node>>::new_copy(source_matcher),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_CAST_IMPL_IMPL_UINT32_T_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        x: *const TNode<Uint32T>,
        listener: *mut MatchResultListener,
    ) -> bool {
        // Do not allow implicitly converting base*/& to derived*/&.
        // Do the cast to `U` explicitly if necessary.
        // Otherwise, let implicit conversions do the trick.
        <MatcherBase<*mut Node>>::match_and_explain(
            &raw const (*this).source_matcher.base,
            &(*x).to_node_ptr(),
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<*mut Node>>::describe_negation_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const MATCHER_CAST_IMPL_IMPL_UINT32_T_VTABLE.0.0.slots as *const rt::Table;
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).source_matcher);
        MatcherInterfaceVtable::<*const TNode<Uint32T>>::destroy(
            this as *mut MatcherInterfaceVtable<*const TNode<Uint32T>>,
        );
    }
}

impl MatcherCastImplImplUintPtrT {
    #[inline]
    pub unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: MatcherInterfaceVtable::<*const TNode<UintPtrT>>::new(),
            source_matcher: <Matcher<*mut Node>>::new_copy(source_matcher),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_CAST_IMPL_IMPL_UINT_PTR_T_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        x: *const TNode<UintPtrT>,
        listener: *mut MatchResultListener,
    ) -> bool {
        // Do not allow implicitly converting base*/& to derived*/&.
        // Do the cast to `U` explicitly if necessary.
        // Otherwise, let implicit conversions do the trick.
        <MatcherBase<*mut Node>>::match_and_explain(
            &raw const (*this).source_matcher.base,
            &(*x).to_node_ptr(),
            listener,
        )
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<*mut Node>>::describe_negation_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const MATCHER_CAST_IMPL_IMPL_UINT_PTR_T_VTABLE.0.0.slots as *const rt::Table;
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).source_matcher);
        MatcherInterfaceVtable::<*const TNode<UintPtrT>>::destroy(
            this as *mut MatcherInterfaceVtable<*const TNode<UintPtrT>>,
        );
    }
}

impl MatcherCastImplImplStatus {
    #[inline]
    pub unsafe fn new(source_matcher: *const Matcher<Status>) -> Self {
        let mut this = Self {
            base: MatcherInterfaceVtable::<*const Status>::new(),
            source_matcher: <Matcher<Status>>::new_copy(source_matcher),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_CAST_IMPL_IMPL_STATUS_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, x: *const Status, listener: *mut MatchResultListener) -> bool {
        // Do not allow implicitly converting base*/& to derived*/&.
        // Do the cast to `U` explicitly if necessary.
        // Otherwise, let implicit conversions do the trick.
        <MatcherBase<Status>>::match_and_explain(&raw const (*this).source_matcher.base, x, listener)
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<Status>>::describe_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<Status>>::describe_negation_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const MATCHER_CAST_IMPL_IMPL_STATUS_VTABLE.0.0.slots as *const rt::Table;
        <Matcher<Status>>::destroy_status(&raw mut (*this).source_matcher);
        MatcherInterfaceVtable::<*const Status>::destroy(this as *mut MatcherInterfaceVtable<*const Status>);
    }
}

impl MatcherCastImplImplNode {
    #[inline]
    pub unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: MatcherInterfaceVtable::<*const *mut Node>::new(),
            source_matcher: <Matcher<*mut Node>>::new_copy(source_matcher),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const MATCHER_CAST_IMPL_IMPL_NODE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        x: *const *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        // Do not allow implicitly converting base*/& to derived*/&.
        // Do the cast to `U` explicitly if necessary.
        // Otherwise, let implicit conversions do the trick.
        <MatcherBase<*mut Node>>::match_and_explain(&raw const (*this).source_matcher.base, x, listener)
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        <MatcherBase<*mut Node>>::describe_negation_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const MATCHER_CAST_IMPL_IMPL_NODE_VTABLE.0.0.slots as *const rt::Table;
        <Matcher<*mut Node>>::destroy_node_ptr(&raw mut (*this).source_matcher);
        MatcherInterfaceVtable::<*const *mut Node>::destroy(this as *mut MatcherInterfaceVtable<*const *mut Node>);
    }
}

pub static MATCHER_CAST_IMPL_IMPL_CONTEXT_VTABLE: rt::Const<(rt::VTable<MatcherCastImplImplVtableContext>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherCastImplImplVtableContext {
            destroy: MatcherCastImplImplContext::destroy,
            delete: |p0| unsafe {
                MatcherCastImplImplContext::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherCastImplImplContext::describe_to,
            describe_negation_to: MatcherCastImplImplContext::describe_negation_to,
            match_and_explain: MatcherCastImplImplContext::match_and_explain,
        },
    },));

pub static MATCHER_CAST_IMPL_IMPL_INT32_T_VTABLE: rt::Const<(rt::VTable<MatcherCastImplImplVtableInt32T>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherCastImplImplVtableInt32T {
            destroy: MatcherCastImplImplInt32T::destroy,
            delete: |p0| unsafe {
                MatcherCastImplImplInt32T::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherCastImplImplInt32T::describe_to,
            describe_negation_to: MatcherCastImplImplInt32T::describe_negation_to,
            match_and_explain: MatcherCastImplImplInt32T::match_and_explain,
        },
    },));

pub static MATCHER_CAST_IMPL_IMPL_INT_PTR_T_VTABLE: rt::Const<(rt::VTable<MatcherCastImplImplVtableIntPtrT>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherCastImplImplVtableIntPtrT {
            destroy: MatcherCastImplImplIntPtrT::destroy,
            delete: |p0| unsafe {
                MatcherCastImplImplIntPtrT::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherCastImplImplIntPtrT::describe_to,
            describe_negation_to: MatcherCastImplImplIntPtrT::describe_negation_to,
            match_and_explain: MatcherCastImplImplIntPtrT::match_and_explain,
        },
    },));

pub static MATCHER_CAST_IMPL_IMPL_OBJECT_VTABLE: rt::Const<(rt::VTable<MatcherCastImplImplVtableObject>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherCastImplImplVtableObject {
            destroy: MatcherCastImplImplObject::destroy,
            delete: |p0| unsafe {
                MatcherCastImplImplObject::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherCastImplImplObject::describe_to,
            describe_negation_to: MatcherCastImplImplObject::describe_negation_to,
            match_and_explain: MatcherCastImplImplObject::match_and_explain,
        },
    },));

pub static MATCHER_CAST_IMPL_IMPL_SMI_VTABLE: rt::Const<(rt::VTable<MatcherCastImplImplVtableSmi>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherCastImplImplVtableSmi {
            destroy: MatcherCastImplImplSmi::destroy,
            delete: |p0| unsafe {
                MatcherCastImplImplSmi::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherCastImplImplSmi::describe_to,
            describe_negation_to: MatcherCastImplImplSmi::describe_negation_to,
            match_and_explain: MatcherCastImplImplSmi::match_and_explain,
        },
    },));

pub static MATCHER_CAST_IMPL_IMPL_UINT32_T_VTABLE: rt::Const<(rt::VTable<MatcherCastImplImplVtableUint32T>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherCastImplImplVtableUint32T {
            destroy: MatcherCastImplImplUint32T::destroy,
            delete: |p0| unsafe {
                MatcherCastImplImplUint32T::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherCastImplImplUint32T::describe_to,
            describe_negation_to: MatcherCastImplImplUint32T::describe_negation_to,
            match_and_explain: MatcherCastImplImplUint32T::match_and_explain,
        },
    },));

pub static MATCHER_CAST_IMPL_IMPL_UINT_PTR_T_VTABLE: rt::Const<(rt::VTable<MatcherCastImplImplVtableUintPtrT>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherCastImplImplVtableUintPtrT {
            destroy: MatcherCastImplImplUintPtrT::destroy,
            delete: |p0| unsafe {
                MatcherCastImplImplUintPtrT::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherCastImplImplUintPtrT::describe_to,
            describe_negation_to: MatcherCastImplImplUintPtrT::describe_negation_to,
            match_and_explain: MatcherCastImplImplUintPtrT::match_and_explain,
        },
    },));

pub static MATCHER_CAST_IMPL_IMPL_STATUS_VTABLE: rt::Const<(rt::VTable<MatcherCastImplImplVtableStatus>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherCastImplImplVtableStatus {
            destroy: MatcherCastImplImplStatus::destroy,
            delete: |p0| unsafe {
                MatcherCastImplImplStatus::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherCastImplImplStatus::describe_to,
            describe_negation_to: MatcherCastImplImplStatus::describe_negation_to,
            match_and_explain: MatcherCastImplImplStatus::match_and_explain,
        },
    },));

pub static MATCHER_CAST_IMPL_IMPL_NODE_VTABLE: rt::Const<(rt::VTable<MatcherCastImplImplVtableNode>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MatcherCastImplImplVtableNode {
            destroy: MatcherCastImplImplNode::destroy,
            delete: |p0| unsafe {
                MatcherCastImplImplNode::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: MatcherCastImplImplNode::describe_to,
            describe_negation_to: MatcherCastImplImplNode::describe_negation_to,
            match_and_explain: MatcherCastImplImplNode::match_and_explain,
        },
    },));

impl MatcherBaseImpl_2<IsNaNMatcher> {
    #[inline]
    pub unsafe fn to_f64_matcher(ret: *mut Matcher<*const f64, f64>, this: Self) {
        // NOLINT(runtime/explicit)
        Matcher::<*const f64, f64>::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<IsNaNMatcherGmockImpl<*const f64>>())
                    as *mut IsNaNMatcherGmockImpl<*const f64>,
                IsNaNMatcherGmockImpl::<*const f64>::new(),
            ) as *const MatcherInterfaceVtable<*const f64>,
        );
    }

    #[inline]
    pub unsafe fn to_f64_matcher_2(ret: *mut Matcher<f64>, this: Self) {
        // NOLINT(runtime/explicit)
        <Matcher<f64>>::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<IsNaNMatcherGmockImpl<f64>>()) as *mut IsNaNMatcherGmockImpl<f64>,
                IsNaNMatcherGmockImpl::<f64>::new(),
            ) as *const MatcherInterfaceVtable<*const f64>,
        );
    }
}

impl MatcherBaseImpl_2<IsUndefinedMatcher> {
    #[inline]
    pub unsafe fn to_value_local_matcher(ret: *mut MatcherValue, this: Self) {
        // NOLINT(runtime/explicit)
        MatcherValue::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<IsUndefinedMatcherGmockImpl>()) as *mut IsUndefinedMatcherGmockImpl,
                IsUndefinedMatcherGmockImpl::new(),
            ) as *const MatcherInterfaceVtable<*const Local<Value>>,
        );
    }
}

impl MatcherBaseImplF64 {
    #[inline]
    pub unsafe fn to_f64_matcher(ret: *mut Matcher<*const f64, f64>, this: *const Self) {
        // NOLINT(runtime/explicit)
        Self::apply::<*const f64, f64, GmockImplVtable<f64, *const f64>>(ret, this, IntegerSequenceUsize { _empty: 0 });
    }

    #[inline]
    pub unsafe fn to_f64_matcher_2(ret: *mut Matcher<f64>, this: *const Self) {
        // NOLINT(runtime/explicit)
        Self::apply::<f64, f64, GmockImplVtable<f64, f64>>(ret, this, IntegerSequenceUsize { _empty: 0 });
    }
}

impl MatcherBaseImplF32 {
    #[inline]
    pub unsafe fn to_f32_matcher(ret: *mut Matcher<f32>, this: *const Self) {
        // NOLINT(runtime/explicit)
        Self::apply::<f32, f32, GmockImplVtable<f32, f32>>(ret, this, IntegerSequenceUsize { _empty: 0 });
    }
}

/// Matches the value against the given matcher, prints the value and explains
/// the match result to the listener. Returns the match result.
/// 'listener' must not be NULL.
/// Value cannot be passed by const reference, because some matchers take a
/// non-const argument.
pub unsafe fn match_print_and_explain_i8(
    value: *const *mut i8,
    matcher: *const Matcher<*const *mut i8, *mut i8>,
    listener: *mut MatchResultListener,
) -> bool {
    if !MatchResultListener::is_interested(listener) {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return MatcherBase::<*const *mut i8, *mut i8>::matches(
            matcher as *const MatcherBase<*const *mut i8, *mut i8>,
            value,
        );
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = MatcherBase::<*const *mut i8, *mut i8>::match_and_explain(
        matcher as *const MatcherBase<*const *mut i8, *mut i8>,
        value,
        inner_listener as *mut MatchResultListener,
    );
    universal_print_i8_ptr(*value, MatchResultListener::stream(listener));
    {
        rt::temp!(t, basic_string<i8>);
        StringMatchResultListener::str(t.p(), inner_listener);
        print_if_not_empty(t.live(), MatchResultListener::stream(listener));
    }
    match_
}

pub unsafe fn match_print_and_explain_f64(
    value: *const f64,
    matcher: *const Matcher<*const f64, f64>,
    listener: *mut MatchResultListener,
) -> bool {
    if !MatchResultListener::is_interested(listener) {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return MatcherBase::<*const f64, f64>::matches(matcher as *const MatcherBase<*const f64, f64>, value);
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = MatcherBase::<*const f64, f64>::match_and_explain(
        matcher as *const MatcherBase<*const f64, f64>,
        value,
        inner_listener as *mut MatchResultListener,
    );
    universal_print_f64(*value, MatchResultListener::stream(listener));
    {
        rt::temp!(t, basic_string<i8>);
        StringMatchResultListener::str(t.p(), inner_listener);
        print_if_not_empty(t.live(), MatchResultListener::stream(listener));
    }
    match_
}

pub unsafe fn match_print_and_explain_string(
    value: *const basic_string<i8>,
    matcher: *const MatcherString,
    listener: *mut MatchResultListener,
) -> bool {
    if !MatchResultListener::is_interested(listener) {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return MatcherBaseString::matches(matcher as *const MatcherBaseString, value);
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = MatcherBaseString::match_and_explain(
        matcher as *const MatcherBaseString,
        value,
        inner_listener as *mut MatchResultListener,
    );
    universal_print_string(value, MatchResultListener::stream(listener));
    {
        rt::temp!(t, basic_string<i8>);
        StringMatchResultListener::str(t.p(), inner_listener);
        print_if_not_empty(t.live(), MatchResultListener::stream(listener));
    }
    match_
}

pub unsafe fn match_print_and_explain_task(
    value: *const UniquePtrTask,
    matcher: *const Matcher<*const UniquePtrTask, UniquePtrTask>,
    listener: *mut MatchResultListener,
) -> bool {
    if !MatchResultListener::is_interested(listener) {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return MatcherBase::<*const UniquePtrTask, UniquePtrTask>::matches(
            matcher as *const MatcherBase<*const UniquePtrTask, UniquePtrTask>,
            value,
        );
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = MatcherBase::<*const UniquePtrTask, UniquePtrTask>::match_and_explain(
        matcher as *const MatcherBase<*const UniquePtrTask, UniquePtrTask>,
        value,
        inner_listener as *mut MatchResultListener,
    );
    universal_print_5::<UniquePtrTask, Task, default_delete<Task>>(value, MatchResultListener::stream(listener));
    {
        rt::temp!(t, basic_string<i8>);
        StringMatchResultListener::str(t.p(), inner_listener);
        print_if_not_empty(t.live(), MatchResultListener::stream(listener));
    }
    match_
}

pub unsafe fn match_print_and_explain_status(
    value: *const Status,
    matcher: *const Matcher<*const Status, Status>,
    listener: *mut MatchResultListener,
) -> bool {
    if !MatchResultListener::is_interested(listener) {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return MatcherBase::<*const Status, Status>::matches(
            matcher as *const MatcherBase<*const Status, Status>,
            value,
        );
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = MatcherBase::<*const Status, Status>::match_and_explain(
        matcher as *const MatcherBase<*const Status, Status>,
        value,
        inner_listener as *mut MatchResultListener,
    );
    universal_print_status(value, MatchResultListener::stream(listener));
    {
        rt::temp!(t, basic_string<i8>);
        StringMatchResultListener::str(t.p(), inner_listener);
        print_if_not_empty(t.live(), MatchResultListener::stream(listener));
    }
    match_
}

pub unsafe fn match_print_and_explain_node(
    value: *const *mut Node,
    matcher: *const Matcher<*const *mut Node, *mut Node>,
    listener: *mut MatchResultListener,
) -> bool {
    if !MatchResultListener::is_interested(listener) {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return MatcherBase::<*const *mut Node, *mut Node>::matches(
            matcher as *const MatcherBase<*const *mut Node, *mut Node>,
            value,
        );
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = MatcherBase::<*const *mut Node, *mut Node>::match_and_explain(
        matcher as *const MatcherBase<*const *mut Node, *mut Node>,
        value,
        inner_listener as *mut MatchResultListener,
    );
    universal_print_ptr::<*mut Node, Node>(*value, MatchResultListener::stream(listener));
    {
        rt::temp!(t, basic_string<i8>);
        StringMatchResultListener::str(t.p(), inner_listener);
        print_if_not_empty(t.live(), MatchResultListener::stream(listener));
    }
    match_
}

impl TuplePrefix<3> {
    /// TuplePrefix<N>::Matches(matcher_tuple, value_tuple) returns true
    /// if and only if the first N fields of matcher_tuple matches
    /// the first N fields of value_tuple, respectively.
    #[inline]
    pub unsafe fn matches_task(matcher_tuple: *const TupleF64Matcher, value_tuple: *const TupleF64Task) -> bool {
        TuplePrefix::<2>::matches_matcher_tuple_2::<
            UniquePtrTask,
            f64,
            *const SourceLocation,
            SourceLocation,
            TuplePrefix<1>,
            f64,
            1,
            TuplePrefix0,
            UniquePtrTask,
            0,
            (),
            (),
        >(matcher_tuple, value_tuple)
            && MatcherBase::<*const SourceLocation, SourceLocation>::matches(
                get_t_2_2::<Matcher<UniquePtrTask>, Matcher<f64>, Matcher<*const SourceLocation, SourceLocation>>(
                    matcher_tuple,
                ) as *const MatcherBase<*const SourceLocation, SourceLocation>,
                get_t_2_3::<UniquePtrTask, f64, *const SourceLocation>(value_tuple),
            )
    }

    /// TuplePrefix<N>::ExplainMatchFailuresTo(matchers, values, os)
    /// describes failures in matching the first N fields of matchers
    /// against the first N fields of values.  If there is no failure,
    /// nothing will be streamed to os.
    #[inline]
    pub unsafe fn explain_match_failures_to_task(
        matchers: *const TupleF64Matcher,
        values: *const TupleF64Task,
        os: *mut basic_ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<2>::explain_match_failures_to_task(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<*const SourceLocation, SourceLocation>,
            matcher = Matcher::<*const SourceLocation, SourceLocation>::new_copy(get_t_2_2::<
                Matcher<UniquePtrTask>,
                Matcher<f64>,
                Matcher<*const SourceLocation, SourceLocation>,
            >(matchers))
        );
        let value = get_t_2_3::<UniquePtrTask, f64, *const SourceLocation>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !MatcherBase::<*const SourceLocation, SourceLocation>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(basic_ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 3 - 1), c": ".as_ptr());
            MatcherBase::<*const SourceLocation, SourceLocation>::describe_to(
                get_t_2_2::<Matcher<UniquePtrTask>, Matcher<f64>, Matcher<*const SourceLocation, SourceLocation>>(
                    matchers,
                ) as *const MatcherBase<*const SourceLocation, SourceLocation>,
                os,
            );
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_3::<SourceLocation, UniversalPrinter>(*value, os);
            {
                rt::temp!(t, basic_string<i8>);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_node_3(
        matchers: *const TupleNodePtrMatcherU32,
        values: *const TupleNodePtrNodeU32,
        os: *mut basic_ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<2>::explain_match_failures_to_node_2(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<u32>,
            matcher =
                <Matcher<u32>>::new_copy(get_t_2_2::<Matcher<*mut Node>, Matcher<*mut Node>, Matcher<u32>>(matchers))
        );
        let value = get_t_2_2::<*mut Node, *mut Node, u32>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<u32>>::match_and_explain(&raw const matcher.base, value, listener as *mut MatchResultListener)
        {
            print_str(basic_ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 3 - 1), c": ".as_ptr());
            <MatcherBase<u32>>::describe_to(
                get_t_2_2::<Matcher<*mut Node>, Matcher<*mut Node>, Matcher<u32>>(matchers) as *const MatcherBase<u32>,
                os,
            );
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print::<u32>(*value, os);
            {
                rt::temp!(t, basic_string<i8>);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }
}

impl TuplePrefix<1> {
    #[inline]
    pub unsafe fn explain_match_failures_to_f64(
        matchers: *const tuple<Matcher<f64>>,
        values: *const tuple<f64>,
        os: *mut basic_ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(Matcher<f64>, matcher = <Matcher<f64>>::new_copy(get_t::<Matcher<f64>>(matchers)));
        let value = get_t::<f64>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<f64>>::match_and_explain(&raw const matcher.base, value, listener as *mut MatchResultListener)
        {
            print_str(basic_ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            <MatcherBase<f64>>::describe_to(get_t::<Matcher<f64>>(matchers) as *const MatcherBase<f64>, os);
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_f64(*value, os);
            {
                rt::temp!(t, basic_string<i8>);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_task(
        matchers: *const TupleF64Matcher,
        values: *const TupleF64Task,
        os: *mut basic_ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<UniquePtrTask>,
            matcher = <Matcher<UniquePtrTask>>::new_copy(get_t_0_2::<
                Matcher<UniquePtrTask>,
                Matcher<f64>,
                Matcher<*const SourceLocation, SourceLocation>,
            >(matchers))
        );
        let value = get_t_0_2::<UniquePtrTask, f64, *const SourceLocation>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<UniquePtrTask>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(basic_ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            <MatcherBase<UniquePtrTask>>::describe_to(
                get_t_0_2::<Matcher<UniquePtrTask>, Matcher<f64>, Matcher<*const SourceLocation, SourceLocation>>(
                    matchers,
                ) as *const MatcherBase<UniquePtrTask>,
                os,
            );
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_5::<UniquePtrTask, Task, default_delete<Task>>(value, os);
            {
                rt::temp!(t, basic_string<i8>);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_usize(
        matchers: *const tuple<Matcher<usize>>,
        values: *const tuple<usize>,
        os: *mut basic_ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(Matcher<usize>, matcher = <Matcher<usize>>::new_copy(get_t::<Matcher<usize>>(matchers)));
        let value = get_t::<usize>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<usize>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(basic_ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            <MatcherBase<usize>>::describe_to(get_t::<Matcher<usize>>(matchers) as *const MatcherBase<usize>, os);
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print::<usize>(*value, os);
            {
                rt::temp!(t, basic_string<i8>);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_node_1(
        matchers: *const TupleNodePtrMatcherU32,
        values: *const TupleNodePtrNodeU32,
        os: *mut basic_ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<*mut Node>,
            matcher = <Matcher<*mut Node>>::new_copy(
                get_t_0_2::<Matcher<*mut Node>, Matcher<*mut Node>, Matcher<u32>>(matchers)
            )
        );
        let value = get_t_0_2::<*mut Node, *mut Node, u32>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<*mut Node>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(basic_ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            <MatcherBase<*mut Node>>::describe_to(
                get_t_0_2::<Matcher<*mut Node>, Matcher<*mut Node>, Matcher<u32>>(matchers)
                    as *const MatcherBase<*mut Node>,
                os,
            );
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_ptr::<*mut Node, Node>(*value, os);
            {
                rt::temp!(t, basic_string<i8>);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_node_1_2(
        matchers: *const TupleNodePtrMatcherNode,
        values: *const TupleNodePtrNodeNode_3,
        os: *mut basic_ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<*mut Node>,
            matcher = <Matcher<*mut Node>>::new_copy(get_t_0_tuple::<
                Matcher<*mut Node>,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
            >(matchers))
        );
        let value = get_t_0_tuple::<*mut Node, *mut Node, *mut Node, *mut Node>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<*mut Node>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(basic_ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            <MatcherBase<*mut Node>>::describe_to(
                get_t_0_tuple::<Matcher<*mut Node>, Matcher<*mut Node>, Matcher<*mut Node>, Matcher<*mut Node>>(
                    matchers,
                ) as *const MatcherBase<*mut Node>,
                os,
            );
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_ptr::<*mut Node, Node>(*value, os);
            {
                rt::temp!(t, basic_string<i8>);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }
}

impl TuplePrefix<2> {
    #[inline]
    pub unsafe fn explain_match_failures_to_task(
        matchers: *const TupleF64Matcher,
        values: *const TupleF64Task,
        os: *mut basic_ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<1>::explain_match_failures_to_task(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<f64>,
            matcher = <Matcher<f64>>::new_copy(get_t_1::<
                Matcher<UniquePtrTask>,
                Matcher<f64>,
                Matcher<*const SourceLocation, SourceLocation>,
            >(matchers))
        );
        let value = get_t_1::<UniquePtrTask, f64, *const SourceLocation>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<f64>>::match_and_explain(&raw const matcher.base, value, listener as *mut MatchResultListener)
        {
            print_str(basic_ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 2 - 1), c": ".as_ptr());
            <MatcherBase<f64>>::describe_to(
                get_t_1::<Matcher<UniquePtrTask>, Matcher<f64>, Matcher<*const SourceLocation, SourceLocation>>(
                    matchers,
                ) as *const MatcherBase<f64>,
                os,
            );
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_f64(*value, os);
            {
                rt::temp!(t, basic_string<i8>);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_isolate_2(
        matchers: *const TupleU32Matcher,
        values: *const tuple_2<*mut Isolate, u32>,
        os: *mut basic_ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<1>::explain_match_failures_to::<Isolate, u32>(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<u32>,
            matcher = <Matcher<u32>>::new_copy(get_t_1_tuple_2::<Matcher<*mut Isolate>, Matcher<u32>>(matchers))
        );
        let value = get_t_1_tuple_2::<*mut Isolate, u32>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<u32>>::match_and_explain(&raw const matcher.base, value, listener as *mut MatchResultListener)
        {
            print_str(basic_ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 2 - 1), c": ".as_ptr());
            <MatcherBase<u32>>::describe_to(
                get_t_1_tuple_2::<Matcher<*mut Isolate>, Matcher<u32>>(matchers) as *const MatcherBase<u32>,
                os,
            );
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print::<u32>(*value, os);
            {
                rt::temp!(t, basic_string<i8>);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_node_2(
        matchers: *const TupleNodePtrMatcherU32,
        values: *const TupleNodePtrNodeU32,
        os: *mut basic_ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<1>::explain_match_failures_to_node_1(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<*mut Node>,
            matcher = <Matcher<*mut Node>>::new_copy(get_t_1::<Matcher<*mut Node>, Matcher<*mut Node>, Matcher<u32>>(
                matchers
            ))
        );
        let value = get_t_1::<*mut Node, *mut Node, u32>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<*mut Node>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(basic_ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 2 - 1), c": ".as_ptr());
            <MatcherBase<*mut Node>>::describe_to(
                get_t_1::<Matcher<*mut Node>, Matcher<*mut Node>, Matcher<u32>>(matchers)
                    as *const MatcherBase<*mut Node>,
                os,
            );
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_ptr::<*mut Node, Node>(*value, os);
            {
                rt::temp!(t, basic_string<i8>);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_node_2_2(
        matchers: *const TupleNodePtrMatcher,
        values: *const tuple_2<*mut Node, *mut Node>,
        os: *mut basic_ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<1>::explain_match_failures_to::<Node, *mut Node>(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<*mut Node>,
            matcher =
                <Matcher<*mut Node>>::new_copy(get_t_1_tuple_2::<Matcher<*mut Node>, Matcher<*mut Node>>(matchers))
        );
        let value = get_t_1_tuple_2::<*mut Node, *mut Node>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<*mut Node>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(basic_ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 2 - 1), c": ".as_ptr());
            <MatcherBase<*mut Node>>::describe_to(
                get_t_1_tuple_2::<Matcher<*mut Node>, Matcher<*mut Node>>(matchers) as *const MatcherBase<*mut Node>,
                os,
            );
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_ptr::<*mut Node, Node>(*value, os);
            {
                rt::temp!(t, basic_string<i8>);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }
}

/// TupleMatches(matcher_tuple, value_tuple) returns true if and only if
/// all matchers in matcher_tuple match the corresponding fields in
/// value_tuple.  It is a compiler error if matcher_tuple and
/// value_tuple have different number of fields or incompatible field
/// types.
pub unsafe fn tuple_matches(matcher_tuple: *const TupleF64Matcher, value_tuple: *const TupleF64Task) -> bool {
    // Makes sure that matcher_tuple and value_tuple have the same
    // number of fields.
    TuplePrefix::<3>::matches_task(matcher_tuple, value_tuple)
}

impl TransformTupleValuesHelperIterateOverTupleNodePtrMatcherMutrtcvoid1 {
    #[inline]
    pub unsafe fn call_1(
        self,
        f: CastAndAppendTransform<*const *mut Node>,
        t: *const tuple<*mut rt::c_void>,
        mut out: back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    ) -> back_insert_iterator<VectorNodePtrMatcherAllocator_2> {
        {
            rt::temp!(t_2, Matcher<*const *mut Node, *mut Node>);
            CastAndAppendTransform::<*const *mut Node>::call::<
                Matcher<*const *mut Node, *mut Node>,
                *const *mut rt::c_void,
                *mut rt::c_void,
            >(t_2.p(), f, get_t::<*mut rt::c_void>(t));
            let a = t_2.live();
            back_insert_iterator::<VectorNodePtrMatcherAllocator_2>::assign_move(
                back_insert_iterator::<VectorNodePtrMatcherAllocator_2>::deref(&mut back_insert_iterator::<
                    VectorNodePtrMatcherAllocator_2,
                >::post_inc(
                    &raw mut out, 0
                )),
                a,
            );
        }
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleNodePtrMatcherMutrtcvoid0).call(f, t, out)
    }
}

impl TransformTupleValuesHelperIterateOverTupleNodePtr1NodePtrMatcherVector {
    #[inline]
    pub unsafe fn call_1(
        self,
        f: CastAndAppendTransform<*const *mut Node>,
        t: *const TupleNodePtrNodeNode_2,
        mut out: back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    ) -> back_insert_iterator<VectorNodePtrMatcherAllocator_2> {
        {
            rt::temp!(t_2, Matcher<*const *mut Node, *mut Node>);
            CastAndAppendTransform::<*const *mut Node>::call::<
                Matcher<*const *mut Node, *mut Node>,
                *mut Node,
                *mut Node,
            >(t_2.p(), f, *get_t_4::<*mut Node, *mut Node, *mut Node, *mut Node, *mut Node>(t));
            let a = t_2.live();
            back_insert_iterator::<VectorNodePtrMatcherAllocator_2>::assign_move(
                back_insert_iterator::<VectorNodePtrMatcherAllocator_2>::deref(&mut back_insert_iterator::<
                    VectorNodePtrMatcherAllocator_2,
                >::post_inc(
                    &raw mut out, 0
                )),
                a,
            );
        }
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleNodePtr0NodePtrMatcherVector).call(f, t, out)
    }
}

impl TransformTupleValuesHelperIterateOverTupleNodePtr2NodePtrMatcherVector {
    #[inline]
    pub unsafe fn call_2(
        self,
        f: CastAndAppendTransform<*const *mut Node>,
        t: *const TupleNodePtrNodeNode_2,
        mut out: back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    ) -> back_insert_iterator<VectorNodePtrMatcherAllocator_2> {
        {
            rt::temp!(t_2, Matcher<*const *mut Node, *mut Node>);
            CastAndAppendTransform::<*const *mut Node>::call::<
                Matcher<*const *mut Node, *mut Node>,
                *mut Node,
                *mut Node,
            >(t_2.p(), f, *get_t_3_tuple_2::<*mut Node, *mut Node, *mut Node, *mut Node, *mut Node>(t));
            let a = t_2.live();
            back_insert_iterator::<VectorNodePtrMatcherAllocator_2>::assign_move(
                back_insert_iterator::<VectorNodePtrMatcherAllocator_2>::deref(&mut back_insert_iterator::<
                    VectorNodePtrMatcherAllocator_2,
                >::post_inc(
                    &raw mut out, 0
                )),
                a,
            );
        }
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleNodePtr1NodePtrMatcherVector).call_1(f, t, out)
    }
}

impl TransformTupleValuesHelperIterateOverTupleNodePtr3NodePtrMatcherVector {
    #[inline]
    pub unsafe fn call_3(
        self,
        f: CastAndAppendTransform<*const *mut Node>,
        t: *const TupleNodePtrNodeNode_2,
        mut out: back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    ) -> back_insert_iterator<VectorNodePtrMatcherAllocator_2> {
        {
            rt::temp!(t_2, Matcher<*const *mut Node, *mut Node>);
            CastAndAppendTransform::<*const *mut Node>::call::<
                Matcher<*const *mut Node, *mut Node>,
                *mut Node,
                *mut Node,
            >(t_2.p(), f, *get_t_2_8::<*mut Node, *mut Node, *mut Node, *mut Node, *mut Node>(t));
            let a = t_2.live();
            back_insert_iterator::<VectorNodePtrMatcherAllocator_2>::assign_move(
                back_insert_iterator::<VectorNodePtrMatcherAllocator_2>::deref(&mut back_insert_iterator::<
                    VectorNodePtrMatcherAllocator_2,
                >::post_inc(
                    &raw mut out, 0
                )),
                a,
            );
        }
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleNodePtr2NodePtrMatcherVector).call_2(f, t, out)
    }
}

impl TransformTupleValuesHelperIterateOverTupleNodePtr4NodePtrMatcherVector {
    #[inline]
    pub unsafe fn call_4(
        self,
        f: CastAndAppendTransform<*const *mut Node>,
        t: *const TupleNodePtrNodeNode_2,
        mut out: back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    ) -> back_insert_iterator<VectorNodePtrMatcherAllocator_2> {
        {
            rt::temp!(t_2, Matcher<*const *mut Node, *mut Node>);
            CastAndAppendTransform::<*const *mut Node>::call::<
                Matcher<*const *mut Node, *mut Node>,
                *mut Node,
                *mut Node,
            >(t_2.p(), f, *get_t_1_7::<*mut Node, *mut Node, *mut Node, *mut Node, *mut Node>(t));
            let a = t_2.live();
            back_insert_iterator::<VectorNodePtrMatcherAllocator_2>::assign_move(
                back_insert_iterator::<VectorNodePtrMatcherAllocator_2>::deref(&mut back_insert_iterator::<
                    VectorNodePtrMatcherAllocator_2,
                >::post_inc(
                    &raw mut out, 0
                )),
                a,
            );
        }
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleNodePtr3NodePtrMatcherVector).call_3(f, t, out)
    }
}

impl TransformTupleValuesHelperIterateOverTupleNodePtr5NodePtrMatcherVector {
    #[inline]
    pub unsafe fn call_5(
        self,
        f: CastAndAppendTransform<*const *mut Node>,
        t: *const TupleNodePtrNodeNode_2,
        mut out: back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    ) -> back_insert_iterator<VectorNodePtrMatcherAllocator_2> {
        {
            rt::temp!(t_2, Matcher<*const *mut Node, *mut Node>);
            CastAndAppendTransform::<*const *mut Node>::call::<
                Matcher<*const *mut Node, *mut Node>,
                *mut Node,
                *mut Node,
            >(t_2.p(), f, *get_t_0_8::<*mut Node, *mut Node, *mut Node, *mut Node, *mut Node>(t));
            let a = t_2.live();
            back_insert_iterator::<VectorNodePtrMatcherAllocator_2>::assign_move(
                back_insert_iterator::<VectorNodePtrMatcherAllocator_2>::deref(&mut back_insert_iterator::<
                    VectorNodePtrMatcherAllocator_2,
                >::post_inc(
                    &raw mut out, 0
                )),
                a,
            );
        }
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleNodePtr4NodePtrMatcherVector).call_4(f, t, out)
    }
}

impl TransformTupleValuesHelperNodePtrMutrtcvoid {
    /// For each member of tuple 't', taken in order, evaluates '*out++ = f(t)'.
    /// Returns the final value of 'out' in case the caller needs it.
    #[inline]
    pub unsafe fn run_mutrtcvoid(
        f: CastAndAppendTransform<*const *mut Node>,
        t: *const tuple<*mut rt::c_void>,
        out: back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    ) -> back_insert_iterator<VectorNodePtrMatcherAllocator_2> {
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleNodePtrMatcherMutrtcvoid1).call_1(f, t, out)
    }
}

impl TransformTupleValuesHelperNodePtrMatcherNodePtr {
    #[inline]
    pub unsafe fn run_node(
        f: CastAndAppendTransform<*const *mut Node>,
        t: *const TupleNodePtrNodeNode_2,
        out: back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    ) -> back_insert_iterator<VectorNodePtrMatcherAllocator_2> {
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleNodePtr5NodePtrMatcherVector).call_5(f, t, out)
    }
}

/// Successively invokes 'f(element)' on each element of the tuple 't',
/// appending each result to the 'out' iterator. Returns the final value
/// of 'out'.
pub unsafe fn transform_tuple_values(
    f: CastAndAppendTransform<*const *mut Node>,
    t: *const tuple<*mut rt::c_void>,
    out: back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
) -> back_insert_iterator<VectorNodePtrMatcherAllocator_2> {
    TransformTupleValuesHelperNodePtrMutrtcvoid::run_mutrtcvoid(f, t, out)
}

impl IsNullMatcher {
    #[inline]
    pub unsafe fn match_and_explain_task(self, p: UniquePtrTask, p2: *mut MatchResultListener) -> bool {
        eq_unique_ptr::<Task, default_delete<Task>>(p, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn match_and_explain_node(self, p: *mut Node, p2: *mut MatchResultListener) -> bool { p.is_null() }
}

/// String comparison for narrow or wide strings that can have embedded NUL
/// characters.
pub unsafe fn case_insensitive_string_equals(s1: *const basic_string<i8>, s2: *const basic_string<i8>) -> bool {
    // Are the heads equal?
    if !case_insensitive_c_string_equals(<basic_string<i8>>::c_str(s1), <basic_string<i8>>::c_str(s2)) {
        return false;
    }
    // Skip the equal heads.
    let nul: i8 = 0;
    let i1 = <basic_string<i8>>::find_2(s1, nul, 0);
    let i2 = <basic_string<i8>>::find_2(s2, nul, 0);
    // Are we at the end of either s1 or s2?
    if i1 == usize::MAX || i2 == usize::MAX {
        return i1 == i2;
    }
    // Are the tails equal?
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        <basic_string<i8>>::substr(t.p(), s1, i1 + 1, usize::MAX);
        case_insensitive_string_equals(t.live(), {
            <basic_string<i8>>::substr(t_2.p(), s2, i2 + 1, usize::MAX);
            t_2.live()
        })
    }
}

// String matchers.

/// Implements equality-based string matchers like str_eq, StrCaseNe, and etc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrEqualityMatcher {
    pub string: basic_string<i8>,
    pub expect_eq: bool,
    pub case_sensitive: bool,
}

impl StrEqualityMatcher {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).string, &raw const (*p1).string);
        (*this).expect_eq = (*p1).expect_eq;
        (*this).case_sensitive = (*p1).case_sensitive;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).string, &raw const (*p1).string);
        (*this).expect_eq = (*p1).expect_eq;
        (*this).case_sensitive = (*p1).case_sensitive;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).string); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, str_: *mut basic_string<i8>, expect_eq: bool, case_sensitive: bool) {
        <basic_string<i8>>::construct_move(&raw mut (*this).string, str_);
        (*this).expect_eq = expect_eq;
        (*this).case_sensitive = case_sensitive;
    }

    /// Accepts pointer types, particularly:
    ///   const char*
    ///   char*
    ///   const wchar_t*
    ///   wchar_t*
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, s: *mut i8, listener: *mut MatchResultListener) -> bool {
        if s.is_null() {
            return !(*this).expect_eq;
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(t.p(), s, rt::zeroed!(allocator<i8>));
            Self::match_and_explain_string(this, t.live(), listener)
        }
    }

    /// Matches anything that can convert to StringType.
    ///
    /// This is a template, not just a plain function with const StringType&,
    /// because StringView has some interfering non-explicit constructors.
    #[inline]
    pub unsafe fn match_and_explain_string(
        this: *const Self,
        s: *const basic_string<i8>,
        p2: *mut MatchResultListener,
    ) -> bool {
        rt::object!(basic_string<i8>, s2 = <basic_string<i8>>::construct_copy(s));
        let eq: bool = if (*this).case_sensitive {
            string::eq(s2, &raw const (*this).string)
        } else {
            case_insensitive_string_equals(s2, &raw const (*this).string)
        };
        (*this).expect_eq == eq
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        Self::describe_to_helper(this, (*this).expect_eq, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        Self::describe_to_helper(this, !(*this).expect_eq, os);
    }

    #[inline]
    pub unsafe fn describe_to_helper(this: *const Self, expect_eq: bool, os: *mut basic_ostream) {
        print_str(os, if expect_eq { c"is ".as_ptr() } else { c"isn't ".as_ptr() });
        print_str(os, c"equal to ".as_ptr());
        if !(*this).case_sensitive {
            print_str(os, c"(ignoring case) ".as_ptr());
        }
        universal_print_string(&raw const (*this).string, os);
    }
}

impl rt::Destroy for StrEqualityMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut StrEqualityMatcher) { StrEqualityMatcher::destroy(this) }
}

/// Implements the polymorphic has_substr(substring) matcher, which
/// can be used as a Matcher<T> as long as T can be converted to a
/// string.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HasSubstrMatcher {
    pub substring: basic_string<i8>,
}

impl HasSubstrMatcher {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).substring, &raw const (*p1).substring);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).substring, &raw const (*p1).substring);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).substring); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, substring: *const basic_string<i8>) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).substring, substring);
    }

    /// Matches anything that can convert to StringType.
    ///
    /// This is a template, not just a plain function with const StringType&,
    /// because StringView has some interfering non-explicit constructors.
    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        s: *const basic_string<i8>,
        p2: *mut MatchResultListener,
    ) -> bool {
        rt::temp!(t, basic_string<i8>);
        <basic_string<i8>>::construct_copy(t.p(), s);
        <basic_string<i8>>::find(t.live(), &raw const (*this).substring, 0) != usize::MAX
    }

    /// Describes what this matcher matches.
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"has substring ".as_ptr());
        universal_print_string(&raw const (*this).substring, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"has no substring ".as_ptr());
        universal_print_string(&raw const (*this).substring, os);
    }
}

impl rt::Destroy for HasSubstrMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut HasSubstrMatcher) { HasSubstrMatcher::destroy(this) }
}

/// Implements the polymorphic starts_with(substring) matcher, which
/// can be used as a Matcher<T> as long as T can be converted to a
/// string.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StartsWithMatcher {
    pub prefix: basic_string<i8>,
}

impl StartsWithMatcher {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).prefix, &raw const (*p1).prefix);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).prefix, &raw const (*p1).prefix);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).prefix); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, prefix: *const basic_string<i8>) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).prefix, prefix);
    }

    /// Matches anything that can convert to StringType.
    ///
    /// This is a template, not just a plain function with const StringType&,
    /// because StringView has some interfering non-explicit constructors.
    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        s: *const basic_string<i8>,
        p2: *mut MatchResultListener,
    ) -> bool {
        rt::object!(basic_string<i8>, s2 = <basic_string<i8>>::construct_copy(s));
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::length(s2) >= <basic_string<i8>>::length(&raw const (*this).prefix)
                && eq(
                    {
                        <basic_string<i8>>::substr(t.p(), s2, 0, <basic_string<i8>>::length(&raw const (*this).prefix));
                        t.live()
                    },
                    &raw const (*this).prefix,
                )
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"starts with ".as_ptr());
        universal_print_string(&raw const (*this).prefix, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"doesn't start with ".as_ptr());
        universal_print_string(&raw const (*this).prefix, os);
    }
}

impl rt::Destroy for StartsWithMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut StartsWithMatcher) { StartsWithMatcher::destroy(this) }
}

/// Implements the polymorphic ends_with(substring) matcher, which
/// can be used as a Matcher<T> as long as T can be converted to a
/// string.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EndsWithMatcher {
    pub suffix: basic_string<i8>,
}

impl EndsWithMatcher {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).suffix, &raw const (*p1).suffix);
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).suffix, &raw const (*p1).suffix);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).suffix); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, suffix: *const basic_string<i8>) {
        <basic_string<i8>>::construct_copy(&raw mut (*this).suffix, suffix);
    }

    /// Matches anything that can convert to StringType.
    ///
    /// This is a template, not just a plain function with const StringType&,
    /// because StringView has some interfering non-explicit constructors.
    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        s: *const basic_string<i8>,
        p2: *mut MatchResultListener,
    ) -> bool {
        rt::object!(basic_string<i8>, s2 = <basic_string<i8>>::construct_copy(s));
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::length(s2) >= <basic_string<i8>>::length(&raw const (*this).suffix)
                && eq(
                    {
                        <basic_string<i8>>::substr(
                            t.p(),
                            s2,
                            <basic_string<i8>>::length(s2)
                                .wrapping_sub(<basic_string<i8>>::length(&raw const (*this).suffix)),
                            usize::MAX,
                        );
                        t.live()
                    },
                    &raw const (*this).suffix,
                )
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"ends with ".as_ptr());
        universal_print_string(&raw const (*this).suffix, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"doesn't end with ".as_ptr());
        universal_print_string(&raw const (*this).suffix, os);
    }
}

impl rt::Destroy for EndsWithMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut EndsWithMatcher) { EndsWithMatcher::destroy(this) }
}

/// Implements the all_of(m1, m2) matcher for a particular argument type
/// T. We do not nest it inside the BothOfMatcher class template, as
/// that will prevent different instantiations of BothOfMatcher from
/// sharing the same BothOfMatcherImpl<T> class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllOfMatcherImpl {
    pub base: MatcherInterfaceVtable<*const *mut Node>,
    pub matchers: VectorNodePtrMatcherAllocator,
}

impl AllOfMatcherImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ALL_OF_MATCHER_IMPL_VTABLE.0.0.slots as *const rt::Table;
        VectorNodePtrMatcherAllocator::destroy_17(&raw mut (*this).matchers);
        MatcherInterfaceVtable::<*const *mut Node>::destroy(this as *mut MatcherInterfaceVtable<*const *mut Node>);
    }

    #[inline]
    pub unsafe fn new(matchers: *mut VectorNodePtrMatcherAllocator) -> Self {
        let mut this = Self {
            base: MatcherInterfaceVtable::<*const *mut Node>::new(),
            matchers: VectorNodePtrMatcherAllocator::new_move(matchers),
        };
        this.base.base.vptr = &raw const ALL_OF_MATCHER_IMPL_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"(".as_ptr());
        for i in 0..VectorNodePtrMatcherAllocator::size(&raw const (*this).matchers) {
            if i != 0 {
                print_str(os, c") and (".as_ptr());
            }
            <MatcherBase<*mut Node>>::describe_to(
                VectorNodePtrMatcherAllocator::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*mut Node>,
                os,
            );
        }
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"(".as_ptr());
        for i in 0..VectorNodePtrMatcherAllocator::size(&raw const (*this).matchers) {
            if i != 0 {
                print_str(os, c") or (".as_ptr());
            }
            <MatcherBase<*mut Node>>::describe_negation_to(
                VectorNodePtrMatcherAllocator::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*mut Node>,
                os,
            );
        }
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        x: *const *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        if !MatchResultListener::is_interested(listener) {
            // Fast path to avoid unnecessary formatting.
            for matcher in rt::each(
                VectorNodePtrMatcherAllocator::begin_const(&raw const (*this).matchers).__i,
                VectorNodePtrMatcherAllocator::end_const(&raw const (*this).matchers).__i,
            ) {
                if !<MatcherBase<*mut Node>>::matches(matcher as *const MatcherBase<*mut Node>, x) {
                    return false;
                }
            }
            return true;
        }
        // This method uses matcher's explanation when explaining the result.
        // However, if matcher doesn't provide one, this method uses matcher's
        // description.
        rt::object!(basic_string<i8>, all_match_result = <basic_string<i8>>::construct());
        let mut success = true;
        for matcher in rt::each(
            VectorNodePtrMatcherAllocator::begin_const(&raw const (*this).matchers).__i,
            VectorNodePtrMatcherAllocator::end_const(&raw const (*this).matchers).__i,
        ) {
            rt::object!(slistener = StringMatchResultListener::construct());
            // Return explanation for first failed matcher.
            if !<MatcherBase<*mut Node>>::match_and_explain(
                matcher as *const MatcherBase<*mut Node>,
                x,
                slistener as *mut MatchResultListener,
            ) {
                let mut explanation = rt::room!(basic_string<i8>);
                StringMatchResultListener::str(&raw mut explanation, slistener);
                let _explanation = rt::guard(&raw mut explanation);
                if !success {
                    // Already had a failure.
                    MatchResultListener::shl_i8::<7>(listener, rt::literal(b", and \0"));
                }
                if !<basic_string<i8>>::empty(&raw const explanation) {
                    MatchResultListener::shl_string(listener, &raw const explanation);
                } else {
                    {
                        rt::temp!(t, basic_string<i8>);
                        MatchResultListener::shl_i8::<2>(
                            MatchResultListener::shl_string(
                                MatchResultListener::shl_i8::<22>(listener, rt::literal(b"which doesn't match (\0")),
                                {
                                    Self::describe(t.p(), this, matcher);
                                    t.live()
                                },
                            ),
                            rt::literal(b")\0"),
                        );
                    }
                }
                success = false;
                continue;
            }
            // Keep track of explanations in case all matchers succeed.
            let mut explanation = rt::room!(basic_string<i8>);
            StringMatchResultListener::str(&raw mut explanation, slistener);
            let _explanation = rt::guard(&raw mut explanation);
            if <basic_string<i8>>::empty(&raw const explanation) {
                {
                    rt::temp!(t, basic_string<i8>);
                    Self::describe(t.p(), this, matcher);
                    <basic_string<i8>>::assign_move(&raw mut explanation, t.live());
                }
            }
            if <basic_string<i8>>::empty(all_match_result) {
                <basic_string<i8>>::assign_str_str_2(all_match_result, &raw const explanation);
            } else if !<basic_string<i8>>::empty(&raw const explanation) {
                <basic_string<i8>>::add_assign_2(all_match_result, c", and ".as_ptr());
                <basic_string<i8>>::add_assign(all_match_result, &raw const explanation);
            }
        }
        if success {
            MatchResultListener::shl_string(listener, all_match_result);
        }
        success
    }

    /// Returns matcher description as a string.
    #[inline]
    pub unsafe fn describe(ret: *mut basic_string<i8>, this: *const Self, matcher: *const Matcher<*mut Node>) {
        rt::object!(listener = StringMatchResultListener::construct());
        <MatcherBase<*mut Node>>::describe_to(
            matcher as *const MatcherBase<*mut Node>,
            MatchResultListener::stream(listener as *mut MatchResultListener),
        );
        StringMatchResultListener::str(ret, listener);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllOfMatcherImplVtable {
    pub destroy: unsafe fn(*mut AllOfMatcherImpl),
    pub delete: unsafe fn(*mut AllOfMatcherImpl),
    pub describe_to: unsafe fn(*const AllOfMatcherImpl, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const AllOfMatcherImpl, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const AllOfMatcherImpl, *const *mut Node, *mut MatchResultListener) -> bool,
}

pub static ALL_OF_MATCHER_IMPL_VTABLE: rt::Const<(rt::VTable<AllOfMatcherImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AllOfMatcherImplVtable {
            destroy: AllOfMatcherImpl::destroy,
            delete: |p0| unsafe {
                AllOfMatcherImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: AllOfMatcherImpl::describe_to,
            describe_negation_to: AllOfMatcherImpl::describe_negation_to,
            match_and_explain: AllOfMatcherImpl::match_and_explain,
        },
    },));

/// VariadicMatcher is used for the variadic implementation of
/// all_of(m_1, m_2, ...) and AnyOf(m_1, m_2, ...).
/// CombiningMatcher<T> is used to recursively combine the provided matchers
/// (of type Args...).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariadicMatcherAnyOfMatcherImpl {
    pub matchers: TupleStringHasSubstrMatcherPolymorphicMatcherStringEndsWithMatcherPolymorphicMatcher,
}

impl VariadicMatcherAnyOfMatcherImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        TupleStringHasSubstrMatcherPolymorphicMatcherStringEndsWithMatcherPolymorphicMatcher::destroy(
            &raw mut (*this).matchers,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        matchers: *const PolymorphicMatcher<EndsWithMatcher>,
        matchers_2: *const PolymorphicMatcher<HasSubstrMatcher>,
        matchers_3: *const PolymorphicMatcher<HasSubstrMatcher>,
        matchers_4: *const PolymorphicMatcher<HasSubstrMatcher>,
    ) {
        TupleStringHasSubstrMatcherPolymorphicMatcherStringEndsWithMatcherPolymorphicMatcher::construct(
            &raw mut (*this).matchers,
            matchers,
            matchers_2,
            matchers_3,
            matchers_4,
        );
    }

    /// This template type conversion operator allows an
    /// VariadicMatcher<Matcher1, Matcher2...> object to match any type that
    /// all of the provided matchers (Matcher1, Matcher2, ...) can match.
    #[inline]
    pub unsafe fn to_string_matcher(ret: *mut MatcherString, this: *const Self) {
        rt::scoped!(VectorStringMatcherAllocator, values = VectorStringMatcherAllocator::new());
        Self::create_variadic_matcher::<EndsWithMatcher, 0, 1>(
            this,
            &raw mut values,
            rt::zeroed!(integral_constant<usize>),
        );
        MatcherString::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<AnyOfMatcherImplString>()) as *mut AnyOfMatcherImplString,
                AnyOfMatcherImplString::new(&mut rt::scoped(VectorStringMatcherAllocator::new_move(&raw mut values)).0),
            ) as *const MatcherInterfaceVtable<*const basic_string<i8>>,
        );
    }

    #[inline]
    pub unsafe fn create_variadic_matcher_3(
        this: *const Self,
        values: *mut VectorStringMatcherAllocator,
        p2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, MatcherString);
            safe_matcher_cast::<
                MatcherString,
                *const PolymorphicMatcher<HasSubstrMatcher>,
                basic_string<i8>,
                PolymorphicMatcher<HasSubstrMatcher>,
                false,
                0,
                (),
                (),
            >(
                t.p(),
                get_t_3::<
                    PolymorphicMatcher<EndsWithMatcher>,
                    PolymorphicMatcher<HasSubstrMatcher>,
                    PolymorphicMatcher<HasSubstrMatcher>,
                    PolymorphicMatcher<HasSubstrMatcher>,
                >(&raw const (*this).matchers),
            );
            VectorStringMatcherAllocator::push_back_move_string_matcher(values, t.live());
        }
    }
}

impl VariadicMatcher<Matcher<*mut Node>> {
    #[inline]
    pub unsafe fn new_all_of_matcher_impl(
        matchers: *const Matcher<*mut Node>,
        matchers_2: *const Matcher<*mut Node>,
    ) -> Self {
        Self { matchers: TupleNodePtrMatcher::with_t_3(matchers, matchers_2) }
    }

    #[inline]
    pub unsafe fn to_node_ptr_matcher(ret: *mut Matcher<*mut Node>, this: *const Self) {
        rt::scoped!(VectorNodePtrMatcherAllocator, values = VectorNodePtrMatcherAllocator::new());
        Self::create_variadic_matcher::<*mut Node, *mut Node, *mut Node, MatcherCastImplNodePtrMatcherNode_2>(
            this,
            &raw mut values,
            rt::zeroed!(integral_constant<usize>),
        );
        <Matcher<*mut Node>>::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<AllOfMatcherImpl>()) as *mut AllOfMatcherImpl,
                AllOfMatcherImpl::new(&mut rt::scoped(VectorNodePtrMatcherAllocator::new_move(&raw mut values)).0),
            ) as *const MatcherInterfaceVtable<*const *mut Node>,
        );
    }
}

impl VariadicMatcher<PolymorphicMatcher<HasSubstrMatcher>> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        matchers: *const PolymorphicMatcher<HasSubstrMatcher>,
        matchers_2: *const PolymorphicMatcher<HasSubstrMatcher>,
    ) {
        TupleStringHasSubstrMatcherPolymorphicMatcherStringHasSubstrMatcherPolymorphicMatcher::construct_with_t(
            &raw mut (*this).matchers,
            matchers,
            matchers_2,
        );
    }

    #[inline]
    pub unsafe fn to_string_matcher(ret: *mut MatcherString, this: *const Self) {
        rt::scoped!(VectorStringMatcherAllocator, values = VectorStringMatcherAllocator::new());
        Self::create_variadic_matcher_string_0(this, &raw mut values, rt::zeroed!(integral_constant<usize>));
        MatcherString::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<AnyOfMatcherImplString>()) as *mut AnyOfMatcherImplString,
                AnyOfMatcherImplString::new(&mut rt::scoped(VectorStringMatcherAllocator::new_move(&raw mut values)).0),
            ) as *const MatcherInterfaceVtable<*const basic_string<i8>>,
        );
    }

    #[inline]
    pub unsafe fn create_variadic_matcher_string_0(
        this: *const Self,
        values: *mut VectorStringMatcherAllocator,
        p2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, MatcherString);
            safe_matcher_cast::<
                MatcherString,
                *const PolymorphicMatcher<HasSubstrMatcher>,
                basic_string<i8>,
                PolymorphicMatcher<HasSubstrMatcher>,
                false,
                0,
                (),
                (),
            >(
                t.p(),
                get_t_0_tuple_2::<PolymorphicMatcher<HasSubstrMatcher>, PolymorphicMatcher<HasSubstrMatcher>>(
                    &raw const (*this).matchers,
                ),
            );
            VectorStringMatcherAllocator::push_back_move_string_matcher(values, t.live());
        }
        Self::create_variadic_matcher_string_1(this, values, rt::zeroed!(integral_constant<usize>));
    }

    #[inline]
    pub unsafe fn create_variadic_matcher_string_1(
        this: *const Self,
        values: *mut VectorStringMatcherAllocator,
        p2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, MatcherString);
            safe_matcher_cast::<
                MatcherString,
                *const PolymorphicMatcher<HasSubstrMatcher>,
                basic_string<i8>,
                PolymorphicMatcher<HasSubstrMatcher>,
                false,
                0,
                (),
                (),
            >(
                t.p(),
                get_t_1_tuple_2::<PolymorphicMatcher<HasSubstrMatcher>, PolymorphicMatcher<HasSubstrMatcher>>(
                    &raw const (*this).matchers,
                ),
            );
            VectorStringMatcherAllocator::push_back_move_string_matcher(values, t.live());
        }
    }
}

impl VariadicMatcher<i32> {
    #[inline]
    pub unsafe fn to_i32_matcher(ret: *mut Matcher<*const i32, i32>, this: *const Self) {
        rt::scoped!(VectorI32MatcherAllocator, values = VectorI32MatcherAllocator::new());
        Self::create_variadic_matcher_0(this, &raw mut values, rt::zeroed!(integral_constant<usize>));
        Matcher::<*const i32, i32>::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<AnyOfMatcherImplI32>()) as *mut AnyOfMatcherImplI32,
                AnyOfMatcherImplI32::new(&mut rt::scoped(VectorI32MatcherAllocator::new_move(&raw mut values)).0),
            ) as *const MatcherInterfaceVtable<*const i32>,
        );
    }
}

impl VariadicMatcher<EqMatcher<TryAbortResult>> {
    #[inline]
    pub unsafe fn to_try_abort_result_matcher(
        ret: *mut Matcher<*const TryAbortResult, TryAbortResult>,
        this: *const Self,
    ) {
        rt::scoped!(VectorTryAbortResult, values = VectorTryAbortResult::new());
        Self::create_variadic_matcher::<*const TryAbortResult, TryAbortResult, EqMatcher<TryAbortResult>, ()>(
            this,
            &raw mut values,
            rt::zeroed!(integral_constant<usize>),
        );
        Matcher::<*const TryAbortResult, TryAbortResult>::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<AnyOfMatcherImplVtable<*const TryAbortResult>>())
                    as *mut AnyOfMatcherImplVtable<*const TryAbortResult>,
                <AnyOfMatcherImplVtable<*const TryAbortResult>>::new(
                    &mut rt::scoped(VectorTryAbortResult::new_move(&raw mut values)).0,
                ),
            ) as *const MatcherInterfaceVtable<*const TryAbortResult>,
        );
    }
}

impl VariadicMatcher<*mut Node> {
    #[inline]
    pub unsafe fn to_node_ptr_matcher(ret: *mut Matcher<*const *mut Node, *mut Node>, this: *const Self) {
        rt::scoped!(VectorNodePtrMatcherAllocator_2, values = VectorNodePtrMatcherAllocator_2::new());
        Self::create_variadic_matcher_0(this, &raw mut values, rt::zeroed!(integral_constant<usize>));
        Matcher::<*const *mut Node, *mut Node>::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<AnyOfMatcherImplNode>()) as *mut AnyOfMatcherImplNode,
                AnyOfMatcherImplNode::new(
                    &mut rt::scoped(VectorNodePtrMatcherAllocator_2::new_move(&raw mut values)).0,
                ),
            ) as *const MatcherInterfaceVtable<*const *mut Node>,
        );
    }
}

impl rt::Destroy for VariadicMatcherAnyOfMatcherImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariadicMatcherAnyOfMatcherImpl) { VariadicMatcherAnyOfMatcherImpl::destroy(this) }
}

impl AnyOfMatcherImplI32 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ANY_OF_MATCHER_IMPL_I32_VTABLE.0.0.slots as *const rt::Table;
        VectorI32MatcherAllocator::destroy_17(&raw mut (*this).matchers);
        MatcherInterfaceVtable::<*const i32>::destroy(this as *mut MatcherInterfaceVtable<*const i32>);
    }

    #[inline]
    pub unsafe fn new(matchers: *mut VectorI32MatcherAllocator) -> Self {
        let mut this = Self {
            base: MatcherInterfaceVtable::<*const i32>::new(),
            matchers: VectorI32MatcherAllocator::new_move(matchers),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const ANY_OF_MATCHER_IMPL_I32_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"(".as_ptr());
        for i in 0..VectorI32MatcherAllocator::size(&raw const (*this).matchers) {
            if i != 0 {
                print_str(os, c") or (".as_ptr());
            }
            MatcherBase::<*const i32, i32>::describe_to(
                VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*const i32, i32>,
                os,
            );
        }
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"(".as_ptr());
        for i in 0..VectorI32MatcherAllocator::size(&raw const (*this).matchers) {
            if i != 0 {
                print_str(os, c") and (".as_ptr());
            }
            MatcherBase::<*const i32, i32>::describe_negation_to(
                VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*const i32, i32>,
                os,
            );
        }
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, x: *const i32, listener: *mut MatchResultListener) -> bool {
        if !MatchResultListener::is_interested(listener) {
            // Fast path to avoid unnecessary formatting of match explanations.
            for matcher in rt::each(
                VectorI32MatcherAllocator::begin_const(&raw const (*this).matchers).__i,
                VectorI32MatcherAllocator::end_const(&raw const (*this).matchers).__i,
            ) {
                if MatcherBase::<*const i32, i32>::matches(matcher as *const MatcherBase<*const i32, i32>, x) {
                    return true;
                }
            }
            return false;
        }
        // This method uses matcher's explanation when explaining the result.
        // However, if matcher doesn't provide one, this method uses matcher's
        // description.
        rt::object!(basic_string<i8>, no_match_result = <basic_string<i8>>::construct());
        for matcher in rt::each(
            VectorI32MatcherAllocator::begin_const(&raw const (*this).matchers).__i,
            VectorI32MatcherAllocator::end_const(&raw const (*this).matchers).__i,
        ) {
            rt::object!(slistener = StringMatchResultListener::construct());
            // Return explanation for first match.
            if MatcherBase::<*const i32, i32>::match_and_explain(
                matcher as *const MatcherBase<*const i32, i32>,
                x,
                slistener as *mut MatchResultListener,
            ) {
                let mut explanation = rt::room!(basic_string<i8>);
                StringMatchResultListener::str(&raw mut explanation, slistener);
                let _explanation = rt::guard(&raw mut explanation);
                if !<basic_string<i8>>::empty(&raw const explanation) {
                    MatchResultListener::shl_string(listener, &raw const explanation);
                } else {
                    {
                        rt::temp!(t, basic_string<i8>);
                        MatchResultListener::shl_i8::<2>(
                            MatchResultListener::shl_string(
                                MatchResultListener::shl_i8::<16>(listener, rt::literal(b"which matches (\0")),
                                {
                                    Self::describe(t.p(), this, matcher);
                                    t.live()
                                },
                            ),
                            rt::literal(b")\0"),
                        );
                    }
                }
                return true;
            }
            // Keep track of explanations in case there is no match.
            let mut explanation = rt::room!(basic_string<i8>);
            StringMatchResultListener::str(&raw mut explanation, slistener);
            let _explanation = rt::guard(&raw mut explanation);
            if <basic_string<i8>>::empty(&raw const explanation) {
                {
                    rt::temp!(t, basic_string<i8>);
                    Self::describe_negation(t.p(), this, matcher);
                    <basic_string<i8>>::assign_move(&raw mut explanation, t.live());
                }
            }
            if <basic_string<i8>>::empty(no_match_result) {
                <basic_string<i8>>::assign_str_str_2(no_match_result, &raw const explanation);
            } else if !<basic_string<i8>>::empty(&raw const explanation) {
                <basic_string<i8>>::add_assign_2(no_match_result, c", and ".as_ptr());
                <basic_string<i8>>::add_assign(no_match_result, &raw const explanation);
            }
        }
        MatchResultListener::shl_string(listener, no_match_result);
        false
    }
}

impl AnyOfMatcherImplString {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ANY_OF_MATCHER_IMPL_STRING_VTABLE.0.0.slots as *const rt::Table;
        VectorStringMatcherAllocator::destroy_string_matcher(&raw mut (*this).matchers);
        MatcherInterfaceVtable::<*const basic_string<i8>>::destroy(
            this as *mut MatcherInterfaceVtable<*const basic_string<i8>>,
        );
    }

    #[inline]
    pub unsafe fn new(matchers: *mut VectorStringMatcherAllocator) -> Self {
        let mut this = Self {
            base: MatcherInterfaceVtable::<*const basic_string<i8>>::new(),
            matchers: VectorStringMatcherAllocator::new_move(matchers),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const ANY_OF_MATCHER_IMPL_STRING_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"(".as_ptr());
        for i in 0..VectorStringMatcherAllocator::size(&raw const (*this).matchers) {
            if i != 0 {
                print_str(os, c") or (".as_ptr());
            }
            MatcherBaseString::describe_to(
                VectorStringMatcherAllocator::index_const(&raw const (*this).matchers, i) as *const MatcherBaseString,
                os,
            );
        }
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"(".as_ptr());
        for i in 0..VectorStringMatcherAllocator::size(&raw const (*this).matchers) {
            if i != 0 {
                print_str(os, c") and (".as_ptr());
            }
            MatcherBaseString::describe_negation_to(
                VectorStringMatcherAllocator::index_const(&raw const (*this).matchers, i) as *const MatcherBaseString,
                os,
            );
        }
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        x: *const basic_string<i8>,
        listener: *mut MatchResultListener,
    ) -> bool {
        if !MatchResultListener::is_interested(listener) {
            // Fast path to avoid unnecessary formatting of match explanations.
            for matcher in rt::each(
                VectorStringMatcherAllocator::begin_const(&raw const (*this).matchers).__i,
                VectorStringMatcherAllocator::end_const(&raw const (*this).matchers).__i,
            ) {
                if MatcherBaseString::matches(matcher as *const MatcherBaseString, x) {
                    return true;
                }
            }
            return false;
        }
        // This method uses matcher's explanation when explaining the result.
        // However, if matcher doesn't provide one, this method uses matcher's
        // description.
        rt::object!(basic_string<i8>, no_match_result = <basic_string<i8>>::construct());
        for matcher in rt::each(
            VectorStringMatcherAllocator::begin_const(&raw const (*this).matchers).__i,
            VectorStringMatcherAllocator::end_const(&raw const (*this).matchers).__i,
        ) {
            rt::object!(slistener = StringMatchResultListener::construct());
            // Return explanation for first match.
            if MatcherBaseString::match_and_explain(
                matcher as *const MatcherBaseString,
                x,
                slistener as *mut MatchResultListener,
            ) {
                let mut explanation = rt::room!(basic_string<i8>);
                StringMatchResultListener::str(&raw mut explanation, slistener);
                let _explanation = rt::guard(&raw mut explanation);
                if !<basic_string<i8>>::empty(&raw const explanation) {
                    MatchResultListener::shl_string(listener, &raw const explanation);
                } else {
                    {
                        rt::temp!(t, basic_string<i8>);
                        MatchResultListener::shl_i8::<2>(
                            MatchResultListener::shl_string(
                                MatchResultListener::shl_i8::<16>(listener, rt::literal(b"which matches (\0")),
                                {
                                    Self::describe(t.p(), this, matcher);
                                    t.live()
                                },
                            ),
                            rt::literal(b")\0"),
                        );
                    }
                }
                return true;
            }
            // Keep track of explanations in case there is no match.
            let mut explanation = rt::room!(basic_string<i8>);
            StringMatchResultListener::str(&raw mut explanation, slistener);
            let _explanation = rt::guard(&raw mut explanation);
            if <basic_string<i8>>::empty(&raw const explanation) {
                {
                    rt::temp!(t, basic_string<i8>);
                    Self::describe_negation(t.p(), this, matcher);
                    <basic_string<i8>>::assign_move(&raw mut explanation, t.live());
                }
            }
            if <basic_string<i8>>::empty(no_match_result) {
                <basic_string<i8>>::assign_str_str_2(no_match_result, &raw const explanation);
            } else if !<basic_string<i8>>::empty(&raw const explanation) {
                <basic_string<i8>>::add_assign_2(no_match_result, c", and ".as_ptr());
                <basic_string<i8>>::add_assign(no_match_result, &raw const explanation);
            }
        }
        MatchResultListener::shl_string(listener, no_match_result);
        false
    }
}

impl AnyOfMatcherImplVtable<*const TryAbortResult> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ANY_OF_MATCHER_IMPL_VTABLE.0.0.slots as *const rt::Table;
        VectorTryAbortResult::destroy_17(&raw mut (*this).matchers);
        MatcherInterfaceVtable::<*const TryAbortResult>::destroy(
            this as *mut MatcherInterfaceVtable<*const TryAbortResult>,
        );
    }

    #[inline]
    pub unsafe fn new(matchers: *mut VectorTryAbortResult) -> Self {
        let mut this = Self {
            base: MatcherInterfaceVtable::<*const TryAbortResult>::new(),
            matchers: VectorTryAbortResult::new_move(matchers),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const ANY_OF_MATCHER_IMPL_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"(".as_ptr());
        for i in 0..VectorTryAbortResult::size(&raw const (*this).matchers) {
            if i != 0 {
                print_str(os, c") or (".as_ptr());
            }
            MatcherBase::<*const TryAbortResult, TryAbortResult>::describe_to(
                VectorTryAbortResult::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*const TryAbortResult, TryAbortResult>,
                os,
            );
        }
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"(".as_ptr());
        for i in 0..VectorTryAbortResult::size(&raw const (*this).matchers) {
            if i != 0 {
                print_str(os, c") and (".as_ptr());
            }
            MatcherBase::<*const TryAbortResult, TryAbortResult>::describe_negation_to(
                VectorTryAbortResult::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*const TryAbortResult, TryAbortResult>,
                os,
            );
        }
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        x: *const TryAbortResult,
        listener: *mut MatchResultListener,
    ) -> bool {
        if !MatchResultListener::is_interested(listener) {
            // Fast path to avoid unnecessary formatting of match explanations.
            for matcher in rt::each(
                VectorTryAbortResult::begin_const(&raw const (*this).matchers).__i,
                VectorTryAbortResult::end_const(&raw const (*this).matchers).__i,
            ) {
                if MatcherBase::<*const TryAbortResult, TryAbortResult>::matches(
                    matcher as *const MatcherBase<*const TryAbortResult, TryAbortResult>,
                    x,
                ) {
                    return true;
                }
            }
            return false;
        }
        // This method uses matcher's explanation when explaining the result.
        // However, if matcher doesn't provide one, this method uses matcher's
        // description.
        rt::object!(basic_string<i8>, no_match_result = <basic_string<i8>>::construct());
        for matcher in rt::each(
            VectorTryAbortResult::begin_const(&raw const (*this).matchers).__i,
            VectorTryAbortResult::end_const(&raw const (*this).matchers).__i,
        ) {
            rt::object!(slistener = StringMatchResultListener::construct());
            // Return explanation for first match.
            if MatcherBase::<*const TryAbortResult, TryAbortResult>::match_and_explain(
                matcher as *const MatcherBase<*const TryAbortResult, TryAbortResult>,
                x,
                slistener as *mut MatchResultListener,
            ) {
                let mut explanation = rt::room!(basic_string<i8>);
                StringMatchResultListener::str(&raw mut explanation, slistener);
                let _explanation = rt::guard(&raw mut explanation);
                if !<basic_string<i8>>::empty(&raw const explanation) {
                    MatchResultListener::shl_string(listener, &raw const explanation);
                } else {
                    {
                        rt::temp!(t, basic_string<i8>);
                        MatchResultListener::shl_i8::<2>(
                            MatchResultListener::shl_string(
                                MatchResultListener::shl_i8::<16>(listener, rt::literal(b"which matches (\0")),
                                {
                                    Self::describe(t.p(), this, matcher);
                                    t.live()
                                },
                            ),
                            rt::literal(b")\0"),
                        );
                    }
                }
                return true;
            }
            // Keep track of explanations in case there is no match.
            let mut explanation = rt::room!(basic_string<i8>);
            StringMatchResultListener::str(&raw mut explanation, slistener);
            let _explanation = rt::guard(&raw mut explanation);
            if <basic_string<i8>>::empty(&raw const explanation) {
                {
                    rt::temp!(t, basic_string<i8>);
                    Self::describe_negation(t.p(), this, matcher);
                    <basic_string<i8>>::assign_move(&raw mut explanation, t.live());
                }
            }
            if <basic_string<i8>>::empty(no_match_result) {
                <basic_string<i8>>::assign_str_str_2(no_match_result, &raw const explanation);
            } else if !<basic_string<i8>>::empty(&raw const explanation) {
                <basic_string<i8>>::add_assign_2(no_match_result, c", and ".as_ptr());
                <basic_string<i8>>::add_assign(no_match_result, &raw const explanation);
            }
        }
        MatchResultListener::shl_string(listener, no_match_result);
        false
    }
}

impl AnyOfMatcherImplNode {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ANY_OF_MATCHER_IMPL_NODE_VTABLE.0.0.slots as *const rt::Table;
        VectorNodePtrMatcherAllocator_2::destroy_17(&raw mut (*this).matchers);
        MatcherInterfaceVtable::<*const *mut Node>::destroy(this as *mut MatcherInterfaceVtable<*const *mut Node>);
    }

    #[inline]
    pub unsafe fn new(matchers: *mut VectorNodePtrMatcherAllocator_2) -> Self {
        let mut this = Self {
            base: MatcherInterfaceVtable::<*const *mut Node>::new(),
            matchers: VectorNodePtrMatcherAllocator_2::new_move(matchers),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const ANY_OF_MATCHER_IMPL_NODE_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"(".as_ptr());
        for i in 0..VectorNodePtrMatcherAllocator_2::size(&raw const (*this).matchers) {
            if i != 0 {
                print_str(os, c") or (".as_ptr());
            }
            MatcherBase::<*const *mut Node, *mut Node>::describe_to(
                VectorNodePtrMatcherAllocator_2::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*const *mut Node, *mut Node>,
                os,
            );
        }
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"(".as_ptr());
        for i in 0..VectorNodePtrMatcherAllocator_2::size(&raw const (*this).matchers) {
            if i != 0 {
                print_str(os, c") and (".as_ptr());
            }
            MatcherBase::<*const *mut Node, *mut Node>::describe_negation_to(
                VectorNodePtrMatcherAllocator_2::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*const *mut Node, *mut Node>,
                os,
            );
        }
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        x: *const *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        if !MatchResultListener::is_interested(listener) {
            // Fast path to avoid unnecessary formatting of match explanations.
            for matcher in rt::each(
                VectorNodePtrMatcherAllocator_2::begin_const(&raw const (*this).matchers).__i,
                VectorNodePtrMatcherAllocator_2::end_const(&raw const (*this).matchers).__i,
            ) {
                if MatcherBase::<*const *mut Node, *mut Node>::matches(
                    matcher as *const MatcherBase<*const *mut Node, *mut Node>,
                    x,
                ) {
                    return true;
                }
            }
            return false;
        }
        // This method uses matcher's explanation when explaining the result.
        // However, if matcher doesn't provide one, this method uses matcher's
        // description.
        rt::object!(basic_string<i8>, no_match_result = <basic_string<i8>>::construct());
        for matcher in rt::each(
            VectorNodePtrMatcherAllocator_2::begin_const(&raw const (*this).matchers).__i,
            VectorNodePtrMatcherAllocator_2::end_const(&raw const (*this).matchers).__i,
        ) {
            rt::object!(slistener = StringMatchResultListener::construct());
            // Return explanation for first match.
            if MatcherBase::<*const *mut Node, *mut Node>::match_and_explain(
                matcher as *const MatcherBase<*const *mut Node, *mut Node>,
                x,
                slistener as *mut MatchResultListener,
            ) {
                let mut explanation = rt::room!(basic_string<i8>);
                StringMatchResultListener::str(&raw mut explanation, slistener);
                let _explanation = rt::guard(&raw mut explanation);
                if !<basic_string<i8>>::empty(&raw const explanation) {
                    MatchResultListener::shl_string(listener, &raw const explanation);
                } else {
                    {
                        rt::temp!(t, basic_string<i8>);
                        MatchResultListener::shl_i8::<2>(
                            MatchResultListener::shl_string(
                                MatchResultListener::shl_i8::<16>(listener, rt::literal(b"which matches (\0")),
                                {
                                    Self::describe(t.p(), this, matcher);
                                    t.live()
                                },
                            ),
                            rt::literal(b")\0"),
                        );
                    }
                }
                return true;
            }
            // Keep track of explanations in case there is no match.
            let mut explanation = rt::room!(basic_string<i8>);
            StringMatchResultListener::str(&raw mut explanation, slistener);
            let _explanation = rt::guard(&raw mut explanation);
            if <basic_string<i8>>::empty(&raw const explanation) {
                {
                    rt::temp!(t, basic_string<i8>);
                    Self::describe_negation(t.p(), this, matcher);
                    <basic_string<i8>>::assign_move(&raw mut explanation, t.live());
                }
            }
            if <basic_string<i8>>::empty(no_match_result) {
                <basic_string<i8>>::assign_str_str_2(no_match_result, &raw const explanation);
            } else if !<basic_string<i8>>::empty(&raw const explanation) {
                <basic_string<i8>>::add_assign_2(no_match_result, c", and ".as_ptr());
                <basic_string<i8>>::add_assign(no_match_result, &raw const explanation);
            }
        }
        MatchResultListener::shl_string(listener, no_match_result);
        false
    }
}

/// Implements the AnyOf(m1, m2) matcher for a particular argument type
/// T.  We do not nest it inside the AnyOfMatcher class template, as
/// that will prevent different instantiations of AnyOfMatcher from
/// sharing the same EitherOfMatcherImpl<T> class.
pub static ANY_OF_MATCHER_IMPL_I32_VTABLE: rt::Const<(rt::VTable<AnyOfMatcherImplVtableI32>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AnyOfMatcherImplVtableI32 {
            destroy: AnyOfMatcherImplI32::destroy,
            delete: |p0| unsafe {
                AnyOfMatcherImplI32::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: AnyOfMatcherImplI32::describe_to,
            describe_negation_to: AnyOfMatcherImplI32::describe_negation_to,
            match_and_explain: AnyOfMatcherImplI32::match_and_explain,
        },
    },));

pub static ANY_OF_MATCHER_IMPL_STRING_VTABLE: rt::Const<(rt::VTable<AnyOfMatcherImplVtableString>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AnyOfMatcherImplVtableString {
            destroy: AnyOfMatcherImplString::destroy,
            delete: |p0| unsafe {
                AnyOfMatcherImplString::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: AnyOfMatcherImplString::describe_to,
            describe_negation_to: AnyOfMatcherImplString::describe_negation_to,
            match_and_explain: AnyOfMatcherImplString::match_and_explain,
        },
    },));

pub static ANY_OF_MATCHER_IMPL_VTABLE: rt::Const<(rt::VTable<AnyOfMatcherImplVtable_2<*const TryAbortResult>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AnyOfMatcherImplVtable_2::<*const TryAbortResult, Matcher<*const TryAbortResult, TryAbortResult>> {
            destroy: <AnyOfMatcherImplVtable<*const TryAbortResult>>::destroy,
            delete: |p0| unsafe {
                <AnyOfMatcherImplVtable<*const TryAbortResult>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: <AnyOfMatcherImplVtable<*const TryAbortResult>>::describe_to,
            describe_negation_to: <AnyOfMatcherImplVtable<*const TryAbortResult>>::describe_negation_to,
            match_and_explain: <AnyOfMatcherImplVtable<*const TryAbortResult>>::match_and_explain,
        },
    },));

pub static ANY_OF_MATCHER_IMPL_NODE_VTABLE: rt::Const<(rt::VTable<AnyOfMatcherImplVtableNode>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: AnyOfMatcherImplVtableNode {
            destroy: AnyOfMatcherImplNode::destroy,
            delete: |p0| unsafe {
                AnyOfMatcherImplNode::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: AnyOfMatcherImplNode::describe_to,
            describe_negation_to: AnyOfMatcherImplNode::describe_negation_to,
            match_and_explain: AnyOfMatcherImplNode::match_and_explain,
        },
    },));

/// Implements the polymorphic floating point equality matcher, which matches
/// two float values using ULP-based approximation or, optionally, a
/// user-specified epsilon.  The template is meant to be instantiated with
/// FloatType being either float or double.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatingEqMatcher {
    pub expected: f64,
    pub nan_eq_nan: bool,
    /// max_abs_error will be used for value comparison when >= 0.
    pub max_abs_error: f64,
}

impl FloatingEqMatcherImplVtable<*const f64> {
    #[inline]
    pub unsafe fn new(expected: f64, nan_eq_nan: bool, max_abs_error: f64) -> Self {
        let mut this = Self {
            base: MatcherInterfaceVtable::<*const f64>::new(),
            expected,
            nan_eq_nan,
            max_abs_error,
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const IMPL_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, value: *const f64, listener: *mut MatchResultListener) -> bool {
        let actual = FloatingPoint::<f64, usize>::new(*value);
        let expected = FloatingPoint::<f64, usize>::new((*this).expected);
        // Compares NaNs first, if nan_eq_nan is true.
        if actual.is_nan() || expected.is_nan() {
            if actual.is_nan() && expected.is_nan() {
                return (*this).nan_eq_nan;
            }
            // One is nan; the other is not nan.
            return false;
        }
        if Self::has_max_abs_error(this) {
            // We perform an equality check so that inf will match inf, regardless
            // of error bounds.  If the result of value - expected would result in
            // overflow or if either value is inf, the default result is infinity,
            // which should only match if max_abs_error is also infinity.
            if *value == (*this).expected {
                return true;
            }
            let diff = *value - (*this).expected;
            if rt::math::fabs(diff) <= (*this).max_abs_error {
                return true;
            }
            if MatchResultListener::is_interested(listener) {
                MatchResultListener::shl::<f64>(
                    MatchResultListener::shl_i8::<7>(
                        MatchResultListener::shl::<f64>(
                            MatchResultListener::shl_i8::<10>(listener, rt::literal(b"which is \0")),
                            &raw const diff,
                        ),
                        rt::literal(b" from \0"),
                    ),
                    &raw const (*this).expected,
                );
            }
            false
        } else {
            actual.almost_equals(&raw const expected)
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        // os->precision() returns the previously set precision, which we
        // store to restore the ostream to its original configuration
        // after outputting.
        let old_precision =
            ios_base::precision_with_prec(rt::virtual_base::<basic_ostream, ios_base>(os, -3), (15i32 + 2) as isize);
        if FloatingPoint::<f64, usize>::new((*this).expected).is_nan() {
            if (*this).nan_eq_nan {
                print_str(os, c"is NaN".as_ptr());
            } else {
                print_str(os, c"never matches".as_ptr());
            }
        } else {
            basic_ostream::shl_f64(print_str(os, c"is approximately ".as_ptr()), (*this).expected);
            if Self::has_max_abs_error(this) {
                print_str(
                    basic_ostream::shl_f64(print_str(os, c" (absolute error <= ".as_ptr()), (*this).max_abs_error),
                    c")".as_ptr(),
                );
            }
        }
        ios_base::precision_with_prec(rt::virtual_base::<basic_ostream, ios_base>(os, -3), old_precision);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        // As before, get original precision.
        let old_precision =
            ios_base::precision_with_prec(rt::virtual_base::<basic_ostream, ios_base>(os, -3), (15i32 + 2) as isize);
        if FloatingPoint::<f64, usize>::new((*this).expected).is_nan() {
            if (*this).nan_eq_nan {
                print_str(os, c"isn't NaN".as_ptr());
            } else {
                print_str(os, c"is anything".as_ptr());
            }
        } else {
            basic_ostream::shl_f64(print_str(os, c"isn't approximately ".as_ptr()), (*this).expected);
            if Self::has_max_abs_error(this) {
                print_str(
                    basic_ostream::shl_f64(print_str(os, c" (absolute error > ".as_ptr()), (*this).max_abs_error),
                    c")".as_ptr(),
                );
            }
        }
        // Restore original precision.
        ios_base::precision_with_prec(rt::virtual_base::<basic_ostream, ios_base>(os, -3), old_precision);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterfaceVtable::<*const f64>::destroy(this as *mut MatcherInterfaceVtable<*const f64>);
    }
}

impl FloatingEqMatcherImplVtable<f64> {
    #[inline]
    pub unsafe fn new(expected: f64, nan_eq_nan: bool, max_abs_error: f64) -> Self {
        let mut this = Self {
            base: MatcherInterfaceVtable::<f64>::new(),
            expected,
            nan_eq_nan,
            max_abs_error,
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = &raw const IMPL_2_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, value: f64, listener: *mut MatchResultListener) -> bool {
        let actual = FloatingPoint::<f64, usize>::new(value);
        let expected = FloatingPoint::<f64, usize>::new((*this).expected);
        // Compares NaNs first, if nan_eq_nan is true.
        if actual.is_nan() || expected.is_nan() {
            if actual.is_nan() && expected.is_nan() {
                return (*this).nan_eq_nan;
            }
            // One is nan; the other is not nan.
            return false;
        }
        if Self::has_max_abs_error(this) {
            // We perform an equality check so that inf will match inf, regardless
            // of error bounds.  If the result of value - expected would result in
            // overflow or if either value is inf, the default result is infinity,
            // which should only match if max_abs_error is also infinity.
            if value == (*this).expected {
                return true;
            }
            let diff = value - (*this).expected;
            if rt::math::fabs(diff) <= (*this).max_abs_error {
                return true;
            }
            if MatchResultListener::is_interested(listener) {
                MatchResultListener::shl::<f64>(
                    MatchResultListener::shl_i8::<7>(
                        MatchResultListener::shl::<f64>(
                            MatchResultListener::shl_i8::<10>(listener, rt::literal(b"which is \0")),
                            &raw const diff,
                        ),
                        rt::literal(b" from \0"),
                    ),
                    &raw const (*this).expected,
                );
            }
            false
        } else {
            actual.almost_equals(&raw const expected)
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        // os->precision() returns the previously set precision, which we
        // store to restore the ostream to its original configuration
        // after outputting.
        let old_precision =
            ios_base::precision_with_prec(rt::virtual_base::<basic_ostream, ios_base>(os, -3), (15i32 + 2) as isize);
        if FloatingPoint::<f64, usize>::new((*this).expected).is_nan() {
            if (*this).nan_eq_nan {
                print_str(os, c"is NaN".as_ptr());
            } else {
                print_str(os, c"never matches".as_ptr());
            }
        } else {
            basic_ostream::shl_f64(print_str(os, c"is approximately ".as_ptr()), (*this).expected);
            if Self::has_max_abs_error(this) {
                print_str(
                    basic_ostream::shl_f64(print_str(os, c" (absolute error <= ".as_ptr()), (*this).max_abs_error),
                    c")".as_ptr(),
                );
            }
        }
        ios_base::precision_with_prec(rt::virtual_base::<basic_ostream, ios_base>(os, -3), old_precision);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        // As before, get original precision.
        let old_precision =
            ios_base::precision_with_prec(rt::virtual_base::<basic_ostream, ios_base>(os, -3), (15i32 + 2) as isize);
        if FloatingPoint::<f64, usize>::new((*this).expected).is_nan() {
            if (*this).nan_eq_nan {
                print_str(os, c"isn't NaN".as_ptr());
            } else {
                print_str(os, c"is anything".as_ptr());
            }
        } else {
            basic_ostream::shl_f64(print_str(os, c"isn't approximately ".as_ptr()), (*this).expected);
            if Self::has_max_abs_error(this) {
                print_str(
                    basic_ostream::shl_f64(print_str(os, c" (absolute error > ".as_ptr()), (*this).max_abs_error),
                    c")".as_ptr(),
                );
            }
        }
        // Restore original precision.
        ios_base::precision_with_prec(rt::virtual_base::<basic_ostream, ios_base>(os, -3), old_precision);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterfaceVtable::<f64>::destroy(this as *mut MatcherInterfaceVtable<f64>);
    }
}

impl FloatingEqMatcher {
    /// Constructor for FloatingEqMatcher.
    /// The matcher's input will be compared with expected.  The matcher treats two
    /// NANs as equal if nan_eq_nan is true.  Otherwise, under IEEE standards,
    /// equality comparisons between NANs will always return false.  We specify a
    /// negative max_abs_error term to indicate that ULP-based approximation will
    /// be used for comparison.
    #[inline]
    pub unsafe fn new(expected: f64, nan_eq_nan: bool) -> Self { Self { expected, nan_eq_nan, max_abs_error: -1.0 } }

    /// The following 3 type conversion operators allow FloatEq(expected) and
    /// NanSensitiveFloatEq(expected) to be used as a Matcher<float>, a
    /// Matcher<const float&>, or a Matcher<float&>, but nothing else.
    #[inline]
    pub unsafe fn to_f64_matcher(ret: *mut Matcher<f64>, this: *const Self) {
        make_matcher::<f64>(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<FloatingEqMatcherImplVtable<f64>>())
                    as *mut FloatingEqMatcherImplVtable<f64>,
                FloatingEqMatcherImplVtable::<f64>::new((*this).expected, (*this).nan_eq_nan, (*this).max_abs_error),
            ) as *const MatcherInterfaceVtable<f64>,
        );
    }

    #[inline]
    pub unsafe fn to_f64_matcher_2(ret: *mut Matcher<*const f64, f64>, this: *const Self) {
        gtest_matchers::make_matcher(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<FloatingEqMatcherImplVtable<*const f64>>())
                    as *mut FloatingEqMatcherImplVtable<*const f64>,
                FloatingEqMatcherImplVtable::<*const f64>::new(
                    (*this).expected,
                    (*this).nan_eq_nan,
                    (*this).max_abs_error,
                ),
            ) as *const MatcherInterfaceVtable<*const f64>,
        );
    }
}

/// Implements floating point equality matcher as a Matcher<T>.
pub static IMPL_VTABLE: rt::Const<(rt::VTable<FloatingEqMatcherImplVtable_2<*const f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FloatingEqMatcherImplVtable_2::<*const f64> {
            destroy: FloatingEqMatcherImplVtable::<*const f64>::destroy,
            delete: |p0| unsafe {
                FloatingEqMatcherImplVtable::<*const f64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: FloatingEqMatcherImplVtable::<*const f64>::describe_to,
            describe_negation_to: FloatingEqMatcherImplVtable::<*const f64>::describe_negation_to,
            match_and_explain: FloatingEqMatcherImplVtable::<*const f64>::match_and_explain,
        },
    },));

pub static IMPL_2_VTABLE: rt::Const<(rt::VTable<FloatingEqMatcherImplVtable_2<f64>>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: FloatingEqMatcherImplVtable_2::<f64> {
        destroy: FloatingEqMatcherImplVtable::<f64>::destroy,
        delete: |p0| unsafe {
            FloatingEqMatcherImplVtable::<f64>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: FloatingEqMatcherImplVtable::<f64>::describe_to,
        describe_negation_to: FloatingEqMatcherImplVtable::<f64>::describe_negation_to,
        match_and_explain: FloatingEqMatcherImplVtable::<f64>::match_and_explain,
    },
},));

/// Implements the Field() matcher for matching a field (i.e. member
/// variable) of an object.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FieldMatcher {
    pub field: isize,
    pub matcher: Matcher<*const EmbedderStackState, EmbedderStackState>,
    /// Contains either "whose given field " if the name of the field is unknown
    /// or "whose field `name_of_field` " if the name is known.
    pub whose_field: basic_string<i8>,
}

impl FieldMatcher {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).field = (*p1).field;
        (*this).matcher = Matcher::<*const EmbedderStackState, EmbedderStackState>::new_copy(&raw const (*p1).matcher);
        <basic_string<i8>>::construct_copy(&raw mut (*this).whose_field, &raw const (*p1).whose_field);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <basic_string<i8>>::destroy(&raw mut (*this).whose_field);
        Matcher::<*const EmbedderStackState, EmbedderStackState>::destroy_embedder_stack_state(
            &raw mut (*this).matcher,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        field: isize,
        matcher: *const Matcher<*const EmbedderStackState, EmbedderStackState>,
    ) {
        (*this).field = field;
        (*this).matcher = Matcher::<*const EmbedderStackState, EmbedderStackState>::new_copy(matcher);
        <basic_string<i8>>::construct_with_s(
            &raw mut (*this).whose_field,
            c"whose given field ".as_ptr(),
            rt::zeroed!(allocator<i8>),
        );
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        print_string(print_str(os, c"is an object ".as_ptr()), &raw const (*this).whose_field);
        MatcherBase::<*const EmbedderStackState, EmbedderStackState>::describe_to(&raw const (*this).matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        print_string(print_str(os, c"is an object ".as_ptr()), &raw const (*this).whose_field);
        MatcherBase::<*const EmbedderStackState, EmbedderStackState>::describe_negation_to(
            &raw const (*this).matcher.base,
            os,
        );
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        value: *const GCConfig,
        listener: *mut MatchResultListener,
    ) -> bool {
        // FIXME: The dispatch on std::is_pointer was introduced as a workaround for
        // a compiler bug, and can now be removed.
        Self::match_and_explain_impl(this, rt::zeroed!(integral_constant<bool>), value, listener)
    }

    #[inline]
    pub unsafe fn match_and_explain_impl(
        this: *const Self,
        p1: integral_constant<bool>,
        obj: *const GCConfig,
        listener: *mut MatchResultListener,
    ) -> bool {
        MatchResultListener::shl_i8::<4>(
            MatchResultListener::shl_string(listener, &raw const (*this).whose_field),
            rt::literal(b"is \0"),
        );
        match_print_and_explain_const::<EmbedderStackState>(
            (obj as *const u8).offset((*this).field) as *const EmbedderStackState,
            &raw const (*this).matcher,
            listener,
        )
    }
}

impl rt::Destroy for FieldMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut FieldMatcher) { FieldMatcher::destroy(this) }
}

impl QuantifierMatcherImplVtable<*const ZoneVector<*mut Node>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const QUANTIFIER_MATCHER_IMPL_NODE_VTABLE.0.0.slots as *const rt::Table;
        Matcher::<*const *mut Node, *mut Node>::destroy_node_ptr(&raw mut (*this).inner_matcher);
        MatcherInterfaceVtable::<*const ZoneVector<*mut Node>>::destroy(
            this as *mut MatcherInterfaceVtable<*const ZoneVector<*mut Node>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, inner_matcher: *mut Node) {
        *(this as *mut MatcherInterfaceVtable<*const ZoneVector<*mut Node>>) =
            MatcherInterfaceVtable::<*const ZoneVector<*mut Node>>::new();
        (*this).base.base.vptr = &raw const QUANTIFIER_MATCHER_IMPL_NODE_VTABLE.0.0.slots as *const rt::Table;
        safe_matcher_cast::<Matcher<*const *mut Node, *mut Node>, *mut Node, *mut Node, *mut Node, true, 0, (), ()>(
            &raw mut (*this).inner_matcher,
            inner_matcher,
        );
    }

    /// Checks whether:
    /// * All elements in the container match, if all_elements_should_match.
    /// * Any element in the container matches, if !all_elements_should_match.
    #[inline]
    pub unsafe fn match_and_explain_impl(
        this: *const Self,
        all_elements_should_match: bool,
        container: *const ZoneVector<*mut Node>,
        listener: *mut MatchResultListener,
    ) -> bool {
        let stl_container = container;
        let mut i: usize = 0;
        let mut it = ZoneVector::<*mut Node>::begin_const(stl_container);
        while it != ZoneVector::<*mut Node>::end_const(stl_container) {
            {
                rt::object!(inner_listener = StringMatchResultListener::construct());
                let matches = MatcherBase::<*const *mut Node, *mut Node>::match_and_explain(
                    &raw const (*this).inner_matcher.base,
                    it,
                    inner_listener as *mut MatchResultListener,
                );
                if matches != all_elements_should_match {
                    MatchResultListener::shl_2::<*const i8, CharTraitsI8>(
                        MatchResultListener::shl::<usize>(
                            MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                            &raw const i,
                        ),
                        &if matches { c" matches".as_ptr() } else { c" doesn't match".as_ptr() },
                    );
                    {
                        rt::temp!(t, basic_string<i8>);
                        StringMatchResultListener::str(t.p(), inner_listener);
                        print_if_not_empty(t.live(), MatchResultListener::stream(listener));
                    }
                    return !all_elements_should_match;
                }
            }
            it = it.add(1);
            i = i.wrapping_add(1);
        }
        all_elements_should_match
    }
}

impl QuantifierMatcherImplVtable<*const NodeUses> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const QUANTIFIER_MATCHER_IMPL_NODE_USES_VTABLE.0.0.slots as *const rt::Table;
        Matcher::<*const *mut Node, *mut Node>::destroy_node_ptr(&raw mut (*this).inner_matcher);
        MatcherInterfaceVtable::<*const NodeUses>::destroy(this as *mut MatcherInterfaceVtable<*const NodeUses>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, inner_matcher: *mut Node) {
        *(this as *mut MatcherInterfaceVtable<*const NodeUses>) = MatcherInterfaceVtable::<*const NodeUses>::new();
        (*this).base.base.vptr = &raw const QUANTIFIER_MATCHER_IMPL_NODE_USES_VTABLE.0.0.slots as *const rt::Table;
        safe_matcher_cast::<Matcher<*const *mut Node, *mut Node>, *mut Node, *mut Node, *mut Node, true, 0, (), ()>(
            &raw mut (*this).inner_matcher,
            inner_matcher,
        );
    }

    #[inline]
    pub unsafe fn match_and_explain_impl(
        this: *const Self,
        all_elements_should_match: bool,
        container: *const NodeUses,
        listener: *mut MatchResultListener,
    ) -> bool {
        let stl_container = container;
        let mut i: usize = 0;
        let mut it = (*stl_container).begin();
        while it.ne((*stl_container).end()) {
            {
                rt::object!(inner_listener = StringMatchResultListener::construct());
                let matches = MatcherBase::<*const *mut Node, *mut Node>::match_and_explain(
                    &raw const (*this).inner_matcher.base,
                    &it.deref(),
                    inner_listener as *mut MatchResultListener,
                );
                if matches != all_elements_should_match {
                    MatchResultListener::shl_2::<*const i8, CharTraitsI8>(
                        MatchResultListener::shl::<usize>(
                            MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                            &raw const i,
                        ),
                        &if matches { c" matches".as_ptr() } else { c" doesn't match".as_ptr() },
                    );
                    {
                        rt::temp!(t, basic_string<i8>);
                        StringMatchResultListener::str(t.p(), inner_listener);
                        print_if_not_empty(t.live(), MatchResultListener::stream(listener));
                    }
                    return !all_elements_should_match;
                }
            }
            UsesConstIterator::inc(&raw mut it);
            i = i.wrapping_add(1);
        }
        all_elements_should_match
    }
}

/// Holds the logic common to ContainsMatcherImpl and EachMatcherImpl.
pub static QUANTIFIER_MATCHER_IMPL_NODE_VTABLE: rt::Const<(
    rt::VTable<QuantifierMatcherImplVtable_2<*const ZoneVector<*mut Node>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: QuantifierMatcherImplVtable_2::<*const ZoneVector<*mut Node>> {
        destroy: QuantifierMatcherImplVtable::<*const ZoneVector<*mut Node>>::destroy,
        delete: |p0| unsafe {
            QuantifierMatcherImplVtable::<*const ZoneVector<*mut Node>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

pub static QUANTIFIER_MATCHER_IMPL_NODE_USES_VTABLE: rt::Const<(
    rt::VTable<QuantifierMatcherImplVtable_2<*const NodeUses>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: QuantifierMatcherImplVtable_2::<*const NodeUses> {
        destroy: QuantifierMatcherImplVtable::<*const NodeUses>::destroy,
        delete: |p0| unsafe {
            QuantifierMatcherImplVtable::<*const NodeUses>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl ContainsMatcherImplVtable<*const ZoneVector<*mut Node>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        QuantifierMatcherImplVtable::<*const ZoneVector<*mut Node>>::destroy(
            this as *mut QuantifierMatcherImplVtable<*const ZoneVector<*mut Node>>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, inner_matcher: *mut Node) {
        QuantifierMatcherImplVtable::<*const ZoneVector<*mut Node>>::construct(
            this as *mut QuantifierMatcherImplVtable<*const ZoneVector<*mut Node>>,
            inner_matcher,
        );
        *(this as *mut *const rt::Table) = &raw const CONTAINS_MATCHER_IMPL_NODE_VTABLE.0.0.slots as *const rt::Table;
    }

    /// Describes what this matcher does.
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"contains at least one element that ".as_ptr());
        MatcherBase::<*const *mut Node, *mut Node>::describe_to(&raw const (*this).base.inner_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"doesn't contain any element that ".as_ptr());
        MatcherBase::<*const *mut Node, *mut Node>::describe_to(&raw const (*this).base.inner_matcher.base, os);
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const ZoneVector<*mut Node>,
        listener: *mut MatchResultListener,
    ) -> bool {
        QuantifierMatcherImplVtable::<*const ZoneVector<*mut Node>>::match_and_explain_impl(
            this as *const QuantifierMatcherImplVtable<*const ZoneVector<*mut Node>>,
            false,
            container,
            listener,
        )
    }
}

impl ContainsMatcherImplVtable<*const NodeUses> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        QuantifierMatcherImplVtable::<*const NodeUses>::destroy(
            this as *mut QuantifierMatcherImplVtable<*const NodeUses>,
        );
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, inner_matcher: *mut Node) {
        QuantifierMatcherImplVtable::<*const NodeUses>::construct(
            this as *mut QuantifierMatcherImplVtable<*const NodeUses>,
            inner_matcher,
        );
        *(this as *mut *const rt::Table) =
            &raw const CONTAINS_MATCHER_IMPL_NODE_USES_VTABLE.0.0.slots as *const rt::Table;
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"contains at least one element that ".as_ptr());
        MatcherBase::<*const *mut Node, *mut Node>::describe_to(&raw const (*this).base.inner_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        print_str(os, c"doesn't contain any element that ".as_ptr());
        MatcherBase::<*const *mut Node, *mut Node>::describe_to(&raw const (*this).base.inner_matcher.base, os);
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const NodeUses,
        listener: *mut MatchResultListener,
    ) -> bool {
        QuantifierMatcherImplVtable::<*const NodeUses>::match_and_explain_impl(
            this as *const QuantifierMatcherImplVtable<*const NodeUses>,
            false,
            container,
            listener,
        )
    }
}

/// Implements Contains(element_matcher) for the given argument type Container.
/// Symmetric to EachMatcherImpl.
pub static CONTAINS_MATCHER_IMPL_NODE_VTABLE: rt::Const<(
    rt::VTable<ContainsMatcherImplVtable_2<*const ZoneVector<*mut Node>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ContainsMatcherImplVtable_2::<*const ZoneVector<*mut Node>> {
        destroy: ContainsMatcherImplVtable::<*const ZoneVector<*mut Node>>::destroy,
        delete: |p0| unsafe {
            ContainsMatcherImplVtable::<*const ZoneVector<*mut Node>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: ContainsMatcherImplVtable::<*const ZoneVector<*mut Node>>::describe_to,
        describe_negation_to: ContainsMatcherImplVtable::<*const ZoneVector<*mut Node>>::describe_negation_to,
        match_and_explain: ContainsMatcherImplVtable::<*const ZoneVector<*mut Node>>::match_and_explain,
    },
},));

pub static CONTAINS_MATCHER_IMPL_NODE_USES_VTABLE: rt::Const<(
    rt::VTable<ContainsMatcherImplVtable_2<*const NodeUses>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ContainsMatcherImplVtable_2::<*const NodeUses> {
        destroy: ContainsMatcherImplVtable::<*const NodeUses>::destroy,
        delete: |p0| unsafe {
            ContainsMatcherImplVtable::<*const NodeUses>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: ContainsMatcherImplVtable::<*const NodeUses>::describe_to,
        describe_negation_to: ContainsMatcherImplVtable::<*const NodeUses>::describe_negation_to,
        match_and_explain: ContainsMatcherImplVtable::<*const NodeUses>::match_and_explain,
    },
},));

/// Implements polymorphic Contains(element_matcher).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainsMatcher {
    pub inner_matcher: *mut Node,
}

impl ContainsMatcher {
    #[inline]
    pub unsafe fn new(m: *mut Node) -> Self { Self { inner_matcher: m } }

    #[inline]
    pub unsafe fn to_node_ptr_zone_vector_matcher(ret: *mut MatcherNodePtrZoneVector, this: Self) {
        // NOLINT
        let p = rt::operator_new(size_of::<ContainsMatcherImplVtable<*const ZoneVector<*mut Node>>>())
            as *mut ContainsMatcherImplVtable<*const ZoneVector<*mut Node>>;
        ContainsMatcherImplVtable::<*const ZoneVector<*mut Node>>::construct(p, this.inner_matcher);
        MatcherNodePtrZoneVector::construct(ret, &raw const (*p).base.base);
    }

    #[inline]
    pub unsafe fn to_node_uses_matcher(ret: *mut Matcher<*const NodeUses, NodeUses>, this: Self) {
        // NOLINT
        let p = rt::operator_new(size_of::<ContainsMatcherImplVtable<*const NodeUses>>())
            as *mut ContainsMatcherImplVtable<*const NodeUses>;
        ContainsMatcherImplVtable::<*const NodeUses>::construct(p, this.inner_matcher);
        Matcher::<*const NodeUses, NodeUses>::construct(ret, &raw const (*p).base.base);
    }
}

impl ElementsAreMatcherImplI32 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_I32_VTABLE.0.0.slots as *const rt::Table;
        VectorI32MatcherAllocator::destroy_17(&raw mut (*this).matchers);
        MatcherInterfaceI32::destroy(this as *mut MatcherInterfaceI32);
    }

    /// Constructs the matcher from a sequence of element values or
    /// element matchers.
    #[inline]
    pub unsafe fn construct_i32_span_i32_ptr___wrap_iter(
        this: *mut Self,
        mut first: __wrap_iter<*const i32>,
        last: __wrap_iter<*const i32>,
    ) {
        *(this as *mut MatcherInterfaceI32) = MatcherInterfaceI32::new();
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_I32_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorI32MatcherAllocator::new();
        while !eq_wrap_iter_wrap_iter::<i32>(first, last) {
            {
                rt::temp!(t, Matcher<*const i32, i32>);
                matcher_cast::<Matcher<*const i32, i32>, i32, MatcherCastImpl<*const i32, i32>, true, 0, (), ()>(
                    t.p(),
                    *__wrap_iter::<*const i32>::post_inc(&raw mut first, 0).deref(),
                );
                VectorI32MatcherAllocator::push_back_move_matcher_move(&raw mut (*this).matchers, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn construct_i32_span_i32_matcher_ptr_wrap_iter(
        this: *mut Self,
        mut first: WrapIterI32MatcherPtr_2,
        last: WrapIterI32MatcherPtr_2,
    ) {
        *(this as *mut MatcherInterfaceI32) = MatcherInterfaceI32::new();
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_I32_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorI32MatcherAllocator::new();
        while !eq_wrap_iter::<Matcher<*const i32, i32>>(first, last) {
            {
                rt::temp!(t, Matcher<*const i32, i32>);
                matcher_cast::<
                    Matcher<*const i32, i32>,
                    *const Matcher<*const i32, i32>,
                    MatcherCastImplI32Matcher,
                    false,
                    0,
                    (),
                    (),
                >(t.p(), WrapIterI32MatcherPtr_2::post_inc(&raw mut first, 0).deref());
                VectorI32MatcherAllocator::push_back_move_matcher_move(&raw mut (*this).matchers, t.live());
            }
        }
    }

    /// Describes what this matcher does.
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"is empty".as_ptr());
        } else if Self::count(this) == 1 {
            print_str(os, c"has 1 element that ".as_ptr());
            MatcherBase::<*const i32, i32>::describe_to(
                VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, 0)
                    as *const MatcherBase<*const i32, i32>,
                os,
            );
        } else {
            {
                rt::temp!(t, Message);
                print_str(
                    print_message(print_str(os, c"has ".as_ptr()), {
                        Self::elements(t.p(), Self::count(this));
                        t.live()
                    }),
                    c" where\n".as_ptr(),
                );
            }
            let mut i: usize = 0;
            while i != Self::count(this) {
                print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
                MatcherBase::<*const i32, i32>::describe_to(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, i)
                        as *const MatcherBase<*const i32, i32>,
                    os,
                );
                if i.wrapping_add(1) < Self::count(this) {
                    print_str(os, c",\n".as_ptr());
                }
                i = i.wrapping_add(1);
            }
        }
    }

    /// Describes what the negation of this matcher does.
    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"isn't empty".as_ptr());
            return;
        }
        {
            rt::temp!(t, Message);
            print_str(
                print_message(print_str(os, c"doesn't have ".as_ptr()), {
                    Self::elements(t.p(), Self::count(this));
                    t.live()
                }),
                c", or\n".as_ptr(),
            );
        }
        let mut i: usize = 0;
        while i != Self::count(this) {
            print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
            MatcherBase::<*const i32, i32>::describe_negation_to(
                VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*const i32, i32>,
                os,
            );
            if i.wrapping_add(1) < Self::count(this) {
                print_str(os, c", or\n".as_ptr());
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const span<i32, *const i32>,
        listener: *mut MatchResultListener,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::object!(explanations = VectorStringAllocator::construct(Self::count(this)));
        let stl_container = container;
        let mut it = (*stl_container).begin();
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while !eq_wrap_iter_wrap_iter::<i32>(it, (*stl_container).end()) && exam_pos != Self::count(this) {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::<*const i32, i32>::match_and_explain(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    it.deref(),
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    <basic_string<i8>>::assign_move(VectorStringAllocator::index(explanations, exam_pos), a);
                }
            } else {
                match_ = MatcherBase::<*const i32, i32>::matches(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    it.deref(),
                );
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            __wrap_iter::<*const i32>::inc(&raw mut it);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while !eq_wrap_iter_wrap_iter::<i32>(it, (*stl_container).end()) {
            actual_count = actual_count.wrapping_add(1);
            __wrap_iter::<*const i32>::inc(&raw mut it);
        }
        if actual_count != Self::count(this) {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                {
                    rt::temp!(t, Message);
                    MatchResultListener::shl_3::<Message>(
                        MatchResultListener::shl_i8::<11>(listener, rt::literal(b"which has \0")),
                        {
                            Self::elements(t.p(), actual_count);
                            t.live()
                        },
                    );
                }
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let mut unmatched_it = (*stl_container).begin();
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    __wrap_iter::<*const i32>::inc(&raw mut unmatched_it);
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    rt::temp!(t, basic_string<i8>);
                    MatchResultListener::shl_i8::<3>(
                        MatchResultListener::shl_string(
                            MatchResultListener::shl_i8::<3>(
                                MatchResultListener::shl::<usize>(
                                    MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                    &raw const exam_pos,
                                ),
                                rt::literal(b" (\0"),
                            ),
                            {
                                print_to_string::<i32>(t.p(), unmatched_it.deref());
                                t.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::<*const i32, i32>::describe_negation_to(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    VectorStringAllocator::index(explanations, exam_pos),
                    MatchResultListener::stream(listener),
                );
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != Self::count(this) {
                let s = VectorStringAllocator::index(explanations, i) as *const basic_string<i8>;
                if !<basic_string<i8>>::empty(s) {
                    if reason_printed {
                        MatchResultListener::shl_i8::<7>(listener, rt::literal(b",\nand \0"));
                    }
                    MatchResultListener::shl_string(
                        MatchResultListener::shl_i8::<11>(
                            MatchResultListener::shl::<usize>(
                                MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                &raw const i,
                            ),
                            rt::literal(b" matches, \0"),
                        ),
                        s,
                    );
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

impl ElementsAreMatcherImpl<*const span<i32>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_I32_SPAN_VTABLE.0.0.slots as *const rt::Table;
        VectorI32MatcherAllocator::destroy_17(&raw mut (*this).matchers);
        MatcherInterfaceVtable::<*const span<i32>>::destroy(this as *mut MatcherInterfaceVtable<*const span<i32>>);
    }

    #[inline]
    pub unsafe fn construct_i32_span_i32_ptr___wrap_iter(
        this: *mut Self,
        mut first: __wrap_iter<*const i32>,
        last: __wrap_iter<*const i32>,
    ) {
        *(this as *mut MatcherInterfaceVtable<*const span<i32>>) = MatcherInterfaceVtable::<*const span<i32>>::new();
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_I32_SPAN_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorI32MatcherAllocator::new();
        while !eq_wrap_iter_wrap_iter::<i32>(first, last) {
            {
                rt::temp!(t, Matcher<*const i32, i32>);
                matcher_cast::<Matcher<*const i32, i32>, i32, MatcherCastImpl<*const i32, i32>, true, 0, (), ()>(
                    t.p(),
                    *__wrap_iter::<*const i32>::post_inc(&raw mut first, 0).deref(),
                );
                VectorI32MatcherAllocator::push_back_move_matcher_move(&raw mut (*this).matchers, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn construct_i32_span_i32_matcher_ptr_wrap_iter(
        this: *mut Self,
        mut first: WrapIterI32MatcherPtr_2,
        last: WrapIterI32MatcherPtr_2,
    ) {
        *(this as *mut MatcherInterfaceVtable<*const span<i32>>) = MatcherInterfaceVtable::<*const span<i32>>::new();
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_I32_SPAN_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorI32MatcherAllocator::new();
        while !eq_wrap_iter::<Matcher<*const i32, i32>>(first, last) {
            {
                rt::temp!(t, Matcher<*const i32, i32>);
                matcher_cast::<
                    Matcher<*const i32, i32>,
                    *const Matcher<*const i32, i32>,
                    MatcherCastImplI32Matcher,
                    false,
                    0,
                    (),
                    (),
                >(t.p(), WrapIterI32MatcherPtr_2::post_inc(&raw mut first, 0).deref());
                VectorI32MatcherAllocator::push_back_move_matcher_move(&raw mut (*this).matchers, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"is empty".as_ptr());
        } else if Self::count(this) == 1 {
            print_str(os, c"has 1 element that ".as_ptr());
            MatcherBase::<*const i32, i32>::describe_to(
                VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, 0)
                    as *const MatcherBase<*const i32, i32>,
                os,
            );
        } else {
            {
                rt::temp!(t, Message);
                print_str(
                    print_message(print_str(os, c"has ".as_ptr()), {
                        Self::elements(t.p(), Self::count(this));
                        t.live()
                    }),
                    c" where\n".as_ptr(),
                );
            }
            let mut i: usize = 0;
            while i != Self::count(this) {
                print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
                MatcherBase::<*const i32, i32>::describe_to(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, i)
                        as *const MatcherBase<*const i32, i32>,
                    os,
                );
                if i.wrapping_add(1) < Self::count(this) {
                    print_str(os, c",\n".as_ptr());
                }
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"isn't empty".as_ptr());
            return;
        }
        {
            rt::temp!(t, Message);
            print_str(
                print_message(print_str(os, c"doesn't have ".as_ptr()), {
                    Self::elements(t.p(), Self::count(this));
                    t.live()
                }),
                c", or\n".as_ptr(),
            );
        }
        let mut i: usize = 0;
        while i != Self::count(this) {
            print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
            MatcherBase::<*const i32, i32>::describe_negation_to(
                VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*const i32, i32>,
                os,
            );
            if i.wrapping_add(1) < Self::count(this) {
                print_str(os, c", or\n".as_ptr());
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const span<i32>,
        listener: *mut MatchResultListener,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::object!(explanations = VectorStringAllocator::construct(Self::count(this)));
        let stl_container = container;
        let mut it = (*stl_container).begin();
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while !eq_wrap_iter::<i32>(it, (*stl_container).end_2()) && exam_pos != Self::count(this) {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::<*const i32, i32>::match_and_explain(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    it.deref(),
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    <basic_string<i8>>::assign_move(VectorStringAllocator::index(explanations, exam_pos), a);
                }
            } else {
                match_ = MatcherBase::<*const i32, i32>::matches(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    it.deref(),
                );
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            __wrap_iter::<*mut i32>::inc_2(&raw mut it);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while !eq_wrap_iter::<i32>(it, (*stl_container).end_2()) {
            actual_count = actual_count.wrapping_add(1);
            __wrap_iter::<*mut i32>::inc_2(&raw mut it);
        }
        if actual_count != Self::count(this) {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                {
                    rt::temp!(t, Message);
                    MatchResultListener::shl_3::<Message>(
                        MatchResultListener::shl_i8::<11>(listener, rt::literal(b"which has \0")),
                        {
                            Self::elements(t.p(), actual_count);
                            t.live()
                        },
                    );
                }
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let mut unmatched_it = (*stl_container).begin();
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    __wrap_iter::<*mut i32>::inc_2(&raw mut unmatched_it);
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    rt::temp!(t, basic_string<i8>);
                    MatchResultListener::shl_i8::<3>(
                        MatchResultListener::shl_string(
                            MatchResultListener::shl_i8::<3>(
                                MatchResultListener::shl::<usize>(
                                    MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                    &raw const exam_pos,
                                ),
                                rt::literal(b" (\0"),
                            ),
                            {
                                print_to_string::<i32>(t.p(), unmatched_it.deref());
                                t.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::<*const i32, i32>::describe_negation_to(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    VectorStringAllocator::index(explanations, exam_pos),
                    MatchResultListener::stream(listener),
                );
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != Self::count(this) {
                let s = VectorStringAllocator::index(explanations, i) as *const basic_string<i8>;
                if !<basic_string<i8>>::empty(s) {
                    if reason_printed {
                        MatchResultListener::shl_i8::<7>(listener, rt::literal(b",\nand \0"));
                    }
                    MatchResultListener::shl_string(
                        MatchResultListener::shl_i8::<11>(
                            MatchResultListener::shl::<usize>(
                                MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                &raw const i,
                            ),
                            rt::literal(b" matches, \0"),
                        ),
                        s,
                    );
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

impl ElementsAreMatcherImpl<*const VectorI32Allocator> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_3_VTABLE.0.0.slots as *const rt::Table;
        VectorI32MatcherAllocator::destroy_17(&raw mut (*this).matchers);
        MatcherInterfaceVtable::<*const VectorI32Allocator>::destroy(
            this as *mut MatcherInterfaceVtable<*const VectorI32Allocator>,
        );
    }

    #[inline]
    pub unsafe fn construct_i32_vector(
        this: *mut Self,
        mut first: WrapIterI32MatcherPtr_2,
        last: WrapIterI32MatcherPtr_2,
    ) {
        *(this as *mut MatcherInterfaceVtable<*const VectorI32Allocator>) =
            MatcherInterfaceVtable::<*const VectorI32Allocator>::new();
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_3_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorI32MatcherAllocator::new();
        while !eq_wrap_iter::<Matcher<*const i32, i32>>(first, last) {
            {
                rt::temp!(t, Matcher<*const i32, i32>);
                matcher_cast::<
                    Matcher<*const i32, i32>,
                    *const Matcher<*const i32, i32>,
                    MatcherCastImplI32Matcher,
                    false,
                    0,
                    (),
                    (),
                >(t.p(), WrapIterI32MatcherPtr_2::post_inc(&raw mut first, 0).deref());
                VectorI32MatcherAllocator::push_back_move_matcher_move(&raw mut (*this).matchers, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"is empty".as_ptr());
        } else if Self::count(this) == 1 {
            print_str(os, c"has 1 element that ".as_ptr());
            MatcherBase::<*const i32, i32>::describe_to(
                VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, 0)
                    as *const MatcherBase<*const i32, i32>,
                os,
            );
        } else {
            {
                rt::temp!(t, Message);
                print_str(
                    print_message(print_str(os, c"has ".as_ptr()), {
                        Self::elements(t.p(), Self::count(this));
                        t.live()
                    }),
                    c" where\n".as_ptr(),
                );
            }
            let mut i: usize = 0;
            while i != Self::count(this) {
                print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
                MatcherBase::<*const i32, i32>::describe_to(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, i)
                        as *const MatcherBase<*const i32, i32>,
                    os,
                );
                if i.wrapping_add(1) < Self::count(this) {
                    print_str(os, c",\n".as_ptr());
                }
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"isn't empty".as_ptr());
            return;
        }
        {
            rt::temp!(t, Message);
            print_str(
                print_message(print_str(os, c"doesn't have ".as_ptr()), {
                    Self::elements(t.p(), Self::count(this));
                    t.live()
                }),
                c", or\n".as_ptr(),
            );
        }
        let mut i: usize = 0;
        while i != Self::count(this) {
            print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
            MatcherBase::<*const i32, i32>::describe_negation_to(
                VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*const i32, i32>,
                os,
            );
            if i.wrapping_add(1) < Self::count(this) {
                print_str(os, c", or\n".as_ptr());
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const VectorI32Allocator,
        listener: *mut MatchResultListener,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::object!(explanations = VectorStringAllocator::construct(Self::count(this)));
        let stl_container = container;
        let mut it = VectorI32Allocator::begin_const(stl_container);
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while !eq_wrap_iter_wrap_iter::<i32>(it, VectorI32Allocator::end_const(stl_container))
            && exam_pos != Self::count(this)
        {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::<*const i32, i32>::match_and_explain(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    it.deref(),
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    <basic_string<i8>>::assign_move(VectorStringAllocator::index(explanations, exam_pos), a);
                }
            } else {
                match_ = MatcherBase::<*const i32, i32>::matches(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    it.deref(),
                );
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            __wrap_iter::<*const i32>::inc(&raw mut it);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while !eq_wrap_iter_wrap_iter::<i32>(it, VectorI32Allocator::end_const(stl_container)) {
            actual_count = actual_count.wrapping_add(1);
            __wrap_iter::<*const i32>::inc(&raw mut it);
        }
        if actual_count != Self::count(this) {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                {
                    rt::temp!(t, Message);
                    MatchResultListener::shl_3::<Message>(
                        MatchResultListener::shl_i8::<11>(listener, rt::literal(b"which has \0")),
                        {
                            Self::elements(t.p(), actual_count);
                            t.live()
                        },
                    );
                }
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let mut unmatched_it = VectorI32Allocator::begin_const(stl_container);
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    __wrap_iter::<*const i32>::inc(&raw mut unmatched_it);
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    rt::temp!(t, basic_string<i8>);
                    MatchResultListener::shl_i8::<3>(
                        MatchResultListener::shl_string(
                            MatchResultListener::shl_i8::<3>(
                                MatchResultListener::shl::<usize>(
                                    MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                    &raw const exam_pos,
                                ),
                                rt::literal(b" (\0"),
                            ),
                            {
                                print_to_string::<i32>(t.p(), unmatched_it.deref());
                                t.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::<*const i32, i32>::describe_negation_to(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    VectorStringAllocator::index(explanations, exam_pos),
                    MatchResultListener::stream(listener),
                );
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != Self::count(this) {
                let s = VectorStringAllocator::index(explanations, i) as *const basic_string<i8>;
                if !<basic_string<i8>>::empty(s) {
                    if reason_printed {
                        MatchResultListener::shl_i8::<7>(listener, rt::literal(b",\nand \0"));
                    }
                    MatchResultListener::shl_string(
                        MatchResultListener::shl_i8::<11>(
                            MatchResultListener::shl::<usize>(
                                MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                &raw const i,
                            ),
                            rt::literal(b" matches, \0"),
                        ),
                        s,
                    );
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

impl ElementsAreMatcherImpl<*const VectorStringAllocator, MatcherString> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_STRING_VTABLE.0.0.slots as *const rt::Table;
        VectorStringMatcherAllocator::destroy_string_matcher(&raw mut (*this).matchers);
        MatcherInterfaceVtable::<*const VectorStringAllocator>::destroy(
            this as *mut MatcherInterfaceVtable<*const VectorStringAllocator>,
        );
    }

    #[inline]
    pub unsafe fn construct_string(
        this: *mut Self,
        mut first: __wrap_iter<*mut MatcherString>,
        last: __wrap_iter<*mut MatcherString>,
    ) {
        *(this as *mut MatcherInterfaceVtable<*const VectorStringAllocator>) =
            MatcherInterfaceVtable::<*const VectorStringAllocator>::new();
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_STRING_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorStringMatcherAllocator::new();
        while !eq_wrap_iter::<MatcherString>(first, last) {
            {
                rt::temp!(t, MatcherString);
                matcher_cast::<MatcherString, *const MatcherString, MatcherCastImplStringMatcher, false, 0, (), ()>(
                    t.p(),
                    __wrap_iter::<*mut MatcherString>::post_inc(&raw mut first, 0).deref(),
                );
                VectorStringMatcherAllocator::push_back_move_string_matcher(&raw mut (*this).matchers, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"is empty".as_ptr());
        } else if Self::count(this) == 1 {
            print_str(os, c"has 1 element that ".as_ptr());
            MatcherBaseString::describe_to(
                VectorStringMatcherAllocator::index_const(&raw const (*this).matchers, 0) as *const MatcherBaseString,
                os,
            );
        } else {
            {
                rt::temp!(t, Message);
                print_str(
                    print_message(print_str(os, c"has ".as_ptr()), {
                        Self::elements(t.p(), Self::count(this));
                        t.live()
                    }),
                    c" where\n".as_ptr(),
                );
            }
            let mut i: usize = 0;
            while i != Self::count(this) {
                print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
                MatcherBaseString::describe_to(
                    VectorStringMatcherAllocator::index_const(&raw const (*this).matchers, i)
                        as *const MatcherBaseString,
                    os,
                );
                if i.wrapping_add(1) < Self::count(this) {
                    print_str(os, c",\n".as_ptr());
                }
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"isn't empty".as_ptr());
            return;
        }
        {
            rt::temp!(t, Message);
            print_str(
                print_message(print_str(os, c"doesn't have ".as_ptr()), {
                    Self::elements(t.p(), Self::count(this));
                    t.live()
                }),
                c", or\n".as_ptr(),
            );
        }
        let mut i: usize = 0;
        while i != Self::count(this) {
            print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
            MatcherBaseString::describe_negation_to(
                VectorStringMatcherAllocator::index_const(&raw const (*this).matchers, i) as *const MatcherBaseString,
                os,
            );
            if i.wrapping_add(1) < Self::count(this) {
                print_str(os, c", or\n".as_ptr());
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const VectorStringAllocator,
        listener: *mut MatchResultListener,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::object!(explanations = VectorStringAllocator::construct(Self::count(this)));
        let stl_container = container;
        let mut it = VectorStringAllocator::begin_const(stl_container);
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while !eq_wrap_iter_wrap_iter::<basic_string<i8>>(it, VectorStringAllocator::end_const(stl_container))
            && exam_pos != Self::count(this)
        {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBaseString::match_and_explain(
                    VectorStringMatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBaseString,
                    it.deref(),
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    <basic_string<i8>>::assign_move(VectorStringAllocator::index(explanations, exam_pos), a);
                }
            } else {
                match_ = MatcherBaseString::matches(
                    VectorStringMatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBaseString,
                    it.deref(),
                );
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            __wrap_iter::<*const basic_string<i8>>::inc(&raw mut it);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while !eq_wrap_iter_wrap_iter::<basic_string<i8>>(it, VectorStringAllocator::end_const(stl_container)) {
            actual_count = actual_count.wrapping_add(1);
            __wrap_iter::<*const basic_string<i8>>::inc(&raw mut it);
        }
        if actual_count != Self::count(this) {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                {
                    rt::temp!(t, Message);
                    MatchResultListener::shl_3::<Message>(
                        MatchResultListener::shl_i8::<11>(listener, rt::literal(b"which has \0")),
                        {
                            Self::elements(t.p(), actual_count);
                            t.live()
                        },
                    );
                }
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let mut unmatched_it = VectorStringAllocator::begin_const(stl_container);
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    __wrap_iter::<*const basic_string<i8>>::inc(&raw mut unmatched_it);
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    rt::temp!(t, basic_string<i8>);
                    MatchResultListener::shl_i8::<3>(
                        MatchResultListener::shl_string(
                            MatchResultListener::shl_i8::<3>(
                                MatchResultListener::shl::<usize>(
                                    MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                    &raw const exam_pos,
                                ),
                                rt::literal(b" (\0"),
                            ),
                            {
                                print_to_string_string(t.p(), unmatched_it.deref());
                                t.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBaseString::describe_negation_to(
                    VectorStringMatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBaseString,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    VectorStringAllocator::index(explanations, exam_pos),
                    MatchResultListener::stream(listener),
                );
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != Self::count(this) {
                let s = VectorStringAllocator::index(explanations, i) as *const basic_string<i8>;
                if !<basic_string<i8>>::empty(s) {
                    if reason_printed {
                        MatchResultListener::shl_i8::<7>(listener, rt::literal(b",\nand \0"));
                    }
                    MatchResultListener::shl_string(
                        MatchResultListener::shl_i8::<11>(
                            MatchResultListener::shl::<usize>(
                                MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                &raw const i,
                            ),
                            rt::literal(b" matches, \0"),
                        ),
                        s,
                    );
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

impl ElementsAreMatcherImplU8 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_U8_VTABLE.0.0.slots as *const rt::Table;
        VectorU8MatcherAllocator::destroy_17(&raw mut (*this).matchers);
        MatcherInterfaceVtable::<*const VectorWasmType>::destroy(
            this as *mut MatcherInterfaceVtable<*const VectorWasmType>,
        );
    }

    #[inline]
    pub unsafe fn construct_u8_str(this: *mut Self, mut first: __wrap_iter<*const u8>, last: __wrap_iter<*const u8>) {
        *(this as *mut MatcherInterfaceVtable<*const VectorWasmType>) =
            MatcherInterfaceVtable::<*const VectorWasmType>::new();
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_U8_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorU8MatcherAllocator::new();
        while !eq_wrap_iter_wrap_iter::<u8>(first, last) {
            {
                rt::temp!(t, Matcher<*const u8, u8>);
                matcher_cast::<Matcher<*const u8, u8>, u8, MatcherCastImpl<*const u8, u8>, true, 0, (), ()>(
                    t.p(),
                    *__wrap_iter::<*const u8>::post_inc(&raw mut first, 0).deref(),
                );
                VectorU8MatcherAllocator::push_back_move_matcher_move(&raw mut (*this).matchers, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn construct_u8_u8(this: *mut Self, mut first: WrapIterU8MatcherPtr, last: WrapIterU8MatcherPtr) {
        *(this as *mut MatcherInterfaceVtable<*const VectorWasmType>) =
            MatcherInterfaceVtable::<*const VectorWasmType>::new();
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_U8_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorU8MatcherAllocator::new();
        while !eq_wrap_iter::<Matcher<*const u8, u8>>(first, last) {
            {
                rt::temp!(t, Matcher<*const u8, u8>);
                matcher_cast::<
                    Matcher<*const u8, u8>,
                    *const Matcher<*const u8, u8>,
                    MatcherCastImplU8Matcher,
                    false,
                    0,
                    (),
                    (),
                >(t.p(), WrapIterU8MatcherPtr::post_inc(&raw mut first, 0).deref());
                VectorU8MatcherAllocator::push_back_move_matcher_move(&raw mut (*this).matchers, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"is empty".as_ptr());
        } else if Self::count(this) == 1 {
            print_str(os, c"has 1 element that ".as_ptr());
            MatcherBase::<*const u8, u8>::describe_to(
                VectorU8MatcherAllocator::index_const(&raw const (*this).matchers, 0)
                    as *const MatcherBase<*const u8, u8>,
                os,
            );
        } else {
            {
                rt::temp!(t, Message);
                print_str(
                    print_message(print_str(os, c"has ".as_ptr()), {
                        Self::elements(t.p(), Self::count(this));
                        t.live()
                    }),
                    c" where\n".as_ptr(),
                );
            }
            let mut i: usize = 0;
            while i != Self::count(this) {
                print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
                MatcherBase::<*const u8, u8>::describe_to(
                    VectorU8MatcherAllocator::index_const(&raw const (*this).matchers, i)
                        as *const MatcherBase<*const u8, u8>,
                    os,
                );
                if i.wrapping_add(1) < Self::count(this) {
                    print_str(os, c",\n".as_ptr());
                }
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"isn't empty".as_ptr());
            return;
        }
        {
            rt::temp!(t, Message);
            print_str(
                print_message(print_str(os, c"doesn't have ".as_ptr()), {
                    Self::elements(t.p(), Self::count(this));
                    t.live()
                }),
                c", or\n".as_ptr(),
            );
        }
        let mut i: usize = 0;
        while i != Self::count(this) {
            print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
            MatcherBase::<*const u8, u8>::describe_negation_to(
                VectorU8MatcherAllocator::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*const u8, u8>,
                os,
            );
            if i.wrapping_add(1) < Self::count(this) {
                print_str(os, c", or\n".as_ptr());
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const VectorWasmType,
        listener: *mut MatchResultListener,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::object!(explanations = VectorStringAllocator::construct(Self::count(this)));
        let stl_container = container;
        let mut it = VectorWasmType::begin_const(stl_container);
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while !eq_wrap_iter_wrap_iter::<u8>(it, VectorWasmType::end_const(stl_container))
            && exam_pos != Self::count(this)
        {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::<*const u8, u8>::match_and_explain(
                    VectorU8MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const u8, u8>,
                    it.deref(),
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    <basic_string<i8>>::assign_move(VectorStringAllocator::index(explanations, exam_pos), a);
                }
            } else {
                match_ = MatcherBase::<*const u8, u8>::matches(
                    VectorU8MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const u8, u8>,
                    it.deref(),
                );
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            __wrap_iter::<*const u8>::inc(&raw mut it);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while !eq_wrap_iter_wrap_iter::<u8>(it, VectorWasmType::end_const(stl_container)) {
            actual_count = actual_count.wrapping_add(1);
            __wrap_iter::<*const u8>::inc(&raw mut it);
        }
        if actual_count != Self::count(this) {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                {
                    rt::temp!(t, Message);
                    MatchResultListener::shl_3::<Message>(
                        MatchResultListener::shl_i8::<11>(listener, rt::literal(b"which has \0")),
                        {
                            Self::elements(t.p(), actual_count);
                            t.live()
                        },
                    );
                }
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let mut unmatched_it = VectorWasmType::begin_const(stl_container);
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    __wrap_iter::<*const u8>::inc(&raw mut unmatched_it);
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    rt::temp!(t, basic_string<i8>);
                    MatchResultListener::shl_i8::<3>(
                        MatchResultListener::shl_string(
                            MatchResultListener::shl_i8::<3>(
                                MatchResultListener::shl::<usize>(
                                    MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                    &raw const exam_pos,
                                ),
                                rt::literal(b" (\0"),
                            ),
                            {
                                print_to_string_u8(t.p(), unmatched_it.deref());
                                t.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::<*const u8, u8>::describe_negation_to(
                    VectorU8MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const u8, u8>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    VectorStringAllocator::index(explanations, exam_pos),
                    MatchResultListener::stream(listener),
                );
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != Self::count(this) {
                let s = VectorStringAllocator::index(explanations, i) as *const basic_string<i8>;
                if !<basic_string<i8>>::empty(s) {
                    if reason_printed {
                        MatchResultListener::shl_i8::<7>(listener, rt::literal(b",\nand \0"));
                    }
                    MatchResultListener::shl_string(
                        MatchResultListener::shl_i8::<11>(
                            MatchResultListener::shl::<usize>(
                                MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                &raw const i,
                            ),
                            rt::literal(b" matches, \0"),
                        ),
                        s,
                    );
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

impl ElementsAreMatcherImplU16 {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_U16_VTABLE.0.0.slots as *const rt::Table;
        VectorU16MatcherAllocator::destroy_17(&raw mut (*this).matchers);
        MatcherInterfaceVtable::<*const VectorU16Allocator>::destroy(
            this as *mut MatcherInterfaceVtable<*const VectorU16Allocator>,
        );
    }

    #[inline]
    pub unsafe fn construct_u16(this: *mut Self, mut first: __wrap_iter<*const u16>, last: __wrap_iter<*const u16>) {
        *(this as *mut MatcherInterfaceVtable<*const VectorU16Allocator>) =
            MatcherInterfaceVtable::<*const VectorU16Allocator>::new();
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_U16_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorU16MatcherAllocator::new();
        while !eq_wrap_iter_wrap_iter::<u16>(first, last) {
            {
                rt::temp!(t, Matcher<*const u16, u16>);
                matcher_cast::<Matcher<*const u16, u16>, u16, MatcherCastImpl<*const u16, u16>, true, 0, (), ()>(
                    t.p(),
                    *__wrap_iter::<*const u16>::post_inc(&raw mut first, 0).deref(),
                );
                VectorU16MatcherAllocator::push_back_move_matcher_move(&raw mut (*this).matchers, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"is empty".as_ptr());
        } else if Self::count(this) == 1 {
            print_str(os, c"has 1 element that ".as_ptr());
            MatcherBase::<*const u16, u16>::describe_to(
                VectorU16MatcherAllocator::index_const(&raw const (*this).matchers, 0)
                    as *const MatcherBase<*const u16, u16>,
                os,
            );
        } else {
            {
                rt::temp!(t, Message);
                print_str(
                    print_message(print_str(os, c"has ".as_ptr()), {
                        Self::elements(t.p(), Self::count(this));
                        t.live()
                    }),
                    c" where\n".as_ptr(),
                );
            }
            let mut i: usize = 0;
            while i != Self::count(this) {
                print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
                MatcherBase::<*const u16, u16>::describe_to(
                    VectorU16MatcherAllocator::index_const(&raw const (*this).matchers, i)
                        as *const MatcherBase<*const u16, u16>,
                    os,
                );
                if i.wrapping_add(1) < Self::count(this) {
                    print_str(os, c",\n".as_ptr());
                }
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"isn't empty".as_ptr());
            return;
        }
        {
            rt::temp!(t, Message);
            print_str(
                print_message(print_str(os, c"doesn't have ".as_ptr()), {
                    Self::elements(t.p(), Self::count(this));
                    t.live()
                }),
                c", or\n".as_ptr(),
            );
        }
        let mut i: usize = 0;
        while i != Self::count(this) {
            print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
            MatcherBase::<*const u16, u16>::describe_negation_to(
                VectorU16MatcherAllocator::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*const u16, u16>,
                os,
            );
            if i.wrapping_add(1) < Self::count(this) {
                print_str(os, c", or\n".as_ptr());
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const VectorU16Allocator,
        listener: *mut MatchResultListener,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::object!(explanations = VectorStringAllocator::construct(Self::count(this)));
        let stl_container = container;
        let mut it = VectorU16Allocator::begin_const(stl_container);
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while !eq_wrap_iter_wrap_iter::<u16>(it, VectorU16Allocator::end_const(stl_container))
            && exam_pos != Self::count(this)
        {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::<*const u16, u16>::match_and_explain(
                    VectorU16MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const u16, u16>,
                    it.deref(),
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    <basic_string<i8>>::assign_move(VectorStringAllocator::index(explanations, exam_pos), a);
                }
            } else {
                match_ = MatcherBase::<*const u16, u16>::matches(
                    VectorU16MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const u16, u16>,
                    it.deref(),
                );
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            __wrap_iter::<*const u16>::inc(&raw mut it);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while !eq_wrap_iter_wrap_iter::<u16>(it, VectorU16Allocator::end_const(stl_container)) {
            actual_count = actual_count.wrapping_add(1);
            __wrap_iter::<*const u16>::inc(&raw mut it);
        }
        if actual_count != Self::count(this) {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                {
                    rt::temp!(t, Message);
                    MatchResultListener::shl_3::<Message>(
                        MatchResultListener::shl_i8::<11>(listener, rt::literal(b"which has \0")),
                        {
                            Self::elements(t.p(), actual_count);
                            t.live()
                        },
                    );
                }
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let mut unmatched_it = VectorU16Allocator::begin_const(stl_container);
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    __wrap_iter::<*const u16>::inc(&raw mut unmatched_it);
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    rt::temp!(t, basic_string<i8>);
                    MatchResultListener::shl_i8::<3>(
                        MatchResultListener::shl_string(
                            MatchResultListener::shl_i8::<3>(
                                MatchResultListener::shl::<usize>(
                                    MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                    &raw const exam_pos,
                                ),
                                rt::literal(b" (\0"),
                            ),
                            {
                                print_to_string::<u16>(t.p(), unmatched_it.deref());
                                t.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::<*const u16, u16>::describe_negation_to(
                    VectorU16MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const u16, u16>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    VectorStringAllocator::index(explanations, exam_pos),
                    MatchResultListener::stream(listener),
                );
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != Self::count(this) {
                let s = VectorStringAllocator::index(explanations, i) as *const basic_string<i8>;
                if !<basic_string<i8>>::empty(s) {
                    if reason_printed {
                        MatchResultListener::shl_i8::<7>(listener, rt::literal(b",\nand \0"));
                    }
                    MatchResultListener::shl_string(
                        MatchResultListener::shl_i8::<11>(
                            MatchResultListener::shl::<usize>(
                                MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                &raw const i,
                            ),
                            rt::literal(b" matches, \0"),
                        ),
                        s,
                    );
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

impl ElementsAreMatcherImplU32Array {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_U32_ARRAY_VTABLE.0.0.slots as *const rt::Table;
        VectorU32MatcherAllocator::destroy_17(&raw mut (*this).matchers);
        MatcherInterfaceVtable::<*const [u32; 4]>::destroy(this as *mut MatcherInterfaceVtable<*const [u32; 4]>);
    }

    #[inline]
    pub unsafe fn construct_u32_array(this: *mut Self, mut first: WrapIterU32MatcherPtr, last: WrapIterU32MatcherPtr) {
        *(this as *mut MatcherInterfaceVtable<*const [u32; 4]>) = MatcherInterfaceVtable::<*const [u32; 4]>::new();
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_U32_ARRAY_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorU32MatcherAllocator::new();
        while !eq_wrap_iter::<Matcher<*const u32, u32>>(first, last) {
            {
                rt::temp!(t, Matcher<*const u32, u32>);
                matcher_cast::<
                    Matcher<*const u32, u32>,
                    *const Matcher<*const u32, u32>,
                    MatcherCastImplU32Matcher,
                    false,
                    0,
                    (),
                    (),
                >(t.p(), WrapIterU32MatcherPtr::post_inc(&raw mut first, 0).deref());
                VectorU32MatcherAllocator::push_back_move_matcher_move(&raw mut (*this).matchers, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"is empty".as_ptr());
        } else if Self::count(this) == 1 {
            print_str(os, c"has 1 element that ".as_ptr());
            MatcherBase::<*const u32, u32>::describe_to(
                VectorU32MatcherAllocator::index_const(&raw const (*this).matchers, 0)
                    as *const MatcherBase<*const u32, u32>,
                os,
            );
        } else {
            {
                rt::temp!(t, Message);
                print_str(
                    print_message(print_str(os, c"has ".as_ptr()), {
                        Self::elements(t.p(), Self::count(this));
                        t.live()
                    }),
                    c" where\n".as_ptr(),
                );
            }
            let mut i: usize = 0;
            while i != Self::count(this) {
                print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
                MatcherBase::<*const u32, u32>::describe_to(
                    VectorU32MatcherAllocator::index_const(&raw const (*this).matchers, i)
                        as *const MatcherBase<*const u32, u32>,
                    os,
                );
                if i.wrapping_add(1) < Self::count(this) {
                    print_str(os, c",\n".as_ptr());
                }
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"isn't empty".as_ptr());
            return;
        }
        {
            rt::temp!(t, Message);
            print_str(
                print_message(print_str(os, c"doesn't have ".as_ptr()), {
                    Self::elements(t.p(), Self::count(this));
                    t.live()
                }),
                c", or\n".as_ptr(),
            );
        }
        let mut i: usize = 0;
        while i != Self::count(this) {
            print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
            MatcherBase::<*const u32, u32>::describe_negation_to(
                VectorU32MatcherAllocator::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*const u32, u32>,
                os,
            );
            if i.wrapping_add(1) < Self::count(this) {
                print_str(os, c", or\n".as_ptr());
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const [u32; 4],
        listener: *mut MatchResultListener,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::object!(explanations = VectorStringAllocator::construct(Self::count(this)));
        let mut stl_container = rt::room!(NativeArray);
        StlContainerView::const_reference(&raw mut stl_container, container);
        let _stl_container = rt::guard(&raw mut stl_container);
        let mut it = NativeArray::begin(&raw const stl_container);
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while it != NativeArray::end(&raw const stl_container) && exam_pos != Self::count(this) {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::<*const u32, u32>::match_and_explain(
                    VectorU32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const u32, u32>,
                    it,
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    <basic_string<i8>>::assign_move(VectorStringAllocator::index(explanations, exam_pos), a);
                }
            } else {
                match_ = MatcherBase::<*const u32, u32>::matches(
                    VectorU32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const u32, u32>,
                    it,
                );
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            it = it.add(1);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while it != NativeArray::end(&raw const stl_container) {
            actual_count = actual_count.wrapping_add(1);
            it = it.add(1);
        }
        if actual_count != Self::count(this) {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                {
                    rt::temp!(t, Message);
                    MatchResultListener::shl_3::<Message>(
                        MatchResultListener::shl_i8::<11>(listener, rt::literal(b"which has \0")),
                        {
                            Self::elements(t.p(), actual_count);
                            t.live()
                        },
                    );
                }
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let mut unmatched_it = NativeArray::begin(&raw const stl_container);
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    unmatched_it = unmatched_it.add(1);
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    rt::temp!(t, basic_string<i8>);
                    MatchResultListener::shl_i8::<3>(
                        MatchResultListener::shl_string(
                            MatchResultListener::shl_i8::<3>(
                                MatchResultListener::shl::<usize>(
                                    MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                    &raw const exam_pos,
                                ),
                                rt::literal(b" (\0"),
                            ),
                            {
                                print_to_string::<u32>(t.p(), unmatched_it);
                                t.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::<*const u32, u32>::describe_negation_to(
                    VectorU32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const u32, u32>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    VectorStringAllocator::index(explanations, exam_pos),
                    MatchResultListener::stream(listener),
                );
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != Self::count(this) {
                let s = VectorStringAllocator::index(explanations, i) as *const basic_string<i8>;
                if !<basic_string<i8>>::empty(s) {
                    if reason_printed {
                        MatchResultListener::shl_i8::<7>(listener, rt::literal(b",\nand \0"));
                    }
                    MatchResultListener::shl_string(
                        MatchResultListener::shl_i8::<11>(
                            MatchResultListener::shl::<usize>(
                                MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                &raw const i,
                            ),
                            rt::literal(b" matches, \0"),
                        ),
                        s,
                    );
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

impl ElementsAreMatcherImpl<*const ConstVector<i32>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        VectorI32MatcherAllocator::destroy_17(&raw mut (*this).matchers);
        MatcherInterfaceVtable::<*const ConstVector<i32>>::destroy(
            this as *mut MatcherInterfaceVtable<*const ConstVector<i32>>,
        );
    }

    #[inline]
    pub unsafe fn construct_i32_vector_i32_ptr_wrap_iter(
        this: *mut Self,
        mut first: __wrap_iter<*const i32>,
        last: __wrap_iter<*const i32>,
    ) {
        *(this as *mut MatcherInterfaceVtable<*const ConstVector<i32>>) =
            MatcherInterfaceVtable::<*const ConstVector<i32>>::new();
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorI32MatcherAllocator::new();
        while !eq_wrap_iter_wrap_iter::<i32>(first, last) {
            {
                rt::temp!(t, Matcher<*const i32, i32>);
                matcher_cast::<Matcher<*const i32, i32>, i32, MatcherCastImpl<*const i32, i32>, true, 0, (), ()>(
                    t.p(),
                    *__wrap_iter::<*const i32>::post_inc(&raw mut first, 0).deref(),
                );
                VectorI32MatcherAllocator::push_back_move_matcher_move(&raw mut (*this).matchers, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn construct_i32_vector_i32_matcher_ptr_wrap_iter(
        this: *mut Self,
        mut first: WrapIterI32MatcherPtr_2,
        last: WrapIterI32MatcherPtr_2,
    ) {
        *(this as *mut MatcherInterfaceVtable<*const ConstVector<i32>>) =
            MatcherInterfaceVtable::<*const ConstVector<i32>>::new();
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorI32MatcherAllocator::new();
        while !eq_wrap_iter::<Matcher<*const i32, i32>>(first, last) {
            {
                rt::temp!(t, Matcher<*const i32, i32>);
                matcher_cast::<
                    Matcher<*const i32, i32>,
                    *const Matcher<*const i32, i32>,
                    MatcherCastImplI32Matcher,
                    false,
                    0,
                    (),
                    (),
                >(t.p(), WrapIterI32MatcherPtr_2::post_inc(&raw mut first, 0).deref());
                VectorI32MatcherAllocator::push_back_move_matcher_move(&raw mut (*this).matchers, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"is empty".as_ptr());
        } else if Self::count(this) == 1 {
            print_str(os, c"has 1 element that ".as_ptr());
            MatcherBase::<*const i32, i32>::describe_to(
                VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, 0)
                    as *const MatcherBase<*const i32, i32>,
                os,
            );
        } else {
            {
                rt::temp!(t, Message);
                print_str(
                    print_message(print_str(os, c"has ".as_ptr()), {
                        Self::elements(t.p(), Self::count(this));
                        t.live()
                    }),
                    c" where\n".as_ptr(),
                );
            }
            let mut i: usize = 0;
            while i != Self::count(this) {
                print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
                MatcherBase::<*const i32, i32>::describe_to(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, i)
                        as *const MatcherBase<*const i32, i32>,
                    os,
                );
                if i.wrapping_add(1) < Self::count(this) {
                    print_str(os, c",\n".as_ptr());
                }
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"isn't empty".as_ptr());
            return;
        }
        {
            rt::temp!(t, Message);
            print_str(
                print_message(print_str(os, c"doesn't have ".as_ptr()), {
                    Self::elements(t.p(), Self::count(this));
                    t.live()
                }),
                c", or\n".as_ptr(),
            );
        }
        let mut i: usize = 0;
        while i != Self::count(this) {
            print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
            MatcherBase::<*const i32, i32>::describe_negation_to(
                VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*const i32, i32>,
                os,
            );
            if i.wrapping_add(1) < Self::count(this) {
                print_str(os, c", or\n".as_ptr());
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const ConstVector<i32>,
        listener: *mut MatchResultListener,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::object!(explanations = VectorStringAllocator::construct(Self::count(this)));
        let stl_container = container;
        let mut it = (*stl_container).begin();
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while it != (*stl_container).end() && exam_pos != Self::count(this) {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::<*const i32, i32>::match_and_explain(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    it,
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    <basic_string<i8>>::assign_move(VectorStringAllocator::index(explanations, exam_pos), a);
                }
            } else {
                match_ = MatcherBase::<*const i32, i32>::matches(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    it,
                );
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            it = it.add(1);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while it != (*stl_container).end() {
            actual_count = actual_count.wrapping_add(1);
            it = it.add(1);
        }
        if actual_count != Self::count(this) {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                {
                    rt::temp!(t, Message);
                    MatchResultListener::shl_3::<Message>(
                        MatchResultListener::shl_i8::<11>(listener, rt::literal(b"which has \0")),
                        {
                            Self::elements(t.p(), actual_count);
                            t.live()
                        },
                    );
                }
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let mut unmatched_it = (*stl_container).begin();
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    unmatched_it = unmatched_it.add(1);
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    rt::temp!(t, basic_string<i8>);
                    MatchResultListener::shl_i8::<3>(
                        MatchResultListener::shl_string(
                            MatchResultListener::shl_i8::<3>(
                                MatchResultListener::shl::<usize>(
                                    MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                    &raw const exam_pos,
                                ),
                                rt::literal(b" (\0"),
                            ),
                            {
                                print_to_string::<i32>(t.p(), unmatched_it);
                                t.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::<*const i32, i32>::describe_negation_to(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    VectorStringAllocator::index(explanations, exam_pos),
                    MatchResultListener::stream(listener),
                );
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != Self::count(this) {
                let s = VectorStringAllocator::index(explanations, i) as *const basic_string<i8>;
                if !<basic_string<i8>>::empty(s) {
                    if reason_printed {
                        MatchResultListener::shl_i8::<7>(listener, rt::literal(b",\nand \0"));
                    }
                    MatchResultListener::shl_string(
                        MatchResultListener::shl_i8::<11>(
                            MatchResultListener::shl::<usize>(
                                MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                &raw const i,
                            ),
                            rt::literal(b" matches, \0"),
                        ),
                        s,
                    );
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

impl ElementsAreMatcherImpl<*const Vector<i32>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_2_VTABLE.0.0.slots as *const rt::Table;
        VectorI32MatcherAllocator::destroy_17(&raw mut (*this).matchers);
        MatcherInterfaceVtable::<*const Vector<i32>>::destroy(this as *mut MatcherInterfaceVtable<*const Vector<i32>>);
    }

    #[inline]
    pub unsafe fn construct_i32_vector_i32_matcher_ptr_wrap_iter(
        this: *mut Self,
        mut first: WrapIterI32MatcherPtr_2,
        last: WrapIterI32MatcherPtr_2,
    ) {
        *(this as *mut MatcherInterfaceVtable<*const Vector<i32>>) =
            MatcherInterfaceVtable::<*const Vector<i32>>::new();
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_2_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorI32MatcherAllocator::new();
        while !eq_wrap_iter::<Matcher<*const i32, i32>>(first, last) {
            {
                rt::temp!(t, Matcher<*const i32, i32>);
                matcher_cast::<
                    Matcher<*const i32, i32>,
                    *const Matcher<*const i32, i32>,
                    MatcherCastImplI32Matcher,
                    false,
                    0,
                    (),
                    (),
                >(t.p(), WrapIterI32MatcherPtr_2::post_inc(&raw mut first, 0).deref());
                VectorI32MatcherAllocator::push_back_move_matcher_move(&raw mut (*this).matchers, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"is empty".as_ptr());
        } else if Self::count(this) == 1 {
            print_str(os, c"has 1 element that ".as_ptr());
            MatcherBase::<*const i32, i32>::describe_to(
                VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, 0)
                    as *const MatcherBase<*const i32, i32>,
                os,
            );
        } else {
            {
                rt::temp!(t, Message);
                print_str(
                    print_message(print_str(os, c"has ".as_ptr()), {
                        Self::elements(t.p(), Self::count(this));
                        t.live()
                    }),
                    c" where\n".as_ptr(),
                );
            }
            let mut i: usize = 0;
            while i != Self::count(this) {
                print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
                MatcherBase::<*const i32, i32>::describe_to(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, i)
                        as *const MatcherBase<*const i32, i32>,
                    os,
                );
                if i.wrapping_add(1) < Self::count(this) {
                    print_str(os, c",\n".as_ptr());
                }
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"isn't empty".as_ptr());
            return;
        }
        {
            rt::temp!(t, Message);
            print_str(
                print_message(print_str(os, c"doesn't have ".as_ptr()), {
                    Self::elements(t.p(), Self::count(this));
                    t.live()
                }),
                c", or\n".as_ptr(),
            );
        }
        let mut i: usize = 0;
        while i != Self::count(this) {
            print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
            MatcherBase::<*const i32, i32>::describe_negation_to(
                VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*const i32, i32>,
                os,
            );
            if i.wrapping_add(1) < Self::count(this) {
                print_str(os, c", or\n".as_ptr());
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const Vector<i32>,
        listener: *mut MatchResultListener,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::object!(explanations = VectorStringAllocator::construct(Self::count(this)));
        let stl_container = container;
        let mut it = (*stl_container).begin();
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while it != (*stl_container).end() && exam_pos != Self::count(this) {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::<*const i32, i32>::match_and_explain(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    it,
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    <basic_string<i8>>::assign_move(VectorStringAllocator::index(explanations, exam_pos), a);
                }
            } else {
                match_ = MatcherBase::<*const i32, i32>::matches(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    it,
                );
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            it = it.add(1);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while it != (*stl_container).end() {
            actual_count = actual_count.wrapping_add(1);
            it = it.add(1);
        }
        if actual_count != Self::count(this) {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                {
                    rt::temp!(t, Message);
                    MatchResultListener::shl_3::<Message>(
                        MatchResultListener::shl_i8::<11>(listener, rt::literal(b"which has \0")),
                        {
                            Self::elements(t.p(), actual_count);
                            t.live()
                        },
                    );
                }
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let mut unmatched_it = (*stl_container).begin();
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    unmatched_it = unmatched_it.add(1);
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    rt::temp!(t, basic_string<i8>);
                    MatchResultListener::shl_i8::<3>(
                        MatchResultListener::shl_string(
                            MatchResultListener::shl_i8::<3>(
                                MatchResultListener::shl::<usize>(
                                    MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                    &raw const exam_pos,
                                ),
                                rt::literal(b" (\0"),
                            ),
                            {
                                print_to_string::<i32>(t.p(), unmatched_it);
                                t.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::<*const i32, i32>::describe_negation_to(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    VectorStringAllocator::index(explanations, exam_pos),
                    MatchResultListener::stream(listener),
                );
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != Self::count(this) {
                let s = VectorStringAllocator::index(explanations, i) as *const basic_string<i8>;
                if !<basic_string<i8>>::empty(s) {
                    if reason_printed {
                        MatchResultListener::shl_i8::<7>(listener, rt::literal(b",\nand \0"));
                    }
                    MatchResultListener::shl_string(
                        MatchResultListener::shl_i8::<11>(
                            MatchResultListener::shl::<usize>(
                                MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                &raw const i,
                            ),
                            rt::literal(b" matches, \0"),
                        ),
                        s,
                    );
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

impl ElementsAreMatcherImplBasicBlockPtrZoneVector {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr =
            &raw const ELEMENTS_ARE_MATCHER_IMPL_BASIC_BLOCK_PTR_ZONE_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        VectorBasicBlockPtrMatcherAllocator::destroy_17(&raw mut (*this).matchers);
        MatcherInterfaceVtable::<*const ZoneVector<*mut BasicBlock>>::destroy(
            this as *mut MatcherInterfaceVtable<*const ZoneVector<*mut BasicBlock>>,
        );
    }

    #[inline]
    pub unsafe fn construct_basic_block_ptr_zone_vector(
        this: *mut Self,
        mut first: WrapIterBasicBlock,
        last: WrapIterBasicBlock,
    ) {
        *(this as *mut MatcherInterfaceVtable<*const ZoneVector<*mut BasicBlock>>) =
            MatcherInterfaceVtable::<*const ZoneVector<*mut BasicBlock>>::new();
        (*this).base.base.vptr =
            &raw const ELEMENTS_ARE_MATCHER_IMPL_BASIC_BLOCK_PTR_ZONE_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorBasicBlockPtrMatcherAllocator::new();
        while !eq_wrap_iter::<Matcher<*const *mut BasicBlock, *mut BasicBlock>>(first, last) {
            {
                rt::temp!(t, Matcher<*const *mut BasicBlock, *mut BasicBlock>);
                matcher_cast::<
                    Matcher<*const *mut BasicBlock, *mut BasicBlock>,
                    *const Matcher<*const *mut BasicBlock, *mut BasicBlock>,
                    MatcherCastImplBasicBlockPtrMatcher,
                    false,
                    0,
                    (),
                    (),
                >(t.p(), WrapIterBasicBlock::post_inc(&raw mut first, 0).deref());
                VectorBasicBlockPtrMatcherAllocator::push_back_move_matcher_move(&raw mut (*this).matchers, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"is empty".as_ptr());
        } else if Self::count(this) == 1 {
            print_str(os, c"has 1 element that ".as_ptr());
            MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::describe_to(
                VectorBasicBlockPtrMatcherAllocator::index_const(&raw const (*this).matchers, 0)
                    as *const MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
                os,
            );
        } else {
            {
                rt::temp!(t, Message);
                print_str(
                    print_message(print_str(os, c"has ".as_ptr()), {
                        Self::elements(t.p(), Self::count(this));
                        t.live()
                    }),
                    c" where\n".as_ptr(),
                );
            }
            let mut i: usize = 0;
            while i != Self::count(this) {
                print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
                MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::describe_to(
                    VectorBasicBlockPtrMatcherAllocator::index_const(&raw const (*this).matchers, i)
                        as *const MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
                    os,
                );
                if i.wrapping_add(1) < Self::count(this) {
                    print_str(os, c",\n".as_ptr());
                }
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"isn't empty".as_ptr());
            return;
        }
        {
            rt::temp!(t, Message);
            print_str(
                print_message(print_str(os, c"doesn't have ".as_ptr()), {
                    Self::elements(t.p(), Self::count(this));
                    t.live()
                }),
                c", or\n".as_ptr(),
            );
        }
        let mut i: usize = 0;
        while i != Self::count(this) {
            print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
            MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::describe_negation_to(
                VectorBasicBlockPtrMatcherAllocator::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
                os,
            );
            if i.wrapping_add(1) < Self::count(this) {
                print_str(os, c", or\n".as_ptr());
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const ZoneVector<*mut BasicBlock>,
        listener: *mut MatchResultListener,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::object!(explanations = VectorStringAllocator::construct(Self::count(this)));
        let stl_container = container;
        let mut it = ZoneVector::<*mut BasicBlock>::begin_const(stl_container);
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while it != ZoneVector::<*mut BasicBlock>::end_const(stl_container) && exam_pos != Self::count(this) {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::match_and_explain(
                    VectorBasicBlockPtrMatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
                    it,
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    <basic_string<i8>>::assign_move(VectorStringAllocator::index(explanations, exam_pos), a);
                }
            } else {
                match_ = MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::matches(
                    VectorBasicBlockPtrMatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
                    it,
                );
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            it = it.add(1);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while it != ZoneVector::<*mut BasicBlock>::end_const(stl_container) {
            actual_count = actual_count.wrapping_add(1);
            it = it.add(1);
        }
        if actual_count != Self::count(this) {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                {
                    rt::temp!(t, Message);
                    MatchResultListener::shl_3::<Message>(
                        MatchResultListener::shl_i8::<11>(listener, rt::literal(b"which has \0")),
                        {
                            Self::elements(t.p(), actual_count);
                            t.live()
                        },
                    );
                }
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let mut unmatched_it = ZoneVector::<*mut BasicBlock>::begin_const(stl_container);
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    unmatched_it = unmatched_it.add(1);
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    rt::temp!(t, basic_string<i8>);
                    MatchResultListener::shl_i8::<3>(
                        MatchResultListener::shl_string(
                            MatchResultListener::shl_i8::<3>(
                                MatchResultListener::shl::<usize>(
                                    MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                    &raw const exam_pos,
                                ),
                                rt::literal(b" (\0"),
                            ),
                            {
                                print_to_string_ptr::<*mut BasicBlock, BasicBlock>(t.p(), unmatched_it);
                                t.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::<*const *mut BasicBlock, *mut BasicBlock>::describe_negation_to(
                    VectorBasicBlockPtrMatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const *mut BasicBlock, *mut BasicBlock>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    VectorStringAllocator::index(explanations, exam_pos),
                    MatchResultListener::stream(listener),
                );
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != Self::count(this) {
                let s = VectorStringAllocator::index(explanations, i) as *const basic_string<i8>;
                if !<basic_string<i8>>::empty(s) {
                    if reason_printed {
                        MatchResultListener::shl_i8::<7>(listener, rt::literal(b",\nand \0"));
                    }
                    MatchResultListener::shl_string(
                        MatchResultListener::shl_i8::<11>(
                            MatchResultListener::shl::<usize>(
                                MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                &raw const i,
                            ),
                            rt::literal(b" matches, \0"),
                        ),
                        s,
                    );
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

impl ElementsAreMatcherImplBasicBlock {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_BASIC_BLOCK_VTABLE.0.0.slots as *const rt::Table;
        VectorNodePtrMatcherAllocator_2::destroy_17(&raw mut (*this).matchers);
        MatcherInterfaceVtable::<*const BasicBlock>::destroy(this as *mut MatcherInterfaceVtable<*const BasicBlock>);
    }

    #[inline]
    pub unsafe fn construct_basic_block(this: *mut Self, mut first: WrapIterNode_2, last: WrapIterNode_2) {
        *(this as *mut MatcherInterfaceVtable<*const BasicBlock>) = MatcherInterfaceVtable::<*const BasicBlock>::new();
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_BASIC_BLOCK_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorNodePtrMatcherAllocator_2::new();
        while !eq_wrap_iter::<Matcher<*const *mut Node, *mut Node>>(first, last) {
            {
                rt::temp!(t, Matcher<*const *mut Node, *mut Node>);
                matcher_cast::<
                    Matcher<*const *mut Node, *mut Node>,
                    *const Matcher<*const *mut Node, *mut Node>,
                    MatcherCastImplNodePtrMatcherNode_3,
                    false,
                    0,
                    (),
                    (),
                >(t.p(), WrapIterNode_2::post_inc(&raw mut first, 0).deref());
                VectorNodePtrMatcherAllocator_2::push_back_move_matcher_move(&raw mut (*this).matchers, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"is empty".as_ptr());
        } else if Self::count(this) == 1 {
            print_str(os, c"has 1 element that ".as_ptr());
            MatcherBase::<*const *mut Node, *mut Node>::describe_to(
                VectorNodePtrMatcherAllocator_2::index_const(&raw const (*this).matchers, 0)
                    as *const MatcherBase<*const *mut Node, *mut Node>,
                os,
            );
        } else {
            {
                rt::temp!(t, Message);
                print_str(
                    print_message(print_str(os, c"has ".as_ptr()), {
                        Self::elements(t.p(), Self::count(this));
                        t.live()
                    }),
                    c" where\n".as_ptr(),
                );
            }
            let mut i: usize = 0;
            while i != Self::count(this) {
                print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
                MatcherBase::<*const *mut Node, *mut Node>::describe_to(
                    VectorNodePtrMatcherAllocator_2::index_const(&raw const (*this).matchers, i)
                        as *const MatcherBase<*const *mut Node, *mut Node>,
                    os,
                );
                if i.wrapping_add(1) < Self::count(this) {
                    print_str(os, c",\n".as_ptr());
                }
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"isn't empty".as_ptr());
            return;
        }
        {
            rt::temp!(t, Message);
            print_str(
                print_message(print_str(os, c"doesn't have ".as_ptr()), {
                    Self::elements(t.p(), Self::count(this));
                    t.live()
                }),
                c", or\n".as_ptr(),
            );
        }
        let mut i: usize = 0;
        while i != Self::count(this) {
            print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
            MatcherBase::<*const *mut Node, *mut Node>::describe_negation_to(
                VectorNodePtrMatcherAllocator_2::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*const *mut Node, *mut Node>,
                os,
            );
            if i.wrapping_add(1) < Self::count(this) {
                print_str(os, c", or\n".as_ptr());
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const BasicBlock,
        listener: *mut MatchResultListener,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::object!(explanations = VectorStringAllocator::construct(Self::count(this)));
        let stl_container = container;
        let mut it = BasicBlock::begin_const(stl_container);
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while it != BasicBlock::end_const(stl_container) && exam_pos != Self::count(this) {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::<*const *mut Node, *mut Node>::match_and_explain(
                    VectorNodePtrMatcherAllocator_2::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const *mut Node, *mut Node>,
                    it,
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    <basic_string<i8>>::assign_move(VectorStringAllocator::index(explanations, exam_pos), a);
                }
            } else {
                match_ = MatcherBase::<*const *mut Node, *mut Node>::matches(
                    VectorNodePtrMatcherAllocator_2::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const *mut Node, *mut Node>,
                    it,
                );
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            it = it.add(1);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while it != BasicBlock::end_const(stl_container) {
            actual_count = actual_count.wrapping_add(1);
            it = it.add(1);
        }
        if actual_count != Self::count(this) {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                {
                    rt::temp!(t, Message);
                    MatchResultListener::shl_3::<Message>(
                        MatchResultListener::shl_i8::<11>(listener, rt::literal(b"which has \0")),
                        {
                            Self::elements(t.p(), actual_count);
                            t.live()
                        },
                    );
                }
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let mut unmatched_it = BasicBlock::begin_const(stl_container);
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    unmatched_it = unmatched_it.add(1);
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    rt::temp!(t, basic_string<i8>);
                    MatchResultListener::shl_i8::<3>(
                        MatchResultListener::shl_string(
                            MatchResultListener::shl_i8::<3>(
                                MatchResultListener::shl::<usize>(
                                    MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                    &raw const exam_pos,
                                ),
                                rt::literal(b" (\0"),
                            ),
                            {
                                print_to_string_ptr::<*mut Node, Node>(t.p(), unmatched_it);
                                t.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::<*const *mut Node, *mut Node>::describe_negation_to(
                    VectorNodePtrMatcherAllocator_2::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const *mut Node, *mut Node>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    VectorStringAllocator::index(explanations, exam_pos),
                    MatchResultListener::stream(listener),
                );
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != Self::count(this) {
                let s = VectorStringAllocator::index(explanations, i) as *const basic_string<i8>;
                if !<basic_string<i8>>::empty(s) {
                    if reason_printed {
                        MatchResultListener::shl_i8::<7>(listener, rt::literal(b",\nand \0"));
                    }
                    MatchResultListener::shl_string(
                        MatchResultListener::shl_i8::<11>(
                            MatchResultListener::shl::<usize>(
                                MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                &raw const i,
                            ),
                            rt::literal(b" matches, \0"),
                        ),
                        s,
                    );
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

impl ElementsAreMatcherImplNodeInputs {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_NODE_INPUTS_VTABLE.0.0.slots as *const rt::Table;
        VectorNodePtrMatcherAllocator_2::destroy_17(&raw mut (*this).matchers);
        MatcherInterfaceVtable::<*const NodeInputs>::destroy(this as *mut MatcherInterfaceVtable<*const NodeInputs>);
    }

    #[inline]
    pub unsafe fn construct_node_inputs_node_ptr_matcher_ptr_wrap_iter(
        this: *mut Self,
        mut first: WrapIterNode_2,
        last: WrapIterNode_2,
    ) {
        *(this as *mut MatcherInterfaceVtable<*const NodeInputs>) = MatcherInterfaceVtable::<*const NodeInputs>::new();
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_NODE_INPUTS_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorNodePtrMatcherAllocator_2::new();
        while !eq_wrap_iter::<Matcher<*const *mut Node, *mut Node>>(first, last) {
            {
                rt::temp!(t, Matcher<*const *mut Node, *mut Node>);
                matcher_cast::<
                    Matcher<*const *mut Node, *mut Node>,
                    *const Matcher<*const *mut Node, *mut Node>,
                    MatcherCastImplNodePtrMatcherNode_3,
                    false,
                    0,
                    (),
                    (),
                >(t.p(), WrapIterNode_2::post_inc(&raw mut first, 0).deref());
                VectorNodePtrMatcherAllocator_2::push_back_move_matcher_move(&raw mut (*this).matchers, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn construct_node_inputs_node_ptr_ptr_wrap_iter(
        this: *mut Self,
        mut first: __wrap_iter<*const *mut Node>,
        last: __wrap_iter<*const *mut Node>,
    ) {
        *(this as *mut MatcherInterfaceVtable<*const NodeInputs>) = MatcherInterfaceVtable::<*const NodeInputs>::new();
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_NODE_INPUTS_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorNodePtrMatcherAllocator_2::new();
        while !eq_wrap_iter_wrap_iter::<*mut Node>(first, last) {
            {
                rt::temp!(t, Matcher<*const *mut Node, *mut Node>);
                matcher_cast::<
                    Matcher<*const *mut Node, *mut Node>,
                    *mut Node,
                    MatcherCastImpl<*const *mut Node, *mut Node>,
                    true,
                    0,
                    (),
                    (),
                >(t.p(), *__wrap_iter::<*const *mut Node>::post_inc(&raw mut first, 0).deref());
                VectorNodePtrMatcherAllocator_2::push_back_move_matcher_move(&raw mut (*this).matchers, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"is empty".as_ptr());
        } else if Self::count(this) == 1 {
            print_str(os, c"has 1 element that ".as_ptr());
            MatcherBase::<*const *mut Node, *mut Node>::describe_to(
                VectorNodePtrMatcherAllocator_2::index_const(&raw const (*this).matchers, 0)
                    as *const MatcherBase<*const *mut Node, *mut Node>,
                os,
            );
        } else {
            {
                rt::temp!(t, Message);
                print_str(
                    print_message(print_str(os, c"has ".as_ptr()), {
                        Self::elements(t.p(), Self::count(this));
                        t.live()
                    }),
                    c" where\n".as_ptr(),
                );
            }
            let mut i: usize = 0;
            while i != Self::count(this) {
                print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
                MatcherBase::<*const *mut Node, *mut Node>::describe_to(
                    VectorNodePtrMatcherAllocator_2::index_const(&raw const (*this).matchers, i)
                        as *const MatcherBase<*const *mut Node, *mut Node>,
                    os,
                );
                if i.wrapping_add(1) < Self::count(this) {
                    print_str(os, c",\n".as_ptr());
                }
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"isn't empty".as_ptr());
            return;
        }
        {
            rt::temp!(t, Message);
            print_str(
                print_message(print_str(os, c"doesn't have ".as_ptr()), {
                    Self::elements(t.p(), Self::count(this));
                    t.live()
                }),
                c", or\n".as_ptr(),
            );
        }
        let mut i: usize = 0;
        while i != Self::count(this) {
            print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
            MatcherBase::<*const *mut Node, *mut Node>::describe_negation_to(
                VectorNodePtrMatcherAllocator_2::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*const *mut Node, *mut Node>,
                os,
            );
            if i.wrapping_add(1) < Self::count(this) {
                print_str(os, c", or\n".as_ptr());
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const NodeInputs,
        listener: *mut MatchResultListener,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::object!(explanations = VectorStringAllocator::construct(Self::count(this)));
        let stl_container = container;
        let mut it = (*stl_container).begin();
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while it.ne((*stl_container).end()) && exam_pos != Self::count(this) {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::<*const *mut Node, *mut Node>::match_and_explain(
                    VectorNodePtrMatcherAllocator_2::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const *mut Node, *mut Node>,
                    &it.deref(),
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    <basic_string<i8>>::assign_move(VectorStringAllocator::index(explanations, exam_pos), a);
                }
            } else {
                match_ = MatcherBase::<*const *mut Node, *mut Node>::matches(
                    VectorNodePtrMatcherAllocator_2::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const *mut Node, *mut Node>,
                    &it.deref(),
                );
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            InputsConstIterator::inc(&raw mut it);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while it.ne((*stl_container).end()) {
            actual_count = actual_count.wrapping_add(1);
            InputsConstIterator::inc(&raw mut it);
        }
        if actual_count != Self::count(this) {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                {
                    rt::temp!(t, Message);
                    MatchResultListener::shl_3::<Message>(
                        MatchResultListener::shl_i8::<11>(listener, rt::literal(b"which has \0")),
                        {
                            Self::elements(t.p(), actual_count);
                            t.live()
                        },
                    );
                }
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let mut unmatched_it = (*stl_container).begin();
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    InputsConstIterator::inc(&raw mut unmatched_it);
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    let mut t = rt::room!(*mut Node);
                    rt::temp!(t_2, basic_string<i8>);
                    MatchResultListener::shl_i8::<3>(
                        MatchResultListener::shl_string(
                            MatchResultListener::shl_i8::<3>(
                                MatchResultListener::shl::<usize>(
                                    MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                    &raw const exam_pos,
                                ),
                                rt::literal(b" (\0"),
                            ),
                            {
                                print_to_string_ptr::<*mut Node, Node>(t_2.p(), {
                                    t = unmatched_it.deref();
                                    &raw const t
                                });
                                t_2.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::<*const *mut Node, *mut Node>::describe_negation_to(
                    VectorNodePtrMatcherAllocator_2::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const *mut Node, *mut Node>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    VectorStringAllocator::index(explanations, exam_pos),
                    MatchResultListener::stream(listener),
                );
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != Self::count(this) {
                let s = VectorStringAllocator::index(explanations, i) as *const basic_string<i8>;
                if !<basic_string<i8>>::empty(s) {
                    if reason_printed {
                        MatchResultListener::shl_i8::<7>(listener, rt::literal(b",\nand \0"));
                    }
                    MatchResultListener::shl_string(
                        MatchResultListener::shl_i8::<11>(
                            MatchResultListener::shl::<usize>(
                                MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                &raw const i,
                            ),
                            rt::literal(b" matches, \0"),
                        ),
                        s,
                    );
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

impl ElementsAreMatcherImplNodeUses {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_NODE_USES_VTABLE.0.0.slots as *const rt::Table;
        VectorNodePtrMatcherAllocator_2::destroy_17(&raw mut (*this).matchers);
        MatcherInterfaceVtable::<*const NodeUses>::destroy(this as *mut MatcherInterfaceVtable<*const NodeUses>);
    }

    #[inline]
    pub unsafe fn construct_node_uses(this: *mut Self, mut first: WrapIterNode_2, last: WrapIterNode_2) {
        *(this as *mut MatcherInterfaceVtable<*const NodeUses>) = MatcherInterfaceVtable::<*const NodeUses>::new();
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_NODE_USES_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorNodePtrMatcherAllocator_2::new();
        while !eq_wrap_iter::<Matcher<*const *mut Node, *mut Node>>(first, last) {
            {
                rt::temp!(t, Matcher<*const *mut Node, *mut Node>);
                matcher_cast::<
                    Matcher<*const *mut Node, *mut Node>,
                    *const Matcher<*const *mut Node, *mut Node>,
                    MatcherCastImplNodePtrMatcherNode_3,
                    false,
                    0,
                    (),
                    (),
                >(t.p(), WrapIterNode_2::post_inc(&raw mut first, 0).deref());
                VectorNodePtrMatcherAllocator_2::push_back_move_matcher_move(&raw mut (*this).matchers, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"is empty".as_ptr());
        } else if Self::count(this) == 1 {
            print_str(os, c"has 1 element that ".as_ptr());
            MatcherBase::<*const *mut Node, *mut Node>::describe_to(
                VectorNodePtrMatcherAllocator_2::index_const(&raw const (*this).matchers, 0)
                    as *const MatcherBase<*const *mut Node, *mut Node>,
                os,
            );
        } else {
            {
                rt::temp!(t, Message);
                print_str(
                    print_message(print_str(os, c"has ".as_ptr()), {
                        Self::elements(t.p(), Self::count(this));
                        t.live()
                    }),
                    c" where\n".as_ptr(),
                );
            }
            let mut i: usize = 0;
            while i != Self::count(this) {
                print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
                MatcherBase::<*const *mut Node, *mut Node>::describe_to(
                    VectorNodePtrMatcherAllocator_2::index_const(&raw const (*this).matchers, i)
                        as *const MatcherBase<*const *mut Node, *mut Node>,
                    os,
                );
                if i.wrapping_add(1) < Self::count(this) {
                    print_str(os, c",\n".as_ptr());
                }
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"isn't empty".as_ptr());
            return;
        }
        {
            rt::temp!(t, Message);
            print_str(
                print_message(print_str(os, c"doesn't have ".as_ptr()), {
                    Self::elements(t.p(), Self::count(this));
                    t.live()
                }),
                c", or\n".as_ptr(),
            );
        }
        let mut i: usize = 0;
        while i != Self::count(this) {
            print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
            MatcherBase::<*const *mut Node, *mut Node>::describe_negation_to(
                VectorNodePtrMatcherAllocator_2::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*const *mut Node, *mut Node>,
                os,
            );
            if i.wrapping_add(1) < Self::count(this) {
                print_str(os, c", or\n".as_ptr());
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const NodeUses,
        listener: *mut MatchResultListener,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::object!(explanations = VectorStringAllocator::construct(Self::count(this)));
        let stl_container = container;
        let mut it = (*stl_container).begin();
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while it.ne((*stl_container).end()) && exam_pos != Self::count(this) {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::<*const *mut Node, *mut Node>::match_and_explain(
                    VectorNodePtrMatcherAllocator_2::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const *mut Node, *mut Node>,
                    &it.deref(),
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    <basic_string<i8>>::assign_move(VectorStringAllocator::index(explanations, exam_pos), a);
                }
            } else {
                match_ = MatcherBase::<*const *mut Node, *mut Node>::matches(
                    VectorNodePtrMatcherAllocator_2::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const *mut Node, *mut Node>,
                    &it.deref(),
                );
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            UsesConstIterator::inc(&raw mut it);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while it.ne((*stl_container).end()) {
            actual_count = actual_count.wrapping_add(1);
            UsesConstIterator::inc(&raw mut it);
        }
        if actual_count != Self::count(this) {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                {
                    rt::temp!(t, Message);
                    MatchResultListener::shl_3::<Message>(
                        MatchResultListener::shl_i8::<11>(listener, rt::literal(b"which has \0")),
                        {
                            Self::elements(t.p(), actual_count);
                            t.live()
                        },
                    );
                }
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let mut unmatched_it = (*stl_container).begin();
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    UsesConstIterator::inc(&raw mut unmatched_it);
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    let mut t = rt::room!(*mut Node);
                    rt::temp!(t_2, basic_string<i8>);
                    MatchResultListener::shl_i8::<3>(
                        MatchResultListener::shl_string(
                            MatchResultListener::shl_i8::<3>(
                                MatchResultListener::shl::<usize>(
                                    MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                    &raw const exam_pos,
                                ),
                                rt::literal(b" (\0"),
                            ),
                            {
                                print_to_string_ptr::<*mut Node, Node>(t_2.p(), {
                                    t = unmatched_it.deref();
                                    &raw const t
                                });
                                t_2.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::<*const *mut Node, *mut Node>::describe_negation_to(
                    VectorNodePtrMatcherAllocator_2::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const *mut Node, *mut Node>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    VectorStringAllocator::index(explanations, exam_pos),
                    MatchResultListener::stream(listener),
                );
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != Self::count(this) {
                let s = VectorStringAllocator::index(explanations, i) as *const basic_string<i8>;
                if !<basic_string<i8>>::empty(s) {
                    if reason_printed {
                        MatchResultListener::shl_i8::<7>(listener, rt::literal(b",\nand \0"));
                    }
                    MatchResultListener::shl_string(
                        MatchResultListener::shl_i8::<11>(
                            MatchResultListener::shl::<usize>(
                                MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                &raw const i,
                            ),
                            rt::literal(b" matches, \0"),
                        ),
                        s,
                    );
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

impl ElementsAreMatcherImplU32BitMask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_U32_BIT_MASK_VTABLE.0.0.slots as *const rt::Table;
        VectorI32MatcherAllocator::destroy_17(&raw mut (*this).matchers);
        MatcherInterfaceU32::destroy(this as *mut MatcherInterfaceU32);
    }

    #[inline]
    pub unsafe fn construct_u32_bit_mask(
        this: *mut Self,
        mut first: WrapIterI32MatcherPtr_2,
        last: WrapIterI32MatcherPtr_2,
    ) {
        *(this as *mut MatcherInterfaceU32) = MatcherInterfaceU32::new();
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_U32_BIT_MASK_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorI32MatcherAllocator::new();
        while !eq_wrap_iter::<Matcher<*const i32, i32>>(first, last) {
            {
                rt::temp!(t, Matcher<*const i32, i32>);
                matcher_cast::<
                    Matcher<*const i32, i32>,
                    *const Matcher<*const i32, i32>,
                    MatcherCastImplI32Matcher,
                    false,
                    0,
                    (),
                    (),
                >(t.p(), WrapIterI32MatcherPtr_2::post_inc(&raw mut first, 0).deref());
                VectorI32MatcherAllocator::push_back_move_matcher_move(&raw mut (*this).matchers, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"is empty".as_ptr());
        } else if Self::count(this) == 1 {
            print_str(os, c"has 1 element that ".as_ptr());
            MatcherBase::<*const i32, i32>::describe_to(
                VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, 0)
                    as *const MatcherBase<*const i32, i32>,
                os,
            );
        } else {
            {
                rt::temp!(t, Message);
                print_str(
                    print_message(print_str(os, c"has ".as_ptr()), {
                        Self::elements(t.p(), Self::count(this));
                        t.live()
                    }),
                    c" where\n".as_ptr(),
                );
            }
            let mut i: usize = 0;
            while i != Self::count(this) {
                print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
                MatcherBase::<*const i32, i32>::describe_to(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, i)
                        as *const MatcherBase<*const i32, i32>,
                    os,
                );
                if i.wrapping_add(1) < Self::count(this) {
                    print_str(os, c",\n".as_ptr());
                }
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"isn't empty".as_ptr());
            return;
        }
        {
            rt::temp!(t, Message);
            print_str(
                print_message(print_str(os, c"doesn't have ".as_ptr()), {
                    Self::elements(t.p(), Self::count(this));
                    t.live()
                }),
                c", or\n".as_ptr(),
            );
        }
        let mut i: usize = 0;
        while i != Self::count(this) {
            print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
            MatcherBase::<*const i32, i32>::describe_negation_to(
                VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*const i32, i32>,
                os,
            );
            if i.wrapping_add(1) < Self::count(this) {
                print_str(os, c", or\n".as_ptr());
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const BitMask<u32, 16>,
        listener: *mut MatchResultListener,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::object!(explanations = VectorStringAllocator::construct(Self::count(this)));
        let stl_container = container;
        let mut it = (*stl_container).begin();
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while ne(it, (*stl_container).end()) && exam_pos != Self::count(this) {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::<*const i32, i32>::match_and_explain(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    &it.deref(),
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    <basic_string<i8>>::assign_move(VectorStringAllocator::index(explanations, exam_pos), a);
                }
            } else {
                match_ = MatcherBase::<*const i32, i32>::matches(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    &it.deref(),
                );
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            <BitMask<u32, 16>>::inc(&raw mut it);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while ne(it, (*stl_container).end()) {
            actual_count = actual_count.wrapping_add(1);
            <BitMask<u32, 16>>::inc(&raw mut it);
        }
        if actual_count != Self::count(this) {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                {
                    rt::temp!(t, Message);
                    MatchResultListener::shl_3::<Message>(
                        MatchResultListener::shl_i8::<11>(listener, rt::literal(b"which has \0")),
                        {
                            Self::elements(t.p(), actual_count);
                            t.live()
                        },
                    );
                }
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let mut unmatched_it = (*stl_container).begin();
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    <BitMask<u32, 16>>::inc(&raw mut unmatched_it);
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    let mut t = rt::room!(i32);
                    rt::temp!(t_2, basic_string<i8>);
                    MatchResultListener::shl_i8::<3>(
                        MatchResultListener::shl_string(
                            MatchResultListener::shl_i8::<3>(
                                MatchResultListener::shl::<usize>(
                                    MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                    &raw const exam_pos,
                                ),
                                rt::literal(b" (\0"),
                            ),
                            {
                                print_to_string::<i32>(t_2.p(), {
                                    t = unmatched_it.deref();
                                    &raw const t
                                });
                                t_2.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::<*const i32, i32>::describe_negation_to(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    VectorStringAllocator::index(explanations, exam_pos),
                    MatchResultListener::stream(listener),
                );
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != Self::count(this) {
                let s = VectorStringAllocator::index(explanations, i) as *const basic_string<i8>;
                if !<basic_string<i8>>::empty(s) {
                    if reason_printed {
                        MatchResultListener::shl_i8::<7>(listener, rt::literal(b",\nand \0"));
                    }
                    MatchResultListener::shl_string(
                        MatchResultListener::shl_i8::<11>(
                            MatchResultListener::shl::<usize>(
                                MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                &raw const i,
                            ),
                            rt::literal(b" matches, \0"),
                        ),
                        s,
                    );
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

impl ElementsAreMatcherImpl<*const BitMaskUsize> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_USIZE_VTABLE.0.0.slots as *const rt::Table;
        VectorI32MatcherAllocator::destroy_17(&raw mut (*this).matchers);
        MatcherInterfaceVtable::<*const BitMaskUsize>::destroy(
            this as *mut MatcherInterfaceVtable<*const BitMaskUsize>,
        );
    }

    #[inline]
    pub unsafe fn construct_usize(this: *mut Self, mut first: WrapIterI32MatcherPtr_2, last: WrapIterI32MatcherPtr_2) {
        *(this as *mut MatcherInterfaceVtable<*const BitMaskUsize>) =
            MatcherInterfaceVtable::<*const BitMaskUsize>::new();
        (*this).base.base.vptr = &raw const ELEMENTS_ARE_MATCHER_IMPL_USIZE_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorI32MatcherAllocator::new();
        while !eq_wrap_iter::<Matcher<*const i32, i32>>(first, last) {
            {
                rt::temp!(t, Matcher<*const i32, i32>);
                matcher_cast::<
                    Matcher<*const i32, i32>,
                    *const Matcher<*const i32, i32>,
                    MatcherCastImplI32Matcher,
                    false,
                    0,
                    (),
                    (),
                >(t.p(), WrapIterI32MatcherPtr_2::post_inc(&raw mut first, 0).deref());
                VectorI32MatcherAllocator::push_back_move_matcher_move(&raw mut (*this).matchers, t.live());
            }
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"is empty".as_ptr());
        } else if Self::count(this) == 1 {
            print_str(os, c"has 1 element that ".as_ptr());
            MatcherBase::<*const i32, i32>::describe_to(
                VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, 0)
                    as *const MatcherBase<*const i32, i32>,
                os,
            );
        } else {
            {
                rt::temp!(t, Message);
                print_str(
                    print_message(print_str(os, c"has ".as_ptr()), {
                        Self::elements(t.p(), Self::count(this));
                        t.live()
                    }),
                    c" where\n".as_ptr(),
                );
            }
            let mut i: usize = 0;
            while i != Self::count(this) {
                print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
                MatcherBase::<*const i32, i32>::describe_to(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, i)
                        as *const MatcherBase<*const i32, i32>,
                    os,
                );
                if i.wrapping_add(1) < Self::count(this) {
                    print_str(os, c",\n".as_ptr());
                }
                i = i.wrapping_add(1);
            }
        }
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"isn't empty".as_ptr());
            return;
        }
        {
            rt::temp!(t, Message);
            print_str(
                print_message(print_str(os, c"doesn't have ".as_ptr()), {
                    Self::elements(t.p(), Self::count(this));
                    t.live()
                }),
                c", or\n".as_ptr(),
            );
        }
        let mut i: usize = 0;
        while i != Self::count(this) {
            print_str(basic_ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
            MatcherBase::<*const i32, i32>::describe_negation_to(
                VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, i)
                    as *const MatcherBase<*const i32, i32>,
                os,
            );
            if i.wrapping_add(1) < Self::count(this) {
                print_str(os, c", or\n".as_ptr());
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const BitMaskUsize,
        listener: *mut MatchResultListener,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::object!(explanations = VectorStringAllocator::construct(Self::count(this)));
        let stl_container = container;
        let mut it = (*stl_container).begin();
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while swiss_hash_table_helpers::ne(it, (*stl_container).end()) && exam_pos != Self::count(this) {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::<*const i32, i32>::match_and_explain(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    &it.deref(),
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, basic_string<i8>);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    <basic_string<i8>>::assign_move(VectorStringAllocator::index(explanations, exam_pos), a);
                }
            } else {
                match_ = MatcherBase::<*const i32, i32>::matches(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    &it.deref(),
                );
            }
            if !match_ {
                unmatched_found = true;
                // We cannot store the iterator for the unmatched element to be used
                // later, as some users use elements_are() with a "container" whose
                // iterator is not copy-constructible or copy-assignable.
                //
                // We cannot store a pointer to the element either, as some container's
                // iterators return a temporary.
                //
                // We cannot store the element itself either, as the element may not be
                // copyable.
                //
                // Therefore, we just remember the index of the unmatched element,
                // and use it later to print the unmatched element.
                break;
            }
            BitMaskUsize::inc(&raw mut it);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while swiss_hash_table_helpers::ne(it, (*stl_container).end()) {
            actual_count = actual_count.wrapping_add(1);
            BitMaskUsize::inc(&raw mut it);
        }
        if actual_count != Self::count(this) {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                {
                    rt::temp!(t, Message);
                    MatchResultListener::shl_3::<Message>(
                        MatchResultListener::shl_i8::<11>(listener, rt::literal(b"which has \0")),
                        {
                            Self::elements(t.p(), actual_count);
                            t.live()
                        },
                    );
                }
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let mut unmatched_it = (*stl_container).begin();
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    BitMaskUsize::inc(&raw mut unmatched_it);
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    let mut t = rt::room!(i32);
                    rt::temp!(t_2, basic_string<i8>);
                    MatchResultListener::shl_i8::<3>(
                        MatchResultListener::shl_string(
                            MatchResultListener::shl_i8::<3>(
                                MatchResultListener::shl::<usize>(
                                    MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                    &raw const exam_pos,
                                ),
                                rt::literal(b" (\0"),
                            ),
                            {
                                print_to_string::<i32>(t_2.p(), {
                                    t = unmatched_it.deref();
                                    &raw const t
                                });
                                t_2.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::<*const i32, i32>::describe_negation_to(
                    VectorI32MatcherAllocator::index_const(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    VectorStringAllocator::index(explanations, exam_pos),
                    MatchResultListener::stream(listener),
                );
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != Self::count(this) {
                let s = VectorStringAllocator::index(explanations, i) as *const basic_string<i8>;
                if !<basic_string<i8>>::empty(s) {
                    if reason_printed {
                        MatchResultListener::shl_i8::<7>(listener, rt::literal(b",\nand \0"));
                    }
                    MatchResultListener::shl_string(
                        MatchResultListener::shl_i8::<11>(
                            MatchResultListener::shl::<usize>(
                                MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                                &raw const i,
                            ),
                            rt::literal(b" matches, \0"),
                        ),
                        s,
                    );
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

/// Implements elements_are() and elements_are_array().
pub static ELEMENTS_ARE_MATCHER_IMPL_I32_VTABLE: rt::Const<(rt::VTable<ElementsAreMatcherImplVtableI32>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ElementsAreMatcherImplVtableI32 {
            destroy: ElementsAreMatcherImplI32::destroy,
            delete: |p0| unsafe {
                ElementsAreMatcherImplI32::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: ElementsAreMatcherImplI32::describe_to,
            describe_negation_to: ElementsAreMatcherImplI32::describe_negation_to,
            match_and_explain: ElementsAreMatcherImplI32::match_and_explain,
        },
    },));

pub static ELEMENTS_ARE_MATCHER_IMPL_I32_SPAN_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImpl_2<*const span<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsAreMatcherImpl_2::<*const span<i32>, Matcher<*const i32, i32>> {
        destroy: <ElementsAreMatcherImpl<*const span<i32>>>::destroy,
        delete: |p0| unsafe {
            <ElementsAreMatcherImpl<*const span<i32>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <ElementsAreMatcherImpl<*const span<i32>>>::describe_to,
        describe_negation_to: <ElementsAreMatcherImpl<*const span<i32>>>::describe_negation_to,
        match_and_explain: <ElementsAreMatcherImpl<*const span<i32>>>::match_and_explain,
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_3_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImpl_2<*const VectorI32Allocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsAreMatcherImpl_2::<*const VectorI32Allocator, Matcher<*const i32, i32>> {
        destroy: <ElementsAreMatcherImpl<*const VectorI32Allocator>>::destroy,
        delete: |p0| unsafe {
            <ElementsAreMatcherImpl<*const VectorI32Allocator>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <ElementsAreMatcherImpl<*const VectorI32Allocator>>::describe_to,
        describe_negation_to: <ElementsAreMatcherImpl<*const VectorI32Allocator>>::describe_negation_to,
        match_and_explain: <ElementsAreMatcherImpl<*const VectorI32Allocator>>::match_and_explain,
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_STRING_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImpl_2<*const VectorStringAllocator, MatcherString>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsAreMatcherImpl_2::<*const VectorStringAllocator, MatcherString> {
        destroy: ElementsAreMatcherImpl::<*const VectorStringAllocator, MatcherString>::destroy,
        delete: |p0| unsafe {
            ElementsAreMatcherImpl::<*const VectorStringAllocator, MatcherString>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: ElementsAreMatcherImpl::<*const VectorStringAllocator, MatcherString>::describe_to,
        describe_negation_to:
            ElementsAreMatcherImpl::<*const VectorStringAllocator, MatcherString>::describe_negation_to,
        match_and_explain: ElementsAreMatcherImpl::<*const VectorStringAllocator, MatcherString>::match_and_explain,
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_U8_VTABLE: rt::Const<(rt::VTable<ElementsAreMatcherImplVtableU8>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ElementsAreMatcherImplVtableU8 {
            destroy: ElementsAreMatcherImplU8::destroy,
            delete: |p0| unsafe {
                ElementsAreMatcherImplU8::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: ElementsAreMatcherImplU8::describe_to,
            describe_negation_to: ElementsAreMatcherImplU8::describe_negation_to,
            match_and_explain: ElementsAreMatcherImplU8::match_and_explain,
        },
    },));

pub static ELEMENTS_ARE_MATCHER_IMPL_U16_VTABLE: rt::Const<(rt::VTable<ElementsAreMatcherImplVtableU16>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ElementsAreMatcherImplVtableU16 {
            destroy: ElementsAreMatcherImplU16::destroy,
            delete: |p0| unsafe {
                ElementsAreMatcherImplU16::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: ElementsAreMatcherImplU16::describe_to,
            describe_negation_to: ElementsAreMatcherImplU16::describe_negation_to,
            match_and_explain: ElementsAreMatcherImplU16::match_and_explain,
        },
    },));

pub static ELEMENTS_ARE_MATCHER_IMPL_U32_ARRAY_VTABLE: rt::Const<(rt::VTable<ElementsAreMatcherImplVtableU32Array>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ElementsAreMatcherImplVtableU32Array {
            destroy: ElementsAreMatcherImplU32Array::destroy,
            delete: |p0| unsafe {
                ElementsAreMatcherImplU32Array::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: ElementsAreMatcherImplU32Array::describe_to,
            describe_negation_to: ElementsAreMatcherImplU32Array::describe_negation_to,
            match_and_explain: ElementsAreMatcherImplU32Array::match_and_explain,
        },
    },));

pub static ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImpl_2<*const ConstVector<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsAreMatcherImpl_2::<*const ConstVector<i32>, Matcher<*const i32, i32>> {
        destroy: <ElementsAreMatcherImpl<*const ConstVector<i32>>>::destroy,
        delete: |p0| unsafe {
            <ElementsAreMatcherImpl<*const ConstVector<i32>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <ElementsAreMatcherImpl<*const ConstVector<i32>>>::describe_to,
        describe_negation_to: <ElementsAreMatcherImpl<*const ConstVector<i32>>>::describe_negation_to,
        match_and_explain: <ElementsAreMatcherImpl<*const ConstVector<i32>>>::match_and_explain,
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_2_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImpl_2<*const Vector<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsAreMatcherImpl_2::<*const Vector<i32>, Matcher<*const i32, i32>> {
        destroy: <ElementsAreMatcherImpl<*const Vector<i32>>>::destroy,
        delete: |p0| unsafe {
            <ElementsAreMatcherImpl<*const Vector<i32>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <ElementsAreMatcherImpl<*const Vector<i32>>>::describe_to,
        describe_negation_to: <ElementsAreMatcherImpl<*const Vector<i32>>>::describe_negation_to,
        match_and_explain: <ElementsAreMatcherImpl<*const Vector<i32>>>::match_and_explain,
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_BASIC_BLOCK_PTR_ZONE_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImplVtableBasicBlockPtrZoneVector>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsAreMatcherImplVtableBasicBlockPtrZoneVector {
        destroy: ElementsAreMatcherImplBasicBlockPtrZoneVector::destroy,
        delete: |p0| unsafe {
            ElementsAreMatcherImplBasicBlockPtrZoneVector::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: ElementsAreMatcherImplBasicBlockPtrZoneVector::describe_to,
        describe_negation_to: ElementsAreMatcherImplBasicBlockPtrZoneVector::describe_negation_to,
        match_and_explain: ElementsAreMatcherImplBasicBlockPtrZoneVector::match_and_explain,
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_BASIC_BLOCK_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImplVtableBasicBlock>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsAreMatcherImplVtableBasicBlock {
        destroy: ElementsAreMatcherImplBasicBlock::destroy,
        delete: |p0| unsafe {
            ElementsAreMatcherImplBasicBlock::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: ElementsAreMatcherImplBasicBlock::describe_to,
        describe_negation_to: ElementsAreMatcherImplBasicBlock::describe_negation_to,
        match_and_explain: ElementsAreMatcherImplBasicBlock::match_and_explain,
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_NODE_INPUTS_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImplVtableNodeInputs>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsAreMatcherImplVtableNodeInputs {
        destroy: ElementsAreMatcherImplNodeInputs::destroy,
        delete: |p0| unsafe {
            ElementsAreMatcherImplNodeInputs::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: ElementsAreMatcherImplNodeInputs::describe_to,
        describe_negation_to: ElementsAreMatcherImplNodeInputs::describe_negation_to,
        match_and_explain: ElementsAreMatcherImplNodeInputs::match_and_explain,
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_NODE_USES_VTABLE: rt::Const<(rt::VTable<ElementsAreMatcherImplVtableNodeUses>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ElementsAreMatcherImplVtableNodeUses {
            destroy: ElementsAreMatcherImplNodeUses::destroy,
            delete: |p0| unsafe {
                ElementsAreMatcherImplNodeUses::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: ElementsAreMatcherImplNodeUses::describe_to,
            describe_negation_to: ElementsAreMatcherImplNodeUses::describe_negation_to,
            match_and_explain: ElementsAreMatcherImplNodeUses::match_and_explain,
        },
    },));

pub static ELEMENTS_ARE_MATCHER_IMPL_U32_BIT_MASK_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImplVtableU32BitMask>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsAreMatcherImplVtableU32BitMask {
        destroy: ElementsAreMatcherImplU32BitMask::destroy,
        delete: |p0| unsafe {
            ElementsAreMatcherImplU32BitMask::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: ElementsAreMatcherImplU32BitMask::describe_to,
        describe_negation_to: ElementsAreMatcherImplU32BitMask::describe_negation_to,
        match_and_explain: ElementsAreMatcherImplU32BitMask::match_and_explain,
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_USIZE_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImpl_2<*const BitMaskUsize>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsAreMatcherImpl_2::<*const BitMaskUsize, Matcher<*const i32, i32>> {
        destroy: <ElementsAreMatcherImpl<*const BitMaskUsize>>::destroy,
        delete: |p0| unsafe {
            <ElementsAreMatcherImpl<*const BitMaskUsize>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <ElementsAreMatcherImpl<*const BitMaskUsize>>::describe_to,
        describe_negation_to: <ElementsAreMatcherImpl<*const BitMaskUsize>>::describe_negation_to,
        match_and_explain: <ElementsAreMatcherImpl<*const BitMaskUsize>>::match_and_explain,
    },
},));

impl UnorderedElementsAreMatcherImplVtable<*const MapI32UseCounterFeature> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_matcher_interface.base.vptr =
            &raw const UNORDERED_ELEMENTS_ARE_MATCHER_IMPL_USE_COUNTER_FEATURE_VTABLE.0.0.slots as *const rt::Table;
        VectorUseCounterFeaturePairMatcherAllocator::destroy_17(&raw mut (*this).matchers);
        UnorderedElementsAreMatcherImplBase::destroy(&raw mut (*this).base_unordered_elements_are_matcher_impl_base);
        MatcherInterfaceVtable::<*const MapI32UseCounterFeature>::destroy(
            this as *mut MatcherInterfaceVtable<*const MapI32UseCounterFeature>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        matcher_flags: UnorderedMatcherRequireFlags,
        mut first: WrapIterUseCounterFeature,
        last: WrapIterUseCounterFeature,
    ) {
        *(this as *mut MatcherInterfaceVtable<*const MapI32UseCounterFeature>) =
            MatcherInterfaceVtable::<*const MapI32UseCounterFeature>::new();
        (*this).base_unordered_elements_are_matcher_impl_base = UnorderedElementsAreMatcherImplBase::new(matcher_flags);
        (*this).base_matcher_interface.base.vptr =
            &raw const UNORDERED_ELEMENTS_ARE_MATCHER_IMPL_USE_COUNTER_FEATURE_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorUseCounterFeaturePairMatcherAllocator::new();
        while !eq_wrap_iter_wrap_iter::<pair<UseCounterFeature, i32>>(first, last) {
            {
                rt::temp!(t, MatcherUseCounterFeature);
                matcher_cast::<
                    MatcherUseCounterFeature,
                    pair<UseCounterFeature, i32>,
                    MatcherCastImplUseCounterFeature,
                    true,
                    0,
                    (),
                    (),
                >(t.p(), *first.deref());
                VectorUseCounterFeaturePairMatcherAllocator::push_back_move_matcher_move(
                    &raw mut (*this).matchers,
                    t.live(),
                );
            }
            WrapIterUseCounterFeature::inc(&raw mut first);
        }
        for m in rt::each(
            VectorUseCounterFeaturePairMatcherAllocator::begin(&raw mut (*this).matchers).__i,
            VectorUseCounterFeaturePairMatcherAllocator::end(&raw mut (*this).matchers).__i,
        ) {
            VectorMatcherDescriberInterface::push_back_move_move(
                UnorderedElementsAreMatcherImplBase::matcher_describers(
                    &raw mut (*this).base_unordered_elements_are_matcher_impl_base,
                ),
                MatcherBaseUseCounterFeature::get_describer(m as *const MatcherBaseUseCounterFeature),
            );
        }
    }

    /// Describes what this matcher does.
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        UnorderedElementsAreMatcherImplBase::describe_to_impl(
            &raw const (*this).base_unordered_elements_are_matcher_impl_base,
            os,
        );
    }

    /// Describes what the negation of this matcher does.
    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        UnorderedElementsAreMatcherImplBase::describe_negation_to_impl(
            &raw const (*this).base_unordered_elements_are_matcher_impl_base,
            os,
        );
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const MapI32UseCounterFeature,
        listener: *mut MatchResultListener,
    ) -> bool {
        let stl_container = container;
        rt::scoped!(VectorStringAllocator, element_printouts = VectorStringAllocator::new());
        let mut matrix = rt::room!(MatchMatrix);
        Self::analyze_elements(
            &raw mut matrix,
            this,
            MapI32UseCounterFeature::begin_const_3(stl_container),
            MapI32UseCounterFeature::end_const_3(stl_container),
            &raw mut element_printouts,
            listener,
        );
        let _matrix = rt::guard(&raw mut matrix);
        UnorderedElementsAreMatcherImplBase::verify_match_matrix(
            &raw const (*this).base_unordered_elements_are_matcher_impl_base,
            &raw const element_printouts,
            &raw const matrix,
            listener,
        ) && UnorderedElementsAreMatcherImplBase::find_pairing(
            &raw const (*this).base_unordered_elements_are_matcher_impl_base,
            &raw const matrix,
            listener,
        )
    }

    #[inline]
    pub unsafe fn analyze_elements(
        ret: *mut MatchMatrix,
        this: *const Self,
        mut elem_first: __map_const_iterator<TreeConstIteratorUseCounterFeature>,
        elem_last: __map_const_iterator<TreeConstIteratorUseCounterFeature>,
        element_printouts: *mut VectorStringAllocator,
        listener: *mut MatchResultListener,
    ) {
        VectorStringAllocator::clear_2(element_printouts);
        rt::scoped!(VectorI8Allocator, did_match = VectorI8Allocator::new());
        let mut num_elements: usize = 0;
        rt::scoped!(DummyMatchResultListener, dummy = DummyMatchResultListener::new());
        while ne_tree_const_iterator::<UseCounterFeature, i32, TreeNodeI32UseCounterFeature>(elem_first, elem_last) {
            if MatchResultListener::is_interested(listener) {
                {
                    rt::temp!(t, basic_string<i8>);
                    print_to_string_6::<pair<UseCounterFeature, i32>, UseCounterFeature, i32>(
                        t.p(),
                        __map_const_iterator::<TreeConstIteratorUseCounterFeature>::deref(&raw const elem_first),
                    );
                    VectorStringAllocator::push_back_move_string_basic_string(element_printouts, t.live());
                }
            }
            let mut irhs: usize = 0;
            while irhs != VectorUseCounterFeaturePairMatcherAllocator::size(&raw const (*this).matchers) {
                VectorI8Allocator::push_back_move_move_4(
                    &raw mut did_match,
                    MatcherBaseUseCounterFeature::match_and_explain(
                        VectorUseCounterFeaturePairMatcherAllocator::index_const(&raw const (*this).matchers, irhs)
                            as *const MatcherBaseUseCounterFeature,
                        __map_const_iterator::<TreeConstIteratorUseCounterFeature>::deref(&raw const elem_first),
                        &raw mut dummy as *mut MatchResultListener,
                    ) as i8,
                );
                irhs = irhs.wrapping_add(1);
            }
            num_elements = num_elements.wrapping_add(1);
            __map_const_iterator::<TreeConstIteratorUseCounterFeature>::inc(&raw mut elem_first);
        }
        MatchMatrix::construct(
            ret,
            num_elements,
            VectorUseCounterFeaturePairMatcherAllocator::size(&raw const (*this).matchers),
        );
        let _matrix = rt::guard(ret);
        let mut did_match_iter = __wrap_iter::<*const i8>::from_ptr(VectorI8Allocator::begin(&raw mut did_match));
        let mut ilhs: usize = 0;
        while ilhs != num_elements {
            let mut irhs: usize = 0;
            while irhs != VectorUseCounterFeaturePairMatcherAllocator::size(&raw const (*this).matchers) {
                MatchMatrix::set_edge(
                    ret,
                    ilhs,
                    irhs,
                    *__wrap_iter::<*const i8>::post_inc(&raw mut did_match_iter, 0).deref() != 0,
                );
                irhs = irhs.wrapping_add(1);
            }
            ilhs = ilhs.wrapping_add(1);
        }
        core::mem::forget(_matrix);
    }
}

impl UnorderedElementsAreMatcherImplVtable<*const NodeUses, *mut Node> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_matcher_interface.base.vptr =
            &raw const UNORDERED_ELEMENTS_ARE_MATCHER_IMPL_NODE_USES_VTABLE.0.0.slots as *const rt::Table;
        VectorNodePtrMatcherAllocator_2::destroy_17(&raw mut (*this).matchers);
        UnorderedElementsAreMatcherImplBase::destroy(&raw mut (*this).base_unordered_elements_are_matcher_impl_base);
        MatcherInterfaceVtable::<*const NodeUses>::destroy(this as *mut MatcherInterfaceVtable<*const NodeUses>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        matcher_flags: UnorderedMatcherRequireFlags,
        mut first: WrapIterNode_2,
        last: WrapIterNode_2,
    ) {
        *(this as *mut MatcherInterfaceVtable<*const NodeUses>) = MatcherInterfaceVtable::<*const NodeUses>::new();
        (*this).base_unordered_elements_are_matcher_impl_base = UnorderedElementsAreMatcherImplBase::new(matcher_flags);
        (*this).base_matcher_interface.base.vptr =
            &raw const UNORDERED_ELEMENTS_ARE_MATCHER_IMPL_NODE_USES_VTABLE.0.0.slots as *const rt::Table;
        (*this).matchers = VectorNodePtrMatcherAllocator_2::new();
        while !eq_wrap_iter::<Matcher<*const *mut Node, *mut Node>>(first, last) {
            {
                rt::temp!(t, Matcher<*const *mut Node, *mut Node>);
                matcher_cast::<
                    Matcher<*const *mut Node, *mut Node>,
                    *const Matcher<*const *mut Node, *mut Node>,
                    MatcherCastImplNodePtrMatcherNode_3,
                    false,
                    0,
                    (),
                    (),
                >(t.p(), first.deref());
                VectorNodePtrMatcherAllocator_2::push_back_move_matcher_move(&raw mut (*this).matchers, t.live());
            }
            WrapIterNode_2::inc_2(&raw mut first);
        }
        for m in rt::each(
            VectorNodePtrMatcherAllocator_2::begin(&raw mut (*this).matchers).__i,
            VectorNodePtrMatcherAllocator_2::end(&raw mut (*this).matchers).__i,
        ) {
            VectorMatcherDescriberInterface::push_back_move_move(
                UnorderedElementsAreMatcherImplBase::matcher_describers(
                    &raw mut (*this).base_unordered_elements_are_matcher_impl_base,
                ),
                MatcherBase::<*const *mut Node, *mut Node>::get_describer(
                    m as *const MatcherBase<*const *mut Node, *mut Node>,
                ),
            );
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut basic_ostream) {
        UnorderedElementsAreMatcherImplBase::describe_to_impl(
            &raw const (*this).base_unordered_elements_are_matcher_impl_base,
            os,
        );
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut basic_ostream) {
        UnorderedElementsAreMatcherImplBase::describe_negation_to_impl(
            &raw const (*this).base_unordered_elements_are_matcher_impl_base,
            os,
        );
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const NodeUses,
        listener: *mut MatchResultListener,
    ) -> bool {
        let stl_container = container;
        rt::scoped!(VectorStringAllocator, element_printouts = VectorStringAllocator::new());
        let mut matrix = rt::room!(MatchMatrix);
        Self::analyze_elements(
            &raw mut matrix,
            this,
            (*stl_container).begin(),
            (*stl_container).end(),
            &raw mut element_printouts,
            listener,
        );
        let _matrix = rt::guard(&raw mut matrix);
        UnorderedElementsAreMatcherImplBase::verify_match_matrix(
            &raw const (*this).base_unordered_elements_are_matcher_impl_base,
            &raw const element_printouts,
            &raw const matrix,
            listener,
        ) && UnorderedElementsAreMatcherImplBase::find_pairing(
            &raw const (*this).base_unordered_elements_are_matcher_impl_base,
            &raw const matrix,
            listener,
        )
    }

    #[inline]
    pub unsafe fn analyze_elements(
        ret: *mut MatchMatrix,
        this: *const Self,
        mut elem_first: UsesConstIterator,
        elem_last: UsesConstIterator,
        element_printouts: *mut VectorStringAllocator,
        listener: *mut MatchResultListener,
    ) {
        VectorStringAllocator::clear_2(element_printouts);
        rt::scoped!(VectorI8Allocator, did_match = VectorI8Allocator::new());
        let mut num_elements: usize = 0;
        rt::scoped!(DummyMatchResultListener, dummy = DummyMatchResultListener::new());
        while elem_first.ne(elem_last) {
            if MatchResultListener::is_interested(listener) {
                {
                    let mut t = rt::room!(*mut Node);
                    rt::temp!(t_2, basic_string<i8>);
                    print_to_string_ptr::<*mut Node, Node>(t_2.p(), {
                        t = elem_first.deref();
                        &raw const t
                    });
                    VectorStringAllocator::push_back_move_string_basic_string(element_printouts, t_2.live());
                }
            }
            let mut irhs: usize = 0;
            while irhs != VectorNodePtrMatcherAllocator_2::size(&raw const (*this).matchers) {
                VectorI8Allocator::push_back_move_move_4(
                    &raw mut did_match,
                    MatcherBase::<*const *mut Node, *mut Node>::match_and_explain(
                        VectorNodePtrMatcherAllocator_2::index_const(&raw const (*this).matchers, irhs)
                            as *const MatcherBase<*const *mut Node, *mut Node>,
                        &elem_first.deref(),
                        &raw mut dummy as *mut MatchResultListener,
                    ) as i8,
                );
                irhs = irhs.wrapping_add(1);
            }
            num_elements = num_elements.wrapping_add(1);
            UsesConstIterator::inc(&raw mut elem_first);
        }
        MatchMatrix::construct(ret, num_elements, VectorNodePtrMatcherAllocator_2::size(&raw const (*this).matchers));
        let _matrix = rt::guard(ret);
        let mut did_match_iter = __wrap_iter::<*const i8>::from_ptr(VectorI8Allocator::begin(&raw mut did_match));
        let mut ilhs: usize = 0;
        while ilhs != num_elements {
            let mut irhs: usize = 0;
            while irhs != VectorNodePtrMatcherAllocator_2::size(&raw const (*this).matchers) {
                MatchMatrix::set_edge(
                    ret,
                    ilhs,
                    irhs,
                    *__wrap_iter::<*const i8>::post_inc(&raw mut did_match_iter, 0).deref() != 0,
                );
                irhs = irhs.wrapping_add(1);
            }
            ilhs = ilhs.wrapping_add(1);
        }
        core::mem::forget(_matrix);
    }
}

/// Implements unordered_elements_are, unordered_elements_are_array, is_subset_of, and
/// IsSupersetOf.
pub static UNORDERED_ELEMENTS_ARE_MATCHER_IMPL_USE_COUNTER_FEATURE_VTABLE: rt::Const<(
    rt::VTable<UnorderedElementsAreMatcherImplVtable_2<*const MapI32UseCounterFeature>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnorderedElementsAreMatcherImplVtable_2::<*const MapI32UseCounterFeature, pair<UseCounterFeature, i32>> {
        destroy: <UnorderedElementsAreMatcherImplVtable<*const MapI32UseCounterFeature>>::destroy,
        delete: |p0| unsafe {
            <UnorderedElementsAreMatcherImplVtable<*const MapI32UseCounterFeature>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <UnorderedElementsAreMatcherImplVtable<*const MapI32UseCounterFeature>>::describe_to,
        describe_negation_to:
            <UnorderedElementsAreMatcherImplVtable<*const MapI32UseCounterFeature>>::describe_negation_to,
        match_and_explain: <UnorderedElementsAreMatcherImplVtable<*const MapI32UseCounterFeature>>::match_and_explain,
    },
},));

pub static UNORDERED_ELEMENTS_ARE_MATCHER_IMPL_NODE_USES_VTABLE: rt::Const<(
    rt::VTable<UnorderedElementsAreMatcherImplVtable_2<*const NodeUses, *mut Node>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnorderedElementsAreMatcherImplVtable_2::<*const NodeUses, *mut Node> {
        destroy: UnorderedElementsAreMatcherImplVtable::<*const NodeUses, *mut Node>::destroy,
        delete: |p0| unsafe {
            UnorderedElementsAreMatcherImplVtable::<*const NodeUses, *mut Node>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: UnorderedElementsAreMatcherImplVtable::<*const NodeUses, *mut Node>::describe_to,
        describe_negation_to: UnorderedElementsAreMatcherImplVtable::<*const NodeUses, *mut Node>::describe_negation_to,
        match_and_explain: UnorderedElementsAreMatcherImplVtable::<*const NodeUses, *mut Node>::match_and_explain,
    },
},));

impl UnorderedElementsAreMatcher<TupleNodePtrNodeNode_4> {
    #[inline]
    pub unsafe fn from_node(args: *const TupleNodePtrNodeNode_4) -> Self { Self { matchers: *args } }
}

impl ElementsAreMatcher<tuple_5> {
    #[inline]
    pub unsafe fn to_u32_bit_mask_matcher_tuple(ret: *mut MatcherU32BitMask, this: *const Self) {
        rt::scoped!(VectorI32MatcherAllocator, matchers = VectorI32MatcherAllocator::new());
        VectorI32MatcherAllocator::reserve_11(&raw mut matchers, 0);
        let p =
            rt::operator_new(size_of::<ElementsAreMatcherImplU32BitMask>()) as *mut ElementsAreMatcherImplU32BitMask;
        ElementsAreMatcherImplU32BitMask::construct_u32_bit_mask(
            p,
            VectorI32MatcherAllocator::begin(&raw mut matchers),
            VectorI32MatcherAllocator::end(&raw mut matchers),
        );
        MatcherU32BitMask::construct(ret, p as *const MatcherInterfaceU32);
    }

    #[inline]
    pub unsafe fn to_usize_bit_mask_matcher_tuple(
        ret: *mut Matcher<*const BitMaskUsize, BitMaskUsize>,
        this: *const Self,
    ) {
        rt::scoped!(VectorI32MatcherAllocator, matchers = VectorI32MatcherAllocator::new());
        VectorI32MatcherAllocator::reserve_11(&raw mut matchers, 0);
        let p = rt::operator_new(size_of::<ElementsAreMatcherImpl<*const BitMaskUsize>>())
            as *mut ElementsAreMatcherImpl<*const BitMaskUsize>;
        <ElementsAreMatcherImpl<*const BitMaskUsize>>::construct_usize(
            p,
            VectorI32MatcherAllocator::begin(&raw mut matchers),
            VectorI32MatcherAllocator::end(&raw mut matchers),
        );
        Matcher::<*const BitMaskUsize, BitMaskUsize>::construct(
            ret,
            p as *const MatcherInterfaceVtable<*const BitMaskUsize>,
        );
    }
}

impl ElementsAreMatcher<tuple<*const i8>> {
    #[inline]
    pub unsafe fn to_string_vector_matcher(
        ret: *mut Matcher<*const VectorStringAllocator, VectorStringAllocator>,
        this: *const Self,
    ) {
        rt::scoped!(VectorStringMatcherAllocator, matchers = VectorStringMatcherAllocator::new());
        VectorStringMatcherAllocator::reserve_string(&raw mut matchers, 1);
        gmock_matchers::transform_tuple_values::<basic_string<i8>, tuple<*const i8>, MatcherString>(
            rt::zeroed!(CastAndAppendTransform<*const basic_string<i8>>),
            &raw const (*this).matchers,
            back_inserter::<VectorStringMatcherAllocator>(&raw mut matchers),
        );
        let p = rt::operator_new(size_of::<ElementsAreMatcherImpl<*const VectorStringAllocator, MatcherString>>())
            as *mut ElementsAreMatcherImpl<*const VectorStringAllocator, MatcherString>;
        ElementsAreMatcherImpl::<*const VectorStringAllocator, MatcherString>::construct_string(
            p,
            VectorStringMatcherAllocator::begin(&raw mut matchers),
            VectorStringMatcherAllocator::end(&raw mut matchers),
        );
        Matcher::<*const VectorStringAllocator, VectorStringAllocator>::construct(
            ret,
            p as *const MatcherInterfaceVtable<*const VectorStringAllocator>,
        );
    }
}

impl ElementsAreMatcher<TupleI32I32I32_4> {
    #[inline]
    pub unsafe fn to_u32_array_matcher(ret: *mut MatcherU32Array, this: *const Self) {
        rt::scoped!(VectorU32MatcherAllocator, matchers = VectorU32MatcherAllocator::new());
        VectorU32MatcherAllocator::reserve_11(&raw mut matchers, 4);
        gmock_matchers::transform_tuple_values::<u32, TupleI32I32I32_4, Matcher<*const u32, u32>>(
            rt::zeroed!(CastAndAppendTransform<*const u32>),
            &raw const (*this).matchers,
            back_inserter::<VectorU32MatcherAllocator>(&raw mut matchers),
        );
        let p = rt::operator_new(size_of::<ElementsAreMatcherImplU32Array>()) as *mut ElementsAreMatcherImplU32Array;
        ElementsAreMatcherImplU32Array::construct_u32_array(
            p,
            VectorU32MatcherAllocator::begin(&raw mut matchers),
            VectorU32MatcherAllocator::end(&raw mut matchers),
        );
        MatcherU32Array::construct(ret, p as *const MatcherInterfaceVtable<*const [u32; 4]>);
    }
}

impl ElementsAreMatcher<TupleI32I32I32_5> {
    #[inline]
    pub unsafe fn to_i32_vector_matcher_vector_2(ret: *mut MatcherI32Vector_2, this: *const Self) {
        rt::scoped!(VectorI32MatcherAllocator, matchers = VectorI32MatcherAllocator::new());
        VectorI32MatcherAllocator::reserve_11(&raw mut matchers, 3);
        gmock_matchers::transform_tuple_values::<i32, TupleI32I32I32_5, Matcher<*const i32, i32>>(
            rt::zeroed!(CastAndAppendTransform<*const i32>),
            &raw const (*this).matchers,
            back_inserter::<VectorI32MatcherAllocator>(&raw mut matchers),
        );
        let p = rt::operator_new(size_of::<ElementsAreMatcherImpl<*const Vector<i32>>>())
            as *mut ElementsAreMatcherImpl<*const Vector<i32>>;
        <ElementsAreMatcherImpl<*const Vector<i32>>>::construct_i32_vector_i32_matcher_ptr_wrap_iter(
            p,
            VectorI32MatcherAllocator::begin(&raw mut matchers),
            VectorI32MatcherAllocator::end(&raw mut matchers),
        );
        MatcherI32Vector_2::construct(ret, p as *const MatcherInterfaceVtable<*const Vector<i32>>);
    }
}

impl ElementsAreMatcherI32 {
    #[inline]
    pub unsafe fn to_i32_span_matcher_2(ret: *mut MatcherI32Span, this: *const Self) {
        rt::scoped!(VectorI32MatcherAllocator, matchers = VectorI32MatcherAllocator::new());
        VectorI32MatcherAllocator::reserve_11(&raw mut matchers, 2);
        gmock_matchers::transform_tuple_values::<i32, tuple_2<i32, i32>, Matcher<*const i32, i32>>(
            rt::zeroed!(CastAndAppendTransform<*const i32>),
            &raw const (*this).matchers,
            back_inserter::<VectorI32MatcherAllocator>(&raw mut matchers),
        );
        let p = rt::operator_new(size_of::<ElementsAreMatcherImplI32>()) as *mut ElementsAreMatcherImplI32;
        ElementsAreMatcherImplI32::construct_i32_span_i32_matcher_ptr_wrap_iter(
            p,
            VectorI32MatcherAllocator::begin(&raw mut matchers),
            VectorI32MatcherAllocator::end(&raw mut matchers),
        );
        MatcherI32Span::construct(ret, p as *const MatcherInterfaceI32);
    }
}

impl ElementsAreMatcher<tuple<*mut rt::c_void>> {
    #[inline]
    pub unsafe fn to_node_inputs_matcher_mutrtcvoid(
        ret: *mut Matcher<*const NodeInputs, NodeInputs>,
        this: *const Self,
    ) {
        rt::scoped!(VectorNodePtrMatcherAllocator_2, matchers = VectorNodePtrMatcherAllocator_2::new());
        VectorNodePtrMatcherAllocator_2::reserve_11(&raw mut matchers, 1);
        transform_tuple_values(
            rt::zeroed!(CastAndAppendTransform<*const *mut Node>),
            &raw const (*this).matchers,
            back_inserter::<VectorNodePtrMatcherAllocator_2>(&raw mut matchers),
        );
        let p =
            rt::operator_new(size_of::<ElementsAreMatcherImplNodeInputs>()) as *mut ElementsAreMatcherImplNodeInputs;
        ElementsAreMatcherImplNodeInputs::construct_node_inputs_node_ptr_matcher_ptr_wrap_iter(
            p,
            VectorNodePtrMatcherAllocator_2::begin(&raw mut matchers),
            VectorNodePtrMatcherAllocator_2::end(&raw mut matchers),
        );
        Matcher::<*const NodeInputs, NodeInputs>::construct(ret, p as *const MatcherInterfaceVtable<*const NodeInputs>);
    }
}

impl ElementsAreMatcher<tuple<*mut Node>> {
    #[inline]
    pub unsafe fn to_node_uses_matcher(ret: *mut Matcher<*const NodeUses, NodeUses>, this: *const Self) {
        rt::scoped!(VectorNodePtrMatcherAllocator_2, matchers = VectorNodePtrMatcherAllocator_2::new());
        VectorNodePtrMatcherAllocator_2::reserve_11(&raw mut matchers, 1);
        gmock_matchers::transform_tuple_values::<*mut Node, tuple<*mut Node>, Matcher<*const *mut Node, *mut Node>>(
            rt::zeroed!(CastAndAppendTransform<*const *mut Node>),
            &raw const (*this).matchers,
            back_inserter::<VectorNodePtrMatcherAllocator_2>(&raw mut matchers),
        );
        let p = rt::operator_new(size_of::<ElementsAreMatcherImplNodeUses>()) as *mut ElementsAreMatcherImplNodeUses;
        ElementsAreMatcherImplNodeUses::construct_node_uses(
            p,
            VectorNodePtrMatcherAllocator_2::begin(&raw mut matchers),
            VectorNodePtrMatcherAllocator_2::end(&raw mut matchers),
        );
        Matcher::<*const NodeUses, NodeUses>::construct(ret, p as *const MatcherInterfaceVtable<*const NodeUses>);
    }
}

/// Implements unordered_elements_are_array(), is_subset_of(), and IsSupersetOf().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedElementsAreArrayMatcher {
    pub match_flags: UnorderedMatcherRequireFlags,
    pub matchers: VectorUseCounterFeaturePairAllocator,
}

impl UnorderedElementsAreArrayMatcher {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self {
            match_flags: (*p1).match_flags,
            matchers: VectorUseCounterFeaturePairAllocator::new_move(&raw mut (*p1).matchers),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorUseCounterFeaturePairAllocator::destroy(&raw mut (*this).matchers); }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        match_flags: UnorderedMatcherRequireFlags,
        first: *const pair<UseCounterFeature, i32>,
        last: *const pair<UseCounterFeature, i32>,
    ) {
        (*this).match_flags = match_flags;
        VectorUseCounterFeaturePairAllocator::construct_with_first_first_use_counter_feature(
            &raw mut (*this).matchers,
            first,
            last,
        );
    }

    #[inline]
    pub unsafe fn to_use_counter_feature_map_matcher(
        ret: *mut Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature>,
        this: *const Self,
    ) {
        let p = rt::operator_new(size_of::<UnorderedElementsAreMatcherImplVtable<*const MapI32UseCounterFeature>>())
            as *mut UnorderedElementsAreMatcherImplVtable<*const MapI32UseCounterFeature>;
        <UnorderedElementsAreMatcherImplVtable<*const MapI32UseCounterFeature>>::construct(
            p,
            (*this).match_flags,
            VectorUseCounterFeaturePairAllocator::begin_const(&raw const (*this).matchers),
            VectorUseCounterFeaturePairAllocator::end_const(&raw const (*this).matchers),
        );
        Matcher::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::construct(
            ret,
            p as *const MatcherInterfaceVtable<*const MapI32UseCounterFeature>,
        );
    }
}

impl rt::Destroy for UnorderedElementsAreArrayMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedElementsAreArrayMatcher) { UnorderedElementsAreArrayMatcher::destroy(this) }
}

impl ElementsAreArrayMatcher<u8> {
    #[inline]
    pub unsafe fn construct_str(this: *mut Self, first: __wrap_iter<*const u8>, last: __wrap_iter<*const u8>) {
        VectorWasmType::construct_with_first_first_5::<__wrap_iter<*const u8>>(&raw mut (*this).matchers, first, last);
    }

    #[inline]
    pub unsafe fn to_u8_vector_matcher(ret: *mut Matcher<*const VectorWasmType, VectorWasmType>, this: *const Self) {
        let p = rt::operator_new(size_of::<ElementsAreMatcherImplU8>()) as *mut ElementsAreMatcherImplU8;
        ElementsAreMatcherImplU8::construct_u8_str(
            p,
            VectorWasmType::begin_const(&raw const (*this).matchers),
            VectorWasmType::end_const(&raw const (*this).matchers),
        );
        Matcher::<*const VectorWasmType, VectorWasmType>::construct(
            ret,
            p as *const MatcherInterfaceVtable<*const VectorWasmType>,
        );
    }
}

impl ElementsAreArrayMatcher<i32> {
    #[inline]
    pub unsafe fn to_i32_span_matcher(ret: *mut MatcherI32Span, this: *const Self) {
        let p = rt::operator_new(size_of::<ElementsAreMatcherImplI32>()) as *mut ElementsAreMatcherImplI32;
        ElementsAreMatcherImplI32::construct_i32_span_i32_ptr___wrap_iter(
            p,
            VectorI32Allocator::begin_const(&raw const (*this).matchers),
            VectorI32Allocator::end_const(&raw const (*this).matchers),
        );
        MatcherI32Span::construct(ret, p as *const MatcherInterfaceI32);
    }

    #[inline]
    pub unsafe fn to_i32_span_matcher_2(ret: *mut MatcherI32Span_2, this: *const Self) {
        let p = rt::operator_new(size_of::<ElementsAreMatcherImpl<*const span<i32>>>())
            as *mut ElementsAreMatcherImpl<*const span<i32>>;
        <ElementsAreMatcherImpl<*const span<i32>>>::construct_i32_span_i32_ptr___wrap_iter(
            p,
            VectorI32Allocator::begin_const(&raw const (*this).matchers),
            VectorI32Allocator::end_const(&raw const (*this).matchers),
        );
        MatcherI32Span_2::construct(ret, p as *const MatcherInterfaceVtable<*const span<i32>>);
    }

    #[inline]
    pub unsafe fn to_i32_vector_matcher(ret: *mut MatcherI32Vector, this: *const Self) {
        let p = rt::operator_new(size_of::<ElementsAreMatcherImpl<*const ConstVector<i32>>>())
            as *mut ElementsAreMatcherImpl<*const ConstVector<i32>>;
        <ElementsAreMatcherImpl<*const ConstVector<i32>>>::construct_i32_vector_i32_ptr_wrap_iter(
            p,
            VectorI32Allocator::begin_const(&raw const (*this).matchers),
            VectorI32Allocator::end_const(&raw const (*this).matchers),
        );
        MatcherI32Vector::construct(ret, p as *const MatcherInterfaceVtable<*const ConstVector<i32>>);
    }
}

impl ElementsAreArrayMatcher<u16> {
    #[inline]
    pub unsafe fn to_u16_vector_matcher(
        ret: *mut Matcher<*const VectorU16Allocator, VectorU16Allocator>,
        this: *const Self,
    ) {
        let p = rt::operator_new(size_of::<ElementsAreMatcherImplU16>()) as *mut ElementsAreMatcherImplU16;
        ElementsAreMatcherImplU16::construct_u16(
            p,
            VectorU16Allocator::begin_const(&raw const (*this).matchers),
            VectorU16Allocator::end_const(&raw const (*this).matchers),
        );
        Matcher::<*const VectorU16Allocator, VectorU16Allocator>::construct(
            ret,
            p as *const MatcherInterfaceVtable<*const VectorU16Allocator>,
        );
    }
}

impl ElementsAreArrayMatcher<*mut Node> {
    #[inline]
    pub unsafe fn to_node_inputs_matcher(ret: *mut Matcher<*const NodeInputs, NodeInputs>, this: *const Self) {
        let p =
            rt::operator_new(size_of::<ElementsAreMatcherImplNodeInputs>()) as *mut ElementsAreMatcherImplNodeInputs;
        ElementsAreMatcherImplNodeInputs::construct_node_inputs_node_ptr_ptr_wrap_iter(
            p,
            VectorNodePtrAllocator_2::begin_const(&raw const (*this).matchers),
            VectorNodePtrAllocator_2::end_const(&raw const (*this).matchers),
        );
        Matcher::<*const NodeInputs, NodeInputs>::construct(ret, p as *const MatcherInterfaceVtable<*const NodeInputs>);
    }
}

// elements_are_array(iterator_first, iterator_last)
// elements_are_array(pointer, count)
// elements_are_array(array)
// elements_are_array(container)
// elements_are_array({ e1, e2, ..., en })
//
// The elements_are_array() functions are like elements_are(...), except
// that they are given a homogeneous sequence rather than taking each
// element as a function argument. The sequence can be specified as an
// array, a pointer and count, a vector, an initializer list, or an
// STL iterator range. In each of these cases, the underlying sequence
// can be either a sequence of values or a sequence of matchers.
//
// All forms of elements_are_array() make a copy of the input matcher sequence.

#[inline]
pub unsafe fn elements_are_array_str(
    ret: *mut ElementsAreArrayMatcher<u8>,
    first: __wrap_iter<*const u8>,
    last: __wrap_iter<*const u8>,
) {
    ElementsAreArrayMatcher::<u8>::construct_str(ret, first, last);
}

#[inline]
pub unsafe fn elements_are_array(ret: *mut ElementsAreArrayMatcher<i32>, array: *const [i32; 3]) {
    elements_are_array_ptr::<i32>(ret, array as *const i32, 3);
}

// unordered_elements_are_array(iterator_first, iterator_last)
// unordered_elements_are_array(pointer, count)
// unordered_elements_are_array(array)
// unordered_elements_are_array(container)
// unordered_elements_are_array({ e1, e2, ..., en })
//
// unordered_elements_are_array() verifies that a bijective mapping onto a
// collection of matchers exists.
//
// The matchers can be specified as an array, a pointer and count, a container,
// an initializer list, or an STL iterator range. In each of these cases, the
// underlying matchers can be either values or matchers.

#[inline]
pub unsafe fn unordered_elements_are_array_ptr(
    ret: *mut UnorderedElementsAreArrayMatcher,
    first: *const pair<UseCounterFeature, i32>,
    last: *const pair<UseCounterFeature, i32>,
) {
    UnorderedElementsAreArrayMatcher::construct(ret, UnorderedMatcherRequire::EXACT_MATCH, first, last);
}

#[inline]
pub unsafe fn unordered_elements_are_array(
    ret: *mut UnorderedElementsAreArrayMatcher,
    xs: InitializerListUseCounterFeature,
) {
    unordered_elements_are_array_ptr(ret, xs.begin(), xs.end());
}

/// Creates a matcher that matches an object whose given field matches
/// 'matcher'.  For example,
///   Field(&Foo::number, ge(5))
/// matches a Foo object x if and only if x.number >= 5.
#[inline]
pub unsafe fn field(ret: *mut PolymorphicMatcher<FieldMatcher>, field: isize, matcher: EmbedderStackState) {
    {
        rt::temp!(t, Matcher<*const EmbedderStackState, EmbedderStackState>);
        rt::temp!(t_2, FieldMatcher);
        FieldMatcher::construct(t_2.p(), field, {
            matcher_cast::<
                Matcher<*const EmbedderStackState, EmbedderStackState>,
                EmbedderStackState,
                MatcherCastImpl<*const EmbedderStackState, EmbedderStackState>,
                true,
                0,
                (),
                (),
            >(t.p(), matcher);
            t.live()
        });
        make_polymorphic_matcher::<FieldMatcher>(ret, t_2.live());
    }
}

// String matchers.

/// Matches a string equal to str.
pub unsafe fn str_eq(ret: *mut PolymorphicMatcher<StrEqualityMatcher>, str_: *const i8) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, StrEqualityMatcher);
        StrEqualityMatcher::construct(
            t_2.p(),
            {
                <basic_string<i8>>::construct_with_s(t.p(), str_, rt::zeroed!(allocator<i8>));
                t.live()
            },
            true,
            true,
        );
        make_polymorphic_matcher::<StrEqualityMatcher>(ret, t_2.live());
    }
}

/// Creates a matcher that matches any string, std::string, or C string
/// that contains the given substring.
pub unsafe fn has_substr_str(ret: *mut PolymorphicMatcher<HasSubstrMatcher>, substring: *const i8) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, HasSubstrMatcher);
        HasSubstrMatcher::construct(t_2.p(), {
            <basic_string<i8>>::construct_with_s(t.p(), substring, rt::zeroed!(allocator<i8>));
            t.live()
        });
        make_polymorphic_matcher::<HasSubstrMatcher>(ret, t_2.live());
    }
}

pub unsafe fn has_substr_string(ret: *mut PolymorphicMatcher<HasSubstrMatcher>, substring: *const basic_string<i8>) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, HasSubstrMatcher);
        HasSubstrMatcher::construct(t_2.p(), {
            <basic_string<i8>>::construct_copy(t.p(), substring);
            t.live()
        });
        make_polymorphic_matcher::<HasSubstrMatcher>(ret, t_2.live());
    }
}

/// Matches a string that starts with 'prefix' (case-sensitive).
pub unsafe fn starts_with(ret: *mut PolymorphicMatcher<StartsWithMatcher>, prefix: *const [i8; 37]) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, StartsWithMatcher);
        StartsWithMatcher::construct(t_2.p(), {
            <basic_string<i8>>::construct_with_s(t.p(), prefix as *const i8, rt::zeroed!(allocator<i8>));
            t.live()
        });
        make_polymorphic_matcher::<StartsWithMatcher>(ret, t_2.live());
    }
}

// Matches an STL-style container or a native array that contains at
// least one element matching the given value or matcher.
//
// Examples:
//   ::std::set<int> page_ids;
//   page_ids.insert(3);
//   page_ids.insert(1);
//   EXPECT_THAT(page_ids, Contains(1));
//   EXPECT_THAT(page_ids, Contains(Gt(2)));
//   EXPECT_THAT(page_ids, not(Contains(4)));  // See below for times(0)
//
//   ::std::map<int, size_t> page_lengths;
//   page_lengths[1] = 100;
//   EXPECT_THAT(page_lengths,
//               Contains(::std::pair<const int, size_t>(1, 100)));
//
//   const char* user_ids[] = { "joe", "mike", "tom" };
//   EXPECT_THAT(user_ids, Contains(Eq(::std::string("tom"))));
//
// The matcher supports a modifier `times` that allows to check for arbitrary
// occurrences including testing for absence with times(0).
//
// Examples:
//   ::std::vector<int> ids;
//   ids.insert(1);
//   ids.insert(1);
//   ids.insert(3);
//   EXPECT_THAT(ids, Contains(1).times(2));      // 1 occurs 2 times
//   EXPECT_THAT(ids, Contains(2).times(0));      // 2 is not present
//   EXPECT_THAT(ids, Contains(3).times(ge(1)));  // 3 occurs at least once

#[inline]
pub unsafe fn contains(matcher: *mut Node) -> ContainsMatcher { ContainsMatcher::new(matcher) }

pub unsafe fn elements_are() -> ElementsAreMatcher<tuple_5> { ElementsAreMatcher::new(make_tuple()) }

pub unsafe fn elements_are_i32_i32(
    matchers: i32,
    matchers_2: i32,
    matchers_3: i32,
    matchers_4: i32,
) -> ElementsAreMatcher<TupleI32I32I32_4> {
    ElementsAreMatcher::new(make_tuple_9::<i32>(matchers, matchers_2, matchers_3, matchers_4))
}

pub unsafe fn elements_are_i32(
    matchers: i32,
    matchers_2: i32,
    matchers_3: i32,
) -> ElementsAreMatcher<TupleI32I32I32_5> {
    ElementsAreMatcher::new(make_tuple_11::<i32>(matchers, matchers_2, matchers_3))
}

pub unsafe fn elements_are_mutrtcvoid(matchers: *const *mut rt::c_void) -> ElementsAreMatcher<tuple<*mut rt::c_void>> {
    ElementsAreMatcher::new(make_tuple_mutrtcvoid(matchers))
}

pub unsafe fn elements_are_node_node_node(
    matchers: *mut Node,
    matchers_2: *mut Node,
    matchers_3: *mut Node,
    matchers_4: *mut Node,
    matchers_5: *mut Node,
) -> ElementsAreMatcher<TupleNodePtrNodeNode_2> {
    ElementsAreMatcher::new_2(&make_tuple_node_ptr(matchers, matchers_2, matchers_3, matchers_4, matchers_5))
}

pub unsafe fn elements_are_node_node(
    matchers: *mut Node,
    matchers_2: *mut Node,
    matchers_3: *mut Node,
    matchers_4: *mut Node,
) -> ElementsAreMatcher<TupleNodePtrNodeNode_3> {
    ElementsAreMatcher::new_2(&make_tuple_9::<*mut Node>(matchers, matchers_2, matchers_3, matchers_4))
}

pub unsafe fn elements_are_node(
    matchers: *mut Node,
    matchers_2: *mut Node,
    matchers_3: *mut Node,
) -> ElementsAreMatcher<TupleNodePtrNodeNode_4> {
    ElementsAreMatcher::new_2(&make_tuple_11::<*mut Node>(matchers, matchers_2, matchers_3))
}

pub unsafe fn unordered_elements_are_node_node(
    matchers: *mut Node,
    matchers_2: *mut Node,
    matchers_3: *mut Node,
) -> UnorderedElementsAreMatcher<TupleNodePtrNodeNode_4> {
    UnorderedElementsAreMatcher::<TupleNodePtrNodeNode_4>::from_node(&make_tuple_11::<*mut Node>(
        matchers, matchers_2, matchers_3,
    ))
}

pub unsafe fn unordered_elements_are_node(
    matchers: *mut Node,
    matchers_2: *mut Node,
) -> UnorderedElementsAreMatcherNode {
    UnorderedElementsAreMatcherNode::new(make_tuple_2::<*mut Node>(matchers, matchers_2))
}

pub unsafe fn unordered_elements_are(matchers: *mut Node) -> UnorderedElementsAreMatcher<tuple<*mut Node>> {
    UnorderedElementsAreMatcher::new(make_tuple_13::<*mut Node>(matchers))
}

/// Define variadic matcher versions.
pub unsafe fn all_of(
    ret: *mut VariadicMatcher<Matcher<*mut Node>>,
    matchers: *const Matcher<*mut Node>,
    matchers_2: *const Matcher<*mut Node>,
) {
    *ret = VariadicMatcher::<Matcher<*mut Node>>::new_all_of_matcher_impl(matchers, matchers_2);
}

pub unsafe fn any_of_string_ends_with_matcher_polymorphic_matcher(
    ret: *mut VariadicMatcherAnyOfMatcherImpl,
    matchers: *const PolymorphicMatcher<EndsWithMatcher>,
    matchers_2: *const PolymorphicMatcher<HasSubstrMatcher>,
    matchers_3: *const PolymorphicMatcher<HasSubstrMatcher>,
    matchers_4: *const PolymorphicMatcher<HasSubstrMatcher>,
) {
    VariadicMatcherAnyOfMatcherImpl::construct(ret, matchers, matchers_2, matchers_3, matchers_4);
}

pub unsafe fn any_of_string_has_substr_matcher_polymorphic_matcher(
    ret: *mut VariadicMatcher<PolymorphicMatcher<HasSubstrMatcher>>,
    matchers: *const PolymorphicMatcher<HasSubstrMatcher>,
    matchers_2: *const PolymorphicMatcher<HasSubstrMatcher>,
) {
    VariadicMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::construct(ret, matchers, matchers_2);
}
