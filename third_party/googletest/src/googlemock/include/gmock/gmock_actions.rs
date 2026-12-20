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

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::include::cppgc::common::EmbedderStackState;
use crate::include::v8_array_buffer::SharedArrayBuffer;
use crate::include::v8_isolate::Isolate;
use crate::include::v8_local_handle::{Local, MaybeLocal};
use crate::include::v8_maybe::Maybe;
use crate::include::v8_object::Object;
use crate::lib::memory;
use crate::lib::functional::{
    Assign_2, Assign_3, Construct_10, Construct_17, Construct_9, New_2, New_4, New_6, ToBool, __policy_func,
    __policy_storage, eq, function, function_111, function_112, function_113, function_15, function_2, function_3,
    function_4, function_44, function_6,
};
use crate::lib::memory::{
    Construct_4, SharedPtrEmplaceVtable, SharedPtrPointerVtable, __allocation_guard, allocator, default_delete,
    make_shared, shared_ptr, shared_ptr_shared_ptr_default_delete, unique_ptr,
};
use crate::lib::optional::optional;
use crate::lib::tuple::{TupleFn, TupleNodePtrNodeNode_3, TupleNodePtrNodeU32, tuple, tuple_2, tuple_5};
use crate::lib::type_traits::integral_constant;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::compiler::graph_reducer::Reduction;
use crate::src::compiler::node::Node;
use crate::src::heap::cppgc_internal::heap_config::GCConfig;
use crate::test_::unittests::copies::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{apply_embedder_stack_state,
apply_gc_config, apply_tuple};
use crate::test_::unittests::libplatform::default_platform_unittest::DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure;
use crate::test_::unittests::objects::value_serializer_unittest::{Call_2, Call_3};
use crate::third_party::googletest::src::googlemock::include::gmock::gmock_spec_builders::TypedExpectationActionAdaptor;
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils;
use crate::third_party::googletest::src::googlemock::include::gmock::internal::gmock_internal_utils::{
    Apply, Apply_2, apply, apply_tuple_4,
};
use crate::third_party::googletest::src::googlemock::src::gmock_internal_utils::illegal_do_default;
use crate::third_party::googletest::src::googletest::include::gtest::internal::gtest_port::implicit_cast_;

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

impl BuiltInDefaultValueGetter<optional<EmbedderStackState>> {
    #[inline]
    pub unsafe fn get_embedder_stack_state() -> optional<EmbedderStackState> {
        optional::<EmbedderStackState>::new_embedder_stack_state()
    }
}

impl BuiltInDefaultValueGetter<optional<i32>> {
    #[inline]
    pub unsafe fn get_i32() -> optional<i32> { optional::<i32>::new_2() }
}

impl BuiltInDefaultValueGetter<Maybe<bool>> {
    #[inline]
    pub unsafe fn get_bool() -> Maybe<bool> { Maybe::<bool>::new_bool() }
}

impl BuiltInDefaultValueGetter<Maybe<u32>> {
    #[inline]
    pub unsafe fn get_u32() -> Maybe<u32> { Maybe::<u32>::new() }
}

impl<T: Copy> BuiltInDefaultValueGetter<MaybeLocal<T>> {
    #[inline]
    pub unsafe fn get() -> MaybeLocal<T> { MaybeLocal::<T>::new() }
}

impl BuiltInDefaultValueGetter<Reduction> {
    #[inline]
    pub unsafe fn get_reduction() -> Reduction { Reduction::new(std::ptr::null_mut::<Node>()) }
}

pub trait Get_2<T>: Sized {
    unsafe fn get() -> T;
}

impl Get_2<optional<EmbedderStackState>> for BuiltInDefaultValueGetter<optional<EmbedderStackState>> {
    #[inline(always)]
    unsafe fn get() -> optional<EmbedderStackState> {
        BuiltInDefaultValueGetter::<optional<EmbedderStackState>>::get_embedder_stack_state()
    }
}

impl Get_2<optional<i32>> for BuiltInDefaultValueGetter<optional<i32>> {
    #[inline(always)]
    unsafe fn get() -> optional<i32> { BuiltInDefaultValueGetter::<optional<i32>>::get_i32() }
}

impl<T: Copy> Get_2<MaybeLocal<T>> for BuiltInDefaultValueGetter<MaybeLocal<T>> {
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
    pub _of: std::marker::PhantomData<T>,
}

impl<T: Copy> BuiltInDefaultValue<T> {
    /// This function returns true if and only if type T has a built-in default
    /// value.
    #[inline]
    pub unsafe fn exists() -> bool { true }

    #[inline]
    pub unsafe fn get() -> T
    where
        BuiltInDefaultValueGetter<T>: Get_2<T>,
    {
        <BuiltInDefaultValueGetter<T> as Get_2<T>>::get()
    }
}

impl BuiltInDefaultValue<Maybe<bool>> {
    #[inline]
    pub unsafe fn get_bool() -> Maybe<bool> { BuiltInDefaultValueGetter::<Maybe<bool>>::get_bool() }
}

impl BuiltInDefaultValue<Maybe<u32>> {
    #[inline]
    pub unsafe fn get_u32() -> Maybe<u32> { BuiltInDefaultValueGetter::<Maybe<u32>>::get_u32() }
}

impl BuiltInDefaultValue<Reduction> {
    #[inline]
    pub unsafe fn get_reduction() -> Reduction { BuiltInDefaultValueGetter::<Reduction>::get_reduction() }
}

pub trait Exists: Sized {
    unsafe fn exists() -> bool;
}

impl<T: Copy> Exists for BuiltInDefaultValue<T> {
    #[inline(always)]
    unsafe fn exists() -> bool { BuiltInDefaultValue::<T>::exists() }
}

/// This partial specialization defines the default values for pointer
/// types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValueStr {
    pub _empty: u8,
}

impl BuiltInDefaultValueStr {
    #[inline]
    pub unsafe fn exists() -> bool { true }

    #[inline]
    pub unsafe fn get() -> *const i8 { std::ptr::null::<i8>() }
}

impl Exists for BuiltInDefaultValueStr {
    #[inline(always)]
    unsafe fn exists() -> bool { BuiltInDefaultValueStr::exists() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltInDefaultValueBool {
    pub _empty: u8,
}

impl Exists for BuiltInDefaultValueBool {
    #[inline(always)]
    unsafe fn exists() -> bool { BuiltInDefaultValueBool::exists() }
}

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

impl Exists for BuiltInDefaultValueUsize {
    #[inline(always)]
    unsafe fn exists() -> bool { BuiltInDefaultValueUsize::exists() }
}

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
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        <T as Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).function);
    }

    /// Construct from a callable that is directly compatible with our mocked
    /// signature: it accepts our function type's arguments and returns something
    /// convertible to our result type.
    #[inline]
    pub unsafe fn construct<U: Copy, Callable: Copy>(this: *mut Self, callable: U)
    where
        __allocation_guard<allocator<SharedPtrEmplaceVtable<Callable>>, SharedPtrEmplaceVtable<Callable>>: rt::Destroy,
        T: Construct_17<OnceActionStdFunctionAdaptor<Callable>>,
        SharedPtrEmplaceVtable<Callable>: Construct_4<Callable, U, Callable>,
    {
        <T as Construct_17<OnceActionStdFunctionAdaptor<Callable>>>::construct(
            &raw mut (*this).function,
            OnceActionStdFunctionAdaptor::<Callable>::new::<U>(
                OnceActionStdFunctionAdaptorCallableTag::<Callable> { _empty: 0, _of: std::marker::PhantomData },
                callable,
            ),
        );
    }

    /// As above, but for a callable that ignores the mocked function's arguments.
    #[inline]
    pub unsafe fn construct_from_once_impl<U: Copy>(this: *mut Self, callable: ReturnActionOnceImpl<U, U>)
    where
        __allocation_guard<
            allocator<SharedPtrEmplaceVtable<OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<U, U>>>>,
            SharedPtrEmplaceVtable<OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<U, U>>>,
        >: rt::Destroy,
        T: Construct_17<OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<U, U>>>>,
        SharedPtrEmplaceVtable<OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<U, U>>>: Construct_4<
                OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<U, U>>,
                OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<U, U>>,
                OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<U, U>>,
            >,
    {
        Self::construct::<
            OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<U, U>>,
            OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<U, U>>,
        >(
            this,
            rt::scoped(OnceActionIgnoreIncomingArguments::<ReturnActionOnceImpl<U, U>> {
                callable: ReturnActionOnceImpl::<U, U>::new_move(callable),
            })
            .0,
        );
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self
    where
        T: New<*mut T, false, (), (), (), false>,
    {
        Self { function: <T as New<*mut T, false, (), (), (), false>>::new(&raw mut (*p1).function) }
    }
}

