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

use crate::experimental::fuzztests::modules_fuzztest;
use crate::experimental::redline::base::json_parser;
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_isolate::{Isolate, UseCounterFeature};
use crate::include::v8_local_handle::Local;
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_value::Value;
use crate::lib::algorithm::UnwrapRange;
use crate::lib::iterator::{Assign_2, Distance, __wrap_iter, back_insert_iterator, back_inserter};
use crate::lib::memory::{UniquePtrTask, allocator, default_delete, unique_ptr};
use crate::lib::ostream::{Shl, basic_ostream, print_str, print_string};
use crate::lib::span::span;
use crate::lib::split_buffer::__split_buffer;
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::basic_string;
use crate::lib::tuple::{
    Get, Get_2, Get_3, TupleI32I32I32_3, TupleI32I32I32_4, TupleI32I32I32_5, TupleImpl1_2, get_t, get_t_0_2, get_t_0_4,
    get_t_0_tuple, get_t_0_tuple_2, get_t_1, get_t_1_3, get_t_1_tuple, get_t_1_tuple_2, get_t_1_tuple_3, get_t_2_2,
    get_t_2_4, get_t_2_tuple, get_t_3, get_t_3_2, get_t_4_tuple, get_t_5, make_tuple_13, make_tuple_2, make_tuple_4,
    make_tuple_i8, tuple, tuple_2, tuple_3, tuple_4, tuple_5, tuple_9,
};
use crate::lib::type_traits::integral_constant;
use crate::lib::unordered_set::UnorderedSetString;
use crate::lib::utility::{IntegerSequenceUsize, pair};
use crate::lib::vector::{
    VectorConstructTransaction, VectorI32Allocator, VectorI8Allocator, VectorMatcherDescriberInterface,
    VectorStringAllocator, VectorU16Allocator, VectorWasmType, vector,
};
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::base::small_vector::{Begin, End};
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::codegen::tnode::{Int32T, IntPtrT, TNode, Uint32T, UintPtrT};
use crate::src::compiler::node::{Node, NodeInputs, NodeUses};
use crate::src::compiler::schedule::BasicBlock;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::src::objects::contexts::Context;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::swiss_hash_table_helpers::{BitMask, BitMaskUsize};
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::zone::zone_containers::ZoneVector;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    Construct, Construct_2, Construct_3, Construct_4, Construct_5, Construct_7, Construct_9, DescribeNegationTo,
    DescribeTo, DescribeTo_3, DescribeTo_4, DescribeTo_5, DescribeTo_6, EqMatcher, MatchResultListener, Matcher,
    MatcherBase, MatcherBaseString, MatcherBasicBlock, MatcherFn, MatcherI32Span, MatcherI32Span_2, MatcherI32Vector,
    MatcherI32Vector_2, MatcherInterfaceU32, MatcherInterfaceVtable, MatcherNodePtrZoneVector, MatcherString,
    MatcherU32Array, MatcherU32BitMask, MatcherUseCounterFeature, MatcherValue, PolymorphicMatcher,
    PolymorphicMatcherMonomorphicImplVtable, make_polymorphic_matcher, make_polymorphic_matcher_2,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    Print, PrintTo, UniversalPrinter, universal_print, universal_print_2, universal_print_3, universal_print_5,
    universal_print_ptr,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_string::String;
