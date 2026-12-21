// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-disassembler.cc

use crate::lib::iomanip::{print___iom_t5, setprecision_2};
use crate::lib::math::{isinf, isinf_f64, isnan, isnan_f64};
use crate::lib::memory::{allocator, default_delete, shared_ptr, unique_ptr};
use crate::lib::ostream::ostream;
use crate::lib::sstream::ostringstream;
use crate::lib::string::string;
use crate::lib::utility::pair;
use crate::lib::vector::vector;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::bit_cast;
use crate::src::base::vector::{Vector, vector_of_with_size};
use crate::src::codegen::atomic_memory_order::atomic_memory_order;
use crate::src::codegen::machine_type::{MachineType, element_size_log2_of};
use crate::src::codegen::signature::{FixedSizeSignature, FixedSizeSignature0, FunctionSig};
use crate::src::copies::lib::memory::make_unique_offsets_provider;
use crate::src::copies::lib::vector::VectorBool;
use crate::src::debug::debug_interface::DisassemblyCollector;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::numbers::conversions::double_to_string_view;
use crate::src::wasm::wasm_disassembler_impl;
use crate::src::wasm::constant_expression::{ConstantExpression, ConstantExpressionKind};
use crate::src::wasm::decoder::{FullValidationTag, NO_TRACE};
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
use crate::src::wasm::string_builder_multiline::{LabelInfo, MultiLineStringBuilder};
use crate::src::wasm::value_type::{ModuleTypeIndex, NO_SUPER_TYPE, TypeIndex, ValueType, WASM_I32, WASM_I64};
use crate::src::wasm::wasm_constants::{
    CATCH, CATCH_ALL, CATCH_ALL_REF, CATCH_REF, CatchKind, EXTERNAL_EXACT_FUNCTION, EXTERNAL_FUNCTION, EXTERNAL_GLOBAL,
    EXTERNAL_MEMORY, EXTERNAL_TABLE, EXTERNAL_TAG, ImportExportKindCode, ON_SUSPEND,
};
use crate::src::wasm::wasm_disassembler_impl::{
    FunctionBodyDisassembler, FunctionHeader, INDICES_AS_COMMENTS, Indentation, ModuleDisassembler, OffsetsProvider,
    SKIP_DATA_SEGMENT_NAMES, SKIP_FUNCTION_TYPES_IN_TYPE_SECTION, allocate_offsets_provider, shl_module_type_index,
    shl_usize,
};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{
    ModuleWireBytes, TypeDefinition, WasmElemSegmentStatus, WasmGlobal, WasmImport, WasmMemory, WasmModule, WasmTable,
    WireBytesRef,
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
use rt::{Place as _, Ptr, Text as _};

//
// Public interface.

pub unsafe fn disassemble_wasm_module(
    module: Ptr<WasmModule>,
    wire_bytes: ModuleWireBytes,
    names: Ptr<NamesProvider>,
    collector: Ptr<DisassemblyCollector>,
    function_body_offsets: Ptr<vector<i32, allocator<i32>>>,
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
    md.print_module(Indentation::new(0, 2), V8_FLAGS.wasm_disassembly_max_mb.to_value());
    out.to_disassembly_collector(collector);
}

pub unsafe fn disassemble(
    wire_bytes: Vector<u8>,
    collector: Ptr<DisassemblyCollector>,
    function_body_offsets: Ptr<vector<i32, allocator<i32>>>,
) {
    rt::scoped!(unique_ptr<OffsetsProvider, default_delete<OffsetsProvider>>, offsets = allocate_offsets_provider());
    rt::object!(
        Result<shared_ptr<WasmModule>>,
        result = decode_wasm_module_for_disassembler(wire_bytes, offsets.get().cast())
    );
    rt::object!(out = MultiLineStringBuilder::construct());
    rt::object!(allocator = AccountingAllocator::construct());
    if result.failed() {
        rt::scoped!(WasmError, error = WasmError::new_copy(result.error()));
        shl_u32(
            shl(shl_string(shl(out.cast(), c"Decoding error: ".p()), error.message()), c" at offset ".p()),
            error.offset(),
        );
        out.to_disassembly_collector(collector);
        return;
    }
    let module = result.value().get();
    rt::object!(names = NamesProvider::construct(module, wire_bytes));
    let module_bytes = ModuleWireBytes::new(wire_bytes);
    rt::object!(
        md = ModuleDisassembler::construct(
            out,
            module,
            names,
            module_bytes,
            allocator,
            unique_ptr::new_move(offsets.p()),
            function_body_offsets
        )
    );
    md.print_module(Indentation::new(0, 2), V8_FLAGS.wasm_disassembly_max_mb.to_value());
    out.to_disassembly_collector(collector);
}

impl MultiLineStringBuilder {
    /// Note: implemented in wasm-disassembler.cc (which is also the only user).
    pub unsafe fn to_disassembly_collector(&self, collector: Ptr<DisassemblyCollector>) {
        if self.length() != 0 {
            self.next_line(0); // Finalize last line.
        }
        collector.reserve_line_count(self.lines.size());
        for l in rt::each(self.lines.begin_mut().__i, self.lines.end_mut().__i) {
            // Don't include trailing '\n'.
            collector.add_line(l.data, l.len.wrapping_sub(1), l.bytecode_offset);
        }
    }
}

pub unsafe fn disassemble_function_impl(
    module: Ptr<WasmModule>,
    func_index: i32,
    function_body: Vector<u8>,
    module_bytes: ModuleWireBytes,
    names: Ptr<NamesProvider>,
    os: Ptr<ostream>,
    offsets: Ptr<vector<u32, allocator<u32>>>,
) {
    rt::object!(sb = MultiLineStringBuilder::construct());
    let func = module.functions.index(func_index as usize);
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(zone = Zone::construct(allocator, c"Wasm disassembler".p()));
    let mut detected = WasmDetectedFeatures::new();
    rt::object!(
        d = FunctionBodyDisassembler::construct(
            zone,
            module,
            func_index as u32,
            detected.p(),
            func.sig,
            function_body.begin(),
            function_body.end(),
            func.code.offset(),
            module_bytes,
            names
        )
    );
    d.decode_as_wat(sb, Indentation::new(0, 2), FunctionHeader::PrintHeader, Ptr::null());
    let print_offsets = false;
    sb.write_to(os, print_offsets, offsets);
}

/// Prefer this version if you have the required inputs.
pub unsafe fn disassemble_function(
    module: Ptr<WasmModule>,
    func_index: i32,
    wire_bytes: Vector<u8>,
    names: Ptr<NamesProvider>,
    os: Ptr<ostream>,
) {
    // DCHECK(func_index < static_cast<int>(module->functions.size()) && func_index >=
    //     static_cast<int>(module->num_imported_functions));
    let module_bytes = ModuleWireBytes::new(wire_bytes);
    let code = module_bytes.get_function_bytes(module.functions.index(func_index as usize));
    let collect_offsets: Ptr<vector<u32, allocator<u32>>> = Ptr::null();
    disassemble_function_impl(module, func_index, code, module_bytes, names, os, collect_offsets);
}

/// Use this version when you don't have ModuleWireBytes or a NamesProvider,
/// i.e. during streaming compilation.
pub unsafe fn disassemble_function_u8(
    module: Ptr<WasmModule>,
    func_index: i32,
    function_body: Vector<u8>,
    maybe_wire_bytes: Vector<u8>,
    function_body_offset: u32,
    os: Ptr<ostream>,
    offsets: Ptr<vector<u32, allocator<u32>>>,
) {
    // DCHECK(func_index < static_cast<int>(module->functions.size()) && func_index >=
    //     static_cast<int>(module->num_imported_functions));
    rt::object!(fake_names = NamesProvider::construct(module, maybe_wire_bytes));
    disassemble_function_impl(
        module,
        func_index,
        function_body,
        ModuleWireBytes::with_start(Ptr::null(), Ptr::null()),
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
    out: Ptr<StringBuilder>,
    sig: Ptr<FunctionSig>,
    func_index: u32,
    names: Ptr<NamesProvider>,
    param_names: bool,
    indices_as_comments: IndexAsComment,
) {
    if param_names {
        let mut i: u32 = 0;
        while (i as usize) < sig.parameter_count() {
            shl(out, c" (param ".p());
            names.print_local_name(out, func_index, i, indices_as_comments);
            shl_i8(out, b' ' as i8);
            names.print_value_type(out, sig.get_param(i as usize));
            shl(out, c")".p());
            i = i.wrapping_add(1);
        }
    } else if sig.parameter_count() > 0 {
        shl(out, c" (param".p());
        let mut i: u32 = 0;
        while (i as usize) < sig.parameter_count() {
            shl(out, c" ".p());
            names.print_value_type(out, sig.get_param(i as usize));
            i = i.wrapping_add(1);
        }
        shl(out, c")".p());
    }
    let mut i: usize = 0;
    while i < sig.return_count() {
        shl(out, c" (result ".p());
        names.print_value_type(out, sig.get_return(i));
        shl(out, c")".p());
        i += 1;
    }
}

pub unsafe fn print_string_raw(out: Ptr<StringBuilder>, start: Ptr<u8>, end: Ptr<u8>) {
    let mut ptr = start;
    while ptr < end {
        let b = *ptr;
        if b < 32 || b >= 127 || b == b'"' || b == 92 {
            shl_i8(
                shl_i8(shl_i8(out, 92), *HEX_CHARS.p().cast::<i8>().offset((b as i32 >> 4) as isize)),
                *HEX_CHARS.p().cast::<i8>().offset((b & 0xF) as isize),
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
        &self,
        out: Ptr<MultiLineStringBuilder>,
        indentation: Indentation,
        include_header: FunctionHeader,
        first_instruction_offset: Ptr<u32>,
    ) {
        self.m().out = out;
        let base_indentation = indentation.current();
        // Print header.
        if matches!(include_header, FunctionHeader::PrintHeader) {
            shl(wasm_disassembler_impl::shl(out.cast(), indentation), c"(func ".p());
            self.names.print_function_name(
                out.cast(),
                self.func_index,
                FunctionNamesBehavior::DevTools,
                IndexAsComment::DontPrintIndex,
            );
            print_signature_one_line(out.cast(), self.sig, self.func_index, self.names, true, INDICES_AS_COMMENTS);
            out.next_line(self.pc_offset());
        } else {
            out.set_current_line_bytecode_offset(self.pc_offset());
        }
        indentation.increase();
        // Decode and print locals.
        let locals_length = self.decode_locals(self.pc);
        if self.failed() {
            // TODO(jkummerow): Improve error handling.
            shl_i8(shl_string(shl(out.cast(), c"Failed to decode locals: ".p()), self.error().message()), b'\n' as i8);
            return;
        }
        let mut i = self.sig.parameter_count() as u32;
        while i < self.num_locals {
            shl(wasm_disassembler_impl::shl(out.cast(), indentation), c"(local ".p());
            self.names.print_local_name(out.cast(), self.func_index, i, IndexAsComment::DontPrintIndex);
            shl(out.cast(), c" ".p());
            self.names.print_value_type(out.cast(), self.local_type(i));
            shl(out.cast(), c")".p());
            out.next_line(self.pc_offset());
            i += 1;
        }
        self.consume_bytes(locals_length, c"skip".p());
        out.set_current_line_bytecode_offset(self.pc_offset());
        if !first_instruction_offset.is_null() {
            *first_instruction_offset.m() = self.pc_offset();
        }
        // Main loop.
        while self.pc < self.end && self.ok() {
            let opcode = self.get_opcode();
            self.m().current_opcode = opcode; // Some immediates need to know this.
            // Deal with indentation.
            if opcode == EXPR_END
                || opcode == EXPR_ELSE
                || opcode == EXPR_CATCH
                || opcode == EXPR_CATCH_ALL
                || opcode == EXPR_DELEGATE
            {
                if indentation.current() >= base_indentation {
                    indentation.decrease();
                }
            }
            wasm_disassembler_impl::shl(out.cast(), indentation);
            if opcode == EXPR_ELSE
                || opcode == EXPR_CATCH
                || opcode == EXPR_CATCH_ALL
                || opcode == EXPR_BLOCK
                || opcode == EXPR_IF
                || opcode == EXPR_LOOP
                || opcode == EXPR_TRY
                || opcode == EXPR_TRY_TABLE
            {
                indentation.increase();
            }
            // Print the opcode and its immediates.
            if opcode == EXPR_END {
                if indentation.current() < base_indentation {
                    shl(out.cast(), c";; Unexpected end byte".p());
                } else if indentation.current() == base_indentation {
                    shl(out.cast(), c")".p()); // End of the function.
                } else {
                    shl(out.cast(), c"end".p());
                    let label = self.label_stack.back_mut();
                    if !label.start.is_null() {
                        shl(out.cast(), c" ".p());
                        out.write_2(label.start, label.length);
                    }
                    self.label_stack.pop_back();
                }
            } else {
                shl(out.cast(), WasmOpcodes::opcode_name(opcode));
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
                let label = LabelInfo::new(out.line_number(), out.length(), {
                    let v = self.label_occurrence_index;
                    self.m().label_occurrence_index = v.wrapping_add(1);
                    v
                });
                let v = self.print_immediates_and_get_length(out.cast());
                self.m().pc = self.pc.offset(v as isize);
                self.label_stack.push_back_copy_3(label.p());
            } else {
                let v = self.print_immediates_and_get_length(out.cast());
                self.m().pc = self.pc.offset(v as isize);
            }
            out.next_line(self.pc_offset());
        }
        if self.pc != self.end {
            // TODO(jkummerow): Improve error handling.
            shl(out.cast(), c"Beyond end of code".p());
        }
    }

    pub unsafe fn decode_global_initializer(&self, out: Ptr<StringBuilder>) {
        while self.pc < self.end {
            let opcode = self.get_opcode();
            self.m().current_opcode = opcode; // Some immediates need to know this.
            // Don't print the final "end".
            if opcode == EXPR_END && self.pc.add(1) == self.end {
                break;
            }
            shl(shl(out, c" (".p()), WasmOpcodes::opcode_name(opcode));
            let length = self.print_immediates_and_get_length(out);
            shl(out, c")".p());
            self.m().pc = self.pc.offset(length as isize);
        }
    }

    pub unsafe fn get_opcode(&self) -> WasmOpcode {
        let opcode = *self.pc as WasmOpcode;
        if !WasmOpcodes::is_prefix_opcode(opcode) {
            return opcode;
        }
        self.read_prefixed_opcode_full_validation_tag(self.pc).first
    }

    pub unsafe fn print_hex_number(&self, out: Ptr<StringBuilder>, mut number: usize) {
        let buffer_size: usize = size_of::<usize>() * 2 + 2; // +2 for "0x".
        rt::local!(buffer, [i8; size_of::<usize>() * 2 + 2]);
        let end = buffer.cast::<i8>().add(buffer_size);
        let mut ptr = end;
        loop {
            ptr = ptr.sub(1);
            *ptr.m() = *HEX_CHARS.p().cast::<i8>().add(number & 0xF);
            number >>= 4;
            if number <= 0 {
                break;
            }
        }
        ptr = ptr.sub(1);
        *ptr.m() = b'x' as i8;
        ptr = ptr.sub(1);
        *ptr.m() = b'0' as i8;
        let length = rt::ptr_diff(end, ptr) as usize;
        let output = out.allocate(length);
        rt::memcpy(output.cast::<rt::c_void>(), ptr.cast::<rt::c_void>(), length);
    }
}

//
// ImmediatesPrinter.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImmediatesPrinter {
    pub out: Ptr<StringBuilder>,
    pub owner: Ptr<FunctionBodyDisassembler>,
}

impl ImmediatesPrinter {
    #[inline]
    pub unsafe fn new(out: Ptr<StringBuilder>, owner: Ptr<FunctionBodyDisassembler>) -> Self { Self { out, owner } }

    #[inline]
    pub unsafe fn print_depth_as_label(&self, imm_depth: i32) {
        shl(self.out, c" ".p());
        let label_start_position = self.out.length();
        let mut depth = imm_depth;
        if self.owner.current_opcode == EXPR_DELEGATE {
            depth = depth.wrapping_add(1);
        }
        // Be robust: if the module is invalid, print what we got.
        if depth < 0 || depth >= self.owner.label_stack.size() as i32 {
            shl_i32(self.out, imm_depth);
            return;
        }
        // If the label's name has already been determined and backpatched, just
        // copy it here.
        let label_info = self.owner.label_info(depth);
        if !label_info.start.is_null() {
            self.out.write_2(label_info.start, label_info.length);
            return;
        }
        // Determine the label's name and backpatch the line that opened the block.
        self.names().print_label_name(self.out, self.owner.func_index, label_info.name_section_index, {
            let v = self.owner.label_generation_index;
            self.owner.m().label_generation_index = v.wrapping_add(1);
            v
        });
        label_info.m().length = self.out.length().wrapping_sub(label_start_position);
        self.owner.out.patch_label(label_info, self.out.start().add(label_start_position));
    }

    #[inline]
    pub unsafe fn print_signature(&self, sig_index: ModuleTypeIndex) {
        if self.owner.module.has_signature(sig_index) {
            let sig = self.owner.module.signature(sig_index);
            // ignored
            print_signature_one_line(self.out, sig, 0, self.names(), false, IndexAsComment::DontPrintIndex);
        } else {
            shl(shl_module_type_index(shl(self.out, c" (signature: ".p()), sig_index), c" INVALID)".p());
        }
    }

    #[inline]
    pub unsafe fn block_type(&self, imm: Ptr<BlockTypeImmediate>) {
        if imm.sig.all().begin().is_null() {
            self.print_signature(imm.sig_index);
        } else {
            // ignored
            print_signature_one_line(self.out, imm.sig.p(), 0, self.names(), false, IndexAsComment::DontPrintIndex);
        }
    }

    #[inline]
    pub unsafe fn heap_type(&self, imm: Ptr<HeapTypeImmediate>) {
        shl(self.out, c" ".p());
        self.names().print_heap_type(self.out, imm.type_);
        if imm.type_.has_index() {
            self.use_type(imm.type_.ref_index());
        }
    }

    #[inline]
    pub unsafe fn value_type(&self, type_: ValueType) {
        shl(self.out, c" ".p());
        self.names().print_value_type(self.out, type_);
        if type_.has_index() {
            self.use_type(type_.ref_index());
        }
    }

    #[inline]
    pub unsafe fn branch_depth(&self, imm: BranchDepthImmediate) { self.print_depth_as_label(imm.depth as i32); }

    #[inline]
    pub unsafe fn branch_table(&self, imm: Ptr<BranchTableImmediate>) {
        let mut pc = imm.table;
        let mut i: u32 = 0;
        while i <= imm.table_count {
            let pair { first: target, second: length } =
                self.owner.read_u32v::<FullValidationTag, Ptr<i8>>(pc, c"LEB32".p());
            self.print_depth_as_label(target as i32);
            pc = pc.offset(length as isize);
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn catch_kind_to_string(&self, kind: CatchKind) -> Ptr<i8> {
        match kind {
            CATCH => c"catch".p(),
            CATCH_REF => c"catch_ref".p(),
            CATCH_ALL => c"catch_all".p(),
            CATCH_ALL_REF => c"catch_all_ref".p(),
            _ => c"<invalid>".p(),
        }
    }

    #[inline]
    pub unsafe fn try_table(&self, imm: Ptr<BranchTableImmediate>) {
        let mut pc = imm.table;
        let mut i: u32 = 0;
        while i < imm.table_count {
            let kind = self.owner.read_u8::<FullValidationTag, Ptr<i8>>(pc, c"expected 1 byte".p());
            pc = pc.add(1);
            shl(shl(self.out, c" ".p()), self.catch_kind_to_string(kind));
            if kind == CATCH || kind == CATCH_REF {
                let pair { first: tag, second: length } =
                    self.owner.read_u32v::<FullValidationTag, Ptr<i8>>(pc, c"LEB32".p());
                shl(self.out, c" ".p());
                self.names().print_tag_name(self.out, tag, IndexAsComment::DontPrintIndex);
                pc = pc.offset(length as isize);
            }
            let pair { first: target, second: length } =
                self.owner.read_u32v::<FullValidationTag, Ptr<i8>>(pc, c"LEB32".p());
            self.print_depth_as_label(target as i32);
            pc = pc.offset(length as isize);
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn effect_handler_table(&self, imm: Ptr<EffectHandlerTableImmediate>) {
        let mut pc = imm.table;
        let mut i: u32 = 0;
        while i < imm.table_count {
            let kind = self.owner.read_u8::<FullValidationTag, Ptr<i8>>(pc, c"expected 1 byte".p());
            pc = pc.add(1);
            let pair { first: tag, second: length } =
                self.owner.read_u32v::<FullValidationTag, Ptr<i8>>(pc, c"LEB32".p());
            shl(self.out, c"(on ".p());
            self.names().print_tag_name(self.out, tag, IndexAsComment::DontPrintIndex);
            shl(self.out, c" ".p());
            pc = pc.offset(length as isize);
            if kind == ON_SUSPEND {
                let pair { first: target, second: tlen } =
                    self.owner.read_u32v::<FullValidationTag, Ptr<i8>>(pc, c"LEB32".p());
                self.print_depth_as_label(target as i32);
                pc = pc.offset(tlen as isize);
                shl(self.out, c")".p());
            } else {
                shl(self.out, c" switch)".p());
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn call_indirect(&self, imm: Ptr<CallIndirectImmediate>) {
        self.print_signature(imm.sig_imm.index);
        if imm.table_imm.index != 0 {
            self.table_index(imm.table_imm.p());
        }
    }

    #[inline]
    pub unsafe fn select_type(&self, imm: Ptr<SelectTypeImmediate>) {
        shl(self.out, c" ".p());
        self.names().print_value_type(self.out, imm.type_);
    }

    #[inline]
    pub unsafe fn memory_access(&self, imm: Ptr<MemoryAccessImmediate>) {
        if imm.mem_index != 0 {
            shl(self.out, c" ".p());
            self.names().print_memory_name(self.out, imm.mem_index, IndexAsComment::DontPrintIndex);
        }
        if WasmOpcodes::extract_prefix(self.owner.current_opcode) as i32 == ATOMIC_PREFIX as i32 {
            match imm.memory_order {
                atomic_memory_order::ACQ_REL => {
                    shl(self.out, c" acqrel".p());
                }
                atomic_memory_order::SEQ_CST => {
                    // This is the default. Skip printing it, so that existing operations
                    // are disassembled in the same way as before.
                }
                _ => {
                    shl_i8(shl_i32(shl(self.out, c" INVALID(".p()), imm.memory_order as i32), b')' as i8);
                }
            }
        }
        if imm.offset != 0 {
            shl_usize(shl(self.out, c" offset=".p()), imm.offset);
        }
        if imm.alignment != get_default_alignment(self.owner.current_opcode) {
            shl_u32(shl(self.out, c" align=".p()), 1u32.wrapping_shl(imm.alignment));
        }
    }

    #[inline]
    pub unsafe fn memory_order(&self, memory_order: Ptr<MemoryOrderImmediate>) {
        match memory_order.order {
            atomic_memory_order::ACQ_REL => {
                shl(self.out, c" acqrel".p());
                return;
            }
            atomic_memory_order::SEQ_CST => {
                shl(self.out, c" seqcst".p());
                return;
            }
            _ => {}
        }
        shl_i8(shl_i32(shl(self.out, c" INVALID(".p()), memory_order.order as i32), b')' as i8);
    }

    #[inline]
    pub unsafe fn simd_lane(&self, imm: Ptr<SimdLaneImmediate>) { shl_u32(shl(self.out, c" ".p()), imm.lane as u32); }

    #[inline]
    pub unsafe fn field(&self, imm: Ptr<FieldImmediate>) {
        self.type_index(imm.struct_imm.base.p());
        shl(self.out, c" ".p());
        self.names().print_field_name(
            self.out,
            imm.struct_imm.index.index,
            imm.field_imm.index,
            IndexAsComment::DontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn length(&self, imm: Ptr<IndexImmediate>) {
        shl_u32(shl(self.out, c" ".p()), imm.index); // --
    }

    #[inline]
    pub unsafe fn tag_index(&self, imm: Ptr<TagIndexImmediate>) {
        shl(self.out, c" ".p());
        self.names().print_tag_name(self.out, imm.index, IndexAsComment::DontPrintIndex);
    }

    #[inline]
    pub unsafe fn function_index(&self, imm: Ptr<IndexImmediate>) {
        shl(self.out, c" ".p());
        self.names().print_function_name(
            self.out,
            imm.index,
            FunctionNamesBehavior::DevTools,
            IndexAsComment::DontPrintIndex,
        );
    }

    #[inline]
    pub unsafe fn type_index(&self, imm: Ptr<TypeIndexImmediate>) {
        shl(self.out, c" ".p());
        self.names().print_type_name(self.out, imm.index, IndexAsComment::DontPrintIndex);
        self.use_type(imm.index);
    }

    #[inline]
    pub unsafe fn local_index(&self, imm: Ptr<IndexImmediate>) {
        shl(self.out, c" ".p());
        self.names().print_local_name(self.out, self.func_index(), imm.index, IndexAsComment::DontPrintIndex);
    }

    #[inline]
    pub unsafe fn global_index(&self, imm: Ptr<IndexImmediate>) {
        shl(self.out, c" ".p());
        self.names().print_global_name(self.out, imm.index, IndexAsComment::DontPrintIndex);
    }

    #[inline]
    pub unsafe fn table_index(&self, imm: Ptr<TableIndexImmediate>) {
        shl(self.out, c" ".p());
        self.names().print_table_name(self.out, imm.index, IndexAsComment::DontPrintIndex);
    }

    #[inline]
    pub unsafe fn memory_index(&self, imm: Ptr<MemoryIndexImmediate>) {
        if imm.index == 0 {
            return;
        }
        shl(self.out, c" ".p());
        self.names().print_memory_name(self.out, imm.index, IndexAsComment::DontPrintIndex);
    }

    #[inline]
    pub unsafe fn data_segment_index(&self, imm: Ptr<IndexImmediate>) {
        if SKIP_DATA_SEGMENT_NAMES {
            shl_u32(shl(self.out, c" ".p()), imm.index);
        } else {
            shl(self.out, c" ".p());
            self.names().print_data_segment_name(self.out, imm.index, IndexAsComment::DontPrintIndex);
        }
    }

    #[inline]
    pub unsafe fn elem_segment_index(&self, imm: Ptr<IndexImmediate>) {
        shl(self.out, c" ".p());
        self.names().print_element_segment_name(self.out, imm.index, IndexAsComment::DontPrintIndex);
    }

    #[inline]
    pub unsafe fn i32_const(&self, imm: Ptr<ImmI32Immediate>) {
        shl_i32(shl(self.out, c" ".p()), imm.value); // --
    }

    #[inline]
    pub unsafe fn i64_const(&self, imm: Ptr<ImmI64Immediate>) {
        if imm.value >= 0 {
            shl_usize(shl(self.out, c" ".p()), imm.value as usize);
        } else {
            shl_usize(shl(self.out, c" -".p()), (!(imm.value as usize)).wrapping_add(1));
        }
    }

    #[inline]
    pub unsafe fn f32_const(&self, imm: ImmF32Immediate) {
        let f = imm.value;
        if f == 0.0 {
            shl(self.out, if 1.0 / f < 0.0 { c" -0.0".p() } else { c" 0.0".p() });
        } else if isinf(f) {
            shl(self.out, if f > 0.0 { c" inf".p() } else { c" -inf".p() });
        } else if isnan(f) {
            let bits = bit_cast::<u32, _>(f.p());
            let payload = bits & 0x7F_FFFF;
            let signbit = bits >> 31;
            if payload == 0x40_0000 {
                shl(self.out, if signbit == 1 { c" -nan".p() } else { c" nan".p() });
            } else {
                shl(
                    self.out,
                    (if signbit == 1 {
                        Ptr::new(rt::literal(b" -nan:\0"))
                    } else {
                        Ptr::new(rt::literal(b" +nan:\0"))
                    })
                    .cast(),
                );
                self.owner.print_hex_number(self.out, payload as usize);
            }
        } else {
            rt::object!(o = ostringstream::construct());
            // TODO(dlehmann): Change to `std::format` (C++20) or to `std::to_chars`
            // (C++17) once available, so that `0.1` isn't printed as `0.100000001`
            // any more.
            print___iom_t5(o.cast(), setprecision_2(9)).shl_f32(f);
            let a = shl(self.out, c" ".p());
            rt::object!(string, t = o.str());
            shl_string(a, t);
        }
    }

    #[inline]
    pub unsafe fn f64_const(&self, imm: ImmF64Immediate) {
        let d = imm.value;
        if d == 0.0 {
            shl(self.out, if 1.0 / d < 0.0 { c" -0.0".p() } else { c" 0.0".p() });
        } else if isinf_f64(d) {
            shl(self.out, if d > 0.0 { c" inf".p() } else { c" -inf".p() });
        } else if isnan_f64(d) {
            let bits = bit_cast::<usize, _>(d.p());
            let payload = bits & 0xF_FFFF_FFFF_FFFF;
            let signbit = bits >> 63;
            if payload == 0x8_0000_0000_0000 {
                shl(self.out, if signbit == 1 { c" -nan".p() } else { c" nan".p() });
            } else {
                shl(
                    self.out,
                    (if signbit == 1 {
                        Ptr::new(rt::literal(b" -nan:\0"))
                    } else {
                        Ptr::new(rt::literal(b" +nan:\0"))
                    })
                    .cast(),
                );
                self.owner.print_hex_number(self.out, payload);
            }
        } else {
            rt::local!(buffer, [i8; 100]);
            let str_ = double_to_string_view(d, vector_of_with_size(buffer.cast(), 100));
            shl_string_view(shl(self.out, c" ".p()), str_);
        }
    }

    #[inline]
    pub unsafe fn s128_const(&self, imm: Ptr<Simd128Immediate>) {
        if self.owner.current_opcode == EXPR_I8X16_SHUFFLE {
            for i in 0..16i32 {
                shl_u32(shl(self.out, c" ".p()), *imm.value.p().cast::<u8>().offset(i as isize) as u32);
            }
        } else {
            // DCHECK_EQ(owner->current_opcode, EXPR_S128_CONST);
            shl(self.out, c" i32x4".p());
            for i in 0..4i32 {
                shl(self.out, c" 0x".p());
                let mut j: i32 = 3;
                while j >= 0 {
                    // Little endian.
                    let b = *imm.value.p().cast::<u8>().offset((i * 4).wrapping_add(j) as isize);
                    shl_i8(self.out, *UPPER_HEX_CHARS.p().cast::<i8>().offset((b as i32 >> 4) as isize));
                    shl_i8(self.out, *UPPER_HEX_CHARS.p().cast::<i8>().offset((b & 0xF) as isize));
                    j -= 1;
                }
            }
        }
    }

    #[inline]
    pub unsafe fn string_const(&self, imm: Ptr<StringConstImmediate>) {
        if imm.index as usize >= self.owner.module.stringref_literals.size() {
            shl(shl_u32(shl(self.out, c" ".p()), imm.index), c" INVALID".p());
            return;
        }
        if self.owner.wire_bytes.start().is_null() {
            shl_u32(shl(self.out, c" ".p()), imm.index);
            return;
        }
        shl(self.out, c" \"".p());
        let lit = self.owner.module.stringref_literals.index(imm.index as usize);
        let start = self.owner.wire_bytes.start().offset(lit.source.offset() as isize);
        if lit.source.length() <= MAX_CHARS_PRINTED {
            let end = self.owner.wire_bytes.start().offset(lit.source.end_offset() as isize);
            print_string_raw(self.out, start, end);
        } else {
            let end = start.offset(MAX_CHARS_PRINTED as isize).sub(1);
            print_string_raw(self.out, start, end);
            shl(self.out, c"…".p());
        }
        shl_i8(self.out, b'"' as i8);
        if !matches!(INDICES_AS_COMMENTS, IndexAsComment::DontPrintIndex) {
            shl(shl_u32(shl(self.out, c" (;".p()), imm.index), c";)".p());
        }
    }

    #[inline]
    pub unsafe fn memory_init(&self, imm: Ptr<MemoryInitImmediate>) {
        self.data_segment_index(imm.data_segment.p());
        if imm.memory.index != 0 {
            shl_u32(shl(self.out, c" ".p()), imm.memory.index);
        }
    }

    #[inline]
    pub unsafe fn memory_copy(&self, imm: Ptr<MemoryCopyImmediate>) {
        if imm.memory_dst.index == 0 && imm.memory_src.index == 0 {
            return;
        }
        shl_u32(shl(self.out, c" ".p()), imm.memory_dst.index);
        shl_u32(shl(self.out, c" ".p()), imm.memory_src.index);
    }

    #[inline]
    pub unsafe fn table_init(&self, imm: Ptr<TableInitImmediate>) {
        if imm.table.index != 0 {
            self.table_index(imm.table.p());
        }
        self.elem_segment_index(imm.element_segment.p());
    }

    #[inline]
    pub unsafe fn table_copy(&self, imm: Ptr<TableCopyImmediate>) {
        if imm.table_dst.index == 0 && imm.table_src.index == 0 {
            return;
        }
        shl(self.out, c" ".p());
        self.names().print_table_name(self.out, imm.table_dst.index, IndexAsComment::DontPrintIndex);
        shl(self.out, c" ".p());
        self.names().print_table_name(self.out, imm.table_src.index, IndexAsComment::DontPrintIndex);
    }

    #[inline]
    pub unsafe fn array_copy(&self, dst: Ptr<TypeIndexImmediate>, src: Ptr<TypeIndexImmediate>) {
        shl(self.out, c" ".p());
        self.names().print_type_name(self.out, dst.index, IndexAsComment::DontPrintIndex);
        shl(self.out, c" ".p());
        self.names().print_type_name(self.out, src.index, IndexAsComment::DontPrintIndex);
        self.use_type(dst.index);
        self.use_type(src.index);
    }

    #[inline]
    pub unsafe fn use_type(&self, type_index: ModuleTypeIndex) {
        self.owner.used_types.insert_copy(type_index.index.p());
    }

    #[inline]
    pub unsafe fn names(&self) -> Ptr<NamesProvider> { self.owner.names }

    #[inline]
    pub unsafe fn func_index(&self) -> u32 { self.owner.func_index }
}

pub const MAX_CHARS_PRINTED: u32 = 40;

impl FunctionBodyDisassembler {
    pub unsafe fn print_immediates_and_get_length(&self, out: Ptr<StringBuilder>) -> u32 {
        let mut imm_printer = ImmediatesPrinter::new(out, self.p());
        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::opcode_length_full_validation_tag_immediates_printer(self.p().cast(), self.pc, imm_printer.p())
    }
}

impl OffsetsProvider {
    //
    // OffsetsProvider.

    pub unsafe fn collect_offsets(&self, module: Ptr<WasmModule>, wire_bytes: Vector<u8>) {
        self.m().num_imported_tables = module.num_imported_tables;
        self.m().num_imported_globals = module.num_imported_globals;
        self.m().num_imported_tags = module.num_imported_tags;
        self.type_offsets.reserve(module.types.size());
        self.import_offsets.reserve(module.import_table.size());
        self.table_offsets.reserve(module.tables.size().wrapping_sub(self.num_imported_tables as usize));
        self.tag_offsets.reserve(module.tags.size().wrapping_sub(self.num_imported_tags as usize));
        self.global_offsets.reserve(module.globals.size().wrapping_sub(self.num_imported_globals as usize));
        self.element_offsets.reserve(module.elem_segments.size());
        self.data_offsets.reserve(module.data_segments.size());
        self.recgroups.reserve(4); // We can't know, so this is just a guess.
        let mut unused_detected_features = WasmDetectedFeatures::new();
        rt::object!(
            decoder = ModuleDecoderImpl::construct(
                WasmEnabledFeatures::all(),
                wire_bytes,
                unused_detected_features.p(),
                self.p().cast()
            )
        );
        let no_verify_functions = false;
        rt::object!(Result<shared_ptr<WasmModule>>, t = decoder.decode_module(no_verify_functions));
    }
}

impl ModuleDisassembler {
    //
    // ModuleDisassembler.

    pub unsafe fn construct(
        &self,
        out: Ptr<MultiLineStringBuilder>,
        module: Ptr<WasmModule>,
        names: Ptr<NamesProvider>,
        wire_bytes: ModuleWireBytes,
        allocator: Ptr<AccountingAllocator>,
        mut offsets_provider: unique_ptr<OffsetsProvider, default_delete<OffsetsProvider>>,
        function_body_offsets: Ptr<vector<i32, allocator<i32>>>,
    ) {
        let _offsets_provider = rt::guard(offsets_provider.p());
        self.m().out = out;
        self.m().module = module;
        self.m().names = names;
        self.m().wire_bytes = wire_bytes;
        self.m().start = self.wire_bytes.start();
        self.zone.construct(allocator, c"disassembler zone".p());
        self.m().offsets =
            unique_ptr::<OffsetsProvider, default_delete<OffsetsProvider>>::with_ptr(offsets_provider.release());
        self.m().function_body_offsets = function_body_offsets;
        if !self.offsets.to_bool() {
            self.offsets.assign_move::<(), (), ()>(Ptr::to(&mut rt::scoped(make_unique_offsets_provider()).0));
            self.offsets.collect_offsets(module, self.wire_bytes.module_bytes());
        }
    }

    pub unsafe fn destroy(&self) {
        self.offsets.destroy::<(), (), (), ()>();
        self.zone.destroy();
    }

    pub unsafe fn print_type_definition(
        &self,
        type_index: u32,
        indentation: Indentation,
        index_as_comment: IndexAsComment,
    ) {
        let offset = self.offsets.type_offset_2(type_index);
        self.out.next_line(offset);
        shl(wasm_disassembler_impl::shl(self.out.cast(), indentation), c"(type ".p());
        let mut num_closing_parens: usize = 2; // One for "(type", one for "(struct" etc.
        self.names.print_type_name_u32(self.out.cast(), type_index, index_as_comment);
        let type_ = self.module.types.index(type_index as usize);
        if !type_.supertype.eq(NO_SUPER_TYPE) {
            shl(self.out.cast(), c" (sub ".p());
            num_closing_parens = num_closing_parens.wrapping_add(1);
            if type_.is_final {
                shl(self.out.cast(), c"final ".p());
            }
            self.names.print_type_name(self.out.cast(), type_.supertype, IndexAsComment::DontPrintIndex);
        }
        if type_.is_descriptor() {
            shl(self.out.cast(), c" (describes ".p());
            self.names.print_type_name(self.out.cast(), type_.describes, IndexAsComment::DontPrintIndex);
            shl(self.out.cast(), c")".p());
        }
        if type_.has_descriptor() {
            shl(self.out.cast(), c" (descriptor ".p());
            self.names.print_type_name(self.out.cast(), type_.descriptor, IndexAsComment::DontPrintIndex);
            shl(self.out.cast(), c")".p());
        }
        if type_.kind == TypeDefinition::ARRAY {
            let atype = *type_.array_type();
            shl(self.out.cast(), c" (array".p());
            if *type_.is_shared.to_ref() {
                shl(self.out.cast(), c" shared".p());
            }
            shl(self.out.cast(), c" (field ".p());
            self.print_mutable_type(atype.mutability(), atype.element_type());
            num_closing_parens = num_closing_parens.wrapping_add(1); // Closes "(field ...".
        } else if type_.kind == TypeDefinition::STRUCT {
            let stype = *type_.struct_type();
            shl(self.out.cast(), c" (struct".p());
            if *type_.is_shared.to_ref() {
                shl(self.out.cast(), c" shared".p());
            }
            let break_lines = stype.field_count() > 2;
            let mut i: u32 = 0;
            while i < stype.field_count() {
                self.line_break_or_space(break_lines, indentation, offset);
                shl(self.out.cast(), c"(field ".p());
                self.names.print_field_name(self.out.cast(), type_index, i, IndexAsComment::DontPrintIndex);
                shl(self.out.cast(), c" ".p());
                self.print_mutable_type(stype.mutability(i), stype.field(i));
                shl(self.out.cast(), c")".p());
                i += 1;
            }
        } else if type_.kind == TypeDefinition::FUNCTION {
            let sig = type_.function_sig;
            shl(self.out.cast(), c" (func".p());
            if *type_.is_shared.to_ref() {
                shl(self.out.cast(), c" shared".p());
            }
            let break_lines = sig.parameter_count().wrapping_add(sig.return_count()) > 2;
            let mut i: u32 = 0;
            while (i as usize) < sig.parameter_count() {
                self.line_break_or_space(break_lines, indentation, offset);
                shl(self.out.cast(), c"(param ".p());
                self.names.print_local_name(self.out.cast(), type_index, i, IndexAsComment::DontPrintIndex);
                shl(self.out.cast(), c" ".p());
                self.names.print_value_type(self.out.cast(), sig.get_param(i as usize));
                shl(self.out.cast(), c")".p());
                i = i.wrapping_add(1);
            }
            let mut i: u32 = 0;
            while (i as usize) < sig.return_count() {
                self.line_break_or_space(break_lines, indentation, offset);
                shl(self.out.cast(), c"(result ".p());
                self.names.print_value_type(self.out.cast(), sig.get_return(i as usize));
                shl(self.out.cast(), c")".p());
                i = i.wrapping_add(1);
            }
        }
        let parens = c")))))".p();
        rt::dcheck!(num_closing_parens <= 5);
        self.out.write_2(parens, num_closing_parens);
    }

    pub unsafe fn print_module(&self, indentation: Indentation, max_mb: usize) {
        // 0. General infrastructure.
        // We don't store import/export information on {WasmTag} currently.
        let num_tags = self.module.tags.size();
        rt::object!(exported_tags = VectorBool::construct_with_bool(num_tags, Ptr::to(&mut false)));
        for ex in rt::each(self.module.export_table.begin().__i, self.module.export_table.end().__i) {
            if ex.kind == EXTERNAL_TAG {
                Ptr::to(&mut exported_tags.index_mut(ex.index as usize)).assign(true);
            }
        }
        // I. Module name.
        shl(wasm_disassembler_impl::shl(self.out.cast(), indentation), c"(module".p());
        if self.module.name.is_set() {
            shl(self.out.cast(), c" $".p());
            let name_start = self.start.offset(self.module.name.offset() as isize);
            self.out.write(name_start, self.module.name.length() as usize);
        }
        indentation.increase();
        // II. Types
        let mut recgroup_index: u32 = 0;
        let mut recgroup = self.offsets.recgroup(recgroup_index);
        recgroup_index = recgroup_index.wrapping_add(1);
        let mut in_explicit_recgroup = false;
        let mut i: u32 = 0;
        while (i as usize) < self.module.types.size() {
            'next: {
                // No need to check {recgroup.valid()}, as the comparison will simply
                // never be true otherwise.
                while i == recgroup.start_type_index {
                    self.out.next_line(recgroup.offset);
                    shl(wasm_disassembler_impl::shl(self.out.cast(), indentation), c"(rec".p());
                    if recgroup.end_type_index == i {
                        // Empty recgroup.
                        shl(self.out.cast(), c")".p());
                        rt::dcheck!(!in_explicit_recgroup);
                        recgroup = self.offsets.recgroup(recgroup_index);
                        recgroup_index = recgroup_index.wrapping_add(1);
                    } else {
                        in_explicit_recgroup = true;
                        indentation.increase();
                        break;
                    }
                }
                if SKIP_FUNCTION_TYPES_IN_TYPE_SECTION
                    && self.module.has_signature(ModuleTypeIndex { base: TypeIndex { index: i } })
                    && !in_explicit_recgroup
                {
                    break 'next;
                }
                self.print_type_definition(i, indentation, INDICES_AS_COMMENTS);
                if in_explicit_recgroup && i == recgroup.end_type_index.wrapping_sub(1) {
                    in_explicit_recgroup = false;
                    indentation.decrease();
                    // The end of a recgroup is implicit in the wire bytes, so repeat the
                    // previous line's offset for it.
                    let offset = self.out.current_line_bytecode_offset();
                    self.out.next_line(offset);
                    shl(wasm_disassembler_impl::shl(self.out.cast(), indentation), c")".p());
                    recgroup = self.offsets.recgroup(recgroup_index);
                    recgroup_index = recgroup_index.wrapping_add(1);
                }
            }
            i = i.wrapping_add(1);
        }
        while recgroup.valid() {
            // There could be empty recgroups at the end of the type section.
            // DCHECK_GE(recgroup.start_type_index, module->types.size());
            rt::dcheck!(recgroup.start_type_index == recgroup.end_type_index);
            self.out.next_line(recgroup.offset);
            shl(wasm_disassembler_impl::shl(self.out.cast(), indentation), c"(rec)".p());
            recgroup = self.offsets.recgroup(recgroup_index);
            recgroup_index = recgroup_index.wrapping_add(1);
        }
        // III. Imports
        let mut i: u32 = 0;
        while (i as usize) < self.module.import_table.size() {
            let import = self.module.import_table.index(i as usize);
            self.out.next_line(self.offsets.import_offset_2(i));
            wasm_disassembler_impl::shl(self.out.cast(), indentation);
            match import.kind {
                EXTERNAL_TABLE => {
                    shl(self.out.cast(), c"(table ".p());
                    self.names.print_table_name(self.out.cast(), import.index, INDICES_AS_COMMENTS);
                    let table = self.module.tables.index(import.index as usize);
                    if table.exported {
                        self.print_export_name(EXTERNAL_TABLE, import.index);
                    }
                    self.print_import_name(import);
                    self.print_table(table);
                }
                EXTERNAL_FUNCTION | EXTERNAL_EXACT_FUNCTION => {
                    shl(self.out.cast(), c"(func ".p());
                    self.names.print_function_name(
                        self.out.cast(),
                        import.index,
                        FunctionNamesBehavior::DevTools,
                        INDICES_AS_COMMENTS,
                    );
                    let func = self.module.functions.index(import.index as usize);
                    // Exports always use non-exact EXTERNAL_FUNCTION, because exact
                    // exports would provide no benefit.
                    if func.exported {
                        self.print_export_name(EXTERNAL_FUNCTION, import.index);
                    }
                    self.print_import_name(import);
                    if import.kind == EXTERNAL_EXACT_FUNCTION {
                        shl(self.out.cast(), c"(exact ".p());
                    }
                    print_signature_one_line(
                        self.out.cast(),
                        func.sig,
                        import.index,
                        self.names,
                        false,
                        IndexAsComment::DontPrintIndex,
                    );
                    if import.kind == EXTERNAL_EXACT_FUNCTION {
                        shl(self.out.cast(), c")".p());
                    }
                }
                EXTERNAL_GLOBAL => {
                    shl(self.out.cast(), c"(global ".p());
                    self.names.print_global_name(self.out.cast(), import.index, INDICES_AS_COMMENTS);
                    let global = self.module.globals.index(import.index as usize);
                    if global.exported {
                        self.print_export_name(EXTERNAL_GLOBAL, import.index);
                    }
                    self.print_import_name(import);
                    self.print_global(global);
                }
                EXTERNAL_MEMORY => {
                    shl(self.out.cast(), c"(memory ".p());
                    self.names.print_memory_name(self.out.cast(), import.index, INDICES_AS_COMMENTS);
                    if self.module.memories.index(import.index as usize).exported {
                        self.print_export_name(EXTERNAL_MEMORY, 0);
                    }
                    self.print_import_name(import);
                    self.print_memory(self.module.memories.index(import.index as usize));
                }
                EXTERNAL_TAG => {
                    shl(self.out.cast(), c"(tag ".p());
                    self.names.print_tag_name(self.out.cast(), import.index, INDICES_AS_COMMENTS);
                    self.print_import_name(import);
                    if exported_tags.index_mut(import.index as usize).to_bool() {
                        self.print_export_name(EXTERNAL_TAG, import.index);
                    }
                    self.print_tag_signature(self.module.tags.index(import.index as usize).sig);
                }
                _ => {}
            }
            shl(self.out.cast(), c")".p());
            i = i.wrapping_add(1);
        }
        // IV. Tables
        let mut i = self.module.num_imported_tables;
        while (i as usize) < self.module.tables.size() {
            let table = self.module.tables.index(i as usize);
            rt::dcheck!(!table.imported);
            self.out.next_line(self.offsets.table_offset_2(i));
            shl(wasm_disassembler_impl::shl(self.out.cast(), indentation), c"(table ".p());
            self.names.print_table_name(self.out.cast(), i, INDICES_AS_COMMENTS);
            if table.exported {
                self.print_export_name(EXTERNAL_TABLE, i);
            }
            self.print_table(table);
            shl(self.out.cast(), c")".p());
            i = i.wrapping_add(1);
        }
        // V. Memories
        let num_memories = self.module.memories.size() as u32;
        for memory_index in 0..num_memories {
            let memory = self.module.memories.index(memory_index as usize);
            if memory.imported {
                continue;
            }
            self.out.next_line(self.offsets.memory_offset());
            shl(wasm_disassembler_impl::shl(self.out.cast(), indentation), c"(memory ".p());
            self.names.print_memory_name(self.out.cast(), memory_index, INDICES_AS_COMMENTS);
            if memory.exported {
                self.print_export_name(EXTERNAL_MEMORY, memory_index);
            }
            self.print_memory(memory);
            shl(self.out.cast(), c")".p());
        }
        // VI.Tags
        let mut i = self.module.num_imported_tags;
        while (i as usize) < self.module.tags.size() {
            let tag = self.module.tags.index(i as usize);
            self.out.next_line(self.offsets.tag_offset_2(i));
            shl(wasm_disassembler_impl::shl(self.out.cast(), indentation), c"(tag ".p());
            self.names.print_tag_name(self.out.cast(), i, INDICES_AS_COMMENTS);
            if exported_tags.index_mut(i as usize).to_bool() {
                self.print_export_name(EXTERNAL_TAG, i);
            }
            self.print_tag_signature(tag.sig);
            shl(self.out.cast(), c")".p());
            i = i.wrapping_add(1);
        }
        // VII. String literals
        let num_strings = self.module.stringref_literals.size();
        let mut i: u32 = 0;
        while (i as usize) < num_strings {
            let lit = *self.module.stringref_literals.index(i as usize);
            self.out.next_line(self.offsets.string_offset_2(i));
            shl(wasm_disassembler_impl::shl(self.out.cast(), indentation), c"(string \"".p());
            self.print_string(lit.source);
            shl_i8(self.out.cast(), b'"' as i8);
            if !matches!(INDICES_AS_COMMENTS, IndexAsComment::DontPrintIndex) {
                shl(shl_u32(shl(self.out.cast(), c" (;".p()), i), c";)".p());
            }
            shl(self.out.cast(), c")".p());
            i = i.wrapping_add(1);
        }
        // VIII. Globals
        let mut i = self.module.num_imported_globals;
        while (i as usize) < self.module.globals.size() {
            let global = self.module.globals.index(i as usize);
            rt::dcheck!(!global.imported);
            self.out.next_line(self.offsets.global_offset_2(i));
            shl(wasm_disassembler_impl::shl(self.out.cast(), indentation), c"(global ".p());
            self.names.print_global_name(self.out.cast(), i, INDICES_AS_COMMENTS);
            if global.exported {
                self.print_export_name(EXTERNAL_GLOBAL, i);
            }
            self.print_global(global);
            self.print_init_expression(global.init.p(), global.type_);
            shl(self.out.cast(), c")".p());
            i = i.wrapping_add(1);
        }
        // IX. Start
        if self.module.start_function_index >= 0 {
            self.out.next_line(self.offsets.start_offset());
            shl(wasm_disassembler_impl::shl(self.out.cast(), indentation), c"(start ".p());
            self.names.print_function_name(
                self.out.cast(),
                self.module.start_function_index as u32,
                FunctionNamesBehavior::DevTools,
                IndexAsComment::DontPrintIndex,
            );
            shl(self.out.cast(), c")".p());
        }
        // X. Elements
        let mut i: u32 = 0;
        while (i as usize) < self.module.elem_segments.size() {
            {
                let elem = self.module.elem_segments.index(i as usize);
                self.out.next_line(self.offsets.element_offset_2(i));
                shl(wasm_disassembler_impl::shl(self.out.cast(), indentation), c"(elem ".p());
                self.names.print_element_segment_name(self.out.cast(), i, INDICES_AS_COMMENTS);
                if matches!(elem.status, WasmElemSegmentStatus::StatusDeclarative) {
                    shl(self.out.cast(), c" declare".p());
                } else if matches!(elem.status, WasmElemSegmentStatus::StatusActive) {
                    if elem.table_index != 0 {
                        shl(self.out.cast(), c" (table ".p());
                        self.names.print_table_name(self.out.cast(), elem.table_index, IndexAsComment::DontPrintIndex);
                        shl(self.out.cast(), c")".p());
                    }
                    self.print_init_expression(elem.offset.p(), WASM_I32.to_value_type());
                }
                shl(self.out.cast(), c" ".p());
                if *elem.shared.to_ref() {
                    shl(self.out.cast(), c"shared ".p());
                }
                self.names.print_value_type(self.out.cast(), elem.type_);
                let mut unused_detected_features = WasmDetectedFeatures::new();
                rt::object!(
                    decoder = ModuleDecoderImpl::construct(
                        WasmEnabledFeatures::all(),
                        self.wire_bytes.module_bytes(),
                        unused_detected_features.p(),
                        *NO_TRACE.p()
                    )
                );
                decoder.consume_bytes(elem.elements_wire_bytes_offset, c"skip".p());
                let mut j: usize = 0;
                while j < elem.element_count as usize {
                    let entry = decoder.consume_element_segment_entry(self.module, elem);
                    self.print_init_expression(entry.p(), elem.type_);
                    j += 1;
                }
                shl(self.out.cast(), c")".p());
            }
            i = i.wrapping_add(1);
        }
        // For the FunctionBodyDisassembler, we flip the convention: {next_line} is
        // now called *after* printing something, instead of before.
        if self.out.length() != 0 {
            self.out.next_line(0);
        }
        // XI. Code / function bodies.
        if !self.function_body_offsets.is_null() {
            let num_defined_functions =
                self.module.functions.size().wrapping_sub(self.module.num_imported_functions as usize);
            self.function_body_offsets.reserve(num_defined_functions.wrapping_mul(2));
        }
        let mut i = self.module.num_imported_functions;
        while (i as usize) < self.module.functions.size() {
            {
                let func = self.module.functions.index(i as usize);
                self.out.set_current_line_bytecode_offset(func.code.offset());
                shl(wasm_disassembler_impl::shl(self.out.cast(), indentation), c"(func ".p());
                self.names.print_function_name(
                    self.out.cast(),
                    i,
                    FunctionNamesBehavior::DevTools,
                    INDICES_AS_COMMENTS,
                );
                if func.exported {
                    self.print_export_name(EXTERNAL_FUNCTION, i);
                }
                print_signature_one_line(self.out.cast(), func.sig, i, self.names, true, INDICES_AS_COMMENTS);
                self.out.next_line(func.code.offset());
                let mut detected = WasmDetectedFeatures::new();
                let code = self.wire_bytes.get_function_bytes(func);
                rt::object!(
                    d = FunctionBodyDisassembler::construct(
                        self.zone.p(),
                        self.module,
                        i,
                        detected.p(),
                        func.sig,
                        code.begin(),
                        code.end(),
                        func.code.offset(),
                        self.wire_bytes,
                        self.names
                    )
                );
                let mut first_instruction_offset: u32 = 0;
                d.decode_as_wat(self.out, indentation, FunctionHeader::SkipHeader, first_instruction_offset.p());
                if !self.function_body_offsets.is_null() {
                    self.function_body_offsets.push_back_move(first_instruction_offset as i32);
                    self.function_body_offsets.push_back_move(d.pc_offset() as i32);
                }
                if self.out.approximate_size_mb() > max_mb {
                    shl(self.out.cast(), c"<truncated...>".p());
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
        // XII. Data
        let mut i: u32 = 0;
        while (i as usize) < self.module.data_segments.size() {
            let data = self.module.data_segments.index(i as usize);
            self.out.set_current_line_bytecode_offset(self.offsets.data_offset_2(i));
            shl(wasm_disassembler_impl::shl(self.out.cast(), indentation), c"(data".p());
            if !SKIP_DATA_SEGMENT_NAMES {
                shl(self.out.cast(), c" ".p());
                self.names.print_data_segment_name(self.out.cast(), i, INDICES_AS_COMMENTS);
            }
            if *data.shared.to_ref() {
                shl(self.out.cast(), c" shared".p());
            }
            if data.active {
                let type_ = (if self.module.memories.index(data.memory_index as usize).is_memory64() {
                    WASM_I64
                } else {
                    WASM_I32
                })
                .to_value_type();
                self.print_init_expression(data.dest_addr.p(), type_);
            }
            shl(self.out.cast(), c" \"".p());
            self.print_string(data.source);
            shl(self.out.cast(), c"\")".p());
            self.out.next_line(0);
            if self.out.approximate_size_mb() > max_mb {
                shl(self.out.cast(), c"<truncated...>".p());
                return;
            }
            i = i.wrapping_add(1);
        }
        indentation.decrease();
        self.out.set_current_line_bytecode_offset(self.wire_bytes.length() as u32);
        shl(wasm_disassembler_impl::shl(self.out.cast(), indentation), c")".p()); // End of the module.
        self.out.next_line(0);
    }

    pub unsafe fn print_import_name(&self, import: Ptr<WasmImport>) {
        shl(self.out.cast(), c" (import \"".p());
        self.print_string(import.module_name);
        shl(self.out.cast(), c"\" \"".p());
        self.print_string(import.field_name);
        shl(self.out.cast(), c"\")".p());
    }

    pub unsafe fn print_export_name(&self, kind: ImportExportKindCode, index: u32) {
        for ex in rt::each(self.module.export_table.begin().__i, self.module.export_table.end().__i) {
            if ex.kind != kind || ex.index != index {
                continue;
            }
            shl(self.out.cast(), c" (export \"".p());
            self.print_string_as_json(ex.name);
            shl(self.out.cast(), c"\")".p());
        }
    }

    pub unsafe fn print_mutable_type(&self, mutability: bool, type_: ValueType) {
        if mutability {
            shl(self.out.cast(), c"(mut ".p());
        }
        self.names.print_value_type(self.out.cast(), type_);
        if mutability {
            shl(self.out.cast(), c")".p());
        }
    }

    pub unsafe fn print_table(&self, table: Ptr<WasmTable>) {
        if *table.shared.to_ref() {
            shl(self.out.cast(), c" shared".p());
        }
        shl(shl_u32(shl(self.out.cast(), c" ".p()), table.initial_size), c" ".p());
        if table.has_maximum_size {
            shl(shl_usize(self.out.cast(), table.maximum_size), c" ".p());
        }
        self.names.print_value_type(self.out.cast(), table.type_);
    }

    pub unsafe fn print_memory(&self, memory: Ptr<WasmMemory>) {
        shl_u32(shl(self.out.cast(), c" ".p()), memory.initial_pages);
        if memory.has_maximum_pages {
            shl_usize(shl(self.out.cast(), c" ".p()), memory.maximum_pages);
        }
        if *memory.is_shared.to_ref() {
            shl(self.out.cast(), c" shared".p());
        }
    }

    pub unsafe fn print_global(&self, global: Ptr<WasmGlobal>) {
        shl(self.out.cast(), c" ".p());
        if *global.shared.to_ref() {
            shl(self.out.cast(), c"shared ".p());
        }
        self.print_mutable_type(global.mutability, global.type_);
    }

    pub unsafe fn print_init_expression(&self, init: Ptr<ConstantExpression>, expected_type: ValueType) {
        match init.kind() {
            ConstantExpressionKind::Empty => {}
            ConstantExpressionKind::I32Const => {
                shl(shl_i32(shl(self.out.cast(), c" (i32.const ".p()), init.i32_value()), c")".p());
            }
            ConstantExpressionKind::RefNull => {
                shl(self.out.cast(), c" (ref.null ".p());
                self.names.print_heap_type(self.out.cast(), init.type_());
                shl(self.out.cast(), c")".p());
            }
            ConstantExpressionKind::RefFunc => {
                shl(self.out.cast(), c" (ref.func ".p());
                self.names.print_function_name(
                    self.out.cast(),
                    init.index(),
                    FunctionNamesBehavior::DevTools,
                    IndexAsComment::DontPrintIndex,
                );
                shl(self.out.cast(), c")".p());
            }
            ConstantExpressionKind::WireBytesRef => {
                let ref_ = init.wire_bytes_ref();
                let start = self.start.offset(ref_.offset() as isize);
                let end = self.start.offset(ref_.end_offset() as isize);
                rt::local!(FixedSizeSignature<ValueType, 1, 0, 1>, mut sig = FixedSizeSignature0::<ValueType>::returns(expected_type));
                let mut detected = WasmDetectedFeatures::new();
                rt::object!(
                    d = FunctionBodyDisassembler::construct(
                        self.zone.p(),
                        self.module,
                        0,
                        detected.p(),
                        sig.p().cast(),
                        start,
                        end,
                        ref_.offset(),
                        self.wire_bytes,
                        self.names
                    )
                );
                d.decode_global_initializer(self.out.cast());
            }
        }
    }

    pub unsafe fn print_tag_signature(&self, sig: Ptr<FunctionSig>) {
        let mut i: u32 = 0;
        while (i as usize) < sig.parameter_count() {
            shl(self.out.cast(), c" (param ".p());
            self.names.print_value_type(self.out.cast(), sig.get_param(i as usize));
            shl(self.out.cast(), c")".p());
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn print_string(&self, ref_: WireBytesRef) {
        print_string_raw(
            self.out.cast(),
            self.start.offset(ref_.offset() as isize),
            self.start.offset(ref_.end_offset() as isize),
        );
    }

    /// This mimics legacy wasmparser behavior. It might be a questionable choice,
    /// but we'll follow suit for now.
    pub unsafe fn print_string_as_json(&self, ref_: WireBytesRef) {
        print_string_as_json(self.out.cast(), self.start, ref_);
    }
}

pub unsafe fn print_string_as_json(out: Ptr<StringBuilder>, start: Ptr<u8>, ref_: WireBytesRef) {
    let mut ptr = start.offset(ref_.offset() as isize);
    while ptr < start.offset(ref_.end_offset() as isize) {
        let b = *ptr;
        if b <= 34 {
            match b {
                // clang-format off
                8 => {
                    shl(out, c"\\b".p());
                }
                b'\t' => {
                    shl(out, c"\\t".p());
                }
                b'\n' => {
                    shl(out, c"\\n".p());
                }
                12 => {
                    shl(out, c"\\f".p());
                }
                b'\r' => {
                    shl(out, c"\\r".p());
                }
                b' ' => {
                    shl_i8(out, b' ' as i8);
                }
                b'!' => {
                    shl_i8(out, b'!' as i8);
                }
                b'"' => {
                    shl(out, c"\\\"".p());
                }
                // clang-format on
                _ => {
                    shl_i8(
                        shl_i8(shl(out, c"\\u00".p()), *HEX_CHARS.p().cast::<i8>().offset((b as i32 >> 4) as isize)),
                        *HEX_CHARS.p().cast::<i8>().offset((b & 0xF) as isize),
                    );
                }
            }
        } else if b != 127 && b != 92 {
            shl_i8(out, b as i8);
        } else if b == 92 {
            shl(out, c"\\\\".p());
        } else {
            shl(out, c"\\x7F".p());
        }
        ptr = ptr.add(1);
    }
}

impl ModuleDisassembler {
    pub unsafe fn line_break_or_space(&self, break_lines: bool, indentation: Indentation, byte_offset: u32) {
        if break_lines {
            self.out.next_line(byte_offset);
            wasm_disassembler_impl::shl(self.out.cast(), indentation.extra(2));
        } else {
            shl(self.out.cast(), c" ".p());
        }
    }
}