pub type OnceAction_2 = OnceAction<function_3<*mut Node, Reduction>>;

impl<T: Copy> Destroy<(), (), (), 0, 0, 0> for OnceAction<T>
where
    T: Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { OnceAction::<T>::destroy(this) }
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
pub struct OnceActionStdFunctionAdaptor<Callable> {
    /// We must put the callable on the heap so that we are copyable, which
    /// std::function needs.
    pub callable: shared_ptr<Callable>,
    pub _of: std::marker::PhantomData<Callable>,
}

/// A tag indicating that the (otherwise universal) constructor is accepting
/// the callable itself, instead of e.g. stealing calls for the move
/// constructor.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnceActionStdFunctionAdaptorCallableTag<Callable> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Callable>,
}

impl<Callable: Copy> OnceActionStdFunctionAdaptor<Callable> {
    #[inline]
    pub unsafe fn new<T: Copy>(p1: OnceActionStdFunctionAdaptorCallableTag<Callable>, callable: T) -> Self
    where
        __allocation_guard<allocator<SharedPtrEmplaceVtable<Callable>>, SharedPtrEmplaceVtable<Callable>>: rt::Destroy,
        SharedPtrEmplaceVtable<Callable>: Construct_4<Callable, T, Callable>,
    {
        Self { callable: make_shared::<T, Callable, Callable>(callable), _of: std::marker::PhantomData }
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
    #[inline]
    pub unsafe fn call<T: Copy>(self, args: *mut Isolate) -> T
    where
        Callable: Call_2<T>,
    {
        <Callable as Call_2<T>>::call(self.callable.deref(), args)
    }

    #[inline]
    pub unsafe fn call_2<ArgRefs1: Copy, T: Copy>(self, args: *mut Isolate, args_2: ArgRefs1) -> T
    where
        Callable: Call_3<ArgRefs1, T>,
    {
        <Callable as Call_3<ArgRefs1, T>>::call(self.callable.deref(), args, args_2)
    }

    #[inline]
    pub unsafe fn new_copy(p1: Self) -> Self {
        Self { callable: <shared_ptr<Callable>>::new_copy(p1.callable), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { callable: <shared_ptr<Callable>>::new_move(&raw mut (*p1).callable), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <shared_ptr<Callable>>::destroy(&raw mut (*this).callable); }
}

impl OnceActionStdFunctionAdaptorUsize {
    #[inline]
    pub unsafe fn call_fn(self) -> usize { ReturnActionOnceImpl::<i32, usize>::call_usize(self.callable.deref()) }
}

impl OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArguments<ReturnActionOnceImplU32>> {
    #[inline]
    pub unsafe fn call_shared_array_buffer(
        self,
        args: *mut *mut Isolate,
        args_2: *mut Local<SharedArrayBuffer>,
    ) -> Maybe<u32> {
        OnceActionIgnoreIncomingArguments::<ReturnActionOnceImplU32>::call(self.callable.deref(), args, args_2)
    }
}

impl OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArgumentsReduction> {
    #[inline]
    pub unsafe fn call_reduction(self, args: *mut *mut Node) -> Reduction {
        OnceActionIgnoreIncomingArgumentsReduction::call(self.callable.deref(), args)
    }
}

impl OnceActionStdFunctionAdaptor<DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure> {
    #[inline]
    pub unsafe fn call_fn(self) {
        DefaultPlatformTestPumpMessageLoopNestedTestTestBodyClosure::call(self.callable.deref());
    }
}

impl<Callable: Copy> rt::Destroy for OnceActionStdFunctionAdaptor<Callable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceActionStdFunctionAdaptor<Callable>) {
        OnceActionStdFunctionAdaptor::<Callable>::destroy(this)
    }
}

/// An adaptor that makes a callable that accepts zero arguments callable with
/// our mocked arguments.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnceActionIgnoreIncomingArguments<Callable> {
    pub callable: Callable,
}

impl OnceActionIgnoreIncomingArguments<ReturnActionOnceImplU32> {
    #[inline]
    pub unsafe fn call(this: *mut Self, p1: *mut *mut Isolate, p2: *mut Local<SharedArrayBuffer>) -> Maybe<u32> {
        ReturnActionOnceImplU32::call(&raw mut (*this).callable)
    }
}

impl OnceActionIgnoreIncomingArgumentsReduction {
    #[inline]
    pub unsafe fn call(this: *mut Self, p1: *mut *mut Node) -> Reduction {
        ReturnActionOnceImpl::<Reduction, Reduction>::call(&raw mut (*this).callable)
    }
}

impl<T: Copy> rt::Destroy for OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<T, T>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<T, T>>) {
        OnceActionIgnoreIncomingArguments::<ReturnActionOnceImpl<T, T>>::destroy(this)
    }
}

impl<T: Copy, U: Copy> OnceAction<function_3<*mut T, U>> {
    /// Invoke the underlying action callable with which we were constructed,
    /// handing it the supplied arguments.
    #[inline]
    pub unsafe fn call(this: *mut Self, args: *mut T) -> U {
        function_3::<*mut T, U>::call(&raw const (*this).function, args)
    }
}

impl OnceAction<function_2<usize>> {
    #[inline]
    pub unsafe fn call_fn(this: *mut Self) -> usize { function_2::<usize>::call(&raw const (*this).function) }
}

impl<T: Copy, U: Copy> OnceAction<function_4<*mut Isolate, *mut Local<T>, Maybe<U>>> {
    #[inline]
    pub unsafe fn call_isolate(this: *mut Self, args: *mut Isolate, args_2: Local<T>) -> Maybe<U> {
        function_4::<*mut Isolate, *mut Local<T>, Maybe<U>>::call_3(&raw const (*this).function, args, args_2)
    }
}

impl OnceAction<function_44> {
    #[inline]
    pub unsafe fn call_fn(this: *mut Self, args: *mut Isolate, args_2: u32) -> MaybeLocal<SharedArrayBuffer> {
        function_44::call_2(&raw const (*this).function, args, args_2)
    }
}

impl OnceAction<function_6> {
    #[inline]
    pub unsafe fn call_fn(this: *mut Self) { function_6::call(&raw const (*this).function); }
}

impl<T: Copy> OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<T, T>> {
    #[inline]
    pub unsafe fn new_move(p1: Self) -> Self { Self { callable: ReturnActionOnceImpl::<T, T>::new_move(p1.callable) } }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReturnActionOnceImpl::<T, T>::destroy(&raw mut (*this).callable); }
}

impl<T: Copy> rt::Destroy for OnceAction<T>
where
    T: Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut OnceAction<T>) { OnceAction::<T>::destroy(this) }
}

