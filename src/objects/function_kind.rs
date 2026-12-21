// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/function-kind.h

use crate::src::base::bounds::is_in_range_function_kind;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FunctionKind {
    /// BEGIN constructable functions
    NormalFunction,
    Module,
    ModuleWithTopLevelAwait,
    /// BEGIN class constructors
    /// BEGIN base constructors
    BaseConstructor,
    /// BEGIN default constructors
    DefaultBaseConstructor,
    /// END base constructors
    /// BEGIN derived constructors
    DefaultDerivedConstructor,
    /// END default constructors
    DerivedConstructor,
    /// END derived constructors
    /// END class constructors
    /// END constructable functions.
    /// BEGIN accessors
    GetterFunction,
    StaticGetterFunction,
    SetterFunction,
    StaticSetterFunction,
    /// END accessors
    /// BEGIN arrow functions
    ArrowFunction,
    /// BEGIN async functions
    AsyncArrowFunction,
    /// END arrow functions
    AsyncFunction,
    /// BEGIN concise methods 1
    AsyncConciseMethod,
    StaticAsyncConciseMethod,
    /// BEGIN generators
    AsyncConciseGeneratorMethod,
    StaticAsyncConciseGeneratorMethod,
    /// END concise methods 1
    AsyncGeneratorFunction,
    /// END async functions
    GeneratorFunction,
    /// BEGIN concise methods 2
    ConciseGeneratorMethod,
    StaticConciseGeneratorMethod,
    /// END generators
    ConciseMethod,
    StaticConciseMethod,
    ClassMembersInitializerFunction,
    ClassMembersInitializerFunctionPrecededByStatic,
    ClassStaticInitializerFunction,
    ClassStaticInitializerFunctionPrecededByMember,
    /// END concise methods 2
    Invalid,
}

impl FunctionKind {
    pub const LAST_FUNCTION_KIND: Self = Self::ClassStaticInitializerFunctionPrecededByMember;
}

impl FunctionKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Invalid as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[inline]
pub unsafe fn is_arrow_function(kind: FunctionKind) -> bool {
    is_in_range_function_kind(kind, FunctionKind::ArrowFunction, FunctionKind::AsyncArrowFunction)
}

#[inline]
pub unsafe fn is_module(kind: FunctionKind) -> bool {
    is_in_range_function_kind(kind, FunctionKind::Module, FunctionKind::ModuleWithTopLevelAwait)
}

#[inline]
pub unsafe fn is_module_with_top_level_await(kind: FunctionKind) -> bool {
    matches!(kind, FunctionKind::ModuleWithTopLevelAwait)
}

#[inline]
pub unsafe fn is_async_generator_function(kind: FunctionKind) -> bool {
    is_in_range_function_kind(kind, FunctionKind::AsyncConciseGeneratorMethod, FunctionKind::AsyncGeneratorFunction)
}

#[inline]
pub unsafe fn is_generator_function(kind: FunctionKind) -> bool {
    is_in_range_function_kind(
        kind,
        FunctionKind::AsyncConciseGeneratorMethod,
        FunctionKind::StaticConciseGeneratorMethod,
    )
}

#[inline]
pub unsafe fn is_async_function(kind: FunctionKind) -> bool {
    is_in_range_function_kind(kind, FunctionKind::AsyncArrowFunction, FunctionKind::AsyncGeneratorFunction)
}

#[inline]
pub unsafe fn is_resumable_function(kind: FunctionKind) -> bool {
    is_generator_function(kind) || is_async_function(kind) || is_module(kind)
}

#[inline]
pub unsafe fn is_concise_method(kind: FunctionKind) -> bool {
    is_in_range_function_kind(kind, FunctionKind::AsyncConciseMethod, FunctionKind::StaticAsyncConciseGeneratorMethod)
        || is_in_range_function_kind(
            kind,
            FunctionKind::ConciseGeneratorMethod,
            FunctionKind::ClassStaticInitializerFunctionPrecededByMember,
        )
}

