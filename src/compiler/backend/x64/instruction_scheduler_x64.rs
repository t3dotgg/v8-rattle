// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/x64/instruction-scheduler-x64.cc

use crate::lib::array::to_array_6;
use crate::lib::utility::pair;
use crate::src::base::logging::unreachable;
use crate::src::compiler::backend::instruction::Instruction;
use crate::src::compiler::backend::instruction_codes::{AddressingMode, ArchOpcode};
use crate::src::compiler::backend::instruction_scheduler::{
    ArchInstResource, ArchOpcodeFlags, InstructionScheduler, ResourceAllocation,
};
use rt::{Place as _, Ptr, Text as _};

impl InstructionScheduler {
    pub unsafe fn scheduler_supported() -> bool { true }

    pub unsafe fn get_resource_table() -> ResourceAllocation {
        let units = to_array_6::<pair<ArchInstResource, i8>>(Ptr::to(&mut [
            pair::<ArchInstResource, i8>::with_u1_arch_inst_resource(ArchInstResource::Fetch, 1),
            pair::<ArchInstResource, i8>::with_u1_arch_inst_resource(ArchInstResource::IntSingle, 1),
            pair::<ArchInstResource, i8>::with_u1_arch_inst_resource(ArchInstResource::IntMulti, 1),
            pair::<ArchInstResource, i8>::with_u1_arch_inst_resource(ArchInstResource::FP, 1),
            pair::<ArchInstResource, i8>::with_u1_arch_inst_resource(ArchInstResource::Load, 1),
            pair::<ArchInstResource, i8>::with_u1_arch_inst_resource(ArchInstResource::Store, 1),
        ]));
        rt::local!(v = ResourceAllocation::construct(units));
        *v
    }

    pub unsafe fn get_instruction_resource(instr: Ptr<Instruction>) -> ArchInstResource { ArchInstResource::IntSingle }

