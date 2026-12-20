// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/x64/instruction-scheduler-x64.cc

use crate::lib::__utility::pair::pair;
use crate::lib::array::__Cr_to_array_T_584_998ed;
use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::backend::instruction::{Instruction, InstructionOperand};
use crate::src::compiler::backend::instruction_codes::{
    kAVXFloat32Add, kAVXFloat32Cmp, kAVXFloat32Div, kAVXFloat32Mul, kAVXFloat32Sub, kAVXFloat64Add, kAVXFloat64Cmp,
    kAVXFloat64Div, kAVXFloat64Mul, kAVXFloat64Sub, kArchAbortCSADcheck, kArchAtomicStoreSkippedWriteBarrier,
    kArchAtomicStoreWithWriteBarrier, kArchBinarySearchSwitch, kArchCallBuiltinPointer, kArchCallCFunction,
    kArchCallCodeObject, kArchCallJSFunction, kArchCallWasmFunction, kArchCallWasmFunctionIndirect, kArchComment,
    kArchDebugBreak, kArchDeoptimize, kArchFramePointer, kArchJmp, kArchLoadTrustedPointer, kArchNop,
    kArchParentFramePointer, kArchPause, kArchPrepareCallCFunction, kArchPrepareTailCall, kArchRestoreCallerRegisters,
    kArchRet, kArchRootPointer, kArchSaveCallerRegisters, kArchSetStackPointer, kArchStackCheckOffset,
    kArchStackPointer, kArchStackPointerGreaterThan, kArchStackSlot, kArchStoreSkippedWriteBarrier,
    kArchStoreTrustedSkippedWriteBarrier, kArchStoreTrustedWithWriteBarrier, kArchStoreWithWriteBarrier,
    kArchTableSwitch, kArchTailCallAddress, kArchTailCallCodeObject, kArchTailCallWasm, kArchTailCallWasmIndirect,
    kArchTrap, kArchTruncateDoubleToI, kAtomicAddInt16, kAtomicAddInt8, kAtomicAddUint16, kAtomicAddUint8,
    kAtomicAddWord32, kAtomicAndInt16, kAtomicAndInt8, kAtomicAndUint16, kAtomicAndUint8, kAtomicAndWord32,
    kAtomicCompareExchangeInt16, kAtomicCompareExchangeInt8, kAtomicCompareExchangeUint16, kAtomicCompareExchangeUint8,
    kAtomicCompareExchangeWithWriteBarrier, kAtomicCompareExchangeWord32, kAtomicExchangeInt16, kAtomicExchangeInt8,
    kAtomicExchangeUint16, kAtomicExchangeUint8, kAtomicExchangeWithWriteBarrier, kAtomicExchangeWord32,
    kAtomicLoadInt16, kAtomicLoadInt8, kAtomicLoadUint16, kAtomicLoadUint8, kAtomicLoadWord32, kAtomicOrInt16,
    kAtomicOrInt8, kAtomicOrUint16, kAtomicOrUint8, kAtomicOrWord32, kAtomicStoreWord16, kAtomicStoreWord32,
    kAtomicStoreWord8, kAtomicSubInt16, kAtomicSubInt8, kAtomicSubUint16, kAtomicSubUint8, kAtomicSubWord32,
    kAtomicXorInt16, kAtomicXorInt8, kAtomicXorUint16, kAtomicXorUint8, kAtomicXorWord32, kIeee754Float64Acos,
    kIeee754Float64Acosh, kIeee754Float64Asin, kIeee754Float64Asinh, kIeee754Float64Atan, kIeee754Float64Atan2,
    kIeee754Float64Atanh, kIeee754Float64Cbrt, kIeee754Float64Cos, kIeee754Float64Cosh, kIeee754Float64Exp,
    kIeee754Float64Expm1, kIeee754Float64Log, kIeee754Float64Log10, kIeee754Float64Log1p, kIeee754Float64Log2,
    kIeee754Float64Pow, kIeee754Float64Sin, kIeee754Float64Sinh, kIeee754Float64Tan, kIeee754Float64Tanh, kMode_None,
    kSSEFloat16RawBitsToFloat64, kSSEFloat32Add, kSSEFloat32Cmp, kSSEFloat32Div, kSSEFloat32Max, kSSEFloat32Min,
    kSSEFloat32Mul, kSSEFloat32Round, kSSEFloat32Sqrt, kSSEFloat32Sub, kSSEFloat32ToFloat64, kSSEFloat32ToInt32,
    kSSEFloat32ToInt64, kSSEFloat32ToUint32, kSSEFloat32ToUint64, kSSEFloat64Add, kSSEFloat64Cmp, kSSEFloat64Div,
    kSSEFloat64ExtractHighWord32, kSSEFloat64ExtractLowWord32, kSSEFloat64InsertHighWord32, kSSEFloat64InsertLowWord32,
    kSSEFloat64LoadLowWord32, kSSEFloat64Max, kSSEFloat64Min, kSSEFloat64Mod, kSSEFloat64Mul, kSSEFloat64Round,
    kSSEFloat64SilenceNaN, kSSEFloat64Sqrt, kSSEFloat64Sub, kSSEFloat64ToFloat16RawBits, kSSEFloat64ToFloat32,
    kSSEFloat64ToInt32, kSSEFloat64ToInt64, kSSEFloat64ToUint32, kSSEFloat64ToUint64, kSSEInt32ToFloat32,
    kSSEInt32ToFloat64, kSSEInt64ToFloat32, kSSEInt64ToFloat64, kSSEUint32ToFloat32, kSSEUint32ToFloat64,
    kSSEUint64ToFloat32, kSSEUint64ToFloat64, kX64Add, kX64Add128, kX64Add32, kX64Add64_3, kX64And, kX64And32,
    kX64BitcastDL, kX64BitcastFI, kX64BitcastIF, kX64BitcastLD, kX64Blendvpd, kX64Blendvps, kX64Bswap, kX64Bswap32,
    kX64Cmp, kX64Cmp16, kX64Cmp32, kX64Cmp8, kX64Cvttpd2dq, kX64Cvttps2dq, kX64Dec32, kX64ExtractF128,
    kX64F16x8DemoteF32x4Zero, kX64F16x8DemoteF64x2Zero, kX64F16x8Qfma, kX64F16x8Qfms, kX64F16x8Round,
    kX64F16x8SConvertI16x8, kX64F16x8UConvertI16x8, kX64F32x4DemoteF64x2Zero, kX64F32x4PromoteLowF16x8, kX64F32x4Qfma,
    kX64F32x4Qfms, kX64F32x4Round, kX64F32x4SConvertI32x4, kX64F32x4UConvertI32x4, kX64F32x8Pmax, kX64F32x8Pmin,
    kX64F32x8Qfma, kX64F32x8Qfms, kX64F32x8Round, kX64F32x8SConvertI32x8, kX64F32x8UConvertI32x8,
    kX64F64x2ConvertLowI32x4S, kX64F64x2ConvertLowI32x4U, kX64F64x2PromoteLowF32x4, kX64F64x2Qfma, kX64F64x2Qfms,
    kX64F64x2Round, kX64F64x4Pmax, kX64F64x4Pmin, kX64F64x4Qfma, kX64F64x4Qfms, kX64FAbs, kX64FAdd, kX64FDiv, kX64FEq,
    kX64FExtractLane, kX64FLe, kX64FLt, kX64FMax, kX64FMin, kX64FMul, kX64FNe, kX64FNeg, kX64FReplaceLane, kX64FSplat,
    kX64FSqrt, kX64FSub, kX64Float32Abs, kX64Float32Neg, kX64Float64Abs, kX64Float64Neg, kX64I16x16DotI8x32I7x32S,
    kX64I16x16ExtAddPairwiseI8x32S, kX64I16x16ExtAddPairwiseI8x32U, kX64I16x16ExtMulI8x16S, kX64I16x16ExtMulI8x16U,
    kX64I16x16SConvertI32x8, kX64I16x16SConvertI8x16, kX64I16x16UConvertI32x8, kX64I16x16UConvertI8x16,
    kX64I16x8DotI8x16I7x16S, kX64I16x8ExtAddPairwiseI8x16S, kX64I16x8ExtAddPairwiseI8x16U, kX64I16x8ExtMulHighI8x16S,
    kX64I16x8ExtMulHighI8x16U, kX64I16x8ExtMulLowI8x16S, kX64I16x8ExtMulLowI8x16U, kX64I16x8Q15MulRSatS,
    kX64I16x8RelaxedQ15MulRS, kX64I16x8SConvertF16x8, kX64I16x8SConvertI32x4, kX64I16x8SConvertI8x16High,
    kX64I16x8SConvertI8x16Low, kX64I16x8UConvertF16x8, kX64I16x8UConvertI32x4, kX64I16x8UConvertI8x16High,
    kX64I16x8UConvertI8x16Low, kX64I32X4ShiftZeroExtendI8x16, kX64I32x4DotI16x8S, kX64I32x4DotI8x16I7x16AddS,
    kX64I32x4ExtAddPairwiseI16x8S, kX64I32x4ExtAddPairwiseI16x8U, kX64I32x4ExtMulHighI16x8S, kX64I32x4ExtMulHighI16x8U,
    kX64I32x4ExtMulLowI16x8S, kX64I32x4ExtMulLowI16x8U, kX64I32x4SConvertF32x4, kX64I32x4SConvertI16x8High,
    kX64I32x4SConvertI16x8Low, kX64I32x4TruncF32x4U, kX64I32x4TruncF64x2UZero, kX64I32x4TruncSatF64x2SZero,
    kX64I32x4TruncSatF64x2UZero, kX64I32x4UConvertF32x4, kX64I32x4UConvertI16x8High, kX64I32x4UConvertI16x8Low,
    kX64I32x8DotI16x16S, kX64I32x8DotI8x32I7x32AddS, kX64I32x8ExtAddPairwiseI16x16S, kX64I32x8ExtAddPairwiseI16x16U,
    kX64I32x8ExtMulI16x8S, kX64I32x8ExtMulI16x8U, kX64I32x8SConvertF32x8, kX64I32x8SConvertI16x8, kX64I32x8TruncF32x8U,
    kX64I32x8UConvertF32x8, kX64I32x8UConvertI16x8, kX64I64x2ExtMulHighI32x4S, kX64I64x2ExtMulHighI32x4U,
    kX64I64x2ExtMulLowI32x4S, kX64I64x2ExtMulLowI32x4U, kX64I64x2SConvertI32x4High, kX64I64x2SConvertI32x4Low,
    kX64I64x2UConvertI32x4High, kX64I64x2UConvertI32x4Low, kX64I64x4ExtMulI32x4S, kX64I64x4ExtMulI32x4U,
    kX64I64x4SConvertI32x4, kX64I64x4UConvertI32x4, kX64I8x16Popcnt, kX64I8x16SConvertI16x8, kX64I8x16Shuffle,
    kX64I8x16Swizzle, kX64I8x16UConvertI16x8, kX64I8x32SConvertI16x16, kX64I8x32UConvertI16x16, kX64IAbs, kX64IAdd,
    kX64IAddSatS, kX64IAddSatU, kX64IAllTrue, kX64IBitMask, kX64IEq, kX64IExtractLane, kX64IExtractLaneS, kX64IGeS,
    kX64IGeU, kX64IGtS, kX64IGtU, kX64IMaxS, kX64IMaxU, kX64IMinS, kX64IMinU, kX64IMul, kX64INe, kX64INeg,
    kX64IRoundingAverageU, kX64IShl, kX64IShrS, kX64IShrU, kX64ISplat, kX64ISub, kX64ISubSatS, kX64ISubSatU, kX64Idiv,
    kX64Idiv32, kX64Imul, kX64Imul32, kX64ImulHigh32, kX64ImulWide, kX64Inc32, kX64InsertI128, kX64LFence, kX64Lea,
    kX64Lea32, kX64Lzcnt, kX64Lzcnt32, kX64MFence, kX64Maxpd, kX64Maxph, kX64Maxps, kX64Minpd, kX64Minph, kX64Minps,
    kX64Movb, kX64Movdqu, kX64Movdqu256, kX64Movl, kX64Movq, kX64MovqCompressTagged, kX64MovqDecodeSandboxedPointer,
    kX64MovqDecompressProtected, kX64MovqDecompressTagged, kX64MovqDecompressTaggedSigned,
    kX64MovqEncodeSandboxedPointer, kX64MovqStoreTrustedPointer, kX64Movsd, kX64Movsh, kX64Movss, kX64Movsxbl,
    kX64Movsxbq, kX64Movsxlq, kX64Movsxwl, kX64Movsxwq, kX64Movw, kX64Movzxbl, kX64Movzxbq, kX64Movzxwl, kX64Movzxwq,
    kX64Neg, kX64Neg32, kX64Not, kX64Not32, kX64Or, kX64Or32, kX64Pblendvb, kX64Peek, kX64Pextrb, kX64Pextrw,
    kX64Pinsrb, kX64Pinsrd, kX64Pinsrq, kX64Pinsrw, kX64Poke, kX64Popcnt, kX64Popcnt32, kX64Push, kX64Rol, kX64Rol32,
    kX64Ror, kX64Ror32, kX64S128Const, kX64S128Load16Splat, kX64S128Load16x4S, kX64S128Load16x4U, kX64S128Load32Splat,
    kX64S128Load32x2S, kX64S128Load32x2U, kX64S128Load64Splat, kX64S128Load8Splat, kX64S128Load8x8S, kX64S128Load8x8U,
    kX64S128Store32Lane, kX64S128Store64Lane, kX64S16x8Blend, kX64S16x8Dup, kX64S16x8HalfShuffle1,
    kX64S16x8HalfShuffle2, kX64S16x8UnpackHigh, kX64S16x8UnpackLow, kX64S16x8UnzipHigh, kX64S16x8UnzipLow,
    kX64S256Const, kX64S256Load16Splat, kX64S256Load16x8S, kX64S256Load16x8U, kX64S256Load32Splat, kX64S256Load32x4S,
    kX64S256Load32x4U, kX64S256Load64Splat, kX64S256Load8Splat, kX64S256Load8x16S, kX64S256Load8x16U, kX64S256Load8x8U,
    kX64S32x4Rotate, kX64S32x4Shuffle, kX64S32x4Swizzle, kX64S32x4UnpackHigh, kX64S32x4UnpackLow, kX64S32x8UnpackHigh,
    kX64S32x8UnpackLow, kX64S64x2UnpackHigh, kX64S64x2UnpackLow, kX64S8x16Alignr, kX64S8x16Dup, kX64S8x16TransposeHigh,
    kX64S8x16TransposeLow, kX64S8x16UnpackHigh, kX64S8x16UnpackLow, kX64S8x16UnzipHigh, kX64S8x16UnzipLow,
    kX64S8x2Reverse, kX64S8x4Reverse, kX64S8x8Reverse, kX64SAllOnes, kX64SAnd, kX64SAndNot, kX64SNot, kX64SOr,
    kX64SSelect, kX64SXor, kX64SZero, kX64Sar, kX64Sar32, kX64Shl, kX64Shl32, kX64Shr, kX64Shr32, kX64Shufps, kX64Sub,
    kX64Sub128, kX64Sub32, kX64Test, kX64Test16, kX64Test32, kX64Test8, kX64TraceInstruction, kX64Tzcnt, kX64Tzcnt32,
    kX64Udiv, kX64Udiv32, kX64UmulHigh32, kX64UmulWide, kX64V128AnyTrue, kX64Vpshufd, kX64Word64AtomicAddUint64,
    kX64Word64AtomicAndUint64, kX64Word64AtomicCompareExchangeUint64, kX64Word64AtomicExchangeUint64,
    kX64Word64AtomicOrUint64, kX64Word64AtomicStoreWord64, kX64Word64AtomicSubUint64, kX64Word64AtomicXorUint64,
    kX64Xor, kX64Xor32,
};
use crate::src::compiler::backend::instruction_scheduler::{
    ArchInstResource, InstructionScheduler, ResourceAllocation, arch_inst_resource, kHasSideEffect, kIsLoadOperation,
    kMayNeedDeoptOrTrapCheck, kNoOpcodeFlags,
};

