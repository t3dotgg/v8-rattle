// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/maglev/maglev-graph-serializer.cc, src/maglev/maglev-graph-serializer.h

use crate::lib::algorithm::replace;
use crate::lib::array::array;
use crate::lib::fstream::{basic_filebuf, basic_ofstream};
use crate::lib::hash_table::{
    HashConstIteratorI32HashNodePtr, HashNodeI32DeoptFrame, HashNodeI32VirtualObject, __hash_iterator,
    eq_hash_const_iterator, ne_hash_const_iterator,
};
use crate::lib::ios::{BasicIosVtable, basic_ios, ios_base};
use crate::lib::memory::{UniquePtrI8Array, allocator};
use crate::lib::ostream::{BasicOstreamVtable, basic_ostream, print_i8, print_str, print_string};
use crate::lib::span::span;
use crate::lib::sstream::{basic_ostringstream, basic_stringstream};
use crate::lib::string::basic_string;
use crate::lib::unordered_map::{
    UnorderedMapBasicBlockNodeBase, UnorderedMapI32DeoptFrame, UnorderedMapI32VirtualObject, UnorderedMapNodeBase,
    __hash_map_iterator, eq,
};
use crate::lib::unordered_set::{UnorderedSetDeoptFrame, UnorderedSetI32EqualTo, UnorderedSetVirtualObject};
use crate::lib::utility::pair;
use crate::lib::vector::{VectorNodeBase, VectorSharedFunctionInfoHandleAllocator};
use crate::src::base::logging::unreachable;
use crate::src::base::platform::platform::OS;
use crate::src::base::string_format::{JSONEscaped, print_json_escaped};
use crate::src::base::strings::sn_print_f;
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::codegen::optimized_compilation_info::InlinedFunctionHolder;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::compiler::bytecode_liveness_map::BytecodeLivenessState;
use crate::src::compiler::heap_refs::{BytecodeArrayRef, SharedFunctionInfoRef};
use crate::src::compiler::turboshaft::turbolev_graph_builder::Call;
use crate::src::copies::lib::fstream::BasicOfstreamVtable;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::interpreter::bytecode_register::Register;
use crate::src::maglev::maglev_basic_block::BasicBlock;
use crate::src::maglev::maglev_code_generator::Call_2;
use crate::src::maglev::maglev_compilation_info::MaglevCompilationInfo;
use crate::src::maglev::maglev_compilation_unit::MaglevCompilationUnit;
use crate::src::maglev::maglev_graph::Graph;
use crate::src::maglev::maglev_graph_labeller::MaglevGraphLabeller;
use crate::src::maglev::maglev_graph_printer::Process;
use crate::src::maglev::maglev_graph_processor::{BlockProcessResult, GraphProcessor, ProcessResult, ProcessingState};
use crate::src::maglev::maglev_interpreter_frame_state::CompactInterpreterFrameState;
use crate::src::maglev::maglev_ir::{
    BuiltinContinuationDeoptFrame, ConstructInvokeStubDeoptFrame, DeoptFrame, DeoptInfo, ExceptionHandlerInfo,
    FrameType, InlinedAllocation, InlinedArgumentsDeoptFrame, InterpretedDeoptFrame, LazyDeoptInfo, Node, NodeBase,
    Opcode, Phi, ValueNode, ValueRepresentation, VirtualObject, VirtualObjectList, VirtualObjectListIterator,
    opcode_to_string,
};
use crate::src::maglev::maglev_phase::{MaglevPhase, phase_name};
use crate::src::objects::bytecode_array::BytecodeArray;
use crate::src::objects::casting::cast;
use crate::src::objects::code::Code;
use crate::src::objects::feedback_vector::FeedbackVector;
use crate::src::objects::heap_object::{HeapObject, is_string};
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
use crate::src::utils::ostreams::{AsEscapedUC16ForJSON, print_as_escaped_uc16_for_json};
use crate::src::utils::utils::print_bytecode_offset;
use crate::src::zone::zone_containers::ZoneVector;
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevGraphAsJSON {
    pub graph: *mut Graph,
}

#[inline]
pub unsafe fn as_json(graph: *mut Graph) -> MaglevGraphAsJSON { MaglevGraphAsJSON { graph } }

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevJsonFile {
    pub vptr: *const rt::Table,
    pub __sb: basic_filebuf,
    pub base: basic_ios,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MaglevJsonFileVtable {
    pub destroy: unsafe extern "C" fn(*mut MaglevJsonFile),
    pub delete: unsafe extern "C" fn(*mut MaglevJsonFile),
}

impl rt::Destroy for MaglevJsonFile {
    #[inline(always)]
    unsafe fn destroy(this: *mut MaglevJsonFile) { MaglevJsonFile::destroy(this) }
}

unsafe extern "C" fn maglev_json_file_vtable_destroy(p0: *mut MaglevJsonFile) { MaglevJsonFile::destroy(p0) }
unsafe extern "C" fn maglev_json_file_vtable_delete(p0: *mut MaglevJsonFile) {
    MaglevJsonFile::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn maglev_json_file_vtable_destroy_2(p0: *mut basic_ios) {
    MaglevJsonFile::destroy((p0 as *mut u8).sub(offset_of!(MaglevJsonFile, base)) as *mut MaglevJsonFile)
}
unsafe extern "C" fn maglev_json_file_vtable_delete_2(p0: *mut basic_ios) {
    MaglevJsonFile::destroy((p0 as *mut u8).sub(offset_of!(MaglevJsonFile, base)) as *mut MaglevJsonFile);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(MaglevJsonFile, base)) as *mut rt::c_void);
}
pub static MAGLEV_JSON_FILE_VTABLE: rt::Const<(
    rt::VTableOf<MaglevJsonFileVtable, 1>,
    rt::VTableOf<BasicIosVtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [offset_of!(MaglevJsonFile, base) as isize],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: MaglevJsonFileVtable {
            destroy: maglev_json_file_vtable_destroy,
            delete: maglev_json_file_vtable_delete,
        },
    },
    rt::VTableOf {
        offsets: [-(offset_of!(MaglevJsonFile, base) as isize)],
        offset_to_top: -(offset_of!(MaglevJsonFile, base) as isize),
        type_info: std::ptr::null(),
        slots: BasicIosVtable { destroy: maglev_json_file_vtable_destroy_2, delete: maglev_json_file_vtable_delete_2 },
    },
));

