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
// From third_party/googletest/src/googlemock/include/gmock/gmock-actions.h

use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{
    Local_Object, Local_SharedArrayBuffer, MaybeLocal_Object, MaybeLocal_SharedArrayBuffer,
};
use crate::include::v8_maybe::{Maybe_bool, Maybe_u32};
use crate::lib::__functional::function::__Cr_function_fn_d0930;
use crate::lib::__optional::optional::optional_i32;
use crate::lib::__type_traits::integral_constant::{false_type, true_type};
use crate::lib::__type_traits::is_constructible::{
    __Cr_is_constructible_function_fn_ActionAdaptor_0ba90, __Cr_is_constructible_function_fn_ActionAdaptor_34226,
    __Cr_is_constructible_function_fn_ActionAdaptor_93761, __Cr_is_constructible_function_fn_ActionAdaptor_93a47,
    __Cr_is_constructible_function_fn_ActionAdaptor_9f377, __Cr_is_constructible_function_fn_ActionAdaptor_aa6ec,
    __Cr_is_constructible_function_fn_ActionAdaptor_cd231, __Cr_is_constructible_function_fn_ActionAdaptor_e5ceb,
    __Cr_is_constructible_function_fn_Lambda_0d73e, __Cr_is_constructible_function_fn_Lambda_3e32a,
    __Cr_is_constructible_function_fn_Lambda_46786, __Cr_is_constructible_function_fn_Lambda_61e77,
    __Cr_is_constructible_function_fn_Lambda_699c7, __Cr_is_constructible_function_fn_Lambda_7f5ba,
    __Cr_is_constructible_function_fn_Lambda_8da21, __Cr_is_constructible_function_fn_Lambda_a0b1b,
    __Cr_is_constructible_function_fn_Lambda_a160b, __Cr_is_constructible_function_fn_Lambda_aa2a5,
    __Cr_is_constructible_function_fn_Lambda_bde28, __Cr_is_constructible_function_fn_Lambda_c5db0,
    __Cr_is_constructible_function_fn_Lambda_dbea3, __Cr_is_constructible_function_fn_Lambda_df14c,
    __Cr_is_constructible_function_fn_Lambda_eb539, is_constructible_function_fn_00cc,
    is_constructible_function_fn_Impl_Maybe_u32, is_constructible_function_fn_Impl_usize,
};
use crate::lib::tuple::tuple;
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::node::Node;
use crate::src::copies::lib::__functional::function::{
    __Cr_function_fn_0d7c3, __Cr_function_fn_44e11, __Cr_function_fn_93622,
};
use crate::src::copies::lib::__optional::optional::optional_EmbedderStackState;
use crate::src::copies::lib::tuple::{tuple_Node_ptr_Node_ptr, tuple_usize};
use crate::test_::unittests::copies::lib::__functional::function::{
    __Cr_function_fn_0dc22, __Cr_function_fn_1027a, __Cr_function_fn_19cb2, __Cr_function_fn_1b0d8,
    __Cr_function_fn_28431, __Cr_function_fn_32119, __Cr_function_fn_3eedd, __Cr_function_fn_5b4b3,
    __Cr_function_fn_83133, __Cr_function_fn_8b189, __Cr_function_fn_8dcd8, __Cr_function_fn_96194,
    __Cr_function_fn_9bdde, __Cr_function_fn_af1d5, __Cr_function_fn_c3995, __Cr_function_fn_ccfbc,
    __Cr_function_fn_d6036, __Cr_function_fn_e17d7, __Cr_function_fn_f1fea, op_eq_854f,
    op_eq_MaybeLocal_Object_Isolate_ptr, op_eq_Maybe_bool_ab17, op_eq_Maybe_u32_bebd, op_eq_Reduction_Node_ptr,
    op_eq_bool_FunctionRef_fn, op_eq_bool_Isolate_ptr, op_eq_const_i8_ptr, op_eq_optional_EmbedderStackState,
    op_eq_optional_i32, op_eq_usize, op_eq_void, op_eq_void_1015, op_eq_void_EmbedderStackState, op_eq_void_GCConfig,
    op_eq_void_Node_ptr, op_eq_void_Node_ptr_7da9, op_eq_void_Node_ptr_Node_ptr, op_eq_void_Node_ptr_Node_ptr_u32,
    op_eq_void_e145, op_eq_void_f430, op_eq_void_f64, op_eq_void_usize,
};
use crate::test_::unittests::copies::lib::__memory::shared_ptr::{
    __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_11a94, __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_2294f,
    __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_45cfc, __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_48b18,
    __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_5ae7f, __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_8b61c,
    __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_8d3f0, __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_9eec4,
    __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_a37f9, __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_a8166,
    __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_e9cbb, __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_f4422,
    __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_f55b4, __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_f6e3c,
    __Cr_shared_ptr_Lambda_1161e, __Cr_shared_ptr_Lambda_2806f, __Cr_shared_ptr_Lambda_42247,
    __Cr_shared_ptr_Lambda_4245a, __Cr_shared_ptr_Lambda_79b59, __Cr_shared_ptr_Lambda_7c17b,
    __Cr_shared_ptr_Lambda_87819, __Cr_shared_ptr_Lambda_8a747, __Cr_shared_ptr_Lambda_9868a,
    __Cr_shared_ptr_Lambda_d39f2, __Cr_shared_ptr_Lambda_d9300, __Cr_shared_ptr_Lambda_d99cd,
    __Cr_shared_ptr_Lambda_e9951, __Cr_shared_ptr_Lambda_fffdc, __Cr_shared_ptr_State_48dc6,
    __Cr_shared_ptr_State_6ec39, __Cr_shared_ptr_State_f7f5a, make_shared_71e9,
    make_shared_OnceImpl_usize_OnceImpl_usize_0, make_shared_eb84, shared_ptr_027c, shared_ptr_Maybe_u32,
    shared_ptr_OnceImpl_usize, shared_ptr_Reduction, shared_ptr_a558, shared_ptr_i32,
};
use crate::test_::unittests::copies::lib::tuple::{
    tuple_122e, tuple_EmbedderStackState, tuple_FunctionRef_fn, tuple_GCConfig, tuple_Isolate_ptr,
    tuple_Isolate_ptr_8b82, tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_u32, tuple_Node_ptr, tuple_Node_ptr_458a,
    tuple_Node_ptr_Node_ptr_u32, tuple_f64, tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_e724,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    internal_TypedExpectation_fn_ActionAdaptor_24706, internal_TypedExpectation_fn_ActionAdaptor_2fbec,
    internal_TypedExpectation_fn_ActionAdaptor_3b0b5, internal_TypedExpectation_fn_ActionAdaptor_41776,
    internal_TypedExpectation_fn_ActionAdaptor_4dfde, internal_TypedExpectation_fn_ActionAdaptor_de4f2,
    internal_TypedExpectation_fn_ActionAdaptor_ebdfd, internal_TypedExpectation_fn_ActionAdaptor_f610c,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{Apply_function_fn_ref_015c,
    Apply_function_fn_ref_0c6c, Apply_function_fn_ref_28fd, Apply_function_fn_ref_35be, Apply_function_fn_ref_5b86, Apply_function_fn_ref_5f65,
    Apply_function_fn_ref_62cf, Apply_function_fn_ref_698d, Apply_function_fn_ref_6ba3, Apply_function_fn_ref_8581, Apply_function_fn_ref_d2db,
    Apply_function_fn_ref_dec5, Apply_function_fn_ref_e862, Apply_function_fn_ref_tuple_GCConfig, Apply_function_fn_ref_tuple_f64,
    Apply_function_fn_ref_tuple_usize, internal_Apply_function_fn_ref_tuple_Node_ptr_function_fn_ref_tuple_Node_ptr_ref_440_1510d,
    internal_Apply_function_fn_ref_tuple_Node_ptr_function_fn_ref_tuple_Node_ptr_ref_440_b930f, internal_Apply_function_fn_ref_tuple_function_fn_ref_tuple_ref_440_04f62,
    internal_Apply_function_fn_ref_tuple_function_fn_ref_tuple_ref_440_2cd3c, internal_Apply_function_fn_ref_tuple_function_fn_ref_tuple_ref_440_5d871,
internal_Apply_function_fn_ref_tuple_function_fn_ref_tuple_ref_440_88694, internal_Apply_function_fn_ref_tuple_function_fn_ref_tuple_ref_440_ff629};
use crate::test_::unittests::copies::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::{
    ImplicitCast__MaybeLocal_SharedArrayBuffer, ImplicitCast__Maybe_u32, ImplicitCast__usize,
};
use crate::test_::unittests::libplatform::default_platform_unittest::DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda;
use crate::test_::unittests::objects::value_serializer_unittest::{
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    ValueSerializerTestWithHostObject_DecodeSimpleHostObject_Test_TestBody_Lambda_3311,
    ValueSerializerTestWithHostObject_RoundTripDouble_Test_TestBody_Lambda_3218,
    ValueSerializerTestWithHostObject_RoundTripDouble_Test_TestBody_Lambda_3229,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3394,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3337,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3369,
    ValueSerializerTestWithHostObject_RoundTripRawBytes_Test_TestBody_Lambda_3263,
    ValueSerializerTestWithHostObject_RoundTripRawBytes_Test_TestBody_Lambda_3269,
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    ValueSerializerTestWithHostObject_RoundTripUint32_Test_TestBody_Lambda_3140,
    ValueSerializerTestWithHostObject_RoundTripUint32_Test_TestBody_Lambda_3151,
    ValueSerializerTestWithHostObject_RoundTripUint64_Test_TestBody_Lambda_3174,
    ValueSerializerTestWithHostObject_RoundTripUint64_Test_TestBody_Lambda_3189,
    ValueSerializerTestWithHostObject_ctor_Lambda_3054, ValueSerializerTestWithHostObject_ctor_Lambda_3059,
    ValueSerializerTestWithLimitedMemory_FailIfNoMemoryInWriteHostObject_Test_TestBody_Lambda,
    ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda,
};
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::IllegalDoDefault;

// BuiltInDefaultValueGetter<T, true>::Get() returns a
// default-constructed T value.  BuiltInDefaultValueGetter<T,
// false>::Get() crashes with an error.
//
// This primary template is used when kDefaultConstructible is true.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValueGetter_optional_EmbedderStackState_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValueGetter_optional_i32_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValueGetter_Maybe_bool_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValueGetter_Maybe_u32_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValueGetter_MaybeLocal_Object_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValueGetter_MaybeLocal_SharedArrayBuffer_1 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValueGetter_Reduction_1 {
    pub _empty: u8,
}

impl BuiltInDefaultValueGetter_optional_EmbedderStackState_1 {
    #[inline]
    pub unsafe fn Get() -> optional_EmbedderStackState { optional_EmbedderStackState::new() }
}

impl BuiltInDefaultValueGetter_optional_i32_1 {
    #[inline]
    pub unsafe fn Get() -> optional_i32 { optional_i32::__Cr_new_c1160() }
}

impl BuiltInDefaultValueGetter_Maybe_bool_1 {
    #[inline]
    pub unsafe fn Get() -> Maybe_bool { Maybe_bool::new() }
}

impl BuiltInDefaultValueGetter_Maybe_u32_1 {
    #[inline]
    pub unsafe fn Get() -> Maybe_u32 { Maybe_u32::new() }
}

impl BuiltInDefaultValueGetter_MaybeLocal_Object_1 {
    #[inline]
    pub unsafe fn Get() -> MaybeLocal_Object { MaybeLocal_Object::new() }
}

impl BuiltInDefaultValueGetter_MaybeLocal_SharedArrayBuffer_1 {
    #[inline]
    pub unsafe fn Get() -> MaybeLocal_SharedArrayBuffer { MaybeLocal_SharedArrayBuffer::new() }
}

impl BuiltInDefaultValueGetter_Reduction_1 {
    #[inline]
    pub unsafe fn Get() -> Reduction { Reduction::new(std::ptr::null_mut::<Node>()) }
}

// BuiltInDefaultValue<T>::Get() returns the "built-in" default value
// for type T, which is NULL when T is a raw pointer type, 0 when T is
// a numeric type, false when T is bool, or "" when T is string or
// std::string.  In addition, in C++11 and above, it turns a
// default-constructed T value if T is default constructible.  For any
// other type T, the built-in default T value is undefined, and the
// function will abort the process.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValue_optional_EmbedderStackState {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValue_optional_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValue_Maybe_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValue_Maybe_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValue_MaybeLocal_Object {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValue_MaybeLocal_SharedArrayBuffer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValue_Reduction {
    pub _empty: u8,
}

impl BuiltInDefaultValue_optional_EmbedderStackState {
    // This function returns true if and only if type T has a built-in default
    // value.
    #[inline]
    pub unsafe fn Exists() -> bool { true }
}

impl BuiltInDefaultValue_optional_i32 {
    #[inline]
    pub unsafe fn Exists() -> bool { true }
}

impl BuiltInDefaultValue_Maybe_bool {
    #[inline]
    pub unsafe fn Exists() -> bool { true }
}

impl BuiltInDefaultValue_Maybe_u32 {
    #[inline]
    pub unsafe fn Exists() -> bool { true }
}

impl BuiltInDefaultValue_MaybeLocal_Object {
    #[inline]
    pub unsafe fn Exists() -> bool { true }
}

impl BuiltInDefaultValue_MaybeLocal_SharedArrayBuffer {
    #[inline]
    pub unsafe fn Exists() -> bool { true }
}

impl BuiltInDefaultValue_Reduction {
    #[inline]
    pub unsafe fn Exists() -> bool { true }
}

impl BuiltInDefaultValue_optional_EmbedderStackState {
    #[inline]
    pub unsafe fn Get() -> optional_EmbedderStackState {
        BuiltInDefaultValueGetter_optional_EmbedderStackState_1::Get()
    }
}

impl BuiltInDefaultValue_optional_i32 {
    #[inline]
    pub unsafe fn Get() -> optional_i32 { BuiltInDefaultValueGetter_optional_i32_1::Get() }
}

impl BuiltInDefaultValue_Maybe_bool {
    #[inline]
    pub unsafe fn Get() -> Maybe_bool { BuiltInDefaultValueGetter_Maybe_bool_1::Get() }
}

impl BuiltInDefaultValue_Maybe_u32 {
    #[inline]
    pub unsafe fn Get() -> Maybe_u32 { BuiltInDefaultValueGetter_Maybe_u32_1::Get() }
}

impl BuiltInDefaultValue_MaybeLocal_Object {
    #[inline]
    pub unsafe fn Get() -> MaybeLocal_Object { BuiltInDefaultValueGetter_MaybeLocal_Object_1::Get() }
}

impl BuiltInDefaultValue_MaybeLocal_SharedArrayBuffer {
    #[inline]
    pub unsafe fn Get() -> MaybeLocal_SharedArrayBuffer {
        BuiltInDefaultValueGetter_MaybeLocal_SharedArrayBuffer_1::Get()
    }
}

impl BuiltInDefaultValue_Reduction {
    #[inline]
    pub unsafe fn Get() -> Reduction { BuiltInDefaultValueGetter_Reduction_1::Get() }
}

// This partial specialization defines the default values for pointer
// types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValue_const_i8_ptr {
    pub _empty: u8,
}

impl BuiltInDefaultValue_const_i8_ptr {
    #[inline]
    pub unsafe fn Exists() -> bool { true }

    #[inline]
    pub unsafe fn Get() -> *const i8 { std::ptr::null::<i8>() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValue_bool {
    pub _empty: u8,
}

impl BuiltInDefaultValue_bool {
    #[inline]
    pub unsafe fn Exists() -> bool { true }

    #[inline]
    pub unsafe fn Get() -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValue_usize {
    pub _empty: u8,
}

impl BuiltInDefaultValue_usize {
    #[inline]
    pub unsafe fn Exists() -> bool { true }

    #[inline]
    pub unsafe fn Get() -> usize { 0 }
}

// Like std::as_const from C++17.
pub unsafe fn as_const_i32(t: *mut i32) -> *const i32 { t }

pub unsafe fn as_const_Local_SharedArrayBuffer(t: *mut Local_SharedArrayBuffer) -> *const Local_SharedArrayBuffer { t }

pub unsafe fn as_const_Maybe_u32(t: *mut Maybe_u32) -> *const Maybe_u32 { t }

// An action that can only be used once.
//
// This is accepted by WillOnce, which doesn't require the underlying action to
// be copy-constructible (only move-constructible), and promises to invoke it as
// an rvalue reference. This allows the action to work with move-only types like
// std::move_only_function in a type-safe manner.
//
// For example:
//
//     // Assume we have some API that needs to accept a unique pointer to some
//     // non-copyable object Foo.
//     void AcceptUniquePointer(std::unique_ptr<Foo> foo);
//
//     // We can define an action that provides a Foo to that API. Because It
//     // has to give away its unique pointer, it must not be called more than
//     // once, so its call operator is &&-qualified.
//     struct ProvideFoo {
//       std::unique_ptr<Foo> foo;
//
//       void operator()() && {
//         AcceptUniquePointer(std::move(Foo));
//       }
//     };
//
//     // This action can be used with WillOnce.
//     EXPECT_CALL(mock, Call)
//         .WillOnce(ProvideFoo{std::make_unique<Foo>(...)});
//
//     // But a call to WillRepeatedly will fail to compile. This is correct,
//     // since the action cannot correctly be used repeatedly.
//     EXPECT_CALL(mock, Call)
//         .WillRepeatedly(ProvideFoo{std::make_unique<Foo>(...)});
//
// A less-contrived example would be an action that returns an arbitrary type,
// whose &&-qualified call operator is capable of dealing with move-only types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_b5201 {
    pub function_: __Cr_function_fn_32119,
}

impl rt::Destroy for testing_OnceAction_fn_b5201 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_b5201) { testing_OnceAction_fn_b5201::dtor(this) }
}

impl testing_OnceAction_fn_b5201 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_32119::dtor(&raw mut (*this).function_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_5842d {
    pub function_: __Cr_function_fn_44e11,
}

impl rt::Destroy for testing_OnceAction_fn_5842d {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_5842d) { testing_OnceAction_fn_5842d::dtor(this) }
}