impl InstructionScheduler {
    pub unsafe fn SchedulerSupported() -> bool { true }

    pub unsafe fn GetResourceTable() -> ResourceAllocation {
        let units = __Cr_to_array_T_584_998ed::<pair<ArchInstResource, i8>>(&mut [
            pair::<ArchInstResource, i8>::new_ArchInstResource_i32_0(arch_inst_resource::kFetch, 1),
            pair::<ArchInstResource, i8>::new_ArchInstResource_i32_0(arch_inst_resource::kIntSingle, 1),
            pair::<ArchInstResource, i8>::new_ArchInstResource_i32_0(arch_inst_resource::kIntMulti, 1),
            pair::<ArchInstResource, i8>::new_ArchInstResource_i32_0(arch_inst_resource::kFP, 1),
            pair::<ArchInstResource, i8>::new_ArchInstResource_i32_0(arch_inst_resource::kLoad, 1),
            pair::<ArchInstResource, i8>::new_ArchInstResource_i32_0(arch_inst_resource::kStore, 1),
        ]);
        {
            rt::local!(v_1, ResourceAllocation);
            ResourceAllocation::ctor(v_1, units);
            *v_1
        }
    }

    pub unsafe fn GetInstructionResource(instr: *const Instruction) -> ArchInstResource {
        arch_inst_resource::kIntSingle
    }

