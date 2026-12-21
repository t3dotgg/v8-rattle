// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-disassembler-impl.h

use std::ptr;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::set::SetU32Allocator;
use crate::lib::vector::vector;
use crate::src::codegen::signature::FunctionSig;
use crate::src::copies::lib::memory::make_unique_offsets_provider;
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
use rt::{Place as _, Ptr, Text as _};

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
    // DCHECK_GE(current, 0);
    // DCHECK_GE(delta, 0);
    pub unsafe fn new(current: i32, delta: i32) -> Self { Self { current, delta } }

    #[inline]
    pub unsafe fn extra(&self, extra: i32) -> Self { Self::new(self.current.wrapping_add(extra), self.delta) }

    #[inline]
    pub unsafe fn increase(&self) { self.m().current = self.current.wrapping_add(self.delta); }

    #[inline]
    pub unsafe fn decrease(&self) {
        rt::dcheck!(self.current >= self.delta);
        self.m().current = self.current.wrapping_sub(self.delta);
    }

    #[inline]
    pub unsafe fn current(&self) -> i32 { self.current }
}

#[inline]
pub unsafe fn shl(sb: Ptr<StringBuilder>, indentation: Indentation) -> Ptr<StringBuilder> {
    let ptr = sb.allocate(indentation.current() as usize);
    rt::memset(ptr.cast::<rt::c_void>(), b' ' as i32, indentation.current() as usize);
    sb
}

#[inline]
pub unsafe fn shl_usize(sb: Ptr<StringBuilder>, mut n: usize) -> Ptr<StringBuilder> {
    if n == 0 {
        *sb.allocate(1).m() = b'0' as i8;
        return sb;
    }
    rt::local!(buffer, [i8; 20]);
    let end = buffer.cast::<i8>().add(BUFFER_SIZE);
    let mut out = end;
    while n != 0 {
        out = out.sub(1);
        *out.m() = (b'0' as usize + n % 10) as i8;
        n /= 10;
    }
    sb.write_2(out, rt::ptr_diff(end, out) as usize);
    sb
}

/// Just enough for a uint64.
pub const BUFFER_SIZE: usize = 20;

#[inline]
pub unsafe fn shl_module_type_index(sb: Ptr<StringBuilder>, index: ModuleTypeIndex) -> Ptr<StringBuilder> {
    shl_u32(sb, index.index)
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

rt::derives!(OffsetsProvider, base: ITracer);

impl OffsetsProvider {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<OffsetsProviderVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(OFFSETS_PROVIDER_VTABLE));
        self.recgroups.destroy();
        self.string_offsets.destroy();
        self.data_offsets.destroy();
        self.element_offsets.destroy();
        self.global_offsets.destroy();
        self.tag_offsets.destroy();
        self.table_offsets.destroy();
        self.import_offsets.destroy();
        self.type_offsets.destroy();
        ITracer::destroy(self);
    }
}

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
    pub unsafe fn valid(&self) -> bool { self.start_type_index != Self::INVALID }
}

impl OffsetsProvider {
    #[inline]
    pub unsafe fn construct(&self) {
        *self.p().cast::<ITracer>().m() = ITracer::new();
        self.m().vptr = Ptr::new(rt::table!(OFFSETS_PROVIDER_VTABLE));
        self.m().num_imported_tables = 0;
        self.m().num_imported_globals = 0;
        self.m().num_imported_tags = 0;
        self.m().type_offsets = vector::<u32, allocator<u32>>::new();
        self.m().import_offsets = vector::<u32, allocator<u32>>::new();
        self.m().table_offsets = vector::<u32, allocator<u32>>::new();
        self.m().tag_offsets = vector::<u32, allocator<u32>>::new();
        self.m().global_offsets = vector::<u32, allocator<u32>>::new();
        self.m().element_offsets = vector::<u32, allocator<u32>>::new();
        self.m().data_offsets = vector::<u32, allocator<u32>>::new();
        self.m().string_offsets = vector::<u32, allocator<u32>>::new();
        self.m().memory_offset = 0;
        self.m().start_offset = 0;
        self.m().recgroups = vector::<OffsetsProviderRecGroup, allocator<OffsetsProviderRecGroup>>::new();
    }

