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

use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::Object;
use crate::lib::__functional::function::{
    __Cr_function_02e11, __Cr_function_3d7ed, __Cr_function_703b7, __Cr_function_7c2b3, __Cr_function_8eaa9,
    __Cr_function_c4f7d, __Cr_function_fn_0dc22, __Cr_function_fn_1027a, __Cr_function_fn_28431,
    __Cr_function_fn_3eedd, __Cr_function_fn_5b4b3, __Cr_function_fn_83133, __Cr_function_fn_8b189,
    __Cr_function_fn_96194, __Cr_function_fn_ccfbc, __Cr_function_fn_d0930, __Cr_function_fn_d6036,
    __Cr_function_fn_e17d7, __Cr_op_eq_function_fn_ref_mutrtcvoid_734_063f9,
    __Cr_op_eq_function_fn_ref_mutrtcvoid_734_67df7, __Cr_op_eq_function_fn_ref_mutrtcvoid_734_6efa3,
    __Cr_op_eq_function_fn_ref_mutrtcvoid_734_8d941, __Cr_op_eq_function_fn_ref_mutrtcvoid_734_93607,
    __Cr_op_eq_function_fn_ref_mutrtcvoid_734_fd06b, __policy_storage,
};
use crate::lib::__memory::shared_ptr::{shared_ptr, shared_ptr_State};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::tuple::{
    __Cr_tuple_39ed7, __Cr_tuple_ae173, tuple_122e, tuple_FunctionRef_fn, tuple_Isolate_ptr_8b82,
    tuple_Isolate_ptr_Local_Object, tuple_Isolate_ptr_u32, tuple_Node_ptr_458a, tuple_Node_ptr_Node_ptr,
    tuple_Node_ptr_Node_ptr_u32, tuple_unique_ptr_Task_cb6d, tuple_unique_ptr_Task_e724,
};
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::node::Node;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::test_::unittests::copies::lib::__functional::function::{op_eq_void, op_eq_void_Node_ptr_7da9};
use crate::test_::unittests::copies::lib::__memory::shared_ptr::{
    __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_11a94, __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_2294f,
    __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_45cfc, __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_48b18,
    __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_5ae7f, __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_8b61c,
    __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_8d3f0, __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_9eec4,
    __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_a37f9, __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_a8166,
    __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_e9cbb, __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_f4422,
    __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_f55b4, __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_f6e3c,
    make_shared_71e9, make_shared_OnceImpl_usize_OnceImpl_usize_0, make_shared_eb84,
};
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{Apply_function_fn_ref_0c6c,
    Apply_function_fn_ref_28fd, Apply_function_fn_ref_35be, Apply_function_fn_ref_5b86, Apply_function_fn_ref_5f65, Apply_function_fn_ref_698d,
    Apply_function_fn_ref_6ba3, Apply_function_fn_ref_8581, Apply_function_fn_ref_d2db, Apply_function_fn_ref_e862, Apply_function_fn_ref_tuple,
Apply_function_fn_ref_tuple_GCConfig};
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
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    TypedExpectation_ActionAdaptor, TypedExpectation_fn_ActionAdaptor,
};
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    Apply_tuple_ref, internal_Apply_function_fn_ref_T_440_589d3, internal_Apply_function_fn_ref_T_440_e3561,
};
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::IllegalDoDefault;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::ImplicitCast_;

// To implement an action Foo, define:
//   1. a class FooAction that implements the ActionInterface interface, and
//   2. a factory function that creates an Action object from a
//      const FooAction*.
//
// The two-level delegation design follows that of Matcher, providing
// consistency for extension developers.  It also eases ownership
// management as Action objects can now be copied like plain values.

/// BuiltInDefaultValueGetter<T, true>::Get() returns a
/// default-constructed T value.  BuiltInDefaultValueGetter<T,
/// false>::Get() crashes with an error.
///
/// This primary template is used when kDefaultConstructible is true.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValueGetter<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl BuiltInDefaultValueGetter<__Cr_optional_15d95<i32>> {
    #[inline]
    pub unsafe fn internal_Get_4f213() -> __Cr_optional_15d95<i32> { __Cr_optional_15d95::<i32>::__Cr_new_fc009() }
}

impl BuiltInDefaultValueGetter<Maybe<bool>> {
    #[inline]
    pub unsafe fn internal_Get_9f9c5() -> Maybe<bool> { Maybe::<bool>::v8_new_0d463() }
}

impl BuiltInDefaultValueGetter<Maybe<u32>> {
    #[inline]
    pub unsafe fn internal_Get_bd0ce() -> Maybe<u32> { Maybe::<u32>::v8_new_22c1f() }
}

impl<T: Copy> BuiltInDefaultValueGetter<MaybeLocal<T>> {
    #[inline]
    pub unsafe fn internal_Get_6533f() -> MaybeLocal<T> { MaybeLocal::<T>::new() }
}

impl BuiltInDefaultValueGetter<Reduction> {
    #[inline]
    pub unsafe fn internal_Get_2182e() -> Reduction { Reduction::new(std::ptr::null_mut::<Node>()) }
}

/// BuiltInDefaultValue<T>::Get() returns the "built-in" default value
/// for type T, which is NULL when T is a raw pointer type, 0 when T is
/// a numeric type, false when T is bool, or "" when T is string or
/// std::string.  In addition, in C++11 and above, it turns a
/// default-constructed T value if T is default constructible.  For any
/// other type T, the built-in default T value is undefined, and the
/// function will abort the process.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValue<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> BuiltInDefaultValue<T> {
    /// This function returns true if and only if type T has a built-in default
    /// value.
    #[inline]
    pub unsafe fn Exists() -> bool { true }
}

impl BuiltInDefaultValue<__Cr_optional_15d95<i32>> {
    #[inline]
    pub unsafe fn internal_Get_99813() -> __Cr_optional_15d95<i32> {
        BuiltInDefaultValueGetter::<__Cr_optional_15d95<i32>>::internal_Get_4f213()
    }
}

impl BuiltInDefaultValue<Maybe<bool>> {
    #[inline]
    pub unsafe fn internal_Get_ec36f() -> Maybe<bool> { BuiltInDefaultValueGetter::<Maybe<bool>>::internal_Get_9f9c5() }
}

impl BuiltInDefaultValue<Maybe<u32>> {
    #[inline]
    pub unsafe fn internal_Get_f5f3e() -> Maybe<u32> { BuiltInDefaultValueGetter::<Maybe<u32>>::internal_Get_bd0ce() }
}

impl<T: Copy> BuiltInDefaultValue<MaybeLocal<T>> {
    #[inline]
    pub unsafe fn internal_Get_7de33() -> MaybeLocal<T> {
        BuiltInDefaultValueGetter::<MaybeLocal<T>>::internal_Get_6533f()
    }
}

impl BuiltInDefaultValue<Reduction> {
    #[inline]
    pub unsafe fn internal_Get_37af0() -> Reduction { BuiltInDefaultValueGetter::<Reduction>::internal_Get_2182e() }
}

/// This partial specialization defines the default values for pointer
/// types.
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

/// NOLINT
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValue_usize {
    pub _empty: u8,
}

impl BuiltInDefaultValue_usize {
    #[inline]
    pub unsafe fn Exists() -> bool {
        // NOLINT
        true
    }

    #[inline]
    pub unsafe fn Get() -> usize {
        // NOLINT
        0
    }
}

/// An action that can only be used once.
///
/// This is accepted by WillOnce, which doesn't require the underlying action to
/// be copy-constructible (only move-constructible), and promises to invoke it as
/// an rvalue reference. This allows the action to work with move-only types like
/// std::move_only_function in a type-safe manner.
///
/// For example:
///
///     // Assume we have some API that needs to accept a unique pointer to some
///     // non-copyable object Foo.
///     void AcceptUniquePointer(std::unique_ptr<Foo> foo);
///
///     // We can define an action that provides a Foo to that API. Because It
///     // has to give away its unique pointer, it must not be called more than
///     // once, so its call operator is &&-qualified.
///     struct ProvideFoo {
///       std::unique_ptr<Foo> foo;
///
///       void operator()() && {
///         AcceptUniquePointer(std::move(Foo));
///       }
///     };
///
///     // This action can be used with WillOnce.
///     EXPECT_CALL(mock, Call)
///         .WillOnce(ProvideFoo{std::make_unique<Foo>(...)});
///
///     // But a call to WillRepeatedly will fail to compile. This is correct,
///     // since the action cannot correctly be used repeatedly.
///     EXPECT_CALL(mock, Call)
///         .WillRepeatedly(ProvideFoo{std::make_unique<Foo>(...)});
///
/// A less-contrived example would be an action that returns an arbitrary type,
/// whose &&-qualified call operator is capable of dealing with move-only types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnceAction<T> {
    pub function_: T,
}

impl rt::Destroy for OnceAction<__Cr_function_8eaa9<*mut Isolate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction<__Cr_function_8eaa9<*mut Isolate>>) {
        OnceAction::<__Cr_function_8eaa9<*mut Isolate>>::testing_dtor_cb7e8(this)
    }
}

impl OnceAction<__Cr_function_8eaa9<*mut Isolate>> {
    #[inline]
    pub unsafe fn testing_dtor_cb7e8(this: *mut Self) {
        <__Cr_function_8eaa9<*mut Isolate>>::__Cr_dtor_da1a2(&raw mut (*this).function_);
    }

    /// Construct from a callable that is directly compatible with our mocked
    /// signature: it accepts our function type's arguments and returns something
    /// convertible to our result type.
    #[inline]
    pub unsafe fn testing_ctor_Lambda_0_Lambda_ref_462_1af06(
        this: *mut Self,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    ) {
        <__Cr_function_8eaa9<*mut Isolate>>::__Cr_ctor_StdFunctionAdaptor_Lambda_void_StdFunctionAdaptor_Lambda_647_2893f(&raw mut (*this).function_, OnceAction_StdFunctionAdaptor::<ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda>::testing_new_Lambda_CallableTag_Lambda_ref_516_49a16(OnceAction_StdFunctionAdaptor_CallableTag::<ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda> { _empty: 0, _of: std::marker::PhantomData }, callable));
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_0_Lambda_ref_462_38ffd(
        this: *mut Self,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    ) {
        <__Cr_function_8eaa9<*mut Isolate>>::__Cr_ctor_StdFunctionAdaptor_Lambda_void_StdFunctionAdaptor_Lambda_647_8c5fd(&raw mut (*this).function_, OnceAction_StdFunctionAdaptor::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335>::testing_new_Lambda_CallableTag_Lambda_ref_516_c1b12(OnceAction_StdFunctionAdaptor_CallableTag::<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335> { _empty: 0, _of: std::marker::PhantomData }, callable));
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_0_Lambda_ref_462_fe150(
        this: *mut Self,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    ) {
        <__Cr_function_8eaa9<*mut Isolate>>::__Cr_ctor_StdFunctionAdaptor_Lambda_void_StdFunctionAdaptor_Lambda_647_4b48c(&raw mut (*this).function_, OnceAction_StdFunctionAdaptor::<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367>::testing_new_Lambda_CallableTag_Lambda_ref_516_799e3(OnceAction_StdFunctionAdaptor_CallableTag::<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367> { _empty: 0, _of: std::marker::PhantomData }, callable));
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_0_Lambda_ref_462_719da(
        this: *mut Self,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    ) {
        <__Cr_function_8eaa9<*mut Isolate>>::__Cr_ctor_StdFunctionAdaptor_Lambda_void_StdFunctionAdaptor_Lambda_647_457fb(&raw mut (*this).function_, OnceAction_StdFunctionAdaptor::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392>::testing_new_Lambda_CallableTag_Lambda_ref_516_43a18(OnceAction_StdFunctionAdaptor_CallableTag::<ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392> { _empty: 0, _of: std::marker::PhantomData }, callable));
    }

    #[inline]
    pub unsafe fn testing_new_OnceAction_fn_ref_2ff3f(p1: *mut Self) -> Self {
        Self {
            function_: <__Cr_function_8eaa9<*mut Isolate>>::__Cr_new_function_fn_ref_b38e9(&raw mut (*p1).function_),
        }
    }
}

impl rt::Destroy for OnceAction<__Cr_function_7c2b3<usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction<__Cr_function_7c2b3<usize>>) {
        OnceAction::<__Cr_function_7c2b3<usize>>::testing_dtor_972d5(this)
    }
}

impl OnceAction<__Cr_function_7c2b3<usize>> {
    #[inline]
    pub unsafe fn testing_dtor_972d5(this: *mut Self) {
        __Cr_function_7c2b3::<usize>::__Cr_dtor_e8b6e(&raw mut (*this).function_);
    }

    #[inline]
    pub unsafe fn ctor_OnceImpl_usize_0(this: *mut Self, callable: ReturnAction_OnceImpl<i32, usize>) {
        __Cr_function_7c2b3::<usize>::ctor_2625(
            &raw mut (*this).function_,
            OnceAction_fn_StdFunctionAdaptor_OnceImpl_usize::new_OnceImpl_usize(
                OnceAction_fn_StdFunctionAdaptor_OnceImpl_usize_CallableTag {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                callable,
            ),
        );
    }

    #[inline]
    pub unsafe fn testing_new_OnceAction_fn_ref_13762(p1: *mut Self) -> Self {
        Self { function_: __Cr_function_7c2b3::<usize>::__Cr_new_function_fn_ref_4834f(&raw mut (*p1).function_) }
    }

    /// Invoke the underlying action callable with which we were constructed,
    /// handing it the supplied arguments.
    #[inline]
    pub unsafe fn testing_Call_ce438(this: *mut Self) -> usize {
        __Cr_function_7c2b3::<usize>::call(&raw const (*this).function_)
    }
}

impl rt::Destroy for OnceAction<__Cr_function_fn_ccfbc> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction<__Cr_function_fn_ccfbc>) {
        OnceAction::<__Cr_function_fn_ccfbc>::testing_dtor_294fc(this)
    }
}

