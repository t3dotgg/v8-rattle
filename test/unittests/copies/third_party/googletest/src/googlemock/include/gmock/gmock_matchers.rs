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
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, back_insert_iterator, back_inserter, eq_wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::map::{MapConstIteratorI32UseCounterFeature, MapI32UseCounterFeature, ne_tree_const_iterator};
use crate::lib::memory::{allocator, default_delete, eq_unique_ptr, unique_ptr};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::span::span;
use crate::lib::string::{CharTraitsI8, eq, string};
use crate::lib::tree::TreeNodeI32UseCounterFeature;
use crate::lib::tuple::{
    TupleMatcher, TupleMatcherMatcher, TupleNodeMatcherNode, TupleNodeMatcherU32, TupleNodeNode,
    TupleStringEndsWithMatcher, TupleTask, TupleTaskMatcherF64, get_copy_0_3, get_copy_0_4, get_copy_0_5,
    get_copy_0_tuple, get_copy_0_tuple_2, get_copy_1_5, get_copy_1_tuple, get_copy_1_tuple_2, get_copy_2, get_copy_2_2,
    get_copy_2_3, get_copy_2_4, get_copy_2_5, get_copy_3_tuple, get_copy_4_tuple, get_copy_matcher_1,
    get_copy_matcher_tuple, get_copy_ptr_1, get_copy_tuple_4, get_copy_tuple_5, get_copy_tuple_7, make_tuple_11,
    make_tuple_12, make_tuple_14, make_tuple_4, tuple, tuple_0, tuple_1, tuple_1_2, tuple_1_4, tuple_2, tuple_4,
};
use crate::lib::type_traits::{false_type, integral_constant};
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::{integer_sequence_1, pair};
use crate::lib::vector::{
    VectorBasicBlock, VectorI32Matcher, VectorNodeMatcher, VectorNodeMatcher_2, VectorTryAbortResult, VectorU16Matcher,
    VectorU32Matcher, VectorU8Matcher, VectorUseCounterFeature, vector,
};
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::codegen::tnode::{Int32T, IntPtrT, TNode, Uint32T, UintPtrT};
use crate::src::compiler::node::{InputsConstIterator, Node, NodeInputs, NodeUses, UsesConstIterator};
use crate::src::compiler::schedule::BasicBlock;
use crate::src::copies::lib::tuple::{TupleI32I32, make_tuple};
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::objects::contexts::Context;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::swiss_hash_table_helpers::{BitMask, ne};
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::zone::zone_containers::{BasicBlockVector, NodeVector};
use crate::test_::common::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    universal_print_f64, universal_print_string,
};
use crate::test_::unittests::copies::lib::tuple::{
    TupleF32, TupleF64, TupleIsolateU32, TupleStringHasSubstrMatcher, TupleTryAbortResultEqMatcher, get_copy_f64_tuple,
    get_copy_u32_1, make_tuple_node,
};
use crate::test_::unittests::copies::src::objects::swiss_hash_table_helpers;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::StlContainerView;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers;
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    print_to_string_string, print_to_string_u8, universal_print_i8_ptr, universal_print_status,
};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::NativeArray;
use crate::testing::gmock_support::{
    BitEqMatcherP, BitEqMatcherPGmockImpl, IsNaNMatcher, IsNaNMatcherGmockImpl, IsStringMatcherP,
    IsStringMatcherPGmockImpl, IsUndefinedMatcher, IsUndefinedMatcherGmockImpl,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AnyOfMatcherImpl, AnyOfMatcherImplVtable, CastAndAppendTransform, ContainsMatcherImpl, ContainsMatcherImplVtable,
    ElementsAreArrayMatcher, ElementsAreMatcher, ElementsAreMatcherI32, ElementsAreMatcherImpl,
    ElementsAreMatcherImplString, ElementsAreMatcherImplU16, ElementsAreMatcherImplU32, ElementsAreMatcherImplU8,
    ElementsAreMatcherImplVtable, ElementsAreMatcherImplVtableString, ElementsAreMatcherImplVtableU16,
    ElementsAreMatcherImplVtableU32, ElementsAreMatcherImplVtableU8, ElementsAreMatcherNode, FloatingEqMatcherImpl,
    FloatingEqMatcherImplVtable, IsNullMatcher, MatchMatrix, MatcherBaseImpl, MatcherBaseImpl_2, MatcherCastImpl,
    MatcherCastImplI32Vector_3, MatcherCastImplImpl, MatcherCastImplImplVtable, MatcherCastImplMatcher_2,
    MatcherCastImplString, MatcherCastImplTask, MatcherCastImplU16, MatcherCastImplUseCounterFeature,
    PredicateFormatterFromMatcher, QuantifierMatcherImpl, QuantifierMatcherImplVtable, StringMatchResultListener,
    TransformTupleValuesHelperIterateOverTupleNodeMatcherMutrtcvoid0,
    TransformTupleValuesHelperIterateOverTupleNodeMatcherMutrtcvoid1,
    TransformTupleValuesHelperIterateOverTupleNodePtr0Vector, TransformTupleValuesHelperIterateOverTupleNodePtr1Vector,
    TransformTupleValuesHelperIterateOverTupleNodePtr2Vector, TransformTupleValuesHelperIterateOverTupleNodePtr3Vector,
    TransformTupleValuesHelperIterateOverTupleNodePtr4Vector,
    TransformTupleValuesHelperIterateOverTupleNodePtr5Matcher, TransformTupleValuesHelperIterateOverTupleString0,
    TransformTupleValuesHelperIterateOverTupleString1, TransformTupleValuesHelperNodeMatcher,
    TransformTupleValuesHelperNodePtrMutrtcvoid, TransformTupleValuesHelperString, TuplePrefix,
    UnorderedElementsAreMatcher, UnorderedElementsAreMatcherImpl, UnorderedElementsAreMatcherImplBase,
    UnorderedElementsAreMatcherImplVtable, UnorderedMatcherRequire, UnorderedMatcherRequireFlags, VariadicMatcher,
    VariadicMatcherAllOfMatcherImpl, case_insensitive_c_string_equals, elements_are_array_ptr,
    match_print_and_explain_const, matcher_cast, print_if_not_empty, safe_matcher_cast, transform_tuple_values,
    transform_tuple_values_2, transform_tuple_values_3, transform_tuple_values_4,
};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_more_matchers::IsEmptyMatcher;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    DummyMatchResultListener, EqMatcher, MatchResultListener, Matcher, MatcherBase, MatcherBaseTask,
    MatcherBaseUseCounterFeature, MatcherDescriberInterface, MatcherI32Span, MatcherInterface, MatcherString,
    MatcherStringVector, MatcherTask, MatcherU16, MatcherU32, MatcherU8, MatcherUseCounterFeature, MatcherUsize,
    PolymorphicMatcher, make_matcher, make_polymorphic_matcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    UniversalPrinter, print_to_string_2, print_to_string_5, print_to_string_ptr, universal_print, universal_print_2,
    universal_print_3, universal_print_ptr,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::Double;
use crate::third_party::inspector_protocol::crdtp::status::Status;

impl MatcherCastImpl<*const *mut i8, PolymorphicMatcher<StrEqualityMatcher>> {
    #[inline]
    pub unsafe fn cast_impl_i8(
        ret: *mut Matcher<*const *mut i8, *mut i8>,
        polymorphic_matcher_or_value: *const PolymorphicMatcher<StrEqualityMatcher>,
        p2: false_type,
        p3: false_type,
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
        p2: false_type,
        p3: false_type,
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

impl MatcherCastImpl<*const f64, BitEqMatcherP<f64, TupleF64>> {
    #[inline]
    pub unsafe fn cast_impl_f64(
        ret: *mut Matcher<*const f64, f64>,
        polymorphic_matcher_or_value: *const BitEqMatcherP<f64, TupleF64>,
        p2: false_type,
        p3: false_type,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        MatcherBaseImpl::<BitEqMatcherP<f64, TupleF64>, TupleF64>::to_f64_matcher(
            ret,
            polymorphic_matcher_or_value as *const MatcherBaseImpl<BitEqMatcherP<f64, TupleF64>, TupleF64>,
        );
    }
}

impl MatcherCastImpl<*const f64, IsNaNMatcher> {
    #[inline]
    pub unsafe fn cast_impl_f64(
        ret: *mut Matcher<*const f64, f64>,
        polymorphic_matcher_or_value: IsNaNMatcher,
        p2: false_type,
        p3: false_type,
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
        p2: false_type,
        p3: false_type,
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

impl MatcherCastImpl<*const i32, VariadicMatcher<TupleI32I32>> {
    #[inline]
    pub unsafe fn cast_impl_i32(
        ret: *mut Matcher<*const i32, i32>,
        polymorphic_matcher_or_value: *const VariadicMatcher<TupleI32I32>,
        p2: false_type,
        p3: false_type,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        VariadicMatcher::<TupleI32I32>::to_i32_matcher(ret, polymorphic_matcher_or_value);
    }
}

impl MatcherCastImpl<*const MapI32UseCounterFeature, UnorderedElementsAreArrayMatcher> {
    #[inline]
    pub unsafe fn cast_impl_use_counter_feature(
        ret: *mut Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature>,
        polymorphic_matcher_or_value: *const UnorderedElementsAreArrayMatcher,
        p2: false_type,
        p3: false_type,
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

impl MatcherCastImplTask {
    #[inline]
    pub unsafe fn cast_impl_task(
        ret: *mut MatcherTask,
        polymorphic_matcher_or_value: *const PolymorphicMatcher<IsNullMatcher>,
        p2: false_type,
        p3: false_type,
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

impl MatcherCastImpl<*const UnorderedSetString, PolymorphicMatcher<IsEmptyMatcher>> {
    #[inline]
    pub unsafe fn cast_impl_string_unordered_set(
        ret: *mut Matcher<*const UnorderedSetString, UnorderedSetString>,
        polymorphic_matcher_or_value: *const PolymorphicMatcher<IsEmptyMatcher>,
        p2: false_type,
        p3: false_type,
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

impl MatcherCastImplString {
    #[inline]
    pub unsafe fn cast_impl_string_vector(
        ret: *mut MatcherStringVector,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<tuple_1<*const i8>>,
        p2: false_type,
        p3: false_type,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        ElementsAreMatcher::<tuple_1<*const i8>>::to_string_vector_matcher(ret, polymorphic_matcher_or_value);
    }
}

impl MatcherCastImplU16 {
    #[inline]
    pub unsafe fn cast_impl_u16(
        ret: *mut MatcherU16,
        polymorphic_matcher_or_value: *const ElementsAreArrayMatcher<u16>,
        p2: false_type,
        p3: false_type,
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
        p2: false_type,
        p3: false_type,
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
        p2: false_type,
        p3: false_type,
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

impl MatcherCastImpl<*const [u32; 4], ElementsAreMatcherI32> {
    #[inline]
    pub unsafe fn cast_impl_u32_array(
        ret: *mut Matcher<*const [u32; 4], [u32; 4]>,
        polymorphic_matcher_or_value: *const ElementsAreMatcherI32,
        p2: false_type,
        p3: false_type,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        ElementsAreMatcherI32::to_u32_array_matcher(ret, polymorphic_matcher_or_value);
    }
}

impl MatcherCastImpl<*const Local<Value>, IsUndefinedMatcher> {
    #[inline]
    pub unsafe fn cast_impl_value(
        ret: *mut Matcher<*const Local<Value>, Local<Value>>,
        polymorphic_matcher_or_value: IsUndefinedMatcher,
        p2: false_type,
        p3: false_type,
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

impl MatcherCastImplI32Vector_3 {
    #[inline]
    pub unsafe fn cast_impl_i32_vector(
        ret: *mut Matcher<*const Vector<i32>, Vector<i32>>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<tuple<i32, i32, i32>>,
        p2: false_type,
        p3: false_type,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        ElementsAreMatcher::<tuple<i32, i32, i32>>::to_i32_vector_matcher_vector_2(ret, polymorphic_matcher_or_value);
    }
}

impl MatcherCastImpl<*const TryAbortResult, VariadicMatcher<TupleTryAbortResultEqMatcher>> {
    #[inline]
    pub unsafe fn cast_impl_try_abort_result(
        ret: *mut Matcher<*const TryAbortResult, TryAbortResult>,
        polymorphic_matcher_or_value: *const VariadicMatcher<TupleTryAbortResultEqMatcher>,
        p2: false_type,
        p3: false_type,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        VariadicMatcher::<TupleTryAbortResultEqMatcher>::to_try_abort_result_matcher(ret, polymorphic_matcher_or_value);
    }
}

impl MatcherCastImpl<*const NodeVector, ContainsMatcher> {
    #[inline]
    pub unsafe fn cast_impl_node_vector(
        ret: *mut Matcher<*const NodeVector, NodeVector>,
        polymorphic_matcher_or_value: ContainsMatcher,
        p2: false_type,
        p3: false_type,
    ) {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        ContainsMatcher::to_node_vector_matcher(ret, polymorphic_matcher_or_value);
    }
}

impl MatcherCastImpl<*const *mut Node, *mut rt::c_void> {
    #[inline]
    pub unsafe fn cast_impl_node(
        ret: *mut Matcher<*const *mut Node, *mut Node>,
        polymorphic_matcher_or_value: *const *mut rt::c_void,
        p2: false_type,
        p3: false_type,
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

impl MatcherCastImplImpl<*const TNode<Context>, Matcher<*mut Node>> {
    #[inline]
    pub unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const TNode<Context>>::new_context(),
            source_matcher: <Matcher<*mut Node>>::new_copy(source_matcher),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_CAST_IMPL_IMPL_CONTEXT_VTABLE);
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
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        <MatcherBase<*mut Node>>::describe_negation_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(MATCHER_CAST_IMPL_IMPL_CONTEXT_VTABLE);
        <Matcher<*mut Node>>::destroy(&raw mut (*this).source_matcher);
        MatcherInterface::<*const TNode<Context>>::destroy_context(
            this as *mut MatcherInterface<*const TNode<Context>>,
        );
    }
}

impl MatcherCastImplImpl<*const TNode<Int32T>, Matcher<*mut Node>> {
    #[inline]
    pub unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const TNode<Int32T>>::new_int32_t(),
            source_matcher: <Matcher<*mut Node>>::new_copy(source_matcher),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_CAST_IMPL_IMPL_INT32_T_VTABLE);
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
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        <MatcherBase<*mut Node>>::describe_negation_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(MATCHER_CAST_IMPL_IMPL_INT32_T_VTABLE);
        <Matcher<*mut Node>>::destroy(&raw mut (*this).source_matcher);
        MatcherInterface::<*const TNode<Int32T>>::destroy_int32_t(this as *mut MatcherInterface<*const TNode<Int32T>>);
    }
}

impl MatcherCastImplImpl<*const TNode<IntPtrT>, Matcher<*mut Node>> {
    #[inline]
    pub unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const TNode<IntPtrT>>::new_int_ptr_t(),
            source_matcher: <Matcher<*mut Node>>::new_copy(source_matcher),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_CAST_IMPL_IMPL_INT_PTR_T_VTABLE);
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
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        <MatcherBase<*mut Node>>::describe_negation_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(MATCHER_CAST_IMPL_IMPL_INT_PTR_T_VTABLE);
        <Matcher<*mut Node>>::destroy(&raw mut (*this).source_matcher);
        MatcherInterface::<*const TNode<IntPtrT>>::destroy_int_ptr_t(
            this as *mut MatcherInterface<*const TNode<IntPtrT>>,
        );
    }
}

impl MatcherCastImplImpl<*const TNode<Object>, Matcher<*mut Node>> {
    #[inline]
    pub unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const TNode<Object>>::new_object(),
            source_matcher: <Matcher<*mut Node>>::new_copy(source_matcher),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_CAST_IMPL_IMPL_OBJECT_VTABLE);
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
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        <MatcherBase<*mut Node>>::describe_negation_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(MATCHER_CAST_IMPL_IMPL_OBJECT_VTABLE);
        <Matcher<*mut Node>>::destroy(&raw mut (*this).source_matcher);
        MatcherInterface::<*const TNode<Object>>::destroy_object(this as *mut MatcherInterface<*const TNode<Object>>);
    }
}

impl MatcherCastImplImpl<*const TNode<Smi>, Matcher<*mut Node>> {
    #[inline]
    pub unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const TNode<Smi>>::new_smi(),
            source_matcher: <Matcher<*mut Node>>::new_copy(source_matcher),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_CAST_IMPL_IMPL_SMI_VTABLE);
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
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        <MatcherBase<*mut Node>>::describe_negation_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(MATCHER_CAST_IMPL_IMPL_SMI_VTABLE);
        <Matcher<*mut Node>>::destroy(&raw mut (*this).source_matcher);
        MatcherInterface::<*const TNode<Smi>>::destroy_smi(this as *mut MatcherInterface<*const TNode<Smi>>);
    }
}

impl MatcherCastImplImpl<*const TNode<Uint32T>, Matcher<*mut Node>> {
    #[inline]
    pub unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const TNode<Uint32T>>::new_uint32_t(),
            source_matcher: <Matcher<*mut Node>>::new_copy(source_matcher),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_CAST_IMPL_IMPL_UINT32_T_VTABLE);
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
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        <MatcherBase<*mut Node>>::describe_negation_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(MATCHER_CAST_IMPL_IMPL_UINT32_T_VTABLE);
        <Matcher<*mut Node>>::destroy(&raw mut (*this).source_matcher);
        MatcherInterface::<*const TNode<Uint32T>>::destroy_uint32_t(
            this as *mut MatcherInterface<*const TNode<Uint32T>>,
        );
    }
}

impl MatcherCastImplImpl<*const TNode<UintPtrT>, Matcher<*mut Node>> {
    #[inline]
    pub unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const TNode<UintPtrT>>::new_uint_ptr_t(),
            source_matcher: <Matcher<*mut Node>>::new_copy(source_matcher),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_CAST_IMPL_IMPL_UINT_PTR_T_VTABLE);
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
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        <MatcherBase<*mut Node>>::describe_negation_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(MATCHER_CAST_IMPL_IMPL_UINT_PTR_T_VTABLE);
        <Matcher<*mut Node>>::destroy(&raw mut (*this).source_matcher);
        MatcherInterface::<*const TNode<UintPtrT>>::destroy_uint_ptr_t(
            this as *mut MatcherInterface<*const TNode<UintPtrT>>,
        );
    }
}

impl MatcherCastImplImpl<*const Status, Matcher<Status>> {
    #[inline]
    pub unsafe fn new(source_matcher: *const Matcher<Status>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const Status>::new_status(),
            source_matcher: <Matcher<Status>>::new_copy(source_matcher),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_CAST_IMPL_IMPL_STATUS_VTABLE);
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
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        <MatcherBase<Status>>::describe_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        <MatcherBase<Status>>::describe_negation_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(MATCHER_CAST_IMPL_IMPL_STATUS_VTABLE);
        <Matcher<Status>>::destroy(&raw mut (*this).source_matcher);
        MatcherInterface::<*const Status>::destroy_status(this as *mut MatcherInterface<*const Status>);
    }
}

impl MatcherCastImplImpl<*const *mut Node, Matcher<*mut Node>> {
    #[inline]
    pub unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const *mut Node>::new_node(),
            source_matcher: <Matcher<*mut Node>>::new_copy(source_matcher),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(MATCHER_CAST_IMPL_IMPL_NODE_VTABLE);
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
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        <MatcherBase<*mut Node>>::describe_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        <MatcherBase<*mut Node>>::describe_negation_to(&raw const (*this).source_matcher.base, os);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(MATCHER_CAST_IMPL_IMPL_NODE_VTABLE);
        <Matcher<*mut Node>>::destroy(&raw mut (*this).source_matcher);
        MatcherInterface::<*const *mut Node>::destroy_node(this as *mut MatcherInterface<*const *mut Node>);
    }
}

pub static MATCHER_CAST_IMPL_IMPL_CONTEXT_VTABLE: rt::Const<(
    rt::VTable<MatcherCastImplImplVtable<*const TNode<Context>, Matcher<*mut Node>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherCastImplImplVtable::<*const TNode<Context>, Matcher<*mut Node>> {
        destroy: MatcherCastImplImpl::<*const TNode<Context>, Matcher<*mut Node>>::destroy,
        delete: |p0| unsafe {
            MatcherCastImplImpl::<*const TNode<Context>, Matcher<*mut Node>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherCastImplImpl::<*const TNode<Context>, Matcher<*mut Node>>::describe_to,
        describe_negation_to: MatcherCastImplImpl::<*const TNode<Context>, Matcher<*mut Node>>::describe_negation_to,
        match_and_explain: MatcherCastImplImpl::<*const TNode<Context>, Matcher<*mut Node>>::match_and_explain,
    },
},));

pub static MATCHER_CAST_IMPL_IMPL_INT32_T_VTABLE: rt::Const<(
    rt::VTable<MatcherCastImplImplVtable<*const TNode<Int32T>, Matcher<*mut Node>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherCastImplImplVtable::<*const TNode<Int32T>, Matcher<*mut Node>> {
        destroy: MatcherCastImplImpl::<*const TNode<Int32T>, Matcher<*mut Node>>::destroy,
        delete: |p0| unsafe {
            MatcherCastImplImpl::<*const TNode<Int32T>, Matcher<*mut Node>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherCastImplImpl::<*const TNode<Int32T>, Matcher<*mut Node>>::describe_to,
        describe_negation_to: MatcherCastImplImpl::<*const TNode<Int32T>, Matcher<*mut Node>>::describe_negation_to,
        match_and_explain: MatcherCastImplImpl::<*const TNode<Int32T>, Matcher<*mut Node>>::match_and_explain,
    },
},));

pub static MATCHER_CAST_IMPL_IMPL_INT_PTR_T_VTABLE: rt::Const<(
    rt::VTable<MatcherCastImplImplVtable<*const TNode<IntPtrT>, Matcher<*mut Node>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherCastImplImplVtable::<*const TNode<IntPtrT>, Matcher<*mut Node>> {
        destroy: MatcherCastImplImpl::<*const TNode<IntPtrT>, Matcher<*mut Node>>::destroy,
        delete: |p0| unsafe {
            MatcherCastImplImpl::<*const TNode<IntPtrT>, Matcher<*mut Node>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherCastImplImpl::<*const TNode<IntPtrT>, Matcher<*mut Node>>::describe_to,
        describe_negation_to: MatcherCastImplImpl::<*const TNode<IntPtrT>, Matcher<*mut Node>>::describe_negation_to,
        match_and_explain: MatcherCastImplImpl::<*const TNode<IntPtrT>, Matcher<*mut Node>>::match_and_explain,
    },
},));