impl testing_OnceAction_fn_5842d {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_44e11::dtor(&raw mut (*this).function_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_9f2f6 {
    pub function_: __Cr_function_fn_ccfbc,
}

impl rt::Destroy for testing_OnceAction_fn_9f2f6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_9f2f6) { testing_OnceAction_fn_9f2f6::dtor(this) }
}

impl testing_OnceAction_fn_9f2f6 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_ccfbc::dtor(&raw mut (*this).function_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_0502b {
    pub function_: __Cr_function_fn_1027a,
}

impl rt::Destroy for testing_OnceAction_fn_0502b {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_0502b) { testing_OnceAction_fn_0502b::dtor(this) }
}

impl testing_OnceAction_fn_0502b {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_1027a::dtor(&raw mut (*this).function_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_4c147 {
    pub function_: __Cr_function_fn_96194,
}

impl rt::Destroy for testing_OnceAction_fn_4c147 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_4c147) { testing_OnceAction_fn_4c147::dtor(this) }
}

impl testing_OnceAction_fn_4c147 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_96194::dtor(&raw mut (*this).function_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_4ad44 {
    pub function_: __Cr_function_fn_3eedd,
}

impl rt::Destroy for testing_OnceAction_fn_4ad44 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_4ad44) { testing_OnceAction_fn_4ad44::dtor(this) }
}

impl testing_OnceAction_fn_4ad44 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_3eedd::dtor(&raw mut (*this).function_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_a9deb {
    pub function_: __Cr_function_fn_f1fea,
}

impl rt::Destroy for testing_OnceAction_fn_a9deb {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_a9deb) { testing_OnceAction_fn_a9deb::dtor(this) }
}

impl testing_OnceAction_fn_a9deb {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_f1fea::dtor(&raw mut (*this).function_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_b2a95 {
    pub function_: __Cr_function_fn_d0930,
}

impl rt::Destroy for testing_OnceAction_fn_b2a95 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_b2a95) { testing_OnceAction_fn_b2a95::dtor(this) }
}

impl testing_OnceAction_fn_b2a95 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_d0930::dtor(&raw mut (*this).function_); }
}

