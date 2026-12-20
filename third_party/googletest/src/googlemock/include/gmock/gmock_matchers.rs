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

use crate::copies::lib::__ostream::basic_ostream::{
    op_shl_char_traits_i8_i8_ptr, op_shl_i8_char_traits_i8_allocator_i8, ostream,
};
use crate::include::v8_local_handle::Local;
use crate::include::v8_value::Value;
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::__Cr_unique_ptr_Task_abff1;
use crate::lib::__utility::pair::pair;
use crate::lib::__vector::vector::{
    __Cr_vector_a38e9, vector_JsType, vector__ConstructTransaction, vector_b99f, vector_i32, vector_i8, vector_string,
    vector_u16,
};
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::span::__Cr_span_af3c9;
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use crate::lib::tuple::{
    __Cr_get_T_1094_2d401, __Cr_make_tuple_T_1148_b019b, __Cr_tuple_273e7, __Cr_tuple_39ed7, __Cr_tuple_ae173,
    make_tuple_i8_array_ref_1148, tuple_Node_ptr_Node_ptr, tuple_i32_i32,
};
use crate::lib::unordered_set::unordered_set_string;
use crate::src::base::vector::{base_Vector_02473, base_Vector_d161b};
use crate::src::codegen::tnode::{Int32T, IntPtrT, TNode, Uint32T, UintPtrT};
use crate::src::compiler::node::{Node, Node_Inputs, Node_Uses};
use crate::src::compiler::schedule::BasicBlock;
use crate::src::copies::lib::tuple::{__tuple_impl_8f24, __tuple_impl_cd0d};
use crate::src::objects::contexts::Context;
use crate::src::objects::objects::Object;
use crate::src::objects::smi::Smi;
use crate::src::objects::swiss_hash_table_helpers::{BitMask, BitMask_usize_8_3};
use crate::src::tasks::cancelable_task::TryAbortResult;
use crate::src::zone::zone_containers::ZoneVector;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    EqMatcher, MakePolymorphicMatcher, MatchResultListener, Matcher, MatcherBase, MatcherInterface, Matcher_string_ref,
    PolymorphicMatcher,
};
use crate::third_party::googletest::src::googletest::include::gtest::gtest_message::Message;
use crate::third_party::googletest::src::googletest::include::gtest::gtest_printers::{
    internal_UniversalPrint_T_ostream_ptr_1190_6190b, internal_UniversalPrint_T_ostream_ptr_1190_789cb,
    internal_UniversalPrint_T_ostream_ptr_1190_793d5,
};
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_string::String_;
use crate::third_party::inspector_protocol::crdtp::status::Status;
#[cfg(feature = "unittests")]
use crate::lib::__vector::vector::{
    vector_Matcher_BasicBlock_ptr_ref, vector_Matcher_Node_ptr_ref, vector_Matcher_i32_ref, vector_Matcher_string_ref,
    vector_Matcher_u32_ref, vector_Matcher_u8_ref,
};
#[cfg(feature = "unittests")]
use crate::lib::tuple::{
    tuple_BasicBlock_ptr_BasicBlock_ptr, tuple_Node_ptr_458a, tuple_Node_ptr_96ef, tuple_Node_ptr_9e96,
    tuple_Node_ptr_Node_ptr_Node_ptr, tuple_i32_i32_i32, tuple_i32_i32_i32_i32, tuple_i32_i32_i32_i32_i32_i32,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{__tuple_impl_6f1a, __tuple_impl_aaf5, __tuple_impl_dde8};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_matchers::{
    ContainsMatcher_Node_ptr, EndsWithMatcher_string, FloatingEqMatcher_f64, HasSubstrMatcher_string,
    StartsWithMatcher_string, StrEqualityMatcher_string, UnorderedElementsAreMatcherImpl_map_UseCounterFeature_i32_ref,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::gtest_matchers::{
    MakePolymorphicMatcher_EndsWithMatcher_string, MakePolymorphicMatcher_HasSubstrMatcher_string,
    MakePolymorphicMatcher_StrEqualityMatcher_string, Matcher_TryAbortResult_ref, Matcher_i32_ref,
};
#[cfg(feature = "unittests")]
use crate::testing::gmock_support::{BitEqMatcherP, IsInt32MatcherP_i32, IsStringMatcherP_const_i8_ptr, IsUndefinedMatcher};
#[cfg(feature = "unittests")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_more_matchers::IsEmptyMatcher;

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
    pub ss_: stringstream,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringMatchResultListener_vtable {
    pub destroy: unsafe fn(*mut StringMatchResultListener),
    pub delete: unsafe fn(*mut StringMatchResultListener),
}

impl rt::Destroy for StringMatchResultListener {
    #[inline(always)]
    unsafe fn destroy(this: *mut StringMatchResultListener) { StringMatchResultListener::dtor(this) }
}

pub static StringMatchResultListener_VTABLE: rt::Const<(rt::VTable<StringMatchResultListener_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: StringMatchResultListener_vtable {
            destroy: StringMatchResultListener::dtor,
            delete: |p0| unsafe {
                StringMatchResultListener::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl StringMatchResultListener {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const StringMatchResultListener_VTABLE.0.0.slots as *const rt::Table;
        stringstream::dtor(&raw mut (*this).ss_);
        MatchResultListener::dtor(this as *mut MatchResultListener);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).base.vptr = &raw const StringMatchResultListener_VTABLE.0.0.slots as *const rt::Table;
        *(this as *mut MatchResultListener) =
            MatchResultListener::new((&raw mut (*this).ss_ as *mut u8).add(16) as *mut ostream);
        (*this).base.vptr = &raw const StringMatchResultListener_VTABLE.0.0.slots as *const rt::Table;
        stringstream::ctor(&raw mut (*this).ss_);
    }

    /// Returns the explanation accumulated so far.
    #[inline]
    pub unsafe fn str_(ret: *mut basic_string<i8>, this: *const Self) {
        stringstream::str__const(ret, &raw const (*this).ss_);
    }
}

// Anything inside the 'internal' namespace IS INTERNAL IMPLEMENTATION
// and MUST NOT BE USED IN USER CODE!!!

// The MatcherCastImpl class template is a helper for implementing
// MatcherCast().  We need this helper in order to partially
// specialize the implementation of MatcherCast() (C++ allows
// class/struct templates to be partially specialized, but not
// function templates.).

/// This general version is used when MatcherCast()'s argument is a
/// polymorphic matcher (i.e. something that can be converted to a
/// Matcher but is not one yet; for example, Eq(value)) or a value (for
/// example, "hello").
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MatcherCastImpl_81c93<T, M> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, M)>,
}

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_i8_ptr_ref_42de =
    internal_MatcherCastImpl_81c93<*const *mut i8, PolymorphicMatcher<StrEqualityMatcher_string>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_f64_ref_BitEqMatcherP_f64 = internal_MatcherCastImpl_81c93<*const f64, BitEqMatcherP<f64>>;

pub type MatcherCastImpl_i32_ref_87c7 =
    internal_MatcherCastImpl_81c93<*const i32, VariadicMatcher<i32, __tuple_impl_8f24>>;

pub type MatcherCastImpl_3501 = internal_MatcherCastImpl_81c93<*const pair<u32, i32>, pair<u32, i32>>;

pub type MatcherCastImpl_7967 =
    internal_MatcherCastImpl_81c93<*const __Cr_span_af3c9<i32, *const i32>, ElementsAreArrayMatcher<i32>>;

pub type MatcherCastImpl_ef3a =
    internal_MatcherCastImpl_81c93<*const __Cr_span_af3c9<i32, *const i32>, ElementsAreMatcher<tuple_i32_i32>>;

pub type MatcherCastImpl_span_i32_ref_eb94 =
    internal_MatcherCastImpl_81c93<*const __Cr_span_af3c9<i32>, ElementsAreArrayMatcher<i32>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_span_i32_ref_37e3 =
    internal_MatcherCastImpl_81c93<*const __Cr_span_af3c9<i32>, ElementsAreMatcher<tuple_i32_i32_i32>>;

pub type MatcherCastImpl_span_i32_ref_60ec =
    internal_MatcherCastImpl_81c93<*const __Cr_span_af3c9<i32>, ElementsAreMatcher<tuple_i32_i32>>;

pub type MatcherCastImpl_span_i32_ref_76b0 =
    internal_MatcherCastImpl_81c93<*const __Cr_span_af3c9<i32>, ElementsAreMatcher<__Cr_tuple_39ed7<i32>>>;

pub type MatcherCastImpl_string_ref_const_i8_ptr = internal_MatcherCastImpl_81c93<*const basic_string<i8>, *const i8>;

pub type MatcherCastImpl_string_ref_string = internal_MatcherCastImpl_81c93<*const basic_string<i8>, basic_string<i8>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_string_ref_232c =
    internal_MatcherCastImpl_81c93<*const basic_string<i8>, PolymorphicMatcher<EndsWithMatcher_string>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_string_ref_485b =
    internal_MatcherCastImpl_81c93<*const basic_string<i8>, PolymorphicMatcher<HasSubstrMatcher_string>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_string_ref_72f2 =
    internal_MatcherCastImpl_81c93<*const basic_string<i8>, PolymorphicMatcher<StartsWithMatcher_string>>;

pub type MatcherCastImpl_string_ref_1c4b =
    internal_MatcherCastImpl_81c93<*const basic_string<i8>, EqMatcher<*const i8>>;

pub type MatcherCastImpl_string_ref_EqMatcher_string =
    internal_MatcherCastImpl_81c93<*const basic_string<i8>, EqMatcher<basic_string<i8>>>;

pub type MatcherCastImpl_b1d1 =
    internal_MatcherCastImpl_81c93<*const __Cr_unique_ptr_Task_abff1, PolymorphicMatcher<IsNullMatcher>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_ca82 =
    internal_MatcherCastImpl_81c93<*const unordered_set_string, PolymorphicMatcher<IsEmptyMatcher>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_vector_i32_ref_6d78 =
    internal_MatcherCastImpl_81c93<*const vector_i32, ElementsAreMatcher<tuple_i32_i32_i32_i32_i32_i32>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_vector_i32_ref_3b6a =
    internal_MatcherCastImpl_81c93<*const vector_i32, ElementsAreMatcher<tuple_i32_i32_i32_i32>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_vector_i32_ref_af47 =
    internal_MatcherCastImpl_81c93<*const vector_i32, ElementsAreMatcher<tuple_i32_i32_i32>>;

pub type MatcherCastImpl_vector_i32_ref_d9e2 =
    internal_MatcherCastImpl_81c93<*const vector_i32, ElementsAreMatcher<tuple_i32_i32>>;

pub type MatcherCastImpl_vector_i32_ref_01d7 =
    internal_MatcherCastImpl_81c93<*const vector_i32, ElementsAreMatcher<__Cr_tuple_39ed7<i32>>>;

pub type MatcherCastImpl_f284 =
    internal_MatcherCastImpl_81c93<*const vector_string, ElementsAreMatcher<__Cr_tuple_39ed7<*const i8>>>;

pub type MatcherCastImpl_vector_u8_ref_41aa =
    internal_MatcherCastImpl_81c93<*const vector_JsType, ElementsAreArrayMatcher<u8>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_vector_u8_ref_b6fb =
    internal_MatcherCastImpl_81c93<*const vector_JsType, ElementsAreMatcher<tuple_i32_i32_i32_i32_i32_i32>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_vector_u8_ref_bf6e =
    internal_MatcherCastImpl_81c93<*const vector_JsType, ElementsAreMatcher<tuple_i32_i32_i32>>;

pub type MatcherCastImpl_vector_u16_ref_e84b =
    internal_MatcherCastImpl_81c93<*const vector_u16, ElementsAreArrayMatcher<u16>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_u32_array_ref_255f =
    internal_MatcherCastImpl_81c93<*const [u32; 4], ElementsAreMatcher<tuple_i32_i32_i32_i32>>;

pub type MatcherCastImpl_usize_ref_EqMatcher_u32 = internal_MatcherCastImpl_81c93<*const usize, EqMatcher<u32>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_Local_Value_ref_16ce =
    internal_MatcherCastImpl_81c93<*const Local<Value>, IsInt32MatcherP_i32>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_Local_Value_ref_9359 =
    internal_MatcherCastImpl_81c93<*const Local<Value>, IsStringMatcherP_const_i8_ptr>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_Local_Value_ref_85c3 = internal_MatcherCastImpl_81c93<*const Local<Value>, IsUndefinedMatcher>;

pub type MatcherCastImpl_7953 =
    internal_MatcherCastImpl_81c93<*const base_Vector_d161b<i32>, ElementsAreArrayMatcher<i32>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_f1d3 =
    internal_MatcherCastImpl_81c93<*const base_Vector_d161b<i32>, ElementsAreMatcher<tuple_i32_i32_i32>>;

pub type MatcherCastImpl_5d08 =
    internal_MatcherCastImpl_81c93<*const base_Vector_d161b<i32>, ElementsAreMatcher<tuple_i32_i32>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_Vector_i32_ref_4ea3 =
    internal_MatcherCastImpl_81c93<*const base_Vector_02473<i32>, ElementsAreMatcher<tuple_i32_i32_i32>>;

pub type MatcherCastImpl_86cc = internal_MatcherCastImpl_81c93<*const TryAbortResult, EqMatcher<i32>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_7572 = internal_MatcherCastImpl_81c93<
    *const ZoneVector<*mut BasicBlock>,
    ElementsAreMatcher<tuple_BasicBlock_ptr_BasicBlock_ptr>,
>;

pub type MatcherCastImpl_c0bb = internal_MatcherCastImpl_81c93<
    *const ZoneVector<*mut BasicBlock>,
    ElementsAreMatcher<__Cr_tuple_39ed7<*mut BasicBlock>>,
>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_50f7 = internal_MatcherCastImpl_81c93<*const ZoneVector<*mut Node>, ContainsMatcher_Node_ptr>;

pub type MatcherCastImpl_BasicBlock_ref_6ad4 =
    internal_MatcherCastImpl_81c93<*const BasicBlock, ElementsAreMatcher<tuple_Node_ptr_Node_ptr>>;

pub type MatcherCastImpl_BasicBlock_ref_0c0e =
    internal_MatcherCastImpl_81c93<*const BasicBlock, ElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>>;

pub type MatcherCastImpl_Inputs_ref_cfab =
    internal_MatcherCastImpl_81c93<*const Node_Inputs, ElementsAreArrayMatcher<*mut Node>>;

pub type MatcherCastImpl_Inputs_ref_17e0 =
    internal_MatcherCastImpl_81c93<*const Node_Inputs, ElementsAreMatcher<__Cr_tuple_39ed7<*mut rt::c_void>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_Inputs_ref_8174 =
    internal_MatcherCastImpl_81c93<*const Node_Inputs, ElementsAreMatcher<tuple_Node_ptr_9e96>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_Inputs_ref_edd4 =
    internal_MatcherCastImpl_81c93<*const Node_Inputs, ElementsAreMatcher<tuple_Node_ptr_96ef>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_Inputs_ref_6354 =
    internal_MatcherCastImpl_81c93<*const Node_Inputs, ElementsAreMatcher<tuple_Node_ptr_458a>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_Inputs_ref_3d6c =
    internal_MatcherCastImpl_81c93<*const Node_Inputs, ElementsAreMatcher<tuple_Node_ptr_Node_ptr_Node_ptr>>;

pub type MatcherCastImpl_Inputs_ref_72bf =
    internal_MatcherCastImpl_81c93<*const Node_Inputs, ElementsAreMatcher<tuple_Node_ptr_Node_ptr>>;

pub type MatcherCastImpl_Inputs_ref_bb99 =
    internal_MatcherCastImpl_81c93<*const Node_Inputs, ElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>>;

pub type MatcherCastImpl_Uses_ref_84d2 =
    internal_MatcherCastImpl_81c93<*const Node_Uses, ElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_Uses_ref_9ec4 =
    internal_MatcherCastImpl_81c93<*const Node_Uses, UnorderedElementsAreMatcher<tuple_Node_ptr_Node_ptr_Node_ptr>>;

pub type MatcherCastImpl_Uses_ref_98ee =
    internal_MatcherCastImpl_81c93<*const Node_Uses, UnorderedElementsAreMatcher<tuple_Node_ptr_Node_ptr>>;

pub type MatcherCastImpl_Uses_ref_4e4a =
    internal_MatcherCastImpl_81c93<*const Node_Uses, UnorderedElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>>;

pub type MatcherCastImpl_d5fb =
    internal_MatcherCastImpl_81c93<*const BitMask<u32, 16>, ElementsAreMatcher<__Cr_tuple_ae173>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_aa8b =
    internal_MatcherCastImpl_81c93<*const BitMask<u32, 16>, ElementsAreMatcher<tuple_i32_i32_i32_i32_i32_i32>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_71a8 =
    internal_MatcherCastImpl_81c93<*const BitMask<u32, 16>, ElementsAreMatcher<tuple_i32_i32_i32>>;

pub type MatcherCastImpl_abf7 =
    internal_MatcherCastImpl_81c93<*const BitMask<u32, 16>, ElementsAreMatcher<tuple_i32_i32>>;

pub type MatcherCastImpl_5f3d =
    internal_MatcherCastImpl_81c93<*const BitMask<u32, 16>, ElementsAreMatcher<__Cr_tuple_39ed7<i32>>>;

pub type MatcherCastImpl_0e51 =
    internal_MatcherCastImpl_81c93<*const BitMask_usize_8_3, ElementsAreMatcher<__Cr_tuple_ae173>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_8a1b =
    internal_MatcherCastImpl_81c93<*const BitMask_usize_8_3, ElementsAreMatcher<tuple_i32_i32_i32_i32_i32_i32>>;

#[cfg(feature = "unittests")]
pub type MatcherCastImpl_e623 =
    internal_MatcherCastImpl_81c93<*const BitMask_usize_8_3, ElementsAreMatcher<tuple_i32_i32_i32>>;

pub type MatcherCastImpl_f802 =
    internal_MatcherCastImpl_81c93<*const BitMask_usize_8_3, ElementsAreMatcher<tuple_i32_i32>>;

pub type MatcherCastImpl_6867 =
    internal_MatcherCastImpl_81c93<*const BitMask_usize_8_3, ElementsAreMatcher<__Cr_tuple_39ed7<i32>>>;

pub type MatcherCastImpl_Node_ptr_ref_b9af =
    internal_MatcherCastImpl_81c93<*const *mut Node, PolymorphicMatcher<IsNullMatcher>>;

pub type MatcherCastImpl_Node_ptr_ref_b4d2 =
    internal_MatcherCastImpl_81c93<*const *mut Node, VariadicMatcher<*mut Node, __tuple_impl_cd0d>>;

/// This more specialized version is used when MatcherCast()'s argument
/// is already a Matcher.  This only compiles when type T can be
/// statically converted to type U.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MatcherCastImpl_787f9<T, M> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, M)>,
}

