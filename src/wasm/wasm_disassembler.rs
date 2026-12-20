// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-disassembler.cc

use crate::copies::lib::__ostream::basic_ostream::ostream;
use crate::lib::__bit_reference::__bit_reference;
use crate::lib::__math::traits::{isinf, isinf_f64, isnan, isnan_f64};
use crate::lib::__memory::shared_ptr::shared_ptr;
use crate::lib::__memory::unique_ptr::unique_ptr_OffsetsProvider;
use crate::lib::__utility::pair::{__Cr_get_T_610_04e97, __Cr_get_T_610_8d36b};
use crate::lib::__vector::vector::{
    __Cr_vector_LabelInfo_450ce, vector_BigO, vector_Line, vector_RecGroup, vector_TypeDefinition,
    vector_WasmDataSegment, vector_WasmElemSegment, vector_WasmExport, vector_WasmFunction, vector_WasmGlobal,
    vector_WasmImport, vector_WasmMemory, vector_WasmStringRefLiteral, vector_WasmTable, vector_WasmTag, vector_i32,
};
use crate::lib::__vector::vector_bool::vector_bool;
use crate::lib::iomanip::{__Cr_setprecision_i32_62ece, op_shl___iom_t5_ref};
use crate::lib::set::set_u32;
use crate::lib::sstream::ostringstream;
use crate::lib::string::basic_string;
use crate::opaque::SharedFlagTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::base_bit_cast_T_144_2b5b3;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::vector::{base_VectorOf_T_usize_249_a1b3f, base_Vector_d161b};
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
use crate::src::codegen::machine_type::{ElementSizeLog2Of, MachineType};
use crate::src::codegen::signature::{FixedSizeSignature_ValueType_1, Signature, internal_FixedSizeSignature_bf14f};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_OffsetsProvider_0;
use crate::src::debug::debug_interface::{DisassemblyCollector, DisassemblyCollector_vtable};
use crate::src::flags::flags::v8_flags;
use crate::src::numbers::conversions::DoubleToStringView;
use crate::src::wasm::constant_expression::{ConstantExpression, constant_expression_kind};
use crate::src::wasm::decoder::{Decoder, Decoder_FullValidationTag, ITracer, ITracer_NoTrace};
use crate::src::wasm::function_body_decoder_impl::{
    BlockTypeImmediate, BranchDepthImmediate, BranchTableImmediate, CallIndirectImmediate, EffectHandlerTableImmediate,
    FieldImmediate, HeapTypeImmediate, ImmF32Immediate, ImmF64Immediate, ImmI32Immediate, ImmI64Immediate,
    IndexImmediate, MemoryAccessImmediate, MemoryCopyImmediate, MemoryIndexImmediate, MemoryInitImmediate,
    MemoryOrderImmediate, SelectTypeImmediate, Simd128Immediate, SimdLaneImmediate, StringConstImmediate,
    TableCopyImmediate, TableIndexImmediate, TableInitImmediate, TagIndexImmediate, TypeIndexImmediate, WasmDecoder,
};
use crate::src::wasm::module_decoder::DecodeWasmModuleForDisassembler;
use crate::src::wasm::module_decoder_impl::ModuleDecoderImpl;
use crate::src::wasm::names_provider::{NamesProvider, NamesProvider_IndexAsComment};
use crate::src::wasm::string_builder::{
    StringBuilder, op_shl, op_shl_i32, op_shl_i8_ptr, op_shl_string_ref, op_shl_string_view, op_shl_u32,
};
use crate::src::wasm::string_builder_multiline::{LabelInfo, MultiLineStringBuilder};
use crate::src::wasm::struct_types::{StructType, StructTypeBase};
use crate::src::wasm::value_type::{ModuleTypeIndex, TypeIndex, ValueType, kNoSuperType, kWasmI32, kWasmI64};
use crate::src::wasm::wasm_constants::{
    CatchKind, ImportExportKindCode, kCatch, kCatchAll, kCatchAllRef, kCatchRef, kExternalExactFunction,
    kExternalFunction, kExternalGlobal, kExternalMemory, kExternalTable, kExternalTag, kOnSuspend,
};
use crate::src::wasm::wasm_disassembler_impl::{
    AllocateOffsetsProvider, FunctionBodyDisassembler, FunctionBodyDisassembler_FunctionHeader, Indentation,
    ModuleDisassembler, OffsetsProvider, OffsetsProvider_RecGroup, kIndicesAsComments, kSkipDataSegmentNames,
    kSkipFunctionTypesInTypeSection, op_shl_Indentation, op_shl_ModuleTypeIndex,
};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{
    ModuleWireBytes, TypeDefinition, WasmElemSegment, WasmGlobal, WasmImport, WasmMemory, WasmModule, WasmTable,
    WireBytesRef,
};
use crate::src::wasm::wasm_opcodes::{
    WasmOpcode, WasmOpcodes, kAtomicPrefix, kExprAtomicNotify, kExprBlock, kExprCatch, kExprCatchAll, kExprDelegate,
    kExprElse, kExprEnd, kExprF32LoadMem, kExprF32LoadMemF16, kExprF32StoreMem, kExprF32StoreMemF16, kExprF64LoadMem,
    kExprF64StoreMem, kExprI32AtomicAdd, kExprI32AtomicAdd16U, kExprI32AtomicAdd8U, kExprI32AtomicAnd,
    kExprI32AtomicAnd16U, kExprI32AtomicAnd8U, kExprI32AtomicCompareExchange, kExprI32AtomicCompareExchange16U,
    kExprI32AtomicCompareExchange8U, kExprI32AtomicExchange, kExprI32AtomicExchange16U, kExprI32AtomicExchange8U,
    kExprI32AtomicLoad, kExprI32AtomicLoad16U, kExprI32AtomicLoad8U, kExprI32AtomicOr, kExprI32AtomicOr16U,
    kExprI32AtomicOr8U, kExprI32AtomicStore, kExprI32AtomicStore16U, kExprI32AtomicStore8U, kExprI32AtomicSub,
    kExprI32AtomicSub16U, kExprI32AtomicSub8U, kExprI32AtomicWait, kExprI32AtomicXor, kExprI32AtomicXor16U,
    kExprI32AtomicXor8U, kExprI32LoadMem, kExprI32LoadMem16S, kExprI32LoadMem16U, kExprI32LoadMem8S, kExprI32LoadMem8U,
    kExprI32StoreMem, kExprI32StoreMem16, kExprI32StoreMem8, kExprI64AtomicAdd, kExprI64AtomicAdd16U,
    kExprI64AtomicAdd32U, kExprI64AtomicAdd8U, kExprI64AtomicAnd, kExprI64AtomicAnd16U, kExprI64AtomicAnd32U,
    kExprI64AtomicAnd8U, kExprI64AtomicCompareExchange, kExprI64AtomicCompareExchange16U,
    kExprI64AtomicCompareExchange32U, kExprI64AtomicCompareExchange8U, kExprI64AtomicExchange,
    kExprI64AtomicExchange16U, kExprI64AtomicExchange32U, kExprI64AtomicExchange8U, kExprI64AtomicLoad,
    kExprI64AtomicLoad16U, kExprI64AtomicLoad32U, kExprI64AtomicLoad8U, kExprI64AtomicOr, kExprI64AtomicOr16U,
    kExprI64AtomicOr32U, kExprI64AtomicOr8U, kExprI64AtomicStore, kExprI64AtomicStore16U, kExprI64AtomicStore32U,
    kExprI64AtomicStore8U, kExprI64AtomicSub, kExprI64AtomicSub16U, kExprI64AtomicSub32U, kExprI64AtomicSub8U,
    kExprI64AtomicWait, kExprI64AtomicXor, kExprI64AtomicXor16U, kExprI64AtomicXor32U, kExprI64AtomicXor8U,
    kExprI64LoadMem, kExprI64LoadMem16S, kExprI64LoadMem16U, kExprI64LoadMem32S, kExprI64LoadMem32U, kExprI64LoadMem8S,
    kExprI64LoadMem8U, kExprI64StoreMem, kExprI64StoreMem16, kExprI64StoreMem32, kExprI64StoreMem8, kExprI8x16Shuffle,
    kExprIf, kExprLoop, kExprS128Load16Lane, kExprS128Load16Splat, kExprS128Load16x4S, kExprS128Load16x4U,
    kExprS128Load32Lane, kExprS128Load32Splat, kExprS128Load32Zero, kExprS128Load32x2S, kExprS128Load32x2U,
    kExprS128Load64Lane, kExprS128Load64Splat, kExprS128Load64Zero, kExprS128Load8Lane, kExprS128Load8Splat,
    kExprS128Load8x8S, kExprS128Load8x8U, kExprS128LoadMem, kExprS128Store16Lane, kExprS128Store32Lane,
    kExprS128Store64Lane, kExprS128Store8Lane, kExprS128StoreMem, kExprTry, kExprTryTable,
};
use crate::src::wasm::wasm_result::{Result_, WasmError};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

//
// Public interface.

pub unsafe fn Disassemble_WasmModule_ptr(
    module: *const WasmModule,
    wire_bytes: ModuleWireBytes,
    names: *mut NamesProvider,
    collector: *mut DisassemblyCollector,
    function_body_offsets: *mut vector_i32,
) {
    rt::local!(out, MultiLineStringBuilder);
    MultiLineStringBuilder::ctor(out);
    let _out = rt::guard(out);
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(md, ModuleDisassembler);
    ModuleDisassembler::ctor(
        md,
        out,
        module,
        names,
        wire_bytes,
        allocator,
        /* no offsets yet */ unique_ptr_OffsetsProvider::new_157(),
        function_body_offsets,
    );
    let _md = rt::guard(md);
    ModuleDisassembler::PrintModule(md, Indentation::new(0, 2), (*v8_flags.p()).wasm_disassembly_max_mb.to_usize());
    MultiLineStringBuilder::ToDisassemblyCollector(out, collector);
}

pub unsafe fn Disassemble(
    wire_bytes: base_Vector_d161b<u8>,
    collector: *mut DisassemblyCollector,
    function_body_offsets: *mut vector_i32,
) {
    let mut offsets = AllocateOffsetsProvider();
    let _offsets = rt::guard(&raw mut offsets);
    rt::local!(result, Result_<shared_ptr<WasmModule>>);
    DecodeWasmModuleForDisassembler(result, wire_bytes, offsets.get() as *mut ITracer);
    let _result = rt::guard(result);
    rt::local!(out, MultiLineStringBuilder);
    MultiLineStringBuilder::ctor(out);
    let _out = rt::guard(out);
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    if Result_::<shared_ptr<WasmModule>>::failed(result) {
        rt::local!(error, WasmError);
        WasmError::wasm_ctor_WasmError_ref_ad0c7(error, Result_::<shared_ptr<WasmModule>>::error_const(result));
        let _error = rt::guard(error);
        op_shl_u32(
            op_shl_i8_ptr(
                op_shl_string_ref(
                    op_shl_i8_ptr(out as *mut StringBuilder, c"Decoding error: ".as_ptr()),
                    WasmError::message(error),
                ),
                c" at offset ".as_ptr(),
            ),
            WasmError::offset(error),
        );
        MultiLineStringBuilder::ToDisassemblyCollector(out, collector);
        return;
    }
    let module = (*Result_::<shared_ptr<WasmModule>>::value_const(result)).get() as *const WasmModule;
    rt::local!(names, NamesProvider);
    NamesProvider::ctor(names, module, wire_bytes);
    let _names = rt::guard(names);
    let module_bytes = ModuleWireBytes::new(wire_bytes);
    rt::local!(md, ModuleDisassembler);
    ModuleDisassembler::ctor(
        md,
        out,
        module,
        names,
        module_bytes,
        allocator,
        unique_ptr_OffsetsProvider::new(&raw mut offsets),
        function_body_offsets,
    );
    let _md = rt::guard(md);
    ModuleDisassembler::PrintModule(md, Indentation::new(0, 2), (*v8_flags.p()).wasm_disassembly_max_mb.to_usize());
    MultiLineStringBuilder::ToDisassemblyCollector(out, collector);
}

impl MultiLineStringBuilder {
    /// Note: implemented in wasm-disassembler.cc (which is also the only user).
    pub unsafe fn ToDisassemblyCollector(this: *mut Self, collector: *mut DisassemblyCollector) {
        if StringBuilder::length(this as *const StringBuilder) != 0 {
            Self::NextLine(this, 0); // Finalize last line.
        }
        ((**(collector as *const *const DisassemblyCollector_vtable)).ReserveLineCount)(
            collector,
            vector_Line::size(&raw const (*this).lines_),
        );
        for l in
            rt::each(vector_Line::begin(&raw mut (*this).lines_).__i_, vector_Line::end(&raw mut (*this).lines_).__i_)
        {
            // Don't include trailing '\n'.
            ((**(collector as *const *const DisassemblyCollector_vtable)).AddLine)(
                collector,
                (*l).data,
                (*l).len.wrapping_sub(1),
                (*l).bytecode_offset,
            );
        }
    }
}

