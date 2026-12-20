// Copyright 2022 The Abseil Authors.
//
// Licensed under the Apache License, Version 2.0 (the "License");
// you may not use this file except in compliance with the License.
// You may obtain a copy of the License at
//
//      https://www.apache.org/licenses/LICENSE-2.0
//
// Unless required by applicable law or agreed to in writing, software
// distributed under the License is distributed on an "AS IS" BASIS,
// WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
// See the License for the specific language governing permissions and
// limitations under the License.
//
// -----------------------------------------------------------------------------
// File: any_invocable.h
// -----------------------------------------------------------------------------
//
// This header file defines an `absl::AnyInvocable` type that assumes ownership
// and wraps an object of an invocable type. (Invocable types adhere to the
// concept specified in https://en.cppreference.com/w/cpp/concepts/invocable.)
//
// In general, prefer `absl::AnyInvocable` when you need a type-erased
// function parameter that needs to take ownership of the type.
//
// NOTE: `absl::AnyInvocable` is similar to the C++23 `std::move_only_function`
// abstraction, but has a slightly different API and is not designed to be a
// drop-in replacement or backfill of that type.
//
// Credits to Matt Calabrese (https://github.com/mattcalabrese) for the original
// implementation.
//
// From third_party/abseil-cpp/absl/functional/any_invocable.h

use crate::include::v8_maybe;
use crate::lib::absl::functional::internal::any_invocable::{
    ConstructMove, ConversionConstruct, CoreImpl, Impl_2, TypeErasedState,
};
use crate::lib::absl::types::span::Span;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::src::heap::memory_pool;

/// absl::AnyInvocable
///
/// `absl::AnyInvocable` is a functional wrapper type, like `std::function`, that
/// assumes ownership of an invocable object. Unlike `std::function`, an
/// `absl::AnyInvocable` is more type-safe and provides the following additional
/// benefits:
///
/// * Properly adheres to const correctness of the underlying type
/// * Is move-only so avoids concurrency problems with copied invocables and
///   unnecessary copies in general.
/// * Supports reference qualifiers allowing it to perform unique actions (noted
///   below).
///
/// `absl::AnyInvocable` is a template, and an `absl::AnyInvocable` instantiation
/// may wrap any invocable object with a compatible function signature, e.g.
/// having arguments and return types convertible to types matching the
/// `absl::AnyInvocable` signature, and also matching any stated reference
/// qualifiers, as long as that type is moveable. It therefore provides broad
/// type erasure for functional objects.
///
/// An `absl::AnyInvocable` is typically used as a type-erased function parameter
/// for accepting various functional objects:
///
/// // Define a function taking an AnyInvocable parameter.
/// void my_func(absl::AnyInvocable<int()> f) {
///   ...
/// };
///
/// // That function can accept any invocable type:
///
/// // Accept a function reference. We don't need to move a reference.
/// int func1() { return 0; };
/// my_func(func1);
///
/// // Accept a lambda. We use std::move here because otherwise my_func would
/// // copy the lambda.
/// auto lambda = []() { return 0; };
/// my_func(std::move(lambda));
///
/// // Accept a function pointer. We don't need to move a function pointer.
/// func2 = &func1;
/// my_func(func2);
///
/// // Accept an std::function by moving it. Note that the lambda is copyable
/// // (satisfying std::function requirements) and moveable (satisfying
/// // absl::AnyInvocable requirements).
/// std::function<int()> func6 = []() { return 0; };
/// my_func(std::move(func6));
///
/// `AnyInvocable` also properly respects `const` qualifiers, reference
/// qualifiers, and the `noexcept` specification  as part of the user-specified
/// function type (e.g. `AnyInvocable<void() const && noexcept>`). These
/// qualifiers will be applied to the `AnyInvocable` object's `operator()`, and
/// the underlying invocable must be compatible with those qualifiers.
///
/// Comparison of const and non-const function types:
///
///   // Store a closure inside of `func` with the function type `int()`.
///   // Note that we have made `func` itself `const`.
///   const AnyInvocable<int()> func = [](){ return 0; };
///
///   func();  // Compile-error: the passed type `int()` isn't `const`.
///
///   // Store a closure inside of `const_func` with the function type
///   // `int() const`.
///   // Note that we have also made `const_func` itself `const`.
///   const AnyInvocable<int() const> const_func = [](){ return 0; };
///
///   const_func();  // Fine: `int() const` is `const`.
///
/// In the above example, the call `func()` would have compiled if
/// `std::function` were used even though the types are not const compatible.
/// This is a bug, and using `absl::AnyInvocable` properly detects that bug.
///
/// In addition to affecting the signature of `operator()`, the `const` and
/// reference qualifiers of the function type also appropriately constrain which
/// kinds of invocable objects you are allowed to place into the `AnyInvocable`
/// instance. If you specify a function type that is const-qualified, then
/// anything that you attempt to put into the `AnyInvocable` must be callable on
/// a `const` instance of that type.
///
/// Constraint example:
///
///   // Fine because the lambda is callable when `const`.
///   AnyInvocable<int() const> func = [=](){ return 0; };
///
///   // This is a compile-error because the lambda isn't callable when `const`.
///   AnyInvocable<int() const> error = [=]() mutable { return 0; };
///
/// An `&&` qualifier can be used to express that an `absl::AnyInvocable`
/// instance should be invoked at most once:
///
///   // Invokes `continuation` with the logical result of an operation when
///   // that operation completes (common in asynchronous code).
///   void CallOnCompletion(AnyInvocable<void(int)&&> continuation) {
///     int result_of_foo = foo();
///
///     // `std::move` is required because the `operator()` of `continuation` is
///     // rvalue-reference qualified.
///     std::move(continuation)(result_of_foo);
///   }
///
/// Attempting to call `absl::AnyInvocable` multiple times in such a case
/// results in undefined behavior.
///
/// Invoking an empty `absl::AnyInvocable` results in undefined behavior:
///
///   // Create an empty instance using the default constructor.
///   AnyInvocable<void()> empty;
///   empty();  // WARNING: Undefined behavior!
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnyInvocable<T> {
    pub base: T,
}

