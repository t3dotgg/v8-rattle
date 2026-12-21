// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/turbofan-graph-visualizer.cc, src/compiler/turbofan-graph-visualizer.h

use std::ptr;
use crate::imports::strcmp;
use crate::lib::algorithm::replace;
use crate::lib::array::array;
use crate::lib::fstream::{filebuf, ofstream};
use crate::lib::ios::{IosVtable, ios, ios_base};
use crate::lib::memory::{DefaultDeleteArray, UniquePtrArray, allocator};
use crate::lib::optional::{NULLOPT, optional_3};
use crate::lib::ostream::{OstreamVtable, ostream, print_i8, print_str, print_string};
use crate::lib::regex::{ECMA_SCRIPT, MATCH_DEFAULT, regex, regex_replace};
use crate::lib::span::span;
use crate::lib::sstream::{ostringstream, stringstream};
use crate::lib::string::string;
use crate::lib::unordered_map::UnorderedMapUsizeI32;
use crate::lib::vector::{VectorSharedFunctionInfoHandle, vector};
use crate::src::base::bit_field::{AddressingModeField, ArchOpcodeField, FlagsConditionField, FlagsModeField};
use crate::src::base::logging::unreachable;
use crate::src::base::platform::platform::OS;
use crate::src::base::string_format::{JSONEscaped, print_json_escaped};
use crate::src::base::strings::snprintf;
use crate::src::base::vector::Vector;
use crate::src::codegen::machine_type::{is_floating_point, machine_repr_to_string};
use crate::src::codegen::optimized_compilation_info::{InlinedFunctionHolder, OptimizedCompilationInfo};
use crate::src::codegen::register_base::{
    NUM_REGISTERS, RegisterBase, print_register, print_xmm_register, print_ymm_register,
};
use crate::src::codegen::source_position::{SourcePosition, WasmInliningPosition};
use crate::src::codegen::x64::register_x64::{Register, YMMRegister};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::MAX_INT;
use crate::src::compiler::all_nodes::AllNodes;
use crate::src::compiler::backend::instruction::{
    AllocatedOperand, BasicPolicy, ConstantOperand, ExtendedPolicy, GapPosition, ImmediateOperand, ImmediateType,
    Instruction, InstructionBlock, InstructionOperand, InstructionOperandKind, InstructionSequence, LocationOperand,
    RpoNumber, UnallocatedOperand, print_addressing_mode, print_arch_opcode, print_constant, print_flags_condition,
    print_flags_mode, print_instruction, print_rpo_number,
};
use crate::src::compiler::backend::instruction_codes::{AddressingMode, FlagsMode};
use crate::src::compiler::backend::register_allocator::{
    LifetimePosition, LiveRange, RegisterAllocationData, TopLevelLiveRange,
};
use crate::src::compiler::compiler_source_position_table::SourcePositionTable;
use crate::src::compiler::node::{InputsConstIterator, Node};
use crate::src::compiler::node_origin_table::{NodeOrigin, NodeOriginTable};
use crate::src::compiler::node_properties::NodeProperties;
use crate::src::compiler::opcodes::{IrOpcode, IrOpcodeValue};
use crate::src::compiler::operator::{OpShl, PrintVerbosity, print_operator};
use crate::src::compiler::operator_properties::OperatorProperties;
use crate::src::compiler::schedule::{BasicBlockControl, Schedule};
use crate::src::compiler::turbofan_graph::TFGraph;
use crate::src::compiler::turbofan_types::{Type, print_type};
use crate::src::copies::lib::fstream::OfstreamVtable;
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::{FlagValues, V8_FLAGS};
use crate::src::handles::handles::{DirectHandle, Handle_2, direct_handle_tagged};
use crate::src::init::v8::V8;
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::{HeapObject, is_script_heap_object, is_string};
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::is_undefined;
use crate::src::objects::script::Script;
use crate::src::objects::shared_function_info::SharedFunctionInfo;
use crate::src::objects::string::{String, SubStringRange, SubStringRangeIterator};
use crate::src::objects::tagged::{Tagged, TaggedObject};
use crate::src::objects::tagged_impl::print_with_os;
use crate::src::objects::union::Union;
use crate::src::sandbox::isolate::IsolateForSandbox;
use crate::src::utils::ostreams::{AsEscapedUC16ForJSON, print_as_escaped_uc16_for_json};
use crate::src::wasm::compilation_environment::WireBytesStorage;
use crate::src::wasm::wasm_disassembler::{disassemble_function, disassemble_function_u8};
use crate::src::wasm::wasm_module::WasmModule;
use crate::src::zone::accounting_allocator::AccountingAllocator;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_containers::{ZoneStack, ZoneVector};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboJsonFile {
    pub vptr: Ptr<rt::Table>,
    pub __sb: filebuf,
    pub base: ios,
}

rt::derives!(TurboJsonFile, base: ios);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboJsonFileVtable {
    pub destroy: unsafe extern "C" fn(*mut TurboJsonFile),
    pub delete: unsafe extern "C" fn(*mut TurboJsonFile),
}

impl rt::Destroy for TurboJsonFile {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurboJsonFile) { TurboJsonFile::destroy(&*this) }
}

unsafe extern "C" fn turbo_json_file_vtable_destroy(p0: *mut TurboJsonFile) { (*p0).destroy() }
unsafe extern "C" fn turbo_json_file_vtable_delete(p0: *mut TurboJsonFile) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn turbo_json_file_vtable_destroy_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(TurboJsonFile, base)).cast::<TurboJsonFile>().destroy()
}
unsafe extern "C" fn turbo_json_file_vtable_delete_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(TurboJsonFile, base)).cast::<TurboJsonFile>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(TurboJsonFile, base)).cast::<rt::c_void>());
}
pub static TURBO_JSON_FILE_VTABLE: rt::Const<(rt::VTableOf<TurboJsonFileVtable, 1>, rt::VTableOf<IosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(TurboJsonFile, base) as isize],
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: TurboJsonFileVtable {
                destroy: turbo_json_file_vtable_destroy,
                delete: turbo_json_file_vtable_delete,
            },
        },
        rt::VTableOf {
            offsets: [-(offset_of!(TurboJsonFile, base) as isize)],
            offset_to_top: -(offset_of!(TurboJsonFile, base) as isize),
            type_info: ptr::null(),
            slots: IosVtable { destroy: turbo_json_file_vtable_destroy_2, delete: turbo_json_file_vtable_delete_2 },
        },
    ));

unsafe extern "C" fn turbo_json_file_vtt_destroy(p0: *mut ofstream) { (*p0).destroy() }
unsafe extern "C" fn turbo_json_file_vtt_delete(p0: *mut ofstream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn turbo_json_file_vtt_destroy_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(ofstream, base)).cast::<ofstream>().destroy()
}
unsafe extern "C" fn turbo_json_file_vtt_delete_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(ofstream, base)).cast::<ofstream>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(ofstream, base)).cast::<rt::c_void>());
}
unsafe extern "C" fn turbo_json_file_vtt_destroy_3(p0: *mut ostream) { (*p0).destroy() }
unsafe extern "C" fn turbo_json_file_vtt_delete_3(p0: *mut ostream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn turbo_json_file_vtt_destroy_4(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(176).cast::<ostream>().destroy()
}
unsafe extern "C" fn turbo_json_file_vtt_delete_4(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(176).cast::<ostream>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(176).cast::<rt::c_void>());
}
static TURBO_JSON_FILE_VTT_TABLES: rt::Const<(
    rt::VTableOf<OfstreamVtable, 1>,
    rt::VTableOf<IosVtable, 1>,
    rt::VTableOf<OstreamVtable, 1>,
    rt::VTableOf<IosVtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [176],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OfstreamVtable { destroy: turbo_json_file_vtt_destroy, delete: turbo_json_file_vtt_delete },
    },
    rt::VTableOf {
        offsets: [-176],
        offset_to_top: -176,
        type_info: ptr::null(),
        slots: IosVtable { destroy: turbo_json_file_vtt_destroy_2, delete: turbo_json_file_vtt_delete_2 },
    },
    rt::VTableOf {
        offsets: [176],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OstreamVtable { destroy: turbo_json_file_vtt_destroy_3, delete: turbo_json_file_vtt_delete_3 },
    },
    rt::VTableOf {
        offsets: [-176],
        offset_to_top: -176,
        type_info: ptr::null(),
        slots: IosVtable { destroy: turbo_json_file_vtt_destroy_4, delete: turbo_json_file_vtt_delete_4 },
    },
));
pub static TURBO_JSON_FILE_VTT: rt::Const<[Ptr<rt::Table>; 6]> = rt::Const::new([
    Ptr::new(rt::table!(TURBO_JSON_FILE_VTABLE)),
    Ptr::new(rt::table!(TURBO_JSON_FILE_VTT_TABLES)),
    Ptr::new(rt::table!(TURBO_JSON_FILE_VTT_TABLES, 2)),
    Ptr::new(rt::table!(TURBO_JSON_FILE_VTT_TABLES, 3)),
    Ptr::new(rt::table!(TURBO_JSON_FILE_VTT_TABLES, 1)),
    Ptr::new(rt::table!(TURBO_JSON_FILE_VTABLE, 1)),
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboCfgFile {
    pub vptr: Ptr<rt::Table>,
    pub __sb: filebuf,
    pub base: ios,
}

rt::derives!(TurboCfgFile, base: ios);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TurboCfgFileVtable {
    pub destroy: unsafe extern "C" fn(*mut TurboCfgFile),
    pub delete: unsafe extern "C" fn(*mut TurboCfgFile),
}

impl rt::Destroy for TurboCfgFile {
    #[inline(always)]
    unsafe fn destroy(this: *mut TurboCfgFile) { TurboCfgFile::destroy(&*this) }
}

unsafe extern "C" fn turbo_cfg_file_vtt_destroy(p0: *mut ofstream) { (*p0).destroy() }
unsafe extern "C" fn turbo_cfg_file_vtt_delete(p0: *mut ofstream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn turbo_cfg_file_vtt_destroy_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(ofstream, base)).cast::<ofstream>().destroy()
}
unsafe extern "C" fn turbo_cfg_file_vtt_delete_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(ofstream, base)).cast::<ofstream>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(ofstream, base)).cast::<rt::c_void>());
}
unsafe extern "C" fn turbo_cfg_file_vtt_destroy_3(p0: *mut ostream) { (*p0).destroy() }
unsafe extern "C" fn turbo_cfg_file_vtt_delete_3(p0: *mut ostream) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn turbo_cfg_file_vtt_destroy_4(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(176).cast::<ostream>().destroy()
}
unsafe extern "C" fn turbo_cfg_file_vtt_delete_4(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(176).cast::<ostream>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(176).cast::<rt::c_void>());
}
static TURBO_CFG_FILE_VTT_TABLES: rt::Const<(
    rt::VTableOf<OfstreamVtable, 1>,
    rt::VTableOf<IosVtable, 1>,
    rt::VTableOf<OstreamVtable, 1>,
    rt::VTableOf<IosVtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [176],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OfstreamVtable { destroy: turbo_cfg_file_vtt_destroy, delete: turbo_cfg_file_vtt_delete },
    },
    rt::VTableOf {
        offsets: [-176],
        offset_to_top: -176,
        type_info: ptr::null(),
        slots: IosVtable { destroy: turbo_cfg_file_vtt_destroy_2, delete: turbo_cfg_file_vtt_delete_2 },
    },
    rt::VTableOf {
        offsets: [176],
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: OstreamVtable { destroy: turbo_cfg_file_vtt_destroy_3, delete: turbo_cfg_file_vtt_delete_3 },
    },
    rt::VTableOf {
        offsets: [-176],
        offset_to_top: -176,
        type_info: ptr::null(),
        slots: IosVtable { destroy: turbo_cfg_file_vtt_destroy_4, delete: turbo_cfg_file_vtt_delete_4 },
    },
));
pub static TURBO_CFG_FILE_VTT: rt::Const<[Ptr<rt::Table>; 6]> = rt::Const::new([
    Ptr::new(rt::table!(TURBO_CFG_FILE_VTABLE)),
    Ptr::new(rt::table!(TURBO_CFG_FILE_VTT_TABLES)),
    Ptr::new(rt::table!(TURBO_CFG_FILE_VTT_TABLES, 2)),
    Ptr::new(rt::table!(TURBO_CFG_FILE_VTT_TABLES, 3)),
    Ptr::new(rt::table!(TURBO_CFG_FILE_VTT_TABLES, 1)),
    Ptr::new(rt::table!(TURBO_CFG_FILE_VTABLE, 1)),
]);