pub static MATCHER_CAST_IMPL_IMPL_OBJECT_VTABLE: rt::Const<(
    rt::VTable<MatcherCastImplImplVtable<*const TNode<Object>, Matcher<*mut Node>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherCastImplImplVtable::<*const TNode<Object>, Matcher<*mut Node>> {
        destroy: MatcherCastImplImpl::<*const TNode<Object>, Matcher<*mut Node>>::destroy,
        delete: |p0| unsafe {
            MatcherCastImplImpl::<*const TNode<Object>, Matcher<*mut Node>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherCastImplImpl::<*const TNode<Object>, Matcher<*mut Node>>::describe_to,
        describe_negation_to: MatcherCastImplImpl::<*const TNode<Object>, Matcher<*mut Node>>::describe_negation_to,
        match_and_explain: MatcherCastImplImpl::<*const TNode<Object>, Matcher<*mut Node>>::match_and_explain,
    },
},));

pub static MATCHER_CAST_IMPL_IMPL_SMI_VTABLE: rt::Const<(
    rt::VTable<MatcherCastImplImplVtable<*const TNode<Smi>, Matcher<*mut Node>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherCastImplImplVtable::<*const TNode<Smi>, Matcher<*mut Node>> {
        destroy: MatcherCastImplImpl::<*const TNode<Smi>, Matcher<*mut Node>>::destroy,
        delete: |p0| unsafe {
            MatcherCastImplImpl::<*const TNode<Smi>, Matcher<*mut Node>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherCastImplImpl::<*const TNode<Smi>, Matcher<*mut Node>>::describe_to,
        describe_negation_to: MatcherCastImplImpl::<*const TNode<Smi>, Matcher<*mut Node>>::describe_negation_to,
        match_and_explain: MatcherCastImplImpl::<*const TNode<Smi>, Matcher<*mut Node>>::match_and_explain,
    },
},));

pub static MATCHER_CAST_IMPL_IMPL_UINT32_T_VTABLE: rt::Const<(
    rt::VTable<MatcherCastImplImplVtable<*const TNode<Uint32T>, Matcher<*mut Node>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherCastImplImplVtable::<*const TNode<Uint32T>, Matcher<*mut Node>> {
        destroy: MatcherCastImplImpl::<*const TNode<Uint32T>, Matcher<*mut Node>>::destroy,
        delete: |p0| unsafe {
            MatcherCastImplImpl::<*const TNode<Uint32T>, Matcher<*mut Node>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherCastImplImpl::<*const TNode<Uint32T>, Matcher<*mut Node>>::describe_to,
        describe_negation_to: MatcherCastImplImpl::<*const TNode<Uint32T>, Matcher<*mut Node>>::describe_negation_to,
        match_and_explain: MatcherCastImplImpl::<*const TNode<Uint32T>, Matcher<*mut Node>>::match_and_explain,
    },
},));

pub static MATCHER_CAST_IMPL_IMPL_UINT_PTR_T_VTABLE: rt::Const<(
    rt::VTable<MatcherCastImplImplVtable<*const TNode<UintPtrT>, Matcher<*mut Node>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherCastImplImplVtable::<*const TNode<UintPtrT>, Matcher<*mut Node>> {
        destroy: MatcherCastImplImpl::<*const TNode<UintPtrT>, Matcher<*mut Node>>::destroy,
        delete: |p0| unsafe {
            MatcherCastImplImpl::<*const TNode<UintPtrT>, Matcher<*mut Node>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherCastImplImpl::<*const TNode<UintPtrT>, Matcher<*mut Node>>::describe_to,
        describe_negation_to: MatcherCastImplImpl::<*const TNode<UintPtrT>, Matcher<*mut Node>>::describe_negation_to,
        match_and_explain: MatcherCastImplImpl::<*const TNode<UintPtrT>, Matcher<*mut Node>>::match_and_explain,
    },
},));

pub static MATCHER_CAST_IMPL_IMPL_STATUS_VTABLE: rt::Const<(
    rt::VTable<MatcherCastImplImplVtable<*const Status, Matcher<Status>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherCastImplImplVtable::<*const Status, Matcher<Status>> {
        destroy: MatcherCastImplImpl::<*const Status, Matcher<Status>>::destroy,
        delete: |p0| unsafe {
            MatcherCastImplImpl::<*const Status, Matcher<Status>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherCastImplImpl::<*const Status, Matcher<Status>>::describe_to,
        describe_negation_to: MatcherCastImplImpl::<*const Status, Matcher<Status>>::describe_negation_to,
        match_and_explain: MatcherCastImplImpl::<*const Status, Matcher<Status>>::match_and_explain,
    },
},));

pub static MATCHER_CAST_IMPL_IMPL_NODE_VTABLE: rt::Const<(
    rt::VTable<MatcherCastImplImplVtable<*const *mut Node, Matcher<*mut Node>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: MatcherCastImplImplVtable::<*const *mut Node, Matcher<*mut Node>> {
        destroy: MatcherCastImplImpl::<*const *mut Node, Matcher<*mut Node>>::destroy,
        delete: |p0| unsafe {
            MatcherCastImplImpl::<*const *mut Node, Matcher<*mut Node>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: MatcherCastImplImpl::<*const *mut Node, Matcher<*mut Node>>::describe_to,
        describe_negation_to: MatcherCastImplImpl::<*const *mut Node, Matcher<*mut Node>>::describe_negation_to,
        match_and_explain: MatcherCastImplImpl::<*const *mut Node, Matcher<*mut Node>>::match_and_explain,
    },
},));

impl MatcherBaseImpl_2<IsNaNMatcher> {
    #[inline]
    pub unsafe fn to_f64_matcher(ret: *mut Matcher<*const f64, f64>, this: Self) {
        // NOLINT(runtime/explicit)
        Matcher::<*const f64, f64>::construct_from_f64(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<IsNaNMatcherGmockImpl<*const f64>>())
                    as *mut IsNaNMatcherGmockImpl<*const f64>,
                IsNaNMatcherGmockImpl::<*const f64>::new(),
            ) as *const MatcherInterface<*const f64>,
        );
    }

    #[inline]
    pub unsafe fn to_f64_matcher_2(ret: *mut Matcher<f64>, this: Self) {
        // NOLINT(runtime/explicit)
        <Matcher<f64>>::construct_from_f64(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<IsNaNMatcherGmockImpl<f64>>()) as *mut IsNaNMatcherGmockImpl<f64>,
                IsNaNMatcherGmockImpl::<f64>::new(),
            ) as *const MatcherInterface<*const f64>,
        );
    }
}

impl MatcherBaseImpl_2<IsUndefinedMatcher> {
    #[inline]
    pub unsafe fn to_value_local_matcher(ret: *mut Matcher<*const Local<Value>, Local<Value>>, this: Self) {
        // NOLINT(runtime/explicit)
        Matcher::<*const Local<Value>, Local<Value>>::construct_from_value(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<IsUndefinedMatcherGmockImpl>()) as *mut IsUndefinedMatcherGmockImpl,
                IsUndefinedMatcherGmockImpl::new(),
            ) as *const MatcherInterface<*const Local<Value>>,
        );
    }
}

impl MatcherBaseImpl<BitEqMatcherP<f64, TupleF64>, TupleF64> {
    #[inline]
    pub unsafe fn to_f64_matcher(ret: *mut Matcher<*const f64, f64>, this: *const Self) {
        // NOLINT(runtime/explicit)
        Self::apply::<*const f64, f64, BitEqMatcherPGmockImpl<f64, *const f64>, f64>(
            ret,
            this,
            integer_sequence_1 { _empty: 0 },
        );
    }

    #[inline]
    pub unsafe fn to_f64_matcher_2(ret: *mut Matcher<f64>, this: *const Self) {
        // NOLINT(runtime/explicit)
        Self::apply::<f64, f64, BitEqMatcherPGmockImpl<f64, f64>, f64>(ret, this, integer_sequence_1 { _empty: 0 });
    }
}

impl MatcherBaseImpl<BitEqMatcherP<f32>, TupleF32> {
    #[inline]
    pub unsafe fn to_f32_matcher(ret: *mut Matcher<f32>, this: *const Self) {
        // NOLINT(runtime/explicit)
        Self::apply::<f32, f32, BitEqMatcherPGmockImpl<f32, f32>, f32>(ret, this, integer_sequence_1 { _empty: 0 });
    }
}

impl MatcherBaseImpl<IsStringMatcherP, tuple_1<*const i8>> {
    #[inline]
    pub unsafe fn apply_value(
        ret: *mut Matcher<*const Local<Value>, Local<Value>>,
        this: *const Self,
        p1: integer_sequence_1,
    ) {
        Matcher::<*const Local<Value>, Local<Value>>::construct_from_value(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<IsStringMatcherPGmockImpl>()) as *mut IsStringMatcherPGmockImpl,
                IsStringMatcherPGmockImpl::new(*get_copy_tuple_4::<i8>(&raw const (*this).params)),
            ) as *const MatcherInterface<*const Local<Value>>,
        );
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
        rt::temp!(t, string);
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
        rt::temp!(t, string);
        StringMatchResultListener::str(t.p(), inner_listener);
        print_if_not_empty(t.live(), MatchResultListener::stream(listener));
    }
    match_
}

pub unsafe fn match_print_and_explain_string(
    value: *const string,
    matcher: *const MatcherString,
    listener: *mut MatchResultListener,
) -> bool {
    if !MatchResultListener::is_interested(listener) {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return MatcherBase::<*const string, string>::matches(
            matcher as *const MatcherBase<*const string, string>,
            value,
        );
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = MatcherBase::<*const string, string>::match_and_explain(
        matcher as *const MatcherBase<*const string, string>,
        value,
        inner_listener as *mut MatchResultListener,
    );
    universal_print_string(value, MatchResultListener::stream(listener));
    {
        rt::temp!(t, string);
        StringMatchResultListener::str(t.p(), inner_listener);
        print_if_not_empty(t.live(), MatchResultListener::stream(listener));
    }
    match_
}

pub unsafe fn match_print_and_explain_task(
    value: *const unique_ptr<Task, default_delete<Task>>,
    matcher: *const MatcherTask,
    listener: *mut MatchResultListener,
) -> bool {
    if !MatchResultListener::is_interested(listener) {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return MatcherBaseTask::matches(matcher as *const MatcherBaseTask, value);
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = MatcherBaseTask::match_and_explain(
        matcher as *const MatcherBaseTask,
        value,
        inner_listener as *mut MatchResultListener,
    );
    universal_print_3::<unique_ptr<Task, default_delete<Task>>, Task, default_delete<Task>>(
        value,
        MatchResultListener::stream(listener),
    );
    {
        rt::temp!(t, string);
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
        rt::temp!(t, string);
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
        rt::temp!(t, string);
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
    pub unsafe fn matches(matcher_tuple: *const TupleTaskMatcherF64, value_tuple: *const TupleTask) -> bool {
        TuplePrefix::<2>::matches::<unique_ptr<Task, default_delete<Task>>, f64, *const SourceLocation, SourceLocation>(
            matcher_tuple,
            value_tuple,
        ) && MatcherBase::<*const SourceLocation, SourceLocation>::matches(
            get_copy_2_3::<
                Matcher<unique_ptr<Task, default_delete<Task>>>,
                Matcher<f64>,
                Matcher<*const SourceLocation, SourceLocation>,
                48,
            >(matcher_tuple) as *const MatcherBase<*const SourceLocation, SourceLocation>,
            get_copy_2_4::<unique_ptr<Task, default_delete<Task>>, f64, *const SourceLocation>(value_tuple),
        )
    }

    #[inline]
    pub unsafe fn matches_3(
        matcher_tuple: *const TupleNodeMatcherU32,
        value_tuple: *const tuple<*mut Node, *mut Node, u32>,
    ) -> bool {
        TuplePrefix::<2>::matches::<*mut Node, *mut Node, u32, u32>(matcher_tuple, value_tuple)
            && <MatcherBase<u32>>::matches(
                get_copy_2_3::<Matcher<*mut Node>, Matcher<*mut Node>, Matcher<u32>, 48>(matcher_tuple)
                    as *const MatcherBase<u32>,
                get_copy_2_2::<*mut Node, *mut Node, u32>(value_tuple),
            )
    }

    /// TuplePrefix<N>::ExplainMatchFailuresTo(matchers, values, os)
    /// describes failures in matching the first N fields of matchers
    /// against the first N fields of values.  If there is no failure,
    /// nothing will be streamed to os.
    #[inline]
    pub unsafe fn explain_match_failures_to(
        matchers: *const TupleTaskMatcherF64,
        values: *const TupleTask,
        os: *mut ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<2>::explain_match_failures_to_task(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<*const SourceLocation, SourceLocation>,
            matcher = Matcher::<*const SourceLocation, SourceLocation>::new_copy(get_copy_2_3::<
                Matcher<unique_ptr<Task, default_delete<Task>>>,
                Matcher<f64>,
                Matcher<*const SourceLocation, SourceLocation>,
                48,
            >(matchers))
        );
        let value = get_copy_2_4::<unique_ptr<Task, default_delete<Task>>, f64, *const SourceLocation>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !MatcherBase::<*const SourceLocation, SourceLocation>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 3 - 1), c": ".as_ptr());
            MatcherBase::<*const SourceLocation, SourceLocation>::describe_to(
                get_copy_2_3::<
                    Matcher<unique_ptr<Task, default_delete<Task>>>,
                    Matcher<f64>,
                    Matcher<*const SourceLocation, SourceLocation>,
                    48,
                >(matchers) as *const MatcherBase<*const SourceLocation, SourceLocation>,
                os,
            );
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_2::<SourceLocation, UniversalPrinter>(*value, os);
            {
                rt::temp!(t, string);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_node_matcher_3(
        matchers: *const TupleNodeMatcherU32,
        values: *const tuple<*mut Node, *mut Node, u32>,
        os: *mut ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<2>::explain_match_failures_to_node_matcher_2(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<u32>,
            matcher = <Matcher<u32>>::new_copy(
                get_copy_2_3::<Matcher<*mut Node>, Matcher<*mut Node>, Matcher<u32>, 48>(matchers)
            )
        );
        let value = get_copy_2_2::<*mut Node, *mut Node, u32>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<u32>>::match_and_explain(&raw const matcher.base, value, listener as *mut MatchResultListener)
        {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 3 - 1), c": ".as_ptr());
            <MatcherBase<u32>>::describe_to(
                get_copy_2_3::<Matcher<*mut Node>, Matcher<*mut Node>, Matcher<u32>, 48>(matchers)
                    as *const MatcherBase<u32>,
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
                rt::temp!(t, string);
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
        matchers: *const TupleMatcher<Matcher<f64>>,
        values: *const TupleF64,
        os: *mut ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(Matcher<f64>, matcher = <Matcher<f64>>::new_copy(get_copy_matcher_tuple::<f64>(matchers)));
        let value = get_copy_f64_tuple(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<f64>>::match_and_explain(&raw const matcher.base, value, listener as *mut MatchResultListener)
        {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            <MatcherBase<f64>>::describe_to(get_copy_matcher_tuple::<f64>(matchers) as *const MatcherBase<f64>, os);
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_f64(*value, os);
            {
                rt::temp!(t, string);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_task(
        matchers: *const TupleTaskMatcherF64,
        values: *const TupleTask,
        os: *mut ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<unique_ptr<Task, default_delete<Task>>>,
            matcher = <Matcher<unique_ptr<Task, default_delete<Task>>>>::new_copy(get_copy_0_tuple_2::<
                Matcher<unique_ptr<Task, default_delete<Task>>>,
                Matcher<f64>,
                Matcher<*const SourceLocation, SourceLocation>,
            >(matchers))
        );
        let value = get_copy_0_tuple::<unique_ptr<Task, default_delete<Task>>, f64, *const SourceLocation>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<unique_ptr<Task, default_delete<Task>>>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            <MatcherBase<unique_ptr<Task, default_delete<Task>>>>::describe_to(
                get_copy_0_tuple_2::<
                    Matcher<unique_ptr<Task, default_delete<Task>>>,
                    Matcher<f64>,
                    Matcher<*const SourceLocation, SourceLocation>,
                >(matchers) as *const MatcherBase<unique_ptr<Task, default_delete<Task>>>,
                os,
            );
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_3::<unique_ptr<Task, default_delete<Task>>, Task, default_delete<Task>>(value, os);
            {
                rt::temp!(t, string);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_usize(
        matchers: *const TupleMatcher<Matcher<usize>>,
        values: *const tuple_1_4,
        os: *mut ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(Matcher<usize>, matcher = <Matcher<usize>>::new_copy(get_copy_matcher_tuple::<usize>(matchers)));
        let value = get_copy_tuple_5(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<usize>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            <MatcherBase<usize>>::describe_to(
                get_copy_matcher_tuple::<usize>(matchers) as *const MatcherBase<usize>,
                os,
            );
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print::<usize>(*value, os);
            {
                rt::temp!(t, string);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_node_matcher_1(
        matchers: *const TupleNodeMatcherU32,
        values: *const tuple<*mut Node, *mut Node, u32>,
        os: *mut ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<*mut Node>,
            matcher = <Matcher<*mut Node>>::new_copy(get_copy_0_tuple_2::<
                Matcher<*mut Node>,
                Matcher<*mut Node>,
                Matcher<u32>,
            >(matchers))
        );
        let value = get_copy_0_tuple::<*mut Node, *mut Node, u32>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<*mut Node>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            <MatcherBase<*mut Node>>::describe_to(
                get_copy_0_tuple_2::<Matcher<*mut Node>, Matcher<*mut Node>, Matcher<u32>>(matchers)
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
                rt::temp!(t, string);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_node_matcher_1_2(
        matchers: *const TupleNodeMatcherNode,
        values: *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
        os: *mut ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<*mut Node>,
            matcher = <Matcher<*mut Node>>::new_copy(get_copy_0_4::<
                Matcher<*mut Node>,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
            >(matchers))
        );
        let value = get_copy_0_3::<*mut Node, *mut Node, *mut Node, *mut Node>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<*mut Node>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            <MatcherBase<*mut Node>>::describe_to(
                get_copy_0_4::<Matcher<*mut Node>, Matcher<*mut Node>, Matcher<*mut Node>, Matcher<*mut Node>>(matchers)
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
                rt::temp!(t, string);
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
        matchers: *const TupleTaskMatcherF64,
        values: *const TupleTask,
        os: *mut ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<1>::explain_match_failures_to_task(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<f64>,
            matcher = <Matcher<f64>>::new_copy(get_copy_1_tuple_2::<
                Matcher<unique_ptr<Task, default_delete<Task>>>,
                Matcher<f64>,
                Matcher<*const SourceLocation, SourceLocation>,
            >(matchers))
        );
        let value = get_copy_1_tuple::<unique_ptr<Task, default_delete<Task>>, f64, *const SourceLocation>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<f64>>::match_and_explain(&raw const matcher.base, value, listener as *mut MatchResultListener)
        {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 2 - 1), c": ".as_ptr());
            <MatcherBase<f64>>::describe_to(
                get_copy_1_tuple_2::<
                    Matcher<unique_ptr<Task, default_delete<Task>>>,
                    Matcher<f64>,
                    Matcher<*const SourceLocation, SourceLocation>,
                >(matchers) as *const MatcherBase<f64>,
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
                rt::temp!(t, string);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_isolate_matcher(
        matchers: *const TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>,
        values: *const TupleIsolateU32,
        os: *mut ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<1>::explain_match_failures_to::<Isolate, u32, TupleIsolateU32>(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<u32>,
            matcher = <Matcher<u32>>::new_copy(get_copy_matcher_1::<*mut Isolate, u32, u32>(matchers))
        );
        let value = get_copy_u32_1(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<u32>>::match_and_explain(&raw const matcher.base, value, listener as *mut MatchResultListener)
        {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 2 - 1), c": ".as_ptr());
            <MatcherBase<u32>>::describe_to(
                get_copy_matcher_1::<*mut Isolate, u32, u32>(matchers) as *const MatcherBase<u32>,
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
                rt::temp!(t, string);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_node_matcher_2(
        matchers: *const TupleNodeMatcherU32,
        values: *const tuple<*mut Node, *mut Node, u32>,
        os: *mut ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<1>::explain_match_failures_to_node_matcher_1(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<*mut Node>,
            matcher = <Matcher<*mut Node>>::new_copy(get_copy_1_tuple_2::<
                Matcher<*mut Node>,
                Matcher<*mut Node>,
                Matcher<u32>,
            >(matchers))
        );
        let value = get_copy_1_tuple::<*mut Node, *mut Node, u32>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<*mut Node>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 2 - 1), c": ".as_ptr());
            <MatcherBase<*mut Node>>::describe_to(
                get_copy_1_tuple_2::<Matcher<*mut Node>, Matcher<*mut Node>, Matcher<u32>>(matchers)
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
                rt::temp!(t, string);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn explain_match_failures_to_node_matcher_2_2(
        matchers: *const TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>,
        values: *const tuple_2<*mut Node, *mut Node>,
        os: *mut ostream,
    ) {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<1>::explain_match_failures_to::<Node, *mut Node, tuple_2<*mut Node, *mut Node>>(
            matchers, values, os,
        );
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<*mut Node>,
            matcher = <Matcher<*mut Node>>::new_copy(get_copy_matcher_1::<*mut Node, *mut Node, *mut Node>(matchers))
        );
        let value = get_copy_ptr_1::<Node>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<*mut Node>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 2 - 1), c": ".as_ptr());
            <MatcherBase<*mut Node>>::describe_to(
                get_copy_matcher_1::<*mut Node, *mut Node, *mut Node>(matchers) as *const MatcherBase<*mut Node>,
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
                rt::temp!(t, string);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }
}

impl TransformTupleValuesHelperIterateOverTupleString1 {
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<*const string>,
        t: *const tuple_1<*const i8>,
        mut out: back_insert_iterator<vector<MatcherString, allocator<MatcherString>>>,
    ) -> back_insert_iterator<vector<MatcherString, allocator<MatcherString>>> {
        {
            rt::temp!(t_2, MatcherString);
            CastAndAppendTransform::<*const string>::call::<MatcherString, *const i8, *const i8>(
                t_2.p(),
                f,
                *get_copy_tuple_4::<i8>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<MatcherString, allocator<MatcherString>>>::assign(
                back_insert_iterator::<vector<MatcherString, allocator<MatcherString>>>::deref(
                    &mut back_insert_iterator::<vector<MatcherString, allocator<MatcherString>>>::post_inc(
                        &raw mut out,
                        0,
                    ),
                ),
                a,
            );
        }
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleString0).call(f, t, out)
    }
}

impl TransformTupleValuesHelperIterateOverTupleNodeMatcherMutrtcvoid1 {
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<*const *mut Node>,
        t: *const tuple_1_2<*mut rt::c_void>,
        mut out: back_insert_iterator<VectorNodeMatcher_2>,
    ) -> back_insert_iterator<VectorNodeMatcher_2> {
        {
            rt::temp!(t_2, Matcher<*const *mut Node, *mut Node>);
            CastAndAppendTransform::<*const *mut Node>::call::<
                Matcher<*const *mut Node, *mut Node>,
                *const *mut rt::c_void,
                *mut rt::c_void,
            >(t_2.p(), f, get_copy_tuple_7::<rt::c_void>(t));
            let a = t_2.live();
            back_insert_iterator::<VectorNodeMatcher_2>::assign(
                back_insert_iterator::<VectorNodeMatcher_2>::deref(
                    &mut back_insert_iterator::<VectorNodeMatcher_2>::post_inc(&raw mut out, 0),
                ),
                a,
            );
        }
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleNodeMatcherMutrtcvoid0).call(f, t, out)
    }
}

impl TransformTupleValuesHelperIterateOverTupleNodePtr1Vector {
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<*const *mut Node>,
        t: *const TupleNodeNode,
        mut out: back_insert_iterator<VectorNodeMatcher_2>,
    ) -> back_insert_iterator<VectorNodeMatcher_2> {
        {
            rt::temp!(t_2, Matcher<*const *mut Node, *mut Node>);
            CastAndAppendTransform::<*const *mut Node>::call::<
                Matcher<*const *mut Node, *mut Node>,
                *mut Node,
                *mut Node,
            >(t_2.p(), f, *get_copy_4_tuple::<*mut Node, *mut Node, *mut Node, *mut Node, *mut Node>(t));
            let a = t_2.live();
            back_insert_iterator::<VectorNodeMatcher_2>::assign(
                back_insert_iterator::<VectorNodeMatcher_2>::deref(
                    &mut back_insert_iterator::<VectorNodeMatcher_2>::post_inc(&raw mut out, 0),
                ),
                a,
            );
        }
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleNodePtr0Vector).call(f, t, out)
    }
}

impl TransformTupleValuesHelperIterateOverTupleNodePtr2Vector {
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<*const *mut Node>,
        t: *const TupleNodeNode,
        mut out: back_insert_iterator<VectorNodeMatcher_2>,
    ) -> back_insert_iterator<VectorNodeMatcher_2> {
        {
            rt::temp!(t_2, Matcher<*const *mut Node, *mut Node>);
            CastAndAppendTransform::<*const *mut Node>::call::<
                Matcher<*const *mut Node, *mut Node>,
                *mut Node,
                *mut Node,
            >(t_2.p(), f, *get_copy_3_tuple::<*mut Node, *mut Node, *mut Node, *mut Node, *mut Node>(t));
            let a = t_2.live();
            back_insert_iterator::<VectorNodeMatcher_2>::assign(
                back_insert_iterator::<VectorNodeMatcher_2>::deref(
                    &mut back_insert_iterator::<VectorNodeMatcher_2>::post_inc(&raw mut out, 0),
                ),
                a,
            );
        }
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleNodePtr1Vector).call(f, t, out)
    }
}

impl TransformTupleValuesHelperIterateOverTupleNodePtr3Vector {
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<*const *mut Node>,
        t: *const TupleNodeNode,
        mut out: back_insert_iterator<VectorNodeMatcher_2>,
    ) -> back_insert_iterator<VectorNodeMatcher_2> {
        {
            rt::temp!(t_2, Matcher<*const *mut Node, *mut Node>);
            CastAndAppendTransform::<*const *mut Node>::call::<
                Matcher<*const *mut Node, *mut Node>,
                *mut Node,
                *mut Node,
            >(t_2.p(), f, *get_copy_2_5::<*mut Node, *mut Node, *mut Node, *mut Node, *mut Node>(t));
            let a = t_2.live();
            back_insert_iterator::<VectorNodeMatcher_2>::assign(
                back_insert_iterator::<VectorNodeMatcher_2>::deref(
                    &mut back_insert_iterator::<VectorNodeMatcher_2>::post_inc(&raw mut out, 0),
                ),
                a,
            );
        }
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleNodePtr2Vector).call(f, t, out)
    }
}

impl TransformTupleValuesHelperIterateOverTupleNodePtr4Vector {
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<*const *mut Node>,
        t: *const TupleNodeNode,
        mut out: back_insert_iterator<VectorNodeMatcher_2>,
    ) -> back_insert_iterator<VectorNodeMatcher_2> {
        {
            rt::temp!(t_2, Matcher<*const *mut Node, *mut Node>);
            CastAndAppendTransform::<*const *mut Node>::call::<
                Matcher<*const *mut Node, *mut Node>,
                *mut Node,
                *mut Node,
            >(t_2.p(), f, *get_copy_1_5::<*mut Node, *mut Node, *mut Node, *mut Node, *mut Node>(t));
            let a = t_2.live();
            back_insert_iterator::<VectorNodeMatcher_2>::assign(
                back_insert_iterator::<VectorNodeMatcher_2>::deref(
                    &mut back_insert_iterator::<VectorNodeMatcher_2>::post_inc(&raw mut out, 0),
                ),
                a,
            );
        }
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleNodePtr3Vector).call(f, t, out)
    }
}

impl TransformTupleValuesHelperIterateOverTupleNodePtr5Matcher {
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<*const *mut Node>,
        t: *const TupleNodeNode,
        mut out: back_insert_iterator<VectorNodeMatcher_2>,
    ) -> back_insert_iterator<VectorNodeMatcher_2> {
        {
            rt::temp!(t_2, Matcher<*const *mut Node, *mut Node>);
            CastAndAppendTransform::<*const *mut Node>::call::<
                Matcher<*const *mut Node, *mut Node>,
                *mut Node,
                *mut Node,
            >(t_2.p(), f, *get_copy_0_5::<*mut Node, *mut Node, *mut Node, *mut Node, *mut Node>(t));
            let a = t_2.live();
            back_insert_iterator::<VectorNodeMatcher_2>::assign(
                back_insert_iterator::<VectorNodeMatcher_2>::deref(
                    &mut back_insert_iterator::<VectorNodeMatcher_2>::post_inc(&raw mut out, 0),
                ),
                a,
            );
        }
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleNodePtr4Vector).call(f, t, out)
    }
}

