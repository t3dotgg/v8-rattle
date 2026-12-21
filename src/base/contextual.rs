// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/contextual.h

use crate::lib::memory::{DestroyAt, allocator};
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};
use std::marker::PhantomData;
#[cfg(feature = "torque_base")]
use crate::lib::optional::OptionalVisitResult;
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{Ast, CurrentAst};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{Callable, CurrentScope, Scope};
#[cfg(feature = "torque_base")]
use crate::src::torque::global_context::{GlobalContext, PerFileStreams, TargetArchitecture};
#[cfg(feature = "torque_base")]
use crate::src::torque::implementation_visitor::{
    BindingsManager, CurrentCallable, CurrentFileStreams, CurrentReturnValue, LabelBindingsManager, LocalLabel,
    LocalValue, ValueBindingsManager,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::kythe_data::KytheData;
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::globals::{Logger, TorqueFileList};
#[cfg(feature = "torque_base")]
use crate::src::torque::ls::message_handler::DiagnosticsFiles;
#[cfg(feature = "torque_base")]
use crate::src::torque::rust_generator::RustBorder;
#[cfg(feature = "torque_base")]
use crate::src::torque::server_data::LanguageServerData;
#[cfg(feature = "torque_base")]
use crate::src::torque::source_positions::{
    CurrentSourceFile, CurrentSourcePosition, SourceFileMap, SourceId, SourcePosition,
};
#[cfg(feature = "torque_base")]
use crate::src::torque::torque_parser::BuildFlags;
#[cfg(feature = "torque_base")]
use crate::src::torque::type_oracle::TypeOracle;
#[cfg(feature = "torque_base")]
use crate::src::torque::utils::{TorqueMessage, TorqueMessages};
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::tracing::Tracing;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::type_inference_reducer::TypeInferenceReducerArgs;
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_maybe::New;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::string::string;

/// {ContextualVariable} provides a clean alternative to a global variable.
/// The contextual variable is mutable, and supports managing the value of
/// a variable in a well-nested fashion via the {Scope} class.
/// {ContextualVariable} only stores a pointer to the current value, which
/// is stored in a {Scope} object. The most recent value can be retrieved
/// via Get(). Because only {Scope} has actual storage, there must be at
/// least one active {Scope} (i.e. in a surrounding C++ scope), whenever Get()
/// is called.
/// Note that contextual variables must only be used from the same thread,
/// i.e. {Scope} and Get() have to be in the same thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariable<Derived, VarType> {
    pub _empty: u8,
    pub _of: PhantomData<(Derived, VarType)>,
}

#[cfg(feature = "torque_base")]
pub type ContextualVariableDiagnosticsFiles =
    ContextualVariable<DiagnosticsFiles, vector<SourceId, allocator<SourceId>>>;

#[cfg(feature = "torque_base")]
pub type ContextualVariableTorqueFileList = ContextualVariable<TorqueFileList, vector<string, allocator<string>>>;

#[cfg(feature = "torque_base")]
pub type ContextualVariableTorqueMessages =
    ContextualVariable<TorqueMessages, vector<TorqueMessage, allocator<TorqueMessage>>>;

/// A {Scope} contains a new object of type {VarType} and gives
/// ContextualVariable::Get() access to it. Upon destruction, the contextual
/// variable is restored to the state before the {Scope} was created. Scopes
/// have to follow a stack discipline:  A {Scope} has to be destructed before
/// any older scope is destructed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContextualVariableScope<Derived, VarType> {
    pub value: VarType,
    pub previous: Ptr<ContextualVariableScope<Derived, VarType>>,
    pub _of: PhantomData<Derived>,
}

impl<Derived: Copy, T: Copy> ContextualVariableScope<Derived, Ptr<T>> {
    #[inline]
    pub unsafe fn construct_from_ptrrtcvoid(&self, args: Ptr<Ptr<rt::c_void>>)
    where
        ContextualVariable<Derived, Ptr<T>>: Top<Derived, Ptr<T>>,
    {
        self.m().value = Ptr::null();
        self.m().previous = *<ContextualVariable<Derived, Ptr<T>> as Top<Derived, Ptr<T>>>::top();
        *<ContextualVariable<Derived, Ptr<T>> as Top<Derived, Ptr<T>>>::top().m() = self.p();
    }

    #[inline]
    pub unsafe fn construct<U: Copy>(&self, args: Ptr<U>)
    where
        ContextualVariable<Derived, Ptr<T>>: Top<Derived, Ptr<T>>,
    {
        self.m().value = args.cast();
        self.m().previous = *<ContextualVariable<Derived, Ptr<T>> as Top<Derived, Ptr<T>>>::top();
        *<ContextualVariable<Derived, Ptr<T>> as Top<Derived, Ptr<T>>>::top().m() = self.p();
    }
}

