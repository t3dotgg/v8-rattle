// Copyright 2022 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/wasm/wasm-disassembler-impl.h

use crate::lib::__memory::unique_ptr::unique_ptr_OffsetsProvider;
use crate::lib::__vector::vector::{__Cr_vector_LabelInfo_450ce, vector_BigO, vector_RecGroup, vector_i32};
use crate::lib::set::set_u32;
use crate::src::codegen::signature::Signature;
use crate::src::copies::lib::__memory::unique_ptr::make_unique_OffsetsProvider_0;
use crate::src::wasm::decoder::{Decoder, Decoder_FullValidationTag, ITracer};
use crate::src::wasm::function_body_decoder_impl::WasmDecoder;
use crate::src::wasm::names_provider::{NamesProvider, NamesProvider_IndexAsComment};
use crate::src::wasm::string_builder::{StringBuilder, op_shl_u32};
use crate::src::wasm::string_builder_multiline::{LabelInfo, MultiLineStringBuilder};
use crate::src::wasm::value_type::{HeapType, ModuleTypeIndex, ValueType};
use crate::src::wasm::wasm_features::{WasmDetectedFeatures, WasmEnabledFeatures};
use crate::src::wasm::wasm_module::{ModuleWireBytes, WasmFunction, WasmModule};
use crate::src::wasm::wasm_opcodes::{WasmOpcode, kExprUnreachable};
use crate::src::zone::zone::Zone;

///
/// Configuration flags for aspects of behavior where we might want to change
/// our minds. {true} is the legacy DevTools behavior.
pub const kSkipFunctionTypesInTypeSection: bool = true;

pub const kIndicesAsComments: NamesProvider_IndexAsComment = NamesProvider::kIndexAsComment;

pub const kSkipDataSegmentNames: bool = true;

//
// Helpers.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Indentation {
    pub current_: i32,
    pub delta_: i32,
}

impl Indentation {
    #[inline]
    pub unsafe fn new(current: i32, delta: i32) -> Self { Self { current_: current, delta_: delta } }

    #[inline]
    pub unsafe fn Extra(this: *mut Self, extra: i32) -> Self {
        Self::new((*this).current_.wrapping_add(extra), (*this).delta_)
    }

    #[inline]
    pub unsafe fn increase(this: *mut Self) { (*this).current_ = (*this).current_.wrapping_add((*this).delta_); }

    #[inline]
    pub unsafe fn decrease(this: *mut Self) { (*this).current_ = (*this).current_.wrapping_sub((*this).delta_); }

    #[inline]
    pub unsafe fn current(this: *mut Self) -> i32 { (*this).current_ }
}

#[inline]
pub unsafe fn op_shl_Indentation(sb: *mut StringBuilder, mut indentation: Indentation) -> *mut StringBuilder {
    let ptr = StringBuilder::allocate(sb, Indentation::current(&raw mut indentation) as usize);
    rt::memset(ptr as *mut rt::c_void, b' ' as i32, Indentation::current(&raw mut indentation) as usize);
    sb
}

#[inline]
pub unsafe fn op_shl(sb: *mut StringBuilder, mut n: usize) -> *mut StringBuilder {
    if n == 0 {
        *StringBuilder::allocate(sb, 1) = b'0' as i8;
        return sb;
    }
    rt::local!(buffer, [i8; 20]);
    let end = (buffer as *mut i8).add(op_shl_kBufferSize);
    let mut out = end;
    while n != 0 {
        out = out.sub(1);
        *out = (b'0' as usize).wrapping_add(n % 10) as i8;
        n = n / 10;
    }
    StringBuilder::write(sb, out, rt::ptr_diff(end, out) as usize);
    sb
}

/// Just enough for a uint64.
pub const op_shl_kBufferSize: usize = 20;

#[inline]
pub unsafe fn op_shl_ModuleTypeIndex(sb: *mut StringBuilder, index: ModuleTypeIndex) -> *mut StringBuilder {
    op_shl_u32(sb, index.base.index)
}

