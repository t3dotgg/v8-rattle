// Copyright 2015 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-opcodes-inl.h, src/wasm/wasm-opcodes.cc, src/wasm/wasm-opcodes.h

use crate::copies::lib::__ostream::basic_ostream::{op_shl_char_traits_i8, op_shl_char_traits_i8_i8_ptr, ostream};
use crate::lib::array::__Cr_array_b7f31;
use crate::src::base::logging::V8_Fatal;
use crate::src::codegen::signature::Signature;
use crate::src::wasm::value_type::{
    CanonicalSig, CanonicalValueType, ValueType, ValueTypeBase, generic_kind, kWasmS128, ref_type_kind,
};

impl WasmOpcodes {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn OpcodeName(opcode: WasmOpcode) -> *const i8 {
        match opcode {
            kExprUnreachable => return c"unreachable".as_ptr(),
            kExprNop => return c"nop".as_ptr(),
            kExprBlock => return c"block".as_ptr(),
            kExprLoop => return c"loop".as_ptr(),
            kExprIf => return c"if".as_ptr(),
            kExprElse => return c"else".as_ptr(),
            kExprTry => return c"try".as_ptr(),
            kExprCatch => return c"catch".as_ptr(),
            kExprThrow => return c"throw".as_ptr(),
            kExprRethrow => return c"rethrow".as_ptr(),
            kExprTryTable => return c"try_table".as_ptr(),
            kExprThrowRef => return c"throw_ref".as_ptr(),
            kExprEnd => return c"end".as_ptr(),
            kExprBr => return c"br".as_ptr(),
            kExprBrIf => return c"br_if".as_ptr(),
            kExprBrTable => return c"br_table".as_ptr(),
            kExprReturn => return c"return".as_ptr(),
            kExprDelegate => return c"delegate".as_ptr(),
            kExprCatchAll => return c"catch_all".as_ptr(),
            kExprBrOnNull => return c"br_on_null".as_ptr(),
            kExprBrOnNonNull => return c"br_on_non_null".as_ptr(),
            kExprNopForTestingUnsupportedInLiftoff => return c"nop_for_testing".as_ptr(),
            kExprCallFunction => return c"call".as_ptr(),
            kExprCallIndirect => return c"call_indirect".as_ptr(),
            kExprReturnCall => return c"return_call".as_ptr(),
            kExprReturnCallIndirect => return c"return_call_indirect".as_ptr(),
            kExprCallRef => return c"call_ref".as_ptr(),
            kExprReturnCallRef => return c"return_call_ref".as_ptr(),
            kExprDrop => return c"drop".as_ptr(),
            kExprSelect => return c"select".as_ptr(),
            kExprSelectWithType => return c"select".as_ptr(),
            kExprLocalGet => return c"local.get".as_ptr(),
            kExprLocalSet => return c"local.set".as_ptr(),
            kExprLocalTee => return c"local.tee".as_ptr(),
            kExprGlobalGet => return c"global.get".as_ptr(),
            kExprGlobalSet => return c"global.set".as_ptr(),
            kExprTableGet => return c"table.get".as_ptr(),
            kExprTableSet => return c"table.set".as_ptr(),
            kExprI32Const => return c"i32.const".as_ptr(),
            kExprI64Const => return c"i64.const".as_ptr(),
            kExprF32Const => return c"f32.const".as_ptr(),
            kExprF64Const => return c"f64.const".as_ptr(),
            kExprRefNull => return c"ref.null".as_ptr(),
            kExprRefIsNull => return c"ref.is_null".as_ptr(),
            kExprRefFunc => return c"ref.func".as_ptr(),
            kExprRefAsNonNull => return c"ref.as_non_null".as_ptr(),
            kExprRefEq => return c"ref.eq".as_ptr(),
            kExprI32Add => return c"i32.add".as_ptr(),
            kExprI32Sub => return c"i32.sub".as_ptr(),
            kExprI32Mul => return c"i32.mul".as_ptr(),
            kExprI64Add => return c"i64.add".as_ptr(),
            kExprI64Sub => return c"i64.sub".as_ptr(),
            kExprI64Mul => return c"i64.mul".as_ptr(),
            kExprI32Eqz => return c"i32.eqz".as_ptr(),
            kExprI32Eq => return c"i32.eq".as_ptr(),
            kExprI32Ne => return c"i32.ne".as_ptr(),
            kExprI32LtS => return c"i32.lt_s".as_ptr(),
            kExprI32LtU => return c"i32.lt_u".as_ptr(),
            kExprI32GtS => return c"i32.gt_s".as_ptr(),
            kExprI32GtU => return c"i32.gt_u".as_ptr(),
            kExprI32LeS => return c"i32.le_s".as_ptr(),
            kExprI32LeU => return c"i32.le_u".as_ptr(),
            kExprI32GeS => return c"i32.ge_s".as_ptr(),
            kExprI32GeU => return c"i32.ge_u".as_ptr(),
            kExprI64Eqz => return c"i64.eqz".as_ptr(),
            kExprI64Eq => return c"i64.eq".as_ptr(),
            kExprI64Ne => return c"i64.ne".as_ptr(),
            kExprI64LtS => return c"i64.lt_s".as_ptr(),
            kExprI64LtU => return c"i64.lt_u".as_ptr(),
            kExprI64GtS => return c"i64.gt_s".as_ptr(),
            kExprI64GtU => return c"i64.gt_u".as_ptr(),
            kExprI64LeS => return c"i64.le_s".as_ptr(),
            kExprI64LeU => return c"i64.le_u".as_ptr(),
            kExprI64GeS => return c"i64.ge_s".as_ptr(),
            kExprI64GeU => return c"i64.ge_u".as_ptr(),
            kExprF32Eq => return c"f32.eq".as_ptr(),
            kExprF32Ne => return c"f32.ne".as_ptr(),
            kExprF32Lt => return c"f32.lt".as_ptr(),
            kExprF32Gt => return c"f32.gt".as_ptr(),
            kExprF32Le => return c"f32.le".as_ptr(),
            kExprF32Ge => return c"f32.ge".as_ptr(),
            kExprF64Eq => return c"f64.eq".as_ptr(),
            kExprF64Ne => return c"f64.ne".as_ptr(),
            kExprF64Lt => return c"f64.lt".as_ptr(),
            kExprF64Gt => return c"f64.gt".as_ptr(),
            kExprF64Le => return c"f64.le".as_ptr(),
            kExprF64Ge => return c"f64.ge".as_ptr(),
            kExprI32Clz => return c"i32.clz".as_ptr(),
            kExprI32Ctz => return c"i32.ctz".as_ptr(),
            kExprI32Popcnt => return c"i32.popcnt".as_ptr(),
            kExprI32DivS => return c"i32.div_s".as_ptr(),
            kExprI32DivU => return c"i32.div_u".as_ptr(),
            kExprI32RemS => return c"i32.rem_s".as_ptr(),
            kExprI32RemU => return c"i32.rem_u".as_ptr(),
            kExprI32And => return c"i32.and".as_ptr(),
            kExprI32Ior => return c"i32.or".as_ptr(),
            kExprI32Xor => return c"i32.xor".as_ptr(),
            kExprI32Shl => return c"i32.shl".as_ptr(),
            kExprI32ShrS => return c"i32.shr_s".as_ptr(),
            kExprI32ShrU => return c"i32.shr_u".as_ptr(),
            kExprI32Rol => return c"i32.rotl".as_ptr(),
            kExprI32Ror => return c"i32.rotr".as_ptr(),
            kExprI64Clz => return c"i64.clz".as_ptr(),
            kExprI64Ctz => return c"i64.ctz".as_ptr(),
            kExprI64Popcnt => return c"i64.popcnt".as_ptr(),
            kExprI64DivS => return c"i64.div_s".as_ptr(),
            kExprI64DivU => return c"i64.div_u".as_ptr(),
            kExprI64RemS => return c"i64.rem_s".as_ptr(),
            kExprI64RemU => return c"i64.rem_u".as_ptr(),
            kExprI64And => return c"i64.and".as_ptr(),
            kExprI64Ior => return c"i64.or".as_ptr(),
            kExprI64Xor => return c"i64.xor".as_ptr(),
            kExprI64Shl => return c"i64.shl".as_ptr(),
            kExprI64ShrS => return c"i64.shr_s".as_ptr(),
            kExprI64ShrU => return c"i64.shr_u".as_ptr(),
            kExprI64Rol => return c"i64.rotl".as_ptr(),
            kExprI64Ror => return c"i64.rotr".as_ptr(),
            kExprF32Abs => return c"f32.abs".as_ptr(),
            kExprF32Neg => return c"f32.neg".as_ptr(),
            kExprF32Ceil => return c"f32.ceil".as_ptr(),
            kExprF32Floor => return c"f32.floor".as_ptr(),
            kExprF32Trunc => return c"f32.trunc".as_ptr(),
            kExprF32NearestInt => return c"f32.nearest".as_ptr(),
            kExprF32Sqrt => return c"f32.sqrt".as_ptr(),
            kExprF32Add => return c"f32.add".as_ptr(),
            kExprF32Sub => return c"f32.sub".as_ptr(),
            kExprF32Mul => return c"f32.mul".as_ptr(),
            kExprF32Div => return c"f32.div".as_ptr(),
            kExprF32Min => return c"f32.min".as_ptr(),
            kExprF32Max => return c"f32.max".as_ptr(),
            kExprF32CopySign => return c"f32.copysign".as_ptr(),
            kExprF64Abs => return c"f64.abs".as_ptr(),
            kExprF64Neg => return c"f64.neg".as_ptr(),
            kExprF64Ceil => return c"f64.ceil".as_ptr(),
            kExprF64Floor => return c"f64.floor".as_ptr(),
            kExprF64Trunc => return c"f64.trunc".as_ptr(),
            kExprF64NearestInt => return c"f64.nearest".as_ptr(),
            kExprF64Sqrt => return c"f64.sqrt".as_ptr(),
            kExprF64Add => return c"f64.add".as_ptr(),
            kExprF64Sub => return c"f64.sub".as_ptr(),
            kExprF64Mul => return c"f64.mul".as_ptr(),
            kExprF64Div => return c"f64.div".as_ptr(),
            kExprF64Min => return c"f64.min".as_ptr(),
            kExprF64Max => return c"f64.max".as_ptr(),
            kExprF64CopySign => return c"f64.copysign".as_ptr(),
            kExprI32ConvertI64 => return c"i32.wrap_i64".as_ptr(),
            kExprI32SConvertF32 => return c"i32.trunc_f32_s".as_ptr(),
            kExprI32UConvertF32 => return c"i32.trunc_f32_u".as_ptr(),
            kExprI32SConvertF64 => return c"i32.trunc_f64_s".as_ptr(),
            kExprI32UConvertF64 => return c"i32.trunc_f64_u".as_ptr(),
            kExprI64SConvertI32 => return c"i64.extend_i32_s".as_ptr(),
            kExprI64UConvertI32 => return c"i64.extend_i32_u".as_ptr(),
            kExprI64SConvertF32 => return c"i64.trunc_f32_s".as_ptr(),
            kExprI64UConvertF32 => return c"i64.trunc_f32_u".as_ptr(),
            kExprI64SConvertF64 => return c"i64.trunc_f64_s".as_ptr(),
            kExprI64UConvertF64 => return c"i64.trunc_f64_u".as_ptr(),
            kExprF32SConvertI32 => return c"f32.convert_i32_s".as_ptr(),
            kExprF32UConvertI32 => return c"f32.convert_i32_u".as_ptr(),
            kExprF32SConvertI64 => return c"f32.convert_i64_s".as_ptr(),
            kExprF32UConvertI64 => return c"f32.convert_i64_u".as_ptr(),
            kExprF32ConvertF64 => return c"f32.demote_f64".as_ptr(),
            kExprF64SConvertI32 => return c"f64.convert_i32_s".as_ptr(),
            kExprF64UConvertI32 => return c"f64.convert_i32_u".as_ptr(),
            kExprF64SConvertI64 => return c"f64.convert_i64_s".as_ptr(),
            kExprF64UConvertI64 => return c"f64.convert_i64_u".as_ptr(),
            kExprF64ConvertF32 => return c"f64.promote_f32".as_ptr(),
            kExprI32ReinterpretF32 => return c"i32.reinterpret_f32".as_ptr(),
            kExprI64ReinterpretF64 => return c"i64.reinterpret_f64".as_ptr(),
            kExprF32ReinterpretI32 => return c"f32.reinterpret_i32".as_ptr(),
            kExprF64ReinterpretI64 => return c"f64.reinterpret_i64".as_ptr(),
            kExprI32StoreMem => return c"i32.store".as_ptr(),
            kExprI64StoreMem => return c"i64.store".as_ptr(),
            kExprF32StoreMem => return c"f32.store".as_ptr(),
            kExprF64StoreMem => return c"f64.store".as_ptr(),
            kExprI32StoreMem8 => return c"i32.store8".as_ptr(),
            kExprI32StoreMem16 => return c"i32.store16".as_ptr(),
            kExprI64StoreMem8 => return c"i64.store8".as_ptr(),
            kExprI64StoreMem16 => return c"i64.store16".as_ptr(),
            kExprI64StoreMem32 => return c"i64.store32".as_ptr(),
            kExprF32StoreMemF16 => return c"f32.store_f16".as_ptr(),
            kExprI32LoadMem => return c"i32.load".as_ptr(),
            kExprI64LoadMem => return c"i64.load".as_ptr(),
            kExprF32LoadMem => return c"f32.load".as_ptr(),
            kExprF64LoadMem => return c"f64.load".as_ptr(),
            kExprI32LoadMem8S => return c"i32.load8_s".as_ptr(),
            kExprI32LoadMem8U => return c"i32.load8_u".as_ptr(),
            kExprI32LoadMem16S => return c"i32.load16_s".as_ptr(),
            kExprI32LoadMem16U => return c"i32.load16_u".as_ptr(),
            kExprI64LoadMem8S => return c"i64.load8_s".as_ptr(),
            kExprI64LoadMem8U => return c"i64.load8_u".as_ptr(),
            kExprI64LoadMem16S => return c"i64.load16_s".as_ptr(),
            kExprI64LoadMem16U => return c"i64.load16_u".as_ptr(),
            kExprI64LoadMem32S => return c"i64.load32_s".as_ptr(),
            kExprI64LoadMem32U => return c"i64.load32_u".as_ptr(),
            kExprF32LoadMemF16 => return c"f32.load_f16".as_ptr(),
            kExprMemorySize => return c"memory.size".as_ptr(),
            kExprMemoryGrow => return c"memory.grow".as_ptr(),
            kExprI8x16Swizzle => return c"i8x16.swizzle".as_ptr(),
            kExprI8x16Splat => return c"i8x16.splat".as_ptr(),
            kExprI16x8Splat => return c"i16x8.splat".as_ptr(),
            kExprI32x4Splat => return c"i32x4.splat".as_ptr(),
            kExprI64x2Splat => return c"i64x2.splat".as_ptr(),
            kExprF32x4Splat => return c"f32x4.splat".as_ptr(),
            kExprF64x2Splat => return c"f64x2.splat".as_ptr(),
            kExprI8x16Eq => return c"i8x16.eq".as_ptr(),
            kExprI8x16Ne => return c"i8x16.ne".as_ptr(),
            kExprI8x16LtS => return c"i8x16.lt_s".as_ptr(),
            kExprI8x16LtU => return c"i8x16.lt_u".as_ptr(),
            kExprI8x16GtS => return c"i8x16.gt_s".as_ptr(),
            kExprI8x16GtU => return c"i8x16.gt_u".as_ptr(),
            kExprI8x16LeS => return c"i8x16.le_s".as_ptr(),
            kExprI8x16LeU => return c"i8x16.le_u".as_ptr(),
            kExprI8x16GeS => return c"i8x16.ge_s".as_ptr(),
            kExprI8x16GeU => return c"i8x16.ge_u".as_ptr(),
            kExprI16x8Eq => return c"i16x8.eq".as_ptr(),
            kExprI16x8Ne => return c"i16x8.ne".as_ptr(),
            kExprI16x8LtS => return c"i16x8.lt_s".as_ptr(),
            kExprI16x8LtU => return c"i16x8.lt_u".as_ptr(),
            kExprI16x8GtS => return c"i16x8.gt_s".as_ptr(),
            kExprI16x8GtU => return c"i16x8.gt_u".as_ptr(),
            kExprI16x8LeS => return c"i16x8.le_s".as_ptr(),
            kExprI16x8LeU => return c"i16x8.le_u".as_ptr(),
            kExprI16x8GeS => return c"i16x8.ge_s".as_ptr(),
            kExprI16x8GeU => return c"i16x8.ge_u".as_ptr(),
            kExprI32x4Eq => return c"i32x4.eq".as_ptr(),
            kExprI32x4Ne => return c"i32x4.ne".as_ptr(),
            kExprI32x4LtS => return c"i32x4.lt_s".as_ptr(),
            kExprI32x4LtU => return c"i32x4.lt_u".as_ptr(),
            kExprI32x4GtS => return c"i32x4.gt_s".as_ptr(),
            kExprI32x4GtU => return c"i32x4.gt_u".as_ptr(),
            kExprI32x4LeS => return c"i32x4.le_s".as_ptr(),
            kExprI32x4LeU => return c"i32x4.le_u".as_ptr(),
            kExprI32x4GeS => return c"i32x4.ge_s".as_ptr(),
            kExprI32x4GeU => return c"i32x4.ge_u".as_ptr(),
            kExprF32x4Eq => return c"f32x4.eq".as_ptr(),
            kExprF32x4Ne => return c"f32x4.ne".as_ptr(),
            kExprF32x4Lt => return c"f32x4.lt".as_ptr(),
            kExprF32x4Gt => return c"f32x4.gt".as_ptr(),
            kExprF32x4Le => return c"f32x4.le".as_ptr(),
            kExprF32x4Ge => return c"f32x4.ge".as_ptr(),
            kExprF64x2Eq => return c"f64x2.eq".as_ptr(),
            kExprF64x2Ne => return c"f64x2.ne".as_ptr(),
            kExprF64x2Lt => return c"f64x2.lt".as_ptr(),
            kExprF64x2Gt => return c"f64x2.gt".as_ptr(),
            kExprF64x2Le => return c"f64x2.le".as_ptr(),
            kExprF64x2Ge => return c"f64x2.ge".as_ptr(),
            kExprS128Not => return c"v128.not".as_ptr(),
            kExprS128And => return c"v128.and".as_ptr(),
            kExprS128AndNot => return c"v128.andnot".as_ptr(),
            kExprS128Or => return c"v128.or".as_ptr(),
            kExprS128Xor => return c"v128.xor".as_ptr(),
            kExprS128Select => return c"v128.bitselect".as_ptr(),
            kExprV128AnyTrue => return c"v128.any_true".as_ptr(),
            kExprF32x4DemoteF64x2Zero => return c"f32x4.demote_f64x2_zero".as_ptr(),
            kExprF64x2PromoteLowF32x4 => return c"f64x2.promote_low_f32x4".as_ptr(),
            kExprI8x16Abs => return c"i8x16.abs".as_ptr(),
            kExprI8x16Neg => return c"i8x16.neg".as_ptr(),
            kExprI8x16Popcnt => return c"i8x16.popcnt".as_ptr(),
            kExprI8x16AllTrue => return c"i8x16.all_true".as_ptr(),
            kExprI8x16BitMask => return c"i8x16.bitmask".as_ptr(),
            kExprI8x16SConvertI16x8 => return c"i8x16.narrow_i16x8_s".as_ptr(),
            kExprI8x16UConvertI16x8 => return c"i8x16.narrow_i16x8_u".as_ptr(),
            kExprF32x4Ceil => return c"f32x4.ceil".as_ptr(),
            kExprF32x4Floor => return c"f32x4.floor".as_ptr(),
            kExprF32x4Trunc => return c"f32x4.trunc".as_ptr(),
            kExprF32x4NearestInt => return c"f32x4.nearest".as_ptr(),
            kExprI8x16Shl => return c"i8x16.shl".as_ptr(),
            kExprI8x16ShrS => return c"i8x16.shr_s".as_ptr(),
            kExprI8x16ShrU => return c"i8x16.shr_u".as_ptr(),
            kExprI8x16Add => return c"i8x16.add".as_ptr(),
            kExprI8x16AddSatS => return c"i8x16.add_sat_s".as_ptr(),
            kExprI8x16AddSatU => return c"i8x16.add_sat_u".as_ptr(),
            kExprI8x16Sub => return c"i8x16.sub".as_ptr(),
            kExprI8x16SubSatS => return c"i8x16.sub_sat_s".as_ptr(),
            kExprI8x16SubSatU => return c"i8x16.sub_sat_u".as_ptr(),
            kExprF64x2Ceil => return c"f64x2.ceil".as_ptr(),
            kExprF64x2Floor => return c"f64x2.floor".as_ptr(),
            kExprI8x16MinS => return c"i8x16.min_s".as_ptr(),
            kExprI8x16MinU => return c"i8x16.min_u".as_ptr(),
            kExprI8x16MaxS => return c"i8x16.max_s".as_ptr(),
            kExprI8x16MaxU => return c"i8x16.max_u".as_ptr(),
            kExprF64x2Trunc => return c"f64x2.trunc".as_ptr(),
            kExprI8x16RoundingAverageU => return c"i8x16.avgr_u".as_ptr(),
            kExprI16x8ExtAddPairwiseI8x16S => return c"i16x8.extadd_pairwise_i8x16_s".as_ptr(),
            kExprI16x8ExtAddPairwiseI8x16U => return c"i16x8.extadd_pairwise_i8x16_u".as_ptr(),
            kExprI32x4ExtAddPairwiseI16x8S => return c"i32x4.extadd_pairwise_i16x8_s".as_ptr(),
            kExprI32x4ExtAddPairwiseI16x8U => return c"i32x4.extadd_pairwise_i16x8_u".as_ptr(),
            kExprI16x8Abs => return c"i16x8.abs".as_ptr(),
            kExprI16x8Neg => return c"i16x8.neg".as_ptr(),
            kExprI16x8Q15MulRSatS => return c"i16x8.q15mulr_sat_s".as_ptr(),
            kExprI16x8AllTrue => return c"i16x8.all_true".as_ptr(),
            kExprI16x8BitMask => return c"i16x8.bitmask".as_ptr(),
            kExprI16x8SConvertI32x4 => return c"i16x8.narrow_i32x4_s".as_ptr(),
            kExprI16x8UConvertI32x4 => return c"i16x8.narrow_i32x4_u".as_ptr(),
            kExprI16x8SConvertI8x16Low => return c"i16x8.extend_low_i8x16_s".as_ptr(),
            kExprI16x8SConvertI8x16High => return c"i16x8.extend_high_i8x16_s".as_ptr(),
            kExprI16x8UConvertI8x16Low => return c"i16x8.extend_low_i8x16_u".as_ptr(),
            kExprI16x8UConvertI8x16High => return c"i16x8.extend_high_i8x16_u".as_ptr(),
            kExprI16x8Shl => return c"i16x8.shl".as_ptr(),
            kExprI16x8ShrS => return c"i16x8.shr_s".as_ptr(),
            kExprI16x8ShrU => return c"i16x8.shr_u".as_ptr(),
            kExprI16x8Add => return c"i16x8.add".as_ptr(),
            kExprI16x8AddSatS => return c"i16x8.add_sat_s".as_ptr(),
            kExprI16x8AddSatU => return c"i16x8.add_sat_u".as_ptr(),
            kExprI16x8Sub => return c"i16x8.sub".as_ptr(),
            kExprI16x8SubSatS => return c"i16x8.sub_sat_s".as_ptr(),
            kExprI16x8SubSatU => return c"i16x8.sub_sat_u".as_ptr(),
            kExprF64x2NearestInt => return c"f64x2.nearest".as_ptr(),
            kExprI16x8Mul => return c"i16x8.mul".as_ptr(),
            kExprI16x8MinS => return c"i16x8.min_s".as_ptr(),
            kExprI16x8MinU => return c"i16x8.min_u".as_ptr(),
            kExprI16x8MaxS => return c"i16x8.max_s".as_ptr(),
            kExprI16x8MaxU => return c"i16x8.max_u".as_ptr(),
            kExprI16x8RoundingAverageU => return c"i16x8.avgr_u".as_ptr(),
            kExprI16x8ExtMulLowI8x16S => return c"i16x8.extmul_low_i8x16_s".as_ptr(),
            kExprI16x8ExtMulHighI8x16S => return c"i16x8.extmul_high_i8x16_s".as_ptr(),
            kExprI16x8ExtMulLowI8x16U => return c"i16x8.extmul_low_i8x16_u".as_ptr(),
            kExprI16x8ExtMulHighI8x16U => return c"i16x8.extmul_high_i8x16_u".as_ptr(),
            kExprI32x4Abs => return c"i32x4.abs".as_ptr(),
            kExprI32x4Neg => return c"i32x4.neg".as_ptr(),
            kExprI32x4AllTrue => return c"i32x4.all_true".as_ptr(),
            kExprI32x4BitMask => return c"i32x4.bitmask".as_ptr(),
            kExprI32x4SConvertI16x8Low => return c"i32x4.extend_low_i16x8_s".as_ptr(),
            kExprI32x4SConvertI16x8High => return c"i32x4.extend_high_i16x8_s".as_ptr(),
            kExprI32x4UConvertI16x8Low => return c"i32x4.extend_low_i16x8_u".as_ptr(),
            kExprI32x4UConvertI16x8High => return c"i32x4.extend_high_i16x8_u".as_ptr(),
            kExprI32x4Shl => return c"i32x4.shl".as_ptr(),
            kExprI32x4ShrS => return c"i32x4.shr_s".as_ptr(),
            kExprI32x4ShrU => return c"i32x4.shr_u".as_ptr(),
            kExprI32x4Add => return c"i32x4.add".as_ptr(),
            kExprI32x4Sub => return c"i32x4.sub".as_ptr(),
            kExprI32x4Mul => return c"i32x4.mul".as_ptr(),
            kExprI32x4MinS => return c"i32x4.min_s".as_ptr(),
            kExprI32x4MinU => return c"i32x4.min_u".as_ptr(),
            kExprI32x4MaxS => return c"i32x4.max_s".as_ptr(),
            kExprI32x4MaxU => return c"i32x4.max_u".as_ptr(),
            kExprI32x4DotI16x8S => return c"i32x4.dot_i16x8_s".as_ptr(),
            kExprI32x4ExtMulLowI16x8S => return c"i32x4.extmul_low_i16x8_s".as_ptr(),
            kExprI32x4ExtMulHighI16x8S => return c"i32x4.extmul_high_i16x8_s".as_ptr(),
            kExprI32x4ExtMulLowI16x8U => return c"i32x4.extmul_low_i16x8_u".as_ptr(),
            kExprI32x4ExtMulHighI16x8U => return c"i32x4.extmul_high_i16x8_u".as_ptr(),
            kExprI64x2Abs => return c"i64x2.abs".as_ptr(),
            kExprI64x2Neg => return c"i64x2.neg".as_ptr(),
            kExprI64x2AllTrue => return c"i64x2.all_true".as_ptr(),
            kExprI64x2BitMask => return c"i64x2.bitmask".as_ptr(),
            kExprI64x2SConvertI32x4Low => return c"i64x2.extend_low_i32x4_s".as_ptr(),
            kExprI64x2SConvertI32x4High => return c"i64x2.extend_high_i32x4_s".as_ptr(),
            kExprI64x2UConvertI32x4Low => return c"i64x2.extend_low_i32x4_u".as_ptr(),
            kExprI64x2UConvertI32x4High => return c"i64x2.extend_high_i32x4_u".as_ptr(),
            kExprI64x2Shl => return c"i64x2.shl".as_ptr(),
            kExprI64x2ShrS => return c"i64x2.shr_s".as_ptr(),
            kExprI64x2ShrU => return c"i64x2.shr_u".as_ptr(),
            kExprI64x2Add => return c"i64x2.add".as_ptr(),
            kExprI64x2Sub => return c"i64x2.sub".as_ptr(),
            kExprI64x2Mul => return c"i64x2.mul".as_ptr(),
            kExprI64x2Eq => return c"i64x2.eq".as_ptr(),
            kExprI64x2Ne => return c"i64x2.ne".as_ptr(),
            kExprI64x2LtS => return c"i64x2.lt_s".as_ptr(),
            kExprI64x2GtS => return c"i64x2.gt_s".as_ptr(),
            kExprI64x2LeS => return c"i64x2.le_s".as_ptr(),
            kExprI64x2GeS => return c"i64x2.ge_s".as_ptr(),
            kExprI64x2ExtMulLowI32x4S => return c"i64x2.extmul_low_i32x4_s".as_ptr(),
            kExprI64x2ExtMulHighI32x4S => return c"i64x2.extmul_high_i32x4_s".as_ptr(),
            kExprI64x2ExtMulLowI32x4U => return c"i64x2.extmul_low_i32x4_u".as_ptr(),
            kExprI64x2ExtMulHighI32x4U => return c"i64x2.extmul_high_i32x4_u".as_ptr(),
            kExprF32x4Abs => return c"f32x4.abs".as_ptr(),
            kExprF32x4Neg => return c"f32x4.neg".as_ptr(),
            kExprF32x4Sqrt => return c"f32x4.sqrt".as_ptr(),
            kExprF32x4Add => return c"f32x4.add".as_ptr(),
            kExprF32x4Sub => return c"f32x4.sub".as_ptr(),
            kExprF32x4Mul => return c"f32x4.mul".as_ptr(),
            kExprF32x4Div => return c"f32x4.div".as_ptr(),
            kExprF32x4Min => return c"f32x4.min".as_ptr(),
            kExprF32x4Max => return c"f32x4.max".as_ptr(),
            kExprF32x4Pmin => return c"f32x4.pmin".as_ptr(),
            kExprF32x4Pmax => return c"f32x4.pmax".as_ptr(),
            kExprF64x2Abs => return c"f64x2.abs".as_ptr(),
            kExprF64x2Neg => return c"f64x2.neg".as_ptr(),
            kExprF64x2Sqrt => return c"f64x2.sqrt".as_ptr(),
            kExprF64x2Add => return c"f64x2.add".as_ptr(),
            kExprF64x2Sub => return c"f64x2.sub".as_ptr(),
            kExprF64x2Mul => return c"f64x2.mul".as_ptr(),
            kExprF64x2Div => return c"f64x2.div".as_ptr(),
            kExprF64x2Min => return c"f64x2.min".as_ptr(),
            kExprF64x2Max => return c"f64x2.max".as_ptr(),
            kExprF64x2Pmin => return c"f64x2.pmin".as_ptr(),
            kExprF64x2Pmax => return c"f64x2.pmax".as_ptr(),
            kExprI32x4SConvertF32x4 => return c"i32x4.trunc_sat_f32x4_s".as_ptr(),
            kExprI32x4UConvertF32x4 => return c"i32x4.trunc_sat_f32x4_u".as_ptr(),
            kExprF32x4SConvertI32x4 => return c"f32x4.convert_i32x4_s".as_ptr(),
            kExprF32x4UConvertI32x4 => return c"f32x4.convert_i32x4_u".as_ptr(),
            kExprI32x4TruncSatF64x2SZero => return c"i32x4.trunc_sat_f64x2_s_zero".as_ptr(),
            kExprI32x4TruncSatF64x2UZero => return c"i32x4.trunc_sat_f64x2_u_zero".as_ptr(),
            kExprF64x2ConvertLowI32x4S => return c"f64x2.convert_low_i32x4_s".as_ptr(),
            kExprF64x2ConvertLowI32x4U => return c"f64x2.convert_low_i32x4_u".as_ptr(),
            kExprI8x16RelaxedSwizzle => return c"i8x16.relaxed_swizzle".as_ptr(),
            kExprI32x4RelaxedTruncF32x4S => return c"i32x4.relaxed_trunc_f32x4_s".as_ptr(),
            kExprI32x4RelaxedTruncF32x4U => return c"i32x4.relaxed_trunc_f32x4_u".as_ptr(),
            kExprI32x4RelaxedTruncF64x2SZero => return c"i32x4.relaxed_trunc_f64x2_s_zero".as_ptr(),
            kExprI32x4RelaxedTruncF64x2UZero => return c"i32x4.relaxed_trunc_f64x2_u_zero".as_ptr(),
            kExprF32x4Qfma => return c"f32x4.qfma".as_ptr(),
            kExprF32x4Qfms => return c"f32x4.qfms".as_ptr(),
            kExprF64x2Qfma => return c"f64x2.qfma".as_ptr(),
            kExprF64x2Qfms => return c"f64x2.qfms".as_ptr(),
            kExprI8x16RelaxedLaneSelect => return c"i8x16.relaxed_laneselect".as_ptr(),
            kExprI16x8RelaxedLaneSelect => return c"i16x8.relaxed_laneselect".as_ptr(),
            kExprI32x4RelaxedLaneSelect => return c"i32x4.relaxed_laneselect".as_ptr(),
            kExprI64x2RelaxedLaneSelect => return c"i64x2.relaxed_laneselect".as_ptr(),
            kExprF32x4RelaxedMin => return c"f32x4.relaxed_min".as_ptr(),
            kExprF32x4RelaxedMax => return c"f32x4.relaxed_max".as_ptr(),
            kExprF64x2RelaxedMin => return c"f64x2.relaxed_min".as_ptr(),
            kExprF64x2RelaxedMax => return c"f64x2.relaxed_max".as_ptr(),
            kExprI16x8RelaxedQ15MulRS => return c"i16x8.relaxed_q15mulr_s".as_ptr(),
            kExprI16x8DotI8x16I7x16S => return c"i16x8.dot_i8x16_i7x16_s".as_ptr(),
            kExprI32x4DotI8x16I7x16AddS => return c"i32x4.dot_i8x16_i7x16_add_s".as_ptr(),
            kExprF16x8Splat => return c"f16x8.splat".as_ptr(),
            kExprF16x8Abs => return c"f16x8.abs".as_ptr(),
            kExprF16x8Neg => return c"f16x8.neg".as_ptr(),
            kExprF16x8Sqrt => return c"f16x8.sqrt".as_ptr(),
            kExprF16x8Ceil => return c"f16x8.ceil".as_ptr(),
            kExprF16x8Floor => return c"f16x8.floor".as_ptr(),
            kExprF16x8Trunc => return c"f16x8.trunc".as_ptr(),
            kExprF16x8NearestInt => return c"f16x8.nearest".as_ptr(),
            kExprF16x8Eq => return c"f16x8.eq".as_ptr(),
            kExprF16x8Ne => return c"f16x8.ne".as_ptr(),
            kExprF16x8Lt => return c"f16x8.lt".as_ptr(),
            kExprF16x8Gt => return c"f16x8.gt".as_ptr(),
            kExprF16x8Le => return c"f16x8.le".as_ptr(),
            kExprF16x8Ge => return c"f16x8.ge".as_ptr(),
            kExprF16x8Add => return c"f16x8.add".as_ptr(),
            kExprF16x8Sub => return c"f16x8.sub".as_ptr(),
            kExprF16x8Mul => return c"f16x8.mul".as_ptr(),
            kExprF16x8Div => return c"f16x8.div".as_ptr(),
            kExprF16x8Min => return c"f16x8.min".as_ptr(),
            kExprF16x8Max => return c"f16x8.max".as_ptr(),
            kExprF16x8Pmin => return c"f16x8.pmin".as_ptr(),
            kExprF16x8Pmax => return c"f16x8.pmax".as_ptr(),
            kExprI16x8SConvertF16x8 => return c"i16x8.trunc_sat_f16x8_s".as_ptr(),
            kExprI16x8UConvertF16x8 => return c"i16x8.trunc_sat_f16x8_u".as_ptr(),
            kExprF16x8SConvertI16x8 => return c"f16x8.convert_i16x8_s".as_ptr(),
            kExprF16x8UConvertI16x8 => return c"f16x8.convert_i16x8_u".as_ptr(),
            kExprF16x8DemoteF32x4Zero => return c"f16x8.demote_f32x4_zero".as_ptr(),
            kExprF16x8DemoteF64x2Zero => return c"f16x8.demote_f64x2_zero".as_ptr(),
            kExprF32x4PromoteLowF16x8 => return c"f32x4.promote_low_f16x8".as_ptr(),
            kExprF16x8Qfma => return c"f16x8.madd".as_ptr(),
            kExprF16x8Qfms => return c"f16x8.nmadd".as_ptr(),
            kExprI8x16ExtractLaneS => return c"i8x16.extract_lane_s".as_ptr(),
            kExprI8x16ExtractLaneU => return c"i8x16.extract_lane_u".as_ptr(),
            kExprI16x8ExtractLaneS => return c"i16x8.extract_lane_s".as_ptr(),
            kExprI16x8ExtractLaneU => return c"i16x8.extract_lane_u".as_ptr(),
            kExprI32x4ExtractLane => return c"i32x4.extract_lane".as_ptr(),
            kExprI64x2ExtractLane => return c"i64x2.extract_lane".as_ptr(),
            kExprF32x4ExtractLane => return c"f32x4.extract_lane".as_ptr(),
            kExprF64x2ExtractLane => return c"f64x2.extract_lane".as_ptr(),
            kExprF16x8ExtractLane => return c"f16x8.extract_lane".as_ptr(),
            kExprI8x16ReplaceLane => return c"i8x16.replace_lane".as_ptr(),
            kExprI16x8ReplaceLane => return c"i16x8.replace_lane".as_ptr(),
            kExprI32x4ReplaceLane => return c"i32x4.replace_lane".as_ptr(),
            kExprI64x2ReplaceLane => return c"i64x2.replace_lane".as_ptr(),
            kExprF32x4ReplaceLane => return c"f32x4.replace_lane".as_ptr(),
            kExprF64x2ReplaceLane => return c"f64x2.replace_lane".as_ptr(),
            kExprF16x8ReplaceLane => return c"f16x8.replace_lane".as_ptr(),
            kExprI8x16Shuffle => return c"i8x16.shuffle".as_ptr(),
            kExprS128LoadMem => return c"v128.load".as_ptr(),
            kExprS128Load8x8S => return c"v128.load8x8_s".as_ptr(),
            kExprS128Load8x8U => return c"v128.load8x8_u".as_ptr(),
            kExprS128Load16x4S => return c"v128.load16x4_s".as_ptr(),
            kExprS128Load16x4U => return c"v128.load16x4_u".as_ptr(),
            kExprS128Load32x2S => return c"v128.load32x2_s".as_ptr(),
            kExprS128Load32x2U => return c"v128.load32x2_u".as_ptr(),
            kExprS128Load8Splat => return c"v128.load8_splat".as_ptr(),
            kExprS128Load16Splat => return c"v128.load16_splat".as_ptr(),
            kExprS128Load32Splat => return c"v128.load32_splat".as_ptr(),
            kExprS128Load64Splat => return c"v128.load64_splat".as_ptr(),
            kExprS128StoreMem => return c"v128.store".as_ptr(),
            kExprS128Load32Zero => return c"v128.load32_zero".as_ptr(),
            kExprS128Load64Zero => return c"v128.load64_zero".as_ptr(),
            kExprS128Load8Lane => return c"v128.load8_lane".as_ptr(),
            kExprS128Load16Lane => return c"v128.load16_lane".as_ptr(),
            kExprS128Load32Lane => return c"v128.load32_lane".as_ptr(),
            kExprS128Load64Lane => return c"v128.load64_lane".as_ptr(),
            kExprS128Store8Lane => return c"v128.store8_lane".as_ptr(),
            kExprS128Store16Lane => return c"v128.store16_lane".as_ptr(),
            kExprS128Store32Lane => return c"v128.store32_lane".as_ptr(),
            kExprS128Store64Lane => return c"v128.store64_lane".as_ptr(),
            kExprS128Const => return c"v128.const".as_ptr(),
            kExprAtomicNotify => return c"memory.atomic.notify".as_ptr(),
            kExprI32AtomicWait => return c"memory.atomic.wait32".as_ptr(),
            kExprI64AtomicWait => return c"memory.atomic.wait64".as_ptr(),
            kExprI32AtomicLoad => return c"i32.atomic.load".as_ptr(),
            kExprI64AtomicLoad => return c"i64.atomic.load".as_ptr(),
            kExprI32AtomicLoad8U => return c"i32.atomic.load8_u".as_ptr(),
            kExprI32AtomicLoad16U => return c"i32.atomic.load16_u".as_ptr(),
            kExprI64AtomicLoad8U => return c"i64.atomic.load8_u".as_ptr(),
            kExprI64AtomicLoad16U => return c"i64.atomic.load16_u".as_ptr(),
            kExprI64AtomicLoad32U => return c"i64.atomic.load32_u".as_ptr(),
            kExprI32AtomicStore => return c"i32.atomic.store".as_ptr(),
            kExprI64AtomicStore => return c"i64.atomic.store".as_ptr(),
            kExprI32AtomicStore8U => return c"i32.atomic.store8".as_ptr(),
            kExprI32AtomicStore16U => return c"i32.atomic.store16".as_ptr(),
            kExprI64AtomicStore8U => return c"i64.atomic.store8".as_ptr(),
            kExprI64AtomicStore16U => return c"i64.atomic.store16".as_ptr(),
            kExprI64AtomicStore32U => return c"i64.atomic.store32".as_ptr(),
            kExprI32AtomicAdd => return c"i32.atomic.rmw.add".as_ptr(),
            kExprI64AtomicAdd => return c"i64.atomic.rmw.add".as_ptr(),
            kExprI32AtomicAdd8U => return c"i32.atomic.rmw8.add_u".as_ptr(),
            kExprI32AtomicAdd16U => return c"i32.atomic.rmw16.add_u".as_ptr(),
            kExprI64AtomicAdd8U => return c"i64.atomic.rmw8.add_u".as_ptr(),
            kExprI64AtomicAdd16U => return c"i64.atomic.rmw16.add_u".as_ptr(),
            kExprI64AtomicAdd32U => return c"i64.atomic.rmw32.add_u".as_ptr(),
            kExprI32AtomicSub => return c"i32.atomic.rmw.sub".as_ptr(),
            kExprI64AtomicSub => return c"i64.atomic.rmw.sub".as_ptr(),
            kExprI32AtomicSub8U => return c"i32.atomic.rmw8.sub_u".as_ptr(),
            kExprI32AtomicSub16U => return c"i32.atomic.rmw16.sub_u".as_ptr(),
            kExprI64AtomicSub8U => return c"i64.atomic.rmw8.sub_u".as_ptr(),
            kExprI64AtomicSub16U => return c"i64.atomic.rmw16.sub_u".as_ptr(),
            kExprI64AtomicSub32U => return c"i64.atomic.rmw32.sub_u".as_ptr(),
            kExprI32AtomicAnd => return c"i32.atomic.rmw.and".as_ptr(),
            kExprI64AtomicAnd => return c"i64.atomic.rmw.and".as_ptr(),
            kExprI32AtomicAnd8U => return c"i32.atomic.rmw8.and_u".as_ptr(),
            kExprI32AtomicAnd16U => return c"i32.atomic.rmw16.and_u".as_ptr(),
            kExprI64AtomicAnd8U => return c"i64.atomic.rmw8.and_u".as_ptr(),
            kExprI64AtomicAnd16U => return c"i64.atomic.rmw16.and_u".as_ptr(),
            kExprI64AtomicAnd32U => return c"i64.atomic.rmw32.and_u".as_ptr(),
            kExprI32AtomicOr => return c"i32.atomic.rmw.or".as_ptr(),
            kExprI64AtomicOr => return c"i64.atomic.rmw.or".as_ptr(),
            kExprI32AtomicOr8U => return c"i32.atomic.rmw8.or_u".as_ptr(),
            kExprI32AtomicOr16U => return c"i32.atomic.rmw16.or_u".as_ptr(),
            kExprI64AtomicOr8U => return c"i64.atomic.rmw8.or_u".as_ptr(),
            kExprI64AtomicOr16U => return c"i64.atomic.rmw16.or_u".as_ptr(),
            kExprI64AtomicOr32U => return c"i64.atomic.rmw32.or_u".as_ptr(),
            kExprI32AtomicXor => return c"i32.atomic.rmw.xor".as_ptr(),
            kExprI64AtomicXor => return c"i64.atomic.rmw.xor".as_ptr(),
            kExprI32AtomicXor8U => return c"i32.atomic.rmw8.xor_u".as_ptr(),
            kExprI32AtomicXor16U => return c"i32.atomic.rmw16.xor_u".as_ptr(),
            kExprI64AtomicXor8U => return c"i64.atomic.rmw8.xor_u".as_ptr(),
            kExprI64AtomicXor16U => return c"i64.atomic.rmw16.xor_u".as_ptr(),
            kExprI64AtomicXor32U => return c"i64.atomic.rmw32.xor_u".as_ptr(),
            kExprI32AtomicExchange => return c"i32.atomic.rmw.xchg".as_ptr(),
            kExprI64AtomicExchange => return c"i64.atomic.rmw.xchg".as_ptr(),
            kExprI32AtomicExchange8U => return c"i32.atomic.rmw8.xchg_u".as_ptr(),
            kExprI32AtomicExchange16U => return c"i32.atomic.rmw16.xchg_u".as_ptr(),
            kExprI64AtomicExchange8U => return c"i64.atomic.rmw8.xchg_u".as_ptr(),
            kExprI64AtomicExchange16U => return c"i64.atomic.rmw16.xchg_u".as_ptr(),
            kExprI64AtomicExchange32U => return c"i64.atomic.rmw32.xchg_u".as_ptr(),
            kExprI32AtomicCompareExchange => return c"i32.atomic.rmw.cmpxchg".as_ptr(),
            kExprI64AtomicCompareExchange => return c"i64.atomic.rmw.cmpxchg".as_ptr(),
            kExprI32AtomicCompareExchange8U => return c"i32.atomic.rmw8.cmpxchg_u".as_ptr(),
            kExprI32AtomicCompareExchange16U => return c"i32.atomic.rmw16.cmpxchg_u".as_ptr(),
            kExprI64AtomicCompareExchange8U => return c"i64.atomic.rmw8.cmpxchg_u".as_ptr(),
            kExprI64AtomicCompareExchange16U => return c"i64.atomic.rmw16.cmpxchg_u".as_ptr(),
            kExprI64AtomicCompareExchange32U => return c"i64.atomic.rmw32.cmpxchg_u".as_ptr(),
            kExprAtomicFence => return c"atomic.fence".as_ptr(),
            kExprI32SConvertSatF32 => return c"i32.trunc_sat_f32_s".as_ptr(),
            kExprI32UConvertSatF32 => return c"i32.trunc_sat_f32_u".as_ptr(),
            kExprI32SConvertSatF64 => return c"i32.trunc_sat_f64_s".as_ptr(),
            kExprI32UConvertSatF64 => return c"i32.trunc_sat_f64_u".as_ptr(),
            kExprI64SConvertSatF32 => return c"i64.trunc_sat_f32_s".as_ptr(),
            kExprI64UConvertSatF32 => return c"i64.trunc_sat_f32_u".as_ptr(),
            kExprI64SConvertSatF64 => return c"i64.trunc_sat_f64_s".as_ptr(),
            kExprI64UConvertSatF64 => return c"i64.trunc_sat_f64_u".as_ptr(),
            kExprDataDrop => return c"data.drop".as_ptr(),
            kExprTableInit => return c"table.init".as_ptr(),
            kExprElemDrop => return c"elem.drop".as_ptr(),
            kExprTableCopy => return c"table.copy".as_ptr(),
            kExprTableSize => return c"table.size".as_ptr(),
            kExprI64Add128 => return c"i64.add128".as_ptr(),
            kExprI64Sub128 => return c"i64.sub128".as_ptr(),
            kExprI64MulWideS => return c"i64.mul_wide_s".as_ptr(),
            kExprI64MulWideU => return c"i64.mul_wide_u".as_ptr(),
            kExprMemoryInit => return c"memory.init".as_ptr(),
            kExprMemoryCopy => return c"memory.copy".as_ptr(),
            kExprMemoryFill => return c"memory.fill".as_ptr(),
            kExprTableGrow => return c"table.grow".as_ptr(),
            kExprTableFill => return c"table.fill".as_ptr(),
            kExprStructNew => return c"struct.new".as_ptr(),
            kExprStructNewDefault => return c"struct.new_default".as_ptr(),
            kExprStructGet => return c"struct.get".as_ptr(),
            kExprStructGetS => return c"struct.get_s".as_ptr(),
            kExprStructGetU => return c"struct.get_u".as_ptr(),
            kExprStructSet => return c"struct.set".as_ptr(),
            kExprArrayNew => return c"array.new".as_ptr(),
            kExprArrayNewDefault => return c"array.new_default".as_ptr(),
            kExprArrayNewFixed => return c"array.new_fixed".as_ptr(),
            kExprArrayNewData => return c"array.new_data".as_ptr(),
            kExprArrayNewElem => return c"array.new_elem".as_ptr(),
            kExprArrayGet => return c"array.get".as_ptr(),
            kExprArrayGetS => return c"array.get_s".as_ptr(),
            kExprArrayGetU => return c"array.get_u".as_ptr(),
            kExprArraySet => return c"array.set".as_ptr(),
            kExprArrayLen => return c"array.len".as_ptr(),
            kExprArrayFill => return c"array.fill".as_ptr(),
            kExprArrayCopy => return c"array.copy".as_ptr(),
            kExprArrayInitData => return c"array.init_data".as_ptr(),
            kExprArrayInitElem => return c"array.init_elem".as_ptr(),
            kExprRefTest => return c"ref.test".as_ptr(),
            kExprRefTestNull => return c"ref.test null".as_ptr(),
            kExprRefCast => return c"ref.cast".as_ptr(),
            kExprRefCastNull => return c"ref.cast null".as_ptr(),
            kExprBrOnCast => return c"br_on_cast".as_ptr(),
            kExprBrOnCastFail => return c"br_on_cast_fail".as_ptr(),
            kExprAnyConvertExtern => return c"any.convert_extern".as_ptr(),
            kExprExternConvertAny => return c"extern.convert_any".as_ptr(),
            kExprRefI31 => return c"ref.i31".as_ptr(),
            kExprI31GetS => return c"i31.get_s".as_ptr(),
            kExprI31GetU => return c"i31.get_u".as_ptr(),
            kExprRefI31Shared => return c"ref.i31_shared".as_ptr(),
            kExprStructNewDesc => return c"struct.new_desc".as_ptr(),
            kExprStructNewDefaultDesc => return c"struct.new_default_desc".as_ptr(),
            kExprRefGetDesc => return c"ref.get_desc".as_ptr(),
            kExprRefCastDescEq => return c"ref.cast_desc_eq".as_ptr(),
            kExprRefCastDescEqNull => return c"ref.cast_desc_eq null".as_ptr(),
            kExprBrOnCastDescEq => return c"br_on_cast_desc_eq".as_ptr(),
            kExprBrOnCastDescEqFail => return c"br_on_cast_desc_eq_fail".as_ptr(),
            kExprRefCastNop => return c"ref.cast_nop".as_ptr(),
            kExprStringNewUtf8 => return c"string.new_utf8".as_ptr(),
            kExprStringNewWtf16 => return c"string.new_wtf16".as_ptr(),
            kExprStringConst => return c"string.const".as_ptr(),
            kExprStringMeasureUtf8 => return c"string.measure_utf8".as_ptr(),
            kExprStringMeasureWtf8 => return c"string.measure_wtf8".as_ptr(),
            kExprStringMeasureWtf16 => return c"string.measure_wtf16".as_ptr(),
            kExprStringEncodeUtf8 => return c"string.encode_utf8".as_ptr(),
            kExprStringEncodeWtf16 => return c"string.encode_wtf16".as_ptr(),
            kExprStringConcat => return c"string.concat".as_ptr(),
            kExprStringEq => return c"string.eq".as_ptr(),
            kExprStringIsUSVSequence => return c"string.is_usv_sequence".as_ptr(),
            kExprStringNewLossyUtf8 => return c"string.new_lossy_utf8".as_ptr(),
            kExprStringNewWtf8 => return c"string.new_wtf8".as_ptr(),
            kExprStringEncodeLossyUtf8 => return c"string.encode_lossy_utf8".as_ptr(),
            kExprStringEncodeWtf8 => return c"string.encode_wtf8".as_ptr(),
            kExprStringNewUtf8Try => return c"string.new_utf8_try".as_ptr(),
            kExprStringAsWtf8 => return c"string.as_wtf8".as_ptr(),
            kExprStringViewWtf8Advance => return c"stringview_wtf8.advance".as_ptr(),
            kExprStringViewWtf8EncodeUtf8 => return c"stringview_wtf8.encode_utf8".as_ptr(),
            kExprStringViewWtf8Slice => return c"stringview_wtf8.slice".as_ptr(),
            kExprStringViewWtf8EncodeLossyUtf8 => return c"stringview_wtf8.encode_lossy_utf8".as_ptr(),
            kExprStringViewWtf8EncodeWtf8 => return c"stringview_wtf8.encode_wtf8".as_ptr(),
            kExprStringAsWtf16 => return c"string.as_wtf16".as_ptr(),
            kExprStringViewWtf16Length => return c"stringview_wtf16.length".as_ptr(),
            kExprStringViewWtf16GetCodeunit => return c"stringview_wtf16.get_codeunit".as_ptr(),
            kExprStringViewWtf16Encode => return c"stringview_wtf16.encode".as_ptr(),
            kExprStringViewWtf16Slice => return c"stringview_wtf16.slice".as_ptr(),
            kExprStringAsIter => return c"string.as_iter".as_ptr(),
            kExprStringViewIterNext => return c"stringview_iter.next".as_ptr(),
            kExprStringViewIterAdvance => return c"stringview_iter.advance".as_ptr(),
            kExprStringViewIterRewind => return c"stringview_iter.rewind".as_ptr(),
            kExprStringViewIterSlice => return c"stringview_iter.slice".as_ptr(),
            kExprStringCompare => return c"string.compare".as_ptr(),
            kExprStringFromCodePoint => return c"string.from_code_point".as_ptr(),
            kExprStringHash => return c"string.hash".as_ptr(),
            kExprStringNewUtf8Array => return c"string.new_utf8_array".as_ptr(),
            kExprStringNewWtf16Array => return c"string.new_wtf16_array".as_ptr(),
            kExprStringEncodeUtf8Array => return c"string.encode_utf8_array".as_ptr(),
            kExprStringEncodeWtf16Array => return c"string.encode_wtf16_array".as_ptr(),
            kExprStringNewLossyUtf8Array => return c"string.new_lossy_utf8_array".as_ptr(),
            kExprStringNewWtf8Array => return c"string.new_wtf8_array".as_ptr(),
            kExprStringEncodeLossyUtf8Array => return c"string.encode_lossy_utf8_array".as_ptr(),
            kExprStringEncodeWtf8Array => return c"string.encode_wtf8_array".as_ptr(),
            kExprStringNewUtf8ArrayTry => return c"string.new_utf8_array_try".as_ptr(),
            kExprPause => return c"pause".as_ptr(),
            kExprStructWait => return c"struct.wait".as_ptr(),
            kExprWaitqueueNotify => return c"waitqueue.notify".as_ptr(),
            kExprWaitqueueNew => return c"waitqueue.new".as_ptr(),
            kExprArrayWait => return c"array.wait".as_ptr(),
            kExprPublish => return c"publish".as_ptr(),
            kExprStructAtomicGet => return c"struct.atomic.get".as_ptr(),
            kExprStructAtomicGetS => return c"struct.atomic.get_s".as_ptr(),
            kExprStructAtomicGetU => return c"struct.atomic.get_u".as_ptr(),
            kExprStructAtomicSet => return c"struct.atomic.set".as_ptr(),
            kExprStructAtomicAdd => return c"struct.atomic.rmw.add".as_ptr(),
            kExprStructAtomicSub => return c"struct.atomic.rmw.sub".as_ptr(),
            kExprStructAtomicAnd => return c"struct.atomic.rmw.and".as_ptr(),
            kExprStructAtomicOr => return c"struct.atomic.rmw.or".as_ptr(),
            kExprStructAtomicXor => return c"struct.atomic.rmw.xor".as_ptr(),
            kExprStructAtomicExchange => return c"struct.atomic.rmw.xchg".as_ptr(),
            kExprStructAtomicCompareExchange => return c"struct.atomic.rmw.cmpxchg".as_ptr(),
            kExprArrayAtomicGet => return c"array.atomic.get".as_ptr(),
            kExprArrayAtomicGetS => return c"array.atomic.get_s".as_ptr(),
            kExprArrayAtomicGetU => return c"array.atomic.get_u".as_ptr(),
            kExprArrayAtomicSet => return c"array.atomic.set".as_ptr(),
            kExprArrayAtomicAdd => return c"array.atomic.rmw.add".as_ptr(),
            kExprArrayAtomicSub => return c"array.atomic.rmw.sub".as_ptr(),
            kExprArrayAtomicAnd => return c"array.atomic.rmw.and".as_ptr(),
            kExprArrayAtomicOr => return c"array.atomic.rmw.or".as_ptr(),
            kExprArrayAtomicXor => return c"array.atomic.rmw.xor".as_ptr(),
            kExprArrayAtomicExchange => return c"array.atomic.rmw.xchg".as_ptr(),
            kExprArrayAtomicCompareExchange => return c"array.atomic.rmw.cmpxchg".as_ptr(),
            kExprI32SExtendI8 => return c"i32.extend8_s".as_ptr(),
            kExprI32SExtendI16 => return c"i32.extend16_s".as_ptr(),
            kExprI64SExtendI8 => return c"i64.extend8_s".as_ptr(),
            kExprI64SExtendI16 => return c"i64.extend16_s".as_ptr(),
            kExprI64SExtendI32 => return c"i64.extend32_s".as_ptr(),
            kExprContNew => return c"cont.new".as_ptr(),
            kExprContBind => return c"cont.bind".as_ptr(),
            kExprSuspend => return c"suspend".as_ptr(),
            kExprResume => return c"resume".as_ptr(),
            kExprResumeThrow => return c"resume_throw".as_ptr(),
            kExprResumeThrowRef => return c"resume_throw_ref".as_ptr(),
            kExprSwitch => return c"switch".as_ptr(),
            kNumericPrefix | kSimdPrefix | kAtomicPrefix | kGCPrefix => return c"unknown".as_ptr(),
            _ => {}
        }
        // Even though the switch above handles all well-defined enum values,
        // random modules (e.g. fuzzer generated) can call this function with
        // random (invalid) opcodes. Handle those here:
        c"invalid opcode".as_ptr()
    }

