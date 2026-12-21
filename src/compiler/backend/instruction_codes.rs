// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/instruction-codes.h

use crate::src::base::logging::unreachable;
use crate::src::compiler::write_barrier_kind::WriteBarrierKind;
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Modes for ArchStoreWithWriteBarrier below.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RecordWriteMode {
    ValueIsMap,
    ValueIsPointer,
    ValueIsTrustedPointer,
    ValueIsEphemeronKey,
    ValueIsAny,
}

impl RecordWriteMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::ValueIsMap as i32 || number > Self::ValueIsAny as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[inline]
pub unsafe fn write_barrier_kind_to_record_write_mode(write_barrier_kind: WriteBarrierKind) -> RecordWriteMode {
    match write_barrier_kind {
        WriteBarrierKind::MapWriteBarrier => return RecordWriteMode::ValueIsMap,
        WriteBarrierKind::PointerWriteBarrier => return RecordWriteMode::ValueIsPointer,
        WriteBarrierKind::TrustedPointerWriteBarrier => return RecordWriteMode::ValueIsTrustedPointer,
        WriteBarrierKind::EphemeronKeyWriteBarrier => return RecordWriteMode::ValueIsEphemeronKey,
        WriteBarrierKind::FullWriteBarrier => return RecordWriteMode::ValueIsAny,
        // Should not be passed as argument.
        _ => {}
    }
    unreachable!()
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ArchOpcode {
    ArchTailCallCodeObject,
    ArchTailCallAddress,
    ArchTailCallWasm,
    ArchTailCallWasmIndirect,
    ArchCallCodeObject,
    ArchCallJSFunction,
    ArchCallWasmFunction,
    ArchCallWasmFunctionIndirect,
    ArchCallCFunction,
    ArchCallBuiltinPointer,
    ArchPrepareCallCFunction,
    ArchSaveCallerRegisters,
    ArchRestoreCallerRegisters,
    ArchPrepareTailCall,
    ArchJmp,
    ArchBinarySearchSwitch,
    ArchTableSwitch,
    ArchNop,
    ArchPause,
    ArchAbortCSADcheck,
    ArchDebugBreak,
    ArchComment,
    ArchDeoptimize,
    ArchTrap,
    ArchRet,
    ArchFramePointer,
    ArchRootPointer,
    ArchStackPointer,
    ArchSetStackPointer,
    ArchParentFramePointer,
    ArchTruncateDoubleToI,
    ArchStackSlot,
    ArchStackPointerGreaterThan,
    ArchStackCheckOffset,
    Ieee754Float64Acos,
    Ieee754Float64Acosh,
    Ieee754Float64Asin,
    Ieee754Float64Asinh,
    Ieee754Float64Atan,
    Ieee754Float64Atanh,
    Ieee754Float64Atan2,
    Ieee754Float64Cbrt,
    Ieee754Float64Cos,
    Ieee754Float64Cosh,
    Ieee754Float64Exp,
    Ieee754Float64Expm1,
    Ieee754Float64Log,
    Ieee754Float64Log1p,
    Ieee754Float64Log10,
    Ieee754Float64Log2,
    Ieee754Float64Pow,
    Ieee754Float64Sin,
    Ieee754Float64Sinh,
    Ieee754Float64Tan,
    Ieee754Float64Tanh,
    AtomicExchangeInt8,
    AtomicExchangeUint8,
    AtomicExchangeInt16,
    AtomicExchangeUint16,
    AtomicExchangeWord32,
    AtomicExchangeWithWriteBarrier,
    AtomicCompareExchangeInt8,
    AtomicCompareExchangeUint8,
    AtomicCompareExchangeInt16,
    AtomicCompareExchangeUint16,
    AtomicCompareExchangeWord32,
    AtomicCompareExchangeWithWriteBarrier,
    AtomicAddInt8,
    AtomicAddUint8,
    AtomicAddInt16,
    AtomicAddUint16,
    AtomicAddWord32,
    AtomicSubInt8,
    AtomicSubUint8,
    AtomicSubInt16,
    AtomicSubUint16,
    AtomicSubWord32,
    AtomicAndInt8,
    AtomicAndUint8,
    AtomicAndInt16,
    AtomicAndUint16,
    AtomicAndWord32,
    AtomicOrInt8,
    AtomicOrUint8,
    AtomicOrInt16,
    AtomicOrUint16,
    AtomicOrWord32,
    AtomicXorInt8,
    AtomicXorUint8,
    AtomicXorInt16,
    AtomicXorUint16,
    AtomicXorWord32,
    ArchStoreWithWriteBarrier,
    ArchAtomicStoreWithWriteBarrier,
    ArchStoreTrustedWithWriteBarrier,
    ArchStoreSkippedWriteBarrier,
    ArchAtomicStoreSkippedWriteBarrier,
    ArchStoreTrustedSkippedWriteBarrier,
    AtomicLoadInt8,
    AtomicLoadUint8,
    AtomicLoadInt16,
    AtomicLoadUint16,
    AtomicLoadWord32,
    AtomicStoreWord8,
    AtomicStoreWord16,
    AtomicStoreWord32,
    ArchLoadTrustedPointer,
    X64F64x2PromoteLowF32x4,
    X64Movb,
    X64Movdqu,
    X64Movl,
    X64Movq,
    X64Movsd,
    X64Movss,
    X64Movsh,
    X64Movsxbl,
    X64Movsxbq,
    X64Movsxlq,
    X64Movsxwl,
    X64Movsxwq,
    X64Movw,
    X64Movzxbl,
    X64Movzxbq,
    X64Movzxwl,
    X64Movzxwq,
    X64Pextrb,
    X64Pextrw,
    X64Pinsrb,
    X64Pinsrd,
    X64Pinsrq,
    X64Pinsrw,
    X64S128Load16Splat,
    X64S128Load16x4S,
    X64S128Load16x4U,
    X64S128Load32Splat,
    X64S128Load32x2S,
    X64S128Load32x2U,
    X64S128Load64Splat,
    X64S128Load8Splat,
    X64S128Load8x8S,
    X64S128Load8x8U,
    X64S128Store32Lane,
    X64S128Store64Lane,
    X64Word64AtomicStoreWord64,
    X64Word64AtomicAddUint64,
    X64Word64AtomicSubUint64,
    X64Word64AtomicAndUint64,
    X64Word64AtomicOrUint64,
    X64Word64AtomicXorUint64,
    X64Word64AtomicExchangeUint64,
    X64Word64AtomicCompareExchangeUint64,
    X64Movdqu256,
    X64MovqDecompressTaggedSigned,
    X64MovqDecompressTagged,
    X64MovqCompressTagged,
    X64MovqDecompressProtected,
    X64S256Load8Splat,
    X64S256Load16Splat,
    X64S256Load32Splat,
    X64S256Load64Splat,
    X64S256Load8x16S,
    X64S256Load8x16U,
    X64S256Load8x8U,
    X64S256Load16x8S,
    X64S256Load16x8U,
    X64S256Load32x4S,
    X64S256Load32x4U,
    SSEFloat32Add,
    SSEFloat32Sub,
    SSEFloat32Mul,
    SSEFloat32Div,
    SSEFloat64Add,
    SSEFloat64Sub,
    SSEFloat64Mul,
    SSEFloat64Div,
    AVXFloat32Add,
    AVXFloat32Sub,
    AVXFloat32Mul,
    AVXFloat32Div,
    AVXFloat64Add,
    AVXFloat64Sub,
    AVXFloat64Mul,
    AVXFloat64Div,
    X64Add,
    X64Add64_3,
    X64Add128,
    X64Add32,
    X64Sub128,
    X64And,
    X64And32,
    X64Cmp,
    X64Cmp32,
    X64Cmp16,
    X64Cmp8,
    X64Cmp32Any,
    X64Test,
    X64Test32,
    X64Test16,
    X64Test8,
    X64Or,
    X64Or32,
    X64Xor,
    X64Xor32,
    X64Sub,
    X64Sub32,
    X64Imul,
    X64ImulWide,
    X64UmulWide,
    X64Imul32,
    X64ImulHigh32,
    X64UmulHigh32,
    X64Idiv,
    X64Idiv32,
    X64Udiv,
    X64Udiv32,
    X64Not,
    X64Not32,
    X64Neg,
    X64Neg32,
    X64Shl,
    X64Shl32,
    X64Shr,
    X64Shr32,
    X64Sar,
    X64Sar32,
    X64Rol,
    X64Rol32,
    X64Ror,
    X64Ror32,
    X64Lzcnt,
    X64Lzcnt32,
    X64Tzcnt,
    X64Tzcnt32,
    X64Popcnt,
    X64Popcnt32,
    X64Bswap,
    X64Bswap32,
    X64MFence,
    X64LFence,
    SSEFloat32Cmp,
    SSEFloat32Sqrt,
    SSEFloat32ToFloat64,
    SSEFloat32ToInt32,
    SSEFloat32ToUint32,
    SSEFloat32Round,
    SSEFloat64Cmp,
    SSEFloat64Mod,
    SSEFloat64Sqrt,
    SSEFloat64Round,
    SSEFloat32Max,
    SSEFloat64Max,
    SSEFloat32Min,
    SSEFloat64Min,
    SSEFloat64ToFloat32,
    SSEFloat64ToFloat16RawBits,
    SSEFloat16RawBitsToFloat64,
    SSEFloat64ToInt32,
    SSEFloat64ToUint32,
    SSEFloat32ToInt64,
    SSEFloat64ToInt64,
    SSEFloat32ToUint64,
    SSEFloat64ToUint64,
    SSEInt32ToFloat64,
    SSEInt32ToFloat32,
    SSEInt64ToFloat32,
    SSEInt64ToFloat64,
    SSEUint64ToFloat32,
    SSEUint64ToFloat64,
    SSEUint32ToFloat64,
    SSEUint32ToFloat32,
    SSEFloat64ExtractLowWord32,
    SSEFloat64ExtractHighWord32,
    SSEFloat64InsertLowWord32,
    SSEFloat64InsertHighWord32,
    SSEFloat64LoadLowWord32,
    SSEFloat64SilenceNaN,
    AVXFloat32Cmp,
    AVXFloat64Cmp,
    X64Float64Abs,
    X64Float64Neg,
    X64Float32Abs,
    X64Float32Neg,
    X64MovqStoreTrustedPointer,
    X64MovqEncodeSandboxedPointer,
    X64MovqDecodeSandboxedPointer,
    X64BitcastFI,
    X64BitcastDL,
    X64BitcastIF,
    X64BitcastLD,
    X64Lea32,
    X64Lea,
    X64Dec32,
    X64Inc32,
    X64Push,
    X64Poke,
    X64Peek,
    X64Cvttps2dq,
    X64Cvttpd2dq,
    X64I32x4TruncF64x2UZero,
    X64I32x4TruncF32x4U,
    X64I32x8TruncF32x8U,
    X64FSplat,
    X64FExtractLane,
    X64FReplaceLane,
    X64FAbs,
    X64FNeg,
    X64FSqrt,
    X64FAdd,
    X64FSub,
    X64FMul,
    X64FDiv,
    X64FMin,
    X64FMax,
    X64FEq,
    X64FNe,
    X64FLt,
    X64FLe,
    X64F64x2Qfma,
    X64F64x2Qfms,
    X64Minpd,
    X64Maxpd,
    X64F64x2Round,
    X64F64x2ConvertLowI32x4S,
    X64F64x2ConvertLowI32x4U,
    X64F32x4SConvertI32x4,
    X64F32x8SConvertI32x8,
    X64F32x4UConvertI32x4,
    X64F32x8UConvertI32x8,
    X64F32x4Qfma,
    X64F32x4Qfms,
    X64Minps,
    X64Maxps,
    X64F32x4Round,
    X64F32x4DemoteF64x2Zero,
    X64F16x8Round,
    X64I16x8SConvertF16x8,
    X64I16x8UConvertF16x8,
    X64F16x8SConvertI16x8,
    X64F16x8UConvertI16x8,
    X64F16x8DemoteF32x4Zero,
    X64F16x8DemoteF64x2Zero,
    X64F32x4PromoteLowF16x8,
    X64F16x8Qfma,
    X64F16x8Qfms,
    X64Minph,
    X64Maxph,
    X64ISplat,
    X64IExtractLane,
    X64IAbs,
    X64INeg,
    X64IBitMask,
    X64IShl,
    X64IShrS,
    X64IAdd,
    X64ISub,
    X64IMul,
    X64IEq,
    X64IGtS,
    X64IGeS,
    X64INe,
    X64IShrU,
    X64I64x2ExtMulLowI32x4S,
    X64I64x2ExtMulHighI32x4S,
    X64I64x2ExtMulLowI32x4U,
    X64I64x2ExtMulHighI32x4U,
    X64I64x2ExtMulEvenI32x4S,
    X64I64x2ExtMulEvenI32x4U,
    X64I64x2SConvertI32x4Low,
    X64I64x2SConvertI32x4High,
    X64I64x4SConvertI32x4,
    X64I64x2UConvertI32x4Low,
    X64I64x2UConvertI32x4High,
    X64I64x4UConvertI32x4,
    X64I32x4SConvertF32x4,
    X64I32x8SConvertF32x8,
    X64I32x4SConvertI16x8Low,
    X64I32x4SConvertI16x8High,
    X64I32x8SConvertI16x8,
    X64IMinS,
    X64IMaxS,
    X64I32x4UConvertF32x4,
    X64I32x8UConvertF32x8,
    X64I32x4UConvertI16x8Low,
    X64I32x4UConvertI16x8High,
    X64I32x8UConvertI16x8,
    X64IMinU,
    X64IMaxU,
    X64IGtU,
    X64IGeU,
    X64I32x4DotI16x8S,
    X64I32x8DotI16x16S,
    X64I32x4DotI8x16I7x16AddS,
    X64I32x4ExtMulLowI16x8S,
    X64I32x4ExtMulHighI16x8S,
    X64I32x4ExtMulLowI16x8U,
    X64I32x4ExtMulHighI16x8U,
    X64I32x4ExtAddPairwiseI16x8S,
    X64I32x8ExtAddPairwiseI16x16S,
    X64I32x4ExtAddPairwiseI16x8U,
    X64I32x8ExtAddPairwiseI16x16U,
    X64I32x4TruncSatF64x2SZero,
    X64I32x4TruncSatF64x2UZero,
    X64I32X4ShiftZeroExtendI8x16,
    X64IExtractLaneS,
    X64I16x8SConvertI8x16Low,
    X64I16x8SConvertI8x16High,
    X64I16x16SConvertI8x16,
    X64I16x8SConvertI32x4,
    X64I16x16SConvertI32x8,
    X64IAddSatS,
    X64ISubSatS,
    X64I16x8UConvertI8x16Low,
    X64I16x8UConvertI8x16High,
    X64I16x16UConvertI8x16,
    X64I16x8UConvertI32x4,
    X64I16x16UConvertI32x8,
    X64IAddSatU,
    X64ISubSatU,
    X64IRoundingAverageU,
    X64I16x8ExtMulLowI8x16S,
    X64I16x8ExtMulHighI8x16S,
    X64I16x8ExtMulLowI8x16U,
    X64I16x8ExtMulHighI8x16U,
    X64I16x8ExtAddPairwiseI8x16S,
    X64I16x16ExtAddPairwiseI8x32S,
    X64I16x8ExtAddPairwiseI8x16U,
    X64I16x16ExtAddPairwiseI8x32U,
    X64I16x8Q15MulRSatS,
    X64I16x8RelaxedQ15MulRS,
    X64I16x8DotI8x16I7x16S,
    X64I8x16SConvertI16x8,
    X64I8x32SConvertI16x16,
    X64I8x16UConvertI16x8,
    X64I8x32UConvertI16x16,
    X64S128Const,
    X64S256Const,
    X64SZero,
    X64SAllOnes,
    X64SNot,
    X64SAnd,
    X64SOr,
    X64SXor,
    X64SSelect,
    X64SAndNot,
    X64I8x16Swizzle,
    X64I8x16Shuffle,
    X64Vpshufd,
    X64Vpermq,
    X64I8x16Popcnt,
    X64Shufps,
    X64S32x4Rotate,
    X64S32x4Swizzle,
    X64S32x4Shuffle,
    X64Vpshufb,
    X64S16x8Blend,
    X64S16x8HalfShuffle1,
    X64S16x8HalfShuffle2,
    X64S8x16Alignr,
    X64S16x8Dup,
    X64S8x16Dup,
    X64S16x8UnzipHigh,
    X64S16x8UnzipLow,
    X64S8x16UnzipHigh,
    X64S8x16UnzipLow,
    X64S64x2UnpackHigh,
    X64S32x4UnpackHigh,
    X64S16x8UnpackHigh,
    X64S8x16UnpackHigh,
    X64S32x8UnpackHigh,
    X64S64x2UnpackLow,
    X64S32x4UnpackLow,
    X64S16x8UnpackLow,
    X64S8x16UnpackLow,
    X64S32x8UnpackLow,
    X64S8x16TransposeLow,
    X64S8x16TransposeHigh,
    X64S8x8Reverse,
    X64S8x4Reverse,
    X64S8x2Reverse,
    X64V128AnyTrue,
    X64IAllTrue,
    X64Blendvpd,
    X64Blendvps,
    X64Pblendvb,
    X64I64x4ExtMulI32x4S,
    X64I64x4ExtMulI32x4U,
    X64I64x4MulEvenI32x8S,
    X64I64x4MulEvenI32x8U,
    X64I32x8ExtMulI16x8S,
    X64I32x8ExtMulI16x8U,
    X64I16x16ExtMulI8x16S,
    X64I16x16ExtMulI8x16U,
    X64TraceInstruction,
    X64F32x8Pmin,
    X64F32x8Pmax,
    X64F64x4Pmin,
    X64F64x4Pmax,
    X64ExtractF128,
    X64F32x8Qfma,
    X64F32x8Qfms,
    X64F64x4Qfma,
    X64F64x4Qfms,
    X64InsertI128,
    X64I32x8DotI8x32I7x32AddS,
    X64I16x16DotI8x32I7x32S,
    X64F32x8Round,
}

impl ArchOpcode {
    pub const LAST_ARCH_OPCODE: Self = Self::X64F32x8Round;
}

impl ArchOpcode {
    // The one with this number, if there is one.
    #[inline(always)]
    pub const fn try_from_raw(number: u32) -> Option<Self> {
        if number > Self::LAST_ARCH_OPCODE as u32 {
            return None;
        }
        Some(unsafe { std::mem::transmute(number) })
    }

    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::LAST_ARCH_OPCODE as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AddressingMode {
    Mode_None,
    Mode_MR,
    Mode_MRI,
    Mode_MR1,
    Mode_MR2,
    Mode_MR4,
    Mode_MR8,
    Mode_MR1I,
    Mode_MR2I,
    Mode_MR4I,
    Mode_MR8I,
    Mode_M1,
    Mode_M2,
    Mode_M4,
    Mode_M8,
    Mode_M1I,
    Mode_M2I,
    Mode_M4I,
    Mode_M8I,
    Mode_Root,
    Mode_MCR,
    Mode_MCRI,
}

impl AddressingMode {
    pub const LAST_ADDRESSING_MODE: Self = Self::Mode_MCRI;
}

impl AddressingMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::LAST_ADDRESSING_MODE as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// The mode of the flags continuation (see below).
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FlagsMode {
    Flags_none = 0,
    Flags_branch = 1,
    Flags_deoptimize = 2,
    Flags_set = 3,
    Flags_trap = 4,
    Flags_select = 5,
    Flags_conditional_trap = 6,
    Flags_conditional_branch = 7,
}

impl FlagsMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::Flags_conditional_branch as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

/// The condition of flags continuation (see below).
#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FlagsCondition {
    Equal,
    NotEqual,
    SignedLessThan,
    SignedGreaterThanOrEqual,
    SignedLessThanOrEqual,
    SignedGreaterThan,
    UnsignedLessThan,
    UnsignedGreaterThanOrEqual,
    UnsignedLessThanOrEqual,
    UnsignedGreaterThan,
    FloatLessThanOrUnordered,
    FloatGreaterThanOrEqual,
    FloatLessThanOrEqual,
    FloatGreaterThanOrUnordered,
    FloatLessThan,
    FloatGreaterThanOrEqualOrUnordered,
    FloatLessThanOrEqualOrUnordered,
    FloatGreaterThan,
    UnorderedEqual,
    UnorderedNotEqual,
    Overflow,
    NotOverflow,
    PositiveOrZero,
    Negative,
    IsNaN,
    IsNotNaN,
}

impl FlagsCondition {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::IsNotNaN as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub const STACK_POINTER_GREATER_THAN_CONDITION: FlagsCondition = FlagsCondition::UnsignedGreaterThan;

#[inline]
pub unsafe fn negate_flags_condition(condition: FlagsCondition) -> FlagsCondition {
    FlagsCondition::from_raw((condition as i32 ^ 1) as u8)
}

impl MemoryAccessMode {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::MemoryAccessTrapping as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MemoryAccessMode {
    MemoryAccessDirect = 0,
    MemoryAccessTrapping = 1,
}

impl AtomicWidth {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: i32) -> Self {
        if number < Self::Word32 as i32 || number > Self::Word64 as i32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AtomicWidth {
    Word32,
    Word64,
}

impl LaneSize {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::L64 as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LaneSize {
    L8 = 0,
    L16 = 1,
    L32 = 2,
    L64 = 3,
}

#[inline]
pub unsafe fn lane_size_bits(size: LaneSize) -> i32 {
    match size {
        LaneSize::L8 => 8,
        LaneSize::L16 => 16,
        LaneSize::L32 => 32,
        LaneSize::L64 => 64,
    }
}

impl VectorLength {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::V512 as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VectorLength {
    V64 = 0,
    V128 = 1,
    V256 = 2,
    V512 = 3,
}

pub const LAZY_DEOPT_ON_THROW_SENTINEL: i32 = -1;

/// TODO(turbofan): {has_memory_access_mode} is currently only used to guard
/// decoding (in CodeGenerator and InstructionScheduler). Encoding (in
/// InstructionSelector) is not yet guarded. There are in fact instructions for
/// which InstructionSelector does set a MemoryAccessMode but CodeGenerator
/// doesn't care to consume it (e.g. kArm64LdrDecompressTaggedSigned). This is
/// scary. {has_memory_access_mode} does not include these instructions, so they can
/// be easily found by guarding encoding.
#[inline]
pub unsafe fn has_memory_access_mode(opcode: ArchOpcode) -> bool {
    match opcode {
        ArchOpcode::AtomicExchangeInt8 => true,
        ArchOpcode::AtomicExchangeUint8 => true,
        ArchOpcode::AtomicExchangeInt16 => true,
        ArchOpcode::AtomicExchangeUint16 => true,
        ArchOpcode::AtomicExchangeWord32 => true,
        ArchOpcode::AtomicExchangeWithWriteBarrier => true,
        ArchOpcode::AtomicCompareExchangeInt8 => true,
        ArchOpcode::AtomicCompareExchangeUint8 => true,
        ArchOpcode::AtomicCompareExchangeInt16 => true,
        ArchOpcode::AtomicCompareExchangeUint16 => true,
        ArchOpcode::AtomicCompareExchangeWord32 => true,
        ArchOpcode::AtomicCompareExchangeWithWriteBarrier => true,
        ArchOpcode::AtomicAddInt8 => true,
        ArchOpcode::AtomicAddUint8 => true,
        ArchOpcode::AtomicAddInt16 => true,
        ArchOpcode::AtomicAddUint16 => true,
        ArchOpcode::AtomicAddWord32 => true,
        ArchOpcode::AtomicSubInt8 => true,
        ArchOpcode::AtomicSubUint8 => true,
        ArchOpcode::AtomicSubInt16 => true,
        ArchOpcode::AtomicSubUint16 => true,
        ArchOpcode::AtomicSubWord32 => true,
        ArchOpcode::AtomicAndInt8 => true,
        ArchOpcode::AtomicAndUint8 => true,
        ArchOpcode::AtomicAndInt16 => true,
        ArchOpcode::AtomicAndUint16 => true,
        ArchOpcode::AtomicAndWord32 => true,
        ArchOpcode::AtomicOrInt8 => true,
        ArchOpcode::AtomicOrUint8 => true,
        ArchOpcode::AtomicOrInt16 => true,
        ArchOpcode::AtomicOrUint16 => true,
        ArchOpcode::AtomicOrWord32 => true,
        ArchOpcode::AtomicXorInt8 => true,
        ArchOpcode::AtomicXorUint8 => true,
        ArchOpcode::AtomicXorInt16 => true,
        ArchOpcode::AtomicXorUint16 => true,
        ArchOpcode::AtomicXorWord32 => true,
        ArchOpcode::ArchStoreWithWriteBarrier => true,
        ArchOpcode::ArchAtomicStoreWithWriteBarrier => true,
        ArchOpcode::ArchStoreTrustedWithWriteBarrier => true,
        ArchOpcode::ArchStoreSkippedWriteBarrier => true,
        ArchOpcode::ArchAtomicStoreSkippedWriteBarrier => true,
        ArchOpcode::ArchStoreTrustedSkippedWriteBarrier => true,
        ArchOpcode::AtomicLoadInt8 => true,
        ArchOpcode::AtomicLoadUint8 => true,
        ArchOpcode::AtomicLoadInt16 => true,
        ArchOpcode::AtomicLoadUint16 => true,
        ArchOpcode::AtomicLoadWord32 => true,
        ArchOpcode::AtomicStoreWord8 => true,
        ArchOpcode::AtomicStoreWord16 => true,
        ArchOpcode::AtomicStoreWord32 => true,
        ArchOpcode::ArchLoadTrustedPointer => true,
        ArchOpcode::X64F64x2PromoteLowF32x4 => true,
        ArchOpcode::X64Movb => true,
        ArchOpcode::X64Movdqu => true,
        ArchOpcode::X64Movl => true,
        ArchOpcode::X64Movq => true,
        ArchOpcode::X64Movsd => true,
        ArchOpcode::X64Movss => true,
        ArchOpcode::X64Movsh => true,
        ArchOpcode::X64Movsxbl => true,
        ArchOpcode::X64Movsxbq => true,
        ArchOpcode::X64Movsxlq => true,
        ArchOpcode::X64Movsxwl => true,
        ArchOpcode::X64Movsxwq => true,
        ArchOpcode::X64Movw => true,
        ArchOpcode::X64Movzxbl => true,
        ArchOpcode::X64Movzxbq => true,
        ArchOpcode::X64Movzxwl => true,
        ArchOpcode::X64Movzxwq => true,
        ArchOpcode::X64Pextrb => true,
        ArchOpcode::X64Pextrw => true,
        ArchOpcode::X64Pinsrb => true,
        ArchOpcode::X64Pinsrd => true,
        ArchOpcode::X64Pinsrq => true,
        ArchOpcode::X64Pinsrw => true,
        ArchOpcode::X64S128Load16Splat => true,
        ArchOpcode::X64S128Load16x4S => true,
        ArchOpcode::X64S128Load16x4U => true,
        ArchOpcode::X64S128Load32Splat => true,
        ArchOpcode::X64S128Load32x2S => true,
        ArchOpcode::X64S128Load32x2U => true,
        ArchOpcode::X64S128Load64Splat => true,
        ArchOpcode::X64S128Load8Splat => true,
        ArchOpcode::X64S128Load8x8S => true,
        ArchOpcode::X64S128Load8x8U => true,
        ArchOpcode::X64S128Store32Lane => true,
        ArchOpcode::X64S128Store64Lane => true,
        ArchOpcode::X64Word64AtomicStoreWord64 => true,
        ArchOpcode::X64Word64AtomicAddUint64 => true,
        ArchOpcode::X64Word64AtomicSubUint64 => true,
        ArchOpcode::X64Word64AtomicAndUint64 => true,
        ArchOpcode::X64Word64AtomicOrUint64 => true,
        ArchOpcode::X64Word64AtomicXorUint64 => true,
        ArchOpcode::X64Word64AtomicExchangeUint64 => true,
        ArchOpcode::X64Word64AtomicCompareExchangeUint64 => true,
        ArchOpcode::X64Movdqu256 => true,
        ArchOpcode::X64MovqDecompressTaggedSigned => true,
        ArchOpcode::X64MovqDecompressTagged => true,
        ArchOpcode::X64MovqCompressTagged => true,
        ArchOpcode::X64MovqDecompressProtected => true,
        ArchOpcode::X64S256Load8Splat => true,
        ArchOpcode::X64S256Load16Splat => true,
        ArchOpcode::X64S256Load32Splat => true,
        ArchOpcode::X64S256Load64Splat => true,
        ArchOpcode::X64S256Load8x16S => true,
        ArchOpcode::X64S256Load8x16U => true,
        ArchOpcode::X64S256Load8x8U => true,
        ArchOpcode::X64S256Load16x8S => true,
        ArchOpcode::X64S256Load16x8U => true,
        ArchOpcode::X64S256Load32x4S => true,
        ArchOpcode::X64S256Load32x4U => true,
        ArchOpcode::SSEFloat32Add => true,
        ArchOpcode::SSEFloat32Sub => true,
        ArchOpcode::SSEFloat32Mul => true,
        ArchOpcode::SSEFloat32Div => true,
        ArchOpcode::SSEFloat64Add => true,
        ArchOpcode::SSEFloat64Sub => true,
        ArchOpcode::SSEFloat64Mul => true,
        ArchOpcode::SSEFloat64Div => true,
        ArchOpcode::AVXFloat32Add => true,
        ArchOpcode::AVXFloat32Sub => true,
        ArchOpcode::AVXFloat32Mul => true,
        ArchOpcode::AVXFloat32Div => true,
        ArchOpcode::AVXFloat64Add => true,
        ArchOpcode::AVXFloat64Sub => true,
        ArchOpcode::AVXFloat64Mul => true,
        ArchOpcode::AVXFloat64Div => true,
        _ => false,
    }
}
