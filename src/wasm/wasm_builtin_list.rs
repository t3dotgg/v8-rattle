// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-builtin-list.h

use crate::builtin_definitions::builtin;
use crate::src::builtins::builtins::Builtin;
use crate::src::copies::lib::array::{array_Builtin_157, array_u8_2011};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuiltinLookup {
    pub _empty: u8,
}

impl BuiltinLookup {
    #[inline]
    pub unsafe fn JumptableIndexForBuiltin(builtin: Builtin) -> i32 {
        let result = *array_u8_2011::op_index(BuiltinLookup_kBuiltinToFarJumpTableIndex.p(), builtin as usize) as i32;
        result
    }

    #[inline]
    pub unsafe fn BuiltinForJumptableIndex(index: i32) -> Builtin {
        let result = *array_Builtin_157::op_index(BuiltinLookup_kFarJumpTableIndexToBuiltin.p(), index as usize);
        result
    }

    #[inline]
    pub unsafe fn BuiltinCount() -> i32 { Self::kBuiltinCount }

    #[inline]
    pub unsafe fn IsWasmBuiltinId(id: Builtin) -> bool {
        match id {
            builtin::ThrowWasmTrapUnreachable => true,
            builtin::ThrowWasmTrapMemOutOfBounds => true,
            builtin::ThrowWasmTrapUnalignedAccess => true,
            builtin::ThrowWasmTrapDivByZero => true,
            builtin::ThrowWasmTrapDivUnrepresentable => true,
            builtin::ThrowWasmTrapRemByZero => true,
            builtin::ThrowWasmTrapFloatUnrepresentable => true,
            builtin::ThrowWasmTrapNullFunc => true,
            builtin::ThrowWasmTrapFuncSigMismatch => true,
            builtin::ThrowWasmTrapDataSegmentOutOfBounds => true,
            builtin::ThrowWasmTrapElementSegmentOutOfBounds => true,
            builtin::ThrowWasmTrapTableOutOfBounds => true,
            builtin::ThrowWasmTrapRethrowNull => true,
            builtin::ThrowWasmTrapNullDereference => true,
            builtin::ThrowWasmTrapIllegalCast => true,
            builtin::ThrowWasmTrapArrayOutOfBounds => true,
            builtin::ThrowWasmTrapArrayTooLarge => true,
            builtin::ThrowWasmTrapResume => true,
            builtin::ThrowWasmTrapSuspend => true,
            builtin::ThrowWasmTrapSwitch => true,
            builtin::ThrowWasmTrapStringOffsetOutOfBounds => true,
            builtin::WasmCompileLazy => true,
            builtin::WasmTriggerTierUp => true,
            builtin::WasmLiftoffFrameSetup => true,
            builtin::WasmDebugBreak => true,
            builtin::WasmTrapHandlerThrowTrap => true,
            builtin::WasmInt32ToHeapNumber => true,
            builtin::WasmInt32ToSharedHeapNumber => true,
            builtin::WasmFloat64ToString => true,
            builtin::WasmStringToDouble => true,
            builtin::WasmIntToString => true,
            builtin::WasmTaggedNonSmiToInt32 => true,
            builtin::WasmFloat32ToNumber => true,
            builtin::WasmFloat64ToNumber => true,
            builtin::WasmTaggedToFloat64 => true,
            builtin::WasmAllocateJSArray => true,
            builtin::WasmI32AtomicWait => true,
            builtin::WasmI64AtomicWait => true,
            builtin::WasmGetOwnProperty => true,
            builtin::WasmRefFunc => true,
            builtin::WasmInternalFunctionCreateExternal => true,
            builtin::WasmMemoryGrow => true,
            builtin::WasmTableInit => true,
            builtin::WasmTableCopy => true,
            builtin::WasmTableFill => true,
            builtin::WasmTableGrow => true,
            builtin::WasmTableGet => true,
            builtin::WasmTableSet => true,
            builtin::WasmTableGetFuncRef => true,
            builtin::WasmTableSetFuncRef => true,
            builtin::WasmFunctionTableGet => true,
            builtin::WasmStackGuard => true,
            builtin::WasmStackGuardLoop => true,
            builtin::WasmGrowableStackGuard => true,
            builtin::WasmStackOverflow => true,
            builtin::WasmAllocateFixedArray => true,
            builtin::WasmThrow => true,
            builtin::WasmRethrow => true,
            builtin::WasmThrowRef => true,
            builtin::WasmRethrowExplicitContext => true,
            builtin::WasmHandleStackOverflow => true,
            builtin::WasmReturnFromSegment => true,
            builtin::WasmTraceEnter => true,
            builtin::WasmTraceExit => true,
            builtin::WasmTraceMemory => true,
            builtin::WasmTraceGlobal => true,
            builtin::BigIntToI32Pair => true,
            builtin::BigIntToI64 => true,
            builtin::CallRefIC => true,
            builtin::CallIndirectIC => true,
            builtin::DoubleToI => true,
            builtin::I32PairToBigInt => true,
            builtin::I64ToBigInt => true,
            builtin::RecordWriteSaveFP => true,
            builtin::RecordWriteIgnoreFP => true,
            builtin::ThrowDataViewTypeError => true,
            builtin::ThrowDataViewDetachedError => true,
            builtin::ThrowDataViewOutOfBounds => true,
            builtin::ThrowIndexOfCalledOnNull => true,
            builtin::ThrowToLowerCaseCalledOnNull => true,
            builtin::WasmStringToLowerCaseIntl => true,
            builtin::WasmAllocateArray_Uninitialized => true,
            builtin::WasmAllocateSharedArray_Uninitialized => true,
            builtin::WasmArrayCopy => true,
            builtin::WasmArrayNewSegment => true,
            builtin::WasmArrayInitSegment => true,
            builtin::WasmAllocateStructWithRtt => true,
            builtin::WasmAllocateDescriptorStruct => true,
            builtin::WasmAllocateSharedStructWithRtt => true,
            builtin::WasmWaitqueueNew => true,
            builtin::WasmManagedObjectWait32 => true,
            builtin::WasmManagedObjectWait64 => true,
            builtin::WasmManagedObjectWaitRef => true,
            builtin::WasmConfigureAllPrototypesOpt => true,
            builtin::WasmOnStackReplace => true,
            builtin::WasmReject => true,
            builtin::WasmStringNewWtf8 => true,
            builtin::WasmStringNewWtf16 => true,
            builtin::WasmStringConst => true,
            builtin::WasmStringMeasureUtf8 => true,
            builtin::WasmStringMeasureWtf8 => true,
            builtin::WasmStringEncodeWtf8 => true,
            builtin::WasmStringEncodeWtf16 => true,
            builtin::WasmStringConcat => true,
            builtin::WasmStringEqual => true,
            builtin::WasmStringIsUSVSequence => true,
            builtin::WasmStringAsWtf16 => true,
            builtin::WasmStringViewWtf16GetCodeUnit => true,
            builtin::WasmStringCodePointAt => true,
            builtin::WasmStringViewWtf16Encode => true,
            builtin::WasmStringViewWtf16Slice => true,
            builtin::WasmStringSliceShared => true,
            builtin::WasmStringNewWtf8Array => true,
            builtin::WasmStringNewWtf16Array => true,
            builtin::WasmStringEncodeWtf8Array => true,
            builtin::WasmStringToUtf8Array => true,
            builtin::WasmStringEncodeWtf16Array => true,
            builtin::WasmStringAsWtf8 => true,
            builtin::WasmStringViewWtf8Advance => true,
            builtin::WasmStringViewWtf8Encode => true,
            builtin::WasmStringViewWtf8Slice => true,
            builtin::WasmStringAsIter => true,
            builtin::WasmStringViewIterNext => true,
            builtin::WasmStringViewIterAdvance => true,
            builtin::WasmStringViewIterRewind => true,
            builtin::WasmStringViewIterSlice => true,
            builtin::WasmStringCompare => true,
            builtin::WasmStringIndexOf => true,
            builtin::WasmStringFromCodePoint => true,
            builtin::WasmStringHash => true,
            builtin::WasmAnyConvertExtern => true,
            builtin::WasmAnyConvertExternShared => true,
            builtin::WasmExternConvertAny => true,
            builtin::WasmStringFromDataSegment => true,
            builtin::WasmStringAdd_NoMapCheck => true,
            builtin::WasmStringAdd_NoMapCheck_Shared => true,
            builtin::DebugPrintWord32 => true,
            builtin::DebugPrintWord64 => true,
            builtin::DebugPrintFloat32 => true,
            builtin::DebugPrintFloat64 => true,
            builtin::DebugPrintObject => true,
            builtin::WasmFastApiCallTypeCheckAndUpdateIC => true,
            builtin::WasmFXResume => true,
            builtin::WasmFXResumeThrow => true,
            builtin::WasmFXResumeThrowRef => true,
            builtin::WasmFXSuspend => true,
            builtin::WasmFXSwitch => true,
            builtin::DeoptimizationEntry_Eager => true,
            builtin::WasmLiftoffDeoptFinish => true,
            builtin::WasmPropagateException => true,
            builtin::WasmLiftoffIsEqRefUnshared => true,
            builtin::WasmLiftoffIsArrayRefUnshared => true,
            builtin::WasmLiftoffIsStructRefUnshared => true,
            builtin::WasmLiftoffCastEqRefUnshared => true,
            builtin::WasmLiftoffCastArrayRefUnshared => true,
            builtin::WasmLiftoffCastStructRefUnshared => true,
            builtin::WasmTypeAssertionFailed => true,
            builtin::WasmAllocateInYoungGeneration => true,
            builtin::WasmAllocateInOldGeneration => true,
            builtin::WasmAllocateInSharedHeap => true,
            builtin::WasmJSStringEqual => true,
            builtin::WasmToJsWrapperInvalidSig => true,
            builtin::WasmTrap => true,
            _ => false,
        }
    }