impl OnceAction<__Cr_function_fn_ccfbc> {
    #[inline]
    pub unsafe fn testing_dtor_294fc(this: *mut Self) {
        __Cr_function_fn_ccfbc::__Cr_dtor_a28e1(&raw mut (*this).function_);
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_0_Lambda_ref_462_06c0a(
        this: *mut Self,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    ) {
        __Cr_function_fn_ccfbc::__Cr_ctor_StdFunctionAdaptor_Lambda_void_StdFunctionAdaptor_Lambda_647_096b7(
            &raw mut (*this).function_,
            OnceAction_StdFunctionAdaptor::<
                ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
            >::testing_new_Lambda_CallableTag_Lambda_ref_516_a4697(
                OnceAction_StdFunctionAdaptor_CallableTag::<
                    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
                > {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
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
            OnceAction_StdFunctionAdaptor::<
                ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
            >::testing_new_Lambda_CallableTag_Lambda_ref_516_c6c40(
                OnceAction_StdFunctionAdaptor_CallableTag::<
                    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
                > {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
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
            OnceAction_StdFunctionAdaptor::<
                ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
            >::testing_new_Lambda_CallableTag_Lambda_ref_516_5a4de(
                OnceAction_StdFunctionAdaptor_CallableTag::<
                    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
                > {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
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
            OnceAction_StdFunctionAdaptor::<
                ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
            >::testing_new_Lambda_CallableTag_Lambda_ref_516_79c5c(
                OnceAction_StdFunctionAdaptor_CallableTag::<
                    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
                > {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                callable,
            ),
        );
    }

    #[inline]
    pub unsafe fn testing_new_OnceAction_fn_ref_3a3fa(p1: *mut Self) -> Self {
        Self { function_: __Cr_function_fn_ccfbc::__Cr_new_function_fn_ref_aff56(&raw mut (*p1).function_) }
    }
}

impl rt::Destroy for OnceAction<__Cr_function_fn_1027a> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction<__Cr_function_fn_1027a>) {
        OnceAction::<__Cr_function_fn_1027a>::testing_dtor_2033b(this)
    }
}

impl OnceAction<__Cr_function_fn_1027a> {
    #[inline]
    pub unsafe fn testing_dtor_2033b(this: *mut Self) {
        __Cr_function_fn_1027a::__Cr_dtor_31745(&raw mut (*this).function_);
    }

    #[inline]
    pub unsafe fn ctor_f818(
        this: *mut Self,
        callable: OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>,
    ) {
        __Cr_function_fn_1027a::ctor_2754(
            &raw mut (*this).function_,
            OnceAction_StdFunctionAdaptor::<
                OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>,
            >::new_9bcb(
                OnceAction_StdFunctionAdaptor_CallableTag::<
                    OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>,
                > {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                callable,
            ),
        );
    }

    /// As above, but for a callable that ignores the mocked function's arguments.
    #[inline]
    pub unsafe fn ctor_OnceImpl_Maybe_u32_0(this: *mut Self, callable: ReturnAction_Maybe_u32_OnceImpl_Maybe_u32) {
        Self::ctor_f818(
            this,
            rt::scoped(OnceAction_IgnoreIncomingArguments::<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32> {
                callable: ReturnAction_Maybe_u32_OnceImpl_Maybe_u32::new(callable),
            })
            .0,
        );
    }

    #[inline]
    pub unsafe fn testing_new_OnceAction_fn_ref_9b5a0(p1: *mut Self) -> Self {
        Self { function_: __Cr_function_fn_1027a::__Cr_new_function_fn_ref_74b3b(&raw mut (*p1).function_) }
    }
}

impl rt::Destroy for OnceAction<__Cr_function_fn_96194> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction<__Cr_function_fn_96194>) {
        OnceAction::<__Cr_function_fn_96194>::testing_dtor_87c58(this)
    }
}

impl OnceAction<__Cr_function_fn_96194> {
    #[inline]
    pub unsafe fn testing_dtor_87c58(this: *mut Self) {
        __Cr_function_fn_96194::__Cr_dtor_233c5(&raw mut (*this).function_);
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_0_Lambda_ref_462_4ba06(
        this: *mut Self,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    ) {
        __Cr_function_fn_96194::__Cr_ctor_StdFunctionAdaptor_Lambda_void_StdFunctionAdaptor_Lambda_647_48b87(
            &raw mut (*this).function_,
            OnceAction_StdFunctionAdaptor::<
                ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
            >::testing_new_Lambda_CallableTag_Lambda_ref_516_63dbd(
                OnceAction_StdFunctionAdaptor_CallableTag::<
                    ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
                > {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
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
            OnceAction_StdFunctionAdaptor::<
                ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
            >::testing_new_Lambda_CallableTag_Lambda_ref_516_a7a39(
                OnceAction_StdFunctionAdaptor_CallableTag::<
                    ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
                > {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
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
            OnceAction_StdFunctionAdaptor::<
                ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
            >::testing_new_Lambda_CallableTag_Lambda_ref_516_54c9f(
                OnceAction_StdFunctionAdaptor_CallableTag::<
                    ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
                > {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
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
            OnceAction_StdFunctionAdaptor::<
                ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
            >::testing_new_Lambda_CallableTag_Lambda_ref_516_d882b(
                OnceAction_StdFunctionAdaptor_CallableTag::<
                    ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
                > {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                callable,
            ),
        );
    }

    #[inline]
    pub unsafe fn testing_new_OnceAction_fn_ref_e4309(p1: *mut Self) -> Self {
        Self { function_: __Cr_function_fn_96194::__Cr_new_function_fn_ref_a5b58(&raw mut (*p1).function_) }
    }
}

impl rt::Destroy for OnceAction<__Cr_function_fn_3eedd> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction<__Cr_function_fn_3eedd>) {
        OnceAction::<__Cr_function_fn_3eedd>::testing_dtor_b6157(this)
    }
}

impl OnceAction<__Cr_function_fn_3eedd> {
    #[inline]
    pub unsafe fn testing_dtor_b6157(this: *mut Self) {
        __Cr_function_fn_3eedd::__Cr_dtor_6d9aa(&raw mut (*this).function_);
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_0_Lambda_ref_462_4a58a(
        this: *mut Self,
        callable: *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda,
    ) {
        __Cr_function_fn_3eedd::__Cr_ctor_StdFunctionAdaptor_Lambda_void_StdFunctionAdaptor_Lambda_647_ce6a6(&raw mut (*this).function_, OnceAction_StdFunctionAdaptor::<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>::testing_new_Lambda_CallableTag_Lambda_ref_516_9c466(OnceAction_StdFunctionAdaptor_CallableTag::<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda> { _empty: 0, _of: std::marker::PhantomData }, callable));
    }

    #[inline]
    pub unsafe fn testing_new_OnceAction_fn_ref_236d0(p1: *mut Self) -> Self {
        Self { function_: __Cr_function_fn_3eedd::__Cr_new_function_fn_ref_ef154(&raw mut (*p1).function_) }
    }

    #[inline]
    pub unsafe fn Call_Isolate_ptr_u32(
        this: *mut Self,
        args: *mut Isolate,
        args_2: u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        __Cr_function_fn_3eedd::__Cr_call_T_T_const_041fd(&raw const (*this).function_, args, args_2)
    }
}

pub type OnceAction_fn = OnceAction<__Cr_function_8eaa9<*mut Node, Reduction>>;

impl rt::Destroy for OnceAction_fn {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction_fn) { OnceAction_fn::testing_dtor_58e82(this) }
}

impl OnceAction_fn {
    #[inline]
    pub unsafe fn testing_dtor_58e82(this: *mut Self) {
        __Cr_function_8eaa9::<*mut Node, Reduction>::__Cr_dtor_ca4eb(&raw mut (*this).function_);
    }

    #[inline]
    pub unsafe fn ctor_de51(this: *mut Self, callable: OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction) {
        __Cr_function_8eaa9::<*mut Node, Reduction>::ctor_5cfc(
            &raw mut (*this).function_,
            OnceAction_StdFunctionAdaptor::<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction>::new_5c98(
                OnceAction_StdFunctionAdaptor_CallableTag::<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction> {
                    _empty: 0,
                    _of: std::marker::PhantomData,
                },
                callable,
            ),
        );
    }

    #[inline]
    pub unsafe fn ctor_OnceImpl_Reduction_0(this: *mut Self, callable: ReturnAction_OnceImpl<Reduction, Reduction>) {
        Self::ctor_de51(
            this,
            rt::scoped(OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction {
                callable: ReturnAction_OnceImpl::<Reduction, Reduction>::new(callable),
            })
            .0,
        );
    }

    #[inline]
    pub unsafe fn testing_new_OnceAction_fn_ref_4aac9(p1: *mut Self) -> Self {
        Self {
            function_: __Cr_function_8eaa9::<*mut Node, Reduction>::__Cr_new_function_fn_ref_1be45(
                &raw mut (*p1).function_,
            ),
        }
    }
}

impl rt::Destroy for OnceAction<__Cr_function_fn_d0930> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction<__Cr_function_fn_d0930>) {
        OnceAction::<__Cr_function_fn_d0930>::testing_dtor_98df5(this)
    }
}

impl OnceAction<__Cr_function_fn_d0930> {
    #[inline]
    pub unsafe fn testing_dtor_98df5(this: *mut Self) { __Cr_function_fn_d0930::dtor(&raw mut (*this).function_); }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_0_Lambda_ref_462_c4499(
        this: *mut Self,
        callable: *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
    ) {
        __Cr_function_fn_d0930::ctor_StdFunctionAdaptor_Lambda_void(&raw mut (*this).function_, OnceAction_StdFunctionAdaptor::<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda>::testing_new_Lambda_CallableTag_Lambda_ref_516_8b5c4(OnceAction_StdFunctionAdaptor_CallableTag::<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda> { _empty: 0, _of: std::marker::PhantomData }, callable));
    }

    #[inline]
    pub unsafe fn testing_new_OnceAction_fn_ref_928a5(p1: *mut Self) -> Self {
        Self { function_: __Cr_function_fn_d0930::__Cr_new_function_fn_ref_12d81(&raw mut (*p1).function_) }
    }

    #[inline]
    pub unsafe fn testing_Call_ed3f1(this: *mut Self) { __Cr_function_fn_d0930::call(&raw const (*this).function_); }
}

impl<T: Copy, U: Copy> OnceAction<__Cr_function_8eaa9<*mut T, U>> {
    #[inline]
    pub unsafe fn Call_T(this: *mut Self, args: *mut T) -> U {
        __Cr_function_8eaa9::<*mut T, U>::__Cr_call_T_const_a7ced(&raw const (*this).function_, args)
    }
}

impl<T: Copy, U: Copy> OnceAction<__Cr_function_3d7ed<*mut Isolate, *mut Local<T>, Maybe<U>>> {
    #[inline]
    pub unsafe fn Call_Isolate_ptr_T(this: *mut Self, args: *mut Isolate, args_2: Local<T>) -> Maybe<U> {
        __Cr_function_3d7ed::<*mut Isolate, *mut Local<T>, Maybe<U>>::__Cr_call_T_T_const_7d45f(
            &raw const (*this).function_,
            args,
            args_2,
        )
    }
}

/// An adaptor that wraps a callable that is compatible with our signature and
/// being invoked as an rvalue reference so that it can be used as an
/// StdFunctionAdaptor. This throws away type safety, but that's fine because
/// this is only used by WillOnce, which we know calls at most once.
///
/// Once we have something like std::move_only_function from C++23, we can do
/// away with this.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnceAction_StdFunctionAdaptor<Callable> {
    /// We must put the callable on the heap so that we are copyable, which
    /// std::function needs.
    pub callable_: shared_ptr<Callable>,
    pub _of: std::marker::PhantomData<Callable>,
}

impl<Callable: Copy> rt::Destroy for OnceAction_StdFunctionAdaptor<Callable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction_StdFunctionAdaptor<Callable>) {
        OnceAction_StdFunctionAdaptor::<Callable>::dtor(this)
    }
}

impl<Callable: Copy> OnceAction_StdFunctionAdaptor<Callable> {
    #[inline]
    pub unsafe fn testing_new_T_888c1(p1: Self) -> Self {
        Self { callable_: <shared_ptr<Callable>>::__Cr_new_T_d58d3(p1.callable_), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn testing_new_T_49f03(p1: *mut Self) -> Self {
        Self {
            callable_: <shared_ptr<Callable>>::__Cr_new_T_8c1f9(&raw mut (*p1).callable_),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <shared_ptr<Callable>>::dtor(&raw mut (*this).callable_); }
}

pub type OnceAction_fn_StdFunctionAdaptor_OnceImpl_usize =
    OnceAction_StdFunctionAdaptor<ReturnAction_OnceImpl<i32, usize>>;

/// A tag indicating that the (otherwise universal) constructor is accepting
/// the callable itself, instead of e.g. stealing calls for the move
/// constructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnceAction_StdFunctionAdaptor_CallableTag<Callable> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Callable>,
}

pub type OnceAction_fn_StdFunctionAdaptor_OnceImpl_usize_CallableTag =
    OnceAction_StdFunctionAdaptor_CallableTag<ReturnAction_OnceImpl<i32, usize>>;

impl
    OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    >
{
    #[inline]
    pub unsafe fn testing_new_Lambda_CallableTag_Lambda_ref_516_49a16(
        p1: OnceAction_StdFunctionAdaptor_CallableTag<
            ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
        >,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda,
    ) -> Self {
        Self {
            callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_f4422(callable),
            _of: std::marker::PhantomData,
        }
    }

    /// Rather than explicitly returning Result, we return whatever the wrapped
    /// callable returns. This allows for compatibility with existing uses like
    /// the following, when the mocked function returns void:
    ///
    ///     EXPECT_CALL(mock_fn_, Call)
    ///         .WillOnce([&] {
    ///            [...]
    ///            return 0;
    ///         });
    ///
    /// Such a callable can be turned into std::function<void()>. If we use an
    /// explicit return type of Result here then it *doesn't* work with
    /// std::function, because we'll get a "void function should not return a
    /// value" error.
    ///
    /// We need not worry about incompatible result types because the SFINAE on
    /// OnceAction already checks this for us. std::is_invocable_r_v itself makes
    /// the same allowance for void result types.
    #[inline]
    pub unsafe fn testing_call_Isolate_ptr_Isolate_ptr_ref_const_538_1495c(self, args: *mut Isolate) -> bool {
        ValueSerializerTestWithHostObject_RoundTripHostJSObjectWithoutCustomHostObject_Test_TestBody_Lambda::call(
            self.callable_.op_deref(),
            args,
        )
    }
}

impl OnceAction_StdFunctionAdaptor<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335> {
    #[inline]
    pub unsafe fn testing_new_Lambda_CallableTag_Lambda_ref_516_c1b12(
        p1: OnceAction_StdFunctionAdaptor_CallableTag<
            ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
        >,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335,
    ) -> Self {
        Self {
            callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_45cfc(callable),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_call_Isolate_ptr_Isolate_ptr_ref_const_538_212fa(self, args: *mut Isolate) -> bool {
        ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3335::call(
            self.callable_.op_deref(),
            args,
        )
    }
}

impl OnceAction_StdFunctionAdaptor<ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367> {
    #[inline]
    pub unsafe fn testing_new_Lambda_CallableTag_Lambda_ref_516_799e3(
        p1: OnceAction_StdFunctionAdaptor_CallableTag<
            ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
        >,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367,
    ) -> Self {
        Self {
            callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_e9cbb(callable),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_call_Isolate_ptr_Isolate_ptr_ref_const_538_ee7a3(self, args: *mut Isolate) -> bool {
        ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3367::call(
            self.callable_.op_deref(),
            args,
        )
    }
}

impl
    OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    >
{
    #[inline]
    pub unsafe fn testing_new_Lambda_CallableTag_Lambda_ref_516_43a18(
        p1: OnceAction_StdFunctionAdaptor_CallableTag<
            ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
        >,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392,
    ) -> Self {
        Self {
            callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_5ae7f(callable),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_call_Isolate_ptr_Isolate_ptr_ref_const_538_79d6e(self, args: *mut Isolate) -> bool {
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3392::call(
            self.callable_.op_deref(),
            args,
        )
    }
}

impl OnceAction_fn_StdFunctionAdaptor_OnceImpl_usize {
    #[inline]
    pub unsafe fn new_OnceImpl_usize(
        p1: OnceAction_fn_StdFunctionAdaptor_OnceImpl_usize_CallableTag,
        callable: ReturnAction_OnceImpl<i32, usize>,
    ) -> Self {
        Self { callable_: make_shared_OnceImpl_usize_OnceImpl_usize_0(callable), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn testing_call_const_538_b3a62(self) -> usize {
        ReturnAction_OnceImpl::<i32, usize>::internal_call_40fdb(self.callable_.op_deref())
    }
}

impl OnceAction_StdFunctionAdaptor<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293> {
    #[inline]
    pub unsafe fn testing_new_Lambda_CallableTag_Lambda_ref_516_a4697(
        p1: OnceAction_StdFunctionAdaptor_CallableTag<
            ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
        >,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293,
    ) -> Self {
        Self {
            callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_2294f(callable),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_call_Isolate_ptr_Local_Object_Isolate_ptr_ref_Local_Object_ref_const_538_83e5b(
        self,
        args: *mut Isolate,
        args_2: Local<Object>,
    ) -> Maybe<bool> {
        ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3293::call(
            self.callable_.op_deref(),
            args,
            args_2,
        )
    }
}

impl OnceAction_StdFunctionAdaptor<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343> {
    #[inline]
    pub unsafe fn testing_new_Lambda_CallableTag_Lambda_ref_516_c6c40(
        p1: OnceAction_StdFunctionAdaptor_CallableTag<
            ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
        >,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343,
    ) -> Self {
        Self {
            callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_48b18(callable),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_call_Isolate_ptr_Local_Object_Isolate_ptr_ref_Local_Object_ref_const_538_bf5f3(
        self,
        args: *mut Isolate,
        args_2: Local<Object>,
    ) -> Maybe<bool> {
        ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3343::call(
            self.callable_.op_deref(),
            args,
            args_2,
        )
    }
}

impl
    OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    >
{
    #[inline]
    pub unsafe fn testing_new_Lambda_CallableTag_Lambda_ref_516_5a4de(
        p1: OnceAction_StdFunctionAdaptor_CallableTag<
            ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
        >,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400,
    ) -> Self {
        Self {
            callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_8d3f0(callable),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_call_Isolate_ptr_Local_Object_Isolate_ptr_ref_Local_Object_ref_const_538_86b20(
        self,
        args: *mut Isolate,
        args_2: Local<Object>,
    ) -> Maybe<bool> {
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3400::call(
            self.callable_.op_deref(),
            args,
            args_2,
        )
    }
}

impl
    OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    >
{
    #[inline]
    pub unsafe fn testing_new_Lambda_CallableTag_Lambda_ref_516_79c5c(
        p1: OnceAction_StdFunctionAdaptor_CallableTag<
            ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
        >,
        callable: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439,
    ) -> Self {
        Self {
            callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_11a94(callable),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_call_Isolate_ptr_Local_Object_Isolate_ptr_ref_Local_Object_ref_const_538_a7a94(
        self,
        args: *mut Isolate,
        args_2: Local<Object>,
    ) -> Maybe<bool> {
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3439::call(
            self.callable_.op_deref(),
            args,
            args_2,
        )
    }
}

impl OnceAction_StdFunctionAdaptor<OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>> {
    #[inline]
    pub unsafe fn new_9bcb(
        p1: OnceAction_StdFunctionAdaptor_CallableTag<
            OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>,
        >,
        callable: OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>,
    ) -> Self {
        Self { callable_: make_shared_eb84(callable), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call_Isolate_ptr_8788(
        self,
        args: *mut *mut Isolate,
        args_2: *mut Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        OnceAction_IgnoreIncomingArguments::<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32>::call_Isolate_ptr_ref(
            self.callable_.op_deref(),
            args,
            args_2,
        )
    }
}

impl OnceAction_StdFunctionAdaptor<ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298> {
    #[inline]
    pub unsafe fn testing_new_Lambda_CallableTag_Lambda_ref_516_63dbd(
        p1: OnceAction_StdFunctionAdaptor_CallableTag<
            ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
        >,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298,
    ) -> Self {
        Self {
            callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_f6e3c(callable),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_call_Isolate_ptr_Isolate_ptr_ref_const_538_da2ce(self, args: *mut Isolate) -> Local<Object> {
        ValueSerializerTestWithHostObject_RoundTripSameObject_Test_TestBody_Lambda_3298::call(
            self.callable_.op_deref(),
            args,
        )
    }
}

impl OnceAction_StdFunctionAdaptor<ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349> {
    #[inline]
    pub unsafe fn testing_new_Lambda_CallableTag_Lambda_ref_516_a7a39(
        p1: OnceAction_StdFunctionAdaptor_CallableTag<
            ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
        >,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349,
    ) -> Self {
        Self {
            callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_a8166(callable),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_call_Isolate_ptr_Isolate_ptr_ref_const_538_a82b5(self, args: *mut Isolate) -> Local<Object> {
        ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3349::call(
            self.callable_.op_deref(),
            args,
        )
    }
}

impl
    OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    >
{
    #[inline]
    pub unsafe fn testing_new_Lambda_CallableTag_Lambda_ref_516_54c9f(
        p1: OnceAction_StdFunctionAdaptor_CallableTag<
            ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
        >,
        callable: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406,
    ) -> Self {
        Self {
            callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_9eec4(callable),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_call_Isolate_ptr_Isolate_ptr_ref_const_538_7cff6(self, args: *mut Isolate) -> Local<Object> {
        ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3406::call(
            self.callable_.op_deref(),
            args,
        )
    }
}

impl
    OnceAction_StdFunctionAdaptor<
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    >
{
    #[inline]
    pub unsafe fn testing_new_Lambda_CallableTag_Lambda_ref_516_d882b(
        p1: OnceAction_StdFunctionAdaptor_CallableTag<
            ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
        >,
        callable: *mut ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445,
    ) -> Self {
        Self {
            callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_8b61c(callable),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_call_Isolate_ptr_Isolate_ptr_ref_const_538_328b4(self, args: *mut Isolate) -> Local<Object> {
        ValueSerializerTestWithHostArrayBufferView_RoundTripUint8ArrayInput_Test_TestBody_Lambda_3445::call(
            self.callable_.op_deref(),
            args,
        )
    }
}

impl OnceAction_StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda> {
    #[inline]
    pub unsafe fn testing_new_Lambda_CallableTag_Lambda_ref_516_9c466(p1: OnceAction_StdFunctionAdaptor_CallableTag<ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda>, callable: *mut ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda) -> Self { Self { callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_a37f9(callable), _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn call_Isolate_ptr_u32(self, args: *mut Isolate, args_2: u32) -> MaybeLocal<SharedArrayBuffer> { ValueSerializerTestWithSharedArrayBufferClone_SharedArrayBufferCloneErrorCanInvokeApiConstructor_Test_TestBody_Lambda::call(self.callable_.op_deref(), args, args_2) }
}

impl OnceAction_StdFunctionAdaptor<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction> {
    #[inline]
    pub unsafe fn new_5c98(
        p1: OnceAction_StdFunctionAdaptor_CallableTag<OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction>,
        callable: OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction,
    ) -> Self {
        Self { callable_: make_shared_71e9(callable), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn call_Node_ptr(self, args: *mut *mut Node) -> Reduction {
        OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction::call(self.callable_.op_deref(), args)
    }
}

impl OnceAction_StdFunctionAdaptor<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda> {
    #[inline]
    pub unsafe fn testing_new_Lambda_CallableTag_Lambda_ref_516_8b5c4(
        p1: OnceAction_StdFunctionAdaptor_CallableTag<DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda>,
        callable: *mut DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda,
    ) -> Self {
        Self {
            callable_: __Cr_make_shared_Lambda_Lambda_0_Lambda_ref_684_f55b4(callable),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn testing_call_const_538_baaca(self) {
        DefaultPlatformTest_PumpMessageLoopNested_Test_TestBody_Lambda::call(self.callable_.op_deref());
    }
}

/// An adaptor that makes a callable that accepts zero arguments callable with
/// our mocked arguments.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnceAction_IgnoreIncomingArguments<Callable> {
    pub callable: Callable,
}

impl<T: Copy> rt::Destroy for OnceAction_IgnoreIncomingArguments<ReturnAction_OnceImpl<T, T>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction_IgnoreIncomingArguments<ReturnAction_OnceImpl<T, T>>) {
        OnceAction_IgnoreIncomingArguments::<ReturnAction_OnceImpl<T, T>>::dtor(this)
    }
}

impl<T: Copy> OnceAction_IgnoreIncomingArguments<ReturnAction_OnceImpl<T, T>> {
    #[inline]
    pub unsafe fn new(p1: Self) -> Self { Self { callable: ReturnAction_OnceImpl::<T, T>::new(p1.callable) } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReturnAction_OnceImpl::<T, T>::dtor(&raw mut (*this).callable); }
}

pub type OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction =
    OnceAction_IgnoreIncomingArguments<ReturnAction_OnceImpl<Reduction, Reduction>>;

impl OnceAction_IgnoreIncomingArguments<ReturnAction_Maybe_u32_OnceImpl_Maybe_u32> {
    #[inline]
    pub unsafe fn call_Isolate_ptr_ref(
        this: *mut Self,
        p1: *mut *mut Isolate,
        p2: *mut Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        ReturnAction_Maybe_u32_OnceImpl_Maybe_u32::internal_call_d8ead(&raw mut (*this).callable)
    }
}

impl OnceAction_fn_IgnoreIncomingArguments_OnceImpl_Reduction {
    #[inline]
    pub unsafe fn call(this: *mut Self, p1: *mut *mut Node) -> Reduction {
        ReturnAction_OnceImpl::<Reduction, Reduction>::internal_call_d8ead(&raw mut (*this).callable)
    }
}

/// When an unexpected function call is encountered, Google Mock will
/// let it return a default value if the user has specified one for its
/// return type, or if the return type has a built-in default value;
/// otherwise Google Mock won't know what value to return and will have
/// to abort the process.
///
/// The DefaultValue<T> class allows a user to specify the
/// default value for a type T that is both copyable and publicly
/// destructible (i.e. anything that can be used as a function return
/// type).  The usage is:
///
///   // Sets the default value for type T to be foo.
///   DefaultValue<T>::Set(foo);
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue<T> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<T>,
}

impl DefaultValue<Reduction> {
    /// Sets the default value for type T; requires T to be
    /// copy-constructable and have a public destructor.
    #[inline]
    pub unsafe fn Set(x: Reduction) {
        let p_1 = *DefaultValue_Reduction_producer_.p();
        if !p_1.is_null() {
            ((**(p_1 as *const *const DefaultValue_ValueProducer_vtable<Reduction>)).delete)(p_1);
        }
        *DefaultValue_Reduction_producer_.p() = rt::new_at(
            rt::operator_new(size_of::<DefaultValue_Reduction_FixedValueProducer>())
                as *mut DefaultValue_Reduction_FixedValueProducer,
            DefaultValue_Reduction_FixedValueProducer::new(x),
        ) as *mut DefaultValue_ValueProducer<Reduction>;
    }

    /// Unsets the default value for type T.
    #[inline]
    pub unsafe fn Clear() {
        let p_1 = *DefaultValue_Reduction_producer_.p();
        if !p_1.is_null() {
            ((**(p_1 as *const *const DefaultValue_ValueProducer_vtable<Reduction>)).delete)(p_1);
        }
        *DefaultValue_Reduction_producer_.p() = std::ptr::null_mut::<DefaultValue_ValueProducer<Reduction>>();
    }

    /// Returns true if and only if the user has set the default value for type T.
    #[inline]
    pub unsafe fn testing_IsSet_9b2d4() -> bool { !(*DefaultValue_Reduction_producer_.p()).is_null() }

    /// Returns true if T has a default return value set by the user or there
    /// exists a built-in default value.
    #[inline]
    pub unsafe fn testing_Exists_deaaa() -> bool {
        Self::testing_IsSet_9b2d4() || BuiltInDefaultValue::<Reduction>::Exists()
    }

    /// Returns the default value for type T if the user has set one;
    /// otherwise returns the built-in default value. Requires that Exists()
    /// is true, which ensures that the return value is well-defined.
    #[inline]
    pub unsafe fn testing_Get_0d64b() -> Reduction {
        if (*DefaultValue_Reduction_producer_.p()).is_null() {
            BuiltInDefaultValue::<Reduction>::internal_Get_37af0()
        } else {
            let this_1 = *DefaultValue_Reduction_producer_.p();
            DefaultValue_Reduction_FixedValueProducer::Produce(this_1 as *mut DefaultValue_Reduction_FixedValueProducer)
        }
    }
}

impl DefaultValue<bool> {
    #[inline]
    pub unsafe fn testing_IsSet_5f9c1() -> bool { !(*DefaultValue_bool_producer_.p()).is_null() }

    #[inline]
    pub unsafe fn testing_Exists_ee432() -> bool { Self::testing_IsSet_5f9c1() || BuiltInDefaultValue_bool::Exists() }

    #[inline]
    pub unsafe fn testing_Get_3f89e() -> bool {
        if (*DefaultValue_bool_producer_.p()).is_null() {
            BuiltInDefaultValue_bool::Get()
        } else {
            let this_1 = *DefaultValue_bool_producer_.p();
            ((**(this_1 as *const *const DefaultValue_ValueProducer_vtable<bool>)).Produce)(this_1)
        }
    }
}

impl DefaultValue<*const i8> {
    #[inline]
    pub unsafe fn testing_IsSet_f2a3e() -> bool { !(*DefaultValue_const_i8_ptr_producer_.p()).is_null() }

    #[inline]
    pub unsafe fn testing_Exists_f6f1c() -> bool {
        Self::testing_IsSet_f2a3e() || BuiltInDefaultValue_const_i8_ptr::Exists()
    }

    #[inline]
    pub unsafe fn testing_Get_fc099() -> *const i8 {
        if (*DefaultValue_const_i8_ptr_producer_.p()).is_null() {
            BuiltInDefaultValue_const_i8_ptr::Get()
        } else {
            let this_1 = *DefaultValue_const_i8_ptr_producer_.p();
            ((**(this_1 as *const *const DefaultValue_ValueProducer_vtable<*const i8>)).Produce)(this_1)
        }
    }
}

impl DefaultValue<__Cr_optional_15d95<i32>> {
    #[inline]
    pub unsafe fn testing_IsSet_ff504() -> bool { !(*DefaultValue_optional_EmbedderStackState_producer_.p()).is_null() }

    #[inline]
    pub unsafe fn testing_IsSet_51c6f() -> bool { !(*DefaultValue_optional_i32_producer_.p()).is_null() }

    #[inline]
    pub unsafe fn testing_Exists_2189a() -> bool {
        Self::testing_IsSet_ff504() || BuiltInDefaultValue::<__Cr_optional_15d95<i32>>::Exists()
    }

    #[inline]
    pub unsafe fn testing_Exists_f7ebe() -> bool {
        Self::testing_IsSet_51c6f() || BuiltInDefaultValue::<__Cr_optional_15d95<i32>>::Exists()
    }

    #[inline]
    pub unsafe fn testing_Get_3caa4() -> __Cr_optional_15d95<i32> {
        if (*DefaultValue_optional_EmbedderStackState_producer_.p()).is_null() {
            BuiltInDefaultValue::<__Cr_optional_15d95<i32>>::internal_Get_99813()
        } else {
            let this_1 = *DefaultValue_optional_EmbedderStackState_producer_.p();
            ((**(this_1 as *const *const DefaultValue_ValueProducer_vtable<__Cr_optional_15d95<i32>>)).Produce)(this_1)
        }
    }

    #[inline]
    pub unsafe fn testing_Get_86b70() -> __Cr_optional_15d95<i32> {
        if (*DefaultValue_optional_i32_producer_.p()).is_null() {
            BuiltInDefaultValue::<__Cr_optional_15d95<i32>>::internal_Get_99813()
        } else {
            let this_1 = *DefaultValue_optional_i32_producer_.p();
            ((**(this_1 as *const *const DefaultValue_ValueProducer_vtable<__Cr_optional_15d95<i32>>)).Produce)(this_1)
        }
    }
}

impl DefaultValue<usize> {
    #[inline]
    pub unsafe fn testing_IsSet_e7bbc() -> bool { !(*DefaultValue_usize_producer_.p()).is_null() }

    #[inline]
    pub unsafe fn testing_Exists_8fe5d() -> bool { Self::testing_IsSet_e7bbc() || BuiltInDefaultValue_usize::Exists() }

    #[inline]
    pub unsafe fn testing_Get_998dc() -> usize {
        if (*DefaultValue_usize_producer_.p()).is_null() {
            BuiltInDefaultValue_usize::Get()
        } else {
            let this_1 = *DefaultValue_usize_producer_.p();
            ((**(this_1 as *const *const DefaultValue_ValueProducer_vtable<usize>)).Produce)(this_1)
        }
    }
}

impl DefaultValue<Maybe<bool>> {
    #[inline]
    pub unsafe fn testing_IsSet_60ffb() -> bool { !(*DefaultValue_Maybe_bool_producer_.p()).is_null() }

    #[inline]
    pub unsafe fn testing_Exists_dc580() -> bool {
        Self::testing_IsSet_60ffb() || BuiltInDefaultValue::<Maybe<bool>>::Exists()
    }

    #[inline]
    pub unsafe fn testing_Get_2722a() -> Maybe<bool> {
        if (*DefaultValue_Maybe_bool_producer_.p()).is_null() {
            BuiltInDefaultValue::<Maybe<bool>>::internal_Get_ec36f()
        } else {
            let this_1 = *DefaultValue_Maybe_bool_producer_.p();
            ((**(this_1 as *const *const DefaultValue_ValueProducer_vtable<Maybe<bool>>)).Produce)(this_1)
        }
    }
}

impl DefaultValue<Maybe<u32>> {
    #[inline]
    pub unsafe fn testing_IsSet_69b1b() -> bool { !(*DefaultValue_Maybe_u32_producer_.p()).is_null() }

    #[inline]
    pub unsafe fn testing_Exists_44946() -> bool {
        Self::testing_IsSet_69b1b() || BuiltInDefaultValue::<Maybe<u32>>::Exists()
    }

    #[inline]
    pub unsafe fn testing_Get_d27b3() -> Maybe<u32> {
        if (*DefaultValue_Maybe_u32_producer_.p()).is_null() {
            BuiltInDefaultValue::<Maybe<u32>>::internal_Get_f5f3e()
        } else {
            let this_1 = *DefaultValue_Maybe_u32_producer_.p();
            ((**(this_1 as *const *const DefaultValue_ValueProducer_vtable<Maybe<u32>>)).Produce)(this_1)
        }
    }
}

impl DefaultValue<MaybeLocal<Object>> {
    #[inline]
    pub unsafe fn testing_IsSet_84569() -> bool { !(*DefaultValue_MaybeLocal_Object_producer_.p()).is_null() }

    #[inline]
    pub unsafe fn testing_Exists_71216() -> bool {
        Self::testing_IsSet_84569() || BuiltInDefaultValue::<MaybeLocal<Object>>::Exists()
    }

    #[inline]
    pub unsafe fn testing_Get_c87ea() -> MaybeLocal<Object> {
        if (*DefaultValue_MaybeLocal_Object_producer_.p()).is_null() {
            BuiltInDefaultValue::<MaybeLocal<Object>>::internal_Get_7de33()
        } else {
            let this_1 = *DefaultValue_MaybeLocal_Object_producer_.p();
            ((**(this_1 as *const *const DefaultValue_ValueProducer_vtable<MaybeLocal<Object>>)).Produce)(this_1)
        }
    }
}

impl DefaultValue<MaybeLocal<SharedArrayBuffer>> {
    #[inline]
    pub unsafe fn testing_IsSet_e8b23() -> bool {
        !(*DefaultValue_MaybeLocal_SharedArrayBuffer_producer_.p()).is_null()
    }

    #[inline]
    pub unsafe fn testing_Exists_79a80() -> bool {
        Self::testing_IsSet_e8b23() || BuiltInDefaultValue::<MaybeLocal<SharedArrayBuffer>>::Exists()
    }

    #[inline]
    pub unsafe fn testing_Get_02dfe() -> MaybeLocal<SharedArrayBuffer> {
        if (*DefaultValue_MaybeLocal_SharedArrayBuffer_producer_.p()).is_null() {
            BuiltInDefaultValue::<MaybeLocal<SharedArrayBuffer>>::internal_Get_7de33()
        } else {
            let this_1 = *DefaultValue_MaybeLocal_SharedArrayBuffer_producer_.p();
            ((**(this_1 as *const *const DefaultValue_ValueProducer_vtable<MaybeLocal<SharedArrayBuffer>>)).Produce)(
                this_1,
            )
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_ValueProducer_vtable<T> {
    pub destroy: unsafe fn(*mut DefaultValue_ValueProducer<T>),
    pub delete: unsafe fn(*mut DefaultValue_ValueProducer<T>),
    pub Produce: unsafe fn(*mut DefaultValue_ValueProducer<T>) -> T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_ValueProducer<T> {
    pub vptr: *const rt::Table,
    pub _of: std::marker::PhantomData<T>,
}

pub static DefaultValue_Reduction_ValueProducer_VTABLE: rt::Const<(
    rt::VTable<DefaultValue_ValueProducer_vtable<Reduction>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: DefaultValue_ValueProducer_vtable::<Reduction> {
        destroy: DefaultValue_ValueProducer::<Reduction>::dtor,
        delete: |p0| unsafe {
            DefaultValue_ValueProducer::<Reduction>::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        Produce: |p0| rt::pure_virtual(),
    },
},));

impl DefaultValue_ValueProducer<Reduction> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            vptr: &raw const DefaultValue_Reduction_ValueProducer_VTABLE.0.0.slots as *const rt::Table,
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_Reduction_FixedValueProducer {
    pub base: DefaultValue_ValueProducer<Reduction>,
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
        DefaultValue_ValueProducer::<Reduction>::dtor(this as *mut DefaultValue_ValueProducer<Reduction>);
    }

    #[inline]
    pub unsafe fn new(value: Reduction) -> Self {
        let mut this = Self { base: DefaultValue_ValueProducer::<Reduction>::new(), value_: value };
        this.base.vptr = &raw const DefaultValue_Reduction_FixedValueProducer_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Produce(this: *mut Self) -> Reduction { (*this).value_ }
}

/// This specialization allows DefaultValue<void>::Get() to
/// compile.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValue_void {
    pub _empty: u8,
}

impl DefaultValue_void {
    #[inline]
    pub unsafe fn Exists() -> bool { true }
}

pub static DefaultValue_bool_producer_: rt::Global<*mut DefaultValue_ValueProducer<bool>> =
    rt::Global::new(std::ptr::null_mut::<DefaultValue_ValueProducer<bool>>());

pub static DefaultValue_const_i8_ptr_producer_: rt::Global<*mut DefaultValue_ValueProducer<*const i8>> =
    rt::Global::new(std::ptr::null_mut::<DefaultValue_ValueProducer<*const i8>>());

pub static DefaultValue_optional_EmbedderStackState_producer_: rt::Global<
    *mut DefaultValue_ValueProducer<__Cr_optional_15d95<i32>>,
> = rt::Global::new(std::ptr::null_mut::<DefaultValue_ValueProducer<__Cr_optional_15d95<i32>>>());

pub static DefaultValue_optional_i32_producer_: rt::Global<*mut DefaultValue_ValueProducer<__Cr_optional_15d95<i32>>> =
    rt::Global::new(std::ptr::null_mut::<DefaultValue_ValueProducer<__Cr_optional_15d95<i32>>>());

pub static DefaultValue_usize_producer_: rt::Global<*mut DefaultValue_ValueProducer<usize>> =
    rt::Global::new(std::ptr::null_mut::<DefaultValue_ValueProducer<usize>>());

pub static DefaultValue_Maybe_bool_producer_: rt::Global<*mut DefaultValue_ValueProducer<Maybe<bool>>> =
    rt::Global::new(std::ptr::null_mut::<DefaultValue_ValueProducer<Maybe<bool>>>());

pub static DefaultValue_Maybe_u32_producer_: rt::Global<*mut DefaultValue_ValueProducer<Maybe<u32>>> =
    rt::Global::new(std::ptr::null_mut::<DefaultValue_ValueProducer<Maybe<u32>>>());

pub static DefaultValue_MaybeLocal_Object_producer_: rt::Global<*mut DefaultValue_ValueProducer<MaybeLocal<Object>>> =
    rt::Global::new(std::ptr::null_mut::<DefaultValue_ValueProducer<MaybeLocal<Object>>>());

pub static DefaultValue_MaybeLocal_SharedArrayBuffer_producer_: rt::Global<
    *mut DefaultValue_ValueProducer<MaybeLocal<SharedArrayBuffer>>,
> = rt::Global::new(std::ptr::null_mut::<DefaultValue_ValueProducer<MaybeLocal<SharedArrayBuffer>>>());

pub static DefaultValue_Reduction_producer_: rt::Global<*mut DefaultValue_ValueProducer<Reduction>> =
    rt::Global::new(std::ptr::null_mut::<DefaultValue_ValueProducer<Reduction>>());

/// An Action<R(Args...)> is a copyable and IMMUTABLE (except by assignment)
/// object that represents an action to be taken when a mock function of type
/// R(Args...) is called. The implementation of Action<T> is just a
/// std::shared_ptr to const ActionInterface<T>. Don't inherit from Action! You
/// can view an object implementing ActionInterface<F> as a concrete action
/// (including its current state), and an Action<F> object as a handle to it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Action<T> {
    /// fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: T,
}

impl rt::Destroy for Action<__Cr_function_8eaa9<*mut Isolate>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<__Cr_function_8eaa9<*mut Isolate>>) {
        Action::<__Cr_function_8eaa9<*mut Isolate>>::testing_dtor_45d1f(this)
    }
}

impl Action<__Cr_function_8eaa9<*mut Isolate>> {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_5c27f(p1: *const Self) -> Self {
        Self { fun_: <__Cr_function_8eaa9<*mut Isolate>>::__Cr_new_function_fn_ref_f3125(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_5e27f(p1: *mut Self) -> Self {
        Self { fun_: <__Cr_function_8eaa9<*mut Isolate>>::__Cr_new_function_fn_ref_b38e9(&raw mut (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_op_assign_Action_fn_ref_eed40(this: *mut Self, p1: *const Self) -> *mut Self {
        <__Cr_function_8eaa9<*mut Isolate>>::__Cr_op_assign_function_fn_ref_59cd3(
            &raw mut (*this).fun_,
            &raw const (*p1).fun_,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_45d1f(this: *mut Self) {
        <__Cr_function_8eaa9<*mut Isolate>>::__Cr_dtor_da1a2(&raw mut (*this).fun_);
    }

    /// Constructs a null Action.  Needed for storing Action objects in
    /// STL containers.
    #[inline]
    pub unsafe fn testing_new_41598() -> Self { Self { fun_: <__Cr_function_8eaa9<*mut Isolate>>::__Cr_new_59c78() } }

    /// Construct an Action from a specified callable.
    /// This cannot take std::function directly, because then Action would not be
    /// directly constructible from lambda (it would require two conversions).
    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_78677(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_ctor_Lambda_3054,
    ) {
        (*this).fun_ = <__Cr_function_8eaa9<*mut Isolate>>::__Cr_new_59c78();
        // NOLINT
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_81ee8(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_ActionAdaptor_void_ActionAdaptor_ref_769_c2fbc(
        this: *mut Self,
        fun: *mut TypedExpectation_ActionAdaptor<__Cr_function_8eaa9<*mut Isolate>>,
    ) {
        (*this).fun_ = <__Cr_function_8eaa9<*mut Isolate>>::__Cr_new_59c78();
        // NOLINT
        Self::testing_Init_ActionAdaptor_ActionAdaptor_ref_true_type_823_68f83(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_81ee8(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_ctor_Lambda_3054,
        p2: integral_constant<bool>,
    ) {
        <__Cr_function_8eaa9<*mut Isolate>>::__Cr_op_assign_Lambda_void_Lambda_ref_675_02de3(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_ActionAdaptor_ActionAdaptor_ref_true_type_823_68f83(
        this: *mut Self,
        g: *mut TypedExpectation_ActionAdaptor<__Cr_function_8eaa9<*mut Isolate>>,
        p2: integral_constant<bool>,
    ) {
        <__Cr_function_8eaa9<*mut Isolate>>::__Cr_op_assign_ActionAdaptor_void_ActionAdaptor_ref_675_31f3e(
            &raw mut (*this).fun_,
            g,
        );
    }
}

impl rt::Destroy for Action<__Cr_function_fn_0dc22> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<__Cr_function_fn_0dc22>) {
        Action::<__Cr_function_fn_0dc22>::testing_dtor_95dd8(this)
    }
}

impl Action<__Cr_function_fn_0dc22> {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_473df(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_0dc22::__Cr_new_function_fn_ref_b39c4(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_dtor_95dd8(this: *mut Self) {
        __Cr_function_fn_0dc22::__Cr_dtor_427d2(&raw mut (*this).fun_);
    }

    /// Performs the action.  Note that this method is const even though
    /// the corresponding method in ActionInterface is not.  The reason
    /// is that a const Action<F> means that it cannot be re-bound to
    /// another concrete action, not that the concrete action it binds to
    /// cannot change state.  (Think of the difference between a const
    /// pointer and a pointer to const.)
    #[inline]
    pub unsafe fn Perform_tuple_FunctionRef_fn(this: *const Self, mut args: tuple_FunctionRef_fn) -> bool {
        if Self::testing_IsDoDefault_const_5e369(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_e862(&raw const (*this).fun_, &raw mut args)
    }
}

impl rt::Destroy for Action<__Cr_function_7c2b3<*const i8>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<__Cr_function_7c2b3<*const i8>>) {
        Action::<__Cr_function_7c2b3<*const i8>>::testing_dtor_42f62(this)
    }
}

impl Action<__Cr_function_7c2b3<*const i8>> {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_3067e(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_7c2b3::<*const i8>::__Cr_new_function_fn_ref_c1885(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_dtor_42f62(this: *mut Self) {
        __Cr_function_7c2b3::<*const i8>::__Cr_dtor_b4ab7(&raw mut (*this).fun_);
    }
}

pub type testing_Action_fn_ac04e = Action<__Cr_function_7c2b3<__Cr_optional_15d95<i32>>>;

impl rt::Destroy for testing_Action_fn_ac04e {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_ac04e) { testing_Action_fn_ac04e::testing_dtor_3f5d9(this) }
}

impl testing_Action_fn_ac04e {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_5694e(p1: *const Self) -> Self {
        Self {
            fun_: __Cr_function_7c2b3::<__Cr_optional_15d95<i32>>::__Cr_new_function_fn_ref_acb29(
                &raw const (*p1).fun_,
            ),
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_3f5d9(this: *mut Self) {
        __Cr_function_7c2b3::<__Cr_optional_15d95<i32>>::__Cr_dtor_b78be(&raw mut (*this).fun_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct testing_Action_fn_1387d {
    /// fun_ is an empty function if and only if this is the DoDefault() action.
    pub fun_: __Cr_function_7c2b3<__Cr_optional_15d95<i32>>,
}

impl rt::Destroy for testing_Action_fn_1387d {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_1387d) { testing_Action_fn_1387d::dtor(this) }
}

impl testing_Action_fn_1387d {
    #[inline]
    pub unsafe fn new(p1: *const Self) -> Self {
        Self {
            fun_: __Cr_function_7c2b3::<__Cr_optional_15d95<i32>>::__Cr_new_function_fn_ref_aa356(
                &raw const (*p1).fun_,
            ),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_function_7c2b3::<__Cr_optional_15d95<i32>>::__Cr_dtor_b5689(&raw mut (*this).fun_);
    }

    /// Returns true if and only if this is the DoDefault() action.
    #[inline]
    pub unsafe fn IsDoDefault(this: *const Self) -> bool {
        __Cr_op_eq_function_fn_ref_mutrtcvoid_734_67df7::<__Cr_optional_15d95<i32>>(
            &raw const (*this).fun_,
            std::ptr::null_mut::<rt::c_void>(),
        )
    }

    #[inline]
    pub unsafe fn Perform(this: *const Self, args: __Cr_tuple_ae173) -> __Cr_optional_15d95<i32> {
        if Self::IsDoDefault(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_tuple_ref::<__Cr_optional_15d95<i32>>(&raw const (*this).fun_, args)
    }
}

impl rt::Destroy for Action<__Cr_function_7c2b3<usize>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<__Cr_function_7c2b3<usize>>) {
        Action::<__Cr_function_7c2b3<usize>>::testing_dtor_83bee(this)
    }
}

impl Action<__Cr_function_7c2b3<usize>> {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_e7b2e(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_7c2b3::<usize>::__Cr_new_function_fn_ref_67fe9(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_e6320(p1: *mut Self) -> Self {
        Self { fun_: __Cr_function_7c2b3::<usize>::__Cr_new_function_fn_ref_4834f(&raw mut (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_op_assign_Action_fn_ref_0fdcf(this: *mut Self, p1: *const Self) -> *mut Self {
        __Cr_function_7c2b3::<usize>::__Cr_op_assign_function_fn_ref_128d3(
            &raw mut (*this).fun_,
            &raw const (*p1).fun_,
        );
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_83bee(this: *mut Self) {
        __Cr_function_7c2b3::<usize>::__Cr_dtor_e8b6e(&raw mut (*this).fun_);
    }

    #[inline]
    pub unsafe fn testing_new_c90a2() -> Self { Self { fun_: __Cr_function_7c2b3::<usize>::__Cr_new_61a81() } }

    #[inline]
    pub unsafe fn ctor_Impl_usize_void(this: *mut Self, fun: ReturnAction_Impl<i32, usize>) {
        (*this).fun_ = __Cr_function_7c2b3::<usize>::__Cr_new_61a81();
        // NOLINT
        Self::Init_Impl_usize(this, fun, integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData });
    }

    #[inline]
    pub unsafe fn testing_ctor_ActionAdaptor_void_ActionAdaptor_ref_769_1f8ff(
        this: *mut Self,
        fun: *mut TypedExpectation_ActionAdaptor<__Cr_function_7c2b3<usize>>,
    ) {
        (*this).fun_ = __Cr_function_7c2b3::<usize>::__Cr_new_61a81();
        // NOLINT
        Self::testing_Init_ActionAdaptor_ActionAdaptor_ref_true_type_823_feaa4(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn Init_Impl_usize(this: *mut Self, g: ReturnAction_Impl<i32, usize>, p2: integral_constant<bool>) {
        __Cr_function_7c2b3::<usize>::op_assign_Impl_usize_void(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_ActionAdaptor_ActionAdaptor_ref_true_type_823_feaa4(
        this: *mut Self,
        g: *mut TypedExpectation_ActionAdaptor<__Cr_function_7c2b3<usize>>,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_7c2b3::<usize>::op_assign_ActionAdaptor_void(&raw mut (*this).fun_, g);
    }
}

impl rt::Destroy for Action<__Cr_function_fn_ccfbc> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<__Cr_function_fn_ccfbc>) {
        Action::<__Cr_function_fn_ccfbc>::testing_dtor_e9d4e(this)
    }
}

impl Action<__Cr_function_fn_ccfbc> {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_b3b04(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_ccfbc::__Cr_new_function_fn_ref_911a6(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_6b0d5(p1: *mut Self) -> Self {
        Self { fun_: __Cr_function_fn_ccfbc::__Cr_new_function_fn_ref_aff56(&raw mut (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_op_assign_Action_fn_ref_9fc67(this: *mut Self, p1: *const Self) -> *mut Self {
        __Cr_function_fn_ccfbc::__Cr_op_assign_function_fn_ref_eddd0(&raw mut (*this).fun_, &raw const (*p1).fun_);
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_e9d4e(this: *mut Self) {
        __Cr_function_fn_ccfbc::__Cr_dtor_a28e1(&raw mut (*this).fun_);
    }

    #[inline]
    pub unsafe fn testing_new_2e823() -> Self { Self { fun_: __Cr_function_fn_ccfbc::__Cr_new_c3d2f() } }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_8cd59(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_ctor_Lambda_3059,
    ) {
        (*this).fun_ = __Cr_function_fn_ccfbc::__Cr_new_c3d2f();
        // NOLINT
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_5d11b(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_a68dc(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripUint32_Test_TestBody_Lambda_3140,
    ) {
        (*this).fun_ = __Cr_function_fn_ccfbc::__Cr_new_c3d2f();
        // NOLINT
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_f7810(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_8a586(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripUint64_Test_TestBody_Lambda_3174,
    ) {
        (*this).fun_ = __Cr_function_fn_ccfbc::__Cr_new_c3d2f();
        // NOLINT
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_8b898(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_242a8(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripDouble_Test_TestBody_Lambda_3218,
    ) {
        (*this).fun_ = __Cr_function_fn_ccfbc::__Cr_new_c3d2f();
        // NOLINT
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_55aa6(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_f6061(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripRawBytes_Test_TestBody_Lambda_3263,
    ) {
        (*this).fun_ = __Cr_function_fn_ccfbc::__Cr_new_c3d2f();
        // NOLINT
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_27d35(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_c2f67(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3337,
    ) {
        (*this).fun_ = __Cr_function_fn_ccfbc::__Cr_new_c3d2f();
        // NOLINT
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_4db35(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_468a1(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3369,
    ) {
        (*this).fun_ = __Cr_function_fn_ccfbc::__Cr_new_c3d2f();
        // NOLINT
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_a903e(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_84235(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3394,
    ) {
        (*this).fun_ = __Cr_function_fn_ccfbc::__Cr_new_c3d2f();
        // NOLINT
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_31aa1(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_2986d(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithLimitedMemory_FailIfNoMemoryInWriteHostObject_Test_TestBody_Lambda,
    ) {
        (*this).fun_ = __Cr_function_fn_ccfbc::__Cr_new_c3d2f();
        // NOLINT
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_4d8bc(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_ActionAdaptor_void_ActionAdaptor_ref_769_ee01e(
        this: *mut Self,
        fun: *mut TypedExpectation_ActionAdaptor<__Cr_function_fn_ccfbc>,
    ) {
        (*this).fun_ = __Cr_function_fn_ccfbc::__Cr_new_c3d2f();
        // NOLINT
        Self::testing_Init_ActionAdaptor_ActionAdaptor_ref_true_type_823_59c60(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn Perform_tuple_Isolate_ptr_Local_Object(
        this: *const Self,
        mut args: tuple_Isolate_ptr_Local_Object,
    ) -> Maybe<bool> {
        if Self::testing_IsDoDefault_const_0754d(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_5f65(&raw const (*this).fun_, &raw mut args)
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_5d11b(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_ctor_Lambda_3059,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_fn_ccfbc::__Cr_op_assign_Lambda_void_Lambda_ref_675_ff0b0(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_f7810(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripUint32_Test_TestBody_Lambda_3140,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_fn_ccfbc::__Cr_op_assign_Lambda_void_Lambda_ref_675_58e9c(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_8b898(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripUint64_Test_TestBody_Lambda_3174,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_fn_ccfbc::__Cr_op_assign_Lambda_void_Lambda_ref_675_115c1(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_55aa6(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripDouble_Test_TestBody_Lambda_3218,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_fn_ccfbc::__Cr_op_assign_Lambda_void_Lambda_ref_675_20878(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_27d35(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripRawBytes_Test_TestBody_Lambda_3263,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_fn_ccfbc::__Cr_op_assign_Lambda_void_Lambda_ref_675_717d8(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_4db35(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripHostJSObject_Test_TestBody_Lambda_3337,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_fn_ccfbc::__Cr_op_assign_Lambda_void_Lambda_ref_675_485de(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_a903e(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripJSErrorObject_Test_TestBody_Lambda_3369,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_fn_ccfbc::__Cr_op_assign_Lambda_void_Lambda_ref_675_e6d4f(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_31aa1(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripHostJSErrorObject_Test_TestBody_Lambda_3394,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_fn_ccfbc::__Cr_op_assign_Lambda_void_Lambda_ref_675_a045d(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_4d8bc(
        this: *mut Self,
        g: *mut ValueSerializerTestWithLimitedMemory_FailIfNoMemoryInWriteHostObject_Test_TestBody_Lambda,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_fn_ccfbc::__Cr_op_assign_Lambda_void_Lambda_ref_675_f0cff(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_ActionAdaptor_ActionAdaptor_ref_true_type_823_59c60(
        this: *mut Self,
        g: *mut TypedExpectation_ActionAdaptor<__Cr_function_fn_ccfbc>,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_fn_ccfbc::__Cr_op_assign_ActionAdaptor_void_ActionAdaptor_ref_675_32b7d(&raw mut (*this).fun_, g);
    }
}

impl rt::Destroy for Action<__Cr_function_fn_1027a> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<__Cr_function_fn_1027a>) {
        Action::<__Cr_function_fn_1027a>::testing_dtor_0e0f5(this)
    }
}

impl Action<__Cr_function_fn_1027a> {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_636bf(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_1027a::__Cr_new_function_fn_ref_692fc(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_fe19a(p1: *mut Self) -> Self {
        Self { fun_: __Cr_function_fn_1027a::__Cr_new_function_fn_ref_74b3b(&raw mut (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_op_assign_Action_fn_ref_7b09f(this: *mut Self, p1: *const Self) -> *mut Self {
        __Cr_function_fn_1027a::__Cr_op_assign_function_fn_ref_7df24(&raw mut (*this).fun_, &raw const (*p1).fun_);
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_0e0f5(this: *mut Self) {
        __Cr_function_fn_1027a::__Cr_dtor_31745(&raw mut (*this).fun_);
    }

    #[inline]
    pub unsafe fn testing_new_a3e41() -> Self { Self { fun_: __Cr_function_fn_1027a::__Cr_new_75182() } }

    #[inline]
    pub unsafe fn ctor_Impl_Maybe_u32_void(this: *mut Self, fun: ReturnAction_Maybe_u32_Impl_Maybe_u32) {
        (*this).fun_ = __Cr_function_fn_1027a::__Cr_new_75182();
        // NOLINT
        Self::Init_Impl_Maybe_u32(this, fun, integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData });
    }

    #[inline]
    pub unsafe fn testing_ctor_ActionAdaptor_void_ActionAdaptor_ref_769_feb3e(
        this: *mut Self,
        fun: *mut TypedExpectation_ActionAdaptor<__Cr_function_fn_1027a>,
    ) {
        (*this).fun_ = __Cr_function_fn_1027a::__Cr_new_75182();
        // NOLINT
        Self::testing_Init_ActionAdaptor_ActionAdaptor_ref_true_type_823_11d4f(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn Perform_tuple_Isolate_ptr_8b82(this: *const Self, mut args: tuple_Isolate_ptr_8b82) -> Maybe<u32> {
        if Self::testing_IsDoDefault_const_0754d(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_5b86(&raw const (*this).fun_, &raw mut args)
    }

    #[inline]
    pub unsafe fn testing_Init_ActionAdaptor_ActionAdaptor_ref_true_type_823_11d4f(
        this: *mut Self,
        g: *mut TypedExpectation_ActionAdaptor<__Cr_function_fn_1027a>,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_fn_1027a::__Cr_op_assign_ActionAdaptor_void_ActionAdaptor_ref_675_31a8d(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn Init_Impl_Maybe_u32(
        this: *mut Self,
        g: ReturnAction_Maybe_u32_Impl_Maybe_u32,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_fn_1027a::op_assign_IgnoreArgs_Impl_Maybe_u32_void(
            &raw mut (*this).fun_,
            rt::scoped(Action_IgnoreArgs::<ReturnAction_Maybe_u32_Impl_Maybe_u32> {
                function_impl: ReturnAction_Maybe_u32_Impl_Maybe_u32::internal_new_T_a5c11(g),
            })
            .0,
        );
    }
}

impl rt::Destroy for Action<__Cr_function_fn_96194> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<__Cr_function_fn_96194>) {
        Action::<__Cr_function_fn_96194>::testing_dtor_770f1(this)
    }
}

impl Action<__Cr_function_fn_96194> {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_7520d(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_96194::__Cr_new_function_fn_ref_9317d(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_24a60(p1: *mut Self) -> Self {
        Self { fun_: __Cr_function_fn_96194::__Cr_new_function_fn_ref_a5b58(&raw mut (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_op_assign_Action_fn_ref_ec5c7(this: *mut Self, p1: *const Self) -> *mut Self {
        __Cr_function_fn_96194::__Cr_op_assign_function_fn_ref_39710(&raw mut (*this).fun_, &raw const (*p1).fun_);
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_770f1(this: *mut Self) {
        __Cr_function_fn_96194::__Cr_dtor_233c5(&raw mut (*this).fun_);
    }

    #[inline]
    pub unsafe fn testing_new_1f1f6() -> Self { Self { fun_: __Cr_function_fn_96194::__Cr_new_e7d67() } }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_c09b5(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripUint32_Test_TestBody_Lambda_3151,
    ) {
        (*this).fun_ = __Cr_function_fn_96194::__Cr_new_e7d67();
        // NOLINT
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_37be9(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_71cc2(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripUint64_Test_TestBody_Lambda_3189,
    ) {
        (*this).fun_ = __Cr_function_fn_96194::__Cr_new_e7d67();
        // NOLINT
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_c5eea(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_a4d94(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripDouble_Test_TestBody_Lambda_3229,
    ) {
        (*this).fun_ = __Cr_function_fn_96194::__Cr_new_e7d67();
        // NOLINT
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_1721d(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_9fb40(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_RoundTripRawBytes_Test_TestBody_Lambda_3269,
    ) {
        (*this).fun_ = __Cr_function_fn_96194::__Cr_new_e7d67();
        // NOLINT
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_a014a(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_Lambda_void_Lambda_ref_769_0faa4(
        this: *mut Self,
        fun: *mut ValueSerializerTestWithHostObject_DecodeSimpleHostObject_Test_TestBody_Lambda_3311,
    ) {
        (*this).fun_ = __Cr_function_fn_96194::__Cr_new_e7d67();
        // NOLINT
        Self::testing_Init_Lambda_Lambda_ref_true_type_823_9c189(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn testing_ctor_ActionAdaptor_void_ActionAdaptor_ref_769_3eaa4(
        this: *mut Self,
        fun: *mut TypedExpectation_ActionAdaptor<__Cr_function_fn_96194>,
    ) {
        (*this).fun_ = __Cr_function_fn_96194::__Cr_new_e7d67();
        // NOLINT
        Self::testing_Init_ActionAdaptor_ActionAdaptor_ref_true_type_823_c8959(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_37be9(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripUint32_Test_TestBody_Lambda_3151,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_fn_96194::__Cr_op_assign_Lambda_void_Lambda_ref_675_8c055(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_c5eea(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripUint64_Test_TestBody_Lambda_3189,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_fn_96194::__Cr_op_assign_Lambda_void_Lambda_ref_675_04cc0(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_1721d(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripDouble_Test_TestBody_Lambda_3229,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_fn_96194::__Cr_op_assign_Lambda_void_Lambda_ref_675_a72af(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_a014a(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_RoundTripRawBytes_Test_TestBody_Lambda_3269,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_fn_96194::__Cr_op_assign_Lambda_void_Lambda_ref_675_be68f(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_Lambda_Lambda_ref_true_type_823_9c189(
        this: *mut Self,
        g: *mut ValueSerializerTestWithHostObject_DecodeSimpleHostObject_Test_TestBody_Lambda_3311,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_fn_96194::__Cr_op_assign_Lambda_void_Lambda_ref_675_6bb27(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn testing_Init_ActionAdaptor_ActionAdaptor_ref_true_type_823_c8959(
        this: *mut Self,
        g: *mut TypedExpectation_ActionAdaptor<__Cr_function_fn_96194>,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_fn_96194::__Cr_op_assign_ActionAdaptor_void_ActionAdaptor_ref_675_7ed79(&raw mut (*this).fun_, g);
    }
}

impl rt::Destroy for Action<__Cr_function_fn_3eedd> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<__Cr_function_fn_3eedd>) {
        Action::<__Cr_function_fn_3eedd>::testing_dtor_aab37(this)
    }
}

impl Action<__Cr_function_fn_3eedd> {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_9811c(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_3eedd::__Cr_new_function_fn_ref_1ef0a(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_4a56b(p1: *mut Self) -> Self {
        Self { fun_: __Cr_function_fn_3eedd::__Cr_new_function_fn_ref_ef154(&raw mut (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_op_assign_Action_fn_ref_7c63c(this: *mut Self, p1: *const Self) -> *mut Self {
        __Cr_function_fn_3eedd::__Cr_op_assign_function_fn_ref_ad3f8(&raw mut (*this).fun_, &raw const (*p1).fun_);
        this
    }

    #[inline]
    pub unsafe fn testing_dtor_aab37(this: *mut Self) {
        __Cr_function_fn_3eedd::__Cr_dtor_6d9aa(&raw mut (*this).fun_);
    }

    #[inline]
    pub unsafe fn testing_new_141b0() -> Self { Self { fun_: __Cr_function_fn_3eedd::__Cr_new_a493a() } }

    #[inline]
    pub unsafe fn ctor_a9e5(
        this: *mut Self,
        fun: ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer,
    ) {
        (*this).fun_ = __Cr_function_fn_3eedd::__Cr_new_a493a();
        // NOLINT
        Self::Init_a94f(this, fun, integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData });
    }

    #[inline]
    pub unsafe fn testing_ctor_ActionAdaptor_void_ActionAdaptor_ref_769_a22fd(
        this: *mut Self,
        fun: *mut TypedExpectation_ActionAdaptor<__Cr_function_fn_3eedd>,
    ) {
        (*this).fun_ = __Cr_function_fn_3eedd::__Cr_new_a493a();
        // NOLINT
        Self::testing_Init_ActionAdaptor_ActionAdaptor_ref_true_type_823_91372(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn Perform_tuple_Isolate_ptr_u32(
        this: *const Self,
        mut args: tuple_Isolate_ptr_u32,
    ) -> MaybeLocal<SharedArrayBuffer> {
        if Self::testing_IsDoDefault_const_0754d(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_0c6c(&raw const (*this).fun_, &raw mut args)
    }

    #[inline]
    pub unsafe fn testing_Init_ActionAdaptor_ActionAdaptor_ref_true_type_823_91372(
        this: *mut Self,
        g: *mut TypedExpectation_ActionAdaptor<__Cr_function_fn_3eedd>,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_fn_3eedd::__Cr_op_assign_ActionAdaptor_void_ActionAdaptor_ref_675_31162(&raw mut (*this).fun_, g);
    }

    #[inline]
    pub unsafe fn Init_a94f(
        this: *mut Self,
        g: ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_fn_3eedd::op_assign_3fa6(
            &raw mut (*this).fun_,
            rt::scoped(Action_IgnoreArgs::<ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer> {
                function_impl:
                    ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer::internal_new_T_a5c11(g),
            })
            .0,
        );
    }
}

pub type testing_Action_fn_800e0 = Action<__Cr_function_8eaa9<*mut Node, Reduction>>;

impl rt::Destroy for testing_Action_fn_800e0 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_800e0) { testing_Action_fn_800e0::testing_dtor_9ebbe(this) }
}

impl testing_Action_fn_800e0 {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_3c18b(p1: *const Self) -> Self {
        Self {
            fun_: __Cr_function_8eaa9::<*mut Node, Reduction>::__Cr_new_function_fn_ref_b5b1e(&raw const (*p1).fun_),
        }
    }

    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_dc0a6(p1: *mut Self) -> Self {
        Self { fun_: __Cr_function_8eaa9::<*mut Node, Reduction>::__Cr_new_function_fn_ref_1be45(&raw mut (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_dtor_9ebbe(this: *mut Self) {
        __Cr_function_8eaa9::<*mut Node, Reduction>::__Cr_dtor_ca4eb(&raw mut (*this).fun_);
    }

    #[inline]
    pub unsafe fn testing_new_9a293() -> Self {
        Self { fun_: __Cr_function_8eaa9::<*mut Node, Reduction>::__Cr_new_4b403() }
    }

    #[inline]
    pub unsafe fn testing_ctor_ActionAdaptor_void_ActionAdaptor_ref_769_b0e1e(
        this: *mut Self,
        fun: *mut TypedExpectation_fn_ActionAdaptor,
    ) {
        (*this).fun_ = __Cr_function_8eaa9::<*mut Node, Reduction>::__Cr_new_4b403();
        // NOLINT
        Self::testing_Init_ActionAdaptor_ActionAdaptor_ref_true_type_823_a422a(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn testing_Init_ActionAdaptor_ActionAdaptor_ref_true_type_823_a422a(
        this: *mut Self,
        g: *mut TypedExpectation_fn_ActionAdaptor,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_8eaa9::<*mut Node, Reduction>::__Cr_op_assign_ActionAdaptor_void_ActionAdaptor_ref_675_02d06(
            &raw mut (*this).fun_,
            g,
        );
    }
}

impl rt::Destroy for Action<__Cr_function_fn_d0930> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<__Cr_function_fn_d0930>) {
        Action::<__Cr_function_fn_d0930>::testing_dtor_82107(this)
    }
}

impl Action<__Cr_function_fn_d0930> {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_ffa87(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_d0930::__Cr_new_function_fn_ref_31904(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_8d8dc(p1: *mut Self) -> Self {
        Self { fun_: __Cr_function_fn_d0930::__Cr_new_function_fn_ref_12d81(&raw mut (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_dtor_82107(this: *mut Self) { __Cr_function_fn_d0930::dtor(&raw mut (*this).fun_); }

    #[inline]
    pub unsafe fn testing_new_24018() -> Self { Self { fun_: __Cr_function_fn_d0930::new() } }

    #[inline]
    pub unsafe fn testing_ctor_ActionAdaptor_void_ActionAdaptor_ref_769_9fed2(
        this: *mut Self,
        fun: *mut TypedExpectation_ActionAdaptor<__Cr_function_fn_d0930>,
    ) {
        (*this).fun_ = __Cr_function_fn_d0930::new();
        // NOLINT
        Self::testing_Init_ActionAdaptor_ActionAdaptor_ref_true_type_823_4fb0e(
            this,
            fun,
            integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData },
        );
    }

    #[inline]
    pub unsafe fn testing_IsDoDefault_const_ad179(this: *const Self) -> bool {
        op_eq_void(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn testing_Perform_tuple_const_579f5(this: *const Self, args: __Cr_tuple_ae173) {
        if Self::testing_IsDoDefault_const_ad179(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_tuple(&raw const (*this).fun_, args);
    }

    #[inline]
    pub unsafe fn testing_Init_ActionAdaptor_ActionAdaptor_ref_true_type_823_4fb0e(
        this: *mut Self,
        g: *mut TypedExpectation_ActionAdaptor<__Cr_function_fn_d0930>,
        p2: integral_constant<bool>,
    ) {
        __Cr_function_fn_d0930::op_assign_ActionAdaptor_void(&raw mut (*this).fun_, g);
    }
}

pub type testing_Action_fn_724bb = Action<__Cr_function_703b7<*const __policy_storage, i32>>;

impl rt::Destroy for testing_Action_fn_724bb {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_724bb) { testing_Action_fn_724bb::testing_dtor_49645(this) }
}

impl testing_Action_fn_724bb {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_baabb(p1: *const Self) -> Self {
        Self {
            fun_: __Cr_function_703b7::<*const __policy_storage, i32>::__Cr_new_function_fn_ref_170ba(
                &raw const (*p1).fun_,
            ),
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_49645(this: *mut Self) {
        __Cr_function_703b7::<*const __policy_storage, i32>::__Cr_dtor_b91fd(&raw mut (*this).fun_);
    }
}

pub type testing_Action_fn_dd7b1 = Action<__Cr_function_703b7<*const __policy_storage, *mut GCConfig>>;

impl rt::Destroy for testing_Action_fn_dd7b1 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_dd7b1) { testing_Action_fn_dd7b1::testing_dtor_721ce(this) }
}

impl testing_Action_fn_dd7b1 {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_72256(p1: *const Self) -> Self {
        Self {
            fun_: __Cr_function_703b7::<*const __policy_storage, *mut GCConfig>::__Cr_new_function_fn_ref_f14c6(
                &raw const (*p1).fun_,
            ),
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_721ce(this: *mut Self) {
        __Cr_function_703b7::<*const __policy_storage, *mut GCConfig>::__Cr_dtor_a14cd(&raw mut (*this).fun_);
    }

    #[inline]
    pub unsafe fn testing_new_27252() -> Self {
        Self { fun_: __Cr_function_703b7::<*const __policy_storage, *mut GCConfig>::__Cr_new_dffba() }
    }

    #[inline]
    pub unsafe fn Perform_tuple_GCConfig(this: *const Self, mut args: __Cr_tuple_39ed7<GCConfig>) {
        if Self::testing_IsDoDefault_const_7db75(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_tuple_GCConfig(&raw const (*this).fun_, &raw mut args);
    }
}

pub type testing_Action_fn_c55fc = Action<__Cr_function_703b7<*const __policy_storage, f64>>;

impl rt::Destroy for testing_Action_fn_c55fc {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_c55fc) { testing_Action_fn_c55fc::testing_dtor_8cacc(this) }
}

impl testing_Action_fn_c55fc {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_eccc2(p1: *const Self) -> Self {
        Self {
            fun_: __Cr_function_703b7::<*const __policy_storage, f64>::__Cr_new_function_fn_ref_10a8c(
                &raw const (*p1).fun_,
            ),
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_8cacc(this: *mut Self) {
        __Cr_function_703b7::<*const __policy_storage, f64>::__Cr_dtor_5b2b6(&raw mut (*this).fun_);
    }

    #[inline]
    pub unsafe fn testing_new_44395() -> Self {
        Self { fun_: __Cr_function_703b7::<*const __policy_storage, f64>::__Cr_new_76995() }
    }
}

impl rt::Destroy for Action<__Cr_function_fn_d6036> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<__Cr_function_fn_d6036>) {
        Action::<__Cr_function_fn_d6036>::testing_dtor_bab4b(this)
    }
}

impl Action<__Cr_function_fn_d6036> {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_917af(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_d6036::__Cr_new_function_fn_ref_34cf6(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_dtor_bab4b(this: *mut Self) {
        __Cr_function_fn_d6036::__Cr_dtor_5c6a1(&raw mut (*this).fun_);
    }

    #[inline]
    pub unsafe fn Perform_tuple_122e(this: *const Self, mut args: tuple_122e) {
        let _args = rt::guard(&raw mut args);
        if Self::testing_IsDoDefault_const_e3491(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_8581(&raw const (*this).fun_, &raw mut args);
    }
}

impl rt::Destroy for Action<__Cr_function_fn_83133> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<__Cr_function_fn_83133>) {
        Action::<__Cr_function_fn_83133>::testing_dtor_b4b24(this)
    }
}

impl Action<__Cr_function_fn_83133> {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_58b33(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_83133::__Cr_new_function_fn_ref_5a51d(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_dtor_b4b24(this: *mut Self) {
        __Cr_function_fn_83133::__Cr_dtor_16394(&raw mut (*this).fun_);
    }

    #[inline]
    pub unsafe fn testing_new_9c743() -> Self { Self { fun_: __Cr_function_fn_83133::__Cr_new_51ce1() } }

    #[inline]
    pub unsafe fn Perform_tuple_unique_ptr_Task_e724(this: *const Self, mut args: tuple_unique_ptr_Task_e724) {
        let _args = rt::guard(&raw mut args);
        if Self::testing_IsDoDefault_const_e3491(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_35be(&raw const (*this).fun_, &raw mut args);
    }
}

impl rt::Destroy for Action<__Cr_function_fn_5b4b3> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<__Cr_function_fn_5b4b3>) {
        Action::<__Cr_function_fn_5b4b3>::testing_dtor_3156b(this)
    }
}

impl Action<__Cr_function_fn_5b4b3> {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_da550(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_5b4b3::__Cr_new_function_fn_ref_9b4ae(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_dtor_3156b(this: *mut Self) {
        __Cr_function_fn_5b4b3::__Cr_dtor_e3670(&raw mut (*this).fun_);
    }

    #[inline]
    pub unsafe fn Perform_tuple_unique_ptr_Task_cb6d(this: *const Self, mut args: tuple_unique_ptr_Task_cb6d) {
        let _args = rt::guard(&raw mut args);
        if Self::testing_IsDoDefault_const_07f3b(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_6ba3(&raw const (*this).fun_, &raw mut args);
    }
}

pub type testing_Action_fn_b56b2 = Action<__Cr_function_703b7<*const __policy_storage, usize>>;

impl rt::Destroy for testing_Action_fn_b56b2 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_b56b2) { testing_Action_fn_b56b2::testing_dtor_c52b2(this) }
}

impl testing_Action_fn_b56b2 {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_edc9a(p1: *const Self) -> Self {
        Self {
            fun_: __Cr_function_703b7::<*const __policy_storage, usize>::__Cr_new_function_fn_ref_1193b(
                &raw const (*p1).fun_,
            ),
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_c52b2(this: *mut Self) {
        __Cr_function_703b7::<*const __policy_storage, usize>::__Cr_dtor_e834d(&raw mut (*this).fun_);
    }

    #[inline]
    pub unsafe fn testing_new_2008e() -> Self {
        Self { fun_: __Cr_function_703b7::<*const __policy_storage, usize>::__Cr_new_7bfb5() }
    }
}

pub type testing_Action_fn_558c8 = Action<__Cr_function_703b7<*const __policy_storage, *mut Node>>;

impl rt::Destroy for testing_Action_fn_558c8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut testing_Action_fn_558c8) { testing_Action_fn_558c8::testing_dtor_93b01(this) }
}

impl testing_Action_fn_558c8 {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_3bcf8(p1: *const Self) -> Self {
        Self {
            fun_: __Cr_function_703b7::<*const __policy_storage, *mut Node>::__Cr_new_function_fn_ref_e7b62(
                &raw const (*p1).fun_,
            ),
        }
    }

    #[inline]
    pub unsafe fn testing_dtor_93b01(this: *mut Self) {
        __Cr_function_703b7::<*const __policy_storage, *mut Node>::__Cr_dtor_ab987(&raw mut (*this).fun_);
    }

    #[inline]
    pub unsafe fn testing_new_c4f3b() -> Self {
        Self { fun_: __Cr_function_703b7::<*const __policy_storage, *mut Node>::__Cr_new_f1b0e() }
    }
}

impl rt::Destroy for Action<__Cr_function_fn_e17d7> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<__Cr_function_fn_e17d7>) {
        Action::<__Cr_function_fn_e17d7>::testing_dtor_586c5(this)
    }
}

impl Action<__Cr_function_fn_e17d7> {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_463e8(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_e17d7::__Cr_new_function_fn_ref_87e15(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_dtor_586c5(this: *mut Self) {
        __Cr_function_fn_e17d7::__Cr_dtor_8b769(&raw mut (*this).fun_);
    }

    #[inline]
    pub unsafe fn testing_new_6e917() -> Self { Self { fun_: __Cr_function_fn_e17d7::__Cr_new_c08b8() } }

    #[inline]
    pub unsafe fn Perform_tuple_Node_ptr_Node_ptr(this: *const Self, mut args: tuple_Node_ptr_Node_ptr) {
        if Self::testing_IsDoDefault_const_e3491(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_698d(&raw const (*this).fun_, &raw mut args);
    }
}

impl rt::Destroy for Action<__Cr_function_fn_8b189> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<__Cr_function_fn_8b189>) {
        Action::<__Cr_function_fn_8b189>::testing_dtor_e7c84(this)
    }
}

impl Action<__Cr_function_fn_8b189> {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_60108(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_8b189::__Cr_new_function_fn_ref_44990(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_dtor_e7c84(this: *mut Self) {
        __Cr_function_fn_8b189::__Cr_dtor_d1cf7(&raw mut (*this).fun_);
    }

    #[inline]
    pub unsafe fn Perform_tuple_Node_ptr_Node_ptr_u32(this: *const Self, mut args: tuple_Node_ptr_Node_ptr_u32) {
        if Self::testing_IsDoDefault_const_07f3b(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_28fd(&raw const (*this).fun_, &raw mut args);
    }
}

impl rt::Destroy for Action<__Cr_function_fn_28431> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<__Cr_function_fn_28431>) {
        Action::<__Cr_function_fn_28431>::testing_dtor_ebf3d(this)
    }
}

impl Action<__Cr_function_fn_28431> {
    #[inline]
    pub unsafe fn testing_new_Action_fn_ref_ead00(p1: *const Self) -> Self {
        Self { fun_: __Cr_function_fn_28431::__Cr_new_function_fn_ref_36e54(&raw const (*p1).fun_) }
    }

    #[inline]
    pub unsafe fn testing_dtor_ebf3d(this: *mut Self) {
        __Cr_function_fn_28431::__Cr_dtor_5e43a(&raw mut (*this).fun_);
    }

    #[inline]
    pub unsafe fn testing_new_742e8() -> Self { Self { fun_: __Cr_function_fn_28431::__Cr_new_eb22b() } }

    #[inline]
    pub unsafe fn testing_IsDoDefault_const_ea459(this: *const Self) -> bool {
        op_eq_void_Node_ptr_7da9(&raw const (*this).fun_, std::ptr::null_mut::<rt::c_void>())
    }

    #[inline]
    pub unsafe fn Perform_tuple_Node_ptr_458a(this: *const Self, mut args: tuple_Node_ptr_458a) {
        if Self::testing_IsDoDefault_const_ea459(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_function_fn_ref_d2db(&raw const (*this).fun_, &raw mut args);
    }
}

impl<T: Copy, U: Copy> Action<__Cr_function_8eaa9<*mut T, U>> {
    #[inline]
    pub unsafe fn testing_IsDoDefault_const_5e369(this: *const Self) -> bool {
        __Cr_op_eq_function_fn_ref_mutrtcvoid_734_93607::<*mut T, U>(
            &raw const (*this).fun_,
            std::ptr::null_mut::<rt::c_void>(),
        )
    }

    #[inline]
    pub unsafe fn testing_Perform_T_const_f4fc7(this: *const Self, mut args: __Cr_tuple_39ed7<*mut T>) -> U {
        if Self::testing_IsDoDefault_const_5e369(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        internal_Apply_function_fn_ref_T_440_e3561::<T, U>(&raw const (*this).fun_, &raw mut args)
    }
}

impl<T: Copy> Action<__Cr_function_7c2b3<T>> {
    #[inline]
    pub unsafe fn testing_IsDoDefault_const_a6875(this: *const Self) -> bool {
        __Cr_op_eq_function_fn_ref_mutrtcvoid_734_67df7::<T>(
            &raw const (*this).fun_,
            std::ptr::null_mut::<rt::c_void>(),
        )
    }

    #[inline]
    pub unsafe fn testing_Perform_tuple_const_ac4af(this: *const Self, args: __Cr_tuple_ae173) -> T {
        if Self::testing_IsDoDefault_const_a6875(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        Apply_tuple_ref::<T>(&raw const (*this).fun_, args)
    }
}

impl<T: Copy, U: Copy> Action<__Cr_function_3d7ed<*mut Isolate, T, U>> {
    #[inline]
    pub unsafe fn testing_IsDoDefault_const_0754d(this: *const Self) -> bool {
        __Cr_op_eq_function_fn_ref_mutrtcvoid_734_8d941::<T, U>(
            &raw const (*this).fun_,
            std::ptr::null_mut::<rt::c_void>(),
        )
    }
}

impl<T: Copy> Action<__Cr_function_703b7<*const __policy_storage, T>> {
    #[inline]
    pub unsafe fn testing_IsDoDefault_const_7db75(this: *const Self) -> bool {
        __Cr_op_eq_function_fn_ref_mutrtcvoid_734_063f9::<*const __policy_storage, T>(
            &raw const (*this).fun_,
            std::ptr::null_mut::<rt::c_void>(),
        )
    }

    #[inline]
    pub unsafe fn testing_Perform_T_const_decc3(this: *const Self, mut args: __Cr_tuple_39ed7<T>) {
        if Self::testing_IsDoDefault_const_7db75(this) {
            IllegalDoDefault(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        internal_Apply_function_fn_ref_T_440_589d3::<T>(&raw const (*this).fun_, &raw mut args);
    }
}

impl<T: Copy, U: Copy> Action<__Cr_function_02e11<*const __policy_storage, *mut T, U>> {
    #[inline]
    pub unsafe fn testing_IsDoDefault_const_e3491(this: *const Self) -> bool {
        __Cr_op_eq_function_fn_ref_mutrtcvoid_734_6efa3::<*const __policy_storage, *mut T, U>(
            &raw const (*this).fun_,
            std::ptr::null_mut::<rt::c_void>(),
        )
    }
}

impl<T: Copy, U: Copy, V: Copy> Action<__Cr_function_c4f7d<*mut T, U, V>> {
    #[inline]
    pub unsafe fn testing_IsDoDefault_const_07f3b(this: *const Self) -> bool {
        __Cr_op_eq_function_fn_ref_mutrtcvoid_734_fd06b::<T, U, V>(
            &raw const (*this).fun_,
            std::ptr::null_mut::<rt::c_void>(),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Action_IgnoreArgs<FunctionImpl> {
    pub function_impl: FunctionImpl,
}

impl<T: Copy, U: Copy> rt::Destroy for Action_IgnoreArgs<ReturnAction_Impl<T, U>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Action_IgnoreArgs<ReturnAction_Impl<T, U>>) {
        Action_IgnoreArgs::<ReturnAction_Impl<T, U>>::dtor(this)
    }
}

impl<T: Copy, U: Copy> Action_IgnoreArgs<ReturnAction_Impl<T, U>> {
    #[inline]
    pub unsafe fn testing_new_T_7e171(p1: Self) -> Self {
        Self { function_impl: ReturnAction_Impl::<T, U>::internal_new_T_a5c11(p1.function_impl) }
    }

    #[inline]
    pub unsafe fn testing_new_T_c3051(p1: Self) -> Self {
        Self { function_impl: ReturnAction_Impl::<T, U>::internal_new_T_3d943(p1.function_impl) }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { ReturnAction_Impl::<T, U>::dtor(&raw mut (*this).function_impl); }

    #[inline]
    pub unsafe fn call<InArgs1: Copy>(this: *mut Self, p1: *const *mut Isolate, p2: *const InArgs1) -> U {
        (*this).function_impl.call()
    }
}

/// The general implementation of Return(R). Specializations follow below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnAction<R> {
    pub value_: R,
}

impl<R: Copy> ReturnAction<R> {
    #[inline]
    pub unsafe fn new(value: R) -> Self { Self { value_: value } }
}

impl ReturnAction<i32> {
    #[inline]
    pub unsafe fn to_OnceAction_fn_usize_void(ret: *mut OnceAction<__Cr_function_7c2b3<usize>>, this: *mut Self) {
        // NOLINT
        OnceAction::<__Cr_function_7c2b3<usize>>::ctor_OnceImpl_usize_0(
            ret,
            rt::scoped(ReturnAction_OnceImpl::<i32, usize>::new_i32_ref((*this).value_)).0,
        );
    }

    #[inline]
    pub unsafe fn to_Action_fn_usize_void(ret: *mut Action<__Cr_function_7c2b3<usize>>, this: *const Self) {
        // NOLINT
        Action::<__Cr_function_7c2b3<usize>>::ctor_Impl_usize_void(
            ret,
            rt::scoped(ReturnAction_Impl::<i32, usize>::new_i32_ref((*this).value_)).0,
        );
    }
}

impl ReturnAction<Maybe<u32>> {
    #[inline]
    pub unsafe fn to_OnceAction_fn_Maybe_u32_359f(ret: *mut OnceAction<__Cr_function_fn_1027a>, this: *mut Self) {
        // NOLINT
        OnceAction::<__Cr_function_fn_1027a>::ctor_OnceImpl_Maybe_u32_0(
            ret,
            rt::scoped(ReturnAction_Maybe_u32_OnceImpl_Maybe_u32::new_Maybe_u32_ref((*this).value_)).0,
        );
    }

    #[inline]
    pub unsafe fn to_Action_fn_Maybe_u32_89a2(ret: *mut Action<__Cr_function_fn_1027a>, this: *const Self) {
        // NOLINT
        Action::<__Cr_function_fn_1027a>::ctor_Impl_Maybe_u32_void(
            ret,
            rt::scoped(ReturnAction_Maybe_u32_Impl_Maybe_u32::new_Maybe_u32_ref((*this).value_)).0,
        );
    }
}

impl ReturnAction<Reduction> {
    #[inline]
    pub unsafe fn to_OnceAction_fn_Reduction_Node_ptr_void(ret: *mut OnceAction_fn, this: *mut Self) {
        // NOLINT
        OnceAction_fn::ctor_OnceImpl_Reduction_0(
            ret,
            rt::scoped(ReturnAction_OnceImpl::<Reduction, Reduction>::new_Reduction_ref((*this).value_)).0,
        );
    }
}

impl ReturnAction<Local<SharedArrayBuffer>> {
    #[inline]
    pub unsafe fn to_Action_fn_bf15(ret: *mut Action<__Cr_function_fn_3eedd>, this: *const Self) {
        // NOLINT
        Action::<__Cr_function_fn_3eedd>::ctor_a9e5(
            ret,
            rt::scoped(
                ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer::new_Local_SharedArrayBuffer_ref(
                    (*this).value_,
                ),
            )
            .0,
        );
    }
}

/// Implements the Return(x) action for a mock function that returns type U.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnAction_Impl<R, U> {
    pub state_: shared_ptr<ReturnAction_Impl_State<R, U>>,
    pub _of: std::marker::PhantomData<(R, U)>,
}

impl<R: Copy, U: Copy> rt::Destroy for ReturnAction_Impl<R, U> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnAction_Impl<R, U>) { ReturnAction_Impl::<R, U>::dtor(this) }
}

impl<R: Copy, U: Copy> ReturnAction_Impl<R, U> {
    #[inline]
    pub unsafe fn internal_new_T_a5c11(p1: Self) -> Self {
        Self {
            state_: <shared_ptr<ReturnAction_Impl_State<R, U>>>::__Cr_new_T_d58d3(p1.state_),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn internal_new_T_3d943(p1: Self) -> Self {
        Self {
            state_: <shared_ptr<ReturnAction_Impl_State<R, U>>>::__Cr_new_T_d58d3(p1.state_),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <shared_ptr<ReturnAction_Impl_State<R, U>>>::dtor(&raw mut (*this).state_); }

    #[inline]
    pub unsafe fn call(self) -> U { (*self.state_.op_arrow()).value }
}

pub type ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer =
    ReturnAction_Impl<Local<SharedArrayBuffer>, MaybeLocal<SharedArrayBuffer>>;

pub type ReturnAction_Maybe_u32_Impl_Maybe_u32 = ReturnAction_Impl<Maybe<u32>, Maybe<u32>>;

impl ReturnAction_Impl<i32, usize> {
    #[inline]
    pub unsafe fn new_i32_ref(input_value: i32) -> Self {
        let p_1 = rt::operator_new(size_of::<ReturnAction_Impl_State<i32, usize>>())
            as *mut ReturnAction_Impl_State<i32, usize>;
        ReturnAction_Impl_State::<i32, usize>::ctor(p_1, input_value);
        Self { state_: shared_ptr_State::__Cr_new_State_0_State_ptr_300_c0ef8(p_1), _of: std::marker::PhantomData }
    }
}

impl ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer {
    #[inline]
    pub unsafe fn new_Local_SharedArrayBuffer_ref(input_value: Local<SharedArrayBuffer>) -> Self {
        let p_1 = rt::operator_new(size_of::<
            ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State,
        >()) as *mut ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State;
        ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State::ctor_Local_SharedArrayBuffer_ref(
            p_1,
            input_value,
        );
        Self { state_: <shared_ptr<ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State>>::__Cr_new_State_0_State_ptr_300_141df(p_1), _of: std::marker::PhantomData }
    }
}

impl ReturnAction_Maybe_u32_Impl_Maybe_u32 {
    #[inline]
    pub unsafe fn new_Maybe_u32_ref(input_value: Maybe<u32>) -> Self {
        let p_1 = rt::operator_new(size_of::<ReturnAction_Maybe_u32_Impl_Maybe_u32_State>())
            as *mut ReturnAction_Maybe_u32_Impl_Maybe_u32_State;
        ReturnAction_Maybe_u32_Impl_Maybe_u32_State::ctor_Maybe_u32_ref(p_1, input_value);
        Self {
            state_: <shared_ptr<ReturnAction_Maybe_u32_Impl_Maybe_u32_State>>::__Cr_new_State_0_State_ptr_300_448b4(
                p_1,
            ),
            _of: std::marker::PhantomData,
        }
    }
}

/// We put our state on the heap so that the compiler-generated copy/move
/// constructors work correctly even when U is a reference-like type. This is
/// necessary only because we eagerly create State::value (see the note on
/// that symbol for details). If we instead had only the input value as a
/// member then the default constructors would work fine.
///
/// For example, when R is std::string and U is std::string_view, value is a
/// reference to the string backed by input_value. The copy constructor would
/// copy both, so that we wind up with a new input_value object (with the
/// same contents) and a reference to the *old* input_value object rather
/// than the new one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnAction_Impl_State<R, U> {
    /// A copy of the value originally provided by the user. We retain this in
    /// addition to the value of the mock function's result type below in case
    /// the latter is a reference-like type. See the std::string_view example
    /// in the documentation on Return.
    pub input_value: R,
    /// The value we actually return, as the type returned by the mock function
    /// itself.
    ///
    /// We eagerly initialize this here, rather than lazily doing the implicit
    /// conversion automatically each time Perform is called, for historical
    /// reasons: in 2009-11, commit a070cbd91c (Google changelist 13540126)
    /// made the Action<U()> conversion operator eagerly convert the R value to
    /// U, but without keeping the R alive. This broke the use case discussed
    /// in the documentation for Return, making reference-like types such as
    /// std::string_view not safe to use as U where the input type R is a
    /// value-like type such as std::string.
    ///
    /// The example the commit gave was not very clear, nor was the issue
    /// thread (https://github.com/google/googlemock/issues/86), but it seems
    /// the worry was about reference-like input types R that flatten to a
    /// value-like type U when being implicitly converted. An example of this
    /// is std::vector<bool>::reference, which is often a proxy type with an
    /// reference to the underlying vector:
    ///
    ///     // Helper method: have the mock function return bools according
    ///     // to the supplied script.
    ///     void SetActions(MockFunction<bool(size_t)>& mock,
    ///                     const std::vector<bool>& script) {
    ///       for (size_t i = 0; i < script.size(); ++i) {
    ///         EXPECT_CALL(mock, Call(i)).WillOnce(Return(script[i]));
    ///       }
    ///     }
    ///
    ///     TEST(Foo, Bar) {
    ///       // Set actions using a temporary vector, whose operator[]
    ///       // returns proxy objects that references that will be
    ///       // dangling once the call to SetActions finishes and the
    ///       // vector is destroyed.
    ///       MockFunction<bool(size_t)> mock;
    ///       SetActions(mock, {false, true});
    ///
    ///       EXPECT_FALSE(mock.AsStdFunction()(0));
    ///       EXPECT_TRUE(mock.AsStdFunction()(1));
    ///     }
    ///
    /// This eager conversion helps with a simple case like this, but doesn't
    /// fully make these types work in general. For example the following still
    /// uses a dangling reference:
    ///
    ///     TEST(Foo, Baz) {
    ///       MockFunction<std::vector<std::string>()> mock;
    ///
    ///       // Return the same vector twice, and then the empty vector
    ///       // thereafter.
    ///       auto action = Return(std::initializer_list<std::string>{
    ///           "taco", "burrito",
    ///       });
    ///
    ///       EXPECT_CALL(mock, Call)
    ///           .WillOnce(action)
    ///           .WillOnce(action)
    ///           .WillRepeatedly(Return(std::vector<std::string>{}));
    ///
    ///       EXPECT_THAT(mock.AsStdFunction()(),
    ///                   ElementsAre("taco", "burrito"));
    ///       EXPECT_THAT(mock.AsStdFunction()(),
    ///                   ElementsAre("taco", "burrito"));
    ///       EXPECT_THAT(mock.AsStdFunction()(), IsEmpty());
    ///     }
    ///
    pub value: U,
}

pub type ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State =
    ReturnAction_Impl_State<Local<SharedArrayBuffer>, MaybeLocal<SharedArrayBuffer>>;

pub type ReturnAction_Maybe_u32_Impl_Maybe_u32_State = ReturnAction_Impl_State<Maybe<u32>, Maybe<u32>>;

impl ReturnAction_Impl_State<i32, usize> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, input_value_in: i32) {
        (*this).input_value = input_value_in;
        (*this).value = (*this).input_value as usize;
    }
}

impl ReturnAction_Local_SharedArrayBuffer_Impl_MaybeLocal_SharedArrayBuffer_State {
    #[inline]
    pub unsafe fn ctor_Local_SharedArrayBuffer_ref(this: *mut Self, input_value_in: Local<SharedArrayBuffer>) {
        (*this).input_value = input_value_in;
        (*this).value = ImplicitCast_::<MaybeLocal<SharedArrayBuffer>>(
            MaybeLocal::<SharedArrayBuffer>::v8_new_T_741_65e77((*this).input_value),
        );
    }
}

impl ReturnAction_Maybe_u32_Impl_Maybe_u32_State {
    #[inline]
    pub unsafe fn ctor_Maybe_u32_ref(this: *mut Self, input_value_in: Maybe<u32>) {
        (*this).input_value = input_value_in;
        (*this).value = ImplicitCast_::<Maybe<u32>>((*this).input_value);
    }
}

/// Implements the Return(x) action for a mock function that returns type U,
/// but is only executed at most once. This allows us to store the original
/// value and move construct the return value type on the first (and only)
/// call.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnAction_OnceImpl<R, U> {
    /// Move the input value to the heap and make it copyable.
    pub input_value_: shared_ptr<R>,
    pub _of: std::marker::PhantomData<(R, U)>,
}

impl<R: Copy, U: Copy> rt::Destroy for ReturnAction_OnceImpl<R, U> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnAction_OnceImpl<R, U>) { ReturnAction_OnceImpl::<R, U>::dtor(this) }
}

impl<R: Copy, U: Copy> ReturnAction_OnceImpl<R, U> {
    #[inline]
    pub unsafe fn new(p1: Self) -> Self {
        Self { input_value_: <shared_ptr<R>>::__Cr_new_T_d58d3(p1.input_value_), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <shared_ptr<R>>::dtor(&raw mut (*this).input_value_); }
}

pub type ReturnAction_Maybe_u32_OnceImpl_Maybe_u32 = ReturnAction_OnceImpl<Maybe<u32>, Maybe<u32>>;

impl ReturnAction_OnceImpl<i32, usize> {
    #[inline]
    pub unsafe fn new_i32_ref(input_value: i32) -> Self {
        Self {
            input_value_: <shared_ptr<i32>>::new_i32_0(rt::new_at(
                rt::operator_new(size_of::<i32>()) as *mut i32,
                input_value,
            )),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn internal_call_40fdb(this: *mut Self) -> usize { *(*this).input_value_.op_deref() as usize }
}

impl ReturnAction_Maybe_u32_OnceImpl_Maybe_u32 {
    #[inline]
    pub unsafe fn new_Maybe_u32_ref(input_value: Maybe<u32>) -> Self {
        Self {
            input_value_: <shared_ptr<Maybe<u32>>>::new_Maybe_u32_0(rt::new_at(
                rt::operator_new(size_of::<Maybe<u32>>()) as *mut Maybe<u32>,
                input_value,
            )),
            _of: std::marker::PhantomData,
        }
    }
}

impl ReturnAction_OnceImpl<Reduction, Reduction> {
    #[inline]
    pub unsafe fn new_Reduction_ref(input_value: Reduction) -> Self {
        Self {
            input_value_: <shared_ptr<Reduction>>::new_Reduction_0(rt::new_at(
                rt::operator_new(size_of::<Reduction>()) as *mut Reduction,
                input_value,
            )),
            _of: std::marker::PhantomData,
        }
    }
}

impl<R: Copy> ReturnAction_OnceImpl<R, R> {
    #[inline]
    pub unsafe fn internal_call_d8ead(this: *mut Self) -> R { *(*this).input_value_.op_deref() }
}

/// Implements the polymorphic DoDefault() action.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoDefaultAction {
    pub _empty: u8,
}

impl DoDefaultAction {
    /// This template type conversion operator allows DoDefault() to be
    /// used in any function.
    /// NOLINT
    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_2dfa7(
        ret: *mut Action<__Cr_function_8eaa9<*mut Isolate>>,
        this: Self,
    ) {
        *ret = Action::<__Cr_function_8eaa9<*mut Isolate>>::testing_new_41598();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_d9ca0(ret: *mut Action<__Cr_function_7c2b3<usize>>, this: Self) {
        *ret = Action::<__Cr_function_7c2b3<usize>>::testing_new_c90a2();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_175c8(ret: *mut Action<__Cr_function_fn_ccfbc>, this: Self) {
        *ret = Action::<__Cr_function_fn_ccfbc>::testing_new_2e823();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_f18fe(ret: *mut Action<__Cr_function_fn_1027a>, this: Self) {
        *ret = Action::<__Cr_function_fn_1027a>::testing_new_a3e41();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_fcf1f(ret: *mut Action<__Cr_function_fn_96194>, this: Self) {
        *ret = Action::<__Cr_function_fn_96194>::testing_new_1f1f6();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_701a6(ret: *mut Action<__Cr_function_fn_3eedd>, this: Self) {
        *ret = Action::<__Cr_function_fn_3eedd>::testing_new_141b0();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_918ef(ret: *mut testing_Action_fn_800e0, this: Self) {
        *ret = testing_Action_fn_800e0::testing_new_9a293();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_8ebf5(ret: *mut Action<__Cr_function_fn_d0930>, this: Self) {
        *ret = Action::<__Cr_function_fn_d0930>::testing_new_24018();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_6883a(ret: *mut testing_Action_fn_dd7b1, this: Self) {
        *ret = testing_Action_fn_dd7b1::testing_new_27252();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_b3f1c(ret: *mut testing_Action_fn_c55fc, this: Self) {
        *ret = testing_Action_fn_c55fc::testing_new_44395();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_f842c(ret: *mut Action<__Cr_function_fn_83133>, this: Self) {
        *ret = Action::<__Cr_function_fn_83133>::testing_new_9c743();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_d5804(ret: *mut testing_Action_fn_b56b2, this: Self) {
        *ret = testing_Action_fn_b56b2::testing_new_2008e();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_5079e(ret: *mut testing_Action_fn_558c8, this: Self) {
        *ret = testing_Action_fn_558c8::testing_new_c4f3b();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_f0abe(ret: *mut Action<__Cr_function_fn_e17d7>, this: Self) {
        *ret = Action::<__Cr_function_fn_e17d7>::testing_new_6e917();
    }

    #[inline]
    pub unsafe fn internal_to_Action_fn_fn_const_1263_c3039(ret: *mut Action<__Cr_function_fn_28431>, this: Self) {
        *ret = Action::<__Cr_function_fn_28431>::testing_new_742e8();
    }
}

/// Creates an action that returns a value.
///
/// The returned type can be used with a mock function returning a non-void,
/// non-reference type U as follows:
///
///  *  If R is convertible to U and U is move-constructible, then the action can
///     be used with WillOnce.
///
///  *  If const R& is convertible to U and U is copy-constructible, then the
///     action can be used with both WillOnce and WillRepeatedly.
///
/// The mock expectation contains the R value from which the U return value is
/// constructed (a move/copy of the argument to Return). This means that the R
/// value will survive at least until the mock object's expectations are cleared
/// or the mock object is destroyed, meaning that U can safely be a
/// reference-like type such as std::string_view:
///
///     // The mock function returns a view of a copy of the string fed to
///     // Return. The view is valid even after the action is performed.
///     MockFunction<std::string_view()> mock;
///     EXPECT_CALL(mock, Call).WillOnce(Return(std::string("taco")));
///     const std::string_view result = mock.AsStdFunction()();
///     EXPECT_EQ("taco", result);
///
pub unsafe fn Return<R: Copy>(value: R) -> ReturnAction<R> { ReturnAction::<R>::new(value) }

/// Creates an action that does the default action for the give mock function.
#[inline]
pub unsafe fn DoDefault() -> DoDefaultAction { rt::zeroed!(DoDefaultAction) }