pub unsafe fn DisassembleFunctionImpl(
    module: *const WasmModule,
    func_index: i32,
    function_body: base_Vector_d161b<u8>,
    module_bytes: ModuleWireBytes,
    names: *mut NamesProvider,
    os: *mut ostream,
    offsets: *mut vector_BigO,
) {
    rt::local!(sb, MultiLineStringBuilder);
    MultiLineStringBuilder::ctor(sb);
    let _sb = rt::guard(sb);
    let func = vector_WasmFunction::op_index_const(&raw const (*module).functions, func_index as usize);
    rt::local!(allocator, AccountingAllocator);
    AccountingAllocator::ctor(allocator);
    let _allocator = rt::guard(allocator);
    rt::local!(zone, Zone);
    Zone::ctor(zone, allocator, c"Wasm disassembler".as_ptr());
    let _zone = rt::guard(zone);
    let mut detected = WasmDetectedFeatures::new();
    rt::local!(d, FunctionBodyDisassembler);
    FunctionBodyDisassembler::ctor(
        d,
        zone,
        module,
        func_index as u32,
        &raw mut detected,
        (*func).sig,
        function_body.begin(),
        function_body.end(),
        (*func).code.offset(),
        module_bytes,
        names,
    );
    let _d = rt::guard(d);
    FunctionBodyDisassembler::DecodeAsWat(
        d,
        sb,
        Indentation::new(0, 2),
        FunctionBodyDisassembler::kPrintHeader,
        std::ptr::null_mut::<u32>(),
    );
    let print_offsets = false;
    MultiLineStringBuilder::WriteTo(sb, os, print_offsets, offsets);
}

/// Prefer this version if you have the required inputs.
pub unsafe fn DisassembleFunction(
    module: *const WasmModule,
    func_index: i32,
    wire_bytes: base_Vector_d161b<u8>,
    names: *mut NamesProvider,
    os: *mut ostream,
) {
    let module_bytes = ModuleWireBytes::new(wire_bytes);
    let code = module_bytes
        .GetFunctionBytes(vector_WasmFunction::op_index_const(&raw const (*module).functions, func_index as usize));
    let collect_offsets: *mut vector_BigO = std::ptr::null_mut::<vector_BigO>();
    DisassembleFunctionImpl(module, func_index, code, module_bytes, names, os, collect_offsets);
}

/// Use this version when you don't have ModuleWireBytes or a NamesProvider,
/// i.e. during streaming compilation.
pub unsafe fn DisassembleFunction_Vector_const_u8(
    module: *const WasmModule,
    func_index: i32,
    function_body: base_Vector_d161b<u8>,
    maybe_wire_bytes: base_Vector_d161b<u8>,
    function_body_offset: u32,
    os: *mut ostream,
    offsets: *mut vector_BigO,
) {
    rt::local!(fake_names, NamesProvider);
    NamesProvider::ctor(fake_names, module, maybe_wire_bytes);
    let _fake_names = rt::guard(fake_names);
    DisassembleFunctionImpl(
        module,
        func_index,
        function_body,
        ModuleWireBytes::new_u8_ptr(std::ptr::null::<u8>(), std::ptr::null::<u8>()),
        fake_names,
        os,
        offsets,
    );
}

//
// Helpers.

pub static kHexChars: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"0123456789abcdef"));

pub static kUpperHexChars: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"0123456789ABCDEF"));

/// Returns the log2 of the alignment, e.g. "4" means 1<<4 == 16 bytes.
/// This is the same format as used in .wasm binary modules.
pub unsafe fn GetDefaultAlignment(opcode: WasmOpcode) -> u32 {
    match opcode {
        kExprS128LoadMem | kExprS128StoreMem => 4,
        kExprI64LoadMem | kExprF64LoadMem | kExprI64StoreMem | kExprF64StoreMem | kExprS128Load8x8S
        | kExprS128Load8x8U | kExprS128Load16x4S | kExprS128Load16x4U | kExprS128Load32x2S | kExprS128Load32x2U
        | kExprS128Load64Splat | kExprS128Load64Zero | kExprS128Load64Lane | kExprS128Store64Lane => 3,
        kExprI32LoadMem | kExprF32LoadMem | kExprI64LoadMem32S | kExprI64LoadMem32U | kExprI32StoreMem
        | kExprF32StoreMem | kExprI64StoreMem32 | kExprS128Load32Splat | kExprS128Load32Zero | kExprS128Load32Lane
        | kExprS128Store32Lane => 2,
        kExprI32LoadMem16S | kExprI32LoadMem16U | kExprI64LoadMem16S | kExprI64LoadMem16U | kExprF32LoadMemF16
        | kExprI32StoreMem16 | kExprI64StoreMem16 | kExprF32StoreMemF16 | kExprS128Load16Splat
        | kExprS128Load16Lane | kExprS128Store16Lane => 1,
        kExprI32LoadMem8S | kExprI32LoadMem8U | kExprI64LoadMem8S | kExprI64LoadMem8U | kExprI32StoreMem8
        | kExprI64StoreMem8 | kExprS128Load8Splat | kExprS128Load8Lane | kExprS128Store8Lane => 0,
        kExprAtomicNotify => ElementSizeLog2Of(MachineType::Uint32().representation()) as u32,
        kExprI32AtomicWait => ElementSizeLog2Of(MachineType::Uint32().representation()) as u32,
        kExprI64AtomicWait => ElementSizeLog2Of(MachineType::Uint64().representation()) as u32,
        kExprI32AtomicLoad => ElementSizeLog2Of(MachineType::Uint32().representation()) as u32,
        kExprI64AtomicLoad => ElementSizeLog2Of(MachineType::Uint64().representation()) as u32,
        kExprI32AtomicLoad8U => ElementSizeLog2Of(MachineType::Uint8().representation()) as u32,
        kExprI32AtomicLoad16U => ElementSizeLog2Of(MachineType::Uint16().representation()) as u32,
        kExprI64AtomicLoad8U => ElementSizeLog2Of(MachineType::Uint8().representation()) as u32,
        kExprI64AtomicLoad16U => ElementSizeLog2Of(MachineType::Uint16().representation()) as u32,
        kExprI64AtomicLoad32U => ElementSizeLog2Of(MachineType::Uint32().representation()) as u32,
        kExprI32AtomicAdd => ElementSizeLog2Of(MachineType::Uint32().representation()) as u32,
        kExprI32AtomicAdd8U => ElementSizeLog2Of(MachineType::Uint8().representation()) as u32,
        kExprI32AtomicAdd16U => ElementSizeLog2Of(MachineType::Uint16().representation()) as u32,
        kExprI64AtomicAdd => ElementSizeLog2Of(MachineType::Uint64().representation()) as u32,
        kExprI64AtomicAdd8U => ElementSizeLog2Of(MachineType::Uint8().representation()) as u32,
        kExprI64AtomicAdd16U => ElementSizeLog2Of(MachineType::Uint16().representation()) as u32,
        kExprI64AtomicAdd32U => ElementSizeLog2Of(MachineType::Uint32().representation()) as u32,
        kExprI32AtomicSub => ElementSizeLog2Of(MachineType::Uint32().representation()) as u32,
        kExprI64AtomicSub => ElementSizeLog2Of(MachineType::Uint64().representation()) as u32,
        kExprI32AtomicSub8U => ElementSizeLog2Of(MachineType::Uint8().representation()) as u32,
        kExprI32AtomicSub16U => ElementSizeLog2Of(MachineType::Uint16().representation()) as u32,
        kExprI64AtomicSub8U => ElementSizeLog2Of(MachineType::Uint8().representation()) as u32,
        kExprI64AtomicSub16U => ElementSizeLog2Of(MachineType::Uint16().representation()) as u32,
        kExprI64AtomicSub32U => ElementSizeLog2Of(MachineType::Uint32().representation()) as u32,
        kExprI32AtomicAnd => ElementSizeLog2Of(MachineType::Uint32().representation()) as u32,
        kExprI64AtomicAnd => ElementSizeLog2Of(MachineType::Uint64().representation()) as u32,
        kExprI32AtomicAnd8U => ElementSizeLog2Of(MachineType::Uint8().representation()) as u32,
        kExprI32AtomicAnd16U => ElementSizeLog2Of(MachineType::Uint16().representation()) as u32,
        kExprI64AtomicAnd8U => ElementSizeLog2Of(MachineType::Uint8().representation()) as u32,
        kExprI64AtomicAnd16U => ElementSizeLog2Of(MachineType::Uint16().representation()) as u32,
        kExprI64AtomicAnd32U => ElementSizeLog2Of(MachineType::Uint32().representation()) as u32,
        kExprI32AtomicOr => ElementSizeLog2Of(MachineType::Uint32().representation()) as u32,
        kExprI64AtomicOr => ElementSizeLog2Of(MachineType::Uint64().representation()) as u32,
        kExprI32AtomicOr8U => ElementSizeLog2Of(MachineType::Uint8().representation()) as u32,
        kExprI32AtomicOr16U => ElementSizeLog2Of(MachineType::Uint16().representation()) as u32,
        kExprI64AtomicOr8U => ElementSizeLog2Of(MachineType::Uint8().representation()) as u32,
        kExprI64AtomicOr16U => ElementSizeLog2Of(MachineType::Uint16().representation()) as u32,
        kExprI64AtomicOr32U => ElementSizeLog2Of(MachineType::Uint32().representation()) as u32,
        kExprI32AtomicXor => ElementSizeLog2Of(MachineType::Uint32().representation()) as u32,
        kExprI64AtomicXor => ElementSizeLog2Of(MachineType::Uint64().representation()) as u32,
        kExprI32AtomicXor8U => ElementSizeLog2Of(MachineType::Uint8().representation()) as u32,
        kExprI32AtomicXor16U => ElementSizeLog2Of(MachineType::Uint16().representation()) as u32,
        kExprI64AtomicXor8U => ElementSizeLog2Of(MachineType::Uint8().representation()) as u32,
        kExprI64AtomicXor16U => ElementSizeLog2Of(MachineType::Uint16().representation()) as u32,
        kExprI64AtomicXor32U => ElementSizeLog2Of(MachineType::Uint32().representation()) as u32,
        kExprI32AtomicExchange => ElementSizeLog2Of(MachineType::Uint32().representation()) as u32,
        kExprI64AtomicExchange => ElementSizeLog2Of(MachineType::Uint64().representation()) as u32,
        kExprI32AtomicExchange8U => ElementSizeLog2Of(MachineType::Uint8().representation()) as u32,
        kExprI32AtomicExchange16U => ElementSizeLog2Of(MachineType::Uint16().representation()) as u32,
        kExprI64AtomicExchange8U => ElementSizeLog2Of(MachineType::Uint8().representation()) as u32,
        kExprI64AtomicExchange16U => ElementSizeLog2Of(MachineType::Uint16().representation()) as u32,
        kExprI64AtomicExchange32U => ElementSizeLog2Of(MachineType::Uint32().representation()) as u32,
        kExprI32AtomicCompareExchange => ElementSizeLog2Of(MachineType::Uint32().representation()) as u32,
        kExprI64AtomicCompareExchange => ElementSizeLog2Of(MachineType::Uint64().representation()) as u32,
        kExprI32AtomicCompareExchange8U => ElementSizeLog2Of(MachineType::Uint8().representation()) as u32,
        kExprI32AtomicCompareExchange16U => ElementSizeLog2Of(MachineType::Uint16().representation()) as u32,
        kExprI64AtomicCompareExchange8U => ElementSizeLog2Of(MachineType::Uint8().representation()) as u32,
        kExprI64AtomicCompareExchange16U => ElementSizeLog2Of(MachineType::Uint16().representation()) as u32,
        kExprI64AtomicCompareExchange32U => ElementSizeLog2Of(MachineType::Uint32().representation()) as u32,
        kExprI32AtomicStore => ElementSizeLog2Of(MachineType::Uint32().representation()) as u32,
        kExprI64AtomicStore => ElementSizeLog2Of(MachineType::Uint64().representation()) as u32,
        kExprI32AtomicStore8U => ElementSizeLog2Of(MachineType::Uint8().representation()) as u32,
        kExprI32AtomicStore16U => ElementSizeLog2Of(MachineType::Uint16().representation()) as u32,
        kExprI64AtomicStore8U => ElementSizeLog2Of(MachineType::Uint8().representation()) as u32,
        kExprI64AtomicStore16U => ElementSizeLog2Of(MachineType::Uint16().representation()) as u32,
        kExprI64AtomicStore32U => ElementSizeLog2Of(MachineType::Uint32().representation()) as u32,
        _ => rt::fatal!(V8_Fatal, c"unreachable code"),
    }
}

