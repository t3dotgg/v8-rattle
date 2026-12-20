// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/function-body-decoder-impl.h

use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::kSimd128Size;
use crate::src::copies::lib::__utility::pair::pair_WasmOpcode_u32;
use crate::src::copies::lib::tuple::{tie_WasmOpcode_u32, tuple_WasmOpcode_ref_u32_ref};
use crate::src::wasm::decoder::{Decoder, Decoder_FullValidationTag};
use crate::src::wasm::function_body_decoder_impl::{
    ArrayIndexImmediate, BlockTypeImmediate, BrOnCastImmediate, BranchDepthImmediate, BranchTableImmediate,
    BranchTableIterator_FullValidationTag, CallFunctionImmediate, CallIndirectImmediate, ContIndexImmediate,
    EffectHandlerTableImmediate, EffectHandlerTableIterator_FullValidationTag, FieldImmediate, GlobalIndexImmediate,
    HeapTypeImmediate, ImmF32Immediate, ImmF64Immediate, ImmI32Immediate, ImmI64Immediate, IndexImmediate,
    MemoryAccessImmediate, MemoryAccessImmediate_Kind, MemoryCopyImmediate, MemoryIndexImmediate, MemoryInitImmediate,
    MemoryOrderImmediate, SelectTypeImmediate, SigIndexImmediate, Simd128Immediate, SimdLaneImmediate,
    StringConstImmediate, StructIndexImmediate, TableCopyImmediate, TableIndexImmediate, TableInitImmediate,
    TagIndexImmediate, TryTableIterator_FullValidationTag, WasmDecoder_FullValidationTag,
};
use crate::src::wasm::value_type::{ValueType, kNonNullable, kNullable};
use crate::src::wasm::wasm_features::WasmEnabledFeatures;
use crate::src::wasm::wasm_opcodes::{
    WasmOpcode, WasmOpcodes, kAtomicPrefix, kExprAnyConvertExtern, kExprArrayAtomicAdd, kExprArrayAtomicAnd,
    kExprArrayAtomicCompareExchange, kExprArrayAtomicExchange, kExprArrayAtomicGet, kExprArrayAtomicGetS,
    kExprArrayAtomicGetU, kExprArrayAtomicOr, kExprArrayAtomicSet, kExprArrayAtomicSub, kExprArrayAtomicXor,
    kExprArrayCopy, kExprArrayFill, kExprArrayGet, kExprArrayGetS, kExprArrayGetU, kExprArrayInitData,
    kExprArrayInitElem, kExprArrayLen, kExprArrayNew, kExprArrayNewData, kExprArrayNewDefault, kExprArrayNewElem,
    kExprArrayNewFixed, kExprArraySet, kExprArrayWait, kExprAtomicFence, kExprAtomicNotify, kExprBlock, kExprBr,
    kExprBrIf, kExprBrOnCast, kExprBrOnCastDescEq, kExprBrOnCastDescEqFail, kExprBrOnCastFail, kExprBrOnNonNull,
    kExprBrOnNull, kExprBrTable, kExprCallFunction, kExprCallIndirect, kExprCallRef, kExprCatch, kExprCatchAll,
    kExprContBind, kExprContNew, kExprDataDrop, kExprDelegate, kExprDrop, kExprElemDrop, kExprElse, kExprEnd,
    kExprExternConvertAny, kExprF16x8Abs, kExprF16x8Add, kExprF16x8Ceil, kExprF16x8DemoteF32x4Zero,
    kExprF16x8DemoteF64x2Zero, kExprF16x8Div, kExprF16x8Eq, kExprF16x8ExtractLane, kExprF16x8Floor, kExprF16x8Ge,
    kExprF16x8Gt, kExprF16x8Le, kExprF16x8Lt, kExprF16x8Max, kExprF16x8Min, kExprF16x8Mul, kExprF16x8Ne,
    kExprF16x8NearestInt, kExprF16x8Neg, kExprF16x8Pmax, kExprF16x8Pmin, kExprF16x8Qfma, kExprF16x8Qfms,
    kExprF16x8ReplaceLane, kExprF16x8SConvertI16x8, kExprF16x8Splat, kExprF16x8Sqrt, kExprF16x8Sub, kExprF16x8Trunc,
    kExprF16x8UConvertI16x8, kExprF32Abs, kExprF32Add, kExprF32Ceil, kExprF32Const, kExprF32ConvertF64,
    kExprF32CopySign, kExprF32Div, kExprF32Eq, kExprF32Floor, kExprF32Ge, kExprF32Gt, kExprF32Le, kExprF32LoadMem,
    kExprF32LoadMemF16, kExprF32Lt, kExprF32Max, kExprF32Min, kExprF32Mul, kExprF32Ne, kExprF32NearestInt, kExprF32Neg,
    kExprF32ReinterpretI32, kExprF32SConvertI32, kExprF32SConvertI64, kExprF32Sqrt, kExprF32StoreMem,
    kExprF32StoreMemF16, kExprF32Sub, kExprF32Trunc, kExprF32UConvertI32, kExprF32UConvertI64, kExprF32x4Abs,
    kExprF32x4Add, kExprF32x4Ceil, kExprF32x4DemoteF64x2Zero, kExprF32x4Div, kExprF32x4Eq, kExprF32x4ExtractLane,
    kExprF32x4Floor, kExprF32x4Ge, kExprF32x4Gt, kExprF32x4Le, kExprF32x4Lt, kExprF32x4Max, kExprF32x4Min,
    kExprF32x4Mul, kExprF32x4Ne, kExprF32x4NearestInt, kExprF32x4Neg, kExprF32x4Pmax, kExprF32x4Pmin,
    kExprF32x4PromoteLowF16x8, kExprF32x4Qfma, kExprF32x4Qfms, kExprF32x4RelaxedMax, kExprF32x4RelaxedMin,
    kExprF32x4ReplaceLane, kExprF32x4SConvertI32x4, kExprF32x4Splat, kExprF32x4Sqrt, kExprF32x4Sub, kExprF32x4Trunc,
    kExprF32x4UConvertI32x4, kExprF64Abs, kExprF64Add, kExprF64Ceil, kExprF64Const, kExprF64ConvertF32,
    kExprF64CopySign, kExprF64Div, kExprF64Eq, kExprF64Floor, kExprF64Ge, kExprF64Gt, kExprF64Le, kExprF64LoadMem,
    kExprF64Lt, kExprF64Max, kExprF64Min, kExprF64Mul, kExprF64Ne, kExprF64NearestInt, kExprF64Neg,
    kExprF64ReinterpretI64, kExprF64SConvertI32, kExprF64SConvertI64, kExprF64Sqrt, kExprF64StoreMem, kExprF64Sub,
    kExprF64Trunc, kExprF64UConvertI32, kExprF64UConvertI64, kExprF64x2Abs, kExprF64x2Add, kExprF64x2Ceil,
    kExprF64x2ConvertLowI32x4S, kExprF64x2ConvertLowI32x4U, kExprF64x2Div, kExprF64x2Eq, kExprF64x2ExtractLane,
    kExprF64x2Floor, kExprF64x2Ge, kExprF64x2Gt, kExprF64x2Le, kExprF64x2Lt, kExprF64x2Max, kExprF64x2Min,
    kExprF64x2Mul, kExprF64x2Ne, kExprF64x2NearestInt, kExprF64x2Neg, kExprF64x2Pmax, kExprF64x2Pmin,
    kExprF64x2PromoteLowF32x4, kExprF64x2Qfma, kExprF64x2Qfms, kExprF64x2RelaxedMax, kExprF64x2RelaxedMin,
    kExprF64x2ReplaceLane, kExprF64x2Splat, kExprF64x2Sqrt, kExprF64x2Sub, kExprF64x2Trunc, kExprGlobalGet,
    kExprGlobalSet, kExprI16x8Abs, kExprI16x8Add, kExprI16x8AddSatS, kExprI16x8AddSatU, kExprI16x8AllTrue,
    kExprI16x8BitMask, kExprI16x8DotI8x16I7x16S, kExprI16x8Eq, kExprI16x8ExtAddPairwiseI8x16S,
    kExprI16x8ExtAddPairwiseI8x16U, kExprI16x8ExtMulHighI8x16S, kExprI16x8ExtMulHighI8x16U, kExprI16x8ExtMulLowI8x16S,
    kExprI16x8ExtMulLowI8x16U, kExprI16x8ExtractLaneS, kExprI16x8ExtractLaneU, kExprI16x8GeS, kExprI16x8GeU,
    kExprI16x8GtS, kExprI16x8GtU, kExprI16x8LeS, kExprI16x8LeU, kExprI16x8LtS, kExprI16x8LtU, kExprI16x8MaxS,
    kExprI16x8MaxU, kExprI16x8MinS, kExprI16x8MinU, kExprI16x8Mul, kExprI16x8Ne, kExprI16x8Neg, kExprI16x8Q15MulRSatS,
    kExprI16x8RelaxedLaneSelect, kExprI16x8RelaxedQ15MulRS, kExprI16x8ReplaceLane, kExprI16x8RoundingAverageU,
    kExprI16x8SConvertF16x8, kExprI16x8SConvertI32x4, kExprI16x8SConvertI8x16High, kExprI16x8SConvertI8x16Low,
    kExprI16x8Shl, kExprI16x8ShrS, kExprI16x8ShrU, kExprI16x8Splat, kExprI16x8Sub, kExprI16x8SubSatS,
    kExprI16x8SubSatU, kExprI16x8UConvertF16x8, kExprI16x8UConvertI32x4, kExprI16x8UConvertI8x16High,
    kExprI16x8UConvertI8x16Low, kExprI31GetS, kExprI31GetU, kExprI32Add, kExprI32And, kExprI32AtomicAdd,
    kExprI32AtomicAdd16U, kExprI32AtomicAdd8U, kExprI32AtomicAnd, kExprI32AtomicAnd16U, kExprI32AtomicAnd8U,
    kExprI32AtomicCompareExchange, kExprI32AtomicCompareExchange16U, kExprI32AtomicCompareExchange8U,
    kExprI32AtomicExchange, kExprI32AtomicExchange16U, kExprI32AtomicExchange8U, kExprI32AtomicLoad,
    kExprI32AtomicLoad16U, kExprI32AtomicLoad8U, kExprI32AtomicOr, kExprI32AtomicOr16U, kExprI32AtomicOr8U,
    kExprI32AtomicStore, kExprI32AtomicStore16U, kExprI32AtomicStore8U, kExprI32AtomicSub, kExprI32AtomicSub16U,
    kExprI32AtomicSub8U, kExprI32AtomicWait, kExprI32AtomicXor, kExprI32AtomicXor16U, kExprI32AtomicXor8U, kExprI32Clz,
    kExprI32Const, kExprI32ConvertI64, kExprI32Ctz, kExprI32DivS, kExprI32DivU, kExprI32Eq, kExprI32Eqz, kExprI32GeS,
    kExprI32GeU, kExprI32GtS, kExprI32GtU, kExprI32Ior, kExprI32LeS, kExprI32LeU, kExprI32LoadMem, kExprI32LoadMem16S,
    kExprI32LoadMem16U, kExprI32LoadMem8S, kExprI32LoadMem8U, kExprI32LtS, kExprI32LtU, kExprI32Mul, kExprI32Ne,
    kExprI32Popcnt, kExprI32ReinterpretF32, kExprI32RemS, kExprI32RemU, kExprI32Rol, kExprI32Ror, kExprI32SConvertF32,
    kExprI32SConvertF64, kExprI32SConvertSatF32, kExprI32SConvertSatF64, kExprI32SExtendI16, kExprI32SExtendI8,
    kExprI32Shl, kExprI32ShrS, kExprI32ShrU, kExprI32StoreMem, kExprI32StoreMem16, kExprI32StoreMem8, kExprI32Sub,
    kExprI32UConvertF32, kExprI32UConvertF64, kExprI32UConvertSatF32, kExprI32UConvertSatF64, kExprI32Xor,
    kExprI32x4Abs, kExprI32x4Add, kExprI32x4AllTrue, kExprI32x4BitMask, kExprI32x4DotI16x8S,
    kExprI32x4DotI8x16I7x16AddS, kExprI32x4Eq, kExprI32x4ExtAddPairwiseI16x8S, kExprI32x4ExtAddPairwiseI16x8U,
    kExprI32x4ExtMulHighI16x8S, kExprI32x4ExtMulHighI16x8U, kExprI32x4ExtMulLowI16x8S, kExprI32x4ExtMulLowI16x8U,
    kExprI32x4ExtractLane, kExprI32x4GeS, kExprI32x4GeU, kExprI32x4GtS, kExprI32x4GtU, kExprI32x4LeS, kExprI32x4LeU,
    kExprI32x4LtS, kExprI32x4LtU, kExprI32x4MaxS, kExprI32x4MaxU, kExprI32x4MinS, kExprI32x4MinU, kExprI32x4Mul,
    kExprI32x4Ne, kExprI32x4Neg, kExprI32x4RelaxedLaneSelect, kExprI32x4RelaxedTruncF32x4S,
    kExprI32x4RelaxedTruncF32x4U, kExprI32x4RelaxedTruncF64x2SZero, kExprI32x4RelaxedTruncF64x2UZero,
    kExprI32x4ReplaceLane, kExprI32x4SConvertF32x4, kExprI32x4SConvertI16x8High, kExprI32x4SConvertI16x8Low,
    kExprI32x4Shl, kExprI32x4ShrS, kExprI32x4ShrU, kExprI32x4Splat, kExprI32x4Sub, kExprI32x4TruncSatF64x2SZero,
    kExprI32x4TruncSatF64x2UZero, kExprI32x4UConvertF32x4, kExprI32x4UConvertI16x8High, kExprI32x4UConvertI16x8Low,
    kExprI64Add, kExprI64Add128, kExprI64And, kExprI64AtomicAdd, kExprI64AtomicAdd16U, kExprI64AtomicAdd32U,
    kExprI64AtomicAdd8U, kExprI64AtomicAnd, kExprI64AtomicAnd16U, kExprI64AtomicAnd32U, kExprI64AtomicAnd8U,
    kExprI64AtomicCompareExchange, kExprI64AtomicCompareExchange16U, kExprI64AtomicCompareExchange32U,
    kExprI64AtomicCompareExchange8U, kExprI64AtomicExchange, kExprI64AtomicExchange16U, kExprI64AtomicExchange32U,
    kExprI64AtomicExchange8U, kExprI64AtomicLoad, kExprI64AtomicLoad16U, kExprI64AtomicLoad32U, kExprI64AtomicLoad8U,
    kExprI64AtomicOr, kExprI64AtomicOr16U, kExprI64AtomicOr32U, kExprI64AtomicOr8U, kExprI64AtomicStore,
    kExprI64AtomicStore16U, kExprI64AtomicStore32U, kExprI64AtomicStore8U, kExprI64AtomicSub, kExprI64AtomicSub16U,
    kExprI64AtomicSub32U, kExprI64AtomicSub8U, kExprI64AtomicWait, kExprI64AtomicXor, kExprI64AtomicXor16U,
    kExprI64AtomicXor32U, kExprI64AtomicXor8U, kExprI64Clz, kExprI64Const, kExprI64Ctz, kExprI64DivS, kExprI64DivU,
    kExprI64Eq, kExprI64Eqz, kExprI64GeS, kExprI64GeU, kExprI64GtS, kExprI64GtU, kExprI64Ior, kExprI64LeS, kExprI64LeU,
    kExprI64LoadMem, kExprI64LoadMem16S, kExprI64LoadMem16U, kExprI64LoadMem32S, kExprI64LoadMem32U, kExprI64LoadMem8S,
    kExprI64LoadMem8U, kExprI64LtS, kExprI64LtU, kExprI64Mul, kExprI64MulWideS, kExprI64MulWideU, kExprI64Ne,
    kExprI64Popcnt, kExprI64ReinterpretF64, kExprI64RemS, kExprI64RemU, kExprI64Rol, kExprI64Ror, kExprI64SConvertF32,
    kExprI64SConvertF64, kExprI64SConvertI32, kExprI64SConvertSatF32, kExprI64SConvertSatF64, kExprI64SExtendI16,
    kExprI64SExtendI32, kExprI64SExtendI8, kExprI64Shl, kExprI64ShrS, kExprI64ShrU, kExprI64StoreMem,
    kExprI64StoreMem16, kExprI64StoreMem32, kExprI64StoreMem8, kExprI64Sub, kExprI64Sub128, kExprI64UConvertF32,
    kExprI64UConvertF64, kExprI64UConvertI32, kExprI64UConvertSatF32, kExprI64UConvertSatF64, kExprI64Xor,
    kExprI64x2Abs, kExprI64x2Add, kExprI64x2AllTrue, kExprI64x2BitMask, kExprI64x2Eq, kExprI64x2ExtMulHighI32x4S,
    kExprI64x2ExtMulHighI32x4U, kExprI64x2ExtMulLowI32x4S, kExprI64x2ExtMulLowI32x4U, kExprI64x2ExtractLane,
    kExprI64x2GeS, kExprI64x2GtS, kExprI64x2LeS, kExprI64x2LtS, kExprI64x2Mul, kExprI64x2Ne, kExprI64x2Neg,
    kExprI64x2RelaxedLaneSelect, kExprI64x2ReplaceLane, kExprI64x2SConvertI32x4High, kExprI64x2SConvertI32x4Low,
    kExprI64x2Shl, kExprI64x2ShrS, kExprI64x2ShrU, kExprI64x2Splat, kExprI64x2Sub, kExprI64x2UConvertI32x4High,
    kExprI64x2UConvertI32x4Low, kExprI8x16Abs, kExprI8x16Add, kExprI8x16AddSatS, kExprI8x16AddSatU, kExprI8x16AllTrue,
    kExprI8x16BitMask, kExprI8x16Eq, kExprI8x16ExtractLaneS, kExprI8x16ExtractLaneU, kExprI8x16GeS, kExprI8x16GeU,
    kExprI8x16GtS, kExprI8x16GtU, kExprI8x16LeS, kExprI8x16LeU, kExprI8x16LtS, kExprI8x16LtU, kExprI8x16MaxS,
    kExprI8x16MaxU, kExprI8x16MinS, kExprI8x16MinU, kExprI8x16Ne, kExprI8x16Neg, kExprI8x16Popcnt,
    kExprI8x16RelaxedLaneSelect, kExprI8x16RelaxedSwizzle, kExprI8x16ReplaceLane, kExprI8x16RoundingAverageU,
    kExprI8x16SConvertI16x8, kExprI8x16Shl, kExprI8x16ShrS, kExprI8x16ShrU, kExprI8x16Shuffle, kExprI8x16Splat,
    kExprI8x16Sub, kExprI8x16SubSatS, kExprI8x16SubSatU, kExprI8x16Swizzle, kExprI8x16UConvertI16x8, kExprIf,
    kExprLocalGet, kExprLocalSet, kExprLocalTee, kExprLoop, kExprMemoryCopy, kExprMemoryFill, kExprMemoryGrow,
    kExprMemoryInit, kExprMemorySize, kExprNop, kExprNopForTestingUnsupportedInLiftoff, kExprPause, kExprPublish,
    kExprRefAsNonNull, kExprRefCast, kExprRefCastDescEq, kExprRefCastDescEqNull, kExprRefCastNop, kExprRefCastNull,
    kExprRefEq, kExprRefFunc, kExprRefGetDesc, kExprRefI31, kExprRefI31Shared, kExprRefIsNull, kExprRefNull,
    kExprRefTest, kExprRefTestNull, kExprResume, kExprResumeThrow, kExprResumeThrowRef, kExprRethrow, kExprReturn,
    kExprReturnCall, kExprReturnCallIndirect, kExprReturnCallRef, kExprS128And, kExprS128AndNot, kExprS128Const,
    kExprS128Load16Lane, kExprS128Load16Splat, kExprS128Load16x4S, kExprS128Load16x4U, kExprS128Load32Lane,
    kExprS128Load32Splat, kExprS128Load32Zero, kExprS128Load32x2S, kExprS128Load32x2U, kExprS128Load64Lane,
    kExprS128Load64Splat, kExprS128Load64Zero, kExprS128Load8Lane, kExprS128Load8Splat, kExprS128Load8x8S,
    kExprS128Load8x8U, kExprS128LoadMem, kExprS128Not, kExprS128Or, kExprS128Select, kExprS128Store16Lane,
    kExprS128Store32Lane, kExprS128Store64Lane, kExprS128Store8Lane, kExprS128StoreMem, kExprS128Xor, kExprSelect,
    kExprSelectWithType, kExprStringAsIter, kExprStringAsWtf16, kExprStringAsWtf8, kExprStringCompare,
    kExprStringConcat, kExprStringConst, kExprStringEncodeLossyUtf8, kExprStringEncodeLossyUtf8Array,
    kExprStringEncodeUtf8, kExprStringEncodeUtf8Array, kExprStringEncodeWtf16, kExprStringEncodeWtf16Array,
    kExprStringEncodeWtf8, kExprStringEncodeWtf8Array, kExprStringEq, kExprStringFromCodePoint, kExprStringHash,
    kExprStringIsUSVSequence, kExprStringMeasureUtf8, kExprStringMeasureWtf16, kExprStringMeasureWtf8,
    kExprStringNewLossyUtf8, kExprStringNewLossyUtf8Array, kExprStringNewUtf8, kExprStringNewUtf8Array,
    kExprStringNewUtf8ArrayTry, kExprStringNewUtf8Try, kExprStringNewWtf16, kExprStringNewWtf16Array,
    kExprStringNewWtf8, kExprStringNewWtf8Array, kExprStringViewIterAdvance, kExprStringViewIterNext,
    kExprStringViewIterRewind, kExprStringViewIterSlice, kExprStringViewWtf16Encode, kExprStringViewWtf16GetCodeunit,
    kExprStringViewWtf16Length, kExprStringViewWtf16Slice, kExprStringViewWtf8Advance,
    kExprStringViewWtf8EncodeLossyUtf8, kExprStringViewWtf8EncodeUtf8, kExprStringViewWtf8EncodeWtf8,
    kExprStringViewWtf8Slice, kExprStructAtomicAdd, kExprStructAtomicAnd, kExprStructAtomicCompareExchange,
    kExprStructAtomicExchange, kExprStructAtomicGet, kExprStructAtomicGetS, kExprStructAtomicGetU, kExprStructAtomicOr,
    kExprStructAtomicSet, kExprStructAtomicSub, kExprStructAtomicXor, kExprStructGet, kExprStructGetS, kExprStructGetU,
    kExprStructNew, kExprStructNewDefault, kExprStructNewDefaultDesc, kExprStructNewDesc, kExprStructSet,
    kExprStructWait, kExprSuspend, kExprSwitch, kExprTableCopy, kExprTableFill, kExprTableGet, kExprTableGrow,
    kExprTableInit, kExprTableSet, kExprTableSize, kExprThrow, kExprThrowRef, kExprTry, kExprTryTable,
    kExprUnreachable, kExprV128AnyTrue, kExprWaitqueueNew, kExprWaitqueueNotify, kGCPrefix, kNumericPrefix,
    kSimdPrefix,
};
use crate::tools::wasm::mjsunit_module_disassembler_impl::MjsunitImmediatesPrinter_FullValidationTag;