#[inline]
pub unsafe fn is_function_without_prototype(kind: FunctionKind) -> bool {
    is_in_range_function_kind(kind, FunctionKind::GetterFunction, FunctionKind::AsyncArrowFunction)
        || is_in_range_function_kind(
            kind,
            FunctionKind::AsyncConciseMethod,
            FunctionKind::StaticAsyncConciseGeneratorMethod,
        )
        || is_in_range_function_kind(
            kind,
            FunctionKind::ConciseGeneratorMethod,
            FunctionKind::ClassStaticInitializerFunctionPrecededByMember,
        )
}

#[inline]
pub unsafe fn is_getter_function(kind: FunctionKind) -> bool {
    is_in_range_function_kind(kind, FunctionKind::GetterFunction, FunctionKind::StaticGetterFunction)
}

#[inline]
pub unsafe fn is_setter_function(kind: FunctionKind) -> bool {
    is_in_range_function_kind(kind, FunctionKind::SetterFunction, FunctionKind::StaticSetterFunction)
}

#[inline]
pub unsafe fn is_accessor_function(kind: FunctionKind) -> bool {
    is_in_range_function_kind(kind, FunctionKind::GetterFunction, FunctionKind::StaticSetterFunction)
}

#[inline]
pub unsafe fn is_default_constructor(kind: FunctionKind) -> bool {
    is_in_range_function_kind(kind, FunctionKind::DefaultBaseConstructor, FunctionKind::DefaultDerivedConstructor)
}

#[inline]
pub unsafe fn is_base_constructor(kind: FunctionKind) -> bool {
    is_in_range_function_kind(kind, FunctionKind::BaseConstructor, FunctionKind::DefaultBaseConstructor)
}

#[inline]
pub unsafe fn is_derived_constructor(kind: FunctionKind) -> bool {
    is_in_range_function_kind(kind, FunctionKind::DefaultDerivedConstructor, FunctionKind::DerivedConstructor)
}

#[inline]
pub unsafe fn is_class_constructor(kind: FunctionKind) -> bool {
    is_in_range_function_kind(kind, FunctionKind::BaseConstructor, FunctionKind::DerivedConstructor)
}

#[inline]
pub unsafe fn is_class_initializer_function(kind: FunctionKind) -> bool {
    is_in_range_function_kind(
        kind,
        FunctionKind::ClassMembersInitializerFunction,
        FunctionKind::ClassStaticInitializerFunctionPrecededByMember,
    )
}

#[inline]
pub unsafe fn is_class_instance_initializer_function(kind: FunctionKind) -> bool {
    is_in_range_function_kind(
        kind,
        FunctionKind::ClassMembersInitializerFunction,
        FunctionKind::ClassMembersInitializerFunctionPrecededByStatic,
    )
}

#[inline]
pub unsafe fn is_class_static_initializer_function(kind: FunctionKind) -> bool {
    is_in_range_function_kind(
        kind,
        FunctionKind::ClassStaticInitializerFunction,
        FunctionKind::ClassStaticInitializerFunctionPrecededByMember,
    )
}

#[inline]
pub unsafe fn is_constructable(kind: FunctionKind) -> bool {
    is_in_range_function_kind(kind, FunctionKind::NormalFunction, FunctionKind::DerivedConstructor)
}

#[inline]
pub unsafe fn is_static(kind: FunctionKind) -> bool {
    match kind {
        FunctionKind::StaticGetterFunction
        | FunctionKind::StaticSetterFunction
        | FunctionKind::StaticConciseMethod
        | FunctionKind::StaticConciseGeneratorMethod
        | FunctionKind::StaticAsyncConciseMethod
        | FunctionKind::StaticAsyncConciseGeneratorMethod
        | FunctionKind::ClassStaticInitializerFunction
        | FunctionKind::ClassStaticInitializerFunctionPrecededByMember => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn binds_super(kind: FunctionKind) -> bool {
    is_concise_method(kind) || is_accessor_function(kind) || is_class_constructor(kind)
}
