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

use crate::include::v8_maybe;
use crate::include::v8_maybe::NewWithZone;
use crate::lib::iterator::back_insert_iterator;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::tuple::{
    TupleI32I32I32, make_tuple_14, make_tuple_4, make_tuple_6, make_tuple_i8, tuple, tuple_1, tuple_1_3, tuple_4,
    tuple_6,
};
use crate::lib::type_traits::{false_type, integral_constant};
use crate::lib::vector::vector;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::NewWithU;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    DescribeTo, EqMatcher, MatchResultListener, Matcher, MatcherBase, MatcherDescriberInterface, MatcherI32Span,
    MatcherI32Vector, MatcherInterface, MatcherString, MatcherStringVector, MatcherTask, MatcherU16, MatcherU32,
    MatcherU8, MatcherUseCounterFeature, MatcherUsize, NewCopy, NewMove, PolymorphicMatcher,
    PolymorphicMatcherMonomorphicImpl, make_polymorphic_matcher, make_polymorphic_matcher_2,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::{Message, print_message};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_internal::Double;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_string::String;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::src::gtest_assertion_result::{assertion_failure, assertion_success};
#[cfg(feature = "unittests")]
use crate::lib::map::MapI32UseCounterFeature;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleIsolateLocal, TupleNodeMatcherNode, TupleNodeMatcherU32, TupleNodeNode, TupleNodeNodeNode,
    TupleStringEndsWithMatcher, TupleTask, TupleTaskMatcherF64, TupleUniquePtr, get_copy_local_1, get_copy_matcher_0,
    get_copy_matcher_1, get_copy_matcher_tuple, get_copy_source_location_0, get_copy_source_location_1,
};
#[cfg(feature = "unittests")]
use crate::lib::vector::{VectorBasicBlock, VectorI32Matcher, VectorNodeMatcher_2, VectorU32Matcher, VectorU8Matcher};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleEmbedderStackState, TupleF64, TupleFnFunctionRef, TupleGCConfig, TupleIsolateU32, TupleStringHasSubstrMatcher,
    TupleTryAbortResultEqMatcher,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ContainsMatcher, EndsWithMatcher, FieldMatcher, FloatingEqMatcher, HasSubstrMatcher, StartsWithMatcher,
    StrEqualityMatcher, UnorderedElementsAreArrayMatcher, elements_are_array_str, match_print_and_explain_f64,
    match_print_and_explain_i8, match_print_and_explain_node, match_print_and_explain_status,
    match_print_and_explain_string, match_print_and_explain_task, transform_tuple_values_mutrtcvoid,
    transform_tuple_values_node,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::UniversalPrinterArray;
#[cfg(feature = "unittests")]
use crate::testing::gmock_support::{
    BitEqMatcherP, BitEqMatcherPGmockImpl, IsInt32MatcherP, IsInt32MatcherPGmockImpl, IsNaNMatcher, IsStringMatcherP,
    IsUndefinedMatcher,
};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_more_matchers::IsEmptyMatcher;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::Task;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::UnwrapRange;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::ios::ios_base;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::{__wrap_iter, back_inserter, eq_wrap_iter_wrap_iter};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{default_delete, unique_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::split_buffer::__split_buffer;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::sstream::stringstream;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{
    TupleMatcher, TupleMatcherMatcher, get_copy_0_3, get_copy_0_6, get_copy_0_tuple, get_copy_0_tuple_2, get_copy_1_3,
    get_copy_1_6, get_copy_1_tuple, get_copy_1_tuple_2, get_copy_2_2, get_copy_2_6, get_copy_2_tuple, get_copy_3_2,
    get_copy_3_4, get_copy_4_2, get_copy_5, get_copy_tuple_7, tuple_0, tuple_1_2, tuple_1_4, tuple_2,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::unordered_set::UnorderedSetString;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::{integer_sequence_1, pair};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::VectorConstructTransaction;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::template_utils;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::Shl;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::small_vector::Distance;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::template_utils::GetOperation;
#[cfg(not(feature = "libv8.so"))]
use crate::src::maglev::maglev_known_node_aspects::{Begin, End};
#[cfg(not(feature = "libv8.so"))]
use rt::offset_of;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::common::EmbedderStackState;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::Local;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_source_location::SourceLocation;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_value::Value;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::functional::function_ref::FunctionRef;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::vector::{ConstVector, Vector};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::tnode::{Int32T, IntPtrT, TNode, Uint32T, UintPtrT};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::node::{Node, NodeInputs, NodeUses};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::copies::lib::tuple::TupleI32I32;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::contexts::Context;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::objects::Object;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::swiss_hash_table_helpers::BitMask;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::tasks::cancelable_task::TryAbortResult;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone_containers::{BasicBlockVector, NodeVector, ZoneVector};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    Print, PrintTo, UniversalPrinter, print_to_string_2, print_to_string_ptr, universal_print, universal_print_2,
    universal_print_3, universal_print_4, universal_print_ptr,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::inspector_protocol::crdtp::status::Status;

// To implement a matcher Foo for type T, define:
//   1. a class FooMatcherImpl that implements the
//      MatcherInterface<T> interface, and
//   2. a factory function that creates a Matcher<T> object from a
//      FooMatcherImpl*.
//
// The two-level delegation design makes it possible to allow a user
// to write "v" instead of "Eq(v)" where a Matcher is expected, which
// is impossible if we pass matchers by pointers.  It also eases
// ownership management as Matcher objects can now be copied like
// plain values.

/// A match result listener that stores the explanation in a string.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringMatchResultListener {
    pub base: MatchResultListener,
    pub ss: stringstream,
}

#[cfg(feature = "unittests")]
impl StringMatchResultListener {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(STRING_MATCH_RESULT_LISTENER_VTABLE);
        stringstream::destroy(&raw mut (*this).ss);
        MatchResultListener::destroy(this as *mut MatchResultListener);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).base.vptr = rt::table!(STRING_MATCH_RESULT_LISTENER_VTABLE);
        *(this as *mut MatchResultListener) = MatchResultListener::new(
            (&raw mut (*this).ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        (*this).base.vptr = rt::table!(STRING_MATCH_RESULT_LISTENER_VTABLE);
        stringstream::construct(&raw mut (*this).ss);
    }

    /// Returns the explanation accumulated so far.
    #[inline]
    pub unsafe fn str(ret: *mut string, this: *const Self) { stringstream::str(ret, &raw const (*this).ss); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringMatchResultListenerVtable {
    pub destroy: unsafe fn(*mut StringMatchResultListener),
    pub delete: unsafe fn(*mut StringMatchResultListener),
}

#[cfg(feature = "unittests")]
impl rt::Destroy for StringMatchResultListener {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringMatchResultListener) { StringMatchResultListener::destroy(this) }
}

#[cfg(feature = "unittests")]
pub static STRING_MATCH_RESULT_LISTENER_VTABLE: rt::Const<(rt::VTable<StringMatchResultListenerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringMatchResultListenerVtable {
            destroy: StringMatchResultListener::destroy,
            delete: |p0| unsafe {
                StringMatchResultListener::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

// Anything inside the 'internal' namespace IS INTERNAL IMPLEMENTATION
// and MUST NOT BE USED IN USER CODE!!!

// The MatcherCastImpl class template is a helper for implementing
// matcher_cast().  We need this helper in order to partially
// specialize the implementation of matcher_cast() (C++ allows
// class/struct templates to be partially specialized, but not
// function templates.).

/// This general version is used when matcher_cast()'s argument is a
/// polymorphic matcher (i.e. something that can be converted to a
/// Matcher but is not one yet; for example, Eq(value)) or a value (for
/// example, "hello").
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherCastImpl<T, M> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, M)>,
}

#[cfg(feature = "unittests")]
pub type MatcherCastImplUseCounterFeature =
    MatcherCastImpl<*const pair<UseCounterFeature, i32>, pair<UseCounterFeature, i32>>;

pub type MatcherCastImplI32SpanElementsAreArrayMatcher =
    MatcherCastImpl<*const span<i32, *const i32>, ElementsAreArrayMatcher<i32>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplI32SpanTuple = MatcherCastImpl<*const span<i32, *const i32>, ElementsAreMatcher<TupleI32I32>>;

pub type MatcherCastImplI32SpanTupleI32 = MatcherCastImpl<*const span<i32>, ElementsAreMatcher<tuple<i32, i32, i32>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplTask =
    MatcherCastImpl<*const unique_ptr<Task, default_delete<Task>>, PolymorphicMatcher<IsNullMatcher>>;

pub type MatcherCastImplI32VectorI32I32 =
    MatcherCastImpl<*const vector<i32, allocator<i32>>, ElementsAreMatcher<TupleI32I32I32>>;

pub type MatcherCastImplI32VectorI32I32_2 = MatcherCastImpl<*const vector<i32, allocator<i32>>, ElementsAreMatcherI32>;

pub type MatcherCastImplI32VectorI32I32_3 =
    MatcherCastImpl<*const vector<i32, allocator<i32>>, ElementsAreMatcher<tuple<i32, i32, i32>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplI32VectorI32 =
    MatcherCastImpl<*const vector<i32, allocator<i32>>, ElementsAreMatcher<TupleI32I32>>;

pub type MatcherCastImplI32Vector = MatcherCastImpl<*const vector<i32, allocator<i32>>, ElementsAreMatcher<tuple_1_3>>;

pub type MatcherCastImplString =
    MatcherCastImpl<*const vector<string, allocator<string>>, ElementsAreMatcher<tuple_1<*const i8>>>;

pub type MatcherCastImplU8U8 = MatcherCastImpl<*const vector<u8, allocator<u8>>, ElementsAreArrayMatcher<u8>>;

pub type MatcherCastImplU8I32I32 =
    MatcherCastImpl<*const vector<u8, allocator<u8>>, ElementsAreMatcher<TupleI32I32I32>>;

pub type MatcherCastImplU8I32 =
    MatcherCastImpl<*const vector<u8, allocator<u8>>, ElementsAreMatcher<tuple<i32, i32, i32>>>;

pub type MatcherCastImplU16 = MatcherCastImpl<*const vector<u16, allocator<u16>>, ElementsAreArrayMatcher<u16>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplI32Vector_2 =
    MatcherCastImpl<*const ConstVector<i32>, ElementsAreMatcher<tuple<i32, i32, i32>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplI32Vector_3 = MatcherCastImpl<*const Vector<i32>, ElementsAreMatcher<tuple<i32, i32, i32>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplBasicBlockVector =
    MatcherCastImpl<*const BasicBlockVector, ElementsAreMatcher<tuple_2<*mut BasicBlock, *mut BasicBlock>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplBasicBlock =
    MatcherCastImpl<*const BasicBlock, ElementsAreMatcher<tuple_2<*mut Node, *mut Node>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplNodeInputsNode =
    MatcherCastImpl<*const NodeInputs, ElementsAreMatcher<tuple<*mut Node, *mut Node, *mut Node>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplNodeInputs =
    MatcherCastImpl<*const NodeInputs, ElementsAreMatcher<tuple_2<*mut Node, *mut Node>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplNodeUsesNode =
    MatcherCastImpl<*const NodeUses, UnorderedElementsAreMatcher<tuple<*mut Node, *mut Node, *mut Node>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplNodeUses =
    MatcherCastImpl<*const NodeUses, UnorderedElementsAreMatcher<tuple_2<*mut Node, *mut Node>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplU32Tuple = MatcherCastImpl<*const BitMask<u32, 16>, ElementsAreMatcher<tuple_0>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplU32I32I32 = MatcherCastImpl<*const BitMask<u32, 16>, ElementsAreMatcher<TupleI32I32I32>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplU32I32I32_2 =
    MatcherCastImpl<*const BitMask<u32, 16>, ElementsAreMatcher<tuple<i32, i32, i32>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplU32I32I32_3 = MatcherCastImpl<*const BitMask<u32, 16>, ElementsAreMatcher<TupleI32I32>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplU32I32 = MatcherCastImpl<*const BitMask<u32, 16>, ElementsAreMatcher<tuple_1_3>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplUsizeTuple = MatcherCastImpl<*const BitMask<usize, 8, 3>, ElementsAreMatcher<tuple_0>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplUsizeI32I32 = MatcherCastImpl<*const BitMask<usize, 8, 3>, ElementsAreMatcher<TupleI32I32I32>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplUsizeI32I32_2 =
    MatcherCastImpl<*const BitMask<usize, 8, 3>, ElementsAreMatcher<tuple<i32, i32, i32>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplUsizeI32I32_3 = MatcherCastImpl<*const BitMask<usize, 8, 3>, ElementsAreMatcher<TupleI32I32>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplUsizeI32 = MatcherCastImpl<*const BitMask<usize, 8, 3>, ElementsAreMatcher<tuple_1_3>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplNode = MatcherCastImpl<*const *mut Node, VariadicMatcher<tuple_2<*mut Node, *mut Node>>>;

impl<T: Copy, M: Copy> MatcherCastImpl<*const T, M> {
    #[inline]
    pub unsafe fn cast<U: Copy, V: Copy, const N: bool, const K: usize, W: Copy>(
        ret: *mut U,
        polymorphic_matcher_or_value: V,
    ) where
        Self: CastImpl<U, V, N, K, W>,
    {
        // M can be a polymorphic matcher, in which case we want to use
        // its conversion operator to create Matcher<T>.  Or it can be a value
        // that should be passed to the Matcher<T>'s constructor.
        //
        // We can't call Matcher<T>(polymorphic_matcher_or_value) when M is a
        // polymorphic matcher because it'll be ambiguous if T has an implicit
        // constructor from M (this usually happens when T has an implicit
        // constructor from any type).
        //
        // It won't work to unconditionally implicit_cast
        // polymorphic_matcher_or_value to Matcher<T> because it won't trigger
        // a user-defined conversion from M to T if one exists (assuming M is
        // a value).
        <Self as CastImpl<U, V, N, K, W>>::cast_impl(
            ret,
            polymorphic_matcher_or_value,
            false_type { _empty: 0, _of: std::marker::PhantomData },
            false_type { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn cast_impl<U: Copy, V: Copy>(
        ret: *mut U,
        polymorphic_matcher_or_value: V,
        p2: false_type,
        p3: false_type,
    ) where
        U: ConstructWithValue<V>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <U as ConstructWithValue<V>>::construct(ret, polymorphic_matcher_or_value);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<M: Copy> MatcherCastImpl<*const span<i32, *const i32>, M> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_no_ignore_2(
        ret: *mut MatcherI32Span,
        polymorphic_matcher_or_value: *const M,
        p2: false_type,
        p3: false_type,
    ) where
        M: ToI32SpanMatcher_2,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <M as ToI32SpanMatcher_2>::to_i32_span_matcher(ret, polymorphic_matcher_or_value);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<M: Copy> MatcherCastImpl<*const span<i32>, M> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_no_ignore<const N: usize>(
        ret: *mut Matcher<*const span<i32>, span<i32>>,
        polymorphic_matcher_or_value: *const M,
        p2: false_type,
        p3: false_type,
    ) where
        M: ToI32SpanMatcher<N>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <M as ToI32SpanMatcher<N>>::to_i32_span_matcher(ret, polymorphic_matcher_or_value);
    }
}

#[cfg(feature = "testing")]
impl<T: Copy> MatcherCastImpl<*const string, PolymorphicMatcher<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_polymorphic_matcher(
        ret: *mut MatcherString,
        polymorphic_matcher_or_value: *const PolymorphicMatcher<T>,
        p2: false_type,
        p3: false_type,
    ) where
        PolymorphicMatcherMonomorphicImpl<T, *const string>: gtest_matchers::New<T>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        PolymorphicMatcher::<T>::to_string_matcher(ret, polymorphic_matcher_or_value);
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy> MatcherCastImpl<*const T, EqMatcher<U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_eq_matcher<V: Copy>(
        ret: *mut V,
        polymorphic_matcher_or_value: *const EqMatcher<U>,
        p2: false_type,
        p3: false_type,
    ) where
        V: ConstructStr<*const EqMatcher<U>, *const EqMatcher<U>>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <V as ConstructStr<*const EqMatcher<U>, *const EqMatcher<U>>>::construct(ret, polymorphic_matcher_or_value);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> MatcherCastImpl<*const vector<i32, allocator<i32>>, ElementsAreMatcher<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_i32_tuple<const N: usize>(
        ret: *mut MatcherI32Vector,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<T>,
        p2: false_type,
        p3: false_type,
    ) where
        CastAndAppendTransform<*const i32>:
            TransformTupleValues<T, Matcher<*const i32, i32>, back_insert_iterator<VectorI32Matcher>>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        ElementsAreMatcher::<T>::to_i32_vector_matcher::<N>(ret, polymorphic_matcher_or_value);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<M: Copy> MatcherCastImpl<*const vector<u8, allocator<u8>>, M> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_no_ignore<const N: usize>(
        ret: *mut MatcherU8,
        polymorphic_matcher_or_value: *const M,
        p2: false_type,
        p3: false_type,
    ) where
        M: ToU8VectorMatcher<N>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <M as ToU8VectorMatcher<N>>::to_u8_vector_matcher(ret, polymorphic_matcher_or_value);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<M: Copy> MatcherCastImpl<*const Local<Value>, M> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_no_ignore<T: Copy>(
        ret: *mut Matcher<*const Local<Value>, Local<Value>>,
        polymorphic_matcher_or_value: *const M,
        p2: false_type,
        p3: false_type,
    ) where
        MatcherBaseImpl<M, T>: Apply<*const Local<Value>, Local<Value>>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        MatcherBaseImpl::<M, T>::to_value_local_matcher(
            ret,
            polymorphic_matcher_or_value as *const MatcherBaseImpl<M, T>,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<M: Copy> MatcherCastImpl<*const ConstVector<i32>, M> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_no_ignore<const N: usize>(
        ret: *mut Matcher<*const ConstVector<i32>, ConstVector<i32>>,
        polymorphic_matcher_or_value: *const M,
        p2: false_type,
        p3: false_type,
    ) where
        M: ToI32VectorMatcher<N>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <M as ToI32VectorMatcher<N>>::to_i32_vector_matcher(ret, polymorphic_matcher_or_value);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> MatcherCastImpl<*const BasicBlockVector, ElementsAreMatcher<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_basic_block<const N: usize>(
        ret: *mut Matcher<*const BasicBlockVector, BasicBlockVector>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<T>,
        p2: false_type,
        p3: false_type,
    ) where
        CastAndAppendTransform<*const *mut BasicBlock>: TransformTupleValues<
                T,
                Matcher<*const *mut BasicBlock, *mut BasicBlock>,
                back_insert_iterator<VectorBasicBlock>,
            >,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        ElementsAreMatcher::<T>::to_basic_block_vector_matcher::<N>(ret, polymorphic_matcher_or_value);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> MatcherCastImpl<*const BasicBlock, ElementsAreMatcher<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_node_tuple<const N: usize>(
        ret: *mut Matcher<*const BasicBlock, BasicBlock>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<T>,
        p2: false_type,
        p3: false_type,
    ) where
        CastAndAppendTransform<*const *mut Node>:
            TransformTupleValues<T, Matcher<*const *mut Node, *mut Node>, back_insert_iterator<VectorNodeMatcher_2>>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        ElementsAreMatcher::<T>::to_basic_block_matcher::<N>(ret, polymorphic_matcher_or_value);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<M: Copy> MatcherCastImpl<*const NodeInputs, M> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_no_ignore<const N: usize>(
        ret: *mut Matcher<*const NodeInputs, NodeInputs>,
        polymorphic_matcher_or_value: *const M,
        p2: false_type,
        p3: false_type,
    ) where
        M: ToNodeInputsMatcher<N>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <M as ToNodeInputsMatcher<N>>::to_node_inputs_matcher(ret, polymorphic_matcher_or_value);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<M: Copy> MatcherCastImpl<*const NodeUses, M> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_no_ignore<T: Copy, const N: usize>(
        ret: *mut Matcher<*const NodeUses, NodeUses>,
        polymorphic_matcher_or_value: T,
        p2: false_type,
        p3: false_type,
    ) where
        M: ToNodeUsesMatcher<T, N>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <M as ToNodeUsesMatcher<T, N>>::to_node_uses_matcher(ret, polymorphic_matcher_or_value);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> MatcherCastImpl<*const BitMask<u32, 16>, ElementsAreMatcher<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_tuple(
        ret: *mut MatcherU32,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<T>,
        p2: false_type,
        p3: false_type,
    ) where
        ElementsAreMatcher<T>: ToU32BitMaskMatcher,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <ElementsAreMatcher<T> as ToU32BitMaskMatcher>::to_u32_bit_mask_matcher(ret, polymorphic_matcher_or_value);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> MatcherCastImpl<*const BitMask<usize, 8, 3>, ElementsAreMatcher<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_tuple(
        ret: *mut MatcherUsize,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<T>,
        p2: false_type,
        p3: false_type,
    ) where
        ElementsAreMatcher<T>: ToUsizeBitMaskMatcher,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <ElementsAreMatcher<T> as ToUsizeBitMaskMatcher>::to_usize_bit_mask_matcher(ret, polymorphic_matcher_or_value);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<M: Copy> MatcherCastImpl<*const *mut Node, M> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_no_ignore(
        ret: *mut Matcher<*const *mut Node, *mut Node>,
        polymorphic_matcher_or_value: *const M,
        p2: false_type,
        p3: false_type,
    ) where
        M: ToNodePtrMatcher,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <M as ToNodePtrMatcher>::to_node_ptr_matcher(ret, polymorphic_matcher_or_value);
    }
}

pub trait CastImpl<T, U, const IGNORE: bool, const N: usize, V>: Sized {
    unsafe fn cast_impl(ret: *mut T, polymorphic_matcher_or_value: U, p2: false_type, p3: false_type);
}

impl<U: Copy, V: Copy, T: Copy, M: Copy, const N: bool, const K: usize, W: Copy> Cast<U, V, N, K, W>
    for MatcherCastImpl<*const T, M>
where
    Self: CastImpl<U, V, N, K, W>,
{
    #[inline(always)]
    unsafe fn cast(ret: *mut U, polymorphic_matcher_or_value: V) {
        MatcherCastImpl::<*const T, M>::cast::<U, V, N, K, W>(ret, polymorphic_matcher_or_value)
    }
}

#[cfg(feature = "unittests")]
pub trait ToNodePtrMatcher: Sized {
    unsafe fn to_node_ptr_matcher(ret: *mut Matcher<*const *mut Node, *mut Node>, this: *const Self);
}

#[cfg(feature = "unittests")]
pub trait ToNodeUsesMatcher<T, const N: usize>: Sized {
    unsafe fn to_node_uses_matcher(ret: *mut Matcher<*const NodeUses, NodeUses>, this: T);
}

#[cfg(feature = "unittests")]
pub trait ToU32BitMaskMatcher: Sized {
    unsafe fn to_u32_bit_mask_matcher(ret: *mut MatcherU32, this: *const Self);
}

#[cfg(feature = "unittests")]
pub trait ToUsizeBitMaskMatcher: Sized {
    unsafe fn to_usize_bit_mask_matcher(ret: *mut MatcherUsize, this: *const Self);
}

#[cfg(feature = "unittests")]
pub trait ToU8VectorMatcher<const N: usize>: Sized {
    unsafe fn to_u8_vector_matcher(ret: *mut MatcherU8, this: *const Self);
}

#[cfg(feature = "unittests")]
pub trait ToI32SpanMatcher<const N: usize>: Sized {
    unsafe fn to_i32_span_matcher(ret: *mut Matcher<*const span<i32>, span<i32>>, this: *const Self);
}

#[cfg(feature = "unittests")]
pub trait ToI32VectorMatcher<const N: usize>: Sized {
    unsafe fn to_i32_vector_matcher(ret: *mut Matcher<*const ConstVector<i32>, ConstVector<i32>>, this: *const Self);
}

#[cfg(feature = "unittests")]
pub trait ToI32SpanMatcher_2: Sized {
    unsafe fn to_i32_span_matcher(ret: *mut MatcherI32Span, this: *const Self);
}

#[cfg(feature = "unittests")]
pub trait ToNodeInputsMatcher<const N: usize>: Sized {
    unsafe fn to_node_inputs_matcher(ret: *mut Matcher<*const NodeInputs, NodeInputs>, this: *const Self);
}

pub trait ConstructStr<T, M>: Sized {
    unsafe fn construct(this: *mut Self, m: T);
}

pub trait ConstructWithValue<T>: Sized {
    unsafe fn construct(this: *mut Self, value: T);
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const *mut i8, PolymorphicMatcher<StrEqualityMatcher>> as CastImpl<Matcher<*const *mut i8, *mut i8>, *const PolymorphicMatcher<StrEqualityMatcher>, false, 0, ()>: cast_impl(ret: *mut Matcher<*const *mut i8, *mut i8>, polymorphic_matcher_or_value: *const PolymorphicMatcher<StrEqualityMatcher>, p2: false_type, p3: false_type) = MatcherCastImpl::<*const *mut i8, PolymorphicMatcher<StrEqualityMatcher>>::cast_impl_i8);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const EmbedderStackState, EmbedderStackState> as CastImpl<Matcher<*const EmbedderStackState, EmbedderStackState>, EmbedderStackState, true, 0, ()>: cast_impl(ret: *mut Matcher<*const EmbedderStackState, EmbedderStackState>, polymorphic_matcher_or_value: EmbedderStackState, p2: false_type, p3: false_type) = Self::cast_impl::<Matcher<*const EmbedderStackState, EmbedderStackState>, EmbedderStackState>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const f64, f64> as CastImpl<Matcher<*const f64, f64>, f64, true, 0, ()>: cast_impl(ret: *mut Matcher<*const f64, f64>, polymorphic_matcher_or_value: f64, p2: false_type, p3: false_type) = Self::cast_impl::<Matcher<*const f64, f64>, f64>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const i32, i32> as CastImpl<Matcher<*const i32, i32>, i32, true, 0, ()>: cast_impl(ret: *mut Matcher<*const i32, i32>, polymorphic_matcher_or_value: i32, p2: false_type, p3: false_type) = Self::cast_impl::<Matcher<*const i32, i32>, i32>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplUseCounterFeature as CastImpl<MatcherUseCounterFeature, pair<UseCounterFeature, i32>, true, 0, ()>: cast_impl(ret: *mut MatcherUseCounterFeature, polymorphic_matcher_or_value: pair<UseCounterFeature, i32>, p2: false_type, p3: false_type) = Self::cast_impl::<MatcherUseCounterFeature, pair<UseCounterFeature, i32>>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const string, *const i8> as CastImpl<MatcherString, *const i8, true, 0, ()>: cast_impl(ret: *mut MatcherString, polymorphic_matcher_or_value: *const i8, p2: false_type, p3: false_type) = Self::cast_impl::<MatcherString, *const i8>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const string, string> as CastImpl<MatcherString, *const string, true, 0, ()>: cast_impl(ret: *mut MatcherString, polymorphic_matcher_or_value: *const string, p2: false_type, p3: false_type) = Self::cast_impl::<MatcherString, *const string>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const u8, u8> as CastImpl<Matcher<*const u8, u8>, u8, true, 0, ()>: cast_impl(ret: *mut Matcher<*const u8, u8>, polymorphic_matcher_or_value: u8, p2: false_type, p3: false_type) = Self::cast_impl::<Matcher<*const u8, u8>, u8>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const u16, u16> as CastImpl<Matcher<*const u16, u16>, u16, true, 0, ()>: cast_impl(ret: *mut Matcher<*const u16, u16>, polymorphic_matcher_or_value: u16, p2: false_type, p3: false_type) = Self::cast_impl::<Matcher<*const u16, u16>, u16>);

#[cfg(feature = "unittests")]
impl<T: Copy> CastImpl<Matcher<*const *mut T, *mut T>, *mut T, true, 0, ()> for MatcherCastImpl<*const *mut T, *mut T>
where
    Matcher<*const *mut T, *mut T>: ConstructWithValue<*mut T>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const *mut T, *mut T>,
        polymorphic_matcher_or_value: *mut T,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const *mut T, *mut T>::cast_impl::<Matcher<*const *mut T, *mut T>, *mut T>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const f64, i32> as CastImpl<Matcher<*const f64, f64>, i32, true, 0, ()>: cast_impl(ret: *mut Matcher<*const f64, f64>, polymorphic_matcher_or_value: i32, p2: false_type, p3: false_type) = MatcherCastImpl::<*const f64, i32>::cast_impl_f64);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const f64, BitEqMatcherP<f64, TupleF64>> as CastImpl<Matcher<*const f64, f64>, *const BitEqMatcherP<f64, TupleF64>, false, 0, ()>: cast_impl(ret: *mut Matcher<*const f64, f64>, polymorphic_matcher_or_value: *const BitEqMatcherP<f64, TupleF64>, p2: false_type, p3: false_type) = MatcherCastImpl::<*const f64, BitEqMatcherP<f64, TupleF64>>::cast_impl_f64);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const f64, IsNaNMatcher> as CastImpl<Matcher<*const f64, f64>, IsNaNMatcher, false, 0, ()>: cast_impl(ret: *mut Matcher<*const f64, f64>, polymorphic_matcher_or_value: IsNaNMatcher, p2: false_type, p3: false_type) = MatcherCastImpl::<*const f64, IsNaNMatcher>::cast_impl_f64);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const f64, FloatingEqMatcher> as CastImpl<Matcher<*const f64, f64>, *const FloatingEqMatcher, false, 0, ()>: cast_impl(ret: *mut Matcher<*const f64, f64>, polymorphic_matcher_or_value: *const FloatingEqMatcher, p2: false_type, p3: false_type) = MatcherCastImpl::<*const f64, FloatingEqMatcher>::cast_impl_f64);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const i32, VariadicMatcher<TupleI32I32>> as CastImpl<Matcher<*const i32, i32>, *const VariadicMatcher<TupleI32I32>, false, 0, ()>: cast_impl(ret: *mut Matcher<*const i32, i32>, polymorphic_matcher_or_value: *const VariadicMatcher<TupleI32I32>, p2: false_type, p3: false_type) = MatcherCastImpl::<*const i32, VariadicMatcher<TupleI32I32>>::cast_impl_i32);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const MapI32UseCounterFeature, UnorderedElementsAreArrayMatcher> as CastImpl<Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature>, *const UnorderedElementsAreArrayMatcher, false, 0, ()>: cast_impl(ret: *mut Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature>, polymorphic_matcher_or_value: *const UnorderedElementsAreArrayMatcher, p2: false_type, p3: false_type) = MatcherCastImpl::<*const MapI32UseCounterFeature, UnorderedElementsAreArrayMatcher>::cast_impl_use_counter_feature);