    pub unsafe fn get_target_instruction_flags(&self, instr: Ptr<Instruction>) -> i32 {
        match instr.arch_opcode() {
            ArchOpcode::X64TraceInstruction => ArchOpcodeFlags::HasSideEffect as i32,
            ArchOpcode::X64Add
            | ArchOpcode::X64Add32
            | ArchOpcode::X64Add128
            | ArchOpcode::X64Add64_3
            | ArchOpcode::X64Sub128
            | ArchOpcode::X64And
            | ArchOpcode::X64And32
            | ArchOpcode::X64Cmp
            | ArchOpcode::X64Cmp32
            | ArchOpcode::X64Cmp16
            | ArchOpcode::X64Cmp8
            | ArchOpcode::X64Cmp32Any
            | ArchOpcode::X64Test
            | ArchOpcode::X64Test32
            | ArchOpcode::X64Test16
            | ArchOpcode::X64Test8
            | ArchOpcode::X64Or
            | ArchOpcode::X64Or32
            | ArchOpcode::X64Xor
            | ArchOpcode::X64Xor32
            | ArchOpcode::X64Sub
            | ArchOpcode::X64Sub32
            | ArchOpcode::X64Imul
            | ArchOpcode::X64ImulWide
            | ArchOpcode::X64UmulWide
            | ArchOpcode::X64Imul32
            | ArchOpcode::X64ImulHigh32
            | ArchOpcode::X64UmulHigh32
            | ArchOpcode::X64Not
            | ArchOpcode::X64Not32
            | ArchOpcode::X64Neg
            | ArchOpcode::X64Neg32
            | ArchOpcode::X64Shl
            | ArchOpcode::X64Shl32
            | ArchOpcode::X64Shr
            | ArchOpcode::X64Shr32
            | ArchOpcode::X64Sar
            | ArchOpcode::X64Sar32
            | ArchOpcode::X64Rol
            | ArchOpcode::X64Rol32
            | ArchOpcode::X64Ror
            | ArchOpcode::X64Ror32
            | ArchOpcode::X64Lzcnt
            | ArchOpcode::X64Lzcnt32
            | ArchOpcode::X64Tzcnt
            | ArchOpcode::X64Tzcnt32
            | ArchOpcode::X64Popcnt
            | ArchOpcode::X64Popcnt32
            | ArchOpcode::X64Bswap
            | ArchOpcode::X64Bswap32
            | ArchOpcode::SSEFloat32Cmp
            | ArchOpcode::SSEFloat32Add
            | ArchOpcode::SSEFloat32Sub
            | ArchOpcode::SSEFloat32Mul
            | ArchOpcode::SSEFloat32Div
            | ArchOpcode::SSEFloat32Sqrt
            | ArchOpcode::SSEFloat32Round
            | ArchOpcode::SSEFloat32ToFloat64
            | ArchOpcode::SSEFloat64Cmp
            | ArchOpcode::SSEFloat64Add
            | ArchOpcode::SSEFloat64Sub
            | ArchOpcode::SSEFloat64Mul
            | ArchOpcode::SSEFloat64Div
            | ArchOpcode::SSEFloat64Mod
            | ArchOpcode::SSEFloat64Sqrt
            | ArchOpcode::SSEFloat64Round
            | ArchOpcode::SSEFloat32Max
            | ArchOpcode::SSEFloat64Max
            | ArchOpcode::SSEFloat32Min
            | ArchOpcode::SSEFloat64Min
            | ArchOpcode::SSEFloat64ToFloat32
            | ArchOpcode::SSEFloat64ToFloat16RawBits
            | ArchOpcode::SSEFloat16RawBitsToFloat64
            | ArchOpcode::SSEFloat32ToInt32
            | ArchOpcode::SSEFloat32ToUint32
            | ArchOpcode::SSEFloat64ToInt32
            | ArchOpcode::SSEFloat64ToUint32
            | ArchOpcode::SSEFloat64ToInt64
            | ArchOpcode::SSEFloat32ToInt64
            | ArchOpcode::SSEFloat64ToUint64
            | ArchOpcode::SSEFloat32ToUint64
            | ArchOpcode::SSEInt32ToFloat64
            | ArchOpcode::SSEInt32ToFloat32
            | ArchOpcode::SSEInt64ToFloat32
            | ArchOpcode::SSEInt64ToFloat64
            | ArchOpcode::SSEUint64ToFloat32
            | ArchOpcode::SSEUint64ToFloat64
            | ArchOpcode::SSEUint32ToFloat64
            | ArchOpcode::SSEUint32ToFloat32
            | ArchOpcode::SSEFloat64ExtractLowWord32
            | ArchOpcode::SSEFloat64ExtractHighWord32
            | ArchOpcode::SSEFloat64InsertLowWord32
            | ArchOpcode::SSEFloat64InsertHighWord32
            | ArchOpcode::SSEFloat64LoadLowWord32
            | ArchOpcode::SSEFloat64SilenceNaN
            | ArchOpcode::AVXFloat32Cmp
            | ArchOpcode::AVXFloat32Add
            | ArchOpcode::AVXFloat32Sub
            | ArchOpcode::AVXFloat32Mul
            | ArchOpcode::AVXFloat32Div
            | ArchOpcode::AVXFloat64Cmp
            | ArchOpcode::AVXFloat64Add
            | ArchOpcode::AVXFloat64Sub
            | ArchOpcode::AVXFloat64Mul
            | ArchOpcode::AVXFloat64Div
            | ArchOpcode::X64Float64Abs
            | ArchOpcode::X64Float64Neg
            | ArchOpcode::X64Float32Abs
            | ArchOpcode::X64Float32Neg
            | ArchOpcode::X64BitcastFI
            | ArchOpcode::X64BitcastDL
            | ArchOpcode::X64BitcastIF
            | ArchOpcode::X64BitcastLD
            | ArchOpcode::X64Lea32
            | ArchOpcode::X64Lea
            | ArchOpcode::X64Dec32
            | ArchOpcode::X64Inc32
            | ArchOpcode::X64Pinsrb
            | ArchOpcode::X64Pinsrw
            | ArchOpcode::X64Pinsrd
            | ArchOpcode::X64Pinsrq
            | ArchOpcode::X64Cvttps2dq
            | ArchOpcode::X64Cvttpd2dq
            | ArchOpcode::X64I32x4TruncF64x2UZero
            | ArchOpcode::X64I32x4TruncF32x4U
            | ArchOpcode::X64I32x8TruncF32x8U
            | ArchOpcode::X64FSplat
            | ArchOpcode::X64FExtractLane
            | ArchOpcode::X64FReplaceLane
            | ArchOpcode::X64FAbs
            | ArchOpcode::X64FNeg
            | ArchOpcode::X64FSqrt
            | ArchOpcode::X64FAdd
            | ArchOpcode::X64FSub
            | ArchOpcode::X64FMul
            | ArchOpcode::X64FDiv
            | ArchOpcode::X64FMin
            | ArchOpcode::X64FMax
            | ArchOpcode::X64FEq
            | ArchOpcode::X64FNe
            | ArchOpcode::X64FLt
            | ArchOpcode::X64FLe
            | ArchOpcode::X64F64x2Qfma
            | ArchOpcode::X64F64x2Qfms
            | ArchOpcode::X64F64x4Qfma
            | ArchOpcode::X64F64x4Qfms
            | ArchOpcode::X64Minpd
            | ArchOpcode::X64Maxpd
            | ArchOpcode::X64F32x8Pmin
            | ArchOpcode::X64F32x8Pmax
            | ArchOpcode::X64F64x4Pmin
            | ArchOpcode::X64F64x4Pmax
            | ArchOpcode::X64F64x2Round
            | ArchOpcode::X64F64x2ConvertLowI32x4S
            | ArchOpcode::X64F64x2ConvertLowI32x4U
            | ArchOpcode::X64F64x2PromoteLowF32x4
            | ArchOpcode::X64F32x4SConvertI32x4
            | ArchOpcode::X64F32x8SConvertI32x8
            | ArchOpcode::X64F32x4UConvertI32x4
            | ArchOpcode::X64F32x8UConvertI32x8
            | ArchOpcode::X64F32x4Qfma
            | ArchOpcode::X64F32x4Qfms
            | ArchOpcode::X64F32x8Qfma
            | ArchOpcode::X64F32x8Qfms
            | ArchOpcode::X64Minps
            | ArchOpcode::X64Maxps
            | ArchOpcode::X64F32x4Round
            | ArchOpcode::X64F32x8Round
            | ArchOpcode::X64F32x4DemoteF64x2Zero
            | ArchOpcode::X64F16x8Round
            | ArchOpcode::X64I16x8SConvertF16x8
            | ArchOpcode::X64I16x8UConvertF16x8
            | ArchOpcode::X64F16x8SConvertI16x8
            | ArchOpcode::X64F16x8UConvertI16x8
            | ArchOpcode::X64F16x8DemoteF32x4Zero
            | ArchOpcode::X64F16x8DemoteF64x2Zero
            | ArchOpcode::X64F32x4PromoteLowF16x8
            | ArchOpcode::X64F16x8Qfma
            | ArchOpcode::X64F16x8Qfms
            | ArchOpcode::X64Minph
            | ArchOpcode::X64Maxph
            | ArchOpcode::X64ISplat
            | ArchOpcode::X64IExtractLane
            | ArchOpcode::X64IAbs
            | ArchOpcode::X64INeg
            | ArchOpcode::X64IBitMask
            | ArchOpcode::X64IShl
            | ArchOpcode::X64IShrS
            | ArchOpcode::X64IAdd
            | ArchOpcode::X64ISub
            | ArchOpcode::X64IMul
            | ArchOpcode::X64IEq
            | ArchOpcode::X64IGtS
            | ArchOpcode::X64IGeS
            | ArchOpcode::X64INe
            | ArchOpcode::X64IShrU
            | ArchOpcode::X64I64x2ExtMulLowI32x4S
            | ArchOpcode::X64I64x2ExtMulHighI32x4S
            | ArchOpcode::X64I64x4ExtMulI32x4S
            | ArchOpcode::X64I64x2ExtMulLowI32x4U
            | ArchOpcode::X64I64x2ExtMulHighI32x4U
            | ArchOpcode::X64I64x2ExtMulEvenI32x4S
            | ArchOpcode::X64I64x2ExtMulEvenI32x4U
            | ArchOpcode::X64I64x4ExtMulI32x4U
            | ArchOpcode::X64I64x2SConvertI32x4Low
            | ArchOpcode::X64I64x2SConvertI32x4High
            | ArchOpcode::X64I64x4SConvertI32x4
            | ArchOpcode::X64I64x2UConvertI32x4Low
            | ArchOpcode::X64I64x2UConvertI32x4High
            | ArchOpcode::X64I64x4UConvertI32x4
            | ArchOpcode::X64I64x4MulEvenI32x8S
            | ArchOpcode::X64I64x4MulEvenI32x8U
            | ArchOpcode::X64I32x4SConvertF32x4
            | ArchOpcode::X64I32x8SConvertF32x8
            | ArchOpcode::X64I32x4SConvertI16x8Low
            | ArchOpcode::X64I32x4SConvertI16x8High
            | ArchOpcode::X64I32x8SConvertI16x8
            | ArchOpcode::X64IMinS
            | ArchOpcode::X64IMaxS
            | ArchOpcode::X64I32x4UConvertF32x4
            | ArchOpcode::X64I32x8UConvertF32x8
            | ArchOpcode::X64I32x4UConvertI16x8Low
            | ArchOpcode::X64I32x4UConvertI16x8High
            | ArchOpcode::X64I32x8UConvertI16x8
            | ArchOpcode::X64IMinU
            | ArchOpcode::X64IMaxU
            | ArchOpcode::X64IGtU
            | ArchOpcode::X64IGeU
            | ArchOpcode::X64I32x4DotI16x8S
            | ArchOpcode::X64I32x8DotI16x16S
            | ArchOpcode::X64I32x4DotI8x16I7x16AddS
            | ArchOpcode::X64I32x8DotI8x32I7x32AddS
            | ArchOpcode::X64I32x4ExtMulLowI16x8S
            | ArchOpcode::X64I32x4ExtMulHighI16x8S
            | ArchOpcode::X64I32x8ExtMulI16x8S
            | ArchOpcode::X64I32x4ExtMulLowI16x8U
            | ArchOpcode::X64I32x4ExtMulHighI16x8U
            | ArchOpcode::X64I32x8ExtMulI16x8U
            | ArchOpcode::X64I32x4ExtAddPairwiseI16x8S
            | ArchOpcode::X64I32x8ExtAddPairwiseI16x16S
            | ArchOpcode::X64I32x4ExtAddPairwiseI16x8U
            | ArchOpcode::X64I32x8ExtAddPairwiseI16x16U
            | ArchOpcode::X64I32x4TruncSatF64x2SZero
            | ArchOpcode::X64I32x4TruncSatF64x2UZero
            | ArchOpcode::X64I32X4ShiftZeroExtendI8x16
            | ArchOpcode::X64IExtractLaneS
            | ArchOpcode::X64I16x8SConvertI8x16Low
            | ArchOpcode::X64I16x8SConvertI8x16High
            | ArchOpcode::X64I16x16SConvertI8x16
            | ArchOpcode::X64I16x8SConvertI32x4
            | ArchOpcode::X64I16x16SConvertI32x8
            | ArchOpcode::X64IAddSatS
            | ArchOpcode::X64ISubSatS
            | ArchOpcode::X64I16x8UConvertI8x16Low
            | ArchOpcode::X64I16x8UConvertI8x16High
            | ArchOpcode::X64I16x16UConvertI8x16
            | ArchOpcode::X64I16x8UConvertI32x4
            | ArchOpcode::X64I16x16UConvertI32x8
            | ArchOpcode::X64IAddSatU
            | ArchOpcode::X64ISubSatU
            | ArchOpcode::X64IRoundingAverageU
            | ArchOpcode::X64I16x8ExtMulLowI8x16S
            | ArchOpcode::X64I16x8ExtMulHighI8x16S
            | ArchOpcode::X64I16x16ExtMulI8x16S
            | ArchOpcode::X64I16x8ExtMulLowI8x16U
            | ArchOpcode::X64I16x8ExtMulHighI8x16U
            | ArchOpcode::X64I16x16ExtMulI8x16U
            | ArchOpcode::X64I16x8ExtAddPairwiseI8x16S
            | ArchOpcode::X64I16x16ExtAddPairwiseI8x32S
            | ArchOpcode::X64I16x8ExtAddPairwiseI8x16U
            | ArchOpcode::X64I16x16ExtAddPairwiseI8x32U
            | ArchOpcode::X64I16x8Q15MulRSatS
            | ArchOpcode::X64I16x8RelaxedQ15MulRS
            | ArchOpcode::X64I16x8DotI8x16I7x16S
            | ArchOpcode::X64I16x16DotI8x32I7x32S
            | ArchOpcode::X64I8x16SConvertI16x8
            | ArchOpcode::X64I8x32SConvertI16x16
            | ArchOpcode::X64I8x16UConvertI16x8
            | ArchOpcode::X64I8x32UConvertI16x16
            | ArchOpcode::X64SAnd
            | ArchOpcode::X64SOr
            | ArchOpcode::X64SXor
            | ArchOpcode::X64SNot
            | ArchOpcode::X64SSelect
            | ArchOpcode::X64S128Const
            | ArchOpcode::X64S256Const
            | ArchOpcode::X64SZero
            | ArchOpcode::X64SAllOnes
            | ArchOpcode::X64SAndNot
            | ArchOpcode::X64IAllTrue
            | ArchOpcode::X64I8x16Swizzle
            | ArchOpcode::X64Vpshufd
            | ArchOpcode::X64Vpermq
            | ArchOpcode::X64I8x16Shuffle
            | ArchOpcode::X64I8x16Popcnt
            | ArchOpcode::X64Shufps
            | ArchOpcode::X64S32x4Rotate
            | ArchOpcode::X64S32x4Swizzle
            | ArchOpcode::X64S32x4Shuffle
            | ArchOpcode::X64Vpshufb
            | ArchOpcode::X64S16x8Blend
            | ArchOpcode::X64S16x8HalfShuffle1
            | ArchOpcode::X64S16x8HalfShuffle2
            | ArchOpcode::X64S8x16Alignr
            | ArchOpcode::X64S16x8Dup
            | ArchOpcode::X64S8x16Dup
            | ArchOpcode::X64S16x8UnzipHigh
            | ArchOpcode::X64S16x8UnzipLow
            | ArchOpcode::X64S8x16UnzipHigh
            | ArchOpcode::X64S8x16UnzipLow
            | ArchOpcode::X64S64x2UnpackHigh
            | ArchOpcode::X64S32x4UnpackHigh
            | ArchOpcode::X64S16x8UnpackHigh
            | ArchOpcode::X64S8x16UnpackHigh
            | ArchOpcode::X64S32x8UnpackHigh
            | ArchOpcode::X64S64x2UnpackLow
            | ArchOpcode::X64S32x4UnpackLow
            | ArchOpcode::X64S16x8UnpackLow
            | ArchOpcode::X64S8x16UnpackLow
            | ArchOpcode::X64S32x8UnpackLow
            | ArchOpcode::X64S8x16TransposeLow
            | ArchOpcode::X64S8x16TransposeHigh
            | ArchOpcode::X64S8x8Reverse
            | ArchOpcode::X64S8x4Reverse
            | ArchOpcode::X64S8x2Reverse
            | ArchOpcode::X64V128AnyTrue
            | ArchOpcode::X64Blendvpd
            | ArchOpcode::X64Blendvps
            | ArchOpcode::X64Pblendvb
            | ArchOpcode::X64ExtractF128
            | ArchOpcode::X64InsertI128 => {
                if matches!(instr.addressing_mode(), AddressingMode::Mode_None) {
                    ArchOpcodeFlags::NoOpcodeFlags as i32
                } else {
                    ArchOpcodeFlags::IsLoadOperation as i32 | ArchOpcodeFlags::HasSideEffect as i32
                }
            }
            ArchOpcode::X64Idiv | ArchOpcode::X64Idiv32 | ArchOpcode::X64Udiv | ArchOpcode::X64Udiv32 => {
                if matches!(instr.addressing_mode(), AddressingMode::Mode_None) {
                    ArchOpcodeFlags::MayNeedDeoptOrTrapCheck as i32
                } else {
                    ArchOpcodeFlags::MayNeedDeoptOrTrapCheck as i32
                        | ArchOpcodeFlags::IsLoadOperation as i32
                        | ArchOpcodeFlags::HasSideEffect as i32
                }
            }
            ArchOpcode::X64Movsxbl
            | ArchOpcode::X64Movzxbl
            | ArchOpcode::X64Movsxbq
            | ArchOpcode::X64Movzxbq
            | ArchOpcode::X64Movsxwl
            | ArchOpcode::X64Movzxwl
            | ArchOpcode::X64Movsxwq
            | ArchOpcode::X64Movzxwq
            | ArchOpcode::X64Movsxlq => {
                (if instr.input_at(0).is_register() {
                    ArchOpcodeFlags::NoOpcodeFlags
                } else {
                    ArchOpcodeFlags::IsLoadOperation
                }) as i32
            }
            ArchOpcode::X64Movb
            | ArchOpcode::X64Movw
            | ArchOpcode::X64S128Store32Lane
            | ArchOpcode::X64S128Store64Lane => ArchOpcodeFlags::HasSideEffect as i32,
            ArchOpcode::X64Pextrb | ArchOpcode::X64Pextrw | ArchOpcode::X64Movl => {
                if instr.has_output() {
                    rt::dcheck!(1 <= instr.input_count());
                    (if instr.input_at(0).is_register() {
                        ArchOpcodeFlags::NoOpcodeFlags
                    } else {
                        ArchOpcodeFlags::IsLoadOperation
                    }) as i32
                } else {
                    ArchOpcodeFlags::HasSideEffect as i32
                }
            }
            ArchOpcode::X64MovqDecompressTaggedSigned
            | ArchOpcode::X64MovqDecompressTagged
            | ArchOpcode::X64MovqDecompressProtected
            | ArchOpcode::X64MovqCompressTagged
            | ArchOpcode::X64MovqStoreTrustedPointer
            | ArchOpcode::X64MovqDecodeSandboxedPointer
            | ArchOpcode::X64MovqEncodeSandboxedPointer
            | ArchOpcode::X64Movq
            | ArchOpcode::X64Movsd
            | ArchOpcode::X64Movss
            | ArchOpcode::X64Movsh
            | ArchOpcode::X64Movdqu
            | ArchOpcode::X64Movdqu256
            | ArchOpcode::X64S128Load8Splat
            | ArchOpcode::X64S256Load8Splat
            | ArchOpcode::X64S128Load16Splat
            | ArchOpcode::X64S256Load16Splat
            | ArchOpcode::X64S128Load32Splat
            | ArchOpcode::X64S256Load32Splat
            | ArchOpcode::X64S128Load64Splat
            | ArchOpcode::X64S256Load64Splat
            | ArchOpcode::X64S128Load8x8S
            | ArchOpcode::X64S128Load8x8U
            | ArchOpcode::X64S128Load16x4S
            | ArchOpcode::X64S128Load16x4U
            | ArchOpcode::X64S128Load32x2S
            | ArchOpcode::X64S128Load32x2U
            | ArchOpcode::X64S256Load8x16S
            | ArchOpcode::X64S256Load8x16U
            | ArchOpcode::X64S256Load8x8U
            | ArchOpcode::X64S256Load16x8S
            | ArchOpcode::X64S256Load16x8U
            | ArchOpcode::X64S256Load32x4S
            | ArchOpcode::X64S256Load32x4U => {
                (if instr.has_output() { ArchOpcodeFlags::IsLoadOperation } else { ArchOpcodeFlags::HasSideEffect })
                    as i32
            }
            ArchOpcode::X64Peek => ArchOpcodeFlags::IsLoadOperation as i32,
            ArchOpcode::X64Push | ArchOpcode::X64Poke => ArchOpcodeFlags::HasSideEffect as i32,
            ArchOpcode::X64MFence | ArchOpcode::X64LFence => ArchOpcodeFlags::HasSideEffect as i32,
            ArchOpcode::X64Word64AtomicStoreWord64
            | ArchOpcode::X64Word64AtomicAddUint64
            | ArchOpcode::X64Word64AtomicSubUint64
            | ArchOpcode::X64Word64AtomicAndUint64
            | ArchOpcode::X64Word64AtomicOrUint64
            | ArchOpcode::X64Word64AtomicXorUint64
            | ArchOpcode::X64Word64AtomicExchangeUint64
            | ArchOpcode::X64Word64AtomicCompareExchangeUint64 => ArchOpcodeFlags::HasSideEffect as i32,
            ArchOpcode::ArchTailCallCodeObject
            | ArchOpcode::ArchTailCallAddress
            | ArchOpcode::ArchTailCallWasm
            | ArchOpcode::ArchTailCallWasmIndirect
            | ArchOpcode::ArchCallCodeObject
            | ArchOpcode::ArchCallJSFunction
            | ArchOpcode::ArchCallWasmFunction
            | ArchOpcode::ArchCallWasmFunctionIndirect
            | ArchOpcode::ArchCallCFunction
            | ArchOpcode::ArchCallBuiltinPointer
            | ArchOpcode::ArchPrepareCallCFunction
            | ArchOpcode::ArchSaveCallerRegisters
            | ArchOpcode::ArchRestoreCallerRegisters
            | ArchOpcode::ArchPrepareTailCall
            | ArchOpcode::ArchJmp
            | ArchOpcode::ArchBinarySearchSwitch
            | ArchOpcode::ArchTableSwitch
            | ArchOpcode::ArchNop
            | ArchOpcode::ArchPause
            | ArchOpcode::ArchAbortCSADcheck
            | ArchOpcode::ArchDebugBreak
            | ArchOpcode::ArchComment
            | ArchOpcode::ArchDeoptimize
            | ArchOpcode::ArchTrap
            | ArchOpcode::ArchRet
            | ArchOpcode::ArchFramePointer
            | ArchOpcode::ArchRootPointer
            | ArchOpcode::ArchStackPointer
            | ArchOpcode::ArchSetStackPointer
            | ArchOpcode::ArchParentFramePointer
            | ArchOpcode::ArchTruncateDoubleToI
            | ArchOpcode::ArchStackSlot
            | ArchOpcode::ArchStackPointerGreaterThan
            | ArchOpcode::ArchStackCheckOffset
            | ArchOpcode::Ieee754Float64Acos
            | ArchOpcode::Ieee754Float64Acosh
            | ArchOpcode::Ieee754Float64Asin
            | ArchOpcode::Ieee754Float64Asinh
            | ArchOpcode::Ieee754Float64Atan
            | ArchOpcode::Ieee754Float64Atanh
            | ArchOpcode::Ieee754Float64Atan2
            | ArchOpcode::Ieee754Float64Cbrt
            | ArchOpcode::Ieee754Float64Cos
            | ArchOpcode::Ieee754Float64Cosh
            | ArchOpcode::Ieee754Float64Exp
            | ArchOpcode::Ieee754Float64Expm1
            | ArchOpcode::Ieee754Float64Log
            | ArchOpcode::Ieee754Float64Log1p
            | ArchOpcode::Ieee754Float64Log10
            | ArchOpcode::Ieee754Float64Log2
            | ArchOpcode::Ieee754Float64Pow
            | ArchOpcode::Ieee754Float64Sin
            | ArchOpcode::Ieee754Float64Sinh
            | ArchOpcode::Ieee754Float64Tan
            | ArchOpcode::Ieee754Float64Tanh
            | ArchOpcode::AtomicExchangeInt8
            | ArchOpcode::AtomicExchangeUint8
            | ArchOpcode::AtomicExchangeInt16
            | ArchOpcode::AtomicExchangeUint16
            | ArchOpcode::AtomicExchangeWord32
            | ArchOpcode::AtomicExchangeWithWriteBarrier
            | ArchOpcode::AtomicCompareExchangeInt8
            | ArchOpcode::AtomicCompareExchangeUint8
            | ArchOpcode::AtomicCompareExchangeInt16
            | ArchOpcode::AtomicCompareExchangeUint16
            | ArchOpcode::AtomicCompareExchangeWord32
            | ArchOpcode::AtomicCompareExchangeWithWriteBarrier
            | ArchOpcode::AtomicAddInt8
            | ArchOpcode::AtomicAddUint8
            | ArchOpcode::AtomicAddInt16
            | ArchOpcode::AtomicAddUint16
            | ArchOpcode::AtomicAddWord32
            | ArchOpcode::AtomicSubInt8
            | ArchOpcode::AtomicSubUint8
            | ArchOpcode::AtomicSubInt16
            | ArchOpcode::AtomicSubUint16
            | ArchOpcode::AtomicSubWord32
            | ArchOpcode::AtomicAndInt8
            | ArchOpcode::AtomicAndUint8
            | ArchOpcode::AtomicAndInt16
            | ArchOpcode::AtomicAndUint16
            | ArchOpcode::AtomicAndWord32
            | ArchOpcode::AtomicOrInt8
            | ArchOpcode::AtomicOrUint8
            | ArchOpcode::AtomicOrInt16
            | ArchOpcode::AtomicOrUint16
            | ArchOpcode::AtomicOrWord32
            | ArchOpcode::AtomicXorInt8
            | ArchOpcode::AtomicXorUint8
            | ArchOpcode::AtomicXorInt16
            | ArchOpcode::AtomicXorUint16
            | ArchOpcode::AtomicXorWord32
            | ArchOpcode::ArchStoreWithWriteBarrier
            | ArchOpcode::ArchAtomicStoreWithWriteBarrier
            | ArchOpcode::ArchStoreTrustedWithWriteBarrier
            | ArchOpcode::ArchStoreSkippedWriteBarrier
            | ArchOpcode::ArchAtomicStoreSkippedWriteBarrier
            | ArchOpcode::ArchStoreTrustedSkippedWriteBarrier
            | ArchOpcode::AtomicLoadInt8
            | ArchOpcode::AtomicLoadUint8
            | ArchOpcode::AtomicLoadInt16
            | ArchOpcode::AtomicLoadUint16
            | ArchOpcode::AtomicLoadWord32
            | ArchOpcode::AtomicStoreWord8
            | ArchOpcode::AtomicStoreWord16
            | ArchOpcode::AtomicStoreWord32
            | ArchOpcode::ArchLoadTrustedPointer => {
                // Already covered in architecture independent code.
                unreachable!()
            }
        }
    }