impl<T: Copy> New<*mut OnceAction<T>, false, (), (), (), false> for OnceAction<T>
where
    T: New<*mut T, false, (), (), (), false>,
{
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { OnceAction::<T>::new_move(p1) }
}

pub trait Call<T, U>: Sized {
    unsafe fn call(this: *mut Self, args: *mut Isolate, args_2: T) -> U;
}

impl<T: Copy, U: Copy> Call<Local<T>, Maybe<U>> for OnceAction<function_4<*mut Isolate, *mut Local<T>, Maybe<U>>> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: *mut Isolate, args_2: Local<T>) -> Maybe<U> {
        OnceAction::<function_4<*mut Isolate, *mut Local<T>, Maybe<U>>>::call_isolate(this, args, args_2)
    }
}

impl Call<u32, MaybeLocal<SharedArrayBuffer>> for OnceAction<function_44> {
    #[inline(always)]
    unsafe fn call(this: *mut Self, args: *mut Isolate, args_2: u32) -> MaybeLocal<SharedArrayBuffer> {
        OnceAction::<function_44>::call_fn(this, args, args_2)
    }
}

pub trait NewCopy: Sized {
    unsafe fn new_copy(p1: Self) -> Self;
}

pub type OnceActionStdFunctionAdaptorUsize = OnceActionStdFunctionAdaptor<ReturnActionOnceImpl<i32, usize>>;

impl<Callable: Copy> NewCopy for OnceActionStdFunctionAdaptor<Callable> {
    #[inline(always)]
    unsafe fn new_copy(p1: Self) -> Self { OnceActionStdFunctionAdaptor::<Callable>::new_copy(p1) }
}

impl<Callable: Copy> Destroy<(), (), (), 0, 0, 0> for OnceActionStdFunctionAdaptor<Callable> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { OnceActionStdFunctionAdaptor::<Callable>::destroy(this) }
}

pub type OnceActionStdFunctionAdaptorCallableTagUsize =
    OnceActionStdFunctionAdaptorCallableTag<ReturnActionOnceImpl<i32, usize>>;

pub type OnceActionIgnoreIncomingArgumentsReduction =
    OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<Reduction, Reduction>>;

impl<T: Copy> New<OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<T, T>>, false, (), (), (), false>
    for OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<T, T>>
{
    #[inline(always)]
    unsafe fn new(p1: Self) -> Self { OnceActionIgnoreIncomingArguments::<ReturnActionOnceImpl<T, T>>::new_move(p1) }
}

impl<T: Copy> Destroy<(), (), (), 0, 0, 0> for OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<T, T>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) {
        OnceActionIgnoreIncomingArguments::<ReturnActionOnceImpl<T, T>>::destroy(this)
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueProducer<T> {
    pub vptr: *const rt::Table,
    pub _of: std::marker::PhantomData<T>,
}

impl ValueProducer<Reduction> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn new() -> Self {
        Self { vptr: &raw const VALUE_PRODUCER_VTABLE.0.0.slots as *const rt::Table, _of: std::marker::PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueProducerVtable<T> {
    pub destroy: unsafe fn(*mut ValueProducer<T>),
    pub delete: unsafe fn(*mut ValueProducer<T>),
    pub produce: unsafe fn(*mut ValueProducer<T>) -> T,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedValueProducer {
    pub base: ValueProducer<Reduction>,
    pub value: Reduction,
}

impl FixedValueProducer {
    #[inline]
    pub unsafe fn new(value: Reduction) -> Self {
        let mut this = Self { base: ValueProducer::<Reduction>::new(), value };
        this.base.vptr = &raw const FIXED_VALUE_PRODUCER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn produce(this: *mut Self) -> Reduction { (*this).value }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        ValueProducer::<Reduction>::destroy(this as *mut ValueProducer<Reduction>);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FixedValueProducerVtable {
    pub destroy: unsafe fn(*mut FixedValueProducer),
    pub delete: unsafe fn(*mut FixedValueProducer),
    pub produce: unsafe fn(*mut FixedValueProducer) -> Reduction,
}

impl DefaultValue<Reduction> {
    /// Sets the default value for type T; requires T to be
    /// copy-constructable and have a public destructor.
    #[inline]
    pub unsafe fn set(x: Reduction) {
        let p = *DEFAULT_VALUE_PRODUCER_REDUCTION.p();
        if !p.is_null() {
            ((**(p as *const *const ValueProducerVtable<Reduction>)).delete)(p);
        }
        *DEFAULT_VALUE_PRODUCER_REDUCTION.p() = rt::new_at(
            rt::operator_new(size_of::<FixedValueProducer>()) as *mut FixedValueProducer,
            FixedValueProducer::new(x),
        ) as *mut ValueProducer<Reduction>;
    }

    /// Unsets the default value for type T.
    #[inline]
    pub unsafe fn clear() {
        let p = *DEFAULT_VALUE_PRODUCER_REDUCTION.p();
        if !p.is_null() {
            ((**(p as *const *const ValueProducerVtable<Reduction>)).delete)(p);
        }
        *DEFAULT_VALUE_PRODUCER_REDUCTION.p() = std::ptr::null_mut::<ValueProducer<Reduction>>();
    }

    /// Returns true if and only if the user has set the default value for type T.
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_REDUCTION.p()).is_null() }

    /// Returns the default value for type T if the user has set one;
    /// otherwise returns the built-in default value. Requires that Exists()
    /// is true, which ensures that the return value is well-defined.
    #[inline]
    pub unsafe fn get() -> Reduction {
        if (*DEFAULT_VALUE_PRODUCER_REDUCTION.p()).is_null() {
            BuiltInDefaultValue::<Reduction>::get_reduction()
        } else {
            let object = *DEFAULT_VALUE_PRODUCER_REDUCTION.p();
            FixedValueProducer::produce(object as *mut FixedValueProducer)
        }
    }
}

impl DefaultValue<bool> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_BOOL.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> bool {
        if (*DEFAULT_VALUE_PRODUCER_BOOL.p()).is_null() {
            BuiltInDefaultValueBool::get()
        } else {
            let object = *DEFAULT_VALUE_PRODUCER_BOOL.p();
            ((**(object as *const *const ValueProducerVtable<bool>)).produce)(object)
        }
    }
}

impl DefaultValue<*const i8> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_STR.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> *const i8 {
        if (*DEFAULT_VALUE_PRODUCER_STR.p()).is_null() {
            BuiltInDefaultValueStr::get()
        } else {
            let object = *DEFAULT_VALUE_PRODUCER_STR.p();
            ((**(object as *const *const ValueProducerVtable<*const i8>)).produce)(object)
        }
    }
}

impl DefaultValue<optional<EmbedderStackState>> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_EMBEDDER_STACK_STATE.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> optional<EmbedderStackState> {
        if (*DEFAULT_VALUE_PRODUCER_EMBEDDER_STACK_STATE.p()).is_null() {
            BuiltInDefaultValue::<optional<EmbedderStackState>>::get()
        } else {
            let object = *DEFAULT_VALUE_PRODUCER_EMBEDDER_STACK_STATE.p();
            ((**(object as *const *const ValueProducerVtable<optional<EmbedderStackState>>)).produce)(object)
        }
    }
}

impl DefaultValue<optional<i32>> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_I32.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> optional<i32> {
        if (*DEFAULT_VALUE_PRODUCER_I32.p()).is_null() {
            BuiltInDefaultValue::<optional<i32>>::get()
        } else {
            let object = *DEFAULT_VALUE_PRODUCER_I32.p();
            ((**(object as *const *const ValueProducerVtable<optional<i32>>)).produce)(object)
        }
    }
}

impl DefaultValue<usize> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_USIZE.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> usize {
        if (*DEFAULT_VALUE_PRODUCER_USIZE.p()).is_null() {
            BuiltInDefaultValueUsize::get()
        } else {
            let object = *DEFAULT_VALUE_PRODUCER_USIZE.p();
            ((**(object as *const *const ValueProducerVtable<usize>)).produce)(object)
        }
    }
}

