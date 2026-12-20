// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-disassembler.cc

use crate::lib::bit_reference::__bit_reference;
use crate::lib::iomanip::{print___iom_t5, setprecision_2};
use crate::lib::math::{isinf, isinf_f64, isnan, isnan_f64};
use crate::lib::memory::{allocator, default_delete, make_unique_2, shared_ptr, unique_ptr};
use crate::lib::ostream::ostream;
use crate::lib::set::SetU32Allocator;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::bit_cast;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::base::vector::{ConstVector, Vector, vector_of_with_size};
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
use crate::src::codegen::machine_type::{MachineType, element_size_log2_of};
use crate::src::codegen::signature::{FixedSizeSignature, FixedSizeSignature0, FunctionSig};
use crate::src::copies::lib::vector::VectorBool;
use crate::src::debug::debug_interface::DisassemblyCollector;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::numbers::conversions::double_to_string_view;
use crate::src::wasm::wasm_disassembler_impl;
use crate::src::wasm::constant_expression::{ConstantExpression, ConstantExpressionKind};
use crate::src::wasm::decoder::{Decoder, FullValidationTag, ITracer, NO_TRACE};
use crate::src::wasm::function_body_decoder_impl::{
    BlockTypeImmediate, BranchDepthImmediate, BranchTableImmediate, CallIndirectImmediate, DecodingMode,
    EffectHandlerTableImmediate, FieldImmediate, HeapTypeImmediate, ImmF32Immediate, ImmF64Immediate, ImmI32Immediate,
    ImmI64Immediate, IndexImmediate, MemoryAccessImmediate, MemoryCopyImmediate, MemoryIndexImmediate,
    MemoryInitImmediate, MemoryOrderImmediate, SelectTypeImmediate, Simd128Immediate, SimdLaneImmediate,
    StringConstImmediate, TableCopyImmediate, TableIndexImmediate, TableInitImmediate, TagIndexImmediate,
    TypeIndexImmediate, WasmDecoder,
};
use crate::src::wasm::module_decoder::decode_wasm_module_for_disassembler;
use crate::src::wasm::module_decoder_impl::ModuleDecoderImpl;
use crate::src::wasm::names_provider::{FunctionNamesBehavior, IndexAsComment, NamesProvider};
use crate::src::wasm::string_builder::{StringBuilder, shl, shl_i32, shl_i8, shl_string, shl_string_view, shl_u32};
use crate::src::wasm::string_builder_multiline::{LabelInfo, MultiLineStringBuilder, MultiLineStringBuilderLine};
use crate::src::wasm::struct_types::{StructType, StructTypeBase};
use crate::src::wasm::value_type::{ModuleTypeIndex, NO_SUPER_TYPE, TypeIndex, ValueType, WASM_I32, WASM_I64};
use crate::src::wasm::wasm_constants::{
    CATCH, CATCH_ALL, CATCH_ALL_REF, CATCH_REF, CatchKind, EXTERNAL_EXACT_FUNCTION, EXTERNAL_FUNCTION, EXTERNAL_GLOBAL,
    EXTERNAL_MEMORY, EXTERNAL_TABLE, EXTERNAL_TAG, ImportExportKindCode, ON_SUSPEND,
};
use crate::src::wasm::wasm_disassembler_impl::{
    FunctionBodyDisassembler, FunctionHeader, INDICES_AS_COMMENTS, Indentation, ModuleDisassembler, OffsetsProvider,
    OffsetsProviderRecGroup, SKIP_DATA_SEGMENT_NAMES, SKIP_FUNCTION_TYPES_IN_TYPE_SECTION, allocate_offsets_provider,
    shl_module_type_index, shl_usize,
};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{
    ModuleWireBytes, TypeDefinition, WasmDataSegment, WasmElemSegment, WasmElemSegmentStatus, WasmExport, WasmFunction,
    WasmGlobal, WasmImport, WasmMemory, WasmModule, WasmStringRefLiteral, WasmTable, WasmTag, WireBytesRef,
};
use crate::src::wasm::wasm_opcodes::{
    ATOMIC_PREFIX, EXPR_ATOMIC_NOTIFY, EXPR_BLOCK, EXPR_CATCH, EXPR_CATCH_ALL, EXPR_DELEGATE, EXPR_ELSE, EXPR_END,
    EXPR_F32_LOAD_MEM, EXPR_F32_LOAD_MEM_F16, EXPR_F32_STORE_MEM, EXPR_F32_STORE_MEM_F16, EXPR_F64_LOAD_MEM,
    EXPR_F64_STORE_MEM, EXPR_I32_ATOMIC_ADD, EXPR_I32_ATOMIC_ADD16_U, EXPR_I32_ATOMIC_ADD8_U, EXPR_I32_ATOMIC_AND,
    EXPR_I32_ATOMIC_AND16_U, EXPR_I32_ATOMIC_AND8_U, EXPR_I32_ATOMIC_COMPARE_EXCHANGE,
    EXPR_I32_ATOMIC_COMPARE_EXCHANGE16_U, EXPR_I32_ATOMIC_COMPARE_EXCHANGE8_U, EXPR_I32_ATOMIC_EXCHANGE,
    EXPR_I32_ATOMIC_EXCHANGE16_U, EXPR_I32_ATOMIC_EXCHANGE8_U, EXPR_I32_ATOMIC_LOAD, EXPR_I32_ATOMIC_LOAD16_U,
    EXPR_I32_ATOMIC_LOAD8_U, EXPR_I32_ATOMIC_OR, EXPR_I32_ATOMIC_OR16_U, EXPR_I32_ATOMIC_OR8_U, EXPR_I32_ATOMIC_STORE,
    EXPR_I32_ATOMIC_STORE16_U, EXPR_I32_ATOMIC_STORE8_U, EXPR_I32_ATOMIC_SUB, EXPR_I32_ATOMIC_SUB16_U,
    EXPR_I32_ATOMIC_SUB8_U, EXPR_I32_ATOMIC_WAIT, EXPR_I32_ATOMIC_XOR, EXPR_I32_ATOMIC_XOR16_U, EXPR_I32_ATOMIC_XOR8_U,
    EXPR_I32_LOAD_MEM, EXPR_I32_LOAD_MEM16_S, EXPR_I32_LOAD_MEM16_U, EXPR_I32_LOAD_MEM8_S, EXPR_I32_LOAD_MEM8_U,
    EXPR_I32_STORE_MEM, EXPR_I32_STORE_MEM16, EXPR_I32_STORE_MEM8, EXPR_I64_ATOMIC_ADD, EXPR_I64_ATOMIC_ADD16_U,
    EXPR_I64_ATOMIC_ADD32_U, EXPR_I64_ATOMIC_ADD8_U, EXPR_I64_ATOMIC_AND, EXPR_I64_ATOMIC_AND16_U,
    EXPR_I64_ATOMIC_AND32_U, EXPR_I64_ATOMIC_AND8_U, EXPR_I64_ATOMIC_COMPARE_EXCHANGE,
    EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U, EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U, EXPR_I64_ATOMIC_COMPARE_EXCHANGE8_U,
    EXPR_I64_ATOMIC_EXCHANGE, EXPR_I64_ATOMIC_EXCHANGE16_U, EXPR_I64_ATOMIC_EXCHANGE32_U, EXPR_I64_ATOMIC_EXCHANGE8_U,
    EXPR_I64_ATOMIC_LOAD, EXPR_I64_ATOMIC_LOAD16_U, EXPR_I64_ATOMIC_LOAD32_U, EXPR_I64_ATOMIC_LOAD8_U,
    EXPR_I64_ATOMIC_OR, EXPR_I64_ATOMIC_OR16_U, EXPR_I64_ATOMIC_OR32_U, EXPR_I64_ATOMIC_OR8_U, EXPR_I64_ATOMIC_STORE,
    EXPR_I64_ATOMIC_STORE16_U, EXPR_I64_ATOMIC_STORE32_U, EXPR_I64_ATOMIC_STORE8_U, EXPR_I64_ATOMIC_SUB,
    EXPR_I64_ATOMIC_SUB16_U, EXPR_I64_ATOMIC_SUB32_U, EXPR_I64_ATOMIC_SUB8_U, EXPR_I64_ATOMIC_WAIT,
    EXPR_I64_ATOMIC_XOR, EXPR_I64_ATOMIC_XOR16_U, EXPR_I64_ATOMIC_XOR32_U, EXPR_I64_ATOMIC_XOR8_U, EXPR_I64_LOAD_MEM,
    EXPR_I64_LOAD_MEM16_S, EXPR_I64_LOAD_MEM16_U, EXPR_I64_LOAD_MEM32_S, EXPR_I64_LOAD_MEM32_U, EXPR_I64_LOAD_MEM8_S,
    EXPR_I64_LOAD_MEM8_U, EXPR_I64_STORE_MEM, EXPR_I64_STORE_MEM16, EXPR_I64_STORE_MEM32, EXPR_I64_STORE_MEM8,
    EXPR_I8X16_SHUFFLE, EXPR_IF, EXPR_LOOP, EXPR_S128_LOAD16X4_S, EXPR_S128_LOAD16X4_U, EXPR_S128_LOAD16_LANE,
    EXPR_S128_LOAD16_SPLAT, EXPR_S128_LOAD32X2_S, EXPR_S128_LOAD32X2_U, EXPR_S128_LOAD32_LANE, EXPR_S128_LOAD32_SPLAT,
    EXPR_S128_LOAD32_ZERO, EXPR_S128_LOAD64_LANE, EXPR_S128_LOAD64_SPLAT, EXPR_S128_LOAD64_ZERO, EXPR_S128_LOAD8X8_S,
    EXPR_S128_LOAD8X8_U, EXPR_S128_LOAD8_LANE, EXPR_S128_LOAD8_SPLAT, EXPR_S128_LOAD_MEM, EXPR_S128_STORE16_LANE,
    EXPR_S128_STORE32_LANE, EXPR_S128_STORE64_LANE, EXPR_S128_STORE8_LANE, EXPR_S128_STORE_MEM, EXPR_TRY,
    EXPR_TRY_TABLE, WasmOpcode, WasmOpcodes,
};
use crate::src::wasm::wasm_result::{Result, WasmError};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;

//
// Public interface.

pub unsafe fn disassemble_wasm_module(
    module: *const WasmModule,
    wire_bytes: ModuleWireBytes,
    names: *mut NamesProvider,
    collector: *mut DisassemblyCollector,
    function_body_offsets: *mut vector<i32, allocator<i32>>,
) {
    rt::object!(out = MultiLineStringBuilder::construct());
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(
        md = ModuleDisassembler::construct(
            out,
            module,
            names,
            wire_bytes,
            allocator,
            /* no offsets yet */ unique_ptr::<OffsetsProvider, default_delete<OffsetsProvider>>::new(),
            function_body_offsets
        )
    );
    ModuleDisassembler::print_module(md, Indentation::new(0, 2), V8_FLAGS.wasm_disassembly_max_mb.to_usize());
    MultiLineStringBuilder::to_disassembly_collector(out, collector);
}

pub unsafe fn disassemble(
    wire_bytes: ConstVector<u8>,
    collector: *mut DisassemblyCollector,
    function_body_offsets: *mut vector<i32, allocator<i32>>,
) {
    rt::scoped!(unique_ptr<OffsetsProvider, default_delete<OffsetsProvider>>, offsets = allocate_offsets_provider());
    rt::object!(
        Result<shared_ptr<WasmModule>>,
        result = decode_wasm_module_for_disassembler(wire_bytes, offsets.get() as *mut ITracer)
    );
    rt::object!(out = MultiLineStringBuilder::construct());
    rt::object!(allocator = AccountingAllocator::construct());
    if Result::<shared_ptr<WasmModule>>::failed(result) {
        rt::scoped!(WasmError, error = WasmError::new_copy(Result::<shared_ptr<WasmModule>>::error(result)));
        shl_u32(
            shl(
                shl_string(
                    shl(out as *mut StringBuilder, c"Decoding error: ".as_ptr()),
                    WasmError::message(&raw const error),
                ),
                c" at offset ".as_ptr(),
            ),
            WasmError::offset(&raw const error),
        );
        MultiLineStringBuilder::to_disassembly_collector(out, collector);
        return;
    }
    let module = (*Result::<shared_ptr<WasmModule>>::value(result)).get() as *const WasmModule;
    rt::object!(names = NamesProvider::construct(module, wire_bytes));
    let module_bytes = ModuleWireBytes::new(wire_bytes);
    rt::object!(
        md = ModuleDisassembler::construct(
            out,
            module,
            names,
            module_bytes,
            allocator,
            unique_ptr::<OffsetsProvider, default_delete<OffsetsProvider>>::new_move(&raw mut offsets),
            function_body_offsets
        )
    );
    ModuleDisassembler::print_module(md, Indentation::new(0, 2), V8_FLAGS.wasm_disassembly_max_mb.to_usize());
    MultiLineStringBuilder::to_disassembly_collector(out, collector);
}

