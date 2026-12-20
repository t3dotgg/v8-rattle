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

use crate::include::v8_maybe::{Dtor, Maybe, NewWithZone};
use crate::lib::functional::{
    NewCopyTestBodyClosure, NewMoveActionAdaptor, ToBool, __policy_func, __policy_storage, eq, function, function_2,
    function_3,
};
use crate::lib::memory::{shared_ptr, unique_ptr};
use crate::lib::optional::optional;
use crate::lib::type_traits::{Call_4, false_type};
use std::ptr;
use std::marker::PhantomData;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders;
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::{
    ActionAdaptor, Perform, PerformF64,
};
#[cfg(feature = "testing")]
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::illegal_do_default;
#[cfg(feature = "unittests")]
use crate::lib::tuple::TupleIsolateLocal;
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::lib::tuple::{
    TupleEmbedderStackState, TupleF64, TupleFnFunctionRef, TupleGCConfig, TupleIsolateU32,
};
#[cfg(feature = "unittests")]
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::gmock_actions::BuiltInDefaultValuePtr;
#[cfg(feature = "unittests")]
use crate::test_::unittests::libplatform::default_platform_unittest::DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure;
#[cfg(feature = "unittests")]
use crate::test_::unittests::objects::value_serializer_unittest::ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::algorithm::CallWithLhs;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::functional::{
    ConstructTestBodyClosureStdFunctionAdaptor, ConstructTestBodyClosureStdFunctionAdaptor_2, New_2, New_5, function_4,
    function_5, function_6, function_7, function_9,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::{
    ConstructWithStringAndValue, NewWithCardinalityInterface, __allocation_guard, __shared_ptr_emplace,
    __shared_ptr_pointer, allocator, default_delete, shared_ptr_shared_ptr_default_delete,
};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::tuple::{tuple, tuple_0, tuple_1_2, tuple_1_4, tuple_2, tuple_4};
#[cfg(not(feature = "libv8.so"))]
use crate::lib::type_traits::{CallWithI8, Call_6};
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
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::apply_tuple_4;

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

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy> BuiltInDefaultValueGetter<MaybeLocal<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn get() -> MaybeLocal<T> { MaybeLocal::new() }
}

#[cfg(feature = "unittests")]
rt::forward!(BuiltInDefaultValueGetter<optional<EmbedderStackState>> as Get<optional<EmbedderStackState>>: get() -> optional<EmbedderStackState> = Self::get);
#[cfg(feature = "unittests")]
rt::forward!(BuiltInDefaultValueGetter<optional<i32>> as Get<optional<i32>>: get() -> optional<i32> = Self::get);

#[cfg(feature = "unittests")]
impl<T: Copy> Get<MaybeLocal<T>> for BuiltInDefaultValueGetter<MaybeLocal<T>> {
    #[inline(always)]
    unsafe fn get() -> MaybeLocal<T> { BuiltInDefaultValueGetter::<MaybeLocal<T>>::get() }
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
        BuiltInDefaultValueGetter<T>: Get<T>,
    {
        <BuiltInDefaultValueGetter<T> as Get<T>>::get()
    }
}

impl<T: Copy> Exists for BuiltInDefaultValue<T> {
    #[inline(always)]
    unsafe fn exists() -> bool { BuiltInDefaultValue::<T>::exists() }
}

pub trait Get<T>: Sized {
    unsafe fn get() -> T;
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

impl<T: Copy> OnceAction<T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        <T as Dtor<(), (), (), 0, 0, 0>>::dtor(&raw mut (*this).function);
    }

    /// Construct from a callable that is directly compatible with our mocked
    /// signature: it accepts our function type's arguments and returns something
    /// convertible to our result type.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct<Callable: Copy, U: Copy>(this: *mut Self, callable: U)
    where
        __allocation_guard<allocator<__shared_ptr_emplace<Callable>>, __shared_ptr_emplace<Callable>>: rt::Destroy,
        T: Construct<StdFunctionAdaptor<Callable>>,
        __shared_ptr_emplace<Callable>: ConstructWithStringAndValue<Callable, U, Callable>,
    {
        <T as Construct<StdFunctionAdaptor<Callable>>>::construct(
            &raw mut (*this).function,
            StdFunctionAdaptor::<Callable>::new::<U>(CallableTag::<Callable> { _empty: 0, _of: PhantomData }, callable),
        );
    }

    /// As above, but for a callable that ignores the mocked function's arguments.
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_once_impl<U: Copy>(this: *mut Self, callable: OnceImpl<U, U>)
    where
        __allocation_guard<
            allocator<__shared_ptr_emplace<OnceActionIgnoreIncomingArguments<OnceImpl<U, U>>>>,
            __shared_ptr_emplace<OnceActionIgnoreIncomingArguments<OnceImpl<U, U>>>,
        >: rt::Destroy,
        T: Construct<StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<U, U>>>>,
        __shared_ptr_emplace<OnceActionIgnoreIncomingArguments<OnceImpl<U, U>>>: ConstructWithStringAndValue<
                OnceActionIgnoreIncomingArguments<OnceImpl<U, U>>,
                OnceActionIgnoreIncomingArguments<OnceImpl<U, U>>,
                OnceActionIgnoreIncomingArguments<OnceImpl<U, U>>,
            >,
    {
        Self::construct::<
            OnceActionIgnoreIncomingArguments<OnceImpl<U, U>>,
            OnceActionIgnoreIncomingArguments<OnceImpl<U, U>>,
        >(
            this,
            rt::scoped(OnceActionIgnoreIncomingArguments::<OnceImpl<U, U>> { callable: OnceImpl::new_move(callable) })
                .0,
        );
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self
    where
        T: NewWithZone<*mut T, (), false, (), (), false>,
    {
        Self { function: <T as NewWithZone<*mut T, (), false, (), (), false>>::new(&raw mut (*other).function) }
    }
}

