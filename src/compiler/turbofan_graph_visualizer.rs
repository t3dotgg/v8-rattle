// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turbofan-graph-visualizer.cc, src/compiler/turbofan-graph-visualizer.h

use crate::imports::strcmp;
use crate::include::v8_platform::Platform;
use crate::lib::algorithm::replace;
use crate::lib::array::array;
use crate::lib::fstream::{basic_filebuf, basic_ofstream};
use crate::lib::ios::{BasicIosVtable, basic_ios, ios_base};
use crate::lib::memory::UniquePtrI8Array;
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::ostream::{BasicOstreamVtable, basic_ostream, print_i8, print_str, print_string};
use crate::lib::regex::{ECMA_SCRIPT, MATCH_DEFAULT, basic_regex, regex_replace};
use crate::lib::span::span;
use crate::lib::sstream::{basic_ostringstream, basic_stringstream};
use crate::lib::stack::StackNode;
use crate::lib::string::basic_string;
use crate::lib::unordered_map::UnorderedMapUsizeI32;
use crate::lib::vector::{
    VectorI32Allocator, VectorInlinedFunctionHolder, VectorSharedFunctionInfoHandleAllocator, VectorU32Allocator,
    VectorWasmFunction,
};
use crate::src::base::address_region::PrintOpcode;
use crate::src::base::bit_field::{BitFieldAddressingMode, BitFieldArchOpcode, BitFieldFlagsCondition, BitFieldFlagsMode};
use crate::src::base::logging::unreachable;
use crate::src::base::platform::platform::OS;
use crate::src::base::string_format::{JSONEscaped, print_json_escaped};
use crate::src::base::strings::sn_print_f;
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::codegen::machine_type::{is_floating_point, machine_repr_to_string};
use crate::src::codegen::optimized_compilation_info::{InlinedFunctionHolder, OptimizedCompilationInfo};
use crate::src::codegen::register_base::{NUM_REGISTERS, RegisterBase, print_register};
use crate::src::codegen::source_position::{SourcePosition, WasmInliningPosition};
use crate::src::codegen::x64::register_x64::{Register, XMMRegister, YMMRegister};
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::MAX_INT;
use crate::src::compiler::all_nodes::AllNodes;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, BasicPolicy, ConstantOperand, ExtendedPolicy, GapPosition, ImmediateOperand, ImmediateType,
    Instruction, InstructionBlock, InstructionOperand, InstructionOperandKind, InstructionSequence, LocationOperand,
    MoveOperands, ParallelMove, PhiInstruction, RpoNumber, UnallocatedOperand, print_addressing_mode,
    print_arch_opcode, print_constant, print_flags_condition, print_flags_mode, print_instruction, print_rpo_number,
};
use crate::src::compiler::backend::instruction_codes::{AddressingMode, FlagsMode};
use crate::src::compiler::backend::register_allocator::{
    DoubleEndedSplitVector, LifetimePosition, LiveRange, LiveRangeBundle, RegisterAllocationData, SpillRange,
    TopLevelLiveRange, UseInterval, UsePosition,
};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::node::{InputsConstIterator, Node};
use crate::src::compiler::node_origin_table::{NodeOrigin, NodeOriginTable};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::{Operator, PrintVerbosity, print_operator};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::schedule::{BasicBlock, BasicBlockControl, Schedule};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::{Type, print_type};
use crate::src::copies::lib::fstream::BasicOfstreamVtable;
use crate::src::copies::lib::ostream::endl;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::init::v8::V8;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::{HeapObject, is_script_heap_object, is_string};
use crate::src::objects::js_function::JSFunction;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{String, SubStringRange, SubStringRangeIterator};
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedStringUnion};
use crate::src::objects::tagged_impl::print_with_os;
use crate::src::objects::union::Union;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::ostreams::{AsEscapedUC16ForJSON, print_as_escaped_uc16_for_json};
use crate::src::wasm::compilation_environment::{WireBytesStorage, WireBytesStorageVtable};
use crate::src::wasm::wasm_code_manager::NativeModule;
use crate::src::wasm::wasm_disassembler::{disassemble_function, disassemble_function_u8};
use crate::src::wasm::wasm_module::{ModuleWireBytes, WasmModule};
use crate::src::wasm::wasm_objects::{WasmExportedFunctionData, WasmTrustedInstanceData};
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneStack, ZoneVector};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboJsonFile {
    pub vptr: *const rt::Table,
    pub __sb: basic_filebuf,
    pub base: basic_ios,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboJsonFileVtable {
    pub destroy: unsafe extern "C" fn(*mut TurboJsonFile),
    pub delete: unsafe extern "C" fn(*mut TurboJsonFile),
}

impl rt::Destroy for TurboJsonFile {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurboJsonFile) { TurboJsonFile::destroy(this) }
}

unsafe extern "C" fn turbo_json_file_vtable_destroy(p0: *mut TurboJsonFile) { TurboJsonFile::destroy(p0) }
unsafe extern "C" fn turbo_json_file_vtable_delete(p0: *mut TurboJsonFile) {
    TurboJsonFile::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn turbo_json_file_vtable_destroy_2(p0: *mut basic_ios) {
    TurboJsonFile::destroy((p0 as *mut u8).sub(offset_of!(TurboJsonFile, base)) as *mut TurboJsonFile)
}
unsafe extern "C" fn turbo_json_file_vtable_delete_2(p0: *mut basic_ios) {
    TurboJsonFile::destroy((p0 as *mut u8).sub(offset_of!(TurboJsonFile, base)) as *mut TurboJsonFile);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(TurboJsonFile, base)) as *mut rt::c_void);
}
pub static TURBO_JSON_FILE_VTABLE: rt::Const<(rt::VTableOf<TurboJsonFileVtable, 1>, rt::VTableOf<BasicIosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(TurboJsonFile, base) as isize],
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: TurboJsonFileVtable {
                destroy: turbo_json_file_vtable_destroy,
                delete: turbo_json_file_vtable_delete,
            },
        },
        rt::VTableOf {
            offsets: [-(offset_of!(TurboJsonFile, base) as isize)],
            offset_to_top: -(offset_of!(TurboJsonFile, base) as isize),
            type_info: std::ptr::null(),
            slots: BasicIosVtable {
                destroy: turbo_json_file_vtable_destroy_2,
                delete: turbo_json_file_vtable_delete_2,
            },
        },
    ));

unsafe extern "C" fn turbo_json_file_vtt_destroy(p0: *mut basic_ofstream) { basic_ofstream::destroy(p0) }
unsafe extern "C" fn turbo_json_file_vtt_delete(p0: *mut basic_ofstream) {
    basic_ofstream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn turbo_json_file_vtt_destroy_2(p0: *mut basic_ios) {
    basic_ofstream::destroy((p0 as *mut u8).sub(offset_of!(basic_ofstream, base)) as *mut basic_ofstream)
}
unsafe extern "C" fn turbo_json_file_vtt_delete_2(p0: *mut basic_ios) {
    basic_ofstream::destroy((p0 as *mut u8).sub(offset_of!(basic_ofstream, base)) as *mut basic_ofstream);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(basic_ofstream, base)) as *mut rt::c_void);
}
unsafe extern "C" fn turbo_json_file_vtt_destroy_3(p0: *mut basic_ostream) { basic_ostream::destroy(p0) }
unsafe extern "C" fn turbo_json_file_vtt_delete_3(p0: *mut basic_ostream) {
    basic_ostream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn turbo_json_file_vtt_destroy_4(p0: *mut basic_ios) {
    basic_ostream::destroy((p0 as *mut u8).sub(176) as *mut basic_ostream)
}
unsafe extern "C" fn turbo_json_file_vtt_delete_4(p0: *mut basic_ios) {
    basic_ostream::destroy((p0 as *mut u8).sub(176) as *mut basic_ostream);
    rt::operator_delete((p0 as *mut u8).sub(176) as *mut rt::c_void);
}
static TURBO_JSON_FILE_VTT_TABLES: rt::Const<(
    rt::VTableOf<BasicOfstreamVtable, 1>,
    rt::VTableOf<BasicIosVtable, 1>,
    rt::VTableOf<BasicOstreamVtable, 1>,
    rt::VTableOf<BasicIosVtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [176],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BasicOfstreamVtable { destroy: turbo_json_file_vtt_destroy, delete: turbo_json_file_vtt_delete },
    },
    rt::VTableOf {
        offsets: [-176],
        offset_to_top: -176,
        type_info: std::ptr::null(),
        slots: BasicIosVtable { destroy: turbo_json_file_vtt_destroy_2, delete: turbo_json_file_vtt_delete_2 },
    },
    rt::VTableOf {
        offsets: [176],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BasicOstreamVtable { destroy: turbo_json_file_vtt_destroy_3, delete: turbo_json_file_vtt_delete_3 },
    },
    rt::VTableOf {
        offsets: [-176],
        offset_to_top: -176,
        type_info: std::ptr::null(),
        slots: BasicIosVtable { destroy: turbo_json_file_vtt_destroy_4, delete: turbo_json_file_vtt_delete_4 },
    },
));
pub static TURBO_JSON_FILE_VTT: rt::Const<[*const rt::Table; 6]> = rt::Const::new([
    &raw const TURBO_JSON_FILE_VTABLE.0.0.slots as *const rt::Table,
    &raw const TURBO_JSON_FILE_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const TURBO_JSON_FILE_VTT_TABLES.0.2.slots as *const rt::Table,
    &raw const TURBO_JSON_FILE_VTT_TABLES.0.3.slots as *const rt::Table,
    &raw const TURBO_JSON_FILE_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const TURBO_JSON_FILE_VTABLE.0.1.slots as *const rt::Table,
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboCfgFile {
    pub vptr: *const rt::Table,
    pub __sb: basic_filebuf,
    pub base: basic_ios,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboCfgFileVtable {
    pub destroy: unsafe extern "C" fn(*mut TurboCfgFile),
    pub delete: unsafe extern "C" fn(*mut TurboCfgFile),
}

impl rt::Destroy for TurboCfgFile {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurboCfgFile) { TurboCfgFile::destroy(this) }
}

unsafe extern "C" fn turbo_cfg_file_vtt_destroy(p0: *mut basic_ofstream) { basic_ofstream::destroy(p0) }
unsafe extern "C" fn turbo_cfg_file_vtt_delete(p0: *mut basic_ofstream) {
    basic_ofstream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn turbo_cfg_file_vtt_destroy_2(p0: *mut basic_ios) {
    basic_ofstream::destroy((p0 as *mut u8).sub(offset_of!(basic_ofstream, base)) as *mut basic_ofstream)
}
unsafe extern "C" fn turbo_cfg_file_vtt_delete_2(p0: *mut basic_ios) {
    basic_ofstream::destroy((p0 as *mut u8).sub(offset_of!(basic_ofstream, base)) as *mut basic_ofstream);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(basic_ofstream, base)) as *mut rt::c_void);
}
unsafe extern "C" fn turbo_cfg_file_vtt_destroy_3(p0: *mut basic_ostream) { basic_ostream::destroy(p0) }
unsafe extern "C" fn turbo_cfg_file_vtt_delete_3(p0: *mut basic_ostream) {
    basic_ostream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn turbo_cfg_file_vtt_destroy_4(p0: *mut basic_ios) {
    basic_ostream::destroy((p0 as *mut u8).sub(176) as *mut basic_ostream)
}
unsafe extern "C" fn turbo_cfg_file_vtt_delete_4(p0: *mut basic_ios) {
    basic_ostream::destroy((p0 as *mut u8).sub(176) as *mut basic_ostream);
    rt::operator_delete((p0 as *mut u8).sub(176) as *mut rt::c_void);
}
static TURBO_CFG_FILE_VTT_TABLES: rt::Const<(
    rt::VTableOf<BasicOfstreamVtable, 1>,
    rt::VTableOf<BasicIosVtable, 1>,
    rt::VTableOf<BasicOstreamVtable, 1>,
    rt::VTableOf<BasicIosVtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [176],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BasicOfstreamVtable { destroy: turbo_cfg_file_vtt_destroy, delete: turbo_cfg_file_vtt_delete },
    },
    rt::VTableOf {
        offsets: [-176],
        offset_to_top: -176,
        type_info: std::ptr::null(),
        slots: BasicIosVtable { destroy: turbo_cfg_file_vtt_destroy_2, delete: turbo_cfg_file_vtt_delete_2 },
    },
    rt::VTableOf {
        offsets: [176],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BasicOstreamVtable { destroy: turbo_cfg_file_vtt_destroy_3, delete: turbo_cfg_file_vtt_delete_3 },
    },
    rt::VTableOf {
        offsets: [-176],
        offset_to_top: -176,
        type_info: std::ptr::null(),
        slots: BasicIosVtable { destroy: turbo_cfg_file_vtt_destroy_4, delete: turbo_cfg_file_vtt_delete_4 },
    },
));
pub static TURBO_CFG_FILE_VTT: rt::Const<[*const rt::Table; 6]> = rt::Const::new([
    &raw const TURBO_CFG_FILE_VTABLE.0.0.slots as *const rt::Table,
    &raw const TURBO_CFG_FILE_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const TURBO_CFG_FILE_VTT_TABLES.0.2.slots as *const rt::Table,
    &raw const TURBO_CFG_FILE_VTT_TABLES.0.3.slots as *const rt::Table,
    &raw const TURBO_CFG_FILE_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const TURBO_CFG_FILE_VTABLE.0.1.slots as *const rt::Table,
]);