unsafe extern "C" fn turbo_cfg_file_vtable_destroy(p0: *mut TurboCfgFile) { (*p0).destroy() }
unsafe extern "C" fn turbo_cfg_file_vtable_delete(p0: *mut TurboCfgFile) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}
unsafe extern "C" fn turbo_cfg_file_vtable_destroy_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(TurboCfgFile, base)).cast::<TurboCfgFile>().destroy()
}
unsafe extern "C" fn turbo_cfg_file_vtable_delete_2(p0: *mut ios) {
    Ptr::new(p0 as *mut u8).sub(offset_of!(TurboCfgFile, base)).cast::<TurboCfgFile>().destroy();
    rt::operator_delete(Ptr::new(p0 as *mut u8).sub(offset_of!(TurboCfgFile, base)).cast::<rt::c_void>());
}
pub static TURBO_CFG_FILE_VTABLE: rt::Const<(rt::VTableOf<TurboCfgFileVtable, 1>, rt::VTableOf<IosVtable, 1>)> =
    rt::Const::new((
        rt::VTableOf {
            offsets: [offset_of!(TurboCfgFile, base) as isize],
            offset_to_top: 0,
            type_info: ptr::null(),
            slots: TurboCfgFileVtable { destroy: turbo_cfg_file_vtable_destroy, delete: turbo_cfg_file_vtable_delete },
        },
        rt::VTableOf {
            offsets: [-(offset_of!(TurboCfgFile, base) as isize)],
            offset_to_top: -(offset_of!(TurboCfgFile, base) as isize),
            type_info: ptr::null(),
            slots: IosVtable { destroy: turbo_cfg_file_vtable_destroy_2, delete: turbo_cfg_file_vtable_delete_2 },
        },
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourcePositionAsJSON {
    pub sp: Ptr<SourcePosition>,
}

impl SourcePositionAsJSON {
    #[inline]
    pub unsafe fn new(sp: Ptr<SourcePosition>) -> Self { Self { sp } }
}

#[inline(always)]
pub unsafe fn as_json(sp: Ptr<SourcePosition>) -> SourcePositionAsJSON { SourcePositionAsJSON::new(sp) }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeOriginAsJSON {
    pub no: Ptr<NodeOrigin>,
}

impl NodeOriginAsJSON {
    #[inline]
    pub unsafe fn new(no: Ptr<NodeOrigin>) -> Self { Self { no } }
}

#[inline(always)]
pub unsafe fn as_json_node_origin(no: Ptr<NodeOrigin>) -> NodeOriginAsJSON { NodeOriginAsJSON::new(no) }

/// Small helper that deduplicates SharedFunctionInfos.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceIdAssigner {
    pub printed: VectorSharedFunctionInfoHandle,
    pub source_ids: vector<i32, allocator<i32>>,
}

impl SourceIdAssigner {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.source_ids.destroy();
        self.printed.destroy();
    }

    #[inline]
    pub unsafe fn new(size: usize) -> Self {
        let this = Self { printed: VectorSharedFunctionInfoHandle::new(), source_ids: vector::new() };
        this.printed.reserve(size);
        this.source_ids.reserve(size);
        this
    }

    #[inline]
    pub unsafe fn get_id_at(&self, pos: usize) -> i32 { *self.source_ids.index(pos) }
}