//
// OffsetsProvider.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffsetsProvider_vtable {
    pub TypeOffset: unsafe fn(*mut OffsetsProvider, u32),
    pub ImportOffset: unsafe fn(*mut OffsetsProvider, u32),
    pub ImportsDone: unsafe fn(*mut OffsetsProvider, *const WasmModule),
    pub TableOffset: unsafe fn(*mut OffsetsProvider, u32),
    pub MemoryOffset: unsafe fn(*mut OffsetsProvider, u32),
    pub TagOffset: unsafe fn(*mut OffsetsProvider, u32),
    pub GlobalOffset: unsafe fn(*mut OffsetsProvider, u32),
    pub StartOffset: unsafe fn(*mut OffsetsProvider, u32),
    pub ElementOffset: unsafe fn(*mut OffsetsProvider, u32),
    pub DataOffset: unsafe fn(*mut OffsetsProvider, u32),
    pub StringOffset: unsafe fn(*mut OffsetsProvider, u32),
    pub RecGroupOffset: unsafe fn(*mut OffsetsProvider, u32, u32),
    pub Bytes: unsafe fn(*mut OffsetsProvider, *const u8, u32),
    pub Description: unsafe fn(*mut OffsetsProvider, *const i8),
    pub Description_2: unsafe fn(*mut OffsetsProvider, *const i8, usize),
    pub Description_3: unsafe fn(*mut OffsetsProvider, u32),
    pub Description_4: unsafe fn(*mut OffsetsProvider, usize),
    pub Description_5: unsafe fn(*mut OffsetsProvider, u32),
    pub Description_6: unsafe fn(*mut OffsetsProvider, u32),
    pub Description_7: unsafe fn(*mut OffsetsProvider, *const Signature<ValueType>),
    pub NextLine: unsafe fn(*mut OffsetsProvider),
    pub NextLineIfFull: unsafe fn(*mut OffsetsProvider),
    pub NextLineIfNonEmpty: unsafe fn(*mut OffsetsProvider),
    pub InitializerExpression: unsafe fn(*mut OffsetsProvider, *const u8, *const u8, u32),
    pub FunctionBody: unsafe fn(*mut OffsetsProvider, *const WasmFunction, *const u8),
    pub FunctionName: unsafe fn(*mut OffsetsProvider, u32),
    pub NameSection: unsafe fn(*mut OffsetsProvider, *const u8, *const u8, u32),
    pub destroy: unsafe fn(*mut OffsetsProvider),
    pub delete: unsafe fn(*mut OffsetsProvider),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffsetsProvider {
    pub base: ITracer,
    pub num_imported_tables_: u32,
    pub num_imported_globals_: u32,
    pub num_imported_tags_: u32,
    pub type_offsets_: vector_BigO,
    pub import_offsets_: vector_BigO,
    pub table_offsets_: vector_BigO,
    pub tag_offsets_: vector_BigO,
    pub global_offsets_: vector_BigO,
    pub element_offsets_: vector_BigO,
    pub data_offsets_: vector_BigO,
    pub string_offsets_: vector_BigO,
    pub memory_offset_: u32,
    pub start_offset_: u32,
    pub recgroups_: vector_RecGroup,
}

