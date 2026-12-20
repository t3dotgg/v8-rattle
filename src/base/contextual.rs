// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/contextual.h

use crate::include::v8_maybe::Destroy;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
#[cfg(feature = "torque_base")]
use crate::lib::optional::OptionalVisitResult;
#[cfg(feature = "torque_base")]
use crate::src::torque::ast::{Ast, CurrentAst};
#[cfg(feature = "torque_base")]
use crate::src::torque::declarable::{Callable, Scope};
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
use crate::src::torque::torque_compiler::{CurrentCompilerOptions, TorqueCompilerOptions};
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
#[cfg(not(feature = "libv8.so"))]
use crate::src::torque::declarable::CurrentScope;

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
    pub _of: std::marker::PhantomData<(Derived, VarType)>,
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
    pub previous: *mut ContextualVariableScope<Derived, VarType>,
    pub _of: std::marker::PhantomData<Derived>,
}

#[cfg(not(feature = "libv8.so"))]
impl<Derived: Copy> ContextualVariableScope<Derived, Derived> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_4(this: *mut Self)
    where
        Derived: Construct_2,
        ContextualVariable<Derived, Derived>: Top<Derived, Derived>,
    {
        <Derived as Construct_2>::construct(&raw mut (*this).value);

        (*this).previous = *<ContextualVariable<Derived, Derived> as Top<Derived, Derived>>::top();
        *<ContextualVariable<Derived, Derived> as Top<Derived, Derived>>::top() = this;
    }
}

impl<Derived: Copy, VarType: Copy> ContextualVariableScope<Derived, VarType> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_2(this: *mut Self)
    where
        VarType: Construct,
        ContextualVariable<Derived, VarType>: Top<Derived, VarType>,
    {
        (*this).value = rt::zeroed::<VarType>();
        <VarType as Construct>::construct(&raw mut (*this).value);

        (*this).previous = *<ContextualVariable<Derived, VarType> as Top<Derived, VarType>>::top();
        *<ContextualVariable<Derived, VarType> as Top<Derived, VarType>>::top() = this;
    }

    #[inline]
    pub unsafe fn construct_5(this: *mut Self, args: VarType)
    where
        ContextualVariable<Derived, VarType>: Top<Derived, VarType>,
    {
        (*this).value = args;
        (*this).previous = *<ContextualVariable<Derived, VarType> as Top<Derived, VarType>>::top();
        *<ContextualVariable<Derived, VarType> as Top<Derived, VarType>>::top() = this;
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_3(this: *mut Self)
    where
        VarType: New,
        ContextualVariable<Derived, VarType>: Top<Derived, VarType>,
    {
        (*this).value = <VarType as New>::new();

        (*this).previous = *<ContextualVariable<Derived, VarType> as Top<Derived, VarType>>::top();
        *<ContextualVariable<Derived, VarType> as Top<Derived, VarType>>::top() = this;
    }

    #[inline]
    pub unsafe fn destroy_2(this: *mut Self)
    where
        ContextualVariable<Derived, VarType>: Top<Derived, VarType>,
    {
        // Ensure stack discipline.
        *<ContextualVariable<Derived, VarType> as Top<Derived, VarType>>::top() = (*this).previous;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        ContextualVariable<Derived, VarType>: Top<Derived, VarType>,
        VarType: Destroy<(), (), (), 0, 0, 0>,
    {
        // Ensure stack discipline.
        *<ContextualVariable<Derived, VarType> as Top<Derived, VarType>>::top() = (*this).previous;
        <VarType as Destroy<(), (), (), 0, 0, 0>>::destroy(&raw mut (*this).value);
    }

    #[inline]
    pub unsafe fn value(this: *mut Self) -> *mut VarType { &raw mut (*this).value }
}

impl<Derived: Copy, T: Copy> ContextualVariableScope<Derived, *mut T> {
    #[inline]
    pub unsafe fn construct_from_mutrtcvoid(this: *mut Self, args: *mut *mut rt::c_void)
    where
        ContextualVariable<Derived, *mut T>: Top<Derived, *mut T>,
    {
        (*this).value = std::ptr::null_mut::<T>();
        (*this).previous = *<ContextualVariable<Derived, *mut T> as Top<Derived, *mut T>>::top();
        *<ContextualVariable<Derived, *mut T> as Top<Derived, *mut T>>::top() = this;
    }

    #[inline]
    pub unsafe fn construct<U: Copy>(this: *mut Self, args: *mut U)
    where
        ContextualVariable<Derived, *mut T>: Top<Derived, *mut T>,
    {
        (*this).value = args as *mut T;
        (*this).previous = *<ContextualVariable<Derived, *mut T> as Top<Derived, *mut T>>::top();
        *<ContextualVariable<Derived, *mut T> as Top<Derived, *mut T>>::top() = this;
    }
}

#[cfg(feature = "torque_base")]
impl ContextualVariableScope<CurrentSourcePosition, SourcePosition> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, args: *mut SourcePosition) {
        (*this).value = *args;
        (*this).previous = *ContextualVariable::<CurrentSourcePosition, SourcePosition>::top();
        *ContextualVariable::<CurrentSourcePosition, SourcePosition>::top() = this;
    }
}