impl rt::Destroy for SourceIdAssigner {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceIdAssigner) { SourceIdAssigner::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONGraphWriter {
    pub vptr: Ptr<rt::Table>,
    pub os: Ptr<ostream>,
    pub zone: Ptr<Zone>,
    pub graph: Ptr<TFGraph>,
    pub positions: Ptr<SourcePositionTable>,
    pub origins: Ptr<NodeOriginTable>,
    pub first_node: bool,
    pub first_edge: bool,
}

impl JSONGraphWriter {
    #[inline(always)]
    pub unsafe fn dyn_get_type(&self, node: Ptr<Node>) -> optional_3<Type> {
        ((*self.p().cast::<Ptr<JSONGraphWriterVtable>>()).get_type)(self.p().raw(), node.raw())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONGraphWriterVtable {
    pub get_type: unsafe fn(*mut JSONGraphWriter, *mut Node) -> optional_3<Type>,
}

pub static JSON_GRAPH_WRITER_VTABLE: rt::Const<(rt::VTable<JSONGraphWriterVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: JSONGraphWriterVtable { get_type: |p0, p1| unsafe { (*p0).get_type(Ptr::new(p1)) } },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphAsJSON {
    pub graph: Ptr<TFGraph>,
    pub positions: Ptr<SourcePositionTable>,
    pub origins: Ptr<NodeOriginTable>,
}

impl GraphAsJSON {
    #[inline]
    pub unsafe fn new(g: Ptr<TFGraph>, p: Ptr<SourcePositionTable>, o: Ptr<NodeOriginTable>) -> Self {
        Self { graph: g, positions: p, origins: o }
    }
}

#[inline(always)]
pub unsafe fn as_json_tf_graph(g: Ptr<TFGraph>, p: Ptr<SourcePositionTable>, o: Ptr<NodeOriginTable>) -> GraphAsJSON {
    GraphAsJSON::new(g, p, o)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsRPO {
    pub graph: Ptr<TFGraph>,
}

impl AsRPO {
    #[inline]
    pub unsafe fn new(g: Ptr<TFGraph>) -> Self { Self { graph: g } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsC1VCompilation {
    pub info: Ptr<OptimizedCompilationInfo>,
}

impl AsC1VCompilation {
    #[inline]
    pub unsafe fn new(info: Ptr<OptimizedCompilationInfo>) -> Self { Self { info } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsScheduledGraph {
    pub schedule: Ptr<Schedule>,
}

impl AsScheduledGraph {
    #[inline]
    pub unsafe fn new(schedule: Ptr<Schedule>) -> Self { Self { schedule } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsC1V {
    pub schedule: Ptr<Schedule>,
    pub instructions: Ptr<InstructionSequence>,
    pub positions: Ptr<SourcePositionTable>,
    pub phase: Ptr<i8>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsC1VRegisterAllocationData {
    pub phase: Ptr<i8>,
    pub data: Ptr<RegisterAllocationData>,
}

impl AsC1VRegisterAllocationData {
    #[inline]
    pub unsafe fn new(phase: Ptr<i8>, data: Ptr<RegisterAllocationData>) -> Self { Self { phase, data } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LiveRangeAsJSON {
    pub range: Ptr<LiveRange>,
    pub code: Ptr<InstructionSequence>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TopLevelLiveRangeAsJSON {
    pub range: Ptr<TopLevelLiveRange>,
    pub code: Ptr<InstructionSequence>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisterAllocationDataAsJSON {
    pub data: Ptr<RegisterAllocationData>,
    pub code: Ptr<InstructionSequence>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionOperandAsJSON {
    pub op: Ptr<InstructionOperand>,
    pub code: Ptr<InstructionSequence>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionAsJSON {
    pub index: i32,
    pub instr: Ptr<Instruction>,
    pub code: Ptr<InstructionSequence>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionBlockAsJSON {
    pub block: Ptr<InstructionBlock>,
    pub code: Ptr<InstructionSequence>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InstructionSequenceAsJSON {
    pub sequence: Ptr<InstructionSequence>,
}

pub unsafe fn get_cached_trace_turbo_filename(info: Ptr<OptimizedCompilationInfo>) -> Ptr<i8> {
    if info.trace_turbo_filename().is_null() {
        info.set_trace_turbo_filename(get_visualizer_log_file_name(
            info,
            V8_FLAGS.trace_turbo_path.to_value(),
            Ptr::null(),
            c"json".p(),
        ));
    }
    info.trace_turbo_filename()
}

impl TurboJsonFile {
    pub unsafe fn construct(&self, info: Ptr<OptimizedCompilationInfo>, mode: u32) {
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().construct();
        self.construct_base(TURBO_JSON_FILE_VTT.p().cast(), info, mode);
    }

    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>, info: Ptr<OptimizedCompilationInfo>, mode: u32) {
        self.p().cast::<ofstream>().construct_base_with_c_str(vtt.add(1), get_cached_trace_turbo_filename(info), mode);
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(5);
    }

    pub unsafe fn destroy(&self) {
        self.destroy_base(TURBO_JSON_FILE_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().destroy();
    }

    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(5);
        self.p().cast::<ostream>().flush();
        self.p().cast::<ofstream>().destroy_base(vtt.add(1));
    }
}

impl TurboCfgFile {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().construct();
        self.construct_base(TURBO_CFG_FILE_VTT.p().cast(), isolate);
    }

    pub unsafe fn construct_base(&self, vtt: Ptr<Ptr<rt::Table>>, isolate: Ptr<Isolate>) {
        {
            let a = vtt.add(1);
            rt::object!(string, t = Isolate::get_turbo_cfg_file_name(isolate));
            self.p().cast::<ofstream>().construct_base_with_c_str(a, t.c_str(), ios_base::APP);
        }
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(5);
    }

    pub unsafe fn destroy(&self) {
        self.destroy_base(TURBO_CFG_FILE_VTT.p().cast());
        self.p().cast::<u8>().add(offset_of!(Self, base)).cast::<ios>().destroy();
    }

    pub unsafe fn destroy_base(&self, vtt: Ptr<Ptr<rt::Table>>) {
        self.m().vptr = *vtt;
        *rt::virtual_base::<Self, u8>(self.p(), -3).cast::<Ptr<rt::Table>>().m() = *vtt.add(5);
        self.p().cast::<ostream>().flush();
        self.p().cast::<ofstream>().destroy_base(vtt.add(1));
    }
}

pub unsafe fn print_source_position_as_json(out: Ptr<ostream>, as_json: Ptr<SourcePositionAsJSON>) -> Ptr<ostream> {
    as_json.sp.print_json(out);
    out
}

pub unsafe fn print_node_origin_as_json(out: Ptr<ostream>, as_json: Ptr<NodeOriginAsJSON>) -> Ptr<ostream> {
    as_json.no.print_json(out);
    out
}

pub unsafe fn json_print_bytecode_source(
    os: Ptr<ostream>,
    source_id: i32,
    mut function_name: UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
    bytecode_array: DirectHandle<BytecodeArray>,
    feedback_vector: Tagged<FeedbackVector>,
) {
    let _function_name = rt::guard(function_name.p());
    print_str(print_str(os, c"\"".p()).shl_i32(source_id), c"\" : {".p());
    print_str(os, c"\"sourceId\": ".p()).shl_i32(source_id);
    print_str(print_str(print_str(os, c", \"functionName\": \"".p()), function_name.get()), c"\"".p());
    print_str(os, c", \"bytecodeSource\": ".p());
    bytecode_array.print_json(os);
    print_str(os, c", \"feedbackVector\": \"".p());
    if !feedback_vector.base.is_null() {
        rt::object!(stream = stringstream::construct());
        print_with_os(feedback_vector.base.base, stream.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast());
        rt::object!(newlines_re = regex::construct_with_c_str(c"\n+".p(), ECMA_SCRIPT));
        rt::object!(string, t = stream.str());
        rt::object!(string, t_2 = regex_replace(t, newlines_re, c"\\n".p(), MATCH_DEFAULT));
        print_string(os, t_2);
    }
    print_str(os, c"\"}".p());
}

pub unsafe fn json_print_function_source(
    os: Ptr<ostream>,
    source_id: i32,
    mut function_name: UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>,
    script: DirectHandle<Script>,
    isolate: Ptr<Isolate>,
    shared: DirectHandle<SharedFunctionInfo>,
    with_key: bool,
) {
    let _function_name = rt::guard(function_name.p());
    if with_key {
        print_str(print_str(os, c"\"".p()).shl_i32(source_id), c"\" : ".p());
    }
    print_str(os, c"{ ".p());
    print_str(os, c"\"sourceId\": ".p()).shl_i32(source_id);
    print_str(print_str(print_str(os, c", \"functionName\": \"".p()), function_name.get()), c"\" ".p());
    let mut start: i32 = 0;
    let mut end: i32 = 0;
    if !script.is_null() && !is_undefined(script.deref().base) && !shared.is_null() {
        let source_name = script.name();
        print_str(os, c", \"sourceName\": \"".p());
        if is_string(source_name) {
            rt::object!(escaped_name = ostringstream::construct());
            print_str(
                escaped_name.cast(),
                rt::scoped(cast::<String, Object, _, Tagged<String>>(source_name).to_c_string(Ptr::null())).0.get(),
            );
            print_json_escaped(os, Ptr::to(&mut rt::scoped(JSONEscaped::from_ostringstream(escaped_name)).0));
        }
        print_str(os, c"\"".p());
        start = shared.start_position();
        end = shared.end_position();
        print_str(os, c", \"sourceText\": \"".p());
        if !is_undefined(script.source().base) {
            let no_gc = DisallowGarbageCollection::new();
            let len = shared.end_position().wrapping_sub(start);
            let source = SubStringRange::new(
                cast::<String, Union<String, Undefined>, _, _>(script.source()),
                no_gc.p(),
                start,
                len,
            );
            rt::local!(SubStringRangeIterator, mut begin = source.begin());
            rt::local!(SubStringRangeIterator, mut end_2 = source.end());
            while begin.ne(end_2.p()) {
                let c = begin.deref();
                print_as_escaped_uc16_for_json(os, Ptr::to(&mut AsEscapedUC16ForJSON::new(c)));
                begin.inc();
            }
        } else if shared.has_wasm_exported_function_data(IsolateForSandbox::from_isolate(isolate)) {
            let function_data = shared.wasm_exported_function_data();
            let native_module = function_data.instance_data().native_module();
            let module = native_module.module();
            rt::object!(str_ = ostringstream::construct());
            disassemble_function(
                module,
                function_data.function_index(),
                native_module.wire_bytes(),
                native_module.get_names_provider(),
                str_.cast(),
            );
            print_json_escaped(os, Ptr::to(&mut rt::scoped(JSONEscaped::from_ostringstream(str_)).0));
        }
        print_str(os, c"\"".p());
    } else {
        print_str(os, c", \"sourceName\": \"\"".p());
        print_str(os, c", \"sourceText\": \"\"".p());
    }
    print_str(os, c", \"startPosition\": ".p()).shl_i32(start);
    print_str(os, c", \"endPosition\": ".p()).shl_i32(end);
    print_str(os, c"}".p());
}

impl SourceIdAssigner {
    pub unsafe fn get_id_for(&self, shared: Handle_2<SharedFunctionInfo>) -> i32 {
        let mut i: u32 = 0;
        while (i as usize) < self.printed.size() {
            if self.printed.at_mut(i as usize).base.is_identical_to_handle_base(shared.base) {
                self.source_ids.push_back_move(i as i32);
                return i as i32;
            }
            i = i.wrapping_add(1);
        }
        let source_id = self.printed.size() as i32;
        self.printed.push_back_copy(shared);
        self.source_ids.push_back_copy(source_id);
        source_id
    }
}

pub unsafe fn json_print_inlined_function_info(
    os: Ptr<ostream>,
    source_id: i32,
    inlining_id: i32,
    h: Ptr<InlinedFunctionHolder>,
) {
    print_str(print_str(os, c"\"".p()).shl_i32(inlining_id), c"\" : ".p());
    print_str(os, c"{ \"inliningId\" : ".p()).shl_i32(inlining_id);
    print_str(os, c", \"sourceId\" : ".p()).shl_i32(source_id);
    let position = h.position.position;
    if position.is_known() {
        print_source_position_as_json(
            print_str(os, c", \"inliningPosition\" : ".p()),
            Ptr::to(&mut as_json(position.p())),
        );
    }
    print_str(os, c"}".p());
}

pub unsafe fn json_print_all_bytecode_sources(
    os: Ptr<ostream>,
    info: Ptr<OptimizedCompilationInfo>,
    isolate: Ptr<Isolate>,
) {
    print_str(os, c"\"bytecodeSources\" : {".p());
    json_print_bytecode_source(
        os,
        -1,
        info.shared_info().debug_name_c_str(),
        DirectHandle::from_handle(info.bytecode_array()),
        info.closure().feedback_vector(),
    );
    let inlined = info.inlined_functions();
    rt::scoped!(SourceIdAssigner, id_assigner = SourceIdAssigner::new(info.inlined_functions().size()));
    let mut id: u32 = 0;
    while (id as usize) < inlined.size() {
        'next: {
            let shared_info = inlined.index(id as usize).shared_info;
            if shared_info.has_wasm_function_data(IsolateForSandbox::from_isolate(isolate)) {
                break 'next;
            }
            print_str(os, c", ".p());
            let source_id = id_assigner.get_id_for(shared_info);
            // TODO(nicohartmann): We could print some feedback for the inlined
            // functions, too.
            json_print_bytecode_source(
                os,
                source_id,
                shared_info.debug_name_c_str(),
                DirectHandle::from_handle(inlined.index(id as usize).bytecode_array),
                Tagged::new(),
            );
        }
        id = id.wrapping_add(1);
    }
    print_str(os, c"}".p());
}

pub unsafe fn json_print_all_source_with_positions(
    os: Ptr<ostream>,
    info: Ptr<OptimizedCompilationInfo>,
    isolate: Ptr<Isolate>,
) {
    print_str(os, c"\"sources\" : {".p());
    let script: DirectHandle<Script> =
        if info.shared_info().base.is_null() || info.shared_info().script().base.eq(TaggedObject::new().base) {
            <DirectHandle<Script>>::new()
        } else {
            direct_handle_tagged::<Script, _, Handle_2<Script>>(
                cast::<Script, HeapObject, _, Tagged<Script>>(info.shared_info().script()),
                isolate,
            )
        };
    json_print_function_source(
        os,
        -1,
        if info.shared_info().base.is_null() {
            let p = rt::operator_new_array(size_of::<[i8; 1]>()).cast::<i8>();
            *p.m() = 0;
            UniquePtrArray::<DefaultDeleteArray<[i8; 0]>, i8>::with_ptr(p)
        } else {
            info.shared_info().debug_name_c_str()
        },
        script,
        isolate,
        DirectHandle::from_handle(info.shared_info()),
        true,
    );
    let inlined = info.inlined_functions();
    rt::scoped!(SourceIdAssigner, id_assigner = SourceIdAssigner::new(info.inlined_functions().size()));
    let mut id: u32 = 0;
    while (id as usize) < inlined.size() {
        print_str(os, c", ".p());
        let shared = inlined.index(id as usize).shared_info;
        let source_id = id_assigner.get_id_for(shared);
        json_print_function_source(
            os,
            source_id,
            shared.debug_name_c_str(),
            direct_handle_tagged(cast::<Script, HeapObject, _, Tagged<Script>>(shared.script()), isolate),
            isolate,
            DirectHandle::from_handle(shared),
            true,
        );
        id = id.wrapping_add(1);
    }
    print_str(os, c"}, ".p());
    print_str(os, c"\"inlinings\" : {".p());
    let mut need_comma = false;
    let mut id: u32 = 0;
    while (id as usize) < inlined.size() {
        if need_comma {
            print_str(os, c", ".p());
        }
        let source_id = id_assigner.get_id_at(id as usize);
        json_print_inlined_function_info(os, source_id, id as i32, inlined.index(id as usize));
        need_comma = true;
        id = id.wrapping_add(1);
    }
    print_str(os, c"}".p());
}

pub unsafe fn json_print_all_source_with_positions_wasm(
    os: Ptr<ostream>,
    module: Ptr<WasmModule>,
    wire_bytes: Ptr<WireBytesStorage>,
    positions: Vector<WasmInliningPosition>,
) {
    // Filter out duplicate sources. (A single wasm function might be inlined more
    // than once.)
    // function id
    rt::scoped!(vector<i32, allocator<i32>>, sources = vector::<i32, allocator<i32>>::new());
    // function id
    // source index
    rt::scoped!(UnorderedMapUsizeI32, source_map = UnorderedMapUsizeI32::new());
    for mut pos in rt::values(positions.begin(), positions.end()) {
        let inserted = source_map
            .emplace::<Ptr<i32>, usize, usize>(pos.inlinee_func_index.p(), Ptr::to(&mut sources.size()))
            .second;
        if inserted {
            // The function wasn't inlined yet. Add a new entry to the sources.
            // The hashmap stores the index to the entry in the source map.
            sources.push_back_copy(pos.inlinee_func_index);
        }
        // Don't do anything if it was already inserted.
    }
    // Print inlining sources.
    print_str(os, c"\"sources\": {".p());
    let mut i: usize = 0;
    while i < sources.size() {
        {
            if i != 0 {
                print_str(os, c", ".p());
            }
            let function_id = *sources.index_mut(i);
            let fct = module.functions.index(function_id as usize);
            print_str(
                print_str(
                    print_str(print_i8(os, b'"' as i8).shl_usize(i), c"\": {\"sourceId\": ".p()).shl_usize(i),
                    c", \"functionName\": \"".p(),
                )
                .shl_u32(fct.func_index),
                c"\", \"sourceName\": \"\", \"sourceText\": \"".p(),
            );
            let mut module_bytes = Vector::<u8>::with_data(Ptr::null(), 0);
            let maybe_wire_bytes = wire_bytes.get_module_bytes();
            if maybe_wire_bytes.to_bool_2() {
                module_bytes = maybe_wire_bytes.arrow_mut_2().module_bytes();
            }
            rt::object!(wasm_str = ostringstream::construct());
            disassemble_function_u8(
                module,
                function_id,
                wire_bytes.get_code(fct.code),
                module_bytes,
                fct.code.offset(),
                wasm_str.cast(),
                Ptr::null(),
            );
            print_str(
                print_json_escaped(os, Ptr::to(&mut rt::scoped(JSONEscaped::from_ostringstream(wasm_str)).0)),
                c"\"}".p(),
            );
        }
        i += 1;
    }
    print_str(os, c"},\n".p());
    // Print inlining mappings.
    // This maps the inlining position to the deduplicated source in the sources
    // object generated above.
    print_str(os, c"\"inlinings\": {".p());
    let mut i: usize = 0;
    while i < positions.size() {
        if i != 0 {
            print_str(os, c", ".p());
        }
        // DCHECK(source_map.contains(positions[i].inlinee_func_index));
        let source_id = source_map.find_mut_2(positions.index(i).inlinee_func_index.p()).second;
        let inlining_pos = positions.index(i).caller_pos;
        print_str(
            print_source_position_as_json(
                print_str(
                    print_str(
                        print_str(print_i8(os, b'"' as i8).shl_usize(i), c"\": {\"inliningId\": ".p()).shl_usize(i),
                        c", \"sourceId\": ".p(),
                    )
                    .shl_usize(source_id),
                    c", \"inliningPosition\": ".p(),
                ),
                Ptr::to(&mut as_json(inlining_pos.p())),
            ),
            c"}".p(),
        );
        i += 1;
    }
}

pub unsafe fn get_visualizer_log_file_name(
    info: Ptr<OptimizedCompilationInfo>,
    optional_base_dir: Ptr<i8>,
    phase: Ptr<i8>,
    suffix: Ptr<i8>,
) -> UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8> {
    let mut filename = array::<i8, 256> { __elems: [0; 256] };
    rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, debug_name = info.get_debug_name());
    let file_prefix = V8_FLAGS.trace_turbo_file_prefix.value();
    let mut optimization_id: i32 = if info.is_optimizing() { info.optimization_id() } else { 0 };
    if rt::strlen(debug_name.get()) > 0 {
        if strcmp(debug_name.get().raw(), c"WasmJSFastApiCall".as_ptr()) == 0 {
            // Don't clobber one wrapper's output with another's.
            *FAST_CALL_WRAPPERS_COUNT.p().m() = (*FAST_CALL_WRAPPERS_COUNT.p()).wrapping_add(1);
            optimization_id = *FAST_CALL_WRAPPERS_COUNT.p();
        }
        snprintf(
            span::from_array_mut(filename.p()),
            c"%s-%s-%i".p(),
            rt::va!(file_prefix, debug_name.get(), optimization_id),
        );
    } else if info.has_shared_info() {
        snprintf(
            span::from_array_mut(filename.p()),
            c"%s-%p-%i".p(),
            rt::va!(file_prefix, Ptr::new(info.shared_info().address() as *mut rt::c_void), optimization_id),
        );
    } else {
        snprintf(span::from_array_mut(filename.p()), c"%s-none-%i".p(), rt::va!(file_prefix, optimization_id));
    }
    let mut source_file = array::<i8, 256> { __elems: [0; 256] };
    let mut source_available = false;
    if V8_FLAGS.trace_file_names.to_value()
        && info.has_shared_info()
        && is_script_heap_object(info.shared_info().script())
    {
        let source_name = cast::<Script, HeapObject, _, Tagged<Script>>(info.shared_info().script()).name();
        if is_string(source_name) {
            let str_ = cast::<String, Object, _, Tagged<String>>(source_name);
            if str_.length() > 0 {
                snprintf(
                    span::from_array_mut(source_file.p()),
                    c"%s".p(),
                    rt::va!(rt::scoped(str_.to_c_string(Ptr::null())).0.get()),
                );
                replace(
                    source_file.begin_mut(),
                    source_file.begin_mut().add(source_file.size_2() as isize),
                    Ptr::to(&mut (b'/' as i8)),
                    Ptr::to(&mut (b'_' as i8)),
                );
                source_available = true;
            }
        }
    }
    replace(
        filename.begin_mut(),
        filename.begin_mut().add(filename.size_2() as isize),
        Ptr::to(&mut (b'/' as i8)),
        Ptr::to(&mut (b'_' as i8)),
    );
    replace(
        filename.begin_mut(),
        filename.begin_mut().add(filename.size_2() as isize),
        Ptr::to(&mut (b' ' as i8)),
        Ptr::to(&mut (b'_' as i8)),
    );
    replace(
        filename.begin_mut(),
        filename.begin_mut().add(filename.size_2() as isize),
        Ptr::to(&mut (b':' as i8)),
        Ptr::to(&mut (b'-' as i8)),
    );
    rt::local!(base_dir, array<i8, 256>);
    if !optional_base_dir.is_null() {
        snprintf(
            span::from_array_mut(base_dir),
            c"%s%c".p(),
            rt::va!(optional_base_dir, OS::directory_separator() as i32),
        );
    } else {
        *base_dir.index_mut(0).m() = 0;
    }
    rt::local!(full_filename, array<i8, 256>);
    if phase.is_null() && !source_available {
        snprintf(
            span::from_array_mut(full_filename),
            c"%s%s.%s".p(),
            rt::va!(base_dir.data_mut(), filename.data_mut(), suffix),
        );
    } else if !phase.is_null() && !source_available {
        snprintf(
            span::from_array_mut(full_filename),
            c"%s%s-%s.%s".p(),
            rt::va!(base_dir.data_mut(), filename.data_mut(), phase, suffix),
        );
    } else if phase.is_null() && source_available {
        snprintf(
            span::from_array_mut(full_filename),
            c"%s%s_%s.%s".p(),
            rt::va!(base_dir.data_mut(), filename.data_mut(), source_file.data_mut(), suffix),
        );
    } else {
        snprintf(
            span::from_array_mut(full_filename),
            c"%s%s_%s-%s.%s".p(),
            rt::va!(base_dir.data_mut(), filename.data_mut(), source_file.data_mut(), phase, suffix),
        );
    }
    let buffer = rt::operator_new_array(full_filename.size_2().wrapping_add(1) * size_of::<i8>()).cast::<i8>();
    rt::memcpy_inline(
        buffer.cast::<rt::c_void>(),
        full_filename.data_mut().cast::<rt::c_void>(),
        full_filename.size_2(),
    );
    *buffer.add(full_filename.size_2()).m() = 0;
    UniquePtrArray::with_ptr(buffer)
}

/// Don't clobber one wrapper's output with another's.
pub static FAST_CALL_WRAPPERS_COUNT: rt::Global<i32> = rt::Global::new(0);

pub unsafe fn safe_id(node: Ptr<Node>) -> i32 { (if node.is_null() { u32::MAX } else { node.id() }) as i32 }

pub unsafe fn safe_mnemonic(node: Ptr<Node>) -> Ptr<i8> {
    if node.is_null() { c"null".p() } else { node.op().mnemonic() }
}

impl JSONGraphWriter {
    pub unsafe fn construct(
        &self,
        os: Ptr<ostream>,
        graph: Ptr<TFGraph>,
        positions: Ptr<SourcePositionTable>,
        origins: Ptr<NodeOriginTable>,
    ) {
        self.m().vptr = Ptr::new(rt::table!(JSON_GRAPH_WRITER_VTABLE));
        self.m().os = os;
        self.m().zone = Ptr::null();
        self.m().graph = graph;
        self.m().positions = positions;
        self.m().origins = origins;
        self.m().first_node = true;
        self.m().first_edge = true;
    }

    pub unsafe fn print_phase(&self, phase_name: Ptr<i8>) {
        print_str(
            print_str(print_str(self.os, c"{\"name\":\"".p()), phase_name),
            c"\",\"type\":\"graph\",\"data\":".p(),
        );
        self.print();
        print_str(self.os, c"},\n".p());
    }

    pub unsafe fn print(&self) {
        rt::object!(allocator = AccountingAllocator::construct());
        rt::object!(tmp_zone = Zone::construct(allocator, c"Print".p()));
        self.m().zone = tmp_zone;
        rt::local!(all = AllNodes::construct(self.zone, self.graph, false));
        rt::local!(live = AllNodes::construct(self.zone, self.graph, true));
        print_str(self.os, c"{\n\"nodes\":[".p());
        for node in rt::values(all.reachable.begin_mut(), all.reachable.end_mut()) {
            self.print_node(node, live.is_live(node));
        }
        print_str(self.os, c"\n".p());
        print_str(self.os, c"],\n\"edges\":[".p());
        for node in rt::values(all.reachable.begin_mut(), all.reachable.end_mut()) {
            self.print_edges(node);
        }
        print_str(self.os, c"\n".p());
        print_str(self.os, c"]}".p());
        self.m().zone = Ptr::null();
    }

    pub unsafe fn print_node(&self, node: Ptr<Node>, is_live: bool) {
        if self.first_node {
            self.m().first_node = false;
        } else {
            print_str(self.os, c",\n".p());
        }
        rt::object!(label = ostringstream::construct());
        rt::object!(title = ostringstream::construct());
        rt::object!(properties = ostringstream::construct());
        node.op().print_to(label.cast(), PrintVerbosity::Silent);
        node.op().print_to(title.cast(), PrintVerbosity::Verbose);
        node.op().print_props_to(properties.cast());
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
                                                    print_str(self.os, c"{\"id\":".p()).shl_i32(safe_id(node)),
                                                    c",\"label\":\"".p(),
                                                ),
                                                Ptr::to(&mut rt::scoped(JSONEscaped::from_ostringstream(label)).0),
                                            ),
                                            c"\"".p(),
                                        ),
                                        c",\"title\":\"".p(),
                                    ),
                                    Ptr::to(&mut rt::scoped(JSONEscaped::from_ostringstream(title)).0),
                                ),
                                c"\"".p(),
                            ),
                            c",\"live\": ".p(),
                        ),
                        if is_live { c"true".p() } else { c"false".p() },
                    ),
                    c",\"properties\":\"".p(),
                ),
                Ptr::to(&mut rt::scoped(JSONEscaped::from_ostringstream(properties)).0),
            ),
            c"\"".p(),
        );
        let opcode = node.opcode();
        if IrOpcode::is_phi_opcode(opcode) {
            print_str(
                print_str(self.os, c",\"rankInputs\":[0,".p()).shl_i32(NodeProperties::first_control_index(node)),
                c"]".p(),
            );
            print_str(
                print_str(self.os, c",\"rankWithInput\":[".p()).shl_i32(NodeProperties::first_control_index(node)),
                c"]".p(),
            );
        } else if matches!(opcode, IrOpcodeValue::IfTrue | IrOpcodeValue::IfFalse | IrOpcodeValue::Loop) {
            print_str(
                print_str(self.os, c",\"rankInputs\":[".p()).shl_i32(NodeProperties::first_control_index(node)),
                c"]".p(),
            );
        }
        if matches!(opcode, IrOpcodeValue::Branch) {
            print_str(self.os, c",\"rankInputs\":[0]".p());
        }
        if !self.positions.is_null() {
            let position = self.positions.get_source_position(node);
            if position.is_known() {
                print_source_position_as_json(
                    print_str(self.os, c", \"sourcePosition\" : ".p()),
                    Ptr::to(&mut as_json(position.p())),
                );
            }
        }
        if !self.origins.is_null() {
            let origin = self.origins.get_node_origin(node);
            if origin.is_known() {
                print_node_origin_as_json(
                    print_str(self.os, c", \"origin\" : ".p()),
                    Ptr::to(&mut as_json_node_origin(origin.p())),
                );
            }
        }
        print_str(print_str(print_str(self.os, c",\"opcode\":\"".p()), IrOpcode::mnemonic(node.opcode())), c"\"".p());
        print_str(
            print_str(self.os, c",\"control\":".p()),
            if NodeProperties::is_control(node) { c"true".p() } else { c"false".p() },
        );
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(
                            print_str(
                                print_str(self.os, c",\"opinfo\":\"".p()).shl_i32(node.op().value_input_count()),
                                c" v ".p(),
                            )
                            .shl_i32(node.op().effect_input_count()),
                            c" eff ".p(),
                        )
                        .shl_i32(node.op().control_input_count()),
                        c" ctrl in, ".p(),
                    )
                    .shl_i32(node.op().value_output_count()),
                    c" v ".p(),
                )
                .shl_i32(node.op().effect_output_count()),
                c" eff ".p(),
            )
            .shl_i32(node.op().control_output_count()),
            c" ctrl out\"".p(),
        );
        let type_opt = self.dyn_get_type(node);
        if type_opt.to_bool() {
            rt::object!(type_out = ostringstream::construct());
            type_opt.arrow_mut().print_to(type_out.cast());
            print_str(
                print_json_escaped(
                    print_str(self.os, c",\"type\":\"".p()),
                    Ptr::to(&mut rt::scoped(JSONEscaped::from_ostringstream(type_out)).0),
                ),
                c"\"".p(),
            );
        }
        print_str(self.os, c"}".p());
    }