pub unsafe fn PrintSignatureOneLine(
    out: *mut StringBuilder,
    sig: *const Signature<ValueType>,
    func_index: u32,
    names: *mut NamesProvider,
    param_names: bool,
    indices_as_comments: NamesProvider_IndexAsComment,
) {
    if param_names {
        let mut i: u32 = 0;
        while (i as usize) < Signature::<ValueType>::parameter_count(sig) {
            op_shl_i8_ptr(out, c" (param ".as_ptr());
            NamesProvider::PrintLocalName(names, out, func_index, i, indices_as_comments);
            op_shl(out, b' ' as i8);
            NamesProvider::PrintValueType(names, out, Signature::<ValueType>::GetParam(sig, i as usize));
            op_shl_i8_ptr(out, c")".as_ptr());
            i = i.wrapping_add(1);
        }
    } else if Signature::<ValueType>::parameter_count(sig) > 0 {
        op_shl_i8_ptr(out, c" (param".as_ptr());
        let mut i: u32 = 0;
        while (i as usize) < Signature::<ValueType>::parameter_count(sig) {
            op_shl_i8_ptr(out, c" ".as_ptr());
            NamesProvider::PrintValueType(names, out, Signature::<ValueType>::GetParam(sig, i as usize));
            i = i.wrapping_add(1);
        }
        op_shl_i8_ptr(out, c")".as_ptr());
    }
    let mut i: usize = 0;
    while i < Signature::<ValueType>::return_count(sig) {
        op_shl_i8_ptr(out, c" (result ".as_ptr());
        NamesProvider::PrintValueType(names, out, Signature::<ValueType>::GetReturn(sig, i));
        op_shl_i8_ptr(out, c")".as_ptr());
        i = i.wrapping_add(1);
    }
}

pub unsafe fn PrintStringRaw(out: *mut StringBuilder, start: *const u8, end: *const u8) {
    let mut ptr = start;
    while ptr < end {
        let b = *ptr;
        if b < 32 || b >= 127 || b == b'"' || b == 92 {
            op_shl(
                op_shl(op_shl(out, 92), *(kHexChars.p() as *const i8).offset((b as i32 >> 4) as isize)),
                *(kHexChars.p() as *const i8).offset((b & 0xF) as isize),
            );
        } else {
            op_shl(out, b as i8);
        }
        ptr = ptr.add(1);
    }
}

impl FunctionBodyDisassembler {
    //
    // FunctionBodyDisassembler.

    pub unsafe fn DecodeAsWat(
        this: *mut Self,
        out: *mut MultiLineStringBuilder,
        mut indentation: Indentation,
        include_header: FunctionBodyDisassembler_FunctionHeader,
        first_instruction_offset: *mut u32,
    ) {
        (*this).out_ = out;
        let base_indentation = Indentation::current(&raw mut indentation);
        // Print header.
        if include_header == Self::kPrintHeader {
            op_shl_i8_ptr(op_shl_Indentation(out as *mut StringBuilder, indentation), c"(func ".as_ptr());
            NamesProvider::PrintFunctionName(
                (*this).names_,
                out as *mut StringBuilder,
                (*this).func_index_,
                NamesProvider::kDevTools,
                NamesProvider::kDontPrintIndex,
            );
            PrintSignatureOneLine(
                out as *mut StringBuilder,
                (*this).base.sig_,
                (*this).func_index_,
                (*this).names_,
                true,
                kIndicesAsComments,
            );
            MultiLineStringBuilder::NextLine(out, Decoder::pc_offset(this as *const Decoder));
        } else {
            MultiLineStringBuilder::set_current_line_bytecode_offset(out, Decoder::pc_offset(this as *const Decoder));
        }
        Indentation::increase(&raw mut indentation);
        // Decode and print locals.
        let locals_length = <WasmDecoder<Decoder_FullValidationTag>>::wasm_DecodeLocals_u8_ptr_7ae77(
            this as *mut WasmDecoder<Decoder_FullValidationTag>,
            (*this).base.base.pc_,
        );
        if Decoder::failed(this as *const Decoder) {
            // TODO(jkummerow): Improve error handling.
            op_shl(
                op_shl_string_ref(
                    op_shl_i8_ptr(out as *mut StringBuilder, c"Failed to decode locals: ".as_ptr()),
                    WasmError::message(Decoder::error(this as *const Decoder)),
                ),
                b'\n' as i8,
            );
            return;
        }
        let mut i = Signature::<ValueType>::parameter_count((*this).base.sig_) as u32;
        while i < (*this).base.num_locals_ {
            op_shl_i8_ptr(op_shl_Indentation(out as *mut StringBuilder, indentation), c"(local ".as_ptr());
            NamesProvider::PrintLocalName(
                (*this).names_,
                out as *mut StringBuilder,
                (*this).func_index_,
                i,
                NamesProvider::kDontPrintIndex,
            );
            op_shl_i8_ptr(out as *mut StringBuilder, c" ".as_ptr());
            NamesProvider::PrintValueType(
                (*this).names_,
                out as *mut StringBuilder,
                <WasmDecoder<Decoder_FullValidationTag>>::local_type(
                    this as *const WasmDecoder<Decoder_FullValidationTag>,
                    i,
                ),
            );
            op_shl_i8_ptr(out as *mut StringBuilder, c")".as_ptr());
            MultiLineStringBuilder::NextLine(out, Decoder::pc_offset(this as *const Decoder));
            i = i.wrapping_add(1);
        }
        Decoder::consume_bytes(this as *mut Decoder, locals_length, c"skip".as_ptr());
        MultiLineStringBuilder::set_current_line_bytecode_offset(out, Decoder::pc_offset(this as *const Decoder));
        if !first_instruction_offset.is_null() {
            *first_instruction_offset = Decoder::pc_offset(this as *const Decoder);
        }
        // Main loop.
        while (*this).base.base.pc_ < (*this).base.base.end_ && Decoder::ok(this as *const Decoder) {
            let opcode = Self::GetOpcode(this);
            (*this).current_opcode_ = opcode; // Some immediates need to know this.
            // Deal with indentation.
            if opcode == kExprEnd
                || opcode == kExprElse
                || opcode == kExprCatch
                || opcode == kExprCatchAll
                || opcode == kExprDelegate
            {
                if Indentation::current(&raw mut indentation) >= base_indentation {
                    Indentation::decrease(&raw mut indentation);
                }
            }
            op_shl_Indentation(out as *mut StringBuilder, indentation);
            if opcode == kExprElse
                || opcode == kExprCatch
                || opcode == kExprCatchAll
                || opcode == kExprBlock
                || opcode == kExprIf
                || opcode == kExprLoop
                || opcode == kExprTry
                || opcode == kExprTryTable
            {
                Indentation::increase(&raw mut indentation);
            }
            // Print the opcode and its immediates.
            if opcode == kExprEnd {
                if Indentation::current(&raw mut indentation) < base_indentation {
                    op_shl_i8_ptr(out as *mut StringBuilder, c";; Unexpected end byte".as_ptr());
                } else if Indentation::current(&raw mut indentation) == base_indentation {
                    op_shl_i8_ptr(out as *mut StringBuilder, c")".as_ptr()); // End of the function.
                } else {
                    op_shl_i8_ptr(out as *mut StringBuilder, c"end".as_ptr());
                    let label = __Cr_vector_LabelInfo_450ce::back(&raw mut (*this).label_stack_) as *const LabelInfo;
                    if !(*label).start.is_null() {
                        op_shl_i8_ptr(out as *mut StringBuilder, c" ".as_ptr());
                        StringBuilder::write(out as *mut StringBuilder, (*label).start, (*label).length);
                    }
                    __Cr_vector_LabelInfo_450ce::__Cr_pop_back_a6347(&raw mut (*this).label_stack_);
                }
            } else {
                op_shl_i8_ptr(out as *mut StringBuilder, WasmOpcodes::OpcodeName(opcode));
            }
            if opcode == kExprBlock
                || opcode == kExprIf
                || opcode == kExprLoop
                || opcode == kExprTry
                || opcode == kExprTryTable
            {
                // Create the LabelInfo now to get the correct offset, but only push it
                // after printing the immediates because the immediates don't see the new
                // label yet.
                let label = LabelInfo::new(
                    MultiLineStringBuilder::line_number(out),
                    StringBuilder::length(out as *const StringBuilder),
                    {
                        let v_1 = (*this).label_occurrence_index_;
                        (*this).label_occurrence_index_ = v_1.wrapping_add(1);
                        v_1
                    },
                );
                let v_2 = Self::PrintImmediatesAndGetLength(this, out as *mut StringBuilder);
                (*this).base.base.pc_ = (*this).base.base.pc_.offset(v_2 as isize);
                __Cr_vector_LabelInfo_450ce::__Cr_push_back_T_e0fab(&raw mut (*this).label_stack_, &raw const label);
            } else {
                let v_3 = Self::PrintImmediatesAndGetLength(this, out as *mut StringBuilder);
                (*this).base.base.pc_ = (*this).base.base.pc_.offset(v_3 as isize);
            }
            MultiLineStringBuilder::NextLine(out, Decoder::pc_offset(this as *const Decoder));
        }
        if (*this).base.base.pc_ != (*this).base.base.end_ {
            // TODO(jkummerow): Improve error handling.
            op_shl_i8_ptr(out as *mut StringBuilder, c"Beyond end of code".as_ptr());
        }
    }

    pub unsafe fn DecodeGlobalInitializer(this: *mut Self, out: *mut StringBuilder) {
        while (*this).base.base.pc_ < (*this).base.base.end_ {
            let opcode = Self::GetOpcode(this);
            (*this).current_opcode_ = opcode; // Some immediates need to know this.
            // Don't print the final "end".
            if opcode == kExprEnd && (*this).base.base.pc_.add(1) == (*this).base.base.end_ {
                break;
            }
            op_shl_i8_ptr(op_shl_i8_ptr(out, c" (".as_ptr()), WasmOpcodes::OpcodeName(opcode));
            let length = Self::PrintImmediatesAndGetLength(this, out);
            op_shl_i8_ptr(out, c")".as_ptr());
            (*this).base.base.pc_ = (*this).base.base.pc_.offset(length as isize);
        }
    }

    pub unsafe fn GetOpcode(this: *mut Self) -> WasmOpcode {
        let opcode = *(*this).base.base.pc_ as WasmOpcode;
        if !WasmOpcodes::IsPrefixOpcode(opcode) {
            return opcode;
        }
        Decoder::read_prefixed_opcode_FullValidationTag(
            this as *mut Decoder,
            (*this).base.base.pc_,
            c"prefixed opcode".as_ptr(),
        )
        .first
    }

    pub unsafe fn PrintHexNumber(this: *mut Self, out: *mut StringBuilder, mut number: usize) {
        let kBufferSize: usize = size_of::<usize>() * 2 + 2; // +2 for "0x".
        rt::local!(buffer, [i8; size_of::<usize>() * 2 + 2]);
        let end = (buffer as *mut i8).add(kBufferSize);
        let mut ptr = end;
        loop {
            ptr = ptr.sub(1);
            *ptr = *(kHexChars.p() as *const i8).add(number & 0xF);
            number >>= 4;
            if number <= 0 {
                break;
            }
        }
        ptr = ptr.sub(1);
        *ptr = b'x' as i8;
        ptr = ptr.sub(1);
        *ptr = b'0' as i8;
        let length = rt::ptr_diff(end, ptr) as usize;
        let output = StringBuilder::allocate(out, length);
        rt::memcpy(output as *mut rt::c_void, ptr as *const rt::c_void, length);
    }
}

//
// ImmediatesPrinter.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImmediatesPrinter_FullValidationTag {
    pub out_: *mut StringBuilder,
    pub owner_: *mut FunctionBodyDisassembler,
}

impl ImmediatesPrinter_FullValidationTag {
    #[inline]
    pub unsafe fn new(out: *mut StringBuilder, owner: *mut FunctionBodyDisassembler) -> Self {
        Self { out_: out, owner_: owner }
    }

