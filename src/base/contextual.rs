// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/contextual.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::fast::scope::New;
use crate::lib::memory::allocator;
use crate::lib::optional::optional_2;
use crate::lib::vector::{VectorStringAllocator, vector};
#[cfg(feature = "torque_base")]
use crate::lib::optional::OptionalMoveBaseVisitResult;
#[cfg(feature = "torque_base")]
use crate::lib::vector::{VectorSourceId, VectorTorqueMessage};
#[cfg(feature = "torque_base")]
use crate::src::torque::ast;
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
use crate::src::torque::ls::globals::{Construct, Logger, TorqueFileList};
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
use crate::src::torque::types::VisitResult;
#[cfg(feature = "torque_base")]
use crate::src::torque::utils::TorqueMessages;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::tracing::Tracing;
#[cfg(feature = "v8")]
use crate::src::compiler::turboshaft::type_inference_reducer::TypeInferenceReducerArgs;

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
pub type ContextualVariableCurrentReturnValue =
    ContextualVariable<CurrentReturnValue, optional_2<VisitResult, OptionalMoveBaseVisitResult>>;

#[cfg(feature = "torque_base")]
pub type ContextualVariableLabelBindingsManager = ContextualVariable<LabelBindingsManager, BindingsManager<LocalLabel>>;

#[cfg(feature = "torque_base")]
pub type ContextualVariableValueBindingsManager = ContextualVariable<ValueBindingsManager, BindingsManager<LocalValue>>;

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

impl<Derived: Copy> ContextualVariableScope<Derived, Derived> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_2(this: *mut Self)
    where
        Derived: Construct,
        ContextualVariable<Derived, Derived>: Top<Derived, Derived>,
    {
        <Derived as Construct>::construct(&raw mut (*this).value);

        (*this).previous = *<ContextualVariable<Derived, Derived> as Top<Derived, Derived>>::top();
        *<ContextualVariable<Derived, Derived> as Top<Derived, Derived>>::top() = this;
    }
}

impl<Derived: Copy, VarType: Copy> ContextualVariableScope<Derived, VarType> {
    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_3(this: *mut Self)
    where
        VarType: ast::Construct,
        ContextualVariable<Derived, VarType>: Top<Derived, VarType>,
    {
        (*this).value = rt::zeroed::<VarType>();
        <VarType as ast::Construct>::construct(&raw mut (*this).value);

        (*this).previous = *<ContextualVariable<Derived, VarType> as Top<Derived, VarType>>::top();
        *<ContextualVariable<Derived, VarType> as Top<Derived, VarType>>::top() = this;
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_from_ref(this: *mut Self, args: *mut VarType)
    where
        VarType: ConstructCopy<*const VarType, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        ContextualVariable<Derived, VarType>: Top<Derived, VarType>,
    {
        <VarType as ConstructCopy<*const VarType, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            &raw mut (*this).value,
            args,
        );

        (*this).previous = *<ContextualVariable<Derived, VarType> as Top<Derived, VarType>>::top();
        *<ContextualVariable<Derived, VarType> as Top<Derived, VarType>>::top() = this;
    }

    #[inline]
    pub unsafe fn construct_6(this: *mut Self, args: VarType)
    where
        ContextualVariable<Derived, VarType>: Top<Derived, VarType>,
    {
        (*this).value = args;
        (*this).previous = *<ContextualVariable<Derived, VarType> as Top<Derived, VarType>>::top();
        *<ContextualVariable<Derived, VarType> as Top<Derived, VarType>>::top() = this;
    }