    pub unsafe fn print_edges(&self, node: Ptr<Node>) {
        let mut i: i32 = 0;
        while i < node.input_count() {
            'next: {
                let input = node.input_at(i);
                if input.is_null() {
                    break 'next;
                }
                self.print_edge(node, i, input);
            }
            i += 1;
        }
    }

    pub unsafe fn print_edge(&self, from: Ptr<Node>, index: i32, to: Ptr<Node>) {
        if self.first_edge {
            self.m().first_edge = false;
        } else {
            print_str(self.os, c",\n".p());
        }
        let edge_type: Ptr<i8> = if index < NodeProperties::first_value_index(from) {
            c"unknown".p()
        } else if index < NodeProperties::first_context_index(from) {
            c"value".p()
        } else if index < NodeProperties::first_frame_state_index(from) {
            c"context".p()
        } else if index < NodeProperties::first_effect_index(from) {
            c"frame-state".p()
        } else if index < NodeProperties::first_control_index(from) {
            c"effect".p()
        } else {
            c"control".p()
        };
        print_str(
            print_str(
                print_str(
                    print_str(
                        print_str(print_str(self.os, c"{\"source\":".p()).shl_i32(safe_id(to)), c",\"target\":".p())
                            .shl_i32(safe_id(from)),
                        c",\"index\":".p(),
                    )
                    .shl_i32(index),
                    c",\"type\":\"".p(),
                ),
                edge_type,
            ),
            c"\"}".p(),
        );
    }