pub type MatcherCastImpl_a6ab = internal_MatcherCastImpl_787f9<*const TNode<Context>, Matcher<*mut Node>>;

pub type MatcherCastImpl_TNode_Int32T_ref_3515 =
    internal_MatcherCastImpl_787f9<*const TNode<Int32T>, Matcher<*mut Node>>;

pub type MatcherCastImpl_f366 = internal_MatcherCastImpl_787f9<*const TNode<IntPtrT>, Matcher<*mut Node>>;

pub type MatcherCastImpl_TNode_Object_ref_239f =
    internal_MatcherCastImpl_787f9<*const TNode<Object>, Matcher<*mut Node>>;

pub type MatcherCastImpl_TNode_Smi_ref_Matcher_Node_ptr =
    internal_MatcherCastImpl_787f9<*const TNode<Smi>, Matcher<*mut Node>>;

pub type MatcherCastImpl_5c36 = internal_MatcherCastImpl_787f9<*const TNode<Uint32T>, Matcher<*mut Node>>;

pub type MatcherCastImpl_5863 = internal_MatcherCastImpl_787f9<*const TNode<UintPtrT>, Matcher<*mut Node>>;

pub type MatcherCastImpl_Status_ref_Matcher_Status = internal_MatcherCastImpl_787f9<*const Status, Matcher<Status>>;

