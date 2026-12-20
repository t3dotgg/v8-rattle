// Copyright 2025 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/execution/isolate-data-fields.h

/// In kSystemPointerSize.
pub const kFastCCallAlignmentPaddingCount: i32 = 5;

pub const kNumIsolateFieldIds: u8 = 87;

pub type IsolateFieldId = u8;
pub mod isolate_field_id {
    ///
    pub const kCageBase: u8 = 0;
    ///
    pub const kStackGuard: u8 = 1;
    ///
    pub const kIsMarkingFlag: u8 = 2;
    ///
    pub const kIsMarkingFlagPadding: u8 = 3;
    ///
    pub const kIsSharedSpaceIsolateFlag: u8 = 4;
    ///
    pub const kUsesSharedHeapFlag: u8 = 5;
    ///
    pub const kExecutionMode: u8 = 6;
    ///
    pub const kStackIsIterable: u8 = 7;
    ///
    pub const kErrorMessageParam: u8 = 8;
    ///
    pub const kHasLazyClosures: u8 = 9;
    ///
    pub const kTablesAlignmentPadding: u8 = 10;
    ///
    pub const kRegExpStaticResultOffsetsVector: u8 = 11;
    ///
    pub const kBuiltinTier0EntryTable: u8 = 12;
    ///
    pub const kBuiltinsTier0Table: u8 = 13;
    ///
    pub const kNewAllocationInfo: u8 = 14;
    ///
    pub const kOldAllocationInfo: u8 = 15;
    ///
    pub const kLastYoungAllocation: u8 = 16;
    ///
    pub const kkFastCCallAlignmentPaddingOffset: u8 = 17;
    ///
    pub const kFastCCallCallerPC: u8 = 18;
    ///
    pub const kFastCCallCallerFP: u8 = 19;
    ///
    pub const kFastApiCallTarget: u8 = 20;
    ///
    pub const kLongTaskStatsCounter: u8 = 21;
    ///
    pub const kThreadLocalTop: u8 = 22;
    ///
    pub const kHandleScopeData: u8 = 23;
    ///
    pub const kHandleScopeImplementer: u8 = 24;
    ///
    pub const kEmbedderData: u8 = 25;
    ///
    pub const kExternalPointerTable: u8 = 26;
    ///
    pub const kSharedExternalPointerTable: u8 = 27;
    ///
    pub const kCppHeapPointerTable: u8 = 28;
    ///
    pub const kTrustedCageBase: u8 = 29;
    ///
    pub const kTrustedPointerTable: u8 = 30;
    ///
    pub const kSharedTrustedPointerTable: u8 = 31;
    ///
    pub const kTrustedPointerPublishingScope: u8 = 32;
    ///
    pub const kJSDispatchTable: u8 = 33;
    ///
    pub const kApiCallbackThunkArgument: u8 = 34;
    ///
    pub const kRegexpExecVectorArgument: u8 = 35;
    ///
    pub const kContinuationPreservedEmbedderData: u8 = 36;
    ///
    pub const kCurrentMicrotaskQueue: u8 = 37;
    ///
    pub const kCurrentMicrotaskNativeContext: u8 = 38;
    ///
    pub const kAllocationSiteCache: u8 = 39;
    ///
    pub const kRootsTable: u8 = 40;
    ///
    pub const kExternalReferenceTable: u8 = 41;
    ///
    pub const kBuiltinEntryTable: u8 = 42;
    ///
    pub const kBuiltinTable: u8 = 43;
    ///
    pub const kActiveStack: u8 = 44;
    ///
    pub const kActiveSuspender: u8 = 45;
    ///
    pub const kDateCacheStamp: u8 = 46;
    ///
    pub const kIsDateCacheUsed: u8 = 47;
    ///
    pub const kDefaultLocaleMayRequireSpecialCaseMapping: u8 = 48;
    ///
    pub const kRawArgumentsPadding: u8 = 49;
    ///
    pub const kRawArguments: u8 = 50;
    ///
    pub const kStressDeoptCount: u8 = 51;
    ///
    pub const kCpuFeatures: u8 = 52;
    ///
    pub const kIsolateAddress: u8 = 53;
    ///
    pub const kContext: u8 = 54;
    ///
    pub const kLastEnteredContext: u8 = 55;
    ///
    pub const kException: u8 = 56;
    ///
    pub const kPendingMessage: u8 = 57;
    ///
    pub const kTopmostScriptHavingContext: u8 = 58;
    ///
    pub const kCEntryFP: u8 = 59;
    ///
    pub const kHandler: u8 = 60;
    ///
    pub const kCFunction: u8 = 61;
    ///
    pub const kPendingHandlerContext: u8 = 62;
    ///
    pub const kPendingHandlerEntrypoint: u8 = 63;
    ///
    pub const kPendingHandlerConstantPool: u8 = 64;
    ///
    pub const kPendingHandlerFP: u8 = 65;
    ///
    pub const kPendingHandlerSP: u8 = 66;
    ///
    pub const kNumFramesAbovePendingHandler: u8 = 67;
    ///
    pub const kIsOnCentralStackFlag: u8 = 68;
    ///
    pub const kCentralStackSP: u8 = 69;
    ///
    pub const kCentralStackLimit: u8 = 70;
    ///
    pub const kJSEntrySP: u8 = 71;
    ///
    pub const kHandleScopeLevel: u8 = 72;
    ///
    pub const kHandleScopeNext: u8 = 73;
    ///
    pub const kHandleScopeLimit: u8 = 74;
    ///
    pub const kEnteredContextCount: u8 = 75;
    ///
    pub const kEnteredContextCapacity: u8 = 76;
    ///
    pub const kEnteredContextData: u8 = 77;
    ///
    pub const kNewAllocationInfoStart: u8 = 78;
    ///
    pub const kNewAllocationInfoTop: u8 = 79;
    ///
    pub const kNewAllocationInfoLimit: u8 = 80;
    ///
    pub const kOldAllocationInfoStart: u8 = 81;
    ///
    pub const kOldAllocationInfoTop: u8 = 82;
    ///
    pub const kOldAllocationInfoLimit: u8 = 83;
    ///
    pub const kJsLimit: u8 = 84;
    ///
    pub const kRealJsLimit: u8 = 85;
    ///
    pub const kNoHeapWriteInterruptRequest: u8 = 86;
}