impl MultiLineStringBuilder {
    /// Note: implemented in wasm-disassembler.cc (which is also the only user).
    pub unsafe fn to_disassembly_collector(this: *mut Self, collector: *mut DisassemblyCollector) {
        if StringBuilder::length(this as *const StringBuilder) != 0 {
            Self::next_line(this, 0); // Finalize last line.
        }
        DisassemblyCollector::reserve_line_count(
            collector,
            vector::<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>::size(&raw const (*this).lines),
        );
        for l in rt::each(
            vector::<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>::begin_mut(
                &raw mut (*this).lines,
            )
            .__i,
            vector::<MultiLineStringBuilderLine, allocator<MultiLineStringBuilderLine>>::end_mut(
                &raw mut (*this).lines,
            )
            .__i,
        ) {
            // Don't include trailing '\n'.
            DisassemblyCollector::add_line(collector, (*l).data, (*l).len.wrapping_sub(1), (*l).bytecode_offset);
        }
    }
}

pub unsafe fn disassemble_function_impl(
    module: *const WasmModule,
    func_index: i32,
    function_body: ConstVector<u8>,
    module_bytes: ModuleWireBytes,
    names: *mut NamesProvider,
    os: *mut ostream,
    offsets: *mut vector<u32, allocator<u32>>,
) {
    rt::object!(sb = MultiLineStringBuilder::construct());
    let func =
        vector::<WasmFunction, allocator<WasmFunction>>::index(&raw const (*module).functions, func_index as usize);
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(zone = Zone::construct(allocator, c"Wasm disassembler".as_ptr()));
    let mut detected = WasmDetectedFeatures::new();
    rt::object!(
        d = FunctionBodyDisassembler::construct(
            zone,
            module,
            func_index as u32,
            &raw mut detected,
            (*func).sig,
            function_body.begin(),
            function_body.end(),
            (*func).code.offset(),
            module_bytes,
            names
        )
    );
    FunctionBodyDisassembler::decode_as_wat(
        d,
        sb,
        Indentation::new(0, 2),
        FunctionHeader::PrintHeader,
        std::ptr::null_mut::<u32>(),
    );
    let print_offsets = false;
    MultiLineStringBuilder::write_to(sb, os, print_offsets, offsets);
}

/// Prefer this version if you have the required inputs.
pub unsafe fn disassemble_function(
    module: *const WasmModule,
    func_index: i32,
    wire_bytes: ConstVector<u8>,
    names: *mut NamesProvider,
    os: *mut ostream,
) {
    let module_bytes = ModuleWireBytes::new(wire_bytes);
    let code = module_bytes.get_function_bytes(vector::<WasmFunction, allocator<WasmFunction>>::index(
        &raw const (*module).functions,
        func_index as usize,
    ));
    let collect_offsets: *mut vector<u32, allocator<u32>> = std::ptr::null_mut::<vector<u32, allocator<u32>>>();
    disassemble_function_impl(module, func_index, code, module_bytes, names, os, collect_offsets);
}

/// Use this version when you don't have ModuleWireBytes or a NamesProvider,
/// i.e. during streaming compilation.
pub unsafe fn disassemble_function_u8(
    module: *const WasmModule,
    func_index: i32,
    function_body: ConstVector<u8>,
    maybe_wire_bytes: ConstVector<u8>,
    function_body_offset: u32,
    os: *mut ostream,
    offsets: *mut vector<u32, allocator<u32>>,
) {
    rt::object!(fake_names = NamesProvider::construct(module, maybe_wire_bytes));
    disassemble_function_impl(
        module,
        func_index,
        function_body,
        ModuleWireBytes::with_start(std::ptr::null::<u8>(), std::ptr::null::<u8>()),
        fake_names,
        os,
        offsets,
    );
}

//
// Helpers.

pub static HEX_CHARS: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"0123456789abcdef"));

pub static UPPER_HEX_CHARS: rt::Const<[i8; 17]> = rt::Const::new(rt::chars(b"0123456789ABCDEF"));

/// Returns the log2 of the alignment, e.g. "4" means 1<<4 == 16 bytes.
/// This is the same format as used in .wasm binary modules.
pub unsafe fn get_default_alignment(opcode: WasmOpcode) -> u32 {
    match opcode {
        EXPR_S128_LOAD_MEM | EXPR_S128_STORE_MEM => 4,
        EXPR_I64_LOAD_MEM
        | EXPR_F64_LOAD_MEM
        | EXPR_I64_STORE_MEM
        | EXPR_F64_STORE_MEM
        | EXPR_S128_LOAD8X8_S
        | EXPR_S128_LOAD8X8_U
        | EXPR_S128_LOAD16X4_S
        | EXPR_S128_LOAD16X4_U
        | EXPR_S128_LOAD32X2_S
        | EXPR_S128_LOAD32X2_U
        | EXPR_S128_LOAD64_SPLAT
        | EXPR_S128_LOAD64_ZERO
        | EXPR_S128_LOAD64_LANE
        | EXPR_S128_STORE64_LANE => 3,
        EXPR_I32_LOAD_MEM
        | EXPR_F32_LOAD_MEM
        | EXPR_I64_LOAD_MEM32_S
        | EXPR_I64_LOAD_MEM32_U
        | EXPR_I32_STORE_MEM
        | EXPR_F32_STORE_MEM
        | EXPR_I64_STORE_MEM32
        | EXPR_S128_LOAD32_SPLAT
        | EXPR_S128_LOAD32_ZERO
        | EXPR_S128_LOAD32_LANE
        | EXPR_S128_STORE32_LANE => 2,
        EXPR_I32_LOAD_MEM16_S
        | EXPR_I32_LOAD_MEM16_U
        | EXPR_I64_LOAD_MEM16_S
        | EXPR_I64_LOAD_MEM16_U
        | EXPR_F32_LOAD_MEM_F16
        | EXPR_I32_STORE_MEM16
        | EXPR_I64_STORE_MEM16
        | EXPR_F32_STORE_MEM_F16
        | EXPR_S128_LOAD16_SPLAT
        | EXPR_S128_LOAD16_LANE
        | EXPR_S128_STORE16_LANE => 1,
        EXPR_I32_LOAD_MEM8_S
        | EXPR_I32_LOAD_MEM8_U
        | EXPR_I64_LOAD_MEM8_S
        | EXPR_I64_LOAD_MEM8_U
        | EXPR_I32_STORE_MEM8
        | EXPR_I64_STORE_MEM8
        | EXPR_S128_LOAD8_SPLAT
        | EXPR_S128_LOAD8_LANE
        | EXPR_S128_STORE8_LANE => 0,
        EXPR_ATOMIC_NOTIFY => element_size_log2_of(MachineType::Uint32().representation()) as u32,
        EXPR_I32_ATOMIC_WAIT => element_size_log2_of(MachineType::Uint32().representation()) as u32,
        EXPR_I64_ATOMIC_WAIT => element_size_log2_of(MachineType::Uint64().representation()) as u32,
        EXPR_I32_ATOMIC_LOAD => element_size_log2_of(MachineType::Uint32().representation()) as u32,
        EXPR_I64_ATOMIC_LOAD => element_size_log2_of(MachineType::Uint64().representation()) as u32,
        EXPR_I32_ATOMIC_LOAD8_U => element_size_log2_of(MachineType::Uint8().representation()) as u32,
        EXPR_I32_ATOMIC_LOAD16_U => element_size_log2_of(MachineType::Uint16().representation()) as u32,
        EXPR_I64_ATOMIC_LOAD8_U => element_size_log2_of(MachineType::Uint8().representation()) as u32,
        EXPR_I64_ATOMIC_LOAD16_U => element_size_log2_of(MachineType::Uint16().representation()) as u32,
        EXPR_I64_ATOMIC_LOAD32_U => element_size_log2_of(MachineType::Uint32().representation()) as u32,
        EXPR_I32_ATOMIC_ADD => element_size_log2_of(MachineType::Uint32().representation()) as u32,
        EXPR_I32_ATOMIC_ADD8_U => element_size_log2_of(MachineType::Uint8().representation()) as u32,
        EXPR_I32_ATOMIC_ADD16_U => element_size_log2_of(MachineType::Uint16().representation()) as u32,
        EXPR_I64_ATOMIC_ADD => element_size_log2_of(MachineType::Uint64().representation()) as u32,
        EXPR_I64_ATOMIC_ADD8_U => element_size_log2_of(MachineType::Uint8().representation()) as u32,
        EXPR_I64_ATOMIC_ADD16_U => element_size_log2_of(MachineType::Uint16().representation()) as u32,
        EXPR_I64_ATOMIC_ADD32_U => element_size_log2_of(MachineType::Uint32().representation()) as u32,
        EXPR_I32_ATOMIC_SUB => element_size_log2_of(MachineType::Uint32().representation()) as u32,
        EXPR_I64_ATOMIC_SUB => element_size_log2_of(MachineType::Uint64().representation()) as u32,
        EXPR_I32_ATOMIC_SUB8_U => element_size_log2_of(MachineType::Uint8().representation()) as u32,
        EXPR_I32_ATOMIC_SUB16_U => element_size_log2_of(MachineType::Uint16().representation()) as u32,
        EXPR_I64_ATOMIC_SUB8_U => element_size_log2_of(MachineType::Uint8().representation()) as u32,
        EXPR_I64_ATOMIC_SUB16_U => element_size_log2_of(MachineType::Uint16().representation()) as u32,
        EXPR_I64_ATOMIC_SUB32_U => element_size_log2_of(MachineType::Uint32().representation()) as u32,
        EXPR_I32_ATOMIC_AND => element_size_log2_of(MachineType::Uint32().representation()) as u32,
        EXPR_I64_ATOMIC_AND => element_size_log2_of(MachineType::Uint64().representation()) as u32,
        EXPR_I32_ATOMIC_AND8_U => element_size_log2_of(MachineType::Uint8().representation()) as u32,
        EXPR_I32_ATOMIC_AND16_U => element_size_log2_of(MachineType::Uint16().representation()) as u32,
        EXPR_I64_ATOMIC_AND8_U => element_size_log2_of(MachineType::Uint8().representation()) as u32,
        EXPR_I64_ATOMIC_AND16_U => element_size_log2_of(MachineType::Uint16().representation()) as u32,
        EXPR_I64_ATOMIC_AND32_U => element_size_log2_of(MachineType::Uint32().representation()) as u32,
        EXPR_I32_ATOMIC_OR => element_size_log2_of(MachineType::Uint32().representation()) as u32,
        EXPR_I64_ATOMIC_OR => element_size_log2_of(MachineType::Uint64().representation()) as u32,
        EXPR_I32_ATOMIC_OR8_U => element_size_log2_of(MachineType::Uint8().representation()) as u32,
        EXPR_I32_ATOMIC_OR16_U => element_size_log2_of(MachineType::Uint16().representation()) as u32,
        EXPR_I64_ATOMIC_OR8_U => element_size_log2_of(MachineType::Uint8().representation()) as u32,
        EXPR_I64_ATOMIC_OR16_U => element_size_log2_of(MachineType::Uint16().representation()) as u32,
        EXPR_I64_ATOMIC_OR32_U => element_size_log2_of(MachineType::Uint32().representation()) as u32,
        EXPR_I32_ATOMIC_XOR => element_size_log2_of(MachineType::Uint32().representation()) as u32,
        EXPR_I64_ATOMIC_XOR => element_size_log2_of(MachineType::Uint64().representation()) as u32,
        EXPR_I32_ATOMIC_XOR8_U => element_size_log2_of(MachineType::Uint8().representation()) as u32,
        EXPR_I32_ATOMIC_XOR16_U => element_size_log2_of(MachineType::Uint16().representation()) as u32,
        EXPR_I64_ATOMIC_XOR8_U => element_size_log2_of(MachineType::Uint8().representation()) as u32,
        EXPR_I64_ATOMIC_XOR16_U => element_size_log2_of(MachineType::Uint16().representation()) as u32,
        EXPR_I64_ATOMIC_XOR32_U => element_size_log2_of(MachineType::Uint32().representation()) as u32,
        EXPR_I32_ATOMIC_EXCHANGE => element_size_log2_of(MachineType::Uint32().representation()) as u32,
        EXPR_I64_ATOMIC_EXCHANGE => element_size_log2_of(MachineType::Uint64().representation()) as u32,
        EXPR_I32_ATOMIC_EXCHANGE8_U => element_size_log2_of(MachineType::Uint8().representation()) as u32,
        EXPR_I32_ATOMIC_EXCHANGE16_U => element_size_log2_of(MachineType::Uint16().representation()) as u32,
        EXPR_I64_ATOMIC_EXCHANGE8_U => element_size_log2_of(MachineType::Uint8().representation()) as u32,
        EXPR_I64_ATOMIC_EXCHANGE16_U => element_size_log2_of(MachineType::Uint16().representation()) as u32,
        EXPR_I64_ATOMIC_EXCHANGE32_U => element_size_log2_of(MachineType::Uint32().representation()) as u32,
        EXPR_I32_ATOMIC_COMPARE_EXCHANGE => element_size_log2_of(MachineType::Uint32().representation()) as u32,
        EXPR_I64_ATOMIC_COMPARE_EXCHANGE => element_size_log2_of(MachineType::Uint64().representation()) as u32,
        EXPR_I32_ATOMIC_COMPARE_EXCHANGE8_U => element_size_log2_of(MachineType::Uint8().representation()) as u32,
        EXPR_I32_ATOMIC_COMPARE_EXCHANGE16_U => element_size_log2_of(MachineType::Uint16().representation()) as u32,
        EXPR_I64_ATOMIC_COMPARE_EXCHANGE8_U => element_size_log2_of(MachineType::Uint8().representation()) as u32,
        EXPR_I64_ATOMIC_COMPARE_EXCHANGE16_U => element_size_log2_of(MachineType::Uint16().representation()) as u32,
        EXPR_I64_ATOMIC_COMPARE_EXCHANGE32_U => element_size_log2_of(MachineType::Uint32().representation()) as u32,
        EXPR_I32_ATOMIC_STORE => element_size_log2_of(MachineType::Uint32().representation()) as u32,
        EXPR_I64_ATOMIC_STORE => element_size_log2_of(MachineType::Uint64().representation()) as u32,
        EXPR_I32_ATOMIC_STORE8_U => element_size_log2_of(MachineType::Uint8().representation()) as u32,
        EXPR_I32_ATOMIC_STORE16_U => element_size_log2_of(MachineType::Uint16().representation()) as u32,
        EXPR_I64_ATOMIC_STORE8_U => element_size_log2_of(MachineType::Uint8().representation()) as u32,
        EXPR_I64_ATOMIC_STORE16_U => element_size_log2_of(MachineType::Uint16().representation()) as u32,
        EXPR_I64_ATOMIC_STORE32_U => element_size_log2_of(MachineType::Uint32().representation()) as u32,
        _ => unreachable!(),
    }
}

