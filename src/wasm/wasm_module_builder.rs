// Copyright 2015 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-module-builder.cc, src/wasm/wasm-module-builder.h

use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::commands::minimize_command::Call;
use crate::include::v8_local_handle::{Data, Size};
use crate::lib::string_view;
use crate::lib::array::array;
use crate::lib::initializer_list::initializer_list;
use crate::lib::optional::optional;
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;
use crate::lib::unordered_map::{UnorderedMapModuleTypeIndex, eq};
use crate::opaque::SharedFlagTag;
use crate::src::ast::ast::New;
use crate::src::ast::ast_source_ranges::Construct;
use crate::src::base::logging::unreachable;
use crate::src::base::macros::bit_cast;
use crate::src::base::memory::write_little_endian_value;
use crate::src::base::numerics::safe_conversions::{checked_cast_i32_usize, checked_cast_u32_usize};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::codegen::signature::Signature;
use crate::src::common::globals::SIMD128_SIZE;
use crate::src::copies::lib::algorithm::any_of_wasm_data_segment;
use crate::src::wasm::leb_helper::{LEBHelper, MAX_VAR_INT32_SIZE, MAX_VAR_INT64_SIZE, PADDED_VAR_INT32_SIZE};
use crate::src::wasm::local_decl_encoder::LocalDeclEncoder;
use crate::src::wasm::struct_types::{ArrayType, StructType, StructTypeBase};
use crate::src::wasm::value_type::{
    HeapType, ModuleTypeIndex, NO_SUPER_TYPE, TypeIndex, ValueType, ValueTypeBase, WASM_FUNC_REF,
};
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
use crate::src::zone::zone_containers::{ZoneUnorderedMapModuleTypeIndex, ZoneVector};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ZoneBuffer {
    pub zone: *mut Zone,
    pub buffer: *mut u8,
    pub pos: *mut u8,
    pub end: *mut u8,
}

impl ZoneBuffer {
    pub const INITIAL_SIZE: usize = 1024;

    #[inline]
    pub unsafe fn new(zone: *mut Zone, initial: usize) -> Self {
        let mut this = Self {
            zone,
            buffer: Zone::allocate_array_2::<u8>(zone, initial),
            pos: std::ptr::null_mut::<u8>(),
            end: std::ptr::null_mut::<u8>(),
        };
        this.pos = this.buffer;
        this.end = this.buffer.add(initial);
        this
    }

    #[inline]
    pub unsafe fn write_u8(this: *mut Self, x: u8) {
        Self::ensure_space(this, 1);
        let v = (*this).pos;
        (*this).pos = v.add(1);
        *v = x;
    }

    #[inline]
    pub unsafe fn write_u32(this: *mut Self, x: u32) {
        Self::ensure_space(this, 4);
        write_little_endian_value::<u32>((*this).pos as usize, x);
        (*this).pos = (*this).pos.add(4);
    }

    #[inline]
    pub unsafe fn write_u64(this: *mut Self, x: usize) {
        Self::ensure_space(this, 8);
        write_little_endian_value::<usize>((*this).pos as usize, x);
        (*this).pos = (*this).pos.add(8);
    }

    #[inline]
    pub unsafe fn write_u32v(this: *mut Self, val: u32) {
        Self::ensure_space(this, MAX_VAR_INT32_SIZE);
        LEBHelper::write_u32v(&raw mut (*this).pos, val);
    }

    #[inline]
    pub unsafe fn write_u32v_module_type_index(this: *mut Self, index: ModuleTypeIndex) {
        Self::write_u32v(this, index.base.index);
    }

    #[inline]
    pub unsafe fn write_i32v(this: *mut Self, val: i32) {
        Self::ensure_space(this, MAX_VAR_INT32_SIZE);
        LEBHelper::write_i32v(&raw mut (*this).pos, val);
    }

    #[inline]
    pub unsafe fn write_u64v(this: *mut Self, val: usize) {
        Self::ensure_space(this, MAX_VAR_INT64_SIZE);
        LEBHelper::write_u64v(&raw mut (*this).pos, val);
    }

    #[inline]
    pub unsafe fn write_i64v(this: *mut Self, val: isize) {
        Self::ensure_space(this, MAX_VAR_INT64_SIZE);
        LEBHelper::write_i64v(&raw mut (*this).pos, val);
    }

    #[inline]
    pub unsafe fn write_size(this: *mut Self, val: usize) {
        Self::ensure_space(this, MAX_VAR_INT32_SIZE);
        LEBHelper::write_u32v(&raw mut (*this).pos, val as u32);
    }

    #[inline]
    pub unsafe fn write_f32(this: *mut Self, val: f32) { Self::write_u32(this, bit_cast::<f32, u32>(&raw const val)); }

    #[inline]
    pub unsafe fn write_f64(this: *mut Self, val: f64) {
        Self::write_u64(this, bit_cast::<f64, usize>(&raw const val));
    }

    #[inline]
    pub unsafe fn write(this: *mut Self, data: *const u8, size: usize) {
        if size == 0 {
            return;
        }
        Self::ensure_space(this, size);
        rt::memcpy((*this).pos as *mut rt::c_void, data as *const rt::c_void, size);
        (*this).pos = (*this).pos.add(size);
    }

    #[inline]
    pub unsafe fn write_string(this: *mut Self, name: basic_string_view<i8, CharTraitsI8>) {
        Self::write_size(this, name.size());
        Self::write(this, name.data() as *const u8, name.size());
    }

    #[inline]
    pub unsafe fn reserve_u32v(this: *mut Self) -> usize {
        let off = Self::offset(this);
        Self::ensure_space(this, MAX_VAR_INT32_SIZE);
        (*this).pos = (*this).pos.add(MAX_VAR_INT32_SIZE);
        off
    }