impl TransformTupleValuesHelperString {
    /// For each member of tuple 't', taken in order, evaluates '*out++ = f(t)'.
    /// Returns the final value of 'out' in case the caller needs it.
    #[inline]
    pub unsafe fn run(
        f: CastAndAppendTransform<*const string>,
        t: *const tuple_1<*const i8>,
        out: back_insert_iterator<vector<MatcherString, allocator<MatcherString>>>,
    ) -> back_insert_iterator<vector<MatcherString, allocator<MatcherString>>> {
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleString1).call(f, t, out)
    }
}

impl TransformTupleValuesHelperNodePtrMutrtcvoid {
    #[inline]
    pub unsafe fn run(
        f: CastAndAppendTransform<*const *mut Node>,
        t: *const tuple_1_2<*mut rt::c_void>,
        out: back_insert_iterator<VectorNodeMatcher_2>,
    ) -> back_insert_iterator<VectorNodeMatcher_2> {
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleNodeMatcherMutrtcvoid1).call(f, t, out)
    }
}

impl TransformTupleValuesHelperNodeMatcher {
    #[inline]
    pub unsafe fn run(
        f: CastAndAppendTransform<*const *mut Node>,
        t: *const TupleNodeNode,
        out: back_insert_iterator<VectorNodeMatcher_2>,
    ) -> back_insert_iterator<VectorNodeMatcher_2> {
        rt::zeroed!(TransformTupleValuesHelperIterateOverTupleNodePtr5Matcher).call(f, t, out)
    }
}

/// Successively invokes 'f(element)' on each element of the tuple 't',
/// appending each result to the 'out' iterator. Returns the final value
/// of 'out'.
pub unsafe fn transform_tuple_values_mutrtcvoid(
    f: CastAndAppendTransform<*const *mut Node>,
    t: *const tuple_1_2<*mut rt::c_void>,
    out: back_insert_iterator<VectorNodeMatcher_2>,
) -> back_insert_iterator<VectorNodeMatcher_2> {
    TransformTupleValuesHelperNodePtrMutrtcvoid::run(f, t, out)
}

pub unsafe fn transform_tuple_values_node(
    f: CastAndAppendTransform<*const *mut Node>,
    t: *const TupleNodeNode,
    out: back_insert_iterator<VectorNodeMatcher_2>,
) -> back_insert_iterator<VectorNodeMatcher_2> {
    TransformTupleValuesHelperNodeMatcher::run(f, t, out)
}

impl IsNullMatcher {
    #[inline]
    pub unsafe fn match_and_explain_task(
        self,
        p: unique_ptr<Task, default_delete<Task>>,
        p2: *mut MatchResultListener,
    ) -> bool {
        eq_unique_ptr::<Task, default_delete<Task>>(p, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn match_and_explain_node(self, p: *mut Node, p2: *mut MatchResultListener) -> bool { p.is_null() }
}

/// String comparison for narrow or wide strings that can have embedded NUL
/// characters.
pub unsafe fn case_insensitive_string_equals(s1: *const string, s2: *const string) -> bool {
    // Are the heads equal?
    if !case_insensitive_c_string_equals(string::c_str(s1), string::c_str(s2)) {
        return false;
    }
    // Skip the equal heads.
    let nul: i8 = 0;
    let i1 = string::find_2(s1, nul, 0);
    let i2 = string::find_2(s2, nul, 0);
    // Are we at the end of either s1 or s2?
    if i1 == usize::MAX || i2 == usize::MAX {
        return i1 == i2;
    }
    // Are the tails equal?
    {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        string::substr(t.p(), s1, i1 + 1, usize::MAX);
        case_insensitive_string_equals(t.live(), {
            string::substr(t_2.p(), s2, i2 + 1, usize::MAX);
            t_2.live()
        })
    }
}

// String matchers.

/// Implements equality-based string matchers like str_eq, StrCaseNe, and etc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrEqualityMatcher {
    pub string: string,
    pub expect_eq: bool,
    pub case_sensitive: bool,
}

impl StrEqualityMatcher {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            string: string::new_copy(&raw const (*other).string),
            expect_eq: (*other).expect_eq,
            case_sensitive: (*other).case_sensitive,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            string: string::new_copy(&raw const (*other).string),
            expect_eq: (*other).expect_eq,
            case_sensitive: (*other).case_sensitive,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).string); }

    #[inline]
    pub unsafe fn new(str_: *mut string, expect_eq: bool, case_sensitive: bool) -> Self {
        Self { string: string::new_move(str_), expect_eq, case_sensitive }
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
        Self::match_and_explain_string(this, &rt::scoped(string::with_s(s, rt::zeroed!(allocator<i8>))).0, listener)
    }

    /// Matches anything that can convert to StringType.
    ///
    /// This is a template, not just a plain function with const StringType&,
    /// because StringView has some interfering non-explicit constructors.
    #[inline]
    pub unsafe fn match_and_explain_string(this: *const Self, s: *const string, p2: *mut MatchResultListener) -> bool {
        rt::scoped!(string, s2 = string::new_copy(s));
        let eq: bool = if (*this).case_sensitive {
            crate::lib::string::eq(&raw const s2, &raw const (*this).string)
        } else {
            case_insensitive_string_equals(&raw const s2, &raw const (*this).string)
        };
        (*this).expect_eq == eq
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        Self::describe_to_helper(this, (*this).expect_eq, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        Self::describe_to_helper(this, !(*this).expect_eq, os);
    }

    #[inline]
    pub unsafe fn describe_to_helper(this: *const Self, expect_eq: bool, os: *mut ostream) {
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
    pub substring: string,
}

impl HasSubstrMatcher {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { substring: string::new_copy(&raw const (*other).substring) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { substring: string::new_copy(&raw const (*other).substring) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).substring); }

    #[inline]
    pub unsafe fn new(substring: *const string) -> Self { Self { substring: string::new_copy(substring) } }

    /// Matches anything that can convert to StringType.
    ///
    /// This is a template, not just a plain function with const StringType&,
    /// because StringView has some interfering non-explicit constructors.
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, s: *const string, p2: *mut MatchResultListener) -> bool {
        string::find(&rt::scoped(string::new_copy(s)).0, &raw const (*this).substring, 0) != usize::MAX
    }

    /// Describes what this matcher matches.
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        print_str(os, c"has substring ".as_ptr());
        universal_print_string(&raw const (*this).substring, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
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
    pub prefix: string,
}

impl StartsWithMatcher {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self { Self { prefix: string::new_copy(&raw const (*other).prefix) } }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self { Self { prefix: string::new_copy(&raw const (*other).prefix) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).prefix); }

    #[inline]
    pub unsafe fn new(prefix: *const string) -> Self { Self { prefix: string::new_copy(prefix) } }

    /// Matches anything that can convert to StringType.
    ///
    /// This is a template, not just a plain function with const StringType&,
    /// because StringView has some interfering non-explicit constructors.
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, s: *const string, p2: *mut MatchResultListener) -> bool {
        rt::scoped!(string, s2 = string::new_copy(s));
        {
            rt::temp!(t, string);
            string::length(&raw const s2) >= string::length(&raw const (*this).prefix)
                && eq(
                    {
                        string::substr(t.p(), &raw const s2, 0, string::length(&raw const (*this).prefix));
                        t.live()
                    },
                    &raw const (*this).prefix,
                )
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        print_str(os, c"starts with ".as_ptr());
        universal_print_string(&raw const (*this).prefix, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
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
    pub suffix: string,
}

impl EndsWithMatcher {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self { Self { suffix: string::new_copy(&raw const (*other).suffix) } }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self { Self { suffix: string::new_copy(&raw const (*other).suffix) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).suffix); }

    #[inline]
    pub unsafe fn new(suffix: *const string) -> Self { Self { suffix: string::new_copy(suffix) } }

    /// Matches anything that can convert to StringType.
    ///
    /// This is a template, not just a plain function with const StringType&,
    /// because StringView has some interfering non-explicit constructors.
    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, s: *const string, p2: *mut MatchResultListener) -> bool {
        rt::scoped!(string, s2 = string::new_copy(s));
        {
            rt::temp!(t, string);
            string::length(&raw const s2) >= string::length(&raw const (*this).suffix)
                && eq(
                    {
                        string::substr(
                            t.p(),
                            &raw const s2,
                            string::length(&raw const s2).wrapping_sub(string::length(&raw const (*this).suffix)),
                            usize::MAX,
                        );
                        t.live()
                    },
                    &raw const (*this).suffix,
                )
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        print_str(os, c"ends with ".as_ptr());
        universal_print_string(&raw const (*this).suffix, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        print_str(os, c"doesn't end with ".as_ptr());
        universal_print_string(&raw const (*this).suffix, os);
    }
}

impl rt::Destroy for EndsWithMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut EndsWithMatcher) { EndsWithMatcher::destroy(this) }
}

/// Implements the AllOf(m1, m2) matcher for a particular argument type
/// T. We do not nest it inside the BothOfMatcher class template, as
/// that will prevent different instantiations of BothOfMatcher from
/// sharing the same BothOfMatcherImpl<T> class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllOfMatcherImpl {
    pub base: MatcherInterface<*const *mut Node>,
    pub matchers: VectorNodeMatcher,
}

impl AllOfMatcherImpl {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ALL_OF_MATCHER_IMPL_VTABLE);
        VectorNodeMatcher::destroy_2(&raw mut (*this).matchers);
        MatcherInterface::<*const *mut Node>::destroy_node(this as *mut MatcherInterface<*const *mut Node>);
    }

    #[inline]
    pub unsafe fn new(matchers: *mut VectorNodeMatcher) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const *mut Node>::new_node(),
            matchers: VectorNodeMatcher::new_move(matchers),
        };
        this.base.base.vptr = rt::table!(ALL_OF_MATCHER_IMPL_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        print_str(os, c"(".as_ptr());
        for i in 0..VectorNodeMatcher::size(&raw const (*this).matchers) {
            if i != 0 {
                print_str(os, c") and (".as_ptr());
            }
            <MatcherBase<*mut Node>>::describe_to(
                VectorNodeMatcher::index(&raw const (*this).matchers, i) as *const MatcherBase<*mut Node>,
                os,
            );
        }
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        print_str(os, c"(".as_ptr());
        for i in 0..VectorNodeMatcher::size(&raw const (*this).matchers) {
            if i != 0 {
                print_str(os, c") or (".as_ptr());
            }
            <MatcherBase<*mut Node>>::describe_negation_to(
                VectorNodeMatcher::index(&raw const (*this).matchers, i) as *const MatcherBase<*mut Node>,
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
                VectorNodeMatcher::begin(&raw const (*this).matchers).__i,
                VectorNodeMatcher::end(&raw const (*this).matchers).__i,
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
        rt::scoped!(string, all_match_result = string::new());
        let mut success = true;
        for matcher in rt::each(
            VectorNodeMatcher::begin(&raw const (*this).matchers).__i,
            VectorNodeMatcher::end(&raw const (*this).matchers).__i,
        ) {
            rt::object!(slistener = StringMatchResultListener::construct());
            // Return explanation for first failed matcher.
            if !<MatcherBase<*mut Node>>::match_and_explain(
                matcher as *const MatcherBase<*mut Node>,
                x,
                slistener as *mut MatchResultListener,
            ) {
                let mut explanation = rt::room!(string);
                StringMatchResultListener::str(&raw mut explanation, slistener);
                let _explanation = rt::guard(&raw mut explanation);
                if !success {
                    // Already had a failure.
                    MatchResultListener::shl_i8::<7>(listener, rt::literal(b", and \0"));
                }
                if !string::empty(&raw const explanation) {
                    MatchResultListener::shl_string(listener, &raw const explanation);
                } else {
                    {
                        rt::temp!(t, string);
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
            let mut explanation = rt::room!(string);
            StringMatchResultListener::str(&raw mut explanation, slistener);
            let _explanation = rt::guard(&raw mut explanation);
            if string::empty(&raw const explanation) {
                {
                    rt::temp!(t, string);
                    Self::describe(t.p(), this, matcher);
                    string::assign_move(&raw mut explanation, t.live());
                }
            }
            if string::empty(&raw const all_match_result) {
                string::assign_str_str_2(&raw mut all_match_result, &raw const explanation);
            } else if !string::empty(&raw const explanation) {
                string::add_assign_2(&raw mut all_match_result, c", and ".as_ptr());
                string::add_assign(&raw mut all_match_result, &raw const explanation);
            }
        }
        if success {
            MatchResultListener::shl_string(listener, &raw const all_match_result);
        }
        success
    }

    /// Returns matcher description as a string.
    #[inline]
    pub unsafe fn describe(ret: *mut string, this: *const Self, matcher: *const Matcher<*mut Node>) {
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
    pub describe_to: unsafe fn(*const AllOfMatcherImpl, *mut ostream),
    pub describe_negation_to: unsafe fn(*const AllOfMatcherImpl, *mut ostream),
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

impl VariadicMatcherAllOfMatcherImpl {
    #[inline]
    pub unsafe fn destroy_all_of_matcher_impl(this: *mut Self) {
        TupleMatcherMatcher::<Matcher<*mut Node>, Matcher<*mut Node>>::destroy_node(&raw mut (*this).matchers);
    }

    /// This template type conversion operator allows an
    /// VariadicMatcher<Matcher1, Matcher2...> object to match any type that
    /// all of the provided matchers (Matcher1, Matcher2, ...) can match.
    #[inline]
    pub unsafe fn to_node_ptr_matcher(ret: *mut Matcher<*mut Node>, this: *const Self) {
        rt::scoped!(VectorNodeMatcher, values = VectorNodeMatcher::new());
        Self::create_variadic_matcher::<
            Matcher<*mut Node>,
            Matcher<*mut Node>,
            *mut Node,
            *mut Node,
            MatcherCastImplMatcher_2<*mut Node, Matcher<*mut Node>>,
        >(this, &raw mut values, rt::zeroed!(integral_constant<usize>));
        <Matcher<*mut Node>>::construct_from_node(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<AllOfMatcherImpl>()) as *mut AllOfMatcherImpl,
                AllOfMatcherImpl::new(&mut rt::scoped(VectorNodeMatcher::new_move(&raw mut values)).0),
            ) as *const MatcherInterface<*const *mut Node>,
        );
    }
}

impl VariadicMatcher<TupleStringEndsWithMatcher> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        matchers: *const PolymorphicMatcher<EndsWithMatcher>,
        matchers_2: *const PolymorphicMatcher<HasSubstrMatcher>,
        matchers_3: *const PolymorphicMatcher<HasSubstrMatcher>,
        matchers_4: *const PolymorphicMatcher<HasSubstrMatcher>,
    ) {
        (*this).matchers = TupleStringEndsWithMatcher::with_4_t_string(matchers, matchers_2, matchers_3, matchers_4);
    }

    #[inline]
    pub unsafe fn create_variadic_matcher_3(
        this: *const Self,
        values: *mut vector<MatcherString, allocator<MatcherString>>,
        p2: integral_constant<usize>,
    ) {
        {
            rt::temp!(t, MatcherString);
            safe_matcher_cast::<
                MatcherString,
                *const PolymorphicMatcher<HasSubstrMatcher>,
                string,
                PolymorphicMatcher<HasSubstrMatcher>,
                false,
                0,
                (),
            >(
                t.p(),
                get_copy_2::<
                    PolymorphicMatcher<EndsWithMatcher>,
                    PolymorphicMatcher<HasSubstrMatcher>,
                    PolymorphicMatcher<HasSubstrMatcher>,
                    PolymorphicMatcher<HasSubstrMatcher>,
                    PolymorphicMatcher<HasSubstrMatcher>,
                    3,
                    72,
                >(&raw const (*this).matchers),
            );
            vector::<MatcherString, allocator<MatcherString>>::push_back_move_6(values, t.live());
        }
    }
}

impl VariadicMatcher<TupleI32I32> {
    #[inline]
    pub unsafe fn to_i32_matcher(ret: *mut Matcher<*const i32, i32>, this: *const Self) {
        rt::scoped!(VectorI32Matcher, values = VectorI32Matcher::new());
        Self::create_variadic_matcher_0::<i32>(this, &raw mut values, rt::zeroed!(integral_constant<usize>));
        Matcher::<*const i32, i32>::construct_from_i32(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<AnyOfMatcherImpl<*const i32, Matcher<*const i32, i32>>>())
                    as *mut AnyOfMatcherImpl<*const i32, Matcher<*const i32, i32>>,
                AnyOfMatcherImpl::<*const i32, Matcher<*const i32, i32>>::new(
                    &mut rt::scoped(VectorI32Matcher::new_move(&raw mut values)).0,
                ),
            ) as *const MatcherInterface<*const i32>,
        );
    }
}

