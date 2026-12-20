// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From tools/wasm/mjsunit-module-disassembler-impl.h

use crate::imports::{localtime_r, time, tzset};
use crate::lib::__math::traits::{isnan, isnan_f64};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b};
use crate::lib::__vector::vector::{
    vector_BigO, vector_TypeDefinition, vector_WasmDataSegment, vector_WasmElemSegment, vector_WasmExport,
    vector_WasmFunction, vector_WasmGlobal, vector_WasmImport, vector_WasmMemory, vector_WasmStringRefLiteral,
    vector_WasmTable, vector_WasmTag, vector_WireBytesRef,
};
use crate::lib::string_view::basic_string_view;
use crate::lib::x86_64_linux_gnu::bits::types::struct_tm::tm;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_ArrayVector_T_243_ac2ff, base_Vector_d161b};
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
use crate::src::codegen::signature::{FixedSizeSignature_ValueType_1, Signature, internal_FixedSizeSignature_bf14f};
use crate::src::common::globals::kMaxUInt32_;
use crate::src::numbers::conversions::DoubleToStringView;
use crate::src::wasm::constant_expression::{ConstantExpression, constant_expression_kind};
use crate::src::wasm::decoder::{Decoder, Decoder_FullValidationTag, ITracer_NoTrace};
use crate::src::wasm::function_body_decoder_impl::{
    BlockTypeImmediate, BrOnCastImmediate, BranchDepthImmediate, BranchTableImmediate, CallIndirectImmediate,
    EffectHandlerTableImmediate, FieldImmediate, HeapTypeImmediate, ImmF32Immediate, ImmF64Immediate, ImmI32Immediate,
    ImmI64Immediate, IndexImmediate, MemoryAccessImmediate, MemoryCopyImmediate, MemoryIndexImmediate,
    MemoryInitImmediate, MemoryOrderImmediate, SelectTypeImmediate, Simd128Immediate, SimdLaneImmediate,
    StringConstImmediate, TableCopyImmediate, TableIndexImmediate, TableInitImmediate, TagIndexImmediate,
    TypeIndexImmediate, WasmDecoder,
};
use crate::src::wasm::module_decoder_impl::ModuleDecoderImpl;
use crate::src::wasm::names_provider::NamesProvider;
use crate::src::wasm::string_builder::{StringBuilder, op_shl_i32, op_shl_i8_ptr, op_shl_string_view, op_shl_u32};
use crate::src::wasm::string_builder_multiline::MultiLineStringBuilder;
use crate::src::wasm::struct_types::{StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    HeapType, ModuleTypeIndex, TypeIndex, ValueType, generic_kind, kNoSuperType, kWasmBottom, kWasmI32, numeric_kind,
};
use crate::src::wasm::wasm_constants::{
    ImportExportKindCode, kCatch, kCatchAll, kCatchAllRef, kCatchRef, kExternalExactFunction, kExternalFunction,
    kExternalGlobal, kExternalMemory, kExternalTable, kExternalTag, kOnSuspend,
};
use crate::src::wasm::wasm_disassembler::PrintStringAsJSON;
use crate::src::wasm::wasm_disassembler_impl::{
    Indentation, OffsetsProvider, OffsetsProvider_RecGroup, op_shl_Indentation, op_shl_ModuleTypeIndex,
};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{
    LazilyGeneratedNames, ModuleWireBytes, TypeDefinition, WasmElemSegment, WasmMemory, WasmModule, WasmTable,
    WireBytesRef,
};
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
    kExprUnreachable, kExprV128AnyTrue, kExprWaitqueueNew, kExprWaitqueueNotify, kGCPrefix, kNumericPrefix, kSig_d_d,
    kSig_d_dd, kSig_i_i, kSig_i_ii, kSig_i_iii, kSig_i_v, kSig_l_l, kSig_l_ll, kSig_v_i, kSig_v_ii, kSig_v_v,
    kSimdPrefix,
};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

// Provides an implementation of a module disassembler that can produce
// test cases in "mjsunit format", i.e. using the WasmModuleBuilder from
// test/mjsunit/wasm/wasm-module-builder.js to define the module.
//
// The one relevant public method is MjsunitModuleDis::PrintModule().

pub static kHexChars: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"0123456789abcdef"));

#[inline]
pub unsafe fn op_shl(sb: *mut StringBuilder, chars: base_Vector_d161b<i8>) -> *mut StringBuilder {
    StringBuilder::write(sb, chars.cbegin(), chars.size());
    sb
}

pub type OutputContext = bool;
/// Print "kAnyRefCode" and "kWasmRef, 1," etc (inside function bodies).
pub const kEmitWireBytes: OutputContext = true;
/// Print "kWasmAnyRef" and "wasmRefType(1)" etc (in module builder functions).
pub const kEmitObjects: OutputContext = false;

/// Helper to surround a value by an optional ...wasmUnsignedLeb() call.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaybeLebScope {
    pub out: *mut StringBuilder,
    pub index: u32,
}

impl rt::Destroy for MaybeLebScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaybeLebScope) { MaybeLebScope::dtor(this) }
}

impl MaybeLebScope {
    #[inline]
    pub unsafe fn new(out: *mut StringBuilder, index: u32) -> Self {
        let this = Self { out, index };
        if index > 0x7F {
            op_shl_i8_ptr(out, c"...wasmUnsignedLeb(".as_ptr());
        }
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).index > 0x7F {
            crate::src::wasm::string_builder::op_shl((*this).out, b')' as i8);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MjsunitNamesProvider {
    pub module_: *const WasmModule,
    pub wire_bytes_: ModuleWireBytes,
    pub function_variable_names_: vector_WireBytesRef,
}

impl MjsunitNamesProvider {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_WireBytesRef::__Cr_dtor_6810b(&raw mut (*this).function_variable_names_);
    }
}

pub static MjsunitNamesProvider_kLocalPrefix: rt::Const<*const i8> = rt::Const::new(c"$var".as_ptr());

impl MjsunitNamesProvider {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, module: *const WasmModule, wire_bytes: ModuleWireBytes) {
        (*this).module_ = module;
        (*this).wire_bytes_ = wire_bytes;
        (*this).function_variable_names_ = vector_WireBytesRef::new();
        vector_WireBytesRef::__Cr_resize_usize_7a606(
            &raw mut (*this).function_variable_names_,
            vector_WasmFunction::size(&raw const (*module).functions),
        );
        // Algorithm for selecting function names:
        // 1. If the name section defines a suitable name, use that.
        // 2. Else, if the function is imported and the import "field name" is
        //    a suitable name, use that.
        // 3. Else, if the function is exported and its export name is a
        //    suitable name, use that.
        // 4. Else, generate a name like "$func123".
        // The definition of "suitable" is:
        // - the name has at least one character
        // - and all characters are in the set [a-zA-Z0-9$_]
        // - and the name doesn't clash with common auto-generated names.
        let mut i: u32 = 0;
        while (i as usize) < vector_WasmFunction::size(&raw const (*module).functions) {
            let name = LazilyGeneratedNames::LookupFunctionName(
                &raw mut (*((*this).module_ as *mut WasmModule)).lazily_generated_names,
                wire_bytes,
                i,
            );
            if Self::IsSuitableFunctionVariableName(this, name) {
                *vector_WireBytesRef::op_index(&raw mut (*this).function_variable_names_, i as usize) = name;
            }
            i = i.wrapping_add(1);
        }
        for imp in rt::each(
            vector_WasmImport::begin_const(&raw const (*(*this).module_).import_table).__i_,
            vector_WasmImport::end_const(&raw const (*(*this).module_).import_table).__i_,
        ) {
            if (*imp).kind != kExternalFunction && (*imp).kind != kExternalExactFunction {
                continue;
            }
            if (*vector_WireBytesRef::op_index(&raw mut (*this).function_variable_names_, (*imp).index as usize))
                .is_set()
            {
                continue;
            }
            if Self::IsSuitableFunctionVariableName(this, (*imp).field_name) {
                *vector_WireBytesRef::op_index(&raw mut (*this).function_variable_names_, (*imp).index as usize) =
                    (*imp).field_name;
            }
        }
        for ex in rt::each(
            vector_WasmExport::begin_const(&raw const (*(*this).module_).export_table).__i_,
            vector_WasmExport::end_const(&raw const (*(*this).module_).export_table).__i_,
        ) {
            if (*ex).kind != kExternalFunction {
                continue;
            }
            if (*vector_WireBytesRef::op_index(&raw mut (*this).function_variable_names_, (*ex).index as usize))
                .is_set()
            {
                continue;
            }
            if Self::IsSuitableFunctionVariableName(this, (*ex).name) {
                *vector_WireBytesRef::op_index(&raw mut (*this).function_variable_names_, (*ex).index as usize) =
                    (*ex).name;
            }
        }
    }

    #[inline]
    pub unsafe fn HasFunctionName(this: *mut Self, function_index: u32) -> bool {
        let ref_ = LazilyGeneratedNames::LookupFunctionName(
            &raw mut (*((*this).module_ as *mut WasmModule)).lazily_generated_names,
            (*this).wire_bytes_,
            function_index,
        );
        ref_.is_set()
    }

    #[inline]
    pub unsafe fn FunctionNameEquals(this: *mut Self, function_index: u32, ref_: WireBytesRef) -> bool {
        let name_ref = LazilyGeneratedNames::LookupFunctionName(
            &raw mut (*((*this).module_ as *mut WasmModule)).lazily_generated_names,
            (*this).wire_bytes_,
            function_index,
        );
        if name_ref.length() != ref_.length() {
            return false;
        }
        if name_ref.offset() == ref_.offset() {
            return true;
        }
        let name = ModuleWireBytes::GetNameOrNull(&raw const (*this).wire_bytes_, name_ref);
        let question = ModuleWireBytes::GetNameOrNull(&raw const (*this).wire_bytes_, ref_);
        rt::memcmp(name.begin() as *const rt::c_void, question.begin() as *const rt::c_void, name.size()) == 0
    }

    #[inline]
    pub unsafe fn PrintTypeVariableName(this: *mut Self, out: *mut StringBuilder, index: ModuleTypeIndex) {
        // The name creation scheme must be in sync with {PrintStructType} etc.
        // below!
        if WasmModule::has_struct((*this).module_, index) {
            op_shl_ModuleTypeIndex(op_shl_i8_ptr(out, c"$struct".as_ptr()), index);
        } else if WasmModule::has_array((*this).module_, index) {
            op_shl_ModuleTypeIndex(op_shl_i8_ptr(out, c"$array".as_ptr()), index);
        } else {
            // This function is meant for dumping the type section, so we can assume
            // validity.
            op_shl_ModuleTypeIndex(op_shl_i8_ptr(out, c"$sig".as_ptr()), index);
        }
    }

    #[inline]
    pub unsafe fn PrintStructType(
        this: *mut Self,
        out: *mut StringBuilder,
        index: ModuleTypeIndex,
        mode: OutputContext,
    ) {
        Self::PrintMaybeLEB(this, out, c"$struct".as_ptr(), index, mode);
    }

    #[inline]
    pub unsafe fn PrintArrayType(
        this: *mut Self,
        out: *mut StringBuilder,
        index: ModuleTypeIndex,
        mode: OutputContext,
    ) {
        Self::PrintMaybeLEB(this, out, c"$array".as_ptr(), index, mode);
    }

    #[inline]
    pub unsafe fn PrintSigType(this: *mut Self, out: *mut StringBuilder, index: ModuleTypeIndex, mode: OutputContext) {
        Self::PrintMaybeLEB(this, out, c"$sig".as_ptr(), index, mode);
    }

    #[inline]
    pub unsafe fn PrintTypeIndex(
        this: *mut Self,
        out: *mut StringBuilder,
        index: ModuleTypeIndex,
        mode: OutputContext,
    ) {
        if WasmModule::has_struct((*this).module_, index) {
            Self::PrintStructType(this, out, index, mode);
        } else if WasmModule::has_array((*this).module_, index) {
            Self::PrintArrayType(this, out, index, mode);
        } else if WasmModule::has_signature((*this).module_, index) {
            Self::PrintSigType(this, out, index, mode);
        } else {
            // Support building invalid modules for testing.
            Self::PrintMaybeLEB(this, out, c"/* invalid type */ ".as_ptr(), index, mode);
        }
    }

    /// For the name section.
    #[inline]
    pub unsafe fn PrintFunctionName(this: *mut Self, out: *mut StringBuilder, index: u32) {
        let ref_ = LazilyGeneratedNames::LookupFunctionName(
            &raw mut (*((*this).module_ as *mut WasmModule)).lazily_generated_names,
            (*this).wire_bytes_,
            index,
        );
        StringBuilder::write_u8_ptr(
            out,
            (*this).wire_bytes_.start().offset(ref_.offset() as isize),
            ref_.length() as usize,
        );
    }

    /// For the JS variable referring to the function.
    #[inline]
    pub unsafe fn PrintFunctionVariableName(this: *mut Self, out: *mut StringBuilder, index: u32) {
        if index as usize >= vector_WireBytesRef::size(&raw const (*this).function_variable_names_) {
            // Invalid module.
            op_shl_u32(op_shl_i8_ptr(out, c"$invalid".as_ptr()), index);
            return;
        }
        let name = ModuleWireBytes::GetNameOrNull(
            &raw const (*this).wire_bytes_,
            *vector_WireBytesRef::op_index(&raw mut (*this).function_variable_names_, index as usize),
        );
        if name.size() > 0 {
            op_shl(out, name);
        } else {
            op_shl_u32(op_shl_i8_ptr(out, c"$func".as_ptr()), index);
        }
    }