    pub unsafe fn get_type(&self, node: Ptr<Node>) -> optional_3<Type> {
        if !NodeProperties::is_typed(node) {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        optional_3::from_value(NodeProperties::get_type(node))
    }
}

pub unsafe fn print_graph_as_json(os: Ptr<ostream>, ad: Ptr<GraphAsJSON>) -> Ptr<ostream> {
    rt::local!(writer = JSONGraphWriter::construct(os, ad.graph, ad.positions, ad.origins));
    writer.print();
    os
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<GraphAsJSON>>: op_shl(os: Self, ad: Ptr<GraphAsJSON>) -> Self = print_graph_as_json);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphC1Visualizer {
    pub os: Ptr<ostream>,
    pub indent: i32,
    pub zone: Ptr<Zone>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GraphC1VisualizerTag {
    pub visualizer: Ptr<GraphC1Visualizer>,
    pub name: Ptr<i8>,
}

impl GraphC1VisualizerTag {
    #[inline]
    pub unsafe fn new(visualizer: Ptr<GraphC1Visualizer>, name: Ptr<i8>) -> Self {
        let this = Self { visualizer, name };
        visualizer.print_indent();
        print_str(print_str(print_str(this.visualizer.os, c"begin_".p()), name), c"\n".p());
        visualizer.m().indent = visualizer.indent.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.visualizer.m().indent = self.visualizer.indent.wrapping_sub(1);
        self.visualizer.print_indent();
        print_str(print_str(print_str(self.visualizer.os, c"end_".p()), self.name), c"\n".p());
        rt::dcheck!(0 <= self.visualizer.indent);
    }
}

impl rt::Destroy for GraphC1VisualizerTag {
    #[inline(always)]
    unsafe fn destroy(this: *mut GraphC1VisualizerTag) { GraphC1VisualizerTag::destroy(&*this) }
}

impl GraphC1Visualizer {
    pub unsafe fn print_indent(&self) {
        let mut i: i32 = 0;
        while i < self.indent {
            print_str(self.os, c"  ".p());
            i += 1;
        }
    }

    pub unsafe fn construct(&self, os: Ptr<ostream>, zone: Ptr<Zone>) {
        self.m().os = os;
        self.m().indent = 0;
        self.m().zone = zone;
    }

    pub unsafe fn print_string_property(&self, name: Ptr<i8>, value: Ptr<i8>) {
        self.print_indent();
        print_str(print_str(print_str(print_str(self.os, name), c" \"".p()), value), c"\"\n".p());
    }

    pub unsafe fn print_long_property(&self, name: Ptr<i8>, value: isize) {
        self.print_indent();
        print_str(print_str(print_str(self.os, name), c" ".p()).shl_i32((value / 1000) as i32), c"\n".p());
    }

    pub unsafe fn print_block_property(&self, name: Ptr<i8>, rpo_number: i32) {
        self.print_indent();
        print_str(print_str(print_str(self.os, name), c" \"B".p()).shl_i32(rpo_number), c"\"\n".p());
    }

    pub unsafe fn print_int_property(&self, name: Ptr<i8>, value: i32) {
        self.print_indent();
        print_str(print_str(print_str(self.os, name), c" ".p()).shl_i32(value), c"\n".p());
    }

    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn print_compilation(&self, info: Ptr<OptimizedCompilationInfo>) {
        let _tag = rt::scoped(GraphC1VisualizerTag::new(self.p(), c"compilation".p()));
        rt::scoped!(UniquePtrArray<DefaultDeleteArray<[i8; 0]>, i8>, name = info.get_debug_name());
        if info.is_optimizing() {
            self.print_string_property(c"name".p(), name.get());
            self.print_indent();
            print_str(
                print_str(print_str(print_str(self.os, c"method \"".p()), name.get()), c":".p())
                    .shl_i32(info.optimization_id()),
                c"\"\n".p(),
            );
        } else {
            self.print_string_property(c"name".p(), name.get());
            self.print_string_property(c"method".p(), c"stub".p());
        }
        self.print_long_property(c"date".p(), V8::get_current_platform().current_clock_time_milliseconds());
    }

    pub unsafe fn print_node_id(&self, n: Ptr<Node>) { print_str(self.os, c"n".p()).shl_i32(safe_id(n)); }

    pub unsafe fn print_node(&self, n: Ptr<Node>) {
        self.print_node_id(n);
        print_str(print_operator(print_str(self.os, c" ".p()), n.op()), c" ".p());
        self.print_inputs(n);
    }

    pub unsafe fn print_inputs_const_iterator(&self, i: Ptr<InputsConstIterator>, mut count: i32, prefix: Ptr<i8>) {
        if count > 0 {
            print_str(self.os, prefix);
        }
        while count > 0 {
            print_str(self.os, c" ".p());
            self.print_node_id((*i).deref());
            i.inc();
            count -= 1;
        }
    }

    pub unsafe fn print_inputs(&self, node: Ptr<Node>) {
        let mut i = node.inputs().begin();
        self.print_inputs_const_iterator(i.p(), node.op().value_input_count(), c" ".p());
        self.print_inputs_const_iterator(i.p(), OperatorProperties::get_context_input_count(node.op()), c" Ctx:".p());
        self.print_inputs_const_iterator(
            i.p(),
            OperatorProperties::get_frame_state_input_count(node.op()),
            c" FS:".p(),
        );
        self.print_inputs_const_iterator(i.p(), node.op().effect_input_count(), c" Eff:".p());
        self.print_inputs_const_iterator(i.p(), node.op().control_input_count(), c" Ctrl:".p());
    }

    pub unsafe fn print_type(&self, node: Ptr<Node>) {
        if NodeProperties::is_typed(node) {
            let type_ = NodeProperties::get_type(node);
            print_type(print_str(self.os, c" type:".p()), type_);
        }
    }

    pub unsafe fn print_schedule(
        &self,
        phase: Ptr<i8>,
        schedule: Ptr<Schedule>,
        positions: Ptr<SourcePositionTable>,
        instructions: Ptr<InstructionSequence>,
    ) {
        let _tag = rt::scoped(GraphC1VisualizerTag::new(self.p(), c"cfg".p()));
        self.print_string_property(c"name".p(), phase);
        let rpo = schedule.rpo_order();
        let mut i: usize = 0;
        while i < rpo.size() {
            {
                let current = *rpo.index(i);
                let _block_tag = rt::scoped(GraphC1VisualizerTag::new(self.p(), c"block".p()));
                self.print_block_property(c"name".p(), current.rpo_number());
                self.print_int_property(c"from_bci".p(), -1);
                self.print_int_property(c"to_bci".p(), -1);
                self.print_indent();
                print_str(self.os, c"predecessors".p());
                let range = current.predecessors_mut();
                for predecessor in rt::values(range.begin_mut(), range.end_mut()) {
                    print_str(print_str(self.os, c" \"B".p()).shl_i32(predecessor.rpo_number()), c"\"".p());
                }
                print_str(self.os, c"\n".p());
                self.print_indent();
                print_str(self.os, c"successors".p());
                let range_2 = current.successors_mut();
                for successor in rt::values(range_2.begin_mut(), range_2.end_mut()) {
                    print_str(print_str(self.os, c" \"B".p()).shl_i32(successor.rpo_number()), c"\"".p());
                }
                print_str(self.os, c"\n".p());
                self.print_indent();
                print_str(self.os, c"xhandlers\n".p());
                self.print_indent();
                print_str(self.os, c"flags\n".p());
                if !current.dominator().is_null() {
                    self.print_block_property(c"dominator".p(), current.dominator().rpo_number());
                }
                self.print_int_property(c"loop_depth".p(), current.loop_depth());
                let instruction_block = instructions.instruction_block_at(RpoNumber::from_int(current.rpo_number()));
                if instruction_block.code_start() >= 0 {
                    let first_index = instruction_block.first_instruction_index();
                    let last_index = instruction_block.last_instruction_index();
                    self.print_int_property(
                        c"first_lir_id".p(),
                        LifetimePosition::gap_from_instruction_index(first_index).value(),
                    );
                    self.print_int_property(
                        c"last_lir_id".p(),
                        LifetimePosition::instruction_from_instruction_index(last_index).value(),
                    );
                }
                {
                    let _states_tag = rt::scoped(GraphC1VisualizerTag::new(self.p(), c"states".p()));
                    let _locals_tag = rt::scoped(GraphC1VisualizerTag::new(self.p(), c"locals".p()));
                    let mut total: i32 = 0;
                    let mut it = current.begin_mut();
                    while it != current.end_mut() {
                        if matches!((*it).opcode(), IrOpcodeValue::Phi) {
                            total = total.wrapping_add(1);
                        }
                        it = it.add(1);
                    }
                    self.print_int_property(c"size".p(), total);
                    self.print_string_property(c"method".p(), c"None".p());
                    let mut index: i32 = 0;
                    let mut it = current.begin_mut();
                    while it != current.end_mut() {
                        'next: {
                            if !matches!((*it).opcode(), IrOpcodeValue::Phi) {
                                break 'next;
                            }
                            self.print_indent();
                            print_str(self.os.shl_i32(index), c" ".p());
                            self.print_node_id(*it);
                            print_str(self.os, c" [".p());
                            self.print_inputs(*it);
                            print_str(self.os, c"]\n".p());
                            index = index.wrapping_add(1);
                        }
                        it = it.add(1);
                    }
                }
                {
                    let _hir_tag = rt::scoped(GraphC1VisualizerTag::new(self.p(), c"HIR".p()));
                    let mut it = current.begin_mut();
                    while it != current.end_mut() {
                        'next: {
                            let node = *it;
                            if matches!(node.opcode(), IrOpcodeValue::Phi) {
                                break 'next;
                            }
                            let uses = node.use_count();
                            self.print_indent();
                            print_str(print_str(self.os, c"0 ".p()).shl_i32(uses), c" ".p());
                            self.print_node(node);
                            if V8_FLAGS.trace_turbo_types.to_value() {
                                print_str(self.os, c" ".p());
                                self.print_type(node);
                            }
                            if !positions.is_null() {
                                let position = positions.get_source_position(node);
                                if position.is_known() {
                                    print_str(self.os, c" pos:".p());
                                    if position.is_inlined() {
                                        print_str(
                                            print_str(self.os, c"inlining(".p()).shl_i32(position.inlining_id()),
                                            c"),".p(),
                                        );
                                    }
                                    self.os.shl_i32(position.script_offset());
                                }
                            }
                            print_str(self.os, c" <|@\n".p());
                        }
                        it = it.add(1);
                    }
                    let control = current.control();
                    if !matches!(control, BasicBlockControl::None) {
                        self.print_indent();
                        print_str(self.os, c"0 0 ".p());
                        if !current.control_input().is_null() {
                            self.print_node(current.control_input());
                        } else {
                            print_str(self.os.shl_i32(-1 - current.rpo_number()), c" Goto".p());
                        }
                        print_str(self.os, c" ->".p());
                        let range_3 = current.successors_mut();
                        for successor in rt::values(range_3.begin_mut(), range_3.end_mut()) {
                            print_str(self.os, c" B".p()).shl_i32(successor.rpo_number());
                        }
                        if V8_FLAGS.trace_turbo_types.to_value() && !current.control_input().is_null() {
                            print_str(self.os, c" ".p());
                            self.print_type(current.control_input());
                        }
                        print_str(self.os, c" <|@\n".p());
                    }
                }
                if !instructions.is_null() {
                    let _lir_tag = rt::scoped(GraphC1VisualizerTag::new(self.p(), c"LIR".p()));
                    let mut j = instruction_block.first_instruction_index();
                    while j <= instruction_block.last_instruction_index() {
                        self.print_indent();
                        print_str(
                            print_instruction(print_str(self.os.shl_i32(j), c" ".p()), instructions.instruction_at(j)),
                            c" <|@\n".p(),
                        );
                        j = j.wrapping_add(1);
                    }
                }
            }
            i += 1;
        }
    }

