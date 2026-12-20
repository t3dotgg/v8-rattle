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

use crate::include::v8_maybe::{Dtor, NewWithZone};
use crate::lib::iterator::back_insert_iterator;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::tuple::{
    NewWithFn, TupleI32I32I32, make_tuple_i8, make_tuple_with_2_args_3, make_tuple_with_6_args_2,
    make_tuple_with_arg_2, tuple, tuple_1, tuple_1_3, tuple_4, tuple_6,
};
use crate::lib::type_traits::{false_type, integral_constant};
use crate::lib::vector::vector;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::NewWithScopesClosure;
use std::marker::PhantomData;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::{Message, print_message};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::universal_print_4;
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
use crate::lib::vector::{
    VectorBasicBlock, VectorI32Matcher, VectorNodeMatcher, VectorNodeMatcher_2, VectorTryAbortResult, VectorU32Matcher,
    VectorU8Matcher,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleEmbedderStackState, TupleF64, TupleFnFunctionRef, TupleGCConfig, TupleIsolateU32, TupleStringHasSubstrMatcher,
    TupleTryAbortResultEqMatcher,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AllOfMatcherImpl, ContainsMatcher, EndsWithMatcher, FieldMatcher, FloatingEqMatcher, HasSubstrMatcher,
    StartsWithMatcher, StrEqualityMatcher, UnorderedElementsAreArrayMatcher, match_print_and_explain_f64,
    match_print_and_explain_i8, match_print_and_explain_node, match_print_and_explain_status,
    match_print_and_explain_string, match_print_and_explain_task,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::UniversalPrinterArray;
#[cfg(feature = "unittests")]
use crate::testing::gmock_support::{
    BitEqMatcherP, BitEqMatcherPGmockImpl, IsInt32MatcherP, IsInt32MatcherPGmockImpl, IsNaNMatcher,
    IsNaNMatcherGmockImpl, IsStringMatcherP, IsUndefinedMatcher, IsUndefinedMatcherGmockImpl,
};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_more_matchers::IsEmptyMatcher;
#[cfg(feature = "v8")]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{Matcher, MatcherInterface};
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
    TupleMatcher, TupleMatcherMatcher, get_copy_0_tuple, get_copy_0_tuple_2, get_copy_1_tuple, get_copy_1_tuple_2,
    get_copy_tuple_7, tuple_0, tuple_1_2, tuple_1_4, tuple_2,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::unordered_set::UnorderedSetString;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::{integer_sequence_1, pair};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::VectorConstructTransaction;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::{hashing, template_utils};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::Shl;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::small_vector::Distance;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::template_utils::GetOperation;
#[cfg(not(feature = "libv8.so"))]
use crate::src::maglev::maglev_known_node_aspects;
#[cfg(not(feature = "libv8.so"))]
use crate::src::maglev::maglev_known_node_aspects::Begin;
#[cfg(not(feature = "libv8.so"))]
use rt::offset_of;
#[cfg(not(feature = "libv8.so"))]
use std::ptr;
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
use crate::src::compiler::node::{NodeInputs, NodeUses};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::schedule::BasicBlock;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::assembler;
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
use crate::src::objects::swiss_hash_table_helpers::{BitMask, TrailingZeros};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::tasks::cancelable_task::TryAbortResult;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone_containers::{BasicBlockVector, NodeVector, ZoneVector};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    DescribeTo, EqMatcher, MatchResultListener, MatcherBase, MatcherDescriberInterface, MatcherTask,
    MatcherUseCounterFeature, NewCopy, NewIsEmptyMatcher, NewMove, PolymorphicMatcher,
    PolymorphicMatcherMonomorphicImpl, make_polymorphic_matcher, make_polymorphic_matcher_2,
};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    Print, PrintTo, UniversalPrinter, print_to_string_3, print_to_string_ptr, universal_print, universal_print_2,
    universal_print_3, universal_print_ptr,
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
        type_info: ptr::null(),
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
    pub _of: PhantomData<(T, M)>,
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
    pub unsafe fn cast<U: Copy, V: Copy, const N: bool, W: Copy, const K: usize, X: Copy>(
        ret: *mut U,
        polymorphic_matcher_or_value: V,
    ) where
        Self: CastImpl<U, V, N, W, K, X>,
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
        <Self as CastImpl<U, V, N, W, K, X>>::cast_impl(
            ret,
            polymorphic_matcher_or_value,
            false_type { _empty: 0, _of: PhantomData },
            false_type { _empty: 0, _of: PhantomData },
        );
    }

    #[inline]
    pub unsafe fn cast_impl<U: Copy, V: Copy, W: Copy, const N: usize, X: Copy>(
        ret: *mut U,
        polymorphic_matcher_or_value: V,
        p2: false_type,
        p3: false_type,
    ) where
        M: ToMatcher<U, V, *const T, W, N, X>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <M as ToMatcher<U, V, *const T, W, N, X>>::to_matcher(ret, polymorphic_matcher_or_value);
    }

    #[inline]
    pub unsafe fn cast_impl_ignore<U: Copy, V: Copy>(
        ret: *mut U,
        polymorphic_matcher_or_value: V,
        p2: false_type,
        p3: false_type,
    ) where
        U: ConstructWithValueAndValue<V>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <U as ConstructWithValueAndValue<V>>::construct(ret, polymorphic_matcher_or_value);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_no_ignore<U: Copy>(
        ret: *mut Matcher<*const T, T>,
        polymorphic_matcher_or_value: *const M,
        p2: false_type,
        p3: false_type,
    ) where
        MatcherBaseImpl<M, U>: Apply<*const T, T>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        MatcherBaseImpl::<M, U>::to_matcher::<*const T, T>(
            ret,
            polymorphic_matcher_or_value as *const MatcherBaseImpl<M, U>,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_no_ignore_2<U: Copy>(
        ret: *mut Matcher<*const T, T>,
        polymorphic_matcher_or_value: M,
        p2: false_type,
        p3: false_type,
    ) where
        Matcher<*const T, T>: ConstructF64<T>,
        U: New,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        MatcherBaseImpl_2::to_matcher::<_, _, U>(ret, MatcherBaseImpl_2::<M> { _empty: 0, _of: PhantomData });
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> MatcherCastImpl<*const T, EqMatcher<U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_eq_matcher<V: Copy>(
        ret: *mut V,
        polymorphic_matcher_or_value: *const EqMatcher<U>,
        p2: false_type,
        p3: false_type,
    ) where
        V: ConstructWithValueStr<*const EqMatcher<U>, *const EqMatcher<U>>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <V as ConstructWithValueStr<*const EqMatcher<U>, *const EqMatcher<U>>>::construct(
            ret,
            polymorphic_matcher_or_value,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> MatcherCastImpl<*const T, PolymorphicMatcher<U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_polymorphic_matcher(
        ret: *mut Matcher<*const T, T>,
        polymorphic_matcher_or_value: *const PolymorphicMatcher<U>,
        p2: false_type,
        p3: false_type,
    ) where
        Matcher<*const T, T>: ConstructI8<T>,
        PolymorphicMatcherMonomorphicImpl<U, *const T>: NewIsEmptyMatcher<U>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        PolymorphicMatcher::<U>::to_matcher_2::<T>(ret, polymorphic_matcher_or_value);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, const N: i32, const M: i32> MatcherCastImpl<*const BitMask<T, N, M>, ElementsAreMatcher<tuple_0>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_tuple(
        ret: *mut Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<tuple_0>,
        p2: false_type,
        p3: false_type,
    ) where
        Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>: Construct<BitMask<T, N, M>>,
        ElementsAreMatcherImpl<*const BitMask<T, N, M>>:
            NewWithFirst<Matcher<*const i32, i32>, __wrap_iter<*mut Matcher<*const i32, i32>>>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        ElementsAreMatcher::to_matcher_bit_mask(ret, polymorphic_matcher_or_value);
    }
}

pub trait CastImpl<T, U, const IGNORE: bool, V, const N: usize, W>: Sized {
    unsafe fn cast_impl(ret: *mut T, polymorphic_matcher_or_value: U, p2: false_type, p3: false_type);
}

impl<U: Copy, V: Copy, T: Copy, M: Copy, const N: bool, W: Copy, const K: usize, X: Copy> Cast<U, V, N, W, K, X>
    for MatcherCastImpl<*const T, M>
where
    Self: CastImpl<U, V, N, W, K, X>,
{
    #[inline(always)]
    unsafe fn cast(ret: *mut U, polymorphic_matcher_or_value: V) {
        MatcherCastImpl::<*const T, M>::cast::<U, V, N, W, K, X>(ret, polymorphic_matcher_or_value)
    }
}

pub trait ToMatcher<T, U, Container, V, const N: usize, W>: Sized {
    unsafe fn to_matcher(ret: *mut T, this: U);
}

pub trait ConstructWithValueStr<T, M>: Sized {
    unsafe fn construct(this: *mut Self, m: T);
}

