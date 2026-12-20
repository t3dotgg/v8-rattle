// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/contextual.h

use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::turboshaft::tracing::Tracing;
use crate::src::compiler::turboshaft::type_inference_reducer::{
    TypeInferenceReducerArgs, TypeInferenceReducerArgs_InputGraphTyping, TypeInferenceReducerArgs_OutputGraphTyping,
};

// {ContextualVariable} provides a clean alternative to a global variable.
// The contextual variable is mutable, and supports managing the value of
// a variable in a well-nested fashion via the {Scope} class.
// {ContextualVariable} only stores a pointer to the current value, which
// is stored in a {Scope} object. The most recent value can be retrieved
// via Get(). Because only {Scope} has actual storage, there must be at
// least one active {Scope} (i.e. in a surrounding C++ scope), whenever Get()
// is called.
// Note that contextual variables must only be used from the same thread,
// i.e. {Scope} and Get() have to be in the same thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_Tracing_Tracing {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_222a {
    pub _empty: u8,
}

// A {Scope} contains a new object of type {VarType} and gives
// ContextualVariable::Get() access to it. Upon destruction, the contextual
// variable is restored to the state before the {Scope} was created. Scopes
// have to follow a stack discipline:  A {Scope} has to be destructed before
// any older scope is destructed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_Tracing_Tracing_Scope {
    pub value_: Tracing,
    pub previous_: *mut ContextualVariable_Tracing_Tracing_Scope,
}

impl rt::Destroy for ContextualVariable_Tracing_Tracing_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Tracing_Tracing_Scope) {
        ContextualVariable_Tracing_Tracing_Scope::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable_222a_Scope {
    pub value_: TypeInferenceReducerArgs,
    pub previous_: *mut ContextualVariable_222a_Scope,
}

impl rt::Destroy for ContextualVariable_222a_Scope {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_222a_Scope) { ContextualVariable_222a_Scope::dtor(this) }
}

impl ContextualVariable_Tracing_Tracing_Scope {
    #[inline]
    pub unsafe fn ctor_OptimizedCompilationInfo_ptr(this: *mut Self, args: *mut OptimizedCompilationInfo) {
        (*this).value_ = Tracing::new(args);
        (*this).previous_ = *ContextualVariable_Tracing_Tracing::Top();
        *ContextualVariable_Tracing_Tracing::Top() = this;
    }
}

impl ContextualVariable_222a_Scope {
    #[inline]
    pub unsafe fn ctor_InputGraphTyping_5af8(
        this: *mut Self,
        args: TypeInferenceReducerArgs_InputGraphTyping,
        args_2: TypeInferenceReducerArgs_OutputGraphTyping,
    ) {
        (*this).value_ = TypeInferenceReducerArgs::new(args, args_2);
        (*this).previous_ = *ContextualVariable_222a::Top();
        *ContextualVariable_222a::Top() = this;
    }
}

impl ContextualVariable_Tracing_Tracing_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *ContextualVariable_Tracing_Tracing::Top() = (*this).previous_; }
}

impl ContextualVariable_222a_Scope {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *ContextualVariable_222a::Top() = (*this).previous_; }
}

impl ContextualVariable_Tracing_Tracing_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut Tracing { &raw mut (*this).value_ }
}

impl ContextualVariable_222a_Scope {
    #[inline]
    pub unsafe fn Value(this: *mut Self) -> *mut TypeInferenceReducerArgs { &raw mut (*this).value_ }
}

impl ContextualVariable_Tracing_Tracing {
    #[inline]
    pub unsafe fn Get() -> *mut Tracing { ContextualVariable_Tracing_Tracing_Scope::Value(*Self::Top()) }
}

impl ContextualVariable_222a {
    #[inline]
    pub unsafe fn Get() -> *mut TypeInferenceReducerArgs { ContextualVariable_222a_Scope::Value(*Self::Top()) }
}

rt::thread_local! { pub static ContextualVariable_Tracing_Tracing_top_: *mut ContextualVariable_Tracing_Tracing_Scope; }

rt::thread_local! { pub static ContextualVariable_222a_top_: *mut ContextualVariable_222a_Scope; }

impl ContextualVariable_Tracing_Tracing {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_Tracing_Tracing_Scope {
        ContextualVariable_Tracing_Tracing_top_.p()
    }
}

impl ContextualVariable_222a {
    #[inline]
    pub unsafe fn Top() -> *mut *mut ContextualVariable_222a_Scope { ContextualVariable_222a_top_.p() }
}
