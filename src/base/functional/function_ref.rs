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
use crate::src::base::small_vector;
use crate::src::codegen::x64::register_x64::Register;
use crate::src::compiler::heap_refs::JSFunctionRef;
use crate::src::maglev::maglev_graph_builder::{
    MaglevGraphBuilder, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure,
    MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2, MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3,
    TryBuildNamedAccessClosure,
};
use crate::src::maglev::maglev_graph_optimizer::{MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer};
use crate::src::maglev::maglev_ir::ValueNode;
use crate::src::maglev::maglev_reducer::{
    BranchBuilder, MaglevReducerEagerDeoptFrameScope, MaglevReducerLazyDeoptFrameScope, ReduceResult,
    TryWithArrayIterationArgsClosure, TryWithArrayIterationArgsClosure_2,
};
use rt::{Place as _, Ptr, Text as _};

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

rt::keeps!([T: Copy] FunctionRef<T> = T, wrapped_func_ref);

pub type FunctionRef_2 = FunctionRef<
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

pub type FunctionRef_3 = FunctionRef<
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

impl<T: Copy> FunctionRef<T> {
    /// `LIFETIME_BOUND` is important; since `FunctionRef` retains
    /// only a reference to `functor`, `functor` must outlive `this`.
    #[inline]
    pub unsafe fn new<Functor: Copy>(functor: Ptr<Functor>) -> Self
    where
        function_ref::FunctionRef<T>: New<Functor, Ptr<Functor>>,
    {
        Self { wrapped_func_ref: function_ref::FunctionRef::<T>::new::<Ptr<Functor>, Functor>(functor) }
    }
}

impl FunctionRef<unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32> {
    #[inline]
    pub unsafe fn from_try_build_proxy_property_access_closure_2(
        functor: Ptr<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure>,
    ) -> Self {
        Self {
            wrapped_func_ref: function_ref::FunctionRef::<
                unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32,
            >::from_try_build_proxy_property_access_closure_2(functor),
        }
    }

    #[inline]
    pub unsafe fn from_try_build_proxy_property_access_closure(
        functor: Ptr<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure>,
    ) -> Self {
        Self {
            wrapped_func_ref: function_ref::FunctionRef::<
                unsafe fn(usize, *mut BranchBuilder<MaglevGraphBuilder>) -> i32,
            >::from_try_build_proxy_property_access_closure(functor),
        }
    }
}

impl FunctionRef<unsafe fn(usize) -> ReduceResult> {
    #[inline]
    pub unsafe fn from_try_build_named_access_closure(functor: Ptr<TryBuildNamedAccessClosure>) -> Self {
        Self {
            wrapped_func_ref:
                function_ref::FunctionRef::<unsafe fn(usize) -> ReduceResult>::from_try_build_named_access_closure(
                    functor,
                ),
        }
    }

    #[inline]
    pub unsafe fn from_try_build_named_access_closure_6(functor: Ptr<TryBuildNamedAccessClosure>) -> Self {
        Self {
            wrapped_func_ref:
                function_ref::FunctionRef::<unsafe fn(usize) -> ReduceResult>::from_try_build_named_access_closure_6(
                    functor,
                ),
        }
    }

    #[inline]
    pub unsafe fn from_try_build_named_access_closure_4(functor: Ptr<TryBuildNamedAccessClosure>) -> Self {
        Self {
            wrapped_func_ref:
                function_ref::FunctionRef::<unsafe fn(usize) -> ReduceResult>::from_try_build_named_access_closure_4(
                    functor,
                ),
        }
    }

    #[inline]
    pub unsafe fn from_try_build_named_access_closure_5(functor: Ptr<TryBuildNamedAccessClosure>) -> Self {
        Self {
            wrapped_func_ref:
                function_ref::FunctionRef::<unsafe fn(usize) -> ReduceResult>::from_try_build_named_access_closure_5(
                    functor,
                ),
        }
    }

    #[inline]
    pub unsafe fn from_try_build_named_access_closure_3(functor: Ptr<TryBuildNamedAccessClosure>) -> Self {
        Self {
            wrapped_func_ref:
                function_ref::FunctionRef::<unsafe fn(usize) -> ReduceResult>::from_try_build_named_access_closure_3(
                    functor,
                ),
        }
    }

    #[inline]
    pub unsafe fn from_try_build_named_access_closure_2(functor: Ptr<TryBuildNamedAccessClosure>) -> Self {
        Self {
            wrapped_func_ref:
                function_ref::FunctionRef::<unsafe fn(usize) -> ReduceResult>::from_try_build_named_access_closure_2(
                    functor,
                ),
        }
    }

    #[inline]
    pub unsafe fn from_try_build_proxy_property_access_closure_3(
        functor: Ptr<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2>,
    ) -> Self {
        Self { wrapped_func_ref: function_ref::FunctionRef::<unsafe fn(usize) -> ReduceResult>::from_try_build_proxy_property_access_closure_3(functor) }
    }

    #[inline]
    pub unsafe fn from_try_build_proxy_property_access_closure_4(
        functor: Ptr<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_2>,
    ) -> Self {
        Self { wrapped_func_ref: function_ref::FunctionRef::<unsafe fn(usize) -> ReduceResult>::from_try_build_proxy_property_access_closure_4(functor) }
    }

    #[inline]
    pub unsafe fn from_try_build_proxy_property_access_closure_5(
        functor: Ptr<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3>,
    ) -> Self {
        Self { wrapped_func_ref: function_ref::FunctionRef::<unsafe fn(usize) -> ReduceResult>::from_try_build_proxy_property_access_closure_5(functor) }
    }

