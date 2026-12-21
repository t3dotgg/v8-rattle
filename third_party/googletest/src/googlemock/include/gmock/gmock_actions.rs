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

use crate::include::v8_maybe;
use crate::include::v8_maybe::{Maybe, NewWithZone};
use crate::lib::functional;
use crate::lib::functional::{
    Destroy, Destroy_2, Destroy_6, NewCopyTestBodyClosure, NewMoveActionAdaptor, __policy_func, __policy_storage, eq_3,
    eq_ptrrtcvoid, function, function_2, function_3, function_5, function_7,
};
use crate::lib::memory::{Destroy_4, shared_ptr, unique_ptr};
use crate::lib::type_traits::false_type;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    ActionAdaptor, Assign, Call, Get, Perform, PerformF64,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    ApplyImpl, apply, apply_tuple_4,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::illegal_do_default;
#[cfg(feature = "unittests")]
use crate::lib::functional::{__policy_func_74, eq_fn, function_17, function_18};
#[cfg(feature = "unittests")]
use crate::lib::tuple::TupleIsolateLocal;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleEmbedderStackState, TupleF64, TupleFnFunctionRef, TupleGCConfig, TupleIsolateU32,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_actions::BuiltInDefaultValuePtr;
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::value_serializer_unittest::{
    ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure,
    ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3,
    ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2,
    ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3,
    ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure,
    ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2,
    ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{
    ConstructAddClosure, ConstructPickRelatedClosure, ConstructTestBodyClosureStdFunctionAdaptor,
    ConstructTestBodyClosureStdFunctionAdaptor_2, ConstructUsize, Destroy_3, Destroy_5, NewCopy_3, NewCopy_4, New_2,
    New_5, function_4, function_6, function_9,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{
    ConstructWithValueString, NewWithCardinalityInterface, __allocation_guard, __shared_ptr_emplace,
    __shared_ptr_pointer, allocator, default_delete, shared_ptr_shared_ptr_default_delete,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::optional::optional_2;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{tuple, tuple_0, tuple_1, tuple_1_3, tuple_2, tuple_4};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::type_traits::{CallWith2Args, CallWithArgs};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::cppgc::common::EmbedderStackState;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_array_buffer::SharedArrayBuffer;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_isolate::Isolate;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_local_handle::{Local, MaybeLocal};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_object::Object;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::make_shared_with_arg;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::functional::function_ref::FunctionRef;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::graph_reducer::Reduction;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::compiler::node::Node;
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::heap::cppgc_internal::heap_config::GCConfig;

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
    pub _of: PhantomData<T>,
}

impl<T: Copy> BuiltInDefaultValueGetter<T> {
    #[inline]
    pub unsafe fn get() -> T
    where
        T: v8_maybe::New,
    {
        <T as v8_maybe::New>::new()
    }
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
    pub _of: PhantomData<T>,
}

impl<T: Copy> BuiltInDefaultValue<T> {
    /// This function returns true if and only if type T has a built-in default
    /// value.
    #[inline]
    pub unsafe fn exists() -> bool { true }

    #[inline]
    pub unsafe fn get() -> T
    where
        T: v8_maybe::New,
    {
        BuiltInDefaultValueGetter::<T>::get()
    }
}

impl<T: Copy> Exists for BuiltInDefaultValue<T> {
    #[inline(always)]
    unsafe fn exists() -> bool { BuiltInDefaultValue::<T>::exists() }
}

#[cfg(feature = "unittests")]
rt::forward!(BuiltInDefaultValuePtr as Exists: exists() -> bool = Self::exists);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValueBool {
    pub _empty: u8,
}

rt::forward!(BuiltInDefaultValueBool as Exists: exists() -> bool = Self::exists);

impl BuiltInDefaultValueBool {
    #[inline]
    pub unsafe fn exists() -> bool { true }

    #[inline]
    pub unsafe fn get() -> bool { false }
}

/// NOLINT
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValueUsize {
    pub _empty: u8,
}

rt::forward!(BuiltInDefaultValueUsize as Exists: exists() -> bool = Self::exists);

impl BuiltInDefaultValueUsize {
    #[inline]
    pub unsafe fn exists() -> bool {
        // NOLINT
        true
    }

    #[inline]
    pub unsafe fn get() -> usize {
        // NOLINT
        0
    }
}

/// An action that can only be used once.
///
/// This is accepted by will_once, which doesn't require the underlying action to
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
///     // This action can be used with will_once.
///     EXPECT_CALL(mock, Call)
///         .will_once(ProvideFoo{std::make_unique<Foo>(...)});
///
///     // But a call to will_repeatedly will fail to compile. This is correct,
///     // since the action cannot correctly be used repeatedly.
///     EXPECT_CALL(mock, Call)
///         .will_repeatedly(ProvideFoo{std::make_unique<Foo>(...)});
///
/// A less-contrived example would be an action that returns an arbitrary type,
/// whose &&-qualified call operator is capable of dealing with move-only types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnceAction<T> {
    pub function: T,
}

impl<T: Copy, U: Copy> OnceAction<function_2<*mut T, U>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*const __policy_storage, *mut T) -> U>: Destroy_2,
    {
        self.function.destroy();
    }

    /// Construct from a callable that is directly compatible with our mocked
    /// signature: it accepts our function type's arguments and returns something
    /// convertible to our result type.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct<Callable: Copy, V: Copy>(&self, callable: V)
    where
        __allocation_guard<allocator<__shared_ptr_emplace<Callable>>, __shared_ptr_emplace<Callable>>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut T) -> U>:
            ConstructTestBodyClosureStdFunctionAdaptor_2<StdFunctionAdaptor<Callable>>,
        __shared_ptr_emplace<Callable>: ConstructWithValueString<Callable, V, Callable>,
    {
        self.function.construct_3::<StdFunctionAdaptor<Callable>>(StdFunctionAdaptor::<Callable>::new::<V>(
            CallableTag::<Callable> { _empty: 0, _of: PhantomData },
            callable,
        ));
    }

    /// Invoke the underlying action callable with which we were constructed,
    /// handing it the supplied arguments.
    #[inline]
    pub unsafe fn call(&self, args: Ptr<T>) -> U { self.function.call_2::<_, U>(args) }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> OnceAction<function_4<*mut Isolate, T, U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>: Destroy_5,
    {
        self.function.destroy();
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct<Callable: Copy, V: Copy>(&self, callable: V)
    where
        __allocation_guard<allocator<__shared_ptr_emplace<Callable>>, __shared_ptr_emplace<Callable>>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>:
            ConstructTestBodyClosureStdFunctionAdaptor<StdFunctionAdaptor<Callable>>,
        __shared_ptr_emplace<Callable>: ConstructWithValueString<Callable, V, Callable>,
    {
        self.function.construct_3::<StdFunctionAdaptor<Callable>>(StdFunctionAdaptor::<Callable>::new::<V>(
            CallableTag::<Callable> { _empty: 0, _of: PhantomData },
            callable,
        ));
    }
}