impl VariadicMatcher<TupleTryAbortResultEqMatcher> {
    #[inline]
    pub unsafe fn to_try_abort_result_matcher(
        ret: *mut Matcher<*const TryAbortResult, TryAbortResult>,
        this: *const Self,
    ) {
        rt::scoped!(VectorTryAbortResult, values = VectorTryAbortResult::new());
        Self::create_variadic_matcher::<
            Matcher<*const TryAbortResult, TryAbortResult>,
            EqMatcher<TryAbortResult>,
            *const TryAbortResult,
            EqMatcher<TryAbortResult>,
            (),
        >(this, &raw mut values, rt::zeroed!(integral_constant<usize>));
        Matcher::<*const TryAbortResult, TryAbortResult>::construct_from_try_abort_result(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<AnyOfMatcherImpl<*const TryAbortResult>>())
                    as *mut AnyOfMatcherImpl<*const TryAbortResult>,
                <AnyOfMatcherImpl<*const TryAbortResult>>::new(
                    &mut rt::scoped(VectorTryAbortResult::new_move(&raw mut values)).0,
                ),
            ) as *const MatcherInterface<*const TryAbortResult>,
        );
    }
}

impl VariadicMatcher<tuple_2<*mut Node, *mut Node>> {
    #[inline]
    pub unsafe fn to_node_ptr_matcher(ret: *mut Matcher<*const *mut Node, *mut Node>, this: *const Self) {
        rt::scoped!(VectorNodeMatcher_2, values = VectorNodeMatcher_2::new());
        Self::create_variadic_matcher_0::<*mut Node>(this, &raw mut values, rt::zeroed!(integral_constant<usize>));
        Matcher::<*const *mut Node, *mut Node>::construct_from_node(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<AnyOfMatcherImpl<*const *mut Node, Matcher<*const *mut Node, *mut Node>>>())
                    as *mut AnyOfMatcherImpl<*const *mut Node, Matcher<*const *mut Node, *mut Node>>,
                AnyOfMatcherImpl::<*const *mut Node, Matcher<*const *mut Node, *mut Node>>::new(
                    &mut rt::scoped(VectorNodeMatcher_2::new_move(&raw mut values)).0,
                ),
            ) as *const MatcherInterface<*const *mut Node>,
        );
    }
}

/// VariadicMatcher is used for the variadic implementation of
/// AllOf(m_1, m_2, ...) and AnyOf(m_1, m_2, ...).
/// CombiningMatcher<T> is used to recursively combine the provided matchers
/// (of type Args...).
impl rt::Destroy for VariadicMatcherAllOfMatcherImpl {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariadicMatcherAllOfMatcherImpl) {
        VariadicMatcherAllOfMatcherImpl::destroy_all_of_matcher_impl(this)
    }
}

impl rt::Destroy for VariadicMatcher<TupleStringEndsWithMatcher> {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariadicMatcher<TupleStringEndsWithMatcher>) {
        VariadicMatcher::<TupleStringEndsWithMatcher>::destroy(this)
    }
}

impl rt::Destroy for VariadicMatcher<TupleStringHasSubstrMatcher> {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariadicMatcher<TupleStringHasSubstrMatcher>) {
        VariadicMatcher::<TupleStringHasSubstrMatcher>::destroy(this)
    }
}

impl AnyOfMatcherImpl<*const i32, Matcher<*const i32, i32>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ANY_OF_MATCHER_IMPL_I32_VTABLE);
        VectorI32Matcher::destroy_2(&raw mut (*this).matchers);
        MatcherInterface::<*const i32>::destroy_i32(this as *mut MatcherInterface<*const i32>);
    }

    #[inline]
    pub unsafe fn new(matchers: *mut VectorI32Matcher) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const i32>::new_i32(),
            matchers: VectorI32Matcher::new_move(matchers),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ANY_OF_MATCHER_IMPL_I32_VTABLE);
        this
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    pub unsafe fn match_and_explain_by_pointer(
        this: *const Self,
        x: *const i32,
        listener: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain(this, x, listener)
    }
}

impl AnyOfMatcherImpl<*const string, MatcherString> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ANY_OF_MATCHER_IMPL_STRING_VTABLE);
        vector::<MatcherString, allocator<MatcherString>>::destroy_2(&raw mut (*this).matchers);
        MatcherInterface::<*const string>::destroy_string(this as *mut MatcherInterface<*const string>);
    }

    #[inline]
    pub unsafe fn new(matchers: *mut vector<MatcherString, allocator<MatcherString>>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const string>::new_string(),
            matchers: vector::<MatcherString, allocator<MatcherString>>::new_move(matchers),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ANY_OF_MATCHER_IMPL_STRING_VTABLE);
        this
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    pub unsafe fn match_and_explain_by_pointer_string(
        this: *const Self,
        x: *const string,
        listener: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain(this, x, listener)
    }
}

impl AnyOfMatcherImpl<*const TryAbortResult> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ANY_OF_MATCHER_IMPL_TRY_ABORT_RESULT_VTABLE);
        VectorTryAbortResult::destroy_2(&raw mut (*this).matchers);
        MatcherInterface::<*const TryAbortResult>::destroy_try_abort_result(
            this as *mut MatcherInterface<*const TryAbortResult>,
        );
    }

    #[inline]
    pub unsafe fn new(matchers: *mut VectorTryAbortResult) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const TryAbortResult>::new_try_abort_result(),
            matchers: VectorTryAbortResult::new_move(matchers),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ANY_OF_MATCHER_IMPL_TRY_ABORT_RESULT_VTABLE);
        this
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    pub unsafe fn match_and_explain_by_pointer_try_abort_result(
        this: *const Self,
        x: *const TryAbortResult,
        listener: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain(this, x, listener)
    }
}

impl AnyOfMatcherImpl<*const *mut Node, Matcher<*const *mut Node, *mut Node>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ANY_OF_MATCHER_IMPL_NODE_VTABLE);
        VectorNodeMatcher_2::destroy_2(&raw mut (*this).matchers);
        MatcherInterface::<*const *mut Node>::destroy_node(this as *mut MatcherInterface<*const *mut Node>);
    }

    #[inline]
    pub unsafe fn new(matchers: *mut VectorNodeMatcher_2) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const *mut Node>::new_node(),
            matchers: VectorNodeMatcher_2::new_move(matchers),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ANY_OF_MATCHER_IMPL_NODE_VTABLE);
        this
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    pub unsafe fn match_and_explain_by_pointer_node(
        this: *const Self,
        x: *const *mut Node,
        listener: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain(this, x, listener)
    }
}

/// Implements the AnyOf(m1, m2) matcher for a particular argument type
/// T.  We do not nest it inside the AnyOfMatcher class template, as
/// that will prevent different instantiations of AnyOfMatcher from
/// sharing the same EitherOfMatcherImpl<T> class.
pub static ANY_OF_MATCHER_IMPL_I32_VTABLE: rt::Const<(
    rt::VTable<AnyOfMatcherImplVtable<*const i32, Matcher<*const i32, i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AnyOfMatcherImplVtable::<*const i32, Matcher<*const i32, i32>> {
        destroy: AnyOfMatcherImpl::<*const i32, Matcher<*const i32, i32>>::destroy,
        delete: |p0| unsafe {
            AnyOfMatcherImpl::<*const i32, Matcher<*const i32, i32>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: AnyOfMatcherImpl::<*const i32, Matcher<*const i32, i32>>::describe_to_by_pointer,
        describe_negation_to: AnyOfMatcherImpl::<*const i32, Matcher<*const i32, i32>>::describe_negation_to_by_pointer,
        match_and_explain: AnyOfMatcherImpl::<*const i32, Matcher<*const i32, i32>>::match_and_explain_by_pointer,
    },
},));

pub static ANY_OF_MATCHER_IMPL_STRING_VTABLE: rt::Const<(
    rt::VTable<AnyOfMatcherImplVtable<*const string, MatcherString>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AnyOfMatcherImplVtable::<*const string, MatcherString> {
        destroy: AnyOfMatcherImpl::<*const string, MatcherString>::destroy,
        delete: |p0| unsafe {
            AnyOfMatcherImpl::<*const string, MatcherString>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: AnyOfMatcherImpl::<*const string, MatcherString>::describe_to_by_pointer,
        describe_negation_to: AnyOfMatcherImpl::<*const string, MatcherString>::describe_negation_to_by_pointer,
        match_and_explain: AnyOfMatcherImpl::<*const string, MatcherString>::match_and_explain_by_pointer_string,
    },
},));

pub static ANY_OF_MATCHER_IMPL_TRY_ABORT_RESULT_VTABLE: rt::Const<(
    rt::VTable<AnyOfMatcherImplVtable<*const TryAbortResult>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: AnyOfMatcherImplVtable::<*const TryAbortResult, Matcher<*const TryAbortResult, TryAbortResult>> {
        destroy: <AnyOfMatcherImpl<*const TryAbortResult>>::destroy,
        delete: |p0| unsafe {
            <AnyOfMatcherImpl<*const TryAbortResult>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <AnyOfMatcherImpl<*const TryAbortResult>>::describe_to_by_pointer,
        describe_negation_to: <AnyOfMatcherImpl<*const TryAbortResult>>::describe_negation_to_by_pointer,
        match_and_explain: <AnyOfMatcherImpl<*const TryAbortResult>>::match_and_explain_by_pointer_try_abort_result,
    },
},));

pub static ANY_OF_MATCHER_IMPL_NODE_VTABLE: rt::Const<(rt::VTable<AnyOfMatcherImplVtable<*const *mut Node, Matcher<*const *mut Node, *mut Node>>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: AnyOfMatcherImplVtable::<*const *mut Node, Matcher<*const *mut Node, *mut Node>> { destroy: AnyOfMatcherImpl::<*const *mut Node, Matcher<*const *mut Node, *mut Node>>::destroy, delete: |p0| unsafe {
        AnyOfMatcherImpl::<*const *mut Node, Matcher<*const *mut Node, *mut Node>>::destroy(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, describe_to: AnyOfMatcherImpl::<*const *mut Node, Matcher<*const *mut Node, *mut Node>>::describe_to_by_pointer, describe_negation_to: AnyOfMatcherImpl::<*const *mut Node, Matcher<*const *mut Node, *mut Node>>::describe_negation_to_by_pointer, match_and_explain: AnyOfMatcherImpl::<*const *mut Node, Matcher<*const *mut Node, *mut Node>>::match_and_explain_by_pointer_node } },
));

impl PredicateFormatterFromMatcher<Matcher<*mut Node>> {
    #[inline]
    pub unsafe fn destroy_node(this: *mut Self) { <Matcher<*mut Node>>::destroy(&raw mut (*this).matcher); }
}

impl PredicateFormatterFromMatcher<Matcher<Status>> {
    #[inline]
    pub unsafe fn destroy_status(this: *mut Self) { <Matcher<Status>>::destroy(&raw mut (*this).matcher); }
}

impl PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>> {
    #[inline]
    pub unsafe fn from_u8(m: *mut ElementsAreArrayMatcher<u8>) -> Self {
        Self { matcher: ElementsAreArrayMatcher::<u8>::new_move_u8(m) }
    }
}