    #[inline]
    pub unsafe fn type_offset(&self, offset: u32) { self.type_offsets.push_back_copy(offset); }

    #[inline]
    pub unsafe fn import_offset(&self, offset: u32) { self.import_offsets.push_back_copy(offset); }

    #[inline]
    pub unsafe fn table_offset(&self, offset: u32) { self.table_offsets.push_back_copy(offset); }

    #[inline]
    pub unsafe fn memory_offset_with_offset(&self, offset: u32) { self.m().memory_offset = offset; }

    #[inline]
    pub unsafe fn tag_offset(&self, offset: u32) { self.tag_offsets.push_back_copy(offset); }

    #[inline]
    pub unsafe fn global_offset(&self, offset: u32) { self.global_offsets.push_back_copy(offset); }

    #[inline]
    pub unsafe fn start_offset_with_offset(&self, offset: u32) { self.m().start_offset = offset; }

    #[inline]
    pub unsafe fn element_offset(&self, offset: u32) { self.element_offsets.push_back_copy(offset); }

    #[inline]
    pub unsafe fn data_offset(&self, offset: u32) { self.data_offsets.push_back_copy(offset); }

    #[inline]
    pub unsafe fn string_offset(&self, offset: u32) { self.string_offsets.push_back_copy(offset); }

    #[inline]
    pub unsafe fn rec_group_offset(&self, offset: u32, group_size: u32) {
        let start_index = self.type_offsets.size() as u32;
        self.recgroups.push_back_move(OffsetsProviderRecGroup {
            offset,
            start_type_index: start_index,
            end_type_index: start_index.wrapping_add(group_size),
        });
    }

    #[inline]
    pub unsafe fn imports_done(&self, module: Ptr<WasmModule>) {
        self.m().num_imported_tables = module.num_imported_tables;
        self.m().num_imported_globals = module.num_imported_globals;
        self.m().num_imported_tags = module.num_imported_tags;
    }

    /// Unused by this tracer:
    #[inline]
    pub unsafe fn bytes(&self, start: Ptr<u8>, count: u32) {}

    #[inline]
    pub unsafe fn description(&self, desc: Ptr<i8>) {}

    #[inline]
    pub unsafe fn description_with_length(&self, desc: Ptr<i8>, length: usize) {}

    #[inline]
    pub unsafe fn description_u32(&self, number: u32) {}

    #[inline]
    pub unsafe fn description_usize(&self, number: usize) {}

    #[inline]
    pub unsafe fn description_value_type(&self, type_: ValueType) {}

    #[inline]
    pub unsafe fn description_heap_type(&self, type_: HeapType) {}

    #[inline]
    pub unsafe fn description_function_sig(&self, sig: Ptr<FunctionSig>) {}

    #[inline]
    pub unsafe fn next_line(&self) {}

    #[inline]
    pub unsafe fn next_line_if_full(&self) {}

    #[inline]
    pub unsafe fn next_line_if_non_empty(&self) {}

    #[inline]
    pub unsafe fn initializer_expression(&self, start: Ptr<u8>, end: Ptr<u8>, expected_type: ValueType) {}

    #[inline]
    pub unsafe fn function_body(&self, func: Ptr<WasmFunction>, start: Ptr<u8>) {}

    #[inline]
    pub unsafe fn function_name(&self, func_index: u32) {}

    #[inline]
    pub unsafe fn name_section(&self, start: Ptr<u8>, end: Ptr<u8>, offset: u32) {}

    #[inline]
    // DCHECK(index < name##_offsets_.size());
    pub unsafe fn type_offset_2(&self, index: u32) -> u32 { *self.type_offsets.index_mut(index as usize) }

    #[inline]
    // DCHECK(index < name##_offsets_.size());
    pub unsafe fn import_offset_2(&self, index: u32) -> u32 { *self.import_offsets.index_mut(index as usize) }

    #[inline]
    // DCHECK(index < name##_offsets_.size());
    pub unsafe fn element_offset_2(&self, index: u32) -> u32 { *self.element_offsets.index_mut(index as usize) }

