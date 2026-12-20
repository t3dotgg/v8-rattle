// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/interpreter-intrinsics.cc, src/interpreter/interpreter-intrinsics.h

use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::kMaxUInt8;
use crate::src::runtime::runtime::{Runtime, Runtime_FunctionId};

impl IntrinsicsHelper {
    pub unsafe fn IsSupported(function_id: Runtime_FunctionId) -> bool {
        match function_id {
            Runtime::kInlineAsyncFunctionAwait
            | Runtime::kInlineAsyncFunctionEnter
            | Runtime::kInlineAsyncFunctionReject
            | Runtime::kInlineAsyncFunctionResolve
            | Runtime::kInlineAsyncGeneratorAwait
            | Runtime::kInlineAsyncGeneratorReject
            | Runtime::kInlineAsyncGeneratorResolve
            | Runtime::kInlineAsyncGeneratorYieldWithAwait
            | Runtime::kInlineCreateJSGeneratorObject
            | Runtime::kInlineGeneratorGetResumeMode
            | Runtime::kInlineGeneratorClose
            | Runtime::kInlineGetImportMetaObject
            | Runtime::kInlineCopyDataProperties
            | Runtime::kInlineCopyDataPropertiesWithExcludedPropertiesOnStack
            | Runtime::kInlineCreateIterResultObject
            | Runtime::kInlineGeneratorYieldResult
            | Runtime::kInlineCreateAsyncFromSyncIterator => true,
            _ => false,
        }
    }

