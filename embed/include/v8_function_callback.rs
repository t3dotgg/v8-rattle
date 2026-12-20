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
    pub _of: std::marker::PhantomData<T>,
}

rt::forward!(ReturnValue<Value> as Set<f64>: set(this: *mut Self, i: f64) = ReturnValue::<Value>::set_f64);

impl<T: Copy> Set<i32> for ReturnValue<T> {
    #[inline(always)]
    unsafe fn set(this: *mut Self, i: i32) { ReturnValue::<T>::set_i32(this, i) }
}

rt::forward!(ReturnValue<Value> as Set<isize>: set(this: *mut Self, i: isize) = ReturnValue::<Value>::set_isize);

rt::forward!(ReturnValue<Value> as Set<u32>: set(this: *mut Self, i: u32) = ReturnValue::<Value>::set_u32);

impl<T: Copy> Set<bool> for ReturnValue<T> {
    #[inline(always)]
    unsafe fn set(this: *mut Self, value: bool) { ReturnValue::<T>::set_bool(this, value) }
}