#[cfg(feature = "unittests")]
pub type OnceAction_2 = OnceAction<function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>>;

impl<T: Copy, U: Copy> Destroy_4 for OnceAction<function_2<*mut T, U>>
where
    __policy_func<unsafe fn(*const __policy_storage, *mut T) -> U>: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(&self) { OnceAction::<function_2<*mut T, U>>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(OnceAction<function_3<usize>> as Destroy_4: destroy(&self) = Self::destroy);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Destroy_4 for OnceAction<function_4<*mut Isolate, T, U>>
where
    __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>: Destroy_5,
{
    #[inline(always)]
    unsafe fn destroy(&self) { OnceAction::<function_4<*mut Isolate, T, U>>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(OnceAction<function_6> as Destroy_4: destroy(&self) = Self::destroy);

/// An adaptor that wraps a callable that is compatible with our signature and
/// being invoked as an rvalue reference so that it can be used as an
/// StdFunctionAdaptor. This throws away type safety, but that's fine because
/// this is only used by will_once, which we know calls at most once.
///
/// Once we have something like std::move_only_function from C++23, we can do
/// away with this.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StdFunctionAdaptor<Callable> {
    /// We must put the callable on the heap so that we are copyable, which
    /// std::function needs.
    pub callable: shared_ptr<Callable>,
    pub _of: PhantomData<Callable>,
}

/// A tag indicating that the (otherwise universal) constructor is accepting
/// the callable itself, instead of e.g. stealing calls for the move
/// constructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallableTag<Callable> {
    pub _empty: u8,
    pub _of: PhantomData<Callable>,
}

impl<Callable: Copy> StdFunctionAdaptor<Callable> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new<T: Copy>(p1: CallableTag<Callable>, callable: T) -> Self
    where
        __allocation_guard<allocator<__shared_ptr_emplace<Callable>>, __shared_ptr_emplace<Callable>>: rt::Destroy,
        __shared_ptr_emplace<Callable>: ConstructWithValueString<Callable, T, Callable>,
    {
        Self { callable: make_shared_with_arg::<_, Callable, _>(callable), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_copy(other: Self) -> Self {
        Self { callable: shared_ptr::new_copy(other.callable), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self {
        Self { callable: shared_ptr::new_move(other.callable.p()), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.callable.destroy(); }
}

impl<Callable: Copy> rt::Destroy for StdFunctionAdaptor<Callable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StdFunctionAdaptor<Callable>) { StdFunctionAdaptor::<Callable>::destroy(&*this) }
}

/// An adaptor that makes a callable that accepts zero arguments callable with
/// our mocked arguments.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnceActionIgnoreIncomingArguments<Callable> {
    pub callable: Callable,
}

impl<T: Copy> rt::Destroy for OnceActionIgnoreIncomingArguments<OnceImpl<T, T>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceActionIgnoreIncomingArguments<OnceImpl<T, T>>) {
        OnceActionIgnoreIncomingArguments::<OnceImpl<T, T>>::destroy(&*this)
    }
}

impl<T: Copy> OnceAction<T> {
    /// As above, but for a callable that ignores the mocked function's arguments.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_once_impl<U: Copy>(&self, callable: OnceImpl<U, U>)
    where
        Self: ConstructWithCallableTestBodyClosure<
                OnceActionIgnoreIncomingArguments<OnceImpl<U, U>>,
                OnceActionIgnoreIncomingArguments<OnceImpl<U, U>>,
            >,
    {
        <Self as ConstructWithCallableTestBodyClosure<
            OnceActionIgnoreIncomingArguments<OnceImpl<U, U>>,
            OnceActionIgnoreIncomingArguments<OnceImpl<U, U>>,
        >>::construct(
            self,
            rt::scoped(OnceActionIgnoreIncomingArguments::<OnceImpl<U, U>> { callable: OnceImpl::new_move(callable) })
                .0,
        );
    }

    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self
    where
        T: NewMove,
    {
        Self { function: <T as NewMove>::new_move(other.function.p()) }
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> OnceAction<function_4<*mut Isolate, *mut Local<T>, Maybe<U>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(&self, args: Ptr<Isolate>, args_2: Local<T>) -> Maybe<U> { self.function.call_3(args, args_2) }
}

impl<T: Copy> OnceActionIgnoreIncomingArguments<OnceImpl<T, T>> {
    #[inline]
    pub unsafe fn new_move(other: Self) -> Self { Self { callable: OnceImpl::new_move(other.callable) } }

