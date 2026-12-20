// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-disassembler-impl.h

use crate::lib::memory::{Delete, allocator, default_delete, make_unique_2, unique_ptr};
use crate::lib::set::SetU32Allocator;
use crate::lib::vector::vector;
use crate::src::base::lazy_instance::Construct;
use crate::src::codegen::signature::FunctionSig;
use crate::src::wasm::decoder::{Decoder, FullValidationTag, ITracer};
use crate::src::wasm::function_body_decoder_impl::{DecodingMode, WasmDecoder};
use crate::src::wasm::names_provider::{IndexAsComment, NamesProvider};
use crate::src::wasm::string_builder::{StringBuilder, shl_u32};
use crate::src::wasm::string_builder_multiline::{LabelInfo, MultiLineStringBuilder};
use crate::src::wasm::value_type::{HeapType, ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{ModuleWireBytes, WasmFunction, WasmModule};
use crate::src::wasm::wasm_opcodes::{EXPR_UNREACHABLE, WasmOpcode};
use crate::src::zone::zone::Zone;

///
/// Configuration flags for aspects of behavior where we might want to change
/// our minds. {true} is the legacy DevTools behavior.
pub const SKIP_FUNCTION_TYPES_IN_TYPE_SECTION: bool = true;

pub const INDICES_AS_COMMENTS: IndexAsComment = IndexAsComment::IndexAsComment;

pub const SKIP_DATA_SEGMENT_NAMES: bool = true;

//
// Helpers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Indentation {
    pub current: i32,
    pub delta: i32,
}

impl Indentation {
    #[inline]
    pub unsafe fn new(current: i32, delta: i32) -> Self { Self { current, delta } }

    #[inline]
    pub unsafe fn extra(this: *mut Self, extra: i32) -> Self {
        Self::new((*this).current.wrapping_add(extra), (*this).delta)
    }

    #[inline]
    pub unsafe fn increase(this: *mut Self) { (*this).current = (*this).current.wrapping_add((*this).delta); }

    #[inline]
    pub unsafe fn decrease(this: *mut Self) { (*this).current = (*this).current.wrapping_sub((*this).delta); }

    #[inline]
    pub unsafe fn current(this: *mut Self) -> i32 { (*this).current }
}

#[inline]
pub unsafe fn shl(sb: *mut StringBuilder, mut indentation: Indentation) -> *mut StringBuilder {
    let ptr = StringBuilder::allocate(sb, Indentation::current(&raw mut indentation) as usize);
    rt::memset(ptr as *mut rt::c_void, b' ' as i32, Indentation::current(&raw mut indentation) as usize);
    sb
}

#[inline]
pub unsafe fn shl_usize(sb: *mut StringBuilder, mut n: usize) -> *mut StringBuilder {
    if n == 0 {
        *StringBuilder::allocate(sb, 1) = b'0' as i8;
        return sb;
    }
    rt::local!(buffer, [i8; 20]);
    let end = (buffer as *mut i8).add(BUFFER_SIZE);
    let mut out = end;
    while n != 0 {
        out = out.sub(1);
        *out = (b'0' as usize + n % 10) as i8;
        n /= 10;
    }
    StringBuilder::write_2(sb, out, rt::ptr_diff(end, out) as usize);
    sb
}

/// Just enough for a uint64.
pub const BUFFER_SIZE: usize = 20;

#[inline]
pub unsafe fn shl_module_type_index(sb: *mut StringBuilder, index: ModuleTypeIndex) -> *mut StringBuilder {
    shl_u32(sb, index.base.index)
}

//
// OffsetsProvider.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffsetsProvider {
    pub base: ITracer,
    pub num_imported_tables: u32,
    pub num_imported_globals: u32,
    pub num_imported_tags: u32,
    pub type_offsets: vector<u32, allocator<u32>>,
    pub import_offsets: vector<u32, allocator<u32>>,
    pub table_offsets: vector<u32, allocator<u32>>,
    pub tag_offsets: vector<u32, allocator<u32>>,
    pub global_offsets: vector<u32, allocator<u32>>,
    pub element_offsets: vector<u32, allocator<u32>>,
    pub data_offsets: vector<u32, allocator<u32>>,
    pub string_offsets: vector<u32, allocator<u32>>,
    pub memory_offset: u32,
    pub start_offset: u32,
    pub recgroups: vector<OffsetsProviderRecGroup, allocator<OffsetsProviderRecGroup>>,
}