impl<Derived: Copy, VarType: Copy> ContextualVariableScope<Derived, VarType> {
    #[inline]
    pub unsafe fn construct_3(&self, args: VarType)
    where
        ContextualVariable<Derived, VarType>: Top<Derived, VarType>,
    {
        self.m().value = args;
        self.m().previous = *<ContextualVariable<Derived, VarType> as Top<Derived, VarType>>::top();
        *<ContextualVariable<Derived, VarType> as Top<Derived, VarType>>::top().m() = self.p();
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_2(&self)
    where
        VarType: New,
        ContextualVariable<Derived, VarType>: Top<Derived, VarType>,
    {
        self.m().value = <VarType as New>::new();

        self.m().previous = *<ContextualVariable<Derived, VarType> as Top<Derived, VarType>>::top();
        *<ContextualVariable<Derived, VarType> as Top<Derived, VarType>>::top().m() = self.p();
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        ContextualVariable<Derived, VarType>: Top<Derived, VarType>,
    {
        // Ensure stack discipline.
        // DCHECK_EQ(this, Top());
        *<ContextualVariable<Derived, VarType> as Top<Derived, VarType>>::top().m() = self.previous;
    }

    #[inline]
    pub unsafe fn value(&self) -> Ptr<VarType> { self.value.p() }
}

#[cfg(feature = "torque_base")]
impl ContextualVariableScope<CurrentSourcePosition, SourcePosition> {
    #[inline]
    pub unsafe fn construct(&self, args: Ptr<SourcePosition>) {
        self.m().value = *args;
        self.m().previous = *ContextualVariable::<CurrentSourcePosition, SourcePosition>::top();
        *ContextualVariable::<CurrentSourcePosition, SourcePosition>::top().m() = self.p();
    }
}

#[cfg(feature = "torque_base")]
impl<Derived: Copy, T: Copy> ContextualVariableScope<Derived, BindingsManager<T>> {
    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        ContextualVariable<Derived, BindingsManager<T>>: Top<Derived, BindingsManager<T>>,
    {
        // Ensure stack discipline.
        // DCHECK_EQ(this, Top());
        *<ContextualVariable<Derived, BindingsManager<T>> as Top<Derived, BindingsManager<T>>>::top().m() =
            self.previous;
        self.value.destroy();
    }
}

impl<Derived: Copy, T: Copy> ContextualVariableScope<Derived, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_2(&self)
    where
        ContextualVariable<Derived, vector<T, allocator<T>>>: Top<Derived, vector<T, allocator<T>>>,
        Ptr<T>: DestroyAt<()>,
    {
        // Ensure stack discipline.
        // DCHECK_EQ(this, Top());
        *<ContextualVariable<Derived, vector<T, allocator<T>>> as Top<Derived, vector<T, allocator<T>>>>::top().m() =
            self.previous;
        self.value.destroy_4();
    }
}

impl<Derived: Copy, VarType: Copy> ContextualVariable<Derived, VarType> {
    #[inline]
    // DCHECK(has_scope());
    pub unsafe fn get() -> Ptr<VarType>
    where
        Self: Top<Derived, VarType>,
    {
        (*<Self as Top<Derived, VarType>>::top()).value()
    }