    /// Patch a (padded) u32v at the given offset to be the given value.
    #[inline]
    pub unsafe fn patch_u32v(this: *mut Self, offset: usize, mut val: u32) {
        let mut ptr = (*this).buffer.add(offset);
        let mut pos: usize = 0;
        while pos != PADDED_VAR_INT32_SIZE {
            let next = val >> 7;
            let out = (val & 0x7f) as u8;
            if pos != PADDED_VAR_INT32_SIZE - 1 {
                let v = ptr;
                ptr = v.add(1);
                *v = 0x80 | out;
                val = next;
            } else {
                let v = ptr;
                ptr = v.add(1);
                *v = out;
            }
            pos = pos.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn patch_u8(this: *mut Self, offset: usize, val: u8) { *(*this).buffer.add(offset) = val; }

    #[inline]
    pub unsafe fn offset(this: *const Self) -> usize { rt::ptr_diff((*this).pos, (*this).buffer) as usize }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize { rt::ptr_diff((*this).pos, (*this).buffer) as usize }

    #[inline]
    pub unsafe fn data(this: *const Self) -> *mut u8 { (*this).buffer }

    #[inline]
    pub unsafe fn begin(this: *const Self) -> *mut u8 { (*this).buffer }

    #[inline]
    pub unsafe fn end(this: *const Self) -> *mut u8 { (*this).pos }

    #[inline]
    pub unsafe fn ensure_space(this: *mut Self, size: usize) {
        if (*this).pos.add(size) > (*this).end {
            let new_size = size.wrapping_add(rt::ptr_diff((*this).end, (*this).buffer).wrapping_mul(2) as usize);
            let new_buffer = Zone::allocate_array_2::<u8>((*this).zone, new_size);
            rt::memcpy(
                new_buffer as *mut rt::c_void,
                (*this).buffer as *const rt::c_void,
                rt::ptr_diff((*this).pos, (*this).buffer) as usize,
            );
            (*this).pos = new_buffer.offset(rt::ptr_diff((*this).pos, (*this).buffer));
            (*this).buffer = new_buffer;
            (*this).end = new_buffer.add(new_size);
        }
    }

    #[inline]
    pub unsafe fn truncate(this: *mut Self, size: usize) { (*this).pos = (*this).buffer.add(size); }

    #[inline]
    pub unsafe fn pos_ptr(this: *mut Self) -> *mut *mut u8 { &raw mut (*this).pos }
}

impl Size for ZoneBuffer {
    #[inline(always)]
    unsafe fn size(this: *const Self) -> usize { ZoneBuffer::size(this) }
}

impl Data<*const ZoneBuffer, *mut u8> for ZoneBuffer {
    #[inline(always)]
    unsafe fn data(this: *const Self) -> *mut u8 { ZoneBuffer::data(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmFunctionBuilder {
    pub builder: *mut WasmModuleBuilder,
    pub locals: LocalDeclEncoder,
    pub signature_index: ModuleTypeIndex,
    pub func_index: u32,
    pub body: ZoneBuffer,
    pub name: basic_string_view<i8, CharTraitsI8>,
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
    pub unsafe fn emit_i32_v(this: *mut Self, index: ModuleTypeIndex) {
        Self::emit_i32_v_i32(this, index.base.index as i32);
    }

    /// Some instructions need a u32 type index immediate.
    #[inline]
    pub unsafe fn emit_u32_v(this: *mut Self, index: ModuleTypeIndex) { Self::emit_u32_v_u32(this, index.base.index); }

    #[inline]
    pub unsafe fn emit_with_u32_v(this: *mut Self, opcode: WasmOpcode, index: ModuleTypeIndex) {
        Self::emit_with_u32_v_u32(this, opcode, index.base.index);
    }

    #[inline]
    pub unsafe fn builder(this: *const Self) -> *mut WasmModuleBuilder { (*this).builder }

    #[inline]
    pub unsafe fn func_index(this: *const Self) -> u32 { (*this).func_index }

    #[inline]
    pub unsafe fn sig_index(this: *const Self) -> ModuleTypeIndex { (*this).signature_index }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilder {
    pub zone: *mut Zone,
    pub types: ZoneVector<TypeDefinition>,
    pub function_imports: ZoneVector<WasmFunctionImport>,
    pub global_imports: ZoneVector<WasmGlobalImport>,
    pub exports: ZoneVector<WasmModuleBuilderWasmExport>,
    pub functions: ZoneVector<*mut WasmFunctionBuilder>,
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
    pub unsafe fn destroy(this: *mut Self) { ZoneUnorderedMapModuleTypeIndex::destroy(&raw mut (*this).signature_map); }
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
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        type_: ValueType,
        table_index: u32,
        offset: WasmInitExpr,
    ) {
        (*this).type_ = type_;
        (*this).table_index = table_index;
        (*this).offset = offset;
        (*this).entries = ZoneVector::<WasmElemSegmentEntry>::new(zone);
        (*this).status = WasmModuleBuilderWasmElemSegmentStatus::StatusActive;
    }

    /// Construct a passive or declarative segment, which has no table
    /// index or offset.
    #[inline]
    pub unsafe fn construct_with_declarative(
        this: *mut Self,
        zone: *mut Zone,
        type_: ValueType,
        declarative: bool,
        offset: WasmInitExpr,
    ) {
        (*this).type_ = type_;
        (*this).table_index = 0;
        (*this).offset = offset;
        (*this).entries = ZoneVector::<WasmElemSegmentEntry>::new(zone);
        (*this).status = if declarative {
            WasmModuleBuilderWasmElemSegmentStatus::StatusDeclarative
        } else {
            WasmModuleBuilderWasmElemSegmentStatus::StatusPassive
        };
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).type_ = (*p1).type_;
        (*this).table_index = (*p1).table_index;
        (*this).offset = (*p1).offset;
        ZoneVector::<WasmElemSegmentEntry>::construct_move(&raw mut (*this).entries, &raw mut (*p1).entries);
        (*this).status = (*p1).status;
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
    pub module: basic_string_view<i8, CharTraitsI8>,
    pub name: basic_string_view<i8, CharTraitsI8>,
    pub sig_index: ModuleTypeIndex,
    pub encoding: ImportEncoding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmGlobalImport {
    pub module: basic_string_view<i8, CharTraitsI8>,
    pub name: basic_string_view<i8, CharTraitsI8>,
    /// TODO(manoskouk): Extend to full value type.
    pub type_code: ValueTypeCode,
    pub mutability: bool,
    pub encoding: ImportEncoding,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilderWasmExport {
    pub name: basic_string_view<i8, CharTraitsI8>,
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
    pub init: optional<WasmInitExpr>,
}

impl WasmModuleBuilderWasmTable {
    #[inline]
    pub unsafe fn is_table64(this: *const Self) -> bool { matches!((*this).address_type, AddressType::I64) }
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
    pub unsafe fn add_export(
        this: *mut Self,
        name: basic_string_view<i8, CharTraitsI8>,
        builder: *mut WasmFunctionBuilder,
    ) {
        Self::add_export_import_export_kind_code(
            this,
            name,
            EXTERNAL_FUNCTION,
            WasmFunctionBuilder::func_index(builder),
        );
    }

    /// Start a recursive type group; must be followed by `end_recursive_type_group()`
    /// after adding all types of the recursion group.
    #[inline]
    pub unsafe fn start_recursive_type_group(this: *mut Self) {
        (*this).current_recursive_group_start =
            checked_cast_i32_usize(ZoneVector::<TypeDefinition>::size(&raw const (*this).types));
    }

    #[cfg(feature = "unittests")]
    #[inline]
    pub unsafe fn end_recursive_type_group(this: *mut Self) {
        // Make sure we are in a recursive group.
        let mut num_types_in_recgroup = checked_cast_u32_usize(
            ZoneVector::<TypeDefinition>::size(&raw const (*this).types)
                .wrapping_sub((*this).current_recursive_group_start as usize),
        );
        ZoneVector::<WasmModuleBuilderRecGroup>::emplace_back_u32_ref_i32(
            &raw mut (*this).recursive_groups,
            &raw mut (*this).current_recursive_group_start,
            &raw mut num_types_in_recgroup,
        );
        (*this).current_recursive_group_start = -1;
    }

    #[inline]
    pub unsafe fn add_recursive_type_group(this: *mut Self, mut start: u32, mut size: u32) {
        ZoneVector::<WasmModuleBuilderRecGroup>::emplace_back_u32_ref_u32(
            &raw mut (*this).recursive_groups,
            &raw mut start,
            &raw mut size,
        );
    }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn get_table_type(this: *mut Self, index: u32) -> ValueType {
        (*ZoneVector::<WasmModuleBuilderWasmTable>::index(&raw mut (*this).tables, index as usize)).type_
    }

    #[inline]
    pub unsafe fn is_signature(this: *mut Self, index: u32) -> bool {
        (*ZoneVector::<TypeDefinition>::index(&raw mut (*this).types, index as usize)).kind == TypeDefinition::FUNCTION
    }

    #[inline]
    pub unsafe fn is_signature_module_type_index(this: *mut Self, index: ModuleTypeIndex) -> bool {
        Self::is_signature(this, index.base.index)
    }

    /// Useful both for retrieving generated types, and for setting rarely-used
    /// fields on recently added types.
    /// This is UNSAFE in the sense that the pointer becomes stale if more types
    /// are added. (We could devise a more robust mechanism, but for fuzzer-only
    /// code we don't want to over-engineer it.)
    #[inline]
    pub unsafe fn get_type_unsafe(this: *mut Self, index: ModuleTypeIndex) -> *mut TypeDefinition {
        ZoneVector::<TypeDefinition>::index(&raw mut (*this).types, index.base.index as usize)
    }

    #[inline]
    pub unsafe fn get_signature(this: *mut Self, index: u32) -> *const Signature<ValueType> {
        (*ZoneVector::<TypeDefinition>::index(&raw mut (*this).types, index as usize)).function_sig
    }

    #[inline]
    pub unsafe fn get_signature_module_type_index(
        this: *mut Self,
        index: ModuleTypeIndex,
    ) -> *const Signature<ValueType> {
        Self::get_signature(this, index.base.index)
    }

    #[inline]
    pub unsafe fn is_struct_type(this: *mut Self, index: u32) -> bool {
        (*ZoneVector::<TypeDefinition>::index(&raw mut (*this).types, index as usize)).kind == TypeDefinition::STRUCT
    }

    #[inline]
    pub unsafe fn is_struct_type_module_type_index(this: *mut Self, index: ModuleTypeIndex) -> bool {
        Self::is_struct_type(this, index.base.index)
    }

    #[inline]
    pub unsafe fn get_struct_type(this: *mut Self, index: u32) -> *const StructType {
        *(*ZoneVector::<TypeDefinition>::index(&raw mut (*this).types, index as usize)).struct_type()
    }

    #[inline]
    pub unsafe fn get_struct_type_module_type_index(this: *mut Self, index: ModuleTypeIndex) -> *const StructType {
        Self::get_struct_type(this, index.base.index)
    }

    #[inline]
    pub unsafe fn is_array_type(this: *mut Self, index: u32) -> bool {
        (*ZoneVector::<TypeDefinition>::index(&raw mut (*this).types, index as usize)).kind == TypeDefinition::ARRAY
    }

    #[inline]
    pub unsafe fn is_array_type_module_type_index(this: *mut Self, index: ModuleTypeIndex) -> bool {
        Self::is_array_type(this, index.base.index)
    }

    #[inline]
    pub unsafe fn get_array_type(this: *mut Self, index: u32) -> *const ArrayType {
        *(*ZoneVector::<TypeDefinition>::index(&raw mut (*this).types, index as usize)).array_type()
    }

    #[inline]
    pub unsafe fn get_array_type_module_type_index(this: *mut Self, index: ModuleTypeIndex) -> *const ArrayType {
        Self::get_array_type(this, index.base.index)
    }

    #[inline]
    pub unsafe fn get_super_type(this: *mut Self, index: u32) -> ModuleTypeIndex {
        (*ZoneVector::<TypeDefinition>::index(&raw mut (*this).types, index as usize)).supertype
    }

    #[inline]
    pub unsafe fn has_descriptor(this: *mut Self, index: ModuleTypeIndex) -> bool {
        TypeDefinition::has_descriptor(ZoneVector::<TypeDefinition>::index(
            &raw mut (*this).types,
            index.base.index as usize,
        ))
    }

    #[inline]
    pub unsafe fn get_descriptor(this: *mut Self, index: ModuleTypeIndex) -> ModuleTypeIndex {
        (*ZoneVector::<TypeDefinition>::index(&raw mut (*this).types, index.base.index as usize)).descriptor
    }

    #[inline]
    pub unsafe fn get_function(this: *mut Self, index: u32) -> *mut WasmFunctionBuilder {
        *ZoneVector::<*mut WasmFunctionBuilder>::index(&raw mut (*this).functions, index as usize)
    }

    #[inline]
    pub unsafe fn num_tags(this: *mut Self) -> i32 {
        checked_cast_i32_usize(ZoneVector::<ModuleTypeIndex>::size(&raw const (*this).tags))
    }

    #[inline]
    pub unsafe fn num_types(this: *mut Self) -> i32 {
        checked_cast_i32_usize(ZoneVector::<TypeDefinition>::size(&raw const (*this).types))
    }

    #[inline]
    pub unsafe fn num_tables(this: *mut Self) -> i32 {
        checked_cast_i32_usize(ZoneVector::<WasmModuleBuilderWasmTable>::size(&raw const (*this).tables))
    }

    #[inline]
    pub unsafe fn num_memories(this: *mut Self) -> i32 {
        checked_cast_i32_usize(ZoneVector::<WasmModuleBuilderWasmMemory>::size(&raw const (*this).memories))
    }

    #[inline]
    pub unsafe fn num_globals(this: *mut Self) -> i32 {
        checked_cast_i32_usize(ZoneVector::<WasmModuleBuilderWasmGlobal>::size(&raw const (*this).globals))
    }

    #[inline]
    pub unsafe fn num_imported_functions(this: *mut Self) -> i32 {
        checked_cast_i32_usize(ZoneVector::<WasmFunctionImport>::size(&raw const (*this).function_imports))
    }

    #[inline]
    pub unsafe fn num_declared_functions(this: *mut Self) -> i32 {
        checked_cast_i32_usize(ZoneVector::<*mut WasmFunctionBuilder>::size(&raw const (*this).functions))
    }

    #[inline]
    pub unsafe fn num_data_segments(this: *mut Self) -> i32 {
        checked_cast_i32_usize(ZoneVector::<WasmModuleBuilderWasmDataSegment>::size(&raw const (*this).data_segments))
    }

    #[inline]
    pub unsafe fn is_memory64(this: *mut Self, index: u32) -> bool {
        (*ZoneVector::<WasmModuleBuilderWasmMemory>::index(&raw mut (*this).memories, index as usize)).is_memory64()
    }

    #[inline]
    pub unsafe fn is_table64(this: *mut Self, index: u32) -> bool {
        WasmModuleBuilderWasmTable::is_table64(ZoneVector::<WasmModuleBuilderWasmTable>::index(
            &raw mut (*this).tables,
            index as usize,
        ))
    }

    #[inline]
    pub unsafe fn get_tag_type(this: *mut Self, index: i32) -> *const Signature<ValueType> {
        (*ZoneVector::<TypeDefinition>::index(
            &raw mut (*this).types,
            (*(ZoneVector::<ModuleTypeIndex>::index(&raw mut (*this).tags, index as usize) as *mut TypeIndex)).index
                as usize,
        ))
        .function_sig
    }

    #[inline]
    pub unsafe fn get_global_type(this: *const Self, index: u32) -> ValueType {
        (*ZoneVector::<WasmModuleBuilderWasmGlobal>::index_const(&raw const (*this).globals, index as usize)).type_
    }

    #[inline]
    pub unsafe fn is_mutable_global(this: *const Self, index: u32) -> bool {
        (*ZoneVector::<WasmModuleBuilderWasmGlobal>::index_const(&raw const (*this).globals, index as usize)).mutability
    }
}

impl WasmModuleBuilderWasmDataSegment {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        ZoneVector::<u8>::construct_copy(&raw mut (*this).data, &raw const (*p1).data);
        (*this).dest = (*p1).dest;
        (*this).is_active = (*p1).is_active;
    }

    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        ZoneVector::<u8>::construct_move(&raw mut (*this).data, &raw mut (*p1).data);
        (*this).dest = (*p1).dest;
        (*this).is_active = (*p1).is_active;
    }
}

impl rt::Destroy for WasmModuleBuilder {
    #[inline(always)]
    unsafe fn destroy(this: *mut WasmModuleBuilder) { WasmModuleBuilder::destroy(this) }
}

impl New<WasmElemSegmentEntryKind, u32> for WasmElemSegmentEntry {
    #[inline(always)]
    unsafe fn new(kind: WasmElemSegmentEntryKind, index: u32) -> Self { WasmElemSegmentEntry::new(kind, index) }
}

impl ConstructCopy<*mut WasmModuleBuilderWasmElemSegment, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for WasmModuleBuilderWasmElemSegment
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        WasmModuleBuilderWasmElemSegment::construct_move(this, p1)
    }
}

impl ConstructCopy<*mut WasmModuleBuilderWasmDataSegment, 0, (), (), (), (), (), (), (), (), (), (), 0>
    for WasmModuleBuilderWasmDataSegment
{
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) {
        WasmModuleBuilderWasmDataSegment::construct_move(this, p1)
    }
}

impl WasmFunctionBuilder {
    #[inline]
    pub unsafe fn signature(this: *const Self) -> *const Signature<ValueType> {
        (*ZoneVector::<TypeDefinition>::index(
            &raw mut (*(*this).builder).types,
            (*this).signature_index.base.index as usize,
        ))
        .function_sig
    }
}

/// Emit a section code and the size as a padded varint that can be patched
/// later.
pub unsafe fn emit_section(code: SectionCode, buffer: *mut ZoneBuffer) -> usize {
    // Emit the section code.
    ZoneBuffer::write_u8(buffer, code as u8);
    // Emit a placeholder for the length.
    ZoneBuffer::reserve_u32v(buffer)
}

/// Patch the size of a section after it's finished.
pub unsafe fn fixup_section(buffer: *mut ZoneBuffer, start: usize) {
    ZoneBuffer::patch_u32v(
        buffer,
        start,
        ZoneBuffer::offset(buffer).wrapping_sub(start).wrapping_sub(PADDED_VAR_INT32_SIZE) as u32,
    );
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

pub unsafe fn write_initializer_expression_without_end(buffer: *mut ZoneBuffer, init: *const WasmInitExpr) {
    match WasmInitExpr::kind(init) {
        WasmInitExprOperator::I32Const => {
            ZoneBuffer::write_u8(buffer, EXPR_I32_CONST as u8);
            ZoneBuffer::write_i32v(buffer, *WasmInitExpr::immediate(init).i32_const());
        }
        WasmInitExprOperator::I64Const => {
            ZoneBuffer::write_u8(buffer, EXPR_I64_CONST as u8);
            ZoneBuffer::write_i64v(buffer, *WasmInitExpr::immediate(init).i64_const());
        }
        WasmInitExprOperator::F32Const => {
            ZoneBuffer::write_u8(buffer, EXPR_F32_CONST as u8);
            ZoneBuffer::write_f32(buffer, *WasmInitExpr::immediate(init).f32_const());
        }
        WasmInitExprOperator::F64Const => {
            ZoneBuffer::write_u8(buffer, EXPR_F64_CONST as u8);
            ZoneBuffer::write_f64(buffer, *WasmInitExpr::immediate(init).f64_const());
        }
        WasmInitExprOperator::S128Const => {
            ZoneBuffer::write_u8(buffer, SIMD_PREFIX as u8);
            ZoneBuffer::write_u8(buffer, EXPR_S128_CONST as u8 & 0xFF);
            ZoneBuffer::write(
                buffer,
                array::<u8, 16>::data(&mut WasmInitExpr::immediate(init).s128_const),
                SIMD128_SIZE as usize,
            );
        }
        WasmInitExprOperator::I32Add
        | WasmInitExprOperator::I32Sub
        | WasmInitExprOperator::I32Mul
        | WasmInitExprOperator::I64Add
        | WasmInitExprOperator::I64Sub
        | WasmInitExprOperator::I64Mul => {
            write_initializer_expression_without_end(
                buffer,
                ZoneVector::<WasmInitExpr>::index_const(WasmInitExpr::operands(init), 0),
            );
            write_initializer_expression_without_end(
                buffer,
                ZoneVector::<WasmInitExpr>::index_const(WasmInitExpr::operands(init), 1),
            );
            ZoneBuffer::write_u8(buffer, from_init_expr_operator(WasmInitExpr::kind(init)) as u8);
        }
        WasmInitExprOperator::GlobalGet => {
            ZoneBuffer::write_u8(buffer, EXPR_GLOBAL_GET as u8);
            ZoneBuffer::write_u32v(buffer, *WasmInitExpr::immediate(init).index());
        }
        WasmInitExprOperator::RefNullConst => {
            ZoneBuffer::write_u8(buffer, EXPR_REF_NULL as u8);
            if WasmInitExpr::heap_type(init).base.encoding_needs_exact() {
                ZoneBuffer::write_u8(buffer, EXACT_CODE);
            }
            ZoneBuffer::write_i32v(buffer, HeapType::code(&WasmInitExpr::heap_type(init)));
        }
        WasmInitExprOperator::RefFuncConst => {
            ZoneBuffer::write_u8(buffer, EXPR_REF_FUNC as u8);
            ZoneBuffer::write_u32v(buffer, *WasmInitExpr::immediate(init).index());
        }
        WasmInitExprOperator::StructNew
        | WasmInitExprOperator::StructNewDefault
        | WasmInitExprOperator::StructNewDesc
        | WasmInitExprOperator::StructNewDefaultDesc
        | WasmInitExprOperator::ArrayNew
        | WasmInitExprOperator::ArrayNewDefault => {
            if !WasmInitExpr::operands(init).is_null() {
                let range = WasmInitExpr::operands(init);
                for operand in rt::each(
                    ZoneVector::<WasmInitExpr>::begin_const(range),
                    ZoneVector::<WasmInitExpr>::end_const(range),
                ) {
                    write_initializer_expression_without_end(buffer, operand);
                }
            }
            let opcode = from_init_expr_operator(WasmInitExpr::kind(init));
            ZoneBuffer::write_u8(buffer, GC_PREFIX as u8);
            ZoneBuffer::write_u8(buffer, opcode as u8);
            ZoneBuffer::write_u32v(buffer, *WasmInitExpr::immediate(init).index());
        }
        WasmInitExprOperator::ArrayNewFixed => {
            const { assert!(EXPR_ARRAY_NEW_FIXED as i32 >> 8 == GC_PREFIX as i32) };
            const { assert!((EXPR_ARRAY_NEW_FIXED as i32 & 0x80) == 0) };
            let range = WasmInitExpr::operands(init);
            for operand in
                rt::each(ZoneVector::<WasmInitExpr>::begin_const(range), ZoneVector::<WasmInitExpr>::end_const(range))
            {
                write_initializer_expression_without_end(buffer, operand);
            }
            ZoneBuffer::write_u8(buffer, GC_PREFIX as u8);
            ZoneBuffer::write_u8(buffer, EXPR_ARRAY_NEW_FIXED as u8);
            ZoneBuffer::write_u32v(buffer, *WasmInitExpr::immediate(init).index());
            ZoneBuffer::write_u32v(buffer, ZoneVector::<WasmInitExpr>::size(WasmInitExpr::operands(init)) as u32);
        }
        WasmInitExprOperator::RefI31
        | WasmInitExprOperator::AnyConvertExtern
        | WasmInitExprOperator::ExternConvertAny => {
            write_initializer_expression_without_end(
                buffer,
                ZoneVector::<WasmInitExpr>::index_const(WasmInitExpr::operands(init), 0),
            );
            let opcode = from_init_expr_operator(WasmInitExpr::kind(init));
            ZoneBuffer::write_u8(buffer, GC_PREFIX as u8);
            ZoneBuffer::write_u8(buffer, opcode as u8);
        }
        WasmInitExprOperator::StringConst => {
            ZoneBuffer::write_u8(buffer, GC_PREFIX as u8);
            ZoneBuffer::write_u32v(buffer, EXPR_STRING_CONST & 0xFF);
            ZoneBuffer::write_u32v(buffer, *WasmInitExpr::immediate(init).index());
        }
    }
}

pub unsafe fn write_initializer_expression(buffer: *mut ZoneBuffer, init: *const WasmInitExpr) {
    write_initializer_expression_without_end(buffer, init);
    ZoneBuffer::write_u8(buffer, EXPR_END as u8);
}

impl WasmFunctionBuilder {
    pub unsafe fn construct(this: *mut Self, builder: *mut WasmModuleBuilder) {
        (*this).builder = builder;
        (*this).locals =
            LocalDeclEncoder::new(WasmModuleBuilder::zone(builder), std::ptr::null::<Signature<ValueType>>());
        (*this).signature_index = ModuleTypeIndex { base: TypeIndex { index: 0 } };
        (*this).func_index = ZoneVector::<*mut Self>::size(&raw const (*builder).functions) as u32;
        (*this).body = ZoneBuffer::new(WasmModuleBuilder::zone(builder), 256);
        (*this).name = basic_string_view::<i8, CharTraitsI8>::new();
        (*this).i32_temps = ZoneVector::<u32>::new(WasmModuleBuilder::zone(builder));
        (*this).i64_temps = ZoneVector::<u32>::new(WasmModuleBuilder::zone(builder));
        (*this).f32_temps = ZoneVector::<u32>::new(WasmModuleBuilder::zone(builder));
        (*this).f64_temps = ZoneVector::<u32>::new(WasmModuleBuilder::zone(builder));
        (*this).direct_calls = ZoneVector::<DirectCallIndex>::new(WasmModuleBuilder::zone(builder));
    }

    pub unsafe fn emit_byte(this: *mut Self, val: u8) { ZoneBuffer::write_u8(&raw mut (*this).body, val); }

    pub unsafe fn emit_i32_v_i32(this: *mut Self, val: i32) { ZoneBuffer::write_i32v(&raw mut (*this).body, val); }

    pub unsafe fn emit_u32_v_u32(this: *mut Self, val: u32) { ZoneBuffer::write_u32v(&raw mut (*this).body, val); }

    pub unsafe fn emit_u64_v(this: *mut Self, val: usize) { ZoneBuffer::write_u64v(&raw mut (*this).body, val); }

    /// Building methods.
    pub unsafe fn set_signature(this: *mut Self, sig: *const Signature<ValueType>) {
        LocalDeclEncoder::set_sig(&raw mut (*this).locals, sig);
        (*this).signature_index = WasmModuleBuilder::add_signature((*this).builder, sig, true, NO_SUPER_TYPE);
    }

    pub unsafe fn set_signature_module_type_index(this: *mut Self, sig_index: ModuleTypeIndex) {
        (*this).signature_index = sig_index;
        LocalDeclEncoder::set_sig(
            &raw mut (*this).locals,
            (*ZoneVector::<TypeDefinition>::index(&raw mut (*(*this).builder).types, sig_index.base.index as usize))
                .function_sig,
        );
    }

    pub unsafe fn add_local(this: *mut Self, type_: ValueType) -> u32 {
        LocalDeclEncoder::add_locals(&raw mut (*this).locals, 1, type_)
    }

    pub unsafe fn emit_get_local(this: *mut Self, local_index: u32) {
        Self::emit_with_u32_v_u32(this, EXPR_LOCAL_GET, local_index);
    }

    pub unsafe fn emit_set_local(this: *mut Self, local_index: u32) {
        Self::emit_with_u32_v_u32(this, EXPR_LOCAL_SET, local_index);
    }

    pub unsafe fn emit_tee_local(this: *mut Self, local_index: u32) {
        Self::emit_with_u32_v_u32(this, EXPR_LOCAL_TEE, local_index);
    }

    pub unsafe fn emit_code_str(this: *mut Self, code: *const u8, code_size: u32) {
        ZoneBuffer::write(&raw mut (*this).body, code, code_size as usize);
    }

    pub unsafe fn emit_code(this: *mut Self, code: initializer_list<u8>) {
        ZoneBuffer::write(&raw mut (*this).body, code.begin(), code.size());
    }

    pub unsafe fn emit(this: *mut Self, opcode: WasmOpcode) {
        ZoneBuffer::write_u8(&raw mut (*this).body, opcode as u8);
    }

    pub unsafe fn emit_with_prefix(this: *mut Self, opcode: WasmOpcode) {
        if opcode as i32 > 0xFFFF {
            ZoneBuffer::write_u8(&raw mut (*this).body, SIMD_PREFIX as u8);
            ZoneBuffer::write_u32v(&raw mut (*this).body, opcode & 0xFFF);
        } else {
            ZoneBuffer::write_u8(&raw mut (*this).body, (opcode as i32 >> 8) as u8); // Prefix.
            ZoneBuffer::write_u32v(&raw mut (*this).body, opcode & 0xff); // LEB encoded tail.
        }
    }

    pub unsafe fn emit_with_u8(this: *mut Self, opcode: WasmOpcode, immediate: u8) {
        ZoneBuffer::write_u8(&raw mut (*this).body, opcode as u8);
        ZoneBuffer::write_u8(&raw mut (*this).body, immediate);
    }

    pub unsafe fn emit_with_u8_u8(this: *mut Self, opcode: WasmOpcode, imm1: u8, imm2: u8) {
        ZoneBuffer::write_u8(&raw mut (*this).body, opcode as u8);
        ZoneBuffer::write_u8(&raw mut (*this).body, imm1);
        ZoneBuffer::write_u8(&raw mut (*this).body, imm2);
    }

    pub unsafe fn emit_with_i32_v(this: *mut Self, opcode: WasmOpcode, immediate: i32) {
        ZoneBuffer::write_u8(&raw mut (*this).body, opcode as u8);
        ZoneBuffer::write_i32v(&raw mut (*this).body, immediate);
    }

    pub unsafe fn emit_with_u32_v_u32(this: *mut Self, opcode: WasmOpcode, immediate: u32) {
        ZoneBuffer::write_u8(&raw mut (*this).body, opcode as u8);
        ZoneBuffer::write_u32v(&raw mut (*this).body, immediate);
    }
}

pub unsafe fn write_heap_type(buffer: *mut ZoneBuffer, type_: HeapType) {
    if type_.base.encoding_needs_exact() {
        ZoneBuffer::write_u8(buffer, EXACT_CODE);
    }
    ZoneBuffer::write_i32v(buffer, HeapType::code(&raw const type_));
}

pub unsafe fn write_value_type(buffer: *mut ZoneBuffer, type_: *const ValueType) {
    ZoneBuffer::write_u8(buffer, ValueTypeBase::value_type_code(type_ as *const ValueTypeBase));
    if (*type_).base.encoding_needs_shared() {
        ZoneBuffer::write_u8(buffer, SHARED_FLAG_CODE);
    }
    if (*type_).base.encoding_needs_heap_type() {
        write_heap_type(buffer, (*type_).heap_type());
    }
}

impl WasmFunctionBuilder {
    pub unsafe fn emit_heap_type(this: *mut Self, type_: HeapType) { write_heap_type(&raw mut (*this).body, type_); }

    pub unsafe fn emit_value_type(this: *mut Self, type_: ValueType) {
        write_value_type(&raw mut (*this).body, &raw const type_);
    }

    pub unsafe fn emit_i32_const(this: *mut Self, value: i32) { Self::emit_with_i32_v(this, EXPR_I32_CONST, value); }

    pub unsafe fn emit_i64_const(this: *mut Self, value: isize) {
        ZoneBuffer::write_u8(&raw mut (*this).body, EXPR_I64_CONST as u8);
        ZoneBuffer::write_i64v(&raw mut (*this).body, value);
    }

    pub unsafe fn emit_f32_const(this: *mut Self, value: f32) {
        ZoneBuffer::write_u8(&raw mut (*this).body, EXPR_F32_CONST as u8);
        ZoneBuffer::write_f32(&raw mut (*this).body, value);
    }

    pub unsafe fn emit_f64_const(this: *mut Self, value: f64) {
        ZoneBuffer::write_u8(&raw mut (*this).body, EXPR_F64_CONST as u8);
        ZoneBuffer::write_f64(&raw mut (*this).body, value);
    }

    pub unsafe fn emit_direct_call_index(this: *mut Self, index: u32) {
        let mut call = rt::room!(DirectCallIndex);
        call.offset = ZoneBuffer::size(&raw const (*this).body);
        call.direct_index = index;
        ZoneVector::<DirectCallIndex>::push_back(&raw mut (*this).direct_calls, &raw const call);
        let mut placeholder_bytes: [u8; MAX_VAR_INT32_SIZE] = [0; MAX_VAR_INT32_SIZE];
        Self::emit_code_str(
            this,
            &raw mut placeholder_bytes as *const u8,
            rt::len(&raw const placeholder_bytes) as u32,
        );
    }

    pub unsafe fn emit_from_initializer_expression(this: *mut Self, init_expr: *const WasmInitExpr) {
        write_initializer_expression(&raw mut (*this).body, init_expr);
    }

    pub unsafe fn set_name(this: *mut Self, name: basic_string_view<i8, CharTraitsI8>) { (*this).name = name; }

    pub unsafe fn delete_code_after(this: *mut Self, position: usize) {
        ZoneBuffer::truncate(&raw mut (*this).body, position);
    }

    pub unsafe fn write_signature(this: *const Self, buffer: *mut ZoneBuffer) {
        ZoneBuffer::write_u32v_module_type_index(buffer, (*this).signature_index);
    }

    pub unsafe fn write_body(this: *const Self, buffer: *mut ZoneBuffer) {
        let locals_size = LocalDeclEncoder::size(&raw const (*this).locals);
        ZoneBuffer::write_size(buffer, locals_size.wrapping_add(ZoneBuffer::size(&raw const (*this).body)));
        ZoneBuffer::ensure_space(buffer, locals_size);
        let ptr = ZoneBuffer::pos_ptr(buffer);
        LocalDeclEncoder::emit(&raw const (*this).locals, *ptr);
        *ptr = (*ptr).add(locals_size); // UGLY: manual bump of position pointer
        if ZoneBuffer::size(&raw const (*this).body) > 0 {
            let base = ZoneBuffer::offset(buffer);
            ZoneBuffer::write(
                buffer,
                ZoneBuffer::begin(&raw const (*this).body),
                ZoneBuffer::size(&raw const (*this).body),
            );
            for call in rt::values(
                ZoneVector::<DirectCallIndex>::begin_const(&raw const (*this).direct_calls),
                ZoneVector::<DirectCallIndex>::end_const(&raw const (*this).direct_calls),
            ) {
                ZoneBuffer::patch_u32v(
                    buffer,
                    base.wrapping_add(call.offset),
                    call.direct_index.wrapping_add(ZoneVector::<WasmFunctionImport>::size(
                        &raw const (*(*this).builder).function_imports,
                    ) as u32),
                );
            }
        }
    }
}

impl WasmModuleBuilder {
    pub unsafe fn construct(this: *mut Self, zone: *mut Zone) {
        (*this).zone = zone;
        (*this).types = ZoneVector::<TypeDefinition>::new(zone);
        (*this).function_imports = ZoneVector::<WasmFunctionImport>::new(zone);
        (*this).global_imports = ZoneVector::<WasmGlobalImport>::new(zone);
        (*this).exports = ZoneVector::<WasmModuleBuilderWasmExport>::new(zone);
        (*this).functions = ZoneVector::<*mut WasmFunctionBuilder>::new(zone);
        (*this).tables = ZoneVector::<WasmModuleBuilderWasmTable>::new(zone);
        (*this).memories = ZoneVector::<WasmModuleBuilderWasmMemory>::new(zone);
        (*this).data_segments = ZoneVector::<WasmModuleBuilderWasmDataSegment>::new(zone);
        (*this).element_segments = ZoneVector::<WasmModuleBuilderWasmElemSegment>::new(zone);
        (*this).globals = ZoneVector::<WasmModuleBuilderWasmGlobal>::new(zone);
        (*this).tags = ZoneVector::<ModuleTypeIndex>::new(zone);
        ZoneUnorderedMapModuleTypeIndex::construct(&raw mut (*this).signature_map, zone, 0);
        (*this).current_recursive_group_start = -1;
        (*this).recursive_groups = ZoneVector::<WasmModuleBuilderRecGroup>::new(zone);
        (*this).start_function_index = -1;
    }
}

impl Construct for WasmModuleBuilder {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, zone: *mut Zone) { WasmModuleBuilder::construct(this, zone) }
}

impl WasmModuleBuilder {
    pub unsafe fn add_function(this: *mut Self, sig: *const Signature<ValueType>) -> *mut WasmFunctionBuilder {
        ZoneVector::<*mut WasmFunctionBuilder>::push_back_move(
            &raw mut (*this).functions,
            &mut Zone::make_wasm_function_builder((*this).zone, this),
        );
        // Add the signature if one was provided here.
        if !sig.is_null() {
            WasmFunctionBuilder::set_signature(
                *ZoneVector::<*mut WasmFunctionBuilder>::back(&raw mut (*this).functions),
                sig,
            );
        }
        *ZoneVector::<*mut WasmFunctionBuilder>::back(&raw mut (*this).functions)
    }

    pub unsafe fn add_function_module_type_index(
        this: *mut Self,
        sig_index: ModuleTypeIndex,
    ) -> *mut WasmFunctionBuilder {
        ZoneVector::<*mut WasmFunctionBuilder>::push_back_move(
            &raw mut (*this).functions,
            &mut Zone::make_wasm_function_builder((*this).zone, this),
        );
        WasmFunctionBuilder::set_signature_module_type_index(
            *ZoneVector::<*mut WasmFunctionBuilder>::back(&raw mut (*this).functions),
            sig_index,
        );
        *ZoneVector::<*mut WasmFunctionBuilder>::back(&raw mut (*this).functions)
    }

    pub unsafe fn add_data_segment(this: *mut Self, data: *const u8, size: u32, dest: u32) {
        ZoneVector::<WasmModuleBuilderWasmDataSegment>::push_back_move_4(
            &raw mut (*this).data_segments,
            &mut WasmModuleBuilderWasmDataSegment {
                data: ZoneVector::<u8>::new(Self::zone(this)),
                dest,
                is_active: true,
            },
        );
        let vec = &raw mut (*ZoneVector::<WasmModuleBuilderWasmDataSegment>::back(&raw mut (*this).data_segments)).data;
        for i in 0..size {
            ZoneVector::<u8>::push_back_2(vec, data.offset(i as isize));
        }
    }

    pub unsafe fn add_passive_data_segment(this: *mut Self, data: *const u8, size: u32) {
        ZoneVector::<WasmModuleBuilderWasmDataSegment>::push_back_move_4(
            &raw mut (*this).data_segments,
            &mut WasmModuleBuilderWasmDataSegment {
                data: ZoneVector::<u8>::new(Self::zone(this)),
                dest: 0,
                is_active: false,
            },
        );
        let vec = &raw mut (*ZoneVector::<WasmModuleBuilderWasmDataSegment>::back(&raw mut (*this).data_segments)).data;
        for i in 0..size {
            ZoneVector::<u8>::push_back_2(vec, data.offset(i as isize));
        }
    }

    /// Does not deduplicate function signatures.
    pub unsafe fn force_add_signature(
        this: *mut Self,
        mut sig: *const Signature<ValueType>,
        mut is_final: bool,
        mut supertype: ModuleTypeIndex,
    ) -> ModuleTypeIndex {
        let mut index = ModuleTypeIndex {
            base: TypeIndex { index: ZoneVector::<TypeDefinition>::size(&raw const (*this).types) as u32 },
        };
        UnorderedMapModuleTypeIndex::emplace::<*const Signature<ValueType>, *mut ModuleTypeIndex>(
            &raw mut (*this).signature_map.base,
            sig,
            &raw mut index,
        );
        ZoneVector::<TypeDefinition>::emplace_back_ref::<
            *const Signature<ValueType>,
            ModuleTypeIndex,
            bool,
            StrongAlias<SharedFlagTag, bool>,
        >(
            &raw mut (*this).types,
            &raw mut sig,
            &raw mut supertype,
            &raw mut is_final,
            &mut StrongAlias::<SharedFlagTag, bool>::from_move(false),
        );
        index
    }

    /// Adds the signature to the module if it does not already exist.
    pub unsafe fn add_signature(
        this: *mut Self,
        sig: *const Signature<ValueType>,
        is_final: bool,
        supertype: ModuleTypeIndex,
    ) -> ModuleTypeIndex {
        let sig_entry = UnorderedMapModuleTypeIndex::find(&raw mut (*this).signature_map.base, sig);
        if !eq::<Signature<ValueType>, ModuleTypeIndex>(
            sig_entry,
            UnorderedMapModuleTypeIndex::end(&raw mut (*this).signature_map.base),
        ) {
            return (*sig_entry.arrow()).second;
        }
        Self::force_add_signature(this, sig, is_final, supertype)
    }

    pub unsafe fn add_tag(this: *mut Self, type_: *const Signature<ValueType>) -> u32 {
        let type_index = Self::add_signature(this, type_, true, NO_SUPER_TYPE);
        let except_index = ZoneVector::<ModuleTypeIndex>::size(&raw const (*this).tags) as u32;
        ZoneVector::<ModuleTypeIndex>::push_back(&raw mut (*this).tags, &raw const type_index);
        except_index
    }

    pub unsafe fn add_struct_type(
        this: *mut Self,
        mut type_: *mut StructType,
        mut is_final: bool,
        mut supertype: ModuleTypeIndex,
    ) -> ModuleTypeIndex {
        let index = ZoneVector::<TypeDefinition>::size(&raw const (*this).types) as u32;
        ZoneVector::<TypeDefinition>::emplace_back_module_type_index::<StructType>(
            &raw mut (*this).types,
            &raw mut type_,
            &raw mut supertype,
            &raw mut is_final,
            &mut StructTypeBase::is_shared(type_ as *const StructTypeBase),
        );
        ModuleTypeIndex { base: TypeIndex { index } }
    }

    pub unsafe fn add_array_type(
        this: *mut Self,
        mut type_: *mut ArrayType,
        mut is_final: bool,
        mut supertype: ModuleTypeIndex,
    ) -> ModuleTypeIndex {
        let index = ZoneVector::<TypeDefinition>::size(&raw const (*this).types) as u32;
        ZoneVector::<TypeDefinition>::emplace_back_module_type_index::<ArrayType>(
            &raw mut (*this).types,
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
    pub unsafe fn increase_table_min_size(this: *mut Self, table_index: u32, count: u32) -> u32 {
        let old_min_size =
            (*ZoneVector::<WasmModuleBuilderWasmTable>::index(&raw mut (*this).tables, table_index as usize)).min_size;
        if count > max_table_size().wrapping_sub(old_min_size) {
            return u32::MAX;
        }
        (*ZoneVector::<WasmModuleBuilderWasmTable>::index(&raw mut (*this).tables, table_index as usize)).min_size =
            old_min_size.wrapping_add(count);
        (*ZoneVector::<WasmModuleBuilderWasmTable>::index(&raw mut (*this).tables, table_index as usize)).max_size =
            old_min_size.wrapping_add(count).max(
                (*ZoneVector::<WasmModuleBuilderWasmTable>::index(&raw mut (*this).tables, table_index as usize))
                    .max_size,
            );
        old_min_size
    }

    pub unsafe fn add_table(this: *mut Self, type_: ValueType, min_size: u32) -> u32 {
        ZoneVector::<WasmModuleBuilderWasmTable>::push_back_move(
            &raw mut (*this).tables,
            &mut WasmModuleBuilderWasmTable {
                type_,
                min_size,
                max_size: 0,
                has_maximum: false,
                is_shared: false,
                address_type: AddressType::I32,
                init: optional::<WasmInitExpr>::new(),
            },
        );
        ZoneVector::<WasmModuleBuilderWasmTable>::size(&raw const (*this).tables).wrapping_sub(1) as u32
    }

    pub unsafe fn add_table_with_max_size(
        this: *mut Self,
        type_: ValueType,
        min_size: u32,
        max_size: u32,
        address_type: AddressType,
    ) -> u32 {
        ZoneVector::<WasmModuleBuilderWasmTable>::push_back_move(
            &raw mut (*this).tables,
            &mut WasmModuleBuilderWasmTable {
                type_,
                min_size,
                max_size,
                has_maximum: true,
                is_shared: false,
                address_type,
                init: optional::<WasmInitExpr>::new(),
            },
        );
        ZoneVector::<WasmModuleBuilderWasmTable>::size(&raw const (*this).tables).wrapping_sub(1) as u32
    }

    pub unsafe fn add_table_with_max_size_wasm_init_expr(
        this: *mut Self,
        type_: ValueType,
        min_size: u32,
        max_size: u32,
        mut init: WasmInitExpr,
        address_type: AddressType,
    ) -> u32 {
        ZoneVector::<WasmModuleBuilderWasmTable>::push_back_move(
            &raw mut (*this).tables,
            &mut WasmModuleBuilderWasmTable {
                type_,
                min_size,
                max_size,
                has_maximum: true,
                is_shared: false,
                address_type,
                init: optional::<WasmInitExpr>::from_v_5(&raw mut init),
            },
        );
        ZoneVector::<WasmModuleBuilderWasmTable>::size(&raw const (*this).tables).wrapping_sub(1) as u32
    }

    pub unsafe fn add_memory(this: *mut Self, min_pages: u32) -> u32 {
        ZoneVector::<WasmModuleBuilderWasmMemory>::push_back_move(
            &raw mut (*this).memories,
            &mut WasmModuleBuilderWasmMemory {
                min_pages,
                max_pages: 0,
                has_max_pages: false,
                is_shared: false,
                address_type: AddressType::I32,
            },
        );
        ZoneVector::<WasmModuleBuilderWasmMemory>::size(&raw const (*this).memories).wrapping_sub(1) as u32
    }

    pub unsafe fn add_memory_with_max_pages(this: *mut Self, min_pages: u32, max_pages: u32) -> u32 {
        ZoneVector::<WasmModuleBuilderWasmMemory>::push_back_move(
            &raw mut (*this).memories,
            &mut WasmModuleBuilderWasmMemory {
                min_pages,
                max_pages,
                has_max_pages: true,
                is_shared: false,
                address_type: AddressType::I32,
            },
        );
        ZoneVector::<WasmModuleBuilderWasmMemory>::size(&raw const (*this).memories).wrapping_sub(1) as u32
    }

    pub unsafe fn add_memory64(this: *mut Self, min_pages: u32) -> u32 {
        ZoneVector::<WasmModuleBuilderWasmMemory>::push_back_move(
            &raw mut (*this).memories,
            &mut WasmModuleBuilderWasmMemory {
                min_pages,
                max_pages: 0,
                has_max_pages: false,
                is_shared: false,
                address_type: AddressType::I64,
            },
        );
        ZoneVector::<WasmModuleBuilderWasmMemory>::size(&raw const (*this).memories).wrapping_sub(1) as u32
    }

    pub unsafe fn add_memory64_with_max_pages(this: *mut Self, min_pages: u32, max_pages: u32) -> u32 {
        ZoneVector::<WasmModuleBuilderWasmMemory>::push_back_move(
            &raw mut (*this).memories,
            &mut WasmModuleBuilderWasmMemory {
                min_pages,
                max_pages,
                has_max_pages: true,
                is_shared: false,
                address_type: AddressType::I64,
            },
        );
        ZoneVector::<WasmModuleBuilderWasmMemory>::size(&raw const (*this).memories).wrapping_sub(1) as u32
    }

    /// Add an element segment to this {WasmModuleBuilder}. {segment}'s enties
    /// have to be initialized.
    pub unsafe fn add_element_segment(this: *mut Self, segment: *mut WasmModuleBuilderWasmElemSegment) -> u32 {
        ZoneVector::<WasmModuleBuilderWasmElemSegment>::push_back_move_4(&raw mut (*this).element_segments, segment);
        ZoneVector::<WasmModuleBuilderWasmElemSegment>::size(&raw const (*this).element_segments).wrapping_sub(1) as u32
    }

    /// Helper method to create an active segment with one function. Assumes that
    /// table segment at {table_index} is typed as funcref.
    pub unsafe fn set_indirect_function(
        this: *mut Self,
        table_index: u32,
        index_in_table: u32,
        mut direct_function_index: u32,
    ) {
        rt::local!(
            segment = WasmModuleBuilderWasmElemSegment::construct(
                (*this).zone,
                WASM_FUNC_REF.base.to_value_type(),
                table_index,
                WasmInitExpr::new(index_in_table as i32)
            )
        );
        ZoneVector::<WasmElemSegmentEntry>::emplace_back_2::<WasmElemSegmentEntryKind, u32>(
            &raw mut (*segment).entries,
            &mut WasmElemSegmentEntryKind::RefFuncEntry,
            &raw mut direct_function_index,
        );
        {
            rt::local!(t = WasmModuleBuilderWasmElemSegment::construct_move(segment));
            Self::add_element_segment(this, t);
        }
    }

    /// Building methods.
    pub unsafe fn add_import_function_sig(
        this: *mut Self,
        name: basic_string_view<i8, CharTraitsI8>,
        sig: *const Signature<ValueType>,
        module: basic_string_view<i8, CharTraitsI8>,
        force_new_sig: bool,
        encoding: ImportEncoding,
    ) -> u32 {
        let sig_index: ModuleTypeIndex = if force_new_sig {
            Self::force_add_signature(this, sig, true, NO_SUPER_TYPE)
        } else {
            Self::add_signature(this, sig, true, NO_SUPER_TYPE)
        };
        Self::add_import(this, name, sig_index, module, encoding)
    }

    pub unsafe fn add_import(
        this: *mut Self,
        name: basic_string_view<i8, CharTraitsI8>,
        sig_index: ModuleTypeIndex,
        module: basic_string_view<i8, CharTraitsI8>,
        encoding: ImportEncoding,
    ) -> u32 {
        ZoneVector::<WasmFunctionImport>::push_back_move(
            &raw mut (*this).function_imports,
            &mut WasmFunctionImport { module, name, sig_index, encoding },
        );
        ZoneVector::<WasmFunctionImport>::size(&raw const (*this).function_imports).wrapping_sub(1) as u32
    }

    pub unsafe fn add_global_import(
        this: *mut Self,
        name: basic_string_view<i8, CharTraitsI8>,
        type_: ValueType,
        mutability: bool,
        module: basic_string_view<i8, CharTraitsI8>,
        encoding: ImportEncoding,
    ) -> u32 {
        ZoneVector::<WasmGlobalImport>::push_back_move(
            &raw mut (*this).global_imports,
            &mut WasmGlobalImport {
                module,
                name,
                type_code: ValueTypeBase::value_type_code(&raw const type_.base),
                mutability,
                encoding,
            },
        );
        ZoneVector::<WasmGlobalImport>::size(&raw const (*this).global_imports).wrapping_sub(1) as u32
    }

    pub unsafe fn mark_start_function(this: *mut Self, function: *mut WasmFunctionBuilder) {
        (*this).start_function_index = WasmFunctionBuilder::func_index(function) as i32;
    }

    pub unsafe fn add_export_import_export_kind_code(
        this: *mut Self,
        name: basic_string_view<i8, CharTraitsI8>,
        kind: ImportExportKindCode,
        index: u32,
    ) {
        ZoneVector::<WasmModuleBuilderWasmExport>::push_back_move(
            &raw mut (*this).exports,
            &mut WasmModuleBuilderWasmExport { name, kind, index: index as i32 },
        );
    }

    pub unsafe fn add_exported_global(
        this: *mut Self,
        type_: ValueType,
        mutability: bool,
        init: WasmInitExpr,
        name: basic_string_view<i8, CharTraitsI8>,
    ) -> u32 {
        let index = Self::add_global(this, type_, mutability, init);
        Self::add_export_import_export_kind_code(this, name, EXTERNAL_GLOBAL, index);
        index
    }

    pub unsafe fn export_imported_function(
        this: *mut Self,
        name: basic_string_view<i8, CharTraitsI8>,
        import_index: i32,
    ) {
        ZoneVector::<WasmModuleBuilderWasmExport>::push_back_move(
            &raw mut (*this).exports,
            &mut WasmModuleBuilderWasmExport {
                name,
                kind: EXTERNAL_FUNCTION,
                index: import_index
                    .wrapping_sub(ZoneVector::<WasmFunctionImport>::size(&raw const (*this).function_imports) as i32),
            },
        );
    }

    pub unsafe fn add_global(this: *mut Self, type_: ValueType, mutability: bool, init: WasmInitExpr) -> u32 {
        ZoneVector::<WasmModuleBuilderWasmGlobal>::push_back_move(
            &raw mut (*this).globals,
            &mut WasmModuleBuilderWasmGlobal { type_, mutability, init },
        );
        ZoneVector::<WasmModuleBuilderWasmGlobal>::size(&raw const (*this).globals).wrapping_sub(1) as u32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportWriter {
    pub buffer: *mut ZoneBuffer,
}

impl ImportWriter {
    #[inline]
    pub unsafe fn new(buffer: *mut ZoneBuffer) -> Self { Self { buffer } }

    #[inline]
    pub unsafe fn count_groups<Import: Copy>(self, imports: *const ZoneVector<Import>) -> usize
    where
        Self: NextGroupEnd<Import>,
    {
        let mut count: usize = 0;
        let mut i: usize = 0;
        while i < ZoneVector::<Import>::size(imports) {
            count = count.wrapping_add(1);
            i = <Self as NextGroupEnd<Import>>::next_group_end(imports, i);
        }
        count
    }

    #[inline]
    pub unsafe fn write_wasm_function_import(this: *mut Self, imports: *const ZoneVector<WasmFunctionImport>) {
        let mut i: usize = 0;
        let mut end: usize = 0;
        while i < ZoneVector::<WasmFunctionImport>::size(imports) {
            end = Self::next_group_end_wasm_function_import(imports, i);
            let first = ZoneVector::<WasmFunctionImport>::index_const(imports, i);
            ZoneBuffer::write_string((*this).buffer, (*first).module); // module name
            match (*first).encoding {
                ImportEncoding::Regular => {
                    ZoneBuffer::write_string((*this).buffer, (*first).name); // field name
                    Self::write_type_wasm_function_import(this, first);
                }
                ImportEncoding::CompactByModule => {
                    ZoneBuffer::write_u8((*this).buffer, 0); // empty field name
                    ZoneBuffer::write_u8((*this).buffer, COMPACT_IMPORT_BY_MODULE);
                    ZoneBuffer::write_size((*this).buffer, end.wrapping_sub(i));
                    for j in i..end {
                        ZoneBuffer::write_string(
                            (*this).buffer,
                            (*ZoneVector::<WasmFunctionImport>::index_const(imports, j)).name,
                        ); // field name
                        Self::write_type_wasm_function_import(
                            this,
                            ZoneVector::<WasmFunctionImport>::index_const(imports, j),
                        );
                    }
                }
                ImportEncoding::CompactByModuleAndType => {
                    ZoneBuffer::write_u8((*this).buffer, 0); // empty field name
                    ZoneBuffer::write_u8((*this).buffer, COMPACT_IMPORT_BY_MODULE_AND_TYPE);
                    Self::write_type_wasm_function_import(this, first);
                    ZoneBuffer::write_size((*this).buffer, end.wrapping_sub(i));
                    for j in i..end {
                        ZoneBuffer::write_string(
                            (*this).buffer,
                            (*ZoneVector::<WasmFunctionImport>::index_const(imports, j)).name,
                        ); // field name
                    }
                }
            }
            i = end;
        }
    }

    #[inline]
    pub unsafe fn write_wasm_global_import(this: *mut Self, imports: *const ZoneVector<WasmGlobalImport>) {
        let mut i: usize = 0;
        let mut end: usize = 0;
        while i < ZoneVector::<WasmGlobalImport>::size(imports) {
            end = Self::next_group_end_wasm_global_import(imports, i);
            let first = ZoneVector::<WasmGlobalImport>::index_const(imports, i);
            ZoneBuffer::write_string((*this).buffer, (*first).module); // module name
            match (*first).encoding {
                ImportEncoding::Regular => {
                    ZoneBuffer::write_string((*this).buffer, (*first).name); // field name
                    Self::write_type(this, first);
                }
                ImportEncoding::CompactByModule => {
                    ZoneBuffer::write_u8((*this).buffer, 0); // empty field name
                    ZoneBuffer::write_u8((*this).buffer, COMPACT_IMPORT_BY_MODULE);
                    ZoneBuffer::write_size((*this).buffer, end.wrapping_sub(i));
                    for j in i..end {
                        ZoneBuffer::write_string(
                            (*this).buffer,
                            (*ZoneVector::<WasmGlobalImport>::index_const(imports, j)).name,
                        ); // field name
                        Self::write_type(this, ZoneVector::<WasmGlobalImport>::index_const(imports, j));
                    }
                }
                ImportEncoding::CompactByModuleAndType => {
                    ZoneBuffer::write_u8((*this).buffer, 0); // empty field name
                    ZoneBuffer::write_u8((*this).buffer, COMPACT_IMPORT_BY_MODULE_AND_TYPE);
                    Self::write_type(this, first);
                    ZoneBuffer::write_size((*this).buffer, end.wrapping_sub(i));
                    for j in i..end {
                        ZoneBuffer::write_string(
                            (*this).buffer,
                            (*ZoneVector::<WasmGlobalImport>::index_const(imports, j)).name,
                        ); // field name
                    }
                }
            }
            i = end;
        }
    }

    #[inline]
    pub unsafe fn next_group_end_wasm_function_import(
        imports: *const ZoneVector<WasmFunctionImport>,
        i: usize,
    ) -> usize {
        let first = ZoneVector::<WasmFunctionImport>::index_const(imports, i);
        let mut j = i.wrapping_add(1);
        if matches!((*first).encoding, ImportEncoding::Regular) {
            return j;
        }
        while j < ZoneVector::<WasmFunctionImport>::size(imports)
            && (*ZoneVector::<WasmFunctionImport>::index_const(imports, j)).encoding == (*first).encoding
            && string_view::eq((*ZoneVector::<WasmFunctionImport>::index_const(imports, j)).module, (*first).module)
            && (matches!((*first).encoding, ImportEncoding::CompactByModule)
                || Self::same_type_wasm_function_import(
                    ZoneVector::<WasmFunctionImport>::index_const(imports, j),
                    first,
                ))
        {
            j += 1;
        }
        j
    }

    #[inline]
    pub unsafe fn next_group_end_wasm_global_import(imports: *const ZoneVector<WasmGlobalImport>, i: usize) -> usize {
        let first = ZoneVector::<WasmGlobalImport>::index_const(imports, i);
        let mut j = i.wrapping_add(1);
        if matches!((*first).encoding, ImportEncoding::Regular) {
            return j;
        }
        while j < ZoneVector::<WasmGlobalImport>::size(imports)
            && (*ZoneVector::<WasmGlobalImport>::index_const(imports, j)).encoding == (*first).encoding
            && string_view::eq((*ZoneVector::<WasmGlobalImport>::index_const(imports, j)).module, (*first).module)
            && (matches!((*first).encoding, ImportEncoding::CompactByModule)
                || Self::same_type(ZoneVector::<WasmGlobalImport>::index_const(imports, j), first))
        {
            j += 1;
        }
        j
    }

    #[inline]
    pub unsafe fn same_type(a: *const WasmGlobalImport, b: *const WasmGlobalImport) -> bool {
        (*a).type_code == (*b).type_code && (*a).mutability == (*b).mutability
    }

    #[inline]
    pub unsafe fn same_type_wasm_function_import(a: *const WasmFunctionImport, b: *const WasmFunctionImport) -> bool {
        (*a).sig_index.eq((*b).sig_index)
    }

    #[inline]
    pub unsafe fn write_type(this: *mut Self, import: *const WasmGlobalImport) {
        ZoneBuffer::write_u8((*this).buffer, EXTERNAL_GLOBAL);
        ZoneBuffer::write_u8((*this).buffer, (*import).type_code);
        ZoneBuffer::write_u8((*this).buffer, if (*import).mutability { 1i32 } else { 0i32 } as u8);
    }

    #[inline]
    pub unsafe fn write_type_wasm_function_import(this: *mut Self, import: *const WasmFunctionImport) {
        ZoneBuffer::write_u8((*this).buffer, EXTERNAL_FUNCTION);
        ZoneBuffer::write_u32v_module_type_index((*this).buffer, (*import).sig_index);
    }
}

pub trait NextGroupEnd<Import>: Sized {
    unsafe fn next_group_end(imports: *const ZoneVector<Import>, i: usize) -> usize;
}

impl NextGroupEnd<WasmFunctionImport> for ImportWriter {
    #[inline(always)]
    unsafe fn next_group_end(imports: *const ZoneVector<WasmFunctionImport>, i: usize) -> usize {
        ImportWriter::next_group_end_wasm_function_import(imports, i)
    }
}

impl NextGroupEnd<WasmGlobalImport> for ImportWriter {
    #[inline(always)]
    unsafe fn next_group_end(imports: *const ZoneVector<WasmGlobalImport>, i: usize) -> usize {
        ImportWriter::next_group_end_wasm_global_import(imports, i)
    }
}

impl WasmModuleBuilder {
    /// Writing methods.
    pub unsafe fn write_to(this: *const Self, mut buffer: *mut ZoneBuffer) {
        // == Emit magic =============================================================
        ZoneBuffer::write_u32(buffer, WASM_MAGIC);
        ZoneBuffer::write_u32(buffer, WASM_VERSION);
        // == Emit types =============================================================
        // Check that the last `start_recursive_type_group()` was followed by
        // `end_recursive_type_group()`.
        if !ZoneVector::<TypeDefinition>::empty(&raw const (*this).types) {
            let start = emit_section(TYPE_SECTION_CODE, buffer);
            // Every recursion group occupies one type entry.
            let mut type_count = ZoneVector::<TypeDefinition>::size(&raw const (*this).types)
                .wrapping_add(ZoneVector::<WasmModuleBuilderRecGroup>::size(&raw const (*this).recursive_groups));
            // Types inside recursion groups occupy no additional type entry.
            for at_1 in rt::each(
                ZoneVector::<WasmModuleBuilderRecGroup>::begin_const(&raw const (*this).recursive_groups),
                ZoneVector::<WasmModuleBuilderRecGroup>::end_const(&raw const (*this).recursive_groups),
            ) {
                let size = (*at_1).size;
                type_count = type_count.wrapping_sub(size as usize);
            }
            ZoneBuffer::write_size(buffer, type_count);
            let mut next_rec_group: *const WasmModuleBuilderRecGroup =
                if ZoneVector::<WasmModuleBuilderRecGroup>::empty(&raw const (*this).recursive_groups) {
                    std::ptr::null::<WasmModuleBuilderRecGroup>()
                } else {
                    ZoneVector::<WasmModuleBuilderRecGroup>::data_const(&raw const (*this).recursive_groups)
                };
            let mut i: u32 = 0;
            while (i as usize) < ZoneVector::<TypeDefinition>::size(&raw const (*this).types) {
                // Note: while loop, because recgroups can be empty.
                while !next_rec_group.is_null() && i == (*next_rec_group).start_index {
                    ZoneBuffer::write_u8(buffer, WASM_RECURSIVE_TYPE_GROUP_CODE);
                    ZoneBuffer::write_u32v(buffer, (*next_rec_group).size);
                    next_rec_group = if next_rec_group
                        == ZoneVector::<WasmModuleBuilderRecGroup>::back_const(&raw const (*this).recursive_groups)
                    {
                        std::ptr::null::<WasmModuleBuilderRecGroup>()
                    } else {
                        next_rec_group.add(1)
                    };
                }
                let type_ = ZoneVector::<TypeDefinition>::index_const(&raw const (*this).types, i as usize);
                if (*type_).supertype.base.valid() {
                    ZoneBuffer::write_u8(
                        buffer,
                        if (*type_).is_final { WASM_SUBTYPE_FINAL_CODE } else { WASM_SUBTYPE_CODE },
                    );
                    ZoneBuffer::write_u8(buffer, 1);
                    ZoneBuffer::write_u32v_module_type_index(buffer, (*type_).supertype);
                } else if !(*type_).is_final {
                    ZoneBuffer::write_u8(buffer, WASM_SUBTYPE_CODE);
                    ZoneBuffer::write_u8(buffer, 0);
                }
                if *StrongAlias::<SharedFlagTag, bool>::to_bool(&raw const (*type_).is_shared) {
                    ZoneBuffer::write_u8(buffer, SHARED_FLAG_CODE);
                }
                if TypeDefinition::is_descriptor(type_) {
                    ZoneBuffer::write_u8(buffer, WASM_DESCRIBES_CODE);
                    ZoneBuffer::write_u32v_module_type_index(buffer, (*type_).describes);
                }
                if TypeDefinition::has_descriptor(type_) {
                    ZoneBuffer::write_u8(buffer, WASM_DESCRIPTOR_CODE);
                    ZoneBuffer::write_u32v_module_type_index(buffer, (*type_).descriptor);
                }
                match (*type_).kind {
                    TypeDefinition::FUNCTION => {
                        let sig = (*type_).function_sig;
                        ZoneBuffer::write_u8(buffer, WASM_FUNCTION_TYPE_CODE);
                        ZoneBuffer::write_size(buffer, Signature::<ValueType>::parameter_count(sig));
                        let range = Signature::<ValueType>::parameters(sig);
                        for param in rt::values(range.begin(), range.end()) {
                            write_value_type(buffer, &raw const param);
                        }
                        ZoneBuffer::write_size(buffer, Signature::<ValueType>::return_count(sig));
                        let range_2 = Signature::<ValueType>::returns(sig);
                        for ret_ in rt::values(range_2.begin(), range_2.end()) {
                            write_value_type(buffer, &raw const ret_);
                        }
                    }
                    TypeDefinition::STRUCT => {
                        let struct_type = *(*type_).struct_type();
                        ZoneBuffer::write_u8(buffer, WASM_STRUCT_TYPE_CODE);
                        ZoneBuffer::write_size(
                            buffer,
                            StructTypeBase::field_count(struct_type as *const StructTypeBase) as usize,
                        );
                        let mut j: u32 = 0;
                        while j < StructTypeBase::field_count(struct_type as *const StructTypeBase) {
                            write_value_type(buffer, &StructType::field(struct_type, j));
                            ZoneBuffer::write_u8(
                                buffer,
                                if StructTypeBase::mutability(struct_type as *const StructTypeBase, j) {
                                    1i32
                                } else {
                                    0i32
                                } as u8,
                            );
                            j += 1;
                        }
                    }
                    TypeDefinition::ARRAY => {
                        let array_type = *(*type_).array_type();
                        ZoneBuffer::write_u8(buffer, WASM_ARRAY_TYPE_CODE);
                        write_value_type(buffer, &(*array_type).element_type());
                        ZoneBuffer::write_u8(buffer, if (*array_type).base.mutability() { 1i32 } else { 0i32 } as u8);
                    }
                    TypeDefinition::CONT => {
                        let cont_type = *(*type_).cont_type();
                        ZoneBuffer::write_u8(buffer, WASM_CONT_TYPE_CODE);
                        ZoneBuffer::write_u32v_module_type_index(buffer, (*cont_type).contfun_typeindex());
                    }
                    _ => {}
                }
                i = i.wrapping_add(1);
            }
            // Handle empty recursion groups defined after all types.
            while !next_rec_group.is_null() {
                ZoneBuffer::write_u8(buffer, WASM_RECURSIVE_TYPE_GROUP_CODE);
                ZoneBuffer::write_u32v(buffer, 0);
                if next_rec_group
                    == ZoneVector::<WasmModuleBuilderRecGroup>::back_const(&raw const (*this).recursive_groups)
                {
                    break;
                }
                next_rec_group = next_rec_group.add(1);
            }
            fixup_section(buffer, start);
        }
        // == Emit imports ===========================================================
        if ZoneVector::<WasmGlobalImport>::size(&raw const (*this).global_imports).wrapping_add(ZoneVector::<
            WasmFunctionImport,
        >::size(
            &raw const (*this).function_imports,
        )) > 0
        {
            let start = emit_section(IMPORT_SECTION_CODE, buffer);
            let mut writer = ImportWriter::new(buffer);
            ZoneBuffer::write_size(
                buffer,
                writer
                    .count_groups::<WasmGlobalImport>(&raw const (*this).global_imports)
                    .wrapping_add(writer.count_groups::<WasmFunctionImport>(&raw const (*this).function_imports)),
            );
            ImportWriter::write_wasm_global_import(&raw mut writer, &raw const (*this).global_imports);
            ImportWriter::write_wasm_function_import(&raw mut writer, &raw const (*this).function_imports);
            fixup_section(buffer, start);
        }
        // == Emit function signatures ===============================================
        let mut num_function_names: u32 = 0;
        if !ZoneVector::<*mut WasmFunctionBuilder>::empty(&raw const (*this).functions) {
            let start = emit_section(FUNCTION_SECTION_CODE, buffer);
            ZoneBuffer::write_size(buffer, ZoneVector::<*mut WasmFunctionBuilder>::size(&raw const (*this).functions));
            for function in rt::values(
                ZoneVector::<*mut WasmFunctionBuilder>::begin_const(&raw const (*this).functions),
                ZoneVector::<*mut WasmFunctionBuilder>::end_const(&raw const (*this).functions),
            ) {
                WasmFunctionBuilder::write_signature(function, buffer);
                if !(*function).name.empty() {
                    num_function_names = num_function_names.wrapping_add(1);
                }
            }
            fixup_section(buffer, start);
        }
        // == Emit tables ============================================================
        if !ZoneVector::<WasmModuleBuilderWasmTable>::empty(&raw const (*this).tables) {
            let start = emit_section(TABLE_SECTION_CODE, buffer);
            ZoneBuffer::write_size(buffer, ZoneVector::<WasmModuleBuilderWasmTable>::size(&raw const (*this).tables));
            for table in rt::each(
                ZoneVector::<WasmModuleBuilderWasmTable>::begin_const(&raw const (*this).tables),
                ZoneVector::<WasmModuleBuilderWasmTable>::end_const(&raw const (*this).tables),
            ) {
                if optional::<WasmInitExpr>::to_bool_2(&raw const (*table).init) {
                    ZoneBuffer::write_u8(buffer, 0x40); // table-with-initializer
                    ZoneBuffer::write_u8(buffer, 0); // reserved byte
                }
                write_value_type(buffer, &raw const (*table).type_);
                let limits_byte = (if WasmModuleBuilderWasmTable::is_table64(table) { 4i32 } else { 0i32 }
                    | if (*table).is_shared { 2 } else { 0 }
                    | if (*table).has_maximum { 1 } else { 0 }) as u8;
                ZoneBuffer::write_u8(buffer, limits_byte);
                let write_val_to_buffer = WasmModuleBuilderWriteToClosure_2 { table, buffer: &raw mut buffer };
                WasmModuleBuilderWriteToClosure_2::call(&raw const write_val_to_buffer, (*table).min_size);
                if (*table).has_maximum {
                    WasmModuleBuilderWriteToClosure_2::call(&raw const write_val_to_buffer, (*table).max_size);
                }
                if optional::<WasmInitExpr>::to_bool_2(&raw const (*table).init) {
                    write_initializer_expression(buffer, optional::<WasmInitExpr>::deref_2(&raw const (*table).init));
                }
            }
            fixup_section(buffer, start);
        }
        // == Emit memory declaration ================================================
        if !ZoneVector::<WasmModuleBuilderWasmMemory>::empty(&raw const (*this).memories) {
            let start = emit_section(MEMORY_SECTION_CODE, buffer);
            ZoneBuffer::write_size(
                buffer,
                ZoneVector::<WasmModuleBuilderWasmMemory>::size(&raw const (*this).memories),
            );
            for memory in rt::each(
                ZoneVector::<WasmModuleBuilderWasmMemory>::begin_const(&raw const (*this).memories),
                ZoneVector::<WasmModuleBuilderWasmMemory>::end_const(&raw const (*this).memories),
            ) {
                let limits_byte = (if (*memory).is_memory64() { 4i32 } else { 0i32 }
                    | if (*memory).is_shared { 2 } else { 0 }
                    | if (*memory).has_max_pages { 1 } else { 0 }) as u8;
                ZoneBuffer::write_u8(buffer, limits_byte);
                let write_val_to_buffer = WasmModuleBuilderWriteToClosure_3 { memory, buffer: &raw mut buffer };
                WasmModuleBuilderWriteToClosure_3::call(&raw const write_val_to_buffer, (*memory).min_pages);
                if (*memory).has_max_pages {
                    WasmModuleBuilderWriteToClosure_3::call(&raw const write_val_to_buffer, (*memory).max_pages);
                }
            }
            fixup_section(buffer, start);
        }
        // == Emit event section =====================================================
        if !ZoneVector::<ModuleTypeIndex>::empty(&raw const (*this).tags) {
            let start = emit_section(TAG_SECTION_CODE, buffer);
            ZoneBuffer::write_size(buffer, ZoneVector::<ModuleTypeIndex>::size(&raw const (*this).tags));
            for type_ in rt::values(
                ZoneVector::<ModuleTypeIndex>::begin_const(&raw const (*this).tags),
                ZoneVector::<ModuleTypeIndex>::end_const(&raw const (*this).tags),
            ) {
                ZoneBuffer::write_u32v(buffer, EXCEPTION_ATTRIBUTE);
                ZoneBuffer::write_u32v_module_type_index(buffer, type_);
            }
            fixup_section(buffer, start);
        }
        // == Emit globals ===========================================================
        if !ZoneVector::<WasmModuleBuilderWasmGlobal>::empty(&raw const (*this).globals) {
            let start = emit_section(GLOBAL_SECTION_CODE, buffer);
            ZoneBuffer::write_size(buffer, ZoneVector::<WasmModuleBuilderWasmGlobal>::size(&raw const (*this).globals));
            for global in rt::each(
                ZoneVector::<WasmModuleBuilderWasmGlobal>::begin_const(&raw const (*this).globals),
                ZoneVector::<WasmModuleBuilderWasmGlobal>::end_const(&raw const (*this).globals),
            ) {
                write_value_type(buffer, &raw const (*global).type_);
                ZoneBuffer::write_u8(buffer, if (*global).mutability { 1i32 } else { 0i32 } as u8);
                write_initializer_expression(buffer, &raw const (*global).init);
            }
            fixup_section(buffer, start);
        }
        // == Emit exports ===========================================================
        if !ZoneVector::<WasmModuleBuilderWasmExport>::empty(&raw const (*this).exports) {
            let start = emit_section(EXPORT_SECTION_CODE, buffer);
            ZoneBuffer::write_size(buffer, ZoneVector::<WasmModuleBuilderWasmExport>::size(&raw const (*this).exports));
            for ex in rt::values(
                ZoneVector::<WasmModuleBuilderWasmExport>::begin_const(&raw const (*this).exports),
                ZoneVector::<WasmModuleBuilderWasmExport>::end_const(&raw const (*this).exports),
            ) {
                ZoneBuffer::write_string(buffer, ex.name);
                ZoneBuffer::write_u8(buffer, ex.kind);
                match ex.kind {
                    EXTERNAL_FUNCTION => {
                        ZoneBuffer::write_size(
                            buffer,
                            (ex.index as usize).wrapping_add(ZoneVector::<WasmFunctionImport>::size(
                                &raw const (*this).function_imports,
                            )),
                        );
                    }
                    EXTERNAL_GLOBAL => {
                        ZoneBuffer::write_size(
                            buffer,
                            (ex.index as usize)
                                .wrapping_add(ZoneVector::<WasmGlobalImport>::size(&raw const (*this).global_imports)),
                        );
                    }
                    EXTERNAL_MEMORY | EXTERNAL_TABLE => {
                        // The WasmModuleBuilder doesn't support importing tables or memories
                        // yet, so there is no index offset to add.
                        ZoneBuffer::write_size(buffer, ex.index as usize);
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
        if (*this).start_function_index >= 0 {
            let start = emit_section(START_SECTION_CODE, buffer);
            ZoneBuffer::write_size(
                buffer,
                ((*this).start_function_index as usize)
                    .wrapping_add(ZoneVector::<WasmFunctionImport>::size(&raw const (*this).function_imports)),
            );
            fixup_section(buffer, start);
        }
        // == Emit element segments ==================================================
        if !ZoneVector::<WasmModuleBuilderWasmElemSegment>::empty(&raw const (*this).element_segments) {
            let start = emit_section(ELEMENT_SECTION_CODE, buffer);
            ZoneBuffer::write_size(
                buffer,
                ZoneVector::<WasmModuleBuilderWasmElemSegment>::size(&raw const (*this).element_segments),
            );
            for segment in rt::each(
                ZoneVector::<WasmModuleBuilderWasmElemSegment>::begin_const(&raw const (*this).element_segments),
                ZoneVector::<WasmModuleBuilderWasmElemSegment>::end_const(&raw const (*this).element_segments),
            ) {
                let is_active = matches!((*segment).status, WasmModuleBuilderWasmElemSegmentStatus::StatusActive);
                // We pick the most general syntax, i.e., we always explicitly emit the
                // table index and the type, and use the expressions-as-elements syntax.
                // The initial byte is one of 0x05, 0x06, and 0x07.
                let kind_mask = if matches!((*segment).status, WasmModuleBuilderWasmElemSegmentStatus::StatusActive) {
                    2i32
                } else if matches!((*segment).status, WasmModuleBuilderWasmElemSegmentStatus::StatusDeclarative) {
                    3i32
                } else {
                    1i32
                } as u8;
                let expressions_as_elements_mask: u8 = 4;
                ZoneBuffer::write_u8(buffer, kind_mask | expressions_as_elements_mask);
                if is_active {
                    ZoneBuffer::write_u32v(buffer, (*segment).table_index);
                    write_initializer_expression(buffer, &raw const (*segment).offset);
                }
                write_value_type(buffer, &raw const (*segment).type_);
                ZoneBuffer::write_size(buffer, ZoneVector::<WasmElemSegmentEntry>::size(&raw const (*segment).entries));
                for entry in rt::values(
                    ZoneVector::<WasmElemSegmentEntry>::begin_const(&raw const (*segment).entries),
                    ZoneVector::<WasmElemSegmentEntry>::end_const(&raw const (*segment).entries),
                ) {
                    let opcode = if matches!(entry.kind, WasmElemSegmentEntryKind::GlobalGetEntry) {
                        EXPR_GLOBAL_GET
                    } else if matches!(entry.kind, WasmElemSegmentEntryKind::RefFuncEntry) {
                        EXPR_REF_FUNC
                    } else {
                        EXPR_REF_NULL
                    } as u8;
                    ZoneBuffer::write_u8(buffer, opcode);
                    ZoneBuffer::write_u32v(buffer, entry.index);
                    ZoneBuffer::write_u8(buffer, EXPR_END as u8);
                }
            }
            fixup_section(buffer, start);
        }
        // == Emit data segment count section ========================================
        if any_of_wasm_data_segment(
            ZoneVector::<WasmModuleBuilderWasmDataSegment>::begin_const(&raw const (*this).data_segments),
            ZoneVector::<WasmModuleBuilderWasmDataSegment>::end_const(&raw const (*this).data_segments),
            WasmModuleBuilderWriteToClosure { _empty: 0 },
        ) {
            ZoneBuffer::write_u8(buffer, DATA_COUNT_SECTION_CODE as u8);
            ZoneBuffer::write_u32v(buffer, 1); // section length
            ZoneBuffer::write_u32v(
                buffer,
                ZoneVector::<WasmModuleBuilderWasmDataSegment>::size(&raw const (*this).data_segments) as u32,
            );
        }
        // == Emit code ==============================================================
        if !ZoneVector::<*mut WasmFunctionBuilder>::empty(&raw const (*this).functions) {
            let start = emit_section(CODE_SECTION_CODE, buffer);
            ZoneBuffer::write_size(buffer, ZoneVector::<*mut WasmFunctionBuilder>::size(&raw const (*this).functions));
            for function in rt::values(
                ZoneVector::<*mut WasmFunctionBuilder>::begin_const(&raw const (*this).functions),
                ZoneVector::<*mut WasmFunctionBuilder>::end_const(&raw const (*this).functions),
            ) {
                WasmFunctionBuilder::write_body(function, buffer);
            }
            fixup_section(buffer, start);
        }
        // == Emit data segments =====================================================
        if !ZoneVector::<WasmModuleBuilderWasmDataSegment>::empty(&raw const (*this).data_segments) {
            let start = emit_section(DATA_SECTION_CODE, buffer);
            ZoneBuffer::write_size(
                buffer,
                ZoneVector::<WasmModuleBuilderWasmDataSegment>::size(&raw const (*this).data_segments),
            );
            for at_13 in rt::each(
                ZoneVector::<WasmModuleBuilderWasmDataSegment>::begin_const(&raw const (*this).data_segments),
                ZoneVector::<WasmModuleBuilderWasmDataSegment>::end_const(&raw const (*this).data_segments),
            ) {
                rt::local!(segment = WasmModuleBuilderWasmDataSegment::construct_copy(at_13));
                if (*segment).is_active {
                    ZoneBuffer::write_u8(buffer, 0); // linear memory segment
                    ZoneBuffer::write_u8(buffer, EXPR_I32_CONST as u8); // constant expression for dest
                    ZoneBuffer::write_u32v(buffer, (*segment).dest);
                    ZoneBuffer::write_u8(buffer, EXPR_END as u8);
                } else {
                    ZoneBuffer::write_u8(buffer, SegmentFlags::Passive as u8);
                }
                ZoneBuffer::write_u32v(buffer, ZoneVector::<u8>::size(&raw const (*segment).data) as u32);
                ZoneBuffer::write(
                    buffer,
                    ZoneVector::<u8>::data(&raw mut (*segment).data),
                    ZoneVector::<u8>::size(&raw const (*segment).data),
                );
            }
            fixup_section(buffer, start);
        }
        // == Emit names =============================================================
        if num_function_names > 0 || !ZoneVector::<WasmFunctionImport>::empty(&raw const (*this).function_imports) {
            // Emit the section code.
            ZoneBuffer::write_u8(buffer, UNKNOWN_SECTION_CODE as u8);
            // Emit a placeholder for the length.
            let start = ZoneBuffer::reserve_u32v(buffer);
            // Emit the section string.
            ZoneBuffer::write_string(
                buffer,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"name".as_ptr(),
                    __size: 4,
                    _of: std::marker::PhantomData,
                },
            );
            // Emit a subsection for the function names.
            ZoneBuffer::write_u8(buffer, NameSectionKindCode::FunctionCode as u8);
            // Emit a placeholder for the subsection length.
            let functions_start = ZoneBuffer::reserve_u32v(buffer);
            // Emit the function names.
            // Imports are always named.
            let num_imports = ZoneVector::<WasmFunctionImport>::size(&raw const (*this).function_imports) as u32;
            ZoneBuffer::write_size(buffer, num_imports.wrapping_add(num_function_names) as usize);
            let mut function_index: u32 = 0;
            while function_index < num_imports {
                let import = ZoneVector::<WasmFunctionImport>::index_const(
                    &raw const (*this).function_imports,
                    function_index as usize,
                );
                ZoneBuffer::write_u32v(buffer, function_index);
                ZoneBuffer::write_string(buffer, (*import).name);
                function_index += 1;
            }
            if num_function_names > 0 {
                for function in rt::values(
                    ZoneVector::<*mut WasmFunctionBuilder>::begin_const(&raw const (*this).functions),
                    ZoneVector::<*mut WasmFunctionBuilder>::end_const(&raw const (*this).functions),
                ) {
                    if !(*function).name.empty() {
                        ZoneBuffer::write_u32v(buffer, function_index);
                        ZoneBuffer::write_string(buffer, (*function).name);
                    }
                    function_index = function_index.wrapping_add(1);
                }
            }
            fixup_section(buffer, functions_start);
            fixup_section(buffer, start);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilderWriteToClosure_2 {
    pub table: *const WasmModuleBuilderWasmTable,
    pub buffer: *mut *mut ZoneBuffer,
}

impl WasmModuleBuilderWriteToClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: u32) {
        if WasmModuleBuilderWasmTable::is_table64((*this).table) {
            ZoneBuffer::write_u64v(*(*this).buffer, val as usize);
        } else {
            ZoneBuffer::write_u32v(*(*this).buffer, val);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WasmModuleBuilderWriteToClosure_3 {
    pub memory: *const WasmModuleBuilderWasmMemory,
    pub buffer: *mut *mut ZoneBuffer,
}

impl WasmModuleBuilderWriteToClosure_3 {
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
pub struct WasmModuleBuilderWriteToClosure {
    pub _empty: u8,
}

impl WasmModuleBuilderWriteToClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, segment: *const WasmModuleBuilderWasmDataSegment) -> bool {
        !(*segment).is_active
    }
}

impl Call<*const WasmModuleBuilderWasmDataSegment, bool, 0, (), 0> for WasmModuleBuilderWriteToClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, segment: *const WasmModuleBuilderWasmDataSegment) -> bool {
        WasmModuleBuilderWriteToClosure::call(this, segment)
    }
}