    #[inline]
    // DCHECK(index < name##_offsets_.size());
    pub unsafe fn data_offset_2(&self, index: u32) -> u32 { *self.data_offsets.index_mut(index as usize) }

    #[inline]
    // DCHECK(index < name##_offsets_.size());
    pub unsafe fn string_offset_2(&self, index: u32) -> u32 { *self.string_offsets.index_mut(index as usize) }

    #[inline]
    // DCHECK(index >= num_imported##name##s_ && index - num_imported##name##s_ < name##_offsets_.size());
    pub unsafe fn table_offset_2(&self, index: u32) -> u32 {
        *self.table_offsets.index_mut(index.wrapping_sub(self.num_imported_tables) as usize)
    }

    #[inline]
    // DCHECK(index >= num_imported##name##s_ && index - num_imported##name##s_ < name##_offsets_.size());
    pub unsafe fn tag_offset_2(&self, index: u32) -> u32 {
        *self.tag_offsets.index_mut(index.wrapping_sub(self.num_imported_tags) as usize)
    }

    #[inline]
    // DCHECK(index >= num_imported##name##s_ && index - num_imported##name##s_ < name##_offsets_.size());
    pub unsafe fn global_offset_2(&self, index: u32) -> u32 {
        *self.global_offsets.index_mut(index.wrapping_sub(self.num_imported_globals) as usize)
    }

    #[inline]
    pub unsafe fn memory_offset(&self) -> u32 { self.memory_offset }

    #[inline]
    pub unsafe fn start_offset(&self) -> u32 { self.start_offset }

    #[inline]
    pub unsafe fn recgroup(&self, index: u32) -> OffsetsProviderRecGroup {
        if index as usize >= self.recgroups.size() {
            return OffsetsProviderRecGroup::invalid();
        }
        *self.recgroups.index_mut(index as usize)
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
    type_info: ptr::null(),
    slots: OffsetsProviderVtable {
        type_offset: |p0, p1| unsafe { (*p0).type_offset(p1) },
        import_offset: |p0, p1| unsafe { (*p0).import_offset(p1) },
        imports_done: |p0, p1| unsafe { (*p0).imports_done(Ptr::new(p1)) },
        table_offset: |p0, p1| unsafe { (*p0).table_offset(p1) },
        memory_offset: |p0, p1| unsafe { (*p0).memory_offset_with_offset(p1) },
        tag_offset: |p0, p1| unsafe { (*p0).tag_offset(p1) },
        global_offset: |p0, p1| unsafe { (*p0).global_offset(p1) },
        start_offset: |p0, p1| unsafe { (*p0).start_offset_with_offset(p1) },
        element_offset: |p0, p1| unsafe { (*p0).element_offset(p1) },
        data_offset: |p0, p1| unsafe { (*p0).data_offset(p1) },
        string_offset: |p0, p1| unsafe { (*p0).string_offset(p1) },
        rec_group_offset: |p0, p1, p2| unsafe { (*p0).rec_group_offset(p1, p2) },
        bytes: |p0, p1, p2| unsafe { (*p0).bytes(Ptr::new(p1), p2) },
        description: |p0, p1| unsafe { (*p0).description(Ptr::new(p1)) },
        description_2: |p0, p1, p2| unsafe { (*p0).description_with_length(Ptr::new(p1), p2) },
        description_3: |p0, p1| unsafe { (*p0).description_u32(p1) },
        description_4: |p0, p1| unsafe { (*p0).description_usize(p1) },
        description_5: |p0, p1| unsafe { (*p0).description_value_type(rt::same_bytes(p1)) },
        description_6: |p0, p1| unsafe { (*p0).description_heap_type(rt::same_bytes(p1)) },
        description_7: |p0, p1| unsafe { (*p0).description_function_sig(Ptr::new(p1)) },
        next_line: |p0| unsafe { (*p0).next_line() },
        next_line_if_full: |p0| unsafe { (*p0).next_line_if_full() },
        next_line_if_non_empty: |p0| unsafe { (*p0).next_line_if_non_empty() },
        initializer_expression: |p0, p1, p2, p3| unsafe {
            (*p0).initializer_expression(Ptr::new(p1), Ptr::new(p2), rt::same_bytes(p3))
        },
        function_body: |p0, p1, p2| unsafe { (*p0).function_body(Ptr::new(p1), Ptr::new(p2)) },
        function_name: |p0, p1| unsafe { (*p0).function_name(p1) },
        name_section: |p0, p1, p2, p3| unsafe { (*p0).name_section(Ptr::new(p1), Ptr::new(p2), p3) },
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
    },
},));

