// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/instruction-scheduler.cc, src/compiler/backend/instruction-scheduler.h

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__algorithm::copy_if::copy_if;
use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_68ed5;
use crate::lib::__algorithm::max_element::{
    __Cr_max_element_ScheduleGraphNode_ptr_ptr_Lambda_ScheduleGraphNode_ptr_ptr_ScheduleGraphNode_ptr_a2e73,
    __Cr_max_element_ScheduleGraphNode_ptr_ptr_Lambda_ScheduleGraphNode_ptr_ptr_ScheduleGraphNode_ptr_c0ec0,
    __Cr_max_element_ScheduleGraphNode_ptr_ptr_Lambda_ScheduleGraphNode_ptr_ptr_ScheduleGraphNode_ptr_c5c00,
};
use crate::lib::__algorithm::partition::partition;
use crate::lib::__iterator::back_insert_iterator::back_inserter;
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_178e3, reverse_iterator};
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter_pair_ArchInstResource_i8_ptr};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__utility::pair::pair;
use crate::lib::array::{__Cr_array_b7f31, array_pair_ArchInstResource_i8_6};
use crate::lib::sstream::stringstream;
use crate::lib::string::basic_string;
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_i32_a718};
use crate::src::base::bit_field::{ArchOpcodeField, base_kShift_185f4};
use crate::src::base::iterator::base_Reversed_T_104_4e1c9;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::small_vector::{
    base_SmallVector_cb3a9, base_SmallVector_fb147, base_kInlineSize_d7631, base_kInlineSize_ff5f3,
};
use crate::src::base::utils::random_number_generator::RandomNumberGenerator;
use crate::src::compiler::backend::instruction::{
    ConstantOperand, Instruction, InstructionOperand, InstructionSequence, RpoNumber, UnallocatedOperand,
    op_shl_ArchOpcode_ref,
};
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
    kIeee754Float64Pow, kIeee754Float64Sin, kIeee754Float64Sinh, kIeee754Float64Tan, kIeee754Float64Tanh,
    kMemoryAccessDirect, kSSEFloat16RawBitsToFloat64, kSSEFloat32Add, kSSEFloat32Cmp, kSSEFloat32Div, kSSEFloat32Max,
    kSSEFloat32Min, kSSEFloat32Mul, kSSEFloat32Round, kSSEFloat32Sqrt, kSSEFloat32Sub, kSSEFloat32ToFloat64,
    kSSEFloat32ToInt32, kSSEFloat32ToInt64, kSSEFloat32ToUint32, kSSEFloat32ToUint64, kSSEFloat64Add, kSSEFloat64Cmp,
    kSSEFloat64Div, kSSEFloat64ExtractHighWord32, kSSEFloat64ExtractLowWord32, kSSEFloat64InsertHighWord32,
    kSSEFloat64InsertLowWord32, kSSEFloat64LoadLowWord32, kSSEFloat64Max, kSSEFloat64Min, kSSEFloat64Mod,
    kSSEFloat64Mul, kSSEFloat64Round, kSSEFloat64SilenceNaN, kSSEFloat64Sqrt, kSSEFloat64Sub,
    kSSEFloat64ToFloat16RawBits, kSSEFloat64ToFloat32, kSSEFloat64ToInt32, kSSEFloat64ToInt64, kSSEFloat64ToUint32,
    kSSEFloat64ToUint64, kSSEInt32ToFloat32, kSSEInt32ToFloat64, kSSEInt64ToFloat32, kSSEInt64ToFloat64,
    kSSEUint32ToFloat32, kSSEUint32ToFloat64, kSSEUint64ToFloat32, kSSEUint64ToFloat64, kX64Add, kX64Add128, kX64Add32,
    kX64Add64_3, kX64And, kX64And32, kX64BitcastDL, kX64BitcastFI, kX64BitcastIF, kX64BitcastLD, kX64Blendvpd,
    kX64Blendvps, kX64Bswap, kX64Bswap32, kX64Cmp, kX64Cmp16, kX64Cmp32, kX64Cmp8, kX64Cvttpd2dq, kX64Cvttps2dq,
    kX64Dec32, kX64ExtractF128, kX64F16x8DemoteF32x4Zero, kX64F16x8DemoteF64x2Zero, kX64F16x8Qfma, kX64F16x8Qfms,
    kX64F16x8Round, kX64F16x8SConvertI16x8, kX64F16x8UConvertI16x8, kX64F32x4DemoteF64x2Zero, kX64F32x4PromoteLowF16x8,
    kX64F32x4Qfma, kX64F32x4Qfms, kX64F32x4Round, kX64F32x4SConvertI32x4, kX64F32x4UConvertI32x4, kX64F32x8Pmax,
    kX64F32x8Pmin, kX64F32x8Qfma, kX64F32x8Qfms, kX64F32x8Round, kX64F32x8SConvertI32x8, kX64F32x8UConvertI32x8,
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
use crate::src::copies::lib::__algorithm::for_each::{
    __Cr_for_each_Instruction_ptr_ptr_Lambda_Instruction_ptr_ptr_Instruction_ptr_ptr_Lambda__4618f,
    __Cr_for_each_Instruction_ptr_ptr_Lambda_Instruction_ptr_ptr_Instruction_ptr_ptr_Lambda__49e44, for_each_12a2,
};
use crate::src::copies::lib::__iterator::advance::advance_9a33;
use crate::src::flags::flags::v8_flags;
use crate::src::utils::utils::PrintF;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{SmallZoneVector, ZoneUnorderedMap_i32_ScheduleGraphNode_ptr, ZoneVector};
use rt::offset_of;

impl ResourceAllocation {
    pub unsafe fn PrintState(this: *const Self) {
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            PrintF(c"Free Units:\n".as_ptr(), rt::va!());
        }
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            PrintF(c"- Fetch".as_ptr(), rt::va!());
        }
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            PrintF(c": %d\n".as_ptr(), rt::va!(Self::GetFreeUnits(this, arch_inst_resource::kFetch) as i32));
        }
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            PrintF(c"- IntSingle".as_ptr(), rt::va!());
        }
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            PrintF(c": %d\n".as_ptr(), rt::va!(Self::GetFreeUnits(this, arch_inst_resource::kIntSingle) as i32));
        }
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            PrintF(c"- IntMulti".as_ptr(), rt::va!());
        }
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            PrintF(c": %d\n".as_ptr(), rt::va!(Self::GetFreeUnits(this, arch_inst_resource::kIntMulti) as i32));
        }
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            PrintF(c"- FP".as_ptr(), rt::va!());
        }
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            PrintF(c": %d\n".as_ptr(), rt::va!(Self::GetFreeUnits(this, arch_inst_resource::kFP) as i32));
        }
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            PrintF(c"- Load".as_ptr(), rt::va!());
        }
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            PrintF(c": %d\n".as_ptr(), rt::va!(Self::GetFreeUnits(this, arch_inst_resource::kLoad) as i32));
        }
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            PrintF(c"- Store".as_ptr(), rt::va!());
        }
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            PrintF(c": %d\n".as_ptr(), rt::va!(Self::GetFreeUnits(this, arch_inst_resource::kStore) as i32));
        }
    }
}

