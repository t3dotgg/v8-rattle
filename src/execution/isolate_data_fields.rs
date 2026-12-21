// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/isolate-data-fields.h

use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// In SYSTEM_POINTER_SIZE.
pub const FAST_C_CALL_ALIGNMENT_PADDING_COUNT: i32 = 5;

pub const NUM_ISOLATE_FIELD_IDS: u8 = 88;

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum IsolateFieldId {
    CageBase,
    StackGuard,
    IsMarkingFlag,
    IsMarkingFlagPadding,
    IsSharedSpaceIsolateFlag,
    UsesSharedHeapFlag,
    ExecutionMode,
    StackIsIterable,
    ErrorMessageParam,
    HasLazyClosures,
    TablesAlignmentPadding,
    RegExpStaticResultOffsetsVector,
    BuiltinTier0EntryTable,
    BuiltinsTier0Table,
    NewAllocationInfo,
    OldAllocationInfo,
    LastYoungAllocation,
    KkFastCCallAlignmentPaddingOffset,
    FastCCallCallerPC,
    FastCCallCallerFP,
    FastApiCallTarget,
    LongTaskStatsCounter,
    ThreadLocalTop,
    HandleScopeData,
    HandleScopeImplementer,
    EmbedderData,
    ExternalPointerTable,
    SharedExternalPointerTable,
    CppHeapPointerTable,
    TrustedCageBase,
    TrustedPointerTable,
    SharedTrustedPointerTable,
    TrustedPointerPublishingScope,
    JSDispatchTable,
    ApiCallbackThunkArgument,
    RegexpExecVectorArgument,
    ContinuationPreservedEmbedderData,
    CurrentMicrotaskQueue,
    CurrentMicrotaskNativeContext,
    AllocationSiteCache,
    RootsTable,
    ExternalReferenceTable,
    BuiltinEntryTable,
    BuiltinTable,
    ActiveStack,
    ActiveSuspender,
    DateCacheStamp,
    IsDateCacheUsed,
    DebugHookOnFunctionCall,
    DefaultLocaleMayRequireSpecialCaseMapping,
    RawArgumentsPadding,
    RawArguments,
    StressDeoptCount,
    CpuFeatures,
    IsolateAddress,
    Context,
    LastEnteredContext,
    Exception,
    PendingMessage,
    TopmostScriptHavingContext,
    CEntryFP,
    Handler,
    CFunction,
    PendingHandlerContext,
    PendingHandlerEntrypoint,
    PendingHandlerConstantPool,
    PendingHandlerFP,
    PendingHandlerSP,
    NumFramesAbovePendingHandler,
    IsOnCentralStackFlag,
    CentralStackSP,
    CentralStackLimit,
    JSEntrySP,
    HandleScopeLevel,
    HandleScopeNext,
    HandleScopeLimit,
    EnteredContextCount,
    EnteredContextCapacity,
    EnteredContextData,
    NewAllocationInfoStart,
    NewAllocationInfoTop,
    NewAllocationInfoLimit,
    OldAllocationInfoStart,
    OldAllocationInfoTop,
    OldAllocationInfoLimit,
    JsLimit,
    RealJsLimit,
    NoHeapWriteInterruptRequest,
}

impl IsolateFieldId {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::NoHeapWriteInterruptRequest as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}