#[inline]
pub unsafe fn allocate_offsets_provider() -> unique_ptr<OffsetsProvider, default_delete<OffsetsProvider>> {
    make_unique_offsets_provider()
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
    pub names: Ptr<NamesProvider>,
    pub used_types: SetU32Allocator,
    pub label_stack: vector<LabelInfo, allocator<LabelInfo>>,
    pub out: Ptr<MultiLineStringBuilder>,
    /// Labels use two different indexing systems: for looking them up in the
    /// name section, they're indexed by order of occurrence; for generating names
    /// like "$label0", the order in which they show up as targets of branch
    /// instructions is used for generating consecutive names.
    /// (This is legacy wasmparser behavior; we could change it.)
    pub label_occurrence_index: u32,
    pub label_generation_index: u32,
}

rt::derives!(FunctionBodyDisassembler, base: WasmDecoder<FullValidationTag, { DecodingMode::FunctionBody as u32 }>);

impl FunctionBodyDisassembler {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_BODY_DISASSEMBLER_VTABLE));
        self.label_stack.destroy();
        self.used_types.destroy_2();
        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::destroy(self);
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
        &self,
        zone: Ptr<Zone>,
        module: Ptr<WasmModule>,
        func_index: u32,
        detected: Ptr<WasmDetectedFeatures>,
        sig: Ptr<FunctionSig>,
        start: Ptr<u8>,
        end: Ptr<u8>,
        offset: u32,
        wire_bytes: ModuleWireBytes,
        names: Ptr<NamesProvider>,
    ) {
        WasmDecoder::<FullValidationTag, { DecodingMode::FunctionBody as u32 }>::construct_full_validation_tag_function_body(self, zone, module, WasmEnabledFeatures::all(), detected, sig, start, end, offset);
        self.m().vptr = Ptr::new(rt::table!(FUNCTION_BODY_DISASSEMBLER_VTABLE));
        self.m().func_index = func_index;
        self.m().current_opcode = EXPR_UNREACHABLE;
        self.m().wire_bytes = wire_bytes;
        self.m().names = names;
        self.used_types.construct();
        self.m().label_stack = vector::<LabelInfo, allocator<LabelInfo>>::new();
        self.m().label_occurrence_index = 0;
        self.m().label_generation_index = 0;
    }

    #[inline]
    pub unsafe fn used_types(&self) -> Ptr<SetU32Allocator> { self.used_types.p() }

    #[inline]
    pub unsafe fn label_info(&self, depth: i32) -> Ptr<LabelInfo> {
        self.label_stack.index_mut(self.label_stack.size().wrapping_sub(1).wrapping_sub(depth as usize))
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
    unsafe fn destroy(this: *mut FunctionBodyDisassembler) { FunctionBodyDisassembler::destroy(&*this) }
}

pub static FUNCTION_BODY_DISASSEMBLER_VTABLE: rt::Const<(rt::VTable<FunctionBodyDisassemblerVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: FunctionBodyDisassemblerVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            on_first_error: |p0| unsafe { Ptr::new(p0 as *mut Decoder).on_first_error() },
        },
    },));

//
// ModuleDisassembler.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleDisassembler {
    pub out: Ptr<MultiLineStringBuilder>,
    pub module: Ptr<WasmModule>,
    pub names: Ptr<NamesProvider>,
    pub wire_bytes: ModuleWireBytes,
    pub start: Ptr<u8>,
    pub zone: Zone,
    pub offsets: unique_ptr<OffsetsProvider, default_delete<OffsetsProvider>>,
    pub function_body_offsets: Ptr<vector<i32, allocator<i32>>>,
}

impl rt::Destroy for ModuleDisassembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModuleDisassembler) { ModuleDisassembler::destroy(&*this) }
}