impl OffsetsProvider {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const OffsetsProviderVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(OFFSETS_PROVIDER_VTABLE);
        vector::<OffsetsProviderRecGroup, allocator<OffsetsProviderRecGroup>>::destroy(&raw mut (*this).recgroups);
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).string_offsets);
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).data_offsets);
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).element_offsets);
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).global_offsets);
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).tag_offsets);
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).table_offsets);
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).import_offsets);
        vector::<u32, allocator<u32>>::destroy(&raw mut (*this).type_offsets);
        ITracer::destroy(this as *mut ITracer);
    }
}

rt::forward!(OffsetsProvider as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffsetsProviderRecGroup {
    pub offset: u32,
    pub start_type_index: u32,
    /// Exclusive.
    pub end_type_index: u32,
}

impl OffsetsProviderRecGroup {
    /// For convenience: built-in support for "maybe" values, useful at the
    /// end of iteration.
    pub const INVALID: u32 = !0;

    #[inline]
    pub unsafe fn invalid() -> Self {
        Self { offset: Self::INVALID, start_type_index: Self::INVALID, end_type_index: Self::INVALID }
    }

    #[inline]
    pub unsafe fn valid(this: *mut Self) -> bool { (*this).start_type_index != Self::INVALID }
}

impl OffsetsProvider {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut ITracer) = ITracer::new();
        (*this).base.vptr = rt::table!(OFFSETS_PROVIDER_VTABLE);
        (*this).num_imported_tables = 0;
        (*this).num_imported_globals = 0;
        (*this).num_imported_tags = 0;
        (*this).type_offsets = vector::<u32, allocator<u32>>::new();
        (*this).import_offsets = vector::<u32, allocator<u32>>::new();
        (*this).table_offsets = vector::<u32, allocator<u32>>::new();
        (*this).tag_offsets = vector::<u32, allocator<u32>>::new();
        (*this).global_offsets = vector::<u32, allocator<u32>>::new();
        (*this).element_offsets = vector::<u32, allocator<u32>>::new();
        (*this).data_offsets = vector::<u32, allocator<u32>>::new();
        (*this).string_offsets = vector::<u32, allocator<u32>>::new();
        (*this).memory_offset = 0;
        (*this).start_offset = 0;
        (*this).recgroups = vector::<OffsetsProviderRecGroup, allocator<OffsetsProviderRecGroup>>::new();
    }

    #[inline]
    pub unsafe fn type_offset(this: *mut Self, offset: u32) {
        vector::<u32, allocator<u32>>::push_back_copy(&raw mut (*this).type_offsets, offset);
    }

    #[inline]
    pub unsafe fn import_offset(this: *mut Self, offset: u32) {
        vector::<u32, allocator<u32>>::push_back_copy(&raw mut (*this).import_offsets, offset);
    }

    #[inline]
    pub unsafe fn table_offset(this: *mut Self, offset: u32) {
        vector::<u32, allocator<u32>>::push_back_copy(&raw mut (*this).table_offsets, offset);
    }

    #[inline]
    pub unsafe fn memory_offset_with_offset(this: *mut Self, offset: u32) { (*this).memory_offset = offset; }

    #[inline]
    pub unsafe fn tag_offset(this: *mut Self, offset: u32) {
        vector::<u32, allocator<u32>>::push_back_copy(&raw mut (*this).tag_offsets, offset);
    }

    #[inline]
    pub unsafe fn global_offset(this: *mut Self, offset: u32) {
        vector::<u32, allocator<u32>>::push_back_copy(&raw mut (*this).global_offsets, offset);
    }

    #[inline]
    pub unsafe fn start_offset_with_offset(this: *mut Self, offset: u32) { (*this).start_offset = offset; }

    #[inline]
    pub unsafe fn element_offset(this: *mut Self, offset: u32) {
        vector::<u32, allocator<u32>>::push_back_copy(&raw mut (*this).element_offsets, offset);
    }

    #[inline]
    pub unsafe fn data_offset(this: *mut Self, offset: u32) {
        vector::<u32, allocator<u32>>::push_back_copy(&raw mut (*this).data_offsets, offset);
    }

    #[inline]
    pub unsafe fn string_offset(this: *mut Self, offset: u32) {
        vector::<u32, allocator<u32>>::push_back_copy(&raw mut (*this).string_offsets, offset);
    }

    #[inline]
    pub unsafe fn rec_group_offset(this: *mut Self, offset: u32, group_size: u32) {
        let start_index = vector::<u32, allocator<u32>>::size(&raw const (*this).type_offsets) as u32;
        vector::<OffsetsProviderRecGroup, allocator<OffsetsProviderRecGroup>>::push_back_move(
            &raw mut (*this).recgroups,
            OffsetsProviderRecGroup {
                offset,
                start_type_index: start_index,
                end_type_index: start_index.wrapping_add(group_size),
            },
        );
    }

    #[inline]
    pub unsafe fn imports_done(this: *mut Self, module: *const WasmModule) {
        (*this).num_imported_tables = (*module).num_imported_tables;
        (*this).num_imported_globals = (*module).num_imported_globals;
        (*this).num_imported_tags = (*module).num_imported_tags;
    }

    /// Unused by this tracer:
    #[inline]
    pub unsafe fn bytes(this: *mut Self, start: *const u8, count: u32) {}

    #[inline]
    pub unsafe fn description(this: *mut Self, desc: *const i8) {}

    #[inline]
    pub unsafe fn description_with_length(this: *mut Self, desc: *const i8, length: usize) {}

    #[inline]
    pub unsafe fn description_u32(this: *mut Self, number: u32) {}

    #[inline]
    pub unsafe fn description_usize(this: *mut Self, number: usize) {}

    #[inline]
    pub unsafe fn description_value_type(this: *mut Self, type_: ValueType) {}

    #[inline]
    pub unsafe fn description_heap_type(this: *mut Self, type_: HeapType) {}

    #[inline]
    pub unsafe fn description_function_sig(this: *mut Self, sig: *const FunctionSig) {}

    #[inline]
    pub unsafe fn next_line(this: *mut Self) {}

    #[inline]
    pub unsafe fn next_line_if_full(this: *mut Self) {}

    #[inline]
    pub unsafe fn next_line_if_non_empty(this: *mut Self) {}

    #[inline]
    pub unsafe fn initializer_expression(this: *mut Self, start: *const u8, end: *const u8, expected_type: ValueType) {}

    #[inline]
    pub unsafe fn function_body(this: *mut Self, func: *const WasmFunction, start: *const u8) {}

    #[inline]
    pub unsafe fn function_name(this: *mut Self, func_index: u32) {}

    #[inline]
    pub unsafe fn name_section(this: *mut Self, start: *const u8, end: *const u8, offset: u32) {}

    #[inline]
    pub unsafe fn type_offset_2(this: *mut Self, index: u32) -> u32 {
        *vector::<u32, allocator<u32>>::index_mut(&raw mut (*this).type_offsets, index as usize)
    }

    #[inline]
    pub unsafe fn import_offset_2(this: *mut Self, index: u32) -> u32 {
        *vector::<u32, allocator<u32>>::index_mut(&raw mut (*this).import_offsets, index as usize)
    }

    #[inline]
    pub unsafe fn element_offset_2(this: *mut Self, index: u32) -> u32 {
        *vector::<u32, allocator<u32>>::index_mut(&raw mut (*this).element_offsets, index as usize)
    }

    #[inline]
    pub unsafe fn data_offset_2(this: *mut Self, index: u32) -> u32 {
        *vector::<u32, allocator<u32>>::index_mut(&raw mut (*this).data_offsets, index as usize)
    }

    #[inline]
    pub unsafe fn string_offset_2(this: *mut Self, index: u32) -> u32 {
        *vector::<u32, allocator<u32>>::index_mut(&raw mut (*this).string_offsets, index as usize)
    }

    #[inline]
    pub unsafe fn table_offset_2(this: *mut Self, index: u32) -> u32 {
        *vector::<u32, allocator<u32>>::index_mut(
            &raw mut (*this).table_offsets,
            index.wrapping_sub((*this).num_imported_tables) as usize,
        )
    }

    #[inline]
    pub unsafe fn tag_offset_2(this: *mut Self, index: u32) -> u32 {
        *vector::<u32, allocator<u32>>::index_mut(
            &raw mut (*this).tag_offsets,
            index.wrapping_sub((*this).num_imported_tags) as usize,
        )
    }

    #[inline]
    pub unsafe fn global_offset_2(this: *mut Self, index: u32) -> u32 {
        *vector::<u32, allocator<u32>>::index_mut(
            &raw mut (*this).global_offsets,
            index.wrapping_sub((*this).num_imported_globals) as usize,
        )
    }

    #[inline]
    pub unsafe fn memory_offset(this: *mut Self) -> u32 { (*this).memory_offset }

    #[inline]
    pub unsafe fn start_offset(this: *mut Self) -> u32 { (*this).start_offset }

    #[inline]
    pub unsafe fn recgroup(this: *mut Self, index: u32) -> OffsetsProviderRecGroup {
        if index as usize
            >= vector::<OffsetsProviderRecGroup, allocator<OffsetsProviderRecGroup>>::size(&raw const (*this).recgroups)
        {
            return OffsetsProviderRecGroup::invalid();
        }
        *vector::<OffsetsProviderRecGroup, allocator<OffsetsProviderRecGroup>>::index_mut(
            &raw mut (*this).recgroups,
            index as usize,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffsetsProviderVtable {
    pub type_offset: unsafe fn(*mut OffsetsProvider, u32),
    pub import_offset: unsafe fn(*mut OffsetsProvider, u32),
    pub imports_done: unsafe fn(*mut OffsetsProvider, *const WasmModule),
    pub table_offset: unsafe fn(*mut OffsetsProvider, u32),
    pub memory_offset: unsafe fn(*mut OffsetsProvider, u32),
    pub tag_offset: unsafe fn(*mut OffsetsProvider, u32),
    pub global_offset: unsafe fn(*mut OffsetsProvider, u32),
    pub start_offset: unsafe fn(*mut OffsetsProvider, u32),
    pub element_offset: unsafe fn(*mut OffsetsProvider, u32),
    pub data_offset: unsafe fn(*mut OffsetsProvider, u32),
    pub string_offset: unsafe fn(*mut OffsetsProvider, u32),
    pub rec_group_offset: unsafe fn(*mut OffsetsProvider, u32, u32),
    pub bytes: unsafe fn(*mut OffsetsProvider, *const u8, u32),
    pub description: unsafe fn(*mut OffsetsProvider, *const i8),
    pub description_2: unsafe fn(*mut OffsetsProvider, *const i8, usize),
    pub description_3: unsafe fn(*mut OffsetsProvider, u32),
    pub description_4: unsafe fn(*mut OffsetsProvider, usize),
    pub description_5: unsafe fn(*mut OffsetsProvider, u32),
    pub description_6: unsafe fn(*mut OffsetsProvider, u32),
    pub description_7: unsafe fn(*mut OffsetsProvider, *const FunctionSig),
    pub next_line: unsafe fn(*mut OffsetsProvider),
    pub next_line_if_full: unsafe fn(*mut OffsetsProvider),
    pub next_line_if_non_empty: unsafe fn(*mut OffsetsProvider),
    pub initializer_expression: unsafe fn(*mut OffsetsProvider, *const u8, *const u8, u32),
    pub function_body: unsafe fn(*mut OffsetsProvider, *const WasmFunction, *const u8),
    pub function_name: unsafe fn(*mut OffsetsProvider, u32),
    pub name_section: unsafe fn(*mut OffsetsProvider, *const u8, *const u8, u32),
    pub destroy: unsafe fn(*mut OffsetsProvider),
    pub delete: unsafe fn(*mut OffsetsProvider),
}

pub static OFFSETS_PROVIDER_VTABLE: rt::Const<(rt::VTable<OffsetsProviderVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OffsetsProviderVtable {
        type_offset: OffsetsProvider::type_offset,
        import_offset: OffsetsProvider::import_offset,
        imports_done: OffsetsProvider::imports_done,
        table_offset: OffsetsProvider::table_offset,
        memory_offset: OffsetsProvider::memory_offset_with_offset,
        tag_offset: OffsetsProvider::tag_offset,
        global_offset: OffsetsProvider::global_offset,
        start_offset: OffsetsProvider::start_offset_with_offset,
        element_offset: OffsetsProvider::element_offset,
        data_offset: OffsetsProvider::data_offset,
        string_offset: OffsetsProvider::string_offset,
        rec_group_offset: OffsetsProvider::rec_group_offset,
        bytes: OffsetsProvider::bytes,
        description: OffsetsProvider::description,
        description_2: OffsetsProvider::description_with_length,
        description_3: OffsetsProvider::description_u32,
        description_4: OffsetsProvider::description_usize,
        description_5: |p0, p1| unsafe { OffsetsProvider::description_value_type(p0, rt::same_bytes(p1)) },
        description_6: |p0, p1| unsafe { OffsetsProvider::description_heap_type(p0, rt::same_bytes(p1)) },
        description_7: OffsetsProvider::description_function_sig,
        next_line: OffsetsProvider::next_line,
        next_line_if_full: OffsetsProvider::next_line_if_full,
        next_line_if_non_empty: OffsetsProvider::next_line_if_non_empty,
        initializer_expression: |p0, p1, p2, p3| unsafe {
            OffsetsProvider::initializer_expression(p0, p1, p2, rt::same_bytes(p3))
        },
        function_body: OffsetsProvider::function_body,
        function_name: OffsetsProvider::function_name,
        name_section: OffsetsProvider::name_section,
        destroy: OffsetsProvider::destroy,
        delete: |p0| unsafe {
            OffsetsProvider::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

rt::forward!(OffsetsProvider as Construct: construct(this: *mut Self) = Self::construct);

#[inline]
pub unsafe fn allocate_offsets_provider() -> unique_ptr<OffsetsProvider, default_delete<OffsetsProvider>> {
    make_unique_2::<OffsetsProvider>()
}

//
// FunctionBodyDisassembler.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionBodyDisassembler {
    pub base: WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>,
    pub func_index: u32,
    pub current_opcode: WasmOpcode,
    pub wire_bytes: ModuleWireBytes,
    pub names: *mut NamesProvider,
    pub used_types: SetU32Allocator,
    pub label_stack: vector<LabelInfo, allocator<LabelInfo>>,
    pub out: *mut MultiLineStringBuilder,
    /// Labels use two different indexing systems: for looking them up in the
    /// name section, they're indexed by order of occurrence; for generating names
    /// like "$label0", the order in which they show up as targets of branch
    /// instructions is used for generating consecutive names.
    /// (This is legacy wasmparser behavior; we could change it.)
    pub label_occurrence_index: u32,
    pub label_generation_index: u32,
}

impl FunctionBodyDisassembler {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.base.vptr = rt::table!(FUNCTION_BODY_DISASSEMBLER_VTABLE);
        vector::<LabelInfo, allocator<LabelInfo>>::destroy(&raw mut (*this).label_stack);
        SetU32Allocator::destroy_2(&raw mut (*this).used_types);
        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::destroy_full_validation_tag_function_body(this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>);
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FunctionHeader {
    SkipHeader = 0,
    PrintHeader = 1,
}

impl FunctionBodyDisassembler {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        module: *const WasmModule,
        func_index: u32,
        detected: *mut WasmDetectedFeatures,
        sig: *const FunctionSig,
        start: *const u8,
        end: *const u8,
        offset: u32,
        wire_bytes: ModuleWireBytes,
        names: *mut NamesProvider,
    ) {
        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::construct_full_validation_tag_function_body(this as *mut WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>, zone, module, WasmEnabledFeatures::all(), detected, sig, start, end, offset);
        (*this).base.base.vptr = rt::table!(FUNCTION_BODY_DISASSEMBLER_VTABLE);
        (*this).func_index = func_index;
        (*this).current_opcode = EXPR_UNREACHABLE;
        (*this).wire_bytes = wire_bytes;
        (*this).names = names;
        SetU32Allocator::construct(&raw mut (*this).used_types);
        (*this).label_stack = vector::<LabelInfo, allocator<LabelInfo>>::new();
        (*this).label_occurrence_index = 0;
        (*this).label_generation_index = 0;
    }

    #[inline]
    pub unsafe fn used_types(this: *mut Self) -> *mut SetU32Allocator { &raw mut (*this).used_types }

    #[inline]
    pub unsafe fn label_info(this: *mut Self, depth: i32) -> *mut LabelInfo {
        vector::<LabelInfo, allocator<LabelInfo>>::index_mut(
            &raw mut (*this).label_stack,
            vector::<LabelInfo, allocator<LabelInfo>>::size(&raw const (*this).label_stack)
                .wrapping_sub(1)
                .wrapping_sub(depth as usize),
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionBodyDisassemblerVtable {
    pub destroy: unsafe fn(*mut FunctionBodyDisassembler),
    pub delete: unsafe fn(*mut FunctionBodyDisassembler),
    pub on_first_error: unsafe fn(*mut FunctionBodyDisassembler),
}

impl rt::Destroy for FunctionBodyDisassembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionBodyDisassembler) { FunctionBodyDisassembler::destroy(this) }
}

pub static FUNCTION_BODY_DISASSEMBLER_VTABLE: rt::Const<(rt::VTable<FunctionBodyDisassemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FunctionBodyDisassemblerVtable {
            destroy: FunctionBodyDisassembler::destroy,
            delete: |p0| unsafe {
                FunctionBodyDisassembler::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            on_first_error: |p0| unsafe { Decoder::on_first_error(p0 as *mut Decoder) },
        },
    },));

//
// ModuleDisassembler.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleDisassembler {
    pub out: *mut MultiLineStringBuilder,
    pub module: *const WasmModule,
    pub names: *mut NamesProvider,
    pub wire_bytes: ModuleWireBytes,
    pub start: *const u8,
    pub zone: Zone,
    pub offsets: unique_ptr<OffsetsProvider, default_delete<OffsetsProvider>>,
    pub function_body_offsets: *mut vector<i32, allocator<i32>>,
}

impl rt::Destroy for ModuleDisassembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModuleDisassembler) { ModuleDisassembler::destroy(this) }
}