use crate::third_party::googletest::src::googletest::src::gtest_assertion_result::{assertion_failure, assertion_success};
use crate::third_party::inspector_protocol::crdtp::status::Status;
#[cfg(feature = "unittests")]
use crate::lib::map::MapI32UseCounterFeature;
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    TupleF64Matcher, TupleF64Task, TupleFn, TupleNodePtrMatcher, TupleNodePtrMatcherNode, TupleNodePtrMatcherU32,
    TupleNodePtrNodeNode, TupleNodePtrNodeNode_2, TupleNodePtrNodeNode_3, TupleNodePtrNodeNode_4, TupleNodePtrNodeU32,
    TupleStringHasSubstrMatcherPolymorphicMatcherStringEndsWithMatcherPolymorphicMatcher, TupleU32Matcher,
};
#[cfg(feature = "unittests")]
use crate::lib::vector::{
    VectorBasicBlockPtrMatcherAllocator, VectorI32MatcherAllocator, VectorNodePtrMatcherAllocator_2,
    VectorStringMatcherAllocator, VectorU32MatcherAllocator, VectorU8MatcherAllocator,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ContainsMatcher, EndsWithMatcher, FieldMatcher, FloatingEqMatcher, HasSubstrMatcher, StartsWithMatcher,
    StrEqualityMatcher, UnorderedElementsAreArrayMatcher, VariadicMatcherAnyOfMatcherImpl, elements_are_array_str,
    match_print_and_explain_f64, match_print_and_explain_i8, match_print_and_explain_node,
    match_print_and_explain_status, match_print_and_explain_string, match_print_and_explain_task,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::UniversalPrinterU32;
#[cfg(feature = "unittests")]
use crate::testing::gmock_support;
#[cfg(feature = "unittests")]
use crate::testing::gmock_support::{
    BitEqMatcherP, IsInt32MatcherP, IsInt32MatcherPGmockImpl, IsNaNMatcher, IsStringMatcherP,
    IsStringMatcherPGmockImpl, IsUndefinedMatcher,
};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_more_matchers::IsEmptyMatcher;
use rt::offset_of;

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
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringMatchResultListener {
    pub base: MatchResultListener,
    pub ss: basic_stringstream,
}

impl StringMatchResultListener {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const STRING_MATCH_RESULT_LISTENER_VTABLE.0.0.slots as *const rt::Table;
        basic_stringstream::destroy(&raw mut (*this).ss);
        MatchResultListener::destroy(this as *mut MatchResultListener);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).base.vptr = &raw const STRING_MATCH_RESULT_LISTENER_VTABLE.0.0.slots as *const rt::Table;
        *(this as *mut MatchResultListener) = MatchResultListener::new(
            (&raw mut (*this).ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        (*this).base.vptr = &raw const STRING_MATCH_RESULT_LISTENER_VTABLE.0.0.slots as *const rt::Table;
        basic_stringstream::construct(&raw mut (*this).ss);
    }

    /// Returns the explanation accumulated so far.
    #[inline]
    pub unsafe fn str(ret: *mut basic_string<i8>, this: *const Self) {
        basic_stringstream::str(ret, &raw const (*this).ss);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringMatchResultListenerVtable {
    pub destroy: unsafe fn(*mut StringMatchResultListener),
    pub delete: unsafe fn(*mut StringMatchResultListener),
}

impl rt::Destroy for StringMatchResultListener {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringMatchResultListener) { StringMatchResultListener::destroy(this) }
}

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
pub type MatcherCastImplStringStrEqualityMatcherPolymorphicMatcher =
    MatcherCastImpl<*const *mut i8, PolymorphicMatcher<StrEqualityMatcher>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplF64 = MatcherCastImpl<*const f64, BitEqMatcherP<f64>>;

pub type MatcherCastImplVariadicMatcherI32 = MatcherCastImpl<*const i32, VariadicMatcher<i32>>;

pub type MatcherCastImplUseCounterFeature =
    MatcherCastImpl<*const pair<UseCounterFeature, i32>, pair<UseCounterFeature, i32>>;

pub type MatcherCastImplI32ElementsAreArrayMatcherI32Span =
    MatcherCastImpl<*const span<i32, *const i32>, ElementsAreArrayMatcher<i32>>;

pub type MatcherCastImplI32TupleElementsAreMatcherI32SpanI32 =
    MatcherCastImpl<*const span<i32, *const i32>, ElementsAreMatcherI32>;

pub type MatcherCastImplI32ElementsAreArrayMatcherI32Span_2 =
    MatcherCastImpl<*const span<i32>, ElementsAreArrayMatcher<i32>>;

pub type MatcherCastImplI32TupleElementsAreMatcherI32SpanI32_2 =
    MatcherCastImpl<*const span<i32>, ElementsAreMatcher<TupleI32I32I32_5>>;

pub type MatcherCastImplI32TupleElementsAreMatcherI32SpanI32_3 =
    MatcherCastImpl<*const span<i32>, ElementsAreMatcherI32>;

pub type MatcherCastImplI32TupleElementsAreMatcherI32Span =
    MatcherCastImpl<*const span<i32>, ElementsAreMatcher<tuple<i32>>>;

pub type MatcherCastImplStr = MatcherCastImpl<*const basic_string<i8>, *const i8>;

pub type MatcherCastImplStringBasicString = MatcherCastImpl<*const basic_string<i8>, basic_string<i8>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplStringEndsWithMatcherPolymorphicMatcher =
    MatcherCastImpl<*const basic_string<i8>, PolymorphicMatcher<EndsWithMatcher>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplStringHasSubstrMatcherPolymorphicMatcher =
    MatcherCastImpl<*const basic_string<i8>, PolymorphicMatcher<HasSubstrMatcher>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplStringStartsWithMatcherPolymorphicMatcher =
    MatcherCastImpl<*const basic_string<i8>, PolymorphicMatcher<StartsWithMatcher>>;

pub type MatcherCastImplStrEqMatcher = MatcherCastImpl<*const basic_string<i8>, EqMatcher<*const i8>>;

pub type MatcherCastImplStringEqMatcher = MatcherCastImpl<*const basic_string<i8>, EqMatcher<basic_string<i8>>>;

pub type MatcherCastImplIsNullMatcherTask = MatcherCastImpl<*const UniquePtrTask, PolymorphicMatcher<IsNullMatcher>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplIsEmptyMatcher = MatcherCastImpl<*const UnorderedSetString, PolymorphicMatcher<IsEmptyMatcher>>;

pub type MatcherCastImplI32TupleElementsAreMatcherI32VectorI32 =
    MatcherCastImpl<*const VectorI32Allocator, ElementsAreMatcher<TupleI32I32I32_3>>;

pub type MatcherCastImplI32TupleElementsAreMatcherI32VectorI32_2 =
    MatcherCastImpl<*const VectorI32Allocator, ElementsAreMatcher<TupleI32I32I32_4>>;

pub type MatcherCastImplI32TupleElementsAreMatcherI32VectorI32_3 =
    MatcherCastImpl<*const VectorI32Allocator, ElementsAreMatcher<TupleI32I32I32_5>>;

pub type MatcherCastImplI32TupleElementsAreMatcherI32Vector =
    MatcherCastImpl<*const VectorI32Allocator, ElementsAreMatcher<tuple<i32>>>;

pub type MatcherCastImplStrTupleElementsAreMatcher =
    MatcherCastImpl<*const VectorStringAllocator, ElementsAreMatcher<tuple<*const i8>>>;

pub type MatcherCastImplU8ElementsAreArrayMatcher = MatcherCastImpl<*const VectorWasmType, ElementsAreArrayMatcher<u8>>;

pub type MatcherCastImplI32TupleElementsAreMatcherU8I32 =
    MatcherCastImpl<*const VectorWasmType, ElementsAreMatcher<TupleI32I32I32_3>>;

pub type MatcherCastImplI32TupleElementsAreMatcherU8 =
    MatcherCastImpl<*const VectorWasmType, ElementsAreMatcher<TupleI32I32I32_5>>;

pub type MatcherCastImplU16 = MatcherCastImpl<*const VectorU16Allocator, ElementsAreArrayMatcher<u16>>;

pub type MatcherCastImplI32TupleElementsAreMatcherU32Array =
    MatcherCastImpl<*const [u32; 4], ElementsAreMatcher<TupleI32I32I32_4>>;

pub type MatcherCastImplU32EqMatcher = MatcherCastImpl<*const usize, EqMatcher<u32>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplI32IsInt32MatcherP = MatcherCastImpl<*const Local<Value>, IsInt32MatcherP>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplStrIsStringMatcherP = MatcherCastImpl<*const Local<Value>, IsStringMatcherP>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplIsUndefinedMatcher = MatcherCastImpl<*const Local<Value>, IsUndefinedMatcher>;

pub type MatcherCastImplI32ElementsAreArrayMatcherI32Vector =
    MatcherCastImpl<*const ConstVector<i32>, ElementsAreArrayMatcher<i32>>;

pub type MatcherCastImplI32TupleElementsAreMatcherI32VectorI32_4 =
    MatcherCastImpl<*const ConstVector<i32>, ElementsAreMatcher<TupleI32I32I32_5>>;

pub type MatcherCastImplI32TupleElementsAreMatcherI32Vector_2 =
    MatcherCastImpl<*const ConstVector<i32>, ElementsAreMatcherI32>;

pub type MatcherCastImplI32TupleElementsAreMatcherI32VectorI32_5 =
    MatcherCastImpl<*const Vector<i32>, ElementsAreMatcher<TupleI32I32I32_5>>;

pub type MatcherCastImplTryAbortResult = MatcherCastImpl<*const TryAbortResult, EqMatcher<TryAbortResult>>;

pub type MatcherCastImplVariadicMatcherTryAbortResult =
    MatcherCastImpl<*const TryAbortResult, VariadicMatcher<EqMatcher<TryAbortResult>>>;

pub type MatcherCastImplBasicBlockPtrTupleElementsAreMatcherBasicBlock =
    MatcherCastImpl<*const ZoneVector<*mut BasicBlock>, ElementsAreMatcherBasicBlock>;

pub type MatcherCastImplBasicBlockPtrTupleElementsAreMatcher =
    MatcherCastImpl<*const ZoneVector<*mut BasicBlock>, ElementsAreMatcher<tuple<*mut BasicBlock>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplNodePtrContainsMatcher = MatcherCastImpl<*const ZoneVector<*mut Node>, ContainsMatcher>;

pub type MatcherCastImplNodePtrTupleElementsAreMatcherBasicBlock =
    MatcherCastImpl<*const BasicBlock, ElementsAreMatcher<tuple<*mut Node>>>;

pub type MatcherCastImplNodePtrElementsAreArrayMatcher =
    MatcherCastImpl<*const NodeInputs, ElementsAreArrayMatcher<*mut Node>>;

pub type MatcherCastImplMutrtcvoid = MatcherCastImpl<*const NodeInputs, ElementsAreMatcher<tuple<*mut rt::c_void>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplNodePtrTupleElementsAreMatcherNodeInputsNode =
    MatcherCastImpl<*const NodeInputs, ElementsAreMatcher<TupleNodePtrNodeNode>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplNodePtrTupleElementsAreMatcherNodeInputsNode_2 =
    MatcherCastImpl<*const NodeInputs, ElementsAreMatcher<TupleNodePtrNodeNode_2>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplNodePtrTupleElementsAreMatcherNodeInputsNode_3 =
    MatcherCastImpl<*const NodeInputs, ElementsAreMatcher<TupleNodePtrNodeNode_3>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplNodePtrTupleElementsAreMatcherNodeInputsNode_4 =
    MatcherCastImpl<*const NodeInputs, ElementsAreMatcher<TupleNodePtrNodeNode_4>>;

pub type MatcherCastImplNodePtrTupleElementsAreMatcherNodeInputs =
    MatcherCastImpl<*const NodeInputs, ElementsAreMatcher<tuple<*mut Node>>>;

pub type MatcherCastImplNodePtrTupleElementsAreMatcherNodeUses =
    MatcherCastImpl<*const NodeUses, ElementsAreMatcher<tuple<*mut Node>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplNodePtrTupleUnorderedElementsAreMatcherNode =
    MatcherCastImpl<*const NodeUses, UnorderedElementsAreMatcher<TupleNodePtrNodeNode_4>>;

pub type MatcherCastImplNodePtrTupleUnorderedElementsAreMatcher =
    MatcherCastImpl<*const NodeUses, UnorderedElementsAreMatcher<tuple<*mut Node>>>;

pub type MatcherCastImplTupleU32 = MatcherCastImpl<*const BitMask<u32, 16>, ElementsAreMatcher<tuple_5>>;

pub type MatcherCastImplI32TupleElementsAreMatcherU32BitMaskI32 =
    MatcherCastImpl<*const BitMask<u32, 16>, ElementsAreMatcher<TupleI32I32I32_3>>;

pub type MatcherCastImplI32TupleElementsAreMatcherU32BitMaskI32_2 =
    MatcherCastImpl<*const BitMask<u32, 16>, ElementsAreMatcher<TupleI32I32I32_5>>;

pub type MatcherCastImplI32TupleElementsAreMatcherU32BitMaskI32_3 =
    MatcherCastImpl<*const BitMask<u32, 16>, ElementsAreMatcherI32>;

pub type MatcherCastImplI32TupleElementsAreMatcherU32BitMask =
    MatcherCastImpl<*const BitMask<u32, 16>, ElementsAreMatcher<tuple<i32>>>;

pub type MatcherCastImplTupleUsize = MatcherCastImpl<*const BitMaskUsize, ElementsAreMatcher<tuple_5>>;

pub type MatcherCastImplI32TupleElementsAreMatcherUsizeI32 =
    MatcherCastImpl<*const BitMaskUsize, ElementsAreMatcher<TupleI32I32I32_3>>;

pub type MatcherCastImplI32TupleElementsAreMatcherUsizeI32_2 =
    MatcherCastImpl<*const BitMaskUsize, ElementsAreMatcher<TupleI32I32I32_5>>;

pub type MatcherCastImplI32TupleElementsAreMatcherUsize =
    MatcherCastImpl<*const BitMaskUsize, ElementsAreMatcher<tuple<i32>>>;

pub type MatcherCastImplIsNullMatcherNode = MatcherCastImpl<*const *mut Node, PolymorphicMatcher<IsNullMatcher>>;

pub type MatcherCastImplVariadicMatcherNode = MatcherCastImpl<*const *mut Node, VariadicMatcher<*mut Node>>;

impl<T: Copy, M: Copy> MatcherCastImpl<*const T, M> {
    #[inline]
    pub unsafe fn cast<U: Copy, V: Copy, const N: bool, const K: usize, W: Copy, X: Copy>(
        ret: *mut U,
        polymorphic_matcher_or_value: V,
    ) where
        Self: CastImpl<U, V, N, K, W, X>,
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
        <Self as CastImpl<U, V, N, K, W, X>>::cast_impl(
            ret,
            polymorphic_matcher_or_value,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn cast_impl<U: Copy, V: Copy>(
        ret: *mut U,
        polymorphic_matcher_or_value: V,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) where
        U: Construct_2<V>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <U as Construct_2<V>>::construct(ret, polymorphic_matcher_or_value);
    }
}

impl<M: Copy> MatcherCastImpl<*const span<i32, *const i32>, M> {
    #[inline]
    pub unsafe fn cast_impl_no_ignore(
        ret: *mut MatcherI32Span,
        polymorphic_matcher_or_value: *const M,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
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

impl<M: Copy> MatcherCastImpl<*const span<i32>, M> {
    #[inline]
    pub unsafe fn cast_impl_no_ignore_2<const N: usize>(
        ret: *mut MatcherI32Span_2,
        polymorphic_matcher_or_value: *const M,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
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

impl<T: Copy> MatcherCastImpl<*const basic_string<i8>, PolymorphicMatcher<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_polymorphic_matcher(
        ret: *mut MatcherString,
        polymorphic_matcher_or_value: *const PolymorphicMatcher<T>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) where
        PolymorphicMatcherMonomorphicImplVtable<T, *const basic_string<i8>>: Construct_4<T>,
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

impl<T: Copy, U: Copy> MatcherCastImpl<*const T, EqMatcher<U>> {
    #[inline]
    pub unsafe fn cast_impl_eq_matcher<V: Copy>(
        ret: *mut V,
        polymorphic_matcher_or_value: *const EqMatcher<U>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) where
        V: Construct_9<*const EqMatcher<U>, *const EqMatcher<U>>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <V as Construct_9<*const EqMatcher<U>, *const EqMatcher<U>>>::construct(ret, polymorphic_matcher_or_value);
    }
}

impl<T: Copy> MatcherCastImpl<*const VectorI32Allocator, ElementsAreMatcher<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_i32_tuple_elements_are_matcher<const N: usize>(
        ret: *mut Matcher<*const VectorI32Allocator, VectorI32Allocator>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<T>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) where
        TransformTupleValuesHelper<
            T,
            CastAndAppendTransform<*const i32>,
            back_insert_iterator<VectorI32MatcherAllocator>,
        >: Run<i32, T, Matcher<*const i32, i32>>,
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

impl<M: Copy> MatcherCastImpl<*const VectorWasmType, M> {
    #[inline]
    pub unsafe fn cast_impl_no_ignore_3<const N: usize>(
        ret: *mut Matcher<*const VectorWasmType, VectorWasmType>,
        polymorphic_matcher_or_value: *const M,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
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

impl<M: Copy> MatcherCastImpl<*const Local<Value>, M> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_no_ignore_4<T: Copy, U: Copy>(
        ret: *mut MatcherValue,
        polymorphic_matcher_or_value: *const M,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) where
        U: gmock_support::New<T>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        MatcherBaseImpl::<M, T>::to_value_local_matcher::<U>(
            ret,
            polymorphic_matcher_or_value as *const MatcherBaseImpl<M, T>,
        );
    }
}

impl<M: Copy> MatcherCastImpl<*const ConstVector<i32>, M> {
    #[inline]
    pub unsafe fn cast_impl_no_ignore_5<const N: usize>(
        ret: *mut MatcherI32Vector,
        polymorphic_matcher_or_value: *const M,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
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

impl<T: Copy> MatcherCastImpl<*const ZoneVector<*mut BasicBlock>, ElementsAreMatcher<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_basic_block<const N: usize>(
        ret: *mut MatcherBasicBlock,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<T>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) where
        TransformTupleValuesHelper<
            T,
            CastAndAppendTransform<*const *mut BasicBlock>,
            back_insert_iterator<VectorBasicBlockPtrMatcherAllocator>,
        >: Run<*mut BasicBlock, T, Matcher<*const *mut BasicBlock, *mut BasicBlock>>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        ElementsAreMatcher::<T>::to_basic_block_ptr_zone_vector_matcher::<N>(ret, polymorphic_matcher_or_value);
    }
}

impl<T: Copy> MatcherCastImpl<*const BasicBlock, ElementsAreMatcher<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_node_ptr_tuple_elements_are_matcher<const N: usize>(
        ret: *mut Matcher<*const BasicBlock, BasicBlock>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<T>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) where
        TransformTupleValuesHelper<
            T,
            CastAndAppendTransform<*const *mut Node>,
            back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
        >: Run<*mut Node, T, Matcher<*const *mut Node, *mut Node>>,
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

impl<M: Copy> MatcherCastImpl<*const NodeInputs, M> {
    #[inline]
    pub unsafe fn cast_impl_no_ignore_6<const N: usize>(
        ret: *mut Matcher<*const NodeInputs, NodeInputs>,
        polymorphic_matcher_or_value: *const M,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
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

impl<M: Copy> MatcherCastImpl<*const NodeUses, M> {
    #[inline]
    pub unsafe fn cast_impl_no_ignore_7<T: Copy, const N: usize>(
        ret: *mut Matcher<*const NodeUses, NodeUses>,
        polymorphic_matcher_or_value: T,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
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

impl<T: Copy> MatcherCastImpl<*const BitMask<u32, 16>, ElementsAreMatcher<T>> {
    #[inline]
    pub unsafe fn cast_impl_tuple_elements_are_matcher(
        ret: *mut MatcherU32BitMask,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<T>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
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

impl<T: Copy> MatcherCastImpl<*const BitMaskUsize, ElementsAreMatcher<T>> {
    #[inline]
    pub unsafe fn cast_impl_tuple_elements_are_matcher_2(
        ret: *mut Matcher<*const BitMaskUsize, BitMaskUsize>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<T>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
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

impl<M: Copy> MatcherCastImpl<*const *mut Node, M> {
    #[inline]
    pub unsafe fn cast_impl_no_ignore_8(
        ret: *mut Matcher<*const *mut Node, *mut Node>,
        polymorphic_matcher_or_value: *const M,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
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

pub trait Cast<T, U, const N: bool, const M: usize, V, W>: Sized {
    unsafe fn cast(ret: *mut T, polymorphic_matcher_or_value: U);
}

impl<U: Copy, V: Copy, T: Copy, M: Copy, const N: bool, const K: usize, W: Copy, X: Copy> Cast<U, V, N, K, W, X>
    for MatcherCastImpl<*const T, M>
where
    Self: CastImpl<U, V, N, K, W, X>,
{
    #[inline(always)]
    unsafe fn cast(ret: *mut U, polymorphic_matcher_or_value: V) {
        MatcherCastImpl::<*const T, M>::cast::<U, V, N, K, W, X>(ret, polymorphic_matcher_or_value)
    }
}

pub trait CastImpl<T, U, const IGNORE: bool, const N: usize, V, W>: Sized {
    unsafe fn cast_impl(
        ret: *mut T,
        polymorphic_matcher_or_value: U,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    );
}

#[cfg(feature = "unittests")]
impl CastImpl<Matcher<*const *mut i8, *mut i8>, *const PolymorphicMatcher<StrEqualityMatcher>, false, 0, (), ()>
    for MatcherCastImplStringStrEqualityMatcherPolymorphicMatcher
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const *mut i8, *mut i8>,
        polymorphic_matcher_or_value: *const PolymorphicMatcher<StrEqualityMatcher>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplStringStrEqualityMatcherPolymorphicMatcher::cast_impl_i8(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<Matcher<*const EmbedderStackState, EmbedderStackState>, EmbedderStackState, true, 0, (), ()>
    for MatcherCastImpl<*const EmbedderStackState, EmbedderStackState>
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const EmbedderStackState, EmbedderStackState>,
        polymorphic_matcher_or_value: EmbedderStackState,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const EmbedderStackState, EmbedderStackState>::cast_impl::<
            Matcher<*const EmbedderStackState, EmbedderStackState>,
            EmbedderStackState,
        >(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<Matcher<*const f64, f64>, f64, true, 0, (), ()> for MatcherCastImpl<*const f64, f64> {
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const f64, f64>,
        polymorphic_matcher_or_value: f64,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const f64, f64>::cast_impl::<Matcher<*const f64, f64>, f64>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<Matcher<*const i32, i32>, i32, true, 0, (), ()> for MatcherCastImpl<*const i32, i32> {
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const i32, i32>,
        polymorphic_matcher_or_value: i32,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const i32, i32>::cast_impl::<Matcher<*const i32, i32>, i32>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<MatcherUseCounterFeature, pair<UseCounterFeature, i32>, true, 0, (), ()>
    for MatcherCastImplUseCounterFeature
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut MatcherUseCounterFeature,
        polymorphic_matcher_or_value: pair<UseCounterFeature, i32>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplUseCounterFeature::cast_impl::<MatcherUseCounterFeature, pair<UseCounterFeature, i32>>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

impl CastImpl<MatcherString, *const i8, true, 0, (), ()> for MatcherCastImplStr {
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut MatcherString,
        polymorphic_matcher_or_value: *const i8,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplStr::cast_impl::<MatcherString, *const i8>(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

impl CastImpl<MatcherString, *const basic_string<i8>, true, 0, (), ()> for MatcherCastImplStringBasicString {
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut MatcherString,
        polymorphic_matcher_or_value: *const basic_string<i8>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplStringBasicString::cast_impl::<MatcherString, *const basic_string<i8>>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<Matcher<*const u8, u8>, u8, true, 0, (), ()> for MatcherCastImpl<*const u8, u8> {
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const u8, u8>,
        polymorphic_matcher_or_value: u8,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const u8, u8>::cast_impl::<Matcher<*const u8, u8>, u8>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<Matcher<*const u16, u16>, u16, true, 0, (), ()> for MatcherCastImpl<*const u16, u16> {
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const u16, u16>,
        polymorphic_matcher_or_value: u16,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const u16, u16>::cast_impl::<Matcher<*const u16, u16>, u16>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

impl<T: Copy> CastImpl<Matcher<*const *mut T, *mut T>, *mut T, true, 0, (), ()>
    for MatcherCastImpl<*const *mut T, *mut T>
where
    Matcher<*const *mut T, *mut T>: Construct_2<*mut T>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const *mut T, *mut T>,
        polymorphic_matcher_or_value: *mut T,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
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
impl CastImpl<Matcher<*const f64, f64>, i32, true, 0, (), ()> for MatcherCastImpl<*const f64, i32> {
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const f64, f64>,
        polymorphic_matcher_or_value: i32,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const f64, i32>::cast_impl_f64(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<Matcher<*const f64, f64>, *const BitEqMatcherP<f64>, false, 0, (), ()> for MatcherCastImplF64 {
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const f64, f64>,
        polymorphic_matcher_or_value: *const BitEqMatcherP<f64>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplF64::cast_impl_f64(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<Matcher<*const f64, f64>, IsNaNMatcher, false, 0, (), ()> for MatcherCastImpl<*const f64, IsNaNMatcher> {
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const f64, f64>,
        polymorphic_matcher_or_value: IsNaNMatcher,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const f64, IsNaNMatcher>::cast_impl_f64(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<Matcher<*const f64, f64>, *const FloatingEqMatcher, false, 0, (), ()>
    for MatcherCastImpl<*const f64, FloatingEqMatcher>
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const f64, f64>,
        polymorphic_matcher_or_value: *const FloatingEqMatcher,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const f64, FloatingEqMatcher>::cast_impl_f64(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<Matcher<*const i32, i32>, *const VariadicMatcher<i32>, false, 0, (), ()>
    for MatcherCastImplVariadicMatcherI32
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const i32, i32>,
        polymorphic_matcher_or_value: *const VariadicMatcher<i32>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplVariadicMatcherI32::cast_impl_i32(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl
    CastImpl<
        Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature>,
        *const UnorderedElementsAreArrayMatcher,
        false,
        0,
        (),
        (),
    > for MatcherCastImpl<*const MapI32UseCounterFeature, UnorderedElementsAreArrayMatcher>
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature>,
        polymorphic_matcher_or_value: *const UnorderedElementsAreArrayMatcher,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const MapI32UseCounterFeature, UnorderedElementsAreArrayMatcher>::cast_impl_use_counter_feature(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

impl<M: Copy> CastImpl<MatcherI32Span, *const M, false, 0, (), ()> for MatcherCastImpl<*const span<i32, *const i32>, M>
where
    M: ToI32SpanMatcher_2,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut MatcherI32Span,
        polymorphic_matcher_or_value: *const M,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const span<i32, *const i32>, M>::cast_impl_no_ignore(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

impl<M: Copy, const N: usize> CastImpl<MatcherI32Span_2, *const M, false, N, (), ()>
    for MatcherCastImpl<*const span<i32>, M>
where
    M: ToI32SpanMatcher<N>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut MatcherI32Span_2,
        polymorphic_matcher_or_value: *const M,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const span<i32>, M>::cast_impl_no_ignore_2::<N>(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CastImpl<MatcherString, *const PolymorphicMatcher<T>, false, 0, (), ()>
    for MatcherCastImpl<*const basic_string<i8>, PolymorphicMatcher<T>>
where
    PolymorphicMatcherMonomorphicImplVtable<T, *const basic_string<i8>>: Construct_4<T>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut MatcherString,
        polymorphic_matcher_or_value: *const PolymorphicMatcher<T>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const basic_string<i8>, PolymorphicMatcher<T>>::cast_impl_polymorphic_matcher(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

impl<T: Copy> CastImpl<MatcherString, *const EqMatcher<T>, false, 0, (), ()>
    for MatcherCastImpl<*const basic_string<i8>, EqMatcher<T>>
where
    MatcherBaseString: Construct_5<*const EqMatcher<T>, *const EqMatcher<T>>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut MatcherString,
        polymorphic_matcher_or_value: *const EqMatcher<T>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const basic_string<i8>, EqMatcher<T>>::cast_impl_eq_matcher::<MatcherString>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<Matcher<*const usize, usize>, *const EqMatcher<u32>, false, 0, (), ()> for MatcherCastImplU32EqMatcher {
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const usize, usize>,
        polymorphic_matcher_or_value: *const EqMatcher<u32>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplU32EqMatcher::cast_impl_eq_matcher::<Matcher<*const usize, usize>>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<Matcher<*const TryAbortResult, TryAbortResult>, *const EqMatcher<TryAbortResult>, false, 0, (), ()>
    for MatcherCastImplTryAbortResult
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const TryAbortResult, TryAbortResult>,
        polymorphic_matcher_or_value: *const EqMatcher<TryAbortResult>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplTryAbortResult::cast_impl_eq_matcher::<Matcher<*const TryAbortResult, TryAbortResult>>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<Matcher<*const UniquePtrTask, UniquePtrTask>, *const PolymorphicMatcher<IsNullMatcher>, false, 0, (), ()>
    for MatcherCastImplIsNullMatcherTask
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const UniquePtrTask, UniquePtrTask>,
        polymorphic_matcher_or_value: *const PolymorphicMatcher<IsNullMatcher>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplIsNullMatcherTask::cast_impl_task(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl
    CastImpl<
        Matcher<*const UnorderedSetString, UnorderedSetString>,
        *const PolymorphicMatcher<IsEmptyMatcher>,
        false,
        0,
        (),
        (),
    > for MatcherCastImplIsEmptyMatcher
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const UnorderedSetString, UnorderedSetString>,
        polymorphic_matcher_or_value: *const PolymorphicMatcher<IsEmptyMatcher>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplIsEmptyMatcher::cast_impl_string_unordered_set(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize>
    CastImpl<Matcher<*const VectorI32Allocator, VectorI32Allocator>, *const ElementsAreMatcher<T>, false, N, (), ()>
    for MatcherCastImpl<*const VectorI32Allocator, ElementsAreMatcher<T>>
where
    TransformTupleValuesHelper<T, CastAndAppendTransform<*const i32>, back_insert_iterator<VectorI32MatcherAllocator>>:
        Run<i32, T, Matcher<*const i32, i32>>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const VectorI32Allocator, VectorI32Allocator>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<T>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const VectorI32Allocator, ElementsAreMatcher<T>>::cast_impl_i32_tuple_elements_are_matcher::<N>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl
    CastImpl<
        Matcher<*const VectorStringAllocator, VectorStringAllocator>,
        *const ElementsAreMatcher<tuple<*const i8>>,
        false,
        0,
        (),
        (),
    > for MatcherCastImplStrTupleElementsAreMatcher
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const VectorStringAllocator, VectorStringAllocator>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<tuple<*const i8>>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplStrTupleElementsAreMatcher::cast_impl_string_vector(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

impl<M: Copy, const N: usize> CastImpl<Matcher<*const VectorWasmType, VectorWasmType>, *const M, false, N, (), ()>
    for MatcherCastImpl<*const VectorWasmType, M>
where
    M: ToU8VectorMatcher<N>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const VectorWasmType, VectorWasmType>,
        polymorphic_matcher_or_value: *const M,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const VectorWasmType, M>::cast_impl_no_ignore_3::<N>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl
    CastImpl<
        Matcher<*const VectorU16Allocator, VectorU16Allocator>,
        *const ElementsAreArrayMatcher<u16>,
        false,
        0,
        (),
        (),
    > for MatcherCastImplU16
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const VectorU16Allocator, VectorU16Allocator>,
        polymorphic_matcher_or_value: *const ElementsAreArrayMatcher<u16>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplU16::cast_impl_u16(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<Matcher<*const u8, u8>, i32, true, 0, (), ()> for MatcherCastImpl<*const u8, i32> {
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const u8, u8>,
        polymorphic_matcher_or_value: i32,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const u8, i32>::cast_impl_u8(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<Matcher<*const u32, u32>, i32, true, 0, (), ()> for MatcherCastImpl<*const u32, i32> {
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const u32, u32>,
        polymorphic_matcher_or_value: i32,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const u32, i32>::cast_impl_u32(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<MatcherU32Array, *const ElementsAreMatcher<TupleI32I32I32_4>, false, 0, (), ()>
    for MatcherCastImplI32TupleElementsAreMatcherU32Array
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut MatcherU32Array,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<TupleI32I32I32_4>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplI32TupleElementsAreMatcherU32Array::cast_impl_u32_array(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl<M: Copy, T: Copy, U: Copy> CastImpl<MatcherValue, *const M, false, 0, T, U>
    for MatcherCastImpl<*const Local<Value>, M>
where
    U: gmock_support::New<T>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut MatcherValue,
        polymorphic_matcher_or_value: *const M,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const Local<Value>, M>::cast_impl_no_ignore_4::<T, U>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<MatcherValue, IsUndefinedMatcher, false, 0, (), ()> for MatcherCastImplIsUndefinedMatcher {
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut MatcherValue,
        polymorphic_matcher_or_value: IsUndefinedMatcher,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplIsUndefinedMatcher::cast_impl_value(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

impl<M: Copy, const N: usize> CastImpl<MatcherI32Vector, *const M, false, N, (), ()>
    for MatcherCastImpl<*const ConstVector<i32>, M>
where
    M: ToI32VectorMatcher<N>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut MatcherI32Vector,
        polymorphic_matcher_or_value: *const M,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const ConstVector<i32>, M>::cast_impl_no_ignore_5::<N>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<MatcherI32Vector_2, *const ElementsAreMatcher<TupleI32I32I32_5>, false, 0, (), ()>
    for MatcherCastImplI32TupleElementsAreMatcherI32VectorI32_5
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut MatcherI32Vector_2,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<TupleI32I32I32_5>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplI32TupleElementsAreMatcherI32VectorI32_5::cast_impl_i32_vector(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl
    CastImpl<
        Matcher<*const TryAbortResult, TryAbortResult>,
        *const VariadicMatcher<EqMatcher<TryAbortResult>>,
        false,
        0,
        (),
        (),
    > for MatcherCastImplVariadicMatcherTryAbortResult
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const TryAbortResult, TryAbortResult>,
        polymorphic_matcher_or_value: *const VariadicMatcher<EqMatcher<TryAbortResult>>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplVariadicMatcherTryAbortResult::cast_impl_try_abort_result(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize> CastImpl<MatcherBasicBlock, *const ElementsAreMatcher<T>, false, N, (), ()>
    for MatcherCastImpl<*const ZoneVector<*mut BasicBlock>, ElementsAreMatcher<T>>
where
    TransformTupleValuesHelper<
        T,
        CastAndAppendTransform<*const *mut BasicBlock>,
        back_insert_iterator<VectorBasicBlockPtrMatcherAllocator>,
    >: Run<*mut BasicBlock, T, Matcher<*const *mut BasicBlock, *mut BasicBlock>>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut MatcherBasicBlock,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<T>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const ZoneVector<*mut BasicBlock>, ElementsAreMatcher<T>>::cast_impl_basic_block::<N>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<MatcherNodePtrZoneVector, ContainsMatcher, false, 0, (), ()> for MatcherCastImplNodePtrContainsMatcher {
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut MatcherNodePtrZoneVector,
        polymorphic_matcher_or_value: ContainsMatcher,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplNodePtrContainsMatcher::cast_impl_node_ptr_zone_vector(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize>
    CastImpl<Matcher<*const BasicBlock, BasicBlock>, *const ElementsAreMatcher<T>, false, N, (), ()>
    for MatcherCastImpl<*const BasicBlock, ElementsAreMatcher<T>>
where
    TransformTupleValuesHelper<
        T,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    >: Run<*mut Node, T, Matcher<*const *mut Node, *mut Node>>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const BasicBlock, BasicBlock>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<T>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const BasicBlock, ElementsAreMatcher<T>>::cast_impl_node_ptr_tuple_elements_are_matcher::<N>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<Matcher<*const NodeInputs, NodeInputs>, *const ElementsAreArrayMatcher<*mut Node>, false, 0, (), ()>
    for MatcherCastImplNodePtrElementsAreArrayMatcher
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const NodeInputs, NodeInputs>,
        polymorphic_matcher_or_value: *const ElementsAreArrayMatcher<*mut Node>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplNodePtrElementsAreArrayMatcher::cast_impl_no_ignore_6::<0>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<Matcher<*const NodeInputs, NodeInputs>, *const ElementsAreMatcher<TupleNodePtrNodeNode>, false, 0, (), ()>
    for MatcherCastImplNodePtrTupleElementsAreMatcherNodeInputsNode
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const NodeInputs, NodeInputs>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<TupleNodePtrNodeNode>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplNodePtrTupleElementsAreMatcherNodeInputsNode::cast_impl_no_ignore_6::<6>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl
    CastImpl<
        Matcher<*const NodeInputs, NodeInputs>,
        *const ElementsAreMatcher<TupleNodePtrNodeNode_2>,
        false,
        0,
        (),
        (),
    > for MatcherCastImplNodePtrTupleElementsAreMatcherNodeInputsNode_2
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const NodeInputs, NodeInputs>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<TupleNodePtrNodeNode_2>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplNodePtrTupleElementsAreMatcherNodeInputsNode_2::cast_impl_no_ignore_6::<5>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl
    CastImpl<
        Matcher<*const NodeInputs, NodeInputs>,
        *const ElementsAreMatcher<TupleNodePtrNodeNode_3>,
        false,
        0,
        (),
        (),
    > for MatcherCastImplNodePtrTupleElementsAreMatcherNodeInputsNode_3
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const NodeInputs, NodeInputs>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<TupleNodePtrNodeNode_3>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplNodePtrTupleElementsAreMatcherNodeInputsNode_3::cast_impl_no_ignore_6::<4>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl
    CastImpl<
        Matcher<*const NodeInputs, NodeInputs>,
        *const ElementsAreMatcher<TupleNodePtrNodeNode_4>,
        false,
        0,
        (),
        (),
    > for MatcherCastImplNodePtrTupleElementsAreMatcherNodeInputsNode_4
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const NodeInputs, NodeInputs>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<TupleNodePtrNodeNode_4>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplNodePtrTupleElementsAreMatcherNodeInputsNode_4::cast_impl_no_ignore_6::<3>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<Matcher<*const NodeInputs, NodeInputs>, *const ElementsAreMatcherNode, false, 0, (), ()>
    for MatcherCastImpl<*const NodeInputs, ElementsAreMatcherNode>
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const NodeInputs, NodeInputs>,
        polymorphic_matcher_or_value: *const ElementsAreMatcherNode,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const NodeInputs, ElementsAreMatcherNode>::cast_impl_no_ignore_6::<2>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<Matcher<*const NodeInputs, NodeInputs>, *const ElementsAreMatcher<tuple<*mut Node>>, false, 0, (), ()>
    for MatcherCastImplNodePtrTupleElementsAreMatcherNodeInputs
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const NodeInputs, NodeInputs>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<tuple<*mut Node>>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplNodePtrTupleElementsAreMatcherNodeInputs::cast_impl_no_ignore_6::<1>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl
    CastImpl<
        Matcher<*const NodeInputs, NodeInputs>,
        *const ElementsAreMatcher<tuple<*mut rt::c_void>>,
        false,
        0,
        (),
        (),
    > for MatcherCastImplMutrtcvoid
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const NodeInputs, NodeInputs>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<tuple<*mut rt::c_void>>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImplMutrtcvoid::cast_impl_node_inputs(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

impl<T: Copy, M: Copy, const N: usize> CastImpl<Matcher<*const NodeUses, NodeUses>, T, false, N, (), ()>
    for MatcherCastImpl<*const NodeUses, M>
where
    M: ToNodeUsesMatcher<T, N>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const NodeUses, NodeUses>,
        polymorphic_matcher_or_value: T,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const NodeUses, M>::cast_impl_no_ignore_7::<T, N>(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

impl<T: Copy> CastImpl<MatcherU32BitMask, *const ElementsAreMatcher<T>, false, 0, (), ()>
    for MatcherCastImpl<*const BitMask<u32, 16>, ElementsAreMatcher<T>>
where
    ElementsAreMatcher<T>: ToU32BitMaskMatcher,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut MatcherU32BitMask,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<T>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const BitMask<u32, 16>, ElementsAreMatcher<T>>::cast_impl_tuple_elements_are_matcher(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

impl<T: Copy> CastImpl<Matcher<*const BitMaskUsize, BitMaskUsize>, *const ElementsAreMatcher<T>, false, 0, (), ()>
    for MatcherCastImpl<*const BitMaskUsize, ElementsAreMatcher<T>>
where
    ElementsAreMatcher<T>: ToUsizeBitMaskMatcher,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const BitMaskUsize, BitMaskUsize>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<T>,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const BitMaskUsize, ElementsAreMatcher<T>>::cast_impl_tuple_elements_are_matcher_2(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl CastImpl<Matcher<*const *mut Node, *mut Node>, *const *mut rt::c_void, true, 0, (), ()>
    for MatcherCastImpl<*const *mut Node, *mut rt::c_void>
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const *mut Node, *mut Node>,
        polymorphic_matcher_or_value: *const *mut rt::c_void,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const *mut Node, *mut rt::c_void>::cast_impl_node_ptr(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

impl<M: Copy> CastImpl<Matcher<*const *mut Node, *mut Node>, *const M, false, 0, (), ()>
    for MatcherCastImpl<*const *mut Node, M>
where
    M: ToNodePtrMatcher,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const *mut Node, *mut Node>,
        polymorphic_matcher_or_value: *const M,
        p2: integral_constant<bool>,
        p3: integral_constant<bool>,
    ) {
        MatcherCastImpl::<*const *mut Node, M>::cast_impl_no_ignore_8(ret, polymorphic_matcher_or_value, p2, p3)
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

pub type MatcherCastImplNodePtrMatcherContext = MatcherCastImplMatcher<*const TNode<Context>, Matcher<*mut Node>>;

pub type MatcherCastImplNodePtrMatcherInt32T = MatcherCastImplMatcher<*const TNode<Int32T>, Matcher<*mut Node>>;

pub type MatcherCastImplNodePtrMatcherIntPtrT = MatcherCastImplMatcher<*const TNode<IntPtrT>, Matcher<*mut Node>>;

pub type MatcherCastImplNodePtrMatcherObject = MatcherCastImplMatcher<*const TNode<Object>, Matcher<*mut Node>>;

pub type MatcherCastImplNodePtrMatcherSmi = MatcherCastImplMatcher<*const TNode<Smi>, Matcher<*mut Node>>;

pub type MatcherCastImplNodePtrMatcherUint32T = MatcherCastImplMatcher<*const TNode<Uint32T>, Matcher<*mut Node>>;

pub type MatcherCastImplNodePtrMatcherUintPtrT = MatcherCastImplMatcher<*const TNode<UintPtrT>, Matcher<*mut Node>>;

pub type MatcherCastImplStatus = MatcherCastImplMatcher<*const Status, Matcher<Status>>;

pub type MatcherCastImplNodePtrMatcherNode = MatcherCastImplMatcher<*const *mut Node, Matcher<*mut Node>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherCastImplImpl<T, M> {
    pub base: MatcherInterfaceVtable<T>,
    pub source_matcher: M,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherCastImplImplVtable<T, M> {
    pub destroy: unsafe fn(*mut MatcherCastImplImpl<T, M>),
    pub delete: unsafe fn(*mut MatcherCastImplImpl<T, M>),
    pub describe_to: unsafe fn(*const MatcherCastImplImpl<T, M>, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const MatcherCastImplImpl<T, M>, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const MatcherCastImplImpl<T, M>, T, *mut MatchResultListener) -> bool,
}

impl<T: Copy, U: Copy> MatcherCastImplMatcher<*const T, Matcher<U>> {
    #[inline]
    pub unsafe fn cast(ret: *mut Matcher<*const T, T>, source_matcher: *const Matcher<U>)
    where
        Matcher<*const T, T>: Construct_3<T>,
        MatcherCastImplImpl<*const T, Matcher<U>>: New<U>,
    {
        <Matcher<*const T, T> as Construct_3<T>>::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<MatcherCastImplImpl<*const T, Matcher<U>>>())
                    as *mut MatcherCastImplImpl<*const T, Matcher<U>>,
                <MatcherCastImplImpl<*const T, Matcher<U>> as New<U>>::new(source_matcher),
            ) as *const MatcherInterfaceVtable<*const T>,
        );
    }
}

impl<T: Copy, U: Copy> Cast<Matcher<*const T, T>, *const Matcher<U>, false, 0, (), ()>
    for MatcherCastImplMatcher<*const T, Matcher<U>>
where
    Matcher<*const T, T>: Construct_3<T>,
    MatcherCastImplImpl<*const T, Matcher<U>>: New<U>,
{
    #[inline(always)]
    unsafe fn cast(ret: *mut Matcher<*const T, T>, source_matcher: *const Matcher<U>) {
        MatcherCastImplMatcher::<*const T, Matcher<U>>::cast(ret, source_matcher)
    }
}

pub type MatcherCastImplImplContext = MatcherCastImplImpl<*const TNode<Context>, Matcher<*mut Node>>;

pub type MatcherCastImplImplInt32T = MatcherCastImplImpl<*const TNode<Int32T>, Matcher<*mut Node>>;

pub type MatcherCastImplImplIntPtrT = MatcherCastImplImpl<*const TNode<IntPtrT>, Matcher<*mut Node>>;

pub type MatcherCastImplImplObject = MatcherCastImplImpl<*const TNode<Object>, Matcher<*mut Node>>;

pub type MatcherCastImplImplSmi = MatcherCastImplImpl<*const TNode<Smi>, Matcher<*mut Node>>;

pub type MatcherCastImplImplUint32T = MatcherCastImplImpl<*const TNode<Uint32T>, Matcher<*mut Node>>;

pub type MatcherCastImplImplUintPtrT = MatcherCastImplImpl<*const TNode<UintPtrT>, Matcher<*mut Node>>;

pub type MatcherCastImplImplStatus = MatcherCastImplImpl<*const Status, Matcher<Status>>;

pub type MatcherCastImplImplNode = MatcherCastImplImpl<*const *mut Node, Matcher<*mut Node>>;

pub type MatcherCastImplImplVtableContext = MatcherCastImplImplVtable<*const TNode<Context>, Matcher<*mut Node>>;

pub type MatcherCastImplImplVtableInt32T = MatcherCastImplImplVtable<*const TNode<Int32T>, Matcher<*mut Node>>;

pub type MatcherCastImplImplVtableIntPtrT = MatcherCastImplImplVtable<*const TNode<IntPtrT>, Matcher<*mut Node>>;

pub type MatcherCastImplImplVtableObject = MatcherCastImplImplVtable<*const TNode<Object>, Matcher<*mut Node>>;

pub type MatcherCastImplImplVtableSmi = MatcherCastImplImplVtable<*const TNode<Smi>, Matcher<*mut Node>>;

pub type MatcherCastImplImplVtableUint32T = MatcherCastImplImplVtable<*const TNode<Uint32T>, Matcher<*mut Node>>;

pub type MatcherCastImplImplVtableUintPtrT = MatcherCastImplImplVtable<*const TNode<UintPtrT>, Matcher<*mut Node>>;

pub type MatcherCastImplImplVtableStatus = MatcherCastImplImplVtable<*const Status, Matcher<Status>>;

pub type MatcherCastImplImplVtableNode = MatcherCastImplImplVtable<*const *mut Node, Matcher<*mut Node>>;

pub trait New<T>: Sized {
    unsafe fn new(source_matcher: *const Matcher<T>) -> Self;
}

#[cfg(feature = "unittests")]
impl New<*mut Node> for MatcherCastImplImplContext {
    #[inline(always)]
    unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self { MatcherCastImplImplContext::new(source_matcher) }
}

#[cfg(feature = "unittests")]
impl New<*mut Node> for MatcherCastImplImplInt32T {
    #[inline(always)]
    unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self { MatcherCastImplImplInt32T::new(source_matcher) }
}

#[cfg(feature = "unittests")]
impl New<*mut Node> for MatcherCastImplImplIntPtrT {
    #[inline(always)]
    unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self { MatcherCastImplImplIntPtrT::new(source_matcher) }
}

#[cfg(feature = "unittests")]
impl New<*mut Node> for MatcherCastImplImplObject {
    #[inline(always)]
    unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self { MatcherCastImplImplObject::new(source_matcher) }
}

#[cfg(feature = "unittests")]
impl New<*mut Node> for MatcherCastImplImplSmi {
    #[inline(always)]
    unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self { MatcherCastImplImplSmi::new(source_matcher) }
}

#[cfg(feature = "unittests")]
impl New<*mut Node> for MatcherCastImplImplUint32T {
    #[inline(always)]
    unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self { MatcherCastImplImplUint32T::new(source_matcher) }
}

#[cfg(feature = "unittests")]
impl New<*mut Node> for MatcherCastImplImplUintPtrT {
    #[inline(always)]
    unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self {
        MatcherCastImplImplUintPtrT::new(source_matcher)
    }
}

#[cfg(feature = "unittests")]
impl New<Status> for MatcherCastImplImplStatus {
    #[inline(always)]
    unsafe fn new(source_matcher: *const Matcher<Status>) -> Self { MatcherCastImplImplStatus::new(source_matcher) }
}

#[cfg(feature = "unittests")]
impl New<*mut Node> for MatcherCastImplImplNode {
    #[inline(always)]
    unsafe fn new(source_matcher: *const Matcher<*mut Node>) -> Self { MatcherCastImplImplNode::new(source_matcher) }
}

/// This even more specialized version is used for efficiently casting
/// a matcher to its own type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherCastImplMatcher_2<T, M> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, M)>,
}

pub type MatcherCastImplI32Matcher = MatcherCastImplMatcher_2<*const i32, Matcher<*const i32, i32>>;

pub type MatcherCastImplStringMatcher = MatcherCastImplMatcher_2<*const basic_string<i8>, MatcherString>;

pub type MatcherCastImplU8Matcher = MatcherCastImplMatcher_2<*const u8, Matcher<*const u8, u8>>;

pub type MatcherCastImplU32Matcher = MatcherCastImplMatcher_2<*const u32, Matcher<*const u32, u32>>;

pub type MatcherCastImplBasicBlockPtrMatcher =
    MatcherCastImplMatcher_2<*const *mut BasicBlock, Matcher<*const *mut BasicBlock, *mut BasicBlock>>;

pub type MatcherCastImplNodePtrMatcherNode_2 = MatcherCastImplMatcher_2<*mut Node, Matcher<*mut Node>>;

pub type MatcherCastImplNodePtrMatcherNode_3 =
    MatcherCastImplMatcher_2<*const *mut Node, Matcher<*const *mut Node, *mut Node>>;

impl<T: Copy, M: Copy> MatcherCastImplMatcher_2<T, M> {
    #[inline]
    pub unsafe fn cast(ret: *mut M, matcher: *const M)
    where
        M: modules_fuzztest::New<*const M, false, (), (), (), false>,
    {
        *ret = <M as modules_fuzztest::New<*const M, false, (), (), (), false>>::new(matcher);
    }
}

impl<M: Copy, T: Copy> Cast<M, *const M, false, 0, (), ()> for MatcherCastImplMatcher_2<T, M>
where
    M: modules_fuzztest::New<*const M, false, (), (), (), false>,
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
pub struct MatcherBaseImpl<Derived, T = *const i8> {
    pub params: tuple<T>,
    pub _of: std::marker::PhantomData<Derived>,
}

#[cfg(feature = "unittests")]
pub type MatcherBaseImplF64 = MatcherBaseImpl<BitEqMatcherP<f64>, f64>;

#[cfg(feature = "unittests")]
pub type MatcherBaseImplF32 = MatcherBaseImpl<BitEqMatcherP<f32>, f32>;

impl<Derived: Copy, T: Copy> MatcherBaseImpl<Derived, T> {
    /// Mark the constructor explicit for single argument T to avoid implicit
    /// conversions.
    #[inline]
    pub unsafe fn new(params: T) -> Self {
        Self { params: tuple::<T>::from_u_2(params), _of: std::marker::PhantomData }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_value_local_matcher<U: Copy>(ret: *mut MatcherValue, this: *const Self)
    where
        U: gmock_support::New<T>,
    {
        // NOLINT(runtime/explicit)
        Self::apply::<*const Local<Value>, Local<Value>, U>(ret, this, IntegerSequenceUsize { _empty: 0 });
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn apply<F: Copy, U: Copy, V: Copy>(ret: *mut Matcher<F, U>, this: *const Self, p1: IntegerSequenceUsize)
    where
        Matcher<F, U>: Construct_7<U>,
        V: gmock_support::New<T>,
    {
        <Matcher<F, U> as Construct_7<U>>::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<V>()) as *mut V,
                <V as gmock_support::New<T>>::new(*get_t::<T>(&raw const (*this).params)),
            ) as *const MatcherInterfaceVtable<*const U>,
        );
    }
}

/// In order to be safe and clear, casting between different matcher
/// types is done explicitly via matcher_cast<T>(m), which takes a
/// matcher m and returns a Matcher<T>.  It compiles only when T can be
/// statically converted to the argument type of m.
#[inline]
pub unsafe fn matcher_cast<T: Copy, U: Copy, V: Copy, const N: bool, const M: usize, W: Copy, X: Copy>(
    ret: *mut T,
    matcher: U,
) where
    V: Cast<T, U, N, M, W, X>,
{
    <V as Cast<T, U, N, M, W, X>>::cast(ret, matcher);
}

/// This overload handles polymorphic matchers and values only since
/// monomorphic matchers are handled by the next one.
#[inline]
pub unsafe fn safe_matcher_cast<T: Copy, U: Copy, V: Copy, M: Copy, const N: bool, const K: usize, W: Copy, X: Copy>(
    ret: *mut T,
    polymorphic_matcher_or_value: U,
) where
    MatcherCastImpl<*const V, M>: CastImpl<T, U, N, K, W, X>,
{
    matcher_cast::<T, U, MatcherCastImpl<*const V, M>, N, K, W, X>(ret, polymorphic_matcher_or_value);
}

pub trait SafeMatcherCast<T, T_2, M, const N: usize, U>: Sized {
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: T);
}

impl<T: Copy, U: Copy, V: Copy> SafeMatcherCast<*const PolymorphicMatcher<T>, *const U, PolymorphicMatcher<T>, 0, ()>
    for *mut V
where
    MatcherCastImpl<*const U, PolymorphicMatcher<T>>: CastImpl<V, *const PolymorphicMatcher<T>, false, 0, (), ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const PolymorphicMatcher<T>) {
        safe_matcher_cast::<V, *const PolymorphicMatcher<T>, U, PolymorphicMatcher<T>, false, 0, (), ()>(
            ret,
            polymorphic_matcher_or_value,
        )
    }
}

#[cfg(feature = "unittests")]
impl SafeMatcherCast<f64, *const f64, f64, 0, ()> for *mut Matcher<*const f64, f64> {
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: f64) {
        safe_matcher_cast::<Matcher<*const f64, f64>, f64, f64, f64, true, 0, (), ()>(ret, polymorphic_matcher_or_value)
    }
}

impl<T: Copy> SafeMatcherCast<i32, *const T, i32, 0, ()> for *mut Matcher<*const T, T>
where
    MatcherCastImpl<*const T, i32>: CastImpl<Matcher<*const T, T>, i32, true, 0, (), ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: i32) {
        safe_matcher_cast::<Matcher<*const T, T>, i32, T, i32, true, 0, (), ()>(ret, polymorphic_matcher_or_value)
    }
}

#[cfg(feature = "unittests")]
impl SafeMatcherCast<*const BitEqMatcherP<f64>, *const f64, BitEqMatcherP<f64>, 0, ()>
    for *mut Matcher<*const f64, f64>
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const BitEqMatcherP<f64>) {
        safe_matcher_cast::<
            Matcher<*const f64, f64>,
            *const BitEqMatcherP<f64>,
            f64,
            BitEqMatcherP<f64>,
            false,
            0,
            (),
            (),
        >(ret, polymorphic_matcher_or_value)
    }
}

#[cfg(feature = "unittests")]
impl SafeMatcherCast<IsNaNMatcher, *const f64, IsNaNMatcher, 0, ()> for *mut Matcher<*const f64, f64> {
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: IsNaNMatcher) {
        safe_matcher_cast::<Matcher<*const f64, f64>, IsNaNMatcher, f64, IsNaNMatcher, false, 0, (), ()>(
            ret,
            polymorphic_matcher_or_value,
        )
    }
}

#[cfg(feature = "unittests")]
impl SafeMatcherCast<*const FloatingEqMatcher, *const f64, FloatingEqMatcher, 0, ()> for *mut Matcher<*const f64, f64> {
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const FloatingEqMatcher) {
        safe_matcher_cast::<Matcher<*const f64, f64>, *const FloatingEqMatcher, f64, FloatingEqMatcher, false, 0, (), ()>(
            ret,
            polymorphic_matcher_or_value,
        )
    }
}

impl<T: Copy, U: Copy> SafeMatcherCast<*const VariadicMatcher<T>, *const U, VariadicMatcher<T>, 0, ()>
    for *mut Matcher<*const U, U>
where
    MatcherCastImpl<*const U, VariadicMatcher<T>>:
        CastImpl<Matcher<*const U, U>, *const VariadicMatcher<T>, false, 0, (), ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const VariadicMatcher<T>) {
        safe_matcher_cast::<Matcher<*const U, U>, *const VariadicMatcher<T>, U, VariadicMatcher<T>, false, 0, (), ()>(
            ret,
            polymorphic_matcher_or_value,
        )
    }
}

#[cfg(feature = "unittests")]
impl
    SafeMatcherCast<
        *const UnorderedElementsAreArrayMatcher,
        *const MapI32UseCounterFeature,
        UnorderedElementsAreArrayMatcher,
        0,
        (),
    > for *mut Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature>
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const UnorderedElementsAreArrayMatcher) {
        safe_matcher_cast::<
            Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature>,
            *const UnorderedElementsAreArrayMatcher,
            MapI32UseCounterFeature,
            UnorderedElementsAreArrayMatcher,
            false,
            0,
            (),
            (),
        >(ret, polymorphic_matcher_or_value)
    }
}

impl<T: Copy, U: Copy> SafeMatcherCast<*const ElementsAreArrayMatcher<T>, *const U, ElementsAreArrayMatcher<T>, 0, ()>
    for *mut Matcher<*const U, U>
where
    MatcherCastImpl<*const U, ElementsAreArrayMatcher<T>>:
        CastImpl<Matcher<*const U, U>, *const ElementsAreArrayMatcher<T>, false, 0, (), ()>,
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
            (),
        >(ret, polymorphic_matcher_or_value)
    }
}

impl<T: Copy, U: Copy, const N: usize>
    SafeMatcherCast<*const ElementsAreMatcher<T>, *const U, ElementsAreMatcher<T>, N, ()> for *mut Matcher<*const U, U>
where
    MatcherCastImpl<*const U, ElementsAreMatcher<T>>:
        CastImpl<Matcher<*const U, U>, *const ElementsAreMatcher<T>, false, N, (), ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const ElementsAreMatcher<T>) {
        safe_matcher_cast::<
            Matcher<*const U, U>,
            *const ElementsAreMatcher<T>,
            U,
            ElementsAreMatcher<T>,
            false,
            N,
            (),
            (),
        >(ret, polymorphic_matcher_or_value)
    }
}

impl SafeMatcherCast<*const basic_string<i8>, *const basic_string<i8>, basic_string<i8>, 0, ()> for *mut MatcherString {
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const basic_string<i8>) {
        safe_matcher_cast::<MatcherString, *const basic_string<i8>, basic_string<i8>, basic_string<i8>, true, 0, (), ()>(
            ret,
            polymorphic_matcher_or_value,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy> SafeMatcherCast<*const EqMatcher<T>, *const U, EqMatcher<T>, 0, ()> for *mut V
where
    MatcherCastImpl<*const U, EqMatcher<T>>: CastImpl<V, *const EqMatcher<T>, false, 0, (), ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const EqMatcher<T>) {
        safe_matcher_cast::<V, *const EqMatcher<T>, U, EqMatcher<T>, false, 0, (), ()>(
            ret,
            polymorphic_matcher_or_value,
        )
    }
}

#[cfg(feature = "unittests")]
impl SafeMatcherCast<*const IsInt32MatcherP, *const Local<Value>, IsInt32MatcherP, 0, ()> for *mut MatcherValue {
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const IsInt32MatcherP) {
        safe_matcher_cast::<
            MatcherValue,
            *const IsInt32MatcherP,
            Local<Value>,
            IsInt32MatcherP,
            false,
            0,
            i32,
            IsInt32MatcherPGmockImpl,
        >(ret, polymorphic_matcher_or_value)
    }
}

#[cfg(feature = "unittests")]
impl SafeMatcherCast<*const IsStringMatcherP, *const Local<Value>, IsStringMatcherP, 0, ()> for *mut MatcherValue {
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const IsStringMatcherP) {
        safe_matcher_cast::<
            MatcherValue,
            *const IsStringMatcherP,
            Local<Value>,
            IsStringMatcherP,
            false,
            0,
            *const i8,
            IsStringMatcherPGmockImpl,
        >(ret, polymorphic_matcher_or_value)
    }
}

#[cfg(feature = "unittests")]
impl SafeMatcherCast<IsUndefinedMatcher, *const Local<Value>, IsUndefinedMatcher, 0, ()> for *mut MatcherValue {
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: IsUndefinedMatcher) {
        safe_matcher_cast::<MatcherValue, IsUndefinedMatcher, Local<Value>, IsUndefinedMatcher, false, 0, (), ()>(
            ret,
            polymorphic_matcher_or_value,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> SafeMatcherCast<ContainsMatcher, *const T, ContainsMatcher, 0, ()> for *mut Matcher<*const T, T>
where
    MatcherCastImpl<*const T, ContainsMatcher>: CastImpl<Matcher<*const T, T>, ContainsMatcher, false, 0, (), ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: ContainsMatcher) {
        safe_matcher_cast::<Matcher<*const T, T>, ContainsMatcher, T, ContainsMatcher, false, 0, (), ()>(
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
    TransformTupleValuesHelper<
        T,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    >: Run<*mut Node, T, Matcher<*const *mut Node, *mut Node>>,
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
            (),
        >(ret, polymorphic_matcher_or_value)
    }
}

#[cfg(feature = "unittests")]
impl SafeMatcherCast<*mut Node, *const *mut Node, *mut Node, 0, ()> for *mut Matcher<*const *mut Node, *mut Node> {
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *mut Node) {
        safe_matcher_cast::<Matcher<*const *mut Node, *mut Node>, *mut Node, *mut Node, *mut Node, true, 0, (), ()>(
            ret,
            polymorphic_matcher_or_value,
        )
    }
}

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
#[inline]
pub unsafe fn safe_matcher_cast_matcher<T: Copy, U: Copy, U_2: Copy, V: Copy>(
    ret: *mut Matcher<T, U>,
    matcher: *const Matcher<U_2>,
) where
    V: Cast<Matcher<T, U>, *const Matcher<U_2>, false, 0, (), ()>,
{
    // Enforce that T can be implicitly converted to U.
    // In case both T and U are arithmetic types, enforce that the
    // conversion is not lossy.
    matcher_cast::<Matcher<T, U>, *const Matcher<U_2>, V, false, 0, (), ()>(ret, matcher);
}

impl<T: Copy, U: Copy, V: Copy> SafeMatcherCast<*const Matcher<*mut Node>, T, *mut Node, 0, V> for *mut Matcher<T, U>
where
    V: Cast<Matcher<T, U>, *const Matcher<*mut Node>, false, 0, (), ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, matcher: *const Matcher<*mut Node>) {
        safe_matcher_cast_matcher::<T, U, *mut Node, V>(ret, matcher)
    }
}

#[cfg(feature = "unittests")]
impl SafeMatcherCast<*const Matcher<Status>, *const Status, Status, 0, ()> for *mut Matcher<*const Status, Status> {
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, matcher: *const Matcher<Status>) {
        safe_matcher_cast_matcher::<*const Status, Status, Status, MatcherCastImplStatus>(ret, matcher)
    }
}

/// If the explanation is not empty, prints it to the ostream.
#[inline]
pub unsafe fn print_if_not_empty(explanation: *const basic_string<i8>, os: *mut basic_ostream) {
    if !<basic_string<i8>>::empty(explanation) && !os.is_null() {
        print_string(print_str(os, c", ".as_ptr()), explanation);
    }
}

pub trait MatchPrintAndExplain<Value>: Sized {
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<Self, Value>,
        listener: *mut MatchResultListener,
    ) -> bool;
}

/// Matches the value against the given matcher, prints the value and explains
/// the match result to the listener. Returns the match result.
/// 'listener' must not be NULL.
/// Value cannot be passed by const reference, because some matchers take a
/// non-const argument.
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
    universal_print_2::<Value>(value, MatchResultListener::stream(listener));
    {
        rt::temp!(t, basic_string<i8>);
        StringMatchResultListener::str(t.p(), inner_listener);
        print_if_not_empty(t.live(), MatchResultListener::stream(listener));
    }
    match_
}

pub unsafe fn match_print_and_explain_const_2<Value: Copy>(
    value: *const Value,
    matcher: *const Matcher<*const Value, Value>,
    listener: *mut MatchResultListener,
) -> bool
where
    basic_ostream: Shl<Value>,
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
        rt::temp!(t, basic_string<i8>);
        StringMatchResultListener::str(t.p(), inner_listener);
        print_if_not_empty(t.live(), MatchResultListener::stream(listener));
    }
    match_
}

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
    universal_print_3::<*const Value, T>(value, MatchResultListener::stream(listener));
    {
        rt::temp!(t, basic_string<i8>);
        StringMatchResultListener::str(t.p(), inner_listener);
        print_if_not_empty(t.live(), MatchResultListener::stream(listener));
    }
    match_
}

pub unsafe fn match_print_and_explain_t_node_const<T: Copy>(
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
    universal_print_3::<TNode<T>, UniversalPrinter>(*value, MatchResultListener::stream(listener));
    {
        rt::temp!(t, basic_string<i8>);
        StringMatchResultListener::str(t.p(), inner_listener);
        print_if_not_empty(t.live(), MatchResultListener::stream(listener));
    }
    match_
}

#[cfg(feature = "unittests")]
impl MatchPrintAndExplain<*mut i8> for *const *mut i8 {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<*const *mut i8, *mut i8>,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain_i8(value, matcher, listener)
    }
}

impl MatchPrintAndExplain<EmbedderStackState> for *const EmbedderStackState {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<*const EmbedderStackState, EmbedderStackState>,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain_const::<EmbedderStackState>(value, matcher, listener)
    }
}

impl MatchPrintAndExplain<Local<Value>> for *const Local<Value> {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const MatcherValue,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain_const::<Local<Value>>(value, matcher, listener)
    }
}

impl MatchPrintAndExplain<TryAbortResult> for *const TryAbortResult {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<*const TryAbortResult, TryAbortResult>,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain_const::<TryAbortResult>(value, matcher, listener)
    }
}

#[cfg(feature = "unittests")]
impl MatchPrintAndExplain<f64> for *const f64 {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<*const f64, f64>,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain_f64(value, matcher, listener)
    }
}

impl MatchPrintAndExplain<i32> for *const i32 {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<*const i32, i32>,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain_const_2::<i32>(value, matcher, listener)
    }
}

impl MatchPrintAndExplain<usize> for *const usize {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<*const usize, usize>,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain_const_2::<usize>(value, matcher, listener)
    }
}

#[cfg(feature = "unittests")]
impl MatchPrintAndExplain<MapI32UseCounterFeature> for *const MapI32UseCounterFeature {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature>,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain::<MapI32UseCounterFeature, UniversalPrinter>(value, matcher, listener)
    }
}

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
impl MatchPrintAndExplain<UnorderedSetString> for *const UnorderedSetString {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<*const UnorderedSetString, UnorderedSetString>,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain::<UnorderedSetString, UniversalPrinter>(value, matcher, listener)
    }
}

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
impl MatchPrintAndExplain<[u32; 4]> for *const [u32; 4] {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const MatcherU32Array,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain::<[u32; 4], UniversalPrinterU32>(value, matcher, listener)
    }
}

#[cfg(feature = "unittests")]
impl MatchPrintAndExplain<ConstVector<i32>> for *const ConstVector<i32> {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const MatcherI32Vector,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain::<ConstVector<i32>, UniversalPrinter>(value, matcher, listener)
    }
}

#[cfg(feature = "unittests")]
impl MatchPrintAndExplain<Vector<i32>> for *const Vector<i32> {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const MatcherI32Vector_2,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain::<Vector<i32>, UniversalPrinter>(value, matcher, listener)
    }
}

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

impl MatchPrintAndExplain<BasicBlock> for *const BasicBlock {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<*const BasicBlock, BasicBlock>,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain::<BasicBlock, UniversalPrinter>(value, matcher, listener)
    }
}

#[cfg(feature = "unittests")]
impl MatchPrintAndExplain<NodeInputs> for *const NodeInputs {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<*const NodeInputs, NodeInputs>,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain::<NodeInputs, UniversalPrinter>(value, matcher, listener)
    }
}

#[cfg(feature = "unittests")]
impl MatchPrintAndExplain<NodeUses> for *const NodeUses {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<*const NodeUses, NodeUses>,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain::<NodeUses, UniversalPrinter>(value, matcher, listener)
    }
}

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
impl MatchPrintAndExplain<UniquePtrTask> for *const UniquePtrTask {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<*const UniquePtrTask, UniquePtrTask>,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain_task(value, matcher, listener)
    }
}

impl<T: Copy> MatchPrintAndExplain<TNode<T>> for *const TNode<T> {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<*const TNode<T>, TNode<T>>,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain_t_node_const::<T>(value, matcher, listener)
    }
}

#[cfg(feature = "unittests")]
impl MatchPrintAndExplain<Status> for *const Status {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<*const Status, Status>,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain_status(value, matcher, listener)
    }
}

#[cfg(feature = "unittests")]
impl MatchPrintAndExplain<*mut Node> for *const *mut Node {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: *const Matcher<*const *mut Node, *mut Node>,
        listener: *mut MatchResultListener,
    ) -> bool {
        match_print_and_explain_node(value, matcher, listener)
    }
}

/// An internal helper class for doing compile-time loop on a tuple's
/// fields.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TuplePrefix<const N: usize> {
    pub _empty: u8,
}

impl TuplePrefix<1> {
    /// TuplePrefix<N>::Matches(matcher_tuple, value_tuple) returns true
    /// if and only if the first N fields of matcher_tuple matches
    /// the first N fields of value_tuple, respectively.
    #[inline]
    pub unsafe fn matches_matcher_tuple<T: Copy>(
        matcher_tuple: *const tuple<Matcher<T>>,
        value_tuple: *const tuple<T>,
    ) -> bool {
        TuplePrefix0::matches::<*const tuple<Matcher<T>>, *const tuple<T>>(matcher_tuple, value_tuple)
            && <MatcherBase<T>>::matches(
                get_t::<Matcher<T>>(matcher_tuple) as *const MatcherBase<T>,
                get_t::<T>(value_tuple),
            )
    }

    /// TuplePrefix<N>::ExplainMatchFailuresTo(matchers, values, os)
    /// describes failures in matching the first N fields of matchers
    /// against the first N fields of values.  If there is no failure,
    /// nothing will be streamed to os.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_failures_to_matcher_tuple<T: Copy>(
        matchers: *const tuple<Matcher<T>>,
        values: *const tuple<T>,
        os: *mut basic_ostream,
    ) where
        Matcher<T>: rt::Destroy + modules_fuzztest::New<*const Matcher<T>, false, (), (), (), false>,
        MatcherBase<T>: DescribeTo_5,
    {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<T>,
            matcher = <Matcher<T> as modules_fuzztest::New<*const Matcher<T>, false, (), (), (), false>>::new(get_t::<
                Matcher<T>,
            >(
                matchers
            ))
        );
        let value = get_t::<T>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<T>>::match_and_explain(&raw const matcher.base, value, listener as *mut MatchResultListener) {
            print_str(basic_ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            <MatcherBase<T> as DescribeTo_5>::describe_to(get_t::<Matcher<T>>(matchers) as *const MatcherBase<T>, os);
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_2::<T>(value, os);
            {
                rt::temp!(t, basic_string<i8>);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_failures_to_unique_ptr_matcher_tuple<T: Copy>(
        matchers: *const tuple_2<
            Matcher<unique_ptr<T, default_delete<T>>>,
            Matcher<*const SourceLocation, SourceLocation>,
        >,
        values: *const tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>,
        os: *mut basic_ostream,
    ) where
        Matcher<unique_ptr<T, default_delete<T>>>: rt::Destroy
            + modules_fuzztest::New<*const Matcher<unique_ptr<T, default_delete<T>>>, false, (), (), (), false>,
        MatcherBase<unique_ptr<T, default_delete<T>>>: DescribeTo_4,
    {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<unique_ptr<T, default_delete<T>>>,
            matcher = <Matcher<unique_ptr<T, default_delete<T>>> as modules_fuzztest::New<
                *const Matcher<unique_ptr<T, default_delete<T>>>,
                false,
                (),
                (),
                (),
                false,
            >>::new(get_t_0_tuple_2::<
                Matcher<unique_ptr<T, default_delete<T>>>,
                Matcher<*const SourceLocation, SourceLocation>,
            >(matchers))
        );
        let value = get_t_0_tuple_2::<unique_ptr<T, default_delete<T>>, *const SourceLocation>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<unique_ptr<T, default_delete<T>>>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(basic_ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            <MatcherBase<unique_ptr<T, default_delete<T>>> as DescribeTo_4>::describe_to(
                get_t_0_tuple_2::<
                    Matcher<unique_ptr<T, default_delete<T>>>,
                    Matcher<*const SourceLocation, SourceLocation>,
                >(matchers) as *const MatcherBase<unique_ptr<T, default_delete<T>>>,
                os,
            );
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_5::<unique_ptr<T, default_delete<T>>, T, default_delete<T>>(value, os);
            {
                rt::temp!(t, basic_string<i8>);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_failures_to<T: Copy, U: Copy>(
        matchers: *const tuple_2<Matcher<*mut T>, Matcher<U>>,
        values: *const tuple_2<*mut T, U>,
        os: *mut basic_ostream,
    ) where
        Matcher<*mut T>: rt::Destroy + modules_fuzztest::New<*const Matcher<*mut T>, false, (), (), (), false>,
        MatcherBase<*mut T>: DescribeTo_3,
    {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<*mut T>,
            matcher = <Matcher<*mut T> as modules_fuzztest::New<*const Matcher<*mut T>, false, (), (), (), false>>::new(
                get_t_0_tuple_2::<Matcher<*mut T>, Matcher<U>>(matchers)
            )
        );
        let value = get_t_0_tuple_2::<*mut T, U>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<*mut T>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(basic_ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            <MatcherBase<*mut T> as DescribeTo_3>::describe_to(
                get_t_0_tuple_2::<Matcher<*mut T>, Matcher<U>>(matchers) as *const MatcherBase<*mut T>,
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
                rt::temp!(t, basic_string<i8>);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_failures_to_ptr_matcher_tuple<T: Copy>(
        matchers: *const tuple<Matcher<*mut T>>,
        values: *const tuple<*mut T>,
        os: *mut basic_ostream,
    ) where
        Matcher<*mut T>: rt::Destroy + modules_fuzztest::New<*const Matcher<*mut T>, false, (), (), (), false>,
        MatcherBase<*mut T>: DescribeTo_3,
    {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<*mut T>,
            matcher = <Matcher<*mut T> as modules_fuzztest::New<*const Matcher<*mut T>, false, (), (), (), false>>::new(
                get_t::<Matcher<*mut T>>(matchers)
            )
        );
        let value = get_t::<*mut T>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<*mut T>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(basic_ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            <MatcherBase<*mut T> as DescribeTo_3>::describe_to(
                get_t::<Matcher<*mut T>>(matchers) as *const MatcherBase<*mut T>,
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
                rt::temp!(t, basic_string<i8>);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }
}

impl<const N: usize> TuplePrefix<N> {
    #[inline]
    pub unsafe fn matches<T: Copy, U: Copy, V: Copy, W: Copy, X: Copy, const M: usize, Y: Copy, Z: Copy>(
        matcher_tuple: *const tuple_2<Matcher<T>, Matcher<U, V>>,
        value_tuple: *const tuple_2<T, U>,
    ) -> bool
    where
        W: Matches<
                *const tuple_2<Matcher<T>, Matcher<U, V>>,
                *const tuple_2<T, U>,
                tuple_2<Matcher<T>, Matcher<U, V>>,
                tuple_2<T, U>,
                Y,
                Z,
                0,
                (),
                (),
                0,
                (),
                (),
                0,
            >,
        *const tuple_2<Matcher<T>, Matcher<U, V>>: Get_2<*const Matcher<X>, M, Matcher<T>, Matcher<U, V>>,
        *const tuple_2<T, U>: Get_2<*const X, M, T, U>,
    {
        <W as Matches<*const tuple_2<Matcher<T>, Matcher<U, V>>, *const tuple_2<T, U>, tuple_2<Matcher<T>, Matcher<U, V>>, tuple_2<T, U>, Y, Z, 0, (), (), 0, (), (), 0>>::matches(matcher_tuple, value_tuple) && <MatcherBase<X>>::matches(<*const tuple_2<Matcher<T>, Matcher<U, V>> as Get_2<*const Matcher<X>, M, Matcher<T>, Matcher<U, V>>>::get(matcher_tuple) as *const MatcherBase<X>, <*const tuple_2<T, U> as Get_2<*const X, M, T, U>>::get(value_tuple))
    }

    #[inline]
    pub unsafe fn matches_matcher_tuple_2<
        T: Copy,
        U: Copy,
        V: Copy,
        W: Copy,
        X: Copy,
        Y: Copy,
        const M: usize,
        Z: Copy,
        T2: Copy,
        const K: usize,
        T2_2: Copy,
        T2_3: Copy,
    >(
        matcher_tuple: *const tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>,
        value_tuple: *const tuple_3<T, U, V>,
    ) -> bool
    where
        X: Matches<
                *const tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>,
                *const tuple_3<T, U, V>,
                tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>,
                tuple_3<T, U, V>,
                Z,
                T2,
                K,
                T2_2,
                T2_3,
                0,
                (),
                (),
                0,
            >,
        *const tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>:
            Get<*const Matcher<Y>, M, Matcher<T>, Matcher<U>, Matcher<V, W>>,
        *const tuple_3<T, U, V>: Get<*const Y, M, T, U, V>,
    {
        <X as Matches<
            *const tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>,
            *const tuple_3<T, U, V>,
            tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>,
            tuple_3<T, U, V>,
            Z,
            T2,
            K,
            T2_2,
            T2_3,
            0,
            (),
            (),
            0,
        >>::matches(matcher_tuple, value_tuple)
            && <MatcherBase<Y>>::matches(
                <*const tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>> as Get<
                    *const Matcher<Y>,
                    M,
                    Matcher<T>,
                    Matcher<U>,
                    Matcher<V, W>,
                >>::get(matcher_tuple) as *const MatcherBase<Y>,
                <*const tuple_3<T, U, V> as Get<*const Y, M, T, U, V>>::get(value_tuple),
            )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn matches_node<T: Copy, const M: usize, U: Copy, const K: usize, V: Copy, const L: usize, W: Copy>(
        matcher_tuple: *const TupleNodePtrMatcherNode,
        value_tuple: *const TupleNodePtrNodeNode_3,
    ) -> bool
    where
        T: Matches<
                *const TupleNodePtrMatcherNode,
                *const TupleNodePtrNodeNode_3,
                TupleNodePtrMatcherNode,
                TupleNodePtrNodeNode_3,
                U,
                V,
                K,
                W,
                (),
                L,
                (),
                (),
                0,
            >,
        *const TupleNodePtrMatcherNode: Get_3<
                *const Matcher<*mut Node>,
                M,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
            >,
        *const TupleNodePtrNodeNode_3: Get_3<*const *mut Node, M, *mut Node, *mut Node, *mut Node, *mut Node>,
    {
        <T as Matches<
            *const TupleNodePtrMatcherNode,
            *const TupleNodePtrNodeNode_3,
            TupleNodePtrMatcherNode,
            TupleNodePtrNodeNode_3,
            U,
            V,
            K,
            W,
            (),
            L,
            (),
            (),
            0,
        >>::matches(matcher_tuple, value_tuple)
            && <MatcherBase<*mut Node>>::matches(
                <*const TupleNodePtrMatcherNode as Get_3<
                    *const Matcher<*mut Node>,
                    M,
                    Matcher<*mut Node>,
                    Matcher<*mut Node>,
                    Matcher<*mut Node>,
                    Matcher<*mut Node>,
                >>::get(matcher_tuple) as *const MatcherBase<*mut Node>,
                <*const TupleNodePtrNodeNode_3 as Get_3<
                    *const *mut Node,
                    M,
                    *mut Node,
                    *mut Node,
                    *mut Node,
                    *mut Node,
                >>::get(value_tuple),
            )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_failures_to_node_node<const M: usize>(
        matchers: *const TupleNodePtrMatcherNode,
        values: *const TupleNodePtrNodeNode_3,
        os: *mut basic_ostream,
    ) where
        TuplePrefix<M>: ExplainMatchFailuresTo<TupleNodePtrMatcherNode, TupleNodePtrNodeNode_3>,
        *const TupleNodePtrMatcherNode: Get_3<
                *const Matcher<*mut Node>,
                M,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
            >,
        *const TupleNodePtrNodeNode_3: Get_3<*const *mut Node, M, *mut Node, *mut Node, *mut Node, *mut Node>,
    {
        // First, describes failures in the first N - 1 fields.
        <TuplePrefix<M> as ExplainMatchFailuresTo<TupleNodePtrMatcherNode, TupleNodePtrNodeNode_3>>::explain_match_failures_to(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<*mut Node>,
            matcher = <Matcher<*mut Node>>::new_copy(<*const TupleNodePtrMatcherNode as Get_3<
                *const Matcher<*mut Node>,
                M,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
                Matcher<*mut Node>,
            >>::get(matchers))
        );
        let value = <*const TupleNodePtrNodeNode_3 as Get_3<
            *const *mut Node,
            M,
            *mut Node,
            *mut Node,
            *mut Node,
            *mut Node,
        >>::get(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<*mut Node>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(basic_ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), N - 1), c": ".as_ptr());
            <MatcherBase<*mut Node>>::describe_to(
                <*const TupleNodePtrMatcherNode as Get_3<
                    *const Matcher<*mut Node>,
                    M,
                    Matcher<*mut Node>,
                    Matcher<*mut Node>,
                    Matcher<*mut Node>,
                    Matcher<*mut Node>,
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
    pub unsafe fn matches_unique_ptr_matcher_tuple<T: Copy>(
        matcher_tuple: *const tuple_2<
            Matcher<unique_ptr<T, default_delete<T>>>,
            Matcher<*const SourceLocation, SourceLocation>,
        >,
        value_tuple: *const tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>,
    ) -> bool {
        TuplePrefix::<1>::matches::<
            unique_ptr<T, default_delete<T>>,
            *const SourceLocation,
            SourceLocation,
            TuplePrefix0,
            unique_ptr<T, default_delete<T>>,
            0,
            (),
            (),
        >(matcher_tuple, value_tuple)
            && MatcherBase::<*const SourceLocation, SourceLocation>::matches(
                get_t_1_tuple_2::<
                    Matcher<unique_ptr<T, default_delete<T>>>,
                    Matcher<*const SourceLocation, SourceLocation>,
                >(matcher_tuple) as *const MatcherBase<*const SourceLocation, SourceLocation>,
                get_t_1_tuple_3::<unique_ptr<T, default_delete<T>>, *const SourceLocation>(value_tuple),
            )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_failures_to_unique_ptr_matcher_tuple<T: Copy>(
        matchers: *const tuple_2<
            Matcher<unique_ptr<T, default_delete<T>>>,
            Matcher<*const SourceLocation, SourceLocation>,
        >,
        values: *const tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>,
        os: *mut basic_ostream,
    ) where
        Matcher<unique_ptr<T, default_delete<T>>>: rt::Destroy
            + modules_fuzztest::New<*const Matcher<unique_ptr<T, default_delete<T>>>, false, (), (), (), false>,
        MatcherBase<unique_ptr<T, default_delete<T>>>: DescribeTo_4,
    {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<1>::explain_match_failures_to_unique_ptr_matcher_tuple::<T>(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<*const SourceLocation, SourceLocation>,
            matcher = Matcher::<*const SourceLocation, SourceLocation>::new_copy(get_t_1_tuple_2::<
                Matcher<unique_ptr<T, default_delete<T>>>,
                Matcher<*const SourceLocation, SourceLocation>,
            >(matchers))
        );
        let value = get_t_1_tuple_3::<unique_ptr<T, default_delete<T>>, *const SourceLocation>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !MatcherBase::<*const SourceLocation, SourceLocation>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(basic_ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 2 - 1), c": ".as_ptr());
            MatcherBase::<*const SourceLocation, SourceLocation>::describe_to(
                get_t_1_tuple_2::<
                    Matcher<unique_ptr<T, default_delete<T>>>,
                    Matcher<*const SourceLocation, SourceLocation>,
                >(matchers) as *const MatcherBase<*const SourceLocation, SourceLocation>,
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

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_failures_to_isolate_isolate<T: Copy>(
        matchers: *const tuple_2<Matcher<*mut Isolate>, Matcher<Local<T>>>,
        values: *const tuple_2<*mut Isolate, Local<T>>,
        os: *mut basic_ostream,
    ) where
        Matcher<Local<T>>: rt::Destroy + modules_fuzztest::New<*const Matcher<Local<T>>, false, (), (), (), false>,
        MatcherBase<Local<T>>: DescribeTo_6,
    {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::<1>::explain_match_failures_to::<Isolate, Local<T>>(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<Local<T>>,
            matcher =
                <Matcher<Local<T>> as modules_fuzztest::New<*const Matcher<Local<T>>, false, (), (), (), false>>::new(
                    get_t_1_tuple_2::<Matcher<*mut Isolate>, Matcher<Local<T>>>(matchers)
                )
        );
        let value = get_t_1_tuple_2::<*mut Isolate, Local<T>>(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !<MatcherBase<Local<T>>>::match_and_explain(
            &raw const matcher.base,
            value,
            listener as *mut MatchResultListener,
        ) {
            print_str(basic_ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 2 - 1), c": ".as_ptr());
            <MatcherBase<Local<T>> as DescribeTo_6>::describe_to(
                get_t_1_tuple_2::<Matcher<*mut Isolate>, Matcher<Local<T>>>(matchers) as *const MatcherBase<Local<T>>,
                os,
            );
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_2::<Local<T>>(value, os);
            {
                rt::temp!(t, basic_string<i8>);
                StringMatchResultListener::str(t.p(), listener);
                print_if_not_empty(t.live(), os);
            }
            print_str(os, c"\n".as_ptr());
        }
    }
}

pub trait Matches<T, U, MatcherTuple, ValueTuple, V, W, const N: usize, X, Y, const M: usize, Z, T2, const K: usize>:
    Sized
{
    unsafe fn matches(p1: T, p2: U) -> bool;
}

impl<T: Copy>
    Matches<*const tuple<Matcher<T>>, *const tuple<T>, tuple<Matcher<T>>, tuple<T>, (), (), 0, (), (), 0, (), (), 0>
    for TuplePrefix<1>
{
    #[inline(always)]
    unsafe fn matches(matcher_tuple: *const tuple<Matcher<T>>, value_tuple: *const tuple<T>) -> bool {
        TuplePrefix::<1>::matches_matcher_tuple::<T>(matcher_tuple, value_tuple)
    }
}

impl<T: Copy, U: Copy, V: Copy, const N: usize, W: Copy, X: Copy, const M: usize, Y: Copy, Z: Copy>
    Matches<
        *const tuple_2<Matcher<T>, Matcher<U, V>>,
        *const tuple_2<T, U>,
        tuple_2<Matcher<T>, Matcher<U, V>>,
        tuple_2<T, U>,
        W,
        X,
        M,
        Y,
        Z,
        0,
        (),
        (),
        0,
    > for TuplePrefix<N>
where
    W: Matches<
            *const tuple_2<Matcher<T>, Matcher<U, V>>,
            *const tuple_2<T, U>,
            tuple_2<Matcher<T>, Matcher<U, V>>,
            tuple_2<T, U>,
            Y,
            Z,
            0,
            (),
            (),
            0,
            (),
            (),
            0,
        >,
    *const tuple_2<Matcher<T>, Matcher<U, V>>: Get_2<*const Matcher<X>, M, Matcher<T>, Matcher<U, V>>,
    *const tuple_2<T, U>: Get_2<*const X, M, T, U>,
{
    #[inline(always)]
    unsafe fn matches(
        matcher_tuple: *const tuple_2<Matcher<T>, Matcher<U, V>>,
        value_tuple: *const tuple_2<T, U>,
    ) -> bool {
        TuplePrefix::<N>::matches::<T, U, V, W, X, M, Y, Z>(matcher_tuple, value_tuple)
    }
}

impl<
    T: Copy,
    U: Copy,
    V: Copy,
    W: Copy,
    const N: usize,
    X: Copy,
    Y: Copy,
    const M: usize,
    Z: Copy,
    T2: Copy,
    const K: usize,
    T2_2: Copy,
    T2_3: Copy,
>
    Matches<
        *const tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>,
        *const tuple_3<T, U, V>,
        tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>,
        tuple_3<T, U, V>,
        X,
        Y,
        M,
        Z,
        T2,
        K,
        T2_2,
        T2_3,
        0,
    > for TuplePrefix<N>
where
    X: Matches<
            *const tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>,
            *const tuple_3<T, U, V>,
            tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>,
            tuple_3<T, U, V>,
            Z,
            T2,
            K,
            T2_2,
            T2_3,
            0,
            (),
            (),
            0,
        >,
    *const tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>:
        Get<*const Matcher<Y>, M, Matcher<T>, Matcher<U>, Matcher<V, W>>,
    *const tuple_3<T, U, V>: Get<*const Y, M, T, U, V>,
{
    #[inline(always)]
    unsafe fn matches(
        matcher_tuple: *const tuple_3<Matcher<T>, Matcher<U>, Matcher<V, W>>,
        value_tuple: *const tuple_3<T, U, V>,
    ) -> bool {
        TuplePrefix::<N>::matches_matcher_tuple_2::<T, U, V, W, X, Y, M, Z, T2, K, T2_2, T2_3>(
            matcher_tuple,
            value_tuple,
        )
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy, const M: usize, U: Copy, const K: usize, V: Copy, const L: usize, W: Copy>
    Matches<
        *const TupleNodePtrMatcherNode,
        *const TupleNodePtrNodeNode_3,
        TupleNodePtrMatcherNode,
        TupleNodePtrNodeNode_3,
        T,
        U,
        M,
        V,
        W,
        K,
        (),
        (),
        L,
    > for TuplePrefix<N>
where
    T: Matches<
            *const TupleNodePtrMatcherNode,
            *const TupleNodePtrNodeNode_3,
            TupleNodePtrMatcherNode,
            TupleNodePtrNodeNode_3,
            U,
            V,
            K,
            W,
            (),
            L,
            (),
            (),
            0,
        >,
    *const TupleNodePtrMatcherNode: Get_3<
            *const Matcher<*mut Node>,
            M,
            Matcher<*mut Node>,
            Matcher<*mut Node>,
            Matcher<*mut Node>,
            Matcher<*mut Node>,
        >,
    *const TupleNodePtrNodeNode_3: Get_3<*const *mut Node, M, *mut Node, *mut Node, *mut Node, *mut Node>,
{
    #[inline(always)]
    unsafe fn matches(
        matcher_tuple: *const TupleNodePtrMatcherNode,
        value_tuple: *const TupleNodePtrNodeNode_3,
    ) -> bool {
        TuplePrefix::<N>::matches_node::<T, M, U, K, V, L, W>(matcher_tuple, value_tuple)
    }
}

pub trait ExplainMatchFailuresTo<MatcherTuple, ValueTuple>: Sized {
    unsafe fn explain_match_failures_to(
        matchers: *const MatcherTuple,
        values: *const ValueTuple,
        os: *mut basic_ostream,
    );
}

#[cfg(feature = "unittests")]
impl ExplainMatchFailuresTo<tuple<Matcher<EmbedderStackState>>, tuple<EmbedderStackState>> for TuplePrefix<1> {
    #[inline(always)]
    unsafe fn explain_match_failures_to(
        matchers: *const tuple<Matcher<EmbedderStackState>>,
        values: *const tuple<EmbedderStackState>,
        os: *mut basic_ostream,
    ) {
        TuplePrefix::<1>::explain_match_failures_to_matcher_tuple::<EmbedderStackState>(matchers, values, os)
    }
}

#[cfg(feature = "unittests")]
impl ExplainMatchFailuresTo<tuple<Matcher<GCConfig>>, tuple<GCConfig>> for TuplePrefix<1> {
    #[inline(always)]
    unsafe fn explain_match_failures_to(
        matchers: *const tuple<Matcher<GCConfig>>,
        values: *const tuple<GCConfig>,
        os: *mut basic_ostream,
    ) {
        TuplePrefix::<1>::explain_match_failures_to_matcher_tuple::<GCConfig>(matchers, values, os)
    }
}

#[cfg(feature = "unittests")]
impl ExplainMatchFailuresTo<tuple<MatcherFn>, TupleFn> for TuplePrefix<1> {
    #[inline(always)]
    unsafe fn explain_match_failures_to(
        matchers: *const tuple<MatcherFn>,
        values: *const TupleFn,
        os: *mut basic_ostream,
    ) {
        TuplePrefix::<1>::explain_match_failures_to_matcher_tuple::<FunctionRef<unsafe fn(usize) -> bool>>(
            matchers, values, os,
        )
    }
}

#[cfg(feature = "unittests")]
impl ExplainMatchFailuresTo<tuple<Matcher<f64>>, tuple<f64>> for TuplePrefix<1> {
    #[inline(always)]
    unsafe fn explain_match_failures_to(
        matchers: *const tuple<Matcher<f64>>,
        values: *const tuple<f64>,
        os: *mut basic_ostream,
    ) {
        TuplePrefix::<1>::explain_match_failures_to_f64(matchers, values, os)
    }
}

#[cfg(feature = "unittests")]
impl ExplainMatchFailuresTo<tuple<Matcher<usize>>, tuple<usize>> for TuplePrefix<1> {
    #[inline(always)]
    unsafe fn explain_match_failures_to(
        matchers: *const tuple<Matcher<usize>>,
        values: *const tuple<usize>,
        os: *mut basic_ostream,
    ) {
        TuplePrefix::<1>::explain_match_failures_to_usize(matchers, values, os)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> ExplainMatchFailuresTo<tuple<Matcher<*mut T>>, tuple<*mut T>> for TuplePrefix<1>
where
    Matcher<*mut T>: rt::Destroy + modules_fuzztest::New<*const Matcher<*mut T>, false, (), (), (), false>,
    MatcherBase<*mut T>: DescribeTo_3,
{
    #[inline(always)]
    unsafe fn explain_match_failures_to(
        matchers: *const tuple<Matcher<*mut T>>,
        values: *const tuple<*mut T>,
        os: *mut basic_ostream,
    ) {
        TuplePrefix::<1>::explain_match_failures_to_ptr_matcher_tuple::<T>(matchers, values, os)
    }
}

#[cfg(feature = "unittests")]
impl ExplainMatchFailuresTo<TupleNodePtrMatcherNode, TupleNodePtrNodeNode_3> for TuplePrefix<1> {
    #[inline(always)]
    unsafe fn explain_match_failures_to(
        matchers: *const TupleNodePtrMatcherNode,
        values: *const TupleNodePtrNodeNode_3,
        os: *mut basic_ostream,
    ) {
        TuplePrefix::<1>::explain_match_failures_to_node_1_2(matchers, values, os)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy>
    ExplainMatchFailuresTo<
        tuple_2<Matcher<unique_ptr<T, default_delete<T>>>, Matcher<*const SourceLocation, SourceLocation>>,
        tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>,
    > for TuplePrefix<2>
where
    Matcher<unique_ptr<T, default_delete<T>>>:
        rt::Destroy + modules_fuzztest::New<*const Matcher<unique_ptr<T, default_delete<T>>>, false, (), (), (), false>,
    MatcherBase<unique_ptr<T, default_delete<T>>>: DescribeTo_4,
{
    #[inline(always)]
    unsafe fn explain_match_failures_to(
        matchers: *const tuple_2<
            Matcher<unique_ptr<T, default_delete<T>>>,
            Matcher<*const SourceLocation, SourceLocation>,
        >,
        values: *const tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>,
        os: *mut basic_ostream,
    ) {
        TuplePrefix::<2>::explain_match_failures_to_unique_ptr_matcher_tuple::<T>(matchers, values, os)
    }
}

#[cfg(feature = "unittests")]
impl ExplainMatchFailuresTo<TupleU32Matcher, tuple_2<*mut Isolate, u32>> for TuplePrefix<2> {
    #[inline(always)]
    unsafe fn explain_match_failures_to(
        matchers: *const TupleU32Matcher,
        values: *const tuple_2<*mut Isolate, u32>,
        os: *mut basic_ostream,
    ) {
        TuplePrefix::<2>::explain_match_failures_to_isolate_2(matchers, values, os)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> ExplainMatchFailuresTo<tuple_2<Matcher<*mut Isolate>, Matcher<Local<T>>>, tuple_2<*mut Isolate, Local<T>>>
    for TuplePrefix<2>
where
    Matcher<Local<T>>: rt::Destroy + modules_fuzztest::New<*const Matcher<Local<T>>, false, (), (), (), false>,
    MatcherBase<Local<T>>: DescribeTo_6,
{
    #[inline(always)]
    unsafe fn explain_match_failures_to(
        matchers: *const tuple_2<Matcher<*mut Isolate>, Matcher<Local<T>>>,
        values: *const tuple_2<*mut Isolate, Local<T>>,
        os: *mut basic_ostream,
    ) {
        TuplePrefix::<2>::explain_match_failures_to_isolate_isolate::<T>(matchers, values, os)
    }
}

#[cfg(feature = "unittests")]
impl ExplainMatchFailuresTo<TupleNodePtrMatcherNode, TupleNodePtrNodeNode_3> for TuplePrefix<2> {
    #[inline(always)]
    unsafe fn explain_match_failures_to(
        matchers: *const TupleNodePtrMatcherNode,
        values: *const TupleNodePtrNodeNode_3,
        os: *mut basic_ostream,
    ) {
        TuplePrefix::<2>::explain_match_failures_to_node_node::<1>(matchers, values, os)
    }
}

#[cfg(feature = "unittests")]
impl ExplainMatchFailuresTo<TupleNodePtrMatcherNode, TupleNodePtrNodeNode_3> for TuplePrefix<3> {
    #[inline(always)]
    unsafe fn explain_match_failures_to(
        matchers: *const TupleNodePtrMatcherNode,
        values: *const TupleNodePtrNodeNode_3,
        os: *mut basic_ostream,
    ) {
        TuplePrefix::<3>::explain_match_failures_to_node_node::<2>(matchers, values, os)
    }
}

#[cfg(feature = "unittests")]
impl ExplainMatchFailuresTo<TupleNodePtrMatcherNode, TupleNodePtrNodeNode_3> for TuplePrefix<4> {
    #[inline(always)]
    unsafe fn explain_match_failures_to(
        matchers: *const TupleNodePtrMatcherNode,
        values: *const TupleNodePtrNodeNode_3,
        os: *mut basic_ostream,
    ) {
        TuplePrefix::<4>::explain_match_failures_to_node_node::<3>(matchers, values, os)
    }
}

#[cfg(feature = "unittests")]
impl ExplainMatchFailuresTo<TupleNodePtrMatcher, tuple_2<*mut Node, *mut Node>> for TuplePrefix<2> {
    #[inline(always)]
    unsafe fn explain_match_failures_to(
        matchers: *const TupleNodePtrMatcher,
        values: *const tuple_2<*mut Node, *mut Node>,
        os: *mut basic_ostream,
    ) {
        TuplePrefix::<2>::explain_match_failures_to_node_2_2(matchers, values, os)
    }
}

#[cfg(feature = "unittests")]
impl ExplainMatchFailuresTo<TupleF64Matcher, TupleF64Task> for TuplePrefix<3> {
    #[inline(always)]
    unsafe fn explain_match_failures_to(
        matchers: *const TupleF64Matcher,
        values: *const TupleF64Task,
        os: *mut basic_ostream,
    ) {
        TuplePrefix::<3>::explain_match_failures_to_task(matchers, values, os)
    }
}

#[cfg(feature = "unittests")]
impl ExplainMatchFailuresTo<TupleNodePtrMatcherU32, TupleNodePtrNodeU32> for TuplePrefix<3> {
    #[inline(always)]
    unsafe fn explain_match_failures_to(
        matchers: *const TupleNodePtrMatcherU32,
        values: *const TupleNodePtrNodeU32,
        os: *mut basic_ostream,
    ) {
        TuplePrefix::<3>::explain_match_failures_to_node_3(matchers, values, os)
    }
}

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

impl<T: Copy, U: Copy, V: Copy, W: Copy> Matches<T, U, V, W, (), (), 0, (), (), 0, (), (), 0> for TuplePrefix0 {
    #[inline(always)]
    unsafe fn matches(p1: T, p2: U) -> bool { TuplePrefix0::matches::<T, U>(p1, p2) }
}

/// TupleMatches(matcher_tuple, value_tuple) returns true if and only if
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
    const N: usize,
    Y: Copy,
    Z: Copy,
    const M: usize,
    T2: Copy,
    T2_2: Copy,
    const K: usize,
>(
    matcher_tuple: T,
    value_tuple: U,
) -> bool
where
    V: Matches<T, U, MatcherTuple, ValueTuple, W, X, N, Y, Z, M, T2, T2_2, K>,
{
    // Makes sure that matcher_tuple and value_tuple have the same
    // number of fields.
    <V as Matches<T, U, MatcherTuple, ValueTuple, W, X, N, Y, Z, M, T2, T2_2, K>>::matches(matcher_tuple, value_tuple)
}

pub trait TupleMatches<T, MatcherTuple, ValueTuple>: Sized {
    unsafe fn tuple_matches(matcher_tuple: Self, value_tuple: T) -> bool;
}

pub unsafe fn tuple_matches_unique_ptr_matcher_tuple<T: Copy>(
    matcher_tuple: *const tuple_2<
        Matcher<unique_ptr<T, default_delete<T>>>,
        Matcher<*const SourceLocation, SourceLocation>,
    >,
    value_tuple: *const tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>,
) -> bool {
    // Makes sure that matcher_tuple and value_tuple have the same
    // number of fields.
    TuplePrefix::<2>::matches_unique_ptr_matcher_tuple::<T>(matcher_tuple, value_tuple)
}

impl TupleMatches<tuple_5, tuple_5, tuple_5> for tuple_5 {
    #[inline(always)]
    unsafe fn tuple_matches(matcher_tuple: Self, value_tuple: Self) -> bool {
        tuple_matches::<tuple_5, tuple_5, TuplePrefix0, tuple_5, tuple_5, (), (), 0, (), (), 0, (), (), 0>(
            matcher_tuple,
            value_tuple,
        )
    }
}

impl<T: Copy> TupleMatches<*const tuple<T>, tuple<Matcher<T>>, tuple<T>> for *const tuple<Matcher<T>> {
    #[inline(always)]
    unsafe fn tuple_matches(matcher_tuple: Self, value_tuple: *const tuple<T>) -> bool {
        tuple_matches::<
            *const tuple<Matcher<T>>,
            *const tuple<T>,
            TuplePrefix<1>,
            tuple<Matcher<T>>,
            tuple<T>,
            (),
            (),
            0,
            (),
            (),
            0,
            (),
            (),
            0,
        >(matcher_tuple, value_tuple)
    }
}

impl<T: Copy, U: Copy> TupleMatches<*const tuple_2<*mut T, U>, tuple_2<Matcher<*mut T>, Matcher<U>>, tuple_2<*mut T, U>>
    for *const tuple_2<Matcher<*mut T>, Matcher<U>>
{
    #[inline(always)]
    unsafe fn tuple_matches(matcher_tuple: Self, value_tuple: *const tuple_2<*mut T, U>) -> bool {
        tuple_matches::<
            *const tuple_2<Matcher<*mut T>, Matcher<U>>,
            *const tuple_2<*mut T, U>,
            TuplePrefix<2>,
            tuple_2<Matcher<*mut T>, Matcher<U>>,
            tuple_2<*mut T, U>,
            TuplePrefix<1>,
            U,
            1,
            TuplePrefix0,
            *mut T,
            0,
            (),
            (),
            0,
        >(matcher_tuple, value_tuple)
    }
}

#[cfg(feature = "unittests")]
impl TupleMatches<*const TupleNodePtrNodeU32, TupleNodePtrMatcherU32, TupleNodePtrNodeU32>
    for *const TupleNodePtrMatcherU32
{
    #[inline(always)]
    unsafe fn tuple_matches(matcher_tuple: Self, value_tuple: *const TupleNodePtrNodeU32) -> bool {
        tuple_matches::<
            *const TupleNodePtrMatcherU32,
            *const TupleNodePtrNodeU32,
            TuplePrefix<3>,
            TupleNodePtrMatcherU32,
            TupleNodePtrNodeU32,
            TuplePrefix<2>,
            u32,
            2,
            TuplePrefix<1>,
            *mut Node,
            1,
            TuplePrefix0,
            *mut Node,
            0,
        >(matcher_tuple, value_tuple)
    }
}

#[cfg(feature = "unittests")]
impl TupleMatches<*const TupleNodePtrNodeNode_3, TupleNodePtrMatcherNode, TupleNodePtrNodeNode_3>
    for *const TupleNodePtrMatcherNode
{
    #[inline(always)]
    unsafe fn tuple_matches(matcher_tuple: Self, value_tuple: *const TupleNodePtrNodeNode_3) -> bool {
        tuple_matches::<
            *const TupleNodePtrMatcherNode,
            *const TupleNodePtrNodeNode_3,
            TuplePrefix<4>,
            TupleNodePtrMatcherNode,
            TupleNodePtrNodeNode_3,
            TuplePrefix<3>,
            TuplePrefix<2>,
            3,
            TuplePrefix<1>,
            TuplePrefix0,
            2,
            (),
            (),
            1,
        >(matcher_tuple, value_tuple)
    }
}

impl<T: Copy>
    TupleMatches<
        *const tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>,
        tuple_2<Matcher<unique_ptr<T, default_delete<T>>>, Matcher<*const SourceLocation, SourceLocation>>,
        tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>,
    > for *const tuple_2<Matcher<unique_ptr<T, default_delete<T>>>, Matcher<*const SourceLocation, SourceLocation>>
{
    #[inline(always)]
    unsafe fn tuple_matches(
        matcher_tuple: Self,
        value_tuple: *const tuple_2<unique_ptr<T, default_delete<T>>, *const SourceLocation>,
    ) -> bool {
        tuple_matches_unique_ptr_matcher_tuple::<T>(matcher_tuple, value_tuple)
    }
}

#[cfg(feature = "unittests")]
impl TupleMatches<*const TupleF64Task, TupleF64Matcher, TupleF64Task> for *const TupleF64Matcher {
    #[inline(always)]
    unsafe fn tuple_matches(matcher_tuple: Self, value_tuple: *const TupleF64Task) -> bool {
        gmock_matchers::tuple_matches(matcher_tuple, value_tuple)
    }
}

/// Describes failures in matching matchers against values.  If there
/// is no failure, nothing will be streamed to os.
pub unsafe fn explain_match_failure_tuple_to<MatcherTuple: Copy, ValueTuple: Copy, const N: usize>(
    matchers: *const MatcherTuple,
    values: *const ValueTuple,
    os: *mut basic_ostream,
) where
    TuplePrefix<N>: ExplainMatchFailuresTo<MatcherTuple, ValueTuple>,
{
    <TuplePrefix<N> as ExplainMatchFailuresTo<MatcherTuple, ValueTuple>>::explain_match_failures_to(
        matchers, values, os,
    );
}

/// transform_tuple_values and its helper.
///
/// TransformTupleValuesHelper hides the internal machinery that
/// transform_tuple_values uses to implement a tuple traversal.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransformTupleValuesHelper<Tuple, Func, OutIter> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Tuple, Func, OutIter)>,
}

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperString = TransformTupleValuesHelper<
    tuple<*const i8>,
    CastAndAppendTransform<*const basic_string<i8>>,
    back_insert_iterator<VectorStringMatcherAllocator>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperI32MatcherVector = TransformTupleValuesHelper<
    TupleI32I32I32_3,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperU8MatcherVector = TransformTupleValuesHelper<
    TupleI32I32I32_3,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8MatcherAllocator>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperI32MatcherAllocator = TransformTupleValuesHelper<
    TupleI32I32I32_4,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperU32 = TransformTupleValuesHelper<
    TupleI32I32I32_4,
    CastAndAppendTransform<*const u32>,
    back_insert_iterator<VectorU32MatcherAllocator>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperI32I32 = TransformTupleValuesHelper<
    TupleI32I32I32_5,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperU8 = TransformTupleValuesHelper<
    TupleI32I32I32_5,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8MatcherAllocator>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperI32Matcher = TransformTupleValuesHelper<
    tuple_2<i32, i32>,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperI32I32MatcherVector = TransformTupleValuesHelper<
    tuple<i32>,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperNodePtrMutrtcvoid = TransformTupleValuesHelper<
    tuple<*mut rt::c_void>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperBasicBlockPtrMatcher = TransformTupleValuesHelper<
    tuple_2<*mut BasicBlock, *mut BasicBlock>,
    CastAndAppendTransform<*const *mut BasicBlock>,
    back_insert_iterator<VectorBasicBlockPtrMatcherAllocator>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperBasicBlockPtr = TransformTupleValuesHelper<
    tuple<*mut BasicBlock>,
    CastAndAppendTransform<*const *mut BasicBlock>,
    back_insert_iterator<VectorBasicBlockPtrMatcherAllocator>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperNodePtrMatcherVector = TransformTupleValuesHelper<
    TupleNodePtrNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperNodePtrMatcherNodePtr = TransformTupleValuesHelper<
    TupleNodePtrNodeNode_2,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperNodePtrMatcherAllocator = TransformTupleValuesHelper<
    TupleNodePtrNodeNode_3,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperNodePtrNodeNodePtr = TransformTupleValuesHelper<
    TupleNodePtrNodeNode_4,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperNodePtrMatcherNodePtrMatcherVector = TransformTupleValuesHelper<
    tuple_2<*mut Node, *mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperNodePtrNodeNodePtrMatcherVector = TransformTupleValuesHelper<
    tuple<*mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransformTupleValuesHelperIterateOverTuple<Tuple, Func, OutIter, const REMAINING_SIZE: usize> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Tuple, Func, OutIter)>,
}

impl<T: Copy, U: Copy, V: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple<T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<V, allocator<V>>>,
        1,
    >
{
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple<T>,
        mut out: back_insert_iterator<vector<V, allocator<V>>>,
    ) -> back_insert_iterator<vector<V, allocator<V>>>
    where
        V: rt::Destroy,
        back_insert_iterator<vector<V, allocator<V>>>: Assign_2<V>,
        MatcherCastImpl<*const U, T>: CastImpl<V, T, true, 0, (), ()>,
    {
        {
            rt::temp!(t_2, V);
            CastAndAppendTransform::<*const U>::call::<V, T, T>(t_2.p(), f, *get_t::<T>(t));
            let a = t_2.live();
            <back_insert_iterator<vector<V, allocator<V>>> as Assign_2<V>>::assign(
                back_insert_iterator::<vector<V, allocator<V>>>::deref(&mut back_insert_iterator::<
                    vector<V, allocator<V>>,
                >::post_inc(
                    &raw mut out, 0
                )),
                a,
            );
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple0<
                tuple<T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<V, allocator<V>>>,
            >,
        >()
        .call(f, t, out)
    }
}

impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        1,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_tuple(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const U, U>, false, (), (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, (), ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_t_5::<T, T, T, T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign_move(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple0<
                tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
            >,
        >()
        .call(f, t, out)
    }
}

impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        2,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_tuple_2(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const U, U>, false, (), (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, (), ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_t_4_tuple::<T, T, T, T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign_move(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                1,
            >,
        >()
        .call_tuple(f, t, out)
    }
}

impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        3,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_tuple_3(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const U, U>, false, (), (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, (), ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_t_3_2::<T, T, T, T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign_move(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                2,
            >,
        >()
        .call_tuple_2(f, t, out)
    }
}

impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        4,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_tuple_4(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const U, U>, false, (), (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, (), ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_t_2_4::<T, T, T, T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign_move(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                3,
            >,
        >()
        .call_tuple_3(f, t, out)
    }
}

impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        5,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_tuple_5(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const U, U>, false, (), (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, (), ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_t_1_3::<T, T, T, T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign_move(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                4,
            >,
        >()
        .call_tuple_4(f, t, out)
    }
}

impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        6,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_tuple_6(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const U, U>, false, (), (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, (), ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_t_0_4::<T, T, T, T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign_move(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                5,
            >,
        >()
        .call_tuple_5(f, t, out)
    }
}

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
    pub unsafe fn call_tuple_7(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_4<T, T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const U, U>, false, (), (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, (), ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_t_3::<T, T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign_move(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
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
    pub unsafe fn call_tuple_8(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_4<T, T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const U, U>, false, (), (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, (), ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_t_2_tuple::<T, T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign_move(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_4<T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                1,
            >,
        >()
        .call_tuple_7(f, t, out)
    }
}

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
    pub unsafe fn call_tuple_9(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_4<T, T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const U, U>, false, (), (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, (), ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_t_1_tuple::<T, T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign_move(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_4<T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                2,
            >,
        >()
        .call_tuple_8(f, t, out)
    }
}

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
    pub unsafe fn call_tuple_10(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_4<T, T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const U, U>, false, (), (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, (), ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_t_0_tuple::<T, T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign_move(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_4<T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                3,
            >,
        >()
        .call_tuple_9(f, t, out)
    }
}

impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_3<T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        1,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_tuple_11(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_3<T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const U, U>, false, (), (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, (), ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_t_2_2::<T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign_move(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple0<
                tuple_3<T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
            >,
        >()
        .call(f, t, out)
    }
}

impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_3<T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        2,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_tuple_12(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_3<T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const U, U>, false, (), (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, (), ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(t_2.p(), f, *get_t_1::<T, T, T>(t));
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign_move(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_3<T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                1,
            >,
        >()
        .call_tuple_11(f, t, out)
    }
}

impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_3<T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        3,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_tuple_13(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_3<T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const U, U>, false, (), (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, (), ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<Matcher<*const U, U>, T, T>(
                t_2.p(),
                f,
                *get_t_0_2::<T, T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign_move(back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_3<T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                2,
            >,
        >()
        .call_tuple_12(f, t, out)
    }
}

impl<T: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_2<T, T>,
        CastAndAppendTransform<*const T>,
        back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
        1,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_tuple_14(
        self,
        f: CastAndAppendTransform<*const T>,
        t: *const tuple_2<T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>
    where
        __split_buffer<Matcher<*const T, T>>: rt::Destroy,
        Matcher<*const T, T>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const T, T>, false, (), (), (), false>,
        MatcherCastImpl<*const T, T>: CastImpl<Matcher<*const T, T>, T, true, 0, (), ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const T, T>);
            CastAndAppendTransform::<*const T>::call::<Matcher<*const T, T>, T, T>(
                t_2.p(),
                f,
                *get_t_1_tuple_2::<T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>::assign_move(back_insert_iterator::<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple0<
                tuple_2<T, T>,
                CastAndAppendTransform<*const T>,
                back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
            >,
        >()
        .call(f, t, out)
    }
}

impl<T: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_2<T, T>,
        CastAndAppendTransform<*const T>,
        back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
        2,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_tuple_15(
        self,
        f: CastAndAppendTransform<*const T>,
        t: *const tuple_2<T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>
    where
        __split_buffer<Matcher<*const T, T>>: rt::Destroy,
        Matcher<*const T, T>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const T, T>, false, (), (), (), false>,
        MatcherCastImpl<*const T, T>: CastImpl<Matcher<*const T, T>, T, true, 0, (), ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const T, T>);
            CastAndAppendTransform::<*const T>::call::<Matcher<*const T, T>, T, T>(
                t_2.p(),
                f,
                *get_t_0_tuple_2::<T, T>(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>::assign_move(back_insert_iterator::<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>::deref(&mut back_insert_iterator::<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>::post_inc(&raw mut out, 0)), a);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_2<T, T>,
                CastAndAppendTransform<*const T>,
                back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
                1,
            >,
        >()
        .call_tuple_14(f, t, out)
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

impl<T: Copy, U: Copy, V: Copy>
    TransformTupleValuesHelper<
        tuple<T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<V, allocator<V>>>,
    >
{
    /// For each member of tuple 't', taken in order, evaluates '*out++ = f(t)'.
    /// Returns the final value of 'out' in case the caller needs it.
    #[inline]
    pub unsafe fn run(
        f: CastAndAppendTransform<*const U>,
        t: *const tuple<T>,
        out: back_insert_iterator<vector<V, allocator<V>>>,
    ) -> back_insert_iterator<vector<V, allocator<V>>>
    where
        V: rt::Destroy,
        back_insert_iterator<vector<V, allocator<V>>>: Assign_2<V>,
        MatcherCastImpl<*const U, T>: CastImpl<V, T, true, 0, (), ()>,
    {
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple<T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<V, allocator<V>>>,
                1,
            >,
        >()
        .call(f, t, out)
    }
}

impl<T: Copy, U: Copy>
    TransformTupleValuesHelper<
        tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn run_cast_and_append_transform(
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
        out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const U, U>, false, (), (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, (), ()>,
    {
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                6,
            >,
        >()
        .call_tuple_6(f, t, out)
    }
}

impl<T: Copy, U: Copy>
    TransformTupleValuesHelper<
        tuple_4<T, T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn run_cast_and_append_transform_2(
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_4<T, T, T, T>,
        out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const U, U>, false, (), (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, (), ()>,
    {
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_4<T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                4,
            >,
        >()
        .call_tuple_10(f, t, out)
    }
}

impl<T: Copy, U: Copy>
    TransformTupleValuesHelper<
        tuple_3<T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn run_cast_and_append_transform_3(
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_3<T, T, T>,
        out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const U, U>, false, (), (), (), false>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, (), ()>,
    {
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_3<T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                3,
            >,
        >()
        .call_tuple_13(f, t, out)
    }
}

impl<T: Copy>
    TransformTupleValuesHelper<
        tuple_2<T, T>,
        CastAndAppendTransform<*const T>,
        back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn run_cast_and_append_transform_4(
        f: CastAndAppendTransform<*const T>,
        t: *const tuple_2<T, T>,
        out: back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>
    where
        __split_buffer<Matcher<*const T, T>>: rt::Destroy,
        Matcher<*const T, T>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const T, T>, false, (), (), (), false>,
        MatcherCastImpl<*const T, T>: CastImpl<Matcher<*const T, T>, T, true, 0, (), ()>,
    {
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_2<T, T>,
                CastAndAppendTransform<*const T>,
                back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
                2,
            >,
        >()
        .call_tuple_15(f, t, out)
    }
}

pub trait Run<T, Tuple, U>: Sized {
    unsafe fn run(
        f: CastAndAppendTransform<*const T>,
        t: *const Tuple,
        out: back_insert_iterator<vector<U, allocator<U>>>,
    ) -> back_insert_iterator<vector<U, allocator<U>>>;
}

impl<U: Copy, T: Copy, V: Copy> Run<U, tuple<T>, V>
    for TransformTupleValuesHelper<
        tuple<T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<V, allocator<V>>>,
    >
where
    V: rt::Destroy,
    back_insert_iterator<vector<V, allocator<V>>>: Assign_2<V>,
    MatcherCastImpl<*const U, T>: CastImpl<V, T, true, 0, (), ()>,
{
    #[inline(always)]
    unsafe fn run(
        f: CastAndAppendTransform<*const U>,
        t: *const tuple<T>,
        out: back_insert_iterator<vector<V, allocator<V>>>,
    ) -> back_insert_iterator<vector<V, allocator<V>>> {
        TransformTupleValuesHelper::<
            tuple<T>,
            CastAndAppendTransform<*const U>,
            back_insert_iterator<vector<V, allocator<V>>>,
        >::run(f, t, out)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy> Run<U, tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>, Matcher<*const U, U>>
    for TransformTupleValuesHelper<
        tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    >
where
    __split_buffer<Matcher<*const U, U>>: rt::Destroy,
    Matcher<*const U, U>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const U, U>, false, (), (), (), false>,
    MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, (), ()>,
{
    #[inline(always)]
    unsafe fn run(
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
        out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>> {
        TransformTupleValuesHelper::<
            tuple_9<T, T, T, T, T, T, TupleImpl1_2<T, T, T, T, T, T>>,
            CastAndAppendTransform<*const U>,
            back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        >::run_cast_and_append_transform(f, t, out)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy> Run<U, tuple_4<T, T, T, T>, Matcher<*const U, U>>
    for TransformTupleValuesHelper<
        tuple_4<T, T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    >
where
    __split_buffer<Matcher<*const U, U>>: rt::Destroy,
    Matcher<*const U, U>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const U, U>, false, (), (), (), false>,
    MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, (), ()>,
{
    #[inline(always)]
    unsafe fn run(
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_4<T, T, T, T>,
        out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>> {
        TransformTupleValuesHelper::<
            tuple_4<T, T, T, T>,
            CastAndAppendTransform<*const U>,
            back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        >::run_cast_and_append_transform_2(f, t, out)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy> Run<U, tuple_3<T, T, T>, Matcher<*const U, U>>
    for TransformTupleValuesHelper<
        tuple_3<T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    >
where
    __split_buffer<Matcher<*const U, U>>: rt::Destroy,
    Matcher<*const U, U>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const U, U>, false, (), (), (), false>,
    MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, 0, (), ()>,
{
    #[inline(always)]
    unsafe fn run(
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_3<T, T, T>,
        out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>> {
        TransformTupleValuesHelper::<
            tuple_3<T, T, T>,
            CastAndAppendTransform<*const U>,
            back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        >::run_cast_and_append_transform_3(f, t, out)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> Run<T, tuple_2<T, T>, Matcher<*const T, T>>
    for TransformTupleValuesHelper<
        tuple_2<T, T>,
        CastAndAppendTransform<*const T>,
        back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    >
where
    __split_buffer<Matcher<*const T, T>>: rt::Destroy,
    Matcher<*const T, T>: rt::Destroy + modules_fuzztest::New<*mut Matcher<*const T, T>, false, (), (), (), false>,
    MatcherCastImpl<*const T, T>: CastImpl<Matcher<*const T, T>, T, true, 0, (), ()>,
{
    #[inline(always)]
    unsafe fn run(
        f: CastAndAppendTransform<*const T>,
        t: *const tuple_2<T, T>,
        out: back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>> {
        TransformTupleValuesHelper::<
            tuple_2<T, T>,
            CastAndAppendTransform<*const T>,
            back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
        >::run_cast_and_append_transform_4(f, t, out)
    }
}

#[cfg(feature = "unittests")]
impl Run<*mut Node, TupleNodePtrNodeNode_2, Matcher<*const *mut Node, *mut Node>>
    for TransformTupleValuesHelperNodePtrMatcherNodePtr
{
    #[inline(always)]
    unsafe fn run(
        f: CastAndAppendTransform<*const *mut Node>,
        t: *const TupleNodePtrNodeNode_2,
        out: back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    ) -> back_insert_iterator<VectorNodePtrMatcherAllocator_2> {
        TransformTupleValuesHelperNodePtrMatcherNodePtr::run_node(f, t, out)
    }
}

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleString1 = TransformTupleValuesHelperIterateOverTuple<
    tuple<*const i8>,
    CastAndAppendTransform<*const basic_string<i8>>,
    back_insert_iterator<VectorStringMatcherAllocator>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_1I32MatcherVector = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_3,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_2I32MatcherVector = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_3,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_3I32MatcherVector = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_3,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_4I32MatcherVector = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_3,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
    4,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_5I32 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_3,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
    5,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_6I32 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_3,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
    6,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_1U8 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_3,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8MatcherAllocator>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_2U8 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_3,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8MatcherAllocator>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_3U8 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_3,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8MatcherAllocator>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_4U8 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_3,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8MatcherAllocator>,
    4,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_5U8 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_3,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8MatcherAllocator>,
    5,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_6U8 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_3,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8MatcherAllocator>,
    6,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_1I32Matcher = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_4,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_2I32Matcher = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_4,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_3I32Matcher = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_4,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_4I32Matcher = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_4,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
    4,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_1U32 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_4,
    CastAndAppendTransform<*const u32>,
    back_insert_iterator<VectorU32MatcherAllocator>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_2U32 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_4,
    CastAndAppendTransform<*const u32>,
    back_insert_iterator<VectorU32MatcherAllocator>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_3U32 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_4,
    CastAndAppendTransform<*const u32>,
    back_insert_iterator<VectorU32MatcherAllocator>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_4U32 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_4,
    CastAndAppendTransform<*const u32>,
    back_insert_iterator<VectorU32MatcherAllocator>,
    4,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32MatcherVector1 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_5,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32MatcherVector2 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_5,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32MatcherVector3 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_5,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleU8_1 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_5,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8MatcherAllocator>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleU8_2 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_5,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8MatcherAllocator>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleU8_3 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32_5,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8MatcherAllocator>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32MatcherAllocator1 = TransformTupleValuesHelperIterateOverTuple<
    tuple_2<i32, i32>,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32MatcherAllocator2 = TransformTupleValuesHelperIterateOverTuple<
    tuple_2<i32, i32>,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32Matcher1 = TransformTupleValuesHelperIterateOverTuple<
    tuple<i32>,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtrMatcherMutrtcvoid1 =
    TransformTupleValuesHelperIterateOverTuple<
        tuple<*mut rt::c_void>,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleBasicBlockPtrMatcherAllocator1 =
    TransformTupleValuesHelperIterateOverTuple<
        tuple_2<*mut BasicBlock, *mut BasicBlock>,
        CastAndAppendTransform<*const *mut BasicBlock>,
        back_insert_iterator<VectorBasicBlockPtrMatcherAllocator>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleBasicBlockPtrMatcherAllocator2 =
    TransformTupleValuesHelperIterateOverTuple<
        tuple_2<*mut BasicBlock, *mut BasicBlock>,
        CastAndAppendTransform<*const *mut BasicBlock>,
        back_insert_iterator<VectorBasicBlockPtrMatcherAllocator>,
        2,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleBasicBlockPtrMatcher1 = TransformTupleValuesHelperIterateOverTuple<
    tuple<*mut BasicBlock>,
    CastAndAppendTransform<*const *mut BasicBlock>,
    back_insert_iterator<VectorBasicBlockPtrMatcherAllocator>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr1NodePtr = TransformTupleValuesHelperIterateOverTuple<
    TupleNodePtrNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr2NodePtr = TransformTupleValuesHelperIterateOverTuple<
    TupleNodePtrNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr3NodePtr = TransformTupleValuesHelperIterateOverTuple<
    TupleNodePtrNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr4NodePtr = TransformTupleValuesHelperIterateOverTuple<
    TupleNodePtrNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    4,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr5NodePtr = TransformTupleValuesHelperIterateOverTuple<
    TupleNodePtrNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    5,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr6 = TransformTupleValuesHelperIterateOverTuple<
    TupleNodePtrNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    6,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr1NodePtrMatcherVector =
    TransformTupleValuesHelperIterateOverTuple<
        TupleNodePtrNodeNode_2,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr2NodePtrMatcherVector =
    TransformTupleValuesHelperIterateOverTuple<
        TupleNodePtrNodeNode_2,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
        2,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr3NodePtrMatcherVector =
    TransformTupleValuesHelperIterateOverTuple<
        TupleNodePtrNodeNode_2,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
        3,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr4NodePtrMatcherVector =
    TransformTupleValuesHelperIterateOverTuple<
        TupleNodePtrNodeNode_2,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
        4,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr5NodePtrMatcherVector =
    TransformTupleValuesHelperIterateOverTuple<
        TupleNodePtrNodeNode_2,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
        5,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr1NodePtrMatcherAllocator =
    TransformTupleValuesHelperIterateOverTuple<
        TupleNodePtrNodeNode_3,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr2NodePtrMatcherAllocator =
    TransformTupleValuesHelperIterateOverTuple<
        TupleNodePtrNodeNode_3,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
        2,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr3NodePtrMatcherAllocator =
    TransformTupleValuesHelperIterateOverTuple<
        TupleNodePtrNodeNode_3,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
        3,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr4NodePtrMatcherAllocator =
    TransformTupleValuesHelperIterateOverTuple<
        TupleNodePtrNodeNode_3,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
        4,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtrMatcherVector1 = TransformTupleValuesHelperIterateOverTuple<
    TupleNodePtrNodeNode_4,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtrMatcherVector2 = TransformTupleValuesHelperIterateOverTuple<
    TupleNodePtrNodeNode_4,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtrMatcherVector3 = TransformTupleValuesHelperIterateOverTuple<
    TupleNodePtrNodeNode_4,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtrMatcherAllocator1 =
    TransformTupleValuesHelperIterateOverTuple<
        tuple_2<*mut Node, *mut Node>,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtrMatcherAllocator2 =
    TransformTupleValuesHelperIterateOverTuple<
        tuple_2<*mut Node, *mut Node>,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
        2,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtrMatcherNode1 = TransformTupleValuesHelperIterateOverTuple<
    tuple<*mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleString0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple<*const i8>,
    CastAndAppendTransform<*const basic_string<i8>>,
    back_insert_iterator<VectorStringMatcherAllocator>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_0I32MatcherVector = TransformTupleValuesHelperIterateOverTuple0<
    TupleI32I32I32_3,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_0U8 = TransformTupleValuesHelperIterateOverTuple0<
    TupleI32I32I32_3,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8MatcherAllocator>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_0I32Matcher = TransformTupleValuesHelperIterateOverTuple0<
    TupleI32I32I32_4,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_0U32 = TransformTupleValuesHelperIterateOverTuple0<
    TupleI32I32I32_4,
    CastAndAppendTransform<*const u32>,
    back_insert_iterator<VectorU32MatcherAllocator>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32MatcherVector0 = TransformTupleValuesHelperIterateOverTuple0<
    TupleI32I32I32_5,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleU8_0 = TransformTupleValuesHelperIterateOverTuple0<
    TupleI32I32I32_5,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<VectorU8MatcherAllocator>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32MatcherAllocator0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple_2<i32, i32>,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32Matcher0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple<i32>,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<VectorI32MatcherAllocator>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtrMatcherMutrtcvoid0 =
    TransformTupleValuesHelperIterateOverTuple0<
        tuple<*mut rt::c_void>,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleBasicBlockPtrMatcherAllocator0 =
    TransformTupleValuesHelperIterateOverTuple0<
        tuple_2<*mut BasicBlock, *mut BasicBlock>,
        CastAndAppendTransform<*const *mut BasicBlock>,
        back_insert_iterator<VectorBasicBlockPtrMatcherAllocator>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleBasicBlockPtrMatcher0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple<*mut BasicBlock>,
    CastAndAppendTransform<*const *mut BasicBlock>,
    back_insert_iterator<VectorBasicBlockPtrMatcherAllocator>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr0NodePtr = TransformTupleValuesHelperIterateOverTuple0<
    TupleNodePtrNodeNode,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr0NodePtrMatcherVector =
    TransformTupleValuesHelperIterateOverTuple0<
        TupleNodePtrNodeNode_2,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr0NodePtrMatcherAllocator =
    TransformTupleValuesHelperIterateOverTuple0<
        TupleNodePtrNodeNode_3,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtrMatcherVector0 = TransformTupleValuesHelperIterateOverTuple0<
    TupleNodePtrNodeNode_4,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtrMatcherAllocator0 =
    TransformTupleValuesHelperIterateOverTuple0<
        tuple_2<*mut Node, *mut Node>,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtrMatcherNode0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple<*mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
>;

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
    pub unsafe fn match_and_explain<T: Copy>(self, p1: T, p2: *mut basic_ostream) -> bool { true }

    #[inline]
    pub unsafe fn describe_to(self, os: *mut basic_ostream) { print_str(os, c"is anything".as_ptr()); }

    #[inline]
    pub unsafe fn describe_negation_to(self, os: *mut basic_ostream) {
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
    pub unsafe fn describe_to(self, os: *mut basic_ostream) { print_str(os, c"is NULL".as_ptr()); }

    #[inline]
    pub unsafe fn describe_negation_to(self, os: *mut basic_ostream) { print_str(os, c"isn't NULL".as_ptr()); }
}

/// Polymorphic helper functions for narrow and wide string matchers.
#[inline]
pub unsafe fn case_insensitive_c_string_equals(lhs: *const i8, rhs: *const i8) -> bool {
    String::case_insensitive_c_string_equals(lhs, rhs)
}

pub trait ConstructCopy: Sized {
    unsafe fn construct_copy(this: *mut Self, p1: *const Self);
}

pub trait ConstructMove: Sized {
    unsafe fn construct_move(this: *mut Self, p1: *mut Self);
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

#[cfg(feature = "unittests")]
impl ConstructCopy for StrEqualityMatcher {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { StrEqualityMatcher::construct_copy(this, p1) }
}

#[cfg(feature = "unittests")]
impl ConstructMove for StrEqualityMatcher {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) { StrEqualityMatcher::construct_move(this, p1) }
}

#[cfg(feature = "unittests")]
impl Destroy for StrEqualityMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { StrEqualityMatcher::destroy(this) }
}

#[cfg(feature = "unittests")]
impl ConstructCopy for HasSubstrMatcher {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { HasSubstrMatcher::construct_copy(this, p1) }
}

#[cfg(feature = "unittests")]
impl ConstructMove for HasSubstrMatcher {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) { HasSubstrMatcher::construct_move(this, p1) }
}

#[cfg(feature = "unittests")]
impl Destroy for HasSubstrMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { HasSubstrMatcher::destroy(this) }
}

#[cfg(feature = "unittests")]
impl ConstructCopy for StartsWithMatcher {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { StartsWithMatcher::construct_copy(this, p1) }
}

#[cfg(feature = "unittests")]
impl ConstructMove for StartsWithMatcher {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) { StartsWithMatcher::construct_move(this, p1) }
}

#[cfg(feature = "unittests")]
impl Destroy for StartsWithMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { StartsWithMatcher::destroy(this) }
}

#[cfg(feature = "unittests")]
impl ConstructCopy for EndsWithMatcher {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { EndsWithMatcher::construct_copy(this, p1) }
}

#[cfg(feature = "unittests")]
impl ConstructMove for EndsWithMatcher {
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, p1: *mut Self) { EndsWithMatcher::construct_move(this, p1) }
}

#[cfg(feature = "unittests")]
impl Destroy for EndsWithMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { EndsWithMatcher::destroy(this) }
}

/// VariadicMatcher is used for the variadic implementation of
/// all_of(m_1, m_2, ...) and AnyOf(m_1, m_2, ...).
/// CombiningMatcher<T> is used to recursively combine the provided matchers
/// (of type Args...).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariadicMatcher<Args0> {
    pub matchers: tuple_2<Args0, Args0>,
}

impl<Args0: Copy> VariadicMatcher<Args0> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        Args0: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        tuple_2::<Args0, Args0>::destroy(&raw mut (*this).matchers);
    }

    #[inline]
    pub unsafe fn new(matchers: Args0, matchers_2: Args0) -> Self {
        Self { matchers: tuple_2::<Args0, Args0>::with_t(matchers, matchers_2) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn create_variadic_matcher<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *const Self,
        values: *mut vector<Matcher<T, U>, allocator<Matcher<T, U>>>,
        p2: integral_constant<usize>,
    ) where
        __split_buffer<Matcher<T, U>>: rt::Destroy,
        Matcher<T, U>: rt::Destroy + modules_fuzztest::New<*mut Matcher<T, U>, false, (), (), (), false>,
        *mut Matcher<T, U>: SafeMatcherCast<*const Args0, T, V, 0, W>,
    {
        {
            rt::temp!(t, Matcher<T, U>);
            <*mut Matcher<T, U> as SafeMatcherCast<*const Args0, T, V, 0, W>>::safe_matcher_cast(
                t.p(),
                get_t_0_tuple_2::<Args0, Args0>(&raw const (*this).matchers),
            );
            vector::<Matcher<T, U>, allocator<Matcher<T, U>>>::push_back_move_matcher_move(values, t.live());
        }
        Self::create_variadic_matcher_1::<T, U, V, W>(this, values, rt::zeroed!(integral_constant<usize>));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn create_variadic_matcher_1<T: Copy, U: Copy, V: Copy, W: Copy>(
        this: *const Self,
        values: *mut vector<Matcher<T, U>, allocator<Matcher<T, U>>>,
        p2: integral_constant<usize>,
    ) where
        __split_buffer<Matcher<T, U>>: rt::Destroy,
        Matcher<T, U>: rt::Destroy + modules_fuzztest::New<*mut Matcher<T, U>, false, (), (), (), false>,
        *mut Matcher<T, U>: SafeMatcherCast<*const Args0, T, V, 0, W>,
    {
        {
            rt::temp!(t, Matcher<T, U>);
            <*mut Matcher<T, U> as SafeMatcherCast<*const Args0, T, V, 0, W>>::safe_matcher_cast(
                t.p(),
                get_t_1_tuple_2::<Args0, Args0>(&raw const (*this).matchers),
            );
            vector::<Matcher<T, U>, allocator<Matcher<T, U>>>::push_back_move_matcher_move(values, t.live());
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn create_variadic_matcher_0(
        this: *const Self,
        values: *mut vector<Matcher<*const Args0, Args0>, allocator<Matcher<*const Args0, Args0>>>,
        p2: integral_constant<usize>,
    ) where
        __split_buffer<Matcher<*const Args0, Args0>>: rt::Destroy,
        Matcher<*const Args0, Args0>:
            rt::Destroy + modules_fuzztest::New<*mut Matcher<*const Args0, Args0>, false, (), (), (), false>,
        MatcherCastImpl<*const Args0, Args0>: CastImpl<Matcher<*const Args0, Args0>, Args0, true, 0, (), ()>,
    {
        {
            rt::temp!(t, Matcher<*const Args0, Args0>);
            safe_matcher_cast::<Matcher<*const Args0, Args0>, Args0, Args0, Args0, true, 0, (), ()>(
                t.p(),
                *get_t_0_tuple_2::<Args0, Args0>(&raw const (*this).matchers),
            );
            vector::<Matcher<*const Args0, Args0>, allocator<Matcher<*const Args0, Args0>>>::push_back_move_matcher_move(values, t.live());
        }
        Self::create_variadic_matcher_1_2(this, values, rt::zeroed!(integral_constant<usize>));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn create_variadic_matcher_1_2(
        this: *const Self,
        values: *mut vector<Matcher<*const Args0, Args0>, allocator<Matcher<*const Args0, Args0>>>,
        p2: integral_constant<usize>,
    ) where
        __split_buffer<Matcher<*const Args0, Args0>>: rt::Destroy,
        Matcher<*const Args0, Args0>:
            rt::Destroy + modules_fuzztest::New<*mut Matcher<*const Args0, Args0>, false, (), (), (), false>,
        MatcherCastImpl<*const Args0, Args0>: CastImpl<Matcher<*const Args0, Args0>, Args0, true, 0, (), ()>,
    {
        {
            rt::temp!(t, Matcher<*const Args0, Args0>);
            safe_matcher_cast::<Matcher<*const Args0, Args0>, Args0, Args0, Args0, true, 0, (), ()>(
                t.p(),
                *get_t_1_tuple_2::<Args0, Args0>(&raw const (*this).matchers),
            );
            vector::<Matcher<*const Args0, Args0>, allocator<Matcher<*const Args0, Args0>>>::push_back_move_matcher_move(values, t.live());
        }
    }
}

#[cfg(feature = "unittests")]
impl VariadicMatcherAnyOfMatcherImpl {
    #[inline]
    pub unsafe fn create_variadic_matcher<T: Copy, const I: usize, const N: usize>(
        this: *const Self,
        values: *mut VectorStringMatcherAllocator,
        p2: integral_constant<usize>,
    ) where
        PolymorphicMatcherMonomorphicImplVtable<T, *const basic_string<i8>>: Construct_4<T>,
        *const TupleStringHasSubstrMatcherPolymorphicMatcherStringEndsWithMatcherPolymorphicMatcher: Get_3<
                *const PolymorphicMatcher<T>,
                I,
                PolymorphicMatcher<EndsWithMatcher>,
                PolymorphicMatcher<HasSubstrMatcher>,
                PolymorphicMatcher<HasSubstrMatcher>,
                PolymorphicMatcher<HasSubstrMatcher>,
            >,
        Self: CreateVariadicMatcher<N>,
    {
        {
            rt::temp!(t, MatcherString);
            safe_matcher_cast::<MatcherString, *const PolymorphicMatcher<T>, basic_string<i8>, PolymorphicMatcher<T>, false, 0, (), ()>(t.p(), <*const TupleStringHasSubstrMatcherPolymorphicMatcherStringEndsWithMatcherPolymorphicMatcher as Get_3<*const PolymorphicMatcher<T>, I, PolymorphicMatcher<EndsWithMatcher>, PolymorphicMatcher<HasSubstrMatcher>, PolymorphicMatcher<HasSubstrMatcher>, PolymorphicMatcher<HasSubstrMatcher>>>::get(&raw const (*this).matchers));
            VectorStringMatcherAllocator::push_back_move_string_matcher(values, t.live());
        }
        <Self as CreateVariadicMatcher<N>>::create_variadic_matcher(
            this,
            values,
            rt::zeroed!(integral_constant<usize>),
        );
    }
}

impl<Args0: Copy> rt::Destroy for VariadicMatcher<Args0>
where
    Args0: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut VariadicMatcher<Args0>) { VariadicMatcher::<Args0>::destroy(this) }
}

pub trait ToNodePtrMatcher: Sized {
    unsafe fn to_node_ptr_matcher(ret: *mut Matcher<*const *mut Node, *mut Node>, this: *const Self);
}

#[cfg(feature = "unittests")]
impl ToNodePtrMatcher for VariadicMatcher<*mut Node> {
    #[inline(always)]
    unsafe fn to_node_ptr_matcher(ret: *mut Matcher<*const *mut Node, *mut Node>, this: *const Self) {
        VariadicMatcher::<*mut Node>::to_node_ptr_matcher(ret, this)
    }
}

#[cfg(feature = "unittests")]
pub trait CreateVariadicMatcher<const I: usize>: Sized {
    unsafe fn create_variadic_matcher(
        this: *const VariadicMatcherAnyOfMatcherImpl,
        values: *mut VectorStringMatcherAllocator,
        p2: integral_constant<usize>,
    );
}

#[cfg(feature = "unittests")]
impl CreateVariadicMatcher<0> for VariadicMatcherAnyOfMatcherImpl {
    #[inline(always)]
    unsafe fn create_variadic_matcher(
        this: *const Self,
        values: *mut VectorStringMatcherAllocator,
        p2: integral_constant<usize>,
    ) {
        VariadicMatcherAnyOfMatcherImpl::create_variadic_matcher::<EndsWithMatcher, 0, 1>(this, values, p2)
    }
}

#[cfg(feature = "unittests")]
impl CreateVariadicMatcher<1> for VariadicMatcherAnyOfMatcherImpl {
    #[inline(always)]
    unsafe fn create_variadic_matcher(
        this: *const Self,
        values: *mut VectorStringMatcherAllocator,
        p2: integral_constant<usize>,
    ) {
        VariadicMatcherAnyOfMatcherImpl::create_variadic_matcher::<HasSubstrMatcher, 1, 2>(this, values, p2)
    }
}

#[cfg(feature = "unittests")]
impl CreateVariadicMatcher<2> for VariadicMatcherAnyOfMatcherImpl {
    #[inline(always)]
    unsafe fn create_variadic_matcher(
        this: *const Self,
        values: *mut VectorStringMatcherAllocator,
        p2: integral_constant<usize>,
    ) {
        VariadicMatcherAnyOfMatcherImpl::create_variadic_matcher::<HasSubstrMatcher, 2, 3>(this, values, p2)
    }
}

#[cfg(feature = "unittests")]
impl CreateVariadicMatcher<3> for VariadicMatcherAnyOfMatcherImpl {
    #[inline(always)]
    unsafe fn create_variadic_matcher(
        this: *const Self,
        values: *mut VectorStringMatcherAllocator,
        p2: integral_constant<usize>,
    ) {
        VariadicMatcherAnyOfMatcherImpl::create_variadic_matcher_3(this, values, p2)
    }
}

/// Implements the AnyOf(m1, m2) matcher for a particular argument type
/// T.  We do not nest it inside the AnyOfMatcher class template, as
/// that will prevent different instantiations of AnyOfMatcher from
/// sharing the same EitherOfMatcherImpl<T> class.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyOfMatcherImplVtable<T, U = Matcher<T, TryAbortResult>> {
    pub base: MatcherInterfaceVtable<T>,
    pub matchers: vector<U, allocator<U>>,
    pub _of: std::marker::PhantomData<T>,
}

pub type AnyOfMatcherImplI32 = AnyOfMatcherImplVtable<*const i32, Matcher<*const i32, i32>>;

pub type AnyOfMatcherImplString = AnyOfMatcherImplVtable<*const basic_string<i8>, MatcherString>;

pub type AnyOfMatcherImplNode = AnyOfMatcherImplVtable<*const *mut Node, Matcher<*const *mut Node, *mut Node>>;

impl<T: Copy, U: Copy> AnyOfMatcherImplVtable<*const T, U> {
    /// Returns matcher description as a string.
    #[inline]
    pub unsafe fn describe(ret: *mut basic_string<i8>, this: *const Self, matcher: *const U)
    where
        MatcherBase<*const T, T>: DescribeTo,
    {
        rt::object!(listener = StringMatchResultListener::construct());
        <MatcherBase<*const T, T> as DescribeTo>::describe_to(
            matcher as *const MatcherBase<*const T, T>,
            MatchResultListener::stream(listener as *mut MatchResultListener),
        );
        StringMatchResultListener::str(ret, listener);
    }

    #[inline]
    pub unsafe fn describe_negation(ret: *mut basic_string<i8>, this: *const Self, matcher: *const U)
    where
        MatcherBase<*const T, T>: DescribeNegationTo,
    {
        rt::object!(listener = StringMatchResultListener::construct());
        <MatcherBase<*const T, T> as DescribeNegationTo>::describe_negation_to(
            matcher as *const MatcherBase<*const T, T>,
            MatchResultListener::stream(listener as *mut MatchResultListener),
        );
        StringMatchResultListener::str(ret, listener);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyOfMatcherImplVtable_2<T, U = Matcher<T, TryAbortResult>> {
    pub destroy: unsafe fn(*mut AnyOfMatcherImplVtable<T, U>),
    pub delete: unsafe fn(*mut AnyOfMatcherImplVtable<T, U>),
    pub describe_to: unsafe fn(*const AnyOfMatcherImplVtable<T, U>, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const AnyOfMatcherImplVtable<T, U>, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const AnyOfMatcherImplVtable<T, U>, T, *mut MatchResultListener) -> bool,
}

pub type AnyOfMatcherImplVtableI32 = AnyOfMatcherImplVtable_2<*const i32, Matcher<*const i32, i32>>;

pub type AnyOfMatcherImplVtableString = AnyOfMatcherImplVtable_2<*const basic_string<i8>, MatcherString>;

pub type AnyOfMatcherImplVtableNode = AnyOfMatcherImplVtable_2<*const *mut Node, Matcher<*const *mut Node, *mut Node>>;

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
        M: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
    {
        <M as modules_fuzztest::Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).matcher);
    }

    #[inline]
    pub unsafe fn new(m: M) -> Self { Self { matcher: m } }

    #[inline]
    pub unsafe fn construct(this: *mut Self, m: *mut M)
    where
        M: json_parser::ConstructCopy<*mut M, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <M as json_parser::ConstructCopy<*mut M, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).matcher,
            m,
        );
    }

    #[inline]
    pub unsafe fn new_2(m: *mut M) -> Self
    where
        M: modules_fuzztest::New<*mut M, false, (), (), (), false>,
    {
        Self { matcher: <M as modules_fuzztest::New<*mut M, false, (), (), (), false>>::new(m) }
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
        MatcherCastImpl<*const T, M>: CastImpl<Matcher<*const T, T>, M, N, 0, (), ()>,
        MatcherBase<*const T, T>: DescribeTo,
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
        safe_matcher_cast::<Matcher<*const T, T>, M, T, M, N, 0, (), ()>(&raw mut matcher, (*this).matcher);
        let _matcher = rt::guard(&raw mut matcher);
        // The expected path here is that the matcher should match (i.e. that most
        // tests pass) so optimize for this case.
        if MatcherBase::<*const T, T>::matches(&raw const matcher.base, x) {
            assertion_success(ret);
            return;
        }
        rt::object!(ss = basic_stringstream::construct());
        print_str(
            print_str(
                print_str(
                    print_str(
                        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"Value of: ".as_ptr(),
                    ),
                    value_text,
                ),
                c"\n".as_ptr(),
            ),
            c"Expected: ".as_ptr(),
        );
        <MatcherBase<*const T, T> as DescribeTo>::describe_to(
            &raw const matcher.base,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // Rerun the matcher to "PrintAndExplain" the failure.
        rt::object!(listener = StringMatchResultListener::construct());
        if <*const T as MatchPrintAndExplain<T>>::match_print_and_explain(
            x,
            &raw const matcher,
            listener as *mut MatchResultListener,
        ) {
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"\n  The matcher failed on the initial attempt; but passed when rerun to generate the explanation."
                    .as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_string(
                print_str(
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t_2, basic_string<i8>);
            assertion_failure(t.p());
            AssertionResult::construct_copy(
                ret,
                AssertionResult::shl::<basic_string<i8>>(t.live(), {
                    basic_stringstream::str(t_2.p(), ss);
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
        x: *const basic_string<i8>,
    ) where
        MatcherCastImpl<*const basic_string<i8>, M>: CastImpl<MatcherString, *const M, N, 0, (), ()>,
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
        safe_matcher_cast::<MatcherString, *const M, basic_string<i8>, M, N, 0, (), ()>(
            &raw mut matcher,
            &raw const (*this).matcher,
        );
        let _matcher = rt::guard(&raw mut matcher);
        // The expected path here is that the matcher should match (i.e. that most
        // tests pass) so optimize for this case.
        if MatcherBaseString::matches(&raw const matcher.base, x) {
            assertion_success(ret);
            return;
        }
        rt::object!(ss = basic_stringstream::construct());
        print_str(
            print_str(
                print_str(
                    print_str(
                        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"Value of: ".as_ptr(),
                    ),
                    value_text,
                ),
                c"\n".as_ptr(),
            ),
            c"Expected: ".as_ptr(),
        );
        MatcherBaseString::describe_to(
            &raw const matcher.base,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // Rerun the matcher to "PrintAndExplain" the failure.
        rt::object!(listener = StringMatchResultListener::construct());
        if match_print_and_explain_string(x, &raw const matcher, listener as *mut MatchResultListener) {
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"\n  The matcher failed on the initial attempt; but passed when rerun to generate the explanation."
                    .as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_string(
                print_str(
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t_2, basic_string<i8>);
            assertion_failure(t.p());
            AssertionResult::construct_copy(
                ret,
                AssertionResult::shl::<basic_string<i8>>(t.live(), {
                    basic_stringstream::str(t_2.p(), ss);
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
        MatcherBase<*const T, T>: DescribeTo,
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
        rt::object!(ss = basic_stringstream::construct());
        print_str(
            print_str(
                print_str(
                    print_str(
                        (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"Value of: ".as_ptr(),
                    ),
                    value_text,
                ),
                c"\n".as_ptr(),
            ),
            c"Expected: ".as_ptr(),
        );
        <MatcherBase<*const T, T> as DescribeTo>::describe_to(
            &raw const matcher.base,
            (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        // Rerun the matcher to "PrintAndExplain" the failure.
        rt::object!(listener = StringMatchResultListener::construct());
        if <*const T as MatchPrintAndExplain<T>>::match_print_and_explain(
            x,
            &raw const matcher,
            listener as *mut MatchResultListener,
        ) {
            print_str(
                (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                c"\n  The matcher failed on the initial attempt; but passed when rerun to generate the explanation."
                    .as_ptr(),
            );
        }
        {
            rt::temp!(t, basic_string<i8>);
            print_string(
                print_str(
                    (ss as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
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
            rt::temp!(t_2, basic_string<i8>);
            assertion_failure(t.p());
            AssertionResult::construct_copy(
                ret,
                AssertionResult::shl::<basic_string<i8>>(t.live(), {
                    basic_stringstream::str(t_2.p(), ss);
                    t_2.live()
                }),
            );
        }
    }
}

pub type PredicateFormatterFromMatcherStr = PredicateFormatterFromMatcher<ElementsAreMatcher<tuple<*const i8>>>;

pub type PredicateFormatterFromMatcherI32 = PredicateFormatterFromMatcher<ElementsAreMatcher<tuple<i32>>>;

pub type PredicateFormatterFromMatcherMutrtcvoid =
    PredicateFormatterFromMatcher<ElementsAreMatcher<tuple<*mut rt::c_void>>>;

pub type PredicateFormatterFromMatcherBasicBlock =
    PredicateFormatterFromMatcher<ElementsAreMatcher<tuple<*mut BasicBlock>>>;

pub type PredicateFormatterFromMatcherNodePtrTupleElementsAreMatcher =
    PredicateFormatterFromMatcher<ElementsAreMatcher<tuple<*mut Node>>>;

pub type PredicateFormatterFromMatcherString = PredicateFormatterFromMatcher<EqMatcher<basic_string<i8>>>;

pub type PredicateFormatterFromMatcherNodePtrTupleUnorderedElementsAreMatcher =
    PredicateFormatterFromMatcher<UnorderedElementsAreMatcher<tuple<*mut Node>>>;

pub type PredicateFormatterFromMatcherVariadicMatcher =
    PredicateFormatterFromMatcher<VariadicMatcher<EqMatcher<TryAbortResult>>>;

impl<M: Copy> rt::Destroy for PredicateFormatterFromMatcher<M>
where
    M: modules_fuzztest::Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut PredicateFormatterFromMatcher<M>) { PredicateFormatterFromMatcher::<M>::destroy(this) }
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
pub unsafe fn make_predicate_formatter_from_matcher_3<M: Copy>(
    ret: *mut PredicateFormatterFromMatcher<M>,
    matcher: *mut M,
) where
    M: rt::Destroy + json_parser::ConstructCopy<*mut M, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    {
        rt::temp!(t, M);
        <M as json_parser::ConstructCopy<*mut M, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            t.p(),
            matcher,
        );
        PredicateFormatterFromMatcher::<M>::construct(ret, t.live());
    }
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn make_predicate_formatter_from_matcher<M: Copy>(
    ret: *mut PredicateFormatterFromMatcher<M>,
    matcher: *mut M,
) where
    M: rt::Destroy + modules_fuzztest::New<*mut M, false, (), (), (), false>,
{
    *ret = {
        PredicateFormatterFromMatcher::<M>::new_2(
            &mut rt::scoped(<M as modules_fuzztest::New<*mut M, false, (), (), (), false>>::new(matcher)).0,
        )
    };
}

/// Implements floating point equality matcher as a Matcher<T>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatingEqMatcherImplVtable<T> {
    pub base: MatcherInterfaceVtable<T>,
    pub expected: f64,
    pub nan_eq_nan: bool,
    /// max_abs_error will be used for value comparison when >= 0.
    pub max_abs_error: f64,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> FloatingEqMatcherImplVtable<T> {
    #[inline]
    pub unsafe fn has_max_abs_error(this: *const Self) -> bool { (*this).max_abs_error >= 0.0 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatingEqMatcherImplVtable_2<T> {
    pub destroy: unsafe fn(*mut FloatingEqMatcherImplVtable<T>),
    pub delete: unsafe fn(*mut FloatingEqMatcherImplVtable<T>),
    pub describe_to: unsafe fn(*const FloatingEqMatcherImplVtable<T>, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const FloatingEqMatcherImplVtable<T>, *mut basic_ostream),
    pub match_and_explain: unsafe fn(*const FloatingEqMatcherImplVtable<T>, T, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
impl ConstructCopy for FieldMatcher {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { FieldMatcher::construct_copy(this, p1) }
}

#[cfg(feature = "unittests")]
impl Destroy for FieldMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { FieldMatcher::destroy(this) }
}

/// Holds the logic common to ContainsMatcherImpl and EachMatcherImpl.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuantifierMatcherImplVtable<Container> {
    pub base: MatcherInterfaceVtable<Container>,
    pub inner_matcher: Matcher<*const *mut Node, *mut Node>,
    pub _of: std::marker::PhantomData<Container>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuantifierMatcherImplVtable_2<Container> {
    pub destroy: unsafe fn(*mut QuantifierMatcherImplVtable<Container>),
    pub delete: unsafe fn(*mut QuantifierMatcherImplVtable<Container>),
    pub describe_to: unsafe fn(*const QuantifierMatcherImplVtable<Container>, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const QuantifierMatcherImplVtable<Container>, *mut basic_ostream),
    pub match_and_explain:
        unsafe fn(*const QuantifierMatcherImplVtable<Container>, Container, *mut MatchResultListener) -> bool,
}

/// Implements Contains(element_matcher) for the given argument type Container.
/// Symmetric to EachMatcherImpl.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainsMatcherImplVtable<Container> {
    pub base: QuantifierMatcherImplVtable<Container>,
    pub _of: std::marker::PhantomData<Container>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainsMatcherImplVtable_2<Container> {
    pub destroy: unsafe fn(*mut ContainsMatcherImplVtable<Container>),
    pub delete: unsafe fn(*mut ContainsMatcherImplVtable<Container>),
    pub describe_to: unsafe fn(*const ContainsMatcherImplVtable<Container>, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const ContainsMatcherImplVtable<Container>, *mut basic_ostream),
    pub match_and_explain:
        unsafe fn(*const ContainsMatcherImplVtable<Container>, Container, *mut MatchResultListener) -> bool,
}

pub trait ToNodeUsesMatcher<T, const N: usize>: Sized {
    unsafe fn to_node_uses_matcher(ret: *mut Matcher<*const NodeUses, NodeUses>, this: T);
}

#[cfg(feature = "unittests")]
impl ToNodeUsesMatcher<ContainsMatcher, 0> for ContainsMatcher {
    #[inline(always)]
    unsafe fn to_node_uses_matcher(ret: *mut Matcher<*const NodeUses, NodeUses>, this: Self) {
        ContainsMatcher::to_node_uses_matcher(ret, this)
    }
}

/// Implements elements_are() and elements_are_array().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsAreMatcherImpl<Container, T = Matcher<*const i32, i32>> {
    pub base: MatcherInterfaceVtable<Container>,
    pub matchers: vector<T, allocator<T>>,
    pub _of: std::marker::PhantomData<Container>,
}

pub type ElementsAreMatcherImplI32 = ElementsAreMatcherImpl<*const span<i32, *const i32>>;

pub type ElementsAreMatcherImplU8 = ElementsAreMatcherImpl<*const VectorWasmType, Matcher<*const u8, u8>>;

pub type ElementsAreMatcherImplU16 = ElementsAreMatcherImpl<*const VectorU16Allocator, Matcher<*const u16, u16>>;

pub type ElementsAreMatcherImplU32Array = ElementsAreMatcherImpl<*const [u32; 4], Matcher<*const u32, u32>>;

pub type ElementsAreMatcherImplBasicBlockPtrZoneVector =
    ElementsAreMatcherImpl<*const ZoneVector<*mut BasicBlock>, Matcher<*const *mut BasicBlock, *mut BasicBlock>>;

pub type ElementsAreMatcherImplBasicBlock =
    ElementsAreMatcherImpl<*const BasicBlock, Matcher<*const *mut Node, *mut Node>>;

pub type ElementsAreMatcherImplNodeInputs =
    ElementsAreMatcherImpl<*const NodeInputs, Matcher<*const *mut Node, *mut Node>>;

pub type ElementsAreMatcherImplNodeUses = ElementsAreMatcherImpl<*const NodeUses, Matcher<*const *mut Node, *mut Node>>;

pub type ElementsAreMatcherImplU32BitMask = ElementsAreMatcherImpl<*const BitMask<u32, 16>>;

impl<T: Copy, U: Copy> ElementsAreMatcherImpl<*const T, U> {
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsAreMatcherImpl_2<Container, T = Matcher<*const i32, i32>> {
    pub destroy: unsafe fn(*mut ElementsAreMatcherImpl<Container, T>),
    pub delete: unsafe fn(*mut ElementsAreMatcherImpl<Container, T>),
    pub describe_to: unsafe fn(*const ElementsAreMatcherImpl<Container, T>, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const ElementsAreMatcherImpl<Container, T>, *mut basic_ostream),
    pub match_and_explain:
        unsafe fn(*const ElementsAreMatcherImpl<Container, T>, Container, *mut MatchResultListener) -> bool,
}

pub type ElementsAreMatcherImplVtableI32 = ElementsAreMatcherImpl_2<*const span<i32, *const i32>>;

pub type ElementsAreMatcherImplVtableU8 = ElementsAreMatcherImpl_2<*const VectorWasmType, Matcher<*const u8, u8>>;

pub type ElementsAreMatcherImplVtableU16 =
    ElementsAreMatcherImpl_2<*const VectorU16Allocator, Matcher<*const u16, u16>>;

pub type ElementsAreMatcherImplVtableU32Array = ElementsAreMatcherImpl_2<*const [u32; 4], Matcher<*const u32, u32>>;

pub type ElementsAreMatcherImplVtableBasicBlockPtrZoneVector =
    ElementsAreMatcherImpl_2<*const ZoneVector<*mut BasicBlock>, Matcher<*const *mut BasicBlock, *mut BasicBlock>>;

pub type ElementsAreMatcherImplVtableBasicBlock =
    ElementsAreMatcherImpl_2<*const BasicBlock, Matcher<*const *mut Node, *mut Node>>;

pub type ElementsAreMatcherImplVtableNodeInputs =
    ElementsAreMatcherImpl_2<*const NodeInputs, Matcher<*const *mut Node, *mut Node>>;

pub type ElementsAreMatcherImplVtableNodeUses =
    ElementsAreMatcherImpl_2<*const NodeUses, Matcher<*const *mut Node, *mut Node>>;

pub type ElementsAreMatcherImplVtableU32BitMask = ElementsAreMatcherImpl_2<*const BitMask<u32, 16>>;

/// Connectivity matrix of (elements X matchers), in element-major order.
/// Initially, there are no edges.
/// Use next_graph() to iterate over all possible edge configurations.
/// Use randomize() to generate a random edge configuration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchMatrix {
    pub num_elements: usize,
    pub num_matchers: usize,
    /// Each element is a char interpreted as bool. They are stored as a
    /// flattened array in lhs-major order, use 'SpaceIndex()' to translate
    /// a (ilhs, irhs) matrix coordinate into an offset.
    pub matched: VectorI8Allocator,
}

impl MatchMatrix {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorI8Allocator::destroy(&raw mut (*this).matched); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, num_elements: usize, num_matchers: usize) {
        (*this).num_elements = num_elements;
        (*this).num_matchers = num_matchers;
        VectorI8Allocator::construct_with_x_2(
            &raw mut (*this).matched,
            (*this).num_elements.wrapping_mul((*this).num_matchers),
            &0,
        );
    }

    #[inline]
    pub unsafe fn lhs_size(this: *const Self) -> usize { (*this).num_elements }

    #[inline]
    pub unsafe fn rhs_size(this: *const Self) -> usize { (*this).num_matchers }

    #[inline]
    pub unsafe fn has_edge(this: *const Self, ilhs: usize, irhs: usize) -> bool {
        *VectorI8Allocator::index_const(&raw const (*this).matched, Self::space_index(this, ilhs, irhs)) == 1
    }

    #[inline]
    pub unsafe fn set_edge(this: *mut Self, ilhs: usize, irhs: usize, b: bool) {
        *VectorI8Allocator::index(&raw mut (*this).matched, Self::space_index(this, ilhs, irhs)) =
            if b { 1i32 } else { 0i32 } as i8;
    }

    #[inline]
    pub unsafe fn space_index(this: *const Self, ilhs: usize, irhs: usize) -> usize {
        ilhs.wrapping_mul((*this).num_matchers).wrapping_add(irhs)
    }
}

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
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedElementsAreMatcherImplBase {
    pub match_flags: UnorderedMatcherRequireFlags,
    pub matcher_describers: VectorMatcherDescriberInterface,
}

impl UnorderedElementsAreMatcherImplBase {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorMatcherDescriberInterface::destroy(&raw mut (*this).matcher_describers);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(matcher_flags: UnorderedMatcherRequireFlags) -> Self {
        Self { match_flags: matcher_flags, matcher_describers: VectorMatcherDescriberInterface::new() }
    }

    #[inline]
    pub unsafe fn matcher_describers(this: *mut Self) -> *mut VectorMatcherDescriberInterface {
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
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedElementsAreMatcherImplVtable<Container, T = pair<UseCounterFeature, i32>> {
    pub base_matcher_interface: MatcherInterfaceVtable<Container>,
    pub base_unordered_elements_are_matcher_impl_base: UnorderedElementsAreMatcherImplBase,
    pub matchers: vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>,
    pub _of: std::marker::PhantomData<Container>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedElementsAreMatcherImplVtable_2<Container, T = pair<UseCounterFeature, i32>> {
    pub destroy: unsafe fn(*mut UnorderedElementsAreMatcherImplVtable<Container, T>),
    pub delete: unsafe fn(*mut UnorderedElementsAreMatcherImplVtable<Container, T>),
    pub describe_to: unsafe fn(*const UnorderedElementsAreMatcherImplVtable<Container, T>, *mut basic_ostream),
    pub describe_negation_to: unsafe fn(*const UnorderedElementsAreMatcherImplVtable<Container, T>, *mut basic_ostream),
    pub match_and_explain: unsafe fn(
        *const UnorderedElementsAreMatcherImplVtable<Container, T>,
        Container,
        *mut MatchResultListener,
    ) -> bool,
}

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
        MatcherCastImpl<*const T, Arg>: CastImpl<U, V, true, 0, (), ()>,
    {
        matcher_cast::<U, V, MatcherCastImpl<*const T, Arg>, true, 0, (), ()>(ret, a);
    }
}

/// Implements unordered_elements_are.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedElementsAreMatcher<MatcherTuple> {
    pub matchers: MatcherTuple,
}

pub type UnorderedElementsAreMatcherNode = UnorderedElementsAreMatcher<tuple_2<*mut Node, *mut Node>>;

impl<MatcherTuple: Copy> UnorderedElementsAreMatcher<MatcherTuple> {
    #[inline]
    pub unsafe fn new(args: MatcherTuple) -> Self { Self { matchers: args } }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_node_uses_matcher<const N: usize>(ret: *mut Matcher<*const NodeUses, NodeUses>, this: *const Self)
    where
        TransformTupleValuesHelper<
            MatcherTuple,
            CastAndAppendTransform<*const *mut Node>,
            back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
        >: Run<*mut Node, MatcherTuple, Matcher<*const *mut Node, *mut Node>>,
    {
        rt::scoped!(VectorNodePtrMatcherAllocator_2, matchers = VectorNodePtrMatcherAllocator_2::new());
        VectorNodePtrMatcherAllocator_2::reserve_11(&raw mut matchers, N);
        transform_tuple_values::<*mut Node, MatcherTuple, Matcher<*const *mut Node, *mut Node>>(
            rt::zeroed!(CastAndAppendTransform<*const *mut Node>),
            &raw const (*this).matchers,
            back_inserter::<VectorNodePtrMatcherAllocator_2>(&raw mut matchers),
        );
        let p = rt::operator_new(size_of::<UnorderedElementsAreMatcherImplVtable<*const NodeUses, *mut Node>>())
            as *mut UnorderedElementsAreMatcherImplVtable<*const NodeUses, *mut Node>;
        UnorderedElementsAreMatcherImplVtable::<*const NodeUses, *mut Node>::construct(
            p,
            UnorderedMatcherRequire::EXACT_MATCH,
            VectorNodePtrMatcherAllocator_2::begin(&raw mut matchers),
            VectorNodePtrMatcherAllocator_2::end(&raw mut matchers),
        );
        Matcher::<*const NodeUses, NodeUses>::construct(ret, p as *const MatcherInterfaceVtable<*const NodeUses>);
    }
}

#[cfg(feature = "unittests")]
impl<MatcherTuple: Copy, const N: usize> ToNodeUsesMatcher<*const UnorderedElementsAreMatcher<MatcherTuple>, N>
    for UnorderedElementsAreMatcher<MatcherTuple>
where
    TransformTupleValuesHelper<
        MatcherTuple,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    >: Run<*mut Node, MatcherTuple, Matcher<*const *mut Node, *mut Node>>,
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

pub type ElementsAreMatcherI32 = ElementsAreMatcher<tuple_2<i32, i32>>;

pub type ElementsAreMatcherBasicBlock = ElementsAreMatcher<tuple_2<*mut BasicBlock, *mut BasicBlock>>;

pub type ElementsAreMatcherNode = ElementsAreMatcher<tuple_2<*mut Node, *mut Node>>;

impl<MatcherTuple: Copy> ElementsAreMatcher<MatcherTuple> {
    #[inline]
    pub unsafe fn new(args: MatcherTuple) -> Self { Self { matchers: args } }

    #[inline]
    pub unsafe fn new_2(args: *const MatcherTuple) -> Self { Self { matchers: *args } }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_i32_vector_matcher<const N: usize>(
        ret: *mut Matcher<*const VectorI32Allocator, VectorI32Allocator>,
        this: *const Self,
    ) where
        TransformTupleValuesHelper<
            MatcherTuple,
            CastAndAppendTransform<*const i32>,
            back_insert_iterator<VectorI32MatcherAllocator>,
        >: Run<i32, MatcherTuple, Matcher<*const i32, i32>>,
    {
        rt::scoped!(VectorI32MatcherAllocator, matchers = VectorI32MatcherAllocator::new());
        VectorI32MatcherAllocator::reserve_11(&raw mut matchers, N);
        transform_tuple_values::<i32, MatcherTuple, Matcher<*const i32, i32>>(
            rt::zeroed!(CastAndAppendTransform<*const i32>),
            &raw const (*this).matchers,
            back_inserter::<VectorI32MatcherAllocator>(&raw mut matchers),
        );
        let p = rt::operator_new(size_of::<ElementsAreMatcherImpl<*const VectorI32Allocator>>())
            as *mut ElementsAreMatcherImpl<*const VectorI32Allocator>;
        <ElementsAreMatcherImpl<*const VectorI32Allocator>>::construct_i32_vector(
            p,
            VectorI32MatcherAllocator::begin(&raw mut matchers),
            VectorI32MatcherAllocator::end(&raw mut matchers),
        );
        Matcher::<*const VectorI32Allocator, VectorI32Allocator>::construct(
            ret,
            p as *const MatcherInterfaceVtable<*const VectorI32Allocator>,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_u8_vector_matcher<const N: usize>(
        ret: *mut Matcher<*const VectorWasmType, VectorWasmType>,
        this: *const Self,
    ) where
        TransformTupleValuesHelper<
            MatcherTuple,
            CastAndAppendTransform<*const u8>,
            back_insert_iterator<VectorU8MatcherAllocator>,
        >: Run<u8, MatcherTuple, Matcher<*const u8, u8>>,
    {
        rt::scoped!(VectorU8MatcherAllocator, matchers = VectorU8MatcherAllocator::new());
        VectorU8MatcherAllocator::reserve_11(&raw mut matchers, N);
        transform_tuple_values::<u8, MatcherTuple, Matcher<*const u8, u8>>(
            rt::zeroed!(CastAndAppendTransform<*const u8>),
            &raw const (*this).matchers,
            back_inserter::<VectorU8MatcherAllocator>(&raw mut matchers),
        );
        let p = rt::operator_new(size_of::<ElementsAreMatcherImplU8>()) as *mut ElementsAreMatcherImplU8;
        ElementsAreMatcherImplU8::construct_u8_u8(
            p,
            VectorU8MatcherAllocator::begin(&raw mut matchers),
            VectorU8MatcherAllocator::end(&raw mut matchers),
        );
        Matcher::<*const VectorWasmType, VectorWasmType>::construct(
            ret,
            p as *const MatcherInterfaceVtable<*const VectorWasmType>,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_u32_bit_mask_matcher<const N: usize>(ret: *mut MatcherU32BitMask, this: *const Self)
    where
        TransformTupleValuesHelper<
            MatcherTuple,
            CastAndAppendTransform<*const i32>,
            back_insert_iterator<VectorI32MatcherAllocator>,
        >: Run<i32, MatcherTuple, Matcher<*const i32, i32>>,
    {
        rt::scoped!(VectorI32MatcherAllocator, matchers = VectorI32MatcherAllocator::new());
        VectorI32MatcherAllocator::reserve_11(&raw mut matchers, N);
        transform_tuple_values::<i32, MatcherTuple, Matcher<*const i32, i32>>(
            rt::zeroed!(CastAndAppendTransform<*const i32>),
            &raw const (*this).matchers,
            back_inserter::<VectorI32MatcherAllocator>(&raw mut matchers),
        );
        let p =
            rt::operator_new(size_of::<ElementsAreMatcherImplU32BitMask>()) as *mut ElementsAreMatcherImplU32BitMask;
        ElementsAreMatcherImplU32BitMask::construct_u32_bit_mask(
            p,
            VectorI32MatcherAllocator::begin(&raw mut matchers),
            VectorI32MatcherAllocator::end(&raw mut matchers),
        );
        MatcherU32BitMask::construct(ret, p as *const MatcherInterfaceU32);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_usize_bit_mask_matcher<const N: usize>(
        ret: *mut Matcher<*const BitMaskUsize, BitMaskUsize>,
        this: *const Self,
    ) where
        TransformTupleValuesHelper<
            MatcherTuple,
            CastAndAppendTransform<*const i32>,
            back_insert_iterator<VectorI32MatcherAllocator>,
        >: Run<i32, MatcherTuple, Matcher<*const i32, i32>>,
    {
        rt::scoped!(VectorI32MatcherAllocator, matchers = VectorI32MatcherAllocator::new());
        VectorI32MatcherAllocator::reserve_11(&raw mut matchers, N);
        transform_tuple_values::<i32, MatcherTuple, Matcher<*const i32, i32>>(
            rt::zeroed!(CastAndAppendTransform<*const i32>),
            &raw const (*this).matchers,
            back_inserter::<VectorI32MatcherAllocator>(&raw mut matchers),
        );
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

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_i32_span_matcher<const N: usize>(ret: *mut MatcherI32Span_2, this: *const Self)
    where
        TransformTupleValuesHelper<
            MatcherTuple,
            CastAndAppendTransform<*const i32>,
            back_insert_iterator<VectorI32MatcherAllocator>,
        >: Run<i32, MatcherTuple, Matcher<*const i32, i32>>,
    {
        rt::scoped!(VectorI32MatcherAllocator, matchers = VectorI32MatcherAllocator::new());
        VectorI32MatcherAllocator::reserve_11(&raw mut matchers, N);
        transform_tuple_values::<i32, MatcherTuple, Matcher<*const i32, i32>>(
            rt::zeroed!(CastAndAppendTransform<*const i32>),
            &raw const (*this).matchers,
            back_inserter::<VectorI32MatcherAllocator>(&raw mut matchers),
        );
        let p = rt::operator_new(size_of::<ElementsAreMatcherImpl<*const span<i32>>>())
            as *mut ElementsAreMatcherImpl<*const span<i32>>;
        <ElementsAreMatcherImpl<*const span<i32>>>::construct_i32_span_i32_matcher_ptr_wrap_iter(
            p,
            VectorI32MatcherAllocator::begin(&raw mut matchers),
            VectorI32MatcherAllocator::end(&raw mut matchers),
        );
        MatcherI32Span_2::construct(ret, p as *const MatcherInterfaceVtable<*const span<i32>>);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_i32_vector_matcher_vector<const N: usize>(ret: *mut MatcherI32Vector, this: *const Self)
    where
        TransformTupleValuesHelper<
            MatcherTuple,
            CastAndAppendTransform<*const i32>,
            back_insert_iterator<VectorI32MatcherAllocator>,
        >: Run<i32, MatcherTuple, Matcher<*const i32, i32>>,
    {
        rt::scoped!(VectorI32MatcherAllocator, matchers = VectorI32MatcherAllocator::new());
        VectorI32MatcherAllocator::reserve_11(&raw mut matchers, N);
        transform_tuple_values::<i32, MatcherTuple, Matcher<*const i32, i32>>(
            rt::zeroed!(CastAndAppendTransform<*const i32>),
            &raw const (*this).matchers,
            back_inserter::<VectorI32MatcherAllocator>(&raw mut matchers),
        );
        let p = rt::operator_new(size_of::<ElementsAreMatcherImpl<*const ConstVector<i32>>>())
            as *mut ElementsAreMatcherImpl<*const ConstVector<i32>>;
        <ElementsAreMatcherImpl<*const ConstVector<i32>>>::construct_i32_vector_i32_matcher_ptr_wrap_iter(
            p,
            VectorI32MatcherAllocator::begin(&raw mut matchers),
            VectorI32MatcherAllocator::end(&raw mut matchers),
        );
        MatcherI32Vector::construct(ret, p as *const MatcherInterfaceVtable<*const ConstVector<i32>>);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_basic_block_ptr_zone_vector_matcher<const N: usize>(ret: *mut MatcherBasicBlock, this: *const Self)
    where
        TransformTupleValuesHelper<
            MatcherTuple,
            CastAndAppendTransform<*const *mut BasicBlock>,
            back_insert_iterator<VectorBasicBlockPtrMatcherAllocator>,
        >: Run<*mut BasicBlock, MatcherTuple, Matcher<*const *mut BasicBlock, *mut BasicBlock>>,
    {
        rt::scoped!(VectorBasicBlockPtrMatcherAllocator, matchers = VectorBasicBlockPtrMatcherAllocator::new());
        VectorBasicBlockPtrMatcherAllocator::reserve_11(&raw mut matchers, N);
        transform_tuple_values::<*mut BasicBlock, MatcherTuple, Matcher<*const *mut BasicBlock, *mut BasicBlock>>(
            rt::zeroed!(CastAndAppendTransform<*const *mut BasicBlock>),
            &raw const (*this).matchers,
            back_inserter::<VectorBasicBlockPtrMatcherAllocator>(&raw mut matchers),
        );
        let p = rt::operator_new(size_of::<ElementsAreMatcherImplBasicBlockPtrZoneVector>())
            as *mut ElementsAreMatcherImplBasicBlockPtrZoneVector;
        ElementsAreMatcherImplBasicBlockPtrZoneVector::construct_basic_block_ptr_zone_vector(
            p,
            VectorBasicBlockPtrMatcherAllocator::begin(&raw mut matchers),
            VectorBasicBlockPtrMatcherAllocator::end(&raw mut matchers),
        );
        MatcherBasicBlock::construct(ret, p as *const MatcherInterfaceVtable<*const ZoneVector<*mut BasicBlock>>);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_node_inputs_matcher<const N: usize>(
        ret: *mut Matcher<*const NodeInputs, NodeInputs>,
        this: *const Self,
    ) where
        TransformTupleValuesHelper<
            MatcherTuple,
            CastAndAppendTransform<*const *mut Node>,
            back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
        >: Run<*mut Node, MatcherTuple, Matcher<*const *mut Node, *mut Node>>,
    {
        rt::scoped!(VectorNodePtrMatcherAllocator_2, matchers = VectorNodePtrMatcherAllocator_2::new());
        VectorNodePtrMatcherAllocator_2::reserve_11(&raw mut matchers, N);
        transform_tuple_values::<*mut Node, MatcherTuple, Matcher<*const *mut Node, *mut Node>>(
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

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_basic_block_matcher<const N: usize>(
        ret: *mut Matcher<*const BasicBlock, BasicBlock>,
        this: *const Self,
    ) where
        TransformTupleValuesHelper<
            MatcherTuple,
            CastAndAppendTransform<*const *mut Node>,
            back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
        >: Run<*mut Node, MatcherTuple, Matcher<*const *mut Node, *mut Node>>,
    {
        rt::scoped!(VectorNodePtrMatcherAllocator_2, matchers = VectorNodePtrMatcherAllocator_2::new());
        VectorNodePtrMatcherAllocator_2::reserve_11(&raw mut matchers, N);
        transform_tuple_values::<*mut Node, MatcherTuple, Matcher<*const *mut Node, *mut Node>>(
            rt::zeroed!(CastAndAppendTransform<*const *mut Node>),
            &raw const (*this).matchers,
            back_inserter::<VectorNodePtrMatcherAllocator_2>(&raw mut matchers),
        );
        let p =
            rt::operator_new(size_of::<ElementsAreMatcherImplBasicBlock>()) as *mut ElementsAreMatcherImplBasicBlock;
        ElementsAreMatcherImplBasicBlock::construct_basic_block(
            p,
            VectorNodePtrMatcherAllocator_2::begin(&raw mut matchers),
            VectorNodePtrMatcherAllocator_2::end(&raw mut matchers),
        );
        Matcher::<*const BasicBlock, BasicBlock>::construct(ret, p as *const MatcherInterfaceVtable<*const BasicBlock>);
    }
}

pub trait ToU32BitMaskMatcher: Sized {
    unsafe fn to_u32_bit_mask_matcher(ret: *mut MatcherU32BitMask, this: *const Self);
}

pub trait ToUsizeBitMaskMatcher: Sized {
    unsafe fn to_usize_bit_mask_matcher(ret: *mut Matcher<*const BitMaskUsize, BitMaskUsize>, this: *const Self);
}

pub trait ToU8VectorMatcher<const N: usize>: Sized {
    unsafe fn to_u8_vector_matcher(ret: *mut Matcher<*const VectorWasmType, VectorWasmType>, this: *const Self);
}

pub trait ToI32SpanMatcher<const N: usize>: Sized {
    unsafe fn to_i32_span_matcher(ret: *mut MatcherI32Span_2, this: *const Self);
}

pub trait ToI32VectorMatcher<const N: usize>: Sized {
    unsafe fn to_i32_vector_matcher(ret: *mut MatcherI32Vector, this: *const Self);
}

pub trait ToI32SpanMatcher_2: Sized {
    unsafe fn to_i32_span_matcher(ret: *mut MatcherI32Span, this: *const Self);
}

pub trait ToNodeInputsMatcher<const N: usize>: Sized {
    unsafe fn to_node_inputs_matcher(ret: *mut Matcher<*const NodeInputs, NodeInputs>, this: *const Self);
}

#[cfg(feature = "unittests")]
impl ToU32BitMaskMatcher for ElementsAreMatcher<tuple_5> {
    #[inline(always)]
    unsafe fn to_u32_bit_mask_matcher(ret: *mut MatcherU32BitMask, this: *const Self) {
        ElementsAreMatcher::<tuple_5>::to_u32_bit_mask_matcher_tuple(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl ToUsizeBitMaskMatcher for ElementsAreMatcher<tuple_5> {
    #[inline(always)]
    unsafe fn to_usize_bit_mask_matcher(ret: *mut Matcher<*const BitMaskUsize, BitMaskUsize>, this: *const Self) {
        ElementsAreMatcher::<tuple_5>::to_usize_bit_mask_matcher_tuple(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl<MatcherTuple: Copy, const N: usize> ToU8VectorMatcher<N> for ElementsAreMatcher<MatcherTuple>
where
    TransformTupleValuesHelper<
        MatcherTuple,
        CastAndAppendTransform<*const u8>,
        back_insert_iterator<VectorU8MatcherAllocator>,
    >: Run<u8, MatcherTuple, Matcher<*const u8, u8>>,
{
    #[inline(always)]
    unsafe fn to_u8_vector_matcher(ret: *mut Matcher<*const VectorWasmType, VectorWasmType>, this: *const Self) {
        ElementsAreMatcher::<MatcherTuple>::to_u8_vector_matcher::<N>(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl ToU32BitMaskMatcher for ElementsAreMatcher<TupleI32I32I32_3> {
    #[inline(always)]
    unsafe fn to_u32_bit_mask_matcher(ret: *mut MatcherU32BitMask, this: *const Self) {
        ElementsAreMatcher::<TupleI32I32I32_3>::to_u32_bit_mask_matcher::<6>(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl ToU32BitMaskMatcher for ElementsAreMatcher<TupleI32I32I32_5> {
    #[inline(always)]
    unsafe fn to_u32_bit_mask_matcher(ret: *mut MatcherU32BitMask, this: *const Self) {
        ElementsAreMatcher::<TupleI32I32I32_5>::to_u32_bit_mask_matcher::<3>(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl ToU32BitMaskMatcher for ElementsAreMatcherI32 {
    #[inline(always)]
    unsafe fn to_u32_bit_mask_matcher(ret: *mut MatcherU32BitMask, this: *const Self) {
        ElementsAreMatcherI32::to_u32_bit_mask_matcher::<2>(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl ToU32BitMaskMatcher for ElementsAreMatcher<tuple<i32>> {
    #[inline(always)]
    unsafe fn to_u32_bit_mask_matcher(ret: *mut MatcherU32BitMask, this: *const Self) {
        ElementsAreMatcher::<tuple<i32>>::to_u32_bit_mask_matcher::<1>(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl ToUsizeBitMaskMatcher for ElementsAreMatcher<TupleI32I32I32_3> {
    #[inline(always)]
    unsafe fn to_usize_bit_mask_matcher(ret: *mut Matcher<*const BitMaskUsize, BitMaskUsize>, this: *const Self) {
        ElementsAreMatcher::<TupleI32I32I32_3>::to_usize_bit_mask_matcher::<6>(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl ToUsizeBitMaskMatcher for ElementsAreMatcher<TupleI32I32I32_5> {
    #[inline(always)]
    unsafe fn to_usize_bit_mask_matcher(ret: *mut Matcher<*const BitMaskUsize, BitMaskUsize>, this: *const Self) {
        ElementsAreMatcher::<TupleI32I32I32_5>::to_usize_bit_mask_matcher::<3>(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl ToUsizeBitMaskMatcher for ElementsAreMatcherI32 {
    #[inline(always)]
    unsafe fn to_usize_bit_mask_matcher(ret: *mut Matcher<*const BitMaskUsize, BitMaskUsize>, this: *const Self) {
        ElementsAreMatcherI32::to_usize_bit_mask_matcher::<2>(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl ToUsizeBitMaskMatcher for ElementsAreMatcher<tuple<i32>> {
    #[inline(always)]
    unsafe fn to_usize_bit_mask_matcher(ret: *mut Matcher<*const BitMaskUsize, BitMaskUsize>, this: *const Self) {
        ElementsAreMatcher::<tuple<i32>>::to_usize_bit_mask_matcher::<1>(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl<MatcherTuple: Copy, const N: usize> ToI32SpanMatcher<N> for ElementsAreMatcher<MatcherTuple>
where
    TransformTupleValuesHelper<
        MatcherTuple,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<VectorI32MatcherAllocator>,
    >: Run<i32, MatcherTuple, Matcher<*const i32, i32>>,
{
    #[inline(always)]
    unsafe fn to_i32_span_matcher(ret: *mut MatcherI32Span_2, this: *const Self) {
        ElementsAreMatcher::<MatcherTuple>::to_i32_span_matcher::<N>(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl<MatcherTuple: Copy, const N: usize> ToI32VectorMatcher<N> for ElementsAreMatcher<MatcherTuple>
where
    TransformTupleValuesHelper<
        MatcherTuple,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<VectorI32MatcherAllocator>,
    >: Run<i32, MatcherTuple, Matcher<*const i32, i32>>,
{
    #[inline(always)]
    unsafe fn to_i32_vector_matcher(ret: *mut MatcherI32Vector, this: *const Self) {
        ElementsAreMatcher::<MatcherTuple>::to_i32_vector_matcher_vector::<N>(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl ToI32SpanMatcher_2 for ElementsAreMatcherI32 {
    #[inline(always)]
    unsafe fn to_i32_span_matcher(ret: *mut MatcherI32Span, this: *const Self) {
        ElementsAreMatcherI32::to_i32_span_matcher_2(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl<MatcherTuple: Copy, const N: usize> ToNodeInputsMatcher<N> for ElementsAreMatcher<MatcherTuple>
where
    TransformTupleValuesHelper<
        MatcherTuple,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodePtrMatcherAllocator_2>,
    >: Run<*mut Node, MatcherTuple, Matcher<*const *mut Node, *mut Node>>,
{
    #[inline(always)]
    unsafe fn to_node_inputs_matcher(ret: *mut Matcher<*const NodeInputs, NodeInputs>, this: *const Self) {
        ElementsAreMatcher::<MatcherTuple>::to_node_inputs_matcher::<N>(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl ToNodeUsesMatcher<*const ElementsAreMatcher<tuple<*mut Node>>, 0> for ElementsAreMatcher<tuple<*mut Node>> {
    #[inline(always)]
    unsafe fn to_node_uses_matcher(ret: *mut Matcher<*const NodeUses, NodeUses>, this: *const Self) {
        ElementsAreMatcher::<tuple<*mut Node>>::to_node_uses_matcher(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::New<*mut UnorderedElementsAreArrayMatcher, false, (), (), (), false>
    for UnorderedElementsAreArrayMatcher
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { UnorderedElementsAreArrayMatcher::new_move(p1) }
}

#[cfg(feature = "unittests")]
impl modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for UnorderedElementsAreArrayMatcher {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { UnorderedElementsAreArrayMatcher::destroy(this) }
}

/// Implements elements_are_array().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsAreArrayMatcher<T> {
    pub matchers: vector<T, allocator<T>>,
}

impl<T: Copy> ElementsAreArrayMatcher<T> {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self)
    where
        vector<T, allocator<T>>:
            json_parser::ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        <vector<T, allocator<T>> as json_parser::ConstructCopy<
            *const vector<T, allocator<T>>,
            0,
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            (),
            0,
        >>::construct_copy(&raw mut (*this).matchers, &raw const (*p1).matchers);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::<T, allocator<T>>::destroy(&raw mut (*this).matchers); }

    #[inline]
    pub unsafe fn construct<Iter: Copy>(this: *mut Self, first: Iter, last: Iter)
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        Iter: Distance + UnwrapRange<pair<*const T, *const T>>,
    {
        vector::<T, allocator<T>>::construct_with_first_first::<Iter, *const T>(&raw mut (*this).matchers, first, last);
    }
}

impl<T: Copy> json_parser::ConstructCopy<*mut ElementsAreArrayMatcher<T>, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for ElementsAreArrayMatcher<T>
where
    vector<T, allocator<T>>:
        json_parser::ConstructCopy<*const vector<T, allocator<T>>, 0, (), (), (), (), (), (), (), (), (), (), 0>,
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { ElementsAreArrayMatcher::<T>::construct_move(this, p1) }
}

impl<T: Copy> modules_fuzztest::Destroy<(), (), (), 0, 0, 0> for ElementsAreArrayMatcher<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ElementsAreArrayMatcher::<T>::destroy(this) }
}

impl<T: Copy> rt::Destroy for ElementsAreArrayMatcher<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementsAreArrayMatcher<T>) { ElementsAreArrayMatcher::<T>::destroy(this) }
}

#[cfg(feature = "unittests")]
impl ToI32SpanMatcher_2 for ElementsAreArrayMatcher<i32> {
    #[inline(always)]
    unsafe fn to_i32_span_matcher(ret: *mut MatcherI32Span, this: *const Self) {
        ElementsAreArrayMatcher::<i32>::to_i32_span_matcher(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl ToI32SpanMatcher<0> for ElementsAreArrayMatcher<i32> {
    #[inline(always)]
    unsafe fn to_i32_span_matcher(ret: *mut MatcherI32Span_2, this: *const Self) {
        ElementsAreArrayMatcher::<i32>::to_i32_span_matcher_2(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl ToI32VectorMatcher<0> for ElementsAreArrayMatcher<i32> {
    #[inline(always)]
    unsafe fn to_i32_vector_matcher(ret: *mut MatcherI32Vector, this: *const Self) {
        ElementsAreArrayMatcher::<i32>::to_i32_vector_matcher(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl ToU8VectorMatcher<0> for ElementsAreArrayMatcher<u8> {
    #[inline(always)]
    unsafe fn to_u8_vector_matcher(ret: *mut Matcher<*const VectorWasmType, VectorWasmType>, this: *const Self) {
        ElementsAreArrayMatcher::<u8>::to_u8_vector_matcher(ret, this)
    }
}

#[cfg(feature = "unittests")]
impl ToNodeInputsMatcher<0> for ElementsAreArrayMatcher<*mut Node> {
    #[inline(always)]
    unsafe fn to_node_inputs_matcher(ret: *mut Matcher<*const NodeInputs, NodeInputs>, this: *const Self) {
        ElementsAreArrayMatcher::<*mut Node>::to_node_inputs_matcher(ret, this)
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
pub unsafe fn elements_are_array_with_last<T: Copy, Iter: Copy>(
    ret: *mut ElementsAreArrayMatcher<T>,
    first: Iter,
    last: Iter,
) where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    Iter: Distance + UnwrapRange<pair<*const T, *const T>>,
{
    ElementsAreArrayMatcher::<T>::construct::<Iter>(ret, first, last);
}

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
#[inline]
pub unsafe fn a<T: Copy, U: Copy>(ret: *mut Matcher<T, U>)
where
    Matcher<T, U>: Construct<*const AnythingMatcher, *const AnythingMatcher, ()>,
{
    <Matcher<T, U> as Construct<*const AnythingMatcher, *const AnythingMatcher, ()>>::construct(ret, __STATIC.p());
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
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, StrEqualityMatcher);
        StrEqualityMatcher::construct(
            t_2.p(),
            {
                <basic_string<i8>>::construct_with_s(t.p(), str_ as *const i8, rt::zeroed!(allocator<i8>));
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
#[cfg(feature = "unittests")]
pub unsafe fn has_substr<const N: usize>(ret: *mut PolymorphicMatcher<HasSubstrMatcher>, substring: *const [i8; N]) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, HasSubstrMatcher);
        HasSubstrMatcher::construct(t_2.p(), {
            <basic_string<i8>>::construct_with_s(t.p(), substring as *const i8, rt::zeroed!(allocator<i8>));
            t.live()
        });
        make_polymorphic_matcher::<HasSubstrMatcher>(ret, t_2.live());
    }
}

/// Matches a string that ends with 'suffix' (case-sensitive).
#[cfg(feature = "unittests")]
pub unsafe fn ends_with<const N: usize>(ret: *mut PolymorphicMatcher<EndsWithMatcher>, suffix: *const [i8; N]) {
    {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, EndsWithMatcher);
        EndsWithMatcher::construct(t_2.p(), {
            <basic_string<i8>>::construct_with_s(t.p(), suffix as *const i8, rt::zeroed!(allocator<i8>));
            t.live()
        });
        make_polymorphic_matcher::<EndsWithMatcher>(ret, t_2.live());
    }
}

pub unsafe fn elements_are_i8<const N: usize>(matchers: *const [i8; N]) -> ElementsAreMatcher<tuple<*const i8>> {
    ElementsAreMatcher::new(make_tuple_i8::<N>(matchers))
}

pub unsafe fn elements_are_2<Args0: Copy>(
    matchers: Args0,
    matchers_2: Args0,
    matchers_3: Args0,
    matchers_4: Args0,
    matchers_5: Args0,
    matchers_6: Args0,
) -> ElementsAreMatcher<
    tuple_9<Args0, Args0, Args0, Args0, Args0, Args0, TupleImpl1_2<Args0, Args0, Args0, Args0, Args0, Args0>>,
> {
    ElementsAreMatcher::new_2(&make_tuple_4::<Args0>(
        matchers, matchers_2, matchers_3, matchers_4, matchers_5, matchers_6,
    ))
}

pub unsafe fn elements_are<Args0: Copy>(
    matchers: Args0,
    matchers_2: Args0,
) -> ElementsAreMatcher<tuple_2<Args0, Args0>> {
    ElementsAreMatcher::new(make_tuple_2::<Args0>(matchers, matchers_2))
}

pub unsafe fn elements_are_3<Args0: Copy>(matchers: Args0) -> ElementsAreMatcher<tuple<Args0>> {
    ElementsAreMatcher::new(make_tuple_13::<Args0>(matchers))
}

pub unsafe fn any_of<Args0: Copy>(matchers: Args0, matchers_2: Args0) -> VariadicMatcher<Args0> {
    VariadicMatcher::new(matchers, matchers_2)
}

#[cfg(feature = "unittests")]
macro_rules! expect_that {
    ($gtest_ar:ident, $t:ident, $t_2:ident, $_gtest_ar:ident, $a:ident, $value:expr, $message:expr) => {
        {
            let mut $gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            {
                rt::temp!($t, crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher<crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher>);
                rt::temp!($t_2, crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher<crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher>>);
                crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher_3::<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher<crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher>>($t_2.p(), {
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
                crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher_3::<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher<crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher>>(t_2.p(), {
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