    #[inline]
    pub unsafe fn has_scope() -> bool
    where
        Self: Top<Derived, VarType>,
    {
        !(*<Self as Top<Derived, VarType>>::top()).is_null()
    }
}

#[cfg(feature = "torque_base")]
pub type ContextualVariableScopeDiagnosticsFiles =
    ContextualVariableScope<DiagnosticsFiles, vector<SourceId, allocator<SourceId>>>;

#[cfg(feature = "torque_base")]
pub type ContextualVariableScopeTorqueFileList =
    ContextualVariableScope<TorqueFileList, vector<string, allocator<string>>>;

#[cfg(feature = "torque_base")]
pub type ContextualVariableScopeTorqueMessages =
    ContextualVariableScope<TorqueMessages, vector<TorqueMessage, allocator<TorqueMessage>>>;

pub trait Top<Derived, VarType>: Sized {
    unsafe fn top() -> Ptr<Ptr<ContextualVariableScope<Derived, VarType>>>;
}

#[cfg(feature = "v8")]
rt::forward!(ContextualVariable<Tracing, Tracing> as Top<Tracing, Tracing>: top() -> Ptr<Ptr<ContextualVariableScope<Tracing, Tracing>>> = Self::top);
#[cfg(feature = "v8")]
rt::forward!(ContextualVariable<TypeInferenceReducerArgs, TypeInferenceReducerArgs> as Top<TypeInferenceReducerArgs, TypeInferenceReducerArgs>: top() -> Ptr<Ptr<ContextualVariableScope<TypeInferenceReducerArgs, TypeInferenceReducerArgs>>> = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<BuildFlags, BuildFlags> as Top<BuildFlags, BuildFlags>: top() -> Ptr<Ptr<ContextualVariableScope<BuildFlags, BuildFlags>>> = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<CurrentAst, Ast> as Top<CurrentAst, Ast>: top() -> Ptr<Ptr<ContextualVariableScope<CurrentAst, Ast>>> = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<CurrentScope, Ptr<Scope>> as Top<CurrentScope, Ptr<Scope>>: top() -> Ptr<Ptr<ContextualVariableScope<CurrentScope, Ptr<Scope>>>> = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<CurrentSourceFile, SourceId> as Top<CurrentSourceFile, SourceId>: top() -> Ptr<Ptr<ContextualVariableScope<CurrentSourceFile, SourceId>>> = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<CurrentSourcePosition, SourcePosition> as Top<CurrentSourcePosition, SourcePosition>: top() -> Ptr<Ptr<ContextualVariableScope<CurrentSourcePosition, SourcePosition>>> = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariableDiagnosticsFiles as Top<DiagnosticsFiles, vector<SourceId, allocator<SourceId>>>: top() -> Ptr<Ptr<ContextualVariableScopeDiagnosticsFiles>> = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<GlobalContext, GlobalContext> as Top<GlobalContext, GlobalContext>: top() -> Ptr<Ptr<ContextualVariableScope<GlobalContext, GlobalContext>>> = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<CurrentCallable, Ptr<Callable>> as Top<CurrentCallable, Ptr<Callable>>: top() -> Ptr<Ptr<ContextualVariableScope<CurrentCallable, Ptr<Callable>>>> = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<CurrentFileStreams, Ptr<PerFileStreams>> as Top<CurrentFileStreams, Ptr<PerFileStreams>>: top() -> Ptr<Ptr<ContextualVariableScope<CurrentFileStreams, Ptr<PerFileStreams>>>> = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<CurrentReturnValue, OptionalVisitResult> as Top<CurrentReturnValue, OptionalVisitResult>: top() -> Ptr<Ptr<ContextualVariableScope<CurrentReturnValue, OptionalVisitResult>>> = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<LabelBindingsManager, BindingsManager<LocalLabel>> as Top<LabelBindingsManager, BindingsManager<LocalLabel>>: top() -> Ptr<Ptr<ContextualVariableScope<LabelBindingsManager, BindingsManager<LocalLabel>>>> = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<ValueBindingsManager, BindingsManager<LocalValue>> as Top<ValueBindingsManager, BindingsManager<LocalValue>>: top() -> Ptr<Ptr<ContextualVariableScope<ValueBindingsManager, BindingsManager<LocalValue>>>> = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<KytheData, KytheData> as Top<KytheData, KytheData>: top() -> Ptr<Ptr<ContextualVariableScope<KytheData, KytheData>>> = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<LanguageServerData, LanguageServerData> as Top<LanguageServerData, LanguageServerData>: top() -> Ptr<Ptr<ContextualVariableScope<LanguageServerData, LanguageServerData>>> = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<Logger, Logger> as Top<Logger, Logger>: top() -> Ptr<Ptr<ContextualVariableScope<Logger, Logger>>> = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<RustBorder, RustBorder> as Top<RustBorder, RustBorder>: top() -> Ptr<Ptr<ContextualVariableScope<RustBorder, RustBorder>>> = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<SourceFileMap, SourceFileMap> as Top<SourceFileMap, SourceFileMap>: top() -> Ptr<Ptr<ContextualVariableScope<SourceFileMap, SourceFileMap>>> = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<TargetArchitecture, TargetArchitecture> as Top<TargetArchitecture, TargetArchitecture>: top() -> Ptr<Ptr<ContextualVariableScope<TargetArchitecture, TargetArchitecture>>> = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariableTorqueFileList as Top<TorqueFileList, vector<string, allocator<string>>>: top() -> Ptr<Ptr<ContextualVariableScopeTorqueFileList>> = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariableTorqueMessages as Top<TorqueMessages, vector<TorqueMessage, allocator<TorqueMessage>>>: top() -> Ptr<Ptr<ContextualVariableScopeTorqueMessages>> = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<TypeOracle, TypeOracle> as Top<TypeOracle, TypeOracle>: top() -> Ptr<Ptr<ContextualVariableScope<TypeOracle, TypeOracle>>> = Self::top);