unsafe extern "C" fn turbo_cfg_file_vtable_destroy(p0: *mut TurboCfgFile) { TurboCfgFile::destroy(p0) }
unsafe extern "C" fn turbo_cfg_file_vtable_delete(p0: *mut TurboCfgFile) {
    TurboCfgFile::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn turbo_cfg_file_vtable_destroy_2(p0: *mut basic_ios) {
    TurboCfgFile::destroy((p0 as *mut u8).sub(offset_of!(TurboCfgFile, base)) as *mut TurboCfgFile)
}
unsafe extern "C" fn turbo_cfg_file_vtable_delete_2(p0: *mut basic_ios) {
    TurboCfgFile::destroy((p0 as *mut u8).sub(offset_of!(TurboCfgFile, base)) as *mut TurboCfgFile);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(TurboCfgFile, base)) as *mut rt::c_void);
}
pub static TURBO_CFG_FILE_VTABLE: rt::Const<(rt::VTableOf<TurboCfgFileVtable, 1>, rt::VTableOf<BasicIosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(TurboCfgFile, base) as isize],
            offset_to_top: 0,
            type_info: std::ptr::null(),
            slots: TurboCfgFileVtable { destroy: turbo_cfg_file_vtable_destroy, delete: turbo_cfg_file_vtable_delete },
        },
        rt::VTableOf {
            offsets: [-(offset_of!(TurboCfgFile, base) as isize)],
            offset_to_top: -(offset_of!(TurboCfgFile, base) as isize),
            type_info: std::ptr::null(),
            slots: BasicIosVtable { destroy: turbo_cfg_file_vtable_destroy_2, delete: turbo_cfg_file_vtable_delete_2 },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionAsJSON {
    pub sp: *const SourcePosition,
}

impl SourcePositionAsJSON {
    #[inline]
    pub unsafe fn new(sp: *const SourcePosition) -> Self { Self { sp } }
}

#[inline(always)]
pub unsafe fn as_json(sp: *const SourcePosition) -> SourcePositionAsJSON { SourcePositionAsJSON::new(sp) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginAsJSON {
    pub no: *const NodeOrigin,
}

impl NodeOriginAsJSON {
    #[inline]
    pub unsafe fn new(no: *const NodeOrigin) -> Self { Self { no } }
}

#[inline(always)]
pub unsafe fn as_json_node_origin(no: *const NodeOrigin) -> NodeOriginAsJSON { NodeOriginAsJSON::new(no) }

/// Small helper that deduplicates SharedFunctionInfos.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceIdAssigner {
    pub printed: VectorSharedFunctionInfoHandleAllocator,
    pub source_ids: VectorI32Allocator,
}

impl SourceIdAssigner {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorI32Allocator::destroy(&raw mut (*this).source_ids);
        VectorSharedFunctionInfoHandleAllocator::destroy(&raw mut (*this).printed);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, size: usize) {
        (*this).printed = VectorSharedFunctionInfoHandleAllocator::new();
        (*this).source_ids = VectorI32Allocator::new();
        VectorSharedFunctionInfoHandleAllocator::reserve(&raw mut (*this).printed, size);
        VectorI32Allocator::reserve(&raw mut (*this).source_ids, size);
    }

    #[inline]
    pub unsafe fn get_id_at(this: *const Self, pos: usize) -> i32 {
        *VectorI32Allocator::index_const(&raw const (*this).source_ids, pos)
    }
}