pub type MatcherCastImpl_Node_ptr_ref_Matcher_Node_ptr =
    internal_MatcherCastImpl_787f9<*const *mut Node, Matcher<*mut Node>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherCastImpl_Impl<T, M> {
    pub base: MatcherInterface<T>,
    pub source_matcher_: M,
    pub _of: std::marker::PhantomData<T>,
}

pub type MatcherCastImpl_a6ab_Impl = MatcherCastImpl_Impl<*const TNode<Context>, Matcher<*mut Node>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatcherCastImpl_Impl_vtable<T, M> {
    pub destroy: unsafe fn(*mut MatcherCastImpl_Impl<T, M>),
    pub delete: unsafe fn(*mut MatcherCastImpl_Impl<T, M>),
    pub DescribeTo: unsafe fn(*const MatcherCastImpl_Impl<T, M>, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const MatcherCastImpl_Impl<T, M>, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const MatcherCastImpl_Impl<T, M>, T, *mut MatchResultListener) -> bool,
}

pub type MatcherCastImpl_a6ab_Impl_vtable = MatcherCastImpl_Impl_vtable<*const TNode<Context>, Matcher<*mut Node>>;

pub type MatcherCastImpl_TNode_Int32T_ref_3515_Impl = MatcherCastImpl_Impl<*const TNode<Int32T>, Matcher<*mut Node>>;

pub type MatcherCastImpl_TNode_Int32T_ref_3515_Impl_vtable =
    MatcherCastImpl_Impl_vtable<*const TNode<Int32T>, Matcher<*mut Node>>;

pub type MatcherCastImpl_f366_Impl = MatcherCastImpl_Impl<*const TNode<IntPtrT>, Matcher<*mut Node>>;

pub type MatcherCastImpl_f366_Impl_vtable = MatcherCastImpl_Impl_vtable<*const TNode<IntPtrT>, Matcher<*mut Node>>;

pub type MatcherCastImpl_TNode_Object_ref_239f_Impl = MatcherCastImpl_Impl<*const TNode<Object>, Matcher<*mut Node>>;

pub type MatcherCastImpl_TNode_Object_ref_239f_Impl_vtable =
    MatcherCastImpl_Impl_vtable<*const TNode<Object>, Matcher<*mut Node>>;

pub type MatcherCastImpl_TNode_Smi_ref_Matcher_Node_ptr_Impl =
    MatcherCastImpl_Impl<*const TNode<Smi>, Matcher<*mut Node>>;

pub type MatcherCastImpl_TNode_Smi_ref_Matcher_Node_ptr_Impl_vtable =
    MatcherCastImpl_Impl_vtable<*const TNode<Smi>, Matcher<*mut Node>>;

pub type MatcherCastImpl_5c36_Impl = MatcherCastImpl_Impl<*const TNode<Uint32T>, Matcher<*mut Node>>;

pub type MatcherCastImpl_5c36_Impl_vtable = MatcherCastImpl_Impl_vtable<*const TNode<Uint32T>, Matcher<*mut Node>>;

pub type MatcherCastImpl_5863_Impl = MatcherCastImpl_Impl<*const TNode<UintPtrT>, Matcher<*mut Node>>;

pub type MatcherCastImpl_5863_Impl_vtable = MatcherCastImpl_Impl_vtable<*const TNode<UintPtrT>, Matcher<*mut Node>>;

pub type MatcherCastImpl_Status_ref_Matcher_Status_Impl = MatcherCastImpl_Impl<*const Status, Matcher<Status>>;

pub type MatcherCastImpl_Status_ref_Matcher_Status_Impl_vtable =
    MatcherCastImpl_Impl_vtable<*const Status, Matcher<Status>>;

pub type MatcherCastImpl_Node_ptr_ref_Matcher_Node_ptr_Impl =
    MatcherCastImpl_Impl<*const *mut Node, Matcher<*mut Node>>;

pub type MatcherCastImpl_Node_ptr_ref_Matcher_Node_ptr_Impl_vtable =
    MatcherCastImpl_Impl_vtable<*const *mut Node, Matcher<*mut Node>>;

/// This even more specialized version is used for efficiently casting
/// a matcher to its own type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MatcherCastImpl_26539<T, M> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(T, M)>,
}

pub type MatcherCastImpl_string_ref_Matcher_string_ref =
    internal_MatcherCastImpl_26539<*const basic_string<i8>, Matcher_string_ref>;

pub type MatcherCastImpl_u8_ref_Matcher_u8_ref = internal_MatcherCastImpl_26539<*const u8, Matcher<*const u8, u8>>;

pub type MatcherCastImpl_u32_ref_Matcher_u32_ref = internal_MatcherCastImpl_26539<*const u32, Matcher<*const u32, u32>>;

pub type MatcherCastImpl_ba74 =
    internal_MatcherCastImpl_26539<*const *mut BasicBlock, Matcher<*const *mut BasicBlock, *mut BasicBlock>>;

pub type MatcherCastImpl_Node_ptr_Matcher_Node_ptr = internal_MatcherCastImpl_26539<*mut Node, Matcher<*mut Node>>;

pub type MatcherCastImpl_Node_ptr_ref_8e49 =
    internal_MatcherCastImpl_26539<*const *mut Node, Matcher<*const *mut Node, *mut Node>>;

/// Template specialization for parameterless Matcher.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MatcherBaseImpl_cad89<Derived> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Derived>,
}

/// Template specialization for Matcher with parameters.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_MatcherBaseImpl_30369<Derived, T = *const i8> {
    pub params_: __Cr_tuple_39ed7<T>,
    pub _of: std::marker::PhantomData<Derived>,
}

#[cfg(feature = "unittests")]
pub type MatcherBaseImpl_BitEqMatcherP_f64 = internal_MatcherBaseImpl_30369<BitEqMatcherP<f64>, f64>;

#[cfg(feature = "unittests")]
pub type MatcherBaseImpl_BitEqMatcherP_f32 = internal_MatcherBaseImpl_30369<BitEqMatcherP<f32>, f32>;

impl<Derived: Copy, T: Copy> internal_MatcherBaseImpl_30369<Derived, T> {
    /// Mark the constructor explicit for single argument T to avoid implicit
    /// conversions.
    #[inline]
    pub unsafe fn new(params: T) -> Self {
        Self { params_: __Cr_tuple_39ed7::<T>::__Cr_new_T_617_7c417(params), _of: std::marker::PhantomData }
    }
}

/// If the explanation is not empty, prints it to the ostream.
#[inline]
pub unsafe fn PrintIfNotEmpty(explanation: *const basic_string<i8>, os: *mut ostream) {
    if !<basic_string<i8>>::__Cr_empty_const_672c8(explanation) && !os.is_null() {
        op_shl_i8_char_traits_i8_allocator_i8(op_shl_char_traits_i8_i8_ptr(os, c", ".as_ptr()), explanation);
    }
}