pub type AnyInvocable_2 = AnyInvocable<Impl_2<unsafe fn(*mut TypeErasedState, *mut string_view, *mut Span<string>)>>;

impl<T: Copy> AnyInvocable<Impl_2<T>> {
    /// Constructs the `AnyInvocable` from an existing `AnyInvocable` by a move.
    /// Note that `f` is not guaranteed to be empty after move-construction,
    /// although it may be.
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self)
    where
        CoreImpl<T>: ConstructMove,
    {
        Impl_2::<T>::construct_move(this as *mut Impl_2<T>, other as *mut Impl_2<T>);
    }
}

impl<T: Copy> AnyInvocable<T> {
    /// Constructs an `AnyInvocable` from an invocable object.
    ///
    /// Upon construction, `*this` is only empty if `f` is a function pointer or
    /// member pointer type and is null, or if `f` is an `AnyInvocable` that is
    /// empty.
    #[inline]
    pub unsafe fn new<F: Copy>(f: *mut F) -> Self
    where
        T: New<F>,
    {
        Self { base: <T as New<F>>::new(rt::zeroed!(ConversionConstruct), f) }
    }

    #[inline]
    pub unsafe fn construct<F: Copy>(this: *mut Self, f: *mut F)
    where
        T: Construct<F>,
    {
        <T as Construct<F>>::construct(this as *mut T, rt::zeroed!(ConversionConstruct), f);
    }

    // Destructor

    /// If not empty, destroys the target.
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        T: Destroy,
    {
        <T as Destroy>::destroy(this as *mut T);
    }
}

impl<T: Copy> rt::Destroy for AnyInvocable<T>
where
    T: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut AnyInvocable<T>) { AnyInvocable::<T>::destroy(this) }
}

impl<T: Copy> memory_pool::ConstructMove<*mut AnyInvocable<Impl_2<T>>, 0, (), (), (), (), (), (), (), (), (), ()>
    for AnyInvocable<Impl_2<T>>
where
    CoreImpl<T>: ConstructMove,
{
    #[inline(always)]
    unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        AnyInvocable::<Impl_2<T>>::construct_move(this, other)
    }
}

pub trait New<F>: Sized {
    unsafe fn new(p1: ConversionConstruct, f: *mut F) -> Self;
}

pub trait Construct<F>: Sized {
    unsafe fn construct(this: *mut Self, p1: ConversionConstruct, f: *mut F);
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

impl<T: Copy> v8_maybe::Destroy<(), (), (), 0, 0, 0> for AnyInvocable<T>
where
    T: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { AnyInvocable::<T>::destroy(this) }
}