impl<const kDirection: u8> InstructionScheduler_SchedulingQueue<kDirection> {
    pub unsafe fn ctor(this: *mut Self, resource_table: ResourceAllocation, zone: *mut Zone) {
        SmallZoneVector::<*mut InstructionScheduler_ScheduleGraphNode, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).ready_,
            zone,
        );
        SmallZoneVector::<*mut InstructionScheduler_ScheduleGraphNode, 16>::ctor::<{ base_kInlineSize_d7631 }>(
            &raw mut (*this).waiting_,
            zone,
        );
        (*this).resource_table_ = resource_table;
        (*this).random_number_generator_ = {
            let mut t_1 = rt::room!(RandomNumberGenerator);
            RandomNumberGenerator::ctor_isize(&raw mut t_1, (*v8_flags.p()).random_seed.to_i32() as isize);
            __Cr_optional_15d95::<RandomNumberGenerator>::__Cr_new_T_389_566ab(&raw mut t_1)
        };
    }

    pub unsafe fn AddNode(this: *mut Self, node: *mut InstructionScheduler_ScheduleGraphNode) {
        base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 16>::push_back(
            &raw mut (*this).waiting_.base,
            node,
        );
    }

    pub unsafe fn AddReady(this: *mut Self, node: *mut InstructionScheduler_ScheduleGraphNode) {
        base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::push_back(
            &raw mut (*this).ready_.base,
            node,
        );
    }

    pub unsafe fn Advance(this: *mut Self, cycle: i32) {
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            PrintF(c"Advancing Cycle\n".as_ptr(), rt::va!());
        }
        let IsReady = InstructionScheduler_SchedulingQueue_Advance_Lambda::<kDirection> { cycle };
        let it = partition::<kDirection>(
            base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 16>::begin(
                &raw mut (*this).waiting_.base,
            ),
            base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 16>::end(
                &raw mut (*this).waiting_.base,
            ),
            IsReady,
        );
        base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::insert_ScheduleGraphNode_ptr_ptr(
            &raw mut (*this).ready_.base,
            base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end(&raw mut (*this).ready_.base),
            base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 16>::begin(
                &raw mut (*this).waiting_.base,
            ),
            it,
        );
        base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 16>::erase_ScheduleGraphNode_ptr_ptr(
            &raw mut (*this).waiting_.base,
            base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 16>::begin(
                &raw mut (*this).waiting_.base,
            ),
            it,
        );
        ResourceAllocation::Reset(Self::resource_table(this));
    }

    #[inline]
    pub unsafe fn IsEmpty(this: *const Self) -> bool { Self::IsWaitingEmpty(this) && Self::IsReadyEmpty(this) }

    #[inline]
    pub unsafe fn IsReadyEmpty(this: *const Self) -> bool {
        base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::empty(&raw const (*this).ready_.base)
    }

    #[inline]
    pub unsafe fn IsWaitingEmpty(this: *const Self) -> bool {
        base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 16>::empty(
            &raw const (*this).waiting_.base,
        )
    }

    #[inline]
    pub unsafe fn CanIssue(this: *mut Self, resource: ArchInstResource) -> bool {
        ResourceAllocation::CanIssue(Self::resource_table(this), resource)
    }

    #[inline]
    pub unsafe fn CanIssue_ScheduleGraphNode_ptr(
        this: *mut Self,
        node: *const InstructionScheduler_ScheduleGraphNode,
    ) -> bool {
        ResourceAllocation::CanIssue(Self::resource_table(this), InstructionScheduler_ScheduleGraphNode::resource(node))
    }

    #[inline]
    pub unsafe fn MarkIssue(this: *mut Self, resource: ArchInstResource) {
        ResourceAllocation::MarkIssue(Self::resource_table(this), resource);
        ResourceAllocation::MarkIssue(Self::resource_table(this), arch_inst_resource::kFetch);
    }

    #[inline]
    pub unsafe fn resource_table(this: *mut Self) -> *mut ResourceAllocation { &raw mut (*this).resource_table_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionScheduler_SchedulingQueue_Advance_Lambda<const kDirection: u8> {
    pub cycle: i32,
}

impl<const kDirection: u8> InstructionScheduler_SchedulingQueue_Advance_Lambda<kDirection> {
    #[inline]
    pub unsafe fn call(this: *const Self, n: *mut InstructionScheduler_ScheduleGraphNode) -> bool {
        (*this).cycle >= InstructionScheduler_ScheduleGraphNode::start_cycle(n)
    }
}

impl InstructionScheduler_SchedulingQueue<1> {
    pub unsafe fn compiler_PopBestCandidate_1_i32_84_a0885(
        this: *mut Self,
        cycle: i32,
    ) -> *mut InstructionScheduler_ScheduleGraphNode {
        if base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::empty(
            &raw const (*this).ready_.base,
        ) {
            if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                PrintF(c"Ready queue empty\n".as_ptr(), rt::va!());
            }
            return std::ptr::null_mut::<InstructionScheduler_ScheduleGraphNode>();
        }
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            {
                if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                    PrintF(c"Ready instructions:\n".as_ptr(), rt::va!());
                }
            }
            for candidate in rt::each(
                base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::begin(
                    &raw mut (*this).ready_.base,
                ),
                base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end(
                    &raw mut (*this).ready_.base,
                ),
            ) {
                if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                    rt::local!(ss, stringstream);
                    stringstream::ctor(ss);
                    let _ss = rt::guard(ss);
                    op_shl_ArchOpcode_ref(
                        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        &ArchOpcodeField::base_decode_u32_f0a0f::<
                            { ArchOpcodeField::base_kMask_abd1f },
                            { base_kShift_185f4 },
                        >(Instruction::opcode(
                            InstructionScheduler_ScheduleGraphNode::instruction(*candidate),
                        )),
                    );
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        PrintF(
                            c"- %s\n".as_ptr(),
                            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                                stringstream::str__const(t_1.p(), ss);
                                t_1.live()
                            })),
                        );
                    }
                }
            }
            ResourceAllocation::PrintState(Self::resource_table(this));
        }
        if !Self::CanIssue(this, arch_inst_resource::kFetch) {
            if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                PrintF(c"Can't fetch anymore\n".as_ptr(), rt::va!());
            }
            return std::ptr::null_mut::<InstructionScheduler_ScheduleGraphNode>();
        }
        // Filter the ready queue to only look at instructions for which we can issue.
        rt::local!(issuable, base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>);
        <base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(
            issuable,
        );
        let _issuable = rt::guard(issuable);
        copy_if::<1, 1>(
            base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::begin(
                &raw mut (*this).ready_.base,
            ),
            base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end(&raw mut (*this).ready_.base),
            back_inserter::<base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>(issuable),
            InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_108::<1, 1> { this_: this },
        );
        if <base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>::empty(issuable) {
            if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                PrintF(c"None of ready queue can issue.\n".as_ptr(), rt::va!());
            }
            return std::ptr::null_mut::<InstructionScheduler_ScheduleGraphNode>();
        }
        if (*v8_flags.p()).turbo_stress_instruction_scheduling.to_bool() {
            // Pop a random node from the queue to perform stress tests on the
            // scheduler.
            let mut candidate =
                <base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>::begin(issuable);
            advance_9a33(
                &raw mut candidate,
                RandomNumberGenerator::NextInt_i32(
                    __Cr_optional_15d95::<RandomNumberGenerator>::__Cr_op_arrow_35013(
                        &raw mut (*this).random_number_generator_,
                    ),
                    <base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>::size(issuable) as i32,
                ),
            );
            let result = *candidate;
            base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::erase(
                &raw mut (*this).ready_.base,
                __Cr_find_T_T_T_232_68ed5::<InstructionScheduler_ScheduleGraphNode>(
                    base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::begin(
                        &raw mut (*this).ready_.base,
                    ),
                    base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end(
                        &raw mut (*this).ready_.base,
                    ),
                    &raw const result,
                ),
            );
            Self::MarkIssue(this, InstructionScheduler_ScheduleGraphNode::resource(result));
            return result;
        }
        // Prioritize the instruction with the highest latency on the path to reach
        // the end of the graph.
        let best_candidate =
            __Cr_max_element_ScheduleGraphNode_ptr_ptr_Lambda_ScheduleGraphNode_ptr_ptr_ScheduleGraphNode_ptr_c5c00(
                <base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>::begin(issuable),
                <base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>::end(issuable),
                InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_130::<1, 1> { this_: this },
            );
        let result = *best_candidate;
        {
            if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                PrintF(c"Selected:\n".as_ptr(), rt::va!());
            }
        }
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss_2 = rt::guard(ss);
            op_shl_ArchOpcode_ref(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                &ArchOpcodeField::base_decode_u32_f0a0f::<{ ArchOpcodeField::base_kMask_abd1f }, { base_kShift_185f4 }>(
                    Instruction::opcode(InstructionScheduler_ScheduleGraphNode::instruction(result)),
                ),
            );
            {
                rt::temp!(t_2, basic_string<i8>);
                PrintF(
                    c"- %s\n".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                        stringstream::str__const(t_2.p(), ss);
                        t_2.live()
                    })),
                );
            }
        }
        base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::erase(
            &raw mut (*this).ready_.base,
            __Cr_find_T_T_T_232_68ed5::<InstructionScheduler_ScheduleGraphNode>(
                base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::begin(
                    &raw mut (*this).ready_.base,
                ),
                base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end(
                    &raw mut (*this).ready_.base,
                ),
                &raw const result,
            ),
        );
        Self::MarkIssue(this, InstructionScheduler_ScheduleGraphNode::resource(result));
        result
    }

    #[inline]
    pub unsafe fn compiler_GetTotalLatency_ScheduleGraphNode_ptr_const_391d9(
        this: *const Self,
        node: *const InstructionScheduler_ScheduleGraphNode,
    ) -> i32 {
        InstructionScheduler_ScheduleGraphNode::total_backward_latency(node)
    }

    /// Use this heuristic when total latencies are the same.
    #[inline]
    pub unsafe fn compiler_GetTieBreakLatency_ScheduleGraphNode_ptr_const_0b965(
        this: *const Self,
        node: *const InstructionScheduler_ScheduleGraphNode,
    ) -> usize {
        // The main heuristic looks at total latency, so start with only the
        // latency of the node for the tie-breaker.
        let mut latency = InstructionScheduler_ScheduleGraphNode::latency(node);
        // Accumulate the total latency of all the predecessors that are just
        // waiting for node to be scheduled.
        let range_1 = InstructionScheduler_ScheduleGraphNode::data_predecessors(node);
        for predecessor in rt::values(
            base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::begin_const(
                range_1 as *const base_SmallVector_cb3a9<*mut InstructionScheduler_ScheduleGraphNode, 8>,
            ),
            base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end_const(
                range_1 as *const base_SmallVector_cb3a9<*mut InstructionScheduler_ScheduleGraphNode, 8>,
            ),
        ) {
            if InstructionScheduler_ScheduleGraphNode::unscheduled_successor_count(predecessor) == 1 {
                latency =
                    latency.wrapping_add(InstructionScheduler_ScheduleGraphNode::total_backward_latency(predecessor));
            }
        }
        latency as usize
    }
}