/// Matches the value against the given matcher, prints the value and explains
/// the match result to the listener. Returns the match result.
/// 'listener' must not be NULL.
/// Value cannot be passed by const reference, because some matchers take a
/// non-const argument.
pub unsafe fn internal_MatchPrintAndExplain_T_T_MatchResultListener_ptr_636_9b891<Value: Copy, T: Copy>(
    value: *const Value,
    matcher: *const T,
    listener: *mut MatchResultListener,
) -> bool {
    if !MatchResultListener::IsInterested(listener) {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return MatcherBase::<*const Value, Value>::Matches(matcher as *const MatcherBase<*const Value, Value>, value);
    }
    rt::local!(inner_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(inner_listener);
    let _inner_listener = rt::guard(inner_listener);
    let match_ = MatcherBase::<*const Value, Value>::MatchAndExplain(
        matcher as *const MatcherBase<*const Value, Value>,
        value,
        inner_listener as *mut MatchResultListener,
    );
    internal_UniversalPrint_T_ostream_ptr_1190_6190b::<Value>(value, MatchResultListener::stream(listener));
    {
        rt::temp!(t_1, basic_string<i8>);
        StringMatchResultListener::str_(t_1.p(), inner_listener);
        PrintIfNotEmpty(t_1.live(), MatchResultListener::stream(listener));
    }
    match_
}

pub unsafe fn internal_MatchPrintAndExplain_T_T_MatchResultListener_ptr_636_ed539<T: Copy>(
    value: *const TNode<T>,
    matcher: *const Matcher<*const TNode<T>, TNode<T>>,
    listener: *mut MatchResultListener,
) -> bool {
    if !MatchResultListener::IsInterested(listener) {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return MatcherBase::<*const TNode<T>, TNode<T>>::Matches(
            matcher as *const MatcherBase<*const TNode<T>, TNode<T>>,
            value,
        );
    }
    rt::local!(inner_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(inner_listener);
    let _inner_listener = rt::guard(inner_listener);
    let match_ = MatcherBase::<*const TNode<T>, TNode<T>>::MatchAndExplain(
        matcher as *const MatcherBase<*const TNode<T>, TNode<T>>,
        value,
        inner_listener as *mut MatchResultListener,
    );
    internal_UniversalPrint_T_ostream_ptr_1190_793d5::<T>(*value, MatchResultListener::stream(listener));
    {
        rt::temp!(t_1, basic_string<i8>);
        StringMatchResultListener::str_(t_1.p(), inner_listener);
        PrintIfNotEmpty(t_1.live(), MatchResultListener::stream(listener));
    }
    match_
}

pub unsafe fn internal_MatchPrintAndExplain_T_T_MatchResultListener_ptr_636_77117<T: Copy>(
    value: *const ZoneVector<*mut T>,
    matcher: *const Matcher<*const ZoneVector<*mut T>, ZoneVector<*mut T>>,
    listener: *mut MatchResultListener,
) -> bool {
    if !MatchResultListener::IsInterested(listener) {
        // If the listener is not interested, we do not need to construct the
        // inner explanation.
        return MatcherBase::<*const ZoneVector<*mut T>, ZoneVector<*mut T>>::Matches(
            matcher as *const MatcherBase<*const ZoneVector<*mut T>, ZoneVector<*mut T>>,
            value,
        );
    }
    rt::local!(inner_listener, StringMatchResultListener);
    StringMatchResultListener::ctor(inner_listener);
    let _inner_listener = rt::guard(inner_listener);
    let match_ = MatcherBase::<*const ZoneVector<*mut T>, ZoneVector<*mut T>>::MatchAndExplain(
        matcher as *const MatcherBase<*const ZoneVector<*mut T>, ZoneVector<*mut T>>,
        value,
        inner_listener as *mut MatchResultListener,
    );
    internal_UniversalPrint_T_ostream_ptr_1190_789cb::<T>(value, MatchResultListener::stream(listener));
    {
        rt::temp!(t_1, basic_string<i8>);
        StringMatchResultListener::str_(t_1.p(), inner_listener);
        PrintIfNotEmpty(t_1.live(), MatchResultListener::stream(listener));
    }
    match_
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
    pub unsafe fn Matches<T: Copy>(
        matcher_tuple: *const __Cr_tuple_39ed7<Matcher<T>>,
        value_tuple: *const __Cr_tuple_39ed7<T>,
    ) -> bool {
        TuplePrefix_0::Matches::<*const __Cr_tuple_39ed7<Matcher<T>>, *const __Cr_tuple_39ed7<T>>(
            matcher_tuple,
            value_tuple,
        ) && <MatcherBase<T>>::Matches(
            __Cr_get_T_1094_2d401::<Matcher<T>>(matcher_tuple) as *const MatcherBase<T>,
            __Cr_get_T_1094_2d401::<T>(value_tuple),
        )
    }
}

/// The base case.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TuplePrefix_0 {
    pub _empty: u8,
}

impl TuplePrefix_0 {
    #[inline]
    pub unsafe fn Matches<T: Copy, U: Copy>(p1: T, p2: U) -> bool { true }
}

/// TupleMatches(matcher_tuple, value_tuple) returns true if and only if
/// all matchers in matcher_tuple match the corresponding fields in
/// value_tuple.  It is a compiler error if matcher_tuple and
/// value_tuple have different number of fields or incompatible field
/// types.
pub unsafe fn TupleMatches<T: Copy>(
    matcher_tuple: *const __Cr_tuple_39ed7<Matcher<T>>,
    value_tuple: *const __Cr_tuple_39ed7<T>,
) -> bool {
    // Makes sure that matcher_tuple and value_tuple have the same
    // number of fields.
    TuplePrefix::<1>::Matches::<T>(matcher_tuple, value_tuple)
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
pub type TransformTupleValuesHelper_7e70 = TransformTupleValuesHelper<
    __Cr_tuple_39ed7<*const i8>,
    CastAndAppendTransform<*const basic_string<i8>>,
    back_insert_iterator<vector_Matcher_string_ref>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_0320 = TransformTupleValuesHelper<
    tuple_i32_i32_i32_i32_i32_i32,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<vector_Matcher_i32_ref>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_ad86 = TransformTupleValuesHelper<
    tuple_i32_i32_i32_i32_i32_i32,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<vector_Matcher_u8_ref>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_84ce = TransformTupleValuesHelper<
    tuple_i32_i32_i32_i32,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<vector_Matcher_i32_ref>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_0cd7 = TransformTupleValuesHelper<
    tuple_i32_i32_i32_i32,
    CastAndAppendTransform<*const u32>,
    back_insert_iterator<vector_Matcher_u32_ref>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_6d91 = TransformTupleValuesHelper<
    tuple_i32_i32_i32,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<vector_Matcher_i32_ref>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_c0f3 = TransformTupleValuesHelper<
    tuple_i32_i32_i32,
    CastAndAppendTransform<*const u8>,
    back_insert_iterator<vector_Matcher_u8_ref>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_tuple_i32_i32_406f = TransformTupleValuesHelper<
    tuple_i32_i32,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<vector_Matcher_i32_ref>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_tuple_i32_1e54 = TransformTupleValuesHelper<
    __Cr_tuple_39ed7<i32>,
    CastAndAppendTransform<*const i32>,
    back_insert_iterator<vector_Matcher_i32_ref>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_tuple_mutrtcvoid_eb5e = TransformTupleValuesHelper<
    __Cr_tuple_39ed7<*mut rt::c_void>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<vector_Matcher_Node_ptr_ref>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_2823 = TransformTupleValuesHelper<
    tuple_BasicBlock_ptr_BasicBlock_ptr,
    CastAndAppendTransform<*const *mut BasicBlock>,
    back_insert_iterator<vector_Matcher_BasicBlock_ptr_ref>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_72a0 = TransformTupleValuesHelper<
    __Cr_tuple_39ed7<*mut BasicBlock>,
    CastAndAppendTransform<*const *mut BasicBlock>,
    back_insert_iterator<vector_Matcher_BasicBlock_ptr_ref>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_462c = TransformTupleValuesHelper<
    tuple_Node_ptr_9e96,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<vector_Matcher_Node_ptr_ref>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_ba40 = TransformTupleValuesHelper<
    tuple_Node_ptr_96ef,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<vector_Matcher_Node_ptr_ref>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_a194 = TransformTupleValuesHelper<
    tuple_Node_ptr_458a,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<vector_Matcher_Node_ptr_ref>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_2638 = TransformTupleValuesHelper<
    tuple_Node_ptr_Node_ptr_Node_ptr,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<vector_Matcher_Node_ptr_ref>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_dcb0 = TransformTupleValuesHelper<
    tuple_Node_ptr_Node_ptr,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<vector_Matcher_Node_ptr_ref>,
>;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_tuple_Node_ptr_727d = TransformTupleValuesHelper<
    __Cr_tuple_39ed7<*mut Node>,
    CastAndAppendTransform<*const *mut Node>,
    back_insert_iterator<vector_Matcher_Node_ptr_ref>,
>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<Tuple, Func, OutIter, const kRemainingSize: usize>
{
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Tuple, Func, OutIter)>,
}

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_7e70_IterateOverTuple_tuple_const_i8_ptr_1 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        __Cr_tuple_39ed7<*const i8>,
        CastAndAppendTransform<*const basic_string<i8>>,
        back_insert_iterator<vector_Matcher_string_ref>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_0320_IterateOverTuple_tuple_i32_i32_i32_i32_i32_i32_1 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32_i32_i32_i32,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<vector_Matcher_i32_ref>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_0320_IterateOverTuple_tuple_i32_i32_i32_i32_i32_i32_2 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32_i32_i32_i32,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<vector_Matcher_i32_ref>,
        2,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_0320_IterateOverTuple_tuple_i32_i32_i32_i32_i32_i32_3 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32_i32_i32_i32,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<vector_Matcher_i32_ref>,
        3,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_0320_IterateOverTuple_tuple_i32_i32_i32_i32_i32_i32_4 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32_i32_i32_i32,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<vector_Matcher_i32_ref>,
        4,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_0320_IterateOverTuple_tuple_i32_i32_i32_i32_i32_i32_5 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32_i32_i32_i32,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<vector_Matcher_i32_ref>,
        5,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_0320_IterateOverTuple_tuple_i32_i32_i32_i32_i32_i32_6 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32_i32_i32_i32,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<vector_Matcher_i32_ref>,
        6,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_ad86_IterateOverTuple_tuple_i32_i32_i32_i32_i32_i32_1 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32_i32_i32_i32,
        CastAndAppendTransform<*const u8>,
        back_insert_iterator<vector_Matcher_u8_ref>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_ad86_IterateOverTuple_tuple_i32_i32_i32_i32_i32_i32_2 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32_i32_i32_i32,
        CastAndAppendTransform<*const u8>,
        back_insert_iterator<vector_Matcher_u8_ref>,
        2,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_ad86_IterateOverTuple_tuple_i32_i32_i32_i32_i32_i32_3 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32_i32_i32_i32,
        CastAndAppendTransform<*const u8>,
        back_insert_iterator<vector_Matcher_u8_ref>,
        3,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_ad86_IterateOverTuple_tuple_i32_i32_i32_i32_i32_i32_4 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32_i32_i32_i32,
        CastAndAppendTransform<*const u8>,
        back_insert_iterator<vector_Matcher_u8_ref>,
        4,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_ad86_IterateOverTuple_tuple_i32_i32_i32_i32_i32_i32_5 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32_i32_i32_i32,
        CastAndAppendTransform<*const u8>,
        back_insert_iterator<vector_Matcher_u8_ref>,
        5,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_ad86_IterateOverTuple_tuple_i32_i32_i32_i32_i32_i32_6 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32_i32_i32_i32,
        CastAndAppendTransform<*const u8>,
        back_insert_iterator<vector_Matcher_u8_ref>,
        6,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_84ce_IterateOverTuple_tuple_i32_i32_i32_i32_1 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32_i32,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<vector_Matcher_i32_ref>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_84ce_IterateOverTuple_tuple_i32_i32_i32_i32_2 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32_i32,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<vector_Matcher_i32_ref>,
        2,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_84ce_IterateOverTuple_tuple_i32_i32_i32_i32_3 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32_i32,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<vector_Matcher_i32_ref>,
        3,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_84ce_IterateOverTuple_tuple_i32_i32_i32_i32_4 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32_i32,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<vector_Matcher_i32_ref>,
        4,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_0cd7_IterateOverTuple_tuple_i32_i32_i32_i32_1 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32_i32,
        CastAndAppendTransform<*const u32>,
        back_insert_iterator<vector_Matcher_u32_ref>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_0cd7_IterateOverTuple_tuple_i32_i32_i32_i32_2 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32_i32,
        CastAndAppendTransform<*const u32>,
        back_insert_iterator<vector_Matcher_u32_ref>,
        2,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_0cd7_IterateOverTuple_tuple_i32_i32_i32_i32_3 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32_i32,
        CastAndAppendTransform<*const u32>,
        back_insert_iterator<vector_Matcher_u32_ref>,
        3,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_0cd7_IterateOverTuple_tuple_i32_i32_i32_i32_4 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32_i32,
        CastAndAppendTransform<*const u32>,
        back_insert_iterator<vector_Matcher_u32_ref>,
        4,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_6d91_IterateOverTuple_tuple_i32_i32_i32_1 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<vector_Matcher_i32_ref>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_6d91_IterateOverTuple_tuple_i32_i32_i32_2 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<vector_Matcher_i32_ref>,
        2,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_6d91_IterateOverTuple_tuple_i32_i32_i32_3 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<vector_Matcher_i32_ref>,
        3,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_c0f3_IterateOverTuple_tuple_i32_i32_i32_1 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32,
        CastAndAppendTransform<*const u8>,
        back_insert_iterator<vector_Matcher_u8_ref>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_c0f3_IterateOverTuple_tuple_i32_i32_i32_2 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32,
        CastAndAppendTransform<*const u8>,
        back_insert_iterator<vector_Matcher_u8_ref>,
        2,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_c0f3_IterateOverTuple_tuple_i32_i32_i32_3 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32_i32,
        CastAndAppendTransform<*const u8>,
        back_insert_iterator<vector_Matcher_u8_ref>,
        3,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_tuple_i32_i32_406f_IterateOverTuple_tuple_i32_i32_1 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<vector_Matcher_i32_ref>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_tuple_i32_i32_406f_IterateOverTuple_tuple_i32_i32_2 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_i32_i32,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<vector_Matcher_i32_ref>,
        2,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_tuple_i32_1e54_IterateOverTuple_tuple_i32_1 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        __Cr_tuple_39ed7<i32>,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<vector_Matcher_i32_ref>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_tuple_mutrtcvoid_eb5e_IterateOverTuple_tuple_mutrtcvoid_1 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        __Cr_tuple_39ed7<*mut rt::c_void>,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_2823_IterateOverTuple_0966 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_BasicBlock_ptr_BasicBlock_ptr,
        CastAndAppendTransform<*const *mut BasicBlock>,
        back_insert_iterator<vector_Matcher_BasicBlock_ptr_ref>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_2823_IterateOverTuple_4070 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_BasicBlock_ptr_BasicBlock_ptr,
        CastAndAppendTransform<*const *mut BasicBlock>,
        back_insert_iterator<vector_Matcher_BasicBlock_ptr_ref>,
        2,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_72a0_IterateOverTuple_tuple_BasicBlock_ptr_1 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        __Cr_tuple_39ed7<*mut BasicBlock>,
        CastAndAppendTransform<*const *mut BasicBlock>,
        back_insert_iterator<vector_Matcher_BasicBlock_ptr_ref>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_462c_IterateOverTuple_ce19 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_Node_ptr_9e96,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_462c_IterateOverTuple_5638 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_Node_ptr_9e96,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        2,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_462c_IterateOverTuple_628a =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_Node_ptr_9e96,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        3,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_462c_IterateOverTuple_51a3 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_Node_ptr_9e96,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        4,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_462c_IterateOverTuple_d8f6 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_Node_ptr_9e96,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        5,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_462c_IterateOverTuple_c042 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_Node_ptr_9e96,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        6,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_ba40_IterateOverTuple_1757 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_Node_ptr_96ef,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_ba40_IterateOverTuple_9fd2 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_Node_ptr_96ef,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        2,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_ba40_IterateOverTuple_874e =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_Node_ptr_96ef,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        3,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_ba40_IterateOverTuple_5b4b =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_Node_ptr_96ef,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        4,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_ba40_IterateOverTuple_8b65 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_Node_ptr_96ef,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        5,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_a194_IterateOverTuple_171b =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_Node_ptr_458a,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_a194_IterateOverTuple_4e79 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_Node_ptr_458a,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        2,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_a194_IterateOverTuple_3ead =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_Node_ptr_458a,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        3,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_a194_IterateOverTuple_53de =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_Node_ptr_458a,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        4,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_2638_IterateOverTuple_d041 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_Node_ptr_Node_ptr_Node_ptr,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_2638_IterateOverTuple_1cf3 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_Node_ptr_Node_ptr_Node_ptr,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        2,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_2638_IterateOverTuple_15ea =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_Node_ptr_Node_ptr_Node_ptr,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        3,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_dcb0_IterateOverTuple_tuple_Node_ptr_Node_ptr_1 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_Node_ptr_Node_ptr,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        1,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_dcb0_IterateOverTuple_tuple_Node_ptr_Node_ptr_2 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        tuple_Node_ptr_Node_ptr,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        2,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_tuple_Node_ptr_727d_IterateOverTuple_tuple_Node_ptr_1 =
    internal_TransformTupleValuesHelper_IterateOverTuple_0eaf9<
        __Cr_tuple_39ed7<*mut Node>,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
        1,
    >;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct internal_TransformTupleValuesHelper_IterateOverTuple_3d225<Tuple, Func, OutIter> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<(Tuple, Func, OutIter)>,
}

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_7e70_IterateOverTuple_tuple_const_i8_ptr_0 =
    internal_TransformTupleValuesHelper_IterateOverTuple_3d225<
        __Cr_tuple_39ed7<*const i8>,
        CastAndAppendTransform<*const basic_string<i8>>,
        back_insert_iterator<vector_Matcher_string_ref>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_0320_IterateOverTuple_tuple_i32_i32_i32_i32_i32_i32_0 =
    internal_TransformTupleValuesHelper_IterateOverTuple_3d225<
        tuple_i32_i32_i32_i32_i32_i32,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<vector_Matcher_i32_ref>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_ad86_IterateOverTuple_tuple_i32_i32_i32_i32_i32_i32_0 =
    internal_TransformTupleValuesHelper_IterateOverTuple_3d225<
        tuple_i32_i32_i32_i32_i32_i32,
        CastAndAppendTransform<*const u8>,
        back_insert_iterator<vector_Matcher_u8_ref>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_84ce_IterateOverTuple_tuple_i32_i32_i32_i32_0 =
    internal_TransformTupleValuesHelper_IterateOverTuple_3d225<
        tuple_i32_i32_i32_i32,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<vector_Matcher_i32_ref>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_0cd7_IterateOverTuple_tuple_i32_i32_i32_i32_0 =
    internal_TransformTupleValuesHelper_IterateOverTuple_3d225<
        tuple_i32_i32_i32_i32,
        CastAndAppendTransform<*const u32>,
        back_insert_iterator<vector_Matcher_u32_ref>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_6d91_IterateOverTuple_tuple_i32_i32_i32_0 =
    internal_TransformTupleValuesHelper_IterateOverTuple_3d225<
        tuple_i32_i32_i32,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<vector_Matcher_i32_ref>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_c0f3_IterateOverTuple_tuple_i32_i32_i32_0 =
    internal_TransformTupleValuesHelper_IterateOverTuple_3d225<
        tuple_i32_i32_i32,
        CastAndAppendTransform<*const u8>,
        back_insert_iterator<vector_Matcher_u8_ref>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_tuple_i32_i32_406f_IterateOverTuple_tuple_i32_i32_0 =
    internal_TransformTupleValuesHelper_IterateOverTuple_3d225<
        tuple_i32_i32,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<vector_Matcher_i32_ref>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_tuple_i32_1e54_IterateOverTuple_tuple_i32_0 =
    internal_TransformTupleValuesHelper_IterateOverTuple_3d225<
        __Cr_tuple_39ed7<i32>,
        CastAndAppendTransform<*const i32>,
        back_insert_iterator<vector_Matcher_i32_ref>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_tuple_mutrtcvoid_eb5e_IterateOverTuple_tuple_mutrtcvoid_0 =
    internal_TransformTupleValuesHelper_IterateOverTuple_3d225<
        __Cr_tuple_39ed7<*mut rt::c_void>,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_2823_IterateOverTuple_a21e =
    internal_TransformTupleValuesHelper_IterateOverTuple_3d225<
        tuple_BasicBlock_ptr_BasicBlock_ptr,
        CastAndAppendTransform<*const *mut BasicBlock>,
        back_insert_iterator<vector_Matcher_BasicBlock_ptr_ref>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_72a0_IterateOverTuple_tuple_BasicBlock_ptr_0 =
    internal_TransformTupleValuesHelper_IterateOverTuple_3d225<
        __Cr_tuple_39ed7<*mut BasicBlock>,
        CastAndAppendTransform<*const *mut BasicBlock>,
        back_insert_iterator<vector_Matcher_BasicBlock_ptr_ref>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_462c_IterateOverTuple_cacd =
    internal_TransformTupleValuesHelper_IterateOverTuple_3d225<
        tuple_Node_ptr_9e96,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_ba40_IterateOverTuple_221b =
    internal_TransformTupleValuesHelper_IterateOverTuple_3d225<
        tuple_Node_ptr_96ef,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_a194_IterateOverTuple_10a6 =
    internal_TransformTupleValuesHelper_IterateOverTuple_3d225<
        tuple_Node_ptr_458a,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_2638_IterateOverTuple_32b9 =
    internal_TransformTupleValuesHelper_IterateOverTuple_3d225<
        tuple_Node_ptr_Node_ptr_Node_ptr,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_dcb0_IterateOverTuple_tuple_Node_ptr_Node_ptr_0 =
    internal_TransformTupleValuesHelper_IterateOverTuple_3d225<
        tuple_Node_ptr_Node_ptr,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
    >;