pub unsafe fn print_signature_one_line(
    out: *mut StringBuilder,
    sig: *const FunctionSig,
    func_index: u32,
    names: *mut NamesProvider,
    param_names: bool,
    indices_as_comments: IndexAsComment,
) {
    if param_names {
        let mut i: u32 = 0;
        while (i as usize) < FunctionSig::parameter_count(sig) {
            shl(out, c" (param ".as_ptr());
            NamesProvider::print_local_name(names, out, func_index, i, indices_as_comments);
            shl_i8(out, b' ' as i8);
            NamesProvider::print_value_type(names, out, FunctionSig::get_param(sig, i as usize));
            shl(out, c")".as_ptr());
            i = i.wrapping_add(1);
        }
    } else if FunctionSig::parameter_count(sig) > 0 {
        shl(out, c" (param".as_ptr());
        let mut i: u32 = 0;
        while (i as usize) < FunctionSig::parameter_count(sig) {
            shl(out, c" ".as_ptr());
            NamesProvider::print_value_type(names, out, FunctionSig::get_param(sig, i as usize));
            i = i.wrapping_add(1);
        }
        shl(out, c")".as_ptr());
    }
    let mut i: usize = 0;
    while i < FunctionSig::return_count(sig) {
        shl(out, c" (result ".as_ptr());
        NamesProvider::print_value_type(names, out, FunctionSig::get_return(sig, i));
        shl(out, c")".as_ptr());
        i += 1;
    }
}

pub unsafe fn print_string_raw(out: *mut StringBuilder, start: *const u8, end: *const u8) {
    let mut ptr = start;
    while ptr < end {
        let b = *ptr;
        if b < 32 || b >= 127 || b == b'"' || b == 92 {
            shl_i8(
                shl_i8(shl_i8(out, 92), *(HEX_CHARS.p() as *const i8).offset((b as i32 >> 4) as isize)),
                *(HEX_CHARS.p() as *const i8).offset((b & 0xF) as isize),
            );
        } else {
            shl_i8(out, b as i8);
        }
        ptr = ptr.add(1);
    }
}

impl FunctionBodyDisassembler {
    //
    // FunctionBodyDisassembler.

    pub unsafe fn decode_as_wat(
        this: *mut Self,
        out: *mut MultiLineStringBuilder,
        mut indentation: Indentation,
        include_header: FunctionHeader,
        first_instruction_offset: *mut u32,
    ) {
        (*this).out = out;
        let base_indentation = Indentation::current(&raw mut indentation);
        // Print header.
        if matches!(include_header, FunctionHeader::PrintHeader) {
            shl(wasm_disassembler_impl::shl(out as *mut StringBuilder, indentation), c"(func ".as_ptr());
            NamesProvider::print_function_name(
                (*this).names,
                out as *mut StringBuilder,
                (*this).func_index,
                FunctionNamesBehavior::DevTools,
                IndexAsComment::DontPrintIndex,
            );
            print_signature_one_line(
                out as *mut StringBuilder,
                (*this).base.sig,
                (*this).func_index,
                (*this).names,
                true,
                INDICES_AS_COMMENTS,
            );
            MultiLineStringBuilder::next_line(out, Decoder::pc_offset(this as *const Decoder));
        } else {
            MultiLineStringBuilder::set_current_line_bytecode_offset(out, Decoder::pc_offset(this as *const Decoder));
        }
        Indentation::increase(&raw mut indentation);
        // Decode and print locals.
        let locals_length = WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::decode_locals(
            this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
            (*this).base.base.pc,
        );
        if Decoder::failed(this as *const Decoder) {
            // TODO(jkummerow): Improve error handling.
            shl_i8(
                shl_string(
                    shl(out as *mut StringBuilder, c"Failed to decode locals: ".as_ptr()),
                    WasmError::message(Decoder::error(this as *const Decoder)),
                ),
                b'\n' as i8,
            );
            return;
        }
        let mut i = FunctionSig::parameter_count((*this).base.sig) as u32;
        while i < (*this).base.num_locals {
            shl(wasm_disassembler_impl::shl(out as *mut StringBuilder, indentation), c"(local ".as_ptr());
            NamesProvider::print_local_name(
                (*this).names,
                out as *mut StringBuilder,
                (*this).func_index,
                i,
                IndexAsComment::DontPrintIndex,
            );
            shl(out as *mut StringBuilder, c" ".as_ptr());
            NamesProvider::print_value_type(
                (*this).names,
                out as *mut StringBuilder,
                WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::local_type(
                    this as *const WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
                    i,
                ),
            );
            shl(out as *mut StringBuilder, c")".as_ptr());
            MultiLineStringBuilder::next_line(out, Decoder::pc_offset(this as *const Decoder));
            i += 1;
        }
        Decoder::consume_bytes(this as *mut Decoder, locals_length, c"skip".as_ptr());
        MultiLineStringBuilder::set_current_line_bytecode_offset(out, Decoder::pc_offset(this as *const Decoder));
        if !first_instruction_offset.is_null() {
            *first_instruction_offset = Decoder::pc_offset(this as *const Decoder);
        }
        // Main loop.
        while (*this).base.base.pc < (*this).base.base.end && Decoder::ok(this as *const Decoder) {
            let opcode = Self::get_opcode(this);
            (*this).current_opcode = opcode; // Some immediates need to know this.
            // Deal with indentation.
            if opcode == EXPR_END
                || opcode == EXPR_ELSE
                || opcode == EXPR_CATCH
                || opcode == EXPR_CATCH_ALL
                || opcode == EXPR_DELEGATE
            {
                if Indentation::current(&raw mut indentation) >= base_indentation {
                    Indentation::decrease(&raw mut indentation);
                }
            }
            wasm_disassembler_impl::shl(out as *mut StringBuilder, indentation);
            if opcode == EXPR_ELSE
                || opcode == EXPR_CATCH
                || opcode == EXPR_CATCH_ALL
                || opcode == EXPR_BLOCK
                || opcode == EXPR_IF
                || opcode == EXPR_LOOP
                || opcode == EXPR_TRY
                || opcode == EXPR_TRY_TABLE
            {
                Indentation::increase(&raw mut indentation);
            }
            // Print the opcode and its immediates.
            if opcode == EXPR_END {
                if Indentation::current(&raw mut indentation) < base_indentation {
                    shl(out as *mut StringBuilder, c";; Unexpected end byte".as_ptr());
                } else if Indentation::current(&raw mut indentation) == base_indentation {
                    shl(out as *mut StringBuilder, c")".as_ptr()); // End of the function.
                } else {
                    shl(out as *mut StringBuilder, c"end".as_ptr());
                    let label = vector::<LabelInfo, allocator<LabelInfo>>::back_mut(&raw mut (*this).label_stack)
                        as *const LabelInfo;
                    if !(*label).start.is_null() {
                        shl(out as *mut StringBuilder, c" ".as_ptr());
                        StringBuilder::write_2(out as *mut StringBuilder, (*label).start, (*label).length);
                    }
                    vector::<LabelInfo, allocator<LabelInfo>>::pop_back(&raw mut (*this).label_stack);
                }
            } else {
                shl(out as *mut StringBuilder, WasmOpcodes::opcode_name(opcode));
            }
            if opcode == EXPR_BLOCK
                || opcode == EXPR_IF
                || opcode == EXPR_LOOP
                || opcode == EXPR_TRY
                || opcode == EXPR_TRY_TABLE
            {
                // Create the LabelInfo now to get the correct offset, but only push it
                // after printing the immediates because the immediates don't see the new
                // label yet.
                let label = LabelInfo::new(
                    MultiLineStringBuilder::line_number(out),
                    StringBuilder::length(out as *const StringBuilder),
                    {
                        let v = (*this).label_occurrence_index;
                        (*this).label_occurrence_index = v.wrapping_add(1);
                        v
                    },
                );
                let v = Self::print_immediates_and_get_length(this, out as *mut StringBuilder);
                (*this).base.base.pc = (*this).base.base.pc.offset(v as isize);
                vector::<LabelInfo, allocator<LabelInfo>>::push_back_copy_6(
                    &raw mut (*this).label_stack,
                    &raw const label,
                );
            } else {
                let v = Self::print_immediates_and_get_length(this, out as *mut StringBuilder);
                (*this).base.base.pc = (*this).base.base.pc.offset(v as isize);
            }
            MultiLineStringBuilder::next_line(out, Decoder::pc_offset(this as *const Decoder));
        }
        if (*this).base.base.pc != (*this).base.base.end {
            // TODO(jkummerow): Improve error handling.
            shl(out as *mut StringBuilder, c"Beyond end of code".as_ptr());
        }
    }

    pub unsafe fn decode_global_initializer(this: *mut Self, out: *mut StringBuilder) {
        while (*this).base.base.pc < (*this).base.base.end {
            let opcode = Self::get_opcode(this);
            (*this).current_opcode = opcode; // Some immediates need to know this.
            // Don't print the final "end".
            if opcode == EXPR_END && (*this).base.base.pc.add(1) == (*this).base.base.end {
                break;
            }
            shl(shl(out, c" (".as_ptr()), WasmOpcodes::opcode_name(opcode));
            let length = Self::print_immediates_and_get_length(this, out);
            shl(out, c")".as_ptr());
            (*this).base.base.pc = (*this).base.base.pc.offset(length as isize);
        }
    }

    pub unsafe fn get_opcode(this: *mut Self) -> WasmOpcode {
        let opcode = *(*this).base.base.pc as WasmOpcode;
        if !WasmOpcodes::is_prefix_opcode(opcode) {
            return opcode;
        }
        Decoder::read_prefixed_opcode_full_validation_tag(this as *mut Decoder, (*this).base.base.pc).first
    }