#[cfg(feature = "unittests")]
impl<M: Copy> CastImpl<MatcherI32Span, *const M, false, 0, ()> for MatcherCastImpl<*const span<i32, *const i32>, M>
where
    M: ToI32SpanMatcher_2,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut MatcherI32Span,
        polymorphic_matcher_or_value: *const M,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const span<i32, *const i32>, M>::cast_impl_no_ignore_2(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl<M: Copy, const N: usize> CastImpl<Matcher<*const span<i32>, span<i32>>, *const M, false, N, ()>
    for MatcherCastImpl<*const span<i32>, M>
where
    M: ToI32SpanMatcher<N>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const span<i32>, span<i32>>,
        polymorphic_matcher_or_value: *const M,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const span<i32>, M>::cast_impl_no_ignore::<N>(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CastImpl<MatcherString, *const PolymorphicMatcher<T>, false, 0, ()>
    for MatcherCastImpl<*const string, PolymorphicMatcher<T>>
where
    PolymorphicMatcherMonomorphicImpl<T, *const string>: gtest_matchers::New<T>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut MatcherString,
        polymorphic_matcher_or_value: *const PolymorphicMatcher<T>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const string, PolymorphicMatcher<T>>::cast_impl_polymorphic_matcher(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CastImpl<MatcherString, *const EqMatcher<T>, false, 0, ()>
    for MatcherCastImpl<*const string, EqMatcher<T>>
where
    MatcherBase<*const string, string>: gtest_matchers::Construct<*const EqMatcher<T>, *const EqMatcher<T>>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut MatcherString,
        polymorphic_matcher_or_value: *const EqMatcher<T>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const string, EqMatcher<T>>::cast_impl_eq_matcher::<MatcherString>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const usize, EqMatcher<u32>> as CastImpl<Matcher<*const usize, usize>, *const EqMatcher<u32>, false, 0, ()>: cast_impl(ret: *mut Matcher<*const usize, usize>, polymorphic_matcher_or_value: *const EqMatcher<u32>, p2: false_type, p3: false_type) = Self::cast_impl_eq_matcher::<Matcher<*const usize, usize>>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const TryAbortResult, EqMatcher<TryAbortResult>> as CastImpl<Matcher<*const TryAbortResult, TryAbortResult>, *const EqMatcher<TryAbortResult>, false, 0, ()>: cast_impl(ret: *mut Matcher<*const TryAbortResult, TryAbortResult>, polymorphic_matcher_or_value: *const EqMatcher<TryAbortResult>, p2: false_type, p3: false_type) = Self::cast_impl_eq_matcher::<Matcher<*const TryAbortResult, TryAbortResult>>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplTask as CastImpl<MatcherTask, *const PolymorphicMatcher<IsNullMatcher>, false, 0, ()>: cast_impl(ret: *mut MatcherTask, polymorphic_matcher_or_value: *const PolymorphicMatcher<IsNullMatcher>, p2: false_type, p3: false_type) = Self::cast_impl_task);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const UnorderedSetString, PolymorphicMatcher<IsEmptyMatcher>> as CastImpl<Matcher<*const UnorderedSetString, UnorderedSetString>, *const PolymorphicMatcher<IsEmptyMatcher>, false, 0, ()>: cast_impl(ret: *mut Matcher<*const UnorderedSetString, UnorderedSetString>, polymorphic_matcher_or_value: *const PolymorphicMatcher<IsEmptyMatcher>, p2: false_type, p3: false_type) = MatcherCastImpl::<*const UnorderedSetString, PolymorphicMatcher<IsEmptyMatcher>>::cast_impl_string_unordered_set);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize> CastImpl<MatcherI32Vector, *const ElementsAreMatcher<T>, false, N, ()>
    for MatcherCastImpl<*const vector<i32, allocator<i32>>, ElementsAreMatcher<T>>
where
    CastAndAppendTransform<*const i32>:
        TransformTupleValues<T, Matcher<*const i32, i32>, back_insert_iterator<VectorI32Matcher>>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut MatcherI32Vector,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<T>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const vector<i32, allocator<i32>>, ElementsAreMatcher<T>>::cast_impl_i32_tuple::<N>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplString as CastImpl<MatcherStringVector, *const ElementsAreMatcher<tuple_1<*const i8>>, false, 0, ()>: cast_impl(ret: *mut MatcherStringVector, polymorphic_matcher_or_value: *const ElementsAreMatcher<tuple_1<*const i8>>, p2: false_type, p3: false_type) = Self::cast_impl_string_vector);

#[cfg(feature = "unittests")]
impl<M: Copy, const N: usize> CastImpl<MatcherU8, *const M, false, N, ()>
    for MatcherCastImpl<*const vector<u8, allocator<u8>>, M>
where
    M: ToU8VectorMatcher<N>,
{
    #[inline(always)]
    unsafe fn cast_impl(ret: *mut MatcherU8, polymorphic_matcher_or_value: *const M, p2: false_type, p3: false_type) {
        MatcherCastImpl::<*const vector<u8, allocator<u8>>, M>::cast_impl_no_ignore::<N>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplU16 as CastImpl<MatcherU16, *const ElementsAreArrayMatcher<u16>, false, 0, ()>: cast_impl(ret: *mut MatcherU16, polymorphic_matcher_or_value: *const ElementsAreArrayMatcher<u16>, p2: false_type, p3: false_type) = Self::cast_impl_u16);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const u8, i32> as CastImpl<Matcher<*const u8, u8>, i32, true, 0, ()>: cast_impl(ret: *mut Matcher<*const u8, u8>, polymorphic_matcher_or_value: i32, p2: false_type, p3: false_type) = MatcherCastImpl::<*const u8, i32>::cast_impl_u8);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const u32, i32> as CastImpl<Matcher<*const u32, u32>, i32, true, 0, ()>: cast_impl(ret: *mut Matcher<*const u32, u32>, polymorphic_matcher_or_value: i32, p2: false_type, p3: false_type) = MatcherCastImpl::<*const u32, i32>::cast_impl_u32);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const [u32; 4], ElementsAreMatcherI32> as CastImpl<Matcher<*const [u32; 4], [u32; 4]>, *const ElementsAreMatcherI32, false, 0, ()>: cast_impl(ret: *mut Matcher<*const [u32; 4], [u32; 4]>, polymorphic_matcher_or_value: *const ElementsAreMatcherI32, p2: false_type, p3: false_type) = MatcherCastImpl::<*const [u32; 4], ElementsAreMatcherI32>::cast_impl_u32_array);

#[cfg(feature = "unittests")]
impl<M: Copy, T: Copy> CastImpl<Matcher<*const Local<Value>, Local<Value>>, *const M, false, 0, T>
    for MatcherCastImpl<*const Local<Value>, M>
where
    MatcherBaseImpl<M, T>: Apply<*const Local<Value>, Local<Value>>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const Local<Value>, Local<Value>>,
        polymorphic_matcher_or_value: *const M,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const Local<Value>, M>::cast_impl_no_ignore::<T>(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const Local<Value>, IsUndefinedMatcher> as CastImpl<Matcher<*const Local<Value>, Local<Value>>, IsUndefinedMatcher, false, 0, ()>: cast_impl(ret: *mut Matcher<*const Local<Value>, Local<Value>>, polymorphic_matcher_or_value: IsUndefinedMatcher, p2: false_type, p3: false_type) = MatcherCastImpl::<*const Local<Value>, IsUndefinedMatcher>::cast_impl_value);

#[cfg(feature = "unittests")]
impl<M: Copy, const N: usize> CastImpl<Matcher<*const ConstVector<i32>, ConstVector<i32>>, *const M, false, N, ()>
    for MatcherCastImpl<*const ConstVector<i32>, M>
where
    M: ToI32VectorMatcher<N>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const ConstVector<i32>, ConstVector<i32>>,
        polymorphic_matcher_or_value: *const M,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const ConstVector<i32>, M>::cast_impl_no_ignore::<N>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplI32Vector_3 as CastImpl<Matcher<*const Vector<i32>, Vector<i32>>, *const ElementsAreMatcher<tuple<i32, i32, i32>>, false, 0, ()>: cast_impl(ret: *mut Matcher<*const Vector<i32>, Vector<i32>>, polymorphic_matcher_or_value: *const ElementsAreMatcher<tuple<i32, i32, i32>>, p2: false_type, p3: false_type) = Self::cast_impl_i32_vector);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const TryAbortResult, VariadicMatcher<TupleTryAbortResultEqMatcher>> as CastImpl<Matcher<*const TryAbortResult, TryAbortResult>, *const VariadicMatcher<TupleTryAbortResultEqMatcher>, false, 0, ()>: cast_impl(ret: *mut Matcher<*const TryAbortResult, TryAbortResult>, polymorphic_matcher_or_value: *const VariadicMatcher<TupleTryAbortResultEqMatcher>, p2: false_type, p3: false_type) = MatcherCastImpl::<*const TryAbortResult, VariadicMatcher<TupleTryAbortResultEqMatcher>>::cast_impl_try_abort_result);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize>
    CastImpl<Matcher<*const BasicBlockVector, BasicBlockVector>, *const ElementsAreMatcher<T>, false, N, ()>
    for MatcherCastImpl<*const BasicBlockVector, ElementsAreMatcher<T>>
where
    CastAndAppendTransform<*const *mut BasicBlock>: TransformTupleValues<
            T,
            Matcher<*const *mut BasicBlock, *mut BasicBlock>,
            back_insert_iterator<VectorBasicBlock>,
        >,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const BasicBlockVector, BasicBlockVector>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<T>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const BasicBlockVector, ElementsAreMatcher<T>>::cast_impl_basic_block::<N>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const NodeVector, ContainsMatcher> as CastImpl<Matcher<*const NodeVector, NodeVector>, ContainsMatcher, false, 0, ()>: cast_impl(ret: *mut Matcher<*const NodeVector, NodeVector>, polymorphic_matcher_or_value: ContainsMatcher, p2: false_type, p3: false_type) = MatcherCastImpl::<*const NodeVector, ContainsMatcher>::cast_impl_node_vector);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize>
    CastImpl<Matcher<*const BasicBlock, BasicBlock>, *const ElementsAreMatcher<T>, false, N, ()>
    for MatcherCastImpl<*const BasicBlock, ElementsAreMatcher<T>>
where
    CastAndAppendTransform<*const *mut Node>:
        TransformTupleValues<T, Matcher<*const *mut Node, *mut Node>, back_insert_iterator<VectorNodeMatcher_2>>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const BasicBlock, BasicBlock>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<T>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const BasicBlock, ElementsAreMatcher<T>>::cast_impl_node_tuple::<N>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl<M: Copy, const N: usize> CastImpl<Matcher<*const NodeInputs, NodeInputs>, *const M, false, N, ()>
    for MatcherCastImpl<*const NodeInputs, M>
where
    M: ToNodeInputsMatcher<N>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const NodeInputs, NodeInputs>,
        polymorphic_matcher_or_value: *const M,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const NodeInputs, M>::cast_impl_no_ignore::<N>(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, M: Copy, const N: usize> CastImpl<Matcher<*const NodeUses, NodeUses>, T, false, N, ()>
    for MatcherCastImpl<*const NodeUses, M>
where
    M: ToNodeUsesMatcher<T, N>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const NodeUses, NodeUses>,
        polymorphic_matcher_or_value: T,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const NodeUses, M>::cast_impl_no_ignore::<T, N>(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CastImpl<MatcherU32, *const ElementsAreMatcher<T>, false, 0, ()>
    for MatcherCastImpl<*const BitMask<u32, 16>, ElementsAreMatcher<T>>
where
    ElementsAreMatcher<T>: ToU32BitMaskMatcher,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut MatcherU32,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<T>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const BitMask<u32, 16>, ElementsAreMatcher<T>>::cast_impl_tuple(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CastImpl<MatcherUsize, *const ElementsAreMatcher<T>, false, 0, ()>
    for MatcherCastImpl<*const BitMask<usize, 8, 3>, ElementsAreMatcher<T>>
where
    ElementsAreMatcher<T>: ToUsizeBitMaskMatcher,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut MatcherUsize,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<T>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const BitMask<usize, 8, 3>, ElementsAreMatcher<T>>::cast_impl_tuple(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const *mut Node, *mut rt::c_void> as CastImpl<Matcher<*const *mut Node, *mut Node>, *const *mut rt::c_void, true, 0, ()>: cast_impl(ret: *mut Matcher<*const *mut Node, *mut Node>, polymorphic_matcher_or_value: *const *mut rt::c_void, p2: false_type, p3: false_type) = MatcherCastImpl::<*const *mut Node, *mut rt::c_void>::cast_impl_node);

#[cfg(feature = "unittests")]
impl<M: Copy> CastImpl<Matcher<*const *mut Node, *mut Node>, *const M, false, 0, ()>
    for MatcherCastImpl<*const *mut Node, M>
where
    M: ToNodePtrMatcher,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const *mut Node, *mut Node>,
        polymorphic_matcher_or_value: *const M,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const *mut Node, M>::cast_impl_no_ignore(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

/// This more specialized version is used when matcher_cast()'s argument
/// is already a Matcher.  This only compiles when type T can be
/// statically converted to type U.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherCastImplMatcher<T, M> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, M)>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherCastImplImpl<T, M> {
    pub base: MatcherInterface<T>,
    pub source_matcher: M,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherCastImplImplVtable<T, M> {
    pub destroy: unsafe fn(*mut MatcherCastImplImpl<T, M>),
    pub delete: unsafe fn(*mut MatcherCastImplImpl<T, M>),
    pub describe_to: unsafe fn(*const MatcherCastImplImpl<T, M>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const MatcherCastImplImpl<T, M>, *mut ostream),
    pub match_and_explain: unsafe fn(*const MatcherCastImplImpl<T, M>, T, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy> MatcherCastImplMatcher<*const T, Matcher<U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast(ret: *mut Matcher<*const T, T>, source_matcher: *const Matcher<U>)
    where
        Matcher<*const T, T>: ConstructWithImpl<T>,
        MatcherCastImplImpl<*const T, Matcher<U>>: New<U>,
    {
        <Matcher<*const T, T> as ConstructWithImpl<T>>::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<MatcherCastImplImpl<*const T, Matcher<U>>>())
                    as *mut MatcherCastImplImpl<*const T, Matcher<U>>,
                <MatcherCastImplImpl<*const T, Matcher<U>> as New<U>>::new(source_matcher),
            ) as *const MatcherInterface<*const T>,
        );
    }
}

#[cfg(feature = "unittests")]
pub trait New<T>: Sized {
    unsafe fn new(source_matcher: *const Matcher<T>) -> Self;
}

#[cfg(feature = "unittests")]
pub trait ConstructWithImpl<T>: Sized {
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterface<*const T>);
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Cast<Matcher<*const T, T>, *const Matcher<U>, false, 0, ()>
    for MatcherCastImplMatcher<*const T, Matcher<U>>
where
    Matcher<*const T, T>: ConstructWithImpl<T>,
    MatcherCastImplImpl<*const T, Matcher<U>>: New<U>,
{
    #[inline(always)]
    unsafe fn cast(ret: *mut Matcher<*const T, T>, source_matcher: *const Matcher<U>) {
        MatcherCastImplMatcher::<*const T, Matcher<U>>::cast(ret, source_matcher)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<Context>, Matcher<*mut Node>> as New<*mut Node>: new(source_matcher: *const Matcher<*mut Node>) -> Self = MatcherCastImplImpl::<*const TNode<Context>, Matcher<*mut Node>>::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<Int32T>, Matcher<*mut Node>> as New<*mut Node>: new(source_matcher: *const Matcher<*mut Node>) -> Self = MatcherCastImplImpl::<*const TNode<Int32T>, Matcher<*mut Node>>::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<IntPtrT>, Matcher<*mut Node>> as New<*mut Node>: new(source_matcher: *const Matcher<*mut Node>) -> Self = MatcherCastImplImpl::<*const TNode<IntPtrT>, Matcher<*mut Node>>::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<Object>, Matcher<*mut Node>> as New<*mut Node>: new(source_matcher: *const Matcher<*mut Node>) -> Self = MatcherCastImplImpl::<*const TNode<Object>, Matcher<*mut Node>>::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<Smi>, Matcher<*mut Node>> as New<*mut Node>: new(source_matcher: *const Matcher<*mut Node>) -> Self = MatcherCastImplImpl::<*const TNode<Smi>, Matcher<*mut Node>>::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<Uint32T>, Matcher<*mut Node>> as New<*mut Node>: new(source_matcher: *const Matcher<*mut Node>) -> Self = MatcherCastImplImpl::<*const TNode<Uint32T>, Matcher<*mut Node>>::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<UintPtrT>, Matcher<*mut Node>> as New<*mut Node>: new(source_matcher: *const Matcher<*mut Node>) -> Self = MatcherCastImplImpl::<*const TNode<UintPtrT>, Matcher<*mut Node>>::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const Status, Matcher<Status>> as New<Status>: new(source_matcher: *const Matcher<Status>) -> Self = MatcherCastImplImpl::<*const Status, Matcher<Status>>::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const *mut Node, Matcher<*mut Node>> as New<*mut Node>: new(source_matcher: *const Matcher<*mut Node>) -> Self = MatcherCastImplImpl::<*const *mut Node, Matcher<*mut Node>>::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<Context>, Matcher<*mut Node>> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = MatcherCastImplImpl::<*const TNode<Context>, Matcher<*mut Node>>::describe_to);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<Int32T>, Matcher<*mut Node>> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = MatcherCastImplImpl::<*const TNode<Int32T>, Matcher<*mut Node>>::describe_to);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<IntPtrT>, Matcher<*mut Node>> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = MatcherCastImplImpl::<*const TNode<IntPtrT>, Matcher<*mut Node>>::describe_to);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<Object>, Matcher<*mut Node>> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = MatcherCastImplImpl::<*const TNode<Object>, Matcher<*mut Node>>::describe_to);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<Smi>, Matcher<*mut Node>> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = MatcherCastImplImpl::<*const TNode<Smi>, Matcher<*mut Node>>::describe_to);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<Uint32T>, Matcher<*mut Node>> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = MatcherCastImplImpl::<*const TNode<Uint32T>, Matcher<*mut Node>>::describe_to);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<UintPtrT>, Matcher<*mut Node>> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = MatcherCastImplImpl::<*const TNode<UintPtrT>, Matcher<*mut Node>>::describe_to);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const Status, Matcher<Status>> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = MatcherCastImplImpl::<*const Status, Matcher<Status>>::describe_to);

/// This even more specialized version is used for efficiently casting
/// a matcher to its own type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherCastImplMatcher_2<T, M> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, M)>,
}

impl<T: Copy, M: Copy> MatcherCastImplMatcher_2<T, M> {
    #[inline]
    pub unsafe fn cast(ret: *mut M, matcher: *const M)
    where
        M: NewWithZone<*const M, (), false, (), (), false>,
    {
        *ret = <M as NewWithZone<*const M, (), false, (), (), false>>::new(matcher);
    }
}

impl<M: Copy, T: Copy> Cast<M, *const M, false, 0, ()> for MatcherCastImplMatcher_2<T, M>
where
    M: NewWithZone<*const M, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn cast(ret: *mut M, matcher: *const M) { MatcherCastImplMatcher_2::<T, M>::cast(ret, matcher) }
}

/// Template specialization for parameterless Matcher.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBaseImpl_2<Derived> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Derived>,
}

/// Template specialization for Matcher with parameters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBaseImpl<Derived, T = tuple_1_3> {
    pub params: T,
    pub _of: std::marker::PhantomData<Derived>,
}

impl<Derived: Copy, T: Copy> MatcherBaseImpl<Derived, T> {
    /// Mark the constructor explicit for single argument T to avoid implicit
    /// conversions.
    #[inline]
    pub unsafe fn new<U: Copy>(params: U) -> Self
    where
        T: NewWithU<U, U>,
    {
        Self { params: <T as NewWithU<U, U>>::new(params), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_value_local_matcher(ret: *mut Matcher<*const Local<Value>, Local<Value>>, this: *const Self)
    where
        Self: Apply<*const Local<Value>, Local<Value>>,
    {
        // NOLINT(runtime/explicit)
        <Self as Apply<*const Local<Value>, Local<Value>>>::apply(ret, this, integer_sequence_1 { _empty: 0 });
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn apply<F: Copy, U: Copy, V: Copy, W: Copy>(
        ret: *mut Matcher<F, U>,
        this: *const Self,
        p1: integer_sequence_1,
    ) where
        Matcher<F, U>: ConstructWithImplF64<U>,
        V: NewWithGmockP0<W>,
        *const T: GetOperation<*const W, W>,
    {
        <Matcher<F, U> as ConstructWithImplF64<U>>::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<V>()) as *mut V,
                <V as NewWithGmockP0<W>>::new(*<*const T as GetOperation<*const W, W>>::get(&raw const (*this).params)),
            ) as *const MatcherInterface<*const U>,
        );
    }
}

#[cfg(feature = "unittests")]
pub trait Apply<F, T>: Sized {
    unsafe fn apply(ret: *mut Matcher<F, T>, this: *const Self, p1: integer_sequence_1);
}

pub trait NewWithGmockP0<x_type>: Sized {
    unsafe fn new(gmock_p0: x_type) -> Self;
}