    #[inline]
    pub unsafe fn IsPrefixOpcode(opcode: WasmOpcode) -> bool {
        match opcode {
            kGCPrefix | kNumericPrefix | kSimdPrefix | kAtomicPrefix => true,
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn IsBreakable(opcode: WasmOpcode) -> bool {
        match opcode {
            kExprBlock | kExprTry | kExprCatch | kExprLoop | kExprElse => false,
            _ => true,
        }
    }

    #[inline]
    pub unsafe fn IsRelaxedSimdOpcode(opcode: WasmOpcode) -> bool {
        // Relaxed SIMD opcodes have the SIMD prefix (0xfd) shifted by 12 bits, and
        // nibble 3 must be 0x1. I.e. their encoded opcode is in [0xfd100, 0xfd1ff].
        const { assert!(kSimdPrefix as i32 == 0xfd) };
        (opcode & 0xfff00) == 0xfd100
    }

    #[inline]
    pub unsafe fn IsFP16SimdOpcode(opcode: WasmOpcode) -> bool {
        (opcode as i32 >= kExprF16x8Splat as i32 && opcode as i32 <= kExprF16x8ReplaceLane as i32)
            || (opcode as i32 >= kExprF16x8Abs as i32 && opcode as i32 <= kExprF16x8Qfms as i32)
    }

    #[inline]
    pub unsafe fn IsAtomicRmwOpcode(opcode: WasmOpcode) -> bool {
        // Read-modify-write operations are the atomic binary operations
        // (add, sub, and, or, xor, xchg) and compare-exchange.
        opcode as i32 >= kExprI32AtomicAdd as i32 && opcode as i32 <= kExprI64AtomicCompareExchange32U as i32
    }

    /// Extract the prefix byte (or 0x00) from a {WasmOpcode}.
    #[inline]
    pub unsafe fn ExtractPrefix(opcode: WasmOpcode) -> u8 {
        // See comment on {WasmOpcode} for the encoding.
        (if opcode as i32 > 0xffff { opcode as i32 >> 12 } else { opcode as i32 >> 8 }) as u8
    }
}

pub type WasmOpcodeSig = u8;
pub const kSigEnum_None: WasmOpcodeSig = 0;
pub const kSigEnum_s_s: WasmOpcodeSig = 1;
pub const kSigEnum_s_f: WasmOpcodeSig = 2;
pub const kSigEnum_s_d: WasmOpcodeSig = 3;
pub const kSigEnum_s_ss: WasmOpcodeSig = 4;
pub const kSigEnum_s_i: WasmOpcodeSig = 5;
pub const kSigEnum_s_l: WasmOpcodeSig = 6;
pub const kSigEnum_s_si: WasmOpcodeSig = 7;
pub const kSigEnum_i_s: WasmOpcodeSig = 8;
pub const kSigEnum_v_is: WasmOpcodeSig = 9;
pub const kSigEnum_s_sss: WasmOpcodeSig = 10;
pub const kSigEnum_s_is: WasmOpcodeSig = 11;
pub const kSigEnum_d_d: WasmOpcodeSig = 12;
pub const kSigEnum_d_dd: WasmOpcodeSig = 13;
pub const kSigEnum_d_f: WasmOpcodeSig = 14;
pub const kSigEnum_d_i: WasmOpcodeSig = 15;
pub const kSigEnum_d_id: WasmOpcodeSig = 16;
pub const kSigEnum_d_l: WasmOpcodeSig = 17;
pub const kSigEnum_f_d: WasmOpcodeSig = 18;
pub const kSigEnum_f_f: WasmOpcodeSig = 19;
pub const kSigEnum_f_ff: WasmOpcodeSig = 20;
pub const kSigEnum_f_i: WasmOpcodeSig = 21;
pub const kSigEnum_f_if: WasmOpcodeSig = 22;
pub const kSigEnum_f_l: WasmOpcodeSig = 23;
pub const kSigEnum_i_a: WasmOpcodeSig = 24;
pub const kSigEnum_i_ci: WasmOpcodeSig = 25;
pub const kSigEnum_i_d: WasmOpcodeSig = 26;
pub const kSigEnum_i_dd: WasmOpcodeSig = 27;
pub const kSigEnum_i_f: WasmOpcodeSig = 28;
pub const kSigEnum_i_ff: WasmOpcodeSig = 29;
pub const kSigEnum_i_i: WasmOpcodeSig = 30;
pub const kSigEnum_i_ii: WasmOpcodeSig = 31;
pub const kSigEnum_i_iii: WasmOpcodeSig = 32;
pub const kSigEnum_i_iil: WasmOpcodeSig = 33;
pub const kSigEnum_i_ill: WasmOpcodeSig = 34;
pub const kSigEnum_i_l: WasmOpcodeSig = 35;
pub const kSigEnum_i_li: WasmOpcodeSig = 36;
pub const kSigEnum_i_lii: WasmOpcodeSig = 37;
pub const kSigEnum_i_lil: WasmOpcodeSig = 38;
pub const kSigEnum_i_lll: WasmOpcodeSig = 39;
pub const kSigEnum_i_ll: WasmOpcodeSig = 40;
pub const kSigEnum_i_qq: WasmOpcodeSig = 41;
pub const kSigEnum_i_v: WasmOpcodeSig = 42;
pub const kSigEnum_l_d: WasmOpcodeSig = 43;
pub const kSigEnum_l_f: WasmOpcodeSig = 44;
pub const kSigEnum_l_i: WasmOpcodeSig = 45;
pub const kSigEnum_l_il: WasmOpcodeSig = 46;
pub const kSigEnum_l_ill: WasmOpcodeSig = 47;
pub const kSigEnum_l_l: WasmOpcodeSig = 48;
pub const kSigEnum_l_ll: WasmOpcodeSig = 49;
pub const kSigEnum_l_lll: WasmOpcodeSig = 50;
pub const kSigEnum_v_id: WasmOpcodeSig = 51;
pub const kSigEnum_v_if: WasmOpcodeSig = 52;
pub const kSigEnum_v_i: WasmOpcodeSig = 53;
pub const kSigEnum_v_ii: WasmOpcodeSig = 54;
pub const kSigEnum_v_iii: WasmOpcodeSig = 55;
pub const kSigEnum_v_il: WasmOpcodeSig = 56;
pub const kSigEnum_v_li: WasmOpcodeSig = 57;
pub const kSigEnum_v_ll: WasmOpcodeSig = 58;
pub const kSigEnum_v_v: WasmOpcodeSig = 59;

pub static kSig_d_d: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_d_d.p() as *const ValueType,
});

