// Copyright 2014 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/backend/instruction-codes.h

use crate::src::base::logging::V8_Fatal;
use crate::src::compiler::write_barrier_kind::{
    WriteBarrierKind, kEphemeronKeyWriteBarrier, kFullWriteBarrier, kMapWriteBarrier, kPointerWriteBarrier,
    kTrustedPointerWriteBarrier,
};

// Modes for ArchStoreWithWriteBarrier below.
pub type RecordWriteMode = i32;
pub mod record_write_mode {
    pub const kValueIsMap: i32 = 0;
    pub const kValueIsPointer: i32 = 1;
    pub const kValueIsTrustedPointer: i32 = 2;
    pub const kValueIsEphemeronKey: i32 = 3;
    pub const kValueIsAny: i32 = 4;
}

#[inline]
pub unsafe fn WriteBarrierKindToRecordWriteMode(write_barrier_kind: WriteBarrierKind) -> RecordWriteMode {
    match write_barrier_kind {
        kMapWriteBarrier => return record_write_mode::kValueIsMap,
        kPointerWriteBarrier => return record_write_mode::kValueIsPointer,
        kTrustedPointerWriteBarrier => return record_write_mode::kValueIsTrustedPointer,
        kEphemeronKeyWriteBarrier => return record_write_mode::kValueIsEphemeronKey,
        kFullWriteBarrier => return record_write_mode::kValueIsAny,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub type ArchOpcode = u32;
pub const kArchTailCallCodeObject: ArchOpcode = 0;
pub const kArchTailCallAddress: ArchOpcode = 1;
pub const kArchTailCallWasm: ArchOpcode = 2;
pub const kArchTailCallWasmIndirect: ArchOpcode = 3;
pub const kArchCallCodeObject: ArchOpcode = 4;
pub const kArchCallJSFunction: ArchOpcode = 5;
pub const kArchCallWasmFunction: ArchOpcode = 6;
pub const kArchCallWasmFunctionIndirect: ArchOpcode = 7;
pub const kArchCallCFunction: ArchOpcode = 8;
pub const kArchCallBuiltinPointer: ArchOpcode = 9;
pub const kArchPrepareCallCFunction: ArchOpcode = 10;
pub const kArchSaveCallerRegisters: ArchOpcode = 11;
pub const kArchRestoreCallerRegisters: ArchOpcode = 12;
pub const kArchPrepareTailCall: ArchOpcode = 13;
pub const kArchJmp: ArchOpcode = 14;
pub const kArchBinarySearchSwitch: ArchOpcode = 15;
pub const kArchTableSwitch: ArchOpcode = 16;
pub const kArchNop: ArchOpcode = 17;
pub const kArchPause: ArchOpcode = 18;
pub const kArchAbortCSADcheck: ArchOpcode = 19;
pub const kArchDebugBreak: ArchOpcode = 20;
pub const kArchComment: ArchOpcode = 21;
pub const kArchDeoptimize: ArchOpcode = 22;
pub const kArchTrap: ArchOpcode = 23;
pub const kArchRet: ArchOpcode = 24;
pub const kArchFramePointer: ArchOpcode = 25;
pub const kArchRootPointer: ArchOpcode = 26;
pub const kArchStackPointer: ArchOpcode = 27;
pub const kArchSetStackPointer: ArchOpcode = 28;
pub const kArchParentFramePointer: ArchOpcode = 29;
pub const kArchTruncateDoubleToI: ArchOpcode = 30;
pub const kArchStackSlot: ArchOpcode = 31;
pub const kArchStackPointerGreaterThan: ArchOpcode = 32;
pub const kArchStackCheckOffset: ArchOpcode = 33;
pub const kIeee754Float64Acos: ArchOpcode = 34;
pub const kIeee754Float64Acosh: ArchOpcode = 35;
pub const kIeee754Float64Asin: ArchOpcode = 36;
pub const kIeee754Float64Asinh: ArchOpcode = 37;
pub const kIeee754Float64Atan: ArchOpcode = 38;
pub const kIeee754Float64Atanh: ArchOpcode = 39;
pub const kIeee754Float64Atan2: ArchOpcode = 40;
pub const kIeee754Float64Cbrt: ArchOpcode = 41;
pub const kIeee754Float64Cos: ArchOpcode = 42;
pub const kIeee754Float64Cosh: ArchOpcode = 43;
pub const kIeee754Float64Exp: ArchOpcode = 44;
pub const kIeee754Float64Expm1: ArchOpcode = 45;
pub const kIeee754Float64Log: ArchOpcode = 46;
pub const kIeee754Float64Log1p: ArchOpcode = 47;
pub const kIeee754Float64Log10: ArchOpcode = 48;
pub const kIeee754Float64Log2: ArchOpcode = 49;
pub const kIeee754Float64Pow: ArchOpcode = 50;
pub const kIeee754Float64Sin: ArchOpcode = 51;
pub const kIeee754Float64Sinh: ArchOpcode = 52;
pub const kIeee754Float64Tan: ArchOpcode = 53;
pub const kIeee754Float64Tanh: ArchOpcode = 54;
pub const kAtomicExchangeInt8: ArchOpcode = 55;
pub const kAtomicExchangeUint8: ArchOpcode = 56;
pub const kAtomicExchangeInt16: ArchOpcode = 57;
pub const kAtomicExchangeUint16: ArchOpcode = 58;
pub const kAtomicExchangeWord32: ArchOpcode = 59;
pub const kAtomicExchangeWithWriteBarrier: ArchOpcode = 60;
pub const kAtomicCompareExchangeInt8: ArchOpcode = 61;
pub const kAtomicCompareExchangeUint8: ArchOpcode = 62;
pub const kAtomicCompareExchangeInt16: ArchOpcode = 63;
pub const kAtomicCompareExchangeUint16: ArchOpcode = 64;
pub const kAtomicCompareExchangeWord32: ArchOpcode = 65;
pub const kAtomicCompareExchangeWithWriteBarrier: ArchOpcode = 66;
pub const kAtomicAddInt8: ArchOpcode = 67;
pub const kAtomicAddUint8: ArchOpcode = 68;
pub const kAtomicAddInt16: ArchOpcode = 69;
pub const kAtomicAddUint16: ArchOpcode = 70;
pub const kAtomicAddWord32: ArchOpcode = 71;
pub const kAtomicSubInt8: ArchOpcode = 72;
pub const kAtomicSubUint8: ArchOpcode = 73;
pub const kAtomicSubInt16: ArchOpcode = 74;
pub const kAtomicSubUint16: ArchOpcode = 75;
pub const kAtomicSubWord32: ArchOpcode = 76;
pub const kAtomicAndInt8: ArchOpcode = 77;
pub const kAtomicAndUint8: ArchOpcode = 78;
pub const kAtomicAndInt16: ArchOpcode = 79;
pub const kAtomicAndUint16: ArchOpcode = 80;
pub const kAtomicAndWord32: ArchOpcode = 81;
pub const kAtomicOrInt8: ArchOpcode = 82;
pub const kAtomicOrUint8: ArchOpcode = 83;
pub const kAtomicOrInt16: ArchOpcode = 84;
pub const kAtomicOrUint16: ArchOpcode = 85;
pub const kAtomicOrWord32: ArchOpcode = 86;
pub const kAtomicXorInt8: ArchOpcode = 87;
pub const kAtomicXorUint8: ArchOpcode = 88;
pub const kAtomicXorInt16: ArchOpcode = 89;
pub const kAtomicXorUint16: ArchOpcode = 90;
pub const kAtomicXorWord32: ArchOpcode = 91;
pub const kArchStoreWithWriteBarrier: ArchOpcode = 92;
pub const kArchAtomicStoreWithWriteBarrier: ArchOpcode = 93;
pub const kArchStoreTrustedWithWriteBarrier: ArchOpcode = 94;
pub const kArchStoreSkippedWriteBarrier: ArchOpcode = 95;
pub const kArchAtomicStoreSkippedWriteBarrier: ArchOpcode = 96;
pub const kArchStoreTrustedSkippedWriteBarrier: ArchOpcode = 97;
pub const kAtomicLoadInt8: ArchOpcode = 98;
pub const kAtomicLoadUint8: ArchOpcode = 99;
pub const kAtomicLoadInt16: ArchOpcode = 100;
pub const kAtomicLoadUint16: ArchOpcode = 101;
pub const kAtomicLoadWord32: ArchOpcode = 102;
pub const kAtomicStoreWord8: ArchOpcode = 103;
pub const kAtomicStoreWord16: ArchOpcode = 104;
pub const kAtomicStoreWord32: ArchOpcode = 105;
pub const kArchLoadTrustedPointer: ArchOpcode = 106;
pub const kX64F64x2PromoteLowF32x4: ArchOpcode = 107;
pub const kX64Movb: ArchOpcode = 108;
pub const kX64Movdqu: ArchOpcode = 109;
pub const kX64Movl: ArchOpcode = 110;
pub const kX64Movq: ArchOpcode = 111;
pub const kX64Movsd: ArchOpcode = 112;
pub const kX64Movss: ArchOpcode = 113;
pub const kX64Movsh: ArchOpcode = 114;
pub const kX64Movsxbl: ArchOpcode = 115;
pub const kX64Movsxbq: ArchOpcode = 116;
pub const kX64Movsxlq: ArchOpcode = 117;
pub const kX64Movsxwl: ArchOpcode = 118;
pub const kX64Movsxwq: ArchOpcode = 119;
pub const kX64Movw: ArchOpcode = 120;
pub const kX64Movzxbl: ArchOpcode = 121;
pub const kX64Movzxbq: ArchOpcode = 122;
pub const kX64Movzxwl: ArchOpcode = 123;
pub const kX64Movzxwq: ArchOpcode = 124;
pub const kX64Pextrb: ArchOpcode = 125;
pub const kX64Pextrw: ArchOpcode = 126;
pub const kX64Pinsrb: ArchOpcode = 127;
pub const kX64Pinsrd: ArchOpcode = 128;
pub const kX64Pinsrq: ArchOpcode = 129;
pub const kX64Pinsrw: ArchOpcode = 130;
pub const kX64S128Load16Splat: ArchOpcode = 131;
pub const kX64S128Load16x4S: ArchOpcode = 132;
pub const kX64S128Load16x4U: ArchOpcode = 133;
pub const kX64S128Load32Splat: ArchOpcode = 134;
pub const kX64S128Load32x2S: ArchOpcode = 135;
pub const kX64S128Load32x2U: ArchOpcode = 136;
pub const kX64S128Load64Splat: ArchOpcode = 137;
pub const kX64S128Load8Splat: ArchOpcode = 138;
pub const kX64S128Load8x8S: ArchOpcode = 139;
pub const kX64S128Load8x8U: ArchOpcode = 140;
pub const kX64S128Store32Lane: ArchOpcode = 141;
pub const kX64S128Store64Lane: ArchOpcode = 142;
pub const kX64Word64AtomicStoreWord64: ArchOpcode = 143;
pub const kX64Word64AtomicAddUint64: ArchOpcode = 144;
pub const kX64Word64AtomicSubUint64: ArchOpcode = 145;
pub const kX64Word64AtomicAndUint64: ArchOpcode = 146;
pub const kX64Word64AtomicOrUint64: ArchOpcode = 147;
pub const kX64Word64AtomicXorUint64: ArchOpcode = 148;
pub const kX64Word64AtomicExchangeUint64: ArchOpcode = 149;
pub const kX64Word64AtomicCompareExchangeUint64: ArchOpcode = 150;
pub const kX64Movdqu256: ArchOpcode = 151;
pub const kX64MovqDecompressTaggedSigned: ArchOpcode = 152;
pub const kX64MovqDecompressTagged: ArchOpcode = 153;
pub const kX64MovqCompressTagged: ArchOpcode = 154;
pub const kX64MovqDecompressProtected: ArchOpcode = 155;
pub const kX64S256Load8Splat: ArchOpcode = 156;
pub const kX64S256Load16Splat: ArchOpcode = 157;
pub const kX64S256Load32Splat: ArchOpcode = 158;
pub const kX64S256Load64Splat: ArchOpcode = 159;
pub const kX64S256Load8x16S: ArchOpcode = 160;
pub const kX64S256Load8x16U: ArchOpcode = 161;
pub const kX64S256Load8x8U: ArchOpcode = 162;
pub const kX64S256Load16x8S: ArchOpcode = 163;
pub const kX64S256Load16x8U: ArchOpcode = 164;
pub const kX64S256Load32x4S: ArchOpcode = 165;
pub const kX64S256Load32x4U: ArchOpcode = 166;
pub const kSSEFloat32Add: ArchOpcode = 167;
pub const kSSEFloat32Sub: ArchOpcode = 168;
pub const kSSEFloat32Mul: ArchOpcode = 169;
pub const kSSEFloat32Div: ArchOpcode = 170;
pub const kSSEFloat64Add: ArchOpcode = 171;
pub const kSSEFloat64Sub: ArchOpcode = 172;
pub const kSSEFloat64Mul: ArchOpcode = 173;
pub const kSSEFloat64Div: ArchOpcode = 174;
pub const kAVXFloat32Add: ArchOpcode = 175;
pub const kAVXFloat32Sub: ArchOpcode = 176;
pub const kAVXFloat32Mul: ArchOpcode = 177;
pub const kAVXFloat32Div: ArchOpcode = 178;
pub const kAVXFloat64Add: ArchOpcode = 179;
pub const kAVXFloat64Sub: ArchOpcode = 180;
pub const kAVXFloat64Mul: ArchOpcode = 181;
pub const kAVXFloat64Div: ArchOpcode = 182;
pub const kX64Add: ArchOpcode = 183;
pub const kX64Add64_3: ArchOpcode = 184;
pub const kX64Add128: ArchOpcode = 185;
pub const kX64Add32: ArchOpcode = 186;
pub const kX64Sub128: ArchOpcode = 187;
pub const kX64And: ArchOpcode = 188;
pub const kX64And32: ArchOpcode = 189;
pub const kX64Cmp: ArchOpcode = 190;
pub const kX64Cmp32: ArchOpcode = 191;
pub const kX64Cmp16: ArchOpcode = 192;
pub const kX64Cmp8: ArchOpcode = 193;
pub const kX64Test: ArchOpcode = 194;
pub const kX64Test32: ArchOpcode = 195;
pub const kX64Test16: ArchOpcode = 196;
pub const kX64Test8: ArchOpcode = 197;
pub const kX64Or: ArchOpcode = 198;
pub const kX64Or32: ArchOpcode = 199;
pub const kX64Xor: ArchOpcode = 200;
pub const kX64Xor32: ArchOpcode = 201;
pub const kX64Sub: ArchOpcode = 202;
pub const kX64Sub32: ArchOpcode = 203;
pub const kX64Imul: ArchOpcode = 204;
pub const kX64ImulWide: ArchOpcode = 205;
pub const kX64UmulWide: ArchOpcode = 206;
pub const kX64Imul32: ArchOpcode = 207;
pub const kX64ImulHigh32: ArchOpcode = 208;
pub const kX64UmulHigh32: ArchOpcode = 209;
pub const kX64Idiv: ArchOpcode = 210;
pub const kX64Idiv32: ArchOpcode = 211;
pub const kX64Udiv: ArchOpcode = 212;
pub const kX64Udiv32: ArchOpcode = 213;
pub const kX64Not: ArchOpcode = 214;
pub const kX64Not32: ArchOpcode = 215;
pub const kX64Neg: ArchOpcode = 216;
pub const kX64Neg32: ArchOpcode = 217;
pub const kX64Shl: ArchOpcode = 218;
pub const kX64Shl32: ArchOpcode = 219;
pub const kX64Shr: ArchOpcode = 220;
pub const kX64Shr32: ArchOpcode = 221;
pub const kX64Sar: ArchOpcode = 222;
pub const kX64Sar32: ArchOpcode = 223;
pub const kX64Rol: ArchOpcode = 224;
pub const kX64Rol32: ArchOpcode = 225;
pub const kX64Ror: ArchOpcode = 226;
pub const kX64Ror32: ArchOpcode = 227;
pub const kX64Lzcnt: ArchOpcode = 228;
pub const kX64Lzcnt32: ArchOpcode = 229;
pub const kX64Tzcnt: ArchOpcode = 230;
pub const kX64Tzcnt32: ArchOpcode = 231;
pub const kX64Popcnt: ArchOpcode = 232;
pub const kX64Popcnt32: ArchOpcode = 233;
pub const kX64Bswap: ArchOpcode = 234;
pub const kX64Bswap32: ArchOpcode = 235;
pub const kX64MFence: ArchOpcode = 236;
pub const kX64LFence: ArchOpcode = 237;
pub const kSSEFloat32Cmp: ArchOpcode = 238;
pub const kSSEFloat32Sqrt: ArchOpcode = 239;
pub const kSSEFloat32ToFloat64: ArchOpcode = 240;
pub const kSSEFloat32ToInt32: ArchOpcode = 241;
pub const kSSEFloat32ToUint32: ArchOpcode = 242;
pub const kSSEFloat32Round: ArchOpcode = 243;
pub const kSSEFloat64Cmp: ArchOpcode = 244;
pub const kSSEFloat64Mod: ArchOpcode = 245;
pub const kSSEFloat64Sqrt: ArchOpcode = 246;
pub const kSSEFloat64Round: ArchOpcode = 247;
pub const kSSEFloat32Max: ArchOpcode = 248;
pub const kSSEFloat64Max: ArchOpcode = 249;
pub const kSSEFloat32Min: ArchOpcode = 250;
pub const kSSEFloat64Min: ArchOpcode = 251;
pub const kSSEFloat64ToFloat32: ArchOpcode = 252;
pub const kSSEFloat64ToFloat16RawBits: ArchOpcode = 253;
pub const kSSEFloat16RawBitsToFloat64: ArchOpcode = 254;
pub const kSSEFloat64ToInt32: ArchOpcode = 255;
pub const kSSEFloat64ToUint32: ArchOpcode = 256;
pub const kSSEFloat32ToInt64: ArchOpcode = 257;
pub const kSSEFloat64ToInt64: ArchOpcode = 258;
pub const kSSEFloat32ToUint64: ArchOpcode = 259;
pub const kSSEFloat64ToUint64: ArchOpcode = 260;
pub const kSSEInt32ToFloat64: ArchOpcode = 261;
pub const kSSEInt32ToFloat32: ArchOpcode = 262;
pub const kSSEInt64ToFloat32: ArchOpcode = 263;
pub const kSSEInt64ToFloat64: ArchOpcode = 264;
pub const kSSEUint64ToFloat32: ArchOpcode = 265;
pub const kSSEUint64ToFloat64: ArchOpcode = 266;
pub const kSSEUint32ToFloat64: ArchOpcode = 267;
pub const kSSEUint32ToFloat32: ArchOpcode = 268;
pub const kSSEFloat64ExtractLowWord32: ArchOpcode = 269;
pub const kSSEFloat64ExtractHighWord32: ArchOpcode = 270;
pub const kSSEFloat64InsertLowWord32: ArchOpcode = 271;
pub const kSSEFloat64InsertHighWord32: ArchOpcode = 272;
pub const kSSEFloat64LoadLowWord32: ArchOpcode = 273;
pub const kSSEFloat64SilenceNaN: ArchOpcode = 274;
pub const kAVXFloat32Cmp: ArchOpcode = 275;
pub const kAVXFloat64Cmp: ArchOpcode = 276;
pub const kX64Float64Abs: ArchOpcode = 277;
pub const kX64Float64Neg: ArchOpcode = 278;
pub const kX64Float32Abs: ArchOpcode = 279;
pub const kX64Float32Neg: ArchOpcode = 280;
pub const kX64MovqStoreTrustedPointer: ArchOpcode = 281;
pub const kX64MovqEncodeSandboxedPointer: ArchOpcode = 282;
pub const kX64MovqDecodeSandboxedPointer: ArchOpcode = 283;
pub const kX64BitcastFI: ArchOpcode = 284;
pub const kX64BitcastDL: ArchOpcode = 285;
pub const kX64BitcastIF: ArchOpcode = 286;
pub const kX64BitcastLD: ArchOpcode = 287;
pub const kX64Lea32: ArchOpcode = 288;
pub const kX64Lea: ArchOpcode = 289;
pub const kX64Dec32: ArchOpcode = 290;
pub const kX64Inc32: ArchOpcode = 291;
pub const kX64Push: ArchOpcode = 292;
pub const kX64Poke: ArchOpcode = 293;
pub const kX64Peek: ArchOpcode = 294;
pub const kX64Cvttps2dq: ArchOpcode = 295;
pub const kX64Cvttpd2dq: ArchOpcode = 296;
pub const kX64I32x4TruncF64x2UZero: ArchOpcode = 297;
pub const kX64I32x4TruncF32x4U: ArchOpcode = 298;
pub const kX64I32x8TruncF32x8U: ArchOpcode = 299;
pub const kX64FSplat: ArchOpcode = 300;
pub const kX64FExtractLane: ArchOpcode = 301;
pub const kX64FReplaceLane: ArchOpcode = 302;
pub const kX64FAbs: ArchOpcode = 303;
pub const kX64FNeg: ArchOpcode = 304;
pub const kX64FSqrt: ArchOpcode = 305;
pub const kX64FAdd: ArchOpcode = 306;
pub const kX64FSub: ArchOpcode = 307;
pub const kX64FMul: ArchOpcode = 308;
pub const kX64FDiv: ArchOpcode = 309;
pub const kX64FMin: ArchOpcode = 310;
pub const kX64FMax: ArchOpcode = 311;
pub const kX64FEq: ArchOpcode = 312;
pub const kX64FNe: ArchOpcode = 313;
pub const kX64FLt: ArchOpcode = 314;
pub const kX64FLe: ArchOpcode = 315;
pub const kX64F64x2Qfma: ArchOpcode = 316;
pub const kX64F64x2Qfms: ArchOpcode = 317;
pub const kX64Minpd: ArchOpcode = 318;
pub const kX64Maxpd: ArchOpcode = 319;
pub const kX64F64x2Round: ArchOpcode = 320;
pub const kX64F64x2ConvertLowI32x4S: ArchOpcode = 321;
pub const kX64F64x2ConvertLowI32x4U: ArchOpcode = 322;
pub const kX64F32x4SConvertI32x4: ArchOpcode = 323;
pub const kX64F32x8SConvertI32x8: ArchOpcode = 324;
pub const kX64F32x4UConvertI32x4: ArchOpcode = 325;
pub const kX64F32x8UConvertI32x8: ArchOpcode = 326;
pub const kX64F32x4Qfma: ArchOpcode = 327;
pub const kX64F32x4Qfms: ArchOpcode = 328;
pub const kX64Minps: ArchOpcode = 329;
pub const kX64Maxps: ArchOpcode = 330;
pub const kX64F32x4Round: ArchOpcode = 331;
pub const kX64F32x4DemoteF64x2Zero: ArchOpcode = 332;
pub const kX64F16x8Round: ArchOpcode = 333;
pub const kX64I16x8SConvertF16x8: ArchOpcode = 334;
pub const kX64I16x8UConvertF16x8: ArchOpcode = 335;
pub const kX64F16x8SConvertI16x8: ArchOpcode = 336;
pub const kX64F16x8UConvertI16x8: ArchOpcode = 337;
pub const kX64F16x8DemoteF32x4Zero: ArchOpcode = 338;
pub const kX64F16x8DemoteF64x2Zero: ArchOpcode = 339;
pub const kX64F32x4PromoteLowF16x8: ArchOpcode = 340;
pub const kX64F16x8Qfma: ArchOpcode = 341;
pub const kX64F16x8Qfms: ArchOpcode = 342;
pub const kX64Minph: ArchOpcode = 343;
pub const kX64Maxph: ArchOpcode = 344;
pub const kX64ISplat: ArchOpcode = 345;
pub const kX64IExtractLane: ArchOpcode = 346;
pub const kX64IAbs: ArchOpcode = 347;
pub const kX64INeg: ArchOpcode = 348;
pub const kX64IBitMask: ArchOpcode = 349;
pub const kX64IShl: ArchOpcode = 350;
pub const kX64IShrS: ArchOpcode = 351;
pub const kX64IAdd: ArchOpcode = 352;
pub const kX64ISub: ArchOpcode = 353;
pub const kX64IMul: ArchOpcode = 354;
pub const kX64IEq: ArchOpcode = 355;
pub const kX64IGtS: ArchOpcode = 356;
pub const kX64IGeS: ArchOpcode = 357;
pub const kX64INe: ArchOpcode = 358;
pub const kX64IShrU: ArchOpcode = 359;
pub const kX64I64x2ExtMulLowI32x4S: ArchOpcode = 360;
pub const kX64I64x2ExtMulHighI32x4S: ArchOpcode = 361;
pub const kX64I64x2ExtMulLowI32x4U: ArchOpcode = 362;
pub const kX64I64x2ExtMulHighI32x4U: ArchOpcode = 363;
pub const kX64I64x2SConvertI32x4Low: ArchOpcode = 364;
pub const kX64I64x2SConvertI32x4High: ArchOpcode = 365;
pub const kX64I64x4SConvertI32x4: ArchOpcode = 366;
pub const kX64I64x2UConvertI32x4Low: ArchOpcode = 367;
pub const kX64I64x2UConvertI32x4High: ArchOpcode = 368;
pub const kX64I64x4UConvertI32x4: ArchOpcode = 369;
pub const kX64I32x4SConvertF32x4: ArchOpcode = 370;
pub const kX64I32x8SConvertF32x8: ArchOpcode = 371;
pub const kX64I32x4SConvertI16x8Low: ArchOpcode = 372;
pub const kX64I32x4SConvertI16x8High: ArchOpcode = 373;
pub const kX64I32x8SConvertI16x8: ArchOpcode = 374;
pub const kX64IMinS: ArchOpcode = 375;
pub const kX64IMaxS: ArchOpcode = 376;
pub const kX64I32x4UConvertF32x4: ArchOpcode = 377;
pub const kX64I32x8UConvertF32x8: ArchOpcode = 378;
pub const kX64I32x4UConvertI16x8Low: ArchOpcode = 379;
pub const kX64I32x4UConvertI16x8High: ArchOpcode = 380;
pub const kX64I32x8UConvertI16x8: ArchOpcode = 381;
pub const kX64IMinU: ArchOpcode = 382;
pub const kX64IMaxU: ArchOpcode = 383;
pub const kX64IGtU: ArchOpcode = 384;
pub const kX64IGeU: ArchOpcode = 385;
pub const kX64I32x4DotI16x8S: ArchOpcode = 386;
pub const kX64I32x8DotI16x16S: ArchOpcode = 387;
pub const kX64I32x4DotI8x16I7x16AddS: ArchOpcode = 388;
pub const kX64I32x4ExtMulLowI16x8S: ArchOpcode = 389;
pub const kX64I32x4ExtMulHighI16x8S: ArchOpcode = 390;
pub const kX64I32x4ExtMulLowI16x8U: ArchOpcode = 391;
pub const kX64I32x4ExtMulHighI16x8U: ArchOpcode = 392;
pub const kX64I32x4ExtAddPairwiseI16x8S: ArchOpcode = 393;
pub const kX64I32x8ExtAddPairwiseI16x16S: ArchOpcode = 394;
pub const kX64I32x4ExtAddPairwiseI16x8U: ArchOpcode = 395;
pub const kX64I32x8ExtAddPairwiseI16x16U: ArchOpcode = 396;
pub const kX64I32x4TruncSatF64x2SZero: ArchOpcode = 397;
pub const kX64I32x4TruncSatF64x2UZero: ArchOpcode = 398;
pub const kX64I32X4ShiftZeroExtendI8x16: ArchOpcode = 399;
pub const kX64IExtractLaneS: ArchOpcode = 400;
pub const kX64I16x8SConvertI8x16Low: ArchOpcode = 401;
pub const kX64I16x8SConvertI8x16High: ArchOpcode = 402;
pub const kX64I16x16SConvertI8x16: ArchOpcode = 403;
pub const kX64I16x8SConvertI32x4: ArchOpcode = 404;
pub const kX64I16x16SConvertI32x8: ArchOpcode = 405;
pub const kX64IAddSatS: ArchOpcode = 406;
pub const kX64ISubSatS: ArchOpcode = 407;
pub const kX64I16x8UConvertI8x16Low: ArchOpcode = 408;
pub const kX64I16x8UConvertI8x16High: ArchOpcode = 409;
pub const kX64I16x16UConvertI8x16: ArchOpcode = 410;
pub const kX64I16x8UConvertI32x4: ArchOpcode = 411;
pub const kX64I16x16UConvertI32x8: ArchOpcode = 412;
pub const kX64IAddSatU: ArchOpcode = 413;
pub const kX64ISubSatU: ArchOpcode = 414;
pub const kX64IRoundingAverageU: ArchOpcode = 415;
pub const kX64I16x8ExtMulLowI8x16S: ArchOpcode = 416;
pub const kX64I16x8ExtMulHighI8x16S: ArchOpcode = 417;
pub const kX64I16x8ExtMulLowI8x16U: ArchOpcode = 418;
pub const kX64I16x8ExtMulHighI8x16U: ArchOpcode = 419;
pub const kX64I16x8ExtAddPairwiseI8x16S: ArchOpcode = 420;
pub const kX64I16x16ExtAddPairwiseI8x32S: ArchOpcode = 421;
pub const kX64I16x8ExtAddPairwiseI8x16U: ArchOpcode = 422;
pub const kX64I16x16ExtAddPairwiseI8x32U: ArchOpcode = 423;
pub const kX64I16x8Q15MulRSatS: ArchOpcode = 424;
pub const kX64I16x8RelaxedQ15MulRS: ArchOpcode = 425;
pub const kX64I16x8DotI8x16I7x16S: ArchOpcode = 426;
pub const kX64I8x16SConvertI16x8: ArchOpcode = 427;
pub const kX64I8x32SConvertI16x16: ArchOpcode = 428;
pub const kX64I8x16UConvertI16x8: ArchOpcode = 429;
pub const kX64I8x32UConvertI16x16: ArchOpcode = 430;
pub const kX64S128Const: ArchOpcode = 431;
pub const kX64S256Const: ArchOpcode = 432;
pub const kX64SZero: ArchOpcode = 433;
pub const kX64SAllOnes: ArchOpcode = 434;
pub const kX64SNot: ArchOpcode = 435;
pub const kX64SAnd: ArchOpcode = 436;
pub const kX64SOr: ArchOpcode = 437;
pub const kX64SXor: ArchOpcode = 438;
pub const kX64SSelect: ArchOpcode = 439;
pub const kX64SAndNot: ArchOpcode = 440;
pub const kX64I8x16Swizzle: ArchOpcode = 441;
pub const kX64I8x16Shuffle: ArchOpcode = 442;
pub const kX64Vpshufd: ArchOpcode = 443;
pub const kX64I8x16Popcnt: ArchOpcode = 444;
pub const kX64Shufps: ArchOpcode = 445;
pub const kX64S32x4Rotate: ArchOpcode = 446;
pub const kX64S32x4Swizzle: ArchOpcode = 447;
pub const kX64S32x4Shuffle: ArchOpcode = 448;
pub const kX64S16x8Blend: ArchOpcode = 449;
pub const kX64S16x8HalfShuffle1: ArchOpcode = 450;
pub const kX64S16x8HalfShuffle2: ArchOpcode = 451;
pub const kX64S8x16Alignr: ArchOpcode = 452;
pub const kX64S16x8Dup: ArchOpcode = 453;
pub const kX64S8x16Dup: ArchOpcode = 454;
pub const kX64S16x8UnzipHigh: ArchOpcode = 455;
pub const kX64S16x8UnzipLow: ArchOpcode = 456;
pub const kX64S8x16UnzipHigh: ArchOpcode = 457;
pub const kX64S8x16UnzipLow: ArchOpcode = 458;
pub const kX64S64x2UnpackHigh: ArchOpcode = 459;
pub const kX64S32x4UnpackHigh: ArchOpcode = 460;
pub const kX64S16x8UnpackHigh: ArchOpcode = 461;
pub const kX64S8x16UnpackHigh: ArchOpcode = 462;
pub const kX64S32x8UnpackHigh: ArchOpcode = 463;
pub const kX64S64x2UnpackLow: ArchOpcode = 464;
pub const kX64S32x4UnpackLow: ArchOpcode = 465;
pub const kX64S16x8UnpackLow: ArchOpcode = 466;
pub const kX64S8x16UnpackLow: ArchOpcode = 467;
pub const kX64S32x8UnpackLow: ArchOpcode = 468;
pub const kX64S8x16TransposeLow: ArchOpcode = 469;
pub const kX64S8x16TransposeHigh: ArchOpcode = 470;
pub const kX64S8x8Reverse: ArchOpcode = 471;
pub const kX64S8x4Reverse: ArchOpcode = 472;
pub const kX64S8x2Reverse: ArchOpcode = 473;
pub const kX64V128AnyTrue: ArchOpcode = 474;
pub const kX64IAllTrue: ArchOpcode = 475;
pub const kX64Blendvpd: ArchOpcode = 476;
pub const kX64Blendvps: ArchOpcode = 477;
pub const kX64Pblendvb: ArchOpcode = 478;
pub const kX64I64x4ExtMulI32x4S: ArchOpcode = 479;
pub const kX64I64x4ExtMulI32x4U: ArchOpcode = 480;
pub const kX64I32x8ExtMulI16x8S: ArchOpcode = 481;
pub const kX64I32x8ExtMulI16x8U: ArchOpcode = 482;
pub const kX64I16x16ExtMulI8x16S: ArchOpcode = 483;
pub const kX64I16x16ExtMulI8x16U: ArchOpcode = 484;
pub const kX64TraceInstruction: ArchOpcode = 485;
pub const kX64F32x8Pmin: ArchOpcode = 486;
pub const kX64F32x8Pmax: ArchOpcode = 487;
pub const kX64F64x4Pmin: ArchOpcode = 488;
pub const kX64F64x4Pmax: ArchOpcode = 489;
pub const kX64ExtractF128: ArchOpcode = 490;
pub const kX64F32x8Qfma: ArchOpcode = 491;
pub const kX64F32x8Qfms: ArchOpcode = 492;
pub const kX64F64x4Qfma: ArchOpcode = 493;
pub const kX64F64x4Qfms: ArchOpcode = 494;
pub const kX64InsertI128: ArchOpcode = 495;
pub const kX64I32x8DotI8x32I7x32AddS: ArchOpcode = 496;
pub const kX64I16x16DotI8x32I7x32S: ArchOpcode = 497;
pub const kX64F32x8Round: ArchOpcode = 498;
pub const kLastArchOpcode: ArchOpcode = (-1i32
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
    + 1) as u32;

pub type AddressingMode = u8;
pub const kMode_None: AddressingMode = 0;
pub const kMode_MR: AddressingMode = 1;
pub const kMode_MRI: AddressingMode = 2;
pub const kMode_MR1: AddressingMode = 3;
pub const kMode_MR2: AddressingMode = 4;
pub const kMode_MR4: AddressingMode = 5;
pub const kMode_MR8: AddressingMode = 6;
pub const kMode_MR1I: AddressingMode = 7;
pub const kMode_MR2I: AddressingMode = 8;
pub const kMode_MR4I: AddressingMode = 9;
pub const kMode_MR8I: AddressingMode = 10;
pub const kMode_M1: AddressingMode = 11;
pub const kMode_M2: AddressingMode = 12;
pub const kMode_M4: AddressingMode = 13;
pub const kMode_M8: AddressingMode = 14;
pub const kMode_M1I: AddressingMode = 15;
pub const kMode_M2I: AddressingMode = 16;
pub const kMode_M4I: AddressingMode = 17;
pub const kMode_M8I: AddressingMode = 18;
pub const kMode_Root: AddressingMode = 19;
pub const kMode_MCR: AddressingMode = 20;
pub const kMode_MCRI: AddressingMode = 21;
pub const kLastAddressingMode: AddressingMode =
    (-1i32 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1 + 1) as u8;

// The mode of the flags continuation (see below).
pub type FlagsMode = u32;
pub const kFlags_none: FlagsMode = 0;
pub const kFlags_branch: FlagsMode = 1;
pub const kFlags_deoptimize: FlagsMode = 2;
pub const kFlags_set: FlagsMode = 3;
pub const kFlags_trap: FlagsMode = 4;
pub const kFlags_select: FlagsMode = 5;
pub const kFlags_conditional_trap: FlagsMode = 6;
pub const kFlags_conditional_branch: FlagsMode = 7;

// The condition of flags continuation (see below).
pub type FlagsCondition = u8;
pub const kEqual: FlagsCondition = 0;
pub const kNotEqual: FlagsCondition = 1;
pub const kSignedLessThan: FlagsCondition = 2;
pub const kSignedGreaterThanOrEqual: FlagsCondition = 3;
pub const kSignedLessThanOrEqual: FlagsCondition = 4;
pub const kSignedGreaterThan: FlagsCondition = 5;
pub const kUnsignedLessThan: FlagsCondition = 6;
pub const kUnsignedGreaterThanOrEqual: FlagsCondition = 7;
pub const kUnsignedLessThanOrEqual: FlagsCondition = 8;
pub const kUnsignedGreaterThan: FlagsCondition = 9;
pub const kFloatLessThanOrUnordered: FlagsCondition = 10;
pub const kFloatGreaterThanOrEqual: FlagsCondition = 11;
pub const kFloatLessThanOrEqual: FlagsCondition = 12;
pub const kFloatGreaterThanOrUnordered: FlagsCondition = 13;
pub const kFloatLessThan: FlagsCondition = 14;
pub const kFloatGreaterThanOrEqualOrUnordered: FlagsCondition = 15;
pub const kFloatLessThanOrEqualOrUnordered: FlagsCondition = 16;
pub const kFloatGreaterThan: FlagsCondition = 17;
pub const kUnorderedEqual: FlagsCondition = 18;
pub const kUnorderedNotEqual: FlagsCondition = 19;
pub const kOverflow: FlagsCondition = 20;
pub const kNotOverflow: FlagsCondition = 21;
pub const kPositiveOrZero: FlagsCondition = 22;
pub const kNegative: FlagsCondition = 23;
pub const kIsNaN: FlagsCondition = 24;
pub const kIsNotNaN: FlagsCondition = 25;

pub const kStackPointerGreaterThanCondition: FlagsCondition = kUnsignedGreaterThan;

#[inline]
pub unsafe fn NegateFlagsCondition(condition: FlagsCondition) -> FlagsCondition { condition ^ 1 }

pub type MemoryAccessMode = u32;
pub const kMemoryAccessDirect: MemoryAccessMode = 0;
pub const kMemoryAccessTrapping: MemoryAccessMode = 1;

pub type AtomicWidth = i32;
pub mod atomic_width {
    pub const kWord32: i32 = 0;
    pub const kWord64: i32 = 1;
}

pub type LaneSize = u8;
pub mod lane_size {
    pub const kL8: u8 = 0;
    pub const kL16: u8 = 1;
    pub const kL32: u8 = 2;
    pub const kL64: u8 = 3;
}

pub type VectorLength = u8;
pub mod vector_length {
    pub const kV64: u8 = 0;
    pub const kV128: u8 = 1;
    pub const kV256: u8 = 2;
    pub const kV512: u8 = 3;
}

pub const kLazyDeoptOnThrowSentinel: i32 = -1;

// TODO(turbofan): {HasMemoryAccessMode} is currently only used to guard
// decoding (in CodeGenerator and InstructionScheduler). Encoding (in
// InstructionSelector) is not yet guarded. There are in fact instructions for
// which InstructionSelector does set a MemoryAccessMode but CodeGenerator
// doesn't care to consume it (e.g. kArm64LdrDecompressTaggedSigned). This is
// scary. {HasMemoryAccessMode} does not include these instructions, so they can
// be easily found by guarding encoding.
#[inline]
pub unsafe fn HasMemoryAccessMode(opcode: ArchOpcode) -> bool {
    match opcode {
        kAtomicExchangeInt8 => true,
        kAtomicExchangeUint8 => true,
        kAtomicExchangeInt16 => true,
        kAtomicExchangeUint16 => true,
        kAtomicExchangeWord32 => true,
        kAtomicExchangeWithWriteBarrier => true,
        kAtomicCompareExchangeInt8 => true,
        kAtomicCompareExchangeUint8 => true,
        kAtomicCompareExchangeInt16 => true,
        kAtomicCompareExchangeUint16 => true,
        kAtomicCompareExchangeWord32 => true,
        kAtomicCompareExchangeWithWriteBarrier => true,
        kAtomicAddInt8 => true,
        kAtomicAddUint8 => true,
        kAtomicAddInt16 => true,
        kAtomicAddUint16 => true,
        kAtomicAddWord32 => true,
        kAtomicSubInt8 => true,
        kAtomicSubUint8 => true,
        kAtomicSubInt16 => true,
        kAtomicSubUint16 => true,
        kAtomicSubWord32 => true,
        kAtomicAndInt8 => true,
        kAtomicAndUint8 => true,
        kAtomicAndInt16 => true,
        kAtomicAndUint16 => true,
        kAtomicAndWord32 => true,
        kAtomicOrInt8 => true,
        kAtomicOrUint8 => true,
        kAtomicOrInt16 => true,
        kAtomicOrUint16 => true,
        kAtomicOrWord32 => true,
        kAtomicXorInt8 => true,
        kAtomicXorUint8 => true,
        kAtomicXorInt16 => true,
        kAtomicXorUint16 => true,
        kAtomicXorWord32 => true,
        kArchStoreWithWriteBarrier => true,
        kArchAtomicStoreWithWriteBarrier => true,
        kArchStoreTrustedWithWriteBarrier => true,
        kArchStoreSkippedWriteBarrier => true,
        kArchAtomicStoreSkippedWriteBarrier => true,
        kArchStoreTrustedSkippedWriteBarrier => true,
        kAtomicLoadInt8 => true,
        kAtomicLoadUint8 => true,
        kAtomicLoadInt16 => true,
        kAtomicLoadUint16 => true,
        kAtomicLoadWord32 => true,
        kAtomicStoreWord8 => true,
        kAtomicStoreWord16 => true,
        kAtomicStoreWord32 => true,
        kArchLoadTrustedPointer => true,
        kX64F64x2PromoteLowF32x4 => true,
        kX64Movb => true,
        kX64Movdqu => true,
        kX64Movl => true,
        kX64Movq => true,
        kX64Movsd => true,
        kX64Movss => true,
        kX64Movsh => true,
        kX64Movsxbl => true,
        kX64Movsxbq => true,
        kX64Movsxlq => true,
        kX64Movsxwl => true,
        kX64Movsxwq => true,
        kX64Movw => true,
        kX64Movzxbl => true,
        kX64Movzxbq => true,
        kX64Movzxwl => true,
        kX64Movzxwq => true,
        kX64Pextrb => true,
        kX64Pextrw => true,
        kX64Pinsrb => true,
        kX64Pinsrd => true,
        kX64Pinsrq => true,
        kX64Pinsrw => true,
        kX64S128Load16Splat => true,
        kX64S128Load16x4S => true,
        kX64S128Load16x4U => true,
        kX64S128Load32Splat => true,
        kX64S128Load32x2S => true,
        kX64S128Load32x2U => true,
        kX64S128Load64Splat => true,
        kX64S128Load8Splat => true,
        kX64S128Load8x8S => true,
        kX64S128Load8x8U => true,
        kX64S128Store32Lane => true,
        kX64S128Store64Lane => true,
        kX64Word64AtomicStoreWord64 => true,
        kX64Word64AtomicAddUint64 => true,
        kX64Word64AtomicSubUint64 => true,
        kX64Word64AtomicAndUint64 => true,
        kX64Word64AtomicOrUint64 => true,
        kX64Word64AtomicXorUint64 => true,
        kX64Word64AtomicExchangeUint64 => true,
        kX64Word64AtomicCompareExchangeUint64 => true,
        kX64Movdqu256 => true,
        kX64MovqDecompressTaggedSigned => true,
        kX64MovqDecompressTagged => true,
        kX64MovqCompressTagged => true,
        kX64MovqDecompressProtected => true,
        kX64S256Load8Splat => true,
        kX64S256Load16Splat => true,
        kX64S256Load32Splat => true,
        kX64S256Load64Splat => true,
        kX64S256Load8x16S => true,
        kX64S256Load8x16U => true,
        kX64S256Load8x8U => true,
        kX64S256Load16x8S => true,
        kX64S256Load16x8U => true,
        kX64S256Load32x4S => true,
        kX64S256Load32x4U => true,
        kSSEFloat32Add => true,
        kSSEFloat32Sub => true,
        kSSEFloat32Mul => true,
        kSSEFloat32Div => true,
        kSSEFloat64Add => true,
        kSSEFloat64Sub => true,
        kSSEFloat64Mul => true,
        kSSEFloat64Div => true,
        kAVXFloat32Add => true,
        kAVXFloat32Sub => true,
        kAVXFloat32Mul => true,
        kAVXFloat32Div => true,
        kAVXFloat64Add => true,
        kAVXFloat64Sub => true,
        kAVXFloat64Mul => true,
        kAVXFloat64Div => true,
        _ => false,
    }
}
