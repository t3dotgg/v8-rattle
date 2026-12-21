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
use rt::{Place as _, Ptr, Text as _};

impl ContextualVariableScope<Tracing, Tracing> {
    #[inline]
    pub unsafe fn construct(&self, args: Ptr<OptimizedCompilationInfo>) {
        self.m().value = Tracing::new(args);
        self.m().previous = *ContextualVariable::<Tracing, Tracing>::top();
        *ContextualVariable::<Tracing, Tracing>::top().m() = self.p();
    }
}

impl ContextualVariableScope<TypeInferenceReducerArgs, TypeInferenceReducerArgs> {
    #[inline]
    pub unsafe fn construct(&self, args: InputGraphTyping, args_2: OutputGraphTyping) {
        self.m().value = TypeInferenceReducerArgs::new(args, args_2);
        self.m().previous = *ContextualVariable::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::top();
        *ContextualVariable::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::top().m() = self.p();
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
        ContextualVariableScope::<Tracing, Tracing>::destroy(&*this)
    }
}

impl rt::Destroy for ContextualVariableScope<TypeInferenceReducerArgs, TypeInferenceReducerArgs> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariableScope<TypeInferenceReducerArgs, TypeInferenceReducerArgs>) {
        ContextualVariableScope::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::destroy(&*this)
    }
}

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_TRACING: Ptr<ContextualVariableScope<Tracing, Tracing>>; }

rt::thread_local! { pub static CONTEXTUAL_VARIABLE_TOP_TYPE_INFERENCE_REDUCER_ARGS: Ptr<ContextualVariableScope<TypeInferenceReducerArgs, TypeInferenceReducerArgs>>; }

impl ContextualVariable<Tracing, Tracing> {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<Tracing, Tracing>>> { CONTEXTUAL_VARIABLE_TOP_TRACING.p() }
}

impl ContextualVariable<TypeInferenceReducerArgs, TypeInferenceReducerArgs> {
    #[inline]
    pub unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<TypeInferenceReducerArgs, TypeInferenceReducerArgs>>> {
        CONTEXTUAL_VARIABLE_TOP_TYPE_INFERENCE_REDUCER_ARGS.p()
    }
}