pub static OffsetsProvider_VTABLE: rt::Const<(rt::VTable<OffsetsProvider_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: OffsetsProvider_vtable {
        TypeOffset: OffsetsProvider::TypeOffset,
        ImportOffset: OffsetsProvider::ImportOffset,
        ImportsDone: OffsetsProvider::ImportsDone,
        TableOffset: OffsetsProvider::TableOffset,
        MemoryOffset: OffsetsProvider::MemoryOffset,
        TagOffset: OffsetsProvider::TagOffset,
        GlobalOffset: OffsetsProvider::GlobalOffset,
        StartOffset: OffsetsProvider::StartOffset,
        ElementOffset: OffsetsProvider::ElementOffset,
        DataOffset: OffsetsProvider::DataOffset,
        StringOffset: OffsetsProvider::StringOffset,
        RecGroupOffset: OffsetsProvider::RecGroupOffset,
        Bytes: OffsetsProvider::Bytes,
        Description: OffsetsProvider::Description_i8_ptr,
        Description_2: OffsetsProvider::Description_i8_ptr_usize,
        Description_3: OffsetsProvider::Description,
        Description_4: OffsetsProvider::Description_usize,
        Description_5: |p0, p1| unsafe { OffsetsProvider::Description_ValueType(p0, rt::same_bytes(p1)) },
        Description_6: |p0, p1| unsafe { OffsetsProvider::Description_HeapType(p0, rt::same_bytes(p1)) },
        Description_7: OffsetsProvider::Description_FunctionSig_ptr,
        NextLine: OffsetsProvider::NextLine,
        NextLineIfFull: OffsetsProvider::NextLineIfFull,
        NextLineIfNonEmpty: OffsetsProvider::NextLineIfNonEmpty,
        InitializerExpression: |p0, p1, p2, p3| unsafe {
            OffsetsProvider::InitializerExpression(p0, p1, p2, rt::same_bytes(p3))
        },
        FunctionBody: OffsetsProvider::FunctionBody,
        FunctionName: OffsetsProvider::FunctionName,
        NameSection: OffsetsProvider::NameSection,
        destroy: OffsetsProvider::dtor,
        delete: |p0| unsafe {
            OffsetsProvider::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl OffsetsProvider {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const OffsetsProvider_VTABLE.0.0.slots as *const rt::Table;
        vector_RecGroup::__Cr_dtor_6810b(&raw mut (*this).recgroups_);
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).string_offsets_);
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).data_offsets_);
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).element_offsets_);
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).global_offsets_);
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).tag_offsets_);
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).table_offsets_);
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).import_offsets_);
        vector_BigO::__Cr_dtor_6810b(&raw mut (*this).type_offsets_);
        ITracer::dtor(this as *mut ITracer);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffsetsProvider_RecGroup {
    pub offset: u32,
    pub start_type_index: u32,
    /// Exclusive.
    pub end_type_index: u32,
}

impl OffsetsProvider_RecGroup {
    /// For convenience: built-in support for "maybe" values, useful at the
    /// end of iteration.
    pub const kInvalid: u32 = !0;

    #[inline]
    pub unsafe fn Invalid() -> Self {
        Self { offset: Self::kInvalid, start_type_index: Self::kInvalid, end_type_index: Self::kInvalid }
    }

    #[inline]
    pub unsafe fn valid(this: *mut Self) -> bool { (*this).start_type_index != Self::kInvalid }
}