    pub unsafe fn print_live_ranges(&self, phase: Ptr<i8>, data: Ptr<RegisterAllocationData>) {
        let _tag = rt::scoped(GraphC1VisualizerTag::new(self.p(), c"intervals".p()));
        self.print_string_property(c"name".p(), phase);
        let range_2 = data.fixed_double_live_ranges();
        for at_1 in rt::each(range_2.begin(), range_2.end()) {
            let range = *at_1;
            self.print_live_range_chain(range, c"fixed".p());
        }
        let range_3 = data.fixed_live_ranges();
        for at_2 in rt::each(range_3.begin(), range_3.end()) {
            let range = *at_2;
            self.print_live_range_chain(range, c"fixed".p());
        }
        let range_4 = data.live_ranges();
        for at_3 in rt::each(range_4.begin(), range_4.end()) {
            let range = *at_3;
            self.print_live_range_chain(range, c"object".p());
        }
    }

    pub unsafe fn print_live_range_chain(&self, range: Ptr<TopLevelLiveRange>, type_: Ptr<i8>) {
        if range.is_null() || range.is_empty() {
            return;
        }
        let vreg = range.vreg();
        let mut child = range.cast::<LiveRange>();
        while !child.is_null() {
            self.print_live_range(child, type_, vreg);
            child = child.next();
        }
    }

    pub unsafe fn print_live_range(&self, range: Ptr<LiveRange>, type_: Ptr<i8>, vreg: i32) {
        if !range.is_null() && !range.is_empty() {
            self.print_indent();
            print_str(
                print_str(print_str(self.os.shl_i32(vreg), c":".p()).shl_i32(range.relative_id()), c" ".p()),
                type_,
            );
            if range.has_register_assigned() {
                let op = AllocatedOperand::cast_instruction_operand(Ptr::to(&mut range.get_assigned_operand()));
                if op.is_register() {
                    print_str(
                        print_register(
                            print_str(self.os, c" \"".p()),
                            RegisterBase::from_code(op.register_code() as i8),
                        ),
                        c"\"".p(),
                    );
                } else if op.is_double_register() {
                    print_str(
                        print_xmm_register(
                            print_str(self.os, c" \"".p()),
                            RegisterBase::from_code(op.register_code() as i8),
                        ),
                        c"\"".p(),
                    );
                } else if op.is_float_register() {
                    print_str(
                        print_xmm_register(
                            print_str(self.os, c" \"".p()),
                            RegisterBase::from_code(op.register_code() as i8),
                        ),
                        c"\"".p(),
                    );
                } else if op.is_simd256_register() {
                    print_str(
                        print_ymm_register(print_str(self.os, c" \"".p()), YMMRegister::from_code(op.register_code())),
                        c"\"".p(),
                    );
                } else {
                    rt::dcheck!(InstructionOperand::is_simd128_register(&op));
                    print_str(
                        print_xmm_register(
                            print_str(self.os, c" \"".p()),
                            RegisterBase::from_code(op.register_code() as i8),
                        ),
                        c"\"".p(),
                    );
                }
            } else if range.spilled() {
                let top = range.top_level();
                let mut index: i32 = -1;
                if top.has_spill_range() {
                    index = MAX_INT; // This hasn't been set yet.
                } else if top.get_spill_operand().is_constant() {
                    print_str(
                        print_str(self.os, c" \"const(nostack):".p())
                            .shl_i32(ConstantOperand::cast_mut(top.get_spill_operand()).virtual_register()),
                        c"\"".p(),
                    );
                } else {
                    index = AllocatedOperand::cast_mut(top.get_spill_operand()).index();
                    if is_floating_point(top.representation()) {
                        print_str(print_str(self.os, c" \"fp_stack:".p()).shl_i32(index), c"\"".p());
                    } else {
                        print_str(print_str(self.os, c" \"stack:".p()).shl_i32(index), c"\"".p());
                    }
                }
            }
            let parent = range.top_level();
            print_str(print_str(self.os, c" ".p()).shl_i32(parent.vreg()), c":".p()).shl_i32(parent.relative_id());
            // TODO(herhut) Find something useful to print for the hint field
            if !parent.get_bundle().is_null() {
                print_str(self.os, c" B".p()).shl_i32(parent.get_bundle().id());
            } else {
                print_str(self.os, c" unknown".p());
            }
            let range_2 = range.intervals();
            for interval in rt::each(range_2.begin(), range_2.end()) {
                print_str(
                    print_str(print_str(self.os, c" [".p()).shl_i32(interval.start().value()), c", ".p())
                        .shl_i32(interval.end().value()),
                    c"[".p(),
                );
            }
            let range_3 = range.positions();
            for at_2 in rt::each(range_3.begin(), range_3.end()) {
                let pos = *at_2;
                if pos.register_is_beneficial() || FlagValues::TRACE_ALL_USES.to_value() {
                    print_str(print_str(self.os, c" ".p()).shl_i32(pos.pos().value()), c" M".p());
                }
            }
            print_str(self.os, c" \"\"\n".p());
        }
    }
}

pub unsafe fn print_as_c1_v_compilation(os: Ptr<ostream>, ac: Ptr<AsC1VCompilation>) -> Ptr<ostream> {
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(tmp_zone = Zone::construct(allocator, c"operator<<".p()));
    {
        rt::local!(t = GraphC1Visualizer::construct(os, tmp_zone));
        t.print_compilation(ac.info);
    }
    os
}

pub unsafe fn print_as_c1_v(os: Ptr<ostream>, ac: Ptr<AsC1V>) -> Ptr<ostream> {
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(tmp_zone = Zone::construct(allocator, c"operator<<".p()));
    {
        rt::local!(t = GraphC1Visualizer::construct(os, tmp_zone));
        t.print_schedule(ac.phase, ac.schedule, ac.positions, ac.instructions);
    }
    os
}

pub unsafe fn print_as_c1_v_register_allocation_data(
    os: Ptr<ostream>,
    ac: Ptr<AsC1VRegisterAllocationData>,
) -> Ptr<ostream> {
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(tmp_zone = Zone::construct(allocator, c"operator<<".p()));
    {
        rt::local!(t = GraphC1Visualizer::construct(os, tmp_zone));
        t.print_live_ranges(ac.phase, ac.data);
    }
    os
}

pub const UNVISITED: i32 = 0;

pub const ON_STACK: i32 = 1;

pub const VISITED: i32 = 2;

pub unsafe fn print_as_rpo(os: Ptr<ostream>, ar: Ptr<AsRPO>) -> Ptr<ostream> {
    rt::object!(allocator = AccountingAllocator::construct());
    rt::object!(local_zone = Zone::construct(allocator, c"operator<<".p()));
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

    let state = ZoneVector::with_size_and_def(ar.graph.node_count(), UNVISITED as u8, local_zone);
    rt::scoped!(ZoneStack<Ptr<Node>>, stack = ZoneStack::<Ptr<Node>>::new(local_zone));
    stack.push(Ptr::to(&mut ar.graph.end()));
    *state.index_mut(ar.graph.end().id() as usize).m() = ON_STACK as u8;
    while !stack.empty() {
        let n = *stack.top_mut();
        let mut pop = true;
        let range = n.inputs();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            if *state.index_mut(i.id() as usize) as i32 == UNVISITED {
                *state.index_mut(i.id() as usize).m() = ON_STACK as u8;
                stack.push_copy(i.p());
                pop = false;
                break;
            }
            begin.inc();
        }
        if pop {
            *state.index_mut(n.id() as usize).m() = VISITED as u8;
            stack.pop::<64>();
            print_str(print_operator(print_str(print_str(os, c"#".p()).shl_u32(n.id()), c":".p()), n.op()), c"(".p());
            // Print the inputs.
            let mut j: i32 = 0;
            let range_2 = n.inputs();
            let begin_2 = range_2.begin();
            let end_2 = range_2.end();
            while begin_2.ne(end_2) {
                let i = begin_2.deref();
                let is = j > 0;
                j = j.wrapping_add(1);
                if is {
                    print_str(os, c", ".p());
                }
                print_str(print_str(print_str(os, c"#".p()).shl_i32(safe_id(i)), c":".p()), safe_mnemonic(i));
                begin_2.inc();
            }
            print_str(os, c")".p());
            // Print the node type, if any.
            if NodeProperties::is_typed(n) {
                print_str(print_type(print_str(os, c"  [Type: ".p()), NodeProperties::get_type(n)), c"]".p());
            }
            os.shl(Some(endl_plain));
        }
    }
    os
}

rt::forward!(Ptr<ostream> as OpShl<Ptr<AsRPO>>: op_shl(os: Self, ar: Ptr<AsRPO>) -> Self = print_as_rpo);

pub unsafe fn print_indent(os: Ptr<ostream>, indent: i32) {
    print_str(os, c"     ".p());
    for _ in 0..indent {
        print_str(os, c". ".p());
    }
}