#[cfg(feature = "unittests")]
pub trait ConstructWithImplF64<T>: Sized {
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterface<*const T>);
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> Apply<T, U> for MatcherBaseImpl<BitEqMatcherP<U, V>, V>
where
    Matcher<T, U>: ConstructWithImplF64<U>,
    BitEqMatcherPGmockImpl<U, T>: NewWithGmockP0<U>,
    *const V: GetOperation<*const U, U>,
{
    #[inline(always)]
    unsafe fn apply(ret: *mut Matcher<T, U>, this: *const Self, p1: integer_sequence_1) {
        MatcherBaseImpl::<BitEqMatcherP<U, V>, V>::apply::<T, U, BitEqMatcherPGmockImpl<U, T>, U>(ret, this, p1)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseImpl<IsInt32MatcherP> as Apply<*const Local<Value>, Local<Value>>: apply(ret: *mut Matcher<*const Local<Value>, Local<Value>>, this: *const Self, p1: integer_sequence_1) = <MatcherBaseImpl<IsInt32MatcherP>>::apply::<*const Local<Value>, Local<Value>, IsInt32MatcherPGmockImpl, i32>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseImpl<IsStringMatcherP, tuple_1<*const i8>> as Apply<*const Local<Value>, Local<Value>>: apply(ret: *mut Matcher<*const Local<Value>, Local<Value>>, this: *const Self, p1: integer_sequence_1) = MatcherBaseImpl::<IsStringMatcherP, tuple_1<*const i8>>::apply_value);

pub trait Cast<T, U, const N: bool, const M: usize, V>: Sized {
    unsafe fn cast(ret: *mut T, polymorphic_matcher_or_value: U);
}

/// In order to be safe and clear, casting between different matcher
/// types is done explicitly via matcher_cast<T>(m), which takes a
/// matcher m and returns a Matcher<T>.  It compiles only when T can be
/// statically converted to the argument type of m.
#[inline]
pub unsafe fn matcher_cast<T: Copy, U: Copy, V: Copy, const N: bool, const M: usize, W: Copy>(ret: *mut T, matcher: U)
where
    V: Cast<T, U, N, M, W>,
{
    <V as Cast<T, U, N, M, W>>::cast(ret, matcher);
}

/// This overload handles polymorphic matchers and values only since
/// monomorphic matchers are handled by the next one.
#[inline]
pub unsafe fn safe_matcher_cast<T: Copy, U: Copy, V: Copy, M: Copy, const N: bool, const K: usize, W: Copy>(
    ret: *mut T,
    polymorphic_matcher_or_value: U,
) where
    MatcherCastImpl<*const V, M>: CastImpl<T, U, N, K, W>,
{
    matcher_cast::<T, U, MatcherCastImpl<*const V, M>, N, K, W>(ret, polymorphic_matcher_or_value);
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> SafeMatcherCast<*const PolymorphicMatcher<T>, *const U, PolymorphicMatcher<T>, 0, ()>
    for *mut V
where
    MatcherCastImpl<*const U, PolymorphicMatcher<T>>: CastImpl<V, *const PolymorphicMatcher<T>, false, 0, ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const PolymorphicMatcher<T>) {
        safe_matcher_cast::<V, *const PolymorphicMatcher<T>, U, PolymorphicMatcher<T>, false, 0, ()>(
            ret,
            polymorphic_matcher_or_value,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut Matcher<*const f64, f64> as SafeMatcherCast<f64, *const f64, f64, 0, ()>: safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: f64) = safe_matcher_cast::<Matcher<*const f64, f64>, f64, f64, f64, true, 0, ()>);

#[cfg(feature = "unittests")]
impl<T: Copy> SafeMatcherCast<i32, *const T, i32, 0, ()> for *mut Matcher<*const T, T>
where
    MatcherCastImpl<*const T, i32>: CastImpl<Matcher<*const T, T>, i32, true, 0, ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: i32) {
        safe_matcher_cast::<Matcher<*const T, T>, i32, T, i32, true, 0, ()>(ret, polymorphic_matcher_or_value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut Matcher<*const f64, f64> as SafeMatcherCast<*const BitEqMatcherP<f64, TupleF64>, *const f64, BitEqMatcherP<f64, TupleF64>, 0, ()>: safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const BitEqMatcherP<f64, TupleF64>) = safe_matcher_cast::<Matcher<*const f64, f64>, *const BitEqMatcherP<f64, TupleF64>, f64, BitEqMatcherP<f64, TupleF64>, false, 0, ()>);
#[cfg(feature = "unittests")]
rt::forward!(*mut Matcher<*const f64, f64> as SafeMatcherCast<IsNaNMatcher, *const f64, IsNaNMatcher, 0, ()>: safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: IsNaNMatcher) = safe_matcher_cast::<Matcher<*const f64, f64>, IsNaNMatcher, f64, IsNaNMatcher, false, 0, ()>);
#[cfg(feature = "unittests")]
rt::forward!(*mut Matcher<*const f64, f64> as SafeMatcherCast<*const FloatingEqMatcher, *const f64, FloatingEqMatcher, 0, ()>: safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const FloatingEqMatcher) = safe_matcher_cast::<Matcher<*const f64, f64>, *const FloatingEqMatcher, f64, FloatingEqMatcher, false, 0, ()>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> SafeMatcherCast<*const VariadicMatcher<T>, *const U, VariadicMatcher<T>, 0, ()>
    for *mut Matcher<*const U, U>
where
    MatcherCastImpl<*const U, VariadicMatcher<T>>:
        CastImpl<Matcher<*const U, U>, *const VariadicMatcher<T>, false, 0, ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const VariadicMatcher<T>) {
        safe_matcher_cast::<Matcher<*const U, U>, *const VariadicMatcher<T>, U, VariadicMatcher<T>, false, 0, ()>(
            ret,
            polymorphic_matcher_or_value,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature> as SafeMatcherCast<*const UnorderedElementsAreArrayMatcher, *const MapI32UseCounterFeature, UnorderedElementsAreArrayMatcher, 0, ()>: safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const UnorderedElementsAreArrayMatcher) = safe_matcher_cast::<Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature>, *const UnorderedElementsAreArrayMatcher, MapI32UseCounterFeature, UnorderedElementsAreArrayMatcher, false, 0, ()>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> SafeMatcherCast<*const ElementsAreArrayMatcher<T>, *const U, ElementsAreArrayMatcher<T>, 0, ()>
    for *mut Matcher<*const U, U>
where
    MatcherCastImpl<*const U, ElementsAreArrayMatcher<T>>:
        CastImpl<Matcher<*const U, U>, *const ElementsAreArrayMatcher<T>, false, 0, ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const ElementsAreArrayMatcher<T>) {
        safe_matcher_cast::<
            Matcher<*const U, U>,
            *const ElementsAreArrayMatcher<T>,
            U,
            ElementsAreArrayMatcher<T>,
            false,
            0,
            (),
        >(ret, polymorphic_matcher_or_value)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, const N: usize>
    SafeMatcherCast<*const ElementsAreMatcher<T>, *const U, ElementsAreMatcher<T>, N, ()> for *mut Matcher<*const U, U>
where
    MatcherCastImpl<*const U, ElementsAreMatcher<T>>:
        CastImpl<Matcher<*const U, U>, *const ElementsAreMatcher<T>, false, N, ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const ElementsAreMatcher<T>) {
        safe_matcher_cast::<Matcher<*const U, U>, *const ElementsAreMatcher<T>, U, ElementsAreMatcher<T>, false, N, ()>(
            ret,
            polymorphic_matcher_or_value,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut MatcherString as SafeMatcherCast<*const string, *const string, string, 0, ()>: safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const string) = safe_matcher_cast::<MatcherString, *const string, string, string, true, 0, ()>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> SafeMatcherCast<*const EqMatcher<T>, *const U, EqMatcher<T>, 0, ()> for *mut V
where
    MatcherCastImpl<*const U, EqMatcher<T>>: CastImpl<V, *const EqMatcher<T>, false, 0, ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const EqMatcher<T>) {
        safe_matcher_cast::<V, *const EqMatcher<T>, U, EqMatcher<T>, false, 0, ()>(ret, polymorphic_matcher_or_value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut Matcher<*const Local<Value>, Local<Value>> as SafeMatcherCast<*const IsInt32MatcherP, *const Local<Value>, IsInt32MatcherP, 0, ()>: safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const IsInt32MatcherP) = safe_matcher_cast::<Matcher<*const Local<Value>, Local<Value>>, *const IsInt32MatcherP, Local<Value>, IsInt32MatcherP, false, 0, tuple_1_3>);
#[cfg(feature = "unittests")]
rt::forward!(*mut Matcher<*const Local<Value>, Local<Value>> as SafeMatcherCast<*const IsStringMatcherP, *const Local<Value>, IsStringMatcherP, 0, ()>: safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const IsStringMatcherP) = safe_matcher_cast::<Matcher<*const Local<Value>, Local<Value>>, *const IsStringMatcherP, Local<Value>, IsStringMatcherP, false, 0, tuple_1<*const i8>>);
#[cfg(feature = "unittests")]
rt::forward!(*mut Matcher<*const Local<Value>, Local<Value>> as SafeMatcherCast<IsUndefinedMatcher, *const Local<Value>, IsUndefinedMatcher, 0, ()>: safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: IsUndefinedMatcher) = safe_matcher_cast::<Matcher<*const Local<Value>, Local<Value>>, IsUndefinedMatcher, Local<Value>, IsUndefinedMatcher, false, 0, ()>);