pub trait ConstructWithValueAndValue<T>: Sized {
    unsafe fn construct(this: *mut Self, value: T);
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const *mut i8, PolymorphicMatcher<StrEqualityMatcher>> as CastImpl<Matcher<*const *mut i8, *mut i8>, *const PolymorphicMatcher<StrEqualityMatcher>, false, (), 0, ()>: cast_impl(ret: *mut Matcher<*const *mut i8, *mut i8>, polymorphic_matcher_or_value: *const PolymorphicMatcher<StrEqualityMatcher>, p2: false_type, p3: false_type) = Self::cast_impl::<Matcher<*const *mut i8, *mut i8>, *const PolymorphicMatcher<StrEqualityMatcher>, *mut i8, 0, ()>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const i32, VariadicMatcher<TupleI32I32>> as CastImpl<Matcher<*const i32, i32>, *const VariadicMatcher<TupleI32I32>, false, (), 0, ()>: cast_impl(ret: *mut Matcher<*const i32, i32>, polymorphic_matcher_or_value: *const VariadicMatcher<TupleI32I32>, p2: false_type, p3: false_type) = Self::cast_impl::<Matcher<*const i32, i32>, *const VariadicMatcher<TupleI32I32>, i32, 0, AnyOfMatcherImpl<*const i32, Matcher<*const i32, i32>>>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const MapI32UseCounterFeature, UnorderedElementsAreArrayMatcher> as CastImpl<Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature>, *const UnorderedElementsAreArrayMatcher, false, (), 0, ()>: cast_impl(ret: *mut Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature>, polymorphic_matcher_or_value: *const UnorderedElementsAreArrayMatcher, p2: false_type, p3: false_type) = Self::cast_impl::<Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature>, *const UnorderedElementsAreArrayMatcher, (), 0, ()>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, const N: usize, W: Copy>
    CastImpl<Matcher<*const span<i32, T>, span<i32, T>>, *const U, false, V, N, W>
    for MatcherCastImpl<*const span<i32, T>, U>
where
    U: ToMatcher<Matcher<*const span<i32, T>, span<i32, T>>, *const U, *const span<i32, T>, V, N, W>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const span<i32, T>, span<i32, T>>,
        polymorphic_matcher_or_value: *const U,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const span<i32, T>, U>::cast_impl::<
            Matcher<*const span<i32, T>, span<i32, T>>,
            *const U,
            V,
            N,
            W,
        >(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CastImpl<MatcherString, *const PolymorphicMatcher<T>, false, (), 0, ()>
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
        MatcherCastImpl::<*const string, PolymorphicMatcher<T>>::cast_impl::<
            MatcherString,
            *const PolymorphicMatcher<T>,
            string,
            0,
            (),
        >(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, const N: usize, W: Copy>
    CastImpl<Matcher<*const vector<T, allocator<T>>, vector<T, allocator<T>>>, *const U, false, V, N, W>
    for MatcherCastImpl<*const vector<T, allocator<T>>, U>
where
    U: ToMatcher<
            Matcher<*const vector<T, allocator<T>>, vector<T, allocator<T>>>,
            *const U,
            *const vector<T, allocator<T>>,
            V,
            N,
            W,
        >,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const vector<T, allocator<T>>, vector<T, allocator<T>>>,
        polymorphic_matcher_or_value: *const U,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const vector<T, allocator<T>>, U>::cast_impl::<
            Matcher<*const vector<T, allocator<T>>, vector<T, allocator<T>>>,
            *const U,
            V,
            N,
            W,
        >(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const [u32; 4], ElementsAreMatcherI32> as CastImpl<Matcher<*const [u32; 4], [u32; 4]>, *const ElementsAreMatcherI32, false, (), 0, ()>: cast_impl(ret: *mut Matcher<*const [u32; 4], [u32; 4]>, polymorphic_matcher_or_value: *const ElementsAreMatcherI32, p2: false_type, p3: false_type) = Self::cast_impl::<Matcher<*const [u32; 4], [u32; 4]>, *const ElementsAreMatcherI32, Matcher<*const u32, u32>, 4, u32>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, const N: usize, V: Copy>
    CastImpl<Matcher<*const ConstVector<i32>, ConstVector<i32>>, *const T, false, U, N, V>
    for MatcherCastImpl<*const ConstVector<i32>, T>
where
    T: ToMatcher<Matcher<*const ConstVector<i32>, ConstVector<i32>>, *const T, *const ConstVector<i32>, U, N, V>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const ConstVector<i32>, ConstVector<i32>>,
        polymorphic_matcher_or_value: *const T,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const ConstVector<i32>, T>::cast_impl::<
            Matcher<*const ConstVector<i32>, ConstVector<i32>>,
            *const T,
            U,
            N,
            V,
        >(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplI32Vector_3 as CastImpl<Matcher<*const Vector<i32>, Vector<i32>>, *const ElementsAreMatcher<tuple<i32, i32, i32>>, false, (), 0, ()>: cast_impl(ret: *mut Matcher<*const Vector<i32>, Vector<i32>>, polymorphic_matcher_or_value: *const ElementsAreMatcher<tuple<i32, i32, i32>>, p2: false_type, p3: false_type) = Self::cast_impl::<Matcher<*const Vector<i32>, Vector<i32>>, *const ElementsAreMatcher<tuple<i32, i32, i32>>, Matcher<*const i32, i32>, 3, i32>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const TryAbortResult, VariadicMatcher<TupleTryAbortResultEqMatcher>> as CastImpl<Matcher<*const TryAbortResult, TryAbortResult>, *const VariadicMatcher<TupleTryAbortResultEqMatcher>, false, (), 0, ()>: cast_impl(ret: *mut Matcher<*const TryAbortResult, TryAbortResult>, polymorphic_matcher_or_value: *const VariadicMatcher<TupleTryAbortResultEqMatcher>, p2: false_type, p3: false_type) = Self::cast_impl::<Matcher<*const TryAbortResult, TryAbortResult>, *const VariadicMatcher<TupleTryAbortResultEqMatcher>, TryAbortResult, 0, AnyOfMatcherImpl<*const TryAbortResult>>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize, X: Copy>
    CastImpl<Matcher<*const ZoneVector<*mut T>, ZoneVector<*mut T>>, U, false, W, N, X>
    for MatcherCastImpl<*const ZoneVector<*mut T>, V>
where
    V: ToMatcher<Matcher<*const ZoneVector<*mut T>, ZoneVector<*mut T>>, U, *const ZoneVector<*mut T>, W, N, X>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const ZoneVector<*mut T>, ZoneVector<*mut T>>,
        polymorphic_matcher_or_value: U,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const ZoneVector<*mut T>, V>::cast_impl::<
            Matcher<*const ZoneVector<*mut T>, ZoneVector<*mut T>>,
            U,
            W,
            N,
            X,
        >(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize>
    CastImpl<Matcher<*const BasicBlock, BasicBlock>, *const ElementsAreMatcher<T>, false, (), N, ()>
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
        MatcherCastImpl::<*const BasicBlock, ElementsAreMatcher<T>>::cast_impl::<
            Matcher<*const BasicBlock, BasicBlock>,
            *const ElementsAreMatcher<T>,
            Matcher<*const *mut Node, *mut Node>,
            N,
            *mut Node,
        >(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, const N: usize, V: Copy>
    CastImpl<Matcher<*const NodeInputs, NodeInputs>, *const T, false, U, N, V> for MatcherCastImpl<*const NodeInputs, T>
where
    T: ToMatcher<Matcher<*const NodeInputs, NodeInputs>, *const T, *const NodeInputs, U, N, V>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const NodeInputs, NodeInputs>,
        polymorphic_matcher_or_value: *const T,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const NodeInputs, T>::cast_impl::<Matcher<*const NodeInputs, NodeInputs>, *const T, U, N, V>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, const N: usize, W: Copy> CastImpl<Matcher<*const NodeUses, NodeUses>, T, false, V, N, W>
    for MatcherCastImpl<*const NodeUses, U>
where
    U: ToMatcher<Matcher<*const NodeUses, NodeUses>, T, *const NodeUses, V, N, W>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const NodeUses, NodeUses>,
        polymorphic_matcher_or_value: T,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const NodeUses, U>::cast_impl::<Matcher<*const NodeUses, NodeUses>, T, V, N, W>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, const M: i32>
    CastImpl<
        Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>,
        *const ElementsAreMatcher<TupleI32I32I32>,
        false,
        (),
        0,
        (),
    > for MatcherCastImpl<*const BitMask<T, N, M>, ElementsAreMatcher<TupleI32I32I32>>
where
    Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>: Construct<BitMask<T, N, M>>,
    ElementsAreMatcherImpl<*const BitMask<T, N, M>>:
        NewWithFirst<Matcher<*const i32, i32>, __wrap_iter<*mut Matcher<*const i32, i32>>>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<TupleI32I32I32>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const BitMask<T, N, M>, ElementsAreMatcher<TupleI32I32I32>>::cast_impl::<
            Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>,
            *const ElementsAreMatcher<TupleI32I32I32>,
            Matcher<*const i32, i32>,
            6,
            i32,
        >(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, const M: i32>
    CastImpl<
        Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>,
        *const ElementsAreMatcher<tuple<i32, i32, i32>>,
        false,
        (),
        0,
        (),
    > for MatcherCastImpl<*const BitMask<T, N, M>, ElementsAreMatcher<tuple<i32, i32, i32>>>
where
    Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>: Construct<BitMask<T, N, M>>,
    ElementsAreMatcherImpl<*const BitMask<T, N, M>>:
        NewWithFirst<Matcher<*const i32, i32>, __wrap_iter<*mut Matcher<*const i32, i32>>>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<tuple<i32, i32, i32>>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const BitMask<T, N, M>, ElementsAreMatcher<tuple<i32, i32, i32>>>::cast_impl::<
            Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>,
            *const ElementsAreMatcher<tuple<i32, i32, i32>>,
            Matcher<*const i32, i32>,
            3,
            i32,
        >(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, const M: i32>
    CastImpl<
        Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>,
        *const ElementsAreMatcher<TupleI32I32>,
        false,
        (),
        0,
        (),
    > for MatcherCastImpl<*const BitMask<T, N, M>, ElementsAreMatcher<TupleI32I32>>
where
    Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>: Construct<BitMask<T, N, M>>,
    ElementsAreMatcherImpl<*const BitMask<T, N, M>>:
        NewWithFirst<Matcher<*const i32, i32>, __wrap_iter<*mut Matcher<*const i32, i32>>>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<TupleI32I32>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const BitMask<T, N, M>, ElementsAreMatcher<TupleI32I32>>::cast_impl::<
            Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>,
            *const ElementsAreMatcher<TupleI32I32>,
            Matcher<*const i32, i32>,
            2,
            i32,
        >(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, const M: i32>
    CastImpl<Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>, *const ElementsAreMatcher<tuple_1_3>, false, (), 0, ()>
    for MatcherCastImpl<*const BitMask<T, N, M>, ElementsAreMatcher<tuple_1_3>>
where
    Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>: Construct<BitMask<T, N, M>>,
    ElementsAreMatcherImpl<*const BitMask<T, N, M>>:
        NewWithFirst<Matcher<*const i32, i32>, __wrap_iter<*mut Matcher<*const i32, i32>>>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<tuple_1_3>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const BitMask<T, N, M>, ElementsAreMatcher<tuple_1_3>>::cast_impl::<
            Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>,
            *const ElementsAreMatcher<tuple_1_3>,
            Matcher<*const i32, i32>,
            1,
            i32,
        >(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplNode as CastImpl<Matcher<*const *mut Node, *mut Node>, *const VariadicMatcher<tuple_2<*mut Node, *mut Node>>, false, (), 0, ()>: cast_impl(ret: *mut Matcher<*const *mut Node, *mut Node>, polymorphic_matcher_or_value: *const VariadicMatcher<tuple_2<*mut Node, *mut Node>>, p2: false_type, p3: false_type) = Self::cast_impl::<Matcher<*const *mut Node, *mut Node>, *const VariadicMatcher<tuple_2<*mut Node, *mut Node>>, *mut Node, 0, AnyOfMatcherImpl<*const *mut Node, Matcher<*const *mut Node, *mut Node>>>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const EmbedderStackState, EmbedderStackState> as CastImpl<Matcher<*const EmbedderStackState, EmbedderStackState>, EmbedderStackState, true, (), 0, ()>: cast_impl(ret: *mut Matcher<*const EmbedderStackState, EmbedderStackState>, polymorphic_matcher_or_value: EmbedderStackState, p2: false_type, p3: false_type) = Self::cast_impl_ignore::<Matcher<*const EmbedderStackState, EmbedderStackState>, EmbedderStackState>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const f64, f64> as CastImpl<Matcher<*const f64, f64>, f64, true, (), 0, ()>: cast_impl(ret: *mut Matcher<*const f64, f64>, polymorphic_matcher_or_value: f64, p2: false_type, p3: false_type) = Self::cast_impl_ignore::<Matcher<*const f64, f64>, f64>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const i32, i32> as CastImpl<Matcher<*const i32, i32>, i32, true, (), 0, ()>: cast_impl(ret: *mut Matcher<*const i32, i32>, polymorphic_matcher_or_value: i32, p2: false_type, p3: false_type) = Self::cast_impl_ignore::<Matcher<*const i32, i32>, i32>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplUseCounterFeature as CastImpl<MatcherUseCounterFeature, pair<UseCounterFeature, i32>, true, (), 0, ()>: cast_impl(ret: *mut MatcherUseCounterFeature, polymorphic_matcher_or_value: pair<UseCounterFeature, i32>, p2: false_type, p3: false_type) = Self::cast_impl_ignore::<MatcherUseCounterFeature, pair<UseCounterFeature, i32>>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const string, *const i8> as CastImpl<MatcherString, *const i8, true, (), 0, ()>: cast_impl(ret: *mut MatcherString, polymorphic_matcher_or_value: *const i8, p2: false_type, p3: false_type) = Self::cast_impl_ignore::<MatcherString, *const i8>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const string, string> as CastImpl<MatcherString, *const string, true, (), 0, ()>: cast_impl(ret: *mut MatcherString, polymorphic_matcher_or_value: *const string, p2: false_type, p3: false_type) = Self::cast_impl_ignore::<MatcherString, *const string>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const u8, u8> as CastImpl<Matcher<*const u8, u8>, u8, true, (), 0, ()>: cast_impl(ret: *mut Matcher<*const u8, u8>, polymorphic_matcher_or_value: u8, p2: false_type, p3: false_type) = Self::cast_impl_ignore::<Matcher<*const u8, u8>, u8>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const u16, u16> as CastImpl<Matcher<*const u16, u16>, u16, true, (), 0, ()>: cast_impl(ret: *mut Matcher<*const u16, u16>, polymorphic_matcher_or_value: u16, p2: false_type, p3: false_type) = Self::cast_impl_ignore::<Matcher<*const u16, u16>, u16>);

#[cfg(feature = "unittests")]
impl<T: Copy> CastImpl<Matcher<*const *mut T, *mut T>, *mut T, true, (), 0, ()>
    for MatcherCastImpl<*const *mut T, *mut T>
where
    Matcher<*const *mut T, *mut T>: ConstructWithValueAndValue<*mut T>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const *mut T, *mut T>,
        polymorphic_matcher_or_value: *mut T,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const *mut T, *mut T>::cast_impl_ignore::<Matcher<*const *mut T, *mut T>, *mut T>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const f64, i32> as CastImpl<Matcher<*const f64, f64>, i32, true, (), 0, ()>: cast_impl(ret: *mut Matcher<*const f64, f64>, polymorphic_matcher_or_value: i32, p2: false_type, p3: false_type) = Self::cast_impl_f64);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const f64, BitEqMatcherP<f64, TupleF64>> as CastImpl<Matcher<*const f64, f64>, *const BitEqMatcherP<f64, TupleF64>, false, (), 0, ()>: cast_impl(ret: *mut Matcher<*const f64, f64>, polymorphic_matcher_or_value: *const BitEqMatcherP<f64, TupleF64>, p2: false_type, p3: false_type) = Self::cast_impl_no_ignore::<TupleF64>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> CastImpl<Matcher<*const Local<Value>, Local<Value>>, *const T, false, U, 0, ()>
    for MatcherCastImpl<*const Local<Value>, T>
where
    MatcherBaseImpl<T, U>: Apply<*const Local<Value>, Local<Value>>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const Local<Value>, Local<Value>>,
        polymorphic_matcher_or_value: *const T,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const Local<Value>, T>::cast_impl_no_ignore::<U>(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const f64, IsNaNMatcher> as CastImpl<Matcher<*const f64, f64>, IsNaNMatcher, false, (), 0, ()>: cast_impl(ret: *mut Matcher<*const f64, f64>, polymorphic_matcher_or_value: IsNaNMatcher, p2: false_type, p3: false_type) = Self::cast_impl_no_ignore_2::<IsNaNMatcherGmockImpl<*const f64>>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const Local<Value>, IsUndefinedMatcher> as CastImpl<Matcher<*const Local<Value>, Local<Value>>, IsUndefinedMatcher, false, (), 0, ()>: cast_impl(ret: *mut Matcher<*const Local<Value>, Local<Value>>, polymorphic_matcher_or_value: IsUndefinedMatcher, p2: false_type, p3: false_type) = Self::cast_impl_no_ignore_2::<IsUndefinedMatcherGmockImpl>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const f64, FloatingEqMatcher> as CastImpl<Matcher<*const f64, f64>, *const FloatingEqMatcher, false, (), 0, ()>: cast_impl(ret: *mut Matcher<*const f64, f64>, polymorphic_matcher_or_value: *const FloatingEqMatcher, p2: false_type, p3: false_type) = Self::cast_impl_f64);

#[cfg(feature = "unittests")]
impl<T: Copy> CastImpl<MatcherString, *const EqMatcher<T>, false, (), 0, ()>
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
rt::forward!(MatcherCastImpl<*const usize, EqMatcher<u32>> as CastImpl<Matcher<*const usize, usize>, *const EqMatcher<u32>, false, (), 0, ()>: cast_impl(ret: *mut Matcher<*const usize, usize>, polymorphic_matcher_or_value: *const EqMatcher<u32>, p2: false_type, p3: false_type) = Self::cast_impl_eq_matcher::<Matcher<*const usize, usize>>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const TryAbortResult, EqMatcher<TryAbortResult>> as CastImpl<Matcher<*const TryAbortResult, TryAbortResult>, *const EqMatcher<TryAbortResult>, false, (), 0, ()>: cast_impl(ret: *mut Matcher<*const TryAbortResult, TryAbortResult>, polymorphic_matcher_or_value: *const EqMatcher<TryAbortResult>, p2: false_type, p3: false_type) = Self::cast_impl_eq_matcher::<Matcher<*const TryAbortResult, TryAbortResult>>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplTask as CastImpl<MatcherTask, *const PolymorphicMatcher<IsNullMatcher>, false, (), 0, ()>: cast_impl(ret: *mut MatcherTask, polymorphic_matcher_or_value: *const PolymorphicMatcher<IsNullMatcher>, p2: false_type, p3: false_type) = Self::cast_impl_polymorphic_matcher);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const UnorderedSetString, PolymorphicMatcher<IsEmptyMatcher>> as CastImpl<Matcher<*const UnorderedSetString, UnorderedSetString>, *const PolymorphicMatcher<IsEmptyMatcher>, false, (), 0, ()>: cast_impl(ret: *mut Matcher<*const UnorderedSetString, UnorderedSetString>, polymorphic_matcher_or_value: *const PolymorphicMatcher<IsEmptyMatcher>, p2: false_type, p3: false_type) = Self::cast_impl_polymorphic_matcher);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const *mut Node, PolymorphicMatcher<IsNullMatcher>> as CastImpl<Matcher<*const *mut Node, *mut Node>, *const PolymorphicMatcher<IsNullMatcher>, false, (), 0, ()>: cast_impl(ret: *mut Matcher<*const *mut Node, *mut Node>, polymorphic_matcher_or_value: *const PolymorphicMatcher<IsNullMatcher>, p2: false_type, p3: false_type) = Self::cast_impl_polymorphic_matcher);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const u8, i32> as CastImpl<Matcher<*const u8, u8>, i32, true, (), 0, ()>: cast_impl(ret: *mut Matcher<*const u8, u8>, polymorphic_matcher_or_value: i32, p2: false_type, p3: false_type) = Self::cast_impl_u8);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const u32, i32> as CastImpl<Matcher<*const u32, u32>, i32, true, (), 0, ()>: cast_impl(ret: *mut Matcher<*const u32, u32>, polymorphic_matcher_or_value: i32, p2: false_type, p3: false_type) = Self::cast_impl_u32);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, const M: i32>
    CastImpl<Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>, *const ElementsAreMatcher<tuple_0>, false, (), 0, ()>
    for MatcherCastImpl<*const BitMask<T, N, M>, ElementsAreMatcher<tuple_0>>
where
    Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>: Construct<BitMask<T, N, M>>,
    ElementsAreMatcherImpl<*const BitMask<T, N, M>>:
        NewWithFirst<Matcher<*const i32, i32>, __wrap_iter<*mut Matcher<*const i32, i32>>>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: *mut Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>,
        polymorphic_matcher_or_value: *const ElementsAreMatcher<tuple_0>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<*const BitMask<T, N, M>, ElementsAreMatcher<tuple_0>>::cast_impl_tuple(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<*const *mut Node, *mut rt::c_void> as CastImpl<Matcher<*const *mut Node, *mut Node>, *const *mut rt::c_void, true, (), 0, ()>: cast_impl(ret: *mut Matcher<*const *mut Node, *mut Node>, polymorphic_matcher_or_value: *const *mut rt::c_void, p2: false_type, p3: false_type) = Self::cast_impl_node);

/// This more specialized version is used when matcher_cast()'s argument
/// is already a Matcher.  This only compiles when type T can be
/// statically converted to type U.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherCastImplMatcher<T, M> {
    pub _empty: u8,
    pub _of: PhantomData<(T, M)>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherCastImplImpl<T, M> {
    pub base: MatcherInterface<T>,
    pub source_matcher: M,
    pub _of: PhantomData<T>,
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

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> MatcherCastImplMatcher<*const T, Matcher<U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast(ret: *mut Matcher<*const T, T>, source_matcher: *const Matcher<U>)
    where
        Matcher<*const T, T>: ConstructI8<T>,
        MatcherCastImplImpl<*const T, Matcher<U>>: NewWithSourceMatcher<U>,
    {
        <Matcher<*const T, T> as ConstructI8<T>>::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<MatcherCastImplImpl<*const T, Matcher<U>>>())
                    as *mut MatcherCastImplImpl<*const T, Matcher<U>>,
                <MatcherCastImplImpl<*const T, Matcher<U>> as NewWithSourceMatcher<U>>::new(source_matcher),
            ) as *const MatcherInterface<*const T>,
        );
    }
}

#[cfg(feature = "unittests")]
pub trait NewWithSourceMatcher<T>: Sized {
    unsafe fn new(source_matcher: *const Matcher<T>) -> Self;
}

#[cfg(feature = "unittests")]
pub trait ConstructI8<T>: Sized {
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterface<*const T>);
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Cast<Matcher<*const T, T>, *const Matcher<U>, false, (), 0, ()>
    for MatcherCastImplMatcher<*const T, Matcher<U>>
where
    Matcher<*const T, T>: ConstructI8<T>,
    MatcherCastImplImpl<*const T, Matcher<U>>: NewWithSourceMatcher<U>,
{
    #[inline(always)]
    unsafe fn cast(ret: *mut Matcher<*const T, T>, source_matcher: *const Matcher<U>) {
        MatcherCastImplMatcher::<*const T, Matcher<U>>::cast(ret, source_matcher)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<Context>, Matcher<*mut Node>> as NewWithSourceMatcher<*mut Node>: new(source_matcher: *const Matcher<*mut Node>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<Int32T>, Matcher<*mut Node>> as NewWithSourceMatcher<*mut Node>: new(source_matcher: *const Matcher<*mut Node>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<IntPtrT>, Matcher<*mut Node>> as NewWithSourceMatcher<*mut Node>: new(source_matcher: *const Matcher<*mut Node>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<Object>, Matcher<*mut Node>> as NewWithSourceMatcher<*mut Node>: new(source_matcher: *const Matcher<*mut Node>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<Smi>, Matcher<*mut Node>> as NewWithSourceMatcher<*mut Node>: new(source_matcher: *const Matcher<*mut Node>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<Uint32T>, Matcher<*mut Node>> as NewWithSourceMatcher<*mut Node>: new(source_matcher: *const Matcher<*mut Node>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<UintPtrT>, Matcher<*mut Node>> as NewWithSourceMatcher<*mut Node>: new(source_matcher: *const Matcher<*mut Node>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const Status, Matcher<Status>> as NewWithSourceMatcher<Status>: new(source_matcher: *const Matcher<Status>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const *mut Node, Matcher<*mut Node>> as NewWithSourceMatcher<*mut Node>: new(source_matcher: *const Matcher<*mut Node>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<Context>, Matcher<*mut Node>> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = Self::describe_to);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<Int32T>, Matcher<*mut Node>> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = Self::describe_to);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<IntPtrT>, Matcher<*mut Node>> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = Self::describe_to);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<Object>, Matcher<*mut Node>> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = Self::describe_to);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<Smi>, Matcher<*mut Node>> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = Self::describe_to);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<Uint32T>, Matcher<*mut Node>> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = Self::describe_to);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const TNode<UintPtrT>, Matcher<*mut Node>> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = Self::describe_to);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<*const Status, Matcher<Status>> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = Self::describe_to);

/// This even more specialized version is used for efficiently casting
/// a matcher to its own type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherCastImplMatcher_2<T, M> {
    pub _empty: u8,
    pub _of: PhantomData<(T, M)>,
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

impl<M: Copy, T: Copy> Cast<M, *const M, false, (), 0, ()> for MatcherCastImplMatcher_2<T, M>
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
    pub _of: PhantomData<Derived>,
}

#[cfg(not(feature = "libv8.so"))]
impl<Derived: Copy> MatcherBaseImpl_2<Derived> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_matcher<T: Copy, U: Copy, V: Copy>(ret: *mut Matcher<T, U>, this: Self)
    where
        Matcher<T, U>: ConstructF64<U>,
        V: New,
    {
        // NOLINT(runtime/explicit)
        <Matcher<T, U> as ConstructF64<U>>::construct(
            ret,
            rt::new_at(rt::operator_new(size_of::<V>()) as *mut V, <V as New>::new())
                as *const MatcherInterface<*const U>,
        );
    }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "unittests")]
pub trait ConstructF64<T>: Sized {
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterface<*const T>);
}

/// Template specialization for Matcher with parameters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBaseImpl<Derived, T = tuple_1_3> {
    pub params: T,
    pub _of: PhantomData<Derived>,
}