impl InstructionScheduler_SchedulingQueue<0> {
    pub unsafe fn PopBestCandidate_0(this: *mut Self, cycle: i32) -> *mut InstructionScheduler_ScheduleGraphNode {
        if base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::empty(
            &raw const (*this).ready_.base,
        ) {
            if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                PrintF(c"Ready queue empty\n".as_ptr(), rt::va!());
            }
            return std::ptr::null_mut::<InstructionScheduler_ScheduleGraphNode>();
        }
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            {
                if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                    PrintF(c"Ready instructions:\n".as_ptr(), rt::va!());
                }
            }
            for candidate in rt::each(
                base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::begin(
                    &raw mut (*this).ready_.base,
                ),
                base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end(
                    &raw mut (*this).ready_.base,
                ),
            ) {
                if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                    rt::local!(ss, stringstream);
                    stringstream::ctor(ss);
                    let _ss = rt::guard(ss);
                    op_shl_ArchOpcode_ref(
                        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        &ArchOpcodeField::base_decode_u32_f0a0f::<
                            { ArchOpcodeField::base_kMask_abd1f },
                            { base_kShift_185f4 },
                        >(Instruction::opcode(
                            InstructionScheduler_ScheduleGraphNode::instruction(*candidate),
                        )),
                    );
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        PrintF(
                            c"- %s\n".as_ptr(),
                            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                                stringstream::str__const(t_1.p(), ss);
                                t_1.live()
                            })),
                        );
                    }
                }
            }
            ResourceAllocation::PrintState(Self::resource_table(this));
        }
        if !Self::CanIssue(this, arch_inst_resource::kFetch) {
            if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                PrintF(c"Can't fetch anymore\n".as_ptr(), rt::va!());
            }
            return std::ptr::null_mut::<InstructionScheduler_ScheduleGraphNode>();
        }
        // Filter the ready queue to only look at instructions for which we can issue.
        rt::local!(issuable, base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>);
        <base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(
            issuable,
        );
        let _issuable = rt::guard(issuable);
        copy_if::<0, 0>(
            base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::begin(
                &raw mut (*this).ready_.base,
            ),
            base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end(&raw mut (*this).ready_.base),
            back_inserter::<base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>(issuable),
            InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_108::<0, 0> { this_: this },
        );
        if <base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>::empty(issuable) {
            if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                PrintF(c"None of ready queue can issue.\n".as_ptr(), rt::va!());
            }
            return std::ptr::null_mut::<InstructionScheduler_ScheduleGraphNode>();
        }
        if (*v8_flags.p()).turbo_stress_instruction_scheduling.to_bool() {
            // Pop a random node from the queue to perform stress tests on the
            // scheduler.
            let mut candidate =
                <base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>::begin(issuable);
            advance_9a33(
                &raw mut candidate,
                RandomNumberGenerator::NextInt_i32(
                    __Cr_optional_15d95::<RandomNumberGenerator>::__Cr_op_arrow_35013(
                        &raw mut (*this).random_number_generator_,
                    ),
                    <base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>::size(issuable) as i32,
                ),
            );
            let result = *candidate;
            base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::erase(
                &raw mut (*this).ready_.base,
                __Cr_find_T_T_T_232_68ed5::<InstructionScheduler_ScheduleGraphNode>(
                    base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::begin(
                        &raw mut (*this).ready_.base,
                    ),
                    base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end(
                        &raw mut (*this).ready_.base,
                    ),
                    &raw const result,
                ),
            );
            Self::MarkIssue(this, InstructionScheduler_ScheduleGraphNode::resource(result));
            return result;
        }
        // Prioritize the instruction with the highest latency on the path to reach
        // the end of the graph.
        let best_candidate =
            __Cr_max_element_ScheduleGraphNode_ptr_ptr_Lambda_ScheduleGraphNode_ptr_ptr_ScheduleGraphNode_ptr_a2e73(
                <base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>::begin(issuable),
                <base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>::end(issuable),
                InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_130::<0, 0> { this_: this },
            );
        let result = *best_candidate;
        {
            if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                PrintF(c"Selected:\n".as_ptr(), rt::va!());
            }
        }
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss_2 = rt::guard(ss);
            op_shl_ArchOpcode_ref(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                &ArchOpcodeField::base_decode_u32_f0a0f::<{ ArchOpcodeField::base_kMask_abd1f }, { base_kShift_185f4 }>(
                    Instruction::opcode(InstructionScheduler_ScheduleGraphNode::instruction(result)),
                ),
            );
            {
                rt::temp!(t_2, basic_string<i8>);
                PrintF(
                    c"- %s\n".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                        stringstream::str__const(t_2.p(), ss);
                        t_2.live()
                    })),
                );
            }
        }
        base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::erase(
            &raw mut (*this).ready_.base,
            __Cr_find_T_T_T_232_68ed5::<InstructionScheduler_ScheduleGraphNode>(
                base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::begin(
                    &raw mut (*this).ready_.base,
                ),
                base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end(
                    &raw mut (*this).ready_.base,
                ),
                &raw const result,
            ),
        );
        Self::MarkIssue(this, InstructionScheduler_ScheduleGraphNode::resource(result));
        result
    }

    pub unsafe fn compiler_PopBestCandidate_1_i32_84_c5e49(
        this: *mut Self,
        cycle: i32,
    ) -> *mut InstructionScheduler_ScheduleGraphNode {
        if base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::empty(
            &raw const (*this).ready_.base,
        ) {
            if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                PrintF(c"Ready queue empty\n".as_ptr(), rt::va!());
            }
            return std::ptr::null_mut::<InstructionScheduler_ScheduleGraphNode>();
        }
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            {
                if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                    PrintF(c"Ready instructions:\n".as_ptr(), rt::va!());
                }
            }
            for candidate in rt::each(
                base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::begin(
                    &raw mut (*this).ready_.base,
                ),
                base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end(
                    &raw mut (*this).ready_.base,
                ),
            ) {
                if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                    rt::local!(ss, stringstream);
                    stringstream::ctor(ss);
                    let _ss = rt::guard(ss);
                    op_shl_ArchOpcode_ref(
                        (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                        &ArchOpcodeField::base_decode_u32_f0a0f::<
                            { ArchOpcodeField::base_kMask_abd1f },
                            { base_kShift_185f4 },
                        >(Instruction::opcode(
                            InstructionScheduler_ScheduleGraphNode::instruction(*candidate),
                        )),
                    );
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        PrintF(
                            c"- %s\n".as_ptr(),
                            rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                                stringstream::str__const(t_1.p(), ss);
                                t_1.live()
                            })),
                        );
                    }
                }
            }
            ResourceAllocation::PrintState(Self::resource_table(this));
        }
        if !Self::CanIssue(this, arch_inst_resource::kFetch) {
            if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                PrintF(c"Can't fetch anymore\n".as_ptr(), rt::va!());
            }
            return std::ptr::null_mut::<InstructionScheduler_ScheduleGraphNode>();
        }
        // Filter the ready queue to only look at instructions for which we can issue.
        rt::local!(issuable, base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>);
        <base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>::ctor::<{ base_kInlineSize_ff5f3 }>(
            issuable,
        );
        let _issuable = rt::guard(issuable);
        copy_if::<0, 1>(
            base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::begin(
                &raw mut (*this).ready_.base,
            ),
            base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end(&raw mut (*this).ready_.base),
            back_inserter::<base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>(issuable),
            InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_108::<0, 1> { this_: this },
        );
        if <base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>::empty(issuable) {
            if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                PrintF(c"None of ready queue can issue.\n".as_ptr(), rt::va!());
            }
            return std::ptr::null_mut::<InstructionScheduler_ScheduleGraphNode>();
        }
        if (*v8_flags.p()).turbo_stress_instruction_scheduling.to_bool() {
            // Pop a random node from the queue to perform stress tests on the
            // scheduler.
            let mut candidate =
                <base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>::begin(issuable);
            advance_9a33(
                &raw mut candidate,
                RandomNumberGenerator::NextInt_i32(
                    __Cr_optional_15d95::<RandomNumberGenerator>::__Cr_op_arrow_35013(
                        &raw mut (*this).random_number_generator_,
                    ),
                    <base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>::size(issuable) as i32,
                ),
            );
            let result = *candidate;
            base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::erase(
                &raw mut (*this).ready_.base,
                __Cr_find_T_T_T_232_68ed5::<InstructionScheduler_ScheduleGraphNode>(
                    base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::begin(
                        &raw mut (*this).ready_.base,
                    ),
                    base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end(
                        &raw mut (*this).ready_.base,
                    ),
                    &raw const result,
                ),
            );
            Self::MarkIssue(this, InstructionScheduler_ScheduleGraphNode::resource(result));
            return result;
        }
        // Prioritize the instruction with the highest latency on the path to reach
        // the end of the graph.
        let best_candidate =
            __Cr_max_element_ScheduleGraphNode_ptr_ptr_Lambda_ScheduleGraphNode_ptr_ptr_ScheduleGraphNode_ptr_c0ec0(
                <base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>::begin(issuable),
                <base_SmallVector_fb147<*mut InstructionScheduler_ScheduleGraphNode, 8>>::end(issuable),
                InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_130::<0, 1> { this_: this },
            );
        let result = *best_candidate;
        {
            if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                PrintF(c"Selected:\n".as_ptr(), rt::va!());
            }
        }
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            rt::local!(ss, stringstream);
            stringstream::ctor(ss);
            let _ss_2 = rt::guard(ss);
            op_shl_ArchOpcode_ref(
                (ss as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                &ArchOpcodeField::base_decode_u32_f0a0f::<{ ArchOpcodeField::base_kMask_abd1f }, { base_kShift_185f4 }>(
                    Instruction::opcode(InstructionScheduler_ScheduleGraphNode::instruction(result)),
                ),
            );
            {
                rt::temp!(t_2, basic_string<i8>);
                PrintF(
                    c"- %s\n".as_ptr(),
                    rt::va!(<basic_string<i8>>::__Cr_c_str_const_e0295({
                        stringstream::str__const(t_2.p(), ss);
                        t_2.live()
                    })),
                );
            }
        }
        base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::erase(
            &raw mut (*this).ready_.base,
            __Cr_find_T_T_T_232_68ed5::<InstructionScheduler_ScheduleGraphNode>(
                base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::begin(
                    &raw mut (*this).ready_.base,
                ),
                base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end(
                    &raw mut (*this).ready_.base,
                ),
                &raw const result,
            ),
        );
        Self::MarkIssue(this, InstructionScheduler_ScheduleGraphNode::resource(result));
        result
    }

    #[inline]
    pub unsafe fn compiler_GetTotalLatency_ScheduleGraphNode_ptr_const_d23f7(
        this: *const Self,
        node: *const InstructionScheduler_ScheduleGraphNode,
    ) -> i32 {
        InstructionScheduler_ScheduleGraphNode::total_forward_latency(node)
    }

    #[inline]
    pub unsafe fn compiler_GetTieBreakLatency_ScheduleGraphNode_ptr_const_17063(
        this: *const Self,
        node: *const InstructionScheduler_ScheduleGraphNode,
    ) -> usize {
        // The main heuristic looks at total latency, so start with only the
        // latency of the node for the tie-breaker.
        let mut latency = InstructionScheduler_ScheduleGraphNode::latency(node);
        // Accumulate the total latency of all the successors that are just
        // waiting for node to be scheduled.
        let range_1 = InstructionScheduler_ScheduleGraphNode::data_successors(node);
        for successor in rt::values(
            base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::begin_const(
                range_1 as *const base_SmallVector_cb3a9<*mut InstructionScheduler_ScheduleGraphNode, 8>,
            ),
            base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end_const(
                range_1 as *const base_SmallVector_cb3a9<*mut InstructionScheduler_ScheduleGraphNode, 8>,
            ),
        ) {
            if InstructionScheduler_ScheduleGraphNode::unscheduled_predecessors_count(successor) == 1 {
                latency =
                    latency.wrapping_add(InstructionScheduler_ScheduleGraphNode::total_forward_latency(successor));
            }
        }
        latency as usize
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_108<
    const kDirection: u8,
    const kUseTieBreaker: u8,
> {
    pub this_: *mut InstructionScheduler_SchedulingQueue<kDirection>,
}

impl<const kDirection: u8, const kUseTieBreaker: u8>
    InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_108<kDirection, kUseTieBreaker>
{
    #[inline]
    pub unsafe fn call(this: *const Self, c: *mut InstructionScheduler_ScheduleGraphNode) -> bool {
        InstructionScheduler_SchedulingQueue::<kDirection>::CanIssue_ScheduleGraphNode_ptr((*this).this_, c)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_130<
    const kDirection: u8,
    const kUseTieBreaker: u8,
> {
    pub this_: *mut InstructionScheduler_SchedulingQueue<kDirection>,
}

impl InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_130<1, 1> {
    #[inline]
    pub unsafe fn call_868e(
        this: *const Self,
        l: *mut InstructionScheduler_ScheduleGraphNode,
        r: *mut InstructionScheduler_ScheduleGraphNode,
    ) -> bool {
        if InstructionScheduler_SchedulingQueue::<1>::compiler_GetTotalLatency_ScheduleGraphNode_ptr_const_391d9(
            (*this).this_,
            l,
        ) == InstructionScheduler_SchedulingQueue::<1>::compiler_GetTotalLatency_ScheduleGraphNode_ptr_const_391d9(
            (*this).this_,
            r,
        ) {
            // Tie-breaking strategies.
            return InstructionScheduler_SchedulingQueue::<1>::compiler_GetTieBreakLatency_ScheduleGraphNode_ptr_const_0b965((*this).this_, l) < InstructionScheduler_SchedulingQueue::<1>::compiler_GetTieBreakLatency_ScheduleGraphNode_ptr_const_0b965((*this).this_, r);
        }
        InstructionScheduler_SchedulingQueue::<1>::compiler_GetTotalLatency_ScheduleGraphNode_ptr_const_391d9(
            (*this).this_,
            l,
        ) < InstructionScheduler_SchedulingQueue::<1>::compiler_GetTotalLatency_ScheduleGraphNode_ptr_const_391d9(
            (*this).this_,
            r,
        )
    }
}

impl InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_130<0, 1> {
    #[inline]
    pub unsafe fn call_aee9(
        this: *const Self,
        l: *mut InstructionScheduler_ScheduleGraphNode,
        r: *mut InstructionScheduler_ScheduleGraphNode,
    ) -> bool {
        if InstructionScheduler_SchedulingQueue::<0>::compiler_GetTotalLatency_ScheduleGraphNode_ptr_const_d23f7(
            (*this).this_,
            l,
        ) == InstructionScheduler_SchedulingQueue::<0>::compiler_GetTotalLatency_ScheduleGraphNode_ptr_const_d23f7(
            (*this).this_,
            r,
        ) {
            // Tie-breaking strategies.
            return InstructionScheduler_SchedulingQueue::<0>::compiler_GetTieBreakLatency_ScheduleGraphNode_ptr_const_17063((*this).this_, l) < InstructionScheduler_SchedulingQueue::<0>::compiler_GetTieBreakLatency_ScheduleGraphNode_ptr_const_17063((*this).this_, r);
        }
        InstructionScheduler_SchedulingQueue::<0>::compiler_GetTotalLatency_ScheduleGraphNode_ptr_const_d23f7(
            (*this).this_,
            l,
        ) < InstructionScheduler_SchedulingQueue::<0>::compiler_GetTotalLatency_ScheduleGraphNode_ptr_const_d23f7(
            (*this).this_,
            r,
        )
    }
}

impl InstructionScheduler_SchedulingQueue_PopBestCandidate_Lambda_130<0, 0> {
    #[inline]
    pub unsafe fn call_cf6f(
        this: *const Self,
        l: *mut InstructionScheduler_ScheduleGraphNode,
        r: *mut InstructionScheduler_ScheduleGraphNode,
    ) -> bool {
        InstructionScheduler_SchedulingQueue::<0>::compiler_GetTotalLatency_ScheduleGraphNode_ptr_const_d23f7(
            (*this).this_,
            l,
        ) < InstructionScheduler_SchedulingQueue::<0>::compiler_GetTotalLatency_ScheduleGraphNode_ptr_const_d23f7(
            (*this).this_,
            r,
        )
    }
}

impl InstructionScheduler_ScheduleGraphNode {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, instr: *mut Instruction, resource: ArchInstResource) {
        (*this).instr_ = instr;
        SmallZoneVector::<*mut Self, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(&raw mut (*this).successors_, zone);
        SmallZoneVector::<*mut Self, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(&raw mut (*this).data_successors_, zone);
        SmallZoneVector::<*mut Self, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(&raw mut (*this).predecessors_, zone);
        SmallZoneVector::<*mut Self, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(&raw mut (*this).data_predecessors_, zone);
        (*this).unscheduled_predecessors_count_ = 0;
        (*this).unscheduled_successor_count_ = 0;
        (*this).latency_ = InstructionScheduler::GetInstructionLatency(instr);
        (*this).total_forward_latency_ = -1;
        (*this).total_backward_latency_ = -1;
        (*this).start_cycle_ = -1;
        (*this).resource_ = resource;
    }

    /// Mark the instruction represented by 'node' as a dependency of this one.
    /// The current instruction will be registered as an unscheduled predecessor
    /// of 'node' (i.e. it must be scheduled before 'node').
    pub unsafe fn AddSuccessor(this: *mut Self, node: *mut Self) {
        base_SmallVector_cb3a9::<*mut Self, 8>::push_back(&raw mut (*this).successors_.base, node);
        (*node).unscheduled_predecessors_count_ = (*node).unscheduled_predecessors_count_.wrapping_add(1);
    }

    /// Mark the current instruction as dependent upon the instruction
    /// represented by 'node'. The instruction at 'node' will be registered as an
    /// unscheduled successor of the current instruction.
    pub unsafe fn AddPredecessor(this: *mut Self, node: *mut Self) {
        base_SmallVector_cb3a9::<*mut Self, 8>::push_back(&raw mut (*this).predecessors_.base, node);
        (*node).unscheduled_successor_count_ = (*node).unscheduled_successor_count_.wrapping_add(1);
    }

    /// Mark the instruction represented by 'node' as a data-dependency of this
    /// one. The current instruction will be registered as an unscheduled
    /// predecessor of 'node' (i.e. it must be scheduled before 'node').
    pub unsafe fn AddDataSuccessor(this: *mut Self, node: *mut Self) {
        base_SmallVector_cb3a9::<*mut Self, 8>::push_back(&raw mut (*this).data_successors_.base, node);
        Self::AddSuccessor(this, node);
    }

    /// Mark the current instruction as data-dependent upon the instruction
    /// represented by 'node'. The instruction at 'node' will be registered as an
    /// unscheduled successor of the current instruction.
    pub unsafe fn AddDataPredecessor(this: *mut Self, node: *mut Self) {
        base_SmallVector_cb3a9::<*mut Self, 8>::push_back(&raw mut (*this).data_predecessors_.base, node);
        Self::AddPredecessor(this, node);
    }
}

impl InstructionScheduler {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone, sequence: *mut InstructionSequence) {
        (*this).zone_ = zone;
        (*this).sequence_ = sequence;
        SmallZoneVector::<*mut Instruction, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).forward_sequence_,
            zone,
        );
        SmallZoneVector::<*mut Instruction, 8>::ctor::<{ base_kInlineSize_ff5f3 }>(
            &raw mut (*this).backward_sequence_,
            zone,
        );
        (*this).graph_ = ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::new(zone);
        InstructionScheduler_SchedulingQueue::<0>::ctor(
            &raw mut (*this).forward_ready_list_,
            Self::GetResourceTable(),
            zone,
        );
        InstructionScheduler_SchedulingQueue::<1>::ctor(
            &raw mut (*this).backward_ready_list_,
            Self::GetResourceTable(),
            zone,
        );
        (*this).last_side_effect_instr_ = std::ptr::null_mut::<InstructionScheduler_ScheduleGraphNode>();
        (*this).pending_loads_ = ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::new(zone);
        (*this).last_deopt_or_trap_ = std::ptr::null_mut::<InstructionScheduler_ScheduleGraphNode>();
        ZoneUnorderedMap_i32_ScheduleGraphNode_ptr::ctor_Zone_ptr(&raw mut (*this).operands_map_, zone, 0);
    }

    pub unsafe fn StartBlock(this: *mut Self, rpo: RpoNumber) {
        InstructionSequence::StartBlock(Self::sequence(this), rpo);
    }

    pub unsafe fn EndBlock(this: *mut Self, rpo: RpoNumber, terminator: *mut Instruction) {
        Self::Schedule(this);
        InstructionSequence::EndBlock_Instruction_ptr(Self::sequence(this), rpo, terminator);
    }

    pub unsafe fn AddInstruction(this: *mut Self, instr: *mut Instruction) {
        let flags = Self::GetInstructionFlags(this, instr);
        // Avoid adding barriers into the graph and just schedule instead. Do the
        // same for FixedRegisterParameter which are regalloc placeholders that can't
        // be moved.
        if Self::IsBarrier(this, flags) || Self::IsFixedRegisterParameter(this, instr) {
            Self::Schedule(this);
            InstructionSequence::AddInstruction(Self::sequence(this), instr);
            return;
        }
        let resource = Self::GetInstructionResource(instr);
        let new_node = Zone::New_ScheduleGraphNode(Self::zone(this), Self::zone(this), instr, resource);
        // We should not have branches in the middle of a block.
        let AddDependence = InstructionScheduler_AddInstruction_Lambda_235 { _empty: 0 };
        let AddDataDependence = InstructionScheduler_AddInstruction_Lambda_239 { _empty: 0 };
        // Make sure that instructions are not scheduled before the last
        // deoptimization or trap point when they depend on it.
        if !(*this).last_deopt_or_trap_.is_null() && Self::DependsOnDeoptOrTrap(this, instr, flags) {
            InstructionScheduler_AddInstruction_Lambda_235::call(
                &raw const AddDependence,
                (*this).last_deopt_or_trap_,
                new_node,
            );
        }
        // Instructions with side effects and memory operations can't be
        // reordered with respect to each other.
        if Self::HasSideEffect(this, flags) {
            if !(*this).last_side_effect_instr_.is_null() {
                InstructionScheduler_AddInstruction_Lambda_235::call(
                    &raw const AddDependence,
                    (*this).last_side_effect_instr_,
                    new_node,
                );
            }
            for load in rt::values(
                ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::begin(&raw mut (*this).pending_loads_),
                ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::end(&raw mut (*this).pending_loads_),
            ) {
                InstructionScheduler_AddInstruction_Lambda_235::call(&raw const AddDependence, load, new_node);
            }
            ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::internal_clear_b4641(
                &raw mut (*this).pending_loads_,
            );
            (*this).last_side_effect_instr_ = new_node;
        } else if Self::IsLoadOperation(this, flags) {
            // Load operations can't be reordered with side effects instructions but
            // independent loads can be reordered with respect to each other.
            if !(*this).last_side_effect_instr_.is_null() {
                InstructionScheduler_AddInstruction_Lambda_235::call(
                    &raw const AddDependence,
                    (*this).last_side_effect_instr_,
                    new_node,
                );
            }
            ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::internal_push_back_T_8c5cf(
                &raw mut (*this).pending_loads_,
                &raw const new_node,
            );
        } else if Instruction::IsDeoptimizeCall(instr) || Self::CanTrap(this, instr) {
            // Ensure that deopts or traps are not reordered with respect to
            // side-effect instructions.
            if !(*this).last_side_effect_instr_.is_null() {
                InstructionScheduler_AddInstruction_Lambda_235::call(
                    &raw const AddDependence,
                    (*this).last_side_effect_instr_,
                    new_node,
                );
            }
        }
        // Update last deoptimization or trap point.
        if Instruction::IsDeoptimizeCall(instr) || Self::CanTrap(this, instr) {
            (*this).last_deopt_or_trap_ = new_node;
        }
        // Look for operand dependencies.
        let mut i: usize = 0;
        while i < Instruction::InputCount(instr) {
            let input = Instruction::InputAt(instr, i) as *const InstructionOperand;
            if (*input).IsUnallocated() {
                let vreg = (*UnallocatedOperand::compiler_cast_InstructionOperand_ptr_e45dd(input)).virtual_register();
                let it = unordered_map_i32_a718::__Cr_find_i32_ref_750c3(
                    &raw mut (*this).operands_map_.base,
                    &raw const vreg,
                );
                if !__Cr_op_eq_T_T_95895::<i32, *mut InstructionScheduler_ScheduleGraphNode>(
                    it,
                    unordered_map_i32_a718::end(&raw mut (*this).operands_map_.base),
                ) {
                    InstructionScheduler_AddInstruction_Lambda_239::call(
                        &raw const AddDataDependence,
                        (*it.op_arrow()).second,
                        new_node,
                    );
                }
            }
            i += 1;
        }
        // Record the virtual registers defined by this instruction.
        let mut i: usize = 0;
        while i < Instruction::OutputCount(instr) {
            let output = Instruction::OutputAt(instr, i) as *const InstructionOperand;
            if (*output).IsUnallocated() {
                *unordered_map_i32_a718::__Cr_op_index_i32_ref_3b842(
                    &raw mut (*this).operands_map_.base,
                    &mut (*UnallocatedOperand::compiler_cast_InstructionOperand_ptr_e45dd(output)).virtual_register(),
                ) = new_node;
            } else if (*output).IsConstant() {
                *unordered_map_i32_a718::__Cr_op_index_i32_ref_3b842(
                    &raw mut (*this).operands_map_.base,
                    &mut (*ConstantOperand::compiler_cast_InstructionOperand_ptr_df8c0(output)).virtual_register(),
                ) = new_node;
            }
            i += 1;
        }
        ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::internal_push_back_T_8c5cf(
            &raw mut (*this).graph_,
            &raw const new_node,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionScheduler_AddInstruction_Lambda_235 {
    pub _empty: u8,
}

impl InstructionScheduler_AddInstruction_Lambda_235 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        pred: *mut InstructionScheduler_ScheduleGraphNode,
        succ: *mut InstructionScheduler_ScheduleGraphNode,
    ) {
        InstructionScheduler_ScheduleGraphNode::AddSuccessor(pred, succ);
        InstructionScheduler_ScheduleGraphNode::AddPredecessor(succ, pred);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionScheduler_AddInstruction_Lambda_239 {
    pub _empty: u8,
}

impl InstructionScheduler_AddInstruction_Lambda_239 {
    #[inline]
    pub unsafe fn call(
        this: *const Self,
        pred: *mut InstructionScheduler_ScheduleGraphNode,
        succ: *mut InstructionScheduler_ScheduleGraphNode,
    ) {
        InstructionScheduler_ScheduleGraphNode::AddDataSuccessor(pred, succ);
        InstructionScheduler_ScheduleGraphNode::AddDataPredecessor(succ, pred);
    }
}

impl InstructionScheduler {
    /// Perform scheduling for the current block specifying the queue type to
    /// use to determine the next best candidate.
    pub unsafe fn Schedule(this: *mut Self) {
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            PrintF(
                c"Graph size: %zu\n".as_ptr(),
                rt::va!(ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::size(&raw const (*this).graph_)),
            );
        }
        if ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::size(&raw const (*this).graph_) == 0 {
            return;
        }
        if ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::size(&raw const (*this).graph_) == 1 {
            InstructionSequence::AddInstruction(
                Self::sequence(this),
                InstructionScheduler_ScheduleGraphNode::instruction(*ZoneVector::<
                    *mut InstructionScheduler_ScheduleGraphNode,
                >::op_index(
                    &raw mut (*this).graph_, 0
                )),
            );
            Self::Reset(this);
            return;
        }
        // Compute total latencies so that we can schedule the critical path first.
        Self::ComputeTotalLatencies(this);
        let kMinGraphSizeForBackwards: usize = 4;
        if ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::size(&raw const (*this).graph_)
            >= kMinGraphSizeForBackwards
            && (*v8_flags.p()).experimental_turbo_instruction_scheduling.to_bool()
        {
            let forward_cycles = Self::ScheduleForward_1(this);
            let backward_cycles = Self::ScheduleBackward_1(this);
            if forward_cycles <= backward_cycles {
                if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                    PrintF(
                        c"Selecting forward, saves %d cycles.\n".as_ptr(),
                        rt::va!(backward_cycles.wrapping_sub(forward_cycles)),
                    );
                }
                __Cr_for_each_Instruction_ptr_ptr_Lambda_Instruction_ptr_ptr_Instruction_ptr_ptr_Lambda__4618f(
                    base_SmallVector_cb3a9::<*mut Instruction, 8>::begin(
                        Self::forward_sequence(this) as *mut base_SmallVector_cb3a9<*mut Instruction, 8>
                    ),
                    base_SmallVector_cb3a9::<*mut Instruction, 8>::end(
                        Self::forward_sequence(this) as *mut base_SmallVector_cb3a9<*mut Instruction, 8>
                    ),
                    InstructionScheduler_Schedule_Lambda_332 { this_: this },
                );
            } else {
                if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                    PrintF(
                        c"Selecting backward, saves %d cycles.\n".as_ptr(),
                        rt::va!(forward_cycles.wrapping_sub(backward_cycles)),
                    );
                }
                for_each_12a2(
                    base_SmallVector_cb3a9::<*mut Instruction, 8>::rbegin(
                        Self::backward_sequence(this) as *mut base_SmallVector_cb3a9<*mut Instruction, 8>
                    ),
                    base_SmallVector_cb3a9::<*mut Instruction, 8>::rend(
                        Self::backward_sequence(this) as *mut base_SmallVector_cb3a9<*mut Instruction, 8>
                    ),
                    InstructionScheduler_Schedule_Lambda_338 { this_: this },
                );
            }
        } else {
            // Only perform forward scheduling, with the experimental flag governing
            // whether we use the tie-breaking heuristic.
            if (*v8_flags.p()).experimental_turbo_instruction_scheduling.to_bool() {
                Self::ScheduleForward_1(this);
            } else {
                Self::ScheduleForward_0(this);
            }
            __Cr_for_each_Instruction_ptr_ptr_Lambda_Instruction_ptr_ptr_Instruction_ptr_ptr_Lambda__49e44(
                base_SmallVector_cb3a9::<*mut Instruction, 8>::begin(
                    Self::forward_sequence(this) as *mut base_SmallVector_cb3a9<*mut Instruction, 8>
                ),
                base_SmallVector_cb3a9::<*mut Instruction, 8>::end(
                    Self::forward_sequence(this) as *mut base_SmallVector_cb3a9<*mut Instruction, 8>
                ),
                InstructionScheduler_Schedule_Lambda_350 { this_: this },
            );
        }
        Self::Reset(this);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionScheduler_Schedule_Lambda_332 {
    pub this_: *mut InstructionScheduler,
}

impl InstructionScheduler_Schedule_Lambda_332 {
    #[inline]
    pub unsafe fn call(this: *const Self, inst: *mut Instruction) {
        InstructionSequence::AddInstruction(InstructionScheduler::sequence((*this).this_), inst);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionScheduler_Schedule_Lambda_338 {
    pub this_: *mut InstructionScheduler,
}

impl InstructionScheduler_Schedule_Lambda_338 {
    #[inline]
    pub unsafe fn call(this: *const Self, inst: *mut Instruction) {
        InstructionSequence::AddInstruction(InstructionScheduler::sequence((*this).this_), inst);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionScheduler_Schedule_Lambda_350 {
    pub this_: *mut InstructionScheduler,
}

impl InstructionScheduler_Schedule_Lambda_350 {
    #[inline]
    pub unsafe fn call(this: *const Self, inst: *mut Instruction) {
        InstructionSequence::AddInstruction(InstructionScheduler::sequence((*this).this_), inst);
    }
}

impl InstructionScheduler {
    /// Reset own state.
    pub unsafe fn Reset(this: *mut Self) {
        ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::internal_clear_b4641(&raw mut (*this).graph_);
        unordered_map_i32_a718::clear(&raw mut (*this).operands_map_.base);
        ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::internal_clear_b4641(
            &raw mut (*this).pending_loads_,
        );
        (*this).last_deopt_or_trap_ = std::ptr::null_mut::<InstructionScheduler_ScheduleGraphNode>();
        (*this).last_side_effect_instr_ = std::ptr::null_mut::<InstructionScheduler_ScheduleGraphNode>();
        base_SmallVector_cb3a9::<*mut Instruction, 8>::clear(&raw mut (*this).forward_sequence_.base);
        base_SmallVector_cb3a9::<*mut Instruction, 8>::clear(&raw mut (*this).backward_sequence_.base);
    }

    /// Perform forward scheduling for the current block.
    pub unsafe fn ScheduleForward_0(this: *mut Self) -> i32 {
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            PrintF(c"Trying forward scheduling\n".as_ptr(), rt::va!());
        }
        // Add nodes which don't have dependencies to the ready list.
        for node in rt::values(
            ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::begin(&raw mut (*this).graph_),
            ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::end(&raw mut (*this).graph_),
        ) {
            if !InstructionScheduler_ScheduleGraphNode::HasUnscheduledPredecessor(node) {
                InstructionScheduler_SchedulingQueue::<0>::AddReady(&raw mut (*this).forward_ready_list_, node);
            }
        }
        // Go through the ready list and schedule the instructions.
        let mut cycle: i32 = 0;
        while !InstructionScheduler_SchedulingQueue::<0>::IsEmpty(&raw const (*this).forward_ready_list_) {
            while !InstructionScheduler_SchedulingQueue::<0>::IsReadyEmpty(&raw const (*this).forward_ready_list_) {
                if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                    PrintF(c"Cycle: %d\n".as_ptr(), rt::va!(cycle));
                }
                let candidate = InstructionScheduler_SchedulingQueue::<0>::PopBestCandidate_0(
                    &raw mut (*this).forward_ready_list_,
                    cycle,
                );
                if !candidate.is_null() {
                    base_SmallVector_cb3a9::<*mut Instruction, 8>::push_back(
                        Self::forward_sequence(this) as *mut base_SmallVector_cb3a9<*mut Instruction, 8>,
                        InstructionScheduler_ScheduleGraphNode::instruction(candidate),
                    );
                    let range_2 = InstructionScheduler_ScheduleGraphNode::successors(candidate);
                    for successor in rt::values(
                        base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::begin(
                            range_2 as *mut base_SmallVector_cb3a9<*mut InstructionScheduler_ScheduleGraphNode, 8>,
                        ),
                        base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end(
                            range_2 as *mut base_SmallVector_cb3a9<*mut InstructionScheduler_ScheduleGraphNode, 8>,
                        ),
                    ) {
                        InstructionScheduler_ScheduleGraphNode::DropUnscheduledPredecessor(successor);
                        InstructionScheduler_ScheduleGraphNode::set_start_cycle(
                            successor,
                            InstructionScheduler_ScheduleGraphNode::start_cycle(successor)
                                .max(cycle.wrapping_add(InstructionScheduler_ScheduleGraphNode::latency(candidate))),
                        );
                        if !InstructionScheduler_ScheduleGraphNode::HasUnscheduledPredecessor(successor) {
                            InstructionScheduler_SchedulingQueue::<0>::AddNode(
                                &raw mut (*this).forward_ready_list_,
                                successor,
                            );
                        }
                    }
                } else {
                    // There's no candidate, so break and update the cycle.
                    break;
                }
            }
            cycle = cycle.wrapping_add(1);
            InstructionScheduler_SchedulingQueue::<0>::Advance(&raw mut (*this).forward_ready_list_, cycle);
        }
        cycle
    }

    pub unsafe fn ScheduleForward_1(this: *mut Self) -> i32 {
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            PrintF(c"Trying forward scheduling\n".as_ptr(), rt::va!());
        }
        // Add nodes which don't have dependencies to the ready list.
        for node in rt::values(
            ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::begin(&raw mut (*this).graph_),
            ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::end(&raw mut (*this).graph_),
        ) {
            if !InstructionScheduler_ScheduleGraphNode::HasUnscheduledPredecessor(node) {
                InstructionScheduler_SchedulingQueue::<0>::AddReady(&raw mut (*this).forward_ready_list_, node);
            }
        }
        // Go through the ready list and schedule the instructions.
        let mut cycle: i32 = 0;
        while !InstructionScheduler_SchedulingQueue::<0>::IsEmpty(&raw const (*this).forward_ready_list_) {
            while !InstructionScheduler_SchedulingQueue::<0>::IsReadyEmpty(&raw const (*this).forward_ready_list_) {
                if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                    PrintF(c"Cycle: %d\n".as_ptr(), rt::va!(cycle));
                }
                let candidate = InstructionScheduler_SchedulingQueue::<0>::compiler_PopBestCandidate_1_i32_84_c5e49(
                    &raw mut (*this).forward_ready_list_,
                    cycle,
                );
                if !candidate.is_null() {
                    base_SmallVector_cb3a9::<*mut Instruction, 8>::push_back(
                        Self::forward_sequence(this) as *mut base_SmallVector_cb3a9<*mut Instruction, 8>,
                        InstructionScheduler_ScheduleGraphNode::instruction(candidate),
                    );
                    let range_2 = InstructionScheduler_ScheduleGraphNode::successors(candidate);
                    for successor in rt::values(
                        base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::begin(
                            range_2 as *mut base_SmallVector_cb3a9<*mut InstructionScheduler_ScheduleGraphNode, 8>,
                        ),
                        base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end(
                            range_2 as *mut base_SmallVector_cb3a9<*mut InstructionScheduler_ScheduleGraphNode, 8>,
                        ),
                    ) {
                        InstructionScheduler_ScheduleGraphNode::DropUnscheduledPredecessor(successor);
                        InstructionScheduler_ScheduleGraphNode::set_start_cycle(
                            successor,
                            InstructionScheduler_ScheduleGraphNode::start_cycle(successor)
                                .max(cycle.wrapping_add(InstructionScheduler_ScheduleGraphNode::latency(candidate))),
                        );
                        if !InstructionScheduler_ScheduleGraphNode::HasUnscheduledPredecessor(successor) {
                            InstructionScheduler_SchedulingQueue::<0>::AddNode(
                                &raw mut (*this).forward_ready_list_,
                                successor,
                            );
                        }
                    }
                } else {
                    // There's no candidate, so break and update the cycle.
                    break;
                }
            }
            cycle = cycle.wrapping_add(1);
            InstructionScheduler_SchedulingQueue::<0>::Advance(&raw mut (*this).forward_ready_list_, cycle);
        }
        cycle
    }

    /// Perform backwardscheduling for the current block.
    pub unsafe fn ScheduleBackward_1(this: *mut Self) -> i32 {
        if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
            PrintF(c"Trying backward scheduling\n".as_ptr(), rt::va!());
        }
        // Add nodes which don't have dependencies to the ready list.
        for node in rt::values(
            ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::begin(&raw mut (*this).graph_),
            ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::end(&raw mut (*this).graph_),
        ) {
            // Ensure we reset this after trying forward!
            InstructionScheduler_ScheduleGraphNode::set_start_cycle(node, -1);
            if !InstructionScheduler_ScheduleGraphNode::HasUnscheduledSuccessor(node) {
                InstructionScheduler_SchedulingQueue::<1>::AddReady(&raw mut (*this).backward_ready_list_, node);
            }
        }
        let mut cycle: i32 = 0;
        while !InstructionScheduler_SchedulingQueue::<1>::IsEmpty(&raw const (*this).backward_ready_list_) {
            while !InstructionScheduler_SchedulingQueue::<1>::IsReadyEmpty(&raw const (*this).backward_ready_list_) {
                if (*v8_flags.p()).trace_turbo_instruction_scheduling.to_bool() {
                    PrintF(c"Cycle: %d\n".as_ptr(), rt::va!(cycle));
                }
                let candidate = InstructionScheduler_SchedulingQueue::<1>::compiler_PopBestCandidate_1_i32_84_a0885(
                    &raw mut (*this).backward_ready_list_,
                    cycle,
                );
                if !candidate.is_null() {
                    base_SmallVector_cb3a9::<*mut Instruction, 8>::push_back(
                        Self::backward_sequence(this) as *mut base_SmallVector_cb3a9<*mut Instruction, 8>,
                        InstructionScheduler_ScheduleGraphNode::instruction(candidate),
                    );
                    let range_2 = InstructionScheduler_ScheduleGraphNode::predecessors(candidate);
                    for predecessor in rt::values(
                        base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::begin(
                            range_2 as *mut base_SmallVector_cb3a9<*mut InstructionScheduler_ScheduleGraphNode, 8>,
                        ),
                        base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end(
                            range_2 as *mut base_SmallVector_cb3a9<*mut InstructionScheduler_ScheduleGraphNode, 8>,
                        ),
                    ) {
                        InstructionScheduler_ScheduleGraphNode::DropUnscheduledSuccessor(predecessor);
                        InstructionScheduler_ScheduleGraphNode::set_start_cycle(
                            predecessor,
                            InstructionScheduler_ScheduleGraphNode::start_cycle(predecessor)
                                .max(cycle.wrapping_add(InstructionScheduler_ScheduleGraphNode::latency(predecessor))),
                        );
                        if !InstructionScheduler_ScheduleGraphNode::HasUnscheduledSuccessor(predecessor) {
                            InstructionScheduler_SchedulingQueue::<1>::AddNode(
                                &raw mut (*this).backward_ready_list_,
                                predecessor,
                            );
                        }
                    }
                } else {
                    // There's no candidate, so break and update the cycle.
                    break;
                }
            }
            cycle = cycle.wrapping_add(1);
            InstructionScheduler_SchedulingQueue::<1>::Advance(&raw mut (*this).backward_ready_list_, cycle);
        }
        cycle
    }

    pub unsafe fn GetInstructionFlags(this: *const Self, instr: *const Instruction) -> i32 {
        match Instruction::arch_opcode(instr) {
            // Despite its name this opcode will produce a
            // reference to a frame slot, so it is not affected
            // by the arm64 dual stack issues mentioned below.
            kArchNop
            | kArchPause
            | kArchStackCheckOffset
            | kArchFramePointer
            | kArchParentFramePointer
            | kArchRootPointer
            | kArchStackSlot
            | kArchComment
            | kArchDeoptimize
            | kArchJmp
            | kArchBinarySearchSwitch
            | kArchRet
            | kArchTableSwitch => return kNoOpcodeFlags as i32,
            kArchTruncateDoubleToI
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
            | kIeee754Float64Tanh => return kNoOpcodeFlags as i32,
            kArchStackPointerGreaterThan => {
                // The ArchStackPointerGreaterThan instruction loads the current stack
                // pointer value and must not be reordered with instructions with side
                // effects.
                return kIsLoadOperation as i32;
            }
            kArchStackPointer | kArchSetStackPointer => {
                // Instructions that load or set the stack pointer must not be reordered
                // with instructions with side effects or with each other.
                return kHasSideEffect as i32;
            }
            kArchTrap => return kHasSideEffect as i32,
            kArchLoadTrustedPointer => {
                // May trap.
                return kIsLoadOperation as i32 | kHasSideEffect as i32;
            }
            kArchPrepareCallCFunction
            | kArchPrepareTailCall
            | kArchTailCallCodeObject
            | kArchTailCallAddress
            | kArchTailCallWasm
            | kArchTailCallWasmIndirect
            | kArchAbortCSADcheck => return kHasSideEffect as i32,
            kArchDebugBreak => return kIsBarrier as i32,
            kArchSaveCallerRegisters | kArchRestoreCallerRegisters => return kIsBarrier as i32,
            kArchCallCFunction
            | kArchCallCodeObject
            | kArchCallJSFunction
            | kArchCallWasmFunction
            | kArchCallWasmFunctionIndirect
            | kArchCallBuiltinPointer => {
                // Calls can cause GC and GC may relocate objects. If a pure instruction
                // operates on a tagged pointer that was cast to a word then it may be
                // incorrect to move the instruction across the call. Hence we mark all
                // (non-tail-)calls as barriers.
                return kIsBarrier as i32;
            }
            kArchStoreWithWriteBarrier | kArchAtomicStoreWithWriteBarrier | kArchStoreTrustedWithWriteBarrier => {
                return kHasSideEffect as i32;
            }
            kArchStoreSkippedWriteBarrier
            | kArchAtomicStoreSkippedWriteBarrier
            | kArchStoreTrustedSkippedWriteBarrier => return kHasSideEffect as i32,
            kAtomicLoadInt8 | kAtomicLoadUint8 | kAtomicLoadInt16 | kAtomicLoadUint16 | kAtomicLoadWord32 => {
                return kIsLoadOperation as i32;
            }
            kAtomicStoreWord8 | kAtomicStoreWord16 | kAtomicStoreWord32 => return kHasSideEffect as i32,
            kAtomicExchangeInt8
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
            | kAtomicXorWord32 => return kHasSideEffect as i32,
            kX64F64x2PromoteLowF32x4
            | kX64Movb
            | kX64Movdqu
            | kX64Movl
            | kX64Movq
            | kX64Movsd
            | kX64Movss
            | kX64Movsh
            | kX64Movsxbl
            | kX64Movsxbq
            | kX64Movsxlq
            | kX64Movsxwl
            | kX64Movsxwq
            | kX64Movw
            | kX64Movzxbl
            | kX64Movzxbq
            | kX64Movzxwl
            | kX64Movzxwq
            | kX64Pextrb
            | kX64Pextrw
            | kX64Pinsrb
            | kX64Pinsrd
            | kX64Pinsrq
            | kX64Pinsrw
            | kX64S128Load16Splat
            | kX64S128Load16x4S
            | kX64S128Load16x4U
            | kX64S128Load32Splat
            | kX64S128Load32x2S
            | kX64S128Load32x2U
            | kX64S128Load64Splat
            | kX64S128Load8Splat
            | kX64S128Load8x8S
            | kX64S128Load8x8U
            | kX64S128Store32Lane
            | kX64S128Store64Lane
            | kX64Word64AtomicStoreWord64
            | kX64Word64AtomicAddUint64
            | kX64Word64AtomicSubUint64
            | kX64Word64AtomicAndUint64
            | kX64Word64AtomicOrUint64
            | kX64Word64AtomicXorUint64
            | kX64Word64AtomicExchangeUint64
            | kX64Word64AtomicCompareExchangeUint64
            | kX64Movdqu256
            | kX64MovqDecompressTaggedSigned
            | kX64MovqDecompressTagged
            | kX64MovqCompressTagged
            | kX64MovqDecompressProtected
            | kX64S256Load8Splat
            | kX64S256Load16Splat
            | kX64S256Load32Splat
            | kX64S256Load64Splat
            | kX64S256Load8x16S
            | kX64S256Load8x16U
            | kX64S256Load8x8U
            | kX64S256Load16x8S
            | kX64S256Load16x8U
            | kX64S256Load32x4S
            | kX64S256Load32x4U
            | kSSEFloat32Add
            | kSSEFloat32Sub
            | kSSEFloat32Mul
            | kSSEFloat32Div
            | kSSEFloat64Add
            | kSSEFloat64Sub
            | kSSEFloat64Mul
            | kSSEFloat64Div
            | kAVXFloat32Add
            | kAVXFloat32Sub
            | kAVXFloat32Mul
            | kAVXFloat32Div
            | kAVXFloat64Add
            | kAVXFloat64Sub
            | kAVXFloat64Mul
            | kAVXFloat64Div
            | kX64Add
            | kX64Add64_3
            | kX64Add128
            | kX64Add32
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
            | kX64Idiv
            | kX64Idiv32
            | kX64Udiv
            | kX64Udiv32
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
            | kX64MFence
            | kX64LFence
            | kSSEFloat32Cmp
            | kSSEFloat32Sqrt
            | kSSEFloat32ToFloat64
            | kSSEFloat32ToInt32
            | kSSEFloat32ToUint32
            | kSSEFloat32Round
            | kSSEFloat64Cmp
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
            | kSSEFloat64ToInt32
            | kSSEFloat64ToUint32
            | kSSEFloat32ToInt64
            | kSSEFloat64ToInt64
            | kSSEFloat32ToUint64
            | kSSEFloat64ToUint64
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
            | kAVXFloat64Cmp
            | kX64Float64Abs
            | kX64Float64Neg
            | kX64Float32Abs
            | kX64Float32Neg
            | kX64MovqStoreTrustedPointer
            | kX64MovqEncodeSandboxedPointer
            | kX64MovqDecodeSandboxedPointer
            | kX64BitcastFI
            | kX64BitcastDL
            | kX64BitcastIF
            | kX64BitcastLD
            | kX64Lea32
            | kX64Lea
            | kX64Dec32
            | kX64Inc32
            | kX64Push
            | kX64Poke
            | kX64Peek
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
            | kX64Minpd
            | kX64Maxpd
            | kX64F64x2Round
            | kX64F64x2ConvertLowI32x4S
            | kX64F64x2ConvertLowI32x4U
            | kX64F32x4SConvertI32x4
            | kX64F32x8SConvertI32x8
            | kX64F32x4UConvertI32x4
            | kX64F32x8UConvertI32x8
            | kX64F32x4Qfma
            | kX64F32x4Qfms
            | kX64Minps
            | kX64Maxps
            | kX64F32x4Round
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
            | kX64I64x2ExtMulLowI32x4U
            | kX64I64x2ExtMulHighI32x4U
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
            | kX64I32x4ExtMulLowI16x8S
            | kX64I32x4ExtMulHighI16x8S
            | kX64I32x4ExtMulLowI16x8U
            | kX64I32x4ExtMulHighI16x8U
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
            | kX64I16x8ExtMulLowI8x16U
            | kX64I16x8ExtMulHighI8x16U
            | kX64I16x8ExtAddPairwiseI8x16S
            | kX64I16x16ExtAddPairwiseI8x32S
            | kX64I16x8ExtAddPairwiseI8x16U
            | kX64I16x16ExtAddPairwiseI8x32U
            | kX64I16x8Q15MulRSatS
            | kX64I16x8RelaxedQ15MulRS
            | kX64I16x8DotI8x16I7x16S
            | kX64I8x16SConvertI16x8
            | kX64I8x32SConvertI16x16
            | kX64I8x16UConvertI16x8
            | kX64I8x32UConvertI16x16
            | kX64S128Const
            | kX64S256Const
            | kX64SZero
            | kX64SAllOnes
            | kX64SNot
            | kX64SAnd
            | kX64SOr
            | kX64SXor
            | kX64SSelect
            | kX64SAndNot
            | kX64I8x16Swizzle
            | kX64I8x16Shuffle
            | kX64Vpshufd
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
            | kX64IAllTrue
            | kX64Blendvpd
            | kX64Blendvps
            | kX64Pblendvb
            | kX64I64x4ExtMulI32x4S
            | kX64I64x4ExtMulI32x4U
            | kX64I32x8ExtMulI16x8S
            | kX64I32x8ExtMulI16x8U
            | kX64I16x16ExtMulI8x16S
            | kX64I16x16ExtMulI8x16U
            | kX64TraceInstruction
            | kX64F32x8Pmin
            | kX64F32x8Pmax
            | kX64F64x4Pmin
            | kX64F64x4Pmax
            | kX64ExtractF128
            | kX64F32x8Qfma
            | kX64F32x8Qfms
            | kX64F64x4Qfma
            | kX64F64x4Qfms
            | kX64InsertI128
            | kX64I32x8DotI8x32I7x32AddS
            | kX64I16x16DotI8x32I7x32S
            | kX64F32x8Round => return Self::GetTargetInstructionFlags(this, instr),
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ComputeTotalLatencies(this: *mut Self) {
        let range_1 = base_Reversed_T_104_4e1c9::<*mut InstructionScheduler_ScheduleGraphNode>(&raw mut (*this).graph_);
        let mut begin_1 = range_1.base_begin_const_9c209();
        let end_1 = range_1.base_end_const_3780d();
        while __Cr_op_ne_T_T_222_178e3::<*mut InstructionScheduler_ScheduleGraphNode>(begin_1, end_1) {
            let node = *begin_1.__Cr_op_deref_const_71233();
            let mut max_latency: i32 = 0;
            let range_2 = InstructionScheduler_ScheduleGraphNode::successors(node);
            for successor in rt::values(
                base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::begin(
                    range_2 as *mut base_SmallVector_cb3a9<*mut InstructionScheduler_ScheduleGraphNode, 8>,
                ),
                base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end(
                    range_2 as *mut base_SmallVector_cb3a9<*mut InstructionScheduler_ScheduleGraphNode, 8>,
                ),
            ) {
                if InstructionScheduler_ScheduleGraphNode::total_forward_latency(successor) > max_latency {
                    max_latency = InstructionScheduler_ScheduleGraphNode::total_forward_latency(successor);
                }
            }
            InstructionScheduler_ScheduleGraphNode::set_total_forward_latency(
                node,
                max_latency.wrapping_add(InstructionScheduler_ScheduleGraphNode::latency(node)),
            );
            reverse_iterator::<*mut *mut InstructionScheduler_ScheduleGraphNode>::__Cr_op_inc_a5871(&raw mut begin_1);
        }
        // Only do backwards scheduling with the experimental feature.
        if (*v8_flags.p()).experimental_turbo_instruction_scheduling.to_bool() {
            for node in rt::values(
                ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::begin(&raw mut (*this).graph_),
                ZoneVector::<*mut InstructionScheduler_ScheduleGraphNode>::end(&raw mut (*this).graph_),
            ) {
                let mut max_latency: i32 = 0;
                let range_4 = InstructionScheduler_ScheduleGraphNode::predecessors(node);
                for predecessor in rt::values(
                    base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::begin(
                        range_4 as *mut base_SmallVector_cb3a9<*mut InstructionScheduler_ScheduleGraphNode, 8>,
                    ),
                    base_SmallVector_cb3a9::<*mut InstructionScheduler_ScheduleGraphNode, 8>::end(
                        range_4 as *mut base_SmallVector_cb3a9<*mut InstructionScheduler_ScheduleGraphNode, 8>,
                    ),
                ) {
                    if InstructionScheduler_ScheduleGraphNode::total_backward_latency(predecessor) > max_latency {
                        max_latency = InstructionScheduler_ScheduleGraphNode::total_backward_latency(predecessor);
                    }
                }
                InstructionScheduler_ScheduleGraphNode::set_total_backward_latency(
                    node,
                    max_latency.wrapping_add(InstructionScheduler_ScheduleGraphNode::latency(node)),
                );
            }
        }
    }
}

/// A set of flags describing properties of the instructions so that the
/// scheduler is aware of dependencies between instructions.
pub type ArchOpcodeFlags = u32;
pub const kNoOpcodeFlags: ArchOpcodeFlags = 0;
/// The instruction has some side effects (memory
/// store, function call...)
pub const kHasSideEffect: ArchOpcodeFlags = 1;
/// The instruction is a memory load.
pub const kIsLoadOperation: ArchOpcodeFlags = 2;
/// The instruction may be associated with a
/// deopt or trap check which must be run before
/// instruction e.g. div on Intel platform which
/// will raise an exception when the divisor is
/// zero.
pub const kMayNeedDeoptOrTrapCheck: ArchOpcodeFlags = 4;
/// The instruction can cause GC or it reads/writes registers
/// that are not explicitly given. Nothing can be reordered
/// across such an instruction.
pub const kIsBarrier: ArchOpcodeFlags = 8;

pub type ArchInstResource = u8;
pub mod arch_inst_resource {
    pub const kFetch: u8 = 0;
    pub const kIntSingle: u8 = 1;
    pub const kIntMulti: u8 = 2;
    pub const kFP: u8 = 3;
    pub const kLoad: u8 = 4;
    pub const kStore: u8 = 5;
    pub const kNumResources: u8 = 6;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ResourceAllocation {
    pub total_units_: __Cr_array_b7f31<i8, 6>,
    pub free_units_: __Cr_array_b7f31<i8, 6>,
}

impl ResourceAllocation {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, mut resources: array_pair_ArchInstResource_i8_6) {
        (*this).total_units_ = __Cr_array_b7f31::<i8, 6> { __elems_: [0; 6] };
        (*this).free_units_ = __Cr_array_b7f31::<i8, 6> { __elems_: [0; 6] };
        let mut begin_1 = array_pair_ArchInstResource_i8_6::begin(&raw mut resources);
        let end_1 = array_pair_ArchInstResource_i8_6::end(&raw mut resources);
        while !__Cr_op_eq_T_T_bc68b::<pair<ArchInstResource, i8>>(begin_1, end_1) {
            let pair { first: resource, second: units } = *begin_1.op_deref();
            Self::SetUnits(this, resource, units);
            __wrap_iter_pair_ArchInstResource_i8_ptr::__Cr_op_inc_0be8d(&raw mut begin_1);
        }
        Self::Reset(this);
    }

    #[inline]
    pub unsafe fn MarkIssue(this: *mut Self, resource: ArchInstResource) {
        let index = resource as i32;
        let p_1 = __Cr_array_b7f31::<i8, 6>::op_index(&raw mut (*this).free_units_, index as usize);
        *p_1 = (*p_1).wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn CanIssue(this: *const Self, resource: ArchInstResource) -> bool {
        Self::GetFreeUnits(this, resource) != 0
    }

    /// Get the number of free units of the given resource.
    #[inline]
    pub unsafe fn GetFreeUnits(this: *const Self, resource: ArchInstResource) -> i8 {
        *__Cr_array_b7f31::<i8, 6>::op_index_const(&raw const (*this).free_units_, resource as usize)
    }

    /// Reset the allocation table.
    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        for i in 0..arch_inst_resource::kNumResources as i32 {
            Self::FreeUnits(this, i as ArchInstResource);
        }
    }

    /// Set the maximum number of units for the given resource.
    #[inline]
    pub unsafe fn SetUnits(this: *mut Self, resource: ArchInstResource, units: i8) {
        *__Cr_array_b7f31::<i8, 6>::op_index(&raw mut (*this).total_units_, resource as usize) = units;
    }

    /// Set the number of free units to the maximum available.
    #[inline]
    pub unsafe fn FreeUnits(this: *mut Self, resource: ArchInstResource) {
        let total = Self::GetTotalUnits(this, resource);
        *__Cr_array_b7f31::<i8, 6>::op_index(&raw mut (*this).free_units_, resource as usize) = total;
    }

    /// Get the total number of units of the given resource.
    #[inline]
    pub unsafe fn GetTotalUnits(this: *const Self, resource: ArchInstResource) -> i8 {
        *__Cr_array_b7f31::<i8, 6>::op_index_const(&raw const (*this).total_units_, resource as usize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionScheduler {
    pub zone_: *mut Zone,
    pub sequence_: *mut InstructionSequence,
    pub forward_sequence_: SmallZoneVector<*mut Instruction, 8>,
    pub backward_sequence_: SmallZoneVector<*mut Instruction, 8>,
    pub graph_: ZoneVector<*mut InstructionScheduler_ScheduleGraphNode>,
    pub forward_ready_list_: InstructionScheduler_SchedulingQueue<0>,
    pub backward_ready_list_: InstructionScheduler_SchedulingQueue<1>,
    /// Last side effect instruction encountered while building the graph.
    pub last_side_effect_instr_: *mut InstructionScheduler_ScheduleGraphNode,
    /// Set of load instructions encountered since the last side effect instruction
    /// which will be added as predecessors of the next instruction with side
    /// effects.
    pub pending_loads_: ZoneVector<*mut InstructionScheduler_ScheduleGraphNode>,
    /// Last deoptimization or trap instruction encountered while building the
    /// graph.
    pub last_deopt_or_trap_: *mut InstructionScheduler_ScheduleGraphNode,
    /// Keep track of definition points for virtual registers. This is used to
    /// record operand dependencies in the scheduling graph.
    pub operands_map_: ZoneUnorderedMap_i32_ScheduleGraphNode_ptr,
}

impl InstructionScheduler {
    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneUnorderedMap_i32_ScheduleGraphNode_ptr::internal_dtor_01029(&raw mut (*this).operands_map_);
    }
}

/// A scheduling graph node.
/// Represent an instruction and their dependencies.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionScheduler_ScheduleGraphNode {
    pub instr_: *mut Instruction,
    pub successors_: SmallZoneVector<*mut InstructionScheduler_ScheduleGraphNode, 8>,
    pub data_successors_: SmallZoneVector<*mut InstructionScheduler_ScheduleGraphNode, 8>,
    pub predecessors_: SmallZoneVector<*mut InstructionScheduler_ScheduleGraphNode, 8>,
    pub data_predecessors_: SmallZoneVector<*mut InstructionScheduler_ScheduleGraphNode, 8>,
    /// Number of unscheduled predecessors for this node.
    pub unscheduled_predecessors_count_: i32,
    /// Number of unscheduled successors for this node.
    pub unscheduled_successor_count_: i32,
    /// Estimate of the instruction latency (the number of cycles it takes for
    /// instruction to complete).
    pub latency_: i32,
    /// The sum of all the latencies on the path from this node to the end of
    /// the graph (i.e. a node with no successor).
    pub total_forward_latency_: i32,
    /// The sum of all the latencies on the path from this node to the start of
    /// the graph (i.e. a node with no predecessor).
    pub total_backward_latency_: i32,
    /// The scheduler keeps a nominal cycle count to keep track of when the
    /// result of an instruction is available. This field is updated by the
    /// scheduler to indicate when the value of all the operands of this
    /// instruction will be available.
    pub start_cycle_: i32,
    /// The hardware resource that instr requires.
    pub resource_: ArchInstResource,
}

impl InstructionScheduler_ScheduleGraphNode {
    /// Check if all the predecessors of this instruction have been scheduled.
    #[inline]
    pub unsafe fn HasUnscheduledPredecessor(this: *mut Self) -> bool { (*this).unscheduled_predecessors_count_ != 0 }

    /// Check if all the successors of this instruction have been scheduled.
    #[inline]
    pub unsafe fn HasUnscheduledSuccessor(this: *mut Self) -> bool { (*this).unscheduled_successor_count_ != 0 }

    /// Record that we have scheduled one of the predecessors of this node.
    #[inline]
    pub unsafe fn DropUnscheduledPredecessor(this: *mut Self) {
        (*this).unscheduled_predecessors_count_ = (*this).unscheduled_predecessors_count_.wrapping_sub(1);
    }

    /// Record that we have scheduled one of the successors of this node.
    #[inline]
    pub unsafe fn DropUnscheduledSuccessor(this: *mut Self) {
        (*this).unscheduled_successor_count_ = (*this).unscheduled_successor_count_.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn unscheduled_predecessors_count(this: *const Self) -> i32 { (*this).unscheduled_predecessors_count_ }

    #[inline]
    pub unsafe fn unscheduled_successor_count(this: *const Self) -> i32 { (*this).unscheduled_successor_count_ }

    #[inline]
    pub unsafe fn instruction(this: *mut Self) -> *mut Instruction { (*this).instr_ }

    #[inline]
    pub unsafe fn successors(this: *mut Self) -> *mut SmallZoneVector<*mut Self, 8> { &raw mut (*this).successors_ }

    #[inline]
    pub unsafe fn data_successors(this: *const Self) -> *const SmallZoneVector<*mut Self, 8> {
        &raw const (*this).data_successors_
    }

    #[inline]
    pub unsafe fn predecessors(this: *mut Self) -> *mut SmallZoneVector<*mut Self, 8> { &raw mut (*this).predecessors_ }

    #[inline]
    pub unsafe fn data_predecessors(this: *const Self) -> *const SmallZoneVector<*mut Self, 8> {
        &raw const (*this).data_predecessors_
    }

    #[inline]
    pub unsafe fn latency(this: *const Self) -> i32 { (*this).latency_ }

    #[inline]
    pub unsafe fn total_forward_latency(this: *const Self) -> i32 { (*this).total_forward_latency_ }

    #[inline]
    pub unsafe fn set_total_forward_latency(this: *mut Self, latency: i32) { (*this).total_forward_latency_ = latency; }

    #[inline]
    pub unsafe fn total_backward_latency(this: *const Self) -> i32 { (*this).total_backward_latency_ }

    #[inline]
    pub unsafe fn set_total_backward_latency(this: *mut Self, latency: i32) {
        (*this).total_backward_latency_ = latency;
    }

    #[inline]
    pub unsafe fn start_cycle(this: *const Self) -> i32 { (*this).start_cycle_ }

    #[inline]
    pub unsafe fn set_start_cycle(this: *mut Self, start_cycle: i32) { (*this).start_cycle_ = start_cycle; }

    #[inline]
    pub unsafe fn resource(this: *const Self) -> ArchInstResource { (*this).resource_ }
}

/// Keep track of all nodes ready to be scheduled (i.e. all their dependencies
/// have been scheduled.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionScheduler_SchedulingQueue<const kDirection: u8> {
    pub ready_: SmallZoneVector<*mut InstructionScheduler_ScheduleGraphNode, 8>,
    pub waiting_: SmallZoneVector<*mut InstructionScheduler_ScheduleGraphNode, 16>,
    pub resource_table_: ResourceAllocation,
    pub random_number_generator_: __Cr_optional_15d95<RandomNumberGenerator>,
}

impl InstructionScheduler {
    #[inline]
    pub unsafe fn IsBarrier(this: *const Self, flags: i32) -> bool { (flags & kIsBarrier as i32) != 0 }

    /// Check whether the given instruction has side effects (e.g. function call,
    /// memory store).
    #[inline]
    pub unsafe fn HasSideEffect(this: *const Self, flags: i32) -> bool { (flags & kHasSideEffect as i32) != 0 }

    /// Return true if the instruction is a memory load.
    #[inline]
    pub unsafe fn IsLoadOperation(this: *const Self, flags: i32) -> bool { (flags & kIsLoadOperation as i32) != 0 }

    #[inline]
    pub unsafe fn CanTrap(this: *const Self, instr: *const Instruction) -> bool {
        Instruction::IsTrap(instr)
            || Instruction::IsConditionalTrap(instr)
            || (Instruction::HasMemoryAccessMode(instr)
                && Instruction::memory_access_mode(instr) != kMemoryAccessDirect)
    }

    /// The scheduler will not move the following instructions before the last
    /// deopt/trap check:
    ///  * loads (this is conservative)
    ///  * instructions with side effect
    ///  * other deopts/traps
    /// Any other instruction can be moved, apart from those that raise exceptions
    /// on specific inputs - these are filtered out by the deopt/trap check.
    #[inline]
    pub unsafe fn MayNeedDeoptOrTrapCheck(this: *const Self, instr: *const Instruction) -> bool {
        (Self::GetInstructionFlags(this, instr) & kMayNeedDeoptOrTrapCheck as i32) != 0
    }

    /// Return true if the instruction cannot be moved before the last deopt or
    /// trap point we encountered.
    #[inline]
    pub unsafe fn DependsOnDeoptOrTrap(this: *const Self, instr: *const Instruction, flags: i32) -> bool {
        Self::MayNeedDeoptOrTrapCheck(this, instr)
            || Instruction::IsDeoptimizeCall(instr)
            || Self::CanTrap(this, instr)
            || Self::HasSideEffect(this, flags)
            || Self::IsLoadOperation(this, flags)
    }

    /// Live-in register markers are nop instructions which are emitted at the
    /// beginning of a basic block so that the register allocator will find a
    /// defining instruction for live-in values. They must not be moved.
    /// Identify nops used as a definition point for live-in registers at
    /// function entry.
    #[inline]
    pub unsafe fn IsFixedRegisterParameter(this: *const Self, instr: *const Instruction) -> bool {
        Instruction::arch_opcode(instr) == kArchNop
            && Instruction::OutputCount(instr) == 1
            && (*Instruction::OutputAt_const(instr, 0)).IsUnallocated()
            && ((*UnallocatedOperand::compiler_cast_InstructionOperand_ptr_e45dd(Instruction::OutputAt_const(
                instr, 0,
            )))
            .HasFixedRegisterPolicy()
                || (*UnallocatedOperand::compiler_cast_InstructionOperand_ptr_e45dd(Instruction::OutputAt_const(
                    instr, 0,
                )))
                .HasFixedFPRegisterPolicy())
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn sequence(this: *mut Self) -> *mut InstructionSequence { (*this).sequence_ }

    #[inline]
    pub unsafe fn forward_sequence(this: *mut Self) -> *mut SmallZoneVector<*mut Instruction, 8> {
        &raw mut (*this).forward_sequence_
    }

    #[inline]
    pub unsafe fn backward_sequence(this: *mut Self) -> *mut SmallZoneVector<*mut Instruction, 8> {
        &raw mut (*this).backward_sequence_
    }
}