impl rt::Destroy for SourceIdAssigner {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceIdAssigner) { SourceIdAssigner::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONGraphWriter {
    pub vptr: *const rt::Table,
    pub os: *mut basic_ostream,
    pub zone: *mut Zone,
    pub graph: *const TFGraph,
    pub positions: *const SourcePositionTable,
    pub origins: *const NodeOriginTable,
    pub first_node: bool,
    pub first_edge: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONGraphWriterVtable {
    pub get_type: unsafe fn(*mut JSONGraphWriter, *mut Node) -> optional<Type>,
}

pub static JSON_GRAPH_WRITER_VTABLE: rt::Const<(rt::VTable<JSONGraphWriterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: JSONGraphWriterVtable { get_type: JSONGraphWriter::get_type },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAsJSON {
    pub graph: *const TFGraph,
    pub positions: *const SourcePositionTable,
    pub origins: *const NodeOriginTable,
}

impl GraphAsJSON {
    #[inline]
    pub unsafe fn new(g: *const TFGraph, p: *mut SourcePositionTable, o: *mut NodeOriginTable) -> Self {
        Self { graph: g, positions: p, origins: o }
    }
}

#[inline(always)]
pub unsafe fn as_json_tf_graph(g: *const TFGraph, p: *mut SourcePositionTable, o: *mut NodeOriginTable) -> GraphAsJSON {
    GraphAsJSON::new(g, p, o)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsRPO {
    pub graph: *const TFGraph,
}

impl AsRPO {
    #[inline]
    pub unsafe fn new(g: *const TFGraph) -> Self { Self { graph: g } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsC1VCompilation {
    pub info: *const OptimizedCompilationInfo,
}

impl AsC1VCompilation {
    #[inline]
    pub unsafe fn new(info: *const OptimizedCompilationInfo) -> Self { Self { info } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsScheduledGraph {
    pub schedule: *const Schedule,
}

impl AsScheduledGraph {
    #[inline]
    pub unsafe fn new(schedule: *const Schedule) -> Self { Self { schedule } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsC1V {
    pub schedule: *const Schedule,
    pub instructions: *const InstructionSequence,
    pub positions: *const SourcePositionTable,
    pub phase: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsC1VRegisterAllocationData {
    pub phase: *const i8,
    pub data: *const RegisterAllocationData,
}

impl AsC1VRegisterAllocationData {
    #[inline]
    pub unsafe fn new(phase: *const i8, data: *const RegisterAllocationData) -> Self { Self { phase, data } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeAsJSON {
    pub range: *const LiveRange,
    pub code: *const InstructionSequence,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TopLevelLiveRangeAsJSON {
    pub range: *const TopLevelLiveRange,
    pub code: *const InstructionSequence,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocationDataAsJSON {
    pub data: *const RegisterAllocationData,
    pub code: *const InstructionSequence,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionOperandAsJSON {
    pub op: *const InstructionOperand,
    pub code: *const InstructionSequence,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionAsJSON {
    pub index: i32,
    pub instr: *const Instruction,
    pub code: *const InstructionSequence,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionBlockAsJSON {
    pub block: *const InstructionBlock,
    pub code: *const InstructionSequence,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSequenceAsJSON {
    pub sequence: *const InstructionSequence,
}

pub unsafe fn get_cached_trace_turbo_filename(info: *mut OptimizedCompilationInfo) -> *const i8 {
    if OptimizedCompilationInfo::trace_turbo_filename(info).is_null() {
        OptimizedCompilationInfo::set_trace_turbo_filename(
            info,
            get_visualizer_log_file_name(
                info,
                (*V8_FLAGS.p()).trace_turbo_path.to_str(),
                std::ptr::null::<i8>(),
                c"json".as_ptr(),
            ),
        );
    }
    OptimizedCompilationInfo::trace_turbo_filename(info)
}

impl TurboJsonFile {
    pub unsafe fn construct(this: *mut Self, info: *mut OptimizedCompilationInfo, mode: u32) {
        basic_ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);
        Self::construct_base(this, TURBO_JSON_FILE_VTT.p() as *const *const rt::Table, info, mode);
    }

    pub unsafe fn construct_base(
        this: *mut Self,
        vtt: *const *const rt::Table,
        info: *mut OptimizedCompilationInfo,
        mode: u32,
    ) {
        basic_ofstream::construct_base_with_s(
            this as *mut basic_ofstream,
            vtt.add(1),
            get_cached_trace_turbo_filename(info),
            mode,
        );
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
    }

    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, TURBO_JSON_FILE_VTT.p() as *const *const rt::Table);
        basic_ios::destroy((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);
    }

    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
        basic_ostream::flush(this as *mut basic_ostream);
        basic_ofstream::destroy_base(this as *mut basic_ofstream, vtt.add(1));
    }
}

impl TurboCfgFile {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        basic_ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);
        Self::construct_base(this, TURBO_CFG_FILE_VTT.p() as *const *const rt::Table, isolate);
    }

    pub unsafe fn construct_base(this: *mut Self, vtt: *const *const rt::Table, isolate: *mut Isolate) {
        {
            rt::temp!(t, basic_string<i8>);
            basic_ofstream::construct_base_with_s(
                this as *mut basic_ofstream,
                vtt.add(1),
                <basic_string<i8>>::c_str({
                    Isolate::get_turbo_cfg_file_name(t.p(), isolate);
                    t.live()
                }),
                ios_base::APP,
            );
        }
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
    }

    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, TURBO_CFG_FILE_VTT.p() as *const *const rt::Table);
        basic_ios::destroy((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);
    }

    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
        basic_ostream::flush(this as *mut basic_ostream);
        basic_ofstream::destroy_base(this as *mut basic_ofstream, vtt.add(1));
    }
}

pub unsafe fn print_source_position_as_json(
    out: *mut basic_ostream,
    as_json: *const SourcePositionAsJSON,
) -> *mut basic_ostream {
    SourcePosition::print_json((*as_json).sp, out);
    out
}

pub unsafe fn print_node_origin_as_json(
    out: *mut basic_ostream,
    as_json: *const NodeOriginAsJSON,
) -> *mut basic_ostream {
    NodeOrigin::print_json((*as_json).no, out);
    out
}

pub unsafe fn json_print_bytecode_source(
    os: *mut basic_ostream,
    source_id: i32,
    mut function_name: UniquePtrI8Array,
    bytecode_array: DirectHandle<BytecodeArray>,
    feedback_vector: Tagged<FeedbackVector>,
) {
    let _function_name = rt::guard(&raw mut function_name);
    print_str(basic_ostream::shl_i32(print_str(os, c"\"".as_ptr()), source_id), c"\" : {".as_ptr());
    basic_ostream::shl_i32(print_str(os, c"\"sourceId\": ".as_ptr()), source_id);
    print_str(print_str(print_str(os, c", \"functionName\": \"".as_ptr()), function_name.get()), c"\"".as_ptr());
    print_str(os, c", \"bytecodeSource\": ".as_ptr());
    BytecodeArray::print_json(bytecode_array.arrow().arrow().arrow(), os);
    print_str(os, c", \"feedbackVector\": \"".as_ptr());
    if !feedback_vector.base.is_null() {
        rt::object!(stream = basic_stringstream::construct());
        print_with_os(
            feedback_vector.base.base,
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        rt::object!(newlines_re = basic_regex::construct_with_p(c"\n+".as_ptr(), ECMA_SCRIPT));
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            regex_replace(
                t_2.p(),
                {
                    basic_stringstream::str(t.p(), stream);
                    t.live()
                },
                newlines_re,
                c"\\n".as_ptr(),
                MATCH_DEFAULT,
            );
            print_string(os, t_2.live());
        }
    }
    print_str(os, c"\"}".as_ptr());
}

pub unsafe fn json_print_function_source(
    os: *mut basic_ostream,
    source_id: i32,
    mut function_name: UniquePtrI8Array,
    script: DirectHandle<Script>,
    isolate: *mut Isolate,
    shared: DirectHandle<SharedFunctionInfo>,
    with_key: bool,
) {
    let _function_name = rt::guard(&raw mut function_name);
    if with_key {
        print_str(basic_ostream::shl_i32(print_str(os, c"\"".as_ptr()), source_id), c"\" : ".as_ptr());
    }
    print_str(os, c"{ ".as_ptr());
    basic_ostream::shl_i32(print_str(os, c"\"sourceId\": ".as_ptr()), source_id);
    print_str(print_str(print_str(os, c", \"functionName\": \"".as_ptr()), function_name.get()), c"\" ".as_ptr());
    let mut start: i32 = 0;
    let mut end: i32 = 0;
    if !script.is_null() && !is_undefined(script.deref().base) && !shared.is_null() {
        let source_name = Script::name(script.arrow().arrow().arrow());
        print_str(os, c", \"sourceName\": \"".as_ptr());
        if is_string(source_name) {
            rt::object!(escaped_name = basic_ostringstream::construct());
            print_str(
                escaped_name as *mut basic_ostream,
                rt::scoped(String::to_c_string(
                    cast::<TaggedObject, Tagged<String>, String, Object>(source_name).arrow(),
                    std::ptr::null_mut::<usize>(),
                ))
                .0
                .get(),
            );
            {
                rt::temp!(t, JSONEscaped);
                JSONEscaped::construct_from_ostringstream(t.p(), escaped_name);
                print_json_escaped(os, t.live());
            }
        }
        print_str(os, c"\"".as_ptr());
        start = SharedFunctionInfo::start_position(shared.arrow().arrow().arrow());
        end = SharedFunctionInfo::end_position(shared.arrow().arrow().arrow());
        print_str(os, c", \"sourceText\": \"".as_ptr());
        if !is_undefined(Script::source(script.arrow().arrow().arrow()).base) {
            let no_gc = PerThreadAssertScopeEmpty::<false>::new();
            let len = SharedFunctionInfo::end_position(shared.arrow().arrow().arrow()).wrapping_sub(start);
            let mut source = SubStringRange::new(
                cast::<TaggedStringUnion, Tagged<String>, String, Union<String, Undefined>>(Script::source(
                    script.arrow().arrow().arrow(),
                )),
                &raw const no_gc,
                start,
                len,
            );
            {
                let mut begin = rt::room!(SubStringRangeIterator);
                SubStringRange::begin(&raw mut begin, &raw mut source);
                let mut end_2 = rt::room!(SubStringRangeIterator);
                SubStringRange::end(&raw mut end_2, &raw mut source);
                while SubStringRangeIterator::ne(&raw const begin, &raw const end_2) {
                    let c = SubStringRangeIterator::deref(&raw mut begin);
                    print_as_escaped_uc16_for_json(os, &AsEscapedUC16ForJSON::new(c));
                    SubStringRangeIterator::inc(&raw mut begin);
                }
            }
        } else if SharedFunctionInfo::has_wasm_exported_function_data(
            shared.arrow().arrow().arrow(),
            IsolateForSandbox::new::<Isolate>(isolate),
        ) {
            let function_data = SharedFunctionInfo::wasm_exported_function_data(shared.arrow().arrow().arrow());
            let native_module = WasmTrustedInstanceData::native_module(
                WasmExportedFunctionData::instance_data(function_data.arrow()).arrow(),
            );
            let module = NativeModule::module(native_module);
            rt::object!(str_ = basic_ostringstream::construct());
            disassemble_function(
                module,
                WasmExportedFunctionData::function_index(function_data.arrow()),
                NativeModule::wire_bytes(native_module),
                NativeModule::get_names_provider(native_module),
                str_ as *mut basic_ostream,
            );
            {
                rt::temp!(t, JSONEscaped);
                JSONEscaped::construct_from_ostringstream(t.p(), str_);
                print_json_escaped(os, t.live());
            }
        }
        print_str(os, c"\"".as_ptr());
    } else {
        print_str(os, c", \"sourceName\": \"\"".as_ptr());
        print_str(os, c", \"sourceText\": \"\"".as_ptr());
    }
    basic_ostream::shl_i32(print_str(os, c", \"startPosition\": ".as_ptr()), start);
    basic_ostream::shl_i32(print_str(os, c", \"endPosition\": ".as_ptr()), end);
    print_str(os, c"}".as_ptr());
}

impl SourceIdAssigner {
    pub unsafe fn get_id_for(this: *mut Self, shared: Handle<SharedFunctionInfo>) -> i32 {
        let mut i: u32 = 0;
        while (i as usize) < VectorSharedFunctionInfoHandleAllocator::size(&raw const (*this).printed) {
            if (*VectorSharedFunctionInfoHandleAllocator::at(&raw mut (*this).printed, i as usize))
                .base
                .is_identical_to_handle_base(shared.base)
            {
                VectorI32Allocator::push_back_move_move(&raw mut (*this).source_ids, i as i32);
                return i as i32;
            }
            i = i.wrapping_add(1);
        }
        let source_id = VectorSharedFunctionInfoHandleAllocator::size(&raw const (*this).printed) as i32;
        VectorSharedFunctionInfoHandleAllocator::push_back(&raw mut (*this).printed, shared);
        VectorI32Allocator::push_back(&raw mut (*this).source_ids, source_id);
        source_id
    }
}

pub unsafe fn json_print_inlined_function_info(
    os: *mut basic_ostream,
    source_id: i32,
    inlining_id: i32,
    h: *const InlinedFunctionHolder,
) {
    print_str(basic_ostream::shl_i32(print_str(os, c"\"".as_ptr()), inlining_id), c"\" : ".as_ptr());
    basic_ostream::shl_i32(print_str(os, c"{ \"inliningId\" : ".as_ptr()), inlining_id);
    basic_ostream::shl_i32(print_str(os, c", \"sourceId\" : ".as_ptr()), source_id);
    let position = (*h).position.position;
    if position.is_known() {
        print_source_position_as_json(
            print_str(os, c", \"inliningPosition\" : ".as_ptr()),
            &as_json(&raw const position),
        );
    }
    print_str(os, c"}".as_ptr());
}

pub unsafe fn json_print_all_bytecode_sources(
    os: *mut basic_ostream,
    info: *mut OptimizedCompilationInfo,
    isolate: *mut Isolate,
) {
    print_str(os, c"\"bytecodeSources\" : {".as_ptr());
    json_print_bytecode_source(
        os,
        -1,
        SharedFunctionInfo::debug_name_c_str(OptimizedCompilationInfo::shared_info(info).arrow().arrow()),
        DirectHandle::<BytecodeArray>::from_handle(OptimizedCompilationInfo::bytecode_array(info)),
        JSFunction::feedback_vector(OptimizedCompilationInfo::closure(info).arrow().arrow()),
    );
    let inlined = OptimizedCompilationInfo::inlined_functions(info) as *const VectorInlinedFunctionHolder;
    rt::object!(
        id_assigner = SourceIdAssigner::construct(VectorInlinedFunctionHolder::size(
            OptimizedCompilationInfo::inlined_functions(info)
        ))
    );
    let mut id: u32 = 0;
    while (id as usize) < VectorInlinedFunctionHolder::size(inlined) {
        'next: {
            let shared_info = (*VectorInlinedFunctionHolder::index_const(inlined, id as usize)).shared_info;
            if SharedFunctionInfo::has_wasm_function_data(
                shared_info.arrow().arrow(),
                IsolateForSandbox::new::<Isolate>(isolate),
            ) {
                break 'next;
            }
            print_str(os, c", ".as_ptr());
            let source_id = SourceIdAssigner::get_id_for(id_assigner, shared_info);
            // TODO(nicohartmann): We could print some feedback for the inlined
            // functions, too.
            json_print_bytecode_source(
                os,
                source_id,
                SharedFunctionInfo::debug_name_c_str(shared_info.arrow().arrow()),
                DirectHandle::<BytecodeArray>::from_handle(
                    (*VectorInlinedFunctionHolder::index_const(inlined, id as usize)).bytecode_array,
                ),
                <Tagged<FeedbackVector>>::new(),
            );
        }
        id = id.wrapping_add(1);
    }
    print_str(os, c"}".as_ptr());
}

pub unsafe fn json_print_all_source_with_positions(
    os: *mut basic_ostream,
    info: *mut OptimizedCompilationInfo,
    isolate: *mut Isolate,
) {
    print_str(os, c"\"sources\" : {".as_ptr());
    let script: DirectHandle<Script> = if OptimizedCompilationInfo::shared_info(info).base.is_null()
        || SharedFunctionInfo::script(OptimizedCompilationInfo::shared_info(info).arrow().arrow())
            .base
            .eq(TaggedObject::new().base)
    {
        DirectHandle::<Script>::new()
    } else {
        direct_handle_tagged::<Tagged<Script>, Script>(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                OptimizedCompilationInfo::shared_info(info).arrow().arrow(),
            )),
            isolate,
        )
    };
    json_print_function_source(
        os,
        -1,
        if OptimizedCompilationInfo::shared_info(info).base.is_null() {
            let p = rt::operator_new(size_of::<[i8; 1]>()) as *mut i8;
            *p = 0;
            UniquePtrI8Array::with_ptr(p)
        } else {
            SharedFunctionInfo::debug_name_c_str(OptimizedCompilationInfo::shared_info(info).arrow().arrow())
        },
        script,
        isolate,
        DirectHandle::<SharedFunctionInfo>::from_handle(OptimizedCompilationInfo::shared_info(info)),
        true,
    );
    let inlined = OptimizedCompilationInfo::inlined_functions(info) as *const VectorInlinedFunctionHolder;
    rt::object!(
        id_assigner = SourceIdAssigner::construct(VectorInlinedFunctionHolder::size(
            OptimizedCompilationInfo::inlined_functions(info)
        ))
    );
    let mut id: u32 = 0;
    while (id as usize) < VectorInlinedFunctionHolder::size(inlined) {
        print_str(os, c", ".as_ptr());
        let shared = (*VectorInlinedFunctionHolder::index_const(inlined, id as usize)).shared_info;
        let source_id = SourceIdAssigner::get_id_for(id_assigner, shared);
        json_print_function_source(
            os,
            source_id,
            SharedFunctionInfo::debug_name_c_str(shared.arrow().arrow()),
            direct_handle_tagged::<Tagged<Script>, Script>(
                cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                    shared.arrow().arrow(),
                )),
                isolate,
            ),
            isolate,
            DirectHandle::<SharedFunctionInfo>::from_handle(shared),
            true,
        );
        id = id.wrapping_add(1);
    }
    print_str(os, c"}, ".as_ptr());
    print_str(os, c"\"inlinings\" : {".as_ptr());
    let mut need_comma = false;
    let mut id: u32 = 0;
    while (id as usize) < VectorInlinedFunctionHolder::size(inlined) {
        if need_comma {
            print_str(os, c", ".as_ptr());
        }
        let source_id = SourceIdAssigner::get_id_at(id_assigner, id as usize);
        json_print_inlined_function_info(
            os,
            source_id,
            id as i32,
            VectorInlinedFunctionHolder::index_const(inlined, id as usize),
        );
        need_comma = true;
        id = id.wrapping_add(1);
    }
    print_str(os, c"}".as_ptr());
}

pub unsafe fn json_print_all_source_with_positions_wasm(
    os: *mut basic_ostream,
    module: *const WasmModule,
    wire_bytes: *const WireBytesStorage,
    positions: Vector<WasmInliningPosition>,
) {
    // Filter out duplicate sources. (A single wasm function might be inlined more
    // than once.)
    // function id
    rt::scoped!(VectorI32Allocator, sources = VectorI32Allocator::new());
    // function id
    // source index
    rt::scoped!(UnorderedMapUsizeI32, source_map = UnorderedMapUsizeI32::new());
    for mut pos in rt::values(positions.begin(), positions.end()) {
        let inserted = UnorderedMapUsizeI32::emplace_i32(
            &raw mut source_map,
            &raw mut pos.inlinee_func_index,
            &mut VectorI32Allocator::size(&raw const sources),
        )
        .second;
        if inserted {
            // The function wasn't inlined yet. Add a new entry to the sources.
            // The hashmap stores the index to the entry in the source map.
            VectorI32Allocator::push_back(&raw mut sources, pos.inlinee_func_index);
        }
        // Don't do anything if it was already inserted.
    }
    // Print inlining sources.
    print_str(os, c"\"sources\": {".as_ptr());
    let mut i: usize = 0;
    while i < VectorI32Allocator::size(&raw const sources) {
        {
            if i != 0 {
                print_str(os, c", ".as_ptr());
            }
            let function_id = *VectorI32Allocator::index(&raw mut sources, i);
            let fct = VectorWasmFunction::index_const(&raw const (*module).functions, function_id as usize);
            print_str(
                basic_ostream::shl_u32(
                    print_str(
                        basic_ostream::shl_usize(
                            print_str(
                                basic_ostream::shl_usize(print_i8(os, b'"' as i8), i),
                                c"\": {\"sourceId\": ".as_ptr(),
                            ),
                            i,
                        ),
                        c", \"functionName\": \"".as_ptr(),
                    ),
                    (*fct).func_index,
                ),
                c"\", \"sourceName\": \"\", \"sourceText\": \"".as_ptr(),
            );
            let mut module_bytes = ConstVector::<u8>::with_data(std::ptr::null::<u8>(), 0);
            let mut maybe_wire_bytes: optional<ModuleWireBytes> =
                ((**(wire_bytes as *const *const WireBytesStorageVtable)).get_module_bytes)(wire_bytes);
            if optional::<ModuleWireBytes>::to_bool_2(&raw const maybe_wire_bytes) {
                module_bytes = (*optional::<ModuleWireBytes>::arrow_mut(&raw mut maybe_wire_bytes)).module_bytes();
            }
            rt::object!(wasm_str = basic_ostringstream::construct());
            disassemble_function_u8(
                module,
                function_id,
                ((**(wire_bytes as *const *const WireBytesStorageVtable)).get_code)(
                    wire_bytes,
                    rt::same_bytes((*fct).code),
                ),
                module_bytes,
                (*fct).code.offset(),
                wasm_str as *mut basic_ostream,
                std::ptr::null_mut::<VectorU32Allocator>(),
            );
            {
                rt::temp!(t, JSONEscaped);
                JSONEscaped::construct_from_ostringstream(t.p(), wasm_str);
                print_str(print_json_escaped(os, t.live()), c"\"}".as_ptr());
            }
        }
        i += 1;
    }
    print_str(os, c"},\n".as_ptr());
    // Print inlining mappings.
    // This maps the inlining position to the deduplicated source in the sources
    // object generated above.
    print_str(os, c"\"inlinings\": {".as_ptr());
    let mut i: usize = 0;
    while i < positions.size() {
        if i != 0 {
            print_str(os, c", ".as_ptr());
        }
        let source_id =
            (*UnorderedMapUsizeI32::find_i32(&raw mut source_map, &raw const (*positions.index(i)).inlinee_func_index)
                .arrow())
            .second;
        let inlining_pos = (*positions.index(i)).caller_pos;
        print_str(
            print_source_position_as_json(
                print_str(
                    basic_ostream::shl_usize(
                        print_str(
                            basic_ostream::shl_usize(
                                print_str(
                                    basic_ostream::shl_usize(print_i8(os, b'"' as i8), i),
                                    c"\": {\"inliningId\": ".as_ptr(),
                                ),
                                i,
                            ),
                            c", \"sourceId\": ".as_ptr(),
                        ),
                        source_id,
                    ),
                    c", \"inliningPosition\": ".as_ptr(),
                ),
                &as_json(&raw const inlining_pos),
            ),
            c"}".as_ptr(),
        );
        i += 1;
    }
}

pub unsafe fn get_visualizer_log_file_name(
    info: *mut OptimizedCompilationInfo,
    optional_base_dir: *const i8,
    phase: *const i8,
    suffix: *const i8,
) -> UniquePtrI8Array {
    let mut filename = array::<i8, 256> { __elems: [0; 256] };
    rt::scoped!(UniquePtrI8Array, debug_name = OptimizedCompilationInfo::get_debug_name(info));
    let file_prefix = (*V8_FLAGS.p()).trace_turbo_file_prefix.value();
    let mut optimization_id: i32 =
        if OptimizedCompilationInfo::is_optimizing(info) { OptimizedCompilationInfo::optimization_id(info) } else { 0 };
    if rt::strlen(debug_name.get()) > 0 {
        if strcmp(debug_name.get(), c"WasmJSFastApiCall".as_ptr()) == 0 {
            // Don't clobber one wrapper's output with another's.
            *FAST_CALL_WRAPPERS_COUNT.p() = (*FAST_CALL_WRAPPERS_COUNT.p()).wrapping_add(1);
            optimization_id = *FAST_CALL_WRAPPERS_COUNT.p();
        }
        sn_print_f(
            <span<i8>>::from_array::<array<i8, 256>, 256>(&raw mut filename),
            c"%s-%s-%i".as_ptr(),
            rt::va!(file_prefix, debug_name.get(), optimization_id),
        );
    } else if OptimizedCompilationInfo::has_shared_info(info) {
        sn_print_f(
            <span<i8>>::from_array::<array<i8, 256>, 256>(&raw mut filename),
            c"%s-%p-%i".as_ptr(),
            rt::va!(
                file_prefix,
                HeapObject::address(OptimizedCompilationInfo::shared_info(info).arrow().arrow() as *const HeapObject)
                    as *mut rt::c_void,
                optimization_id
            ),
        );
    } else {
        sn_print_f(
            <span<i8>>::from_array::<array<i8, 256>, 256>(&raw mut filename),
            c"%s-none-%i".as_ptr(),
            rt::va!(file_prefix, optimization_id),
        );
    }
    let mut source_file = array::<i8, 256> { __elems: [0; 256] };
    let mut source_available = false;
    if (*V8_FLAGS.p()).trace_file_names.to_bool()
        && OptimizedCompilationInfo::has_shared_info(info)
        && is_script_heap_object(SharedFunctionInfo::script(
            OptimizedCompilationInfo::shared_info(info).arrow().arrow(),
        ))
    {
        let source_name = Script::name(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                OptimizedCompilationInfo::shared_info(info).arrow().arrow(),
            ))
            .arrow(),
        );
        if is_string(source_name) {
            let str_ = cast::<TaggedObject, Tagged<String>, String, Object>(source_name);
            if String::length(str_.arrow()) > 0 {
                sn_print_f(
                    <span<i8>>::from_array::<array<i8, 256>, 256>(&raw mut source_file),
                    c"%s".as_ptr(),
                    rt::va!(rt::scoped(String::to_c_string(str_.arrow(), std::ptr::null_mut::<usize>())).0.get()),
                );
                replace(
                    array::<i8, 256>::begin(&raw mut source_file),
                    array::<i8, 256>::begin(&raw mut source_file)
                        .add(array::<i8, 256>::size_2(&raw const source_file) as isize),
                    &(b'/' as i8),
                    &(b'_' as i8),
                );
                source_available = true;
            }
        }
    }
    replace(
        array::<i8, 256>::begin(&raw mut filename),
        array::<i8, 256>::begin(&raw mut filename).add(array::<i8, 256>::size_2(&raw const filename) as isize),
        &(b'/' as i8),
        &(b'_' as i8),
    );
    replace(
        array::<i8, 256>::begin(&raw mut filename),
        array::<i8, 256>::begin(&raw mut filename).add(array::<i8, 256>::size_2(&raw const filename) as isize),
        &(b' ' as i8),
        &(b'_' as i8),
    );
    replace(
        array::<i8, 256>::begin(&raw mut filename),
        array::<i8, 256>::begin(&raw mut filename).add(array::<i8, 256>::size_2(&raw const filename) as isize),
        &(b':' as i8),
        &(b'-' as i8),
    );
    rt::local!(base_dir, array<i8, 256>);
    if !optional_base_dir.is_null() {
        sn_print_f(
            <span<i8>>::from_array::<array<i8, 256>, 256>(base_dir),
            c"%s%c".as_ptr(),
            rt::va!(optional_base_dir, OS::directory_separator() as i32),
        );
    } else {
        *array::<i8, 256>::index(base_dir, 0) = 0;
    }
    rt::local!(full_filename, array<i8, 256>);
    if phase.is_null() && !source_available {
        sn_print_f(
            <span<i8>>::from_array::<array<i8, 256>, 256>(full_filename),
            c"%s%s.%s".as_ptr(),
            rt::va!(array::<i8, 256>::data(base_dir), array::<i8, 256>::data(&raw mut filename), suffix),
        );
    } else if !phase.is_null() && !source_available {
        sn_print_f(
            <span<i8>>::from_array::<array<i8, 256>, 256>(full_filename),
            c"%s%s-%s.%s".as_ptr(),
            rt::va!(array::<i8, 256>::data(base_dir), array::<i8, 256>::data(&raw mut filename), phase, suffix),
        );
    } else if phase.is_null() && source_available {
        sn_print_f(
            <span<i8>>::from_array::<array<i8, 256>, 256>(full_filename),
            c"%s%s_%s.%s".as_ptr(),
            rt::va!(
                array::<i8, 256>::data(base_dir),
                array::<i8, 256>::data(&raw mut filename),
                array::<i8, 256>::data(&raw mut source_file),
                suffix
            ),
        );
    } else {
        sn_print_f(
            <span<i8>>::from_array::<array<i8, 256>, 256>(full_filename),
            c"%s%s_%s-%s.%s".as_ptr(),
            rt::va!(
                array::<i8, 256>::data(base_dir),
                array::<i8, 256>::data(&raw mut filename),
                array::<i8, 256>::data(&raw mut source_file),
                phase,
                suffix
            ),
        );
    }
    let buffer = rt::operator_new(size_of::<[i8; 257]>()) as *mut i8;
    rt::memcpy_inline(
        buffer as *mut rt::c_void,
        array::<i8, 256>::data(full_filename) as *const rt::c_void,
        array::<i8, 256>::size_2(full_filename),
    );
    *buffer.add(array::<i8, 256>::size_2(full_filename)) = 0;
    UniquePtrI8Array::with_ptr(buffer)
}

/// Don't clobber one wrapper's output with another's.
pub static FAST_CALL_WRAPPERS_COUNT: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn safe_id(node: *mut Node) -> i32 { (if node.is_null() { u32::MAX } else { Node::id(node) }) as i32 }

pub unsafe fn safe_mnemonic(node: *mut Node) -> *const i8 {
    if node.is_null() { c"null".as_ptr() } else { Operator::mnemonic(Node::op(node)) }
}

impl JSONGraphWriter {
    pub unsafe fn construct(
        this: *mut Self,
        os: *mut basic_ostream,
        graph: *const TFGraph,
        positions: *const SourcePositionTable,
        origins: *const NodeOriginTable,
    ) {
        (*this).vptr = &raw const JSON_GRAPH_WRITER_VTABLE.0.0.slots as *const rt::Table;
        (*this).os = os;
        (*this).zone = std::ptr::null_mut::<Zone>();
        (*this).graph = graph;
        (*this).positions = positions;
        (*this).origins = origins;
        (*this).first_node = true;
        (*this).first_edge = true;
    }

    pub unsafe fn print_phase(this: *mut Self, phase_name: *const i8) {
        print_str(
            print_str(print_str((*this).os, c"{\"name\":\"".as_ptr()), phase_name),
            c"\",\"type\":\"graph\",\"data\":".as_ptr(),
        );
        Self::print(this);
        print_str((*this).os, c"},\n".as_ptr());
    }

    pub unsafe fn print(this: *mut Self) {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(tmp_zone = Zone::construct(allocator, c"Print".as_ptr()));
        (*this).zone = tmp_zone;
        rt::local!(all = AllNodes::construct((*this).zone, (*this).graph, false));
        rt::local!(live = AllNodes::construct((*this).zone, (*this).graph, true));
        print_str((*this).os, c"{\n\"nodes\":[".as_ptr());
        for node in rt::values(
            ZoneVector::<*mut Node>::begin(&raw mut (*all).reachable),
            ZoneVector::<*mut Node>::end(&raw mut (*all).reachable),
        ) {
            Self::print_node(this, node, AllNodes::is_live(live, node));
        }
        print_str((*this).os, c"\n".as_ptr());
        print_str((*this).os, c"],\n\"edges\":[".as_ptr());
        for node in rt::values(
            ZoneVector::<*mut Node>::begin(&raw mut (*all).reachable),
            ZoneVector::<*mut Node>::end(&raw mut (*all).reachable),
        ) {
            Self::print_edges(this, node);
        }
        print_str((*this).os, c"\n".as_ptr());
        print_str((*this).os, c"]}".as_ptr());
        (*this).zone = std::ptr::null_mut::<Zone>();
    }

    pub unsafe fn print_node(this: *mut Self, node: *mut Node, is_live: bool) {
        if (*this).first_node {
            (*this).first_node = false;
        } else {
            print_str((*this).os, c",\n".as_ptr());
        }
        rt::object!(label = basic_ostringstream::construct());
        rt::object!(title = basic_ostringstream::construct());
        rt::object!(properties = basic_ostringstream::construct());
        Operator::print_to(Node::op(node), label as *mut basic_ostream, PrintVerbosity::Silent);
        Operator::print_to(Node::op(node), title as *mut basic_ostream, PrintVerbosity::Verbose);
        Operator::print_props_to(Node::op(node), properties as *mut basic_ostream);
        {
            rt::temp!(t, JSONEscaped);
            rt::temp!(t_2, JSONEscaped);
            rt::temp!(t_3, JSONEscaped);
            print_str(
                print_json_escaped(
                    print_str(
                        print_str(
                            print_str(
                                print_str(
                                    print_json_escaped(
                                        print_str(
                                            print_str(
                                                print_json_escaped(
                                                    print_str(
                                                        basic_ostream::shl_i32(
                                                            print_str((*this).os, c"{\"id\":".as_ptr()),
                                                            safe_id(node),
                                                        ),
                                                        c",\"label\":\"".as_ptr(),
                                                    ),
                                                    {
                                                        JSONEscaped::construct_from_ostringstream(t.p(), label);
                                                        t.live()
                                                    },
                                                ),
                                                c"\"".as_ptr(),
                                            ),
                                            c",\"title\":\"".as_ptr(),
                                        ),
                                        {
                                            JSONEscaped::construct_from_ostringstream(t_2.p(), title);
                                            t_2.live()
                                        },
                                    ),
                                    c"\"".as_ptr(),
                                ),
                                c",\"live\": ".as_ptr(),
                            ),
                            if is_live { c"true".as_ptr() } else { c"false".as_ptr() },
                        ),
                        c",\"properties\":\"".as_ptr(),
                    ),
                    {
                        JSONEscaped::construct_from_ostringstream(t_3.p(), properties);
                        t_3.live()
                    },
                ),
                c"\"".as_ptr(),
            );
        }
        let opcode = Node::opcode(node);
        if IrOpcode::is_phi_opcode(opcode) {
            print_str(
                basic_ostream::shl_i32(
                    print_str((*this).os, c",\"rankInputs\":[0,".as_ptr()),
                    NodeProperties::first_control_index(node),
                ),
                c"]".as_ptr(),
            );
            print_str(
                basic_ostream::shl_i32(
                    print_str((*this).os, c",\"rankWithInput\":[".as_ptr()),
                    NodeProperties::first_control_index(node),
                ),
                c"]".as_ptr(),
            );
        } else if matches!(opcode, IrOpcodeValue::IfTrue | IrOpcodeValue::IfFalse | IrOpcodeValue::Loop) {
            print_str(
                basic_ostream::shl_i32(
                    print_str((*this).os, c",\"rankInputs\":[".as_ptr()),
                    NodeProperties::first_control_index(node),
                ),
                c"]".as_ptr(),
            );
        }
        if matches!(opcode, IrOpcodeValue::Branch) {
            print_str((*this).os, c",\"rankInputs\":[0]".as_ptr());
        }
        if !(*this).positions.is_null() {
            let position = SourcePositionTable::get_source_position((*this).positions, node);
            if position.is_known() {
                print_source_position_as_json(
                    print_str((*this).os, c", \"sourcePosition\" : ".as_ptr()),
                    &as_json(&raw const position),
                );
            }
        }
        if !(*this).origins.is_null() {
            let mut origin = NodeOriginTable::get_node_origin((*this).origins, node);
            if NodeOrigin::is_known(&raw mut origin) {
                print_node_origin_as_json(
                    print_str((*this).os, c", \"origin\" : ".as_ptr()),
                    &as_json_node_origin(&raw const origin),
                );
            }
        }
        print_str(
            print_str(print_str((*this).os, c",\"opcode\":\"".as_ptr()), IrOpcode::mnemonic(Node::opcode(node))),
            c"\"".as_ptr(),
        );
        print_str(
            print_str((*this).os, c",\"control\":".as_ptr()),
            if NodeProperties::is_control(node) { c"true".as_ptr() } else { c"false".as_ptr() },
        );
        print_str(
            basic_ostream::shl_i32(
                print_str(
                    basic_ostream::shl_i32(
                        print_str(
                            basic_ostream::shl_i32(
                                print_str(
                                    basic_ostream::shl_i32(
                                        print_str(
                                            basic_ostream::shl_i32(
                                                print_str(
                                                    basic_ostream::shl_i32(
                                                        print_str((*this).os, c",\"opinfo\":\"".as_ptr()),
                                                        Operator::value_input_count(Node::op(node)),
                                                    ),
                                                    c" v ".as_ptr(),
                                                ),
                                                Operator::effect_input_count(Node::op(node)),
                                            ),
                                            c" eff ".as_ptr(),
                                        ),
                                        Operator::control_input_count(Node::op(node)),
                                    ),
                                    c" ctrl in, ".as_ptr(),
                                ),
                                Operator::value_output_count(Node::op(node)),
                            ),
                            c" v ".as_ptr(),
                        ),
                        Operator::effect_output_count(Node::op(node)),
                    ),
                    c" eff ".as_ptr(),
                ),
                Operator::control_output_count(Node::op(node)),
            ),
            c" ctrl out\"".as_ptr(),
        );
        let mut type_opt: optional<Type> = ((**(this as *const *const JSONGraphWriterVtable)).get_type)(this, node);
        if type_opt.to_bool() {
            rt::object!(type_out = basic_ostringstream::construct());
            Type::print_to(optional::<Type>::arrow_mut_2(&raw mut type_opt), type_out as *mut basic_ostream);
            {
                rt::temp!(t, JSONEscaped);
                print_str(
                    print_json_escaped(print_str((*this).os, c",\"type\":\"".as_ptr()), {
                        JSONEscaped::construct_from_ostringstream(t.p(), type_out);
                        t.live()
                    }),
                    c"\"".as_ptr(),
                );
            }
        }
        print_str((*this).os, c"}".as_ptr());
    }

    pub unsafe fn print_edges(this: *mut Self, node: *mut Node) {
        let mut i: i32 = 0;
        while i < Node::input_count(node) {
            'next: {
                let input = Node::input_at(node, i);
                if input.is_null() {
                    break 'next;
                }
                Self::print_edge(this, node, i, input);
            }
            i += 1;
        }
    }

    pub unsafe fn print_edge(this: *mut Self, from: *mut Node, index: i32, to: *mut Node) {
        if (*this).first_edge {
            (*this).first_edge = false;
        } else {
            print_str((*this).os, c",\n".as_ptr());
        }
        let edge_type: *const i8 = if index < NodeProperties::first_value_index(from) {
            c"unknown".as_ptr()
        } else if index < NodeProperties::first_context_index(from) {
            c"value".as_ptr()
        } else if index < NodeProperties::first_frame_state_index(from) {
            c"context".as_ptr()
        } else if index < NodeProperties::first_effect_index(from) {
            c"frame-state".as_ptr()
        } else if index < NodeProperties::first_control_index(from) {
            c"effect".as_ptr()
        } else {
            c"control".as_ptr()
        };
        print_str(
            print_str(
                print_str(
                    basic_ostream::shl_i32(
                        print_str(
                            basic_ostream::shl_i32(
                                print_str(
                                    basic_ostream::shl_i32(
                                        print_str((*this).os, c"{\"source\":".as_ptr()),
                                        safe_id(to),
                                    ),
                                    c",\"target\":".as_ptr(),
                                ),
                                safe_id(from),
                            ),
                            c",\"index\":".as_ptr(),
                        ),
                        index,
                    ),
                    c",\"type\":\"".as_ptr(),
                ),
                edge_type,
            ),
            c"\"}".as_ptr(),
        );
    }

    pub unsafe fn get_type(this: *mut Self, node: *mut Node) -> optional<Type> {
        if !NodeProperties::is_typed(node) {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_v(NodeProperties::get_type(node))
    }
}

pub unsafe fn print_graph_as_json(os: *mut basic_ostream, ad: *const GraphAsJSON) -> *mut basic_ostream {
    rt::local!(writer = JSONGraphWriter::construct(os, (*ad).graph, (*ad).positions, (*ad).origins));
    JSONGraphWriter::print(writer);
    os
}

impl PrintOpcode<*const GraphAsJSON> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, ad: *const GraphAsJSON) -> Self { print_graph_as_json(os, ad) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphC1Visualizer {
    pub os: *mut basic_ostream,
    pub indent: i32,
    pub zone: *mut Zone,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphC1VisualizerTag {
    pub visualizer: *mut GraphC1Visualizer,
    pub name: *const i8,
}

impl GraphC1VisualizerTag {
    #[inline]
    pub unsafe fn new(visualizer: *mut GraphC1Visualizer, name: *const i8) -> Self {
        let this = Self { visualizer, name };
        GraphC1Visualizer::print_indent(visualizer);
        print_str(print_str(print_str((*this.visualizer).os, c"begin_".as_ptr()), name), c"\n".as_ptr());
        (*visualizer).indent = (*visualizer).indent.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).visualizer).indent = (*(*this).visualizer).indent.wrapping_sub(1);
        GraphC1Visualizer::print_indent((*this).visualizer);
        print_str(print_str(print_str((*(*this).visualizer).os, c"end_".as_ptr()), (*this).name), c"\n".as_ptr());
    }
}

impl rt::Destroy for GraphC1VisualizerTag {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphC1VisualizerTag) { GraphC1VisualizerTag::destroy(this) }
}

impl GraphC1Visualizer {
    pub unsafe fn print_indent(this: *mut Self) {
        let mut i: i32 = 0;
        while i < (*this).indent {
            print_str((*this).os, c"  ".as_ptr());
            i += 1;
        }
    }

    pub unsafe fn construct(this: *mut Self, os: *mut basic_ostream, zone: *mut Zone) {
        (*this).os = os;
        (*this).indent = 0;
        (*this).zone = zone;
    }

    pub unsafe fn print_string_property(this: *mut Self, name: *const i8, value: *const i8) {
        Self::print_indent(this);
        print_str(print_str(print_str(print_str((*this).os, name), c" \"".as_ptr()), value), c"\"\n".as_ptr());
    }

    pub unsafe fn print_long_property(this: *mut Self, name: *const i8, value: isize) {
        Self::print_indent(this);
        print_str(
            basic_ostream::shl_i32(print_str(print_str((*this).os, name), c" ".as_ptr()), (value / 1000) as i32),
            c"\n".as_ptr(),
        );
    }

    pub unsafe fn print_block_property(this: *mut Self, name: *const i8, rpo_number: i32) {
        Self::print_indent(this);
        print_str(
            basic_ostream::shl_i32(print_str(print_str((*this).os, name), c" \"B".as_ptr()), rpo_number),
            c"\"\n".as_ptr(),
        );
    }

    pub unsafe fn print_int_property(this: *mut Self, name: *const i8, value: i32) {
        Self::print_indent(this);
        print_str(basic_ostream::shl_i32(print_str(print_str((*this).os, name), c" ".as_ptr()), value), c"\n".as_ptr());
    }

    pub unsafe fn print_compilation(this: *mut Self, info: *const OptimizedCompilationInfo) {
        let _tag = rt::scoped(GraphC1VisualizerTag::new(this, c"compilation".as_ptr()));
        rt::scoped!(UniquePtrI8Array, name = OptimizedCompilationInfo::get_debug_name(info));
        if OptimizedCompilationInfo::is_optimizing(info) {
            Self::print_string_property(this, c"name".as_ptr(), name.get());
            Self::print_indent(this);
            print_str(
                basic_ostream::shl_i32(
                    print_str(print_str(print_str((*this).os, c"method \"".as_ptr()), name.get()), c":".as_ptr()),
                    OptimizedCompilationInfo::optimization_id(info),
                ),
                c"\"\n".as_ptr(),
            );
        } else {
            Self::print_string_property(this, c"name".as_ptr(), name.get());
            Self::print_string_property(this, c"method".as_ptr(), c"stub".as_ptr());
        }
        Self::print_long_property(this, c"date".as_ptr(), {
            let object = V8::get_current_platform();
            Platform::current_clock_time_milliseconds(object)
        });
    }

    pub unsafe fn print_node_id(this: *mut Self, n: *mut Node) {
        basic_ostream::shl_i32(print_str((*this).os, c"n".as_ptr()), safe_id(n));
    }

    pub unsafe fn print_node(this: *mut Self, n: *mut Node) {
        Self::print_node_id(this, n);
        print_str(print_operator(print_str((*this).os, c" ".as_ptr()), Node::op(n)), c" ".as_ptr());
        Self::print_inputs(this, n);
    }

    pub unsafe fn print_inputs_const_iterator(
        this: *mut Self,
        i: *mut InputsConstIterator,
        mut count: i32,
        prefix: *const i8,
    ) {
        if count > 0 {
            print_str((*this).os, prefix);
        }
        while count > 0 {
            print_str((*this).os, c" ".as_ptr());
            Self::print_node_id(this, (*i).deref());
            InputsConstIterator::inc(i);
            count -= 1;
        }
    }

    pub unsafe fn print_inputs(this: *mut Self, node: *mut Node) {
        let mut i = Node::inputs(node).begin();
        Self::print_inputs_const_iterator(this, &raw mut i, Operator::value_input_count(Node::op(node)), c" ".as_ptr());
        Self::print_inputs_const_iterator(
            this,
            &raw mut i,
            OperatorProperties::get_context_input_count(Node::op(node)),
            c" Ctx:".as_ptr(),
        );
        Self::print_inputs_const_iterator(
            this,
            &raw mut i,
            OperatorProperties::get_frame_state_input_count(Node::op(node)),
            c" FS:".as_ptr(),
        );
        Self::print_inputs_const_iterator(
            this,
            &raw mut i,
            Operator::effect_input_count(Node::op(node)),
            c" Eff:".as_ptr(),
        );
        Self::print_inputs_const_iterator(
            this,
            &raw mut i,
            Operator::control_input_count(Node::op(node)),
            c" Ctrl:".as_ptr(),
        );
    }

    pub unsafe fn print_type(this: *mut Self, node: *mut Node) {
        if NodeProperties::is_typed(node) {
            let type_ = NodeProperties::get_type(node);
            print_type(print_str((*this).os, c" type:".as_ptr()), type_);
        }
    }

    pub unsafe fn print_schedule(
        this: *mut Self,
        phase: *const i8,
        schedule: *const Schedule,
        positions: *const SourcePositionTable,
        instructions: *const InstructionSequence,
    ) {
        let _tag = rt::scoped(GraphC1VisualizerTag::new(this, c"cfg".as_ptr()));
        Self::print_string_property(this, c"name".as_ptr(), phase);
        let rpo = Schedule::rpo_order_const(schedule);
        let mut i: usize = 0;
        while i < ZoneVector::<*mut BasicBlock>::size(rpo) {
            {
                let current = *ZoneVector::<*mut BasicBlock>::index_const(rpo, i);
                let _block_tag = rt::scoped(GraphC1VisualizerTag::new(this, c"block".as_ptr()));
                Self::print_block_property(this, c"name".as_ptr(), BasicBlock::rpo_number(current));
                Self::print_int_property(this, c"from_bci".as_ptr(), -1);
                Self::print_int_property(this, c"to_bci".as_ptr(), -1);
                Self::print_indent(this);
                print_str((*this).os, c"predecessors".as_ptr());
                let range = BasicBlock::predecessors(current);
                for predecessor in
                    rt::values(ZoneVector::<*mut BasicBlock>::begin(range), ZoneVector::<*mut BasicBlock>::end(range))
                {
                    print_str(
                        basic_ostream::shl_i32(
                            print_str((*this).os, c" \"B".as_ptr()),
                            BasicBlock::rpo_number(predecessor),
                        ),
                        c"\"".as_ptr(),
                    );
                }
                print_str((*this).os, c"\n".as_ptr());
                Self::print_indent(this);
                print_str((*this).os, c"successors".as_ptr());
                let range_2 = BasicBlock::successors(current);
                for successor in rt::values(
                    ZoneVector::<*mut BasicBlock>::begin(range_2),
                    ZoneVector::<*mut BasicBlock>::end(range_2),
                ) {
                    print_str(
                        basic_ostream::shl_i32(
                            print_str((*this).os, c" \"B".as_ptr()),
                            BasicBlock::rpo_number(successor),
                        ),
                        c"\"".as_ptr(),
                    );
                }
                print_str((*this).os, c"\n".as_ptr());
                Self::print_indent(this);
                print_str((*this).os, c"xhandlers\n".as_ptr());
                Self::print_indent(this);
                print_str((*this).os, c"flags\n".as_ptr());
                if !BasicBlock::dominator(current).is_null() {
                    Self::print_block_property(
                        this,
                        c"dominator".as_ptr(),
                        BasicBlock::rpo_number(BasicBlock::dominator(current)),
                    );
                }
                Self::print_int_property(this, c"loop_depth".as_ptr(), BasicBlock::loop_depth(current));
                let instruction_block = InstructionSequence::instruction_block_at_const(
                    instructions,
                    RpoNumber::from_int(BasicBlock::rpo_number(current)),
                );
                if InstructionBlock::code_start(instruction_block) >= 0 {
                    let first_index = InstructionBlock::first_instruction_index(instruction_block);
                    let last_index = InstructionBlock::last_instruction_index(instruction_block);
                    Self::print_int_property(
                        this,
                        c"first_lir_id".as_ptr(),
                        LifetimePosition::gap_from_instruction_index(first_index).value(),
                    );
                    Self::print_int_property(
                        this,
                        c"last_lir_id".as_ptr(),
                        LifetimePosition::instruction_from_instruction_index(last_index).value(),
                    );
                }
                {
                    let _states_tag = rt::scoped(GraphC1VisualizerTag::new(this, c"states".as_ptr()));
                    let _locals_tag = rt::scoped(GraphC1VisualizerTag::new(this, c"locals".as_ptr()));
                    let mut total: i32 = 0;
                    let mut it = BasicBlock::begin(current) as *const *mut Node;
                    while it != BasicBlock::end(current) as *const *mut Node {
                        if matches!(Node::opcode(*it), IrOpcodeValue::Phi) {
                            total = total.wrapping_add(1);
                        }
                        it = it.add(1);
                    }
                    Self::print_int_property(this, c"size".as_ptr(), total);
                    Self::print_string_property(this, c"method".as_ptr(), c"None".as_ptr());
                    let mut index: i32 = 0;
                    let mut it = BasicBlock::begin(current) as *const *mut Node;
                    while it != BasicBlock::end(current) as *const *mut Node {
                        'next: {
                            if !matches!(Node::opcode(*it), IrOpcodeValue::Phi) {
                                break 'next;
                            }
                            Self::print_indent(this);
                            print_str(basic_ostream::shl_i32((*this).os, index), c" ".as_ptr());
                            Self::print_node_id(this, *it);
                            print_str((*this).os, c" [".as_ptr());
                            Self::print_inputs(this, *it);
                            print_str((*this).os, c"]\n".as_ptr());
                            index = index.wrapping_add(1);
                        }
                        it = it.add(1);
                    }
                }
                {
                    let _hir_tag = rt::scoped(GraphC1VisualizerTag::new(this, c"HIR".as_ptr()));
                    let mut it = BasicBlock::begin(current) as *const *mut Node;
                    while it != BasicBlock::end(current) as *const *mut Node {
                        'next: {
                            let node = *it;
                            if matches!(Node::opcode(node), IrOpcodeValue::Phi) {
                                break 'next;
                            }
                            let uses = Node::use_count(node);
                            Self::print_indent(this);
                            print_str(
                                basic_ostream::shl_i32(print_str((*this).os, c"0 ".as_ptr()), uses),
                                c" ".as_ptr(),
                            );
                            Self::print_node(this, node);
                            if (*V8_FLAGS.p()).trace_turbo_types.to_bool() {
                                print_str((*this).os, c" ".as_ptr());
                                Self::print_type(this, node);
                            }
                            if !positions.is_null() {
                                let position = SourcePositionTable::get_source_position(positions, node);
                                if position.is_known() {
                                    print_str((*this).os, c" pos:".as_ptr());
                                    if position.is_inlined() {
                                        print_str(
                                            basic_ostream::shl_i32(
                                                print_str((*this).os, c"inlining(".as_ptr()),
                                                position.inlining_id(),
                                            ),
                                            c"),".as_ptr(),
                                        );
                                    }
                                    basic_ostream::shl_i32((*this).os, position.script_offset());
                                }
                            }
                            print_str((*this).os, c" <|@\n".as_ptr());
                        }
                        it = it.add(1);
                    }
                    let control = BasicBlock::control(current);
                    if !matches!(control, BasicBlockControl::None) {
                        Self::print_indent(this);
                        print_str((*this).os, c"0 0 ".as_ptr());
                        if !BasicBlock::control_input(current).is_null() {
                            Self::print_node(this, BasicBlock::control_input(current));
                        } else {
                            print_str(
                                basic_ostream::shl_i32((*this).os, -1 - BasicBlock::rpo_number(current)),
                                c" Goto".as_ptr(),
                            );
                        }
                        print_str((*this).os, c" ->".as_ptr());
                        let range_3 = BasicBlock::successors(current);
                        for successor in rt::values(
                            ZoneVector::<*mut BasicBlock>::begin(range_3),
                            ZoneVector::<*mut BasicBlock>::end(range_3),
                        ) {
                            basic_ostream::shl_i32(
                                print_str((*this).os, c" B".as_ptr()),
                                BasicBlock::rpo_number(successor),
                            );
                        }
                        if (*V8_FLAGS.p()).trace_turbo_types.to_bool() && !BasicBlock::control_input(current).is_null()
                        {
                            print_str((*this).os, c" ".as_ptr());
                            Self::print_type(this, BasicBlock::control_input(current));
                        }
                        print_str((*this).os, c" <|@\n".as_ptr());
                    }
                }
                if !instructions.is_null() {
                    let _lir_tag = rt::scoped(GraphC1VisualizerTag::new(this, c"LIR".as_ptr()));
                    let mut j = InstructionBlock::first_instruction_index(instruction_block);
                    while j <= InstructionBlock::last_instruction_index(instruction_block) {
                        Self::print_indent(this);
                        print_str(
                            print_instruction(
                                print_str(basic_ostream::shl_i32((*this).os, j), c" ".as_ptr()),
                                InstructionSequence::instruction_at(instructions, j),
                            ),
                            c" <|@\n".as_ptr(),
                        );
                        j = j.wrapping_add(1);
                    }
                }
            }
            i += 1;
        }
    }

