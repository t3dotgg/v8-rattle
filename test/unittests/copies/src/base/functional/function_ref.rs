// Copyright 2022 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Originally in Chromium as "base/functional/function_ref.h"
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/functional/function-ref.h

use crate::lib::third_party::abseil_cpp::absl::functional::function_ref::absl_FunctionRef_fn_efbbf;
use crate::src::base::functional::function_ref::base_FunctionRef_fn_50d3d;
use crate::src::utils::boxed_float::Float32;

impl base_FunctionRef_fn_50d3d {
    /// Constructs a reference to the given function pointer. This constructor
    /// serves to exclude this case from lifetime analysis, since the underlying
    /// code pointed to by a function pointer is safe to invoke even if the
    /// lifetime of the pointer provided doesn't outlive us, e.g.:
    ///   `const FunctionRef<void(int)> ref = +[](int i) { ... };`
    /// Without this constructor, the above code would warn about dangling refs.
    /// TODO(pkasting): Also support ptr-to-member-functions; this requires changes
    /// in `absl::FunctionRef` or else rewriting this class to not use that one.
    #[inline]
    pub unsafe fn new_fn(func: Option<unsafe fn(u32, u32) -> Float32>) -> Self {
        Self { wrapped_func_ref_: absl_FunctionRef_fn_efbbf::new_fn_void_0(func) }
    }

    #[inline]
    pub unsafe fn call_Float32(self, args: Float32, args_2: Float32) -> Float32 {
        self.wrapped_func_ref_.call_Float32(args, args_2)
    }
}
