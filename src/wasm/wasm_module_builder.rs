// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-module-builder.cc, src/wasm/wasm-module-builder.h

use crate::lib::algorithm::any_of;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::optional_3;
use crate::lib::string_view::string_view;
use crate::lib::unordered_map::{UnorderedMapModuleTypeIndex, eq};
use crate::src::base::logging::unreachable;
use crate::src::base::macros::bit_cast;
use crate::src::base::memory::write_little_endian_value;
use crate::src::base::numerics::safe_conversions::checked_cast_i32_usize;
use crate::src::base::strong_alias::SharedFlag;
use crate::src::codegen::signature::FunctionSig;
use crate::src::common::globals::SIMD128_SIZE;
use crate::src::wasm::leb_helper::{LEBHelper, MAX_VAR_INT32_SIZE, MAX_VAR_INT64_SIZE, PADDED_VAR_INT32_SIZE};
use crate::src::wasm::local_decl_encoder::LocalDeclEncoder;
use crate::src::wasm::struct_types::{ArrayType, StructType};
use crate::src::wasm::value_type::{HeapType, ModuleTypeIndex, NO_SUPER_TYPE, TypeIndex, ValueType, WASM_FUNC_REF};
use crate::src::wasm::wasm_constants::{
    CODE_SECTION_CODE, COMPACT_IMPORT_BY_MODULE, COMPACT_IMPORT_BY_MODULE_AND_TYPE, DATA_COUNT_SECTION_CODE,
    DATA_SECTION_CODE, ELEMENT_SECTION_CODE, EXACT_CODE, EXCEPTION_ATTRIBUTE, EXPORT_SECTION_CODE,
    EXTERNAL_EXACT_FUNCTION, EXTERNAL_FUNCTION, EXTERNAL_GLOBAL, EXTERNAL_MEMORY, EXTERNAL_TABLE, EXTERNAL_TAG,
    FUNCTION_SECTION_CODE, GLOBAL_SECTION_CODE, IMPORT_SECTION_CODE, ImportExportKindCode, MEMORY_SECTION_CODE,
    NameSectionKindCode, SHARED_FLAG_CODE, START_SECTION_CODE, SectionCode, SegmentFlags, TABLE_SECTION_CODE,
    TAG_SECTION_CODE, TYPE_SECTION_CODE, UNKNOWN_SECTION_CODE, ValueTypeCode, WASM_ARRAY_TYPE_CODE,
    WASM_CONT_TYPE_CODE, WASM_DESCRIBES_CODE, WASM_DESCRIPTOR_CODE, WASM_FUNCTION_TYPE_CODE, WASM_MAGIC,
    WASM_RECURSIVE_TYPE_GROUP_CODE, WASM_STRUCT_TYPE_CODE, WASM_SUBTYPE_CODE, WASM_SUBTYPE_FINAL_CODE, WASM_VERSION,
};
use crate::src::wasm::wasm_engine::max_table_size;
use crate::src::wasm::wasm_init_expr::{WasmInitExpr, WasmInitExprOperator};
use crate::src::wasm::wasm_module::{AddressType, TypeDefinition};
use crate::src::wasm::wasm_opcodes::{
    EXPR_ANY_CONVERT_EXTERN, EXPR_ARRAY_NEW, EXPR_ARRAY_NEW_DEFAULT, EXPR_ARRAY_NEW_FIXED, EXPR_END,
    EXPR_EXTERN_CONVERT_ANY, EXPR_F32_CONST, EXPR_F64_CONST, EXPR_GLOBAL_GET, EXPR_I32_ADD, EXPR_I32_CONST,
    EXPR_I32_MUL, EXPR_I32_SUB, EXPR_I64_ADD, EXPR_I64_CONST, EXPR_I64_MUL, EXPR_I64_SUB, EXPR_LOCAL_GET,
    EXPR_LOCAL_SET, EXPR_LOCAL_TEE, EXPR_REF_FUNC, EXPR_REF_I31, EXPR_REF_NULL, EXPR_S128_CONST, EXPR_STRING_CONST,
    EXPR_STRUCT_NEW, EXPR_STRUCT_NEW_DEFAULT, EXPR_STRUCT_NEW_DEFAULT_DESC, EXPR_STRUCT_NEW_DESC, GC_PREFIX,
    SIMD_PREFIX, WasmOpcode,
};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{NewWithKind, ZoneUnorderedMapModuleTypeIndex, ZoneVector};
use rt::{Place as _, Ptr, Text as _};
#[cfg(not(feature = "libv8.so"))]
use crate::src::base::numerics::safe_conversions::checked_cast_u32_usize;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneBuffer {
    pub zone: Ptr<Zone>,
    pub buffer: Ptr<u8>,
    pub pos: Ptr<u8>,
    pub end: Ptr<u8>,
}

impl ZoneBuffer {
    pub const INITIAL_SIZE: usize = 1024;

    #[inline]
    pub unsafe fn new(zone: Ptr<Zone>, initial: usize) -> Self {
        let mut this = Self { zone, buffer: zone.allocate_array::<u8>(initial), pos: Ptr::null(), end: Ptr::null() };
        this.pos = this.buffer;
        this.end = this.buffer.add(initial);
        this
    }

    #[inline]
    pub unsafe fn write_u8(&self, x: u8) {
        self.ensure_space(1);
        let v = self.pos;
        self.m().pos = v.add(1);
        *v.m() = x;
    }

    #[inline]
    pub unsafe fn write_u32(&self, x: u32) {
        self.ensure_space(4);
        write_little_endian_value(self.pos.raw() as usize, x);
        self.m().pos = self.pos.add(4);
    }

    #[inline]
    pub unsafe fn write_u64(&self, x: usize) {
        self.ensure_space(8);
        write_little_endian_value(self.pos.raw() as usize, x);
        self.m().pos = self.pos.add(8);
    }

    #[inline]
    pub unsafe fn write_u32v(&self, val: u32) {
        self.ensure_space(MAX_VAR_INT32_SIZE);
        LEBHelper::write_u32v(self.pos.p(), val);
    }

    #[inline]
    pub unsafe fn write_u32v_module_type_index(&self, index: ModuleTypeIndex) { self.write_u32v(index.index); }

    #[inline]
    pub unsafe fn write_i32v(&self, val: i32) {
        self.ensure_space(MAX_VAR_INT32_SIZE);
        LEBHelper::write_i32v(self.pos.p(), val);
    }

    #[inline]
    pub unsafe fn write_u64v(&self, val: usize) {
        self.ensure_space(MAX_VAR_INT64_SIZE);
        LEBHelper::write_u64v(self.pos.p(), val);
    }

    #[inline]
    pub unsafe fn write_i64v(&self, val: isize) {
        self.ensure_space(MAX_VAR_INT64_SIZE);
        LEBHelper::write_i64v(self.pos.p(), val);
    }

    #[inline]
    pub unsafe fn write_size(&self, val: usize) {
        self.ensure_space(MAX_VAR_INT32_SIZE);
        rt::dcheck!(val == val as u32 as usize);
        LEBHelper::write_u32v(self.pos.p(), val as u32);
    }

    #[inline]
    pub unsafe fn write_f32(&self, val: f32) { self.write_u32(bit_cast::<u32, _>(val.p())); }

    #[inline]
    pub unsafe fn write_f64(&self, val: f64) { self.write_u64(bit_cast::<usize, _>(val.p())); }

    #[inline]
    pub unsafe fn write(&self, data: Ptr<u8>, size: usize) {
        if size == 0 {
            return;
        }
        self.ensure_space(size);
        rt::memcpy(self.pos.cast::<rt::c_void>(), data.cast::<rt::c_void>(), size);
        self.m().pos = self.pos.add(size);
    }

    #[inline]
    pub unsafe fn write_string(&self, name: string_view) {
        self.write_size(name.size());
        self.write(name.data().cast(), name.size());
    }

    #[inline]
    pub unsafe fn reserve_u32v(&self) -> usize {
        let off = self.offset();
        self.ensure_space(MAX_VAR_INT32_SIZE);
        self.m().pos = self.pos.add(MAX_VAR_INT32_SIZE);
        off
    }