    pub const kBuiltinCount: i32 = 0
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1
        + 1;
}

pub static BuiltinLookup_kFarJumpTableIndexToBuiltin: rt::Const<array_Builtin_157> =
    rt::Const::new(array_Builtin_157 {
        __elems_: [
            builtin::ThrowWasmTrapUnreachable,
            builtin::ThrowWasmTrapMemOutOfBounds,
            builtin::ThrowWasmTrapUnalignedAccess,
            builtin::ThrowWasmTrapDivByZero,
            builtin::ThrowWasmTrapDivUnrepresentable,
            builtin::ThrowWasmTrapRemByZero,
            builtin::ThrowWasmTrapFloatUnrepresentable,
            builtin::ThrowWasmTrapNullFunc,
            builtin::ThrowWasmTrapFuncSigMismatch,
            builtin::ThrowWasmTrapDataSegmentOutOfBounds,
            builtin::ThrowWasmTrapElementSegmentOutOfBounds,
            builtin::ThrowWasmTrapTableOutOfBounds,
            builtin::ThrowWasmTrapRethrowNull,
            builtin::ThrowWasmTrapNullDereference,
            builtin::ThrowWasmTrapIllegalCast,
            builtin::ThrowWasmTrapArrayOutOfBounds,
            builtin::ThrowWasmTrapArrayTooLarge,
            builtin::ThrowWasmTrapResume,
            builtin::ThrowWasmTrapSuspend,
            builtin::ThrowWasmTrapSwitch,
            builtin::ThrowWasmTrapStringOffsetOutOfBounds,
            builtin::WasmCompileLazy,
            builtin::WasmTriggerTierUp,
            builtin::WasmLiftoffFrameSetup,
            builtin::WasmDebugBreak,
            builtin::WasmTrapHandlerThrowTrap,
            builtin::WasmInt32ToHeapNumber,
            builtin::WasmInt32ToSharedHeapNumber,
            builtin::WasmFloat64ToString,
            builtin::WasmStringToDouble,
            builtin::WasmIntToString,
            builtin::WasmTaggedNonSmiToInt32,
            builtin::WasmFloat32ToNumber,
            builtin::WasmFloat64ToNumber,
            builtin::WasmTaggedToFloat64,
            builtin::WasmAllocateJSArray,
            builtin::WasmI32AtomicWait,
            builtin::WasmI64AtomicWait,
            builtin::WasmGetOwnProperty,
            builtin::WasmRefFunc,
            builtin::WasmInternalFunctionCreateExternal,
            builtin::WasmMemoryGrow,
            builtin::WasmTableInit,
            builtin::WasmTableCopy,
            builtin::WasmTableFill,
            builtin::WasmTableGrow,
            builtin::WasmTableGet,
            builtin::WasmTableSet,
            builtin::WasmTableGetFuncRef,
            builtin::WasmTableSetFuncRef,
            builtin::WasmFunctionTableGet,
            builtin::WasmStackGuard,
            builtin::WasmStackGuardLoop,
            builtin::WasmGrowableStackGuard,
            builtin::WasmStackOverflow,
            builtin::WasmAllocateFixedArray,
            builtin::WasmThrow,
            builtin::WasmRethrow,
            builtin::WasmThrowRef,
            builtin::WasmRethrowExplicitContext,
            builtin::WasmHandleStackOverflow,
            builtin::WasmReturnFromSegment,
            builtin::WasmTraceEnter,
            builtin::WasmTraceExit,
            builtin::WasmTraceMemory,
            builtin::WasmTraceGlobal,
            builtin::BigIntToI32Pair,
            builtin::BigIntToI64,
            builtin::CallRefIC,
            builtin::CallIndirectIC,
            builtin::DoubleToI,
            builtin::I32PairToBigInt,
            builtin::I64ToBigInt,
            builtin::RecordWriteSaveFP,
            builtin::RecordWriteIgnoreFP,
            builtin::ThrowDataViewTypeError,
            builtin::ThrowDataViewDetachedError,
            builtin::ThrowDataViewOutOfBounds,
            builtin::ThrowIndexOfCalledOnNull,
            builtin::ThrowToLowerCaseCalledOnNull,
            builtin::WasmStringToLowerCaseIntl,
            builtin::WasmAllocateArray_Uninitialized,
            builtin::WasmAllocateSharedArray_Uninitialized,
            builtin::WasmArrayCopy,
            builtin::WasmArrayNewSegment,
            builtin::WasmArrayInitSegment,
            builtin::WasmAllocateStructWithRtt,
            builtin::WasmAllocateDescriptorStruct,
            builtin::WasmAllocateSharedStructWithRtt,
            builtin::WasmWaitqueueNew,
            builtin::WasmManagedObjectWait32,
            builtin::WasmManagedObjectWait64,
            builtin::WasmManagedObjectWaitRef,
            builtin::WasmConfigureAllPrototypesOpt,
            builtin::WasmOnStackReplace,
            builtin::WasmReject,
            builtin::WasmStringNewWtf8,
            builtin::WasmStringNewWtf16,
            builtin::WasmStringConst,
            builtin::WasmStringMeasureUtf8,
            builtin::WasmStringMeasureWtf8,
            builtin::WasmStringEncodeWtf8,
            builtin::WasmStringEncodeWtf16,
            builtin::WasmStringConcat,
            builtin::WasmStringEqual,
            builtin::WasmStringIsUSVSequence,
            builtin::WasmStringAsWtf16,
            builtin::WasmStringViewWtf16GetCodeUnit,
            builtin::WasmStringCodePointAt,
            builtin::WasmStringViewWtf16Encode,
            builtin::WasmStringViewWtf16Slice,
            builtin::WasmStringSliceShared,
            builtin::WasmStringNewWtf8Array,
            builtin::WasmStringNewWtf16Array,
            builtin::WasmStringEncodeWtf8Array,
            builtin::WasmStringToUtf8Array,
            builtin::WasmStringEncodeWtf16Array,
            builtin::WasmStringAsWtf8,
            builtin::WasmStringViewWtf8Advance,
            builtin::WasmStringViewWtf8Encode,
            builtin::WasmStringViewWtf8Slice,
            builtin::WasmStringAsIter,
            builtin::WasmStringViewIterNext,
            builtin::WasmStringViewIterAdvance,
            builtin::WasmStringViewIterRewind,
            builtin::WasmStringViewIterSlice,
            builtin::WasmStringCompare,
            builtin::WasmStringIndexOf,
            builtin::WasmStringFromCodePoint,
            builtin::WasmStringHash,
            builtin::WasmAnyConvertExtern,
            builtin::WasmAnyConvertExternShared,
            builtin::WasmExternConvertAny,
            builtin::WasmStringFromDataSegment,
            builtin::WasmStringAdd_NoMapCheck,
            builtin::WasmStringAdd_NoMapCheck_Shared,
            builtin::DebugPrintWord32,
            builtin::DebugPrintWord64,
            builtin::DebugPrintFloat32,
            builtin::DebugPrintFloat64,
            builtin::DebugPrintObject,
            builtin::WasmFastApiCallTypeCheckAndUpdateIC,
            builtin::WasmFXResume,
            builtin::WasmFXResumeThrow,
            builtin::WasmFXResumeThrowRef,
            builtin::WasmFXSuspend,
            builtin::WasmFXSwitch,
            builtin::DeoptimizationEntry_Eager,
            builtin::WasmLiftoffDeoptFinish,
            builtin::WasmPropagateException,
            builtin::WasmLiftoffIsEqRefUnshared,
            builtin::WasmLiftoffIsArrayRefUnshared,
            builtin::WasmLiftoffIsStructRefUnshared,
            builtin::WasmLiftoffCastEqRefUnshared,
            builtin::WasmLiftoffCastArrayRefUnshared,
            builtin::WasmLiftoffCastStructRefUnshared,
            builtin::WasmTypeAssertionFailed,
        ],
    });

