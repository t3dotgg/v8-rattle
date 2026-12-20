// Copyright 2022 The Chromium Authors
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// Originally in Chromium as "base/functional/function_ref.h"
// Slightly adapted for inclusion in V8.
// Copyright 2025 the V8 project authors. All rights reserved.
//
// From src/base/functional/function-ref.h

use crate::lib::absl::functional::function_ref;
use crate::src::base::functional::function_ref::FunctionRef;
use crate::src::utils::boxed_float::Float32;

impl FunctionRef<unsafe fn(usize, u32, u32) -> Float32> {
    /// Constructs a reference to the given function pointer. This constructor
    /// serves to exclude this case from lifetime analysis, since the underlying
    /// code pointed to by a function pointer is safe to invoke even if the
    /// lifetime of the pointer provided doesn't outlive us, e.g.:
    ///   `const FunctionRef<void(int)> ref = +[](int i) { ... };`
    /// Without this constructor, the above code would warn about dangling refs.
    /// TODO(pkasting): Also support ptr-to-member-functions; this requires changes
    /// in `absl::FunctionRef` or else rewriting this class to not use that one.
    #[inline]
    pub unsafe fn from_fn(func: Option<unsafe fn(u32, u32) -> Float32>) -> Self {
        Self { wrapped_func_ref: function_ref::FunctionRef::<unsafe fn(usize, u32, u32) -> Float32>::from_fn(func) }
    }

    #[inline]
    pub unsafe fn call_float32(self, args: Float32, args_2: Float32) -> Float32 {
        self.wrapped_func_ref.call_float32(args, args_2)
    }
}
