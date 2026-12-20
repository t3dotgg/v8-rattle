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

use crate::lib::third_party::abseil_cpp::absl::functional::internal::any_invocable::{
    ConversionConstruct, CoreImpl_0_9a01, CoreImpl_0_void_ce91, Impl, Impl_fn,
};
use crate::third_party::fuzztest::src::fuzztest::internal::registry::{
    RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda, RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda,
    RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda,
};
use crate::third_party::fuzztest::src::fuzztest::internal::runtime::{
    FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245, FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1076,
    FuzzTestFuzzerImpl_RunOneInput_Lambda, Runtime_ctor_Lambda_244,
};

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

impl rt::Destroy for AnyInvocable<Impl<CoreImpl_0_9a01>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut AnyInvocable<Impl<CoreImpl_0_9a01>>) {
        AnyInvocable::<Impl<CoreImpl_0_9a01>>::absl_dtor_9c901(this)
    }
}

impl rt::Destroy for AnyInvocable<Impl_fn> {
    #[inline(always)]
    unsafe fn destroy(this: *mut AnyInvocable<Impl_fn>) { AnyInvocable::<Impl_fn>::absl_dtor_c89b1(this) }
}

impl rt::Destroy for AnyInvocable<Impl<CoreImpl_0_void_ce91>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut AnyInvocable<Impl<CoreImpl_0_void_ce91>>) {
        AnyInvocable::<Impl<CoreImpl_0_void_ce91>>::absl_dtor_df33e(this)
    }
}

impl AnyInvocable<Impl<CoreImpl_0_9a01>> {
    /// Constructs the `AnyInvocable` from an existing `AnyInvocable` by a move.
    /// Note that `f` is not guaranteed to be empty after move-construction,
    /// although it may be.
    #[inline]
    pub unsafe fn absl_ctor_AnyInvocable_fn_ref_11b32(this: *mut Self, p1: *mut Self) {
        Impl::<CoreImpl_0_9a01>::internal_any_invocable_ctor_Impl_fn_ref_7b996(
            this as *mut Impl<CoreImpl_0_9a01>,
            p1 as *mut Impl<CoreImpl_0_9a01>,
        );
    }