unsafe extern "C" fn maglev_json_file_vtt_destroy(p0: *mut basic_ofstream) { basic_ofstream::destroy(p0) }
unsafe extern "C" fn maglev_json_file_vtt_delete(p0: *mut basic_ofstream) {
    basic_ofstream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn maglev_json_file_vtt_destroy_2(p0: *mut basic_ios) {
    basic_ofstream::destroy((p0 as *mut u8).sub(offset_of!(basic_ofstream, base)) as *mut basic_ofstream)
}
unsafe extern "C" fn maglev_json_file_vtt_delete_2(p0: *mut basic_ios) {
    basic_ofstream::destroy((p0 as *mut u8).sub(offset_of!(basic_ofstream, base)) as *mut basic_ofstream);
    rt::operator_delete((p0 as *mut u8).sub(offset_of!(basic_ofstream, base)) as *mut rt::c_void);
}
unsafe extern "C" fn maglev_json_file_vtt_destroy_3(p0: *mut basic_ostream) { basic_ostream::destroy(p0) }
unsafe extern "C" fn maglev_json_file_vtt_delete_3(p0: *mut basic_ostream) {
    basic_ostream::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}
unsafe extern "C" fn maglev_json_file_vtt_destroy_4(p0: *mut basic_ios) {
    basic_ostream::destroy((p0 as *mut u8).sub(176) as *mut basic_ostream)
}
unsafe extern "C" fn maglev_json_file_vtt_delete_4(p0: *mut basic_ios) {
    basic_ostream::destroy((p0 as *mut u8).sub(176) as *mut basic_ostream);
    rt::operator_delete((p0 as *mut u8).sub(176) as *mut rt::c_void);
}
static MAGLEV_JSON_FILE_VTT_TABLES: rt::Const<(
    rt::VTableOf<BasicOfstreamVtable, 1>,
    rt::VTableOf<BasicIosVtable, 1>,
    rt::VTableOf<BasicOstreamVtable, 1>,
    rt::VTableOf<BasicIosVtable, 1>,
)> = rt::Const::new((
    rt::VTableOf {
        offsets: [176],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BasicOfstreamVtable { destroy: maglev_json_file_vtt_destroy, delete: maglev_json_file_vtt_delete },
    },
    rt::VTableOf {
        offsets: [-176],
        offset_to_top: -176,
        type_info: std::ptr::null(),
        slots: BasicIosVtable { destroy: maglev_json_file_vtt_destroy_2, delete: maglev_json_file_vtt_delete_2 },
    },
    rt::VTableOf {
        offsets: [176],
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: BasicOstreamVtable { destroy: maglev_json_file_vtt_destroy_3, delete: maglev_json_file_vtt_delete_3 },
    },
    rt::VTableOf {
        offsets: [-176],
        offset_to_top: -176,
        type_info: std::ptr::null(),
        slots: BasicIosVtable { destroy: maglev_json_file_vtt_destroy_4, delete: maglev_json_file_vtt_delete_4 },
    },
));
pub static MAGLEV_JSON_FILE_VTT: rt::Const<[*const rt::Table; 6]> = rt::Const::new([
    &raw const MAGLEV_JSON_FILE_VTABLE.0.0.slots as *const rt::Table,
    &raw const MAGLEV_JSON_FILE_VTT_TABLES.0.0.slots as *const rt::Table,
    &raw const MAGLEV_JSON_FILE_VTT_TABLES.0.2.slots as *const rt::Table,
    &raw const MAGLEV_JSON_FILE_VTT_TABLES.0.3.slots as *const rt::Table,
    &raw const MAGLEV_JSON_FILE_VTT_TABLES.0.1.slots as *const rt::Table,
    &raw const MAGLEV_JSON_FILE_VTABLE.0.1.slots as *const rt::Table,
]);

pub unsafe fn representation_superscript(repr: ValueRepresentation) -> *const i8 {
    match repr {
        ValueRepresentation::Tagged => c"\\u1D40".as_ptr(),
        ValueRepresentation::Int32 => c"\\u1D35".as_ptr(),
        ValueRepresentation::Uint32 => c"\\u1D41".as_ptr(),
        ValueRepresentation::Float64 => c"\\u1DA0".as_ptr(),
        ValueRepresentation::HoleyFloat64 => c"\\u02B0\\u1DA0".as_ptr(),
        ValueRepresentation::IntPtr | ValueRepresentation::RawPtr | ValueRepresentation::None => unreachable!(),
    }
}

pub unsafe fn get_maglev_visualizer_log_file_name(
    info: *mut MaglevCompilationInfo,
    optional_base_dir: *const i8,
    phase: *const i8,
    suffix: *const i8,
) -> UniquePtrI8Array {
    let mut filename = array::<i8, 256> { __elems: [0; 256] };
    rt::object!(
        basic_string<i8>,
        debug_name = <basic_string<i8>>::construct_copy(MaglevCompilationInfo::function_name(info))
    );
    let file_prefix: *const i8 = if MaglevCompilationInfo::is_turbolev(info) {
        (*V8_FLAGS.p()).trace_turbo_file_prefix.value()
    } else {
        (*V8_FLAGS.p()).trace_maglev_file_prefix.value()
    };
    let optimization_id = MaglevCompilationInfo::optimization_id(info);
    if <basic_string<i8>>::length(debug_name) > 0 {
        sn_print_f(
            <span<i8>>::from_array::<array<i8, 256>, 256>(&raw mut filename),
            c"%s-%s-%i".as_ptr(),
            rt::va!(file_prefix, <basic_string<i8>>::c_str(debug_name), optimization_id),
        );
    } else {
        sn_print_f(
            <span<i8>>::from_array::<array<i8, 256>, 256>(&raw mut filename),
            c"%s-none-%i".as_ptr(),
            rt::va!(file_prefix, optimization_id),
        );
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
    if phase.is_null() {
        sn_print_f(
            <span<i8>>::from_array::<array<i8, 256>, 256>(full_filename),
            c"%s%s.%s".as_ptr(),
            rt::va!(array::<i8, 256>::data(base_dir), array::<i8, 256>::data(&raw mut filename), suffix),
        );
    } else {
        sn_print_f(
            <span<i8>>::from_array::<array<i8, 256>, 256>(full_filename),
            c"%s%s-%s.%s".as_ptr(),
            rt::va!(array::<i8, 256>::data(base_dir), array::<i8, 256>::data(&raw mut filename), phase, suffix),
        );
    }
    let buffer = rt::operator_new(size_of::<[i8; 256]>()) as *mut i8;
    rt::memcpy_inline(
        buffer as *mut rt::c_void,
        array::<i8, 256>::data(full_filename) as *const rt::c_void,
        array::<i8, 256>::size_2(full_filename),
    );
    UniquePtrI8Array::with_ptr(buffer)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONMaglevGraphWriter {
    pub deopt_frame_ids: UnorderedMapI32DeoptFrame,
    pub virtual_object_ids: UnorderedMapI32VirtualObject,
    pub printed_deopt_frames: UnorderedSetDeoptFrame,
    pub printed_virtual_objects: UnorderedSetVirtualObject,
    pub exception_sources: UnorderedMapNodeBase,
    pub node_to_block: UnorderedMapBasicBlockNodeBase,
    pub next_virtual_id: i32,
    pub os: *mut basic_ostream,
    pub graph: *mut Graph,
    pub labeller: *mut MaglevGraphLabeller,
}

impl JSONMaglevGraphWriter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UnorderedMapBasicBlockNodeBase::destroy(&raw mut (*this).node_to_block);
        UnorderedMapNodeBase::destroy_2(&raw mut (*this).exception_sources);
        UnorderedSetVirtualObject::destroy(&raw mut (*this).printed_virtual_objects);
        UnorderedSetDeoptFrame::destroy(&raw mut (*this).printed_deopt_frames);
        UnorderedMapI32VirtualObject::destroy(&raw mut (*this).virtual_object_ids);
        UnorderedMapI32DeoptFrame::destroy(&raw mut (*this).deopt_frame_ids);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VirtualIdAssigner {
    pub writer: *mut JSONMaglevGraphWriter,
}

impl VirtualIdAssigner {
    #[inline]
    pub unsafe fn new(writer: *mut JSONMaglevGraphWriter) -> Self { Self { writer } }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process(this: *mut Self, node: *mut NodeBase, state: *const ProcessingState) -> ProcessResult {
        *UnorderedMapBasicBlockNodeBase::index(
            &raw mut (*(*this).writer).node_to_block,
            &raw const node as *const *const NodeBase,
        ) = ProcessingState::block(state);
        JSONMaglevGraphWriter::register_deopt_info((*this).writer, node);
        JSONMaglevGraphWriter::register_exception_info((*this).writer, node, ProcessingState::block(state));
        ProcessResult::Continue
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodePrinter {
    pub writer: *mut JSONMaglevGraphWriter,
    pub first: bool,
}

impl NodePrinter {
    #[inline]
    pub unsafe fn new(writer: *mut JSONMaglevGraphWriter) -> Self { Self { writer, first: true } }

    #[inline]
    pub unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        BlockProcessResult::Continue
    }

    #[inline]
    pub unsafe fn process(this: *mut Self, node: *mut NodeBase, state: *const ProcessingState) -> ProcessResult {
        JSONMaglevGraphWriter::print_node_and_dependencies(
            (*this).writer,
            node,
            ProcessingState::block(state),
            &raw mut (*this).first,
        );
        ProcessResult::Continue
    }
}

impl JSONMaglevGraphWriter {
    #[inline]
    pub unsafe fn construct(this: *mut Self, os: *mut basic_ostream, graph: *mut Graph) {
        (*this).deopt_frame_ids = UnorderedMapI32DeoptFrame::new();
        (*this).virtual_object_ids = UnorderedMapI32VirtualObject::new();
        (*this).printed_deopt_frames = UnorderedSetDeoptFrame::new();
        (*this).printed_virtual_objects = UnorderedSetVirtualObject::new();
        (*this).exception_sources = UnorderedMapNodeBase::new();
        (*this).node_to_block = UnorderedMapBasicBlockNodeBase::new();
        (*this).next_virtual_id = 0;
        (*this).os = os;
        (*this).graph = graph;
        (*this).labeller = Graph::graph_labeller(graph);
    }

    #[inline]
    pub unsafe fn print(this: *mut Self) {
        Self::initialize_virtual_node_ids(this);
        print_str((*this).os, c"{\n\"nodes\":[".as_ptr());
        Self::print_nodes(this);
        print_str((*this).os, c"\n],\n\"edges\":[".as_ptr());
        Self::print_edges(this);
        print_str((*this).os, c"\n],\n\"blocks\":[".as_ptr());
        Self::print_blocks(this);
        print_str((*this).os, c"\n]}".as_ptr());
    }

    #[inline]
    pub unsafe fn print_deopt_frame_and_dependencies(
        this: *mut Self,
        frame: *const DeoptFrame,
        block: *const BasicBlock,
        first: *mut bool,
    ) {
        if frame.is_null() {
            return;
        }
        if ne_hash_const_iterator::<*const DeoptFrame, *const DeoptFrame>(
            UnorderedSetDeoptFrame::find(&raw mut (*this).printed_deopt_frames, &raw const frame),
            UnorderedSetDeoptFrame::end(&raw mut (*this).printed_deopt_frames),
        ) {
            return;
        }
        if !DeoptFrame::parent_const(frame).is_null() {
            Self::print_deopt_frame_and_dependencies(this, DeoptFrame::parent_const(frame), block, first);
        }
        let vos = DeoptFrame::get_virtual_objects(frame);
        let mut begin = vos.begin();
        let end = vos.end();
        while begin.ne(end) {
            let vo = *VirtualObjectListIterator::deref(&raw mut begin);
            Self::print_virtual_object_and_dependencies(this, vo, block, first);
            VirtualObjectListIterator::inc(&raw mut begin);
        }
        let id = *UnorderedMapI32DeoptFrame::index(&raw mut (*this).deopt_frame_ids, &raw const frame);
        Self::print_deopt_frame_node(this, frame, id, block, first);
        UnorderedSetDeoptFrame::insert_x(&raw mut (*this).printed_deopt_frames, &raw const frame);
    }

    #[inline]
    pub unsafe fn print_virtual_object_and_dependencies(
        this: *mut Self,
        vo: *const VirtualObject,
        block: *const BasicBlock,
        first: *mut bool,
    ) {
        if vo.is_null() {
            return;
        }
        if ne_hash_const_iterator::<*const VirtualObject, *const VirtualObject>(
            UnorderedSetVirtualObject::find(&raw mut (*this).printed_virtual_objects, &raw const vo),
            UnorderedSetVirtualObject::end(&raw mut (*this).printed_virtual_objects),
        ) {
            return;
        }
        let mut i: i32 = 0;
        while i < VirtualObject::slot_count(vo) {
            let val = VirtualObject::get_by_index(vo, i as u32);
            if !val.is_null()
                && NodeBase::is::<{ NodeBase::OPCODE_OF_VIRTUAL_OBJECT as u16 }>(&raw const (*val).base.base)
            {
                Self::print_virtual_object_and_dependencies(
                    this,
                    NodeBase::cast::<VirtualObject>(&raw mut (*val).base.base),
                    block,
                    first,
                );
            }
            i += 1;
        }
        let id = *UnorderedMapI32VirtualObject::index(&raw mut (*this).virtual_object_ids, &raw const vo);
        Self::print_virtual_object_node(this, vo, id, block, first);
        UnorderedSetVirtualObject::insert_x(&raw mut (*this).printed_virtual_objects, &raw const vo);
    }

    #[inline]
    pub unsafe fn print_node_and_dependencies(
        this: *mut Self,
        node: *const NodeBase,
        block: *const BasicBlock,
        first: *mut bool,
    ) {
        if NodeBase::properties(node).has_eager_deopt_info() {
            Self::print_deopt_frame_and_dependencies(
                this,
                DeoptInfo::top_frame_const(NodeBase::eager_deopt_info_const(node) as *const DeoptInfo),
                block,
                first,
            );
        }
        if NodeBase::properties(node).can_lazy_deopt() {
            Self::print_deopt_frame_and_dependencies(
                this,
                DeoptInfo::top_frame_const(NodeBase::lazy_deopt_info_const(node) as *const DeoptInfo),
                block,
                first,
            );
        }
        Self::print_node(this, node, block, first);
    }

    #[inline]
    pub unsafe fn print_nodes(this: *mut Self) {
        let mut printer = GraphProcessor::<NodePrinter>::new::<Self>(this);
        GraphProcessor::<NodePrinter>::process_graph(&raw mut printer, (*this).graph);
    }

    #[inline]
    pub unsafe fn print_node(this: *mut Self, node: *const NodeBase, block: *const BasicBlock, first: *mut bool) {
        if !*first {
            print_str((*this).os, c",\n".as_ptr());
        }
        *first = false;
        let id = MaglevGraphLabeller::node_id((*this).labeller, node);
        print_str(basic_ostream::shl_i32(print_str((*this).os, c"{\"id\":".as_ptr()), id), c",".as_ptr());
        if NodeBase::is::<{ NodeBase::OPCODE_OF_PHI as u16 }>(node) {
            let phi = NodeBase::cast_const::<Phi>(node);
            print_str(
                print_str((*this).os, c"\"title\":\"Phi".as_ptr()),
                representation_superscript(ValueNode::value_representation(phi as *const ValueNode)),
            );
            if Phi::is_exception_phi(phi) {
                print_str((*this).os, c"\\u2091".as_ptr());
            }
            print_str((*this).os, c"\",".as_ptr());
        } else {
            print_str(
                print_str(print_str((*this).os, c"\"title\":\"".as_ptr()), opcode_to_string(NodeBase::opcode(node))),
                c"\",".as_ptr(),
            );
        }
        if !block.is_null() {
            print_str(
                basic_ostream::shl_u32(print_str((*this).os, c"\"block_id\":".as_ptr()), BasicBlock::id(block)),
                c",".as_ptr(),
            );
        } else {
            print_str((*this).os, c"\"block_id\":0,".as_ptr());
        }
        if NodeBase::is_control_node(node) || NodeBase::properties(node).can_throw() {
            print_str((*this).os, c"\"control\":true,".as_ptr());
        }
        print_str((*this).os, c"\"op_effects\":\"\"".as_ptr());
        if NodeBase::is::<{ NodeBase::OPCODE_OF_PHI as u16 }>(node) {
            let phi = NodeBase::cast_const::<Phi>(node);
            {
                let mut t = rt::room!(Register);
                rt::temp!(t_2, basic_string<i8>);
                print_str(
                    print_string(print_str((*this).os, c", \"properties\":\"Owner: ".as_ptr()), {
                        Register::to_string(t_2.p(), {
                            t = Phi::owner(phi);
                            &raw const t
                        });
                        t_2.live()
                    }),
                    c"\"".as_ptr(),
                );
            }
        }
        let provenance = MaglevGraphLabeller::get_node_provenance((*this).labeller, node);
        if (*provenance).position.is_known() {
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        basic_ostream::shl_i32(
                            print_str((*this).os, c", \"sourcePosition\":{\"scriptOffset\":".as_ptr()),
                            (*provenance).position.script_offset(),
                        ),
                        c",\"inliningId\":".as_ptr(),
                    ),
                    (*provenance).position.inlining_id(),
                ),
                c"}".as_ptr(),
            );
        }
        print_str((*this).os, c"}".as_ptr());
    }

    #[inline]
    pub unsafe fn print_edges(this: *mut Self) {
        let mut first = true;
        for block in rt::values(Graph::begin((*this).graph), Graph::end((*this).graph)) {
            if BasicBlock::is_dead(block) {
                continue;
            }
            if BasicBlock::has_phi(block) {
                let range = BasicBlock::phis(block);
                let mut begin = <ThreadedListBase<Phi>>::begin(range);
                let end = <ThreadedListBase<Phi>>::end(range);
                while !begin.eq(end) {
                    let phi = *<ThreadedListBaseIterator<Phi>>::deref(&raw mut begin) as *const Phi;
                    Self::print_edges_for_node(this, &raw const (*phi).base.base, block, &raw mut first);
                    <ThreadedListBaseIterator<Phi>>::inc(&raw mut begin);
                }
            }
            let range = BasicBlock::nodes(block);
            for at_3 in rt::each(ZoneVector::<*mut Node>::begin(range), ZoneVector::<*mut Node>::end(range)) {
                let node = *at_3 as *const Node;
                if node.is_null() {
                    continue;
                }
                Self::print_edges_for_node(this, node as *const NodeBase, block, &raw mut first);
            }
            if !BasicBlock::control_node(block).is_null() {
                Self::print_edges_for_node(
                    this,
                    BasicBlock::control_node(block) as *const NodeBase,
                    block,
                    &raw mut first,
                );
            }
        }
        let mut begin = UnorderedMapI32DeoptFrame::begin(&raw mut (*this).deopt_frame_ids);
        let end = UnorderedMapI32DeoptFrame::end(&raw mut (*this).deopt_frame_ids);
        while !eq::<*const DeoptFrame, i32>(begin, end) {
            let parts = begin.deref() as *const pair<*const DeoptFrame, i32>;
            let frame = &raw const (*parts).first;
            let id = &raw const (*parts).second;
            Self::print_edges_for_deopt_frame(this, *frame, *id, &raw mut first);
            __hash_map_iterator::<__hash_iterator<*mut HashNodeI32DeoptFrame>>::inc(&raw mut begin);
        }
        let mut begin_2 = UnorderedMapI32VirtualObject::begin(&raw mut (*this).virtual_object_ids);
        let end_2 = UnorderedMapI32VirtualObject::end(&raw mut (*this).virtual_object_ids);
        while !eq::<*const VirtualObject, i32>(begin_2, end_2) {
            let parts = begin_2.deref() as *const pair<*const VirtualObject, i32>;
            let vo = &raw const (*parts).first;
            let id = &raw const (*parts).second;
            Self::print_edges_for_virtual_object(this, *vo, *id, &raw mut first);
            __hash_map_iterator::<__hash_iterator<*mut HashNodeI32VirtualObject>>::inc(&raw mut begin_2);
        }
    }

    #[inline]
    pub unsafe fn print_edges_for_node(
        this: *mut Self,
        node: *const NodeBase,
        block: *const BasicBlock,
        first: *mut bool,
    ) {
        let target_id = MaglevGraphLabeller::node_id((*this).labeller, node);
        let mut i: i32 = 0;
        while i < NodeBase::input_count(node) {
            let input = NodeBase::input_node_const(node, i);
            let source_id = MaglevGraphLabeller::node_id((*this).labeller, &raw const (*input).base.base);
            if !*first {
                print_str((*this).os, c",\n".as_ptr());
            }
            *first = false;
            print_str(
                basic_ostream::shl_i32(print_str((*this).os, c"{\"source\":".as_ptr()), source_id),
                c",".as_ptr(),
            );
            print_str(basic_ostream::shl_i32(print_str((*this).os, c"\"target\":".as_ptr()), target_id), c",".as_ptr());
            print_str((*this).os, c"\"type\":\"value\"}".as_ptr());
            i += 1;
        }
        if NodeBase::is::<{ NodeBase::OPCODE_OF_PHI as u16 }>(node) {
            let phi = NodeBase::cast_const::<Phi>(node);
            if Phi::is_exception_phi(phi) {
                let it = UnorderedMapNodeBase::find_ptr(&raw mut (*this).exception_sources, &raw const block);
                if !eq::<*const BasicBlock, VectorNodeBase>(
                    it,
                    UnorderedMapNodeBase::end(&raw mut (*this).exception_sources),
                ) {
                    rt::scoped!(UnorderedSetI32EqualTo, printed_sources = UnorderedSetI32EqualTo::new());
                    let range = &raw mut (*it.arrow()).second;
                    for source in rt::values(VectorNodeBase::begin(range).__i, VectorNodeBase::end(range).__i) {
                        let mut value_source: *const NodeBase = std::ptr::null::<NodeBase>();
                        if Phi::owner(phi).eq(Register::virtual_accumulator()) {
                            if matches!(NodeBase::opcode(source), Opcode::Throw) {
                                value_source = &raw const (*NodeBase::input_node_const(source, 0)).base.base;
                            } else {
                                value_source = source;
                            }
                        } else if NodeBase::properties(source).can_lazy_deopt() {
                            let handler_info = NodeBase::exception_handler_info_const(source);
                            let non_const_source = source as *mut NodeBase;
                            let lazy_frame = LazyDeoptInfo::get_frame_for_exception_handler(
                                NodeBase::lazy_deopt_info(non_const_source),
                                handler_info,
                            );
                            value_source = &raw const (*CompactInterpreterFrameState::get_value_of(
                                InterpretedDeoptFrame::frame_state(lazy_frame),
                                Phi::owner(phi),
                                InterpretedDeoptFrame::unit(lazy_frame),
                            ))
                            .base
                            .base;
                        }
                        if !value_source.is_null() {
                            let source_id = MaglevGraphLabeller::node_id((*this).labeller, value_source);
                            if source_id >= 0
                                && eq_hash_const_iterator::<i32, i32>(
                                    UnorderedSetI32EqualTo::find(&raw mut printed_sources, &raw const source_id),
                                    UnorderedSetI32EqualTo::end(&raw mut printed_sources),
                                )
                            {
                                Self::print_virtual_edge(this, source_id, target_id, c"value".as_ptr(), first);
                                UnorderedSetI32EqualTo::insert_x(&raw mut printed_sources, &raw const source_id);
                            }
                        }
                    }
                }
            }
        }
        if NodeBase::properties(node).has_eager_deopt_info() {
            let frame_id = *UnorderedMapI32DeoptFrame::index_move(
                &raw mut (*this).deopt_frame_ids,
                &mut DeoptInfo::top_frame_const(NodeBase::eager_deopt_info_const(node) as *const DeoptInfo),
            );
            Self::print_virtual_edge(this, frame_id, target_id, c"frame-state".as_ptr(), first);
        }
        if NodeBase::properties(node).can_lazy_deopt() {
            let frame_id = *UnorderedMapI32DeoptFrame::index_move(
                &raw mut (*this).deopt_frame_ids,
                &mut DeoptInfo::top_frame_const(NodeBase::lazy_deopt_info_const(node) as *const DeoptInfo),
            );
            Self::print_virtual_edge(this, frame_id, target_id, c"frame-state".as_ptr(), first);
        }
        if NodeBase::properties(node).can_throw() {
            let info = NodeBase::exception_handler_info_const(node);
            if ExceptionHandlerInfo::has_exception_handler(info) && !ExceptionHandlerInfo::should_lazy_deopt(info) {
                let catch_block = ExceptionHandlerInfo::catch_block(info);
                if !catch_block.is_null() {
                    let catch_target_id = MaglevGraphLabeller::node_id(
                        (*this).labeller,
                        BasicBlock::control_node(catch_block) as *const NodeBase,
                    );
                    Self::print_virtual_edge(this, target_id, catch_target_id, c"control".as_ptr(), first);
                }
            }
        }
    }

    #[inline]
    pub unsafe fn print_blocks(this: *mut Self) {
        let mut first = true;
        for block in rt::values(Graph::begin((*this).graph), Graph::end((*this).graph)) {
            if BasicBlock::is_dead(block) {
                continue;
            }
            if !first {
                print_str((*this).os, c",\n".as_ptr());
            }
            first = false;
            print_str(
                basic_ostream::shl_u32(print_str((*this).os, c"{\"id\":".as_ptr()), BasicBlock::id(block)),
                c",".as_ptr(),
            );
            let mut type_: *const i8 = c"BLOCK".as_ptr();
            if BasicBlock::is_loop(block) {
                type_ = c"LOOP".as_ptr();
            } else if BasicBlock::is_merge_block(block) {
                type_ = c"MERGE".as_ptr();
            }
            print_str(print_str(print_str((*this).os, c"\"type\":\"".as_ptr()), type_), c"\",".as_ptr());
            print_str(
                print_str(
                    print_str((*this).os, c"\"exception\":".as_ptr()),
                    if BasicBlock::is_exception_handler_block(block) { c"true".as_ptr() } else { c"false".as_ptr() },
                ),
                c",".as_ptr(),
            );
            print_str(
                print_str(
                    print_str((*this).os, c"\"deferred\":".as_ptr()),
                    if BasicBlock::is_deferred(block) { c"true".as_ptr() } else { c"false".as_ptr() },
                ),
                c",".as_ptr(),
            );
            print_str((*this).os, c"\"predecessors\":[".as_ptr());
            let mut first_pred = true;
            BasicBlock::for_each_predecessor::<PrintBlocksClosure>(
                block,
                &mut PrintBlocksClosure { first_pred: &raw mut first_pred, this_: this },
            );
            if BasicBlock::is_exception_handler_block(block) {
                let it = UnorderedMapNodeBase::find_ptr(
                    &raw mut (*this).exception_sources,
                    &raw const block as *const *const BasicBlock,
                );
                if !eq::<*const BasicBlock, VectorNodeBase>(
                    it,
                    UnorderedMapNodeBase::end(&raw mut (*this).exception_sources),
                ) {
                    rt::scoped!(UnorderedSetI32EqualTo, pred_ids = UnorderedSetI32EqualTo::new());
                    let range = &raw mut (*it.arrow()).second;
                    for source in rt::values(VectorNodeBase::begin(range).__i, VectorNodeBase::end(range).__i) {
                        let block_it =
                            UnorderedMapBasicBlockNodeBase::find(&raw mut (*this).node_to_block, &raw const source);
                        if !eq::<*const NodeBase, *const BasicBlock>(
                            block_it,
                            UnorderedMapBasicBlockNodeBase::end(&raw mut (*this).node_to_block),
                        ) {
                            UnorderedSetI32EqualTo::insert(
                                &raw mut pred_ids,
                                &mut (BasicBlock::id((*block_it.arrow()).second) as i32),
                            );
                        }
                    }
                    let mut begin = UnorderedSetI32EqualTo::begin(&raw mut pred_ids);
                    let end = UnorderedSetI32EqualTo::end(&raw mut pred_ids);
                    while ne_hash_const_iterator::<i32, i32>(begin, end) {
                        let pred_id = *begin.deref();
                        if !first_pred {
                            print_str((*this).os, c", ".as_ptr());
                        }
                        first_pred = false;
                        basic_ostream::shl_i32((*this).os, pred_id);
                        HashConstIteratorI32HashNodePtr::inc(&raw mut begin);
                    }
                }
            }
            print_str((*this).os, c"]}".as_ptr());
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintBlocksClosure {
    pub first_pred: *mut bool,
    pub this_: *mut JSONMaglevGraphWriter,
}

impl PrintBlocksClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, pred: *mut BasicBlock) {
        if !*(*this).first_pred {
            print_str((*(*this).this_).os, c", ".as_ptr());
        }
        *(*this).first_pred = false;
        basic_ostream::shl_u32((*(*this).this_).os, BasicBlock::id(pred));
    }
}

impl JSONMaglevGraphWriter {
    #[inline]
    pub unsafe fn initialize_virtual_node_ids(this: *mut Self) {
        (*this).next_virtual_id = MaglevGraphLabeller::max_node_id((*this).labeller).wrapping_add(1);
        let mut assigner = GraphProcessor::<VirtualIdAssigner>::new::<Self>(this);
        GraphProcessor::<VirtualIdAssigner>::process_graph(&raw mut assigner, (*this).graph);
    }

    #[inline]
    pub unsafe fn register_exception_info(this: *mut Self, node: *const NodeBase, block: *const BasicBlock) {
        if NodeBase::properties(node).can_throw() {
            let info = NodeBase::exception_handler_info_const(node);
            if ExceptionHandlerInfo::has_exception_handler(info) && !ExceptionHandlerInfo::should_lazy_deopt(info) {
                let catch_block = ExceptionHandlerInfo::catch_block(info);
                if !catch_block.is_null() {
                    VectorNodeBase::push_back(
                        UnorderedMapNodeBase::index_basic_block(
                            &raw mut (*this).exception_sources,
                            &raw const catch_block as *const *const BasicBlock,
                        ),
                        node,
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn register_deopt_info(this: *mut Self, node: *const NodeBase) {
        if NodeBase::properties(node).has_eager_deopt_info() {
            Self::register_deopt_frame(
                this,
                DeoptInfo::top_frame_const(NodeBase::eager_deopt_info_const(node) as *const DeoptInfo),
            );
        }
        if NodeBase::properties(node).can_lazy_deopt() {
            Self::register_deopt_frame(
                this,
                DeoptInfo::top_frame_const(NodeBase::lazy_deopt_info_const(node) as *const DeoptInfo),
            );
        }
    }

    #[inline]
    pub unsafe fn register_deopt_frame(this: *mut Self, frame: *const DeoptFrame) {
        if frame.is_null() {
            return;
        }
        if !eq::<*const DeoptFrame, i32>(
            UnorderedMapI32DeoptFrame::find(&raw mut (*this).deopt_frame_ids, &raw const frame),
            UnorderedMapI32DeoptFrame::end(&raw mut (*this).deopt_frame_ids),
        ) {
            return;
        }
        let v = (*this).next_virtual_id;
        (*this).next_virtual_id = v.wrapping_add(1);
        *UnorderedMapI32DeoptFrame::index(&raw mut (*this).deopt_frame_ids, &raw const frame) = v;
        let vos = DeoptFrame::get_virtual_objects(frame);
        let mut begin = vos.begin();
        let end = vos.end();
        while begin.ne(end) {
            let vo = *VirtualObjectListIterator::deref(&raw mut begin);
            Self::register_virtual_object(this, vo);
            VirtualObjectListIterator::inc(&raw mut begin);
        }
        if !DeoptFrame::parent_const(frame).is_null() {
            Self::register_deopt_frame(this, DeoptFrame::parent_const(frame));
        }
    }

    #[inline]
    pub unsafe fn register_virtual_object(this: *mut Self, vo: *const VirtualObject) {
        if vo.is_null() {
            return;
        }
        if !eq::<*const VirtualObject, i32>(
            UnorderedMapI32VirtualObject::find(&raw mut (*this).virtual_object_ids, &raw const vo),
            UnorderedMapI32VirtualObject::end(&raw mut (*this).virtual_object_ids),
        ) {
            return;
        }
        let v = (*this).next_virtual_id;
        (*this).next_virtual_id = v.wrapping_add(1);
        *UnorderedMapI32VirtualObject::index(&raw mut (*this).virtual_object_ids, &raw const vo) = v;
        let mut i: i32 = 0;
        while i < VirtualObject::slot_count(vo) {
            let val = VirtualObject::get_by_index(vo, i as u32);
            if !val.is_null()
                && NodeBase::is::<{ NodeBase::OPCODE_OF_VIRTUAL_OBJECT as u16 }>(&raw const (*val).base.base)
            {
                Self::register_virtual_object(this, NodeBase::cast::<VirtualObject>(&raw mut (*val).base.base));
            }
            i += 1;
        }
    }

    #[inline]
    pub unsafe fn get_value_node_id(this: *mut Self, mut val: *const ValueNode, vos: *const VirtualObjectList) -> i32 {
        val = ValueNode::unwrap_identities_const(val);
        if NodeBase::is::<{ NodeBase::OPCODE_OF_VIRTUAL_OBJECT as u16 }>(&raw const (*val).base.base) {
            let it = UnorderedMapI32VirtualObject::find(
                &raw mut (*this).virtual_object_ids,
                &NodeBase::cast_const::<VirtualObject>(&raw const (*val).base.base),
            );
            return (*it.arrow()).second;
        }
        if matches!(NodeBase::opcode(&raw const (*val).base.base), Opcode::InlinedAllocation) && !(*vos).is_empty() {
            let alloc_ = NodeBase::cast_const::<InlinedAllocation>(&raw const (*val).base.base);
            if InlinedAllocation::has_been_analysed(alloc_) && InlinedAllocation::has_been_elided(alloc_) {
                let vo = VirtualObjectList::find_allocated_with(vos, alloc_);
                if !vo.is_null() {
                    let it = UnorderedMapI32VirtualObject::find(
                        &raw mut (*this).virtual_object_ids,
                        &raw const vo as *const *const VirtualObject,
                    );
                    return (*it.arrow()).second;
                }
            }
        }
        MaglevGraphLabeller::node_id((*this).labeller, &raw const (*val).base.base)
    }

    #[inline]
    pub unsafe fn print_deopt_frame_node(
        this: *mut Self,
        frame: *const DeoptFrame,
        id: i32,
        block: *const BasicBlock,
        first: *mut bool,
    ) {
        if !*first {
            print_str((*this).os, c",\n".as_ptr());
        }
        *first = false;
        print_str(basic_ostream::shl_i32(print_str((*this).os, c"{\"id\":".as_ptr()), id), c",".as_ptr());
        print_str(
            print_str(
                print_str((*this).os, c"\"title\":\"*".as_ptr()),
                Self::frame_type_to_string(this, DeoptFrame::type_(frame)),
            ),
            c"\",".as_ptr(),
        );
        print_str(
            basic_ostream::shl_u32(print_str((*this).os, c"\"block_id\":".as_ptr()), BasicBlock::id(block)),
            c",".as_ptr(),
        );
        print_str((*this).os, c"\"op_effects\":\"\",".as_ptr());
        print_str((*this).os, c"\"properties\":\"".as_ptr());
        print_str(
            print_str(
                print_str((*this).os, c"Type: ".as_ptr()),
                Self::frame_type_to_string(this, DeoptFrame::type_(frame)),
            ),
            c"\\n".as_ptr(),
        );
        if matches!(DeoptFrame::type_(frame), FrameType::InterpretedFrame) {
            print_str(
                print_bytecode_offset(
                    print_str((*this).os, c"Bytecode offset: ".as_ptr()),
                    InterpretedDeoptFrame::bytecode_position(DeoptFrame::as_interpreted(frame)),
                ),
                c"\\n".as_ptr(),
            );
        }
        print_str(
            print_str(
                print_str((*this).os, c"Func: ".as_ptr()),
                rt::scoped(SharedFunctionInfo::debug_name_c_str(
                    SharedFunctionInfoRef::object(&DeoptFrame::get_shared_function_info(frame)).arrow().arrow(),
                ))
                .0
                .get(),
            ),
            c"\\n".as_ptr(),
        );
        print_str((*this).os, c"\"".as_ptr());
        let pos = DeoptFrame::get_source_position(frame);
        if pos.is_known() {
            print_str(
                basic_ostream::shl_i32(
                    print_str(
                        basic_ostream::shl_i32(
                            print_str((*this).os, c", \"sourcePosition\":{\"scriptOffset\":".as_ptr()),
                            pos.script_offset(),
                        ),
                        c",\"inliningId\":".as_ptr(),
                    ),
                    pos.inlining_id(),
                ),
                c"}".as_ptr(),
            );
        }
        print_str((*this).os, c"}".as_ptr());
    }

    #[inline]
    pub unsafe fn frame_type_to_string(this: *mut Self, type_: FrameType) -> *const i8 {
        match type_ {
            FrameType::InterpretedFrame => c"FrameState".as_ptr(),
            FrameType::InlinedArgumentsFrame => c"InlinedArgumentsFrame".as_ptr(),
            FrameType::ConstructInvokeStubFrame => c"ConstructInvokeStubFrame".as_ptr(),
            FrameType::BuiltinContinuationFrame => c"BuiltinContinuationFrame".as_ptr(),
        }
    }

    #[inline]
    pub unsafe fn print_virtual_object_node(
        this: *mut Self,
        vo: *const VirtualObject,
        id: i32,
        block: *const BasicBlock,
        first: *mut bool,
    ) {
        if !*first {
            print_str((*this).os, c",\n".as_ptr());
        }
        *first = false;
        print_str(basic_ostream::shl_i32(print_str((*this).os, c"{\"id\":".as_ptr()), id), c",".as_ptr());
        print_str(
            basic_ostream::shl_u32(
                print_str((*this).os, c"\"title\":\"*VirtualObject[#".as_ptr()),
                VirtualObject::id(vo),
            ),
            c"]\",".as_ptr(),
        );
        print_str(
            basic_ostream::shl_u32(print_str((*this).os, c"\"block_id\":".as_ptr()), BasicBlock::id(block)),
            c",".as_ptr(),
        );
        print_str((*this).os, c"\"op_effects\":\"\",".as_ptr());
        print_str((*this).os, c"\"properties\":\"".as_ptr());
        print_str(
            basic_ostream::shl_i32(print_str((*this).os, c"Slots: ".as_ptr()), VirtualObject::slot_count(vo)),
            c"\\n".as_ptr(),
        );
        let mut i: i32 = 0;
        while i < VirtualObject::slot_count(vo) {
            let val = VirtualObject::get_by_index(vo, i as u32);
            print_str(basic_ostream::shl_i32(print_str((*this).os, c"  slot ".as_ptr()), i), c": ".as_ptr());
            if !val.is_null() {
                if NodeBase::is::<{ NodeBase::OPCODE_OF_VIRTUAL_OBJECT as u16 }>(&raw const (*val).base.base) {
                    print_str(
                        basic_ostream::shl_u32(
                            print_str((*this).os, c"VirtualObject[#".as_ptr()),
                            VirtualObject::id(NodeBase::cast::<VirtualObject>(&raw mut (*val).base.base)),
                        ),
                        c"]".as_ptr(),
                    );
                } else {
                    basic_ostream::shl_i32(
                        print_str(
                            print_str((*this).os, opcode_to_string(NodeBase::opcode(&raw const (*val).base.base))),
                            c"n".as_ptr(),
                        ),
                        MaglevGraphLabeller::node_id((*this).labeller, &raw const (*val).base.base),
                    );
                }
            } else {
                print_str((*this).os, c"empty".as_ptr());
            }
            print_str((*this).os, c"\\n".as_ptr());
            i += 1;
        }
        print_str((*this).os, c"\"".as_ptr());
        print_str((*this).os, c"}".as_ptr());
    }

    #[inline]
    pub unsafe fn print_virtual_edge(
        this: *mut Self,
        source_id: i32,
        target_id: i32,
        type_: *const i8,
        first: *mut bool,
    ) {
        if !*first {
            print_str((*this).os, c",\n".as_ptr());
        }
        *first = false;
        print_str(basic_ostream::shl_i32(print_str((*this).os, c"{\"source\":".as_ptr()), source_id), c",".as_ptr());
        print_str(basic_ostream::shl_i32(print_str((*this).os, c"\"target\":".as_ptr()), target_id), c",".as_ptr());
        print_str(print_str(print_str((*this).os, c"\"type\":\"".as_ptr()), type_), c"\"}".as_ptr());
    }

    #[inline]
    pub unsafe fn print_edges_for_deopt_frame(
        this: *mut Self,
        frame: *const DeoptFrame,
        mut id: i32,
        mut first: *mut bool,
    ) {
        if !DeoptFrame::parent_const(frame).is_null() {
            let parent_id = *UnorderedMapI32DeoptFrame::index_move(
                &raw mut (*this).deopt_frame_ids,
                &mut DeoptFrame::parent_const(frame),
            );
            Self::print_virtual_edge(this, parent_id, id, c"frame-state".as_ptr(), first);
        }
        let mut vos = DeoptFrame::get_virtual_objects(frame);
        if matches!(DeoptFrame::type_(frame), FrameType::InterpretedFrame) {
            let state = InterpretedDeoptFrame::frame_state(DeoptFrame::as_interpreted(frame));
            let unit = InterpretedDeoptFrame::unit(DeoptFrame::as_interpreted(frame));
            CompactInterpreterFrameState::for_each_parameter::<JSONMaglevGraphWriterPrintEdgesForDeoptFrameClosure>(
                state,
                unit,
                &mut JSONMaglevGraphWriterPrintEdgesForDeoptFrameClosure {
                    this_: this,
                    vos: &raw mut vos,
                    id: &raw mut id,
                    first: &raw mut first,
                },
            );
            CompactInterpreterFrameState::for_each_local::<JSONMaglevGraphWriterPrintEdgesForDeoptFrameClosure_2>(
                state,
                unit,
                &mut JSONMaglevGraphWriterPrintEdgesForDeoptFrameClosure_2 {
                    this_: this,
                    vos: &raw mut vos,
                    id: &raw mut id,
                    first: &raw mut first,
                },
            );
            if BytecodeLivenessState::accumulator_is_live(CompactInterpreterFrameState::liveness(state)) {
                let val = *CompactInterpreterFrameState::accumulator_const(state, unit);
                if !val.is_null() {
                    let val_id = Self::get_value_node_id(this, val, &raw const vos);
                    Self::print_virtual_edge(this, val_id, id, c"frame-state".as_ptr(), first);
                }
            }
            let closure = InterpretedDeoptFrame::closure_const(DeoptFrame::as_interpreted(frame));
            if !closure.is_null() {
                let closure_id = Self::get_value_node_id(this, closure, &raw const vos);
                Self::print_virtual_edge(this, closure_id, id, c"frame-state".as_ptr(), first);
            }
        } else if matches!(DeoptFrame::type_(frame), FrameType::InlinedArgumentsFrame) {
            let closure = InlinedArgumentsDeoptFrame::closure_const(DeoptFrame::as_inlined_arguments(frame));
            if !closure.is_null() {
                let closure_id = Self::get_value_node_id(this, closure, &raw const vos);
                Self::print_virtual_edge(this, closure_id, id, c"frame-state".as_ptr(), first);
            }
            let range = InlinedArgumentsDeoptFrame::arguments(DeoptFrame::as_inlined_arguments(frame));
            for val in rt::values(range.begin(), range.end()) {
                if !val.is_null() {
                    let val_id = Self::get_value_node_id(this, val, &raw const vos);
                    Self::print_virtual_edge(this, val_id, id, c"frame-state".as_ptr(), first);
                }
            }
        } else if matches!(DeoptFrame::type_(frame), FrameType::ConstructInvokeStubFrame) {
            let receiver = ConstructInvokeStubDeoptFrame::receiver_const(DeoptFrame::as_construct_stub(frame));
            if !receiver.is_null() {
                let receiver_id = Self::get_value_node_id(this, receiver, &raw const vos);
                Self::print_virtual_edge(this, receiver_id, id, c"frame-state".as_ptr(), first);
            }
            let context = ConstructInvokeStubDeoptFrame::context_const(DeoptFrame::as_construct_stub(frame));
            if !context.is_null() {
                let context_id = Self::get_value_node_id(this, context, &raw const vos);
                Self::print_virtual_edge(this, context_id, id, c"frame-state".as_ptr(), first);
            }
        } else if matches!(DeoptFrame::type_(frame), FrameType::BuiltinContinuationFrame) {
            let range = BuiltinContinuationDeoptFrame::parameters(DeoptFrame::as_builtin_continuation(frame));
            for val in rt::values(range.begin(), range.end()) {
                if !val.is_null() {
                    let val_id = Self::get_value_node_id(this, val, &raw const vos);
                    Self::print_virtual_edge(this, val_id, id, c"frame-state".as_ptr(), first);
                }
            }
            let context = BuiltinContinuationDeoptFrame::context_const(DeoptFrame::as_builtin_continuation(frame));
            if !context.is_null() {
                let context_id = Self::get_value_node_id(this, context, &raw const vos);
                Self::print_virtual_edge(this, context_id, id, c"frame-state".as_ptr(), first);
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONMaglevGraphWriterPrintEdgesForDeoptFrameClosure {
    pub this_: *mut JSONMaglevGraphWriter,
    pub vos: *mut VirtualObjectList,
    pub id: *mut i32,
    pub first: *mut *mut bool,
}

impl JSONMaglevGraphWriterPrintEdgesForDeoptFrameClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, val: *mut ValueNode, reg: Register) {
        if !val.is_null() {
            let val_id = JSONMaglevGraphWriter::get_value_node_id((*this).this_, val, (*this).vos);
            JSONMaglevGraphWriter::print_virtual_edge(
                (*this).this_,
                val_id,
                *(*this).id,
                c"frame-state".as_ptr(),
                *(*this).first,
            );
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct JSONMaglevGraphWriterPrintEdgesForDeoptFrameClosure_2 {
    pub this_: *mut JSONMaglevGraphWriter,
    pub vos: *mut VirtualObjectList,
    pub id: *mut i32,
    pub first: *mut *mut bool,
}

impl JSONMaglevGraphWriterPrintEdgesForDeoptFrameClosure_2 {
    #[inline]
    pub unsafe fn call(this: *const Self, val: *mut ValueNode, reg: Register) {
        if !val.is_null() {
            let val_id = JSONMaglevGraphWriter::get_value_node_id((*this).this_, val, (*this).vos);
            JSONMaglevGraphWriter::print_virtual_edge(
                (*this).this_,
                val_id,
                *(*this).id,
                c"frame-state".as_ptr(),
                *(*this).first,
            );
        }
    }
}

impl JSONMaglevGraphWriter {
    #[inline]
    pub unsafe fn print_edges_for_virtual_object(this: *mut Self, vo: *const VirtualObject, id: i32, first: *mut bool) {
        let mut i: i32 = 0;
        while i < VirtualObject::slot_count(vo) {
            let val = VirtualObject::get_by_index(vo, i as u32);
            if !val.is_null() {
                let val_id = Self::get_value_node_id(this, val, &VirtualObjectList::new());
                Self::print_virtual_edge(this, val_id, id, c"frame-state".as_ptr(), first);
            }
            i += 1;
        }
    }
}

impl rt::Destroy for JSONMaglevGraphWriter {
    #[inline(always)]
    unsafe fn destroy(this: *mut JSONMaglevGraphWriter) { JSONMaglevGraphWriter::destroy(this) }
}

impl Call_2 for PrintBlocksClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, pred: *mut BasicBlock) { PrintBlocksClosure::call(this, pred) }
}

impl Call<ValueNode> for JSONMaglevGraphWriterPrintEdgesForDeoptFrameClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, val: *mut ValueNode, reg: Register) {
        JSONMaglevGraphWriterPrintEdgesForDeoptFrameClosure::call(this, val, reg)
    }
}

impl Call<ValueNode> for JSONMaglevGraphWriterPrintEdgesForDeoptFrameClosure_2 {
    #[inline(always)]
    unsafe fn call(this: *const Self, val: *mut ValueNode, reg: Register) {
        JSONMaglevGraphWriterPrintEdgesForDeoptFrameClosure_2::call(this, val, reg)
    }
}

pub trait New<T>: Sized {
    unsafe fn new(writer: *mut T) -> Self;
}

impl New<JSONMaglevGraphWriter> for VirtualIdAssigner {
    #[inline(always)]
    unsafe fn new(writer: *mut JSONMaglevGraphWriter) -> Self { VirtualIdAssigner::new(writer) }
}

pub trait PreProcessBasicBlock: Sized {
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult;
}

impl PreProcessBasicBlock for VirtualIdAssigner {
    #[inline(always)]
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        VirtualIdAssigner::pre_process_basic_block(this, block)
    }
}

pub trait PostProcessBasicBlock: Sized {
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult;
}

impl PostProcessBasicBlock for VirtualIdAssigner {
    #[inline(always)]
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        VirtualIdAssigner::post_process_basic_block(this, block)
    }
}

impl Process<NodeBase> for VirtualIdAssigner {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeBase, state: *const ProcessingState) -> ProcessResult {
        VirtualIdAssigner::process(this, node, state)
    }
}

impl New<JSONMaglevGraphWriter> for NodePrinter {
    #[inline(always)]
    unsafe fn new(writer: *mut JSONMaglevGraphWriter) -> Self { NodePrinter::new(writer) }
}

impl PreProcessBasicBlock for NodePrinter {
    #[inline(always)]
    unsafe fn pre_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        NodePrinter::pre_process_basic_block(this, block)
    }
}

impl PostProcessBasicBlock for NodePrinter {
    #[inline(always)]
    unsafe fn post_process_basic_block(this: *mut Self, block: *mut BasicBlock) -> BlockProcessResult {
        NodePrinter::post_process_basic_block(this, block)
    }
}

impl Process<NodeBase> for NodePrinter {
    #[inline(always)]
    unsafe fn process(this: *mut Self, node: *mut NodeBase, state: *const ProcessingState) -> ProcessResult {
        NodePrinter::process(this, node, state)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceIdAssigner {
    pub printed: VectorSharedFunctionInfoHandleAllocator,
}

impl SourceIdAssigner {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorSharedFunctionInfoHandleAllocator::destroy(&raw mut (*this).printed);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, reserve: usize) {
        (*this).printed = VectorSharedFunctionInfoHandleAllocator::new();
        VectorSharedFunctionInfoHandleAllocator::reserve(&raw mut (*this).printed, reserve);
    }

    #[inline]
    pub unsafe fn get_id_for(this: *mut Self, shared: Handle<SharedFunctionInfo>) -> i32 {
        let mut i: u32 = 0;
        while (i as usize) < VectorSharedFunctionInfoHandleAllocator::size(&raw const (*this).printed) {
            if (*VectorSharedFunctionInfoHandleAllocator::at(&raw mut (*this).printed, i as usize))
                .base
                .is_identical_to_handle_base(shared.base)
            {
                return i as i32;
            }
            i = i.wrapping_add(1);
        }
        let source_id = VectorSharedFunctionInfoHandleAllocator::size(&raw const (*this).printed) as i32;
        VectorSharedFunctionInfoHandleAllocator::push_back(&raw mut (*this).printed, shared);
        source_id
    }
}

impl rt::Destroy for SourceIdAssigner {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceIdAssigner) { SourceIdAssigner::destroy(this) }
}

pub unsafe fn json_print_all_source_with_positions(
    os: *mut basic_ostream,
    info: *mut MaglevCompilationInfo,
    graph: *mut Graph,
    isolate: *mut Isolate,
) {
    print_str(os, c"\"sources\" : {".as_ptr());
    let shared_info = SharedFunctionInfoRef::object(&MaglevCompilationUnit::shared_function_info(
        MaglevCompilationInfo::toplevel_compilation_unit(info),
    ));
    let script: DirectHandle<Script> = if shared_info.base.is_null()
        || SharedFunctionInfo::script(shared_info.arrow().arrow()).base.eq(TaggedObject::new().base)
    {
        DirectHandle::<Script>::new()
    } else {
        direct_handle_tagged::<Tagged<Script>, Script>(
            cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(SharedFunctionInfo::script(
                shared_info.arrow().arrow(),
            )),
            isolate,
        )
    };
    json_print_function_source(
        os,
        -1,
        MaglevCompilationInfo::function_name(info),
        script,
        isolate,
        DirectHandle::<SharedFunctionInfo>::from_handle(shared_info),
        true,
    );
    let inlined = Graph::inlined_functions(graph) as *const ZoneVector<InlinedFunctionHolder>;
    rt::object!(
        id_assigner =
            SourceIdAssigner::construct(ZoneVector::<InlinedFunctionHolder>::size(Graph::inlined_functions(graph)))
    );
    let mut id: u32 = 0;
    while (id as usize) < ZoneVector::<InlinedFunctionHolder>::size(inlined) {
        print_str(os, c", ".as_ptr());
        let shared = (*ZoneVector::<InlinedFunctionHolder>::index_const(inlined, id as usize)).shared_info;
        let source_id = SourceIdAssigner::get_id_for(id_assigner, shared);
        {
            rt::temp!(t, UniquePtrI8Array);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t_2.p(),
                (*{
                    *t.p() = SharedFunctionInfo::debug_name_c_str(shared.arrow().arrow());
                    t.live()
                })
                .get(),
                rt::zeroed!(allocator<i8>),
            );
            json_print_function_source(
                os,
                source_id,
                t_2.live(),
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
        }
        id = id.wrapping_add(1);
    }
    print_str(os, c"}".as_ptr());
}

pub unsafe fn json_print_bytecode_source(
    os: *mut basic_ostream,
    source_id: i32,
    function_name: *const basic_string<i8>,
    bytecode_array: DirectHandle<BytecodeArray>,
    feedback_vector: Tagged<FeedbackVector>,
) {
    print_str(basic_ostream::shl_i32(print_str(os, c"\"".as_ptr()), source_id), c"\" : {".as_ptr());
    basic_ostream::shl_i32(print_str(os, c"\"sourceId\": ".as_ptr()), source_id);
    print_str(print_string(print_str(os, c", \"functionName\": \"".as_ptr()), function_name), c"\"".as_ptr());
    print_str(os, c", \"bytecodeSource\": ".as_ptr());
    BytecodeArray::print_json(bytecode_array.arrow().arrow().arrow(), os);
    print_str(os, c", \"feedbackVector\": \"".as_ptr());
    if !feedback_vector.base.is_null() {
        rt::object!(stream = basic_stringstream::construct());
        print_with_os(
            feedback_vector.base.base,
            (stream as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
        );
        let mut s = rt::room!(basic_string<i8>);
        basic_stringstream::str(&raw mut s, stream);
        let _s = rt::guard(&raw mut s);
        for c in rt::values(<basic_string<i8>>::begin(&raw mut s).__i, <basic_string<i8>>::end(&raw mut s).__i) {
            if c as u8 == b'\n' {
                print_str(os, c"\\n".as_ptr());
            } else if c as u8 == b'"' {
                print_str(os, c"\\\"".as_ptr());
            } else if c == 92 {
                print_str(os, c"\\\\".as_ptr());
            } else {
                print_i8(os, c);
            }
        }
    }
    print_str(os, c"\"}".as_ptr());
}

pub unsafe fn json_print_all_bytecode_sources(
    os: *mut basic_ostream,
    info: *mut MaglevCompilationInfo,
    graph: *mut Graph,
    isolate: *mut Isolate,
) {
    print_str(os, c"\"bytecodeSources\" : {".as_ptr());
    let bytecode_array = DirectHandle::<BytecodeArray>::from_handle(BytecodeArrayRef::object(
        &MaglevCompilationUnit::bytecode(MaglevCompilationInfo::toplevel_compilation_unit(info)),
    ));
    let feedback_vector = JSFunction::feedback_vector(MaglevCompilationInfo::toplevel_function(info).arrow().arrow());
    json_print_bytecode_source(os, -1, MaglevCompilationInfo::function_name(info), bytecode_array, feedback_vector);
    let inlined = Graph::inlined_functions(graph) as *const ZoneVector<InlinedFunctionHolder>;
    rt::object!(
        id_assigner =
            SourceIdAssigner::construct(ZoneVector::<InlinedFunctionHolder>::size(Graph::inlined_functions(graph)))
    );
    let mut id: u32 = 0;
    while (id as usize) < ZoneVector::<InlinedFunctionHolder>::size(inlined) {
        let shared = (*ZoneVector::<InlinedFunctionHolder>::index_const(inlined, id as usize)).shared_info;
        print_str(os, c", ".as_ptr());
        let source_id = SourceIdAssigner::get_id_for(id_assigner, shared);
        {
            rt::temp!(t, UniquePtrI8Array);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t_2.p(),
                (*{
                    *t.p() = SharedFunctionInfo::debug_name_c_str(shared.arrow().arrow());
                    t.live()
                })
                .get(),
                rt::zeroed!(allocator<i8>),
            );
            json_print_bytecode_source(
                os,
                source_id,
                t_2.live(),
                DirectHandle::<BytecodeArray>::from_handle(
                    (*ZoneVector::<InlinedFunctionHolder>::index_const(inlined, id as usize)).bytecode_array,
                ),
                <Tagged<FeedbackVector>>::new(),
            );
        }
        id = id.wrapping_add(1);
    }
    print_str(os, c"}".as_ptr());
}

pub unsafe fn json_print_function_source(
    os: *mut basic_ostream,
    source_id: i32,
    function_name: *const basic_string<i8>,
    script: DirectHandle<Script>,
    isolate: *mut Isolate,
    shared: DirectHandle<SharedFunctionInfo>,
    with_key: bool,
) {
    if with_key {
        print_str(basic_ostream::shl_i32(print_str(os, c"\"".as_ptr()), source_id), c"\" : ".as_ptr());
    }
    print_str(os, c"{ ".as_ptr());
    basic_ostream::shl_i32(print_str(os, c"\"sourceId\": ".as_ptr()), source_id);
    print_str(print_string(print_str(os, c", \"functionName\": \"".as_ptr()), function_name), c"\" ".as_ptr());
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

impl MaglevJsonFile {
    pub unsafe fn construct(this: *mut Self, info: *mut MaglevCompilationInfo, mode: u32) {
        basic_ios::construct((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);
        Self::construct_base(this, MAGLEV_JSON_FILE_VTT.p() as *const *const rt::Table, info, mode);
    }

    pub unsafe fn construct_base(
        this: *mut Self,
        vtt: *const *const rt::Table,
        info: *mut MaglevCompilationInfo,
        mode: u32,
    ) {
        basic_ofstream::construct_base_with_s(
            this as *mut basic_ofstream,
            vtt.add(1),
            rt::scoped(get_maglev_visualizer_log_file_name(
                info,
                (*V8_FLAGS.p()).trace_turbo_path.to_str(),
                std::ptr::null::<i8>(),
                c"json".as_ptr(),
            ))
            .0
            .get(),
            mode,
        );
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
    }

    pub unsafe fn destroy(this: *mut Self) {
        Self::destroy_base(this, MAGLEV_JSON_FILE_VTT.p() as *const *const rt::Table);
        basic_ios::destroy((this as *mut u8).add(offset_of!(Self, base)) as *mut basic_ios);
    }

    pub unsafe fn destroy_base(this: *mut Self, vtt: *const *const rt::Table) {
        (*this).vptr = *vtt;
        *(rt::virtual_base::<Self, u8>(this, -3) as *mut *const rt::Table) = *vtt.add(5);
        basic_ostream::flush(this as *mut basic_ostream);
        basic_ofstream::destroy_base(this as *mut basic_ofstream, vtt.add(1));
    }
}

pub unsafe fn print_maglev_graph_as_json_ostream(
    os: *mut basic_ostream,
    ad: *const MaglevGraphAsJSON,
) -> *mut basic_ostream {
    rt::object!(writer = JSONMaglevGraphWriter::construct(os, (*ad).graph));
    JSONMaglevGraphWriter::print(writer);
    os
}

pub unsafe fn print_maglev_graph_as_json(info: *mut MaglevCompilationInfo, graph: *mut Graph, phase: MaglevPhase) {
    if MaglevCompilationInfo::trace_json_enabled(info) {
        rt::object!(json_of = MaglevJsonFile::construct(info, ios_base::APP));
        print_str(
            print_maglev_graph_as_json_ostream(
                print_str(
                    print_str(print_str(json_of as *mut basic_ostream, c"{\"name\":\"".as_ptr()), phase_name(phase)),
                    c"\",\"type\":\"maglev_graph\",\"data\":".as_ptr(),
                ),
                &as_json(graph),
            ),
            c"},\n".as_ptr(),
        );
    }
}

/// Visualizer hook to finalize the JSON file.
/// We write disassembly and sources here.
pub unsafe fn finalize_maglev_logging(
    isolate: *mut Isolate,
    info: *mut MaglevCompilationInfo,
    graph: *mut Graph,
    code: Handle<Code>,
) {
    if !MaglevCompilationInfo::trace_json_enabled(info) {
        return;
    }
    rt::object!(json_of = MaglevJsonFile::construct(info, ios_base::APP));
    // Write disassembly
    print_str(
        print_str(json_of as *mut basic_ostream, c"{\"name\":\"disassembly\",\"type\":\"disassembly\"".as_ptr()),
        c",\"data\":\"".as_ptr(),
    );
    print_str(json_of as *mut basic_ostream, c"\"}\n],\n".as_ptr()); // Close phases array
    // Write sources
    json_print_all_source_with_positions(json_of as *mut basic_ostream, info, graph, isolate);
    print_str(json_of as *mut basic_ostream, c",\n".as_ptr());
    json_print_all_bytecode_sources(json_of as *mut basic_ostream, info, graph, isolate);
    print_str(json_of as *mut basic_ostream, c"\n}".as_ptr());
}
