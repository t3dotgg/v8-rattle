// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/function-kind.h

use crate::src::base::bounds::base_IsInRange_T_T_T_20_971a3;

pub type FunctionKind = u8;
pub mod function_kind {
    /// BEGIN constructable functions
    pub const kNormalFunction: u8 = 0;
    pub const kModule: u8 = 1;
    pub const kModuleWithTopLevelAwait: u8 = 2;
    /// BEGIN class constructors
    /// BEGIN base constructors
    pub const kBaseConstructor: u8 = 3;
    /// BEGIN default constructors
    pub const kDefaultBaseConstructor: u8 = 4;
    /// END base constructors
    /// BEGIN derived constructors
    pub const kDefaultDerivedConstructor: u8 = 5;
    /// END default constructors
    pub const kDerivedConstructor: u8 = 6;
    /// END derived constructors
    /// END class constructors
    /// END constructable functions.
    /// BEGIN accessors
    pub const kGetterFunction: u8 = 7;
    pub const kStaticGetterFunction: u8 = 8;
    pub const kSetterFunction: u8 = 9;
    pub const kStaticSetterFunction: u8 = 10;
    /// END accessors
    /// BEGIN arrow functions
    pub const kArrowFunction: u8 = 11;
    /// BEGIN async functions
    pub const kAsyncArrowFunction: u8 = 12;
    /// END arrow functions
    pub const kAsyncFunction: u8 = 13;
    /// BEGIN concise methods 1
    pub const kAsyncConciseMethod: u8 = 14;
    pub const kStaticAsyncConciseMethod: u8 = 15;
    /// BEGIN generators
    pub const kAsyncConciseGeneratorMethod: u8 = 16;
    pub const kStaticAsyncConciseGeneratorMethod: u8 = 17;
    /// END concise methods 1
    pub const kAsyncGeneratorFunction: u8 = 18;
    /// END async functions
    pub const kGeneratorFunction: u8 = 19;
    /// BEGIN concise methods 2
    pub const kConciseGeneratorMethod: u8 = 20;
    pub const kStaticConciseGeneratorMethod: u8 = 21;
    /// END generators
    pub const kConciseMethod: u8 = 22;
    pub const kStaticConciseMethod: u8 = 23;
    pub const kClassMembersInitializerFunction: u8 = 24;
    pub const kClassMembersInitializerFunctionPrecededByStatic: u8 = 25;
    pub const kClassStaticInitializerFunction: u8 = 26;
    pub const kClassStaticInitializerFunctionPrecededByMember: u8 = 27;
    /// END concise methods 2
    pub const kInvalid: u8 = 28;
    pub const kLastFunctionKind: u8 = kClassStaticInitializerFunctionPrecededByMember;
}

#[inline]
pub unsafe fn IsArrowFunction(kind: FunctionKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, function_kind::kArrowFunction, function_kind::kAsyncArrowFunction)
}

#[inline]
pub unsafe fn IsModule(kind: FunctionKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, function_kind::kModule, function_kind::kModuleWithTopLevelAwait)
}

#[inline]
pub unsafe fn IsModuleWithTopLevelAwait(kind: FunctionKind) -> bool { kind == function_kind::kModuleWithTopLevelAwait }

#[inline]
pub unsafe fn IsAsyncGeneratorFunction(kind: FunctionKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(
        kind,
        function_kind::kAsyncConciseGeneratorMethod,
        function_kind::kAsyncGeneratorFunction,
    )
}

#[inline]
pub unsafe fn IsGeneratorFunction(kind: FunctionKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(
        kind,
        function_kind::kAsyncConciseGeneratorMethod,
        function_kind::kStaticConciseGeneratorMethod,
    )
}

#[inline]
pub unsafe fn IsAsyncFunction(kind: FunctionKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, function_kind::kAsyncArrowFunction, function_kind::kAsyncGeneratorFunction)
}

#[inline]
pub unsafe fn IsResumableFunction(kind: FunctionKind) -> bool {
    IsGeneratorFunction(kind) || IsAsyncFunction(kind) || IsModule(kind)
}