    #[inline]
    pub unsafe fn PrintDepthAsLabel(this: *mut Self, imm_depth: i32) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        let label_start_position = StringBuilder::length((*this).out_);
        let mut depth = imm_depth;
        if (*(*this).owner_).current_opcode_ == kExprDelegate {
            depth = depth.wrapping_add(1);
        }
        // Be robust: if the module is invalid, print what we got.
        if depth < 0 || depth >= __Cr_vector_LabelInfo_450ce::size(&raw const (*(*this).owner_).label_stack_) as i32 {
            op_shl_i32((*this).out_, imm_depth);
            return;
        }
        // If the label's name has already been determined and backpatched, just
        // copy it here.
        let label_info = FunctionBodyDisassembler::label_info((*this).owner_, depth);
        if !(*label_info).start.is_null() {
            StringBuilder::write((*this).out_, (*label_info).start, (*label_info).length);
            return;
        }
        // Determine the label's name and backpatch the line that opened the block.
        NamesProvider::PrintLabelName(
            Self::names(this),
            (*this).out_,
            (*(*this).owner_).func_index_,
            (*label_info).name_section_index,
            {
                let v_1 = (*(*this).owner_).label_generation_index_;
                (*(*this).owner_).label_generation_index_ = v_1.wrapping_add(1);
                v_1
            },
        );
        (*label_info).length = StringBuilder::length((*this).out_).wrapping_sub(label_start_position);
        MultiLineStringBuilder::PatchLabel(
            (*(*this).owner_).out_,
            label_info,
            StringBuilder::start((*this).out_).add(label_start_position),
        );
    }

    #[inline]
    pub unsafe fn PrintSignature(this: *mut Self, sig_index: ModuleTypeIndex) {
        if WasmModule::has_signature((*(*this).owner_).base.module_, sig_index) {
            let sig = WasmModule::signature((*(*this).owner_).base.module_, sig_index);
            // ignored
            PrintSignatureOneLine((*this).out_, sig, 0, Self::names(this), false, NamesProvider::kDontPrintIndex);
        } else {
            op_shl_i8_ptr(
                op_shl_ModuleTypeIndex(op_shl_i8_ptr((*this).out_, c" (signature: ".as_ptr()), sig_index),
                c" INVALID)".as_ptr(),
            );
        }
    }

    #[inline]
    pub unsafe fn BlockType(this: *mut Self, imm: *mut BlockTypeImmediate) {
        if Signature::<ValueType>::all(&raw const (*imm).sig).begin().is_null() {
            Self::PrintSignature(this, (*imm).sig_index);
        } else {
            // ignored
            PrintSignatureOneLine(
                (*this).out_,
                &raw const (*imm).sig,
                0,
                Self::names(this),
                false,
                NamesProvider::kDontPrintIndex,
            );
        }
    }

    #[inline]
    pub unsafe fn HeapType(this: *mut Self, imm: *mut HeapTypeImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        NamesProvider::PrintHeapType(Self::names(this), (*this).out_, (*imm).type_);
        if (*imm).type_.base.has_index() {
            Self::use_type(this, (*imm).type_.ref_index());
        }
    }

    #[inline]
    pub unsafe fn ValueType(this: *mut Self, type_: ValueType) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        NamesProvider::PrintValueType(Self::names(this), (*this).out_, type_);
        if type_.base.has_index() {
            Self::use_type(this, type_.ref_index());
        }
    }

    #[inline]
    pub unsafe fn BranchDepth(this: *mut Self, imm: BranchDepthImmediate) {
        Self::PrintDepthAsLabel(this, imm.depth as i32);
    }

    #[inline]
    pub unsafe fn BranchTable(this: *mut Self, imm: *mut BranchTableImmediate) {
        let mut pc = (*imm).table;
        let mut i: u32 = 0;
        while i <= (*imm).table_count {
            let mut parts = Decoder::read_u32v_FullValidationTag((*this).owner_ as *mut Decoder, pc, c"LEB32".as_ptr());
            let target = __Cr_get_T_610_8d36b::<u32, u32>(&raw mut parts);
            let length = __Cr_get_T_610_04e97::<u32, u32>(&raw mut parts);
            Self::PrintDepthAsLabel(this, *target as i32);
            pc = pc.offset(*length as isize);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn CatchKindToString(this: *mut Self, kind: CatchKind) -> *const i8 {
        match kind {
            kCatch => c"catch".as_ptr(),
            kCatchRef => c"catch_ref".as_ptr(),
            kCatchAll => c"catch_all".as_ptr(),
            kCatchAllRef => c"catch_all_ref".as_ptr(),
            _ => c"<invalid>".as_ptr(),
        }
    }

    #[inline]
    pub unsafe fn TryTable(this: *mut Self, imm: *mut BranchTableImmediate) {
        let mut pc = (*imm).table;
        let mut i: u32 = 0;
        while i < (*imm).table_count {
            let kind =
                Decoder::read_u8_FullValidationTag((*this).owner_ as *mut Decoder, pc, c"expected 1 byte".as_ptr());
            pc = pc.add(1);
            op_shl_i8_ptr(op_shl_i8_ptr((*this).out_, c" ".as_ptr()), Self::CatchKindToString(this, kind));
            if kind == kCatch || kind == kCatchRef {
                let mut parts =
                    Decoder::read_u32v_FullValidationTag((*this).owner_ as *mut Decoder, pc, c"LEB32".as_ptr());
                let tag = __Cr_get_T_610_8d36b::<u32, u32>(&raw mut parts);
                let length = __Cr_get_T_610_04e97::<u32, u32>(&raw mut parts);
                op_shl_i8_ptr((*this).out_, c" ".as_ptr());
                NamesProvider::PrintTagName(Self::names(this), (*this).out_, *tag, NamesProvider::kDontPrintIndex);
                pc = pc.offset(*length as isize);
            }
            let mut parts_2 =
                Decoder::read_u32v_FullValidationTag((*this).owner_ as *mut Decoder, pc, c"LEB32".as_ptr());
            let target = __Cr_get_T_610_8d36b::<u32, u32>(&raw mut parts_2);
            let length = __Cr_get_T_610_04e97::<u32, u32>(&raw mut parts_2);
            Self::PrintDepthAsLabel(this, *target as i32);
            pc = pc.offset(*length as isize);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn EffectHandlerTable(this: *mut Self, imm: *mut EffectHandlerTableImmediate) {
        let mut pc = (*imm).base.table;
        let mut i: u32 = 0;
        while i < (*imm).base.table_count {
            let kind =
                Decoder::read_u8_FullValidationTag((*this).owner_ as *mut Decoder, pc, c"expected 1 byte".as_ptr());
            pc = pc.add(1);
            let mut parts = Decoder::read_u32v_FullValidationTag((*this).owner_ as *mut Decoder, pc, c"LEB32".as_ptr());
            let tag = __Cr_get_T_610_8d36b::<u32, u32>(&raw mut parts);
            let length = __Cr_get_T_610_04e97::<u32, u32>(&raw mut parts);
            op_shl_i8_ptr((*this).out_, c"(on ".as_ptr());
            NamesProvider::PrintTagName(Self::names(this), (*this).out_, *tag, NamesProvider::kDontPrintIndex);
            op_shl_i8_ptr((*this).out_, c" ".as_ptr());
            pc = pc.offset(*length as isize);
            if kind == kOnSuspend {
                let mut parts_2 =
                    Decoder::read_u32v_FullValidationTag((*this).owner_ as *mut Decoder, pc, c"LEB32".as_ptr());
                let target = __Cr_get_T_610_8d36b::<u32, u32>(&raw mut parts_2);
                let tlen = __Cr_get_T_610_04e97::<u32, u32>(&raw mut parts_2);
                Self::PrintDepthAsLabel(this, *target as i32);
                pc = pc.offset(*tlen as isize);
                op_shl_i8_ptr((*this).out_, c")".as_ptr());
            } else {
                op_shl_i8_ptr((*this).out_, c" switch)".as_ptr());
            }
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn CallIndirect(this: *mut Self, imm: *mut CallIndirectImmediate) {
        Self::PrintSignature(this, (*imm).sig_imm.base.index);
        if (*imm).table_imm.base.index != 0 {
            Self::TableIndex(this, &raw mut (*imm).table_imm);
        }
    }

    #[inline]
    pub unsafe fn SelectType(this: *mut Self, imm: *mut SelectTypeImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        NamesProvider::PrintValueType(Self::names(this), (*this).out_, (*imm).type_);
    }

    #[inline]
    pub unsafe fn MemoryAccess(this: *mut Self, imm: *mut MemoryAccessImmediate) {
        if (*imm).mem_index != 0 {
            op_shl_i8_ptr((*this).out_, c" ".as_ptr());
            NamesProvider::PrintMemoryName(
                Self::names(this),
                (*this).out_,
                (*imm).mem_index,
                NamesProvider::kDontPrintIndex,
            );
        }
        if WasmOpcodes::ExtractPrefix((*(*this).owner_).current_opcode_) as i32 == kAtomicPrefix as i32 {
            match (*imm).memory_order {
                atomic_memory_order::kAcqRel => {
                    op_shl_i8_ptr((*this).out_, c" acqrel".as_ptr());
                }
                atomic_memory_order::kSeqCst => {
                    // This is the default. Skip printing it, so that existing operations
                    // are disassembled in the same way as before.
                }
                _ => {
                    op_shl(
                        op_shl_i32(op_shl_i8_ptr((*this).out_, c" INVALID(".as_ptr()), (*imm).memory_order as i32),
                        b')' as i8,
                    );
                }
            }
        }
        if (*imm).offset != 0 {
            crate::src::wasm::wasm_disassembler_impl::op_shl(
                op_shl_i8_ptr((*this).out_, c" offset=".as_ptr()),
                (*imm).offset,
            );
        }
        if (*imm).alignment != GetDefaultAlignment((*(*this).owner_).current_opcode_) {
            op_shl_u32(op_shl_i8_ptr((*this).out_, c" align=".as_ptr()), 1u32.wrapping_shl((*imm).alignment));
        }
    }

    #[inline]
    pub unsafe fn MemoryOrder(this: *mut Self, memory_order: *const MemoryOrderImmediate) {
        match (*memory_order).order {
            atomic_memory_order::kAcqRel => {
                op_shl_i8_ptr((*this).out_, c" acqrel".as_ptr());
                return;
            }
            atomic_memory_order::kSeqCst => {
                op_shl_i8_ptr((*this).out_, c" seqcst".as_ptr());
                return;
            }
            _ => {}
        }
        op_shl(
            op_shl_i32(op_shl_i8_ptr((*this).out_, c" INVALID(".as_ptr()), (*memory_order).order as i32),
            b')' as i8,
        );
    }

    #[inline]
    pub unsafe fn SimdLane(this: *mut Self, imm: *mut SimdLaneImmediate) {
        op_shl_u32(op_shl_i8_ptr((*this).out_, c" ".as_ptr()), (*imm).lane as u32);
    }

    #[inline]
    pub unsafe fn Field(this: *mut Self, imm: *mut FieldImmediate) {
        Self::TypeIndex(this, &raw mut (*imm).struct_imm.base);
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        NamesProvider::PrintFieldName(
            Self::names(this),
            (*this).out_,
            (*imm).struct_imm.base.index.base.index,
            (*imm).field_imm.index,
            NamesProvider::kDontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn Length(this: *mut Self, imm: *mut IndexImmediate) {
        op_shl_u32(op_shl_i8_ptr((*this).out_, c" ".as_ptr()), (*imm).index); // --
    }

    #[inline]
    pub unsafe fn TagIndex(this: *mut Self, imm: *mut TagIndexImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        NamesProvider::PrintTagName(Self::names(this), (*this).out_, (*imm).base.index, NamesProvider::kDontPrintIndex);
    }

    #[inline]
    pub unsafe fn FunctionIndex(this: *mut Self, imm: *mut IndexImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        NamesProvider::PrintFunctionName(
            Self::names(this),
            (*this).out_,
            (*imm).index,
            NamesProvider::kDevTools,
            NamesProvider::kDontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn TypeIndex(this: *mut Self, imm: *mut TypeIndexImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        NamesProvider::PrintTypeName_ModuleTypeIndex(
            Self::names(this),
            (*this).out_,
            (*imm).index,
            NamesProvider::kDontPrintIndex,
        );
        Self::use_type(this, (*imm).index);
    }

    #[inline]
    pub unsafe fn LocalIndex(this: *mut Self, imm: *mut IndexImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        NamesProvider::PrintLocalName(
            Self::names(this),
            (*this).out_,
            Self::func_index(this),
            (*imm).index,
            NamesProvider::kDontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn GlobalIndex(this: *mut Self, imm: *mut IndexImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        NamesProvider::PrintGlobalName(Self::names(this), (*this).out_, (*imm).index, NamesProvider::kDontPrintIndex);
    }

    #[inline]
    pub unsafe fn TableIndex(this: *mut Self, imm: *mut TableIndexImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        NamesProvider::PrintTableName(
            Self::names(this),
            (*this).out_,
            (*imm).base.index,
            NamesProvider::kDontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn MemoryIndex(this: *mut Self, imm: *mut MemoryIndexImmediate) {
        if (*imm).base.index == 0 {
            return;
        }
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        NamesProvider::PrintMemoryName(
            Self::names(this),
            (*this).out_,
            (*imm).base.index,
            NamesProvider::kDontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn DataSegmentIndex(this: *mut Self, imm: *mut IndexImmediate) {
        if kSkipDataSegmentNames {
            op_shl_u32(op_shl_i8_ptr((*this).out_, c" ".as_ptr()), (*imm).index);
        } else {
            op_shl_i8_ptr((*this).out_, c" ".as_ptr());
            NamesProvider::PrintDataSegmentName(
                Self::names(this),
                (*this).out_,
                (*imm).index,
                NamesProvider::kDontPrintIndex,
            );
        }
    }

    #[inline]
    pub unsafe fn ElemSegmentIndex(this: *mut Self, imm: *mut IndexImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        NamesProvider::PrintElementSegmentName(
            Self::names(this),
            (*this).out_,
            (*imm).index,
            NamesProvider::kDontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn I32Const(this: *mut Self, imm: *mut ImmI32Immediate) {
        op_shl_i32(op_shl_i8_ptr((*this).out_, c" ".as_ptr()), (*imm).value); // --
    }

    #[inline]
    pub unsafe fn I64Const(this: *mut Self, imm: *mut ImmI64Immediate) {
        if (*imm).value >= 0 {
            crate::src::wasm::wasm_disassembler_impl::op_shl(
                op_shl_i8_ptr((*this).out_, c" ".as_ptr()),
                (*imm).value as usize,
            );
        } else {
            crate::src::wasm::wasm_disassembler_impl::op_shl(
                op_shl_i8_ptr((*this).out_, c" -".as_ptr()),
                (!((*imm).value as usize)).wrapping_add(1),
            );
        }
    }

    #[inline]
    pub unsafe fn F32Const(this: *mut Self, imm: ImmF32Immediate) {
        let f = imm.value;
        if f == 0.0 {
            op_shl_i8_ptr((*this).out_, if 1.0 / f < 0.0 { c" -0.0".as_ptr() } else { c" 0.0".as_ptr() });
        } else if isinf(f) {
            op_shl_i8_ptr((*this).out_, if f > 0.0 { c" inf".as_ptr() } else { c" -inf".as_ptr() });
        } else if isnan(f) {
            let bits = base_bit_cast_T_144_2b5b3::<f32, u32>(&raw const f);
            let payload = bits & 0x7F_FFFF;
            let signbit = bits >> 31;
            if payload == 0x40_0000 {
                op_shl_i8_ptr((*this).out_, if signbit == 1 { c" -nan".as_ptr() } else { c" nan".as_ptr() });
            } else {
                op_shl_i8_ptr(
                    (*this).out_,
                    if signbit == 1 {
                        c" -nan:".as_ptr() as *const [i8; 7]
                    } else {
                        c" +nan:".as_ptr() as *const [i8; 7]
                    } as *const i8,
                );
                FunctionBodyDisassembler::PrintHexNumber((*this).owner_, (*this).out_, payload as usize);
            }
        } else {
            rt::local!(o, ostringstream);
            ostringstream::ctor(o);
            let _o = rt::guard(o);
            // TODO(dlehmann): Change to `std::format` (C++20) or to `std::to_chars`
            // (C++17) once available, so that `0.1` isn't printed as `0.100000001`
            // any more.
            ostream::op_shl_f32(op_shl___iom_t5_ref(o as *mut ostream, __Cr_setprecision_i32_62ece(9)), f);
            {
                rt::temp!(t_1, basic_string<i8>);
                op_shl_string_ref(op_shl_i8_ptr((*this).out_, c" ".as_ptr()), {
                    ostringstream::str__const(t_1.p(), o);
                    t_1.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn F64Const(this: *mut Self, imm: ImmF64Immediate) {
        let d = imm.value;
        if d == 0.0 {
            op_shl_i8_ptr((*this).out_, if 1.0 / d < 0.0 { c" -0.0".as_ptr() } else { c" 0.0".as_ptr() });
        } else if isinf_f64(d) {
            op_shl_i8_ptr((*this).out_, if d > 0.0 { c" inf".as_ptr() } else { c" -inf".as_ptr() });
        } else if isnan_f64(d) {
            let bits = base_bit_cast_T_144_2b5b3::<f64, usize>(&raw const d);
            let payload = bits & 0xF_FFFF_FFFF_FFFF;
            let signbit = bits >> 63;
            if payload == 0x8_0000_0000_0000 {
                op_shl_i8_ptr((*this).out_, if signbit == 1 { c" -nan".as_ptr() } else { c" nan".as_ptr() });
            } else {
                op_shl_i8_ptr(
                    (*this).out_,
                    if signbit == 1 {
                        c" -nan:".as_ptr() as *const [i8; 7]
                    } else {
                        c" +nan:".as_ptr() as *const [i8; 7]
                    } as *const i8,
                );
                FunctionBodyDisassembler::PrintHexNumber((*this).owner_, (*this).out_, payload);
            }
        } else {
            rt::local!(buffer, [i8; 100]);
            let str_ = DoubleToStringView(d, base_VectorOf_T_usize_249_a1b3f::<i8>(buffer as *mut i8, 100));
            op_shl_string_view(op_shl_i8_ptr((*this).out_, c" ".as_ptr()), str_);
        }
    }

    #[inline]
    pub unsafe fn S128Const(this: *mut Self, imm: *mut Simd128Immediate) {
        if (*(*this).owner_).current_opcode_ == kExprI8x16Shuffle {
            for i in 0..16i32 {
                op_shl_u32(
                    op_shl_i8_ptr((*this).out_, c" ".as_ptr()),
                    *(&raw mut (*imm).value as *mut u8).offset(i as isize) as u32,
                );
            }
        } else {
            op_shl_i8_ptr((*this).out_, c" i32x4".as_ptr());
            for i in 0..4i32 {
                op_shl_i8_ptr((*this).out_, c" 0x".as_ptr());
                let mut j: i32 = 3;
                while j >= 0 {
                    // Little endian.
                    let b = *(&raw mut (*imm).value as *mut u8).offset(i.wrapping_mul(4).wrapping_add(j) as isize);
                    op_shl((*this).out_, *(kUpperHexChars.p() as *const i8).offset((b as i32 >> 4) as isize));
                    op_shl((*this).out_, *(kUpperHexChars.p() as *const i8).offset((b & 0xF) as isize));
                    j = j.wrapping_sub(1);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn StringConst(this: *mut Self, imm: *mut StringConstImmediate) {
        if (*imm).index as usize
            >= vector_WasmStringRefLiteral::size(&raw const (*(*(*this).owner_).base.module_).stringref_literals)
        {
            op_shl_i8_ptr(op_shl_u32(op_shl_i8_ptr((*this).out_, c" ".as_ptr()), (*imm).index), c" INVALID".as_ptr());
            return;
        }
        if (*(*this).owner_).wire_bytes_.start().is_null() {
            op_shl_u32(op_shl_i8_ptr((*this).out_, c" ".as_ptr()), (*imm).index);
            return;
        }
        op_shl_i8_ptr((*this).out_, c" \"".as_ptr());
        let lit = vector_WasmStringRefLiteral::op_index_const(
            &raw const (*(*(*this).owner_).base.module_).stringref_literals,
            (*imm).index as usize,
        );
        let start = (*(*this).owner_).wire_bytes_.start().offset((*lit).source.offset() as isize);
        if (*lit).source.length() <= ImmediatesPrinter_FullValidationTag_StringConst_kMaxCharsPrinted {
            let end = (*(*this).owner_).wire_bytes_.start().offset((*lit).source.end_offset() as isize);
            PrintStringRaw((*this).out_, start, end);
        } else {
            let end = start.offset(ImmediatesPrinter_FullValidationTag_StringConst_kMaxCharsPrinted as isize).sub(1);
            PrintStringRaw((*this).out_, start, end);
            op_shl_i8_ptr((*this).out_, c"…".as_ptr());
        }
        op_shl((*this).out_, b'"' as i8);
        if kIndicesAsComments {
            op_shl_i8_ptr(op_shl_u32(op_shl_i8_ptr((*this).out_, c" (;".as_ptr()), (*imm).index), c";)".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn MemoryInit(this: *mut Self, imm: *mut MemoryInitImmediate) {
        Self::DataSegmentIndex(this, &raw mut (*imm).data_segment);
        if (*imm).memory.base.index != 0 {
            op_shl_u32(op_shl_i8_ptr((*this).out_, c" ".as_ptr()), (*imm).memory.base.index);
        }
    }

    #[inline]
    pub unsafe fn MemoryCopy(this: *mut Self, imm: *mut MemoryCopyImmediate) {
        if (*imm).memory_dst.base.index == 0 && (*imm).memory_src.base.index == 0 {
            return;
        }
        op_shl_u32(op_shl_i8_ptr((*this).out_, c" ".as_ptr()), (*imm).memory_dst.base.index);
        op_shl_u32(op_shl_i8_ptr((*this).out_, c" ".as_ptr()), (*imm).memory_src.base.index);
    }

    #[inline]
    pub unsafe fn TableInit(this: *mut Self, imm: *mut TableInitImmediate) {
        if (*imm).table.base.index != 0 {
            Self::TableIndex(this, &raw mut (*imm).table);
        }
        Self::ElemSegmentIndex(this, &raw mut (*imm).element_segment);
    }

    #[inline]
    pub unsafe fn TableCopy(this: *mut Self, imm: *mut TableCopyImmediate) {
        if (*imm).table_dst.base.index == 0 && (*imm).table_src.base.index == 0 {
            return;
        }
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        NamesProvider::PrintTableName(
            Self::names(this),
            (*this).out_,
            (*imm).table_dst.base.index,
            NamesProvider::kDontPrintIndex,
        );
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        NamesProvider::PrintTableName(
            Self::names(this),
            (*this).out_,
            (*imm).table_src.base.index,
            NamesProvider::kDontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn ArrayCopy(this: *mut Self, dst: *mut TypeIndexImmediate, src: *mut TypeIndexImmediate) {
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        NamesProvider::PrintTypeName_ModuleTypeIndex(
            Self::names(this),
            (*this).out_,
            (*dst).index,
            NamesProvider::kDontPrintIndex,
        );
        op_shl_i8_ptr((*this).out_, c" ".as_ptr());
        NamesProvider::PrintTypeName_ModuleTypeIndex(
            Self::names(this),
            (*this).out_,
            (*src).index,
            NamesProvider::kDontPrintIndex,
        );
        Self::use_type(this, (*dst).index);
        Self::use_type(this, (*src).index);
    }

    #[inline]
    pub unsafe fn use_type(this: *mut Self, type_index: ModuleTypeIndex) {
        set_u32::__Cr_insert_u32_ref_cc683(&raw mut (*(*this).owner_).used_types_, &raw const type_index.base.index);
    }

    #[inline]
    pub unsafe fn names(this: *mut Self) -> *mut NamesProvider { (*(*this).owner_).names_ }

    #[inline]
    pub unsafe fn func_index(this: *mut Self) -> u32 { (*(*this).owner_).func_index_ }
}

pub const ImmediatesPrinter_FullValidationTag_StringConst_kMaxCharsPrinted: u32 = 40;

impl FunctionBodyDisassembler {
    pub unsafe fn PrintImmediatesAndGetLength(this: *mut Self, out: *mut StringBuilder) -> u32 {
        let mut imm_printer = ImmediatesPrinter_FullValidationTag::new(out, this);
        <WasmDecoder<Decoder_FullValidationTag>>::OpcodeLength_84f4(
            this as *mut WasmDecoder<Decoder_FullValidationTag>,
            (*this).base.base.pc_,
            &raw mut imm_printer,
        )
    }
}

impl OffsetsProvider {
    //
    // OffsetsProvider.

    pub unsafe fn CollectOffsets(this: *mut Self, module: *const WasmModule, wire_bytes: base_Vector_d161b<u8>) {
        (*this).num_imported_tables_ = (*module).num_imported_tables;
        (*this).num_imported_globals_ = (*module).num_imported_globals;
        (*this).num_imported_tags_ = (*module).num_imported_tags;
        vector_BigO::__Cr_reserve_usize_4df19(
            &raw mut (*this).type_offsets_,
            vector_TypeDefinition::size(&raw const (*module).types),
        );
        vector_BigO::__Cr_reserve_usize_4df19(
            &raw mut (*this).import_offsets_,
            vector_WasmImport::size(&raw const (*module).import_table),
        );
        vector_BigO::__Cr_reserve_usize_4df19(
            &raw mut (*this).table_offsets_,
            vector_WasmTable::size(&raw const (*module).tables).wrapping_sub((*this).num_imported_tables_ as usize),
        );
        vector_BigO::__Cr_reserve_usize_4df19(
            &raw mut (*this).tag_offsets_,
            vector_WasmTag::size(&raw const (*module).tags).wrapping_sub((*this).num_imported_tags_ as usize),
        );
        vector_BigO::__Cr_reserve_usize_4df19(
            &raw mut (*this).global_offsets_,
            vector_WasmGlobal::size(&raw const (*module).globals).wrapping_sub((*this).num_imported_globals_ as usize),
        );
        vector_BigO::__Cr_reserve_usize_4df19(
            &raw mut (*this).element_offsets_,
            vector_WasmElemSegment::size(&raw const (*module).elem_segments),
        );
        vector_BigO::__Cr_reserve_usize_4df19(
            &raw mut (*this).data_offsets_,
            vector_WasmDataSegment::size(&raw const (*module).data_segments),
        );
        vector_RecGroup::__Cr_reserve_usize_4df19(&raw mut (*this).recgroups_, 4); // We can't know, so this is just a guess.
        let mut unused_detected_features = WasmDetectedFeatures::new();
        rt::local!(decoder, ModuleDecoderImpl);
        ModuleDecoderImpl::ctor(
            decoder,
            WasmEnabledFeatures::All(),
            wire_bytes,
            &raw mut unused_detected_features,
            this as *mut ITracer,
        );
        let _decoder = rt::guard(decoder);
        let kNoVerifyFunctions = false;
        {
            rt::temp!(t_1, Result_<shared_ptr<WasmModule>>);
            ModuleDecoderImpl::DecodeModule(t_1.p(), decoder, kNoVerifyFunctions);
            t_1.live();
        }
    }
}

impl ModuleDisassembler {
    //
    // ModuleDisassembler.

    pub unsafe fn ctor(
        this: *mut Self,
        out: *mut MultiLineStringBuilder,
        module: *const WasmModule,
        names: *mut NamesProvider,
        wire_bytes: ModuleWireBytes,
        allocator: *mut AccountingAllocator,
        mut offsets_provider: unique_ptr_OffsetsProvider,
        function_body_offsets: *mut vector_i32,
    ) {
        let _offsets_provider = rt::guard(&raw mut offsets_provider);
        (*this).out_ = out;
        (*this).module_ = module;
        (*this).names_ = names;
        (*this).wire_bytes_ = wire_bytes;
        (*this).start_ = (*this).wire_bytes_.start();
        Zone::ctor(&raw mut (*this).zone_, allocator, c"disassembler zone".as_ptr());
        (*this).offsets_ =
            unique_ptr_OffsetsProvider::new_165(unique_ptr_OffsetsProvider::release(&raw mut offsets_provider));
        (*this).function_body_offsets_ = function_body_offsets;
        if !(*this).offsets_.to_bool() {
            unique_ptr_OffsetsProvider::op_assign_unique_ptr_OffsetsProvider_ref(
                &raw mut (*this).offsets_,
                &mut rt::scoped(make_unique_OffsetsProvider_0()).0,
            );
            OffsetsProvider::CollectOffsets((*this).offsets_.op_arrow(), module, (*this).wire_bytes_.module_bytes());
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        unique_ptr_OffsetsProvider::__Cr_dtor_d0fb4(&raw mut (*this).offsets_);
        Zone::dtor(&raw mut (*this).zone_);
    }

    pub unsafe fn PrintTypeDefinition(
        this: *mut Self,
        type_index: u32,
        indentation: Indentation,
        index_as_comment: NamesProvider_IndexAsComment,
    ) {
        let offset = OffsetsProvider::type_offset((*this).offsets_.op_arrow(), type_index);
        MultiLineStringBuilder::NextLine((*this).out_, offset);
        op_shl_i8_ptr(op_shl_Indentation((*this).out_ as *mut StringBuilder, indentation), c"(type ".as_ptr());
        let mut num_closing_parens: usize = 2; // One for "(type", one for "(struct" etc.
        NamesProvider::PrintTypeName((*this).names_, (*this).out_ as *mut StringBuilder, type_index, index_as_comment);
        let type_ = vector_TypeDefinition::op_index_const(&raw const (*(*this).module_).types, type_index as usize);
        if !(*type_).supertype.op_eq(kNoSuperType) {
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" (sub ".as_ptr());
            num_closing_parens = num_closing_parens.wrapping_add(1);
            if (*type_).is_final {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"final ".as_ptr());
            }
            NamesProvider::PrintTypeName_ModuleTypeIndex(
                (*this).names_,
                (*this).out_ as *mut StringBuilder,
                (*type_).supertype,
                NamesProvider::kDontPrintIndex,
            );
        }
        if TypeDefinition::is_descriptor(type_) {
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" (describes ".as_ptr());
            NamesProvider::PrintTypeName_ModuleTypeIndex(
                (*this).names_,
                (*this).out_ as *mut StringBuilder,
                (*type_).describes,
                NamesProvider::kDontPrintIndex,
            );
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
        }
        if TypeDefinition::has_descriptor(type_) {
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" (descriptor ".as_ptr());
            NamesProvider::PrintTypeName_ModuleTypeIndex(
                (*this).names_,
                (*this).out_ as *mut StringBuilder,
                (*type_).descriptor,
                NamesProvider::kDontPrintIndex,
            );
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
        }
        if (*type_).kind == TypeDefinition::kArray {
            let atype = *(*type_).array_type();
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" (array".as_ptr());
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*type_).is_shared) {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" shared".as_ptr());
            }
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" (field ".as_ptr());
            Self::PrintMutableType(this, (*atype).base.mutability(), (*atype).element_type());
            num_closing_parens = num_closing_parens.wrapping_add(1); // Closes "(field ...".
        } else if (*type_).kind == TypeDefinition::kStruct {
            let stype = *(*type_).struct_type();
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" (struct".as_ptr());
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*type_).is_shared) {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" shared".as_ptr());
            }
            let break_lines = StructTypeBase::field_count(stype as *const StructTypeBase) > 2;
            let mut i: u32 = 0;
            while i < StructTypeBase::field_count(stype as *const StructTypeBase) {
                Self::LineBreakOrSpace(this, break_lines, indentation, offset);
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"(field ".as_ptr());
                NamesProvider::PrintFieldName(
                    (*this).names_,
                    (*this).out_ as *mut StringBuilder,
                    type_index,
                    i,
                    NamesProvider::kDontPrintIndex,
                );
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" ".as_ptr());
                Self::PrintMutableType(
                    this,
                    StructTypeBase::mutability(stype as *const StructTypeBase, i),
                    StructType::field(stype, i),
                );
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
                i = i.wrapping_add(1);
            }
        } else if (*type_).kind == TypeDefinition::kFunction {
            let sig = (*type_).function_sig;
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" (func".as_ptr());
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*type_).is_shared) {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" shared".as_ptr());
            }
            let break_lines = Signature::<ValueType>::parameter_count(sig)
                .wrapping_add(Signature::<ValueType>::return_count(sig))
                > 2;
            let mut i: u32 = 0;
            while (i as usize) < Signature::<ValueType>::parameter_count(sig) {
                Self::LineBreakOrSpace(this, break_lines, indentation, offset);
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"(param ".as_ptr());
                NamesProvider::PrintLocalName(
                    (*this).names_,
                    (*this).out_ as *mut StringBuilder,
                    type_index,
                    i,
                    NamesProvider::kDontPrintIndex,
                );
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" ".as_ptr());
                NamesProvider::PrintValueType(
                    (*this).names_,
                    (*this).out_ as *mut StringBuilder,
                    Signature::<ValueType>::GetParam(sig, i as usize),
                );
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
                i = i.wrapping_add(1);
            }
            let mut i: u32 = 0;
            while (i as usize) < Signature::<ValueType>::return_count(sig) {
                Self::LineBreakOrSpace(this, break_lines, indentation, offset);
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"(result ".as_ptr());
                NamesProvider::PrintValueType(
                    (*this).names_,
                    (*this).out_ as *mut StringBuilder,
                    Signature::<ValueType>::GetReturn(sig, i as usize),
                );
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
                i = i.wrapping_add(1);
            }
        }
        let parens: *const i8 = c")))))".as_ptr();
        StringBuilder::write((*this).out_ as *mut StringBuilder, parens, num_closing_parens);
    }

    pub unsafe fn PrintModule(this: *mut Self, mut indentation: Indentation, max_mb: usize) {
        // 0. General infrastructure.
        // We don't store import/export information on {WasmTag} currently.
        let num_tags = vector_WasmTag::size(&raw const (*(*this).module_).tags);
        rt::local!(exported_tags, vector_bool);
        vector_bool::ctor_bool_ref(exported_tags, num_tags, &false);
        let _exported_tags = rt::guard(exported_tags);
        for ex in rt::each(
            vector_WasmExport::begin_const(&raw const (*(*this).module_).export_table).__i_,
            vector_WasmExport::end_const(&raw const (*(*this).module_).export_table).__i_,
        ) {
            if (*ex).kind == kExternalTag {
                __bit_reference::<vector_bool>::op_assign(
                    &mut vector_bool::op_index(exported_tags, (*ex).index as usize),
                    true,
                );
            }
        }
        // I. Module name.
        op_shl_i8_ptr(op_shl_Indentation((*this).out_ as *mut StringBuilder, indentation), c"(module".as_ptr());
        if (*(*this).module_).name.is_set() {
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" $".as_ptr());
            let name_start = (*this).start_.offset((*(*this).module_).name.offset() as isize);
            StringBuilder::write_u8_ptr(
                (*this).out_ as *mut StringBuilder,
                name_start,
                (*(*this).module_).name.length() as usize,
            );
        }
        Indentation::increase(&raw mut indentation);
        // II. Types
        let mut recgroup_index: u32 = 0;
        let mut recgroup = OffsetsProvider::recgroup((*this).offsets_.op_arrow(), recgroup_index);
        recgroup_index = recgroup_index.wrapping_add(1);
        let mut in_explicit_recgroup = false;
        let mut i: u32 = 0;
        while (i as usize) < vector_TypeDefinition::size(&raw const (*(*this).module_).types) {
            'next: {
                // No need to check {recgroup.valid()}, as the comparison will simply
                // never be true otherwise.
                while i == recgroup.start_type_index {
                    MultiLineStringBuilder::NextLine((*this).out_, recgroup.offset);
                    op_shl_i8_ptr(
                        op_shl_Indentation((*this).out_ as *mut StringBuilder, indentation),
                        c"(rec".as_ptr(),
                    );
                    if recgroup.end_type_index == i {
                        // Empty recgroup.
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
                        recgroup = OffsetsProvider::recgroup((*this).offsets_.op_arrow(), recgroup_index);
                        recgroup_index = recgroup_index.wrapping_add(1);
                    } else {
                        in_explicit_recgroup = true;
                        Indentation::increase(&raw mut indentation);
                        break;
                    }
                }
                if kSkipFunctionTypesInTypeSection
                    && WasmModule::has_signature((*this).module_, ModuleTypeIndex { base: TypeIndex { index: i } })
                    && !in_explicit_recgroup
                {
                    break 'next;
                }
                Self::PrintTypeDefinition(this, i, indentation, kIndicesAsComments);
                if in_explicit_recgroup && i == recgroup.end_type_index.wrapping_sub(1) {
                    in_explicit_recgroup = false;
                    Indentation::decrease(&raw mut indentation);
                    // The end of a recgroup is implicit in the wire bytes, so repeat the
                    // previous line's offset for it.
                    let offset = MultiLineStringBuilder::current_line_bytecode_offset((*this).out_);
                    MultiLineStringBuilder::NextLine((*this).out_, offset);
                    op_shl_i8_ptr(op_shl_Indentation((*this).out_ as *mut StringBuilder, indentation), c")".as_ptr());
                    recgroup = OffsetsProvider::recgroup((*this).offsets_.op_arrow(), recgroup_index);
                    recgroup_index = recgroup_index.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        while OffsetsProvider_RecGroup::valid(&raw mut recgroup) {
            // There could be empty recgroups at the end of the type section.
            MultiLineStringBuilder::NextLine((*this).out_, recgroup.offset);
            op_shl_i8_ptr(op_shl_Indentation((*this).out_ as *mut StringBuilder, indentation), c"(rec)".as_ptr());
            recgroup = OffsetsProvider::recgroup((*this).offsets_.op_arrow(), recgroup_index);
            recgroup_index = recgroup_index.wrapping_add(1);
        }
        // III. Imports
        let mut i: u32 = 0;
        while (i as usize) < vector_WasmImport::size(&raw const (*(*this).module_).import_table) {
            let import = vector_WasmImport::op_index_const(&raw const (*(*this).module_).import_table, i as usize);
            MultiLineStringBuilder::NextLine(
                (*this).out_,
                OffsetsProvider::import_offset((*this).offsets_.op_arrow(), i),
            );
            op_shl_Indentation((*this).out_ as *mut StringBuilder, indentation);
            match (*import).kind {
                kExternalTable => {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"(table ".as_ptr());
                    NamesProvider::PrintTableName(
                        (*this).names_,
                        (*this).out_ as *mut StringBuilder,
                        (*import).index,
                        kIndicesAsComments,
                    );
                    let table = vector_WasmTable::op_index_const(
                        &raw const (*(*this).module_).tables,
                        (*import).index as usize,
                    );
                    if (*table).exported {
                        Self::PrintExportName(this, kExternalTable, (*import).index);
                    }
                    Self::PrintImportName(this, import);
                    Self::PrintTable(this, table);
                }
                kExternalFunction | kExternalExactFunction => {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"(func ".as_ptr());
                    NamesProvider::PrintFunctionName(
                        (*this).names_,
                        (*this).out_ as *mut StringBuilder,
                        (*import).index,
                        NamesProvider::kDevTools,
                        kIndicesAsComments,
                    );
                    let func = vector_WasmFunction::op_index_const(
                        &raw const (*(*this).module_).functions,
                        (*import).index as usize,
                    );
                    // Exports always use non-exact kExternalFunction, because exact
                    // exports would provide no benefit.
                    if (*func).exported {
                        Self::PrintExportName(this, kExternalFunction, (*import).index);
                    }
                    Self::PrintImportName(this, import);
                    if (*import).kind == kExternalExactFunction {
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"(exact ".as_ptr());
                    }
                    PrintSignatureOneLine(
                        (*this).out_ as *mut StringBuilder,
                        (*func).sig,
                        (*import).index,
                        (*this).names_,
                        false,
                        NamesProvider::kDontPrintIndex,
                    );
                    if (*import).kind == kExternalExactFunction {
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
                    }
                }
                kExternalGlobal => {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"(global ".as_ptr());
                    NamesProvider::PrintGlobalName(
                        (*this).names_,
                        (*this).out_ as *mut StringBuilder,
                        (*import).index,
                        kIndicesAsComments,
                    );
                    let global = vector_WasmGlobal::op_index_const(
                        &raw const (*(*this).module_).globals,
                        (*import).index as usize,
                    );
                    if (*global).exported {
                        Self::PrintExportName(this, kExternalGlobal, (*import).index);
                    }
                    Self::PrintImportName(this, import);
                    Self::PrintGlobal(this, global);
                }
                kExternalMemory => {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"(memory ".as_ptr());
                    NamesProvider::PrintMemoryName(
                        (*this).names_,
                        (*this).out_ as *mut StringBuilder,
                        (*import).index,
                        kIndicesAsComments,
                    );
                    if (*vector_WasmMemory::op_index_const(
                        &raw const (*(*this).module_).memories,
                        (*import).index as usize,
                    ))
                    .exported
                    {
                        Self::PrintExportName(this, kExternalMemory, 0);
                    }
                    Self::PrintImportName(this, import);
                    Self::PrintMemory(
                        this,
                        vector_WasmMemory::op_index_const(
                            &raw const (*(*this).module_).memories,
                            (*import).index as usize,
                        ),
                    );
                }
                kExternalTag => {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"(tag ".as_ptr());
                    NamesProvider::PrintTagName(
                        (*this).names_,
                        (*this).out_ as *mut StringBuilder,
                        (*import).index,
                        kIndicesAsComments,
                    );
                    Self::PrintImportName(this, import);
                    if vector_bool::op_index(exported_tags, (*import).index as usize).to_bool() {
                        Self::PrintExportName(this, kExternalTag, (*import).index);
                    }
                    Self::PrintTagSignature(
                        this,
                        (*vector_WasmTag::op_index_const(&raw const (*(*this).module_).tags, (*import).index as usize))
                            .sig,
                    );
                }
                _ => {}
            }
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
            i = i.wrapping_add(1);
        }
        // IV. Tables
        let mut i = (*(*this).module_).num_imported_tables;
        while (i as usize) < vector_WasmTable::size(&raw const (*(*this).module_).tables) {
            let table = vector_WasmTable::op_index_const(&raw const (*(*this).module_).tables, i as usize);
            MultiLineStringBuilder::NextLine(
                (*this).out_,
                OffsetsProvider::table_offset((*this).offsets_.op_arrow(), i),
            );
            op_shl_i8_ptr(op_shl_Indentation((*this).out_ as *mut StringBuilder, indentation), c"(table ".as_ptr());
            NamesProvider::PrintTableName((*this).names_, (*this).out_ as *mut StringBuilder, i, kIndicesAsComments);
            if (*table).exported {
                Self::PrintExportName(this, kExternalTable, i);
            }
            Self::PrintTable(this, table);
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
            i = i.wrapping_add(1);
        }
        // V. Memories
        let num_memories = vector_WasmMemory::size(&raw const (*(*this).module_).memories) as u32;
        for memory_index in 0..num_memories {
            let memory =
                vector_WasmMemory::op_index_const(&raw const (*(*this).module_).memories, memory_index as usize);
            if (*memory).imported {
                continue;
            }
            MultiLineStringBuilder::NextLine((*this).out_, OffsetsProvider::memory_offset((*this).offsets_.op_arrow()));
            op_shl_i8_ptr(op_shl_Indentation((*this).out_ as *mut StringBuilder, indentation), c"(memory ".as_ptr());
            NamesProvider::PrintMemoryName(
                (*this).names_,
                (*this).out_ as *mut StringBuilder,
                memory_index,
                kIndicesAsComments,
            );
            if (*memory).exported {
                Self::PrintExportName(this, kExternalMemory, memory_index);
            }
            Self::PrintMemory(this, memory);
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
        }
        // VI.Tags
        let mut i = (*(*this).module_).num_imported_tags;
        while (i as usize) < vector_WasmTag::size(&raw const (*(*this).module_).tags) {
            let tag = vector_WasmTag::op_index_const(&raw const (*(*this).module_).tags, i as usize);
            MultiLineStringBuilder::NextLine((*this).out_, OffsetsProvider::tag_offset((*this).offsets_.op_arrow(), i));
            op_shl_i8_ptr(op_shl_Indentation((*this).out_ as *mut StringBuilder, indentation), c"(tag ".as_ptr());
            NamesProvider::PrintTagName((*this).names_, (*this).out_ as *mut StringBuilder, i, kIndicesAsComments);
            if vector_bool::op_index(exported_tags, i as usize).to_bool() {
                Self::PrintExportName(this, kExternalTag, i);
            }
            Self::PrintTagSignature(this, (*tag).sig);
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
            i = i.wrapping_add(1);
        }
        // VII. String literals
        let num_strings = vector_WasmStringRefLiteral::size(&raw const (*(*this).module_).stringref_literals);
        let mut i: u32 = 0;
        while (i as usize) < num_strings {
            let lit = *vector_WasmStringRefLiteral::op_index_const(
                &raw const (*(*this).module_).stringref_literals,
                i as usize,
            );
            MultiLineStringBuilder::NextLine(
                (*this).out_,
                OffsetsProvider::string_offset((*this).offsets_.op_arrow(), i),
            );
            op_shl_i8_ptr(op_shl_Indentation((*this).out_ as *mut StringBuilder, indentation), c"(string \"".as_ptr());
            Self::PrintString(this, lit.source);
            op_shl((*this).out_ as *mut StringBuilder, b'"' as i8);
            if kIndicesAsComments {
                op_shl_i8_ptr(
                    op_shl_u32(op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" (;".as_ptr()), i),
                    c";)".as_ptr(),
                );
            }
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
            i = i.wrapping_add(1);
        }
        // VIII. Globals
        let mut i = (*(*this).module_).num_imported_globals;
        while (i as usize) < vector_WasmGlobal::size(&raw const (*(*this).module_).globals) {
            let global = vector_WasmGlobal::op_index_const(&raw const (*(*this).module_).globals, i as usize);
            MultiLineStringBuilder::NextLine(
                (*this).out_,
                OffsetsProvider::global_offset((*this).offsets_.op_arrow(), i),
            );
            op_shl_i8_ptr(op_shl_Indentation((*this).out_ as *mut StringBuilder, indentation), c"(global ".as_ptr());
            NamesProvider::PrintGlobalName((*this).names_, (*this).out_ as *mut StringBuilder, i, kIndicesAsComments);
            if (*global).exported {
                Self::PrintExportName(this, kExternalGlobal, i);
            }
            Self::PrintGlobal(this, global);
            Self::PrintInitExpression(this, &raw const (*global).init, (*global).type_);
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
            i = i.wrapping_add(1);
        }
        // IX. Start
        if (*(*this).module_).start_function_index >= 0 {
            MultiLineStringBuilder::NextLine((*this).out_, OffsetsProvider::start_offset((*this).offsets_.op_arrow()));
            op_shl_i8_ptr(op_shl_Indentation((*this).out_ as *mut StringBuilder, indentation), c"(start ".as_ptr());
            NamesProvider::PrintFunctionName(
                (*this).names_,
                (*this).out_ as *mut StringBuilder,
                (*(*this).module_).start_function_index as u32,
                NamesProvider::kDevTools,
                NamesProvider::kDontPrintIndex,
            );
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
        }
        // X. Elements
        let mut i: u32 = 0;
        while (i as usize) < vector_WasmElemSegment::size(&raw const (*(*this).module_).elem_segments) {
            {
                let elem =
                    vector_WasmElemSegment::op_index_const(&raw const (*(*this).module_).elem_segments, i as usize);
                MultiLineStringBuilder::NextLine(
                    (*this).out_,
                    OffsetsProvider::element_offset((*this).offsets_.op_arrow(), i),
                );
                op_shl_i8_ptr(op_shl_Indentation((*this).out_ as *mut StringBuilder, indentation), c"(elem ".as_ptr());
                NamesProvider::PrintElementSegmentName(
                    (*this).names_,
                    (*this).out_ as *mut StringBuilder,
                    i,
                    kIndicesAsComments,
                );
                if (*elem).status == WasmElemSegment::kStatusDeclarative {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" declare".as_ptr());
                } else if (*elem).status == WasmElemSegment::kStatusActive {
                    if (*elem).table_index != 0 {
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" (table ".as_ptr());
                        NamesProvider::PrintTableName(
                            (*this).names_,
                            (*this).out_ as *mut StringBuilder,
                            (*elem).table_index,
                            NamesProvider::kDontPrintIndex,
                        );
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
                    }
                    Self::PrintInitExpression(this, &raw const (*elem).offset, kWasmI32.to_ValueType());
                }
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" ".as_ptr());
                if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*elem).shared) {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"shared ".as_ptr());
                }
                NamesProvider::PrintValueType((*this).names_, (*this).out_ as *mut StringBuilder, (*elem).type_);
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
                Decoder::consume_bytes(decoder as *mut Decoder, (*elem).elements_wire_bytes_offset, c"skip".as_ptr());
                let mut j: usize = 0;
                while j < (*elem).element_count as usize {
                    let entry = ModuleDecoderImpl::consume_element_segment_entry(
                        decoder,
                        (*this).module_ as *mut WasmModule,
                        elem,
                    );
                    Self::PrintInitExpression(this, &raw const entry, (*elem).type_);
                    j = j.wrapping_add(1);
                }
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
            }
            i = i.wrapping_add(1);
        }
        // For the FunctionBodyDisassembler, we flip the convention: {NextLine} is
        // now called *after* printing something, instead of before.
        if StringBuilder::length((*this).out_ as *const StringBuilder) != 0 {
            MultiLineStringBuilder::NextLine((*this).out_, 0);
        }
        // XI. Code / function bodies.
        if !(*this).function_body_offsets_.is_null() {
            let num_defined_functions = vector_WasmFunction::size(&raw const (*(*this).module_).functions)
                .wrapping_sub((*(*this).module_).num_imported_functions as usize);
            vector_i32::__Cr_reserve_usize_4df19((*this).function_body_offsets_, num_defined_functions.wrapping_mul(2));
        }
        let mut i = (*(*this).module_).num_imported_functions;
        while (i as usize) < vector_WasmFunction::size(&raw const (*(*this).module_).functions) {
            {
                let func = vector_WasmFunction::op_index_const(&raw const (*(*this).module_).functions, i as usize);
                MultiLineStringBuilder::set_current_line_bytecode_offset((*this).out_, (*func).code.offset());
                op_shl_i8_ptr(op_shl_Indentation((*this).out_ as *mut StringBuilder, indentation), c"(func ".as_ptr());
                NamesProvider::PrintFunctionName(
                    (*this).names_,
                    (*this).out_ as *mut StringBuilder,
                    i,
                    NamesProvider::kDevTools,
                    kIndicesAsComments,
                );
                if (*func).exported {
                    Self::PrintExportName(this, kExternalFunction, i);
                }
                PrintSignatureOneLine(
                    (*this).out_ as *mut StringBuilder,
                    (*func).sig,
                    i,
                    (*this).names_,
                    true,
                    kIndicesAsComments,
                );
                MultiLineStringBuilder::NextLine((*this).out_, (*func).code.offset());
                let mut detected = WasmDetectedFeatures::new();
                let code = (*this).wire_bytes_.GetFunctionBytes(func);
                rt::local!(d, FunctionBodyDisassembler);
                FunctionBodyDisassembler::ctor(
                    d,
                    &raw mut (*this).zone_,
                    (*this).module_,
                    i,
                    &raw mut detected,
                    (*func).sig,
                    code.begin(),
                    code.end(),
                    (*func).code.offset(),
                    (*this).wire_bytes_,
                    (*this).names_,
                );
                let _d = rt::guard(d);
                let mut first_instruction_offset: u32 = 0;
                FunctionBodyDisassembler::DecodeAsWat(
                    d,
                    (*this).out_,
                    indentation,
                    FunctionBodyDisassembler::kSkipHeader,
                    &raw mut first_instruction_offset,
                );
                if !(*this).function_body_offsets_.is_null() {
                    vector_i32::__Cr_push_back_T_780bf((*this).function_body_offsets_, first_instruction_offset as i32);
                    vector_i32::__Cr_push_back_T_780bf(
                        (*this).function_body_offsets_,
                        Decoder::pc_offset(d as *const Decoder) as i32,
                    );
                }
                if MultiLineStringBuilder::ApproximateSizeMB((*this).out_) > max_mb {
                    op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"<truncated...>".as_ptr());
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
        // XII. Data
        let mut i: u32 = 0;
        while (i as usize) < vector_WasmDataSegment::size(&raw const (*(*this).module_).data_segments) {
            let data = vector_WasmDataSegment::op_index_const(&raw const (*(*this).module_).data_segments, i as usize);
            MultiLineStringBuilder::set_current_line_bytecode_offset(
                (*this).out_,
                OffsetsProvider::data_offset((*this).offsets_.op_arrow(), i),
            );
            op_shl_i8_ptr(op_shl_Indentation((*this).out_ as *mut StringBuilder, indentation), c"(data".as_ptr());
            if !kSkipDataSegmentNames {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" ".as_ptr());
                NamesProvider::PrintDataSegmentName(
                    (*this).names_,
                    (*this).out_ as *mut StringBuilder,
                    i,
                    kIndicesAsComments,
                );
            }
            if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*data).shared) {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" shared".as_ptr());
            }
            if (*data).active {
                let type_ = (if WasmMemory::is_memory64(vector_WasmMemory::op_index_const(
                    &raw const (*(*this).module_).memories,
                    (*data).memory_index as usize,
                )) {
                    kWasmI64
                } else {
                    kWasmI32
                })
                .to_ValueType();
                Self::PrintInitExpression(this, &raw const (*data).dest_addr, type_);
            }
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" \"".as_ptr());
            Self::PrintString(this, (*data).source);
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"\")".as_ptr());
            MultiLineStringBuilder::NextLine((*this).out_, 0);
            if MultiLineStringBuilder::ApproximateSizeMB((*this).out_) > max_mb {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"<truncated...>".as_ptr());
                return;
            }
            i = i.wrapping_add(1);
        }
        Indentation::decrease(&raw mut indentation);
        MultiLineStringBuilder::set_current_line_bytecode_offset((*this).out_, (*this).wire_bytes_.length() as u32);
        op_shl_i8_ptr(op_shl_Indentation((*this).out_ as *mut StringBuilder, indentation), c")".as_ptr()); // End of the module.
        MultiLineStringBuilder::NextLine((*this).out_, 0);
    }

    pub unsafe fn PrintImportName(this: *mut Self, import: *const WasmImport) {
        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" (import \"".as_ptr());
        Self::PrintString(this, (*import).module_name);
        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"\" \"".as_ptr());
        Self::PrintString(this, (*import).field_name);
        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"\")".as_ptr());
    }

    pub unsafe fn PrintExportName(this: *mut Self, kind: ImportExportKindCode, index: u32) {
        for ex in rt::each(
            vector_WasmExport::begin_const(&raw const (*(*this).module_).export_table).__i_,
            vector_WasmExport::end_const(&raw const (*(*this).module_).export_table).__i_,
        ) {
            if (*ex).kind != kind || (*ex).index != index {
                continue;
            }
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" (export \"".as_ptr());
            Self::PrintStringAsJSON(this, (*ex).name);
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"\")".as_ptr());
        }
    }

    pub unsafe fn PrintMutableType(this: *mut Self, mutability: bool, type_: ValueType) {
        if mutability {
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"(mut ".as_ptr());
        }
        NamesProvider::PrintValueType((*this).names_, (*this).out_ as *mut StringBuilder, type_);
        if mutability {
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
        }
    }

    pub unsafe fn PrintTable(this: *mut Self, table: *const WasmTable) {
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*table).shared) {
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" shared".as_ptr());
        }
        op_shl_i8_ptr(
            op_shl_u32(op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" ".as_ptr()), (*table).initial_size),
            c" ".as_ptr(),
        );
        if (*table).has_maximum_size {
            op_shl_i8_ptr(
                crate::src::wasm::wasm_disassembler_impl::op_shl(
                    (*this).out_ as *mut StringBuilder,
                    (*table).maximum_size,
                ),
                c" ".as_ptr(),
            );
        }
        NamesProvider::PrintValueType((*this).names_, (*this).out_ as *mut StringBuilder, (*table).type_);
    }

    pub unsafe fn PrintMemory(this: *mut Self, memory: *const WasmMemory) {
        op_shl_u32(op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" ".as_ptr()), (*memory).initial_pages);
        if (*memory).has_maximum_pages {
            crate::src::wasm::wasm_disassembler_impl::op_shl(
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" ".as_ptr()),
                (*memory).maximum_pages,
            );
        }
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*memory).is_shared) {
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" shared".as_ptr());
        }
    }

    pub unsafe fn PrintGlobal(this: *mut Self, global: *const WasmGlobal) {
        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" ".as_ptr());
        if *StrongAlias::<SharedFlagTag, bool>::to_bool_ref(&raw const (*global).shared) {
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c"shared ".as_ptr());
        }
        Self::PrintMutableType(this, (*global).mutability, (*global).type_);
    }

    pub unsafe fn PrintInitExpression(this: *mut Self, init: *const ConstantExpression, expected_type: ValueType) {
        match (*init).kind() {
            constant_expression_kind::kEmpty => {}
            constant_expression_kind::kI32Const => {
                op_shl_i8_ptr(
                    op_shl_i32(
                        op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" (i32.const ".as_ptr()),
                        (*init).i32_value(),
                    ),
                    c")".as_ptr(),
                );
            }
            constant_expression_kind::kRefNull => {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" (ref.null ".as_ptr());
                NamesProvider::PrintHeapType((*this).names_, (*this).out_ as *mut StringBuilder, (*init).type_());
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
            }
            constant_expression_kind::kRefFunc => {
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" (ref.func ".as_ptr());
                NamesProvider::PrintFunctionName(
                    (*this).names_,
                    (*this).out_ as *mut StringBuilder,
                    (*init).index(),
                    NamesProvider::kDevTools,
                    NamesProvider::kDontPrintIndex,
                );
                op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
            }
            constant_expression_kind::kWireBytesRef => {
                let ref_ = ConstantExpression::wire_bytes_ref(init);
                let start = (*this).start_.offset(ref_.offset() as isize);
                let end = (*this).start_.offset(ref_.end_offset() as isize);
                let mut sig = rt::room!(FixedSizeSignature_ValueType_1);
                internal_FixedSizeSignature_bf14f::<ValueType>::Returns_ValueType(&raw mut sig, expected_type);
                let mut detected = WasmDetectedFeatures::new();
                rt::local!(d, FunctionBodyDisassembler);
                FunctionBodyDisassembler::ctor(
                    d,
                    &raw mut (*this).zone_,
                    (*this).module_,
                    0,
                    &raw mut detected,
                    &raw mut sig as *const Signature<ValueType>,
                    start,
                    end,
                    ref_.offset(),
                    (*this).wire_bytes_,
                    (*this).names_,
                );
                let _d = rt::guard(d);
                FunctionBodyDisassembler::DecodeGlobalInitializer(d, (*this).out_ as *mut StringBuilder);
            }
            _ => {}
        }
    }

    pub unsafe fn PrintTagSignature(this: *mut Self, sig: *const Signature<ValueType>) {
        let mut i: u32 = 0;
        while (i as usize) < Signature::<ValueType>::parameter_count(sig) {
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" (param ".as_ptr());
            NamesProvider::PrintValueType(
                (*this).names_,
                (*this).out_ as *mut StringBuilder,
                Signature::<ValueType>::GetParam(sig, i as usize),
            );
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c")".as_ptr());
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn PrintString(this: *mut Self, ref_: WireBytesRef) {
        PrintStringRaw(
            (*this).out_ as *mut StringBuilder,
            (*this).start_.offset(ref_.offset() as isize),
            (*this).start_.offset(ref_.end_offset() as isize),
        );
    }

    /// This mimics legacy wasmparser behavior. It might be a questionable choice,
    /// but we'll follow suit for now.
    pub unsafe fn PrintStringAsJSON(this: *mut Self, ref_: WireBytesRef) {
        PrintStringAsJSON((*this).out_ as *mut StringBuilder, (*this).start_, ref_);
    }
}

