// Copyright 2022 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Originally in Chromium as "base/functional/function_ref.h"
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/functional/function-ref.h

use crate::src::utils::boxed_float::Float32;
use crate::test_::unittests::copies::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_efbbf;

// A non-owning reference to any invocable object (e.g. function pointer, method
// pointer, functor, lambda, et cetera) suitable for use as a type-erased
// argument to ForEach-style functions or other visitor patterns that:
//
// - do not need to copy or take ownership of the argument
// - synchronously call the invocable that was passed as an argument
//
// `base::FunctionRef` makes no heap allocations: it is trivially copyable and
// should be passed by value.
//
// `base::FunctionRef` has no null/empty state: a `base::FunctionRef` is always
// valid to invoke.
//
// The usual lifetime precautions for other non-owning references types (e.g.
// `std::string_view`, `base::span`) also apply to `base::FunctionRef`.
// `base::FunctionRef` should typically be used as an argument; returning a
// `base::FunctionRef` or storing a `base::FunctionRef` as a field is dangerous
// and likely to result in lifetime bugs.
//
// `base::RepeatingCallback` and `base::BindRepeating()` is another common way
// to represent type-erased invocable objects. In contrast, it requires a heap
// allocation and is not trivially copyable. It should be used when there are
// ownership requirements (e.g. partial application of arguments to a function
// stored for asynchronous execution).
//
// Note: `base::FunctionRef` is similar to `absl::FunctionRef<R(Args...)>`, but
// with stricter conversions between function types. Return type conversions are
// allowed (e.g. `int` -> `bool`, `Derived*` -> `Base*`); other than that,
// function parameter types must match exactly, and return values may not be
// silently discarded, e.g. `absl::FunctionRef` allows the following:
//
//   // Silently discards `42`.
//   [] (absl::FunctionRef<void()> r) {
//     r();
//   }([] { return 42; });
//
// But with `base::FunctionRef`:
//
//   // Does not compile!
//   [] (base::FunctionRef<void()> r) {
//     r();
//   }([] { return 42; });
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionRef_fn {
    pub wrapped_func_ref_: absl_FunctionRef_fn_efbbf,
}

impl FunctionRef_fn {
    // Constructs a reference to the given function pointer. This constructor
    // serves to exclude this case from lifetime analysis, since the underlying
    // code pointed to by a function pointer is safe to invoke even if the
    // lifetime of the pointer provided doesn't outlive us, e.g.:
    //   `const FunctionRef<void(int)> ref = +[](int i) { ... };`
    // Without this constructor, the above code would warn about dangling refs.
    // TODO(pkasting): Also support ptr-to-member-functions; this requires changes
    // in `absl::FunctionRef` or else rewriting this class to not use that one.
    #[inline]
    pub unsafe fn new_fn(func: Option<unsafe fn(u32, u32) -> Float32>) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_efbbf::new_fn_void_0(func) }
    }

    #[inline]
    pub unsafe fn call(self, args: Float32, args_2: Float32) -> Float32 { self.wrapped_func_ref_.call(args, args_2) }
}