    pub unsafe fn print_hex_number(this: *mut Self, out: *mut StringBuilder, mut number: usize) {
        let buffer_size: usize = size_of::<usize>() * 2 + 2; // +2 for "0x".
        rt::local!(buffer, [i8; size_of::<usize>() * 2 + 2]);
        let end = (buffer as *mut i8).add(buffer_size);
        let mut ptr = end;
        loop {
            ptr = ptr.sub(1);
            *ptr = *(HEX_CHARS.p() as *const i8).add(number & 0xF);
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
pub struct ImmediatesPrinter {
    pub out: *mut StringBuilder,
    pub owner: *mut FunctionBodyDisassembler,
}

impl ImmediatesPrinter {
    #[inline]
    pub unsafe fn new(out: *mut StringBuilder, owner: *mut FunctionBodyDisassembler) -> Self { Self { out, owner } }

    #[inline]
    pub unsafe fn print_depth_as_label(this: *mut Self, imm_depth: i32) {
        shl((*this).out, c" ".as_ptr());
        let label_start_position = StringBuilder::length((*this).out);
        let mut depth = imm_depth;
        if (*(*this).owner).current_opcode == EXPR_DELEGATE {
            depth = depth.wrapping_add(1);
        }
        // Be robust: if the module is invalid, print what we got.
        if depth < 0
            || depth >= vector::<LabelInfo, allocator<LabelInfo>>::size(&raw const (*(*this).owner).label_stack) as i32
        {
            shl_i32((*this).out, imm_depth);
            return;
        }
        // If the label's name has already been determined and backpatched, just
        // copy it here.
        let label_info = FunctionBodyDisassembler::label_info((*this).owner, depth);
        if !(*label_info).start.is_null() {
            StringBuilder::write_2((*this).out, (*label_info).start, (*label_info).length);
            return;
        }
        // Determine the label's name and backpatch the line that opened the block.
        NamesProvider::print_label_name(
            Self::names(this),
            (*this).out,
            (*(*this).owner).func_index,
            (*label_info).name_section_index,
            {
                let v = (*(*this).owner).label_generation_index;
                (*(*this).owner).label_generation_index = v.wrapping_add(1);
                v
            },
        );
        (*label_info).length = StringBuilder::length((*this).out).wrapping_sub(label_start_position);
        MultiLineStringBuilder::patch_label(
            (*(*this).owner).out,
            label_info,
            StringBuilder::start((*this).out).add(label_start_position),
        );
    }

    #[inline]
    pub unsafe fn print_signature(this: *mut Self, sig_index: ModuleTypeIndex) {
        if WasmModule::has_signature((*(*this).owner).base.module, sig_index) {
            let sig = WasmModule::signature((*(*this).owner).base.module, sig_index);
            // ignored
            print_signature_one_line((*this).out, sig, 0, Self::names(this), false, IndexAsComment::DontPrintIndex);
        } else {
            shl(shl_module_type_index(shl((*this).out, c" (signature: ".as_ptr()), sig_index), c" INVALID)".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn block_type(this: *mut Self, imm: *mut BlockTypeImmediate) {
        if FunctionSig::all(&raw const (*imm).sig).begin().is_null() {
            Self::print_signature(this, (*imm).sig_index);
        } else {
            // ignored
            print_signature_one_line(
                (*this).out,
                &raw const (*imm).sig,
                0,
                Self::names(this),
                false,
                IndexAsComment::DontPrintIndex,
            );
        }
    }

    #[inline]
    pub unsafe fn heap_type(this: *mut Self, imm: *mut HeapTypeImmediate) {
        shl((*this).out, c" ".as_ptr());
        NamesProvider::print_heap_type(Self::names(this), (*this).out, (*imm).type_);
        if (*imm).type_.base.has_index() {
            Self::use_type(this, (*imm).type_.ref_index());
        }
    }

    #[inline]
    pub unsafe fn value_type(this: *mut Self, type_: ValueType) {
        shl((*this).out, c" ".as_ptr());
        NamesProvider::print_value_type(Self::names(this), (*this).out, type_);
        if type_.base.has_index() {
            Self::use_type(this, type_.ref_index());
        }
    }

    #[inline]
    pub unsafe fn branch_depth(this: *mut Self, imm: BranchDepthImmediate) {
        Self::print_depth_as_label(this, imm.depth as i32);
    }

    #[inline]
    pub unsafe fn branch_table(this: *mut Self, imm: *mut BranchTableImmediate) {
        let mut pc = (*imm).table;
        let mut i: u32 = 0;
        while i <= (*imm).table_count {
            let pair { first: target, second: length } = Decoder::read_u32v::<*const i8, FullValidationTag>(
                (*this).owner as *mut Decoder,
                pc,
                c"LEB32".as_ptr(),
            );
            Self::print_depth_as_label(this, target as i32);
            pc = pc.offset(length as isize);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn catch_kind_to_string(this: *mut Self, kind: CatchKind) -> *const i8 {
        match kind {
            CATCH => c"catch".as_ptr(),
            CATCH_REF => c"catch_ref".as_ptr(),
            CATCH_ALL => c"catch_all".as_ptr(),
            CATCH_ALL_REF => c"catch_all_ref".as_ptr(),
            _ => c"<invalid>".as_ptr(),
        }
    }

    #[inline]
    pub unsafe fn try_table(this: *mut Self, imm: *mut BranchTableImmediate) {
        let mut pc = (*imm).table;
        let mut i: u32 = 0;
        while i < (*imm).table_count {
            let kind = Decoder::read_u8::<*const i8, FullValidationTag>(
                (*this).owner as *mut Decoder,
                pc,
                c"expected 1 byte".as_ptr(),
            );
            pc = pc.add(1);
            shl(shl((*this).out, c" ".as_ptr()), Self::catch_kind_to_string(this, kind));
            if kind == CATCH || kind == CATCH_REF {
                let pair { first: tag, second: length } = Decoder::read_u32v::<*const i8, FullValidationTag>(
                    (*this).owner as *mut Decoder,
                    pc,
                    c"LEB32".as_ptr(),
                );
                shl((*this).out, c" ".as_ptr());
                NamesProvider::print_tag_name(Self::names(this), (*this).out, tag, IndexAsComment::DontPrintIndex);
                pc = pc.offset(length as isize);
            }
            let pair { first: target, second: length } = Decoder::read_u32v::<*const i8, FullValidationTag>(
                (*this).owner as *mut Decoder,
                pc,
                c"LEB32".as_ptr(),
            );
            Self::print_depth_as_label(this, target as i32);
            pc = pc.offset(length as isize);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn effect_handler_table(this: *mut Self, imm: *mut EffectHandlerTableImmediate) {
        let mut pc = (*imm).base.table;
        let mut i: u32 = 0;
        while i < (*imm).base.table_count {
            let kind = Decoder::read_u8::<*const i8, FullValidationTag>(
                (*this).owner as *mut Decoder,
                pc,
                c"expected 1 byte".as_ptr(),
            );
            pc = pc.add(1);
            let pair { first: tag, second: length } = Decoder::read_u32v::<*const i8, FullValidationTag>(
                (*this).owner as *mut Decoder,
                pc,
                c"LEB32".as_ptr(),
            );
            shl((*this).out, c"(on ".as_ptr());
            NamesProvider::print_tag_name(Self::names(this), (*this).out, tag, IndexAsComment::DontPrintIndex);
            shl((*this).out, c" ".as_ptr());
            pc = pc.offset(length as isize);
            if kind == ON_SUSPEND {
                let pair { first: target, second: tlen } = Decoder::read_u32v::<*const i8, FullValidationTag>(
                    (*this).owner as *mut Decoder,
                    pc,
                    c"LEB32".as_ptr(),
                );
                Self::print_depth_as_label(this, target as i32);
                pc = pc.offset(tlen as isize);
                shl((*this).out, c")".as_ptr());
            } else {
                shl((*this).out, c" switch)".as_ptr());
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn call_indirect(this: *mut Self, imm: *mut CallIndirectImmediate) {
        Self::print_signature(this, (*imm).sig_imm.base.index);
        if (*imm).table_imm.base.index != 0 {
            Self::table_index(this, &raw mut (*imm).table_imm);
        }
    }

    #[inline]
    pub unsafe fn select_type(this: *mut Self, imm: *mut SelectTypeImmediate) {
        shl((*this).out, c" ".as_ptr());
        NamesProvider::print_value_type(Self::names(this), (*this).out, (*imm).type_);
    }

    #[inline]
    pub unsafe fn memory_access(this: *mut Self, imm: *mut MemoryAccessImmediate) {
        if (*imm).mem_index != 0 {
            shl((*this).out, c" ".as_ptr());
            NamesProvider::print_memory_name(
                Self::names(this),
                (*this).out,
                (*imm).mem_index,
                IndexAsComment::DontPrintIndex,
            );
        }
        if WasmOpcodes::extract_prefix((*(*this).owner).current_opcode) as i32 == ATOMIC_PREFIX as i32 {
            match (*imm).memory_order {
                atomic_memory_order::ACQ_REL => {
                    shl((*this).out, c" acqrel".as_ptr());
                }
                atomic_memory_order::SEQ_CST => {
                    // This is the default. Skip printing it, so that existing operations
                    // are disassembled in the same way as before.
                }
                _ => {
                    shl_i8(shl_i32(shl((*this).out, c" INVALID(".as_ptr()), (*imm).memory_order as i32), b')' as i8);
                }
            }
        }
        if (*imm).offset != 0 {
            shl_usize(shl((*this).out, c" offset=".as_ptr()), (*imm).offset);
        }
        if (*imm).alignment != get_default_alignment((*(*this).owner).current_opcode) {
            shl_u32(shl((*this).out, c" align=".as_ptr()), 1u32.wrapping_shl((*imm).alignment));
        }
    }

    #[inline]
    pub unsafe fn memory_order(this: *mut Self, memory_order: *const MemoryOrderImmediate) {
        match (*memory_order).order {
            atomic_memory_order::ACQ_REL => {
                shl((*this).out, c" acqrel".as_ptr());
                return;
            }
            atomic_memory_order::SEQ_CST => {
                shl((*this).out, c" seqcst".as_ptr());
                return;
            }
            _ => {}
        }
        shl_i8(shl_i32(shl((*this).out, c" INVALID(".as_ptr()), (*memory_order).order as i32), b')' as i8);
    }

    #[inline]
    pub unsafe fn simd_lane(this: *mut Self, imm: *mut SimdLaneImmediate) {
        shl_u32(shl((*this).out, c" ".as_ptr()), (*imm).lane as u32);
    }

    #[inline]
    pub unsafe fn field(this: *mut Self, imm: *mut FieldImmediate) {
        Self::type_index(this, &raw mut (*imm).struct_imm.base);
        shl((*this).out, c" ".as_ptr());
        NamesProvider::print_field_name(
            Self::names(this),
            (*this).out,
            (*imm).struct_imm.base.index.base.index,
            (*imm).field_imm.index,
            IndexAsComment::DontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn length(this: *mut Self, imm: *mut IndexImmediate) {
        shl_u32(shl((*this).out, c" ".as_ptr()), (*imm).index); // --
    }

    #[inline]
    pub unsafe fn tag_index(this: *mut Self, imm: *mut TagIndexImmediate) {
        shl((*this).out, c" ".as_ptr());
        NamesProvider::print_tag_name(
            Self::names(this),
            (*this).out,
            (*imm).base.index,
            IndexAsComment::DontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn function_index(this: *mut Self, imm: *mut IndexImmediate) {
        shl((*this).out, c" ".as_ptr());
        NamesProvider::print_function_name(
            Self::names(this),
            (*this).out,
            (*imm).index,
            FunctionNamesBehavior::DevTools,
            IndexAsComment::DontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn type_index(this: *mut Self, imm: *mut TypeIndexImmediate) {
        shl((*this).out, c" ".as_ptr());
        NamesProvider::print_type_name(Self::names(this), (*this).out, (*imm).index, IndexAsComment::DontPrintIndex);
        Self::use_type(this, (*imm).index);
    }

    #[inline]
    pub unsafe fn local_index(this: *mut Self, imm: *mut IndexImmediate) {
        shl((*this).out, c" ".as_ptr());
        NamesProvider::print_local_name(
            Self::names(this),
            (*this).out,
            Self::func_index(this),
            (*imm).index,
            IndexAsComment::DontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn global_index(this: *mut Self, imm: *mut IndexImmediate) {
        shl((*this).out, c" ".as_ptr());
        NamesProvider::print_global_name(Self::names(this), (*this).out, (*imm).index, IndexAsComment::DontPrintIndex);
    }

    #[inline]
    pub unsafe fn table_index(this: *mut Self, imm: *mut TableIndexImmediate) {
        shl((*this).out, c" ".as_ptr());
        NamesProvider::print_table_name(
            Self::names(this),
            (*this).out,
            (*imm).base.index,
            IndexAsComment::DontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn memory_index(this: *mut Self, imm: *mut MemoryIndexImmediate) {
        if (*imm).base.index == 0 {
            return;
        }
        shl((*this).out, c" ".as_ptr());
        NamesProvider::print_memory_name(
            Self::names(this),
            (*this).out,
            (*imm).base.index,
            IndexAsComment::DontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn data_segment_index(this: *mut Self, imm: *mut IndexImmediate) {
        if SKIP_DATA_SEGMENT_NAMES {
            shl_u32(shl((*this).out, c" ".as_ptr()), (*imm).index);
        } else {
            shl((*this).out, c" ".as_ptr());
            NamesProvider::print_data_segment_name(
                Self::names(this),
                (*this).out,
                (*imm).index,
                IndexAsComment::DontPrintIndex,
            );
        }
    }

    #[inline]
    pub unsafe fn elem_segment_index(this: *mut Self, imm: *mut IndexImmediate) {
        shl((*this).out, c" ".as_ptr());
        NamesProvider::print_element_segment_name(
            Self::names(this),
            (*this).out,
            (*imm).index,
            IndexAsComment::DontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn i32_const(this: *mut Self, imm: *mut ImmI32Immediate) {
        shl_i32(shl((*this).out, c" ".as_ptr()), (*imm).value); // --
    }

    #[inline]
    pub unsafe fn i64_const(this: *mut Self, imm: *mut ImmI64Immediate) {
        if (*imm).value >= 0 {
            shl_usize(shl((*this).out, c" ".as_ptr()), (*imm).value as usize);
        } else {
            shl_usize(shl((*this).out, c" -".as_ptr()), (!((*imm).value as usize)).wrapping_add(1));
        }
    }

    #[inline]
    pub unsafe fn f32_const(this: *mut Self, imm: ImmF32Immediate) {
        let f = imm.value;
        if f == 0.0 {
            shl((*this).out, if 1.0 / f < 0.0 { c" -0.0".as_ptr() } else { c" 0.0".as_ptr() });
        } else if isinf(f) {
            shl((*this).out, if f > 0.0 { c" inf".as_ptr() } else { c" -inf".as_ptr() });
        } else if isnan(f) {
            let bits = bit_cast::<f32, u32>(&raw const f);
            let payload = bits & 0x7F_FFFF;
            let signbit = bits >> 31;
            if payload == 0x40_0000 {
                shl((*this).out, if signbit == 1 { c" -nan".as_ptr() } else { c" nan".as_ptr() });
            } else {
                shl(
                    (*this).out,
                    if signbit == 1 { rt::literal(b" -nan:\0") } else { rt::literal(b" +nan:\0") } as *const i8,
                );
                FunctionBodyDisassembler::print_hex_number((*this).owner, (*this).out, payload as usize);
            }
        } else {
            rt::object!(o = ostringstream::construct());
            // TODO(dlehmann): Change to `std::format` (C++20) or to `std::to_chars`
            // (C++17) once available, so that `0.1` isn't printed as `0.100000001`
            // any more.
            ostream::shl_f32(print___iom_t5(o as *mut ostream, setprecision_2(9)), f);
            {
                rt::temp!(t, string);
                shl_string(shl((*this).out, c" ".as_ptr()), {
                    ostringstream::str(t.p(), o);
                    t.live()
                });
            }
        }
    }

    #[inline]
    pub unsafe fn f64_const(this: *mut Self, imm: ImmF64Immediate) {
        let d = imm.value;
        if d == 0.0 {
            shl((*this).out, if 1.0 / d < 0.0 { c" -0.0".as_ptr() } else { c" 0.0".as_ptr() });
        } else if isinf_f64(d) {
            shl((*this).out, if d > 0.0 { c" inf".as_ptr() } else { c" -inf".as_ptr() });
        } else if isnan_f64(d) {
            let bits = bit_cast::<f64, usize>(&raw const d);
            let payload = bits & 0xF_FFFF_FFFF_FFFF;
            let signbit = bits >> 63;
            if payload == 0x8_0000_0000_0000 {
                shl((*this).out, if signbit == 1 { c" -nan".as_ptr() } else { c" nan".as_ptr() });
            } else {
                shl(
                    (*this).out,
                    if signbit == 1 { rt::literal(b" -nan:\0") } else { rt::literal(b" +nan:\0") } as *const i8,
                );
                FunctionBodyDisassembler::print_hex_number((*this).owner, (*this).out, payload);
            }
        } else {
            rt::local!(buffer, [i8; 100]);
            let str_ = double_to_string_view(d, vector_of_with_size::<*mut i8, Vector<i8>>(buffer as *mut i8, 100));
            shl_string_view(shl((*this).out, c" ".as_ptr()), str_);
        }
    }

    #[inline]
    pub unsafe fn s128_const(this: *mut Self, imm: *mut Simd128Immediate) {
        if (*(*this).owner).current_opcode == EXPR_I8X16_SHUFFLE {
            for i in 0..16i32 {
                shl_u32(shl((*this).out, c" ".as_ptr()), *(&raw mut (*imm).value as *mut u8).offset(i as isize) as u32);
            }
        } else {
            shl((*this).out, c" i32x4".as_ptr());
            for i in 0..4i32 {
                shl((*this).out, c" 0x".as_ptr());
                let mut j: i32 = 3;
                while j >= 0 {
                    // Little endian.
                    let b = *(&raw mut (*imm).value as *mut u8).offset((i * 4).wrapping_add(j) as isize);
                    shl_i8((*this).out, *(UPPER_HEX_CHARS.p() as *const i8).offset((b as i32 >> 4) as isize));
                    shl_i8((*this).out, *(UPPER_HEX_CHARS.p() as *const i8).offset((b & 0xF) as isize));
                    j -= 1;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn string_const(this: *mut Self, imm: *mut StringConstImmediate) {
        if (*imm).index as usize
            >= vector::<WasmStringRefLiteral, allocator<WasmStringRefLiteral>>::size(
                &raw const (*(*(*this).owner).base.module).stringref_literals,
            )
        {
            shl(shl_u32(shl((*this).out, c" ".as_ptr()), (*imm).index), c" INVALID".as_ptr());
            return;
        }
        if (*(*this).owner).wire_bytes.start().is_null() {
            shl_u32(shl((*this).out, c" ".as_ptr()), (*imm).index);
            return;
        }
        shl((*this).out, c" \"".as_ptr());
        let lit = vector::<WasmStringRefLiteral, allocator<WasmStringRefLiteral>>::index(
            &raw const (*(*(*this).owner).base.module).stringref_literals,
            (*imm).index as usize,
        );
        let start = (*(*this).owner).wire_bytes.start().offset((*lit).source.offset() as isize);
        if (*lit).source.length() <= MAX_CHARS_PRINTED {
            let end = (*(*this).owner).wire_bytes.start().offset((*lit).source.end_offset() as isize);
            print_string_raw((*this).out, start, end);
        } else {
            let end = start.offset(MAX_CHARS_PRINTED as isize).sub(1);
            print_string_raw((*this).out, start, end);
            shl((*this).out, c"…".as_ptr());
        }
        shl_i8((*this).out, b'"' as i8);
        if !matches!(INDICES_AS_COMMENTS, IndexAsComment::DontPrintIndex) {
            shl(shl_u32(shl((*this).out, c" (;".as_ptr()), (*imm).index), c";)".as_ptr());
        }
    }

    #[inline]
    pub unsafe fn memory_init(this: *mut Self, imm: *mut MemoryInitImmediate) {
        Self::data_segment_index(this, &raw mut (*imm).data_segment);
        if (*imm).memory.base.index != 0 {
            shl_u32(shl((*this).out, c" ".as_ptr()), (*imm).memory.base.index);
        }
    }

    #[inline]
    pub unsafe fn memory_copy(this: *mut Self, imm: *mut MemoryCopyImmediate) {
        if (*imm).memory_dst.base.index == 0 && (*imm).memory_src.base.index == 0 {
            return;
        }
        shl_u32(shl((*this).out, c" ".as_ptr()), (*imm).memory_dst.base.index);
        shl_u32(shl((*this).out, c" ".as_ptr()), (*imm).memory_src.base.index);
    }

    #[inline]
    pub unsafe fn table_init(this: *mut Self, imm: *mut TableInitImmediate) {
        if (*imm).table.base.index != 0 {
            Self::table_index(this, &raw mut (*imm).table);
        }
        Self::elem_segment_index(this, &raw mut (*imm).element_segment);
    }

    #[inline]
    pub unsafe fn table_copy(this: *mut Self, imm: *mut TableCopyImmediate) {
        if (*imm).table_dst.base.index == 0 && (*imm).table_src.base.index == 0 {
            return;
        }
        shl((*this).out, c" ".as_ptr());
        NamesProvider::print_table_name(
            Self::names(this),
            (*this).out,
            (*imm).table_dst.base.index,
            IndexAsComment::DontPrintIndex,
        );
        shl((*this).out, c" ".as_ptr());
        NamesProvider::print_table_name(
            Self::names(this),
            (*this).out,
            (*imm).table_src.base.index,
            IndexAsComment::DontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn array_copy(this: *mut Self, dst: *mut TypeIndexImmediate, src: *mut TypeIndexImmediate) {
        shl((*this).out, c" ".as_ptr());
        NamesProvider::print_type_name(Self::names(this), (*this).out, (*dst).index, IndexAsComment::DontPrintIndex);
        shl((*this).out, c" ".as_ptr());
        NamesProvider::print_type_name(Self::names(this), (*this).out, (*src).index, IndexAsComment::DontPrintIndex);
        Self::use_type(this, (*dst).index);
        Self::use_type(this, (*src).index);
    }

    #[inline]
    pub unsafe fn use_type(this: *mut Self, type_index: ModuleTypeIndex) {
        SetU32Allocator::insert_copy_u32(&raw mut (*(*this).owner).used_types, &raw const type_index.base.index);
    }

    #[inline]
    pub unsafe fn names(this: *mut Self) -> *mut NamesProvider { (*(*this).owner).names }

    #[inline]
    pub unsafe fn func_index(this: *mut Self) -> u32 { (*(*this).owner).func_index }
}

pub const MAX_CHARS_PRINTED: u32 = 40;

impl FunctionBodyDisassembler {
    pub unsafe fn print_immediates_and_get_length(this: *mut Self, out: *mut StringBuilder) -> u32 {
        let mut imm_printer = ImmediatesPrinter::new(out, this);
        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::opcode_length_full_validation_tag_immediates_printer(this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>, (*this).base.base.pc, &raw mut imm_printer)
    }
}

impl OffsetsProvider {
    //
    // OffsetsProvider.

    pub unsafe fn collect_offsets(this: *mut Self, module: *const WasmModule, wire_bytes: ConstVector<u8>) {
        (*this).num_imported_tables = (*module).num_imported_tables;
        (*this).num_imported_globals = (*module).num_imported_globals;
        (*this).num_imported_tags = (*module).num_imported_tags;
        vector::<u32, allocator<u32>>::reserve(
            &raw mut (*this).type_offsets,
            vector::<TypeDefinition, allocator<TypeDefinition>>::size(&raw const (*module).types),
        );
        vector::<u32, allocator<u32>>::reserve(
            &raw mut (*this).import_offsets,
            vector::<WasmImport, allocator<WasmImport>>::size(&raw const (*module).import_table),
        );
        vector::<u32, allocator<u32>>::reserve(
            &raw mut (*this).table_offsets,
            vector::<WasmTable, allocator<WasmTable>>::size(&raw const (*module).tables)
                .wrapping_sub((*this).num_imported_tables as usize),
        );
        vector::<u32, allocator<u32>>::reserve(
            &raw mut (*this).tag_offsets,
            vector::<WasmTag, allocator<WasmTag>>::size(&raw const (*module).tags)
                .wrapping_sub((*this).num_imported_tags as usize),
        );
        vector::<u32, allocator<u32>>::reserve(
            &raw mut (*this).global_offsets,
            vector::<WasmGlobal, allocator<WasmGlobal>>::size(&raw const (*module).globals)
                .wrapping_sub((*this).num_imported_globals as usize),
        );
        vector::<u32, allocator<u32>>::reserve(
            &raw mut (*this).element_offsets,
            vector::<WasmElemSegment, allocator<WasmElemSegment>>::size(&raw const (*module).elem_segments),
        );
        vector::<u32, allocator<u32>>::reserve(
            &raw mut (*this).data_offsets,
            vector::<WasmDataSegment, allocator<WasmDataSegment>>::size(&raw const (*module).data_segments),
        );
        vector::<OffsetsProviderRecGroup, allocator<OffsetsProviderRecGroup>>::reserve(&raw mut (*this).recgroups, 4); // We can't know, so this is just a guess.
        let mut unused_detected_features = WasmDetectedFeatures::new();
        rt::object!(
            decoder = ModuleDecoderImpl::construct(
                WasmEnabledFeatures::all(),
                wire_bytes,
                &raw mut unused_detected_features,
                this as *mut ITracer
            )
        );
        let no_verify_functions = false;
        {
            rt::temp!(t, Result<shared_ptr<WasmModule>>);
            ModuleDecoderImpl::decode_module(t.p(), decoder, no_verify_functions);
            t.live();
        }
    }
}

impl ModuleDisassembler {
    //
    // ModuleDisassembler.

    pub unsafe fn construct(
        this: *mut Self,
        out: *mut MultiLineStringBuilder,
        module: *const WasmModule,
        names: *mut NamesProvider,
        wire_bytes: ModuleWireBytes,
        allocator: *mut AccountingAllocator,
        mut offsets_provider: unique_ptr<OffsetsProvider, default_delete<OffsetsProvider>>,
        function_body_offsets: *mut vector<i32, allocator<i32>>,
    ) {
        let _offsets_provider = rt::guard(&raw mut offsets_provider);
        (*this).out = out;
        (*this).module = module;
        (*this).names = names;
        (*this).wire_bytes = wire_bytes;
        (*this).start = (*this).wire_bytes.start();
        Zone::construct(&raw mut (*this).zone, allocator, c"disassembler zone".as_ptr());
        (*this).offsets = unique_ptr::<OffsetsProvider, default_delete<OffsetsProvider>>::with_p(unique_ptr::<
            OffsetsProvider,
            default_delete<OffsetsProvider>,
        >::release(
            &raw mut offsets_provider,
        ));
        (*this).function_body_offsets = function_body_offsets;
        if !(*this).offsets.to_bool() {
            unique_ptr::<OffsetsProvider, default_delete<OffsetsProvider>>::assign_move::<(), (), ()>(
                &raw mut (*this).offsets,
                &mut rt::scoped(make_unique_2::<OffsetsProvider>()).0,
            );
            OffsetsProvider::collect_offsets((*this).offsets.arrow(), module, (*this).wire_bytes.module_bytes());
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<OffsetsProvider, default_delete<OffsetsProvider>>::destroy::<(), (), ()>(&raw mut (*this).offsets);
        Zone::destroy(&raw mut (*this).zone);
    }

    pub unsafe fn print_type_definition(
        this: *mut Self,
        type_index: u32,
        indentation: Indentation,
        index_as_comment: IndexAsComment,
    ) {
        let offset = OffsetsProvider::type_offset_2((*this).offsets.arrow(), type_index);
        MultiLineStringBuilder::next_line((*this).out, offset);
        shl(wasm_disassembler_impl::shl((*this).out as *mut StringBuilder, indentation), c"(type ".as_ptr());
        let mut num_closing_parens: usize = 2; // One for "(type", one for "(struct" etc.
        NamesProvider::print_type_name_u32(
            (*this).names,
            (*this).out as *mut StringBuilder,
            type_index,
            index_as_comment,
        );
        let type_ = vector::<TypeDefinition, allocator<TypeDefinition>>::index(
            &raw const (*(*this).module).types,
            type_index as usize,
        );
        if !(*type_).supertype.eq(NO_SUPER_TYPE) {
            shl((*this).out as *mut StringBuilder, c" (sub ".as_ptr());
            num_closing_parens = num_closing_parens.wrapping_add(1);
            if (*type_).is_final {
                shl((*this).out as *mut StringBuilder, c"final ".as_ptr());
            }
            NamesProvider::print_type_name(
                (*this).names,
                (*this).out as *mut StringBuilder,
                (*type_).supertype,
                IndexAsComment::DontPrintIndex,
            );
        }
        if TypeDefinition::is_descriptor(type_) {
            shl((*this).out as *mut StringBuilder, c" (describes ".as_ptr());
            NamesProvider::print_type_name(
                (*this).names,
                (*this).out as *mut StringBuilder,
                (*type_).describes,
                IndexAsComment::DontPrintIndex,
            );
            shl((*this).out as *mut StringBuilder, c")".as_ptr());
        }
        if TypeDefinition::has_descriptor(type_) {
            shl((*this).out as *mut StringBuilder, c" (descriptor ".as_ptr());
            NamesProvider::print_type_name(
                (*this).names,
                (*this).out as *mut StringBuilder,
                (*type_).descriptor,
                IndexAsComment::DontPrintIndex,
            );
            shl((*this).out as *mut StringBuilder, c")".as_ptr());
        }
        if (*type_).kind == TypeDefinition::ARRAY {
            let atype = *(*type_).array_type();
            shl((*this).out as *mut StringBuilder, c" (array".as_ptr());
            if *SharedFlag::to_bool(&raw const (*type_).is_shared) {
                shl((*this).out as *mut StringBuilder, c" shared".as_ptr());
            }
            shl((*this).out as *mut StringBuilder, c" (field ".as_ptr());
            Self::print_mutable_type(this, (*atype).base.mutability(), (*atype).element_type());
            num_closing_parens = num_closing_parens.wrapping_add(1); // Closes "(field ...".
        } else if (*type_).kind == TypeDefinition::STRUCT {
            let stype = *(*type_).struct_type();
            shl((*this).out as *mut StringBuilder, c" (struct".as_ptr());
            if *SharedFlag::to_bool(&raw const (*type_).is_shared) {
                shl((*this).out as *mut StringBuilder, c" shared".as_ptr());
            }
            let break_lines = StructTypeBase::field_count(stype as *const StructTypeBase) > 2;
            let mut i: u32 = 0;
            while i < StructTypeBase::field_count(stype as *const StructTypeBase) {
                Self::line_break_or_space(this, break_lines, indentation, offset);
                shl((*this).out as *mut StringBuilder, c"(field ".as_ptr());
                NamesProvider::print_field_name(
                    (*this).names,
                    (*this).out as *mut StringBuilder,
                    type_index,
                    i,
                    IndexAsComment::DontPrintIndex,
                );
                shl((*this).out as *mut StringBuilder, c" ".as_ptr());
                Self::print_mutable_type(
                    this,
                    StructTypeBase::mutability(stype as *const StructTypeBase, i),
                    StructType::field(stype, i),
                );
                shl((*this).out as *mut StringBuilder, c")".as_ptr());
                i += 1;
            }
        } else if (*type_).kind == TypeDefinition::FUNCTION {
            let sig = (*type_).function_sig;
            shl((*this).out as *mut StringBuilder, c" (func".as_ptr());
            if *SharedFlag::to_bool(&raw const (*type_).is_shared) {
                shl((*this).out as *mut StringBuilder, c" shared".as_ptr());
            }
            let break_lines = FunctionSig::parameter_count(sig).wrapping_add(FunctionSig::return_count(sig)) > 2;
            let mut i: u32 = 0;
            while (i as usize) < FunctionSig::parameter_count(sig) {
                Self::line_break_or_space(this, break_lines, indentation, offset);
                shl((*this).out as *mut StringBuilder, c"(param ".as_ptr());
                NamesProvider::print_local_name(
                    (*this).names,
                    (*this).out as *mut StringBuilder,
                    type_index,
                    i,
                    IndexAsComment::DontPrintIndex,
                );
                shl((*this).out as *mut StringBuilder, c" ".as_ptr());
                NamesProvider::print_value_type(
                    (*this).names,
                    (*this).out as *mut StringBuilder,
                    FunctionSig::get_param(sig, i as usize),
                );
                shl((*this).out as *mut StringBuilder, c")".as_ptr());
                i = i.wrapping_add(1);
            }
            let mut i: u32 = 0;
            while (i as usize) < FunctionSig::return_count(sig) {
                Self::line_break_or_space(this, break_lines, indentation, offset);
                shl((*this).out as *mut StringBuilder, c"(result ".as_ptr());
                NamesProvider::print_value_type(
                    (*this).names,
                    (*this).out as *mut StringBuilder,
                    FunctionSig::get_return(sig, i as usize),
                );
                shl((*this).out as *mut StringBuilder, c")".as_ptr());
                i = i.wrapping_add(1);
            }
        }
        let parens: *const i8 = c")))))".as_ptr();
        StringBuilder::write_2((*this).out as *mut StringBuilder, parens, num_closing_parens);
    }

    pub unsafe fn print_module(this: *mut Self, mut indentation: Indentation, max_mb: usize) {
        // 0. General infrastructure.
        // We don't store import/export information on {WasmTag} currently.
        let num_tags = vector::<WasmTag, allocator<WasmTag>>::size(&raw const (*(*this).module).tags);
        rt::object!(exported_tags = VectorBool::construct_with_x(num_tags, &false));
        for ex in rt::each(
            vector::<WasmExport, allocator<WasmExport>>::begin(&raw const (*(*this).module).export_table).__i,
            vector::<WasmExport, allocator<WasmExport>>::end(&raw const (*(*this).module).export_table).__i,
        ) {
            if (*ex).kind == EXTERNAL_TAG {
                __bit_reference::<VectorBool>::assign(
                    &mut VectorBool::index_mut(exported_tags, (*ex).index as usize),
                    true,
                );
            }
        }
        // I. Module name.
        shl(wasm_disassembler_impl::shl((*this).out as *mut StringBuilder, indentation), c"(module".as_ptr());
        if (*(*this).module).name.is_set() {
            shl((*this).out as *mut StringBuilder, c" $".as_ptr());
            let name_start = (*this).start.offset((*(*this).module).name.offset() as isize);
            StringBuilder::write(
                (*this).out as *mut StringBuilder,
                name_start,
                (*(*this).module).name.length() as usize,
            );
        }
        Indentation::increase(&raw mut indentation);
        // II. Types
        let mut recgroup_index: u32 = 0;
        let mut recgroup = OffsetsProvider::recgroup((*this).offsets.arrow(), recgroup_index);
        recgroup_index = recgroup_index.wrapping_add(1);
        let mut in_explicit_recgroup = false;
        let mut i: u32 = 0;
        while (i as usize)
            < vector::<TypeDefinition, allocator<TypeDefinition>>::size(&raw const (*(*this).module).types)
        {
            'next: {
                // No need to check {recgroup.valid()}, as the comparison will simply
                // never be true otherwise.
                while i == recgroup.start_type_index {
                    MultiLineStringBuilder::next_line((*this).out, recgroup.offset);
                    shl(wasm_disassembler_impl::shl((*this).out as *mut StringBuilder, indentation), c"(rec".as_ptr());
                    if recgroup.end_type_index == i {
                        // Empty recgroup.
                        shl((*this).out as *mut StringBuilder, c")".as_ptr());
                        recgroup = OffsetsProvider::recgroup((*this).offsets.arrow(), recgroup_index);
                        recgroup_index = recgroup_index.wrapping_add(1);
                    } else {
                        in_explicit_recgroup = true;
                        Indentation::increase(&raw mut indentation);
                        break;
                    }
                }
                if SKIP_FUNCTION_TYPES_IN_TYPE_SECTION
                    && WasmModule::has_signature((*this).module, ModuleTypeIndex { base: TypeIndex { index: i } })
                    && !in_explicit_recgroup
                {
                    break 'next;
                }
                Self::print_type_definition(this, i, indentation, INDICES_AS_COMMENTS);
                if in_explicit_recgroup && i == recgroup.end_type_index.wrapping_sub(1) {
                    in_explicit_recgroup = false;
                    Indentation::decrease(&raw mut indentation);
                    // The end of a recgroup is implicit in the wire bytes, so repeat the
                    // previous line's offset for it.
                    let offset = MultiLineStringBuilder::current_line_bytecode_offset((*this).out);
                    MultiLineStringBuilder::next_line((*this).out, offset);
                    shl(wasm_disassembler_impl::shl((*this).out as *mut StringBuilder, indentation), c")".as_ptr());
                    recgroup = OffsetsProvider::recgroup((*this).offsets.arrow(), recgroup_index);
                    recgroup_index = recgroup_index.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        while OffsetsProviderRecGroup::valid(&raw mut recgroup) {
            // There could be empty recgroups at the end of the type section.
            MultiLineStringBuilder::next_line((*this).out, recgroup.offset);
            shl(wasm_disassembler_impl::shl((*this).out as *mut StringBuilder, indentation), c"(rec)".as_ptr());
            recgroup = OffsetsProvider::recgroup((*this).offsets.arrow(), recgroup_index);
            recgroup_index = recgroup_index.wrapping_add(1);
        }
        // III. Imports
        let mut i: u32 = 0;
        while (i as usize)
            < vector::<WasmImport, allocator<WasmImport>>::size(&raw const (*(*this).module).import_table)
        {
            let import = vector::<WasmImport, allocator<WasmImport>>::index(
                &raw const (*(*this).module).import_table,
                i as usize,
            );
            MultiLineStringBuilder::next_line(
                (*this).out,
                OffsetsProvider::import_offset_2((*this).offsets.arrow(), i),
            );
            wasm_disassembler_impl::shl((*this).out as *mut StringBuilder, indentation);
            match (*import).kind {
                EXTERNAL_TABLE => {
                    shl((*this).out as *mut StringBuilder, c"(table ".as_ptr());
                    NamesProvider::print_table_name(
                        (*this).names,
                        (*this).out as *mut StringBuilder,
                        (*import).index,
                        INDICES_AS_COMMENTS,
                    );
                    let table = vector::<WasmTable, allocator<WasmTable>>::index(
                        &raw const (*(*this).module).tables,
                        (*import).index as usize,
                    );
                    if (*table).exported {
                        Self::print_export_name(this, EXTERNAL_TABLE, (*import).index);
                    }
                    Self::print_import_name(this, import);
                    Self::print_table(this, table);
                }
                EXTERNAL_FUNCTION | EXTERNAL_EXACT_FUNCTION => {
                    shl((*this).out as *mut StringBuilder, c"(func ".as_ptr());
                    NamesProvider::print_function_name(
                        (*this).names,
                        (*this).out as *mut StringBuilder,
                        (*import).index,
                        FunctionNamesBehavior::DevTools,
                        INDICES_AS_COMMENTS,
                    );
                    let func = vector::<WasmFunction, allocator<WasmFunction>>::index(
                        &raw const (*(*this).module).functions,
                        (*import).index as usize,
                    );
                    // Exports always use non-exact EXTERNAL_FUNCTION, because exact
                    // exports would provide no benefit.
                    if (*func).exported {
                        Self::print_export_name(this, EXTERNAL_FUNCTION, (*import).index);
                    }
                    Self::print_import_name(this, import);
                    if (*import).kind == EXTERNAL_EXACT_FUNCTION {
                        shl((*this).out as *mut StringBuilder, c"(exact ".as_ptr());
                    }
                    print_signature_one_line(
                        (*this).out as *mut StringBuilder,
                        (*func).sig,
                        (*import).index,
                        (*this).names,
                        false,
                        IndexAsComment::DontPrintIndex,
                    );
                    if (*import).kind == EXTERNAL_EXACT_FUNCTION {
                        shl((*this).out as *mut StringBuilder, c")".as_ptr());
                    }
                }
                EXTERNAL_GLOBAL => {
                    shl((*this).out as *mut StringBuilder, c"(global ".as_ptr());
                    NamesProvider::print_global_name(
                        (*this).names,
                        (*this).out as *mut StringBuilder,
                        (*import).index,
                        INDICES_AS_COMMENTS,
                    );
                    let global = vector::<WasmGlobal, allocator<WasmGlobal>>::index(
                        &raw const (*(*this).module).globals,
                        (*import).index as usize,
                    );
                    if (*global).exported {
                        Self::print_export_name(this, EXTERNAL_GLOBAL, (*import).index);
                    }
                    Self::print_import_name(this, import);
                    Self::print_global(this, global);
                }
                EXTERNAL_MEMORY => {
                    shl((*this).out as *mut StringBuilder, c"(memory ".as_ptr());
                    NamesProvider::print_memory_name(
                        (*this).names,
                        (*this).out as *mut StringBuilder,
                        (*import).index,
                        INDICES_AS_COMMENTS,
                    );
                    if (*vector::<WasmMemory, allocator<WasmMemory>>::index(
                        &raw const (*(*this).module).memories,
                        (*import).index as usize,
                    ))
                    .exported
                    {
                        Self::print_export_name(this, EXTERNAL_MEMORY, 0);
                    }
                    Self::print_import_name(this, import);
                    Self::print_memory(
                        this,
                        vector::<WasmMemory, allocator<WasmMemory>>::index(
                            &raw const (*(*this).module).memories,
                            (*import).index as usize,
                        ),
                    );
                }
                EXTERNAL_TAG => {
                    shl((*this).out as *mut StringBuilder, c"(tag ".as_ptr());
                    NamesProvider::print_tag_name(
                        (*this).names,
                        (*this).out as *mut StringBuilder,
                        (*import).index,
                        INDICES_AS_COMMENTS,
                    );
                    Self::print_import_name(this, import);
                    if VectorBool::index_mut(exported_tags, (*import).index as usize).to_bool() {
                        Self::print_export_name(this, EXTERNAL_TAG, (*import).index);
                    }
                    Self::print_tag_signature(
                        this,
                        (*vector::<WasmTag, allocator<WasmTag>>::index(
                            &raw const (*(*this).module).tags,
                            (*import).index as usize,
                        ))
                        .sig,
                    );
                }
                _ => {}
            }
            shl((*this).out as *mut StringBuilder, c")".as_ptr());
            i = i.wrapping_add(1);
        }
        // IV. Tables
        let mut i = (*(*this).module).num_imported_tables;
        while (i as usize) < vector::<WasmTable, allocator<WasmTable>>::size(&raw const (*(*this).module).tables) {
            let table =
                vector::<WasmTable, allocator<WasmTable>>::index(&raw const (*(*this).module).tables, i as usize);
            MultiLineStringBuilder::next_line((*this).out, OffsetsProvider::table_offset_2((*this).offsets.arrow(), i));
            shl(wasm_disassembler_impl::shl((*this).out as *mut StringBuilder, indentation), c"(table ".as_ptr());
            NamesProvider::print_table_name((*this).names, (*this).out as *mut StringBuilder, i, INDICES_AS_COMMENTS);
            if (*table).exported {
                Self::print_export_name(this, EXTERNAL_TABLE, i);
            }
            Self::print_table(this, table);
            shl((*this).out as *mut StringBuilder, c")".as_ptr());
            i = i.wrapping_add(1);
        }
        // V. Memories
        let num_memories =
            vector::<WasmMemory, allocator<WasmMemory>>::size(&raw const (*(*this).module).memories) as u32;
        for memory_index in 0..num_memories {
            let memory = vector::<WasmMemory, allocator<WasmMemory>>::index(
                &raw const (*(*this).module).memories,
                memory_index as usize,
            );
            if (*memory).imported {
                continue;
            }
            MultiLineStringBuilder::next_line((*this).out, OffsetsProvider::memory_offset((*this).offsets.arrow()));
            shl(wasm_disassembler_impl::shl((*this).out as *mut StringBuilder, indentation), c"(memory ".as_ptr());
            NamesProvider::print_memory_name(
                (*this).names,
                (*this).out as *mut StringBuilder,
                memory_index,
                INDICES_AS_COMMENTS,
            );
            if (*memory).exported {
                Self::print_export_name(this, EXTERNAL_MEMORY, memory_index);
            }
            Self::print_memory(this, memory);
            shl((*this).out as *mut StringBuilder, c")".as_ptr());
        }
        // VI.Tags
        let mut i = (*(*this).module).num_imported_tags;
        while (i as usize) < vector::<WasmTag, allocator<WasmTag>>::size(&raw const (*(*this).module).tags) {
            let tag = vector::<WasmTag, allocator<WasmTag>>::index(&raw const (*(*this).module).tags, i as usize);
            MultiLineStringBuilder::next_line((*this).out, OffsetsProvider::tag_offset_2((*this).offsets.arrow(), i));
            shl(wasm_disassembler_impl::shl((*this).out as *mut StringBuilder, indentation), c"(tag ".as_ptr());
            NamesProvider::print_tag_name((*this).names, (*this).out as *mut StringBuilder, i, INDICES_AS_COMMENTS);
            if VectorBool::index_mut(exported_tags, i as usize).to_bool() {
                Self::print_export_name(this, EXTERNAL_TAG, i);
            }
            Self::print_tag_signature(this, (*tag).sig);
            shl((*this).out as *mut StringBuilder, c")".as_ptr());
            i = i.wrapping_add(1);
        }
        // VII. String literals
        let num_strings = vector::<WasmStringRefLiteral, allocator<WasmStringRefLiteral>>::size(
            &raw const (*(*this).module).stringref_literals,
        );
        let mut i: u32 = 0;
        while (i as usize) < num_strings {
            let lit = *vector::<WasmStringRefLiteral, allocator<WasmStringRefLiteral>>::index(
                &raw const (*(*this).module).stringref_literals,
                i as usize,
            );
            MultiLineStringBuilder::next_line(
                (*this).out,
                OffsetsProvider::string_offset_2((*this).offsets.arrow(), i),
            );
            shl(wasm_disassembler_impl::shl((*this).out as *mut StringBuilder, indentation), c"(string \"".as_ptr());
            Self::print_string(this, lit.source);
            shl_i8((*this).out as *mut StringBuilder, b'"' as i8);
            if !matches!(INDICES_AS_COMMENTS, IndexAsComment::DontPrintIndex) {
                shl(shl_u32(shl((*this).out as *mut StringBuilder, c" (;".as_ptr()), i), c";)".as_ptr());
            }
            shl((*this).out as *mut StringBuilder, c")".as_ptr());
            i = i.wrapping_add(1);
        }
        // VIII. Globals
        let mut i = (*(*this).module).num_imported_globals;
        while (i as usize) < vector::<WasmGlobal, allocator<WasmGlobal>>::size(&raw const (*(*this).module).globals) {
            let global =
                vector::<WasmGlobal, allocator<WasmGlobal>>::index(&raw const (*(*this).module).globals, i as usize);
            MultiLineStringBuilder::next_line(
                (*this).out,
                OffsetsProvider::global_offset_2((*this).offsets.arrow(), i),
            );
            shl(wasm_disassembler_impl::shl((*this).out as *mut StringBuilder, indentation), c"(global ".as_ptr());
            NamesProvider::print_global_name((*this).names, (*this).out as *mut StringBuilder, i, INDICES_AS_COMMENTS);
            if (*global).exported {
                Self::print_export_name(this, EXTERNAL_GLOBAL, i);
            }
            Self::print_global(this, global);
            Self::print_init_expression(this, &raw const (*global).init, (*global).type_);
            shl((*this).out as *mut StringBuilder, c")".as_ptr());
            i = i.wrapping_add(1);
        }
        // IX. Start
        if (*(*this).module).start_function_index >= 0 {
            MultiLineStringBuilder::next_line((*this).out, OffsetsProvider::start_offset((*this).offsets.arrow()));
            shl(wasm_disassembler_impl::shl((*this).out as *mut StringBuilder, indentation), c"(start ".as_ptr());
            NamesProvider::print_function_name(
                (*this).names,
                (*this).out as *mut StringBuilder,
                (*(*this).module).start_function_index as u32,
                FunctionNamesBehavior::DevTools,
                IndexAsComment::DontPrintIndex,
            );
            shl((*this).out as *mut StringBuilder, c")".as_ptr());
        }
        // X. Elements
        let mut i: u32 = 0;
        while (i as usize)
            < vector::<WasmElemSegment, allocator<WasmElemSegment>>::size(&raw const (*(*this).module).elem_segments)
        {
            {
                let elem = vector::<WasmElemSegment, allocator<WasmElemSegment>>::index(
                    &raw const (*(*this).module).elem_segments,
                    i as usize,
                );
                MultiLineStringBuilder::next_line(
                    (*this).out,
                    OffsetsProvider::element_offset_2((*this).offsets.arrow(), i),
                );
                shl(wasm_disassembler_impl::shl((*this).out as *mut StringBuilder, indentation), c"(elem ".as_ptr());
                NamesProvider::print_element_segment_name(
                    (*this).names,
                    (*this).out as *mut StringBuilder,
                    i,
                    INDICES_AS_COMMENTS,
                );
                if matches!((*elem).status, WasmElemSegmentStatus::StatusDeclarative) {
                    shl((*this).out as *mut StringBuilder, c" declare".as_ptr());
                } else if matches!((*elem).status, WasmElemSegmentStatus::StatusActive) {
                    if (*elem).table_index != 0 {
                        shl((*this).out as *mut StringBuilder, c" (table ".as_ptr());
                        NamesProvider::print_table_name(
                            (*this).names,
                            (*this).out as *mut StringBuilder,
                            (*elem).table_index,
                            IndexAsComment::DontPrintIndex,
                        );
                        shl((*this).out as *mut StringBuilder, c")".as_ptr());
                    }
                    Self::print_init_expression(this, &raw const (*elem).offset, WASM_I32.to_value_type());
                }
                shl((*this).out as *mut StringBuilder, c" ".as_ptr());
                if *SharedFlag::to_bool(&raw const (*elem).shared) {
                    shl((*this).out as *mut StringBuilder, c"shared ".as_ptr());
                }
                NamesProvider::print_value_type((*this).names, (*this).out as *mut StringBuilder, (*elem).type_);
                let mut unused_detected_features = WasmDetectedFeatures::new();
                rt::object!(
                    decoder = ModuleDecoderImpl::construct(
                        WasmEnabledFeatures::all(),
                        (*this).wire_bytes.module_bytes(),
                        &raw mut unused_detected_features,
                        *NO_TRACE.p()
                    )
                );
                Decoder::consume_bytes(decoder as *mut Decoder, (*elem).elements_wire_bytes_offset, c"skip".as_ptr());
                let mut j: usize = 0;
                while j < (*elem).element_count as usize {
                    let entry = ModuleDecoderImpl::consume_element_segment_entry(
                        decoder,
                        (*this).module as *mut WasmModule,
                        elem,
                    );
                    Self::print_init_expression(this, &raw const entry, (*elem).type_);
                    j += 1;
                }
                shl((*this).out as *mut StringBuilder, c")".as_ptr());
            }
            i = i.wrapping_add(1);
        }
        // For the FunctionBodyDisassembler, we flip the convention: {next_line} is
        // now called *after* printing something, instead of before.
        if StringBuilder::length((*this).out as *const StringBuilder) != 0 {
            MultiLineStringBuilder::next_line((*this).out, 0);
        }
        // XI. Code / function bodies.
        if !(*this).function_body_offsets.is_null() {
            let num_defined_functions =
                vector::<WasmFunction, allocator<WasmFunction>>::size(&raw const (*(*this).module).functions)
                    .wrapping_sub((*(*this).module).num_imported_functions as usize);
            vector::<i32, allocator<i32>>::reserve(
                (*this).function_body_offsets,
                num_defined_functions.wrapping_mul(2),
            );
        }
        let mut i = (*(*this).module).num_imported_functions;
        while (i as usize)
            < vector::<WasmFunction, allocator<WasmFunction>>::size(&raw const (*(*this).module).functions)
        {
            {
                let func = vector::<WasmFunction, allocator<WasmFunction>>::index(
                    &raw const (*(*this).module).functions,
                    i as usize,
                );
                MultiLineStringBuilder::set_current_line_bytecode_offset((*this).out, (*func).code.offset());
                shl(wasm_disassembler_impl::shl((*this).out as *mut StringBuilder, indentation), c"(func ".as_ptr());
                NamesProvider::print_function_name(
                    (*this).names,
                    (*this).out as *mut StringBuilder,
                    i,
                    FunctionNamesBehavior::DevTools,
                    INDICES_AS_COMMENTS,
                );
                if (*func).exported {
                    Self::print_export_name(this, EXTERNAL_FUNCTION, i);
                }
                print_signature_one_line(
                    (*this).out as *mut StringBuilder,
                    (*func).sig,
                    i,
                    (*this).names,
                    true,
                    INDICES_AS_COMMENTS,
                );
                MultiLineStringBuilder::next_line((*this).out, (*func).code.offset());
                let mut detected = WasmDetectedFeatures::new();
                let code = (*this).wire_bytes.get_function_bytes(func);
                rt::object!(
                    d = FunctionBodyDisassembler::construct(
                        &raw mut (*this).zone,
                        (*this).module,
                        i,
                        &raw mut detected,
                        (*func).sig,
                        code.begin(),
                        code.end(),
                        (*func).code.offset(),
                        (*this).wire_bytes,
                        (*this).names
                    )
                );
                let mut first_instruction_offset: u32 = 0;
                FunctionBodyDisassembler::decode_as_wat(
                    d,
                    (*this).out,
                    indentation,
                    FunctionHeader::SkipHeader,
                    &raw mut first_instruction_offset,
                );
                if !(*this).function_body_offsets.is_null() {
                    vector::<i32, allocator<i32>>::push_back_move(
                        (*this).function_body_offsets,
                        first_instruction_offset as i32,
                    );
                    vector::<i32, allocator<i32>>::push_back_move(
                        (*this).function_body_offsets,
                        Decoder::pc_offset(d as *const Decoder) as i32,
                    );
                }
                if MultiLineStringBuilder::approximate_size_mb((*this).out) > max_mb {
                    shl((*this).out as *mut StringBuilder, c"<truncated...>".as_ptr());
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
        // XII. Data
        let mut i: u32 = 0;
        while (i as usize)
            < vector::<WasmDataSegment, allocator<WasmDataSegment>>::size(&raw const (*(*this).module).data_segments)
        {
            let data = vector::<WasmDataSegment, allocator<WasmDataSegment>>::index(
                &raw const (*(*this).module).data_segments,
                i as usize,
            );
            MultiLineStringBuilder::set_current_line_bytecode_offset(
                (*this).out,
                OffsetsProvider::data_offset_2((*this).offsets.arrow(), i),
            );
            shl(wasm_disassembler_impl::shl((*this).out as *mut StringBuilder, indentation), c"(data".as_ptr());
            if !SKIP_DATA_SEGMENT_NAMES {
                shl((*this).out as *mut StringBuilder, c" ".as_ptr());
                NamesProvider::print_data_segment_name(
                    (*this).names,
                    (*this).out as *mut StringBuilder,
                    i,
                    INDICES_AS_COMMENTS,
                );
            }
            if *SharedFlag::to_bool(&raw const (*data).shared) {
                shl((*this).out as *mut StringBuilder, c" shared".as_ptr());
            }
            if (*data).active {
                let type_ = (if WasmMemory::is_memory64(vector::<WasmMemory, allocator<WasmMemory>>::index(
                    &raw const (*(*this).module).memories,
                    (*data).memory_index as usize,
                )) {
                    WASM_I64
                } else {
                    WASM_I32
                })
                .to_value_type();
                Self::print_init_expression(this, &raw const (*data).dest_addr, type_);
            }
            shl((*this).out as *mut StringBuilder, c" \"".as_ptr());
            Self::print_string(this, (*data).source);
            shl((*this).out as *mut StringBuilder, c"\")".as_ptr());
            MultiLineStringBuilder::next_line((*this).out, 0);
            if MultiLineStringBuilder::approximate_size_mb((*this).out) > max_mb {
                shl((*this).out as *mut StringBuilder, c"<truncated...>".as_ptr());
                return;
            }
            i = i.wrapping_add(1);
        }
        Indentation::decrease(&raw mut indentation);
        MultiLineStringBuilder::set_current_line_bytecode_offset((*this).out, (*this).wire_bytes.length() as u32);
        shl(wasm_disassembler_impl::shl((*this).out as *mut StringBuilder, indentation), c")".as_ptr()); // End of the module.
        MultiLineStringBuilder::next_line((*this).out, 0);
    }

    pub unsafe fn print_import_name(this: *mut Self, import: *const WasmImport) {
        shl((*this).out as *mut StringBuilder, c" (import \"".as_ptr());
        Self::print_string(this, (*import).module_name);
        shl((*this).out as *mut StringBuilder, c"\" \"".as_ptr());
        Self::print_string(this, (*import).field_name);
        shl((*this).out as *mut StringBuilder, c"\")".as_ptr());
    }

    pub unsafe fn print_export_name(this: *mut Self, kind: ImportExportKindCode, index: u32) {
        for ex in rt::each(
            vector::<WasmExport, allocator<WasmExport>>::begin(&raw const (*(*this).module).export_table).__i,
            vector::<WasmExport, allocator<WasmExport>>::end(&raw const (*(*this).module).export_table).__i,
        ) {
            if (*ex).kind != kind || (*ex).index != index {
                continue;
            }
            shl((*this).out as *mut StringBuilder, c" (export \"".as_ptr());
            Self::print_string_as_json(this, (*ex).name);
            shl((*this).out as *mut StringBuilder, c"\")".as_ptr());
        }
    }

    pub unsafe fn print_mutable_type(this: *mut Self, mutability: bool, type_: ValueType) {
        if mutability {
            shl((*this).out as *mut StringBuilder, c"(mut ".as_ptr());
        }
        NamesProvider::print_value_type((*this).names, (*this).out as *mut StringBuilder, type_);
        if mutability {
            shl((*this).out as *mut StringBuilder, c")".as_ptr());
        }
    }

    pub unsafe fn print_table(this: *mut Self, table: *const WasmTable) {
        if *SharedFlag::to_bool(&raw const (*table).shared) {
            shl((*this).out as *mut StringBuilder, c" shared".as_ptr());
        }
        shl(shl_u32(shl((*this).out as *mut StringBuilder, c" ".as_ptr()), (*table).initial_size), c" ".as_ptr());
        if (*table).has_maximum_size {
            shl(shl_usize((*this).out as *mut StringBuilder, (*table).maximum_size), c" ".as_ptr());
        }
        NamesProvider::print_value_type((*this).names, (*this).out as *mut StringBuilder, (*table).type_);
    }

    pub unsafe fn print_memory(this: *mut Self, memory: *const WasmMemory) {
        shl_u32(shl((*this).out as *mut StringBuilder, c" ".as_ptr()), (*memory).initial_pages);
        if (*memory).has_maximum_pages {
            shl_usize(shl((*this).out as *mut StringBuilder, c" ".as_ptr()), (*memory).maximum_pages);
        }
        if *SharedFlag::to_bool(&raw const (*memory).is_shared) {
            shl((*this).out as *mut StringBuilder, c" shared".as_ptr());
        }
    }

    pub unsafe fn print_global(this: *mut Self, global: *const WasmGlobal) {
        shl((*this).out as *mut StringBuilder, c" ".as_ptr());
        if *SharedFlag::to_bool(&raw const (*global).shared) {
            shl((*this).out as *mut StringBuilder, c"shared ".as_ptr());
        }
        Self::print_mutable_type(this, (*global).mutability, (*global).type_);
    }

    pub unsafe fn print_init_expression(this: *mut Self, init: *const ConstantExpression, expected_type: ValueType) {
        match (*init).kind() {
            ConstantExpressionKind::Empty => {}
            ConstantExpressionKind::I32Const => {
                shl(
                    shl_i32(shl((*this).out as *mut StringBuilder, c" (i32.const ".as_ptr()), (*init).i32_value()),
                    c")".as_ptr(),
                );
            }
            ConstantExpressionKind::RefNull => {
                shl((*this).out as *mut StringBuilder, c" (ref.null ".as_ptr());
                NamesProvider::print_heap_type((*this).names, (*this).out as *mut StringBuilder, (*init).type_());
                shl((*this).out as *mut StringBuilder, c")".as_ptr());
            }
            ConstantExpressionKind::RefFunc => {
                shl((*this).out as *mut StringBuilder, c" (ref.func ".as_ptr());
                NamesProvider::print_function_name(
                    (*this).names,
                    (*this).out as *mut StringBuilder,
                    (*init).index(),
                    FunctionNamesBehavior::DevTools,
                    IndexAsComment::DontPrintIndex,
                );
                shl((*this).out as *mut StringBuilder, c")".as_ptr());
            }
            ConstantExpressionKind::WireBytesRef => {
                let ref_ = ConstantExpression::wire_bytes_ref(init);
                let start = (*this).start.offset(ref_.offset() as isize);
                let end = (*this).start.offset(ref_.end_offset() as isize);
                let mut sig = rt::room!(FixedSizeSignature<ValueType, 1, 0, 1>);
                FixedSizeSignature0::<ValueType>::returns(&raw mut sig, expected_type);
                let mut detected = WasmDetectedFeatures::new();
                rt::object!(
                    d = FunctionBodyDisassembler::construct(
                        &raw mut (*this).zone,
                        (*this).module,
                        0,
                        &raw mut detected,
                        &raw mut sig as *const FunctionSig,
                        start,
                        end,
                        ref_.offset(),
                        (*this).wire_bytes,
                        (*this).names
                    )
                );
                FunctionBodyDisassembler::decode_global_initializer(d, (*this).out as *mut StringBuilder);
            }
        }
    }

    pub unsafe fn print_tag_signature(this: *mut Self, sig: *const FunctionSig) {
        let mut i: u32 = 0;
        while (i as usize) < FunctionSig::parameter_count(sig) {
            shl((*this).out as *mut StringBuilder, c" (param ".as_ptr());
            NamesProvider::print_value_type(
                (*this).names,
                (*this).out as *mut StringBuilder,
                FunctionSig::get_param(sig, i as usize),
            );
            shl((*this).out as *mut StringBuilder, c")".as_ptr());
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn print_string(this: *mut Self, ref_: WireBytesRef) {
        print_string_raw(
            (*this).out as *mut StringBuilder,
            (*this).start.offset(ref_.offset() as isize),
            (*this).start.offset(ref_.end_offset() as isize),
        );
    }

    /// This mimics legacy wasmparser behavior. It might be a questionable choice,
    /// but we'll follow suit for now.
    pub unsafe fn print_string_as_json(this: *mut Self, ref_: WireBytesRef) {
        print_string_as_json((*this).out as *mut StringBuilder, (*this).start, ref_);
    }
}

pub unsafe fn print_string_as_json(out: *mut StringBuilder, start: *const u8, ref_: WireBytesRef) {
    let mut ptr = start.offset(ref_.offset() as isize);
    while ptr < start.offset(ref_.end_offset() as isize) {
        let b = *ptr;
        if b <= 34 {
            match b {
                // clang-format off
                8 => {
                    shl(out, c"\\b".as_ptr());
                }
                b'\t' => {
                    shl(out, c"\\t".as_ptr());
                }
                b'\n' => {
                    shl(out, c"\\n".as_ptr());
                }
                12 => {
                    shl(out, c"\\f".as_ptr());
                }
                b'\r' => {
                    shl(out, c"\\r".as_ptr());
                }
                b' ' => {
                    shl_i8(out, b' ' as i8);
                }
                b'!' => {
                    shl_i8(out, b'!' as i8);
                }
                b'"' => {
                    shl(out, c"\\\"".as_ptr());
                }
                // clang-format on
                _ => {
                    shl_i8(
                        shl_i8(
                            shl(out, c"\\u00".as_ptr()),
                            *(HEX_CHARS.p() as *const i8).offset((b as i32 >> 4) as isize),
                        ),
                        *(HEX_CHARS.p() as *const i8).offset((b & 0xF) as isize),
                    );
                }
            }
        } else if b != 127 && b != 92 {
            shl_i8(out, b as i8);
        } else if b == 92 {
            shl(out, c"\\\\".as_ptr());
        } else {
            shl(out, c"\\x7F".as_ptr());
        }
        ptr = ptr.add(1);
    }
}

impl ModuleDisassembler {
    pub unsafe fn line_break_or_space(
        this: *mut Self,
        break_lines: bool,
        mut indentation: Indentation,
        byte_offset: u32,
    ) {
        if break_lines {
            MultiLineStringBuilder::next_line((*this).out, byte_offset);
            wasm_disassembler_impl::shl((*this).out as *mut StringBuilder, Indentation::extra(&raw mut indentation, 2));
        } else {
            shl((*this).out as *mut StringBuilder, c" ".as_ptr());
        }
    }
}