    /// Constructs an `AnyInvocable` from an invocable object.
    ///
    /// Upon construction, `*this` is only empty if `f` is a function pointer or
    /// member pointer type and is null, or if `f` is an `AnyInvocable` that is
    /// empty.
    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_196_c38e5(
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_0d37_Lambda,
    ) -> Self {
        Self {
            base: Impl::<CoreImpl_0_9a01>::internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_25bb3(
                rt::zeroed!(ConversionConstruct),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_196_f2e22(
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_81c0_Lambda,
    ) -> Self {
        Self {
            base: Impl::<CoreImpl_0_9a01>::internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_1fd6c(
                rt::zeroed!(ConversionConstruct),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_196_a721c(
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_f6ae_Lambda,
    ) -> Self {
        Self {
            base: Impl::<CoreImpl_0_9a01>::internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_98d95(
                rt::zeroed!(ConversionConstruct),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_196_b3fe8(
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_fcce_Lambda,
    ) -> Self {
        Self {
            base: Impl::<CoreImpl_0_9a01>::internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_15d2d(
                rt::zeroed!(ConversionConstruct),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_196_97a0b(
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_713d_Lambda,
    ) -> Self {
        Self {
            base: Impl::<CoreImpl_0_9a01>::internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_b6273(
                rt::zeroed!(ConversionConstruct),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_196_b155c(
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_3218_Lambda,
    ) -> Self {
        Self {
            base: Impl::<CoreImpl_0_9a01>::internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_67078(
                rt::zeroed!(ConversionConstruct),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_196_f87f1(
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_e9cb_Lambda,
    ) -> Self {
        Self {
            base: Impl::<CoreImpl_0_9a01>::internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_fc560(
                rt::zeroed!(ConversionConstruct),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_196_837d4(
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_e919_Lambda,
    ) -> Self {
        Self {
            base: Impl::<CoreImpl_0_9a01>::internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_f29e7(
                rt::zeroed!(ConversionConstruct),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_196_74ba9(
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_4c18_Lambda,
    ) -> Self {
        Self {
            base: Impl::<CoreImpl_0_9a01>::internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_ce317(
                rt::zeroed!(ConversionConstruct),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_196_70436(
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_cf0d_Lambda,
    ) -> Self {
        Self {
            base: Impl::<CoreImpl_0_9a01>::internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_4f7b4(
                rt::zeroed!(ConversionConstruct),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_196_f3817(
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_6b27_Lambda,
    ) -> Self {
        Self {
            base: Impl::<CoreImpl_0_9a01>::internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_30842(
                rt::zeroed!(ConversionConstruct),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_196_c585f(
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_6d21_Lambda,
    ) -> Self {
        Self {
            base: Impl::<CoreImpl_0_9a01>::internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_91b64(
                rt::zeroed!(ConversionConstruct),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_196_ecf0c(
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_8eb7_Lambda,
    ) -> Self {
        Self {
            base: Impl::<CoreImpl_0_9a01>::internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_ea0f5(
                rt::zeroed!(ConversionConstruct),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_196_97e7f(
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_94d6_Lambda,
    ) -> Self {
        Self {
            base: Impl::<CoreImpl_0_9a01>::internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_6cfde(
                rt::zeroed!(ConversionConstruct),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_196_f9cfb(
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_861e_Lambda,
    ) -> Self {
        Self {
            base: Impl::<CoreImpl_0_9a01>::internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_ae4f9(
                rt::zeroed!(ConversionConstruct),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_196_67864(
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_ff78_Lambda,
    ) -> Self {
        Self {
            base: Impl::<CoreImpl_0_9a01>::internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_5041b(
                rt::zeroed!(ConversionConstruct),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_196_d0200(
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_8708_Lambda,
    ) -> Self {
        Self {
            base: Impl::<CoreImpl_0_9a01>::internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_57e73(
                rt::zeroed!(ConversionConstruct),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_196_dd474(
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_9c4a_Lambda,
    ) -> Self {
        Self {
            base: Impl::<CoreImpl_0_9a01>::internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_50df3(
                rt::zeroed!(ConversionConstruct),
                f,
            ),
        }
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_196_fea71(
        f: *mut RegistrationToken_GetFuzzTestFuzzerFactory_bd2d_Lambda,
    ) -> Self {
        Self {
            base: Impl::<CoreImpl_0_9a01>::internal_any_invocable_new_Lambda_ConversionConstruct_Lambda_ref_765_d2fef(
                rt::zeroed!(ConversionConstruct),
                f,
            ),
        }
    }

    // Destructor

    /// If not empty, destroys the target.
    #[inline]
    pub unsafe fn absl_dtor_9c901(this: *mut Self) {
        Impl::<CoreImpl_0_9a01>::internal_any_invocable_dtor_2aa03(this as *mut Impl<CoreImpl_0_9a01>);
    }
}

impl AnyInvocable<Impl<CoreImpl_0_void_ce91>> {
    #[inline]
    pub unsafe fn absl_ctor_AnyInvocable_fn_ref_d609e(this: *mut Self, p1: *mut Self) {
        Impl::<CoreImpl_0_void_ce91>::internal_any_invocable_ctor_Impl_fn_ref_8b812(
            this as *mut Impl<CoreImpl_0_void_ce91>,
            p1 as *mut Impl<CoreImpl_0_void_ce91>,
        );
    }

    #[inline]
    pub unsafe fn absl_ctor_Lambda_void_Lambda_ref_196_8767f(this: *mut Self, f: *mut Runtime_ctor_Lambda_244) {
        Impl::<CoreImpl_0_void_ce91>::ctor_Lambda(
            this as *mut Impl<CoreImpl_0_void_ce91>,
            rt::zeroed!(ConversionConstruct),
            f,
        );
    }

    #[inline]
    pub unsafe fn absl_dtor_df33e(this: *mut Self) {
        Impl::<CoreImpl_0_void_ce91>::internal_any_invocable_dtor_0c6cb(this as *mut Impl<CoreImpl_0_void_ce91>);
    }
}

impl AnyInvocable<Impl_fn> {
    #[inline]
    pub unsafe fn absl_ctor_Lambda_void_Lambda_ref_196_c0fb5(
        this: *mut Self,
        f: *mut FuzzTestFuzzerImpl_RunInUnitTestMode_Lambda_1076,
    ) {
        Impl_fn::internal_any_invocable_ctor_Lambda_ConversionConstruct_Lambda_ref_772_76297(
            this as *mut Impl_fn,
            rt::zeroed!(ConversionConstruct),
            f,
        );
    }

    #[inline]
    pub unsafe fn absl_ctor_Lambda_void_Lambda_ref_196_70df3(
        this: *mut Self,
        f: *mut FuzzTestFuzzerImpl_RunOneInput_Lambda,
    ) {
        Impl_fn::internal_any_invocable_ctor_Lambda_ConversionConstruct_Lambda_ref_772_9eeb7(
            this as *mut Impl_fn,
            rt::zeroed!(ConversionConstruct),
            f,
        );
    }

    #[inline]
    pub unsafe fn absl_new_Lambda_void_Lambda_ref_196_24055(
        f: *mut FuzzTestFuzzerImpl_RunInFuzzingMode_Lambda_1245,
    ) -> Self {
        Self { base: Impl_fn::new_Lambda(rt::zeroed!(ConversionConstruct), f) }
    }

    #[inline]
    pub unsafe fn absl_dtor_c89b1(this: *mut Self) { Impl_fn::dtor(this as *mut Impl_fn); }
}