/// For implementing ASSERT_THAT() and EXPECT_THAT().  The template
/// argument M must be a type that can be converted to a matcher.
impl rt::Destroy for PredicateFormatterFromMatcher<string> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<string>) {
        PredicateFormatterFromMatcher::<string>::destroy(this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<Matcher<*mut Node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<Matcher<*mut Node>>) {
        PredicateFormatterFromMatcher::<Matcher<*mut Node>>::destroy_node(this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<Matcher<Status>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<Matcher<Status>>) {
        PredicateFormatterFromMatcher::<Matcher<Status>>::destroy_status(this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<PolymorphicMatcher<EndsWithMatcher>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<PolymorphicMatcher<EndsWithMatcher>>) {
        PredicateFormatterFromMatcher::<PolymorphicMatcher<EndsWithMatcher>>::destroy(this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<PolymorphicMatcher<HasSubstrMatcher>>) {
        PredicateFormatterFromMatcher::<PolymorphicMatcher<HasSubstrMatcher>>::destroy(this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<PolymorphicMatcher<StartsWithMatcher>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<PolymorphicMatcher<StartsWithMatcher>>) {
        PredicateFormatterFromMatcher::<PolymorphicMatcher<StartsWithMatcher>>::destroy(this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<PolymorphicMatcher<StrEqualityMatcher>>) {
        PredicateFormatterFromMatcher::<PolymorphicMatcher<StrEqualityMatcher>>::destroy(this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<ElementsAreArrayMatcher<i32>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<ElementsAreArrayMatcher<i32>>) {
        PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<i32>>::destroy(this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>) {
        PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<u8>>::destroy(this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u16>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u16>>) {
        PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<u16>>::destroy(this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<ElementsAreArrayMatcher<*mut Node>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<ElementsAreArrayMatcher<*mut Node>>) {
        PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<*mut Node>>::destroy(this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<EqMatcher<string>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<EqMatcher<string>>) {
        PredicateFormatterFromMatcher::<EqMatcher<string>>::destroy(this)
    }
}

impl rt::Destroy for PredicateFormatterFromMatcher<UnorderedElementsAreArrayMatcher> {
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<UnorderedElementsAreArrayMatcher>) {
        PredicateFormatterFromMatcher::<UnorderedElementsAreArrayMatcher>::destroy(this)
    }
}

/// A helper function for converting a matcher to a predicate-formatter
/// without the user needing to explicitly write the type.  This is
/// used for implementing ASSERT_THAT() and EXPECT_THAT().
/// Implementation detail: 'matcher' is received by-value to force decaying.
#[inline]
pub unsafe fn make_predicate_formatter_from_matcher(
    ret: *mut PredicateFormatterFromMatcher<ElementsAreArrayMatcher<u8>>,
    matcher: *mut ElementsAreArrayMatcher<u8>,
) {
    *ret = {
        PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<u8>>::from_u8(
            &mut rt::scoped(ElementsAreArrayMatcher::<u8>::new_move_u8(matcher)).0,
        )
    };
}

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

impl FloatingEqMatcherImpl<*const f64> {
    #[inline]
    pub unsafe fn new(expected: f64, nan_eq_nan: bool, max_abs_error: f64) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const f64>::new_f64(),
            expected,
            nan_eq_nan,
            max_abs_error,
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(FLOATING_EQ_MATCHER_IMPL_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, value: *const f64, listener: *mut MatchResultListener) -> bool {
        let actual = Double::new(*value);
        let expected = Double::new((*this).expected);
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

    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MatcherInterface::<*const f64>::destroy_f64(this as *mut MatcherInterface<*const f64>);
    }
}

impl FloatingEqMatcherImpl<f64> {
    #[inline]
    pub unsafe fn new(expected: f64, nan_eq_nan: bool, max_abs_error: f64) -> Self {
        let mut this = Self {
            base: MatcherInterface::<f64>::new_f64(),
            expected,
            nan_eq_nan,
            max_abs_error,
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(FLOATING_EQ_MATCHER_IMPL_2_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, value: f64, listener: *mut MatchResultListener) -> bool {
        let actual = Double::new(value);
        let expected = Double::new((*this).expected);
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

    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to(this, os)
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { MatcherInterface::<f64>::destroy_f64(this as *mut MatcherInterface<f64>); }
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
                rt::operator_new(size_of::<FloatingEqMatcherImpl<f64>>()) as *mut FloatingEqMatcherImpl<f64>,
                FloatingEqMatcherImpl::<f64>::new((*this).expected, (*this).nan_eq_nan, (*this).max_abs_error),
            ) as *const MatcherInterface<f64>,
        );
    }

    #[inline]
    pub unsafe fn to_f64_matcher_2(ret: *mut Matcher<*const f64, f64>, this: *const Self) {
        gtest_matchers::make_matcher(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<FloatingEqMatcherImpl<*const f64>>())
                    as *mut FloatingEqMatcherImpl<*const f64>,
                FloatingEqMatcherImpl::<*const f64>::new((*this).expected, (*this).nan_eq_nan, (*this).max_abs_error),
            ) as *const MatcherInterface<*const f64>,
        );
    }
}

/// Implements floating point equality matcher as a Matcher<T>.
pub static FLOATING_EQ_MATCHER_IMPL_VTABLE: rt::Const<(rt::VTable<FloatingEqMatcherImplVtable<*const f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FloatingEqMatcherImplVtable::<*const f64> {
            destroy: FloatingEqMatcherImpl::<*const f64>::destroy,
            delete: |p0| unsafe {
                FloatingEqMatcherImpl::<*const f64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: FloatingEqMatcherImpl::<*const f64>::describe_to_by_pointer,
            describe_negation_to: FloatingEqMatcherImpl::<*const f64>::describe_negation_to_by_pointer,
            match_and_explain: FloatingEqMatcherImpl::<*const f64>::match_and_explain,
        },
    },));

pub static FLOATING_EQ_MATCHER_IMPL_2_VTABLE: rt::Const<(rt::VTable<FloatingEqMatcherImplVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FloatingEqMatcherImplVtable::<f64> {
            destroy: FloatingEqMatcherImpl::<f64>::destroy,
            delete: |p0| unsafe {
                FloatingEqMatcherImpl::<f64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: FloatingEqMatcherImpl::<f64>::describe_to_by_pointer,
            describe_negation_to: FloatingEqMatcherImpl::<f64>::describe_negation_to_by_pointer,
            match_and_explain: FloatingEqMatcherImpl::<f64>::match_and_explain,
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
    pub whose_field: string,
}

impl FieldMatcher {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            field: (*other).field,
            matcher: Matcher::<*const EmbedderStackState, EmbedderStackState>::new_copy(&raw const (*other).matcher),
            whose_field: string::new_copy(&raw const (*other).whose_field),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        string::destroy(&raw mut (*this).whose_field);
        Matcher::<*const EmbedderStackState, EmbedderStackState>::destroy_embedder_stack_state(
            &raw mut (*this).matcher,
        );
    }

    #[inline]
    pub unsafe fn new(field: isize, matcher: *const Matcher<*const EmbedderStackState, EmbedderStackState>) -> Self {
        Self {
            field,
            matcher: Matcher::<*const EmbedderStackState, EmbedderStackState>::new_copy(matcher),
            whose_field: string::with_s(c"whose given field ".as_ptr(), rt::zeroed!(allocator<i8>)),
        }
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        print_string(print_str(os, c"is an object ".as_ptr()), &raw const (*this).whose_field);
        MatcherBase::<*const EmbedderStackState, EmbedderStackState>::describe_to(&raw const (*this).matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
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
        Self::match_and_explain_impl(this, rt::zeroed!(false_type), value, listener)
    }

    #[inline]
    pub unsafe fn match_and_explain_impl(
        this: *const Self,
        p1: false_type,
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

impl QuantifierMatcherImpl<*const NodeVector> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(QUANTIFIER_MATCHER_IMPL_NODE_VECTOR_VTABLE);
        Matcher::<*const *mut Node, *mut Node>::destroy_node(&raw mut (*this).inner_matcher);
        MatcherInterface::<*const NodeVector>::destroy_node_vector(this as *mut MatcherInterface<*const NodeVector>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, inner_matcher: *mut Node) {
        *(this as *mut MatcherInterface<*const NodeVector>) = MatcherInterface::<*const NodeVector>::new_node_vector();
        (*this).base.base.vptr = rt::table!(QUANTIFIER_MATCHER_IMPL_NODE_VECTOR_VTABLE);
        safe_matcher_cast::<Matcher<*const *mut Node, *mut Node>, *mut Node, *mut Node, *mut Node, true, 0, ()>(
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
        container: *const NodeVector,
        listener: *mut MatchResultListener,
    ) -> bool {
        let stl_container = container;
        let mut i: usize = 0;
        let mut it = NodeVector::begin(stl_container);
        while it != NodeVector::end(stl_container) {
            {
                rt::object!(inner_listener = StringMatchResultListener::construct());
                let matches = MatcherBase::<*const *mut Node, *mut Node>::match_and_explain(
                    &raw const (*this).inner_matcher.base,
                    it,
                    inner_listener as *mut MatchResultListener,
                );
                if matches != all_elements_should_match {
                    MatchResultListener::shl_3::<*const i8, CharTraitsI8>(
                        MatchResultListener::shl::<usize>(
                            MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                            &raw const i,
                        ),
                        &if matches { c" matches".as_ptr() } else { c" doesn't match".as_ptr() },
                    );
                    {
                        rt::temp!(t, string);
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

impl QuantifierMatcherImpl<*const NodeUses> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(QUANTIFIER_MATCHER_IMPL_NODE_USES_VTABLE);
        Matcher::<*const *mut Node, *mut Node>::destroy_node(&raw mut (*this).inner_matcher);
        MatcherInterface::<*const NodeUses>::destroy_node_uses(this as *mut MatcherInterface<*const NodeUses>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, inner_matcher: *mut Node) {
        *(this as *mut MatcherInterface<*const NodeUses>) = MatcherInterface::<*const NodeUses>::new_node_uses();
        (*this).base.base.vptr = rt::table!(QUANTIFIER_MATCHER_IMPL_NODE_USES_VTABLE);
        safe_matcher_cast::<Matcher<*const *mut Node, *mut Node>, *mut Node, *mut Node, *mut Node, true, 0, ()>(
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
                    MatchResultListener::shl_3::<*const i8, CharTraitsI8>(
                        MatchResultListener::shl::<usize>(
                            MatchResultListener::shl_i8::<16>(listener, rt::literal(b"whose element #\0")),
                            &raw const i,
                        ),
                        &if matches { c" matches".as_ptr() } else { c" doesn't match".as_ptr() },
                    );
                    {
                        rt::temp!(t, string);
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
pub static QUANTIFIER_MATCHER_IMPL_NODE_VECTOR_VTABLE: rt::Const<(
    rt::VTable<QuantifierMatcherImplVtable<*const NodeVector>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: QuantifierMatcherImplVtable::<*const NodeVector> {
        destroy: QuantifierMatcherImpl::<*const NodeVector>::destroy,
        delete: |p0| unsafe {
            QuantifierMatcherImpl::<*const NodeVector>::destroy(p0);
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
    rt::VTable<QuantifierMatcherImplVtable<*const NodeUses>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: QuantifierMatcherImplVtable::<*const NodeUses> {
        destroy: QuantifierMatcherImpl::<*const NodeUses>::destroy,
        delete: |p0| unsafe {
            QuantifierMatcherImpl::<*const NodeUses>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: |p0, p1| rt::pure_virtual(),
        describe_negation_to: |p0, p1| unsafe {
            MatcherDescriberInterface::describe_negation_to(p0 as *const MatcherDescriberInterface, p1)
        },
        match_and_explain: |p0, p1, p2| rt::pure_virtual(),
    },
},));

impl ContainsMatcherImpl<*const NodeVector> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        QuantifierMatcherImpl::<*const NodeVector>::destroy(this as *mut QuantifierMatcherImpl<*const NodeVector>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, inner_matcher: *mut Node) {
        QuantifierMatcherImpl::<*const NodeVector>::construct(
            this as *mut QuantifierMatcherImpl<*const NodeVector>,
            inner_matcher,
        );
        *(this as *mut *const rt::Table) = rt::table!(CONTAINS_MATCHER_IMPL_NODE_VECTOR_VTABLE);
    }

    /// Describes what this matcher does.
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        print_str(os, c"contains at least one element that ".as_ptr());
        MatcherBase::<*const *mut Node, *mut Node>::describe_to(&raw const (*this).base.inner_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        print_str(os, c"doesn't contain any element that ".as_ptr());
        MatcherBase::<*const *mut Node, *mut Node>::describe_to(&raw const (*this).base.inner_matcher.base, os);
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const NodeVector,
        listener: *mut MatchResultListener,
    ) -> bool {
        QuantifierMatcherImpl::<*const NodeVector>::match_and_explain_impl(
            this as *const QuantifierMatcherImpl<*const NodeVector>,
            false,
            container,
            listener,
        )
    }
}

impl ContainsMatcherImpl<*const NodeUses> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        QuantifierMatcherImpl::<*const NodeUses>::destroy(this as *mut QuantifierMatcherImpl<*const NodeUses>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, inner_matcher: *mut Node) {
        QuantifierMatcherImpl::<*const NodeUses>::construct(
            this as *mut QuantifierMatcherImpl<*const NodeUses>,
            inner_matcher,
        );
        *(this as *mut *const rt::Table) = rt::table!(CONTAINS_MATCHER_IMPL_NODE_USES_VTABLE);
    }

    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        print_str(os, c"contains at least one element that ".as_ptr());
        MatcherBase::<*const *mut Node, *mut Node>::describe_to(&raw const (*this).base.inner_matcher.base, os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        print_str(os, c"doesn't contain any element that ".as_ptr());
        MatcherBase::<*const *mut Node, *mut Node>::describe_to(&raw const (*this).base.inner_matcher.base, os);
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const NodeUses,
        listener: *mut MatchResultListener,
    ) -> bool {
        QuantifierMatcherImpl::<*const NodeUses>::match_and_explain_impl(
            this as *const QuantifierMatcherImpl<*const NodeUses>,
            false,
            container,
            listener,
        )
    }
}

/// Implements Contains(element_matcher) for the given argument type Container.
/// Symmetric to EachMatcherImpl.
pub static CONTAINS_MATCHER_IMPL_NODE_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ContainsMatcherImplVtable<*const NodeVector>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ContainsMatcherImplVtable::<*const NodeVector> {
        destroy: ContainsMatcherImpl::<*const NodeVector>::destroy,
        delete: |p0| unsafe {
            ContainsMatcherImpl::<*const NodeVector>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: ContainsMatcherImpl::<*const NodeVector>::describe_to,
        describe_negation_to: ContainsMatcherImpl::<*const NodeVector>::describe_negation_to,
        match_and_explain: ContainsMatcherImpl::<*const NodeVector>::match_and_explain,
    },
},));

pub static CONTAINS_MATCHER_IMPL_NODE_USES_VTABLE: rt::Const<
    (rt::VTable<ContainsMatcherImplVtable<*const NodeUses>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ContainsMatcherImplVtable::<*const NodeUses> {
        destroy: ContainsMatcherImpl::<*const NodeUses>::destroy,
        delete: |p0| unsafe {
            ContainsMatcherImpl::<*const NodeUses>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: ContainsMatcherImpl::<*const NodeUses>::describe_to,
        describe_negation_to: ContainsMatcherImpl::<*const NodeUses>::describe_negation_to,
        match_and_explain: ContainsMatcherImpl::<*const NodeUses>::match_and_explain,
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
    pub unsafe fn to_node_vector_matcher(ret: *mut Matcher<*const NodeVector, NodeVector>, this: Self) {
        // NOLINT
        let p = rt::operator_new(size_of::<ContainsMatcherImpl<*const NodeVector>>())
            as *mut ContainsMatcherImpl<*const NodeVector>;
        ContainsMatcherImpl::<*const NodeVector>::construct(p, this.inner_matcher);
        Matcher::<*const NodeVector, NodeVector>::construct_from_node_vector(ret, &raw const (*p).base.base);
    }

    #[inline]
    pub unsafe fn to_node_uses_matcher(ret: *mut Matcher<*const NodeUses, NodeUses>, this: Self) {
        // NOLINT
        let p = rt::operator_new(size_of::<ContainsMatcherImpl<*const NodeUses>>())
            as *mut ContainsMatcherImpl<*const NodeUses>;
        ContainsMatcherImpl::<*const NodeUses>::construct(p, this.inner_matcher);
        Matcher::<*const NodeUses, NodeUses>::construct_from_node_uses(ret, &raw const (*p).base.base);
    }
}

impl ElementsAreMatcherImpl<*const span<i32, *const i32>> {
    #[inline]
    pub unsafe fn destroy_i32_span(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_SPAN_VTABLE);
        VectorI32Matcher::destroy_2(&raw mut (*this).matchers);
        MatcherInterface::<*const span<i32, *const i32>>::destroy_i32_span(
            this as *mut MatcherInterface<*const span<i32, *const i32>>,
        );
    }

    /// Constructs the matcher from a sequence of element values or
    /// element matchers.
    #[inline]
    pub unsafe fn new_i32_span_ptr(mut first: __wrap_iter<*const i32>, last: __wrap_iter<*const i32>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const span<i32, *const i32>>::new_i32_span(),
            matchers: VectorI32Matcher::new(),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_SPAN_VTABLE);
        while !eq_wrap_iter_wrap_iter::<i32>(first, last) {
            {
                rt::temp!(t, Matcher<*const i32, i32>);
                matcher_cast::<Matcher<*const i32, i32>, i32, MatcherCastImpl<*const i32, i32>, true, 0, ()>(
                    t.p(),
                    *__wrap_iter::<*const i32>::post_inc(&raw mut first, 0).deref(),
                );
                VectorI32Matcher::push_back_move_6(&raw mut this.matchers, t.live());
            }
        }
        this
    }

    #[inline]
    pub unsafe fn new_i32_span_matcher(
        mut first: __wrap_iter<*mut Matcher<*const i32, i32>>,
        last: __wrap_iter<*mut Matcher<*const i32, i32>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const span<i32, *const i32>>::new_i32_span(),
            matchers: VectorI32Matcher::new(),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_SPAN_VTABLE);
        while !eq_wrap_iter::<Matcher<*const i32, i32>>(first, last) {
            {
                rt::temp!(t, Matcher<*const i32, i32>);
                matcher_cast::<
                    Matcher<*const i32, i32>,
                    *const Matcher<*const i32, i32>,
                    MatcherCastImplMatcher_2<*const i32, Matcher<*const i32, i32>>,
                    false,
                    0,
                    (),
                >(
                    t.p(), __wrap_iter::<*mut Matcher<*const i32, i32>>::post_inc(&raw mut first, 0).deref()
                );
                VectorI32Matcher::push_back_move_6(&raw mut this.matchers, t.live());
            }
        }
        this
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to::<i32>(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to::<i32>(this, os)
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
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(Self::count(this)));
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
                    VectorI32Matcher::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    it.deref(),
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, string);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    string::assign_move(
                        vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
                        a,
                    );
                }
            } else {
                match_ = MatcherBase::<*const i32, i32>::matches(
                    VectorI32Matcher::index(&raw const (*this).matchers, exam_pos)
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
                    MatchResultListener::shl_2::<Message>(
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
                    rt::temp!(t, string);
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
                                print_to_string_2::<i32>(t.p(), unmatched_it.deref());
                                t.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::<*const i32, i32>::describe_negation_to(
                    VectorI32Matcher::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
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
                let s = vector::<string, allocator<string>>::index_mut(&raw mut explanations, i) as *const string;
                if !string::empty(s) {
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
    pub unsafe fn destroy_i32_span_2(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_SPAN_2_VTABLE);
        VectorI32Matcher::destroy_2(&raw mut (*this).matchers);
        MatcherInterface::<*const span<i32>>::destroy_i32_span_2(this as *mut MatcherInterface<*const span<i32>>);
    }

    #[inline]
    pub unsafe fn new_i32_span_ptr_2(mut first: __wrap_iter<*const i32>, last: __wrap_iter<*const i32>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const span<i32>>::new_i32_span_2(),
            matchers: VectorI32Matcher::new(),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_SPAN_2_VTABLE);
        while !eq_wrap_iter_wrap_iter::<i32>(first, last) {
            {
                rt::temp!(t, Matcher<*const i32, i32>);
                matcher_cast::<Matcher<*const i32, i32>, i32, MatcherCastImpl<*const i32, i32>, true, 0, ()>(
                    t.p(),
                    *__wrap_iter::<*const i32>::post_inc(&raw mut first, 0).deref(),
                );
                VectorI32Matcher::push_back_move_6(&raw mut this.matchers, t.live());
            }
        }
        this
    }

    #[inline]
    pub unsafe fn new_i32_span_matcher_2(
        mut first: __wrap_iter<*mut Matcher<*const i32, i32>>,
        last: __wrap_iter<*mut Matcher<*const i32, i32>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const span<i32>>::new_i32_span_2(),
            matchers: VectorI32Matcher::new(),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_SPAN_2_VTABLE);
        while !eq_wrap_iter::<Matcher<*const i32, i32>>(first, last) {
            {
                rt::temp!(t, Matcher<*const i32, i32>);
                matcher_cast::<
                    Matcher<*const i32, i32>,
                    *const Matcher<*const i32, i32>,
                    MatcherCastImplMatcher_2<*const i32, Matcher<*const i32, i32>>,
                    false,
                    0,
                    (),
                >(
                    t.p(), __wrap_iter::<*mut Matcher<*const i32, i32>>::post_inc(&raw mut first, 0).deref()
                );
                VectorI32Matcher::push_back_move_6(&raw mut this.matchers, t.live());
            }
        }
        this
    }

    pub unsafe fn describe_to_by_pointer_2(this: *const Self, os: *mut ostream) { Self::describe_to::<i32>(this, os) }

    pub unsafe fn describe_negation_to_by_pointer_2(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to::<i32>(this, os)
    }

    #[inline]
    pub unsafe fn match_and_explain_i32(
        this: *const Self,
        container: *const span<i32>,
        listener: *mut MatchResultListener,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(Self::count(this)));
        let stl_container = container;
        let mut it = (*stl_container).begin();
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while !eq_wrap_iter::<i32>(it, (*stl_container).end()) && exam_pos != Self::count(this) {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::<*const i32, i32>::match_and_explain(
                    VectorI32Matcher::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    it.deref(),
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, string);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    string::assign_move(
                        vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
                        a,
                    );
                }
            } else {
                match_ = MatcherBase::<*const i32, i32>::matches(
                    VectorI32Matcher::index(&raw const (*this).matchers, exam_pos)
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
            __wrap_iter::<*mut i32>::inc(&raw mut it);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while !eq_wrap_iter::<i32>(it, (*stl_container).end()) {
            actual_count = actual_count.wrapping_add(1);
            __wrap_iter::<*mut i32>::inc(&raw mut it);
        }
        if actual_count != Self::count(this) {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                {
                    rt::temp!(t, Message);
                    MatchResultListener::shl_2::<Message>(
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
                    __wrap_iter::<*mut i32>::inc(&raw mut unmatched_it);
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    rt::temp!(t, string);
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
                                print_to_string_2::<i32>(t.p(), unmatched_it.deref());
                                t.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::<*const i32, i32>::describe_negation_to(
                    VectorI32Matcher::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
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
                let s = vector::<string, allocator<string>>::index_mut(&raw mut explanations, i) as *const string;
                if !string::empty(s) {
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

impl ElementsAreMatcherImpl<*const vector<i32, allocator<i32>>> {
    #[inline]
    pub unsafe fn destroy_i32_vector(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_3_VTABLE);
        VectorI32Matcher::destroy_2(&raw mut (*this).matchers);
        MatcherInterface::<*const vector<i32, allocator<i32>>>::destroy_i32_vector(
            this as *mut MatcherInterface<*const vector<i32, allocator<i32>>>,
        );
    }

    #[inline]
    pub unsafe fn new_i32_vector(
        mut first: __wrap_iter<*mut Matcher<*const i32, i32>>,
        last: __wrap_iter<*mut Matcher<*const i32, i32>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const vector<i32, allocator<i32>>>::new_i32_vector(),
            matchers: VectorI32Matcher::new(),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_3_VTABLE);
        while !eq_wrap_iter::<Matcher<*const i32, i32>>(first, last) {
            {
                rt::temp!(t, Matcher<*const i32, i32>);
                matcher_cast::<
                    Matcher<*const i32, i32>,
                    *const Matcher<*const i32, i32>,
                    MatcherCastImplMatcher_2<*const i32, Matcher<*const i32, i32>>,
                    false,
                    0,
                    (),
                >(
                    t.p(), __wrap_iter::<*mut Matcher<*const i32, i32>>::post_inc(&raw mut first, 0).deref()
                );
                VectorI32Matcher::push_back_move_6(&raw mut this.matchers, t.live());
            }
        }
        this
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to::<i32>(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to::<i32>(this, os)
    }

    pub unsafe fn match_and_explain_by_pointer(
        this: *const Self,
        container: *const vector<i32, allocator<i32>>,
        listener: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain(this, container, listener)
    }
}

impl ElementsAreMatcherImplString {
    #[inline]
    pub unsafe fn destroy_string(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_STRING_VTABLE);
        vector::<MatcherString, allocator<MatcherString>>::destroy_2(&raw mut (*this).matchers);
        MatcherInterface::<*const vector<string, allocator<string>>>::destroy_string_vector(
            this as *mut MatcherInterface<*const vector<string, allocator<string>>>,
        );
    }

    #[inline]
    pub unsafe fn new_string(
        mut first: __wrap_iter<*mut MatcherString>,
        last: __wrap_iter<*mut MatcherString>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const vector<string, allocator<string>>>::new_string_vector(),
            matchers: vector::<MatcherString, allocator<MatcherString>>::new(),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_STRING_VTABLE);
        while !eq_wrap_iter::<MatcherString>(first, last) {
            {
                rt::temp!(t, MatcherString);
                matcher_cast::<
                    MatcherString,
                    *const MatcherString,
                    MatcherCastImplMatcher_2<*const string, MatcherString>,
                    false,
                    0,
                    (),
                >(t.p(), __wrap_iter::<*mut MatcherString>::post_inc(&raw mut first, 0).deref());
                vector::<MatcherString, allocator<MatcherString>>::push_back_move_6(&raw mut this.matchers, t.live());
            }
        }
        this
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to::<string>(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to::<string>(this, os)
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const vector<string, allocator<string>>,
        listener: *mut MatchResultListener,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(Self::count(this)));
        let stl_container = container;
        let mut it = vector::<string, allocator<string>>::begin(stl_container);
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while !eq_wrap_iter_wrap_iter::<string>(it, vector::<string, allocator<string>>::end(stl_container))
            && exam_pos != Self::count(this)
        {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::<*const string, string>::match_and_explain(
                    vector::<MatcherString, allocator<MatcherString>>::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const string, string>,
                    it.deref(),
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, string);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    string::assign_move(
                        vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
                        a,
                    );
                }
            } else {
                match_ = MatcherBase::<*const string, string>::matches(
                    vector::<MatcherString, allocator<MatcherString>>::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const string, string>,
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
            __wrap_iter::<*const string>::inc(&raw mut it);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while !eq_wrap_iter_wrap_iter::<string>(it, vector::<string, allocator<string>>::end(stl_container)) {
            actual_count = actual_count.wrapping_add(1);
            __wrap_iter::<*const string>::inc(&raw mut it);
        }
        if actual_count != Self::count(this) {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                {
                    rt::temp!(t, Message);
                    MatchResultListener::shl_2::<Message>(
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
                let mut unmatched_it = vector::<string, allocator<string>>::begin(stl_container);
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    __wrap_iter::<*const string>::inc(&raw mut unmatched_it);
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    rt::temp!(t, string);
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
                MatcherBase::<*const string, string>::describe_negation_to(
                    vector::<MatcherString, allocator<MatcherString>>::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const string, string>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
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
                let s = vector::<string, allocator<string>>::index_mut(&raw mut explanations, i) as *const string;
                if !string::empty(s) {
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
    pub unsafe fn destroy_u8(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_U8_VTABLE);
        VectorU8Matcher::destroy_2(&raw mut (*this).matchers);
        MatcherInterface::<*const vector<u8, allocator<u8>>>::destroy_u8(
            this as *mut MatcherInterface<*const vector<u8, allocator<u8>>>,
        );
    }

    #[inline]
    pub unsafe fn new_u8_str(mut first: __wrap_iter<*const u8>, last: __wrap_iter<*const u8>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const vector<u8, allocator<u8>>>::new_u8(),
            matchers: VectorU8Matcher::new(),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_U8_VTABLE);
        while !eq_wrap_iter_wrap_iter::<u8>(first, last) {
            {
                rt::temp!(t, Matcher<*const u8, u8>);
                matcher_cast::<Matcher<*const u8, u8>, u8, MatcherCastImpl<*const u8, u8>, true, 0, ()>(
                    t.p(),
                    *__wrap_iter::<*const u8>::post_inc(&raw mut first, 0).deref(),
                );
                VectorU8Matcher::push_back_move_6(&raw mut this.matchers, t.live());
            }
        }
        this
    }

    #[inline]
    pub unsafe fn new_u8_u8(
        mut first: __wrap_iter<*mut Matcher<*const u8, u8>>,
        last: __wrap_iter<*mut Matcher<*const u8, u8>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const vector<u8, allocator<u8>>>::new_u8(),
            matchers: VectorU8Matcher::new(),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_U8_VTABLE);
        while !eq_wrap_iter::<Matcher<*const u8, u8>>(first, last) {
            {
                rt::temp!(t, Matcher<*const u8, u8>);
                matcher_cast::<
                    Matcher<*const u8, u8>,
                    *const Matcher<*const u8, u8>,
                    MatcherCastImplMatcher_2<*const u8, Matcher<*const u8, u8>>,
                    false,
                    0,
                    (),
                >(
                    t.p(), __wrap_iter::<*mut Matcher<*const u8, u8>>::post_inc(&raw mut first, 0).deref()
                );
                VectorU8Matcher::push_back_move_6(&raw mut this.matchers, t.live());
            }
        }
        this
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to::<u8>(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to::<u8>(this, os)
    }

    #[inline]
    pub unsafe fn match_and_explain_u8(
        this: *const Self,
        container: *const vector<u8, allocator<u8>>,
        listener: *mut MatchResultListener,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(Self::count(this)));
        let stl_container = container;
        let mut it = vector::<u8, allocator<u8>>::begin(stl_container);
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while !eq_wrap_iter_wrap_iter::<u8>(it, vector::<u8, allocator<u8>>::end(stl_container))
            && exam_pos != Self::count(this)
        {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::<*const u8, u8>::match_and_explain(
                    VectorU8Matcher::index(&raw const (*this).matchers, exam_pos) as *const MatcherBase<*const u8, u8>,
                    it.deref(),
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, string);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    string::assign_move(
                        vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
                        a,
                    );
                }
            } else {
                match_ = MatcherBase::<*const u8, u8>::matches(
                    VectorU8Matcher::index(&raw const (*this).matchers, exam_pos) as *const MatcherBase<*const u8, u8>,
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
        while !eq_wrap_iter_wrap_iter::<u8>(it, vector::<u8, allocator<u8>>::end(stl_container)) {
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
                    MatchResultListener::shl_2::<Message>(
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
                let mut unmatched_it = vector::<u8, allocator<u8>>::begin(stl_container);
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
                    rt::temp!(t, string);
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
                    VectorU8Matcher::index(&raw const (*this).matchers, exam_pos) as *const MatcherBase<*const u8, u8>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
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
                let s = vector::<string, allocator<string>>::index_mut(&raw mut explanations, i) as *const string;
                if !string::empty(s) {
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
    pub unsafe fn destroy_u16(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_U16_VTABLE);
        VectorU16Matcher::destroy_2(&raw mut (*this).matchers);
        MatcherInterface::<*const vector<u16, allocator<u16>>>::destroy_u16(
            this as *mut MatcherInterface<*const vector<u16, allocator<u16>>>,
        );
    }

    #[inline]
    pub unsafe fn new_u16(mut first: __wrap_iter<*const u16>, last: __wrap_iter<*const u16>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const vector<u16, allocator<u16>>>::new_u16(),
            matchers: VectorU16Matcher::new(),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_U16_VTABLE);
        while !eq_wrap_iter_wrap_iter::<u16>(first, last) {
            {
                rt::temp!(t, Matcher<*const u16, u16>);
                matcher_cast::<Matcher<*const u16, u16>, u16, MatcherCastImpl<*const u16, u16>, true, 0, ()>(
                    t.p(),
                    *__wrap_iter::<*const u16>::post_inc(&raw mut first, 0).deref(),
                );
                VectorU16Matcher::push_back_move_6(&raw mut this.matchers, t.live());
            }
        }
        this
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to::<u16>(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to::<u16>(this, os)
    }

    pub unsafe fn match_and_explain_by_pointer_u16(
        this: *const Self,
        container: *const vector<u16, allocator<u16>>,
        listener: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain(this, container, listener)
    }
}

impl ElementsAreMatcherImplU32 {
    #[inline]
    pub unsafe fn destroy_u32_array(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_U32_ARRAY_VTABLE);
        VectorU32Matcher::destroy_2(&raw mut (*this).matchers);
        MatcherInterface::<*const [u32; 4]>::destroy_u32_array(this as *mut MatcherInterface<*const [u32; 4]>);
    }

    #[inline]
    pub unsafe fn new_u32_array(
        mut first: __wrap_iter<*mut Matcher<*const u32, u32>>,
        last: __wrap_iter<*mut Matcher<*const u32, u32>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const [u32; 4]>::new_u32_array(),
            matchers: VectorU32Matcher::new(),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_U32_ARRAY_VTABLE);
        while !eq_wrap_iter::<Matcher<*const u32, u32>>(first, last) {
            {
                rt::temp!(t, Matcher<*const u32, u32>);
                matcher_cast::<
                    Matcher<*const u32, u32>,
                    *const Matcher<*const u32, u32>,
                    MatcherCastImplMatcher_2<*const u32, Matcher<*const u32, u32>>,
                    false,
                    0,
                    (),
                >(
                    t.p(), __wrap_iter::<*mut Matcher<*const u32, u32>>::post_inc(&raw mut first, 0).deref()
                );
                VectorU32Matcher::push_back_move_6(&raw mut this.matchers, t.live());
            }
        }
        this
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to::<u32>(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to::<u32>(this, os)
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
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(Self::count(this)));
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
                    VectorU32Matcher::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const u32, u32>,
                    it,
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, string);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    string::assign_move(
                        vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
                        a,
                    );
                }
            } else {
                match_ = MatcherBase::<*const u32, u32>::matches(
                    VectorU32Matcher::index(&raw const (*this).matchers, exam_pos)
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
                    MatchResultListener::shl_2::<Message>(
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
                    rt::temp!(t, string);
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
                                print_to_string_2::<u32>(t.p(), unmatched_it);
                                t.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::<*const u32, u32>::describe_negation_to(
                    VectorU32Matcher::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const u32, u32>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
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
                let s = vector::<string, allocator<string>>::index_mut(&raw mut explanations, i) as *const string;
                if !string::empty(s) {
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
    pub unsafe fn destroy_i32_vector(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_VTABLE);
        VectorI32Matcher::destroy_2(&raw mut (*this).matchers);
        MatcherInterface::<*const ConstVector<i32>>::destroy_i32_vector(
            this as *mut MatcherInterface<*const ConstVector<i32>>,
        );
    }

    #[inline]
    pub unsafe fn new_i32_vector_ptr(mut first: __wrap_iter<*const i32>, last: __wrap_iter<*const i32>) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const ConstVector<i32>>::new_i32_vector(),
            matchers: VectorI32Matcher::new(),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_VTABLE);
        while !eq_wrap_iter_wrap_iter::<i32>(first, last) {
            {
                rt::temp!(t, Matcher<*const i32, i32>);
                matcher_cast::<Matcher<*const i32, i32>, i32, MatcherCastImpl<*const i32, i32>, true, 0, ()>(
                    t.p(),
                    *__wrap_iter::<*const i32>::post_inc(&raw mut first, 0).deref(),
                );
                VectorI32Matcher::push_back_move_6(&raw mut this.matchers, t.live());
            }
        }
        this
    }

    #[inline]
    pub unsafe fn new_i32_vector_matcher(
        mut first: __wrap_iter<*mut Matcher<*const i32, i32>>,
        last: __wrap_iter<*mut Matcher<*const i32, i32>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const ConstVector<i32>>::new_i32_vector(),
            matchers: VectorI32Matcher::new(),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_VTABLE);
        while !eq_wrap_iter::<Matcher<*const i32, i32>>(first, last) {
            {
                rt::temp!(t, Matcher<*const i32, i32>);
                matcher_cast::<
                    Matcher<*const i32, i32>,
                    *const Matcher<*const i32, i32>,
                    MatcherCastImplMatcher_2<*const i32, Matcher<*const i32, i32>>,
                    false,
                    0,
                    (),
                >(
                    t.p(), __wrap_iter::<*mut Matcher<*const i32, i32>>::post_inc(&raw mut first, 0).deref()
                );
                VectorI32Matcher::push_back_move_6(&raw mut this.matchers, t.live());
            }
        }
        this
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to::<i32>(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to::<i32>(this, os)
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
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(Self::count(this)));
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
                    VectorI32Matcher::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    it,
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, string);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    string::assign_move(
                        vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
                        a,
                    );
                }
            } else {
                match_ = MatcherBase::<*const i32, i32>::matches(
                    VectorI32Matcher::index(&raw const (*this).matchers, exam_pos)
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
                    MatchResultListener::shl_2::<Message>(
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
                    rt::temp!(t, string);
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
                                print_to_string_2::<i32>(t.p(), unmatched_it);
                                t.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::<*const i32, i32>::describe_negation_to(
                    VectorI32Matcher::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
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
                let s = vector::<string, allocator<string>>::index_mut(&raw mut explanations, i) as *const string;
                if !string::empty(s) {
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
    pub unsafe fn destroy_i32_vector(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_2_VTABLE);
        VectorI32Matcher::destroy_2(&raw mut (*this).matchers);
        MatcherInterface::<*const Vector<i32>>::destroy_i32_vector(this as *mut MatcherInterface<*const Vector<i32>>);
    }

    #[inline]
    pub unsafe fn new_i32_vector_matcher(
        mut first: __wrap_iter<*mut Matcher<*const i32, i32>>,
        last: __wrap_iter<*mut Matcher<*const i32, i32>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const Vector<i32>>::new_i32_vector(),
            matchers: VectorI32Matcher::new(),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_2_VTABLE);
        while !eq_wrap_iter::<Matcher<*const i32, i32>>(first, last) {
            {
                rt::temp!(t, Matcher<*const i32, i32>);
                matcher_cast::<
                    Matcher<*const i32, i32>,
                    *const Matcher<*const i32, i32>,
                    MatcherCastImplMatcher_2<*const i32, Matcher<*const i32, i32>>,
                    false,
                    0,
                    (),
                >(
                    t.p(), __wrap_iter::<*mut Matcher<*const i32, i32>>::post_inc(&raw mut first, 0).deref()
                );
                VectorI32Matcher::push_back_move_6(&raw mut this.matchers, t.live());
            }
        }
        this
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to::<i32>(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to::<i32>(this, os)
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
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(Self::count(this)));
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
                    VectorI32Matcher::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    it,
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, string);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    string::assign_move(
                        vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
                        a,
                    );
                }
            } else {
                match_ = MatcherBase::<*const i32, i32>::matches(
                    VectorI32Matcher::index(&raw const (*this).matchers, exam_pos)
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
                    MatchResultListener::shl_2::<Message>(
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
                    rt::temp!(t, string);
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
                                print_to_string_2::<i32>(t.p(), unmatched_it);
                                t.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::<*const i32, i32>::describe_negation_to(
                    VectorI32Matcher::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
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
                let s = vector::<string, allocator<string>>::index_mut(&raw mut explanations, i) as *const string;
                if !string::empty(s) {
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

impl ElementsAreMatcherImpl<*const BasicBlockVector, Matcher<*const *mut BasicBlock, *mut BasicBlock>> {
    #[inline]
    pub unsafe fn destroy_basic_block_vector(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_BASIC_BLOCK_VECTOR_VTABLE);
        VectorBasicBlock::destroy_2(&raw mut (*this).matchers);
        MatcherInterface::<*const BasicBlockVector>::destroy_basic_block_vector(
            this as *mut MatcherInterface<*const BasicBlockVector>,
        );
    }

    #[inline]
    pub unsafe fn new_basic_block_vector(
        mut first: __wrap_iter<*mut Matcher<*const *mut BasicBlock, *mut BasicBlock>>,
        last: __wrap_iter<*mut Matcher<*const *mut BasicBlock, *mut BasicBlock>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const BasicBlockVector>::new_basic_block_vector(),
            matchers: VectorBasicBlock::new(),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_BASIC_BLOCK_VECTOR_VTABLE);
        while !eq_wrap_iter::<Matcher<*const *mut BasicBlock, *mut BasicBlock>>(first, last) {
            {
                rt::temp!(t, Matcher<*const *mut BasicBlock, *mut BasicBlock>);
                matcher_cast::<
                    Matcher<*const *mut BasicBlock, *mut BasicBlock>,
                    *const Matcher<*const *mut BasicBlock, *mut BasicBlock>,
                    MatcherCastImplMatcher_2<*const *mut BasicBlock, Matcher<*const *mut BasicBlock, *mut BasicBlock>>,
                    false,
                    0,
                    (),
                >(
                    t.p(),
                    __wrap_iter::<*mut Matcher<*const *mut BasicBlock, *mut BasicBlock>>::post_inc(&raw mut first, 0)
                        .deref(),
                );
                VectorBasicBlock::push_back_move_6(&raw mut this.matchers, t.live());
            }
        }
        this
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_to::<*mut BasicBlock>(this, os)
    }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to::<*mut BasicBlock>(this, os)
    }

    pub unsafe fn match_and_explain_by_pointer_basic_block_vector(
        this: *const Self,
        container: *const BasicBlockVector,
        listener: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_2(this, container, listener)
    }
}

impl ElementsAreMatcherImpl<*const BasicBlock, Matcher<*const *mut Node, *mut Node>> {
    #[inline]
    pub unsafe fn destroy_basic_block(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_BASIC_BLOCK_VTABLE);
        VectorNodeMatcher_2::destroy_2(&raw mut (*this).matchers);
        MatcherInterface::<*const BasicBlock>::destroy_basic_block(this as *mut MatcherInterface<*const BasicBlock>);
    }

    #[inline]
    pub unsafe fn new_basic_block(
        mut first: __wrap_iter<*mut Matcher<*const *mut Node, *mut Node>>,
        last: __wrap_iter<*mut Matcher<*const *mut Node, *mut Node>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const BasicBlock>::new_basic_block(),
            matchers: VectorNodeMatcher_2::new(),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_BASIC_BLOCK_VTABLE);
        while !eq_wrap_iter::<Matcher<*const *mut Node, *mut Node>>(first, last) {
            {
                rt::temp!(t, Matcher<*const *mut Node, *mut Node>);
                matcher_cast::<
                    Matcher<*const *mut Node, *mut Node>,
                    *const Matcher<*const *mut Node, *mut Node>,
                    MatcherCastImplMatcher_2<*const *mut Node, Matcher<*const *mut Node, *mut Node>>,
                    false,
                    0,
                    (),
                >(
                    t.p(), __wrap_iter::<*mut Matcher<*const *mut Node, *mut Node>>::post_inc(&raw mut first, 0).deref()
                );
                VectorNodeMatcher_2::push_back_move_6(&raw mut this.matchers, t.live());
            }
        }
        this
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_to::<*mut Node>(this, os)
    }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to::<*mut Node>(this, os)
    }

    pub unsafe fn match_and_explain_by_pointer_basic_block(
        this: *const Self,
        container: *const BasicBlock,
        listener: *mut MatchResultListener,
    ) -> bool {
        Self::match_and_explain_2(this, container, listener)
    }
}

impl ElementsAreMatcherImpl<*const NodeInputs, Matcher<*const *mut Node, *mut Node>> {
    #[inline]
    pub unsafe fn destroy_node_inputs(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_NODE_INPUTS_VTABLE);
        VectorNodeMatcher_2::destroy_2(&raw mut (*this).matchers);
        MatcherInterface::<*const NodeInputs>::destroy_node_inputs(this as *mut MatcherInterface<*const NodeInputs>);
    }

    #[inline]
    pub unsafe fn new_node_inputs_matcher(
        mut first: __wrap_iter<*mut Matcher<*const *mut Node, *mut Node>>,
        last: __wrap_iter<*mut Matcher<*const *mut Node, *mut Node>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const NodeInputs>::new_node_inputs(),
            matchers: VectorNodeMatcher_2::new(),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_NODE_INPUTS_VTABLE);
        while !eq_wrap_iter::<Matcher<*const *mut Node, *mut Node>>(first, last) {
            {
                rt::temp!(t, Matcher<*const *mut Node, *mut Node>);
                matcher_cast::<
                    Matcher<*const *mut Node, *mut Node>,
                    *const Matcher<*const *mut Node, *mut Node>,
                    MatcherCastImplMatcher_2<*const *mut Node, Matcher<*const *mut Node, *mut Node>>,
                    false,
                    0,
                    (),
                >(
                    t.p(), __wrap_iter::<*mut Matcher<*const *mut Node, *mut Node>>::post_inc(&raw mut first, 0).deref()
                );
                VectorNodeMatcher_2::push_back_move_6(&raw mut this.matchers, t.live());
            }
        }
        this
    }

    #[inline]
    pub unsafe fn new_node_inputs_ptr(
        mut first: __wrap_iter<*const *mut Node>,
        last: __wrap_iter<*const *mut Node>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const NodeInputs>::new_node_inputs(),
            matchers: VectorNodeMatcher_2::new(),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_NODE_INPUTS_VTABLE);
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
                >(t.p(), *__wrap_iter::<*const *mut Node>::post_inc(&raw mut first, 0).deref());
                VectorNodeMatcher_2::push_back_move_6(&raw mut this.matchers, t.live());
            }
        }
        this
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_to::<*mut Node>(this, os)
    }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to::<*mut Node>(this, os)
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
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(Self::count(this)));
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
                    VectorNodeMatcher_2::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const *mut Node, *mut Node>,
                    &it.deref(),
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, string);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    string::assign_move(
                        vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
                        a,
                    );
                }
            } else {
                match_ = MatcherBase::<*const *mut Node, *mut Node>::matches(
                    VectorNodeMatcher_2::index(&raw const (*this).matchers, exam_pos)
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
                    MatchResultListener::shl_2::<Message>(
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
                    rt::temp!(t_2, string);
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
                    VectorNodeMatcher_2::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const *mut Node, *mut Node>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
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
                let s = vector::<string, allocator<string>>::index_mut(&raw mut explanations, i) as *const string;
                if !string::empty(s) {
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

impl ElementsAreMatcherImpl<*const NodeUses, Matcher<*const *mut Node, *mut Node>> {
    #[inline]
    pub unsafe fn destroy_node_uses(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_NODE_USES_VTABLE);
        VectorNodeMatcher_2::destroy_2(&raw mut (*this).matchers);
        MatcherInterface::<*const NodeUses>::destroy_node_uses(this as *mut MatcherInterface<*const NodeUses>);
    }

    #[inline]
    pub unsafe fn new_node_uses(
        mut first: __wrap_iter<*mut Matcher<*const *mut Node, *mut Node>>,
        last: __wrap_iter<*mut Matcher<*const *mut Node, *mut Node>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const NodeUses>::new_node_uses(),
            matchers: VectorNodeMatcher_2::new(),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_NODE_USES_VTABLE);
        while !eq_wrap_iter::<Matcher<*const *mut Node, *mut Node>>(first, last) {
            {
                rt::temp!(t, Matcher<*const *mut Node, *mut Node>);
                matcher_cast::<
                    Matcher<*const *mut Node, *mut Node>,
                    *const Matcher<*const *mut Node, *mut Node>,
                    MatcherCastImplMatcher_2<*const *mut Node, Matcher<*const *mut Node, *mut Node>>,
                    false,
                    0,
                    (),
                >(
                    t.p(), __wrap_iter::<*mut Matcher<*const *mut Node, *mut Node>>::post_inc(&raw mut first, 0).deref()
                );
                VectorNodeMatcher_2::push_back_move_6(&raw mut this.matchers, t.live());
            }
        }
        this
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_to::<*mut Node>(this, os)
    }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to::<*mut Node>(this, os)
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
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(Self::count(this)));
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
                    VectorNodeMatcher_2::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const *mut Node, *mut Node>,
                    &it.deref(),
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, string);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    string::assign_move(
                        vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
                        a,
                    );
                }
            } else {
                match_ = MatcherBase::<*const *mut Node, *mut Node>::matches(
                    VectorNodeMatcher_2::index(&raw const (*this).matchers, exam_pos)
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
                    MatchResultListener::shl_2::<Message>(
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
                    rt::temp!(t_2, string);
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
                    VectorNodeMatcher_2::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const *mut Node, *mut Node>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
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
                let s = vector::<string, allocator<string>>::index_mut(&raw mut explanations, i) as *const string;
                if !string::empty(s) {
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

impl ElementsAreMatcherImpl<*const BitMask<u32, 16>> {
    #[inline]
    pub unsafe fn destroy_u32_bit_mask(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_U32_BIT_MASK_VTABLE);
        VectorI32Matcher::destroy_2(&raw mut (*this).matchers);
        MatcherInterface::<*const BitMask<u32, 16>>::destroy_u32_bit_mask(
            this as *mut MatcherInterface<*const BitMask<u32, 16>>,
        );
    }

    #[inline]
    pub unsafe fn new_u32_bit_mask(
        mut first: __wrap_iter<*mut Matcher<*const i32, i32>>,
        last: __wrap_iter<*mut Matcher<*const i32, i32>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const BitMask<u32, 16>>::new_u32_bit_mask(),
            matchers: VectorI32Matcher::new(),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_U32_BIT_MASK_VTABLE);
        while !eq_wrap_iter::<Matcher<*const i32, i32>>(first, last) {
            {
                rt::temp!(t, Matcher<*const i32, i32>);
                matcher_cast::<
                    Matcher<*const i32, i32>,
                    *const Matcher<*const i32, i32>,
                    MatcherCastImplMatcher_2<*const i32, Matcher<*const i32, i32>>,
                    false,
                    0,
                    (),
                >(
                    t.p(), __wrap_iter::<*mut Matcher<*const i32, i32>>::post_inc(&raw mut first, 0).deref()
                );
                VectorI32Matcher::push_back_move_6(&raw mut this.matchers, t.live());
            }
        }
        this
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to::<i32>(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to::<i32>(this, os)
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
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(Self::count(this)));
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
                    VectorI32Matcher::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    &it.deref(),
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, string);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    string::assign_move(
                        vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
                        a,
                    );
                }
            } else {
                match_ = MatcherBase::<*const i32, i32>::matches(
                    VectorI32Matcher::index(&raw const (*this).matchers, exam_pos)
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
                    MatchResultListener::shl_2::<Message>(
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
                    rt::temp!(t_2, string);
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
                                print_to_string_2::<i32>(t_2.p(), {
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
                    VectorI32Matcher::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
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
                let s = vector::<string, allocator<string>>::index_mut(&raw mut explanations, i) as *const string;
                if !string::empty(s) {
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

impl ElementsAreMatcherImpl<*const BitMask<usize, 8, 3>> {
    #[inline]
    pub unsafe fn destroy_usize(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_USIZE_VTABLE);
        VectorI32Matcher::destroy_2(&raw mut (*this).matchers);
        MatcherInterface::<*const BitMask<usize, 8, 3>>::destroy_usize(
            this as *mut MatcherInterface<*const BitMask<usize, 8, 3>>,
        );
    }

    #[inline]
    pub unsafe fn new_usize(
        mut first: __wrap_iter<*mut Matcher<*const i32, i32>>,
        last: __wrap_iter<*mut Matcher<*const i32, i32>>,
    ) -> Self {
        let mut this = Self {
            base: MatcherInterface::<*const BitMask<usize, 8, 3>>::new_usize(),
            matchers: VectorI32Matcher::new(),
            _of: std::marker::PhantomData,
        };
        this.base.base.vptr = rt::table!(ELEMENTS_ARE_MATCHER_IMPL_USIZE_VTABLE);
        while !eq_wrap_iter::<Matcher<*const i32, i32>>(first, last) {
            {
                rt::temp!(t, Matcher<*const i32, i32>);
                matcher_cast::<
                    Matcher<*const i32, i32>,
                    *const Matcher<*const i32, i32>,
                    MatcherCastImplMatcher_2<*const i32, Matcher<*const i32, i32>>,
                    false,
                    0,
                    (),
                >(
                    t.p(), __wrap_iter::<*mut Matcher<*const i32, i32>>::post_inc(&raw mut first, 0).deref()
                );
                VectorI32Matcher::push_back_move_6(&raw mut this.matchers, t.live());
            }
        }
        this
    }

    pub unsafe fn describe_to_by_pointer(this: *const Self, os: *mut ostream) { Self::describe_to::<i32>(this, os) }

    pub unsafe fn describe_negation_to_by_pointer(this: *const Self, os: *mut ostream) {
        Self::describe_negation_to::<i32>(this, os)
    }

    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const BitMask<usize, 8, 3>,
        listener: *mut MatchResultListener,
    ) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(Self::count(this)));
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
                    VectorI32Matcher::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    &it.deref(),
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, string);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    string::assign_move(
                        vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
                        a,
                    );
                }
            } else {
                match_ = MatcherBase::<*const i32, i32>::matches(
                    VectorI32Matcher::index(&raw const (*this).matchers, exam_pos)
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
            BitMask::<usize, 8, 3>::inc(&raw mut it);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while swiss_hash_table_helpers::ne(it, (*stl_container).end()) {
            actual_count = actual_count.wrapping_add(1);
            BitMask::<usize, 8, 3>::inc(&raw mut it);
        }
        if actual_count != Self::count(this) {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                {
                    rt::temp!(t, Message);
                    MatchResultListener::shl_2::<Message>(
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
                    BitMask::<usize, 8, 3>::inc(&raw mut unmatched_it);
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    let mut t = rt::room!(i32);
                    rt::temp!(t_2, string);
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
                                print_to_string_2::<i32>(t_2.p(), {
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
                    VectorI32Matcher::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    vector::<string, allocator<string>>::index_mut(&raw mut explanations, exam_pos),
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
                let s = vector::<string, allocator<string>>::index_mut(&raw mut explanations, i) as *const string;
                if !string::empty(s) {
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
pub static ELEMENTS_ARE_MATCHER_IMPL_I32_SPAN_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImplVtable<*const span<i32, *const i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsAreMatcherImplVtable::<*const span<i32, *const i32>, Matcher<*const i32, i32>> {
        destroy: <ElementsAreMatcherImpl<*const span<i32, *const i32>>>::destroy_i32_span,
        delete: |p0| unsafe {
            <ElementsAreMatcherImpl<*const span<i32, *const i32>>>::destroy_i32_span(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <ElementsAreMatcherImpl<*const span<i32, *const i32>>>::describe_to_by_pointer,
        describe_negation_to: <ElementsAreMatcherImpl<*const span<i32, *const i32>>>::describe_negation_to_by_pointer,
        match_and_explain: <ElementsAreMatcherImpl<*const span<i32, *const i32>>>::match_and_explain,
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_I32_SPAN_2_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImplVtable<*const span<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsAreMatcherImplVtable::<*const span<i32>, Matcher<*const i32, i32>> {
        destroy: <ElementsAreMatcherImpl<*const span<i32>>>::destroy_i32_span_2,
        delete: |p0| unsafe {
            <ElementsAreMatcherImpl<*const span<i32>>>::destroy_i32_span_2(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <ElementsAreMatcherImpl<*const span<i32>>>::describe_to_by_pointer_2,
        describe_negation_to: <ElementsAreMatcherImpl<*const span<i32>>>::describe_negation_to_by_pointer_2,
        match_and_explain: <ElementsAreMatcherImpl<*const span<i32>>>::match_and_explain_i32,
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_3_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImplVtable<*const vector<i32, allocator<i32>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsAreMatcherImplVtable::<*const vector<i32, allocator<i32>>, Matcher<*const i32, i32>> {
        destroy: <ElementsAreMatcherImpl<*const vector<i32, allocator<i32>>>>::destroy_i32_vector,
        delete: |p0| unsafe {
            <ElementsAreMatcherImpl<*const vector<i32, allocator<i32>>>>::destroy_i32_vector(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <ElementsAreMatcherImpl<*const vector<i32, allocator<i32>>>>::describe_to_by_pointer,
        describe_negation_to:
            <ElementsAreMatcherImpl<*const vector<i32, allocator<i32>>>>::describe_negation_to_by_pointer,
        match_and_explain: <ElementsAreMatcherImpl<*const vector<i32, allocator<i32>>>>::match_and_explain_by_pointer,
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_STRING_VTABLE: rt::Const<(rt::VTable<ElementsAreMatcherImplVtableString>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ElementsAreMatcherImplVtableString {
            destroy: ElementsAreMatcherImplString::destroy_string,
            delete: |p0| unsafe {
                ElementsAreMatcherImplString::destroy_string(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: ElementsAreMatcherImplString::describe_to_by_pointer,
            describe_negation_to: ElementsAreMatcherImplString::describe_negation_to_by_pointer,
            match_and_explain: ElementsAreMatcherImplString::match_and_explain,
        },
    },));

pub static ELEMENTS_ARE_MATCHER_IMPL_U8_VTABLE: rt::Const<(rt::VTable<ElementsAreMatcherImplVtableU8>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ElementsAreMatcherImplVtableU8 {
            destroy: ElementsAreMatcherImplU8::destroy_u8,
            delete: |p0| unsafe {
                ElementsAreMatcherImplU8::destroy_u8(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: ElementsAreMatcherImplU8::describe_to_by_pointer,
            describe_negation_to: ElementsAreMatcherImplU8::describe_negation_to_by_pointer,
            match_and_explain: ElementsAreMatcherImplU8::match_and_explain_u8,
        },
    },));

pub static ELEMENTS_ARE_MATCHER_IMPL_U16_VTABLE: rt::Const<(rt::VTable<ElementsAreMatcherImplVtableU16>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ElementsAreMatcherImplVtableU16 {
            destroy: ElementsAreMatcherImplU16::destroy_u16,
            delete: |p0| unsafe {
                ElementsAreMatcherImplU16::destroy_u16(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: ElementsAreMatcherImplU16::describe_to_by_pointer,
            describe_negation_to: ElementsAreMatcherImplU16::describe_negation_to_by_pointer,
            match_and_explain: ElementsAreMatcherImplU16::match_and_explain_by_pointer_u16,
        },
    },));

pub static ELEMENTS_ARE_MATCHER_IMPL_U32_ARRAY_VTABLE: rt::Const<(rt::VTable<ElementsAreMatcherImplVtableU32>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ElementsAreMatcherImplVtableU32 {
            destroy: ElementsAreMatcherImplU32::destroy_u32_array,
            delete: |p0| unsafe {
                ElementsAreMatcherImplU32::destroy_u32_array(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            describe_to: ElementsAreMatcherImplU32::describe_to_by_pointer,
            describe_negation_to: ElementsAreMatcherImplU32::describe_negation_to_by_pointer,
            match_and_explain: ElementsAreMatcherImplU32::match_and_explain,
        },
    },));

pub static ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImplVtable<*const ConstVector<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsAreMatcherImplVtable::<*const ConstVector<i32>, Matcher<*const i32, i32>> {
        destroy: <ElementsAreMatcherImpl<*const ConstVector<i32>>>::destroy_i32_vector,
        delete: |p0| unsafe {
            <ElementsAreMatcherImpl<*const ConstVector<i32>>>::destroy_i32_vector(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <ElementsAreMatcherImpl<*const ConstVector<i32>>>::describe_to_by_pointer,
        describe_negation_to: <ElementsAreMatcherImpl<*const ConstVector<i32>>>::describe_negation_to_by_pointer,
        match_and_explain: <ElementsAreMatcherImpl<*const ConstVector<i32>>>::match_and_explain,
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_I32_VECTOR_2_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImplVtable<*const Vector<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsAreMatcherImplVtable::<*const Vector<i32>, Matcher<*const i32, i32>> {
        destroy: <ElementsAreMatcherImpl<*const Vector<i32>>>::destroy_i32_vector,
        delete: |p0| unsafe {
            <ElementsAreMatcherImpl<*const Vector<i32>>>::destroy_i32_vector(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <ElementsAreMatcherImpl<*const Vector<i32>>>::describe_to_by_pointer,
        describe_negation_to: <ElementsAreMatcherImpl<*const Vector<i32>>>::describe_negation_to_by_pointer,
        match_and_explain: <ElementsAreMatcherImpl<*const Vector<i32>>>::match_and_explain,
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_BASIC_BLOCK_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImplVtable<*const BasicBlockVector, Matcher<*const *mut BasicBlock, *mut BasicBlock>>>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots:
            ElementsAreMatcherImplVtable::<*const BasicBlockVector, Matcher<*const *mut BasicBlock, *mut BasicBlock>> {
                destroy: ElementsAreMatcherImpl::<
                    *const BasicBlockVector,
                    Matcher<*const *mut BasicBlock, *mut BasicBlock>,
                >::destroy_basic_block_vector,
                delete: |p0| unsafe {
                    ElementsAreMatcherImpl::<*const BasicBlockVector, Matcher<*const *mut BasicBlock, *mut BasicBlock>>::destroy_basic_block_vector(p0);
                    rt::operator_delete(p0 as *mut rt::c_void);
                },
                describe_to: ElementsAreMatcherImpl::<
                    *const BasicBlockVector,
                    Matcher<*const *mut BasicBlock, *mut BasicBlock>,
                >::describe_to_by_pointer,
                describe_negation_to: ElementsAreMatcherImpl::<
                    *const BasicBlockVector,
                    Matcher<*const *mut BasicBlock, *mut BasicBlock>,
                >::describe_negation_to_by_pointer,
                match_and_explain: ElementsAreMatcherImpl::<
                    *const BasicBlockVector,
                    Matcher<*const *mut BasicBlock, *mut BasicBlock>,
                >::match_and_explain_by_pointer_basic_block_vector,
            },
    },
));

pub static ELEMENTS_ARE_MATCHER_IMPL_BASIC_BLOCK_VTABLE: rt::Const<(rt::VTable<ElementsAreMatcherImplVtable<*const BasicBlock, Matcher<*const *mut Node, *mut Node>>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: ElementsAreMatcherImplVtable::<*const BasicBlock, Matcher<*const *mut Node, *mut Node>> { destroy: ElementsAreMatcherImpl::<*const BasicBlock, Matcher<*const *mut Node, *mut Node>>::destroy_basic_block, delete: |p0| unsafe {
        ElementsAreMatcherImpl::<*const BasicBlock, Matcher<*const *mut Node, *mut Node>>::destroy_basic_block(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, describe_to: ElementsAreMatcherImpl::<*const BasicBlock, Matcher<*const *mut Node, *mut Node>>::describe_to_by_pointer, describe_negation_to: ElementsAreMatcherImpl::<*const BasicBlock, Matcher<*const *mut Node, *mut Node>>::describe_negation_to_by_pointer, match_and_explain: ElementsAreMatcherImpl::<*const BasicBlock, Matcher<*const *mut Node, *mut Node>>::match_and_explain_by_pointer_basic_block } },
));

pub static ELEMENTS_ARE_MATCHER_IMPL_NODE_INPUTS_VTABLE: rt::Const<(rt::VTable<ElementsAreMatcherImplVtable<*const NodeInputs, Matcher<*const *mut Node, *mut Node>>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: ElementsAreMatcherImplVtable::<*const NodeInputs, Matcher<*const *mut Node, *mut Node>> { destroy: ElementsAreMatcherImpl::<*const NodeInputs, Matcher<*const *mut Node, *mut Node>>::destroy_node_inputs, delete: |p0| unsafe {
        ElementsAreMatcherImpl::<*const NodeInputs, Matcher<*const *mut Node, *mut Node>>::destroy_node_inputs(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, describe_to: ElementsAreMatcherImpl::<*const NodeInputs, Matcher<*const *mut Node, *mut Node>>::describe_to_by_pointer, describe_negation_to: ElementsAreMatcherImpl::<*const NodeInputs, Matcher<*const *mut Node, *mut Node>>::describe_negation_to_by_pointer, match_and_explain: ElementsAreMatcherImpl::<*const NodeInputs, Matcher<*const *mut Node, *mut Node>>::match_and_explain } },
));

pub static ELEMENTS_ARE_MATCHER_IMPL_NODE_USES_VTABLE: rt::Const<(rt::VTable<ElementsAreMatcherImplVtable<*const NodeUses, Matcher<*const *mut Node, *mut Node>>>, )> = rt::Const::new((
    rt::VTable { offset_to_top: 0, type_info: std::ptr::null(), slots: ElementsAreMatcherImplVtable::<*const NodeUses, Matcher<*const *mut Node, *mut Node>> { destroy: ElementsAreMatcherImpl::<*const NodeUses, Matcher<*const *mut Node, *mut Node>>::destroy_node_uses, delete: |p0| unsafe {
        ElementsAreMatcherImpl::<*const NodeUses, Matcher<*const *mut Node, *mut Node>>::destroy_node_uses(p0);
        rt::operator_delete(p0 as *mut rt::c_void);
    }, describe_to: ElementsAreMatcherImpl::<*const NodeUses, Matcher<*const *mut Node, *mut Node>>::describe_to_by_pointer, describe_negation_to: ElementsAreMatcherImpl::<*const NodeUses, Matcher<*const *mut Node, *mut Node>>::describe_negation_to_by_pointer, match_and_explain: ElementsAreMatcherImpl::<*const NodeUses, Matcher<*const *mut Node, *mut Node>>::match_and_explain } },
));

pub static ELEMENTS_ARE_MATCHER_IMPL_U32_BIT_MASK_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImplVtable<*const BitMask<u32, 16>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsAreMatcherImplVtable::<*const BitMask<u32, 16>, Matcher<*const i32, i32>> {
        destroy: <ElementsAreMatcherImpl<*const BitMask<u32, 16>>>::destroy_u32_bit_mask,
        delete: |p0| unsafe {
            <ElementsAreMatcherImpl<*const BitMask<u32, 16>>>::destroy_u32_bit_mask(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <ElementsAreMatcherImpl<*const BitMask<u32, 16>>>::describe_to_by_pointer,
        describe_negation_to: <ElementsAreMatcherImpl<*const BitMask<u32, 16>>>::describe_negation_to_by_pointer,
        match_and_explain: <ElementsAreMatcherImpl<*const BitMask<u32, 16>>>::match_and_explain,
    },
},));

pub static ELEMENTS_ARE_MATCHER_IMPL_USIZE_VTABLE: rt::Const<(
    rt::VTable<ElementsAreMatcherImplVtable<*const BitMask<usize, 8, 3>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: ElementsAreMatcherImplVtable::<*const BitMask<usize, 8, 3>, Matcher<*const i32, i32>> {
        destroy: <ElementsAreMatcherImpl<*const BitMask<usize, 8, 3>>>::destroy_usize,
        delete: |p0| unsafe {
            <ElementsAreMatcherImpl<*const BitMask<usize, 8, 3>>>::destroy_usize(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <ElementsAreMatcherImpl<*const BitMask<usize, 8, 3>>>::describe_to_by_pointer,
        describe_negation_to: <ElementsAreMatcherImpl<*const BitMask<usize, 8, 3>>>::describe_negation_to_by_pointer,
        match_and_explain: <ElementsAreMatcherImpl<*const BitMask<usize, 8, 3>>>::match_and_explain,
    },
},));

impl UnorderedElementsAreMatcherImpl<*const MapI32UseCounterFeature> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_matcher_interface.base.vptr =
            rt::table!(UNORDERED_ELEMENTS_ARE_MATCHER_IMPL_USE_COUNTER_FEATURE_VTABLE);
        vector::<MatcherUseCounterFeature, allocator<MatcherUseCounterFeature>>::destroy_2(&raw mut (*this).matchers);
        UnorderedElementsAreMatcherImplBase::destroy(&raw mut (*this).base_unordered_elements_are_matcher_impl_base);
        MatcherInterface::<*const MapI32UseCounterFeature>::destroy_use_counter_feature(
            this as *mut MatcherInterface<*const MapI32UseCounterFeature>,
        );
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        matcher_flags: UnorderedMatcherRequireFlags,
        mut first: __wrap_iter<*const pair<UseCounterFeature, i32>>,
        last: __wrap_iter<*const pair<UseCounterFeature, i32>>,
    ) {
        *(this as *mut MatcherInterface<*const MapI32UseCounterFeature>) =
            MatcherInterface::<*const MapI32UseCounterFeature>::new_use_counter_feature();
        (*this).base_unordered_elements_are_matcher_impl_base = UnorderedElementsAreMatcherImplBase::new(matcher_flags);
        (*this).base_matcher_interface.base.vptr =
            rt::table!(UNORDERED_ELEMENTS_ARE_MATCHER_IMPL_USE_COUNTER_FEATURE_VTABLE);
        (*this).matchers = vector::<MatcherUseCounterFeature, allocator<MatcherUseCounterFeature>>::new();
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
                >(t.p(), *first.deref());
                vector::<MatcherUseCounterFeature, allocator<MatcherUseCounterFeature>>::push_back_move_6(
                    &raw mut (*this).matchers,
                    t.live(),
                );
            }
            __wrap_iter::<*const pair<UseCounterFeature, i32>>::inc(&raw mut first);
        }
        for m in rt::each(
            vector::<MatcherUseCounterFeature, allocator<MatcherUseCounterFeature>>::begin_mut(
                &raw mut (*this).matchers,
            )
            .__i,
            vector::<MatcherUseCounterFeature, allocator<MatcherUseCounterFeature>>::end_mut(&raw mut (*this).matchers)
                .__i,
        ) {
            vector::<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>>::push_back_move(
                UnorderedElementsAreMatcherImplBase::matcher_describers(
                    &raw mut (*this).base_unordered_elements_are_matcher_impl_base,
                ),
                MatcherBaseUseCounterFeature::get_describer(m as *const MatcherBaseUseCounterFeature),
            );
        }
    }

    /// Describes what this matcher does.
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        UnorderedElementsAreMatcherImplBase::describe_to_impl(
            &raw const (*this).base_unordered_elements_are_matcher_impl_base,
            os,
        );
    }

    /// Describes what the negation of this matcher does.
    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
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
        rt::scoped!(vector<string, allocator<string>>, element_printouts = vector::<string, allocator<string>>::new());
        let mut matrix = rt::room!(MatchMatrix);
        Self::analyze_elements(
            &raw mut matrix,
            this,
            MapI32UseCounterFeature::begin_3(stl_container),
            MapI32UseCounterFeature::end_4(stl_container),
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
        mut elem_first: MapConstIteratorI32UseCounterFeature,
        elem_last: MapConstIteratorI32UseCounterFeature,
        element_printouts: *mut vector<string, allocator<string>>,
        listener: *mut MatchResultListener,
    ) {
        vector::<string, allocator<string>>::clear_2(element_printouts);
        rt::scoped!(vector<i8, allocator<i8>>, did_match = vector::<i8, allocator<i8>>::new());
        let mut num_elements: usize = 0;
        rt::scoped!(DummyMatchResultListener, dummy = DummyMatchResultListener::new());
        while ne_tree_const_iterator::<UseCounterFeature, i32, TreeNodeI32UseCounterFeature>(elem_first, elem_last) {
            if MatchResultListener::is_interested(listener) {
                {
                    rt::temp!(t, string);
                    print_to_string_5::<pair<UseCounterFeature, i32>, UseCounterFeature, i32>(
                        t.p(),
                        MapConstIteratorI32UseCounterFeature::deref(&raw const elem_first),
                    );
                    vector::<string, allocator<string>>::push_back(element_printouts, t.live());
                }
            }
            let mut irhs: usize = 0;
            while irhs
                != vector::<MatcherUseCounterFeature, allocator<MatcherUseCounterFeature>>::size(
                    &raw const (*this).matchers,
                )
            {
                vector::<i8, allocator<i8>>::push_back_move_3(
                    &raw mut did_match,
                    MatcherBaseUseCounterFeature::match_and_explain(
                        vector::<MatcherUseCounterFeature, allocator<MatcherUseCounterFeature>>::index(
                            &raw const (*this).matchers,
                            irhs,
                        ) as *const MatcherBaseUseCounterFeature,
                        MapConstIteratorI32UseCounterFeature::deref(&raw const elem_first),
                        &raw mut dummy as *mut MatchResultListener,
                    ) as i8,
                );
                irhs = irhs.wrapping_add(1);
            }
            num_elements = num_elements.wrapping_add(1);
            MapConstIteratorI32UseCounterFeature::inc(&raw mut elem_first);
        }
        *ret = MatchMatrix::new(
            num_elements,
            vector::<MatcherUseCounterFeature, allocator<MatcherUseCounterFeature>>::size(&raw const (*this).matchers),
        );
        let _matrix = rt::guard(ret);
        let mut did_match_iter =
            __wrap_iter::<*const i8>::from_ptr(vector::<i8, allocator<i8>>::begin_mut(&raw mut did_match));
        let mut ilhs: usize = 0;
        while ilhs != num_elements {
            let mut irhs: usize = 0;
            while irhs
                != vector::<MatcherUseCounterFeature, allocator<MatcherUseCounterFeature>>::size(
                    &raw const (*this).matchers,
                )
            {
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

impl UnorderedElementsAreMatcherImpl<*const NodeUses, *mut Node> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base_matcher_interface.base.vptr = rt::table!(UNORDERED_ELEMENTS_ARE_MATCHER_IMPL_NODE_USES_VTABLE);
        VectorNodeMatcher_2::destroy_2(&raw mut (*this).matchers);
        UnorderedElementsAreMatcherImplBase::destroy(&raw mut (*this).base_unordered_elements_are_matcher_impl_base);
        MatcherInterface::<*const NodeUses>::destroy_node_uses(this as *mut MatcherInterface<*const NodeUses>);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        matcher_flags: UnorderedMatcherRequireFlags,
        mut first: __wrap_iter<*mut Matcher<*const *mut Node, *mut Node>>,
        last: __wrap_iter<*mut Matcher<*const *mut Node, *mut Node>>,
    ) {
        *(this as *mut MatcherInterface<*const NodeUses>) = MatcherInterface::<*const NodeUses>::new_node_uses();
        (*this).base_unordered_elements_are_matcher_impl_base = UnorderedElementsAreMatcherImplBase::new(matcher_flags);
        (*this).base_matcher_interface.base.vptr = rt::table!(UNORDERED_ELEMENTS_ARE_MATCHER_IMPL_NODE_USES_VTABLE);
        (*this).matchers = VectorNodeMatcher_2::new();
        while !eq_wrap_iter::<Matcher<*const *mut Node, *mut Node>>(first, last) {
            {
                rt::temp!(t, Matcher<*const *mut Node, *mut Node>);
                matcher_cast::<
                    Matcher<*const *mut Node, *mut Node>,
                    *const Matcher<*const *mut Node, *mut Node>,
                    MatcherCastImplMatcher_2<*const *mut Node, Matcher<*const *mut Node, *mut Node>>,
                    false,
                    0,
                    (),
                >(t.p(), first.deref());
                VectorNodeMatcher_2::push_back_move_6(&raw mut (*this).matchers, t.live());
            }
            __wrap_iter::<*mut Matcher<*const *mut Node, *mut Node>>::inc(&raw mut first);
        }
        for m in rt::each(
            VectorNodeMatcher_2::begin_mut(&raw mut (*this).matchers).__i,
            VectorNodeMatcher_2::end_mut(&raw mut (*this).matchers).__i,
        ) {
            vector::<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>>::push_back_move(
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
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        UnorderedElementsAreMatcherImplBase::describe_to_impl(
            &raw const (*this).base_unordered_elements_are_matcher_impl_base,
            os,
        );
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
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
        rt::scoped!(vector<string, allocator<string>>, element_printouts = vector::<string, allocator<string>>::new());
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
        element_printouts: *mut vector<string, allocator<string>>,
        listener: *mut MatchResultListener,
    ) {
        vector::<string, allocator<string>>::clear_2(element_printouts);
        rt::scoped!(vector<i8, allocator<i8>>, did_match = vector::<i8, allocator<i8>>::new());
        let mut num_elements: usize = 0;
        rt::scoped!(DummyMatchResultListener, dummy = DummyMatchResultListener::new());
        while elem_first.ne(elem_last) {
            if MatchResultListener::is_interested(listener) {
                {
                    let mut t = rt::room!(*mut Node);
                    rt::temp!(t_2, string);
                    print_to_string_ptr::<*mut Node, Node>(t_2.p(), {
                        t = elem_first.deref();
                        &raw const t
                    });
                    vector::<string, allocator<string>>::push_back(element_printouts, t_2.live());
                }
            }
            let mut irhs: usize = 0;
            while irhs != VectorNodeMatcher_2::size(&raw const (*this).matchers) {
                vector::<i8, allocator<i8>>::push_back_move_3(
                    &raw mut did_match,
                    MatcherBase::<*const *mut Node, *mut Node>::match_and_explain(
                        VectorNodeMatcher_2::index(&raw const (*this).matchers, irhs)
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
        *ret = MatchMatrix::new(num_elements, VectorNodeMatcher_2::size(&raw const (*this).matchers));
        let _matrix = rt::guard(ret);
        let mut did_match_iter =
            __wrap_iter::<*const i8>::from_ptr(vector::<i8, allocator<i8>>::begin_mut(&raw mut did_match));
        let mut ilhs: usize = 0;
        while ilhs != num_elements {
            let mut irhs: usize = 0;
            while irhs != VectorNodeMatcher_2::size(&raw const (*this).matchers) {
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
    rt::VTable<UnorderedElementsAreMatcherImplVtable<*const MapI32UseCounterFeature>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnorderedElementsAreMatcherImplVtable::<*const MapI32UseCounterFeature, pair<UseCounterFeature, i32>> {
        destroy: <UnorderedElementsAreMatcherImpl<*const MapI32UseCounterFeature>>::destroy,
        delete: |p0| unsafe {
            <UnorderedElementsAreMatcherImpl<*const MapI32UseCounterFeature>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: <UnorderedElementsAreMatcherImpl<*const MapI32UseCounterFeature>>::describe_to,
        describe_negation_to: <UnorderedElementsAreMatcherImpl<*const MapI32UseCounterFeature>>::describe_negation_to,
        match_and_explain: <UnorderedElementsAreMatcherImpl<*const MapI32UseCounterFeature>>::match_and_explain,
    },
},));

pub static UNORDERED_ELEMENTS_ARE_MATCHER_IMPL_NODE_USES_VTABLE: rt::Const<(
    rt::VTable<UnorderedElementsAreMatcherImplVtable<*const NodeUses, *mut Node>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: UnorderedElementsAreMatcherImplVtable::<*const NodeUses, *mut Node> {
        destroy: UnorderedElementsAreMatcherImpl::<*const NodeUses, *mut Node>::destroy,
        delete: |p0| unsafe {
            UnorderedElementsAreMatcherImpl::<*const NodeUses, *mut Node>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        describe_to: UnorderedElementsAreMatcherImpl::<*const NodeUses, *mut Node>::describe_to,
        describe_negation_to: UnorderedElementsAreMatcherImpl::<*const NodeUses, *mut Node>::describe_negation_to,
        match_and_explain: UnorderedElementsAreMatcherImpl::<*const NodeUses, *mut Node>::match_and_explain,
    },
},));

impl UnorderedElementsAreMatcher<tuple<*mut Node, *mut Node, *mut Node>> {
    #[inline]
    pub unsafe fn from_node(args: *const tuple<*mut Node, *mut Node, *mut Node>) -> Self { Self { matchers: *args } }
}

impl ElementsAreMatcher<tuple_0> {
    #[inline]
    pub unsafe fn to_u32_bit_mask_matcher_tuple(ret: *mut MatcherU32, this: *const Self) {
        rt::scoped!(VectorI32Matcher, matchers = VectorI32Matcher::new());
        VectorI32Matcher::reserve_2(&raw mut matchers, 0);
        MatcherU32::construct_from_u32_bit_mask(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImpl<*const BitMask<u32, 16>>>())
                    as *mut ElementsAreMatcherImpl<*const BitMask<u32, 16>>,
                <ElementsAreMatcherImpl<*const BitMask<u32, 16>>>::new_u32_bit_mask(
                    VectorI32Matcher::begin_mut(&raw mut matchers),
                    VectorI32Matcher::end_mut(&raw mut matchers),
                ),
            ) as *const MatcherInterface<*const BitMask<u32, 16>>,
        );
    }

    #[inline]
    pub unsafe fn to_usize_bit_mask_matcher_tuple(ret: *mut MatcherUsize, this: *const Self) {
        rt::scoped!(VectorI32Matcher, matchers = VectorI32Matcher::new());
        VectorI32Matcher::reserve_2(&raw mut matchers, 0);
        MatcherUsize::construct_from_usize(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImpl<*const BitMask<usize, 8, 3>>>())
                    as *mut ElementsAreMatcherImpl<*const BitMask<usize, 8, 3>>,
                <ElementsAreMatcherImpl<*const BitMask<usize, 8, 3>>>::new_usize(
                    VectorI32Matcher::begin_mut(&raw mut matchers),
                    VectorI32Matcher::end_mut(&raw mut matchers),
                ),
            ) as *const MatcherInterface<*const BitMask<usize, 8, 3>>,
        );
    }
}

impl ElementsAreMatcher<tuple_1<*const i8>> {
    #[inline]
    pub unsafe fn to_string_vector_matcher(ret: *mut MatcherStringVector, this: *const Self) {
        rt::scoped!(vector<MatcherString, allocator<MatcherString>>, matchers = vector::<MatcherString, allocator<MatcherString>>::new());
        vector::<MatcherString, allocator<MatcherString>>::reserve_2(&raw mut matchers, 1);
        transform_tuple_values::<string, tuple_1<*const i8>, MatcherString>(
            rt::zeroed!(CastAndAppendTransform<*const string>),
            &raw const (*this).matchers,
            back_inserter::<vector<MatcherString, allocator<MatcherString>>>(&raw mut matchers),
        );
        MatcherStringVector::construct_from_string_vector(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImplString>()) as *mut ElementsAreMatcherImplString,
                ElementsAreMatcherImplString::new_string(
                    vector::<MatcherString, allocator<MatcherString>>::begin_mut(&raw mut matchers),
                    vector::<MatcherString, allocator<MatcherString>>::end_mut(&raw mut matchers),
                ),
            ) as *const MatcherInterface<*const vector<string, allocator<string>>>,
        );
    }
}

impl ElementsAreMatcherI32 {
    #[inline]
    pub unsafe fn to_u32_array_matcher(ret: *mut Matcher<*const [u32; 4], [u32; 4]>, this: *const Self) {
        rt::scoped!(VectorU32Matcher, matchers = VectorU32Matcher::new());
        VectorU32Matcher::reserve_2(&raw mut matchers, 4);
        transform_tuple_values_3::<u32, i32>(
            rt::zeroed!(CastAndAppendTransform<*const u32>),
            &raw const (*this).matchers,
            back_inserter::<VectorU32Matcher>(&raw mut matchers),
        );
        Matcher::<*const [u32; 4], [u32; 4]>::construct_from_u32_array(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImplU32>()) as *mut ElementsAreMatcherImplU32,
                ElementsAreMatcherImplU32::new_u32_array(
                    VectorU32Matcher::begin_mut(&raw mut matchers),
                    VectorU32Matcher::end_mut(&raw mut matchers),
                ),
            ) as *const MatcherInterface<*const [u32; 4]>,
        );
    }
}

impl ElementsAreMatcher<tuple<i32, i32, i32>> {
    #[inline]
    pub unsafe fn to_i32_vector_matcher_vector_2(
        ret: *mut Matcher<*const Vector<i32>, Vector<i32>>,
        this: *const Self,
    ) {
        rt::scoped!(VectorI32Matcher, matchers = VectorI32Matcher::new());
        VectorI32Matcher::reserve_2(&raw mut matchers, 3);
        transform_tuple_values_4::<i32, i32>(
            rt::zeroed!(CastAndAppendTransform<*const i32>),
            &raw const (*this).matchers,
            back_inserter::<VectorI32Matcher>(&raw mut matchers),
        );
        Matcher::<*const Vector<i32>, Vector<i32>>::construct_from_i32_vector(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImpl<*const Vector<i32>>>())
                    as *mut ElementsAreMatcherImpl<*const Vector<i32>>,
                <ElementsAreMatcherImpl<*const Vector<i32>>>::new_i32_vector_matcher(
                    VectorI32Matcher::begin_mut(&raw mut matchers),
                    VectorI32Matcher::end_mut(&raw mut matchers),
                ),
            ) as *const MatcherInterface<*const Vector<i32>>,
        );
    }
}

impl ElementsAreMatcher<TupleI32I32> {
    #[inline]
    pub unsafe fn to_i32_span_matcher_2(ret: *mut MatcherI32Span, this: *const Self) {
        rt::scoped!(VectorI32Matcher, matchers = VectorI32Matcher::new());
        VectorI32Matcher::reserve_2(&raw mut matchers, 2);
        transform_tuple_values_2::<i32, TupleI32I32>(
            rt::zeroed!(CastAndAppendTransform<*const i32>),
            &raw const (*this).matchers,
            back_inserter::<VectorI32Matcher>(&raw mut matchers),
        );
        MatcherI32Span::construct_from_i32_span(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImpl<*const span<i32, *const i32>>>())
                    as *mut ElementsAreMatcherImpl<*const span<i32, *const i32>>,
                <ElementsAreMatcherImpl<*const span<i32, *const i32>>>::new_i32_span_matcher(
                    VectorI32Matcher::begin_mut(&raw mut matchers),
                    VectorI32Matcher::end_mut(&raw mut matchers),
                ),
            ) as *const MatcherInterface<*const span<i32, *const i32>>,
        );
    }
}

impl ElementsAreMatcher<tuple_1_2<*mut Node>> {
    #[inline]
    pub unsafe fn to_node_uses_matcher(ret: *mut Matcher<*const NodeUses, NodeUses>, this: *const Self) {
        rt::scoped!(VectorNodeMatcher_2, matchers = VectorNodeMatcher_2::new());
        VectorNodeMatcher_2::reserve_2(&raw mut matchers, 1);
        transform_tuple_values::<*mut Node, tuple_1_2<*mut Node>, Matcher<*const *mut Node, *mut Node>>(
            rt::zeroed!(CastAndAppendTransform<*const *mut Node>),
            &raw const (*this).matchers,
            back_inserter::<VectorNodeMatcher_2>(&raw mut matchers),
        );
        Matcher::<*const NodeUses, NodeUses>::construct_from_node_uses(
            ret,
            rt::new_at(
                rt::operator_new(
                    size_of::<ElementsAreMatcherImpl<*const NodeUses, Matcher<*const *mut Node, *mut Node>>>(),
                ) as *mut ElementsAreMatcherImpl<*const NodeUses, Matcher<*const *mut Node, *mut Node>>,
                ElementsAreMatcherImpl::<*const NodeUses, Matcher<*const *mut Node, *mut Node>>::new_node_uses(
                    VectorNodeMatcher_2::begin_mut(&raw mut matchers),
                    VectorNodeMatcher_2::end_mut(&raw mut matchers),
                ),
            ) as *const MatcherInterface<*const NodeUses>,
        );
    }
}

/// Implements unordered_elements_are_array(), is_subset_of(), and IsSupersetOf().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedElementsAreArrayMatcher {
    pub match_flags: UnorderedMatcherRequireFlags,
    pub matchers: VectorUseCounterFeature,
}

impl UnorderedElementsAreArrayMatcher {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            match_flags: (*other).match_flags,
            matchers: VectorUseCounterFeature::new_move(&raw mut (*other).matchers),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorUseCounterFeature::destroy(&raw mut (*this).matchers); }

    #[inline]
    pub unsafe fn new(
        match_flags: UnorderedMatcherRequireFlags,
        first: *const pair<UseCounterFeature, i32>,
        last: *const pair<UseCounterFeature, i32>,
    ) -> Self {
        Self { match_flags, matchers: VectorUseCounterFeature::with_first_first_use_counter_feature(first, last) }
    }

    #[inline]
    pub unsafe fn to_use_counter_feature_map_matcher(
        ret: *mut Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature>,
        this: *const Self,
    ) {
        let p = rt::operator_new(size_of::<UnorderedElementsAreMatcherImpl<*const MapI32UseCounterFeature>>())
            as *mut UnorderedElementsAreMatcherImpl<*const MapI32UseCounterFeature>;
        <UnorderedElementsAreMatcherImpl<*const MapI32UseCounterFeature>>::construct(
            p,
            (*this).match_flags,
            VectorUseCounterFeature::begin(&raw const (*this).matchers),
            VectorUseCounterFeature::end(&raw const (*this).matchers),
        );
        Matcher::<*const MapI32UseCounterFeature, MapI32UseCounterFeature>::construct_from_use_counter_feature(
            ret,
            p as *const MatcherInterface<*const MapI32UseCounterFeature>,
        );
    }
}

impl rt::Destroy for UnorderedElementsAreArrayMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut UnorderedElementsAreArrayMatcher) { UnorderedElementsAreArrayMatcher::destroy(this) }
}

impl ElementsAreArrayMatcher<u8> {
    #[inline]
    pub unsafe fn new_move_u8(other: *mut Self) -> Self {
        Self { matchers: vector::<u8, allocator<u8>>::new_copy_vector(&raw const (*other).matchers) }
    }

    #[inline]
    pub unsafe fn new_str(first: __wrap_iter<*const u8>, last: __wrap_iter<*const u8>) -> Self {
        Self { matchers: vector::<u8, allocator<u8>>::with_first_first_2::<__wrap_iter<*const u8>>(first, last) }
    }

    #[inline]
    pub unsafe fn to_u8_vector_matcher(ret: *mut MatcherU8, this: *const Self) {
        MatcherU8::construct_from_u8(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImplU8>()) as *mut ElementsAreMatcherImplU8,
                ElementsAreMatcherImplU8::new_u8_str(
                    vector::<u8, allocator<u8>>::begin(&raw const (*this).matchers),
                    vector::<u8, allocator<u8>>::end(&raw const (*this).matchers),
                ),
            ) as *const MatcherInterface<*const vector<u8, allocator<u8>>>,
        );
    }
}

impl ElementsAreArrayMatcher<i32> {
    #[inline]
    pub unsafe fn to_i32_span_matcher(ret: *mut MatcherI32Span, this: *const Self) {
        MatcherI32Span::construct_from_i32_span(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImpl<*const span<i32, *const i32>>>())
                    as *mut ElementsAreMatcherImpl<*const span<i32, *const i32>>,
                <ElementsAreMatcherImpl<*const span<i32, *const i32>>>::new_i32_span_ptr(
                    vector::<i32, allocator<i32>>::begin(&raw const (*this).matchers),
                    vector::<i32, allocator<i32>>::end(&raw const (*this).matchers),
                ),
            ) as *const MatcherInterface<*const span<i32, *const i32>>,
        );
    }

    #[inline]
    pub unsafe fn to_i32_span_matcher_2(ret: *mut Matcher<*const span<i32>, span<i32>>, this: *const Self) {
        Matcher::<*const span<i32>, span<i32>>::construct_from_i32_span_2(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImpl<*const span<i32>>>())
                    as *mut ElementsAreMatcherImpl<*const span<i32>>,
                <ElementsAreMatcherImpl<*const span<i32>>>::new_i32_span_ptr_2(
                    vector::<i32, allocator<i32>>::begin(&raw const (*this).matchers),
                    vector::<i32, allocator<i32>>::end(&raw const (*this).matchers),
                ),
            ) as *const MatcherInterface<*const span<i32>>,
        );
    }

    #[inline]
    pub unsafe fn to_i32_vector_matcher(
        ret: *mut Matcher<*const ConstVector<i32>, ConstVector<i32>>,
        this: *const Self,
    ) {
        Matcher::<*const ConstVector<i32>, ConstVector<i32>>::construct_from_i32_vector(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImpl<*const ConstVector<i32>>>())
                    as *mut ElementsAreMatcherImpl<*const ConstVector<i32>>,
                <ElementsAreMatcherImpl<*const ConstVector<i32>>>::new_i32_vector_ptr(
                    vector::<i32, allocator<i32>>::begin(&raw const (*this).matchers),
                    vector::<i32, allocator<i32>>::end(&raw const (*this).matchers),
                ),
            ) as *const MatcherInterface<*const ConstVector<i32>>,
        );
    }
}

impl ElementsAreArrayMatcher<u16> {
    #[inline]
    pub unsafe fn to_u16_vector_matcher(ret: *mut MatcherU16, this: *const Self) {
        MatcherU16::construct_from_u16(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImplU16>()) as *mut ElementsAreMatcherImplU16,
                ElementsAreMatcherImplU16::new_u16(
                    vector::<u16, allocator<u16>>::begin(&raw const (*this).matchers),
                    vector::<u16, allocator<u16>>::end(&raw const (*this).matchers),
                ),
            ) as *const MatcherInterface<*const vector<u16, allocator<u16>>>,
        );
    }
}

impl ElementsAreArrayMatcher<*mut Node> {
    #[inline]
    pub unsafe fn to_node_inputs_matcher(ret: *mut Matcher<*const NodeInputs, NodeInputs>, this: *const Self) {
        Matcher::<*const NodeInputs, NodeInputs>::construct_from_node_inputs(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<
                    ElementsAreMatcherImpl<*const NodeInputs, Matcher<*const *mut Node, *mut Node>>,
                >())
                    as *mut ElementsAreMatcherImpl<*const NodeInputs, Matcher<*const *mut Node, *mut Node>>,
                ElementsAreMatcherImpl::<*const NodeInputs, Matcher<*const *mut Node, *mut Node>>::new_node_inputs_ptr(
                    vector::<*mut Node, allocator<*mut Node>>::begin(&raw const (*this).matchers),
                    vector::<*mut Node, allocator<*mut Node>>::end(&raw const (*this).matchers),
                ),
            ) as *const MatcherInterface<*const NodeInputs>,
        );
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
    *ret = ElementsAreArrayMatcher::<u8>::new_str(first, last);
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
    *ret = UnorderedElementsAreArrayMatcher::new(UnorderedMatcherRequire::EXACT_MATCH, first, last);
}

#[inline]
pub unsafe fn unordered_elements_are_array(
    ret: *mut UnorderedElementsAreArrayMatcher,
    xs: initializer_list<pair<UseCounterFeature, i32>>,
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
        matcher_cast::<
            Matcher<*const EmbedderStackState, EmbedderStackState>,
            EmbedderStackState,
            MatcherCastImpl<*const EmbedderStackState, EmbedderStackState>,
            true,
            0,
            (),
        >(t.p(), matcher);
        *t_2.p() = FieldMatcher::new(field, t.live());
        make_polymorphic_matcher::<FieldMatcher>(ret, t_2.live());
    }
}

// String matchers.

/// Matches a string equal to str.
pub unsafe fn str_eq(ret: *mut PolymorphicMatcher<StrEqualityMatcher>, str_: *const i8) {
    make_polymorphic_matcher::<StrEqualityMatcher>(
        ret,
        &rt::scoped(StrEqualityMatcher::new(
            &mut rt::scoped(string::with_s(str_, rt::zeroed!(allocator<i8>))).0,
            true,
            true,
        ))
        .0,
    );
}

/// Creates a matcher that matches any string, std::string, or C string
/// that contains the given substring.
pub unsafe fn has_substr_str(ret: *mut PolymorphicMatcher<HasSubstrMatcher>, substring: *const i8) {
    make_polymorphic_matcher::<HasSubstrMatcher>(
        ret,
        &rt::scoped(HasSubstrMatcher::new(&rt::scoped(string::with_s(substring, rt::zeroed!(allocator<i8>))).0)).0,
    );
}

pub unsafe fn has_substr_string(ret: *mut PolymorphicMatcher<HasSubstrMatcher>, substring: *const string) {
    make_polymorphic_matcher::<HasSubstrMatcher>(
        ret,
        &rt::scoped(HasSubstrMatcher::new(&rt::scoped(string::new_copy(substring)).0)).0,
    );
}

/// Matches a string that starts with 'prefix' (case-sensitive).
pub unsafe fn starts_with(ret: *mut PolymorphicMatcher<StartsWithMatcher>, prefix: *const [i8; 37]) {
    make_polymorphic_matcher::<StartsWithMatcher>(
        ret,
        &rt::scoped(StartsWithMatcher::new(
            &rt::scoped(string::with_s(prefix as *const i8, rt::zeroed!(allocator<i8>))).0,
        ))
        .0,
    );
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

pub unsafe fn elements_are() -> ElementsAreMatcher<tuple_0> { ElementsAreMatcher::new(make_tuple()) }

pub unsafe fn elements_are_i32_i32(
    matchers: i32,
    matchers_2: i32,
    matchers_3: i32,
    matchers_4: i32,
) -> ElementsAreMatcherI32 {
    ElementsAreMatcherI32::new(make_tuple_11::<i32>(matchers, matchers_2, matchers_3, matchers_4))
}

pub unsafe fn elements_are_i32(
    matchers: i32,
    matchers_2: i32,
    matchers_3: i32,
) -> ElementsAreMatcher<tuple<i32, i32, i32>> {
    ElementsAreMatcher::new(make_tuple_12::<i32>(matchers, matchers_2, matchers_3))
}

pub unsafe fn elements_are_node_node_node(
    matchers: *mut Node,
    matchers_2: *mut Node,
    matchers_3: *mut Node,
    matchers_4: *mut Node,
    matchers_5: *mut Node,
) -> ElementsAreMatcher<TupleNodeNode> {
    ElementsAreMatcher::new_2(&make_tuple_node(matchers, matchers_2, matchers_3, matchers_4, matchers_5))
}

pub unsafe fn elements_are_node_node(
    matchers: *mut Node,
    matchers_2: *mut Node,
    matchers_3: *mut Node,
    matchers_4: *mut Node,
) -> ElementsAreMatcherNode {
    ElementsAreMatcherNode::new_2(&make_tuple_11::<*mut Node>(matchers, matchers_2, matchers_3, matchers_4))
}

pub unsafe fn elements_are_node(
    matchers: *mut Node,
    matchers_2: *mut Node,
    matchers_3: *mut Node,
) -> ElementsAreMatcher<tuple<*mut Node, *mut Node, *mut Node>> {
    ElementsAreMatcher::new_2(&make_tuple_12::<*mut Node>(matchers, matchers_2, matchers_3))
}

pub unsafe fn unordered_elements_are_node_node(
    matchers: *mut Node,
    matchers_2: *mut Node,
    matchers_3: *mut Node,
) -> UnorderedElementsAreMatcher<tuple<*mut Node, *mut Node, *mut Node>> {
    UnorderedElementsAreMatcher::<tuple<*mut Node, *mut Node, *mut Node>>::from_node(&make_tuple_12::<*mut Node>(
        matchers, matchers_2, matchers_3,
    ))
}

pub unsafe fn unordered_elements_are_node(
    matchers: *mut Node,
    matchers_2: *mut Node,
) -> UnorderedElementsAreMatcher<tuple_2<*mut Node, *mut Node>> {
    UnorderedElementsAreMatcher::new(make_tuple_4::<*mut Node, tuple_2<*mut Node, *mut Node>>(matchers, matchers_2))
}

pub unsafe fn unordered_elements_are(matchers: *mut Node) -> UnorderedElementsAreMatcher<tuple_1_2<*mut Node>> {
    UnorderedElementsAreMatcher::new(make_tuple_14::<*mut Node, tuple_1_2<*mut Node>>(matchers))
}

/// Define variadic matcher versions.
pub unsafe fn all_of(
    ret: *mut VariadicMatcherAllOfMatcherImpl,
    matchers: *const Matcher<*mut Node>,
    matchers_2: *const Matcher<*mut Node>,
) {
    *ret = VariadicMatcherAllOfMatcherImpl::new::<*const Matcher<*mut Node>>(matchers, matchers_2);
}

pub unsafe fn any_of_ends_with_matcher(
    ret: *mut VariadicMatcher<TupleStringEndsWithMatcher>,
    matchers: *const PolymorphicMatcher<EndsWithMatcher>,
    matchers_2: *const PolymorphicMatcher<HasSubstrMatcher>,
    matchers_3: *const PolymorphicMatcher<HasSubstrMatcher>,
    matchers_4: *const PolymorphicMatcher<HasSubstrMatcher>,
) {
    VariadicMatcher::<TupleStringEndsWithMatcher>::construct(ret, matchers, matchers_2, matchers_3, matchers_4);
}

pub unsafe fn any_of_has_substr_matcher(
    ret: *mut VariadicMatcher<TupleStringHasSubstrMatcher>,
    matchers: *const PolymorphicMatcher<HasSubstrMatcher>,
    matchers_2: *const PolymorphicMatcher<HasSubstrMatcher>,
) {
    *ret = VariadicMatcher::<TupleStringHasSubstrMatcher>::new::<*const PolymorphicMatcher<HasSubstrMatcher>>(
        matchers, matchers_2,
    );
}