impl<Derived: Copy, T: Copy> ContextualVariableScope<Derived, vector<T, allocator<T>>> {
    #[inline]
    pub unsafe fn destroy_3(this: *mut Self)
    where
        ContextualVariable<Derived, vector<T, allocator<T>>>: Top<Derived, vector<T, allocator<T>>>,
        T: Destroy<(), (), (), 0, 0, 0>,
    {
        // Ensure stack discipline.
        *<ContextualVariable<Derived, vector<T, allocator<T>>> as Top<Derived, vector<T, allocator<T>>>>::top() =
            (*this).previous;
        vector::<T, allocator<T>>::destroy_4(&raw mut (*this).value);
    }
}

impl<Derived: Copy, VarType: Copy> ContextualVariable<Derived, VarType> {
    #[inline]
    pub unsafe fn get() -> *mut VarType
    where
        Self: Top<Derived, VarType>,
    {
        ContextualVariableScope::<Derived, VarType>::value(*<Self as Top<Derived, VarType>>::top())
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
    unsafe fn top() -> *mut *mut ContextualVariableScope<Derived, VarType>;
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self);
}

pub trait Construct_2: Sized {
    unsafe fn construct(this: *mut Self);
}

#[cfg(feature = "v8")]
rt::forward!(ContextualVariable<Tracing, Tracing> as Top<Tracing, Tracing>: top() -> *mut *mut ContextualVariableScope<Tracing, Tracing> = ContextualVariable::<Tracing, Tracing>::top);
#[cfg(feature = "v8")]
rt::forward!(ContextualVariable<TypeInferenceReducerArgs, TypeInferenceReducerArgs> as Top<TypeInferenceReducerArgs, TypeInferenceReducerArgs>: top() -> *mut *mut ContextualVariableScope<TypeInferenceReducerArgs, TypeInferenceReducerArgs> = ContextualVariable::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<BuildFlags, BuildFlags> as Top<BuildFlags, BuildFlags>: top() -> *mut *mut ContextualVariableScope<BuildFlags, BuildFlags> = ContextualVariable::<BuildFlags, BuildFlags>::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<CurrentAst, Ast> as Top<CurrentAst, Ast>: top() -> *mut *mut ContextualVariableScope<CurrentAst, Ast> = ContextualVariable::<CurrentAst, Ast>::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<CurrentCompilerOptions, TorqueCompilerOptions> as Top<CurrentCompilerOptions, TorqueCompilerOptions>: top() -> *mut *mut ContextualVariableScope<CurrentCompilerOptions, TorqueCompilerOptions> = ContextualVariable::<CurrentCompilerOptions, TorqueCompilerOptions>::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<CurrentScope, *mut Scope> as Top<CurrentScope, *mut Scope>: top() -> *mut *mut ContextualVariableScope<CurrentScope, *mut Scope> = ContextualVariable::<CurrentScope, *mut Scope>::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<CurrentSourceFile, SourceId> as Top<CurrentSourceFile, SourceId>: top() -> *mut *mut ContextualVariableScope<CurrentSourceFile, SourceId> = ContextualVariable::<CurrentSourceFile, SourceId>::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<CurrentSourcePosition, SourcePosition> as Top<CurrentSourcePosition, SourcePosition>: top() -> *mut *mut ContextualVariableScope<CurrentSourcePosition, SourcePosition> = ContextualVariable::<CurrentSourcePosition, SourcePosition>::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariableDiagnosticsFiles as Top<DiagnosticsFiles, vector<SourceId, allocator<SourceId>>>: top() -> *mut *mut ContextualVariableScopeDiagnosticsFiles = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<GlobalContext, GlobalContext> as Top<GlobalContext, GlobalContext>: top() -> *mut *mut ContextualVariableScope<GlobalContext, GlobalContext> = ContextualVariable::<GlobalContext, GlobalContext>::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<CurrentCallable, *mut Callable> as Top<CurrentCallable, *mut Callable>: top() -> *mut *mut ContextualVariableScope<CurrentCallable, *mut Callable> = ContextualVariable::<CurrentCallable, *mut Callable>::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<CurrentFileStreams, *mut PerFileStreams> as Top<CurrentFileStreams, *mut PerFileStreams>: top() -> *mut *mut ContextualVariableScope<CurrentFileStreams, *mut PerFileStreams> = ContextualVariable::<CurrentFileStreams, *mut PerFileStreams>::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<CurrentReturnValue, OptionalVisitResult> as Top<CurrentReturnValue, OptionalVisitResult>: top() -> *mut *mut ContextualVariableScope<CurrentReturnValue, OptionalVisitResult> = ContextualVariable::<CurrentReturnValue, OptionalVisitResult>::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<LabelBindingsManager, BindingsManager<LocalLabel>> as Top<LabelBindingsManager, BindingsManager<LocalLabel>>: top() -> *mut *mut ContextualVariableScope<LabelBindingsManager, BindingsManager<LocalLabel>> = ContextualVariable::<LabelBindingsManager, BindingsManager<LocalLabel>>::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<ValueBindingsManager, BindingsManager<LocalValue>> as Top<ValueBindingsManager, BindingsManager<LocalValue>>: top() -> *mut *mut ContextualVariableScope<ValueBindingsManager, BindingsManager<LocalValue>> = ContextualVariable::<ValueBindingsManager, BindingsManager<LocalValue>>::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<KytheData, KytheData> as Top<KytheData, KytheData>: top() -> *mut *mut ContextualVariableScope<KytheData, KytheData> = ContextualVariable::<KytheData, KytheData>::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<LanguageServerData, LanguageServerData> as Top<LanguageServerData, LanguageServerData>: top() -> *mut *mut ContextualVariableScope<LanguageServerData, LanguageServerData> = ContextualVariable::<LanguageServerData, LanguageServerData>::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<Logger, Logger> as Top<Logger, Logger>: top() -> *mut *mut ContextualVariableScope<Logger, Logger> = ContextualVariable::<Logger, Logger>::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<RustBorder, RustBorder> as Top<RustBorder, RustBorder>: top() -> *mut *mut ContextualVariableScope<RustBorder, RustBorder> = ContextualVariable::<RustBorder, RustBorder>::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<SourceFileMap, SourceFileMap> as Top<SourceFileMap, SourceFileMap>: top() -> *mut *mut ContextualVariableScope<SourceFileMap, SourceFileMap> = ContextualVariable::<SourceFileMap, SourceFileMap>::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<TargetArchitecture, TargetArchitecture> as Top<TargetArchitecture, TargetArchitecture>: top() -> *mut *mut ContextualVariableScope<TargetArchitecture, TargetArchitecture> = ContextualVariable::<TargetArchitecture, TargetArchitecture>::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariableTorqueFileList as Top<TorqueFileList, vector<string, allocator<string>>>: top() -> *mut *mut ContextualVariableScopeTorqueFileList = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariableTorqueMessages as Top<TorqueMessages, vector<TorqueMessage, allocator<TorqueMessage>>>: top() -> *mut *mut ContextualVariableScopeTorqueMessages = Self::top);
#[cfg(feature = "torque_base")]
rt::forward!(ContextualVariable<TypeOracle, TypeOracle> as Top<TypeOracle, TypeOracle>: top() -> *mut *mut ContextualVariableScope<TypeOracle, TypeOracle> = ContextualVariable::<TypeOracle, TypeOracle>::top);
