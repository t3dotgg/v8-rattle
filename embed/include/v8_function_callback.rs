// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From include/v8-function-callback.h
// What libv8.so has in another form than include/v8_function_callback.rs, or alone.

use super::*;

/// The argument information given to function call callbacks.  This
/// class provides access to information about the context of the call,
/// including the receiver, the number and values of arguments, and
/// the holder of the function.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionCallbackInfo<T> {
    /// Declare as mutable to let GC modify the contents of the slots even though
    /// it's not possible to change values via this class.
    /// Define the array size as 1 to make it clear that we are going to access
    /// it out-of-bounds from both sides anyway.
    pub values: [usize; 1],
    pub _of: PhantomData<T>,
}