    /// Patch a (padded) u32v at the given offset to be the given value.
    #[inline]
    pub unsafe fn patch_u32v(&self, offset: usize, mut val: u32) {
        let mut ptr = self.buffer.add(offset);
        let mut pos: usize = 0;
        while pos != PADDED_VAR_INT32_SIZE {
            let next = val >> 7;
            let out = (val & 0x7f) as u8;
            if pos != PADDED_VAR_INT32_SIZE - 1 {
                let v = ptr;
                ptr = v.add(1);
                *v.m() = 0x80 | out;
                val = next;
            } else {
                let v = ptr;
                ptr = v.add(1);
                *v.m() = out;
            }
            pos = pos.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn patch_u8(&self, offset: usize, val: u8) {
        rt::dcheck!(self.size() >= offset);
        *self.buffer.add(offset).m() = val;
    }

    #[inline]
    pub unsafe fn offset(&self) -> usize { rt::ptr_diff(self.pos, self.buffer) as usize }

    #[inline]
    pub unsafe fn size(&self) -> usize { rt::ptr_diff(self.pos, self.buffer) as usize }

    #[inline]
    pub unsafe fn data(&self) -> Ptr<u8> { self.buffer }

    #[inline]
    pub unsafe fn begin(&self) -> Ptr<u8> { self.buffer }

    #[inline]
    pub unsafe fn end(&self) -> Ptr<u8> { self.pos }

    #[inline]
    pub unsafe fn ensure_space(&self, size: usize) {
        if self.pos.add(size) > self.end {
            let new_size = size.wrapping_add(rt::ptr_diff(self.end, self.buffer).wrapping_mul(2) as usize);
            let new_buffer = self.zone.allocate_array::<u8>(new_size);
            rt::memcpy(
                new_buffer.cast::<rt::c_void>(),
                self.buffer.cast::<rt::c_void>(),
                rt::ptr_diff(self.pos, self.buffer) as usize,
            );
            self.m().pos = new_buffer.offset(rt::ptr_diff(self.pos, self.buffer));
            self.m().buffer = new_buffer;
            self.m().end = new_buffer.add(new_size);
        }
        rt::dcheck!(self.pos.add(size) <= self.end);
    }

    #[inline]
    pub unsafe fn truncate(&self, size: usize) {
        rt::dcheck!(self.offset() >= size);
        self.m().pos = self.buffer.add(size);
    }

    #[inline]
    pub unsafe fn pos_ptr(&self) -> Ptr<Ptr<u8>> { self.pos.p() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunctionBuilder {
    pub builder: Ptr<WasmModuleBuilder>,
    pub locals: LocalDeclEncoder,
    pub signature_index: ModuleTypeIndex,
    pub func_index: u32,
    pub body: ZoneBuffer,
    pub name: string_view,
    pub i32_temps: ZoneVector<u32>,
    pub i64_temps: ZoneVector<u32>,
    pub f32_temps: ZoneVector<u32>,
    pub f64_temps: ZoneVector<u32>,
    pub direct_calls: ZoneVector<DirectCallIndex>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DirectCallIndex {
    pub offset: usize,
    pub direct_index: u32,
}

impl WasmFunctionBuilder {
    /// Some instructions need an "s33" heaptype immediate.
    #[inline]
    pub unsafe fn emit_i32_v(&self, index: ModuleTypeIndex) { self.emit_i32_v_i32(index.index as i32); }

    /// Some instructions need a u32 type index immediate.
    #[inline]
    pub unsafe fn emit_u32_v(&self, index: ModuleTypeIndex) { self.emit_u32_v_u32(index.index); }

    #[inline]
    pub unsafe fn emit_with_u32_v(&self, opcode: WasmOpcode, index: ModuleTypeIndex) {
        self.emit_with_u32_v_u32(opcode, index.index);
    }

    #[inline]
    pub unsafe fn builder(&self) -> Ptr<WasmModuleBuilder> { self.builder }

    #[inline]
    pub unsafe fn func_index(&self) -> u32 { self.func_index }

    #[inline]
    pub unsafe fn sig_index(&self) -> ModuleTypeIndex { self.signature_index }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilder {
    pub zone: Ptr<Zone>,
    pub types: ZoneVector<TypeDefinition>,
    pub function_imports: ZoneVector<WasmFunctionImport>,
    pub global_imports: ZoneVector<WasmGlobalImport>,
    pub exports: ZoneVector<WasmModuleBuilderWasmExport>,
    pub functions: ZoneVector<Ptr<WasmFunctionBuilder>>,
    pub tables: ZoneVector<WasmModuleBuilderWasmTable>,
    pub memories: ZoneVector<WasmModuleBuilderWasmMemory>,
    pub data_segments: ZoneVector<WasmModuleBuilderWasmDataSegment>,
    pub element_segments: ZoneVector<WasmModuleBuilderWasmElemSegment>,
    pub globals: ZoneVector<WasmModuleBuilderWasmGlobal>,
    pub tags: ZoneVector<ModuleTypeIndex>,
    pub signature_map: ZoneUnorderedMapModuleTypeIndex,
    pub current_recursive_group_start: i32,
    pub recursive_groups: ZoneVector<WasmModuleBuilderRecGroup>,
    pub start_function_index: i32,
}

impl WasmModuleBuilder {
    #[inline]
    pub unsafe fn destroy(&self) { self.signature_map.destroy(); }
}

/// Static representation of wasm element segment (table initializer). This is
/// different than the version in wasm-module.h.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilderWasmElemSegment {
    pub type_: ValueType,
    pub table_index: u32,
    pub offset: WasmInitExpr,
    pub entries: ZoneVector<WasmElemSegmentEntry>,
    pub status: WasmModuleBuilderWasmElemSegmentStatus,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmModuleBuilderWasmElemSegmentStatus {
    /// copied automatically during instantiation.
    StatusActive,
    /// copied explicitly after instantiation.
    StatusPassive,
    /// purely declarative and never copied.
    StatusDeclarative,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmElemSegmentEntry {
    pub kind: WasmElemSegmentEntryKind,
    pub index: u32,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum WasmElemSegmentEntryKind {
    GlobalGetEntry,
    RefFuncEntry,
    RefNullEntry,
}

impl WasmElemSegmentEntry {
    #[inline]
    pub unsafe fn new(kind: WasmElemSegmentEntryKind, index: u32) -> Self { Self { kind, index } }
}

impl WasmModuleBuilderWasmElemSegment {
    /// Construct an active segment.
    #[inline]
    pub unsafe fn construct(&self, zone: Ptr<Zone>, type_: ValueType, table_index: u32, offset: WasmInitExpr) {
        self.m().type_ = type_;
        self.m().table_index = table_index;
        self.m().offset = offset;
        self.m().entries = ZoneVector::<WasmElemSegmentEntry>::new(zone);
        self.m().status = WasmModuleBuilderWasmElemSegmentStatus::StatusActive;
        // DCHECK(IsValidOffsetKind(offset.kind()));
    }

    /// Construct a passive or declarative segment, which has no table
    /// index or offset.
    #[inline]
    pub unsafe fn construct_with_declarative(
        &self,
        zone: Ptr<Zone>,
        type_: ValueType,
        declarative: bool,
        offset: WasmInitExpr,
    ) {
        self.m().type_ = type_;
        self.m().table_index = 0;
        self.m().offset = offset;
        self.m().entries = ZoneVector::<WasmElemSegmentEntry>::new(zone);
        self.m().status = if declarative {
            WasmModuleBuilderWasmElemSegmentStatus::StatusDeclarative
        } else {
            WasmModuleBuilderWasmElemSegmentStatus::StatusPassive
        };
        // DCHECK(IsValidOffsetKind(offset.kind()));
    }

    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.m().type_ = other.type_;
        self.m().table_index = other.table_index;
        self.m().offset = other.offset;
        self.entries.construct_move(other.entries.p());
        self.m().status = other.status;
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ImportEncoding {
    Regular,
    CompactByModule,
    CompactByModuleAndType,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunctionImport {
    pub module: string_view,
    pub name: string_view,
    pub sig_index: ModuleTypeIndex,
    pub encoding: ImportEncoding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGlobalImport {
    pub module: string_view,
    pub name: string_view,
    /// TODO(manoskouk): Extend to full value type.
    pub type_code: ValueTypeCode,
    pub mutability: bool,
    pub encoding: ImportEncoding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilderWasmExport {
    pub name: string_view,
    pub kind: ImportExportKindCode,
    /// Can be negative for re-exported imports.
    pub index: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilderWasmGlobal {
    pub type_: ValueType,
    pub mutability: bool,
    pub init: WasmInitExpr,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilderWasmTable {
    pub type_: ValueType,
    pub min_size: u32,
    pub max_size: u32,
    pub has_maximum: bool,
    pub is_shared: bool,
    pub address_type: AddressType,
    pub init: optional_3<WasmInitExpr>,
}

impl WasmModuleBuilderWasmTable {
    #[inline]
    pub unsafe fn is_table64(&self) -> bool { matches!(self.address_type, AddressType::I64) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilderWasmMemory {
    pub min_pages: u32,
    pub max_pages: u32,
    pub has_max_pages: bool,
    pub is_shared: bool,
    pub address_type: AddressType,
}

impl WasmModuleBuilderWasmMemory {
    #[inline]
    pub unsafe fn is_memory64(self) -> bool { matches!(self.address_type, AddressType::I64) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilderWasmDataSegment {
    pub data: ZoneVector<u8>,
    pub dest: u32,
    pub is_active: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilderRecGroup {
    pub start_index: u32,
    pub size: u32,
}

impl WasmModuleBuilder {
    #[inline]
    pub unsafe fn add_export(&self, name: string_view, builder: Ptr<WasmFunctionBuilder>) {
        self.add_export_import_export_kind_code(name, EXTERNAL_FUNCTION, builder.func_index());
    }

    /// Start a recursive type group; must be followed by `end_recursive_type_group()`
    /// after adding all types of the recursion group.
    #[inline]
    pub unsafe fn start_recursive_type_group(&self) {
        rt::dcheck!(self.current_recursive_group_start == -1);
        self.m().current_recursive_group_start = checked_cast_i32_usize(self.types.size());
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn end_recursive_type_group(&self) {
        // Make sure we are in a recursive group.
        rt::dcheck!(self.current_recursive_group_start != -1);
        let mut num_types_in_recgroup =
            checked_cast_u32_usize(self.types.size().wrapping_sub(self.current_recursive_group_start as usize));
        self.recursive_groups
            .emplace_back_rec_group_i32(self.current_recursive_group_start.p(), num_types_in_recgroup.p());
        self.m().current_recursive_group_start = -1;
    }

    #[inline]
    pub unsafe fn add_recursive_type_group(&self, mut start: u32, mut size: u32) {
        self.recursive_groups.emplace_back_rec_group_u32(start.p(), size.p());
    }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn get_table_type(&self, index: u32) -> ValueType { self.tables.index_mut(index as usize).type_ }

    #[inline]
    pub unsafe fn is_signature(&self, index: u32) -> bool {
        self.types.index_mut(index as usize).kind == TypeDefinition::FUNCTION
    }

    #[inline]
    pub unsafe fn is_signature_module_type_index(&self, index: ModuleTypeIndex) -> bool {
        self.is_signature(index.index)
    }

    /// Useful both for retrieving generated types, and for setting rarely-used
    /// fields on recently added types.
    /// This is UNSAFE in the sense that the pointer becomes stale if more types
    /// are added. (We could devise a more robust mechanism, but for fuzzer-only
    /// code we don't want to over-engineer it.)
    #[inline]
    pub unsafe fn get_type_unsafe(&self, index: ModuleTypeIndex) -> Ptr<TypeDefinition> {
        self.types.index_mut(index.index as usize)
    }

    #[inline]
    // DCHECK(types[index].kind == TypeDefinition::FUNCTION);
    pub unsafe fn get_signature(&self, index: u32) -> Ptr<FunctionSig> {
        self.types.index_mut(index as usize).function_sig
    }

    #[inline]
    pub unsafe fn get_signature_module_type_index(&self, index: ModuleTypeIndex) -> Ptr<FunctionSig> {
        self.get_signature(index.index)
    }

    #[inline]
    pub unsafe fn is_struct_type(&self, index: u32) -> bool {
        self.types.index_mut(index as usize).kind == TypeDefinition::STRUCT
    }

    #[inline]
    pub unsafe fn is_struct_type_module_type_index(&self, index: ModuleTypeIndex) -> bool {
        self.is_struct_type(index.index)
    }

    #[inline]
    pub unsafe fn get_struct_type(&self, index: u32) -> Ptr<StructType> {
        *self.types.index_mut(index as usize).struct_type()
    }

    #[inline]
    pub unsafe fn get_struct_type_module_type_index(&self, index: ModuleTypeIndex) -> Ptr<StructType> {
        self.get_struct_type(index.index)
    }

    #[inline]
    pub unsafe fn is_array_type(&self, index: u32) -> bool {
        self.types.index_mut(index as usize).kind == TypeDefinition::ARRAY
    }

    #[inline]
    pub unsafe fn is_array_type_module_type_index(&self, index: ModuleTypeIndex) -> bool {
        self.is_array_type(index.index)
    }

    #[inline]
    pub unsafe fn get_array_type(&self, index: u32) -> Ptr<ArrayType> {
        *self.types.index_mut(index as usize).array_type()
    }

    #[inline]
    pub unsafe fn get_array_type_module_type_index(&self, index: ModuleTypeIndex) -> Ptr<ArrayType> {
        self.get_array_type(index.index)
    }

    #[inline]
    pub unsafe fn get_super_type(&self, index: u32) -> ModuleTypeIndex {
        self.types.index_mut(index as usize).supertype
    }

    #[inline]
    pub unsafe fn has_descriptor(&self, index: ModuleTypeIndex) -> bool {
        self.types.index_mut(index.index as usize).has_descriptor()
    }

    #[inline]
    pub unsafe fn get_descriptor(&self, index: ModuleTypeIndex) -> ModuleTypeIndex {
        self.types.index_mut(index.index as usize).descriptor
    }

    #[inline]
    pub unsafe fn get_function(&self, index: u32) -> Ptr<WasmFunctionBuilder> {
        *self.functions.index_mut(index as usize)
    }

    #[inline]
    pub unsafe fn num_tags(&self) -> i32 { checked_cast_i32_usize(self.tags.size()) }

    #[inline]
    pub unsafe fn num_types(&self) -> i32 { checked_cast_i32_usize(self.types.size()) }

    #[inline]
    pub unsafe fn num_tables(&self) -> i32 { checked_cast_i32_usize(self.tables.size()) }

    #[inline]
    pub unsafe fn num_memories(&self) -> i32 { checked_cast_i32_usize(self.memories.size()) }

    #[inline]
    pub unsafe fn num_globals(&self) -> i32 { checked_cast_i32_usize(self.globals.size()) }

    #[inline]
    pub unsafe fn num_imported_functions(&self) -> i32 { checked_cast_i32_usize(self.function_imports.size()) }

    #[inline]
    pub unsafe fn num_declared_functions(&self) -> i32 { checked_cast_i32_usize(self.functions.size()) }

    #[inline]
    pub unsafe fn num_data_segments(&self) -> i32 { checked_cast_i32_usize(self.data_segments.size()) }

    #[inline]
    pub unsafe fn is_memory64(&self, index: u32) -> bool { self.memories.index_mut(index as usize).is_memory64() }

    #[inline]
    pub unsafe fn is_table64(&self, index: u32) -> bool { self.tables.index_mut(index as usize).is_table64() }

    #[inline]
    pub unsafe fn get_tag_type(&self, index: i32) -> Ptr<FunctionSig> {
        self.types.index_mut(self.tags.index_mut(index as usize).index as usize).function_sig
    }

    #[inline]
    pub unsafe fn get_global_type(&self, index: u32) -> ValueType { self.globals.index(index as usize).type_ }

    #[inline]
    pub unsafe fn is_mutable_global(&self, index: u32) -> bool { self.globals.index(index as usize).mutability }
}

impl WasmModuleBuilderWasmDataSegment {
    #[inline]
    pub unsafe fn construct_move(&self, other: Ptr<Self>) {
        self.data.construct_move(other.data.p());
        self.m().dest = other.dest;
        self.m().is_active = other.is_active;
    }

    #[inline]
    pub unsafe fn construct_copy(&self, other: Ptr<Self>) {
        self.data.construct_copy(other.data.p());
        self.m().dest = other.dest;
        self.m().is_active = other.is_active;
    }
}

impl rt::Destroy for WasmModuleBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmModuleBuilder) { WasmModuleBuilder::destroy(&*this) }
}

rt::forward!(WasmElemSegmentEntry as NewWithKind<WasmElemSegmentEntryKind, u32>: new(kind: WasmElemSegmentEntryKind, index: u32) -> Self = Self::new);

impl WasmFunctionBuilder {
    #[inline]
    pub unsafe fn signature(&self) -> Ptr<FunctionSig> {
        self.builder.types.index_mut(self.signature_index.index as usize).function_sig
    }
}

/// Emit a section code and the size as a padded varint that can be patched
/// later.
pub unsafe fn emit_section(code: SectionCode, buffer: Ptr<ZoneBuffer>) -> usize {
    // Emit the section code.
    buffer.write_u8(code as u8);
    // Emit a placeholder for the length.
    buffer.reserve_u32v()
}

/// Patch the size of a section after it's finished.
pub unsafe fn fixup_section(buffer: Ptr<ZoneBuffer>, start: usize) {
    buffer.patch_u32v(start, (*buffer).offset().wrapping_sub(start).wrapping_sub(PADDED_VAR_INT32_SIZE) as u32);
}

pub unsafe fn from_init_expr_operator(op: WasmInitExprOperator) -> WasmOpcode {
    match op {
        WasmInitExprOperator::GlobalGet => EXPR_GLOBAL_GET,
        WasmInitExprOperator::I32Const => EXPR_I32_CONST,
        WasmInitExprOperator::I64Const => EXPR_I64_CONST,
        WasmInitExprOperator::F32Const => EXPR_F32_CONST,
        WasmInitExprOperator::F64Const => EXPR_F64_CONST,
        WasmInitExprOperator::S128Const => EXPR_S128_CONST,
        WasmInitExprOperator::I32Add => EXPR_I32_ADD,
        WasmInitExprOperator::I32Sub => EXPR_I32_SUB,
        WasmInitExprOperator::I32Mul => EXPR_I32_MUL,
        WasmInitExprOperator::I64Add => EXPR_I64_ADD,
        WasmInitExprOperator::I64Sub => EXPR_I64_SUB,
        WasmInitExprOperator::I64Mul => EXPR_I64_MUL,
        WasmInitExprOperator::RefNullConst => EXPR_REF_NULL,
        WasmInitExprOperator::RefFuncConst => EXPR_REF_FUNC,
        WasmInitExprOperator::StructNew => EXPR_STRUCT_NEW,
        WasmInitExprOperator::StructNewDefault => EXPR_STRUCT_NEW_DEFAULT,
        WasmInitExprOperator::StructNewDesc => EXPR_STRUCT_NEW_DESC,
        WasmInitExprOperator::StructNewDefaultDesc => EXPR_STRUCT_NEW_DEFAULT_DESC,
        WasmInitExprOperator::ArrayNew => EXPR_ARRAY_NEW,
        WasmInitExprOperator::ArrayNewDefault => EXPR_ARRAY_NEW_DEFAULT,
        WasmInitExprOperator::ArrayNewFixed => EXPR_ARRAY_NEW_FIXED,
        WasmInitExprOperator::RefI31 => EXPR_REF_I31,
        WasmInitExprOperator::StringConst => EXPR_STRING_CONST,
        WasmInitExprOperator::AnyConvertExtern => EXPR_ANY_CONVERT_EXTERN,
        WasmInitExprOperator::ExternConvertAny => EXPR_EXTERN_CONVERT_ANY,
    }
}

pub unsafe fn write_initializer_expression_without_end(buffer: Ptr<ZoneBuffer>, init: Ptr<WasmInitExpr>) {
    match init.kind() {
        WasmInitExprOperator::I32Const => {
            buffer.write_u8(EXPR_I32_CONST as u8);
            buffer.write_i32v(*init.immediate().i32_const());
        }
        WasmInitExprOperator::I64Const => {
            buffer.write_u8(EXPR_I64_CONST as u8);
            buffer.write_i64v(*init.immediate().i64_const());
        }
        WasmInitExprOperator::F32Const => {
            buffer.write_u8(EXPR_F32_CONST as u8);
            buffer.write_f32(*init.immediate().f32_const());
        }
        WasmInitExprOperator::F64Const => {
            buffer.write_u8(EXPR_F64_CONST as u8);
            buffer.write_f64(*init.immediate().f64_const());
        }
        WasmInitExprOperator::S128Const => {
            buffer.write_u8(SIMD_PREFIX as u8);
            buffer.write_u8(EXPR_S128_CONST as u8 & 0xFF);
            buffer.write(Ptr::to(&mut init.immediate().s128_const).data_mut(), SIMD128_SIZE as usize);
        }
        WasmInitExprOperator::I32Add
        | WasmInitExprOperator::I32Sub
        | WasmInitExprOperator::I32Mul
        | WasmInitExprOperator::I64Add
        | WasmInitExprOperator::I64Sub
        | WasmInitExprOperator::I64Mul => {
            write_initializer_expression_without_end(buffer, init.operands().index(0));
            write_initializer_expression_without_end(buffer, init.operands().index(1));
            buffer.write_u8(from_init_expr_operator(init.kind()) as u8);
        }
        WasmInitExprOperator::GlobalGet => {
            buffer.write_u8(EXPR_GLOBAL_GET as u8);
            buffer.write_u32v(*init.immediate().index());
        }
        WasmInitExprOperator::RefNullConst => {
            buffer.write_u8(EXPR_REF_NULL as u8);
            if init.heap_type().encoding_needs_exact() {
                buffer.write_u8(EXACT_CODE);
            }
            buffer.write_i32v(init.heap_type().code());
        }
        WasmInitExprOperator::RefFuncConst => {
            buffer.write_u8(EXPR_REF_FUNC as u8);
            buffer.write_u32v(*init.immediate().index());
        }
        WasmInitExprOperator::StructNew
        | WasmInitExprOperator::StructNewDefault
        | WasmInitExprOperator::StructNewDesc
        | WasmInitExprOperator::StructNewDefaultDesc
        | WasmInitExprOperator::ArrayNew
        | WasmInitExprOperator::ArrayNewDefault => {
            if !init.operands().is_null() {
                let range = init.operands();
                for operand in rt::each(range.begin(), range.end()) {
                    write_initializer_expression_without_end(buffer, operand);
                }
            }
            let opcode = from_init_expr_operator(init.kind());
            rt::dcheck!(opcode as i32 >> 8 == GC_PREFIX as i32);
            rt::dcheck!((opcode & 0x80) == 0);
            buffer.write_u8(GC_PREFIX as u8);
            buffer.write_u8(opcode as u8);
            buffer.write_u32v(*init.immediate().index());
        }
        WasmInitExprOperator::ArrayNewFixed => {
            const { assert!(EXPR_ARRAY_NEW_FIXED as i32 >> 8 == GC_PREFIX as i32) };
            const { assert!((EXPR_ARRAY_NEW_FIXED as i32 & 0x80) == 0) };
            let range = init.operands();
            for operand in rt::each(range.begin(), range.end()) {
                write_initializer_expression_without_end(buffer, operand);
            }
            buffer.write_u8(GC_PREFIX as u8);
            buffer.write_u8(EXPR_ARRAY_NEW_FIXED as u8);
            buffer.write_u32v(*init.immediate().index());
            buffer.write_u32v(init.operands().size() as u32);
        }
        WasmInitExprOperator::RefI31
        | WasmInitExprOperator::AnyConvertExtern
        | WasmInitExprOperator::ExternConvertAny => {
            write_initializer_expression_without_end(buffer, init.operands().index(0));
            let opcode = from_init_expr_operator(init.kind());
            rt::dcheck!(opcode as i32 >> 8 == GC_PREFIX as i32);
            rt::dcheck!((opcode & 0x80) == 0);
            buffer.write_u8(GC_PREFIX as u8);
            buffer.write_u8(opcode as u8);
        }
        WasmInitExprOperator::StringConst => {
            buffer.write_u8(GC_PREFIX as u8);
            buffer.write_u32v(EXPR_STRING_CONST & 0xFF);
            buffer.write_u32v(*init.immediate().index());
        }
    }
}

pub unsafe fn write_initializer_expression(buffer: Ptr<ZoneBuffer>, init: Ptr<WasmInitExpr>) {
    write_initializer_expression_without_end(buffer, init);
    buffer.write_u8(EXPR_END as u8);
}

impl WasmFunctionBuilder {
    pub unsafe fn construct(&self, builder: Ptr<WasmModuleBuilder>) {
        self.m().builder = builder;
        self.m().locals = LocalDeclEncoder::new(builder.zone(), Ptr::null());
        self.m().signature_index = ModuleTypeIndex { base: TypeIndex { index: 0 } };
        self.m().func_index = builder.functions.size() as u32;
        self.m().body = ZoneBuffer::new(builder.zone(), 256);
        self.m().name = string_view::new();
        self.m().i32_temps = ZoneVector::<u32>::new(builder.zone());
        self.m().i64_temps = ZoneVector::<u32>::new(builder.zone());
        self.m().f32_temps = ZoneVector::<u32>::new(builder.zone());
        self.m().f64_temps = ZoneVector::<u32>::new(builder.zone());
        self.m().direct_calls = ZoneVector::<DirectCallIndex>::new(builder.zone());
    }

    pub unsafe fn emit_byte(&self, val: u8) { self.body.write_u8(val); }

    pub unsafe fn emit_i32_v_i32(&self, val: i32) { self.body.write_i32v(val); }

    pub unsafe fn emit_u32_v_u32(&self, val: u32) { self.body.write_u32v(val); }

    pub unsafe fn emit_u64_v(&self, val: usize) { self.body.write_u64v(val); }

    /// Building methods.
    pub unsafe fn set_signature(&self, sig: Ptr<FunctionSig>) {
        // DCHECK(!locals.has_sig());
        self.locals.set_sig(sig);
        self.m().signature_index = self.builder.add_signature(sig, true, NO_SUPER_TYPE);
    }

    pub unsafe fn set_signature_module_type_index(&self, sig_index: ModuleTypeIndex) {
        // DCHECK(!locals.has_sig());
        // DCHECK_EQ(builder->types[sig_index.index].kind, TypeDefinition::FUNCTION);
        self.m().signature_index = sig_index;
        self.locals.set_sig(self.builder.types.index_mut(sig_index.index as usize).function_sig);
    }

    // DCHECK(locals.has_sig());
    pub unsafe fn add_local(&self, type_: ValueType) -> u32 { self.locals.add_locals(1, type_) }

    pub unsafe fn emit_get_local(&self, local_index: u32) { self.emit_with_u32_v_u32(EXPR_LOCAL_GET, local_index); }

    pub unsafe fn emit_set_local(&self, local_index: u32) { self.emit_with_u32_v_u32(EXPR_LOCAL_SET, local_index); }

    pub unsafe fn emit_tee_local(&self, local_index: u32) { self.emit_with_u32_v_u32(EXPR_LOCAL_TEE, local_index); }

    pub unsafe fn emit_code_str(&self, code: Ptr<u8>, code_size: u32) { self.body.write(code, code_size as usize); }

    pub unsafe fn emit_code(&self, code: initializer_list<u8>) { self.body.write(code.begin(), code.size()); }

    pub unsafe fn emit(&self, opcode: WasmOpcode) {
        rt::dcheck!(opcode as i32 <= 0xFF);
        self.body.write_u8(opcode as u8);
    }

    pub unsafe fn emit_with_prefix(&self, opcode: WasmOpcode) {
        rt::dcheck!(opcode as i32 > 0xFF);
        if opcode as i32 > 0xFFFF {
            rt::dcheck!(SIMD_PREFIX as i32 == opcode as i32 >> 12);
            self.body.write_u8(SIMD_PREFIX as u8);
            self.body.write_u32v(opcode & 0xFFF);
        } else {
            self.body.write_u8((opcode as i32 >> 8) as u8); // Prefix.
            self.body.write_u32v(opcode & 0xff); // LEB encoded tail.
        }
    }

    pub unsafe fn emit_with_u8(&self, opcode: WasmOpcode, immediate: u8) {
        self.body.write_u8(opcode as u8);
        self.body.write_u8(immediate);
    }

    pub unsafe fn emit_with_u8_u8(&self, opcode: WasmOpcode, imm1: u8, imm2: u8) {
        self.body.write_u8(opcode as u8);
        self.body.write_u8(imm1);
        self.body.write_u8(imm2);
    }

    pub unsafe fn emit_with_i32_v(&self, opcode: WasmOpcode, immediate: i32) {
        self.body.write_u8(opcode as u8);
        self.body.write_i32v(immediate);
    }

    pub unsafe fn emit_with_u32_v_u32(&self, opcode: WasmOpcode, immediate: u32) {
        self.body.write_u8(opcode as u8);
        self.body.write_u32v(immediate);
    }
}

pub unsafe fn write_heap_type(buffer: Ptr<ZoneBuffer>, type_: HeapType) {
    if type_.encoding_needs_exact() {
        buffer.write_u8(EXACT_CODE);
    }
    buffer.write_i32v(type_.code());
}

pub unsafe fn write_value_type(buffer: Ptr<ZoneBuffer>, type_: Ptr<ValueType>) {
    buffer.write_u8(type_.value_type_code());
    if type_.encoding_needs_shared() {
        buffer.write_u8(SHARED_FLAG_CODE);
    }
    if type_.encoding_needs_heap_type() {
        write_heap_type(buffer, type_.heap_type());
    }
}

impl WasmFunctionBuilder {
    pub unsafe fn emit_heap_type(&self, type_: HeapType) { write_heap_type(self.body.p(), type_); }

    pub unsafe fn emit_value_type(&self, type_: ValueType) { write_value_type(self.body.p(), type_.p()); }

    pub unsafe fn emit_i32_const(&self, value: i32) { self.emit_with_i32_v(EXPR_I32_CONST, value); }

    pub unsafe fn emit_i64_const(&self, value: isize) {
        self.body.write_u8(EXPR_I64_CONST as u8);
        self.body.write_i64v(value);
    }

    pub unsafe fn emit_f32_const(&self, value: f32) {
        self.body.write_u8(EXPR_F32_CONST as u8);
        self.body.write_f32(value);
    }

    pub unsafe fn emit_f64_const(&self, value: f64) {
        self.body.write_u8(EXPR_F64_CONST as u8);
        self.body.write_f64(value);
    }

    pub unsafe fn emit_direct_call_index(&self, index: u32) {
        let mut call = rt::room!(DirectCallIndex);
        call.offset = self.body.size();
        call.direct_index = index;
        self.direct_calls.push_back_copy(call.p());
        let mut placeholder_bytes: [u8; MAX_VAR_INT32_SIZE] = [0; MAX_VAR_INT32_SIZE];
        self.emit_code_str(placeholder_bytes.p().cast(), rt::len(placeholder_bytes.p()) as u32);
    }

    pub unsafe fn emit_from_initializer_expression(&self, init_expr: Ptr<WasmInitExpr>) {
        write_initializer_expression(self.body.p(), init_expr);
    }

    pub unsafe fn set_name(&self, name: string_view) { self.m().name = name; }

    pub unsafe fn delete_code_after(&self, position: usize) {
        rt::dcheck!(position <= self.body.size());
        self.body.truncate(position);
    }

    pub unsafe fn write_signature(&self, buffer: Ptr<ZoneBuffer>) {
        buffer.write_u32v_module_type_index(self.signature_index);
    }

    pub unsafe fn write_body(&self, buffer: Ptr<ZoneBuffer>) {
        let locals_size = self.locals.size();
        buffer.write_size(locals_size.wrapping_add(self.body.size()));
        buffer.ensure_space(locals_size);
        let ptr = buffer.pos_ptr();
        self.locals.emit(*ptr);
        *ptr.m() = (*ptr).add(locals_size); // UGLY: manual bump of position pointer
        if self.body.size() > 0 {
            let base = (*buffer).offset();
            buffer.write(self.body.begin(), self.body.size());
            for call in rt::values(self.direct_calls.begin(), self.direct_calls.end()) {
                buffer.patch_u32v(
                    base.wrapping_add(call.offset),
                    call.direct_index.wrapping_add(self.builder.function_imports.size() as u32),
                );
            }
        }
    }
}

impl WasmModuleBuilder {
    pub unsafe fn construct(&self, zone: Ptr<Zone>) {
        self.m().zone = zone;
        self.m().types = ZoneVector::<TypeDefinition>::new(zone);
        self.m().function_imports = ZoneVector::<WasmFunctionImport>::new(zone);
        self.m().global_imports = ZoneVector::<WasmGlobalImport>::new(zone);
        self.m().exports = ZoneVector::<WasmModuleBuilderWasmExport>::new(zone);
        self.m().functions = ZoneVector::<Ptr<WasmFunctionBuilder>>::new(zone);
        self.m().tables = ZoneVector::<WasmModuleBuilderWasmTable>::new(zone);
        self.m().memories = ZoneVector::<WasmModuleBuilderWasmMemory>::new(zone);
        self.m().data_segments = ZoneVector::<WasmModuleBuilderWasmDataSegment>::new(zone);
        self.m().element_segments = ZoneVector::<WasmModuleBuilderWasmElemSegment>::new(zone);
        self.m().globals = ZoneVector::<WasmModuleBuilderWasmGlobal>::new(zone);
        self.m().tags = ZoneVector::<ModuleTypeIndex>::new(zone);
        self.signature_map.construct(zone, 0);
        self.m().current_recursive_group_start = -1;
        self.m().recursive_groups = ZoneVector::<WasmModuleBuilderRecGroup>::new(zone);
        self.m().start_function_index = -1;
    }

    pub unsafe fn add_function(&self, sig: Ptr<FunctionSig>) -> Ptr<WasmFunctionBuilder> {
        self.functions.push_back(Ptr::to(&mut self.zone.make_wasm_function_builder(self.p())));
        // Add the signature if one was provided here.
        if !sig.is_null() {
            (*self.functions.back_mut()).set_signature(sig);
        }
        *self.functions.back_mut()
    }

    pub unsafe fn add_function_module_type_index(&self, sig_index: ModuleTypeIndex) -> Ptr<WasmFunctionBuilder> {
        self.functions.push_back(Ptr::to(&mut self.zone.make_wasm_function_builder(self.p())));
        (*self.functions.back_mut()).set_signature_module_type_index(sig_index);
        *self.functions.back_mut()
    }

    pub unsafe fn add_data_segment(&self, data: Ptr<u8>, size: u32, dest: u32) {
        self.data_segments.push_back_wasm_data_segment(Ptr::to(&mut WasmModuleBuilderWasmDataSegment {
            data: ZoneVector::new(self.zone()),
            dest,
            is_active: true,
        }));
        let vec = self.data_segments.back_mut().data.p();
        for i in 0..size {
            vec.push_back_copy(data.offset(i as isize));
        }
    }

    pub unsafe fn add_passive_data_segment(&self, data: Ptr<u8>, size: u32) {
        self.data_segments.push_back_wasm_data_segment(Ptr::to(&mut WasmModuleBuilderWasmDataSegment {
            data: ZoneVector::new(self.zone()),
            dest: 0,
            is_active: false,
        }));
        let vec = self.data_segments.back_mut().data.p();
        for i in 0..size {
            vec.push_back_copy(data.offset(i as isize));
        }
    }

    /// Does not deduplicate function signatures.
    pub unsafe fn force_add_signature(
        &self,
        mut sig: Ptr<FunctionSig>,
        mut is_final: bool,
        mut supertype: ModuleTypeIndex,
    ) -> ModuleTypeIndex {
        let mut index = ModuleTypeIndex { base: TypeIndex { index: self.types.size() as u32 } };
        UnorderedMapModuleTypeIndex::emplace(&self.signature_map, sig, index.p());
        self.types.emplace_back_2(sig.p(), supertype.p(), is_final.p(), Ptr::to(&mut SharedFlag::new(false)));
        index
    }

    /// Adds the signature to the module if it does not already exist.
    pub unsafe fn add_signature(
        &self,
        sig: Ptr<FunctionSig>,
        is_final: bool,
        supertype: ModuleTypeIndex,
    ) -> ModuleTypeIndex {
        let sig_entry = UnorderedMapModuleTypeIndex::find_mut_3(&self.signature_map, sig);
        if !eq(sig_entry, UnorderedMapModuleTypeIndex::end_mut(&self.signature_map)) {
            return sig_entry.second;
        }
        self.force_add_signature(sig, is_final, supertype)
    }

    pub unsafe fn add_tag(&self, type_: Ptr<FunctionSig>) -> u32 {
        // DCHECK_EQ(0, type->return_count());
        let type_index = self.add_signature(type_, true, NO_SUPER_TYPE);
        let except_index = self.tags.size() as u32;
        self.tags.push_back_copy(type_index.p());
        except_index
    }

    pub unsafe fn add_struct_type(
        &self,
        mut type_: Ptr<StructType>,
        mut is_final: bool,
        mut supertype: ModuleTypeIndex,
    ) -> ModuleTypeIndex {
        let index = self.types.size() as u32;
        self.types.emplace_back_2(type_.p(), supertype.p(), is_final.p(), Ptr::to(&mut type_.is_shared()));
        ModuleTypeIndex { base: TypeIndex { index } }
    }

    pub unsafe fn add_array_type(
        &self,
        mut type_: Ptr<ArrayType>,
        mut is_final: bool,
        mut supertype: ModuleTypeIndex,
    ) -> ModuleTypeIndex {
        let index = self.types.size() as u32;
        self.types.emplace_back_2(type_.p(), supertype.p(), is_final.p(), Ptr::to(&mut type_.is_shared()));
        ModuleTypeIndex { base: TypeIndex { index } }
    }

    /// Increase the starting size of the table at {table_index} by {count}. Also
    /// increases the maximum table size if needed. Returns the former starting
    /// size, or the maximum uint32_t value if the maximum table size has been
    /// exceeded.
    pub unsafe fn increase_table_min_size(&self, table_index: u32, count: u32) -> u32 {
        // DCHECK_LT(table_index, tables.size());
        let old_min_size = self.tables.index_mut(table_index as usize).min_size;
        if count > max_table_size().wrapping_sub(old_min_size) {
            return u32::MAX;
        }
        self.tables.index_mut(table_index as usize).m().min_size = old_min_size.wrapping_add(count);
        self.tables.index_mut(table_index as usize).m().max_size =
            old_min_size.wrapping_add(count).max(self.tables.index_mut(table_index as usize).max_size);
        old_min_size
    }

    pub unsafe fn add_table(&self, type_: ValueType, min_size: u32) -> u32 {
        self.tables.push_back(Ptr::to(&mut WasmModuleBuilderWasmTable {
            type_,
            min_size,
            max_size: 0,
            has_maximum: false,
            is_shared: false,
            address_type: AddressType::I32,
            init: optional_3::new(),
        }));
        self.tables.size().wrapping_sub(1) as u32
    }

    pub unsafe fn add_table_with_max_size(
        &self,
        type_: ValueType,
        min_size: u32,
        max_size: u32,
        address_type: AddressType,
    ) -> u32 {
        self.tables.push_back(Ptr::to(&mut WasmModuleBuilderWasmTable {
            type_,
            min_size,
            max_size,
            has_maximum: true,
            is_shared: false,
            address_type,
            init: optional_3::new(),
        }));
        self.tables.size().wrapping_sub(1) as u32
    }

    pub unsafe fn add_table_with_max_size_wasm_init_expr(
        &self,
        type_: ValueType,
        min_size: u32,
        max_size: u32,
        mut init: WasmInitExpr,
        address_type: AddressType,
    ) -> u32 {
        self.tables.push_back(Ptr::to(&mut WasmModuleBuilderWasmTable {
            type_,
            min_size,
            max_size,
            has_maximum: true,
            is_shared: false,
            address_type,
            init: optional_3::from_value_4(init.p()),
        }));
        self.tables.size().wrapping_sub(1) as u32
    }

    pub unsafe fn add_memory(&self, min_pages: u32) -> u32 {
        self.memories.push_back(Ptr::to(&mut WasmModuleBuilderWasmMemory {
            min_pages,
            max_pages: 0,
            has_max_pages: false,
            is_shared: false,
            address_type: AddressType::I32,
        }));
        self.memories.size().wrapping_sub(1) as u32
    }

    pub unsafe fn add_memory_with_max_pages(&self, min_pages: u32, max_pages: u32) -> u32 {
        self.memories.push_back(Ptr::to(&mut WasmModuleBuilderWasmMemory {
            min_pages,
            max_pages,
            has_max_pages: true,
            is_shared: false,
            address_type: AddressType::I32,
        }));
        self.memories.size().wrapping_sub(1) as u32
    }

    pub unsafe fn add_memory64(&self, min_pages: u32) -> u32 {
        self.memories.push_back(Ptr::to(&mut WasmModuleBuilderWasmMemory {
            min_pages,
            max_pages: 0,
            has_max_pages: false,
            is_shared: false,
            address_type: AddressType::I64,
        }));
        self.memories.size().wrapping_sub(1) as u32
    }

    pub unsafe fn add_memory64_with_max_pages(&self, min_pages: u32, max_pages: u32) -> u32 {
        self.memories.push_back(Ptr::to(&mut WasmModuleBuilderWasmMemory {
            min_pages,
            max_pages,
            has_max_pages: true,
            is_shared: false,
            address_type: AddressType::I64,
        }));
        self.memories.size().wrapping_sub(1) as u32
    }

    /// Add an element segment to this {WasmModuleBuilder}. {segment}'s enties
    /// have to be initialized.
    pub unsafe fn add_element_segment(&self, segment: Ptr<WasmModuleBuilderWasmElemSegment>) -> u32 {
        self.element_segments.push_back_wasm_elem_segment(segment);
        self.element_segments.size().wrapping_sub(1) as u32
    }

    /// Helper method to create an active segment with one function. Assumes that
    /// table segment at {table_index} is typed as funcref.
    pub unsafe fn set_indirect_function(&self, table_index: u32, index_in_table: u32, mut direct_function_index: u32) {
        rt::local!(
            segment = WasmModuleBuilderWasmElemSegment::construct(
                self.zone,
                WASM_FUNC_REF.to_value_type(),
                table_index,
                WasmInitExpr::new(index_in_table as i32)
            )
        );
        segment.entries.emplace_back_4(Ptr::to(&mut WasmElemSegmentEntryKind::RefFuncEntry), direct_function_index.p());
        rt::local!(t, WasmModuleBuilderWasmElemSegment);
        self.add_element_segment({
            t.construct_move(segment);
            t
        });
    }

    /// Building methods.
    pub unsafe fn add_import_function_sig(
        &self,
        name: string_view,
        sig: Ptr<FunctionSig>,
        module: string_view,
        force_new_sig: bool,
        encoding: ImportEncoding,
    ) -> u32 {
        // DCHECK(adding_imports_allowed);
        let sig_index: ModuleTypeIndex = if force_new_sig {
            self.force_add_signature(sig, true, NO_SUPER_TYPE)
        } else {
            self.add_signature(sig, true, NO_SUPER_TYPE)
        };
        self.add_import(name, sig_index, module, encoding)
    }

    pub unsafe fn add_import(
        &self,
        name: string_view,
        sig_index: ModuleTypeIndex,
        module: string_view,
        encoding: ImportEncoding,
    ) -> u32 {
        // DCHECK(adding_imports_allowed);
        self.function_imports.push_back(Ptr::to(&mut WasmFunctionImport { module, name, sig_index, encoding }));
        self.function_imports.size().wrapping_sub(1) as u32
    }

    pub unsafe fn add_global_import(
        &self,
        name: string_view,
        type_: ValueType,
        mutability: bool,
        module: string_view,
        encoding: ImportEncoding,
    ) -> u32 {
        self.global_imports.push_back(Ptr::to(&mut WasmGlobalImport {
            module,
            name,
            type_code: type_.value_type_code(),
            mutability,
            encoding,
        }));
        self.global_imports.size().wrapping_sub(1) as u32
    }

    pub unsafe fn mark_start_function(&self, function: Ptr<WasmFunctionBuilder>) {
        self.m().start_function_index = function.func_index() as i32;
    }

    pub unsafe fn add_export_import_export_kind_code(&self, name: string_view, kind: ImportExportKindCode, index: u32) {
        rt::dcheck!(index <= i32::MAX as u32);
        self.exports.push_back(Ptr::to(&mut WasmModuleBuilderWasmExport { name, kind, index: index as i32 }));
    }

    pub unsafe fn add_exported_global(
        &self,
        type_: ValueType,
        mutability: bool,
        init: WasmInitExpr,
        name: string_view,
    ) -> u32 {
        let index = self.add_global(type_, mutability, init);
        self.add_export_import_export_kind_code(name, EXTERNAL_GLOBAL, index);
        index
    }

    pub unsafe fn export_imported_function(&self, name: string_view, import_index: i32) {
        self.exports.push_back(Ptr::to(&mut WasmModuleBuilderWasmExport {
            name,
            kind: EXTERNAL_FUNCTION,
            index: import_index.wrapping_sub(self.function_imports.size() as i32),
        }));
    }

    pub unsafe fn add_global(&self, type_: ValueType, mutability: bool, init: WasmInitExpr) -> u32 {
        self.globals.push_back(Ptr::to(&mut WasmModuleBuilderWasmGlobal { type_, mutability, init }));
        self.globals.size().wrapping_sub(1) as u32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportWriter {
    pub buffer: Ptr<ZoneBuffer>,
}

impl ImportWriter {
    #[inline]
    pub unsafe fn new(buffer: Ptr<ZoneBuffer>) -> Self { Self { buffer } }

    #[inline]
    pub unsafe fn count_groups<Import: Copy>(self, imports: Ptr<ZoneVector<Import>>) -> usize
    where
        Self: NextGroupEnd<Import>,
    {
        let mut count: usize = 0;
        let mut i: usize = 0;
        while i < imports.size() {
            count = count.wrapping_add(1);
            i = <Self as NextGroupEnd<Import>>::next_group_end(imports, i);
        }
        count
    }

    #[inline]
    pub unsafe fn write_wasm_function_import(&self, imports: Ptr<ZoneVector<WasmFunctionImport>>) {
        let mut i: usize = 0;
        let mut end: usize = 0;
        while i < imports.size() {
            end = Self::next_group_end_wasm_function_import(imports, i);
            let first = imports.index(i);
            self.buffer.write_string(first.module); // module name
            match first.encoding {
                ImportEncoding::Regular => {
                    // DCHECK_EQ(end, i + 1);
                    self.buffer.write_string(first.name); // field name
                    self.write_type_wasm_function_import(first);
                }
                ImportEncoding::CompactByModule => {
                    self.buffer.write_u8(0); // empty field name
                    self.buffer.write_u8(COMPACT_IMPORT_BY_MODULE);
                    self.buffer.write_size(end.wrapping_sub(i));
                    for j in i..end {
                        self.buffer.write_string(imports.index(j).name); // field name
                        self.write_type_wasm_function_import(imports.index(j));
                    }
                }
                ImportEncoding::CompactByModuleAndType => {
                    self.buffer.write_u8(0); // empty field name
                    self.buffer.write_u8(COMPACT_IMPORT_BY_MODULE_AND_TYPE);
                    self.write_type_wasm_function_import(first);
                    self.buffer.write_size(end.wrapping_sub(i));
                    for j in i..end {
                        self.buffer.write_string(imports.index(j).name); // field name
                    }
                }
            }
            i = end;
        }
    }

    #[inline]
    pub unsafe fn write_wasm_global_import(&self, imports: Ptr<ZoneVector<WasmGlobalImport>>) {
        let mut i: usize = 0;
        let mut end: usize = 0;
        while i < imports.size() {
            end = Self::next_group_end_wasm_global_import(imports, i);
            let first = imports.index(i);
            self.buffer.write_string(first.module); // module name
            match first.encoding {
                ImportEncoding::Regular => {
                    // DCHECK_EQ(end, i + 1);
                    self.buffer.write_string(first.name); // field name
                    self.write_type(first);
                }
                ImportEncoding::CompactByModule => {
                    self.buffer.write_u8(0); // empty field name
                    self.buffer.write_u8(COMPACT_IMPORT_BY_MODULE);
                    self.buffer.write_size(end.wrapping_sub(i));
                    for j in i..end {
                        self.buffer.write_string(imports.index(j).name); // field name
                        self.write_type(imports.index(j));
                    }
                }
                ImportEncoding::CompactByModuleAndType => {
                    self.buffer.write_u8(0); // empty field name
                    self.buffer.write_u8(COMPACT_IMPORT_BY_MODULE_AND_TYPE);
                    self.write_type(first);
                    self.buffer.write_size(end.wrapping_sub(i));
                    for j in i..end {
                        self.buffer.write_string(imports.index(j).name); // field name
                    }
                }
            }
            i = end;
        }
    }

    #[inline]
    pub unsafe fn next_group_end_wasm_function_import(imports: Ptr<ZoneVector<WasmFunctionImport>>, i: usize) -> usize {
        let first = imports.index(i);
        let mut j = i.wrapping_add(1);
        if matches!(first.encoding, ImportEncoding::Regular) {
            return j;
        }
        while j < imports.size()
            && imports.index(j).encoding == first.encoding
            && crate::lib::string_view::eq(imports.index(j).module, first.module)
            && (matches!(first.encoding, ImportEncoding::CompactByModule)
                || Self::same_type_wasm_function_import(imports.index(j), first))
        {
            j += 1;
        }
        j
    }

    #[inline]
    pub unsafe fn next_group_end_wasm_global_import(imports: Ptr<ZoneVector<WasmGlobalImport>>, i: usize) -> usize {
        let first = imports.index(i);
        let mut j = i.wrapping_add(1);
        if matches!(first.encoding, ImportEncoding::Regular) {
            return j;
        }
        while j < imports.size()
            && imports.index(j).encoding == first.encoding
            && crate::lib::string_view::eq(imports.index(j).module, first.module)
            && (matches!(first.encoding, ImportEncoding::CompactByModule) || Self::same_type(imports.index(j), first))
        {
            j += 1;
        }
        j
    }

    #[inline]
    pub unsafe fn same_type(a: Ptr<WasmGlobalImport>, b: Ptr<WasmGlobalImport>) -> bool {
        a.type_code == b.type_code && a.mutability == b.mutability
    }

    #[inline]
    pub unsafe fn same_type_wasm_function_import(a: Ptr<WasmFunctionImport>, b: Ptr<WasmFunctionImport>) -> bool {
        a.sig_index.eq(b.sig_index)
    }

    #[inline]
    pub unsafe fn write_type(&self, import: Ptr<WasmGlobalImport>) {
        self.buffer.write_u8(EXTERNAL_GLOBAL);
        self.buffer.write_u8(import.type_code);
        self.buffer.write_u8(if import.mutability { 1i32 } else { 0i32 } as u8);
    }

    #[inline]
    pub unsafe fn write_type_wasm_function_import(&self, import: Ptr<WasmFunctionImport>) {
        self.buffer.write_u8(EXTERNAL_FUNCTION);
        self.buffer.write_u32v_module_type_index(import.sig_index);
    }
}

pub trait NextGroupEnd<Import>: Sized {
    unsafe fn next_group_end(imports: Ptr<ZoneVector<Import>>, i: usize) -> usize;
}

rt::forward!(ImportWriter as NextGroupEnd<WasmFunctionImport>: next_group_end(imports: Ptr<ZoneVector<WasmFunctionImport>>, i: usize) -> usize = Self::next_group_end_wasm_function_import);
rt::forward!(ImportWriter as NextGroupEnd<WasmGlobalImport>: next_group_end(imports: Ptr<ZoneVector<WasmGlobalImport>>, i: usize) -> usize = Self::next_group_end_wasm_global_import);

impl WasmModuleBuilder {
    /// Writing methods.
    pub unsafe fn write_to(&self, buffer: Ptr<ZoneBuffer>) {
        // == Emit magic =============================================================
        buffer.write_u32(WASM_MAGIC);
        buffer.write_u32(WASM_VERSION);
        // == Emit types =============================================================
        // Check that the last `start_recursive_type_group()` was followed by
        // `end_recursive_type_group()`.
        rt::dcheck!(-1 == self.current_recursive_group_start);
        if !self.types.empty() {
            let start = emit_section(TYPE_SECTION_CODE, buffer);
            // Every recursion group occupies one type entry.
            let mut type_count = self.types.size().wrapping_add(self.recursive_groups.size());
            // Types inside recursion groups occupy no additional type entry.
            for at_1 in rt::each(self.recursive_groups.begin(), self.recursive_groups.end()) {
                let size = at_1.size;
                type_count = type_count.wrapping_sub(size as usize);
            }
            buffer.write_size(type_count);
            let mut next_rec_group: Ptr<WasmModuleBuilderRecGroup> =
                if self.recursive_groups.empty() { Ptr::null() } else { self.recursive_groups.data() };
            let mut i: u32 = 0;
            while (i as usize) < self.types.size() {
                // Note: while loop, because recgroups can be empty.
                while !next_rec_group.is_null() && i == next_rec_group.start_index {
                    buffer.write_u8(WASM_RECURSIVE_TYPE_GROUP_CODE);
                    buffer.write_u32v(next_rec_group.size);
                    next_rec_group = if next_rec_group == self.recursive_groups.back() {
                        Ptr::null()
                    } else {
                        next_rec_group.add(1)
                    };
                }
                let type_ = self.types.index(i as usize);
                if type_.supertype.valid() {
                    buffer.write_u8(if type_.is_final { WASM_SUBTYPE_FINAL_CODE } else { WASM_SUBTYPE_CODE });
                    buffer.write_u8(1);
                    buffer.write_u32v_module_type_index(type_.supertype);
                } else if !type_.is_final {
                    buffer.write_u8(WASM_SUBTYPE_CODE);
                    buffer.write_u8(0);
                }
                if *type_.is_shared.to_ref() {
                    buffer.write_u8(SHARED_FLAG_CODE);
                }
                if type_.is_descriptor() {
                    buffer.write_u8(WASM_DESCRIBES_CODE);
                    buffer.write_u32v_module_type_index(type_.describes);
                }
                if type_.has_descriptor() {
                    buffer.write_u8(WASM_DESCRIPTOR_CODE);
                    buffer.write_u32v_module_type_index(type_.descriptor);
                }
                match type_.kind {
                    TypeDefinition::FUNCTION => {
                        let sig = type_.function_sig;
                        buffer.write_u8(WASM_FUNCTION_TYPE_CODE);
                        buffer.write_size(sig.parameter_count());
                        let range = sig.parameters();
                        for param in rt::values(range.begin(), range.end()) {
                            write_value_type(buffer, param.p());
                        }
                        buffer.write_size(sig.return_count());
                        let range_2 = sig.returns();
                        for ret_ in rt::values(range_2.begin(), range_2.end()) {
                            write_value_type(buffer, ret_.p());
                        }
                    }
                    TypeDefinition::STRUCT => {
                        let struct_type = *type_.struct_type();
                        buffer.write_u8(WASM_STRUCT_TYPE_CODE);
                        buffer.write_size(struct_type.field_count() as usize);
                        let mut j: u32 = 0;
                        while j < struct_type.field_count() {
                            write_value_type(buffer, Ptr::to(&mut struct_type.field(j)));
                            buffer.write_u8(if struct_type.mutability(j) { 1i32 } else { 0i32 } as u8);
                            j += 1;
                        }
                    }
                    TypeDefinition::ARRAY => {
                        let array_type = *type_.array_type();
                        buffer.write_u8(WASM_ARRAY_TYPE_CODE);
                        write_value_type(buffer, Ptr::to(&mut array_type.element_type()));
                        buffer.write_u8(if array_type.mutability() { 1i32 } else { 0i32 } as u8);
                    }
                    TypeDefinition::CONT => {
                        let cont_type = *type_.cont_type();
                        buffer.write_u8(WASM_CONT_TYPE_CODE);
                        buffer.write_u32v_module_type_index(cont_type.contfun_typeindex());
                    }
                    _ => {}
                }
                i = i.wrapping_add(1);
            }
            // Handle empty recursion groups defined after all types.
            while !next_rec_group.is_null() {
                // DCHECK_EQ(types.size(), next_rec_group->start_index);
                rt::dcheck!(0 == next_rec_group.size);
                buffer.write_u8(WASM_RECURSIVE_TYPE_GROUP_CODE);
                buffer.write_u32v(0);
                if next_rec_group == self.recursive_groups.back() {
                    break;
                }
                next_rec_group = next_rec_group.add(1);
            }
            fixup_section(buffer, start);
        }
        // == Emit imports ===========================================================
        if self.global_imports.size().wrapping_add(self.function_imports.size()) > 0 {
            let start = emit_section(IMPORT_SECTION_CODE, buffer);
            let writer = ImportWriter::new(buffer);
            buffer.write_size(
                writer
                    .count_groups(self.global_imports.p())
                    .wrapping_add(writer.count_groups(self.function_imports.p())),
            );
            writer.write_wasm_global_import(self.global_imports.p());
            writer.write_wasm_function_import(self.function_imports.p());
            fixup_section(buffer, start);
        }
        // == Emit function signatures ===============================================
        let mut num_function_names: u32 = 0;
        if !self.functions.empty() {
            let start = emit_section(FUNCTION_SECTION_CODE, buffer);
            buffer.write_size(self.functions.size());
            for function in rt::values(self.functions.begin(), self.functions.end()) {
                function.write_signature(buffer);
                if !function.name.empty() {
                    num_function_names = num_function_names.wrapping_add(1);
                }
            }
            fixup_section(buffer, start);
        }
        // == Emit tables ============================================================
        if !self.tables.empty() {
            let start = emit_section(TABLE_SECTION_CODE, buffer);
            buffer.write_size(self.tables.size());
            for table in rt::each(self.tables.begin(), self.tables.end()) {
                if table.init.to_bool_2() {
                    buffer.write_u8(0x40); // table-with-initializer
                    buffer.write_u8(0); // reserved byte
                }
                write_value_type(buffer, table.type_.p());
                let limits_byte = (if table.is_table64() { 4i32 } else { 0i32 }
                    | if table.is_shared { 2 } else { 0 }
                    | if table.has_maximum { 1 } else { 0 }) as u8;
                buffer.write_u8(limits_byte);
                let write_val_to_buffer = move |val: u32| {
                    if table.is_table64() {
                        buffer.write_u64v(val as usize);
                    } else {
                        buffer.write_u32v(val);
                    }
                };
                write_val_to_buffer(table.min_size);
                if table.has_maximum {
                    write_val_to_buffer(table.max_size);
                }
                if table.init.to_bool_2() {
                    write_initializer_expression(buffer, table.init.deref_2());
                }
            }
            fixup_section(buffer, start);
        }
        // == Emit memory declaration ================================================
        if !self.memories.empty() {
            let start = emit_section(MEMORY_SECTION_CODE, buffer);
            buffer.write_size(self.memories.size());
            for memory in rt::each(self.memories.begin(), self.memories.end()) {
                let limits_byte = (if memory.is_memory64() { 4i32 } else { 0i32 }
                    | if memory.is_shared { 2 } else { 0 }
                    | if memory.has_max_pages { 1 } else { 0 }) as u8;
                buffer.write_u8(limits_byte);
                let write_val_to_buffer = move |val: u32| {
                    if memory.is_memory64() {
                        buffer.write_u64v(val as usize);
                    } else {
                        buffer.write_u32v(val);
                    }
                };
                write_val_to_buffer(memory.min_pages);
                if memory.has_max_pages {
                    write_val_to_buffer(memory.max_pages);
                }
            }
            fixup_section(buffer, start);
        }
        // == Emit event section =====================================================
        if !self.tags.empty() {
            let start = emit_section(TAG_SECTION_CODE, buffer);
            buffer.write_size(self.tags.size());
            for type_ in rt::values(self.tags.begin(), self.tags.end()) {
                buffer.write_u32v(EXCEPTION_ATTRIBUTE);
                buffer.write_u32v_module_type_index(type_);
            }
            fixup_section(buffer, start);
        }
        // == Emit globals ===========================================================
        if !self.globals.empty() {
            let start = emit_section(GLOBAL_SECTION_CODE, buffer);
            buffer.write_size(self.globals.size());
            for global in rt::each(self.globals.begin(), self.globals.end()) {
                write_value_type(buffer, global.type_.p());
                buffer.write_u8(if global.mutability { 1i32 } else { 0i32 } as u8);
                write_initializer_expression(buffer, global.init.p());
            }
            fixup_section(buffer, start);
        }
        // == Emit exports ===========================================================
        if !self.exports.empty() {
            let start = emit_section(EXPORT_SECTION_CODE, buffer);
            buffer.write_size(self.exports.size());
            for ex in rt::values(self.exports.begin(), self.exports.end()) {
                buffer.write_string(ex.name);
                buffer.write_u8(ex.kind);
                match ex.kind {
                    EXTERNAL_FUNCTION => {
                        buffer.write_size((ex.index as usize).wrapping_add(self.function_imports.size()));
                    }
                    EXTERNAL_GLOBAL => {
                        buffer.write_size((ex.index as usize).wrapping_add(self.global_imports.size()));
                    }
                    EXTERNAL_MEMORY | EXTERNAL_TABLE => {
                        // The WasmModuleBuilder doesn't support importing tables or memories
                        // yet, so there is no index offset to add.
                        buffer.write_size(ex.index as usize);
                    }
                    EXTERNAL_TAG | EXTERNAL_EXACT_FUNCTION => {
                        unreachable!();
                    }
                    _ => {}
                }
            }
            fixup_section(buffer, start);
        }
        // == Emit start function index ==============================================
        if self.start_function_index >= 0 {
            let start = emit_section(START_SECTION_CODE, buffer);
            buffer.write_size((self.start_function_index as usize).wrapping_add(self.function_imports.size()));
            fixup_section(buffer, start);
        }
        // == Emit element segments ==================================================
        if !self.element_segments.empty() {
            let start = emit_section(ELEMENT_SECTION_CODE, buffer);
            buffer.write_size(self.element_segments.size());
            for segment in rt::each(self.element_segments.begin(), self.element_segments.end()) {
                let is_active = matches!(segment.status, WasmModuleBuilderWasmElemSegmentStatus::StatusActive);
                // We pick the most general syntax, i.e., we always explicitly emit the
                // table index and the type, and use the expressions-as-elements syntax.
                // The initial byte is one of 0x05, 0x06, and 0x07.
                let kind_mask = if matches!(segment.status, WasmModuleBuilderWasmElemSegmentStatus::StatusActive) {
                    2i32
                } else if matches!(segment.status, WasmModuleBuilderWasmElemSegmentStatus::StatusDeclarative) {
                    3i32
                } else {
                    1i32
                } as u8;
                let expressions_as_elements_mask: u8 = 4;
                buffer.write_u8(kind_mask | expressions_as_elements_mask);
                if is_active {
                    buffer.write_u32v(segment.table_index);
                    write_initializer_expression(buffer, segment.offset.p());
                }
                write_value_type(buffer, segment.type_.p());
                buffer.write_size(segment.entries.size());
                for entry in rt::values(segment.entries.begin(), segment.entries.end()) {
                    let opcode = if matches!(entry.kind, WasmElemSegmentEntryKind::GlobalGetEntry) {
                        EXPR_GLOBAL_GET
                    } else if matches!(entry.kind, WasmElemSegmentEntryKind::RefFuncEntry) {
                        EXPR_REF_FUNC
                    } else {
                        EXPR_REF_NULL
                    } as u8;
                    buffer.write_u8(opcode);
                    buffer.write_u32v(entry.index);
                    buffer.write_u8(EXPR_END as u8);
                }
            }
            fixup_section(buffer, start);
        }
        // == Emit data segment count section ========================================
        if any_of(
            self.data_segments.begin(),
            self.data_segments.end(),
            |segment: Ptr<WasmModuleBuilderWasmDataSegment>| !segment.is_active,
        ) {
            buffer.write_u8(DATA_COUNT_SECTION_CODE as u8);
            buffer.write_u32v(1); // section length
            buffer.write_u32v(self.data_segments.size() as u32);
        }
        // == Emit code ==============================================================
        if !self.functions.empty() {
            let start = emit_section(CODE_SECTION_CODE, buffer);
            buffer.write_size(self.functions.size());
            for function in rt::values(self.functions.begin(), self.functions.end()) {
                function.write_body(buffer);
            }
            fixup_section(buffer, start);
        }
        // == Emit data segments =====================================================
        if !self.data_segments.empty() {
            let start = emit_section(DATA_SECTION_CODE, buffer);
            buffer.write_size(self.data_segments.size());
            for at_13 in rt::each(self.data_segments.begin(), self.data_segments.end()) {
                rt::local!(segment = WasmModuleBuilderWasmDataSegment::construct_copy(at_13));
                if segment.is_active {
                    buffer.write_u8(0); // linear memory segment
                    buffer.write_u8(EXPR_I32_CONST as u8); // constant expression for dest
                    buffer.write_u32v(segment.dest);
                    buffer.write_u8(EXPR_END as u8);
                } else {
                    buffer.write_u8(SegmentFlags::Passive as u8);
                }
                buffer.write_u32v(segment.data.size() as u32);
                buffer.write(segment.data.data_mut(), segment.data.size());
            }
            fixup_section(buffer, start);
        }
        // == Emit names =============================================================
        if num_function_names > 0 || !self.function_imports.empty() {
            // Emit the section code.
            buffer.write_u8(UNKNOWN_SECTION_CODE as u8);
            // Emit a placeholder for the length.
            let start = buffer.reserve_u32v();
            // Emit the section string.
            buffer.write_string(string_view::of(c"name"));
            // Emit a subsection for the function names.
            buffer.write_u8(NameSectionKindCode::FunctionCode as u8);
            // Emit a placeholder for the subsection length.
            let functions_start = buffer.reserve_u32v();
            // Emit the function names.
            // Imports are always named.
            let num_imports = self.function_imports.size() as u32;
            buffer.write_size(num_imports.wrapping_add(num_function_names) as usize);
            let mut function_index: u32 = 0;
            while function_index < num_imports {
                let import = self.function_imports.index(function_index as usize);
                // DCHECK(!import->name.empty());
                buffer.write_u32v(function_index);
                buffer.write_string(import.name);
                function_index += 1;
            }
            if num_function_names > 0 {
                for function in rt::values(self.functions.begin(), self.functions.end()) {
                    // DCHECK_EQ(function_index, function->func_index() + function_imports.size());
                    if !function.name.empty() {
                        buffer.write_u32v(function_index);
                        buffer.write_string(function.name);
                    }
                    function_index = function_index.wrapping_add(1);
                }
            }
            fixup_section(buffer, functions_start);
            fixup_section(buffer, start);
        }
    }
}
