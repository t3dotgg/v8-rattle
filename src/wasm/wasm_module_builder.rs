// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-module-builder.cc, src/wasm/wasm-module-builder.h

use crate::lib::__algorithm::any_of::any_of_const_WasmDataSegment_ptr_Lambda;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::array::__Cr_array_b7f31;
use crate::lib::initializer_list::initializer_list;
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, unordered_map_FunctionSig_85d3};
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::memory::WriteLittleEndianValue_usize;
use crate::src::base::numerics::safe_conversions::{
    checked_cast_i32_CheckOnFailure_usize, checked_cast_u32_CheckOnFailure_usize,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::kSimd128Size;
use crate::src::wasm::leb_helper::{LEBHelper, kMaxVarInt32Size, kMaxVarInt64Size, kPaddedVarInt32Size};
use crate::src::wasm::local_decl_encoder::LocalDeclEncoder;
use crate::src::wasm::struct_types::{ArrayType, StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    HeapType, ModuleTypeIndex, TypeIndex, ValueType, ValueTypeBase, kNoSuperType, kWasmFuncRef,
};
use crate::src::wasm::wasm_constants::{
    ImportExportKindCode, SectionCode, ValueTypeCode, kCodeSectionCode, kCompactImportByModule,
    kCompactImportByModuleAndType, kDataCountSectionCode, kDataSectionCode, kElementSectionCode, kExactCode,
    kExceptionAttribute, kExportSectionCode, kExternalExactFunction, kExternalFunction, kExternalGlobal,
    kExternalMemory, kExternalTable, kExternalTag, kFunctionCode, kFunctionSectionCode, kGlobalSectionCode,
    kImportSectionCode, kMemorySectionCode, kPassive, kSharedFlagCode, kStartSectionCode, kTableSectionCode,
    kTagSectionCode, kTypeSectionCode, kUnknownSectionCode, kWasmArrayTypeCode, kWasmContTypeCode, kWasmDescribesCode,
    kWasmDescriptorCode, kWasmFunctionTypeCode, kWasmMagic, kWasmRecursiveTypeGroupCode, kWasmStructTypeCode,
    kWasmSubtypeCode, kWasmSubtypeFinalCode, kWasmVersion,
};
use crate::src::wasm::wasm_engine::max_table_size;
use crate::src::wasm::wasm_init_expr::{WasmInitExpr, WasmInitExpr_Operator};
use crate::src::wasm::wasm_module::{AddressType, TypeDefinition, address_type};
use crate::src::wasm::wasm_opcodes::{
    WasmOpcode, kExprAnyConvertExtern, kExprArrayNew, kExprArrayNewDefault, kExprArrayNewFixed, kExprEnd,
    kExprExternConvertAny, kExprF32Const, kExprF64Const, kExprGlobalGet, kExprI32Add, kExprI32Const, kExprI32Mul,
    kExprI32Sub, kExprI64Add, kExprI64Const, kExprI64Mul, kExprI64Sub, kExprLocalGet, kExprLocalSet, kExprLocalTee,
    kExprRefFunc, kExprRefI31, kExprRefNull, kExprS128Const, kExprStringConst, kExprStructNew, kExprStructNewDefault,
    kExprStructNewDefaultDesc, kExprStructNewDesc, kGCPrefix, kSimdPrefix,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneUnorderedMap_FunctionSig_ModuleTypeIndex, ZoneVector};

/// Emit a section code and the size as a padded varint that can be patched
/// later.
pub unsafe fn EmitSection(code: SectionCode, buffer: *mut ZoneBuffer) -> usize {
    // Emit the section code.
    ZoneBuffer::write_u8(buffer, code as u8);
    // Emit a placeholder for the length.
    ZoneBuffer::reserve_u32v(buffer)
}

/// Patch the size of a section after it's finished.
pub unsafe fn FixupSection(buffer: *mut ZoneBuffer, start: usize) {
    ZoneBuffer::patch_u32v(
        buffer,
        start,
        ZoneBuffer::offset(buffer).wrapping_sub(start).wrapping_sub(kPaddedVarInt32Size) as u32,
    );
}

pub unsafe fn FromInitExprOperator(op: WasmInitExpr_Operator) -> WasmOpcode {
    match op {
        WasmInitExpr::kGlobalGet => return kExprGlobalGet,
        WasmInitExpr::kI32Const => return kExprI32Const,
        WasmInitExpr::kI64Const => return kExprI64Const,
        WasmInitExpr::kF32Const => return kExprF32Const,
        WasmInitExpr::kF64Const => return kExprF64Const,
        WasmInitExpr::kS128Const => return kExprS128Const,
        WasmInitExpr::kI32Add => return kExprI32Add,
        WasmInitExpr::kI32Sub => return kExprI32Sub,
        WasmInitExpr::kI32Mul => return kExprI32Mul,
        WasmInitExpr::kI64Add => return kExprI64Add,
        WasmInitExpr::kI64Sub => return kExprI64Sub,
        WasmInitExpr::kI64Mul => return kExprI64Mul,
        WasmInitExpr::kRefNullConst => return kExprRefNull,
        WasmInitExpr::kRefFuncConst => return kExprRefFunc,
        WasmInitExpr::kStructNew => return kExprStructNew,
        WasmInitExpr::kStructNewDefault => return kExprStructNewDefault,
        WasmInitExpr::kStructNewDesc => return kExprStructNewDesc,
        WasmInitExpr::kStructNewDefaultDesc => return kExprStructNewDefaultDesc,
        WasmInitExpr::kArrayNew => return kExprArrayNew,
        WasmInitExpr::kArrayNewDefault => return kExprArrayNewDefault,
        WasmInitExpr::kArrayNewFixed => return kExprArrayNewFixed,
        WasmInitExpr::kRefI31 => return kExprRefI31,
        WasmInitExpr::kStringConst => return kExprStringConst,
        WasmInitExpr::kAnyConvertExtern => return kExprAnyConvertExtern,
        WasmInitExpr::kExternConvertAny => return kExprExternConvertAny,
        _ => {}
    }
    rt::fatal!(V8_Fatal, c"unreachable code")
}

pub unsafe fn WriteInitializerExpressionWithoutEnd(buffer: *mut ZoneBuffer, init: *const WasmInitExpr) {
    match WasmInitExpr::kind(init) {
        WasmInitExpr::kI32Const => {
            ZoneBuffer::write_u8(buffer, kExprI32Const as u8);
            ZoneBuffer::write_i32v(buffer, *WasmInitExpr::immediate(init).i32_const());
        }
        WasmInitExpr::kI64Const => {
            ZoneBuffer::write_u8(buffer, kExprI64Const as u8);
            ZoneBuffer::write_i64v(buffer, *WasmInitExpr::immediate(init).i64_const());
        }
        WasmInitExpr::kF32Const => {
            ZoneBuffer::write_u8(buffer, kExprF32Const as u8);
            ZoneBuffer::write_f32(buffer, *WasmInitExpr::immediate(init).f32_const());
        }
        WasmInitExpr::kF64Const => {
            ZoneBuffer::write_u8(buffer, kExprF64Const as u8);
            ZoneBuffer::write_f64(buffer, *WasmInitExpr::immediate(init).f64_const());
        }
        WasmInitExpr::kS128Const => {
            ZoneBuffer::write_u8(buffer, kSimdPrefix as u8);
            ZoneBuffer::write_u8(buffer, kExprS128Const as u8 & 0xFF);
            ZoneBuffer::write(
                buffer,
                __Cr_array_b7f31::<u8, 16>::data(&mut WasmInitExpr::immediate(init).s128_const),
                kSimd128Size as usize,
            );
        }
        WasmInitExpr::kI32Add
        | WasmInitExpr::kI32Sub
        | WasmInitExpr::kI32Mul
        | WasmInitExpr::kI64Add
        | WasmInitExpr::kI64Sub
        | WasmInitExpr::kI64Mul => {
            WriteInitializerExpressionWithoutEnd(
                buffer,
                ZoneVector::<WasmInitExpr>::op_index_const(WasmInitExpr::operands(init), 0),
            );
            WriteInitializerExpressionWithoutEnd(
                buffer,
                ZoneVector::<WasmInitExpr>::op_index_const(WasmInitExpr::operands(init), 1),
            );
            ZoneBuffer::write_u8(buffer, FromInitExprOperator(WasmInitExpr::kind(init)) as u8);
        }
        WasmInitExpr::kGlobalGet => {
            ZoneBuffer::write_u8(buffer, kExprGlobalGet as u8);
            ZoneBuffer::write_u32v(buffer, *WasmInitExpr::immediate(init).index());
        }
        WasmInitExpr::kRefNullConst => {
            ZoneBuffer::write_u8(buffer, kExprRefNull as u8);
            if WasmInitExpr::heap_type(init).base.encoding_needs_exact() {
                ZoneBuffer::write_u8(buffer, kExactCode);
            }
            ZoneBuffer::write_i32v(buffer, HeapType::code(&WasmInitExpr::heap_type(init)));
        }
        WasmInitExpr::kRefFuncConst => {
            ZoneBuffer::write_u8(buffer, kExprRefFunc as u8);
            ZoneBuffer::write_u32v(buffer, *WasmInitExpr::immediate(init).index());
        }
        WasmInitExpr::kStructNew
        | WasmInitExpr::kStructNewDefault
        | WasmInitExpr::kStructNewDesc
        | WasmInitExpr::kStructNewDefaultDesc
        | WasmInitExpr::kArrayNew
        | WasmInitExpr::kArrayNewDefault => {
            if !WasmInitExpr::operands(init).is_null() {
                let range_1 = WasmInitExpr::operands(init);
                for operand in rt::each(
                    ZoneVector::<WasmInitExpr>::begin_const(range_1),
                    ZoneVector::<WasmInitExpr>::end_const(range_1),
                ) {
                    WriteInitializerExpressionWithoutEnd(buffer, operand);
                }
            }
            let opcode = FromInitExprOperator(WasmInitExpr::kind(init));
            ZoneBuffer::write_u8(buffer, kGCPrefix as u8);
            ZoneBuffer::write_u8(buffer, opcode as u8);
            ZoneBuffer::write_u32v(buffer, *WasmInitExpr::immediate(init).index());
        }
        WasmInitExpr::kArrayNewFixed => {
            const { assert!(kExprArrayNewFixed as i32 >> 8 == kGCPrefix as i32) };
            const { assert!((kExprArrayNewFixed as i32 & 0x80) == 0) };
            let range_2 = WasmInitExpr::operands(init);
            for operand in rt::each(
                ZoneVector::<WasmInitExpr>::begin_const(range_2),
                ZoneVector::<WasmInitExpr>::end_const(range_2),
            ) {
                WriteInitializerExpressionWithoutEnd(buffer, operand);
            }
            ZoneBuffer::write_u8(buffer, kGCPrefix as u8);
            ZoneBuffer::write_u8(buffer, kExprArrayNewFixed as u8);
            ZoneBuffer::write_u32v(buffer, *WasmInitExpr::immediate(init).index());
            ZoneBuffer::write_u32v(buffer, ZoneVector::<WasmInitExpr>::size(WasmInitExpr::operands(init)) as u32);
        }
        WasmInitExpr::kRefI31 | WasmInitExpr::kAnyConvertExtern | WasmInitExpr::kExternConvertAny => {
            WriteInitializerExpressionWithoutEnd(
                buffer,
                ZoneVector::<WasmInitExpr>::op_index_const(WasmInitExpr::operands(init), 0),
            );
            let opcode = FromInitExprOperator(WasmInitExpr::kind(init));
            ZoneBuffer::write_u8(buffer, kGCPrefix as u8);
            ZoneBuffer::write_u8(buffer, opcode as u8);
        }
        WasmInitExpr::kStringConst => {
            ZoneBuffer::write_u8(buffer, kGCPrefix as u8);
            ZoneBuffer::write_u32v(buffer, kExprStringConst & 0xFF);
            ZoneBuffer::write_u32v(buffer, *WasmInitExpr::immediate(init).index());
        }
        _ => {}
    }
}

pub unsafe fn WriteInitializerExpression(buffer: *mut ZoneBuffer, init: *const WasmInitExpr) {
    WriteInitializerExpressionWithoutEnd(buffer, init);
    ZoneBuffer::write_u8(buffer, kExprEnd as u8);
}

impl WasmFunctionBuilder {
    pub unsafe fn ctor(this: *mut Self, builder: *mut WasmModuleBuilder) {
        (*this).builder_ = builder;
        (*this).locals_ =
            LocalDeclEncoder::new(WasmModuleBuilder::zone(builder), std::ptr::null::<Signature<ValueType>>());
        (*this).signature_index_ = ModuleTypeIndex { base: TypeIndex { index: 0 } };
        (*this).func_index_ = ZoneVector::<*mut Self>::size(&raw const (*builder).functions_) as u32;
        (*this).body_ = ZoneBuffer::new(WasmModuleBuilder::zone(builder), 256);
        (*this).name_ = basic_string_view::<i8, char_traits_i8>::new();
        (*this).i32_temps_ = ZoneVector::<u32>::new(WasmModuleBuilder::zone(builder));
        (*this).i64_temps_ = ZoneVector::<u32>::new(WasmModuleBuilder::zone(builder));
        (*this).f32_temps_ = ZoneVector::<u32>::new(WasmModuleBuilder::zone(builder));
        (*this).f64_temps_ = ZoneVector::<u32>::new(WasmModuleBuilder::zone(builder));
        (*this).direct_calls_ =
            ZoneVector::<WasmFunctionBuilder_DirectCallIndex>::new(WasmModuleBuilder::zone(builder));
    }

    pub unsafe fn EmitByte(this: *mut Self, val: u8) { ZoneBuffer::write_u8(&raw mut (*this).body_, val); }

    pub unsafe fn EmitI32V(this: *mut Self, val: i32) { ZoneBuffer::write_i32v(&raw mut (*this).body_, val); }

    pub unsafe fn EmitU32V(this: *mut Self, val: u32) { ZoneBuffer::write_u32v(&raw mut (*this).body_, val); }

    pub unsafe fn EmitU64V(this: *mut Self, val: usize) { ZoneBuffer::write_u64v(&raw mut (*this).body_, val); }

    /// Building methods.
    pub unsafe fn SetSignature(this: *mut Self, sig: *const Signature<ValueType>) {
        LocalDeclEncoder::set_sig(&raw mut (*this).locals_, sig);
        (*this).signature_index_ = WasmModuleBuilder::AddSignature((*this).builder_, sig, true, kNoSuperType);
    }

    pub unsafe fn SetSignature_ModuleTypeIndex(this: *mut Self, sig_index: ModuleTypeIndex) {
        (*this).signature_index_ = sig_index;
        LocalDeclEncoder::set_sig(
            &raw mut (*this).locals_,
            (*ZoneVector::<TypeDefinition>::op_index(
                &raw mut (*(*this).builder_).types_,
                sig_index.base.index as usize,
            ))
            .function_sig,
        );
    }

    pub unsafe fn AddLocal(this: *mut Self, type_: ValueType) -> u32 {
        LocalDeclEncoder::AddLocals(&raw mut (*this).locals_, 1, type_)
    }

    pub unsafe fn EmitGetLocal(this: *mut Self, local_index: u32) {
        Self::EmitWithU32V(this, kExprLocalGet, local_index);
    }

    pub unsafe fn EmitSetLocal(this: *mut Self, local_index: u32) {
        Self::EmitWithU32V(this, kExprLocalSet, local_index);
    }

    pub unsafe fn EmitTeeLocal(this: *mut Self, local_index: u32) {
        Self::EmitWithU32V(this, kExprLocalTee, local_index);
    }

    pub unsafe fn EmitCode_u8_ptr(this: *mut Self, code: *const u8, code_size: u32) {
        ZoneBuffer::write(&raw mut (*this).body_, code, code_size as usize);
    }

    pub unsafe fn EmitCode(this: *mut Self, code: initializer_list<u8>) {
        ZoneBuffer::write(&raw mut (*this).body_, code.begin(), code.size());
    }

    pub unsafe fn Emit(this: *mut Self, opcode: WasmOpcode) {
        ZoneBuffer::write_u8(&raw mut (*this).body_, opcode as u8);
    }

    pub unsafe fn EmitWithPrefix(this: *mut Self, opcode: WasmOpcode) {
        if opcode as i32 > 0xFFFF {
            ZoneBuffer::write_u8(&raw mut (*this).body_, kSimdPrefix as u8);
            ZoneBuffer::write_u32v(&raw mut (*this).body_, opcode & 0xFFF);
        } else {
            ZoneBuffer::write_u8(&raw mut (*this).body_, (opcode as i32 >> 8) as u8); // Prefix.
            ZoneBuffer::write_u32v(&raw mut (*this).body_, opcode & 0xff); // LEB encoded tail.
        }
    }

    pub unsafe fn EmitWithU8(this: *mut Self, opcode: WasmOpcode, immediate: u8) {
        ZoneBuffer::write_u8(&raw mut (*this).body_, opcode as u8);
        ZoneBuffer::write_u8(&raw mut (*this).body_, immediate);
    }

    pub unsafe fn EmitWithU8U8(this: *mut Self, opcode: WasmOpcode, imm1: u8, imm2: u8) {
        ZoneBuffer::write_u8(&raw mut (*this).body_, opcode as u8);
        ZoneBuffer::write_u8(&raw mut (*this).body_, imm1);
        ZoneBuffer::write_u8(&raw mut (*this).body_, imm2);
    }

    pub unsafe fn EmitWithI32V(this: *mut Self, opcode: WasmOpcode, immediate: i32) {
        ZoneBuffer::write_u8(&raw mut (*this).body_, opcode as u8);
        ZoneBuffer::write_i32v(&raw mut (*this).body_, immediate);
    }

    pub unsafe fn EmitWithU32V(this: *mut Self, opcode: WasmOpcode, immediate: u32) {
        ZoneBuffer::write_u8(&raw mut (*this).body_, opcode as u8);
        ZoneBuffer::write_u32v(&raw mut (*this).body_, immediate);
    }
}

pub unsafe fn WriteHeapType(buffer: *mut ZoneBuffer, type_: HeapType) {
    if type_.base.encoding_needs_exact() {
        ZoneBuffer::write_u8(buffer, kExactCode);
    }
    ZoneBuffer::write_i32v(buffer, HeapType::code(&raw const type_));
}

pub unsafe fn WriteValueType(buffer: *mut ZoneBuffer, type_: *const ValueType) {
    ZoneBuffer::write_u8(buffer, ValueTypeBase::value_type_code(type_ as *const ValueTypeBase));
    if (*type_).base.encoding_needs_shared() {
        ZoneBuffer::write_u8(buffer, kSharedFlagCode);
    }
    if (*type_).base.encoding_needs_heap_type() {
        WriteHeapType(buffer, (*type_).heap_type());
    }
}

impl WasmFunctionBuilder {
    pub unsafe fn EmitHeapType(this: *mut Self, type_: HeapType) { WriteHeapType(&raw mut (*this).body_, type_); }

    pub unsafe fn EmitValueType(this: *mut Self, type_: ValueType) {
        WriteValueType(&raw mut (*this).body_, &raw const type_);
    }

    pub unsafe fn EmitI32Const(this: *mut Self, value: i32) { Self::EmitWithI32V(this, kExprI32Const, value); }

    pub unsafe fn EmitI64Const(this: *mut Self, value: isize) {
        ZoneBuffer::write_u8(&raw mut (*this).body_, kExprI64Const as u8);
        ZoneBuffer::write_i64v(&raw mut (*this).body_, value);
    }

    pub unsafe fn EmitF32Const(this: *mut Self, value: f32) {
        ZoneBuffer::write_u8(&raw mut (*this).body_, kExprF32Const as u8);
        ZoneBuffer::write_f32(&raw mut (*this).body_, value);
    }

    pub unsafe fn EmitF64Const(this: *mut Self, value: f64) {
        ZoneBuffer::write_u8(&raw mut (*this).body_, kExprF64Const as u8);
        ZoneBuffer::write_f64(&raw mut (*this).body_, value);
    }

    pub unsafe fn EmitDirectCallIndex(this: *mut Self, index: u32) {
        let mut call = rt::room!(WasmFunctionBuilder_DirectCallIndex);
        call.offset = ZoneBuffer::size(&raw const (*this).body_);
        call.direct_index = index;
        ZoneVector::<WasmFunctionBuilder_DirectCallIndex>::internal_push_back_T_8c5cf(
            &raw mut (*this).direct_calls_,
            &raw const call,
        );
        let mut placeholder_bytes: [u8; kMaxVarInt32Size] = [0, 0, 0, 0, 0];
        Self::EmitCode_u8_ptr(
            this,
            &raw mut placeholder_bytes as *const u8,
            rt::len(&raw const placeholder_bytes) as u32,
        );
    }

    pub unsafe fn EmitFromInitializerExpression(this: *mut Self, init_expr: *const WasmInitExpr) {
        WriteInitializerExpression(&raw mut (*this).body_, init_expr);
    }

    pub unsafe fn SetName(this: *mut Self, name: basic_string_view<i8, char_traits_i8>) { (*this).name_ = name; }

    pub unsafe fn DeleteCodeAfter(this: *mut Self, position: usize) {
        ZoneBuffer::Truncate(&raw mut (*this).body_, position);
    }

    pub unsafe fn WriteSignature(this: *const Self, buffer: *mut ZoneBuffer) {
        ZoneBuffer::write_u32v_ModuleTypeIndex(buffer, (*this).signature_index_);
    }

    pub unsafe fn WriteBody(this: *const Self, buffer: *mut ZoneBuffer) {
        let locals_size = LocalDeclEncoder::Size(&raw const (*this).locals_);
        ZoneBuffer::write_size(buffer, locals_size.wrapping_add(ZoneBuffer::size(&raw const (*this).body_)));
        ZoneBuffer::EnsureSpace(buffer, locals_size);
        let ptr = ZoneBuffer::pos_ptr(buffer);
        LocalDeclEncoder::Emit(&raw const (*this).locals_, *ptr);
        *ptr = (*ptr).add(locals_size); // UGLY: manual bump of position pointer
        if ZoneBuffer::size(&raw const (*this).body_) > 0 {
            let base = ZoneBuffer::offset(buffer);
            ZoneBuffer::write(
                buffer,
                ZoneBuffer::begin(&raw const (*this).body_),
                ZoneBuffer::size(&raw const (*this).body_),
            );
            for call in rt::values(
                ZoneVector::<WasmFunctionBuilder_DirectCallIndex>::begin_const(&raw const (*this).direct_calls_),
                ZoneVector::<WasmFunctionBuilder_DirectCallIndex>::end_const(&raw const (*this).direct_calls_),
            ) {
                ZoneBuffer::patch_u32v(
                    buffer,
                    base.wrapping_add(call.offset),
                    call.direct_index.wrapping_add(ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::size(
                        &raw const (*(*this).builder_).function_imports_,
                    ) as u32),
                );
            }
        }
    }
}

impl WasmModuleBuilder {
    pub unsafe fn ctor(this: *mut Self, zone: *mut Zone) {
        (*this).zone_ = zone;
        (*this).types_ = ZoneVector::<TypeDefinition>::new(zone);
        (*this).function_imports_ = ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::new(zone);
        (*this).global_imports_ = ZoneVector::<WasmModuleBuilder_WasmGlobalImport>::new(zone);
        (*this).exports_ = ZoneVector::<WasmModuleBuilder_WasmExport>::new(zone);
        (*this).functions_ = ZoneVector::<*mut WasmFunctionBuilder>::new(zone);
        (*this).tables_ = ZoneVector::<WasmModuleBuilder_WasmTable>::new(zone);
        (*this).memories_ = ZoneVector::<WasmModuleBuilder_WasmMemory>::new(zone);
        (*this).data_segments_ = ZoneVector::<WasmModuleBuilder_WasmDataSegment>::new(zone);
        (*this).element_segments_ = ZoneVector::<WasmModuleBuilder_WasmElemSegment>::new(zone);
        (*this).globals_ = ZoneVector::<WasmModuleBuilder_WasmGlobal>::new(zone);
        (*this).tags_ = ZoneVector::<ModuleTypeIndex>::new(zone);
        ZoneUnorderedMap_FunctionSig_ModuleTypeIndex::ctor_Zone_ptr(&raw mut (*this).signature_map_, zone, 0);
        (*this).current_recursive_group_start_ = -1;
        (*this).recursive_groups_ = ZoneVector::<WasmModuleBuilder_RecGroup>::new(zone);
        (*this).start_function_index_ = -1;
    }

    pub unsafe fn AddFunction(this: *mut Self, sig: *const Signature<ValueType>) -> *mut WasmFunctionBuilder {
        ZoneVector::<*mut WasmFunctionBuilder>::internal_push_back_T_ed28d(
            &raw mut (*this).functions_,
            &mut Zone::New_WasmFunctionBuilder((*this).zone_, this),
        );
        // Add the signature if one was provided here.
        if !sig.is_null() {
            WasmFunctionBuilder::SetSignature(
                *ZoneVector::<*mut WasmFunctionBuilder>::back(&raw mut (*this).functions_),
                sig,
            );
        }
        *ZoneVector::<*mut WasmFunctionBuilder>::back(&raw mut (*this).functions_)
    }

    pub unsafe fn AddFunction_ModuleTypeIndex(this: *mut Self, sig_index: ModuleTypeIndex) -> *mut WasmFunctionBuilder {
        ZoneVector::<*mut WasmFunctionBuilder>::internal_push_back_T_ed28d(
            &raw mut (*this).functions_,
            &mut Zone::New_WasmFunctionBuilder((*this).zone_, this),
        );
        WasmFunctionBuilder::SetSignature_ModuleTypeIndex(
            *ZoneVector::<*mut WasmFunctionBuilder>::back(&raw mut (*this).functions_),
            sig_index,
        );
        *ZoneVector::<*mut WasmFunctionBuilder>::back(&raw mut (*this).functions_)
    }

    pub unsafe fn AddDataSegment(this: *mut Self, data: *const u8, size: u32, dest: u32) {
        ZoneVector::<WasmModuleBuilder_WasmDataSegment>::push_back_WasmDataSegment_ref(
            &raw mut (*this).data_segments_,
            &mut WasmModuleBuilder_WasmDataSegment {
                data: ZoneVector::<u8>::new(Self::zone(this)),
                dest,
                is_active: true,
            },
        );
        let vec =
            &raw mut (*ZoneVector::<WasmModuleBuilder_WasmDataSegment>::back(&raw mut (*this).data_segments_)).data;
        for i in 0..size {
            ZoneVector::<u8>::internal_push_back_T_8c5cf(vec, data.offset(i as isize));
        }
    }

    pub unsafe fn AddPassiveDataSegment(this: *mut Self, data: *const u8, size: u32) {
        ZoneVector::<WasmModuleBuilder_WasmDataSegment>::push_back_WasmDataSegment_ref(
            &raw mut (*this).data_segments_,
            &mut WasmModuleBuilder_WasmDataSegment {
                data: ZoneVector::<u8>::new(Self::zone(this)),
                dest: 0,
                is_active: false,
            },
        );
        let vec =
            &raw mut (*ZoneVector::<WasmModuleBuilder_WasmDataSegment>::back(&raw mut (*this).data_segments_)).data;
        for i in 0..size {
            ZoneVector::<u8>::internal_push_back_T_8c5cf(vec, data.offset(i as isize));
        }
    }

    /// Does not deduplicate function signatures.
    pub unsafe fn ForceAddSignature(
        this: *mut Self,
        mut sig: *const Signature<ValueType>,
        mut is_final: bool,
        mut supertype: ModuleTypeIndex,
    ) -> ModuleTypeIndex {
        let mut index = ModuleTypeIndex {
            base: TypeIndex { index: ZoneVector::<TypeDefinition>::size(&raw const (*this).types_) as u32 },
        };
        unordered_map_FunctionSig_85d3::emplace_FunctionSig_ref_049e(
            &raw mut (*this).signature_map_.base,
            sig,
            &raw mut index,
        );
        ZoneVector::<TypeDefinition>::emplace_back_3da3(
            &raw mut (*this).types_,
            &raw mut sig,
            &raw mut supertype,
            &raw mut is_final,
            &mut StrongAlias::<SharedFlagTag, bool>::base_new_T_68e01(false),
        );
        index
    }

    /// Adds the signature to the module if it does not already exist.
    pub unsafe fn AddSignature(
        this: *mut Self,
        sig: *const Signature<ValueType>,
        is_final: bool,
        supertype: ModuleTypeIndex,
    ) -> ModuleTypeIndex {
        let sig_entry = unordered_map_FunctionSig_85d3::find_FunctionSig_ref(&raw mut (*this).signature_map_.base, sig);
        if !__Cr_op_eq_T_T_95895::<Signature<ValueType>, ModuleTypeIndex>(
            sig_entry,
            unordered_map_FunctionSig_85d3::end(&raw mut (*this).signature_map_.base),
        ) {
            return (*sig_entry.op_arrow()).second;
        }
        Self::ForceAddSignature(this, sig, is_final, supertype)
    }

    pub unsafe fn AddTag(this: *mut Self, type_: *const Signature<ValueType>) -> u32 {
        let type_index = Self::AddSignature(this, type_, true, kNoSuperType);
        let except_index = ZoneVector::<ModuleTypeIndex>::size(&raw const (*this).tags_) as u32;
        ZoneVector::<ModuleTypeIndex>::internal_push_back_T_8c5cf(&raw mut (*this).tags_, &raw const type_index);
        except_index
    }

    pub unsafe fn AddStructType(
        this: *mut Self,
        mut type_: *mut StructType,
        mut is_final: bool,
        mut supertype: ModuleTypeIndex,
    ) -> ModuleTypeIndex {
        let index = ZoneVector::<TypeDefinition>::size(&raw const (*this).types_) as u32;
        ZoneVector::<TypeDefinition>::emplace_back_f4de(
            &raw mut (*this).types_,
            &raw mut type_,
            &raw mut supertype,
            &raw mut is_final,
            &mut StructTypeBase::is_shared(type_ as *const StructTypeBase),
        );
        ModuleTypeIndex { base: TypeIndex { index } }
    }

    pub unsafe fn AddArrayType(
        this: *mut Self,
        mut type_: *mut ArrayType,
        mut is_final: bool,
        mut supertype: ModuleTypeIndex,
    ) -> ModuleTypeIndex {
        let index = ZoneVector::<TypeDefinition>::size(&raw const (*this).types_) as u32;
        ZoneVector::<TypeDefinition>::emplace_back_8858(
            &raw mut (*this).types_,
            &raw mut type_,
            &raw mut supertype,
            &raw mut is_final,
            &mut (*type_).base.is_shared(),
        );
        ModuleTypeIndex { base: TypeIndex { index } }
    }

    /// Increase the starting size of the table at {table_index} by {count}. Also
    /// increases the maximum table size if needed. Returns the former starting
    /// size, or the maximum uint32_t value if the maximum table size has been
    /// exceeded.
    pub unsafe fn IncreaseTableMinSize(this: *mut Self, table_index: u32, count: u32) -> u32 {
        let old_min_size =
            (*ZoneVector::<WasmModuleBuilder_WasmTable>::op_index(&raw mut (*this).tables_, table_index as usize))
                .min_size;
        if count > max_table_size().wrapping_sub(old_min_size) {
            return u32::MAX;
        }
        (*ZoneVector::<WasmModuleBuilder_WasmTable>::op_index(&raw mut (*this).tables_, table_index as usize))
            .min_size = old_min_size.wrapping_add(count);
        (*ZoneVector::<WasmModuleBuilder_WasmTable>::op_index(&raw mut (*this).tables_, table_index as usize))
            .max_size = old_min_size.wrapping_add(count).max(
            (*ZoneVector::<WasmModuleBuilder_WasmTable>::op_index(&raw mut (*this).tables_, table_index as usize))
                .max_size,
        );
        old_min_size
    }

    pub unsafe fn AddTable(this: *mut Self, type_: ValueType, min_size: u32) -> u32 {
        ZoneVector::<WasmModuleBuilder_WasmTable>::internal_push_back_T_ed28d(
            &raw mut (*this).tables_,
            &mut WasmModuleBuilder_WasmTable {
                type_,
                min_size,
                max_size: 0,
                has_maximum: false,
                is_shared: false,
                address_type: address_type::kI32,
                init: __Cr_optional_15d95::<WasmInitExpr>::__Cr_new_0c043(),
            },
        );
        ZoneVector::<WasmModuleBuilder_WasmTable>::size(&raw const (*this).tables_).wrapping_sub(1) as u32
    }

    pub unsafe fn AddTable_ValueType_u32_u32_AddressType(
        this: *mut Self,
        type_: ValueType,
        min_size: u32,
        max_size: u32,
        address_type: AddressType,
    ) -> u32 {
        ZoneVector::<WasmModuleBuilder_WasmTable>::internal_push_back_T_ed28d(
            &raw mut (*this).tables_,
            &mut WasmModuleBuilder_WasmTable {
                type_,
                min_size,
                max_size,
                has_maximum: true,
                is_shared: false,
                address_type,
                init: __Cr_optional_15d95::<WasmInitExpr>::__Cr_new_0c043(),
            },
        );
        ZoneVector::<WasmModuleBuilder_WasmTable>::size(&raw const (*this).tables_).wrapping_sub(1) as u32
    }

    pub unsafe fn AddTable_ValueType_u32_u32_WasmInitExpr_AddressType(
        this: *mut Self,
        type_: ValueType,
        min_size: u32,
        max_size: u32,
        mut init: WasmInitExpr,
        address_type: AddressType,
    ) -> u32 {
        ZoneVector::<WasmModuleBuilder_WasmTable>::internal_push_back_T_ed28d(
            &raw mut (*this).tables_,
            &mut WasmModuleBuilder_WasmTable {
                type_,
                min_size,
                max_size,
                has_maximum: true,
                is_shared: false,
                address_type,
                init: __Cr_optional_15d95::<WasmInitExpr>::__Cr_new_T_389_566ab(&raw mut init),
            },
        );
        ZoneVector::<WasmModuleBuilder_WasmTable>::size(&raw const (*this).tables_).wrapping_sub(1) as u32
    }

    pub unsafe fn AddMemory(this: *mut Self, min_pages: u32) -> u32 {
        ZoneVector::<WasmModuleBuilder_WasmMemory>::internal_push_back_T_ed28d(
            &raw mut (*this).memories_,
            &mut WasmModuleBuilder_WasmMemory {
                min_pages,
                max_pages: 0,
                has_max_pages: false,
                is_shared: false,
                address_type: address_type::kI32,
            },
        );
        ZoneVector::<WasmModuleBuilder_WasmMemory>::size(&raw const (*this).memories_).wrapping_sub(1) as u32
    }

    pub unsafe fn AddMemory_u32(this: *mut Self, min_pages: u32, max_pages: u32) -> u32 {
        ZoneVector::<WasmModuleBuilder_WasmMemory>::internal_push_back_T_ed28d(
            &raw mut (*this).memories_,
            &mut WasmModuleBuilder_WasmMemory {
                min_pages,
                max_pages,
                has_max_pages: true,
                is_shared: false,
                address_type: address_type::kI32,
            },
        );
        ZoneVector::<WasmModuleBuilder_WasmMemory>::size(&raw const (*this).memories_).wrapping_sub(1) as u32
    }

    pub unsafe fn AddMemory64(this: *mut Self, min_pages: u32) -> u32 {
        ZoneVector::<WasmModuleBuilder_WasmMemory>::internal_push_back_T_ed28d(
            &raw mut (*this).memories_,
            &mut WasmModuleBuilder_WasmMemory {
                min_pages,
                max_pages: 0,
                has_max_pages: false,
                is_shared: false,
                address_type: address_type::kI64,
            },
        );
        ZoneVector::<WasmModuleBuilder_WasmMemory>::size(&raw const (*this).memories_).wrapping_sub(1) as u32
    }

    pub unsafe fn AddMemory64_u32(this: *mut Self, min_pages: u32, max_pages: u32) -> u32 {
        ZoneVector::<WasmModuleBuilder_WasmMemory>::internal_push_back_T_ed28d(
            &raw mut (*this).memories_,
            &mut WasmModuleBuilder_WasmMemory {
                min_pages,
                max_pages,
                has_max_pages: true,
                is_shared: false,
                address_type: address_type::kI64,
            },
        );
        ZoneVector::<WasmModuleBuilder_WasmMemory>::size(&raw const (*this).memories_).wrapping_sub(1) as u32
    }

    /// Add an element segment to this {WasmModuleBuilder}. {segment}'s enties
    /// have to be initialized.
    pub unsafe fn AddElementSegment(this: *mut Self, segment: *mut WasmModuleBuilder_WasmElemSegment) -> u32 {
        ZoneVector::<WasmModuleBuilder_WasmElemSegment>::push_back_WasmElemSegment_ref(
            &raw mut (*this).element_segments_,
            segment,
        );
        ZoneVector::<WasmModuleBuilder_WasmElemSegment>::size(&raw const (*this).element_segments_).wrapping_sub(1)
            as u32
    }

    /// Helper method to create an active segment with one function. Assumes that
    /// table segment at {table_index} is typed as funcref.
    pub unsafe fn SetIndirectFunction(
        this: *mut Self,
        table_index: u32,
        index_in_table: u32,
        mut direct_function_index: u32,
    ) {
        rt::local!(segment, WasmModuleBuilder_WasmElemSegment);
        WasmModuleBuilder_WasmElemSegment::ctor_Zone_ptr_ValueType_u32_WasmInitExpr(
            segment,
            (*this).zone_,
            kWasmFuncRef.base.to_ValueType(),
            table_index,
            WasmInitExpr::new_i32(index_in_table as i32),
        );
        ZoneVector::<WasmModuleBuilder_WasmElemSegment_Entry>::emplace_back_Kind_ref(
            &raw mut (*segment).entries,
            &mut WasmModuleBuilder_WasmElemSegment_Entry::kRefFuncEntry,
            &raw mut direct_function_index,
        );
        {
            rt::local!(t_1, WasmModuleBuilder_WasmElemSegment);
            WasmModuleBuilder_WasmElemSegment::ctor(t_1, segment);
            Self::AddElementSegment(this, t_1);
        }
    }

    /// Building methods.
    pub unsafe fn AddImport_FunctionSig_ptr(
        this: *mut Self,
        name: basic_string_view<i8, char_traits_i8>,
        sig: *const Signature<ValueType>,
        module: basic_string_view<i8, char_traits_i8>,
        force_new_sig: bool,
        encoding: WasmModuleBuilder_ImportEncoding,
    ) -> u32 {
        let sig_index: ModuleTypeIndex = if force_new_sig {
            Self::ForceAddSignature(this, sig, true, kNoSuperType)
        } else {
            Self::AddSignature(this, sig, true, kNoSuperType)
        };
        Self::AddImport(this, name, sig_index, module, encoding)
    }

    pub unsafe fn AddImport(
        this: *mut Self,
        name: basic_string_view<i8, char_traits_i8>,
        sig_index: ModuleTypeIndex,
        module: basic_string_view<i8, char_traits_i8>,
        encoding: WasmModuleBuilder_ImportEncoding,
    ) -> u32 {
        ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::internal_push_back_T_ed28d(
            &raw mut (*this).function_imports_,
            &mut WasmModuleBuilder_WasmFunctionImport { module, name, sig_index, encoding },
        );
        ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::size(&raw const (*this).function_imports_).wrapping_sub(1)
            as u32
    }

    pub unsafe fn AddGlobalImport(
        this: *mut Self,
        name: basic_string_view<i8, char_traits_i8>,
        type_: ValueType,
        mutability: bool,
        module: basic_string_view<i8, char_traits_i8>,
        encoding: WasmModuleBuilder_ImportEncoding,
    ) -> u32 {
        ZoneVector::<WasmModuleBuilder_WasmGlobalImport>::internal_push_back_T_ed28d(
            &raw mut (*this).global_imports_,
            &mut WasmModuleBuilder_WasmGlobalImport {
                module,
                name,
                type_code: ValueTypeBase::value_type_code(&raw const type_.base),
                mutability,
                encoding,
            },
        );
        ZoneVector::<WasmModuleBuilder_WasmGlobalImport>::size(&raw const (*this).global_imports_).wrapping_sub(1)
            as u32
    }

    pub unsafe fn MarkStartFunction(this: *mut Self, function: *mut WasmFunctionBuilder) {
        (*this).start_function_index_ = WasmFunctionBuilder::func_index(function) as i32;
    }

    pub unsafe fn AddExport_ImportExportKindCode(
        this: *mut Self,
        name: basic_string_view<i8, char_traits_i8>,
        kind: ImportExportKindCode,
        index: u32,
    ) {
        ZoneVector::<WasmModuleBuilder_WasmExport>::internal_push_back_T_ed28d(
            &raw mut (*this).exports_,
            &mut WasmModuleBuilder_WasmExport { name, kind, index: index as i32 },
        );
    }

    pub unsafe fn AddExportedGlobal(
        this: *mut Self,
        type_: ValueType,
        mutability: bool,
        init: WasmInitExpr,
        name: basic_string_view<i8, char_traits_i8>,
    ) -> u32 {
        let index = Self::AddGlobal(this, type_, mutability, init);
        Self::AddExport_ImportExportKindCode(this, name, kExternalGlobal, index);
        index
    }

    pub unsafe fn ExportImportedFunction(
        this: *mut Self,
        name: basic_string_view<i8, char_traits_i8>,
        import_index: i32,
    ) {
        ZoneVector::<WasmModuleBuilder_WasmExport>::internal_push_back_T_ed28d(
            &raw mut (*this).exports_,
            &mut WasmModuleBuilder_WasmExport {
                name,
                kind: kExternalFunction,
                index: import_index.wrapping_sub(ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::size(
                    &raw const (*this).function_imports_,
                ) as i32),
            },
        );
    }

    pub unsafe fn AddGlobal(this: *mut Self, type_: ValueType, mutability: bool, init: WasmInitExpr) -> u32 {
        ZoneVector::<WasmModuleBuilder_WasmGlobal>::internal_push_back_T_ed28d(
            &raw mut (*this).globals_,
            &mut WasmModuleBuilder_WasmGlobal { type_, mutability, init },
        );
        ZoneVector::<WasmModuleBuilder_WasmGlobal>::size(&raw const (*this).globals_).wrapping_sub(1) as u32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilder_ImportWriter {
    pub buffer_: *mut ZoneBuffer,
}

impl WasmModuleBuilder_ImportWriter {
    #[inline]
    pub unsafe fn new(buffer: *mut ZoneBuffer) -> Self { Self { buffer_: buffer } }

    #[inline]
    pub unsafe fn CountGroups_WasmFunctionImport(
        self,
        imports: *const ZoneVector<WasmModuleBuilder_WasmFunctionImport>,
    ) -> usize {
        let mut count: usize = 0;
        let mut i: usize = 0;
        while i < ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::size(imports) {
            count = count.wrapping_add(1);
            i = Self::NextGroupEnd_WasmFunctionImport(imports, i);
        }
        count
    }

    #[inline]
    pub unsafe fn CountGroups_WasmGlobalImport(
        self,
        imports: *const ZoneVector<WasmModuleBuilder_WasmGlobalImport>,
    ) -> usize {
        let mut count: usize = 0;
        let mut i: usize = 0;
        while i < ZoneVector::<WasmModuleBuilder_WasmGlobalImport>::size(imports) {
            count = count.wrapping_add(1);
            i = Self::NextGroupEnd_WasmGlobalImport(imports, i);
        }
        count
    }

    #[inline]
    pub unsafe fn Write_WasmFunctionImport(
        this: *mut Self,
        imports: *const ZoneVector<WasmModuleBuilder_WasmFunctionImport>,
    ) {
        let mut i: usize = 0;
        let mut end: usize = 0;
        while i < ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::size(imports) {
            end = Self::NextGroupEnd_WasmFunctionImport(imports, i);
            let first = ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::op_index_const(imports, i);
            ZoneBuffer::write_string((*this).buffer_, (*first).module); // module name
            match (*first).encoding {
                wasm_module_builder_import_encoding::kRegular => {
                    ZoneBuffer::write_string((*this).buffer_, (*first).name); // field name
                    Self::WriteType_WasmFunctionImport_ref(this, first);
                }
                wasm_module_builder_import_encoding::kCompactByModule => {
                    ZoneBuffer::write_u8((*this).buffer_, 0); // empty field name
                    ZoneBuffer::write_u8((*this).buffer_, kCompactImportByModule);
                    ZoneBuffer::write_size((*this).buffer_, end.wrapping_sub(i));
                    for j in i..end {
                        ZoneBuffer::write_string(
                            (*this).buffer_,
                            (*ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::op_index_const(imports, j)).name,
                        ); // field name
                        Self::WriteType_WasmFunctionImport_ref(
                            this,
                            ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::op_index_const(imports, j),
                        );
                    }
                }
                wasm_module_builder_import_encoding::kCompactByModuleAndType => {
                    ZoneBuffer::write_u8((*this).buffer_, 0); // empty field name
                    ZoneBuffer::write_u8((*this).buffer_, kCompactImportByModuleAndType);
                    Self::WriteType_WasmFunctionImport_ref(this, first);
                    ZoneBuffer::write_size((*this).buffer_, end.wrapping_sub(i));
                    for j in i..end {
                        ZoneBuffer::write_string(
                            (*this).buffer_,
                            (*ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::op_index_const(imports, j)).name,
                        ); // field name
                    }
                }
                _ => {}
            }
            i = end;
        }
    }

    #[inline]
    pub unsafe fn Write_WasmGlobalImport(
        this: *mut Self,
        imports: *const ZoneVector<WasmModuleBuilder_WasmGlobalImport>,
    ) {
        let mut i: usize = 0;
        let mut end: usize = 0;
        while i < ZoneVector::<WasmModuleBuilder_WasmGlobalImport>::size(imports) {
            end = Self::NextGroupEnd_WasmGlobalImport(imports, i);
            let first = ZoneVector::<WasmModuleBuilder_WasmGlobalImport>::op_index_const(imports, i);
            ZoneBuffer::write_string((*this).buffer_, (*first).module); // module name
            match (*first).encoding {
                wasm_module_builder_import_encoding::kRegular => {
                    ZoneBuffer::write_string((*this).buffer_, (*first).name); // field name
                    Self::WriteType(this, first);
                }
                wasm_module_builder_import_encoding::kCompactByModule => {
                    ZoneBuffer::write_u8((*this).buffer_, 0); // empty field name
                    ZoneBuffer::write_u8((*this).buffer_, kCompactImportByModule);
                    ZoneBuffer::write_size((*this).buffer_, end.wrapping_sub(i));
                    for j in i..end {
                        ZoneBuffer::write_string(
                            (*this).buffer_,
                            (*ZoneVector::<WasmModuleBuilder_WasmGlobalImport>::op_index_const(imports, j)).name,
                        ); // field name
                        Self::WriteType(
                            this,
                            ZoneVector::<WasmModuleBuilder_WasmGlobalImport>::op_index_const(imports, j),
                        );
                    }
                }
                wasm_module_builder_import_encoding::kCompactByModuleAndType => {
                    ZoneBuffer::write_u8((*this).buffer_, 0); // empty field name
                    ZoneBuffer::write_u8((*this).buffer_, kCompactImportByModuleAndType);
                    Self::WriteType(this, first);
                    ZoneBuffer::write_size((*this).buffer_, end.wrapping_sub(i));
                    for j in i..end {
                        ZoneBuffer::write_string(
                            (*this).buffer_,
                            (*ZoneVector::<WasmModuleBuilder_WasmGlobalImport>::op_index_const(imports, j)).name,
                        ); // field name
                    }
                }
                _ => {}
            }
            i = end;
        }
    }

    #[inline]
    pub unsafe fn NextGroupEnd_WasmFunctionImport(
        imports: *const ZoneVector<WasmModuleBuilder_WasmFunctionImport>,
        i: usize,
    ) -> usize {
        let first = ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::op_index_const(imports, i);
        let mut j = i.wrapping_add(1);
        if (*first).encoding == wasm_module_builder_import_encoding::kRegular {
            return j;
        }
        while j < ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::size(imports)
            && (*ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::op_index_const(imports, j)).encoding
                == (*first).encoding
            && op_eq_i8_char_traits_i8_1(
                (*ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::op_index_const(imports, j)).module,
                (*first).module,
            )
            && ((*first).encoding == wasm_module_builder_import_encoding::kCompactByModule
                || Self::SameType_WasmFunctionImport_ref(
                    ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::op_index_const(imports, j),
                    first,
                ))
        {
            j = j.wrapping_add(1);
        }
        j
    }

    #[inline]
    pub unsafe fn NextGroupEnd_WasmGlobalImport(
        imports: *const ZoneVector<WasmModuleBuilder_WasmGlobalImport>,
        i: usize,
    ) -> usize {
        let first = ZoneVector::<WasmModuleBuilder_WasmGlobalImport>::op_index_const(imports, i);
        let mut j = i.wrapping_add(1);
        if (*first).encoding == wasm_module_builder_import_encoding::kRegular {
            return j;
        }
        while j < ZoneVector::<WasmModuleBuilder_WasmGlobalImport>::size(imports)
            && (*ZoneVector::<WasmModuleBuilder_WasmGlobalImport>::op_index_const(imports, j)).encoding
                == (*first).encoding
            && op_eq_i8_char_traits_i8_1(
                (*ZoneVector::<WasmModuleBuilder_WasmGlobalImport>::op_index_const(imports, j)).module,
                (*first).module,
            )
            && ((*first).encoding == wasm_module_builder_import_encoding::kCompactByModule
                || Self::SameType(ZoneVector::<WasmModuleBuilder_WasmGlobalImport>::op_index_const(imports, j), first))
        {
            j = j.wrapping_add(1);
        }
        j
    }

    #[inline]
    pub unsafe fn SameType(
        a: *const WasmModuleBuilder_WasmGlobalImport,
        b: *const WasmModuleBuilder_WasmGlobalImport,
    ) -> bool {
        (*a).type_code == (*b).type_code && (*a).mutability == (*b).mutability
    }

    #[inline]
    pub unsafe fn SameType_WasmFunctionImport_ref(
        a: *const WasmModuleBuilder_WasmFunctionImport,
        b: *const WasmModuleBuilder_WasmFunctionImport,
    ) -> bool {
        (*a).sig_index.op_eq((*b).sig_index)
    }

    #[inline]
    pub unsafe fn WriteType(this: *mut Self, import: *const WasmModuleBuilder_WasmGlobalImport) {
        ZoneBuffer::write_u8((*this).buffer_, kExternalGlobal);
        ZoneBuffer::write_u8((*this).buffer_, (*import).type_code);
        ZoneBuffer::write_u8((*this).buffer_, if (*import).mutability { 1i32 } else { 0i32 } as u8);
    }

    #[inline]
    pub unsafe fn WriteType_WasmFunctionImport_ref(
        this: *mut Self,
        import: *const WasmModuleBuilder_WasmFunctionImport,
    ) {
        ZoneBuffer::write_u8((*this).buffer_, kExternalFunction);
        ZoneBuffer::write_u32v_ModuleTypeIndex((*this).buffer_, (*import).sig_index);
    }
}

impl WasmModuleBuilder {
    /// Writing methods.
    pub unsafe fn WriteTo(this: *const Self, mut buffer: *mut ZoneBuffer) {
        // == Emit magic =============================================================
        ZoneBuffer::write_u32(buffer, kWasmMagic);
        ZoneBuffer::write_u32(buffer, kWasmVersion);
        // == Emit types =============================================================
        // Check that the last `StartRecursiveTypeGroup()` was followed by
        // `EndRecursiveTypeGroup()`.
        if !ZoneVector::<TypeDefinition>::empty(&raw const (*this).types_) {
            let start = EmitSection(kTypeSectionCode, buffer);
            // Every recursion group occupies one type entry.
            let mut type_count = ZoneVector::<TypeDefinition>::size(&raw const (*this).types_)
                .wrapping_add(ZoneVector::<WasmModuleBuilder_RecGroup>::size(&raw const (*this).recursive_groups_));
            // Types inside recursion groups occupy no additional type entry.
            for at_1 in rt::each(
                ZoneVector::<WasmModuleBuilder_RecGroup>::begin_const(&raw const (*this).recursive_groups_),
                ZoneVector::<WasmModuleBuilder_RecGroup>::end_const(&raw const (*this).recursive_groups_),
            ) {
                let parts = *at_1;
                type_count = type_count.wrapping_sub(parts.size as usize);
            }
            ZoneBuffer::write_size(buffer, type_count);
            let mut next_rec_group: *const WasmModuleBuilder_RecGroup =
                if ZoneVector::<WasmModuleBuilder_RecGroup>::empty(&raw const (*this).recursive_groups_) {
                    std::ptr::null::<WasmModuleBuilder_RecGroup>()
                } else {
                    ZoneVector::<WasmModuleBuilder_RecGroup>::data_const(&raw const (*this).recursive_groups_)
                };
            let mut i: u32 = 0;
            while (i as usize) < ZoneVector::<TypeDefinition>::size(&raw const (*this).types_) {
                // Note: while loop, because recgroups can be empty.
                while !next_rec_group.is_null() && i == (*next_rec_group).start_index {
                    ZoneBuffer::write_u8(buffer, kWasmRecursiveTypeGroupCode);
                    ZoneBuffer::write_u32v(buffer, (*next_rec_group).size);
                    next_rec_group = if next_rec_group
                        == ZoneVector::<WasmModuleBuilder_RecGroup>::back_const(&raw const (*this).recursive_groups_)
                    {
                        std::ptr::null::<WasmModuleBuilder_RecGroup>()
                    } else {
                        next_rec_group.add(1)
                    };
                }
                let type_ = ZoneVector::<TypeDefinition>::op_index_const(&raw const (*this).types_, i as usize);
                if (*type_).supertype.base.valid() {
                    ZoneBuffer::write_u8(
                        buffer,
                        if (*type_).is_final { kWasmSubtypeFinalCode } else { kWasmSubtypeCode },
                    );
                    ZoneBuffer::write_u8(buffer, 1);
                    ZoneBuffer::write_u32v_ModuleTypeIndex(buffer, (*type_).supertype);
                } else if !(*type_).is_final {
                    ZoneBuffer::write_u8(buffer, kWasmSubtypeCode);
                    ZoneBuffer::write_u8(buffer, 0);
                }
                if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*type_).is_shared) {
                    ZoneBuffer::write_u8(buffer, kSharedFlagCode);
                }
                if TypeDefinition::is_descriptor(type_) {
                    ZoneBuffer::write_u8(buffer, kWasmDescribesCode);
                    ZoneBuffer::write_u32v_ModuleTypeIndex(buffer, (*type_).describes);
                }
                if TypeDefinition::has_descriptor(type_) {
                    ZoneBuffer::write_u8(buffer, kWasmDescriptorCode);
                    ZoneBuffer::write_u32v_ModuleTypeIndex(buffer, (*type_).descriptor);
                }
                match (*type_).kind {
                    TypeDefinition::kFunction => {
                        let sig = (*type_).function_sig;
                        ZoneBuffer::write_u8(buffer, kWasmFunctionTypeCode);
                        ZoneBuffer::write_size(buffer, Signature::<ValueType>::parameter_count(sig));
                        let range_2 = Signature::<ValueType>::parameters(sig);
                        for param in rt::values(range_2.begin(), range_2.end()) {
                            WriteValueType(buffer, &raw const param);
                        }
                        ZoneBuffer::write_size(buffer, Signature::<ValueType>::return_count(sig));
                        let range_3 = Signature::<ValueType>::returns(sig);
                        for ret_ in rt::values(range_3.begin(), range_3.end()) {
                            WriteValueType(buffer, &raw const ret_);
                        }
                    }
                    TypeDefinition::kStruct => {
                        let struct_type = *(*type_).struct_type();
                        ZoneBuffer::write_u8(buffer, kWasmStructTypeCode);
                        ZoneBuffer::write_size(
                            buffer,
                            StructTypeBase::field_count(struct_type as *const StructTypeBase) as usize,
                        );
                        let mut j: u32 = 0;
                        while j < StructTypeBase::field_count(struct_type as *const StructTypeBase) {
                            WriteValueType(buffer, &StructType::field(struct_type, j));
                            ZoneBuffer::write_u8(
                                buffer,
                                if StructTypeBase::mutability(struct_type as *const StructTypeBase, j) {
                                    1i32
                                } else {
                                    0i32
                                } as u8,
                            );
                            j = j.wrapping_add(1);
                        }
                    }
                    TypeDefinition::kArray => {
                        let array_type = *(*type_).array_type();
                        ZoneBuffer::write_u8(buffer, kWasmArrayTypeCode);
                        WriteValueType(buffer, &(*array_type).element_type());
                        ZoneBuffer::write_u8(buffer, if (*array_type).base.mutability() { 1i32 } else { 0i32 } as u8);
                    }
                    TypeDefinition::kCont => {
                        let cont_type = *(*type_).cont_type();
                        ZoneBuffer::write_u8(buffer, kWasmContTypeCode);
                        ZoneBuffer::write_u32v_ModuleTypeIndex(buffer, (*cont_type).contfun_typeindex());
                    }
                    _ => {}
                }
                i = i.wrapping_add(1);
            }
            // Handle empty recursion groups defined after all types.
            while !next_rec_group.is_null() {
                ZoneBuffer::write_u8(buffer, kWasmRecursiveTypeGroupCode);
                ZoneBuffer::write_u32v(buffer, 0);
                if next_rec_group
                    == ZoneVector::<WasmModuleBuilder_RecGroup>::back_const(&raw const (*this).recursive_groups_)
                {
                    break;
                }
                next_rec_group = next_rec_group.add(1);
            }
            FixupSection(buffer, start);
        }
        // == Emit imports ===========================================================
        if ZoneVector::<WasmModuleBuilder_WasmGlobalImport>::size(&raw const (*this).global_imports_).wrapping_add(
            ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::size(&raw const (*this).function_imports_),
        ) > 0
        {
            let start = EmitSection(kImportSectionCode, buffer);
            let mut writer = WasmModuleBuilder_ImportWriter::new(buffer);
            ZoneBuffer::write_size(
                buffer,
                writer
                    .CountGroups_WasmGlobalImport(&raw const (*this).global_imports_)
                    .wrapping_add(writer.CountGroups_WasmFunctionImport(&raw const (*this).function_imports_)),
            );
            WasmModuleBuilder_ImportWriter::Write_WasmGlobalImport(&raw mut writer, &raw const (*this).global_imports_);
            WasmModuleBuilder_ImportWriter::Write_WasmFunctionImport(
                &raw mut writer,
                &raw const (*this).function_imports_,
            );
            FixupSection(buffer, start);
        }
        // == Emit function signatures ===============================================
        let mut num_function_names: u32 = 0;
        if !ZoneVector::<*mut WasmFunctionBuilder>::empty(&raw const (*this).functions_) {
            let start = EmitSection(kFunctionSectionCode, buffer);
            ZoneBuffer::write_size(buffer, ZoneVector::<*mut WasmFunctionBuilder>::size(&raw const (*this).functions_));
            for function in rt::values(
                ZoneVector::<*mut WasmFunctionBuilder>::begin_const(&raw const (*this).functions_),
                ZoneVector::<*mut WasmFunctionBuilder>::end_const(&raw const (*this).functions_),
            ) {
                WasmFunctionBuilder::WriteSignature(function, buffer);
                if !(*function).name_.empty() {
                    num_function_names = num_function_names.wrapping_add(1);
                }
            }
            FixupSection(buffer, start);
        }
        // == Emit tables ============================================================
        if !ZoneVector::<WasmModuleBuilder_WasmTable>::empty(&raw const (*this).tables_) {
            let start = EmitSection(kTableSectionCode, buffer);
            ZoneBuffer::write_size(buffer, ZoneVector::<WasmModuleBuilder_WasmTable>::size(&raw const (*this).tables_));
            for table in rt::each(
                ZoneVector::<WasmModuleBuilder_WasmTable>::begin_const(&raw const (*this).tables_),
                ZoneVector::<WasmModuleBuilder_WasmTable>::end_const(&raw const (*this).tables_),
            ) {
                if __Cr_optional_15d95::<WasmInitExpr>::__Cr_to_bool_const_7821f(&raw const (*table).init) {
                    ZoneBuffer::write_u8(buffer, 0x40); // table-with-initializer
                    ZoneBuffer::write_u8(buffer, 0); // reserved byte
                }
                WriteValueType(buffer, &raw const (*table).type_);
                let limits_byte = (if WasmModuleBuilder_WasmTable::is_table64(table) { 4i32 } else { 0i32 }
                    | if (*table).is_shared { 2 } else { 0 }
                    | if (*table).has_maximum { 1 } else { 0 }) as u8;
                ZoneBuffer::write_u8(buffer, limits_byte);
                let WriteValToBuffer = WasmModuleBuilder_WriteTo_Lambda_855 { table, buffer: &raw mut buffer };
                WasmModuleBuilder_WriteTo_Lambda_855::call(&raw const WriteValToBuffer, (*table).min_size);
                if (*table).has_maximum {
                    WasmModuleBuilder_WriteTo_Lambda_855::call(&raw const WriteValToBuffer, (*table).max_size);
                }
                if __Cr_optional_15d95::<WasmInitExpr>::__Cr_to_bool_const_7821f(&raw const (*table).init) {
                    WriteInitializerExpression(
                        buffer,
                        __Cr_optional_15d95::<WasmInitExpr>::__Cr_op_deref_const_b74bd(&raw const (*table).init),
                    );
                }
            }
            FixupSection(buffer, start);
        }
        // == Emit memory declaration ================================================
        if !ZoneVector::<WasmModuleBuilder_WasmMemory>::empty(&raw const (*this).memories_) {
            let start = EmitSection(kMemorySectionCode, buffer);
            ZoneBuffer::write_size(
                buffer,
                ZoneVector::<WasmModuleBuilder_WasmMemory>::size(&raw const (*this).memories_),
            );
            for memory in rt::each(
                ZoneVector::<WasmModuleBuilder_WasmMemory>::begin_const(&raw const (*this).memories_),
                ZoneVector::<WasmModuleBuilder_WasmMemory>::end_const(&raw const (*this).memories_),
            ) {
                let limits_byte = (if (*memory).is_memory64() { 4i32 } else { 0i32 }
                    | if (*memory).is_shared { 2 } else { 0 }
                    | if (*memory).has_max_pages { 1 } else { 0 }) as u8;
                ZoneBuffer::write_u8(buffer, limits_byte);
                let WriteValToBuffer = WasmModuleBuilder_WriteTo_Lambda_878 { memory, buffer: &raw mut buffer };
                WasmModuleBuilder_WriteTo_Lambda_878::call(&raw const WriteValToBuffer, (*memory).min_pages);
                if (*memory).has_max_pages {
                    WasmModuleBuilder_WriteTo_Lambda_878::call(&raw const WriteValToBuffer, (*memory).max_pages);
                }
            }
            FixupSection(buffer, start);
        }
        // == Emit event section =====================================================
        if !ZoneVector::<ModuleTypeIndex>::empty(&raw const (*this).tags_) {
            let start = EmitSection(kTagSectionCode, buffer);
            ZoneBuffer::write_size(buffer, ZoneVector::<ModuleTypeIndex>::size(&raw const (*this).tags_));
            for type_ in rt::values(
                ZoneVector::<ModuleTypeIndex>::begin_const(&raw const (*this).tags_),
                ZoneVector::<ModuleTypeIndex>::end_const(&raw const (*this).tags_),
            ) {
                ZoneBuffer::write_u32v(buffer, kExceptionAttribute);
                ZoneBuffer::write_u32v_ModuleTypeIndex(buffer, type_);
            }
            FixupSection(buffer, start);
        }
        // == Emit globals ===========================================================
        if !ZoneVector::<WasmModuleBuilder_WasmGlobal>::empty(&raw const (*this).globals_) {
            let start = EmitSection(kGlobalSectionCode, buffer);
            ZoneBuffer::write_size(
                buffer,
                ZoneVector::<WasmModuleBuilder_WasmGlobal>::size(&raw const (*this).globals_),
            );
            for global in rt::each(
                ZoneVector::<WasmModuleBuilder_WasmGlobal>::begin_const(&raw const (*this).globals_),
                ZoneVector::<WasmModuleBuilder_WasmGlobal>::end_const(&raw const (*this).globals_),
            ) {
                WriteValueType(buffer, &raw const (*global).type_);
                ZoneBuffer::write_u8(buffer, if (*global).mutability { 1i32 } else { 0i32 } as u8);
                WriteInitializerExpression(buffer, &raw const (*global).init);
            }
            FixupSection(buffer, start);
        }
        // == Emit exports ===========================================================
        if !ZoneVector::<WasmModuleBuilder_WasmExport>::empty(&raw const (*this).exports_) {
            let start = EmitSection(kExportSectionCode, buffer);
            ZoneBuffer::write_size(
                buffer,
                ZoneVector::<WasmModuleBuilder_WasmExport>::size(&raw const (*this).exports_),
            );
            for ex in rt::values(
                ZoneVector::<WasmModuleBuilder_WasmExport>::begin_const(&raw const (*this).exports_),
                ZoneVector::<WasmModuleBuilder_WasmExport>::end_const(&raw const (*this).exports_),
            ) {
                ZoneBuffer::write_string(buffer, ex.name);
                ZoneBuffer::write_u8(buffer, ex.kind);
                match ex.kind {
                    kExternalFunction => {
                        ZoneBuffer::write_size(
                            buffer,
                            (ex.index as usize).wrapping_add(ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::size(
                                &raw const (*this).function_imports_,
                            )),
                        );
                    }
                    kExternalGlobal => {
                        ZoneBuffer::write_size(
                            buffer,
                            (ex.index as usize).wrapping_add(ZoneVector::<WasmModuleBuilder_WasmGlobalImport>::size(
                                &raw const (*this).global_imports_,
                            )),
                        );
                    }
                    kExternalMemory | kExternalTable => {
                        // The WasmModuleBuilder doesn't support importing tables or memories
                        // yet, so there is no index offset to add.
                        ZoneBuffer::write_size(buffer, ex.index as usize);
                    }
                    kExternalTag | kExternalExactFunction => {
                        rt::fatal!(V8_Fatal, c"unreachable code");
                    }
                    _ => {}
                }
            }
            FixupSection(buffer, start);
        }
        // == Emit start function index ==============================================
        if (*this).start_function_index_ >= 0 {
            let start = EmitSection(kStartSectionCode, buffer);
            ZoneBuffer::write_size(
                buffer,
                ((*this).start_function_index_ as usize).wrapping_add(
                    ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::size(&raw const (*this).function_imports_),
                ),
            );
            FixupSection(buffer, start);
        }
        // == Emit element segments ==================================================
        if !ZoneVector::<WasmModuleBuilder_WasmElemSegment>::empty(&raw const (*this).element_segments_) {
            let start = EmitSection(kElementSectionCode, buffer);
            ZoneBuffer::write_size(
                buffer,
                ZoneVector::<WasmModuleBuilder_WasmElemSegment>::size(&raw const (*this).element_segments_),
            );
            for segment in rt::each(
                ZoneVector::<WasmModuleBuilder_WasmElemSegment>::begin_const(&raw const (*this).element_segments_),
                ZoneVector::<WasmModuleBuilder_WasmElemSegment>::end_const(&raw const (*this).element_segments_),
            ) {
                let is_active = (*segment).status == WasmModuleBuilder_WasmElemSegment::kStatusActive;
                // We pick the most general syntax, i.e., we always explicitly emit the
                // table index and the type, and use the expressions-as-elements syntax.
                // The initial byte is one of 0x05, 0x06, and 0x07.
                let kind_mask = if (*segment).status == WasmModuleBuilder_WasmElemSegment::kStatusActive {
                    2i32
                } else if (*segment).status == WasmModuleBuilder_WasmElemSegment::kStatusDeclarative {
                    3i32
                } else {
                    1i32
                } as u8;
                let expressions_as_elements_mask: u8 = 4;
                ZoneBuffer::write_u8(buffer, kind_mask | expressions_as_elements_mask);
                if is_active {
                    ZoneBuffer::write_u32v(buffer, (*segment).table_index);
                    WriteInitializerExpression(buffer, &raw const (*segment).offset);
                }
                WriteValueType(buffer, &raw const (*segment).type_);
                ZoneBuffer::write_size(
                    buffer,
                    ZoneVector::<WasmModuleBuilder_WasmElemSegment_Entry>::size(&raw const (*segment).entries),
                );
                for entry in rt::values(
                    ZoneVector::<WasmModuleBuilder_WasmElemSegment_Entry>::begin_const(&raw const (*segment).entries),
                    ZoneVector::<WasmModuleBuilder_WasmElemSegment_Entry>::end_const(&raw const (*segment).entries),
                ) {
                    let opcode = if entry.kind == WasmModuleBuilder_WasmElemSegment_Entry::kGlobalGetEntry {
                        kExprGlobalGet
                    } else if entry.kind == WasmModuleBuilder_WasmElemSegment_Entry::kRefFuncEntry {
                        kExprRefFunc
                    } else {
                        kExprRefNull
                    } as u8;
                    ZoneBuffer::write_u8(buffer, opcode);
                    ZoneBuffer::write_u32v(buffer, entry.index);
                    ZoneBuffer::write_u8(buffer, kExprEnd as u8);
                }
            }
            FixupSection(buffer, start);
        }
        // == Emit data segment count section ========================================
        if any_of_const_WasmDataSegment_ptr_Lambda(
            ZoneVector::<WasmModuleBuilder_WasmDataSegment>::begin_const(&raw const (*this).data_segments_),
            ZoneVector::<WasmModuleBuilder_WasmDataSegment>::end_const(&raw const (*this).data_segments_),
            WasmModuleBuilder_WriteTo_Lambda_989 { _empty: 0 },
        ) {
            ZoneBuffer::write_u8(buffer, kDataCountSectionCode as u8);
            ZoneBuffer::write_u32v(buffer, 1); // section length
            ZoneBuffer::write_u32v(
                buffer,
                ZoneVector::<WasmModuleBuilder_WasmDataSegment>::size(&raw const (*this).data_segments_) as u32,
            );
        }
        // == Emit code ==============================================================
        if !ZoneVector::<*mut WasmFunctionBuilder>::empty(&raw const (*this).functions_) {
            let start = EmitSection(kCodeSectionCode, buffer);
            ZoneBuffer::write_size(buffer, ZoneVector::<*mut WasmFunctionBuilder>::size(&raw const (*this).functions_));
            for function in rt::values(
                ZoneVector::<*mut WasmFunctionBuilder>::begin_const(&raw const (*this).functions_),
                ZoneVector::<*mut WasmFunctionBuilder>::end_const(&raw const (*this).functions_),
            ) {
                WasmFunctionBuilder::WriteBody(function, buffer);
            }
            FixupSection(buffer, start);
        }
        // == Emit data segments =====================================================
        if !ZoneVector::<WasmModuleBuilder_WasmDataSegment>::empty(&raw const (*this).data_segments_) {
            let start = EmitSection(kDataSectionCode, buffer);
            ZoneBuffer::write_size(
                buffer,
                ZoneVector::<WasmModuleBuilder_WasmDataSegment>::size(&raw const (*this).data_segments_),
            );
            for at_13 in rt::each(
                ZoneVector::<WasmModuleBuilder_WasmDataSegment>::begin_const(&raw const (*this).data_segments_),
                ZoneVector::<WasmModuleBuilder_WasmDataSegment>::end_const(&raw const (*this).data_segments_),
            ) {
                rt::local!(segment, WasmModuleBuilder_WasmDataSegment);
                WasmModuleBuilder_WasmDataSegment::wasm_ctor_WasmDataSegment_ref_d26f7(segment, at_13);
                if (*segment).is_active {
                    ZoneBuffer::write_u8(buffer, 0); // linear memory segment
                    ZoneBuffer::write_u8(buffer, kExprI32Const as u8); // constant expression for dest
                    ZoneBuffer::write_u32v(buffer, (*segment).dest);
                    ZoneBuffer::write_u8(buffer, kExprEnd as u8);
                } else {
                    ZoneBuffer::write_u8(buffer, kPassive);
                }
                ZoneBuffer::write_u32v(buffer, ZoneVector::<u8>::size(&raw const (*segment).data) as u32);
                ZoneBuffer::write(
                    buffer,
                    ZoneVector::<u8>::data(&raw mut (*segment).data),
                    ZoneVector::<u8>::size(&raw const (*segment).data),
                );
            }
            FixupSection(buffer, start);
        }
        // == Emit names =============================================================
        if num_function_names > 0
            || !ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::empty(&raw const (*this).function_imports_)
        {
            // Emit the section code.
            ZoneBuffer::write_u8(buffer, kUnknownSectionCode as u8);
            // Emit a placeholder for the length.
            let start = ZoneBuffer::reserve_u32v(buffer);
            // Emit the section string.
            ZoneBuffer::write_string(
                buffer,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"name".as_ptr(),
                    __size_: 4,
                    _of: std::marker::PhantomData,
                },
            );
            // Emit a subsection for the function names.
            ZoneBuffer::write_u8(buffer, kFunctionCode);
            // Emit a placeholder for the subsection length.
            let functions_start = ZoneBuffer::reserve_u32v(buffer);
            // Emit the function names.
            // Imports are always named.
            let num_imports =
                ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::size(&raw const (*this).function_imports_) as u32;
            ZoneBuffer::write_size(buffer, num_imports.wrapping_add(num_function_names) as usize);
            let mut function_index: u32 = 0;
            while function_index < num_imports {
                let import = ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::op_index_const(
                    &raw const (*this).function_imports_,
                    function_index as usize,
                );
                ZoneBuffer::write_u32v(buffer, function_index);
                ZoneBuffer::write_string(buffer, (*import).name);
                function_index = function_index.wrapping_add(1);
            }
            if num_function_names > 0 {
                for function in rt::values(
                    ZoneVector::<*mut WasmFunctionBuilder>::begin_const(&raw const (*this).functions_),
                    ZoneVector::<*mut WasmFunctionBuilder>::end_const(&raw const (*this).functions_),
                ) {
                    if !(*function).name_.empty() {
                        ZoneBuffer::write_u32v(buffer, function_index);
                        ZoneBuffer::write_string(buffer, (*function).name_);
                    }
                    function_index = function_index.wrapping_add(1);
                }
            }
            FixupSection(buffer, functions_start);
            FixupSection(buffer, start);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilder_WriteTo_Lambda_855 {
    pub table: *const WasmModuleBuilder_WasmTable,
    pub buffer: *mut *mut ZoneBuffer,
}

impl WasmModuleBuilder_WriteTo_Lambda_855 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: u32) {
        if WasmModuleBuilder_WasmTable::is_table64((*this).table) {
            ZoneBuffer::write_u64v(*(*this).buffer, val as usize);
        } else {
            ZoneBuffer::write_u32v(*(*this).buffer, val);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilder_WriteTo_Lambda_878 {
    pub memory: *const WasmModuleBuilder_WasmMemory,
    pub buffer: *mut *mut ZoneBuffer,
}

impl WasmModuleBuilder_WriteTo_Lambda_878 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: u32) {
        if (*(*this).memory).is_memory64() {
            ZoneBuffer::write_u64v(*(*this).buffer, val as usize);
        } else {
            ZoneBuffer::write_u32v(*(*this).buffer, val);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilder_WriteTo_Lambda_989 {
    pub _empty: u8,
}

impl WasmModuleBuilder_WriteTo_Lambda_989 {
    #[inline]
    pub unsafe fn call(this: *const Self, segment: *const WasmModuleBuilder_WasmDataSegment) -> bool {
        !(*segment).is_active
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneBuffer {
    pub zone_: *mut Zone,
    pub buffer_: *mut u8,
    pub pos_: *mut u8,
    pub end_: *mut u8,
}

impl ZoneBuffer {
    pub const kInitialSize: usize = 1024;

    #[inline]
    pub unsafe fn new(zone: *mut Zone, initial: usize) -> Self {
        let mut this = Self {
            zone_: zone,
            buffer_: Zone::AllocateArray::<u8>(zone, initial),
            pos_: std::ptr::null_mut::<u8>(),
            end_: std::ptr::null_mut::<u8>(),
        };
        this.pos_ = this.buffer_;
        this.end_ = this.buffer_.add(initial);
        this
    }

    #[inline]
    pub unsafe fn write_u8(this: *mut Self, x: u8) {
        Self::EnsureSpace(this, 1);
        let v_1 = (*this).pos_;
        (*this).pos_ = v_1.add(1);
        *v_1 = x;
    }

    #[inline]
    pub unsafe fn write_u32(this: *mut Self, x: u32) {
        Self::EnsureSpace(this, 4);
        WriteLittleEndianValue_usize::<u32>((*this).pos_ as usize, x);
        (*this).pos_ = (*this).pos_.add(4);
    }

    #[inline]
    pub unsafe fn write_u64(this: *mut Self, x: usize) {
        Self::EnsureSpace(this, 8);
        WriteLittleEndianValue_usize::<usize>((*this).pos_ as usize, x);
        (*this).pos_ = (*this).pos_.add(8);
    }

    #[inline]
    pub unsafe fn write_u32v(this: *mut Self, val: u32) {
        Self::EnsureSpace(this, kMaxVarInt32Size);
        LEBHelper::write_u32v(&raw mut (*this).pos_, val);
    }

    #[inline]
    pub unsafe fn write_u32v_ModuleTypeIndex(this: *mut Self, index: ModuleTypeIndex) {
        Self::write_u32v(this, index.base.index);
    }

    #[inline]
    pub unsafe fn write_i32v(this: *mut Self, val: i32) {
        Self::EnsureSpace(this, kMaxVarInt32Size);
        LEBHelper::write_i32v(&raw mut (*this).pos_, val);
    }

    #[inline]
    pub unsafe fn write_u64v(this: *mut Self, val: usize) {
        Self::EnsureSpace(this, kMaxVarInt64Size);
        LEBHelper::write_u64v(&raw mut (*this).pos_, val);
    }

    #[inline]
    pub unsafe fn write_i64v(this: *mut Self, val: isize) {
        Self::EnsureSpace(this, kMaxVarInt64Size);
        LEBHelper::write_i64v(&raw mut (*this).pos_, val);
    }

    #[inline]
    pub unsafe fn write_size(this: *mut Self, val: usize) {
        Self::EnsureSpace(this, kMaxVarInt32Size);
        LEBHelper::write_u32v(&raw mut (*this).pos_, val as u32);
    }

    #[inline]
    pub unsafe fn write_f32(this: *mut Self, val: f32) {
        Self::write_u32(this, base_bit_cast_T_144_2b5b3::<f32, u32>(&raw const val));
    }

    #[inline]
    pub unsafe fn write_f64(this: *mut Self, val: f64) {
        Self::write_u64(this, base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const val));
    }

    #[inline]
    pub unsafe fn write(this: *mut Self, data: *const u8, size: usize) {
        if size == 0 {
            return;
        }
        Self::EnsureSpace(this, size);
        rt::memcpy((*this).pos_ as *mut rt::c_void, data as *const rt::c_void, size);
        (*this).pos_ = (*this).pos_.add(size);
    }

    #[inline]
    pub unsafe fn write_string(this: *mut Self, name: basic_string_view<i8, char_traits_i8>) {
        Self::write_size(this, name.size());
        Self::write(this, name.data() as *const u8, name.size());
    }

    #[inline]
    pub unsafe fn reserve_u32v(this: *mut Self) -> usize {
        let off = Self::offset(this);
        Self::EnsureSpace(this, kMaxVarInt32Size);
        (*this).pos_ = (*this).pos_.add(kMaxVarInt32Size);
        off
    }

    /// Patch a (padded) u32v at the given offset to be the given value.
    #[inline]
    pub unsafe fn patch_u32v(this: *mut Self, offset: usize, mut val: u32) {
        let mut ptr = (*this).buffer_.add(offset);
        let mut pos: usize = 0;
        while pos != kPaddedVarInt32Size {
            let next = val >> 7;
            let out = (val & 0x7f) as u8;
            if pos != kPaddedVarInt32Size - 1 {
                let v_1 = ptr;
                ptr = v_1.add(1);
                *v_1 = 0x80 | out;
                val = next;
            } else {
                let v_2 = ptr;
                ptr = v_2.add(1);
                *v_2 = out;
            }
            pos = pos.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn patch_u8(this: *mut Self, offset: usize, val: u8) { *(*this).buffer_.add(offset) = val; }

    #[inline]
    pub unsafe fn offset(this: *const Self) -> usize { rt::ptr_diff((*this).pos_, (*this).buffer_) as usize }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).pos_, (*this).buffer_) as usize }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut u8 { (*this).buffer_ }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut u8 { (*this).buffer_ }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut u8 { (*this).pos_ }

    #[inline]
    pub unsafe fn EnsureSpace(this: *mut Self, size: usize) {
        if (*this).pos_.add(size) > (*this).end_ {
            let new_size = size.wrapping_add(rt::ptr_diff((*this).end_, (*this).buffer_).wrapping_mul(2) as usize);
            let new_buffer = Zone::AllocateArray::<u8>((*this).zone_, new_size);
            rt::memcpy(
                new_buffer as *mut rt::c_void,
                (*this).buffer_ as *const rt::c_void,
                rt::ptr_diff((*this).pos_, (*this).buffer_) as usize,
            );
            (*this).pos_ = new_buffer.offset(rt::ptr_diff((*this).pos_, (*this).buffer_));
            (*this).buffer_ = new_buffer;
            (*this).end_ = new_buffer.add(new_size);
        }
    }

    #[inline]
    pub unsafe fn Truncate(this: *mut Self, size: usize) { (*this).pos_ = (*this).buffer_.add(size); }

    #[inline]
    pub unsafe fn pos_ptr(this: *mut Self) -> *mut *mut u8 { &raw mut (*this).pos_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunctionBuilder {
    pub builder_: *mut WasmModuleBuilder,
    pub locals_: LocalDeclEncoder,
    pub signature_index_: ModuleTypeIndex,
    pub func_index_: u32,
    pub body_: ZoneBuffer,
    pub name_: basic_string_view<i8, char_traits_i8>,
    pub i32_temps_: ZoneVector<u32>,
    pub i64_temps_: ZoneVector<u32>,
    pub f32_temps_: ZoneVector<u32>,
    pub f64_temps_: ZoneVector<u32>,
    pub direct_calls_: ZoneVector<WasmFunctionBuilder_DirectCallIndex>,
}

impl WasmFunctionBuilder {
    /// Some instructions need an "s33" heaptype immediate.
    #[inline]
    pub unsafe fn EmitI32V_ModuleTypeIndex(this: *mut Self, index: ModuleTypeIndex) {
        Self::EmitI32V(this, index.base.index as i32);
    }

    /// Some instructions need a u32 type index immediate.
    #[inline]
    pub unsafe fn EmitU32V_ModuleTypeIndex(this: *mut Self, index: ModuleTypeIndex) {
        Self::EmitU32V(this, index.base.index);
    }

    #[inline]
    pub unsafe fn EmitWithU32V_ModuleTypeIndex(this: *mut Self, opcode: WasmOpcode, index: ModuleTypeIndex) {
        Self::EmitWithU32V(this, opcode, index.base.index);
    }

    #[inline]
    pub unsafe fn builder(this: *const Self) -> *mut WasmModuleBuilder { (*this).builder_ }

    #[inline]
    pub unsafe fn func_index(this: *const Self) -> u32 { (*this).func_index_ }

    #[inline]
    pub unsafe fn sig_index(this: *const Self) -> ModuleTypeIndex { (*this).signature_index_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunctionBuilder_DirectCallIndex {
    pub offset: usize,
    pub direct_index: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilder {
    pub zone_: *mut Zone,
    pub types_: ZoneVector<TypeDefinition>,
    pub function_imports_: ZoneVector<WasmModuleBuilder_WasmFunctionImport>,
    pub global_imports_: ZoneVector<WasmModuleBuilder_WasmGlobalImport>,
    pub exports_: ZoneVector<WasmModuleBuilder_WasmExport>,
    pub functions_: ZoneVector<*mut WasmFunctionBuilder>,
    pub tables_: ZoneVector<WasmModuleBuilder_WasmTable>,
    pub memories_: ZoneVector<WasmModuleBuilder_WasmMemory>,
    pub data_segments_: ZoneVector<WasmModuleBuilder_WasmDataSegment>,
    pub element_segments_: ZoneVector<WasmModuleBuilder_WasmElemSegment>,
    pub globals_: ZoneVector<WasmModuleBuilder_WasmGlobal>,
    pub tags_: ZoneVector<ModuleTypeIndex>,
    pub signature_map_: ZoneUnorderedMap_FunctionSig_ModuleTypeIndex,
    pub current_recursive_group_start_: i32,
    pub recursive_groups_: ZoneVector<WasmModuleBuilder_RecGroup>,
    pub start_function_index_: i32,
}

impl rt::Destroy for WasmModuleBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmModuleBuilder) { WasmModuleBuilder::dtor(this) }
}

impl WasmModuleBuilder {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ZoneUnorderedMap_FunctionSig_ModuleTypeIndex::internal_dtor_01029(&raw mut (*this).signature_map_);
    }
}

/// Static representation of wasm element segment (table initializer). This is
/// different than the version in wasm-module.h.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilder_WasmElemSegment {
    pub type_: ValueType,
    pub table_index: u32,
    pub offset: WasmInitExpr,
    pub entries: ZoneVector<WasmModuleBuilder_WasmElemSegment_Entry>,
    pub status: WasmModuleBuilder_WasmElemSegment_Status,
}

pub type WasmModuleBuilder_WasmElemSegment_Status = u32;
impl WasmModuleBuilder_WasmElemSegment {
    /// copied automatically during instantiation.
    pub const kStatusActive: WasmModuleBuilder_WasmElemSegment_Status = 0;
    /// copied explicitly after instantiation.
    pub const kStatusPassive: WasmModuleBuilder_WasmElemSegment_Status = 1;
    /// purely declarative and never copied.
    pub const kStatusDeclarative: WasmModuleBuilder_WasmElemSegment_Status = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilder_WasmElemSegment_Entry {
    pub kind: WasmModuleBuilder_WasmElemSegment_Entry_Kind,
    pub index: u32,
}

pub type WasmModuleBuilder_WasmElemSegment_Entry_Kind = u32;
impl WasmModuleBuilder_WasmElemSegment_Entry {
    pub const kGlobalGetEntry: WasmModuleBuilder_WasmElemSegment_Entry_Kind = 0;
    pub const kRefFuncEntry: WasmModuleBuilder_WasmElemSegment_Entry_Kind = 1;
    pub const kRefNullEntry: WasmModuleBuilder_WasmElemSegment_Entry_Kind = 2;

    #[inline]
    pub unsafe fn new(kind: WasmModuleBuilder_WasmElemSegment_Entry_Kind, index: u32) -> Self { Self { kind, index } }
}

impl WasmModuleBuilder_WasmElemSegment {
    /// Construct an active segment.
    #[inline]
    pub unsafe fn ctor_Zone_ptr_ValueType_u32_WasmInitExpr(
        this: *mut Self,
        zone: *mut Zone,
        type_: ValueType,
        table_index: u32,
        offset: WasmInitExpr,
    ) {
        (*this).type_ = type_;
        (*this).table_index = table_index;
        (*this).offset = offset;
        (*this).entries = ZoneVector::<WasmModuleBuilder_WasmElemSegment_Entry>::new(zone);
        (*this).status = Self::kStatusActive;
    }

    /// Construct a passive or declarative segment, which has no table
    /// index or offset.
    #[inline]
    pub unsafe fn ctor_Zone_ptr_ValueType_bool_WasmInitExpr(
        this: *mut Self,
        zone: *mut Zone,
        type_: ValueType,
        declarative: bool,
        offset: WasmInitExpr,
    ) {
        (*this).type_ = type_;
        (*this).table_index = 0;
        (*this).offset = offset;
        (*this).entries = ZoneVector::<WasmModuleBuilder_WasmElemSegment_Entry>::new(zone);
        (*this).status = if declarative { Self::kStatusDeclarative } else { Self::kStatusPassive };
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *mut Self) {
        (*this).type_ = (*p1).type_;
        (*this).table_index = (*p1).table_index;
        (*this).offset = (*p1).offset;
        ZoneVector::<WasmModuleBuilder_WasmElemSegment_Entry>::internal_ctor_T_526a1(
            &raw mut (*this).entries,
            &raw mut (*p1).entries,
        );
        (*this).status = (*p1).status;
    }
}

pub type WasmModuleBuilder_ImportEncoding = u8;
pub mod wasm_module_builder_import_encoding {
    pub const kRegular: u8 = 0;
    pub const kCompactByModule: u8 = 1;
    pub const kCompactByModuleAndType: u8 = 2;
}

impl WasmModuleBuilder {
    #[inline]
    pub unsafe fn AddExport(
        this: *mut Self,
        name: basic_string_view<i8, char_traits_i8>,
        builder: *mut WasmFunctionBuilder,
    ) {
        Self::AddExport_ImportExportKindCode(this, name, kExternalFunction, WasmFunctionBuilder::func_index(builder));
    }

    /// Start a recursive type group; must be followed by `EndRecursiveTypeGroup()`
    /// after adding all types of the recursion group.
    #[inline]
    pub unsafe fn StartRecursiveTypeGroup(this: *mut Self) {
        (*this).current_recursive_group_start_ =
            checked_cast_i32_CheckOnFailure_usize(ZoneVector::<TypeDefinition>::size(&raw const (*this).types_));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn EndRecursiveTypeGroup(this: *mut Self) {
        // Make sure we are in a recursive group.
        let mut num_types_in_recgroup = checked_cast_u32_CheckOnFailure_usize(
            ZoneVector::<TypeDefinition>::size(&raw const (*this).types_)
                .wrapping_sub((*this).current_recursive_group_start_ as usize),
        );
        ZoneVector::<WasmModuleBuilder_RecGroup>::emplace_back_i32_ref_u32_ref(
            &raw mut (*this).recursive_groups_,
            &raw mut (*this).current_recursive_group_start_,
            &raw mut num_types_in_recgroup,
        );
        (*this).current_recursive_group_start_ = -1;
    }

    #[inline]
    pub unsafe fn AddRecursiveTypeGroup(this: *mut Self, mut start: u32, mut size: u32) {
        ZoneVector::<WasmModuleBuilder_RecGroup>::emplace_back_u32_ref_u32_ref(
            &raw mut (*this).recursive_groups_,
            &raw mut start,
            &raw mut size,
        );
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn GetTableType(this: *mut Self, index: u32) -> ValueType {
        (*ZoneVector::<WasmModuleBuilder_WasmTable>::op_index(&raw mut (*this).tables_, index as usize)).type_
    }

    #[inline]
    pub unsafe fn IsSignature(this: *mut Self, index: u32) -> bool {
        (*ZoneVector::<TypeDefinition>::op_index(&raw mut (*this).types_, index as usize)).kind
            == TypeDefinition::kFunction
    }

    #[inline]
    pub unsafe fn IsSignature_ModuleTypeIndex(this: *mut Self, index: ModuleTypeIndex) -> bool {
        Self::IsSignature(this, index.base.index)
    }

    /// Useful both for retrieving generated types, and for setting rarely-used
    /// fields on recently added types.
    /// This is UNSAFE in the sense that the pointer becomes stale if more types
    /// are added. (We could devise a more robust mechanism, but for fuzzer-only
    /// code we don't want to over-engineer it.)
    #[inline]
    pub unsafe fn GetType_Unsafe(this: *mut Self, index: ModuleTypeIndex) -> *mut TypeDefinition {
        ZoneVector::<TypeDefinition>::op_index(&raw mut (*this).types_, index.base.index as usize)
    }

    #[inline]
    pub unsafe fn GetSignature(this: *mut Self, index: u32) -> *const Signature<ValueType> {
        (*ZoneVector::<TypeDefinition>::op_index(&raw mut (*this).types_, index as usize)).function_sig
    }

    #[inline]
    pub unsafe fn GetSignature_ModuleTypeIndex(this: *mut Self, index: ModuleTypeIndex) -> *const Signature<ValueType> {
        Self::GetSignature(this, index.base.index)
    }

    #[inline]
    pub unsafe fn IsStructType(this: *mut Self, index: u32) -> bool {
        (*ZoneVector::<TypeDefinition>::op_index(&raw mut (*this).types_, index as usize)).kind
            == TypeDefinition::kStruct
    }

    #[inline]
    pub unsafe fn IsStructType_ModuleTypeIndex(this: *mut Self, index: ModuleTypeIndex) -> bool {
        Self::IsStructType(this, index.base.index)
    }

    #[inline]
    pub unsafe fn GetStructType(this: *mut Self, index: u32) -> *const StructType {
        *(*ZoneVector::<TypeDefinition>::op_index(&raw mut (*this).types_, index as usize)).struct_type()
    }

    #[inline]
    pub unsafe fn GetStructType_ModuleTypeIndex(this: *mut Self, index: ModuleTypeIndex) -> *const StructType {
        Self::GetStructType(this, index.base.index)
    }

    #[inline]
    pub unsafe fn IsArrayType(this: *mut Self, index: u32) -> bool {
        (*ZoneVector::<TypeDefinition>::op_index(&raw mut (*this).types_, index as usize)).kind
            == TypeDefinition::kArray
    }

    #[inline]
    pub unsafe fn IsArrayType_ModuleTypeIndex(this: *mut Self, index: ModuleTypeIndex) -> bool {
        Self::IsArrayType(this, index.base.index)
    }

    #[inline]
    pub unsafe fn GetArrayType(this: *mut Self, index: u32) -> *const ArrayType {
        *(*ZoneVector::<TypeDefinition>::op_index(&raw mut (*this).types_, index as usize)).array_type()
    }

    #[inline]
    pub unsafe fn GetArrayType_ModuleTypeIndex(this: *mut Self, index: ModuleTypeIndex) -> *const ArrayType {
        Self::GetArrayType(this, index.base.index)
    }

    #[inline]
    pub unsafe fn GetSuperType(this: *mut Self, index: u32) -> ModuleTypeIndex {
        (*ZoneVector::<TypeDefinition>::op_index(&raw mut (*this).types_, index as usize)).supertype
    }

    #[inline]
    pub unsafe fn HasDescriptor(this: *mut Self, index: ModuleTypeIndex) -> bool {
        TypeDefinition::has_descriptor(ZoneVector::<TypeDefinition>::op_index(
            &raw mut (*this).types_,
            index.base.index as usize,
        ))
    }

    #[inline]
    pub unsafe fn GetDescriptor(this: *mut Self, index: ModuleTypeIndex) -> ModuleTypeIndex {
        (*ZoneVector::<TypeDefinition>::op_index(&raw mut (*this).types_, index.base.index as usize)).descriptor
    }

    #[inline]
    pub unsafe fn GetFunction(this: *mut Self, index: u32) -> *mut WasmFunctionBuilder {
        *ZoneVector::<*mut WasmFunctionBuilder>::op_index(&raw mut (*this).functions_, index as usize)
    }

    #[inline]
    pub unsafe fn NumTags(this: *mut Self) -> i32 {
        checked_cast_i32_CheckOnFailure_usize(ZoneVector::<ModuleTypeIndex>::size(&raw const (*this).tags_))
    }

    #[inline]
    pub unsafe fn NumTypes(this: *mut Self) -> i32 {
        checked_cast_i32_CheckOnFailure_usize(ZoneVector::<TypeDefinition>::size(&raw const (*this).types_))
    }

    #[inline]
    pub unsafe fn NumTables(this: *mut Self) -> i32 {
        checked_cast_i32_CheckOnFailure_usize(ZoneVector::<WasmModuleBuilder_WasmTable>::size(
            &raw const (*this).tables_,
        ))
    }

    #[inline]
    pub unsafe fn NumMemories(this: *mut Self) -> i32 {
        checked_cast_i32_CheckOnFailure_usize(ZoneVector::<WasmModuleBuilder_WasmMemory>::size(
            &raw const (*this).memories_,
        ))
    }

    #[inline]
    pub unsafe fn NumGlobals(this: *mut Self) -> i32 {
        checked_cast_i32_CheckOnFailure_usize(ZoneVector::<WasmModuleBuilder_WasmGlobal>::size(
            &raw const (*this).globals_,
        ))
    }

    #[inline]
    pub unsafe fn NumImportedFunctions(this: *mut Self) -> i32 {
        checked_cast_i32_CheckOnFailure_usize(ZoneVector::<WasmModuleBuilder_WasmFunctionImport>::size(
            &raw const (*this).function_imports_,
        ))
    }

    #[inline]
    pub unsafe fn NumDeclaredFunctions(this: *mut Self) -> i32 {
        checked_cast_i32_CheckOnFailure_usize(ZoneVector::<*mut WasmFunctionBuilder>::size(
            &raw const (*this).functions_,
        ))
    }

    #[inline]
    pub unsafe fn NumDataSegments(this: *mut Self) -> i32 {
        checked_cast_i32_CheckOnFailure_usize(ZoneVector::<WasmModuleBuilder_WasmDataSegment>::size(
            &raw const (*this).data_segments_,
        ))
    }

    #[inline]
    pub unsafe fn IsMemory64(this: *mut Self, index: u32) -> bool {
        (*ZoneVector::<WasmModuleBuilder_WasmMemory>::op_index(&raw mut (*this).memories_, index as usize))
            .is_memory64()
    }

    #[inline]
    pub unsafe fn IsTable64(this: *mut Self, index: u32) -> bool {
        WasmModuleBuilder_WasmTable::is_table64(ZoneVector::<WasmModuleBuilder_WasmTable>::op_index(
            &raw mut (*this).tables_,
            index as usize,
        ))
    }

    #[inline]
    pub unsafe fn GetTagType(this: *mut Self, index: i32) -> *const Signature<ValueType> {
        (*ZoneVector::<TypeDefinition>::op_index(
            &raw mut (*this).types_,
            (*ZoneVector::<ModuleTypeIndex>::op_index(&raw mut (*this).tags_, index as usize)).base.index as usize,
        ))
        .function_sig
    }

    #[inline]
    pub unsafe fn GetGlobalType(this: *const Self, index: u32) -> ValueType {
        (*ZoneVector::<WasmModuleBuilder_WasmGlobal>::op_index_const(&raw const (*this).globals_, index as usize)).type_
    }

    #[inline]
    pub unsafe fn IsMutableGlobal(this: *const Self, index: u32) -> bool {
        (*ZoneVector::<WasmModuleBuilder_WasmGlobal>::op_index_const(&raw const (*this).globals_, index as usize))
            .mutability
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilder_WasmFunctionImport {
    pub module: basic_string_view<i8, char_traits_i8>,
    pub name: basic_string_view<i8, char_traits_i8>,
    pub sig_index: ModuleTypeIndex,
    pub encoding: WasmModuleBuilder_ImportEncoding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilder_WasmGlobalImport {
    pub module: basic_string_view<i8, char_traits_i8>,
    pub name: basic_string_view<i8, char_traits_i8>,
    /// TODO(manoskouk): Extend to full value type.
    pub type_code: ValueTypeCode,
    pub mutability: bool,
    pub encoding: WasmModuleBuilder_ImportEncoding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilder_WasmExport {
    pub name: basic_string_view<i8, char_traits_i8>,
    pub kind: ImportExportKindCode,
    /// Can be negative for re-exported imports.
    pub index: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilder_WasmGlobal {
    pub type_: ValueType,
    pub mutability: bool,
    pub init: WasmInitExpr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilder_WasmTable {
    pub type_: ValueType,
    pub min_size: u32,
    pub max_size: u32,
    pub has_maximum: bool,
    pub is_shared: bool,
    pub address_type: AddressType,
    pub init: __Cr_optional_15d95<WasmInitExpr>,
}

impl WasmModuleBuilder_WasmTable {
    #[inline]
    pub unsafe fn is_table64(this: *const Self) -> bool { (*this).address_type == address_type::kI64 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilder_WasmMemory {
    pub min_pages: u32,
    pub max_pages: u32,
    pub has_max_pages: bool,
    pub is_shared: bool,
    pub address_type: AddressType,
}

impl WasmModuleBuilder_WasmMemory {
    #[inline]
    pub unsafe fn is_memory64(self) -> bool { self.address_type == address_type::kI64 }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilder_WasmDataSegment {
    pub data: ZoneVector<u8>,
    pub dest: u32,
    pub is_active: bool,
}

impl WasmModuleBuilder_WasmDataSegment {
    #[inline]
    pub unsafe fn wasm_ctor_WasmDataSegment_ref_d26f7(this: *mut Self, p1: *const Self) {
        ZoneVector::<u8>::internal_ctor_T_c54d3(&raw mut (*this).data, &raw const (*p1).data);
        (*this).dest = (*p1).dest;
        (*this).is_active = (*p1).is_active;
    }

    #[inline]
    pub unsafe fn wasm_ctor_WasmDataSegment_ref_d946f(this: *mut Self, p1: *mut Self) {
        ZoneVector::<u8>::internal_ctor_T_526a1(&raw mut (*this).data, &raw mut (*p1).data);
        (*this).dest = (*p1).dest;
        (*this).is_active = (*p1).is_active;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilder_RecGroup {
    pub start_index: u32,
    pub size: u32,
}

impl WasmFunctionBuilder {
    #[inline]
    pub unsafe fn signature(this: *const Self) -> *const Signature<ValueType> {
        (*ZoneVector::<TypeDefinition>::op_index(
            &raw mut (*(*this).builder_).types_,
            (*this).signature_index_.base.index as usize,
        ))
        .function_sig
    }
}