    pub unsafe fn print_live_ranges(this: *mut Self, phase: *const i8, data: *const RegisterAllocationData) {
        let _tag = rt::scoped(GraphC1VisualizerTag::new(this, c"intervals".as_ptr()));
        Self::print_string_property(this, c"name".as_ptr(), phase);
        let range = RegisterAllocationData::fixed_double_live_ranges_const(data);
        for at_1 in rt::each(
            ZoneVector::<*mut TopLevelLiveRange>::begin_const(range),
            ZoneVector::<*mut TopLevelLiveRange>::end_const(range),
        ) {
            let range = *at_1 as *const TopLevelLiveRange;
            Self::print_live_range_chain(this, range, c"fixed".as_ptr());
        }
        let range_2 = RegisterAllocationData::fixed_live_ranges(data);
        for at_2 in rt::each(
            ZoneVector::<*mut TopLevelLiveRange>::begin_const(range_2),
            ZoneVector::<*mut TopLevelLiveRange>::end_const(range_2),
        ) {
            let range = *at_2 as *const TopLevelLiveRange;
            Self::print_live_range_chain(this, range, c"fixed".as_ptr());
        }
        let range_3 = RegisterAllocationData::live_ranges(data);
        for at_3 in rt::each(
            ZoneVector::<*mut TopLevelLiveRange>::begin_const(range_3),
            ZoneVector::<*mut TopLevelLiveRange>::end_const(range_3),
        ) {
            let range = *at_3 as *const TopLevelLiveRange;
            Self::print_live_range_chain(this, range, c"object".as_ptr());
        }
    }