impl DefaultValue<Maybe<bool>> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_BOOL_MAYBE.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> Maybe<bool> {
        if (*DEFAULT_VALUE_PRODUCER_BOOL_MAYBE.p()).is_null() {
            BuiltInDefaultValue::<Maybe<bool>>::get_bool()
        } else {
            let object = *DEFAULT_VALUE_PRODUCER_BOOL_MAYBE.p();
            ((**(object as *const *const ValueProducerVtable<Maybe<bool>>)).produce)(object)
        }
    }
}

impl DefaultValue<Maybe<u32>> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_U32.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> Maybe<u32> {
        if (*DEFAULT_VALUE_PRODUCER_U32.p()).is_null() {
            BuiltInDefaultValue::<Maybe<u32>>::get_u32()
        } else {
            let object = *DEFAULT_VALUE_PRODUCER_U32.p();
            ((**(object as *const *const ValueProducerVtable<Maybe<u32>>)).produce)(object)
        }
    }
}

impl DefaultValue<MaybeLocal<Object>> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_OBJECT.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> MaybeLocal<Object> {
        if (*DEFAULT_VALUE_PRODUCER_OBJECT.p()).is_null() {
            BuiltInDefaultValue::<MaybeLocal<Object>>::get()
        } else {
            let object = *DEFAULT_VALUE_PRODUCER_OBJECT.p();
            ((**(object as *const *const ValueProducerVtable<MaybeLocal<Object>>)).produce)(object)
        }
    }
}

impl DefaultValue<MaybeLocal<SharedArrayBuffer>> {
    #[inline]
    pub unsafe fn is_set() -> bool { !(*DEFAULT_VALUE_PRODUCER_SHARED_ARRAY_BUFFER.p()).is_null() }

    #[inline]
    pub unsafe fn get() -> MaybeLocal<SharedArrayBuffer> {
        if (*DEFAULT_VALUE_PRODUCER_SHARED_ARRAY_BUFFER.p()).is_null() {
            BuiltInDefaultValue::<MaybeLocal<SharedArrayBuffer>>::get()
        } else {
            let object = *DEFAULT_VALUE_PRODUCER_SHARED_ARRAY_BUFFER.p();
            ((**(object as *const *const ValueProducerVtable<MaybeLocal<SharedArrayBuffer>>)).produce)(object)
        }
    }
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

pub static VALUE_PRODUCER_VTABLE: rt::Const<(rt::VTable<ValueProducerVtable<Reduction>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ValueProducerVtable::<Reduction> {
            destroy: ValueProducer::<Reduction>::destroy,
            delete: |p0| unsafe {
                ValueProducer::<Reduction>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            produce: |p0| rt::pure_virtual(),
        },
    },));

pub static FIXED_VALUE_PRODUCER_VTABLE: rt::Const<(rt::VTable<FixedValueProducerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FixedValueProducerVtable {
            destroy: FixedValueProducer::destroy,
            delete: |p0| unsafe {
                FixedValueProducer::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            produce: FixedValueProducer::produce,
        },
    },));

pub trait IsSet: Sized {
    unsafe fn is_set() -> bool;
}

impl IsSet for DefaultValue<bool> {
    #[inline(always)]
    unsafe fn is_set() -> bool { DefaultValue::<bool>::is_set() }
}

impl IsSet for DefaultValue<*const i8> {
    #[inline(always)]
    unsafe fn is_set() -> bool { DefaultValue::<*const i8>::is_set() }
}

impl IsSet for DefaultValue<optional<EmbedderStackState>> {
    #[inline(always)]
    unsafe fn is_set() -> bool { DefaultValue::<optional<EmbedderStackState>>::is_set() }
}

impl IsSet for DefaultValue<optional<i32>> {
    #[inline(always)]
    unsafe fn is_set() -> bool { DefaultValue::<optional<i32>>::is_set() }
}

impl IsSet for DefaultValue<usize> {
    #[inline(always)]
    unsafe fn is_set() -> bool { DefaultValue::<usize>::is_set() }
}

impl IsSet for DefaultValue<Maybe<bool>> {
    #[inline(always)]
    unsafe fn is_set() -> bool { DefaultValue::<Maybe<bool>>::is_set() }
}

impl IsSet for DefaultValue<Maybe<u32>> {
    #[inline(always)]
    unsafe fn is_set() -> bool { DefaultValue::<Maybe<u32>>::is_set() }
}

impl IsSet for DefaultValue<MaybeLocal<Object>> {
    #[inline(always)]
    unsafe fn is_set() -> bool { DefaultValue::<MaybeLocal<Object>>::is_set() }
}

impl IsSet for DefaultValue<MaybeLocal<SharedArrayBuffer>> {
    #[inline(always)]
    unsafe fn is_set() -> bool { DefaultValue::<MaybeLocal<SharedArrayBuffer>>::is_set() }
}

impl IsSet for DefaultValue<Reduction> {
    #[inline(always)]
    unsafe fn is_set() -> bool { DefaultValue::<Reduction>::is_set() }
}

pub trait Get<T>: Sized {
    unsafe fn get() -> T;
}

impl Get<bool> for DefaultValue<bool> {
    #[inline(always)]
    unsafe fn get() -> bool { DefaultValue::<bool>::get() }
}

impl Get<*const i8> for DefaultValue<*const i8> {
    #[inline(always)]
    unsafe fn get() -> *const i8 { DefaultValue::<*const i8>::get() }
}

impl Get<optional<EmbedderStackState>> for DefaultValue<optional<EmbedderStackState>> {
    #[inline(always)]
    unsafe fn get() -> optional<EmbedderStackState> { DefaultValue::<optional<EmbedderStackState>>::get() }
}

impl Get<optional<i32>> for DefaultValue<optional<i32>> {
    #[inline(always)]
    unsafe fn get() -> optional<i32> { DefaultValue::<optional<i32>>::get() }
}

impl Get<usize> for DefaultValue<usize> {
    #[inline(always)]
    unsafe fn get() -> usize { DefaultValue::<usize>::get() }
}

impl Get<Maybe<bool>> for DefaultValue<Maybe<bool>> {
    #[inline(always)]
    unsafe fn get() -> Maybe<bool> { DefaultValue::<Maybe<bool>>::get() }
}

impl Get<Maybe<u32>> for DefaultValue<Maybe<u32>> {
    #[inline(always)]
    unsafe fn get() -> Maybe<u32> { DefaultValue::<Maybe<u32>>::get() }
}

impl Get<MaybeLocal<Object>> for DefaultValue<MaybeLocal<Object>> {
    #[inline(always)]
    unsafe fn get() -> MaybeLocal<Object> { DefaultValue::<MaybeLocal<Object>>::get() }
}

impl Get<MaybeLocal<SharedArrayBuffer>> for DefaultValue<MaybeLocal<SharedArrayBuffer>> {
    #[inline(always)]
    unsafe fn get() -> MaybeLocal<SharedArrayBuffer> { DefaultValue::<MaybeLocal<SharedArrayBuffer>>::get() }
}

impl Get<Reduction> for DefaultValue<Reduction> {
    #[inline(always)]
    unsafe fn get() -> Reduction { DefaultValue::<Reduction>::get() }
}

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

pub static DEFAULT_VALUE_PRODUCER_BOOL: rt::Global<*mut ValueProducer<bool>> =
    rt::Global::new(std::ptr::null_mut::<ValueProducer<bool>>());

pub static DEFAULT_VALUE_PRODUCER_STR: rt::Global<*mut ValueProducer<*const i8>> =
    rt::Global::new(std::ptr::null_mut::<ValueProducer<*const i8>>());

