// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/builtins/builtins-descriptors.h

use crate::src::common::globals::kJSCallClosureParameterIndex;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ArrayIncludes_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ArrayIncludes_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ArrayIncludes_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ArrayIncludes_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_ArrayIncludes_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_ArrayIncludes_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_ArrayIncludes_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_ArrayIncludes_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_ArrayIncludes_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ArrayIndexOf_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ArrayIndexOf_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ArrayIndexOf_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ArrayIndexOf_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_ArrayIndexOf_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_ArrayIndexOf_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_ArrayIndexOf_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_ArrayIndexOf_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_ArrayIndexOf_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ArrayIteratorPrototypeNext_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ArrayIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ArrayIteratorPrototypeNext_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ArrayIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_ArrayIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_ArrayIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_ArrayIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_ArrayIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_ArrayIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_ArrayIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ArrayPrototypeEntries_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ArrayPrototypeEntries_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ArrayPrototypeEntries_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ArrayPrototypeEntries_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_ArrayPrototypeEntries_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_ArrayPrototypeEntries_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_ArrayPrototypeEntries_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_ArrayPrototypeEntries_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_ArrayPrototypeEntries_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_ArrayPrototypeEntries_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ArrayPrototypeKeys_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ArrayPrototypeKeys_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ArrayPrototypeKeys_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ArrayPrototypeKeys_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_ArrayPrototypeKeys_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_ArrayPrototypeKeys_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_ArrayPrototypeKeys_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_ArrayPrototypeKeys_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_ArrayPrototypeKeys_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_ArrayPrototypeKeys_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ArrayPrototypePop_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ArrayPrototypePop_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ArrayPrototypePop_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ArrayPrototypePop_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_ArrayPrototypePop_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_ArrayPrototypePop_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_ArrayPrototypePop_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_ArrayPrototypePop_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_ArrayPrototypePop_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ArrayPrototypePush_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ArrayPrototypePush_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ArrayPrototypePush_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ArrayPrototypePush_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_ArrayPrototypePush_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_ArrayPrototypePush_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_ArrayPrototypePush_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_ArrayPrototypePush_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_ArrayPrototypePush_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ArrayPrototypeValues_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ArrayPrototypeValues_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ArrayPrototypeValues_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ArrayPrototypeValues_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_ArrayPrototypeValues_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_ArrayPrototypeValues_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_ArrayPrototypeValues_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_ArrayPrototypeValues_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_ArrayPrototypeValues_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_ArrayPrototypeValues_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AsyncFromSyncIteratorCloseSyncAndRethrow_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AsyncFromSyncIteratorCloseSyncAndRethrow_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AsyncFromSyncIteratorCloseSyncAndRethrow_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AsyncFromSyncIteratorCloseSyncAndRethrow_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_AsyncFromSyncIteratorCloseSyncAndRethrow_InterfaceDescriptor_ParameterIndices = 0;
    pub const kError: Builtin_AsyncFromSyncIteratorCloseSyncAndRethrow_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_AsyncFromSyncIteratorCloseSyncAndRethrow_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount:
        Builtin_AsyncFromSyncIteratorCloseSyncAndRethrow_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_AsyncFromSyncIteratorCloseSyncAndRethrow_InterfaceDescriptor_ParameterIndices =
        4;
    pub const kContext: Builtin_AsyncFromSyncIteratorCloseSyncAndRethrow_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_AsyncFromSyncIteratorCloseSyncAndRethrow_InterfaceDescriptor_ParameterIndices =
        6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AsyncFromSyncIteratorPrototypeNext_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AsyncFromSyncIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AsyncFromSyncIteratorPrototypeNext_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AsyncFromSyncIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_AsyncFromSyncIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_AsyncFromSyncIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices =
        1;
    pub const kJSDispatchHandle: Builtin_AsyncFromSyncIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_AsyncFromSyncIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_AsyncFromSyncIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AsyncFromSyncIteratorPrototypeReturn_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AsyncFromSyncIteratorPrototypeReturn_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AsyncFromSyncIteratorPrototypeReturn_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AsyncFromSyncIteratorPrototypeReturn_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_AsyncFromSyncIteratorPrototypeReturn_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount:
        Builtin_AsyncFromSyncIteratorPrototypeReturn_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_AsyncFromSyncIteratorPrototypeReturn_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_AsyncFromSyncIteratorPrototypeReturn_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_AsyncFromSyncIteratorPrototypeReturn_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AsyncFromSyncIteratorPrototypeThrow_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AsyncFromSyncIteratorPrototypeThrow_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AsyncFromSyncIteratorPrototypeThrow_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AsyncFromSyncIteratorPrototypeThrow_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_AsyncFromSyncIteratorPrototypeThrow_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount:
        Builtin_AsyncFromSyncIteratorPrototypeThrow_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_AsyncFromSyncIteratorPrototypeThrow_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_AsyncFromSyncIteratorPrototypeThrow_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_AsyncFromSyncIteratorPrototypeThrow_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AsyncFunctionAwaitRejectClosure_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AsyncFunctionAwaitRejectClosure_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AsyncFunctionAwaitRejectClosure_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AsyncFunctionAwaitRejectClosure_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_AsyncFunctionAwaitRejectClosure_InterfaceDescriptor_ParameterIndices = 0;
    pub const kSentError: Builtin_AsyncFunctionAwaitRejectClosure_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_AsyncFunctionAwaitRejectClosure_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_AsyncFunctionAwaitRejectClosure_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_AsyncFunctionAwaitRejectClosure_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_AsyncFunctionAwaitRejectClosure_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_AsyncFunctionAwaitRejectClosure_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AsyncFunctionAwaitResolveClosure_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AsyncFunctionAwaitResolveClosure_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AsyncFunctionAwaitResolveClosure_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AsyncFunctionAwaitResolveClosure_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_AsyncFunctionAwaitResolveClosure_InterfaceDescriptor_ParameterIndices = 0;
    pub const kSentValue: Builtin_AsyncFunctionAwaitResolveClosure_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_AsyncFunctionAwaitResolveClosure_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_AsyncFunctionAwaitResolveClosure_InterfaceDescriptor_ParameterIndices =
        3;
    pub const kJSDispatchHandle: Builtin_AsyncFunctionAwaitResolveClosure_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_AsyncFunctionAwaitResolveClosure_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_AsyncFunctionAwaitResolveClosure_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AsyncGeneratorAwaitRejectClosure_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AsyncGeneratorAwaitRejectClosure_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AsyncGeneratorAwaitRejectClosure_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AsyncGeneratorAwaitRejectClosure_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_AsyncGeneratorAwaitRejectClosure_InterfaceDescriptor_ParameterIndices = 0;
    pub const kValue: Builtin_AsyncGeneratorAwaitRejectClosure_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_AsyncGeneratorAwaitRejectClosure_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_AsyncGeneratorAwaitRejectClosure_InterfaceDescriptor_ParameterIndices =
        3;
    pub const kJSDispatchHandle: Builtin_AsyncGeneratorAwaitRejectClosure_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_AsyncGeneratorAwaitRejectClosure_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_AsyncGeneratorAwaitRejectClosure_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AsyncGeneratorAwaitResolveClosure_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AsyncGeneratorAwaitResolveClosure_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AsyncGeneratorAwaitResolveClosure_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AsyncGeneratorAwaitResolveClosure_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_AsyncGeneratorAwaitResolveClosure_InterfaceDescriptor_ParameterIndices = 0;
    pub const kValue: Builtin_AsyncGeneratorAwaitResolveClosure_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_AsyncGeneratorAwaitResolveClosure_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_AsyncGeneratorAwaitResolveClosure_InterfaceDescriptor_ParameterIndices =
        3;
    pub const kJSDispatchHandle: Builtin_AsyncGeneratorAwaitResolveClosure_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_AsyncGeneratorAwaitResolveClosure_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_AsyncGeneratorAwaitResolveClosure_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AsyncGeneratorPrototypeNext_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AsyncGeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AsyncGeneratorPrototypeNext_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AsyncGeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_AsyncGeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_AsyncGeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_AsyncGeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_AsyncGeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_AsyncGeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AsyncGeneratorPrototypeReturn_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AsyncGeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AsyncGeneratorPrototypeReturn_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AsyncGeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_AsyncGeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_AsyncGeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_AsyncGeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_AsyncGeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_AsyncGeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AsyncGeneratorPrototypeThrow_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AsyncGeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AsyncGeneratorPrototypeThrow_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AsyncGeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_AsyncGeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_AsyncGeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_AsyncGeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_AsyncGeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_AsyncGeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AsyncGeneratorReturnClosedRejectClosure_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AsyncGeneratorReturnClosedRejectClosure_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AsyncGeneratorReturnClosedRejectClosure_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AsyncGeneratorReturnClosedRejectClosure_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_AsyncGeneratorReturnClosedRejectClosure_InterfaceDescriptor_ParameterIndices = 0;
    pub const kValue: Builtin_AsyncGeneratorReturnClosedRejectClosure_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_AsyncGeneratorReturnClosedRejectClosure_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount:
        Builtin_AsyncGeneratorReturnClosedRejectClosure_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_AsyncGeneratorReturnClosedRejectClosure_InterfaceDescriptor_ParameterIndices =
        4;
    pub const kContext: Builtin_AsyncGeneratorReturnClosedRejectClosure_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_AsyncGeneratorReturnClosedRejectClosure_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AsyncGeneratorReturnClosedResolveClosure_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AsyncGeneratorReturnClosedResolveClosure_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AsyncGeneratorReturnClosedResolveClosure_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AsyncGeneratorReturnClosedResolveClosure_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_AsyncGeneratorReturnClosedResolveClosure_InterfaceDescriptor_ParameterIndices = 0;
    pub const kValue: Builtin_AsyncGeneratorReturnClosedResolveClosure_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_AsyncGeneratorReturnClosedResolveClosure_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount:
        Builtin_AsyncGeneratorReturnClosedResolveClosure_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_AsyncGeneratorReturnClosedResolveClosure_InterfaceDescriptor_ParameterIndices =
        4;
    pub const kContext: Builtin_AsyncGeneratorReturnClosedResolveClosure_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_AsyncGeneratorReturnClosedResolveClosure_InterfaceDescriptor_ParameterIndices =
        6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AsyncGeneratorReturnResolveClosure_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AsyncGeneratorReturnResolveClosure_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AsyncGeneratorReturnResolveClosure_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AsyncGeneratorReturnResolveClosure_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_AsyncGeneratorReturnResolveClosure_InterfaceDescriptor_ParameterIndices = 0;
    pub const kValue: Builtin_AsyncGeneratorReturnResolveClosure_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_AsyncGeneratorReturnResolveClosure_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_AsyncGeneratorReturnResolveClosure_InterfaceDescriptor_ParameterIndices =
        3;
    pub const kJSDispatchHandle: Builtin_AsyncGeneratorReturnResolveClosure_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_AsyncGeneratorReturnResolveClosure_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_AsyncGeneratorReturnResolveClosure_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AsyncGeneratorYieldWithAwaitResolveClosure_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AsyncGeneratorYieldWithAwaitResolveClosure_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AsyncGeneratorYieldWithAwaitResolveClosure_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AsyncGeneratorYieldWithAwaitResolveClosure_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_AsyncGeneratorYieldWithAwaitResolveClosure_InterfaceDescriptor_ParameterIndices = 0;
    pub const kValue: Builtin_AsyncGeneratorYieldWithAwaitResolveClosure_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_AsyncGeneratorYieldWithAwaitResolveClosure_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount:
        Builtin_AsyncGeneratorYieldWithAwaitResolveClosure_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle:
        Builtin_AsyncGeneratorYieldWithAwaitResolveClosure_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_AsyncGeneratorYieldWithAwaitResolveClosure_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_AsyncGeneratorYieldWithAwaitResolveClosure_InterfaceDescriptor_ParameterIndices =
        6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AsyncIteratorValueUnwrap_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AsyncIteratorValueUnwrap_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AsyncIteratorValueUnwrap_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AsyncIteratorValueUnwrap_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_AsyncIteratorValueUnwrap_InterfaceDescriptor_ParameterIndices = 0;
    pub const kValue: Builtin_AsyncIteratorValueUnwrap_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_AsyncIteratorValueUnwrap_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_AsyncIteratorValueUnwrap_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_AsyncIteratorValueUnwrap_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_AsyncIteratorValueUnwrap_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_AsyncIteratorValueUnwrap_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AsyncModuleEvaluate_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AsyncModuleEvaluate_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AsyncModuleEvaluate_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AsyncModuleEvaluate_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_AsyncModuleEvaluate_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_AsyncModuleEvaluate_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_AsyncModuleEvaluate_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_AsyncModuleEvaluate_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_AsyncModuleEvaluate_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AtomicsAdd_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AtomicsAdd_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AtomicsAdd_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AtomicsAdd_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_AtomicsAdd_InterfaceDescriptor_ParameterIndices = 0;
    pub const kArray: Builtin_AtomicsAdd_InterfaceDescriptor_ParameterIndices = 1;
    pub const kIndex: Builtin_AtomicsAdd_InterfaceDescriptor_ParameterIndices = 2;
    pub const kValue: Builtin_AtomicsAdd_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSNewTarget: Builtin_AtomicsAdd_InterfaceDescriptor_ParameterIndices = 4;
    pub const kJSActualArgumentsCount: Builtin_AtomicsAdd_InterfaceDescriptor_ParameterIndices = 5;
    pub const kJSDispatchHandle: Builtin_AtomicsAdd_InterfaceDescriptor_ParameterIndices = 6;
    pub const kContext: Builtin_AtomicsAdd_InterfaceDescriptor_ParameterIndices = 7;
    pub const kParameterCount: Builtin_AtomicsAdd_InterfaceDescriptor_ParameterIndices = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AtomicsAnd_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AtomicsAnd_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AtomicsAnd_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AtomicsAnd_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_AtomicsAnd_InterfaceDescriptor_ParameterIndices = 0;
    pub const kArray: Builtin_AtomicsAnd_InterfaceDescriptor_ParameterIndices = 1;
    pub const kIndex: Builtin_AtomicsAnd_InterfaceDescriptor_ParameterIndices = 2;
    pub const kValue: Builtin_AtomicsAnd_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSNewTarget: Builtin_AtomicsAnd_InterfaceDescriptor_ParameterIndices = 4;
    pub const kJSActualArgumentsCount: Builtin_AtomicsAnd_InterfaceDescriptor_ParameterIndices = 5;
    pub const kJSDispatchHandle: Builtin_AtomicsAnd_InterfaceDescriptor_ParameterIndices = 6;
    pub const kContext: Builtin_AtomicsAnd_InterfaceDescriptor_ParameterIndices = 7;
    pub const kParameterCount: Builtin_AtomicsAnd_InterfaceDescriptor_ParameterIndices = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AtomicsCompareExchange_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AtomicsCompareExchange_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AtomicsCompareExchange_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AtomicsCompareExchange_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_AtomicsCompareExchange_InterfaceDescriptor_ParameterIndices = 0;
    pub const kArray: Builtin_AtomicsCompareExchange_InterfaceDescriptor_ParameterIndices = 1;
    pub const kIndex: Builtin_AtomicsCompareExchange_InterfaceDescriptor_ParameterIndices = 2;
    pub const kOldValue: Builtin_AtomicsCompareExchange_InterfaceDescriptor_ParameterIndices = 3;
    pub const kNewValue: Builtin_AtomicsCompareExchange_InterfaceDescriptor_ParameterIndices = 4;
    pub const kJSNewTarget: Builtin_AtomicsCompareExchange_InterfaceDescriptor_ParameterIndices = 5;
    pub const kJSActualArgumentsCount: Builtin_AtomicsCompareExchange_InterfaceDescriptor_ParameterIndices = 6;
    pub const kJSDispatchHandle: Builtin_AtomicsCompareExchange_InterfaceDescriptor_ParameterIndices = 7;
    pub const kContext: Builtin_AtomicsCompareExchange_InterfaceDescriptor_ParameterIndices = 8;
    pub const kParameterCount: Builtin_AtomicsCompareExchange_InterfaceDescriptor_ParameterIndices = 9;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AtomicsExchange_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AtomicsExchange_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AtomicsExchange_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AtomicsExchange_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_AtomicsExchange_InterfaceDescriptor_ParameterIndices = 0;
    pub const kArray: Builtin_AtomicsExchange_InterfaceDescriptor_ParameterIndices = 1;
    pub const kIndex: Builtin_AtomicsExchange_InterfaceDescriptor_ParameterIndices = 2;
    pub const kValue: Builtin_AtomicsExchange_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSNewTarget: Builtin_AtomicsExchange_InterfaceDescriptor_ParameterIndices = 4;
    pub const kJSActualArgumentsCount: Builtin_AtomicsExchange_InterfaceDescriptor_ParameterIndices = 5;
    pub const kJSDispatchHandle: Builtin_AtomicsExchange_InterfaceDescriptor_ParameterIndices = 6;
    pub const kContext: Builtin_AtomicsExchange_InterfaceDescriptor_ParameterIndices = 7;
    pub const kParameterCount: Builtin_AtomicsExchange_InterfaceDescriptor_ParameterIndices = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AtomicsLoad_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AtomicsLoad_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AtomicsLoad_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AtomicsLoad_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_AtomicsLoad_InterfaceDescriptor_ParameterIndices = 0;
    pub const kArray: Builtin_AtomicsLoad_InterfaceDescriptor_ParameterIndices = 1;
    pub const kIndex: Builtin_AtomicsLoad_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSNewTarget: Builtin_AtomicsLoad_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSActualArgumentsCount: Builtin_AtomicsLoad_InterfaceDescriptor_ParameterIndices = 4;
    pub const kJSDispatchHandle: Builtin_AtomicsLoad_InterfaceDescriptor_ParameterIndices = 5;
    pub const kContext: Builtin_AtomicsLoad_InterfaceDescriptor_ParameterIndices = 6;
    pub const kParameterCount: Builtin_AtomicsLoad_InterfaceDescriptor_ParameterIndices = 7;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AtomicsOr_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AtomicsOr_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AtomicsOr_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AtomicsOr_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_AtomicsOr_InterfaceDescriptor_ParameterIndices = 0;
    pub const kArray: Builtin_AtomicsOr_InterfaceDescriptor_ParameterIndices = 1;
    pub const kIndex: Builtin_AtomicsOr_InterfaceDescriptor_ParameterIndices = 2;
    pub const kValue: Builtin_AtomicsOr_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSNewTarget: Builtin_AtomicsOr_InterfaceDescriptor_ParameterIndices = 4;
    pub const kJSActualArgumentsCount: Builtin_AtomicsOr_InterfaceDescriptor_ParameterIndices = 5;
    pub const kJSDispatchHandle: Builtin_AtomicsOr_InterfaceDescriptor_ParameterIndices = 6;
    pub const kContext: Builtin_AtomicsOr_InterfaceDescriptor_ParameterIndices = 7;
    pub const kParameterCount: Builtin_AtomicsOr_InterfaceDescriptor_ParameterIndices = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AtomicsStore_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AtomicsStore_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AtomicsStore_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AtomicsStore_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_AtomicsStore_InterfaceDescriptor_ParameterIndices = 0;
    pub const kArray: Builtin_AtomicsStore_InterfaceDescriptor_ParameterIndices = 1;
    pub const kIndex: Builtin_AtomicsStore_InterfaceDescriptor_ParameterIndices = 2;
    pub const kValue: Builtin_AtomicsStore_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSNewTarget: Builtin_AtomicsStore_InterfaceDescriptor_ParameterIndices = 4;
    pub const kJSActualArgumentsCount: Builtin_AtomicsStore_InterfaceDescriptor_ParameterIndices = 5;
    pub const kJSDispatchHandle: Builtin_AtomicsStore_InterfaceDescriptor_ParameterIndices = 6;
    pub const kContext: Builtin_AtomicsStore_InterfaceDescriptor_ParameterIndices = 7;
    pub const kParameterCount: Builtin_AtomicsStore_InterfaceDescriptor_ParameterIndices = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AtomicsSub_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AtomicsSub_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AtomicsSub_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AtomicsSub_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_AtomicsSub_InterfaceDescriptor_ParameterIndices = 0;
    pub const kArray: Builtin_AtomicsSub_InterfaceDescriptor_ParameterIndices = 1;
    pub const kIndex: Builtin_AtomicsSub_InterfaceDescriptor_ParameterIndices = 2;
    pub const kValue: Builtin_AtomicsSub_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSNewTarget: Builtin_AtomicsSub_InterfaceDescriptor_ParameterIndices = 4;
    pub const kJSActualArgumentsCount: Builtin_AtomicsSub_InterfaceDescriptor_ParameterIndices = 5;
    pub const kJSDispatchHandle: Builtin_AtomicsSub_InterfaceDescriptor_ParameterIndices = 6;
    pub const kContext: Builtin_AtomicsSub_InterfaceDescriptor_ParameterIndices = 7;
    pub const kParameterCount: Builtin_AtomicsSub_InterfaceDescriptor_ParameterIndices = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_AtomicsXor_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_AtomicsXor_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_AtomicsXor_InterfaceDescriptor {
    pub const kJSTarget: Builtin_AtomicsXor_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_AtomicsXor_InterfaceDescriptor_ParameterIndices = 0;
    pub const kArray: Builtin_AtomicsXor_InterfaceDescriptor_ParameterIndices = 1;
    pub const kIndex: Builtin_AtomicsXor_InterfaceDescriptor_ParameterIndices = 2;
    pub const kValue: Builtin_AtomicsXor_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSNewTarget: Builtin_AtomicsXor_InterfaceDescriptor_ParameterIndices = 4;
    pub const kJSActualArgumentsCount: Builtin_AtomicsXor_InterfaceDescriptor_ParameterIndices = 5;
    pub const kJSDispatchHandle: Builtin_AtomicsXor_InterfaceDescriptor_ParameterIndices = 6;
    pub const kContext: Builtin_AtomicsXor_InterfaceDescriptor_ParameterIndices = 7;
    pub const kParameterCount: Builtin_AtomicsXor_InterfaceDescriptor_ParameterIndices = 8;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_DatePrototypeGetDate_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_DatePrototypeGetDate_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_DatePrototypeGetDate_InterfaceDescriptor {
    pub const kJSTarget: Builtin_DatePrototypeGetDate_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_DatePrototypeGetDate_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_DatePrototypeGetDate_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_DatePrototypeGetDate_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_DatePrototypeGetDate_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_DatePrototypeGetDate_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_DatePrototypeGetDate_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_DatePrototypeGetDay_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_DatePrototypeGetDay_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_DatePrototypeGetDay_InterfaceDescriptor {
    pub const kJSTarget: Builtin_DatePrototypeGetDay_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_DatePrototypeGetDay_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_DatePrototypeGetDay_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_DatePrototypeGetDay_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_DatePrototypeGetDay_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_DatePrototypeGetDay_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_DatePrototypeGetDay_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_DatePrototypeGetFullYear_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_DatePrototypeGetFullYear_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_DatePrototypeGetFullYear_InterfaceDescriptor {
    pub const kJSTarget: Builtin_DatePrototypeGetFullYear_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_DatePrototypeGetFullYear_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_DatePrototypeGetFullYear_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_DatePrototypeGetFullYear_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_DatePrototypeGetFullYear_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_DatePrototypeGetFullYear_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_DatePrototypeGetFullYear_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_DatePrototypeGetHours_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_DatePrototypeGetHours_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_DatePrototypeGetHours_InterfaceDescriptor {
    pub const kJSTarget: Builtin_DatePrototypeGetHours_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_DatePrototypeGetHours_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_DatePrototypeGetHours_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_DatePrototypeGetHours_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_DatePrototypeGetHours_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_DatePrototypeGetHours_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_DatePrototypeGetHours_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_DatePrototypeGetMilliseconds_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_DatePrototypeGetMilliseconds_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_DatePrototypeGetMilliseconds_InterfaceDescriptor {
    pub const kJSTarget: Builtin_DatePrototypeGetMilliseconds_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_DatePrototypeGetMilliseconds_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_DatePrototypeGetMilliseconds_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_DatePrototypeGetMilliseconds_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_DatePrototypeGetMilliseconds_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_DatePrototypeGetMilliseconds_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_DatePrototypeGetMilliseconds_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_DatePrototypeGetMinutes_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_DatePrototypeGetMinutes_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_DatePrototypeGetMinutes_InterfaceDescriptor {
    pub const kJSTarget: Builtin_DatePrototypeGetMinutes_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_DatePrototypeGetMinutes_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_DatePrototypeGetMinutes_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_DatePrototypeGetMinutes_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_DatePrototypeGetMinutes_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_DatePrototypeGetMinutes_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_DatePrototypeGetMinutes_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_DatePrototypeGetMonth_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_DatePrototypeGetMonth_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_DatePrototypeGetMonth_InterfaceDescriptor {
    pub const kJSTarget: Builtin_DatePrototypeGetMonth_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_DatePrototypeGetMonth_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_DatePrototypeGetMonth_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_DatePrototypeGetMonth_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_DatePrototypeGetMonth_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_DatePrototypeGetMonth_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_DatePrototypeGetMonth_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_DatePrototypeGetSeconds_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_DatePrototypeGetSeconds_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_DatePrototypeGetSeconds_InterfaceDescriptor {
    pub const kJSTarget: Builtin_DatePrototypeGetSeconds_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_DatePrototypeGetSeconds_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_DatePrototypeGetSeconds_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_DatePrototypeGetSeconds_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_DatePrototypeGetSeconds_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_DatePrototypeGetSeconds_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_DatePrototypeGetSeconds_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_DatePrototypeGetTime_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_DatePrototypeGetTime_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_DatePrototypeGetTime_InterfaceDescriptor {
    pub const kJSTarget: Builtin_DatePrototypeGetTime_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_DatePrototypeGetTime_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_DatePrototypeGetTime_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_DatePrototypeGetTime_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_DatePrototypeGetTime_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_DatePrototypeGetTime_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_DatePrototypeGetTime_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_DatePrototypeGetTimezoneOffset_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_DatePrototypeGetTimezoneOffset_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_DatePrototypeGetTimezoneOffset_InterfaceDescriptor {
    pub const kJSTarget: Builtin_DatePrototypeGetTimezoneOffset_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_DatePrototypeGetTimezoneOffset_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_DatePrototypeGetTimezoneOffset_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_DatePrototypeGetTimezoneOffset_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_DatePrototypeGetTimezoneOffset_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_DatePrototypeGetTimezoneOffset_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_DatePrototypeGetTimezoneOffset_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_DatePrototypeGetUTCDate_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_DatePrototypeGetUTCDate_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_DatePrototypeGetUTCDate_InterfaceDescriptor {
    pub const kJSTarget: Builtin_DatePrototypeGetUTCDate_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_DatePrototypeGetUTCDate_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_DatePrototypeGetUTCDate_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_DatePrototypeGetUTCDate_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_DatePrototypeGetUTCDate_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_DatePrototypeGetUTCDate_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_DatePrototypeGetUTCDate_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_DatePrototypeGetUTCDay_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_DatePrototypeGetUTCDay_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_DatePrototypeGetUTCDay_InterfaceDescriptor {
    pub const kJSTarget: Builtin_DatePrototypeGetUTCDay_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_DatePrototypeGetUTCDay_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_DatePrototypeGetUTCDay_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_DatePrototypeGetUTCDay_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_DatePrototypeGetUTCDay_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_DatePrototypeGetUTCDay_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_DatePrototypeGetUTCDay_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_DatePrototypeGetUTCFullYear_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_DatePrototypeGetUTCFullYear_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_DatePrototypeGetUTCFullYear_InterfaceDescriptor {
    pub const kJSTarget: Builtin_DatePrototypeGetUTCFullYear_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_DatePrototypeGetUTCFullYear_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_DatePrototypeGetUTCFullYear_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_DatePrototypeGetUTCFullYear_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_DatePrototypeGetUTCFullYear_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_DatePrototypeGetUTCFullYear_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_DatePrototypeGetUTCFullYear_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_DatePrototypeGetUTCHours_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_DatePrototypeGetUTCHours_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_DatePrototypeGetUTCHours_InterfaceDescriptor {
    pub const kJSTarget: Builtin_DatePrototypeGetUTCHours_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_DatePrototypeGetUTCHours_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_DatePrototypeGetUTCHours_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_DatePrototypeGetUTCHours_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_DatePrototypeGetUTCHours_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_DatePrototypeGetUTCHours_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_DatePrototypeGetUTCHours_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_DatePrototypeGetUTCMilliseconds_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_DatePrototypeGetUTCMilliseconds_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_DatePrototypeGetUTCMilliseconds_InterfaceDescriptor {
    pub const kJSTarget: Builtin_DatePrototypeGetUTCMilliseconds_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_DatePrototypeGetUTCMilliseconds_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_DatePrototypeGetUTCMilliseconds_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_DatePrototypeGetUTCMilliseconds_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_DatePrototypeGetUTCMilliseconds_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_DatePrototypeGetUTCMilliseconds_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_DatePrototypeGetUTCMilliseconds_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_DatePrototypeGetUTCMinutes_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_DatePrototypeGetUTCMinutes_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_DatePrototypeGetUTCMinutes_InterfaceDescriptor {
    pub const kJSTarget: Builtin_DatePrototypeGetUTCMinutes_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_DatePrototypeGetUTCMinutes_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_DatePrototypeGetUTCMinutes_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_DatePrototypeGetUTCMinutes_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_DatePrototypeGetUTCMinutes_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_DatePrototypeGetUTCMinutes_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_DatePrototypeGetUTCMinutes_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_DatePrototypeGetUTCMonth_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_DatePrototypeGetUTCMonth_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_DatePrototypeGetUTCMonth_InterfaceDescriptor {
    pub const kJSTarget: Builtin_DatePrototypeGetUTCMonth_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_DatePrototypeGetUTCMonth_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_DatePrototypeGetUTCMonth_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_DatePrototypeGetUTCMonth_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_DatePrototypeGetUTCMonth_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_DatePrototypeGetUTCMonth_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_DatePrototypeGetUTCMonth_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_DatePrototypeGetUTCSeconds_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_DatePrototypeGetUTCSeconds_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_DatePrototypeGetUTCSeconds_InterfaceDescriptor {
    pub const kJSTarget: Builtin_DatePrototypeGetUTCSeconds_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_DatePrototypeGetUTCSeconds_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_DatePrototypeGetUTCSeconds_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_DatePrototypeGetUTCSeconds_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_DatePrototypeGetUTCSeconds_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_DatePrototypeGetUTCSeconds_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_DatePrototypeGetUTCSeconds_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_DatePrototypeToPrimitive_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_DatePrototypeToPrimitive_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_DatePrototypeToPrimitive_InterfaceDescriptor {
    pub const kJSTarget: Builtin_DatePrototypeToPrimitive_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_DatePrototypeToPrimitive_InterfaceDescriptor_ParameterIndices = 0;
    pub const kHint: Builtin_DatePrototypeToPrimitive_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_DatePrototypeToPrimitive_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_DatePrototypeToPrimitive_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_DatePrototypeToPrimitive_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_DatePrototypeToPrimitive_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_DatePrototypeToPrimitive_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_DatePrototypeValueOf_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_DatePrototypeValueOf_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_DatePrototypeValueOf_InterfaceDescriptor {
    pub const kJSTarget: Builtin_DatePrototypeValueOf_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_DatePrototypeValueOf_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_DatePrototypeValueOf_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_DatePrototypeValueOf_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_DatePrototypeValueOf_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_DatePrototypeValueOf_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_DatePrototypeValueOf_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_DebugBreakTrampoline_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_DebugBreakTrampoline_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_DebugBreakTrampoline_InterfaceDescriptor {
    pub const kJSTarget: Builtin_DebugBreakTrampoline_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_DebugBreakTrampoline_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_DebugBreakTrampoline_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_DebugBreakTrampoline_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_DebugBreakTrampoline_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_DebugBreakTrampoline_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_GeneratorPrototypeNext_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_GeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_GeneratorPrototypeNext_InterfaceDescriptor {
    pub const kJSTarget: Builtin_GeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_GeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_GeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_GeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_GeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_GeneratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_GeneratorPrototypeReturn_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_GeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_GeneratorPrototypeReturn_InterfaceDescriptor {
    pub const kJSTarget: Builtin_GeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_GeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_GeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_GeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_GeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_GeneratorPrototypeReturn_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_GeneratorPrototypeThrow_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_GeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_GeneratorPrototypeThrow_InterfaceDescriptor {
    pub const kJSTarget: Builtin_GeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_GeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_GeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_GeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_GeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_GeneratorPrototypeThrow_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_GlobalIsFinite_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_GlobalIsFinite_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_GlobalIsFinite_InterfaceDescriptor {
    pub const kJSTarget: Builtin_GlobalIsFinite_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_GlobalIsFinite_InterfaceDescriptor_ParameterIndices = 0;
    pub const kNumber: Builtin_GlobalIsFinite_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_GlobalIsFinite_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_GlobalIsFinite_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_GlobalIsFinite_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_GlobalIsFinite_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_GlobalIsFinite_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_GlobalIsNaN_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_GlobalIsNaN_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_GlobalIsNaN_InterfaceDescriptor {
    pub const kJSTarget: Builtin_GlobalIsNaN_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_GlobalIsNaN_InterfaceDescriptor_ParameterIndices = 0;
    pub const kNumber: Builtin_GlobalIsNaN_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_GlobalIsNaN_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_GlobalIsNaN_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_GlobalIsNaN_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_GlobalIsNaN_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_GlobalIsNaN_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_GlobalQueueMicrotask_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_GlobalQueueMicrotask_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_GlobalQueueMicrotask_InterfaceDescriptor {
    pub const kJSTarget: Builtin_GlobalQueueMicrotask_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_GlobalQueueMicrotask_InterfaceDescriptor_ParameterIndices = 0;
    pub const kCallback: Builtin_GlobalQueueMicrotask_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_GlobalQueueMicrotask_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_GlobalQueueMicrotask_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_GlobalQueueMicrotask_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_GlobalQueueMicrotask_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_GlobalQueueMicrotask_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ListFormatPrototypeFormatToParts_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ListFormatPrototypeFormatToParts_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ListFormatPrototypeFormatToParts_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ListFormatPrototypeFormatToParts_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_ListFormatPrototypeFormatToParts_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_ListFormatPrototypeFormatToParts_InterfaceDescriptor_ParameterIndices =
        1;
    pub const kJSDispatchHandle: Builtin_ListFormatPrototypeFormatToParts_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_ListFormatPrototypeFormatToParts_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_ListFormatPrototypeFormatToParts_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ListFormatPrototypeFormat_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ListFormatPrototypeFormat_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ListFormatPrototypeFormat_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ListFormatPrototypeFormat_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_ListFormatPrototypeFormat_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_ListFormatPrototypeFormat_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_ListFormatPrototypeFormat_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_ListFormatPrototypeFormat_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_ListFormatPrototypeFormat_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_MapConstructor_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_MapConstructor_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_MapConstructor_InterfaceDescriptor {
    pub const kJSTarget: Builtin_MapConstructor_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_MapConstructor_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_MapConstructor_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_MapConstructor_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_MapConstructor_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_MapConstructor_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_MapIteratorPrototypeNext_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_MapIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_MapIteratorPrototypeNext_InterfaceDescriptor {
    pub const kJSTarget: Builtin_MapIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_MapIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_MapIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_MapIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_MapIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_MapIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_MapIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_MapPrototypeDelete_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_MapPrototypeDelete_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_MapPrototypeDelete_InterfaceDescriptor {
    pub const kJSTarget: Builtin_MapPrototypeDelete_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_MapPrototypeDelete_InterfaceDescriptor_ParameterIndices = 0;
    pub const kKey: Builtin_MapPrototypeDelete_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_MapPrototypeDelete_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_MapPrototypeDelete_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_MapPrototypeDelete_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_MapPrototypeDelete_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_MapPrototypeDelete_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_MapPrototypeEntries_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_MapPrototypeEntries_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_MapPrototypeEntries_InterfaceDescriptor {
    pub const kJSTarget: Builtin_MapPrototypeEntries_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_MapPrototypeEntries_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_MapPrototypeEntries_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_MapPrototypeEntries_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_MapPrototypeEntries_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_MapPrototypeEntries_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_MapPrototypeEntries_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_MapPrototypeForEach_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_MapPrototypeForEach_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_MapPrototypeForEach_InterfaceDescriptor {
    pub const kJSTarget: Builtin_MapPrototypeForEach_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_MapPrototypeForEach_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_MapPrototypeForEach_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_MapPrototypeForEach_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_MapPrototypeForEach_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_MapPrototypeForEach_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_MapPrototypeGetOrInsertComputed_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_MapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_MapPrototypeGetOrInsertComputed_InterfaceDescriptor {
    pub const kJSTarget: Builtin_MapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_MapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices = 0;
    pub const kKey: Builtin_MapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices = 1;
    pub const kCallbackfn: Builtin_MapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSNewTarget: Builtin_MapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSActualArgumentsCount: Builtin_MapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices = 4;
    pub const kJSDispatchHandle: Builtin_MapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices = 5;
    pub const kContext: Builtin_MapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices = 6;
    pub const kParameterCount: Builtin_MapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices = 7;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_MapPrototypeGetOrInsert_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_MapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_MapPrototypeGetOrInsert_InterfaceDescriptor {
    pub const kJSTarget: Builtin_MapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_MapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices = 0;
    pub const kKey: Builtin_MapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices = 1;
    pub const kValue: Builtin_MapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSNewTarget: Builtin_MapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSActualArgumentsCount: Builtin_MapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices = 4;
    pub const kJSDispatchHandle: Builtin_MapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices = 5;
    pub const kContext: Builtin_MapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices = 6;
    pub const kParameterCount: Builtin_MapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices = 7;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_MapPrototypeGetSize_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_MapPrototypeGetSize_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_MapPrototypeGetSize_InterfaceDescriptor {
    pub const kJSTarget: Builtin_MapPrototypeGetSize_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_MapPrototypeGetSize_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_MapPrototypeGetSize_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_MapPrototypeGetSize_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_MapPrototypeGetSize_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_MapPrototypeGetSize_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_MapPrototypeGetSize_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_MapPrototypeGet_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_MapPrototypeGet_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_MapPrototypeGet_InterfaceDescriptor {
    pub const kJSTarget: Builtin_MapPrototypeGet_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_MapPrototypeGet_InterfaceDescriptor_ParameterIndices = 0;
    pub const kKey: Builtin_MapPrototypeGet_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_MapPrototypeGet_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_MapPrototypeGet_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_MapPrototypeGet_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_MapPrototypeGet_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_MapPrototypeGet_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_MapPrototypeHas_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_MapPrototypeHas_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_MapPrototypeHas_InterfaceDescriptor {
    pub const kJSTarget: Builtin_MapPrototypeHas_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_MapPrototypeHas_InterfaceDescriptor_ParameterIndices = 0;
    pub const kKey: Builtin_MapPrototypeHas_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_MapPrototypeHas_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_MapPrototypeHas_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_MapPrototypeHas_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_MapPrototypeHas_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_MapPrototypeHas_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_MapPrototypeKeys_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_MapPrototypeKeys_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_MapPrototypeKeys_InterfaceDescriptor {
    pub const kJSTarget: Builtin_MapPrototypeKeys_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_MapPrototypeKeys_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_MapPrototypeKeys_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_MapPrototypeKeys_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_MapPrototypeKeys_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_MapPrototypeKeys_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_MapPrototypeKeys_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_MapPrototypeSet_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_MapPrototypeSet_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_MapPrototypeSet_InterfaceDescriptor {
    pub const kJSTarget: Builtin_MapPrototypeSet_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_MapPrototypeSet_InterfaceDescriptor_ParameterIndices = 0;
    pub const kKey: Builtin_MapPrototypeSet_InterfaceDescriptor_ParameterIndices = 1;
    pub const kValue: Builtin_MapPrototypeSet_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSNewTarget: Builtin_MapPrototypeSet_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSActualArgumentsCount: Builtin_MapPrototypeSet_InterfaceDescriptor_ParameterIndices = 4;
    pub const kJSDispatchHandle: Builtin_MapPrototypeSet_InterfaceDescriptor_ParameterIndices = 5;
    pub const kContext: Builtin_MapPrototypeSet_InterfaceDescriptor_ParameterIndices = 6;
    pub const kParameterCount: Builtin_MapPrototypeSet_InterfaceDescriptor_ParameterIndices = 7;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_MapPrototypeValues_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_MapPrototypeValues_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_MapPrototypeValues_InterfaceDescriptor {
    pub const kJSTarget: Builtin_MapPrototypeValues_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_MapPrototypeValues_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_MapPrototypeValues_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_MapPrototypeValues_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_MapPrototypeValues_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_MapPrototypeValues_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_MapPrototypeValues_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ObjectAssign_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ObjectAssign_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ObjectAssign_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ObjectAssign_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_ObjectAssign_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_ObjectAssign_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_ObjectAssign_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_ObjectAssign_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_ObjectAssign_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ObjectCreate_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ObjectCreate_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ObjectCreate_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ObjectCreate_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_ObjectCreate_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_ObjectCreate_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_ObjectCreate_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_ObjectCreate_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_ObjectCreate_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ObjectEntries_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ObjectEntries_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ObjectEntries_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ObjectEntries_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_ObjectEntries_InterfaceDescriptor_ParameterIndices = 0;
    pub const kObject: Builtin_ObjectEntries_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_ObjectEntries_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_ObjectEntries_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_ObjectEntries_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_ObjectEntries_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_ObjectEntries_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ObjectGetOwnPropertyDescriptor_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ObjectGetOwnPropertyDescriptor_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ObjectGetOwnPropertyDescriptor_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ObjectGetOwnPropertyDescriptor_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_ObjectGetOwnPropertyDescriptor_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_ObjectGetOwnPropertyDescriptor_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_ObjectGetOwnPropertyDescriptor_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_ObjectGetOwnPropertyDescriptor_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_ObjectGetOwnPropertyDescriptor_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ObjectGetOwnPropertyNames_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ObjectGetOwnPropertyNames_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ObjectGetOwnPropertyNames_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ObjectGetOwnPropertyNames_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_ObjectGetOwnPropertyNames_InterfaceDescriptor_ParameterIndices = 0;
    pub const kObject: Builtin_ObjectGetOwnPropertyNames_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_ObjectGetOwnPropertyNames_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_ObjectGetOwnPropertyNames_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_ObjectGetOwnPropertyNames_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_ObjectGetOwnPropertyNames_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_ObjectGetOwnPropertyNames_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ObjectHasOwn_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ObjectHasOwn_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ObjectHasOwn_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ObjectHasOwn_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_ObjectHasOwn_InterfaceDescriptor_ParameterIndices = 0;
    pub const kObject: Builtin_ObjectHasOwn_InterfaceDescriptor_ParameterIndices = 1;
    pub const kKey: Builtin_ObjectHasOwn_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSNewTarget: Builtin_ObjectHasOwn_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSActualArgumentsCount: Builtin_ObjectHasOwn_InterfaceDescriptor_ParameterIndices = 4;
    pub const kJSDispatchHandle: Builtin_ObjectHasOwn_InterfaceDescriptor_ParameterIndices = 5;
    pub const kContext: Builtin_ObjectHasOwn_InterfaceDescriptor_ParameterIndices = 6;
    pub const kParameterCount: Builtin_ObjectHasOwn_InterfaceDescriptor_ParameterIndices = 7;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ObjectIs_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ObjectIs_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ObjectIs_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ObjectIs_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_ObjectIs_InterfaceDescriptor_ParameterIndices = 0;
    pub const kLeft: Builtin_ObjectIs_InterfaceDescriptor_ParameterIndices = 1;
    pub const kRight: Builtin_ObjectIs_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSNewTarget: Builtin_ObjectIs_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSActualArgumentsCount: Builtin_ObjectIs_InterfaceDescriptor_ParameterIndices = 4;
    pub const kJSDispatchHandle: Builtin_ObjectIs_InterfaceDescriptor_ParameterIndices = 5;
    pub const kContext: Builtin_ObjectIs_InterfaceDescriptor_ParameterIndices = 6;
    pub const kParameterCount: Builtin_ObjectIs_InterfaceDescriptor_ParameterIndices = 7;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ObjectKeys_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ObjectKeys_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ObjectKeys_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ObjectKeys_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_ObjectKeys_InterfaceDescriptor_ParameterIndices = 0;
    pub const kObject: Builtin_ObjectKeys_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_ObjectKeys_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_ObjectKeys_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_ObjectKeys_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_ObjectKeys_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_ObjectKeys_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ObjectPrototypeHasOwnProperty_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ObjectPrototypeHasOwnProperty_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ObjectPrototypeHasOwnProperty_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ObjectPrototypeHasOwnProperty_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_ObjectPrototypeHasOwnProperty_InterfaceDescriptor_ParameterIndices = 0;
    pub const kKey: Builtin_ObjectPrototypeHasOwnProperty_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_ObjectPrototypeHasOwnProperty_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_ObjectPrototypeHasOwnProperty_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_ObjectPrototypeHasOwnProperty_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_ObjectPrototypeHasOwnProperty_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_ObjectPrototypeHasOwnProperty_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ObjectPrototypeIsPrototypeOf_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ObjectPrototypeIsPrototypeOf_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ObjectPrototypeIsPrototypeOf_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ObjectPrototypeIsPrototypeOf_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_ObjectPrototypeIsPrototypeOf_InterfaceDescriptor_ParameterIndices = 0;
    pub const kValue: Builtin_ObjectPrototypeIsPrototypeOf_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_ObjectPrototypeIsPrototypeOf_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_ObjectPrototypeIsPrototypeOf_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_ObjectPrototypeIsPrototypeOf_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_ObjectPrototypeIsPrototypeOf_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_ObjectPrototypeIsPrototypeOf_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ObjectValues_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ObjectValues_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ObjectValues_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ObjectValues_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_ObjectValues_InterfaceDescriptor_ParameterIndices = 0;
    pub const kObject: Builtin_ObjectValues_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_ObjectValues_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_ObjectValues_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_ObjectValues_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_ObjectValues_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_ObjectValues_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_RegExpConstructor_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_RegExpConstructor_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_RegExpConstructor_InterfaceDescriptor {
    pub const kJSTarget: Builtin_RegExpConstructor_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_RegExpConstructor_InterfaceDescriptor_ParameterIndices = 0;
    pub const kPattern: Builtin_RegExpConstructor_InterfaceDescriptor_ParameterIndices = 1;
    pub const kFlags: Builtin_RegExpConstructor_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSNewTarget: Builtin_RegExpConstructor_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSActualArgumentsCount: Builtin_RegExpConstructor_InterfaceDescriptor_ParameterIndices = 4;
    pub const kJSDispatchHandle: Builtin_RegExpConstructor_InterfaceDescriptor_ParameterIndices = 5;
    pub const kContext: Builtin_RegExpConstructor_InterfaceDescriptor_ParameterIndices = 6;
    pub const kParameterCount: Builtin_RegExpConstructor_InterfaceDescriptor_ParameterIndices = 7;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_RegExpPrototypeCompile_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_RegExpPrototypeCompile_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_RegExpPrototypeCompile_InterfaceDescriptor {
    pub const kJSTarget: Builtin_RegExpPrototypeCompile_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_RegExpPrototypeCompile_InterfaceDescriptor_ParameterIndices = 0;
    pub const kPattern: Builtin_RegExpPrototypeCompile_InterfaceDescriptor_ParameterIndices = 1;
    pub const kFlags: Builtin_RegExpPrototypeCompile_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSNewTarget: Builtin_RegExpPrototypeCompile_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSActualArgumentsCount: Builtin_RegExpPrototypeCompile_InterfaceDescriptor_ParameterIndices = 4;
    pub const kJSDispatchHandle: Builtin_RegExpPrototypeCompile_InterfaceDescriptor_ParameterIndices = 5;
    pub const kContext: Builtin_RegExpPrototypeCompile_InterfaceDescriptor_ParameterIndices = 6;
    pub const kParameterCount: Builtin_RegExpPrototypeCompile_InterfaceDescriptor_ParameterIndices = 7;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ReturnReceiver_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ReturnReceiver_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ReturnReceiver_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ReturnReceiver_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_ReturnReceiver_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_ReturnReceiver_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_ReturnReceiver_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_ReturnReceiver_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_ReturnReceiver_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_ReturnReceiver_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_SetConstructor_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_SetConstructor_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_SetConstructor_InterfaceDescriptor {
    pub const kJSTarget: Builtin_SetConstructor_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_SetConstructor_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_SetConstructor_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_SetConstructor_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_SetConstructor_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_SetConstructor_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_SetIteratorPrototypeNext_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_SetIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_SetIteratorPrototypeNext_InterfaceDescriptor {
    pub const kJSTarget: Builtin_SetIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_SetIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_SetIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_SetIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_SetIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_SetIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_SetIteratorPrototypeNext_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_SetPrototypeAdd_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_SetPrototypeAdd_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_SetPrototypeAdd_InterfaceDescriptor {
    pub const kJSTarget: Builtin_SetPrototypeAdd_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_SetPrototypeAdd_InterfaceDescriptor_ParameterIndices = 0;
    pub const kKey: Builtin_SetPrototypeAdd_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_SetPrototypeAdd_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_SetPrototypeAdd_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_SetPrototypeAdd_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_SetPrototypeAdd_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_SetPrototypeAdd_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_SetPrototypeDelete_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_SetPrototypeDelete_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_SetPrototypeDelete_InterfaceDescriptor {
    pub const kJSTarget: Builtin_SetPrototypeDelete_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_SetPrototypeDelete_InterfaceDescriptor_ParameterIndices = 0;
    pub const kKey: Builtin_SetPrototypeDelete_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_SetPrototypeDelete_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_SetPrototypeDelete_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_SetPrototypeDelete_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_SetPrototypeDelete_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_SetPrototypeDelete_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_SetPrototypeEntries_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_SetPrototypeEntries_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_SetPrototypeEntries_InterfaceDescriptor {
    pub const kJSTarget: Builtin_SetPrototypeEntries_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_SetPrototypeEntries_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_SetPrototypeEntries_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_SetPrototypeEntries_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_SetPrototypeEntries_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_SetPrototypeEntries_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_SetPrototypeEntries_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_SetPrototypeForEach_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_SetPrototypeForEach_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_SetPrototypeForEach_InterfaceDescriptor {
    pub const kJSTarget: Builtin_SetPrototypeForEach_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_SetPrototypeForEach_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_SetPrototypeForEach_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_SetPrototypeForEach_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_SetPrototypeForEach_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_SetPrototypeForEach_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_SetPrototypeGetSize_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_SetPrototypeGetSize_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_SetPrototypeGetSize_InterfaceDescriptor {
    pub const kJSTarget: Builtin_SetPrototypeGetSize_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_SetPrototypeGetSize_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_SetPrototypeGetSize_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_SetPrototypeGetSize_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_SetPrototypeGetSize_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_SetPrototypeGetSize_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_SetPrototypeGetSize_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_SetPrototypeHas_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_SetPrototypeHas_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_SetPrototypeHas_InterfaceDescriptor {
    pub const kJSTarget: Builtin_SetPrototypeHas_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_SetPrototypeHas_InterfaceDescriptor_ParameterIndices = 0;
    pub const kKey: Builtin_SetPrototypeHas_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_SetPrototypeHas_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_SetPrototypeHas_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_SetPrototypeHas_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_SetPrototypeHas_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_SetPrototypeHas_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_SetPrototypeValues_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_SetPrototypeValues_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_SetPrototypeValues_InterfaceDescriptor {
    pub const kJSTarget: Builtin_SetPrototypeValues_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_SetPrototypeValues_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_SetPrototypeValues_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_SetPrototypeValues_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_SetPrototypeValues_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_SetPrototypeValues_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_SetPrototypeValues_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ShadowRealmImportValueFulfilled_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ShadowRealmImportValueFulfilled_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ShadowRealmImportValueFulfilled_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ShadowRealmImportValueFulfilled_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_ShadowRealmImportValueFulfilled_InterfaceDescriptor_ParameterIndices = 0;
    pub const kExports: Builtin_ShadowRealmImportValueFulfilled_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_ShadowRealmImportValueFulfilled_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_ShadowRealmImportValueFulfilled_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_ShadowRealmImportValueFulfilled_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_ShadowRealmImportValueFulfilled_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_ShadowRealmImportValueFulfilled_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ShadowRealmImportValueRejected_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ShadowRealmImportValueRejected_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ShadowRealmImportValueRejected_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ShadowRealmImportValueRejected_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_ShadowRealmImportValueRejected_InterfaceDescriptor_ParameterIndices = 0;
    pub const kException: Builtin_ShadowRealmImportValueRejected_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_ShadowRealmImportValueRejected_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_ShadowRealmImportValueRejected_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_ShadowRealmImportValueRejected_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_ShadowRealmImportValueRejected_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_ShadowRealmImportValueRejected_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor {
    pub const kJSTarget: Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor_ParameterIndices = 0;
    pub const kSpecifier: Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor_ParameterIndices = 1;
    pub const kExportName: Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSNewTarget: Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSActualArgumentsCount: Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor_ParameterIndices = 4;
    pub const kJSDispatchHandle: Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor_ParameterIndices = 5;
    pub const kContext: Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor_ParameterIndices = 6;
    pub const kParameterCount: Builtin_ShadowRealmPrototypeImportValue_InterfaceDescriptor_ParameterIndices = 7;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_StringFromCharCode_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_StringFromCharCode_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_StringFromCharCode_InterfaceDescriptor {
    pub const kJSTarget: Builtin_StringFromCharCode_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_StringFromCharCode_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_StringFromCharCode_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_StringFromCharCode_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_StringFromCharCode_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_StringFromCharCode_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_StringPrototypeMatchAll_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_StringPrototypeMatchAll_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_StringPrototypeMatchAll_InterfaceDescriptor {
    pub const kJSTarget: Builtin_StringPrototypeMatchAll_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_StringPrototypeMatchAll_InterfaceDescriptor_ParameterIndices = 0;
    pub const kRegexp: Builtin_StringPrototypeMatchAll_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_StringPrototypeMatchAll_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_StringPrototypeMatchAll_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_StringPrototypeMatchAll_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_StringPrototypeMatchAll_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_StringPrototypeMatchAll_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_StringPrototypeReplace_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_StringPrototypeReplace_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_StringPrototypeReplace_InterfaceDescriptor {
    pub const kJSTarget: Builtin_StringPrototypeReplace_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_StringPrototypeReplace_InterfaceDescriptor_ParameterIndices = 0;
    pub const kSearch: Builtin_StringPrototypeReplace_InterfaceDescriptor_ParameterIndices = 1;
    pub const kReplace: Builtin_StringPrototypeReplace_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSNewTarget: Builtin_StringPrototypeReplace_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSActualArgumentsCount: Builtin_StringPrototypeReplace_InterfaceDescriptor_ParameterIndices = 4;
    pub const kJSDispatchHandle: Builtin_StringPrototypeReplace_InterfaceDescriptor_ParameterIndices = 5;
    pub const kContext: Builtin_StringPrototypeReplace_InterfaceDescriptor_ParameterIndices = 6;
    pub const kParameterCount: Builtin_StringPrototypeReplace_InterfaceDescriptor_ParameterIndices = 7;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_StringPrototypeSplit_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_StringPrototypeSplit_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_StringPrototypeSplit_InterfaceDescriptor {
    pub const kJSTarget: Builtin_StringPrototypeSplit_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_StringPrototypeSplit_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_StringPrototypeSplit_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_StringPrototypeSplit_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_StringPrototypeSplit_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_StringPrototypeSplit_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_StringPrototypeToLocaleLowerCase_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_StringPrototypeToLocaleLowerCase_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_StringPrototypeToLocaleLowerCase_InterfaceDescriptor {
    pub const kJSTarget: Builtin_StringPrototypeToLocaleLowerCase_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_StringPrototypeToLocaleLowerCase_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_StringPrototypeToLocaleLowerCase_InterfaceDescriptor_ParameterIndices =
        1;
    pub const kJSDispatchHandle: Builtin_StringPrototypeToLocaleLowerCase_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_StringPrototypeToLocaleLowerCase_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_StringPrototypeToLocaleLowerCase_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_StringPrototypeToLowerCaseIntl_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_StringPrototypeToLowerCaseIntl_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_StringPrototypeToLowerCaseIntl_InterfaceDescriptor {
    pub const kJSTarget: Builtin_StringPrototypeToLowerCaseIntl_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_StringPrototypeToLowerCaseIntl_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_StringPrototypeToLowerCaseIntl_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_StringPrototypeToLowerCaseIntl_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_StringPrototypeToLowerCaseIntl_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_StringPrototypeToLowerCaseIntl_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_StringPrototypeToLowerCaseIntl_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_TypedArrayBaseConstructor_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_TypedArrayBaseConstructor_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_TypedArrayBaseConstructor_InterfaceDescriptor {
    pub const kJSTarget: Builtin_TypedArrayBaseConstructor_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_TypedArrayBaseConstructor_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_TypedArrayBaseConstructor_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_TypedArrayBaseConstructor_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_TypedArrayBaseConstructor_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_TypedArrayBaseConstructor_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_TypedArrayBaseConstructor_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_TypedArrayConstructor_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_TypedArrayConstructor_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_TypedArrayConstructor_InterfaceDescriptor {
    pub const kJSTarget: Builtin_TypedArrayConstructor_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_TypedArrayConstructor_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_TypedArrayConstructor_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_TypedArrayConstructor_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_TypedArrayConstructor_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_TypedArrayConstructor_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_TypedArrayPrototypeByteLength_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_TypedArrayPrototypeByteLength_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_TypedArrayPrototypeByteLength_InterfaceDescriptor {
    pub const kJSTarget: Builtin_TypedArrayPrototypeByteLength_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_TypedArrayPrototypeByteLength_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_TypedArrayPrototypeByteLength_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_TypedArrayPrototypeByteLength_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_TypedArrayPrototypeByteLength_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_TypedArrayPrototypeByteLength_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_TypedArrayPrototypeByteLength_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_TypedArrayPrototypeByteOffset_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_TypedArrayPrototypeByteOffset_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_TypedArrayPrototypeByteOffset_InterfaceDescriptor {
    pub const kJSTarget: Builtin_TypedArrayPrototypeByteOffset_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_TypedArrayPrototypeByteOffset_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_TypedArrayPrototypeByteOffset_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_TypedArrayPrototypeByteOffset_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_TypedArrayPrototypeByteOffset_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_TypedArrayPrototypeByteOffset_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_TypedArrayPrototypeByteOffset_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_TypedArrayPrototypeLength_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_TypedArrayPrototypeLength_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_TypedArrayPrototypeLength_InterfaceDescriptor {
    pub const kJSTarget: Builtin_TypedArrayPrototypeLength_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_TypedArrayPrototypeLength_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_TypedArrayPrototypeLength_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_TypedArrayPrototypeLength_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_TypedArrayPrototypeLength_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_TypedArrayPrototypeLength_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_TypedArrayPrototypeLength_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_TypedArrayPrototypeMap_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_TypedArrayPrototypeMap_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_TypedArrayPrototypeMap_InterfaceDescriptor {
    pub const kJSTarget: Builtin_TypedArrayPrototypeMap_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_TypedArrayPrototypeMap_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_TypedArrayPrototypeMap_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_TypedArrayPrototypeMap_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_TypedArrayPrototypeMap_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_TypedArrayPrototypeMap_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_TypedArrayPrototypeToStringTag_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_TypedArrayPrototypeToStringTag_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_TypedArrayPrototypeToStringTag_InterfaceDescriptor {
    pub const kJSTarget: Builtin_TypedArrayPrototypeToStringTag_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_TypedArrayPrototypeToStringTag_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSNewTarget: Builtin_TypedArrayPrototypeToStringTag_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSActualArgumentsCount: Builtin_TypedArrayPrototypeToStringTag_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSDispatchHandle: Builtin_TypedArrayPrototypeToStringTag_InterfaceDescriptor_ParameterIndices = 3;
    pub const kContext: Builtin_TypedArrayPrototypeToStringTag_InterfaceDescriptor_ParameterIndices = 4;
    pub const kParameterCount: Builtin_TypedArrayPrototypeToStringTag_InterfaceDescriptor_ParameterIndices = 5;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_WasmConstructorWrapper_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_WasmConstructorWrapper_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_WasmConstructorWrapper_InterfaceDescriptor {
    pub const kJSTarget: Builtin_WasmConstructorWrapper_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_WasmConstructorWrapper_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_WasmConstructorWrapper_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_WasmConstructorWrapper_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_WasmConstructorWrapper_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_WasmConstructorWrapper_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_WasmMethodWrapper_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_WasmMethodWrapper_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_WasmMethodWrapper_InterfaceDescriptor {
    pub const kJSTarget: Builtin_WasmMethodWrapper_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_WasmMethodWrapper_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_WasmMethodWrapper_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_WasmMethodWrapper_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_WasmMethodWrapper_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_WasmMethodWrapper_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_WeakMapConstructor_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_WeakMapConstructor_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_WeakMapConstructor_InterfaceDescriptor {
    pub const kJSTarget: Builtin_WeakMapConstructor_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_WeakMapConstructor_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_WeakMapConstructor_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_WeakMapConstructor_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_WeakMapConstructor_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_WeakMapConstructor_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_WeakMapPrototypeDelete_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_WeakMapPrototypeDelete_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_WeakMapPrototypeDelete_InterfaceDescriptor {
    pub const kJSTarget: Builtin_WeakMapPrototypeDelete_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_WeakMapPrototypeDelete_InterfaceDescriptor_ParameterIndices = 0;
    pub const kKey: Builtin_WeakMapPrototypeDelete_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_WeakMapPrototypeDelete_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_WeakMapPrototypeDelete_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_WeakMapPrototypeDelete_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_WeakMapPrototypeDelete_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_WeakMapPrototypeDelete_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_WeakMapPrototypeGetOrInsertComputed_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_WeakMapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_WeakMapPrototypeGetOrInsertComputed_InterfaceDescriptor {
    pub const kJSTarget: Builtin_WeakMapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_WeakMapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices = 0;
    pub const kKey: Builtin_WeakMapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices = 1;
    pub const kCallbackfn: Builtin_WeakMapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSNewTarget: Builtin_WeakMapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSActualArgumentsCount:
        Builtin_WeakMapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices = 4;
    pub const kJSDispatchHandle: Builtin_WeakMapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices = 5;
    pub const kContext: Builtin_WeakMapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices = 6;
    pub const kParameterCount: Builtin_WeakMapPrototypeGetOrInsertComputed_InterfaceDescriptor_ParameterIndices = 7;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_WeakMapPrototypeGetOrInsert_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_WeakMapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_WeakMapPrototypeGetOrInsert_InterfaceDescriptor {
    pub const kJSTarget: Builtin_WeakMapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_WeakMapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices = 0;
    pub const kKey: Builtin_WeakMapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices = 1;
    pub const kValue: Builtin_WeakMapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSNewTarget: Builtin_WeakMapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSActualArgumentsCount: Builtin_WeakMapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices = 4;
    pub const kJSDispatchHandle: Builtin_WeakMapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices = 5;
    pub const kContext: Builtin_WeakMapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices = 6;
    pub const kParameterCount: Builtin_WeakMapPrototypeGetOrInsert_InterfaceDescriptor_ParameterIndices = 7;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_WeakMapPrototypeGet_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_WeakMapPrototypeGet_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_WeakMapPrototypeGet_InterfaceDescriptor {
    pub const kJSTarget: Builtin_WeakMapPrototypeGet_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_WeakMapPrototypeGet_InterfaceDescriptor_ParameterIndices = 0;
    pub const kKey: Builtin_WeakMapPrototypeGet_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_WeakMapPrototypeGet_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_WeakMapPrototypeGet_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_WeakMapPrototypeGet_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_WeakMapPrototypeGet_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_WeakMapPrototypeGet_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_WeakMapPrototypeHas_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_WeakMapPrototypeHas_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_WeakMapPrototypeHas_InterfaceDescriptor {
    pub const kJSTarget: Builtin_WeakMapPrototypeHas_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_WeakMapPrototypeHas_InterfaceDescriptor_ParameterIndices = 0;
    pub const kKey: Builtin_WeakMapPrototypeHas_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_WeakMapPrototypeHas_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_WeakMapPrototypeHas_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_WeakMapPrototypeHas_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_WeakMapPrototypeHas_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_WeakMapPrototypeHas_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_WeakMapPrototypeSet_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_WeakMapPrototypeSet_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_WeakMapPrototypeSet_InterfaceDescriptor {
    pub const kJSTarget: Builtin_WeakMapPrototypeSet_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_WeakMapPrototypeSet_InterfaceDescriptor_ParameterIndices = 0;
    pub const kKey: Builtin_WeakMapPrototypeSet_InterfaceDescriptor_ParameterIndices = 1;
    pub const kValue: Builtin_WeakMapPrototypeSet_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSNewTarget: Builtin_WeakMapPrototypeSet_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSActualArgumentsCount: Builtin_WeakMapPrototypeSet_InterfaceDescriptor_ParameterIndices = 4;
    pub const kJSDispatchHandle: Builtin_WeakMapPrototypeSet_InterfaceDescriptor_ParameterIndices = 5;
    pub const kContext: Builtin_WeakMapPrototypeSet_InterfaceDescriptor_ParameterIndices = 6;
    pub const kParameterCount: Builtin_WeakMapPrototypeSet_InterfaceDescriptor_ParameterIndices = 7;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_WeakSetConstructor_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_WeakSetConstructor_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_WeakSetConstructor_InterfaceDescriptor {
    pub const kJSTarget: Builtin_WeakSetConstructor_InterfaceDescriptor_ParameterIndices = kJSCallClosureParameterIndex;
    pub const kJSNewTarget: Builtin_WeakSetConstructor_InterfaceDescriptor_ParameterIndices = 0;
    pub const kJSActualArgumentsCount: Builtin_WeakSetConstructor_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSDispatchHandle: Builtin_WeakSetConstructor_InterfaceDescriptor_ParameterIndices = 2;
    pub const kContext: Builtin_WeakSetConstructor_InterfaceDescriptor_ParameterIndices = 3;
    pub const kParameterCount: Builtin_WeakSetConstructor_InterfaceDescriptor_ParameterIndices = 4;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_WeakSetPrototypeAdd_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_WeakSetPrototypeAdd_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_WeakSetPrototypeAdd_InterfaceDescriptor {
    pub const kJSTarget: Builtin_WeakSetPrototypeAdd_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_WeakSetPrototypeAdd_InterfaceDescriptor_ParameterIndices = 0;
    pub const kValue: Builtin_WeakSetPrototypeAdd_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_WeakSetPrototypeAdd_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_WeakSetPrototypeAdd_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_WeakSetPrototypeAdd_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_WeakSetPrototypeAdd_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_WeakSetPrototypeAdd_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_WeakSetPrototypeDelete_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_WeakSetPrototypeDelete_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_WeakSetPrototypeDelete_InterfaceDescriptor {
    pub const kJSTarget: Builtin_WeakSetPrototypeDelete_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_WeakSetPrototypeDelete_InterfaceDescriptor_ParameterIndices = 0;
    pub const kValue: Builtin_WeakSetPrototypeDelete_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_WeakSetPrototypeDelete_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_WeakSetPrototypeDelete_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_WeakSetPrototypeDelete_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_WeakSetPrototypeDelete_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_WeakSetPrototypeDelete_InterfaceDescriptor_ParameterIndices = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Builtin_WeakSetPrototypeHas_InterfaceDescriptor {
    pub _empty: u8,
}

pub type Builtin_WeakSetPrototypeHas_InterfaceDescriptor_ParameterIndices = i32;
impl Builtin_WeakSetPrototypeHas_InterfaceDescriptor {
    pub const kJSTarget: Builtin_WeakSetPrototypeHas_InterfaceDescriptor_ParameterIndices =
        kJSCallClosureParameterIndex;
    pub const kReceiver: Builtin_WeakSetPrototypeHas_InterfaceDescriptor_ParameterIndices = 0;
    pub const kKey: Builtin_WeakSetPrototypeHas_InterfaceDescriptor_ParameterIndices = 1;
    pub const kJSNewTarget: Builtin_WeakSetPrototypeHas_InterfaceDescriptor_ParameterIndices = 2;
    pub const kJSActualArgumentsCount: Builtin_WeakSetPrototypeHas_InterfaceDescriptor_ParameterIndices = 3;
    pub const kJSDispatchHandle: Builtin_WeakSetPrototypeHas_InterfaceDescriptor_ParameterIndices = 4;
    pub const kContext: Builtin_WeakSetPrototypeHas_InterfaceDescriptor_ParameterIndices = 5;
    pub const kParameterCount: Builtin_WeakSetPrototypeHas_InterfaceDescriptor_ParameterIndices = 6;
}
