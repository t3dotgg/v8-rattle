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

use crate::include::v8_maybe::NewWithZone;
use crate::lib::array::array;
use crate::lib::iterator::back_insert_iterator;
use crate::lib::memory::allocator;
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::span::span;
use crate::lib::string::string;
use crate::lib::tuple::{
    NewWithOperation, TupleI32I32I32, make_tuple_i8, make_tuple_with_2_args_3, make_tuple_with_6_args_2,
    make_tuple_with_arg_2, tuple, tuple_1, tuple_1_2, tuple_4, tuple_6,
};
use crate::lib::type_traits::{false_type, integral_constant};
use crate::lib::vector::vector;
use crate::third_party::fuzztest::src::fuzztest::internal::domains::aggregate_of_impl::NewWithScopesClosure;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::Print;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::MatcherString;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::{Message, print_message};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{universal_print, universal_print_3};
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
    TupleIsolateLocal, TupleIsolateMatcherObject, TupleIsolateMatcherSharedArrayBuffer, TupleNode,
    TupleNodeMatcherNode, TupleNodeMatcherU32, TupleNodeNode, TupleStringEndsWithMatcher, TupleTask,
    TupleTaskMatcherF64, TupleUniquePtr, get_copy_matcher_0, get_copy_matcher_1, get_copy_matcher_tuple,
    get_copy_source_location_0, get_copy_source_location_1,
};
#[cfg(feature = "unittests")]
use crate::lib::vector::{
    VectorBasicBlock, VectorI32Matcher, VectorNodeMatcher, VectorNodeMatcher_2, VectorTryAbortResult, VectorU32Matcher,
    VectorU8Matcher,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleEmbedderStackState, TupleF32, TupleF64, TupleFnFunctionRef, TupleGCConfig, TupleIsolateU32,
    TupleStringHasSubstrMatcher, TupleTryAbortResultEqMatcher, get_copy_f64_tuple,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    AllOfMatcherImpl, ContainsMatcher, EndsWithMatcher, FieldMatcher, FloatingEqMatcher, HasSubstrMatcher,
    StartsWithMatcher, StrEqualityMatcher, UnorderedElementsAreArrayMatcher, match_print_and_explain_i8,
    match_print_and_explain_node, match_print_and_explain_string, match_print_and_explain_task,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MatcherI32Span, MatcherI32Vector,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_printers::UniversalPrinterArray;
#[cfg(feature = "unittests")]
use crate::testing::gmock_support::{
    BitEqMatcherP, BitEqMatcherPGmockImpl, IsInt32MatcherP, IsInt32MatcherPGmockImpl, IsNaNMatcher,
    IsNaNMatcherGmockImpl, IsStringMatcherP, IsStringMatcherPGmockImpl, IsUndefinedMatcher,
    IsUndefinedMatcherGmockImpl,
};
#[cfg(feature = "v8")]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{Matcher, MatcherInterface};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::Task;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::less;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::ios::ios_base;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::iterator::{__wrap_iter, back_inserter, eq_wrap_iter};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::map::map;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{ConstructAtChunkSourceChunk, DestroyAt, default_delete, unique_ptr};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::split_buffer::__split_buffer;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::sstream::stringstream;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{
    TupleMatcher, TupleMatcherMatcher, get_copy_0_2, get_copy_0_5, get_copy_0_tuple, get_copy_0_tuple_2, get_copy_1_2,
    get_copy_1_5, get_copy_1_tuple, get_copy_1_tuple_2, get_copy_2, get_copy_2_2, get_copy_2_6, get_copy_2_tuple,
    get_copy_3_2, get_copy_3_4, get_copy_4_2, get_copy_5, get_copy_ptr_0, get_copy_ptr_1, tuple_0, tuple_1_3, tuple_2,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::unordered_set::UnorderedSetString;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::utility::{integer_sequence_1, pair};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::vector::VectorConstructTransaction;
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::logging::Shl;
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::turboshaft::fast_hash;
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    ContainerPrinter, PrintSmartPointer, PrintValue, UniversalPrinter, print_to_string_2, universal_print_2,
    universal_print_4, universal_print_ptr,
};
#[cfg(not(feature = "libv8.so"))]
use rt::offset_of;
#[cfg(not(feature = "libv8.so"))]
use std::ptr;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_object;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::common::EmbedderStackState;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_array_buffer::SharedArrayBuffer;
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
use crate::src::base::vector::Vector;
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
use crate::src::objects::swiss_hash_table_helpers::{BitMask, TrailingZeros};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::tasks::cancelable_task::TryAbortResult;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::zone::zone_containers::{BasicBlockVector, NodeVector, ZoneVector};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::fuzztest::src::fuzztest::internal::domains::one_of_impl::GetBool;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    DescribeTo, EqMatcher, MatchAndExplain, MatchAndExplainWithValue, MatchResultListener, MatcherBase,
    MatcherDescriberInterface, MatcherTask, MatcherUseCounterFeature, NewMove, PolymorphicMatcher,
    make_polymorphic_matcher, make_polymorphic_matcher_2,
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
rt::derives!(StringMatchResultListener, base: MatchResultListener);

#[cfg(feature = "unittests")]
impl StringMatchResultListener {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(STRING_MATCH_RESULT_LISTENER_VTABLE));
        self.ss.destroy();
        MatchResultListener::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self) {
        self.m().vptr = Ptr::new(rt::table!(STRING_MATCH_RESULT_LISTENER_VTABLE));
        *self.p().cast::<MatchResultListener>().m() =
            MatchResultListener::new(self.ss.p().cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
        self.m().vptr = Ptr::new(rt::table!(STRING_MATCH_RESULT_LISTENER_VTABLE));
        self.ss.construct();
    }

    /// Returns the explanation accumulated so far.
    #[inline]
    pub unsafe fn str(&self, ret: Ptr<string>) { self.ss.str(ret); }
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
    unsafe fn destroy(this: *mut StringMatchResultListener) { StringMatchResultListener::destroy(&*this) }
}

#[cfg(feature = "unittests")]
pub static STRING_MATCH_RESULT_LISTENER_VTABLE: rt::Const<(rt::VTable<StringMatchResultListenerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: StringMatchResultListenerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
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
    MatcherCastImpl<Ptr<pair<UseCounterFeature, i32>>, pair<UseCounterFeature, i32>>;

pub type MatcherCastImplI32Span = MatcherCastImpl<Ptr<span<i32>>, ElementsAreMatcher<tuple<i32, i32, i32>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplTask =
    MatcherCastImpl<Ptr<unique_ptr<Task, default_delete<Task>>>, PolymorphicMatcher<IsNullMatcher>>;

pub type MatcherCastImplI32VectorI32I32 =
    MatcherCastImpl<Ptr<vector<i32, allocator<i32>>>, ElementsAreMatcher<TupleI32I32I32>>;

pub type MatcherCastImplI32VectorI32I32_2 = MatcherCastImpl<Ptr<vector<i32, allocator<i32>>>, ElementsAreMatcherI32>;

pub type MatcherCastImplI32VectorI32I32_3 =
    MatcherCastImpl<Ptr<vector<i32, allocator<i32>>>, ElementsAreMatcher<tuple<i32, i32, i32>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplI32VectorI32 =
    MatcherCastImpl<Ptr<vector<i32, allocator<i32>>>, ElementsAreMatcher<TupleI32I32>>;

pub type MatcherCastImplI32Vector = MatcherCastImpl<Ptr<vector<i32, allocator<i32>>>, ElementsAreMatcher<tuple_1_2>>;

pub type MatcherCastImplString =
    MatcherCastImpl<Ptr<vector<string, allocator<string>>>, ElementsAreMatcher<tuple_1<Ptr<i8>>>>;

pub type MatcherCastImplU8U8 = MatcherCastImpl<Ptr<vector<u8, allocator<u8>>>, ElementsAreArrayMatcher<u8>>;

pub type MatcherCastImplU8I32I32 = MatcherCastImpl<Ptr<vector<u8, allocator<u8>>>, ElementsAreMatcher<TupleI32I32I32>>;

pub type MatcherCastImplU8I32 =
    MatcherCastImpl<Ptr<vector<u8, allocator<u8>>>, ElementsAreMatcher<tuple<i32, i32, i32>>>;

pub type MatcherCastImplU16 = MatcherCastImpl<Ptr<vector<u16, allocator<u16>>>, ElementsAreArrayMatcher<u16>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplI32Vector_2 = MatcherCastImpl<Ptr<Vector<i32>>, ElementsAreMatcher<tuple<i32, i32, i32>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplBasicBlockVector =
    MatcherCastImpl<Ptr<BasicBlockVector>, ElementsAreMatcher<tuple_2<Ptr<BasicBlock>, Ptr<BasicBlock>>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplBasicBlock =
    MatcherCastImpl<Ptr<BasicBlock>, ElementsAreMatcher<tuple_2<Ptr<Node>, Ptr<Node>>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplNodeInputsNode =
    MatcherCastImpl<Ptr<NodeInputs>, ElementsAreMatcher<tuple<Ptr<Node>, Ptr<Node>, Ptr<Node>>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplNodeInputs =
    MatcherCastImpl<Ptr<NodeInputs>, ElementsAreMatcher<tuple_2<Ptr<Node>, Ptr<Node>>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplNodeUsesNode =
    MatcherCastImpl<Ptr<NodeUses>, UnorderedElementsAreMatcher<tuple<Ptr<Node>, Ptr<Node>, Ptr<Node>>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplNodeUses =
    MatcherCastImpl<Ptr<NodeUses>, UnorderedElementsAreMatcher<tuple_2<Ptr<Node>, Ptr<Node>>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplU32Tuple = MatcherCastImpl<Ptr<BitMask<u32, 16>>, ElementsAreMatcher<tuple_0>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplU32I32I32 = MatcherCastImpl<Ptr<BitMask<u32, 16>>, ElementsAreMatcher<TupleI32I32I32>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplU32I32I32_2 = MatcherCastImpl<Ptr<BitMask<u32, 16>>, ElementsAreMatcher<tuple<i32, i32, i32>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplU32I32I32_3 = MatcherCastImpl<Ptr<BitMask<u32, 16>>, ElementsAreMatcher<TupleI32I32>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplU32I32 = MatcherCastImpl<Ptr<BitMask<u32, 16>>, ElementsAreMatcher<tuple_1_2>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplUsizeTuple = MatcherCastImpl<Ptr<BitMask<usize, 8, 3>>, ElementsAreMatcher<tuple_0>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplUsizeI32I32 = MatcherCastImpl<Ptr<BitMask<usize, 8, 3>>, ElementsAreMatcher<TupleI32I32I32>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplUsizeI32I32_2 =
    MatcherCastImpl<Ptr<BitMask<usize, 8, 3>>, ElementsAreMatcher<tuple<i32, i32, i32>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplUsizeI32I32_3 = MatcherCastImpl<Ptr<BitMask<usize, 8, 3>>, ElementsAreMatcher<TupleI32I32>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplUsizeI32 = MatcherCastImpl<Ptr<BitMask<usize, 8, 3>>, ElementsAreMatcher<tuple_1_2>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImplNode = MatcherCastImpl<Ptr<Ptr<Node>>, VariadicMatcher<tuple_2<Ptr<Node>, Ptr<Node>>>>;

impl<T: Copy, M: Copy> MatcherCastImpl<Ptr<T>, M> {
    #[inline]
    pub unsafe fn cast<U: Copy, V: Copy, const N: bool, W: Copy, X: Copy, const K: usize>(
        ret: Ptr<U>,
        polymorphic_matcher_or_value: V,
    ) where
        Self: CastImpl<U, V, N, W, X, K>,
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
        <Self as CastImpl<U, V, N, W, X, K>>::cast_impl(
            ret,
            polymorphic_matcher_or_value,
            false_type { _empty: 0, _of: PhantomData },
            false_type { _empty: 0, _of: PhantomData },
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_no_ignore<U: Copy, V: Copy, W: Copy>(
        ret: Ptr<Matcher<Ptr<T>, T>>,
        polymorphic_matcher_or_value: Ptr<M>,
        p2: false_type,
        p3: false_type,
    ) where
        MatcherBaseImpl<M, U>: Apply<Ptr<T>, T, V, W>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        polymorphic_matcher_or_value.cast::<MatcherBaseImpl<M, U>>().to_matcher::<Ptr<T>, T, V, W>(ret);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_no_ignore_2<U: Copy>(
        ret: Ptr<Matcher<Ptr<T>, T>>,
        polymorphic_matcher_or_value: M,
        p2: false_type,
        p3: false_type,
    ) where
        Matcher<Ptr<T>, T>: ConstructF64<T>,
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
        MatcherBaseImpl_2::<M> { _empty: 0, _of: PhantomData }.to_matcher::<_, _, U>(ret);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> MatcherCastImpl<Ptr<T>, PolymorphicMatcher<U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl<V: Copy>(
        ret: Ptr<V>,
        polymorphic_matcher_or_value: Ptr<PolymorphicMatcher<U>>,
        p2: false_type,
        p3: false_type,
    ) where
        PolymorphicMatcher<U>: ToMatcher<V, Ptr<T>>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <PolymorphicMatcher<U> as ToMatcher<V, Ptr<T>>>::to_matcher(&polymorphic_matcher_or_value, ret);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<M: Copy> MatcherCastImpl<Ptr<M>, M> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_ignore(
        ret: Ptr<Matcher<Ptr<M>, M>>,
        polymorphic_matcher_or_value: M,
        p2: false_type,
        p3: false_type,
    ) where
        Matcher<Ptr<M>, M>: ConstructWithValueAndValue<M>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <Matcher<Ptr<M>, M> as ConstructWithValueAndValue<M>>::construct(&ret, polymorphic_matcher_or_value);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy> MatcherCastImpl<Ptr<T>, VariadicMatcher<U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl(
        ret: Ptr<Matcher<Ptr<T>, T>>,
        polymorphic_matcher_or_value: Ptr<VariadicMatcher<U>>,
        p2: false_type,
        p3: false_type,
    ) where
        vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>: rt::Destroy,
        VariadicMatcher<U>: CreateVariadicMatcher<Matcher<Ptr<T>, T>, Ptr<T>>,
        Matcher<Ptr<T>, T>: ConstructMatcherInterface<T>,
        AnyOfMatcherImpl<Ptr<T>, Matcher<Ptr<T>, T>>: NewWithMatchers<T, T>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        polymorphic_matcher_or_value.to_matcher::<T, T, AnyOfMatcherImpl<Ptr<T>, Matcher<Ptr<T>, T>>>(ret);
    }
}

impl<T: Copy, U: Copy> MatcherCastImpl<Ptr<T>, ElementsAreArrayMatcher<U>> {
    #[inline]
    pub unsafe fn cast_impl<V: Copy>(
        ret: Ptr<V>,
        polymorphic_matcher_or_value: Ptr<ElementsAreArrayMatcher<U>>,
        p2: false_type,
        p3: false_type,
    ) where
        ElementsAreArrayMatcher<U>: ToMatcher_3<V, Ptr<T>>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <ElementsAreArrayMatcher<U> as ToMatcher_3<V, Ptr<T>>>::to_matcher(&polymorphic_matcher_or_value, ret);
    }
}

impl<T: Copy, U: Copy> MatcherCastImpl<Ptr<T>, ElementsAreMatcher<U>> {
    #[inline]
    pub unsafe fn cast_impl<V: Copy, W: Copy, const N: usize, X: Copy>(
        ret: Ptr<V>,
        polymorphic_matcher_or_value: Ptr<ElementsAreMatcher<U>>,
        p2: false_type,
        p3: false_type,
    ) where
        ElementsAreMatcher<U>: ToMatcher_2<V, Ptr<T>, W, N, X>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <ElementsAreMatcher<U> as ToMatcher_2<V, Ptr<T>, W, N, X>>::to_matcher(&polymorphic_matcher_or_value, ret);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<M: Copy> MatcherCastImpl<Ptr<string>, M> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_ignore_2<T: Copy>(
        ret: Ptr<MatcherString>,
        polymorphic_matcher_or_value: Ptr<T>,
        p2: false_type,
        p3: false_type,
    ) where
        MatcherString: ConstructWithValueAndValueAndValue<T>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <MatcherString as ConstructWithValueAndValueAndValue<T>>::construct(&ret, polymorphic_matcher_or_value);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> MatcherCastImpl<Ptr<string>, EqMatcher<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl(
        ret: Ptr<MatcherString>,
        polymorphic_matcher_or_value: Ptr<EqMatcher<T>>,
        p2: false_type,
        p3: false_type,
    ) where
        MatcherBase<Ptr<string>, string>: gtest_matchers::Construct<T, Ptr<EqMatcher<T>>>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        ret.construct_from_value::<Ptr<EqMatcher<T>>, _>(polymorphic_matcher_or_value);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> MatcherCastImpl<Ptr<T>, EqMatcher<U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_eq_matcher(
        ret: Ptr<Matcher<Ptr<T>, T>>,
        polymorphic_matcher_or_value: Ptr<EqMatcher<U>>,
        p2: false_type,
        p3: false_type,
    ) where
        Matcher<Ptr<T>, T>: ConstructWithValueU32<U, Ptr<EqMatcher<U>>>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        <Matcher<Ptr<T>, T> as ConstructWithValueU32<U, Ptr<EqMatcher<U>>>>::construct(
            &ret,
            polymorphic_matcher_or_value,
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> MatcherCastImpl<Ptr<T>, ContainsMatcher> {
    #[inline]
    pub unsafe fn cast_impl(
        ret: Ptr<Matcher<Ptr<T>, T>>,
        polymorphic_matcher_or_value: ContainsMatcher,
        p2: false_type,
        p3: false_type,
    ) where
        Matcher<Ptr<T>, T>: Construct<T>,
        ContainsMatcherImpl<Ptr<T>>: ConstructWithInnerMatcher,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        polymorphic_matcher_or_value.to_matcher(ret);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> MatcherCastImpl<Ptr<NodeUses>, UnorderedElementsAreMatcher<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl<const N: usize>(
        ret: Ptr<Matcher<Ptr<NodeUses>, NodeUses>>,
        polymorphic_matcher_or_value: Ptr<UnorderedElementsAreMatcher<T>>,
        p2: false_type,
        p3: false_type,
    ) where
        TransformTupleValuesHelper<
            T,
            CastAndAppendTransform<Ptr<Ptr<Node>>>,
            back_insert_iterator<VectorNodeMatcher_2>,
        >: Run<Ptr<Node>, T, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        polymorphic_matcher_or_value.to_matcher::<N>(ret);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, const N: i32, const M: i32> MatcherCastImpl<Ptr<BitMask<T, N, M>>, ElementsAreMatcher<tuple_0>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast_impl_tuple(
        ret: Ptr<Matcher<Ptr<BitMask<T, N, M>>, BitMask<T, N, M>>>,
        polymorphic_matcher_or_value: Ptr<ElementsAreMatcher<tuple_0>>,
        p2: false_type,
        p3: false_type,
    ) where
        Matcher<Ptr<BitMask<T, N, M>>, BitMask<T, N, M>>: Construct<BitMask<T, N, M>>,
        ElementsAreMatcherImpl<Ptr<BitMask<T, N, M>>>:
            NewWithFirst<Matcher<Ptr<i32>, i32>, __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>>,
    {
        // M is implicitly convertible to Matcher<T>, which means that either
        // M is a polymorphic matcher or Matcher<T> has an implicit constructor
        // from M.  In both cases using the implicit conversion will produce a
        // matcher.
        //
        // Even if T has an implicit constructor from M, it won't be called because
        // creating Matcher<T> would require a chain of two user-defined conversions
        // (first to create T from M and then to create Matcher<T> from T).
        polymorphic_matcher_or_value.to_matcher_bit_mask(ret);
    }
}

pub trait CastImpl<T, U, const IGNORE: bool, V, W, const N: usize>: Sized {
    unsafe fn cast_impl(ret: Ptr<T>, polymorphic_matcher_or_value: U, p2: false_type, p3: false_type);
}

impl<U: Copy, V: Copy, T: Copy, M: Copy, const N: bool, W: Copy, X: Copy, const K: usize> Cast<U, V, N, W, X, K>
    for MatcherCastImpl<Ptr<T>, M>
where
    Self: CastImpl<U, V, N, W, X, K>,
{
    #[inline(always)]
    unsafe fn cast(ret: Ptr<U>, polymorphic_matcher_or_value: V) {
        MatcherCastImpl::<Ptr<T>, M>::cast::<U, V, N, W, X, K>(ret, polymorphic_matcher_or_value)
    }
}

pub trait ToMatcher_2<T, Container, U, const N: usize, V>: Sized {
    unsafe fn to_matcher(&self, ret: Ptr<T>);
}

pub trait ToMatcher_3<T, Container>: Sized {
    unsafe fn to_matcher(&self, ret: Ptr<T>);
}

pub trait ConstructWithValueU32<T, M>: Sized {
    unsafe fn construct(&self, m: M);
}

pub trait ToMatcher<T, T_2>: Sized {
    unsafe fn to_matcher(&self, ret: Ptr<T>);
}

pub trait ConstructWithValueAndValue<T>: Sized {
    unsafe fn construct(&self, value: T);
}

pub trait ConstructWithValueAndValueAndValue<T>: Sized {
    unsafe fn construct(&self, s: Ptr<T>);
}

#[cfg(feature = "unittests")]
impl<V: Copy, U: Copy, T: Copy> CastImpl<V, Ptr<PolymorphicMatcher<U>>, false, (), (), 0>
    for MatcherCastImpl<Ptr<T>, PolymorphicMatcher<U>>
where
    PolymorphicMatcher<U>: ToMatcher<V, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: Ptr<V>,
        polymorphic_matcher_or_value: Ptr<PolymorphicMatcher<U>>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<Ptr<T>, PolymorphicMatcher<U>>::cast_impl::<V>(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<Ptr<EmbedderStackState>, EmbedderStackState> as CastImpl<Matcher<Ptr<EmbedderStackState>, EmbedderStackState>, EmbedderStackState, true, (), (), 0>: cast_impl(ret: Ptr<Matcher<Ptr<EmbedderStackState>, EmbedderStackState>>, polymorphic_matcher_or_value: EmbedderStackState, p2: false_type, p3: false_type) = Self::cast_impl_ignore);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<Ptr<f64>, f64> as CastImpl<Matcher<Ptr<f64>, f64>, f64, true, (), (), 0>: cast_impl(ret: Ptr<Matcher<Ptr<f64>, f64>>, polymorphic_matcher_or_value: f64, p2: false_type, p3: false_type) = Self::cast_impl_ignore);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<Ptr<i32>, i32> as CastImpl<Matcher<Ptr<i32>, i32>, i32, true, (), (), 0>: cast_impl(ret: Ptr<Matcher<Ptr<i32>, i32>>, polymorphic_matcher_or_value: i32, p2: false_type, p3: false_type) = Self::cast_impl_ignore);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplUseCounterFeature as CastImpl<MatcherUseCounterFeature, pair<UseCounterFeature, i32>, true, (), (), 0>: cast_impl(ret: Ptr<MatcherUseCounterFeature>, polymorphic_matcher_or_value: pair<UseCounterFeature, i32>, p2: false_type, p3: false_type) = Self::cast_impl_ignore);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<Ptr<u8>, u8> as CastImpl<Matcher<Ptr<u8>, u8>, u8, true, (), (), 0>: cast_impl(ret: Ptr<Matcher<Ptr<u8>, u8>>, polymorphic_matcher_or_value: u8, p2: false_type, p3: false_type) = Self::cast_impl_ignore);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<Ptr<u16>, u16> as CastImpl<Matcher<Ptr<u16>, u16>, u16, true, (), (), 0>: cast_impl(ret: Ptr<Matcher<Ptr<u16>, u16>>, polymorphic_matcher_or_value: u16, p2: false_type, p3: false_type) = Self::cast_impl_ignore);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>> as CastImpl<Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>, Ptr<BasicBlock>, true, (), (), 0>: cast_impl(ret: Ptr<Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>>, polymorphic_matcher_or_value: Ptr<BasicBlock>, p2: false_type, p3: false_type) = Self::cast_impl_ignore);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<Ptr<Ptr<Node>>, Ptr<Node>> as CastImpl<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>, true, (), (), 0>: cast_impl(ret: Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>, polymorphic_matcher_or_value: Ptr<Node>, p2: false_type, p3: false_type) = Self::cast_impl_ignore);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<Ptr<f64>, i32> as CastImpl<Matcher<Ptr<f64>, f64>, i32, true, (), (), 0>: cast_impl(ret: Ptr<Matcher<Ptr<f64>, f64>>, polymorphic_matcher_or_value: i32, p2: false_type, p3: false_type) = Self::cast_impl);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<Ptr<f64>, BitEqMatcherP<f64, TupleF64>> as CastImpl<Matcher<Ptr<f64>, f64>, Ptr<BitEqMatcherP<f64, TupleF64>>, false, (), (), 0>: cast_impl(ret: Ptr<Matcher<Ptr<f64>, f64>>, polymorphic_matcher_or_value: Ptr<BitEqMatcherP<f64, TupleF64>>, p2: false_type, p3: false_type) = Self::cast_impl_no_ignore::<TupleF64, (), ()>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<Ptr<Local<Value>>, IsInt32MatcherP> as CastImpl<Matcher<Ptr<Local<Value>>, Local<Value>>, Ptr<IsInt32MatcherP>, false, (), (), 0>: cast_impl(ret: Ptr<Matcher<Ptr<Local<Value>>, Local<Value>>>, polymorphic_matcher_or_value: Ptr<IsInt32MatcherP>, p2: false_type, p3: false_type) = Self::cast_impl_no_ignore::<tuple_1_2, IsInt32MatcherPGmockImpl, i32>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<Ptr<Local<Value>>, IsStringMatcherP> as CastImpl<Matcher<Ptr<Local<Value>>, Local<Value>>, Ptr<IsStringMatcherP>, false, (), (), 0>: cast_impl(ret: Ptr<Matcher<Ptr<Local<Value>>, Local<Value>>>, polymorphic_matcher_or_value: Ptr<IsStringMatcherP>, p2: false_type, p3: false_type) = Self::cast_impl_no_ignore::<tuple_1<Ptr<i8>>, IsStringMatcherPGmockImpl, Ptr<i8>>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<Ptr<f64>, IsNaNMatcher> as CastImpl<Matcher<Ptr<f64>, f64>, IsNaNMatcher, false, (), (), 0>: cast_impl(ret: Ptr<Matcher<Ptr<f64>, f64>>, polymorphic_matcher_or_value: IsNaNMatcher, p2: false_type, p3: false_type) = Self::cast_impl_no_ignore_2::<IsNaNMatcherGmockImpl<Ptr<f64>>>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<Ptr<Local<Value>>, IsUndefinedMatcher> as CastImpl<Matcher<Ptr<Local<Value>>, Local<Value>>, IsUndefinedMatcher, false, (), (), 0>: cast_impl(ret: Ptr<Matcher<Ptr<Local<Value>>, Local<Value>>>, polymorphic_matcher_or_value: IsUndefinedMatcher, p2: false_type, p3: false_type) = Self::cast_impl_no_ignore_2::<IsUndefinedMatcherGmockImpl>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<Ptr<f64>, FloatingEqMatcher> as CastImpl<Matcher<Ptr<f64>, f64>, Ptr<FloatingEqMatcher>, false, (), (), 0>: cast_impl(ret: Ptr<Matcher<Ptr<f64>, f64>>, polymorphic_matcher_or_value: Ptr<FloatingEqMatcher>, p2: false_type, p3: false_type) = Self::cast_impl);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> CastImpl<Matcher<Ptr<T>, T>, Ptr<VariadicMatcher<U>>, false, (), (), 0>
    for MatcherCastImpl<Ptr<T>, VariadicMatcher<U>>
where
    vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>: rt::Destroy,
    VariadicMatcher<U>: CreateVariadicMatcher<Matcher<Ptr<T>, T>, Ptr<T>>,
    Matcher<Ptr<T>, T>: ConstructMatcherInterface<T>,
    AnyOfMatcherImpl<Ptr<T>, Matcher<Ptr<T>, T>>: NewWithMatchers<T, T>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: Ptr<Matcher<Ptr<T>, T>>,
        polymorphic_matcher_or_value: Ptr<VariadicMatcher<U>>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<Ptr<T>, VariadicMatcher<U>>::cast_impl(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<Ptr<MapI32UseCounterFeature>, UnorderedElementsAreArrayMatcher> as CastImpl<Matcher<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature>, Ptr<UnorderedElementsAreArrayMatcher>, false, (), (), 0>: cast_impl(ret: Ptr<Matcher<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature>>, polymorphic_matcher_or_value: Ptr<UnorderedElementsAreArrayMatcher>, p2: false_type, p3: false_type) = Self::cast_impl);

impl<V: Copy, U: Copy, T: Copy> CastImpl<V, Ptr<ElementsAreArrayMatcher<U>>, false, (), (), 0>
    for MatcherCastImpl<Ptr<T>, ElementsAreArrayMatcher<U>>