pub static kSig_d_dd: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 2,
    reps_: kTypes_d_dd.p() as *const ValueType,
});

pub static kSig_d_f: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_d_f.p() as *const ValueType,
});

pub static kSig_d_i: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_d_i.p() as *const ValueType,
});

pub static kSig_d_id: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 2,
    reps_: kTypes_d_id.p() as *const ValueType,
});

pub static kSig_d_l: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_d_l.p() as *const ValueType,
});

pub static kSig_f_d: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_f_d.p() as *const ValueType,
});

pub static kSig_f_f: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_f_f.p() as *const ValueType,
});

pub static kSig_f_ff: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 2,
    reps_: kTypes_f_ff.p() as *const ValueType,
});

pub static kSig_f_i: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_f_i.p() as *const ValueType,
});

pub static kSig_f_if: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 2,
    reps_: kTypes_f_if.p() as *const ValueType,
});

pub static kSig_f_l: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_f_l.p() as *const ValueType,
});

pub static kSig_i_a: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_i_a.p() as *const ValueType,
});

pub static kSig_i_ci: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 2,
    reps_: kTypes_i_ci.p() as *const ValueType,
});

pub static kSig_i_d: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_i_d.p() as *const ValueType,
});

pub static kSig_i_dd: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 2,
    reps_: kTypes_i_dd.p() as *const ValueType,
});