pub static BuiltinLookup_kBuiltinToFarJumpTableIndex: rt::Const<array_u8_2011> = rt::Const::new(array_u8_2011 {
    __elems_: [
        147, 0, 0, 73, 74, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 126, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 67, 66, 72, 71, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 142, 143,
        144, 145, 146, 0, 95, 0, 21, 23, 24, 25, 94, 60, 61, 32, 33, 28, 0, 38, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 134, 0, 70, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        136, 137, 138, 139, 140, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 26, 27, 0, 31, 34, 0, 41, 42, 43, 44, 45, 46, 47, 48, 50, 49, 39, 40, 0, 55, 148, 56, 57, 58, 59, 22, 53,
        51, 52, 54, 65, 64, 62, 63, 93, 35, 86, 87, 88, 81, 82, 84, 85, 83, 0, 0, 36, 37, 90, 91, 92, 89, 68, 69, 0, 0,
        149, 1, 2, 3, 4, 5, 6, 8, 7, 9, 10, 11, 12, 13, 14, 15, 16, 20, 156, 17, 18, 19, 96, 112, 97, 113, 133, 106,
        98, 99, 100, 101, 114, 115, 102, 116, 79, 78, 75, 76, 77, 103, 135, 104, 105, 117, 118, 119, 120, 107, 109,
        110, 111, 121, 108, 122, 123, 124, 125, 30, 29, 128, 129, 130, 131, 132, 141, 127, 150, 151, 152, 153, 154,
        155, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 80, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
        0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    ],
});