impl OffsetsProvider {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut ITracer) = ITracer::new();
        (*this).base.vptr = &raw const OffsetsProvider_VTABLE.0.0.slots as *const rt::Table;
        (*this).num_imported_tables_ = 0;
        (*this).num_imported_globals_ = 0;
        (*this).num_imported_tags_ = 0;
        (*this).type_offsets_ = vector_BigO::new();
        (*this).import_offsets_ = vector_BigO::new();
        (*this).table_offsets_ = vector_BigO::new();
        (*this).tag_offsets_ = vector_BigO::new();
        (*this).global_offsets_ = vector_BigO::new();
        (*this).element_offsets_ = vector_BigO::new();
        (*this).data_offsets_ = vector_BigO::new();
        (*this).string_offsets_ = vector_BigO::new();
        (*this).memory_offset_ = 0;
        (*this).start_offset_ = 0;
        (*this).recgroups_ = vector_RecGroup::new();
    }

    #[inline]
    pub unsafe fn TypeOffset(this: *mut Self, offset: u32) {
        vector_BigO::__Cr_push_back_T_7444b(&raw mut (*this).type_offsets_, offset);
    }

    #[inline]
    pub unsafe fn ImportOffset(this: *mut Self, offset: u32) {
        vector_BigO::__Cr_push_back_T_7444b(&raw mut (*this).import_offsets_, offset);
    }

    #[inline]
    pub unsafe fn TableOffset(this: *mut Self, offset: u32) {
        vector_BigO::__Cr_push_back_T_7444b(&raw mut (*this).table_offsets_, offset);
    }

    #[inline]
    pub unsafe fn MemoryOffset(this: *mut Self, offset: u32) { (*this).memory_offset_ = offset; }

    #[inline]
    pub unsafe fn TagOffset(this: *mut Self, offset: u32) {
        vector_BigO::__Cr_push_back_T_7444b(&raw mut (*this).tag_offsets_, offset);
    }

    #[inline]
    pub unsafe fn GlobalOffset(this: *mut Self, offset: u32) {
        vector_BigO::__Cr_push_back_T_7444b(&raw mut (*this).global_offsets_, offset);
    }

    #[inline]
    pub unsafe fn StartOffset(this: *mut Self, offset: u32) { (*this).start_offset_ = offset; }

    #[inline]
    pub unsafe fn ElementOffset(this: *mut Self, offset: u32) {
        vector_BigO::__Cr_push_back_T_7444b(&raw mut (*this).element_offsets_, offset);
    }

    #[inline]
    pub unsafe fn DataOffset(this: *mut Self, offset: u32) {
        vector_BigO::__Cr_push_back_T_7444b(&raw mut (*this).data_offsets_, offset);
    }

    #[inline]
    pub unsafe fn StringOffset(this: *mut Self, offset: u32) {
        vector_BigO::__Cr_push_back_T_7444b(&raw mut (*this).string_offsets_, offset);
    }

    #[inline]
    pub unsafe fn RecGroupOffset(this: *mut Self, offset: u32, group_size: u32) {
        let start_index = vector_BigO::size(&raw const (*this).type_offsets_) as u32;
        vector_RecGroup::__Cr_push_back_T_780bf(
            &raw mut (*this).recgroups_,
            OffsetsProvider_RecGroup {
                offset,
                start_type_index: start_index,
                end_type_index: start_index.wrapping_add(group_size),
            },
        );
    }

    #[inline]
    pub unsafe fn ImportsDone(this: *mut Self, module: *const WasmModule) {
        (*this).num_imported_tables_ = (*module).num_imported_tables;
        (*this).num_imported_globals_ = (*module).num_imported_globals;
        (*this).num_imported_tags_ = (*module).num_imported_tags;
    }

    /// Unused by this tracer:
    #[inline]
    pub unsafe fn Bytes(this: *mut Self, start: *const u8, count: u32) {}

    #[inline]
    pub unsafe fn Description_i8_ptr(this: *mut Self, desc: *const i8) {}

    #[inline]
    pub unsafe fn Description_i8_ptr_usize(this: *mut Self, desc: *const i8, length: usize) {}

    #[inline]
    pub unsafe fn Description(this: *mut Self, number: u32) {}

    #[inline]
    pub unsafe fn Description_usize(this: *mut Self, number: usize) {}

    #[inline]
    pub unsafe fn Description_ValueType(this: *mut Self, type_: ValueType) {}

    #[inline]
    pub unsafe fn Description_HeapType(this: *mut Self, type_: HeapType) {}

    #[inline]
    pub unsafe fn Description_FunctionSig_ptr(this: *mut Self, sig: *const Signature<ValueType>) {}

    #[inline]
    pub unsafe fn NextLine(this: *mut Self) {}

    #[inline]
    pub unsafe fn NextLineIfFull(this: *mut Self) {}

    #[inline]
    pub unsafe fn NextLineIfNonEmpty(this: *mut Self) {}

    #[inline]
    pub unsafe fn InitializerExpression(this: *mut Self, start: *const u8, end: *const u8, expected_type: ValueType) {}

    #[inline]
    pub unsafe fn FunctionBody(this: *mut Self, func: *const WasmFunction, start: *const u8) {}

    #[inline]
    pub unsafe fn FunctionName(this: *mut Self, func_index: u32) {}

    #[inline]
    pub unsafe fn NameSection(this: *mut Self, start: *const u8, end: *const u8, offset: u32) {}

    #[inline]
    pub unsafe fn type_offset(this: *mut Self, index: u32) -> u32 {
        *vector_BigO::op_index(&raw mut (*this).type_offsets_, index as usize)
    }

    #[inline]
    pub unsafe fn import_offset(this: *mut Self, index: u32) -> u32 {
        *vector_BigO::op_index(&raw mut (*this).import_offsets_, index as usize)
    }

    #[inline]
    pub unsafe fn element_offset(this: *mut Self, index: u32) -> u32 {
        *vector_BigO::op_index(&raw mut (*this).element_offsets_, index as usize)
    }

    #[inline]
    pub unsafe fn data_offset(this: *mut Self, index: u32) -> u32 {
        *vector_BigO::op_index(&raw mut (*this).data_offsets_, index as usize)
    }

    #[inline]
    pub unsafe fn string_offset(this: *mut Self, index: u32) -> u32 {
        *vector_BigO::op_index(&raw mut (*this).string_offsets_, index as usize)
    }

    #[inline]
    pub unsafe fn table_offset(this: *mut Self, index: u32) -> u32 {
        *vector_BigO::op_index(
            &raw mut (*this).table_offsets_,
            index.wrapping_sub((*this).num_imported_tables_) as usize,
        )
    }

    #[inline]
    pub unsafe fn tag_offset(this: *mut Self, index: u32) -> u32 {
        *vector_BigO::op_index(&raw mut (*this).tag_offsets_, index.wrapping_sub((*this).num_imported_tags_) as usize)
    }

    #[inline]
    pub unsafe fn global_offset(this: *mut Self, index: u32) -> u32 {
        *vector_BigO::op_index(
            &raw mut (*this).global_offsets_,
            index.wrapping_sub((*this).num_imported_globals_) as usize,
        )
    }

    #[inline]
    pub unsafe fn memory_offset(this: *mut Self) -> u32 { (*this).memory_offset_ }

    #[inline]
    pub unsafe fn start_offset(this: *mut Self) -> u32 { (*this).start_offset_ }

    #[inline]
    pub unsafe fn recgroup(this: *mut Self, index: u32) -> OffsetsProvider_RecGroup {
        if index as usize >= vector_RecGroup::size(&raw const (*this).recgroups_) {
            return OffsetsProvider_RecGroup::Invalid();
        }
        *vector_RecGroup::op_index(&raw mut (*this).recgroups_, index as usize)
    }
}