pub static DEFAULT_VALUE_PRODUCER_EMBEDDER_STACK_STATE: rt::Global<*mut ValueProducer<optional<EmbedderStackState>>> =
    rt::Global::new(std::ptr::null_mut::<ValueProducer<optional<EmbedderStackState>>>());

pub static DEFAULT_VALUE_PRODUCER_I32: rt::Global<*mut ValueProducer<optional<i32>>> =
    rt::Global::new(std::ptr::null_mut::<ValueProducer<optional<i32>>>());

pub static DEFAULT_VALUE_PRODUCER_USIZE: rt::Global<*mut ValueProducer<usize>> =
    rt::Global::new(std::ptr::null_mut::<ValueProducer<usize>>());

pub static DEFAULT_VALUE_PRODUCER_BOOL_MAYBE: rt::Global<*mut ValueProducer<Maybe<bool>>> =
    rt::Global::new(std::ptr::null_mut::<ValueProducer<Maybe<bool>>>());

pub static DEFAULT_VALUE_PRODUCER_U32: rt::Global<*mut ValueProducer<Maybe<u32>>> =
    rt::Global::new(std::ptr::null_mut::<ValueProducer<Maybe<u32>>>());

pub static DEFAULT_VALUE_PRODUCER_OBJECT: rt::Global<*mut ValueProducer<MaybeLocal<Object>>> =
    rt::Global::new(std::ptr::null_mut::<ValueProducer<MaybeLocal<Object>>>());

pub static DEFAULT_VALUE_PRODUCER_SHARED_ARRAY_BUFFER: rt::Global<*mut ValueProducer<MaybeLocal<SharedArrayBuffer>>> =
    rt::Global::new(std::ptr::null_mut::<ValueProducer<MaybeLocal<SharedArrayBuffer>>>());

pub static DEFAULT_VALUE_PRODUCER_REDUCTION: rt::Global<*mut ValueProducer<Reduction>> =
    rt::Global::new(std::ptr::null_mut::<ValueProducer<Reduction>>());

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
    pub unsafe fn new_copy(p1: *const Self) -> Self
    where
        T: New<*const T, false, (), (), (), false>,
    {
        Self { fun: <T as New<*const T, false, (), (), (), false>>::new(&raw const (*p1).fun) }
    }

    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self
    where
        T: New<*mut T, false, (), (), (), false>,
    {
        Self { fun: <T as New<*mut T, false, (), (), (), false>>::new(&raw mut (*p1).fun) }
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self
    where
        T: Assign_3,
    {
        <T as Assign_3>::assign(&raw mut (*this).fun, &raw const (*p1).fun);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        <T as Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).fun);
    }

    /// Constructs a null Action.  Needed for storing Action objects in
    /// STL containers.
    #[inline]
    pub unsafe fn new() -> Self
    where
        T: New_4,
    {
        Self { fun: <T as New_4>::new() }
    }

    /// Construct an Action from a specified callable.
    /// This cannot take std::function directly, because then Action would not be
    /// directly constructible from lambda (it would require two conversions).
    #[inline]
    pub unsafe fn construct<U: Copy, G: Copy>(this: *mut Self, fun: U)
    where
        T: New_4 + Assign_2<U, G>,
    {
        (*this).fun = <T as New_4>::new();
        // NOLINT
        Self::init::<U, G>(this, fun, integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData });
    }

    /// Returns true if and only if this is the do_default() action.
    #[inline]
    pub unsafe fn is_do_default(this: *const Self) -> bool
    where
        T: ToBool,
    {
        eq::<T>(&raw const (*this).fun, std::ptr::null_mut::<rt::c_void>())
    }

    /// Performs the action.  Note that this method is const even though
    /// the corresponding method in ActionInterface is not.  The reason
    /// is that a const Action<F> means that it cannot be re-bound to
    /// another concrete action, not that the concrete action it binds to
    /// cannot change state.  (Think of the difference between a const
    /// pointer and a pointer to const.)
    #[inline]
    pub unsafe fn perform_ptr_tuple<U: Copy, V: Copy>(this: *const Self, mut args: U) -> V
    where
        T: ToBool,
        *const T: Apply_2<U, V>,
    {
        if Self::is_do_default(this) {
            illegal_do_default(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        <*const T as Apply_2<U, V>>::apply(&raw const (*this).fun, &raw mut args)
    }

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

    #[inline]
    pub unsafe fn perform_unique_ptr_tuple<U: Copy>(this: *const Self, mut args: U)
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
    pub unsafe fn init<U: Copy, G: Copy>(this: *mut Self, g: U, p2: integral_constant<bool>)
    where
        T: Assign_2<U, G>,
    {
        <T as Assign_2<U, G>>::assign(&raw mut (*this).fun, g);
    }
}

pub type Action_2 = Action<function_2<optional<EmbedderStackState>>>;

pub type Action_3 = Action<function_2<optional<i32>>>;

pub type Action_4 = Action<function_3<*mut Node, Reduction>>;

pub type Action_5 = Action<function<*const __policy_storage, i32>>;

pub type Action_6 = Action<function<*const __policy_storage, *mut GCConfig>>;

pub type Action_7 = Action<function<*const __policy_storage, f64>>;

pub type Action_8 = Action<function<*const __policy_storage, usize>>;

pub type Action_9 = Action<function<*const __policy_storage, *mut Node>>;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IgnoreArgs<FunctionImpl> {
    pub function_impl: FunctionImpl,
}

impl<T: Copy, U: Copy> IgnoreArgs<ReturnActionImpl<T, U>> {
    #[inline]
    pub unsafe fn call<InArgs1: Copy>(this: *mut Self, p1: *const *mut Isolate, p2: *const InArgs1) -> U {
        (*this).function_impl.call()
    }

    #[inline]
    pub unsafe fn new_move(p1: Self) -> Self {
        Self { function_impl: ReturnActionImpl::<T, U>::new_move(p1.function_impl) }
    }

    #[inline]
    pub unsafe fn new_copy(p1: Self) -> Self {
        Self { function_impl: ReturnActionImpl::<T, U>::new_copy(p1.function_impl) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ReturnActionImpl::<T, U>::destroy(&raw mut (*this).function_impl); }
}

impl<T: Copy, U: Copy> rt::Destroy for IgnoreArgs<ReturnActionImpl<T, U>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut IgnoreArgs<ReturnActionImpl<T, U>>) {
        IgnoreArgs::<ReturnActionImpl<T, U>>::destroy(this)
    }
}

impl<T: Copy, U: Copy> Action<function_3<*mut T, U>> {
    #[inline]
    pub unsafe fn construct_from_action_adaptor(
        this: *mut Self,
        fun: *mut TypedExpectationActionAdaptor<function_3<*mut T, U>>,
    ) where
        function_3<*mut T, U>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut T) -> U>:
            New_2 + Construct_10<TypedExpectationActionAdaptor<function_3<*mut T, U>>>,
    {
        (*this).fun = function_3::<*mut T, U>::new();
        // NOLINT
        Self::init_action_adaptor(this, fun, integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData });
    }

    #[inline]
    pub unsafe fn init_action_adaptor(
        this: *mut Self,
        g: *mut TypedExpectationActionAdaptor<function_3<*mut T, U>>,
        p2: integral_constant<bool>,
    ) where
        function_3<*mut T, U>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut T) -> U>:
            Construct_10<TypedExpectationActionAdaptor<function_3<*mut T, U>>>,
    {
        function_3::<*mut T, U>::assign_move_action_adaptor(&raw mut (*this).fun, g);
    }
}

