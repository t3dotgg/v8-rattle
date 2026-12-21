// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/interpreter/interpreter-intrinsics.cc, src/interpreter/interpreter-intrinsics.h

use crate::src::base::logging::unreachable;
use crate::src::common::globals::MAX_UINT8;
use crate::src::runtime::runtime::FunctionId;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IntrinsicsHelper {
    pub _empty: u8,
}
const _: () = assert!(IntrinsicId::IdCount as u32 <= MAX_UINT8 as u32);

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IntrinsicId {
    AsyncFunctionAwait,
    AsyncFunctionEnter,
    AsyncFunctionReject,
    AsyncFunctionResolve,
    AsyncGeneratorAwait,
    AsyncGeneratorReject,
    AsyncGeneratorResolve,
    AsyncGeneratorYieldWithAwait,
    CreateJSGeneratorObject,
    GeneratorGetResumeMode,
    GeneratorClose,
    GetImportMetaObject,
    CopyDataProperties,
    CopyDataPropertiesWithExcludedPropertiesOnStack,
    CreateIterResultObject,
    GeneratorYieldResult,
    CreateAsyncFromSyncIterator,
    IdCount,
}

impl IntrinsicId {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::AsyncFunctionAwait as i32 || number > Self::IdCount as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl IntrinsicsHelper {
    pub unsafe fn is_supported(function_id: FunctionId) -> bool {
        match function_id {
            FunctionId::InlineAsyncFunctionAwait
            | FunctionId::InlineAsyncFunctionEnter
            | FunctionId::InlineAsyncFunctionReject
            | FunctionId::InlineAsyncFunctionResolve
            | FunctionId::InlineAsyncGeneratorAwait
            | FunctionId::InlineAsyncGeneratorReject
            | FunctionId::InlineAsyncGeneratorResolve
            | FunctionId::InlineAsyncGeneratorYieldWithAwait
            | FunctionId::InlineCreateJSGeneratorObject
            | FunctionId::InlineGeneratorGetResumeMode
            | FunctionId::InlineGeneratorClose
            | FunctionId::InlineGetImportMetaObject
            | FunctionId::InlineCopyDataProperties
            | FunctionId::InlineCopyDataPropertiesWithExcludedPropertiesOnStack
            | FunctionId::InlineCreateIterResultObject
            | FunctionId::InlineGeneratorYieldResult
            | FunctionId::InlineCreateAsyncFromSyncIterator => true,
            _ => false,
        }
    }

    pub unsafe fn from_runtime_id(function_id: FunctionId) -> IntrinsicId {
        match function_id {
            FunctionId::InlineAsyncFunctionAwait => IntrinsicId::AsyncFunctionAwait,
            FunctionId::InlineAsyncFunctionEnter => IntrinsicId::AsyncFunctionEnter,
            FunctionId::InlineAsyncFunctionReject => IntrinsicId::AsyncFunctionReject,
            FunctionId::InlineAsyncFunctionResolve => IntrinsicId::AsyncFunctionResolve,
            FunctionId::InlineAsyncGeneratorAwait => IntrinsicId::AsyncGeneratorAwait,
            FunctionId::InlineAsyncGeneratorReject => IntrinsicId::AsyncGeneratorReject,
            FunctionId::InlineAsyncGeneratorResolve => IntrinsicId::AsyncGeneratorResolve,
            FunctionId::InlineAsyncGeneratorYieldWithAwait => IntrinsicId::AsyncGeneratorYieldWithAwait,
            FunctionId::InlineCreateJSGeneratorObject => IntrinsicId::CreateJSGeneratorObject,
            FunctionId::InlineGeneratorGetResumeMode => IntrinsicId::GeneratorGetResumeMode,
            FunctionId::InlineGeneratorClose => IntrinsicId::GeneratorClose,
            FunctionId::InlineGetImportMetaObject => IntrinsicId::GetImportMetaObject,
            FunctionId::InlineCopyDataProperties => IntrinsicId::CopyDataProperties,
            FunctionId::InlineCopyDataPropertiesWithExcludedPropertiesOnStack => {
                IntrinsicId::CopyDataPropertiesWithExcludedPropertiesOnStack
            }
            FunctionId::InlineCreateIterResultObject => IntrinsicId::CreateIterResultObject,
            FunctionId::InlineGeneratorYieldResult => IntrinsicId::GeneratorYieldResult,
            FunctionId::InlineCreateAsyncFromSyncIterator => IntrinsicId::CreateAsyncFromSyncIterator,
            _ => unreachable!(),
        }
    }

    pub unsafe fn to_runtime_id(intrinsic_id: IntrinsicId) -> FunctionId {
        match intrinsic_id {
            IntrinsicId::AsyncFunctionAwait => FunctionId::InlineAsyncFunctionAwait,
            IntrinsicId::AsyncFunctionEnter => FunctionId::InlineAsyncFunctionEnter,
            IntrinsicId::AsyncFunctionReject => FunctionId::InlineAsyncFunctionReject,
            IntrinsicId::AsyncFunctionResolve => FunctionId::InlineAsyncFunctionResolve,
            IntrinsicId::AsyncGeneratorAwait => FunctionId::InlineAsyncGeneratorAwait,
            IntrinsicId::AsyncGeneratorReject => FunctionId::InlineAsyncGeneratorReject,
            IntrinsicId::AsyncGeneratorResolve => FunctionId::InlineAsyncGeneratorResolve,
            IntrinsicId::AsyncGeneratorYieldWithAwait => FunctionId::InlineAsyncGeneratorYieldWithAwait,
            IntrinsicId::CreateJSGeneratorObject => FunctionId::InlineCreateJSGeneratorObject,
            IntrinsicId::GeneratorGetResumeMode => FunctionId::InlineGeneratorGetResumeMode,
            IntrinsicId::GeneratorClose => FunctionId::InlineGeneratorClose,
            IntrinsicId::GetImportMetaObject => FunctionId::InlineGetImportMetaObject,
            IntrinsicId::CopyDataProperties => FunctionId::InlineCopyDataProperties,
            IntrinsicId::CopyDataPropertiesWithExcludedPropertiesOnStack => {
                FunctionId::InlineCopyDataPropertiesWithExcludedPropertiesOnStack
            }
            IntrinsicId::CreateIterResultObject => FunctionId::InlineCreateIterResultObject,
            IntrinsicId::GeneratorYieldResult => FunctionId::InlineGeneratorYieldResult,
            IntrinsicId::CreateAsyncFromSyncIterator => FunctionId::InlineCreateAsyncFromSyncIterator,
            _ => unreachable!(),
        }
    }
}
