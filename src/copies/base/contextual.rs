// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/contextual.h

use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::turboshaft::tracing::Tracing;
use crate::src::compiler::turboshaft::type_inference_reducer::{
    InputGraphTyping, OutputGraphTyping, TypeInferenceReducerArgs,
};

impl ContextualVariableScope<Tracing, Tracing> {
    #[inline]
    pub unsafe fn construct_from_optimized_compilation_info(this: *mut Self, args: *mut OptimizedCompilationInfo) {
        (*this).value = Tracing::new(args);
        (*this).previous = *ContextualVariable::<Tracing, Tracing>::top();
        *ContextualVariable::<Tracing, Tracing>::top() = this;
    }
}

impl ContextualVariableScope<TypeInferenceReducerArgs, TypeInferenceReducerArgs> {
    #[inline]
    pub unsafe fn construct_input_graph_typing(this: *mut Self, args: InputGraphTyping, args_2: OutputGraphTyping) {
        (*this).value = TypeInferenceReducerArgs::new(args, args_2);
        (*this).previous = *ContextualVariable::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::top();
        *ContextualVariable::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::top() = this;
    }
}

/// A {Scope} contains a new object of type {VarType} and gives
/// ContextualVariable::Get() access to it. Upon destruction, the contextual
/// variable is restored to the state before the {Scope} was created. Scopes
/// have to follow a stack discipline:  A {Scope} has to be destructed before
/// any older scope is destructed.
impl rt::Destroy for ContextualVariableScope<Tracing, Tracing> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<Tracing, Tracing>) {
        ContextualVariableScope::<Tracing, Tracing>::destroy_2(this)
    }
}

impl rt::Destroy for ContextualVariableScope<TypeInferenceReducerArgs, TypeInferenceReducerArgs> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<TypeInferenceReducerArgs, TypeInferenceReducerArgs>) {
        ContextualVariableScope::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::destroy_2(this)
    }
}

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_TRACING: *mut ContextualVariableScope<Tracing, Tracing>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_TYPE_INFERENCE_REDUCER_ARGS: *mut ContextualVariableScope<TypeInferenceReducerArgs, TypeInferenceReducerArgs>; }

impl ContextualVariable<Tracing, Tracing> {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScope<Tracing, Tracing> { CONTEXTUAL_VARIABLE_TOP_TRACING.p() }
}

impl ContextualVariable<TypeInferenceReducerArgs, TypeInferenceReducerArgs> {
    #[inline]
    pub unsafe fn top() -> *mut *mut ContextualVariableScope<TypeInferenceReducerArgs, TypeInferenceReducerArgs> {
        CONTEXTUAL_VARIABLE_TOP_TYPE_INFERENCE_REDUCER_ARGS.p()
    }
}