    /// Prints "$func" or "$func.index" depending on whether $func is imported
    /// or defined by `builder.addFunction`.
    #[inline]
    pub unsafe fn PrintFunctionReference(this: *mut Self, out: *mut StringBuilder, index: u32) {
        Self::PrintFunctionVariableName(this, out, index);
        if (index as usize) < vector_WasmFunction::size(&raw const (*(*this).module_).functions)
            && !(*vector_WasmFunction::op_index_const(&raw const (*(*this).module_).functions, index as usize)).imported
        {
            op_shl_i8_ptr(out, c".index".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn PrintFunctionReferenceLeb(this: *mut Self, out: *mut StringBuilder, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        Self::PrintFunctionReference(this, out, index);
    }

    /// We only use this for comments, so it doesn't need to bother with LEBs.
    #[inline]
    pub unsafe fn PrintLocalName(this: *mut Self, out: *mut StringBuilder, index: u32) {
        op_shl_u32(op_shl_i8_ptr(out, *MjsunitNamesProvider_kLocalPrefix.p()), index);
    }

    #[inline]
    pub unsafe fn PrintGlobalName(this: *mut Self, out: *mut StringBuilder, index: u32) {
        op_shl_u32(op_shl_i8_ptr(out, c"$global".as_ptr()), index);
    }

    #[inline]
    pub unsafe fn PrintGlobalReference(this: *mut Self, out: *mut StringBuilder, index: u32) {
        Self::PrintGlobalName(this, out, index);
        if (index as usize) < vector_WasmGlobal::size(&raw const (*(*this).module_).globals)
            && !(*vector_WasmGlobal::op_index_const(&raw const (*(*this).module_).globals, index as usize)).imported
        {
            op_shl_i8_ptr(out, c".index".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn PrintGlobalReferenceLeb(this: *mut Self, out: *mut StringBuilder, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        Self::PrintGlobalReference(this, out, index);
    }

    #[inline]
    pub unsafe fn PrintTableName(this: *mut Self, out: *mut StringBuilder, index: u32) {
        op_shl_u32(op_shl_i8_ptr(out, c"$table".as_ptr()), index);
    }

    #[inline]
    pub unsafe fn PrintTableReference(this: *mut Self, out: *mut StringBuilder, index: u32) {
        Self::PrintTableName(this, out, index);
        if (index as usize) < vector_WasmTable::size(&raw const (*(*this).module_).tables)
            && !(*vector_WasmTable::op_index_const(&raw const (*(*this).module_).tables, index as usize)).imported
        {
            op_shl_i8_ptr(out, c".index".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn PrintTableReferenceLeb(this: *mut Self, out: *mut StringBuilder, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        Self::PrintTableReference(this, out, index);
    }

    #[inline]
    pub unsafe fn PrintMemoryName(this: *mut Self, out: *mut StringBuilder, index: u32) {
        op_shl_u32(op_shl_i8_ptr(out, c"$mem".as_ptr()), index);
    }

    #[inline]
    pub unsafe fn PrintMemoryReferenceLeb(this: *mut Self, out: *mut StringBuilder, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        Self::PrintMemoryName(this, out, index);
    }

    #[inline]
    pub unsafe fn PrintTagName(this: *mut Self, out: *mut StringBuilder, index: u32) {
        op_shl_u32(op_shl_i8_ptr(out, c"$tag".as_ptr()), index);
    }

    #[inline]
    pub unsafe fn PrintTagReferenceLeb(this: *mut Self, out: *mut StringBuilder, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        Self::PrintTagName(this, out, index);
    }

    #[inline]
    pub unsafe fn PrintDataSegmentName(this: *mut Self, out: *mut StringBuilder, index: u32) {
        op_shl_u32(op_shl_i8_ptr(out, c"$data".as_ptr()), index);
    }

    #[inline]
    pub unsafe fn PrintDataSegmentReferenceLeb(this: *mut Self, out: *mut StringBuilder, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        Self::PrintDataSegmentName(this, out, index);
    }

    #[inline]
    pub unsafe fn PrintElementSegmentName(this: *mut Self, out: *mut StringBuilder, index: u32) {
        op_shl_u32(op_shl_i8_ptr(out, c"$segment".as_ptr()), index);
    }

    #[inline]
    pub unsafe fn PrintElementSegmentReferenceLeb(this: *mut Self, out: *mut StringBuilder, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        Self::PrintElementSegmentName(this, out, index);
    }

    #[inline]
    pub unsafe fn PrintStringLiteralName(this: *mut Self, out: *mut StringBuilder, index: u32) {
        op_shl_u32(op_shl_i8_ptr(out, c"$string".as_ptr()), index);
    }

    #[inline]
    pub unsafe fn PrintStringLiteralReference(this: *mut Self, out: *mut StringBuilder, index: u32) {
        let _leb_scope = rt::scoped(MaybeLebScope::new(out, index));
        Self::PrintStringLiteralName(this, out, index);
    }

    /// Note: due to module builder peculiarities, this doesn't exactly match
    /// the way the spec slices concepts. For {mode == kEmitObjects}, callers
    /// must take care of exactness and sharedness! Currently there is only one
    /// such caller: {PrintValueType}.
    #[inline]
    pub unsafe fn PrintHeapType(this: *mut Self, out: *mut StringBuilder, type_: HeapType, mode: OutputContext) {
        if type_.base.is_exact() && mode == kEmitWireBytes {
            op_shl_i8_ptr(out, c"kWasmExact, ".as_ptr());
        }
        if type_.base.has_index() {
            Self::PrintTypeIndex(this, out, type_.ref_index(), mode);
            return;
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&type_.base.is_shared()) && mode == kEmitWireBytes {
            op_shl_i8_ptr(out, c"kWasmSharedTypeForm, ".as_ptr());
        }
        match type_.base.generic_kind() {
            generic_kind::kAny => {
                op_shl_i8_ptr(
                    out,
                    if mode == kEmitWireBytes {
                        c"kAnyRefCode".as_ptr() as *const [i8; 12]
                    } else {
                        c"kWasmAnyRef".as_ptr() as *const [i8; 12]
                    } as *const i8,
                );
            }
            generic_kind::kArray => {
                op_shl_i8_ptr(
                    out,
                    if mode == kEmitWireBytes {
                        c"kArrayRefCode".as_ptr() as *const [i8; 14]
                    } else {
                        c"kWasmArrayRef".as_ptr() as *const [i8; 14]
                    } as *const i8,
                );
            }
            generic_kind::kCont => {
                op_shl_i8_ptr(
                    out,
                    if mode == kEmitWireBytes {
                        c"kContRefCode".as_ptr() as *const [i8; 13]
                    } else {
                        c"kWasmContRef".as_ptr() as *const [i8; 13]
                    } as *const i8,
                );
            }
            generic_kind::kEq => {
                op_shl_i8_ptr(
                    out,
                    if mode == kEmitWireBytes {
                        c"kEqRefCode".as_ptr() as *const [i8; 11]
                    } else {
                        c"kWasmEqRef".as_ptr() as *const [i8; 11]
                    } as *const i8,
                );
            }
            generic_kind::kExn => {
                op_shl_i8_ptr(
                    out,
                    if mode == kEmitWireBytes {
                        c"kExnRefCode".as_ptr() as *const [i8; 12]
                    } else {
                        c"kWasmExnRef".as_ptr() as *const [i8; 12]
                    } as *const i8,
                );
            }
            generic_kind::kExtern => {
                op_shl_i8_ptr(
                    out,
                    if mode == kEmitWireBytes {
                        c"kExternRefCode".as_ptr() as *const [i8; 15]
                    } else {
                        c"kWasmExternRef".as_ptr() as *const [i8; 15]
                    } as *const i8,
                );
            }
            generic_kind::kFunc => {
                op_shl_i8_ptr(
                    out,
                    if mode == kEmitWireBytes {
                        c"kFuncRefCode".as_ptr() as *const [i8; 13]
                    } else {
                        c"kWasmFuncRef".as_ptr() as *const [i8; 13]
                    } as *const i8,
                );
            }
            generic_kind::kI31 => {
                op_shl_i8_ptr(
                    out,
                    if mode == kEmitWireBytes {
                        c"kI31RefCode".as_ptr() as *const [i8; 12]
                    } else {
                        c"kWasmI31Ref".as_ptr() as *const [i8; 12]
                    } as *const i8,
                );
            }
            generic_kind::kNoCont => {
                op_shl_i8_ptr(
                    out,
                    if mode == kEmitWireBytes {
                        c"kNullContRefCode".as_ptr() as *const [i8; 17]
                    } else {
                        c"kWasmNullContRef".as_ptr() as *const [i8; 17]
                    } as *const i8,
                );
            }
            generic_kind::kNoExn => {
                op_shl_i8_ptr(
                    out,
                    if mode == kEmitWireBytes {
                        c"kNullExnRefCode".as_ptr() as *const [i8; 16]
                    } else {
                        c"kWasmNullExnRef".as_ptr() as *const [i8; 16]
                    } as *const i8,
                );
            }
            generic_kind::kNoExtern => {
                op_shl_i8_ptr(
                    out,
                    if mode == kEmitWireBytes {
                        c"kNullExternRefCode".as_ptr() as *const [i8; 19]
                    } else {
                        c"kWasmNullExternRef".as_ptr() as *const [i8; 19]
                    } as *const i8,
                );
            }
            generic_kind::kNoFunc => {
                op_shl_i8_ptr(
                    out,
                    if mode == kEmitWireBytes {
                        c"kNullFuncRefCode".as_ptr() as *const [i8; 17]
                    } else {
                        c"kWasmNullFuncRef".as_ptr() as *const [i8; 17]
                    } as *const i8,
                );
            }
            generic_kind::kNoWaitqueue => {
                op_shl_i8_ptr(
                    out,
                    if mode == kEmitWireBytes {
                        c"kNullWaitqueueRefCode".as_ptr() as *const [i8; 22]
                    } else {
                        c"kWasmNullWaitqueueRef".as_ptr() as *const [i8; 22]
                    } as *const i8,
                );
            }
            generic_kind::kNone => {
                op_shl_i8_ptr(
                    out,
                    if mode == kEmitWireBytes {
                        c"kNullRefCode".as_ptr() as *const [i8; 13]
                    } else {
                        c"kWasmNullRef".as_ptr() as *const [i8; 13]
                    } as *const i8,
                );
            }
            generic_kind::kString => {
                op_shl_i8_ptr(
                    out,
                    if mode == kEmitWireBytes {
                        c"kStringRefCode".as_ptr() as *const [i8; 15]
                    } else {
                        c"kWasmStringRef".as_ptr() as *const [i8; 15]
                    } as *const i8,
                );
            }
            generic_kind::kStruct => {
                op_shl_i8_ptr(
                    out,
                    if mode == kEmitWireBytes {
                        c"kStructRefCode".as_ptr() as *const [i8; 15]
                    } else {
                        c"kWasmStructRef".as_ptr() as *const [i8; 15]
                    } as *const i8,
                );
            }
            generic_kind::kWaitqueue => {
                op_shl_i8_ptr(
                    out,
                    if mode == kEmitWireBytes {
                        c"kWaitqueueRefCode".as_ptr() as *const [i8; 18]
                    } else {
                        c"kWasmWaitqueueRef".as_ptr() as *const [i8; 18]
                    } as *const i8,
                );
            }
            generic_kind::kStringViewWtf16 => {
                op_shl_i8_ptr(
                    out,
                    if mode == kEmitWireBytes {
                        c"kStringViewWtf16Code".as_ptr() as *const [i8; 21]
                    } else {
                        c"kWasmStringViewWtf16".as_ptr() as *const [i8; 21]
                    } as *const i8,
                );
            }
            generic_kind::kStringViewWtf8 => {
                op_shl_i8_ptr(
                    out,
                    if mode == kEmitWireBytes {
                        c"kStringViewWtf8Code".as_ptr() as *const [i8; 20]
                    } else {
                        c"kWasmStringViewWtf8".as_ptr() as *const [i8; 20]
                    } as *const i8,
                );
            }
            generic_kind::kStringViewIter => {
                op_shl_i8_ptr(
                    out,
                    if mode == kEmitWireBytes {
                        c"kStringViewIterCode".as_ptr() as *const [i8; 20]
                    } else {
                        c"kWasmStringViewIter".as_ptr() as *const [i8; 20]
                    } as *const i8,
                );
            }
            generic_kind::kBottom | generic_kind::kTop | generic_kind::kVoid | generic_kind::kExternString => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn CanUseShorthand(this: *mut Self, type_: ValueType) -> bool {
        if type_.base.has_index() {
            return false;
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&type_.base.is_shared()) {
            return false;
        }
        if type_.base.is_exact() {
            return false;
        }
        match type_.base.generic_kind() {
            generic_kind::kAny
            | generic_kind::kArray
            | generic_kind::kCont
            | generic_kind::kEq
            | generic_kind::kExn
            | generic_kind::kExtern
            | generic_kind::kFunc
            | generic_kind::kI31
            | generic_kind::kNoCont
            | generic_kind::kNoExn
            | generic_kind::kNoExtern
            | generic_kind::kNoFunc
            | generic_kind::kNoWaitqueue
            | generic_kind::kNone
            | generic_kind::kString
            | generic_kind::kStruct
            | generic_kind::kWaitqueue => return type_.base.is_nullable(),
            generic_kind::kStringViewWtf16 | generic_kind::kStringViewWtf8 | generic_kind::kStringViewIter => {
                return !type_.base.is_nullable();
            }
            generic_kind::kVoid | generic_kind::kTop | generic_kind::kBottom | generic_kind::kExternString => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn PrintValueType(this: *mut Self, out: *mut StringBuilder, type_: ValueType, mode: OutputContext) {
        if type_.base.is_numeric() {
            match type_.base.numeric_kind() {
                // clang-format off
                numeric_kind::kI8 => {
                    op_shl_i8_ptr(out, c"kWasmI8".as_ptr());
                    return;
                }
                numeric_kind::kI16 => {
                    op_shl_i8_ptr(out, c"kWasmI16".as_ptr());
                    return;
                }
                numeric_kind::kI32 => {
                    op_shl_i8_ptr(out, c"kWasmI32".as_ptr());
                    return;
                }
                numeric_kind::kI64 => {
                    op_shl_i8_ptr(out, c"kWasmI64".as_ptr());
                    return;
                }
                numeric_kind::kF16 => {
                    op_shl_i8_ptr(out, c"kWasmF16".as_ptr());
                    return;
                }
                numeric_kind::kF32 => {
                    op_shl_i8_ptr(out, c"kWasmF32".as_ptr());
                    return;
                }
                numeric_kind::kF64 => {
                    op_shl_i8_ptr(out, c"kWasmF64".as_ptr());
                    return;
                }
                numeric_kind::kS128 => {
                    op_shl_i8_ptr(out, c"kWasmS128".as_ptr());
                    return;
                }
                _ => {}
            }
        }
        if kWasmBottom.base.op_eq(type_) {
            op_shl_i8_ptr(out, c"/*<bot>*/".as_ptr());
            return;
        }
        if Self::CanUseShorthand(this, type_) {
            Self::PrintHeapType(this, out, type_.heap_type(), mode);
            return;
        }
        if type_.base.is_nullable() {
            if mode == kEmitObjects {
                op_shl_i8_ptr(out, c"wasmRefNullType(".as_ptr());
            } else {
                op_shl_i8_ptr(out, c"kWasmRefNull, ".as_ptr());
            }
        } else if mode == kEmitObjects {
            op_shl_i8_ptr(out, c"wasmRefType(".as_ptr());
        } else {
            op_shl_i8_ptr(out, c"kWasmRef, ".as_ptr());
        }
        Self::PrintHeapType(this, out, type_.heap_type(), mode);
        if mode == kEmitObjects {
            op_shl_i8_ptr(out, c")".as_ptr());
            if type_.base.is_exact() {
                op_shl_i8_ptr(out, c".exact()".as_ptr());
            }
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&type_.base.is_shared()) {
                op_shl_i8_ptr(out, c".shared()".as_ptr());
            }
        }
    }

    #[inline]
    pub unsafe fn PrintMakeSignature(this: *mut Self, out: *mut StringBuilder, sig: *const Signature<ValueType>) {
        if Signature::<ValueType>::op_eq(sig, kSig_d_d.p()) {
            op_shl_i8_ptr(out, c"kSig_d_d".as_ptr());
            return;
        }
        if Signature::<ValueType>::op_eq(sig, kSig_d_dd.p()) {
            op_shl_i8_ptr(out, c"kSig_d_dd".as_ptr());
            return;
        }
        if Signature::<ValueType>::op_eq(sig, kSig_i_i.p()) {
            op_shl_i8_ptr(out, c"kSig_i_i".as_ptr());
            return;
        }
        if Signature::<ValueType>::op_eq(sig, kSig_i_ii.p()) {
            op_shl_i8_ptr(out, c"kSig_i_ii".as_ptr());
            return;
        }
        if Signature::<ValueType>::op_eq(sig, kSig_i_iii.p()) {
            op_shl_i8_ptr(out, c"kSig_i_iii".as_ptr());
            return;
        }
        if Signature::<ValueType>::op_eq(sig, kSig_i_v.p()) {
            op_shl_i8_ptr(out, c"kSig_i_v".as_ptr());
            return;
        }
        if Signature::<ValueType>::op_eq(sig, kSig_l_l.p()) {
            op_shl_i8_ptr(out, c"kSig_l_l".as_ptr());
            return;
        }
        if Signature::<ValueType>::op_eq(sig, kSig_l_ll.p()) {
            op_shl_i8_ptr(out, c"kSig_l_ll".as_ptr());
            return;
        }
        if Signature::<ValueType>::op_eq(sig, kSig_v_i.p()) {
            op_shl_i8_ptr(out, c"kSig_v_i".as_ptr());
            return;
        }
        if Signature::<ValueType>::op_eq(sig, kSig_v_ii.p()) {
            op_shl_i8_ptr(out, c"kSig_v_ii".as_ptr());
            return;
        }
        if Signature::<ValueType>::op_eq(sig, kSig_v_v.p()) {
            op_shl_i8_ptr(out, c"kSig_v_v".as_ptr());
            return;
        }
        // No hit among predefined signatures we checked for; define our own.
        op_shl_i8_ptr(out, c"makeSig([".as_ptr());
        let mut i: usize = 0;
        while i < Signature::<ValueType>::parameter_count(sig) {
            if i > 0 {
                op_shl_i8_ptr(out, c", ".as_ptr());
            }
            Self::PrintValueType(this, out, Signature::<ValueType>::GetParam(sig, i), kEmitObjects);
            i = i.wrapping_add(1);
        }
        op_shl_i8_ptr(out, c"], [".as_ptr());
        let mut i: usize = 0;
        while i < Signature::<ValueType>::return_count(sig) {
            if i > 0 {
                op_shl_i8_ptr(out, c", ".as_ptr());
            }
            Self::PrintValueType(this, out, Signature::<ValueType>::GetReturn(sig, i), kEmitObjects);
            i = i.wrapping_add(1);
        }
        op_shl_i8_ptr(out, c"])".as_ptr());
    }

    #[inline]
    pub unsafe fn PrintSignatureComment(this: *mut Self, out: *mut StringBuilder, sig: *const Signature<ValueType>) {
        op_shl_i8_ptr(out, c": [".as_ptr());
        let mut i: u32 = 0;
        while (i as usize) < Signature::<ValueType>::parameter_count(sig) {
            if i > 0 {
                op_shl_i8_ptr(out, c", ".as_ptr());
            }
            if Signature::<ValueType>::parameter_count(sig) > 3 {
                op_shl_i8_ptr(op_shl_u32(op_shl_i8_ptr(out, *MjsunitNamesProvider_kLocalPrefix.p()), i), c":".as_ptr());
            }
            Self::PrintValueType(this, out, Signature::<ValueType>::GetParam(sig, i as usize), kEmitObjects);
            i = i.wrapping_add(1);
        }
        op_shl_i8_ptr(out, c"] -> [".as_ptr());
        let mut i: u32 = 0;
        while (i as usize) < Signature::<ValueType>::return_count(sig) {
            if i > 0 {
                op_shl_i8_ptr(out, c", ".as_ptr());
            }
            Self::PrintValueType(this, out, Signature::<ValueType>::GetReturn(sig, i as usize), kEmitObjects);
            i = i.wrapping_add(1);
        }
        op_shl_i8_ptr(out, c"]".as_ptr());
    }

    #[inline]
    pub unsafe fn IsSuitableFunctionVariableName(this: *mut Self, ref_: WireBytesRef) -> bool {
        if !ref_.is_set() {
            return false;
        }
        if ref_.length() == 0 {
            return false;
        }
        let name = ModuleWireBytes::GetNameOrNull(&raw const (*this).wire_bytes_, ref_);
        // Check for invalid characters.
        for i in 0..ref_.length() {
            let c = *name.op_index(i as usize);
            let uc = c | 0x20;
            if uc >= b'a' as i8 && uc <= b'z' as i8 {
                continue;
            }
            if c as u8 == b'$' || c as u8 == b'_' {
                continue;
            }
            if i > 0 && c >= b'0' as i8 && c <= b'9' as i8 {
                continue;
            }
            return false;
        }
        // Check for clashes with auto-generated names and reserved words.
        // This isn't perfect: any collision with a function (e.g. "makeSig")
        // or constant (e.g. "kFooRefCode") would also break the generated test,
        // but it doesn't seem feasible to accurately guard against all of those.
        if name.size() >= 8 {
            if rt::memcmp(name.begin() as *const rt::c_void, c"$segment".as_ptr() as *const rt::c_void, 8usize) == 0 {
                return false;
            }
        }
        if name.size() >= 7 {
            if rt::memcmp(name.begin() as *const rt::c_void, c"$global".as_ptr() as *const rt::c_void, 7usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin() as *const rt::c_void, c"$struct".as_ptr() as *const rt::c_void, 7usize) == 0 {
                return false;
            }
        }
        if name.size() >= 6 {
            if rt::memcmp(name.begin() as *const rt::c_void, c"$array".as_ptr() as *const rt::c_void, 6usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin() as *const rt::c_void, c"$table".as_ptr() as *const rt::c_void, 6usize) == 0 {
                return false;
            }
        }
        if name.size() >= 5 {
            if rt::memcmp(name.begin() as *const rt::c_void, c"$data".as_ptr() as *const rt::c_void, 5usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin() as *const rt::c_void, c"$func".as_ptr() as *const rt::c_void, 5usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin() as *const rt::c_void, c"kExpr".as_ptr() as *const rt::c_void, 5usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin() as *const rt::c_void, c"kSig_".as_ptr() as *const rt::c_void, 5usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin() as *const rt::c_void, c"kWasm".as_ptr() as *const rt::c_void, 5usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin() as *const rt::c_void, c"throw".as_ptr() as *const rt::c_void, 5usize) == 0 {
                return false;
            }
        }
        if name.size() >= 4 {
            if rt::memcmp(name.begin() as *const rt::c_void, c"$mem".as_ptr() as *const rt::c_void, 4usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin() as *const rt::c_void, c"$sig".as_ptr() as *const rt::c_void, 4usize) == 0 {
                return false;
            }
            if rt::memcmp(name.begin() as *const rt::c_void, c"$tag".as_ptr() as *const rt::c_void, 4usize) == 0 {
                return false;
            }
        }
        true
    }

    #[inline]
    pub unsafe fn PrintMaybeLEB(
        this: *mut Self,
        out: *mut StringBuilder,
        prefix: *const i8,
        index: ModuleTypeIndex,
        mode: OutputContext,
    ) {
        if index.base.index <= 0x3F || mode == kEmitObjects {
            op_shl_ModuleTypeIndex(op_shl_i8_ptr(out, prefix), index);
        } else {
            op_shl_i8_ptr(
                op_shl_ModuleTypeIndex(op_shl_i8_ptr(op_shl_i8_ptr(out, c"...wasmSignedLeb(".as_ptr()), prefix), index),
                c")".as_ptr(),
            );
        }
    }
}

#[inline]
pub unsafe fn RawOpcodeName(opcode: WasmOpcode) -> *const i8 {
    match opcode {
        kExprUnreachable => return c"kExprUnreachable".as_ptr(),
        kExprNop => return c"kExprNop".as_ptr(),
        kExprBlock => return c"kExprBlock".as_ptr(),
        kExprLoop => return c"kExprLoop".as_ptr(),
        kExprIf => return c"kExprIf".as_ptr(),
        kExprElse => return c"kExprElse".as_ptr(),
        kExprTry => return c"kExprTry".as_ptr(),
        kExprCatch => return c"kExprCatch".as_ptr(),
        kExprThrow => return c"kExprThrow".as_ptr(),
        kExprRethrow => return c"kExprRethrow".as_ptr(),
        kExprTryTable => return c"kExprTryTable".as_ptr(),
        kExprThrowRef => return c"kExprThrowRef".as_ptr(),
        kExprEnd => return c"kExprEnd".as_ptr(),
        kExprBr => return c"kExprBr".as_ptr(),
        kExprBrIf => return c"kExprBrIf".as_ptr(),
        kExprBrTable => return c"kExprBrTable".as_ptr(),
        kExprReturn => return c"kExprReturn".as_ptr(),
        kExprDelegate => return c"kExprDelegate".as_ptr(),
        kExprCatchAll => return c"kExprCatchAll".as_ptr(),
        kExprBrOnNull => return c"kExprBrOnNull".as_ptr(),
        kExprBrOnNonNull => return c"kExprBrOnNonNull".as_ptr(),
        kExprNopForTestingUnsupportedInLiftoff => return c"kExprNopForTestingUnsupportedInLiftoff".as_ptr(),
        kExprCallFunction => return c"kExprCallFunction".as_ptr(),
        kExprCallIndirect => return c"kExprCallIndirect".as_ptr(),
        kExprReturnCall => return c"kExprReturnCall".as_ptr(),
        kExprReturnCallIndirect => return c"kExprReturnCallIndirect".as_ptr(),
        kExprCallRef => return c"kExprCallRef".as_ptr(),
        kExprReturnCallRef => return c"kExprReturnCallRef".as_ptr(),
        kExprDrop => return c"kExprDrop".as_ptr(),
        kExprSelect => return c"kExprSelect".as_ptr(),
        kExprSelectWithType => return c"kExprSelectWithType".as_ptr(),
        kExprLocalGet => return c"kExprLocalGet".as_ptr(),
        kExprLocalSet => return c"kExprLocalSet".as_ptr(),
        kExprLocalTee => return c"kExprLocalTee".as_ptr(),
        kExprGlobalGet => return c"kExprGlobalGet".as_ptr(),
        kExprGlobalSet => return c"kExprGlobalSet".as_ptr(),
        kExprTableGet => return c"kExprTableGet".as_ptr(),
        kExprTableSet => return c"kExprTableSet".as_ptr(),
        kExprI32Const => return c"kExprI32Const".as_ptr(),
        kExprI64Const => return c"kExprI64Const".as_ptr(),
        kExprF32Const => return c"kExprF32Const".as_ptr(),
        kExprF64Const => return c"kExprF64Const".as_ptr(),
        kExprRefNull => return c"kExprRefNull".as_ptr(),
        kExprRefIsNull => return c"kExprRefIsNull".as_ptr(),
        kExprRefFunc => return c"kExprRefFunc".as_ptr(),
        kExprRefAsNonNull => return c"kExprRefAsNonNull".as_ptr(),
        kExprRefEq => return c"kExprRefEq".as_ptr(),
        kExprI32Add => return c"kExprI32Add".as_ptr(),
        kExprI32Sub => return c"kExprI32Sub".as_ptr(),
        kExprI32Mul => return c"kExprI32Mul".as_ptr(),
        kExprI64Add => return c"kExprI64Add".as_ptr(),
        kExprI64Sub => return c"kExprI64Sub".as_ptr(),
        kExprI64Mul => return c"kExprI64Mul".as_ptr(),
        kExprI32Eqz => return c"kExprI32Eqz".as_ptr(),
        kExprI32Eq => return c"kExprI32Eq".as_ptr(),
        kExprI32Ne => return c"kExprI32Ne".as_ptr(),
        kExprI32LtS => return c"kExprI32LtS".as_ptr(),
        kExprI32LtU => return c"kExprI32LtU".as_ptr(),
        kExprI32GtS => return c"kExprI32GtS".as_ptr(),
        kExprI32GtU => return c"kExprI32GtU".as_ptr(),
        kExprI32LeS => return c"kExprI32LeS".as_ptr(),
        kExprI32LeU => return c"kExprI32LeU".as_ptr(),
        kExprI32GeS => return c"kExprI32GeS".as_ptr(),
        kExprI32GeU => return c"kExprI32GeU".as_ptr(),
        kExprI64Eqz => return c"kExprI64Eqz".as_ptr(),
        kExprI64Eq => return c"kExprI64Eq".as_ptr(),
        kExprI64Ne => return c"kExprI64Ne".as_ptr(),
        kExprI64LtS => return c"kExprI64LtS".as_ptr(),
        kExprI64LtU => return c"kExprI64LtU".as_ptr(),
        kExprI64GtS => return c"kExprI64GtS".as_ptr(),
        kExprI64GtU => return c"kExprI64GtU".as_ptr(),
        kExprI64LeS => return c"kExprI64LeS".as_ptr(),
        kExprI64LeU => return c"kExprI64LeU".as_ptr(),
        kExprI64GeS => return c"kExprI64GeS".as_ptr(),
        kExprI64GeU => return c"kExprI64GeU".as_ptr(),
        kExprF32Eq => return c"kExprF32Eq".as_ptr(),
        kExprF32Ne => return c"kExprF32Ne".as_ptr(),
        kExprF32Lt => return c"kExprF32Lt".as_ptr(),
        kExprF32Gt => return c"kExprF32Gt".as_ptr(),
        kExprF32Le => return c"kExprF32Le".as_ptr(),
        kExprF32Ge => return c"kExprF32Ge".as_ptr(),
        kExprF64Eq => return c"kExprF64Eq".as_ptr(),
        kExprF64Ne => return c"kExprF64Ne".as_ptr(),
        kExprF64Lt => return c"kExprF64Lt".as_ptr(),
        kExprF64Gt => return c"kExprF64Gt".as_ptr(),
        kExprF64Le => return c"kExprF64Le".as_ptr(),
        kExprF64Ge => return c"kExprF64Ge".as_ptr(),
        kExprI32Clz => return c"kExprI32Clz".as_ptr(),
        kExprI32Ctz => return c"kExprI32Ctz".as_ptr(),
        kExprI32Popcnt => return c"kExprI32Popcnt".as_ptr(),
        kExprI32DivS => return c"kExprI32DivS".as_ptr(),
        kExprI32DivU => return c"kExprI32DivU".as_ptr(),
        kExprI32RemS => return c"kExprI32RemS".as_ptr(),
        kExprI32RemU => return c"kExprI32RemU".as_ptr(),
        kExprI32And => return c"kExprI32And".as_ptr(),
        kExprI32Ior => return c"kExprI32Ior".as_ptr(),
        kExprI32Xor => return c"kExprI32Xor".as_ptr(),
        kExprI32Shl => return c"kExprI32Shl".as_ptr(),
        kExprI32ShrS => return c"kExprI32ShrS".as_ptr(),
        kExprI32ShrU => return c"kExprI32ShrU".as_ptr(),
        kExprI32Rol => return c"kExprI32Rol".as_ptr(),
        kExprI32Ror => return c"kExprI32Ror".as_ptr(),
        kExprI64Clz => return c"kExprI64Clz".as_ptr(),
        kExprI64Ctz => return c"kExprI64Ctz".as_ptr(),
        kExprI64Popcnt => return c"kExprI64Popcnt".as_ptr(),
        kExprI64DivS => return c"kExprI64DivS".as_ptr(),
        kExprI64DivU => return c"kExprI64DivU".as_ptr(),
        kExprI64RemS => return c"kExprI64RemS".as_ptr(),
        kExprI64RemU => return c"kExprI64RemU".as_ptr(),
        kExprI64And => return c"kExprI64And".as_ptr(),
        kExprI64Ior => return c"kExprI64Ior".as_ptr(),
        kExprI64Xor => return c"kExprI64Xor".as_ptr(),
        kExprI64Shl => return c"kExprI64Shl".as_ptr(),
        kExprI64ShrS => return c"kExprI64ShrS".as_ptr(),
        kExprI64ShrU => return c"kExprI64ShrU".as_ptr(),
        kExprI64Rol => return c"kExprI64Rol".as_ptr(),
        kExprI64Ror => return c"kExprI64Ror".as_ptr(),
        kExprF32Abs => return c"kExprF32Abs".as_ptr(),
        kExprF32Neg => return c"kExprF32Neg".as_ptr(),
        kExprF32Ceil => return c"kExprF32Ceil".as_ptr(),
        kExprF32Floor => return c"kExprF32Floor".as_ptr(),
        kExprF32Trunc => return c"kExprF32Trunc".as_ptr(),
        kExprF32NearestInt => return c"kExprF32NearestInt".as_ptr(),
        kExprF32Sqrt => return c"kExprF32Sqrt".as_ptr(),
        kExprF32Add => return c"kExprF32Add".as_ptr(),
        kExprF32Sub => return c"kExprF32Sub".as_ptr(),
        kExprF32Mul => return c"kExprF32Mul".as_ptr(),
        kExprF32Div => return c"kExprF32Div".as_ptr(),
        kExprF32Min => return c"kExprF32Min".as_ptr(),
        kExprF32Max => return c"kExprF32Max".as_ptr(),
        kExprF32CopySign => return c"kExprF32CopySign".as_ptr(),
        kExprF64Abs => return c"kExprF64Abs".as_ptr(),
        kExprF64Neg => return c"kExprF64Neg".as_ptr(),
        kExprF64Ceil => return c"kExprF64Ceil".as_ptr(),
        kExprF64Floor => return c"kExprF64Floor".as_ptr(),
        kExprF64Trunc => return c"kExprF64Trunc".as_ptr(),
        kExprF64NearestInt => return c"kExprF64NearestInt".as_ptr(),
        kExprF64Sqrt => return c"kExprF64Sqrt".as_ptr(),
        kExprF64Add => return c"kExprF64Add".as_ptr(),
        kExprF64Sub => return c"kExprF64Sub".as_ptr(),
        kExprF64Mul => return c"kExprF64Mul".as_ptr(),
        kExprF64Div => return c"kExprF64Div".as_ptr(),
        kExprF64Min => return c"kExprF64Min".as_ptr(),
        kExprF64Max => return c"kExprF64Max".as_ptr(),
        kExprF64CopySign => return c"kExprF64CopySign".as_ptr(),
        kExprI32ConvertI64 => return c"kExprI32ConvertI64".as_ptr(),
        kExprI32SConvertF32 => return c"kExprI32SConvertF32".as_ptr(),
        kExprI32UConvertF32 => return c"kExprI32UConvertF32".as_ptr(),
        kExprI32SConvertF64 => return c"kExprI32SConvertF64".as_ptr(),
        kExprI32UConvertF64 => return c"kExprI32UConvertF64".as_ptr(),
        kExprI64SConvertI32 => return c"kExprI64SConvertI32".as_ptr(),
        kExprI64UConvertI32 => return c"kExprI64UConvertI32".as_ptr(),
        kExprI64SConvertF32 => return c"kExprI64SConvertF32".as_ptr(),
        kExprI64UConvertF32 => return c"kExprI64UConvertF32".as_ptr(),
        kExprI64SConvertF64 => return c"kExprI64SConvertF64".as_ptr(),
        kExprI64UConvertF64 => return c"kExprI64UConvertF64".as_ptr(),
        kExprF32SConvertI32 => return c"kExprF32SConvertI32".as_ptr(),
        kExprF32UConvertI32 => return c"kExprF32UConvertI32".as_ptr(),
        kExprF32SConvertI64 => return c"kExprF32SConvertI64".as_ptr(),
        kExprF32UConvertI64 => return c"kExprF32UConvertI64".as_ptr(),
        kExprF32ConvertF64 => return c"kExprF32ConvertF64".as_ptr(),
        kExprF64SConvertI32 => return c"kExprF64SConvertI32".as_ptr(),
        kExprF64UConvertI32 => return c"kExprF64UConvertI32".as_ptr(),
        kExprF64SConvertI64 => return c"kExprF64SConvertI64".as_ptr(),
        kExprF64UConvertI64 => return c"kExprF64UConvertI64".as_ptr(),
        kExprF64ConvertF32 => return c"kExprF64ConvertF32".as_ptr(),
        kExprI32ReinterpretF32 => return c"kExprI32ReinterpretF32".as_ptr(),
        kExprI64ReinterpretF64 => return c"kExprI64ReinterpretF64".as_ptr(),
        kExprF32ReinterpretI32 => return c"kExprF32ReinterpretI32".as_ptr(),
        kExprF64ReinterpretI64 => return c"kExprF64ReinterpretI64".as_ptr(),
        kExprI32StoreMem => return c"kExprI32StoreMem".as_ptr(),
        kExprI64StoreMem => return c"kExprI64StoreMem".as_ptr(),
        kExprF32StoreMem => return c"kExprF32StoreMem".as_ptr(),
        kExprF64StoreMem => return c"kExprF64StoreMem".as_ptr(),
        kExprI32StoreMem8 => return c"kExprI32StoreMem8".as_ptr(),
        kExprI32StoreMem16 => return c"kExprI32StoreMem16".as_ptr(),
        kExprI64StoreMem8 => return c"kExprI64StoreMem8".as_ptr(),
        kExprI64StoreMem16 => return c"kExprI64StoreMem16".as_ptr(),
        kExprI64StoreMem32 => return c"kExprI64StoreMem32".as_ptr(),
        kExprF32StoreMemF16 => return c"kExprF32StoreMemF16".as_ptr(),
        kExprI32LoadMem => return c"kExprI32LoadMem".as_ptr(),
        kExprI64LoadMem => return c"kExprI64LoadMem".as_ptr(),
        kExprF32LoadMem => return c"kExprF32LoadMem".as_ptr(),
        kExprF64LoadMem => return c"kExprF64LoadMem".as_ptr(),
        kExprI32LoadMem8S => return c"kExprI32LoadMem8S".as_ptr(),
        kExprI32LoadMem8U => return c"kExprI32LoadMem8U".as_ptr(),
        kExprI32LoadMem16S => return c"kExprI32LoadMem16S".as_ptr(),
        kExprI32LoadMem16U => return c"kExprI32LoadMem16U".as_ptr(),
        kExprI64LoadMem8S => return c"kExprI64LoadMem8S".as_ptr(),
        kExprI64LoadMem8U => return c"kExprI64LoadMem8U".as_ptr(),
        kExprI64LoadMem16S => return c"kExprI64LoadMem16S".as_ptr(),
        kExprI64LoadMem16U => return c"kExprI64LoadMem16U".as_ptr(),
        kExprI64LoadMem32S => return c"kExprI64LoadMem32S".as_ptr(),
        kExprI64LoadMem32U => return c"kExprI64LoadMem32U".as_ptr(),
        kExprF32LoadMemF16 => return c"kExprF32LoadMemF16".as_ptr(),
        kExprMemorySize => return c"kExprMemorySize".as_ptr(),
        kExprMemoryGrow => return c"kExprMemoryGrow".as_ptr(),
        kExprI8x16Swizzle => return c"kExprI8x16Swizzle".as_ptr(),
        kExprI8x16Splat => return c"kExprI8x16Splat".as_ptr(),
        kExprI16x8Splat => return c"kExprI16x8Splat".as_ptr(),
        kExprI32x4Splat => return c"kExprI32x4Splat".as_ptr(),
        kExprI64x2Splat => return c"kExprI64x2Splat".as_ptr(),
        kExprF32x4Splat => return c"kExprF32x4Splat".as_ptr(),
        kExprF64x2Splat => return c"kExprF64x2Splat".as_ptr(),
        kExprI8x16Eq => return c"kExprI8x16Eq".as_ptr(),
        kExprI8x16Ne => return c"kExprI8x16Ne".as_ptr(),
        kExprI8x16LtS => return c"kExprI8x16LtS".as_ptr(),
        kExprI8x16LtU => return c"kExprI8x16LtU".as_ptr(),
        kExprI8x16GtS => return c"kExprI8x16GtS".as_ptr(),
        kExprI8x16GtU => return c"kExprI8x16GtU".as_ptr(),
        kExprI8x16LeS => return c"kExprI8x16LeS".as_ptr(),
        kExprI8x16LeU => return c"kExprI8x16LeU".as_ptr(),
        kExprI8x16GeS => return c"kExprI8x16GeS".as_ptr(),
        kExprI8x16GeU => return c"kExprI8x16GeU".as_ptr(),
        kExprI16x8Eq => return c"kExprI16x8Eq".as_ptr(),
        kExprI16x8Ne => return c"kExprI16x8Ne".as_ptr(),
        kExprI16x8LtS => return c"kExprI16x8LtS".as_ptr(),
        kExprI16x8LtU => return c"kExprI16x8LtU".as_ptr(),
        kExprI16x8GtS => return c"kExprI16x8GtS".as_ptr(),
        kExprI16x8GtU => return c"kExprI16x8GtU".as_ptr(),
        kExprI16x8LeS => return c"kExprI16x8LeS".as_ptr(),
        kExprI16x8LeU => return c"kExprI16x8LeU".as_ptr(),
        kExprI16x8GeS => return c"kExprI16x8GeS".as_ptr(),
        kExprI16x8GeU => return c"kExprI16x8GeU".as_ptr(),
        kExprI32x4Eq => return c"kExprI32x4Eq".as_ptr(),
        kExprI32x4Ne => return c"kExprI32x4Ne".as_ptr(),
        kExprI32x4LtS => return c"kExprI32x4LtS".as_ptr(),
        kExprI32x4LtU => return c"kExprI32x4LtU".as_ptr(),
        kExprI32x4GtS => return c"kExprI32x4GtS".as_ptr(),
        kExprI32x4GtU => return c"kExprI32x4GtU".as_ptr(),
        kExprI32x4LeS => return c"kExprI32x4LeS".as_ptr(),
        kExprI32x4LeU => return c"kExprI32x4LeU".as_ptr(),
        kExprI32x4GeS => return c"kExprI32x4GeS".as_ptr(),
        kExprI32x4GeU => return c"kExprI32x4GeU".as_ptr(),
        kExprF32x4Eq => return c"kExprF32x4Eq".as_ptr(),
        kExprF32x4Ne => return c"kExprF32x4Ne".as_ptr(),
        kExprF32x4Lt => return c"kExprF32x4Lt".as_ptr(),
        kExprF32x4Gt => return c"kExprF32x4Gt".as_ptr(),
        kExprF32x4Le => return c"kExprF32x4Le".as_ptr(),
        kExprF32x4Ge => return c"kExprF32x4Ge".as_ptr(),
        kExprF64x2Eq => return c"kExprF64x2Eq".as_ptr(),
        kExprF64x2Ne => return c"kExprF64x2Ne".as_ptr(),
        kExprF64x2Lt => return c"kExprF64x2Lt".as_ptr(),
        kExprF64x2Gt => return c"kExprF64x2Gt".as_ptr(),
        kExprF64x2Le => return c"kExprF64x2Le".as_ptr(),
        kExprF64x2Ge => return c"kExprF64x2Ge".as_ptr(),
        kExprS128Not => return c"kExprS128Not".as_ptr(),
        kExprS128And => return c"kExprS128And".as_ptr(),
        kExprS128AndNot => return c"kExprS128AndNot".as_ptr(),
        kExprS128Or => return c"kExprS128Or".as_ptr(),
        kExprS128Xor => return c"kExprS128Xor".as_ptr(),
        kExprS128Select => return c"kExprS128Select".as_ptr(),
        kExprV128AnyTrue => return c"kExprV128AnyTrue".as_ptr(),
        kExprF32x4DemoteF64x2Zero => return c"kExprF32x4DemoteF64x2Zero".as_ptr(),
        kExprF64x2PromoteLowF32x4 => return c"kExprF64x2PromoteLowF32x4".as_ptr(),
        kExprI8x16Abs => return c"kExprI8x16Abs".as_ptr(),
        kExprI8x16Neg => return c"kExprI8x16Neg".as_ptr(),
        kExprI8x16Popcnt => return c"kExprI8x16Popcnt".as_ptr(),
        kExprI8x16AllTrue => return c"kExprI8x16AllTrue".as_ptr(),
        kExprI8x16BitMask => return c"kExprI8x16BitMask".as_ptr(),
        kExprI8x16SConvertI16x8 => return c"kExprI8x16SConvertI16x8".as_ptr(),
        kExprI8x16UConvertI16x8 => return c"kExprI8x16UConvertI16x8".as_ptr(),
        kExprF32x4Ceil => return c"kExprF32x4Ceil".as_ptr(),
        kExprF32x4Floor => return c"kExprF32x4Floor".as_ptr(),
        kExprF32x4Trunc => return c"kExprF32x4Trunc".as_ptr(),
        kExprF32x4NearestInt => return c"kExprF32x4NearestInt".as_ptr(),
        kExprI8x16Shl => return c"kExprI8x16Shl".as_ptr(),
        kExprI8x16ShrS => return c"kExprI8x16ShrS".as_ptr(),
        kExprI8x16ShrU => return c"kExprI8x16ShrU".as_ptr(),
        kExprI8x16Add => return c"kExprI8x16Add".as_ptr(),
        kExprI8x16AddSatS => return c"kExprI8x16AddSatS".as_ptr(),
        kExprI8x16AddSatU => return c"kExprI8x16AddSatU".as_ptr(),
        kExprI8x16Sub => return c"kExprI8x16Sub".as_ptr(),
        kExprI8x16SubSatS => return c"kExprI8x16SubSatS".as_ptr(),
        kExprI8x16SubSatU => return c"kExprI8x16SubSatU".as_ptr(),
        kExprF64x2Ceil => return c"kExprF64x2Ceil".as_ptr(),
        kExprF64x2Floor => return c"kExprF64x2Floor".as_ptr(),
        kExprI8x16MinS => return c"kExprI8x16MinS".as_ptr(),
        kExprI8x16MinU => return c"kExprI8x16MinU".as_ptr(),
        kExprI8x16MaxS => return c"kExprI8x16MaxS".as_ptr(),
        kExprI8x16MaxU => return c"kExprI8x16MaxU".as_ptr(),
        kExprF64x2Trunc => return c"kExprF64x2Trunc".as_ptr(),
        kExprI8x16RoundingAverageU => return c"kExprI8x16RoundingAverageU".as_ptr(),
        kExprI16x8ExtAddPairwiseI8x16S => return c"kExprI16x8ExtAddPairwiseI8x16S".as_ptr(),
        kExprI16x8ExtAddPairwiseI8x16U => return c"kExprI16x8ExtAddPairwiseI8x16U".as_ptr(),
        kExprI32x4ExtAddPairwiseI16x8S => return c"kExprI32x4ExtAddPairwiseI16x8S".as_ptr(),
        kExprI32x4ExtAddPairwiseI16x8U => return c"kExprI32x4ExtAddPairwiseI16x8U".as_ptr(),
        kExprI16x8Abs => return c"kExprI16x8Abs".as_ptr(),
        kExprI16x8Neg => return c"kExprI16x8Neg".as_ptr(),
        kExprI16x8Q15MulRSatS => return c"kExprI16x8Q15MulRSatS".as_ptr(),
        kExprI16x8AllTrue => return c"kExprI16x8AllTrue".as_ptr(),
        kExprI16x8BitMask => return c"kExprI16x8BitMask".as_ptr(),
        kExprI16x8SConvertI32x4 => return c"kExprI16x8SConvertI32x4".as_ptr(),
        kExprI16x8UConvertI32x4 => return c"kExprI16x8UConvertI32x4".as_ptr(),
        kExprI16x8SConvertI8x16Low => return c"kExprI16x8SConvertI8x16Low".as_ptr(),
        kExprI16x8SConvertI8x16High => return c"kExprI16x8SConvertI8x16High".as_ptr(),
        kExprI16x8UConvertI8x16Low => return c"kExprI16x8UConvertI8x16Low".as_ptr(),
        kExprI16x8UConvertI8x16High => return c"kExprI16x8UConvertI8x16High".as_ptr(),
        kExprI16x8Shl => return c"kExprI16x8Shl".as_ptr(),
        kExprI16x8ShrS => return c"kExprI16x8ShrS".as_ptr(),
        kExprI16x8ShrU => return c"kExprI16x8ShrU".as_ptr(),
        kExprI16x8Add => return c"kExprI16x8Add".as_ptr(),
        kExprI16x8AddSatS => return c"kExprI16x8AddSatS".as_ptr(),
        kExprI16x8AddSatU => return c"kExprI16x8AddSatU".as_ptr(),
        kExprI16x8Sub => return c"kExprI16x8Sub".as_ptr(),
        kExprI16x8SubSatS => return c"kExprI16x8SubSatS".as_ptr(),
        kExprI16x8SubSatU => return c"kExprI16x8SubSatU".as_ptr(),
        kExprF64x2NearestInt => return c"kExprF64x2NearestInt".as_ptr(),
        kExprI16x8Mul => return c"kExprI16x8Mul".as_ptr(),
        kExprI16x8MinS => return c"kExprI16x8MinS".as_ptr(),
        kExprI16x8MinU => return c"kExprI16x8MinU".as_ptr(),
        kExprI16x8MaxS => return c"kExprI16x8MaxS".as_ptr(),
        kExprI16x8MaxU => return c"kExprI16x8MaxU".as_ptr(),
        kExprI16x8RoundingAverageU => return c"kExprI16x8RoundingAverageU".as_ptr(),
        kExprI16x8ExtMulLowI8x16S => return c"kExprI16x8ExtMulLowI8x16S".as_ptr(),
        kExprI16x8ExtMulHighI8x16S => return c"kExprI16x8ExtMulHighI8x16S".as_ptr(),
        kExprI16x8ExtMulLowI8x16U => return c"kExprI16x8ExtMulLowI8x16U".as_ptr(),
        kExprI16x8ExtMulHighI8x16U => return c"kExprI16x8ExtMulHighI8x16U".as_ptr(),
        kExprI32x4Abs => return c"kExprI32x4Abs".as_ptr(),
        kExprI32x4Neg => return c"kExprI32x4Neg".as_ptr(),
        kExprI32x4AllTrue => return c"kExprI32x4AllTrue".as_ptr(),
        kExprI32x4BitMask => return c"kExprI32x4BitMask".as_ptr(),
        kExprI32x4SConvertI16x8Low => return c"kExprI32x4SConvertI16x8Low".as_ptr(),
        kExprI32x4SConvertI16x8High => return c"kExprI32x4SConvertI16x8High".as_ptr(),
        kExprI32x4UConvertI16x8Low => return c"kExprI32x4UConvertI16x8Low".as_ptr(),
        kExprI32x4UConvertI16x8High => return c"kExprI32x4UConvertI16x8High".as_ptr(),
        kExprI32x4Shl => return c"kExprI32x4Shl".as_ptr(),
        kExprI32x4ShrS => return c"kExprI32x4ShrS".as_ptr(),
        kExprI32x4ShrU => return c"kExprI32x4ShrU".as_ptr(),
        kExprI32x4Add => return c"kExprI32x4Add".as_ptr(),
        kExprI32x4Sub => return c"kExprI32x4Sub".as_ptr(),
        kExprI32x4Mul => return c"kExprI32x4Mul".as_ptr(),
        kExprI32x4MinS => return c"kExprI32x4MinS".as_ptr(),
        kExprI32x4MinU => return c"kExprI32x4MinU".as_ptr(),
        kExprI32x4MaxS => return c"kExprI32x4MaxS".as_ptr(),
        kExprI32x4MaxU => return c"kExprI32x4MaxU".as_ptr(),
        kExprI32x4DotI16x8S => return c"kExprI32x4DotI16x8S".as_ptr(),
        kExprI32x4ExtMulLowI16x8S => return c"kExprI32x4ExtMulLowI16x8S".as_ptr(),
        kExprI32x4ExtMulHighI16x8S => return c"kExprI32x4ExtMulHighI16x8S".as_ptr(),
        kExprI32x4ExtMulLowI16x8U => return c"kExprI32x4ExtMulLowI16x8U".as_ptr(),
        kExprI32x4ExtMulHighI16x8U => return c"kExprI32x4ExtMulHighI16x8U".as_ptr(),
        kExprI64x2Abs => return c"kExprI64x2Abs".as_ptr(),
        kExprI64x2Neg => return c"kExprI64x2Neg".as_ptr(),
        kExprI64x2AllTrue => return c"kExprI64x2AllTrue".as_ptr(),
        kExprI64x2BitMask => return c"kExprI64x2BitMask".as_ptr(),
        kExprI64x2SConvertI32x4Low => return c"kExprI64x2SConvertI32x4Low".as_ptr(),
        kExprI64x2SConvertI32x4High => return c"kExprI64x2SConvertI32x4High".as_ptr(),
        kExprI64x2UConvertI32x4Low => return c"kExprI64x2UConvertI32x4Low".as_ptr(),
        kExprI64x2UConvertI32x4High => return c"kExprI64x2UConvertI32x4High".as_ptr(),
        kExprI64x2Shl => return c"kExprI64x2Shl".as_ptr(),
        kExprI64x2ShrS => return c"kExprI64x2ShrS".as_ptr(),
        kExprI64x2ShrU => return c"kExprI64x2ShrU".as_ptr(),
        kExprI64x2Add => return c"kExprI64x2Add".as_ptr(),
        kExprI64x2Sub => return c"kExprI64x2Sub".as_ptr(),
        kExprI64x2Mul => return c"kExprI64x2Mul".as_ptr(),
        kExprI64x2Eq => return c"kExprI64x2Eq".as_ptr(),
        kExprI64x2Ne => return c"kExprI64x2Ne".as_ptr(),
        kExprI64x2LtS => return c"kExprI64x2LtS".as_ptr(),
        kExprI64x2GtS => return c"kExprI64x2GtS".as_ptr(),
        kExprI64x2LeS => return c"kExprI64x2LeS".as_ptr(),
        kExprI64x2GeS => return c"kExprI64x2GeS".as_ptr(),
        kExprI64x2ExtMulLowI32x4S => return c"kExprI64x2ExtMulLowI32x4S".as_ptr(),
        kExprI64x2ExtMulHighI32x4S => return c"kExprI64x2ExtMulHighI32x4S".as_ptr(),
        kExprI64x2ExtMulLowI32x4U => return c"kExprI64x2ExtMulLowI32x4U".as_ptr(),
        kExprI64x2ExtMulHighI32x4U => return c"kExprI64x2ExtMulHighI32x4U".as_ptr(),
        kExprF32x4Abs => return c"kExprF32x4Abs".as_ptr(),
        kExprF32x4Neg => return c"kExprF32x4Neg".as_ptr(),
        kExprF32x4Sqrt => return c"kExprF32x4Sqrt".as_ptr(),
        kExprF32x4Add => return c"kExprF32x4Add".as_ptr(),
        kExprF32x4Sub => return c"kExprF32x4Sub".as_ptr(),
        kExprF32x4Mul => return c"kExprF32x4Mul".as_ptr(),
        kExprF32x4Div => return c"kExprF32x4Div".as_ptr(),
        kExprF32x4Min => return c"kExprF32x4Min".as_ptr(),
        kExprF32x4Max => return c"kExprF32x4Max".as_ptr(),
        kExprF32x4Pmin => return c"kExprF32x4Pmin".as_ptr(),
        kExprF32x4Pmax => return c"kExprF32x4Pmax".as_ptr(),
        kExprF64x2Abs => return c"kExprF64x2Abs".as_ptr(),
        kExprF64x2Neg => return c"kExprF64x2Neg".as_ptr(),
        kExprF64x2Sqrt => return c"kExprF64x2Sqrt".as_ptr(),
        kExprF64x2Add => return c"kExprF64x2Add".as_ptr(),
        kExprF64x2Sub => return c"kExprF64x2Sub".as_ptr(),
        kExprF64x2Mul => return c"kExprF64x2Mul".as_ptr(),
        kExprF64x2Div => return c"kExprF64x2Div".as_ptr(),
        kExprF64x2Min => return c"kExprF64x2Min".as_ptr(),
        kExprF64x2Max => return c"kExprF64x2Max".as_ptr(),
        kExprF64x2Pmin => return c"kExprF64x2Pmin".as_ptr(),
        kExprF64x2Pmax => return c"kExprF64x2Pmax".as_ptr(),
        kExprI32x4SConvertF32x4 => return c"kExprI32x4SConvertF32x4".as_ptr(),
        kExprI32x4UConvertF32x4 => return c"kExprI32x4UConvertF32x4".as_ptr(),
        kExprF32x4SConvertI32x4 => return c"kExprF32x4SConvertI32x4".as_ptr(),
        kExprF32x4UConvertI32x4 => return c"kExprF32x4UConvertI32x4".as_ptr(),
        kExprI32x4TruncSatF64x2SZero => return c"kExprI32x4TruncSatF64x2SZero".as_ptr(),
        kExprI32x4TruncSatF64x2UZero => return c"kExprI32x4TruncSatF64x2UZero".as_ptr(),
        kExprF64x2ConvertLowI32x4S => return c"kExprF64x2ConvertLowI32x4S".as_ptr(),
        kExprF64x2ConvertLowI32x4U => return c"kExprF64x2ConvertLowI32x4U".as_ptr(),
        kExprI8x16RelaxedSwizzle => return c"kExprI8x16RelaxedSwizzle".as_ptr(),
        kExprI32x4RelaxedTruncF32x4S => return c"kExprI32x4RelaxedTruncF32x4S".as_ptr(),
        kExprI32x4RelaxedTruncF32x4U => return c"kExprI32x4RelaxedTruncF32x4U".as_ptr(),
        kExprI32x4RelaxedTruncF64x2SZero => return c"kExprI32x4RelaxedTruncF64x2SZero".as_ptr(),
        kExprI32x4RelaxedTruncF64x2UZero => return c"kExprI32x4RelaxedTruncF64x2UZero".as_ptr(),
        kExprF32x4Qfma => return c"kExprF32x4Qfma".as_ptr(),
        kExprF32x4Qfms => return c"kExprF32x4Qfms".as_ptr(),
        kExprF64x2Qfma => return c"kExprF64x2Qfma".as_ptr(),
        kExprF64x2Qfms => return c"kExprF64x2Qfms".as_ptr(),
        kExprI8x16RelaxedLaneSelect => return c"kExprI8x16RelaxedLaneSelect".as_ptr(),
        kExprI16x8RelaxedLaneSelect => return c"kExprI16x8RelaxedLaneSelect".as_ptr(),
        kExprI32x4RelaxedLaneSelect => return c"kExprI32x4RelaxedLaneSelect".as_ptr(),
        kExprI64x2RelaxedLaneSelect => return c"kExprI64x2RelaxedLaneSelect".as_ptr(),
        kExprF32x4RelaxedMin => return c"kExprF32x4RelaxedMin".as_ptr(),
        kExprF32x4RelaxedMax => return c"kExprF32x4RelaxedMax".as_ptr(),
        kExprF64x2RelaxedMin => return c"kExprF64x2RelaxedMin".as_ptr(),
        kExprF64x2RelaxedMax => return c"kExprF64x2RelaxedMax".as_ptr(),
        kExprI16x8RelaxedQ15MulRS => return c"kExprI16x8RelaxedQ15MulRS".as_ptr(),
        kExprI16x8DotI8x16I7x16S => return c"kExprI16x8DotI8x16I7x16S".as_ptr(),
        kExprI32x4DotI8x16I7x16AddS => return c"kExprI32x4DotI8x16I7x16AddS".as_ptr(),
        kExprF16x8Splat => return c"kExprF16x8Splat".as_ptr(),
        kExprF16x8Abs => return c"kExprF16x8Abs".as_ptr(),
        kExprF16x8Neg => return c"kExprF16x8Neg".as_ptr(),
        kExprF16x8Sqrt => return c"kExprF16x8Sqrt".as_ptr(),
        kExprF16x8Ceil => return c"kExprF16x8Ceil".as_ptr(),
        kExprF16x8Floor => return c"kExprF16x8Floor".as_ptr(),
        kExprF16x8Trunc => return c"kExprF16x8Trunc".as_ptr(),
        kExprF16x8NearestInt => return c"kExprF16x8NearestInt".as_ptr(),
        kExprF16x8Eq => return c"kExprF16x8Eq".as_ptr(),
        kExprF16x8Ne => return c"kExprF16x8Ne".as_ptr(),
        kExprF16x8Lt => return c"kExprF16x8Lt".as_ptr(),
        kExprF16x8Gt => return c"kExprF16x8Gt".as_ptr(),
        kExprF16x8Le => return c"kExprF16x8Le".as_ptr(),
        kExprF16x8Ge => return c"kExprF16x8Ge".as_ptr(),
        kExprF16x8Add => return c"kExprF16x8Add".as_ptr(),
        kExprF16x8Sub => return c"kExprF16x8Sub".as_ptr(),
        kExprF16x8Mul => return c"kExprF16x8Mul".as_ptr(),
        kExprF16x8Div => return c"kExprF16x8Div".as_ptr(),
        kExprF16x8Min => return c"kExprF16x8Min".as_ptr(),
        kExprF16x8Max => return c"kExprF16x8Max".as_ptr(),
        kExprF16x8Pmin => return c"kExprF16x8Pmin".as_ptr(),
        kExprF16x8Pmax => return c"kExprF16x8Pmax".as_ptr(),
        kExprI16x8SConvertF16x8 => return c"kExprI16x8SConvertF16x8".as_ptr(),
        kExprI16x8UConvertF16x8 => return c"kExprI16x8UConvertF16x8".as_ptr(),
        kExprF16x8SConvertI16x8 => return c"kExprF16x8SConvertI16x8".as_ptr(),
        kExprF16x8UConvertI16x8 => return c"kExprF16x8UConvertI16x8".as_ptr(),
        kExprF16x8DemoteF32x4Zero => return c"kExprF16x8DemoteF32x4Zero".as_ptr(),
        kExprF16x8DemoteF64x2Zero => return c"kExprF16x8DemoteF64x2Zero".as_ptr(),
        kExprF32x4PromoteLowF16x8 => return c"kExprF32x4PromoteLowF16x8".as_ptr(),
        kExprF16x8Qfma => return c"kExprF16x8Qfma".as_ptr(),
        kExprF16x8Qfms => return c"kExprF16x8Qfms".as_ptr(),
        kExprI8x16ExtractLaneS => return c"kExprI8x16ExtractLaneS".as_ptr(),
        kExprI8x16ExtractLaneU => return c"kExprI8x16ExtractLaneU".as_ptr(),
        kExprI16x8ExtractLaneS => return c"kExprI16x8ExtractLaneS".as_ptr(),
        kExprI16x8ExtractLaneU => return c"kExprI16x8ExtractLaneU".as_ptr(),
        kExprI32x4ExtractLane => return c"kExprI32x4ExtractLane".as_ptr(),
        kExprI64x2ExtractLane => return c"kExprI64x2ExtractLane".as_ptr(),
        kExprF32x4ExtractLane => return c"kExprF32x4ExtractLane".as_ptr(),
        kExprF64x2ExtractLane => return c"kExprF64x2ExtractLane".as_ptr(),
        kExprF16x8ExtractLane => return c"kExprF16x8ExtractLane".as_ptr(),
        kExprI8x16ReplaceLane => return c"kExprI8x16ReplaceLane".as_ptr(),
        kExprI16x8ReplaceLane => return c"kExprI16x8ReplaceLane".as_ptr(),
        kExprI32x4ReplaceLane => return c"kExprI32x4ReplaceLane".as_ptr(),
        kExprI64x2ReplaceLane => return c"kExprI64x2ReplaceLane".as_ptr(),
        kExprF32x4ReplaceLane => return c"kExprF32x4ReplaceLane".as_ptr(),
        kExprF64x2ReplaceLane => return c"kExprF64x2ReplaceLane".as_ptr(),
        kExprF16x8ReplaceLane => return c"kExprF16x8ReplaceLane".as_ptr(),
        kExprI8x16Shuffle => return c"kExprI8x16Shuffle".as_ptr(),
        kExprS128LoadMem => return c"kExprS128LoadMem".as_ptr(),
        kExprS128Load8x8S => return c"kExprS128Load8x8S".as_ptr(),
        kExprS128Load8x8U => return c"kExprS128Load8x8U".as_ptr(),
        kExprS128Load16x4S => return c"kExprS128Load16x4S".as_ptr(),
        kExprS128Load16x4U => return c"kExprS128Load16x4U".as_ptr(),
        kExprS128Load32x2S => return c"kExprS128Load32x2S".as_ptr(),
        kExprS128Load32x2U => return c"kExprS128Load32x2U".as_ptr(),
        kExprS128Load8Splat => return c"kExprS128Load8Splat".as_ptr(),
        kExprS128Load16Splat => return c"kExprS128Load16Splat".as_ptr(),
        kExprS128Load32Splat => return c"kExprS128Load32Splat".as_ptr(),
        kExprS128Load64Splat => return c"kExprS128Load64Splat".as_ptr(),
        kExprS128StoreMem => return c"kExprS128StoreMem".as_ptr(),
        kExprS128Load32Zero => return c"kExprS128Load32Zero".as_ptr(),
        kExprS128Load64Zero => return c"kExprS128Load64Zero".as_ptr(),
        kExprS128Load8Lane => return c"kExprS128Load8Lane".as_ptr(),
        kExprS128Load16Lane => return c"kExprS128Load16Lane".as_ptr(),
        kExprS128Load32Lane => return c"kExprS128Load32Lane".as_ptr(),
        kExprS128Load64Lane => return c"kExprS128Load64Lane".as_ptr(),
        kExprS128Store8Lane => return c"kExprS128Store8Lane".as_ptr(),
        kExprS128Store16Lane => return c"kExprS128Store16Lane".as_ptr(),
        kExprS128Store32Lane => return c"kExprS128Store32Lane".as_ptr(),
        kExprS128Store64Lane => return c"kExprS128Store64Lane".as_ptr(),
        kExprS128Const => return c"kExprS128Const".as_ptr(),
        kExprAtomicNotify => return c"kExprAtomicNotify".as_ptr(),
        kExprI32AtomicWait => return c"kExprI32AtomicWait".as_ptr(),
        kExprI64AtomicWait => return c"kExprI64AtomicWait".as_ptr(),
        kExprI32AtomicLoad => return c"kExprI32AtomicLoad".as_ptr(),
        kExprI64AtomicLoad => return c"kExprI64AtomicLoad".as_ptr(),
        kExprI32AtomicLoad8U => return c"kExprI32AtomicLoad8U".as_ptr(),
        kExprI32AtomicLoad16U => return c"kExprI32AtomicLoad16U".as_ptr(),
        kExprI64AtomicLoad8U => return c"kExprI64AtomicLoad8U".as_ptr(),
        kExprI64AtomicLoad16U => return c"kExprI64AtomicLoad16U".as_ptr(),
        kExprI64AtomicLoad32U => return c"kExprI64AtomicLoad32U".as_ptr(),
        kExprI32AtomicStore => return c"kExprI32AtomicStore".as_ptr(),
        kExprI64AtomicStore => return c"kExprI64AtomicStore".as_ptr(),
        kExprI32AtomicStore8U => return c"kExprI32AtomicStore8U".as_ptr(),
        kExprI32AtomicStore16U => return c"kExprI32AtomicStore16U".as_ptr(),
        kExprI64AtomicStore8U => return c"kExprI64AtomicStore8U".as_ptr(),
        kExprI64AtomicStore16U => return c"kExprI64AtomicStore16U".as_ptr(),
        kExprI64AtomicStore32U => return c"kExprI64AtomicStore32U".as_ptr(),
        kExprI32AtomicAdd => return c"kExprI32AtomicAdd".as_ptr(),
        kExprI64AtomicAdd => return c"kExprI64AtomicAdd".as_ptr(),
        kExprI32AtomicAdd8U => return c"kExprI32AtomicAdd8U".as_ptr(),
        kExprI32AtomicAdd16U => return c"kExprI32AtomicAdd16U".as_ptr(),
        kExprI64AtomicAdd8U => return c"kExprI64AtomicAdd8U".as_ptr(),
        kExprI64AtomicAdd16U => return c"kExprI64AtomicAdd16U".as_ptr(),
        kExprI64AtomicAdd32U => return c"kExprI64AtomicAdd32U".as_ptr(),
        kExprI32AtomicSub => return c"kExprI32AtomicSub".as_ptr(),
        kExprI64AtomicSub => return c"kExprI64AtomicSub".as_ptr(),
        kExprI32AtomicSub8U => return c"kExprI32AtomicSub8U".as_ptr(),
        kExprI32AtomicSub16U => return c"kExprI32AtomicSub16U".as_ptr(),
        kExprI64AtomicSub8U => return c"kExprI64AtomicSub8U".as_ptr(),
        kExprI64AtomicSub16U => return c"kExprI64AtomicSub16U".as_ptr(),
        kExprI64AtomicSub32U => return c"kExprI64AtomicSub32U".as_ptr(),
        kExprI32AtomicAnd => return c"kExprI32AtomicAnd".as_ptr(),
        kExprI64AtomicAnd => return c"kExprI64AtomicAnd".as_ptr(),
        kExprI32AtomicAnd8U => return c"kExprI32AtomicAnd8U".as_ptr(),
        kExprI32AtomicAnd16U => return c"kExprI32AtomicAnd16U".as_ptr(),
        kExprI64AtomicAnd8U => return c"kExprI64AtomicAnd8U".as_ptr(),
        kExprI64AtomicAnd16U => return c"kExprI64AtomicAnd16U".as_ptr(),
        kExprI64AtomicAnd32U => return c"kExprI64AtomicAnd32U".as_ptr(),
        kExprI32AtomicOr => return c"kExprI32AtomicOr".as_ptr(),
        kExprI64AtomicOr => return c"kExprI64AtomicOr".as_ptr(),
        kExprI32AtomicOr8U => return c"kExprI32AtomicOr8U".as_ptr(),
        kExprI32AtomicOr16U => return c"kExprI32AtomicOr16U".as_ptr(),
        kExprI64AtomicOr8U => return c"kExprI64AtomicOr8U".as_ptr(),
        kExprI64AtomicOr16U => return c"kExprI64AtomicOr16U".as_ptr(),
        kExprI64AtomicOr32U => return c"kExprI64AtomicOr32U".as_ptr(),
        kExprI32AtomicXor => return c"kExprI32AtomicXor".as_ptr(),
        kExprI64AtomicXor => return c"kExprI64AtomicXor".as_ptr(),
        kExprI32AtomicXor8U => return c"kExprI32AtomicXor8U".as_ptr(),
        kExprI32AtomicXor16U => return c"kExprI32AtomicXor16U".as_ptr(),
        kExprI64AtomicXor8U => return c"kExprI64AtomicXor8U".as_ptr(),
        kExprI64AtomicXor16U => return c"kExprI64AtomicXor16U".as_ptr(),
        kExprI64AtomicXor32U => return c"kExprI64AtomicXor32U".as_ptr(),
        kExprI32AtomicExchange => return c"kExprI32AtomicExchange".as_ptr(),
        kExprI64AtomicExchange => return c"kExprI64AtomicExchange".as_ptr(),
        kExprI32AtomicExchange8U => return c"kExprI32AtomicExchange8U".as_ptr(),
        kExprI32AtomicExchange16U => return c"kExprI32AtomicExchange16U".as_ptr(),
        kExprI64AtomicExchange8U => return c"kExprI64AtomicExchange8U".as_ptr(),
        kExprI64AtomicExchange16U => return c"kExprI64AtomicExchange16U".as_ptr(),
        kExprI64AtomicExchange32U => return c"kExprI64AtomicExchange32U".as_ptr(),
        kExprI32AtomicCompareExchange => return c"kExprI32AtomicCompareExchange".as_ptr(),
        kExprI64AtomicCompareExchange => return c"kExprI64AtomicCompareExchange".as_ptr(),
        kExprI32AtomicCompareExchange8U => return c"kExprI32AtomicCompareExchange8U".as_ptr(),
        kExprI32AtomicCompareExchange16U => return c"kExprI32AtomicCompareExchange16U".as_ptr(),
        kExprI64AtomicCompareExchange8U => return c"kExprI64AtomicCompareExchange8U".as_ptr(),
        kExprI64AtomicCompareExchange16U => return c"kExprI64AtomicCompareExchange16U".as_ptr(),
        kExprI64AtomicCompareExchange32U => return c"kExprI64AtomicCompareExchange32U".as_ptr(),
        kExprAtomicFence => return c"kExprAtomicFence".as_ptr(),
        kExprI32SConvertSatF32 => return c"kExprI32SConvertSatF32".as_ptr(),
        kExprI32UConvertSatF32 => return c"kExprI32UConvertSatF32".as_ptr(),
        kExprI32SConvertSatF64 => return c"kExprI32SConvertSatF64".as_ptr(),
        kExprI32UConvertSatF64 => return c"kExprI32UConvertSatF64".as_ptr(),
        kExprI64SConvertSatF32 => return c"kExprI64SConvertSatF32".as_ptr(),
        kExprI64UConvertSatF32 => return c"kExprI64UConvertSatF32".as_ptr(),
        kExprI64SConvertSatF64 => return c"kExprI64SConvertSatF64".as_ptr(),
        kExprI64UConvertSatF64 => return c"kExprI64UConvertSatF64".as_ptr(),
        kExprDataDrop => return c"kExprDataDrop".as_ptr(),
        kExprTableInit => return c"kExprTableInit".as_ptr(),
        kExprElemDrop => return c"kExprElemDrop".as_ptr(),
        kExprTableCopy => return c"kExprTableCopy".as_ptr(),
        kExprTableSize => return c"kExprTableSize".as_ptr(),
        kExprI64Add128 => return c"kExprI64Add128".as_ptr(),
        kExprI64Sub128 => return c"kExprI64Sub128".as_ptr(),
        kExprI64MulWideS => return c"kExprI64MulWideS".as_ptr(),
        kExprI64MulWideU => return c"kExprI64MulWideU".as_ptr(),
        kExprMemoryInit => return c"kExprMemoryInit".as_ptr(),
        kExprMemoryCopy => return c"kExprMemoryCopy".as_ptr(),
        kExprMemoryFill => return c"kExprMemoryFill".as_ptr(),
        kExprTableGrow => return c"kExprTableGrow".as_ptr(),
        kExprTableFill => return c"kExprTableFill".as_ptr(),
        kExprStructNew => return c"kExprStructNew".as_ptr(),
        kExprStructNewDefault => return c"kExprStructNewDefault".as_ptr(),
        kExprStructGet => return c"kExprStructGet".as_ptr(),
        kExprStructGetS => return c"kExprStructGetS".as_ptr(),
        kExprStructGetU => return c"kExprStructGetU".as_ptr(),
        kExprStructSet => return c"kExprStructSet".as_ptr(),
        kExprArrayNew => return c"kExprArrayNew".as_ptr(),
        kExprArrayNewDefault => return c"kExprArrayNewDefault".as_ptr(),
        kExprArrayNewFixed => return c"kExprArrayNewFixed".as_ptr(),
        kExprArrayNewData => return c"kExprArrayNewData".as_ptr(),
        kExprArrayNewElem => return c"kExprArrayNewElem".as_ptr(),
        kExprArrayGet => return c"kExprArrayGet".as_ptr(),
        kExprArrayGetS => return c"kExprArrayGetS".as_ptr(),
        kExprArrayGetU => return c"kExprArrayGetU".as_ptr(),
        kExprArraySet => return c"kExprArraySet".as_ptr(),
        kExprArrayLen => return c"kExprArrayLen".as_ptr(),
        kExprArrayFill => return c"kExprArrayFill".as_ptr(),
        kExprArrayCopy => return c"kExprArrayCopy".as_ptr(),
        kExprArrayInitData => return c"kExprArrayInitData".as_ptr(),
        kExprArrayInitElem => return c"kExprArrayInitElem".as_ptr(),
        kExprRefTest => return c"kExprRefTest".as_ptr(),
        kExprRefTestNull => return c"kExprRefTestNull".as_ptr(),
        kExprRefCast => return c"kExprRefCast".as_ptr(),
        kExprRefCastNull => return c"kExprRefCastNull".as_ptr(),
        kExprBrOnCast => return c"kExprBrOnCast".as_ptr(),
        kExprBrOnCastFail => return c"kExprBrOnCastFail".as_ptr(),
        kExprAnyConvertExtern => return c"kExprAnyConvertExtern".as_ptr(),
        kExprExternConvertAny => return c"kExprExternConvertAny".as_ptr(),
        kExprRefI31 => return c"kExprRefI31".as_ptr(),
        kExprI31GetS => return c"kExprI31GetS".as_ptr(),
        kExprI31GetU => return c"kExprI31GetU".as_ptr(),
        kExprRefI31Shared => return c"kExprRefI31Shared".as_ptr(),
        kExprStructNewDesc => return c"kExprStructNewDesc".as_ptr(),
        kExprStructNewDefaultDesc => return c"kExprStructNewDefaultDesc".as_ptr(),
        kExprRefGetDesc => return c"kExprRefGetDesc".as_ptr(),
        kExprRefCastDescEq => return c"kExprRefCastDescEq".as_ptr(),
        kExprRefCastDescEqNull => return c"kExprRefCastDescEqNull".as_ptr(),
        kExprBrOnCastDescEq => return c"kExprBrOnCastDescEq".as_ptr(),
        kExprBrOnCastDescEqFail => return c"kExprBrOnCastDescEqFail".as_ptr(),
        kExprRefCastNop => return c"kExprRefCastNop".as_ptr(),
        kExprStringNewUtf8 => return c"kExprStringNewUtf8".as_ptr(),
        kExprStringNewWtf16 => return c"kExprStringNewWtf16".as_ptr(),
        kExprStringConst => return c"kExprStringConst".as_ptr(),
        kExprStringMeasureUtf8 => return c"kExprStringMeasureUtf8".as_ptr(),
        kExprStringMeasureWtf8 => return c"kExprStringMeasureWtf8".as_ptr(),
        kExprStringMeasureWtf16 => return c"kExprStringMeasureWtf16".as_ptr(),
        kExprStringEncodeUtf8 => return c"kExprStringEncodeUtf8".as_ptr(),
        kExprStringEncodeWtf16 => return c"kExprStringEncodeWtf16".as_ptr(),
        kExprStringConcat => return c"kExprStringConcat".as_ptr(),
        kExprStringEq => return c"kExprStringEq".as_ptr(),
        kExprStringIsUSVSequence => return c"kExprStringIsUSVSequence".as_ptr(),
        kExprStringNewLossyUtf8 => return c"kExprStringNewLossyUtf8".as_ptr(),
        kExprStringNewWtf8 => return c"kExprStringNewWtf8".as_ptr(),
        kExprStringEncodeLossyUtf8 => return c"kExprStringEncodeLossyUtf8".as_ptr(),
        kExprStringEncodeWtf8 => return c"kExprStringEncodeWtf8".as_ptr(),
        kExprStringNewUtf8Try => return c"kExprStringNewUtf8Try".as_ptr(),
        kExprStringAsWtf8 => return c"kExprStringAsWtf8".as_ptr(),
        kExprStringViewWtf8Advance => return c"kExprStringViewWtf8Advance".as_ptr(),
        kExprStringViewWtf8EncodeUtf8 => return c"kExprStringViewWtf8EncodeUtf8".as_ptr(),
        kExprStringViewWtf8Slice => return c"kExprStringViewWtf8Slice".as_ptr(),
        kExprStringViewWtf8EncodeLossyUtf8 => return c"kExprStringViewWtf8EncodeLossyUtf8".as_ptr(),
        kExprStringViewWtf8EncodeWtf8 => return c"kExprStringViewWtf8EncodeWtf8".as_ptr(),
        kExprStringAsWtf16 => return c"kExprStringAsWtf16".as_ptr(),
        kExprStringViewWtf16Length => return c"kExprStringViewWtf16Length".as_ptr(),
        kExprStringViewWtf16GetCodeunit => return c"kExprStringViewWtf16GetCodeunit".as_ptr(),
        kExprStringViewWtf16Encode => return c"kExprStringViewWtf16Encode".as_ptr(),
        kExprStringViewWtf16Slice => return c"kExprStringViewWtf16Slice".as_ptr(),
        kExprStringAsIter => return c"kExprStringAsIter".as_ptr(),
        kExprStringViewIterNext => return c"kExprStringViewIterNext".as_ptr(),
        kExprStringViewIterAdvance => return c"kExprStringViewIterAdvance".as_ptr(),
        kExprStringViewIterRewind => return c"kExprStringViewIterRewind".as_ptr(),
        kExprStringViewIterSlice => return c"kExprStringViewIterSlice".as_ptr(),
        kExprStringCompare => return c"kExprStringCompare".as_ptr(),
        kExprStringFromCodePoint => return c"kExprStringFromCodePoint".as_ptr(),
        kExprStringHash => return c"kExprStringHash".as_ptr(),
        kExprStringNewUtf8Array => return c"kExprStringNewUtf8Array".as_ptr(),
        kExprStringNewWtf16Array => return c"kExprStringNewWtf16Array".as_ptr(),
        kExprStringEncodeUtf8Array => return c"kExprStringEncodeUtf8Array".as_ptr(),
        kExprStringEncodeWtf16Array => return c"kExprStringEncodeWtf16Array".as_ptr(),
        kExprStringNewLossyUtf8Array => return c"kExprStringNewLossyUtf8Array".as_ptr(),
        kExprStringNewWtf8Array => return c"kExprStringNewWtf8Array".as_ptr(),
        kExprStringEncodeLossyUtf8Array => return c"kExprStringEncodeLossyUtf8Array".as_ptr(),
        kExprStringEncodeWtf8Array => return c"kExprStringEncodeWtf8Array".as_ptr(),
        kExprStringNewUtf8ArrayTry => return c"kExprStringNewUtf8ArrayTry".as_ptr(),
        kExprPause => return c"kExprPause".as_ptr(),
        kExprStructWait => return c"kExprStructWait".as_ptr(),
        kExprWaitqueueNotify => return c"kExprWaitqueueNotify".as_ptr(),
        kExprWaitqueueNew => return c"kExprWaitqueueNew".as_ptr(),
        kExprArrayWait => return c"kExprArrayWait".as_ptr(),
        kExprPublish => return c"kExprPublish".as_ptr(),
        kExprStructAtomicGet => return c"kExprStructAtomicGet".as_ptr(),
        kExprStructAtomicGetS => return c"kExprStructAtomicGetS".as_ptr(),
        kExprStructAtomicGetU => return c"kExprStructAtomicGetU".as_ptr(),
        kExprStructAtomicSet => return c"kExprStructAtomicSet".as_ptr(),
        kExprStructAtomicAdd => return c"kExprStructAtomicAdd".as_ptr(),
        kExprStructAtomicSub => return c"kExprStructAtomicSub".as_ptr(),
        kExprStructAtomicAnd => return c"kExprStructAtomicAnd".as_ptr(),
        kExprStructAtomicOr => return c"kExprStructAtomicOr".as_ptr(),
        kExprStructAtomicXor => return c"kExprStructAtomicXor".as_ptr(),
        kExprStructAtomicExchange => return c"kExprStructAtomicExchange".as_ptr(),
        kExprStructAtomicCompareExchange => return c"kExprStructAtomicCompareExchange".as_ptr(),
        kExprArrayAtomicGet => return c"kExprArrayAtomicGet".as_ptr(),
        kExprArrayAtomicGetS => return c"kExprArrayAtomicGetS".as_ptr(),
        kExprArrayAtomicGetU => return c"kExprArrayAtomicGetU".as_ptr(),
        kExprArrayAtomicSet => return c"kExprArrayAtomicSet".as_ptr(),
        kExprArrayAtomicAdd => return c"kExprArrayAtomicAdd".as_ptr(),
        kExprArrayAtomicSub => return c"kExprArrayAtomicSub".as_ptr(),
        kExprArrayAtomicAnd => return c"kExprArrayAtomicAnd".as_ptr(),
        kExprArrayAtomicOr => return c"kExprArrayAtomicOr".as_ptr(),
        kExprArrayAtomicXor => return c"kExprArrayAtomicXor".as_ptr(),
        kExprArrayAtomicExchange => return c"kExprArrayAtomicExchange".as_ptr(),
        kExprArrayAtomicCompareExchange => return c"kExprArrayAtomicCompareExchange".as_ptr(),
        kExprI32SExtendI8 => return c"kExprI32SExtendI8".as_ptr(),
        kExprI32SExtendI16 => return c"kExprI32SExtendI16".as_ptr(),
        kExprI64SExtendI8 => return c"kExprI64SExtendI8".as_ptr(),
        kExprI64SExtendI16 => return c"kExprI64SExtendI16".as_ptr(),
        kExprI64SExtendI32 => return c"kExprI64SExtendI32".as_ptr(),
        kExprContNew => return c"kExprContNew".as_ptr(),
        kExprContBind => return c"kExprContBind".as_ptr(),
        kExprSuspend => return c"kExprSuspend".as_ptr(),
        kExprResume => return c"kExprResume".as_ptr(),
        kExprResumeThrow => return c"kExprResumeThrow".as_ptr(),
        kExprResumeThrowRef => return c"kExprResumeThrowRef".as_ptr(),
        kExprSwitch => return c"kExprSwitch".as_ptr(),
        _ => {}
    }
    c"Unknown".as_ptr()
}

#[inline]
pub unsafe fn PrefixName(prefix_opcode: WasmOpcode) -> *const i8 {
    match prefix_opcode {
        kGCPrefix => c"kGCPrefix".as_ptr(),
        kNumericPrefix => c"kNumericPrefix".as_ptr(),
        kSimdPrefix => c"kSimdPrefix".as_ptr(),
        kAtomicPrefix => c"kAtomicPrefix".as_ptr(),
        _ => c"Unknown prefix".as_ptr(),
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MjsunitFunctionDis {
    pub base: WasmDecoder<Decoder_FullValidationTag, 0>,
    pub names_: *mut MjsunitNamesProvider,
    pub indentation_: Indentation,
    pub current_opcode_: WasmOpcode,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MjsunitFunctionDis_vtable {
    pub destroy: unsafe fn(*mut MjsunitFunctionDis),
    pub delete: unsafe fn(*mut MjsunitFunctionDis),
    pub onFirstError: unsafe fn(*mut MjsunitFunctionDis),
}

impl rt::Destroy for MjsunitFunctionDis {
    #[inline(always)]
    unsafe fn destroy(this: *mut MjsunitFunctionDis) { MjsunitFunctionDis::dtor(this) }
}

pub static MjsunitFunctionDis_VTABLE: rt::Const<(rt::VTable<MjsunitFunctionDis_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MjsunitFunctionDis_vtable {
            destroy: MjsunitFunctionDis::dtor,
            delete: |p0| unsafe {
                MjsunitFunctionDis::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            onFirstError: |p0| unsafe { Decoder::onFirstError(p0 as *mut Decoder) },
        },
    },));

impl MjsunitFunctionDis {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        WasmDecoder::<Decoder_FullValidationTag, 0>::wasm_dtor_d87e2(
            this as *mut WasmDecoder<Decoder_FullValidationTag, 0>,
        );
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        module: *const WasmModule,
        func_index: u32,
        detected: *mut WasmDetectedFeatures,
        sig: *const Signature<ValueType>,
        start: *const u8,
        end: *const u8,
        offset: u32,
        mjsunit_names: *mut MjsunitNamesProvider,
        indentation: Indentation,
    ) {
        WasmDecoder::<Decoder_FullValidationTag, 0>::wasm_ctor_Zone_ptr_WasmModule_ptr_WasmEnabledFeatures_Was_75e10(
            this as *mut WasmDecoder<Decoder_FullValidationTag, 0>,
            zone,
            module,
            WasmEnabledFeatures::All(),
            detected,
            sig,
            start,
            end,
            offset,
        );
        (*this).base.base.vptr = &raw const MjsunitFunctionDis_VTABLE.0.0.slots as *const rt::Table;
        (*this).names_ = mjsunit_names;
        (*this).indentation_ = indentation;
    }

    #[inline]
    pub unsafe fn PrintPrefixedOpcode(this: *mut Self, out: *mut StringBuilder, prefix: WasmOpcode) -> WasmOpcode {
        let mut parts =
            Decoder::read_u32v_FullValidationTag(this as *mut Decoder, (*this).base.base.pc_.add(1), c"LEB32".as_ptr());
        let prefixed = __Cr_get_T_610_8d36b::<u32, u32>(&raw mut parts);
        if Decoder::failed(this as *const Decoder) {
            op_shl_i8_ptr(op_shl_i8_ptr(out, PrefixName(prefix)), c", ".as_ptr());
            return prefix;
        }
        let shift: i32 = if *prefixed > 0xFF { 12 } else { 8 };
        let opcode: WasmOpcode = (prefix as i32).wrapping_shl(shift as u32) as u32 | *prefixed;
        if *prefixed <= 0x7F {
            if opcode != kExprS128Const {
                op_shl_i8_ptr(op_shl_i8_ptr(out, PrefixName(prefix)), c", ".as_ptr());
                op_shl_i8_ptr(op_shl_i8_ptr(out, RawOpcodeName(opcode)), c",".as_ptr());
            }
            if opcode == kExprAtomicFence {
                // Unused zero-byte.
                op_shl_i8_ptr(out, c" 0,".as_ptr());
            }
        } else if prefix == kSimdPrefix {
            if *prefixed > 0xFF {
                op_shl_i8_ptr(
                    op_shl_i8_ptr(op_shl_i8_ptr(out, c"kSimdPrefix, ...".as_ptr()), RawOpcodeName(opcode)),
                    c",".as_ptr(),
                );
            } else {
                op_shl_i8_ptr(
                    op_shl_i8_ptr(op_shl_i8_ptr(out, c"...SimdInstr(".as_ptr()), RawOpcodeName(opcode)),
                    c"),".as_ptr(),
                );
            }
        } else if prefix == kGCPrefix {
            op_shl_i8_ptr(
                op_shl_i8_ptr(op_shl_i8_ptr(out, c"...GCInstr(".as_ptr()), RawOpcodeName(opcode)),
                c"),".as_ptr(),
            );
        } else {
            // Invalid module.
            op_shl_i8_ptr(
                crate::src::wasm::string_builder::op_shl(
                    crate::src::wasm::string_builder::op_shl(
                        op_shl_i8_ptr(out, c"0x".as_ptr()),
                        *(kHexChars.p() as *const i8).offset((prefix as i32 >> 4) as isize),
                    ),
                    *(kHexChars.p() as *const i8).offset((prefix & 0xF) as i32 as isize),
                ),
                c", ".as_ptr(),
            );
            while *prefixed > 0 {
                let mut chunk = *prefixed & 0x7F;
                *prefixed >>= 7;
                if *prefixed != 0 {
                    chunk |= 0x80;
                }
                op_shl_i8_ptr(
                    crate::src::wasm::string_builder::op_shl(
                        crate::src::wasm::string_builder::op_shl(
                            op_shl_i8_ptr(out, c"0x".as_ptr()),
                            *(kHexChars.p() as *const i8).offset((chunk >> 4) as isize),
                        ),
                        *(kHexChars.p() as *const i8).offset((chunk & 0xF) as isize),
                    ),
                    c", ".as_ptr(),
                );
            }
        }
        opcode
    }

    #[inline]
    pub unsafe fn names(this: *mut Self) -> *mut MjsunitNamesProvider { (*this).names_ }

    #[inline]
    pub unsafe fn WriteMjsunit(this: *mut Self, out: *mut MultiLineStringBuilder) {
        if !Decoder::more(this as *const Decoder) {
            op_shl_i8_ptr(out as *mut StringBuilder, c".addBodyWithEnd([]);  // Invalid: missing kExprEnd.".as_ptr());
            return;
        }
        if (*this).base.base.end_ == (*this).base.base.pc_.add(1) && *(*this).base.base.pc_ == kExprEnd as u8 {
            op_shl_i8_ptr(out as *mut StringBuilder, c".addBody([]);".as_ptr());
            return;
        }
        // Emit the locals.
        let locals_length = WasmDecoder::<Decoder_FullValidationTag, 0>::wasm_DecodeLocals_u8_ptr_7ae77(
            this as *mut WasmDecoder<Decoder_FullValidationTag, 0>,
            (*this).base.base.pc_,
        );
        if Decoder::failed(this as *const Decoder) {
            op_shl_i8_ptr(out as *mut StringBuilder, c"// Failed to decode locals\n".as_ptr());
            return;
        }
        let num_params = Signature::<ValueType>::parameter_count((*this).base.sig_) as u32;
        if (*this).base.num_locals_ > num_params {
            let mut pos = num_params;
            let mut count: u32 = 1;
            while pos < (*this).base.num_locals_ {
                let type_ = *(*this).base.local_types_.offset(pos as isize);
                while pos.wrapping_add(count) < (*this).base.num_locals_
                    && (*(*this).base.local_types_.offset(pos.wrapping_add(count) as isize)).op_eq(type_)
                {
                    count = count.wrapping_add(1);
                }
                if pos > num_params {
                    op_shl_Indentation(out as *mut StringBuilder, (*this).indentation_);
                }
                op_shl_i8_ptr(out as *mut StringBuilder, c".addLocals(".as_ptr());
                MjsunitNamesProvider::PrintValueType(Self::names(this), out as *mut StringBuilder, type_, kEmitObjects);
                op_shl_i8_ptr(
                    op_shl_u32(op_shl_i8_ptr(out as *mut StringBuilder, c", ".as_ptr()), count),
                    c")  // ".as_ptr(),
                );
                MjsunitNamesProvider::PrintLocalName(Self::names(this), out as *mut StringBuilder, pos);
                if count > 1 {
                    op_shl_i8_ptr(out as *mut StringBuilder, c" - ".as_ptr());
                    MjsunitNamesProvider::PrintLocalName(
                        Self::names(this),
                        out as *mut StringBuilder,
                        pos.wrapping_add(count).wrapping_sub(1),
                    );
                }
                MultiLineStringBuilder::NextLine(out, 0);
                pos = pos.wrapping_add(count);
                count = 1;
            }
            op_shl_Indentation(out as *mut StringBuilder, (*this).indentation_);
        }
        Decoder::consume_bytes(this as *mut Decoder, locals_length, c"skip".as_ptr());
        // Emit the function body.
        op_shl_i8_ptr(out as *mut StringBuilder, c".addBody([".as_ptr());
        MultiLineStringBuilder::NextLine(out, 0);
        Indentation::increase(&raw mut (*this).indentation_);
        let base_indentation = Indentation::current(&raw mut (*this).indentation_);
        while (*this).base.base.pc_ < (*this).base.base.end_ && Decoder::ok(this as *const Decoder) {
            let mut opcode = *(*this).base.base.pc_ as WasmOpcode;
            if WasmOpcodes::IsPrefixOpcode(opcode) {
                op_shl_Indentation(out as *mut StringBuilder, (*this).indentation_);
                opcode = Self::PrintPrefixedOpcode(this, out as *mut StringBuilder, opcode);
            } else {
                let mut decrease_indentation = false;
                let mut increase_indentation_after = false;
                let mut bailout = false;
                let mut print_instruction = true;
                match opcode {
                    kExprEnd => {
                        // Don't print the final "end", it's implicit in {addBody()}.
                        if (*this).base.base.pc_.add(1) == (*this).base.base.end_ {
                            bailout = true;
                        } else {
                            decrease_indentation = true;
                        }
                    }
                    kExprDelegate => {
                        decrease_indentation = true;
                    }
                    kExprElse | kExprCatch | kExprCatchAll => {
                        decrease_indentation = true;
                        increase_indentation_after = true;
                    }
                    kExprBlock | kExprIf | kExprLoop | kExprTry | kExprTryTable => {
                        increase_indentation_after = true;
                    }
                    kExprI32Const | kExprI64Const | kExprF32Const | kExprF64Const => {
                        print_instruction = false;
                    }
                    _ => {
                        // The other instructions get no special treatment.
                    }
                }
                if decrease_indentation && Indentation::current(&raw mut (*this).indentation_) > base_indentation {
                    Indentation::decrease(&raw mut (*this).indentation_);
                }
                if bailout {
                    break;
                }
                op_shl_Indentation(out as *mut StringBuilder, (*this).indentation_);
                if print_instruction {
                    op_shl_i8_ptr(op_shl_i8_ptr(out as *mut StringBuilder, RawOpcodeName(opcode)), c",".as_ptr());
                }
                if increase_indentation_after {
                    Indentation::increase(&raw mut (*this).indentation_);
                }
            }
            (*this).current_opcode_ = opcode;
            let v_1 = Self::PrintMjsunitImmediatesAndGetLength(this, out as *mut StringBuilder);
            (*this).base.base.pc_ = (*this).base.base.pc_.offset(v_1 as isize);
            MultiLineStringBuilder::NextLine(out, 0);
        }
        Indentation::decrease(&raw mut (*this).indentation_);
        op_shl_i8_ptr(op_shl_Indentation(out as *mut StringBuilder, (*this).indentation_), c"]);".as_ptr());
        MultiLineStringBuilder::NextLine(out, 0);
    }
}

#[inline]
pub unsafe fn PrintF32Const(out: *mut StringBuilder, imm: *mut ImmF32Immediate) {
    let mut bits = base_bit_cast_T_144_2b5b3::<f32, u32>(&raw const (*imm).value);
    if bits == 0x80000000 {
        op_shl_i8_ptr(out, c"wasmF32Const(-0)".as_ptr());
        return;
    }
    if isnan((*imm).value) {
        op_shl_i8_ptr(out, c"[kExprF32Const".as_ptr());
        for _ in 0..4i32 {
            let chunk = bits & 0xFF;
            bits >>= 8;
            crate::src::wasm::string_builder::op_shl(
                crate::src::wasm::string_builder::op_shl(
                    op_shl_i8_ptr(out, c", 0x".as_ptr()),
                    *(kHexChars.p() as *const i8).offset((chunk >> 4) as isize),
                ),
                *(kHexChars.p() as *const i8).offset((chunk & 0xF) as isize),
            );
        }
        op_shl_i8_ptr(out, c"]".as_ptr());
        return;
    }
    rt::local!(buffer, [i8; 100]);
    let str_ = DoubleToStringView((*imm).value as f64, base_ArrayVector_T_243_ac2ff::<i8, 100>(buffer));
    op_shl_i8_ptr(op_shl_string_view(op_shl_i8_ptr(out, c"wasmF32Const(".as_ptr()), str_), c")".as_ptr());
}

#[inline]
pub unsafe fn PrintF64Const(out: *mut StringBuilder, imm: *mut ImmF64Immediate) {
    let mut bits = base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const (*imm).value);
    if bits == base_bit_cast_T_144_2b5b3::<f64, usize>(&-0.0) {
        op_shl_i8_ptr(out, c"wasmF64Const(-0)".as_ptr());
        return;
    }
    if isnan_f64((*imm).value) {
        op_shl_i8_ptr(out, c"[kExprF64Const".as_ptr());
        for _ in 0..8i32 {
            let chunk = (bits & 0xFF) as u32;
            bits >>= 8;
            crate::src::wasm::string_builder::op_shl(
                crate::src::wasm::string_builder::op_shl(
                    op_shl_i8_ptr(out, c", 0x".as_ptr()),
                    *(kHexChars.p() as *const i8).offset((chunk >> 4) as isize),
                ),
                *(kHexChars.p() as *const i8).offset((chunk & 0xF) as isize),
            );
        }
        op_shl_i8_ptr(out, c"]".as_ptr());
        return;
    }
    rt::local!(buffer, [i8; 100]);
    let str_ = DoubleToStringView((*imm).value, base_ArrayVector_T_243_ac2ff::<i8, 100>(buffer));
    op_shl_i8_ptr(op_shl_string_view(op_shl_i8_ptr(out, c"wasmF64Const(".as_ptr()), str_), c")".as_ptr());
}

#[inline]
pub unsafe fn PrintI64Const(out: *mut StringBuilder, imm: *mut ImmI64Immediate) {
    op_shl_i8_ptr(out, c"wasmI64Const(".as_ptr());
    if (*imm).value >= 0 {
        crate::src::wasm::wasm_disassembler_impl::op_shl(out, (*imm).value as usize);
    } else {
        crate::src::wasm::wasm_disassembler_impl::op_shl(
            op_shl_i8_ptr(out, c"-".as_ptr()),
            (!((*imm).value as usize)).wrapping_add(1),
        );
    }
    op_shl_i8_ptr(out, c"n)".as_ptr()); // `n` to make it a BigInt literal.
}

impl MjsunitFunctionDis {
    #[inline]
    pub unsafe fn DecodeGlobalInitializer(this: *mut Self, out: *mut StringBuilder) {
        // Special: Pretty-print simple constants (that aren't handled by the
        // i32 special case at the caller).
        let length = rt::ptr_diff((*this).base.base.end_, (*this).base.base.pc_) as u32;
        if *(*this).base.base.end_.sub(1) as i32 == kExprEnd as i32 {
            if *(*this).base.base.pc_ as i32 == kExprF32Const as i32 && length == 6 {
                let mut imm = ImmF32Immediate::new_FullValidationTag(
                    this as *mut Decoder,
                    (*this).base.base.pc_.add(1),
                    WasmDecoder::<Decoder_FullValidationTag, 0>::wasm_validate_11251,
                );
                PrintF32Const(out, &raw mut imm);
                return;
            }
            if *(*this).base.base.pc_ as i32 == kExprF64Const as i32 && length == 10 {
                let mut imm = ImmF64Immediate::new_FullValidationTag(
                    this as *mut Decoder,
                    (*this).base.base.pc_.add(1),
                    WasmDecoder::<Decoder_FullValidationTag, 0>::wasm_validate_11251,
                );
                PrintF64Const(out, &raw mut imm);
                return;
            }
            if *(*this).base.base.pc_ as i32 == kExprI64Const as i32 {
                rt::local!(imm, ImmI64Immediate);
                ImmI64Immediate::ctor_FullValidationTag(
                    imm,
                    this as *mut Decoder,
                    (*this).base.base.pc_.add(1),
                    WasmDecoder::<Decoder_FullValidationTag, 0>::wasm_validate_11251,
                );
                if length == 2u32.wrapping_add((*imm).length) {
                    PrintI64Const(out, imm);
                    return;
                }
            }
        }
        // Regular path.
        op_shl_i8_ptr(out, c"[".as_ptr());
        let old_cursor = StringBuilder::cursor(out);
        while (*this).base.base.pc_ < (*this).base.base.end_ && Decoder::ok(this as *const Decoder) {
            let mut opcode = *(*this).base.base.pc_ as WasmOpcode;
            if WasmOpcodes::IsPrefixOpcode(opcode) {
                opcode = Self::PrintPrefixedOpcode(this, out, opcode);
            } else {
                // Don't print the final "end".
                if opcode == kExprEnd && (*this).base.base.pc_.add(1) == (*this).base.base.end_ {
                    break;
                }
                // Constants will decide whether to print the instruction.
                if opcode != kExprI32Const
                    && opcode != kExprI64Const
                    && opcode != kExprF32Const
                    && opcode != kExprF64Const
                {
                    op_shl_i8_ptr(op_shl_i8_ptr(out, RawOpcodeName(opcode)), c",".as_ptr());
                }
            }
            (*this).current_opcode_ = opcode;
            let v_1 = Self::PrintMjsunitImmediatesAndGetLength(this, out);
            (*this).base.base.pc_ = (*this).base.base.pc_.offset(v_1 as isize);
        }
        if StringBuilder::cursor(out) != old_cursor {
            // If anything was written, then it ends with a comma. Erase that to
            // replace it with ']' for conciseness.
            StringBuilder::backspace(out);
        }
        op_shl_i8_ptr(out, c"]".as_ptr());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MjsunitImmediatesPrinter_FullValidationTag {
    pub out_: *mut StringBuilder,
    pub owner_: *mut MjsunitFunctionDis,
}

impl MjsunitImmediatesPrinter_FullValidationTag {
    #[inline]
    pub unsafe fn new(out: *mut StringBuilder, owner: *mut MjsunitFunctionDis) -> Self {
        Self { out_: out, owner_: owner }
    }

    #[inline]
    pub unsafe fn names(this: *mut Self) -> *mut MjsunitNamesProvider { (*(*this).owner_).names_ }

    #[inline]
    pub unsafe fn PrintSignature(this: *mut Self, sig_index: ModuleTypeIndex) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        if WasmModule::has_signature((*(*this).owner_).base.module_, sig_index) {
            MjsunitNamesProvider::PrintSigType(Self::names(this), (*this).out_, sig_index, kEmitWireBytes);
        } else {
            op_shl_i8_ptr(op_shl_ModuleTypeIndex((*this).out_, sig_index), c" /* invalid signature */".as_ptr());
        }
        op_shl_i8_ptr((*this).out_, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn BlockType(this: *mut Self, imm: *mut BlockTypeImmediate) {
        if Signature::<ValueType>::all(&raw const (*imm).sig).begin().is_null() {
            Self::PrintSignature(this, (*imm).sig_index);
        } else if Signature::<ValueType>::return_count(&raw const (*imm).sig) == 0 {
            op_shl_i8_ptr((*this).out_, c" kWasmVoid,".as_ptr());
        } else {
            op_shl_i8_ptr((*this).out_, c" ".as_ptr());
            MjsunitNamesProvider::PrintValueType(
                Self::names(this),
                (*this).out_,
                Signature::<ValueType>::GetReturn(&raw const (*imm).sig, 0),
                kEmitWireBytes,
            );
            op_shl_i8_ptr((*this).out_, c",".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn HeapType(this: *mut Self, type_: HeapType) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        MjsunitNamesProvider::PrintHeapType(Self::names(this), (*this).out_, type_, kEmitWireBytes);
        op_shl_i8_ptr((*this).out_, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn HeapType_HeapTypeImmediate_ref(this: *mut Self, imm: HeapTypeImmediate) {
        Self::HeapType(this, imm.type_);
    }

    #[inline]
    pub unsafe fn ValueType(this: *mut Self, type_: ValueType) {
        if (*(*this).owner_).current_opcode_ == kExprBrOnCast
            || (*(*this).owner_).current_opcode_ == kExprBrOnCastFail
            || (*(*this).owner_).current_opcode_ == kExprBrOnCastDescEq
            || (*(*this).owner_).current_opcode_ == kExprBrOnCastDescEqFail
        {
            // We somewhat incorrectly use the {ValueType} callback rather than
            // {HeapType()} for br_on_cast[_desc][_fail], because that's convenient
            // for disassembling to the text format. For module builder output,
            // fix that hack here, by dispatching back to {HeapType()}.
            Self::HeapType(this, type_.heap_type());
            return;
        }
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        MjsunitNamesProvider::PrintValueType(Self::names(this), (*this).out_, type_, kEmitWireBytes);
        op_shl_i8_ptr((*this).out_, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn BrOnCastFlags(this: *mut Self, flags: *mut BrOnCastImmediate) {
        op_shl_i8_ptr((*this).out_, c" 0b".as_ptr());
        op_shl_i8_ptr(
            (*this).out_,
            if ((*flags).raw_value & 2) != 0 {
                c"1".as_ptr() as *const [i8; 2]
            } else {
                c"0".as_ptr() as *const [i8; 2]
            } as *const i8,
        );
        op_shl_i8_ptr(
            (*this).out_,
            if ((*flags).raw_value & 1) != 0 {
                c"1".as_ptr() as *const [i8; 2]
            } else {
                c"0".as_ptr() as *const [i8; 2]
            } as *const i8,
        );
        op_shl_i8_ptr(
            op_shl_i8_ptr(
                op_shl_i8_ptr(
                    op_shl_i8_ptr(
                        op_shl_i8_ptr((*this).out_, c" /* ".as_ptr()),
                        if (*flags).flags.src_is_null { rt::EMPTY.as_ptr() } else { c"non-".as_ptr() },
                    ),
                    c"nullable -> ".as_ptr(),
                ),
                if (*flags).flags.res_is_null { rt::EMPTY.as_ptr() } else { c"non-".as_ptr() },
            ),
            c"nullable */,".as_ptr(),
        );
    }

    #[inline]
    pub unsafe fn BranchDepth(this: *mut Self, imm: BranchDepthImmediate) { Self::WriteUnsignedLEB(this, imm.depth); }

    #[inline]
    pub unsafe fn BranchTable(this: *mut Self, imm: *mut BranchTableImmediate) {
        Self::WriteUnsignedLEB(this, (*imm).table_count);
        let mut pc = (*imm).table;
        // i == table_count is the default case.
        let mut i: u32 = 0;
        while i <= (*imm).table_count {
            let mut parts = Decoder::read_u32v_FullValidationTag((*this).owner_ as *mut Decoder, pc, c"LEB32".as_ptr());
            let target = __Cr_get_T_610_8d36b::<u32, u32>(&raw mut parts);
            let length = __Cr_get_T_610_04e97::<u32, u32>(&raw mut parts);
            pc = pc.offset(*length as isize);
            Self::WriteUnsignedLEB(this, *target);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn TryTable(this: *mut Self, imm: *mut BranchTableImmediate) {
        Self::WriteUnsignedLEB(this, (*imm).table_count);
        Indentation::increase(&raw mut (*(*this).owner_).indentation_);
        Indentation::increase(&raw mut (*(*this).owner_).indentation_);
        let mut pc = (*imm).table;
        let mut i: u32 = 0;
        while i < (*imm).table_count {
            op_shl_Indentation(op_shl_i8_ptr((*this).out_, c"\n".as_ptr()), (*(*this).owner_).indentation_);
            let kind =
                Decoder::read_u8_FullValidationTag((*this).owner_ as *mut Decoder, pc, c"expected 1 byte".as_ptr());
            pc = pc.add(1);
            match kind {
                kCatch => {
                    op_shl_i8_ptr((*this).out_, c"kCatchNoRef, ".as_ptr());
                }
                kCatchRef => {
                    op_shl_i8_ptr((*this).out_, c"kCatchRef, ".as_ptr());
                }
                kCatchAll => {
                    op_shl_i8_ptr((*this).out_, c"kCatchAllNoRef, ".as_ptr());
                }
                kCatchAllRef => {
                    op_shl_i8_ptr((*this).out_, c"kCatchAllRef, ".as_ptr());
                }
                _ => {
                    op_shl_i32((*this).out_, kind as i32);
                }
            }
            if kind == kCatch || kind == kCatchRef {
                let mut parts =
                    Decoder::read_u32v_FullValidationTag((*this).owner_ as *mut Decoder, pc, c"LEB32".as_ptr());
                let tag = __Cr_get_T_610_8d36b::<u32, u32>(&raw mut parts);
                let length = __Cr_get_T_610_04e97::<u32, u32>(&raw mut parts);
                pc = pc.offset(*length as isize);
                MjsunitNamesProvider::PrintTagReferenceLeb(Self::names(this), (*this).out_, *tag);
                op_shl_i8_ptr((*this).out_, c", ".as_ptr());
            }
            let mut parts_2 =
                Decoder::read_u32v_FullValidationTag((*this).owner_ as *mut Decoder, pc, c"LEB32".as_ptr());
            let target = __Cr_get_T_610_8d36b::<u32, u32>(&raw mut parts_2);
            let length = __Cr_get_T_610_04e97::<u32, u32>(&raw mut parts_2);
            pc = pc.offset(*length as isize);
            op_shl_i8_ptr(op_shl_u32((*this).out_, *target), c",".as_ptr());
            i = i.wrapping_add(1);
        }
        Indentation::decrease(&raw mut (*(*this).owner_).indentation_);
        Indentation::decrease(&raw mut (*(*this).owner_).indentation_);
    }

    #[inline]
    pub unsafe fn EffectHandlerTable(this: *mut Self, imm: *mut EffectHandlerTableImmediate) {
        let mut pc = (*imm).base.table;
        Indentation::increase(&raw mut (*(*this).owner_).indentation_);
        Indentation::increase(&raw mut (*(*this).owner_).indentation_);
        let mut i: u32 = 0;
        while i < (*imm).base.table_count {
            op_shl_Indentation(op_shl_i8_ptr((*this).out_, c"\n".as_ptr()), (*(*this).owner_).indentation_);
            let kind =
                Decoder::read_u8_FullValidationTag((*this).owner_ as *mut Decoder, pc, c"expected 1 byte".as_ptr());
            pc = pc.add(1);
            if kind == kOnSuspend {
                op_shl_i8_ptr((*this).out_, c"kOnSuspend, ".as_ptr());
                let mut parts =
                    Decoder::read_u32v_FullValidationTag((*this).owner_ as *mut Decoder, pc, c"LEB32".as_ptr());
                let tag = __Cr_get_T_610_8d36b::<u32, u32>(&raw mut parts);
                let taglength = __Cr_get_T_610_04e97::<u32, u32>(&raw mut parts);
                pc = pc.offset(*taglength as isize);
                MjsunitNamesProvider::PrintTagReferenceLeb(Self::names(this), (*this).out_, *tag);
                op_shl_i8_ptr((*this).out_, c", ".as_ptr());
                let mut parts_2 =
                    Decoder::read_u32v_FullValidationTag((*this).owner_ as *mut Decoder, pc, c"LEB32".as_ptr());
                let target = __Cr_get_T_610_8d36b::<u32, u32>(&raw mut parts_2);
                let label_length = __Cr_get_T_610_04e97::<u32, u32>(&raw mut parts_2);
                pc = pc.offset(*label_length as isize);
                op_shl_i8_ptr(op_shl_u32((*this).out_, *target), c",".as_ptr());
            } else {
                op_shl_i8_ptr((*this).out_, c"kOnSwitch, ".as_ptr());
                let mut parts_3 =
                    Decoder::read_u32v_FullValidationTag((*this).owner_ as *mut Decoder, pc, c"LEB32".as_ptr());
                let tag = __Cr_get_T_610_8d36b::<u32, u32>(&raw mut parts_3);
                MjsunitNamesProvider::PrintTagReferenceLeb(Self::names(this), (*this).out_, *tag);
                op_shl_i8_ptr((*this).out_, c", ".as_ptr());
            }
            i = i.wrapping_add(1);
        }
        Indentation::decrease(&raw mut (*(*this).owner_).indentation_);
        Indentation::decrease(&raw mut (*(*this).owner_).indentation_);
    }

    #[inline]
    pub unsafe fn CallIndirect(this: *mut Self, imm: *mut CallIndirectImmediate) {
        Self::PrintSignature(this, (*imm).sig_imm.base.index);
        Self::TableIndex(this, &raw mut (*imm).table_imm);
    }

    #[inline]
    pub unsafe fn SelectType(this: *mut Self, imm: *mut SelectTypeImmediate) {
        op_shl_i8_ptr((*this).out_, c" 1, ".as_ptr()); // One type.
        MjsunitNamesProvider::PrintValueType(Self::names(this), (*this).out_, (*imm).type_, kEmitWireBytes);
        op_shl_i8_ptr((*this).out_, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn MemoryAccess(this: *mut Self, imm: *mut MemoryAccessImmediate) {
        let is_prefixed = WasmOpcodes::ExtractPrefix((*(*this).owner_).current_opcode_) != 0;
        let imm_pc =
            Decoder::pc((*this).owner_ as *const Decoder).offset(if is_prefixed { 2i32 } else { 1i32 } as isize);
        let raw_flags =
            Decoder::read_u32v_FullValidationTag((*this).owner_ as *mut Decoder, imm_pc, c"LEB32".as_ptr()).first;
        Self::WriteUnsignedLEB(this, raw_flags);
        if (raw_flags & 0x40) != 0 {
            Self::WriteUnsignedLEB(this, (*imm).mem_index);
        }
        if (raw_flags & 0x20) != 0 {
            if (*imm).memory_order == atomic_memory_order::kAcqRel {
                if WasmOpcodes::IsAtomicRmwOpcode((*(*this).owner_).current_opcode_) {
                    op_shl_i8_ptr((*this).out_, c" kAtomicAcqRel + (kAtomicAcqRel << 4),".as_ptr());
                } else {
                    op_shl_i8_ptr((*this).out_, c" kAtomicAcqRel,".as_ptr());
                }
            } else if (*imm).memory_order == atomic_memory_order::kSeqCst {
                if WasmOpcodes::IsAtomicRmwOpcode((*(*this).owner_).current_opcode_) {
                    op_shl_i8_ptr((*this).out_, c" kAtomicSeqCst + (kAtomicSeqCst << 4),".as_ptr());
                } else {
                    op_shl_i8_ptr((*this).out_, c" kAtomicSeqCst,".as_ptr());
                }
            } else {
                op_shl_i8_ptr(
                    op_shl_i32(op_shl_i8_ptr((*this).out_, c" /* INVALID */ ".as_ptr()), (*imm).memory_order as i32),
                    c",".as_ptr(),
                );
            }
        }
        if ((*imm).mem_index as usize) < vector_WasmMemory::size(&raw const (*(*(*this).owner_).base.module_).memories)
            && WasmMemory::is_memory64(vector_WasmMemory::op_index_const(
                &raw const (*(*(*this).owner_).base.module_).memories,
                (*imm).mem_index as usize,
            ))
        {
            Self::WriteLEB64(this, (*imm).offset);
        } else {
            Self::WriteUnsignedLEB(this, (*imm).offset as u32);
        }
    }

    #[inline]
    pub unsafe fn MemoryOrder(this: *mut Self, memory_order: *const MemoryOrderImmediate) {
        match (*memory_order).order {
            atomic_memory_order::kAcqRel => {
                op_shl_i8_ptr((*this).out_, c" kAtomicAcqRel,".as_ptr());
                return;
            }
            atomic_memory_order::kSeqCst => {
                op_shl_i8_ptr((*this).out_, c" kAtomicSeqCst,".as_ptr());
                return;
            }
            _ => {}
        }
        crate::src::wasm::string_builder::op_shl(
            op_shl_i32(op_shl_i8_ptr((*this).out_, c" /* INVALID */ ".as_ptr()), (*memory_order).order as i32),
            b',' as i8,
        );
    }

    #[inline]
    pub unsafe fn SimdLane(this: *mut Self, imm: *mut SimdLaneImmediate) {
        op_shl_i8_ptr(op_shl_i32(op_shl_i8_ptr((*this).out_, c" ".as_ptr()), (*imm).lane as i32), c",".as_ptr());
    }

    #[inline]
    pub unsafe fn Field(this: *mut Self, imm: *mut FieldImmediate) {
        Self::TypeIndex(this, &raw mut (*imm).struct_imm.base);
        Self::WriteUnsignedLEB(this, (*imm).field_imm.index);
    }

    #[inline]
    pub unsafe fn Length(this: *mut Self, imm: IndexImmediate) { Self::WriteUnsignedLEB(this, imm.index); }

    #[inline]
    pub unsafe fn TagIndex(this: *mut Self, imm: *mut TagIndexImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        MjsunitNamesProvider::PrintTagReferenceLeb(Self::names(this), (*this).out_, (*imm).base.index);
        op_shl_i8_ptr((*this).out_, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn FunctionIndex(this: *mut Self, imm: *mut IndexImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        MjsunitNamesProvider::PrintFunctionReferenceLeb(Self::names(this), (*this).out_, (*imm).index);
        op_shl_i8_ptr((*this).out_, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn TypeIndex(this: *mut Self, imm: *mut TypeIndexImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        MjsunitNamesProvider::PrintTypeIndex(Self::names(this), (*this).out_, (*imm).index, kEmitWireBytes);
        op_shl_i8_ptr((*this).out_, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn LocalIndex(this: *mut Self, imm: *mut IndexImmediate) {
        Self::WriteUnsignedLEB(this, (*imm).index);
        op_shl_i8_ptr((*this).out_, c"  // ".as_ptr());
        MjsunitNamesProvider::PrintLocalName(Self::names(this), (*this).out_, (*imm).index);
    }

    #[inline]
    pub unsafe fn GlobalIndex(this: *mut Self, imm: *mut IndexImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        MjsunitNamesProvider::PrintGlobalReferenceLeb(Self::names(this), (*this).out_, (*imm).index);
        op_shl_i8_ptr((*this).out_, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn TableIndex(this: *mut Self, imm: *mut TableIndexImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        MjsunitNamesProvider::PrintTableReferenceLeb(Self::names(this), (*this).out_, (*imm).base.index);
        op_shl_i8_ptr((*this).out_, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn MemoryIndex(this: *mut Self, imm: *mut MemoryIndexImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        MjsunitNamesProvider::PrintMemoryReferenceLeb(Self::names(this), (*this).out_, (*imm).base.index);
        op_shl_i8_ptr((*this).out_, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn DataSegmentIndex(this: *mut Self, imm: *mut IndexImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        MjsunitNamesProvider::PrintDataSegmentReferenceLeb(Self::names(this), (*this).out_, (*imm).index);
        op_shl_i8_ptr((*this).out_, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn ElemSegmentIndex(this: *mut Self, imm: *mut IndexImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        MjsunitNamesProvider::PrintElementSegmentReferenceLeb(Self::names(this), (*this).out_, (*imm).index);
        op_shl_i8_ptr((*this).out_, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn I32Const(this: *mut Self, imm: *mut ImmI32Immediate) {
        if (*imm).value >= 0 && (*imm).value <= 0x3F {
            op_shl_i8_ptr(
                op_shl_i32(op_shl_i8_ptr((*this).out_, c"kExprI32Const, ".as_ptr()), (*imm).value),
                c",".as_ptr(),
            );
        } else {
            op_shl_i8_ptr(
                op_shl_i32(op_shl_i8_ptr((*this).out_, c"...wasmI32Const(".as_ptr()), (*imm).value),
                c"),".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn I64Const(this: *mut Self, imm: *mut ImmI64Immediate) {
        if (*imm).value >= 0 && (*imm).value <= 0x3F {
            crate::src::wasm::string_builder::op_shl(
                op_shl_u32(op_shl_i8_ptr((*this).out_, c"kExprI64Const, ".as_ptr()), (*imm).value as u32),
                b',' as i8,
            );
            return;
        }
        op_shl_i8_ptr((*this).out_, c"...".as_ptr());
        PrintI64Const((*this).out_, imm);
        op_shl_i8_ptr((*this).out_, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn F32Const(this: *mut Self, imm: *mut ImmF32Immediate) {
        op_shl_i8_ptr((*this).out_, c"...".as_ptr());
        PrintF32Const((*this).out_, imm);
        op_shl_i8_ptr((*this).out_, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn F64Const(this: *mut Self, imm: *mut ImmF64Immediate) {
        op_shl_i8_ptr((*this).out_, c"...".as_ptr());
        PrintF64Const((*this).out_, imm);
        op_shl_i8_ptr((*this).out_, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn S128Const(this: *mut Self, imm: *mut Simd128Immediate) {
        if (*(*this).owner_).current_opcode_ == kExprI8x16Shuffle {
            for i in 0..16i32 {
                op_shl_i8_ptr(
                    op_shl_u32(
                        op_shl_i8_ptr((*this).out_, c" ".as_ptr()),
                        *(&raw mut (*imm).value as *mut u8).offset(i as isize) as u32,
                    ),
                    c",".as_ptr(),
                );
            }
        } else {
            op_shl_i8_ptr((*this).out_, c"...wasmS128Const([".as_ptr());
            for i in 0..16i32 {
                if i > 0 {
                    op_shl_i8_ptr((*this).out_, c", ".as_ptr());
                }
                op_shl_u32((*this).out_, *(&raw mut (*imm).value as *mut u8).offset(i as isize) as u32);
            }
            op_shl_i8_ptr((*this).out_, c"]),".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn StringConst(this: *mut Self, imm: *mut StringConstImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        MjsunitNamesProvider::PrintStringLiteralReference(Self::names(this), (*this).out_, (*imm).index);
        op_shl_i8_ptr((*this).out_, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn MemoryInit(this: *mut Self, imm: *mut MemoryInitImmediate) {
        Self::DataSegmentIndex(this, &raw mut (*imm).data_segment);
        Self::WriteUnsignedLEB(this, (*imm).memory.base.index);
    }

    #[inline]
    pub unsafe fn MemoryCopy(this: *mut Self, imm: *mut MemoryCopyImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        MjsunitNamesProvider::PrintMemoryReferenceLeb(Self::names(this), (*this).out_, (*imm).memory_dst.base.index);
        op_shl_i8_ptr((*this).out_, c", ".as_ptr());
        MjsunitNamesProvider::PrintMemoryReferenceLeb(Self::names(this), (*this).out_, (*imm).memory_src.base.index);
        op_shl_i8_ptr((*this).out_, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn TableInit(this: *mut Self, imm: *mut TableInitImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        MjsunitNamesProvider::PrintElementSegmentReferenceLeb(
            Self::names(this),
            (*this).out_,
            (*imm).element_segment.index,
        );
        op_shl_i8_ptr((*this).out_, c", ".as_ptr());
        MjsunitNamesProvider::PrintTableReferenceLeb(Self::names(this), (*this).out_, (*imm).table.base.index);
        op_shl_i8_ptr((*this).out_, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn TableCopy(this: *mut Self, imm: *mut TableCopyImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        MjsunitNamesProvider::PrintTableReferenceLeb(Self::names(this), (*this).out_, (*imm).table_dst.base.index);
        op_shl_i8_ptr((*this).out_, c", ".as_ptr());
        MjsunitNamesProvider::PrintTableReferenceLeb(Self::names(this), (*this).out_, (*imm).table_src.base.index);
        op_shl_i8_ptr((*this).out_, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn ArrayCopy(this: *mut Self, dst: *mut TypeIndexImmediate, src: *mut TypeIndexImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        MjsunitNamesProvider::PrintTypeIndex(Self::names(this), (*this).out_, (*dst).index, kEmitWireBytes);
        op_shl_i8_ptr((*this).out_, c", ".as_ptr());
        MjsunitNamesProvider::PrintTypeIndex(Self::names(this), (*this).out_, (*src).index, kEmitWireBytes);
        op_shl_i8_ptr((*this).out_, c",".as_ptr());
    }

    #[inline]
    pub unsafe fn WriteUnsignedLEB(this: *mut Self, value: u32) {
        if value < 128 {
            op_shl_i8_ptr(op_shl_u32(op_shl_i8_ptr((*this).out_, c" ".as_ptr()), value), c",".as_ptr());
        } else {
            op_shl_i8_ptr(
                op_shl_u32(op_shl_i8_ptr((*this).out_, c" ...wasmUnsignedLeb(".as_ptr()), value),
                c"),".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn WriteLEB64(this: *mut Self, value: usize) {
        if value < 128 {
            op_shl_i8_ptr(
                crate::src::wasm::wasm_disassembler_impl::op_shl(op_shl_i8_ptr((*this).out_, c" ".as_ptr()), value),
                c",".as_ptr(),
            );
        } else {
            // TODO(jkummerow): Technically we should use an unsigned version,
            // but the module builder doesn't offer one yet.
            op_shl_i8_ptr(
                crate::src::wasm::wasm_disassembler_impl::op_shl(
                    op_shl_i8_ptr((*this).out_, c" ...wasmSignedLeb64(".as_ptr()),
                    value,
                ),
                c"n),".as_ptr(),
            );
        }
    }
}

impl MjsunitFunctionDis {
    /// For opcodes that produce constants (such as `kExprI32Const`), this prints
    /// more than just the immediate: it also decides whether to use
    /// "kExprI32Const, 0," or "...wasmI32Const(1234567)".
    #[inline]
    pub unsafe fn PrintMjsunitImmediatesAndGetLength(this: *mut Self, out: *mut StringBuilder) -> u32 {
        let mut imm_printer = MjsunitImmediatesPrinter_FullValidationTag::new(out, this);
        WasmDecoder::<Decoder_FullValidationTag, 0>::OpcodeLength_c262(
            this as *mut WasmDecoder<Decoder_FullValidationTag, 0>,
            (*this).base.base.pc_,
            &raw mut imm_printer,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MjsunitModuleDis {
    pub out_: *mut MultiLineStringBuilder,
    pub module_: *const WasmModule,
    pub names_provider_: *mut NamesProvider,
    pub mjsunit_names_: MjsunitNamesProvider,
    pub offsets_: OffsetsProvider,
    pub wire_bytes_: ModuleWireBytes,
    pub zone_: Zone,
    pub has_error_: bool,
}

impl rt::Destroy for MjsunitModuleDis {
    #[inline(always)]
    unsafe fn destroy(this: *mut MjsunitModuleDis) { MjsunitModuleDis::dtor(this) }
}

impl MjsunitModuleDis {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        Zone::dtor(&raw mut (*this).zone_);
        OffsetsProvider::dtor(&raw mut (*this).offsets_);
        MjsunitNamesProvider::dtor(&raw mut (*this).mjsunit_names_);
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        out: *mut MultiLineStringBuilder,
        module: *const WasmModule,
        names: *mut NamesProvider,
        wire_bytes: ModuleWireBytes,
        allocator: *mut AccountingAllocator,
        has_error: bool,
    ) {
        (*this).out_ = out;
        (*this).module_ = module;
        (*this).names_provider_ = names;
        MjsunitNamesProvider::ctor(&raw mut (*this).mjsunit_names_, module, wire_bytes);
        OffsetsProvider::ctor(&raw mut (*this).offsets_);
        (*this).wire_bytes_ = wire_bytes;
        Zone::ctor(&raw mut (*this).zone_, allocator, c"disassembler".as_ptr());
        (*this).has_error_ = has_error;
        OffsetsProvider::CollectOffsets(&raw mut (*this).offsets_, module, wire_bytes.module_bytes());
    }

    #[inline]
    pub unsafe fn PrintModule(
        this: *mut Self,
        extra_flags: basic_string_view<i8, char_traits_i8>,
        emit_call_main: bool,
    ) {
        tzset();
        let current_time = time(std::ptr::null_mut::<isize>());
        let mut current_localtime = rt::room!(tm);
        localtime_r(&raw const current_time, &raw mut current_localtime);
        let year: i32 = 1900i32.wrapping_add(current_localtime.tm_year);
        // TODO(jkummerow): It would be neat to dynamically detect additional
        // necessary --wasm-foo feature flags and add them.
        // That requires decoding/validating functions before getting here though.
        op_shl_i8_ptr(op_shl_string_view(op_shl_i8_ptr(op_shl_i32(op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"// Copyright ".as_ptr()), year), c" the V8 project authors. All rights reserved.\n// Use of this source code is governed by a BSD-style license that can be\n// found in the LICENSE file.\n\n// Flags: --experimental-fuzzing --wasm-staging".as_ptr()), extra_flags), c"\n\nd8.file.execute('test/mjsunit/wasm/wasm-module-builder.js');\n\nconst builder = new WasmModuleBuilder();".as_ptr());
        MultiLineStringBuilder::NextLine((*this).out_, 0);
        // Module name, if present.
        if (*(*this).module_).name.is_set() {
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"builder.setName('".as_ptr());
            Self::PrintName(this, (*(*this).module_).name);
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"');".as_ptr());
            MultiLineStringBuilder::NextLine((*this).out_, 0);
        }
        // Types.
        // TODO(14616): Support shared types.

        // Support self-referential and mutually-recursive types.
        rt::local!(needed_at, MjsunitModuleDis_PrintModule_NeededAt);
        MjsunitModuleDis_PrintModule_NeededAt::ctor(
            needed_at,
            vector_TypeDefinition::size(&raw const (*(*this).module_).types),
        );
        let _needed_at = rt::guard(needed_at);
        let mut i: u32 = 0;
        while (i as usize) < vector_TypeDefinition::size(&raw const (*(*this).module_).types) {
            let type_ = vector_TypeDefinition::op_index_const(&raw const (*(*this).module_).types, i as usize);
            if TypeDefinition::has_descriptor(type_) {
                MjsunitModuleDis_PrintModule_NeededAt::Record_ModuleTypeIndex(needed_at, (*type_).descriptor, i);
            }
            if TypeDefinition::is_descriptor(type_) {
                MjsunitModuleDis_PrintModule_NeededAt::Record_ModuleTypeIndex(needed_at, (*type_).describes, i);
            }
            if !(*type_).supertype.op_eq(kNoSuperType) {
                MjsunitModuleDis_PrintModule_NeededAt::Record_ModuleTypeIndex(needed_at, (*type_).supertype, i);
            }
            if WasmModule::has_struct((*this).module_, ModuleTypeIndex { base: TypeIndex { index: i } }) {
                let struct_type = *(*type_).struct_type();
                let mut fi: u32 = 0;
                while fi < StructTypeBase::field_count(struct_type as *const StructTypeBase) {
                    MjsunitModuleDis_PrintModule_NeededAt::Record(needed_at, StructType::field(struct_type, fi), i);
                    fi = fi.wrapping_add(1);
                }
            } else if WasmModule::has_array((*this).module_, ModuleTypeIndex { base: TypeIndex { index: i } }) {
                MjsunitModuleDis_PrintModule_NeededAt::Record(needed_at, (**(*type_).array_type()).element_type(), i);
            } else if WasmModule::has_signature((*this).module_, ModuleTypeIndex { base: TypeIndex { index: i } }) {
                let sig = (*type_).function_sig;
                let mut pi: usize = 0;
                while pi < Signature::<ValueType>::parameter_count(sig) {
                    MjsunitModuleDis_PrintModule_NeededAt::Record(
                        needed_at,
                        Signature::<ValueType>::GetParam(sig, pi),
                        i,
                    );
                    pi = pi.wrapping_add(1);
                }
                let mut ri: usize = 0;
                while ri < Signature::<ValueType>::return_count(sig) {
                    MjsunitModuleDis_PrintModule_NeededAt::Record(
                        needed_at,
                        Signature::<ValueType>::GetReturn(sig, ri),
                        i,
                    );
                    ri = ri.wrapping_add(1);
                }
            } else {
                MjsunitModuleDis_PrintModule_NeededAt::Record_ModuleTypeIndex(
                    needed_at,
                    (**(*type_).cont_type()).contfun_typeindex(),
                    i,
                );
            }
            i = i.wrapping_add(1);
        }
        let mut recgroup_index: u32 = 0;
        let mut recgroup = OffsetsProvider::recgroup(&raw mut (*this).offsets_, recgroup_index);
        recgroup_index = recgroup_index.wrapping_add(1);
        let mut in_explicit_recgroup = false;
        let mut i: u32 = 0;
        while (i as usize) < vector_TypeDefinition::size(&raw const (*(*this).module_).types) {
            while i == recgroup.start_type_index {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"builder.startRecGroup();".as_ptr());
                MultiLineStringBuilder::NextLine((*this).out_, 0);
                if recgroup.end_type_index == i {
                    // Empty recgroup.
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"builder.endRecGroup();".as_ptr());
                    MultiLineStringBuilder::NextLine((*this).out_, 0);
                    recgroup = OffsetsProvider::recgroup(&raw mut (*this).offsets_, recgroup_index);
                    recgroup_index = recgroup_index.wrapping_add(1);
                } else {
                    in_explicit_recgroup = true;
                    break;
                }
            }
            let end_index: u32 = if recgroup.end_type_index != OffsetsProvider_RecGroup::kInvalid {
                recgroup.end_type_index
            } else {
                i.wrapping_add(1)
            };
            for pre in i..end_index {
                if MjsunitModuleDis_PrintModule_NeededAt::op_index(needed_at, pre) == i {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"let ".as_ptr());
                    MjsunitNamesProvider::PrintTypeVariableName(
                        Self::names(this),
                        (*this).out_ as *mut StringBuilder,
                        ModuleTypeIndex { base: TypeIndex { index: pre } },
                    );
                    if pre == i {
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" = builder.nextTypeIndex();".as_ptr());
                    } else {
                        op_shl_i8_ptr(
                            op_shl_u32(
                                op_shl_i8_ptr(
                                    (*this).out_ as *mut StringBuilder,
                                    c" = builder.nextTypeIndex() + ".as_ptr(),
                                ),
                                pre.wrapping_sub(i),
                            ),
                            c";".as_ptr(),
                        );
                    }
                    MultiLineStringBuilder::NextLine((*this).out_, 0);
                }
            }
            let type_ = vector_TypeDefinition::op_index_const(&raw const (*(*this).module_).types, i as usize);
            let supertype = (*type_).supertype;
            let is_final = (*type_).is_final;
            let is_shared = (*type_).is_shared;
            if MjsunitModuleDis_PrintModule_NeededAt::op_index(needed_at, i) > i {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"let ".as_ptr());
                MjsunitNamesProvider::PrintTypeVariableName(
                    Self::names(this),
                    (*this).out_ as *mut StringBuilder,
                    ModuleTypeIndex { base: TypeIndex { index: i } },
                );
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" = ".as_ptr());
            } else {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"/* ".as_ptr());
                MjsunitNamesProvider::PrintTypeVariableName(
                    Self::names(this),
                    (*this).out_ as *mut StringBuilder,
                    ModuleTypeIndex { base: TypeIndex { index: i } },
                );
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" */ ".as_ptr());
            }
            if WasmModule::has_struct((*this).module_, ModuleTypeIndex { base: TypeIndex { index: i } }) {
                let struct_type = *(*type_).struct_type();
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"builder.addStruct({fields: [".as_ptr());
                let mut fi: u32 = 0;
                while fi < StructTypeBase::field_count(struct_type as *const StructTypeBase) {
                    if fi > 0 {
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", ".as_ptr());
                    }
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"makeField(".as_ptr());
                    MjsunitNamesProvider::PrintValueType(
                        Self::names(this),
                        (*this).out_ as *mut StringBuilder,
                        StructType::field(struct_type, fi),
                        kEmitObjects,
                    );
                    op_shl_i8_ptr(
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", ".as_ptr()),
                        if StructTypeBase::mutability(struct_type as *const StructTypeBase, fi) {
                            c"true".as_ptr()
                        } else {
                            c"false".as_ptr()
                        },
                    );
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
                    fi = fi.wrapping_add(1);
                }
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"]".as_ptr());
                if !supertype.op_eq(kNoSuperType) {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", supertype: ".as_ptr());
                    MjsunitNamesProvider::PrintTypeVariableName(
                        Self::names(this),
                        (*this).out_ as *mut StringBuilder,
                        supertype,
                    );
                }
                if is_final {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", final: true".as_ptr());
                }
                if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared) {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", shared: true".as_ptr());
                }
                if TypeDefinition::has_descriptor(type_) {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", descriptor: ".as_ptr());
                    MjsunitNamesProvider::PrintTypeVariableName(
                        Self::names(this),
                        (*this).out_ as *mut StringBuilder,
                        (*type_).descriptor,
                    );
                }
                if TypeDefinition::is_descriptor(type_) {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", describes: ".as_ptr());
                    MjsunitNamesProvider::PrintTypeVariableName(
                        Self::names(this),
                        (*this).out_ as *mut StringBuilder,
                        (*type_).describes,
                    );
                }
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"});".as_ptr());
                MultiLineStringBuilder::NextLine((*this).out_, 0);
            } else if WasmModule::has_array((*this).module_, ModuleTypeIndex { base: TypeIndex { index: i } }) {
                let array_type =
                    *(*vector_TypeDefinition::op_index_const(&raw const (*(*this).module_).types, i as usize))
                        .array_type();
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"builder.addArray(".as_ptr());
                MjsunitNamesProvider::PrintValueType(
                    Self::names(this),
                    (*this).out_ as *mut StringBuilder,
                    (*array_type).element_type(),
                    kEmitObjects,
                );
                let immutable = !(*array_type).base.mutability();
                if immutable
                    || !supertype.op_eq(kNoSuperType)
                    || is_final
                    || *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared)
                {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", {".as_ptr());
                    let mut need_comma = false;
                    if immutable {
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"mutable: false".as_ptr());
                        need_comma = true;
                    }
                    if !supertype.op_eq(kNoSuperType) {
                        if need_comma {
                            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", ".as_ptr());
                        }
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"supertype: ".as_ptr());
                        MjsunitNamesProvider::PrintTypeIndex(
                            Self::names(this),
                            (*this).out_ as *mut StringBuilder,
                            supertype,
                            kEmitObjects,
                        );
                        need_comma = true;
                    }
                    if is_final {
                        if need_comma {
                            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", ".as_ptr());
                        }
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"final: true".as_ptr());
                        need_comma = true;
                    }
                    if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared) {
                        if need_comma {
                            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", ".as_ptr());
                        }
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"shared: true".as_ptr());
                        need_comma = true;
                    }
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"}".as_ptr());
                }
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c");".as_ptr());
                MultiLineStringBuilder::NextLine((*this).out_, 0);
            } else {
                let sig = (*vector_TypeDefinition::op_index_const(&raw const (*(*this).module_).types, i as usize))
                    .function_sig;
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"builder.addType(".as_ptr());
                MjsunitNamesProvider::PrintMakeSignature(Self::names(this), (*this).out_ as *mut StringBuilder, sig);
                if !is_final || !supertype.op_eq(kNoSuperType) {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", ".as_ptr());
                    if !supertype.op_eq(kNoSuperType) {
                        MjsunitNamesProvider::PrintTypeIndex(
                            Self::names(this),
                            (*this).out_ as *mut StringBuilder,
                            supertype,
                            kEmitObjects,
                        );
                    } else {
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"kNoSuperType".as_ptr());
                    }
                    if !is_final || *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared) {
                        op_shl_i8_ptr(
                            (*this).out_ as *mut StringBuilder,
                            if is_final { c", true".as_ptr() } else { c", false".as_ptr() },
                        );
                    }
                    if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const is_shared) {
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", true".as_ptr());
                    }
                }
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c");".as_ptr());
                MultiLineStringBuilder::NextLine((*this).out_, 0);
            }
            if in_explicit_recgroup && i == recgroup.end_type_index.wrapping_sub(1) {
                in_explicit_recgroup = false;
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"builder.endRecGroup();".as_ptr());
                MultiLineStringBuilder::NextLine((*this).out_, 0);
                recgroup = OffsetsProvider::recgroup(&raw mut (*this).offsets_, recgroup_index);
                recgroup_index = recgroup_index.wrapping_add(1);
            }
            i = i.wrapping_add(1);
        }
        while OffsetsProvider_RecGroup::valid(&raw mut recgroup) {
            // There could be empty recgroups at the end of the type section.
            op_shl_i8_ptr(
                (*this).out_ as *mut StringBuilder,
                c"builder.startRecgroup();\nbuilder.endRecGroup();".as_ptr(),
            );
            MultiLineStringBuilder::NextLine((*this).out_, 0);
            recgroup = OffsetsProvider::recgroup(&raw mut (*this).offsets_, recgroup_index);
            recgroup_index = recgroup_index.wrapping_add(1);
        }
        // Imports.
        for imported in rt::each(
            vector_WasmImport::begin_const(&raw const (*(*this).module_).import_table).__i_,
            vector_WasmImport::end_const(&raw const (*(*this).module_).import_table).__i_,
        ) {
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"let ".as_ptr());
            match (*imported).kind {
                kExternalFunction | kExternalExactFunction => {
                    MjsunitNamesProvider::PrintFunctionVariableName(
                        Self::names(this),
                        (*this).out_ as *mut StringBuilder,
                        (*imported).index,
                    );
                    op_shl(
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" = builder.addImport('".as_ptr()),
                        Self::V(this, (*imported).module_name),
                    );
                    op_shl_i8_ptr(
                        op_shl(
                            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"', '".as_ptr()),
                            Self::V(this, (*imported).field_name),
                        ),
                        c"', ".as_ptr(),
                    );
                    MjsunitNamesProvider::PrintTypeIndex(
                        Self::names(this),
                        (*this).out_ as *mut StringBuilder,
                        (*vector_WasmFunction::op_index_const(
                            &raw const (*(*this).module_).functions,
                            (*imported).index as usize,
                        ))
                        .sig_index,
                        kEmitObjects,
                    );
                    if (*imported).kind == kExternalExactFunction {
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", kExternalExactFunction".as_ptr());
                    }
                }
                kExternalTable => {
                    MjsunitNamesProvider::PrintTableName(
                        Self::names(this),
                        (*this).out_ as *mut StringBuilder,
                        (*imported).index,
                    );
                    op_shl(
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" = builder.addImportedTable('".as_ptr()),
                        Self::V(this, (*imported).module_name),
                    );
                    op_shl_i8_ptr(
                        op_shl(
                            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"', '".as_ptr()),
                            Self::V(this, (*imported).field_name),
                        ),
                        c"', ".as_ptr(),
                    );
                    let table = vector_WasmTable::op_index_const(
                        &raw const (*(*this).module_).tables,
                        (*imported).index as usize,
                    );
                    op_shl_i8_ptr(
                        op_shl_u32((*this).out_ as *mut StringBuilder, (*table).initial_size),
                        c", ".as_ptr(),
                    );
                    if (*table).has_maximum_size {
                        op_shl_i8_ptr(
                            crate::src::wasm::wasm_disassembler_impl::op_shl(
                                (*this).out_ as *mut StringBuilder,
                                (*table).maximum_size,
                            ),
                            c", ".as_ptr(),
                        );
                    } else {
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"undefined, ".as_ptr());
                    }
                    MjsunitNamesProvider::PrintValueType(
                        Self::names(this),
                        (*this).out_ as *mut StringBuilder,
                        (*table).type_,
                        kEmitObjects,
                    );
                    op_shl_i8_ptr(
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", /*shared*/ ".as_ptr()),
                        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*table).shared) {
                            c"true".as_ptr()
                        } else {
                            c"false".as_ptr()
                        },
                    );
                    if WasmTable::is_table64(table) {
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", true".as_ptr());
                    }
                }
                kExternalGlobal => {
                    MjsunitNamesProvider::PrintGlobalName(
                        Self::names(this),
                        (*this).out_ as *mut StringBuilder,
                        (*imported).index,
                    );
                    op_shl(
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" = builder.addImportedGlobal('".as_ptr()),
                        Self::V(this, (*imported).module_name),
                    );
                    op_shl_i8_ptr(
                        op_shl(
                            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"', '".as_ptr()),
                            Self::V(this, (*imported).field_name),
                        ),
                        c"', ".as_ptr(),
                    );
                    let global = vector_WasmGlobal::op_index_const(
                        &raw const (*(*this).module_).globals,
                        (*imported).index as usize,
                    );
                    MjsunitNamesProvider::PrintValueType(
                        Self::names(this),
                        (*this).out_ as *mut StringBuilder,
                        (*global).type_,
                        kEmitObjects,
                    );
                    if (*global).mutability
                        || *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*global).shared)
                    {
                        op_shl_i8_ptr(
                            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", ".as_ptr()),
                            if (*global).mutability { c"true".as_ptr() } else { c"false".as_ptr() },
                        );
                    }
                    if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*global).shared) {
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", true".as_ptr());
                    }
                }
                kExternalMemory => {
                    MjsunitNamesProvider::PrintMemoryName(
                        Self::names(this),
                        (*this).out_ as *mut StringBuilder,
                        (*imported).index,
                    );
                    op_shl(
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" = builder.addImportedMemory('".as_ptr()),
                        Self::V(this, (*imported).module_name),
                    );
                    op_shl_i8_ptr(
                        op_shl(
                            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"', '".as_ptr()),
                            Self::V(this, (*imported).field_name),
                        ),
                        c"', ".as_ptr(),
                    );
                    let memory = vector_WasmMemory::op_index_const(
                        &raw const (*(*this).module_).memories,
                        (*imported).index as usize,
                    );
                    op_shl_i8_ptr(
                        op_shl_u32((*this).out_ as *mut StringBuilder, (*memory).initial_pages),
                        c", ".as_ptr(),
                    );
                    if (*memory).has_maximum_pages {
                        op_shl_i8_ptr(
                            crate::src::wasm::wasm_disassembler_impl::op_shl(
                                (*this).out_ as *mut StringBuilder,
                                (*memory).maximum_pages,
                            ),
                            c", ".as_ptr(),
                        );
                    } else {
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"undefined, ".as_ptr());
                    }
                    op_shl_i8_ptr(
                        (*this).out_ as *mut StringBuilder,
                        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*memory).is_shared) {
                            c"true".as_ptr()
                        } else {
                            c"false".as_ptr()
                        },
                    );
                    if WasmMemory::is_memory64(memory) {
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", true".as_ptr());
                    }
                }
                kExternalTag => {
                    MjsunitNamesProvider::PrintTagName(
                        Self::names(this),
                        (*this).out_ as *mut StringBuilder,
                        (*imported).index,
                    );
                    op_shl(
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" = builder.addImportedTag('".as_ptr()),
                        Self::V(this, (*imported).module_name),
                    );
                    op_shl_i8_ptr(
                        op_shl(
                            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"', '".as_ptr()),
                            Self::V(this, (*imported).field_name),
                        ),
                        c"', ".as_ptr(),
                    );
                    MjsunitNamesProvider::PrintTypeIndex(
                        Self::names(this),
                        (*this).out_ as *mut StringBuilder,
                        (*vector_WasmTag::op_index_const(
                            &raw const (*(*this).module_).tags,
                            (*imported).index as usize,
                        ))
                        .sig_index,
                        kEmitObjects,
                    );
                }
                _ => {}
            }
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c");".as_ptr());
            MultiLineStringBuilder::NextLine((*this).out_, 0);
        }
        // Declare functions (without bodies).
        //
        // TODO(jkummerow): We need function variables to be defined in case they
        // are used by init expressions, element segments, or in function bodies.
        // For now, we just declare all functions up front. We could do this
        // selectively (in the interest of conciseness), if we performed a pre-scan
        // of the module to find functions that are referenced by index anywhere.
        //
        // For testing, we ensure that the order of exports remains the same.
        // So when there are non-function imports, we don't annotate functions
        // as exported right away, but postpone that until the exports section.
        // This behavior is not required for correctness, it just helps with
        // differential testing (roundtripping a module through `wami --mjsunit`
        // and `d8 --dump-wasm-module`).
        let mut export_functions_late = false;
        for ex in rt::each(
            vector_WasmExport::begin_const(&raw const (*(*this).module_).export_table).__i_,
            vector_WasmExport::end_const(&raw const (*(*this).module_).export_table).__i_,
        ) {
            if (*ex).kind != kExternalFunction
                || (*vector_WasmFunction::op_index_const(&raw const (*(*this).module_).functions, (*ex).index as usize))
                    .imported
            {
                export_functions_late = true;
                break;
            }
        }
        for func in rt::each(
            vector_WasmFunction::begin_const(&raw const (*(*this).module_).functions).__i_,
            vector_WasmFunction::end_const(&raw const (*(*this).module_).functions).__i_,
        ) {
            if (*func).imported {
                continue;
            }
            let index = (*func).func_index;
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"let ".as_ptr());
            MjsunitNamesProvider::PrintFunctionVariableName(
                Self::names(this),
                (*this).out_ as *mut StringBuilder,
                index,
            );
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" = builder.addFunction(".as_ptr());
            if MjsunitNamesProvider::HasFunctionName(Self::names(this), index) {
                crate::src::wasm::string_builder::op_shl((*this).out_ as *mut StringBuilder, b'"' as i8);
                MjsunitNamesProvider::PrintFunctionName(Self::names(this), (*this).out_ as *mut StringBuilder, index);
                crate::src::wasm::string_builder::op_shl((*this).out_ as *mut StringBuilder, b'"' as i8);
            } else {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"undefined".as_ptr());
            }
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", ".as_ptr());
            op_shl_u32(
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"$sig".as_ptr()),
                (*func).sig_index.base.index,
            );
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
            if (*func).exported && !export_functions_late {
                for ex in rt::each(
                    vector_WasmExport::begin_const(&raw const (*(*this).module_).export_table).__i_,
                    vector_WasmExport::end_const(&raw const (*(*this).module_).export_table).__i_,
                ) {
                    if (*ex).kind != kExternalFunction || (*ex).index != index {
                        continue;
                    }
                    if MjsunitNamesProvider::FunctionNameEquals(Self::names(this), index, (*ex).name) {
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c".exportFunc()".as_ptr());
                    } else {
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c".exportAs('".as_ptr());
                        Self::PrintName(this, (*ex).name);
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"')".as_ptr());
                    }
                }
            }
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c";".as_ptr());
            MultiLineStringBuilder::NextLine((*this).out_, 0);
        }
        // Start function.
        if (*(*this).module_).start_function_index >= 0 {
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"builder.addStart(".as_ptr());
            MjsunitNamesProvider::PrintFunctionReference(
                Self::names(this),
                (*this).out_ as *mut StringBuilder,
                (*(*this).module_).start_function_index as u32,
            );
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c");".as_ptr());
            MultiLineStringBuilder::NextLine((*this).out_, 0);
        }
        // Memories.
        for memory in rt::each(
            vector_WasmMemory::begin_const(&raw const (*(*this).module_).memories).__i_,
            vector_WasmMemory::end_const(&raw const (*(*this).module_).memories).__i_,
        ) {
            if (*memory).imported {
                continue;
            }
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"let ".as_ptr());
            MjsunitNamesProvider::PrintMemoryName(
                Self::names(this),
                (*this).out_ as *mut StringBuilder,
                (*memory).index,
            );
            if WasmMemory::is_memory64(memory) {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" = builder.addMemory64(".as_ptr());
            } else {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" = builder.addMemory(".as_ptr());
            }
            op_shl_u32((*this).out_ as *mut StringBuilder, (*memory).initial_pages);
            if (*memory).has_maximum_pages {
                crate::src::wasm::wasm_disassembler_impl::op_shl(
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", ".as_ptr()),
                    (*memory).maximum_pages,
                );
            } else {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", undefined".as_ptr());
            }
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*memory).is_shared) {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", true".as_ptr());
            }
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c");".as_ptr());
            MultiLineStringBuilder::NextLine((*this).out_, 0);
        }
        // Data segments.
        let mut i: u32 = 0;
        while (i as usize) < vector_WasmDataSegment::size(&raw const (*(*this).module_).data_segments) {
            let segment =
                vector_WasmDataSegment::op_index_const(&raw const (*(*this).module_).data_segments, i as usize);
            let data = (*this)
                .wire_bytes_
                .module_bytes()
                .SubVector((*segment).source.offset() as usize, (*segment).source.end_offset() as usize);
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"let ".as_ptr());
            MjsunitNamesProvider::PrintDataSegmentName(Self::names(this), (*this).out_ as *mut StringBuilder, i);
            if (*segment).active {
                op_shl_i8_ptr(
                    op_shl_u32(
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" = builder.addActiveDataSegment(".as_ptr()),
                        (*segment).memory_index,
                    ),
                    c", ".as_ptr(),
                );
                Self::DecodeAndAppendInitExpr(this, (*segment).dest_addr, kWasmI32.to_ValueType());
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", ".as_ptr());
            } else {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" = builder.addPassiveDataSegment(".as_ptr());
            }
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"[".as_ptr());
            let num_bytes = data.size() as u32;
            if num_bytes > 0 {
                op_shl_u32((*this).out_ as *mut StringBuilder, *data.op_index(0) as u32);
            }
            for j in 1..num_bytes {
                op_shl_u32(
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", ".as_ptr()),
                    *data.op_index(j as usize) as u32,
                );
            }
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"]".as_ptr());
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*segment).shared) {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", true".as_ptr());
            }
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c");".as_ptr());
            MultiLineStringBuilder::NextLine((*this).out_, 0);
            i = i.wrapping_add(1);
        }
        // Stringref literals.
        let mut i: u32 = 0;
        while (i as usize) < vector_WasmStringRefLiteral::size(&raw const (*(*this).module_).stringref_literals) {
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"let ".as_ptr());
            MjsunitNamesProvider::PrintStringLiteralName(Self::names(this), (*this).out_ as *mut StringBuilder, i);
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" = builder.addLiteralStringRef(\"".as_ptr());
            let lit = *vector_WasmStringRefLiteral::op_index_const(
                &raw const (*(*this).module_).stringref_literals,
                i as usize,
            );
            PrintStringAsJSON((*this).out_ as *mut StringBuilder, (*this).wire_bytes_.start(), lit.source);
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"\");".as_ptr());
            MultiLineStringBuilder::NextLine((*this).out_, 0);
            i = i.wrapping_add(1);
        }
        // Globals.
        let mut i = (*(*this).module_).num_imported_globals;
        while (i as usize) < vector_WasmGlobal::size(&raw const (*(*this).module_).globals) {
            let global = vector_WasmGlobal::op_index_const(&raw const (*(*this).module_).globals, i as usize);
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"let ".as_ptr());
            MjsunitNamesProvider::PrintGlobalName(Self::names(this), (*this).out_ as *mut StringBuilder, i);
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" = builder.addGlobal(".as_ptr());
            MjsunitNamesProvider::PrintValueType(
                Self::names(this),
                (*this).out_ as *mut StringBuilder,
                (*global).type_,
                kEmitObjects,
            );
            op_shl_i8_ptr(
                op_shl_i8_ptr(
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", ".as_ptr()),
                    if (*global).mutability { c"true".as_ptr() } else { c"false".as_ptr() },
                ),
                c", ".as_ptr(),
            );
            op_shl_i8_ptr(
                op_shl_i8_ptr(
                    (*this).out_ as *mut StringBuilder,
                    if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*global).shared) {
                        c"true".as_ptr()
                    } else {
                        c"false".as_ptr()
                    },
                ),
                c", ".as_ptr(),
            );
            Self::DecodeAndAppendInitExpr(this, (*global).init, (*global).type_);
            if !MjsunitModuleDis_PrintModule_kMaintainExportOrder && (*global).exported {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c").exportAs('".as_ptr());
                Self::PrintExportName(this, kExternalGlobal, i);
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"'".as_ptr());
            }
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c");".as_ptr());
            MultiLineStringBuilder::NextLine((*this).out_, 0);
            i = i.wrapping_add(1);
        }
        // Tables.
        let mut i = (*(*this).module_).num_imported_tables;
        while (i as usize) < vector_WasmTable::size(&raw const (*(*this).module_).tables) {
            let table = vector_WasmTable::op_index_const(&raw const (*(*this).module_).tables, i as usize);
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"let ".as_ptr());
            MjsunitNamesProvider::PrintTableName(Self::names(this), (*this).out_ as *mut StringBuilder, i);
            if WasmTable::is_table64(table) {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" = builder.addTable64(".as_ptr());
            } else {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" = builder.addTable(".as_ptr());
            }
            MjsunitNamesProvider::PrintValueType(
                Self::names(this),
                (*this).out_ as *mut StringBuilder,
                (*table).type_,
                kEmitObjects,
            );
            op_shl_i8_ptr(
                op_shl_u32(op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", ".as_ptr()), (*table).initial_size),
                c", ".as_ptr(),
            );
            if (*table).has_maximum_size {
                crate::src::wasm::wasm_disassembler_impl::op_shl(
                    (*this).out_ as *mut StringBuilder,
                    (*table).maximum_size,
                );
            } else {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"undefined".as_ptr());
            }
            if (*table).initial_value.is_set() {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", ".as_ptr());
                Self::DecodeAndAppendInitExpr(this, (*table).initial_value, (*table).type_);
            } else if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*table).shared) {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", undefined".as_ptr());
            }
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*table).shared) {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", true".as_ptr());
            }
            if !MjsunitModuleDis_PrintModule_kMaintainExportOrder && (*table).exported {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c").exportAs('".as_ptr());
                Self::PrintExportName(this, kExternalTable, i);
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"'".as_ptr());
            }
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c");".as_ptr());
            MultiLineStringBuilder::NextLine((*this).out_, 0);
            i = i.wrapping_add(1);
        }
        // Element segments.
        let mut i: u32 = 0;
        while (i as usize) < vector_WasmElemSegment::size(&raw const (*(*this).module_).elem_segments) {
            {
                let segment =
                    vector_WasmElemSegment::op_index_const(&raw const (*(*this).module_).elem_segments, i as usize);
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"let ".as_ptr());
                MjsunitNamesProvider::PrintElementSegmentName(Self::names(this), (*this).out_ as *mut StringBuilder, i);
                if (*segment).status == WasmElemSegment::kStatusActive {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" = builder.addActiveElementSegment(".as_ptr());
                    MjsunitNamesProvider::PrintTableReference(
                        Self::names(this),
                        (*this).out_ as *mut StringBuilder,
                        (*segment).table_index,
                    );
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", ".as_ptr());
                    Self::DecodeAndAppendInitExpr(this, (*segment).offset, kWasmI32.to_ValueType());
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", ".as_ptr());
                } else if (*segment).status == WasmElemSegment::kStatusPassive {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" = builder.addPassiveElementSegment(".as_ptr());
                } else {
                    op_shl_i8_ptr(
                        (*this).out_ as *mut StringBuilder,
                        c" = builder.addDeclarativeElementSegment(".as_ptr(),
                    );
                }
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"[".as_ptr());
                let mut unused_detected_features = WasmDetectedFeatures::new();
                rt::local!(decoder, ModuleDecoderImpl);
                ModuleDecoderImpl::ctor(
                    decoder,
                    WasmEnabledFeatures::All(),
                    (*this).wire_bytes_.module_bytes(),
                    &raw mut unused_detected_features,
                    *ITracer_NoTrace.p(),
                );
                let _decoder = rt::guard(decoder);
                // This implementation detail is load-bearing: if we simply let the
                // {decoder} start at this offset, it could produce WireBytesRefs that
                // start at offset 0, which violates DCHECK-guarded assumptions.
                Decoder::consume_bytes(
                    decoder as *mut Decoder,
                    (*segment).elements_wire_bytes_offset,
                    c"skip".as_ptr(),
                );
                let mut j: u32 = 0;
                while j < (*segment).element_count {
                    if j > 0 {
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", ".as_ptr());
                    }
                    let expr = ModuleDecoderImpl::consume_element_segment_entry(
                        decoder,
                        (*this).module_ as *mut WasmModule,
                        segment,
                    );
                    if (*segment).element_type == WasmElemSegment::kExpressionElements {
                        Self::DecodeAndAppendInitExpr(this, expr, (*segment).type_);
                    } else {
                        MjsunitNamesProvider::PrintFunctionReference(
                            Self::names(this),
                            (*this).out_ as *mut StringBuilder,
                            expr.index(),
                        );
                    }
                    j = j.wrapping_add(1);
                }
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"]".as_ptr());
                if (*segment).element_type == WasmElemSegment::kExpressionElements {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", ".as_ptr());
                    MjsunitNamesProvider::PrintValueType(
                        Self::names(this),
                        (*this).out_ as *mut StringBuilder,
                        (*segment).type_,
                        kEmitObjects,
                    );
                }
                if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*segment).shared) {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c", true".as_ptr());
                }
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c");".as_ptr());
                MultiLineStringBuilder::NextLine((*this).out_, 0);
            }
            i = i.wrapping_add(1);
        }
        // Tags.
        let mut i = (*(*this).module_).num_imported_tags;
        while (i as usize) < vector_WasmTag::size(&raw const (*(*this).module_).tags) {
            let tag = vector_WasmTag::op_index_const(&raw const (*(*this).module_).tags, i as usize);
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"let ".as_ptr());
            MjsunitNamesProvider::PrintTagName(Self::names(this), (*this).out_ as *mut StringBuilder, i);
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" = builder.addTag(".as_ptr());
            // The signature was already emitted as one of the types.
            // TODO(jkummerow): For conciseness, consider pre-scanning signatures
            // that are only used by tags, and using {PrintMakeSignature(
            // tag.ToFunctionSig())} here.
            MjsunitNamesProvider::PrintSigType(
                Self::names(this),
                (*this).out_ as *mut StringBuilder,
                (*tag).sig_index,
                kEmitObjects,
            );
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c");".as_ptr());
            MultiLineStringBuilder::NextLine((*this).out_, 0);
            i = i.wrapping_add(1);
        }
        // Functions.
        for func in rt::each(
            vector_WasmFunction::begin_const(&raw const (*(*this).module_).functions).__i_,
            vector_WasmFunction::end_const(&raw const (*(*this).module_).functions).__i_,
        ) {
            if (*func).imported {
                continue;
            }
            let index = (*func).func_index;
            // Header and signature.
            MultiLineStringBuilder::NextLine((*this).out_, 0);
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"// func ".as_ptr());
            NamesProvider::PrintFunctionName(
                (*this).names_provider_,
                (*this).out_ as *mut StringBuilder,
                index,
                NamesProvider::kDevTools,
                NamesProvider::kDontPrintIndex,
            );
            MjsunitNamesProvider::PrintSignatureComment(
                Self::names(this),
                (*this).out_ as *mut StringBuilder,
                (*func).sig,
            );
            MultiLineStringBuilder::NextLine((*this).out_, 0);
            MjsunitNamesProvider::PrintFunctionVariableName(
                Self::names(this),
                (*this).out_ as *mut StringBuilder,
                index,
            );
            let func_code = (*this).wire_bytes_.GetFunctionBytes(func);
            // Locals and body.
            let mut detected = WasmDetectedFeatures::new();
            rt::local!(d, MjsunitFunctionDis);
            MjsunitFunctionDis::ctor(
                d,
                &raw mut (*this).zone_,
                (*this).module_,
                index,
                &raw mut detected,
                (*func).sig,
                func_code.begin(),
                func_code.end(),
                (*func).code.offset(),
                &raw mut (*this).mjsunit_names_,
                Indentation::new(2, 2),
            );
            let _d = rt::guard(d);
            MjsunitFunctionDis::WriteMjsunit(d, (*this).out_);
            if Decoder::failed(d as *const Decoder) {
                (*this).has_error_ = true;
            }
        }
        MultiLineStringBuilder::NextLine((*this).out_, 0);
        // Exports.
        let mut added_any_export = false;
        for ex in rt::each(
            vector_WasmExport::begin_const(&raw const (*(*this).module_).export_table).__i_,
            vector_WasmExport::end_const(&raw const (*(*this).module_).export_table).__i_,
        ) {
            match (*ex).kind {
                kExternalFunction => {
                    if !export_functions_late
                        && !(*vector_WasmFunction::op_index_const(
                            &raw const (*(*this).module_).functions,
                            (*ex).index as usize,
                        ))
                        .imported
                    {
                        // Handled above.
                        continue;
                    }
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"builder.addExport('".as_ptr());
                    Self::PrintName(this, (*ex).name);
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"', ".as_ptr());
                    MjsunitNamesProvider::PrintFunctionReference(
                        Self::names(this),
                        (*this).out_ as *mut StringBuilder,
                        (*ex).index,
                    );
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c");".as_ptr());
                }
                kExternalMemory => {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"builder.exportMemoryAs('".as_ptr());
                    Self::PrintName(this, (*ex).name);
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"', ".as_ptr());
                    MjsunitNamesProvider::PrintMemoryName(
                        Self::names(this),
                        (*this).out_ as *mut StringBuilder,
                        (*ex).index,
                    );
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c");".as_ptr());
                }
                kExternalGlobal => {
                    if !MjsunitModuleDis_PrintModule_kMaintainExportOrder
                        && (*ex).index >= (*(*this).module_).num_imported_globals
                    {
                        continue;
                    }
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"builder.addExportOfKind('".as_ptr());
                    Self::PrintName(this, (*ex).name);
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"', kExternalGlobal, ".as_ptr());
                    MjsunitNamesProvider::PrintGlobalReference(
                        Self::names(this),
                        (*this).out_ as *mut StringBuilder,
                        (*ex).index,
                    );
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c");".as_ptr());
                }
                kExternalTable => {
                    if !MjsunitModuleDis_PrintModule_kMaintainExportOrder
                        && (*ex).index >= (*(*this).module_).num_imported_tables
                    {
                        continue;
                    }
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"builder.addExportOfKind('".as_ptr());
                    Self::PrintName(this, (*ex).name);
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"', kExternalTable, ".as_ptr());
                    MjsunitNamesProvider::PrintTableReference(
                        Self::names(this),
                        (*this).out_ as *mut StringBuilder,
                        (*ex).index,
                    );
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c");".as_ptr());
                }
                kExternalTag => {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"builder.addExportOfKind('".as_ptr());
                    Self::PrintName(this, (*ex).name);
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"', kExternalTag, ".as_ptr());
                    MjsunitNamesProvider::PrintTagName(
                        Self::names(this),
                        (*this).out_ as *mut StringBuilder,
                        (*ex).index,
                    );
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c");".as_ptr());
                }
                kExternalExactFunction => {
                    // We could support this if we needed to, using {addExportOfKind()}.
                    op_shl_i8_ptr(
                        (*this).out_ as *mut StringBuilder,
                        c"ERROR: 'exact function' is illegal as an export kind".as_ptr(),
                    );
                    rt::fatal!(V8_Fatal, c"unreachable code");
                }
                _ => {}
            }
            MultiLineStringBuilder::NextLine((*this).out_, 0);
            added_any_export = true;
        }
        // Instantiate and invoke.
        if added_any_export {
            MultiLineStringBuilder::NextLine((*this).out_, 0);
        }
        op_shl_i8_ptr(
            (*this).out_ as *mut StringBuilder,
            c"let kBuiltins = { builtins: ['js-string', 'text-decoder', 'text-encoder'] };\n".as_ptr(),
        );
        let compiles = !(*this).has_error_;
        if compiles {
            op_shl_i8_ptr(
                (*this).out_ as *mut StringBuilder,
                c"const instance = builder.instantiate({}, kBuiltins);\n".as_ptr(),
            );
            if emit_call_main {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"try {\n  print(instance.exports.main(1, 2, 3));\n} catch (e) {\n  print('caught exception', e);\n}".as_ptr());
            }
            MultiLineStringBuilder::NextLine((*this).out_, 0);
        } else {
            op_shl_i8_ptr(
                (*this).out_ as *mut StringBuilder,
                c"assertThrows(() => builder.instantiate({}, kBuiltins), WebAssembly.CompileError);".as_ptr(),
            );
            MultiLineStringBuilder::NextLine((*this).out_, 0);
        }
    }
}