pub static kSig_i_f: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_i_f.p() as *const ValueType,
});

pub static kSig_i_ff: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 2,
    reps_: kTypes_i_ff.p() as *const ValueType,
});

pub static kSig_i_i: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_i_i.p() as *const ValueType,
});

pub static kSig_i_ii: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 2,
    reps_: kTypes_i_ii.p() as *const ValueType,
});

pub static kSig_i_iii: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 3,
    reps_: kTypes_i_iii.p() as *const ValueType,
});

pub static kSig_i_iil: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 3,
    reps_: kTypes_i_iil.p() as *const ValueType,
});

pub static kSig_i_ill: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 3,
    reps_: kTypes_i_ill.p() as *const ValueType,
});

pub static kSig_i_l: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_i_l.p() as *const ValueType,
});

pub static kSig_i_li: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 2,
    reps_: kTypes_i_li.p() as *const ValueType,
});

pub static kSig_i_lii: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 3,
    reps_: kTypes_i_lii.p() as *const ValueType,
});

pub static kSig_i_lil: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 3,
    reps_: kTypes_i_lil.p() as *const ValueType,
});

pub static kSig_i_ll: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 2,
    reps_: kTypes_i_ll.p() as *const ValueType,
});

pub static kSig_i_lll: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 3,
    reps_: kTypes_i_lll.p() as *const ValueType,
});

pub static kSig_i_qq: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 2,
    reps_: kTypes_i_qq.p() as *const ValueType,
});

pub static kSig_i_s: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_i_s.p() as *const ValueType,
});

pub static kSig_i_v: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 0,
    reps_: kTypes_i_v.p() as *const ValueType,
});

pub static kSig_l_d: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_l_d.p() as *const ValueType,
});

pub static kSig_l_f: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_l_f.p() as *const ValueType,
});

pub static kSig_l_i: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_l_i.p() as *const ValueType,
});

pub static kSig_l_il: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 2,
    reps_: kTypes_l_il.p() as *const ValueType,
});

pub static kSig_l_ill: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 3,
    reps_: kTypes_l_ill.p() as *const ValueType,
});

pub static kSig_l_l: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_l_l.p() as *const ValueType,
});

pub static kSig_l_ll: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 2,
    reps_: kTypes_l_ll.p() as *const ValueType,
});

pub static kSig_l_lll: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 3,
    reps_: kTypes_l_lll.p() as *const ValueType,
});

pub static kSig_s_d: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_s_d.p() as *const ValueType,
});

pub static kSig_s_f: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_s_f.p() as *const ValueType,
});

pub static kSig_s_i: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_s_i.p() as *const ValueType,
});

pub static kSig_s_is: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 2,
    reps_: kTypes_s_is.p() as *const ValueType,
});

pub static kSig_s_l: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_s_l.p() as *const ValueType,
});

pub static kSig_s_s: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 1,
    reps_: kTypes_s_s.p() as *const ValueType,
});

pub static kSig_s_si: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 2,
    reps_: kTypes_s_si.p() as *const ValueType,
});

pub static kSig_s_ss: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 2,
    reps_: kTypes_s_ss.p() as *const ValueType,
});

pub static kSig_s_sss: rt::Const<Signature<ValueType>> = rt::Const::new(Signature::<ValueType> {
    return_count_: 1,
    parameter_count_: 3,
    reps_: kTypes_s_sss.p() as *const ValueType,
});

pub static kSig_v_i: rt::Const<Signature<ValueType>> = rt::Const::new(unsafe {
    Signature::<ValueType> { return_count_: 0, parameter_count_: 1, reps_: (kTypes_v_i.p() as *const ValueType).add(1) }
});

pub static kSig_v_id: rt::Const<Signature<ValueType>> = rt::Const::new(unsafe {
    Signature::<ValueType> {
        return_count_: 0,
        parameter_count_: 2,
        reps_: (kTypes_v_id.p() as *const ValueType).add(1),
    }
});

pub static kSig_v_if: rt::Const<Signature<ValueType>> = rt::Const::new(unsafe {
    Signature::<ValueType> {
        return_count_: 0,
        parameter_count_: 2,
        reps_: (kTypes_v_if.p() as *const ValueType).add(1),
    }
});

pub static kSig_v_ii: rt::Const<Signature<ValueType>> = rt::Const::new(unsafe {
    Signature::<ValueType> {
        return_count_: 0,
        parameter_count_: 2,
        reps_: (kTypes_v_ii.p() as *const ValueType).add(1),
    }
});

pub static kSig_v_iii: rt::Const<Signature<ValueType>> = rt::Const::new(unsafe {
    Signature::<ValueType> {
        return_count_: 0,
        parameter_count_: 3,
        reps_: (kTypes_v_iii.p() as *const ValueType).add(1),
    }
});

pub static kSig_v_il: rt::Const<Signature<ValueType>> = rt::Const::new(unsafe {
    Signature::<ValueType> {
        return_count_: 0,
        parameter_count_: 2,
        reps_: (kTypes_v_il.p() as *const ValueType).add(1),
    }
});

pub static kSig_v_is: rt::Const<Signature<ValueType>> = rt::Const::new(unsafe {
    Signature::<ValueType> {
        return_count_: 0,
        parameter_count_: 2,
        reps_: (kTypes_v_is.p() as *const ValueType).add(1),
    }
});

pub static kSig_v_li: rt::Const<Signature<ValueType>> = rt::Const::new(unsafe {
    Signature::<ValueType> {
        return_count_: 0,
        parameter_count_: 2,
        reps_: (kTypes_v_li.p() as *const ValueType).add(1),
    }
});

pub static kSig_v_ll: rt::Const<Signature<ValueType>> = rt::Const::new(unsafe {
    Signature::<ValueType> {
        return_count_: 0,
        parameter_count_: 2,
        reps_: (kTypes_v_ll.p() as *const ValueType).add(1),
    }
});

pub static kSig_v_v: rt::Const<Signature<ValueType>> = rt::Const::new(unsafe {
    Signature::<ValueType> { return_count_: 0, parameter_count_: 0, reps_: (kTypes_v_v.p() as *const ValueType).add(1) }
});

pub static kTypes_d_d: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
]);

pub static kTypes_d_dd: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
]);

pub static kTypes_d_f: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
]);

pub static kTypes_d_i: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
]);

pub static kTypes_d_id: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
]);

pub static kTypes_d_l: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
]);

pub static kTypes_f_d: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
]);

pub static kTypes_f_f: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
]);

pub static kTypes_f_ff: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
]);

pub static kTypes_f_i: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
]);

pub static kTypes_f_if: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
]);

pub static kTypes_f_l: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
]);

pub static kTypes_i_a: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 5653 } },
]);

pub static kTypes_i_ci: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 5189 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
]);

pub static kTypes_i_d: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
]);

pub static kTypes_i_dd: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
]);

pub static kTypes_i_f: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
]);

pub static kTypes_i_ff: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
]);

pub static kTypes_i_i: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
]);

pub static kTypes_i_ii: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
]);

pub static kTypes_i_iii: rt::Const<[ValueType; 4]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
]);

pub static kTypes_i_iil: rt::Const<[ValueType; 4]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
]);

pub static kTypes_i_ill: rt::Const<[ValueType; 4]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
]);

pub static kTypes_i_l: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
]);

pub static kTypes_i_li: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
]);

pub static kTypes_i_lii: rt::Const<[ValueType; 4]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
]);

pub static kTypes_i_lil: rt::Const<[ValueType; 4]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
]);

pub static kTypes_i_ll: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
]);

pub static kTypes_i_lll: rt::Const<[ValueType; 4]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
]);

pub static kTypes_i_qq: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 8213 } },
    ValueType { base: ValueTypeBase { bit_field_: 8213 } },
]);

pub static kTypes_i_s: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
]);

pub static kTypes_i_v: rt::Const<[ValueType; 1]> =
    rt::Const::new([ValueType { base: ValueTypeBase { bit_field_: 11808 } }]);

pub static kTypes_l_d: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
]);

pub static kTypes_l_f: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
]);

pub static kTypes_l_i: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
]);

pub static kTypes_l_il: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
]);

pub static kTypes_l_ill: rt::Const<[ValueType; 4]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
]);

pub static kTypes_l_l: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
]);

pub static kTypes_l_ll: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
]);

pub static kTypes_l_lll: rt::Const<[ValueType; 4]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
]);

pub static kTypes_s_d: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
]);

pub static kTypes_s_f: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
]);

pub static kTypes_s_i: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
]);

pub static kTypes_s_is: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
]);

pub static kTypes_s_l: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
]);

pub static kTypes_s_s: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
]);

pub static kTypes_s_si: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
]);

pub static kTypes_s_ss: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
]);

pub static kTypes_s_sss: rt::Const<[ValueType; 4]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
]);

pub static kTypes_v_i: rt::Const<[ValueType; 2]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 2 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
]);

pub static kTypes_v_id: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 2 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 13344 } },
]);

pub static kTypes_v_if: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 2 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 12832 } },
]);

pub static kTypes_v_ii: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 2 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
]);

pub static kTypes_v_iii: rt::Const<[ValueType; 4]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 2 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
]);