#[cfg(feature = "unittests")]
pub type TransformTupleValuesHelper_tuple_Node_ptr_727d_IterateOverTuple_tuple_Node_ptr_0 =
    internal_TransformTupleValuesHelper_IterateOverTuple_3d225<
        __Cr_tuple_39ed7<*mut Node>,
        CastAndAppendTransform<*const *mut Node>,
        back_insert_iterator<vector_Matcher_Node_ptr_ref>,
    >;

impl<Tuple: Copy, T: Copy, U: Copy>
    internal_TransformTupleValuesHelper_IterateOverTuple_3d225<
        Tuple,
        CastAndAppendTransform<*const T>,
        back_insert_iterator<__Cr_vector_a38e9<U, allocator<U>>>,
    >
{
    #[inline]
    pub unsafe fn call(
        self,
        p1: CastAndAppendTransform<*const T>,
        p2: *const Tuple,
        out: back_insert_iterator<__Cr_vector_a38e9<U, allocator<U>>>,
    ) -> back_insert_iterator<__Cr_vector_a38e9<U, allocator<U>>> {
        out
    }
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
    pub unsafe fn MatchAndExplain<T: Copy>(self, p1: T, p2: *mut ostream) -> bool { true }

    #[inline]
    pub unsafe fn DescribeTo(self, os: *mut ostream) { op_shl_char_traits_i8_i8_ptr(os, c"is anything".as_ptr()); }

    #[inline]
    pub unsafe fn DescribeNegationTo(self, os: *mut ostream) {
        // This is mostly for completeness' sake, as it's not very useful
        // to write Not(A<bool>()).  However we cannot completely rule out
        // such a possibility, and it doesn't hurt to be prepared.
        op_shl_char_traits_i8_i8_ptr(os, c"never matches".as_ptr());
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
    pub unsafe fn DescribeTo(self, os: *mut ostream) { op_shl_char_traits_i8_i8_ptr(os, c"is NULL".as_ptr()); }

    #[inline]
    pub unsafe fn DescribeNegationTo(self, os: *mut ostream) {
        op_shl_char_traits_i8_i8_ptr(os, c"isn't NULL".as_ptr());
    }
}

/// Polymorphic helper functions for narrow and wide string matchers.
#[inline]
pub unsafe fn CaseInsensitiveCStringEquals(lhs: *const i8, rhs: *const i8) -> bool {
    String_::CaseInsensitiveCStringEquals(lhs, rhs)
}

/// VariadicMatcher is used for the variadic implementation of
/// AllOf(m_1, m_2, ...) and AnyOf(m_1, m_2, ...).
/// CombiningMatcher<T> is used to recursively combine the provided matchers
/// (of type Args...).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariadicMatcher<Args0, T> {
    pub matchers_: __Cr_tuple_273e7<Args0, Args0, T>,
    pub _of: std::marker::PhantomData<Args0>,
}