    pub unsafe fn print_live_range_chain(this: *mut Self, range: *const TopLevelLiveRange, type_: *const i8) {
        if range.is_null() || LiveRange::is_empty(range as *const LiveRange) {
            return;
        }
        let vreg = TopLevelLiveRange::vreg(range);
        let mut child = range as *const LiveRange;
        while !child.is_null() {
            Self::print_live_range(this, child, type_, vreg);
            child = LiveRange::next(child);
        }
    }

    pub unsafe fn print_live_range(this: *mut Self, range: *const LiveRange, type_: *const i8, vreg: i32) {
        if !range.is_null() && !LiveRange::is_empty(range) {
            Self::print_indent(this);
            print_str(
                print_str(
                    basic_ostream::shl_i32(
                        print_str(basic_ostream::shl_i32((*this).os, vreg), c":".as_ptr()),
                        LiveRange::relative_id(range),
                    ),
                    c" ".as_ptr(),
                ),
                type_,
            );
            if LiveRange::has_register_assigned(range) {
                let op = AllocatedOperand::cast_instruction_operand(&LiveRange::get_assigned_operand(range));
                if InstructionOperand::is_register(&raw const op.base.base) {
                    print_str(
                        print_register::<Register>(
                            print_str((*this).os, c" \"".as_ptr()),
                            RegisterBase::<Register>::from_code(op.base.register_code() as i8),
                        ),
                        c"\"".as_ptr(),
                    );
                } else if InstructionOperand::is_double_register(&raw const op.base.base) {
                    print_str(
                        print_register::<XMMRegister>(
                            print_str((*this).os, c" \"".as_ptr()),
                            RegisterBase::<XMMRegister>::from_code(op.base.register_code() as i8),
                        ),
                        c"\"".as_ptr(),
                    );
                } else if InstructionOperand::is_float_register(&raw const op.base.base) {
                    print_str(
                        print_register::<XMMRegister>(
                            print_str((*this).os, c" \"".as_ptr()),
                            RegisterBase::<XMMRegister>::from_code(op.base.register_code() as i8),
                        ),
                        c"\"".as_ptr(),
                    );
                } else if InstructionOperand::is_simd256_register(&raw const op.base.base) {
                    print_str(
                        print_register::<YMMRegister>(
                            print_str((*this).os, c" \"".as_ptr()),
                            YMMRegister::from_code(op.base.register_code()),
                        ),
                        c"\"".as_ptr(),
                    );
                } else {
                    print_str(
                        print_register::<XMMRegister>(
                            print_str((*this).os, c" \"".as_ptr()),
                            RegisterBase::<XMMRegister>::from_code(op.base.register_code() as i8),
                        ),
                        c"\"".as_ptr(),
                    );
                }
            } else if LiveRange::spilled(range) {
                let top = LiveRange::top_level_const(range);
                let mut index: i32 = -1;
                if TopLevelLiveRange::has_spill_range(top) {
                    index = MAX_INT; // This hasn't been set yet.
                } else if (*TopLevelLiveRange::get_spill_operand(top)).is_constant() {
                    print_str(
                        basic_ostream::shl_i32(
                            print_str((*this).os, c" \"const(nostack):".as_ptr()),
                            (*ConstantOperand::cast(TopLevelLiveRange::get_spill_operand(top))).virtual_register(),
                        ),
                        c"\"".as_ptr(),
                    );
                } else {
                    index = (*AllocatedOperand::cast(TopLevelLiveRange::get_spill_operand(top))).base.index();
                    if is_floating_point(LiveRange::representation(top as *const LiveRange)) {
                        print_str(
                            basic_ostream::shl_i32(print_str((*this).os, c" \"fp_stack:".as_ptr()), index),
                            c"\"".as_ptr(),
                        );
                    } else {
                        print_str(
                            basic_ostream::shl_i32(print_str((*this).os, c" \"stack:".as_ptr()), index),
                            c"\"".as_ptr(),
                        );
                    }
                }
            }
            let parent = LiveRange::top_level_const(range);
            basic_ostream::shl_i32(
                print_str(
                    basic_ostream::shl_i32(print_str((*this).os, c" ".as_ptr()), TopLevelLiveRange::vreg(parent)),
                    c":".as_ptr(),
                ),
                LiveRange::relative_id(parent as *const LiveRange),
            );
            // TODO(herhut) Find something useful to print for the hint field
            if !TopLevelLiveRange::get_bundle(parent).is_null() {
                basic_ostream::shl_i32(
                    print_str((*this).os, c" B".as_ptr()),
                    LiveRangeBundle::id(TopLevelLiveRange::get_bundle(parent)),
                );
            } else {
                print_str((*this).os, c" unknown".as_ptr());
            }
            let range_2 = LiveRange::intervals(range);
            for interval in rt::each(
                DoubleEndedSplitVector::<UseInterval>::begin_const(range_2),
                DoubleEndedSplitVector::<UseInterval>::end_const(range_2),
            ) {
                print_str(
                    basic_ostream::shl_i32(
                        print_str(
                            basic_ostream::shl_i32(print_str((*this).os, c" [".as_ptr()), (*interval).start().value()),
                            c", ".as_ptr(),
                        ),
                        (*interval).end().value(),
                    ),
                    c"[".as_ptr(),
                );
            }
            let range_3 = LiveRange::positions(range);
            for at_2 in rt::each(range_3.begin(), range_3.end()) {
                let pos = *at_2 as *const UsePosition;
                if UsePosition::register_is_beneficial(pos) || FlagValues::TRACE_ALL_USES.to_bool() {
                    print_str(
                        basic_ostream::shl_i32(print_str((*this).os, c" ".as_ptr()), UsePosition::pos(pos).value()),
                        c" M".as_ptr(),
                    );
                }
            }
            print_str((*this).os, c" \"\"\n".as_ptr());
        }
    }
}

pub unsafe fn print_as_c1_v_compilation(os: *mut basic_ostream, ac: *const AsC1VCompilation) -> *mut basic_ostream {
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(tmp_zone = Zone::construct(allocator, c"operator<<".as_ptr()));
    {
        rt::local!(t = GraphC1Visualizer::construct(os, tmp_zone));
        GraphC1Visualizer::print_compilation(t, (*ac).info);
    }
    os
}

pub unsafe fn print_as_c1_v(os: *mut basic_ostream, ac: *const AsC1V) -> *mut basic_ostream {
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(tmp_zone = Zone::construct(allocator, c"operator<<".as_ptr()));
    {
        rt::local!(t = GraphC1Visualizer::construct(os, tmp_zone));
        GraphC1Visualizer::print_schedule(t, (*ac).phase, (*ac).schedule, (*ac).positions, (*ac).instructions);
    }
    os
}

pub unsafe fn print_as_c1_v_register_allocation_data(
    os: *mut basic_ostream,
    ac: *const AsC1VRegisterAllocationData,
) -> *mut basic_ostream {
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(tmp_zone = Zone::construct(allocator, c"operator<<".as_ptr()));
    {
        rt::local!(t = GraphC1Visualizer::construct(os, tmp_zone));
        GraphC1Visualizer::print_live_ranges(t, (*ac).phase, (*ac).data);
    }
    os
}

pub const UNVISITED: i32 = 0;

pub const ON_STACK: i32 = 1;

pub const VISITED: i32 = 2;

pub unsafe fn print_as_rpo(os: *mut basic_ostream, ar: *const AsRPO) -> *mut basic_ostream {
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(local_zone = Zone::construct(allocator, c"operator<<".as_ptr()));
    // Do a post-order depth-first search on the RPO graph. For every node,
    // print:
    //
    //   - the node id
    //   - the operator mnemonic
    //   - in square brackets its parameter (if present)
    //   - in parentheses the list of argument ids and their mnemonics
    //   - the node type (if it is typed)

    // Post-order guarantees that all inputs of a node will be printed before
    // the node itself, if there are no cycles. Any cycles are broken
    // arbitrarily.

    let mut state =
        ZoneVector::<u8>::with_size_and_def_2(TFGraph::node_count((*ar).graph), UNVISITED as u8, local_zone);
    rt::scoped!(ZoneStack<*mut Node>, stack = ZoneStack::<*mut Node>::new(local_zone));
    StackNode::push_move::<64>(&raw mut stack.base, &mut TFGraph::end((*ar).graph));
    *ZoneVector::<u8>::index(&raw mut state, Node::id(TFGraph::end((*ar).graph)) as usize) = ON_STACK as u8;
    while !StackNode::empty_2(&raw const stack.base) {
        let n = *StackNode::top_2::<64>(&raw mut stack.base);
        let mut pop = true;
        let range = Node::inputs(n);
        let mut begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            if *ZoneVector::<u8>::index(&raw mut state, Node::id(i) as usize) as i32 == UNVISITED {
                *ZoneVector::<u8>::index(&raw mut state, Node::id(i) as usize) = ON_STACK as u8;
                StackNode::push::<64>(&raw mut stack.base, &raw const i);
                pop = false;
                break;
            }
            InputsConstIterator::inc(&raw mut begin);
        }
        if pop {
            *ZoneVector::<u8>::index(&raw mut state, Node::id(n) as usize) = VISITED as u8;
            StackNode::pop::<64>(&raw mut stack.base);
            print_str(
                print_operator(
                    print_str(basic_ostream::shl_u32(print_str(os, c"#".as_ptr()), Node::id(n)), c":".as_ptr()),
                    Node::op(n),
                ),
                c"(".as_ptr(),
            );
            // Print the inputs.
            let mut j: i32 = 0;
            let range_2 = Node::inputs(n);
            let mut begin_2 = range_2.begin();
            let end_2 = range_2.end();
            while begin_2.ne(end_2) {
                let i = begin_2.deref();
                let is = j > 0;
                j = j.wrapping_add(1);
                if is {
                    print_str(os, c", ".as_ptr());
                }
                print_str(
                    print_str(basic_ostream::shl_i32(print_str(os, c"#".as_ptr()), safe_id(i)), c":".as_ptr()),
                    safe_mnemonic(i),
                );
                InputsConstIterator::inc(&raw mut begin_2);
            }
            print_str(os, c")".as_ptr());
            // Print the node type, if any.
            if NodeProperties::is_typed(n) {
                print_str(print_type(print_str(os, c"  [Type: ".as_ptr()), NodeProperties::get_type(n)), c"]".as_ptr());
            }
            basic_ostream::shl(os, Some(endl));
        }
    }
    os
}