    pub unsafe fn FromRuntimeId(function_id: Runtime_FunctionId) -> IntrinsicsHelper_IntrinsicId {
        match function_id {
            Runtime::kInlineAsyncFunctionAwait => intrinsics_helper_intrinsic_id::kAsyncFunctionAwait,
            Runtime::kInlineAsyncFunctionEnter => intrinsics_helper_intrinsic_id::kAsyncFunctionEnter,
            Runtime::kInlineAsyncFunctionReject => intrinsics_helper_intrinsic_id::kAsyncFunctionReject,
            Runtime::kInlineAsyncFunctionResolve => intrinsics_helper_intrinsic_id::kAsyncFunctionResolve,
            Runtime::kInlineAsyncGeneratorAwait => intrinsics_helper_intrinsic_id::kAsyncGeneratorAwait,
            Runtime::kInlineAsyncGeneratorReject => intrinsics_helper_intrinsic_id::kAsyncGeneratorReject,
            Runtime::kInlineAsyncGeneratorResolve => intrinsics_helper_intrinsic_id::kAsyncGeneratorResolve,
            Runtime::kInlineAsyncGeneratorYieldWithAwait => {
                intrinsics_helper_intrinsic_id::kAsyncGeneratorYieldWithAwait
            }
            Runtime::kInlineCreateJSGeneratorObject => intrinsics_helper_intrinsic_id::kCreateJSGeneratorObject,
            Runtime::kInlineGeneratorGetResumeMode => intrinsics_helper_intrinsic_id::kGeneratorGetResumeMode,
            Runtime::kInlineGeneratorClose => intrinsics_helper_intrinsic_id::kGeneratorClose,
            Runtime::kInlineGetImportMetaObject => intrinsics_helper_intrinsic_id::kGetImportMetaObject,
            Runtime::kInlineCopyDataProperties => intrinsics_helper_intrinsic_id::kCopyDataProperties,
            Runtime::kInlineCopyDataPropertiesWithExcludedPropertiesOnStack => {
                intrinsics_helper_intrinsic_id::kCopyDataPropertiesWithExcludedPropertiesOnStack
            }
            Runtime::kInlineCreateIterResultObject => intrinsics_helper_intrinsic_id::kCreateIterResultObject,
            Runtime::kInlineGeneratorYieldResult => intrinsics_helper_intrinsic_id::kGeneratorYieldResult,
            Runtime::kInlineCreateAsyncFromSyncIterator => intrinsics_helper_intrinsic_id::kCreateAsyncFromSyncIterator,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }

    pub unsafe fn ToRuntimeId(intrinsic_id: IntrinsicsHelper_IntrinsicId) -> Runtime_FunctionId {
        match intrinsic_id {
            intrinsics_helper_intrinsic_id::kAsyncFunctionAwait => Runtime::kInlineAsyncFunctionAwait,
            intrinsics_helper_intrinsic_id::kAsyncFunctionEnter => Runtime::kInlineAsyncFunctionEnter,
            intrinsics_helper_intrinsic_id::kAsyncFunctionReject => Runtime::kInlineAsyncFunctionReject,
            intrinsics_helper_intrinsic_id::kAsyncFunctionResolve => Runtime::kInlineAsyncFunctionResolve,
            intrinsics_helper_intrinsic_id::kAsyncGeneratorAwait => Runtime::kInlineAsyncGeneratorAwait,
            intrinsics_helper_intrinsic_id::kAsyncGeneratorReject => Runtime::kInlineAsyncGeneratorReject,
            intrinsics_helper_intrinsic_id::kAsyncGeneratorResolve => Runtime::kInlineAsyncGeneratorResolve,
            intrinsics_helper_intrinsic_id::kAsyncGeneratorYieldWithAwait => {
                Runtime::kInlineAsyncGeneratorYieldWithAwait
            }
            intrinsics_helper_intrinsic_id::kCreateJSGeneratorObject => Runtime::kInlineCreateJSGeneratorObject,
            intrinsics_helper_intrinsic_id::kGeneratorGetResumeMode => Runtime::kInlineGeneratorGetResumeMode,
            intrinsics_helper_intrinsic_id::kGeneratorClose => Runtime::kInlineGeneratorClose,
            intrinsics_helper_intrinsic_id::kGetImportMetaObject => Runtime::kInlineGetImportMetaObject,
            intrinsics_helper_intrinsic_id::kCopyDataProperties => Runtime::kInlineCopyDataProperties,
            intrinsics_helper_intrinsic_id::kCopyDataPropertiesWithExcludedPropertiesOnStack => {
                Runtime::kInlineCopyDataPropertiesWithExcludedPropertiesOnStack
            }
            intrinsics_helper_intrinsic_id::kCreateIterResultObject => Runtime::kInlineCreateIterResultObject,
            intrinsics_helper_intrinsic_id::kGeneratorYieldResult => Runtime::kInlineGeneratorYieldResult,
            intrinsics_helper_intrinsic_id::kCreateAsyncFromSyncIterator => Runtime::kInlineCreateAsyncFromSyncIterator,
            _ => rt::fatal!(V8_Fatal, c"unreachable code"),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrinsicsHelper {
    pub _empty: u8,
}
const _: () = assert!(intrinsics_helper_intrinsic_id::kIdCount as u32 <= kMaxUInt8 as u32);

pub type IntrinsicsHelper_IntrinsicId = i32;
pub mod intrinsics_helper_intrinsic_id {
    pub const kAsyncFunctionAwait: i32 = 0;
    pub const kAsyncFunctionEnter: i32 = 1;
    pub const kAsyncFunctionReject: i32 = 2;
    pub const kAsyncFunctionResolve: i32 = 3;
    pub const kAsyncGeneratorAwait: i32 = 4;
    pub const kAsyncGeneratorReject: i32 = 5;
    pub const kAsyncGeneratorResolve: i32 = 6;
    pub const kAsyncGeneratorYieldWithAwait: i32 = 7;
    pub const kCreateJSGeneratorObject: i32 = 8;
    pub const kGeneratorGetResumeMode: i32 = 9;
    pub const kGeneratorClose: i32 = 10;
    pub const kGetImportMetaObject: i32 = 11;
    pub const kCopyDataProperties: i32 = 12;
    pub const kCopyDataPropertiesWithExcludedPropertiesOnStack: i32 = 13;
    pub const kCreateIterResultObject: i32 = 14;
    pub const kGeneratorYieldResult: i32 = 15;
    pub const kCreateAsyncFromSyncIterator: i32 = 16;
    pub const kIdCount: i32 = 17;
}