#[inline]
pub unsafe fn IsConciseMethod(kind: FunctionKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(
        kind,
        function_kind::kAsyncConciseMethod,
        function_kind::kStaticAsyncConciseGeneratorMethod,
    ) || base_IsInRange_T_T_T_20_971a3(
        kind,
        function_kind::kConciseGeneratorMethod,
        function_kind::kClassStaticInitializerFunctionPrecededByMember,
    )
}

#[inline]
pub unsafe fn IsFunctionWithoutPrototype(kind: FunctionKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, function_kind::kGetterFunction, function_kind::kAsyncArrowFunction)
        || base_IsInRange_T_T_T_20_971a3(
            kind,
            function_kind::kAsyncConciseMethod,
            function_kind::kStaticAsyncConciseGeneratorMethod,
        )
        || base_IsInRange_T_T_T_20_971a3(
            kind,
            function_kind::kConciseGeneratorMethod,
            function_kind::kClassStaticInitializerFunctionPrecededByMember,
        )
}

#[inline]
pub unsafe fn IsGetterFunction(kind: FunctionKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, function_kind::kGetterFunction, function_kind::kStaticGetterFunction)
}

#[inline]
pub unsafe fn IsSetterFunction(kind: FunctionKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, function_kind::kSetterFunction, function_kind::kStaticSetterFunction)
}

#[inline]
pub unsafe fn IsAccessorFunction(kind: FunctionKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, function_kind::kGetterFunction, function_kind::kStaticSetterFunction)
}

#[inline]
pub unsafe fn IsDefaultConstructor(kind: FunctionKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(
        kind,
        function_kind::kDefaultBaseConstructor,
        function_kind::kDefaultDerivedConstructor,
    )
}

#[inline]
pub unsafe fn IsBaseConstructor(kind: FunctionKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, function_kind::kBaseConstructor, function_kind::kDefaultBaseConstructor)
}

#[inline]
pub unsafe fn IsDerivedConstructor(kind: FunctionKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, function_kind::kDefaultDerivedConstructor, function_kind::kDerivedConstructor)
}

#[inline]
pub unsafe fn IsClassConstructor(kind: FunctionKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, function_kind::kBaseConstructor, function_kind::kDerivedConstructor)
}

#[inline]
pub unsafe fn IsClassInitializerFunction(kind: FunctionKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(
        kind,
        function_kind::kClassMembersInitializerFunction,
        function_kind::kClassStaticInitializerFunctionPrecededByMember,
    )
}

#[inline]
pub unsafe fn IsClassInstanceInitializerFunction(kind: FunctionKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(
        kind,
        function_kind::kClassMembersInitializerFunction,
        function_kind::kClassMembersInitializerFunctionPrecededByStatic,
    )
}

#[inline]
pub unsafe fn IsClassStaticInitializerFunction(kind: FunctionKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(
        kind,
        function_kind::kClassStaticInitializerFunction,
        function_kind::kClassStaticInitializerFunctionPrecededByMember,
    )
}

#[inline]
pub unsafe fn IsConstructable(kind: FunctionKind) -> bool {
    base_IsInRange_T_T_T_20_971a3(kind, function_kind::kNormalFunction, function_kind::kDerivedConstructor)
}

#[inline]
pub unsafe fn IsStatic(kind: FunctionKind) -> bool {
    match kind {
        function_kind::kStaticGetterFunction
        | function_kind::kStaticSetterFunction
        | function_kind::kStaticConciseMethod
        | function_kind::kStaticConciseGeneratorMethod
        | function_kind::kStaticAsyncConciseMethod
        | function_kind::kStaticAsyncConciseGeneratorMethod
        | function_kind::kClassStaticInitializerFunction
        | function_kind::kClassStaticInitializerFunctionPrecededByMember => true,
        _ => false,
    }
}

#[inline]
pub unsafe fn BindsSuper(kind: FunctionKind) -> bool {
    IsConciseMethod(kind) || IsAccessorFunction(kind) || IsClassConstructor(kind)
}