#[cfg(feature = "unittests")]
pub type VariadicMatcher_AllOfMatcherImpl_b64e = VariadicMatcher<Matcher<*mut Node>, __tuple_impl_aaf5>;

#[cfg(feature = "unittests")]
pub type VariadicMatcher_AnyOfMatcherImpl_211b =
    VariadicMatcher<PolymorphicMatcher<HasSubstrMatcher_string>, __tuple_impl_dde8>;

#[cfg(feature = "unittests")]
pub type VariadicMatcher_AnyOfMatcherImpl_3442 = VariadicMatcher<EqMatcher<i32>, __tuple_impl_6f1a>;

/// Implements the AnyOf(m1, m2) matcher for a particular argument type
/// T.  We do not nest it inside the AnyOfMatcher class template, as
/// that will prevent different instantiations of AnyOfMatcher from
/// sharing the same EitherOfMatcherImpl<T> class.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyOfMatcherImpl<T, U = Matcher_TryAbortResult_ref> {
    pub base: MatcherInterface<T>,
    pub matchers_: __Cr_vector_a38e9<U, allocator<U>>,
    pub _of: std::marker::PhantomData<T>,
}

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyOfMatcherImpl_vtable<T, U = Matcher_TryAbortResult_ref> {
    pub destroy: unsafe fn(*mut AnyOfMatcherImpl<T, U>),
    pub delete: unsafe fn(*mut AnyOfMatcherImpl<T, U>),
    pub DescribeTo: unsafe fn(*const AnyOfMatcherImpl<T, U>, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const AnyOfMatcherImpl<T, U>, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const AnyOfMatcherImpl<T, U>, T, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub type AnyOfMatcherImpl_string_ref = AnyOfMatcherImpl<*const basic_string<i8>, Matcher_string_ref>;

#[cfg(feature = "unittests")]
pub type AnyOfMatcherImpl_string_ref_vtable = AnyOfMatcherImpl_vtable<*const basic_string<i8>, Matcher_string_ref>;

#[cfg(feature = "unittests")]
pub type AnyOfMatcherImpl_Node_ptr_ref = AnyOfMatcherImpl<*const *mut Node, Matcher<*const *mut Node, *mut Node>>;

#[cfg(feature = "unittests")]
pub type AnyOfMatcherImpl_Node_ptr_ref_vtable =
    AnyOfMatcherImpl_vtable<*const *mut Node, Matcher<*const *mut Node, *mut Node>>;

/// For implementing ASSERT_THAT() and EXPECT_THAT().  The template
/// argument M must be a type that can be converted to a matcher.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PredicateFormatterFromMatcher<M> {
    pub matcher_: M,
}

impl<T: Copy> PredicateFormatterFromMatcher<ElementsAreArrayMatcher<T>> {
    #[inline]
    pub unsafe fn internal_dtor_ce5d9(this: *mut Self) {
        ElementsAreArrayMatcher::<T>::dtor(&raw mut (*this).matcher_);
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, m: *mut ElementsAreArrayMatcher<T>)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        ElementsAreArrayMatcher::<T>::ctor(&raw mut (*this).matcher_, m);
    }
}

pub type PredicateFormatterFromMatcher_c883 =
    PredicateFormatterFromMatcher<ElementsAreMatcher<__Cr_tuple_39ed7<*const i8>>>;

pub type PredicateFormatterFromMatcher_ElementsAreMatcher_tuple_i32 =
    PredicateFormatterFromMatcher<ElementsAreMatcher<__Cr_tuple_39ed7<i32>>>;

pub type PredicateFormatterFromMatcher_efc4 =
    PredicateFormatterFromMatcher<ElementsAreMatcher<__Cr_tuple_39ed7<*mut rt::c_void>>>;

pub type PredicateFormatterFromMatcher_f3f0 =
    PredicateFormatterFromMatcher<ElementsAreMatcher<__Cr_tuple_39ed7<*mut BasicBlock>>>;

pub type PredicateFormatterFromMatcher_3f99 =
    PredicateFormatterFromMatcher<ElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>>;

pub type PredicateFormatterFromMatcher_EqMatcher_string = PredicateFormatterFromMatcher<EqMatcher<basic_string<i8>>>;

pub type PredicateFormatterFromMatcher_ee2c =
    PredicateFormatterFromMatcher<UnorderedElementsAreMatcher<__Cr_tuple_39ed7<*mut Node>>>;

pub type PredicateFormatterFromMatcher_2e3d = PredicateFormatterFromMatcher<VariadicMatcher<i32, __tuple_impl_8f24>>;

pub type PredicateFormatterFromMatcher_4ab1 =
    PredicateFormatterFromMatcher<VariadicMatcher<*mut Node, __tuple_impl_cd0d>>;

impl<M: Copy> PredicateFormatterFromMatcher<M> {
    #[inline]
    pub unsafe fn new(m: M) -> Self { Self { matcher_: m } }
}

/// A helper function for converting a matcher to a predicate-formatter
/// without the user needing to explicitly write the type.  This is
/// used for implementing ASSERT_THAT() and EXPECT_THAT().
/// Implementation detail: 'matcher' is received by-value to force decaying.
#[inline]
pub unsafe fn internal_MakePredicateFormatterFromMatcher_T_1737_827cb<M: Copy>(
    matcher: M,
) -> PredicateFormatterFromMatcher<M> {
    PredicateFormatterFromMatcher::<M>::new(matcher)
}

#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn internal_MakePredicateFormatterFromMatcher_T_1737_f3c7d<T: Copy>(
    ret: *mut PredicateFormatterFromMatcher<ElementsAreArrayMatcher<T>>,
    matcher: *mut ElementsAreArrayMatcher<T>,
) where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    {
        rt::temp!(t_1, ElementsAreArrayMatcher<T>);
        ElementsAreArrayMatcher::<T>::ctor(t_1.p(), matcher);
        PredicateFormatterFromMatcher::<ElementsAreArrayMatcher<T>>::ctor(ret, t_1.live());
    }
}

/// Implements floating point equality matcher as a Matcher<T>.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatingEqMatcher_Impl<T> {
    pub base: MatcherInterface<T>,
    pub expected_: f64,
    pub nan_eq_nan_: bool,
    /// max_abs_error will be used for value comparison when >= 0.
    pub max_abs_error_: f64,
    pub _of: std::marker::PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FloatingEqMatcher_Impl_vtable<T> {
    pub destroy: unsafe fn(*mut FloatingEqMatcher_Impl<T>),
    pub delete: unsafe fn(*mut FloatingEqMatcher_Impl<T>),
    pub DescribeTo: unsafe fn(*const FloatingEqMatcher_Impl<T>, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const FloatingEqMatcher_Impl<T>, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const FloatingEqMatcher_Impl<T>, T, *mut MatchResultListener) -> bool,
}