impl PrintOpcode<*const AsRPO> for *mut basic_ostream {
    #[inline(always)]
    unsafe fn print_opcode(os: Self, ar: *const AsRPO) -> Self { print_as_rpo(os, ar) }
}

pub unsafe fn print_indent(os: *mut basic_ostream, indent: i32) {
    print_str(os, c"     ".as_ptr());
    for _ in 0..indent {
        print_str(os, c". ".as_ptr());
    }
}

pub unsafe fn print_scheduled_node(os: *mut basic_ostream, indent: i32, n: *mut Node) {
    print_indent(os, indent);
    print_str(
        print_operator(
            print_str(basic_ostream::shl_u32(print_str(os, c"#".as_ptr()), Node::id(n)), c":".as_ptr()),
            Node::op(n),
        ),
        c"(".as_ptr(),
    );
    // Print the inputs.
    let mut j: i32 = 0;
    let range = Node::inputs(n);
    let mut begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let i = begin.deref();
        let is = j > 0;
        j = j.wrapping_add(1);
        if is {
            print_str(os, c", ".as_ptr());
        }
        print_str(
            print_str(basic_ostream::shl_i32(print_str(os, c"#".as_ptr()), safe_id(i)), c":".as_ptr()),
            safe_mnemonic(i),
        );
        InputsConstIterator::inc(&raw mut begin);
    }
    print_str(os, c")".as_ptr());
    // Print the node type, if any.
    if NodeProperties::is_typed(n) {
        print_str(print_type(print_str(os, c"  [Type: ".as_ptr()), NodeProperties::get_type(n)), c"]".as_ptr());
    }
}