pub unsafe fn PrintStringAsJSON(out: *mut StringBuilder, start: *const u8, ref_: WireBytesRef) {
    let mut ptr = start.offset(ref_.offset() as isize);
    while ptr < start.offset(ref_.end_offset() as isize) {
        let b = *ptr;
        if b <= 34 {
            match b {
                // clang-format off
                8 => {
                    op_shl_i8_ptr(out, c"\\b".as_ptr());
                }
                b'\t' => {
                    op_shl_i8_ptr(out, c"\\t".as_ptr());
                }
                b'\n' => {
                    op_shl_i8_ptr(out, c"\\n".as_ptr());
                }
                12 => {
                    op_shl_i8_ptr(out, c"\\f".as_ptr());
                }
                b'\r' => {
                    op_shl_i8_ptr(out, c"\\r".as_ptr());
                }
                b' ' => {
                    op_shl(out, b' ' as i8);
                }
                b'!' => {
                    op_shl(out, b'!' as i8);
                }
                b'"' => {
                    op_shl_i8_ptr(out, c"\\\"".as_ptr());
                }
                // clang-format on
                _ => {
                    op_shl(
                        op_shl(
                            op_shl_i8_ptr(out, c"\\u00".as_ptr()),
                            *(kHexChars.p() as *const i8).offset((b as i32 >> 4) as isize),
                        ),
                        *(kHexChars.p() as *const i8).offset((b & 0xF) as isize),
                    );
                }
            }
        } else if b != 127 && b != 92 {
            op_shl(out, b as i8);
        } else if b == 92 {
            op_shl_i8_ptr(out, c"\\\\".as_ptr());
        } else {
            op_shl_i8_ptr(out, c"\\x7F".as_ptr());
        }
        ptr = ptr.add(1);
    }
}

impl ModuleDisassembler {
    pub unsafe fn LineBreakOrSpace(this: *mut Self, break_lines: bool, mut indentation: Indentation, byte_offset: u32) {
        if break_lines {
            MultiLineStringBuilder::NextLine((*this).out_, byte_offset);
            op_shl_Indentation((*this).out_ as *mut StringBuilder, Indentation::Extra(&raw mut indentation, 2));
        } else {
            op_shl_i8_ptr((*this).out_ as *mut StringBuilder, c" ".as_ptr());
        }
    }
}