#[inline]
pub unsafe fn AllocateOffsetsProvider() -> unique_ptr_OffsetsProvider { make_unique_OffsetsProvider_0() }

//
// FunctionBodyDisassembler.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionBodyDisassembler {
    pub base: WasmDecoder<Decoder_FullValidationTag, 0>,
    pub func_index_: u32,
    pub current_opcode_: WasmOpcode,
    pub wire_bytes_: ModuleWireBytes,
    pub names_: *mut NamesProvider,
    pub used_types_: set_u32,
    pub label_stack_: __Cr_vector_LabelInfo_450ce,
    pub out_: *mut MultiLineStringBuilder,
    /// Labels use two different indexing systems: for looking them up in the
    /// name section, they're indexed by order of occurrence; for generating names
    /// like "$label0", the order in which they show up as targets of branch
    /// instructions is used for generating consecutive names.
    /// (This is legacy wasmparser behavior; we could change it.)
    pub label_occurrence_index_: u32,
    pub label_generation_index_: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionBodyDisassembler_vtable {
    pub destroy: unsafe fn(*mut FunctionBodyDisassembler),
    pub delete: unsafe fn(*mut FunctionBodyDisassembler),
    pub onFirstError: unsafe fn(*mut FunctionBodyDisassembler),
}