    #[inline]
    pub unsafe fn destroy(&self) { self.callable.destroy(); }
}

#[cfg(feature = "unittests")]
impl<V: Copy, Callable: Copy, T: Copy, U: Copy> ConstructWithCallableTestBodyClosure<V, Callable>
    for OnceAction<function_2<*mut T, U>>
where
    __allocation_guard<allocator<__shared_ptr_emplace<Callable>>, __shared_ptr_emplace<Callable>>: rt::Destroy,
    __policy_func<unsafe fn(*const __policy_storage, *mut T) -> U>:
        ConstructTestBodyClosureStdFunctionAdaptor_2<StdFunctionAdaptor<Callable>>,
    __shared_ptr_emplace<Callable>: ConstructWithValueString<Callable, V, Callable>,
{
    #[inline(always)]
    unsafe fn construct(&self, callable: V) {
        OnceAction::<function_2<*mut T, U>>::construct::<Callable, V>(self, callable)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OnceAction<function_3<usize>> as ConstructWithCallable<i32, usize, OnceImpl<i32, usize>>: construct(&self, callable: OnceImpl<i32, usize>) = Self::construct);

#[cfg(feature = "unittests")]
impl<V: Copy, Callable: Copy, T: Copy, U: Copy> ConstructWithCallableTestBodyClosure<V, Callable>
    for OnceAction<function_4<*mut Isolate, T, U>>
where
    __allocation_guard<allocator<__shared_ptr_emplace<Callable>>, __shared_ptr_emplace<Callable>>: rt::Destroy,
    __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>:
        ConstructTestBodyClosureStdFunctionAdaptor<StdFunctionAdaptor<Callable>>,
    __shared_ptr_emplace<Callable>: ConstructWithValueString<Callable, V, Callable>,
{
    #[inline(always)]
    unsafe fn construct(&self, callable: V) {
        OnceAction::<function_4<*mut Isolate, T, U>>::construct::<Callable, V>(self, callable)
    }
}

pub trait ConstructWithCallableTestBodyClosure<T, Callable>: Sized {
    unsafe fn construct(&self, callable: T);
}

#[cfg(feature = "unittests")]
rt::forward!(OnceAction<function_18> as ConstructWithCallable<Maybe<u32>, Maybe<u32>, OnceImpl<Maybe<u32>, Maybe<u32>>>: construct(&self, callable: OnceImpl<Maybe<u32>, Maybe<u32>>) = Self::construct_from_once_impl::<Maybe<u32>>);
#[cfg(feature = "unittests")]
rt::forward!(OnceAction<function_2<*mut Node, Reduction>> as ConstructWithCallable<Reduction, Reduction, OnceImpl<Reduction, Reduction>>: construct(&self, callable: OnceImpl<Reduction, Reduction>) = Self::construct_from_once_impl::<Reduction>);

pub trait NewMove: Sized {
    unsafe fn new_move(other: Ptr<Self>) -> Self;
}

impl<T: Copy> NewWithZone<Ptr<OnceAction<T>>, false, (), (), (), false> for OnceAction<T>
where
    T: NewMove,
{
    #[inline(always)]
    unsafe fn new(other: Ptr<OnceAction<T>>) -> Self { OnceAction::<T>::new_move(other) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Call<Local<T>, Maybe<U>> for OnceAction<function_4<*mut Isolate, *mut Local<T>, Maybe<U>>> {
    #[inline(always)]
    unsafe fn call(&self, args: Ptr<Isolate>, args_2: Local<T>) -> Maybe<U> {
        OnceAction::<function_4<*mut Isolate, *mut Local<T>, Maybe<U>>>::call(self, args, args_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OnceAction_2 as Call<u32, MaybeLocal<SharedArrayBuffer>>: call(&self, args: Ptr<Isolate>, args_2: u32) -> MaybeLocal<SharedArrayBuffer> = Self::call);

impl<Callable: Copy> NewCopyTestBodyClosure for StdFunctionAdaptor<Callable> {
    #[inline(always)]
    unsafe fn new_copy(other: Self) -> Self { StdFunctionAdaptor::<Callable>::new_copy(other) }
}

#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectWithoutCustomHostObjectTestTestBodyClosure> as CallWithArgs<Isolate, bool, Ptr<Isolate>>: call(self, args: Ptr<Isolate>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure> as CallWithArgs<Isolate, bool, Ptr<Isolate>>: call(self, args: Ptr<Isolate>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripJSErrorObjectTestTestBodyClosure> as CallWithArgs<Isolate, bool, Ptr<Isolate>>: call(self, args: Ptr<Isolate>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure> as CallWithArgs<Isolate, bool, Ptr<Isolate>>: call(self, args: Ptr<Isolate>) -> bool = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure> as CallWith2Args<Isolate, Local<Object>, Maybe<bool>, Local<Object>>: call(self, args: Ptr<Isolate>, args_2: Local<Object>) -> Maybe<bool> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_2> as CallWith2Args<Isolate, Local<Object>, Maybe<bool>, Local<Object>>: call(self, args: Ptr<Isolate>, args_2: Local<Object>) -> Maybe<bool> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_2> as CallWith2Args<Isolate, Local<Object>, Maybe<bool>, Local<Object>>: call(self, args: Ptr<Isolate>, args_2: Local<Object>) -> Maybe<bool> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure> as CallWith2Args<Isolate, Local<Object>, Maybe<bool>, Local<Object>>: call(self, args: Ptr<Isolate>, args_2: Local<Object>) -> Maybe<bool> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32> as CallWith2Args<Ptr<Isolate>, Ptr<Local<SharedArrayBuffer>>, Maybe<u32>, Local<SharedArrayBuffer>>: call(self, args: Ptr<Ptr<Isolate>>, args_2: Ptr<Local<SharedArrayBuffer>>) -> Maybe<u32> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripSameObjectTestTestBodyClosure_2> as CallWithArgs<Isolate, Local<Object>, Ptr<Isolate>>: call(self, args: Ptr<Isolate>) -> Local<Object> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSObjectTestTestBodyClosure_3> as CallWithArgs<Isolate, Local<Object>, Ptr<Isolate>>: call(self, args: Ptr<Isolate>) -> Local<Object> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostObjectRoundTripHostJSErrorObjectTestTestBodyClosure_3> as CallWithArgs<Isolate, Local<Object>, Ptr<Isolate>>: call(self, args: Ptr<Isolate>) -> Local<Object> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithHostArrayBufferViewRoundTripUint8ArrayInputTestTestBodyClosure_2> as CallWithArgs<Isolate, Local<Object>, Ptr<Isolate>>: call(self, args: Ptr<Isolate>) -> Local<Object> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure> as CallWith2Args<Isolate, u32, MaybeLocal<SharedArrayBuffer>, u32>: call(self, args: Ptr<Isolate>, args_2: u32) -> MaybeLocal<SharedArrayBuffer> = Self::call);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>> as CallWithArgs<Ptr<Node>, Reduction, Ptr<Node>>: call(self, args: Ptr<Ptr<Node>>) -> Reduction = Self::call);

pub type OnceActionIgnoreIncomingArgumentsU32 = OnceActionIgnoreIncomingArguments<OnceImpl<Maybe<u32>, Maybe<u32>>>;

impl<T: Copy> NewWithZone<OnceActionIgnoreIncomingArguments<OnceImpl<T, T>>, false, (), (), (), false>
    for OnceActionIgnoreIncomingArguments<OnceImpl<T, T>>
{
    #[inline(always)]
    unsafe fn new(other: Self) -> Self { OnceActionIgnoreIncomingArguments::<OnceImpl<T, T>>::new_move(other) }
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
    pub _of: PhantomData<T>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueProducer<T> {
    pub vptr: Ptr<rt::Table>,
    pub _of: PhantomData<T>,
}

impl<T: Copy> ValueProducer<T> {
    #[inline(always)]
    pub unsafe fn produce(&self) -> T { ((*self.p().cast::<Ptr<ValueProducerVtable<T>>>()).produce)(self.p().raw()) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueProducerVtable<T, U = T> {
    pub destroy: unsafe fn(*mut ValueProducer<T>),
    pub delete: unsafe fn(*mut ValueProducer<T>),
    pub produce: unsafe fn(*mut ValueProducer<T>) -> U,
    pub _of: PhantomData<T>,
}

impl<T: Copy> DefaultValue<T> {
    /// Returns true if T has a default return value set by the user or there
    /// exists a built-in default value.
    #[inline]
    pub unsafe fn exists<U: Copy>() -> bool
    where
        Self: IsSet,
        U: Exists,
    {
        <Self as IsSet>::is_set() || <U as Exists>::exists()
    }
}

#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<bool> as IsSet: is_set() -> bool = Self::is_set);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<Ptr<i8>> as IsSet: is_set() -> bool = Self::is_set);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<optional_2<EmbedderStackState>> as IsSet: is_set() -> bool = Self::is_set);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<optional_2<i32>> as IsSet: is_set() -> bool = Self::is_set);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<usize> as IsSet: is_set() -> bool = Self::is_set);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<Maybe<bool>> as IsSet: is_set() -> bool = Self::is_set);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<Maybe<u32>> as IsSet: is_set() -> bool = Self::is_set);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<MaybeLocal<Object>> as IsSet: is_set() -> bool = Self::is_set);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<MaybeLocal<SharedArrayBuffer>> as IsSet: is_set() -> bool = Self::is_set);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<Reduction> as IsSet: is_set() -> bool = Self::is_set);

pub trait Exists: Sized {
    unsafe fn exists() -> bool;
}

pub trait IsSet: Sized {
    unsafe fn is_set() -> bool;
}

#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<bool> as Get<bool>: get() -> bool = Self::get);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<Ptr<i8>> as Get<Ptr<i8>>: get() -> Ptr<i8> = Self::get);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<optional_2<EmbedderStackState>> as Get<optional_2<EmbedderStackState>>: get() -> optional_2<EmbedderStackState> = Self::get);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<optional_2<i32>> as Get<optional_2<i32>>: get() -> optional_2<i32> = Self::get);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<usize> as Get<usize>: get() -> usize = Self::get);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<Maybe<bool>> as Get<Maybe<bool>>: get() -> Maybe<bool> = Self::get);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<Maybe<u32>> as Get<Maybe<u32>>: get() -> Maybe<u32> = Self::get);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<MaybeLocal<Object>> as Get<MaybeLocal<Object>>: get() -> MaybeLocal<Object> = Self::get);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<MaybeLocal<SharedArrayBuffer>> as Get<MaybeLocal<SharedArrayBuffer>>: get() -> MaybeLocal<SharedArrayBuffer> = Self::get);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<Reduction> as Get<Reduction>: get() -> Reduction = Self::get);

/// This specialization allows DefaultValue<void>::Get() to
/// compile.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DefaultValueVoid {
    pub _empty: u8,
}

impl DefaultValueVoid {
    #[inline]
    pub unsafe fn exists() -> bool { true }
}

/// An Action<R(Args...)> is a copyable and IMMUTABLE (except by assignment)
/// object that represents an action to be taken when a mock function of type
/// R(Args...) is called. The implementation of Action<T> is just a
/// std::shared_ptr to const ActionInterface<T>. Don't inherit from Action! You
/// can view an object implementing ActionInterface<F> as a concrete action
/// (including its current state), and an Action<F> object as a handle to it.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Action<T> {
    /// fun is an empty function if and only if this is the do_default() action.
    pub fun: T,
}

impl<T: Copy> Action<T> {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self
    where
        T: NewMove,
    {
        Self { fun: <T as NewMove>::new_move(other.fun.p()) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
    {
        Self { fun: <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(other.fun.p()) }
    }

    /// Constructs a null Action.  Needed for storing Action objects in
    /// STL containers.
    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New,
    {
        Self { fun: <T as New>::new() }
    }

    /// Construct an Action from a specified callable.
    /// This cannot take std::function directly, because then Action would not be
    /// directly constructible from lambda (it would require two conversions).
    #[inline]
    pub unsafe fn construct<G: Copy, U: Copy>(&self, fun: U)
    where
        T: New,
        Self: Init<U, G>,
    {
        self.m().fun = <T as New>::new();
        // NOLINT
        <Self as Init<U, G>>::init(self, fun, false_type { _empty: 0, _of: PhantomData });
    }

    /// Returns true if and only if this is the do_default() action.
    #[inline]
    pub unsafe fn is_do_default<U: Copy>(&self) -> bool
    where
        Ptr<T>: Eq<U>,
    {
        <Ptr<T> as Eq<U>>::eq(self.fun.p(), Ptr::null())
    }

    #[inline]
    pub unsafe fn is_do_default_2(&self) -> bool
    where
        Ptr<T>: Eq_2,
    {
        <Ptr<T> as Eq_2>::eq(self.fun.p(), Ptr::null())
    }

    /// Performs the action.  Note that this method is const even though
    /// the corresponding method in ActionInterface is not.  The reason
    /// is that a const Action<F> means that it cannot be re-bound to
    /// another concrete action, not that the concrete action it binds to
    /// cannot change state.  (Think of the difference between a const
    /// pointer and a pointer to const.)
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_ptr<U: Copy, V: Copy>(&self, mut args: U) -> V
    where
        Self: IsDoDefault<()>,
        Ptr<T>: ApplyIsolate<U, V>,
    {
        if <Self as IsDoDefault<()>>::is_do_default(self) {
            illegal_do_default(c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".p(), 795);
        }
        <Ptr<T> as ApplyIsolate<U, V>>::apply(self.fun.p(), args.p())
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform<U: Copy>(&self, mut args: U)
    where
        Self: IsDoDefault<()>,
        Ptr<T>: Apply<U>,
    {
        if <Self as IsDoDefault<()>>::is_do_default(self) {
            illegal_do_default(c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".p(), 795);
        }
        <Ptr<T> as Apply<U>>::apply(self.fun.p(), args.p());
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_unique_ptr<U: Copy>(&self, mut args: U)
    where
        U: rt::Destroy,
        Self: IsDoDefault<()>,
        Ptr<T>: Apply<U>,
    {
        let _args = rt::guard(args.p());
        if <Self as IsDoDefault<()>>::is_do_default(self) {
            illegal_do_default(c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".p(), 795);
        }
        <Ptr<T> as Apply<U>>::apply(self.fun.p(), args.p());
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> Action<function_2<*mut Isolate, T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        function_2<*mut Isolate, T>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate) -> T>: NewCopy_3,
    {
        self.fun.assign(other.fun.p());
        self.p()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init<G: Copy>(&self, g: Ptr<G>, p2: false_type)
    where
        function_2<*mut Isolate, T>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate) -> T>: ConstructPickRelatedClosure<G>,
    {
        self.fun.assign_move_::<G>(g);
    }
}

impl<T: Copy, U: Copy> Action<function_2<*mut T, U>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*const __policy_storage, *mut T) -> U>: Destroy_2,
    {
        self.fun.destroy();
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_action_adaptor(&self, fun: Ptr<ActionAdaptor<function_2<*mut T, U>>>)
    where
        function_2<*mut T, U>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut T) -> U>:
            New_2 + ConstructTestBodyClosureStdFunctionAdaptor_2<ActionAdaptor<function_2<*mut T, U>>>,
    {
        self.m().fun = function_2::<*mut T, U>::new();
        // NOLINT
        self.init_action_adaptor(fun, false_type { _empty: 0, _of: PhantomData });
    }

    #[inline]
    pub unsafe fn is_do_default_3(&self) -> bool { eq_ptrrtcvoid(self.fun.p(), Ptr::null()) }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_action_adaptor(&self, g: Ptr<ActionAdaptor<function_2<*mut T, U>>>, p2: false_type)
    where
        function_2<*mut T, U>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut T) -> U>:
            ConstructTestBodyClosureStdFunctionAdaptor_2<ActionAdaptor<function_2<*mut T, U>>>,
    {
        self.fun.assign_move_action_adaptor(g);
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> Action<function_3<T>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*const __policy_storage) -> T>: Destroy_3,
    {
        self.fun.destroy();
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_tuple(&self, args: tuple_0) -> T {
        if self.is_do_default::<T>() {
            illegal_do_default(c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".p(), 795);
        }
        apply_tuple_4(self.fun.p(), args)
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> Action<function_4<*mut Isolate, T, U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self>
    where
        function_4<*mut Isolate, T, U>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>: NewCopy_4,
    {
        self.fun.assign(other.fun.p());
        self.p()
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>: Destroy_5,
    {
        self.fun.destroy();
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_action_adaptor(&self, fun: Ptr<ActionAdaptor<function_4<*mut Isolate, T, U>>>)
    where
        function_4<*mut Isolate, T, U>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>:
            New_5 + ConstructTestBodyClosureStdFunctionAdaptor<ActionAdaptor<function_4<*mut Isolate, T, U>>>,
    {
        self.m().fun = function_4::<*mut Isolate, T, U>::new();
        // NOLINT
        self.init_action_adaptor(fun, false_type { _empty: 0, _of: PhantomData });
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn is_do_default_3(&self) -> bool { eq_fn(self.fun.p(), Ptr::null()) }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_action_adaptor(&self, g: Ptr<ActionAdaptor<function_4<*mut Isolate, T, U>>>, p2: false_type)
    where
        function_4<*mut Isolate, T, U>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>:
            ConstructTestBodyClosureStdFunctionAdaptor<ActionAdaptor<function_4<*mut Isolate, T, U>>>,
    {
        self.fun.assign_move::<ActionAdaptor<function_4<*mut Isolate, T, U>>, Ptr<ActionAdaptor<function_4<*mut Isolate, T, U>>>>(g);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_impl<V: Copy>(&self, g: ReturnActionImpl<V, U>, p2: false_type)
    where
        function_4<*mut Isolate, T, U>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>:
            ConstructTestBodyClosureStdFunctionAdaptor<ActionIgnoreArgs<ReturnActionImpl<V, U>>>,
    {
        self.fun.assign_move::<ActionIgnoreArgs<ReturnActionImpl<V, U>>, ActionIgnoreArgs<ReturnActionImpl<V, U>>>(
            rt::scoped(ActionIgnoreArgs::<ReturnActionImpl<V, U>> { function_impl: ReturnActionImpl::new_move(g) }).0,
        );
    }
}

#[cfg(feature = "unittests")]
pub type Action_2 = Action<function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>>;

impl<T: Copy> Action<function<*const __policy_storage, T>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*const __policy_storage, T)>: Destroy,
    {
        self.fun.destroy();
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_tuple<U: Copy>(&self, mut args: U)
    where
        Ptr<function<*const __policy_storage, T>>: ApplyImpl<U>,
    {
        if self.is_do_default_2() {
            illegal_do_default(c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".p(), 795);
        }
        apply(self.fun.p(), args.p());
    }
}

impl<T: Copy, U: Copy> Action<function_5<*const __policy_storage, *mut T, U>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*const __policy_storage, *mut T, U)>: functional::Destroy_4,
    {
        self.fun.destroy();
    }
}

impl<T: Copy, U: Copy, V: Copy> Action<function_7<*mut T, U, V>> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        __policy_func<unsafe fn(*const __policy_storage, *mut T, U, V)>: Destroy_6,
    {
        self.fun.destroy();
    }

    #[inline]
    pub unsafe fn is_do_default_3(&self) -> bool { eq_3(self.fun.p(), Ptr::null()) }
}

#[cfg(feature = "unittests")]
pub type Action_3 = Action<function_9<*mut Node, *mut Node, *mut Node, *mut Node>>;

#[cfg(feature = "unittests")]
impl<T: Copy> Assign for Action<function_2<*mut Isolate, T>>
where
    function_2<*mut Isolate, T>: rt::Destroy,
    __policy_func<unsafe fn(*const __policy_storage, *mut Isolate) -> T>: NewCopy_3,
{
    #[inline(always)]
    unsafe fn assign(
        &self,
        other: Ptr<Action<function_2<*mut Isolate, T>>>,
    ) -> Ptr<Action<function_2<*mut Isolate, T>>> {
        Action::<function_2<*mut Isolate, T>>::assign(self, other)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> gmock_spec_builders::Destroy_4 for Action<function_2<*mut T, U>>
where
    __policy_func<unsafe fn(*const __policy_storage, *mut T) -> U>: Destroy_2,
{
    #[inline(always)]
    unsafe fn destroy(&self) { Action::<function_2<*mut T, U>>::destroy(self) }
}

#[cfg(feature = "unittests")]
impl<T: Copy> gmock_spec_builders::Destroy_2 for Action<function_3<T>>
where
    __policy_func<unsafe fn(*const __policy_storage) -> T>: Destroy_3,
{
    #[inline(always)]
    unsafe fn destroy(&self) { Action::<function_3<T>>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(Action<function_3<usize>> as Assign: assign(&self, other: Ptr<Action<function_3<usize>>>) -> Ptr<Action<function_3<usize>>> = Self::assign);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Assign for Action<function_4<*mut Isolate, T, U>>
where
    function_4<*mut Isolate, T, U>: rt::Destroy,
    __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>: NewCopy_4,
{
    #[inline(always)]
    unsafe fn assign(
        &self,
        other: Ptr<Action<function_4<*mut Isolate, T, U>>>,
    ) -> Ptr<Action<function_4<*mut Isolate, T, U>>> {
        Action::<function_4<*mut Isolate, T, U>>::assign(self, other)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> gmock_spec_builders::Destroy_3 for Action<function_4<*mut Isolate, T, U>>
where
    __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>: Destroy_5,
{
    #[inline(always)]
    unsafe fn destroy(&self) { Action::<function_4<*mut Isolate, T, U>>::destroy(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(Action<function_6> as gmock_spec_builders::Destroy_2: destroy(&self) = Self::destroy);

#[cfg(feature = "unittests")]
impl<T: Copy> gmock_spec_builders::Destroy_4 for Action<function<*const __policy_storage, T>>
where
    __policy_func<unsafe fn(*const __policy_storage, T)>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(&self) { Action::<function<*const __policy_storage, T>>::destroy(self) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> gmock_spec_builders::Destroy_3 for Action<function_5<*const __policy_storage, *mut T, U>>
where
    __policy_func<unsafe fn(*const __policy_storage, *mut T, U)>: functional::Destroy_4,
{
    #[inline(always)]
    unsafe fn destroy(&self) { Action::<function_5<*const __policy_storage, *mut T, U>>::destroy(self) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActionIgnoreArgs<FunctionImpl> {
    pub function_impl: FunctionImpl,
}

impl<T: Copy, U: Copy> ActionIgnoreArgs<ReturnActionImpl<T, U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call<InArgs1: Copy>(&self, p1: Ptr<Ptr<Isolate>>, p2: Ptr<InArgs1>) -> U { self.function_impl.call() }

    #[inline]
    pub unsafe fn new_move(other: Self) -> Self {
        Self { function_impl: ReturnActionImpl::new_move(other.function_impl) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Self) -> Self {
        Self { function_impl: ReturnActionImpl::new_copy(other.function_impl) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.function_impl.destroy(); }
}

impl<T: Copy, U: Copy> rt::Destroy for ActionIgnoreArgs<ReturnActionImpl<T, U>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ActionIgnoreArgs<ReturnActionImpl<T, U>>) {
        ActionIgnoreArgs::<ReturnActionImpl<T, U>>::destroy(&*this)
    }
}

#[cfg(not(feature = "libv8.so"))]
impl Action<function_3<usize>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init<G: Copy, T: Copy>(&self, g: T, p2: false_type)
    where
        G: rt::Destroy + NewMoveActionAdaptor<T>,
        __policy_func<unsafe fn(*const __policy_storage) -> usize>: ConstructUsize<G>,
    {
        self.fun.assign_move__2::<G, _>(g);
    }
}

#[cfg(feature = "unittests")]
impl Action<function_17> {
    #[inline]
    pub unsafe fn init<G: Copy>(&self, g: Ptr<G>, p2: false_type)
    where
        __policy_func_74: ConstructAddClosure<G>,
    {
        self.fun.assign_move_2(g);
    }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

pub trait Init<T, G>: Sized {
    unsafe fn init(&self, g: T, p2: false_type);
}

pub trait Eq<_Rp>: Sized {
    unsafe fn eq(__f: Self, p2: Ptr<rt::c_void>) -> bool;
}

pub trait Eq_2: Sized {
    unsafe fn eq(__f: Self, p2: Ptr<rt::c_void>) -> bool;
}

impl<T: Copy, U: Copy> IsDoDefault<()> for Action<function_2<*mut T, U>> {
    #[inline(always)]
    unsafe fn is_do_default(&self) -> bool { Action::<function_2<*mut T, U>>::is_do_default_3(self) }
}

impl<T: Copy, U: Copy> IsDoDefault<U> for Action<function_3<T>> {
    #[inline(always)]
    unsafe fn is_do_default(&self) -> bool { Action::<function_3<T>>::is_do_default::<U>(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(Action<function_6> as IsDoDefault<()>: is_do_default(&self) -> bool = Self::is_do_default::<()>);

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> IsDoDefault<()> for Action<function_4<*mut Isolate, T, U>> {
    #[inline(always)]
    unsafe fn is_do_default(&self) -> bool { Action::<function_4<*mut Isolate, T, U>>::is_do_default_3(self) }
}

impl<T: Copy> IsDoDefault<()> for Action<function<*const __policy_storage, T>> {
    #[inline(always)]
    unsafe fn is_do_default(&self) -> bool { Action::<function<*const __policy_storage, T>>::is_do_default_2(self) }
}

impl<T: Copy, U: Copy> IsDoDefault<()> for Action<function_5<*const __policy_storage, *mut T, U>> {
    #[inline(always)]
    unsafe fn is_do_default(&self) -> bool {
        Action::<function_5<*const __policy_storage, *mut T, U>>::is_do_default_2(self)
    }
}

impl<T: Copy, U: Copy, V: Copy> IsDoDefault<()> for Action<function_7<*mut T, U, V>> {
    #[inline(always)]
    unsafe fn is_do_default(&self) -> bool { Action::<function_7<*mut T, U, V>>::is_do_default_3(self) }
}

#[cfg(feature = "unittests")]
rt::forward!(Action_3 as IsDoDefault<()>: is_do_default(&self) -> bool = Self::is_do_default_fn);

pub trait IsDoDefault<T>: Sized {
    unsafe fn is_do_default(&self) -> bool;
}

pub trait ApplyIsolate<Tuple, T>: Sized {
    unsafe fn apply(f: Self, args: Ptr<Tuple>) -> T;
}

pub trait Apply<Tuple>: Sized {
    unsafe fn apply(f: Self, args: Ptr<Tuple>);
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Perform<tuple_1<Ptr<T>>, U> for Action<function_2<*mut T, U>> {
    #[inline(always)]
    unsafe fn perform(&self, args: tuple_1<Ptr<T>>) -> U {
        Action::<function_2<*mut T, U>>::perform_ptr::<tuple_1<Ptr<T>>, U>(self, args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Perform<TupleIsolateLocal<Local<T>>, Maybe<U>>
    for Action<function_4<*mut Isolate, *mut Local<T>, Maybe<U>>>
{
    #[inline(always)]
    unsafe fn perform(&self, args: TupleIsolateLocal<Local<T>>) -> Maybe<U> {
        Action::<function_4<*mut Isolate, *mut Local<T>, Maybe<U>>>::perform_ptr::<TupleIsolateLocal<Local<T>>, Maybe<U>>(
            self, args,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Action_2 as Perform<TupleIsolateU32, MaybeLocal<SharedArrayBuffer>>: perform(&self, args: TupleIsolateU32) -> MaybeLocal<SharedArrayBuffer> = Self::perform_ptr::<TupleIsolateU32, MaybeLocal<SharedArrayBuffer>>);
#[cfg(feature = "unittests")]
rt::forward!(Action<function_2<*mut FunctionRef<unsafe fn(usize) -> bool>>> as Perform<TupleFnFunctionRef, bool>: perform(&self, args: TupleFnFunctionRef) -> bool = Self::perform_fn);
#[cfg(feature = "unittests")]
rt::forward!(Action<function_3<*const i8>> as Perform<tuple_0, Ptr<i8>>: perform(&self, args: tuple_0) -> Ptr<i8> = Self::perform_fn);

#[cfg(feature = "unittests")]
impl<T: Copy> Perform<tuple_0, optional_2<T>> for Action<function_3<optional_2<T>>> {
    #[inline(always)]
    unsafe fn perform(&self, args: tuple_0) -> optional_2<T> {
        Action::<function_3<optional_2<T>>>::perform_tuple(self, args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Action<function_3<usize>> as Perform<tuple_0, usize>: perform(&self, args: tuple_0) -> usize = Self::perform_tuple);
#[cfg(feature = "unittests")]
rt::forward!(Action<function_6> as PerformF64<tuple_0>: perform(&self, args: tuple_0) = Self::perform_fn);
#[cfg(feature = "unittests")]
rt::forward!(Action<function<*const __policy_storage, i32>> as PerformF64<TupleEmbedderStackState>: perform(&self, args: TupleEmbedderStackState) = Self::perform_tuple::<TupleEmbedderStackState>);
#[cfg(feature = "unittests")]
rt::forward!(Action<function<*const __policy_storage, *mut GCConfig>> as PerformF64<TupleGCConfig>: perform(&self, args: TupleGCConfig) = Self::perform_tuple::<TupleGCConfig>);
#[cfg(feature = "unittests")]
rt::forward!(Action<function<*const __policy_storage, usize>> as PerformF64<tuple_1_3>: perform(&self, args: tuple_1_3) = Self::perform_tuple::<tuple_1_3>);
#[cfg(feature = "unittests")]
rt::forward!(Action<function<*const __policy_storage, f64>> as PerformF64<TupleF64>: perform(&self, args: TupleF64) = Self::perform::<TupleF64>);
#[cfg(feature = "unittests")]
rt::forward!(Action<function<*const __policy_storage, *mut Node>> as PerformF64<tuple_1<Ptr<Node>>>: perform(&self, args: tuple_1<Ptr<Node>>) = Self::perform::<tuple_1<Ptr<Node>>>);
#[cfg(feature = "unittests")]
rt::forward!(Action<function_5<*const __policy_storage, *mut Node, *mut Node>> as PerformF64<tuple_2<Ptr<Node>, Ptr<Node>>>: perform(&self, args: tuple_2<Ptr<Node>, Ptr<Node>>) = Self::perform::<tuple_2<Ptr<Node>, Ptr<Node>>>);
#[cfg(feature = "unittests")]
rt::forward!(Action<function_7<*mut Node, *mut Node, u32>> as PerformF64<tuple<Ptr<Node>, Ptr<Node>, u32>>: perform(&self, args: tuple<Ptr<Node>, Ptr<Node>, u32>) = Self::perform::<tuple<Ptr<Node>, Ptr<Node>, u32>>);
#[cfg(feature = "unittests")]
rt::forward!(Action_3 as PerformF64<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>: perform(&self, args: tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>) = Self::perform::<tuple_4<Ptr<Node>, Ptr<Node>, Ptr<Node>, Ptr<Node>>>);

#[cfg(feature = "unittests")]
impl<G: Copy, T: Copy> Init<Ptr<G>, G> for Action<function_2<*mut Isolate, T>>
where
    function_2<*mut Isolate, T>: rt::Destroy,
    __policy_func<unsafe fn(*const __policy_storage, *mut Isolate) -> T>: ConstructPickRelatedClosure<G>,
{
    #[inline(always)]
    unsafe fn init(&self, g: Ptr<G>, p2: false_type) { Action::<function_2<*mut Isolate, T>>::init::<G>(self, g, p2) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, G: Copy> Init<T, G> for Action<function_3<usize>>
where
    G: rt::Destroy + NewMoveActionAdaptor<T>,
    __policy_func<unsafe fn(*const __policy_storage) -> usize>: ConstructUsize<G>,
{
    #[inline(always)]
    unsafe fn init(&self, g: T, p2: false_type) { Action::<function_3<usize>>::init::<G, T>(self, g, p2) }
}

#[cfg(feature = "unittests")]
impl<G: Copy> Init<Ptr<G>, G> for Action<function_17>
where
    __policy_func_74: ConstructAddClosure<G>,
{
    #[inline(always)]
    unsafe fn init(&self, g: Ptr<G>, p2: false_type) { Action::<function_17>::init::<G>(self, g, p2) }
}

#[cfg(feature = "unittests")]
rt::forward!(Action<function_6> as Init<Ptr<ActionAdaptor<function_6>>, ActionAdaptor<function_6>>: init(&self, g: Ptr<ActionAdaptor<function_6>>, p2: false_type) = Self::init);

#[cfg(feature = "unittests")]
impl<V: Copy, U: Copy, T: Copy> Init<ReturnActionImpl<V, U>, ReturnActionImpl<V, U>>
    for Action<function_4<*mut Isolate, T, U>>
where
    function_4<*mut Isolate, T, U>: rt::Destroy,
    __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>:
        ConstructTestBodyClosureStdFunctionAdaptor<ActionIgnoreArgs<ReturnActionImpl<V, U>>>,
{
    #[inline(always)]
    unsafe fn init(&self, g: ReturnActionImpl<V, U>, p2: false_type) {
        Action::<function_4<*mut Isolate, T, U>>::init_impl::<V>(self, g, p2)
    }
}

pub type ActionIgnoreArgsU32 = ActionIgnoreArgs<ReturnActionImpl<Maybe<u32>, Maybe<u32>>>;

#[cfg(feature = "unittests")]
pub type ActionIgnoreArgsSharedArrayBuffer =
    ActionIgnoreArgs<ReturnActionImpl<Local<SharedArrayBuffer>, MaybeLocal<SharedArrayBuffer>>>;

impl<T: Copy, U: Copy> NewMoveActionAdaptor<ActionIgnoreArgs<ReturnActionImpl<T, U>>>
    for ActionIgnoreArgs<ReturnActionImpl<T, U>>
{
    #[inline(always)]
    unsafe fn new_move(other: Self) -> Self { ActionIgnoreArgs::<ReturnActionImpl<T, U>>::new_move(other) }
}

impl<T: Copy, U: Copy> NewCopyTestBodyClosure for ActionIgnoreArgs<ReturnActionImpl<T, U>> {
    #[inline(always)]
    unsafe fn new_copy(other: Self) -> Self { ActionIgnoreArgs::<ReturnActionImpl<T, U>>::new_copy(other) }
}

/// The general implementation of Return(R). Specializations follow below.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnAction<R> {
    pub value: R,
}

/// Implements the Return(x) action for a mock function that returns type U.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnActionImpl<R, U> {
    pub state: shared_ptr<ImplState<R, U>>,
    pub _of: PhantomData<(R, U)>,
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
pub struct ImplState<R, U> {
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
    ///         EXPECT_CALL(mock, Call(i)).will_once(Return(script[i]));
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
    ///           .will_once(action)
    ///           .will_once(action)
    ///           .will_repeatedly(Return(std::vector<std::string>{}));
    ///
    ///       EXPECT_THAT(mock.AsStdFunction()(),
    ///                   elements_are("taco", "burrito"));
    ///       EXPECT_THAT(mock.AsStdFunction()(),
    ///                   elements_are("taco", "burrito"));
    ///       EXPECT_THAT(mock.AsStdFunction()(), is_empty());
    ///     }
    pub value: U,
}

impl<R: Copy, U: Copy> ReturnActionImpl<R, U> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(input_value: R) -> Self
    where
        unique_ptr<ImplState<R, U>, default_delete<ImplState<R, U>>>: rt::Destroy,
        ImplState<R, U>: Construct<R>,
        __shared_ptr_pointer<
            Ptr<ImplState<R, U>>,
            shared_ptr_shared_ptr_default_delete<ImplState<R, U>, ImplState<R, U>>,
            allocator<ImplState<R, U>>,
        >: NewWithCardinalityInterface<
                ImplState<R, U>,
                shared_ptr_shared_ptr_default_delete<ImplState<R, U>, ImplState<R, U>>,
            >,
    {
        let p = rt::operator_new(size_of::<ImplState<R, U>>()).cast::<ImplState<R, U>>();
        <ImplState<R, U> as Construct<R>>::construct(&p, input_value);
        Self {
            state: <shared_ptr<ImplState<R, U>>>::with_ptr::<
                shared_ptr_shared_ptr_default_delete<ImplState<R, U>, ImplState<R, U>>,
            >(p),
            _of: PhantomData,
        }
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(self) -> U { self.state.value }

    #[inline]
    pub unsafe fn new_move(other: Self) -> Self { Self { state: shared_ptr::new_copy(other.state), _of: PhantomData } }

    #[inline]
    pub unsafe fn new_copy(other: Self) -> Self { Self { state: shared_ptr::new_copy(other.state), _of: PhantomData } }

    #[inline]
    pub unsafe fn destroy(&self) { self.state.destroy(); }
}

impl<R: Copy, U: Copy> rt::Destroy for ReturnActionImpl<R, U> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnActionImpl<R, U>) { ReturnActionImpl::<R, U>::destroy(&*this) }
}

/// Implements the Return(x) action for a mock function that returns type U,
/// but is only executed at most once. This allows us to store the original
/// value and move construct the return value type on the first (and only)
/// call.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnceImpl<R, U> {
    /// Move the input value to the heap and make it copyable.
    pub input_value: shared_ptr<R>,
    pub _of: PhantomData<(R, U)>,
}

impl<R: Copy, U: Copy> OnceImpl<R, U> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(input_value: R) -> Self
    where
        unique_ptr<R, default_delete<R>>: rt::Destroy,
        __shared_ptr_pointer<Ptr<R>, shared_ptr_shared_ptr_default_delete<R, R>, allocator<R>>:
            NewWithCardinalityInterface<R, shared_ptr_shared_ptr_default_delete<R, R>>,
    {
        Self {
            input_value: <shared_ptr<R>>::with_ptr::<shared_ptr_shared_ptr_default_delete<R, R>>(rt::new_at(
                rt::operator_new(size_of::<R>()).cast::<R>(),
                input_value,
            )),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Self) -> Self {
        Self { input_value: shared_ptr::new_copy(other.input_value), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.input_value.destroy(); }
}

impl<R: Copy> OnceImpl<R, R> {
    #[inline]
    pub unsafe fn call(&self) -> R { *self.input_value.deref() }
}

impl<R: Copy, U: Copy> rt::Destroy for OnceImpl<R, U> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceImpl<R, U>) { OnceImpl::<R, U>::destroy(&*this) }
}

impl<R: Copy> ReturnAction<R> {
    #[inline]
    pub unsafe fn new(value: R) -> Self { Self { value } }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_once_action<U: Copy, T: Copy>(&self, ret: Ptr<OnceAction<T>>)
    where
        unique_ptr<R, default_delete<R>>: rt::Destroy,
        OnceAction<T>: ConstructWithCallable<R, U, OnceImpl<R, U>>,
        __shared_ptr_pointer<Ptr<R>, shared_ptr_shared_ptr_default_delete<R, R>, allocator<R>>:
            NewWithCardinalityInterface<R, shared_ptr_shared_ptr_default_delete<R, R>>,
    {
        // NOLINT
        <OnceAction<T> as ConstructWithCallable<R, U, OnceImpl<R, U>>>::construct(
            &ret,
            rt::scoped(OnceImpl::<R, U>::new(self.value)).0,
        );
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_action<U: Copy, T: Copy>(&self, ret: Ptr<Action<T>>)
    where
        unique_ptr<ImplState<R, U>, default_delete<ImplState<R, U>>>: rt::Destroy,
        T: New,
        Action<T>: Init<ReturnActionImpl<R, U>, ReturnActionImpl<R, U>>,
        ImplState<R, U>: Construct<R>,
        __shared_ptr_pointer<
            Ptr<ImplState<R, U>>,
            shared_ptr_shared_ptr_default_delete<ImplState<R, U>, ImplState<R, U>>,
            allocator<ImplState<R, U>>,
        >: NewWithCardinalityInterface<
                ImplState<R, U>,
                shared_ptr_shared_ptr_default_delete<ImplState<R, U>, ImplState<R, U>>,
            >,
    {
        // NOLINT
        ret.construct::<ReturnActionImpl<R, U>, ReturnActionImpl<R, U>>(
            rt::scoped(ReturnActionImpl::<R, U>::new(self.value)).0,
        );
    }
}

pub trait ConstructWithCallable<T, U, Callable>: Sized {
    unsafe fn construct(&self, callable: Callable);
}

impl<R: Copy, U: Copy> NewMoveActionAdaptor<ReturnActionImpl<R, U>> for ReturnActionImpl<R, U> {
    #[inline(always)]
    unsafe fn new_move(other: Self) -> Self { ReturnActionImpl::<R, U>::new_move(other) }
}

impl<R: Copy, U: Copy> NewCopyTestBodyClosure for ReturnActionImpl<R, U> {
    #[inline(always)]
    unsafe fn new_copy(other: Self) -> Self { ReturnActionImpl::<R, U>::new_copy(other) }
}

pub trait Construct<R>: Sized {
    unsafe fn construct(&self, input_value_in: R);
}

#[cfg(feature = "unittests")]
rt::forward!(ImplState<i32, usize> as Construct<i32>: construct(&self, input_value_in: i32) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(ImplState<Local<SharedArrayBuffer>, MaybeLocal<SharedArrayBuffer>> as Construct<Local<SharedArrayBuffer>>: construct(&self, input_value_in: Local<SharedArrayBuffer>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(ImplState<Maybe<u32>, Maybe<u32>> as Construct<Maybe<u32>>: construct(&self, input_value_in: Maybe<u32>) = Self::construct);

impl<R: Copy, U: Copy> NewWithZone<OnceImpl<R, U>, false, (), (), (), false> for OnceImpl<R, U> {
    #[inline(always)]
    unsafe fn new(other: Self) -> Self { OnceImpl::<R, U>::new_move(other) }
}

/// Implements the polymorphic do_default() action.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoDefaultAction {
    pub _empty: u8,
}

impl DoDefaultAction {
    /// This template type conversion operator allows do_default() to be
    /// used in any function.
    /// NOLINT
    #[inline]
    pub unsafe fn to_action<T: Copy>(self, ret: Ptr<Action<T>>)
    where
        T: New,
    {
        *ret.m() = Action::<T>::new();
    }
}

/// Creates an action that returns a value.
///
/// The returned type can be used with a mock function returning a non-void,
/// non-reference type U as follows:
///
///  *  If R is convertible to U and U is move-constructible, then the action can
///     be used with will_once.
///
///  *  If const R& is convertible to U and U is copy-constructible, then the
///     action can be used with both will_once and will_repeatedly.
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
///     EXPECT_CALL(mock, Call).will_once(Return(std::string("taco")));
///     const std::string_view result = mock.AsStdFunction()();
///     EXPECT_EQ("taco", result);
pub unsafe fn return_<R: Copy>(value: R) -> ReturnAction<R> { ReturnAction::new(value) }

/// Creates an action that does the default action for the give mock function.
#[inline]
pub unsafe fn do_default() -> DoDefaultAction { rt::zeroed!(DoDefaultAction) }

#[cfg(feature = "libv8.so")]
#[path = "../../../../../../embed/third_party/googletest/src/googlemock/include/gmock/gmock_actions.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