pub unsafe fn print_scheduled_graph(os: *mut basic_ostream, schedule: *const Schedule) {
    let rpo = Schedule::rpo_order_const(schedule);
    let mut i: usize = 0;
    while i < ZoneVector::<*mut BasicBlock>::size(rpo) {
        let current = *ZoneVector::<*mut BasicBlock>::index_const(rpo, i);
        let indent = BasicBlock::loop_depth(current);
        print_str(
            basic_ostream::shl_i32(print_str(os, c"  + Block B".as_ptr()), BasicBlock::rpo_number(current)),
            c" (pred:".as_ptr(),
        );
        let range = BasicBlock::predecessors(current);
        for predecessor in
            rt::values(ZoneVector::<*mut BasicBlock>::begin(range), ZoneVector::<*mut BasicBlock>::end(range))
        {
            basic_ostream::shl_i32(print_str(os, c" B".as_ptr()), BasicBlock::rpo_number(predecessor));
        }
        if BasicBlock::is_loop_header(current) {
            basic_ostream::shl_i32(
                print_str(os, c", loop until B".as_ptr()),
                BasicBlock::rpo_number(BasicBlock::loop_end(current)),
            );
        } else if !BasicBlock::loop_header(current).is_null() {
            basic_ostream::shl_i32(
                print_str(os, c", in loop B".as_ptr()),
                BasicBlock::rpo_number(BasicBlock::loop_header(current)),
            );
        }
        basic_ostream::shl(print_str(os, c")".as_ptr()), Some(endl));
        let mut it = BasicBlock::begin(current) as *const *mut Node;
        while it != BasicBlock::end(current) as *const *mut Node {
            let node = *it;
            print_scheduled_node(os, indent, node);
            basic_ostream::shl(os, Some(endl));
            it = it.add(1);
        }
        if BasicBlock::successor_count(current) > 0 {
            if !BasicBlock::control_input(current).is_null() {
                print_scheduled_node(os, indent, BasicBlock::control_input(current));
            } else {
                print_indent(os, indent);
                print_str(os, c"Goto".as_ptr());
            }
            print_str(os, c" ->".as_ptr());
            let mut is_first = true;
            let range_2 = BasicBlock::successors(current);
            for successor in
                rt::values(ZoneVector::<*mut BasicBlock>::begin(range_2), ZoneVector::<*mut BasicBlock>::end(range_2))
            {
                if is_first {
                    is_first = false;
                } else {
                    print_str(os, c",".as_ptr());
                }
                basic_ostream::shl_i32(print_str(os, c" B".as_ptr()), BasicBlock::rpo_number(successor));
            }
            basic_ostream::shl(os, Some(endl));
        }
        i += 1;
    }
}

pub unsafe fn print_live_range_as_json(
    os: *mut basic_ostream,
    live_range_json: *const LiveRangeAsJSON,
) -> *mut basic_ostream {
    let range = (*live_range_json).range;
    print_str(
        basic_ostream::shl_i32(print_str(os, c"{\"id\":".as_ptr()), LiveRange::relative_id(range)),
        c",\"type\":".as_ptr(),
    );
    if LiveRange::has_register_assigned(range) {
        let op = LiveRange::get_assigned_operand(range);
        print_instruction_operand_as_json(
            print_str(os, c"\"assigned\",\"op\":".as_ptr()),
            &InstructionOperandAsJSON { op: &raw const op, code: (*live_range_json).code },
        );
    } else if LiveRange::spilled(range) && !TopLevelLiveRange::has_no_spill_type(LiveRange::top_level_const(range)) {
        let top = LiveRange::top_level_const(range);
        if TopLevelLiveRange::has_spill_operand(top) {
            print_instruction_operand_as_json(
                print_str(os, c"\"assigned\",\"op\":".as_ptr()),
                &InstructionOperandAsJSON {
                    op: TopLevelLiveRange::get_spill_operand(top),
                    code: (*live_range_json).code,
                },
            );
        } else {
            let index = SpillRange::assigned_slot(TopLevelLiveRange::get_spill_range(top));
            print_str(os, c"\"spilled\",\"op\":".as_ptr());
            if is_floating_point(LiveRange::representation(top as *const LiveRange)) {
                print_str(basic_ostream::shl_i32(print_str(os, c"\"fp_stack:".as_ptr()), index), c"\"".as_ptr());
            } else {
                print_str(basic_ostream::shl_i32(print_str(os, c"\"stack:".as_ptr()), index), c"\"".as_ptr());
            }
        }
    } else {
        print_str(os, c"\"none\"".as_ptr());
    }
    print_str(os, c",\"intervals\":[".as_ptr());
    let mut first = true;
    let range_2 = LiveRange::intervals(range);
    for interval in rt::each(
        DoubleEndedSplitVector::<UseInterval>::begin_const(range_2),
        DoubleEndedSplitVector::<UseInterval>::end_const(range_2),
    ) {
        if first {
            first = false;
        } else {
            print_str(os, c",".as_ptr());
        }
        print_str(
            basic_ostream::shl_i32(
                print_str(
                    basic_ostream::shl_i32(print_str(os, c"[".as_ptr()), (*interval).start().value()),
                    c",".as_ptr(),
                ),
                (*interval).end().value(),
            ),
            c"]".as_ptr(),
        );
    }
    print_str(os, c"],\"uses\":[".as_ptr());
    first = true;
    let range_3 = LiveRange::positions(range);
    for at_2 in rt::each(range_3.begin(), range_3.end()) {
        let pos = *at_2 as *const UsePosition;
        if first {
            first = false;
        } else {
            print_str(os, c",".as_ptr());
        }
        basic_ostream::shl_i32(os, UsePosition::pos(pos).value());
    }
    print_str(os, c"]}".as_ptr());
    os
}

pub unsafe fn print_top_level_live_range_as_json(
    os: *mut basic_ostream,
    top_level_live_range_json: *const TopLevelLiveRangeAsJSON,
) -> *mut basic_ostream {
    let vreg = TopLevelLiveRange::vreg((*top_level_live_range_json).range);
    let mut first = true;
    let mut instruction_range: [i32; 2] = [i32::MAX, -1];
    print_str(
        basic_ostream::shl_i32(print_str(os, c"\"".as_ptr()), if vreg > 0 { vreg } else { vreg.wrapping_neg() }),
        c"\":{ \"child_ranges\":[".as_ptr(),
    );
    let mut child = (*top_level_live_range_json).range as *const LiveRange;
    while !child.is_null() {
        if !LiveRange::is_empty((*top_level_live_range_json).range as *const LiveRange) {
            if first {
                first = false;
            } else {
                print_str(os, c",".as_ptr());
            }
            print_live_range_as_json(os, &LiveRangeAsJSON { range: child, code: (*top_level_live_range_json).code });
            // Record the minimum and maximum positions observed within this
            // TopLevelLiveRange
            let range = LiveRange::intervals(child);
            for interval in rt::each(
                DoubleEndedSplitVector::<UseInterval>::begin_const(range),
                DoubleEndedSplitVector::<UseInterval>::end_const(range),
            ) {
                if (*interval).start().value() < instruction_range[0] {
                    instruction_range[0] = (*interval).start().value();
                }
                if (*interval).end().value() > instruction_range[1] {
                    instruction_range[1] = (*interval).end().value();
                }
            }
        }
        child = LiveRange::next(child);
    }
    print_str(os, c"]".as_ptr());
    if TopLevelLiveRange::is_fixed((*top_level_live_range_json).range) {
        print_str(
            print_str(os, c", \"is_deferred\": ".as_ptr()),
            if TopLevelLiveRange::is_deferred_fixed((*top_level_live_range_json).range) {
                c"true".as_ptr()
            } else {
                c"false".as_ptr()
            },
        );
    }
    print_str(
        basic_ostream::shl_i32(
            print_str(
                basic_ostream::shl_i32(print_str(os, c", \"instruction_range\": [".as_ptr()), instruction_range[0]),
                c",".as_ptr(),
            ),
            instruction_range[1],
        ),
        c"]}".as_ptr(),
    );
    os
}

pub unsafe fn print_top_level_live_ranges(
    os: *mut basic_ostream,
    ranges: *mut ZoneVector<*mut TopLevelLiveRange>,
    code: *const InstructionSequence,
) {
    let mut first = true;
    print_str(os, c"{".as_ptr());
    for at_1 in rt::each(
        ZoneVector::<*mut TopLevelLiveRange>::begin_const(ranges),
        ZoneVector::<*mut TopLevelLiveRange>::end_const(ranges),
    ) {
        let range = *at_1 as *const TopLevelLiveRange;
        if !range.is_null() && !LiveRange::is_empty(range as *const LiveRange) {
            if first {
                first = false;
            } else {
                print_str(os, c",".as_ptr());
            }
            print_top_level_live_range_as_json(os, &TopLevelLiveRangeAsJSON { range, code });
        }
    }
    print_str(os, c"}".as_ptr());
}

pub unsafe fn print_register_allocation_data_as_json(
    os: *mut basic_ostream,
    ac: *const RegisterAllocationDataAsJSON,
) -> *mut basic_ostream {
    print_str(os, c"\"fixed_double_live_ranges\": ".as_ptr());
    {
        rt::local!(
            t = ZoneVector::<*mut TopLevelLiveRange>::construct_copy(
                RegisterAllocationData::fixed_double_live_ranges_const((*ac).data)
            )
        );
        print_top_level_live_ranges(os, t, (*ac).code);
    }
    print_str(os, c",\"fixed_live_ranges\": ".as_ptr());
    {
        rt::local!(
            t = ZoneVector::<*mut TopLevelLiveRange>::construct_copy(RegisterAllocationData::fixed_live_ranges(
                (*ac).data
            ))
        );
        print_top_level_live_ranges(os, t, (*ac).code);
    }
    print_str(os, c",\"live_ranges\": ".as_ptr());
    {
        rt::local!(
            t = ZoneVector::<*mut TopLevelLiveRange>::construct_copy(RegisterAllocationData::live_ranges((*ac).data))
        );
        print_top_level_live_ranges(os, t, (*ac).code);
    }
    os
}

pub unsafe fn print_as_scheduled_graph(
    os: *mut basic_ostream,
    scheduled: *const AsScheduledGraph,
) -> *mut basic_ostream {
    print_scheduled_graph(os, (*scheduled).schedule);
    os
}