impl rt::Destroy for FunctionBodyDisassembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionBodyDisassembler) { FunctionBodyDisassembler::dtor(this) }
}

pub static FunctionBodyDisassembler_VTABLE: rt::Const<(rt::VTable<FunctionBodyDisassembler_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: FunctionBodyDisassembler_vtable {
            destroy: FunctionBodyDisassembler::dtor,
            delete: |p0| unsafe {
                FunctionBodyDisassembler::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            onFirstError: |p0| unsafe { Decoder::onFirstError(p0 as *mut Decoder) },
        },
    },));

impl FunctionBodyDisassembler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base.vptr = &raw const FunctionBodyDisassembler_VTABLE.0.0.slots as *const rt::Table;
        __Cr_vector_LabelInfo_450ce::__Cr_dtor_6810b(&raw mut (*this).label_stack_);
        set_u32::__Cr_dtor_92975(&raw mut (*this).used_types_);
        WasmDecoder::<Decoder_FullValidationTag, 0>::wasm_dtor_d87e2(
            this as *mut WasmDecoder<Decoder_FullValidationTag, 0>,
        );
    }
}

pub type FunctionBodyDisassembler_FunctionHeader = bool;
impl FunctionBodyDisassembler {
    pub const kSkipHeader: FunctionBodyDisassembler_FunctionHeader = false;
    pub const kPrintHeader: FunctionBodyDisassembler_FunctionHeader = true;

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        zone: *mut Zone,
        module: *const WasmModule,
        func_index: u32,
        detected: *mut WasmDetectedFeatures,
        sig: *const Signature<ValueType>,
        start: *const u8,
        end: *const u8,
        offset: u32,
        wire_bytes: ModuleWireBytes,
        names: *mut NamesProvider,
    ) {
        WasmDecoder::<Decoder_FullValidationTag, 0>::wasm_ctor_Zone_ptr_WasmModule_ptr_WasmEnabledFeatures_Was_75e10(
            this as *mut WasmDecoder<Decoder_FullValidationTag, 0>,
            zone,
            module,
            WasmEnabledFeatures::All(),
            detected,
            sig,
            start,
            end,
            offset,
        );
        (*this).base.base.vptr = &raw const FunctionBodyDisassembler_VTABLE.0.0.slots as *const rt::Table;
        (*this).func_index_ = func_index;
        (*this).current_opcode_ = kExprUnreachable;
        (*this).wire_bytes_ = wire_bytes;
        (*this).names_ = names;
        set_u32::ctor(&raw mut (*this).used_types_);
        (*this).label_stack_ = __Cr_vector_LabelInfo_450ce::new();
        (*this).label_occurrence_index_ = 0;
        (*this).label_generation_index_ = 0;
    }

    #[inline]
    pub unsafe fn used_types(this: *mut Self) -> *mut set_u32 { &raw mut (*this).used_types_ }

    #[inline]
    pub unsafe fn label_info(this: *mut Self, depth: i32) -> *mut LabelInfo {
        __Cr_vector_LabelInfo_450ce::op_index(
            &raw mut (*this).label_stack_,
            __Cr_vector_LabelInfo_450ce::size(&raw const (*this).label_stack_)
                .wrapping_sub(1)
                .wrapping_sub(depth as usize),
        )
    }
}

//
// ModuleDisassembler.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ModuleDisassembler {
    pub out_: *mut MultiLineStringBuilder,
    pub module_: *const WasmModule,
    pub names_: *mut NamesProvider,
    pub wire_bytes_: ModuleWireBytes,
    pub start_: *const u8,
    pub zone_: Zone,
    pub offsets_: unique_ptr_OffsetsProvider,
    pub function_body_offsets_: *mut vector_i32,
}

impl rt::Destroy for ModuleDisassembler {
    #[inline(always)]
    unsafe fn destroy(this: *mut ModuleDisassembler) { ModuleDisassembler::dtor(this) }
}