impl<T: Copy, U: Copy> Action<function_4<*mut Isolate, T, U>> {
    #[inline]
    pub unsafe fn construct_from_action_adaptor_2(
        this: *mut Self,
        fun: *mut TypedExpectationActionAdaptor<function_4<*mut Isolate, T, U>>,
    ) where
        function_4<*mut Isolate, T, U>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>:
            New_6 + Construct_9<TypedExpectationActionAdaptor<function_4<*mut Isolate, T, U>>>,
    {
        (*this).fun = function_4::<*mut Isolate, T, U>::new();
        // NOLINT
        Self::init_action_adaptor_2(this, fun, integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData });
    }

    #[inline]
    pub unsafe fn construct_from_impl<V: Copy>(this: *mut Self, fun: ReturnActionImpl<V, U>)
    where
        function_4<*mut Isolate, T, U>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>:
            New_6 + Construct_9<IgnoreArgs<ReturnActionImpl<V, U>>>,
    {
        (*this).fun = function_4::<*mut Isolate, T, U>::new();
        // NOLINT
        Self::init_impl::<V>(this, fun, integral_constant::<bool> { _empty: 0, _of: std::marker::PhantomData });
    }

    #[inline]
    pub unsafe fn init_action_adaptor_2(
        this: *mut Self,
        g: *mut TypedExpectationActionAdaptor<function_4<*mut Isolate, T, U>>,
        p2: integral_constant<bool>,
    ) where
        function_4<*mut Isolate, T, U>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>:
            Construct_9<TypedExpectationActionAdaptor<function_4<*mut Isolate, T, U>>>,
    {
        function_4::<*mut Isolate, T, U>::assign_move::<
            *mut TypedExpectationActionAdaptor<function_4<*mut Isolate, T, U>>,
            TypedExpectationActionAdaptor<function_4<*mut Isolate, T, U>>,
        >(&raw mut (*this).fun, g);
    }

    #[inline]
    pub unsafe fn init_impl<V: Copy>(this: *mut Self, g: ReturnActionImpl<V, U>, p2: integral_constant<bool>)
    where
        function_4<*mut Isolate, T, U>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>:
            Construct_9<IgnoreArgs<ReturnActionImpl<V, U>>>,
    {
        function_4::<*mut Isolate, T, U>::assign_move::<
            IgnoreArgs<ReturnActionImpl<V, U>>,
            IgnoreArgs<ReturnActionImpl<V, U>>,
        >(
            &raw mut (*this).fun,
            rt::scoped(IgnoreArgs::<ReturnActionImpl<V, U>> { function_impl: ReturnActionImpl::<V, U>::new_move(g) }).0,
        );
    }
}

