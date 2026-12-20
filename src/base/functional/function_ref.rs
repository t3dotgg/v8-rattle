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
use crate::lib::absl::functional::function_ref::New;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::compiler::heap_refs::JSFunctionRef;
use crate::src::maglev::maglev_graph_builder::MaglevGraphBuilder;
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_reducer::{
    BranchResult, MaglevReducerBranchBuilder, MaglevReducerEagerDeoptFrameScope, MaglevReducerLazyDeoptFrameScope,
    ReduceResult,
};
use crate::src::utils::boxed_float::Float32;

/// A non-owning reference to any invocable object (e.g. function pointer, method
/// pointer, functor, lambda, et cetera) suitable for use as a type-erased
/// argument to ForEach-style functions or other visitor patterns that:
///
/// - do not need to copy or take ownership of the argument
/// - synchronously call the invocable that was passed as an argument
///
/// `base::FunctionRef` makes no heap allocations: it is trivially copyable and
/// should be passed by value.
///
/// `base::FunctionRef` has no null/empty state: a `base::FunctionRef` is always
/// valid to invoke.
///
/// The usual lifetime precautions for other non-owning references types (e.g.
/// `std::string_view`, `base::span`) also apply to `base::FunctionRef`.
/// `base::FunctionRef` should typically be used as an argument; returning a
/// `base::FunctionRef` or storing a `base::FunctionRef` as a field is dangerous
/// and likely to result in lifetime bugs.
///
/// `base::RepeatingCallback` and `base::BindRepeating()` is another common way
/// to represent type-erased invocable objects. In contrast, it requires a heap
/// allocation and is not trivially copyable. It should be used when there are
/// ownership requirements (e.g. partial application of arguments to a function
/// stored for asynchronous execution).
///
/// Note: `base::FunctionRef` is similar to `absl::FunctionRef<R(Args...)>`, but
/// with stricter conversions between function types. Return type conversions are
/// allowed (e.g. `int` -> `bool`, `Derived*` -> `Base*`); other than that,
/// function parameter types must match exactly, and return values may not be
/// silently discarded, e.g. `absl::FunctionRef` allows the following:
///
///   // Silently discards `42`.
///   [] (absl::FunctionRef<void()> r) {
///     r();
///   }([] { return 42; });
///
/// But with `base::FunctionRef`:
///
///   // Does not compile!
///   [] (base::FunctionRef<void()> r) {
///     r();
///   }([] { return 42; });
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionRef<T> {
    pub wrapped_func_ref: function_ref::FunctionRef<T>,
}

pub type FunctionRef_2 = FunctionRef<unsafe fn(usize, *mut ValueNode) -> bool>;

pub type FunctionRef_3 = FunctionRef<unsafe fn(usize, u32, u32) -> Float32>;

pub type FunctionRef_4 = FunctionRef<unsafe fn(usize, *mut MaglevReducerBranchBuilder<MaglevGraphBuilder>) -> i32>;

pub type FunctionRef_5 = FunctionRef<
    unsafe fn(
        *mut MaglevReducerEagerDeoptFrameScope<MaglevGraphBuilder>,
        usize,
        usize,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
    ),
>;

pub type FunctionRef_6 = FunctionRef<
    unsafe fn(
        *mut MaglevReducerLazyDeoptFrameScope<MaglevGraphBuilder>,
        usize,
        usize,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
        *mut ValueNode,
    ),
>;

pub type FunctionRef_7 = FunctionRef<unsafe fn(usize, i32) -> ReduceResult>;

pub type FunctionRef_8 = FunctionRef<unsafe fn(usize, *mut ValueNode) -> ReduceResult>;

pub type FunctionRef_9 = FunctionRef<unsafe fn(usize, *mut ValueNode, *mut ValueNode) -> ReduceResult>;

pub type FunctionRef_10 = FunctionRef<unsafe fn(usize, usize, i32)>;

pub type FunctionRef_11 = FunctionRef<unsafe fn(usize, u8, u8)>;

impl<T: Copy> FunctionRef<T> {
    /// `LIFETIME_BOUND` is important; since `FunctionRef` retains
    /// only a reference to `functor`, `functor` must outlive `this`.
    #[inline]
    pub unsafe fn new<Functor: Copy>(functor: *const Functor) -> Self
    where
        function_ref::FunctionRef<T>: New<*const Functor, *const Functor>,
    {
        Self { wrapped_func_ref: function_ref::FunctionRef::<T>::new::<*const Functor, *const Functor>(functor) }
    }
}

impl<T: Copy> FunctionRef<unsafe fn(usize) -> T> {
    #[inline]
    pub unsafe fn call(self) -> T { self.wrapped_func_ref.call_2() }
}

impl<T: Copy, U: Copy> FunctionRef<unsafe fn(usize, T) -> U> {
    #[inline]
    pub unsafe fn call_2(self, args: T) -> U { self.wrapped_func_ref.call_3(args) }
}

impl FunctionRef_4 {
    #[inline]
    pub unsafe fn call_branch_builder(self, args: *mut MaglevReducerBranchBuilder<MaglevGraphBuilder>) -> BranchResult {
        self.wrapped_func_ref.call_branch_builder(args)
    }
}

impl<T: Copy>
    FunctionRef<
        unsafe fn(
            *mut T,
            usize,
            usize,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
            *mut ValueNode,
        ),
    >
{
    #[inline]
    pub unsafe fn call_value_node_js_function_ref(
        ret: *mut T,
        this: Self,
        args: JSFunctionRef,
        args_2: *mut ValueNode,
        args_3: *mut ValueNode,
        args_4: *mut ValueNode,
        args_5: *mut ValueNode,
        args_6: *mut ValueNode,
        args_7: *mut ValueNode,
    ) {
        function_ref::FunctionRef::<
            unsafe fn(
                *mut T,
                usize,
                usize,
                *mut ValueNode,
                *mut ValueNode,
                *mut ValueNode,
                *mut ValueNode,
                *mut ValueNode,
                *mut ValueNode,
            ),
        >::call_value_node_js_function_ref(
            ret,
            this.wrapped_func_ref,
            args,
            args_2,
            args_3,
            args_4,
            args_5,
            args_6,
            args_7,
        );
    }
}

impl FunctionRef_9 {
    #[inline]
    pub unsafe fn call_value_node_fn(self, args: *mut ValueNode, args_2: *mut ValueNode) -> ReduceResult {
        self.wrapped_func_ref.call_value_node_fn(args, args_2)
    }
}

impl FunctionRef<unsafe fn(usize, u32)> {
    #[inline]
    pub unsafe fn call_u32(self, args: u32) { self.wrapped_func_ref.call_4(args); }
}

impl FunctionRef_10 {
    #[inline]
    pub unsafe fn call_usize(self, args: usize, args_2: i32) { self.wrapped_func_ref.call(args, args_2); }
}

impl FunctionRef_11 {
    #[inline]
    pub unsafe fn call_register(self, args: Register, args_2: Register) {
        self.wrapped_func_ref.call_register(args, args_2);
    }
}