impl WasmDecoder_FullValidationTag {
    // Returns the length of the opcode under {pc}.
    #[inline]
    pub unsafe fn OpcodeLength_c262(
        decoder: *mut Self,
        pc: *const u8,
        ios: *mut MjsunitImmediatesPrinter_FullValidationTag,
    ) -> u32 {
        let mut opcode = *pc as WasmOpcode;
        let kAcquireReleaseAtomicEnabled: bool = true;
        match opcode {
            kExprUnreachable
            | kExprNop
            | kExprNopForTestingUnsupportedInLiftoff
            | kExprElse
            | kExprEnd
            | kExprReturn => return 1,
            kExprTry | kExprIf | kExprLoop | kExprBlock => {
                let mut imm = rt::room!(BlockTypeImmediate);
                BlockTypeImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    WasmEnabledFeatures::All(),
                    (*decoder).detected_,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::BlockType(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.length);
            }
            kExprRethrow | kExprBr | kExprBrIf | kExprBrOnNull | kExprBrOnNonNull | kExprDelegate => {
                let mut imm = rt::room!(BranchDepthImmediate);
                BranchDepthImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::BranchDepth(ios, imm);
                return 1u32.wrapping_add(imm.length);
            }
            kExprBrTable => {
                let mut imm = rt::room!(BranchTableImmediate);
                BranchTableImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::BranchTable(ios, &raw mut imm);
                let mut iterator = BranchTableIterator_FullValidationTag::new(decoder as *mut Decoder, &raw const imm);
                while BranchTableIterator_FullValidationTag::has_next(&raw const iterator) {
                    BranchTableIterator_FullValidationTag::next(&raw mut iterator);
                }
                return 1u32.wrapping_add(BranchTableIterator_FullValidationTag::length(&raw const iterator));
            }
            kExprTryTable => {
                let mut block_type_imm = rt::room!(BlockTypeImmediate);
                BlockTypeImmediate::ctor_FullValidationTag(
                    &raw mut block_type_imm,
                    WasmEnabledFeatures::All(),
                    (*decoder).detected_,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::BlockType(ios, &raw mut block_type_imm);
                let mut try_table_imm = rt::room!(BranchTableImmediate);
                BranchTableImmediate::ctor_FullValidationTag(
                    &raw mut try_table_imm,
                    decoder as *mut Decoder,
                    pc.add(1).offset(block_type_imm.length as isize),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::TryTable(ios, &raw mut try_table_imm);
                let mut iterator =
                    TryTableIterator_FullValidationTag::new(decoder as *mut Decoder, &raw const try_table_imm);
                while TryTableIterator_FullValidationTag::has_next(&raw const iterator) {
                    TryTableIterator_FullValidationTag::next(&raw mut iterator);
                }
                return 1u32
                    .wrapping_add(block_type_imm.length)
                    .wrapping_add(TryTableIterator_FullValidationTag::length(&raw const iterator));
            }
            kExprThrow | kExprCatch => {
                let mut imm = rt::room!(TagIndexImmediate);
                TagIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::TagIndex(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.base.length);
            }
            kExprThrowRef => return 1,
            kExprI32SExtendI8 | kExprI32SExtendI16 | kExprI64SExtendI8 | kExprI64SExtendI16 | kExprI64SExtendI32 => {
                return 1;
            }
            kExprContNew => {
                let mut imm = rt::room!(ContIndexImmediate);
                ContIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::TypeIndex(ios, &raw mut imm.base);
                return 1u32.wrapping_add(imm.base.length);
            }
            kExprContBind => {
                let mut src = rt::room!(ContIndexImmediate);
                ContIndexImmediate::ctor_FullValidationTag(
                    &raw mut src,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::TypeIndex(ios, &raw mut src.base);
                let mut dst = rt::room!(ContIndexImmediate);
                ContIndexImmediate::ctor_FullValidationTag(
                    &raw mut dst,
                    decoder as *mut Decoder,
                    pc.add(1).offset(src.base.length as isize),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::TypeIndex(ios, &raw mut dst.base);
                return 1u32.wrapping_add(src.base.length).wrapping_add(dst.base.length);
            }
            kExprSuspend => {
                let mut imm = rt::room!(TagIndexImmediate);
                TagIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::TagIndex(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.base.length);
            }
            kExprResume => {
                let mut src = rt::room!(ContIndexImmediate);
                ContIndexImmediate::ctor_FullValidationTag(
                    &raw mut src,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::TypeIndex(ios, &raw mut src.base);
                let mut handler_table = rt::room!(EffectHandlerTableImmediate);
                EffectHandlerTableImmediate::ctor_FullValidationTag(
                    &raw mut handler_table,
                    decoder as *mut Decoder,
                    pc.add(1).offset(src.base.length as isize),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::EffectHandlerTable(ios, &raw mut handler_table);
                let mut iterator = EffectHandlerTableIterator_FullValidationTag::new(
                    decoder as *mut Decoder,
                    &raw const handler_table,
                );
                while EffectHandlerTableIterator_FullValidationTag::has_next(&raw const iterator) {
                    EffectHandlerTableIterator_FullValidationTag::next(&raw mut iterator);
                }
                return 1u32
                    .wrapping_add(src.base.length)
                    .wrapping_add(EffectHandlerTableIterator_FullValidationTag::length(&raw const iterator));
            }
            kExprResumeThrow => {
                let mut src = rt::room!(ContIndexImmediate);
                ContIndexImmediate::ctor_FullValidationTag(
                    &raw mut src,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::TypeIndex(ios, &raw mut src.base);
                let mut event = rt::room!(TagIndexImmediate);
                TagIndexImmediate::ctor_FullValidationTag(
                    &raw mut event,
                    decoder as *mut Decoder,
                    pc.offset(src.base.length as isize).add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::TagIndex(ios, &raw mut event);
                let mut handler_table = rt::room!(EffectHandlerTableImmediate);
                EffectHandlerTableImmediate::ctor_FullValidationTag(
                    &raw mut handler_table,
                    decoder as *mut Decoder,
                    pc.add(1).offset(src.base.length as isize).offset(event.base.length as isize),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::EffectHandlerTable(ios, &raw mut handler_table);
                let mut iterator = EffectHandlerTableIterator_FullValidationTag::new(
                    decoder as *mut Decoder,
                    &raw const handler_table,
                );
                while EffectHandlerTableIterator_FullValidationTag::has_next(&raw const iterator) {
                    EffectHandlerTableIterator_FullValidationTag::next(&raw mut iterator);
                }
                return 1u32
                    .wrapping_add(src.base.length)
                    .wrapping_add(event.base.length)
                    .wrapping_add(EffectHandlerTableIterator_FullValidationTag::length(&raw const iterator));
            }
            kExprResumeThrowRef => {
                let mut src = rt::room!(ContIndexImmediate);
                ContIndexImmediate::ctor_FullValidationTag(
                    &raw mut src,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::TypeIndex(ios, &raw mut src.base);
                let mut handler_table = rt::room!(EffectHandlerTableImmediate);
                EffectHandlerTableImmediate::ctor_FullValidationTag(
                    &raw mut handler_table,
                    decoder as *mut Decoder,
                    pc.add(1).offset(src.base.length as isize),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::EffectHandlerTable(ios, &raw mut handler_table);
                let mut iterator = EffectHandlerTableIterator_FullValidationTag::new(
                    decoder as *mut Decoder,
                    &raw const handler_table,
                );
                while EffectHandlerTableIterator_FullValidationTag::has_next(&raw const iterator) {
                    EffectHandlerTableIterator_FullValidationTag::next(&raw mut iterator);
                }
                return 1u32
                    .wrapping_add(src.base.length)
                    .wrapping_add(EffectHandlerTableIterator_FullValidationTag::length(&raw const iterator));
            }
            kExprSwitch => {
                let mut src = rt::room!(ContIndexImmediate);
                ContIndexImmediate::ctor_FullValidationTag(
                    &raw mut src,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::TypeIndex(ios, &raw mut src.base);
                let mut tag = rt::room!(TagIndexImmediate);
                TagIndexImmediate::ctor_FullValidationTag(
                    &raw mut tag,
                    decoder as *mut Decoder,
                    pc.offset(src.base.length as isize).add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::TagIndex(ios, &raw mut tag);
                return 1u32.wrapping_add(src.base.length).wrapping_add(tag.base.length);
            }
            kExprCallFunction | kExprReturnCall => {
                let mut imm = rt::room!(CallFunctionImmediate);
                CallFunctionImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::FunctionIndex(ios, &raw mut imm.base);
                return 1u32.wrapping_add(imm.base.length);
            }
            kExprCallIndirect | kExprReturnCallIndirect => {
                let mut imm = rt::room!(CallIndirectImmediate);
                CallIndirectImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::CallIndirect(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.length);
            }
            kExprCallRef | kExprReturnCallRef => {
                let mut imm = rt::room!(SigIndexImmediate);
                SigIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::TypeIndex(ios, &raw mut imm.base);
                return 1u32.wrapping_add(imm.base.length);
            }
            kExprDrop | kExprSelect | kExprCatchAll | kExprRefEq => return 1,
            kExprSelectWithType => {
                let mut imm = rt::room!(SelectTypeImmediate);
                SelectTypeImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    WasmEnabledFeatures::All(),
                    (*decoder).detected_,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::SelectType(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.length);
            }
            kExprLocalGet | kExprLocalSet | kExprLocalTee => {
                let mut imm = rt::room!(IndexImmediate);
                IndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    decoder as *mut Decoder,
                    pc.add(1),
                    c"local index".as_ptr(),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::LocalIndex(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.length);
            }
            kExprGlobalGet | kExprGlobalSet => {
                let mut imm = rt::room!(GlobalIndexImmediate);
                GlobalIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::GlobalIndex(ios, &raw mut imm.base);
                return 1u32.wrapping_add(imm.base.length);
            }
            kExprTableGet | kExprTableSet => {
                let mut imm = rt::room!(TableIndexImmediate);
                TableIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::TableIndex(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.base.length);
            }
            kExprI32Const => {
                let mut imm = rt::room!(ImmI32Immediate);
                ImmI32Immediate::ctor_FullValidationTag(
                    &raw mut imm,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::I32Const(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.length);
            }
            kExprI64Const => {
                let mut imm = rt::room!(ImmI64Immediate);
                ImmI64Immediate::ctor_FullValidationTag(
                    &raw mut imm,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::I64Const(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.length);
            }
            kExprF32Const => {
                let mut imm =
                    ImmF32Immediate::new_FullValidationTag(decoder as *mut Decoder, pc.add(1), Self::validate);
                MjsunitImmediatesPrinter_FullValidationTag::F32Const(ios, &raw mut imm);
                return 5;
            }
            kExprF64Const => {
                let mut imm =
                    ImmF64Immediate::new_FullValidationTag(decoder as *mut Decoder, pc.add(1), Self::validate);
                MjsunitImmediatesPrinter_FullValidationTag::F64Const(ios, &raw mut imm);
                return 9;
            }
            kExprRefNull => {
                let mut imm = rt::room!(HeapTypeImmediate);
                HeapTypeImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    WasmEnabledFeatures::All(),
                    (*decoder).detected_,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::HeapType_HeapTypeImmediate_ref(ios, imm);
                return 1u32.wrapping_add(imm.length);
            }
            kExprRefIsNull | kExprRefAsNonNull => return 1,
            kExprRefFunc => {
                let mut imm = rt::room!(IndexImmediate);
                IndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    decoder as *mut Decoder,
                    pc.add(1),
                    c"function index".as_ptr(),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::FunctionIndex(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.length);
            }
            kExprI32Add
            | kExprI32Sub
            | kExprI32Mul
            | kExprI64Add
            | kExprI64Sub
            | kExprI64Mul
            | kExprI32Eqz
            | kExprI32Eq
            | kExprI32Ne
            | kExprI32LtS
            | kExprI32LtU
            | kExprI32GtS
            | kExprI32GtU
            | kExprI32LeS
            | kExprI32LeU
            | kExprI32GeS
            | kExprI32GeU
            | kExprI64Eqz
            | kExprI64Eq
            | kExprI64Ne
            | kExprI64LtS
            | kExprI64LtU
            | kExprI64GtS
            | kExprI64GtU
            | kExprI64LeS
            | kExprI64LeU
            | kExprI64GeS
            | kExprI64GeU
            | kExprF32Eq
            | kExprF32Ne
            | kExprF32Lt
            | kExprF32Gt
            | kExprF32Le
            | kExprF32Ge
            | kExprF64Eq
            | kExprF64Ne
            | kExprF64Lt
            | kExprF64Gt
            | kExprF64Le
            | kExprF64Ge
            | kExprI32Clz
            | kExprI32Ctz
            | kExprI32Popcnt
            | kExprI32DivS
            | kExprI32DivU
            | kExprI32RemS
            | kExprI32RemU
            | kExprI32And
            | kExprI32Ior
            | kExprI32Xor
            | kExprI32Shl
            | kExprI32ShrS
            | kExprI32ShrU
            | kExprI32Rol
            | kExprI32Ror
            | kExprI64Clz
            | kExprI64Ctz
            | kExprI64Popcnt
            | kExprI64DivS
            | kExprI64DivU
            | kExprI64RemS
            | kExprI64RemU
            | kExprI64And
            | kExprI64Ior
            | kExprI64Xor
            | kExprI64Shl
            | kExprI64ShrS
            | kExprI64ShrU
            | kExprI64Rol
            | kExprI64Ror
            | kExprF32Abs
            | kExprF32Neg
            | kExprF32Ceil
            | kExprF32Floor
            | kExprF32Trunc
            | kExprF32NearestInt
            | kExprF32Sqrt
            | kExprF32Add
            | kExprF32Sub
            | kExprF32Mul
            | kExprF32Div
            | kExprF32Min
            | kExprF32Max
            | kExprF32CopySign
            | kExprF64Abs
            | kExprF64Neg
            | kExprF64Ceil
            | kExprF64Floor
            | kExprF64Trunc
            | kExprF64NearestInt
            | kExprF64Sqrt
            | kExprF64Add
            | kExprF64Sub
            | kExprF64Mul
            | kExprF64Div
            | kExprF64Min
            | kExprF64Max
            | kExprF64CopySign
            | kExprI32ConvertI64
            | kExprI32SConvertF32
            | kExprI32UConvertF32
            | kExprI32SConvertF64
            | kExprI32UConvertF64
            | kExprI64SConvertI32
            | kExprI64UConvertI32
            | kExprI64SConvertF32
            | kExprI64UConvertF32
            | kExprI64SConvertF64
            | kExprI64UConvertF64
            | kExprF32SConvertI32
            | kExprF32UConvertI32
            | kExprF32SConvertI64
            | kExprF32UConvertI64
            | kExprF32ConvertF64
            | kExprF64SConvertI32
            | kExprF64UConvertI32
            | kExprF64SConvertI64
            | kExprF64UConvertI64
            | kExprF64ConvertF32
            | kExprI32ReinterpretF32
            | kExprI64ReinterpretF64
            | kExprF32ReinterpretI32
            | kExprF64ReinterpretI64 => return 1,
            kExprI32LoadMem | kExprI64LoadMem | kExprF32LoadMem | kExprF64LoadMem | kExprI32LoadMem8S
            | kExprI32LoadMem8U | kExprI32LoadMem16S | kExprI32LoadMem16U | kExprI64LoadMem8S | kExprI64LoadMem8U
            | kExprI64LoadMem16S | kExprI64LoadMem16U | kExprI64LoadMem32S | kExprI64LoadMem32U
            | kExprF32LoadMemF16 | kExprI32StoreMem | kExprI64StoreMem | kExprF32StoreMem | kExprF64StoreMem
            | kExprI32StoreMem8 | kExprI32StoreMem16 | kExprI64StoreMem8 | kExprI64StoreMem16 | kExprI64StoreMem32
            | kExprF32StoreMemF16 => {
                let mut imm = rt::room!(MemoryAccessImmediate);
                MemoryAccessImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    decoder as *mut Decoder,
                    pc.add(1),
                    u32::MAX,
                    kAcquireReleaseAtomicEnabled,
                    MemoryAccessImmediate::kNonAtomic,
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::MemoryAccess(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.length);
            }
            kExprMemoryGrow | kExprMemorySize => {
                let mut imm = rt::room!(MemoryIndexImmediate);
                MemoryIndexImmediate::ctor_FullValidationTag(
                    &raw mut imm,
                    decoder as *mut Decoder,
                    pc.add(1),
                    Self::validate,
                );
                MjsunitImmediatesPrinter_FullValidationTag::MemoryIndex(ios, &raw mut imm);
                return 1u32.wrapping_add(imm.base.length);
            }
            kNumericPrefix => {
                let mut length: u32 = 0;
                let mut t_2: pair_WasmOpcode_u32 = Decoder::read_prefixed_opcode_FullValidationTag(
                    decoder as *mut Decoder,
                    pc,
                    c"prefixed opcode".as_ptr(),
                );
                tuple_WasmOpcode_ref_u32_ref::op_assign_WasmOpcode_u32_0(
                    &mut tie_WasmOpcode_u32(&raw mut opcode, &raw mut length),
                    &raw mut t_2,
                );
                match opcode {
                    kExprI32SConvertSatF32
                    | kExprI32UConvertSatF32
                    | kExprI32SConvertSatF64
                    | kExprI32UConvertSatF64
                    | kExprI64SConvertSatF32
                    | kExprI64UConvertSatF32
                    | kExprI64SConvertSatF64
                    | kExprI64UConvertSatF64
                    | kExprI64Add128
                    | kExprI64Sub128
                    | kExprI64MulWideS
                    | kExprI64MulWideU => return length,
                    kExprMemoryInit => {
                        let mut imm = rt::room!(MemoryInitImmediate);
                        MemoryInitImmediate::ctor_FullValidationTag(
                            &raw mut imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::MemoryInit(ios, &raw mut imm);
                        return length.wrapping_add(imm.length);
                    }
                    kExprDataDrop => {
                        let mut imm = rt::room!(IndexImmediate);
                        IndexImmediate::ctor_FullValidationTag(
                            &raw mut imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            c"data segment index".as_ptr(),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::DataSegmentIndex(ios, &raw mut imm);
                        return length.wrapping_add(imm.length);
                    }
                    kExprMemoryCopy => {
                        let mut imm = rt::room!(MemoryCopyImmediate);
                        MemoryCopyImmediate::ctor_FullValidationTag(
                            &raw mut imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::MemoryCopy(ios, &raw mut imm);
                        return length.wrapping_add(imm.length);
                    }
                    kExprMemoryFill => {
                        let mut imm = rt::room!(MemoryIndexImmediate);
                        MemoryIndexImmediate::ctor_FullValidationTag(
                            &raw mut imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::MemoryIndex(ios, &raw mut imm);
                        return length.wrapping_add(imm.base.length);
                    }
                    kExprTableInit => {
                        let mut imm = rt::room!(TableInitImmediate);
                        TableInitImmediate::ctor_FullValidationTag(
                            &raw mut imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::TableInit(ios, &raw mut imm);
                        return length.wrapping_add(imm.length);
                    }
                    kExprElemDrop => {
                        let mut imm = rt::room!(IndexImmediate);
                        IndexImmediate::ctor_FullValidationTag(
                            &raw mut imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            c"element segment index".as_ptr(),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::ElemSegmentIndex(ios, &raw mut imm);
                        return length.wrapping_add(imm.length);
                    }
                    kExprTableCopy => {
                        let mut imm = rt::room!(TableCopyImmediate);
                        TableCopyImmediate::ctor_FullValidationTag(
                            &raw mut imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::TableCopy(ios, &raw mut imm);
                        return length.wrapping_add(imm.length);
                    }
                    kExprTableGrow | kExprTableSize | kExprTableFill => {
                        let mut imm = rt::room!(TableIndexImmediate);
                        TableIndexImmediate::ctor_FullValidationTag(
                            &raw mut imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::TableIndex(ios, &raw mut imm);
                        return length.wrapping_add(imm.base.length);
                    }
                    kExprF32LoadMemF16 | kExprF32StoreMemF16 => {
                        let mut imm = rt::room!(MemoryAccessImmediate);
                        MemoryAccessImmediate::ctor_FullValidationTag(
                            &raw mut imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            u32::MAX,
                            kAcquireReleaseAtomicEnabled,
                            MemoryAccessImmediate::kNonAtomic,
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::MemoryAccess(ios, &raw mut imm);
                        return length.wrapping_add(imm.length);
                    }
                    _ => {
                        Self::DecodeError_const_u8_ptr_const_i8_ptr(decoder, pc, c"invalid numeric opcode".as_ptr());
                        return length;
                    }
                }
            }
            kSimdPrefix => {
                let mut length: u32 = 0;
                let mut t_4: pair_WasmOpcode_u32 = Decoder::read_prefixed_opcode_FullValidationTag(
                    decoder as *mut Decoder,
                    pc,
                    c"prefixed opcode".as_ptr(),
                );
                tuple_WasmOpcode_ref_u32_ref::op_assign_WasmOpcode_u32_0(
                    &mut tie_WasmOpcode_u32(&raw mut opcode, &raw mut length),
                    &raw mut t_4,
                );
                match opcode {
                    kExprI8x16Swizzle
                    | kExprI8x16Splat
                    | kExprI16x8Splat
                    | kExprI32x4Splat
                    | kExprI64x2Splat
                    | kExprF32x4Splat
                    | kExprF64x2Splat
                    | kExprI8x16Eq
                    | kExprI8x16Ne
                    | kExprI8x16LtS
                    | kExprI8x16LtU
                    | kExprI8x16GtS
                    | kExprI8x16GtU
                    | kExprI8x16LeS
                    | kExprI8x16LeU
                    | kExprI8x16GeS
                    | kExprI8x16GeU
                    | kExprI16x8Eq
                    | kExprI16x8Ne
                    | kExprI16x8LtS
                    | kExprI16x8LtU
                    | kExprI16x8GtS
                    | kExprI16x8GtU
                    | kExprI16x8LeS
                    | kExprI16x8LeU
                    | kExprI16x8GeS
                    | kExprI16x8GeU
                    | kExprI32x4Eq
                    | kExprI32x4Ne
                    | kExprI32x4LtS
                    | kExprI32x4LtU
                    | kExprI32x4GtS
                    | kExprI32x4GtU
                    | kExprI32x4LeS
                    | kExprI32x4LeU
                    | kExprI32x4GeS
                    | kExprI32x4GeU
                    | kExprF32x4Eq
                    | kExprF32x4Ne
                    | kExprF32x4Lt
                    | kExprF32x4Gt
                    | kExprF32x4Le
                    | kExprF32x4Ge
                    | kExprF64x2Eq
                    | kExprF64x2Ne
                    | kExprF64x2Lt
                    | kExprF64x2Gt
                    | kExprF64x2Le
                    | kExprF64x2Ge
                    | kExprS128Not
                    | kExprS128And
                    | kExprS128AndNot
                    | kExprS128Or
                    | kExprS128Xor
                    | kExprS128Select
                    | kExprV128AnyTrue
                    | kExprF32x4DemoteF64x2Zero
                    | kExprF64x2PromoteLowF32x4
                    | kExprI8x16Abs
                    | kExprI8x16Neg
                    | kExprI8x16Popcnt
                    | kExprI8x16AllTrue
                    | kExprI8x16BitMask
                    | kExprI8x16SConvertI16x8
                    | kExprI8x16UConvertI16x8
                    | kExprF32x4Ceil
                    | kExprF32x4Floor
                    | kExprF32x4Trunc
                    | kExprF32x4NearestInt
                    | kExprI8x16Shl
                    | kExprI8x16ShrS
                    | kExprI8x16ShrU
                    | kExprI8x16Add
                    | kExprI8x16AddSatS
                    | kExprI8x16AddSatU
                    | kExprI8x16Sub
                    | kExprI8x16SubSatS
                    | kExprI8x16SubSatU
                    | kExprF64x2Ceil
                    | kExprF64x2Floor
                    | kExprI8x16MinS
                    | kExprI8x16MinU
                    | kExprI8x16MaxS
                    | kExprI8x16MaxU
                    | kExprF64x2Trunc
                    | kExprI8x16RoundingAverageU
                    | kExprI16x8ExtAddPairwiseI8x16S
                    | kExprI16x8ExtAddPairwiseI8x16U
                    | kExprI32x4ExtAddPairwiseI16x8S
                    | kExprI32x4ExtAddPairwiseI16x8U
                    | kExprI16x8Abs
                    | kExprI16x8Neg
                    | kExprI16x8Q15MulRSatS
                    | kExprI16x8AllTrue
                    | kExprI16x8BitMask
                    | kExprI16x8SConvertI32x4
                    | kExprI16x8UConvertI32x4
                    | kExprI16x8SConvertI8x16Low
                    | kExprI16x8SConvertI8x16High
                    | kExprI16x8UConvertI8x16Low
                    | kExprI16x8UConvertI8x16High
                    | kExprI16x8Shl
                    | kExprI16x8ShrS
                    | kExprI16x8ShrU
                    | kExprI16x8Add
                    | kExprI16x8AddSatS
                    | kExprI16x8AddSatU
                    | kExprI16x8Sub
                    | kExprI16x8SubSatS
                    | kExprI16x8SubSatU
                    | kExprF64x2NearestInt
                    | kExprI16x8Mul
                    | kExprI16x8MinS
                    | kExprI16x8MinU
                    | kExprI16x8MaxS
                    | kExprI16x8MaxU
                    | kExprI16x8RoundingAverageU
                    | kExprI16x8ExtMulLowI8x16S
                    | kExprI16x8ExtMulHighI8x16S
                    | kExprI16x8ExtMulLowI8x16U
                    | kExprI16x8ExtMulHighI8x16U
                    | kExprI32x4Abs
                    | kExprI32x4Neg
                    | kExprI32x4AllTrue
                    | kExprI32x4BitMask
                    | kExprI32x4SConvertI16x8Low
                    | kExprI32x4SConvertI16x8High
                    | kExprI32x4UConvertI16x8Low
                    | kExprI32x4UConvertI16x8High
                    | kExprI32x4Shl
                    | kExprI32x4ShrS
                    | kExprI32x4ShrU
                    | kExprI32x4Add
                    | kExprI32x4Sub
                    | kExprI32x4Mul
                    | kExprI32x4MinS
                    | kExprI32x4MinU
                    | kExprI32x4MaxS
                    | kExprI32x4MaxU
                    | kExprI32x4DotI16x8S
                    | kExprI32x4ExtMulLowI16x8S
                    | kExprI32x4ExtMulHighI16x8S
                    | kExprI32x4ExtMulLowI16x8U
                    | kExprI32x4ExtMulHighI16x8U
                    | kExprI64x2Abs
                    | kExprI64x2Neg
                    | kExprI64x2AllTrue
                    | kExprI64x2BitMask
                    | kExprI64x2SConvertI32x4Low
                    | kExprI64x2SConvertI32x4High
                    | kExprI64x2UConvertI32x4Low
                    | kExprI64x2UConvertI32x4High
                    | kExprI64x2Shl
                    | kExprI64x2ShrS
                    | kExprI64x2ShrU
                    | kExprI64x2Add
                    | kExprI64x2Sub
                    | kExprI64x2Mul
                    | kExprI64x2Eq
                    | kExprI64x2Ne
                    | kExprI64x2LtS
                    | kExprI64x2GtS
                    | kExprI64x2LeS
                    | kExprI64x2GeS
                    | kExprI64x2ExtMulLowI32x4S
                    | kExprI64x2ExtMulHighI32x4S
                    | kExprI64x2ExtMulLowI32x4U
                    | kExprI64x2ExtMulHighI32x4U
                    | kExprF32x4Abs
                    | kExprF32x4Neg
                    | kExprF32x4Sqrt
                    | kExprF32x4Add
                    | kExprF32x4Sub
                    | kExprF32x4Mul
                    | kExprF32x4Div
                    | kExprF32x4Min
                    | kExprF32x4Max
                    | kExprF32x4Pmin
                    | kExprF32x4Pmax
                    | kExprF64x2Abs
                    | kExprF64x2Neg
                    | kExprF64x2Sqrt
                    | kExprF64x2Add
                    | kExprF64x2Sub
                    | kExprF64x2Mul
                    | kExprF64x2Div
                    | kExprF64x2Min
                    | kExprF64x2Max
                    | kExprF64x2Pmin
                    | kExprF64x2Pmax
                    | kExprI32x4SConvertF32x4
                    | kExprI32x4UConvertF32x4
                    | kExprF32x4SConvertI32x4
                    | kExprF32x4UConvertI32x4
                    | kExprI32x4TruncSatF64x2SZero
                    | kExprI32x4TruncSatF64x2UZero
                    | kExprF64x2ConvertLowI32x4S
                    | kExprF64x2ConvertLowI32x4U
                    | kExprI8x16RelaxedSwizzle
                    | kExprI32x4RelaxedTruncF32x4S
                    | kExprI32x4RelaxedTruncF32x4U
                    | kExprI32x4RelaxedTruncF64x2SZero
                    | kExprI32x4RelaxedTruncF64x2UZero
                    | kExprF32x4Qfma
                    | kExprF32x4Qfms
                    | kExprF64x2Qfma
                    | kExprF64x2Qfms
                    | kExprI8x16RelaxedLaneSelect
                    | kExprI16x8RelaxedLaneSelect
                    | kExprI32x4RelaxedLaneSelect
                    | kExprI64x2RelaxedLaneSelect
                    | kExprF32x4RelaxedMin
                    | kExprF32x4RelaxedMax
                    | kExprF64x2RelaxedMin
                    | kExprF64x2RelaxedMax
                    | kExprI16x8RelaxedQ15MulRS
                    | kExprI16x8DotI8x16I7x16S
                    | kExprI32x4DotI8x16I7x16AddS
                    | kExprF16x8Splat
                    | kExprF16x8Abs
                    | kExprF16x8Neg
                    | kExprF16x8Sqrt
                    | kExprF16x8Ceil
                    | kExprF16x8Floor
                    | kExprF16x8Trunc
                    | kExprF16x8NearestInt
                    | kExprF16x8Eq
                    | kExprF16x8Ne
                    | kExprF16x8Lt
                    | kExprF16x8Gt
                    | kExprF16x8Le
                    | kExprF16x8Ge
                    | kExprF16x8Add
                    | kExprF16x8Sub
                    | kExprF16x8Mul
                    | kExprF16x8Div
                    | kExprF16x8Min
                    | kExprF16x8Max
                    | kExprF16x8Pmin
                    | kExprF16x8Pmax
                    | kExprI16x8SConvertF16x8
                    | kExprI16x8UConvertF16x8
                    | kExprF16x8SConvertI16x8
                    | kExprF16x8UConvertI16x8
                    | kExprF16x8DemoteF32x4Zero
                    | kExprF16x8DemoteF64x2Zero
                    | kExprF32x4PromoteLowF16x8
                    | kExprF16x8Qfma
                    | kExprF16x8Qfms => return length,
                    kExprI8x16ExtractLaneS
                    | kExprI8x16ExtractLaneU
                    | kExprI16x8ExtractLaneS
                    | kExprI16x8ExtractLaneU
                    | kExprI32x4ExtractLane
                    | kExprI64x2ExtractLane
                    | kExprF32x4ExtractLane
                    | kExprF64x2ExtractLane
                    | kExprF16x8ExtractLane
                    | kExprI8x16ReplaceLane
                    | kExprI16x8ReplaceLane
                    | kExprI32x4ReplaceLane
                    | kExprI64x2ReplaceLane
                    | kExprF32x4ReplaceLane
                    | kExprF64x2ReplaceLane
                    | kExprF16x8ReplaceLane => {
                        let mut lane_imm = SimdLaneImmediate::new_FullValidationTag(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::SimdLane(ios, &raw mut lane_imm);
                        return length.wrapping_add(1);
                    }
                    kExprS128LoadMem | kExprS128Load8x8S | kExprS128Load8x8U | kExprS128Load16x4S
                    | kExprS128Load16x4U | kExprS128Load32x2S | kExprS128Load32x2U | kExprS128Load8Splat
                    | kExprS128Load16Splat | kExprS128Load32Splat | kExprS128Load64Splat | kExprS128StoreMem
                    | kExprS128Load32Zero | kExprS128Load64Zero => {
                        let mut imm = rt::room!(MemoryAccessImmediate);
                        MemoryAccessImmediate::ctor_FullValidationTag(
                            &raw mut imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            u32::MAX,
                            kAcquireReleaseAtomicEnabled,
                            MemoryAccessImmediate::kNonAtomic,
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::MemoryAccess(ios, &raw mut imm);
                        return length.wrapping_add(imm.length);
                    }
                    kExprS128Load8Lane | kExprS128Load16Lane | kExprS128Load32Lane | kExprS128Load64Lane
                    | kExprS128Store8Lane | kExprS128Store16Lane | kExprS128Store32Lane | kExprS128Store64Lane => {
                        let mut imm = rt::room!(MemoryAccessImmediate);
                        MemoryAccessImmediate::ctor_FullValidationTag(
                            &raw mut imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            u32::MAX,
                            kAcquireReleaseAtomicEnabled,
                            MemoryAccessImmediate::kNonAtomic,
                            Self::validate,
                        );
                        let mut lane_imm = SimdLaneImmediate::new_FullValidationTag(
                            decoder as *mut Decoder,
                            pc.offset(length as isize).offset(imm.length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::MemoryAccess(ios, &raw mut imm);
                        MjsunitImmediatesPrinter_FullValidationTag::SimdLane(ios, &raw mut lane_imm);
                        // 1 more byte for lane index immediate.
                        return length.wrapping_add(imm.length).wrapping_add(1);
                    }
                    kExprS128Const | kExprI8x16Shuffle => {
                        let mut imm = Simd128Immediate::new_FullValidationTag(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::S128Const(ios, &raw mut imm);
                        return length.wrapping_add(kSimd128Size as u32);
                    }
                    _ => {
                        Self::DecodeError_const_u8_ptr_const_i8_ptr(decoder, pc, c"invalid SIMD opcode".as_ptr());
                        return length;
                    }
                }
            }
            kAtomicPrefix => {
                let mut length: u32 = 0;
                let mut t_6: pair_WasmOpcode_u32 = Decoder::read_prefixed_opcode_FullValidationTag(
                    decoder as *mut Decoder,
                    pc,
                    c"atomic_index".as_ptr(),
                );
                tuple_WasmOpcode_ref_u32_ref::op_assign_WasmOpcode_u32_0(
                    &mut tie_WasmOpcode_u32(&raw mut opcode, &raw mut length),
                    &raw mut t_6,
                );
                match opcode {
                    kExprAtomicNotify
                    | kExprI32AtomicWait
                    | kExprI64AtomicWait
                    | kExprI32AtomicLoad
                    | kExprI64AtomicLoad
                    | kExprI32AtomicLoad8U
                    | kExprI32AtomicLoad16U
                    | kExprI64AtomicLoad8U
                    | kExprI64AtomicLoad16U
                    | kExprI64AtomicLoad32U
                    | kExprI32AtomicStore
                    | kExprI64AtomicStore
                    | kExprI32AtomicStore8U
                    | kExprI32AtomicStore16U
                    | kExprI64AtomicStore8U
                    | kExprI64AtomicStore16U
                    | kExprI64AtomicStore32U
                    | kExprI32AtomicAdd
                    | kExprI64AtomicAdd
                    | kExprI32AtomicAdd8U
                    | kExprI32AtomicAdd16U
                    | kExprI64AtomicAdd8U
                    | kExprI64AtomicAdd16U
                    | kExprI64AtomicAdd32U
                    | kExprI32AtomicSub
                    | kExprI64AtomicSub
                    | kExprI32AtomicSub8U
                    | kExprI32AtomicSub16U
                    | kExprI64AtomicSub8U
                    | kExprI64AtomicSub16U
                    | kExprI64AtomicSub32U
                    | kExprI32AtomicAnd
                    | kExprI64AtomicAnd
                    | kExprI32AtomicAnd8U
                    | kExprI32AtomicAnd16U
                    | kExprI64AtomicAnd8U
                    | kExprI64AtomicAnd16U
                    | kExprI64AtomicAnd32U
                    | kExprI32AtomicOr
                    | kExprI64AtomicOr
                    | kExprI32AtomicOr8U
                    | kExprI32AtomicOr16U
                    | kExprI64AtomicOr8U
                    | kExprI64AtomicOr16U
                    | kExprI64AtomicOr32U
                    | kExprI32AtomicXor
                    | kExprI64AtomicXor
                    | kExprI32AtomicXor8U
                    | kExprI32AtomicXor16U
                    | kExprI64AtomicXor8U
                    | kExprI64AtomicXor16U
                    | kExprI64AtomicXor32U
                    | kExprI32AtomicExchange
                    | kExprI64AtomicExchange
                    | kExprI32AtomicExchange8U
                    | kExprI32AtomicExchange16U
                    | kExprI64AtomicExchange8U
                    | kExprI64AtomicExchange16U
                    | kExprI64AtomicExchange32U
                    | kExprI32AtomicCompareExchange
                    | kExprI64AtomicCompareExchange
                    | kExprI32AtomicCompareExchange8U
                    | kExprI32AtomicCompareExchange16U
                    | kExprI64AtomicCompareExchange8U
                    | kExprI64AtomicCompareExchange16U
                    | kExprI64AtomicCompareExchange32U => {
                        let full_opcode = (((kAtomicPrefix as i32) << 8) | opcode as i32) as WasmOpcode;
                        let kind: MemoryAccessImmediate_Kind = if WasmOpcodes::IsAtomicRmwOpcode(full_opcode) {
                            MemoryAccessImmediate::kAtomicRMW
                        } else {
                            MemoryAccessImmediate::kAtomic
                        };
                        let mut imm = rt::room!(MemoryAccessImmediate);
                        MemoryAccessImmediate::ctor_FullValidationTag(
                            &raw mut imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            u32::MAX,
                            kAcquireReleaseAtomicEnabled,
                            kind,
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::MemoryAccess(ios, &raw mut imm);
                        return length.wrapping_add(imm.length);
                    }
                    kExprAtomicFence => {
                        let mut memory_order = rt::room!(MemoryOrderImmediate);
                        MemoryOrderImmediate::ctor_FullValidationTag(
                            &raw mut memory_order,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::MemoryOrder(ios, &raw const memory_order);
                        return length.wrapping_add(MemoryOrderImmediate::length);
                    }
                    kExprPublish | kExprPause | kExprWaitqueueNew | kExprWaitqueueNotify => return length,
                    kExprStructAtomicGet
                    | kExprStructAtomicGetS
                    | kExprStructAtomicGetU
                    | kExprStructAtomicSet
                    | kExprStructAtomicAdd
                    | kExprStructAtomicSub
                    | kExprStructAtomicAnd
                    | kExprStructAtomicOr
                    | kExprStructAtomicXor
                    | kExprStructAtomicExchange
                    | kExprStructAtomicCompareExchange => {
                        let mut memory_order = rt::room!(MemoryOrderImmediate);
                        MemoryOrderImmediate::ctor_FullValidationTag(
                            &raw mut memory_order,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::MemoryOrder(ios, &raw const memory_order);
                        let mut field = rt::room!(FieldImmediate);
                        FieldImmediate::ctor_FullValidationTag(
                            &raw mut field,
                            decoder as *mut Decoder,
                            pc.offset(length as isize).offset(MemoryOrderImmediate::length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::Field(ios, &raw mut field);
                        return length.wrapping_add(MemoryOrderImmediate::length).wrapping_add(field.length);
                    }
                    kExprStructWait => {
                        let mut field = rt::room!(FieldImmediate);
                        FieldImmediate::ctor_FullValidationTag(
                            &raw mut field,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::Field(ios, &raw mut field);
                        return length.wrapping_add(field.length);
                    }
                    kExprArrayWait => {
                        let mut array = rt::room!(ArrayIndexImmediate);
                        ArrayIndexImmediate::ctor_FullValidationTag(
                            &raw mut array,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::TypeIndex(ios, &raw mut array.base);
                        return length.wrapping_add(array.base.length);
                    }
                    kExprArrayAtomicGet
                    | kExprArrayAtomicGetS
                    | kExprArrayAtomicGetU
                    | kExprArrayAtomicSet
                    | kExprArrayAtomicAdd
                    | kExprArrayAtomicSub
                    | kExprArrayAtomicAnd
                    | kExprArrayAtomicOr
                    | kExprArrayAtomicXor
                    | kExprArrayAtomicExchange
                    | kExprArrayAtomicCompareExchange => {
                        let mut memory_order = rt::room!(MemoryOrderImmediate);
                        MemoryOrderImmediate::ctor_FullValidationTag(
                            &raw mut memory_order,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::MemoryOrder(ios, &raw const memory_order);
                        let mut array = rt::room!(ArrayIndexImmediate);
                        ArrayIndexImmediate::ctor_FullValidationTag(
                            &raw mut array,
                            decoder as *mut Decoder,
                            pc.offset(length as isize).offset(MemoryOrderImmediate::length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::TypeIndex(ios, &raw mut array.base);
                        return length.wrapping_add(MemoryOrderImmediate::length).wrapping_add(array.base.length);
                    }
                    _ => {
                        Self::DecodeError_const_u8_ptr_const_i8_ptr(decoder, pc, c"invalid Atomics opcode".as_ptr());
                        return length;
                    }
                }
            }
            kGCPrefix => {
                let mut length: u32 = 0;
                let mut t_8: pair_WasmOpcode_u32 =
                    Decoder::read_prefixed_opcode_FullValidationTag(decoder as *mut Decoder, pc, c"gc_index".as_ptr());
                tuple_WasmOpcode_ref_u32_ref::op_assign_WasmOpcode_u32_0(
                    &mut tie_WasmOpcode_u32(&raw mut opcode, &raw mut length),
                    &raw mut t_8,
                );
                match opcode {
                    kExprStructNew
                    | kExprStructNewDefault
                    | kExprStructNewDesc
                    | kExprStructNewDefaultDesc
                    | kExprRefGetDesc => {
                        let mut imm = rt::room!(StructIndexImmediate);
                        StructIndexImmediate::ctor_FullValidationTag(
                            &raw mut imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::TypeIndex(ios, &raw mut imm.base);
                        return length.wrapping_add(imm.base.length);
                    }
                    kExprStructGet | kExprStructGetS | kExprStructGetU | kExprStructSet => {
                        let mut imm = rt::room!(FieldImmediate);
                        FieldImmediate::ctor_FullValidationTag(
                            &raw mut imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::Field(ios, &raw mut imm);
                        return length.wrapping_add(imm.length);
                    }
                    kExprArrayNew | kExprArrayNewDefault | kExprArrayGet | kExprArrayGetS | kExprArrayGetU
                    | kExprArraySet => {
                        let mut imm = rt::room!(ArrayIndexImmediate);
                        ArrayIndexImmediate::ctor_FullValidationTag(
                            &raw mut imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::TypeIndex(ios, &raw mut imm.base);
                        return length.wrapping_add(imm.base.length);
                    }
                    kExprArrayNewFixed => {
                        let mut array_imm = rt::room!(ArrayIndexImmediate);
                        ArrayIndexImmediate::ctor_FullValidationTag(
                            &raw mut array_imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        let mut length_imm = rt::room!(IndexImmediate);
                        IndexImmediate::ctor_FullValidationTag(
                            &raw mut length_imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize).offset(array_imm.base.length as isize),
                            c"array length".as_ptr(),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::TypeIndex(ios, &raw mut array_imm.base);
                        MjsunitImmediatesPrinter_FullValidationTag::Length(ios, length_imm);
                        return length.wrapping_add(array_imm.base.length).wrapping_add(length_imm.length);
                    }
                    kExprArrayCopy => {
                        let mut dst_imm = rt::room!(ArrayIndexImmediate);
                        ArrayIndexImmediate::ctor_FullValidationTag(
                            &raw mut dst_imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        let mut src_imm = rt::room!(ArrayIndexImmediate);
                        ArrayIndexImmediate::ctor_FullValidationTag(
                            &raw mut src_imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize).offset(dst_imm.base.length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::ArrayCopy(
                            ios,
                            &raw mut dst_imm.base,
                            &raw mut src_imm.base,
                        );
                        return length.wrapping_add(dst_imm.base.length).wrapping_add(src_imm.base.length);
                    }
                    kExprArrayFill => {
                        let mut imm = rt::room!(ArrayIndexImmediate);
                        ArrayIndexImmediate::ctor_FullValidationTag(
                            &raw mut imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::TypeIndex(ios, &raw mut imm.base);
                        return length.wrapping_add(imm.base.length);
                    }
                    kExprArrayNewData | kExprArrayNewElem | kExprArrayInitData | kExprArrayInitElem => {
                        let mut array_imm = rt::room!(ArrayIndexImmediate);
                        ArrayIndexImmediate::ctor_FullValidationTag(
                            &raw mut array_imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        let mut data_imm = rt::room!(IndexImmediate);
                        IndexImmediate::ctor_FullValidationTag(
                            &raw mut data_imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize).offset(array_imm.base.length as isize),
                            c"segment index".as_ptr(),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::TypeIndex(ios, &raw mut array_imm.base);
                        if opcode as i32 == kExprArrayNewData as i32 || opcode as i32 == kExprArrayInitData as i32 {
                            MjsunitImmediatesPrinter_FullValidationTag::DataSegmentIndex(ios, &raw mut data_imm);
                        } else {
                            MjsunitImmediatesPrinter_FullValidationTag::ElemSegmentIndex(ios, &raw mut data_imm);
                        }
                        return length.wrapping_add(array_imm.base.length).wrapping_add(data_imm.length);
                    }
                    kExprRefCast
                    | kExprRefCastNull
                    | kExprRefCastNop
                    | kExprRefCastDescEq
                    | kExprRefCastDescEqNull
                    | kExprRefTest
                    | kExprRefTestNull => {
                        let mut imm = rt::room!(HeapTypeImmediate);
                        HeapTypeImmediate::ctor_FullValidationTag(
                            &raw mut imm,
                            WasmEnabledFeatures::All(),
                            (*decoder).detected_,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::HeapType_HeapTypeImmediate_ref(ios, imm);
                        return length.wrapping_add(imm.length);
                    }
                    kExprBrOnCast | kExprBrOnCastFail | kExprBrOnCastDescEq | kExprBrOnCastDescEqFail => {
                        let mut flags_imm = BrOnCastImmediate::new_FullValidationTag(
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        let mut branch = rt::room!(BranchDepthImmediate);
                        BranchDepthImmediate::ctor_FullValidationTag(
                            &raw mut branch,
                            decoder as *mut Decoder,
                            pc.offset(length as isize).offset(flags_imm.length as isize),
                            Self::validate,
                        );
                        let mut source_imm = rt::room!(HeapTypeImmediate);
                        HeapTypeImmediate::ctor_FullValidationTag(
                            &raw mut source_imm,
                            WasmEnabledFeatures::All(),
                            (*decoder).detected_,
                            decoder as *mut Decoder,
                            pc.offset(length as isize).offset(flags_imm.length as isize).offset(branch.length as isize),
                            Self::validate,
                        );
                        let mut target_imm = rt::room!(HeapTypeImmediate);
                        HeapTypeImmediate::ctor_FullValidationTag(
                            &raw mut target_imm,
                            WasmEnabledFeatures::All(),
                            (*decoder).detected_,
                            decoder as *mut Decoder,
                            pc.offset(length as isize)
                                .offset(flags_imm.length as isize)
                                .offset(branch.length as isize)
                                .offset(source_imm.length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::BrOnCastFlags(ios, &raw mut flags_imm);
                        MjsunitImmediatesPrinter_FullValidationTag::BranchDepth(ios, branch);
                        MjsunitImmediatesPrinter_FullValidationTag::ValueType(
                            ios,
                            ValueType::RefMaybeNull(
                                source_imm.type_,
                                if flags_imm.flags.src_is_null { kNullable } else { kNonNullable },
                            ),
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::ValueType(
                            ios,
                            ValueType::RefMaybeNull(
                                target_imm.type_,
                                if flags_imm.flags.res_is_null { kNullable } else { kNonNullable },
                            ),
                        );
                        return length
                            .wrapping_add(flags_imm.length)
                            .wrapping_add(branch.length)
                            .wrapping_add(source_imm.length)
                            .wrapping_add(target_imm.length);
                    }
                    kExprRefI31
                    | kExprRefI31Shared
                    | kExprI31GetS
                    | kExprI31GetU
                    | kExprAnyConvertExtern
                    | kExprExternConvertAny
                    | kExprArrayLen => return length,
                    kExprStringNewUtf8
                    | kExprStringNewUtf8Try
                    | kExprStringNewLossyUtf8
                    | kExprStringNewWtf8
                    | kExprStringEncodeUtf8
                    | kExprStringEncodeLossyUtf8
                    | kExprStringEncodeWtf8
                    | kExprStringViewWtf8EncodeUtf8
                    | kExprStringViewWtf8EncodeLossyUtf8
                    | kExprStringViewWtf8EncodeWtf8
                    | kExprStringNewWtf16
                    | kExprStringEncodeWtf16
                    | kExprStringViewWtf16Encode => {
                        let mut imm = rt::room!(MemoryIndexImmediate);
                        MemoryIndexImmediate::ctor_FullValidationTag(
                            &raw mut imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::MemoryIndex(ios, &raw mut imm);
                        return length.wrapping_add(imm.base.length);
                    }
                    kExprStringConst => {
                        let mut imm = rt::room!(StringConstImmediate);
                        StringConstImmediate::ctor_FullValidationTag(
                            &raw mut imm,
                            decoder as *mut Decoder,
                            pc.offset(length as isize),
                            Self::validate,
                        );
                        MjsunitImmediatesPrinter_FullValidationTag::StringConst(ios, &raw mut imm);
                        return length.wrapping_add(imm.length);
                    }
                    kExprStringMeasureUtf8
                    | kExprStringMeasureWtf8
                    | kExprStringNewUtf8Array
                    | kExprStringNewUtf8ArrayTry
                    | kExprStringNewLossyUtf8Array
                    | kExprStringNewWtf8Array
                    | kExprStringEncodeUtf8Array
                    | kExprStringEncodeLossyUtf8Array
                    | kExprStringEncodeWtf8Array
                    | kExprStringMeasureWtf16
                    | kExprStringConcat
                    | kExprStringEq
                    | kExprStringIsUSVSequence
                    | kExprStringAsWtf8
                    | kExprStringViewWtf8Advance
                    | kExprStringViewWtf8Slice
                    | kExprStringAsWtf16
                    | kExprStringViewWtf16Length
                    | kExprStringViewWtf16GetCodeunit
                    | kExprStringViewWtf16Slice
                    | kExprStringAsIter
                    | kExprStringViewIterNext
                    | kExprStringViewIterAdvance
                    | kExprStringViewIterRewind
                    | kExprStringViewIterSlice
                    | kExprStringNewWtf16Array
                    | kExprStringEncodeWtf16Array
                    | kExprStringCompare
                    | kExprStringFromCodePoint
                    | kExprStringHash => return length,
                    _ => {
                        Self::DecodeError_const_u8_ptr_const_i8_ptr(decoder, pc, c"invalid gc opcode".as_ptr());
                        return length;
                    }
                }
            }
            kExprI8x16Swizzle
            | kExprI8x16Splat
            | kExprI16x8Splat
            | kExprI32x4Splat
            | kExprI64x2Splat
            | kExprF32x4Splat
            | kExprF64x2Splat
            | kExprI8x16Eq
            | kExprI8x16Ne
            | kExprI8x16LtS
            | kExprI8x16LtU
            | kExprI8x16GtS
            | kExprI8x16GtU
            | kExprI8x16LeS
            | kExprI8x16LeU
            | kExprI8x16GeS
            | kExprI8x16GeU
            | kExprI16x8Eq
            | kExprI16x8Ne
            | kExprI16x8LtS
            | kExprI16x8LtU
            | kExprI16x8GtS
            | kExprI16x8GtU
            | kExprI16x8LeS
            | kExprI16x8LeU
            | kExprI16x8GeS
            | kExprI16x8GeU
            | kExprI32x4Eq
            | kExprI32x4Ne
            | kExprI32x4LtS
            | kExprI32x4LtU
            | kExprI32x4GtS
            | kExprI32x4GtU
            | kExprI32x4LeS
            | kExprI32x4LeU
            | kExprI32x4GeS
            | kExprI32x4GeU
            | kExprF32x4Eq
            | kExprF32x4Ne
            | kExprF32x4Lt
            | kExprF32x4Gt
            | kExprF32x4Le
            | kExprF32x4Ge
            | kExprF64x2Eq
            | kExprF64x2Ne
            | kExprF64x2Lt
            | kExprF64x2Gt
            | kExprF64x2Le
            | kExprF64x2Ge
            | kExprS128Not
            | kExprS128And
            | kExprS128AndNot
            | kExprS128Or
            | kExprS128Xor
            | kExprS128Select
            | kExprV128AnyTrue
            | kExprF32x4DemoteF64x2Zero
            | kExprF64x2PromoteLowF32x4
            | kExprI8x16Abs
            | kExprI8x16Neg
            | kExprI8x16Popcnt
            | kExprI8x16AllTrue
            | kExprI8x16BitMask
            | kExprI8x16SConvertI16x8
            | kExprI8x16UConvertI16x8
            | kExprF32x4Ceil
            | kExprF32x4Floor
            | kExprF32x4Trunc
            | kExprF32x4NearestInt
            | kExprI8x16Shl
            | kExprI8x16ShrS
            | kExprI8x16ShrU
            | kExprI8x16Add
            | kExprI8x16AddSatS
            | kExprI8x16AddSatU
            | kExprI8x16Sub
            | kExprI8x16SubSatS
            | kExprI8x16SubSatU
            | kExprF64x2Ceil
            | kExprF64x2Floor
            | kExprI8x16MinS
            | kExprI8x16MinU
            | kExprI8x16MaxS
            | kExprI8x16MaxU
            | kExprF64x2Trunc
            | kExprI8x16RoundingAverageU
            | kExprI16x8ExtAddPairwiseI8x16S
            | kExprI16x8ExtAddPairwiseI8x16U
            | kExprI32x4ExtAddPairwiseI16x8S
            | kExprI32x4ExtAddPairwiseI16x8U
            | kExprI16x8Abs
            | kExprI16x8Neg
            | kExprI16x8Q15MulRSatS
            | kExprI16x8AllTrue
            | kExprI16x8BitMask
            | kExprI16x8SConvertI32x4
            | kExprI16x8UConvertI32x4
            | kExprI16x8SConvertI8x16Low
            | kExprI16x8SConvertI8x16High
            | kExprI16x8UConvertI8x16Low
            | kExprI16x8UConvertI8x16High
            | kExprI16x8Shl
            | kExprI16x8ShrS
            | kExprI16x8ShrU
            | kExprI16x8Add
            | kExprI16x8AddSatS
            | kExprI16x8AddSatU
            | kExprI16x8Sub
            | kExprI16x8SubSatS
            | kExprI16x8SubSatU
            | kExprF64x2NearestInt
            | kExprI16x8Mul
            | kExprI16x8MinS
            | kExprI16x8MinU
            | kExprI16x8MaxS
            | kExprI16x8MaxU
            | kExprI16x8RoundingAverageU
            | kExprI16x8ExtMulLowI8x16S
            | kExprI16x8ExtMulHighI8x16S
            | kExprI16x8ExtMulLowI8x16U
            | kExprI16x8ExtMulHighI8x16U
            | kExprI32x4Abs
            | kExprI32x4Neg
            | kExprI32x4AllTrue
            | kExprI32x4BitMask
            | kExprI32x4SConvertI16x8Low
            | kExprI32x4SConvertI16x8High
            | kExprI32x4UConvertI16x8Low
            | kExprI32x4UConvertI16x8High
            | kExprI32x4Shl
            | kExprI32x4ShrS
            | kExprI32x4ShrU
            | kExprI32x4Add
            | kExprI32x4Sub
            | kExprI32x4Mul
            | kExprI32x4MinS
            | kExprI32x4MinU
            | kExprI32x4MaxS
            | kExprI32x4MaxU
            | kExprI32x4DotI16x8S
            | kExprI32x4ExtMulLowI16x8S
            | kExprI32x4ExtMulHighI16x8S
            | kExprI32x4ExtMulLowI16x8U
            | kExprI32x4ExtMulHighI16x8U
            | kExprI64x2Abs
            | kExprI64x2Neg
            | kExprI64x2AllTrue
            | kExprI64x2BitMask
            | kExprI64x2SConvertI32x4Low
            | kExprI64x2SConvertI32x4High
            | kExprI64x2UConvertI32x4Low
            | kExprI64x2UConvertI32x4High
            | kExprI64x2Shl
            | kExprI64x2ShrS
            | kExprI64x2ShrU
            | kExprI64x2Add
            | kExprI64x2Sub
            | kExprI64x2Mul
            | kExprI64x2Eq
            | kExprI64x2Ne
            | kExprI64x2LtS
            | kExprI64x2GtS
            | kExprI64x2LeS
            | kExprI64x2GeS
            | kExprI64x2ExtMulLowI32x4S
            | kExprI64x2ExtMulHighI32x4S
            | kExprI64x2ExtMulLowI32x4U
            | kExprI64x2ExtMulHighI32x4U
            | kExprF32x4Abs
            | kExprF32x4Neg
            | kExprF32x4Sqrt
            | kExprF32x4Add
            | kExprF32x4Sub
            | kExprF32x4Mul
            | kExprF32x4Div
            | kExprF32x4Min
            | kExprF32x4Max
            | kExprF32x4Pmin
            | kExprF32x4Pmax
            | kExprF64x2Abs
            | kExprF64x2Neg
            | kExprF64x2Sqrt
            | kExprF64x2Add
            | kExprF64x2Sub
            | kExprF64x2Mul
            | kExprF64x2Div
            | kExprF64x2Min
            | kExprF64x2Max
            | kExprF64x2Pmin
            | kExprF64x2Pmax
            | kExprI32x4SConvertF32x4
            | kExprI32x4UConvertF32x4
            | kExprF32x4SConvertI32x4
            | kExprF32x4UConvertI32x4
            | kExprI32x4TruncSatF64x2SZero
            | kExprI32x4TruncSatF64x2UZero
            | kExprF64x2ConvertLowI32x4S
            | kExprF64x2ConvertLowI32x4U
            | kExprI8x16RelaxedSwizzle
            | kExprI32x4RelaxedTruncF32x4S
            | kExprI32x4RelaxedTruncF32x4U
            | kExprI32x4RelaxedTruncF64x2SZero
            | kExprI32x4RelaxedTruncF64x2UZero
            | kExprF32x4Qfma
            | kExprF32x4Qfms
            | kExprF64x2Qfma
            | kExprF64x2Qfms
            | kExprI8x16RelaxedLaneSelect
            | kExprI16x8RelaxedLaneSelect
            | kExprI32x4RelaxedLaneSelect
            | kExprI64x2RelaxedLaneSelect
            | kExprF32x4RelaxedMin
            | kExprF32x4RelaxedMax
            | kExprF64x2RelaxedMin
            | kExprF64x2RelaxedMax
            | kExprI16x8RelaxedQ15MulRS
            | kExprI16x8DotI8x16I7x16S
            | kExprI32x4DotI8x16I7x16AddS
            | kExprF16x8Splat
            | kExprF16x8Abs
            | kExprF16x8Neg
            | kExprF16x8Sqrt
            | kExprF16x8Ceil
            | kExprF16x8Floor
            | kExprF16x8Trunc
            | kExprF16x8NearestInt
            | kExprF16x8Eq
            | kExprF16x8Ne
            | kExprF16x8Lt
            | kExprF16x8Gt
            | kExprF16x8Le
            | kExprF16x8Ge
            | kExprF16x8Add
            | kExprF16x8Sub
            | kExprF16x8Mul
            | kExprF16x8Div
            | kExprF16x8Min
            | kExprF16x8Max
            | kExprF16x8Pmin
            | kExprF16x8Pmax
            | kExprI16x8SConvertF16x8
            | kExprI16x8UConvertF16x8
            | kExprF16x8SConvertI16x8
            | kExprF16x8UConvertI16x8
            | kExprF16x8DemoteF32x4Zero
            | kExprF16x8DemoteF64x2Zero
            | kExprF32x4PromoteLowF16x8
            | kExprF16x8Qfma
            | kExprF16x8Qfms
            | kExprI8x16ExtractLaneS
            | kExprI8x16ExtractLaneU
            | kExprI16x8ExtractLaneS
            | kExprI16x8ExtractLaneU
            | kExprI32x4ExtractLane
            | kExprI64x2ExtractLane
            | kExprF32x4ExtractLane
            | kExprF64x2ExtractLane
            | kExprF16x8ExtractLane
            | kExprI8x16ReplaceLane
            | kExprI16x8ReplaceLane
            | kExprI32x4ReplaceLane
            | kExprI64x2ReplaceLane
            | kExprF32x4ReplaceLane
            | kExprF64x2ReplaceLane
            | kExprF16x8ReplaceLane
            | kExprI8x16Shuffle
            | kExprS128LoadMem
            | kExprS128Load8x8S
            | kExprS128Load8x8U
            | kExprS128Load16x4S
            | kExprS128Load16x4U
            | kExprS128Load32x2S
            | kExprS128Load32x2U
            | kExprS128Load8Splat
            | kExprS128Load16Splat
            | kExprS128Load32Splat
            | kExprS128Load64Splat
            | kExprS128StoreMem
            | kExprS128Load32Zero
            | kExprS128Load64Zero
            | kExprS128Load8Lane
            | kExprS128Load16Lane
            | kExprS128Load32Lane
            | kExprS128Load64Lane
            | kExprS128Store8Lane
            | kExprS128Store16Lane
            | kExprS128Store32Lane
            | kExprS128Store64Lane
            | kExprS128Const
            | kExprI32SConvertSatF32
            | kExprI32UConvertSatF32
            | kExprI32SConvertSatF64
            | kExprI32UConvertSatF64
            | kExprI64SConvertSatF32
            | kExprI64UConvertSatF32
            | kExprI64SConvertSatF64
            | kExprI64UConvertSatF64
            | kExprDataDrop
            | kExprTableInit
            | kExprElemDrop
            | kExprTableCopy
            | kExprTableSize
            | kExprI64Add128
            | kExprI64Sub128
            | kExprI64MulWideS
            | kExprI64MulWideU
            | kExprMemoryInit
            | kExprMemoryCopy
            | kExprMemoryFill
            | kExprTableGrow
            | kExprTableFill
            | kExprAtomicNotify
            | kExprI32AtomicWait
            | kExprI64AtomicWait
            | kExprI32AtomicLoad
            | kExprI64AtomicLoad
            | kExprI32AtomicLoad8U
            | kExprI32AtomicLoad16U
            | kExprI64AtomicLoad8U
            | kExprI64AtomicLoad16U
            | kExprI64AtomicLoad32U
            | kExprI32AtomicStore
            | kExprI64AtomicStore
            | kExprI32AtomicStore8U
            | kExprI32AtomicStore16U
            | kExprI64AtomicStore8U
            | kExprI64AtomicStore16U
            | kExprI64AtomicStore32U
            | kExprI32AtomicAdd
            | kExprI64AtomicAdd
            | kExprI32AtomicAdd8U
            | kExprI32AtomicAdd16U
            | kExprI64AtomicAdd8U
            | kExprI64AtomicAdd16U
            | kExprI64AtomicAdd32U
            | kExprI32AtomicSub
            | kExprI64AtomicSub
            | kExprI32AtomicSub8U
            | kExprI32AtomicSub16U
            | kExprI64AtomicSub8U
            | kExprI64AtomicSub16U
            | kExprI64AtomicSub32U
            | kExprI32AtomicAnd
            | kExprI64AtomicAnd
            | kExprI32AtomicAnd8U
            | kExprI32AtomicAnd16U
            | kExprI64AtomicAnd8U
            | kExprI64AtomicAnd16U
            | kExprI64AtomicAnd32U
            | kExprI32AtomicOr
            | kExprI64AtomicOr
            | kExprI32AtomicOr8U
            | kExprI32AtomicOr16U
            | kExprI64AtomicOr8U
            | kExprI64AtomicOr16U
            | kExprI64AtomicOr32U
            | kExprI32AtomicXor
            | kExprI64AtomicXor
            | kExprI32AtomicXor8U
            | kExprI32AtomicXor16U
            | kExprI64AtomicXor8U
            | kExprI64AtomicXor16U
            | kExprI64AtomicXor32U
            | kExprI32AtomicExchange
            | kExprI64AtomicExchange
            | kExprI32AtomicExchange8U
            | kExprI32AtomicExchange16U
            | kExprI64AtomicExchange8U
            | kExprI64AtomicExchange16U
            | kExprI64AtomicExchange32U
            | kExprI32AtomicCompareExchange
            | kExprI64AtomicCompareExchange
            | kExprI32AtomicCompareExchange8U
            | kExprI32AtomicCompareExchange16U
            | kExprI64AtomicCompareExchange8U
            | kExprI64AtomicCompareExchange16U
            | kExprI64AtomicCompareExchange32U
            | kExprAtomicFence
            | kExprStructNew
            | kExprStructNewDefault
            | kExprStructGet
            | kExprStructGetS
            | kExprStructGetU
            | kExprStructSet
            | kExprArrayNew
            | kExprArrayNewDefault
            | kExprArrayNewFixed
            | kExprArrayNewData
            | kExprArrayNewElem
            | kExprArrayGet
            | kExprArrayGetS
            | kExprArrayGetU
            | kExprArraySet
            | kExprArrayLen
            | kExprArrayFill
            | kExprArrayCopy
            | kExprArrayInitData
            | kExprArrayInitElem
            | kExprRefTest
            | kExprRefTestNull
            | kExprRefCast
            | kExprRefCastNull
            | kExprBrOnCast
            | kExprBrOnCastFail
            | kExprAnyConvertExtern
            | kExprExternConvertAny
            | kExprRefI31
            | kExprI31GetS
            | kExprI31GetU
            | kExprRefI31Shared
            | kExprStructNewDesc
            | kExprStructNewDefaultDesc
            | kExprRefGetDesc
            | kExprRefCastDescEq
            | kExprRefCastDescEqNull
            | kExprBrOnCastDescEq
            | kExprBrOnCastDescEqFail
            | kExprRefCastNop
            | kExprStringNewUtf8
            | kExprStringNewWtf16
            | kExprStringConst
            | kExprStringMeasureUtf8
            | kExprStringMeasureWtf8
            | kExprStringMeasureWtf16
            | kExprStringEncodeUtf8
            | kExprStringEncodeWtf16
            | kExprStringConcat
            | kExprStringEq
            | kExprStringIsUSVSequence
            | kExprStringNewLossyUtf8
            | kExprStringNewWtf8
            | kExprStringEncodeLossyUtf8
            | kExprStringEncodeWtf8
            | kExprStringNewUtf8Try
            | kExprStringAsWtf8
            | kExprStringViewWtf8Advance
            | kExprStringViewWtf8EncodeUtf8
            | kExprStringViewWtf8Slice
            | kExprStringViewWtf8EncodeLossyUtf8
            | kExprStringViewWtf8EncodeWtf8
            | kExprStringAsWtf16
            | kExprStringViewWtf16Length
            | kExprStringViewWtf16GetCodeunit
            | kExprStringViewWtf16Encode
            | kExprStringViewWtf16Slice
            | kExprStringAsIter
            | kExprStringViewIterNext
            | kExprStringViewIterAdvance
            | kExprStringViewIterRewind
            | kExprStringViewIterSlice
            | kExprStringCompare
            | kExprStringFromCodePoint
            | kExprStringHash
            | kExprStringNewUtf8Array
            | kExprStringNewWtf16Array
            | kExprStringEncodeUtf8Array
            | kExprStringEncodeWtf16Array
            | kExprStringNewLossyUtf8Array
            | kExprStringNewWtf8Array
            | kExprStringEncodeLossyUtf8Array
            | kExprStringEncodeWtf8Array
            | kExprStringNewUtf8ArrayTry
            | kExprPause
            | kExprStructWait
            | kExprWaitqueueNotify
            | kExprWaitqueueNew
            | kExprArrayWait
            | kExprPublish
            | kExprStructAtomicGet
            | kExprStructAtomicGetS
            | kExprStructAtomicGetU
            | kExprStructAtomicSet
            | kExprStructAtomicAdd
            | kExprStructAtomicSub
            | kExprStructAtomicAnd
            | kExprStructAtomicOr
            | kExprStructAtomicXor
            | kExprStructAtomicExchange
            | kExprStructAtomicCompareExchange
            | kExprArrayAtomicGet
            | kExprArrayAtomicGetS
            | kExprArrayAtomicGetU
            | kExprArrayAtomicSet
            | kExprArrayAtomicAdd
            | kExprArrayAtomicSub
            | kExprArrayAtomicAnd
            | kExprArrayAtomicOr
            | kExprArrayAtomicXor
            | kExprArrayAtomicExchange
            | kExprArrayAtomicCompareExchange => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        // Invalid modules will reach this point.
        if Decoder_FullValidationTag::validate {
            Self::DecodeError_const_u8_ptr_const_i8_ptr(decoder, pc, c"invalid opcode".as_ptr());
        }
        1
    }
}