// Types.
// TODO(14616): Support shared types.

/// Support self-referential and mutually-recursive types.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct MjsunitModuleDis_PrintModule_NeededAt {
    pub needed_at_: vector_BigO,
}

impl rt::Destroy for MjsunitModuleDis_PrintModule_NeededAt {
    #[inline(always)]
    unsafe fn destroy(this: *mut MjsunitModuleDis_PrintModule_NeededAt) {
        MjsunitModuleDis_PrintModule_NeededAt::dtor(this)
    }
}

impl MjsunitModuleDis_PrintModule_NeededAt {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_BigO::__Cr_dtor_6810b(&raw mut (*this).needed_at_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, num_types: usize) {
        vector_BigO::__Cr_ctor_usize_T_653eb(&raw mut (*this).needed_at_, num_types, kMaxUInt32_.p());
    }

    #[inline]
    pub unsafe fn Record_ModuleTypeIndex(this: *mut Self, needed: ModuleTypeIndex, here: u32) {
        if needed.base.index < here {
            return;
        }
        if *vector_BigO::op_index(&raw mut (*this).needed_at_, needed.base.index as usize) < here {
            return;
        }
        *vector_BigO::op_index(&raw mut (*this).needed_at_, needed.base.index as usize) = here;
    }

    #[inline]
    pub unsafe fn Record(this: *mut Self, vt: ValueType, here: u32) {
        if !vt.base.has_index() {
            return;
        }
        Self::Record_ModuleTypeIndex(this, vt.ref_index(), here);
    }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, index: u32) -> u32 {
        *vector_BigO::op_index(&raw mut (*this).needed_at_, index as usize)
    }
}