impl Action<function_15> {
    #[inline]
    pub unsafe fn perform_fn(this: *const Self, mut args: TupleFn) -> bool {
        if Self::is_do_default(this) {
            illegal_do_default(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        apply::<FunctionRef<unsafe fn(usize) -> bool>, bool, FunctionRef<unsafe fn(usize) -> bool>>(
            &raw const (*this).fun,
            &raw mut args,
        )
    }
}

impl Action<function_2<*const i8>> {
    #[inline]
    pub unsafe fn perform_tuple_2(this: *const Self, args: tuple_5) -> *const i8 {
        if Self::is_do_default(this) {
            illegal_do_default(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        apply_tuple_4::<*const i8>(&raw const (*this).fun, args)
    }
}

impl<T: Copy> Action<function_2<T>> {
    #[inline]
    pub unsafe fn perform_tuple(this: *const Self, args: tuple_5) -> T {
        if Self::is_do_default(this) {
            illegal_do_default(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        apply_tuple_4::<T>(&raw const (*this).fun, args)
    }
}

impl Action<function_6> {
    #[inline]
    pub unsafe fn perform_tuple_2(this: *const Self, args: tuple_5) {
        if Self::is_do_default(this) {
            illegal_do_default(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        apply_tuple(&raw const (*this).fun, args);
    }
}

impl Action_5 {
    #[inline]
    pub unsafe fn perform_embedder_stack_state(this: *const Self, mut args: tuple<EmbedderStackState>) {
        if Self::is_do_default(this) {
            illegal_do_default(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        apply_embedder_stack_state(&raw const (*this).fun, &raw mut args);
    }
}

impl Action_6 {
    #[inline]
    pub unsafe fn perform_gc_config(this: *const Self, mut args: tuple<GCConfig>) {
        if Self::is_do_default(this) {
            illegal_do_default(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        apply_gc_config(&raw const (*this).fun, &raw mut args);
    }
}

impl Action_8 {
    #[inline]
    pub unsafe fn perform_usize(this: *const Self, mut args: tuple<usize>) {
        if Self::is_do_default(this) {
            illegal_do_default(
                c"../../third_party/googletest/src/googlemock/include/gmock/gmock-actions.h".as_ptr(),
                795,
            );
        }
        gmock_internal_utils::apply_tuple::<usize>(&raw const (*this).fun, &raw mut args);
    }
}

impl<T: Copy> rt::Destroy for Action<T>
where
    T: Destroy<(), (), (), 0, 0, 0>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Action<T>) { Action::<T>::destroy(this) }
}

pub trait Perform<T, U>: Sized {
    unsafe fn perform(this: *const Self, args: T) -> U;
}

pub trait Perform_2<T>: Sized {
    unsafe fn perform(this: *const Self, args: T);
}

impl Perform<tuple<*mut Isolate>, bool> for Action<function_3<*mut Isolate>> {
    #[inline(always)]
    unsafe fn perform(this: *const Self, args: tuple<*mut Isolate>) -> bool {
        Action::<function_3<*mut Isolate>>::perform_ptr_tuple::<tuple<*mut Isolate>, bool>(this, args)
    }
}

impl<T: Copy, U: Copy> Perform<tuple_2<*mut Isolate, Local<T>>, Maybe<U>>
    for Action<function_4<*mut Isolate, *mut Local<T>, Maybe<U>>>
{
    #[inline(always)]
    unsafe fn perform(this: *const Self, args: tuple_2<*mut Isolate, Local<T>>) -> Maybe<U> {
        Action::<function_4<*mut Isolate, *mut Local<T>, Maybe<U>>>::perform_ptr_tuple::<
            tuple_2<*mut Isolate, Local<T>>,
            Maybe<U>,
        >(this, args)
    }
}

impl<T: Copy, U: Copy, V: Copy> Perform<T, MaybeLocal<U>> for Action<V>
where
    V: ToBool,
    *const V: Apply_2<T, MaybeLocal<U>>,
{
    #[inline(always)]
    unsafe fn perform(this: *const Self, args: T) -> MaybeLocal<U> {
        Action::<V>::perform_ptr_tuple::<T, MaybeLocal<U>>(this, args)
    }
}

impl Perform<tuple<*mut Node>, Reduction> for Action_4 {
    #[inline(always)]
    unsafe fn perform(this: *const Self, args: tuple<*mut Node>) -> Reduction {
        Action_4::perform_ptr_tuple::<tuple<*mut Node>, Reduction>(this, args)
    }
}

impl Perform<TupleFn, bool> for Action<function_15> {
    #[inline(always)]
    unsafe fn perform(this: *const Self, args: TupleFn) -> bool { Action::<function_15>::perform_fn(this, args) }
}

impl Perform<tuple_5, *const i8> for Action<function_2<*const i8>> {
    #[inline(always)]
    unsafe fn perform(this: *const Self, args: tuple_5) -> *const i8 {
        Action::<function_2<*const i8>>::perform_tuple_2(this, args)
    }
}

impl<T: Copy> Perform<tuple_5, optional<T>> for Action<function_2<optional<T>>> {
    #[inline(always)]
    unsafe fn perform(this: *const Self, args: tuple_5) -> optional<T> {
        Action::<function_2<optional<T>>>::perform_tuple(this, args)
    }
}

impl Perform<tuple_5, usize> for Action<function_2<usize>> {
    #[inline(always)]
    unsafe fn perform(this: *const Self, args: tuple_5) -> usize {
        Action::<function_2<usize>>::perform_tuple(this, args)
    }
}

impl Perform_2<tuple_5> for Action<function_6> {
    #[inline(always)]
    unsafe fn perform(this: *const Self, args: tuple_5) { Action::<function_6>::perform_tuple_2(this, args) }
}

impl Perform_2<tuple<EmbedderStackState>> for Action_5 {
    #[inline(always)]
    unsafe fn perform(this: *const Self, args: tuple<EmbedderStackState>) {
        Action_5::perform_embedder_stack_state(this, args)
    }
}

impl Perform_2<tuple<GCConfig>> for Action_6 {
    #[inline(always)]
    unsafe fn perform(this: *const Self, args: tuple<GCConfig>) { Action_6::perform_gc_config(this, args) }
}

impl Perform_2<tuple<f64>> for Action_7 {
    #[inline(always)]
    unsafe fn perform(this: *const Self, args: tuple<f64>) { Action_7::perform::<tuple<f64>>(this, args) }
}

impl Perform_2<tuple<*mut Node>> for Action_9 {
    #[inline(always)]
    unsafe fn perform(this: *const Self, args: tuple<*mut Node>) { Action_9::perform::<tuple<*mut Node>>(this, args) }
}

impl Perform_2<tuple_2<*mut Node, *mut Node>> for Action<function_111> {
    #[inline(always)]
    unsafe fn perform(this: *const Self, args: tuple_2<*mut Node, *mut Node>) {
        Action::<function_111>::perform::<tuple_2<*mut Node, *mut Node>>(this, args)
    }
}

impl Perform_2<TupleNodePtrNodeU32> for Action<function_112> {
    #[inline(always)]
    unsafe fn perform(this: *const Self, args: TupleNodePtrNodeU32) {
        Action::<function_112>::perform::<TupleNodePtrNodeU32>(this, args)
    }
}

impl Perform_2<TupleNodePtrNodeNode_3> for Action<function_113> {
    #[inline(always)]
    unsafe fn perform(this: *const Self, args: TupleNodePtrNodeNode_3) {
        Action::<function_113>::perform::<TupleNodePtrNodeNode_3>(this, args)
    }
}

impl Perform_2<tuple<usize>> for Action_8 {
    #[inline(always)]
    unsafe fn perform(this: *const Self, args: tuple<usize>) { Action_8::perform_usize(this, args) }
}

pub trait NewMove<T>: Sized {
    unsafe fn new_move(p1: T) -> Self;
}

impl<T: Copy, U: Copy> NewMove<IgnoreArgs<ReturnActionImpl<T, U>>> for IgnoreArgs<ReturnActionImpl<T, U>> {
    #[inline(always)]
    unsafe fn new_move(p1: Self) -> Self { IgnoreArgs::<ReturnActionImpl<T, U>>::new_move(p1) }
}

impl<T: Copy, U: Copy> NewCopy for IgnoreArgs<ReturnActionImpl<T, U>> {
    #[inline(always)]
    unsafe fn new_copy(p1: Self) -> Self { IgnoreArgs::<ReturnActionImpl<T, U>>::new_copy(p1) }
}

impl<T: Copy, U: Copy> Destroy<(), (), (), 0, 0, 0> for IgnoreArgs<ReturnActionImpl<T, U>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { IgnoreArgs::<ReturnActionImpl<T, U>>::destroy(this) }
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
    pub state: shared_ptr<ReturnActionImplState<R, U>>,
    pub _of: std::marker::PhantomData<(R, U)>,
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
pub struct ReturnActionImplState<R, U> {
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
    ///
    pub value: U,
}

impl ReturnActionImplState<i32, usize> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, input_value_in: i32) {
        (*this).input_value = input_value_in;
        (*this).value = (*this).input_value as usize;
    }
}

impl ReturnActionImplStateSharedArrayBuffer {
    #[inline]
    pub unsafe fn construct(this: *mut Self, input_value_in: Local<SharedArrayBuffer>) {
        (*this).input_value = input_value_in;
        (*this).value = implicit_cast_::<MaybeLocal<SharedArrayBuffer>>(MaybeLocal::<SharedArrayBuffer>::from_local(
            (*this).input_value,
        ));
    }
}

impl ReturnActionImplStateU32 {
    #[inline]
    pub unsafe fn construct(this: *mut Self, input_value_in: Maybe<u32>) {
        (*this).input_value = input_value_in;
        (*this).value = implicit_cast_::<Maybe<u32>>((*this).input_value);
    }
}

impl<R: Copy, U: Copy> ReturnActionImpl<R, U> {
    #[inline]
    pub unsafe fn new(input_value: R) -> Self
    where
        unique_ptr<ReturnActionImplState<R, U>, default_delete<ReturnActionImplState<R, U>>>: rt::Destroy,
        ReturnActionImplState<R, U>: Construct<R>,
        SharedPtrPointerVtable<
            *mut ReturnActionImplState<R, U>,
            shared_ptr_shared_ptr_default_delete<ReturnActionImplState<R, U>, ReturnActionImplState<R, U>>,
            allocator<ReturnActionImplState<R, U>>,
        >: memory::New<
                *mut ReturnActionImplState<R, U>,
                shared_ptr_shared_ptr_default_delete<ReturnActionImplState<R, U>, ReturnActionImplState<R, U>>,
                ReturnActionImplState<R, U>,
            >,
    {
        let p = rt::operator_new(size_of::<ReturnActionImplState<R, U>>()) as *mut ReturnActionImplState<R, U>;
        <ReturnActionImplState<R, U> as Construct<R>>::construct(p, input_value);
        Self {
            state: <shared_ptr<ReturnActionImplState<R, U>>>::with_p::<
                unique_ptr<ReturnActionImplState<R, U>, default_delete<ReturnActionImplState<R, U>>>,
                ReturnActionImplState<R, U>,
                shared_ptr_shared_ptr_default_delete<ReturnActionImplState<R, U>, ReturnActionImplState<R, U>>,
            >(p),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn call(self) -> U { (*self.state.arrow()).value }

    #[inline]
    pub unsafe fn new_move(p1: Self) -> Self {
        Self { state: <shared_ptr<ReturnActionImplState<R, U>>>::new_copy(p1.state), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn new_copy(p1: Self) -> Self {
        Self { state: <shared_ptr<ReturnActionImplState<R, U>>>::new_copy(p1.state), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        <shared_ptr<ReturnActionImplState<R, U>>>::destroy(&raw mut (*this).state);
    }
}

impl<R: Copy, U: Copy> rt::Destroy for ReturnActionImpl<R, U> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnActionImpl<R, U>) { ReturnActionImpl::<R, U>::destroy(this) }
}

/// Implements the Return(x) action for a mock function that returns type U,
/// but is only executed at most once. This allows us to store the original
/// value and move construct the return value type on the first (and only)
/// call.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnActionOnceImpl<R, U> {
    /// Move the input value to the heap and make it copyable.
    pub input_value: shared_ptr<R>,
    pub _of: std::marker::PhantomData<(R, U)>,
}

impl<R: Copy, U: Copy> ReturnActionOnceImpl<R, U> {
    #[inline]
    pub unsafe fn new(input_value: R) -> Self
    where
        unique_ptr<R, default_delete<R>>: rt::Destroy,
        SharedPtrPointerVtable<*mut R, shared_ptr_shared_ptr_default_delete<R, R>, allocator<R>>:
            memory::New<*mut R, shared_ptr_shared_ptr_default_delete<R, R>, R>,
    {
        Self {
            input_value: <shared_ptr<R>>::with_p::<
                unique_ptr<R, default_delete<R>>,
                R,
                shared_ptr_shared_ptr_default_delete<R, R>,
            >(rt::new_at(rt::operator_new(size_of::<R>()) as *mut R, input_value)),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn new_move(p1: Self) -> Self {
        Self { input_value: <shared_ptr<R>>::new_copy(p1.input_value), _of: std::marker::PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <shared_ptr<R>>::destroy(&raw mut (*this).input_value); }
}

impl ReturnActionOnceImpl<i32, usize> {
    #[inline]
    pub unsafe fn call_usize(this: *mut Self) -> usize { *(*this).input_value.deref() as usize }
}

impl<R: Copy> ReturnActionOnceImpl<R, R> {
    #[inline]
    pub unsafe fn call(this: *mut Self) -> R { *(*this).input_value.deref() }
}

impl<R: Copy, U: Copy> rt::Destroy for ReturnActionOnceImpl<R, U> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ReturnActionOnceImpl<R, U>) { ReturnActionOnceImpl::<R, U>::destroy(this) }
}

impl<R: Copy> ReturnAction<R> {
    #[inline]
    pub unsafe fn new(value: R) -> Self { Self { value } }

    #[inline]
    pub unsafe fn to_fn_once_action<T: Copy>(ret: *mut OnceAction<T>, this: *mut Self)
    where
        __allocation_guard<
            allocator<SharedPtrEmplaceVtable<OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<R, R>>>>,
            SharedPtrEmplaceVtable<OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<R, R>>>,
        >: rt::Destroy,
        unique_ptr<R, default_delete<R>>: rt::Destroy,
        T: Construct_17<OnceActionStdFunctionAdaptor<OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<R, R>>>>,
        SharedPtrEmplaceVtable<OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<R, R>>>: Construct_4<
                OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<R, R>>,
                OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<R, R>>,
                OnceActionIgnoreIncomingArguments<ReturnActionOnceImpl<R, R>>,
            >,
        SharedPtrPointerVtable<*mut R, shared_ptr_shared_ptr_default_delete<R, R>, allocator<R>>:
            memory::New<*mut R, shared_ptr_shared_ptr_default_delete<R, R>, R>,
    {
        // NOLINT
        OnceAction::<T>::construct_from_once_impl::<R>(
            ret,
            rt::scoped(ReturnActionOnceImpl::<R, R>::new((*this).value)).0,
        );
    }

    #[inline]
    pub unsafe fn to_fn_action<T: Copy, U: Copy>(ret: *mut Action<function_4<*mut Isolate, T, U>>, this: *const Self)
    where
        function_4<*mut Isolate, T, U>: rt::Destroy,
        unique_ptr<ReturnActionImplState<R, U>, default_delete<ReturnActionImplState<R, U>>>: rt::Destroy,
        __policy_func<unsafe fn(*const __policy_storage, *mut Isolate, T) -> U>:
            New_6 + Construct_9<IgnoreArgs<ReturnActionImpl<R, U>>>,
        ReturnActionImplState<R, U>: Construct<R>,
        SharedPtrPointerVtable<
            *mut ReturnActionImplState<R, U>,
            shared_ptr_shared_ptr_default_delete<ReturnActionImplState<R, U>, ReturnActionImplState<R, U>>,
            allocator<ReturnActionImplState<R, U>>,
        >: memory::New<
                *mut ReturnActionImplState<R, U>,
                shared_ptr_shared_ptr_default_delete<ReturnActionImplState<R, U>, ReturnActionImplState<R, U>>,
                ReturnActionImplState<R, U>,
            >,
    {
        // NOLINT
        Action::<function_4<*mut Isolate, T, U>>::construct_from_impl::<R>(
            ret,
            rt::scoped(ReturnActionImpl::<R, U>::new((*this).value)).0,
        );
    }
}

impl ReturnAction<i32> {
    #[inline]
    pub unsafe fn to_fn_once_action_usize(ret: *mut OnceAction<function_2<usize>>, this: *mut Self) {
        // NOLINT
        OnceAction::<function_2<usize>>::construct::<ReturnActionOnceImpl<i32, usize>, ReturnActionOnceImpl<i32, usize>>(
            ret,
            rt::scoped(ReturnActionOnceImpl::<i32, usize>::new((*this).value)).0,
        );
    }

    #[inline]
    pub unsafe fn to_fn_action_usize(ret: *mut Action<function_2<usize>>, this: *const Self) {
        // NOLINT
        Action::<function_2<usize>>::construct::<ReturnActionImpl<i32, usize>, ReturnActionImpl<i32, usize>>(
            ret,
            rt::scoped(ReturnActionImpl::<i32, usize>::new((*this).value)).0,
        );
    }
}

pub type ReturnActionImplSharedArrayBuffer = ReturnActionImpl<Local<SharedArrayBuffer>, MaybeLocal<SharedArrayBuffer>>;

pub type ReturnActionImplU32 = ReturnActionImpl<Maybe<u32>, Maybe<u32>>;

impl<R: Copy, U: Copy> NewMove<ReturnActionImpl<R, U>> for ReturnActionImpl<R, U> {
    #[inline(always)]
    unsafe fn new_move(p1: Self) -> Self { ReturnActionImpl::<R, U>::new_move(p1) }
}

impl<R: Copy, U: Copy> NewCopy for ReturnActionImpl<R, U> {
    #[inline(always)]
    unsafe fn new_copy(p1: Self) -> Self { ReturnActionImpl::<R, U>::new_copy(p1) }
}

impl<R: Copy, U: Copy> Destroy<(), (), (), 0, 0, 0> for ReturnActionImpl<R, U> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ReturnActionImpl::<R, U>::destroy(this) }
}

pub type ReturnActionImplStateSharedArrayBuffer =
    ReturnActionImplState<Local<SharedArrayBuffer>, MaybeLocal<SharedArrayBuffer>>;

pub type ReturnActionImplStateU32 = ReturnActionImplState<Maybe<u32>, Maybe<u32>>;

pub trait Construct<R>: Sized {
    unsafe fn construct(this: *mut Self, input_value_in: R);
}

impl Construct<i32> for ReturnActionImplState<i32, usize> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, input_value_in: i32) {
        ReturnActionImplState::<i32, usize>::construct(this, input_value_in)
    }
}

impl Construct<Local<SharedArrayBuffer>> for ReturnActionImplStateSharedArrayBuffer {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, input_value_in: Local<SharedArrayBuffer>) {
        ReturnActionImplStateSharedArrayBuffer::construct(this, input_value_in)
    }
}

impl Construct<Maybe<u32>> for ReturnActionImplStateU32 {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, input_value_in: Maybe<u32>) {
        ReturnActionImplStateU32::construct(this, input_value_in)
    }
}

pub type ReturnActionOnceImplU32 = ReturnActionOnceImpl<Maybe<u32>, Maybe<u32>>;

impl<R: Copy, U: Copy> New<ReturnActionOnceImpl<R, U>, false, (), (), (), false> for ReturnActionOnceImpl<R, U> {
    #[inline(always)]
    unsafe fn new(p1: Self) -> Self { ReturnActionOnceImpl::<R, U>::new_move(p1) }
}

impl<R: Copy, U: Copy> Destroy<(), (), (), 0, 0, 0> for ReturnActionOnceImpl<R, U> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ReturnActionOnceImpl::<R, U>::destroy(this) }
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
    pub unsafe fn to_fn_action<T: Copy>(ret: *mut Action<T>, this: Self)
    where
        T: New_4,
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
///
pub unsafe fn return_<R: Copy>(value: R) -> ReturnAction<R> { ReturnAction::new(value) }

/// Creates an action that does the default action for the give mock function.
#[inline]
pub unsafe fn do_default() -> DoDefaultAction { rt::zeroed!(DoDefaultAction) }