where
    ElementsAreArrayMatcher<U>: ToMatcher_3<V, Ptr<T>>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: Ptr<V>,
        polymorphic_matcher_or_value: Ptr<ElementsAreArrayMatcher<U>>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<Ptr<T>, ElementsAreArrayMatcher<U>>::cast_impl::<V>(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy> CastImpl<T, Ptr<ElementsAreMatcher<TupleI32I32>>, false, V, W, 0>
    for MatcherCastImpl<Ptr<U>, ElementsAreMatcher<TupleI32I32>>
where
    ElementsAreMatcher<TupleI32I32>: ToMatcher_2<T, Ptr<U>, V, 2, W>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: Ptr<T>,
        polymorphic_matcher_or_value: Ptr<ElementsAreMatcher<TupleI32I32>>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<Ptr<U>, ElementsAreMatcher<TupleI32I32>>::cast_impl::<T, V, 2, W>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy, const N: usize, X: Copy>
    CastImpl<T, Ptr<ElementsAreMatcher<tuple<U, U, U>>>, false, W, X, N>
    for MatcherCastImpl<Ptr<V>, ElementsAreMatcher<tuple<U, U, U>>>
where
    ElementsAreMatcher<tuple<U, U, U>>: ToMatcher_2<T, Ptr<V>, W, N, X>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: Ptr<T>,
        polymorphic_matcher_or_value: Ptr<ElementsAreMatcher<tuple<U, U, U>>>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<Ptr<V>, ElementsAreMatcher<tuple<U, U, U>>>::cast_impl::<T, W, N, X>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

impl<T: Copy, U: Copy, V: Copy, W: Copy> CastImpl<T, Ptr<ElementsAreMatcher<tuple_1_2>>, false, V, W, 0>
    for MatcherCastImpl<Ptr<U>, ElementsAreMatcher<tuple_1_2>>
where
    ElementsAreMatcher<tuple_1_2>: ToMatcher_2<T, Ptr<U>, V, 1, W>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: Ptr<T>,
        polymorphic_matcher_or_value: Ptr<ElementsAreMatcher<tuple_1_2>>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<Ptr<U>, ElementsAreMatcher<tuple_1_2>>::cast_impl::<T, V, 1, W>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    CastImpl<Matcher<Ptr<T>, T>, Ptr<ElementsAreMatcher<tuple_6<U, U, U, U, U, U>>>, false, V, (), 0>
    for MatcherCastImpl<Ptr<T>, ElementsAreMatcher<tuple_6<U, U, U, U, U, U>>>
where
    __split_buffer<Matcher<Ptr<V>, V>>: rt::Destroy,
    vector<Matcher<Ptr<V>, V>, allocator<Matcher<Ptr<V>, V>>>: rt::Destroy,
    Matcher<Ptr<V>, V>: rt::Destroy,
    Ptr<Matcher<Ptr<V>, V>>: ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<V>, V>>, Matcher<Ptr<V>, V>, 0, 0, false>,
    Matcher<Ptr<T>, T>: Construct<T>,
    ElementsAreMatcherImpl<Ptr<T>, Matcher<Ptr<V>, V>>:
        NewWithFirst<Matcher<Ptr<V>, V>, __wrap_iter<Ptr<Matcher<Ptr<V>, V>>>>,
    MatcherCastImpl<Ptr<V>, U>: CastImpl<Matcher<Ptr<V>, V>, U, true, (), (), 0>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: Ptr<Matcher<Ptr<T>, T>>,
        polymorphic_matcher_or_value: Ptr<ElementsAreMatcher<tuple_6<U, U, U, U, U, U>>>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<Ptr<T>, ElementsAreMatcher<tuple_6<U, U, U, U, U, U>>>::cast_impl::<
            Matcher<Ptr<T>, T>,
            Matcher<Ptr<V>, V>,
            6,
            V,
        >(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy>
    CastImpl<Matcher<Ptr<T>, T>, Ptr<ElementsAreMatcher<tuple_4<U, U, U, U>>>, false, V, (), 0>
    for MatcherCastImpl<Ptr<T>, ElementsAreMatcher<tuple_4<U, U, U, U>>>
where
    __split_buffer<Matcher<Ptr<V>, V>>: rt::Destroy,
    vector<Matcher<Ptr<V>, V>, allocator<Matcher<Ptr<V>, V>>>: rt::Destroy,
    Matcher<Ptr<V>, V>: rt::Destroy,
    Ptr<Matcher<Ptr<V>, V>>: ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<V>, V>>, Matcher<Ptr<V>, V>, 0, 0, false>,
    Matcher<Ptr<T>, T>: Construct<T>,
    ElementsAreMatcherImpl<Ptr<T>, Matcher<Ptr<V>, V>>:
        NewWithFirst<Matcher<Ptr<V>, V>, __wrap_iter<Ptr<Matcher<Ptr<V>, V>>>>,
    MatcherCastImpl<Ptr<V>, U>: CastImpl<Matcher<Ptr<V>, V>, U, true, (), (), 0>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: Ptr<Matcher<Ptr<T>, T>>,
        polymorphic_matcher_or_value: Ptr<ElementsAreMatcher<tuple_4<U, U, U, U>>>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<Ptr<T>, ElementsAreMatcher<tuple_4<U, U, U, U>>>::cast_impl::<
            Matcher<Ptr<T>, T>,
            Matcher<Ptr<V>, V>,
            4,
            V,
        >(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy, W: Copy>
    CastImpl<Matcher<Ptr<T>, T>, Ptr<ElementsAreMatcher<tuple_1<Ptr<U>>>>, false, V, W, 0>
    for MatcherCastImpl<Ptr<T>, ElementsAreMatcher<tuple_1<Ptr<U>>>>
where
    __split_buffer<V>: rt::Destroy,
    vector<V, allocator<V>>: rt::Destroy,
    Ptr<V>: ConstructAtChunkSourceChunk<Ptr<V>, V, 0, 0, false> + DestroyAt<()>,
    TransformTupleValuesHelper<
        tuple_1<Ptr<U>>,
        CastAndAppendTransform<Ptr<W>>,
        back_insert_iterator<vector<V, allocator<V>>>,
    >: Run<W, tuple_1<Ptr<U>>, V>,
    Matcher<Ptr<T>, T>: Construct<T>,
    ElementsAreMatcherImpl<Ptr<T>, V>: NewWithFirst<V, __wrap_iter<Ptr<V>>>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: Ptr<Matcher<Ptr<T>, T>>,
        polymorphic_matcher_or_value: Ptr<ElementsAreMatcher<tuple_1<Ptr<U>>>>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<Ptr<T>, ElementsAreMatcher<tuple_1<Ptr<U>>>>::cast_impl::<Matcher<Ptr<T>, T>, V, 1, W>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> CastImpl<Matcher<Ptr<T>, T>, Ptr<ElementsAreMatcher<tuple_2<Ptr<U>, Ptr<U>>>>, false, (), (), 0>
    for MatcherCastImpl<Ptr<T>, ElementsAreMatcher<tuple_2<Ptr<U>, Ptr<U>>>>
where
    __split_buffer<Matcher<Ptr<Ptr<U>>, Ptr<U>>>: rt::Destroy,
    vector<Matcher<Ptr<Ptr<U>>, Ptr<U>>, allocator<Matcher<Ptr<Ptr<U>>, Ptr<U>>>>: rt::Destroy,
    Matcher<Ptr<Ptr<U>>, Ptr<U>>: rt::Destroy,
    Ptr<Matcher<Ptr<Ptr<U>>, Ptr<U>>>:
        ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<Ptr<U>>, Ptr<U>>>, Matcher<Ptr<Ptr<U>>, Ptr<U>>, 0, 0, false>,
    Matcher<Ptr<T>, T>: Construct<T>,
    ElementsAreMatcherImpl<Ptr<T>, Matcher<Ptr<Ptr<U>>, Ptr<U>>>:
        NewWithFirst<Matcher<Ptr<Ptr<U>>, Ptr<U>>, __wrap_iter<Ptr<Matcher<Ptr<Ptr<U>>, Ptr<U>>>>>,
    MatcherCastImpl<Ptr<Ptr<U>>, Ptr<U>>: CastImpl<Matcher<Ptr<Ptr<U>>, Ptr<U>>, Ptr<U>, true, (), (), 0>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: Ptr<Matcher<Ptr<T>, T>>,
        polymorphic_matcher_or_value: Ptr<ElementsAreMatcher<tuple_2<Ptr<U>, Ptr<U>>>>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<Ptr<T>, ElementsAreMatcher<tuple_2<Ptr<U>, Ptr<U>>>>::cast_impl::<
            Matcher<Ptr<T>, T>,
            Matcher<Ptr<Ptr<U>>, Ptr<U>>,
            2,
            Ptr<U>,
        >(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<Ptr<NodeInputs>, ElementsAreMatcher<TupleNode>> as CastImpl<Matcher<Ptr<NodeInputs>, NodeInputs>, Ptr<ElementsAreMatcher<TupleNode>>, false, (), (), 0>: cast_impl(ret: Ptr<Matcher<Ptr<NodeInputs>, NodeInputs>>, polymorphic_matcher_or_value: Ptr<ElementsAreMatcher<TupleNode>>, p2: false_type, p3: false_type) = Self::cast_impl::<Matcher<Ptr<NodeInputs>, NodeInputs>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, 5, Ptr<Node>>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<Ptr<string>, Ptr<i8>> as CastImpl<MatcherString, Ptr<i8>, true, (), (), 0>: cast_impl(ret: Ptr<MatcherString>, polymorphic_matcher_or_value: Ptr<i8>, p2: false_type, p3: false_type) = Self::cast_impl_ignore_2::<i8>);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<Ptr<string>, string> as CastImpl<MatcherString, Ptr<string>, true, (), (), 0>: cast_impl(ret: Ptr<MatcherString>, polymorphic_matcher_or_value: Ptr<string>, p2: false_type, p3: false_type) = Self::cast_impl_ignore_2::<string>);

#[cfg(feature = "unittests")]
impl<T: Copy> CastImpl<MatcherString, Ptr<EqMatcher<T>>, false, (), (), 0>
    for MatcherCastImpl<Ptr<string>, EqMatcher<T>>
where
    MatcherBase<Ptr<string>, string>: gtest_matchers::Construct<T, Ptr<EqMatcher<T>>>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: Ptr<MatcherString>,
        polymorphic_matcher_or_value: Ptr<EqMatcher<T>>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<Ptr<string>, EqMatcher<T>>::cast_impl(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<Ptr<u8>, i32> as CastImpl<Matcher<Ptr<u8>, u8>, i32, true, (), (), 0>: cast_impl(ret: Ptr<Matcher<Ptr<u8>, u8>>, polymorphic_matcher_or_value: i32, p2: false_type, p3: false_type) = Self::cast_impl);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<Ptr<u32>, i32> as CastImpl<Matcher<Ptr<u32>, u32>, i32, true, (), (), 0>: cast_impl(ret: Ptr<Matcher<Ptr<u32>, u32>>, polymorphic_matcher_or_value: i32, p2: false_type, p3: false_type) = Self::cast_impl);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> CastImpl<Matcher<Ptr<T>, T>, Ptr<EqMatcher<U>>, false, (), (), 0>
    for MatcherCastImpl<Ptr<T>, EqMatcher<U>>
where
    Matcher<Ptr<T>, T>: ConstructWithValueU32<U, Ptr<EqMatcher<U>>>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: Ptr<Matcher<Ptr<T>, T>>,
        polymorphic_matcher_or_value: Ptr<EqMatcher<U>>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<Ptr<T>, EqMatcher<U>>::cast_impl_eq_matcher(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> CastImpl<Matcher<Ptr<T>, T>, ContainsMatcher, false, (), (), 0>
    for MatcherCastImpl<Ptr<T>, ContainsMatcher>
where
    Matcher<Ptr<T>, T>: Construct<T>,
    ContainsMatcherImpl<Ptr<T>>: ConstructWithInnerMatcher,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: Ptr<Matcher<Ptr<T>, T>>,
        polymorphic_matcher_or_value: ContainsMatcher,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<Ptr<T>, ContainsMatcher>::cast_impl(ret, polymorphic_matcher_or_value, p2, p3)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize>
    CastImpl<Matcher<Ptr<NodeUses>, NodeUses>, Ptr<UnorderedElementsAreMatcher<T>>, false, (), (), N>
    for MatcherCastImpl<Ptr<NodeUses>, UnorderedElementsAreMatcher<T>>
where
    TransformTupleValuesHelper<T, CastAndAppendTransform<Ptr<Ptr<Node>>>, back_insert_iterator<VectorNodeMatcher_2>>:
        Run<Ptr<Node>, T, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: Ptr<Matcher<Ptr<NodeUses>, NodeUses>>,
        polymorphic_matcher_or_value: Ptr<UnorderedElementsAreMatcher<T>>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<Ptr<NodeUses>, UnorderedElementsAreMatcher<T>>::cast_impl::<N>(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, const M: i32>
    CastImpl<Matcher<Ptr<BitMask<T, N, M>>, BitMask<T, N, M>>, Ptr<ElementsAreMatcher<tuple_0>>, false, (), (), 0>
    for MatcherCastImpl<Ptr<BitMask<T, N, M>>, ElementsAreMatcher<tuple_0>>
where
    Matcher<Ptr<BitMask<T, N, M>>, BitMask<T, N, M>>: Construct<BitMask<T, N, M>>,
    ElementsAreMatcherImpl<Ptr<BitMask<T, N, M>>>:
        NewWithFirst<Matcher<Ptr<i32>, i32>, __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>>,
{
    #[inline(always)]
    unsafe fn cast_impl(
        ret: Ptr<Matcher<Ptr<BitMask<T, N, M>>, BitMask<T, N, M>>>,
        polymorphic_matcher_or_value: Ptr<ElementsAreMatcher<tuple_0>>,
        p2: false_type,
        p3: false_type,
    ) {
        MatcherCastImpl::<Ptr<BitMask<T, N, M>>, ElementsAreMatcher<tuple_0>>::cast_impl_tuple(
            ret,
            polymorphic_matcher_or_value,
            p2,
            p3,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImpl<Ptr<Ptr<Node>>, Ptr<rt::c_void>> as CastImpl<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Ptr<rt::c_void>>, true, (), (), 0>: cast_impl(ret: Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>, polymorphic_matcher_or_value: Ptr<Ptr<rt::c_void>>, p2: false_type, p3: false_type) = Self::cast_impl);

/// This more specialized version is used when matcher_cast()'s argument
/// is already a Matcher.  This only compiles when type T can be
/// statically converted to type U.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherCastImplMatcher_2<T, M> {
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
rt::derives!([T: Copy, M: Copy] MatcherCastImplImpl<T, M>, base: MatcherInterface<T>);

#[cfg(feature = "unittests")]
impl<T: Copy> MatcherCastImplImpl<Ptr<TNode<T>>, Matcher<Ptr<Node>>> {
    /// We delegate the matching logic to the source matcher.
    #[inline]
    pub unsafe fn match_and_explain(&self, x: Ptr<TNode<T>>, listener: Ptr<MatchResultListener>) -> bool {
        // Do not allow implicitly converting base*/& to derived*/&.
        // Do the cast to `U` explicitly if necessary.
        // Otherwise, let implicit conversions do the trick.
        self.source_matcher.match_and_explain(Ptr::to(&mut x.to_node_ptr()), listener)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> MatcherCastImplImpl<Ptr<T>, Matcher<T>> {
    #[inline]
    pub unsafe fn match_and_explain_2(&self, x: Ptr<T>, listener: Ptr<MatchResultListener>) -> bool {
        // Do not allow implicitly converting base*/& to derived*/&.
        // Do the cast to `U` explicitly if necessary.
        // Otherwise, let implicit conversions do the trick.
        self.source_matcher.match_and_explain(x, listener)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> MatcherCastImplImpl<Ptr<T>, Matcher<U>> {
    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) { self.source_matcher.describe_to(os); }

    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) { self.source_matcher.describe_negation_to(os); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherCastImplImplVtable<M, T> {
    pub destroy: unsafe fn(*mut MatcherCastImplImpl<Ptr<T>, M>),
    pub delete: unsafe fn(*mut MatcherCastImplImpl<Ptr<T>, M>),
    pub describe_to: unsafe fn(*const MatcherCastImplImpl<Ptr<T>, M>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const MatcherCastImplImpl<Ptr<T>, M>, *mut ostream),
    pub match_and_explain: unsafe fn(*const MatcherCastImplImpl<Ptr<T>, M>, *const T, *mut MatchResultListener) -> bool,
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> MatcherCastImplMatcher_2<Ptr<T>, Matcher<U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn cast(ret: Ptr<Matcher<Ptr<T>, T>>, source_matcher: Ptr<Matcher<U>>)
    where
        Matcher<Ptr<T>, T>: ConstructMatcherInterface<T>,
        MatcherCastImplImpl<Ptr<T>, Matcher<U>>: NewWithSourceMatcher<U>,
    {
        <Matcher<Ptr<T>, T> as ConstructMatcherInterface<T>>::construct(
            &ret,
            rt::new_at(
                rt::operator_new(size_of::<MatcherCastImplImpl<Ptr<T>, Matcher<U>>>())
                    .cast::<MatcherCastImplImpl<Ptr<T>, Matcher<U>>>(),
                <MatcherCastImplImpl<Ptr<T>, Matcher<U>> as NewWithSourceMatcher<U>>::new(source_matcher),
            )
            .cast(),
        );
    }
}

#[cfg(feature = "unittests")]
pub trait NewWithSourceMatcher<T>: Sized {
    unsafe fn new(source_matcher: Ptr<Matcher<T>>) -> Self;
}

#[cfg(feature = "unittests")]
pub trait ConstructMatcherInterface<T>: Sized {
    unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<T>>>);
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Cast<Matcher<Ptr<T>, T>, Ptr<Matcher<U>>, false, (), (), 0>
    for MatcherCastImplMatcher_2<Ptr<T>, Matcher<U>>
where
    Matcher<Ptr<T>, T>: ConstructMatcherInterface<T>,
    MatcherCastImplImpl<Ptr<T>, Matcher<U>>: NewWithSourceMatcher<U>,
{
    #[inline(always)]
    unsafe fn cast(ret: Ptr<Matcher<Ptr<T>, T>>, source_matcher: Ptr<Matcher<U>>) {
        MatcherCastImplMatcher_2::<Ptr<T>, Matcher<U>>::cast(ret, source_matcher)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<Ptr<TNode<Context>>, Matcher<Ptr<Node>>> as NewWithSourceMatcher<Ptr<Node>>: new(source_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<Ptr<TNode<Int32T>>, Matcher<Ptr<Node>>> as NewWithSourceMatcher<Ptr<Node>>: new(source_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<Ptr<TNode<IntPtrT>>, Matcher<Ptr<Node>>> as NewWithSourceMatcher<Ptr<Node>>: new(source_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<Ptr<TNode<Object>>, Matcher<Ptr<Node>>> as NewWithSourceMatcher<Ptr<Node>>: new(source_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<Ptr<TNode<Smi>>, Matcher<Ptr<Node>>> as NewWithSourceMatcher<Ptr<Node>>: new(source_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<Ptr<TNode<Uint32T>>, Matcher<Ptr<Node>>> as NewWithSourceMatcher<Ptr<Node>>: new(source_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<Ptr<TNode<UintPtrT>>, Matcher<Ptr<Node>>> as NewWithSourceMatcher<Ptr<Node>>: new(source_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<Ptr<Status>, Matcher<Status>> as NewWithSourceMatcher<Status>: new(source_matcher: Ptr<Matcher<Status>>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplImpl<Ptr<Ptr<Node>>, Matcher<Ptr<Node>>> as NewWithSourceMatcher<Ptr<Node>>: new(source_matcher: Ptr<Matcher<Ptr<Node>>>) -> Self = Self::new);

#[cfg(feature = "unittests")]
impl<T: Copy> MatchAndExplain<Ptr<TNode<T>>> for MatcherCastImplImpl<Ptr<TNode<T>>, Matcher<Ptr<Node>>> {
    #[inline(always)]
    unsafe fn match_and_explain(&self, x: Ptr<TNode<T>>, listener: Ptr<MatchResultListener>) -> bool {
        MatcherCastImplImpl::<Ptr<TNode<T>>, Matcher<Ptr<Node>>>::match_and_explain(self, x, listener)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> DescribeTo<()> for MatcherCastImplImpl<Ptr<T>, Matcher<U>> {
    #[inline(always)]
    unsafe fn describe_to(&self, os: Ptr<ostream>) { MatcherCastImplImpl::<Ptr<T>, Matcher<U>>::describe_to(self, os) }
}

/// This even more specialized version is used for efficiently casting
/// a matcher to its own type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherCastImplMatcher<T, M> {
    pub _empty: u8,
    pub _of: PhantomData<(T, M)>,
}

impl<T: Copy, M: Copy> MatcherCastImplMatcher<Ptr<T>, M> {
    #[inline]
    pub unsafe fn cast(ret: Ptr<M>, matcher: Ptr<M>)
    where
        M: NewWithZone<Ptr<M>, false, (), (), (), false>,
    {
        *ret.m() = <M as NewWithZone<Ptr<M>, false, (), (), (), false>>::new(matcher);
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplMatcher<Ptr<i32>, Matcher<Ptr<i32>, i32>> as Cast<Matcher<Ptr<i32>, i32>, Ptr<Matcher<Ptr<i32>, i32>>, false, (), (), 0>: cast(ret: Ptr<Matcher<Ptr<i32>, i32>>, matcher: Ptr<Matcher<Ptr<i32>, i32>>) = Self::cast_i32);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplMatcher<Ptr<string>, MatcherString> as Cast<MatcherString, Ptr<MatcherString>, false, (), (), 0>: cast(ret: Ptr<MatcherString>, matcher: Ptr<MatcherString>) = Self::cast);

#[cfg(feature = "unittests")]
impl<T: Copy> Cast<Matcher<Ptr<Ptr<T>>, Ptr<T>>, Ptr<Matcher<Ptr<Ptr<T>>, Ptr<T>>>, false, (), (), 0>
    for MatcherCastImplMatcher<Ptr<Ptr<T>>, Matcher<Ptr<Ptr<T>>, Ptr<T>>>
where
    Matcher<Ptr<Ptr<T>>, Ptr<T>>: NewWithZone<Ptr<Matcher<Ptr<Ptr<T>>, Ptr<T>>>, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn cast(ret: Ptr<Matcher<Ptr<Ptr<T>>, Ptr<T>>>, matcher: Ptr<Matcher<Ptr<Ptr<T>>, Ptr<T>>>) {
        MatcherCastImplMatcher::<Ptr<Ptr<T>>, Matcher<Ptr<Ptr<T>>, Ptr<T>>>::cast(ret, matcher)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplMatcher<Ptr<Node>, Matcher<Ptr<Node>>> as Cast<Matcher<Ptr<Node>>, Ptr<Matcher<Ptr<Node>>>, false, (), (), 0>: cast(ret: Ptr<Matcher<Ptr<Node>>>, matcher: Ptr<Matcher<Ptr<Node>>>) = Self::cast);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplMatcher<Ptr<u8>, Matcher<Ptr<u8>, u8>> as Cast<Matcher<Ptr<u8>, u8>, Ptr<Matcher<Ptr<u8>, u8>>, false, (), (), 0>: cast(ret: Ptr<Matcher<Ptr<u8>, u8>>, matcher: Ptr<Matcher<Ptr<u8>, u8>>) = Self::cast_u8);
#[cfg(feature = "unittests")]
rt::forward!(MatcherCastImplMatcher<Ptr<u32>, Matcher<Ptr<u32>, u32>> as Cast<Matcher<Ptr<u32>, u32>, Ptr<Matcher<Ptr<u32>, u32>>, false, (), (), 0>: cast(ret: Ptr<Matcher<Ptr<u32>, u32>>, matcher: Ptr<Matcher<Ptr<u32>, u32>>) = Self::cast_u32);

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
    pub unsafe fn to_matcher<T: Copy, U: Copy, V: Copy>(self, ret: Ptr<Matcher<T, U>>)
    where
        Matcher<T, U>: ConstructF64<U>,
        V: New,
    {
        // NOLINT(runtime/explicit)
        <Matcher<T, U> as ConstructF64<U>>::construct(
            &ret,
            rt::new_at(rt::operator_new(size_of::<V>()).cast::<V>(), <V as New>::new()).cast(),
        );
    }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

#[cfg(feature = "unittests")]
pub trait ConstructF64<T>: Sized {
    unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<T>>>);
}

/// Template specialization for Matcher with parameters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherBaseImpl<Derived, T = tuple_1_2> {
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
    pub unsafe fn to_matcher<F: Copy, U: Copy, V: Copy, W: Copy>(&self, ret: Ptr<Matcher<F, U>>)
    where
        Self: Apply<F, U, V, W>,
    {
        // NOLINT(runtime/explicit)
        <Self as Apply<F, U, V, W>>::apply(self, ret, integer_sequence_1 { _empty: 0 });
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn apply_value<U: Copy, V: Copy>(
        &self,
        ret: Ptr<Matcher<Ptr<Local<Value>>, Local<Value>>>,
        p1: integer_sequence_1,
    ) where
        U: NewWithGmockP0I32<V>,
        Ptr<T>: fast_hash::Get<V, V>,
    {
        ret.construct(
            rt::new_at(
                rt::operator_new(size_of::<U>()).cast::<U>(),
                <U as NewWithGmockP0I32<V>>::new(*<Ptr<T> as fast_hash::Get<V, V>>::get(self.params.p())),
            )
            .cast(),
        );
    }
}

#[cfg(feature = "unittests")]
impl MatcherBaseImpl<BitEqMatcherP<f64, TupleF64>, TupleF64> {
    #[inline]
    pub unsafe fn apply<F: Copy>(&self, ret: Ptr<Matcher<F, f64>>, p1: integer_sequence_1)
    where
        Matcher<F, f64>: ConstructF64<f64>,
        BitEqMatcherPGmockImpl<f64, F>: NewWithGmockP0,
    {
        <Matcher<F, f64> as ConstructF64<f64>>::construct(
            &ret,
            rt::new_at(
                rt::operator_new(size_of::<BitEqMatcherPGmockImpl<f64, F>>()).cast::<BitEqMatcherPGmockImpl<f64, F>>(),
                <BitEqMatcherPGmockImpl<f64, F> as NewWithGmockP0>::new(*get_copy_f64_tuple(self.params.p())),
            )
            .cast(),
        );
    }
}

#[cfg(feature = "unittests")]
pub trait Apply<F, T, U, V>: Sized {
    unsafe fn apply(&self, ret: Ptr<Matcher<F, T>>, p1: integer_sequence_1);
}

pub trait NewWithGmockP0: Sized {
    unsafe fn new(gmock_p0: f64) -> Self;
}

pub trait NewWithGmockP0I32<expected_type>: Sized {
    unsafe fn new(gmock_p0: expected_type) -> Self;
}

#[cfg(feature = "unittests")]
impl<F: Copy> Apply<F, f64, (), ()> for MatcherBaseImpl<BitEqMatcherP<f64, TupleF64>, TupleF64>
where
    Matcher<F, f64>: ConstructF64<f64>,
    BitEqMatcherPGmockImpl<f64, F>: NewWithGmockP0,
{
    #[inline(always)]
    unsafe fn apply(&self, ret: Ptr<Matcher<F, f64>>, p1: integer_sequence_1) {
        MatcherBaseImpl::<BitEqMatcherP<f64, TupleF64>, TupleF64>::apply::<F>(self, ret, p1)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(MatcherBaseImpl<BitEqMatcherP<f32>, TupleF32> as Apply<f32, f32, (), ()>: apply(&self, ret: Ptr<Matcher<f32>>, p1: integer_sequence_1) = Self::apply);

#[cfg(feature = "unittests")]
impl<Derived: Copy, T: Copy, U: Copy, V: Copy> Apply<Ptr<Local<Value>>, Local<Value>, U, V>
    for MatcherBaseImpl<Derived, T>
where
    U: NewWithGmockP0I32<V>,
    Ptr<T>: fast_hash::Get<V, V>,
{
    #[inline(always)]
    unsafe fn apply(&self, ret: Ptr<Matcher<Ptr<Local<Value>>, Local<Value>>>, p1: integer_sequence_1) {
        MatcherBaseImpl::<Derived, T>::apply_value::<U, V>(self, ret, p1)
    }
}

pub trait Cast<T, U, const N: bool, V, W, const M: usize>: Sized {
    unsafe fn cast(ret: Ptr<T>, polymorphic_matcher_or_value: U);
}

/// In order to be safe and clear, casting between different matcher
/// types is done explicitly via matcher_cast<T>(m), which takes a
/// matcher m and returns a Matcher<T>.  It compiles only when T can be
/// statically converted to the argument type of m.
#[inline]
pub unsafe fn matcher_cast<T: Copy, U: Copy, V: Copy, const N: bool, W: Copy, X: Copy, const M: usize>(
    ret: Ptr<T>,
    matcher: U,
) where
    V: Cast<T, U, N, W, X, M>,
{
    <V as Cast<T, U, N, W, X, M>>::cast(ret, matcher);
}

/// This overload handles polymorphic matchers and values only since
/// monomorphic matchers are handled by the next one.
#[inline]
pub unsafe fn safe_matcher_cast<M: Copy, T: Copy, U: Copy, V: Copy, const N: bool, W: Copy, X: Copy, const K: usize>(
    ret: Ptr<T>,
    polymorphic_matcher_or_value: U,
) where
    MatcherCastImpl<Ptr<V>, M>: CastImpl<T, U, N, W, X, K>,
{
    matcher_cast::<_, _, MatcherCastImpl<Ptr<V>, M>, N, W, X, K>(ret, polymorphic_matcher_or_value);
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
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn safe_matcher_cast_matcher<U_2: Copy, T: Copy, U: Copy, V: Copy>(
    ret: Ptr<Matcher<Ptr<T>, U>>,
    matcher: Ptr<Matcher<U_2>>,
) where
    V: Cast<Matcher<Ptr<T>, U>, Ptr<Matcher<U_2>>, false, (), (), 0>,
{
    // Enforce that T can be implicitly converted to U.
    // In case both T and U are arithmetic types, enforce that the
    // conversion is not lossy.
    matcher_cast::<Matcher<Ptr<T>, U>, Ptr<Matcher<U_2>>, V, false, (), (), 0>(ret, matcher);
}

/// If the explanation is not empty, prints it to the ostream.
#[inline]
pub unsafe fn print_if_not_empty(explanation: Ptr<string>, os: Ptr<ostream>) {
    if !explanation.empty() && !os.is_null() {
        print_string(print_str(os, c", ".p()), explanation);
    }
}

/// Matches the value against the given matcher, prints the value and explains
/// the match result to the listener. Returns the match result.
/// 'listener' must not be NULL.
/// Value cannot be passed by const reference, because some matchers take a
/// non-const argument.
#[cfg(feature = "unittests")]
pub unsafe fn match_print_and_explain_2<Value: Copy>(
    value: Ptr<Value>,
    matcher: Ptr<Matcher<Ptr<Value>, Value>>,
    listener: Ptr<MatchResultListener>,
) -> bool {
    if !listener.is_interested() {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return matcher.matches(value);
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = matcher.match_and_explain(value, inner_listener.cast());
    universal_print_3(value, listener.stream());
    {
        rt::object!(string, t = inner_listener.str());
        print_if_not_empty(t, listener.stream());
    }
    match_
}

#[cfg(feature = "unittests")]
pub unsafe fn match_print_and_explain_3<Value: Copy>(
    value: Ptr<Value>,
    matcher: Ptr<Matcher<Ptr<Value>, Value>>,
    listener: Ptr<MatchResultListener>,
) -> bool
where
    UniversalPrinter: Print<Value>,
{
    if !listener.is_interested() {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return matcher.matches(value);
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = matcher.match_and_explain(value, inner_listener.cast());
    universal_print::<_, UniversalPrinter>(*value, listener.stream());
    {
        rt::object!(string, t = inner_listener.str());
        print_if_not_empty(t, listener.stream());
    }
    match_
}

#[cfg(feature = "unittests")]
pub unsafe fn match_print_and_explain_4<Value: Copy>(
    value: Ptr<Value>,
    matcher: Ptr<Matcher<Ptr<Value>, Value>>,
    listener: Ptr<MatchResultListener>,
) -> bool
where
    ostream: Shl<Value>,
{
    if !listener.is_interested() {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return matcher.matches(value);
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = matcher.match_and_explain(value, inner_listener.cast());
    universal_print_2(*value, listener.stream());
    {
        rt::object!(string, t = inner_listener.str());
        print_if_not_empty(t, listener.stream());
    }
    match_
}

#[cfg(feature = "unittests")]
pub unsafe fn match_print_and_explain<Value: Copy, T: Copy, U: Copy>(
    value: Ptr<Value>,
    matcher: Ptr<T>,
    listener: Ptr<MatchResultListener>,
) -> bool
where
    U: Print<Ptr<Value>>,
{
    if !listener.is_interested() {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return matcher.cast::<MatcherBase<Ptr<Value>, Value>>().matches(value);
    }
    rt::object!(inner_listener = StringMatchResultListener::construct());
    let match_ = matcher.cast::<MatcherBase<Ptr<Value>, Value>>().match_and_explain(value, inner_listener.cast());
    universal_print::<_, U>(value, listener.stream());
    {
        rt::object!(string, t = inner_listener.str());
        print_if_not_empty(t, listener.stream());
    }
    match_
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<Ptr<i8>> as MatchPrintAndExplain<Matcher<Ptr<Ptr<i8>>, Ptr<i8>>>: match_print_and_explain(value: Self, matcher: Ptr<Matcher<Ptr<Ptr<i8>>, Ptr<i8>>>, listener: Ptr<MatchResultListener>) -> bool = match_print_and_explain_i8);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<EmbedderStackState> as MatchPrintAndExplain<Matcher<Ptr<EmbedderStackState>, EmbedderStackState>>: match_print_and_explain(value: Self, matcher: Ptr<Matcher<Ptr<EmbedderStackState>, EmbedderStackState>>, listener: Ptr<MatchResultListener>) -> bool = match_print_and_explain_2::<EmbedderStackState>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Local<Value>> as MatchPrintAndExplain<Matcher<Ptr<Local<Value>>, Local<Value>>>: match_print_and_explain(value: Self, matcher: Ptr<Matcher<Ptr<Local<Value>>, Local<Value>>>, listener: Ptr<MatchResultListener>) -> bool = match_print_and_explain_2::<Local<Value>>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<TryAbortResult> as MatchPrintAndExplain<Matcher<Ptr<TryAbortResult>, TryAbortResult>>: match_print_and_explain(value: Self, matcher: Ptr<Matcher<Ptr<TryAbortResult>, TryAbortResult>>, listener: Ptr<MatchResultListener>) -> bool = match_print_and_explain_2::<TryAbortResult>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<f64> as MatchPrintAndExplain<Matcher<Ptr<f64>, f64>>: match_print_and_explain(value: Self, matcher: Ptr<Matcher<Ptr<f64>, f64>>, listener: Ptr<MatchResultListener>) -> bool = match_print_and_explain_3::<f64>);

#[cfg(feature = "unittests")]
impl<T: Copy> MatchPrintAndExplain<Matcher<Ptr<TNode<T>>, TNode<T>>> for Ptr<TNode<T>> {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: Ptr<Matcher<Ptr<TNode<T>>, TNode<T>>>,
        listener: Ptr<MatchResultListener>,
    ) -> bool {
        match_print_and_explain_3::<TNode<T>>(value, matcher, listener)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<i32> as MatchPrintAndExplain<Matcher<Ptr<i32>, i32>>: match_print_and_explain(value: Self, matcher: Ptr<Matcher<Ptr<i32>, i32>>, listener: Ptr<MatchResultListener>) -> bool = match_print_and_explain_4::<i32>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<usize> as MatchPrintAndExplain<Matcher<Ptr<usize>, usize>>: match_print_and_explain(value: Self, matcher: Ptr<Matcher<Ptr<usize>, usize>>, listener: Ptr<MatchResultListener>) -> bool = match_print_and_explain_4::<usize>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<MapI32UseCounterFeature> as MatchPrintAndExplain<Matcher<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature>>: match_print_and_explain(value: Self, matcher: Ptr<Matcher<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature>>, listener: Ptr<MatchResultListener>) -> bool = match_print_and_explain::<MapI32UseCounterFeature, Matcher<Ptr<MapI32UseCounterFeature>, MapI32UseCounterFeature>, UniversalPrinter>);

#[cfg(feature = "unittests")]
impl<T: Copy> MatchPrintAndExplain<T> for Ptr<span<i32>> {
    #[inline(always)]
    unsafe fn match_print_and_explain(value: Self, matcher: Ptr<T>, listener: Ptr<MatchResultListener>) -> bool {
        match_print_and_explain::<span<i32>, T, UniversalPrinter>(value, matcher, listener)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<UnorderedSetString> as MatchPrintAndExplain<Matcher<Ptr<UnorderedSetString>, UnorderedSetString>>: match_print_and_explain(value: Self, matcher: Ptr<Matcher<Ptr<UnorderedSetString>, UnorderedSetString>>, listener: Ptr<MatchResultListener>) -> bool = match_print_and_explain::<UnorderedSetString, Matcher<Ptr<UnorderedSetString>, UnorderedSetString>, UniversalPrinter>);

#[cfg(feature = "unittests")]
impl<T: Copy> MatchPrintAndExplain<Matcher<Ptr<vector<T, allocator<T>>>, vector<T, allocator<T>>>>
    for Ptr<vector<T, allocator<T>>>
where
    ContainerPrinter: PrintValue<Self, vector<T, allocator<T>>>,
{
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: Ptr<Matcher<Ptr<vector<T, allocator<T>>>, vector<T, allocator<T>>>>,
        listener: Ptr<MatchResultListener>,
    ) -> bool {
        match_print_and_explain::<
            vector<T, allocator<T>>,
            Matcher<Ptr<vector<T, allocator<T>>>, vector<T, allocator<T>>>,
            UniversalPrinter,
        >(value, matcher, listener)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<[u32; 4]> as MatchPrintAndExplain<Matcher<Ptr<[u32; 4]>, [u32; 4]>>: match_print_and_explain(value: Self, matcher: Ptr<Matcher<Ptr<[u32; 4]>, [u32; 4]>>, listener: Ptr<MatchResultListener>) -> bool = match_print_and_explain::<[u32; 4], Matcher<Ptr<[u32; 4]>, [u32; 4]>, UniversalPrinterArray>);

#[cfg(feature = "unittests")]
impl<T: Copy> MatchPrintAndExplain<T> for Ptr<Vector<i32>> {
    #[inline(always)]
    unsafe fn match_print_and_explain(value: Self, matcher: Ptr<T>, listener: Ptr<MatchResultListener>) -> bool {
        match_print_and_explain::<Vector<i32>, T, UniversalPrinter>(value, matcher, listener)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> MatchPrintAndExplain<Matcher<Ptr<ZoneVector<Ptr<T>>>, ZoneVector<Ptr<T>>>> for Ptr<ZoneVector<Ptr<T>>> {
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: Ptr<Matcher<Ptr<ZoneVector<Ptr<T>>>, ZoneVector<Ptr<T>>>>,
        listener: Ptr<MatchResultListener>,
    ) -> bool {
        match_print_and_explain::<
            ZoneVector<Ptr<T>>,
            Matcher<Ptr<ZoneVector<Ptr<T>>>, ZoneVector<Ptr<T>>>,
            UniversalPrinter,
        >(value, matcher, listener)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<BasicBlock> as MatchPrintAndExplain<Matcher<Ptr<BasicBlock>, BasicBlock>>: match_print_and_explain(value: Self, matcher: Ptr<Matcher<Ptr<BasicBlock>, BasicBlock>>, listener: Ptr<MatchResultListener>) -> bool = match_print_and_explain::<BasicBlock, Matcher<Ptr<BasicBlock>, BasicBlock>, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<NodeInputs> as MatchPrintAndExplain<Matcher<Ptr<NodeInputs>, NodeInputs>>: match_print_and_explain(value: Self, matcher: Ptr<Matcher<Ptr<NodeInputs>, NodeInputs>>, listener: Ptr<MatchResultListener>) -> bool = match_print_and_explain::<NodeInputs, Matcher<Ptr<NodeInputs>, NodeInputs>, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<NodeUses> as MatchPrintAndExplain<Matcher<Ptr<NodeUses>, NodeUses>>: match_print_and_explain(value: Self, matcher: Ptr<Matcher<Ptr<NodeUses>, NodeUses>>, listener: Ptr<MatchResultListener>) -> bool = match_print_and_explain::<NodeUses, Matcher<Ptr<NodeUses>, NodeUses>, UniversalPrinter>);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, const M: i32> MatchPrintAndExplain<Matcher<Ptr<BitMask<T, N, M>>, BitMask<T, N, M>>>
    for Ptr<BitMask<T, N, M>>
where
    BitMask<T, N, M>: End + Ne + TrailingZeros + Inc,
{
    #[inline(always)]
    unsafe fn match_print_and_explain(
        value: Self,
        matcher: Ptr<Matcher<Ptr<BitMask<T, N, M>>, BitMask<T, N, M>>>,
        listener: Ptr<MatchResultListener>,
    ) -> bool {
        match_print_and_explain::<BitMask<T, N, M>, Matcher<Ptr<BitMask<T, N, M>>, BitMask<T, N, M>>, UniversalPrinter>(
            value, matcher, listener,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Ptr<Status> as MatchPrintAndExplain<Matcher<Ptr<Status>, Status>>: match_print_and_explain(value: Self, matcher: Ptr<Matcher<Ptr<Status>, Status>>, listener: Ptr<MatchResultListener>) -> bool = match_print_and_explain::<Status, Matcher<Ptr<Status>, Status>, UniversalPrinter>);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<unique_ptr<Task, default_delete<Task>>> as MatchPrintAndExplain<MatcherTask>: match_print_and_explain(value: Self, matcher: Ptr<MatcherTask>, listener: Ptr<MatchResultListener>) -> bool = match_print_and_explain_task);
#[cfg(feature = "unittests")]
rt::forward!(Ptr<Ptr<Node>> as MatchPrintAndExplain<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>: match_print_and_explain(value: Self, matcher: Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>, listener: Ptr<MatchResultListener>) -> bool = match_print_and_explain_node);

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
        matcher_tuple: Ptr<TupleMatcher<Matcher<T>>>,
        value_tuple: Ptr<ValueTuple>,
    ) -> bool
    where
        Ptr<ValueTuple>: fast_hash::Get<T, T>,
    {
        TuplePrefix0::matches(matcher_tuple, value_tuple)
            && get_copy_matcher_tuple(matcher_tuple)
                .matches(<Ptr<ValueTuple> as fast_hash::Get<T, T>>::get(value_tuple))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn matches_matcher_tuple_2<T: Copy, U: Copy, V: Copy, W: Copy>(
        matcher_tuple: Ptr<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>>,
        value_tuple: Ptr<tuple<T, U, V>>,
    ) -> bool {
        TuplePrefix0::matches(matcher_tuple, value_tuple)
            && get_copy_0_tuple_2(matcher_tuple).matches(get_copy_0_tuple(value_tuple))
    }

    /// TuplePrefix<N>::ExplainMatchFailuresTo(matchers, values, os)
    /// describes failures in matching the first N fields of matchers
    /// against the first N fields of values.  If there is no failure,
    /// nothing will be streamed to os.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_failures_to_tuple<ValueTuple: Copy, T: Copy>(
        matchers: Ptr<TupleMatcher<Matcher<T>>>,
        values: Ptr<ValueTuple>,
        os: Ptr<ostream>,
    ) where
        Matcher<T>: rt::Destroy + NewCopy,
        Ptr<ValueTuple>: fast_hash::Get<T, T>,
    {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(Matcher<T>, matcher = <Matcher<T> as NewCopy>::new_copy(get_copy_matcher_tuple(matchers)));
        let value = <Ptr<ValueTuple> as fast_hash::Get<T, T>>::get(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(1 - 1), c": ".p());
            get_copy_matcher_tuple(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_3(value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_failures_to_unique_ptr<T: Copy>(
        matchers: Ptr<
            TupleMatcherMatcher<
                Matcher<unique_ptr<T, default_delete<T>>>,
                Matcher<Ptr<SourceLocation>, SourceLocation>,
            >,
        >,
        values: Ptr<TupleUniquePtr<unique_ptr<T, default_delete<T>>>>,
        os: Ptr<ostream>,
    ) where
        Matcher<unique_ptr<T, default_delete<T>>>:
            rt::Destroy + NewWithZone<Ptr<Matcher<unique_ptr<T, default_delete<T>>>>, false, (), (), (), false>,
        Ptr<unique_ptr<T, default_delete<T>>>: PrintSmartPointer,
    {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<unique_ptr<T, default_delete<T>>>,
            matcher = <Matcher<unique_ptr<T, default_delete<T>>> as NewWithZone<
                Ptr<Matcher<unique_ptr<T, default_delete<T>>>>,
                false,
                (),
                (),
                (),
                false,
            >>::new(get_copy_matcher_0(matchers))
        );
        let value = get_copy_source_location_0(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(1 - 1), c": ".p());
            get_copy_matcher_0(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_4(value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_failures_to<ValueTuple: Copy, T: Copy>(
        matchers: Ptr<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<T>>>,
        values: Ptr<ValueTuple>,
        os: Ptr<ostream>,
    ) where
        Ptr<ValueTuple>: Get<Ptr<Isolate>, 0, Ptr<Isolate>, T>,
    {
        // First, describes failures in the first N - 1 fields.
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(Matcher<Ptr<Isolate>>, matcher = <Matcher<Ptr<Isolate>>>::new_copy(get_copy_matcher_0(matchers)));
        let value = <Ptr<ValueTuple> as Get<Ptr<Isolate>, 0, Ptr<Isolate>, T>>::get(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(1 - 1), c": ".p());
            get_copy_matcher_0(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_ptr(*value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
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
        T2_2: Copy,
    >(
        matcher_tuple: Ptr<TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>>,
        value_tuple: Ptr<ValueTuple>,
    ) -> bool
    where
        W: Matches<
                Ptr<TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>>,
                Ptr<ValueTuple>,
                TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>,
                ValueTuple,
                Z,
                T2,
                T2_2,
                0,
                (),
                (),
            >,
        Ptr<TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>>: GetMatcher<X, Y, M>,
        Ptr<ValueTuple>: Get<Y, M, T, U>,
    {
        <W as Matches<
            Ptr<TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>>,
            Ptr<ValueTuple>,
            TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>,
            ValueTuple,
            Z,
            T2,
            T2_2,
            0,
            (),
            (),
        >>::matches(matcher_tuple, value_tuple)
            && <Ptr<TupleMatcherMatcher<Matcher<T>, Matcher<U, V>>> as GetMatcher<X, Y, M>>::get(matcher_tuple)
                .matches(<Ptr<ValueTuple> as Get<Y, M, T, U>>::get(value_tuple))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn matches_node<const M: usize, const K: usize>(
        matcher_tuple: Ptr<TupleNodeMatcherNode>,
        value_tuple: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>,
    ) -> bool
    where
        TuplePrefix<M>: Matches<
                Ptr<TupleNodeMatcherNode>,
                Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>,
                TupleNodeMatcherNode,
                tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>,
                (),
                (),
                (),
                0,
                (),
                (),
            >,
        Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>: GetBool<Ptr<Node>, M>,
    {
        <TuplePrefix<M> as Matches<
            Ptr<TupleNodeMatcherNode>,
            Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>,
            TupleNodeMatcherNode,
            tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>,
            (),
            (),
            (),
            0,
            (),
            (),
        >>::matches(matcher_tuple, value_tuple)
            && get_copy_2::<M, _, _, _, _, Matcher<Ptr<Node>>, K>(matcher_tuple).matches(<Ptr<
                tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>,
            > as GetBool<Ptr<Node>, M>>::get(
                value_tuple
            ))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_failures_to_node_tuple<const M: usize, const K: usize>(
        matchers: Ptr<TupleNodeMatcherNode>,
        values: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>,
        os: Ptr<ostream>,
    ) where
        TuplePrefix<M>:
            ExplainMatchFailuresTo<TupleNodeMatcherNode, tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>,
        Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>: GetBool<Ptr<Node>, M>,
    {
        // First, describes failures in the first N - 1 fields.
        <TuplePrefix<M> as ExplainMatchFailuresTo<
            TupleNodeMatcherNode,
            tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>,
        >>::explain_match_failures_to(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<Ptr<Node>>,
            matcher = <Matcher<Ptr<Node>>>::new_copy(get_copy_2::<M, _, _, _, _, Matcher<Ptr<Node>>, K>(matchers))
        );
        let value = <Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>> as GetBool<Ptr<Node>, M>>::get(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(N - 1), c": ".p());
            get_copy_2::<M, _, _, _, _, Matcher<Ptr<Node>>, K>(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print_ptr(*value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }
}

#[cfg(not(feature = "libv8.so"))]
impl TuplePrefix<2> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn matches<T: Copy, U: Copy, V: Copy, W: Copy>(
        matcher_tuple: Ptr<tuple<Matcher<T>, Matcher<U>, Matcher<V, W>>>,
        value_tuple: Ptr<tuple<T, U, V>>,
    ) -> bool {
        TuplePrefix::matches_matcher_tuple_2(matcher_tuple, value_tuple)
            && get_copy_1_tuple_2(matcher_tuple).matches(get_copy_1_tuple(value_tuple))
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn explain_match_failures_to<T: Copy>(
        matchers: Ptr<
            TupleMatcherMatcher<
                Matcher<unique_ptr<T, default_delete<T>>>,
                Matcher<Ptr<SourceLocation>, SourceLocation>,
            >,
        >,
        values: Ptr<TupleUniquePtr<unique_ptr<T, default_delete<T>>>>,
        os: Ptr<ostream>,
    ) where
        Matcher<unique_ptr<T, default_delete<T>>>:
            rt::Destroy + NewWithZone<Ptr<Matcher<unique_ptr<T, default_delete<T>>>>, false, (), (), (), false>,
        Ptr<unique_ptr<T, default_delete<T>>>: PrintSmartPointer,
    {
        // First, describes failures in the first N - 1 fields.
        TuplePrefix::explain_match_failures_to_unique_ptr(matchers, values, os);
        // Then describes the failure (if any) in the (N - 1)-th (0-based)
        // field.
        rt::scoped!(
            Matcher<Ptr<SourceLocation>, SourceLocation>,
            matcher = Matcher::<Ptr<SourceLocation>, SourceLocation>::new_copy(get_copy_matcher_1(matchers))
        );
        let value = get_copy_source_location_1(values);
        rt::object!(listener = StringMatchResultListener::construct());
        if !matcher.match_and_explain(value, listener.cast()) {
            print_str(print_str(os, c"  Expected arg #".p()).shl_usize(2 - 1), c": ".p());
            get_copy_matcher_1(matchers).describe_to(os);
            print_str(os, c"\n           Actual: ".p());
            // We remove the reference in type Value to prevent the
            // universal printer from printing the address of value, which
            // isn't interesting to the user most of the time.  The
            // matcher's MatchAndExplain() method handles the case when
            // the address is interesting.
            universal_print::<_, UniversalPrinter>(*value, os);
            {
                rt::object!(string, t = listener.str());
                print_if_not_empty(t, os);
            }
            print_str(os, c"\n".p());
        }
    }
}

pub trait Matches<T, U, MatcherTuple, ValueTuple, V, W, X, const N: usize, Y, Z>: Sized {
    unsafe fn matches(p1: T, p2: U) -> bool;
}

pub trait Get<T, const IP: usize, _Tp0, _Tp1>: Sized {
    unsafe fn get(__t: Self) -> Ptr<T>;
}

#[cfg(feature = "unittests")]
pub trait GetMatcher<T, U, const IP: usize>: Sized {
    unsafe fn get(__t: Self) -> Ptr<Matcher<T, U>>;
}

#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as Matches<Ptr<TupleMatcher<Matcher<EmbedderStackState>>>, Ptr<TupleEmbedderStackState>, TupleMatcher<Matcher<EmbedderStackState>>, TupleEmbedderStackState, (), (), (), 0, (), ()>: matches(matcher_tuple: Ptr<TupleMatcher<Matcher<EmbedderStackState>>>, value_tuple: Ptr<TupleEmbedderStackState>) -> bool = Self::matches::<TupleEmbedderStackState, EmbedderStackState>);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as Matches<Ptr<TupleMatcher<Matcher<GCConfig>>>, Ptr<TupleGCConfig>, TupleMatcher<Matcher<GCConfig>>, TupleGCConfig, (), (), (), 0, (), ()>: matches(matcher_tuple: Ptr<TupleMatcher<Matcher<GCConfig>>>, value_tuple: Ptr<TupleGCConfig>) -> bool = Self::matches::<TupleGCConfig, GCConfig>);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as Matches<Ptr<TupleMatcher<Matcher<usize>>>, Ptr<tuple_1_3>, TupleMatcher<Matcher<usize>>, tuple_1_3, (), (), (), 0, (), ()>: matches(matcher_tuple: Ptr<TupleMatcher<Matcher<usize>>>, value_tuple: Ptr<tuple_1_3>) -> bool = Self::matches::<tuple_1_3, usize>);

#[cfg(feature = "unittests")]
impl<T: Copy>
    Matches<
        Ptr<TupleMatcher<Matcher<Ptr<T>>>>,
        Ptr<tuple_1<Ptr<T>>>,
        TupleMatcher<Matcher<Ptr<T>>>,
        tuple_1<Ptr<T>>,
        (),
        (),
        (),
        0,
        (),
        (),
    > for TuplePrefix<1>
{
    #[inline(always)]
    unsafe fn matches(matcher_tuple: Ptr<TupleMatcher<Matcher<Ptr<T>>>>, value_tuple: Ptr<tuple_1<Ptr<T>>>) -> bool {
        TuplePrefix::<1>::matches::<tuple_1<Ptr<T>>, Ptr<T>>(matcher_tuple, value_tuple)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as Matches<Ptr<TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>>, Ptr<TupleFnFunctionRef>, TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>, TupleFnFunctionRef, (), (), (), 0, (), ()>: matches(matcher_tuple: Ptr<TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>>, value_tuple: Ptr<TupleFnFunctionRef>) -> bool = Self::matches::<TupleFnFunctionRef, FunctionRef<unsafe fn(usize) -> bool>>);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as Matches<Ptr<TupleMatcher<Matcher<f64>>>, Ptr<TupleF64>, TupleMatcher<Matcher<f64>>, TupleF64, (), (), (), 0, (), ()>: matches(matcher_tuple: Ptr<TupleMatcher<Matcher<f64>>>, value_tuple: Ptr<TupleF64>) -> bool = Self::matches_1_f64);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize, U: Copy, V: Copy, W: Copy, const M: usize, X: Copy, Y: Copy>
    Matches<
        Ptr<
            TupleMatcherMatcher<
                Matcher<unique_ptr<T, default_delete<T>>>,
                Matcher<Ptr<SourceLocation>, SourceLocation>,
            >,
        >,
        Ptr<TupleUniquePtr<unique_ptr<T, default_delete<T>>>>,
        TupleMatcherMatcher<Matcher<unique_ptr<T, default_delete<T>>>, Matcher<Ptr<SourceLocation>, SourceLocation>>,
        TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
        U,
        V,
        W,
        M,
        X,
        Y,
    > for TuplePrefix<N>
where
    U: Matches<
            Ptr<
                TupleMatcherMatcher<
                    Matcher<unique_ptr<T, default_delete<T>>>,
                    Matcher<Ptr<SourceLocation>, SourceLocation>,
                >,
            >,
            Ptr<TupleUniquePtr<unique_ptr<T, default_delete<T>>>>,
            TupleMatcherMatcher<
                Matcher<unique_ptr<T, default_delete<T>>>,
                Matcher<Ptr<SourceLocation>, SourceLocation>,
            >,
            TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
            X,
            Y,
            Y,
            0,
            (),
            (),
        >,
    Ptr<TupleMatcherMatcher<Matcher<unique_ptr<T, default_delete<T>>>, Matcher<Ptr<SourceLocation>, SourceLocation>>>:
        GetMatcher<V, W, M>,
    Ptr<TupleUniquePtr<unique_ptr<T, default_delete<T>>>>:
        Get<W, M, unique_ptr<T, default_delete<T>>, Ptr<SourceLocation>>,
{
    #[inline(always)]
    unsafe fn matches(
        matcher_tuple: Ptr<
            TupleMatcherMatcher<
                Matcher<unique_ptr<T, default_delete<T>>>,
                Matcher<Ptr<SourceLocation>, SourceLocation>,
            >,
        >,
        value_tuple: Ptr<TupleUniquePtr<unique_ptr<T, default_delete<T>>>>,
    ) -> bool {
        TuplePrefix::<N>::matches_matcher_tuple::<
            TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
            unique_ptr<T, default_delete<T>>,
            Ptr<SourceLocation>,
            SourceLocation,
            U,
            V,
            W,
            M,
            X,
            Y,
            Y,
        >(matcher_tuple, value_tuple)
    }
}

#[cfg(feature = "unittests")]
impl<const N: usize, T: Copy, U: Copy, const M: usize, V: Copy, W: Copy>
    Matches<
        Ptr<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<u32>>>,
        Ptr<TupleIsolateU32>,
        TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<u32>>,
        TupleIsolateU32,
        T,
        U,
        V,
        M,
        W,
        (),
    > for TuplePrefix<N>
where
    T: Matches<
            Ptr<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<u32>>>,
            Ptr<TupleIsolateU32>,
            TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<u32>>,
            TupleIsolateU32,
            V,
            W,
            (),
            0,
            (),
            (),
        >,
    Ptr<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<u32>>>: GetMatcher<U, U, M>,
    Ptr<TupleIsolateU32>: Get<U, M, Ptr<Isolate>, u32>,
{
    #[inline(always)]
    unsafe fn matches(
        matcher_tuple: Ptr<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<u32>>>,
        value_tuple: Ptr<TupleIsolateU32>,
    ) -> bool {
        TuplePrefix::<N>::matches_matcher_tuple::<TupleIsolateU32, Ptr<Isolate>, u32, u32, T, U, U, M, V, W, ()>(
            matcher_tuple,
            value_tuple,
        )
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: usize, U: Copy, V: Copy, const M: usize, W: Copy, X: Copy>
    Matches<
        Ptr<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<Local<T>>>>,
        Ptr<TupleIsolateLocal<Local<T>>>,
        TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<Local<T>>>,
        TupleIsolateLocal<Local<T>>,
        U,
        V,
        W,
        M,
        X,
        (),
    > for TuplePrefix<N>
where
    U: Matches<
            Ptr<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<Local<T>>>>,
            Ptr<TupleIsolateLocal<Local<T>>>,
            TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<Local<T>>>,
            TupleIsolateLocal<Local<T>>,
            W,
            X,
            (),
            0,
            (),
            (),
        >,
    Ptr<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<Local<T>>>>: GetMatcher<V, V, M>,
    Ptr<TupleIsolateLocal<Local<T>>>: Get<V, M, Ptr<Isolate>, Local<T>>,
{
    #[inline(always)]
    unsafe fn matches(
        matcher_tuple: Ptr<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<Local<T>>>>,
        value_tuple: Ptr<TupleIsolateLocal<Local<T>>>,
    ) -> bool {
        TuplePrefix::<N>::matches_matcher_tuple::<
            TupleIsolateLocal<Local<T>>,
            Ptr<Isolate>,
            Local<T>,
            Local<T>,
            U,
            V,
            V,
            M,
            W,
            X,
            (),
        >(matcher_tuple, value_tuple)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<2> as Matches<Ptr<TupleNodeMatcherNode>, Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>, TupleNodeMatcherNode, tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, (), (), (), 0, (), ()>: matches(matcher_tuple: Ptr<TupleNodeMatcherNode>, value_tuple: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>) -> bool = Self::matches_2);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<2> as Matches<Ptr<TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>>, Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>, TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>, tuple_2<Ptr<Node>, Ptr<Node>>, (), (), (), 0, (), ()>: matches(matcher_tuple: Ptr<TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>>, value_tuple: Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>) -> bool = Self::matches_2_2);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<3> as Matches<Ptr<TupleTaskMatcherF64>, Ptr<TupleTask>, TupleTaskMatcherF64, TupleTask, (), (), (), 0, (), ()>: matches(matcher_tuple: Ptr<TupleTaskMatcherF64>, value_tuple: Ptr<TupleTask>) -> bool = Self::matches);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<3> as Matches<Ptr<TupleNodeMatcherU32>, Ptr<tuple<Ptr<Node>, Ptr<Node>, u32>>, TupleNodeMatcherU32, tuple<Ptr<Node>, Ptr<Node>, u32>, (), (), (), 0, (), ()>: matches(matcher_tuple: Ptr<TupleNodeMatcherU32>, value_tuple: Ptr<tuple<Ptr<Node>, Ptr<Node>, u32>>) -> bool = Self::matches_3);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<3> as Matches<Ptr<TupleNodeMatcherNode>, Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>, TupleNodeMatcherNode, tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, (), (), (), 0, (), ()>: matches(matcher_tuple: Ptr<TupleNodeMatcherNode>, value_tuple: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>) -> bool = Self::matches_node::<2, 48>);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<4> as Matches<Ptr<TupleNodeMatcherNode>, Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>, TupleNodeMatcherNode, tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>, (), (), (), 0, (), ()>: matches(matcher_tuple: Ptr<TupleNodeMatcherNode>, value_tuple: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>) -> bool = Self::matches_node::<3, 72>);

pub trait ExplainMatchFailuresTo<MatcherTuple, ValueTuple>: Sized {
    unsafe fn explain_match_failures_to(matchers: Ptr<MatcherTuple>, values: Ptr<ValueTuple>, os: Ptr<ostream>);
}

pub trait NewCopy: Sized {
    unsafe fn new_copy(other: Ptr<Self>) -> Self;
}

#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as ExplainMatchFailuresTo<TupleMatcher<Matcher<EmbedderStackState>>, TupleEmbedderStackState>: explain_match_failures_to(matchers: Ptr<TupleMatcher<Matcher<EmbedderStackState>>>, values: Ptr<TupleEmbedderStackState>, os: Ptr<ostream>) = Self::explain_match_failures_to_tuple::<TupleEmbedderStackState, EmbedderStackState>);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as ExplainMatchFailuresTo<TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>, TupleFnFunctionRef>: explain_match_failures_to(matchers: Ptr<TupleMatcher<Matcher<FunctionRef<unsafe fn(usize) -> bool>>>>, values: Ptr<TupleFnFunctionRef>, os: Ptr<ostream>) = Self::explain_match_failures_to_tuple::<TupleFnFunctionRef, FunctionRef<unsafe fn(usize) -> bool>>);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as ExplainMatchFailuresTo<TupleMatcher<Matcher<GCConfig>>, TupleGCConfig>: explain_match_failures_to(matchers: Ptr<TupleMatcher<Matcher<GCConfig>>>, values: Ptr<TupleGCConfig>, os: Ptr<ostream>) = Self::explain_match_failures_to_gc_config);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as ExplainMatchFailuresTo<TupleMatcher<Matcher<f64>>, TupleF64>: explain_match_failures_to(matchers: Ptr<TupleMatcher<Matcher<f64>>>, values: Ptr<TupleF64>, os: Ptr<ostream>) = Self::explain_match_failures_to_f64);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as ExplainMatchFailuresTo<TupleMatcher<Matcher<usize>>, tuple_1_3>: explain_match_failures_to(matchers: Ptr<TupleMatcher<Matcher<usize>>>, values: Ptr<tuple_1_3>, os: Ptr<ostream>) = Self::explain_match_failures_to_usize);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as ExplainMatchFailuresTo<TupleMatcher<Matcher<Ptr<Isolate>>>, tuple_1<Ptr<Isolate>>>: explain_match_failures_to(matchers: Ptr<TupleMatcher<Matcher<Ptr<Isolate>>>>, values: Ptr<tuple_1<Ptr<Isolate>>>, os: Ptr<ostream>) = Self::explain_match_failures_to_isolate_1);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<1> as ExplainMatchFailuresTo<TupleMatcher<Matcher<Ptr<Node>>>, tuple_1<Ptr<Node>>>: explain_match_failures_to(matchers: Ptr<TupleMatcher<Matcher<Ptr<Node>>>>, values: Ptr<tuple_1<Ptr<Node>>>, os: Ptr<ostream>) = Self::explain_match_failures_to_node_matcher_1_4);

#[cfg(feature = "unittests")]
impl<T: Copy>
    ExplainMatchFailuresTo<
        TupleMatcherMatcher<Matcher<unique_ptr<T, default_delete<T>>>, Matcher<Ptr<SourceLocation>, SourceLocation>>,
        TupleUniquePtr<unique_ptr<T, default_delete<T>>>,
    > for TuplePrefix<2>
where
    Matcher<unique_ptr<T, default_delete<T>>>:
        rt::Destroy + NewWithZone<Ptr<Matcher<unique_ptr<T, default_delete<T>>>>, false, (), (), (), false>,
    Ptr<unique_ptr<T, default_delete<T>>>: PrintSmartPointer,
{
    #[inline(always)]
    unsafe fn explain_match_failures_to(
        matchers: Ptr<
            TupleMatcherMatcher<
                Matcher<unique_ptr<T, default_delete<T>>>,
                Matcher<Ptr<SourceLocation>, SourceLocation>,
            >,
        >,
        values: Ptr<TupleUniquePtr<unique_ptr<T, default_delete<T>>>>,
        os: Ptr<ostream>,
    ) {
        TuplePrefix::<2>::explain_match_failures_to::<T>(matchers, values, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<2> as ExplainMatchFailuresTo<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<u32>>, TupleIsolateU32>: explain_match_failures_to(matchers: Ptr<TupleMatcherMatcher<Matcher<Ptr<Isolate>>, Matcher<u32>>>, values: Ptr<TupleIsolateU32>, os: Ptr<ostream>) = Self::explain_match_failures_to_isolate_2);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<2> as ExplainMatchFailuresTo<TupleIsolateMatcherObject, TupleIsolateLocal<Local<v8_object::Object>>>: explain_match_failures_to(matchers: Ptr<TupleIsolateMatcherObject>, values: Ptr<TupleIsolateLocal<Local<v8_object::Object>>>, os: Ptr<ostream>) = Self::explain_match_failures_to_isolate_2_2);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<2> as ExplainMatchFailuresTo<TupleIsolateMatcherSharedArrayBuffer, TupleIsolateLocal<Local<SharedArrayBuffer>>>: explain_match_failures_to(matchers: Ptr<TupleIsolateMatcherSharedArrayBuffer>, values: Ptr<TupleIsolateLocal<Local<SharedArrayBuffer>>>, os: Ptr<ostream>) = Self::explain_match_failures_to_isolate_2_3);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<2> as ExplainMatchFailuresTo<TupleNodeMatcherNode, tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>: explain_match_failures_to(matchers: Ptr<TupleNodeMatcherNode>, values: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>, os: Ptr<ostream>) = Self::explain_match_failures_to_node_matcher_2_2);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<2> as ExplainMatchFailuresTo<TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>, tuple_2<Ptr<Node>, Ptr<Node>>>: explain_match_failures_to(matchers: Ptr<TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>>, values: Ptr<tuple_2<Ptr<Node>, Ptr<Node>>>, os: Ptr<ostream>) = Self::explain_match_failures_to_node_matcher_2_3);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<3> as ExplainMatchFailuresTo<TupleTaskMatcherF64, TupleTask>: explain_match_failures_to(matchers: Ptr<TupleTaskMatcherF64>, values: Ptr<TupleTask>, os: Ptr<ostream>) = Self::explain_match_failures_to);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<3> as ExplainMatchFailuresTo<TupleNodeMatcherU32, tuple<Ptr<Node>, Ptr<Node>, u32>>: explain_match_failures_to(matchers: Ptr<TupleNodeMatcherU32>, values: Ptr<tuple<Ptr<Node>, Ptr<Node>, u32>>, os: Ptr<ostream>) = Self::explain_match_failures_to_node_matcher_3);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<3> as ExplainMatchFailuresTo<TupleNodeMatcherNode, tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>: explain_match_failures_to(matchers: Ptr<TupleNodeMatcherNode>, values: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>, os: Ptr<ostream>) = Self::explain_match_failures_to_node_tuple::<2, 48>);
#[cfg(feature = "unittests")]
rt::forward!(TuplePrefix<4> as ExplainMatchFailuresTo<TupleNodeMatcherNode, tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>: explain_match_failures_to(matchers: Ptr<TupleNodeMatcherNode>, values: Ptr<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>, os: Ptr<ostream>) = Self::explain_match_failures_to_node_tuple::<3, 72>);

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

impl<T: Copy, U: Copy, V: Copy, W: Copy> Matches<T, U, V, W, (), (), (), 0, (), ()> for TuplePrefix0 {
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
>(
    matcher_tuple: T,
    value_tuple: U,
) -> bool
where
    V: Matches<T, U, MatcherTuple, ValueTuple, W, X, Y, N, Z, T2>,
{
    // Makes sure that matcher_tuple and value_tuple have the same
    // number of fields.
    <V as Matches<T, U, MatcherTuple, ValueTuple, W, X, Y, N, Z, T2>>::matches(matcher_tuple, value_tuple)
}

/// Describes failures in matching matchers against values.  If there
/// is no failure, nothing will be streamed to os.
pub unsafe fn explain_match_failure_tuple_to<MatcherTuple: Copy, ValueTuple: Copy, const N: usize>(
    matchers: Ptr<MatcherTuple>,
    values: Ptr<ValueTuple>,
    os: Ptr<ostream>,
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
    pub _of: PhantomData<(Tuple, Func, OutIter)>,
}

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperString = TransformTupleValuesHelper<
    tuple_1<Ptr<i8>>,
    CastAndAppendTransform<Ptr<string>>,
    back_insert_iterator<vector<MatcherString, allocator<MatcherString>>>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperI32Vector = TransformTupleValuesHelper<
    TupleI32I32I32,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperU8Matcher =
    TransformTupleValuesHelper<TupleI32I32I32, CastAndAppendTransform<Ptr<u8>>, back_insert_iterator<VectorU8Matcher>>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperI32Allocator = TransformTupleValuesHelper<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperU32 = TransformTupleValuesHelper<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<Ptr<u32>>,
    back_insert_iterator<VectorU32Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperI32 = TransformTupleValuesHelper<
    tuple<i32, i32, i32>,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperU8 = TransformTupleValuesHelper<
    tuple<i32, i32, i32>,
    CastAndAppendTransform<Ptr<u8>>,
    back_insert_iterator<VectorU8Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperI32Matcher =
    TransformTupleValuesHelper<TupleI32I32, CastAndAppendTransform<Ptr<i32>>, back_insert_iterator<VectorI32Matcher>>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperI32Matcher_2 =
    TransformTupleValuesHelper<tuple_1_2, CastAndAppendTransform<Ptr<i32>>, back_insert_iterator<VectorI32Matcher>>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperNodePtrPtrrtcvoid = TransformTupleValuesHelper<
    tuple_1<Ptr<rt::c_void>>,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperBasicBlockMatcher = TransformTupleValuesHelper<
    tuple_2<Ptr<BasicBlock>, Ptr<BasicBlock>>,
    CastAndAppendTransform<Ptr<Ptr<BasicBlock>>>,
    back_insert_iterator<VectorBasicBlock>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperBasicBlock = TransformTupleValuesHelper<
    tuple_1<Ptr<BasicBlock>>,
    CastAndAppendTransform<Ptr<Ptr<BasicBlock>>>,
    back_insert_iterator<VectorBasicBlock>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperNodeVector = TransformTupleValuesHelper<
    TupleNodeNode,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperNodeMatcher = TransformTupleValuesHelper<
    TupleNode,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperNodeAllocator = TransformTupleValuesHelper<
    tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperNodePtrNode = TransformTupleValuesHelper<
    tuple<Ptr<Node>, Ptr<Node>, Ptr<Node>>,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperNodeMatcherMatcher = TransformTupleValuesHelper<
    tuple_2<Ptr<Node>, Ptr<Node>>,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperNodePtrNodeMatcher = TransformTupleValuesHelper<
    tuple_1<Ptr<Node>>,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TransformTupleValuesHelperIterateOverTuple<Tuple, Func, OutIter, const REMAINING_SIZE: usize> {
    pub _empty: u8,
    pub _of: PhantomData<(Tuple, Func, OutIter)>,
}

#[cfg(not(feature = "libv8.so"))]
impl<Tuple: Copy, T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        Tuple,
        CastAndAppendTransform<Ptr<T>>,
        back_insert_iterator<vector<U, allocator<U>>>,
        1,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_tuple<V: Copy>(
        self,
        f: CastAndAppendTransform<Ptr<T>>,
        t: Ptr<Tuple>,
        out: back_insert_iterator<vector<U, allocator<U>>>,
    ) -> back_insert_iterator<vector<U, allocator<U>>>
    where
        __split_buffer<U>: rt::Destroy,
        U: rt::Destroy,
        Ptr<Tuple>: fast_hash::Get<V, V>,
        Ptr<U>: ConstructAtChunkSourceChunk<Ptr<U>, U, 0, 0, false> + DestroyAt<()>,
        MatcherCastImpl<Ptr<T>, V>: CastImpl<U, V, true, (), (), 0>,
    {
        {
            rt::object!(U, t_2 = f.call::<V, U, V>(*<Ptr<Tuple> as fast_hash::Get<V, V>>::get(t)));
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple0<
                Tuple,
                CastAndAppendTransform<Ptr<T>>,
                back_insert_iterator<vector<U, allocator<U>>>,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_6<T, T, T, T, T, T>,
        CastAndAppendTransform<Ptr<U>>,
        back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
        1,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<Ptr<U>>,
        t: Ptr<tuple_6<T, T, T, T, T, T>>,
        out: back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>
    where
        __split_buffer<Matcher<Ptr<U>, U>>: rt::Destroy,
        Matcher<Ptr<U>, U>: rt::Destroy,
        Ptr<Matcher<Ptr<U>, U>>: ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<U>, U>>, Matcher<Ptr<U>, U>, 0, 0, false>,
        MatcherCastImpl<Ptr<U>, T>: CastImpl<Matcher<Ptr<U>, U>, T, true, (), (), 0>,
    {
        {
            rt::object!(Matcher<Ptr<U>, U>, t_2 = f.call::<T, Matcher<Ptr<U>, U>, T>(*get_copy_5(t)));
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple0<
                tuple_6<T, T, T, T, T, T>,
                CastAndAppendTransform<Ptr<U>>,
                back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_6<T, T, T, T, T, T>,
        CastAndAppendTransform<Ptr<U>>,
        back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
        2,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<Ptr<U>>,
        t: Ptr<tuple_6<T, T, T, T, T, T>>,
        out: back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>
    where
        __split_buffer<Matcher<Ptr<U>, U>>: rt::Destroy,
        Matcher<Ptr<U>, U>: rt::Destroy,
        Ptr<Matcher<Ptr<U>, U>>: ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<U>, U>>, Matcher<Ptr<U>, U>, 0, 0, false>,
        MatcherCastImpl<Ptr<U>, T>: CastImpl<Matcher<Ptr<U>, U>, T, true, (), (), 0>,
    {
        {
            rt::object!(Matcher<Ptr<U>, U>, t_2 = f.call::<T, Matcher<Ptr<U>, U>, T>(*get_copy_4_2(t)));
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_6<T, T, T, T, T, T>,
                CastAndAppendTransform<Ptr<U>>,
                back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
                1,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_6<T, T, T, T, T, T>,
        CastAndAppendTransform<Ptr<U>>,
        back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
        3,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<Ptr<U>>,
        t: Ptr<tuple_6<T, T, T, T, T, T>>,
        out: back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>
    where
        __split_buffer<Matcher<Ptr<U>, U>>: rt::Destroy,
        Matcher<Ptr<U>, U>: rt::Destroy,
        Ptr<Matcher<Ptr<U>, U>>: ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<U>, U>>, Matcher<Ptr<U>, U>, 0, 0, false>,
        MatcherCastImpl<Ptr<U>, T>: CastImpl<Matcher<Ptr<U>, U>, T, true, (), (), 0>,
    {
        {
            rt::object!(Matcher<Ptr<U>, U>, t_2 = f.call::<T, Matcher<Ptr<U>, U>, T>(*get_copy_3_4(t)));
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_6<T, T, T, T, T, T>,
                CastAndAppendTransform<Ptr<U>>,
                back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
                2,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_6<T, T, T, T, T, T>,
        CastAndAppendTransform<Ptr<U>>,
        back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
        4,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<Ptr<U>>,
        t: Ptr<tuple_6<T, T, T, T, T, T>>,
        out: back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>
    where
        __split_buffer<Matcher<Ptr<U>, U>>: rt::Destroy,
        Matcher<Ptr<U>, U>: rt::Destroy,
        Ptr<Matcher<Ptr<U>, U>>: ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<U>, U>>, Matcher<Ptr<U>, U>, 0, 0, false>,
        MatcherCastImpl<Ptr<U>, T>: CastImpl<Matcher<Ptr<U>, U>, T, true, (), (), 0>,
    {
        {
            rt::object!(Matcher<Ptr<U>, U>, t_2 = f.call::<T, Matcher<Ptr<U>, U>, T>(*get_copy_2_6(t)));
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_6<T, T, T, T, T, T>,
                CastAndAppendTransform<Ptr<U>>,
                back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
                3,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_6<T, T, T, T, T, T>,
        CastAndAppendTransform<Ptr<U>>,
        back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
        5,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<Ptr<U>>,
        t: Ptr<tuple_6<T, T, T, T, T, T>>,
        out: back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>
    where
        __split_buffer<Matcher<Ptr<U>, U>>: rt::Destroy,
        Matcher<Ptr<U>, U>: rt::Destroy,
        Ptr<Matcher<Ptr<U>, U>>: ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<U>, U>>, Matcher<Ptr<U>, U>, 0, 0, false>,
        MatcherCastImpl<Ptr<U>, T>: CastImpl<Matcher<Ptr<U>, U>, T, true, (), (), 0>,
    {
        {
            rt::object!(Matcher<Ptr<U>, U>, t_2 = f.call::<T, Matcher<Ptr<U>, U>, T>(*get_copy_1_5(t)));
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_6<T, T, T, T, T, T>,
                CastAndAppendTransform<Ptr<U>>,
                back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
                4,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_6<T, T, T, T, T, T>,
        CastAndAppendTransform<Ptr<U>>,
        back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
        6,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<Ptr<U>>,
        t: Ptr<tuple_6<T, T, T, T, T, T>>,
        out: back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>
    where
        __split_buffer<Matcher<Ptr<U>, U>>: rt::Destroy,
        Matcher<Ptr<U>, U>: rt::Destroy,
        Ptr<Matcher<Ptr<U>, U>>: ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<U>, U>>, Matcher<Ptr<U>, U>, 0, 0, false>,
        MatcherCastImpl<Ptr<U>, T>: CastImpl<Matcher<Ptr<U>, U>, T, true, (), (), 0>,
    {
        {
            rt::object!(Matcher<Ptr<U>, U>, t_2 = f.call::<T, Matcher<Ptr<U>, U>, T>(*get_copy_0_5(t)));
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_6<T, T, T, T, T, T>,
                CastAndAppendTransform<Ptr<U>>,
                back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
                5,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_4<T, T, T, T>,
        CastAndAppendTransform<Ptr<U>>,
        back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
        1,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<Ptr<U>>,
        t: Ptr<tuple_4<T, T, T, T>>,
        out: back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>
    where
        __split_buffer<Matcher<Ptr<U>, U>>: rt::Destroy,
        Matcher<Ptr<U>, U>: rt::Destroy,
        Ptr<Matcher<Ptr<U>, U>>: ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<U>, U>>, Matcher<Ptr<U>, U>, 0, 0, false>,
        MatcherCastImpl<Ptr<U>, T>: CastImpl<Matcher<Ptr<U>, U>, T, true, (), (), 0>,
    {
        {
            rt::object!(Matcher<Ptr<U>, U>, t_2 = f.call::<T, Matcher<Ptr<U>, U>, T>(*get_copy_3_2(t)));
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple0<
                tuple_4<T, T, T, T>,
                CastAndAppendTransform<Ptr<U>>,
                back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_4<T, T, T, T>,
        CastAndAppendTransform<Ptr<U>>,
        back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
        2,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<Ptr<U>>,
        t: Ptr<tuple_4<T, T, T, T>>,
        out: back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>
    where
        __split_buffer<Matcher<Ptr<U>, U>>: rt::Destroy,
        Matcher<Ptr<U>, U>: rt::Destroy,
        Ptr<Matcher<Ptr<U>, U>>: ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<U>, U>>, Matcher<Ptr<U>, U>, 0, 0, false>,
        MatcherCastImpl<Ptr<U>, T>: CastImpl<Matcher<Ptr<U>, U>, T, true, (), (), 0>,
    {
        {
            rt::object!(Matcher<Ptr<U>, U>, t_2 = f.call::<T, Matcher<Ptr<U>, U>, T>(*get_copy_2_tuple(t)));
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_4<T, T, T, T>,
                CastAndAppendTransform<Ptr<U>>,
                back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
                1,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_4<T, T, T, T>,
        CastAndAppendTransform<Ptr<U>>,
        back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
        3,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<Ptr<U>>,
        t: Ptr<tuple_4<T, T, T, T>>,
        out: back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>
    where
        __split_buffer<Matcher<Ptr<U>, U>>: rt::Destroy,
        Matcher<Ptr<U>, U>: rt::Destroy,
        Ptr<Matcher<Ptr<U>, U>>: ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<U>, U>>, Matcher<Ptr<U>, U>, 0, 0, false>,
        MatcherCastImpl<Ptr<U>, T>: CastImpl<Matcher<Ptr<U>, U>, T, true, (), (), 0>,
    {
        {
            rt::object!(Matcher<Ptr<U>, U>, t_2 = f.call::<T, Matcher<Ptr<U>, U>, T>(*get_copy_1_2(t)));
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_4<T, T, T, T>,
                CastAndAppendTransform<Ptr<U>>,
                back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
                2,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_4<T, T, T, T>,
        CastAndAppendTransform<Ptr<U>>,
        back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
        4,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<Ptr<U>>,
        t: Ptr<tuple_4<T, T, T, T>>,
        out: back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>
    where
        __split_buffer<Matcher<Ptr<U>, U>>: rt::Destroy,
        Matcher<Ptr<U>, U>: rt::Destroy,
        Ptr<Matcher<Ptr<U>, U>>: ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<U>, U>>, Matcher<Ptr<U>, U>, 0, 0, false>,
        MatcherCastImpl<Ptr<U>, T>: CastImpl<Matcher<Ptr<U>, U>, T, true, (), (), 0>,
    {
        {
            rt::object!(Matcher<Ptr<U>, U>, t_2 = f.call::<T, Matcher<Ptr<U>, U>, T>(*get_copy_0_2(t)));
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_4<T, T, T, T>,
                CastAndAppendTransform<Ptr<U>>,
                back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
                3,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple<T, T, T>,
        CastAndAppendTransform<Ptr<U>>,
        back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
        1,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<Ptr<U>>,
        t: Ptr<tuple<T, T, T>>,
        out: back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>
    where
        __split_buffer<Matcher<Ptr<U>, U>>: rt::Destroy,
        Matcher<Ptr<U>, U>: rt::Destroy,
        Ptr<Matcher<Ptr<U>, U>>: ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<U>, U>>, Matcher<Ptr<U>, U>, 0, 0, false>,
        MatcherCastImpl<Ptr<U>, T>: CastImpl<Matcher<Ptr<U>, U>, T, true, (), (), 0>,
    {
        {
            rt::object!(Matcher<Ptr<U>, U>, t_2 = f.call::<T, Matcher<Ptr<U>, U>, T>(*get_copy_2_2(t)));
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple0<
                tuple<T, T, T>,
                CastAndAppendTransform<Ptr<U>>,
                back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple<T, T, T>,
        CastAndAppendTransform<Ptr<U>>,
        back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
        2,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<Ptr<U>>,
        t: Ptr<tuple<T, T, T>>,
        out: back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>
    where
        __split_buffer<Matcher<Ptr<U>, U>>: rt::Destroy,
        Matcher<Ptr<U>, U>: rt::Destroy,
        Ptr<Matcher<Ptr<U>, U>>: ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<U>, U>>, Matcher<Ptr<U>, U>, 0, 0, false>,
        MatcherCastImpl<Ptr<U>, T>: CastImpl<Matcher<Ptr<U>, U>, T, true, (), (), 0>,
    {
        {
            rt::object!(Matcher<Ptr<U>, U>, t_2 = f.call::<T, Matcher<Ptr<U>, U>, T>(*get_copy_1_tuple(t)));
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple<T, T, T>,
                CastAndAppendTransform<Ptr<U>>,
                back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
                1,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple<T, T, T>,
        CastAndAppendTransform<Ptr<U>>,
        back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
        3,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<Ptr<U>>,
        t: Ptr<tuple<T, T, T>>,
        out: back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>
    where
        __split_buffer<Matcher<Ptr<U>, U>>: rt::Destroy,
        Matcher<Ptr<U>, U>: rt::Destroy,
        Ptr<Matcher<Ptr<U>, U>>: ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<U>, U>>, Matcher<Ptr<U>, U>, 0, 0, false>,
        MatcherCastImpl<Ptr<U>, T>: CastImpl<Matcher<Ptr<U>, U>, T, true, (), (), 0>,
    {
        {
            rt::object!(Matcher<Ptr<U>, U>, t_2 = f.call::<T, Matcher<Ptr<U>, U>, T>(*get_copy_0_tuple(t)));
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple<T, T, T>,
                CastAndAppendTransform<Ptr<U>>,
                back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
                2,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_2<Ptr<T>, Ptr<T>>,
        CastAndAppendTransform<Ptr<Ptr<T>>>,
        back_insert_iterator<vector<Matcher<Ptr<Ptr<T>>, Ptr<T>>, allocator<Matcher<Ptr<Ptr<T>>, Ptr<T>>>>>,
        1,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<Ptr<Ptr<T>>>,
        t: Ptr<tuple_2<Ptr<T>, Ptr<T>>>,
        out: back_insert_iterator<vector<Matcher<Ptr<Ptr<T>>, Ptr<T>>, allocator<Matcher<Ptr<Ptr<T>>, Ptr<T>>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<Ptr<T>>, Ptr<T>>, allocator<Matcher<Ptr<Ptr<T>>, Ptr<T>>>>>
    where
        __split_buffer<Matcher<Ptr<Ptr<T>>, Ptr<T>>>: rt::Destroy,
        Matcher<Ptr<Ptr<T>>, Ptr<T>>: rt::Destroy,
        Ptr<Matcher<Ptr<Ptr<T>>, Ptr<T>>>:
            ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<Ptr<T>>, Ptr<T>>>, Matcher<Ptr<Ptr<T>>, Ptr<T>>, 0, 0, false>,
        MatcherCastImpl<Ptr<Ptr<T>>, Ptr<T>>: CastImpl<Matcher<Ptr<Ptr<T>>, Ptr<T>>, Ptr<T>, true, (), (), 0>,
    {
        {
            rt::object!(
                Matcher<Ptr<Ptr<T>>, Ptr<T>>,
                t_2 = f.call::<Ptr<T>, Matcher<Ptr<Ptr<T>>, Ptr<T>>, Ptr<T>>(*get_copy_ptr_1(t))
            );
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple0<
                tuple_2<Ptr<T>, Ptr<T>>,
                CastAndAppendTransform<Ptr<Ptr<T>>>,
                back_insert_iterator<vector<Matcher<Ptr<Ptr<T>>, Ptr<T>>, allocator<Matcher<Ptr<Ptr<T>>, Ptr<T>>>>>,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy>
    TransformTupleValuesHelperIterateOverTuple<
        tuple_2<Ptr<T>, Ptr<T>>,
        CastAndAppendTransform<Ptr<Ptr<T>>>,
        back_insert_iterator<vector<Matcher<Ptr<Ptr<T>>, Ptr<T>>, allocator<Matcher<Ptr<Ptr<T>>, Ptr<T>>>>>,
        2,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(
        self,
        f: CastAndAppendTransform<Ptr<Ptr<T>>>,
        t: Ptr<tuple_2<Ptr<T>, Ptr<T>>>,
        out: back_insert_iterator<vector<Matcher<Ptr<Ptr<T>>, Ptr<T>>, allocator<Matcher<Ptr<Ptr<T>>, Ptr<T>>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<Ptr<T>>, Ptr<T>>, allocator<Matcher<Ptr<Ptr<T>>, Ptr<T>>>>>
    where
        __split_buffer<Matcher<Ptr<Ptr<T>>, Ptr<T>>>: rt::Destroy,
        Matcher<Ptr<Ptr<T>>, Ptr<T>>: rt::Destroy,
        Ptr<Matcher<Ptr<Ptr<T>>, Ptr<T>>>:
            ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<Ptr<T>>, Ptr<T>>>, Matcher<Ptr<Ptr<T>>, Ptr<T>>, 0, 0, false>,
        MatcherCastImpl<Ptr<Ptr<T>>, Ptr<T>>: CastImpl<Matcher<Ptr<Ptr<T>>, Ptr<T>>, Ptr<T>, true, (), (), 0>,
    {
        {
            rt::object!(
                Matcher<Ptr<Ptr<T>>, Ptr<T>>,
                t_2 = f.call::<Ptr<T>, Matcher<Ptr<Ptr<T>>, Ptr<T>>, Ptr<T>>(*get_copy_ptr_0(t))
            );
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_2<Ptr<T>, Ptr<T>>,
                CastAndAppendTransform<Ptr<Ptr<T>>>,
                back_insert_iterator<vector<Matcher<Ptr<Ptr<T>>, Ptr<T>>, allocator<Matcher<Ptr<Ptr<T>>, Ptr<T>>>>>,
                1,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(feature = "unittests")]
impl<const REMAINING_SIZE: usize>
    TransformTupleValuesHelperIterateOverTuple<
        TupleNode,
        CastAndAppendTransform<Ptr<Ptr<Node>>>,
        back_insert_iterator<VectorNodeMatcher_2>,
        REMAINING_SIZE,
    >
{
    #[inline]
    pub unsafe fn call<const N: usize, const M: usize>(
        self,
        f: CastAndAppendTransform<Ptr<Ptr<Node>>>,
        t: Ptr<TupleNode>,
        out: back_insert_iterator<VectorNodeMatcher_2>,
    ) -> back_insert_iterator<VectorNodeMatcher_2>
    where
        Ptr<TupleNode>: GetUsize<Ptr<Node>, N>,
        TransformTupleValuesHelperIterateOverTuple<
            TupleNode,
            CastAndAppendTransform<Ptr<Ptr<Node>>>,
            back_insert_iterator<VectorNodeMatcher_2>,
            M,
        >: Call<Ptr<Node>, TupleNode>,
    {
        {
            rt::object!(
                Matcher<Ptr<Ptr<Node>>, Ptr<Node>>,
                t_2 =
                    f.call::<Ptr<Node>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Node>>(*<Ptr<TupleNode> as GetUsize<
                        Ptr<Node>,
                        N,
                    >>::get(t))
            );
            (*Ptr::to(&mut out.post_inc(0))).deref().assign(t_2);
        }
        <TransformTupleValuesHelperIterateOverTuple<
            TupleNode,
            CastAndAppendTransform<Ptr<Ptr<Node>>>,
            back_insert_iterator<VectorNodeMatcher_2>,
            M,
        > as Call<Ptr<Node>, TupleNode>>::call(
            &rt::zeroed::<
                TransformTupleValuesHelperIterateOverTuple<
                    TupleNode,
                    CastAndAppendTransform<Ptr<Ptr<Node>>>,
                    back_insert_iterator<VectorNodeMatcher_2>,
                    M,
                >,
            >(),
            f,
            t,
            out,
        )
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
        CastAndAppendTransform<Ptr<T>>,
        back_insert_iterator<vector<U, allocator<U>>>,
    >
{
    #[inline]
    pub unsafe fn call(
        self,
        p1: CastAndAppendTransform<Ptr<T>>,
        p2: Ptr<Tuple>,
        out: back_insert_iterator<vector<U, allocator<U>>>,
    ) -> back_insert_iterator<vector<U, allocator<U>>> {
        out
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<Tuple: Copy, T: Copy, U: Copy>
    TransformTupleValuesHelper<Tuple, CastAndAppendTransform<Ptr<T>>, back_insert_iterator<vector<U, allocator<U>>>>
{
    /// For each member of tuple 't', taken in order, evaluates '*out++ = f(t)'.
    /// Returns the final value of 'out' in case the caller needs it.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn run_cast_and_append_transform<V: Copy>(
        f: CastAndAppendTransform<Ptr<T>>,
        t: Ptr<Tuple>,
        out: back_insert_iterator<vector<U, allocator<U>>>,
    ) -> back_insert_iterator<vector<U, allocator<U>>>
    where
        __split_buffer<U>: rt::Destroy,
        U: rt::Destroy,
        Ptr<Tuple>: fast_hash::Get<V, V>,
        Ptr<U>: ConstructAtChunkSourceChunk<Ptr<U>, U, 0, 0, false> + DestroyAt<()>,
        MatcherCastImpl<Ptr<T>, V>: CastImpl<U, V, true, (), (), 0>,
    {
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                Tuple,
                CastAndAppendTransform<Ptr<T>>,
                back_insert_iterator<vector<U, allocator<U>>>,
                1,
            >,
        >()
        .call_tuple::<V>(f, t, out)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<Tuple: Copy, T: Copy>
    TransformTupleValuesHelper<
        Tuple,
        CastAndAppendTransform<Ptr<T>>,
        back_insert_iterator<vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn run<const N: usize>(
        f: CastAndAppendTransform<Ptr<T>>,
        t: Ptr<Tuple>,
        out: back_insert_iterator<vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>>
    where
        TransformTupleValuesHelperIterateOverTuple<
            Tuple,
            CastAndAppendTransform<Ptr<T>>,
            back_insert_iterator<vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>>,
            N,
        >: Call<T, Tuple>,
    {
        <TransformTupleValuesHelperIterateOverTuple<
            Tuple,
            CastAndAppendTransform<Ptr<T>>,
            back_insert_iterator<vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>>,
            N,
        > as Call<T, Tuple>>::call(
            &rt::zeroed::<
                TransformTupleValuesHelperIterateOverTuple<
                    Tuple,
                    CastAndAppendTransform<Ptr<T>>,
                    back_insert_iterator<vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>>,
                    N,
                >,
            >(),
            f,
            t,
            out,
        )
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy>
    TransformTupleValuesHelper<
        tuple_2<Ptr<T>, Ptr<T>>,
        CastAndAppendTransform<Ptr<Ptr<T>>>,
        back_insert_iterator<vector<Matcher<Ptr<Ptr<T>>, Ptr<T>>, allocator<Matcher<Ptr<Ptr<T>>, Ptr<T>>>>>,
    >
{
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn run_ptr(
        f: CastAndAppendTransform<Ptr<Ptr<T>>>,
        t: Ptr<tuple_2<Ptr<T>, Ptr<T>>>,
        out: back_insert_iterator<vector<Matcher<Ptr<Ptr<T>>, Ptr<T>>, allocator<Matcher<Ptr<Ptr<T>>, Ptr<T>>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<Ptr<T>>, Ptr<T>>, allocator<Matcher<Ptr<Ptr<T>>, Ptr<T>>>>>
    where
        __split_buffer<Matcher<Ptr<Ptr<T>>, Ptr<T>>>: rt::Destroy,
        Matcher<Ptr<Ptr<T>>, Ptr<T>>: rt::Destroy,
        Ptr<Matcher<Ptr<Ptr<T>>, Ptr<T>>>:
            ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<Ptr<T>>, Ptr<T>>>, Matcher<Ptr<Ptr<T>>, Ptr<T>>, 0, 0, false>,
        MatcherCastImpl<Ptr<Ptr<T>>, Ptr<T>>: CastImpl<Matcher<Ptr<Ptr<T>>, Ptr<T>>, Ptr<T>, true, (), (), 0>,
    {
        rt::zeroed::<
            TransformTupleValuesHelperIterateOverTuple<
                tuple_2<Ptr<T>, Ptr<T>>,
                CastAndAppendTransform<Ptr<Ptr<T>>>,
                back_insert_iterator<vector<Matcher<Ptr<Ptr<T>>, Ptr<T>>, allocator<Matcher<Ptr<Ptr<T>>, Ptr<T>>>>>,
                2,
            >,
        >()
        .call(f, t, out)
    }
}

#[cfg(feature = "unittests")]
pub trait Call<T, Tuple>: Sized {
    unsafe fn call(
        &self,
        f: CastAndAppendTransform<Ptr<T>>,
        t: Ptr<Tuple>,
        out: back_insert_iterator<vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>>;
}

#[cfg(feature = "unittests")]
rt::forward!(TransformTupleValuesHelperString as Run<string, tuple_1<Ptr<i8>>, MatcherString>: run(f: CastAndAppendTransform<Ptr<string>>, t: Ptr<tuple_1<Ptr<i8>>>, out: back_insert_iterator<vector<MatcherString, allocator<MatcherString>>>) -> back_insert_iterator<vector<MatcherString, allocator<MatcherString>>> = Self::run_cast_and_append_transform::<Ptr<i8>>);
#[cfg(feature = "unittests")]
rt::forward!(TransformTupleValuesHelperI32Matcher_2 as Run<i32, tuple_1_2, Matcher<Ptr<i32>, i32>>: run(f: CastAndAppendTransform<Ptr<i32>>, t: Ptr<tuple_1_2>, out: back_insert_iterator<VectorI32Matcher>) -> back_insert_iterator<VectorI32Matcher> = Self::run_cast_and_append_transform::<i32>);
#[cfg(feature = "unittests")]
rt::forward!(TransformTupleValuesHelperBasicBlock as Run<Ptr<BasicBlock>, tuple_1<Ptr<BasicBlock>>, Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>>: run(f: CastAndAppendTransform<Ptr<Ptr<BasicBlock>>>, t: Ptr<tuple_1<Ptr<BasicBlock>>>, out: back_insert_iterator<VectorBasicBlock>) -> back_insert_iterator<VectorBasicBlock> = Self::run_cast_and_append_transform::<Ptr<BasicBlock>>);
#[cfg(feature = "unittests")]
rt::forward!(TransformTupleValuesHelperNodePtrNodeMatcher as Run<Ptr<Node>, tuple_1<Ptr<Node>>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>: run(f: CastAndAppendTransform<Ptr<Ptr<Node>>>, t: Ptr<tuple_1<Ptr<Node>>>, out: back_insert_iterator<VectorNodeMatcher_2>) -> back_insert_iterator<VectorNodeMatcher_2> = Self::run_cast_and_append_transform::<Ptr<Node>>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Run<T, tuple_6<U, U, U, U, U, U>, Matcher<Ptr<T>, T>>
    for TransformTupleValuesHelper<
        tuple_6<U, U, U, U, U, U>,
        CastAndAppendTransform<Ptr<T>>,
        back_insert_iterator<vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>>,
    >
where
    __split_buffer<Matcher<Ptr<T>, T>>: rt::Destroy,
    Matcher<Ptr<T>, T>: rt::Destroy,
    Ptr<Matcher<Ptr<T>, T>>: ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<T>, T>>, Matcher<Ptr<T>, T>, 0, 0, false>,
    MatcherCastImpl<Ptr<T>, U>: CastImpl<Matcher<Ptr<T>, T>, U, true, (), (), 0>,
{
    #[inline(always)]
    unsafe fn run(
        f: CastAndAppendTransform<Ptr<T>>,
        t: Ptr<tuple_6<U, U, U, U, U, U>>,
        out: back_insert_iterator<vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>> {
        TransformTupleValuesHelper::<
            tuple_6<U, U, U, U, U, U>,
            CastAndAppendTransform<Ptr<T>>,
            back_insert_iterator<vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>>,
        >::run::<6>(f, t, out)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Run<T, tuple_4<U, U, U, U>, Matcher<Ptr<T>, T>>
    for TransformTupleValuesHelper<
        tuple_4<U, U, U, U>,
        CastAndAppendTransform<Ptr<T>>,
        back_insert_iterator<vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>>,
    >
where
    __split_buffer<Matcher<Ptr<T>, T>>: rt::Destroy,
    Matcher<Ptr<T>, T>: rt::Destroy,
    Ptr<Matcher<Ptr<T>, T>>: ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<T>, T>>, Matcher<Ptr<T>, T>, 0, 0, false>,
    MatcherCastImpl<Ptr<T>, U>: CastImpl<Matcher<Ptr<T>, T>, U, true, (), (), 0>,
{
    #[inline(always)]
    unsafe fn run(
        f: CastAndAppendTransform<Ptr<T>>,
        t: Ptr<tuple_4<U, U, U, U>>,
        out: back_insert_iterator<vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>> {
        TransformTupleValuesHelper::<
            tuple_4<U, U, U, U>,
            CastAndAppendTransform<Ptr<T>>,
            back_insert_iterator<vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>>,
        >::run::<4>(f, t, out)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Run<T, tuple<U, U, U>, Matcher<Ptr<T>, T>>
    for TransformTupleValuesHelper<
        tuple<U, U, U>,
        CastAndAppendTransform<Ptr<T>>,
        back_insert_iterator<vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>>,
    >
where
    __split_buffer<Matcher<Ptr<T>, T>>: rt::Destroy,
    Matcher<Ptr<T>, T>: rt::Destroy,
    Ptr<Matcher<Ptr<T>, T>>: ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<T>, T>>, Matcher<Ptr<T>, T>, 0, 0, false>,
    MatcherCastImpl<Ptr<T>, U>: CastImpl<Matcher<Ptr<T>, T>, U, true, (), (), 0>,
{
    #[inline(always)]
    unsafe fn run(
        f: CastAndAppendTransform<Ptr<T>>,
        t: Ptr<tuple<U, U, U>>,
        out: back_insert_iterator<vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>> {
        TransformTupleValuesHelper::<
            tuple<U, U, U>,
            CastAndAppendTransform<Ptr<T>>,
            back_insert_iterator<vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>>,
        >::run::<3>(f, t, out)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TransformTupleValuesHelperNodePtrPtrrtcvoid as Run<Ptr<Node>, tuple_1<Ptr<rt::c_void>>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>: run(f: CastAndAppendTransform<Ptr<Ptr<Node>>>, t: Ptr<tuple_1<Ptr<rt::c_void>>>, out: back_insert_iterator<VectorNodeMatcher_2>) -> back_insert_iterator<VectorNodeMatcher_2> = Self::run::<1>);
#[cfg(feature = "unittests")]
rt::forward!(TransformTupleValuesHelperNodeMatcher as Run<Ptr<Node>, TupleNode, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>: run(f: CastAndAppendTransform<Ptr<Ptr<Node>>>, t: Ptr<TupleNode>, out: back_insert_iterator<VectorNodeMatcher_2>) -> back_insert_iterator<VectorNodeMatcher_2> = Self::run::<5>);
#[cfg(feature = "unittests")]
rt::forward!(TransformTupleValuesHelperI32Matcher as Run<i32, TupleI32I32, Matcher<Ptr<i32>, i32>>: run(f: CastAndAppendTransform<Ptr<i32>>, t: Ptr<TupleI32I32>, out: back_insert_iterator<VectorI32Matcher>) -> back_insert_iterator<VectorI32Matcher> = Self::run_i32);

#[cfg(feature = "unittests")]
impl<T: Copy> Run<Ptr<T>, tuple_2<Ptr<T>, Ptr<T>>, Matcher<Ptr<Ptr<T>>, Ptr<T>>>
    for TransformTupleValuesHelper<
        tuple_2<Ptr<T>, Ptr<T>>,
        CastAndAppendTransform<Ptr<Ptr<T>>>,
        back_insert_iterator<vector<Matcher<Ptr<Ptr<T>>, Ptr<T>>, allocator<Matcher<Ptr<Ptr<T>>, Ptr<T>>>>>,
    >
where
    __split_buffer<Matcher<Ptr<Ptr<T>>, Ptr<T>>>: rt::Destroy,
    Matcher<Ptr<Ptr<T>>, Ptr<T>>: rt::Destroy,
    Ptr<Matcher<Ptr<Ptr<T>>, Ptr<T>>>:
        ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<Ptr<T>>, Ptr<T>>>, Matcher<Ptr<Ptr<T>>, Ptr<T>>, 0, 0, false>,
    MatcherCastImpl<Ptr<Ptr<T>>, Ptr<T>>: CastImpl<Matcher<Ptr<Ptr<T>>, Ptr<T>>, Ptr<T>, true, (), (), 0>,
{
    #[inline(always)]
    unsafe fn run(
        f: CastAndAppendTransform<Ptr<Ptr<T>>>,
        t: Ptr<tuple_2<Ptr<T>, Ptr<T>>>,
        out: back_insert_iterator<vector<Matcher<Ptr<Ptr<T>>, Ptr<T>>, allocator<Matcher<Ptr<Ptr<T>>, Ptr<T>>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<Ptr<T>>, Ptr<T>>, allocator<Matcher<Ptr<Ptr<T>>, Ptr<T>>>>> {
        TransformTupleValuesHelper::<
            tuple_2<Ptr<T>, Ptr<T>>,
            CastAndAppendTransform<Ptr<Ptr<T>>>,
            back_insert_iterator<vector<Matcher<Ptr<Ptr<T>>, Ptr<T>>, allocator<Matcher<Ptr<Ptr<T>>, Ptr<T>>>>>,
        >::run_ptr(f, t, out)
    }
}

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleString1 = TransformTupleValuesHelperIterateOverTuple<
    tuple_1<Ptr<i8>>,
    CastAndAppendTransform<Ptr<string>>,
    back_insert_iterator<vector<MatcherString, allocator<MatcherString>>>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_1I32Vector = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_2I32Vector = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_3I32Vector = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_4I32Vector = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
    4,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_5I32 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
    5,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_6I32 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
    6,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_1U8 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<Ptr<u8>>,
    back_insert_iterator<VectorU8Matcher>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_2U8 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<Ptr<u8>>,
    back_insert_iterator<VectorU8Matcher>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_3U8 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<Ptr<u8>>,
    back_insert_iterator<VectorU8Matcher>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_4U8 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<Ptr<u8>>,
    back_insert_iterator<VectorU8Matcher>,
    4,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_5U8 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<Ptr<u8>>,
    back_insert_iterator<VectorU8Matcher>,
    5,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_6U8 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32I32,
    CastAndAppendTransform<Ptr<u8>>,
    back_insert_iterator<VectorU8Matcher>,
    6,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_1I32 = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_2I32 = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_3I32 = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_4I32 = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
    4,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_1U32 = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<Ptr<u32>>,
    back_insert_iterator<VectorU32Matcher>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_2U32 = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<Ptr<u32>>,
    back_insert_iterator<VectorU32Matcher>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_3U32 = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<Ptr<u32>>,
    back_insert_iterator<VectorU32Matcher>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_4U32 = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<Ptr<u32>>,
    back_insert_iterator<VectorU32Matcher>,
    4,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32Vector1 = TransformTupleValuesHelperIterateOverTuple<
    tuple<i32, i32, i32>,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32Vector2 = TransformTupleValuesHelperIterateOverTuple<
    tuple<i32, i32, i32>,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32Vector3 = TransformTupleValuesHelperIterateOverTuple<
    tuple<i32, i32, i32>,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleU8_1 = TransformTupleValuesHelperIterateOverTuple<
    tuple<i32, i32, i32>,
    CastAndAppendTransform<Ptr<u8>>,
    back_insert_iterator<VectorU8Matcher>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleU8_2 = TransformTupleValuesHelperIterateOverTuple<
    tuple<i32, i32, i32>,
    CastAndAppendTransform<Ptr<u8>>,
    back_insert_iterator<VectorU8Matcher>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleU8_3 = TransformTupleValuesHelperIterateOverTuple<
    tuple<i32, i32, i32>,
    CastAndAppendTransform<Ptr<u8>>,
    back_insert_iterator<VectorU8Matcher>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32Allocator1 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32Allocator2 = TransformTupleValuesHelperIterateOverTuple<
    TupleI32I32,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32Matcher1 = TransformTupleValuesHelperIterateOverTuple<
    tuple_1_2,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeMatcherPtrrtcvoid1 = TransformTupleValuesHelperIterateOverTuple<
    tuple_1<Ptr<rt::c_void>>,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleBasicBlockAllocator1 = TransformTupleValuesHelperIterateOverTuple<
    tuple_2<Ptr<BasicBlock>, Ptr<BasicBlock>>,
    CastAndAppendTransform<Ptr<Ptr<BasicBlock>>>,
    back_insert_iterator<VectorBasicBlock>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleBasicBlockAllocator2 = TransformTupleValuesHelperIterateOverTuple<
    tuple_2<Ptr<BasicBlock>, Ptr<BasicBlock>>,
    CastAndAppendTransform<Ptr<Ptr<BasicBlock>>>,
    back_insert_iterator<VectorBasicBlock>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleBasicBlock1 = TransformTupleValuesHelperIterateOverTuple<
    tuple_1<Ptr<BasicBlock>>,
    CastAndAppendTransform<Ptr<Ptr<BasicBlock>>>,
    back_insert_iterator<VectorBasicBlock>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr1 = TransformTupleValuesHelperIterateOverTuple<
    TupleNodeNode,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr2 = TransformTupleValuesHelperIterateOverTuple<
    TupleNodeNode,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr3 = TransformTupleValuesHelperIterateOverTuple<
    TupleNodeNode,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr4 = TransformTupleValuesHelperIterateOverTuple<
    TupleNodeNode,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    4,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr5 = TransformTupleValuesHelperIterateOverTuple<
    TupleNodeNode,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    5,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr6 = TransformTupleValuesHelperIterateOverTuple<
    TupleNodeNode,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    6,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr1Vector = TransformTupleValuesHelperIterateOverTuple<
    TupleNode,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr2Vector = TransformTupleValuesHelperIterateOverTuple<
    TupleNode,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr3Vector = TransformTupleValuesHelperIterateOverTuple<
    TupleNode,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr4Vector = TransformTupleValuesHelperIterateOverTuple<
    TupleNode,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    4,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr5Matcher = TransformTupleValuesHelperIterateOverTuple<
    TupleNode,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    5,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr1Allocator = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr2Allocator = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr3Allocator = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr4Allocator = TransformTupleValuesHelperIterateOverTuple<
    tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    4,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeVector1 = TransformTupleValuesHelperIterateOverTuple<
    tuple<Ptr<Node>, Ptr<Node>, Ptr<Node>>,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeVector2 = TransformTupleValuesHelperIterateOverTuple<
    tuple<Ptr<Node>, Ptr<Node>, Ptr<Node>>,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeVector3 = TransformTupleValuesHelperIterateOverTuple<
    tuple<Ptr<Node>, Ptr<Node>, Ptr<Node>>,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    3,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeAllocator1 = TransformTupleValuesHelperIterateOverTuple<
    tuple_2<Ptr<Node>, Ptr<Node>>,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    1,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeAllocator2 = TransformTupleValuesHelperIterateOverTuple<
    tuple_2<Ptr<Node>, Ptr<Node>>,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    2,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeMatcherNode1 = TransformTupleValuesHelperIterateOverTuple<
    tuple_1<Ptr<Node>>,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
    1,
>;

pub trait GetUsize<T, const IP: usize>: Sized {
    unsafe fn get(__t: Self) -> Ptr<T>;
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy> Call<U, tuple_6<T, T, T, T, T, T>>
    for TransformTupleValuesHelperIterateOverTuple<
        tuple_6<T, T, T, T, T, T>,
        CastAndAppendTransform<Ptr<U>>,
        back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
        6,
    >
where
    __split_buffer<Matcher<Ptr<U>, U>>: rt::Destroy,
    Matcher<Ptr<U>, U>: rt::Destroy,
    Ptr<Matcher<Ptr<U>, U>>: ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<U>, U>>, Matcher<Ptr<U>, U>, 0, 0, false>,
    MatcherCastImpl<Ptr<U>, T>: CastImpl<Matcher<Ptr<U>, U>, T, true, (), (), 0>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        f: CastAndAppendTransform<Ptr<U>>,
        t: Ptr<tuple_6<T, T, T, T, T, T>>,
        out: back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>> {
        TransformTupleValuesHelperIterateOverTuple::<
            tuple_6<T, T, T, T, T, T>,
            CastAndAppendTransform<Ptr<U>>,
            back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
            6,
        >::call(*self, f, t, out)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy> Call<U, tuple_4<T, T, T, T>>
    for TransformTupleValuesHelperIterateOverTuple<
        tuple_4<T, T, T, T>,
        CastAndAppendTransform<Ptr<U>>,
        back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
        4,
    >
where
    __split_buffer<Matcher<Ptr<U>, U>>: rt::Destroy,
    Matcher<Ptr<U>, U>: rt::Destroy,
    Ptr<Matcher<Ptr<U>, U>>: ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<U>, U>>, Matcher<Ptr<U>, U>, 0, 0, false>,
    MatcherCastImpl<Ptr<U>, T>: CastImpl<Matcher<Ptr<U>, U>, T, true, (), (), 0>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        f: CastAndAppendTransform<Ptr<U>>,
        t: Ptr<tuple_4<T, T, T, T>>,
        out: back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>> {
        TransformTupleValuesHelperIterateOverTuple::<
            tuple_4<T, T, T, T>,
            CastAndAppendTransform<Ptr<U>>,
            back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
            4,
        >::call(*self, f, t, out)
    }
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy> Call<U, tuple<T, T, T>>
    for TransformTupleValuesHelperIterateOverTuple<
        tuple<T, T, T>,
        CastAndAppendTransform<Ptr<U>>,
        back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
        3,
    >
where
    __split_buffer<Matcher<Ptr<U>, U>>: rt::Destroy,
    Matcher<Ptr<U>, U>: rt::Destroy,
    Ptr<Matcher<Ptr<U>, U>>: ConstructAtChunkSourceChunk<Ptr<Matcher<Ptr<U>, U>>, Matcher<Ptr<U>, U>, 0, 0, false>,
    MatcherCastImpl<Ptr<U>, T>: CastImpl<Matcher<Ptr<U>, U>, T, true, (), (), 0>,
{
    #[inline(always)]
    unsafe fn call(
        &self,
        f: CastAndAppendTransform<Ptr<U>>,
        t: Ptr<tuple<T, T, T>>,
        out: back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
    ) -> back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>> {
        TransformTupleValuesHelperIterateOverTuple::<
            tuple<T, T, T>,
            CastAndAppendTransform<Ptr<U>>,
            back_insert_iterator<vector<Matcher<Ptr<U>, U>, allocator<Matcher<Ptr<U>, U>>>>,
            3,
        >::call(*self, f, t, out)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(TransformTupleValuesHelperIterateOverTupleNodeMatcherPtrrtcvoid1 as Call<Ptr<Node>, tuple_1<Ptr<rt::c_void>>>: call(self, f: CastAndAppendTransform<Ptr<Ptr<Node>>>, t: Ptr<tuple_1<Ptr<rt::c_void>>>, out: back_insert_iterator<VectorNodeMatcher_2>) -> back_insert_iterator<VectorNodeMatcher_2> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(TransformTupleValuesHelperIterateOverTupleNodePtr3Vector as Call<Ptr<Node>, TupleNode>: call(self, f: CastAndAppendTransform<Ptr<Ptr<Node>>>, t: Ptr<TupleNode>, out: back_insert_iterator<VectorNodeMatcher_2>) -> back_insert_iterator<VectorNodeMatcher_2> = Self::call_3);
#[cfg(feature = "unittests")]
rt::forward!(TransformTupleValuesHelperIterateOverTupleNodePtr4Vector as Call<Ptr<Node>, TupleNode>: call(self, f: CastAndAppendTransform<Ptr<Ptr<Node>>>, t: Ptr<TupleNode>, out: back_insert_iterator<VectorNodeMatcher_2>) -> back_insert_iterator<VectorNodeMatcher_2> = Self::call::<1, 3>);
#[cfg(feature = "unittests")]
rt::forward!(TransformTupleValuesHelperIterateOverTupleNodePtr5Matcher as Call<Ptr<Node>, TupleNode>: call(self, f: CastAndAppendTransform<Ptr<Ptr<Node>>>, t: Ptr<TupleNode>, out: back_insert_iterator<VectorNodeMatcher_2>) -> back_insert_iterator<VectorNodeMatcher_2> = Self::call::<0, 4>);

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleString0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple_1<Ptr<i8>>,
    CastAndAppendTransform<Ptr<string>>,
    back_insert_iterator<vector<MatcherString, allocator<MatcherString>>>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_0I32Vector = TransformTupleValuesHelperIterateOverTuple0<
    TupleI32I32I32,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_0U8 = TransformTupleValuesHelperIterateOverTuple0<
    TupleI32I32I32,
    CastAndAppendTransform<Ptr<u8>>,
    back_insert_iterator<VectorU8Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_0I32 = TransformTupleValuesHelperIterateOverTuple0<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32_0U32 = TransformTupleValuesHelperIterateOverTuple0<
    tuple_4<i32, i32, i32, i32>,
    CastAndAppendTransform<Ptr<u32>>,
    back_insert_iterator<VectorU32Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32Vector0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple<i32, i32, i32>,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleU8_0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple<i32, i32, i32>,
    CastAndAppendTransform<Ptr<u8>>,
    back_insert_iterator<VectorU8Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32Allocator0 = TransformTupleValuesHelperIterateOverTuple0<
    TupleI32I32,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleI32Matcher0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple_1_2,
    CastAndAppendTransform<Ptr<i32>>,
    back_insert_iterator<VectorI32Matcher>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeMatcherPtrrtcvoid0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple_1<Ptr<rt::c_void>>,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleBasicBlockAllocator0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple_2<Ptr<BasicBlock>, Ptr<BasicBlock>>,
    CastAndAppendTransform<Ptr<Ptr<BasicBlock>>>,
    back_insert_iterator<VectorBasicBlock>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleBasicBlock0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple_1<Ptr<BasicBlock>>,
    CastAndAppendTransform<Ptr<Ptr<BasicBlock>>>,
    back_insert_iterator<VectorBasicBlock>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr0 = TransformTupleValuesHelperIterateOverTuple0<
    TupleNodeNode,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr0Vector = TransformTupleValuesHelperIterateOverTuple0<
    TupleNode,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodePtr0Allocator = TransformTupleValuesHelperIterateOverTuple0<
    tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeVector0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple<Ptr<Node>, Ptr<Node>, Ptr<Node>>,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeAllocator0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple_2<Ptr<Node>, Ptr<Node>>,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelperIterateOverTupleNodeMatcherNode0 = TransformTupleValuesHelperIterateOverTuple0<
    tuple_1<Ptr<Node>>,
    CastAndAppendTransform<Ptr<Ptr<Node>>>,
    back_insert_iterator<VectorNodeMatcher_2>,
>;

pub trait Run<T, Tuple, U>: Sized {
    unsafe fn run(
        f: CastAndAppendTransform<Ptr<T>>,
        t: Ptr<Tuple>,
        out: back_insert_iterator<vector<U, allocator<U>>>,
    ) -> back_insert_iterator<vector<U, allocator<U>>>;
}

/// Successively invokes 'f(element)' on each element of the tuple 't',
/// appending each result to the 'out' iterator. Returns the final value
/// of 'out'.
pub unsafe fn transform_tuple_values<Tuple: Copy, T: Copy, U: Copy>(
    f: CastAndAppendTransform<Ptr<T>>,
    t: Ptr<Tuple>,
    out: back_insert_iterator<vector<U, allocator<U>>>,
) -> back_insert_iterator<vector<U, allocator<U>>>
where
    TransformTupleValuesHelper<Tuple, CastAndAppendTransform<Ptr<T>>, back_insert_iterator<vector<U, allocator<U>>>>:
        Run<T, Tuple, U>,
{
    <TransformTupleValuesHelper<Tuple, CastAndAppendTransform<Ptr<T>>, back_insert_iterator<vector<U, allocator<U>>>> as Run<T, Tuple, U>>::run(f, t, out)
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
    pub unsafe fn match_and_explain<T: Copy>(self, p1: T, p2: Ptr<ostream>) -> bool { true }

    #[inline]
    pub unsafe fn describe_to(self, os: Ptr<ostream>) { print_str(os, c"is anything".p()); }

    #[inline]
    pub unsafe fn describe_negation_to(self, os: Ptr<ostream>) {
        // This is mostly for completeness' sake, as it's not very useful
        // to write not(A<bool>()).  However we cannot completely rule out
        // such a possibility, and it doesn't hurt to be prepared.
        print_str(os, c"never matches".p());
    }
}

/// Implements the polymorphic is_null() matcher, which matches any raw or smart
/// pointer that is NULL.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsNullMatcher {
    pub _empty: u8,
}

impl IsNullMatcher {
    #[inline]
    pub unsafe fn describe_to(self, os: Ptr<ostream>) { print_str(os, c"is NULL".p()); }

    #[inline]
    pub unsafe fn describe_negation_to(self, os: Ptr<ostream>) { print_str(os, c"isn't NULL".p()); }
}

#[cfg(feature = "unittests")]
rt::forward!(IsNullMatcher as MatchAndExplainWithValue<unique_ptr<Task, default_delete<Task>>>: match_and_explain(self, p: unique_ptr<Task, default_delete<Task>>, p2: Ptr<MatchResultListener>) -> bool = Self::match_and_explain_task);
#[cfg(feature = "unittests")]
rt::forward!(IsNullMatcher as MatchAndExplainWithValue<Ptr<Node>>: match_and_explain(self, p: Ptr<Node>, p2: Ptr<MatchResultListener>) -> bool = Self::match_and_explain_node);

/// Polymorphic helper functions for narrow and wide string matchers.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn case_insensitive_c_string_equals(lhs: Ptr<i8>, rhs: Ptr<i8>) -> bool {
    String::case_insensitive_c_string_equals(lhs, rhs)
}

#[cfg(feature = "unittests")]
rt::forward!(StrEqualityMatcher as gtest_matchers::NewCopy: new_copy(other: Ptr<StrEqualityMatcher>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(StrEqualityMatcher as NewMove: new_move(other: Ptr<StrEqualityMatcher>) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(HasSubstrMatcher as NewMove: new_move(other: Ptr<HasSubstrMatcher>) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(HasSubstrMatcher as gtest_matchers::NewCopy: new_copy(other: Ptr<HasSubstrMatcher>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(StartsWithMatcher as gtest_matchers::NewCopy: new_copy(other: Ptr<StartsWithMatcher>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(StartsWithMatcher as NewMove: new_move(other: Ptr<StartsWithMatcher>) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(EndsWithMatcher as NewMove: new_move(other: Ptr<EndsWithMatcher>) -> Self = Self::new_move);
#[cfg(feature = "unittests")]
rt::forward!(EndsWithMatcher as gtest_matchers::NewCopy: new_copy(other: Ptr<EndsWithMatcher>) -> Self = Self::new_copy);
#[cfg(feature = "unittests")]
rt::forward!(AllOfMatcherImpl as NewWithMatchers<Node, Ptr<Node>>: new(matchers: Ptr<VectorNodeMatcher>) -> Self = Self::new);

/// VariadicMatcher is used for the variadic implementation of
/// all_of(m_1, m_2, ...) and AnyOf(m_1, m_2, ...).
/// CombiningMatcher<T> is used to recursively combine the provided matchers
/// (of type Args...).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariadicMatcher<T> {
    pub matchers: T,
}

#[cfg(feature = "unittests")]
pub type VariadicMatcherAllOfMatcherImpl = VariadicMatcher<TupleMatcherMatcher<Matcher<Ptr<Node>>, Matcher<Ptr<Node>>>>;

impl<T: Copy> VariadicMatcher<T> {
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
    pub unsafe fn to_matcher<U: Copy, V: Copy, W: Copy>(&self, ret: Ptr<Matcher<Ptr<U>, V>>)
    where
        vector<Matcher<Ptr<U>, V>, allocator<Matcher<Ptr<U>, V>>>: rt::Destroy,
        Self: CreateVariadicMatcher<Matcher<Ptr<U>, V>, Ptr<U>>,
        Matcher<Ptr<U>, V>: ConstructMatcherInterface<V>,
        W: NewWithMatchers<U, V>,
    {
        rt::scoped!(
            vector<Matcher<Ptr<U>, V>, allocator<Matcher<Ptr<U>, V>>>,
            values = vector::<Matcher<Ptr<U>, V>, allocator<Matcher<Ptr<U>, V>>>::new()
        );
        <Self as CreateVariadicMatcher<Matcher<Ptr<U>, V>, Ptr<U>>>::create_variadic_matcher(
            self,
            values.p(),
            rt::zeroed!(integral_constant<usize>),
        );
        <Matcher<Ptr<U>, V> as ConstructMatcherInterface<V>>::construct(
            &ret,
            rt::new_at(
                rt::operator_new(size_of::<W>()).cast::<W>(),
                <W as NewWithMatchers<U, V>>::new(Ptr::to(&mut rt::scoped(vector::new_move(values.p())).0)),
            )
            .cast(),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_matcher_string(&self, ret: Ptr<MatcherString>)
    where
        Self: CreateVariadicMatcher<MatcherString, Ptr<string>>,
    {
        rt::scoped!(vector<MatcherString, allocator<MatcherString>>, values = vector::<MatcherString, allocator<MatcherString>>::new());
        <Self as CreateVariadicMatcher<MatcherString, Ptr<string>>>::create_variadic_matcher(
            self,
            values.p(),
            rt::zeroed!(integral_constant<usize>),
        );
        ret.construct(
            rt::new_at(
                rt::operator_new(size_of::<AnyOfMatcherImpl<Ptr<string>, MatcherString>>())
                    .cast::<AnyOfMatcherImpl<Ptr<string>, MatcherString>>(),
                AnyOfMatcherImpl::<Ptr<string>, MatcherString>::new(Ptr::to(
                    &mut rt::scoped(vector::new_move(values.p())).0,
                )),
            )
            .cast(),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn create_variadic_matcher<Args0: Copy, U: Copy, V: Copy>(
        &self,
        values: Ptr<vector<U, allocator<U>>>,
        p2: integral_constant<usize>,
    ) where
        __split_buffer<U>: rt::Destroy,
        U: rt::Destroy,
        Ptr<T>: GetString_2<Args0> + GetString<Args0>,
        Ptr<U>: ConstructAtChunkSourceChunk<Ptr<U>, U, 0, 0, false> + DestroyAt<()>,
        MatcherCastImpl<Ptr<V>, Args0>: CastImpl<U, Ptr<Args0>, false, (), (), 0>,
    {
        {
            rt::object!(
                U,
                t = safe_matcher_cast::<Args0, U, Ptr<Args0>, V, false, (), (), 0>(
                    <Ptr<T> as GetString_2<Args0>>::get(self.matchers.p())
                )
            );
            values.push_back_move_2(t);
        }
        self.create_variadic_matcher_usize::<Args0, U, V>(values, rt::zeroed!(integral_constant<usize>));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn create_variadic_matcher_usize<Args0: Copy, U: Copy, V: Copy>(
        &self,
        values: Ptr<vector<U, allocator<U>>>,
        p2: integral_constant<usize>,
    ) where
        __split_buffer<U>: rt::Destroy,
        U: rt::Destroy,
        Ptr<T>: GetString<Args0>,
        Ptr<U>: ConstructAtChunkSourceChunk<Ptr<U>, U, 0, 0, false> + DestroyAt<()>,
        MatcherCastImpl<Ptr<V>, Args0>: CastImpl<U, Ptr<Args0>, false, (), (), 0>,
    {
        rt::object!(
            U,
            t = safe_matcher_cast::<Args0, U, Ptr<Args0>, V, false, (), (), 0>(<Ptr<T> as GetString<Args0>>::get(
                self.matchers.p()
            ))
        );
        values.push_back_move_2(t);
    }
}

pub trait NewWith2Values<T, U>: Sized {
    unsafe fn new(__t: T, __t_2: U) -> Self;
}

#[cfg(feature = "unittests")]
pub trait NewWithMatchers<T, U>: Sized {
    unsafe fn new(matchers: Ptr<vector<Matcher<Ptr<T>, U>, allocator<Matcher<Ptr<T>, U>>>>) -> Self;
}

pub trait CreateVariadicMatcher<T, T_2>: Sized {
    unsafe fn create_variadic_matcher(&self, values: Ptr<vector<T, allocator<T>>>, p2: integral_constant<usize>);
}

pub trait GetString_2<_Tp0>: Sized {
    unsafe fn get(__t: Self) -> Ptr<_Tp0>;
}

pub trait GetString<_Tp0>: Sized {
    unsafe fn get(__t: Self) -> Ptr<_Tp0>;
}

#[cfg(feature = "unittests")]
rt::forward!(VariadicMatcherAllOfMatcherImpl as CreateVariadicMatcher<Matcher<Ptr<Node>>, Ptr<Node>>: create_variadic_matcher(&self, values: Ptr<VectorNodeMatcher>, p2: integral_constant<usize>) = Self::create_variadic_matcher_node_matcher_0);
#[cfg(feature = "unittests")]
rt::forward!(VariadicMatcher<TupleI32I32> as CreateVariadicMatcher<Matcher<Ptr<i32>, i32>, Ptr<i32>>: create_variadic_matcher(&self, values: Ptr<VectorI32Matcher>, p2: integral_constant<usize>) = Self::create_variadic_matcher_i32_0);
#[cfg(feature = "unittests")]
rt::forward!(VariadicMatcher<TupleStringEndsWithMatcher> as CreateVariadicMatcher<MatcherString, Ptr<string>>: create_variadic_matcher(&self, values: Ptr<vector<MatcherString, allocator<MatcherString>>>, p2: integral_constant<usize>) = Self::create_variadic_matcher_string_0);
#[cfg(feature = "unittests")]
rt::forward!(VariadicMatcher<TupleStringHasSubstrMatcher> as CreateVariadicMatcher<MatcherString, Ptr<string>>: create_variadic_matcher(&self, values: Ptr<vector<MatcherString, allocator<MatcherString>>>, p2: integral_constant<usize>) = Self::create_variadic_matcher::<PolymorphicMatcher<HasSubstrMatcher>, MatcherString, string>);
#[cfg(feature = "unittests")]
rt::forward!(VariadicMatcher<TupleTryAbortResultEqMatcher> as CreateVariadicMatcher<Matcher<Ptr<TryAbortResult>, TryAbortResult>, Ptr<TryAbortResult>>: create_variadic_matcher(&self, values: Ptr<VectorTryAbortResult>, p2: integral_constant<usize>) = Self::create_variadic_matcher::<EqMatcher<TryAbortResult>, Matcher<Ptr<TryAbortResult>, TryAbortResult>, TryAbortResult>);
#[cfg(feature = "unittests")]
rt::forward!(VariadicMatcher<tuple_2<Ptr<Node>, Ptr<Node>>> as CreateVariadicMatcher<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, Ptr<Ptr<Node>>>: create_variadic_matcher(&self, values: Ptr<VectorNodeMatcher_2>, p2: integral_constant<usize>) = Self::create_variadic_matcher_node_0);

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
rt::derives!([T: Copy, U: Copy] AnyOfMatcherImpl<T, U>, base: MatcherInterface<T>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> AnyOfMatcherImpl<Ptr<T>, U> {
    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        print_str(os, c"(".p());
        for i in 0..self.matchers.size() {
            if i != 0 {
                print_str(os, c") or (".p());
            }
            self.matchers.index(i).cast::<MatcherBase<Ptr<T>, T>>().describe_to(os);
        }
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) {
        print_str(os, c"(".p());
        for i in 0..self.matchers.size() {
            if i != 0 {
                print_str(os, c") and (".p());
            }
            self.matchers.index(i).cast::<MatcherBase<Ptr<T>, T>>().describe_negation_to(os);
        }
        print_str(os, c")".p());
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, x: Ptr<T>, listener: Ptr<MatchResultListener>) -> bool {
        if !listener.is_interested() {
            // Fast path to avoid unnecessary formatting of match explanations.
            for matcher in rt::each(self.matchers.begin().__i, self.matchers.end().__i) {
                if matcher.cast::<MatcherBase<Ptr<T>, T>>().matches(x) {
                    return true;
                }
            }
            return false;
        }
        // This method uses matcher's explanation when explaining the result.
        // However, if matcher doesn't provide one, this method uses matcher's
        // description.
        rt::scoped!(string, no_match_result = string::new());
        for matcher in rt::each(self.matchers.begin().__i, self.matchers.end().__i) {
            rt::object!(slistener = StringMatchResultListener::construct());
            // Return explanation for first match.
            if matcher.cast::<MatcherBase<Ptr<T>, T>>().match_and_explain(x, slistener.cast()) {
                rt::object!(string, mut explanation = slistener.str());
                if !explanation.empty() {
                    listener.shl_string(explanation.p());
                } else {
                    rt::temp!(t, string);
                    listener
                        .shl_i8::<16>(Ptr::new(rt::literal(b"which matches (\0")))
                        .shl_string({
                            self.describe(t.p(), matcher);
                            t.live()
                        })
                        .shl_i8::<2>(Ptr::new(rt::literal(b")\0")));
                }
                return true;
            }
            // Keep track of explanations in case there is no match.
            rt::object!(string, mut explanation = slistener.str());
            if explanation.empty() {
                rt::object!(string, t = self.describe_negation(matcher));
                explanation.assign_move(t);
            }
            if no_match_result.empty() {
                no_match_result.assign_str_str_2(explanation.p());
            } else if !explanation.empty() {
                no_match_result.add_assign_2(c", and ".p());
                no_match_result.add_assign(explanation.p());
            }
        }
        listener.shl_string(no_match_result.p());
        false
    }

    /// Returns matcher description as a string.
    #[inline]
    pub unsafe fn describe(&self, ret: Ptr<string>, matcher: Ptr<U>) {
        rt::object!(listener = StringMatchResultListener::construct());
        matcher.cast::<MatcherBase<Ptr<T>, T>>().describe_to(listener.stream());
        listener.str(ret);
    }

    #[inline]
    pub unsafe fn describe_negation(&self, ret: Ptr<string>, matcher: Ptr<U>) {
        rt::object!(listener = StringMatchResultListener::construct());
        matcher.cast::<MatcherBase<Ptr<T>, T>>().describe_negation_to(listener.stream());
        listener.str(ret);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyOfMatcherImplVtable<T, U = TryAbortResult> {
    pub destroy: unsafe fn(*mut AnyOfMatcherImpl<Ptr<U>, T>),
    pub delete: unsafe fn(*mut AnyOfMatcherImpl<Ptr<U>, T>),
    pub describe_to: unsafe fn(*const AnyOfMatcherImpl<Ptr<U>, T>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const AnyOfMatcherImpl<Ptr<U>, T>, *mut ostream),
    pub match_and_explain: unsafe fn(*const AnyOfMatcherImpl<Ptr<U>, T>, *const U, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
rt::forward!(AnyOfMatcherImpl<Ptr<i32>, Matcher<Ptr<i32>, i32>> as NewWithMatchers<i32, i32>: new(matchers: Ptr<VectorI32Matcher>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(AnyOfMatcherImpl<Ptr<TryAbortResult>> as NewWithMatchers<TryAbortResult, TryAbortResult>: new(matchers: Ptr<VectorTryAbortResult>) -> Self = Self::new);
#[cfg(feature = "unittests")]
rt::forward!(AnyOfMatcherImpl<Ptr<Ptr<Node>>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>> as NewWithMatchers<Ptr<Node>, Ptr<Node>>: new(matchers: Ptr<VectorNodeMatcher_2>) -> Self = Self::new);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> DescribeTo<()> for AnyOfMatcherImpl<Ptr<T>, U> {
    #[inline(always)]
    unsafe fn describe_to(&self, os: Ptr<ostream>) { AnyOfMatcherImpl::<Ptr<T>, U>::describe_to(self, os) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> MatchAndExplain<Ptr<T>> for AnyOfMatcherImpl<Ptr<T>, U> {
    #[inline(always)]
    unsafe fn match_and_explain(&self, x: Ptr<T>, listener: Ptr<MatchResultListener>) -> bool {
        AnyOfMatcherImpl::<Ptr<T>, U>::match_and_explain(self, x, listener)
    }
}

/// For implementing ASSERT_THAT() and EXPECT_THAT().  The template
/// argument M must be a type that can be converted to a matcher.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PredicateFormatterFromMatcher<M> {
    pub matcher: M,
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> PredicateFormatterFromMatcher<Matcher<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self)
    where
        MatcherBase<T>: gtest_matchers::Destroy,
    {
        self.matcher.destroy();
    }

    /// This template () operator allows a PredicateFormatterFromMatcher
    /// object to act as a predicate-formatter suitable for using with
    /// Google Test's EXPECT_PRED_FORMAT1() macro.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call<T_2: Copy>(&self, ret: Ptr<AssertionResult>, value_text: Ptr<i8>, x: Ptr<T_2>)
    where
        Matcher<Ptr<T_2>, T_2>: rt::Destroy + ConstructMatcherInterface<T_2>,
        MatcherCastImplImpl<Ptr<T_2>, Matcher<T>>: NewWithSourceMatcher<T>,
        Ptr<T_2>: MatchPrintAndExplain<Matcher<Ptr<T_2>, T_2>>,
    {
        // We convert matcher to a Matcher<const T&> *now* instead of
        // when the PredicateFormatterFromMatcher object was constructed,
        // as matcher may be polymorphic (e.g. NotNull()) and we won't
        // know which type to instantiate it to until we actually see the
        // type of x here.
        //
        // We write safe_matcher_cast<const T&>(matcher) instead of
        // Matcher<const T&>(matcher), as the latter won't compile when
        // matcher has type Matcher<T> (e.g. An<int>()).
        // We don't write matcher_cast<const T&> either, as that allows
        // potentially unsafe downcasting of the matcher argument.
        rt::object!(Matcher<Ptr<T_2>, T_2>, mut matcher = safe_matcher_cast_matcher::<T, T_2, T_2, MatcherCastImplMatcher_2<Ptr<T_2>, Matcher<T>>>(self.matcher.p()));
        // The expected path here is that the matcher should match (i.e. that most
        // tests pass) so optimize for this case.
        if matcher.matches(x) {
            assertion_success(ret);
            return;
        }
        rt::object!(ss = stringstream::construct());
        print_str(
            print_str(
                print_str(
                    print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"Value of: ".p()),
                    value_text,
                ),
                c"\n".p(),
            ),
            c"Expected: ".p(),
        );
        matcher.describe_to(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
        // Rerun the matcher to "PrintAndExplain" the failure.
        rt::object!(listener = StringMatchResultListener::construct());
        if <Ptr<T_2> as MatchPrintAndExplain<Matcher<Ptr<T_2>, T_2>>>::match_print_and_explain(
            x,
            matcher.p(),
            listener.cast(),
        ) {
            print_str(
                ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"\n  The matcher failed on the initial attempt; but passed when rerun to generate the explanation."
                    .p(),
            );
        }
        {
            rt::temp!(t, string);
            print_string(
                print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n  Actual: ".p()),
                {
                    listener.str(t.p());
                    t.live()
                },
            );
        }
        rt::object!(AssertionResult, t = assertion_failure());
        rt::temp!(t_2, string);
        ret.construct_copy(t.shl::<string>({
            ss.str(t_2.p());
            t_2.live()
        }));
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> PredicateFormatterFromMatcher<PolymorphicMatcher<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self)
    where
        PolymorphicMatcher<T>: Destroy,
    {
        <PolymorphicMatcher<T> as Destroy>::destroy(&self.matcher);
    }
}

impl<T: Copy> PredicateFormatterFromMatcher<ElementsAreArrayMatcher<T>> {
    #[inline]
    pub unsafe fn destroy(&self) { self.matcher.destroy(); }
}

pub type PredicateFormatterFromMatcherI32 = PredicateFormatterFromMatcher<ElementsAreMatcher<tuple<i32, i32, i32>>>;

#[cfg(feature = "unittests")]
pub type PredicateFormatterFromMatcherNodeElementsAreMatcher =
    PredicateFormatterFromMatcher<ElementsAreMatcher<tuple<Ptr<Node>, Ptr<Node>, Ptr<Node>>>>;

#[cfg(feature = "unittests")]
pub type PredicateFormatterFromMatcherNodeUnorderedElementsAreMatcher =
    PredicateFormatterFromMatcher<UnorderedElementsAreMatcher<tuple<Ptr<Node>, Ptr<Node>, Ptr<Node>>>>;

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

impl<M: Copy> PredicateFormatterFromMatcher<M> {
    #[inline]
    pub unsafe fn new(m: M) -> Self { Self { matcher: m } }

    #[inline]
    pub unsafe fn new_2(m: Ptr<M>) -> Self
    where
        M: NewWithZone<Ptr<M>, false, (), (), (), false>,
    {
        Self { matcher: <M as NewWithZone<Ptr<M>, false, (), (), (), false>>::new(m) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_3<T: Copy, const N: bool>(&self, ret: Ptr<AssertionResult>, value_text: Ptr<i8>, x: Ptr<T>)
    where
        Matcher<Ptr<T>, T>: rt::Destroy,
        MatcherCastImpl<Ptr<T>, M>: CastImpl<Matcher<Ptr<T>, T>, M, N, (), (), 0>,
        Ptr<T>: MatchPrintAndExplain<Matcher<Ptr<T>, T>>,
    {
        // We convert matcher to a Matcher<const T&> *now* instead of
        // when the PredicateFormatterFromMatcher object was constructed,
        // as matcher may be polymorphic (e.g. NotNull()) and we won't
        // know which type to instantiate it to until we actually see the
        // type of x here.
        //
        // We write safe_matcher_cast<const T&>(matcher) instead of
        // Matcher<const T&>(matcher), as the latter won't compile when
        // matcher has type Matcher<T> (e.g. An<int>()).
        // We don't write matcher_cast<const T&> either, as that allows
        // potentially unsafe downcasting of the matcher argument.
        rt::object!(Matcher<Ptr<T>, T>, mut matcher = safe_matcher_cast::<M, Matcher<Ptr<T>, T>, M, T, N, (), (), 0>(self.matcher));
        // The expected path here is that the matcher should match (i.e. that most
        // tests pass) so optimize for this case.
        if matcher.matches(x) {
            assertion_success(ret);
            return;
        }
        rt::object!(ss = stringstream::construct());
        print_str(
            print_str(
                print_str(
                    print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"Value of: ".p()),
                    value_text,
                ),
                c"\n".p(),
            ),
            c"Expected: ".p(),
        );
        matcher.describe_to(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
        // Rerun the matcher to "PrintAndExplain" the failure.
        rt::object!(listener = StringMatchResultListener::construct());
        if <Ptr<T> as MatchPrintAndExplain<Matcher<Ptr<T>, T>>>::match_print_and_explain(
            x,
            matcher.p(),
            listener.cast(),
        ) {
            print_str(
                ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"\n  The matcher failed on the initial attempt; but passed when rerun to generate the explanation."
                    .p(),
            );
        }
        {
            rt::temp!(t, string);
            print_string(
                print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n  Actual: ".p()),
                {
                    listener.str(t.p());
                    t.live()
                },
            );
        }
        rt::object!(AssertionResult, t = assertion_failure());
        rt::temp!(t_2, string);
        ret.construct_copy(t.shl::<string>({
            ss.str(t_2.p());
            t_2.live()
        }));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_string<const N: bool>(&self, ret: Ptr<AssertionResult>, value_text: Ptr<i8>, x: Ptr<string>)
    where
        MatcherCastImpl<Ptr<string>, M>: CastImpl<MatcherString, Ptr<M>, N, (), (), 0>,
    {
        // We convert matcher to a Matcher<const T&> *now* instead of
        // when the PredicateFormatterFromMatcher object was constructed,
        // as matcher may be polymorphic (e.g. NotNull()) and we won't
        // know which type to instantiate it to until we actually see the
        // type of x here.
        //
        // We write safe_matcher_cast<const T&>(matcher) instead of
        // Matcher<const T&>(matcher), as the latter won't compile when
        // matcher has type Matcher<T> (e.g. An<int>()).
        // We don't write matcher_cast<const T&> either, as that allows
        // potentially unsafe downcasting of the matcher argument.
        rt::object!(MatcherString, mut matcher = safe_matcher_cast::<M, MatcherString, Ptr<M>, string, N, (), (), 0>(self.matcher.p()));
        // The expected path here is that the matcher should match (i.e. that most
        // tests pass) so optimize for this case.
        if matcher.matches(x) {
            assertion_success(ret);
            return;
        }
        rt::object!(ss = stringstream::construct());
        print_str(
            print_str(
                print_str(
                    print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"Value of: ".p()),
                    value_text,
                ),
                c"\n".p(),
            ),
            c"Expected: ".p(),
        );
        matcher.describe_to(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
        // Rerun the matcher to "PrintAndExplain" the failure.
        rt::object!(listener = StringMatchResultListener::construct());
        if match_print_and_explain_string(x, matcher.p(), listener.cast()) {
            print_str(
                ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"\n  The matcher failed on the initial attempt; but passed when rerun to generate the explanation."
                    .p(),
            );
        }
        {
            rt::temp!(t, string);
            print_string(
                print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n  Actual: ".p()),
                {
                    listener.str(t.p());
                    t.live()
                },
            );
        }
        rt::object!(AssertionResult, t = assertion_failure());
        rt::temp!(t_2, string);
        ret.construct_copy(t.shl::<string>({
            ss.str(t_2.p());
            t_2.live()
        }));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_2<T: Copy, U: Copy, V: Copy, const N: usize>(
        &self,
        ret: Ptr<AssertionResult>,
        value_text: Ptr<i8>,
        x: Ptr<T>,
    ) where
        Matcher<Ptr<T>, T>: rt::Destroy,
        MatcherCastImpl<Ptr<T>, M>: CastImpl<Matcher<Ptr<T>, T>, Ptr<M>, false, U, V, N>,
        Ptr<T>: MatchPrintAndExplain<Matcher<Ptr<T>, T>>,
    {
        // We convert matcher to a Matcher<const T&> *now* instead of
        // when the PredicateFormatterFromMatcher object was constructed,
        // as matcher may be polymorphic (e.g. NotNull()) and we won't
        // know which type to instantiate it to until we actually see the
        // type of x here.
        //
        // We write safe_matcher_cast<const T&>(matcher) instead of
        // Matcher<const T&>(matcher), as the latter won't compile when
        // matcher has type Matcher<T> (e.g. An<int>()).
        // We don't write matcher_cast<const T&> either, as that allows
        // potentially unsafe downcasting of the matcher argument.
        rt::object!(Matcher<Ptr<T>, T>, mut matcher = safe_matcher_cast::<M, Matcher<Ptr<T>, T>, Ptr<M>, T, false, U, V, N>(self.matcher.p()));
        // The expected path here is that the matcher should match (i.e. that most
        // tests pass) so optimize for this case.
        if matcher.matches(x) {
            assertion_success(ret);
            return;
        }
        rt::object!(ss = stringstream::construct());
        print_str(
            print_str(
                print_str(
                    print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"Value of: ".p()),
                    value_text,
                ),
                c"\n".p(),
            ),
            c"Expected: ".p(),
        );
        matcher.describe_to(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
        // Rerun the matcher to "PrintAndExplain" the failure.
        rt::object!(listener = StringMatchResultListener::construct());
        if <Ptr<T> as MatchPrintAndExplain<Matcher<Ptr<T>, T>>>::match_print_and_explain(
            x,
            matcher.p(),
            listener.cast(),
        ) {
            print_str(
                ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"\n  The matcher failed on the initial attempt; but passed when rerun to generate the explanation."
                    .p(),
            );
        }
        {
            rt::temp!(t, string);
            print_string(
                print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n  Actual: ".p()),
                {
                    listener.str(t.p());
                    t.live()
                },
            );
        }
        rt::object!(AssertionResult, t = assertion_failure());
        rt::temp!(t_2, string);
        ret.construct_copy(t.shl::<string>({
            ss.str(t_2.p());
            t_2.live()
        }));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_i32<const N: usize>(&self, ret: Ptr<AssertionResult>, value_text: Ptr<i8>, x: Ptr<span<i32>>)
    where
        MatcherCastImpl<Ptr<span<i32>>, M>: CastImpl<MatcherI32Span, Ptr<M>, false, (), (), N>,
    {
        // We convert matcher to a Matcher<const T&> *now* instead of
        // when the PredicateFormatterFromMatcher object was constructed,
        // as matcher may be polymorphic (e.g. NotNull()) and we won't
        // know which type to instantiate it to until we actually see the
        // type of x here.
        //
        // We write safe_matcher_cast<const T&>(matcher) instead of
        // Matcher<const T&>(matcher), as the latter won't compile when
        // matcher has type Matcher<T> (e.g. An<int>()).
        // We don't write matcher_cast<const T&> either, as that allows
        // potentially unsafe downcasting of the matcher argument.
        rt::object!(MatcherI32Span, mut matcher = safe_matcher_cast::<M, MatcherI32Span, Ptr<M>, span<i32>, false, (), (), N>(self.matcher.p()));
        // The expected path here is that the matcher should match (i.e. that most
        // tests pass) so optimize for this case.
        if matcher.matches(x) {
            assertion_success(ret);
            return;
        }
        rt::object!(ss = stringstream::construct());
        print_str(
            print_str(
                print_str(
                    print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"Value of: ".p()),
                    value_text,
                ),
                c"\n".p(),
            ),
            c"Expected: ".p(),
        );
        matcher.describe_to(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
        // Rerun the matcher to "PrintAndExplain" the failure.
        rt::object!(listener = StringMatchResultListener::construct());
        if match_print_and_explain::<_, _, UniversalPrinter>(x, matcher.p(), listener.cast()) {
            print_str(
                ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                c"\n  The matcher failed on the initial attempt; but passed when rerun to generate the explanation."
                    .p(),
            );
        }
        {
            rt::temp!(t, string);
            print_string(
                print_str(ss.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"\n  Actual: ".p()),
                {
                    listener.str(t.p());
                    t.live()
                },
            );
        }
        rt::object!(AssertionResult, t = assertion_failure());
        rt::temp!(t_2, string);
        ret.construct_copy(t.shl::<string>({
            ss.str(t_2.p());
            t_2.live()
        }));
    }
}

#[cfg(feature = "unittests")]
pub trait MatchPrintAndExplain<T>: Sized {
    unsafe fn match_print_and_explain(value: Self, matcher: Ptr<T>, listener: Ptr<MatchResultListener>) -> bool;
}

/// A helper function for converting a matcher to a predicate-formatter
/// without the user needing to explicitly write the type.  This is
/// used for implementing ASSERT_THAT() and EXPECT_THAT().
/// Implementation detail: 'matcher' is received by-value to force decaying.
#[inline]
pub unsafe fn make_predicate_formatter_from_matcher<M: Copy>(matcher: M) -> PredicateFormatterFromMatcher<M> {
    PredicateFormatterFromMatcher::new(matcher)
}

#[inline]
pub unsafe fn make_predicate_formatter_from_matcher_2<M: Copy>(
    ret: Ptr<PredicateFormatterFromMatcher<M>>,
    matcher: Ptr<M>,
) where
    M: rt::Destroy + NewWithZone<Ptr<M>, false, (), (), (), false>,
{
    *ret.m() = {
        PredicateFormatterFromMatcher::<M>::new_2(Ptr::to(
            &mut rt::scoped(<M as NewWithZone<Ptr<M>, false, (), (), (), false>>::new(matcher)).0,
        ))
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
rt::derives!([T: Copy] FloatingEqMatcherImpl<T>, base: MatcherInterface<T>);

#[cfg(feature = "unittests")]
impl<T: Copy> FloatingEqMatcherImpl<T> {
    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        // os->precision() returns the previously set precision, which we
        // store to restore the ostream to its original configuration
        // after outputting.
        let old_precision = rt::virtual_base::<ostream, ios_base>(os, -3).precision_with_prec((15i32 + 2) as isize);
        if Double::new(self.expected).is_nan() {
            if self.nan_eq_nan {
                print_str(os, c"is NaN".p());
            } else {
                print_str(os, c"never matches".p());
            }
        } else {
            print_str(os, c"is approximately ".p()).shl_f64(self.expected);
            if self.has_max_abs_error() {
                print_str(print_str(os, c" (absolute error <= ".p()).shl_f64(self.max_abs_error), c")".p());
            }
        }
        rt::virtual_base::<ostream, ios_base>(os, -3).precision_with_prec(old_precision);
    }

    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) {
        // As before, get original precision.
        let old_precision = rt::virtual_base::<ostream, ios_base>(os, -3).precision_with_prec((15i32 + 2) as isize);
        if Double::new(self.expected).is_nan() {
            if self.nan_eq_nan {
                print_str(os, c"isn't NaN".p());
            } else {
                print_str(os, c"is anything".p());
            }
        } else {
            print_str(os, c"isn't approximately ".p()).shl_f64(self.expected);
            if self.has_max_abs_error() {
                print_str(print_str(os, c" (absolute error > ".p()).shl_f64(self.max_abs_error), c")".p());
            }
        }
        // Restore original precision.
        rt::virtual_base::<ostream, ios_base>(os, -3).precision_with_prec(old_precision);
    }

    #[inline]
    pub unsafe fn has_max_abs_error(&self) -> bool { self.max_abs_error >= 0.0 }

    #[inline]
    pub unsafe fn destroy(&self) { MatcherInterface::<T>::destroy(self); }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatingEqMatcherImplVtable<T, U = T> {
    pub destroy: unsafe fn(*mut FloatingEqMatcherImpl<T>),
    pub delete: unsafe fn(*mut FloatingEqMatcherImpl<T>),
    pub describe_to: unsafe fn(*const FloatingEqMatcherImpl<T>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const FloatingEqMatcherImpl<T>, *mut ostream),
    pub match_and_explain: unsafe fn(*const FloatingEqMatcherImpl<T>, U, *mut MatchResultListener) -> bool,
    pub _of: PhantomData<T>,
}

#[cfg(feature = "unittests")]
rt::forward!(FloatingEqMatcherImpl<f64> as MatchAndExplain<f64>: match_and_explain(&self, value: f64, listener: Ptr<MatchResultListener>) -> bool = Self::match_and_explain);

#[cfg(feature = "unittests")]
impl<T: Copy> DescribeTo<()> for FloatingEqMatcherImpl<T> {
    #[inline(always)]
    unsafe fn describe_to(&self, os: Ptr<ostream>) { FloatingEqMatcherImpl::<T>::describe_to(self, os) }
}

#[cfg(feature = "unittests")]
rt::forward!(FieldMatcher as gtest_matchers::NewCopy: new_copy(other: Ptr<FieldMatcher>) -> Self = Self::new_copy);

/// Holds the logic common to ContainsMatcherImpl and EachMatcherImpl.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuantifierMatcherImpl<Container> {
    pub base: MatcherInterface<Container>,
    pub inner_matcher: Matcher<Ptr<Ptr<Node>>, Ptr<Node>>,
    pub _of: PhantomData<Container>,
}

#[cfg(feature = "unittests")]
rt::derives!([Container: Copy] QuantifierMatcherImpl<Container>, base: MatcherInterface<Container>);

#[cfg(feature = "unittests")]
rt::forward!(QuantifierMatcherImpl<Ptr<NodeVector>> as Destroy_2: destroy(&self) = Self::destroy);
#[cfg(feature = "unittests")]
rt::forward!(QuantifierMatcherImpl<Ptr<NodeUses>> as Destroy_2: destroy(&self) = Self::destroy);

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuantifierMatcherImplVtable<T> {
    pub destroy: unsafe fn(*mut QuantifierMatcherImpl<Ptr<T>>),
    pub delete: unsafe fn(*mut QuantifierMatcherImpl<Ptr<T>>),
    pub describe_to: unsafe fn(*const QuantifierMatcherImpl<Ptr<T>>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const QuantifierMatcherImpl<Ptr<T>>, *mut ostream),
    pub match_and_explain: unsafe fn(*const QuantifierMatcherImpl<Ptr<T>>, *const T, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
rt::forward!(QuantifierMatcherImpl<Ptr<NodeVector>> as MatchAndExplainImpl<NodeVector>: match_and_explain_impl(&self, all_elements_should_match: bool, container: Ptr<NodeVector>, listener: Ptr<MatchResultListener>) -> bool = Self::match_and_explain_impl);
#[cfg(feature = "unittests")]
rt::forward!(QuantifierMatcherImpl<Ptr<NodeUses>> as MatchAndExplainImpl<NodeUses>: match_and_explain_impl(&self, all_elements_should_match: bool, container: Ptr<NodeUses>, listener: Ptr<MatchResultListener>) -> bool = Self::match_and_explain_impl);

pub trait Destroy_2: Sized {
    unsafe fn destroy(&self);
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
rt::derives!([Container: Copy] ContainsMatcherImpl<Container>, base: QuantifierMatcherImpl<Container>);

#[cfg(feature = "unittests")]
impl<T: Copy> ContainsMatcherImpl<Ptr<T>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        QuantifierMatcherImpl<Ptr<T>>: Destroy_2,
    {
        <QuantifierMatcherImpl<Ptr<T>> as Destroy_2>::destroy(self);
    }

    /// Describes what this matcher does.
    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        print_str(os, c"contains at least one element that ".p());
        self.inner_matcher.describe_to(os);
    }

    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) {
        print_str(os, c"doesn't contain any element that ".p());
        self.inner_matcher.describe_to(os);
    }

    #[inline]
    pub unsafe fn match_and_explain(&self, container: Ptr<T>, listener: Ptr<MatchResultListener>) -> bool
    where
        QuantifierMatcherImpl<Ptr<T>>: MatchAndExplainImpl<T>,
    {
        <QuantifierMatcherImpl<Ptr<T>> as MatchAndExplainImpl<T>>::match_and_explain_impl(
            self, false, container, listener,
        )
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainsMatcherImplVtable<T> {
    pub destroy: unsafe fn(*mut ContainsMatcherImpl<Ptr<T>>),
    pub delete: unsafe fn(*mut ContainsMatcherImpl<Ptr<T>>),
    pub describe_to: unsafe fn(*const ContainsMatcherImpl<Ptr<T>>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const ContainsMatcherImpl<Ptr<T>>, *mut ostream),
    pub match_and_explain: unsafe fn(*const ContainsMatcherImpl<Ptr<T>>, *const T, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
rt::forward!(ContainsMatcherImpl<Ptr<NodeVector>> as ConstructWithInnerMatcher: construct(&self, inner_matcher: Ptr<Node>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(ContainsMatcherImpl<Ptr<NodeUses>> as ConstructWithInnerMatcher: construct(&self, inner_matcher: Ptr<Node>) = Self::construct);

#[cfg(feature = "unittests")]
impl<T: Copy> DescribeTo<()> for ContainsMatcherImpl<Ptr<T>> {
    #[inline(always)]
    unsafe fn describe_to(&self, os: Ptr<ostream>) { ContainsMatcherImpl::<Ptr<T>>::describe_to(self, os) }
}

#[cfg(feature = "unittests")]
pub trait MatchAndExplainImpl<T>: Sized {
    unsafe fn match_and_explain_impl(
        &self,
        all_elements_should_match: bool,
        container: Ptr<T>,
        listener: Ptr<MatchResultListener>,
    ) -> bool;
}

#[cfg(feature = "unittests")]
impl<T: Copy> MatchAndExplain<Ptr<T>> for ContainsMatcherImpl<Ptr<T>>
where
    QuantifierMatcherImpl<Ptr<T>>: MatchAndExplainImpl<T>,
{
    #[inline(always)]
    unsafe fn match_and_explain(&self, container: Ptr<T>, listener: Ptr<MatchResultListener>) -> bool {
        ContainsMatcherImpl::<Ptr<T>>::match_and_explain(self, container, listener)
    }
}

#[cfg(feature = "unittests")]
impl ContainsMatcher {
    #[inline]
    pub unsafe fn to_matcher<T: Copy>(self, ret: Ptr<Matcher<Ptr<T>, T>>)
    where
        Matcher<Ptr<T>, T>: Construct<T>,
        ContainsMatcherImpl<Ptr<T>>: ConstructWithInnerMatcher,
    {
        // NOLINT
        <Matcher<Ptr<T>, T> as Construct<T>>::construct(
            &ret,
            ({
                let p =
                    rt::operator_new(size_of::<ContainsMatcherImpl<Ptr<T>>>()).cast::<ContainsMatcherImpl<Ptr<T>>>();
                <ContainsMatcherImpl<Ptr<T>> as ConstructWithInnerMatcher>::construct(&p, self.inner_matcher);
                p
            })
            .base
            .base
            .p(),
        );
    }
}

#[cfg(feature = "unittests")]
pub trait ConstructWithInnerMatcher: Sized {
    unsafe fn construct(&self, inner_matcher: Ptr<Node>);
}

#[cfg(feature = "unittests")]
pub trait Construct<T>: Sized {
    unsafe fn construct(&self, impl_: Ptr<MatcherInterface<Ptr<T>>>);
}

/// Implements elements_are() and elements_are_array().
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsAreMatcherImpl<Container, T = Matcher<Ptr<i32>, i32>> {
    pub base: MatcherInterface<Container>,
    pub matchers: vector<T, allocator<T>>,
    pub _of: PhantomData<Container>,
}

#[cfg(feature = "unittests")]
rt::derives!([Container: Copy, T: Copy] ElementsAreMatcherImpl<Container, T>, base: MatcherInterface<Container>);

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImplString = ElementsAreMatcherImpl<Ptr<vector<string, allocator<string>>>, MatcherString>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImplU8 = ElementsAreMatcherImpl<Ptr<vector<u8, allocator<u8>>>, Matcher<Ptr<u8>, u8>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImplU16 = ElementsAreMatcherImpl<Ptr<vector<u16, allocator<u16>>>, Matcher<Ptr<u16>, u16>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImplU32 = ElementsAreMatcherImpl<Ptr<[u32; 4]>, Matcher<Ptr<u32>, u32>>;

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ElementsAreMatcherImpl<Ptr<T>, U> {
    /// Describes what this matcher does.
    #[inline]
    pub unsafe fn describe_to<V: Copy>(&self, os: Ptr<ostream>) {
        if self.count() == 0 {
            print_str(os, c"is empty".p());
        } else if self.count() == 1 {
            print_str(os, c"has 1 element that ".p());
            self.matchers.index(0).cast::<MatcherBase<Ptr<V>, V>>().describe_to(os);
        } else {
            {
                let a = print_str(os, c"has ".p());
                rt::object!(Message, t = Self::elements(self.count()));
                print_str(print_message(a, t), c" where\n".p());
            }
            let mut i: usize = 0;
            while i != self.count() {
                print_str(print_str(os, c"element #".p()).shl_usize(i), c" ".p());
                self.matchers.index(i).cast::<MatcherBase<Ptr<V>, V>>().describe_to(os);
                if i.wrapping_add(1) < self.count() {
                    print_str(os, c",\n".p());
                }
                i = i.wrapping_add(1);
            }
        }
    }

    /// Describes what the negation of this matcher does.
    #[inline]
    pub unsafe fn describe_negation_to<V: Copy>(&self, os: Ptr<ostream>) {
        if self.count() == 0 {
            print_str(os, c"isn't empty".p());
            return;
        }
        {
            let a = print_str(os, c"doesn't have ".p());
            rt::object!(Message, t = Self::elements(self.count()));
            print_str(print_message(a, t), c", or\n".p());
        }
        let mut i: usize = 0;
        while i != self.count() {
            print_str(print_str(os, c"element #".p()).shl_usize(i), c" ".p());
            self.matchers.index(i).cast::<MatcherBase<Ptr<V>, V>>().describe_negation_to(os);
            if i.wrapping_add(1) < self.count() {
                print_str(os, c", or\n".p());
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn elements(ret: Ptr<Message>, count: usize) {
        *ret.m() = {
            rt::object!(t = Message::construct());
            Message::new_copy(t.shl(count).shl_4(if count == 1 { c" element".p() } else { c" elements".p() }))
        };
    }

    #[inline]
    pub unsafe fn count(&self) -> usize { self.matchers.size() }
}

#[cfg(feature = "unittests")]
impl ElementsAreMatcherImpl<Ptr<span<i32>>> {
    #[inline]
    pub unsafe fn match_and_explain(&self, container: Ptr<span<i32>>, listener: Ptr<MatchResultListener>) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = listener.is_interested();
        // explanations[i] is the explanation of the element at index i.
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(self.count()));
        let stl_container = container;
        let it = stl_container.begin();
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while !eq_wrap_iter(it, stl_container.end()) && exam_pos != self.count() {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = self.matchers.index(exam_pos).match_and_explain(it.deref(), s.cast());
                rt::object!(string, t = s.str());
                explanations.index_mut(exam_pos).assign_move(t);
            } else {
                match_ = self.matchers.index(exam_pos).matches(it.deref());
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
            it.inc();
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while !eq_wrap_iter(it, stl_container.end()) {
            actual_count = actual_count.wrapping_add(1);
            it.inc();
        }
        if actual_count != self.count() {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                rt::temp!(t, Message);
                listener.shl_i8::<11>(Ptr::new(rt::literal(b"which has \0"))).shl_2::<Message>({
                    Self::elements(t.p(), actual_count);
                    t.live()
                });
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let unmatched_it = stl_container.begin();
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    unmatched_it.inc();
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    rt::temp!(t, string);
                    listener
                        .shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0")))
                        .shl(exam_pos.p())
                        .shl_i8::<3>(Ptr::new(rt::literal(b" (\0")))
                        .shl_string({
                            print_to_string_2(t.p(), unmatched_it.deref());
                            t.live()
                        })
                        .shl_i8::<3>(Ptr::new(rt::literal(b") \0")));
                }
                self.matchers.index(exam_pos).describe_negation_to(listener.stream());
                print_if_not_empty(explanations.index_mut(exam_pos), listener.stream());
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != self.count() {
                let s = explanations.index_mut(i);
                if !s.empty() {
                    if reason_printed {
                        listener.shl_i8::<7>(Ptr::new(rt::literal(b",\nand \0")));
                    }
                    listener
                        .shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0")))
                        .shl(i.p())
                        .shl_i8::<11>(Ptr::new(rt::literal(b" matches, \0")))
                        .shl_string(s);
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> ElementsAreMatcherImpl<Ptr<vector<T, allocator<T>>>, Matcher<Ptr<T>, T>> {
    #[inline]
    pub unsafe fn match_and_explain(
        &self,
        container: Ptr<vector<T, allocator<T>>>,
        listener: Ptr<MatchResultListener>,
    ) -> bool
    where
        ostream: Shl<T>,
    {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = listener.is_interested();
        // explanations[i] is the explanation of the element at index i.
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(self.count()));
        let stl_container = container;
        let it = stl_container.begin();
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while !eq_wrap_iter(it, stl_container.end()) && exam_pos != self.count() {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = self.matchers.index(exam_pos).match_and_explain(it.deref(), s.cast());
                rt::object!(string, t = s.str());
                explanations.index_mut(exam_pos).assign_move(t);
            } else {
                match_ = self.matchers.index(exam_pos).matches(it.deref());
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
            it.inc();
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while !eq_wrap_iter(it, stl_container.end()) {
            actual_count = actual_count.wrapping_add(1);
            it.inc();
        }
        if actual_count != self.count() {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                rt::temp!(t, Message);
                listener.shl_i8::<11>(Ptr::new(rt::literal(b"which has \0"))).shl_2::<Message>({
                    Self::elements(t.p(), actual_count);
                    t.live()
                });
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let unmatched_it = stl_container.begin();
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    unmatched_it.inc();
                    i = i.wrapping_add(1);
                }
                // If the array is long or the elements' print-out is large, it may be
                // hard for the user to find the mismatched element and its
                // corresponding matcher description. Therefore we print the index, the
                // value of the mismatched element, and the corresponding matcher
                // description to ease debugging.
                {
                    rt::temp!(t, string);
                    MatchResultListener::shl::<usize>(
                        &listener.shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0"))),
                        exam_pos.p(),
                    )
                    .shl_i8::<3>(Ptr::new(rt::literal(b" (\0")))
                    .shl_string({
                        print_to_string_2(t.p(), unmatched_it.deref());
                        t.live()
                    })
                    .shl_i8::<3>(Ptr::new(rt::literal(b") \0")));
                }
                self.matchers.index(exam_pos).describe_negation_to(listener.stream());
                print_if_not_empty(explanations.index_mut(exam_pos), listener.stream());
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != self.count() {
                let s = explanations.index_mut(i);
                if !s.empty() {
                    if reason_printed {
                        listener.shl_i8::<7>(Ptr::new(rt::literal(b",\nand \0")));
                    }
                    MatchResultListener::shl::<usize>(
                        &listener.shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0"))),
                        i.p(),
                    )
                    .shl_i8::<11>(Ptr::new(rt::literal(b" matches, \0")))
                    .shl_string(s);
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

#[cfg(feature = "unittests")]
impl ElementsAreMatcherImpl<Ptr<Vector<i32>>> {
    #[inline]
    pub unsafe fn match_and_explain(&self, container: Ptr<Vector<i32>>, listener: Ptr<MatchResultListener>) -> bool {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = listener.is_interested();
        // explanations[i] is the explanation of the element at index i.
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(self.count()));
        let stl_container = container;
        let mut it = stl_container.begin();
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while it != stl_container.end() && exam_pos != self.count() {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = self.matchers.index(exam_pos).match_and_explain(it, s.cast());
                rt::object!(string, t = s.str());
                explanations.index_mut(exam_pos).assign_move(t);
            } else {
                match_ = self.matchers.index(exam_pos).matches(it);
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
        while it != stl_container.end() {
            actual_count = actual_count.wrapping_add(1);
            it = it.add(1);
        }
        if actual_count != self.count() {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                rt::temp!(t, Message);
                listener.shl_i8::<11>(Ptr::new(rt::literal(b"which has \0"))).shl_2::<Message>({
                    Self::elements(t.p(), actual_count);
                    t.live()
                });
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let mut unmatched_it = stl_container.begin();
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
                    listener
                        .shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0")))
                        .shl(exam_pos.p())
                        .shl_i8::<3>(Ptr::new(rt::literal(b" (\0")))
                        .shl_string({
                            print_to_string_2(t.p(), unmatched_it);
                            t.live()
                        })
                        .shl_i8::<3>(Ptr::new(rt::literal(b") \0")));
                }
                self.matchers.index(exam_pos).describe_negation_to(listener.stream());
                print_if_not_empty(explanations.index_mut(exam_pos), listener.stream());
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != self.count() {
                let s = explanations.index_mut(i);
                if !s.empty() {
                    if reason_printed {
                        listener.shl_i8::<7>(Ptr::new(rt::literal(b",\nand \0")));
                    }
                    listener
                        .shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0")))
                        .shl(i.p())
                        .shl_i8::<11>(Ptr::new(rt::literal(b" matches, \0")))
                        .shl_string(s);
                    reason_printed = true;
                }
                i = i.wrapping_add(1);
            }
        }
        true
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, const M: i32> ElementsAreMatcherImpl<Ptr<BitMask<T, N, M>>> {
    #[inline]
    pub unsafe fn match_and_explain(&self, container: Ptr<BitMask<T, N, M>>, listener: Ptr<MatchResultListener>) -> bool
    where
        BitMask<T, N, M>: Ne + End + TrailingZeros + Inc,
    {
        // To work with stream-like "containers", we must only walk
        // through the elements in one pass.

        let listener_interested = listener.is_interested();
        // explanations[i] is the explanation of the element at index i.
        rt::scoped!(vector<string, allocator<string>>, explanations = vector::<string, allocator<string>>::with_n(self.count()));
        let stl_container = container;
        let it = stl_container.begin();
        let mut exam_pos: usize = 0;
        let mut unmatched_found = false;
        // Go through the elements and matchers in pairs, until we reach
        // the end of either the elements or the matchers, or until we find a
        // mismatch.
        while <BitMask<T, N, M> as Ne>::ne(it, <BitMask<T, N, M> as End>::end(&stl_container))
            && exam_pos != self.count()
        {
            let match_: bool; // Does the current element match the current matcher?
            if listener_interested {
                rt::object!(s = StringMatchResultListener::construct());
                match_ = self.matchers.index(exam_pos).match_and_explain(Ptr::to(&mut it.deref()), s.cast());
                rt::object!(string, t = s.str());
                explanations.index_mut(exam_pos).assign_move(t);
            } else {
                match_ = self.matchers.index(exam_pos).matches(Ptr::to(&mut it.deref()));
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
            <BitMask<T, N, M> as Inc>::inc(&it);
            exam_pos = exam_pos.wrapping_add(1);
        }
        // If unmatched_found is true, exam_pos is the index of the mismatch.

        // Find how many elements the actual container has.  We avoid
        // calling size() s.t. this code works for stream-like "containers"
        // that don't define size().
        let mut actual_count = exam_pos;
        while <BitMask<T, N, M> as Ne>::ne(it, <BitMask<T, N, M> as End>::end(&stl_container)) {
            actual_count = actual_count.wrapping_add(1);
            <BitMask<T, N, M> as Inc>::inc(&it);
        }
        if actual_count != self.count() {
            // The element count doesn't match.  If the container is empty,
            // there's no need to explain anything as Google Mock already
            // prints the empty container.  Otherwise we just need to show
            // how many elements there actually are.
            if listener_interested && actual_count != 0 {
                rt::temp!(t, Message);
                listener.shl_i8::<11>(Ptr::new(rt::literal(b"which has \0"))).shl_2::<Message>({
                    Self::elements(t.p(), actual_count);
                    t.live()
                });
            }
            return false;
        }
        if unmatched_found {
            // The element count matches, but the exam_pos-th element doesn't match.
            if listener_interested {
                // Find the unmatched element.
                let unmatched_it = stl_container.begin();
                // We cannot call std::advance() on the iterator, as some users use
                // elements_are() with a "container" whose iterator is incompatible with
                // std::advance() (e.g. it may not have the difference_type member
                // type).
                let mut i: usize = 0;
                while i != exam_pos {
                    <BitMask<T, N, M> as Inc>::inc(&unmatched_it);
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
                    listener
                        .shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0")))
                        .shl(exam_pos.p())
                        .shl_i8::<3>(Ptr::new(rt::literal(b" (\0")))
                        .shl_string({
                            t = unmatched_it.deref();
                            print_to_string_2(t_2.p(), t.p());
                            t_2.live()
                        })
                        .shl_i8::<3>(Ptr::new(rt::literal(b") \0")));
                }
                self.matchers.index(exam_pos).describe_negation_to(listener.stream());
                print_if_not_empty(explanations.index_mut(exam_pos), listener.stream());
            }
            return false;
        }
        // Every element matches its expectation.  We need to explain why
        // (the obvious ones can be skipped).
        if listener_interested {
            let mut reason_printed = false;
            let mut i: usize = 0;
            while i != self.count() {
                let s = explanations.index_mut(i);
                if !s.empty() {
                    if reason_printed {
                        listener.shl_i8::<7>(Ptr::new(rt::literal(b",\nand \0")));
                    }
                    listener
                        .shl_i8::<16>(Ptr::new(rt::literal(b"whose element #\0")))
                        .shl(i.p())
                        .shl_i8::<11>(Ptr::new(rt::literal(b" matches, \0")))
                        .shl_string(s);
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
pub struct ElementsAreMatcherImplVtable<T, U> {
    pub destroy: unsafe fn(*mut ElementsAreMatcherImpl<Ptr<U>, T>),
    pub delete: unsafe fn(*mut ElementsAreMatcherImpl<Ptr<U>, T>),
    pub describe_to: unsafe fn(*const ElementsAreMatcherImpl<Ptr<U>, T>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const ElementsAreMatcherImpl<Ptr<U>, T>, *mut ostream),
    pub match_and_explain:
        unsafe fn(*const ElementsAreMatcherImpl<Ptr<U>, T>, *const U, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImplVtableI32Span = ElementsAreMatcherImplVtable<Matcher<Ptr<i32>, i32>, span<i32>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImplVtableI32Vector =
    ElementsAreMatcherImplVtable<Matcher<Ptr<i32>, i32>, vector<i32, allocator<i32>>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImplVtableString =
    ElementsAreMatcherImplVtable<MatcherString, vector<string, allocator<string>>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImplVtableU8 = ElementsAreMatcherImplVtable<Matcher<Ptr<u8>, u8>, vector<u8, allocator<u8>>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImplVtableU16 =
    ElementsAreMatcherImplVtable<Matcher<Ptr<u16>, u16>, vector<u16, allocator<u16>>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImplVtableU32Array = ElementsAreMatcherImplVtable<Matcher<Ptr<u32>, u32>, [u32; 4]>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImplVtableI32Vector_2 = ElementsAreMatcherImplVtable<Matcher<Ptr<i32>, i32>, Vector<i32>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImplVtableU32BitMask =
    ElementsAreMatcherImplVtable<Matcher<Ptr<i32>, i32>, BitMask<u32, 16>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImplVtableUsize = ElementsAreMatcherImplVtable<Matcher<Ptr<i32>, i32>, BitMask<usize, 8, 3>>;

#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<Ptr<span<i32>>> as NewWithFirstPtr<i32, __wrap_iter<Ptr<i32>>>: new(first: __wrap_iter<Ptr<i32>>, last: __wrap_iter<Ptr<i32>>) -> Self = Self::new_i32_span_ptr);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<Ptr<span<i32>>> as NewWithFirst<Matcher<Ptr<i32>, i32>, __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>>: new(first: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>, last: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>) -> Self = Self::new_i32_span_matcher);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<Ptr<vector<i32, allocator<i32>>>> as NewWithFirst<Matcher<Ptr<i32>, i32>, __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>>: new(first: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>, last: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>) -> Self = Self::new_i32_vector);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImplString as NewWithFirst<MatcherString, __wrap_iter<Ptr<MatcherString>>>: new(first: __wrap_iter<Ptr<MatcherString>>, last: __wrap_iter<Ptr<MatcherString>>) -> Self = Self::new_string);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImplU8 as NewWithFirstPtr<u8, __wrap_iter<Ptr<u8>>>: new(first: __wrap_iter<Ptr<u8>>, last: __wrap_iter<Ptr<u8>>) -> Self = Self::new_u8_str);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImplU8 as NewWithFirst<Matcher<Ptr<u8>, u8>, __wrap_iter<Ptr<Matcher<Ptr<u8>, u8>>>>: new(first: __wrap_iter<Ptr<Matcher<Ptr<u8>, u8>>>, last: __wrap_iter<Ptr<Matcher<Ptr<u8>, u8>>>) -> Self = Self::new_u8_u8);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImplU16 as NewWithFirstPtr<u16, __wrap_iter<Ptr<u16>>>: new(first: __wrap_iter<Ptr<u16>>, last: __wrap_iter<Ptr<u16>>) -> Self = Self::new_u16);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImplU32 as NewWithFirst<Matcher<Ptr<u32>, u32>, __wrap_iter<Ptr<Matcher<Ptr<u32>, u32>>>>: new(first: __wrap_iter<Ptr<Matcher<Ptr<u32>, u32>>>, last: __wrap_iter<Ptr<Matcher<Ptr<u32>, u32>>>) -> Self = Self::new_u32_array);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<Ptr<Vector<i32>>> as NewWithFirstPtr<i32, __wrap_iter<Ptr<i32>>>: new(first: __wrap_iter<Ptr<i32>>, last: __wrap_iter<Ptr<i32>>) -> Self = Self::new_i32_vector_ptr);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<Ptr<Vector<i32>>> as NewWithFirst<Matcher<Ptr<i32>, i32>, __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>>: new(first: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>, last: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>) -> Self = Self::new_i32_vector_matcher);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<Ptr<BasicBlockVector>, Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>> as NewWithFirst<Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>, __wrap_iter<Ptr<Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>>>>: new(first: __wrap_iter<Ptr<Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>>>, last: __wrap_iter<Ptr<Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>>>) -> Self = Self::new_basic_block_vector);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<Ptr<BasicBlock>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>> as NewWithFirst<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, __wrap_iter<Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>>>: new(first: __wrap_iter<Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>>, last: __wrap_iter<Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>>) -> Self = Self::new_basic_block);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<Ptr<NodeInputs>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>> as NewWithFirst<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, __wrap_iter<Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>>>: new(first: __wrap_iter<Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>>, last: __wrap_iter<Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>>) -> Self = Self::new_node_inputs_matcher);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<Ptr<NodeInputs>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>> as NewWithFirstPtr<Ptr<Node>, __wrap_iter<Ptr<Ptr<Node>>>>: new(first: __wrap_iter<Ptr<Ptr<Node>>>, last: __wrap_iter<Ptr<Ptr<Node>>>) -> Self = Self::new_node_inputs_ptr);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<Ptr<NodeUses>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>> as NewWithFirst<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>, __wrap_iter<Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>>>: new(first: __wrap_iter<Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>>, last: __wrap_iter<Ptr<Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>>) -> Self = Self::new_node_uses);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<Ptr<BitMask<u32, 16>>> as NewWithFirst<Matcher<Ptr<i32>, i32>, __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>>: new(first: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>, last: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>) -> Self = Self::new_u32_bit_mask);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<Ptr<BitMask<usize, 8, 3>>> as NewWithFirst<Matcher<Ptr<i32>, i32>, __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>>: new(first: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>, last: __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>) -> Self = Self::new_usize);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy, V: Copy> DescribeTo<V> for ElementsAreMatcherImpl<Ptr<T>, U> {
    #[inline(always)]
    unsafe fn describe_to(&self, os: Ptr<ostream>) { ElementsAreMatcherImpl::<Ptr<T>, U>::describe_to::<V>(self, os) }
}

pub trait Inc: Sized {
    unsafe fn inc(&self) -> Ptr<Self>;
}

pub trait End: Sized {
    unsafe fn end(&self) -> Self;
}

pub trait Ne: Sized {
    unsafe fn ne(a: Self, b: Self) -> bool;
}

#[cfg(feature = "unittests")]
impl MatchAndExplain<Ptr<span<i32>>> for ElementsAreMatcherImpl<Ptr<span<i32>>> {
    #[inline(always)]
    unsafe fn match_and_explain(&self, container: Ptr<span<i32>>, listener: Ptr<MatchResultListener>) -> bool {
        <ElementsAreMatcherImpl<Ptr<span<i32>>>>::match_and_explain(self, container, listener)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> MatchAndExplain<Ptr<vector<T, allocator<T>>>>
    for ElementsAreMatcherImpl<Ptr<vector<T, allocator<T>>>, Matcher<Ptr<T>, T>>
where
    ostream: Shl<T>,
{
    #[inline(always)]
    unsafe fn match_and_explain(
        &self,
        container: Ptr<vector<T, allocator<T>>>,
        listener: Ptr<MatchResultListener>,
    ) -> bool {
        ElementsAreMatcherImpl::<Ptr<vector<T, allocator<T>>>, Matcher<Ptr<T>, T>>::match_and_explain(
            self, container, listener,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImplString as MatchAndExplain<Ptr<vector<string, allocator<string>>>>: match_and_explain(&self, container: Ptr<vector<string, allocator<string>>>, listener: Ptr<MatchResultListener>) -> bool = Self::match_and_explain);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImplU32 as MatchAndExplain<Ptr<[u32; 4]>>: match_and_explain(&self, container: Ptr<[u32; 4]>, listener: Ptr<MatchResultListener>) -> bool = Self::match_and_explain);

#[cfg(feature = "unittests")]
impl MatchAndExplain<Ptr<Vector<i32>>> for ElementsAreMatcherImpl<Ptr<Vector<i32>>> {
    #[inline(always)]
    unsafe fn match_and_explain(&self, container: Ptr<Vector<i32>>, listener: Ptr<MatchResultListener>) -> bool {
        <ElementsAreMatcherImpl<Ptr<Vector<i32>>>>::match_and_explain(self, container, listener)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<Ptr<BasicBlockVector>, Matcher<Ptr<Ptr<BasicBlock>>, Ptr<BasicBlock>>> as MatchAndExplain<Ptr<BasicBlockVector>>: match_and_explain(&self, container: Ptr<BasicBlockVector>, listener: Ptr<MatchResultListener>) -> bool = Self::match_and_explain);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<Ptr<BasicBlock>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>> as MatchAndExplain<Ptr<BasicBlock>>: match_and_explain(&self, container: Ptr<BasicBlock>, listener: Ptr<MatchResultListener>) -> bool = Self::match_and_explain);
#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcherImpl<Ptr<NodeInputs>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>> as MatchAndExplain<Ptr<NodeInputs>>: match_and_explain(&self, container: Ptr<NodeInputs>, listener: Ptr<MatchResultListener>) -> bool = Self::match_and_explain);

#[cfg(feature = "unittests")]
impl<T: Copy, const N: i32, const M: i32> MatchAndExplain<Ptr<BitMask<T, N, M>>>
    for ElementsAreMatcherImpl<Ptr<BitMask<T, N, M>>>
where
    BitMask<T, N, M>: Ne + End + TrailingZeros + Inc,
{
    #[inline(always)]
    unsafe fn match_and_explain(&self, container: Ptr<BitMask<T, N, M>>, listener: Ptr<MatchResultListener>) -> bool {
        <ElementsAreMatcherImpl<Ptr<BitMask<T, N, M>>>>::match_and_explain(self, container, listener)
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
    pub unsafe fn destroy(&self) { self.matched.destroy(); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(num_elements: usize, num_matchers: usize) -> Self {
        let mut this = Self { num_elements, num_matchers, matched: rt::room!(vector<i8, allocator<i8>>) };
        this.matched = vector::<i8, allocator<i8>>::with_n_and_value_2(
            this.num_elements.wrapping_mul(this.num_matchers),
            Ptr::to(&mut 0),
        );
        this
    }

    #[inline]
    pub unsafe fn lhs_size(&self) -> usize { self.num_elements }

    #[inline]
    pub unsafe fn rhs_size(&self) -> usize { self.num_matchers }

    #[inline]
    pub unsafe fn has_edge(&self, ilhs: usize, irhs: usize) -> bool {
        *self.matched.index(self.space_index(ilhs, irhs)) == 1
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn set_edge(&self, ilhs: usize, irhs: usize, b: bool) {
        *self.matched.index_mut(self.space_index(ilhs, irhs)).m() = if b { 1i32 } else { 0i32 } as i8;
    }

    #[inline]
    pub unsafe fn space_index(&self, ilhs: usize, irhs: usize) -> usize {
        ilhs.wrapping_mul(self.num_matchers).wrapping_add(irhs)
    }
}

#[cfg(feature = "unittests")]
impl rt::Destroy for MatchMatrix {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatchMatrix) { MatchMatrix::destroy(&*this) }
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
    pub matcher_describers: vector<Ptr<MatcherDescriberInterface>, allocator<Ptr<MatcherDescriberInterface>>>,
}

#[cfg(feature = "testing")]
impl UnorderedElementsAreMatcherImplBase {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self) { self.matcher_describers.destroy(); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(matcher_flags: UnorderedMatcherRequireFlags) -> Self {
        Self { match_flags: matcher_flags, matcher_describers: vector::new() }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn matcher_describers(
        &self,
    ) -> Ptr<vector<Ptr<MatcherDescriberInterface>, allocator<Ptr<MatcherDescriberInterface>>>> {
        self.matcher_describers.p()
    }

    #[inline]
    pub unsafe fn elements(ret: Ptr<Message>, n: usize) {
        *ret.m() = {
            rt::object!(t = Message::construct());
            Message::new_copy(t.shl(n).shl_i8_array::<9>(Ptr::new(rt::literal(b" element\0"))).shl_4(if n == 1 {
                Ptr::new(rt::EMPTY.as_ptr())
            } else {
                c"s".p()
            }))
        };
    }

    #[inline]
    pub unsafe fn match_flags(&self) -> UnorderedMatcherRequireFlags { self.match_flags }
}

/// Implements unordered_elements_are, unordered_elements_are_array, is_subset_of, and
/// IsSupersetOf.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedElementsAreMatcherImpl<Container, T = pair<UseCounterFeature, i32>> {
    pub base_matcher_interface: MatcherInterface<Container>,
    pub base_unordered_elements_are_matcher_impl_base: UnorderedElementsAreMatcherImplBase,
    pub matchers: vector<Matcher<Ptr<T>, T>, allocator<Matcher<Ptr<T>, T>>>,
    pub _of: PhantomData<Container>,
}

#[cfg(feature = "unittests")]
rt::derives!([Container: Copy, T: Copy] UnorderedElementsAreMatcherImpl<Container, T>, base_matcher_interface: MatcherInterface<Container>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> UnorderedElementsAreMatcherImpl<Ptr<T>, U> {
    /// Describes what this matcher does.
    #[inline]
    pub unsafe fn describe_to(&self, os: Ptr<ostream>) {
        self.base_unordered_elements_are_matcher_impl_base.describe_to_impl(os);
    }

    /// Describes what the negation of this matcher does.
    #[inline]
    pub unsafe fn describe_negation_to(&self, os: Ptr<ostream>) {
        self.base_unordered_elements_are_matcher_impl_base.describe_negation_to_impl(os);
    }
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedElementsAreMatcherImplVtable<
    T,
    U = map<UseCounterFeature, i32, less<UseCounterFeature>, allocator<T>>,
> {
    pub destroy: unsafe fn(*mut UnorderedElementsAreMatcherImpl<Ptr<U>, T>),
    pub delete: unsafe fn(*mut UnorderedElementsAreMatcherImpl<Ptr<U>, T>),
    pub describe_to: unsafe fn(*const UnorderedElementsAreMatcherImpl<Ptr<U>, T>, *mut ostream),
    pub describe_negation_to: unsafe fn(*const UnorderedElementsAreMatcherImpl<Ptr<U>, T>, *mut ostream),
    pub match_and_explain:
        unsafe fn(*const UnorderedElementsAreMatcherImpl<Ptr<U>, T>, *const U, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> DescribeTo<()> for UnorderedElementsAreMatcherImpl<Ptr<T>, U> {
    #[inline(always)]
    unsafe fn describe_to(&self, os: Ptr<ostream>) {
        UnorderedElementsAreMatcherImpl::<Ptr<T>, U>::describe_to(self, os)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(UnorderedElementsAreMatcherImpl<Ptr<MapI32UseCounterFeature>> as MatchAndExplain<Ptr<MapI32UseCounterFeature>>: match_and_explain(&self, container: Ptr<MapI32UseCounterFeature>, listener: Ptr<MatchResultListener>) -> bool = Self::match_and_explain);

/// Functor for use in TransformTuple.
/// Performs matcher_cast<Target> on an input argument of any type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastAndAppendTransform<Target> {
    pub _empty: u8,
    pub _of: PhantomData<Target>,
}

impl<T: Copy> CastAndAppendTransform<Ptr<T>> {
    #[inline]
    pub unsafe fn call<Arg: Copy, U: Copy, V: Copy>(self, ret: Ptr<U>, a: V)
    where
        MatcherCastImpl<Ptr<T>, Arg>: CastImpl<U, V, true, (), (), 0>,
    {
        matcher_cast::<_, _, MatcherCastImpl<Ptr<T>, Arg>, true, (), (), 0>(ret, a);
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
    pub unsafe fn to_matcher<const N: usize>(&self, ret: Ptr<Matcher<Ptr<NodeUses>, NodeUses>>)
    where
        TransformTupleValuesHelper<
            MatcherTuple,
            CastAndAppendTransform<Ptr<Ptr<Node>>>,
            back_insert_iterator<VectorNodeMatcher_2>,
        >: Run<Ptr<Node>, MatcherTuple, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>,
    {
        rt::scoped!(VectorNodeMatcher_2, matchers = VectorNodeMatcher_2::new());
        matchers.reserve_2(N);
        transform_tuple_values::<MatcherTuple, Ptr<Node>, Matcher<Ptr<Ptr<Node>>, Ptr<Node>>>(
            rt::zeroed!(CastAndAppendTransform<Ptr<Ptr<Node>>>),
            self.matchers.p(),
            back_inserter(matchers.p()),
        );
        ret.construct(
            ({
                let p = rt::operator_new(size_of::<UnorderedElementsAreMatcherImpl<Ptr<NodeUses>, Ptr<Node>>>())
                    .cast::<UnorderedElementsAreMatcherImpl<Ptr<NodeUses>, Ptr<Node>>>();
                p.construct(UnorderedMatcherRequire::EXACT_MATCH, matchers.begin_mut(), matchers.end_mut());
                p
            })
            .cast(),
        );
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
pub type ElementsAreMatcherNode = ElementsAreMatcher<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>;

impl<MatcherTuple: Copy> ElementsAreMatcher<MatcherTuple> {
    #[inline]
    pub unsafe fn new(args: MatcherTuple) -> Self { Self { matchers: args } }

    #[inline]
    pub unsafe fn new_2(args: Ptr<MatcherTuple>) -> Self { Self { matchers: *args } }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_matcher<T: Copy, U: Copy, const N: usize, V: Copy>(&self, ret: Ptr<Matcher<Ptr<T>, T>>)
    where
        __split_buffer<U>: rt::Destroy,
        vector<U, allocator<U>>: rt::Destroy,
        Ptr<U>: ConstructAtChunkSourceChunk<Ptr<U>, U, 0, 0, false> + DestroyAt<()>,
        TransformTupleValuesHelper<
            MatcherTuple,
            CastAndAppendTransform<Ptr<V>>,
            back_insert_iterator<vector<U, allocator<U>>>,
        >: Run<V, MatcherTuple, U>,
        Matcher<Ptr<T>, T>: Construct<T>,
        ElementsAreMatcherImpl<Ptr<T>, U>: NewWithFirst<U, __wrap_iter<Ptr<U>>>,
    {
        rt::scoped!(vector<U, allocator<U>>, matchers = vector::<U, allocator<U>>::new());
        matchers.reserve_2(N);
        transform_tuple_values::<MatcherTuple, V, U>(
            rt::zeroed::<CastAndAppendTransform<Ptr<V>>>(),
            self.matchers.p(),
            back_inserter(matchers.p()),
        );
        <Matcher<Ptr<T>, T> as Construct<T>>::construct(
            &ret,
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImpl<Ptr<T>, U>>())
                    .cast::<ElementsAreMatcherImpl<Ptr<T>, U>>(),
                <ElementsAreMatcherImpl<Ptr<T>, U> as NewWithFirst<U, __wrap_iter<Ptr<U>>>>::new(
                    matchers.begin_mut(),
                    matchers.end_mut(),
                ),
            )
            .cast(),
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_matcher_i32_span<const N: usize>(&self, ret: Ptr<MatcherI32Span>)
    where
        TransformTupleValuesHelper<
            MatcherTuple,
            CastAndAppendTransform<Ptr<i32>>,
            back_insert_iterator<VectorI32Matcher>,
        >: Run<i32, MatcherTuple, Matcher<Ptr<i32>, i32>>,
    {
        rt::scoped!(VectorI32Matcher, matchers = VectorI32Matcher::new());
        matchers.reserve_2(N);
        transform_tuple_values::<MatcherTuple, i32, Matcher<Ptr<i32>, i32>>(
            rt::zeroed!(CastAndAppendTransform<Ptr<i32>>),
            self.matchers.p(),
            back_inserter(matchers.p()),
        );
        ret.construct(
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImpl<Ptr<span<i32>>>>())
                    .cast::<ElementsAreMatcherImpl<Ptr<span<i32>>>>(),
                <ElementsAreMatcherImpl<Ptr<span<i32>>>>::new_i32_span_matcher_2(
                    matchers.begin_mut(),
                    matchers.end_mut(),
                ),
            )
            .cast(),
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl ElementsAreMatcher<tuple_0> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_matcher_bit_mask<T: Copy, const N: i32, const M: i32>(
        &self,
        ret: Ptr<Matcher<Ptr<BitMask<T, N, M>>, BitMask<T, N, M>>>,
    ) where
        Matcher<Ptr<BitMask<T, N, M>>, BitMask<T, N, M>>: Construct<BitMask<T, N, M>>,
        ElementsAreMatcherImpl<Ptr<BitMask<T, N, M>>>:
            NewWithFirst<Matcher<Ptr<i32>, i32>, __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>>,
    {
        rt::scoped!(VectorI32Matcher, matchers = VectorI32Matcher::new());
        matchers.reserve_2(0);
        <Matcher<Ptr<BitMask<T, N, M>>, BitMask<T, N, M>> as Construct<BitMask<T, N, M>>>::construct(
            &ret,
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImpl<Ptr<BitMask<T, N, M>>>>())
                    .cast::<ElementsAreMatcherImpl<Ptr<BitMask<T, N, M>>>>(),
                <ElementsAreMatcherImpl<Ptr<BitMask<T, N, M>>> as NewWithFirst<
                    Matcher<Ptr<i32>, i32>,
                    __wrap_iter<Ptr<Matcher<Ptr<i32>, i32>>>,
                >>::new(matchers.begin_mut(), matchers.end_mut()),
            )
            .cast(),
        );
    }
}

pub trait NewWithFirst<T, InputIter>: Sized {
    unsafe fn new(first: InputIter, last: InputIter) -> Self;
}

#[cfg(feature = "unittests")]
impl<T: Copy, MatcherTuple: Copy, U: Copy, const N: usize, V: Copy> ToMatcher_2<Matcher<Ptr<T>, T>, Ptr<T>, U, N, V>
    for ElementsAreMatcher<MatcherTuple>
where
    __split_buffer<U>: rt::Destroy,
    vector<U, allocator<U>>: rt::Destroy,
    Ptr<U>: ConstructAtChunkSourceChunk<Ptr<U>, U, 0, 0, false> + DestroyAt<()>,
    TransformTupleValuesHelper<
        MatcherTuple,
        CastAndAppendTransform<Ptr<V>>,
        back_insert_iterator<vector<U, allocator<U>>>,
    >: Run<V, MatcherTuple, U>,
    Matcher<Ptr<T>, T>: Construct<T>,
    ElementsAreMatcherImpl<Ptr<T>, U>: NewWithFirst<U, __wrap_iter<Ptr<U>>>,
{
    #[inline(always)]
    unsafe fn to_matcher(&self, ret: Ptr<Matcher<Ptr<T>, T>>) {
        ElementsAreMatcher::<MatcherTuple>::to_matcher::<T, U, N, V>(self, ret)
    }
}

#[cfg(feature = "unittests")]
impl<MatcherTuple: Copy, const N: usize> ToMatcher_2<MatcherI32Span, Ptr<span<i32>>, (), N, ()>
    for ElementsAreMatcher<MatcherTuple>
where
    TransformTupleValuesHelper<MatcherTuple, CastAndAppendTransform<Ptr<i32>>, back_insert_iterator<VectorI32Matcher>>:
        Run<i32, MatcherTuple, Matcher<Ptr<i32>, i32>>,
{
    #[inline(always)]
    unsafe fn to_matcher(&self, ret: Ptr<MatcherI32Span>) {
        ElementsAreMatcher::<MatcherTuple>::to_matcher_i32_span::<N>(self, ret)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementsAreMatcher<tuple<i32, i32, i32>> as ToMatcher_2<MatcherI32Vector, Ptr<Vector<i32>>, (), 0, ()>: to_matcher(&self, ret: Ptr<MatcherI32Vector>) = Self::to_matcher_i32_vector);
#[cfg(feature = "unittests")]
rt::forward!(UnorderedElementsAreArrayMatcher as NewWithZone<Ptr<UnorderedElementsAreArrayMatcher>, false, (), (), (), false>: new(other: Ptr<UnorderedElementsAreArrayMatcher>) -> Self = Self::new_move);

/// Implements elements_are_array().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsAreArrayMatcher<T> {
    pub matchers: vector<T, allocator<T>>,
}

impl<T: Copy> ElementsAreArrayMatcher<T> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self
    where
        VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
    {
        Self { matchers: vector::new_copy(other.matchers.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.matchers.destroy(); }

    #[inline]
    pub unsafe fn new<Iter: Copy>(first: Iter, last: Iter) -> Self
    where
        vector<T, allocator<T>>: NewWithFirstAndFirst<Iter>,
    {
        Self { matchers: <vector<T, allocator<T>> as NewWithFirstAndFirst<Iter>>::new(first, last) }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_matcher<U: Copy>(&self, ret: Ptr<Matcher<Ptr<U>, U>>)
    where
        Matcher<Ptr<U>, U>: Construct<U>,
        ElementsAreMatcherImpl<Ptr<U>, Matcher<Ptr<T>, T>>: NewWithFirstPtr<T, __wrap_iter<Ptr<T>>>,
    {
        <Matcher<Ptr<U>, U> as Construct<U>>::construct(
            &ret,
            rt::new_at(
                rt::operator_new(size_of::<ElementsAreMatcherImpl<Ptr<U>, Matcher<Ptr<T>, T>>>())
                    .cast::<ElementsAreMatcherImpl<Ptr<U>, Matcher<Ptr<T>, T>>>(),
                <ElementsAreMatcherImpl<Ptr<U>, Matcher<Ptr<T>, T>> as NewWithFirstPtr<T, __wrap_iter<Ptr<T>>>>::new(
                    self.matchers.begin(),
                    self.matchers.end(),
                ),
            )
            .cast(),
        );
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy> NewWithZone<Ptr<ElementsAreArrayMatcher<T>>, false, (), (), (), false> for ElementsAreArrayMatcher<T>
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
{
    #[inline(always)]
    unsafe fn new(other: Ptr<ElementsAreArrayMatcher<T>>) -> Self { ElementsAreArrayMatcher::<T>::new_move(other) }
}

impl<T: Copy> rt::Destroy for ElementsAreArrayMatcher<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementsAreArrayMatcher<T>) { ElementsAreArrayMatcher::<T>::destroy(&*this) }
}

pub trait NewWithFirstAndFirst<_ForwardIterator>: Sized {
    unsafe fn new(__first: _ForwardIterator, __last: _ForwardIterator) -> Self;
}

pub trait NewWithFirstPtr<T, InputIter>: Sized {
    unsafe fn new(first: InputIter, last: InputIter) -> Self;
}

#[cfg(feature = "unittests")]
impl<U: Copy, T: Copy> ToMatcher_3<Matcher<Ptr<U>, U>, Ptr<U>> for ElementsAreArrayMatcher<T>
where
    Matcher<Ptr<U>, U>: Construct<U>,
    ElementsAreMatcherImpl<Ptr<U>, Matcher<Ptr<T>, T>>: NewWithFirstPtr<T, __wrap_iter<Ptr<T>>>,
{
    #[inline(always)]
    unsafe fn to_matcher(&self, ret: Ptr<Matcher<Ptr<U>, U>>) {
        ElementsAreArrayMatcher::<T>::to_matcher::<U>(self, ret)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(ElementsAreArrayMatcher<i32> as ToMatcher_3<MatcherI32Span, Ptr<span<i32>>>: to_matcher(&self, ret: Ptr<MatcherI32Span>) = Self::to_matcher_i32);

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
pub unsafe fn elements_are_array_with_last<Iter: Copy, T: Copy>(
    ret: Ptr<ElementsAreArrayMatcher<T>>,
    first: Iter,
    last: Iter,
) where
    vector<T, allocator<T>>: NewWithFirstAndFirst<Iter>,
{
    *ret.m() = ElementsAreArrayMatcher::<T>::new::<Iter>(first, last);
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn elements_are_array_ptr<T: Copy>(ret: Ptr<ElementsAreArrayMatcher<T>>, pointer: Ptr<T>, count: usize)
where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
{
    elements_are_array_with_last(ret, pointer, pointer.add(count));
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn elements_are_array<T: Copy, const N: usize>(
    ret: Ptr<ElementsAreArrayMatcher<T>>,
    container: Ptr<array<T, N>>,
) where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
{
    elements_are_array_with_last(ret, container.begin(), container.end());
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn elements_are_array_vector<T: Copy>(
    ret: Ptr<ElementsAreArrayMatcher<T>>,
    container: Ptr<vector<T, allocator<T>>>,
) where
    VectorConstructTransaction<T, allocator<T>, vector<T, allocator<T>>>: rt::Destroy,
{
    elements_are_array_with_last(ret, container.begin(), container.end());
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
pub unsafe fn a<T: Copy, U: Copy>(ret: Ptr<Matcher<T, U>>)
where
    Matcher<T, U>: ConstructWithValue<AnythingMatcher, Ptr<AnythingMatcher>>,
{
    <Matcher<T, U> as ConstructWithValue<AnythingMatcher, Ptr<AnythingMatcher>>>::construct(&ret, N__STATIC.p());
}

pub trait ConstructWithValue<T, M>: Sized {
    unsafe fn construct(&self, m: Ptr<T>);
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
pub unsafe fn str_eq<const N: usize>(ret: Ptr<PolymorphicMatcher<StrEqualityMatcher>>, str_: Ptr<[i8; N]>) {
    make_polymorphic_matcher(
        ret,
        Ptr::to(
            &mut rt::scoped(StrEqualityMatcher::new(
                Ptr::to(&mut rt::scoped(string::with_value(str_.cast(), rt::zeroed!(allocator<i8>))).0),
                true,
                true,
            ))
            .0,
        ),
    );
}

/// Creates a matcher that matches any string, std::string, or C string
/// that contains the given substring.
#[cfg(feature = "unittests")]
pub unsafe fn has_substr<const N: usize>(ret: Ptr<PolymorphicMatcher<HasSubstrMatcher>>, substring: Ptr<[i8; N]>) {
    make_polymorphic_matcher(
        ret,
        Ptr::to(
            &mut rt::scoped(HasSubstrMatcher::new(Ptr::to(
                &mut rt::scoped(string::with_value(substring.cast(), rt::zeroed!(allocator<i8>))).0,
            )))
            .0,
        ),
    );
}

/// Matches a string that ends with 'suffix' (case-sensitive).
#[cfg(feature = "unittests")]
pub unsafe fn ends_with<const N: usize>(ret: Ptr<PolymorphicMatcher<EndsWithMatcher>>, suffix: Ptr<[i8; N]>) {
    make_polymorphic_matcher(
        ret,
        Ptr::to(
            &mut rt::scoped(EndsWithMatcher::new(Ptr::to(
                &mut rt::scoped(string::with_value(suffix.cast(), rt::zeroed!(allocator<i8>))).0,
            )))
            .0,
        ),
    );
}

pub unsafe fn elements_are<const N: usize>(matchers: Ptr<[i8; N]>) -> ElementsAreMatcher<tuple_1<Ptr<i8>>> {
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
    ElementsAreMatcher::new_2(Ptr::to(&mut make_tuple_with_6_args_2(
        matchers, matchers_2, matchers_3, matchers_4, matchers_5, matchers_6,
    )))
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

pub unsafe fn elements_are_with_matcher<Args0: Copy, T: Copy>(matchers: Args0) -> ElementsAreMatcher<T>
where
    T: NewWithOperation<Args0>,
{
    ElementsAreMatcher::new(make_tuple_with_arg_2::<_, T>(matchers))
}

pub unsafe fn any_of<Args0: Copy, T: Copy>(matchers: Args0, matchers_2: Args0) -> VariadicMatcher<T>
where
    T: NewWith2Values<Args0, Args0>,
{
    VariadicMatcher::<T>::new::<Args0>(matchers, matchers_2)
}

// These macros allow using matchers to check values in Google Test
// tests.  ASSERT_THAT(value, matcher) and EXPECT_THAT(value, matcher)
// succeed if and only if the value matches the matcher.  If the assertion
// fails, the value and the description of the matcher will be printed.
#[cfg(feature = "unittests")]
macro_rules! assert_that {
    ($value:expr, $n:literal) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<crate::third_party::inspector_protocol::crdtp::status::Status>, t = crate::third_party::inspector_protocol::crdtp::status_test_support::status_is_ok());
                rt::object!(crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<crate::third_party::inspector_protocol::crdtp::status::Status>>, t_2 = crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher_2::<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<crate::third_party::inspector_protocol::crdtp::status::Status>>(t));
                t_2.call(gtest_ar.p(), c"result.status()".p(), $value);
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                {
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                    rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::FatalFailure, c"../../third_party/inspector_protocol/crdtp/cbor_test.cc".p(), $n, gtest_ar.failure_message()));
                    t_2.assign(t);
                }
                return;
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use assert_that;

#[cfg(feature = "unittests")]
macro_rules! expect_that {
    ($value:expr, $matcher:expr, $t:ty, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher($matcher).call_3::<$t, false>($text.p(), $value));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_2.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($value:expr, $n:literal) => {
        let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<isize>, t = <crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<isize>>::construct_from_value(0));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>, t_2 = crate::test_::unittests::compiler::node_test_utils::is_int64_constant(t));
            rt::object!(crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>>, t_3 = crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher(t_2));
            t_3.call(gtest_ar.p(), c"r.replacement()".p(), $value);
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/machine-operator-reducer-unittest.cc".p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_that;

#[cfg(feature = "unittests")]
macro_rules! expect_that_2 {
    ($value:expr, $matcher:expr, $t:ty, $text:literal, $text_2:literal, $n:literal) => {
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher($matcher).call_2::<$t, (), (), 0>($text.p(), $value));
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_2.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($value:expr, $n:literal) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<i32>, t = <crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<i32>>::construct_from_value(0));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>, t_2 = crate::test_::unittests::compiler::node_test_utils::is_int32_constant(t));
                rt::object!(crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>>, t_3 = crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher(t_2));
                t_3.call(gtest_ar.p(), c"r.replacement()".p(), $value);
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/machine-operator-reducer-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_that_2;

#[cfg(feature = "unittests")]
macro_rules! expect_that_3 {
    ($value:expr, $text:literal, $text_2:literal, $n:literal) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<crate::third_party::inspector_protocol::crdtp::status::Status>, t = crate::third_party::inspector_protocol::crdtp::status_test_support::status_is_ok());
                rt::object!(crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<crate::third_party::inspector_protocol::crdtp::status::Status>>, t_2 = crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher_2::<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<crate::third_party::inspector_protocol::crdtp::status::Status>>(t));
                t_2.call(gtest_ar.p(), $text.p(), $value);
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_2.p(), $n, gtest_ar.failure_message()));
                t_2.assign(t);
            }
        }
    };
    ($value:expr, $n:literal, $text:literal, $text_2:literal, $n_2:literal) => {
        let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<i32>, t = <crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<i32>>::construct_from_value($n));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>, t_2 = crate::test_::unittests::compiler::node_test_utils::is_int32_constant(t));
            rt::object!(crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>>, t_3 = crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher(t_2));
            t_3.call(gtest_ar.p(), $text.p(), $value);
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_2.p(), $n_2, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
    ($value:expr, $m:expr, $offset:expr, $operand_size:expr, $text:literal, $n:literal) => {
        let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>, t = $m.is_unsigned_operand($offset, $operand_size));
            rt::object!(crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>>, t_2 = crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher(t));
            t_2.call(gtest_ar.p(), $text.p(), $value);
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
    ($gtest_ar:ident, $value:expr, $message:expr) => {
        let mut $gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher<crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher>, t = crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::has_substr_str($message));
            rt::object!(crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher<crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher>>, t_2 = crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher_2::<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::PolymorphicMatcher<crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::HasSubstrMatcher>>(t));
            t_2.call_string::<false>($gtest_ar.p(), c"result.error().message()".p(), $value);
        }
        let _gtest_ar = rt::guard($gtest_ar.p());
        if !$gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/wasm/function-body-decoder-unittest.cc".p(), 310, $gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
    ($value:expr, $rep:expr, $base:expr, $index:expr, $value_2:expr, $effect:expr, $control:expr, $n:literal) => {
        let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<crate::src::compiler::machine_operator::StoreRepresentation>, t = <crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<crate::src::compiler::machine_operator::StoreRepresentation>>::construct_from_value($rep));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>, t_2 = <crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>>::construct_from_value($base));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>, t_3 = <crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>>::construct_from_value($index));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>, t_4 = <crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>>::construct_from_value($value_2));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>, t_5 = <crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>>::construct_from_value($effect));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>, t_6 = <crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>>::construct_from_value($control));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>, t_7 = crate::test_::unittests::compiler::node_test_utils::is_store(t, t_2, t_3, t_4, t_5, t_6));
            rt::object!(crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>>, t_8 = crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher(t_7));
            t_8.call(gtest_ar.p(), c"r.replacement()".p(), $value);
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/machine-operator-reducer-unittest.cc".p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
    ($value:expr, $n:literal) => {
        let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
        {
            let mut t = crate::testing::gmock_support::is_nan();
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<f64>, t_2 = t.to_matcher::<f64, f64, crate::testing::gmock_support::IsNaNMatcherGmockImpl<f64>>());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>, t_3 = crate::test_::unittests::compiler::node_test_utils::is_number_constant(t_2));
            rt::object!(crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>>, t_4 = crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher(t_3));
            t_4.call(gtest_ar.p(), c"use_value->InputAt(1)".p(), $value);
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/constant-folding-reducer-unittest.cc".p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_that_3;

#[cfg(feature = "unittests")]
macro_rules! expect_that_4 {
    ($value:expr, $text:literal, $text_2:literal, $n:literal) => {
        let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>, t = crate::test_::unittests::compiler::node_test_utils::is_dead());
            rt::object!(crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>>, t_2 = crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher(t));
            t_2.call(gtest_ar.p(), $text.p(), $value);
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_2.p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
    ($this:expr, $value:expr, $p0:expr, $text:literal, $n:literal) => {
        {
            let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
            {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>, t = <crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>>::construct_from_value($p0));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>, t_2 = <crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>>::construct_from_value($this.start()));
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>, t_3 = crate::test_::unittests::compiler::node_test_utils::is_branch(t, t_2));
                rt::object!(crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>>, t_4 = crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher(t_3));
                t_4.call(gtest_ar.p(), $text.p(), $value);
            }
            let _gtest_ar = rt::guard(gtest_ar.p());
            if !gtest_ar.to_bool() {
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
                rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_3 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/loop-peeling-unittest.cc".p(), $n, gtest_ar.failure_message()));
                t_3.assign(t);
            }
        }
    };
    ($value:expr, $m:expr, $offset:expr, $operand_size:expr, $text:literal, $n:literal) => {
        let mut gtest_ar = rt::room!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult);
        {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>, t = $m.is_unsigned_operand($offset, $operand_size));
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>, t_2 = crate::test_::unittests::compiler::node_test_utils::is_change_uint32_to_word(t));
            rt::object!(crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::PredicateFormatterFromMatcher<crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<crate::src::compiler::node::Node>>>, t_3 = crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher(t_2));
            t_3.call(gtest_ar.p(), $text.p(), $value);
        }
        let _gtest_ar = rt::guard(gtest_ar.p());
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/interpreter/interpreter-assembler-unittest.cc".p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
    ($value:expr, $matcher:expr, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher($matcher).call_3::<crate::src::zone::zone_containers::NodeVector, false>(c"nodes".p(), $value));
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, c"../../test/unittests/compiler/node-cache-unittest.cc".p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_that_4;

#[cfg(feature = "unittests")]
macro_rules! expect_that_5 {
    ($value:expr, $matcher:expr, $t:ty, $text:literal, $text_2:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher($matcher).call_2::<$t, (), (), 0>($text.p(), $value));
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_2.p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_that_5;

#[cfg(feature = "unittests")]
macro_rules! expect_that_6 {
    ($value:expr, $matcher:expr, $t:ty, $text:literal, $text_2:literal, $n:literal) => {
        rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_assertion_result::AssertionResult, mut gtest_ar = crate::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::make_predicate_formatter_from_matcher($matcher).call_2::<$t, crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::Matcher<Ptr<i32>, i32>, i32, 0>($text.p(), $value));
        if !gtest_ar.to_bool() {
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message, t = crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message::construct());
            rt::object!(crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper, t_2 = crate::third_party::googletest::src::googletest::include::gtest::gtest::AssertHelper::construct(crate::third_party::googletest::src::googletest::include::gtest::gtest_test_part::TestPartResultType::NonFatalFailure, $text_2.p(), $n, gtest_ar.failure_message()));
            t_2.assign(t);
        }
    };
}
#[cfg(feature = "unittests")]
pub(crate) use expect_that_6;