pub static kTypes_v_il: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 2 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
]);

pub static kTypes_v_is: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 2 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
    ValueType { base: ValueTypeBase { bit_field_: 13856 } },
]);

pub static kTypes_v_li: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 2 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 11808 } },
]);

pub static kTypes_v_ll: rt::Const<[ValueType; 3]> = rt::Const::new([
    ValueType { base: ValueTypeBase { bit_field_: 2 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
    ValueType { base: ValueTypeBase { bit_field_: 12320 } },
]);

pub static kTypes_v_v: rt::Const<[ValueType; 1]> =
    rt::Const::new([ValueType { base: ValueTypeBase { bit_field_: 2 } }]);

pub static kCachedSigs: rt::Const<[*const Signature<ValueType>; 60]> = rt::Const::new([
    std::ptr::null::<Signature<ValueType>>(),
    kSig_s_s.p(),
    kSig_s_f.p(),
    kSig_s_d.p(),
    kSig_s_ss.p(),
    kSig_s_i.p(),
    kSig_s_l.p(),
    kSig_s_si.p(),
    kSig_i_s.p(),
    kSig_v_is.p(),
    kSig_s_sss.p(),
    kSig_s_is.p(),
    kSig_d_d.p(),
    kSig_d_dd.p(),
    kSig_d_f.p(),
    kSig_d_i.p(),
    kSig_d_id.p(),
    kSig_d_l.p(),
    kSig_f_d.p(),
    kSig_f_f.p(),
    kSig_f_ff.p(),
    kSig_f_i.p(),
    kSig_f_if.p(),
    kSig_f_l.p(),
    kSig_i_a.p(),
    kSig_i_ci.p(),
    kSig_i_d.p(),
    kSig_i_dd.p(),
    kSig_i_f.p(),
    kSig_i_ff.p(),
    kSig_i_i.p(),
    kSig_i_ii.p(),
    kSig_i_iii.p(),
    kSig_i_iil.p(),
    kSig_i_ill.p(),
    kSig_i_l.p(),
    kSig_i_li.p(),
    kSig_i_lii.p(),
    kSig_i_lil.p(),
    kSig_i_lll.p(),
    kSig_i_ll.p(),
    kSig_i_qq.p(),
    kSig_i_v.p(),
    kSig_l_d.p(),
    kSig_l_f.p(),
    kSig_l_i.p(),
    kSig_l_il.p(),
    kSig_l_ill.p(),
    kSig_l_l.p(),
    kSig_l_ll.p(),
    kSig_l_lll.p(),
    kSig_v_id.p(),
    kSig_v_if.p(),
    kSig_v_i.p(),
    kSig_v_ii.p(),
    kSig_v_iii.p(),
    kSig_v_il.p(),
    kSig_v_li.p(),
    kSig_v_ll.p(),
    kSig_v_v.p(),
]);

pub static kShortSigTable: rt::Const<__Cr_array_b7f31<u8, 256>> = rt::Const::new(__Cr_array_b7f31::<u8, 256> {
    __elems_: [
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_i_i,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_l,
        kSigEnum_i_ll,
        kSigEnum_i_ll,
        kSigEnum_i_ll,
        kSigEnum_i_ll,
        kSigEnum_i_ll,
        kSigEnum_i_ll,
        kSigEnum_i_ll,
        kSigEnum_i_ll,
        kSigEnum_i_ll,
        kSigEnum_i_ll,
        kSigEnum_i_ff,
        kSigEnum_i_ff,
        kSigEnum_i_ff,
        kSigEnum_i_ff,
        kSigEnum_i_ff,
        kSigEnum_i_ff,
        kSigEnum_i_dd,
        kSigEnum_i_dd,
        kSigEnum_i_dd,
        kSigEnum_i_dd,
        kSigEnum_i_dd,
        kSigEnum_i_dd,
        kSigEnum_i_i,
        kSigEnum_i_i,
        kSigEnum_i_i,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_i_ii,
        kSigEnum_l_l,
        kSigEnum_l_l,
        kSigEnum_l_l,
        kSigEnum_l_ll,
        kSigEnum_l_ll,
        kSigEnum_l_ll,
        kSigEnum_l_ll,
        kSigEnum_l_ll,
        kSigEnum_l_ll,
        kSigEnum_l_ll,
        kSigEnum_l_ll,
        kSigEnum_l_ll,
        kSigEnum_l_ll,
        kSigEnum_l_ll,
        kSigEnum_l_ll,
        kSigEnum_l_ll,
        kSigEnum_l_ll,
        kSigEnum_l_ll,
        kSigEnum_f_f,
        kSigEnum_f_f,
        kSigEnum_f_f,
        kSigEnum_f_f,
        kSigEnum_f_f,
        kSigEnum_f_f,
        kSigEnum_f_f,
        kSigEnum_f_ff,
        kSigEnum_f_ff,
        kSigEnum_f_ff,
        kSigEnum_f_ff,
        kSigEnum_f_ff,
        kSigEnum_f_ff,
        kSigEnum_f_ff,
        kSigEnum_d_d,
        kSigEnum_d_d,
        kSigEnum_d_d,
        kSigEnum_d_d,
        kSigEnum_d_d,
        kSigEnum_d_d,
        kSigEnum_d_d,
        kSigEnum_d_dd,
        kSigEnum_d_dd,
        kSigEnum_d_dd,
        kSigEnum_d_dd,
        kSigEnum_d_dd,
        kSigEnum_d_dd,
        kSigEnum_d_dd,
        kSigEnum_i_l,
        kSigEnum_i_f,
        kSigEnum_i_f,
        kSigEnum_i_d,
        kSigEnum_i_d,
        kSigEnum_l_i,
        kSigEnum_l_i,
        kSigEnum_l_f,
        kSigEnum_l_f,
        kSigEnum_l_d,
        kSigEnum_l_d,
        kSigEnum_f_i,
        kSigEnum_f_i,
        kSigEnum_f_l,
        kSigEnum_f_l,
        kSigEnum_f_d,
        kSigEnum_d_i,
        kSigEnum_d_i,
        kSigEnum_d_l,
        kSigEnum_d_l,
        kSigEnum_d_f,
        kSigEnum_i_f,
        kSigEnum_l_d,
        kSigEnum_f_i,
        kSigEnum_d_l,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
    ],
});

pub static kSimdExprSigTable: rt::Const<__Cr_array_b7f31<u8, 256>> = rt::Const::new(__Cr_array_b7f31::<u8, 256> {
    __elems_: [
        kSigEnum_s_i,
        kSigEnum_s_i,
        kSigEnum_s_i,
        kSigEnum_s_i,
        kSigEnum_s_i,
        kSigEnum_s_i,
        kSigEnum_s_i,
        kSigEnum_s_i,
        kSigEnum_s_i,
        kSigEnum_s_i,
        kSigEnum_s_i,
        kSigEnum_v_is,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_s_ss,
        kSigEnum_s_i,
        kSigEnum_s_i,
        kSigEnum_s_i,
        kSigEnum_s_l,
        kSigEnum_s_f,
        kSigEnum_s_d,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_s,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_sss,
        kSigEnum_i_s,
        kSigEnum_s_is,
        kSigEnum_s_is,
        kSigEnum_s_is,
        kSigEnum_s_is,
        kSigEnum_v_is,
        kSigEnum_v_is,
        kSigEnum_v_is,
        kSigEnum_v_is,
        kSigEnum_s_i,
        kSigEnum_s_i,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_i_s,
        kSigEnum_i_s,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_si,
        kSigEnum_s_si,
        kSigEnum_s_si,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_s,
        kSigEnum_s_ss,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_ss,
        kSigEnum_i_s,
        kSigEnum_i_s,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_si,
        kSigEnum_s_si,
        kSigEnum_s_si,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_s,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_None,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_None,
        kSigEnum_i_s,
        kSigEnum_i_s,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_si,
        kSigEnum_s_si,
        kSigEnum_s_si,
        kSigEnum_s_ss,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_s_ss,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_None,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_None,
        kSigEnum_i_s,
        kSigEnum_i_s,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_si,
        kSigEnum_s_si,
        kSigEnum_s_si,
        kSigEnum_s_ss,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_s_ss,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_None,
        kSigEnum_s_s,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_None,
        kSigEnum_s_s,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_ss,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_s,
        kSigEnum_s_s,
    ],
});

pub static kRelaxedSimdExprSigTable: rt::Const<__Cr_array_b7f31<u8, 256>> =
    rt::Const::new(__Cr_array_b7f31::<u8, 256> {
        __elems_: [
            kSigEnum_s_ss,
            kSigEnum_s_s,
            kSigEnum_s_s,
            kSigEnum_s_s,
            kSigEnum_s_s,
            kSigEnum_s_sss,
            kSigEnum_s_sss,
            kSigEnum_s_sss,
            kSigEnum_s_sss,
            kSigEnum_s_sss,
            kSigEnum_s_sss,
            kSigEnum_s_sss,
            kSigEnum_s_sss,
            kSigEnum_s_ss,
            kSigEnum_s_ss,
            kSigEnum_s_ss,
            kSigEnum_s_ss,
            kSigEnum_s_ss,
            kSigEnum_s_ss,
            kSigEnum_s_sss,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_s_f,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_s_s,
            kSigEnum_s_s,
            kSigEnum_s_s,
            kSigEnum_s_s,
            kSigEnum_s_s,
            kSigEnum_s_s,
            kSigEnum_s_s,
            kSigEnum_s_ss,
            kSigEnum_s_ss,
            kSigEnum_s_ss,
            kSigEnum_s_ss,
            kSigEnum_s_ss,
            kSigEnum_s_ss,
            kSigEnum_s_ss,
            kSigEnum_s_ss,
            kSigEnum_s_ss,
            kSigEnum_s_ss,
            kSigEnum_s_ss,
            kSigEnum_s_ss,
            kSigEnum_s_ss,
            kSigEnum_s_ss,
            kSigEnum_s_s,
            kSigEnum_s_s,
            kSigEnum_s_s,
            kSigEnum_s_s,
            kSigEnum_s_s,
            kSigEnum_s_s,
            kSigEnum_s_s,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_s_sss,
            kSigEnum_s_sss,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
        ],
    });

pub static kAtomicExprSigTableMem32: rt::Const<__Cr_array_b7f31<u8, 256>> =
    rt::Const::new(__Cr_array_b7f31::<u8, 256> {
        __elems_: [
            kSigEnum_i_ii,
            kSigEnum_i_iil,
            kSigEnum_i_ill,
            kSigEnum_v_v,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_i_i,
            kSigEnum_l_i,
            kSigEnum_i_i,
            kSigEnum_i_i,
            kSigEnum_l_i,
            kSigEnum_l_i,
            kSigEnum_l_i,
            kSigEnum_v_ii,
            kSigEnum_v_il,
            kSigEnum_v_ii,
            kSigEnum_v_ii,
            kSigEnum_v_il,
            kSigEnum_v_il,
            kSigEnum_v_il,
            kSigEnum_i_ii,
            kSigEnum_l_il,
            kSigEnum_i_ii,
            kSigEnum_i_ii,
            kSigEnum_l_il,
            kSigEnum_l_il,
            kSigEnum_l_il,
            kSigEnum_i_ii,
            kSigEnum_l_il,
            kSigEnum_i_ii,
            kSigEnum_i_ii,
            kSigEnum_l_il,
            kSigEnum_l_il,
            kSigEnum_l_il,
            kSigEnum_i_ii,
            kSigEnum_l_il,
            kSigEnum_i_ii,
            kSigEnum_i_ii,
            kSigEnum_l_il,
            kSigEnum_l_il,
            kSigEnum_l_il,
            kSigEnum_i_ii,
            kSigEnum_l_il,
            kSigEnum_i_ii,
            kSigEnum_i_ii,
            kSigEnum_l_il,
            kSigEnum_l_il,
            kSigEnum_l_il,
            kSigEnum_i_ii,
            kSigEnum_l_il,
            kSigEnum_i_ii,
            kSigEnum_i_ii,
            kSigEnum_l_il,
            kSigEnum_l_il,
            kSigEnum_l_il,
            kSigEnum_i_ii,
            kSigEnum_l_il,
            kSigEnum_i_ii,
            kSigEnum_i_ii,
            kSigEnum_l_il,
            kSigEnum_l_il,
            kSigEnum_l_il,
            kSigEnum_i_iii,
            kSigEnum_l_ill,
            kSigEnum_i_iii,
            kSigEnum_i_iii,
            kSigEnum_l_ill,
            kSigEnum_l_ill,
            kSigEnum_l_ill,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
        ],
    });

pub static kAtomicExprSigTableMem64: rt::Const<__Cr_array_b7f31<u8, 256>> =
    rt::Const::new(__Cr_array_b7f31::<u8, 256> {
        __elems_: [
            kSigEnum_i_li,
            kSigEnum_i_lil,
            kSigEnum_i_lll,
            kSigEnum_v_v,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_i_l,
            kSigEnum_l_l,
            kSigEnum_i_l,
            kSigEnum_i_l,
            kSigEnum_l_l,
            kSigEnum_l_l,
            kSigEnum_l_l,
            kSigEnum_v_li,
            kSigEnum_v_ll,
            kSigEnum_v_li,
            kSigEnum_v_li,
            kSigEnum_v_ll,
            kSigEnum_v_ll,
            kSigEnum_v_ll,
            kSigEnum_i_li,
            kSigEnum_l_ll,
            kSigEnum_i_li,
            kSigEnum_i_li,
            kSigEnum_l_ll,
            kSigEnum_l_ll,
            kSigEnum_l_ll,
            kSigEnum_i_li,
            kSigEnum_l_ll,
            kSigEnum_i_li,
            kSigEnum_i_li,
            kSigEnum_l_ll,
            kSigEnum_l_ll,
            kSigEnum_l_ll,
            kSigEnum_i_li,
            kSigEnum_l_ll,
            kSigEnum_i_li,
            kSigEnum_i_li,
            kSigEnum_l_ll,
            kSigEnum_l_ll,
            kSigEnum_l_ll,
            kSigEnum_i_li,
            kSigEnum_l_ll,
            kSigEnum_i_li,
            kSigEnum_i_li,
            kSigEnum_l_ll,
            kSigEnum_l_ll,
            kSigEnum_l_ll,
            kSigEnum_i_li,
            kSigEnum_l_ll,
            kSigEnum_i_li,
            kSigEnum_i_li,
            kSigEnum_l_ll,
            kSigEnum_l_ll,
            kSigEnum_l_ll,
            kSigEnum_i_li,
            kSigEnum_l_ll,
            kSigEnum_i_li,
            kSigEnum_i_li,
            kSigEnum_l_ll,
            kSigEnum_l_ll,
            kSigEnum_l_ll,
            kSigEnum_i_lii,
            kSigEnum_l_lll,
            kSigEnum_i_lii,
            kSigEnum_i_lii,
            kSigEnum_l_lll,
            kSigEnum_l_lll,
            kSigEnum_l_lll,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
            kSigEnum_None,
        ],
    });

pub static kNumericExprSigTable: rt::Const<__Cr_array_b7f31<u8, 256>> = rt::Const::new(__Cr_array_b7f31::<u8, 256> {
    __elems_: [
        kSigEnum_i_f,
        kSigEnum_i_f,
        kSigEnum_i_d,
        kSigEnum_i_d,
        kSigEnum_l_f,
        kSigEnum_l_f,
        kSigEnum_l_d,
        kSigEnum_l_d,
        kSigEnum_None,
        kSigEnum_v_v,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_v_iii,
        kSigEnum_v_v,
        kSigEnum_v_iii,
        kSigEnum_None,
        kSigEnum_i_v,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
        kSigEnum_None,
    ],
});

impl WasmOpcodes {
    #[inline]
    pub unsafe fn Signature(opcode: WasmOpcode) -> *const Signature<ValueType> {
        match Self::ExtractPrefix(opcode) as WasmOpcode {
            0 => *(kCachedSigs.p() as *const *const Signature<ValueType>)
                .offset(*__Cr_array_b7f31::<u8, 256>::op_index_const(kShortSigTable.p(), opcode as usize) as isize),
            kSimdPrefix => {
                // Handle SIMD MVP opcodes (in [0xfd00, 0xfdff]).
                if opcode as i32 <= 0xfdff {
                    return *(kCachedSigs.p() as *const *const Signature<ValueType>).offset(
                        *__Cr_array_b7f31::<u8, 256>::op_index_const(
                            kSimdExprSigTable.p(),
                            (opcode & 0xff) as i32 as usize,
                        ) as isize,
                    );
                }
                // Handle relaxed SIMD opcodes (in [0xfd100, 0xfd1ff]).
                if Self::IsRelaxedSimdOpcode(opcode) {
                    return *(kCachedSigs.p() as *const *const Signature<ValueType>).offset(
                        *__Cr_array_b7f31::<u8, 256>::op_index_const(
                            kRelaxedSimdExprSigTable.p(),
                            (opcode & 0xff) as i32 as usize,
                        ) as isize,
                    );
                }
                std::ptr::null::<Signature<ValueType>>()
            }
            kNumericPrefix => *(kCachedSigs.p() as *const *const Signature<ValueType>).offset(
                *__Cr_array_b7f31::<u8, 256>::op_index_const(kNumericExprSigTable.p(), (opcode & 0xff) as i32 as usize)
                    as isize,
            ),
            _ => {
                // invalid prefix.
                rt::fatal!(V8_Fatal, c"unreachable code")
            }
        }
    }

    #[inline]
    pub unsafe fn SignatureForAtomicOp(opcode: WasmOpcode, is_memory64: bool) -> *const Signature<ValueType> {
        if is_memory64 {
            *(kCachedSigs.p() as *const *const Signature<ValueType>).offset(
                *__Cr_array_b7f31::<u8, 256>::op_index_const(
                    kAtomicExprSigTableMem64.p(),
                    (opcode & 0xff) as i32 as usize,
                ) as isize,
            )
        } else {
            *(kCachedSigs.p() as *const *const Signature<ValueType>).offset(
                *__Cr_array_b7f31::<u8, 256>::op_index_const(
                    kAtomicExprSigTableMem32.p(),
                    (opcode & 0xff) as i32 as usize,
                ) as isize,
            )
        }
    }
}

pub unsafe fn op_shl(os: *mut ostream, sig: *const Signature<ValueType>) -> *mut ostream {
    if Signature::<ValueType>::return_count(sig) == 0 {
        op_shl_char_traits_i8_i8_ptr(os, c"v".as_ptr());
    }
    let range_1 = Signature::<ValueType>::returns(sig);
    for ret_ in rt::values(range_1.begin(), range_1.end()) {
        op_shl_char_traits_i8(os, ret_.base.short_name());
    }
    op_shl_char_traits_i8_i8_ptr(os, c"_".as_ptr());
    if Signature::<ValueType>::parameter_count(sig) == 0 {
        op_shl_char_traits_i8_i8_ptr(os, c"v".as_ptr());
    }
    let range_2 = Signature::<ValueType>::parameters(sig);
    for param in rt::values(range_2.begin(), range_2.end()) {
        op_shl_char_traits_i8(os, param.base.short_name());
    }
    os
}

pub unsafe fn IsJSCompatibleSignature(sig: *const CanonicalSig) -> bool {
    let range_1 = Signature::<CanonicalValueType>::all(sig as *const Signature<CanonicalValueType>);
    for type_ in rt::values(range_1.begin(), range_1.end()) {
        if kWasmS128.op_eq_CanonicalValueType(type_) {
            return false;
        }
        if type_.base.is_ref() && !type_.base.has_index() {
            match type_.base.generic_kind() {
                generic_kind::kStringViewWtf8
                | generic_kind::kStringViewWtf16
                | generic_kind::kStringViewIter
                | generic_kind::kExn
                | generic_kind::kNoExn
                | generic_kind::kCont
                | generic_kind::kNoCont
                | generic_kind::kWaitqueue
                | generic_kind::kNoWaitqueue => return false,
                _ => {}
            }
        } else if type_.base.has_index() && type_.base.ref_type_kind() == ref_type_kind::kCont {
            return false;
        }
    }
    true
}

/// Prefixed opcodes are encoded as 1 prefix byte, followed by LEB encoded
/// opcode bytes. We internally encode them as {WasmOpcode} as follows:
/// 1) non-prefixed opcodes use the opcode itself as {WasmOpcode} enum value;
/// 2) prefixed opcodes in [0, 0xff] use {(prefix << 8) | opcode};
/// 3) prefixed opcodes in [0x100, 0xfff] use {(prefix << 12) | opcode} (this is
///    only used for relaxed simd so far).
///
/// This encoding is bijective (i.e. a one-to-one mapping in both directions).
/// The used opcode ranges are:
/// 1) [0, 0xff]  ->  no prefix, 8 bits opcode
/// 2) [0xfb00, 0xfe00]  ->  prefix shifted by 8 bits, and 8 bits opcode
/// 3) [0xfd100, 0xfdfff]  ->  prefix shifted by 12 bits, and 12 bits opcode
///                            (only [0xfd100, 0xfd1ff] used so far)
///
/// This allows to compute back the prefix and the non-prefixed opcode from each
/// WasmOpcode, see {WasmOpcodes::ExtractPrefix} and
/// {ExtractPrefixedOpcodeBytes} (for testing).
pub type WasmOpcode = u32;
pub const kExprUnreachable: WasmOpcode = 0;
pub const kExprNop: WasmOpcode = 1;
pub const kExprBlock: WasmOpcode = 2;
pub const kExprLoop: WasmOpcode = 3;
pub const kExprIf: WasmOpcode = 4;
pub const kExprElse: WasmOpcode = 5;
pub const kExprTry: WasmOpcode = 6;
pub const kExprCatch: WasmOpcode = 7;
pub const kExprThrow: WasmOpcode = 8;
pub const kExprRethrow: WasmOpcode = 9;
pub const kExprTryTable: WasmOpcode = 0x1f;
pub const kExprThrowRef: WasmOpcode = 0x0a;
pub const kExprEnd: WasmOpcode = 0x0b;
pub const kExprBr: WasmOpcode = 0x0c;
pub const kExprBrIf: WasmOpcode = 0x0d;
pub const kExprBrTable: WasmOpcode = 0x0e;
pub const kExprReturn: WasmOpcode = 0x0f;
pub const kExprDelegate: WasmOpcode = 0x18;
pub const kExprCatchAll: WasmOpcode = 0x19;
pub const kExprBrOnNull: WasmOpcode = 0xd5;
pub const kExprBrOnNonNull: WasmOpcode = 0xd6;
pub const kExprNopForTestingUnsupportedInLiftoff: WasmOpcode = 0x16;
pub const kExprCallFunction: WasmOpcode = 0x10;
pub const kExprCallIndirect: WasmOpcode = 0x11;
pub const kExprReturnCall: WasmOpcode = 0x12;
pub const kExprReturnCallIndirect: WasmOpcode = 0x13;
pub const kExprCallRef: WasmOpcode = 0x14;
pub const kExprReturnCallRef: WasmOpcode = 0x15;
pub const kExprDrop: WasmOpcode = 0x1a;
pub const kExprSelect: WasmOpcode = 0x1b;
pub const kExprSelectWithType: WasmOpcode = 0x1c;
pub const kExprLocalGet: WasmOpcode = 0x20;
pub const kExprLocalSet: WasmOpcode = 0x21;
pub const kExprLocalTee: WasmOpcode = 0x22;
pub const kExprGlobalGet: WasmOpcode = 0x23;
pub const kExprGlobalSet: WasmOpcode = 0x24;
pub const kExprTableGet: WasmOpcode = 0x25;
pub const kExprTableSet: WasmOpcode = 0x26;
pub const kExprI32Const: WasmOpcode = 0x41;
pub const kExprI64Const: WasmOpcode = 0x42;
pub const kExprF32Const: WasmOpcode = 0x43;
pub const kExprF64Const: WasmOpcode = 0x44;
pub const kExprRefNull: WasmOpcode = 0xd0;
pub const kExprRefIsNull: WasmOpcode = 0xd1;
pub const kExprRefFunc: WasmOpcode = 0xd2;
pub const kExprRefAsNonNull: WasmOpcode = 0xd4;
pub const kExprRefEq: WasmOpcode = 0xd3;
pub const kExprI32Add: WasmOpcode = 0x6a;
pub const kExprI32Sub: WasmOpcode = 0x6b;
pub const kExprI32Mul: WasmOpcode = 0x6c;
pub const kExprI64Add: WasmOpcode = 0x7c;
pub const kExprI64Sub: WasmOpcode = 0x7d;
pub const kExprI64Mul: WasmOpcode = 0x7e;
pub const kExprI32Eqz: WasmOpcode = 0x45;
pub const kExprI32Eq: WasmOpcode = 0x46;
pub const kExprI32Ne: WasmOpcode = 0x47;
pub const kExprI32LtS: WasmOpcode = 0x48;
pub const kExprI32LtU: WasmOpcode = 0x49;
pub const kExprI32GtS: WasmOpcode = 0x4a;
pub const kExprI32GtU: WasmOpcode = 0x4b;
pub const kExprI32LeS: WasmOpcode = 0x4c;
pub const kExprI32LeU: WasmOpcode = 0x4d;
pub const kExprI32GeS: WasmOpcode = 0x4e;
pub const kExprI32GeU: WasmOpcode = 0x4f;
pub const kExprI64Eqz: WasmOpcode = 0x50;
pub const kExprI64Eq: WasmOpcode = 0x51;
pub const kExprI64Ne: WasmOpcode = 0x52;
pub const kExprI64LtS: WasmOpcode = 0x53;
pub const kExprI64LtU: WasmOpcode = 0x54;
pub const kExprI64GtS: WasmOpcode = 0x55;
pub const kExprI64GtU: WasmOpcode = 0x56;
pub const kExprI64LeS: WasmOpcode = 0x57;
pub const kExprI64LeU: WasmOpcode = 0x58;
pub const kExprI64GeS: WasmOpcode = 0x59;
pub const kExprI64GeU: WasmOpcode = 0x5a;
pub const kExprF32Eq: WasmOpcode = 0x5b;
pub const kExprF32Ne: WasmOpcode = 0x5c;
pub const kExprF32Lt: WasmOpcode = 0x5d;
pub const kExprF32Gt: WasmOpcode = 0x5e;
pub const kExprF32Le: WasmOpcode = 0x5f;
pub const kExprF32Ge: WasmOpcode = 0x60;
pub const kExprF64Eq: WasmOpcode = 0x61;
pub const kExprF64Ne: WasmOpcode = 0x62;
pub const kExprF64Lt: WasmOpcode = 0x63;
pub const kExprF64Gt: WasmOpcode = 0x64;
pub const kExprF64Le: WasmOpcode = 0x65;
pub const kExprF64Ge: WasmOpcode = 0x66;
pub const kExprI32Clz: WasmOpcode = 0x67;
pub const kExprI32Ctz: WasmOpcode = 0x68;
pub const kExprI32Popcnt: WasmOpcode = 0x69;
pub const kExprI32DivS: WasmOpcode = 0x6d;
pub const kExprI32DivU: WasmOpcode = 0x6e;
pub const kExprI32RemS: WasmOpcode = 0x6f;
pub const kExprI32RemU: WasmOpcode = 0x70;
pub const kExprI32And: WasmOpcode = 0x71;
pub const kExprI32Ior: WasmOpcode = 0x72;
pub const kExprI32Xor: WasmOpcode = 0x73;
pub const kExprI32Shl: WasmOpcode = 0x74;
pub const kExprI32ShrS: WasmOpcode = 0x75;
pub const kExprI32ShrU: WasmOpcode = 0x76;
pub const kExprI32Rol: WasmOpcode = 0x77;
pub const kExprI32Ror: WasmOpcode = 0x78;
pub const kExprI64Clz: WasmOpcode = 0x79;
pub const kExprI64Ctz: WasmOpcode = 0x7a;
pub const kExprI64Popcnt: WasmOpcode = 0x7b;
pub const kExprI64DivS: WasmOpcode = 0x7f;
pub const kExprI64DivU: WasmOpcode = 0x80;
pub const kExprI64RemS: WasmOpcode = 0x81;
pub const kExprI64RemU: WasmOpcode = 0x82;
pub const kExprI64And: WasmOpcode = 0x83;
pub const kExprI64Ior: WasmOpcode = 0x84;
pub const kExprI64Xor: WasmOpcode = 0x85;
pub const kExprI64Shl: WasmOpcode = 0x86;
pub const kExprI64ShrS: WasmOpcode = 0x87;
pub const kExprI64ShrU: WasmOpcode = 0x88;
pub const kExprI64Rol: WasmOpcode = 0x89;
pub const kExprI64Ror: WasmOpcode = 0x8a;
pub const kExprF32Abs: WasmOpcode = 0x8b;
pub const kExprF32Neg: WasmOpcode = 0x8c;
pub const kExprF32Ceil: WasmOpcode = 0x8d;
pub const kExprF32Floor: WasmOpcode = 0x8e;
pub const kExprF32Trunc: WasmOpcode = 0x8f;
pub const kExprF32NearestInt: WasmOpcode = 0x90;
pub const kExprF32Sqrt: WasmOpcode = 0x91;
pub const kExprF32Add: WasmOpcode = 0x92;
pub const kExprF32Sub: WasmOpcode = 0x93;
pub const kExprF32Mul: WasmOpcode = 0x94;
pub const kExprF32Div: WasmOpcode = 0x95;
pub const kExprF32Min: WasmOpcode = 0x96;
pub const kExprF32Max: WasmOpcode = 0x97;
pub const kExprF32CopySign: WasmOpcode = 0x98;
pub const kExprF64Abs: WasmOpcode = 0x99;
pub const kExprF64Neg: WasmOpcode = 0x9a;
pub const kExprF64Ceil: WasmOpcode = 0x9b;
pub const kExprF64Floor: WasmOpcode = 0x9c;
pub const kExprF64Trunc: WasmOpcode = 0x9d;
pub const kExprF64NearestInt: WasmOpcode = 0x9e;
pub const kExprF64Sqrt: WasmOpcode = 0x9f;
pub const kExprF64Add: WasmOpcode = 0xa0;
pub const kExprF64Sub: WasmOpcode = 0xa1;
pub const kExprF64Mul: WasmOpcode = 0xa2;
pub const kExprF64Div: WasmOpcode = 0xa3;
pub const kExprF64Min: WasmOpcode = 0xa4;
pub const kExprF64Max: WasmOpcode = 0xa5;
pub const kExprF64CopySign: WasmOpcode = 0xa6;
pub const kExprI32ConvertI64: WasmOpcode = 0xa7;
pub const kExprI32SConvertF32: WasmOpcode = 0xa8;
pub const kExprI32UConvertF32: WasmOpcode = 0xa9;
pub const kExprI32SConvertF64: WasmOpcode = 0xaa;
pub const kExprI32UConvertF64: WasmOpcode = 0xab;
pub const kExprI64SConvertI32: WasmOpcode = 0xac;
pub const kExprI64UConvertI32: WasmOpcode = 0xad;
pub const kExprI64SConvertF32: WasmOpcode = 0xae;
pub const kExprI64UConvertF32: WasmOpcode = 0xaf;
pub const kExprI64SConvertF64: WasmOpcode = 0xb0;
pub const kExprI64UConvertF64: WasmOpcode = 0xb1;
pub const kExprF32SConvertI32: WasmOpcode = 0xb2;
pub const kExprF32UConvertI32: WasmOpcode = 0xb3;
pub const kExprF32SConvertI64: WasmOpcode = 0xb4;
pub const kExprF32UConvertI64: WasmOpcode = 0xb5;
pub const kExprF32ConvertF64: WasmOpcode = 0xb6;
pub const kExprF64SConvertI32: WasmOpcode = 0xb7;
pub const kExprF64UConvertI32: WasmOpcode = 0xb8;
pub const kExprF64SConvertI64: WasmOpcode = 0xb9;
pub const kExprF64UConvertI64: WasmOpcode = 0xba;
pub const kExprF64ConvertF32: WasmOpcode = 0xbb;
pub const kExprI32ReinterpretF32: WasmOpcode = 0xbc;
pub const kExprI64ReinterpretF64: WasmOpcode = 0xbd;
pub const kExprF32ReinterpretI32: WasmOpcode = 0xbe;
pub const kExprF64ReinterpretI64: WasmOpcode = 0xbf;
pub const kExprI32StoreMem: WasmOpcode = 0x36;
pub const kExprI64StoreMem: WasmOpcode = 0x37;
pub const kExprF32StoreMem: WasmOpcode = 0x38;
pub const kExprF64StoreMem: WasmOpcode = 0x39;
pub const kExprI32StoreMem8: WasmOpcode = 0x3a;
pub const kExprI32StoreMem16: WasmOpcode = 0x3b;
pub const kExprI64StoreMem8: WasmOpcode = 0x3c;
pub const kExprI64StoreMem16: WasmOpcode = 0x3d;
pub const kExprI64StoreMem32: WasmOpcode = 0x3e;
pub const kExprF32StoreMemF16: WasmOpcode = 0xfc31;
pub const kExprI32LoadMem: WasmOpcode = 0x28;
pub const kExprI64LoadMem: WasmOpcode = 0x29;
pub const kExprF32LoadMem: WasmOpcode = 0x2a;
pub const kExprF64LoadMem: WasmOpcode = 0x2b;
pub const kExprI32LoadMem8S: WasmOpcode = 0x2c;
pub const kExprI32LoadMem8U: WasmOpcode = 0x2d;
pub const kExprI32LoadMem16S: WasmOpcode = 0x2e;
pub const kExprI32LoadMem16U: WasmOpcode = 0x2f;
pub const kExprI64LoadMem8S: WasmOpcode = 0x30;
pub const kExprI64LoadMem8U: WasmOpcode = 0x31;
pub const kExprI64LoadMem16S: WasmOpcode = 0x32;
pub const kExprI64LoadMem16U: WasmOpcode = 0x33;
pub const kExprI64LoadMem32S: WasmOpcode = 0x34;
pub const kExprI64LoadMem32U: WasmOpcode = 0x35;
pub const kExprF32LoadMemF16: WasmOpcode = 0xfc30;
pub const kExprMemorySize: WasmOpcode = 0x3f;
pub const kExprMemoryGrow: WasmOpcode = 0x40;
pub const kExprI8x16Swizzle: WasmOpcode = 0xfd0e;
pub const kExprI8x16Splat: WasmOpcode = 0xfd0f;
pub const kExprI16x8Splat: WasmOpcode = 0xfd10;
pub const kExprI32x4Splat: WasmOpcode = 0xfd11;
pub const kExprI64x2Splat: WasmOpcode = 0xfd12;
pub const kExprF32x4Splat: WasmOpcode = 0xfd13;
pub const kExprF64x2Splat: WasmOpcode = 0xfd14;
pub const kExprI8x16Eq: WasmOpcode = 0xfd23;
pub const kExprI8x16Ne: WasmOpcode = 0xfd24;
pub const kExprI8x16LtS: WasmOpcode = 0xfd25;
pub const kExprI8x16LtU: WasmOpcode = 0xfd26;
pub const kExprI8x16GtS: WasmOpcode = 0xfd27;
pub const kExprI8x16GtU: WasmOpcode = 0xfd28;
pub const kExprI8x16LeS: WasmOpcode = 0xfd29;
pub const kExprI8x16LeU: WasmOpcode = 0xfd2a;
pub const kExprI8x16GeS: WasmOpcode = 0xfd2b;
pub const kExprI8x16GeU: WasmOpcode = 0xfd2c;
pub const kExprI16x8Eq: WasmOpcode = 0xfd2d;
pub const kExprI16x8Ne: WasmOpcode = 0xfd2e;
pub const kExprI16x8LtS: WasmOpcode = 0xfd2f;
pub const kExprI16x8LtU: WasmOpcode = 0xfd30;
pub const kExprI16x8GtS: WasmOpcode = 0xfd31;
pub const kExprI16x8GtU: WasmOpcode = 0xfd32;
pub const kExprI16x8LeS: WasmOpcode = 0xfd33;
pub const kExprI16x8LeU: WasmOpcode = 0xfd34;
pub const kExprI16x8GeS: WasmOpcode = 0xfd35;
pub const kExprI16x8GeU: WasmOpcode = 0xfd36;
pub const kExprI32x4Eq: WasmOpcode = 0xfd37;
pub const kExprI32x4Ne: WasmOpcode = 0xfd38;
pub const kExprI32x4LtS: WasmOpcode = 0xfd39;
pub const kExprI32x4LtU: WasmOpcode = 0xfd3a;
pub const kExprI32x4GtS: WasmOpcode = 0xfd3b;
pub const kExprI32x4GtU: WasmOpcode = 0xfd3c;
pub const kExprI32x4LeS: WasmOpcode = 0xfd3d;
pub const kExprI32x4LeU: WasmOpcode = 0xfd3e;
pub const kExprI32x4GeS: WasmOpcode = 0xfd3f;
pub const kExprI32x4GeU: WasmOpcode = 0xfd40;
pub const kExprF32x4Eq: WasmOpcode = 0xfd41;
pub const kExprF32x4Ne: WasmOpcode = 0xfd42;
pub const kExprF32x4Lt: WasmOpcode = 0xfd43;
pub const kExprF32x4Gt: WasmOpcode = 0xfd44;
pub const kExprF32x4Le: WasmOpcode = 0xfd45;
pub const kExprF32x4Ge: WasmOpcode = 0xfd46;
pub const kExprF64x2Eq: WasmOpcode = 0xfd47;
pub const kExprF64x2Ne: WasmOpcode = 0xfd48;
pub const kExprF64x2Lt: WasmOpcode = 0xfd49;
pub const kExprF64x2Gt: WasmOpcode = 0xfd4a;
pub const kExprF64x2Le: WasmOpcode = 0xfd4b;
pub const kExprF64x2Ge: WasmOpcode = 0xfd4c;
pub const kExprS128Not: WasmOpcode = 0xfd4d;
pub const kExprS128And: WasmOpcode = 0xfd4e;
pub const kExprS128AndNot: WasmOpcode = 0xfd4f;
pub const kExprS128Or: WasmOpcode = 0xfd50;
pub const kExprS128Xor: WasmOpcode = 0xfd51;
pub const kExprS128Select: WasmOpcode = 0xfd52;
pub const kExprV128AnyTrue: WasmOpcode = 0xfd53;
pub const kExprF32x4DemoteF64x2Zero: WasmOpcode = 0xfd5e;
pub const kExprF64x2PromoteLowF32x4: WasmOpcode = 0xfd5f;
pub const kExprI8x16Abs: WasmOpcode = 0xfd60;
pub const kExprI8x16Neg: WasmOpcode = 0xfd61;
pub const kExprI8x16Popcnt: WasmOpcode = 0xfd62;
pub const kExprI8x16AllTrue: WasmOpcode = 0xfd63;
pub const kExprI8x16BitMask: WasmOpcode = 0xfd64;
pub const kExprI8x16SConvertI16x8: WasmOpcode = 0xfd65;
pub const kExprI8x16UConvertI16x8: WasmOpcode = 0xfd66;
pub const kExprF32x4Ceil: WasmOpcode = 0xfd67;
pub const kExprF32x4Floor: WasmOpcode = 0xfd68;
pub const kExprF32x4Trunc: WasmOpcode = 0xfd69;
pub const kExprF32x4NearestInt: WasmOpcode = 0xfd6a;
pub const kExprI8x16Shl: WasmOpcode = 0xfd6b;
pub const kExprI8x16ShrS: WasmOpcode = 0xfd6c;
pub const kExprI8x16ShrU: WasmOpcode = 0xfd6d;
pub const kExprI8x16Add: WasmOpcode = 0xfd6e;
pub const kExprI8x16AddSatS: WasmOpcode = 0xfd6f;
pub const kExprI8x16AddSatU: WasmOpcode = 0xfd70;
pub const kExprI8x16Sub: WasmOpcode = 0xfd71;
pub const kExprI8x16SubSatS: WasmOpcode = 0xfd72;
pub const kExprI8x16SubSatU: WasmOpcode = 0xfd73;
pub const kExprF64x2Ceil: WasmOpcode = 0xfd74;
pub const kExprF64x2Floor: WasmOpcode = 0xfd75;
pub const kExprI8x16MinS: WasmOpcode = 0xfd76;
pub const kExprI8x16MinU: WasmOpcode = 0xfd77;
pub const kExprI8x16MaxS: WasmOpcode = 0xfd78;
pub const kExprI8x16MaxU: WasmOpcode = 0xfd79;
pub const kExprF64x2Trunc: WasmOpcode = 0xfd7a;
pub const kExprI8x16RoundingAverageU: WasmOpcode = 0xfd7b;
pub const kExprI16x8ExtAddPairwiseI8x16S: WasmOpcode = 0xfd7c;
pub const kExprI16x8ExtAddPairwiseI8x16U: WasmOpcode = 0xfd7d;
pub const kExprI32x4ExtAddPairwiseI16x8S: WasmOpcode = 0xfd7e;
pub const kExprI32x4ExtAddPairwiseI16x8U: WasmOpcode = 0xfd7f;
pub const kExprI16x8Abs: WasmOpcode = 0xfd80;
pub const kExprI16x8Neg: WasmOpcode = 0xfd81;
pub const kExprI16x8Q15MulRSatS: WasmOpcode = 0xfd82;
pub const kExprI16x8AllTrue: WasmOpcode = 0xfd83;
pub const kExprI16x8BitMask: WasmOpcode = 0xfd84;
pub const kExprI16x8SConvertI32x4: WasmOpcode = 0xfd85;
pub const kExprI16x8UConvertI32x4: WasmOpcode = 0xfd86;
pub const kExprI16x8SConvertI8x16Low: WasmOpcode = 0xfd87;
pub const kExprI16x8SConvertI8x16High: WasmOpcode = 0xfd88;
pub const kExprI16x8UConvertI8x16Low: WasmOpcode = 0xfd89;
pub const kExprI16x8UConvertI8x16High: WasmOpcode = 0xfd8a;
pub const kExprI16x8Shl: WasmOpcode = 0xfd8b;
pub const kExprI16x8ShrS: WasmOpcode = 0xfd8c;
pub const kExprI16x8ShrU: WasmOpcode = 0xfd8d;
pub const kExprI16x8Add: WasmOpcode = 0xfd8e;
pub const kExprI16x8AddSatS: WasmOpcode = 0xfd8f;
pub const kExprI16x8AddSatU: WasmOpcode = 0xfd90;
pub const kExprI16x8Sub: WasmOpcode = 0xfd91;
pub const kExprI16x8SubSatS: WasmOpcode = 0xfd92;
pub const kExprI16x8SubSatU: WasmOpcode = 0xfd93;
pub const kExprF64x2NearestInt: WasmOpcode = 0xfd94;
pub const kExprI16x8Mul: WasmOpcode = 0xfd95;
pub const kExprI16x8MinS: WasmOpcode = 0xfd96;
pub const kExprI16x8MinU: WasmOpcode = 0xfd97;
pub const kExprI16x8MaxS: WasmOpcode = 0xfd98;
pub const kExprI16x8MaxU: WasmOpcode = 0xfd99;
pub const kExprI16x8RoundingAverageU: WasmOpcode = 0xfd9b;
pub const kExprI16x8ExtMulLowI8x16S: WasmOpcode = 0xfd9c;
pub const kExprI16x8ExtMulHighI8x16S: WasmOpcode = 0xfd9d;
pub const kExprI16x8ExtMulLowI8x16U: WasmOpcode = 0xfd9e;
pub const kExprI16x8ExtMulHighI8x16U: WasmOpcode = 0xfd9f;
pub const kExprI32x4Abs: WasmOpcode = 0xfda0;
pub const kExprI32x4Neg: WasmOpcode = 0xfda1;
pub const kExprI32x4AllTrue: WasmOpcode = 0xfda3;
pub const kExprI32x4BitMask: WasmOpcode = 0xfda4;
pub const kExprI32x4SConvertI16x8Low: WasmOpcode = 0xfda7;
pub const kExprI32x4SConvertI16x8High: WasmOpcode = 0xfda8;
pub const kExprI32x4UConvertI16x8Low: WasmOpcode = 0xfda9;
pub const kExprI32x4UConvertI16x8High: WasmOpcode = 0xfdaa;
pub const kExprI32x4Shl: WasmOpcode = 0xfdab;
pub const kExprI32x4ShrS: WasmOpcode = 0xfdac;
pub const kExprI32x4ShrU: WasmOpcode = 0xfdad;
pub const kExprI32x4Add: WasmOpcode = 0xfdae;
pub const kExprI32x4Sub: WasmOpcode = 0xfdb1;
pub const kExprI32x4Mul: WasmOpcode = 0xfdb5;
pub const kExprI32x4MinS: WasmOpcode = 0xfdb6;
pub const kExprI32x4MinU: WasmOpcode = 0xfdb7;
pub const kExprI32x4MaxS: WasmOpcode = 0xfdb8;
pub const kExprI32x4MaxU: WasmOpcode = 0xfdb9;
pub const kExprI32x4DotI16x8S: WasmOpcode = 0xfdba;
pub const kExprI32x4ExtMulLowI16x8S: WasmOpcode = 0xfdbc;
pub const kExprI32x4ExtMulHighI16x8S: WasmOpcode = 0xfdbd;
pub const kExprI32x4ExtMulLowI16x8U: WasmOpcode = 0xfdbe;
pub const kExprI32x4ExtMulHighI16x8U: WasmOpcode = 0xfdbf;
pub const kExprI64x2Abs: WasmOpcode = 0xfdc0;
pub const kExprI64x2Neg: WasmOpcode = 0xfdc1;
pub const kExprI64x2AllTrue: WasmOpcode = 0xfdc3;
pub const kExprI64x2BitMask: WasmOpcode = 0xfdc4;
pub const kExprI64x2SConvertI32x4Low: WasmOpcode = 0xfdc7;
pub const kExprI64x2SConvertI32x4High: WasmOpcode = 0xfdc8;
pub const kExprI64x2UConvertI32x4Low: WasmOpcode = 0xfdc9;
pub const kExprI64x2UConvertI32x4High: WasmOpcode = 0xfdca;
pub const kExprI64x2Shl: WasmOpcode = 0xfdcb;
pub const kExprI64x2ShrS: WasmOpcode = 0xfdcc;
pub const kExprI64x2ShrU: WasmOpcode = 0xfdcd;
pub const kExprI64x2Add: WasmOpcode = 0xfdce;
pub const kExprI64x2Sub: WasmOpcode = 0xfdd1;
pub const kExprI64x2Mul: WasmOpcode = 0xfdd5;
pub const kExprI64x2Eq: WasmOpcode = 0xfdd6;
pub const kExprI64x2Ne: WasmOpcode = 0xfdd7;
pub const kExprI64x2LtS: WasmOpcode = 0xfdd8;
pub const kExprI64x2GtS: WasmOpcode = 0xfdd9;
pub const kExprI64x2LeS: WasmOpcode = 0xfdda;
pub const kExprI64x2GeS: WasmOpcode = 0xfddb;
pub const kExprI64x2ExtMulLowI32x4S: WasmOpcode = 0xfddc;
pub const kExprI64x2ExtMulHighI32x4S: WasmOpcode = 0xfddd;
pub const kExprI64x2ExtMulLowI32x4U: WasmOpcode = 0xfdde;
pub const kExprI64x2ExtMulHighI32x4U: WasmOpcode = 0xfddf;
pub const kExprF32x4Abs: WasmOpcode = 0xfde0;
pub const kExprF32x4Neg: WasmOpcode = 0xfde1;
pub const kExprF32x4Sqrt: WasmOpcode = 0xfde3;
pub const kExprF32x4Add: WasmOpcode = 0xfde4;
pub const kExprF32x4Sub: WasmOpcode = 0xfde5;
pub const kExprF32x4Mul: WasmOpcode = 0xfde6;
pub const kExprF32x4Div: WasmOpcode = 0xfde7;
pub const kExprF32x4Min: WasmOpcode = 0xfde8;
pub const kExprF32x4Max: WasmOpcode = 0xfde9;
pub const kExprF32x4Pmin: WasmOpcode = 0xfdea;
pub const kExprF32x4Pmax: WasmOpcode = 0xfdeb;
pub const kExprF64x2Abs: WasmOpcode = 0xfdec;
pub const kExprF64x2Neg: WasmOpcode = 0xfded;
pub const kExprF64x2Sqrt: WasmOpcode = 0xfdef;
pub const kExprF64x2Add: WasmOpcode = 0xfdf0;
pub const kExprF64x2Sub: WasmOpcode = 0xfdf1;
pub const kExprF64x2Mul: WasmOpcode = 0xfdf2;
pub const kExprF64x2Div: WasmOpcode = 0xfdf3;
pub const kExprF64x2Min: WasmOpcode = 0xfdf4;
pub const kExprF64x2Max: WasmOpcode = 0xfdf5;
pub const kExprF64x2Pmin: WasmOpcode = 0xfdf6;
pub const kExprF64x2Pmax: WasmOpcode = 0xfdf7;
pub const kExprI32x4SConvertF32x4: WasmOpcode = 0xfdf8;
pub const kExprI32x4UConvertF32x4: WasmOpcode = 0xfdf9;
pub const kExprF32x4SConvertI32x4: WasmOpcode = 0xfdfa;
pub const kExprF32x4UConvertI32x4: WasmOpcode = 0xfdfb;
pub const kExprI32x4TruncSatF64x2SZero: WasmOpcode = 0xfdfc;
pub const kExprI32x4TruncSatF64x2UZero: WasmOpcode = 0xfdfd;
pub const kExprF64x2ConvertLowI32x4S: WasmOpcode = 0xfdfe;
pub const kExprF64x2ConvertLowI32x4U: WasmOpcode = 0xfdff;
pub const kExprI8x16RelaxedSwizzle: WasmOpcode = 0xfd100;
pub const kExprI32x4RelaxedTruncF32x4S: WasmOpcode = 0xfd101;
pub const kExprI32x4RelaxedTruncF32x4U: WasmOpcode = 0xfd102;
pub const kExprI32x4RelaxedTruncF64x2SZero: WasmOpcode = 0xfd103;
pub const kExprI32x4RelaxedTruncF64x2UZero: WasmOpcode = 0xfd104;
pub const kExprF32x4Qfma: WasmOpcode = 0xfd105;
pub const kExprF32x4Qfms: WasmOpcode = 0xfd106;
pub const kExprF64x2Qfma: WasmOpcode = 0xfd107;
pub const kExprF64x2Qfms: WasmOpcode = 0xfd108;
pub const kExprI8x16RelaxedLaneSelect: WasmOpcode = 0xfd109;
pub const kExprI16x8RelaxedLaneSelect: WasmOpcode = 0xfd10a;
pub const kExprI32x4RelaxedLaneSelect: WasmOpcode = 0xfd10b;
pub const kExprI64x2RelaxedLaneSelect: WasmOpcode = 0xfd10c;
pub const kExprF32x4RelaxedMin: WasmOpcode = 0xfd10d;
pub const kExprF32x4RelaxedMax: WasmOpcode = 0xfd10e;
pub const kExprF64x2RelaxedMin: WasmOpcode = 0xfd10f;
pub const kExprF64x2RelaxedMax: WasmOpcode = 0xfd110;
pub const kExprI16x8RelaxedQ15MulRS: WasmOpcode = 0xfd111;
pub const kExprI16x8DotI8x16I7x16S: WasmOpcode = 0xfd112;
pub const kExprI32x4DotI8x16I7x16AddS: WasmOpcode = 0xfd113;
pub const kExprF16x8Splat: WasmOpcode = 0xfd120;
pub const kExprF16x8Abs: WasmOpcode = 0xfd130;
pub const kExprF16x8Neg: WasmOpcode = 0xfd131;
pub const kExprF16x8Sqrt: WasmOpcode = 0xfd132;
pub const kExprF16x8Ceil: WasmOpcode = 0xfd133;
pub const kExprF16x8Floor: WasmOpcode = 0xfd134;
pub const kExprF16x8Trunc: WasmOpcode = 0xfd135;
pub const kExprF16x8NearestInt: WasmOpcode = 0xfd136;
pub const kExprF16x8Eq: WasmOpcode = 0xfd137;
pub const kExprF16x8Ne: WasmOpcode = 0xfd138;
pub const kExprF16x8Lt: WasmOpcode = 0xfd139;
pub const kExprF16x8Gt: WasmOpcode = 0xfd13a;
pub const kExprF16x8Le: WasmOpcode = 0xfd13b;
pub const kExprF16x8Ge: WasmOpcode = 0xfd13c;
pub const kExprF16x8Add: WasmOpcode = 0xfd13d;
pub const kExprF16x8Sub: WasmOpcode = 0xfd13e;
pub const kExprF16x8Mul: WasmOpcode = 0xfd13f;
pub const kExprF16x8Div: WasmOpcode = 0xfd140;
pub const kExprF16x8Min: WasmOpcode = 0xfd141;
pub const kExprF16x8Max: WasmOpcode = 0xfd142;
pub const kExprF16x8Pmin: WasmOpcode = 0xfd143;
pub const kExprF16x8Pmax: WasmOpcode = 0xfd144;
pub const kExprI16x8SConvertF16x8: WasmOpcode = 0xfd145;
pub const kExprI16x8UConvertF16x8: WasmOpcode = 0xfd146;
pub const kExprF16x8SConvertI16x8: WasmOpcode = 0xfd147;
pub const kExprF16x8UConvertI16x8: WasmOpcode = 0xfd148;
pub const kExprF16x8DemoteF32x4Zero: WasmOpcode = 0xfd149;
pub const kExprF16x8DemoteF64x2Zero: WasmOpcode = 0xfd14a;
pub const kExprF32x4PromoteLowF16x8: WasmOpcode = 0xfd14b;
pub const kExprF16x8Qfma: WasmOpcode = 0xfd14e;
pub const kExprF16x8Qfms: WasmOpcode = 0xfd14f;
pub const kExprI8x16ExtractLaneS: WasmOpcode = 0xfd15;
pub const kExprI8x16ExtractLaneU: WasmOpcode = 0xfd16;
pub const kExprI16x8ExtractLaneS: WasmOpcode = 0xfd18;
pub const kExprI16x8ExtractLaneU: WasmOpcode = 0xfd19;
pub const kExprI32x4ExtractLane: WasmOpcode = 0xfd1b;
pub const kExprI64x2ExtractLane: WasmOpcode = 0xfd1d;
pub const kExprF32x4ExtractLane: WasmOpcode = 0xfd1f;
pub const kExprF64x2ExtractLane: WasmOpcode = 0xfd21;
pub const kExprF16x8ExtractLane: WasmOpcode = 0xfd121;
pub const kExprI8x16ReplaceLane: WasmOpcode = 0xfd17;
pub const kExprI16x8ReplaceLane: WasmOpcode = 0xfd1a;
pub const kExprI32x4ReplaceLane: WasmOpcode = 0xfd1c;
pub const kExprI64x2ReplaceLane: WasmOpcode = 0xfd1e;
pub const kExprF32x4ReplaceLane: WasmOpcode = 0xfd20;
pub const kExprF64x2ReplaceLane: WasmOpcode = 0xfd22;
pub const kExprF16x8ReplaceLane: WasmOpcode = 0xfd122;
pub const kExprI8x16Shuffle: WasmOpcode = 0xfd0d;
pub const kExprS128LoadMem: WasmOpcode = 0xfd00;
pub const kExprS128Load8x8S: WasmOpcode = 0xfd01;
pub const kExprS128Load8x8U: WasmOpcode = 0xfd02;
pub const kExprS128Load16x4S: WasmOpcode = 0xfd03;
pub const kExprS128Load16x4U: WasmOpcode = 0xfd04;
pub const kExprS128Load32x2S: WasmOpcode = 0xfd05;
pub const kExprS128Load32x2U: WasmOpcode = 0xfd06;
pub const kExprS128Load8Splat: WasmOpcode = 0xfd07;
pub const kExprS128Load16Splat: WasmOpcode = 0xfd08;
pub const kExprS128Load32Splat: WasmOpcode = 0xfd09;
pub const kExprS128Load64Splat: WasmOpcode = 0xfd0a;
pub const kExprS128StoreMem: WasmOpcode = 0xfd0b;
pub const kExprS128Load32Zero: WasmOpcode = 0xfd5c;
pub const kExprS128Load64Zero: WasmOpcode = 0xfd5d;
pub const kExprS128Load8Lane: WasmOpcode = 0xfd54;
pub const kExprS128Load16Lane: WasmOpcode = 0xfd55;
pub const kExprS128Load32Lane: WasmOpcode = 0xfd56;
pub const kExprS128Load64Lane: WasmOpcode = 0xfd57;
pub const kExprS128Store8Lane: WasmOpcode = 0xfd58;
pub const kExprS128Store16Lane: WasmOpcode = 0xfd59;
pub const kExprS128Store32Lane: WasmOpcode = 0xfd5a;
pub const kExprS128Store64Lane: WasmOpcode = 0xfd5b;
pub const kExprS128Const: WasmOpcode = 0xfd0c;
pub const kExprAtomicNotify: WasmOpcode = 0xfe00;
pub const kExprI32AtomicWait: WasmOpcode = 0xfe01;
pub const kExprI64AtomicWait: WasmOpcode = 0xfe02;
pub const kExprI32AtomicLoad: WasmOpcode = 0xfe10;
pub const kExprI64AtomicLoad: WasmOpcode = 0xfe11;
pub const kExprI32AtomicLoad8U: WasmOpcode = 0xfe12;
pub const kExprI32AtomicLoad16U: WasmOpcode = 0xfe13;
pub const kExprI64AtomicLoad8U: WasmOpcode = 0xfe14;
pub const kExprI64AtomicLoad16U: WasmOpcode = 0xfe15;
pub const kExprI64AtomicLoad32U: WasmOpcode = 0xfe16;
pub const kExprI32AtomicStore: WasmOpcode = 0xfe17;
pub const kExprI64AtomicStore: WasmOpcode = 0xfe18;
pub const kExprI32AtomicStore8U: WasmOpcode = 0xfe19;
pub const kExprI32AtomicStore16U: WasmOpcode = 0xfe1a;
pub const kExprI64AtomicStore8U: WasmOpcode = 0xfe1b;
pub const kExprI64AtomicStore16U: WasmOpcode = 0xfe1c;
pub const kExprI64AtomicStore32U: WasmOpcode = 0xfe1d;
pub const kExprI32AtomicAdd: WasmOpcode = 0xfe1e;
pub const kExprI64AtomicAdd: WasmOpcode = 0xfe1f;
pub const kExprI32AtomicAdd8U: WasmOpcode = 0xfe20;
pub const kExprI32AtomicAdd16U: WasmOpcode = 0xfe21;
pub const kExprI64AtomicAdd8U: WasmOpcode = 0xfe22;
pub const kExprI64AtomicAdd16U: WasmOpcode = 0xfe23;
pub const kExprI64AtomicAdd32U: WasmOpcode = 0xfe24;
pub const kExprI32AtomicSub: WasmOpcode = 0xfe25;
pub const kExprI64AtomicSub: WasmOpcode = 0xfe26;
pub const kExprI32AtomicSub8U: WasmOpcode = 0xfe27;
pub const kExprI32AtomicSub16U: WasmOpcode = 0xfe28;
pub const kExprI64AtomicSub8U: WasmOpcode = 0xfe29;
pub const kExprI64AtomicSub16U: WasmOpcode = 0xfe2a;
pub const kExprI64AtomicSub32U: WasmOpcode = 0xfe2b;
pub const kExprI32AtomicAnd: WasmOpcode = 0xfe2c;
pub const kExprI64AtomicAnd: WasmOpcode = 0xfe2d;
pub const kExprI32AtomicAnd8U: WasmOpcode = 0xfe2e;
pub const kExprI32AtomicAnd16U: WasmOpcode = 0xfe2f;
pub const kExprI64AtomicAnd8U: WasmOpcode = 0xfe30;
pub const kExprI64AtomicAnd16U: WasmOpcode = 0xfe31;
pub const kExprI64AtomicAnd32U: WasmOpcode = 0xfe32;
pub const kExprI32AtomicOr: WasmOpcode = 0xfe33;
pub const kExprI64AtomicOr: WasmOpcode = 0xfe34;
pub const kExprI32AtomicOr8U: WasmOpcode = 0xfe35;
pub const kExprI32AtomicOr16U: WasmOpcode = 0xfe36;
pub const kExprI64AtomicOr8U: WasmOpcode = 0xfe37;
pub const kExprI64AtomicOr16U: WasmOpcode = 0xfe38;
pub const kExprI64AtomicOr32U: WasmOpcode = 0xfe39;
pub const kExprI32AtomicXor: WasmOpcode = 0xfe3a;
pub const kExprI64AtomicXor: WasmOpcode = 0xfe3b;
pub const kExprI32AtomicXor8U: WasmOpcode = 0xfe3c;
pub const kExprI32AtomicXor16U: WasmOpcode = 0xfe3d;
pub const kExprI64AtomicXor8U: WasmOpcode = 0xfe3e;
pub const kExprI64AtomicXor16U: WasmOpcode = 0xfe3f;
pub const kExprI64AtomicXor32U: WasmOpcode = 0xfe40;
pub const kExprI32AtomicExchange: WasmOpcode = 0xfe41;
pub const kExprI64AtomicExchange: WasmOpcode = 0xfe42;
pub const kExprI32AtomicExchange8U: WasmOpcode = 0xfe43;
pub const kExprI32AtomicExchange16U: WasmOpcode = 0xfe44;
pub const kExprI64AtomicExchange8U: WasmOpcode = 0xfe45;
pub const kExprI64AtomicExchange16U: WasmOpcode = 0xfe46;
pub const kExprI64AtomicExchange32U: WasmOpcode = 0xfe47;
pub const kExprI32AtomicCompareExchange: WasmOpcode = 0xfe48;
pub const kExprI64AtomicCompareExchange: WasmOpcode = 0xfe49;
pub const kExprI32AtomicCompareExchange8U: WasmOpcode = 0xfe4a;
pub const kExprI32AtomicCompareExchange16U: WasmOpcode = 0xfe4b;
pub const kExprI64AtomicCompareExchange8U: WasmOpcode = 0xfe4c;
pub const kExprI64AtomicCompareExchange16U: WasmOpcode = 0xfe4d;
pub const kExprI64AtomicCompareExchange32U: WasmOpcode = 0xfe4e;
pub const kExprAtomicFence: WasmOpcode = 0xfe03;
pub const kExprI32SConvertSatF32: WasmOpcode = 0xfc00;
pub const kExprI32UConvertSatF32: WasmOpcode = 0xfc01;
pub const kExprI32SConvertSatF64: WasmOpcode = 0xfc02;
pub const kExprI32UConvertSatF64: WasmOpcode = 0xfc03;
pub const kExprI64SConvertSatF32: WasmOpcode = 0xfc04;
pub const kExprI64UConvertSatF32: WasmOpcode = 0xfc05;
pub const kExprI64SConvertSatF64: WasmOpcode = 0xfc06;
pub const kExprI64UConvertSatF64: WasmOpcode = 0xfc07;
pub const kExprDataDrop: WasmOpcode = 0xfc09;
pub const kExprTableInit: WasmOpcode = 0xfc0c;
pub const kExprElemDrop: WasmOpcode = 0xfc0d;
pub const kExprTableCopy: WasmOpcode = 0xfc0e;
pub const kExprTableSize: WasmOpcode = 0xfc10;
pub const kExprI64Add128: WasmOpcode = 0xfc13;
pub const kExprI64Sub128: WasmOpcode = 0xfc14;
pub const kExprI64MulWideS: WasmOpcode = 0xfc15;
pub const kExprI64MulWideU: WasmOpcode = 0xfc16;
pub const kExprMemoryInit: WasmOpcode = 0xfc08;
pub const kExprMemoryCopy: WasmOpcode = 0xfc0a;
pub const kExprMemoryFill: WasmOpcode = 0xfc0b;
pub const kExprTableGrow: WasmOpcode = 0xfc0f;
pub const kExprTableFill: WasmOpcode = 0xfc11;
pub const kExprStructNew: WasmOpcode = 0xfb00;
pub const kExprStructNewDefault: WasmOpcode = 0xfb01;
pub const kExprStructGet: WasmOpcode = 0xfb02;
pub const kExprStructGetS: WasmOpcode = 0xfb03;
pub const kExprStructGetU: WasmOpcode = 0xfb04;
pub const kExprStructSet: WasmOpcode = 0xfb05;
pub const kExprArrayNew: WasmOpcode = 0xfb06;
pub const kExprArrayNewDefault: WasmOpcode = 0xfb07;
pub const kExprArrayNewFixed: WasmOpcode = 0xfb08;
pub const kExprArrayNewData: WasmOpcode = 0xfb09;
pub const kExprArrayNewElem: WasmOpcode = 0xfb0a;
pub const kExprArrayGet: WasmOpcode = 0xfb0b;
pub const kExprArrayGetS: WasmOpcode = 0xfb0c;
pub const kExprArrayGetU: WasmOpcode = 0xfb0d;
pub const kExprArraySet: WasmOpcode = 0xfb0e;
pub const kExprArrayLen: WasmOpcode = 0xfb0f;
pub const kExprArrayFill: WasmOpcode = 0xfb10;
pub const kExprArrayCopy: WasmOpcode = 0xfb11;
pub const kExprArrayInitData: WasmOpcode = 0xfb12;
pub const kExprArrayInitElem: WasmOpcode = 0xfb13;
pub const kExprRefTest: WasmOpcode = 0xfb14;
pub const kExprRefTestNull: WasmOpcode = 0xfb15;
pub const kExprRefCast: WasmOpcode = 0xfb16;
pub const kExprRefCastNull: WasmOpcode = 0xfb17;
pub const kExprBrOnCast: WasmOpcode = 0xfb18;
pub const kExprBrOnCastFail: WasmOpcode = 0xfb19;
pub const kExprAnyConvertExtern: WasmOpcode = 0xfb1a;
pub const kExprExternConvertAny: WasmOpcode = 0xfb1b;
pub const kExprRefI31: WasmOpcode = 0xfb1c;
pub const kExprI31GetS: WasmOpcode = 0xfb1d;
pub const kExprI31GetU: WasmOpcode = 0xfb1e;
pub const kExprRefI31Shared: WasmOpcode = 0xfb1f;
pub const kExprStructNewDesc: WasmOpcode = 0xfb20;
pub const kExprStructNewDefaultDesc: WasmOpcode = 0xfb21;
pub const kExprRefGetDesc: WasmOpcode = 0xfb22;
pub const kExprRefCastDescEq: WasmOpcode = 0xfb23;
pub const kExprRefCastDescEqNull: WasmOpcode = 0xfb24;
pub const kExprBrOnCastDescEq: WasmOpcode = 0xfb25;
pub const kExprBrOnCastDescEqFail: WasmOpcode = 0xfb26;
pub const kExprRefCastNop: WasmOpcode = 0xfb4c;
pub const kExprStringNewUtf8: WasmOpcode = 0xfb80;
pub const kExprStringNewWtf16: WasmOpcode = 0xfb81;
pub const kExprStringConst: WasmOpcode = 0xfb82;
pub const kExprStringMeasureUtf8: WasmOpcode = 0xfb83;
pub const kExprStringMeasureWtf8: WasmOpcode = 0xfb84;
pub const kExprStringMeasureWtf16: WasmOpcode = 0xfb85;
pub const kExprStringEncodeUtf8: WasmOpcode = 0xfb86;
pub const kExprStringEncodeWtf16: WasmOpcode = 0xfb87;
pub const kExprStringConcat: WasmOpcode = 0xfb88;
pub const kExprStringEq: WasmOpcode = 0xfb89;
pub const kExprStringIsUSVSequence: WasmOpcode = 0xfb8a;
pub const kExprStringNewLossyUtf8: WasmOpcode = 0xfb8b;
pub const kExprStringNewWtf8: WasmOpcode = 0xfb8c;
pub const kExprStringEncodeLossyUtf8: WasmOpcode = 0xfb8d;
pub const kExprStringEncodeWtf8: WasmOpcode = 0xfb8e;
pub const kExprStringNewUtf8Try: WasmOpcode = 0xfb8f;
pub const kExprStringAsWtf8: WasmOpcode = 0xfb90;
pub const kExprStringViewWtf8Advance: WasmOpcode = 0xfb91;
pub const kExprStringViewWtf8EncodeUtf8: WasmOpcode = 0xfb92;
pub const kExprStringViewWtf8Slice: WasmOpcode = 0xfb93;
pub const kExprStringViewWtf8EncodeLossyUtf8: WasmOpcode = 0xfb94;
pub const kExprStringViewWtf8EncodeWtf8: WasmOpcode = 0xfb95;
pub const kExprStringAsWtf16: WasmOpcode = 0xfb98;
pub const kExprStringViewWtf16Length: WasmOpcode = 0xfb99;
pub const kExprStringViewWtf16GetCodeunit: WasmOpcode = 0xfb9a;
pub const kExprStringViewWtf16Encode: WasmOpcode = 0xfb9b;
pub const kExprStringViewWtf16Slice: WasmOpcode = 0xfb9c;
pub const kExprStringAsIter: WasmOpcode = 0xfba0;
pub const kExprStringViewIterNext: WasmOpcode = 0xfba1;
pub const kExprStringViewIterAdvance: WasmOpcode = 0xfba2;
pub const kExprStringViewIterRewind: WasmOpcode = 0xfba3;
pub const kExprStringViewIterSlice: WasmOpcode = 0xfba4;
pub const kExprStringCompare: WasmOpcode = 0xfba8;
pub const kExprStringFromCodePoint: WasmOpcode = 0xfba9;
pub const kExprStringHash: WasmOpcode = 0xfbaa;
pub const kExprStringNewUtf8Array: WasmOpcode = 0xfbb0;
pub const kExprStringNewWtf16Array: WasmOpcode = 0xfbb1;
pub const kExprStringEncodeUtf8Array: WasmOpcode = 0xfbb2;
pub const kExprStringEncodeWtf16Array: WasmOpcode = 0xfbb3;
pub const kExprStringNewLossyUtf8Array: WasmOpcode = 0xfbb4;
pub const kExprStringNewWtf8Array: WasmOpcode = 0xfbb5;
pub const kExprStringEncodeLossyUtf8Array: WasmOpcode = 0xfbb6;
pub const kExprStringEncodeWtf8Array: WasmOpcode = 0xfbb7;
pub const kExprStringNewUtf8ArrayTry: WasmOpcode = 0xfbb8;
pub const kExprPause: WasmOpcode = 0xfe04;
pub const kExprStructWait: WasmOpcode = 0xfe05;
pub const kExprWaitqueueNotify: WasmOpcode = 0xfe06;
pub const kExprWaitqueueNew: WasmOpcode = 0xfe07;
pub const kExprArrayWait: WasmOpcode = 0xfe08;
pub const kExprPublish: WasmOpcode = 0xfe0f;
pub const kExprStructAtomicGet: WasmOpcode = 0xfe5c;
pub const kExprStructAtomicGetS: WasmOpcode = 0xfe5d;
pub const kExprStructAtomicGetU: WasmOpcode = 0xfe5e;
pub const kExprStructAtomicSet: WasmOpcode = 0xfe5f;
pub const kExprStructAtomicAdd: WasmOpcode = 0xfe60;
pub const kExprStructAtomicSub: WasmOpcode = 0xfe61;
pub const kExprStructAtomicAnd: WasmOpcode = 0xfe62;
pub const kExprStructAtomicOr: WasmOpcode = 0xfe63;
pub const kExprStructAtomicXor: WasmOpcode = 0xfe64;
pub const kExprStructAtomicExchange: WasmOpcode = 0xfe65;
pub const kExprStructAtomicCompareExchange: WasmOpcode = 0xfe66;
pub const kExprArrayAtomicGet: WasmOpcode = 0xfe67;
pub const kExprArrayAtomicGetS: WasmOpcode = 0xfe68;
pub const kExprArrayAtomicGetU: WasmOpcode = 0xfe69;
pub const kExprArrayAtomicSet: WasmOpcode = 0xfe6a;
pub const kExprArrayAtomicAdd: WasmOpcode = 0xfe6b;
pub const kExprArrayAtomicSub: WasmOpcode = 0xfe6c;
pub const kExprArrayAtomicAnd: WasmOpcode = 0xfe6d;
pub const kExprArrayAtomicOr: WasmOpcode = 0xfe6e;
pub const kExprArrayAtomicXor: WasmOpcode = 0xfe6f;
pub const kExprArrayAtomicExchange: WasmOpcode = 0xfe70;
pub const kExprArrayAtomicCompareExchange: WasmOpcode = 0xfe71;
pub const kExprI32SExtendI8: WasmOpcode = 0xc0;
pub const kExprI32SExtendI16: WasmOpcode = 0xc1;
pub const kExprI64SExtendI8: WasmOpcode = 0xc2;
pub const kExprI64SExtendI16: WasmOpcode = 0xc3;
pub const kExprI64SExtendI32: WasmOpcode = 0xc4;
pub const kExprContNew: WasmOpcode = 0xe0;
pub const kExprContBind: WasmOpcode = 0xe1;
pub const kExprSuspend: WasmOpcode = 0xe2;
pub const kExprResume: WasmOpcode = 0xe3;
pub const kExprResumeThrow: WasmOpcode = 0xe4;
pub const kExprResumeThrowRef: WasmOpcode = 0xe5;
pub const kExprSwitch: WasmOpcode = 0xe6;
pub const kGCPrefix: WasmOpcode = 0xfb;
pub const kNumericPrefix: WasmOpcode = 0xfc;
pub const kSimdPrefix: WasmOpcode = 0xfd;
pub const kAtomicPrefix: WasmOpcode = 0xfe;

pub type TrapReason = u32;
pub const kTrapUnreachable: TrapReason = 0;
pub const kTrapMemOutOfBounds: TrapReason = 1;
pub const kTrapUnalignedAccess: TrapReason = 2;
pub const kTrapDivByZero: TrapReason = 3;
pub const kTrapDivUnrepresentable: TrapReason = 4;
pub const kTrapRemByZero: TrapReason = 5;
pub const kTrapFloatUnrepresentable: TrapReason = 6;
pub const kTrapNullFunc: TrapReason = 7;
pub const kTrapFuncSigMismatch: TrapReason = 8;
pub const kTrapDataSegmentOutOfBounds: TrapReason = 9;
pub const kTrapElementSegmentOutOfBounds: TrapReason = 10;
pub const kTrapTableOutOfBounds: TrapReason = 11;
pub const kTrapRethrowNull: TrapReason = 12;
pub const kTrapNullDereference: TrapReason = 13;
pub const kTrapIllegalCast: TrapReason = 14;
pub const kTrapArrayOutOfBounds: TrapReason = 15;
pub const kTrapArrayTooLarge: TrapReason = 16;
pub const kTrapResume: TrapReason = 17;
pub const kTrapSuspend: TrapReason = 18;
pub const kTrapSwitch: TrapReason = 19;
pub const kTrapStringOffsetOutOfBounds: TrapReason = 20;
pub const kTrapCount: TrapReason = 21;

/// A collection of opcode-related static methods.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmOpcodes {
    pub _empty: u8,
}