impl<T: Copy> FloatingEqMatcher_Impl<T> {
    #[inline]
    pub unsafe fn HasMaxAbsError(this: *const Self) -> bool { (*this).max_abs_error_ >= 0.0 }
}

/// Holds the logic common to ContainsMatcherImpl and EachMatcherImpl.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuantifierMatcherImpl<Container> {
    pub base: MatcherInterface<Container>,
    pub inner_matcher_: Matcher<*const *mut Node, *mut Node>,
    pub _of: std::marker::PhantomData<Container>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct QuantifierMatcherImpl_vtable<Container> {
    pub destroy: unsafe fn(*mut QuantifierMatcherImpl<Container>),
    pub delete: unsafe fn(*mut QuantifierMatcherImpl<Container>),
    pub DescribeTo: unsafe fn(*const QuantifierMatcherImpl<Container>, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const QuantifierMatcherImpl<Container>, *mut ostream),
    pub MatchAndExplain:
        unsafe fn(*const QuantifierMatcherImpl<Container>, Container, *mut MatchResultListener) -> bool,
}

/// Implements Contains(element_matcher) for the given argument type Container.
/// Symmetric to EachMatcherImpl.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainsMatcherImpl<Container> {
    pub base: QuantifierMatcherImpl<Container>,
    pub _of: std::marker::PhantomData<Container>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContainsMatcherImpl_vtable<Container> {
    pub destroy: unsafe fn(*mut ContainsMatcherImpl<Container>),
    pub delete: unsafe fn(*mut ContainsMatcherImpl<Container>),
    pub DescribeTo: unsafe fn(*const ContainsMatcherImpl<Container>, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const ContainsMatcherImpl<Container>, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const ContainsMatcherImpl<Container>, Container, *mut MatchResultListener) -> bool,
}

/// Implements ElementsAre() and ElementsAreArray().
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsAreMatcherImpl<Container, T = Matcher_i32_ref> {
    pub base: MatcherInterface<Container>,
    pub matchers_: __Cr_vector_a38e9<T, allocator<T>>,
    pub _of: std::marker::PhantomData<Container>,
}

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImpl_span_const_i32_ref = ElementsAreMatcherImpl<*const __Cr_span_af3c9<i32, *const i32>>;

#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsAreMatcherImpl_vtable<Container, T = Matcher_i32_ref> {
    pub destroy: unsafe fn(*mut ElementsAreMatcherImpl<Container, T>),
    pub delete: unsafe fn(*mut ElementsAreMatcherImpl<Container, T>),
    pub DescribeTo: unsafe fn(*const ElementsAreMatcherImpl<Container, T>, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const ElementsAreMatcherImpl<Container, T>, *mut ostream),
    pub MatchAndExplain:
        unsafe fn(*const ElementsAreMatcherImpl<Container, T>, Container, *mut MatchResultListener) -> bool,
}

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImpl_span_const_i32_ref_vtable =
    ElementsAreMatcherImpl_vtable<*const __Cr_span_af3c9<i32, *const i32>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImpl_vector_u8_ref = ElementsAreMatcherImpl<*const vector_JsType, Matcher<*const u8, u8>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImpl_vector_u8_ref_vtable =
    ElementsAreMatcherImpl_vtable<*const vector_JsType, Matcher<*const u8, u8>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImpl_vector_u16_ref = ElementsAreMatcherImpl<*const vector_u16, Matcher<*const u16, u16>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImpl_vector_u16_ref_vtable =
    ElementsAreMatcherImpl_vtable<*const vector_u16, Matcher<*const u16, u16>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImpl_u32_array_ref = ElementsAreMatcherImpl<*const [u32; 4], Matcher<*const u32, u32>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImpl_u32_array_ref_vtable =
    ElementsAreMatcherImpl_vtable<*const [u32; 4], Matcher<*const u32, u32>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImpl_ZoneVector_BasicBlock_ptr_ref =
    ElementsAreMatcherImpl<*const ZoneVector<*mut BasicBlock>, Matcher<*const *mut BasicBlock, *mut BasicBlock>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImpl_ZoneVector_BasicBlock_ptr_ref_vtable =
    ElementsAreMatcherImpl_vtable<*const ZoneVector<*mut BasicBlock>, Matcher<*const *mut BasicBlock, *mut BasicBlock>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImpl_BasicBlock_ref =
    ElementsAreMatcherImpl<*const BasicBlock, Matcher<*const *mut Node, *mut Node>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImpl_BasicBlock_ref_vtable =
    ElementsAreMatcherImpl_vtable<*const BasicBlock, Matcher<*const *mut Node, *mut Node>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImpl_Inputs_ref =
    ElementsAreMatcherImpl<*const Node_Inputs, Matcher<*const *mut Node, *mut Node>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImpl_Inputs_ref_vtable =
    ElementsAreMatcherImpl_vtable<*const Node_Inputs, Matcher<*const *mut Node, *mut Node>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImpl_Uses_ref =
    ElementsAreMatcherImpl<*const Node_Uses, Matcher<*const *mut Node, *mut Node>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImpl_Uses_ref_vtable =
    ElementsAreMatcherImpl_vtable<*const Node_Uses, Matcher<*const *mut Node, *mut Node>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImpl_BitMask_u32_16_ref = ElementsAreMatcherImpl<*const BitMask<u32, 16>>;

#[cfg(feature = "unittests")]
pub type ElementsAreMatcherImpl_BitMask_u32_16_ref_vtable = ElementsAreMatcherImpl_vtable<*const BitMask<u32, 16>>;

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> ElementsAreMatcherImpl<*const T, U> {
    #[inline]
    pub unsafe fn Elements(ret: *mut Message, count: usize) {
        *ret = {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Message::new(Message::op_shl_const_i8(
                Message::op_shl_usize(t_1.live(), count),
                if count == 1 { c" element".as_ptr() } else { c" elements".as_ptr() },
            ))
        };
    }

    #[inline]
    pub unsafe fn count(this: *const Self) -> usize {
        __Cr_vector_a38e9::<U, allocator<U>>::size(&raw const (*this).matchers_)
    }
}

/// Connectivity matrix of (elements X matchers), in element-major order.
/// Initially, there are no edges.
/// Use NextGraph() to iterate over all possible edge configurations.
/// Use Randomize() to generate a random edge configuration.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchMatrix {
    pub num_elements_: usize,
    pub num_matchers_: usize,
    /// Each element is a char interpreted as bool. They are stored as a
    /// flattened array in lhs-major order, use 'SpaceIndex()' to translate
    /// a (ilhs, irhs) matrix coordinate into an offset.
    pub matched_: vector_i8,
}

impl rt::Destroy for MatchMatrix {
    #[inline(always)]
    unsafe fn destroy(this: *mut MatchMatrix) { MatchMatrix::dtor(this) }
}

impl MatchMatrix {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_i8::__Cr_dtor_6810b(&raw mut (*this).matched_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, num_elements: usize, num_matchers: usize) {
        (*this).num_elements_ = num_elements;
        (*this).num_matchers_ = num_matchers;
        vector_i8::__Cr_ctor_usize_T_653eb(
            &raw mut (*this).matched_,
            (*this).num_elements_.wrapping_mul((*this).num_matchers_),
            &0,
        );
    }

    #[inline]
    pub unsafe fn LhsSize(this: *const Self) -> usize { (*this).num_elements_ }

    #[inline]
    pub unsafe fn RhsSize(this: *const Self) -> usize { (*this).num_matchers_ }

    #[inline]
    pub unsafe fn HasEdge(this: *const Self, ilhs: usize, irhs: usize) -> bool {
        *vector_i8::op_index_const(&raw const (*this).matched_, Self::SpaceIndex(this, ilhs, irhs)) == 1
    }

    #[inline]
    pub unsafe fn SetEdge(this: *mut Self, ilhs: usize, irhs: usize, b: bool) {
        *vector_i8::op_index(&raw mut (*this).matched_, Self::SpaceIndex(this, ilhs, irhs)) =
            if b { 1i32 } else { 0i32 } as i8;
    }

    #[inline]
    pub unsafe fn SpaceIndex(this: *const Self, ilhs: usize, irhs: usize) -> usize {
        ilhs.wrapping_mul((*this).num_matchers_).wrapping_add(irhs)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedMatcherRequire {
    pub _empty: u8,
}

pub type UnorderedMatcherRequire_Flags = u32;
impl UnorderedMatcherRequire {
    pub const Superset: UnorderedMatcherRequire_Flags = 1 << 0;
    pub const Subset: UnorderedMatcherRequire_Flags = 1 << 1;
    pub const ExactMatch: UnorderedMatcherRequire_Flags = Self::Superset | Self::Subset;
}

/// Untyped base class for implementing UnorderedElementsAre.  By
/// putting logic that's not specific to the element type here, we
/// reduce binary bloat and increase compilation speed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedElementsAreMatcherImplBase {
    pub match_flags_: UnorderedMatcherRequire_Flags,
    pub matcher_describers_: vector_b99f,
}

impl UnorderedElementsAreMatcherImplBase {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_b99f::__Cr_dtor_6810b(&raw mut (*this).matcher_describers_); }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(matcher_flags: UnorderedMatcherRequire_Flags) -> Self {
        Self { match_flags_: matcher_flags, matcher_describers_: vector_b99f::new() }
    }

    #[inline]
    pub unsafe fn matcher_describers(this: *mut Self) -> *mut vector_b99f { &raw mut (*this).matcher_describers_ }