/// Declare functions (without bodies).
///
/// TODO(jkummerow): We need function variables to be defined in case they
/// are used by init expressions, element segments, or in function bodies.
/// For now, we just declare all functions up front. We could do this
/// selectively (in the interest of conciseness), if we performed a pre-scan
/// of the module to find functions that are referenced by index anywhere.
///
/// For testing, we ensure that the order of exports remains the same.
/// So when there are non-function imports, we don't annotate functions
/// as exported right away, but postpone that until the exports section.
/// This behavior is not required for correctness, it just helps with
/// differential testing (roundtripping a module through `wami --mjsunit`
/// and `d8 --dump-wasm-module`).
pub const MjsunitModuleDis_PrintModule_kMaintainExportOrder: bool = true;

impl MjsunitModuleDis {
    #[inline]
    pub unsafe fn V(this: *mut Self, ref_: WireBytesRef) -> base_Vector_d161b<i8> {
        base_Vector_d161b::<i8>::new_T_usize(
            ((*this).wire_bytes_.start() as *const i8).offset(ref_.offset() as isize),
            ref_.length() as usize,
        )
    }

    #[inline]
    pub unsafe fn PrintName(this: *mut Self, ref_: WireBytesRef) {
        StringBuilder::write_u8_ptr(
            (*this).out_ as *mut StringBuilder,
            (*this).wire_bytes_.start().offset(ref_.offset() as isize),
            ref_.length() as usize,
        );
    }