    pub unsafe fn GetTargetInstructionFlags(this: *const Self, instr: *const Instruction) -> i32 {
        match Instruction::arch_opcode(instr) {
            kX64TraceInstruction => return kHasSideEffect as i32,
            kX64Add
            | kX64Add32
            | kX64Add128
            | kX64Add64_3
            | kX64Sub128
            | kX64And
            | kX64And32
            | kX64Cmp
            | kX64Cmp32
            | kX64Cmp16
            | kX64Cmp8
            | kX64Test
            | kX64Test32
            | kX64Test16
            | kX64Test8
            | kX64Or
            | kX64Or32
            | kX64Xor
            | kX64Xor32
            | kX64Sub
            | kX64Sub32
            | kX64Imul
            | kX64ImulWide
            | kX64UmulWide
            | kX64Imul32
            | kX64ImulHigh32
            | kX64UmulHigh32
            | kX64Not
            | kX64Not32
            | kX64Neg
            | kX64Neg32
            | kX64Shl
            | kX64Shl32
            | kX64Shr
            | kX64Shr32
            | kX64Sar
            | kX64Sar32
            | kX64Rol
            | kX64Rol32
            | kX64Ror
            | kX64Ror32
            | kX64Lzcnt
            | kX64Lzcnt32
            | kX64Tzcnt
            | kX64Tzcnt32
            | kX64Popcnt
            | kX64Popcnt32
            | kX64Bswap
            | kX64Bswap32
            | kSSEFloat32Cmp
            | kSSEFloat32Add
            | kSSEFloat32Sub
            | kSSEFloat32Mul
            | kSSEFloat32Div
            | kSSEFloat32Sqrt
            | kSSEFloat32Round
            | kSSEFloat32ToFloat64
            | kSSEFloat64Cmp
            | kSSEFloat64Add
            | kSSEFloat64Sub
            | kSSEFloat64Mul
            | kSSEFloat64Div
            | kSSEFloat64Mod
            | kSSEFloat64Sqrt
            | kSSEFloat64Round
            | kSSEFloat32Max
            | kSSEFloat64Max
            | kSSEFloat32Min
            | kSSEFloat64Min
            | kSSEFloat64ToFloat32
            | kSSEFloat64ToFloat16RawBits
            | kSSEFloat16RawBitsToFloat64
            | kSSEFloat32ToInt32
            | kSSEFloat32ToUint32
            | kSSEFloat64ToInt32
            | kSSEFloat64ToUint32
            | kSSEFloat64ToInt64
            | kSSEFloat32ToInt64
            | kSSEFloat64ToUint64
            | kSSEFloat32ToUint64
            | kSSEInt32ToFloat64
            | kSSEInt32ToFloat32
            | kSSEInt64ToFloat32
            | kSSEInt64ToFloat64
            | kSSEUint64ToFloat32
            | kSSEUint64ToFloat64
            | kSSEUint32ToFloat64
            | kSSEUint32ToFloat32
            | kSSEFloat64ExtractLowWord32
            | kSSEFloat64ExtractHighWord32
            | kSSEFloat64InsertLowWord32
            | kSSEFloat64InsertHighWord32
            | kSSEFloat64LoadLowWord32
            | kSSEFloat64SilenceNaN
            | kAVXFloat32Cmp
            | kAVXFloat32Add
            | kAVXFloat32Sub
            | kAVXFloat32Mul
            | kAVXFloat32Div
            | kAVXFloat64Cmp
            | kAVXFloat64Add
            | kAVXFloat64Sub
            | kAVXFloat64Mul
            | kAVXFloat64Div
            | kX64Float64Abs
            | kX64Float64Neg
            | kX64Float32Abs
            | kX64Float32Neg
            | kX64BitcastFI
            | kX64BitcastDL
            | kX64BitcastIF
            | kX64BitcastLD
            | kX64Lea32
            | kX64Lea
            | kX64Dec32
            | kX64Inc32
            | kX64Pinsrb
            | kX64Pinsrw
            | kX64Pinsrd
            | kX64Pinsrq
            | kX64Cvttps2dq
            | kX64Cvttpd2dq
            | kX64I32x4TruncF64x2UZero
            | kX64I32x4TruncF32x4U
            | kX64I32x8TruncF32x8U
            | kX64FSplat
            | kX64FExtractLane
            | kX64FReplaceLane
            | kX64FAbs
            | kX64FNeg
            | kX64FSqrt
            | kX64FAdd
            | kX64FSub
            | kX64FMul
            | kX64FDiv
            | kX64FMin
            | kX64FMax
            | kX64FEq
            | kX64FNe
            | kX64FLt
            | kX64FLe
            | kX64F64x2Qfma
            | kX64F64x2Qfms
            | kX64F64x4Qfma
            | kX64F64x4Qfms
            | kX64Minpd
            | kX64Maxpd
            | kX64F32x8Pmin
            | kX64F32x8Pmax
            | kX64F64x4Pmin
            | kX64F64x4Pmax
            | kX64F64x2Round
            | kX64F64x2ConvertLowI32x4S
            | kX64F64x2ConvertLowI32x4U
            | kX64F64x2PromoteLowF32x4
            | kX64F32x4SConvertI32x4
            | kX64F32x8SConvertI32x8
            | kX64F32x4UConvertI32x4
            | kX64F32x8UConvertI32x8
            | kX64F32x4Qfma
            | kX64F32x4Qfms
            | kX64F32x8Qfma
            | kX64F32x8Qfms
            | kX64Minps
            | kX64Maxps
            | kX64F32x4Round
            | kX64F32x8Round
            | kX64F32x4DemoteF64x2Zero
            | kX64F16x8Round
            | kX64I16x8SConvertF16x8
            | kX64I16x8UConvertF16x8
            | kX64F16x8SConvertI16x8
            | kX64F16x8UConvertI16x8
            | kX64F16x8DemoteF32x4Zero
            | kX64F16x8DemoteF64x2Zero
            | kX64F32x4PromoteLowF16x8
            | kX64F16x8Qfma
            | kX64F16x8Qfms
            | kX64Minph
            | kX64Maxph
            | kX64ISplat
            | kX64IExtractLane
            | kX64IAbs
            | kX64INeg
            | kX64IBitMask
            | kX64IShl
            | kX64IShrS
            | kX64IAdd
            | kX64ISub
            | kX64IMul
            | kX64IEq
            | kX64IGtS
            | kX64IGeS
            | kX64INe
            | kX64IShrU
            | kX64I64x2ExtMulLowI32x4S
            | kX64I64x2ExtMulHighI32x4S
            | kX64I64x4ExtMulI32x4S
            | kX64I64x2ExtMulLowI32x4U
            | kX64I64x2ExtMulHighI32x4U
            | kX64I64x4ExtMulI32x4U
            | kX64I64x2SConvertI32x4Low
            | kX64I64x2SConvertI32x4High
            | kX64I64x4SConvertI32x4
            | kX64I64x2UConvertI32x4Low
            | kX64I64x2UConvertI32x4High
            | kX64I64x4UConvertI32x4
            | kX64I32x4SConvertF32x4
            | kX64I32x8SConvertF32x8
            | kX64I32x4SConvertI16x8Low
            | kX64I32x4SConvertI16x8High
            | kX64I32x8SConvertI16x8
            | kX64IMinS
            | kX64IMaxS
            | kX64I32x4UConvertF32x4
            | kX64I32x8UConvertF32x8
            | kX64I32x4UConvertI16x8Low
            | kX64I32x4UConvertI16x8High
            | kX64I32x8UConvertI16x8
            | kX64IMinU
            | kX64IMaxU
            | kX64IGtU
            | kX64IGeU
            | kX64I32x4DotI16x8S
            | kX64I32x8DotI16x16S
            | kX64I32x4DotI8x16I7x16AddS
            | kX64I32x8DotI8x32I7x32AddS
            | kX64I32x4ExtMulLowI16x8S
            | kX64I32x4ExtMulHighI16x8S
            | kX64I32x8ExtMulI16x8S
            | kX64I32x4ExtMulLowI16x8U
            | kX64I32x4ExtMulHighI16x8U
            | kX64I32x8ExtMulI16x8U
            | kX64I32x4ExtAddPairwiseI16x8S
            | kX64I32x8ExtAddPairwiseI16x16S
            | kX64I32x4ExtAddPairwiseI16x8U
            | kX64I32x8ExtAddPairwiseI16x16U
            | kX64I32x4TruncSatF64x2SZero
            | kX64I32x4TruncSatF64x2UZero
            | kX64I32X4ShiftZeroExtendI8x16
            | kX64IExtractLaneS
            | kX64I16x8SConvertI8x16Low
            | kX64I16x8SConvertI8x16High
            | kX64I16x16SConvertI8x16
            | kX64I16x8SConvertI32x4
            | kX64I16x16SConvertI32x8
            | kX64IAddSatS
            | kX64ISubSatS
            | kX64I16x8UConvertI8x16Low
            | kX64I16x8UConvertI8x16High
            | kX64I16x16UConvertI8x16
            | kX64I16x8UConvertI32x4
            | kX64I16x16UConvertI32x8
            | kX64IAddSatU
            | kX64ISubSatU
            | kX64IRoundingAverageU
            | kX64I16x8ExtMulLowI8x16S
            | kX64I16x8ExtMulHighI8x16S
            | kX64I16x16ExtMulI8x16S
            | kX64I16x8ExtMulLowI8x16U
            | kX64I16x8ExtMulHighI8x16U
            | kX64I16x16ExtMulI8x16U
            | kX64I16x8ExtAddPairwiseI8x16S
            | kX64I16x16ExtAddPairwiseI8x32S
            | kX64I16x8ExtAddPairwiseI8x16U
            | kX64I16x16ExtAddPairwiseI8x32U
            | kX64I16x8Q15MulRSatS
            | kX64I16x8RelaxedQ15MulRS
            | kX64I16x8DotI8x16I7x16S
            | kX64I16x16DotI8x32I7x32S
            | kX64I8x16SConvertI16x8
            | kX64I8x32SConvertI16x16
            | kX64I8x16UConvertI16x8
            | kX64I8x32UConvertI16x16
            | kX64SAnd
            | kX64SOr
            | kX64SXor
            | kX64SNot
            | kX64SSelect
            | kX64S128Const
            | kX64S256Const
            | kX64SZero
            | kX64SAllOnes
            | kX64SAndNot
            | kX64IAllTrue
            | kX64I8x16Swizzle
            | kX64Vpshufd
            | kX64I8x16Shuffle
            | kX64I8x16Popcnt
            | kX64Shufps
            | kX64S32x4Rotate
            | kX64S32x4Swizzle
            | kX64S32x4Shuffle
            | kX64S16x8Blend
            | kX64S16x8HalfShuffle1
            | kX64S16x8HalfShuffle2
            | kX64S8x16Alignr
            | kX64S16x8Dup
            | kX64S8x16Dup
            | kX64S16x8UnzipHigh
            | kX64S16x8UnzipLow
            | kX64S8x16UnzipHigh
            | kX64S8x16UnzipLow
            | kX64S64x2UnpackHigh
            | kX64S32x4UnpackHigh
            | kX64S16x8UnpackHigh
            | kX64S8x16UnpackHigh
            | kX64S32x8UnpackHigh
            | kX64S64x2UnpackLow
            | kX64S32x4UnpackLow
            | kX64S16x8UnpackLow
            | kX64S8x16UnpackLow
            | kX64S32x8UnpackLow
            | kX64S8x16TransposeLow
            | kX64S8x16TransposeHigh
            | kX64S8x8Reverse
            | kX64S8x4Reverse
            | kX64S8x2Reverse
            | kX64V128AnyTrue
            | kX64Blendvpd
            | kX64Blendvps
            | kX64Pblendvb
            | kX64ExtractF128
            | kX64InsertI128 => {
                return if Instruction::addressing_mode(instr) == kMode_None {
                    kNoOpcodeFlags as i32
                } else {
                    kIsLoadOperation as i32 | kHasSideEffect as i32
                };
            }
            kX64Idiv | kX64Idiv32 | kX64Udiv | kX64Udiv32 => {
                return if Instruction::addressing_mode(instr) == kMode_None {
                    kMayNeedDeoptOrTrapCheck as i32
                } else {
                    kMayNeedDeoptOrTrapCheck as i32 | kIsLoadOperation as i32 | kHasSideEffect as i32
                };
            }
            kX64Movsxbl | kX64Movzxbl | kX64Movsxbq | kX64Movzxbq | kX64Movsxwl | kX64Movzxwl | kX64Movsxwq
            | kX64Movzxwq | kX64Movsxlq => {
                return if InstructionOperand::IsRegister(Instruction::InputAt_const(instr, 0)) {
                    kNoOpcodeFlags
                } else {
                    kIsLoadOperation
                } as i32;
            }
            kX64Movb | kX64Movw | kX64S128Store32Lane | kX64S128Store64Lane => return kHasSideEffect as i32,
            kX64Pextrb | kX64Pextrw | kX64Movl => {
                if Instruction::HasOutput(instr) {
                    return if InstructionOperand::IsRegister(Instruction::InputAt_const(instr, 0)) {
                        kNoOpcodeFlags
                    } else {
                        kIsLoadOperation
                    } as i32;
                } else {
                    return kHasSideEffect as i32;
                }
            }
            kX64MovqDecompressTaggedSigned
            | kX64MovqDecompressTagged
            | kX64MovqDecompressProtected
            | kX64MovqCompressTagged
            | kX64MovqStoreTrustedPointer
            | kX64MovqDecodeSandboxedPointer
            | kX64MovqEncodeSandboxedPointer
            | kX64Movq
            | kX64Movsd
            | kX64Movss
            | kX64Movsh
            | kX64Movdqu
            | kX64Movdqu256
            | kX64S128Load8Splat
            | kX64S256Load8Splat
            | kX64S128Load16Splat
            | kX64S256Load16Splat
            | kX64S128Load32Splat
            | kX64S256Load32Splat
            | kX64S128Load64Splat
            | kX64S256Load64Splat
            | kX64S128Load8x8S
            | kX64S128Load8x8U
            | kX64S128Load16x4S
            | kX64S128Load16x4U
            | kX64S128Load32x2S
            | kX64S128Load32x2U
            | kX64S256Load8x16S
            | kX64S256Load8x16U
            | kX64S256Load8x8U
            | kX64S256Load16x8S
            | kX64S256Load16x8U
            | kX64S256Load32x4S
            | kX64S256Load32x4U => {
                return if Instruction::HasOutput(instr) { kIsLoadOperation } else { kHasSideEffect } as i32;
            }
            kX64Peek => return kIsLoadOperation as i32,
            kX64Push | kX64Poke => return kHasSideEffect as i32,
            kX64MFence | kX64LFence => return kHasSideEffect as i32,
            kX64Word64AtomicStoreWord64
            | kX64Word64AtomicAddUint64
            | kX64Word64AtomicSubUint64
            | kX64Word64AtomicAndUint64
            | kX64Word64AtomicOrUint64
            | kX64Word64AtomicXorUint64
            | kX64Word64AtomicExchangeUint64
            | kX64Word64AtomicCompareExchangeUint64 => return kHasSideEffect as i32,
            kArchTailCallCodeObject
            | kArchTailCallAddress
            | kArchTailCallWasm
            | kArchTailCallWasmIndirect
            | kArchCallCodeObject
            | kArchCallJSFunction
            | kArchCallWasmFunction
            | kArchCallWasmFunctionIndirect
            | kArchCallCFunction
            | kArchCallBuiltinPointer
            | kArchPrepareCallCFunction
            | kArchSaveCallerRegisters
            | kArchRestoreCallerRegisters
            | kArchPrepareTailCall
            | kArchJmp
            | kArchBinarySearchSwitch
            | kArchTableSwitch
            | kArchNop
            | kArchPause
            | kArchAbortCSADcheck
            | kArchDebugBreak
            | kArchComment
            | kArchDeoptimize
            | kArchTrap
            | kArchRet
            | kArchFramePointer
            | kArchRootPointer
            | kArchStackPointer
            | kArchSetStackPointer
            | kArchParentFramePointer
            | kArchTruncateDoubleToI
            | kArchStackSlot
            | kArchStackPointerGreaterThan
            | kArchStackCheckOffset
            | kIeee754Float64Acos
            | kIeee754Float64Acosh
            | kIeee754Float64Asin
            | kIeee754Float64Asinh
            | kIeee754Float64Atan
            | kIeee754Float64Atanh
            | kIeee754Float64Atan2
            | kIeee754Float64Cbrt
            | kIeee754Float64Cos
            | kIeee754Float64Cosh
            | kIeee754Float64Exp
            | kIeee754Float64Expm1
            | kIeee754Float64Log
            | kIeee754Float64Log1p
            | kIeee754Float64Log10
            | kIeee754Float64Log2
            | kIeee754Float64Pow
            | kIeee754Float64Sin
            | kIeee754Float64Sinh
            | kIeee754Float64Tan
            | kIeee754Float64Tanh
            | kAtomicExchangeInt8
            | kAtomicExchangeUint8
            | kAtomicExchangeInt16
            | kAtomicExchangeUint16
            | kAtomicExchangeWord32
            | kAtomicExchangeWithWriteBarrier
            | kAtomicCompareExchangeInt8
            | kAtomicCompareExchangeUint8
            | kAtomicCompareExchangeInt16
            | kAtomicCompareExchangeUint16
            | kAtomicCompareExchangeWord32
            | kAtomicCompareExchangeWithWriteBarrier
            | kAtomicAddInt8
            | kAtomicAddUint8
            | kAtomicAddInt16
            | kAtomicAddUint16
            | kAtomicAddWord32
            | kAtomicSubInt8
            | kAtomicSubUint8
            | kAtomicSubInt16
            | kAtomicSubUint16
            | kAtomicSubWord32
            | kAtomicAndInt8
            | kAtomicAndUint8
            | kAtomicAndInt16
            | kAtomicAndUint16
            | kAtomicAndWord32
            | kAtomicOrInt8
            | kAtomicOrUint8
            | kAtomicOrInt16
            | kAtomicOrUint16
            | kAtomicOrWord32
            | kAtomicXorInt8
            | kAtomicXorUint8
            | kAtomicXorInt16
            | kAtomicXorUint16
            | kAtomicXorWord32
            | kArchStoreWithWriteBarrier
            | kArchAtomicStoreWithWriteBarrier
            | kArchStoreTrustedWithWriteBarrier
            | kArchStoreSkippedWriteBarrier
            | kArchAtomicStoreSkippedWriteBarrier
            | kArchStoreTrustedSkippedWriteBarrier
            | kAtomicLoadInt8
            | kAtomicLoadUint8
            | kAtomicLoadInt16
            | kAtomicLoadUint16
            | kAtomicLoadWord32
            | kAtomicStoreWord8
            | kAtomicStoreWord16
            | kAtomicStoreWord32
            | kArchLoadTrustedPointer => {
                // Already covered in architecture independent code.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn GetInstructionLatency(instr: *const Instruction) -> i32 {
        // Basic latency modeling for x64 instructions. They have been determined
        // in an empirical way.
        match Instruction::arch_opcode(instr) {
            kSSEFloat64Mul => 5,
            kX64Imul | kX64ImulWide | kX64UmulWide | kX64Imul32 | kX64ImulHigh32 | kX64UmulHigh32 | kX64Float32Abs
            | kX64Float32Neg | kX64Float64Abs | kX64Float64Neg | kSSEFloat32Cmp | kSSEFloat32Add | kSSEFloat32Sub
            | kSSEFloat64Cmp | kSSEFloat64Add | kSSEFloat64Sub | kSSEFloat64Max | kSSEFloat64Min => 3,
            kSSEFloat32Mul | kSSEFloat32ToFloat64 | kSSEFloat64ToFloat32 | kSSEFloat32Round | kSSEFloat64Round
            | kSSEFloat32ToInt32 | kSSEFloat32ToUint32 | kSSEFloat64ToInt32 | kSSEFloat64ToUint32 => 4,
            kX64Idiv => 49,
            kX64Idiv32 => 35,
            kX64Udiv => 38,
            kX64Udiv32 => 26,
            kSSEFloat32Div | kSSEFloat64Div | kSSEFloat32Sqrt | kSSEFloat64Sqrt => 13,
            kSSEFloat32ToInt64
            | kSSEFloat64ToInt64
            | kSSEFloat32ToUint64
            | kSSEFloat64ToUint64
            | kSSEFloat64ToFloat16RawBits
            | kSSEFloat16RawBitsToFloat64 => 10,
            kSSEFloat64Mod => 50,
            kArchTruncateDoubleToI => 6,
            _ => 1,
        }
    }
}