    #[inline]
    pub unsafe fn Elements(ret: *mut Message, n: usize) {
        *ret = {
            rt::temp!(t_1, Message);
            Message::ctor(t_1.p());
            Message::new(Message::op_shl_const_i8(
                Message::op_shl_i8_array_ref::<9>(
                    Message::op_shl_usize(t_1.live(), n),
                    c" element".as_ptr() as *const [i8; 9],
                ),
                if n == 1 { rt::EMPTY.as_ptr() } else { c"s".as_ptr() },
            ))
        };
    }

    #[inline]
    pub unsafe fn match_flags(this: *const Self) -> UnorderedMatcherRequire_Flags { (*this).match_flags_ }
}

/// Implements UnorderedElementsAre, UnorderedElementsAreArray, IsSubsetOf, and
/// IsSupersetOf.
#[cfg(feature = "unittests")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedElementsAreMatcherImpl_vtable<
    Container,
    T = UnorderedElementsAreMatcherImpl_map_UseCounterFeature_i32_ref,
> {
    pub destroy: unsafe fn(*mut T),
    pub delete: unsafe fn(*mut T),
    pub DescribeTo: unsafe fn(*const T, *mut ostream),
    pub DescribeNegationTo: unsafe fn(*const T, *mut ostream),
    pub MatchAndExplain: unsafe fn(*const T, Container, *mut MatchResultListener) -> bool,
}

/// Functor for use in TransformTuple.
/// Performs MatcherCast<Target> on an input argument of any type.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CastAndAppendTransform<Target> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Target>,
}

/// Implements UnorderedElementsAre.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnorderedElementsAreMatcher<MatcherTuple> {
    pub matchers_: MatcherTuple,
}

impl<MatcherTuple: Copy> UnorderedElementsAreMatcher<MatcherTuple> {
    #[inline]
    pub unsafe fn new(args: MatcherTuple) -> Self { Self { matchers_: args } }
}

/// Implements ElementsAre.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsAreMatcher<MatcherTuple> {
    pub matchers_: MatcherTuple,
}

impl<MatcherTuple: Copy> ElementsAreMatcher<MatcherTuple> {
    #[inline]
    pub unsafe fn internal_new_T_39c1b(args: MatcherTuple) -> Self { Self { matchers_: args } }

    #[inline]
    pub unsafe fn internal_new_T_075ad(args: *const MatcherTuple) -> Self { Self { matchers_: *args } }
}

/// Implements ElementsAreArray().
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ElementsAreArrayMatcher<T> {
    pub matchers_: __Cr_vector_a38e9<T, allocator<T>>,
}

impl<T: Copy> rt::Destroy for ElementsAreArrayMatcher<T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ElementsAreArrayMatcher<T>) { ElementsAreArrayMatcher::<T>::dtor(this) }
}

impl<T: Copy> ElementsAreArrayMatcher<T> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_ctor_T_b7b0f(&raw mut (*this).matchers_, &raw const (*p1).matchers_);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_dtor_6810b(&raw mut (*this).matchers_);
    }

    #[inline]
    pub unsafe fn internal_ctor_T_T_4225_00601(this: *mut Self, first: *const T, last: *const T)
    where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_ctor_T_T_211_ffbdf(&raw mut (*this).matchers_, first, last);
    }

    #[inline]
    pub unsafe fn internal_ctor_T_T_4225_df7f7(
        this: *mut Self,
        first: __wrap_iter<*const T>,
        last: __wrap_iter<*const T>,
    ) where
        vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
    {
        __Cr_vector_a38e9::<T, allocator<T>>::__Cr_ctor_T_T_211_49019(&raw mut (*this).matchers_, first, last);
    }
}

// ElementsAreArray(iterator_first, iterator_last)
// ElementsAreArray(pointer, count)
// ElementsAreArray(array)
// ElementsAreArray(container)
// ElementsAreArray({ e1, e2, ..., en })
//
// The ElementsAreArray() functions are like ElementsAre(...), except
// that they are given a homogeneous sequence rather than taking each
// element as a function argument. The sequence can be specified as an
// array, a pointer and count, a vector, an initializer list, or an
// STL iterator range. In each of these cases, the underlying sequence
// can be either a sequence of values or a sequence of matchers.
//
// All forms of ElementsAreArray() make a copy of the input matcher sequence.

#[inline]
pub unsafe fn testing_ElementsAreArray_T_T_4618_990e3<T: Copy>(
    ret: *mut ElementsAreArrayMatcher<T>,
    first: *const T,
    last: *const T,
) where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    ElementsAreArrayMatcher::<T>::internal_ctor_T_T_4225_00601(ret, first, last);
}

#[inline]
pub unsafe fn testing_ElementsAreArray_T_T_4618_84747<T: Copy>(
    ret: *mut ElementsAreArrayMatcher<T>,
    first: __wrap_iter<*const T>,
    last: __wrap_iter<*const T>,
) where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    ElementsAreArrayMatcher::<T>::internal_ctor_T_T_4225_df7f7(ret, first, last);
}

#[inline]
pub unsafe fn ElementsAreArray_usize<T: Copy>(ret: *mut ElementsAreArrayMatcher<T>, pointer: *const T, count: usize)
where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    testing_ElementsAreArray_T_T_4618_990e3::<T>(ret, pointer, pointer.add(count));
}

#[inline]
pub unsafe fn testing_ElementsAreArray_T_4636_9e01b<T: Copy, const N: usize>(
    ret: *mut ElementsAreArrayMatcher<T>,
    container: *const __Cr_array_b7f31<T, N>,
) where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    testing_ElementsAreArray_T_T_4618_84747::<T>(
        ret,
        __Cr_array_b7f31::<T, N>::begin_const(container),
        __Cr_array_b7f31::<T, N>::end_const(container),
    );
}

#[inline]
pub unsafe fn testing_ElementsAreArray_T_4636_857bd<T: Copy>(
    ret: *mut ElementsAreArrayMatcher<T>,
    container: *const __Cr_vector_a38e9<T, allocator<T>>,
) where
    vector__ConstructTransaction<T, allocator<T>, __Cr_vector_a38e9<T, allocator<T>>>: rt::Destroy,
{
    testing_ElementsAreArray_T_T_4618_84747::<T>(
        ret,
        __Cr_vector_a38e9::<T, allocator<T>>::begin_const(container),
        __Cr_vector_a38e9::<T, allocator<T>>::end_const(container),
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
pub const unused_: AnythingMatcher = AnythingMatcher { _empty: 0 };

pub static unused__: rt::Const<AnythingMatcher> = rt::Const::new(unused_);

/// Creates a polymorphic matcher that matches any NULL pointer.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn IsNull() -> PolymorphicMatcher<IsNullMatcher> {
    MakePolymorphicMatcher::<IsNullMatcher>(rt::zeroed!(IsNullMatcher))
}

/// Creates a matcher that matches any double argument approximately
/// equal to rhs, where two NANs are considered unequal.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn DoubleEq(rhs: f64) -> FloatingEqMatcher_f64 { FloatingEqMatcher_f64::new(rhs, false) }

/// Creates a matcher that matches any double argument approximately
/// equal to rhs, including NaN values when rhs is NaN.
#[cfg(feature = "unittests")]
#[inline]
pub unsafe fn NanSensitiveDoubleEq(rhs: f64) -> FloatingEqMatcher_f64 { FloatingEqMatcher_f64::new(rhs, true) }

// String matchers.

/// Matches a string equal to str.
#[cfg(feature = "unittests")]
pub unsafe fn StrEq<const N: usize>(ret: *mut PolymorphicMatcher<StrEqualityMatcher_string>, str_: *const [i8; N]) {
    {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, StrEqualityMatcher_string);
        StrEqualityMatcher_string::ctor_string(
            t_1.p(),
            {
                <basic_string<i8>>::ctor_0(t_2.p(), str_ as *const i8, rt::zeroed!(allocator<i8>));
                t_2.live()
            },
            true,
            true,
        );
        MakePolymorphicMatcher_StrEqualityMatcher_string(ret, t_1.live());
    }
}

/// Creates a matcher that matches any string, std::string, or C string
/// that contains the given substring.
#[cfg(feature = "unittests")]
pub unsafe fn HasSubstr<const N: usize>(
    ret: *mut PolymorphicMatcher<HasSubstrMatcher_string>,
    substring: *const [i8; N],
) {
    {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, HasSubstrMatcher_string);
        HasSubstrMatcher_string::ctor(t_1.p(), {
            <basic_string<i8>>::ctor_0(t_2.p(), substring as *const i8, rt::zeroed!(allocator<i8>));
            t_2.live()
        });
        MakePolymorphicMatcher_HasSubstrMatcher_string(ret, t_1.live());
    }
}

/// Matches a string that ends with 'suffix' (case-sensitive).
#[cfg(feature = "unittests")]
pub unsafe fn EndsWith<const N: usize>(ret: *mut PolymorphicMatcher<EndsWithMatcher_string>, suffix: *const [i8; N]) {
    {
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_1, EndsWithMatcher_string);
        EndsWithMatcher_string::ctor(t_1.p(), {
            <basic_string<i8>>::ctor_0(t_2.p(), suffix as *const i8, rt::zeroed!(allocator<i8>));
            t_2.live()
        });
        MakePolymorphicMatcher_EndsWithMatcher_string(ret, t_1.live());
    }
}

pub unsafe fn ElementsAre_i8_array_ref<const N: usize>(
    matchers: *const [i8; N],
) -> ElementsAreMatcher<__Cr_tuple_39ed7<*const i8>> {
    ElementsAreMatcher::<__Cr_tuple_39ed7<*const i8>>::internal_new_T_39c1b(make_tuple_i8_array_ref_1148::<N>(matchers))
}

pub unsafe fn ElementsAre<Args0: Copy>(matchers: Args0) -> ElementsAreMatcher<__Cr_tuple_39ed7<Args0>> {
    ElementsAreMatcher::<__Cr_tuple_39ed7<Args0>>::internal_new_T_39c1b(__Cr_make_tuple_T_1148_b019b::<Args0>(matchers))
}