pub unsafe fn print_instruction_operand_as_json(
    os: *mut basic_ostream,
    o: *const InstructionOperandAsJSON,
) -> *mut basic_ostream {
    let op = (*o).op;
    let code = (*o).code;
    print_str(os, c"{".as_ptr());
    match (*op).kind() {
        InstructionOperandKind::UNALLOCATED => 'switch: {
            let unalloc = UnallocatedOperand::cast_2(op);
            print_str(os, c"\"type\": \"unallocated\", ".as_ptr());
            print_str(
                basic_ostream::shl_i32(print_str(os, c"\"text\": \"v".as_ptr()), (*unalloc).virtual_register()),
                c"\"".as_ptr(),
            );
            if matches!((*unalloc).basic_policy(), BasicPolicy::FIXED_SLOT) {
                print_str(
                    basic_ostream::shl_i32(
                        print_str(os, c",\"tooltip\": \"FIXED_SLOT: ".as_ptr()),
                        (*unalloc).fixed_slot_index(),
                    ),
                    c"\"".as_ptr(),
                );
                break 'switch;
            }
            match (*unalloc).extended_policy() {
                ExtendedPolicy::NONE => {}
                ExtendedPolicy::FIXED_REGISTER => {
                    print_str(
                        print_register::<Register>(
                            print_str(os, c",\"tooltip\": \"FIXED_REGISTER: ".as_ptr()),
                            RegisterBase::<Register>::from_code((*unalloc).fixed_register_index() as i8),
                        ),
                        c"\"".as_ptr(),
                    );
                }
                ExtendedPolicy::FIXED_FP_REGISTER => {
                    print_str(
                        print_register::<XMMRegister>(
                            print_str(os, c",\"tooltip\": \"FIXED_FP_REGISTER: ".as_ptr()),
                            RegisterBase::<XMMRegister>::from_code((*unalloc).fixed_register_index() as i8),
                        ),
                        c"\"".as_ptr(),
                    );
                }
                ExtendedPolicy::MUST_HAVE_REGISTER => {
                    print_str(os, c",\"tooltip\": \"MUST_HAVE_REGISTER\"".as_ptr());
                }
                ExtendedPolicy::MUST_HAVE_SLOT => {
                    print_str(os, c",\"tooltip\": \"MUST_HAVE_SLOT\"".as_ptr());
                }
                ExtendedPolicy::SAME_AS_INPUT => {
                    print_str(
                        basic_ostream::shl_i32(
                            print_str(os, c",\"tooltip\": \"SAME_AS_INPUT: ".as_ptr()),
                            (*unalloc).input_index(),
                        ),
                        c"\"".as_ptr(),
                    );
                }
                ExtendedPolicy::REGISTER_OR_SLOT => {
                    print_str(os, c",\"tooltip\": \"REGISTER_OR_SLOT\"".as_ptr());
                }
                ExtendedPolicy::REGISTER_OR_SLOT_OR_CONSTANT => {
                    print_str(os, c",\"tooltip\": \"REGISTER_OR_SLOT_OR_CONSTANT\"".as_ptr());
                }
            }
        }
        InstructionOperandKind::CONSTANT => {
            let vreg = (*ConstantOperand::cast_2(op)).virtual_register();
            print_str(os, c"\"type\": \"constant\", ".as_ptr());
            print_str(basic_ostream::shl_i32(print_str(os, c"\"text\": \"v".as_ptr()), vreg), c"\",".as_ptr());
            print_str(os, c"\"tooltip\": \"".as_ptr());
            rt::object!(tooltip = basic_stringstream::construct());
            print_constant(
                (tooltip as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                &InstructionSequence::get_constant(code, vreg),
            );
            {
                let mut range = rt::room!(basic_string<i8>);
                basic_stringstream::str(&raw mut range, tooltip);
                let _range = rt::guard(&raw mut range);
                for c in
                    rt::each(<basic_string<i8>>::begin(&raw mut range).__i, <basic_string<i8>>::end(&raw mut range).__i)
                {
                    print_as_escaped_uc16_for_json(os, &AsEscapedUC16ForJSON::new(*c as u16));
                }
            }
            print_str(os, c"\"".as_ptr());
        }
        InstructionOperandKind::IMMEDIATE => {
            print_str(os, c"\"type\": \"immediate\", ".as_ptr());
            let imm = ImmediateOperand::cast_2(op);
            match (*imm).type_() {
                ImmediateType::INLINE_INT32 => {
                    print_str(
                        basic_ostream::shl_i32(print_str(os, c"\"text\": \"#".as_ptr()), (*imm).inline_int32_value()),
                        c"\"".as_ptr(),
                    );
                }
                ImmediateType::INLINE_INT64 => {
                    print_str(
                        basic_ostream::shl_isize(print_str(os, c"\"text\": \"#".as_ptr()), (*imm).inline_int64_value()),
                        c"\"".as_ptr(),
                    );
                }
                ImmediateType::INDEXED_RPO | ImmediateType::INDEXED_IMM => {
                    let index = (*imm).indexed_value();
                    print_str(
                        basic_ostream::shl_i32(print_str(os, c"\"text\": \"imm:".as_ptr()), index),
                        c"\",".as_ptr(),
                    );
                    print_str(os, c"\"tooltip\": \"".as_ptr());
                    rt::object!(tooltip = basic_stringstream::construct());
                    print_constant(
                        (tooltip as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        &InstructionSequence::get_immediate(code, imm),
                    );
                    {
                        let mut range = rt::room!(basic_string<i8>);
                        basic_stringstream::str(&raw mut range, tooltip);
                        let _range = rt::guard(&raw mut range);
                        for c in rt::each(
                            <basic_string<i8>>::begin(&raw mut range).__i,
                            <basic_string<i8>>::end(&raw mut range).__i,
                        ) {
                            print_as_escaped_uc16_for_json(os, &AsEscapedUC16ForJSON::new(*c as u16));
                        }
                    }
                    print_str(os, c"\"".as_ptr());
                }
            }
        }
        InstructionOperandKind::ALLOCATED => {
            let allocated = LocationOperand::cast_2(op);
            print_str(os, c"\"type\": \"allocated\", ".as_ptr());
            print_str(os, c"\"text\": \"".as_ptr());
            if InstructionOperand::is_stack_slot(op) {
                basic_ostream::shl_i32(print_str(os, c"stack:".as_ptr()), (*allocated).index());
            } else if InstructionOperand::is_fp_stack_slot(op) {
                basic_ostream::shl_i32(print_str(os, c"fp_stack:".as_ptr()), (*allocated).index());
            } else if InstructionOperand::is_register(op) {
                if (*allocated).register_code() < NUM_REGISTERS as i32 {
                    print_register::<Register>(
                        os,
                        RegisterBase::<Register>::from_code((*allocated).register_code() as i8),
                    );
                } else {
                    print_str(os, RegisterBase::<Register>::get_special_register_name((*allocated).register_code()));
                }
            } else if InstructionOperand::is_double_register(op) {
                print_register::<XMMRegister>(
                    os,
                    RegisterBase::<XMMRegister>::from_code((*allocated).register_code() as i8),
                );
            } else if InstructionOperand::is_float_register(op) {
                print_register::<XMMRegister>(
                    os,
                    RegisterBase::<XMMRegister>::from_code((*allocated).register_code() as i8),
                );
            } else if InstructionOperand::is_simd256_register(op) {
                print_register::<YMMRegister>(os, YMMRegister::from_code((*allocated).register_code()));
            } else {
                print_register::<XMMRegister>(
                    os,
                    RegisterBase::<XMMRegister>::from_code((*allocated).register_code() as i8),
                );
            }
            print_str(os, c"\",".as_ptr());
            print_str(
                print_str(
                    print_str(os, c"\"tooltip\": \"".as_ptr()),
                    machine_repr_to_string((*allocated).representation()),
                ),
                c"\"".as_ptr(),
            );
        }
        InstructionOperandKind::PENDING | InstructionOperandKind::INVALID => {
            unreachable!();
        }
    }
    print_str(os, c"}".as_ptr());
    os
}

pub unsafe fn print_instruction_as_json(
    os: *mut basic_ostream,
    i_json: *const InstructionAsJSON,
) -> *mut basic_ostream {
    let instr = (*i_json).instr;
    print_str(os, c"{".as_ptr());
    print_str(basic_ostream::shl_i32(print_str(os, c"\"id\": ".as_ptr()), (*i_json).index), c",".as_ptr());
    print_str(
        print_arch_opcode(
            print_str(os, c"\"opcode\": \"".as_ptr()),
            &BitFieldArchOpcode::decode_arch_opcode(Instruction::opcode(instr)),
        ),
        c"\",".as_ptr(),
    );
    print_str(os, c"\"flags\": \"".as_ptr());
    let fm = BitFieldFlagsMode::decode_flags_mode(Instruction::opcode(instr));
    let am = BitFieldAddressingMode::decode_addressing_mode(Instruction::opcode(instr));
    if !matches!(am, AddressingMode::Mode_None) {
        print_addressing_mode(
            print_str(os, c" : ".as_ptr()),
            &BitFieldAddressingMode::decode_addressing_mode(Instruction::opcode(instr)),
        );
    }
    if !matches!(fm, FlagsMode::Flags_none) {
        print_flags_condition(
            print_str(print_flags_mode(print_str(os, c" && ".as_ptr()), &raw const fm), c" if ".as_ptr()),
            &BitFieldFlagsCondition::decode_flags_condition(Instruction::opcode(instr)),
        );
    }
    print_str(os, c"\",".as_ptr());
    print_str(os, c"\"gaps\": [".as_ptr());
    let mut i = GapPosition::FIRST_GAP_POSITION as i32;
    while i <= GapPosition::LAST_GAP_POSITION as i32 {
        'next: {
            if i != GapPosition::FIRST_GAP_POSITION as i32 {
                print_str(os, c",".as_ptr());
            }
            print_str(os, c"[".as_ptr());
            let pm = *Instruction::parallel_moves(instr).offset(i as isize) as *const ParallelMove;
            if pm.is_null() {
                print_str(os, c"]".as_ptr());
                break 'next;
            }
            let mut first = true;
            for move_ in rt::values(
                ZoneVector::<*mut MoveOperands>::begin_const(pm as *const ZoneVector<*mut MoveOperands>),
                ZoneVector::<*mut MoveOperands>::end_const(pm as *const ZoneVector<*mut MoveOperands>),
            ) {
                if MoveOperands::is_eliminated(move_) {
                    continue;
                }
                if first {
                    first = false;
                } else {
                    print_str(os, c",".as_ptr());
                }
                print_str(
                    print_instruction_operand_as_json(
                        print_str(
                            print_instruction_operand_as_json(
                                print_str(os, c"[".as_ptr()),
                                &InstructionOperandAsJSON {
                                    op: MoveOperands::destination_mut(move_),
                                    code: (*i_json).code,
                                },
                            ),
                            c",".as_ptr(),
                        ),
                        &InstructionOperandAsJSON { op: MoveOperands::source_mut(move_), code: (*i_json).code },
                    ),
                    c"]".as_ptr(),
                );
            }
            print_str(os, c"]".as_ptr());
        }
        i += 1;
    }
    print_str(os, c"],".as_ptr());
    print_str(os, c"\"outputs\": [".as_ptr());
    let mut need_comma = false;
    let mut i: usize = 0;
    while i < Instruction::output_count(instr) {
        if need_comma {
            print_str(os, c",".as_ptr());
        }
        need_comma = true;
        print_instruction_operand_as_json(
            os,
            &InstructionOperandAsJSON { op: Instruction::output_at(instr, i), code: (*i_json).code },
        );
        i += 1;
    }
    print_str(os, c"],".as_ptr());
    print_str(os, c"\"inputs\": [".as_ptr());
    need_comma = false;
    let mut i: usize = 0;
    while i < Instruction::input_count(instr) {
        if need_comma {
            print_str(os, c",".as_ptr());
        }
        need_comma = true;
        print_instruction_operand_as_json(
            os,
            &InstructionOperandAsJSON { op: Instruction::input_at(instr, i), code: (*i_json).code },
        );
        i += 1;
    }
    print_str(os, c"],".as_ptr());
    print_str(os, c"\"temps\": [".as_ptr());
    need_comma = false;
    let mut i: usize = 0;
    while i < Instruction::temp_count(instr) {
        if need_comma {
            print_str(os, c",".as_ptr());
        }
        need_comma = true;
        print_instruction_operand_as_json(
            os,
            &InstructionOperandAsJSON { op: Instruction::temp_at(instr, i), code: (*i_json).code },
        );
        i += 1;
    }
    print_str(os, c"]".as_ptr());
    print_str(os, c"}".as_ptr());
    os
}

pub unsafe fn print_instruction_block_as_json(
    os: *mut basic_ostream,
    b: *const InstructionBlockAsJSON,
) -> *mut basic_ostream {
    let block = (*b).block;
    let code = (*b).code;
    print_str(os, c"{".as_ptr());
    print_str(
        print_rpo_number(print_str(os, c"\"id\": ".as_ptr()), &InstructionBlock::rpo_number(block)),
        c",".as_ptr(),
    );
    print_str(
        print_str(os, c"\"deferred\": ".as_ptr()),
        if InstructionBlock::is_deferred(block) { c"true".as_ptr() } else { c"false".as_ptr() },
    );
    print_str(os, c",".as_ptr());
    print_str(
        basic_ostream::shl_bool(print_str(os, c"\"loop_header\": ".as_ptr()), InstructionBlock::is_loop_header(block)),
        c",".as_ptr(),
    );
    if InstructionBlock::is_loop_header(block) {
        print_str(
            print_rpo_number(print_str(os, c"\"loop_end\": ".as_ptr()), &InstructionBlock::loop_end(block)),
            c",".as_ptr(),
        );
    }
    print_str(os, c"\"predecessors\": [".as_ptr());
    let mut need_comma = false;
    let range = InstructionBlock::predecessors_const(block);
    for pred in rt::values(ZoneVector::<RpoNumber>::begin_const(range), ZoneVector::<RpoNumber>::end_const(range)) {
        if need_comma {
            print_str(os, c",".as_ptr());
        }
        need_comma = true;
        basic_ostream::shl_i32(os, pred.to_int());
    }
    print_str(os, c"],".as_ptr());
    print_str(os, c"\"successors\": [".as_ptr());
    need_comma = false;
    let range_2 = InstructionBlock::successors_const(block);
    for succ in rt::values(ZoneVector::<RpoNumber>::begin_const(range_2), ZoneVector::<RpoNumber>::end_const(range_2)) {
        if need_comma {
            print_str(os, c",".as_ptr());
        }
        need_comma = true;
        basic_ostream::shl_i32(os, succ.to_int());
    }
    print_str(os, c"],".as_ptr());
    print_str(os, c"\"phis\": [".as_ptr());
    let mut needs_comma = false;
    let mut json_op = InstructionOperandAsJSON { op: std::ptr::null::<InstructionOperand>(), code };
    let range_3 = InstructionBlock::phis(block);
    for at_3 in rt::each(
        ZoneVector::<*mut PhiInstruction>::begin_const(range_3),
        ZoneVector::<*mut PhiInstruction>::end_const(range_3),
    ) {
        let phi = *at_3 as *const PhiInstruction;
        if needs_comma {
            print_str(os, c",".as_ptr());
        }
        needs_comma = true;
        json_op.op = PhiInstruction::output(phi);
        print_str(
            print_instruction_operand_as_json(print_str(os, c"{\"output\" : ".as_ptr()), &raw const json_op),
            c",".as_ptr(),
        );
        print_str(os, c"\"operands\": [".as_ptr());
        let mut op_needs_comma = false;
        let range_4 = PhiInstruction::operands(phi);
        for input in rt::values(ZoneVector::<i32>::begin_const(range_4), ZoneVector::<i32>::end_const(range_4)) {
            if op_needs_comma {
                print_str(os, c",".as_ptr());
            }
            op_needs_comma = true;
            print_str(basic_ostream::shl_i32(print_str(os, c"\"v".as_ptr()), input), c"\"".as_ptr());
        }
        print_str(os, c"]}".as_ptr());
    }
    print_str(os, c"],".as_ptr());
    print_str(os, c"\"instructions\": [".as_ptr());
    let mut json_instr = InstructionAsJSON { index: -1, instr: std::ptr::null::<Instruction>(), code };
    need_comma = false;
    let mut j = InstructionBlock::first_instruction_index(block);
    while j <= InstructionBlock::last_instruction_index(block) {
        if need_comma {
            print_str(os, c",".as_ptr());
        }
        need_comma = true;
        json_instr.index = j;
        json_instr.instr = InstructionSequence::instruction_at(code, j);
        print_instruction_as_json(os, &raw const json_instr);
        j = j.wrapping_add(1);
    }
    print_str(os, c"]".as_ptr());
    print_str(os, c"}".as_ptr());
    os
}

pub unsafe fn print_instruction_sequence_as_json(
    os: *mut basic_ostream,
    s: *const InstructionSequenceAsJSON,
) -> *mut basic_ostream {
    let code = (*s).sequence;
    print_str(os, c"[".as_ptr());
    let mut need_comma = false;
    let mut i: i32 = 0;
    while i < InstructionSequence::instruction_block_count(code) {
        if need_comma {
            print_str(os, c",".as_ptr());
        }
        need_comma = true;
        print_instruction_block_as_json(
            os,
            &InstructionBlockAsJSON {
                block: InstructionSequence::instruction_block_at_const(code, RpoNumber::from_int(i)),
                code,
            },
        );
        i += 1;
    }
    print_str(os, c"]".as_ptr());
    os
}