#[cfg(feature = "unittests")]
pub type OnceAction_2 = OnceAction<function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>>;

impl<T: Copy> Dtor<(), (), (), 0, 0, 0> for OnceAction<T>
where
    T: Dtor<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { OnceAction::<T>::destroy(this) }
}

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
        __shared_ptr_emplace<Callable>: ConstructWithStringAndValue<Callable, T, Callable>,
    {
        Self { callable: make_shared_with_arg::<_, Callable, _>(callable), _of: PhantomData }
    }

    /// Rather than explicitly returning Result, we return whatever the wrapped
    /// callable returns. This allows for compatibility with existing uses like
    /// the following, when the mocked function returns void:
    ///
    ///     EXPECT_CALL(mock_fn, Call)
    ///         .will_once([&] {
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
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call_isolate<T: Copy>(self, args: *mut Isolate) -> T
    where
        Callable: Call<T>,
    {
        <Callable as Call<T>>::call(self.callable.deref(), args)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call<ArgRefs1: Copy, T: Copy>(self, args: *mut Isolate, args_2: ArgRefs1) -> T
    where
        Callable: CallWithObject<ArgRefs1, T>,
    {
        <Callable as CallWithObject<ArgRefs1, T>>::call(self.callable.deref(), args, args_2)
    }

    #[inline]
    pub unsafe fn new_copy(other: Self) -> Self {
        Self { callable: shared_ptr::new_copy(other.callable), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { callable: <shared_ptr<Callable>>::new_move(&raw mut (*other).callable), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { shared_ptr::destroy(&raw mut (*this).callable); }
}

impl<Callable: Copy> rt::Destroy for StdFunctionAdaptor<Callable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut StdFunctionAdaptor<Callable>) { StdFunctionAdaptor::destroy(this) }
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
        OnceActionIgnoreIncomingArguments::destroy(this)
    }
}

impl<T: Copy, U: Copy> OnceAction<function_3<*mut T, U>> {
    /// Invoke the underlying action callable with which we were constructed,
    /// handing it the supplied arguments.
    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut T) -> U { function_3::call(&raw const (*this).function, args) }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> OnceAction<function_4<*mut Isolate, *mut Local<T>, Maybe<U>>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut Isolate, args_2: Local<T>) -> Maybe<U> {
        function_4::call_3(&raw const (*this).function, args, args_2)
    }
}

impl<T: Copy> OnceActionIgnoreIncomingArguments<OnceImpl<T, T>> {
    #[inline]
    pub unsafe fn new_move(other: Self) -> Self { Self { callable: OnceImpl::new_move(other.callable) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OnceImpl::destroy(&raw mut (*this).callable); }
}

impl<T: Copy> rt::Destroy for OnceAction<T>
where
    T: Dtor<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction<T>) { OnceAction::<T>::destroy(this) }
}

pub trait Construct<_Fp>: Sized {
    unsafe fn construct(this: *mut Self, __f: _Fp);
}