    #[inline]
    pub unsafe fn from_try_build_proxy_property_access_closure_6(
        functor: Ptr<MaglevGraphBuilderTryBuildProxyPropertyAccessClosure_3>,
    ) -> Self {
        Self { wrapped_func_ref: function_ref::FunctionRef::<unsafe fn(usize) -> ReduceResult>::from_try_build_proxy_property_access_closure_6(functor) }
    }

    #[inline]
    pub unsafe fn from_try_with_array_iteration_args_closure_2(
        functor: Ptr<TryWithArrayIterationArgsClosure<MaglevGraphBuilder>>,
    ) -> Self {
        Self { wrapped_func_ref: function_ref::FunctionRef::<unsafe fn(usize) -> ReduceResult>::from_try_with_array_iteration_args_closure_2(functor) }
    }

    #[inline]
    pub unsafe fn from_try_with_array_iteration_args_closure_3(
        functor: Ptr<TryWithArrayIterationArgsClosure_2<MaglevGraphOptimizer>>,
    ) -> Self {
        Self { wrapped_func_ref: function_ref::FunctionRef::<unsafe fn(usize) -> ReduceResult>::from_try_with_array_iteration_args_closure_3(functor) }
    }

    #[inline]
    pub unsafe fn from_try_with_array_iteration_args_closure_4(
        functor: Ptr<TryWithArrayIterationArgsClosure<MaglevGraphOptimizer, SubgraphMaglevGraphOptimizer>>,
    ) -> Self {
        Self { wrapped_func_ref: function_ref::FunctionRef::<unsafe fn(usize) -> ReduceResult>::from_try_with_array_iteration_args_closure_4(functor) }
    }

    #[inline]
    pub unsafe fn from_try_with_array_iteration_args_closure(
        functor: Ptr<TryWithArrayIterationArgsClosure_2<MaglevGraphBuilder>>,
    ) -> Self {
        Self { wrapped_func_ref: function_ref::FunctionRef::<unsafe fn(usize) -> ReduceResult>::from_try_with_array_iteration_args_closure(functor) }
    }
}

impl<T: Copy> FunctionRef<unsafe fn(usize) -> T> {
    #[inline]
    pub unsafe fn call(self) -> T { self.wrapped_func_ref.call() }
}

impl<T: Copy, U: Copy> FunctionRef<unsafe fn(usize, *mut T) -> U> {
    #[inline]
    pub unsafe fn call_2<V: Copy>(self, args: Ptr<T>) -> V
    where
        function_ref::FunctionRef<unsafe fn(usize, *mut T) -> U>: Call<T, V>,
    {
        <function_ref::FunctionRef<unsafe fn(usize, *mut T) -> U> as Call<T, V>>::call(&self.wrapped_func_ref, args)
    }
}

impl<T: Copy, U: Copy> FunctionRef<unsafe fn(usize, T, T) -> U> {
    #[inline]
    pub unsafe fn call_3<V: Copy>(self, args: V, args_2: V) -> U
    where
        function_ref::FunctionRef<unsafe fn(usize, T, T) -> U>: CallFloat32<V, U>,
    {
        <function_ref::FunctionRef<unsafe fn(usize, T, T) -> U> as CallFloat32<V, U>>::call(
            &self.wrapped_func_ref,
            args,
            args_2,
        )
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
        self,
        ret: Ptr<T>,
        args: JSFunctionRef,
        args_2: Ptr<ValueNode>,
        args_3: Ptr<ValueNode>,
        args_4: Ptr<ValueNode>,
        args_5: Ptr<ValueNode>,
        args_6: Ptr<ValueNode>,
        args_7: Ptr<ValueNode>,
    ) {
        self.wrapped_func_ref
            .call_value_node_js_function_ref(ret, args, args_2, args_3, args_4, args_5, args_6, args_7);
    }
}

impl FunctionRef<unsafe fn(usize, i32) -> ReduceResult> {
    #[inline]
    pub unsafe fn call_i32(self, args: i32) -> ReduceResult { self.wrapped_func_ref.call_2(args) }
}

impl FunctionRef<unsafe fn(usize, *mut ValueNode) -> *mut ValueNode> {
    #[inline]
    pub unsafe fn call_value_node_fn(self, args: Ptr<ValueNode>) -> Ptr<ValueNode> {
        self.wrapped_func_ref.call_value_node_fn(args)
    }
}

impl FunctionRef<unsafe fn(usize, u32)> {
    #[inline]
    pub unsafe fn call_u32(self, args: u32) { self.wrapped_func_ref.call_3(args); }
}

impl FunctionRef<unsafe fn(usize, usize, i32)> {
    #[inline]
    pub unsafe fn call_usize(self, args: usize, args_2: i32) { self.wrapped_func_ref.call_4(args, args_2); }
}

impl FunctionRef<unsafe fn(usize, u8, u8)> {
    #[inline]
    pub unsafe fn call_register(self, args: Register, args_2: Register) {
        self.wrapped_func_ref.call_register(args, args_2);
    }
}

impl<Functor: Copy, T: Copy> small_vector::New<Ptr<Functor>, Functor> for FunctionRef<T>
where
    function_ref::FunctionRef<T>: New<Functor, Ptr<Functor>>,
{
    #[inline(always)]
    unsafe fn new(functor: Ptr<Functor>) -> Self { FunctionRef::<T>::new::<Functor>(functor) }
}

pub trait Call<T, U>: Sized {
    unsafe fn call(&self, args: Ptr<T>) -> U;
}

pub trait CallFloat32<T, U>: Sized {
    unsafe fn call(&self, args: T, args_2: T) -> U;
}