#[cfg(feature = "unittests")]
impl<T: Copy> SafeMatcherCast<ContainsMatcher, *const T, ContainsMatcher, 0, ()> for *mut Matcher<*const T, T>
where
    MatcherCastImpl<*const T, ContainsMatcher>: CastImpl<Matcher<*const T, T>, ContainsMatcher, false, 0, ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: ContainsMatcher) {
        safe_matcher_cast::<Matcher<*const T, T>, ContainsMatcher, T, ContainsMatcher, false, 0, ()>(
            ret,
            polymorphic_matcher_or_value,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize>
    SafeMatcherCast<*const UnorderedElementsAreMatcher<T>, *const NodeUses, UnorderedElementsAreMatcher<T>, N, ()>
    for *mut Matcher<*const NodeUses, NodeUses>
where
    CastAndAppendTransform<*const *mut Node>:
        TransformTupleValues<T, Matcher<*const *mut Node, *mut Node>, back_insert_iterator<VectorNodeMatcher_2>>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const UnorderedElementsAreMatcher<T>) {
        safe_matcher_cast::<
            Matcher<*const NodeUses, NodeUses>,
            *const UnorderedElementsAreMatcher<T>,
            NodeUses,
            UnorderedElementsAreMatcher<T>,
            false,
            N,
            (),
        >(ret, polymorphic_matcher_or_value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut Matcher<*const *mut Node, *mut Node> as SafeMatcherCast<*mut Node, *const *mut Node, *mut Node, 0, ()>: safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *mut Node) = safe_matcher_cast::<Matcher<*const *mut Node, *mut Node>, *mut Node, *mut Node, *mut Node, true, 0, ()>);

/// This overload handles monomorphic matchers.
///
/// In general, if type T can be implicitly converted to type U, we can
/// safely convert a Matcher<U> to a Matcher<T> (i.e. Matcher is
/// contravariant): just keep a copy of the original Matcher<U>, convert the
/// argument from type T to U, and then pass it to the underlying Matcher<U>.
/// The only exception is when U is a non-const reference and T is not, as the
/// underlying Matcher<U> may be interested in the argument's address, which
/// cannot be preserved in the conversion from T to U (since a copy of the input
/// T argument would be required to provide a non-const reference U).
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn safe_matcher_cast_matcher<T: Copy, U: Copy, U_2: Copy, V: Copy>(
    ret: *mut Matcher<T, U>,
    matcher: *const Matcher<U_2>,
) where
    V: Cast<Matcher<T, U>, *const Matcher<U_2>, false, 0, ()>,
{
    // Enforce that T can be implicitly converted to U.
    // In case both T and U are arithmetic types, enforce that the
    // conversion is not lossy.
    matcher_cast::<Matcher<T, U>, *const Matcher<U_2>, V, false, 0, ()>(ret, matcher);
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> SafeMatcherCast<*const Matcher<*mut Node>, T, *mut Node, 0, V> for *mut Matcher<T, U>
where
    V: Cast<Matcher<T, U>, *const Matcher<*mut Node>, false, 0, ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, matcher: *const Matcher<*mut Node>) {
        safe_matcher_cast_matcher::<T, U, *mut Node, V>(ret, matcher)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut Matcher<*const Status, Status> as SafeMatcherCast<*const Matcher<Status>, *const Status, Status, 0, ()>: safe_matcher_cast(ret: Self, matcher: *const Matcher<Status>) = safe_matcher_cast_matcher::<*const Status, Status, Status, MatcherCastImplMatcher<*const Status, Matcher<Status>>>);

/// If the explanation is not empty, prints it to the ostream.
#[inline]
pub unsafe fn print_if_not_empty(explanation: *const string, os: *mut ostream) {
    if !string::empty(explanation) && !os.is_null() {
        print_string(print_str(os, c", ".as_ptr()), explanation);
    }
}

/// Matches the value against the given matcher, prints the value and explains
/// the match result to the listener. Returns the match result.
/// 'listener' must not be NULL.
/// Value cannot be passed by const reference, because some matchers take a
/// non-const argument.
#[cfg(feature = "unittests")]
pub unsafe fn match_print_and_explain_const<Value: Copy>(
    value: *const Value,
    matcher: *const Matcher<*const Value, Value>,
    listener: *mut MatchResultListener,
) -> bool {
    if !MatchResultListener::is_interested(listener) {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return MatcherBase::<*const Value, Value>::matches(matcher as *const MatcherBase<*const Value, Value>, value);
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = MatcherBase::<*const Value, Value>::match_and_explain(
        matcher as *const MatcherBase<*const Value, Value>,
        value,
        inner_listener as *mut MatchResultListener,
    );
    universal_print_4::<Value>(value, MatchResultListener::stream(listener));
    {
        rt::temp!(t, string);
        StringMatchResultListener::str(t.p(), inner_listener);
        print_if_not_empty(t.live(), MatchResultListener::stream(listener));
    }
    match_
}

#[cfg(feature = "unittests")]
pub unsafe fn match_print_and_explain_const_2<Value: Copy>(
    value: *const Value,
    matcher: *const Matcher<*const Value, Value>,
    listener: *mut MatchResultListener,
) -> bool
where
    ostream: Shl<Value>,
{
    if !MatchResultListener::is_interested(listener) {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return MatcherBase::<*const Value, Value>::matches(matcher as *const MatcherBase<*const Value, Value>, value);
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = MatcherBase::<*const Value, Value>::match_and_explain(
        matcher as *const MatcherBase<*const Value, Value>,
        value,
        inner_listener as *mut MatchResultListener,
    );
    universal_print::<Value>(*value, MatchResultListener::stream(listener));
    {
        rt::temp!(t, string);
        StringMatchResultListener::str(t.p(), inner_listener);
        print_if_not_empty(t.live(), MatchResultListener::stream(listener));
    }
    match_
}

#[cfg(feature = "unittests")]
pub unsafe fn match_print_and_explain<Value: Copy, T: Copy>(
    value: *const Value,
    matcher: *const Matcher<*const Value, Value>,
    listener: *mut MatchResultListener,
) -> bool
where
    T: Print<*const Value>,
{
    if !MatchResultListener::is_interested(listener) {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return MatcherBase::<*const Value, Value>::matches(matcher as *const MatcherBase<*const Value, Value>, value);
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = MatcherBase::<*const Value, Value>::match_and_explain(
        matcher as *const MatcherBase<*const Value, Value>,
        value,
        inner_listener as *mut MatchResultListener,
    );
    universal_print_2::<*const Value, T>(value, MatchResultListener::stream(listener));
    {
        rt::temp!(t, string);
        StringMatchResultListener::str(t.p(), inner_listener);
        print_if_not_empty(t.live(), MatchResultListener::stream(listener));
    }
    match_
}

#[cfg(feature = "unittests")]
pub unsafe fn match_print_and_explain_t_node<T: Copy>(
    value: *const TNode<T>,
    matcher: *const Matcher<*const TNode<T>, TNode<T>>,
    listener: *mut MatchResultListener,
) -> bool {
    if !MatchResultListener::is_interested(listener) {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return MatcherBase::<*const TNode<T>, TNode<T>>::matches(
            matcher as *const MatcherBase<*const TNode<T>, TNode<T>>,
            value,
        );
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = MatcherBase::<*const TNode<T>, TNode<T>>::match_and_explain(
        matcher as *const MatcherBase<*const TNode<T>, TNode<T>>,
        value,
        inner_listener as *mut MatchResultListener,
    );
    universal_print_2::<TNode<T>, UniversalPrinter>(*value, MatchResultListener::stream(listener));
    {
        rt::temp!(t, string);
        StringMatchResultListener::str(t.p(), inner_listener);
        print_if_not_empty(t.live(), MatchResultListener::stream(listener));
    }
    match_
}

#[cfg(feature = "unittests")]
rt::forward!(*const *mut i8 as MatchPrintAndExplain<*mut i8>: match_print_and_explain(value: Self, matcher: *const Matcher<*const *mut i8, *mut i8>, listener: *mut MatchResultListener) -> bool = match_print_and_explain_i8);
#[cfg(feature = "unittests")]
rt::forward!(*const EmbedderStackState as MatchPrintAndExplain<EmbedderStackState>: match_print_and_explain(value: Self, matcher: *const Matcher<*const EmbedderStackState, EmbedderStackState>, listener: *mut MatchResultListener) -> bool = match_print_and_explain_const::<EmbedderStackState>);
#[cfg(feature = "unittests")]
rt::forward!(*const Local<Value> as MatchPrintAndExplain<Local<Value>>: match_print_and_explain(value: Self, matcher: *const Matcher<*const Local<Value>, Local<Value>>, listener: *mut MatchResultListener) -> bool = match_print_and_explain_const::<Local<Value>>);
#[cfg(feature = "unittests")]
rt::forward!(*const TryAbortResult as MatchPrintAndExplain<TryAbortResult>: match_print_and_explain(value: Self, matcher: *const Matcher<*const TryAbortResult, TryAbortResult>, listener: *mut MatchResultListener) -> bool = match_print_and_explain_const::<TryAbortResult>);
#[cfg(feature = "unittests")]
rt::forward!(*const f64 as MatchPrintAndExplain<f64>: match_print_and_explain(value: Self, matcher: *const Matcher<*const f64, f64>, listener: *mut MatchResultListener) -> bool = match_print_and_explain_f64);
#[cfg(feature = "unittests")]
rt::forward!(*const i32 as MatchPrintAndExplain<i32>: match_print_and_explain(value: Self, matcher: *const Matcher<*const i32, i32>, listener: *mut MatchResultListener) -> bool = match_print_and_explain_const_2::<i32>);
#[cfg(feature = "unittests")]
rt::forward!(*const usize as MatchPrintAndExplain<usize>: match_print_and_explain(value: Self, matcher: *const Matcher<*const usize, usize>, listener: *mut MatchResultListener) -> bool = match_print_and_explain_const_2::<usize>);
#[cfg(feature = "unittests")]
rt::forward!(*const MapI32UseCounterFeature as MatchPrintAndExplain<MapI32UseCounterFeature>: match_print_and_explain(value: Self, matcher: *const Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature>, listener: *mut MatchResultListener) -> bool = match_print_and_explain::<MapI32UseCounterFeature, UniversalPrinter>);

#[cfg(feature = "unittests")]
impl<T: Copy> MatchPrintAndExplain<span<i32, T>> for *const span<i32, T>
where
    Self: PrintTo,
{
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<*const span<i32, T>, span<i32, T>>,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain::<span<i32, T>, UniversalPrinter>(value, matcher, listener)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*const UnorderedSetString as MatchPrintAndExplain<UnorderedSetString>: match_print_and_explain(value: Self, matcher: *const Matcher<*const UnorderedSetString, UnorderedSetString>, listener: *mut MatchResultListener) -> bool = match_print_and_explain::<UnorderedSetString, UniversalPrinter>);

#[cfg(feature = "unittests")]
impl<T: Copy> MatchPrintAndExplain<vector<T, allocator<T>>> for *const vector<T, allocator<T>>
where
    Self: PrintTo,
{
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<*const vector<T, allocator<T>>, vector<T, allocator<T>>>,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain::<vector<T, allocator<T>>, UniversalPrinter>(value, matcher, listener)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*const [u32; 4] as MatchPrintAndExplain<[u32; 4]>: match_print_and_explain(value: Self, matcher: *const Matcher<*const [u32; 4], [u32; 4]>, listener: *mut MatchResultListener) -> bool = match_print_and_explain::<[u32; 4], UniversalPrinterArray>);
#[cfg(feature = "unittests")]
rt::forward!(*const ConstVector<i32> as MatchPrintAndExplain<ConstVector<i32>>: match_print_and_explain(value: Self, matcher: *const Matcher<*const ConstVector<i32>, ConstVector<i32>>, listener: *mut MatchResultListener) -> bool = match_print_and_explain::<ConstVector<i32>, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*const Vector<i32> as MatchPrintAndExplain<Vector<i32>>: match_print_and_explain(value: Self, matcher: *const Matcher<*const Vector<i32>, Vector<i32>>, listener: *mut MatchResultListener) -> bool = match_print_and_explain::<Vector<i32>, UniversalPrinter>);

#[cfg(feature = "unittests")]
impl<T: Copy> MatchPrintAndExplain<ZoneVector<*mut T>> for *const ZoneVector<*mut T> {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<*const ZoneVector<*mut T>, ZoneVector<*mut T>>,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain::<ZoneVector<*mut T>, UniversalPrinter>(value, matcher, listener)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*const BasicBlock as MatchPrintAndExplain<BasicBlock>: match_print_and_explain(value: Self, matcher: *const Matcher<*const BasicBlock, BasicBlock>, listener: *mut MatchResultListener) -> bool = match_print_and_explain::<BasicBlock, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*const NodeInputs as MatchPrintAndExplain<NodeInputs>: match_print_and_explain(value: Self, matcher: *const Matcher<*const NodeInputs, NodeInputs>, listener: *mut MatchResultListener) -> bool = match_print_and_explain::<NodeInputs, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(*const NodeUses as MatchPrintAndExplain<NodeUses>: match_print_and_explain(value: Self, matcher: *const Matcher<*const NodeUses, NodeUses>, listener: *mut MatchResultListener) -> bool = match_print_and_explain::<NodeUses, UniversalPrinter>);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, const M: i32> MatchPrintAndExplain<BitMask<T, N, M>> for *const BitMask<T, N, M>
where
    Self: PrintTo,
{
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain::<BitMask<T, N, M>, UniversalPrinter>(value, matcher, listener)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*const unique_ptr<Task, default_delete<Task>> as MatchPrintAndExplain<unique_ptr<Task, default_delete<Task>>>: match_print_and_explain(value: Self, matcher: *const MatcherTask, listener: *mut MatchResultListener) -> bool = match_print_and_explain_task);

#[cfg(feature = "unittests")]
impl<T: Copy> MatchPrintAndExplain<TNode<T>> for *const TNode<T> {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<*const TNode<T>, TNode<T>>,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain_t_node::<T>(value, matcher, listener)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*const Status as MatchPrintAndExplain<Status>: match_print_and_explain(value: Self, matcher: *const Matcher<*const Status, Status>, listener: *mut MatchResultListener) -> bool = match_print_and_explain_status);
#[cfg(feature = "unittests")]
rt::forward!(*const *mut Node as MatchPrintAndExplain<*mut Node>: match_print_and_explain(value: Self, matcher: *const Matcher<*const *mut Node, *mut Node>, listener: *mut MatchResultListener) -> bool = match_print_and_explain_node);

/// An internal helper class for doing compile-time loop on a tuple's
/// fields.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TuplePrefix<const N: usize> {
    pub _empty: u8,
}

#[cfg(not(feature = "libv8.so"))]
impl TuplePrefix<1> {
    /// TuplePrefix<N>::Matches(matcher_tuple, value_tuple) returns true
    /// if and only if the first N fields of matcher_tuple matches
    /// the first N fields of value_tuple, respectively.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn matches<T: Copy, ValueTuple: Copy>(
        matcher_tuple: *const TupleMatcher<Matcher<T>>,
        value_tuple: *const ValueTuple,
    ) -> bool
    where
        *const ValueTuple: GetOperation<*const T, T>,
    {
        TuplePrefix0::matches::<*const TupleMatcher<Matcher<T>>, *const ValueTuple>(matcher_tuple, value_tuple)
            && <MatcherBase<T>>::matches(
                get_copy_matcher_tuple::<T>(matcher_tuple) as *const MatcherBase<T>,
                <*const ValueTuple as GetOperation<*const T, T>>::get(value_tuple),
            )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn matches_matcher_tuple_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        matcher_tuple: *const tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>,
        value_tuple: *const tuple<T, U, V>,
    ) -> bool {
        TuplePrefix0::matches::<*const tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>, *const tuple<T, U, V>>(
            matcher_tuple,
            value_tuple,
        ) && <MatcherBase<T>>::matches(
            get_copy_0_tuple_2::<Matcher<T>, Matcher<U>, Matcher<V, W>>(matcher_tuple) as *const MatcherBase<T>,
            get_copy_0_tuple::<T, U, V>(value_tuple),
        )
    }

    /// TuplePrefix<N>::ExplainMatchFailuresTo(matchers, values, os)
    /// describes failures in matching the first N fields of matchers
    /// against the first N fields of values.  If there is no failure,
    /// nothing will be streamed to os.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_failures_to_tuple<T: Copy, ValueTuple: Copy>(
        matchers: *const TupleMatcher<Matcher<T>>,
        values: *const ValueTuple,
        os: *mut ostream,
    ) where
        Matcher<T>: rt::Destroy + NewWithZone<*const Matcher<T>, (), false, (), (), false>,
        *const ValueTuple: GetOperation<*const T, T>,
    {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<T>,
            matcher = <Matcher<T> as NewWithZone<*const Matcher<T>, (), false, (), (), false>>::new(
                get_copy_matcher_tuple::<T>(matchers)
            )
        );
        let value = <*const ValueTuple as GetOperation<*const T, T>>::get(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<T>>::match_and_explain(&raw const matcher.base, value, listener as *mut MatchResultListener) {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            <MatcherBase<T>>::describe_to(get_copy_matcher_tuple::<T>(matchers) as *const MatcherBase<T>, os);
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_4::<T>(value, os);
            {
                rt::temp!(t, string);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_failures_to_unique_ptr<T: Copy>(
        matchers: *const TupleMatcherMatcher<
            Matcher<unique_ptr<T, default_delete<T>>>,
            Matcher<*const SourceLocation, SourceLocation>,
        >,
        values: *const TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
        os: *mut ostream,
    ) where
        Matcher<unique_ptr<T, default_delete<T>>>:
            rt::Destroy + NewWithZone<*const Matcher<unique_ptr<T, default_delete<T>>>, (), false, (), (), false>,
    {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<unique_ptr<T, default_delete<T>>>,
            matcher = <Matcher<unique_ptr<T, default_delete<T>>> as NewWithZone<
                *const Matcher<unique_ptr<T, default_delete<T>>>,
                (),
                false,
                (),
                (),
                false,
            >>::new(get_copy_matcher_0::<
                unique_ptr<T, default_delete<T>>,
                *const SourceLocation,
                SourceLocation,
            >(matchers))
        );
        let value = get_copy_source_location_0::<T>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<unique_ptr<T, default_delete<T>>>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            <MatcherBase<unique_ptr<T, default_delete<T>>>>::describe_to(
                get_copy_matcher_0::<unique_ptr<T, default_delete<T>>, *const SourceLocation, SourceLocation>(matchers)
                    as *const MatcherBase<unique_ptr<T, default_delete<T>>>,
                os,
            );
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_3::<unique_ptr<T, default_delete<T>>, T, default_delete<T>>(value, os);
            {
                rt::temp!(t, string);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_failures_to<T: Copy, U: Copy, ValueTuple: Copy>(
        matchers: *const TupleMatcherMatcher<Matcher<*mut T>, Matcher<U>>,
        values: *const ValueTuple,
        os: *mut ostream,
    ) where
        Matcher<*mut T>: rt::Destroy + NewWithZone<*const Matcher<*mut T>, (), false, (), (), false>,
        *const ValueTuple: Get<*mut T, 0, *mut T, U>,
    {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<*mut T>,
            matcher = <Matcher<*mut T> as NewWithZone<*const Matcher<*mut T>, (), false, (), (), false>>::new(
                get_copy_matcher_0::<*mut T, U, U>(matchers)
            )
        );
        let value = <*const ValueTuple as Get<*mut T, 0, *mut T, U>>::get(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<*mut T>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            <MatcherBase<*mut T>>::describe_to(
                get_copy_matcher_0::<*mut T, U, U>(matchers) as *const MatcherBase<*mut T>,
                os,
            );
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_ptr::<*mut T, T>(*value, os);
            {
                rt::temp!(t, string);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_failures_to_ptr<T: Copy>(
        matchers: *const TupleMatcher<Matcher<*mut T>>,
        values: *const tuple_1_2<*mut T>,
        os: *mut ostream,
    ) where
        Matcher<*mut T>: rt::Destroy + NewWithZone<*const Matcher<*mut T>, (), false, (), (), false>,
    {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<*mut T>,
            matcher = <Matcher<*mut T> as NewWithZone<*const Matcher<*mut T>, (), false, (), (), false>>::new(
                get_copy_matcher_tuple::<*mut T>(matchers)
            )
        );
        let value = get_copy_tuple_7::<T>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<*mut T>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            <MatcherBase<*mut T>>::describe_to(
                get_copy_matcher_tuple::<*mut T>(matchers) as *const MatcherBase<*mut T>,
                os,
            );
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_ptr::<*mut T, T>(*value, os);
            {
                rt::temp!(t, string);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<const N: usize> TuplePrefix<N> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn matches_matcher_tuple<
        T: Copy,
        U: Copy,
        V: Copy,
        ValueTuple: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        const M: usize,
        Z: Copy,
        T2: Copy,
    >(
        matcher_tuple: *const TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>,
        value_tuple: *const ValueTuple,
    ) -> bool
    where
        W: Matches<
                *const TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>,
                *const ValueTuple,
                TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>,
                ValueTuple,
                Z,
                T2,
                T2,
                0,
                (),
                (),
                0,
                0,
            >,
        *const TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>: GetMatcher<Matcher<X, Y>, M, Matcher<T>, Matcher<U, V>>,
        *const ValueTuple: Get<Y, M, T, U>,
    {
        <W as Matches<
            *const TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>,
            *const ValueTuple,
            TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>,
            ValueTuple,
            Z,
            T2,
            T2,
            0,
            (),
            (),
            0,
            0,
        >>::matches(matcher_tuple, value_tuple)
            && MatcherBase::<X, Y>::matches(
                <*const TupleMatcherMatcher<Matcher<T>, Matcher<U, V>> as GetMatcher<
                    Matcher<X, Y>,
                    M,
                    Matcher<T>,
                    Matcher<U, V>,
                >>::get(matcher_tuple) as *const MatcherBase<X, Y>,
                <*const ValueTuple as Get<Y, M, T, U>>::get(value_tuple),
            )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn matches_node<T: Copy, const M: usize, U: Copy, const K: usize, V: Copy, const L: usize, W: Copy>(
        matcher_tuple: *const TupleNodeMatcherNode,
        value_tuple: *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    ) -> bool
    where
        T: Matches<
                *const TupleNodeMatcherNode,
                *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
                TupleNodeMatcherNode,
                tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
                U,
                V,
                W,
                K,
                (),
                (),
                L,
                0,
            >,
        *const TupleNodeMatcherNode: template_utils::Get<
                *const Matcher<*mut Node>,
                M,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
                0,
            >,
        *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>:
            template_utils::Get<*const *mut Node, M, *mut Node, *mut Node, *mut Node, *mut Node, 0>,
    {
        <T as Matches<
            *const TupleNodeMatcherNode,
            *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
            TupleNodeMatcherNode,
            tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
            U,
            V,
            W,
            K,
            (),
            (),
            L,
            0,
        >>::matches(matcher_tuple, value_tuple)
            && <MatcherBase<*mut Node>>::matches(
                <*const TupleNodeMatcherNode as template_utils::Get<
                    *const Matcher<*mut Node>,
                    M,
                    Matcher<*mut Node>,
                    Matcher<*mut Node>,
                    Matcher<*mut Node>,
                    Matcher<*mut Node>,
                    0,
                >>::get(matcher_tuple) as *const MatcherBase<*mut Node>,
                <*const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node> as template_utils::Get<
                    *const *mut Node,
                    M,
                    *mut Node,
                    *mut Node,
                    *mut Node,
                    *mut Node,
                    0,
                >>::get(value_tuple),
            )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_failures_to_node_tuple<const M: usize>(
        matchers: *const TupleNodeMatcherNode,
        values: *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
        os: *mut ostream,
    ) where
        TuplePrefix<M>:
            ExplainMatchFailuresTo<TupleNodeMatcherNode, tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>>,
        *const TupleNodeMatcherNode: template_utils::Get<
                *const Matcher<*mut Node>,
                M,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
                0,
            >,
        *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>:
            template_utils::Get<*const *mut Node, M, *mut Node, *mut Node, *mut Node, *mut Node, 0>,
    {
        // First, describes failures in the first N - 1 fields.
        <TuplePrefix<M> as ExplainMatchFailuresTo<
            TupleNodeMatcherNode,
            tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
        >>::explain_match_failures_to(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<*mut Node>,
            matcher = <Matcher<*mut Node>>::new_copy(<*const TupleNodeMatcherNode as template_utils::Get<
                *const Matcher<*mut Node>,
                M,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
                0,
            >>::get(matchers))
        );
        let value = <*const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node> as template_utils::Get<
            *const *mut Node,
            M,
            *mut Node,
            *mut Node,
            *mut Node,
            *mut Node,
            0,
        >>::get(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<*mut Node>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), N - 1), c": ".as_ptr());
            <MatcherBase<*mut Node>>::describe_to(
                <*const TupleNodeMatcherNode as template_utils::Get<
                    *const Matcher<*mut Node>,
                    M,
                    Matcher<*mut Node>,
                    Matcher<*mut Node>,
                    Matcher<*mut Node>,
                    Matcher<*mut Node>,
                    0,
                >>::get(matchers) as *const MatcherBase<*mut Node>,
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

#[cfg(not(feature = "libv8.so"))]
impl TuplePrefix<2> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn matches<T: Copy, U: Copy, V: Copy, W: Copy>(
        matcher_tuple: *const tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>,
        value_tuple: *const tuple<T, U, V>,
    ) -> bool {
        TuplePrefix::<1>::matches_matcher_tuple_2::<T, U, V, W>(matcher_tuple, value_tuple)
            && <MatcherBase<U>>::matches(
                get_copy_1_tuple_2::<Matcher<T>, Matcher<U>, Matcher<V, W>>(matcher_tuple) as *const MatcherBase<U>,
                get_copy_1_tuple::<T, U, V>(value_tuple),
            )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_failures_to<T: Copy>(
        matchers: *const TupleMatcherMatcher<
            Matcher<unique_ptr<T, default_delete<T>>>,
            Matcher<*const SourceLocation, SourceLocation>,
        >,
        values: *const TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
        os: *mut ostream,
    ) where
        Matcher<unique_ptr<T, default_delete<T>>>:
            rt::Destroy + NewWithZone<*const Matcher<unique_ptr<T, default_delete<T>>>, (), false, (), (), false>,
    {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<1>::explain_match_failures_to_unique_ptr::<T>(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<*const SourceLocation, SourceLocation>,
            matcher = Matcher::<*const SourceLocation, SourceLocation>::new_copy(get_copy_matcher_1::<
                unique_ptr<T, default_delete<T>>,
                *const SourceLocation,
                SourceLocation,
            >(matchers))
        );
        let value = get_copy_source_location_1::<T>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !MatcherBase::<*const SourceLocation, SourceLocation>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 2 - 1), c": ".as_ptr());
            MatcherBase::<*const SourceLocation, SourceLocation>::describe_to(
                get_copy_matcher_1::<unique_ptr<T, default_delete<T>>, *const SourceLocation, SourceLocation>(matchers)
                    as *const MatcherBase<*const SourceLocation, SourceLocation>,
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

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_failures_to_isolate_tuple<T: Copy>(
        matchers: *const TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<Local<T>>>,
        values: *const TupleIsolateLocal<Local<T>>,
        os: *mut ostream,
    ) where
        Matcher<Local<T>>: rt::Destroy + NewWithZone<*const Matcher<Local<T>>, (), false, (), (), false>,
    {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<1>::explain_match_failures_to::<Isolate, Local<T>, TupleIsolateLocal<Local<T>>>(
            matchers, values, os,
        );
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<Local<T>>,
            matcher = <Matcher<Local<T>> as NewWithZone<*const Matcher<Local<T>>, (), false, (), (), false>>::new(
                get_copy_matcher_1::<*mut Isolate, Local<T>, Local<T>>(matchers)
            )
        );
        let value = get_copy_local_1::<T>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<Local<T>>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 2 - 1), c": ".as_ptr());
            <MatcherBase<Local<T>>>::describe_to(
                get_copy_matcher_1::<*mut Isolate, Local<T>, Local<T>>(matchers) as *const MatcherBase<Local<T>>,
                os,
            );
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_4::<Local<T>>(value, os);
            {
                rt::temp!(t, string);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }
}

pub trait Matches<T, U, MatcherTuple, ValueTuple, V, W, X, const N: usize, Y, Z, const M: usize, const K: usize>:
    Sized
{
    unsafe fn matches(p1: T, p2: U) -> bool;
}

#[cfg(not(feature = "libv8.so"))]
pub trait Get<T, const IP: usize, _Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> *const T;
}

pub trait GetMatcher<T, const IP: usize, _Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> *const T;
}

#[cfg(feature = "unittests")]
impl<T: Copy, ValueTuple: Copy>
    Matches<
        *const TupleMatcher<Matcher<T>>,
        *const ValueTuple,
        TupleMatcher<Matcher<T>>,
        ValueTuple,
        (),
        (),
        (),
        0,
        (),
        (),
        0,
        0,
    > for TuplePrefix<1>
where
    *const ValueTuple: GetOperation<*const T, T>,
{
    #[inline(always)]
    unsafe fn matches(matcher_tuple: *const TupleMatcher<Matcher<T>>, value_tuple: *const ValueTuple) -> bool {
        TuplePrefix::<1>::matches::<T, ValueTuple>(matcher_tuple, value_tuple)
    }
}

#[cfg(feature = "unittests")]
impl<
    T: Copy,
    U: Copy,
    V: Copy,
    ValueTuple: Copy,
    const N: usize,
    W: Copy,
    X: Copy,
    Y: Copy,
    const M: usize,
    Z: Copy,
    T2: Copy,
>
    Matches<
        *const TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>,
        *const ValueTuple,
        TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>,
        ValueTuple,
        W,
        X,
        Y,
        M,
        Z,
        T2,
        0,
        0,
    > for TuplePrefix<N>
where
    W: Matches<
            *const TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>,
            *const ValueTuple,
            TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>,
            ValueTuple,
            Z,
            T2,
            T2,
            0,
            (),
            (),
            0,
            0,
        >,
    *const TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>: GetMatcher<Matcher<X, Y>, M, Matcher<T>, Matcher<U, V>>,
    *const ValueTuple: Get<Y, M, T, U>,
{
    #[inline(always)]
    unsafe fn matches(
        matcher_tuple: *const TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>,
        value_tuple: *const ValueTuple,
    ) -> bool {
        TuplePrefix::<N>::matches_matcher_tuple::<T, U, V, ValueTuple, W, X, Y, M, Z, T2>(matcher_tuple, value_tuple)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy, const M: usize, U: Copy, const K: usize, V: Copy, const L: usize, W: Copy>
    Matches<
        *const TupleNodeMatcherNode,
        *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
        TupleNodeMatcherNode,
        tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
        T,
        U,
        V,
        M,
        W,
        (),
        K,
        L,
    > for TuplePrefix<N>
where
    T: Matches<
            *const TupleNodeMatcherNode,
            *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
            TupleNodeMatcherNode,
            tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
            U,
            V,
            W,
            K,
            (),
            (),
            L,
            0,
        >,
    *const TupleNodeMatcherNode: template_utils::Get<
            *const Matcher<*mut Node>,
            M,
            Matcher<*mut Node>,
            Matcher<*mut Node>,
            Matcher<*mut Node>,
            Matcher<*mut Node>,
            0,
        >,
    *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>:
        template_utils::Get<*const *mut Node, M, *mut Node, *mut Node, *mut Node, *mut Node, 0>,
{
    #[inline(always)]
    unsafe fn matches(
        matcher_tuple: *const TupleNodeMatcherNode,
        value_tuple: *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    ) -> bool {
        TuplePrefix::<N>::matches_node::<T, M, U, K, V, L, W>(matcher_tuple, value_tuple)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<3> as Matches<*const TupleTaskMatcherF64, *const TupleTask, TupleTaskMatcherF64, TupleTask, (), (), (), 0, (), (), 0, 0>: matches(matcher_tuple: *const TupleTaskMatcherF64, value_tuple: *const TupleTask) -> bool = TuplePrefix::<3>::matches);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<3> as Matches<*const TupleNodeMatcherU32, *const tuple<*mut Node, *mut Node, u32>, TupleNodeMatcherU32, tuple<*mut Node, *mut Node, u32>, (), (), (), 0, (), (), 0, 0>: matches(matcher_tuple: *const TupleNodeMatcherU32, value_tuple: *const tuple<*mut Node, *mut Node, u32>) -> bool = TuplePrefix::<3>::matches_3);

pub trait ExplainMatchFailuresTo<MatcherTuple, ValueTuple>: Sized {
    unsafe fn explain_match_failures_to(matchers: *const MatcherTuple, values: *const ValueTuple, os: *mut ostream);
}

#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as ExplainMatchFailuresTo<TupleMatcher<Matcher<EmbedderStackState>>, TupleEmbedderStackState>: explain_match_failures_to(matchers: *const TupleMatcher<Matcher<EmbedderStackState>>, values: *const TupleEmbedderStackState, os: *mut ostream) = Self::explain_match_failures_to_tuple::<EmbedderStackState, TupleEmbedderStackState>);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as ExplainMatchFailuresTo<TupleMatcher<Matcher<GCConfig>>, TupleGCConfig>: explain_match_failures_to(matchers: *const TupleMatcher<Matcher<GCConfig>>, values: *const TupleGCConfig, os: *mut ostream) = Self::explain_match_failures_to_tuple::<GCConfig, TupleGCConfig>);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as ExplainMatchFailuresTo<TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>, TupleFnFunctionRef>: explain_match_failures_to(matchers: *const TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>, values: *const TupleFnFunctionRef, os: *mut ostream) = Self::explain_match_failures_to_tuple::<FunctionRef<unsafe fn(usize) -> bool>, TupleFnFunctionRef>);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as ExplainMatchFailuresTo<TupleMatcher<Matcher<f64>>, TupleF64>: explain_match_failures_to(matchers: *const TupleMatcher<Matcher<f64>>, values: *const TupleF64, os: *mut ostream) = TuplePrefix::<1>::explain_match_failures_to_f64);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as ExplainMatchFailuresTo<TupleMatcher<Matcher<usize>>, tuple_1_4>: explain_match_failures_to(matchers: *const TupleMatcher<Matcher<usize>>, values: *const tuple_1_4, os: *mut ostream) = TuplePrefix::<1>::explain_match_failures_to_usize);

#[cfg(feature = "unittests")]
impl<T: Copy> ExplainMatchFailuresTo<TupleMatcher<Matcher<*mut T>>, tuple_1_2<*mut T>> for TuplePrefix<1>
where
    Matcher<*mut T>: rt::Destroy + NewWithZone<*const Matcher<*mut T>, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn explain_match_failures_to(
        matchers: *const TupleMatcher<Matcher<*mut T>>,
        values: *const tuple_1_2<*mut T>,
        os: *mut ostream,
    ) {
        TuplePrefix::<1>::explain_match_failures_to_ptr::<T>(matchers, values, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as ExplainMatchFailuresTo<TupleNodeMatcherNode, tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>>: explain_match_failures_to(matchers: *const TupleNodeMatcherNode, values: *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>, os: *mut ostream) = TuplePrefix::<1>::explain_match_failures_to_node_matcher_1_2);

#[cfg(feature = "unittests")]
impl<T: Copy>
    ExplainMatchFailuresTo<
        TupleMatcherMatcher<Matcher<unique_ptr<T, default_delete<T>>>, Matcher<*const SourceLocation, SourceLocation>>,
        TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
    > for TuplePrefix<2>
where
    Matcher<unique_ptr<T, default_delete<T>>>:
        rt::Destroy + NewWithZone<*const Matcher<unique_ptr<T, default_delete<T>>>, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn explain_match_failures_to(
        matchers: *const TupleMatcherMatcher<
            Matcher<unique_ptr<T, default_delete<T>>>,
            Matcher<*const SourceLocation, SourceLocation>,
        >,
        values: *const TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
        os: *mut ostream,
    ) {
        TuplePrefix::<2>::explain_match_failures_to::<T>(matchers, values, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<2> as ExplainMatchFailuresTo<TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>, TupleIsolateU32>: explain_match_failures_to(matchers: *const TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>, values: *const TupleIsolateU32, os: *mut ostream) = TuplePrefix::<2>::explain_match_failures_to_isolate_matcher);

#[cfg(feature = "unittests")]
impl<T: Copy>
    ExplainMatchFailuresTo<TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<Local<T>>>, TupleIsolateLocal<Local<T>>>
    for TuplePrefix<2>
where
    Matcher<Local<T>>: rt::Destroy + NewWithZone<*const Matcher<Local<T>>, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn explain_match_failures_to(
        matchers: *const TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<Local<T>>>,
        values: *const TupleIsolateLocal<Local<T>>,
        os: *mut ostream,
    ) {
        TuplePrefix::<2>::explain_match_failures_to_isolate_tuple::<T>(matchers, values, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<2> as ExplainMatchFailuresTo<TupleNodeMatcherNode, tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>>: explain_match_failures_to(matchers: *const TupleNodeMatcherNode, values: *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>, os: *mut ostream) = Self::explain_match_failures_to_node_tuple::<1>);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<3> as ExplainMatchFailuresTo<TupleNodeMatcherNode, tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>>: explain_match_failures_to(matchers: *const TupleNodeMatcherNode, values: *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>, os: *mut ostream) = Self::explain_match_failures_to_node_tuple::<2>);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<4> as ExplainMatchFailuresTo<TupleNodeMatcherNode, tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>>: explain_match_failures_to(matchers: *const TupleNodeMatcherNode, values: *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>, os: *mut ostream) = Self::explain_match_failures_to_node_tuple::<3>);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<2> as ExplainMatchFailuresTo<TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>, tuple_2<*mut Node, *mut Node>>: explain_match_failures_to(matchers: *const TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>, values: *const tuple_2<*mut Node, *mut Node>, os: *mut ostream) = TuplePrefix::<2>::explain_match_failures_to_node_matcher_2_2);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<3> as ExplainMatchFailuresTo<TupleTaskMatcherF64, TupleTask>: explain_match_failures_to(matchers: *const TupleTaskMatcherF64, values: *const TupleTask, os: *mut ostream) = TuplePrefix::<3>::explain_match_failures_to);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<3> as ExplainMatchFailuresTo<TupleNodeMatcherU32, tuple<*mut Node, *mut Node, u32>>: explain_match_failures_to(matchers: *const TupleNodeMatcherU32, values: *const tuple<*mut Node, *mut Node, u32>, os: *mut ostream) = TuplePrefix::<3>::explain_match_failures_to_node_matcher_3);

/// The base case.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TuplePrefix0 {
    pub _empty: u8,
}

impl TuplePrefix0 {
    #[inline]
    pub unsafe fn matches<T: Copy, U: Copy>(p1: T, p2: U) -> bool { true }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> Matches<T, U, V, W, (), (), (), 0, (), (), 0, 0> for TuplePrefix0 {
    #[inline(always)]
    unsafe fn matches(p1: T, p2: U) -> bool { TuplePrefix0::matches::<T, U>(p1, p2) }
}

/// tuple_matches(matcher_tuple, value_tuple) returns true if and only if
/// all matchers in matcher_tuple match the corresponding fields in
/// value_tuple.  It is a compiler error if matcher_tuple and
/// value_tuple have different number of fields or incompatible field
/// types.
pub unsafe fn tuple_matches<
    T: Copy,
    U: Copy,
    V: Copy,
    MatcherTuple: Copy,
    ValueTuple: Copy,
    W: Copy,
    X: Copy,
    Y: Copy,
    const N: usize,
    Z: Copy,
    T2: Copy,
    const M: usize,
    const K: usize,
>(
    matcher_tuple: T,
    value_tuple: U,
) -> bool
where
    V: Matches<T, U, MatcherTuple, ValueTuple, W, X, Y, N, Z, T2, M, K>,
{
    // Makes sure that matcher_tuple and value_tuple have the same
    // number of fields.
    <V as Matches<T, U, MatcherTuple, ValueTuple, W, X, Y, N, Z, T2, M, K>>::matches(matcher_tuple, value_tuple)
}

/// Describes failures in matching matchers against values.  If there
/// is no failure, nothing will be streamed to os.
pub unsafe fn explain_match_failure_tuple_to<MatcherTuple: Copy, ValueTuple: Copy, const N: usize>(
    matchers: *const MatcherTuple,
    values: *const ValueTuple,
    os: *mut ostream,
) where
    TuplePrefix<N>: ExplainMatchFailuresTo<MatcherTuple, ValueTuple>,
{
    <TuplePrefix<N> as ExplainMatchFailuresTo<MatcherTuple, ValueTuple>>::explain_match_failures_to(
        matchers, values, os,
    );
}

/// TransformTupleValues and its helper.
///
/// TransformTupleValuesHelper hides the internal machinery that
/// TransformTupleValues uses to implement a tuple traversal.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransformTupleValuesHelper<Tuple, Func, OutIter> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Tuple, Func, OutIter)>,
}

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperString = TransformTupleValuesHelper<
    tuple_1<*const i8>,
    CastAndAppendTransform<*const string>,
    back_insert_iterator<vector<MatcherString, allocator<MatcherString>>>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperI32Vector = TransformTupleValuesHelper<
    TupleI32I32I32,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperU8Matcher = TransformTupleValuesHelper<
    TupleI32I32I32,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperI32Allocator = TransformTupleValuesHelper<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperU32 = TransformTupleValuesHelper<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<*const u32>,
    back_insert_iterator<VectorU32Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperI32 = TransformTupleValuesHelper<
    tuple<i32, i32, i32>,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperU8 = TransformTupleValuesHelper<
    tuple<i32, i32, i32>,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperI32Matcher =
    TransformTupleValuesHelper<TupleI32I32, CastAndAppendTransform<*const i32>, back_insert_iterator<VectorI32Matcher>>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperI32Matcher_2 =
    TransformTupleValuesHelper<tuple_1_3, CastAndAppendTransform<*const i32>, back_insert_iterator<VectorI32Matcher>>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperNodePtrMutrtcvoid = TransformTupleValuesHelper<
    tuple_1_2<*mut rt::c_void>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperBasicBlockMatcher = TransformTupleValuesHelper<
    tuple_2<*mut BasicBlock, *mut BasicBlock>,
    CastAndAppendTransform<*const *mut BasicBlock>,
    back_insert_iterator<VectorBasicBlock>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperBasicBlock = TransformTupleValuesHelper<
    tuple_1_2<*mut BasicBlock>,
    CastAndAppendTransform<*const *mut BasicBlock>,
    back_insert_iterator<VectorBasicBlock>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperNodeVector = TransformTupleValuesHelper<
    TupleNodeNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperNodeMatcher = TransformTupleValuesHelper<
    TupleNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperNodeAllocator = TransformTupleValuesHelper<
    tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperNodePtrNode = TransformTupleValuesHelper<
    tuple<*mut Node, *mut Node, *mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperNodeMatcherMatcher = TransformTupleValuesHelper<
    tuple_2<*mut Node, *mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperNodePtrNodeMatcher = TransformTupleValuesHelper<
    tuple_1_2<*mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransformTupleValuesHelperIterateOverTuple<Tuple, Func, OutIter, const REMAINING_SIZE: usize> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Tuple, Func, OutIter)>,
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_6<T, T, T, T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        1,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_6<T, T, T, T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_copy_5::<T, T, T, T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple0<
                tuple_6<T, T, T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_6<T, T, T, T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        2,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_6<T, T, T, T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_copy_4_2::<T, T, T, T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_6<T, T, T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                1,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_6<T, T, T, T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        3,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_6<T, T, T, T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_copy_3_4::<T, T, T, T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_6<T, T, T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                2,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_6<T, T, T, T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        4,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_6<T, T, T, T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_copy_2_6::<T, T, T, T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_6<T, T, T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                3,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_6<T, T, T, T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        5,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_6<T, T, T, T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_copy_1_6::<T, T, T, T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_6<T, T, T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                4,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_6<T, T, T, T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        6,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_6<T, T, T, T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_copy_0_6::<T, T, T, T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_6<T, T, T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                5,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_4<T, T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        1,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_4<T, T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_copy_3_2::<T, T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple0<
                tuple_4<T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_4<T, T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        2,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_4<T, T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_copy_2_tuple::<T, T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_4<T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                1,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_4<T, T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        3,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_4<T, T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_copy_1_3::<T, T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_4<T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                2,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_4<T, T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        4,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_4<T, T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_copy_0_3::<T, T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_4<T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                3,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple<T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        1,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple<T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_copy_2_2::<T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple0<
                tuple<T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple<T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        2,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple<T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_copy_1_tuple::<T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple<T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                1,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple<T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        3,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple<T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_copy_0_tuple::<T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple<T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                2,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(feature = "testing")]
impl<Tuple: Copy, T: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        Tuple,
        CastAndAppendTransform<*const T>,
        back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
        1,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_2(
        self,
        f: CastAndAppendTransform<*const T>,
        t: *const Tuple,
        mut out: back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>
    where
        __split_buffer<Matcher<*const T, T>>: rt::Destroy,
        Matcher<*const T, T>: rt::Destroy + NewWithZone<*mut Matcher<*const T, T>, (), false, (), (), false>,
        *const Tuple: Get<T, 1, T, T>,
        MatcherCastImpl<*const T, T>: CastImpl<Matcher<*const T, T>, T, true, 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const T, T>);
            CastAndAppendTransform::<*const T>::call::<Matcher<*const T, T>, T, T>(
                t_2.p(),
                f,
                *<*const Tuple as Get<T, 1, T, T>>::get(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>::assign(back_insert_iterator::<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple0<
                Tuple,
                CastAndAppendTransform<*const T>,
                back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
            >,
        >()
        .call(f, t, out)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_3(
        self,
        f: CastAndAppendTransform<*const T>,
        t: *const Tuple,
        mut out: back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>
    where
        __split_buffer<Matcher<*const T, T>>: rt::Destroy,
        Matcher<*const T, T>: rt::Destroy + NewWithZone<*mut Matcher<*const T, T>, (), false, (), (), false>,
        *const Tuple: GetOperation<*const T, T>,
        MatcherCastImpl<*const T, T>: CastImpl<Matcher<*const T, T>, T, true, 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const T, T>);
            CastAndAppendTransform::<*const T>::call::<Matcher<*const T, T>, T, T>(
                t_2.p(),
                f,
                *<*const Tuple as GetOperation<*const T, T>>::get(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>::assign(back_insert_iterator::<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple0<
                Tuple,
                CastAndAppendTransform<*const T>,
                back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(feature = "testing")]
impl<Tuple: Copy, T: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        Tuple,
        CastAndAppendTransform<*const T>,
        back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
        2,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_2(
        self,
        f: CastAndAppendTransform<*const T>,
        t: *const Tuple,
        mut out: back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>
    where
        __split_buffer<Matcher<*const T, T>>: rt::Destroy,
        Matcher<*const T, T>: rt::Destroy + NewWithZone<*mut Matcher<*const T, T>, (), false, (), (), false>,
        *const Tuple: Get<T, 0, T, T> + Get<T, 1, T, T>,
        MatcherCastImpl<*const T, T>: CastImpl<Matcher<*const T, T>, T, true, 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const T, T>);
            CastAndAppendTransform::<*const T>::call::<Matcher<*const T, T>, T, T>(
                t_2.p(),
                f,
                *<*const Tuple as Get<T, 0, T, T>>::get(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>::assign(back_insert_iterator::<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                Tuple,
                CastAndAppendTransform<*const T>,
                back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
                1,
            >,
        >()
        .call_2(f, t, out)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransformTupleValuesHelperIterateOverTuple0<Tuple, Func, OutIter> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Tuple, Func, OutIter)>,
}

impl<Tuple: Copy, T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple0<
        Tuple,
        CastAndAppendTransform<*const T>,
        back_insert_iterator<vector<U, allocator<U>>>,
    >
{
    #[inline]
    pub unsafe fn call(
        self,
        p1: CastAndAppendTransform<*const T>,
        p2: *const Tuple,
        out: back_insert_iterator<vector<U, allocator<U>>>,
    ) -> back_insert_iterator<vector<U, allocator<U>>> {
        out
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelper<
        tuple_6<T, T, T, T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    >
{
    /// For each member of tuple 't', taken in order, evaluates '*out++ = f(t)'.
    /// Returns the final value of 'out' in case the caller needs it.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn run(
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_6<T, T, T, T, T, T>,
        out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, ()>,
    {
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_6<T, T, T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                6,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelper<
        tuple_4<T, T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn run(
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_4<T, T, T, T>,
        out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, ()>,
    {
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_4<T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                4,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(feature = "testing")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelper<
        tuple<T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn run(
        f: CastAndAppendTransform<*const U>,
        t: *const tuple<T, T, T>,
        out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, ()>,
    {
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple<T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                3,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(feature = "testing")]
impl<Tuple: Copy, T: Copy>
    TransformTupleValuesHelper<
        Tuple,
        CastAndAppendTransform<*const T>,
        back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn run_2(
        f: CastAndAppendTransform<*const T>,
        t: *const Tuple,
        out: back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>
    where
        __split_buffer<Matcher<*const T, T>>: rt::Destroy,
        Matcher<*const T, T>: rt::Destroy + NewWithZone<*mut Matcher<*const T, T>, (), false, (), (), false>,
        *const Tuple: Get<T, 0, T, T> + Get<T, 1, T, T>,
        MatcherCastImpl<*const T, T>: CastImpl<Matcher<*const T, T>, T, true, 0, ()>,
    {
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                Tuple,
                CastAndAppendTransform<*const T>,
                back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
                2,
            >,
        >()
        .call_2(f, t, out)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn run_3(
        f: CastAndAppendTransform<*const T>,
        t: *const Tuple,
        out: back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>
    where
        __split_buffer<Matcher<*const T, T>>: rt::Destroy,
        Matcher<*const T, T>: rt::Destroy + NewWithZone<*mut Matcher<*const T, T>, (), false, (), (), false>,
        *const Tuple: GetOperation<*const T, T>,
        MatcherCastImpl<*const T, T>: CastImpl<Matcher<*const T, T>, T, true, 0, ()>,
    {
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                Tuple,
                CastAndAppendTransform<*const T>,
                back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
                1,
            >,
        >()
        .call_3(f, t, out)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TransformTupleValuesHelperString as Run<string, tuple_1<*const i8>, MatcherString>: run(f: CastAndAppendTransform<*const string>, t: *const tuple_1<*const i8>, out: back_insert_iterator<vector<MatcherString, allocator<MatcherString>>>) -> back_insert_iterator<vector<MatcherString, allocator<MatcherString>>> = Self::run);

#[cfg(feature = "unittests")]
impl<T: Copy, Tuple: Copy> Run<T, Tuple, Matcher<*const T, T>>
    for TransformTupleValuesHelper<
        Tuple,
        CastAndAppendTransform<*const T>,
        back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    >
where
    __split_buffer<Matcher<*const T, T>>: rt::Destroy,
    Matcher<*const T, T>: rt::Destroy + NewWithZone<*mut Matcher<*const T, T>, (), false, (), (), false>,
    *const Tuple: GetOperation<*const T, T>,
    MatcherCastImpl<*const T, T>: CastImpl<Matcher<*const T, T>, T, true, 0, ()>,
{
    #[inline(always)]
    unsafe fn run(
        f: CastAndAppendTransform<*const T>,
        t: *const Tuple,
        out: back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>> {
        TransformTupleValuesHelper::<
            Tuple,
            CastAndAppendTransform<*const T>,
            back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
        >::run_3(f, t, out)
    }
}

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleString1 = TransformTupleValuesHelperIterateOverTuple<
    tuple_1<*const i8>,
    CastAndAppendTransform<*const string>,
    back_insert_iterator<vector<MatcherString, allocator<MatcherString>>>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_1I32Vector = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_2I32Vector = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_3I32Vector = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_4I32Vector = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
    4,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_5I32 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
    5,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_6I32 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
    6,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_1U8 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8Matcher>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_2U8 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8Matcher>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_3U8 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8Matcher>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_4U8 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8Matcher>,
    4,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_5U8 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8Matcher>,
    5,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_6U8 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8Matcher>,
    6,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_1I32 = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_2I32 = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_3I32 = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_4I32 = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
    4,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_1U32 = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<*const u32>,
    back_insert_iterator<VectorU32Matcher>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_2U32 = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<*const u32>,
    back_insert_iterator<VectorU32Matcher>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_3U32 = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<*const u32>,
    back_insert_iterator<VectorU32Matcher>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_4U32 = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<*const u32>,
    back_insert_iterator<VectorU32Matcher>,
    4,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32Vector1 = TransformTupleValuesHelperIterateOverTuple<
    tuple<i32, i32, i32>,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32Vector2 = TransformTupleValuesHelperIterateOverTuple<
    tuple<i32, i32, i32>,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32Vector3 = TransformTupleValuesHelperIterateOverTuple<
    tuple<i32, i32, i32>,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleU8_1 = TransformTupleValuesHelperIterateOverTuple<
    tuple<i32, i32, i32>,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8Matcher>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleU8_2 = TransformTupleValuesHelperIterateOverTuple<
    tuple<i32, i32, i32>,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8Matcher>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleU8_3 = TransformTupleValuesHelperIterateOverTuple<
    tuple<i32, i32, i32>,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8Matcher>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32Allocator1 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32Allocator2 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32Matcher1 = TransformTupleValuesHelperIterateOverTuple<
    tuple_1_3,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeMatcherMutrtcvoid1 = TransformTupleValuesHelperIterateOverTuple<
    tuple_1_2<*mut rt::c_void>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleBasicBlockAllocator1 = TransformTupleValuesHelperIterateOverTuple<
    tuple_2<*mut BasicBlock, *mut BasicBlock>,
    CastAndAppendTransform<*const *mut BasicBlock>,
    back_insert_iterator<VectorBasicBlock>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleBasicBlockAllocator2 = TransformTupleValuesHelperIterateOverTuple<
    tuple_2<*mut BasicBlock, *mut BasicBlock>,
    CastAndAppendTransform<*const *mut BasicBlock>,
    back_insert_iterator<VectorBasicBlock>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleBasicBlock1 = TransformTupleValuesHelperIterateOverTuple<
    tuple_1_2<*mut BasicBlock>,
    CastAndAppendTransform<*const *mut BasicBlock>,
    back_insert_iterator<VectorBasicBlock>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr1 = TransformTupleValuesHelperIterateOverTuple<
    TupleNodeNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr2 = TransformTupleValuesHelperIterateOverTuple<
    TupleNodeNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr3 = TransformTupleValuesHelperIterateOverTuple<
    TupleNodeNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr4 = TransformTupleValuesHelperIterateOverTuple<
    TupleNodeNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    4,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr5 = TransformTupleValuesHelperIterateOverTuple<
    TupleNodeNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    5,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr6 = TransformTupleValuesHelperIterateOverTuple<
    TupleNodeNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    6,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr1Vector = TransformTupleValuesHelperIterateOverTuple<
    TupleNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr2Vector = TransformTupleValuesHelperIterateOverTuple<
    TupleNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr3Vector = TransformTupleValuesHelperIterateOverTuple<
    TupleNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr4Vector = TransformTupleValuesHelperIterateOverTuple<
    TupleNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    4,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr5Matcher = TransformTupleValuesHelperIterateOverTuple<
    TupleNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    5,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr1Allocator = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr2Allocator = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr3Allocator = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr4Allocator = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    4,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeVector1 = TransformTupleValuesHelperIterateOverTuple<
    tuple<*mut Node, *mut Node, *mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeVector2 = TransformTupleValuesHelperIterateOverTuple<
    tuple<*mut Node, *mut Node, *mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeVector3 = TransformTupleValuesHelperIterateOverTuple<
    tuple<*mut Node, *mut Node, *mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeAllocator1 = TransformTupleValuesHelperIterateOverTuple<
    tuple_2<*mut Node, *mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeAllocator2 = TransformTupleValuesHelperIterateOverTuple<
    tuple_2<*mut Node, *mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeMatcherNode1 = TransformTupleValuesHelperIterateOverTuple<
    tuple_1_2<*mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleString0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple_1<*const i8>,
    CastAndAppendTransform<*const string>,
    back_insert_iterator<vector<MatcherString, allocator<MatcherString>>>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_0I32Vector = TransformTupleValuesHelperIterateOverTuple0<
    TupleI32I32I32,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_0U8 = TransformTupleValuesHelperIterateOverTuple0<
    TupleI32I32I32,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_0I32 = TransformTupleValuesHelperIterateOverTuple0<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_0U32 = TransformTupleValuesHelperIterateOverTuple0<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<*const u32>,
    back_insert_iterator<VectorU32Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32Vector0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple<i32, i32, i32>,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleU8_0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple<i32, i32, i32>,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32Allocator0 = TransformTupleValuesHelperIterateOverTuple0<
    TupleI32I32,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32Matcher0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple_1_3,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeMatcherMutrtcvoid0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple_1_2<*mut rt::c_void>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleBasicBlockAllocator0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple_2<*mut BasicBlock, *mut BasicBlock>,
    CastAndAppendTransform<*const *mut BasicBlock>,
    back_insert_iterator<VectorBasicBlock>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleBasicBlock0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple_1_2<*mut BasicBlock>,
    CastAndAppendTransform<*const *mut BasicBlock>,
    back_insert_iterator<VectorBasicBlock>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr0 = TransformTupleValuesHelperIterateOverTuple0<
    TupleNodeNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr0Vector = TransformTupleValuesHelperIterateOverTuple0<
    TupleNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr0Allocator = TransformTupleValuesHelperIterateOverTuple0<
    tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeVector0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple<*mut Node, *mut Node, *mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeAllocator0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple_2<*mut Node, *mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeMatcherNode0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple_1_2<*mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

pub trait Run<T, Tuple, U>: Sized {
    unsafe fn run(
        f: CastAndAppendTransform<*const T>,
        t: *const Tuple,
        out: back_insert_iterator<vector<U, allocator<U>>>,
    ) -> back_insert_iterator<vector<U, allocator<U>>>;
}

/// Successively invokes 'f(element)' on each element of the tuple 't',
/// appending each result to the 'out' iterator. Returns the final value
/// of 'out'.
pub unsafe fn transform_tuple_values<T: Copy, Tuple: Copy, U: Copy>(
    f: CastAndAppendTransform<*const T>,
    t: *const Tuple,
    out: back_insert_iterator<vector<U, allocator<U>>>,
) -> back_insert_iterator<vector<U, allocator<U>>>
where
    TransformTupleValuesHelper<Tuple, CastAndAppendTransform<*const T>, back_insert_iterator<vector<U, allocator<U>>>>:
        Run<T, Tuple, U>,
{
    <TransformTupleValuesHelper<Tuple, CastAndAppendTransform<*const T>, back_insert_iterator<vector<U, allocator<U>>>> as Run<T, Tuple, U>>::run(f, t, out)
}

#[cfg(feature = "unittests")]
pub unsafe fn transform_tuple_values_5<T: Copy, U: Copy>(
    f: CastAndAppendTransform<*const T>,
    t: *const tuple_6<U, U, U, U, U, U>,
    out: back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
) -> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>
where
    __split_buffer<Matcher<*const T, T>>: rt::Destroy,
    Matcher<*const T, T>: rt::Destroy + NewWithZone<*mut Matcher<*const T, T>, (), false, (), (), false>,
    MatcherCastImpl<*const T, U>: CastImpl<Matcher<*const T, T>, U, true, 0, ()>,
{
    TransformTupleValuesHelper::<
        tuple_6<U, U, U, U, U, U>,
        CastAndAppendTransform<*const T>,
        back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    >::run(f, t, out)
}

#[cfg(feature = "unittests")]
pub unsafe fn transform_tuple_values_3<T: Copy, U: Copy>(
    f: CastAndAppendTransform<*const T>,
    t: *const tuple_4<U, U, U, U>,
    out: back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
) -> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>
where
    __split_buffer<Matcher<*const T, T>>: rt::Destroy,
    Matcher<*const T, T>: rt::Destroy + NewWithZone<*mut Matcher<*const T, T>, (), false, (), (), false>,
    MatcherCastImpl<*const T, U>: CastImpl<Matcher<*const T, T>, U, true, 0, ()>,
{
    TransformTupleValuesHelper::<
        tuple_4<U, U, U, U>,
        CastAndAppendTransform<*const T>,
        back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    >::run(f, t, out)
}

#[cfg(feature = "unittests")]
pub unsafe fn transform_tuple_values_4<T: Copy, U: Copy>(
    f: CastAndAppendTransform<*const T>,
    t: *const tuple<U, U, U>,
    out: back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
) -> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>
where
    __split_buffer<Matcher<*const T, T>>: rt::Destroy,
    Matcher<*const T, T>: rt::Destroy + NewWithZone<*mut Matcher<*const T, T>, (), false, (), (), false>,
    MatcherCastImpl<*const T, U>: CastImpl<Matcher<*const T, T>, U, true, 0, ()>,
{
    TransformTupleValuesHelper::<
        tuple<U, U, U>,
        CastAndAppendTransform<*const T>,
        back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    >::run(f, t, out)
}

#[cfg(feature = "unittests")]
pub unsafe fn transform_tuple_values_2<T: Copy, Tuple: Copy>(
    f: CastAndAppendTransform<*const T>,
    t: *const Tuple,
    out: back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
) -> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>
where
    __split_buffer<Matcher<*const T, T>>: rt::Destroy,
    Matcher<*const T, T>: rt::Destroy + NewWithZone<*mut Matcher<*const T, T>, (), false, (), (), false>,
    *const Tuple: Get<T, 0, T, T> + Get<T, 1, T, T>,
    MatcherCastImpl<*const T, T>: CastImpl<Matcher<*const T, T>, T, true, 0, ()>,
{
    TransformTupleValuesHelper::<
        Tuple,
        CastAndAppendTransform<*const T>,
        back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    >::run_2(f, t, out)
}

#[cfg(feature = "unittests")]
rt::forward!(CastAndAppendTransform<*const string> as TransformTupleValues<tuple_1<*const i8>, MatcherString, back_insert_iterator<vector<MatcherString, allocator<MatcherString>>>>: transform_tuple_values(f: Self, t: *const tuple_1<*const i8>, out: back_insert_iterator<vector<MatcherString, allocator<MatcherString>>>) -> back_insert_iterator<vector<MatcherString, allocator<MatcherString>>> = transform_tuple_values::<string, tuple_1<*const i8>, MatcherString>);
#[cfg(feature = "unittests")]
rt::forward!(CastAndAppendTransform<*const i32> as TransformTupleValues<tuple_1_3, Matcher<*const i32, i32>, back_insert_iterator<VectorI32Matcher>>: transform_tuple_values(f: Self, t: *const tuple_1_3, out: back_insert_iterator<VectorI32Matcher>) -> back_insert_iterator<VectorI32Matcher> = transform_tuple_values::<i32, tuple_1_3, Matcher<*const i32, i32>>);
#[cfg(feature = "unittests")]
rt::forward!(CastAndAppendTransform<*const *mut BasicBlock> as TransformTupleValues<tuple_1_2<*mut BasicBlock>, Matcher<*const *mut BasicBlock, *mut BasicBlock>, back_insert_iterator<VectorBasicBlock>>: transform_tuple_values(f: Self, t: *const tuple_1_2<*mut BasicBlock>, out: back_insert_iterator<VectorBasicBlock>) -> back_insert_iterator<VectorBasicBlock> = transform_tuple_values::<*mut BasicBlock, tuple_1_2<*mut BasicBlock>, Matcher<*const *mut BasicBlock, *mut BasicBlock>>);
#[cfg(feature = "unittests")]
rt::forward!(CastAndAppendTransform<*const *mut Node> as TransformTupleValues<tuple_1_2<*mut Node>, Matcher<*const *mut Node, *mut Node>, back_insert_iterator<VectorNodeMatcher_2>>: transform_tuple_values(f: Self, t: *const tuple_1_2<*mut Node>, out: back_insert_iterator<VectorNodeMatcher_2>) -> back_insert_iterator<VectorNodeMatcher_2> = transform_tuple_values::<*mut Node, tuple_1_2<*mut Node>, Matcher<*const *mut Node, *mut Node>>);

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy>
    TransformTupleValues<
        tuple_6<U, U, U, U, U, U>,
        Matcher<*const T, T>,
        back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    > for CastAndAppendTransform<*const T>
where
    __split_buffer<Matcher<*const T, T>>: rt::Destroy,
    Matcher<*const T, T>: rt::Destroy + NewWithZone<*mut Matcher<*const T, T>, (), false, (), (), false>,
    MatcherCastImpl<*const T, U>: CastImpl<Matcher<*const T, T>, U, true, 0, ()>,
{
    #[inline(always)]
    unsafe fn transform_tuple_values(
        f: Self,
        t: *const tuple_6<U, U, U, U, U, U>,
        out: back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>> {
        transform_tuple_values_5::<T, U>(f, t, out)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy>
    TransformTupleValues<
        tuple_4<U, U, U, U>,
        Matcher<*const T, T>,
        back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    > for CastAndAppendTransform<*const T>
where
    __split_buffer<Matcher<*const T, T>>: rt::Destroy,
    Matcher<*const T, T>: rt::Destroy + NewWithZone<*mut Matcher<*const T, T>, (), false, (), (), false>,
    MatcherCastImpl<*const T, U>: CastImpl<Matcher<*const T, T>, U, true, 0, ()>,
{
    #[inline(always)]
    unsafe fn transform_tuple_values(
        f: Self,
        t: *const tuple_4<U, U, U, U>,
        out: back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>> {
        transform_tuple_values_3::<T, U>(f, t, out)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy>
    TransformTupleValues<
        tuple<U, U, U>,
        Matcher<*const T, T>,
        back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    > for CastAndAppendTransform<*const T>
where
    __split_buffer<Matcher<*const T, T>>: rt::Destroy,
    Matcher<*const T, T>: rt::Destroy + NewWithZone<*mut Matcher<*const T, T>, (), false, (), (), false>,
    MatcherCastImpl<*const T, U>: CastImpl<Matcher<*const T, T>, U, true, 0, ()>,
{
    #[inline(always)]
    unsafe fn transform_tuple_values(
        f: Self,
        t: *const tuple<U, U, U>,
        out: back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>> {
        transform_tuple_values_4::<T, U>(f, t, out)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastAndAppendTransform<*const i32> as TransformTupleValues<TupleI32I32, Matcher<*const i32, i32>, back_insert_iterator<VectorI32Matcher>>: transform_tuple_values(f: Self, t: *const TupleI32I32, out: back_insert_iterator<VectorI32Matcher>) -> back_insert_iterator<VectorI32Matcher> = transform_tuple_values_2::<i32, TupleI32I32>);

#[cfg(feature = "unittests")]
impl<T: Copy>
    TransformTupleValues<
        tuple_2<*mut T, *mut T>,
        Matcher<*const *mut T, *mut T>,
        back_insert_iterator<vector<Matcher<*const *mut T, *mut T>, allocator<Matcher<*const *mut T, *mut T>>>>,
    > for CastAndAppendTransform<*const *mut T>
where
    __split_buffer<Matcher<*const *mut T, *mut T>>: rt::Destroy,
    Matcher<*const *mut T, *mut T>: rt::Destroy
        + NewWithZone<*mut Matcher<*const *mut T, *mut T>, (), false, (), (), false>
        + ConstructWithValue<*mut T>,
{
    #[inline(always)]
    unsafe fn transform_tuple_values(
        f: Self,
        t: *const tuple_2<*mut T, *mut T>,
        out: back_insert_iterator<vector<Matcher<*const *mut T, *mut T>, allocator<Matcher<*const *mut T, *mut T>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const *mut T, *mut T>, allocator<Matcher<*const *mut T, *mut T>>>> {
        transform_tuple_values_2::<*mut T, tuple_2<*mut T, *mut T>>(f, t, out)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastAndAppendTransform<*const *mut Node> as TransformTupleValues<tuple_1_2<*mut rt::c_void>, Matcher<*const *mut Node, *mut Node>, back_insert_iterator<VectorNodeMatcher_2>>: transform_tuple_values(f: Self, t: *const tuple_1_2<*mut rt::c_void>, out: back_insert_iterator<VectorNodeMatcher_2>) -> back_insert_iterator<VectorNodeMatcher_2> = transform_tuple_values_mutrtcvoid);
#[cfg(feature = "unittests")]
rt::forward!(CastAndAppendTransform<*const *mut Node> as TransformTupleValues<TupleNodeNode, Matcher<*const *mut Node, *mut Node>, back_insert_iterator<VectorNodeMatcher_2>>: transform_tuple_values(f: Self, t: *const TupleNodeNode, out: back_insert_iterator<VectorNodeMatcher_2>) -> back_insert_iterator<VectorNodeMatcher_2> = transform_tuple_values_node);

/// Implements _, a matcher that matches any value of any
/// type.  This is a polymorphic matcher, so we need a template type
/// conversion operator to make it appearing as a Matcher<T> for any
/// type T.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnythingMatcher {
    pub _empty: u8,
}

impl AnythingMatcher {
    #[inline]
    pub unsafe fn match_and_explain<T: Copy>(self, p1: T, p2: *mut ostream) -> bool { true }

    #[inline]
    pub unsafe fn describe_to(self, os: *mut ostream) { print_str(os, c"is anything".as_ptr()); }

    #[inline]
    pub unsafe fn describe_negation_to(self, os: *mut ostream) {
        // This is mostly for completeness' sake, as it's not very useful
        // to write not(A<bool>()).  However we cannot completely rule out
        // such a possibility, and it doesn't hurt to be prepared.
        print_str(os, c"never matches".as_ptr());
    }
}

/// Implements the polymorphic IsNull() matcher, which matches any raw or smart
/// pointer that is NULL.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsNullMatcher {
    pub _empty: u8,
}

impl IsNullMatcher {
    #[inline]
    pub unsafe fn describe_to(self, os: *mut ostream) { print_str(os, c"is NULL".as_ptr()); }

    #[inline]
    pub unsafe fn describe_negation_to(self, os: *mut ostream) { print_str(os, c"isn't NULL".as_ptr()); }
}

/// Polymorphic helper functions for narrow and wide string matchers.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn case_insensitive_c_string_equals(lhs: *const i8, rhs: *const i8) -> bool {
    String::case_insensitive_c_string_equals(lhs, rhs)
}

#[cfg(feature = "unittests")]
rt::forward!(StrEqualityMatcher as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(StrEqualityMatcher as NewMove: new_move(other: *mut Self) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(StrEqualityMatcher as gtest_matchers::Destroy: destroy(this: *mut Self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(HasSubstrMatcher as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(HasSubstrMatcher as NewMove: new_move(other: *mut Self) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(HasSubstrMatcher as gtest_matchers::Destroy: destroy(this: *mut Self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(StartsWithMatcher as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(StartsWithMatcher as NewMove: new_move(other: *mut Self) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(StartsWithMatcher as gtest_matchers::Destroy: destroy(this: *mut Self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(EndsWithMatcher as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(EndsWithMatcher as NewMove: new_move(other: *mut Self) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(EndsWithMatcher as gtest_matchers::Destroy: destroy(this: *mut Self) = Self::destroy);

/// VariadicMatcher is used for the variadic implementation of
/// AllOf(m_1, m_2, ...) and AnyOf(m_1, m_2, ...).
/// CombiningMatcher<T> is used to recursively combine the provided matchers
/// (of type Args...).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariadicMatcher<T> {
    pub matchers: T,
}

#[cfg(feature = "unittests")]
pub type VariadicMatcherAllOfMatcherImpl = VariadicMatcher<TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>>;

impl<T: Copy> VariadicMatcher<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy,
    {
        <T as Destroy>::destroy(&raw mut (*this).matchers);
    }

    #[inline]
    pub unsafe fn new<U: Copy>(matchers: U, matchers_2: U) -> Self
    where
        T: NewWithT<U, U>,
    {
        Self { matchers: <T as NewWithT<U, U>>::new(matchers, matchers_2) }
    }

    /// This template type conversion operator allows an
    /// VariadicMatcher<Matcher1, Matcher2...> object to match any type that
    /// all of the provided matchers (Matcher1, Matcher2, ...) can match.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_string_matcher(ret: *mut MatcherString, this: *const Self)
    where
        Self: CreateVariadicMatcher<MatcherString, *const string, 0, (), (), ()>,
    {
        rt::scoped!(vector<MatcherString, allocator<MatcherString>>, values = vector::<MatcherString, allocator<MatcherString>>::new());
        <Self as CreateVariadicMatcher<MatcherString, *const string, 0, (), (), ()>>::create_variadic_matcher(
            this,
            &raw mut values,
            rt::zeroed!(integral_constant<usize>),
        );
        MatcherString::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<AnyOfMatcherImpl<*const string, MatcherString>>())
                    as *mut AnyOfMatcherImpl<*const string, MatcherString>,
                AnyOfMatcherImpl::<*const string, MatcherString>::new(
                    &mut rt::scoped(vector::<MatcherString, allocator<MatcherString>>::new_move(&raw mut values)).0,
                ),
            ) as *const MatcherInterface<*const string>,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn create_variadic_matcher<U: Copy, Args0: Copy, T_2: Copy, V: Copy, W: Copy>(
        this: *const Self,
        values: *mut vector<U, allocator<U>>,
        p2: integral_constant<usize>,
    ) where
        __split_buffer<U>: rt::Destroy,
        U: rt::Destroy + NewWithZone<*mut U, (), false, (), (), false> + v8_maybe::Destroy<(), (), (), 0, 0, 0>,
        *mut U: SafeMatcherCast<*const Args0, T_2, V, 0, W>,
        *const T: GetMatcher<Args0, 0, Args0, Args0> + GetMatcher<Args0, 1, Args0, Args0>,
    {
        {
            rt::temp!(t, U);
            <*mut U as SafeMatcherCast<*const Args0, T_2, V, 0, W>>::safe_matcher_cast(
                t.p(),
                <*const T as GetMatcher<Args0, 0, Args0, Args0>>::get(&raw const (*this).matchers),
            );
            vector::<U, allocator<U>>::push_back_move_6(values, t.live());
        }
        Self::create_variadic_matcher_1::<U, Args0, T_2, V, W>(this, values, rt::zeroed!(integral_constant<usize>));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn create_variadic_matcher_1<U: Copy, Args0: Copy, T_2: Copy, V: Copy, W: Copy>(
        this: *const Self,
        values: *mut vector<U, allocator<U>>,
        p2: integral_constant<usize>,
    ) where
        __split_buffer<U>: rt::Destroy,
        U: rt::Destroy + NewWithZone<*mut U, (), false, (), (), false> + v8_maybe::Destroy<(), (), (), 0, 0, 0>,
        *mut U: SafeMatcherCast<*const Args0, T_2, V, 0, W>,
        *const T: GetMatcher<Args0, 1, Args0, Args0>,
    {
        {
            rt::temp!(t, U);
            <*mut U as SafeMatcherCast<*const Args0, T_2, V, 0, W>>::safe_matcher_cast(
                t.p(),
                <*const T as GetMatcher<Args0, 1, Args0, Args0>>::get(&raw const (*this).matchers),
            );
            vector::<U, allocator<U>>::push_back_move_6(values, t.live());
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn create_variadic_matcher_0<Args0: Copy>(
        this: *const Self,
        values: *mut vector<Matcher<*const Args0, Args0>, allocator<Matcher<*const Args0, Args0>>>,
        p2: integral_constant<usize>,
    ) where
        __split_buffer<Matcher<*const Args0, Args0>>: rt::Destroy,
        Matcher<*const Args0, Args0>:
            rt::Destroy + NewWithZone<*mut Matcher<*const Args0, Args0>, (), false, (), (), false>,
        *const T: Get<Args0, 0, Args0, Args0> + Get<Args0, 1, Args0, Args0>,
        MatcherCastImpl<*const Args0, Args0>: CastImpl<Matcher<*const Args0, Args0>, Args0, true, 0, ()>,
    {
        {
            rt::temp!(t, Matcher<*const Args0, Args0>);
            safe_matcher_cast::<Matcher<*const Args0, Args0>, Args0, Args0, Args0, true, 0, ()>(
                t.p(),
                *<*const T as Get<Args0, 0, Args0, Args0>>::get(&raw const (*this).matchers),
            );
            vector::<Matcher<*const Args0, Args0>, allocator<Matcher<*const Args0, Args0>>>::push_back_move_6(
                values,
                t.live(),
            );
        }
        Self::create_variadic_matcher_1_2::<Args0>(this, values, rt::zeroed!(integral_constant<usize>));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn create_variadic_matcher_1_2<Args0: Copy>(
        this: *const Self,
        values: *mut vector<Matcher<*const Args0, Args0>, allocator<Matcher<*const Args0, Args0>>>,
        p2: integral_constant<usize>,
    ) where
        __split_buffer<Matcher<*const Args0, Args0>>: rt::Destroy,
        Matcher<*const Args0, Args0>:
            rt::Destroy + NewWithZone<*mut Matcher<*const Args0, Args0>, (), false, (), (), false>,
        *const T: Get<Args0, 1, Args0, Args0>,
        MatcherCastImpl<*const Args0, Args0>: CastImpl<Matcher<*const Args0, Args0>, Args0, true, 0, ()>,
    {
        {
            rt::temp!(t, Matcher<*const Args0, Args0>);
            safe_matcher_cast::<Matcher<*const Args0, Args0>, Args0, Args0, Args0, true, 0, ()>(
                t.p(),
                *<*const T as Get<Args0, 1, Args0, Args0>>::get(&raw const (*this).matchers),
            );
            vector::<Matcher<*const Args0, Args0>, allocator<Matcher<*const Args0, Args0>>>::push_back_move_6(
                values,
                t.live(),
            );
        }
    }
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[cfg(feature = "unittests")]
impl VariadicMatcher<TupleStringEndsWithMatcher> {
    #[inline]
    pub unsafe fn create_variadic_matcher_2<T: Copy, const I: usize, const N: usize>(
        this: *const Self,
        values: *mut vector<MatcherString, allocator<MatcherString>>,
        p2: integral_constant<usize>,
    ) where
        *const TupleStringEndsWithMatcher: template_utils::Get<
                *const PolymorphicMatcher<T>,
                I,
                PolymorphicMatcher<EndsWithMatcher>,
                PolymorphicMatcher<HasSubstrMatcher>,
                PolymorphicMatcher<HasSubstrMatcher>,
                PolymorphicMatcher<HasSubstrMatcher>,
                0,
            >,
        Self: CreateVariadicMatcher<MatcherString, *const string, N, (), (), ()>,
        PolymorphicMatcherMonomorphicImpl<T, *const string>: gtest_matchers::New<T>,
    {
        {
            rt::temp!(t, MatcherString);
            safe_matcher_cast::<MatcherString, *const PolymorphicMatcher<T>, string, PolymorphicMatcher<T>, false, 0, ()>(
                t.p(),
                <*const TupleStringEndsWithMatcher as template_utils::Get<
                    *const PolymorphicMatcher<T>,
                    I,
                    PolymorphicMatcher<EndsWithMatcher>,
                    PolymorphicMatcher<HasSubstrMatcher>,
                    PolymorphicMatcher<HasSubstrMatcher>,
                    PolymorphicMatcher<HasSubstrMatcher>,
                    0,
                >>::get(&raw const (*this).matchers),
            );
            vector::<MatcherString, allocator<MatcherString>>::push_back_move_6(values, t.live());
        }
        <Self as CreateVariadicMatcher<MatcherString, *const string, N, (), (), ()>>::create_variadic_matcher(
            this,
            values,
            rt::zeroed!(integral_constant<usize>),
        );
    }
}

pub trait NewWithT<T, U>: Sized {
    unsafe fn new(__t: T, __t_2: U) -> Self;
}

pub trait CreateVariadicMatcher<T, T_2, const I: usize, U, V, W>: Sized {
    unsafe fn create_variadic_matcher(
        this: *const Self,
        values: *mut vector<T, allocator<T>>,
        p2: integral_constant<usize>,
    );
}

#[cfg(feature = "unittests")]
rt::forward!(VariadicMatcher<tuple_2<*mut Node, *mut Node>> as ToNodePtrMatcher: to_node_ptr_matcher(ret: *mut Matcher<*const *mut Node, *mut Node>, this: *const Self) = VariadicMatcher::<tuple_2<*mut Node, *mut Node>>::to_node_ptr_matcher);

pub trait SafeMatcherCast<T, T_2, M, const N: usize, U>: Sized {
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: T);
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy> CreateVariadicMatcher<Matcher<T, U>, T, 0, W, X, Y>
    for VariadicMatcher<V>
where
    __split_buffer<Matcher<T, U>>: rt::Destroy,
    Matcher<T, U>: rt::Destroy + NewWithZone<*mut Matcher<T, U>, (), false, (), (), false>,
    *mut Matcher<T, U>: SafeMatcherCast<*const W, T, X, 0, Y>,
    *const V: GetMatcher<W, 0, W, W> + GetMatcher<W, 1, W, W>,
{
    #[inline(always)]
    unsafe fn create_variadic_matcher(
        this: *const Self,
        values: *mut vector<Matcher<T, U>, allocator<Matcher<T, U>>>,
        p2: integral_constant<usize>,
    ) {
        VariadicMatcher::<V>::create_variadic_matcher::<Matcher<T, U>, W, T, X, Y>(this, values, p2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(VariadicMatcher<TupleStringHasSubstrMatcher> as CreateVariadicMatcher<MatcherString, *const string, 0, (), (), ()>: create_variadic_matcher(this: *const Self, values: *mut vector<MatcherString, allocator<MatcherString>>, p2: integral_constant<usize>) = Self::create_variadic_matcher::<MatcherString, PolymorphicMatcher<HasSubstrMatcher>, *const string, PolymorphicMatcher<HasSubstrMatcher>, ()>);
#[cfg(feature = "unittests")]
rt::forward!(VariadicMatcher<TupleStringEndsWithMatcher> as CreateVariadicMatcher<MatcherString, *const string, 0, (), (), ()>: create_variadic_matcher(this: *const Self, values: *mut vector<MatcherString, allocator<MatcherString>>, p2: integral_constant<usize>) = Self::create_variadic_matcher_2::<EndsWithMatcher, 0, 1>);
#[cfg(feature = "unittests")]
rt::forward!(VariadicMatcher<TupleStringEndsWithMatcher> as CreateVariadicMatcher<MatcherString, *const string, 1, (), (), ()>: create_variadic_matcher(this: *const Self, values: *mut vector<MatcherString, allocator<MatcherString>>, p2: integral_constant<usize>) = Self::create_variadic_matcher_2::<HasSubstrMatcher, 1, 2>);
#[cfg(feature = "unittests")]
rt::forward!(VariadicMatcher<TupleStringEndsWithMatcher> as CreateVariadicMatcher<MatcherString, *const string, 2, (), (), ()>: create_variadic_matcher(this: *const Self, values: *mut vector<MatcherString, allocator<MatcherString>>, p2: integral_constant<usize>) = Self::create_variadic_matcher_2::<HasSubstrMatcher, 2, 3>);
#[cfg(feature = "unittests")]
rt::forward!(VariadicMatcher<TupleStringEndsWithMatcher> as CreateVariadicMatcher<MatcherString, *const string, 3, (), (), ()>: create_variadic_matcher(this: *const Self, values: *mut vector<MatcherString, allocator<MatcherString>>, p2: integral_constant<usize>) = VariadicMatcher::<TupleStringEndsWithMatcher>::create_variadic_matcher_3);

/// Implements the AnyOf(m1, m2) matcher for a particular argument type
/// T.  We do not nest it inside the AnyOfMatcher class template, as
/// that will prevent different instantiations of AnyOfMatcher from
/// sharing the same EitherOfMatcherImpl<T> class.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyOfMatcherImpl<T, U = Matcher<T, TryAbortResult>> {
    pub base: MatcherInterface<T>,
    pub matchers: vector<U, allocator<U>>,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> AnyOfMatcherImpl<*const T, U> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        print_str(os, c"(".as_ptr());
        for i in 0..vector::<U, allocator<U>>::size(&raw const (*this).matchers) {
            if i != 0 {
                print_str(os, c") or (".as_ptr());
            }
            MatcherBase::<*const T, T>::describe_to(
                vector::<U, allocator<U>>::index(&raw const (*this).matchers, i) as *const MatcherBase<*const T, T>,
                os,
            );
        }
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        print_str(os, c"(".as_ptr());
        for i in 0..vector::<U, allocator<U>>::size(&raw const (*this).matchers) {
            if i != 0 {
                print_str(os, c") and (".as_ptr());
            }
            MatcherBase::<*const T, T>::describe_negation_to(
                vector::<U, allocator<U>>::index(&raw const (*this).matchers, i) as *const MatcherBase<*const T, T>,
                os,
            );
        }
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, x: *const T, listener: *mut MatchResultListener) -> bool {
        if !MatchResultListener::is_interested(listener) {
            // Fast path to avoid unnecessary formatting of match explanations.
            for matcher in rt::each(
                vector::<U, allocator<U>>::begin(&raw const (*this).matchers).__i,
                vector::<U, allocator<U>>::end(&raw const (*this).matchers).__i,
            ) {
                if MatcherBase::<*const T, T>::matches(matcher as *const MatcherBase<*const T, T>, x) {
                    return true;
                }
            }
            return false;
        }
        // This method uses matcher's explanation when explaining the result.
        // However, if matcher doesn't provide one, this method uses matcher's
        // description.
        rt::scoped!(string, no_match_result = string::new());
        for matcher in rt::each(
            vector::<U, allocator<U>>::begin(&raw const (*this).matchers).__i,
            vector::<U, allocator<U>>::end(&raw const (*this).matchers).__i,
        ) {
            rt::object!(slistener = StringMatchResultListener::construct());
            // Return explanation for first match.
            if MatcherBase::<*const T, T>::match_and_explain(
                matcher as *const MatcherBase<*const T, T>,
                x,
                slistener as *mut MatchResultListener,
            ) {
                let mut explanation = rt::room!(string);
                StringMatchResultListener::str(&raw mut explanation, slistener);
                let _explanation = rt::guard(&raw mut explanation);
                if !string::empty(&raw const explanation) {
                    MatchResultListener::shl_string(listener, &raw const explanation);
                } else {
                    {
                        rt::temp!(t, string);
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
            let mut explanation = rt::room!(string);
            StringMatchResultListener::str(&raw mut explanation, slistener);
            let _explanation = rt::guard(&raw mut explanation);
            if string::empty(&raw const explanation) {
                {
                    rt::temp!(t, string);
                    Self::describe_negation(t.p(), this, matcher);
                    string::assign_move(&raw mut explanation, t.live());
                }
            }
            if string::empty(&raw const no_match_result) {
                string::assign_str_str_2(&raw mut no_match_result, &raw const explanation);
            } else if !string::empty(&raw const explanation) {
                string::add_assign_2(&raw mut no_match_result, c", and ".as_ptr());
                string::add_assign(&raw mut no_match_result, &raw const explanation);
            }
        }
        MatchResultListener::shl_string(listener, &raw const no_match_result);
        false
    }

    /// Returns matcher description as a string.
    #[inline]
    pub unsafe fn describe(ret: *mut string, this: *const Self, matcher: *const U) {
        rt::object!(listener = StringMatchResultListener::construct());
        MatcherBase::<*const T, T>::describe_to(
            matcher as *const MatcherBase<*const T, T>,
            MatchResultListener::stream(listener as *mut MatchResultListener),
        );
        StringMatchResultListener::str(ret, listener);
    }

    #[inline]
    pub unsafe fn describe_negation(ret: *mut string, this: *const Self, matcher: *const U) {
        rt::object!(listener = StringMatchResultListener::construct());
        MatcherBase::<*const T, T>::describe_negation_to(
            matcher as *const MatcherBase<*const T, T>,
            MatchResultListener::stream(listener as *mut MatchResultListener),
        );
        StringMatchResultListener::str(ret, listener);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyOfMatcherImplVtable<T, U = Matcher<T, TryAbortResult>> {
    pub destroy: unsafe fn(*mut AnyOfMatcherImpl<T, U>),
    pub delete: unsafe fn(*mut AnyOfMatcherImpl<T, U>),
    pub describe_to: unsafe fn(*const AnyOfMatcherImpl<T, U>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const AnyOfMatcherImpl<T, U>, *mut ostream),
    pub match_and_explain: unsafe fn(*const AnyOfMatcherImpl<T, U>, T, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> DescribeTo<()> for AnyOfMatcherImpl<*const T, U> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        AnyOfMatcherImpl::<*const T, U>::describe_to(this, os)
    }
}

/// For implementing ASSERT_THAT() and EXPECT_THAT().  The template
/// argument M must be a type that can be converted to a matcher.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PredicateFormatterFromMatcher<M> {
    pub matcher: M,
}

impl<M: Copy> PredicateFormatterFromMatcher<M> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        M: v8_maybe::Destroy<(), (), (), 0, 0, 0>,
    {
        <M as v8_maybe::Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).matcher);
    }

    #[inline]
    pub unsafe fn new(m: M) -> Self { Self { matcher: m } }

    #[inline]
    pub unsafe fn new_2(m: *mut M) -> Self
    where
        M: NewWithZone<*mut M, (), false, (), (), false>,
    {
        Self { matcher: <M as NewWithZone<*mut M, (), false, (), (), false>>::new(m) }
    }

    /// This template () operator allows a PredicateFormatterFromMatcher
    /// object to act as a predicate-formatter suitable for using with
    /// Google Test's EXPECT_PRED_FORMAT1() macro.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_2<T: Copy, const N: bool>(
        ret: *mut AssertionResult,
        this: *const Self,
        value_text: *const i8,
        x: *const T,
    ) where
        Matcher<*const T, T>: rt::Destroy,
        MatcherCastImpl<*const T, M>: CastImpl<Matcher<*const T, T>, M, N, 0, ()>,
        *const T: MatchPrintAndExplain<T>,
    {
        // We convert matcher to a Matcher<const T&> *now* instead of
        // when the PredicateFormatterFromMatcher object was constructed,
        // as matcher may be polymorphic (e.g. NotNull()) and we won't
        // know which type to instantiate it to until we actually see the
        // type of x here.
        //
        // We write SafeMatcherCast<const T&>(matcher) instead of
        // Matcher<const T&>(matcher), as the latter won't compile when
        // matcher has type Matcher<T> (e.g. An<int>()).
        // We don't write matcher_cast<const T&> either, as that allows
        // potentially unsafe downcasting of the matcher argument.
        let mut matcher = rt::room::<Matcher<*const T, T>>();
        safe_matcher_cast::<Matcher<*const T, T>, M, T, M, N, 0, ()>(&raw mut matcher, (*this).matcher);
        let _matcher = rt::guard(&raw mut matcher);
        // The expected path here is that the matcher should match (i.e. that most
        // tests pass) so optimize for this case.
        if MatcherBase::<*const T, T>::matches(&raw const matcher.base, x) {
            assertion_success(ret);
            return;
        }
        rt::object!(ss = stringstream::construct());
        print_str(
            print_str(
                print_str(
                    print_str(
                        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c"Value of: ".as_ptr(),
                    ),
                    value_text,
                ),
                c"\n".as_ptr(),
            ),
            c"Expected: ".as_ptr(),
        );
        MatcherBase::<*const T, T>::describe_to(
            &raw const matcher.base,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // Rerun the matcher to "PrintAndExplain" the failure.
        rt::object!(listener = StringMatchResultListener::construct());
        if <*const T as MatchPrintAndExplain<T>>::match_print_and_explain(
            x,
            &raw const matcher,
            listener as *mut MatchResultListener,
        ) {
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\n  The matcher failed on the initial attempt; but passed when rerun to generate the explanation."
                    .as_ptr(),
            );
        }
        {
            rt::temp!(t, string);
            print_string(
                print_str(
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"\n  Actual: ".as_ptr(),
                ),
                {
                    StringMatchResultListener::str(t.p(), listener);
                    t.live()
                },
            );
        }
        {
            rt::temp!(t, AssertionResult);
            rt::temp!(t_2, string);
            assertion_failure(t.p());
            AssertionResult::construct_copy(
                ret,
                AssertionResult::shl::<string>(t.live(), {
                    stringstream::str(t_2.p(), ss);
                    t_2.live()
                }),
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_string<const N: bool>(
        ret: *mut AssertionResult,
        this: *const Self,
        value_text: *const i8,
        x: *const string,
    ) where
        MatcherCastImpl<*const string, M>: CastImpl<MatcherString, *const M, N, 0, ()>,
    {
        // We convert matcher to a Matcher<const T&> *now* instead of
        // when the PredicateFormatterFromMatcher object was constructed,
        // as matcher may be polymorphic (e.g. NotNull()) and we won't
        // know which type to instantiate it to until we actually see the
        // type of x here.
        //
        // We write SafeMatcherCast<const T&>(matcher) instead of
        // Matcher<const T&>(matcher), as the latter won't compile when
        // matcher has type Matcher<T> (e.g. An<int>()).
        // We don't write matcher_cast<const T&> either, as that allows
        // potentially unsafe downcasting of the matcher argument.
        let mut matcher = rt::room!(MatcherString);
        safe_matcher_cast::<MatcherString, *const M, string, M, N, 0, ()>(&raw mut matcher, &raw const (*this).matcher);
        let _matcher = rt::guard(&raw mut matcher);
        // The expected path here is that the matcher should match (i.e. that most
        // tests pass) so optimize for this case.
        if MatcherBase::<*const string, string>::matches(&raw const matcher.base, x) {
            assertion_success(ret);
            return;
        }
        rt::object!(ss = stringstream::construct());
        print_str(
            print_str(
                print_str(
                    print_str(
                        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c"Value of: ".as_ptr(),
                    ),
                    value_text,
                ),
                c"\n".as_ptr(),
            ),
            c"Expected: ".as_ptr(),
        );
        MatcherBase::<*const string, string>::describe_to(
            &raw const matcher.base,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // Rerun the matcher to "PrintAndExplain" the failure.
        rt::object!(listener = StringMatchResultListener::construct());
        if match_print_and_explain_string(x, &raw const matcher, listener as *mut MatchResultListener) {
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\n  The matcher failed on the initial attempt; but passed when rerun to generate the explanation."
                    .as_ptr(),
            );
        }
        {
            rt::temp!(t, string);
            print_string(
                print_str(
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"\n  Actual: ".as_ptr(),
                ),
                {
                    StringMatchResultListener::str(t.p(), listener);
                    t.live()
                },
            );
        }
        {
            rt::temp!(t, AssertionResult);
            rt::temp!(t_2, string);
            assertion_failure(t.p());
            AssertionResult::construct_copy(
                ret,
                AssertionResult::shl::<string>(t.live(), {
                    stringstream::str(t_2.p(), ss);
                    t_2.live()
                }),
            );
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call<T: Copy, U: Copy, const N: usize, V: Copy>(
        ret: *mut AssertionResult,
        this: *const Self,
        value_text: *const i8,
        x: *const T,
    ) where
        Matcher<*const T, T>: rt::Destroy,
        *mut Matcher<*const T, T>: SafeMatcherCast<*const M, *const T, U, N, V>,
        *const T: MatchPrintAndExplain<T>,
    {
        // We convert matcher to a Matcher<const T&> *now* instead of
        // when the PredicateFormatterFromMatcher object was constructed,
        // as matcher may be polymorphic (e.g. NotNull()) and we won't
        // know which type to instantiate it to until we actually see the
        // type of x here.
        //
        // We write SafeMatcherCast<const T&>(matcher) instead of
        // Matcher<const T&>(matcher), as the latter won't compile when
        // matcher has type Matcher<T> (e.g. An<int>()).
        // We don't write matcher_cast<const T&> either, as that allows
        // potentially unsafe downcasting of the matcher argument.
        let mut matcher = rt::room::<Matcher<*const T, T>>();
        <*mut Matcher<*const T, T> as SafeMatcherCast<*const M, *const T, U, N, V>>::safe_matcher_cast(
            &raw mut matcher,
            &raw const (*this).matcher,
        );
        let _matcher = rt::guard(&raw mut matcher);
        // The expected path here is that the matcher should match (i.e. that most
        // tests pass) so optimize for this case.
        if MatcherBase::<*const T, T>::matches(&raw const matcher.base, x) {
            assertion_success(ret);
            return;
        }
        rt::object!(ss = stringstream::construct());
        print_str(
            print_str(
                print_str(
                    print_str(
                        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        c"Value of: ".as_ptr(),
                    ),
                    value_text,
                ),
                c"\n".as_ptr(),
            ),
            c"Expected: ".as_ptr(),
        );
        MatcherBase::<*const T, T>::describe_to(
            &raw const matcher.base,
            (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
        );
        // Rerun the matcher to "PrintAndExplain" the failure.
        rt::object!(listener = StringMatchResultListener::construct());
        if <*const T as MatchPrintAndExplain<T>>::match_print_and_explain(
            x,
            &raw const matcher,
            listener as *mut MatchResultListener,
        ) {
            print_str(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                c"\n  The matcher failed on the initial attempt; but passed when rerun to generate the explanation."
                    .as_ptr(),
            );
        }
        {
            rt::temp!(t, string);
            print_string(
                print_str(
                    (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                    c"\n  Actual: ".as_ptr(),
                ),
                {
                    StringMatchResultListener::str(t.p(), listener);
                    t.live()
                },
            );
        }
        {
            rt::temp!(t, AssertionResult);
            rt::temp!(t_2, string);
            assertion_failure(t.p());
            AssertionResult::construct_copy(
                ret,
                AssertionResult::shl::<string>(t.live(), {
                    stringstream::str(t_2.p(), ss);
                    t_2.live()
                }),
            );
        }
    }
}

pub type PredicateFormatterFromMatcherI32 = PredicateFormatterFromMatcher<ElementsAreMatcher<tuple<i32, i32, i32>>>;

#[cfg(feature = "unittests")]
pub type PredicateFormatterFromMatcherNodeElementsAreMatcher =
    PredicateFormatterFromMatcher<ElementsAreMatcher<tuple<*mut Node, *mut Node, *mut Node>>>;

#[cfg(feature = "unittests")]
pub type PredicateFormatterFromMatcherNodeUnorderedElementsAreMatcher =
    PredicateFormatterFromMatcher<UnorderedElementsAreMatcher<tuple<*mut Node, *mut Node, *mut Node>>>;

#[cfg(feature = "unittests")]
pub trait MatchPrintAndExplain<Value>: Sized {
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<Self, Value>,
        listener: *mut MatchResultListener,
    ) -> bool;
}

/// A helper function for converting a matcher to a predicate-formatter
/// without the user needing to explicitly write the type.  This is
/// used for implementing ASSERT_THAT() and EXPECT_THAT().
/// Implementation detail: 'matcher' is received by-value to force decaying.
#[inline]
pub unsafe fn make_predicate_formatter_from_matcher_2<M: Copy>(matcher: M) -> PredicateFormatterFromMatcher<M> {
    PredicateFormatterFromMatcher::<M>::new(matcher)
}

#[inline]
pub unsafe fn make_predicate_formatter_from_matcher<M: Copy>(
    ret: *mut PredicateFormatterFromMatcher<M>,
    matcher: *mut M,
) where
    M: rt::Destroy + NewWithZone<*mut M, (), false, (), (), false>,
{
    *ret = {
        PredicateFormatterFromMatcher::<M>::new_2(
            &mut rt::scoped(<M as NewWithZone<*mut M, (), false, (), (), false>>::new(matcher)).0,
        )
    };
}

/// Implements floating point equality matcher as a Matcher<T>.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatingEqMatcherImpl<T> {
    pub base: MatcherInterface<T>,
    pub expected: f64,
    pub nan_eq_nan: bool,
    /// max_abs_error will be used for value comparison when >= 0.
    pub max_abs_error: f64,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
impl<T: Copy> FloatingEqMatcherImpl<T> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        // os->precision() returns the previously set precision, which we
        // store to restore the ostream to its original configuration
        // after outputting.
        let old_precision =
            ios_base::precision_with_prec(rt::virtual_base::<ostream, ios_base>(os, -3), (15i32 + 2) as isize);
        if Double::new((*this).expected).is_nan() {
            if (*this).nan_eq_nan {
                print_str(os, c"is NaN".as_ptr());
            } else {
                print_str(os, c"never matches".as_ptr());
            }
        } else {
            ostream::shl_f64(print_str(os, c"is approximately ".as_ptr()), (*this).expected);
            if Self::has_max_abs_error(this) {
                print_str(
                    ostream::shl_f64(print_str(os, c" (absolute error <= ".as_ptr()), (*this).max_abs_error),
                    c")".as_ptr(),
                );
            }
        }
        ios_base::precision_with_prec(rt::virtual_base::<ostream, ios_base>(os, -3), old_precision);
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        // As before, get original precision.
        let old_precision =
            ios_base::precision_with_prec(rt::virtual_base::<ostream, ios_base>(os, -3), (15i32 + 2) as isize);
        if Double::new((*this).expected).is_nan() {
            if (*this).nan_eq_nan {
                print_str(os, c"isn't NaN".as_ptr());
            } else {
                print_str(os, c"is anything".as_ptr());
            }
        } else {
            ostream::shl_f64(print_str(os, c"isn't approximately ".as_ptr()), (*this).expected);
            if Self::has_max_abs_error(this) {
                print_str(
                    ostream::shl_f64(print_str(os, c" (absolute error > ".as_ptr()), (*this).max_abs_error),
                    c")".as_ptr(),
                );
            }
        }
        // Restore original precision.
        ios_base::precision_with_prec(rt::virtual_base::<ostream, ios_base>(os, -3), old_precision);
    }

    #[inline]
    pub unsafe fn has_max_abs_error(this: *const Self) -> bool { (*this).max_abs_error >= 0.0 }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatingEqMatcherImplVtable<T> {
    pub destroy: unsafe fn(*mut FloatingEqMatcherImpl<T>),
    pub delete: unsafe fn(*mut FloatingEqMatcherImpl<T>),
    pub describe_to: unsafe fn(*const FloatingEqMatcherImpl<T>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const FloatingEqMatcherImpl<T>, *mut ostream),
    pub match_and_explain: unsafe fn(*const FloatingEqMatcherImpl<T>, T, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
impl<T: Copy> DescribeTo<()> for FloatingEqMatcherImpl<T> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut ostream) { FloatingEqMatcherImpl::<T>::describe_to(this, os) }
}

#[cfg(feature = "unittests")]
rt::forward!(FieldMatcher as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(FieldMatcher as gtest_matchers::Destroy: destroy(this: *mut Self) = Self::destroy);

/// Holds the logic common to ContainsMatcherImpl and EachMatcherImpl.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuantifierMatcherImpl<Container> {
    pub base: MatcherInterface<Container>,
    pub inner_matcher: Matcher<*const *mut Node, *mut Node>,
    pub _of: std::marker::PhantomData<Container>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuantifierMatcherImplVtable<Container> {
    pub destroy: unsafe fn(*mut QuantifierMatcherImpl<Container>),
    pub delete: unsafe fn(*mut QuantifierMatcherImpl<Container>),
    pub describe_to: unsafe fn(*const QuantifierMatcherImpl<Container>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const QuantifierMatcherImpl<Container>, *mut ostream),
    pub match_and_explain:
        unsafe fn(*const QuantifierMatcherImpl<Container>, Container, *mut MatchResultListener) -> bool,
}

/// Implements Contains(element_matcher) for the given argument type Container.
/// Symmetric to EachMatcherImpl.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainsMatcherImpl<Container> {
    pub base: QuantifierMatcherImpl<Container>,
    pub _of: std::marker::PhantomData<Container>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainsMatcherImplVtable<Container> {
    pub destroy: unsafe fn(*mut ContainsMatcherImpl<Container>),
    pub delete: unsafe fn(*mut ContainsMatcherImpl<Container>),
    pub describe_to: unsafe fn(*const ContainsMatcherImpl<Container>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const ContainsMatcherImpl<Container>, *mut ostream),
    pub match_and_explain:
        unsafe fn(*const ContainsMatcherImpl<Container>, Container, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
rt::forward!(ContainsMatcherImpl<*const NodeVector> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = ContainsMatcherImpl::<*const NodeVector>::describe_to);
#[cfg(feature = "unittests")]
rt::forward!(ContainsMatcher as ToNodeUsesMatcher<ContainsMatcher, 0>: to_node_uses_matcher(ret: *mut Matcher<*const NodeUses, NodeUses>, this: Self) = Self::to_node_uses_matcher);

/// Implements elements_are() and elements_are_array().
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsAreMatcherImpl<Container, T = Matcher<*const i32, i32>> {
    pub base: MatcherInterface<Container>,
    pub matchers: vector<T, allocator<T>>,
    pub _of: std::marker::PhantomData<Container>,
}

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImplString = ElementsAreMatcherImpl<*const vector<string, allocator<string>>, MatcherString>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImplU8 = ElementsAreMatcherImpl<*const vector<u8, allocator<u8>>, Matcher<*const u8, u8>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImplU16 =
    ElementsAreMatcherImpl<*const vector<u16, allocator<u16>>, Matcher<*const u16, u16>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImplU32 = ElementsAreMatcherImpl<*const [u32; 4], Matcher<*const u32, u32>>;

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ElementsAreMatcherImpl<*const T, U> {
    /// Describes what this matcher does.
    #[inline]
    pub unsafe fn describe_to<V: Copy>(this: *const Self, os: *mut ostream) {
        if Self::count(this) == 0 {
            print_str(os, c"is empty".as_ptr());
        } else if Self::count(this) == 1 {
            print_str(os, c"has 1 element that ".as_ptr());
            MatcherBase::<*const V, V>::describe_to(
                vector::<U, allocator<U>>::index(&raw const (*this).matchers, 0) as *const MatcherBase<*const V, V>,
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
                print_str(ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
                MatcherBase::<*const V, V>::describe_to(
                    vector::<U, allocator<U>>::index(&raw const (*this).matchers, i) as *const MatcherBase<*const V, V>,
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
    pub unsafe fn describe_negation_to<V: Copy>(this: *const Self, os: *mut ostream) {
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
            print_str(ostream::shl_usize(print_str(os, c"element #".as_ptr()), i), c" ".as_ptr());
            MatcherBase::<*const V, V>::describe_negation_to(
                vector::<U, allocator<U>>::index(&raw const (*this).matchers, i) as *const MatcherBase<*const V, V>,
                os,
            );
            if i.wrapping_add(1) < Self::count(this) {
                print_str(os, c", or\n".as_ptr());
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn elements(ret: *mut Message, count: usize) {
        *ret = {
            rt::temp!(t, Message);
            Message::construct(t.p());
            Message::new_copy(Message::shl_i8_const(
                Message::shl::<usize>(t.live(), count),
                if count == 1 { c" element".as_ptr() } else { c" elements".as_ptr() },
            ))
        };
    }

    #[inline]
    pub unsafe fn count(this: *const Self) -> usize { vector::<U, allocator<U>>::size(&raw const (*this).matchers) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> ElementsAreMatcherImpl<*const vector<T, allocator<T>>, Matcher<*const T, T>> {
    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const vector<T, allocator<T>>,
        listener: *mut MatchResultListener,
    ) -> bool
    where
        ostream: Shl<T>,
    {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(Self::count(this)));
        let stl_container = container;
        let mut it = vector::<T, allocator<T>>::begin(stl_container);
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while !eq_wrap_iter_wrap_iter::<T>(it, vector::<T, allocator<T>>::end(stl_container))
            && exam_pos != Self::count(this)
        {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::<*const T, T>::match_and_explain(
                    vector::<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>::index(
                        &raw const (*this).matchers,
                        exam_pos,
                    ) as *const MatcherBase<*const T, T>,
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
                match_ = MatcherBase::<*const T, T>::matches(
                    vector::<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>::index(
                        &raw const (*this).matchers,
                        exam_pos,
                    ) as *const MatcherBase<*const T, T>,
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
            __wrap_iter::<*const T>::inc(&raw mut it);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while !eq_wrap_iter_wrap_iter::<T>(it, vector::<T, allocator<T>>::end(stl_container)) {
            actual_count = actual_count.wrapping_add(1);
            __wrap_iter::<*const T>::inc(&raw mut it);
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
                let mut unmatched_it = vector::<T, allocator<T>>::begin(stl_container);
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    __wrap_iter::<*const T>::inc(&raw mut unmatched_it);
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
                                print_to_string_2::<T>(t.p(), unmatched_it.deref());
                                t.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::<*const T, T>::describe_negation_to(
                    vector::<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>::index(
                        &raw const (*this).matchers,
                        exam_pos,
                    ) as *const MatcherBase<*const T, T>,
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

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ElementsAreMatcherImpl<*const T, Matcher<*const *mut U, *mut U>> {
    #[inline]
    pub unsafe fn match_and_explain_2(
        this: *const Self,
        container: *const T,
        listener: *mut MatchResultListener,
    ) -> bool
    where
        T: Begin<*const T, *const *mut U> + End<*const T, *const *mut U>,
    {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(Self::count(this)));
        let stl_container = container;
        let mut it = <T as Begin<*const T, *const *mut U>>::begin(stl_container);
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while it != <T as End<*const T, *const *mut U>>::end(stl_container) && exam_pos != Self::count(this) {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::<*const *mut U, *mut U>::match_and_explain(
                    vector::<Matcher<*const *mut U, *mut U>, allocator<Matcher<*const *mut U, *mut U>>>::index(
                        &raw const (*this).matchers,
                        exam_pos,
                    ) as *const MatcherBase<*const *mut U, *mut U>,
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
                match_ = MatcherBase::<*const *mut U, *mut U>::matches(
                    vector::<Matcher<*const *mut U, *mut U>, allocator<Matcher<*const *mut U, *mut U>>>::index(
                        &raw const (*this).matchers,
                        exam_pos,
                    ) as *const MatcherBase<*const *mut U, *mut U>,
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
        while it != <T as End<*const T, *const *mut U>>::end(stl_container) {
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
                let mut unmatched_it = <T as Begin<*const T, *const *mut U>>::begin(stl_container);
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
                                print_to_string_ptr::<*mut U, U>(t.p(), unmatched_it);
                                t.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::<*const *mut U, *mut U>::describe_negation_to(
                    vector::<Matcher<*const *mut U, *mut U>, allocator<Matcher<*const *mut U, *mut U>>>::index(
                        &raw const (*this).matchers,
                        exam_pos,
                    ) as *const MatcherBase<*const *mut U, *mut U>,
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

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsAreMatcherImplVtable<Container, T = Matcher<*const i32, i32>> {
    pub destroy: unsafe fn(*mut ElementsAreMatcherImpl<Container, T>),
    pub delete: unsafe fn(*mut ElementsAreMatcherImpl<Container, T>),
    pub describe_to: unsafe fn(*const ElementsAreMatcherImpl<Container, T>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const ElementsAreMatcherImpl<Container, T>, *mut ostream),
    pub match_and_explain:
        unsafe fn(*const ElementsAreMatcherImpl<Container, T>, Container, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImplVtableString =
    ElementsAreMatcherImplVtable<*const vector<string, allocator<string>>, MatcherString>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImplVtableU8 =
    ElementsAreMatcherImplVtable<*const vector<u8, allocator<u8>>, Matcher<*const u8, u8>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImplVtableU16 =
    ElementsAreMatcherImplVtable<*const vector<u16, allocator<u16>>, Matcher<*const u16, u16>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImplVtableU32 = ElementsAreMatcherImplVtable<*const [u32; 4], Matcher<*const u32, u32>>;

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> DescribeTo<V> for ElementsAreMatcherImpl<*const T, U> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        ElementsAreMatcherImpl::<*const T, U>::describe_to::<V>(this, os)
    }
}

/// Connectivity matrix of (elements X matchers), in element-major order.
/// Initially, there are no edges.
/// Use next_graph() to iterate over all possible edge configurations.
/// Use randomize() to generate a random edge configuration.
#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchMatrix {
    pub num_elements: usize,
    pub num_matchers: usize,
    /// Each element is a char interpreted as bool. They are stored as a
    /// flattened array in lhs-major order, use 'SpaceIndex()' to translate
    /// a (ilhs, irhs) matrix coordinate into an offset.
    pub matched: vector<i8, allocator<i8>>,
}

#[cfg(feature = "testing")]
impl MatchMatrix {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::<i8, allocator<i8>>::destroy(&raw mut (*this).matched); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(num_elements: usize, num_matchers: usize) -> Self {
        let mut this = Self { num_elements, num_matchers, matched: rt::room!(vector<i8, allocator<i8>>) };
        this.matched =
            vector::<i8, allocator<i8>>::with_n_and_x_2(this.num_elements.wrapping_mul(this.num_matchers), &0);
        this
    }

    #[inline]
    pub unsafe fn lhs_size(this: *const Self) -> usize { (*this).num_elements }

    #[inline]
    pub unsafe fn rhs_size(this: *const Self) -> usize { (*this).num_matchers }

    #[inline]
    pub unsafe fn has_edge(this: *const Self, ilhs: usize, irhs: usize) -> bool {
        *vector::<i8, allocator<i8>>::index(&raw const (*this).matched, Self::space_index(this, ilhs, irhs)) == 1
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn set_edge(this: *mut Self, ilhs: usize, irhs: usize, b: bool) {
        *vector::<i8, allocator<i8>>::index_mut(&raw mut (*this).matched, Self::space_index(this, ilhs, irhs)) =
            if b { 1i32 } else { 0i32 } as i8;
    }

    #[inline]
    pub unsafe fn space_index(this: *const Self, ilhs: usize, irhs: usize) -> usize {
        ilhs.wrapping_mul((*this).num_matchers).wrapping_add(irhs)
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for MatchMatrix {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatchMatrix) { MatchMatrix::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedMatcherRequire {
    pub _empty: u8,
}

pub type UnorderedMatcherRequireFlags = u32;
impl UnorderedMatcherRequire {
    pub const SUPERSET: UnorderedMatcherRequireFlags = 1 << 0;
    pub const SUBSET: UnorderedMatcherRequireFlags = 1 << 1;
    pub const EXACT_MATCH: UnorderedMatcherRequireFlags = Self::SUPERSET | Self::SUBSET;
}

/// Untyped base class for implementing unordered_elements_are.  By
/// putting logic that's not specific to the element type here, we
/// reduce binary bloat and increase compilation speed.
#[cfg(feature = "testing")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedElementsAreMatcherImplBase {
    pub match_flags: UnorderedMatcherRequireFlags,
    pub matcher_describers: vector<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>>,
}

#[cfg(feature = "testing")]
impl UnorderedElementsAreMatcherImplBase {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>>::destroy(
            &raw mut (*this).matcher_describers,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(matcher_flags: UnorderedMatcherRequireFlags) -> Self {
        Self {
            match_flags: matcher_flags,
            matcher_describers:
                vector::<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>>::new(),
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn matcher_describers(
        this: *mut Self,
    ) -> *mut vector<*const MatcherDescriberInterface, allocator<*const MatcherDescriberInterface>> {
        &raw mut (*this).matcher_describers
    }

    #[inline]
    pub unsafe fn elements(ret: *mut Message, n: usize) {
        *ret = {
            rt::temp!(t, Message);
            Message::construct(t.p());
            Message::new_copy(Message::shl_i8_const(
                Message::shl_i8_array::<9>(Message::shl::<usize>(t.live(), n), rt::literal(b" element\0")),
                if n == 1 { rt::EMPTY.as_ptr() } else { c"s".as_ptr() },
            ))
        };
    }

    #[inline]
    pub unsafe fn match_flags(this: *const Self) -> UnorderedMatcherRequireFlags { (*this).match_flags }
}

/// Implements unordered_elements_are, unordered_elements_are_array, is_subset_of, and
/// IsSupersetOf.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedElementsAreMatcherImpl<Container, T = pair<UseCounterFeature, i32>> {
    pub base_matcher_interface: MatcherInterface<Container>,
    pub base_unordered_elements_are_matcher_impl_base: UnorderedElementsAreMatcherImplBase,
    pub matchers: vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>,
    pub _of: std::marker::PhantomData<Container>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedElementsAreMatcherImplVtable<Container, T = pair<UseCounterFeature, i32>> {
    pub destroy: unsafe fn(*mut UnorderedElementsAreMatcherImpl<Container, T>),
    pub delete: unsafe fn(*mut UnorderedElementsAreMatcherImpl<Container, T>),
    pub describe_to: unsafe fn(*const UnorderedElementsAreMatcherImpl<Container, T>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const UnorderedElementsAreMatcherImpl<Container, T>, *mut ostream),
    pub match_and_explain:
        unsafe fn(*const UnorderedElementsAreMatcherImpl<Container, T>, Container, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
rt::forward!(UnorderedElementsAreMatcherImpl<*const MapI32UseCounterFeature> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = <UnorderedElementsAreMatcherImpl<*const MapI32UseCounterFeature>>::describe_to);

/// Functor for use in TransformTuple.
/// Performs matcher_cast<Target> on an input argument of any type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastAndAppendTransform<Target> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Target>,
}

impl<T: Copy> CastAndAppendTransform<*const T> {
    #[inline]
    pub unsafe fn call<U: Copy, V: Copy, Arg: Copy>(ret: *mut U, this: Self, a: V)
    where
        MatcherCastImpl<*const T, Arg>: CastImpl<U, V, true, 0, ()>,
    {
        matcher_cast::<U, V, MatcherCastImpl<*const T, Arg>, true, 0, ()>(ret, a);
    }
}

/// Implements unordered_elements_are.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedElementsAreMatcher<MatcherTuple> {
    pub matchers: MatcherTuple,
}

impl<MatcherTuple: Copy> UnorderedElementsAreMatcher<MatcherTuple> {
    #[inline]
    pub unsafe fn new(args: MatcherTuple) -> Self { Self { matchers: args } }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_node_uses_matcher<const N: usize>(ret: *mut Matcher<*const NodeUses, NodeUses>, this: *const Self)
    where
        CastAndAppendTransform<*const *mut Node>: TransformTupleValues<
                MatcherTuple,
                Matcher<*const *mut Node, *mut Node>,
                back_insert_iterator<VectorNodeMatcher_2>,
            >,
    {
        rt::scoped!(VectorNodeMatcher_2, matchers = VectorNodeMatcher_2::new());
        VectorNodeMatcher_2::reserve_2(&raw mut matchers, N);
        <CastAndAppendTransform<*const *mut Node> as TransformTupleValues<
            MatcherTuple,
            Matcher<*const *mut Node, *mut Node>,
            back_insert_iterator<VectorNodeMatcher_2>,
        >>::transform_tuple_values(
            rt::zeroed!(CastAndAppendTransform<*const *mut Node>),
            &raw const (*this).matchers,
            back_inserter::<VectorNodeMatcher_2>(&raw mut matchers),
        );
        let p = rt::operator_new(size_of::<UnorderedElementsAreMatcherImpl<*const NodeUses, *mut Node>>())
            as *mut UnorderedElementsAreMatcherImpl<*const NodeUses, *mut Node>;
        UnorderedElementsAreMatcherImpl::<*const NodeUses, *mut Node>::construct(
            p,
            UnorderedMatcherRequire::EXACT_MATCH,
            VectorNodeMatcher_2::begin_mut(&raw mut matchers),
            VectorNodeMatcher_2::end_mut(&raw mut matchers),
        );
        Matcher::<*const NodeUses, NodeUses>::construct_from_node_uses(
            ret,
            p as *const MatcherInterface<*const NodeUses>,
        );
    }
}

pub trait TransformTupleValues<Tuple, T, OutIter>: Sized {
    unsafe fn transform_tuple_values(f: Self, t: *const Tuple, out: OutIter) -> OutIter;
}

#[cfg(feature = "unittests")]
impl<MatcherTuple: Copy, const N: usize> ToNodeUsesMatcher<*const UnorderedElementsAreMatcher<MatcherTuple>, N>
    for UnorderedElementsAreMatcher<MatcherTuple>
where
    CastAndAppendTransform<*const *mut Node>: TransformTupleValues<
            MatcherTuple,
            Matcher<*const *mut Node, *mut Node>,
            back_insert_iterator<VectorNodeMatcher_2>,
        >,
{
    #[inline(always)]
    unsafe fn to_node_uses_matcher(ret: *mut Matcher<*const NodeUses, NodeUses>, this: *const Self) {
        UnorderedElementsAreMatcher::<MatcherTuple>::to_node_uses_matcher::<N>(ret, this)
    }
}

/// Implements elements_are.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsAreMatcher<MatcherTuple> {
    pub matchers: MatcherTuple,
}

pub type ElementsAreMatcherI32 = ElementsAreMatcher<tuple_4<i32, i32, i32, i32>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherNode = ElementsAreMatcher<tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>>;

impl<MatcherTuple: Copy> ElementsAreMatcher<MatcherTuple> {
    #[inline]
    pub unsafe fn new(args: MatcherTuple) -> Self { Self { matchers: args } }

    #[inline]
    pub unsafe fn new_2(args: *const MatcherTuple) -> Self { Self { matchers: *args } }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_i32_vector_matcher<const N: usize>(ret: *mut MatcherI32Vector, this: *const Self)
    where
        CastAndAppendTransform<*const i32>:
            TransformTupleValues<MatcherTuple, Matcher<*const i32, i32>, back_insert_iterator<VectorI32Matcher>>,
    {
        rt::scoped!(VectorI32Matcher, matchers = VectorI32Matcher::new());
        VectorI32Matcher::reserve_2(&raw mut matchers, N);
        <CastAndAppendTransform<*const i32> as TransformTupleValues<
            MatcherTuple,
            Matcher<*const i32, i32>,
            back_insert_iterator<VectorI32Matcher>,
        >>::transform_tuple_values(
            rt::zeroed!(CastAndAppendTransform<*const i32>),
            &raw const (*this).matchers,
            back_inserter::<VectorI32Matcher>(&raw mut matchers),
        );
        MatcherI32Vector::construct_from_i32_vector(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImpl<*const vector<i32, allocator<i32>>>>())
                    as *mut ElementsAreMatcherImpl<*const vector<i32, allocator<i32>>>,
                <ElementsAreMatcherImpl<*const vector<i32, allocator<i32>>>>::new_i32_vector(
                    VectorI32Matcher::begin_mut(&raw mut matchers),
                    VectorI32Matcher::end_mut(&raw mut matchers),
                ),
            ) as *const MatcherInterface<*const vector<i32, allocator<i32>>>,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_u8_vector_matcher<const N: usize>(ret: *mut MatcherU8, this: *const Self)
    where
        CastAndAppendTransform<*const u8>:
            TransformTupleValues<MatcherTuple, Matcher<*const u8, u8>, back_insert_iterator<VectorU8Matcher>>,
    {
        rt::scoped!(VectorU8Matcher, matchers = VectorU8Matcher::new());
        VectorU8Matcher::reserve_2(&raw mut matchers, N);
        <CastAndAppendTransform<*const u8> as TransformTupleValues<
            MatcherTuple,
            Matcher<*const u8, u8>,
            back_insert_iterator<VectorU8Matcher>,
        >>::transform_tuple_values(
            rt::zeroed!(CastAndAppendTransform<*const u8>),
            &raw const (*this).matchers,
            back_inserter::<VectorU8Matcher>(&raw mut matchers),
        );
        MatcherU8::construct_from_u8(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImplU8>()) as *mut ElementsAreMatcherImplU8,
                ElementsAreMatcherImplU8::new_u8_u8(
                    VectorU8Matcher::begin_mut(&raw mut matchers),
                    VectorU8Matcher::end_mut(&raw mut matchers),
                ),
            ) as *const MatcherInterface<*const vector<u8, allocator<u8>>>,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_u32_bit_mask_matcher<const N: usize>(ret: *mut MatcherU32, this: *const Self)
    where
        CastAndAppendTransform<*const i32>:
            TransformTupleValues<MatcherTuple, Matcher<*const i32, i32>, back_insert_iterator<VectorI32Matcher>>,
    {
        rt::scoped!(VectorI32Matcher, matchers = VectorI32Matcher::new());
        VectorI32Matcher::reserve_2(&raw mut matchers, N);
        <CastAndAppendTransform<*const i32> as TransformTupleValues<
            MatcherTuple,
            Matcher<*const i32, i32>,
            back_insert_iterator<VectorI32Matcher>,
        >>::transform_tuple_values(
            rt::zeroed!(CastAndAppendTransform<*const i32>),
            &raw const (*this).matchers,
            back_inserter::<VectorI32Matcher>(&raw mut matchers),
        );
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

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_usize_bit_mask_matcher<const N: usize>(ret: *mut MatcherUsize, this: *const Self)
    where
        CastAndAppendTransform<*const i32>:
            TransformTupleValues<MatcherTuple, Matcher<*const i32, i32>, back_insert_iterator<VectorI32Matcher>>,
    {
        rt::scoped!(VectorI32Matcher, matchers = VectorI32Matcher::new());
        VectorI32Matcher::reserve_2(&raw mut matchers, N);
        <CastAndAppendTransform<*const i32> as TransformTupleValues<
            MatcherTuple,
            Matcher<*const i32, i32>,
            back_insert_iterator<VectorI32Matcher>,
        >>::transform_tuple_values(
            rt::zeroed!(CastAndAppendTransform<*const i32>),
            &raw const (*this).matchers,
            back_inserter::<VectorI32Matcher>(&raw mut matchers),
        );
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

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_i32_span_matcher<const N: usize>(ret: *mut Matcher<*const span<i32>, span<i32>>, this: *const Self)
    where
        CastAndAppendTransform<*const i32>:
            TransformTupleValues<MatcherTuple, Matcher<*const i32, i32>, back_insert_iterator<VectorI32Matcher>>,
    {
        rt::scoped!(VectorI32Matcher, matchers = VectorI32Matcher::new());
        VectorI32Matcher::reserve_2(&raw mut matchers, N);
        <CastAndAppendTransform<*const i32> as TransformTupleValues<
            MatcherTuple,
            Matcher<*const i32, i32>,
            back_insert_iterator<VectorI32Matcher>,
        >>::transform_tuple_values(
            rt::zeroed!(CastAndAppendTransform<*const i32>),
            &raw const (*this).matchers,
            back_inserter::<VectorI32Matcher>(&raw mut matchers),
        );
        Matcher::<*const span<i32>, span<i32>>::construct_from_i32_span_2(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImpl<*const span<i32>>>())
                    as *mut ElementsAreMatcherImpl<*const span<i32>>,
                <ElementsAreMatcherImpl<*const span<i32>>>::new_i32_span_matcher_2(
                    VectorI32Matcher::begin_mut(&raw mut matchers),
                    VectorI32Matcher::end_mut(&raw mut matchers),
                ),
            ) as *const MatcherInterface<*const span<i32>>,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_i32_vector_matcher_vector<const N: usize>(
        ret: *mut Matcher<*const ConstVector<i32>, ConstVector<i32>>,
        this: *const Self,
    ) where
        CastAndAppendTransform<*const i32>:
            TransformTupleValues<MatcherTuple, Matcher<*const i32, i32>, back_insert_iterator<VectorI32Matcher>>,
    {
        rt::scoped!(VectorI32Matcher, matchers = VectorI32Matcher::new());
        VectorI32Matcher::reserve_2(&raw mut matchers, N);
        <CastAndAppendTransform<*const i32> as TransformTupleValues<
            MatcherTuple,
            Matcher<*const i32, i32>,
            back_insert_iterator<VectorI32Matcher>,
        >>::transform_tuple_values(
            rt::zeroed!(CastAndAppendTransform<*const i32>),
            &raw const (*this).matchers,
            back_inserter::<VectorI32Matcher>(&raw mut matchers),
        );
        Matcher::<*const ConstVector<i32>, ConstVector<i32>>::construct_from_i32_vector(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImpl<*const ConstVector<i32>>>())
                    as *mut ElementsAreMatcherImpl<*const ConstVector<i32>>,
                <ElementsAreMatcherImpl<*const ConstVector<i32>>>::new_i32_vector_matcher(
                    VectorI32Matcher::begin_mut(&raw mut matchers),
                    VectorI32Matcher::end_mut(&raw mut matchers),
                ),
            ) as *const MatcherInterface<*const ConstVector<i32>>,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_node_inputs_matcher<const N: usize>(
        ret: *mut Matcher<*const NodeInputs, NodeInputs>,
        this: *const Self,
    ) where
        CastAndAppendTransform<*const *mut Node>: TransformTupleValues<
                MatcherTuple,
                Matcher<*const *mut Node, *mut Node>,
                back_insert_iterator<VectorNodeMatcher_2>,
            >,
    {
        rt::scoped!(VectorNodeMatcher_2, matchers = VectorNodeMatcher_2::new());
        VectorNodeMatcher_2::reserve_2(&raw mut matchers, N);
        <CastAndAppendTransform<*const *mut Node> as TransformTupleValues<
            MatcherTuple,
            Matcher<*const *mut Node, *mut Node>,
            back_insert_iterator<VectorNodeMatcher_2>,
        >>::transform_tuple_values(
            rt::zeroed!(CastAndAppendTransform<*const *mut Node>),
            &raw const (*this).matchers,
            back_inserter::<VectorNodeMatcher_2>(&raw mut matchers),
        );
        Matcher::<*const NodeInputs, NodeInputs>::construct_from_node_inputs(ret, rt::new_at(rt::operator_new(size_of::<ElementsAreMatcherImpl<*const NodeInputs, Matcher<*const *mut Node, *mut Node>>>()) as *mut ElementsAreMatcherImpl<*const NodeInputs, Matcher<*const *mut Node, *mut Node>>, ElementsAreMatcherImpl::<*const NodeInputs, Matcher<*const *mut Node, *mut Node>>::new_node_inputs_matcher(VectorNodeMatcher_2::begin_mut(&raw mut matchers), VectorNodeMatcher_2::end_mut(&raw mut matchers))) as *const MatcherInterface<*const NodeInputs>);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_basic_block_vector_matcher<const N: usize>(
        ret: *mut Matcher<*const BasicBlockVector, BasicBlockVector>,
        this: *const Self,
    ) where
        CastAndAppendTransform<*const *mut BasicBlock>: TransformTupleValues<
                MatcherTuple,
                Matcher<*const *mut BasicBlock, *mut BasicBlock>,
                back_insert_iterator<VectorBasicBlock>,
            >,
    {
        rt::scoped!(VectorBasicBlock, matchers = VectorBasicBlock::new());
        VectorBasicBlock::reserve_2(&raw mut matchers, N);
        <CastAndAppendTransform<*const *mut BasicBlock> as TransformTupleValues<
            MatcherTuple,
            Matcher<*const *mut BasicBlock, *mut BasicBlock>,
            back_insert_iterator<VectorBasicBlock>,
        >>::transform_tuple_values(
            rt::zeroed!(CastAndAppendTransform<*const *mut BasicBlock>),
            &raw const (*this).matchers,
            back_inserter::<VectorBasicBlock>(&raw mut matchers),
        );
        Matcher::<*const BasicBlockVector, BasicBlockVector>::construct_from_basic_block_vector(ret, rt::new_at(rt::operator_new(size_of::<ElementsAreMatcherImpl<*const BasicBlockVector, Matcher<*const *mut BasicBlock, *mut BasicBlock>>>()) as *mut ElementsAreMatcherImpl<*const BasicBlockVector, Matcher<*const *mut BasicBlock, *mut BasicBlock>>, ElementsAreMatcherImpl::<*const BasicBlockVector, Matcher<*const *mut BasicBlock, *mut BasicBlock>>::new_basic_block_vector(VectorBasicBlock::begin_mut(&raw mut matchers), VectorBasicBlock::end_mut(&raw mut matchers))) as *const MatcherInterface<*const BasicBlockVector>);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_basic_block_matcher<const N: usize>(
        ret: *mut Matcher<*const BasicBlock, BasicBlock>,
        this: *const Self,
    ) where
        CastAndAppendTransform<*const *mut Node>: TransformTupleValues<
                MatcherTuple,
                Matcher<*const *mut Node, *mut Node>,
                back_insert_iterator<VectorNodeMatcher_2>,
            >,
    {
        rt::scoped!(VectorNodeMatcher_2, matchers = VectorNodeMatcher_2::new());
        VectorNodeMatcher_2::reserve_2(&raw mut matchers, N);
        <CastAndAppendTransform<*const *mut Node> as TransformTupleValues<
            MatcherTuple,
            Matcher<*const *mut Node, *mut Node>,
            back_insert_iterator<VectorNodeMatcher_2>,
        >>::transform_tuple_values(
            rt::zeroed!(CastAndAppendTransform<*const *mut Node>),
            &raw const (*this).matchers,
            back_inserter::<VectorNodeMatcher_2>(&raw mut matchers),
        );
        Matcher::<*const BasicBlock, BasicBlock>::construct_from_basic_block(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<
                    ElementsAreMatcherImpl<*const BasicBlock, Matcher<*const *mut Node, *mut Node>>,
                >())
                    as *mut ElementsAreMatcherImpl<*const BasicBlock, Matcher<*const *mut Node, *mut Node>>,
                ElementsAreMatcherImpl::<*const BasicBlock, Matcher<*const *mut Node, *mut Node>>::new_basic_block(
                    VectorNodeMatcher_2::begin_mut(&raw mut matchers),
                    VectorNodeMatcher_2::end_mut(&raw mut matchers),
                ),
            ) as *const MatcherInterface<*const BasicBlock>,
        );
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcher<tuple_0> as ToU32BitMaskMatcher: to_u32_bit_mask_matcher(ret: *mut MatcherU32, this: *const Self) = ElementsAreMatcher::<tuple_0>::to_u32_bit_mask_matcher_tuple);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcher<tuple_0> as ToUsizeBitMaskMatcher: to_usize_bit_mask_matcher(ret: *mut MatcherUsize, this: *const Self) = ElementsAreMatcher::<tuple_0>::to_usize_bit_mask_matcher_tuple);

#[cfg(feature = "unittests")]
impl<MatcherTuple: Copy, const N: usize> ToU8VectorMatcher<N> for ElementsAreMatcher<MatcherTuple>
where
    CastAndAppendTransform<*const u8>:
        TransformTupleValues<MatcherTuple, Matcher<*const u8, u8>, back_insert_iterator<VectorU8Matcher>>,
{
    #[inline(always)]
    unsafe fn to_u8_vector_matcher(ret: *mut MatcherU8, this: *const Self) {
        ElementsAreMatcher::<MatcherTuple>::to_u8_vector_matcher::<N>(ret, this)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcher<TupleI32I32I32> as ToU32BitMaskMatcher: to_u32_bit_mask_matcher(ret: *mut MatcherU32, this: *const Self) = Self::to_u32_bit_mask_matcher::<6>);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcher<tuple<i32, i32, i32>> as ToU32BitMaskMatcher: to_u32_bit_mask_matcher(ret: *mut MatcherU32, this: *const Self) = Self::to_u32_bit_mask_matcher::<3>);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcher<TupleI32I32> as ToU32BitMaskMatcher: to_u32_bit_mask_matcher(ret: *mut MatcherU32, this: *const Self) = Self::to_u32_bit_mask_matcher::<2>);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcher<tuple_1_3> as ToU32BitMaskMatcher: to_u32_bit_mask_matcher(ret: *mut MatcherU32, this: *const Self) = Self::to_u32_bit_mask_matcher::<1>);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcher<TupleI32I32I32> as ToUsizeBitMaskMatcher: to_usize_bit_mask_matcher(ret: *mut MatcherUsize, this: *const Self) = Self::to_usize_bit_mask_matcher::<6>);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcher<tuple<i32, i32, i32>> as ToUsizeBitMaskMatcher: to_usize_bit_mask_matcher(ret: *mut MatcherUsize, this: *const Self) = Self::to_usize_bit_mask_matcher::<3>);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcher<TupleI32I32> as ToUsizeBitMaskMatcher: to_usize_bit_mask_matcher(ret: *mut MatcherUsize, this: *const Self) = Self::to_usize_bit_mask_matcher::<2>);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcher<tuple_1_3> as ToUsizeBitMaskMatcher: to_usize_bit_mask_matcher(ret: *mut MatcherUsize, this: *const Self) = Self::to_usize_bit_mask_matcher::<1>);

#[cfg(feature = "unittests")]
impl<MatcherTuple: Copy, const N: usize> ToI32SpanMatcher<N> for ElementsAreMatcher<MatcherTuple>
where
    CastAndAppendTransform<*const i32>:
        TransformTupleValues<MatcherTuple, Matcher<*const i32, i32>, back_insert_iterator<VectorI32Matcher>>,
{
    #[inline(always)]
    unsafe fn to_i32_span_matcher(ret: *mut Matcher<*const span<i32>, span<i32>>, this: *const Self) {
        ElementsAreMatcher::<MatcherTuple>::to_i32_span_matcher::<N>(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl<MatcherTuple: Copy, const N: usize> ToI32VectorMatcher<N> for ElementsAreMatcher<MatcherTuple>
where
    CastAndAppendTransform<*const i32>:
        TransformTupleValues<MatcherTuple, Matcher<*const i32, i32>, back_insert_iterator<VectorI32Matcher>>,
{
    #[inline(always)]
    unsafe fn to_i32_vector_matcher(ret: *mut Matcher<*const ConstVector<i32>, ConstVector<i32>>, this: *const Self) {
        ElementsAreMatcher::<MatcherTuple>::to_i32_vector_matcher_vector::<N>(ret, this)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcher<TupleI32I32> as ToI32SpanMatcher_2: to_i32_span_matcher(ret: *mut MatcherI32Span, this: *const Self) = ElementsAreMatcher::<TupleI32I32>::to_i32_span_matcher_2);

#[cfg(feature = "unittests")]
impl<MatcherTuple: Copy, const N: usize> ToNodeInputsMatcher<N> for ElementsAreMatcher<MatcherTuple>
where
    CastAndAppendTransform<*const *mut Node>: TransformTupleValues<
            MatcherTuple,
            Matcher<*const *mut Node, *mut Node>,
            back_insert_iterator<VectorNodeMatcher_2>,
        >,
{
    #[inline(always)]
    unsafe fn to_node_inputs_matcher(ret: *mut Matcher<*const NodeInputs, NodeInputs>, this: *const Self) {
        ElementsAreMatcher::<MatcherTuple>::to_node_inputs_matcher::<N>(ret, this)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcher<tuple_1_2<*mut Node>> as ToNodeUsesMatcher<*const ElementsAreMatcher<tuple_1_2<*mut Node>>, 0>: to_node_uses_matcher(ret: *mut Matcher<*const NodeUses, NodeUses>, this: *const Self) = ElementsAreMatcher::<tuple_1_2<*mut Node>>::to_node_uses_matcher);
#[cfg(feature = "unittests")]
rt::forward!(UnorderedElementsAreArrayMatcher as NewWithZone<*mut UnorderedElementsAreArrayMatcher, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(UnorderedElementsAreArrayMatcher as v8_maybe::Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

/// Implements elements_are_array().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsAreArrayMatcher<T> {
    pub matchers: vector<T, allocator<T>>,
}

impl<T: Copy> ElementsAreArrayMatcher<T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { matchers: vector::<T, allocator<T>>::new_copy(&raw const (*other).matchers) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::<T, allocator<T>>::destroy(&raw mut (*this).matchers); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new<Iter: Copy>(first: Iter, last: Iter) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        Iter: Distance + UnwrapRange<*const T>,
    {
        Self { matchers: vector::<T, allocator<T>>::with_first_first::<Iter, *const T>(first, last) }
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> NewWithZone<*mut ElementsAreArrayMatcher<T>, (), false, (), (), false> for ElementsAreArrayMatcher<T>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self { ElementsAreArrayMatcher::<T>::new_move(other) }
}

impl<T: Copy> v8_maybe::Destroy<(), (), (), 0, 0, 0> for ElementsAreArrayMatcher<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ElementsAreArrayMatcher::<T>::destroy(this) }
}

impl<T: Copy> rt::Destroy for ElementsAreArrayMatcher<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementsAreArrayMatcher<T>) { ElementsAreArrayMatcher::<T>::destroy(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementsAreArrayMatcher<i32> as ToI32SpanMatcher_2: to_i32_span_matcher(ret: *mut MatcherI32Span, this: *const Self) = ElementsAreArrayMatcher::<i32>::to_i32_span_matcher);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreArrayMatcher<i32> as ToI32SpanMatcher<0>: to_i32_span_matcher(ret: *mut Matcher<*const span<i32>, span<i32>>, this: *const Self) = ElementsAreArrayMatcher::<i32>::to_i32_span_matcher_2);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreArrayMatcher<i32> as ToI32VectorMatcher<0>: to_i32_vector_matcher(ret: *mut Matcher<*const ConstVector<i32>, ConstVector<i32>>, this: *const Self) = ElementsAreArrayMatcher::<i32>::to_i32_vector_matcher);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreArrayMatcher<u8> as ToU8VectorMatcher<0>: to_u8_vector_matcher(ret: *mut MatcherU8, this: *const Self) = ElementsAreArrayMatcher::<u8>::to_u8_vector_matcher);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreArrayMatcher<*mut Node> as ToNodeInputsMatcher<0>: to_node_inputs_matcher(ret: *mut Matcher<*const NodeInputs, NodeInputs>, this: *const Self) = ElementsAreArrayMatcher::<*mut Node>::to_node_inputs_matcher);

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

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn elements_are_array_with_last<T: Copy, Iter: Copy>(
    ret: *mut ElementsAreArrayMatcher<T>,
    first: Iter,
    last: Iter,
) where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    Iter: Distance + UnwrapRange<*const T>,
{
    *ret = ElementsAreArrayMatcher::<T>::new::<Iter>(first, last);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn elements_are_array_ptr<T: Copy>(ret: *mut ElementsAreArrayMatcher<T>, pointer: *const T, count: usize)
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
{
    elements_are_array_with_last::<T, *const T>(ret, pointer, pointer.add(count));
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn elements_are_array<Container: Copy>(ret: *mut ElementsAreArrayMatcher<u8>, container: *const Container)
where
    Container: Begin<*const Container, __wrap_iter<*const u8>> + End<*const Container, __wrap_iter<*const u8>>,
{
    elements_are_array_str(
        ret,
        <Container as Begin<*const Container, __wrap_iter<*const u8>>>::begin(container),
        <Container as End<*const Container, __wrap_iter<*const u8>>>::end(container),
    );
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn elements_are_array_2<Container: Copy>(ret: *mut ElementsAreArrayMatcher<u16>, container: *const Container)
where
    Container: Begin<*const Container, __wrap_iter<*const u16>> + End<*const Container, __wrap_iter<*const u16>>,
{
    elements_are_array_with_last::<u16, __wrap_iter<*const u16>>(
        ret,
        <Container as Begin<*const Container, __wrap_iter<*const u16>>>::begin(container),
        <Container as End<*const Container, __wrap_iter<*const u16>>>::end(container),
    );
}

/// _ is a matcher that matches anything of any type.
///
/// This definition is fine as:
///
///   1. The C++ standard permits using the name _ in a namespace that
///      is not the global namespace or ::std.
///   2. The AnythingMatcher class has no data member or constructor,
///      so it's OK to create global variables of this type.
///   3. c-style has approved of using _ in this case.
pub const __: AnythingMatcher = AnythingMatcher { _empty: 0 };

pub static __STATIC: rt::Const<AnythingMatcher> = rt::Const::new(__);

/// A<T>() returns a matcher that matches any value of type T.
/// Creates a matcher that matches any value of the given type T.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn a<T: Copy, U: Copy>(ret: *mut Matcher<T, U>)
where
    Matcher<T, U>: Construct<*const AnythingMatcher, *const AnythingMatcher, ()>,
{
    <Matcher<T, U> as Construct<*const AnythingMatcher, *const AnythingMatcher, ()>>::construct(ret, __STATIC.p());
}

pub trait Construct<T, M, U>: Sized {
    unsafe fn construct(this: *mut Self, m: T);
}

/// Creates a polymorphic matcher that matches any NULL pointer.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn is_null() -> PolymorphicMatcher<IsNullMatcher> {
    make_polymorphic_matcher_2::<IsNullMatcher>(rt::zeroed!(IsNullMatcher))
}

/// Creates a matcher that matches any double argument approximately
/// equal to rhs, where two NANs are considered unequal.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn double_eq(rhs: f64) -> FloatingEqMatcher { FloatingEqMatcher::new(rhs, false) }

/// Creates a matcher that matches any double argument approximately
/// equal to rhs, including NaN values when rhs is NaN.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn nan_sensitive_double_eq(rhs: f64) -> FloatingEqMatcher { FloatingEqMatcher::new(rhs, true) }

// String matchers.

/// Matches a string equal to str.
#[cfg(feature = "unittests")]
pub unsafe fn str_eq<const N: usize>(ret: *mut PolymorphicMatcher<StrEqualityMatcher>, str_: *const [i8; N]) {
    make_polymorphic_matcher::<StrEqualityMatcher>(
        ret,
        &rt::scoped(StrEqualityMatcher::new(
            &mut rt::scoped(string::with_s(str_ as *const i8, rt::zeroed!(allocator<i8>))).0,
            true,
            true,
        ))
        .0,
    );
}

/// Creates a matcher that matches any string, std::string, or C string
/// that contains the given substring.
#[cfg(feature = "unittests")]
pub unsafe fn has_substr<const N: usize>(ret: *mut PolymorphicMatcher<HasSubstrMatcher>, substring: *const [i8; N]) {
    make_polymorphic_matcher::<HasSubstrMatcher>(
        ret,
        &rt::scoped(HasSubstrMatcher::new(
            &rt::scoped(string::with_s(substring as *const i8, rt::zeroed!(allocator<i8>))).0,
        ))
        .0,
    );
}

/// Matches a string that ends with 'suffix' (case-sensitive).
#[cfg(feature = "unittests")]
pub unsafe fn ends_with<const N: usize>(ret: *mut PolymorphicMatcher<EndsWithMatcher>, suffix: *const [i8; N]) {
    make_polymorphic_matcher::<EndsWithMatcher>(
        ret,
        &rt::scoped(EndsWithMatcher::new(
            &rt::scoped(string::with_s(suffix as *const i8, rt::zeroed!(allocator<i8>))).0,
        ))
        .0,
    );
}

pub unsafe fn elements_are_i8<const N: usize>(matchers: *const [i8; N]) -> ElementsAreMatcher<tuple_1<*const i8>> {
    ElementsAreMatcher::new(make_tuple_i8::<N>(matchers))
}

pub unsafe fn elements_are_2<Args0: Copy>(
    matchers: Args0,
    matchers_2: Args0,
    matchers_3: Args0,
    matchers_4: Args0,
    matchers_5: Args0,
    matchers_6: Args0,
) -> ElementsAreMatcher<tuple_6<Args0, Args0, Args0, Args0, Args0, Args0>> {
    ElementsAreMatcher::new_2(&make_tuple_6::<Args0>(
        matchers, matchers_2, matchers_3, matchers_4, matchers_5, matchers_6,
    ))
}

pub unsafe fn elements_are<Args0: Copy, T: Copy>(matchers: Args0, matchers_2: Args0) -> ElementsAreMatcher<T>
where
    T: NewWithT<Args0, Args0>,
{
    ElementsAreMatcher::new(make_tuple_4::<Args0, T>(matchers, matchers_2))
}

pub unsafe fn elements_are_3<T: Copy, U: Copy>(matchers: T) -> ElementsAreMatcher<U>
where
    U: crate::lib::tuple::NewWithT<T>,
{
    ElementsAreMatcher::new(make_tuple_14::<T, U>(matchers))
}

pub unsafe fn any_of<Args0: Copy, T: Copy>(matchers: Args0, matchers_2: Args0) -> VariadicMatcher<T>
where
    T: NewWithT<Args0, Args0>,
{
    VariadicMatcher::<T>::new::<Args0>(matchers, matchers_2)
}

#[cfg(feature = "unittests")]
macro_rules! expect_that {
    ($gtest_ar:ident, $t:ident, $t_2:ident, $_gtest_ar:ident, $a:ident, $value:expr, $message:expr) => {
        {
            let mut $gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            {
                rt::temp!($t, crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher<crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher>);
                rt::temp!($t_2, crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher<crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher>>);
                crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher::<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher<crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher>>($t_2.p(), {
                        crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::has_substr_str($t.p(), $message);
                        $t.live()
                });
                crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher::<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher<crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher>>::call_string::<false>(&raw mut $gtest_ar, $t_2.live(), c"result.error().message()".as_ptr(), $value);
            }
            let $_gtest_ar = rt::guard(&raw mut $gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const $gtest_ar) {
                {
                    rt::temp!($t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!($t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct($t.p());
                    let $a = $t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct($t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/wasm/function-body-decoder-unittest.cc".as_ptr(), 310, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const $gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign($t_2.live(), $a);
                }
            }
        }
    };
    ($value:expr) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            {
                rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher<crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher>);
                rt::temp!(t_2, crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher<crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher>>);
                crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher::<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher<crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher>>(t_2.p(), {
                        crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::has_substr::<31>(t.p(), rt::literal(b"length overflow while decoding\0"));
                        t.live()
                });
                crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher::<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher<crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher>>::call_string::<false>(&raw mut gtest_ar, t_2.live(), c"decoder.error().message()".as_ptr(), $value);
            }
            let _gtest_ar = rt::guard(&raw mut gtest_ar);
            if !crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::to_bool(&raw const gtest_ar) {
                {
                    rt::temp!(t, crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message);
                    rt::temp!(t_2, crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper);
                    crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct(t.p());
                    let a = t.live() as *const crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(t_2.p(), crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/wasm/decoder-unittest.cc".as_ptr(), 832, crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult::failure_message(&raw const gtest_ar));
                    crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::assign(t_2.live(), a);
                }
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_that;

#[cfg(feature = "libv8.so")]
#[path = "../../../../../../embed/third_party/googletest/src/googlemock/include/gmock/gmock_matchers.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