impl<Derived: Copy, T: Copy> MatcherBaseImpl<Derived, T> {
    /// Mark the constructor explicit for single argument T to avoid implicit
    /// conversions.
    #[inline]
    pub unsafe fn new<U: Copy>(params: U) -> Self
    where
        T: NewWithScopesClosure<U, U>,
    {
        Self { params: <T as NewWithScopesClosure<U, U>>::new(params), _of: PhantomData }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_matcher<F: Copy, U: Copy>(ret: *mut Matcher<F, U>, this: *const Self)
    where
        Self: Apply<F, U>,
    {
        // NOLINT(runtime/explicit)
        <Self as Apply<F, U>>::apply(ret, this, integer_sequence_1 { _empty: 0 });
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn apply<F: Copy, U: Copy, V: Copy, W: Copy>(
        ret: *mut Matcher<F, U>,
        this: *const Self,
        p1: integer_sequence_1,
    ) where
        Matcher<F, U>: ConstructF64<U>,
        V: NewWithGmockP0<W>,
        *const T: GetOperation<*const W, W>,
    {
        <Matcher<F, U> as ConstructF64<U>>::construct(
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
impl<T: Copy, U: Copy, V: Copy> Apply<T, U> for MatcherBaseImpl<BitEqMatcherP<U, V>, V>
where
    Matcher<T, U>: ConstructF64<U>,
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
rt::forward!(MatcherBaseImpl<IsStringMatcherP, tuple_1<*const i8>> as Apply<*const Local<Value>, Local<Value>>: apply(ret: *mut Matcher<*const Local<Value>, Local<Value>>, this: *const Self, p1: integer_sequence_1) = Self::apply_value);

pub trait Cast<T, U, const N: bool, V, const M: usize, W>: Sized {
    unsafe fn cast(ret: *mut T, polymorphic_matcher_or_value: U);
}

/// In order to be safe and clear, casting between different matcher
/// types is done explicitly via matcher_cast<T>(m), which takes a
/// matcher m and returns a Matcher<T>.  It compiles only when T can be
/// statically converted to the argument type of m.
#[inline]
pub unsafe fn matcher_cast<T: Copy, U: Copy, V: Copy, const N: bool, W: Copy, const M: usize, X: Copy>(
    ret: *mut T,
    matcher: U,
) where
    V: Cast<T, U, N, W, M, X>,
{
    <V as Cast<T, U, N, W, M, X>>::cast(ret, matcher);
}

/// This overload handles polymorphic matchers and values only since
/// monomorphic matchers are handled by the next one.
#[inline]
pub unsafe fn safe_matcher_cast<M: Copy, T: Copy, U: Copy, V: Copy, const N: bool, W: Copy, const K: usize, X: Copy>(
    ret: *mut T,
    polymorphic_matcher_or_value: U,
) where
    MatcherCastImpl<*const V, M>: CastImpl<T, U, N, W, K, X>,
{
    matcher_cast::<_, _, MatcherCastImpl<*const V, M>, N, W, K, X>(ret, polymorphic_matcher_or_value);
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    SafeMatcherCast<*const PolymorphicMatcher<T>, *const U, PolymorphicMatcher<T>, (), 0, ()> for *mut V
where
    MatcherCastImpl<*const U, PolymorphicMatcher<T>>: CastImpl<V, *const PolymorphicMatcher<T>, false, (), 0, ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const PolymorphicMatcher<T>) {
        safe_matcher_cast::<PolymorphicMatcher<T>, V, *const PolymorphicMatcher<T>, U, false, (), 0, ()>(
            ret,
            polymorphic_matcher_or_value,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut Matcher<*const f64, f64> as SafeMatcherCast<f64, *const f64, f64, (), 0, ()>: safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: f64) = safe_matcher_cast::<f64, Matcher<*const f64, f64>, f64, f64, true, (), 0, ()>);

#[cfg(feature = "unittests")]
impl<T: Copy> SafeMatcherCast<i32, *const T, i32, (), 0, ()> for *mut Matcher<*const T, T>
where
    MatcherCastImpl<*const T, i32>: CastImpl<Matcher<*const T, T>, i32, true, (), 0, ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: i32) {
        safe_matcher_cast::<i32, Matcher<*const T, T>, i32, T, true, (), 0, ()>(ret, polymorphic_matcher_or_value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut Matcher<*const f64, f64> as SafeMatcherCast<*const BitEqMatcherP<f64, TupleF64>, *const f64, BitEqMatcherP<f64, TupleF64>, (), 0, ()>: safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const BitEqMatcherP<f64, TupleF64>) = safe_matcher_cast::<BitEqMatcherP<f64, TupleF64>, Matcher<*const f64, f64>, *const BitEqMatcherP<f64, TupleF64>, f64, false, (), 0, ()>);
#[cfg(feature = "unittests")]
rt::forward!(*mut Matcher<*const f64, f64> as SafeMatcherCast<IsNaNMatcher, *const f64, IsNaNMatcher, (), 0, ()>: safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: IsNaNMatcher) = safe_matcher_cast::<IsNaNMatcher, Matcher<*const f64, f64>, IsNaNMatcher, f64, false, (), 0, ()>);
#[cfg(feature = "unittests")]
rt::forward!(*mut Matcher<*const f64, f64> as SafeMatcherCast<*const FloatingEqMatcher, *const f64, FloatingEqMatcher, (), 0, ()>: safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const FloatingEqMatcher) = safe_matcher_cast::<FloatingEqMatcher, Matcher<*const f64, f64>, *const FloatingEqMatcher, f64, false, (), 0, ()>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> SafeMatcherCast<*const VariadicMatcher<T>, *const U, VariadicMatcher<T>, (), 0, ()>
    for *mut Matcher<*const U, U>
where
    MatcherCastImpl<*const U, VariadicMatcher<T>>:
        CastImpl<Matcher<*const U, U>, *const VariadicMatcher<T>, false, (), 0, ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const VariadicMatcher<T>) {
        safe_matcher_cast::<VariadicMatcher<T>, Matcher<*const U, U>, *const VariadicMatcher<T>, U, false, (), 0, ()>(
            ret,
            polymorphic_matcher_or_value,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature> as SafeMatcherCast<*const UnorderedElementsAreArrayMatcher, *const MapI32UseCounterFeature, UnorderedElementsAreArrayMatcher, (), 0, ()>: safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const UnorderedElementsAreArrayMatcher) = safe_matcher_cast::<UnorderedElementsAreArrayMatcher, Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature>, *const UnorderedElementsAreArrayMatcher, MapI32UseCounterFeature, false, (), 0, ()>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy>
    SafeMatcherCast<*const ElementsAreArrayMatcher<T>, *const U, ElementsAreArrayMatcher<T>, (), 0, ()>
    for *mut Matcher<*const U, U>
where
    MatcherCastImpl<*const U, ElementsAreArrayMatcher<T>>:
        CastImpl<Matcher<*const U, U>, *const ElementsAreArrayMatcher<T>, false, (), 0, ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const ElementsAreArrayMatcher<T>) {
        safe_matcher_cast::<
            ElementsAreArrayMatcher<T>,
            Matcher<*const U, U>,
            *const ElementsAreArrayMatcher<T>,
            U,
            false,
            (),
            0,
            (),
        >(ret, polymorphic_matcher_or_value)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, const N: usize, W: Copy>
    SafeMatcherCast<*const ElementsAreMatcher<T>, *const U, ElementsAreMatcher<T>, V, N, W>
    for *mut Matcher<*const U, U>
where
    MatcherCastImpl<*const U, ElementsAreMatcher<T>>:
        CastImpl<Matcher<*const U, U>, *const ElementsAreMatcher<T>, false, V, N, W>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const ElementsAreMatcher<T>) {
        safe_matcher_cast::<ElementsAreMatcher<T>, Matcher<*const U, U>, *const ElementsAreMatcher<T>, U, false, V, N, W>(
            ret,
            polymorphic_matcher_or_value,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut MatcherString as SafeMatcherCast<*const string, *const string, string, (), 0, ()>: safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const string) = safe_matcher_cast::<string, MatcherString, *const string, string, true, (), 0, ()>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> SafeMatcherCast<*const EqMatcher<T>, *const U, EqMatcher<T>, (), 0, ()> for *mut V
where
    MatcherCastImpl<*const U, EqMatcher<T>>: CastImpl<V, *const EqMatcher<T>, false, (), 0, ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const EqMatcher<T>) {
        safe_matcher_cast::<EqMatcher<T>, V, *const EqMatcher<T>, U, false, (), 0, ()>(
            ret,
            polymorphic_matcher_or_value,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut Matcher<*const Local<Value>, Local<Value>> as SafeMatcherCast<*const IsInt32MatcherP, *const Local<Value>, IsInt32MatcherP, (), 0, ()>: safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const IsInt32MatcherP) = safe_matcher_cast::<IsInt32MatcherP, Matcher<*const Local<Value>, Local<Value>>, *const IsInt32MatcherP, Local<Value>, false, tuple_1_3, 0, ()>);
#[cfg(feature = "unittests")]
rt::forward!(*mut Matcher<*const Local<Value>, Local<Value>> as SafeMatcherCast<*const IsStringMatcherP, *const Local<Value>, IsStringMatcherP, (), 0, ()>: safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const IsStringMatcherP) = safe_matcher_cast::<IsStringMatcherP, Matcher<*const Local<Value>, Local<Value>>, *const IsStringMatcherP, Local<Value>, false, tuple_1<*const i8>, 0, ()>);
#[cfg(feature = "unittests")]
rt::forward!(*mut Matcher<*const Local<Value>, Local<Value>> as SafeMatcherCast<IsUndefinedMatcher, *const Local<Value>, IsUndefinedMatcher, (), 0, ()>: safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: IsUndefinedMatcher) = safe_matcher_cast::<IsUndefinedMatcher, Matcher<*const Local<Value>, Local<Value>>, IsUndefinedMatcher, Local<Value>, false, (), 0, ()>);