    #[cfg(feature = "torque_base")]
    #[inline]
    pub unsafe fn construct_4(this: *mut Self)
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
    pub unsafe fn construct_5<U: Copy>(this: *mut Self, args: *mut U)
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
        vector::<T, allocator<T>>::destroy_8(&raw mut (*this).value);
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
pub type ContextualVariableScopeCurrentReturnValue =
    ContextualVariableScope<CurrentReturnValue, optional_2<VisitResult, OptionalMoveBaseVisitResult>>;

#[cfg(feature = "torque_base")]
pub type ContextualVariableScopeLabelBindingsManager =
    ContextualVariableScope<LabelBindingsManager, BindingsManager<LocalLabel>>;

#[cfg(feature = "torque_base")]
pub type ContextualVariableScopeValueBindingsManager =
    ContextualVariableScope<ValueBindingsManager, BindingsManager<LocalValue>>;

pub trait Top<Derived, VarType>: Sized {
    unsafe fn top() -> *mut *mut ContextualVariableScope<Derived, VarType>;
}

#[cfg(feature = "v8")]
impl Top<Tracing, Tracing> for ContextualVariable<Tracing, Tracing> {
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScope<Tracing, Tracing> {
        ContextualVariable::<Tracing, Tracing>::top()
    }
}

#[cfg(feature = "v8")]
impl Top<TypeInferenceReducerArgs, TypeInferenceReducerArgs>
    for ContextualVariable<TypeInferenceReducerArgs, TypeInferenceReducerArgs>
{
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScope<TypeInferenceReducerArgs, TypeInferenceReducerArgs> {
        ContextualVariable::<TypeInferenceReducerArgs, TypeInferenceReducerArgs>::top()
    }
}

#[cfg(feature = "torque_base")]
impl Top<BuildFlags, BuildFlags> for ContextualVariable<BuildFlags, BuildFlags> {
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScope<BuildFlags, BuildFlags> {
        ContextualVariable::<BuildFlags, BuildFlags>::top()
    }
}

#[cfg(feature = "torque_base")]
impl Top<CurrentAst, Ast> for ContextualVariable<CurrentAst, Ast> {
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScope<CurrentAst, Ast> {
        ContextualVariable::<CurrentAst, Ast>::top()
    }
}

#[cfg(feature = "torque_base")]
impl Top<CurrentCompilerOptions, TorqueCompilerOptions>
    for ContextualVariable<CurrentCompilerOptions, TorqueCompilerOptions>
{
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScope<CurrentCompilerOptions, TorqueCompilerOptions> {
        ContextualVariable::<CurrentCompilerOptions, TorqueCompilerOptions>::top()
    }
}

#[cfg(feature = "torque_base")]
impl Top<CurrentScope, *mut Scope> for ContextualVariable<CurrentScope, *mut Scope> {
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScope<CurrentScope, *mut Scope> {
        ContextualVariable::<CurrentScope, *mut Scope>::top()
    }
}

#[cfg(feature = "torque_base")]
impl Top<CurrentSourceFile, SourceId> for ContextualVariable<CurrentSourceFile, SourceId> {
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScope<CurrentSourceFile, SourceId> {
        ContextualVariable::<CurrentSourceFile, SourceId>::top()
    }
}

#[cfg(feature = "torque_base")]
impl Top<CurrentSourcePosition, SourcePosition> for ContextualVariable<CurrentSourcePosition, SourcePosition> {
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScope<CurrentSourcePosition, SourcePosition> {
        ContextualVariable::<CurrentSourcePosition, SourcePosition>::top()
    }
}

#[cfg(feature = "torque_base")]
impl Top<DiagnosticsFiles, VectorSourceId> for ContextualVariable<DiagnosticsFiles, VectorSourceId> {
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScope<DiagnosticsFiles, VectorSourceId> {
        ContextualVariable::<DiagnosticsFiles, VectorSourceId>::top()
    }
}

#[cfg(feature = "torque_base")]
impl Top<GlobalContext, GlobalContext> for ContextualVariable<GlobalContext, GlobalContext> {
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScope<GlobalContext, GlobalContext> {
        ContextualVariable::<GlobalContext, GlobalContext>::top()
    }
}

#[cfg(feature = "torque_base")]
impl Top<CurrentCallable, *mut Callable> for ContextualVariable<CurrentCallable, *mut Callable> {
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScope<CurrentCallable, *mut Callable> {
        ContextualVariable::<CurrentCallable, *mut Callable>::top()
    }
}

#[cfg(feature = "torque_base")]
impl Top<CurrentFileStreams, *mut PerFileStreams> for ContextualVariable<CurrentFileStreams, *mut PerFileStreams> {
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScope<CurrentFileStreams, *mut PerFileStreams> {
        ContextualVariable::<CurrentFileStreams, *mut PerFileStreams>::top()
    }
}

#[cfg(feature = "torque_base")]
impl Top<CurrentReturnValue, optional_2<VisitResult, OptionalMoveBaseVisitResult>>
    for ContextualVariableCurrentReturnValue
{
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScopeCurrentReturnValue {
        ContextualVariableCurrentReturnValue::top()
    }
}

#[cfg(feature = "torque_base")]
impl Top<LabelBindingsManager, BindingsManager<LocalLabel>> for ContextualVariableLabelBindingsManager {
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScopeLabelBindingsManager {
        ContextualVariableLabelBindingsManager::top()
    }
}

#[cfg(feature = "torque_base")]
impl Top<ValueBindingsManager, BindingsManager<LocalValue>> for ContextualVariableValueBindingsManager {
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScopeValueBindingsManager {
        ContextualVariableValueBindingsManager::top()
    }
}

#[cfg(feature = "torque_base")]
impl Top<KytheData, KytheData> for ContextualVariable<KytheData, KytheData> {
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScope<KytheData, KytheData> {
        ContextualVariable::<KytheData, KytheData>::top()
    }
}

#[cfg(feature = "torque_base")]
impl Top<LanguageServerData, LanguageServerData> for ContextualVariable<LanguageServerData, LanguageServerData> {
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScope<LanguageServerData, LanguageServerData> {
        ContextualVariable::<LanguageServerData, LanguageServerData>::top()
    }
}

#[cfg(feature = "torque_base")]
impl Top<Logger, Logger> for ContextualVariable<Logger, Logger> {
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScope<Logger, Logger> { ContextualVariable::<Logger, Logger>::top() }
}

#[cfg(feature = "torque_base")]
impl Top<RustBorder, RustBorder> for ContextualVariable<RustBorder, RustBorder> {
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScope<RustBorder, RustBorder> {
        ContextualVariable::<RustBorder, RustBorder>::top()
    }
}

#[cfg(feature = "torque_base")]
impl Top<SourceFileMap, SourceFileMap> for ContextualVariable<SourceFileMap, SourceFileMap> {
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScope<SourceFileMap, SourceFileMap> {
        ContextualVariable::<SourceFileMap, SourceFileMap>::top()
    }
}

#[cfg(feature = "torque_base")]
impl Top<TargetArchitecture, TargetArchitecture> for ContextualVariable<TargetArchitecture, TargetArchitecture> {
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScope<TargetArchitecture, TargetArchitecture> {
        ContextualVariable::<TargetArchitecture, TargetArchitecture>::top()
    }
}

#[cfg(feature = "torque_base")]
impl Top<TorqueFileList, VectorStringAllocator> for ContextualVariable<TorqueFileList, VectorStringAllocator> {
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScope<TorqueFileList, VectorStringAllocator> {
        ContextualVariable::<TorqueFileList, VectorStringAllocator>::top()
    }
}

#[cfg(feature = "torque_base")]
impl Top<TorqueMessages, VectorTorqueMessage> for ContextualVariable<TorqueMessages, VectorTorqueMessage> {
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScope<TorqueMessages, VectorTorqueMessage> {
        ContextualVariable::<TorqueMessages, VectorTorqueMessage>::top()
    }
}

#[cfg(feature = "torque_base")]
impl Top<TypeOracle, TypeOracle> for ContextualVariable<TypeOracle, TypeOracle> {
    #[inline(always)]
    unsafe fn top() -> *mut *mut ContextualVariableScope<TypeOracle, TypeOracle> {
        ContextualVariable::<TypeOracle, TypeOracle>::top()
    }
}