    pub unsafe fn get_instruction_latency(instr: Ptr<Instruction>) -> i32 {
        // Basic latency modeling for x64 instructions. They have been determined
        // in an empirical way.
        match instr.arch_opcode() {
            ArchOpcode::SSEFloat64Mul => 5,
            ArchOpcode::X64Imul
            | ArchOpcode::X64ImulWide
            | ArchOpcode::X64UmulWide
            | ArchOpcode::X64Imul32
            | ArchOpcode::X64ImulHigh32
            | ArchOpcode::X64UmulHigh32
            | ArchOpcode::X64Float32Abs
            | ArchOpcode::X64Float32Neg
            | ArchOpcode::X64Float64Abs
            | ArchOpcode::X64Float64Neg
            | ArchOpcode::SSEFloat32Cmp
            | ArchOpcode::SSEFloat32Add
            | ArchOpcode::SSEFloat32Sub
            | ArchOpcode::SSEFloat64Cmp
            | ArchOpcode::SSEFloat64Add
            | ArchOpcode::SSEFloat64Sub
            | ArchOpcode::SSEFloat64Max
            | ArchOpcode::SSEFloat64Min => 3,
            ArchOpcode::SSEFloat32Mul
            | ArchOpcode::SSEFloat32ToFloat64
            | ArchOpcode::SSEFloat64ToFloat32
            | ArchOpcode::SSEFloat32Round
            | ArchOpcode::SSEFloat64Round
            | ArchOpcode::SSEFloat32ToInt32
            | ArchOpcode::SSEFloat32ToUint32
            | ArchOpcode::SSEFloat64ToInt32
            | ArchOpcode::SSEFloat64ToUint32 => 4,
            ArchOpcode::X64Idiv => 49,
            ArchOpcode::X64Idiv32 => 35,
            ArchOpcode::X64Udiv => 38,
            ArchOpcode::X64Udiv32 => 26,
            ArchOpcode::SSEFloat32Div
            | ArchOpcode::SSEFloat64Div
            | ArchOpcode::SSEFloat32Sqrt
            | ArchOpcode::SSEFloat64Sqrt => 13,
            ArchOpcode::SSEFloat32ToInt64
            | ArchOpcode::SSEFloat64ToInt64
            | ArchOpcode::SSEFloat32ToUint64
            | ArchOpcode::SSEFloat64ToUint64
            | ArchOpcode::SSEFloat64ToFloat16RawBits
            | ArchOpcode::SSEFloat16RawBitsToFloat64 => 10,
            ArchOpcode::SSEFloat64Mod => 50,
            ArchOpcode::ArchTruncateDoubleToI => 6,
            _ => 1,
        }
    }
}