    #[inline]
    pub unsafe fn PrintExportName(this: *mut Self, kind: ImportExportKindCode, index: u32) {
        for ex in rt::each(
            vector_WasmExport::begin_const(&raw const (*(*this).module_).export_table).__i_,
            vector_WasmExport::end_const(&raw const (*(*this).module_).export_table).__i_,
        ) {
            if (*ex).kind != kind || (*ex).index != index {
                continue;
            }
            Self::PrintName(this, (*ex).name);
        }
    }

    #[inline]
    pub unsafe fn DecodeAndAppendInitExpr(this: *mut Self, init: ConstantExpression, expected: ValueType) {
        match init.kind() {
            constant_expression_kind::kEmpty => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            constant_expression_kind::kI32Const => {
                op_shl_i8_ptr(
                    op_shl_i32(
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"wasmI32Const(".as_ptr()),
                        init.i32_value(),
                    ),
                    c")".as_ptr(),
                );
            }
            constant_expression_kind::kRefNull => {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"[kExprRefNull, ".as_ptr());
                MjsunitNamesProvider::PrintHeapType(
                    Self::names(this),
                    (*this).out_ as *mut StringBuilder,
                    init.type_(),
                    kEmitWireBytes,
                );
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"]".as_ptr());
            }
            constant_expression_kind::kRefFunc => {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"[kExprRefFunc, ".as_ptr());
                MjsunitNamesProvider::PrintFunctionReferenceLeb(
                    Self::names(this),
                    (*this).out_ as *mut StringBuilder,
                    init.index(),
                );
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"]".as_ptr());
            }
            constant_expression_kind::kWireBytesRef => {
                let ref_ = ConstantExpression::wire_bytes_ref(&raw const init);
                let start = (*this).wire_bytes_.start().offset(ref_.offset() as isize);
                let end = start.offset(ref_.length() as isize);
                let mut sig = rt::room!(FixedSizeSignature_ValueType_1);
                internal_FixedSizeSignature_bf14f::<ValueType>::Returns_ValueType(&raw mut sig, expected);
                let mut detected = WasmDetectedFeatures::new();
                rt::local!(d, MjsunitFunctionDis);
                MjsunitFunctionDis::ctor(
                    d,
                    &raw mut (*this).zone_,
                    (*this).module_,
                    0,
                    &raw mut detected,
                    &raw mut sig as *const Signature<ValueType>,
                    start,
                    end,
                    ref_.offset(),
                    &raw mut (*this).mjsunit_names_,
                    Indentation::new(0, 0),
                );
                let _d = rt::guard(d);
                MjsunitFunctionDis::DecodeGlobalInitializer(d, (*this).out_ as *mut StringBuilder);
                if Decoder::failed(d as *const Decoder) {
                    (*this).has_error_ = true;
                }
            }
            _ => {}
        }
    }

    #[inline]
    pub unsafe fn names(this: *mut Self) -> *mut MjsunitNamesProvider { &raw mut (*this).mjsunit_names_ }
}