#[cfg(feature = "unittests")]
impl<T: Copy> SafeMatcherCast<ContainsMatcher, *const T, ContainsMatcher, (), 0, ()> for *mut Matcher<*const T, T>
where
    MatcherCastImpl<*const T, ContainsMatcher>: CastImpl<Matcher<*const T, T>, ContainsMatcher, false, (), 0, ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: ContainsMatcher) {
        safe_matcher_cast::<ContainsMatcher, Matcher<*const T, T>, ContainsMatcher, T, false, (), 0, ()>(
            ret,
            polymorphic_matcher_or_value,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize>
    SafeMatcherCast<*const UnorderedElementsAreMatcher<T>, *const NodeUses, UnorderedElementsAreMatcher<T>, (), N, ()>
    for *mut Matcher<*const NodeUses, NodeUses>
where
    CastAndAppendTransform<*const *mut Node>:
        TransformTupleValues<T, Matcher<*const *mut Node, *mut Node>, back_insert_iterator<VectorNodeMatcher_2>>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *const UnorderedElementsAreMatcher<T>) {
        safe_matcher_cast::<
            UnorderedElementsAreMatcher<T>,
            Matcher<*const NodeUses, NodeUses>,
            *const UnorderedElementsAreMatcher<T>,
            NodeUses,
            false,
            (),
            N,
            (),
        >(ret, polymorphic_matcher_or_value)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut Matcher<*const *mut Node, *mut Node> as SafeMatcherCast<*mut Node, *const *mut Node, *mut Node, (), 0, ()>: safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: *mut Node) = safe_matcher_cast::<*mut Node, Matcher<*const *mut Node, *mut Node>, *mut Node, *mut Node, true, (), 0, ()>);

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
pub unsafe fn safe_matcher_cast_matcher<T: Copy, U_2: Copy, U: Copy, V: Copy>(
    ret: *mut Matcher<T, U>,
    matcher: *const Matcher<U_2>,
) where
    V: Cast<Matcher<T, U>, *const Matcher<U_2>, false, (), 0, ()>,
{
    // Enforce that T can be implicitly converted to U.
    // In case both T and U are arithmetic types, enforce that the
    // conversion is not lossy.
    matcher_cast::<Matcher<T, U>, *const Matcher<U_2>, V, false, (), 0, ()>(ret, matcher);
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> SafeMatcherCast<*const Matcher<*mut Node>, T, *mut Node, V, 0, ()>
    for *mut Matcher<T, U>
where
    V: Cast<Matcher<T, U>, *const Matcher<*mut Node>, false, (), 0, ()>,
{
    #[inline(always)]
    unsafe fn safe_matcher_cast(ret: Self, matcher: *const Matcher<*mut Node>) {
        safe_matcher_cast_matcher::<T, *mut Node, U, V>(ret, matcher)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(*mut Matcher<*const Status, Status> as SafeMatcherCast<*const Matcher<Status>, *const Status, Status, (), 0, ()>: safe_matcher_cast(ret: Self, matcher: *const Matcher<Status>) = safe_matcher_cast_matcher::<*const Status, Status, Status, MatcherCastImplMatcher<*const Status, Matcher<Status>>>);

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
        return MatcherBase::matches(matcher as *const MatcherBase<*const Value, Value>, value);
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = MatcherBase::match_and_explain(
        matcher as *const MatcherBase<*const Value, Value>,
        value,
        inner_listener as *mut MatchResultListener,
    );
    universal_print_4(value, MatchResultListener::stream(listener));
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
        return MatcherBase::matches(matcher as *const MatcherBase<*const Value, Value>, value);
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = MatcherBase::match_and_explain(
        matcher as *const MatcherBase<*const Value, Value>,
        value,
        inner_listener as *mut MatchResultListener,
    );
    universal_print(*value, MatchResultListener::stream(listener));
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
        return MatcherBase::matches(matcher as *const MatcherBase<*const Value, Value>, value);
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = MatcherBase::match_and_explain(
        matcher as *const MatcherBase<*const Value, Value>,
        value,
        inner_listener as *mut MatchResultListener,
    );
    universal_print_2::<_, T>(value, MatchResultListener::stream(listener));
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
        return MatcherBase::matches(matcher as *const MatcherBase<*const TNode<T>, TNode<T>>, value);
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = MatcherBase::match_and_explain(
        matcher as *const MatcherBase<*const TNode<T>, TNode<T>>,
        value,
        inner_listener as *mut MatchResultListener,
    );
    universal_print_2::<_, UniversalPrinter>(*value, MatchResultListener::stream(listener));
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
    BitMask<T, N, M>: End + NeWithValue + TrailingZeros + Inc,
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
    pub unsafe fn matches<ValueTuple: Copy, T: Copy>(
        matcher_tuple: *const TupleMatcher<Matcher<T>>,
        value_tuple: *const ValueTuple,
    ) -> bool
    where
        *const ValueTuple: GetOperation<*const T, T>,
    {
        TuplePrefix0::matches(matcher_tuple, value_tuple)
            && MatcherBase::matches(
                get_copy_matcher_tuple(matcher_tuple) as *const MatcherBase<T>,
                <*const ValueTuple as GetOperation<*const T, T>>::get(value_tuple),
            )
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn matches_matcher_tuple_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        matcher_tuple: *const tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>,
        value_tuple: *const tuple<T, U, V>,
    ) -> bool {
        TuplePrefix0::matches(matcher_tuple, value_tuple)
            && MatcherBase::matches(
                get_copy_0_tuple_2(matcher_tuple) as *const MatcherBase<T>,
                get_copy_0_tuple(value_tuple),
            )
    }

    /// TuplePrefix<N>::ExplainMatchFailuresTo(matchers, values, os)
    /// describes failures in matching the first N fields of matchers
    /// against the first N fields of values.  If there is no failure,
    /// nothing will be streamed to os.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_failures_to_tuple<ValueTuple: Copy, T: Copy>(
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
                get_copy_matcher_tuple(matchers)
            )
        );
        let value = <*const ValueTuple as GetOperation<*const T, T>>::get(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !MatcherBase::match_and_explain(&raw const matcher.base, value, listener as *mut MatchResultListener) {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            MatcherBase::describe_to(get_copy_matcher_tuple(matchers) as *const MatcherBase<T>, os);
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's match_and_explain() method handles the case when
            // the address is interesting.
            universal_print_4(value, os);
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
            >>::new(get_copy_matcher_0(matchers))
        );
        let value = get_copy_source_location_0(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !MatcherBase::match_and_explain(&raw const matcher.base, value, listener as *mut MatchResultListener) {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            MatcherBase::describe_to(
                get_copy_matcher_0(matchers) as *const MatcherBase<unique_ptr<T, default_delete<T>>>,
                os,
            );
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's match_and_explain() method handles the case when
            // the address is interesting.
            universal_print_3(value, os);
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
    pub unsafe fn explain_match_failures_to<ValueTuple: Copy, T: Copy, U: Copy>(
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
                get_copy_matcher_0(matchers)
            )
        );
        let value = <*const ValueTuple as Get<*mut T, 0, *mut T, U>>::get(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !MatcherBase::match_and_explain(&raw const matcher.base, value, listener as *mut MatchResultListener) {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            MatcherBase::describe_to(get_copy_matcher_0(matchers) as *const MatcherBase<*mut T>, os);
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's match_and_explain() method handles the case when
            // the address is interesting.
            universal_print_ptr(*value, os);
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
                get_copy_matcher_tuple(matchers)
            )
        );
        let value = get_copy_tuple_7(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !MatcherBase::match_and_explain(&raw const matcher.base, value, listener as *mut MatchResultListener) {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 1 - 1), c": ".as_ptr());
            MatcherBase::describe_to(get_copy_matcher_tuple(matchers) as *const MatcherBase<*mut T>, os);
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's match_and_explain() method handles the case when
            // the address is interesting.
            universal_print_ptr(*value, os);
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
        ValueTuple: Copy,
        T: Copy,
        U: Copy,
        V: Copy,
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
            && MatcherBase::matches(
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
            && MatcherBase::matches(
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
        if !MatcherBase::match_and_explain(&raw const matcher.base, value, listener as *mut MatchResultListener) {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), N - 1), c": ".as_ptr());
            MatcherBase::describe_to(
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
            // matcher's match_and_explain() method handles the case when
            // the address is interesting.
            universal_print_ptr(*value, os);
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
        TuplePrefix::matches_matcher_tuple_2(matcher_tuple, value_tuple)
            && MatcherBase::matches(
                get_copy_1_tuple_2(matcher_tuple) as *const MatcherBase<U>,
                get_copy_1_tuple(value_tuple),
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
            matcher = Matcher::<*const SourceLocation, SourceLocation>::new_copy(get_copy_matcher_1(matchers))
        );
        let value = get_copy_source_location_1(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !MatcherBase::match_and_explain(&raw const matcher.base, value, listener as *mut MatchResultListener) {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 2 - 1), c": ".as_ptr());
            MatcherBase::describe_to(
                get_copy_matcher_1(matchers) as *const MatcherBase<*const SourceLocation, SourceLocation>,
                os,
            );
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's match_and_explain() method handles the case when
            // the address is interesting.
            universal_print_2::<_, UniversalPrinter>(*value, os);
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
        TuplePrefix::<1>::explain_match_failures_to::<TupleIsolateLocal<Local<T>>, Isolate, Local<T>>(
            matchers, values, os,
        );
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<Local<T>>,
            matcher = <Matcher<Local<T>> as NewWithZone<*const Matcher<Local<T>>, (), false, (), (), false>>::new(
                get_copy_matcher_1(matchers)
            )
        );
        let value = get_copy_local_1(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !MatcherBase::match_and_explain(&raw const matcher.base, value, listener as *mut MatchResultListener) {
            print_str(ostream::shl_usize(print_str(os, c"  Expected arg #".as_ptr()), 2 - 1), c": ".as_ptr());
            MatcherBase::describe_to(get_copy_matcher_1(matchers) as *const MatcherBase<Local<T>>, os);
            print_str(os, c"\n           Actual: ".as_ptr());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's match_and_explain() method handles the case when
            // the address is interesting.
            universal_print_4(value, os);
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
        TuplePrefix::<1>::matches::<ValueTuple, T>(matcher_tuple, value_tuple)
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
        TuplePrefix::<N>::matches_matcher_tuple::<ValueTuple, T, U, V, W, X, Y, M, Z, T2>(matcher_tuple, value_tuple)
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
rt::forward!(TuplePrefix<3> as Matches<*const TupleTaskMatcherF64, *const TupleTask, TupleTaskMatcherF64, TupleTask, (), (), (), 0, (), (), 0, 0>: matches(matcher_tuple: *const TupleTaskMatcherF64, value_tuple: *const TupleTask) -> bool = Self::matches);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<3> as Matches<*const TupleNodeMatcherU32, *const tuple<*mut Node, *mut Node, u32>, TupleNodeMatcherU32, tuple<*mut Node, *mut Node, u32>, (), (), (), 0, (), (), 0, 0>: matches(matcher_tuple: *const TupleNodeMatcherU32, value_tuple: *const tuple<*mut Node, *mut Node, u32>) -> bool = Self::matches_3);

pub trait ExplainMatchFailuresTo<MatcherTuple, ValueTuple>: Sized {
    unsafe fn explain_match_failures_to(matchers: *const MatcherTuple, values: *const ValueTuple, os: *mut ostream);
}

#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as ExplainMatchFailuresTo<TupleMatcher<Matcher<EmbedderStackState>>, TupleEmbedderStackState>: explain_match_failures_to(matchers: *const TupleMatcher<Matcher<EmbedderStackState>>, values: *const TupleEmbedderStackState, os: *mut ostream) = Self::explain_match_failures_to_tuple::<TupleEmbedderStackState, EmbedderStackState>);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as ExplainMatchFailuresTo<TupleMatcher<Matcher<GCConfig>>, TupleGCConfig>: explain_match_failures_to(matchers: *const TupleMatcher<Matcher<GCConfig>>, values: *const TupleGCConfig, os: *mut ostream) = Self::explain_match_failures_to_tuple::<TupleGCConfig, GCConfig>);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as ExplainMatchFailuresTo<TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>, TupleFnFunctionRef>: explain_match_failures_to(matchers: *const TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>, values: *const TupleFnFunctionRef, os: *mut ostream) = Self::explain_match_failures_to_tuple::<TupleFnFunctionRef, FunctionRef<unsafe fn(usize) -> bool>>);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as ExplainMatchFailuresTo<TupleMatcher<Matcher<f64>>, TupleF64>: explain_match_failures_to(matchers: *const TupleMatcher<Matcher<f64>>, values: *const TupleF64, os: *mut ostream) = Self::explain_match_failures_to_f64);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as ExplainMatchFailuresTo<TupleMatcher<Matcher<usize>>, tuple_1_4>: explain_match_failures_to(matchers: *const TupleMatcher<Matcher<usize>>, values: *const tuple_1_4, os: *mut ostream) = Self::explain_match_failures_to_usize);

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
rt::forward!(TuplePrefix<1> as ExplainMatchFailuresTo<TupleNodeMatcherNode, tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>>: explain_match_failures_to(matchers: *const TupleNodeMatcherNode, values: *const tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>, os: *mut ostream) = Self::explain_match_failures_to_node_matcher_1_2);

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
rt::forward!(TuplePrefix<2> as ExplainMatchFailuresTo<TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>, TupleIsolateU32>: explain_match_failures_to(matchers: *const TupleMatcherMatcher<Matcher<*mut Isolate>, Matcher<u32>>, values: *const TupleIsolateU32, os: *mut ostream) = Self::explain_match_failures_to_isolate_matcher);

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
rt::forward!(TuplePrefix<2> as ExplainMatchFailuresTo<TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>, tuple_2<*mut Node, *mut Node>>: explain_match_failures_to(matchers: *const TupleMatcherMatcher<Matcher<*mut Node>, Matcher<*mut Node>>, values: *const tuple_2<*mut Node, *mut Node>, os: *mut ostream) = Self::explain_match_failures_to_node_matcher_2_2);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<3> as ExplainMatchFailuresTo<TupleTaskMatcherF64, TupleTask>: explain_match_failures_to(matchers: *const TupleTaskMatcherF64, values: *const TupleTask, os: *mut ostream) = Self::explain_match_failures_to);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<3> as ExplainMatchFailuresTo<TupleNodeMatcherU32, tuple<*mut Node, *mut Node, u32>>: explain_match_failures_to(matchers: *const TupleNodeMatcherU32, values: *const tuple<*mut Node, *mut Node, u32>, os: *mut ostream) = Self::explain_match_failures_to_node_matcher_3);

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
    MatcherTuple: Copy,
    ValueTuple: Copy,
    T: Copy,
    U: Copy,
    V: Copy,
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
    pub _of: PhantomData<(Tuple, Func, OutIter)>,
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
    pub _of: PhantomData<(Tuple, Func, OutIter)>,
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, const REMAINING_SIZE: usize>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_6<T, T, T, T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        REMAINING_SIZE,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call<
        const N: usize,
        V: Copy,
        const M: usize,
        W: Copy,
        const K: usize,
        X: Copy,
        const L: usize,
        Y: Copy,
        const N2: usize,
        Z: Copy,
        const N2_2: usize,
        T2: Copy,
    >(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_6<T, T, T, T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
        *const tuple_6<T, T, T, T, T, T>: GetStructType<T, N>,
        V: Call<U, tuple_6<T, T, T, T, T, T>, Matcher<*const U, U>, M, W, K, X, L, Y, N2, Z, N2_2, T2, 0, ()>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, (), 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<T, Matcher<*const U, U>, T>(
                t_2.p(),
                f,
                *<*const tuple_6<T, T, T, T, T, T> as GetStructType<T, N>>::get(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign(
                back_insert_iterator::deref(&mut back_insert_iterator::post_inc(&raw mut out, 0)),
                a,
            );
        }
        <V as Call<U, tuple_6<T, T, T, T, T, T>, Matcher<*const U, U>, M, W, K, X, L, Y, N2, Z, N2_2, T2, 0, ()>>::call(
            rt::zeroed::<V>(),
            f,
            t,
            out,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, const REMAINING_SIZE: usize>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_4<T, T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        REMAINING_SIZE,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call<
        const N: usize,
        V: Copy,
        const M: usize,
        W: Copy,
        const K: usize,
        X: Copy,
        const L: usize,
        Y: Copy,
    >(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_4<T, T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
        *const tuple_4<T, T, T, T>: template_utils::Get<*const T, N, T, T, T, T, 0>,
        V: Call<U, tuple_4<T, T, T, T>, Matcher<*const U, U>, M, W, K, X, L, Y, 0, (), 0, (), 0, ()>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, (), 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<T, Matcher<*const U, U>, T>(
                t_2.p(),
                f,
                *<*const tuple_4<T, T, T, T> as template_utils::Get<*const T, N, T, T, T, T, 0>>::get(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign(
                back_insert_iterator::deref(&mut back_insert_iterator::post_inc(&raw mut out, 0)),
                a,
            );
        }
        <V as Call<U, tuple_4<T, T, T, T>, Matcher<*const U, U>, M, W, K, X, L, Y, 0, (), 0, (), 0, ()>>::call(
            rt::zeroed::<V>(),
            f,
            t,
            out,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy, const REMAINING_SIZE: usize>
    TransformTupleValuesHelperIterateOverTuple<
        tuple<T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        REMAINING_SIZE,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call<const N: usize, V: Copy, const M: usize, W: Copy, const K: usize, X: Copy>(
        self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple<T, T, T>,
        mut out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>
    where
        __split_buffer<Matcher<*const U, U>>: rt::Destroy,
        Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
        *const tuple<T, T, T>: assembler::Get<*const T, N, T, T, T>,
        V: Call<U, tuple<T, T, T>, Matcher<*const U, U>, M, W, K, X, 0, (), 0, (), 0, (), 0, ()>,
        MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, (), 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const U, U>);
            CastAndAppendTransform::<*const U>::call::<T, Matcher<*const U, U>, T>(
                t_2.p(),
                f,
                *<*const tuple<T, T, T> as assembler::Get<*const T, N, T, T, T>>::get(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>::assign(
                back_insert_iterator::deref(&mut back_insert_iterator::post_inc(&raw mut out, 0)),
                a,
            );
        }
        <V as Call<U, tuple<T, T, T>, Matcher<*const U, U>, M, W, K, X, 0, (), 0, (), 0, (), 0, ()>>::call(
            rt::zeroed::<V>(),
            f,
            t,
            out,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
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
        MatcherCastImpl<*const T, T>: CastImpl<Matcher<*const T, T>, T, true, (), 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const T, T>);
            CastAndAppendTransform::<*const T>::call::<T, Matcher<*const T, T>, T>(
                t_2.p(),
                f,
                *<*const Tuple as Get<T, 1, T, T>>::get(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>::assign(
                back_insert_iterator::deref(&mut back_insert_iterator::post_inc(&raw mut out, 0)),
                a,
            );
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
        MatcherCastImpl<*const T, T>: CastImpl<Matcher<*const T, T>, T, true, (), 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const T, T>);
            CastAndAppendTransform::<*const T>::call::<T, Matcher<*const T, T>, T>(
                t_2.p(),
                f,
                *<*const Tuple as GetOperation<*const T, T>>::get(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>::assign(
                back_insert_iterator::deref(&mut back_insert_iterator::post_inc(&raw mut out, 0)),
                a,
            );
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

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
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
        MatcherCastImpl<*const T, T>: CastImpl<Matcher<*const T, T>, T, true, (), 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const T, T>);
            CastAndAppendTransform::<*const T>::call::<T, Matcher<*const T, T>, T>(
                t_2.p(),
                f,
                *<*const Tuple as Get<T, 0, T, T>>::get(t),
            );
            let a = t_2.live();
            back_insert_iterator::<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>::assign(
                back_insert_iterator::deref(&mut back_insert_iterator::post_inc(&raw mut out, 0)),
                a,
            );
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

#[cfg(feature = "unittests")]
impl<const REMAINING_SIZE: usize>
    TransformTupleValuesHelperIterateOverTuple<
        TupleNodeNode,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodeMatcher_2>,
        REMAINING_SIZE,
    >
{
    #[inline]
    pub unsafe fn call<
        const N: usize,
        T: Copy,
        const M: usize,
        U: Copy,
        const K: usize,
        V: Copy,
        const L: usize,
        W: Copy,
        const N2: usize,
        X: Copy,
    >(
        self,
        f: CastAndAppendTransform<*const *mut Node>,
        t: *const TupleNodeNode,
        mut out: back_insert_iterator<VectorNodeMatcher_2>,
    ) -> back_insert_iterator<VectorNodeMatcher_2>
    where
        *const TupleNodeNode: GetUsize<*mut Node, N>,
        T: Call<*mut Node, TupleNodeNode, Matcher<*const *mut Node, *mut Node>, M, U, K, V, L, W, N2, X, 0, (), 0, ()>,
    {
        {
            rt::temp!(t_2, Matcher<*const *mut Node, *mut Node>);
            CastAndAppendTransform::<*const *mut Node>::call::<
                *mut Node,
                Matcher<*const *mut Node, *mut Node>,
                *mut Node,
            >(t_2.p(), f, *<*const TupleNodeNode as GetUsize<*mut Node, N>>::get(t));
            let a = t_2.live();
            back_insert_iterator::assign(
                back_insert_iterator::deref(&mut back_insert_iterator::post_inc(&raw mut out, 0)),
                a,
            );
        }
        <T as Call<
            *mut Node,
            TupleNodeNode,
            Matcher<*const *mut Node, *mut Node>,
            M,
            U,
            K,
            V,
            L,
            W,
            N2,
            X,
            0,
            (),
            0,
            (),
        >>::call(rt::zeroed::<T>(), f, t, out)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransformTupleValuesHelperIterateOverTuple0<Tuple, Func, OutIter> {
    pub _empty: u8,
    pub _of: PhantomData<(Tuple, Func, OutIter)>,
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

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<Tuple: Copy, T: Copy>
    TransformTupleValuesHelper<
        Tuple,
        CastAndAppendTransform<*const T>,
        back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    >
{
    /// For each member of tuple 't', taken in order, evaluates '*out++ = f(t)'.
    /// Returns the final value of 'out' in case the caller needs it.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn run<
        const N: usize,
        U: Copy,
        const M: usize,
        V: Copy,
        const K: usize,
        W: Copy,
        const L: usize,
        X: Copy,
        const N2: usize,
        Y: Copy,
        const N2_2: usize,
        Z: Copy,
    >(
        f: CastAndAppendTransform<*const T>,
        t: *const Tuple,
        out: back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>
    where
        TransformTupleValuesHelperIterateOverTuple<
            Tuple,
            CastAndAppendTransform<*const T>,
            back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
            N,
        >: Call<T, Tuple, Matcher<*const T, T>, 0, U, M, V, K, W, L, X, N2, Y, N2_2, Z>,
    {
        <TransformTupleValuesHelperIterateOverTuple<
            Tuple,
            CastAndAppendTransform<*const T>,
            back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
            N,
        > as Call<T, Tuple, Matcher<*const T, T>, 0, U, M, V, K, W, L, X, N2, Y, N2_2, Z>>::call(
            rt::zeroed::<
                TransformTupleValuesHelperIterateOverTuple<
                    Tuple,
                    CastAndAppendTransform<*const T>,
                    back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
                    N,
                >,
            >(),
            f,
            t,
            out,
        )
    }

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
        MatcherCastImpl<*const T, T>: CastImpl<Matcher<*const T, T>, T, true, (), 0, ()>,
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
        MatcherCastImpl<*const T, T>: CastImpl<Matcher<*const T, T>, T, true, (), 0, ()>,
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

pub trait Call<
    T,
    Tuple,
    U,
    const N: usize,
    V,
    const M: usize,
    W,
    const K: usize,
    X,
    const L: usize,
    Y,
    const N2: usize,
    Z,
    const N2_2: usize,
    T2,
>: Sized
{
    unsafe fn call(
        this: Self,
        f: CastAndAppendTransform<*const T>,
        t: *const Tuple,
        out: back_insert_iterator<vector<U, allocator<U>>>,
    ) -> back_insert_iterator<vector<U, allocator<U>>>;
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

pub trait GetStructType<T, const IP: usize>: Sized {
    unsafe fn get(__t: Self) -> *const T;
}

pub trait GetUsize<T, const IP: usize>: Sized {
    unsafe fn get(__t: Self) -> *const T;
}

#[cfg(feature = "unittests")]
impl<
    U: Copy,
    T: Copy,
    const REMAINING_SIZE: usize,
    const N: usize,
    V: Copy,
    const M: usize,
    W: Copy,
    const K: usize,
    X: Copy,
    const L: usize,
    Y: Copy,
    const N2: usize,
    Z: Copy,
    const N2_2: usize,
    T2: Copy,
> Call<U, tuple_6<T, T, T, T, T, T>, Matcher<*const U, U>, N, V, M, W, K, X, L, Y, N2, Z, N2_2, T2>
    for TransformTupleValuesHelperIterateOverTuple<
        tuple_6<T, T, T, T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        REMAINING_SIZE,
    >
where
    __split_buffer<Matcher<*const U, U>>: rt::Destroy,
    Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
    *const tuple_6<T, T, T, T, T, T>: GetStructType<T, N>,
    V: Call<U, tuple_6<T, T, T, T, T, T>, Matcher<*const U, U>, M, W, K, X, L, Y, N2, Z, N2_2, T2, 0, ()>,
    MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, (), 0, ()>,
{
    #[inline(always)]
    unsafe fn call(
        this: Self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_6<T, T, T, T, T, T>,
        out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>> {
        TransformTupleValuesHelperIterateOverTuple::<
            tuple_6<T, T, T, T, T, T>,
            CastAndAppendTransform<*const U>,
            back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
            REMAINING_SIZE,
        >::call::<N, V, M, W, K, X, L, Y, N2, Z, N2_2, T2>(this, f, t, out)
    }
}

#[cfg(feature = "unittests")]
impl<
    U: Copy,
    T: Copy,
    const REMAINING_SIZE: usize,
    const N: usize,
    V: Copy,
    const M: usize,
    W: Copy,
    const K: usize,
    X: Copy,
    const L: usize,
    Y: Copy,
> Call<U, tuple_4<T, T, T, T>, Matcher<*const U, U>, N, V, M, W, K, X, L, Y, 0, (), 0, ()>
    for TransformTupleValuesHelperIterateOverTuple<
        tuple_4<T, T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        REMAINING_SIZE,
    >
where
    __split_buffer<Matcher<*const U, U>>: rt::Destroy,
    Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
    *const tuple_4<T, T, T, T>: template_utils::Get<*const T, N, T, T, T, T, 0>,
    V: Call<U, tuple_4<T, T, T, T>, Matcher<*const U, U>, M, W, K, X, L, Y, 0, (), 0, (), 0, ()>,
    MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, (), 0, ()>,
{
    #[inline(always)]
    unsafe fn call(
        this: Self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple_4<T, T, T, T>,
        out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>> {
        TransformTupleValuesHelperIterateOverTuple::<
            tuple_4<T, T, T, T>,
            CastAndAppendTransform<*const U>,
            back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
            REMAINING_SIZE,
        >::call::<N, V, M, W, K, X, L, Y>(this, f, t, out)
    }
}

#[cfg(feature = "unittests")]
impl<
    U: Copy,
    T: Copy,
    const REMAINING_SIZE: usize,
    const N: usize,
    V: Copy,
    const M: usize,
    W: Copy,
    const K: usize,
    X: Copy,
> Call<U, tuple<T, T, T>, Matcher<*const U, U>, N, V, M, W, K, X, 0, (), 0, (), 0, ()>
    for TransformTupleValuesHelperIterateOverTuple<
        tuple<T, T, T>,
        CastAndAppendTransform<*const U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
        REMAINING_SIZE,
    >
where
    __split_buffer<Matcher<*const U, U>>: rt::Destroy,
    Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
    *const tuple<T, T, T>: assembler::Get<*const T, N, T, T, T>,
    V: Call<U, tuple<T, T, T>, Matcher<*const U, U>, M, W, K, X, 0, (), 0, (), 0, (), 0, ()>,
    MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, (), 0, ()>,
{
    #[inline(always)]
    unsafe fn call(
        this: Self,
        f: CastAndAppendTransform<*const U>,
        t: *const tuple<T, T, T>,
        out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>> {
        TransformTupleValuesHelperIterateOverTuple::<
            tuple<T, T, T>,
            CastAndAppendTransform<*const U>,
            back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
            REMAINING_SIZE,
        >::call::<N, V, M, W, K, X>(this, f, t, out)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TransformTupleValuesHelperIterateOverTupleNodeMatcherMutrtcvoid1 as Call<*mut Node, tuple_1_2<*mut rt::c_void>, Matcher<*const *mut Node, *mut Node>, 0, (), 0, (), 0, (), 0, (), 0, (), 0, ()>: call(this: Self, f: CastAndAppendTransform<*const *mut Node>, t: *const tuple_1_2<*mut rt::c_void>, out: back_insert_iterator<VectorNodeMatcher_2>) -> back_insert_iterator<VectorNodeMatcher_2> = Self::call);

#[cfg(feature = "unittests")]
impl<
    const REMAINING_SIZE: usize,
    const N: usize,
    T: Copy,
    const M: usize,
    U: Copy,
    const K: usize,
    V: Copy,
    const L: usize,
    W: Copy,
    const N2: usize,
    X: Copy,
> Call<*mut Node, TupleNodeNode, Matcher<*const *mut Node, *mut Node>, N, T, M, U, K, V, L, W, N2, X, 0, ()>
    for TransformTupleValuesHelperIterateOverTuple<
        TupleNodeNode,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<VectorNodeMatcher_2>,
        REMAINING_SIZE,
    >
where
    *const TupleNodeNode: GetUsize<*mut Node, N>,
    T: Call<*mut Node, TupleNodeNode, Matcher<*const *mut Node, *mut Node>, M, U, K, V, L, W, N2, X, 0, (), 0, ()>,
{
    #[inline(always)]
    unsafe fn call(
        this: Self,
        f: CastAndAppendTransform<*const *mut Node>,
        t: *const TupleNodeNode,
        out: back_insert_iterator<VectorNodeMatcher_2>,
    ) -> back_insert_iterator<VectorNodeMatcher_2> {
        TransformTupleValuesHelperIterateOverTuple::<
            TupleNodeNode,
            CastAndAppendTransform<*const *mut Node>,
            back_insert_iterator<VectorNodeMatcher_2>,
            REMAINING_SIZE,
        >::call::<N, T, M, U, K, V, L, W, N2, X>(this, f, t, out)
    }
}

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

impl<T: Copy, Tuple: Copy, U: Copy> Call<T, Tuple, U, 0, (), 0, (), 0, (), 0, (), 0, (), 0, ()>
    for TransformTupleValuesHelperIterateOverTuple0<
        Tuple,
        CastAndAppendTransform<*const T>,
        back_insert_iterator<vector<U, allocator<U>>>,
    >
{
    #[inline(always)]
    unsafe fn call(
        this: Self,
        p1: CastAndAppendTransform<*const T>,
        p2: *const Tuple,
        out: back_insert_iterator<vector<U, allocator<U>>>,
    ) -> back_insert_iterator<vector<U, allocator<U>>> {
        TransformTupleValuesHelperIterateOverTuple0::<
            Tuple,
            CastAndAppendTransform<*const T>,
            back_insert_iterator<vector<U, allocator<U>>>,
        >::call(this, p1, p2, out)
    }
}

/// Successively invokes 'f(element)' on each element of the tuple 't',
/// appending each result to the 'out' iterator. Returns the final value
/// of 'out'.
#[cfg(feature = "unittests")]
pub unsafe fn transform_tuple_values<
    Tuple: Copy,
    T: Copy,
    const N: usize,
    U: Copy,
    const M: usize,
    V: Copy,
    const K: usize,
    W: Copy,
    const L: usize,
    X: Copy,
    const N2: usize,
    Y: Copy,
    const N2_2: usize,
    Z: Copy,
>(
    f: CastAndAppendTransform<*const T>,
    t: *const Tuple,
    out: back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
) -> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>
where
    TransformTupleValuesHelperIterateOverTuple<
        Tuple,
        CastAndAppendTransform<*const T>,
        back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
        N,
    >: Call<T, Tuple, Matcher<*const T, T>, 0, U, M, V, K, W, L, X, N2, Y, N2_2, Z>,
{
    TransformTupleValuesHelper::<
        Tuple,
        CastAndAppendTransform<*const T>,
        back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    >::run::<N, U, M, V, K, W, L, X, N2, Y, N2_2, Z>(f, t, out)
}

#[cfg(feature = "unittests")]
pub unsafe fn transform_tuple_values_3<Tuple: Copy, T: Copy>(
    f: CastAndAppendTransform<*const T>,
    t: *const Tuple,
    out: back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
) -> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>
where
    __split_buffer<Matcher<*const T, T>>: rt::Destroy,
    Matcher<*const T, T>: rt::Destroy + NewWithZone<*mut Matcher<*const T, T>, (), false, (), (), false>,
    *const Tuple: Get<T, 0, T, T> + Get<T, 1, T, T>,
    MatcherCastImpl<*const T, T>: CastImpl<Matcher<*const T, T>, T, true, (), 0, ()>,
{
    TransformTupleValuesHelper::<
        Tuple,
        CastAndAppendTransform<*const T>,
        back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    >::run_2(f, t, out)
}

#[cfg(feature = "unittests")]
pub unsafe fn transform_tuple_values_2<Tuple: Copy, T: Copy>(
    f: CastAndAppendTransform<*const T>,
    t: *const Tuple,
    out: back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
) -> back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>
where
    __split_buffer<Matcher<*const T, T>>: rt::Destroy,
    Matcher<*const T, T>: rt::Destroy + NewWithZone<*mut Matcher<*const T, T>, (), false, (), (), false>,
    *const Tuple: GetOperation<*const T, T>,
    MatcherCastImpl<*const T, T>: CastImpl<Matcher<*const T, T>, T, true, (), 0, ()>,
{
    TransformTupleValuesHelper::<
        Tuple,
        CastAndAppendTransform<*const T>,
        back_insert_iterator<vector<Matcher<*const T, T>, allocator<Matcher<*const T, T>>>>,
    >::run_3(f, t, out)
}

#[cfg(feature = "unittests")]
rt::forward!(CastAndAppendTransform<*const string> as TransformTupleValues<tuple_1<*const i8>, MatcherString, back_insert_iterator<vector<MatcherString, allocator<MatcherString>>>>: transform_tuple_values(f: Self, t: *const tuple_1<*const i8>, out: back_insert_iterator<vector<MatcherString, allocator<MatcherString>>>) -> back_insert_iterator<vector<MatcherString, allocator<MatcherString>>> = gmock_matchers::transform_tuple_values);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy>
    TransformTupleValues<
        tuple_6<T, T, T, T, T, T>,
        Matcher<*const U, U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    > for CastAndAppendTransform<*const U>
where
    __split_buffer<Matcher<*const U, U>>: rt::Destroy,
    Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
    MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, (), 0, ()>,
{
    #[inline(always)]
    unsafe fn transform_tuple_values(
        f: Self,
        t: *const tuple_6<T, T, T, T, T, T>,
        out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>> {
        transform_tuple_values::<
            tuple_6<T, T, T, T, T, T>,
            U,
            6,
            TransformTupleValuesHelperIterateOverTuple<
                tuple_6<T, T, T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                5,
            >,
            1,
            TransformTupleValuesHelperIterateOverTuple<
                tuple_6<T, T, T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                4,
            >,
            2,
            TransformTupleValuesHelperIterateOverTuple<
                tuple_6<T, T, T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                3,
            >,
            3,
            TransformTupleValuesHelperIterateOverTuple<
                tuple_6<T, T, T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                2,
            >,
            4,
            TransformTupleValuesHelperIterateOverTuple<
                tuple_6<T, T, T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                1,
            >,
            5,
            TransformTupleValuesHelperIterateOverTuple0<
                tuple_6<T, T, T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
            >,
        >(f, t, out)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy>
    TransformTupleValues<
        tuple_4<T, T, T, T>,
        Matcher<*const U, U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    > for CastAndAppendTransform<*const U>
where
    __split_buffer<Matcher<*const U, U>>: rt::Destroy,
    Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
    *const tuple_4<T, T, T, T>: template_utils::Get<*const T, 0, T, T, T, T, 0>
        + template_utils::Get<*const T, 1, T, T, T, T, 0>
        + template_utils::Get<*const T, 2, T, T, T, T, 0>
        + template_utils::Get<*const T, 3, T, T, T, T, 0>,
    MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, (), 0, ()>,
{
    #[inline(always)]
    unsafe fn transform_tuple_values(
        f: Self,
        t: *const tuple_4<T, T, T, T>,
        out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>> {
        transform_tuple_values::<
            tuple_4<T, T, T, T>,
            U,
            4,
            TransformTupleValuesHelperIterateOverTuple<
                tuple_4<T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                3,
            >,
            1,
            TransformTupleValuesHelperIterateOverTuple<
                tuple_4<T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                2,
            >,
            2,
            TransformTupleValuesHelperIterateOverTuple<
                tuple_4<T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                1,
            >,
            3,
            TransformTupleValuesHelperIterateOverTuple0<
                tuple_4<T, T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
            >,
            0,
            (),
            0,
            (),
        >(f, t, out)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy>
    TransformTupleValues<
        tuple<T, T, T>,
        Matcher<*const U, U>,
        back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    > for CastAndAppendTransform<*const U>
where
    __split_buffer<Matcher<*const U, U>>: rt::Destroy,
    Matcher<*const U, U>: rt::Destroy + NewWithZone<*mut Matcher<*const U, U>, (), false, (), (), false>,
    MatcherCastImpl<*const U, T>: CastImpl<Matcher<*const U, U>, T, true, (), 0, ()>,
{
    #[inline(always)]
    unsafe fn transform_tuple_values(
        f: Self,
        t: *const tuple<T, T, T>,
        out: back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>> {
        transform_tuple_values::<
            tuple<T, T, T>,
            U,
            3,
            TransformTupleValuesHelperIterateOverTuple<
                tuple<T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                2,
            >,
            1,
            TransformTupleValuesHelperIterateOverTuple<
                tuple<T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
                1,
            >,
            2,
            TransformTupleValuesHelperIterateOverTuple0<
                tuple<T, T, T>,
                CastAndAppendTransform<*const U>,
                back_insert_iterator<vector<Matcher<*const U, U>, allocator<Matcher<*const U, U>>>>,
            >,
            0,
            (),
            0,
            (),
            0,
            (),
        >(f, t, out)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastAndAppendTransform<*const *mut Node> as TransformTupleValues<tuple_1_2<*mut rt::c_void>, Matcher<*const *mut Node, *mut Node>, back_insert_iterator<VectorNodeMatcher_2>>: transform_tuple_values(f: Self, t: *const tuple_1_2<*mut rt::c_void>, out: back_insert_iterator<VectorNodeMatcher_2>) -> back_insert_iterator<VectorNodeMatcher_2> = transform_tuple_values::<tuple_1_2<*mut rt::c_void>, *mut Node, 1, (), 0, (), 0, (), 0, (), 0, (), 0, ()>);
#[cfg(feature = "unittests")]
rt::forward!(CastAndAppendTransform<*const *mut Node> as TransformTupleValues<TupleNodeNode, Matcher<*const *mut Node, *mut Node>, back_insert_iterator<VectorNodeMatcher_2>>: transform_tuple_values(f: Self, t: *const TupleNodeNode, out: back_insert_iterator<VectorNodeMatcher_2>) -> back_insert_iterator<VectorNodeMatcher_2> = transform_tuple_values::<TupleNodeNode, *mut Node, 5, TransformTupleValuesHelperIterateOverTupleNodePtr4Vector, 1, TransformTupleValuesHelperIterateOverTupleNodePtr3Vector, 2, TransformTupleValuesHelperIterateOverTupleNodePtr2Vector, 3, TransformTupleValuesHelperIterateOverTupleNodePtr1Vector, 4, TransformTupleValuesHelperIterateOverTupleNodePtr0Vector, 0, ()>);
#[cfg(feature = "unittests")]
rt::forward!(CastAndAppendTransform<*const i32> as TransformTupleValues<TupleI32I32, Matcher<*const i32, i32>, back_insert_iterator<VectorI32Matcher>>: transform_tuple_values(f: Self, t: *const TupleI32I32, out: back_insert_iterator<VectorI32Matcher>) -> back_insert_iterator<VectorI32Matcher> = transform_tuple_values_3::<TupleI32I32, i32>);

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
        + ConstructWithValueAndValue<*mut T>,
{
    #[inline(always)]
    unsafe fn transform_tuple_values(
        f: Self,
        t: *const tuple_2<*mut T, *mut T>,
        out: back_insert_iterator<vector<Matcher<*const *mut T, *mut T>, allocator<Matcher<*const *mut T, *mut T>>>>,
    ) -> back_insert_iterator<vector<Matcher<*const *mut T, *mut T>, allocator<Matcher<*const *mut T, *mut T>>>> {
        transform_tuple_values_3::<tuple_2<*mut T, *mut T>, *mut T>(f, t, out)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(CastAndAppendTransform<*const i32> as TransformTupleValues<tuple_1_3, Matcher<*const i32, i32>, back_insert_iterator<VectorI32Matcher>>: transform_tuple_values(f: Self, t: *const tuple_1_3, out: back_insert_iterator<VectorI32Matcher>) -> back_insert_iterator<VectorI32Matcher> = transform_tuple_values_2::<tuple_1_3, i32>);
#[cfg(feature = "unittests")]
rt::forward!(CastAndAppendTransform<*const *mut BasicBlock> as TransformTupleValues<tuple_1_2<*mut BasicBlock>, Matcher<*const *mut BasicBlock, *mut BasicBlock>, back_insert_iterator<VectorBasicBlock>>: transform_tuple_values(f: Self, t: *const tuple_1_2<*mut BasicBlock>, out: back_insert_iterator<VectorBasicBlock>) -> back_insert_iterator<VectorBasicBlock> = transform_tuple_values_2::<tuple_1_2<*mut BasicBlock>, *mut BasicBlock>);
#[cfg(feature = "unittests")]
rt::forward!(CastAndAppendTransform<*const *mut Node> as TransformTupleValues<tuple_1_2<*mut Node>, Matcher<*const *mut Node, *mut Node>, back_insert_iterator<VectorNodeMatcher_2>>: transform_tuple_values(f: Self, t: *const tuple_1_2<*mut Node>, out: back_insert_iterator<VectorNodeMatcher_2>) -> back_insert_iterator<VectorNodeMatcher_2> = transform_tuple_values_2::<tuple_1_2<*mut Node>, *mut Node>);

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
#[cfg(feature = "unittests")]
rt::forward!(AllOfMatcherImpl as NewWithMatchers<Matcher<*mut Node>>: new(matchers: *mut VectorNodeMatcher) -> Self = Self::new);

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
        T: NewWith2Values<U, U>,
    {
        Self { matchers: <T as NewWith2Values<U, U>>::new(matchers, matchers_2) }
    }

    /// This template type conversion operator allows an
    /// VariadicMatcher<Matcher1, Matcher2...> object to match any type that
    /// all of the provided matchers (Matcher1, Matcher2, ...) can match.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_matcher<U: Copy, V: Copy, W: Copy, X: Copy>(ret: *mut U, this: *const Self)
    where
        vector<U, allocator<U>>: rt::Destroy,
        Self: CreateVariadicMatcher<U, V, 0>,
        U: ConstructI8<W>,
        X: NewWithMatchers<U>,
    {
        rt::scoped!(vector<U, allocator<U>>, values = vector::<U, allocator<U>>::new());
        <Self as CreateVariadicMatcher<U, V, 0>>::create_variadic_matcher(
            this,
            &raw mut values,
            rt::zeroed!(integral_constant<usize>),
        );
        <U as ConstructI8<W>>::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<X>()) as *mut X,
                <X as NewWithMatchers<U>>::new(&mut rt::scoped(vector::new_move(&raw mut values)).0),
            ) as *const MatcherInterface<*const W>,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn create_variadic_matcher<Args0: Copy, T_2: Copy, U: Copy, V: Copy, W: Copy>(
        this: *const Self,
        values: *mut vector<U, allocator<U>>,
        p2: integral_constant<usize>,
    ) where
        __split_buffer<U>: rt::Destroy,
        U: rt::Destroy + Dtor<(), (), (), 0, 0, 0> + NewWithZone<*mut U, (), false, (), (), false>,
        *mut U: SafeMatcherCast<*const Args0, T_2, V, W, 0, ()>,
        *const T: GetMatcher<Args0, 0, Args0, Args0> + GetMatcher<Args0, 1, Args0, Args0>,
    {
        {
            rt::temp!(t, U);
            <*mut U as SafeMatcherCast<*const Args0, T_2, V, W, 0, ()>>::safe_matcher_cast(
                t.p(),
                <*const T as GetMatcher<Args0, 0, Args0, Args0>>::get(&raw const (*this).matchers),
            );
            vector::<U, allocator<U>>::push_back_move_5(values, t.live());
        }
        Self::create_variadic_matcher_1::<Args0, T_2, U, V, W>(this, values, rt::zeroed!(integral_constant<usize>));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn create_variadic_matcher_1<Args0: Copy, T_2: Copy, U: Copy, V: Copy, W: Copy>(
        this: *const Self,
        values: *mut vector<U, allocator<U>>,
        p2: integral_constant<usize>,
    ) where
        __split_buffer<U>: rt::Destroy,
        U: rt::Destroy + Dtor<(), (), (), 0, 0, 0> + NewWithZone<*mut U, (), false, (), (), false>,
        *mut U: SafeMatcherCast<*const Args0, T_2, V, W, 0, ()>,
        *const T: GetMatcher<Args0, 1, Args0, Args0>,
    {
        {
            rt::temp!(t, U);
            <*mut U as SafeMatcherCast<*const Args0, T_2, V, W, 0, ()>>::safe_matcher_cast(
                t.p(),
                <*const T as GetMatcher<Args0, 1, Args0, Args0>>::get(&raw const (*this).matchers),
            );
            vector::<U, allocator<U>>::push_back_move_5(values, t.live());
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
        MatcherCastImpl<*const Args0, Args0>: CastImpl<Matcher<*const Args0, Args0>, Args0, true, (), 0, ()>,
    {
        {
            rt::temp!(t, Matcher<*const Args0, Args0>);
            safe_matcher_cast::<Args0, Matcher<*const Args0, Args0>, Args0, Args0, true, (), 0, ()>(
                t.p(),
                *<*const T as Get<Args0, 0, Args0, Args0>>::get(&raw const (*this).matchers),
            );
            vector::<Matcher<*const Args0, Args0>, allocator<Matcher<*const Args0, Args0>>>::push_back_move_5(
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
        MatcherCastImpl<*const Args0, Args0>: CastImpl<Matcher<*const Args0, Args0>, Args0, true, (), 0, ()>,
    {
        {
            rt::temp!(t, Matcher<*const Args0, Args0>);
            safe_matcher_cast::<Args0, Matcher<*const Args0, Args0>, Args0, Args0, true, (), 0, ()>(
                t.p(),
                *<*const T as Get<Args0, 1, Args0, Args0>>::get(&raw const (*this).matchers),
            );
            vector::<Matcher<*const Args0, Args0>, allocator<Matcher<*const Args0, Args0>>>::push_back_move_5(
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
    pub unsafe fn create_variadic_matcher_2<const I: usize, T: Copy, const N: usize>(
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
        Self: CreateVariadicMatcher<MatcherString, *const string, N>,
        PolymorphicMatcherMonomorphicImpl<T, *const string>: gtest_matchers::New<T>,
    {
        {
            rt::temp!(t, MatcherString);
            safe_matcher_cast::<
                PolymorphicMatcher<T>,
                MatcherString,
                *const PolymorphicMatcher<T>,
                string,
                false,
                (),
                0,
                (),
            >(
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
            vector::push_back_move_5(values, t.live());
        }
        <Self as CreateVariadicMatcher<MatcherString, *const string, N>>::create_variadic_matcher(
            this,
            values,
            rt::zeroed!(integral_constant<usize>),
        );
    }
}

pub trait NewWith2Values<T, U>: Sized {
    unsafe fn new(__t: T, __t_2: U) -> Self;
}

pub trait NewWithMatchers<T>: Sized {
    unsafe fn new(matchers: *mut vector<T, allocator<T>>) -> Self;
}

pub trait CreateVariadicMatcher<T, T_2, const I: usize>: Sized {
    unsafe fn create_variadic_matcher(
        this: *const Self,
        values: *mut vector<T, allocator<T>>,
        p2: integral_constant<usize>,
    );
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy, V: Copy, W: Copy, X: Copy> ToMatcher<U, *const VariadicMatcher<T>, V, W, 0, X>
    for VariadicMatcher<T>
where
    vector<U, allocator<U>>: rt::Destroy,
    Self: CreateVariadicMatcher<U, V, 0>,
    U: ConstructI8<W>,
    X: NewWithMatchers<U>,
{
    #[inline(always)]
    unsafe fn to_matcher(ret: *mut U, this: *const Self) { VariadicMatcher::<T>::to_matcher::<U, V, W, X>(ret, this) }
}

pub trait SafeMatcherCast<T, T_2, M, U, const N: usize, V>: Sized {
    unsafe fn safe_matcher_cast(ret: Self, polymorphic_matcher_or_value: T);
}

#[cfg(feature = "unittests")]
rt::forward!(VariadicMatcherAllOfMatcherImpl as CreateVariadicMatcher<Matcher<*mut Node>, *mut Node, 0>: create_variadic_matcher(this: *const Self, values: *mut VectorNodeMatcher, p2: integral_constant<usize>) = Self::create_variadic_matcher::<Matcher<*mut Node>, *mut Node, Matcher<*mut Node>, *mut Node, MatcherCastImplMatcher_2<*mut Node, Matcher<*mut Node>>>);
#[cfg(feature = "unittests")]
rt::forward!(VariadicMatcher<TupleStringHasSubstrMatcher> as CreateVariadicMatcher<MatcherString, *const string, 0>: create_variadic_matcher(this: *const Self, values: *mut vector<MatcherString, allocator<MatcherString>>, p2: integral_constant<usize>) = Self::create_variadic_matcher::<PolymorphicMatcher<HasSubstrMatcher>, *const string, MatcherString, PolymorphicMatcher<HasSubstrMatcher>, ()>);
#[cfg(feature = "unittests")]
rt::forward!(VariadicMatcher<TupleTryAbortResultEqMatcher> as CreateVariadicMatcher<Matcher<*const TryAbortResult, TryAbortResult>, *const TryAbortResult, 0>: create_variadic_matcher(this: *const Self, values: *mut VectorTryAbortResult, p2: integral_constant<usize>) = Self::create_variadic_matcher::<EqMatcher<TryAbortResult>, *const TryAbortResult, Matcher<*const TryAbortResult, TryAbortResult>, EqMatcher<TryAbortResult>, ()>);
#[cfg(feature = "unittests")]
rt::forward!(VariadicMatcher<TupleI32I32> as CreateVariadicMatcher<Matcher<*const i32, i32>, *const i32, 0>: create_variadic_matcher(this: *const Self, values: *mut VectorI32Matcher, p2: integral_constant<usize>) = Self::create_variadic_matcher_0::<i32>);
#[cfg(feature = "unittests")]
rt::forward!(VariadicMatcher<tuple_2<*mut Node, *mut Node>> as CreateVariadicMatcher<Matcher<*const *mut Node, *mut Node>, *const *mut Node, 0>: create_variadic_matcher(this: *const Self, values: *mut VectorNodeMatcher_2, p2: integral_constant<usize>) = Self::create_variadic_matcher_0::<*mut Node>);
#[cfg(feature = "unittests")]
rt::forward!(VariadicMatcher<TupleStringEndsWithMatcher> as CreateVariadicMatcher<MatcherString, *const string, 0>: create_variadic_matcher(this: *const Self, values: *mut vector<MatcherString, allocator<MatcherString>>, p2: integral_constant<usize>) = Self::create_variadic_matcher_2::<0, EndsWithMatcher, 1>);
#[cfg(feature = "unittests")]
rt::forward!(VariadicMatcher<TupleStringEndsWithMatcher> as CreateVariadicMatcher<MatcherString, *const string, 1>: create_variadic_matcher(this: *const Self, values: *mut vector<MatcherString, allocator<MatcherString>>, p2: integral_constant<usize>) = Self::create_variadic_matcher_2::<1, HasSubstrMatcher, 2>);
#[cfg(feature = "unittests")]
rt::forward!(VariadicMatcher<TupleStringEndsWithMatcher> as CreateVariadicMatcher<MatcherString, *const string, 2>: create_variadic_matcher(this: *const Self, values: *mut vector<MatcherString, allocator<MatcherString>>, p2: integral_constant<usize>) = Self::create_variadic_matcher_2::<2, HasSubstrMatcher, 3>);
#[cfg(feature = "unittests")]
rt::forward!(VariadicMatcher<TupleStringEndsWithMatcher> as CreateVariadicMatcher<MatcherString, *const string, 3>: create_variadic_matcher(this: *const Self, values: *mut vector<MatcherString, allocator<MatcherString>>, p2: integral_constant<usize>) = Self::create_variadic_matcher_3);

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
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> AnyOfMatcherImpl<*const T, U> {
    #[inline]
    pub unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        print_str(os, c"(".as_ptr());
        for i in 0..vector::size(&raw const (*this).matchers) {
            if i != 0 {
                print_str(os, c") or (".as_ptr());
            }
            MatcherBase::describe_to(
                vector::index(&raw const (*this).matchers, i) as *const MatcherBase<*const T, T>,
                os,
            );
        }
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn describe_negation_to(this: *const Self, os: *mut ostream) {
        print_str(os, c"(".as_ptr());
        for i in 0..vector::size(&raw const (*this).matchers) {
            if i != 0 {
                print_str(os, c") and (".as_ptr());
            }
            MatcherBase::describe_negation_to(
                vector::index(&raw const (*this).matchers, i) as *const MatcherBase<*const T, T>,
                os,
            );
        }
        print_str(os, c")".as_ptr());
    }

    #[inline]
    pub unsafe fn match_and_explain(this: *const Self, x: *const T, listener: *mut MatchResultListener) -> bool {
        if !MatchResultListener::is_interested(listener) {
            // Fast path to avoid unnecessary formatting of match explanations.
            for matcher in
                rt::each(vector::begin(&raw const (*this).matchers).__i, vector::end(&raw const (*this).matchers).__i)
            {
                if MatcherBase::matches(matcher as *const MatcherBase<*const T, T>, x) {
                    return true;
                }
            }
            return false;
        }
        // This method uses matcher's explanation when explaining the result.
        // However, if matcher doesn't provide one, this method uses matcher's
        // description.
        rt::scoped!(string, no_match_result = string::new());
        for matcher in
            rt::each(vector::begin(&raw const (*this).matchers).__i, vector::end(&raw const (*this).matchers).__i)
        {
            rt::object!(slistener = StringMatchResultListener::construct());
            // Return explanation for first match.
            if MatcherBase::match_and_explain(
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
                        MatchResultListener::shl_i8(
                            MatchResultListener::shl_string(
                                MatchResultListener::shl_i8(listener, rt::literal(b"which matches (\0")),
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
        MatcherBase::describe_to(
            matcher as *const MatcherBase<*const T, T>,
            MatchResultListener::stream(listener as *mut MatchResultListener),
        );
        StringMatchResultListener::str(ret, listener);
    }

    #[inline]
    pub unsafe fn describe_negation(ret: *mut string, this: *const Self, matcher: *const U) {
        rt::object!(listener = StringMatchResultListener::construct());
        MatcherBase::describe_negation_to(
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
rt::forward!(AnyOfMatcherImpl<*const i32, Matcher<*const i32, i32>> as NewWithMatchers<Matcher<*const i32, i32>>: new(matchers: *mut VectorI32Matcher) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(AnyOfMatcherImpl<*const string, MatcherString> as NewWithMatchers<MatcherString>: new(matchers: *mut vector<MatcherString, allocator<MatcherString>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(AnyOfMatcherImpl<*const TryAbortResult> as NewWithMatchers<Matcher<*const TryAbortResult, TryAbortResult>>: new(matchers: *mut VectorTryAbortResult) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(AnyOfMatcherImpl<*const *mut Node, Matcher<*const *mut Node, *mut Node>> as NewWithMatchers<Matcher<*const *mut Node, *mut Node>>: new(matchers: *mut VectorNodeMatcher_2) -> Self = Self::new);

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
        M: Dtor<(), (), (), 0, 0, 0>,
    {
        <M as Dtor<(), (), (), 0, 0, 0>>::dtor(&raw mut (*this).matcher);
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
        MatcherCastImpl<*const T, M>: CastImpl<Matcher<*const T, T>, M, N, (), 0, ()>,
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
        safe_matcher_cast::<M, Matcher<*const T, T>, M, T, N, (), 0, ()>(&raw mut matcher, (*this).matcher);
        let _matcher = rt::guard(&raw mut matcher);
        // The expected path here is that the matcher should match (i.e. that most
        // tests pass) so optimize for this case.
        if MatcherBase::matches(&raw const matcher.base, x) {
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
        MatcherBase::describe_to(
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
        MatcherCastImpl<*const string, M>: CastImpl<MatcherString, *const M, N, (), 0, ()>,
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
        safe_matcher_cast::<M, MatcherString, *const M, string, N, (), 0, ()>(
            &raw mut matcher,
            &raw const (*this).matcher,
        );
        let _matcher = rt::guard(&raw mut matcher);
        // The expected path here is that the matcher should match (i.e. that most
        // tests pass) so optimize for this case.
        if MatcherBase::matches(&raw const matcher.base, x) {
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
        MatcherBase::describe_to(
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
    pub unsafe fn call<T: Copy, U: Copy, V: Copy, const N: usize, W: Copy>(
        ret: *mut AssertionResult,
        this: *const Self,
        value_text: *const i8,
        x: *const T,
    ) where
        Matcher<*const T, T>: rt::Destroy,
        *mut Matcher<*const T, T>: SafeMatcherCast<*const M, *const T, U, V, N, W>,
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
        <*mut Matcher<*const T, T> as SafeMatcherCast<*const M, *const T, U, V, N, W>>::safe_matcher_cast(
            &raw mut matcher,
            &raw const (*this).matcher,
        );
        let _matcher = rt::guard(&raw mut matcher);
        // The expected path here is that the matcher should match (i.e. that most
        // tests pass) so optimize for this case.
        if MatcherBase::matches(&raw const matcher.base, x) {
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
        MatcherBase::describe_to(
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
    PredicateFormatterFromMatcher::new(matcher)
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
    pub _of: PhantomData<T>,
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
    pub _of: PhantomData<Container>,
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
    pub _of: PhantomData<Container>,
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
rt::forward!(ContainsMatcherImpl<*const NodeVector> as ConstructWithInnerMatcher: construct(this: *mut Self, inner_matcher: *mut Node) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(ContainsMatcherImpl<*const NodeUses> as ConstructWithInnerMatcher: construct(this: *mut Self, inner_matcher: *mut Node) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(ContainsMatcherImpl<*const NodeVector> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = Self::describe_to);

#[cfg(feature = "unittests")]
impl ContainsMatcher {
    #[inline]
    pub unsafe fn to_matcher<T: Copy>(ret: *mut Matcher<*const T, T>, this: Self)
    where
        ContainsMatcherImpl<*const T>: ConstructWithInnerMatcher,
        Matcher<*const T, T>: Construct<T>,
    {
        // NOLINT
        let p = rt::operator_new(size_of::<ContainsMatcherImpl<*const T>>()) as *mut ContainsMatcherImpl<*const T>;
        <ContainsMatcherImpl<*const T> as ConstructWithInnerMatcher>::construct(p, this.inner_matcher);
        <Matcher<*const T, T> as Construct<T>>::construct(ret, &raw const (*p).base.base);
    }
}

#[cfg(feature = "unittests")]
pub trait ConstructWithInnerMatcher: Sized {
    unsafe fn construct(this: *mut Self, inner_matcher: *mut Node);
}

#[cfg(feature = "unittests")]
pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, impl_: *const MatcherInterface<*const T>);
}

#[cfg(feature = "unittests")]
impl<T: Copy> ToMatcher<Matcher<*const T, T>, ContainsMatcher, *const T, (), 0, ()> for ContainsMatcher
where
    ContainsMatcherImpl<*const T>: ConstructWithInnerMatcher,
    Matcher<*const T, T>: Construct<T>,
{
    #[inline(always)]
    unsafe fn to_matcher(ret: *mut Matcher<*const T, T>, this: Self) { ContainsMatcher::to_matcher::<T>(ret, this) }
}

/// Implements elements_are() and elements_are_array().
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsAreMatcherImpl<Container, T = Matcher<*const i32, i32>> {
    pub base: MatcherInterface<Container>,
    pub matchers: vector<T, allocator<T>>,
    pub _of: PhantomData<Container>,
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
            MatcherBase::describe_to(
                vector::index(&raw const (*this).matchers, 0) as *const MatcherBase<*const V, V>,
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
                MatcherBase::describe_to(
                    vector::index(&raw const (*this).matchers, i) as *const MatcherBase<*const V, V>,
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
            MatcherBase::describe_negation_to(
                vector::index(&raw const (*this).matchers, i) as *const MatcherBase<*const V, V>,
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
                Message::shl(t.live(), count),
                if count == 1 { c" element".as_ptr() } else { c" elements".as_ptr() },
            ))
        };
    }

    #[inline]
    pub unsafe fn count(this: *const Self) -> usize { vector::size(&raw const (*this).matchers) }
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
        let mut it = vector::begin(stl_container);
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while !eq_wrap_iter_wrap_iter(it, vector::end(stl_container)) && exam_pos != Self::count(this) {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::match_and_explain(
                    vector::index(&raw const (*this).matchers, exam_pos) as *const MatcherBase<*const T, T>,
                    it.deref(),
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, string);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    string::assign_move(
                        vector::<string, allocator<string>>::index_mut_string(&raw mut explanations, exam_pos),
                        a,
                    );
                }
            } else {
                match_ = MatcherBase::matches(
                    vector::index(&raw const (*this).matchers, exam_pos) as *const MatcherBase<*const T, T>,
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
        while !eq_wrap_iter_wrap_iter(it, vector::end(stl_container)) {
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
                        MatchResultListener::shl_i8(listener, rt::literal(b"which has \0")),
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
                let mut unmatched_it = vector::begin(stl_container);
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
                    MatchResultListener::shl_i8(
                        MatchResultListener::shl_string(
                            MatchResultListener::shl_i8(
                                MatchResultListener::shl::<usize>(
                                    MatchResultListener::shl_i8(listener, rt::literal(b"whose element #\0")),
                                    &raw const exam_pos,
                                ),
                                rt::literal(b" (\0"),
                            ),
                            {
                                print_to_string_3(t.p(), unmatched_it.deref());
                                t.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::describe_negation_to(
                    vector::index(&raw const (*this).matchers, exam_pos) as *const MatcherBase<*const T, T>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    vector::<string, allocator<string>>::index_mut_string(&raw mut explanations, exam_pos),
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
                let s =
                    vector::<string, allocator<string>>::index_mut_string(&raw mut explanations, i) as *const string;
                if !string::empty(s) {
                    if reason_printed {
                        MatchResultListener::shl_i8(listener, rt::literal(b",\nand \0"));
                    }
                    MatchResultListener::shl_string(
                        MatchResultListener::shl_i8(
                            MatchResultListener::shl::<usize>(
                                MatchResultListener::shl_i8(listener, rt::literal(b"whose element #\0")),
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
        T: Begin<*const T, *const *mut U> + maglev_known_node_aspects::End<*const T, *const *mut U>,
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
        while it != <T as maglev_known_node_aspects::End<*const T, *const *mut U>>::end(stl_container)
            && exam_pos != Self::count(this)
        {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::match_and_explain(
                    vector::index(&raw const (*this).matchers, exam_pos) as *const MatcherBase<*const *mut U, *mut U>,
                    it,
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, string);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    string::assign_move(
                        vector::<string, allocator<string>>::index_mut_string(&raw mut explanations, exam_pos),
                        a,
                    );
                }
            } else {
                match_ = MatcherBase::matches(
                    vector::index(&raw const (*this).matchers, exam_pos) as *const MatcherBase<*const *mut U, *mut U>,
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
        while it != <T as maglev_known_node_aspects::End<*const T, *const *mut U>>::end(stl_container) {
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
                        MatchResultListener::shl_i8(listener, rt::literal(b"which has \0")),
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
                    MatchResultListener::shl_i8(
                        MatchResultListener::shl_string(
                            MatchResultListener::shl_i8(
                                MatchResultListener::shl(
                                    MatchResultListener::shl_i8(listener, rt::literal(b"whose element #\0")),
                                    &raw const exam_pos,
                                ),
                                rt::literal(b" (\0"),
                            ),
                            {
                                print_to_string_ptr(t.p(), unmatched_it);
                                t.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::describe_negation_to(
                    vector::index(&raw const (*this).matchers, exam_pos) as *const MatcherBase<*const *mut U, *mut U>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    vector::<string, allocator<string>>::index_mut_string(&raw mut explanations, exam_pos),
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
                let s =
                    vector::<string, allocator<string>>::index_mut_string(&raw mut explanations, i) as *const string;
                if !string::empty(s) {
                    if reason_printed {
                        MatchResultListener::shl_i8(listener, rt::literal(b",\nand \0"));
                    }
                    MatchResultListener::shl_string(
                        MatchResultListener::shl_i8(
                            MatchResultListener::shl(
                                MatchResultListener::shl_i8(listener, rt::literal(b"whose element #\0")),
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
impl<T: Copy> ElementsAreMatcherImpl<*const T, Matcher<*const *mut Node, *mut Node>> {
    #[inline]
    pub unsafe fn match_and_explain_3<U: Copy>(
        this: *const Self,
        container: *const T,
        listener: *mut MatchResultListener,
    ) -> bool
    where
        T: hashing::Begin<U> + hashing::End<U>,
        U: Ne + Deref + Inc_2,
    {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = MatchResultListener::is_interested(listener);
        // explanations[i] is the explanation of the element at index i.
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(Self::count(this)));
        let stl_container = container;
        let mut it = <T as hashing::Begin<U>>::begin(*stl_container);
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while <U as Ne>::ne(it, <T as hashing::End<U>>::end(*stl_container)) && exam_pos != Self::count(this) {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::match_and_explain(
                    VectorNodeMatcher_2::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const *mut Node, *mut Node>,
                    &<U as Deref>::deref(it),
                    s as *mut MatchResultListener,
                );
                {
                    rt::temp!(t, string);
                    StringMatchResultListener::str(t.p(), s);
                    let a = t.live();
                    string::assign_move(
                        vector::<string, allocator<string>>::index_mut_string(&raw mut explanations, exam_pos),
                        a,
                    );
                }
            } else {
                match_ = MatcherBase::matches(
                    VectorNodeMatcher_2::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const *mut Node, *mut Node>,
                    &<U as Deref>::deref(it),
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
            <U as Inc_2>::inc(&raw mut it);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while <U as Ne>::ne(it, <T as hashing::End<U>>::end(*stl_container)) {
            actual_count = actual_count.wrapping_add(1);
            <U as Inc_2>::inc(&raw mut it);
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
                        MatchResultListener::shl_i8(listener, rt::literal(b"which has \0")),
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
                let mut unmatched_it = <T as hashing::Begin<U>>::begin(*stl_container);
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    <U as Inc_2>::inc(&raw mut unmatched_it);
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
                    MatchResultListener::shl_i8(
                        MatchResultListener::shl_string(
                            MatchResultListener::shl_i8(
                                MatchResultListener::shl(
                                    MatchResultListener::shl_i8(listener, rt::literal(b"whose element #\0")),
                                    &raw const exam_pos,
                                ),
                                rt::literal(b" (\0"),
                            ),
                            {
                                print_to_string_ptr::<*mut Node, _>(t_2.p(), {
                                    t = <U as Deref>::deref(unmatched_it);
                                    &raw const t
                                });
                                t_2.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::describe_negation_to(
                    VectorNodeMatcher_2::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const *mut Node, *mut Node>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    vector::<string, allocator<string>>::index_mut_string(&raw mut explanations, exam_pos),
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
                let s =
                    vector::<string, allocator<string>>::index_mut_string(&raw mut explanations, i) as *const string;
                if !string::empty(s) {
                    if reason_printed {
                        MatchResultListener::shl_i8(listener, rt::literal(b",\nand \0"));
                    }
                    MatchResultListener::shl_string(
                        MatchResultListener::shl_i8(
                            MatchResultListener::shl(
                                MatchResultListener::shl_i8(listener, rt::literal(b"whose element #\0")),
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
impl<T: Copy, const N: i32, const M: i32> ElementsAreMatcherImpl<*const BitMask<T, N, M>> {
    #[inline]
    pub unsafe fn match_and_explain(
        this: *const Self,
        container: *const BitMask<T, N, M>,
        listener: *mut MatchResultListener,
    ) -> bool
    where
        BitMask<T, N, M>: NeWithValue + End + TrailingZeros + Inc,
    {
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
        while <BitMask<T, N, M> as NeWithValue>::ne(it, <BitMask<T, N, M> as End>::end(*stl_container))
            && exam_pos != Self::count(this)
        {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = MatcherBase::match_and_explain(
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
                        vector::<string, allocator<string>>::index_mut_string(&raw mut explanations, exam_pos),
                        a,
                    );
                }
            } else {
                match_ = MatcherBase::matches(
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
            <BitMask<T, N, M> as Inc>::inc(&raw mut it);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while <BitMask<T, N, M> as NeWithValue>::ne(it, <BitMask<T, N, M> as End>::end(*stl_container)) {
            actual_count = actual_count.wrapping_add(1);
            <BitMask<T, N, M> as Inc>::inc(&raw mut it);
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
                        MatchResultListener::shl_i8(listener, rt::literal(b"which has \0")),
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
                    <BitMask<T, N, M> as Inc>::inc(&raw mut unmatched_it);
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
                    MatchResultListener::shl_i8(
                        MatchResultListener::shl_string(
                            MatchResultListener::shl_i8(
                                MatchResultListener::shl(
                                    MatchResultListener::shl_i8(listener, rt::literal(b"whose element #\0")),
                                    &raw const exam_pos,
                                ),
                                rt::literal(b" (\0"),
                            ),
                            {
                                print_to_string_3::<i32>(t_2.p(), {
                                    t = unmatched_it.deref();
                                    &raw const t
                                });
                                t_2.live()
                            },
                        ),
                        rt::literal(b") \0"),
                    );
                }
                MatcherBase::describe_negation_to(
                    VectorI32Matcher::index(&raw const (*this).matchers, exam_pos)
                        as *const MatcherBase<*const i32, i32>,
                    MatchResultListener::stream(listener),
                );
                print_if_not_empty(
                    vector::<string, allocator<string>>::index_mut_string(&raw mut explanations, exam_pos),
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
                let s =
                    vector::<string, allocator<string>>::index_mut_string(&raw mut explanations, i) as *const string;
                if !string::empty(s) {
                    if reason_printed {
                        MatchResultListener::shl_i8(listener, rt::literal(b",\nand \0"));
                    }
                    MatchResultListener::shl_string(
                        MatchResultListener::shl_i8(
                            MatchResultListener::shl(
                                MatchResultListener::shl_i8(listener, rt::literal(b"whose element #\0")),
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
rt::forward!(ElementsAreMatcherImpl<*const span<i32, *const i32>> as NewWithFirstPtr<i32, __wrap_iter<*const i32>>: new(first: __wrap_iter<*const i32>, last: __wrap_iter<*const i32>) -> Self = Self::new_i32_span_ptr);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<*const span<i32, *const i32>> as NewWithFirst<Matcher<*const i32, i32>, __wrap_iter<*mut Matcher<*const i32, i32>>>: new(first: __wrap_iter<*mut Matcher<*const i32, i32>>, last: __wrap_iter<*mut Matcher<*const i32, i32>>) -> Self = Self::new_i32_span_matcher);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<*const span<i32>> as NewWithFirstPtr<i32, __wrap_iter<*const i32>>: new(first: __wrap_iter<*const i32>, last: __wrap_iter<*const i32>) -> Self = Self::new_i32_span_ptr_2);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<*const span<i32>> as NewWithFirst<Matcher<*const i32, i32>, __wrap_iter<*mut Matcher<*const i32, i32>>>: new(first: __wrap_iter<*mut Matcher<*const i32, i32>>, last: __wrap_iter<*mut Matcher<*const i32, i32>>) -> Self = Self::new_i32_span_matcher_2);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<*const vector<i32, allocator<i32>>> as NewWithFirst<Matcher<*const i32, i32>, __wrap_iter<*mut Matcher<*const i32, i32>>>: new(first: __wrap_iter<*mut Matcher<*const i32, i32>>, last: __wrap_iter<*mut Matcher<*const i32, i32>>) -> Self = Self::new_i32_vector);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImplString as NewWithFirst<MatcherString, __wrap_iter<*mut MatcherString>>: new(first: __wrap_iter<*mut MatcherString>, last: __wrap_iter<*mut MatcherString>) -> Self = Self::new_string);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImplU8 as NewWithFirstPtr<u8, __wrap_iter<*const u8>>: new(first: __wrap_iter<*const u8>, last: __wrap_iter<*const u8>) -> Self = Self::new_u8_str);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImplU8 as NewWithFirst<Matcher<*const u8, u8>, __wrap_iter<*mut Matcher<*const u8, u8>>>: new(first: __wrap_iter<*mut Matcher<*const u8, u8>>, last: __wrap_iter<*mut Matcher<*const u8, u8>>) -> Self = Self::new_u8_u8);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImplU16 as NewWithFirstPtr<u16, __wrap_iter<*const u16>>: new(first: __wrap_iter<*const u16>, last: __wrap_iter<*const u16>) -> Self = Self::new_u16);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImplU32 as NewWithFirst<Matcher<*const u32, u32>, __wrap_iter<*mut Matcher<*const u32, u32>>>: new(first: __wrap_iter<*mut Matcher<*const u32, u32>>, last: __wrap_iter<*mut Matcher<*const u32, u32>>) -> Self = Self::new_u32_array);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<*const ConstVector<i32>> as NewWithFirstPtr<i32, __wrap_iter<*const i32>>: new(first: __wrap_iter<*const i32>, last: __wrap_iter<*const i32>) -> Self = Self::new_i32_vector_ptr);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<*const ConstVector<i32>> as NewWithFirst<Matcher<*const i32, i32>, __wrap_iter<*mut Matcher<*const i32, i32>>>: new(first: __wrap_iter<*mut Matcher<*const i32, i32>>, last: __wrap_iter<*mut Matcher<*const i32, i32>>) -> Self = Self::new_i32_vector_matcher);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<*const Vector<i32>> as NewWithFirst<Matcher<*const i32, i32>, __wrap_iter<*mut Matcher<*const i32, i32>>>: new(first: __wrap_iter<*mut Matcher<*const i32, i32>>, last: __wrap_iter<*mut Matcher<*const i32, i32>>) -> Self = Self::new_i32_vector_matcher);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<*const BasicBlockVector, Matcher<*const *mut BasicBlock, *mut BasicBlock>> as NewWithFirst<Matcher<*const *mut BasicBlock, *mut BasicBlock>, __wrap_iter<*mut Matcher<*const *mut BasicBlock, *mut BasicBlock>>>: new(first: __wrap_iter<*mut Matcher<*const *mut BasicBlock, *mut BasicBlock>>, last: __wrap_iter<*mut Matcher<*const *mut BasicBlock, *mut BasicBlock>>) -> Self = Self::new_basic_block_vector);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<*const BasicBlock, Matcher<*const *mut Node, *mut Node>> as NewWithFirst<Matcher<*const *mut Node, *mut Node>, __wrap_iter<*mut Matcher<*const *mut Node, *mut Node>>>: new(first: __wrap_iter<*mut Matcher<*const *mut Node, *mut Node>>, last: __wrap_iter<*mut Matcher<*const *mut Node, *mut Node>>) -> Self = Self::new_basic_block);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<*const NodeInputs, Matcher<*const *mut Node, *mut Node>> as NewWithFirst<Matcher<*const *mut Node, *mut Node>, __wrap_iter<*mut Matcher<*const *mut Node, *mut Node>>>: new(first: __wrap_iter<*mut Matcher<*const *mut Node, *mut Node>>, last: __wrap_iter<*mut Matcher<*const *mut Node, *mut Node>>) -> Self = Self::new_node_inputs_matcher);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<*const NodeInputs, Matcher<*const *mut Node, *mut Node>> as NewWithFirstPtr<*mut Node, __wrap_iter<*const *mut Node>>: new(first: __wrap_iter<*const *mut Node>, last: __wrap_iter<*const *mut Node>) -> Self = Self::new_node_inputs_ptr);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<*const NodeUses, Matcher<*const *mut Node, *mut Node>> as NewWithFirst<Matcher<*const *mut Node, *mut Node>, __wrap_iter<*mut Matcher<*const *mut Node, *mut Node>>>: new(first: __wrap_iter<*mut Matcher<*const *mut Node, *mut Node>>, last: __wrap_iter<*mut Matcher<*const *mut Node, *mut Node>>) -> Self = Self::new_node_uses);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<*const BitMask<u32, 16>> as NewWithFirst<Matcher<*const i32, i32>, __wrap_iter<*mut Matcher<*const i32, i32>>>: new(first: __wrap_iter<*mut Matcher<*const i32, i32>>, last: __wrap_iter<*mut Matcher<*const i32, i32>>) -> Self = Self::new_u32_bit_mask);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<*const BitMask<usize, 8, 3>> as NewWithFirst<Matcher<*const i32, i32>, __wrap_iter<*mut Matcher<*const i32, i32>>>: new(first: __wrap_iter<*mut Matcher<*const i32, i32>>, last: __wrap_iter<*mut Matcher<*const i32, i32>>) -> Self = Self::new_usize);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> DescribeTo<V> for ElementsAreMatcherImpl<*const T, U> {
    #[inline(always)]
    unsafe fn describe_to(this: *const Self, os: *mut ostream) {
        ElementsAreMatcherImpl::<*const T, U>::describe_to::<V>(this, os)
    }
}

#[cfg(feature = "v8")]
pub trait Deref: Sized {
    unsafe fn deref(this: Self) -> *mut Node;
}

pub trait Ne: Sized {
    unsafe fn ne(this: Self, other: Self) -> bool;
}

pub trait Inc_2: Sized {
    unsafe fn inc(this: *mut Self) -> *mut Self;
}

pub trait Inc: Sized {
    unsafe fn inc(this: *mut Self) -> *mut Self;
}

pub trait End: Sized {
    unsafe fn end(this: Self) -> Self;
}

pub trait NeWithValue: Sized {
    unsafe fn ne(a: Self, b: Self) -> bool;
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
    pub unsafe fn destroy(this: *mut Self) { vector::destroy(&raw mut (*this).matched); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(num_elements: usize, num_matchers: usize) -> Self {
        let mut this = Self { num_elements, num_matchers, matched: rt::room!(vector<i8, allocator<i8>>) };
        this.matched =
            vector::<i8, allocator<i8>>::with_n_and_value_2(this.num_elements.wrapping_mul(this.num_matchers), &0);
        this
    }

    #[inline]
    pub unsafe fn lhs_size(this: *const Self) -> usize { (*this).num_elements }

    #[inline]
    pub unsafe fn rhs_size(this: *const Self) -> usize { (*this).num_matchers }

    #[inline]
    pub unsafe fn has_edge(this: *const Self, ilhs: usize, irhs: usize) -> bool {
        *vector::index(&raw const (*this).matched, Self::space_index(this, ilhs, irhs)) == 1
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn set_edge(this: *mut Self, ilhs: usize, irhs: usize, b: bool) {
        *vector::index_mut(&raw mut (*this).matched, Self::space_index(this, ilhs, irhs)) =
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
    pub unsafe fn destroy(this: *mut Self) { vector::destroy(&raw mut (*this).matcher_describers); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(matcher_flags: UnorderedMatcherRequireFlags) -> Self {
        Self { match_flags: matcher_flags, matcher_describers: vector::new() }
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
                Message::shl_i8_array(Message::shl(t.live(), n), rt::literal(b" element\0")),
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
    pub _of: PhantomData<Container>,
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
rt::forward!(UnorderedElementsAreMatcherImpl<*const MapI32UseCounterFeature> as DescribeTo<()>: describe_to(this: *const Self, os: *mut ostream) = Self::describe_to);

/// Functor for use in TransformTuple.
/// Performs matcher_cast<Target> on an input argument of any type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastAndAppendTransform<Target> {
    pub _empty: u8,
    pub _of: PhantomData<Target>,
}

impl<T: Copy> CastAndAppendTransform<*const T> {
    #[inline]
    pub unsafe fn call<Arg: Copy, U: Copy, V: Copy>(ret: *mut U, this: Self, a: V)
    where
        MatcherCastImpl<*const T, Arg>: CastImpl<U, V, true, (), 0, ()>,
    {
        matcher_cast::<_, _, MatcherCastImpl<*const T, Arg>, true, (), 0, ()>(ret, a);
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
    pub unsafe fn to_matcher<const N: usize>(ret: *mut Matcher<*const NodeUses, NodeUses>, this: *const Self)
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
            back_inserter(&raw mut matchers),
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
impl<MatcherTuple: Copy, const N: usize>
    ToMatcher<
        Matcher<*const NodeUses, NodeUses>,
        *const UnorderedElementsAreMatcher<MatcherTuple>,
        *const NodeUses,
        (),
        N,
        (),
    > for UnorderedElementsAreMatcher<MatcherTuple>
where
    CastAndAppendTransform<*const *mut Node>: TransformTupleValues<
            MatcherTuple,
            Matcher<*const *mut Node, *mut Node>,
            back_insert_iterator<VectorNodeMatcher_2>,
        >,
{
    #[inline(always)]
    unsafe fn to_matcher(ret: *mut Matcher<*const NodeUses, NodeUses>, this: *const Self) {
        UnorderedElementsAreMatcher::<MatcherTuple>::to_matcher::<N>(ret, this)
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
    pub unsafe fn to_matcher<T: Copy, U: Copy, const N: usize, V: Copy>(
        ret: *mut Matcher<*const T, T>,
        this: *const Self,
    ) where
        __split_buffer<U>: rt::Destroy,
        vector<U, allocator<U>>: rt::Destroy,
        U: Dtor<(), (), (), 0, 0, 0> + NewWithZone<*mut U, (), false, (), (), false>,
        CastAndAppendTransform<*const V>:
            TransformTupleValues<MatcherTuple, U, back_insert_iterator<vector<U, allocator<U>>>>,
        Matcher<*const T, T>: Construct<T>,
        ElementsAreMatcherImpl<*const T, U>: NewWithFirst<U, __wrap_iter<*mut U>>,
    {
        rt::scoped!(vector<U, allocator<U>>, matchers = vector::<U, allocator<U>>::new());
        vector::<U, allocator<U>>::reserve_2(&raw mut matchers, N);
        <CastAndAppendTransform<*const V> as TransformTupleValues<
            MatcherTuple,
            U,
            back_insert_iterator<vector<U, allocator<U>>>,
        >>::transform_tuple_values(
            rt::zeroed::<CastAndAppendTransform<*const V>>(),
            &raw const (*this).matchers,
            back_inserter(&raw mut matchers),
        );
        <Matcher<*const T, T> as Construct<T>>::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImpl<*const T, U>>())
                    as *mut ElementsAreMatcherImpl<*const T, U>,
                <ElementsAreMatcherImpl<*const T, U> as NewWithFirst<U, __wrap_iter<*mut U>>>::new(
                    vector::begin_mut(&raw mut matchers),
                    vector::end_mut(&raw mut matchers),
                ),
            ) as *const MatcherInterface<*const T>,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl ElementsAreMatcher<tuple_0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_matcher_bit_mask<T: Copy, const N: i32, const M: i32>(
        ret: *mut Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>,
        this: *const Self,
    ) where
        Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>>: Construct<BitMask<T, N, M>>,
        ElementsAreMatcherImpl<*const BitMask<T, N, M>>:
            NewWithFirst<Matcher<*const i32, i32>, __wrap_iter<*mut Matcher<*const i32, i32>>>,
    {
        rt::scoped!(VectorI32Matcher, matchers = VectorI32Matcher::new());
        VectorI32Matcher::reserve_2(&raw mut matchers, 0);
        <Matcher<*const BitMask<T, N, M>, BitMask<T, N, M>> as Construct<BitMask<T, N, M>>>::construct(
            ret,
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImpl<*const BitMask<T, N, M>>>())
                    as *mut ElementsAreMatcherImpl<*const BitMask<T, N, M>>,
                <ElementsAreMatcherImpl<*const BitMask<T, N, M>> as NewWithFirst<
                    Matcher<*const i32, i32>,
                    __wrap_iter<*mut Matcher<*const i32, i32>>,
                >>::new(
                    VectorI32Matcher::begin_mut(&raw mut matchers), VectorI32Matcher::end_mut(&raw mut matchers)
                ),
            ) as *const MatcherInterface<*const BitMask<T, N, M>>,
        );
    }
}

pub trait NewWithFirst<T, InputIter>: Sized {
    unsafe fn new(first: InputIter, last: InputIter) -> Self;
}

#[cfg(feature = "unittests")]
impl<T: Copy, MatcherTuple: Copy, U: Copy, const N: usize, V: Copy>
    ToMatcher<Matcher<*const T, T>, *const ElementsAreMatcher<MatcherTuple>, *const T, U, N, V>
    for ElementsAreMatcher<MatcherTuple>
where
    __split_buffer<U>: rt::Destroy,
    vector<U, allocator<U>>: rt::Destroy,
    U: Dtor<(), (), (), 0, 0, 0> + NewWithZone<*mut U, (), false, (), (), false>,
    CastAndAppendTransform<*const V>:
        TransformTupleValues<MatcherTuple, U, back_insert_iterator<vector<U, allocator<U>>>>,
    Matcher<*const T, T>: Construct<T>,
    ElementsAreMatcherImpl<*const T, U>: NewWithFirst<U, __wrap_iter<*mut U>>,
{
    #[inline(always)]
    unsafe fn to_matcher(ret: *mut Matcher<*const T, T>, this: *const Self) {
        ElementsAreMatcher::<MatcherTuple>::to_matcher::<T, U, N, V>(ret, this)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnorderedElementsAreArrayMatcher as NewWithZone<*mut UnorderedElementsAreArrayMatcher, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(UnorderedElementsAreArrayMatcher as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(UnorderedElementsAreArrayMatcher as ToMatcher<Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature>, *const UnorderedElementsAreArrayMatcher, *const MapI32UseCounterFeature, (), 0, ()>: to_matcher(ret: *mut Matcher<*const MapI32UseCounterFeature, MapI32UseCounterFeature>, this: *const Self) = Self::to_matcher);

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
        Self { matchers: vector::new_copy(&raw const (*other).matchers) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { vector::destroy(&raw mut (*this).matchers); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new<Iter: Copy>(first: Iter, last: Iter) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
        Iter: Distance + UnwrapRange<*const T>,
    {
        Self { matchers: vector::<T, allocator<T>>::with_first_first::<Iter, *const T>(first, last) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_matcher<U: Copy>(ret: *mut Matcher<*const U, U>, this: *const Self)
    where
        Matcher<*const U, U>: Construct<U>,
        ElementsAreMatcherImpl<*const U, Matcher<*const T, T>>: NewWithFirstPtr<T, __wrap_iter<*const T>>,
    {
        <Matcher<*const U, U> as Construct<U>>::construct(ret, rt::new_at(rt::operator_new(size_of::<ElementsAreMatcherImpl<*const U, Matcher<*const T, T>>>()) as *mut ElementsAreMatcherImpl<*const U, Matcher<*const T, T>>, <ElementsAreMatcherImpl<*const U, Matcher<*const T, T>> as NewWithFirstPtr<T, __wrap_iter<*const T>>>::new(vector::begin(&raw const (*this).matchers), vector::end(&raw const (*this).matchers))) as *const MatcherInterface<*const U>);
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

impl<T: Copy> Dtor<(), (), (), 0, 0, 0> for ElementsAreArrayMatcher<T> {
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { ElementsAreArrayMatcher::<T>::destroy(this) }
}

impl<T: Copy> rt::Destroy for ElementsAreArrayMatcher<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementsAreArrayMatcher<T>) { ElementsAreArrayMatcher::destroy(this) }
}

pub trait NewWithFirstPtr<T, InputIter>: Sized {
    unsafe fn new(first: InputIter, last: InputIter) -> Self;
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy> ToMatcher<Matcher<*const U, U>, *const ElementsAreArrayMatcher<T>, *const U, (), 0, ()>
    for ElementsAreArrayMatcher<T>
where
    Matcher<*const U, U>: Construct<U>,
    ElementsAreMatcherImpl<*const U, Matcher<*const T, T>>: NewWithFirstPtr<T, __wrap_iter<*const T>>,
{
    #[inline(always)]
    unsafe fn to_matcher(ret: *mut Matcher<*const U, U>, this: *const Self) {
        ElementsAreArrayMatcher::<T>::to_matcher::<U>(ret, this)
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

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn elements_are_array_with_last<Iter: Copy, T: Copy>(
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
    elements_are_array_with_last(ret, pointer, pointer.add(count));
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn elements_are_array<Container: Copy, T: Copy>(
    ret: *mut ElementsAreArrayMatcher<T>,
    container: *const Container,
) where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    Container: Begin<*const Container, __wrap_iter<*const T>>
        + maglev_known_node_aspects::End<*const Container, __wrap_iter<*const T>>,
{
    elements_are_array_with_last(
        ret,
        <Container as Begin<*const Container, __wrap_iter<*const T>>>::begin(container),
        <Container as maglev_known_node_aspects::End<*const Container, __wrap_iter<*const T>>>::end(container),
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
pub const N_: AnythingMatcher = AnythingMatcher { _empty: 0 };

pub static N__STATIC: rt::Const<AnythingMatcher> = rt::Const::new(N_);

/// A<T>() returns a matcher that matches any value of type T.
/// Creates a matcher that matches any value of the given type T.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn a<T: Copy, U: Copy>(ret: *mut Matcher<T, U>)
where
    Matcher<T, U>: ConstructWithValue<*const AnythingMatcher, *const AnythingMatcher, ()>,
{
    <Matcher<T, U> as ConstructWithValue<*const AnythingMatcher, *const AnythingMatcher, ()>>::construct(
        ret,
        N__STATIC.p(),
    );
}

pub trait ConstructWithValue<T, M, U>: Sized {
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
    make_polymorphic_matcher(
        ret,
        &rt::scoped(StrEqualityMatcher::new(
            &mut rt::scoped(string::with_value(str_ as *const i8, rt::zeroed!(allocator<i8>))).0,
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
    make_polymorphic_matcher(
        ret,
        &rt::scoped(HasSubstrMatcher::new(
            &rt::scoped(string::with_value(substring as *const i8, rt::zeroed!(allocator<i8>))).0,
        ))
        .0,
    );
}

/// Matches a string that ends with 'suffix' (case-sensitive).
#[cfg(feature = "unittests")]
pub unsafe fn ends_with<const N: usize>(ret: *mut PolymorphicMatcher<EndsWithMatcher>, suffix: *const [i8; N]) {
    make_polymorphic_matcher(
        ret,
        &rt::scoped(EndsWithMatcher::new(
            &rt::scoped(string::with_value(suffix as *const i8, rt::zeroed!(allocator<i8>))).0,
        ))
        .0,
    );
}

pub unsafe fn elements_are<const N: usize>(matchers: *const [i8; N]) -> ElementsAreMatcher<tuple_1<*const i8>> {
    ElementsAreMatcher::new(make_tuple_i8(matchers))
}

pub unsafe fn elements_are_with_6_matchers<Args0: Copy>(
    matchers: Args0,
    matchers_2: Args0,
    matchers_3: Args0,
    matchers_4: Args0,
    matchers_5: Args0,
    matchers_6: Args0,
) -> ElementsAreMatcher<tuple_6<Args0, Args0, Args0, Args0, Args0, Args0>> {
    ElementsAreMatcher::new_2(&make_tuple_with_6_args_2(
        matchers, matchers_2, matchers_3, matchers_4, matchers_5, matchers_6,
    ))
}

pub unsafe fn elements_are_with_2_matchers<Args0: Copy, T: Copy>(
    matchers: Args0,
    matchers_2: Args0,
) -> ElementsAreMatcher<T>
where
    T: NewWith2Values<Args0, Args0>,
{
    ElementsAreMatcher::new(make_tuple_with_2_args_3::<_, T>(matchers, matchers_2))
}

pub unsafe fn elements_are_with_matcher<T: Copy, U: Copy>(matchers: T) -> ElementsAreMatcher<U>
where
    U: NewWithFn<T>,
{
    ElementsAreMatcher::new(make_tuple_with_arg_2::<_, U>(matchers))
}

pub unsafe fn any_of<Args0: Copy, T: Copy>(matchers: Args0, matchers_2: Args0) -> VariadicMatcher<T>
where
    T: NewWith2Values<Args0, Args0>,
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
                        crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::has_substr(t.p(), rt::literal(b"length overflow while decoding\0"));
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
