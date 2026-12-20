// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/contextual.h

use crate::src::base::contextual::{ContextualVariable, ContextualVariable_Scope};
use crate::src::codegen::optimized_compilation_info::OptimizedCompilationInfo;
use crate::src::compiler::turboshaft::tracing::Tracing;
use crate::src::compiler::turboshaft::type_inference_reducer::{
    TypeInferenceReducerArgs, TypeInferenceReducerArgs_InputGraphTyping, TypeInferenceReducerArgs_OutputGraphTyping,
};

/// A {Scope} contains a new object of type {VarType} and gives
/// ContextualVariable::Get() access to it. Upon destruction, the contextual
/// variable is restored to the state before the {Scope} was created. Scopes
/// have to follow a stack discipline:  A {Scope} has to be destructed before
/// any older scope is destructed.
impl rt::Destroy for ContextualVariable_Scope<Tracing, Tracing> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Scope<Tracing, Tracing>) {
        ContextualVariable_Scope::<Tracing, Tracing>::base_dtor_ba84a(this)
    }
}

impl rt::Destroy for ContextualVariable_Scope<TypeInferenceReducerArgs, TypeInferenceReducerArgs> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ContextualVariable_Scope<TypeInferenceReducerArgs, TypeInferenceReducerArgs>) {
        ContextualVariable_Scope::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::base_dtor_82f9d(this)
    }
}

impl ContextualVariable_Scope<Tracing, Tracing> {
    #[inline]
    pub unsafe fn ctor_OptimizedCompilationInfo_ptr(this: *mut Self, args: *mut OptimizedCompilationInfo) {
        (*this).value_ = Tracing::new(args);
        (*this).previous_ = *ContextualVariable::<Tracing, Tracing>::base_Top_63c0b();
        *ContextualVariable::<Tracing, Tracing>::base_Top_63c0b() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_ba84a(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable::<Tracing, Tracing>::base_Top_63c0b() = (*this).previous_;
    }
}

impl ContextualVariable_Scope<TypeInferenceReducerArgs, TypeInferenceReducerArgs> {
    #[inline]
    pub unsafe fn ctor_InputGraphTyping_5af8(
        this: *mut Self,
        args: TypeInferenceReducerArgs_InputGraphTyping,
        args_2: TypeInferenceReducerArgs_OutputGraphTyping,
    ) {
        (*this).value_ = TypeInferenceReducerArgs::new(args, args_2);
        (*this).previous_ = *ContextualVariable::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::base_Top_6d1b9();
        *ContextualVariable::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::base_Top_6d1b9() = this;
    }

    #[inline]
    pub unsafe fn base_dtor_82f9d(this: *mut Self) {
        // Ensure stack discipline.
        *ContextualVariable::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::base_Top_6d1b9() = (*this).previous_;
    }
}

impl ContextualVariable<Tracing, Tracing> {
    #[inline]
    pub unsafe fn base_Get_6e540() -> *mut Tracing {
        ContextualVariable_Scope::<Tracing, Tracing>::Value(*Self::base_Top_63c0b())
    }

    #[inline]
    pub unsafe fn base_Top_63c0b() -> *mut *mut ContextualVariable_Scope<Tracing, Tracing> {
        ContextualVariable_Tracing_Tracing_top_.p()
    }
}

impl ContextualVariable<TypeInferenceReducerArgs, TypeInferenceReducerArgs> {
    #[inline]
    pub unsafe fn base_Get_95e75() -> *mut TypeInferenceReducerArgs {
        ContextualVariable_Scope::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::Value(*Self::base_Top_6d1b9())
    }

    #[inline]
    pub unsafe fn base_Top_6d1b9()
    -> *mut *mut ContextualVariable_Scope<TypeInferenceReducerArgs, TypeInferenceReducerArgs> {
        ContextualVariable_222a_top_.p()
    }
}

rt::thread_local! { pub static ContextualVariable_Tracing_Tracing_top_: *mut ContextualVariable_Scope<Tracing, Tracing>; }

rt::thread_local! { pub static ContextualVariable_222a_top_: *mut ContextualVariable_Scope<TypeInferenceReducerArgs, TypeInferenceReducerArgs>; }