impl<T: Copy> NewWithZone<*mut OnceAction<T>, (), false, (), (), false> for OnceAction<T>
where
    T: NewWithZone<*mut T, (), false, (), (), false>,
{
    #[inline(always)]
    unsafe fn new(other: *mut Self) -> Self { OnceAction::<T>::new_move(other) }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> gmock_spec_builders::Call<Local<T>, Maybe<U>>
    for OnceAction<function_4<*mut Isolate, *mut Local<T>, Maybe<U>>>
{
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: *mut Isolate, args_2: Local<T>) -> Maybe<U> {
        OnceAction::<function_4<*mut Isolate, *mut Local<T>, Maybe<U>>>::call(this, args, args_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(OnceAction_2 as gmock_spec_builders::Call<u32, MaybeLocal<SharedArrayBuffer>>: call(this: *mut Self, args: *mut Isolate, args_2: u32) -> MaybeLocal<SharedArrayBuffer> = Self::call);

impl<Callable: Copy> NewCopyTestBodyClosure for StdFunctionAdaptor<Callable> {
    #[inline(always)]
    unsafe fn new_copy(other: Self) -> Self { StdFunctionAdaptor::<Callable>::new_copy(other) }
}

impl<Callable: Copy> Dtor<(), (), (), 0, 0, 0> for StdFunctionAdaptor<Callable> {
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { StdFunctionAdaptor::<Callable>::destroy(this) }
}

#[cfg(feature = "unittests")]
pub trait CallWithObject<T, U>: Sized {
    unsafe fn call(this: *const Self, p1: *mut Isolate, object: T) -> U;
}

#[cfg(feature = "unittests")]
pub trait Call<T>: Sized {
    unsafe fn call(this: *const Self, isolate: *mut Isolate) -> T;
}

#[cfg(feature = "unittests")]
impl<T: Copy, Callable: Copy> CallWithI8<*mut Isolate, T, *mut Isolate> for StdFunctionAdaptor<Callable>
where
    Callable: Call<T>,
{
    #[inline(always)]
    unsafe fn call(this: Self, args: *mut Isolate) -> T {
        StdFunctionAdaptor::<Callable>::call_isolate::<T>(this, args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<OnceImpl<i32, usize>> as Call_4<usize>: call(this: Self) -> usize = Self::call_fn);

#[cfg(feature = "unittests")]
impl<T: Copy> CallWithLhs<*mut Isolate, Local<Object>, Maybe<bool>, *mut Isolate, Local<Object>>
    for StdFunctionAdaptor<T>
where
    T: CallWithObject<Local<Object>, Maybe<bool>>,
{
    #[inline(always)]
    unsafe fn call(this: Self, args: *mut Isolate, args_2: Local<Object>) -> Maybe<bool> {
        StdFunctionAdaptor::<T>::call::<Local<Object>, Maybe<bool>>(this, args, args_2)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<ValueSerializerTestWithSharedArrayBufferCloneSharedArrayBufferCloneErrorCanInvokeApiConstructorTestTestBodyClosure> as CallWithLhs<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>, *mut Isolate, u32>: call(this: Self, args: *mut Isolate, args_2: u32) -> MaybeLocal<SharedArrayBuffer> = Self::call::<u32, MaybeLocal<SharedArrayBuffer>>);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsU32> as CallWithLhs<*mut *mut Isolate, *mut Local<SharedArrayBuffer>, Maybe<u32>, *mut Isolate, Local<SharedArrayBuffer>>: call(this: Self, args: *mut *mut Isolate, args_2: *mut Local<SharedArrayBuffer>) -> Maybe<u32> = Self::call_shared_array_buffer);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<Reduction, Reduction>>> as CallWithI8<*mut *mut Node, Reduction, *mut Node>: call(this: Self, args: *mut *mut Node) -> Reduction = Self::call_reduction);
#[cfg(feature = "unittests")]
rt::forward!(StdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure> as Call_6: call(this: Self) = Self::call_fn);

pub type OnceActionIgnoreIncomingArgumentsU32 = OnceActionIgnoreIncomingArguments<OnceImpl<Maybe<u32>, Maybe<u32>>>;

impl<T: Copy> NewWithZone<OnceActionIgnoreIncomingArguments<OnceImpl<T, T>>, (), false, (), (), false>
    for OnceActionIgnoreIncomingArguments<OnceImpl<T, T>>
{
    #[inline(always)]
    unsafe fn new(other: Self) -> Self { OnceActionIgnoreIncomingArguments::<OnceImpl<T, T>>::new_move(other) }
}

impl<T: Copy> Dtor<(), (), (), 0, 0, 0> for OnceActionIgnoreIncomingArguments<OnceImpl<T, T>> {
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { OnceActionIgnoreIncomingArguments::<OnceImpl<T, T>>::destroy(this) }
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
    pub vptr: *const rt::Table,
    pub _of: PhantomData<T>,
}

impl<T: Copy> ValueProducer<T> {
    #[inline(always)]
    pub unsafe fn produce(this: *mut Self) -> T { ((**(this as *const *const ValueProducerVtable<T>)).produce)(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueProducerVtable<T> {
    pub destroy: unsafe fn(*mut ValueProducer<T>),
    pub delete: unsafe fn(*mut ValueProducer<T>),
    pub produce: unsafe fn(*mut ValueProducer<T>) -> T,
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
rt::forward!(DefaultValue<*const i8> as IsSet: is_set() -> bool = Self::is_set);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<optional<EmbedderStackState>> as IsSet: is_set() -> bool = Self::is_set);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<optional<i32>> as IsSet: is_set() -> bool = Self::is_set);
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
rt::forward!(DefaultValue<bool> as gmock_spec_builders::Get<bool>: get() -> bool = Self::get);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<*const i8> as gmock_spec_builders::Get<*const i8>: get() -> *const i8 = Self::get);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<optional<EmbedderStackState>> as gmock_spec_builders::Get<optional<EmbedderStackState>>: get() -> optional<EmbedderStackState> = Self::get);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<optional<i32>> as gmock_spec_builders::Get<optional<i32>>: get() -> optional<i32> = Self::get);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<usize> as gmock_spec_builders::Get<usize>: get() -> usize = Self::get);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<Maybe<bool>> as gmock_spec_builders::Get<Maybe<bool>>: get() -> Maybe<bool> = Self::get);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<Maybe<u32>> as gmock_spec_builders::Get<Maybe<u32>>: get() -> Maybe<u32> = Self::get);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<MaybeLocal<Object>> as gmock_spec_builders::Get<MaybeLocal<Object>>: get() -> MaybeLocal<Object> = Self::get);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<MaybeLocal<SharedArrayBuffer>> as gmock_spec_builders::Get<MaybeLocal<SharedArrayBuffer>>: get() -> MaybeLocal<SharedArrayBuffer> = Self::get);
#[cfg(feature = "unittests")]
rt::forward!(DefaultValue<Reduction> as gmock_spec_builders::Get<Reduction>: get() -> Reduction = Self::get);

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
    pub unsafe fn new_copy(other: *const Self) -> Self
    where
        T: NewWithZone<*const T, (), false, (), (), false>,
    {
        Self { fun: <T as NewWithZone<*const T, (), false, (), (), false>>::new(&raw const (*other).fun) }
    }

    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self
    where
        T: NewWithZone<*mut T, (), false, (), (), false>,
    {
        Self { fun: <T as NewWithZone<*mut T, (), false, (), (), false>>::new(&raw mut (*other).fun) }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, other: *const Self) -> *mut Self
    where
        T: AssignFn,
    {
        <T as AssignFn>::assign(&raw mut (*this).fun, &raw const (*other).fun);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Dtor<(), (), (), 0, 0, 0>,
    {
        <T as Dtor<(), (), (), 0, 0, 0>>::dtor(&raw mut (*this).fun);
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
    pub unsafe fn construct<G: Copy, U: Copy>(this: *mut Self, fun: U)
    where
        T: New + Assign<U, G>,
    {
        (*this).fun = <T as New>::new();
        // NOLINT
        Self::init::<G, U>(this, fun, false_type { _empty: 0, _of: PhantomData });
    }

    /// Returns true if and only if this is the do_default() action.
    #[inline]
    pub unsafe fn is_do_default(this: *const Self) -> bool
    where
        T: ToBool,
    {
        eq(&raw const (*this).fun, ptr::null_mut())
    }

    /// Performs the action.  Note that this method is const even though
    /// the corresponding method in ActionInterface is not.  The reason
    /// is that a const Action<F> means that it cannot be re-bound to
    /// another concrete action, not that the concrete action it binds to
    /// cannot change state.  (Think of the difference between a const
    /// pointer and a pointer to const.)
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_ptr<U: Copy, V: Copy>(this: *const Self, mut args: U) -> V
    where
        T: ToBool,
        *const T: ApplyIsolate<U, V>,
    {
        if Self::is_do_default(this) {
            illegal_do_default(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        <*const T as ApplyIsolate<U, V>>::apply(&raw const (*this).fun, &raw mut args)
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform<U: Copy>(this: *const Self, mut args: U)
    where
        T: ToBool,
        *const T: Apply<U>,
    {
        if Self::is_do_default(this) {
            illegal_do_default(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        <*const T as Apply<U>>::apply(&raw const (*this).fun, &raw mut args);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_unique_ptr<U: Copy>(this: *const Self, mut args: U)
    where
        U: rt::Destroy,
        T: ToBool,
        *const T: Apply<U>,
    {
        let _args = rt::guard(&raw mut args);
        if Self::is_do_default(this) {
            illegal_do_default(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        <*const T as Apply<U>>::apply(&raw const (*this).fun, &raw mut args);
    }

    #[inline]
    pub unsafe fn init<G: Copy, U: Copy>(this: *mut Self, g: U, p2: false_type)
    where
        T: Assign<U, G>,
    {
        <T as Assign<U, G>>::assign(&raw mut (*this).fun, g);
    }
}

#[cfg(feature = "unittests")]
pub type Action_2 = Action<function_4<*mut Isolate, u32, MaybeLocal<SharedArrayBuffer>>>;

#[cfg(feature = "unittests")]
pub type Action_3 = Action<function_9<*mut Node, *mut Node, *mut Node, *mut Node>>;

pub trait AssignFn: Sized {
    unsafe fn assign(this: *mut Self, __f: *const Self) -> *mut Self;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ActionIgnoreArgs<FunctionImpl> {
    pub function_impl: FunctionImpl,
}

impl<T: Copy, U: Copy> ActionIgnoreArgs<ReturnActionImpl<T, U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn call<InArgs1: Copy>(this: *mut Self, p1: *const *mut Isolate, p2: *const InArgs1) -> U {
        (*this).function_impl.call()
    }

    #[inline]
    pub unsafe fn new_move(other: Self) -> Self {
        Self { function_impl: ReturnActionImpl::new_move(other.function_impl) }
    }

    #[inline]
    pub unsafe fn new_copy(other: Self) -> Self {
        Self { function_impl: ReturnActionImpl::new_copy(other.function_impl) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReturnActionImpl::destroy(&raw mut (*this).function_impl); }
}

impl<T: Copy, U: Copy> rt::Destroy for ActionIgnoreArgs<ReturnActionImpl<T, U>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ActionIgnoreArgs<ReturnActionImpl<T, U>>) { ActionIgnoreArgs::destroy(this) }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy, U: Copy> Action<function_3<*mut T, U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_action_adaptor(this: *mut Self, fun: *mut ActionAdaptor<function_3<*mut T, U>>)
    where
        function_3<*mut T, U>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut T) -> U>:
            New_2 + ConstructTestBodyClosureStdFunctionAdaptor_2<ActionAdaptor<function_3<*mut T, U>>>,
    {
        (*this).fun = function_3::<*mut T, U>::new();
        // NOLINT
        Self::init_action_adaptor(this, fun, false_type { _empty: 0, _of: PhantomData });
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_action_adaptor(this: *mut Self, g: *mut ActionAdaptor<function_3<*mut T, U>>, p2: false_type)
    where
        function_3<*mut T, U>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut T) -> U>:
            ConstructTestBodyClosureStdFunctionAdaptor_2<ActionAdaptor<function_3<*mut T, U>>>,
    {
        function_3::<*mut T, U>::assign_move_action_adaptor(&raw mut (*this).fun, g);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[cfg(feature = "v8")]
impl<T: Copy, U: Copy> Action<function_4<*mut Isolate, T, U>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_action_adaptor(
        this: *mut Self,
        fun: *mut ActionAdaptor<function_4<*mut Isolate, T, U>>,
    ) where
        function_4<*mut Isolate, T, U>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>:
            New_5 + ConstructTestBodyClosureStdFunctionAdaptor<ActionAdaptor<function_4<*mut Isolate, T, U>>>,
    {
        (*this).fun = function_4::<*mut Isolate, T, U>::new();
        // NOLINT
        Self::init_action_adaptor(this, fun, false_type { _empty: 0, _of: PhantomData });
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn construct_from_impl<V: Copy>(this: *mut Self, fun: ReturnActionImpl<V, U>)
    where
        function_4<*mut Isolate, T, U>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>:
            New_5 + ConstructTestBodyClosureStdFunctionAdaptor<ActionIgnoreArgs<ReturnActionImpl<V, U>>>,
    {
        (*this).fun = function_4::<*mut Isolate, T, U>::new();
        // NOLINT
        Self::init_impl::<V>(this, fun, false_type { _empty: 0, _of: PhantomData });
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_action_adaptor(
        this: *mut Self,
        g: *mut ActionAdaptor<function_4<*mut Isolate, T, U>>,
        p2: false_type,
    ) where
        function_4<*mut Isolate, T, U>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>:
            ConstructTestBodyClosureStdFunctionAdaptor<ActionAdaptor<function_4<*mut Isolate, T, U>>>,
    {
        function_4::<*mut Isolate, T, U>::assign_move::<
            ActionAdaptor<function_4<*mut Isolate, T, U>>,
            *mut ActionAdaptor<function_4<*mut Isolate, T, U>>,
        >(&raw mut (*this).fun, g);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn init_impl<V: Copy>(this: *mut Self, g: ReturnActionImpl<V, U>, p2: false_type)
    where
        function_4<*mut Isolate, T, U>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>:
            ConstructTestBodyClosureStdFunctionAdaptor<ActionIgnoreArgs<ReturnActionImpl<V, U>>>,
    {
        function_4::<*mut Isolate, T, U>::assign_move::<
            ActionIgnoreArgs<ReturnActionImpl<V, U>>,
            ActionIgnoreArgs<ReturnActionImpl<V, U>>,
        >(
            &raw mut (*this).fun,
            rt::scoped(ActionIgnoreArgs::<ReturnActionImpl<V, U>> { function_impl: ReturnActionImpl::new_move(g) }).0,
        );
    }
}

#[cfg(not(feature = "libv8.so"))]
impl<T: Copy> Action<function_2<T>> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn perform_tuple(this: *const Self, args: tuple_0) -> T {
        if Self::is_do_default(this) {
            illegal_do_default(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        apply_tuple_4(&raw const (*this).fun, args)
    }
}

impl<T: Copy> rt::Destroy for Action<T>
where
    T: Dtor<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<T>) { Action::<T>::destroy(this) }
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

pub trait ApplyIsolate<Tuple, T>: Sized {
    unsafe fn apply(f: Self, args: *mut Tuple) -> T;
}

pub trait Apply<Tuple>: Sized {
    unsafe fn apply(f: Self, args: *mut Tuple);
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Perform<tuple_1_2<*mut T>, U> for Action<function_3<*mut T, U>> {
    #[inline(always)]
    unsafe fn perform(this: *const Self, args: tuple_1_2<*mut T>) -> U {
        Action::<function_3<*mut T, U>>::perform_ptr::<tuple_1_2<*mut T>, U>(this, args)
    }
}

#[cfg(feature = "unittests")]
impl<T: Copy, U: Copy> Perform<TupleIsolateLocal<Local<T>>, Maybe<U>>
    for Action<function_4<*mut Isolate, *mut Local<T>, Maybe<U>>>
{
    #[inline(always)]
    unsafe fn perform(this: *const Self, args: TupleIsolateLocal<Local<T>>) -> Maybe<U> {
        Action::<function_4<*mut Isolate, *mut Local<T>, Maybe<U>>>::perform_ptr::<TupleIsolateLocal<Local<T>>, Maybe<U>>(
            this, args,
        )
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Action_2 as Perform<TupleIsolateU32, MaybeLocal<SharedArrayBuffer>>: perform(this: *const Self, args: TupleIsolateU32) -> MaybeLocal<SharedArrayBuffer> = Self::perform_ptr::<TupleIsolateU32, MaybeLocal<SharedArrayBuffer>>);
#[cfg(feature = "unittests")]
rt::forward!(Action<function_3<*mut FunctionRef<unsafe fn(usize) -> bool>>> as Perform<TupleFnFunctionRef, bool>: perform(this: *const Self, args: TupleFnFunctionRef) -> bool = Self::perform_fn);
#[cfg(feature = "unittests")]
rt::forward!(Action<function_2<*const i8>> as Perform<tuple_0, *const i8>: perform(this: *const Self, args: tuple_0) -> *const i8 = Self::perform_tuple_2);

#[cfg(feature = "unittests")]
impl<T: Copy> Perform<tuple_0, optional<T>> for Action<function_2<optional<T>>> {
    #[inline(always)]
    unsafe fn perform(this: *const Self, args: tuple_0) -> optional<T> {
        Action::<function_2<optional<T>>>::perform_tuple(this, args)
    }
}

#[cfg(feature = "unittests")]
rt::forward!(Action<function_2<usize>> as Perform<tuple_0, usize>: perform(this: *const Self, args: tuple_0) -> usize = Self::perform_tuple);
#[cfg(feature = "unittests")]
rt::forward!(Action<function_6> as PerformF64<tuple_0>: perform(this: *const Self, args: tuple_0) = Self::perform_tuple);
#[cfg(feature = "unittests")]
rt::forward!(Action<function<*const __policy_storage, i32>> as PerformF64<TupleEmbedderStackState>: perform(this: *const Self, args: TupleEmbedderStackState) = Self::perform_embedder_stack_state);
#[cfg(feature = "unittests")]
rt::forward!(Action<function<*const __policy_storage, *mut GCConfig>> as PerformF64<TupleGCConfig>: perform(this: *const Self, args: TupleGCConfig) = Self::perform_gc_config);
#[cfg(feature = "unittests")]
rt::forward!(Action<function<*const __policy_storage, f64>> as PerformF64<TupleF64>: perform(this: *const Self, args: TupleF64) = Self::perform::<TupleF64>);
#[cfg(feature = "unittests")]
rt::forward!(Action<function<*const __policy_storage, *mut Node>> as PerformF64<tuple_1_2<*mut Node>>: perform(this: *const Self, args: tuple_1_2<*mut Node>) = Self::perform::<tuple_1_2<*mut Node>>);
#[cfg(feature = "unittests")]
rt::forward!(Action<function_5<*const __policy_storage, *mut Node, *mut Node>> as PerformF64<tuple_2<*mut Node, *mut Node>>: perform(this: *const Self, args: tuple_2<*mut Node, *mut Node>) = Self::perform::<tuple_2<*mut Node, *mut Node>>);
#[cfg(feature = "unittests")]
rt::forward!(Action<function_7<*mut Node, *mut Node, u32>> as PerformF64<tuple<*mut Node, *mut Node, u32>>: perform(this: *const Self, args: tuple<*mut Node, *mut Node, u32>) = Self::perform::<tuple<*mut Node, *mut Node, u32>>);
#[cfg(feature = "unittests")]
rt::forward!(Action_3 as PerformF64<tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>>: perform(this: *const Self, args: tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>) = Self::perform::<tuple_4<*mut Node, *mut Node, *mut Node, *mut Node>>);
#[cfg(feature = "unittests")]
rt::forward!(Action<function<*const __policy_storage, usize>> as PerformF64<tuple_1_4>: perform(this: *const Self, args: tuple_1_4) = Self::perform_usize);

pub trait Assign<T, _Fp>: Sized {
    unsafe fn assign(this: *mut Self, __f: T) -> *mut Self;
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

impl<T: Copy, U: Copy> Dtor<(), (), (), 0, 0, 0> for ActionIgnoreArgs<ReturnActionImpl<T, U>> {
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { ActionIgnoreArgs::<ReturnActionImpl<T, U>>::destroy(this) }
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
    ///       EXPECT_THAT(mock.AsStdFunction()(), IsEmpty());
    ///     }
    pub value: U,
}

impl<R: Copy, U: Copy> ReturnActionImpl<R, U> {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn new(input_value: R) -> Self
    where
        unique_ptr<ImplState<R, U>, default_delete<ImplState<R, U>>>: rt::Destroy,
        ImplState<R, U>: ConstructWithInputValueIn<R>,
        __shared_ptr_pointer<
            *mut ImplState<R, U>,
            shared_ptr_shared_ptr_default_delete<ImplState<R, U>, ImplState<R, U>>,
            allocator<ImplState<R, U>>,
        >: NewWithCardinalityInterface<
                *mut ImplState<R, U>,
                shared_ptr_shared_ptr_default_delete<ImplState<R, U>, ImplState<R, U>>,
                ImplState<R, U>,
            >,
    {
        let p = rt::operator_new(size_of::<ImplState<R, U>>()) as *mut ImplState<R, U>;
        <ImplState<R, U> as ConstructWithInputValueIn<R>>::construct(p, input_value);
        Self {
            state: <shared_ptr<ImplState<R, U>>>::with_ptr::<
                ImplState<R, U>,
                unique_ptr<ImplState<R, U>, default_delete<ImplState<R, U>>>,
                shared_ptr_shared_ptr_default_delete<ImplState<R, U>, ImplState<R, U>>,
            >(p),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn call(self) -> U { (*self.state.arrow()).value }

    #[inline]
    pub unsafe fn new_move(other: Self) -> Self { Self { state: shared_ptr::new_copy(other.state), _of: PhantomData } }

    #[inline]
    pub unsafe fn new_copy(other: Self) -> Self { Self { state: shared_ptr::new_copy(other.state), _of: PhantomData } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { shared_ptr::destroy(&raw mut (*this).state); }
}

impl<R: Copy, U: Copy> rt::Destroy for ReturnActionImpl<R, U> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnActionImpl<R, U>) { ReturnActionImpl::destroy(this) }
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
        __shared_ptr_pointer<*mut R, shared_ptr_shared_ptr_default_delete<R, R>, allocator<R>>:
            NewWithCardinalityInterface<*mut R, shared_ptr_shared_ptr_default_delete<R, R>, R>,
    {
        Self {
            input_value: <shared_ptr<R>>::with_ptr::<
                R,
                unique_ptr<R, default_delete<R>>,
                shared_ptr_shared_ptr_default_delete<R, R>,
            >(rt::new_at(rt::operator_new(size_of::<R>()) as *mut R, input_value)),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_move(other: Self) -> Self {
        Self { input_value: shared_ptr::new_copy(other.input_value), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { shared_ptr::destroy(&raw mut (*this).input_value); }
}

impl<R: Copy> OnceImpl<R, R> {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> R { *(*this).input_value.deref() }
}

impl<R: Copy, U: Copy> rt::Destroy for OnceImpl<R, U> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceImpl<R, U>) { OnceImpl::destroy(this) }
}

impl<R: Copy> ReturnAction<R> {
    #[inline]
    pub unsafe fn new(value: R) -> Self { Self { value } }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_once_action<T: Copy>(ret: *mut OnceAction<T>, this: *mut Self)
    where
        __allocation_guard<
            allocator<__shared_ptr_emplace<OnceActionIgnoreIncomingArguments<OnceImpl<R, R>>>>,
            __shared_ptr_emplace<OnceActionIgnoreIncomingArguments<OnceImpl<R, R>>>,
        >: rt::Destroy,
        unique_ptr<R, default_delete<R>>: rt::Destroy,
        T: Construct<StdFunctionAdaptor<OnceActionIgnoreIncomingArguments<OnceImpl<R, R>>>>,
        __shared_ptr_emplace<OnceActionIgnoreIncomingArguments<OnceImpl<R, R>>>: ConstructWithStringAndValue<
                OnceActionIgnoreIncomingArguments<OnceImpl<R, R>>,
                OnceActionIgnoreIncomingArguments<OnceImpl<R, R>>,
                OnceActionIgnoreIncomingArguments<OnceImpl<R, R>>,
            >,
        __shared_ptr_pointer<*mut R, shared_ptr_shared_ptr_default_delete<R, R>, allocator<R>>:
            NewWithCardinalityInterface<*mut R, shared_ptr_shared_ptr_default_delete<R, R>, R>,
    {
        // NOLINT
        OnceAction::<T>::construct_from_once_impl::<R>(ret, rt::scoped(OnceImpl::<R, R>::new((*this).value)).0);
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn to_action<U: Copy, T: Copy>(ret: *mut Action<function_4<*mut Isolate, T, U>>, this: *const Self)
    where
        function_4<*mut Isolate, T, U>: rt::Destroy,
        unique_ptr<ImplState<R, U>, default_delete<ImplState<R, U>>>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>:
            New_5 + ConstructTestBodyClosureStdFunctionAdaptor<ActionIgnoreArgs<ReturnActionImpl<R, U>>>,
        ImplState<R, U>: ConstructWithInputValueIn<R>,
        __shared_ptr_pointer<
            *mut ImplState<R, U>,
            shared_ptr_shared_ptr_default_delete<ImplState<R, U>, ImplState<R, U>>,
            allocator<ImplState<R, U>>,
        >: NewWithCardinalityInterface<
                *mut ImplState<R, U>,
                shared_ptr_shared_ptr_default_delete<ImplState<R, U>, ImplState<R, U>>,
                ImplState<R, U>,
            >,
    {
        // NOLINT
        Action::<function_4<*mut Isolate, T, U>>::construct_from_impl::<R>(
            ret,
            rt::scoped(ReturnActionImpl::<R, U>::new((*this).value)).0,
        );
    }
}

impl<R: Copy, U: Copy> NewMoveActionAdaptor<ReturnActionImpl<R, U>> for ReturnActionImpl<R, U> {
    #[inline(always)]
    unsafe fn new_move(other: Self) -> Self { ReturnActionImpl::<R, U>::new_move(other) }
}

impl<R: Copy, U: Copy> NewCopyTestBodyClosure for ReturnActionImpl<R, U> {
    #[inline(always)]
    unsafe fn new_copy(other: Self) -> Self { ReturnActionImpl::<R, U>::new_copy(other) }
}

impl<R: Copy, U: Copy> Dtor<(), (), (), 0, 0, 0> for ReturnActionImpl<R, U> {
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { ReturnActionImpl::<R, U>::destroy(this) }
}

pub trait ConstructWithInputValueIn<R>: Sized {
    unsafe fn construct(this: *mut Self, input_value_in: R);
}

impl<U: Copy, R: Copy> Call_4<U> for ReturnActionImpl<R, U> {
    #[inline(always)]
    unsafe fn call(this: Self) -> U { ReturnActionImpl::<R, U>::call(this) }
}

#[cfg(feature = "unittests")]
rt::forward!(ImplState<i32, usize> as ConstructWithInputValueIn<i32>: construct(this: *mut Self, input_value_in: i32) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(ImplState<Local<SharedArrayBuffer>, MaybeLocal<SharedArrayBuffer>> as ConstructWithInputValueIn<Local<SharedArrayBuffer>>: construct(this: *mut Self, input_value_in: Local<SharedArrayBuffer>) = Self::construct);
#[cfg(feature = "unittests")]
rt::forward!(ImplState<Maybe<u32>, Maybe<u32>> as ConstructWithInputValueIn<Maybe<u32>>: construct(this: *mut Self, input_value_in: Maybe<u32>) = Self::construct);

impl<R: Copy, U: Copy> NewWithZone<OnceImpl<R, U>, (), false, (), (), false> for OnceImpl<R, U> {
    #[inline(always)]
    unsafe fn new(other: Self) -> Self { OnceImpl::<R, U>::new_move(other) }
}

impl<R: Copy, U: Copy> Dtor<(), (), (), 0, 0, 0> for OnceImpl<R, U> {
    #[inline(always)]
    unsafe fn dtor(this: *mut Self) { OnceImpl::<R, U>::destroy(this) }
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
    pub unsafe fn to_action<T: Copy>(ret: *mut Action<T>, this: Self)
    where
        T: New,
    {
        *ret = Action::<T>::new();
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