pub unsafe fn print_scheduled_node(os: Ptr<ostream>, indent: i32, n: Ptr<Node>) {
    print_indent(os, indent);
    print_str(print_operator(print_str(print_str(os, c"#".p()).shl_u32(n.id()), c":".p()), n.op()), c"(".p());
    // Print the inputs.
    let mut j: i32 = 0;
    let range = n.inputs();
    let begin = range.begin();
    let end = range.end();
    while begin.ne(end) {
        let i = begin.deref();
        let is = j > 0;
        j = j.wrapping_add(1);
        if is {
            print_str(os, c", ".p());
        }
        print_str(print_str(print_str(os, c"#".p()).shl_i32(safe_id(i)), c":".p()), safe_mnemonic(i));
        begin.inc();
    }
    print_str(os, c")".p());
    // Print the node type, if any.
    if NodeProperties::is_typed(n) {
        print_str(print_type(print_str(os, c"  [Type: ".p()), NodeProperties::get_type(n)), c"]".p());
    }
}

pub unsafe fn print_scheduled_graph(os: Ptr<ostream>, schedule: Ptr<Schedule>) {
    let rpo = schedule.rpo_order();
    let mut i: usize = 0;
    while i < rpo.size() {
        let current = *rpo.index(i);
        let indent = current.loop_depth();
        print_str(print_str(os, c"  + Block B".p()).shl_i32(current.rpo_number()), c" (pred:".p());
        let range = current.predecessors_mut();
        for predecessor in rt::values(range.begin_mut(), range.end_mut()) {
            print_str(os, c" B".p()).shl_i32(predecessor.rpo_number());
        }
        if current.is_loop_header() {
            print_str(os, c", loop until B".p()).shl_i32(current.loop_end().rpo_number());
        } else if !current.loop_header().is_null() {
            print_str(os, c", in loop B".p()).shl_i32(current.loop_header().rpo_number());
        }
        print_str(os, c")".p()).shl(Some(endl_plain));
        let mut it = current.begin_mut();
        while it != current.end_mut() {
            let node = *it;
            print_scheduled_node(os, indent, node);
            os.shl(Some(endl_plain));
            it = it.add(1);
        }
        if current.successor_count() > 0 {
            if !current.control_input().is_null() {
                print_scheduled_node(os, indent, current.control_input());
            } else {
                print_indent(os, indent);
                print_str(os, c"Goto".p());
            }
            print_str(os, c" ->".p());
            let mut is_first = true;
            let range_2 = current.successors_mut();
            for successor in rt::values(range_2.begin_mut(), range_2.end_mut()) {
                if is_first {
                    is_first = false;
                } else {
                    print_str(os, c",".p());
                }
                print_str(os, c" B".p()).shl_i32(successor.rpo_number());
            }
            os.shl(Some(endl_plain));
            // DCHECK_NULL(current->control_input());
        }
        i += 1;
    }
}

pub unsafe fn print_live_range_as_json(os: Ptr<ostream>, live_range_json: Ptr<LiveRangeAsJSON>) -> Ptr<ostream> {
    let range = live_range_json.range;
    print_str(print_str(os, c"{\"id\":".p()).shl_i32(range.relative_id()), c",\"type\":".p());
    if range.has_register_assigned() {
        let op = range.get_assigned_operand();
        print_instruction_operand_as_json(
            print_str(os, c"\"assigned\",\"op\":".p()),
            Ptr::to(&mut InstructionOperandAsJSON { op: op.p(), code: live_range_json.code }),
        );
    } else if range.spilled() && !range.top_level().has_no_spill_type() {
        let top = range.top_level();
        if top.has_spill_operand() {
            print_instruction_operand_as_json(
                print_str(os, c"\"assigned\",\"op\":".p()),
                Ptr::to(&mut InstructionOperandAsJSON { op: top.get_spill_operand(), code: live_range_json.code }),
            );
        } else {
            let index = top.get_spill_range().assigned_slot();
            print_str(os, c"\"spilled\",\"op\":".p());
            if is_floating_point(top.representation()) {
                print_str(print_str(os, c"\"fp_stack:".p()).shl_i32(index), c"\"".p());
            } else {
                print_str(print_str(os, c"\"stack:".p()).shl_i32(index), c"\"".p());
            }
        }
    } else {
        print_str(os, c"\"none\"".p());
    }
    print_str(os, c",\"intervals\":[".p());
    let mut first = true;
    let range_2 = range.intervals();
    for interval in rt::each(range_2.begin(), range_2.end()) {
        if first {
            first = false;
        } else {
            print_str(os, c",".p());
        }
        print_str(
            print_str(print_str(os, c"[".p()).shl_i32(interval.start().value()), c",".p())
                .shl_i32(interval.end().value()),
            c"]".p(),
        );
    }
    print_str(os, c"],\"uses\":[".p());
    first = true;
    let range_3 = range.positions();
    for at_2 in rt::each(range_3.begin(), range_3.end()) {
        let pos = *at_2;
        if first {
            first = false;
        } else {
            print_str(os, c",".p());
        }
        os.shl_i32(pos.pos().value());
    }
    print_str(os, c"]}".p());
    os
}

pub unsafe fn print_top_level_live_range_as_json(
    os: Ptr<ostream>,
    top_level_live_range_json: Ptr<TopLevelLiveRangeAsJSON>,
) -> Ptr<ostream> {
    let vreg = top_level_live_range_json.range.vreg();
    let mut first = true;
    let mut instruction_range: [i32; 2] = [i32::MAX, -1];
    print_str(
        print_str(os, c"\"".p()).shl_i32(if vreg > 0 { vreg } else { vreg.wrapping_neg() }),
        c"\":{ \"child_ranges\":[".p(),
    );
    let mut child = top_level_live_range_json.range.cast::<LiveRange>();
    while !child.is_null() {
        if !top_level_live_range_json.range.is_empty() {
            if first {
                first = false;
            } else {
                print_str(os, c",".p());
            }
            print_live_range_as_json(
                os,
                Ptr::to(&mut LiveRangeAsJSON { range: child, code: top_level_live_range_json.code }),
            );
            // Record the minimum and maximum positions observed within this
            // TopLevelLiveRange
            let range = child.intervals();
            for interval in rt::each(range.begin(), range.end()) {
                if interval.start().value() < instruction_range[0] {
                    instruction_range[0] = interval.start().value();
                }
                if interval.end().value() > instruction_range[1] {
                    instruction_range[1] = interval.end().value();
                }
            }
        }
        child = child.next();
    }
    print_str(os, c"]".p());
    if top_level_live_range_json.range.is_fixed() {
        print_str(
            print_str(os, c", \"is_deferred\": ".p()),
            if top_level_live_range_json.range.is_deferred_fixed() { c"true".p() } else { c"false".p() },
        );
    }
    print_str(
        print_str(print_str(os, c", \"instruction_range\": [".p()).shl_i32(instruction_range[0]), c",".p())
            .shl_i32(instruction_range[1]),
        c"]}".p(),
    );
    os
}

pub unsafe fn print_top_level_live_ranges(
    os: Ptr<ostream>,
    ranges: Ptr<ZoneVector<Ptr<TopLevelLiveRange>>>,
    code: Ptr<InstructionSequence>,
) {
    let mut first = true;
    print_str(os, c"{".p());
    for at_1 in rt::each(ranges.begin(), ranges.end()) {
        let range = *at_1;
        if !range.is_null() && !range.is_empty() {
            if first {
                first = false;
            } else {
                print_str(os, c",".p());
            }
            print_top_level_live_range_as_json(os, Ptr::to(&mut TopLevelLiveRangeAsJSON { range, code }));
        }
    }
    print_str(os, c"}".p());
}

pub unsafe fn print_register_allocation_data_as_json(
    os: Ptr<ostream>,
    ac: Ptr<RegisterAllocationDataAsJSON>,
) -> Ptr<ostream> {
    print_str(os, c"\"fixed_double_live_ranges\": ".p());
    {
        rt::local!(t = ZoneVector::<Ptr<TopLevelLiveRange>>::construct_copy(ac.data.fixed_double_live_ranges()));
        print_top_level_live_ranges(os, t, ac.code);
    }
    print_str(os, c",\"fixed_live_ranges\": ".p());
    {
        rt::local!(t = ZoneVector::<Ptr<TopLevelLiveRange>>::construct_copy(ac.data.fixed_live_ranges()));
        print_top_level_live_ranges(os, t, ac.code);
    }
    print_str(os, c",\"live_ranges\": ".p());
    {
        rt::local!(t = ZoneVector::<Ptr<TopLevelLiveRange>>::construct_copy(ac.data.live_ranges()));
        print_top_level_live_ranges(os, t, ac.code);
    }
    os
}

pub unsafe fn print_as_scheduled_graph(os: Ptr<ostream>, scheduled: Ptr<AsScheduledGraph>) -> Ptr<ostream> {
    print_scheduled_graph(os, scheduled.schedule);
    os
}