impl testing_OnceAction_fn_b5201 {
    // Construct from a callable that is directly compatible with our mocked
    // signature: it accepts our function type's arguments and returns something
    // convertible to our result type.
    #[inline]
    pub unsafe fn testing_ctor_Lambda_0_Lambda_ref_462_1af06(
        this: *mut Self,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    ) {
        __Cr_function_fn_32119::__Cr_ctor_StdFunctionAdaptor_Lambda_void_StdFunctionAdaptor_Lambda_647_2893f(
            &raw mut (*this).function_,
            testing_OnceAction_fn_StdFunctionAdaptor_Lambda_885b0::new_Lambda(
                testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_cc69d { _empty: 0 },
                callable,
            ),
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_0_Lambda_ref_462_38ffd(
        this: *mut Self,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    ) {
        __Cr_function_fn_32119::__Cr_ctor_StdFunctionAdaptor_Lambda_void_StdFunctionAdaptor_Lambda_647_8c5fd(
            &raw mut (*this).function_,
            testing_OnceAction_fn_StdFunctionAdaptor_Lambda_d2f35::new_Lambda(
                testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_d2597 { _empty: 0 },
                callable,
            ),
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_0_Lambda_ref_462_fe150(
        this: *mut Self,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    ) {
        __Cr_function_fn_32119::__Cr_ctor_StdFunctionAdaptor_Lambda_void_StdFunctionAdaptor_Lambda_647_4b48c(
            &raw mut (*this).function_,
            testing_OnceAction_fn_StdFunctionAdaptor_Lambda_25131::new_Lambda(
                testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_04107 { _empty: 0 },
                callable,
            ),
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_0_Lambda_ref_462_719da(
        this: *mut Self,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    ) {
        __Cr_function_fn_32119::__Cr_ctor_StdFunctionAdaptor_Lambda_void_StdFunctionAdaptor_Lambda_647_457fb(
            &raw mut (*this).function_,
            testing_OnceAction_fn_StdFunctionAdaptor_Lambda_ec0b5::new_Lambda(
                testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_fb543 { _empty: 0 },
                callable,
            ),
        );
    }
}

impl testing_OnceAction_fn_5842d {
    #[inline]
    pub unsafe fn ctor_OnceImpl_usize_0(this: *mut Self, callable: *mut ReturnAction_i32_OnceImpl_usize) {
        __Cr_function_fn_44e11::ctor_2625(
            &raw mut (*this).function_,
            OnceAction_fn_StdFunctionAdaptor_OnceImpl_usize::new_OnceImpl_usize(
                OnceAction_fn_StdFunctionAdaptor_OnceImpl_usize_CallableTag { _empty: 0 },
                callable,
            ),
        );
    }
}

impl testing_OnceAction_fn_9f2f6 {
    #[inline]
    pub unsafe fn testing_ctor_Lambda_0_Lambda_ref_462_06c0a(
        this: *mut Self,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    ) {
        __Cr_function_fn_ccfbc::__Cr_ctor_StdFunctionAdaptor_Lambda_void_StdFunctionAdaptor_Lambda_647_096b7(
            &raw mut (*this).function_,
            testing_OnceAction_fn_StdFunctionAdaptor_Lambda_cf75b::new_Lambda(
                testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_20cea { _empty: 0 },
                callable,
            ),
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_0_Lambda_ref_462_ae3d2(
        this: *mut Self,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    ) {
        __Cr_function_fn_ccfbc::__Cr_ctor_StdFunctionAdaptor_Lambda_void_StdFunctionAdaptor_Lambda_647_75da6(
            &raw mut (*this).function_,
            testing_OnceAction_fn_StdFunctionAdaptor_Lambda_beeb9::new_Lambda(
                testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_dea0f { _empty: 0 },
                callable,
            ),
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_0_Lambda_ref_462_c8576(
        this: *mut Self,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    ) {
        __Cr_function_fn_ccfbc::__Cr_ctor_StdFunctionAdaptor_Lambda_void_StdFunctionAdaptor_Lambda_647_3df29(
            &raw mut (*this).function_,
            testing_OnceAction_fn_StdFunctionAdaptor_Lambda_cc0c0::new_Lambda(
                testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_0ea77 { _empty: 0 },
                callable,
            ),
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_0_Lambda_ref_462_b5beb(
        this: *mut Self,
        callable: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    ) {
        __Cr_function_fn_ccfbc::__Cr_ctor_StdFunctionAdaptor_Lambda_void_StdFunctionAdaptor_Lambda_647_284ae(
            &raw mut (*this).function_,
            testing_OnceAction_fn_StdFunctionAdaptor_Lambda_59a86::new_Lambda(
                testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_3e21b { _empty: 0 },
                callable,
            ),
        );
    }
}

impl testing_OnceAction_fn_0502b {
    #[inline]
    pub unsafe fn ctor_f818(this: *mut Self, callable: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32) {
        __Cr_function_fn_1027a::ctor_2754(
            &raw mut (*this).function_,
            OnceAction_fn_StdFunctionAdaptor_44d7::new_9bcb(
                OnceAction_fn_StdFunctionAdaptor_44d7_CallableTag { _empty: 0 },
                callable,
            ),
        );
    }
}

impl testing_OnceAction_fn_4c147 {
    #[inline]
    pub unsafe fn testing_ctor_Lambda_0_Lambda_ref_462_4ba06(
        this: *mut Self,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    ) {
        __Cr_function_fn_96194::__Cr_ctor_StdFunctionAdaptor_Lambda_void_StdFunctionAdaptor_Lambda_647_48b87(
            &raw mut (*this).function_,
            testing_OnceAction_fn_StdFunctionAdaptor_Lambda_bc803::new_Lambda(
                testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_74f4f { _empty: 0 },
                callable,
            ),
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_0_Lambda_ref_462_44c97(
        this: *mut Self,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    ) {
        __Cr_function_fn_96194::__Cr_ctor_StdFunctionAdaptor_Lambda_void_StdFunctionAdaptor_Lambda_647_0a5aa(
            &raw mut (*this).function_,
            testing_OnceAction_fn_StdFunctionAdaptor_Lambda_b0ea5::new_Lambda(
                testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_311af { _empty: 0 },
                callable,
            ),
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_0_Lambda_ref_462_5b64c(
        this: *mut Self,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    ) {
        __Cr_function_fn_96194::__Cr_ctor_StdFunctionAdaptor_Lambda_void_StdFunctionAdaptor_Lambda_647_17e43(
            &raw mut (*this).function_,
            testing_OnceAction_fn_StdFunctionAdaptor_Lambda_9fb3f::new_Lambda(
                testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_4f7a0 { _empty: 0 },
                callable,
            ),
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_0_Lambda_ref_462_00be0(
        this: *mut Self,
        callable: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    ) {
        __Cr_function_fn_96194::__Cr_ctor_StdFunctionAdaptor_Lambda_void_StdFunctionAdaptor_Lambda_647_4aa8e(
            &raw mut (*this).function_,
            testing_OnceAction_fn_StdFunctionAdaptor_Lambda_c42e9::new_Lambda(
                testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_6d7a9 { _empty: 0 },
                callable,
            ),
        );
    }
}

impl testing_OnceAction_fn_4ad44 {
    #[inline]
    pub unsafe fn ctor_Lambda_0(
        this: *mut Self,
        callable: *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda,
    ) {
        __Cr_function_fn_3eedd::ctor_StdFunctionAdaptor_Lambda_void(
            &raw mut (*this).function_,
            testing_OnceAction_fn_StdFunctionAdaptor_Lambda_7bf7b::new_Lambda(
                testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_30477 { _empty: 0 },
                callable,
            ),
        );
    }
}

impl testing_OnceAction_fn_a9deb {
    #[inline]
    pub unsafe fn ctor_de51(this: *mut Self, callable: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction) {
        __Cr_function_fn_f1fea::ctor_5cfc(
            &raw mut (*this).function_,
            OnceAction_fn_StdFunctionAdaptor_a4c8::new_5c98(
                OnceAction_fn_StdFunctionAdaptor_a4c8_CallableTag { _empty: 0 },
                callable,
            ),
        );
    }
}

impl testing_OnceAction_fn_b2a95 {
    #[inline]
    pub unsafe fn ctor_Lambda_0(
        this: *mut Self,
        callable: *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
    ) {
        __Cr_function_fn_d0930::ctor_StdFunctionAdaptor_Lambda_void(
            &raw mut (*this).function_,
            testing_OnceAction_fn_StdFunctionAdaptor_Lambda_6b2a4::new_Lambda(
                testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_f2637 { _empty: 0 },
                callable,
            ),
        );
    }
}

impl testing_OnceAction_fn_0502b {
    // As above, but for a callable that ignores the mocked function's arguments.
    #[inline]
    pub unsafe fn ctor_OnceImpl_Maybe_u32_0(this: *mut Self, callable: ReturnAction_Maybe_u32_OnceImpl_Maybe_u32) {
        Self::ctor_f818(
            this,
            &mut rt::scoped(OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32 {
                callable: ReturnAction_Maybe_u32_OnceImpl_Maybe_u32::new_OnceImpl_Maybe_u32_ref(callable),
            })
            .0,
        );
    }
}

impl testing_OnceAction_fn_a9deb {
    #[inline]
    pub unsafe fn ctor_OnceImpl_Reduction_0(this: *mut Self, callable: ReturnAction_Reduction_OnceImpl_Reduction) {
        Self::ctor_de51(
            this,
            &mut rt::scoped(OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction {
                callable: ReturnAction_Reduction_OnceImpl_Reduction::new_OnceImpl_Reduction_ref(callable),
            })
            .0,
        );
    }
}

impl testing_OnceAction_fn_b5201 {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { function_: __Cr_function_fn_32119::__Cr_new_function_fn_ref_b38e9(&raw mut (*p1).function_) }
    }
}

impl testing_OnceAction_fn_5842d {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { function_: __Cr_function_fn_44e11::__Cr_new_function_fn_ref_4834f(&raw mut (*p1).function_) }
    }
}

impl testing_OnceAction_fn_9f2f6 {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { function_: __Cr_function_fn_ccfbc::__Cr_new_function_fn_ref_aff56(&raw mut (*p1).function_) }
    }
}

impl testing_OnceAction_fn_0502b {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { function_: __Cr_function_fn_1027a::__Cr_new_function_fn_ref_74b3b(&raw mut (*p1).function_) }
    }
}

impl testing_OnceAction_fn_4c147 {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { function_: __Cr_function_fn_96194::__Cr_new_function_fn_ref_a5b58(&raw mut (*p1).function_) }
    }
}

impl testing_OnceAction_fn_4ad44 {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { function_: __Cr_function_fn_3eedd::__Cr_new_function_fn_ref_ef154(&raw mut (*p1).function_) }
    }
}

impl testing_OnceAction_fn_a9deb {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { function_: __Cr_function_fn_f1fea::__Cr_new_function_fn_ref_1be45(&raw mut (*p1).function_) }
    }
}

impl testing_OnceAction_fn_b2a95 {
    #[inline]
    pub unsafe fn new(p1: *mut Self) -> Self {
        Self { function_: __Cr_function_fn_d0930::__Cr_new_function_fn_ref_12d81(&raw mut (*p1).function_) }
    }
}

impl testing_OnceAction_fn_b5201 {
    // Invoke the underlying action callable with which we were constructed,
    // handing it the supplied arguments.
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut Isolate) -> bool {
        __Cr_function_fn_32119::call(&raw const (*this).function_, args)
    }
}

impl testing_OnceAction_fn_5842d {
    #[inline]
    pub unsafe fn Call(this: *mut Self) -> usize { __Cr_function_fn_44e11::call(&raw const (*this).function_) }
}

impl testing_OnceAction_fn_9f2f6 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut Isolate, args_2: Local_Object) -> Maybe_bool {
        __Cr_function_fn_ccfbc::call(&raw const (*this).function_, args, args_2)
    }
}

impl testing_OnceAction_fn_0502b {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut Isolate, args_2: Local_SharedArrayBuffer) -> Maybe_u32 {
        __Cr_function_fn_1027a::call(&raw const (*this).function_, args, args_2)
    }
}

impl testing_OnceAction_fn_4c147 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut Isolate) -> MaybeLocal_Object {
        __Cr_function_fn_96194::call(&raw const (*this).function_, args)
    }
}

impl testing_OnceAction_fn_4ad44 {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut Isolate, args_2: u32) -> MaybeLocal_SharedArrayBuffer {
        __Cr_function_fn_3eedd::call(&raw const (*this).function_, args, args_2)
    }
}

impl testing_OnceAction_fn_a9deb {
    #[inline]
    pub unsafe fn Call(this: *mut Self, args: *mut Node) -> Reduction {
        __Cr_function_fn_f1fea::call(&raw const (*this).function_, args)
    }
}

impl testing_OnceAction_fn_b2a95 {
    #[inline]
    pub unsafe fn Call(this: *mut Self) { __Cr_function_fn_d0930::call(&raw const (*this).function_); }
}

// An adaptor that wraps a callable that is compatible with our signature and
// being invoked as an rvalue reference so that it can be used as an
// StdFunctionAdaptor. This throws away type safety, but that's fine because
// this is only used by WillOnce, which we know calls at most once.
//
// Once we have something like std::move_only_function from C++23, we can do
// away with this.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_885b0 {
    // We must put the callable on the heap so that we are copyable, which
    // std::function needs.
    pub callable_: __Cr_shared_ptr_Lambda_d99cd,
}

impl rt::Destroy for testing_OnceAction_fn_StdFunctionAdaptor_Lambda_885b0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_StdFunctionAdaptor_Lambda_885b0) {
        testing_OnceAction_fn_StdFunctionAdaptor_Lambda_885b0::dtor(this)
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_885b0 {
    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_fc2da(p1: Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_d99cd::__Cr_new_shared_ptr_Lambda_ref_1f35d(p1.callable_) }
    }

    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_6ced7(p1: *mut Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_d99cd::__Cr_new_shared_ptr_Lambda_ref_ea3cb(&raw mut (*p1).callable_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_shared_ptr_Lambda_d99cd::dtor(&raw mut (*this).callable_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_d2f35 {
    // We must put the callable on the heap so that we are copyable, which
    // std::function needs.
    pub callable_: __Cr_shared_ptr_Lambda_8a747,
}

impl rt::Destroy for testing_OnceAction_fn_StdFunctionAdaptor_Lambda_d2f35 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_StdFunctionAdaptor_Lambda_d2f35) {
        testing_OnceAction_fn_StdFunctionAdaptor_Lambda_d2f35::dtor(this)
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_d2f35 {
    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_48f54(p1: Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_8a747::__Cr_new_shared_ptr_Lambda_ref_8f2f0(p1.callable_) }
    }

    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_02e9a(p1: *mut Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_8a747::__Cr_new_shared_ptr_Lambda_ref_51999(&raw mut (*p1).callable_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_shared_ptr_Lambda_8a747::dtor(&raw mut (*this).callable_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_25131 {
    // We must put the callable on the heap so that we are copyable, which
    // std::function needs.
    pub callable_: __Cr_shared_ptr_Lambda_87819,
}

impl rt::Destroy for testing_OnceAction_fn_StdFunctionAdaptor_Lambda_25131 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_StdFunctionAdaptor_Lambda_25131) {
        testing_OnceAction_fn_StdFunctionAdaptor_Lambda_25131::dtor(this)
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_25131 {
    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_57b1b(p1: Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_87819::__Cr_new_shared_ptr_Lambda_ref_9c1c4(p1.callable_) }
    }

    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_ad247(p1: *mut Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_87819::__Cr_new_shared_ptr_Lambda_ref_dbe0d(&raw mut (*p1).callable_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_shared_ptr_Lambda_87819::dtor(&raw mut (*this).callable_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_ec0b5 {
    // We must put the callable on the heap so that we are copyable, which
    // std::function needs.
    pub callable_: __Cr_shared_ptr_Lambda_d9300,
}

impl rt::Destroy for testing_OnceAction_fn_StdFunctionAdaptor_Lambda_ec0b5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_StdFunctionAdaptor_Lambda_ec0b5) {
        testing_OnceAction_fn_StdFunctionAdaptor_Lambda_ec0b5::dtor(this)
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_ec0b5 {
    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_5e1b2(p1: Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_d9300::__Cr_new_shared_ptr_Lambda_ref_3acf0(p1.callable_) }
    }

    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_be945(p1: *mut Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_d9300::__Cr_new_shared_ptr_Lambda_ref_40042(&raw mut (*p1).callable_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_shared_ptr_Lambda_d9300::dtor(&raw mut (*this).callable_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnceAction_fn_StdFunctionAdaptor_OnceImpl_usize {
    // We must put the callable on the heap so that we are copyable, which
    // std::function needs.
    pub callable_: shared_ptr_OnceImpl_usize,
}

impl rt::Destroy for OnceAction_fn_StdFunctionAdaptor_OnceImpl_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction_fn_StdFunctionAdaptor_OnceImpl_usize) {
        OnceAction_fn_StdFunctionAdaptor_OnceImpl_usize::dtor(this)
    }
}

impl OnceAction_fn_StdFunctionAdaptor_OnceImpl_usize {
    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_OnceImpl_usize_ref_7753b(p1: Self) -> Self {
        Self { callable_: shared_ptr_OnceImpl_usize::__Cr_new_shared_ptr_OnceImpl_usize_ref_3c809(p1.callable_) }
    }

    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_OnceImpl_usize_ref_4e5bf(p1: *mut Self) -> Self {
        Self {
            callable_: shared_ptr_OnceImpl_usize::__Cr_new_shared_ptr_OnceImpl_usize_ref_e014b(
                &raw mut (*p1).callable_,
            ),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_OnceImpl_usize::dtor(&raw mut (*this).callable_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_cf75b {
    // We must put the callable on the heap so that we are copyable, which
    // std::function needs.
    pub callable_: __Cr_shared_ptr_Lambda_7c17b,
}

impl rt::Destroy for testing_OnceAction_fn_StdFunctionAdaptor_Lambda_cf75b {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_StdFunctionAdaptor_Lambda_cf75b) {
        testing_OnceAction_fn_StdFunctionAdaptor_Lambda_cf75b::dtor(this)
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_cf75b {
    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_859d3(p1: Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_7c17b::__Cr_new_shared_ptr_Lambda_ref_e21e1(p1.callable_) }
    }

    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_0279b(p1: *mut Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_7c17b::__Cr_new_shared_ptr_Lambda_ref_bbffb(&raw mut (*p1).callable_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_shared_ptr_Lambda_7c17b::dtor(&raw mut (*this).callable_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_beeb9 {
    // We must put the callable on the heap so that we are copyable, which
    // std::function needs.
    pub callable_: __Cr_shared_ptr_Lambda_1161e,
}

impl rt::Destroy for testing_OnceAction_fn_StdFunctionAdaptor_Lambda_beeb9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_StdFunctionAdaptor_Lambda_beeb9) {
        testing_OnceAction_fn_StdFunctionAdaptor_Lambda_beeb9::dtor(this)
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_beeb9 {
    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_4a960(p1: Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_1161e::__Cr_new_shared_ptr_Lambda_ref_65386(p1.callable_) }
    }

    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_b663c(p1: *mut Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_1161e::__Cr_new_shared_ptr_Lambda_ref_33695(&raw mut (*p1).callable_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_shared_ptr_Lambda_1161e::dtor(&raw mut (*this).callable_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_cc0c0 {
    // We must put the callable on the heap so that we are copyable, which
    // std::function needs.
    pub callable_: __Cr_shared_ptr_Lambda_9868a,
}

impl rt::Destroy for testing_OnceAction_fn_StdFunctionAdaptor_Lambda_cc0c0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_StdFunctionAdaptor_Lambda_cc0c0) {
        testing_OnceAction_fn_StdFunctionAdaptor_Lambda_cc0c0::dtor(this)
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_cc0c0 {
    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_72fef(p1: Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_9868a::__Cr_new_shared_ptr_Lambda_ref_56eb1(p1.callable_) }
    }

    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_0d225(p1: *mut Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_9868a::__Cr_new_shared_ptr_Lambda_ref_6fd93(&raw mut (*p1).callable_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_shared_ptr_Lambda_9868a::dtor(&raw mut (*this).callable_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_59a86 {
    // We must put the callable on the heap so that we are copyable, which
    // std::function needs.
    pub callable_: __Cr_shared_ptr_Lambda_fffdc,
}

impl rt::Destroy for testing_OnceAction_fn_StdFunctionAdaptor_Lambda_59a86 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_StdFunctionAdaptor_Lambda_59a86) {
        testing_OnceAction_fn_StdFunctionAdaptor_Lambda_59a86::dtor(this)
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_59a86 {
    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_8fcbb(p1: Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_fffdc::__Cr_new_shared_ptr_Lambda_ref_3b04b(p1.callable_) }
    }

    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_1590a(p1: *mut Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_fffdc::__Cr_new_shared_ptr_Lambda_ref_e1487(&raw mut (*p1).callable_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_shared_ptr_Lambda_fffdc::dtor(&raw mut (*this).callable_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnceAction_fn_StdFunctionAdaptor_44d7 {
    // We must put the callable on the heap so that we are copyable, which
    // std::function needs.
    pub callable_: shared_ptr_027c,
}

impl rt::Destroy for OnceAction_fn_StdFunctionAdaptor_44d7 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction_fn_StdFunctionAdaptor_44d7) {
        OnceAction_fn_StdFunctionAdaptor_44d7::dtor(this)
    }
}

impl OnceAction_fn_StdFunctionAdaptor_44d7 {
    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_44d7_ref_75fa9(p1: Self) -> Self {
        Self { callable_: shared_ptr_027c::__Cr_new_shared_ptr_027c_ref_325ad(p1.callable_) }
    }

    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_44d7_ref_f60c4(p1: *mut Self) -> Self {
        Self { callable_: shared_ptr_027c::__Cr_new_shared_ptr_027c_ref_943c8(&raw mut (*p1).callable_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_027c::dtor(&raw mut (*this).callable_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_bc803 {
    // We must put the callable on the heap so that we are copyable, which
    // std::function needs.
    pub callable_: __Cr_shared_ptr_Lambda_79b59,
}

impl rt::Destroy for testing_OnceAction_fn_StdFunctionAdaptor_Lambda_bc803 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_StdFunctionAdaptor_Lambda_bc803) {
        testing_OnceAction_fn_StdFunctionAdaptor_Lambda_bc803::dtor(this)
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_bc803 {
    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_7caea(p1: Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_79b59::__Cr_new_shared_ptr_Lambda_ref_9369a(p1.callable_) }
    }

    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_7412c(p1: *mut Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_79b59::__Cr_new_shared_ptr_Lambda_ref_5188d(&raw mut (*p1).callable_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_shared_ptr_Lambda_79b59::dtor(&raw mut (*this).callable_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_b0ea5 {
    // We must put the callable on the heap so that we are copyable, which
    // std::function needs.
    pub callable_: __Cr_shared_ptr_Lambda_42247,
}

impl rt::Destroy for testing_OnceAction_fn_StdFunctionAdaptor_Lambda_b0ea5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_StdFunctionAdaptor_Lambda_b0ea5) {
        testing_OnceAction_fn_StdFunctionAdaptor_Lambda_b0ea5::dtor(this)
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_b0ea5 {
    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_d5b2f(p1: Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_42247::__Cr_new_shared_ptr_Lambda_ref_cdd75(p1.callable_) }
    }

    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_8777f(p1: *mut Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_42247::__Cr_new_shared_ptr_Lambda_ref_fecf8(&raw mut (*p1).callable_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_shared_ptr_Lambda_42247::dtor(&raw mut (*this).callable_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_9fb3f {
    // We must put the callable on the heap so that we are copyable, which
    // std::function needs.
    pub callable_: __Cr_shared_ptr_Lambda_d39f2,
}

impl rt::Destroy for testing_OnceAction_fn_StdFunctionAdaptor_Lambda_9fb3f {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_StdFunctionAdaptor_Lambda_9fb3f) {
        testing_OnceAction_fn_StdFunctionAdaptor_Lambda_9fb3f::dtor(this)
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_9fb3f {
    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_6f53c(p1: Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_d39f2::__Cr_new_shared_ptr_Lambda_ref_6b38c(p1.callable_) }
    }

    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_2c107(p1: *mut Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_d39f2::__Cr_new_shared_ptr_Lambda_ref_99b4a(&raw mut (*p1).callable_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_shared_ptr_Lambda_d39f2::dtor(&raw mut (*this).callable_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_c42e9 {
    // We must put the callable on the heap so that we are copyable, which
    // std::function needs.
    pub callable_: __Cr_shared_ptr_Lambda_4245a,
}

impl rt::Destroy for testing_OnceAction_fn_StdFunctionAdaptor_Lambda_c42e9 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_StdFunctionAdaptor_Lambda_c42e9) {
        testing_OnceAction_fn_StdFunctionAdaptor_Lambda_c42e9::dtor(this)
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_c42e9 {
    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_20bd6(p1: Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_4245a::__Cr_new_shared_ptr_Lambda_ref_693fa(p1.callable_) }
    }

    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_7ecd2(p1: *mut Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_4245a::__Cr_new_shared_ptr_Lambda_ref_06587(&raw mut (*p1).callable_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_shared_ptr_Lambda_4245a::dtor(&raw mut (*this).callable_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_7bf7b {
    // We must put the callable on the heap so that we are copyable, which
    // std::function needs.
    pub callable_: __Cr_shared_ptr_Lambda_e9951,
}

impl rt::Destroy for testing_OnceAction_fn_StdFunctionAdaptor_Lambda_7bf7b {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_StdFunctionAdaptor_Lambda_7bf7b) {
        testing_OnceAction_fn_StdFunctionAdaptor_Lambda_7bf7b::dtor(this)
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_7bf7b {
    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_40a16(p1: Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_e9951::__Cr_new_shared_ptr_Lambda_ref_5f5f0(p1.callable_) }
    }

    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_28a6e(p1: *mut Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_e9951::__Cr_new_shared_ptr_Lambda_ref_4e3ee(&raw mut (*p1).callable_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_shared_ptr_Lambda_e9951::dtor(&raw mut (*this).callable_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnceAction_fn_StdFunctionAdaptor_a4c8 {
    // We must put the callable on the heap so that we are copyable, which
    // std::function needs.
    pub callable_: shared_ptr_a558,
}

impl rt::Destroy for OnceAction_fn_StdFunctionAdaptor_a4c8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction_fn_StdFunctionAdaptor_a4c8) {
        OnceAction_fn_StdFunctionAdaptor_a4c8::dtor(this)
    }
}

impl OnceAction_fn_StdFunctionAdaptor_a4c8 {
    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_a4c8_ref_12ea4(p1: Self) -> Self {
        Self { callable_: shared_ptr_a558::__Cr_new_shared_ptr_a558_ref_407ea(p1.callable_) }
    }

    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_a4c8_ref_ea86b(p1: *mut Self) -> Self {
        Self { callable_: shared_ptr_a558::__Cr_new_shared_ptr_a558_ref_fe96c(&raw mut (*p1).callable_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_a558::dtor(&raw mut (*this).callable_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_6b2a4 {
    // We must put the callable on the heap so that we are copyable, which
    // std::function needs.
    pub callable_: __Cr_shared_ptr_Lambda_2806f,
}

impl rt::Destroy for testing_OnceAction_fn_StdFunctionAdaptor_Lambda_6b2a4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_OnceAction_fn_StdFunctionAdaptor_Lambda_6b2a4) {
        testing_OnceAction_fn_StdFunctionAdaptor_Lambda_6b2a4::dtor(this)
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_6b2a4 {
    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_e917a(p1: Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_2806f::__Cr_new_shared_ptr_Lambda_ref_695a7(p1.callable_) }
    }

    #[inline]
    pub unsafe fn testing_new_StdFunctionAdaptor_Lambda_ref_16a45(p1: *mut Self) -> Self {
        Self { callable_: __Cr_shared_ptr_Lambda_2806f::__Cr_new_shared_ptr_Lambda_ref_7e270(&raw mut (*p1).callable_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_shared_ptr_Lambda_2806f::dtor(&raw mut (*this).callable_); }
}

// A tag indicating that the (otherwise universal) constructor is accepting
// the callable itself, instead of e.g. stealing calls for the move
// constructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_cc69d {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_d2597 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_04107 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_fb543 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnceAction_fn_StdFunctionAdaptor_OnceImpl_usize_CallableTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_20cea {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_dea0f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_0ea77 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_3e21b {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnceAction_fn_StdFunctionAdaptor_44d7_CallableTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_74f4f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_311af {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_4f7a0 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_6d7a9 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_30477 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnceAction_fn_StdFunctionAdaptor_a4c8_CallableTag {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_f2637 {
    pub _empty: u8,
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_885b0 {
    #[inline]
    pub unsafe fn new_Lambda(
        p1: testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_cc69d,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    ) -> Self {
        Self { callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_f4422(callable) }
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_d2f35 {
    #[inline]
    pub unsafe fn new_Lambda(
        p1: testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_d2597,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    ) -> Self {
        Self { callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_45cfc(callable) }
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_25131 {
    #[inline]
    pub unsafe fn new_Lambda(
        p1: testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_04107,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    ) -> Self {
        Self { callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_e9cbb(callable) }
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_ec0b5 {
    #[inline]
    pub unsafe fn new_Lambda(
        p1: testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_fb543,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    ) -> Self {
        Self { callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_5ae7f(callable) }
    }
}

impl OnceAction_fn_StdFunctionAdaptor_OnceImpl_usize {
    #[inline]
    pub unsafe fn new_OnceImpl_usize(
        p1: OnceAction_fn_StdFunctionAdaptor_OnceImpl_usize_CallableTag,
        callable: *mut ReturnAction_i32_OnceImpl_usize,
    ) -> Self {
        Self { callable_: make_shared_OnceImpl_usize_OnceImpl_usize_0(callable) }
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_cf75b {
    #[inline]
    pub unsafe fn new_Lambda(
        p1: testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_20cea,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    ) -> Self {
        Self { callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_2294f(callable) }
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_beeb9 {
    #[inline]
    pub unsafe fn new_Lambda(
        p1: testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_dea0f,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    ) -> Self {
        Self { callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_48b18(callable) }
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_cc0c0 {
    #[inline]
    pub unsafe fn new_Lambda(
        p1: testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_0ea77,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    ) -> Self {
        Self { callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_8d3f0(callable) }
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_59a86 {
    #[inline]
    pub unsafe fn new_Lambda(
        p1: testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_3e21b,
        callable: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    ) -> Self {
        Self { callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_11a94(callable) }
    }
}

impl OnceAction_fn_StdFunctionAdaptor_44d7 {
    #[inline]
    pub unsafe fn new_9bcb(
        p1: OnceAction_fn_StdFunctionAdaptor_44d7_CallableTag,
        callable: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32,
    ) -> Self {
        Self { callable_: make_shared_eb84(callable) }
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_bc803 {
    #[inline]
    pub unsafe fn new_Lambda(
        p1: testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_74f4f,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    ) -> Self {
        Self { callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_f6e3c(callable) }
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_b0ea5 {
    #[inline]
    pub unsafe fn new_Lambda(
        p1: testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_311af,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    ) -> Self {
        Self { callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_a8166(callable) }
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_9fb3f {
    #[inline]
    pub unsafe fn new_Lambda(
        p1: testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_4f7a0,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    ) -> Self {
        Self { callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_9eec4(callable) }
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_c42e9 {
    #[inline]
    pub unsafe fn new_Lambda(
        p1: testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_6d7a9,
        callable: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    ) -> Self {
        Self { callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_8b61c(callable) }
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_7bf7b {
    #[inline]
    pub unsafe fn new_Lambda(
        p1: testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_30477,
        callable: *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda,
    ) -> Self {
        Self { callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_a37f9(callable) }
    }
}

impl OnceAction_fn_StdFunctionAdaptor_a4c8 {
    #[inline]
    pub unsafe fn new_5c98(
        p1: OnceAction_fn_StdFunctionAdaptor_a4c8_CallableTag,
        callable: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
    ) -> Self {
        Self { callable_: make_shared_71e9(callable) }
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_6b2a4 {
    #[inline]
    pub unsafe fn new_Lambda(
        p1: testing_OnceAction_fn_StdFunctionAdaptor_Lambda_CallableTag_f2637,
        callable: *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
    ) -> Self {
        Self { callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_f55b4(callable) }
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_885b0 {
    // Rather than explicitly returning Result, we return whatever the wrapped
    // callable returns. This allows for compatibility with existing uses like
    // the following, when the mocked function returns void:
    //
    //     EXPECT_CALL(mock_fn_, Call)
    //         .WillOnce([&] {
    //            [...]
    //            return 0;
    //         });
    //
    // Such a callable can be turned into std::function<void()>. If we use an
    // explicit return type of Result here then it *doesn't* work with
    // std::function, because we'll get a "void function should not return a
    // value" error.
    //
    // We need not worry about incompatible result types because the SFINAE on
    // OnceAction already checks this for us. std::is_invocable_r_v itself makes
    // the same allowance for void result types.
    #[inline]
    pub unsafe fn call_Isolate_ptr(self, args: *mut Isolate) -> bool {
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda::call(
            self.callable_.op_deref(),
            args,
        )
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_d2f35 {
    #[inline]
    pub unsafe fn call_Isolate_ptr(self, args: *mut Isolate) -> bool {
        ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335::call(
            self.callable_.op_deref(),
            args,
        )
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_25131 {
    #[inline]
    pub unsafe fn call_Isolate_ptr(self, args: *mut Isolate) -> bool {
        ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367::call(
            self.callable_.op_deref(),
            args,
        )
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_ec0b5 {
    #[inline]
    pub unsafe fn call_Isolate_ptr(self, args: *mut Isolate) -> bool {
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392::call(
            self.callable_.op_deref(),
            args,
        )
    }
}

impl OnceAction_fn_StdFunctionAdaptor_OnceImpl_usize {
    #[inline]
    pub unsafe fn call(self) -> usize { ReturnAction_i32_OnceImpl_usize::call(self.callable_.op_deref()) }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_cf75b {
    #[inline]
    pub unsafe fn call_Isolate_ptr_Local_Object(self, args: *mut Isolate, args_2: Local_Object) -> Maybe_bool {
        ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293::call(
            self.callable_.op_deref(),
            args,
            args_2,
        )
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_beeb9 {
    #[inline]
    pub unsafe fn call_Isolate_ptr_Local_Object(self, args: *mut Isolate, args_2: Local_Object) -> Maybe_bool {
        ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343::call(
            self.callable_.op_deref(),
            args,
            args_2,
        )
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_cc0c0 {
    #[inline]
    pub unsafe fn call_Isolate_ptr_Local_Object(self, args: *mut Isolate, args_2: Local_Object) -> Maybe_bool {
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400::call(
            self.callable_.op_deref(),
            args,
            args_2,
        )
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_59a86 {
    #[inline]
    pub unsafe fn call_Isolate_ptr_Local_Object(self, args: *mut Isolate, args_2: Local_Object) -> Maybe_bool {
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439::call(
            self.callable_.op_deref(),
            args,
            args_2,
        )
    }
}

impl OnceAction_fn_StdFunctionAdaptor_44d7 {
    #[inline]
    pub unsafe fn call_Isolate_ptr_8788(
        self,
        args: *mut *mut Isolate,
        args_2: *mut Local_SharedArrayBuffer,
    ) -> Maybe_u32 {
        OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32::call(self.callable_.op_deref(), args, args_2)
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_bc803 {
    #[inline]
    pub unsafe fn call_Isolate_ptr(self, args: *mut Isolate) -> Local_Object {
        ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298::call(
            self.callable_.op_deref(),
            args,
        )
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_b0ea5 {
    #[inline]
    pub unsafe fn call_Isolate_ptr(self, args: *mut Isolate) -> Local_Object {
        ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349::call(
            self.callable_.op_deref(),
            args,
        )
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_9fb3f {
    #[inline]
    pub unsafe fn call_Isolate_ptr(self, args: *mut Isolate) -> Local_Object {
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406::call(
            self.callable_.op_deref(),
            args,
        )
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_c42e9 {
    #[inline]
    pub unsafe fn call_Isolate_ptr(self, args: *mut Isolate) -> Local_Object {
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445::call(
            self.callable_.op_deref(),
            args,
        )
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_7bf7b {
    #[inline]
    pub unsafe fn call_Isolate_ptr_u32(self, args: *mut Isolate, args_2: u32) -> MaybeLocal_SharedArrayBuffer {
        ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda::call(self.callable_.op_deref(), args, args_2)
    }
}

impl OnceAction_fn_StdFunctionAdaptor_a4c8 {
    #[inline]
    pub unsafe fn call_Node_ptr(self, args: *mut *mut Node) -> Reduction {
        OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction::call(self.callable_.op_deref(), args)
    }
}

impl testing_OnceAction_fn_StdFunctionAdaptor_Lambda_6b2a4 {
    #[inline]
    pub unsafe fn call(self) {
        DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda::call(self.callable_.op_deref());
    }
}

// An adaptor that makes a callable that accepts zero arguments callable with
// our mocked arguments.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32 {
    pub callable: ReturnAction_Maybe_u32_OnceImpl_Maybe_u32,
}

impl rt::Destroy for OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32) {
        OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32::dtor(this)
    }
}

impl OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32 {
    #[inline]
    pub unsafe fn new(p1: Self) -> Self {
        Self { callable: ReturnAction_Maybe_u32_OnceImpl_Maybe_u32::new_OnceImpl_Maybe_u32_ref(p1.callable) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReturnAction_Maybe_u32_OnceImpl_Maybe_u32::dtor(&raw mut (*this).callable); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction {
    pub callable: ReturnAction_Reduction_OnceImpl_Reduction,
}

impl rt::Destroy for OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction) {
        OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction::dtor(this)
    }
}

impl OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction {
    #[inline]
    pub unsafe fn new(p1: Self) -> Self {
        Self { callable: ReturnAction_Reduction_OnceImpl_Reduction::new_OnceImpl_Reduction_ref(p1.callable) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReturnAction_Reduction_OnceImpl_Reduction::dtor(&raw mut (*this).callable); }
}

impl OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Maybe_u32 {
    #[inline]
    pub unsafe fn call(this: *mut Self, p1: *mut *mut Isolate, p2: *mut Local_SharedArrayBuffer) -> Maybe_u32 {
        ReturnAction_Maybe_u32_OnceImpl_Maybe_u32::call(&raw mut (*this).callable)
    }
}

impl OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction {
    #[inline]
    pub unsafe fn call(this: *mut Self, p1: *mut *mut Node) -> Reduction {
        ReturnAction_Reduction_OnceImpl_Reduction::call(&raw mut (*this).callable)
    }
}

// When an unexpected function call is encountered, Google Mock will
// let it return a default value if the user has specified one for its
// return type, or if the return type has a built-in default value;
// otherwise Google Mock won't know what value to return and will have
// to abort the process.
//
// The DefaultValue<T> class allows a user to specify the
// default value for a type T that is both copyable and publicly
// destructible (i.e. anything that can be used as a function return
// type).  The usage is:
//
//   // Sets the default value for type T to be foo.
//   DefaultValue<T>::Set(foo);
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_const_i8_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_optional_EmbedderStackState {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_optional_i32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_usize {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_Maybe_bool {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_Maybe_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_MaybeLocal_Object {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_MaybeLocal_SharedArrayBuffer {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_Reduction {
    pub _empty: u8,
}

impl DefaultValue_Reduction {
    // Sets the default value for type T; requires T to be
    // copy-constructable and have a public destructor.
    #[inline]
    pub unsafe fn Set(x: Reduction) {
        let p_1 = *DefaultValue_Reduction_producer_.p();
        if !p_1.is_null() {
            ((**(p_1 as *const *const DefaultValue_Reduction_ValueProducer_vtable)).delete)(p_1);
        }
        *DefaultValue_Reduction_producer_.p() = rt::new_at(
            rt::operator_new(size_of::<DefaultValue_Reduction_FixedValueProducer>())
                as *mut DefaultValue_Reduction_FixedValueProducer,
            DefaultValue_Reduction_FixedValueProducer::new(x),
        ) as *mut DefaultValue_Reduction_ValueProducer;
    }

    // Unsets the default value for type T.
    #[inline]
    pub unsafe fn Clear() {
        let p_1 = *DefaultValue_Reduction_producer_.p();
        if !p_1.is_null() {
            ((**(p_1 as *const *const DefaultValue_Reduction_ValueProducer_vtable)).delete)(p_1);
        }
        *DefaultValue_Reduction_producer_.p() = std::ptr::null_mut::<DefaultValue_Reduction_ValueProducer>();
    }
}

impl DefaultValue_bool {
    // Returns true if and only if the user has set the default value for type T.
    #[inline]
    pub unsafe fn IsSet() -> bool { !(*DefaultValue_bool_producer_.p()).is_null() }
}

impl DefaultValue_const_i8_ptr {
    #[inline]
    pub unsafe fn IsSet() -> bool { !(*DefaultValue_const_i8_ptr_producer_.p()).is_null() }
}

impl DefaultValue_optional_EmbedderStackState {
    #[inline]
    pub unsafe fn IsSet() -> bool { !(*DefaultValue_optional_EmbedderStackState_producer_.p()).is_null() }
}

impl DefaultValue_optional_i32 {
    #[inline]
    pub unsafe fn IsSet() -> bool { !(*DefaultValue_optional_i32_producer_.p()).is_null() }
}

impl DefaultValue_usize {
    #[inline]
    pub unsafe fn IsSet() -> bool { !(*DefaultValue_usize_producer_.p()).is_null() }
}

impl DefaultValue_Maybe_bool {
    #[inline]
    pub unsafe fn IsSet() -> bool { !(*DefaultValue_Maybe_bool_producer_.p()).is_null() }
}

impl DefaultValue_Maybe_u32 {
    #[inline]
    pub unsafe fn IsSet() -> bool { !(*DefaultValue_Maybe_u32_producer_.p()).is_null() }
}

impl DefaultValue_MaybeLocal_Object {
    #[inline]
    pub unsafe fn IsSet() -> bool { !(*DefaultValue_MaybeLocal_Object_producer_.p()).is_null() }
}

impl DefaultValue_MaybeLocal_SharedArrayBuffer {
    #[inline]
    pub unsafe fn IsSet() -> bool { !(*DefaultValue_MaybeLocal_SharedArrayBuffer_producer_.p()).is_null() }
}

impl DefaultValue_Reduction {
    #[inline]
    pub unsafe fn IsSet() -> bool { !(*DefaultValue_Reduction_producer_.p()).is_null() }
}

impl DefaultValue_bool {
    // Returns true if T has a default return value set by the user or there
    // exists a built-in default value.
    #[inline]
    pub unsafe fn Exists() -> bool { Self::IsSet() || BuiltInDefaultValue_bool::Exists() }
}

impl DefaultValue_const_i8_ptr {
    #[inline]
    pub unsafe fn Exists() -> bool { Self::IsSet() || BuiltInDefaultValue_const_i8_ptr::Exists() }
}

impl DefaultValue_optional_EmbedderStackState {
    #[inline]
    pub unsafe fn Exists() -> bool { Self::IsSet() || BuiltInDefaultValue_optional_EmbedderStackState::Exists() }
}

impl DefaultValue_optional_i32 {
    #[inline]
    pub unsafe fn Exists() -> bool { Self::IsSet() || BuiltInDefaultValue_optional_i32::Exists() }
}

impl DefaultValue_usize {
    #[inline]
    pub unsafe fn Exists() -> bool { Self::IsSet() || BuiltInDefaultValue_usize::Exists() }
}

impl DefaultValue_Maybe_bool {
    #[inline]
    pub unsafe fn Exists() -> bool { Self::IsSet() || BuiltInDefaultValue_Maybe_bool::Exists() }
}

impl DefaultValue_Maybe_u32 {
    #[inline]
    pub unsafe fn Exists() -> bool { Self::IsSet() || BuiltInDefaultValue_Maybe_u32::Exists() }
}

impl DefaultValue_MaybeLocal_Object {
    #[inline]
    pub unsafe fn Exists() -> bool { Self::IsSet() || BuiltInDefaultValue_MaybeLocal_Object::Exists() }
}

impl DefaultValue_MaybeLocal_SharedArrayBuffer {
    #[inline]
    pub unsafe fn Exists() -> bool { Self::IsSet() || BuiltInDefaultValue_MaybeLocal_SharedArrayBuffer::Exists() }
}

impl DefaultValue_Reduction {
    #[inline]
    pub unsafe fn Exists() -> bool { Self::IsSet() || BuiltInDefaultValue_Reduction::Exists() }
}

impl DefaultValue_bool {
    // Returns the default value for type T if the user has set one;
    // otherwise returns the built-in default value. Requires that Exists()
    // is true, which ensures that the return value is well-defined.
    #[inline]
    pub unsafe fn Get() -> bool {
        if (*DefaultValue_bool_producer_.p()).is_null() {
            BuiltInDefaultValue_bool::Get()
        } else {
            let this_1 = *DefaultValue_bool_producer_.p();
            ((**(this_1 as *const *const DefaultValue_bool_ValueProducer_vtable)).Produce)(this_1)
        }
    }
}

impl DefaultValue_const_i8_ptr {
    #[inline]
    pub unsafe fn Get() -> *const i8 {
        if (*DefaultValue_const_i8_ptr_producer_.p()).is_null() {
            BuiltInDefaultValue_const_i8_ptr::Get()
        } else {
            let this_1 = *DefaultValue_const_i8_ptr_producer_.p();
            ((**(this_1 as *const *const DefaultValue_const_i8_ptr_ValueProducer_vtable)).Produce)(this_1)
        }
    }
}

impl DefaultValue_optional_EmbedderStackState {
    #[inline]
    pub unsafe fn Get() -> optional_EmbedderStackState {
        if (*DefaultValue_optional_EmbedderStackState_producer_.p()).is_null() {
            BuiltInDefaultValue_optional_EmbedderStackState::Get()
        } else {
            let this_1 = *DefaultValue_optional_EmbedderStackState_producer_.p();
            ((**(this_1 as *const *const DefaultValue_optional_EmbedderStackState_ValueProducer_vtable)).Produce)(
                this_1,
            )
        }
    }
}

impl DefaultValue_optional_i32 {
    #[inline]
    pub unsafe fn Get() -> optional_i32 {
        if (*DefaultValue_optional_i32_producer_.p()).is_null() {
            BuiltInDefaultValue_optional_i32::Get()
        } else {
            let this_1 = *DefaultValue_optional_i32_producer_.p();
            ((**(this_1 as *const *const DefaultValue_optional_i32_ValueProducer_vtable)).Produce)(this_1)
        }
    }
}

impl DefaultValue_usize {
    #[inline]
    pub unsafe fn Get() -> usize {
        if (*DefaultValue_usize_producer_.p()).is_null() {
            BuiltInDefaultValue_usize::Get()
        } else {
            let this_1 = *DefaultValue_usize_producer_.p();
            ((**(this_1 as *const *const DefaultValue_usize_ValueProducer_vtable)).Produce)(this_1)
        }
    }
}

impl DefaultValue_Maybe_bool {
    #[inline]
    pub unsafe fn Get() -> Maybe_bool {
        if (*DefaultValue_Maybe_bool_producer_.p()).is_null() {
            BuiltInDefaultValue_Maybe_bool::Get()
        } else {
            let this_1 = *DefaultValue_Maybe_bool_producer_.p();
            ((**(this_1 as *const *const DefaultValue_Maybe_bool_ValueProducer_vtable)).Produce)(this_1)
        }
    }
}

impl DefaultValue_Maybe_u32 {
    #[inline]
    pub unsafe fn Get() -> Maybe_u32 {
        if (*DefaultValue_Maybe_u32_producer_.p()).is_null() {
            BuiltInDefaultValue_Maybe_u32::Get()
        } else {
            let this_1 = *DefaultValue_Maybe_u32_producer_.p();
            ((**(this_1 as *const *const DefaultValue_Maybe_u32_ValueProducer_vtable)).Produce)(this_1)
        }
    }
}

impl DefaultValue_MaybeLocal_Object {
    #[inline]
    pub unsafe fn Get() -> MaybeLocal_Object {
        if (*DefaultValue_MaybeLocal_Object_producer_.p()).is_null() {
            BuiltInDefaultValue_MaybeLocal_Object::Get()
        } else {
            let this_1 = *DefaultValue_MaybeLocal_Object_producer_.p();
            ((**(this_1 as *const *const DefaultValue_MaybeLocal_Object_ValueProducer_vtable)).Produce)(this_1)
        }
    }
}

impl DefaultValue_MaybeLocal_SharedArrayBuffer {
    #[inline]
    pub unsafe fn Get() -> MaybeLocal_SharedArrayBuffer {
        if (*DefaultValue_MaybeLocal_SharedArrayBuffer_producer_.p()).is_null() {
            BuiltInDefaultValue_MaybeLocal_SharedArrayBuffer::Get()
        } else {
            let this_1 = *DefaultValue_MaybeLocal_SharedArrayBuffer_producer_.p();
            ((**(this_1 as *const *const DefaultValue_MaybeLocal_SharedArrayBuffer_ValueProducer_vtable)).Produce)(
                this_1,
            )
        }
    }
}

impl DefaultValue_Reduction {
    #[inline]
    pub unsafe fn Get() -> Reduction {
        if (*DefaultValue_Reduction_producer_.p()).is_null() {
            BuiltInDefaultValue_Reduction::Get()
        } else {
            let this_1 = *DefaultValue_Reduction_producer_.p();
            DefaultValue_Reduction_FixedValueProducer::Produce(this_1 as *mut DefaultValue_Reduction_FixedValueProducer)
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_bool_ValueProducer_vtable {
    pub destroy: unsafe fn(*mut DefaultValue_bool_ValueProducer),
    pub delete: unsafe fn(*mut DefaultValue_bool_ValueProducer),
    pub Produce: unsafe fn(*mut DefaultValue_bool_ValueProducer) -> bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_bool_ValueProducer {
    pub vptr: *const rt::Table,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_const_i8_ptr_ValueProducer_vtable {
    pub destroy: unsafe fn(*mut DefaultValue_const_i8_ptr_ValueProducer),
    pub delete: unsafe fn(*mut DefaultValue_const_i8_ptr_ValueProducer),
    pub Produce: unsafe fn(*mut DefaultValue_const_i8_ptr_ValueProducer) -> *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_const_i8_ptr_ValueProducer {
    pub vptr: *const rt::Table,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_optional_EmbedderStackState_ValueProducer_vtable {
    pub destroy: unsafe fn(*mut DefaultValue_optional_EmbedderStackState_ValueProducer),
    pub delete: unsafe fn(*mut DefaultValue_optional_EmbedderStackState_ValueProducer),
    pub Produce: unsafe fn(*mut DefaultValue_optional_EmbedderStackState_ValueProducer) -> optional_EmbedderStackState,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_optional_EmbedderStackState_ValueProducer {
    pub vptr: *const rt::Table,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_optional_i32_ValueProducer_vtable {
    pub destroy: unsafe fn(*mut DefaultValue_optional_i32_ValueProducer),
    pub delete: unsafe fn(*mut DefaultValue_optional_i32_ValueProducer),
    pub Produce: unsafe fn(*mut DefaultValue_optional_i32_ValueProducer) -> optional_i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_optional_i32_ValueProducer {
    pub vptr: *const rt::Table,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_usize_ValueProducer_vtable {
    pub destroy: unsafe fn(*mut DefaultValue_usize_ValueProducer),
    pub delete: unsafe fn(*mut DefaultValue_usize_ValueProducer),
    pub Produce: unsafe fn(*mut DefaultValue_usize_ValueProducer) -> usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_usize_ValueProducer {
    pub vptr: *const rt::Table,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_Maybe_bool_ValueProducer_vtable {
    pub destroy: unsafe fn(*mut DefaultValue_Maybe_bool_ValueProducer),
    pub delete: unsafe fn(*mut DefaultValue_Maybe_bool_ValueProducer),
    pub Produce: unsafe fn(*mut DefaultValue_Maybe_bool_ValueProducer) -> Maybe_bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_Maybe_bool_ValueProducer {
    pub vptr: *const rt::Table,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_Maybe_u32_ValueProducer_vtable {
    pub destroy: unsafe fn(*mut DefaultValue_Maybe_u32_ValueProducer),
    pub delete: unsafe fn(*mut DefaultValue_Maybe_u32_ValueProducer),
    pub Produce: unsafe fn(*mut DefaultValue_Maybe_u32_ValueProducer) -> Maybe_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_Maybe_u32_ValueProducer {
    pub vptr: *const rt::Table,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_MaybeLocal_Object_ValueProducer_vtable {
    pub destroy: unsafe fn(*mut DefaultValue_MaybeLocal_Object_ValueProducer),
    pub delete: unsafe fn(*mut DefaultValue_MaybeLocal_Object_ValueProducer),
    pub Produce: unsafe fn(*mut DefaultValue_MaybeLocal_Object_ValueProducer) -> MaybeLocal_Object,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_MaybeLocal_Object_ValueProducer {
    pub vptr: *const rt::Table,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_MaybeLocal_SharedArrayBuffer_ValueProducer_vtable {
    pub destroy: unsafe fn(*mut DefaultValue_MaybeLocal_SharedArrayBuffer_ValueProducer),
    pub delete: unsafe fn(*mut DefaultValue_MaybeLocal_SharedArrayBuffer_ValueProducer),
    pub Produce:
        unsafe fn(*mut DefaultValue_MaybeLocal_SharedArrayBuffer_ValueProducer) -> MaybeLocal_SharedArrayBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_MaybeLocal_SharedArrayBuffer_ValueProducer {
    pub vptr: *const rt::Table,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_Reduction_ValueProducer_vtable {
    pub destroy: unsafe fn(*mut DefaultValue_Reduction_ValueProducer),
    pub delete: unsafe fn(*mut DefaultValue_Reduction_ValueProducer),
    pub Produce: unsafe fn(*mut DefaultValue_Reduction_ValueProducer) -> Reduction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_Reduction_ValueProducer {
    pub vptr: *const rt::Table,
}

pub static DefaultValue_Reduction_ValueProducer_VTABLE: rt::Const<(
    rt::VTable<DefaultValue_Reduction_ValueProducer_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultValue_Reduction_ValueProducer_vtable {
        destroy: DefaultValue_Reduction_ValueProducer::dtor,
        delete: |p0| unsafe {
            DefaultValue_Reduction_ValueProducer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Produce: |p0| rt::pure_virtual(),
    },
},));

impl DefaultValue_Reduction_ValueProducer {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const DefaultValue_Reduction_ValueProducer_VTABLE.0.0.slots as *const rt::Table }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_Reduction_FixedValueProducer {
    pub base: DefaultValue_Reduction_ValueProducer,
    pub value_: Reduction,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_Reduction_FixedValueProducer_vtable {
    pub destroy: unsafe fn(*mut DefaultValue_Reduction_FixedValueProducer),
    pub delete: unsafe fn(*mut DefaultValue_Reduction_FixedValueProducer),
    pub Produce: unsafe fn(*mut DefaultValue_Reduction_FixedValueProducer) -> Reduction,
}

pub static DefaultValue_Reduction_FixedValueProducer_VTABLE: rt::Const<(
    rt::VTable<DefaultValue_Reduction_FixedValueProducer_vtable>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultValue_Reduction_FixedValueProducer_vtable {
        destroy: DefaultValue_Reduction_FixedValueProducer::dtor,
        delete: |p0| unsafe {
            DefaultValue_Reduction_FixedValueProducer::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Produce: DefaultValue_Reduction_FixedValueProducer::Produce,
    },
},));

impl DefaultValue_Reduction_FixedValueProducer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        DefaultValue_Reduction_ValueProducer::dtor(this as *mut DefaultValue_Reduction_ValueProducer);
    }

    #[inline]
    pub unsafe fn new(value: Reduction) -> Self {
        let mut this = Self { base: DefaultValue_Reduction_ValueProducer::new(), value_: value };
        this.base.vptr = &raw const DefaultValue_Reduction_FixedValueProducer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Produce(this: *mut Self) -> Reduction { (*this).value_ }
}

// This specialization allows DefaultValue<void>::Get() to
// compile.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_void {
    pub _empty: u8,
}

impl DefaultValue_void {
    #[inline]
    pub unsafe fn Exists() -> bool { true }
}

pub static DefaultValue_bool_producer_: rt::Global<*mut DefaultValue_bool_ValueProducer> =
    rt::Global::new(std::ptr::null_mut::<DefaultValue_bool_ValueProducer>());

pub static DefaultValue_const_i8_ptr_producer_: rt::Global<*mut DefaultValue_const_i8_ptr_ValueProducer> =
    rt::Global::new(std::ptr::null_mut::<DefaultValue_const_i8_ptr_ValueProducer>());

pub static DefaultValue_optional_EmbedderStackState_producer_: rt::Global<
    *mut DefaultValue_optional_EmbedderStackState_ValueProducer,
> = rt::Global::new(std::ptr::null_mut::<DefaultValue_optional_EmbedderStackState_ValueProducer>());

pub static DefaultValue_optional_i32_producer_: rt::Global<*mut DefaultValue_optional_i32_ValueProducer> =
    rt::Global::new(std::ptr::null_mut::<DefaultValue_optional_i32_ValueProducer>());

pub static DefaultValue_usize_producer_: rt::Global<*mut DefaultValue_usize_ValueProducer> =
    rt::Global::new(std::ptr::null_mut::<DefaultValue_usize_ValueProducer>());

pub static DefaultValue_Maybe_bool_producer_: rt::Global<*mut DefaultValue_Maybe_bool_ValueProducer> =
    rt::Global::new(std::ptr::null_mut::<DefaultValue_Maybe_bool_ValueProducer>());

pub static DefaultValue_Maybe_u32_producer_: rt::Global<*mut DefaultValue_Maybe_u32_ValueProducer> =
    rt::Global::new(std::ptr::null_mut::<DefaultValue_Maybe_u32_ValueProducer>());

pub static DefaultValue_MaybeLocal_Object_producer_: rt::Global<*mut DefaultValue_MaybeLocal_Object_ValueProducer> =
    rt::Global::new(std::ptr::null_mut::<DefaultValue_MaybeLocal_Object_ValueProducer>());

pub static DefaultValue_MaybeLocal_SharedArrayBuffer_producer_: rt::Global<
    *mut DefaultValue_MaybeLocal_SharedArrayBuffer_ValueProducer,
> = rt::Global::new(std::ptr::null_mut::<DefaultValue_MaybeLocal_SharedArrayBuffer_ValueProducer>());

pub static DefaultValue_Reduction_producer_: rt::Global<*mut DefaultValue_Reduction_ValueProducer> =
    rt::Global::new(std::ptr::null_mut::<DefaultValue_Reduction_ValueProducer>());

// An Action<R(Args...)> is a copyable and IMMUTABLE (except by assignment)
// object that represents an action to be taken when a mock function of type
// R(Args...) is called. The implementation of Action<T> is just a
// std::shared_ptr to const ActionInterface<T>. Don't inherit from Action! You
// can view an object implementing ActionInterface<F> as a concrete action
// (including its current state), and an Action<F> object as a handle to it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_ac875 {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_32119,
}

impl rt::Destroy for testing_Action_fn_ac875 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_ac875) { testing_Action_fn_ac875::dtor(this) }
}

impl testing_Action_fn_ac875 {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_5c27f(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_32119::__Cr_new_function_fn_ref_f3125(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_5e27f(p1: *mut Self) -> Self {
        Self { fun_: __Cr_function_fn_32119::__Cr_new_function_fn_ref_b38e9(&raw mut (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __Cr_function_fn_32119::op_assign(&raw mut (*this).fun_, &raw const (*p1).fun_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_32119::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_5a672 {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_0dc22,
}

impl rt::Destroy for testing_Action_fn_5a672 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_5a672) { testing_Action_fn_5a672::dtor(this) }
}

impl testing_Action_fn_5a672 {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self { Self { fun_: __Cr_function_fn_0dc22::new(&raw const (*p1).fun_) } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_0dc22::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_873d6 {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_19cb2,
}

impl rt::Destroy for testing_Action_fn_873d6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_873d6) { testing_Action_fn_873d6::dtor(this) }
}

impl testing_Action_fn_873d6 {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self { Self { fun_: __Cr_function_fn_19cb2::new(&raw const (*p1).fun_) } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_19cb2::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_ac04e {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_1b0d8,
}

impl rt::Destroy for testing_Action_fn_ac04e {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_ac04e) { testing_Action_fn_ac04e::dtor(this) }
}

impl testing_Action_fn_ac04e {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self { Self { fun_: __Cr_function_fn_1b0d8::new(&raw const (*p1).fun_) } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_1b0d8::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_1387d {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_c3995,
}

impl rt::Destroy for testing_Action_fn_1387d {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_1387d) { testing_Action_fn_1387d::dtor(this) }
}

impl testing_Action_fn_1387d {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self { Self { fun_: __Cr_function_fn_c3995::new(&raw const (*p1).fun_) } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_c3995::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_9d0a5 {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_44e11,
}

impl rt::Destroy for testing_Action_fn_9d0a5 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_9d0a5) { testing_Action_fn_9d0a5::dtor(this) }
}

impl testing_Action_fn_9d0a5 {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_e7b2e(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_44e11::__Cr_new_function_fn_ref_67fe9(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_e6320(p1: *mut Self) -> Self {
        Self { fun_: __Cr_function_fn_44e11::__Cr_new_function_fn_ref_4834f(&raw mut (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __Cr_function_fn_44e11::__Cr_op_assign_function_fn_ref_128d3(&raw mut (*this).fun_, &raw const (*p1).fun_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_44e11::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_a220a {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_ccfbc,
}

impl rt::Destroy for testing_Action_fn_a220a {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_a220a) { testing_Action_fn_a220a::dtor(this) }
}

impl testing_Action_fn_a220a {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_b3b04(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_ccfbc::__Cr_new_function_fn_ref_911a6(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_6b0d5(p1: *mut Self) -> Self {
        Self { fun_: __Cr_function_fn_ccfbc::__Cr_new_function_fn_ref_aff56(&raw mut (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __Cr_function_fn_ccfbc::op_assign(&raw mut (*this).fun_, &raw const (*p1).fun_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_ccfbc::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_33082 {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_1027a,
}

impl rt::Destroy for testing_Action_fn_33082 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_33082) { testing_Action_fn_33082::dtor(this) }
}

impl testing_Action_fn_33082 {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_636bf(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_1027a::__Cr_new_function_fn_ref_692fc(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_fe19a(p1: *mut Self) -> Self {
        Self { fun_: __Cr_function_fn_1027a::__Cr_new_function_fn_ref_74b3b(&raw mut (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __Cr_function_fn_1027a::op_assign(&raw mut (*this).fun_, &raw const (*p1).fun_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_1027a::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_4617d {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_96194,
}

impl rt::Destroy for testing_Action_fn_4617d {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_4617d) { testing_Action_fn_4617d::dtor(this) }
}

impl testing_Action_fn_4617d {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_7520d(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_96194::__Cr_new_function_fn_ref_9317d(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_24a60(p1: *mut Self) -> Self {
        Self { fun_: __Cr_function_fn_96194::__Cr_new_function_fn_ref_a5b58(&raw mut (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __Cr_function_fn_96194::op_assign(&raw mut (*this).fun_, &raw const (*p1).fun_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_96194::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_84647 {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_3eedd,
}

impl rt::Destroy for testing_Action_fn_84647 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_84647) { testing_Action_fn_84647::dtor(this) }
}

impl testing_Action_fn_84647 {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_9811c(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_3eedd::__Cr_new_function_fn_ref_1ef0a(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_4a56b(p1: *mut Self) -> Self {
        Self { fun_: __Cr_function_fn_3eedd::__Cr_new_function_fn_ref_ef154(&raw mut (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        __Cr_function_fn_3eedd::op_assign(&raw mut (*this).fun_, &raw const (*p1).fun_);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_3eedd::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_800e0 {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_f1fea,
}

impl rt::Destroy for testing_Action_fn_800e0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_800e0) { testing_Action_fn_800e0::dtor(this) }
}

impl testing_Action_fn_800e0 {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_3c18b(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_f1fea::__Cr_new_function_fn_ref_b5b1e(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_dc0a6(p1: *mut Self) -> Self {
        Self { fun_: __Cr_function_fn_f1fea::__Cr_new_function_fn_ref_1be45(&raw mut (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_f1fea::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_e9b61 {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_d0930,
}

impl rt::Destroy for testing_Action_fn_e9b61 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_e9b61) { testing_Action_fn_e9b61::dtor(this) }
}

impl testing_Action_fn_e9b61 {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_ffa87(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_d0930::__Cr_new_function_fn_ref_31904(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_8d8dc(p1: *mut Self) -> Self {
        Self { fun_: __Cr_function_fn_d0930::__Cr_new_function_fn_ref_12d81(&raw mut (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_d0930::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_724bb {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_8dcd8,
}

impl rt::Destroy for testing_Action_fn_724bb {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_724bb) { testing_Action_fn_724bb::dtor(this) }
}

impl testing_Action_fn_724bb {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self { Self { fun_: __Cr_function_fn_8dcd8::new(&raw const (*p1).fun_) } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_8dcd8::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_dd7b1 {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_9bdde,
}

impl rt::Destroy for testing_Action_fn_dd7b1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_dd7b1) { testing_Action_fn_dd7b1::dtor(this) }
}

impl testing_Action_fn_dd7b1 {
    #[inline]
    pub unsafe fn new_Action_fn_ref(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_9bdde::new_function_fn_ref(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_9bdde::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_c55fc {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_0d7c3,
}

impl rt::Destroy for testing_Action_fn_c55fc {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_c55fc) { testing_Action_fn_c55fc::dtor(this) }
}

impl testing_Action_fn_c55fc {
    #[inline]
    pub unsafe fn new_Action_fn_ref(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_0d7c3::__Cr_new_function_fn_ref_10a8c(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_0d7c3::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_2edde {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_d6036,
}

impl rt::Destroy for testing_Action_fn_2edde {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_2edde) { testing_Action_fn_2edde::dtor(this) }
}

impl testing_Action_fn_2edde {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self { Self { fun_: __Cr_function_fn_d6036::new(&raw const (*p1).fun_) } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_d6036::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_d815e {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_83133,
}

impl rt::Destroy for testing_Action_fn_d815e {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_d815e) { testing_Action_fn_d815e::dtor(this) }
}

impl testing_Action_fn_d815e {
    #[inline]
    pub unsafe fn new_Action_fn_ref(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_83133::new_function_fn_ref(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_83133::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_54fd6 {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_5b4b3,
}

impl rt::Destroy for testing_Action_fn_54fd6 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_54fd6) { testing_Action_fn_54fd6::dtor(this) }
}

impl testing_Action_fn_54fd6 {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self { Self { fun_: __Cr_function_fn_5b4b3::new(&raw const (*p1).fun_) } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_5b4b3::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_b56b2 {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_af1d5,
}

impl rt::Destroy for testing_Action_fn_b56b2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_b56b2) { testing_Action_fn_b56b2::dtor(this) }
}

impl testing_Action_fn_b56b2 {
    #[inline]
    pub unsafe fn new_Action_fn_ref(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_af1d5::new_function_fn_ref(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_af1d5::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_558c8 {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_93622,
}

impl rt::Destroy for testing_Action_fn_558c8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_558c8) { testing_Action_fn_558c8::dtor(this) }
}

impl testing_Action_fn_558c8 {
    #[inline]
    pub unsafe fn new_Action_fn_ref(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_93622::new_function_fn_ref(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_93622::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_00112 {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_e17d7,
}

impl rt::Destroy for testing_Action_fn_00112 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_00112) { testing_Action_fn_00112::dtor(this) }
}

impl testing_Action_fn_00112 {
    #[inline]
    pub unsafe fn new_Action_fn_ref(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_e17d7::new_function_fn_ref(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_e17d7::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_899ee {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_8b189,
}

impl rt::Destroy for testing_Action_fn_899ee {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_899ee) { testing_Action_fn_899ee::dtor(this) }
}

impl testing_Action_fn_899ee {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self { Self { fun_: __Cr_function_fn_8b189::new(&raw const (*p1).fun_) } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_8b189::dtor(&raw mut (*this).fun_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_a3fdb {
    // fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_fn_28431,
}

impl rt::Destroy for testing_Action_fn_a3fdb {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_a3fdb) { testing_Action_fn_a3fdb::dtor(this) }
}

impl testing_Action_fn_a3fdb {
    #[inline]
    pub unsafe fn new_Action_fn_ref(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_28431::new_function_fn_ref(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_function_fn_28431::dtor(&raw mut (*this).fun_); }
}

impl testing_Action_fn_ac875 {
    // Constructs a null Action.  Needed for storing Action objects in
    // STL containers.
    #[inline]
    pub unsafe fn new() -> Self { Self { fun_: __Cr_function_fn_32119::new() } }
}

impl testing_Action_fn_9d0a5 {
    #[inline]
    pub unsafe fn new() -> Self { Self { fun_: __Cr_function_fn_44e11::new() } }
}

impl testing_Action_fn_a220a {
    #[inline]
    pub unsafe fn new() -> Self { Self { fun_: __Cr_function_fn_ccfbc::new() } }
}

impl testing_Action_fn_33082 {
    #[inline]
    pub unsafe fn new() -> Self { Self { fun_: __Cr_function_fn_1027a::new() } }
}

impl testing_Action_fn_4617d {
    #[inline]
    pub unsafe fn new() -> Self { Self { fun_: __Cr_function_fn_96194::new() } }
}

impl testing_Action_fn_84647 {
    #[inline]
    pub unsafe fn new() -> Self { Self { fun_: __Cr_function_fn_3eedd::new() } }
}

impl testing_Action_fn_800e0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { fun_: __Cr_function_fn_f1fea::new() } }
}

impl testing_Action_fn_e9b61 {
    #[inline]
    pub unsafe fn new() -> Self { Self { fun_: __Cr_function_fn_d0930::new() } }
}

impl testing_Action_fn_dd7b1 {
    #[inline]
    pub unsafe fn new() -> Self { Self { fun_: __Cr_function_fn_9bdde::new() } }
}

impl testing_Action_fn_c55fc {
    #[inline]
    pub unsafe fn new() -> Self { Self { fun_: __Cr_function_fn_0d7c3::new() } }
}

impl testing_Action_fn_d815e {
    #[inline]
    pub unsafe fn new() -> Self { Self { fun_: __Cr_function_fn_83133::new() } }
}

impl testing_Action_fn_b56b2 {
    #[inline]
    pub unsafe fn new() -> Self { Self { fun_: __Cr_function_fn_af1d5::new() } }
}

impl testing_Action_fn_558c8 {
    #[inline]
    pub unsafe fn new() -> Self { Self { fun_: __Cr_function_fn_93622::new() } }
}

impl testing_Action_fn_00112 {
    #[inline]
    pub unsafe fn new() -> Self { Self { fun_: __Cr_function_fn_e17d7::new() } }
}

impl testing_Action_fn_a3fdb {
    #[inline]
    pub unsafe fn new() -> Self { Self { fun_: __Cr_function_fn_28431::new() } }
}

impl testing_Action_fn_ac875 {
    // Construct an Action from a specified callable.
    // This cannot take std::function directly, because then Action would not be
    // directly constructible from lambda (it would require two conversions).
    #[inline]
    pub unsafe fn ctor_Lambda_void(this: *mut Self, fun: *mut ValueSerializerTestWithHostObject_ctor_Lambda_3054) {
        (*this).fun_ = __Cr_function_fn_32119::new();
        Self::Init_Lambda(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_Lambda_8da21)
                as *mut __Cr_is_constructible_function_fn_Lambda_8da21 as *mut true_type),
        );
    }

    #[inline]
    pub unsafe fn ctor_ActionAdaptor_void(this: *mut Self, fun: *mut internal_TypedExpectation_fn_ActionAdaptor_4dfde) {
        (*this).fun_ = __Cr_function_fn_32119::new();
        Self::Init_ActionAdaptor(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_ActionAdaptor_93761)
                as *mut __Cr_is_constructible_function_fn_ActionAdaptor_93761 as *mut true_type),
        );
    }
}

impl testing_Action_fn_9d0a5 {
    #[inline]
    pub unsafe fn ctor_Impl_usize_void(this: *mut Self, fun: ReturnAction_i32_Impl_usize) {
        (*this).fun_ = __Cr_function_fn_44e11::new();
        Self::Init_Impl_usize(
            this,
            fun,
            *(&mut rt::zeroed!(is_constructible_function_fn_Impl_usize) as *mut is_constructible_function_fn_Impl_usize
                as *mut true_type),
        );
    }

    #[inline]
    pub unsafe fn ctor_ActionAdaptor_void(this: *mut Self, fun: *mut internal_TypedExpectation_fn_ActionAdaptor_f610c) {
        (*this).fun_ = __Cr_function_fn_44e11::new();
        Self::Init_ActionAdaptor(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_ActionAdaptor_cd231)
                as *mut __Cr_is_constructible_function_fn_ActionAdaptor_cd231 as *mut true_type),
        );
    }
}

impl testing_Action_fn_a220a {
    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_8cd59(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_ctor_Lambda_3059,
    ) {
        (*this).fun_ = __Cr_function_fn_ccfbc::new();
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_5d11b(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_Lambda_61e77)
                as *mut __Cr_is_constructible_function_fn_Lambda_61e77 as *mut true_type),
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_a68dc(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripUint32_Test_TestBody_Lambda_3140,
    ) {
        (*this).fun_ = __Cr_function_fn_ccfbc::new();
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_f7810(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_Lambda_7f5ba)
                as *mut __Cr_is_constructible_function_fn_Lambda_7f5ba as *mut true_type),
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_8a586(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripUint64_Test_TestBody_Lambda_3174,
    ) {
        (*this).fun_ = __Cr_function_fn_ccfbc::new();
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_8b898(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_Lambda_46786)
                as *mut __Cr_is_constructible_function_fn_Lambda_46786 as *mut true_type),
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_242a8(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripDouble_Test_TestBody_Lambda_3218,
    ) {
        (*this).fun_ = __Cr_function_fn_ccfbc::new();
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_55aa6(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_Lambda_699c7)
                as *mut __Cr_is_constructible_function_fn_Lambda_699c7 as *mut true_type),
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_f6061(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripRawBytes_Test_TestBody_Lambda_3263,
    ) {
        (*this).fun_ = __Cr_function_fn_ccfbc::new();
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_27d35(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_Lambda_a160b)
                as *mut __Cr_is_constructible_function_fn_Lambda_a160b as *mut true_type),
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_c2f67(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3337,
    ) {
        (*this).fun_ = __Cr_function_fn_ccfbc::new();
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_4db35(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_Lambda_dbea3)
                as *mut __Cr_is_constructible_function_fn_Lambda_dbea3 as *mut true_type),
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_468a1(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3369,
    ) {
        (*this).fun_ = __Cr_function_fn_ccfbc::new();
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_a903e(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_Lambda_aa2a5)
                as *mut __Cr_is_constructible_function_fn_Lambda_aa2a5 as *mut true_type),
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_84235(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3394,
    ) {
        (*this).fun_ = __Cr_function_fn_ccfbc::new();
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_31aa1(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_Lambda_a0b1b)
                as *mut __Cr_is_constructible_function_fn_Lambda_a0b1b as *mut true_type),
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_2986d(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithLimitedMemory_FailIfNoMemoryInWriteHostObject_Test_TestBody_Lambda,
    ) {
        (*this).fun_ = __Cr_function_fn_ccfbc::new();
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_4d8bc(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_Lambda_df14c)
                as *mut __Cr_is_constructible_function_fn_Lambda_df14c as *mut true_type),
        );
    }

    #[inline]
    pub unsafe fn ctor_ActionAdaptor_void(this: *mut Self, fun: *mut internal_TypedExpectation_fn_ActionAdaptor_de4f2) {
        (*this).fun_ = __Cr_function_fn_ccfbc::new();
        Self::Init_ActionAdaptor(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_ActionAdaptor_93a47)
                as *mut __Cr_is_constructible_function_fn_ActionAdaptor_93a47 as *mut true_type),
        );
    }
}

impl testing_Action_fn_33082 {
    #[inline]
    pub unsafe fn ctor_Impl_Maybe_u32_void(this: *mut Self, fun: ReturnAction_Maybe_u32_Impl_Maybe_u32) {
        (*this).fun_ = __Cr_function_fn_1027a::new();
        Self::Init_Impl_Maybe_u32(
            this,
            fun,
            *(&mut rt::zeroed!(is_constructible_function_fn_Impl_Maybe_u32)
                as *mut is_constructible_function_fn_Impl_Maybe_u32 as *mut false_type),
        );
    }

    #[inline]
    pub unsafe fn ctor_ActionAdaptor_void(this: *mut Self, fun: *mut internal_TypedExpectation_fn_ActionAdaptor_3b0b5) {
        (*this).fun_ = __Cr_function_fn_1027a::new();
        Self::Init_ActionAdaptor(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_ActionAdaptor_0ba90)
                as *mut __Cr_is_constructible_function_fn_ActionAdaptor_0ba90 as *mut true_type),
        );
    }
}

impl testing_Action_fn_4617d {
    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_c09b5(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripUint32_Test_TestBody_Lambda_3151,
    ) {
        (*this).fun_ = __Cr_function_fn_96194::new();
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_37be9(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_Lambda_bde28)
                as *mut __Cr_is_constructible_function_fn_Lambda_bde28 as *mut true_type),
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_71cc2(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripUint64_Test_TestBody_Lambda_3189,
    ) {
        (*this).fun_ = __Cr_function_fn_96194::new();
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_c5eea(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_Lambda_eb539)
                as *mut __Cr_is_constructible_function_fn_Lambda_eb539 as *mut true_type),
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_a4d94(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripDouble_Test_TestBody_Lambda_3229,
    ) {
        (*this).fun_ = __Cr_function_fn_96194::new();
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_1721d(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_Lambda_c5db0)
                as *mut __Cr_is_constructible_function_fn_Lambda_c5db0 as *mut true_type),
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_9fb40(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripRawBytes_Test_TestBody_Lambda_3269,
    ) {
        (*this).fun_ = __Cr_function_fn_96194::new();
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_a014a(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_Lambda_0d73e)
                as *mut __Cr_is_constructible_function_fn_Lambda_0d73e as *mut true_type),
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_0faa4(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_DecodeSimpleHostObject_Test_TestBody_Lambda_3311,
    ) {
        (*this).fun_ = __Cr_function_fn_96194::new();
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_9c189(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_Lambda_3e32a)
                as *mut __Cr_is_constructible_function_fn_Lambda_3e32a as *mut true_type),
        );
    }

    #[inline]
    pub unsafe fn ctor_ActionAdaptor_void(this: *mut Self, fun: *mut internal_TypedExpectation_fn_ActionAdaptor_41776) {
        (*this).fun_ = __Cr_function_fn_96194::new();
        Self::Init_ActionAdaptor(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_ActionAdaptor_9f377)
                as *mut __Cr_is_constructible_function_fn_ActionAdaptor_9f377 as *mut true_type),
        );
    }
}

impl testing_Action_fn_84647 {
    #[inline]
    pub unsafe fn ctor_a9e5(
        this: *mut Self,
        fun: ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer,
    ) {
        (*this).fun_ = __Cr_function_fn_3eedd::new();
        Self::Init_a94f(
            this,
            fun,
            *(&mut rt::zeroed!(is_constructible_function_fn_00cc) as *mut is_constructible_function_fn_00cc
                as *mut false_type),
        );
    }

    #[inline]
    pub unsafe fn ctor_ActionAdaptor_void(this: *mut Self, fun: *mut internal_TypedExpectation_fn_ActionAdaptor_2fbec) {
        (*this).fun_ = __Cr_function_fn_3eedd::new();
        Self::Init_ActionAdaptor(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_ActionAdaptor_34226)
                as *mut __Cr_is_constructible_function_fn_ActionAdaptor_34226 as *mut true_type),
        );
    }
}

impl testing_Action_fn_800e0 {
    #[inline]
    pub unsafe fn ctor_ActionAdaptor_void(this: *mut Self, fun: *mut internal_TypedExpectation_fn_ActionAdaptor_24706) {
        (*this).fun_ = __Cr_function_fn_f1fea::new();
        Self::Init_ActionAdaptor(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_ActionAdaptor_aa6ec)
                as *mut __Cr_is_constructible_function_fn_ActionAdaptor_aa6ec as *mut true_type),
        );
    }
}

impl testing_Action_fn_e9b61 {
    #[inline]
    pub unsafe fn ctor_ActionAdaptor_void(this: *mut Self, fun: *mut internal_TypedExpectation_fn_ActionAdaptor_ebdfd) {
        (*this).fun_ = __Cr_function_fn_d0930::new();
        Self::Init_ActionAdaptor(
            this,
            fun,
            *(&mut rt::zeroed!(__Cr_is_constructible_function_fn_ActionAdaptor_e5ceb)
                as *mut __Cr_is_constructible_function_fn_ActionAdaptor_e5ceb as *mut true_type),
        );
    }
}

impl testing_Action_fn_ac875 {
    // Returns true if and only if this is the DoDefault() action.
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_bool_Isolate_ptr(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_5a672 {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_bool_FunctionRef_fn(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_873d6 {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_const_i8_ptr(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_ac04e {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_optional_EmbedderStackState(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_1387d {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_optional_i32(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_9d0a5 {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_usize(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_a220a {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_Maybe_bool_ab17(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_33082 {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_Maybe_u32_bebd(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_4617d {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_MaybeLocal_Object_Isolate_ptr(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_84647 {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_854f(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_800e0 {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_Reduction_Node_ptr(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_e9b61 {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_void(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_724bb {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_void_EmbedderStackState(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_dd7b1 {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_void_GCConfig(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_c55fc {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_void_f64(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_2edde {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_void_e145(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_d815e {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_void_f430(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_54fd6 {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_void_1015(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_b56b2 {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_void_usize(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_558c8 {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_void_Node_ptr(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_00112 {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_void_Node_ptr_Node_ptr(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_899ee {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_void_Node_ptr_Node_ptr_u32(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_a3fdb {
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        op_eq_void_Node_ptr_7da9(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }
}

impl testing_Action_fn_ac875 {
    // Performs the action.  Note that this method is const even though
    // the corresponding method in ActionInterface is not.  The reason
    // is that a const Action<F> means that it cannot be re-bound to
    // another concrete action, not that the concrete action it binds to
    // cannot change state.  (Think of the difference between a const
    // pointer and a pointer to const.)
    #[inline]
    pub unsafe fn Perform(this: *const Self, mut args: tuple_Isolate_ptr) -> bool {
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_62cf(&raw const (*this).fun_, &raw mut args)
    }
}

impl testing_Action_fn_5a672 {
    #[inline]
    pub unsafe fn Perform(this: *const Self, mut args: tuple_FunctionRef_fn) -> bool {
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_e862(&raw const (*this).fun_, &raw mut args)
    }
}

impl testing_Action_fn_873d6 {
    #[inline]
    pub unsafe fn Perform(this: *const Self, args: tuple) -> *const i8 {
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        internal_Apply_function_fn_ref_tuple_function_fn_ref_tuple_ref_440_88694(&raw const (*this).fun_, args)
    }
}

impl testing_Action_fn_ac04e {
    #[inline]
    pub unsafe fn Perform(this: *const Self, args: tuple) -> optional_EmbedderStackState {
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        internal_Apply_function_fn_ref_tuple_function_fn_ref_tuple_ref_440_2cd3c(&raw const (*this).fun_, args)
    }
}

impl testing_Action_fn_1387d {
    #[inline]
    pub unsafe fn Perform(this: *const Self, args: tuple) -> optional_i32 {
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        internal_Apply_function_fn_ref_tuple_function_fn_ref_tuple_ref_440_ff629(&raw const (*this).fun_, args)
    }
}

impl testing_Action_fn_9d0a5 {
    #[inline]
    pub unsafe fn Perform(this: *const Self, args: tuple) -> usize {
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        internal_Apply_function_fn_ref_tuple_function_fn_ref_tuple_ref_440_5d871(&raw const (*this).fun_, args)
    }
}

impl testing_Action_fn_a220a {
    #[inline]
    pub unsafe fn Perform(this: *const Self, mut args: tuple_Isolate_ptr_Local_Object) -> Maybe_bool {
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_5f65(&raw const (*this).fun_, &raw mut args)
    }
}

impl testing_Action_fn_33082 {
    #[inline]
    pub unsafe fn Perform(this: *const Self, mut args: tuple_Isolate_ptr_8b82) -> Maybe_u32 {
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_5b86(&raw const (*this).fun_, &raw mut args)
    }
}

impl testing_Action_fn_4617d {
    #[inline]
    pub unsafe fn Perform(this: *const Self, mut args: tuple_Isolate_ptr) -> MaybeLocal_Object {
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_dec5(&raw const (*this).fun_, &raw mut args)
    }
}

impl testing_Action_fn_84647 {
    #[inline]
    pub unsafe fn Perform(this: *const Self, mut args: tuple_Isolate_ptr_u32) -> MaybeLocal_SharedArrayBuffer {
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_0c6c(&raw const (*this).fun_, &raw mut args)
    }
}

impl testing_Action_fn_800e0 {
    #[inline]
    pub unsafe fn Perform(this: *const Self, mut args: tuple_Node_ptr) -> Reduction {
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        internal_Apply_function_fn_ref_tuple_Node_ptr_function_fn_ref_tuple_Node_ptr_ref_440_b930f(
            &raw const (*this).fun_,
            &raw mut args,
        )
    }
}

impl testing_Action_fn_e9b61 {
    #[inline]
    pub unsafe fn Perform(this: *const Self, args: tuple) {
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        internal_Apply_function_fn_ref_tuple_function_fn_ref_tuple_ref_440_04f62(&raw const (*this).fun_, args);
    }
}

impl testing_Action_fn_724bb {
    #[inline]
    pub unsafe fn Perform(this: *const Self, mut args: tuple_EmbedderStackState) {
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_015c(&raw const (*this).fun_, &raw mut args);
    }
}

impl testing_Action_fn_dd7b1 {
    #[inline]
    pub unsafe fn Perform(this: *const Self, mut args: tuple_GCConfig) {
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_tuple_GCConfig(&raw const (*this).fun_, &raw mut args);
    }
}

impl testing_Action_fn_c55fc {
    #[inline]
    pub unsafe fn Perform(this: *const Self, mut args: tuple_f64) {
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_tuple_f64(&raw const (*this).fun_, &raw mut args);
    }
}

impl testing_Action_fn_2edde {
    #[inline]
    pub unsafe fn Perform(this: *const Self, mut args: tuple_122e) {
        let _args = rt::guard(&raw mut args);
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_8581(&raw const (*this).fun_, &raw mut args);
    }
}

impl testing_Action_fn_d815e {
    #[inline]
    pub unsafe fn Perform(this: *const Self, mut args: tuple_unique_ptr_Task_e724) {
        let _args = rt::guard(&raw mut args);
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_35be(&raw const (*this).fun_, &raw mut args);
    }
}

impl testing_Action_fn_54fd6 {
    #[inline]
    pub unsafe fn Perform(this: *const Self, mut args: tuple_unique_ptr_Task_cb6d) {
        let _args = rt::guard(&raw mut args);
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_6ba3(&raw const (*this).fun_, &raw mut args);
    }
}

impl testing_Action_fn_b56b2 {
    #[inline]
    pub unsafe fn Perform(this: *const Self, mut args: tuple_usize) {
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_tuple_usize(&raw const (*this).fun_, &raw mut args);
    }
}

impl testing_Action_fn_558c8 {
    #[inline]
    pub unsafe fn Perform(this: *const Self, mut args: tuple_Node_ptr) {
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        internal_Apply_function_fn_ref_tuple_Node_ptr_function_fn_ref_tuple_Node_ptr_ref_440_1510d(
            &raw const (*this).fun_,
            &raw mut args,
        );
    }
}

impl testing_Action_fn_00112 {
    #[inline]
    pub unsafe fn Perform(this: *const Self, mut args: tuple_Node_ptr_Node_ptr) {
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_698d(&raw const (*this).fun_, &raw mut args);
    }
}

impl testing_Action_fn_899ee {
    #[inline]
    pub unsafe fn Perform(this: *const Self, mut args: tuple_Node_ptr_Node_ptr_u32) {
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_28fd(&raw const (*this).fun_, &raw mut args);
    }
}

impl testing_Action_fn_a3fdb {
    #[inline]
    pub unsafe fn Perform(this: *const Self, mut args: tuple_Node_ptr_458a) {
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_d2db(&raw const (*this).fun_, &raw mut args);
    }
}

impl testing_Action_fn_ac875 {
    #[inline]
    pub unsafe fn Init_Lambda(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_ctor_Lambda_3054,
        p2: true_type,
    ) {
        __Cr_function_fn_32119::op_assign_Lambda_void(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn Init_ActionAdaptor(
        this: *mut Self,
        g: *mut internal_TypedExpectation_fn_ActionAdaptor_4dfde,
        p2: true_type,
    ) {
        __Cr_function_fn_32119::op_assign_ActionAdaptor_void(&raw mut (*this).fun_, g);
    }
}

impl testing_Action_fn_9d0a5 {
    #[inline]
    pub unsafe fn Init_Impl_usize(this: *mut Self, g: ReturnAction_i32_Impl_usize, p2: true_type) {
        __Cr_function_fn_44e11::op_assign_Impl_usize_void(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn Init_ActionAdaptor(
        this: *mut Self,
        g: *mut internal_TypedExpectation_fn_ActionAdaptor_f610c,
        p2: true_type,
    ) {
        __Cr_function_fn_44e11::op_assign_ActionAdaptor_void(&raw mut (*this).fun_, g);
    }
}

impl testing_Action_fn_a220a {
    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_5d11b(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_ctor_Lambda_3059,
        p2: true_type,
    ) {
        __Cr_function_fn_ccfbc::__Cr_op_assign_Lambda_void_Lambda_ref_675_ff0b0(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_f7810(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripUint32_Test_TestBody_Lambda_3140,
        p2: true_type,
    ) {
        __Cr_function_fn_ccfbc::__Cr_op_assign_Lambda_void_Lambda_ref_675_58e9c(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_8b898(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripUint64_Test_TestBody_Lambda_3174,
        p2: true_type,
    ) {
        __Cr_function_fn_ccfbc::__Cr_op_assign_Lambda_void_Lambda_ref_675_115c1(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_55aa6(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripDouble_Test_TestBody_Lambda_3218,
        p2: true_type,
    ) {
        __Cr_function_fn_ccfbc::__Cr_op_assign_Lambda_void_Lambda_ref_675_20878(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_27d35(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripRawBytes_Test_TestBody_Lambda_3263,
        p2: true_type,
    ) {
        __Cr_function_fn_ccfbc::__Cr_op_assign_Lambda_void_Lambda_ref_675_717d8(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_4db35(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3337,
        p2: true_type,
    ) {
        __Cr_function_fn_ccfbc::__Cr_op_assign_Lambda_void_Lambda_ref_675_485de(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_a903e(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3369,
        p2: true_type,
    ) {
        __Cr_function_fn_ccfbc::__Cr_op_assign_Lambda_void_Lambda_ref_675_e6d4f(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_31aa1(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3394,
        p2: true_type,
    ) {
        __Cr_function_fn_ccfbc::__Cr_op_assign_Lambda_void_Lambda_ref_675_a045d(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_4d8bc(
        this: *mut Self,
        g: *mut ValueSerializerTestWithLimitedMemory_FailIfNoMemoryInWriteHostObject_Test_TestBody_Lambda,
        p2: true_type,
    ) {
        __Cr_function_fn_ccfbc::__Cr_op_assign_Lambda_void_Lambda_ref_675_f0cff(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn Init_ActionAdaptor(
        this: *mut Self,
        g: *mut internal_TypedExpectation_fn_ActionAdaptor_de4f2,
        p2: true_type,
    ) {
        __Cr_function_fn_ccfbc::op_assign_ActionAdaptor_void(&raw mut (*this).fun_, g);
    }
}

impl testing_Action_fn_33082 {
    #[inline]
    pub unsafe fn Init_ActionAdaptor(
        this: *mut Self,
        g: *mut internal_TypedExpectation_fn_ActionAdaptor_3b0b5,
        p2: true_type,
    ) {
        __Cr_function_fn_1027a::op_assign_ActionAdaptor_void(&raw mut (*this).fun_, g);
    }
}

impl testing_Action_fn_4617d {
    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_37be9(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripUint32_Test_TestBody_Lambda_3151,
        p2: true_type,
    ) {
        __Cr_function_fn_96194::__Cr_op_assign_Lambda_void_Lambda_ref_675_8c055(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_c5eea(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripUint64_Test_TestBody_Lambda_3189,
        p2: true_type,
    ) {
        __Cr_function_fn_96194::__Cr_op_assign_Lambda_void_Lambda_ref_675_04cc0(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_1721d(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripDouble_Test_TestBody_Lambda_3229,
        p2: true_type,
    ) {
        __Cr_function_fn_96194::__Cr_op_assign_Lambda_void_Lambda_ref_675_a72af(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_a014a(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripRawBytes_Test_TestBody_Lambda_3269,
        p2: true_type,
    ) {
        __Cr_function_fn_96194::__Cr_op_assign_Lambda_void_Lambda_ref_675_be68f(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_9c189(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_DecodeSimpleHostObject_Test_TestBody_Lambda_3311,
        p2: true_type,
    ) {
        __Cr_function_fn_96194::__Cr_op_assign_Lambda_void_Lambda_ref_675_6bb27(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn Init_ActionAdaptor(
        this: *mut Self,
        g: *mut internal_TypedExpectation_fn_ActionAdaptor_41776,
        p2: true_type,
    ) {
        __Cr_function_fn_96194::op_assign_ActionAdaptor_void(&raw mut (*this).fun_, g);
    }
}

impl testing_Action_fn_84647 {
    #[inline]
    pub unsafe fn Init_ActionAdaptor(
        this: *mut Self,
        g: *mut internal_TypedExpectation_fn_ActionAdaptor_2fbec,
        p2: true_type,
    ) {
        __Cr_function_fn_3eedd::op_assign_ActionAdaptor_void(&raw mut (*this).fun_, g);
    }
}

impl testing_Action_fn_800e0 {
    #[inline]
    pub unsafe fn Init_ActionAdaptor(
        this: *mut Self,
        g: *mut internal_TypedExpectation_fn_ActionAdaptor_24706,
        p2: true_type,
    ) {
        __Cr_function_fn_f1fea::op_assign_ActionAdaptor_void(&raw mut (*this).fun_, g);
    }
}

impl testing_Action_fn_e9b61 {
    #[inline]
    pub unsafe fn Init_ActionAdaptor(
        this: *mut Self,
        g: *mut internal_TypedExpectation_fn_ActionAdaptor_ebdfd,
        p2: true_type,
    ) {
        __Cr_function_fn_d0930::op_assign_ActionAdaptor_void(&raw mut (*this).fun_, g);
    }
}

impl testing_Action_fn_33082 {
    #[inline]
    pub unsafe fn Init_Impl_Maybe_u32(this: *mut Self, g: ReturnAction_Maybe_u32_Impl_Maybe_u32, p2: false_type) {
        __Cr_function_fn_1027a::op_assign_IgnoreArgs_Impl_Maybe_u32_void(
            &raw mut (*this).fun_,
            rt::scoped(Action_fn_IgnoreArgs_Impl_Maybe_u32 {
                function_impl: ReturnAction_Maybe_u32_Impl_Maybe_u32::internal_new_Impl_Maybe_u32_ref_c690c(g),
            })
            .0,
        );
    }
}

impl testing_Action_fn_84647 {
    #[inline]
    pub unsafe fn Init_a94f(
        this: *mut Self,
        g: ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer,
        p2: false_type,
    ) {
        __Cr_function_fn_3eedd::op_assign_3fa6(&raw mut (*this).fun_, rt::scoped(Action_fn_IgnoreArgs_d891 { function_impl: ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer::internal_new_Impl_MaybeLocal_SharedArrayBuffer_ref_34a11(g) }).0);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Action_fn_IgnoreArgs_Impl_Maybe_u32 {
    pub function_impl: ReturnAction_Maybe_u32_Impl_Maybe_u32,
}

impl rt::Destroy for Action_fn_IgnoreArgs_Impl_Maybe_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action_fn_IgnoreArgs_Impl_Maybe_u32) {
        Action_fn_IgnoreArgs_Impl_Maybe_u32::dtor(this)
    }
}

impl Action_fn_IgnoreArgs_Impl_Maybe_u32 {
    #[inline]
    pub unsafe fn testing_new_IgnoreArgs_Impl_Maybe_u32_ref_40eb1(p1: Self) -> Self {
        Self {
            function_impl: ReturnAction_Maybe_u32_Impl_Maybe_u32::internal_new_Impl_Maybe_u32_ref_c690c(
                p1.function_impl,
            ),
        }
    }

    #[inline]
    pub unsafe fn testing_new_IgnoreArgs_Impl_Maybe_u32_ref_0b80c(p1: Self) -> Self {
        Self {
            function_impl: ReturnAction_Maybe_u32_Impl_Maybe_u32::internal_new_Impl_Maybe_u32_ref_aa581(
                p1.function_impl,
            ),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReturnAction_Maybe_u32_Impl_Maybe_u32::dtor(&raw mut (*this).function_impl); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Action_fn_IgnoreArgs_d891 {
    pub function_impl: ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer,
}

impl rt::Destroy for Action_fn_IgnoreArgs_d891 {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action_fn_IgnoreArgs_d891) { Action_fn_IgnoreArgs_d891::dtor(this) }
}

impl Action_fn_IgnoreArgs_d891 {
    #[inline]
    pub unsafe fn testing_new_IgnoreArgs_d891_ref_00685(p1: Self) -> Self {
        Self { function_impl: ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer::internal_new_Impl_MaybeLocal_SharedArrayBuffer_ref_34a11(p1.function_impl) }
    }

    #[inline]
    pub unsafe fn testing_new_IgnoreArgs_d891_ref_35530(p1: Self) -> Self {
        Self { function_impl: ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer::internal_new_Impl_MaybeLocal_SharedArrayBuffer_ref_c1676(p1.function_impl) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer::dtor(&raw mut (*this).function_impl);
    }
}

impl Action_fn_IgnoreArgs_Impl_Maybe_u32 {
    #[inline]
    pub unsafe fn call_Isolate_ptr_bf2e(
        this: *mut Self,
        p1: *const *mut Isolate,
        p2: *const Local_SharedArrayBuffer,
    ) -> Maybe_u32 {
        (*this).function_impl.call()
    }
}

impl Action_fn_IgnoreArgs_d891 {
    #[inline]
    pub unsafe fn call_Isolate_ptr_u32(
        this: *mut Self,
        p1: *const *mut Isolate,
        p2: *const u32,
    ) -> MaybeLocal_SharedArrayBuffer {
        (*this).function_impl.call()
    }
}

// The general implementation of Return(R). Specializations follow below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnAction_i32 {
    pub value_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnAction_Local_SharedArrayBuffer {
    pub value_: Local_SharedArrayBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnAction_Maybe_u32 {
    pub value_: Maybe_u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnAction_Reduction {
    pub value_: Reduction,
}

impl ReturnAction_i32 {
    #[inline]
    pub unsafe fn new(value: i32) -> Self { Self { value_: value } }
}

impl ReturnAction_Local_SharedArrayBuffer {
    #[inline]
    pub unsafe fn new(value: Local_SharedArrayBuffer) -> Self { Self { value_: value } }
}

impl ReturnAction_Maybe_u32 {
    #[inline]
    pub unsafe fn new(value: Maybe_u32) -> Self { Self { value_: value } }
}

impl ReturnAction_Reduction {
    #[inline]
    pub unsafe fn new(value: Reduction) -> Self { Self { value_: value } }
}

impl ReturnAction_i32 {
    #[inline]
    pub unsafe fn to_OnceAction_fn_usize_void(ret: *mut testing_OnceAction_fn_5842d, this: *mut Self) {
        testing_OnceAction_fn_5842d::ctor_OnceImpl_usize_0(
            ret,
            &mut rt::scoped(ReturnAction_i32_OnceImpl_usize::new((*this).value_)).0,
        );
    }
}

impl ReturnAction_Maybe_u32 {
    #[inline]
    pub unsafe fn to_OnceAction_fn_Maybe_u32_359f(ret: *mut testing_OnceAction_fn_0502b, this: *mut Self) {
        testing_OnceAction_fn_0502b::ctor_OnceImpl_Maybe_u32_0(
            ret,
            rt::scoped(ReturnAction_Maybe_u32_OnceImpl_Maybe_u32::new((*this).value_)).0,
        );
    }
}

impl ReturnAction_Reduction {
    #[inline]
    pub unsafe fn to_OnceAction_fn_Reduction_Node_ptr_void(ret: *mut testing_OnceAction_fn_a9deb, this: *mut Self) {
        testing_OnceAction_fn_a9deb::ctor_OnceImpl_Reduction_0(
            ret,
            rt::scoped(ReturnAction_Reduction_OnceImpl_Reduction::new((*this).value_)).0,
        );
    }
}

impl ReturnAction_i32 {
    #[inline]
    pub unsafe fn to_Action_fn_usize_void(ret: *mut testing_Action_fn_9d0a5, this: *const Self) {
        testing_Action_fn_9d0a5::ctor_Impl_usize_void(
            ret,
            rt::scoped(ReturnAction_i32_Impl_usize::new((*this).value_)).0,
        );
    }
}

impl ReturnAction_Local_SharedArrayBuffer {
    #[inline]
    pub unsafe fn to_Action_fn_bf15(ret: *mut testing_Action_fn_84647, this: *const Self) {
        testing_Action_fn_84647::ctor_a9e5(
            ret,
            rt::scoped(ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer::new((*this).value_)).0,
        );
    }
}

impl ReturnAction_Maybe_u32 {
    #[inline]
    pub unsafe fn to_Action_fn_Maybe_u32_89a2(ret: *mut testing_Action_fn_33082, this: *const Self) {
        testing_Action_fn_33082::ctor_Impl_Maybe_u32_void(
            ret,
            rt::scoped(ReturnAction_Maybe_u32_Impl_Maybe_u32::new((*this).value_)).0,
        );
    }
}

// Implements the Return(x) action for a mock function that returns type U.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnAction_i32_Impl_usize {
    pub state_: __Cr_shared_ptr_State_6ec39,
}

impl rt::Destroy for ReturnAction_i32_Impl_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnAction_i32_Impl_usize) { ReturnAction_i32_Impl_usize::dtor(this) }
}

impl ReturnAction_i32_Impl_usize {
    #[inline]
    pub unsafe fn internal_new_Impl_usize_ref_ee121(p1: Self) -> Self {
        Self { state_: __Cr_shared_ptr_State_6ec39::new(p1.state_) }
    }

    #[inline]
    pub unsafe fn internal_new_Impl_usize_ref_9013d(p1: Self) -> Self {
        Self { state_: __Cr_shared_ptr_State_6ec39::new(p1.state_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_shared_ptr_State_6ec39::dtor(&raw mut (*this).state_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer {
    pub state_: __Cr_shared_ptr_State_48dc6,
}

impl rt::Destroy for ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer) {
        ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer::dtor(this)
    }
}

impl ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer {
    #[inline]
    pub unsafe fn internal_new_Impl_MaybeLocal_SharedArrayBuffer_ref_34a11(p1: Self) -> Self {
        Self { state_: __Cr_shared_ptr_State_48dc6::new(p1.state_) }
    }

    #[inline]
    pub unsafe fn internal_new_Impl_MaybeLocal_SharedArrayBuffer_ref_c1676(p1: Self) -> Self {
        Self { state_: __Cr_shared_ptr_State_48dc6::new(p1.state_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_shared_ptr_State_48dc6::dtor(&raw mut (*this).state_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnAction_Maybe_u32_Impl_Maybe_u32 {
    pub state_: __Cr_shared_ptr_State_f7f5a,
}

impl rt::Destroy for ReturnAction_Maybe_u32_Impl_Maybe_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnAction_Maybe_u32_Impl_Maybe_u32) {
        ReturnAction_Maybe_u32_Impl_Maybe_u32::dtor(this)
    }
}

impl ReturnAction_Maybe_u32_Impl_Maybe_u32 {
    #[inline]
    pub unsafe fn internal_new_Impl_Maybe_u32_ref_c690c(p1: Self) -> Self {
        Self { state_: __Cr_shared_ptr_State_f7f5a::new(p1.state_) }
    }

    #[inline]
    pub unsafe fn internal_new_Impl_Maybe_u32_ref_aa581(p1: Self) -> Self {
        Self { state_: __Cr_shared_ptr_State_f7f5a::new(p1.state_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_shared_ptr_State_f7f5a::dtor(&raw mut (*this).state_); }
}

impl ReturnAction_i32_Impl_usize {
    #[inline]
    pub unsafe fn new(input_value: i32) -> Self {
        let p_1 =
            rt::operator_new(size_of::<ReturnAction_i32_Impl_usize_State>()) as *mut ReturnAction_i32_Impl_usize_State;
        ReturnAction_i32_Impl_usize_State::ctor(p_1, input_value);
        Self { state_: __Cr_shared_ptr_State_6ec39::new_State_0(p_1) }
    }
}

impl ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer {
    #[inline]
    pub unsafe fn new(input_value: Local_SharedArrayBuffer) -> Self {
        let p_1 = rt::operator_new(size_of::<
            ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State,
        >()) as *mut ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State;
        ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State::ctor(p_1, input_value);
        Self { state_: __Cr_shared_ptr_State_48dc6::new_State_0(p_1) }
    }
}

impl ReturnAction_Maybe_u32_Impl_Maybe_u32 {
    #[inline]
    pub unsafe fn new(input_value: Maybe_u32) -> Self {
        let p_1 = rt::operator_new(size_of::<ReturnAction_Maybe_u32_Impl_Maybe_u32_State>())
            as *mut ReturnAction_Maybe_u32_Impl_Maybe_u32_State;
        ReturnAction_Maybe_u32_Impl_Maybe_u32_State::ctor(p_1, input_value);
        Self { state_: __Cr_shared_ptr_State_f7f5a::new_State_0(p_1) }
    }
}

impl ReturnAction_i32_Impl_usize {
    #[inline]
    pub unsafe fn call(self) -> usize { (*self.state_.op_arrow()).value }
}

impl ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer {
    #[inline]
    pub unsafe fn call(self) -> MaybeLocal_SharedArrayBuffer { (*self.state_.op_arrow()).value }
}

impl ReturnAction_Maybe_u32_Impl_Maybe_u32 {
    #[inline]
    pub unsafe fn call(self) -> Maybe_u32 { (*self.state_.op_arrow()).value }
}

// We put our state on the heap so that the compiler-generated copy/move
// constructors work correctly even when U is a reference-like type. This is
// necessary only because we eagerly create State::value (see the note on
// that symbol for details). If we instead had only the input value as a
// member then the default constructors would work fine.
//
// For example, when R is std::string and U is std::string_view, value is a
// reference to the string backed by input_value. The copy constructor would
// copy both, so that we wind up with a new input_value object (with the
// same contents) and a reference to the *old* input_value object rather
// than the new one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnAction_i32_Impl_usize_State {
    // A copy of the value originally provided by the user. We retain this in
    // addition to the value of the mock function's result type below in case
    // the latter is a reference-like type. See the std::string_view example
    // in the documentation on Return.
    pub input_value: i32,
    // The value we actually return, as the type returned by the mock function
    // itself.
    //
    // We eagerly initialize this here, rather than lazily doing the implicit
    // conversion automatically each time Perform is called, for historical
    // reasons: in 2009-11, commit a070cbd91c (Google changelist 13540126)
    // made the Action<U()> conversion operator eagerly convert the R value to
    // U, but without keeping the R alive. This broke the use case discussed
    // in the documentation for Return, making reference-like types such as
    // std::string_view not safe to use as U where the input type R is a
    // value-like type such as std::string.
    //
    // The example the commit gave was not very clear, nor was the issue
    // thread (https://github.com/google/googlemock/issues/86), but it seems
    // the worry was about reference-like input types R that flatten to a
    // value-like type U when being implicitly converted. An example of this
    // is std::vector<bool>::reference, which is often a proxy type with an
    // reference to the underlying vector:
    //
    //     // Helper method: have the mock function return bools according
    //     // to the supplied script.
    //     void SetActions(MockFunction<bool(size_t)>& mock,
    //                     const std::vector<bool>& script) {
    //       for (size_t i = 0; i < script.size(); ++i) {
    //         EXPECT_CALL(mock, Call(i)).WillOnce(Return(script[i]));
    //       }
    //     }
    //
    //     TEST(Foo, Bar) {
    //       // Set actions using a temporary vector, whose operator[]
    //       // returns proxy objects that references that will be
    //       // dangling once the call to SetActions finishes and the
    //       // vector is destroyed.
    //       MockFunction<bool(size_t)> mock;
    //       SetActions(mock, {false, true});
    //
    //       EXPECT_FALSE(mock.AsStdFunction()(0));
    //       EXPECT_TRUE(mock.AsStdFunction()(1));
    //     }
    //
    // This eager conversion helps with a simple case like this, but doesn't
    // fully make these types work in general. For example the following still
    // uses a dangling reference:
    //
    //     TEST(Foo, Baz) {
    //       MockFunction<std::vector<std::string>()> mock;
    //
    //       // Return the same vector twice, and then the empty vector
    //       // thereafter.
    //       auto action = Return(std::initializer_list<std::string>{
    //           "taco", "burrito",
    //       });
    //
    //       EXPECT_CALL(mock, Call)
    //           .WillOnce(action)
    //           .WillOnce(action)
    //           .WillRepeatedly(Return(std::vector<std::string>{}));
    //
    //       EXPECT_THAT(mock.AsStdFunction()(),
    //                   ElementsAre("taco", "burrito"));
    //       EXPECT_THAT(mock.AsStdFunction()(),
    //                   ElementsAre("taco", "burrito"));
    //       EXPECT_THAT(mock.AsStdFunction()(), IsEmpty());
    //     }
    //
    pub value: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State {
    // A copy of the value originally provided by the user. We retain this in
    // addition to the value of the mock function's result type below in case
    // the latter is a reference-like type. See the std::string_view example
    // in the documentation on Return.
    pub input_value: Local_SharedArrayBuffer,
    // The value we actually return, as the type returned by the mock function
    // itself.
    //
    // We eagerly initialize this here, rather than lazily doing the implicit
    // conversion automatically each time Perform is called, for historical
    // reasons: in 2009-11, commit a070cbd91c (Google changelist 13540126)
    // made the Action<U()> conversion operator eagerly convert the R value to
    // U, but without keeping the R alive. This broke the use case discussed
    // in the documentation for Return, making reference-like types such as
    // std::string_view not safe to use as U where the input type R is a
    // value-like type such as std::string.
    //
    // The example the commit gave was not very clear, nor was the issue
    // thread (https://github.com/google/googlemock/issues/86), but it seems
    // the worry was about reference-like input types R that flatten to a
    // value-like type U when being implicitly converted. An example of this
    // is std::vector<bool>::reference, which is often a proxy type with an
    // reference to the underlying vector:
    //
    //     // Helper method: have the mock function return bools according
    //     // to the supplied script.
    //     void SetActions(MockFunction<bool(size_t)>& mock,
    //                     const std::vector<bool>& script) {
    //       for (size_t i = 0; i < script.size(); ++i) {
    //         EXPECT_CALL(mock, Call(i)).WillOnce(Return(script[i]));
    //       }
    //     }
    //
    //     TEST(Foo, Bar) {
    //       // Set actions using a temporary vector, whose operator[]
    //       // returns proxy objects that references that will be
    //       // dangling once the call to SetActions finishes and the
    //       // vector is destroyed.
    //       MockFunction<bool(size_t)> mock;
    //       SetActions(mock, {false, true});
    //
    //       EXPECT_FALSE(mock.AsStdFunction()(0));
    //       EXPECT_TRUE(mock.AsStdFunction()(1));
    //     }
    //
    // This eager conversion helps with a simple case like this, but doesn't
    // fully make these types work in general. For example the following still
    // uses a dangling reference:
    //
    //     TEST(Foo, Baz) {
    //       MockFunction<std::vector<std::string>()> mock;
    //
    //       // Return the same vector twice, and then the empty vector
    //       // thereafter.
    //       auto action = Return(std::initializer_list<std::string>{
    //           "taco", "burrito",
    //       });
    //
    //       EXPECT_CALL(mock, Call)
    //           .WillOnce(action)
    //           .WillOnce(action)
    //           .WillRepeatedly(Return(std::vector<std::string>{}));
    //
    //       EXPECT_THAT(mock.AsStdFunction()(),
    //                   ElementsAre("taco", "burrito"));
    //       EXPECT_THAT(mock.AsStdFunction()(),
    //                   ElementsAre("taco", "burrito"));
    //       EXPECT_THAT(mock.AsStdFunction()(), IsEmpty());
    //     }
    //
    pub value: MaybeLocal_SharedArrayBuffer,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnAction_Maybe_u32_Impl_Maybe_u32_State {
    // A copy of the value originally provided by the user. We retain this in
    // addition to the value of the mock function's result type below in case
    // the latter is a reference-like type. See the std::string_view example
    // in the documentation on Return.
    pub input_value: Maybe_u32,
    // The value we actually return, as the type returned by the mock function
    // itself.
    //
    // We eagerly initialize this here, rather than lazily doing the implicit
    // conversion automatically each time Perform is called, for historical
    // reasons: in 2009-11, commit a070cbd91c (Google changelist 13540126)
    // made the Action<U()> conversion operator eagerly convert the R value to
    // U, but without keeping the R alive. This broke the use case discussed
    // in the documentation for Return, making reference-like types such as
    // std::string_view not safe to use as U where the input type R is a
    // value-like type such as std::string.
    //
    // The example the commit gave was not very clear, nor was the issue
    // thread (https://github.com/google/googlemock/issues/86), but it seems
    // the worry was about reference-like input types R that flatten to a
    // value-like type U when being implicitly converted. An example of this
    // is std::vector<bool>::reference, which is often a proxy type with an
    // reference to the underlying vector:
    //
    //     // Helper method: have the mock function return bools according
    //     // to the supplied script.
    //     void SetActions(MockFunction<bool(size_t)>& mock,
    //                     const std::vector<bool>& script) {
    //       for (size_t i = 0; i < script.size(); ++i) {
    //         EXPECT_CALL(mock, Call(i)).WillOnce(Return(script[i]));
    //       }
    //     }
    //
    //     TEST(Foo, Bar) {
    //       // Set actions using a temporary vector, whose operator[]
    //       // returns proxy objects that references that will be
    //       // dangling once the call to SetActions finishes and the
    //       // vector is destroyed.
    //       MockFunction<bool(size_t)> mock;
    //       SetActions(mock, {false, true});
    //
    //       EXPECT_FALSE(mock.AsStdFunction()(0));
    //       EXPECT_TRUE(mock.AsStdFunction()(1));
    //     }
    //
    // This eager conversion helps with a simple case like this, but doesn't
    // fully make these types work in general. For example the following still
    // uses a dangling reference:
    //
    //     TEST(Foo, Baz) {
    //       MockFunction<std::vector<std::string>()> mock;
    //
    //       // Return the same vector twice, and then the empty vector
    //       // thereafter.
    //       auto action = Return(std::initializer_list<std::string>{
    //           "taco", "burrito",
    //       });
    //
    //       EXPECT_CALL(mock, Call)
    //           .WillOnce(action)
    //           .WillOnce(action)
    //           .WillRepeatedly(Return(std::vector<std::string>{}));
    //
    //       EXPECT_THAT(mock.AsStdFunction()(),
    //                   ElementsAre("taco", "burrito"));
    //       EXPECT_THAT(mock.AsStdFunction()(),
    //                   ElementsAre("taco", "burrito"));
    //       EXPECT_THAT(mock.AsStdFunction()(), IsEmpty());
    //     }
    //
    pub value: Maybe_u32,
}

impl ReturnAction_i32_Impl_usize_State {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, input_value_in: i32) {
        (*this).input_value = input_value_in;
        (*this).value = ImplicitCast__usize(*as_const_i32(&raw mut (*this).input_value) as usize);
    }
}

impl ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, input_value_in: Local_SharedArrayBuffer) {
        (*this).input_value = input_value_in;
        (*this).value =
            ImplicitCast__MaybeLocal_SharedArrayBuffer(MaybeLocal_SharedArrayBuffer::new_SharedArrayBuffer(
                *as_const_Local_SharedArrayBuffer(&raw mut (*this).input_value),
            ));
    }
}

impl ReturnAction_Maybe_u32_Impl_Maybe_u32_State {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, input_value_in: Maybe_u32) {
        (*this).input_value = input_value_in;
        (*this).value = ImplicitCast__Maybe_u32(*as_const_Maybe_u32(&raw mut (*this).input_value));
    }
}

// Implements the Return(x) action for a mock function that returns type U,
// but is only executed at most once. This allows us to store the original
// value and move construct the return value type on the first (and only)
// call.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnAction_i32_OnceImpl_usize {
    // Move the input value to the heap and make it copyable.
    pub input_value_: shared_ptr_i32,
}

impl rt::Destroy for ReturnAction_i32_OnceImpl_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnAction_i32_OnceImpl_usize) { ReturnAction_i32_OnceImpl_usize::dtor(this) }
}

impl ReturnAction_i32_OnceImpl_usize {
    #[inline]
    pub unsafe fn new_OnceImpl_usize_ref(p1: Self) -> Self {
        Self { input_value_: shared_ptr_i32::new(p1.input_value_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_i32::dtor(&raw mut (*this).input_value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnAction_Maybe_u32_OnceImpl_Maybe_u32 {
    // Move the input value to the heap and make it copyable.
    pub input_value_: shared_ptr_Maybe_u32,
}

impl rt::Destroy for ReturnAction_Maybe_u32_OnceImpl_Maybe_u32 {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnAction_Maybe_u32_OnceImpl_Maybe_u32) {
        ReturnAction_Maybe_u32_OnceImpl_Maybe_u32::dtor(this)
    }
}

impl ReturnAction_Maybe_u32_OnceImpl_Maybe_u32 {
    #[inline]
    pub unsafe fn new_OnceImpl_Maybe_u32_ref(p1: Self) -> Self {
        Self { input_value_: shared_ptr_Maybe_u32::new(p1.input_value_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_Maybe_u32::dtor(&raw mut (*this).input_value_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnAction_Reduction_OnceImpl_Reduction {
    // Move the input value to the heap and make it copyable.
    pub input_value_: shared_ptr_Reduction,
}

impl rt::Destroy for ReturnAction_Reduction_OnceImpl_Reduction {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnAction_Reduction_OnceImpl_Reduction) {
        ReturnAction_Reduction_OnceImpl_Reduction::dtor(this)
    }
}

impl ReturnAction_Reduction_OnceImpl_Reduction {
    #[inline]
    pub unsafe fn new_OnceImpl_Reduction_ref(p1: Self) -> Self {
        Self { input_value_: shared_ptr_Reduction::new(p1.input_value_) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { shared_ptr_Reduction::dtor(&raw mut (*this).input_value_); }
}

impl ReturnAction_i32_OnceImpl_usize {
    #[inline]
    pub unsafe fn new(input_value: i32) -> Self {
        Self {
            input_value_: shared_ptr_i32::new_i32_0(rt::new_at(
                rt::operator_new(size_of::<i32>()) as *mut i32,
                input_value,
            )),
        }
    }
}

impl ReturnAction_Maybe_u32_OnceImpl_Maybe_u32 {
    #[inline]
    pub unsafe fn new(input_value: Maybe_u32) -> Self {
        Self {
            input_value_: shared_ptr_Maybe_u32::new_Maybe_u32_0(rt::new_at(
                rt::operator_new(size_of::<Maybe_u32>()) as *mut Maybe_u32,
                input_value,
            )),
        }
    }
}

impl ReturnAction_Reduction_OnceImpl_Reduction {
    #[inline]
    pub unsafe fn new(input_value: Reduction) -> Self {
        Self {
            input_value_: shared_ptr_Reduction::new_Reduction_0(rt::new_at(
                rt::operator_new(size_of::<Reduction>()) as *mut Reduction,
                input_value,
            )),
        }
    }
}

impl ReturnAction_i32_OnceImpl_usize {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> usize { *(*this).input_value_.op_deref() as usize }
}

impl ReturnAction_Maybe_u32_OnceImpl_Maybe_u32 {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> Maybe_u32 { *(*this).input_value_.op_deref() }
}

impl ReturnAction_Reduction_OnceImpl_Reduction {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> Reduction { *(*this).input_value_.op_deref() }
}

// Implements the polymorphic DoDefault() action.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoDefaultAction {
    pub _empty: u8,
}

impl DoDefaultAction {
    // This template type conversion operator allows DoDefault() to be
    // used in any function.
    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_2dfa7(ret: *mut testing_Action_fn_ac875, this: Self) {
        *ret = testing_Action_fn_ac875::new();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_d9ca0(ret: *mut testing_Action_fn_9d0a5, this: Self) {
        *ret = testing_Action_fn_9d0a5::new();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_175c8(ret: *mut testing_Action_fn_a220a, this: Self) {
        *ret = testing_Action_fn_a220a::new();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_f18fe(ret: *mut testing_Action_fn_33082, this: Self) {
        *ret = testing_Action_fn_33082::new();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_fcf1f(ret: *mut testing_Action_fn_4617d, this: Self) {
        *ret = testing_Action_fn_4617d::new();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_701a6(ret: *mut testing_Action_fn_84647, this: Self) {
        *ret = testing_Action_fn_84647::new();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_918ef(ret: *mut testing_Action_fn_800e0, this: Self) {
        *ret = testing_Action_fn_800e0::new();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_8ebf5(ret: *mut testing_Action_fn_e9b61, this: Self) {
        *ret = testing_Action_fn_e9b61::new();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_6883a(ret: *mut testing_Action_fn_dd7b1, this: Self) {
        *ret = testing_Action_fn_dd7b1::new();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_b3f1c(ret: *mut testing_Action_fn_c55fc, this: Self) {
        *ret = testing_Action_fn_c55fc::new();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_f842c(ret: *mut testing_Action_fn_d815e, this: Self) {
        *ret = testing_Action_fn_d815e::new();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_d5804(ret: *mut testing_Action_fn_b56b2, this: Self) {
        *ret = testing_Action_fn_b56b2::new();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_5079e(ret: *mut testing_Action_fn_558c8, this: Self) {
        *ret = testing_Action_fn_558c8::new();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_f0abe(ret: *mut testing_Action_fn_00112, this: Self) {
        *ret = testing_Action_fn_00112::new();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_c3039(ret: *mut testing_Action_fn_a3fdb, this: Self) {
        *ret = testing_Action_fn_a3fdb::new();
    }
}

// Creates an action that returns a value.
//
// The returned type can be used with a mock function returning a non-void,
// non-reference type U as follows:
//
//  *  If R is convertible to U and U is move-constructible, then the action can
//     be used with WillOnce.
//
//  *  If const R& is convertible to U and U is copy-constructible, then the
//     action can be used with both WillOnce and WillRepeatedly.
//
// The mock expectation contains the R value from which the U return value is
// constructed (a move/copy of the argument to Return). This means that the R
// value will survive at least until the mock object's expectations are cleared
// or the mock object is destroyed, meaning that U can safely be a
// reference-like type such as std::string_view:
//
//     // The mock function returns a view of a copy of the string fed to
//     // Return. The view is valid even after the action is performed.
//     MockFunction<std::string_view()> mock;
//     EXPECT_CALL(mock, Call).WillOnce(Return(std::string("taco")));
//     const std::string_view result = mock.AsStdFunction()();
//     EXPECT_EQ("taco", result);
//
pub unsafe fn Return_i32(value: i32) -> ReturnAction_i32 { ReturnAction_i32::new(value) }

pub unsafe fn Return_Local_SharedArrayBuffer(value: Local_SharedArrayBuffer) -> ReturnAction_Local_SharedArrayBuffer {
    ReturnAction_Local_SharedArrayBuffer::new(value)
}

pub unsafe fn Return_Maybe_u32(value: Maybe_u32) -> ReturnAction_Maybe_u32 { ReturnAction_Maybe_u32::new(value) }

pub unsafe fn Return_Reduction(value: Reduction) -> ReturnAction_Reduction { ReturnAction_Reduction::new(value) }

// Creates an action that does the default action for the give mock function.
#[inline]
pub unsafe fn DoDefault() -> DoDefaultAction { rt::zeroed!(DoDefaultAction) }