pub unsafe fn print_instruction_operand_as_json(os: Ptr<ostream>, o: Ptr<InstructionOperandAsJSON>) -> Ptr<ostream> {
    let op = o.op;
    let code = o.code;
    print_str(os, c"{".p());
    match op.kind() {
        InstructionOperandKind::UNALLOCATED => 'switch: {
            let unalloc = UnallocatedOperand::cast(op);
            print_str(os, c"\"type\": \"unallocated\", ".p());
            print_str(print_str(os, c"\"text\": \"v".p()).shl_i32(unalloc.virtual_register()), c"\"".p());
            if matches!(unalloc.basic_policy(), BasicPolicy::FIXED_SLOT) {
                print_str(
                    print_str(os, c",\"tooltip\": \"FIXED_SLOT: ".p()).shl_i32(unalloc.fixed_slot_index()),
                    c"\"".p(),
                );
                break 'switch;
            }
            match unalloc.extended_policy() {
                ExtendedPolicy::NONE => {}
                ExtendedPolicy::FIXED_REGISTER => {
                    print_str(
                        print_register(
                            print_str(os, c",\"tooltip\": \"FIXED_REGISTER: ".p()),
                            RegisterBase::from_code(unalloc.fixed_register_index() as i8),
                        ),
                        c"\"".p(),
                    );
                }
                ExtendedPolicy::FIXED_FP_REGISTER => {
                    print_str(
                        print_xmm_register(
                            print_str(os, c",\"tooltip\": \"FIXED_FP_REGISTER: ".p()),
                            RegisterBase::from_code(unalloc.fixed_register_index() as i8),
                        ),
                        c"\"".p(),
                    );
                }
                ExtendedPolicy::MUST_HAVE_REGISTER => {
                    print_str(os, c",\"tooltip\": \"MUST_HAVE_REGISTER\"".p());
                }
                ExtendedPolicy::MUST_HAVE_SLOT => {
                    print_str(os, c",\"tooltip\": \"MUST_HAVE_SLOT\"".p());
                }
                ExtendedPolicy::SAME_AS_INPUT => {
                    print_str(
                        print_str(os, c",\"tooltip\": \"SAME_AS_INPUT: ".p()).shl_i32(unalloc.input_index()),
                        c"\"".p(),
                    );
                }
                ExtendedPolicy::REGISTER_OR_SLOT => {
                    print_str(os, c",\"tooltip\": \"REGISTER_OR_SLOT\"".p());
                }
                ExtendedPolicy::REGISTER_OR_SLOT_OR_CONSTANT => {
                    print_str(os, c",\"tooltip\": \"REGISTER_OR_SLOT_OR_CONSTANT\"".p());
                }
            }
        }
        InstructionOperandKind::CONSTANT => {
            let vreg = ConstantOperand::cast(op).virtual_register();
            print_str(os, c"\"type\": \"constant\", ".p());
            print_str(print_str(os, c"\"text\": \"v".p()).shl_i32(vreg), c"\",".p());
            print_str(os, c"\"tooltip\": \"".p());
            rt::object!(tooltip = stringstream::construct());
            print_constant(
                tooltip.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                Ptr::to(&mut code.get_constant(vreg)),
            );
            {
                rt::object!(string, mut range = tooltip.str());
                for c in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                    print_as_escaped_uc16_for_json(os, Ptr::to(&mut AsEscapedUC16ForJSON::new(*c as u16)));
                }
            }
            print_str(os, c"\"".p());
        }
        InstructionOperandKind::IMMEDIATE => {
            print_str(os, c"\"type\": \"immediate\", ".p());
            let imm = ImmediateOperand::cast(op);
            match imm.type_() {
                ImmediateType::INLINE_INT32 => {
                    print_str(print_str(os, c"\"text\": \"#".p()).shl_i32(imm.inline_int32_value()), c"\"".p());
                }
                ImmediateType::INLINE_INT64 => {
                    print_str(print_str(os, c"\"text\": \"#".p()).shl_isize(imm.inline_int64_value()), c"\"".p());
                }
                ImmediateType::INDEXED_RPO | ImmediateType::INDEXED_IMM => {
                    let index = imm.indexed_value();
                    print_str(print_str(os, c"\"text\": \"imm:".p()).shl_i32(index), c"\",".p());
                    print_str(os, c"\"tooltip\": \"".p());
                    rt::object!(tooltip = stringstream::construct());
                    print_constant(
                        tooltip.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                        Ptr::to(&mut code.get_immediate(imm)),
                    );
                    {
                        rt::object!(string, mut range = tooltip.str());
                        for c in rt::each(range.begin_mut().__i, range.end_mut().__i) {
                            print_as_escaped_uc16_for_json(os, Ptr::to(&mut AsEscapedUC16ForJSON::new(*c as u16)));
                        }
                    }
                    print_str(os, c"\"".p());
                }
            }
        }
        InstructionOperandKind::ALLOCATED => {
            let allocated = LocationOperand::cast(op);
            print_str(os, c"\"type\": \"allocated\", ".p());
            print_str(os, c"\"text\": \"".p());
            if op.is_stack_slot() {
                print_str(os, c"stack:".p()).shl_i32(allocated.index());
            } else if op.is_fp_stack_slot() {
                print_str(os, c"fp_stack:".p()).shl_i32(allocated.index());
            } else if op.is_register() {
                if allocated.register_code() < NUM_REGISTERS as i32 {
                    print_register(os, RegisterBase::from_code(allocated.register_code() as i8));
                } else {
                    print_str(os, RegisterBase::<Register>::get_special_register_name(allocated.register_code()));
                }
            } else if op.is_double_register() {
                print_xmm_register(os, RegisterBase::from_code(allocated.register_code() as i8));
            } else if op.is_float_register() {
                print_xmm_register(os, RegisterBase::from_code(allocated.register_code() as i8));
            } else if op.is_simd256_register() {
                print_ymm_register(os, YMMRegister::from_code(allocated.register_code()));
            } else {
                rt::dcheck!(op.is_simd128_register());
                print_xmm_register(os, RegisterBase::from_code(allocated.register_code() as i8));
            }
            print_str(os, c"\",".p());
            print_str(
                print_str(print_str(os, c"\"tooltip\": \"".p()), machine_repr_to_string(allocated.representation())),
                c"\"".p(),
            );
        }
        InstructionOperandKind::PENDING | InstructionOperandKind::INVALID => {
            unreachable!();
        }
    }
    print_str(os, c"}".p());
    os
}

pub unsafe fn print_instruction_as_json(os: Ptr<ostream>, i_json: Ptr<InstructionAsJSON>) -> Ptr<ostream> {
    let instr = i_json.instr;
    print_str(os, c"{".p());
    print_str(print_str(os, c"\"id\": ".p()).shl_i32(i_json.index), c",".p());
    print_str(
        print_arch_opcode(print_str(os, c"\"opcode\": \"".p()), Ptr::to(&mut ArchOpcodeField::decode(instr.opcode()))),
        c"\",".p(),
    );
    print_str(os, c"\"flags\": \"".p());
    let fm = FlagsModeField::decode(instr.opcode());
    let am = AddressingModeField::decode(instr.opcode());
    if !matches!(am, AddressingMode::Mode_None) {
        print_addressing_mode(print_str(os, c" : ".p()), Ptr::to(&mut AddressingModeField::decode(instr.opcode())));
    }
    if !matches!(fm, FlagsMode::Flags_none) {
        print_flags_condition(
            print_str(print_flags_mode(print_str(os, c" && ".p()), fm.p()), c" if ".p()),
            Ptr::to(&mut FlagsConditionField::decode(instr.opcode())),
        );
    }
    print_str(os, c"\",".p());
    print_str(os, c"\"gaps\": [".p());
    let mut i = GapPosition::FIRST_GAP_POSITION as i32;
    while i <= GapPosition::LAST_GAP_POSITION as i32 {
        'next: {
            if i != GapPosition::FIRST_GAP_POSITION as i32 {
                print_str(os, c",".p());
            }
            print_str(os, c"[".p());
            let pm = *instr.parallel_moves().offset(i as isize);
            if pm.is_null() {
                print_str(os, c"]".p());
                break 'next;
            }
            let mut first = true;
            for move_ in rt::values(pm.begin(), pm.end()) {
                if move_.is_eliminated() {
                    continue;
                }
                if first {
                    first = false;
                } else {
                    print_str(os, c",".p());
                }
                print_str(
                    print_instruction_operand_as_json(
                        print_str(
                            print_instruction_operand_as_json(
                                print_str(os, c"[".p()),
                                Ptr::to(&mut InstructionOperandAsJSON {
                                    op: move_.destination_mut(),
                                    code: i_json.code,
                                }),
                            ),
                            c",".p(),
                        ),
                        Ptr::to(&mut InstructionOperandAsJSON { op: move_.source_mut(), code: i_json.code }),
                    ),
                    c"]".p(),
                );
            }
            print_str(os, c"]".p());
        }
        i += 1;
    }
    print_str(os, c"],".p());
    print_str(os, c"\"outputs\": [".p());
    let mut need_comma = false;
    let mut i: usize = 0;
    while i < instr.output_count() {
        if need_comma {
            print_str(os, c",".p());
        }
        need_comma = true;
        print_instruction_operand_as_json(
            os,
            Ptr::to(&mut InstructionOperandAsJSON { op: instr.output_at(i), code: i_json.code }),
        );
        i += 1;
    }
    print_str(os, c"],".p());
    print_str(os, c"\"inputs\": [".p());
    need_comma = false;
    let mut i: usize = 0;
    while i < instr.input_count() {
        if need_comma {
            print_str(os, c",".p());
        }
        need_comma = true;
        print_instruction_operand_as_json(
            os,
            Ptr::to(&mut InstructionOperandAsJSON { op: instr.input_at(i), code: i_json.code }),
        );
        i += 1;
    }
    print_str(os, c"],".p());
    print_str(os, c"\"temps\": [".p());
    need_comma = false;
    let mut i: usize = 0;
    while i < instr.temp_count() {
        if need_comma {
            print_str(os, c",".p());
        }
        need_comma = true;
        print_instruction_operand_as_json(
            os,
            Ptr::to(&mut InstructionOperandAsJSON { op: instr.temp_at(i), code: i_json.code }),
        );
        i += 1;
    }
    print_str(os, c"]".p());
    print_str(os, c"}".p());
    os
}

pub unsafe fn print_instruction_block_as_json(os: Ptr<ostream>, b: Ptr<InstructionBlockAsJSON>) -> Ptr<ostream> {
    let block = b.block;
    let code = b.code;
    print_str(os, c"{".p());
    print_str(print_rpo_number(print_str(os, c"\"id\": ".p()), Ptr::to(&mut block.rpo_number())), c",".p());
    print_str(print_str(os, c"\"deferred\": ".p()), if block.is_deferred() { c"true".p() } else { c"false".p() });
    print_str(os, c",".p());
    print_str(print_str(os, c"\"loop_header\": ".p()).shl_bool(block.is_loop_header()), c",".p());
    if block.is_loop_header() {
        print_str(print_rpo_number(print_str(os, c"\"loop_end\": ".p()), Ptr::to(&mut block.loop_end())), c",".p());
    }
    print_str(os, c"\"predecessors\": [".p());
    let mut need_comma = false;
    let range = block.predecessors();
    for pred in rt::values(range.begin(), range.end()) {
        if need_comma {
            print_str(os, c",".p());
        }
        need_comma = true;
        os.shl_i32(pred.to_int());
    }
    print_str(os, c"],".p());
    print_str(os, c"\"successors\": [".p());
    need_comma = false;
    let range_2 = block.successors();
    for succ in rt::values(range_2.begin(), range_2.end()) {
        if need_comma {
            print_str(os, c",".p());
        }
        need_comma = true;
        os.shl_i32(succ.to_int());
    }
    print_str(os, c"],".p());
    print_str(os, c"\"phis\": [".p());
    let mut needs_comma = false;
    let mut json_op = InstructionOperandAsJSON { op: Ptr::null(), code };
    let range_3 = block.phis();
    for at_3 in rt::each(range_3.begin(), range_3.end()) {
        let phi = *at_3;
        if needs_comma {
            print_str(os, c",".p());
        }
        needs_comma = true;
        json_op.op = phi.output();
        print_str(print_instruction_operand_as_json(print_str(os, c"{\"output\" : ".p()), json_op.p()), c",".p());
        print_str(os, c"\"operands\": [".p());
        let mut op_needs_comma = false;
        let range_4 = phi.operands();
        for input in rt::values(range_4.begin(), range_4.end()) {
            if op_needs_comma {
                print_str(os, c",".p());
            }
            op_needs_comma = true;
            print_str(print_str(os, c"\"v".p()).shl_i32(input), c"\"".p());
        }
        print_str(os, c"]}".p());
    }
    print_str(os, c"],".p());
    print_str(os, c"\"instructions\": [".p());
    let mut json_instr = InstructionAsJSON { index: -1, instr: Ptr::null(), code };
    need_comma = false;
    let mut j = block.first_instruction_index();
    while j <= block.last_instruction_index() {
        if need_comma {
            print_str(os, c",".p());
        }
        need_comma = true;
        json_instr.index = j;
        json_instr.instr = code.instruction_at(j);
        print_instruction_as_json(os, json_instr.p());
        j = j.wrapping_add(1);
    }
    print_str(os, c"]".p());
    print_str(os, c"}".p());
    os
}

pub unsafe fn print_instruction_sequence_as_json(os: Ptr<ostream>, s: Ptr<InstructionSequenceAsJSON>) -> Ptr<ostream> {
    let code = s.sequence;
    print_str(os, c"[".p());
    let mut need_comma = false;
    let mut i: i32 = 0;
    while i < code.instruction_block_count() {
        if need_comma {
            print_str(os, c",".p());
        }
        need_comma = true;
        print_instruction_block_as_json(
            os,
            Ptr::to(&mut InstructionBlockAsJSON { block: code.instruction_block_at(RpoNumber::from_int(i)), code }),
        );
        i += 1;
    }
    print_str(os, c"]".p());
    os
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/compiler/turbofan_graph_visualizer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;
